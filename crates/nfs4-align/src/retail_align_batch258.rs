//! Retail function alignment batch 258 (`0x00401000..0x0057...`, NFS4 4.50).
//!
//! Each item is a pure/pure-ish Rust equivalent of the deterministic core of a
//! function from `re/decompiled/all`, derived only from the decompiled formulas
//! and retail float constants read from the IDA database. External callbacks
//! (audio, rendering, selection callbacks) are modelled as event flags so the
//! arithmetic can be asserted without a running engine.
//!
//! Status for every function is recorded in
//! `build/recon/ledger_snippets/p2-r105.md`.
//!
//! Sources (all in `re/decompiled/all`):
//! - `00413550_sub_413550.c`, `00437770_sub_437770.c`, `00439FE0_sub_439FE0.c`
//! - `004448D0_sub_4448D0.c`, `0044F530_sub_44F530.c`, `00454E60_sub_454E60.c`
//! - `004A3810_sub_4A3810.c`, `004B10B0_sub_4B10B0.c`
//! - `004B1BA0_sub_4B1BA0.c`, `004BBC50_sub_4BBC50.c`, `004C95A0_sub_4C95A0.c`
//! - `004E8EC0_sub_4E8EC0.c`, `004EB320_sub_4EB320.c`, `00503820_sub_503820.c`
//! - `0050CE40_sub_50CE40.c`, `0050D6F0_sub_50D6F0.c`, `0051D4F0_sub_51D4F0.c`
//! - `0051FC50_sub_51FC50.c`, `0052E5E0_sub_52E5E0.c`, `005354F0_sub_5354F0.c`
//! - `005400A0_sub_5400A0.c`, `00541D50_sub_541D50.c`, `00543BA0_sub_543BA0.c`
//! - `00544280_sub_544280.c`, `00544AF0_sub_544AF0.c`, `0054FED0_sub_54FED0.c`
//! - `005544A0_sub_5544A0.c`, `00555C10_sub_555C10.c`, `00574EE0_sub_574EE0.c`

// ---------------------------------------------------------------------------
// 0x00413550 — speech bank dispatch parameter selection
// ---------------------------------------------------------------------------

/// Which retail bank table the caller should consult for a speech request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechBankTable {
    /// `dword_5CF1D0` (variant dispatch, special slot).
    VariantSpecial,
    /// `dword_5CF140` (variant dispatch, normal slot).
    VariantNormal,
    /// `dword_5CF098[3 * slot]` (announcer/banter bank).
    Indexed(u8),
}

/// Parameters chosen by `sub_413550` for `sub_525210`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechParams {
    pub command: u8,
    pub volume: u8,
    pub rate: u8,
    pub pitch: u16,
    pub bank: SpeechBankTable,
}

/// `sub_413550` @ 0x00413550: select speech slot/volume/rate/pitch/table.
///
/// `variant` is the caller's `a2` (0 = dispatch, 1 = cop banter, 2 = helicopter
/// line, other values follow the `a2 != 0` switch path like the retail code).
/// `special_id` is `a4`; ids 15, 16, 138 and 139 force the "special" variants.
/// `race_index` is `*(int *)(a3 + 1736)` and is reduced modulo 8 by the switch.
pub fn sub_413550_speech_params(
    variant: u32,
    race_index: i32,
    special_id: i32,
    has_result: bool,
) -> SpeechParams {
    let special = has_result || matches!(special_id, 15 | 16 | 138 | 139);
    if variant == 0 {
        return SpeechParams {
            command: 5,
            volume: 115,
            rate: 64,
            pitch: 49152,
            bank: if special {
                SpeechBankTable::VariantSpecial
            } else {
                SpeechBankTable::VariantNormal
            },
        };
    }
    if variant == 2 {
        return SpeechParams {
            command: 6,
            volume: 127,
            rate: 64,
            pitch: 0,
            bank: if special {
                SpeechBankTable::VariantSpecial
            } else {
                SpeechBankTable::VariantNormal
            },
        };
    }
    // a2 != 0 and a2 != 2: switch (*(int *)(a3 + 1736) % 8)
    let idx = race_index.rem_euclid(8) as u32;
    let base = [11u8, 13, 12, 11, 13, 12, 11, 12][idx as usize];
    let slot = base + if special { 12 } else { 0 };
    let rate = if matches!(idx, 3 | 4 | 5) { 80 } else { 64 };
    SpeechParams {
        command: 5,
        volume: 127,
        rate,
        pitch: 0x3FFF,
        bank: SpeechBankTable::Indexed(slot),
    }
}

// ---------------------------------------------------------------------------
// 0x00437770 — sector neighbor index + fixed-size record cursor alignment
// ---------------------------------------------------------------------------

/// `sub_437770` @ 0x00437770: successor sector index (`v44 + 1 <= max`, else
/// no successor). The retail code stores the successor in a pointer-sized slot
/// (null when out of range); `None` models that null.
pub fn sub_437770_successor_sector(sector: i32, max: i32) -> Option<i32> {
    if sector + 1 <= max {
        Some(sector + 1)
    } else {
        None
    }
}

/// `63 * (24 * next) / 4` in unsigned 32-bit arithmetic: the dword offset of
/// the next sector inside the 378-dword-per-sector `dword_5E05B4` array.
/// A missing successor uses index 0 (`v10 = 24 * v9`, `v9 = nullptr` -> 0).
pub fn sub_437770_sector_dword_offset(next: Option<i32>) -> u32 {
    let k = match next {
        Some(v) => v as u32,
        None => 0,
    };
    63u32.wrapping_mul(24u32.wrapping_mul(k)).wrapping_div(4)
}

/// `(cursor + 32 * count + 31) & !0x1F`: the bump allocator cursor used by the
/// render record buffer inside `sub_437770`.
pub fn sub_437770_align_cursor(cursor: u32, count: u32) -> u32 {
    cursor
        .wrapping_add(32u32.wrapping_mul(count))
        .wrapping_add(31)
        & !0x1F
}

// ---------------------------------------------------------------------------
// 0x00439FE0 — convex quad containment and scan order
// ---------------------------------------------------------------------------

/// `sub_439FE0` @ 0x00439FE0: the early convex-quad containment test.
///
/// `quad` is the four points `[a2+20, a2+24, a2+28, a2+32]` in order. The test
/// is only attempted when `has_triangle` (the dword at `a2+64`) is non-zero.
/// Each edge `quad[i] -> quad[i+1]` requires the left-side cross product `>= 0`
/// for `(x, z)` = `point`.
pub fn sub_439fe0_quad_contains(has_triangle: bool, quad: &[[f32; 2]; 4], point: [f32; 2]) -> bool {
    if !has_triangle {
        return false;
    }
    for i in 0..4 {
        let a = quad[i];
        let b = quad[(i + 1) % 4];
        if (a[0] - b[0]) * (point[1] - b[1]) > (a[1] - b[1]) * (point[0] - b[0]) {
            return false;
        }
    }
    true
}

/// `sub_439FE0`: the outward alternating scan of the sector ring.
///
/// Starting from `initial`, the retail loop visits `initial`, `initial+1`,
/// `initial-1`, `initial+2`, ... modulo `count+1`, wrapping at both ends. It
/// performs `count+1` steps (`v34 = 0..=count`).
pub fn sub_439fe0_scan_order(initial: i32, count: i32) -> Vec<i32> {
    let mut out = Vec::new();
    if count < 0 {
        return out;
    }
    let mut back = initial;
    let mut forward = back + 1;
    if forward > count {
        forward = 0;
    }
    for step in 0..=count {
        let idx = if step & 1 == 0 {
            let v = back;
            back -= 1;
            if back < 0 {
                back = count;
            }
            v
        } else {
            let v = forward;
            forward += 1;
            if forward > count {
                forward = 0;
            }
            v
        };
        out.push(idx);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004448D0 — racer entry speed multiplier and camera vector copy condition
// ---------------------------------------------------------------------------

/// `sub_4448D0` @ 0x004448D0: which speed multiplier gets stored in `v22`.
///
/// `flags` is the dword byte at `a1+504`; `override_active` is
/// `dword_7C4CCC != 0`; `alternate_mode` is `dword_7C4BEC == 0`; and
/// `inverse_scale` is `flt_676118` (used when `flags & 1`).
pub fn sub_4448d0_speed_multiplier(
    flags: u32,
    override_active: bool,
    override_value: f32,
    alternate_mode: bool,
    inverse_scale: f32,
) -> f32 {
    if flags & 4 != 0 {
        let mut m = 1.0f32;
        if override_active {
            m = override_value;
        } else if alternate_mode && flags & 0x20 != 0 {
            m = 1.1f32;
        }
        m
    } else if flags & 1 != 0 {
        1.0f32 / inverse_scale
    } else {
        1.0f32
    }
}

/// `sub_4448D0`: whether the camera orientation triple at `racer+536` is
/// copied from `racer+2584`'s 19..21 fields. With flags bit 2 clear the copy
/// is unconditional; with it set only when `aux_flag & 2`.
pub fn sub_4448d0_camera_vectors_copied(flags: u32, aux_flag: u32) -> bool {
    if flags & 4 != 0 {
        aux_flag & 2 != 0
    } else {
        true
    }
}

// ---------------------------------------------------------------------------
// 0x0044F530 — save-name truncation and 11-entry bit mask
// ---------------------------------------------------------------------------

/// `sub_44F530` @ 0x0044F530: strings longer than 119 bytes are cut to 120
/// bytes (accounting for the NUL) — `v4 > 0x77` then `a2[120] = 0`.
pub fn sub_44f530_truncate_len(len: usize) -> usize {
    if len > 0x77 {
        120
    } else {
        len
    }
}

/// `sub_44F530`: build `BYTE1(v21)` from up to 11 dwords of `v26`.
///
/// For every entry that is not `-1`, the low byte selects a bit in the 8-bit
/// mask: `BYTE1(v21) |= (1 << (entry & 31)) & 0xFF`. This mirrors the x86
/// 32-bit shift and the byte store.
pub fn sub_44f530_slot_mask(items: &[i32]) -> u8 {
    let mut mask: u8 = 0;
    for &item in items.iter().take(11) {
        if item == -1 {
            break;
        }
        let bit = ((1u32 << (item as u32 & 31)) & 0xFF) as u8;
        mask |= bit;
    }
    mask
}

// ---------------------------------------------------------------------------
// 0x00454E60 — fade path selection and blend step
// ---------------------------------------------------------------------------

/// Result of the four-visibility-byte branch tree in `sub_454E60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeBranch {
    /// the `&` sub-condition is set: no branch executed
    Skip,
    /// `sub_456C00` pair call (arguments `(a1,a2,a4)` or `(a1,a4,a3)`)
    Pair,
    /// inline fade update of the three actors of the group
    Update,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadePlan {
    /// all four visibility bytes non-zero: function returns immediately
    pub early_exit: bool,
    /// all four bytes are zero: single branch updates all four actors
    pub all_zero: bool,
    pub first: FadeBranch,
    pub second: FadeBranch,
}

/// `sub_454E60` @ 0x00454E60: classify the four byte-flag combinations.
///
/// `vis` is `[a1+20, a2+20, a3+20, a4+20]` in a1/a2/a3/a4 order. The retail
/// code reads them into `v16=a1, v17=a2, v19=a3, v18=a4`.
pub fn sub_454e60_fade_plan(vis: [u8; 4]) -> FadePlan {
    let [a1, a2, a3, a4] = vis;
    if a1 & a2 & a3 & a4 != 0 {
        return FadePlan {
            early_exit: true,
            all_zero: false,
            first: FadeBranch::Skip,
            second: FadeBranch::Skip,
        };
    }
    if a1 | a2 | a3 | a4 == 0 {
        return FadePlan {
            early_exit: false,
            all_zero: true,
            first: FadeBranch::Skip,
            second: FadeBranch::Skip,
        };
    }
    let mut first = FadeBranch::Skip;
    if a2 & a1 & a4 == 0 {
        first = if a2 | a1 | a4 != 0 {
            FadeBranch::Pair
        } else {
            FadeBranch::Update
        };
    }
    let mut second = FadeBranch::Skip;
    if a4 & a1 & a3 == 0 {
        second = if a4 | a1 | a3 != 0 {
            FadeBranch::Pair
        } else {
            FadeBranch::Update
        };
    }
    FadePlan {
        early_exit: false,
        all_zero: false,
        first,
        second,
    }
}

/// `sub_454E60`: one inline fade step. The retail test is
/// `*(char *)(p+15) >= 0 && *(int *)(p+12) <= 0x3F800000` (signed bit compare),
/// then `p[8] = 0.75 * (1.0 - p[12]) + 0.25`.
pub fn sub_454e60_fade_step(sign_byte: i8, current_bits: u32) -> f32 {
    let use_one_minus = sign_byte >= 0 && (current_bits as i32) <= 0x3F80_0000;
    let v = if use_one_minus {
        1.0f32 - f32::from_bits(current_bits)
    } else {
        0.0f32
    };
    0.25f32 + 0.75f32 * v
}

// ---------------------------------------------------------------------------
// 0x004A3810 — lap bonus normalisation and finish-position tally
// ---------------------------------------------------------------------------

/// `sub_4A3810` @ 0x004A3810: the `sub_52C380() != 0` lap-time adjustment.
///
/// `laps[0]` is the reference lap; every later lap strictly greater than it
/// is decremented by one, then `laps[0] = count`, and the returned bonus table
/// is `60 * laps[i]` for every entry.
pub fn sub_4a3810_normalize_laps(count: usize, laps: &mut [i32]) -> Vec<i32> {
    let n = count.min(laps.len());
    for i in 1..n {
        if laps[0] < laps[i] {
            laps[i] -= 1;
        }
    }
    if !laps.is_empty() {
        laps[0] = count as i32;
    }
    laps[..n].iter().map(|v| 60 * v).collect()
}

/// `sub_4A3810`: the per-slot result tally `(v21, v22, v23, v24)` for values
/// 0, 1, 2 and everything else.
pub fn sub_4a3810_tally(values: &[i32]) -> [u32; 4] {
    let mut out = [0u32; 4];
    for &v in values {
        match v {
            0 => out[0] += 1,
            1 => out[1] += 1,
            2 => out[2] += 1,
            _ => out[3] += 1,
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004B10B0 — two-level list cursor / scrolling state machine
// ---------------------------------------------------------------------------

/// Mutable list state of `sub_4B10B0` (`v25` in the decompilation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavState {
    /// selected row (`*(_WORD *)(+118)` = hi word of the int at +116)
    pub selected: i32,
    /// local `*v16` / outgoing pointer (initialised to selected by callers)
    pub pointer: i32,
    /// raw `*(_WORD *)(+120)`, clamped to `count` to form the page size
    pub page_value: i32,
    /// computed page size (`*(_WORD *)(+122)`)
    pub page_size: i32,
    /// first visible row (`+124`)
    pub top: i32,
    /// last visible row (`+126`)
    pub bottom: i32,
    /// sub-popup / confirm level (`+96 != 0`)
    pub subpopup: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct NavInput<'a> {
    /// low word of the key/message code (`v26`)
    pub key: u16,
    pub count: i32,
    /// `sub_4EC990(&(v25 + 38)) != 0`
    pub mode_flag: bool,
    /// `v19`, the per-row presence table (null -> `None`)
    pub available: Option<&'a [i16]>,
    /// `dword_7419E0`, remembered row checked by the popup confirm callback
    pub popup_remembered: i32,
    /// `*(_DWORD *)(v25 + 88) != 0` — selection-changed callback is installed
    pub callback_present: bool,
    /// `*(int *)(v25 + 36) >> 16`
    pub field36_hi: i32,
    /// `*(int *)(v25 + 38) >> 16`
    pub field38_hi: i32,
    /// `*(int *)(v25 + 40) >> 16`
    pub field40_hi: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct NavResult {
    pub state: NavState,
    /// `v15`: 0 = ignored, 2 = handled
    pub handled: i32,
    /// `sub_42E0F0(37, 127)` would be called
    pub audio: bool,
    /// `sub_4B1850()` would be called
    pub refresh: bool,
    /// selection-changed callback at `v25 + 88` would be called
    pub callback: bool,
    /// `sub_4EC710` coordinates (`v22`, `v23`) when recomputed
    pub list_xy: Option<(i32, i32)>,
    /// `dword_7419E0`: remembered row, rewritten to the selected/pointer row
    /// when Enter opens the sub-popup from the non-subpopup branch.
    pub popup_remembered: i32,
}

fn clamp_row(v: i32, count: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    if v < 0 {
        0
    } else if v > count - 1 {
        count - 1
    } else {
        v
    }
}

/// `sub_4B10B0` @ 0x004B10B0: key navigation of the scrolling list.
///
/// Keys are the low 16-bit words of Win32 virtual keys: `0x0D` Enter, `0x1B`
/// Escape, `0x4800` PageUp, `0x4900` PageUp-by-page, `0x4B00` Left,
/// `0x4D00` Right, `0x5000` PageDown, `0x5100` PageDown-by-page. The helper
/// covers the full branch tree; the external audio/refresh/callback/render
/// routines are represented by the flags in [`NavResult`].
#[allow(clippy::too_many_lines)]
pub fn sub_4b10b0_navigate(state: &NavState, input: &NavInput<'_>) -> NavResult {
    let mut st = *state;
    st.page_size = input.count.min(st.page_value);
    let page_size = st.page_size;
    let initial_pointer = st.pointer;
    let mut compared_pointer = initial_pointer;
    let mut handled = 0i32;
    let mut audio = false;
    let mut refresh = false;
    let mut callback = false;
    let mut geometry = None;
    let mut popup_remembered = input.popup_remembered;
    let count = input.count;
    let key = input.key;

    'done: {
        if st.subpopup {
            if key < 0x4800 {
                if key >= 0x0D {
                    if key <= 0x0D {
                        let avail_ok = match input.available {
                            Some(v) => v.get(st.selected as usize).copied().unwrap_or(0) != 0,
                            None => true,
                        };
                        if input.mode_flag && avail_ok {
                            handled = 2;
                            audio = true;
                            st.subpopup = false;
                            st.pointer = st.selected;
                            compared_pointer = input.popup_remembered;
                            refresh = true;
                            break 'done;
                        }
                    } else if key != 27 {
                        break 'done;
                    }
                }
                handled = 2;
                audio = true;
                st.subpopup = false;
                refresh = true;
                break 'done;
            }
            if key <= 0x4800 {
                handled = 2;
                st.selected = clamp_row(st.selected - 1, count);
                if st.selected < st.top {
                    st.top -= 1;
                    st.bottom -= 1;
                }
            } else if key < 0x5000 {
                if key != 0x4900 {
                    break 'done;
                }
                handled = 2;
                st.selected = clamp_row(st.selected - page_size, count);
                if st.selected < st.top {
                    st.top = clamp_row(st.top - page_size, count);
                    st.bottom = page_size - 1 + st.top;
                }
            } else if key <= 0x5000 {
                handled = 2;
                st.selected = clamp_row(st.selected + 1, count);
                if st.selected > st.bottom {
                    st.top += 1;
                    st.bottom += 1;
                }
            } else {
                if key != 0x5100 {
                    break 'done;
                }
                handled = 2;
                st.selected = clamp_row(st.selected + page_size, count);
                if st.selected > st.bottom {
                    st.bottom = clamp_row(st.bottom + page_size, count);
                    st.top = clamp_row(st.bottom - (page_size - 1), count);
                }
            }
            geometry = Some((
                input.field40_hi / 2 + input.field38_hi,
                16 * (st.selected - st.top) + input.field36_hi + 8,
            ));
        } else if key < 0x4B00 {
            if key == 13 {
                handled = 2;
                audio = true;
                st.subpopup = true;
                st.selected = st.pointer;
                popup_remembered = st.selected;
                if st.selected < page_size {
                    st.top = 0;
                    st.bottom = page_size - 1 + st.top;
                } else {
                    st.bottom = st.selected;
                    st.top = st.bottom - (page_size - 1);
                }
                refresh = true;
                geometry = Some((
                    input.field40_hi / 2 + input.field38_hi,
                    16 * (st.selected - st.top) + input.field36_hi + 8,
                ));
            }
        } else if key <= 0x4B00 {
            handled = 2;
            st.selected = st.pointer - 1;
            if st.selected < 0 {
                st.selected = count - 1;
            }
            if let Some(avail) = input.available {
                let mut budget = count;
                loop {
                    let present = avail.get(st.selected as usize).copied().unwrap_or(0) != 0;
                    if present {
                        break;
                    }
                    budget -= 1;
                    if budget == -1 {
                        break;
                    }
                    st.selected -= 1;
                    if st.selected < 0 {
                        st.selected = count - 1;
                    }
                }
            }
            st.pointer = st.selected;
        } else {
            if key != 0x4D00 {
                break 'done;
            }
            handled = 2;
            st.selected = st.pointer + 1;
            if st.selected >= count {
                st.selected = 0;
            }
            if let Some(avail) = input.available {
                let mut budget = count;
                loop {
                    let present = avail.get(st.selected as usize).copied().unwrap_or(0) != 0;
                    if present {
                        break;
                    }
                    budget -= 1;
                    if budget == -1 {
                        st.pointer = st.selected;
                        break 'done;
                    }
                    st.selected += 1;
                    if st.selected >= count {
                        st.selected = 0;
                    }
                }
            }
            st.pointer = st.selected;
        }
    }

    if compared_pointer != st.pointer && input.callback_present {
        callback = true;
    }
    NavResult {
        state: st,
        handled,
        audio,
        refresh,
        callback,
        list_xy: geometry,
        popup_remembered,
    }
}

// ---------------------------------------------------------------------------
// 0x004BBC50 — 0.01 degree snapping and percent text integers
// ---------------------------------------------------------------------------

/// `sub_4B92C0` @ 0x004B92C0, as called by `sub_4BBC50` with step 0.01:
/// snap `value` to a multiple of `step` (half up), then clamp to `[0, 1]`.
///
/// A `step` larger than 1.0 is forced to 1.0; a non-positive value with a
/// valid step forces the step to zero (the value passes through unchanged).
pub fn sub_4b92c0_quantize(mut step: f32, value: f32) -> f32 {
    if (step.to_bits() as i32) <= 0x3F80_0000 {
        if value < 0.0 {
            step = 0.0;
        }
    } else {
        step = 1.0;
    }
    let snapped;
    if step != 0.0 {
        let ratio = value / step;
        let floored = ratio.floor();
        let frac = (ratio - floored).abs();
        if frac != 0.0 {
            let rounded = if (frac.to_bits() as i32) < 0x3F00_0000 {
                floored
            } else {
                floored + 1.0
            };
            snapped = rounded * step;
        } else {
            snapped = value;
        }
    } else {
        snapped = value;
    }
    if (snapped.to_bits() as i32) <= 0x3F80_0000 {
        if snapped < 0.0 {
            return 0.0;
        }
    } else {
        return 1.0;
    }
    snapped
}

/// `sub_4BBC50` @ 0x004BBC50: the integer percent shown as `(%02d%%, %02d%%)`.
///
/// The retail code computes `quantize(0.01, x) * 100`, adds +/-0.005 according
/// to the sign, then truncates to int. The single input here is the stored f32
/// bit pattern (`*(float *)(v17 + 112)` / `+116`).
pub fn sub_4bbc50_percent(degrees_bits: u32) -> i32 {
    let degrees = f32::from_bits(degrees_bits);
    let snapped = sub_4b92c0_quantize(0.009_999_999_8, degrees);
    let scaled = snapped * 100.0f32;
    let biased = if scaled >= 0.0 {
        scaled + 0.004_999_999_9f32
    } else {
        scaled + -0.004_999_999_9f32
    };
    biased as i32
}

// ---------------------------------------------------------------------------
// 0x004C95A0 — 13x13 height field signed-sqrt normalisation + blur
// ---------------------------------------------------------------------------

/// Width/height of the `sub_4C95A0` grid (`unk_7C8B68` stride 156 bytes).
pub const SUB_4C95A0_GRID: usize = 13;

/// `sub_4C95A0` @ 0x004C95A0, first processing pass:
/// `n = (x - 128) / 128`; `out = (sqrt(|n|) * sign(n) + 1) * 0.5 * 255`.
///
/// The retail assembly at 0x4C97C3 calls `sub_5471B0` (double sqrt of the f32
/// argument), then multiplies the return by the sign and stores it; this is
/// why the decompiled listing loses the return value.
pub fn sub_4c95a0_normalize(grid: &mut [f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID]) {
    for i in 0..SUB_4C95A0_GRID {
        for j in 0..SUB_4C95A0_GRID {
            let n = (grid[i * SUB_4C95A0_GRID + j] - 128.0f32) * 0.007_812_5f32;
            let sign = if n >= 0.0 { 1.0f32 } else { -1.0f32 };
            let rooted = (n.abs() as f64).sqrt() as f32 * sign;
            let mut v = (rooted + 1.0f32) * 0.5f32;
            v *= 255.0f32;
            grid[i * SUB_4C95A0_GRID + j] = v;
        }
    }
}

/// `sub_4C95A0`: one pass of the 5x5 minimum-distance-weighted blur.
///
/// Weights are `((|neighbour - 128|) / 128)^2`, the neighbourhood excludes the
/// centre and field borders, and updates are in-place in `i`-major order as
/// the decompiled loops do (`i` outer, `v17` inner).
pub fn sub_4c95a0_blur(grid: &mut [f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID], max_value: f32) {
    for i in 0..SUB_4C95A0_GRID {
        for j in 0..SUB_4C95A0_GRID {
            let center = grid[i * SUB_4C95A0_GRID + j];
            let mut sum = 0.0f32;
            let mut count = 0.0f32;
            for dj in -2i32..=2 {
                for dk in -2i32..=2 {
                    if dj == 0 && dk == 0 {
                        continue;
                    }
                    let ni = i as i32 + dk;
                    let nj = j as i32 + dj;
                    if ni < 0 || nj < 0 || ni >= 13 || nj >= 13 {
                        continue;
                    }
                    let nb = grid[ni as usize * SUB_4C95A0_GRID + nj as usize];
                    let amp = (nb - 128.0f32).abs();
                    let w = amp * 0.007_812_5f32;
                    let w = w * w;
                    sum += (nb - center) * w;
                    count += 1.0f32;
                }
            }
            let avg = sum / count;
            if avg.abs() != 0.0 {
                let candidate = avg * 0.5f32 + center;
                let capped = if candidate < max_value {
                    candidate
                } else {
                    max_value
                };
                let clamped = if capped < 0.0 { 0.0 } else { capped };
                grid[i * SUB_4C95A0_GRID + j] = clamped;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004E8EC0 — loading-screen centring and 16.16 scanline accumulator
// ---------------------------------------------------------------------------

/// `sub_4E8EC0` @ 0x004E8EC0: overlay origin from screen and image sizes.
///
/// `split` is `a3 != 0` (centred on the half-screen anchor vs. centred with
/// integer division of the remaining space).
pub fn sub_4e8ec0_center(
    screen_w: i32,
    screen_h: i32,
    image_w: i32,
    image_h: i32,
    split: bool,
) -> (i32, i32) {
    if split {
        (screen_w / 2 - image_w, screen_h / 2 - image_h)
    } else {
        ((screen_w - image_w) / 2, (screen_h - image_h) / 2)
    }
}

/// `sub_4E8EC0`: one step of the scanline fixed-point accumulator.
///
/// `state` is `(v21, v22)`: `v22 += step; v21 += v22 >> 16; v22 &= 0xFFFF`.
/// Returns the new `v21`.
pub fn sub_4e8ec0_step(state: &mut (i32, u16), step: i32) -> i32 {
    let v22 = state.1 as i32 + step;
    state.0 = state.0.wrapping_add(v22 >> 16);
    state.1 = (v22 as u32 & 0xFFFF) as u16;
    state.0
}

// ---------------------------------------------------------------------------
// 0x004EB320 — incremental stream write accounting
// ---------------------------------------------------------------------------

/// `sub_4EB320` @ 0x004EB320: destination of an incremental write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamSink {
    Memory,
    File,
}

/// State of the five dwords pointed to by `a1` in `sub_4EB320`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamWriteState {
    /// `*a1`
    pub done: bool,
    /// `a1[1]`
    pub expected_total: usize,
    /// contents of the memory sink (the `a1[2]` buffer), appended in order
    pub buffer: Vec<u8>,
    /// `a1[3]`
    pub written: usize,
    /// `a1[4] != 0`: a file handle is open instead of the memory sink
    pub has_file: bool,
    /// `sub_4EB210` or the post-completion setup was reached
    pub finalize_called: bool,
}

/// `sub_4EB320`: write one chunk and advance the accounting state machine.
///
/// `file_write_ok` is the result of `fwrite_` when [`StreamSink::File`] is
/// active; it is ignored for the memory sink. Returns 0 on success or -1 on a
/// short file write (the retail code closes the handle, sets `*a1`, returns
/// -1). The large post-completion setup path is represented by
/// `finalize_called`.
pub fn sub_4eb320_write(state: &mut StreamWriteState, data: &[u8], file_write_ok: bool) -> i32 {
    if state.done {
        return 0;
    }
    if state.has_file {
        if !file_write_ok {
            state.has_file = false;
            state.done = true;
            return -1;
        }
    } else {
        state.buffer.extend_from_slice(data);
    }
    state.written += data.len();
    if state.written != state.expected_total {
        return 0;
    }
    if state.has_file {
        state.has_file = false;
        state.finalize_called = true;
    } else {
        state.done = true;
        state.finalize_called = true;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00503820 — descriptor dump: terminator count and typed value decoding
// ---------------------------------------------------------------------------

/// `sub_503820` @ 0x00503820: number of non-null entries in the
/// five-dword-stride descriptor table (`(&off_5BD414)[5*i] != nullptr`).
pub fn sub_503820_descriptor_count(entries: &[Option<()>]) -> usize {
    entries.iter().take_while(|e| e.is_some()).count()
}

/// `sub_503820`: decode `count` values for a descriptor's type code.
///
/// 0 = int32, 1 = uint8, 2 = int16, 3 = int32, 4 = f32, 5 = int32 * 1/65536.
/// The retail switch prints one `sprintf` fragment per value; this helper
/// returns the numeric values in printed order.
pub fn sub_503820_decode(kind: u8, bytes: &[u8], count: usize) -> Vec<f64> {
    let mut out = Vec::new();
    for n in 0..count {
        let value = match kind {
            0 | 3 => {
                let b = bytes.get(n * 4..n * 4 + 4);
                match b {
                    Some(b) => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    None => break,
                }
            }
            1 => match bytes.get(n) {
                Some(&b) => b as f64,
                None => break,
            },
            2 => {
                let b = bytes.get(n * 2..n * 2 + 2);
                match b {
                    Some(b) => i16::from_le_bytes([b[0], b[1]]) as f64,
                    None => break,
                }
            }
            4 => {
                let b = bytes.get(n * 4..n * 4 + 4);
                match b {
                    Some(b) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    None => break,
                }
            }
            5 => {
                let b = bytes.get(n * 4..n * 4 + 4);
                match b {
                    Some(b) => {
                        i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64 * (1.0 / 65536.0)
                    }
                    None => break,
                }
            }
            _ => break,
        };
        out.push(value);
    }
    out
}

/// `sub_503820`: total byte count accumulated into `*v48`.
/// Each fragment contributes `strlen(fragment)+1` to allocation while the
/// running text length is `sum(strlen(fragment))`; the final buffer is
/// `*v48 + 1` bytes. This helper returns that final allocation size.
pub fn sub_503820_joined_allocation(fragments: &[&str]) -> usize {
    fragments.iter().map(|s| s.len() + 1).sum()
}

// ---------------------------------------------------------------------------
// 0x0050CE40 — contact point transform and shield/damage class
// ---------------------------------------------------------------------------

/// `sub_50CE40` @ 0x0050CE40: the early-out gate `sub_4E9830() >= 0.1`.
///
/// The decompiled disjunction checks `>= 0.25` first and then `>= 0.1` three
/// times; since 0.1 < 0.25 and the getter is called with no intervening
/// writes, the whole expression reduces to `t >= 0.1`.
pub fn sub_50ce40_gate(t: f32) -> bool {
    t >= 0.1f32
}

/// `sub_50CE40`: convert the 16.16 fixed-point position/impact point to world
/// floats with `1/65536` (`flt_59E3B3 = 0x37800000`).
pub fn sub_50ce40_fixed_to_world(v: [i32; 3]) -> [f32; 3] {
    [
        v[0] as f32 * 0.000_015_258_789_062_5f32,
        v[1] as f32 * 0.000_015_258_789_062_5f32,
        v[2] as f32 * 0.000_015_258_789_062_5f32,
    ]
}

/// `sub_50CE40`: transform an already converted point by the row-major 3x3
/// `v20+17..25` basis and add the `v20+14..16` translation. Order matches the
/// decompiled expression `x*R17 + y*R20 + z*R23 + T14` etc.
pub fn sub_50ce40_transform_point(p: [f32; 3], r: &[f32; 9], t: [f32; 3]) -> [f32; 3] {
    [
        p[0] * r[0] + p[1] * r[3] + p[2] * r[6] + t[0],
        p[0] * r[1] + p[1] * r[4] + p[2] * r[7] + t[1],
        p[0] * r[2] + p[1] * r[5] + p[2] * r[8] + t[2],
    ]
}

/// `sub_50CE40`: shield/damage class produced once the range guard passes.
///
/// `ta` is the `flt_5BEC78` table slot, `tb` the `flt_5BEC6C` one and `tc` /
/// `td` the `flt_5BEC70` / `flt_5BEC74` slots. The guard is `ta * boost >=
/// v25`; then the class starts at 0 and is overwritten to 1, 2, 3 by three
/// independent comparisons (not an else-if chain).
pub fn sub_50ce40_contact_class(
    v25: f32,
    ta: f32,
    tb: f32,
    tc: f32,
    td: f32,
    boost: f32,
) -> Option<i32> {
    if ta * boost < v25 {
        return None;
    }
    let mut class = 0;
    if v25 > tb {
        class = 1;
    }
    if tc * boost < v25 {
        class = 2;
    }
    if td * boost < v25 {
        class = 3;
    }
    Some(class)
}

// ---------------------------------------------------------------------------
// 0x0050D6F0 — RGB alpha blend and channel clamp helpers
// ---------------------------------------------------------------------------

/// `sub_50D6F0` @ 0x0050D6F0: blend an incoming RGB triple (`v30..32`) with
/// the reference color `dword_7C8B64` using weight `v44`:
/// `(in * (256 - w) + ref * w) >> 8` per channel.
pub fn sub_50d6f0_mix_color(input: [u8; 3], reference: [u8; 3], weight: u16) -> [u8; 3] {
    let w = weight.min(256) as i32;
    let mix = |a: u8, b: u8| -> u8 {
        (((i32::from(a) * (256 - w) + i32::from(b) * w) >> 8) & 0xFF) as u8
    };
    [
        mix(input[0], reference[0]),
        mix(input[1], reference[1]),
        mix(input[2], reference[2]),
    ]
}

/// `sub_50D6F0`: clamp the byte channel (`v24`, `v25`) to `0..=255`.
pub fn sub_50d6f0_clamp_byte(v: i32) -> u8 {
    if v >= 0 {
        if v <= 255 {
            v as u8
        } else {
            255
        }
    } else {
        0
    }
}

/// `sub_50D6F0`: clamp the tone channel (`v26`) to `127..=255`.
pub fn sub_50d6f0_clamp_tone(v: i32) -> u8 {
    if v >= 127 {
        if v <= 255 {
            v as u8
        } else {
            255
        }
    } else {
        127
    }
}

// ---------------------------------------------------------------------------
// 0x0051D4F0 — HUD gauge layout arithmetic
// ---------------------------------------------------------------------------

/// Positions computed by `sub_51D4F0` from the screen and gauge dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GaugeLayout {
    /// `v27 = v32/2 - v28/2`
    pub left: i32,
    /// `v26 = v33/2 - v29/2`
    pub top: i32,
    /// `v14 = v32/2 - (3*v28)>>2`
    pub inner_left: i32,
    /// `v20 = ((3*v28)>>2) + v32/2`
    pub inner_right: i32,
    /// `v21 = v33/2 - v29`
    pub upper: i32,
    /// `v19 = v29 + v33/2`
    pub lower: i32,
}

/// `sub_51D4F0` @ 0x0051D4F0: the centered gauge and its `3/4 width` inner
/// edges. `v29` is the `v11 + HIDWORD(v11)` 64-bit sum (passed as its low
/// 32-bit word here).
pub fn sub_51d4f0_layout(width: i32, height: i32, icon_w: i32, v29: i32) -> GaugeLayout {
    let quarter = (3 * icon_w) / 4;
    GaugeLayout {
        left: width / 2 - icon_w / 2,
        top: height / 2 - v29 / 2,
        inner_left: width / 2 - quarter,
        inner_right: quarter + width / 2,
        upper: height / 2 - v29,
        lower: v29 + height / 2,
    }
}

// ---------------------------------------------------------------------------
// 0x0051FC50 — results screen status flags
// ---------------------------------------------------------------------------

/// Running flags of `sub_51FC50`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResultFlags {
    /// `v71`: a racer in position 1 exists
    pub has_position_one: bool,
    /// `v68`: a racer in position 6 exists / forced by final rules
    pub has_position_six: bool,
    /// `v72`: number of finished-position-3 rows in the first list
    pub finished_third: i32,
    /// `v70`: a second-list racer had field 122 == 0
    pub has_second_list_racer: bool,
}

/// `sub_51FC50` @ 0x0051FC50: first-list scan (`v75+171` = position kind).
pub fn sub_51fc50_scan_first(kinds: &[i32], flags: &mut ResultFlags) {
    for &kind in kinds {
        match kind {
            3 => flags.finished_third += 1,
            1 => flags.has_position_one = true,
            6 => flags.has_position_six = true,
            _ => {}
        }
    }
}

/// `sub_51FC50`: second-list scan. `rows` is `(field122, field171)`.
pub fn sub_51fc50_scan_second(rows: &[(i32, i32)], flags: &mut ResultFlags) {
    for &(field122, kind) in rows {
        if field122 != 0 {
            if kind == 6 {
                flags.has_position_six = true;
            }
        } else {
            flags.has_second_list_racer = true;
            if kind == 1 {
                flags.has_position_one = true;
            }
            if kind == 6 {
                flags.has_position_six = true;
            }
        }
    }
}

/// `sub_51FC50`: final override rules.
/// - `dword_74140C == 3` forces `v68`
/// - `dword_7C4CA0 != 1 && v72 == 0` forces `v68`
/// `single` is `dword_7C4CA0 == 1`.
pub fn sub_51fc50_finalize(flags: &mut ResultFlags, single: bool, mode74140c: i32) {
    if mode74140c == 3 {
        flags.has_position_six = true;
    }
    if !single && flags.finished_third == 0 {
        flags.has_position_six = true;
    }
}

// ---------------------------------------------------------------------------
// 0x0052E5E0 — menu list window auto-scroll
// ---------------------------------------------------------------------------

/// Window state of `sub_52E5E0` (`v34` in the decompilation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListWindowState {
    /// `*(_WORD *)(+122)` — selected row
    pub selected: i32,
    /// `*(_WORD *)(+126)` — clamped page size (`min(+124, count)`)
    pub page_size: i32,
    /// `*(_WORD *)(+128)` — first visible row
    pub scroll: i32,
    /// `*(_WORD *)(+130)` — last visible row
    pub label: i32,
    /// `dword_898B1C` — last time the auto-scroll fired
    pub last_time: i32,
}

/// `sub_52E5E0` @ 0x0052E5E0: auto-scroll adjustment given the cursor index
/// `i` returned by `sub_52E5A0`. `available` is the `v23` byte table (null ->
/// `None`), `mode_flag` is `sub_4EC990(&(+38)) != 0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_52e5e0_window(
    state: ListWindowState,
    i: i32,
    count: i32,
    mode_flag: bool,
    available: Option<&[i16]>,
    now: i32,
) -> (ListWindowState, bool) {
    let mut s = state;
    let mut audio = false;
    if i >= 0 && s.page_size > i {
        if mode_flag {
            let v9 = s.page_size;
            let candidate = v9 + i;
            let avail_ok = match available {
                Some(a) => a.get(candidate as usize).copied().unwrap_or(0) != 0,
                None => true,
            };
            if candidate != s.selected && avail_ok {
                let new_selected = s.scroll + i;
                s.selected = if new_selected < 0 {
                    0
                } else if new_selected > count - 1 {
                    count - 1
                } else {
                    new_selected
                };
            }
        }
    } else if s.last_time + 16 < now {
        let old_scroll = s.scroll;
        s.last_time = now;
        if i >= 0 {
            if s.page_size <= i {
                let v8 = if s.scroll + 1 < 0 {
                    0
                } else if s.scroll + 1 > count - 1 {
                    count - 1
                } else {
                    s.scroll + 1
                };
                s.label = v8;
                s.scroll = v8 - (s.page_size - 1);
            }
        } else {
            let v7 = s.page_size - 1;
            s.scroll = if v7 < 0 {
                0
            } else if v7 > count - 1 {
                count - 1
            } else {
                v7
            };
            s.label = s.page_size - 1 + s.scroll;
        }
        audio = old_scroll != s.scroll;
    }
    if s.scroll > s.selected {
        s.selected = s.scroll;
    }
    if s.label < s.selected {
        s.selected = s.label;
    }
    (s, audio)
}

// ---------------------------------------------------------------------------
// 0x005354F0 — angled tile quad projection + clip flag word
// ---------------------------------------------------------------------------

/// `sub_5354F0` @ 0x005354F0: world-space origin of the tile grid before the
/// per-cell loop. `v24 = a6 * 32.0` (dbl_5A96EC); `rows` is `SHIWORD` of the
/// grid-size dword at `dword_8ACECA`, `cols` its `+2` sibling. The low-row
/// bits add 0.5 (`flt_5A96FC`) to x or y.
#[allow(clippy::too_many_arguments)]
pub fn sub_5354f0_grid_origin(
    a3: f32,
    v24: f32,
    rows: f32,
    cols: f32,
    offset_x: f32,
    offset_y: f32,
    odd_x: bool,
    odd_y: bool,
) -> (f32, f32) {
    let mut x = a3 - rows * v24 * 0.5f32 + offset_x;
    let y = -cols * v24 * 0.5f32 + offset_y;
    if odd_x {
        x += 0.5f32;
    }
    (x, if odd_y { y + 0.5f32 } else { y })
}

/// `sub_5354F0`: the four projected corners of one tile.
///
/// `v24 = a6 * 32.0`, `v18 = a5 / 360.0`, `v25`/`v16` come from
/// `sub_5354f0_grid_origin`. The arrays are row-major basis columns:
/// X = cos*v14 + a2 - sin*v12, Y = cos*v12 + (sin*v14 + a4), in the exact
/// pair order and rounding order of the decompiled `flt_5C2EBC`..`flt_5C2F20`
/// temporaries (decompiled lines 84-98: `v29 = sin*v14 + a4;
/// flt_5C2EC0 = cos*v12 + v29`).  In particular angle 0 gives Y = v12 + a4,
/// not a4, so a cell at v12 = 20 and a4 = 200 lands at y = 220.
#[allow(clippy::too_many_arguments)]
pub fn sub_5354f0_cell_quad(
    v24: f32,
    v25: f32,
    v16: f32,
    angle: f32,
    i: i32,
    j: i32,
    a2: f32,
    a4: f32,
) -> [f32; 8] {
    let v14 = i as f32 * v24 + v25;
    let v13 = v14 + v24;
    let v12 = j as f32 * v24 + v16;
    let v15 = v12 + v24;
    let c = angle.cos();
    let s = angle.sin();
    [
        c * v14 + a2 - s * v12,
        c * v13 + a2 - s * v12,
        c * v13 + a2 - s * v15,
        c * v14 + a2 - s * v15,
        c * v12 + (s * v14 + a4),
        c * v12 + (s * v13 + a4),
        c * v15 + (s * v13 + a4),
        c * v15 + (s * v14 + a4),
    ]
}

/// `sub_5354F0`: the four clip-flag bytes of one tile. Each corner is tested
/// with the same order: w (<0 or bits >= 0x680F94 -> 16), y (<0 or bits <
/// min_y -> 8, bits > max_y -> 4), x (<0 or bits < min_x -> 1, bits > max_x
/// -> 2). The upper/lower bounds are compared as signed float bit patterns.
#[allow(clippy::too_many_arguments)]
pub fn sub_5354f0_clip_flags(
    x: f32,
    y: f32,
    w: f32,
    min_x_bits: i32,
    max_x_bits: i32,
    min_y_bits: i32,
    max_y_bits: i32,
    max_w_bits: i32,
) -> u8 {
    if w < 0.0 || (w.to_bits() as i32) >= max_w_bits {
        return 16;
    }
    let mut flags = 0u8;
    if y < 0.0 || (y.to_bits() as i32) < min_y_bits {
        flags = 8;
    } else if (y.to_bits() as i32) > max_y_bits {
        flags = 4;
    }
    if x < 0.0 || (x.to_bits() as i32) < min_x_bits {
        flags |= 1;
    } else if (x.to_bits() as i32) > max_x_bits {
        flags |= 2;
    }
    flags
}

// ---------------------------------------------------------------------------
// 0x005400A0 — camera config quadrant sizes
// ---------------------------------------------------------------------------

/// `sub_5400A0` @ 0x005400A0: toggle/scale the four camera quadrant sizes.
///
/// `mode == 0` updates all four slots in order; modes 1..=4 update only the
/// slot `mode - 1`. Each update is `(old != 0 ? 0 : 4) * scale`. Other modes
/// leave the sizes untouched. `scale` is the `a1` argument (`v24`).
pub fn sub_5400a0_camera_toggle(mode: i32, scale: i32, dims: [i32; 4]) -> [i32; 4] {
    let mut out = dims;
    if mode == 0 {
        for value in &mut out {
            let next = if *value != 0 { 0 } else { 4 };
            *value = next * scale;
        }
    } else if (1..=4).contains(&mode) {
        let idx = (mode - 1) as usize;
        let next = if out[idx] != 0 { 0 } else { 4 };
        out[idx] = next * scale;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00543BA0 — particle quad size, expansion, colour and spawn gate
// ---------------------------------------------------------------------------

/// `sub_543BA0` @ 0x00543BA0: the particle sprite radius `v33`.
///
/// `v22 = base - z * base * k`; `v23 = v22 * 2.0`; the retail code takes
/// `max(v23, 1.0)` (negative results therefore clamp to 1.0).
pub fn sub_543ba0_quad_size(base: f32, z: f32, k: f32) -> f32 {
    let v22 = base - z * base * k;
    let v23 = v22 * 2.0f32;
    if v23 >= 1.0 {
        v23
    } else {
        1.0
    }
}

/// `sub_543BA0`: the four vertex positions built from the source point
/// `(x, y, z, w)` and radius `v33` — (x,y), (x+r,y), (x+r,y+r), (x,y+r).
pub fn sub_543ba0_quad(source: [f32; 4], radius: f32) -> [[f32; 4]; 4] {
    let [x, y, z, w] = source;
    [
        [x, y, z, w],
        [x + radius, y, z, w],
        [x + radius, y + radius, z, w],
        [x, y + radius, z, w],
    ]
}

/// `sub_543BA0`: replicate the low byte of `dword_8B1BD8` into all four
/// channels: `(v << 24) | (v << 16) | (v << 8) | v`.
pub fn sub_543ba0_gray_color(v: u32) -> u32 {
    let b = v & 0xFF;
    (b << 24) | (b << 16) | (b << 8) | b
}

/// `sub_543BA0`: which spawn path a particle takes.
/// 2 = force-reset path (`-3.0 < z < 0.0`), 1 = quad path (`0 < z <= max`
/// and `byte20 == 0`), 0 = skip.
pub fn sub_543ba0_spawn_path(z: f32, max_z: f32, byte20: u8) -> u8 {
    if z > -3.0 && z < 0.0 {
        2
    } else if z > 0.0 && z <= max_z && byte20 == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00544280 — particle trail smoothing and third-quad offset
// ---------------------------------------------------------------------------

/// `sub_544280` @ 0x00544280: smooth the previous stored (x,y) toward the new
/// particle position when byte `+9` is set, else snap to the new position.
/// Returns `(first_quad_xy, second_quad_xy)`; both are the raw point when the
/// history flag is clear.
pub fn sub_544280_smooth(
    has_history: bool,
    previous: (f32, f32),
    current: (f32, f32),
) -> ((f32, f32), (f32, f32)) {
    if has_history {
        let avg = (
            (current.0 + previous.0) * 0.5f32,
            (current.1 + previous.1) * 0.5f32,
        );
        (avg, current)
    } else {
        (current, current)
    }
}

/// `sub_544280`: the three quads share z/w; the third is a copy of the second
/// with `x += flt_5A9DF3` (2.0).
pub fn sub_544280_quads(
    has_history: bool,
    previous: (f32, f32),
    current: [f32; 4],
) -> [[f32; 4]; 3] {
    let (first, second) = sub_544280_smooth(has_history, previous, (current[0], current[1]));
    let q0 = [first.0, first.1, current[2], current[3]];
    let q1 = [second.0, second.1, current[2], current[3]];
    let q2 = [q1[0] + 2.0f32, q1[1], q1[2], q1[3]];
    [q0, q1, q2]
}

/// `sub_544280`: spawn eligibility mirroring `sub_543BA0` with the same
/// `-3.0 < z < 0.0` reset band and `0 < z <= max` quad band, plus the
/// `byte20 == 0` filter. 2 = reset, 1 = quad, 0 = skip.
pub fn sub_544280_spawn_path(z: f32, max_z: f32, byte20: u8) -> u8 {
    if z > -3.0 && z < 0.0 {
        2
    } else if z > 0.0 && z <= max_z && byte20 == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00544AF0 — swap-chain rectangle and window-mode transition selection
// ---------------------------------------------------------------------------

/// `sub_544AF0` @ 0x00544AF0: present rectangle setup. `v13 = [0,0,w-1,h-1]`;
/// the destination `v12` is `(x + w*factor, y + h*factor)` where `factor` is
/// `v22` (1 normally, 2 for the doubled present mode).
pub fn sub_544af0_rect(
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    factor: i32,
) -> ([i32; 4], [i32; 2]) {
    (
        [0, 0, width - 1, height - 1],
        [width * factor + x, height * factor + y],
    )
}

/// `sub_544AF0`: window-mode change decision (`v22` selection at lines 52-60).
/// Returns `Some((new_saved_8C1968, new_mode))` when the mode-1 path runs.
pub fn sub_544af0_window_change(
    mode_8c1984: i32,
    saved_8c1968: i32,
    value_5c596c: i32,
    flag_8c1980: i32,
) -> Option<(i32, i32)> {
    if mode_8c1984 == 1 && value_5c596c != saved_8c1968 {
        let new_mode = if flag_8c1980 != 0 { 2 } else { mode_8c1984 };
        Some((value_5c596c, new_mode))
    } else {
        None
    }
}

/// `sub_544AF0`: the factor chosen when the device is restored or the
/// rectangle is rebuilt: `dword_8C1980 != 0 ? 2 : 1`.
pub fn sub_544af0_restore_factor(flag_8c1980: i32) -> i32 {
    if flag_8c1980 != 0 {
        2
    } else {
        1
    }
}

/// `sub_544AF0`: the present-result classification used after the device
/// state call. `-2005532222` is the recoverable device-lost code that makes
/// the function call `+108`; a second failure of `-2005532085` is returned
/// unchanged, everything else falls into the `dword_8C1984 = 2` path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentOutcome {
    Ok,
    RecoverableDeviceLost,
    ReturnUnchanged,
    SetModeTwo,
}

/// `sub_544AF0`: classify a `+96` present/state HRESULT.
pub fn sub_544af0_classify_present(hr: i32) -> PresentOutcome {
    match hr {
        0 => PresentOutcome::Ok,
        -2_005_532_222 => PresentOutcome::RecoverableDeviceLost,
        -2_005_532_085 => PresentOutcome::ReturnUnchanged,
        _ => PresentOutcome::SetModeTwo,
    }
}

// ---------------------------------------------------------------------------
// 0x0054FED0 — device init: capability bytes and message bit flags
// ---------------------------------------------------------------------------

/// Mutable sub-fields of the `sub_54FED0` device state (`v1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeviceInitBits {
    pub f1076: u8,
    pub f1077: u8,
    pub f1078: u8,
    pub f1079: u8,
    pub f1122: u8,
    pub f1124: u8,
    pub f1126: u8,
    pub f1127: u8,
}

/// `sub_54FED0` @ 0x0054FED0: derive `BYTE1(v2)` message bits from adapter
/// capability bytes and the persistent device state.
///
/// `cap_bit4` is `(v20 & 0x10) != 0`, `cap_bit3` is `(v19 & 8) != 0`,
/// `default_instance` is `v1 == &dword_9ED650`. Returns `Err(())` for the
/// invalid `f1079 > 2` early error path.
pub fn sub_54fed0_message_bits(
    state: &mut DeviceInitBits,
    cap_bit4: bool,
    cap_bit3: bool,
    default_instance: bool,
) -> Result<u8, ()> {
    if state.f1079 != 0 {
        if state.f1079 > 2 {
            return Err(());
        }
    } else {
        state.f1079 = 1;
    }
    state.f1124 = u8::from(cap_bit4);
    state.f1126 = u8::from(cap_bit3);
    let mut msg = 0u8;
    let v6 = state.f1122;
    if v6 != 0 {
        state.f1078 = 0;
        state.f1077 = 1;
        state.f1079 = 2;
        msg = 42;
        state.f1127 = 1;
    } else if state.f1078 != 0 {
        state.f1076 = 1;
        state.f1077 = 1;
    }
    if default_instance {
        msg |= 2;
    }
    if state.f1127 > 1 {
        let v7 = state.f1077 != 0 || state.f1076 != 0;
        if (state.f1124 != 0 || state.f1126 == 0) && (state.f1122 != 0 || !v7) {
            msg |= 0x40;
        } else {
            msg |= 8;
        }
    }
    Ok(msg)
}

// ---------------------------------------------------------------------------
// 0x00555C10 — tiled screen-scroll clipper
// ---------------------------------------------------------------------------

/// Geometry produced by `sub_555C10` @ 0x00555C10 after validating `a6` and
/// `byte_5C448C`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollClipGeometry {
    /// `v8`: 1 for mode 0, 2 for modes 1..=3
    pub step: i32,
    pub x0: i32,
    pub x1: i32,
    pub y0: i32,
    pub y1: i32,
    /// `v13 = (x1 - x0) / (2*v8)`
    pub v13: i32,
    /// wrapped `a4` after clipping
    pub wrapped_a4: i32,
    /// `v24 = a3 / 2`
    pub half_a3: i32,
    /// `v13 < 2` early-zero return
    pub early_zero: bool,
}

/// `sub_555C10`: validation + clipping arithmetic. `parity` is the sum of the
/// three global bytes before `& 3`. Err(-1) is the bad `a6`, Err(-2) the bad
/// `byte_5C448C`.
#[allow(clippy::too_many_arguments)]
pub fn sub_555c10_geometry(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    byte_5c448c: u8,
    parity: u8,
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
) -> Result<ScrollClipGeometry, i32> {
    let v8 = if a6 != 0 {
        if !(1..=3).contains(&a6) {
            return Err(-1);
        }
        2
    } else {
        1
    };
    if byte_5c448c != 15 && byte_5c448c != 16 {
        return Err(-2);
    }
    let base = a1 & !1;
    let v10 = (((parity & 3) >> 1) as i32) | base;
    let mut x0 = v10;
    let mut x1 = v10 + a3 * v8;
    let mut y0 = a2;
    let mut y1 = v8 * a5 + a2;
    let v24 = a3 / 2;
    let mut v26 = a4;
    if x0 < min_x {
        let v11 = (min_x - x0 + 2 * v8 - 1) / (2 * v8);
        x0 += v11 * 2 * v8;
        v26 = 4 * v11 + a4;
    }
    if x1 > max_x {
        x1 = max_x;
    }
    if y0 < min_y {
        let v12 = (min_y - y0 + v8 - 1) / v8;
        y0 += v12 * v8;
        v26 += 4 * v24 * v12;
    }
    if y1 > max_y {
        y1 = max_y;
    }
    let v13 = (x1 - x0) / (2 * v8);
    Ok(ScrollClipGeometry {
        step: v8,
        x0,
        x1,
        y0,
        y1,
        v13,
        wrapped_a4: v26,
        half_a3: v24,
        early_zero: v13 < 2,
    })
}

// ---------------------------------------------------------------------------
// 0x00574EE0 — console path parser character classification and limits
// ---------------------------------------------------------------------------

/// `sub_574EE0` @ 0x00574EE0: console/command-line character sanitiser.
/// Control bytes below 0x20 become `_`; decimal digits are remembered as the
/// start of a numeric token. Returns `(stored_char, is_digit)`.
pub fn sub_574ee0_char(c: u8) -> (u8, bool) {
    if c < 0x20 {
        (95, false)
    } else if !(0x30..=0x39).contains(&c) {
        (c, false)
    } else {
        (c, true)
    }
}

/// `sub_574EE0`: the loop terminator. With `failed` (dword_5C39FC) set the
/// return is -3, otherwise -1 when the time budget is exhausted or index
/// reaches 41 (`v2 >= 41` after the increment).
pub fn sub_574ee0_loop_exit(elapsed: i32, budget: i32, failed: bool, index: i32) -> Option<i32> {
    if failed || elapsed >= budget || index >= 41 {
        Some(if failed { -3 } else { -1 })
    } else {
        None
    }
}

/// `sub_574EE0`: the numeric-token handoff condition. The path is accepted
/// only when a numeric run was started (`v20 != nullptr`), the last byte was
/// not a digit (`v16 == 0`), and at least one option matched
/// (`dword_5C79A4 != 0`).
pub fn sub_574ee0_number_accepted(
    has_digit_start: bool,
    last_is_digit: bool,
    have_any_match: bool,
) -> bool {
    has_digit_start && !last_is_digit && have_any_match
}

// ---------------------------------------------------------------------------
// 0x004B1BA0 — magnifier grid: wrap, UV, flat/barrel-projected quad
// ---------------------------------------------------------------------------

/// The retail barrel distortion constant `v30 = 226.95035` and its square
/// `v26 = v30 * v30`.
pub const SUB_4B1BA0_K: f32 = 226.95035;
pub const SUB_4B1BA0_K2: f32 = SUB_4B1BA0_K * SUB_4B1BA0_K;

/// `sub_4B1BA0` @ 0x004B1BA0: horizontal texture scroll wrap.
/// Negative inputs wrap as `1280 - (|v| % 1280)`, then every value is
/// shifted by `-416`. (Note `-1280` wraps to `1280`, not 0, like the code.)
pub fn sub_4b1ba0_wrap(mut v: i32) -> i32 {
    if v < 0 {
        v = -v % 1280;
        v = 1280 - v;
    } else {
        v %= 1280;
    }
    v - 416
}

/// `sub_4B1BA0`: the 16x16-cell UV quad for loop counters `(m, k)`.
/// `u1` is clamped to `0.99804688` (dbl_598713), `v1` is not clamped.
/// Returns `[u0, v0, u1, v1]`.
pub fn sub_4b1ba0_uv(m: i32, k: i32) -> [f32; 4] {
    let u0 = m as f32 * 0.0625f32;
    let mut u1 = u0 + 0.0625f32;
    if u1 > 0.998_046_88f32 {
        u1 = 0.998_046_88f32;
    }
    let v0 = k as f32 * 0.0625f32;
    [u0, v0, u1, v0 + 0.0625f32]
}

/// `sub_4B1BA0`: the visibility interval of a grid column `v40`:
/// `-(v24/2 + 16) <= v40 <= v24/2`.
pub fn sub_4b1ba0_x_visible(v40: i32, v24: i32) -> bool {
    -(v24 / 2 + 16) <= v40 && v24 / 2 >= v40
}

/// The four corners `(x0,y0),(x1,y0),(x1,y2),(x0,y2)` of a lens-grid cell.
/// `flat` is `(dword_8287C0 & 1) != 0`; the non-flat branch multiplies by
/// `K / sqrt(K^2 - v^2)` (and adds 0.5 to the flat y2 only).
pub fn sub_4b1ba0_cell_quad(x: f32, y: f32, scale: f32, cx: f32, cy: f32, flat: bool) -> [f32; 4] {
    let x1 = x + 16.0f32;
    let y1 = y + 16.0f32;
    if flat {
        [
            x * scale + cx,
            y * scale + cy,
            x1 * scale + cx,
            y1 * scale + cy + 0.5f32,
        ]
    } else {
        let project = |v: f32| -> f32 { v * SUB_4B1BA0_K / (SUB_4B1BA0_K2 - v * v).sqrt() * scale };
        [
            project(x) + cx,
            project(y) + cy,
            project(x1) + cx,
            project(y1) + cy,
        ]
    }
}

// ---------------------------------------------------------------------------
// 0x004B9DF0 — signed percentage bar and alpha/base-color selection
// ---------------------------------------------------------------------------

/// `sub_4B9DF0` @ 0x004B9DF0: signed bar value from the stored ratio.
/// `v13 = quantize(0.01, x)`; `v14 = -(0.5 - v13) * 2.0 * 100.0`; add
/// +/-0.005; truncate to int. Range is -100..=100.
pub fn sub_4b9df0_percent(ratio_bits: u32) -> i32 {
    let ratio = f32::from_bits(ratio_bits);
    let v13 = sub_4b92c0_quantize(0.009_999_999_8, ratio);
    let v14 = -(0.5f32 - v13) * 2.0f32 * 100.0f32;
    let biased = if v14 >= 0.0 {
        v14 + 0.004_999_999_9f32
    } else {
        v14 + -0.004_999_999_9f32
    };
    biased as i32
}

/// `sub_4B9DF0`: the alpha byte (`v21`) selection. `Option::None` marks the
/// `sub_4AA380` branch that depends on an unmodelled ranking helper.
pub fn sub_4b9df0_alpha(
    f89: u8,
    f90: u8,
    f91: u8,
    sub_4aa050: bool,
    mode_dword_8287c0: bool,
) -> Option<u8> {
    if f89 == 0 || sub_4aa050 {
        if f90 == 0 || mode_dword_8287c0 {
            Some(255)
        } else {
            Some(f91)
        }
    } else {
        None
    }
}

/// `sub_4B9DF0`: base color word `v28` combining the mode bits and alpha.
pub fn sub_4b9df0_base_color(flag_bit0: bool, v11_nonzero: bool, alpha: u8) -> u32 {
    let a = u32::from(alpha) << 24;
    if flag_bit0 {
        0x0090_8080 | a
    } else if v11_nonzero {
        a | 0x00FF_FFFF
    } else {
        3_471_829 | a
    }
}

// ---------------------------------------------------------------------------
// 0x0045B4C0 — collision pair: flags, friction damp, spin and impulses
// ---------------------------------------------------------------------------

fn sub_45b4c0_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub_45b4c0_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `sub_45B4C0` @ 0x0045B4C0: the pair flag bytes `v79`/`v83` collapse to zero
/// only when both sides are non-zero.
pub fn sub_45b4c0_pair_flags(flag_a: u8, flag_b: u8) -> (u8, u8) {
    if flag_a != 0 && flag_b != 0 {
        (0, 0)
    } else {
        (flag_a, flag_b)
    }
}

/// `sub_45B4C0`: aging of component 6 when the `word420` flag is clear:
/// `field6 += -0.30656251311302185` (`flt_5938F9`).
pub fn sub_45b4c0_damp(field6: f32, word420: u16) -> f32 {
    if word420 == 0 {
        field6 + -0.306_562_513_113_021_85f32
    } else {
        field6
    }
}

/// `sub_45B4C0`: `v90 = 1.0 / (a1[8] + a2[8])` (inverse mass sum).
pub fn sub_45b4c0_inv_mass_sum(mass_a: f32, mass_b: f32) -> f32 {
    1.0f32 / (mass_a + mass_b)
}

/// `sub_45B4C0`: the `v82`/`v81` contact weight for one side.
/// `None` when that side's flag is set (the branch does not run).
pub fn sub_45b4c0_contact_weight(
    inv_sum: f32,
    own_mass: f32,
    own_flag: u8,
    other_flag: u8,
) -> Option<f32> {
    if own_flag != 0 {
        None
    } else if other_flag != 0 {
        Some(1.0)
    } else {
        Some(inv_sum * own_mass)
    }
}

/// Intermediate pair quantities from the `sub_45B4C0` contact block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionPairMath {
    /// `v56..58`: `a.spin + cross(point-b.pos, point-a.pos)`
    pub spin_a: [f32; 3],
    /// `v62..64`: `b.spin + cross(spin_a, point-b.pos)`
    pub spin_b: [f32; 3],
    /// `v47..49`: `(spin_a - spin_b) * a.mass`
    pub impulse_a: [f32; 3],
    /// `v65..67`: `(spin_b - spin_a) * b.mass`
    pub impulse_b: [f32; 3],
    /// `v71..73`: `b.pos - a.pos`
    pub position_delta: [f32; 3],
    /// `v90`
    pub inv_mass_sum: f32,
}

/// `sub_45B4C0`: the cross-product/impulse block in the exact decompiled
/// order, with `a_angvel` = `a[5..7]`, `b_angvel` = `b[5..7]`, `a_mass` =
/// `a[8]`, `b_mass` = `b[8]`. (`b[22..24] * 2pi` feeds only the later
/// `sub_45AB20` call and is not part of these temporaries.)
#[allow(clippy::too_many_arguments)]
pub fn sub_45b4c0_spin_and_impulse(
    a_pos: [f32; 3],
    a_angvel: [f32; 3],
    a_mass: f32,
    b_pos: [f32; 3],
    b_angvel: [f32; 3],
    b_mass: f32,
    point: [f32; 3],
) -> CollisionPairMath {
    let r_a = sub_45b4c0_sub(point, a_pos);
    let r_b = sub_45b4c0_sub(point, b_pos);
    let cross1 = sub_45b4c0_cross(r_b, r_a);
    let spin_a = [
        cross1[0] + a_angvel[0],
        cross1[1] + a_angvel[1],
        cross1[2] + a_angvel[2],
    ];
    let cross2 = sub_45b4c0_cross(spin_a, r_b);
    let spin_b = [
        cross2[0] + b_angvel[0],
        cross2[1] + b_angvel[1],
        cross2[2] + b_angvel[2],
    ];
    let diff = sub_45b4c0_sub(spin_a, spin_b);
    CollisionPairMath {
        spin_a,
        spin_b,
        impulse_a: [diff[0] * a_mass, diff[1] * a_mass, diff[2] * a_mass],
        impulse_b: [-diff[0] * b_mass, -diff[1] * b_mass, -diff[2] * b_mass],
        position_delta: sub_45b4c0_sub(b_pos, a_pos),
        inv_mass_sum: 1.0f32 / (a_mass + b_mass),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} != {b} (eps {eps})");
    }

    fn bits(v: f32) -> u32 {
        v.to_bits()
    }

    #[test]
    fn sub_413550_speech_parameters() {
        assert_eq!(
            sub_413550_speech_params(0, 0, 0, false),
            SpeechParams {
                command: 5,
                volume: 115,
                rate: 64,
                pitch: 49152,
                bank: SpeechBankTable::VariantNormal
            }
        );
        assert_eq!(
            sub_413550_speech_params(0, 4, 16, false).bank,
            SpeechBankTable::VariantSpecial
        );
        let cop = sub_413550_speech_params(1, 3, 0, false);
        assert_eq!(cop.command, 5);
        assert_eq!(cop.volume, 127);
        assert_eq!(cop.rate, 80);
        assert_eq!(cop.pitch, 0x3FFF);
        assert_eq!(cop.bank, SpeechBankTable::Indexed(11));
        assert_eq!(
            sub_413550_speech_params(1, 3, 0, true).bank,
            SpeechBankTable::Indexed(23)
        );
        assert_eq!(sub_413550_speech_params(1, 7, 15, false).rate, 64);
        assert_eq!(
            sub_413550_speech_params(1, 7, 15, false).bank,
            SpeechBankTable::Indexed(24)
        );
        assert_eq!(
            sub_413550_speech_params(5, 5, 0, false).bank,
            SpeechBankTable::Indexed(12)
        );
        assert_eq!(
            sub_413550_speech_params(2, 0, 0, true),
            SpeechParams {
                command: 6,
                volume: 127,
                rate: 64,
                pitch: 0,
                bank: SpeechBankTable::VariantSpecial
            }
        );
    }

    #[test]
    fn sub_437770_sector_and_cursor() {
        assert_eq!(sub_437770_successor_sector(3, 4), Some(4));
        assert_eq!(sub_437770_successor_sector(4, 4), None);
        assert_eq!(sub_437770_successor_sector(-1, 4), Some(0));
        assert_eq!(sub_437770_sector_dword_offset(Some(2)), 756);
        assert_eq!(sub_437770_sector_dword_offset(Some(0)), 0);
        assert_eq!(sub_437770_sector_dword_offset(None), 0);
        assert_eq!(sub_437770_align_cursor(0x1000, 3), 0x1060);
        assert_eq!(sub_437770_align_cursor(0x1010, 1), 0x1040);
    }

    #[test]
    fn sub_439fe0_quad_and_scan_order() {
        let quad = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert!(sub_439fe0_quad_contains(true, &quad, [5.0, 5.0]));
        assert!(!sub_439fe0_quad_contains(true, &quad, [15.0, 5.0]));
        assert!(!sub_439fe0_quad_contains(true, &quad, [5.0, 11.0]));
        assert!(!sub_439fe0_quad_contains(true, &quad, [-1.0, 5.0]));
        assert!(sub_439fe0_quad_contains(true, &quad, [10.0, 5.0]));
        assert!(sub_439fe0_quad_contains(true, &quad, [0.0, 0.0]));
        assert!(!sub_439fe0_quad_contains(false, &quad, [5.0, 5.0]));
        assert_eq!(sub_439fe0_scan_order(1, 4), vec![1, 2, 0, 3, 4]);
        assert_eq!(sub_439fe0_scan_order(0, 2), vec![0, 1, 2]);
    }

    #[test]
    fn sub_4448d0_speed_and_camera_copy() {
        assert_eq!(sub_4448d0_speed_multiplier(0, false, 0.0, false, 1.25), 1.0);
        close(
            sub_4448d0_speed_multiplier(1, false, 0.0, false, 1.25),
            0.8,
            1e-7,
        );
        assert_eq!(sub_4448d0_speed_multiplier(4, false, 0.0, false, 1.25), 1.0);
        close(
            sub_4448d0_speed_multiplier(4 | 0x20, false, 0.0, true, 1.25),
            1.1,
            1e-7,
        );
        assert_eq!(
            sub_4448d0_speed_multiplier(4 | 0x20, false, 0.0, false, 1.25),
            1.0
        );
        assert_eq!(sub_4448d0_speed_multiplier(4, true, 2.5, true, 1.25), 2.5);
        assert!(!sub_4448d0_camera_vectors_copied(4, 0));
        assert!(sub_4448d0_camera_vectors_copied(4, 2));
        assert!(sub_4448d0_camera_vectors_copied(0, 0));
    }

    #[test]
    fn sub_44f530_truncate_and_mask() {
        assert_eq!(sub_44f530_truncate_len(119), 119);
        assert_eq!(sub_44f530_truncate_len(120), 120);
        assert_eq!(sub_44f530_truncate_len(130), 120);
        assert_eq!(sub_44f530_slot_mask(&[0, 3, 7, 40]), 0b1000_1001);
        assert_eq!(sub_44f530_slot_mask(&[0, -1, 1]), 1);
        assert_eq!(sub_44f530_slot_mask(&[8]), 0);
        assert_eq!(sub_44f530_slot_mask(&[33]), 2);
        assert_eq!(sub_44f530_slot_mask(&[2; 12]), 4);
    }

    #[test]
    fn sub_454e60_fade_plan_and_step() {
        let early = sub_454e60_fade_plan([1, 1, 1, 1]);
        assert!(early.early_exit);
        assert_eq!(early.first, FadeBranch::Skip);
        let zero = sub_454e60_fade_plan([0, 0, 0, 0]);
        assert!(zero.all_zero);
        assert!(!zero.early_exit);
        let p = sub_454e60_fade_plan([1, 0, 0, 0]);
        assert_eq!((p.first, p.second), (FadeBranch::Pair, FadeBranch::Pair));
        let p = sub_454e60_fade_plan([0, 0, 1, 0]);
        assert_eq!((p.first, p.second), (FadeBranch::Update, FadeBranch::Pair));
        let p = sub_454e60_fade_plan([0, 1, 0, 0]);
        assert_eq!((p.first, p.second), (FadeBranch::Pair, FadeBranch::Update));
        let p = sub_454e60_fade_plan([1, 1, 0, 1]);
        assert_eq!((p.first, p.second), (FadeBranch::Skip, FadeBranch::Pair));
        assert_eq!(sub_454e60_fade_step(0, bits(0.0)), 1.0);
        assert_eq!(sub_454e60_fade_step(0, bits(1.0)), 0.25);
        close(sub_454e60_fade_step(0, bits(0.5)), 0.625, 1e-6);
        assert_eq!(sub_454e60_fade_step(0, bits(2.0)), 0.25);
        assert_eq!(sub_454e60_fade_step(-1, bits(0.0)), 0.25);
        close(sub_454e60_fade_step(0, bits(-1.0)), 1.75, 1e-6);
    }

    #[test]
    fn sub_4a3810_laps_and_tally() {
        let mut laps = [5, 5, 7];
        let bonus = sub_4a3810_normalize_laps(3, &mut laps);
        assert_eq!(laps, [3, 5, 6]);
        assert_eq!(bonus, vec![180, 300, 360]);
        let mut laps = [2, 1];
        assert_eq!(sub_4a3810_normalize_laps(2, &mut laps), vec![120, 60]);
        let mut laps = [9];
        assert_eq!(sub_4a3810_normalize_laps(1, &mut laps), vec![60]);
        assert_eq!(sub_4a3810_tally(&[0, 1, 2, 2, 9]), [1, 1, 2, 1]);
    }

    fn nav_state(
        selected: i32,
        page_value: i32,
        top: i32,
        bottom: i32,
        subpopup: bool,
    ) -> NavState {
        NavState {
            selected,
            pointer: selected,
            page_value,
            page_size: 0,
            top,
            bottom,
            subpopup,
        }
    }

    fn nav_input<'a>(key: u16, count: i32, available: Option<&'a [i16]>) -> NavInput<'a> {
        NavInput {
            key,
            count,
            mode_flag: false,
            available,
            popup_remembered: 0,
            callback_present: true,
            field36_hi: 0,
            field38_hi: 0,
            field40_hi: 0,
        }
    }

    #[test]
    fn sub_4b10b0_navigation_state_machine() {
        let st = nav_state(2, 5, 0, 4, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x5000, 10, None));
        assert_eq!(out.handled, 2);
        assert_eq!(out.state.selected, 3);
        assert_eq!(out.state.page_size, 5);
        assert_eq!((out.state.top, out.state.bottom), (0, 4));
        assert_eq!(out.list_xy, Some((0, 56)));
        assert!(!out.callback);

        let st = nav_state(4, 5, 0, 4, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x5000, 10, None));
        assert_eq!(out.state.selected, 5);
        assert_eq!((out.state.top, out.state.bottom), (1, 5));
        assert_eq!(out.list_xy, Some((0, 72)));

        let st = nav_state(3, 2, 0, 1, false);
        let out = sub_4b10b0_navigate(&st, &nav_input(13, 10, None));
        assert!(out.state.subpopup);
        assert!(out.audio && out.refresh);
        assert_eq!((out.state.top, out.state.bottom), (2, 3));
        assert_eq!(out.list_xy, Some((0, 24)));

        let st = nav_state(4, 8, 0, 7, true);
        let mut input = nav_input(13, 10, Some(&[1; 10]));
        input.mode_flag = true;
        input.popup_remembered = 9;
        let out = sub_4b10b0_navigate(&st, &input);
        assert_eq!(out.handled, 2);
        assert!(!out.state.subpopup);
        assert!(out.audio && out.refresh);
        assert!(out.callback);
        assert_eq!(out.state.pointer, 4);

        let st = nav_state(4, 8, 0, 7, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(27, 10, None));
        assert_eq!(out.handled, 2);
        assert!(!out.state.subpopup);
        assert!(out.audio && out.refresh);

        let st = nav_state(4, 8, 0, 7, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(13, 10, None));
        assert!(!out.state.subpopup);

        let avail = [0i16, 0, 1, 0, 0, 1];
        let st = nav_state(2, 5, 0, 4, false);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x4D00, 6, Some(&avail)));
        assert_eq!(out.state.selected, 5);
        assert_eq!(out.state.pointer, 5);
        assert!(out.callback);
        assert_eq!(out.list_xy, None);

        let st = nav_state(2, 5, 0, 4, false);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x4B00, 6, Some(&avail)));
        assert_eq!(out.state.selected, 5);

        let st = nav_state(2, 5, 2, 6, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x4800, 10, None));
        assert_eq!(out.state.selected, 1);
        assert_eq!((out.state.top, out.state.bottom), (1, 5));

        let st = nav_state(4, 3, 3, 5, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x4900, 10, None));
        assert_eq!(out.state.selected, 1);
        assert_eq!((out.state.top, out.state.bottom), (0, 2));
        assert_eq!(out.list_xy, Some((0, 24)));

        let st = nav_state(1, 3, 0, 2, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x5100, 10, None));
        assert_eq!(out.state.selected, 4);
        assert_eq!((out.state.top, out.state.bottom), (3, 5));
        assert_eq!(out.list_xy, Some((0, 24)));

        let st = nav_state(2, 5, 0, 4, true);
        let out = sub_4b10b0_navigate(&st, &nav_input(0x9999, 10, None));
        assert_eq!(out.handled, 0);
        assert_eq!(out.state.page_size, 5);
        assert_eq!(out.state.selected, st.selected);
    }

    #[test]
    fn sub_4bbc50_quantize_and_percent() {
        close(sub_4b92c0_quantize(0.01, 0.4567), 0.46, 1e-6);
        assert_eq!(sub_4bbc50_percent(bits(0.4567)), 46);
        assert_eq!(sub_4bbc50_percent(bits(0.0)), 0);
        assert_eq!(sub_4bbc50_percent(bits(1.0)), 100);
        assert_eq!(sub_4bbc50_percent(bits(1.5)), 100);
        assert_eq!(sub_4bbc50_percent(bits(-0.1)), 0);
        assert_eq!(sub_4bbc50_percent(bits(0.999)), 100);
    }

    #[test]
    fn sub_4c95a0_normalize_and_blur() {
        let mut grid = [128.0f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID];
        sub_4c95a0_normalize(&mut grid);
        for v in grid {
            close(v, 127.5, 1e-5);
        }
        let mut g = [0.0f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID];
        g[0] = 200.0;
        sub_4c95a0_normalize(&mut g);
        close(g[0], 223.125, 1e-4);
        let mut g2 = [0.0f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID];
        g2[1] = 64.0;
        sub_4c95a0_normalize(&mut g2);
        close(g2[1], 37.343_88, 1e-3);

        let mut b = [128.0f32; SUB_4C95A0_GRID * SUB_4C95A0_GRID];
        b[0] = 255.0;
        sub_4c95a0_blur(&mut b, 255.0);
        close(b[0], 255.0, 1e-6);
        close(b[1], 133.682_88, 1e-3);
    }

    #[test]
    fn sub_4e8ec0_center_and_accumulator() {
        assert_eq!(sub_4e8ec0_center(640, 480, 100, 50, false), (270, 215));
        assert_eq!(sub_4e8ec0_center(640, 480, 100, 50, true), (220, 190));
        assert_eq!(sub_4e8ec0_center(800, 600, 50, 40, false), (375, 280));
        let mut st = (0i32, 0u16);
        assert_eq!(sub_4e8ec0_step(&mut st, 1), 0);
        assert_eq!(st, (0, 1));
        let mut st = (0i32, 0u16);
        for _ in 0..4 {
            sub_4e8ec0_step(&mut st, 32768);
        }
        assert_eq!(st, (2, 0));
        let mut st = (0i32, 0u16);
        assert_eq!(sub_4e8ec0_step(&mut st, 65536), 1);
        assert_eq!(sub_4e8ec0_step(&mut st, 65536), 2);
    }

    #[test]
    fn sub_4eb320_write_accounting() {
        let mut s = StreamWriteState {
            done: false,
            expected_total: 5,
            buffer: Vec::new(),
            written: 0,
            has_file: false,
            finalize_called: false,
        };
        assert_eq!(sub_4eb320_write(&mut s, b"abc", true), 0);
        assert_eq!(s.written, 3);
        assert!(!s.done);
        assert_eq!(s.buffer, b"abc");
        assert_eq!(sub_4eb320_write(&mut s, b"de", true), 0);
        assert_eq!(s.written, 5);
        assert!(s.done && s.finalize_called);
        assert_eq!(s.buffer, b"abcde");
        assert_eq!(sub_4eb320_write(&mut s, b"x", true), 0);
        assert_eq!(s.written, 5);

        let mut f = StreamWriteState {
            done: false,
            expected_total: 4,
            buffer: Vec::new(),
            written: 0,
            has_file: true,
            finalize_called: false,
        };
        assert_eq!(sub_4eb320_write(&mut f, b"ab", true), 0);
        assert_eq!((f.written, f.has_file), (2, true));
        assert_eq!(sub_4eb320_write(&mut f, b"cd", true), 0);
        assert_eq!(f.written, 4);
        assert!(!f.has_file);
        assert!(f.finalize_called);

        let mut g = StreamWriteState {
            done: false,
            expected_total: 4,
            buffer: Vec::new(),
            written: 0,
            has_file: true,
            finalize_called: false,
        };
        assert_eq!(sub_4eb320_write(&mut g, b"ab", false), -1);
        assert!(g.done);
        assert!(!g.has_file);
        assert_eq!(g.written, 0);
    }

    #[test]
    fn sub_503820_descriptor_dump() {
        let entries = [Some(()), Some(()), None, Some(())];
        assert_eq!(sub_503820_descriptor_count(&entries), 2);
        assert_eq!(
            sub_503820_decode(0, &[1, 0, 0, 0, 255, 255, 255, 255], 2),
            vec![1.0, -1.0]
        );
        assert_eq!(sub_503820_decode(1, &[7, 250], 2), vec![7.0, 250.0]);
        assert_eq!(sub_503820_decode(2, &[1, 0, 0, 255], 2), vec![1.0, -256.0]);
        let half = 0.5f32.to_le_bytes();
        let minus_two = (-2.0f32).to_le_bytes();
        let mut fb = Vec::from(half);
        fb.extend_from_slice(&minus_two);
        assert_eq!(sub_503820_decode(4, &fb, 2), vec![0.5, -2.0]);
        assert_eq!(
            sub_503820_decode(5, &[0, 0, 1, 0, 0, 128, 255, 255], 2),
            vec![1.0, -0.5]
        );
        assert_eq!(sub_503820_joined_allocation(&["ab", "c"]), 5);
    }

    #[test]
    fn sub_50ce40_contact_classification() {
        assert!(!sub_50ce40_gate(0.099));
        assert!(sub_50ce40_gate(0.1));
        assert!(sub_50ce40_gate(0.25));
        assert_eq!(
            sub_50ce40_fixed_to_world([65536, -65536, 32768]),
            [1.0, -1.0, 0.5]
        );
        let r = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        assert_eq!(
            sub_50ce40_transform_point([1.0, 2.0, 3.0], &r, [10.0, 20.0, 30.0]),
            [12.0, 26.0, 42.0]
        );
        let r2 = [0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_50ce40_transform_point([1.0, 2.0, 3.0], &r2, [10.0, 20.0, 30.0]),
            [12.0, 21.0, 33.0]
        );
        assert_eq!(
            sub_50ce40_contact_class(11.0, 10.0, 2.0, 5.0, 8.0, 1.0),
            None
        );
        assert_eq!(
            sub_50ce40_contact_class(9.0, 10.0, 2.0, 5.0, 8.0, 1.0),
            Some(3)
        );
        assert_eq!(
            sub_50ce40_contact_class(6.0, 10.0, 2.0, 5.0, 8.0, 1.0),
            Some(2)
        );
        assert_eq!(
            sub_50ce40_contact_class(3.0, 10.0, 2.0, 5.0, 8.0, 1.0),
            Some(1)
        );
        assert_eq!(
            sub_50ce40_contact_class(1.0, 10.0, 2.0, 5.0, 8.0, 1.0),
            Some(0)
        );
        assert_eq!(
            sub_50ce40_contact_class(9.0, 10.0, 2.0, 5.0, 8.0, 1.5),
            Some(2)
        );
    }

    #[test]
    fn sub_50d6f0_blend_and_clamp() {
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 0),
            [200, 100, 0]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 256),
            [0, 50, 255]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 128),
            [100, 75, 127]
        );
        assert_eq!(
            sub_50d6f0_mix_color([200, 100, 0], [0, 50, 255], 64),
            [150, 87, 63]
        );
        assert_eq!(sub_50d6f0_clamp_byte(-1), 0);
        assert_eq!(sub_50d6f0_clamp_byte(128), 128);
        assert_eq!(sub_50d6f0_clamp_byte(256), 255);
        assert_eq!(sub_50d6f0_clamp_tone(126), 127);
        assert_eq!(sub_50d6f0_clamp_tone(127), 127);
        assert_eq!(sub_50d6f0_clamp_tone(300), 255);
    }

    #[test]
    fn sub_51d4f0_gauge_layout() {
        assert_eq!(
            sub_51d4f0_layout(640, 480, 64, 32),
            GaugeLayout {
                left: 288,
                top: 224,
                inner_left: 272,
                inner_right: 368,
                upper: 208,
                lower: 272
            }
        );
        assert_eq!(
            sub_51d4f0_layout(800, 600, 48, 20),
            GaugeLayout {
                left: 376,
                top: 290,
                inner_left: 364,
                inner_right: 436,
                upper: 280,
                lower: 320
            }
        );
    }

    #[test]
    fn sub_51fc50_result_flags() {
        let mut f = ResultFlags::default();
        sub_51fc50_scan_first(&[3, 1, 6, 0], &mut f);
        assert_eq!(
            f,
            ResultFlags {
                has_position_one: true,
                has_position_six: true,
                finished_third: 1,
                has_second_list_racer: false
            }
        );
        let mut f = ResultFlags::default();
        sub_51fc50_scan_second(&[(1, 6), (0, 1)], &mut f);
        assert!(f.has_position_six && f.has_position_one && f.has_second_list_racer);
        let mut f = ResultFlags::default();
        sub_51fc50_scan_first(&[2, 4], &mut f);
        assert_eq!(f.finished_third, 0);
        sub_51fc50_finalize(&mut f, false, 0);
        assert!(f.has_position_six);
        let mut f = ResultFlags::default();
        sub_51fc50_finalize(&mut f, true, 0);
        assert!(!f.has_position_six);
        let mut f = ResultFlags::default();
        sub_51fc50_finalize(&mut f, true, 3);
        assert!(f.has_position_six);
        let mut f = ResultFlags::default();
        sub_51fc50_scan_first(&[3], &mut f);
        sub_51fc50_finalize(&mut f, false, 0);
        assert!(!f.has_position_six);
    }

    #[test]
    fn sub_52e5e0_window_scroll() {
        let st = ListWindowState {
            selected: 2,
            page_size: 5,
            scroll: 0,
            label: 4,
            last_time: 0,
        };
        let (r, audio) = sub_52e5e0_window(st, 4, 10, true, Some(&[1; 12]), 100);
        assert_eq!(r.selected, 4);
        assert!(!audio);
        let (r, audio) = sub_52e5e0_window(st, 4, 10, false, Some(&[1; 12]), 100);
        assert_eq!(r.selected, 2);
        assert!(!audio);
        let (r, audio) = sub_52e5e0_window(st, -1, 10, false, None, 100);
        assert_eq!((r.selected, r.scroll, r.label, r.last_time), (4, 4, 8, 100));
        assert!(audio);
        let (r, audio) = sub_52e5e0_window(st, 5, 10, false, None, 100);
        assert_eq!((r.selected, r.scroll, r.label), (1, -3, 1));
        assert!(audio);
        let (r, audio) = sub_52e5e0_window(
            ListWindowState {
                last_time: 90,
                ..st
            },
            5,
            10,
            false,
            None,
            100,
        );
        assert_eq!(
            r,
            ListWindowState {
                last_time: 90,
                ..st
            }
        );
        assert!(!audio);
    }

    #[test]
    fn sub_5354f0_grid_quad_and_flags() {
        assert_eq!(
            sub_5354f0_grid_origin(100.0, 32.0, 10.0, 5.0, 1.0, 2.0, true, false),
            (-58.5, -78.0)
        );
        assert_eq!(
            sub_5354f0_cell_quad(1.0, 10.0, 20.0, 0.0, 0, 0, 100.0, 200.0),
            [110.0, 111.0, 111.0, 110.0, 220.0, 220.0, 221.0, 221.0]
        );
        let q = sub_5354f0_cell_quad(
            1.0,
            10.0,
            20.0,
            std::f32::consts::FRAC_PI_2,
            0,
            0,
            100.0,
            200.0,
        );
        let exp = [80.0, 80.0, 79.0, 79.0, 210.0, 211.0, 211.0, 210.0];
        for i in 0..8 {
            close(q[i], exp[i], 1e-4);
        }
        let min_x = 0.0f32.to_bits() as i32;
        let max_x = 640.0f32.to_bits() as i32;
        let min_y = 0.0f32.to_bits() as i32;
        let max_y = 480.0f32.to_bits() as i32;
        let max_w = 1.0f32.to_bits() as i32;
        assert_eq!(
            sub_5354f0_clip_flags(100.0, 100.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            0
        );
        assert_eq!(
            sub_5354f0_clip_flags(100.0, 100.0, 1.0, min_x, max_x, min_y, max_y, max_w),
            16
        );
        assert_eq!(
            sub_5354f0_clip_flags(100.0, 100.0, -0.1, min_x, max_x, min_y, max_y, max_w),
            16
        );
        assert_eq!(
            sub_5354f0_clip_flags(-1.0, 100.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            1
        );
        assert_eq!(
            sub_5354f0_clip_flags(700.0, 100.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            2
        );
        assert_eq!(
            sub_5354f0_clip_flags(100.0, -1.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            8
        );
        assert_eq!(
            sub_5354f0_clip_flags(100.0, 500.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            4
        );
        assert_eq!(
            sub_5354f0_clip_flags(700.0, 500.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            6
        );
        assert_eq!(
            sub_5354f0_clip_flags(-1.0, -1.0, 0.5, min_x, max_x, min_y, max_y, max_w),
            9
        );
    }

    #[test]
    fn sub_5400a0_camera_toggle_numeric() {
        let dims = [1, 0, 5, 0];
        assert_eq!(sub_5400a0_camera_toggle(0, 3, dims), [0, 12, 0, 12]);
        assert_eq!(sub_5400a0_camera_toggle(1, 3, dims), [0, 0, 5, 0]);
        assert_eq!(sub_5400a0_camera_toggle(2, 3, dims), [1, 12, 5, 0]);
        assert_eq!(sub_5400a0_camera_toggle(3, 3, dims), [1, 0, 0, 0]);
        assert_eq!(sub_5400a0_camera_toggle(4, 3, dims), [1, 0, 5, 12]);
        assert_eq!(sub_5400a0_camera_toggle(7, 3, dims), dims);
        assert_eq!(sub_5400a0_camera_toggle(0, 0, dims), [0, 0, 0, 0]);
    }

    #[test]
    fn sub_543ba0_particle_helpers() {
        close(sub_543ba0_quad_size(2.0, 0.2, 0.5), 3.6, 1e-6);
        assert_eq!(sub_543ba0_quad_size(1.0, 0.9, 0.8), 1.0);
        let q = sub_543ba0_quad([10.0, 20.0, 30.0, 40.0], 3.6);
        close(q[0][0], 10.0, 0.0);
        close(q[1][0], 13.6, 1e-6);
        close(q[2][1], 23.6, 1e-6);
        close(q[3][1], 23.6, 1e-6);
        assert_eq!((q[2][2], q[2][3]), (30.0, 40.0));
        assert_eq!(sub_543ba0_gray_color(0xAB), 0xABAB_ABAB);
        assert_eq!(sub_543ba0_spawn_path(-1.0, 2.0, 0), 2);
        assert_eq!(sub_543ba0_spawn_path(-3.0, 2.0, 0), 0);
        assert_eq!(sub_543ba0_spawn_path(-2.5, 2.0, 0), 2);
        assert_eq!(sub_543ba0_spawn_path(0.5, 2.0, 0), 1);
        assert_eq!(sub_543ba0_spawn_path(0.5, 2.0, 1), 0);
        assert_eq!(sub_543ba0_spawn_path(3.0, 2.0, 0), 0);
        assert_eq!(sub_543ba0_spawn_path(0.0, 2.0, 0), 0);
    }

    #[test]
    fn sub_544280_smoothing_and_quads() {
        assert_eq!(
            sub_544280_smooth(true, (1.0, 2.0), (5.0, 6.0)),
            ((3.0, 4.0), (5.0, 6.0))
        );
        assert_eq!(
            sub_544280_smooth(false, (1.0, 2.0), (5.0, 6.0)),
            ((5.0, 6.0), (5.0, 6.0))
        );
        let q = sub_544280_quads(true, (1.0, 2.0), [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(q[0], [3.0, 4.0, 7.0, 8.0]);
        assert_eq!(q[1], [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(q[2], [7.0, 6.0, 7.0, 8.0]);
        let q = sub_544280_quads(false, (1.0, 2.0), [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(q[0], [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(q[1], [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(q[2], [7.0, 6.0, 7.0, 8.0]);
        assert_eq!(sub_544280_spawn_path(-1.0, 2.0, 0), 2);
        assert_eq!(sub_544280_spawn_path(0.5, 2.0, 0), 1);
        assert_eq!(sub_544280_spawn_path(0.5, 2.0, 1), 0);
    }

    #[test]
    fn sub_544af0_rect_and_modes() {
        assert_eq!(
            sub_544af0_rect(640, 480, 10, 20, 2),
            ([0, 0, 639, 479], [1290, 980])
        );
        assert_eq!(sub_544af0_window_change(1, 5, 7, 0), Some((7, 1)));
        assert_eq!(sub_544af0_window_change(1, 5, 7, 1), Some((7, 2)));
        assert_eq!(sub_544af0_window_change(0, 5, 7, 0), None);
        assert_eq!(sub_544af0_window_change(1, 5, 5, 1), None);
        assert_eq!(sub_544af0_window_change(2, 5, 7, 1), None);
        assert_eq!(sub_544af0_restore_factor(0), 1);
        assert_eq!(sub_544af0_restore_factor(1), 2);
        assert_eq!(sub_544af0_classify_present(0), PresentOutcome::Ok);
        assert_eq!(
            sub_544af0_classify_present(-2_005_532_222),
            PresentOutcome::RecoverableDeviceLost
        );
        assert_eq!(
            sub_544af0_classify_present(-2_005_532_085),
            PresentOutcome::ReturnUnchanged
        );
        assert_eq!(sub_544af0_classify_present(-1), PresentOutcome::SetModeTwo);
    }

    #[test]
    fn sub_54fed0_device_message_bits() {
        let mut s = DeviceInitBits::default();
        assert_eq!(sub_54fed0_message_bits(&mut s, false, false, false), Ok(0));
        assert_eq!(s.f1079, 1);
        assert_eq!((s.f1124, s.f1126), (0, 0));
        let mut s = DeviceInitBits::default();
        assert_eq!(sub_54fed0_message_bits(&mut s, false, false, true), Ok(2));

        let mut s = DeviceInitBits {
            f1122: 1,
            ..DeviceInitBits::default()
        };
        assert_eq!(sub_54fed0_message_bits(&mut s, false, false, false), Ok(42));
        assert_eq!((s.f1078, s.f1077, s.f1079, s.f1127), (0, 1, 2, 1));
        let mut s = DeviceInitBits {
            f1122: 1,
            ..DeviceInitBits::default()
        };
        assert_eq!(sub_54fed0_message_bits(&mut s, false, false, true), Ok(42));

        let mut s = DeviceInitBits {
            f1079: 2,
            f1127: 2,
            ..DeviceInitBits::default()
        };
        assert_eq!(
            sub_54fed0_message_bits(&mut s, true, false, false),
            Ok(0x40)
        );
        let mut s = DeviceInitBits {
            f1079: 2,
            f1127: 2,
            ..DeviceInitBits::default()
        };
        assert_eq!(sub_54fed0_message_bits(&mut s, false, true, false), Ok(8));
        let mut s = DeviceInitBits {
            f1079: 2,
            f1127: 2,
            f1122: 1,
            ..DeviceInitBits::default()
        };
        assert_eq!(sub_54fed0_message_bits(&mut s, false, false, false), Ok(42));
        assert_eq!(s.f1127, 1);
        let mut s = DeviceInitBits {
            f1079: 3,
            ..DeviceInitBits::default()
        };
        assert_eq!(
            sub_54fed0_message_bits(&mut s, false, false, false),
            Err(())
        );
    }

    #[test]
    fn sub_555c10_scroll_clip_geometry() {
        assert_eq!(
            sub_555c10_geometry(100, 0, 20, 99, 4, 4, 15, 0, 0, 1000, 0, 1000),
            Err(-1)
        );
        assert_eq!(
            sub_555c10_geometry(100, 0, 20, 99, 4, 0, 14, 0, 0, 1000, 0, 1000),
            Err(-2)
        );
        assert_eq!(
            sub_555c10_geometry(100, 0, 20, 99, 4, 0, 15, 0, 0, 1000, 0, 1000),
            Ok(ScrollClipGeometry {
                step: 1,
                x0: 100,
                x1: 120,
                y0: 0,
                y1: 4,
                v13: 10,
                wrapped_a4: 99,
                half_a3: 10,
                early_zero: false
            })
        );
        let g = sub_555c10_geometry(100, 0, 20, 99, 4, 0, 15, 2, 0, 1000, 0, 1000).unwrap();
        assert_eq!((g.x0, g.x1), (101, 121));
        let g = sub_555c10_geometry(100, 0, 20, 99, 4, 1, 15, 0, 0, 1000, 0, 1000).unwrap();
        assert_eq!((g.step, g.x0, g.x1, g.y1, g.v13), (2, 100, 140, 8, 10));
        let g = sub_555c10_geometry(100, 0, 20, 0, 4, 0, 15, 0, 106, 140, 2, 100).unwrap();
        assert_eq!(
            (g.x0, g.x1, g.y0, g.y1, g.v13, g.wrapped_a4),
            (106, 120, 2, 4, 7, 92)
        );
        let g = sub_555c10_geometry(100, 0, 2, 0, 4, 0, 15, 0, 0, 1000, 0, 1000).unwrap();
        assert!(g.early_zero);
        assert_eq!(g.v13, 1);
    }

    #[test]
    fn sub_574ee0_console_parser_helpers() {
        assert_eq!(sub_574ee0_char(0x1f), (95, false));
        assert_eq!(sub_574ee0_char(0x20), (32, false));
        assert_eq!(sub_574ee0_char(b'5'), (b'5', true));
        assert_eq!(sub_574ee0_char(b'9'), (b'9', true));
        assert_eq!(sub_574ee0_char(b':'), (b':', false));
        assert_eq!(sub_574ee0_char(b'A'), (b'A', false));
        assert_eq!(sub_574ee0_loop_exit(0, 10, false, 0), None);
        assert_eq!(sub_574ee0_loop_exit(10, 10, false, 0), Some(-1));
        assert_eq!(sub_574ee0_loop_exit(0, 0, true, 0), Some(-3));
        assert_eq!(sub_574ee0_loop_exit(0, 10, false, 41), Some(-1));
        assert_eq!(sub_574ee0_loop_exit(0, 10, false, 40), None);
        assert!(sub_574ee0_number_accepted(true, false, true));
        assert!(!sub_574ee0_number_accepted(true, true, true));
        assert!(!sub_574ee0_number_accepted(true, false, false));
        assert!(!sub_574ee0_number_accepted(false, false, true));
    }

    #[test]
    fn sub_4b1ba0_lens_grid_helpers() {
        assert_eq!(sub_4b1ba0_wrap(0), -416);
        assert_eq!(sub_4b1ba0_wrap(1), -415);
        assert_eq!(sub_4b1ba0_wrap(1279), 863);
        assert_eq!(sub_4b1ba0_wrap(1280), -416);
        assert_eq!(sub_4b1ba0_wrap(-1), 863);
        assert_eq!(sub_4b1ba0_wrap(-1280), 864);
        assert_eq!(sub_4b1ba0_wrap(-1281), 863);
        let uv = sub_4b1ba0_uv(0, 0);
        assert_eq!(uv, [0.0, 0.0, 0.0625, 0.0625]);
        let uv = sub_4b1ba0_uv(15, 15);
        assert_eq!(uv[0], 0.9375);
        assert_eq!(uv[1], 0.9375);
        close(uv[2], 0.998_046_9, 1e-7);
        assert_eq!(uv[3], 1.0);
        assert!(sub_4b1ba0_x_visible(-336, 640));
        assert!(sub_4b1ba0_x_visible(320, 640));
        assert!(!sub_4b1ba0_x_visible(-337, 640));
        assert!(!sub_4b1ba0_x_visible(321, 640));
        assert_eq!(
            sub_4b1ba0_cell_quad(10.0, 20.0, 0.5, 100.0, 200.0, true),
            [105.0, 210.0, 113.0, 218.5]
        );
        let q = sub_4b1ba0_cell_quad(10.0, 20.0, 0.5, 100.0, 200.0, false);
        let exp = [105.004_86, 210.039_06, 113.086_16, 218.230_82];
        for i in 0..4 {
            close(q[i], exp[i], 2e-3);
        }
    }

    #[test]
    fn sub_4b9df0_percent_and_colors() {
        assert_eq!(sub_4b9df0_percent(bits(0.75)), 50);
        assert_eq!(sub_4b9df0_percent(bits(0.25)), -50);
        assert_eq!(sub_4b9df0_percent(bits(0.4567)), -8);
        assert_eq!(sub_4b9df0_percent(bits(0.0)), -100);
        assert_eq!(sub_4b9df0_percent(bits(1.0)), 100);
        assert_eq!(sub_4b9df0_alpha(0, 0, 100, false, false), Some(255));
        assert_eq!(sub_4b9df0_alpha(1, 0, 100, true, false), Some(255));
        assert_eq!(sub_4b9df0_alpha(1, 1, 100, true, false), Some(100));
        assert_eq!(sub_4b9df0_alpha(1, 1, 100, true, true), Some(255));
        assert_eq!(sub_4b9df0_alpha(1, 0, 100, false, false), None);
        assert_eq!(sub_4b9df0_base_color(true, false, 0xAA), 0xAA90_8080);
        assert_eq!(sub_4b9df0_base_color(false, true, 0xAA), 0xAAFF_FFFF);
        assert_eq!(
            sub_4b9df0_base_color(false, false, 0xAA),
            (0xAAu32 << 24) | 3_471_829
        );
    }

    #[test]
    fn sub_45b4c0_collision_pair_math() {
        assert_eq!(sub_45b4c0_pair_flags(1, 2), (0, 0));
        assert_eq!(sub_45b4c0_pair_flags(1, 0), (1, 0));
        assert_eq!(sub_45b4c0_pair_flags(0, 2), (0, 2));
        close(sub_45b4c0_damp(1.0, 0), 0.693_437_5, 1e-6);
        assert_eq!(sub_45b4c0_damp(1.0, 1), 1.0);
        close(sub_45b4c0_inv_mass_sum(2.0, 3.0), 0.2, 1e-7);
        close(
            sub_45b4c0_contact_weight(0.2, 2.0, 0, 0).unwrap(),
            0.4,
            1e-7,
        );
        assert_eq!(sub_45b4c0_contact_weight(0.2, 2.0, 0, 1), Some(1.0));
        assert_eq!(sub_45b4c0_contact_weight(0.2, 2.0, 1, 0), None);
        let m = sub_45b4c0_spin_and_impulse(
            [0.0, 0.0, 0.0],
            [0.1, 0.2, 0.3],
            2.0,
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            3.0,
            [0.5, 1.0, 0.0],
        );
        let ea = [0.1, 0.2, -0.7];
        let eb = [0.7, 0.35, 0.2];
        let ia = [-1.2, -0.3, -1.8];
        let ib = [1.8, 0.45, 2.7];
        for i in 0..3 {
            close(m.spin_a[i], ea[i], 1e-5);
            close(m.spin_b[i], eb[i], 1e-5);
            close(m.impulse_a[i], ia[i], 1e-5);
            close(m.impulse_b[i], ib[i], 1e-5);
        }
        assert_eq!(m.position_delta, [1.0, 0.0, 0.0]);
        close(m.inv_mass_sum, 0.2, 1e-7);
    }
}
