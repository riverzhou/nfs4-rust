//! Retail function alignment batch 259 (NFS4 4.50).
//!
//! The rows in `build/recon/ledger_snippets/p2-r107.md` map functions whose
//! names did not occur in the first column of the ledger, any Rust `fn`, or
//! another snippet.  Every implementation below is derived from the Hex-Rays
//! body or the disassembly fallback in `re/decompiled/all/`; tests pin the
//! numeric constants, branch predicates and formulas from that source.
//! Callbacks and foreign renderer state are represented by plain Rust
//! parameters so the deterministic core can be asserted in isolation.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00409600 — race event dispatcher
// ---------------------------------------------------------------------------

/// A bit can be claimed exactly once; a second call with the same bit fails.
pub fn sub_409600_try_claim(flags: &mut u32, bit: u32) -> bool {
    if *flags & bit != 0 {
        false
    } else {
        *flags |= bit;
        true
    }
}

/// `sub_409600` case 16: the table value of the active opponent class is
/// mapped to 0 (below 6), 1 (6..=7) or 2 (8 and above); the flipped table
/// order turns the result into `2 - v`.
pub fn sub_409600_case16_level(table_value: i32, flipped: bool) -> i32 {
    let mut level = if table_value >= 6 {
        if table_value <= 7 {
            1
        } else {
            2
        }
    } else {
        0
    };
    if flipped {
        level = 2 - level;
    }
    level
}

/// `sub_409600` case 27: the random table product `dword_5B2C48 *
/// dword_5B2C44`; the low word is stored back into `dword_5B2C44`, and the
/// high-byte product shifted right by 16 decides whether the option moves.
pub fn sub_409600_case27_product(multiplier: u16, value: u16, v16: u16) -> (u16, i32) {
    let product = (multiplier as u32).wrapping_mul(value as u32) & 0xFFFF_FFFF;
    let moved = (v16 as u32).wrapping_mul((product & 0x00FF_FF00) >> 8) >> 16;
    (product as u16, moved as i32)
}

/// `sub_409600` case 27: step of the selected option in the wrapped menu.
/// `cond` is `dword_7C4CF0 != ((player_flags & 2) == 0)`; the wrap branches
/// truncate to a 16-bit signed value.
pub fn sub_409600_case27_next(current: i32, limit: i32, cond: bool) -> i32 {
    if cond {
        if current + 10 < limit {
            current + 10
        } else {
            (current + 10 - limit) as i16 as i32
        }
    } else if current - 10 >= 0 {
        current - 10
    } else {
        (limit + current - 10) as i16 as i32
    }
}

// ---------------------------------------------------------------------------
// 0x0043CBA0 — per-vehicle record tuning table
// ---------------------------------------------------------------------------

/// Word stores made by `sub_43CBA0` for slot `index`, as `(offset, bits)`.
/// Fields not listed are zeroed by the surrounding initialization loop.
pub fn sub_43cba0_words(index: u32) -> Option<&'static [(u16, u32)]> {
    Some(match index {
        1 => &[
            (236, -1097229926i32 as u32),
            (240, 1053609165),
            (244, -1073741824i32 as u32),
            (248, 0),
            (80, 0),
            (224, 1),
            (228, 0),
            (204, 2),
            (212, 1069547520),
        ],
        2 => &[
            (236, 0),
            (240, 1056964608),
            (244, 1061158912),
            (80, 0),
            (224, 2),
            (228, 0),
            (204, 2),
            (212, 1069547520),
            (208, 0),
        ],
        3 => &[
            (236, 0),
            (240, 1069128090),
            (244, -1064304640i32 as u32),
            (252, 1048576000),
            (256, 1045220557),
            (80, 1025758986),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        4 => &[
            (236, 0),
            (240, 1067869798),
            (244, -1068498944i32 as u32),
            (252, 1048576000),
            (256, 0),
            (80, 1022739087),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        5 => &[
            (236, 0),
            (240, 1072064102),
            (244, -1062836634i32 as u32),
            (252, 1048576000),
            (256, 1045220557),
            (80, 1029785518),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        6 => &[
            (236, 0),
            (240, 0),
            (244, -1068708659i32 as u32),
            (252, 1048576000),
            (256, 1045220557),
            (80, 0),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        7 => &[
            (260, 1083808154),
            (264, 1070386381),
            (268, 1083808154),
            (272, 981668463),
            (276, u32::MAX),
            (280, 0),
            (284, 0),
            (80, 0),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        8 => &[
            (292, 1086324736),
            (320, 1),
            (312, 0),
            (316, 1045220557),
            (324, 1),
            (80, 0),
            (224, 0),
            (228, 0),
            (204, 0),
            (208, 1),
        ],
        9 => &[(80, 0), (224, 0), (228, 1), (204, 1), (208, 1)],
        10 => &[
            (236, 0x40000000),
            (240, 1054179590),
            (244, -1072064102i32 as u32),
            (352, 1040925590),
            (80, 1008981770),
            (224, 1),
            (228, 1),
            (204, 0),
        ],
        11 => &[
            (236, 0),
            (240, 0x40000000),
            (244, 1058642330),
            (352, 0),
            (80, 1043207291),
            (224, 0),
            (228, 1),
            (204, 1),
        ],
        12 => &[
            (236, -1071644672i32 as u32),
            (240, 1068071125),
            (244, -1071644672i32 as u32),
            (352, 0),
            (80, 1012202996),
            (224, 0),
            (228, 1),
            (204, 1),
        ],
        13 => &[
            (236, -1071644672i32 as u32),
            (240, 1068071125),
            (244, 1075838976),
            (352, 0),
            (80, 1012202996),
            (224, 0),
            (228, 1),
            (204, 1),
        ],
        14 => &[
            (344, 1069547520),
            (348, 1000593162),
            (320, 1),
            (324, 1),
            (80, 0),
            (224, 0),
            (228, 1),
            (204, 0),
            (208, 1),
        ],
        16 => &[
            (328, 0),
            (332, 4),
            (336, u32::MAX),
            (340, 0),
            (80, 0),
            (224, 0),
            (228, 0),
            (204, 0),
        ],
        17 => &[
            (328, 0),
            (332, 0),
            (336, u32::MAX),
            (340, 0),
            (80, 0),
            (224, 0),
            (228, 0),
            (204, 1),
            (208, 1),
        ],
        18 => &[(320, 1), (80, 0), (224, 0), (228, 0), (204, 0), (208, 1)],
        19 => &[
            (356, 0),
            (360, 1008981770),
            (364, 0),
            (368, 0),
            (80, 0),
            (224, 0),
            (228, 0),
            (204, 0),
            (208, 1),
        ],
        21 => &[(80, 975699968), (224, 0), (228, 1), (204, 1), (208, 1)],
        22 => &[
            (236, 0),
            (240, 1077936128),
            (244, -1054867456i32 as u32),
            (80, 975699968),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        23 => &[
            (260, 1083179008),
            (264, 1069547520),
            (268, 1083179008),
            (280, 0),
            (284, 0),
            (288, 0),
            (80, 0),
            (224, 0),
            (228, 1),
            (204, 1),
            (212, 1077936128),
            (208, 1),
        ],
        24 => &[
            (260, 1083808154),
            (264, 1070386381),
            (268, 1083808154),
            (280, 0),
            (284, 0),
            (80, 1022739087),
            (224, 0),
            (228, 1),
            (204, 1),
            (208, 1),
        ],
        _ => return None,
    })
}

/// Byte fields set to one by the per-case switch; the remaining bytes in
/// `+88..+120` stay zero.
pub fn sub_43cba0_one_bytes(index: u32) -> Option<&'static [u8]> {
    Some(match index {
        1 => &[105],
        2 => &[105],
        3 => &[92, 93, 94, 95, 99, 100, 101, 105, 109, 112],
        4 => &[91, 93, 94, 105, 109, 112],
        5 => &[91, 92, 94, 105, 109, 112],
        6 => &[91, 92, 93, 105, 109, 112],
        7 => &[99, 100, 101, 105],
        10 => &[],
        11 => &[91, 95, 100, 101, 105],
        12 => &[95, 99, 101, 105],
        13 => &[95, 99, 100, 105],
        16 => &[91, 92, 93, 94],
        24 => &[91, 92, 93, 94],
        0 | 15 | 20 | 25..=31 => return None,
        _ => &[],
    })
}

/// Look up a DWORD written for `index`; `flipped` selects case 16's
/// `dword_7C4CF0` branch (`332 = 5` instead of `4`).
pub fn sub_43cba0_field_bits(index: u32, offset: u16, flipped: bool) -> Option<u32> {
    if index == 16 && offset == 332 {
        return Some(if flipped { 5 } else { 4 });
    }
    sub_43cba0_words(index)?
        .iter()
        .find(|&&(o, _)| o == offset)
        .map(|&(_, b)| b)
}

// ---------------------------------------------------------------------------
// 0x004699E0 — recursive quad subdivision
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivideLeaf {
    /// A clip flag has bit `0x10`: delegate to `sub_455750`.
    ClipTree,
    /// A clip flag has bit `0x01`: draw through the guarded `706` path.
    Guarded,
    /// Draw directly through `dword_9E7FEC`.
    Direct,
}

/// Viewport inclusive bounds used by the projection clip-flag tests.
#[derive(Clone, Copy, Debug)]
pub struct ClipBounds {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub w_min: i32,
    pub w_max: i32,
}

/// Channel-wise floor average used for the four edge endpoints.
pub fn sub_4699e0_average_color(a: u32, b: u32) -> u32 {
    ((a >> 1) & 0x7F7F_7F7F) + ((b >> 1) & 0x7F7F_7F7F)
}

/// Midpoint of an edge: `(a + b) * half` for each component.
pub fn sub_4699e0_midpoint(a: [f32; 3], b: [f32; 3], half: f64) -> [f32; 3] {
    [
        ((a[0] as f64 + b[0] as f64) * half) as f32,
        ((a[1] as f64 + b[1] as f64) * half) as f32,
        ((a[2] as f64 + b[2] as f64) * half) as f32,
    ]
}

/// Division guard: a zero w becomes `0.000015259022` before `1 / w`.
pub fn sub_4699e0_inv_depth(w: f32) -> f32 {
    let w = if w.abs() == 0.0 { 0.000015259022 } else { w };
    1.0 / w
}

/// Clip flag byte from the projected x/y/w values.
pub fn sub_4699e0_clip_flag(x: f32, y: f32, w: f32, b: &ClipBounds) -> u8 {
    if w < 0.0 || (w as i32) >= b.w_max {
        return 16;
    }
    let mut flag = 0u8;
    if y < 0.0 || (y as i32) < b.y_min {
        flag = 8;
    } else if (y as i32) > b.y_max {
        flag = 4;
    }
    if x < 0.0 || (x as i32) < b.x_min {
        flag |= 1;
    } else if (x as i32) > b.x_max {
        flag |= 2;
    }
    flag
}

/// Which path a leaf takes depending on the four endpoint clip flags.
pub fn sub_4699e0_leaf_action(colors: [u32; 4]) -> SubdivideLeaf {
    if colors.iter().any(|c| c & 0x10 != 0) {
        SubdivideLeaf::ClipTree
    } else if colors.iter().any(|c| c & 0x01 != 0) {
        SubdivideLeaf::Guarded
    } else {
        SubdivideLeaf::Direct
    }
}

/// A quadrant is left alone if all three shared clip flags intersect with
/// the quadrant's own flag.  Otherwise `sub_4699E0` recurses into it.
pub fn sub_4699e0_needs_subdivide(own: u8, a: u8, b: u8, c: u8) -> bool {
    own & (a & b & c) == 0
}

/// The recursion is entered when the `sub_469940` bound is strictly
/// greater than the current level argument.
pub fn sub_4699e0_should_subdivide(bound: i32, level: i32) -> bool {
    bound > level
}

// ---------------------------------------------------------------------------
// 0x0048B890 — HUD option flag masks and derived indices
// ---------------------------------------------------------------------------

/// Apply one of the `|= mask` / `&= mask` updates to an option flag byte.
pub fn sub_48b890_apply(flag: u8, mask: u8, set: bool) -> u8 {
    if set {
        flag | mask
    } else {
        flag & !mask
    }
}

/// Two text ids written into the player-selection label (`sub_47F320`).
pub fn sub_48b890_player_text_ids(mode3: bool, cc8: bool, ccc: bool) -> [u16; 2] {
    if mode3 {
        [if cc8 { 969 } else { 968 }, if ccc { 972 } else { 971 }]
    } else {
        [968, 971]
    }
}

/// Derived globals written at the end of `sub_48B890`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudSelectionIndices {
    pub b1c: i32,
    pub b20: i32,
    pub b24: i32,
    pub b28: i32,
    pub b2c: i32,
    pub b30: i32,
    pub b34: i32,
    pub b38: i32,
}

/// The `v40` array of `sub_48B890` is a 96-byte record.  Only the fields
/// consulted by the tail arithmetic are passed in.
pub fn sub_48b890_indices(
    v39: bool,
    v41: bool,
    v40_2: i32,
    v40_3: i32,
    v40_4: i32,
    v40_5: i32,
    v40_6: i32,
    v40_7: i32,
    v40_8: i32,
    v40_9: i32,
    v40_10: i32,
    v40_12: i32,
    v40_20: i32,
    v40_21: i32,
    v40_22: i32,
    v40_23: i32,
) -> HudSelectionIndices {
    let b1c = if v40_22 == 4 {
        if v40_4 != 0 {
            5
        } else {
            0
        }
    } else if v40_2 != 0 {
        v40_22 + 1
    } else {
        0
    };
    let b20 = if v40_20 == 2 {
        if v40_5 != 0 {
            3
        } else {
            0
        }
    } else if v40_3 != 0 {
        v40_20 + 1
    } else {
        0
    };
    let b38 = if v40_7 != 0 { v40_23 + 1 } else { 0 };
    let b28 = i32::from(v40_8 != 0);
    let (b2c, b30) = if v41 {
        (0, i32::from(v40_10 != 0))
    } else {
        (i32::from(v40_9 != 0), 0)
    };
    let b34 = if v40_12 != 0 { v40_21 + 1 } else { 0 };
    let b24 = if v39 { 0 } else { i32::from(v40_6 != 0) };
    HudSelectionIndices {
        b1c,
        b20,
        b24,
        b28,
        b2c,
        b30,
        b34,
        b38,
    }
}

// ---------------------------------------------------------------------------
// 0x0048F190 — menu page parser bookkeeping
// ---------------------------------------------------------------------------

const SUB_48F190_MAX_PAGES: usize = 2000;

fn sub_48f190_eq_ascii(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Case-insensitive scan used before accepting a page name.
pub fn sub_48f190_find_existing(items: &[String], needle: &str) -> Option<usize> {
    items.iter().position(|s| sub_48f190_eq_ascii(s, needle))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuBegin {
    /// `a2 != 0`: the 2000 entry table is reset, last index is set to -1
    /// and the new page is appended at index 0.
    Reset,
    /// `a2 == 0` and the name is already present: no page is added.
    Duplicate(usize),
    /// `a2 == 0` and the name is new: appended at the current count.
    Append(usize),
}

/// The opening bookkeeping of `sub_48F190`; `count` saturates at 2000 pages.
pub fn sub_48f190_begin(reload: bool, items: &[String], needle: &str) -> MenuBegin {
    if reload {
        return MenuBegin::Reset;
    }
    if let Some(i) = sub_48f190_find_existing(items, needle) {
        return MenuBegin::Duplicate(i);
    }
    MenuBegin::Append(items.len())
}

/// A nested page is appended for a `NextMenu` entry (kind 6) whose link is
/// non-empty and whose name is not yet in the page table.
pub fn sub_48f190_should_add_next_menu(
    item_kind: i32,
    is_nextmenu: bool,
    link_non_empty: bool,
    already_present: bool,
) -> bool {
    item_kind == 6 && is_nextmenu && link_non_empty && !already_present
}

/// Position fields of one generated `PlayPan` row in the menu array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayPanicRow {
    pub word40: u16,
    pub low42: u16,
    pub w98: u16,
    pub w9a: u16,
    pub w9e: u16,
    pub w9c: u16,
    pub wa0: u16,
    pub wa2: i16,
    pub wa4: u16,
    pub wa6: u16,
    pub wa8: u16,
    pub w8c: u16,
}

/// Exact literal stores made while adding the two `PlayPan` rows.
pub fn sub_48f190_playpanic_row() -> PlayPanicRow {
    PlayPanicRow {
        word40: 209,
        low42: 146,
        w98: 338,
        w9a: 250,
        w9e: 151,
        w9c: 1,
        wa0: 146,
        wa2: -16,
        wa4: 321,
        wa6: 17,
        wa8: 16,
        w8c: 1,
    }
}

/// Page count growth: the list never exceeds 2000 entries.
pub fn sub_48f190_push_page(count: usize) -> usize {
    if count < SUB_48F190_MAX_PAGES {
        count + 1
    } else {
        count
    }
}

// ---------------------------------------------------------------------------
// 0x0049B540 — test-drive style menu return values
// ---------------------------------------------------------------------------

/// Case 1 return value selected by the active test mode and item index.
pub fn sub_49b540_case1_result(mode: i32, item: i32) -> Option<i32> {
    match mode {
        1 => match item {
            0 => Some(45),
            1 => Some(70),
            2 => Some(100),
            3 => Some(72),
            4 => Some(77),
            5 => Some(75),
            _ => None,
        },
        3 => match item {
            0 => Some(45),
            1 | 3 => Some(70),
            2 => Some(95),
            4 => Some(72),
            5 => Some(86),
            _ => None,
        },
        _ => match item {
            0 => Some(45),
            1 => Some(70),
            2 => Some(100),
            3 => Some(72),
            4 | 5 => Some(75),
            _ => None,
        },
    }
}

/// Direct constants returned for `a1` 2, 3 and 4.
pub fn sub_49b540_direct(case_id: i32) -> Option<i32> {
    match case_id {
        2 => Some(5),
        3 => Some(6),
        4 => Some(30),
        _ => None,
    }
}

/// Width table used by case 5 to center labels: `[5, 3, 3, 5, 5, 5]`.
pub fn sub_49b540_width(index: usize) -> i32 {
    [5, 3, 3, 5, 5, 5][index]
}

/// Label x position: width 5 rows use `x + width / 2`; the other rows use
/// `x + 3`.
pub fn sub_49b540_cursor_x(index: usize, x: i32) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    let width = sub_49b540_width(index);
    Some(if width == 5 { x + width / 2 } else { x + 3 })
}

/// Case 7's item to action argument mapping; item 2 keeps the old value in
/// the decompiler and is therefore not represented.
pub fn sub_49b540_case7_arg(item: i32) -> Option<i32> {
    match item {
        0 => Some(1),
        1 => Some(2),
        2 => None,
        3 => Some(4),
        4 => Some(5),
        5 => Some(7),
        _ => Some(0),
    }
}

/// Case 9 returns 1 only when the save-count check is at least two.
pub fn sub_49b540_case9_result(count: i32) -> i32 {
    i32::from(count >= 2)
}

// ---------------------------------------------------------------------------
// 0x004B8160 — background task state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamStep {
    pub state408: i32,
    pub event412: i32,
    pub result: i32,
    pub clear_active: bool,
    pub call_enter_helper: bool,
    pub set_index_neg1: bool,
    pub copy_228_to_236: bool,
    pub copy_228_to_232: bool,
    pub call_b6820: bool,
    pub call_b8bb0: bool,
}

impl StreamStep {
    fn new(state: i32, event: i32) -> Self {
        Self {
            state408: state,
            event412: event,
            result: 1,
            clear_active: false,
            call_enter_helper: false,
            set_index_neg1: false,
            copy_228_to_236: false,
            copy_228_to_232: false,
            call_b6820: false,
            call_b8bb0: false,
        }
    }
}

/// `sub_4B8160` with its four predicate callbacks supplied by the caller.
///
/// `state` is `*(task + 408)` and `event` is `*(task + 412)`.  `callback_ok`
/// is the `(*(int (**)(int))(a1 + 268))(a1)` result; `inner_ok` abstracts
/// the per-state `sub_4B72xx`/`sub_4B76xx` helpers.  `ready` is
/// `sub_554440() != 0`, `cond6` is `sub_4B7D70(a1) != 0`, `cond7` is
/// `sub_4B7B40(a1, v2) != 0` and `cond8` is `sub_4B7CF0(a1) != 0`.
pub fn sub_4b8160_step(
    state: i32,
    callback_ok: bool,
    inner_ok: bool,
    event: i32,
    ready: impl Fn() -> bool,
    cond6: impl Fn() -> bool,
    cond7: impl Fn() -> bool,
    cond8: impl Fn() -> bool,
) -> StreamStep {
    let mut out: StreamStep;
    match state {
        0..=4 => {
            if !(callback_ok && inner_ok) {
                let mut s = StreamStep::new(state, event);
                s.result = 0;
                s.clear_active = true;
                s.call_enter_helper = true;
                return s;
            }
            if state == 0 {
                out = StreamStep::new(2, event);
            } else {
                out = StreamStep::new(0, state);
            }
        }
        5 => {
            // The original always falls through to state 7 / event 0 here.
            return StreamStep::new(7, 0);
        }
        6 | 7 | 8 => {
            if !callback_ok {
                let mut s = StreamStep::new(state, event);
                s.result = 0;
                s.clear_active = true;
                return s;
            }
            out = StreamStep::new(0, state);
        }
        _ => out = StreamStep::new(state, event),
    }
    let current_event = out.event412;
    match current_event {
        1 => {
            if ready() {
                out.state408 = 3;
                out.event412 = 0;
            }
        }
        2 => {
            if ready() {
                out.state408 = 4;
                out.event412 = 0;
            }
        }
        3 => {
            if ready() {
                out.state408 = 5;
                out.event412 = 0;
            }
        }
        4 | 5 => {
            if ready() {
                out.state408 = 7;
                out.event412 = 0;
            }
        }
        6 => {
            if cond6() {
                out.state408 = 8;
                out.event412 = 0;
                out.set_index_neg1 = true;
            }
        }
        7 => {
            if cond7() {
                out.state408 = 9;
                out.event412 = 0;
                out.call_b8bb0 = true;
            }
        }
        8 => {
            out.copy_228_to_236 = true;
            if cond8() {
                out.state408 = 0;
                out.event412 = 0;
                out.copy_228_to_232 = true;
                out.call_b6820 = true;
                out.clear_active = true;
            }
        }
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004CD930 — ambient effect particle bookkeeping
// ---------------------------------------------------------------------------

/// Two running phases wrap only after the sum passes `1.0`.
pub fn sub_4cd930_phase_wrap(value: f32, step: f32) -> f32 {
    let next = value + step;
    if next > 1.0 {
        0.0
    } else {
        next
    }
}

/// `(int)v` clamped into `0..=12` (the negative check happens after the
/// truncating cast).
pub fn sub_4cd930_clamp_level(v: f32) -> i32 {
    let level = v as i32;
    if level >= 0 {
        if level <= 12 {
            level
        } else {
            12
        }
    } else {
        0
    }
}

/// One active-life tick: decrement the counter and advance the phase.
pub fn sub_4cd930_age_tick(life: &mut i32, phase: &mut f32, step: f32) {
    if *life != 0 {
        *life -= 1;
        *phase += step;
    }
}

/// Randomized spawn values of the 30-entry slot table:
/// lifetime `(rand & 0x3F) + 64`, initial phase `67.5`, countdown
/// `12 - rand % 5`, and a 1-in-8 flag `(rand & 7) == 0`.
pub fn sub_4cd930_spawn(rand: u32) -> (i32, f32, i32, bool) {
    let life = (rand & 0x3F) as i32 + 64;
    let speed = 67.5f32;
    let countdown = 12 - (rand % 5) as i32;
    let flag = rand & 7 == 0;
    (life, speed, countdown, flag)
}

/// The 3-entry spark table uses `(rand & 0x3F) + 96` for the initial
/// countdown and `12 - rand % 5` for the reuse delay.
pub fn sub_4cd930_spark_spawn(rand: u32) -> (i32, i32) {
    ((rand & 0x3F) as i32 + 96, 12 - (rand % 5) as i32)
}

/// Center offset of the random spark jitter: `rand % 1500 - 750`.
pub fn sub_4cd930_jitter(rand: u32) -> i32 {
    (rand % 1500) as i32 - 750
}

/// The spawn loop halves its probability accumulator after each slot.
pub fn sub_4cd930_halve_probability(probability: i32) -> i32 {
    probability >> 1
}

// ---------------------------------------------------------------------------
// 0x004E1F10 — projected sprite guard and rotation quad
// ---------------------------------------------------------------------------

/// The depth guard compares IEEE-754 bit patterns against
/// `0x3F800000` (1.0) and `0x43800000` (256.0): `SLODWORD(v48)`.
pub fn sub_4e1f10_depth_ok(depth: f32) -> bool {
    let bits = depth.to_bits() as i32;
    (1065353216..=1132462080).contains(&bits)
}

/// `1 / depth`, with the shared zero guard, then the retail `× dbl_599FB7`
/// (`1.05`).  The decompiled body computes `v51 = (float)(1.0 / v48)` and
/// stores `(float)((double)v51 * dbl_599FB7)` (004E1F10 lines 95-98), so the
/// reciprocal is first rounded to f32 and only then multiplied in double
/// before the final f32 store.  The two-step rounding is required by the
/// pairfinal tick 559 depths: `0x436E2E2D` gives `0x3B907489` (dump rhw),
/// while an unrounded `1.05/depth` gives `0x3B90748A`.
pub fn sub_4e1f10_inv_depth(depth: f32) -> f32 {
    let depth = if depth.abs() == 0.0 {
        0.000015259022
    } else {
        depth
    };
    let inv = 1.0f32 / depth;
    (f64::from(inv) * 1.05) as f32
}

/// `256 - round_to_nearest_even(depth)`, shifted left eight and saturated to
/// the high byte when the shifted value reaches `0x10000`.
///
/// The retail conversion is `fld [depth]` at 0x004E2197 followed by
/// `fistp [esp]` at 0x004E21A2 with the default x87 control word (no
/// `fnstcw`/`fldcw` around it), so the cast rounds to nearest-even instead of
/// truncating.  Pairfinal tick 559 confirms the rounding: depth
/// 86.89417266845703 (bits `0x42ADC9D1`) gives `256 - 87 = 169`, which scales
/// colour `0xffe0e027` to `0xa8939319`; truncation would use 170 and produce
/// `0xa9949419`, which no captured descriptor has.
pub fn sub_4e1f10_alpha_scale(depth: f32) -> u16 {
    let v54 = 256 - depth.round_ties_even() as i32;
    let shifted = v54 << 8;
    if shifted >= 0x10000 {
        0xFF00
    } else {
        shifted as u16
    }
}

/// Rotated corner offsets: four `(x, y)` pairs in a flat 8-float array.
pub fn sub_4e1f10_apply_quad_offsets(mut xy: [f32; 8], dx: f32, dy: f32) -> [f32; 8] {
    xy[0] -= dx;
    xy[1] += dy;
    xy[2] += dy;
    xy[3] += dx;
    xy[4] += dx;
    xy[5] -= dy;
    xy[6] -= dy;
    xy[7] -= dx;
    xy
}

// ---------------------------------------------------------------------------
// 0x00509BE0 — render vertex setup and buffer reservation
// ---------------------------------------------------------------------------

/// `result + 312` and `result + 308` must both be non-null before the
/// routine does any work.
pub fn sub_509be0_should_draw(has_model: bool, has_frame: bool) -> bool {
    has_model && has_frame
}

/// A zero w field is replaced by the literal bits `931135616` before the
/// reciprocal is computed.
pub fn sub_509be0_force_depth_bits(w_bits: u32) -> u32 {
    if w_bits & 0x7FFF_FFFF == 0 {
        931135616
    } else {
        w_bits
    }
}

/// The two reservations advance the cursor by 159 and 163 bytes, each
/// rounded down to a 32-byte boundary, and fail when the cursor moves past
/// `base + limit`.
pub fn sub_509be0_reserve(cursor: usize, base: usize, limit: usize) -> Option<usize> {
    let first = (cursor + 159) & !0x1F;
    if first - base > limit {
        return None;
    }
    let second = (first + 163) & !0x1F;
    if second - base > limit {
        return None;
    }
    Some(second)
}

/// Each of the four copied corners has `flt_5BEE58` added to its y field.
pub fn sub_509be0_shift_quad_y(mut y: [f32; 4], delta: f32) -> [f32; 4] {
    for v in &mut y {
        *v += delta;
    }
    y
}

// ---------------------------------------------------------------------------
// 0x0051C6D0 — main loop timer accounting
// ---------------------------------------------------------------------------

/// The frame period is doubled, and a late tick adds one before the capture
/// point is replaced.  Return the new `dword_853B30`.
pub fn sub_51c6d0_next_period(
    now: i32,
    previous_now: i32,
    period: i32,
    previous_period: i32,
) -> i32 {
    let mut next = period.wrapping_mul(2);
    if now.wrapping_sub(previous_now) > period.wrapping_mul(2).wrapping_sub(previous_period) {
        next = next.wrapping_add(1);
    }
    next
}

/// When the clock advanced by more than 16 the capture point is moved to
/// the current value instead of replaying the whole backlog.
pub fn sub_51c6d0_clamp_backlog(now: i32, last: i32, cap: i32) -> i32 {
    if now - last > cap {
        now
    } else {
        last
    }
}

/// Number of countdown updates per scheduled slot.  Mode 3 fires twice;
/// other modes fire once when the period is aligned, otherwise skip.
pub fn sub_51c6d0_countdown_calls(mode: i32, period: i32) -> (i32, bool) {
    let special = (mode != 0 || period % 4 != 0) && (mode != 1 || period % 2 != 0) && mode != 2;
    if special {
        if mode == 3 {
            (2, false)
        } else {
            (0, true)
        }
    } else {
        (1, false)
    }
}

/// Start of the loop: the initial deadline is `now + 10000` while the
/// current clock is captured separately, and the realtime flag is
/// `mode <= 1`.
pub fn sub_51c6d0_timer_window(now: i32) -> (i32, i32) {
    (now.wrapping_add(10000), now)
}

// ---------------------------------------------------------------------------
// 0x00526220 / 0x00526650 — indirect calls through `dword_87F334`
// ---------------------------------------------------------------------------

/// Both 15-byte bodies load `dword_87F334` into eax and tail-call it.
pub fn sub_526220_forward(global: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(global)
}

/// See [`sub_526220_forward`]; the second body at `0x00526650` is identical.
pub fn sub_526650_forward(global: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(global)
}

// ---------------------------------------------------------------------------
// 0x00528D40 — smoke line record selection and corner scale
// ---------------------------------------------------------------------------

/// Line states 8, 14 and 18 return early before any record loop.
pub fn sub_528d40_early_state(state: i32) -> Option<i32> {
    if matches!(state, 8 | 14 | 18) {
        Some(state)
    } else {
        None
    }
}

/// `&dword_89236C[3000 * vehicle + 15 * line]`; the line loop is bounded by
/// 200.
pub fn sub_528d40_record_offset(vehicle: usize, line: usize) -> Option<usize> {
    if line >= 200 {
        None
    } else {
        Some(3000 * vehicle + 15 * line)
    }
}

/// A record is processed only when `use_mode == (record[14] != 0)`.
pub fn sub_528d40_should_process(use_mode: bool, rec14: u32) -> bool {
    use_mode == (rec14 != 0)
}

/// When the mode transform is enabled all eight corner values are scaled.
pub fn sub_528d40_scale_corners(mut v: [f32; 8], scale: f32) -> [f32; 8] {
    for x in &mut v {
        *x *= scale;
    }
    v
}

/// The four vertex w bit patterns are the literal `1065352960`; states
/// 1, 2 and 3 take the saved-center path, every other state the setup path.
pub const SUB_528D40_VERTEX_W_BITS: u32 = 1065352960;

pub fn sub_528d40_uses_setup_path(state: i32) -> bool {
    !matches!(state, 1 | 2 | 3)
}

// ---------------------------------------------------------------------------
// 0x00532920 — glyph window and glyph class dispatch
// ---------------------------------------------------------------------------

/// When no record is present the local slot has 2/2 top fields and
/// 256/256 bottom fields.
pub fn sub_532920_default_slot() -> [i32; 9] {
    let mut slot = [0i32; 9];
    slot[4] = 2;
    slot[7] = 2;
    slot[5] = 256;
    slot[8] = 256;
    slot
}

/// Glyph class selected from the first byte of the text record:
/// `'m'->7`, `'x'->4`, `'z'->1`, `'{'->2`, `'}'->6`, `'~'->3`, else 0.
pub fn sub_532920_glyph_kind(first_byte: u8) -> i32 {
    match first_byte {
        b'm' => 7,
        b'x' => 4,
        b'z' => 1,
        b'{' => 2,
        b'}' => 6,
        b'~' => 3,
        _ => 0,
    }
}

/// Height halving loop of `sub_532920`: start from the smaller bottom
/// bound, keep halving while strictly above `threshold` and not below
/// `lower`, then clamp the result up to `lower`.
pub fn sub_532920_fit_height(bottom: i32, threshold: i32, lower: i32, other_bottom: i32) -> i32 {
    let min_bottom = if (other_bottom as i16) < (bottom as i16) {
        other_bottom as i16 as i32
    } else {
        bottom as i16 as i32
    };
    let mut value = if min_bottom >= threshold {
        threshold
    } else {
        min_bottom
    };
    loop {
        let current = value as i16 as i32;
        if current <= threshold || current < (lower as i16 as i32) {
            return if current < (lower as i16 as i32) {
                lower
            } else {
                current
            };
        }
        value = current >> 1;
    }
}

/// The selected state is first restricted to `{0, 3, 4, 6, 7}`, then
/// dropped to zero if its slot flag is absent, or when a non-empty glyph
/// meets the "bit 4" flag.
pub fn sub_532920_normalize_state(
    state: i32,
    slot_present: bool,
    glyph_nonempty: bool,
    slot_bit4: bool,
) -> i32 {
    let mut s = if matches!(state, 0 | 3 | 4 | 6 | 7) {
        state
    } else {
        0
    };
    if s != 0 && !slot_present {
        s = 0;
    }
    if s != 0 && glyph_nonempty && slot_bit4 {
        s = 0;
    }
    s
}

// ---------------------------------------------------------------------------
// 0x0053E770 — 3x3 tile grid geometry
// ---------------------------------------------------------------------------

/// Cell rectangles use integer divisions before the double conversion:
/// `x0 = 32*j/a5 + a4`, `x1 = x0 + 32/a5`, `y0 = 30*i/a6 + a3`,
/// `y1 = y0 + 32/a6`.
pub fn sub_53e770_cell_rect(
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    i: i32,
    j: i32,
) -> ([f32; 2], [f32; 2]) {
    let x0 = ((32 * j) / a5) as f64 + a4 as f64;
    let x1 = (32 / a5) as f64 + x0;
    let y0 = ((30 * i) / a6) as f64 + a3 as f64;
    let y1 = (32 / a6) as f64 + y0;
    ([x0 as f32, x1 as f32], [y0 as f32, y1 as f32])
}

/// Outer loop bound is `3*a6` (i) and inner bound is `3*a5` (j); the
/// returned value of the function is `3*a6`.
pub fn sub_53e770_bounds(a5: i32, a6: i32) -> (i32, i32) {
    (3 * a6, 3 * a5)
}

/// Tile index into `dword_8B11E8`: `36*a2 + 12*i + 3*a1 + j`.
pub fn sub_53e770_tile_index(a1: usize, a2: usize, i: usize, j: usize) -> usize {
    36 * a2 + 12 * i + 3 * a1 + j
}

// ---------------------------------------------------------------------------
// 0x0053F490 — emblem QFS path selection
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmblemPlan {
    pub layout24: &'static str,
    pub path25: String,
    pub path27: String,
    pub model26: Option<&'static str>,
    pub next_toggle: Option<i32>,
}

/// Filename policy of `sub_53F490`.
///
/// `layout24` is always `shp1`; the separate `model26` field is `shp2` for
/// kinds 1, 2 and 4, `shp1` for kind 5 and the default car path, and `None`
/// for kinds 6/7.  The **local** QFS filename is built from the car model
/// name, not from `shp1`/`shp2`: `local_prefix + car_model + ".qfs"`, and
/// kind 5 uses `local_prefix + car_model + toggle + ".qfs"` (the toggle
/// flips `2 <-> anything else -> 2`).  Downloaded content lives under
/// `remote_prefix + "Cars\\" + folder + "\\" + car_model + ".qfs"`.  Kind 6
/// uses `T%02d.qfs`, kind 7 uses `black.qfs` and leaves `path27` empty; a
/// negative kind returns `None`.
pub fn sub_53f490_plan(
    kind: i32,
    downloaded: bool,
    remote_prefix: &str,
    local_prefix: &str,
    car_folder: &str,
    car_model: &str,
    toggle: i32,
    stage_id: i32,
) -> Option<EmblemPlan> {
    let model = if matches!(kind, 1 | 2 | 4) {
        Some("shp2")
    } else if kind == 6 || kind == 7 {
        None
    } else {
        Some("shp1")
    };
    let local = |m: &str| format!("{local_prefix}{m}.qfs");
    let remote = || format!("{remote_prefix}Cars\\{car_folder}\\{car_model}.qfs");
    let mut next_toggle = None;
    let (path25, path27) = match kind {
        1 | 2 | 4 => {
            let p = if downloaded {
                remote()
            } else {
                local(car_model)
            };
            (p.clone(), p)
        }
        5 => {
            if downloaded {
                let p = remote();
                (p.clone(), p)
            } else {
                let p = format!("{local_prefix}{car_model}{toggle}.qfs");
                next_toggle = Some(if toggle == 2 { 1 } else { 2 });
                (p.clone(), p)
            }
        }
        6 => {
            let p = format!("{local_prefix}T{stage_id:02}.qfs");
            (p.clone(), p)
        }
        7 => (format!("{local_prefix}black.qfs"), String::new()),
        k if k < 0 => return None,
        _ => {
            if downloaded {
                let p = remote();
                (p.clone(), p)
            } else {
                let p = local(car_model);
                (p.clone(), p)
            }
        }
    };
    Some(EmblemPlan {
        layout24: "shp1",
        path25,
        path27,
        model26: model,
        next_toggle,
    })
}

// ---------------------------------------------------------------------------
// 0x00541D50 — match-grid state machine
// ---------------------------------------------------------------------------

/// Grid storage stride: 4 columns share `36*row + 9*col`.
pub fn sub_541d50_slot_index(row: usize, col: usize) -> usize {
    36 * row + 9 * col
}

/// Speed selector: `125` when the special mode check succeeds, otherwise
/// the stored `dword_8B0F88`.
pub fn sub_541d50_speed(special_mode: bool, stored: i32) -> i32 {
    if special_mode {
        125
    } else {
        stored
    }
}

/// Outcome of one `dword_8B0F80` increment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridAdvance {
    pub start_grid: bool,
    pub next_row: bool,
}

/// Advance the grid counter.  At `130` the first grid overlay starts once
/// (`dword_8B0F7C` latch); at `300` the counter resets, the row index
/// increments, and wraps at `row_limit` (33 or 29).
pub fn sub_541d50_advance(
    counter: &mut i32,
    row: &mut i32,
    started: &mut bool,
    row_limit: i32,
) -> GridAdvance {
    *counter += 1;
    let mut start_grid = false;
    if !*started && *counter / 130 == 1 {
        *started = true;
        start_grid = true;
    }
    let mut next_row = false;
    if *counter / 300 == 1 {
        *counter = 0;
        *row += 1;
        if *row >= row_limit {
            *row = 0;
        }
        next_row = true;
    }
    GridAdvance {
        start_grid,
        next_row,
    }
}

/// Color assigned to the six predefined matched cells:
/// `(base == 0) * 2 * (dim >> 16)`.
pub fn sub_541d50_predefined_color(base: i32, dim: i32) -> i32 {
    i32::from(base == 0) * 2 * (dim >> 16)
}

/// The completion scan tests `grid[36*row + 9*col]` for four rows and
/// `rows` columns; all zero means the grid finished.
pub fn sub_541d50_grid_complete(grid: &[i32; 144], rows: usize) -> bool {
    for col in 0..rows.min(4) {
        for row in 0..4 {
            if grid[36 * row + 9 * col] != 0 {
                return false;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x005544A0 — dialog queue command dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogEffect {
    pub parse_path: bool,
    pub free_path: bool,
    pub reset_result: bool,
    pub clear_saved_state: bool,
    pub close_dialog: bool,
}

/// Per-command action table of the dialog queue switch (`a3 = v6[8] - 1`).
pub fn sub_5544a0_dispatch(command: i32, has_path: bool, has_result: bool) -> DialogEffect {
    let none = DialogEffect {
        parse_path: false,
        free_path: false,
        reset_result: false,
        clear_saved_state: false,
        close_dialog: false,
    };
    match command {
        1 => DialogEffect {
            parse_path: true,
            free_path: true,
            reset_result: false,
            clear_saved_state: false,
            close_dialog: true,
        },
        2 => DialogEffect {
            parse_path: has_path,
            free_path: has_path,
            reset_result: true,
            clear_saved_state: false,
            close_dialog: true,
        },
        3 => DialogEffect {
            parse_path: false,
            free_path: has_result,
            reset_result: false,
            clear_saved_state: !has_result,
            close_dialog: true,
        },
        4 => DialogEffect {
            parse_path: false,
            free_path: false,
            reset_result: true,
            clear_saved_state: false,
            close_dialog: true,
        },
        _ => none,
    }
}

/// End-of-queue cleanup: present result is allocated, the result/current
/// fields are zeroed, the handle is delayed and finally cleared.
pub fn sub_5544a0_finish(has_result: bool) -> (bool, bool, bool, bool) {
    (has_result, true, true, true)
}

/// The queue loops while `*(dlg + 4) == 0`.
pub fn sub_5544a0_should_continue(done_flag: i32) -> bool {
    done_flag == 0
}

// ---------------------------------------------------------------------------
// 0x005619B4 — printf-style conversion dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatKind {
    Signed,
    Unsigned,
    Octal,
    HexLower,
    HexUpper,
    Pointer,
    String,
    WideString,
    Char,
    WideChar,
    Float,
    Unsupported,
    Echo,
}

/// Conversion character classification split out of the large branch tree
/// in `sub_5619B4`.  `float_flag` is bit `0x10` of the format flag byte
/// (`*(_BYTE *)(v4 + 30) & 0x10`), which gates `'f'`/`'F'`.
pub fn sub_5619b4_format_kind(ch: u8, float_flag: bool) -> FormatKind {
    match ch {
        b'd' | b'i' => FormatKind::Signed,
        b'u' => FormatKind::Unsigned,
        b'o' => FormatKind::Octal,
        b'x' => FormatKind::HexLower,
        b'X' => FormatKind::HexUpper,
        b'p' | b'P' => FormatKind::Pointer,
        b's' => FormatKind::String,
        b'S' => FormatKind::WideString,
        b'c' => FormatKind::Char,
        b'C' => FormatKind::WideChar,
        b'f' | b'F' if float_flag => FormatKind::Float,
        b'e' | b'f' | b'g' | b'E' | b'F' | b'G' => FormatKind::Unsupported,
        _ => FormatKind::Echo,
    }
}

/// Two's-complement negation of a 64-bit magnitude stored as two dwords.
/// For the 64-bit path the low dword is negated and, when the result is
/// non-zero, the high dword is complemented; otherwise it is negated.
pub fn sub_5619b4_negate_pair(lo: u32, hi: u32) -> (u32, u32) {
    let neg_lo = lo.wrapping_neg();
    let neg_hi = if neg_lo != 0 { !hi } else { hi.wrapping_neg() };
    (neg_lo, neg_hi)
}

/// Sign prefix for the signed conversions: `-` wins over the `+` flag,
/// which wins over the space flag.
pub fn sub_5619b4_sign_prefix(negative: bool, plus: bool, space: bool) -> Option<u8> {
    if negative {
        Some(b'-')
    } else if plus {
        Some(b'+')
    } else if space {
        Some(b' ')
    } else {
        None
    }
}

/// The number of padding spaces (`36`) is only changed when the measured
/// length is smaller than the requested field width.
pub fn sub_5619b4_pad_width(value_len: i32, field_width: i32) -> i32 {
    if value_len < field_width {
        field_width - value_len
    } else {
        0
    }
}

/// Precision zero with a zero magnitude suppresses the digits entirely.
pub fn sub_5619b4_zero_precision_empty(precision: i32, value_zero: bool) -> bool {
    precision == 0 && value_zero
}

/// Pointer precision: 13 when the high bit of the flag byte is set, else 8.
pub fn sub_5619b4_pointer_precision(flag_high_bit: bool) -> i32 {
    if flag_high_bit {
        13
    } else {
        8
    }
}

// ---------------------------------------------------------------------------
// 0x005697B0 — standard handle initialization sequence
// ---------------------------------------------------------------------------

/// `GetStdHandle(-10)`, `(-11)`, `(-12)` in that order.
pub fn sub_5697b0_std_ids() -> [i32; 3] {
    [-10, -11, -12]
}

/// A null or invalid handle (`0` or `-1`) triggers `sub_569810`; the
/// access-initialization call runs for every handle regardless.
pub fn sub_5697b0_needs_reset(handle: i32) -> bool {
    handle == 0 || handle == -1
}

/// `sub_5697B0` always calls `sub_569624` after each handle check.
pub fn sub_5697b0_init_access_always() -> bool {
    true
}

// ---------------------------------------------------------------------------
// 0x00570AC0 — network protocol opcode dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtoAction {
    NoOp,
    OpenSession,
    CloseCallback,
    LookupRecord,
    Connect,
    ResetSession,
    Ack,
    DataHeader,
    RecordTransfer,
    ListRecords,
    PollCallback,
    ValidateToken,
    RequestRecord,
    WriteRecord,
}

/// The large opcode switch in `sub_570AC0`.
pub fn sub_570ac0_action(opcode: u8) -> ProtoAction {
    match opcode {
        0x2A => ProtoAction::OpenSession,
        0x3C => ProtoAction::CloseCallback,
        0x3D => ProtoAction::LookupRecord,
        0x3F => ProtoAction::Connect,
        0x4B => ProtoAction::ResetSession,
        0x61 => ProtoAction::Ack,
        0x62 => ProtoAction::ResetSession,
        0x64 => ProtoAction::DataHeader,
        0x67 => ProtoAction::RecordTransfer,
        0x6A => ProtoAction::ListRecords,
        0x70 => ProtoAction::ValidateToken,
        0x71 => ProtoAction::PollCallback,
        0x72 => ProtoAction::RequestRecord,
        0x77 => ProtoAction::WriteRecord,
        _ => ProtoAction::NoOp,
    }
}

/// Protocol integers are read big-endian on the little-endian host using
/// `_byteswap_ulong`.
pub fn sub_570ac0_bswap(x: u32) -> u32 {
    x.swap_bytes()
}

/// The `0x61` acknowledge handler only touches the session when the
/// byteswapped token equals the stored token; its result is the
/// byteswapped sixth dword, and result `1` triggers the five-dword copy.
pub fn sub_570ac0_ack_accept(token: u32, ack_first: u32, ack_sixth: u32) -> Option<(u32, bool)> {
    if ack_first.swap_bytes() != token {
        return None;
    }
    let value = ack_sixth.swap_bytes();
    Some((value, value == 1))
}

/// Tail of the `0x71` path: session token is cleared and the result flag
/// is set to one.
pub fn sub_570ac0_query_finish() -> (u32, u32) {
    (0, 1)
}

// ---------------------------------------------------------------------------
// 0x005732E4 — CRT spawn helper
// ---------------------------------------------------------------------------

/// The command text allocation is `strlen + 270` bytes.
pub fn sub_5732e4_text_alloc_len(text_len: usize) -> usize {
    text_len + 270
}

/// Stack fallback sizes are rounded up to a four-byte multiple.
pub fn sub_5732e4_round_stack(bytes: usize) -> usize {
    (bytes + 3) & !3
}

/// `sub_5732E4` returns early for: command `2` (delegates to `sub_57FD40`),
/// a failed `_cenvarg_` (`-1`), or a failed allocation (`-1`).
pub fn sub_5732e4_early_exit(command: i32, envarg_ok: bool, alloc_ok: bool) -> bool {
    command == 2 || !envarg_ok || !alloc_ok
}

/// Failure return value used throughout the spawn setup.
pub fn sub_5732e4_failure_code() -> i32 {
    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_409600_dispatch_numbers() {
        let mut flags = 0u32;
        assert!(sub_409600_try_claim(&mut flags, 0b10));
        assert_eq!(flags, 0b10);
        assert!(!sub_409600_try_claim(&mut flags, 0b10));
        assert!(sub_409600_try_claim(&mut flags, 0b01));
        assert_eq!(flags, 0b11);

        assert_eq!(sub_409600_case16_level(5, false), 0);
        assert_eq!(sub_409600_case16_level(6, false), 1);
        assert_eq!(sub_409600_case16_level(7, false), 1);
        assert_eq!(sub_409600_case16_level(8, false), 2);
        assert_eq!(sub_409600_case16_level(6, true), 1);
        assert_eq!(sub_409600_case16_level(8, true), 0);
        assert_eq!(sub_409600_case16_level(0, true), 2);

        assert_eq!(sub_409600_case27_product(0x0080, 0x8000, 6), (0, 1));
        assert_eq!(sub_409600_case27_product(0x0080, 0x8000, 3), (0, 0));
        assert_eq!(sub_409600_case27_product(0x0003, 0x0005, 3), (15, 0));

        assert_eq!(sub_409600_case27_next(100, 1000, true), 110);
        assert_eq!(sub_409600_case27_next(100, 1000, false), 90);
        assert_eq!(sub_409600_case27_next(95, 100, true), 5);
        assert_eq!(sub_409600_case27_next(95, 100, false), 85);
        assert_eq!(sub_409600_case27_next(2, 100, false), 92);
        assert_eq!(sub_409600_case27_next(2, 100, true), 12);
    }

    #[test]
    fn sub_43cba0_tuning_table() {
        assert_eq!(sub_43cba0_words(0), None);
        assert_eq!(sub_43cba0_words(15), None);
        assert_eq!(sub_43cba0_words(25), None);

        assert_eq!(
            sub_43cba0_field_bits(1, 236, false),
            Some(-1097229926i32 as u32)
        );
        assert_eq!(sub_43cba0_field_bits(1, 240, false), Some(1053609165));
        assert_eq!(sub_43cba0_field_bits(1, 224, false), Some(1));
        assert_eq!(sub_43cba0_field_bits(1, 204, false), Some(2));
        assert_eq!(sub_43cba0_field_bits(2, 244, false), Some(1061158912));
        assert_eq!(sub_43cba0_field_bits(3, 240, false), Some(1069128090));
        assert_eq!(sub_43cba0_field_bits(3, 80, false), Some(1025758986));
        assert_eq!(sub_43cba0_field_bits(7, 260, false), Some(1083808154));
        assert_eq!(sub_43cba0_field_bits(7, 276, false), Some(u32::MAX));
        assert_eq!(sub_43cba0_field_bits(16, 332, false), Some(4));
        assert_eq!(sub_43cba0_field_bits(16, 332, true), Some(5));
        assert_eq!(sub_43cba0_field_bits(16, 300, false), None);
        assert_eq!(sub_43cba0_field_bits(24, 260, false), Some(1083808154));

        assert_eq!(sub_43cba0_one_bytes(1), Some(&[105u8][..]));
        assert_eq!(sub_43cba0_one_bytes(3).unwrap().len(), 10);
        assert!(sub_43cba0_one_bytes(3).unwrap().contains(&105));
        assert_eq!(sub_43cba0_one_bytes(24), Some(&[91u8, 92, 93, 94][..]));
        assert_eq!(sub_43cba0_one_bytes(0), None);

        let f = f32::from_bits(sub_43cba0_field_bits(13, 244, false).unwrap());
        assert_eq!(f, 2.5);
        let f = f32::from_bits(sub_43cba0_field_bits(1, 236, false).unwrap());
        assert!((f + 0.3).abs() < 1e-6);
    }

    #[test]
    fn sub_4699e0_quad_subdivision() {
        assert_eq!(sub_4699e0_average_color(0xFF00FF00, 0x00FF00FF), 0x7F7F7F7F);
        assert_eq!(sub_4699e0_average_color(0, 0), 0);
        assert_eq!(
            sub_4699e0_midpoint([1.0, 2.0, 3.0], [3.0, 4.0, 5.0], 0.5),
            [2.0, 3.0, 4.0]
        );
        assert_eq!(sub_4699e0_inv_depth(2.0), 0.5);
        assert_eq!(sub_4699e0_inv_depth(0.0), 65535.0);

        let bounds = ClipBounds {
            x_min: 0,
            x_max: 99,
            y_min: 0,
            y_max: 99,
            w_min: 1,
            w_max: 100,
        };
        assert_eq!(sub_4699e0_clip_flag(10.0, 10.0, 0.5, &bounds), 0);
        assert_eq!(sub_4699e0_clip_flag(-0.1, 10.0, 1.0, &bounds), 1);
        assert_eq!(sub_4699e0_clip_flag(100.2, 10.0, 1.0, &bounds), 2);
        assert_eq!(sub_4699e0_clip_flag(10.0, -1.0, 1.0, &bounds), 8);
        assert_eq!(sub_4699e0_clip_flag(-1.0, -1.0, 1.0, &bounds), 9);
        assert_eq!(sub_4699e0_clip_flag(10.0, 100.5, 1.0, &bounds), 4);
        assert_eq!(sub_4699e0_clip_flag(10.0, 10.0, -1.0, &bounds), 16);
        assert_eq!(sub_4699e0_clip_flag(10.0, 10.0, 100.0, &bounds), 16);

        assert_eq!(sub_4699e0_leaf_action([0; 4]), SubdivideLeaf::Direct);
        assert_eq!(sub_4699e0_leaf_action([1, 0, 0, 0]), SubdivideLeaf::Guarded);
        assert_eq!(
            sub_4699e0_leaf_action([0, 0x10, 1, 0]),
            SubdivideLeaf::ClipTree
        );
        assert!(sub_4699e0_needs_subdivide(0x2, 0x3, 0x2, 0x2) == false);
        assert!(sub_4699e0_needs_subdivide(0x2, 1, 1, 1));
        assert!(!sub_4699e0_needs_subdivide(0x5, 5, 1, 1));
        assert!(!sub_4699e0_should_subdivide(5, 5));
        assert!(sub_4699e0_should_subdivide(6, 5));
    }

    #[test]
    fn sub_48b890_hud_flags() {
        assert_eq!(sub_48b890_apply(0, 0x80, true), 0x80);
        assert_eq!(sub_48b890_apply(0x80, 0x80, false), 0);
        assert_eq!(sub_48b890_apply(0xFF, 0x01, false), 0xFE);
        assert_eq!(sub_48b890_apply(0x3F, 0x80, true), 0xBF);
        assert_eq!(sub_48b890_apply(0x7F, 0x7E, false), 0x01);

        assert_eq!(sub_48b890_player_text_ids(true, true, true), [969, 972]);
        assert_eq!(sub_48b890_player_text_ids(true, false, true), [968, 972]);
        assert_eq!(sub_48b890_player_text_ids(false, true, true), [968, 971]);

        let zero = sub_48b890_indices(false, false, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        assert_eq!(zero.b1c, 0);
        assert_eq!(zero.b20, 0);
        assert_eq!(zero.b24, 0);

        let special = sub_48b890_indices(false, true, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 2, 2, 4, 4);
        assert_eq!(special.b1c, 5);
        assert_eq!(special.b20, 3);
        assert_eq!(special.b38, 5);
        assert_eq!(special.b28, 1);
        assert_eq!(special.b2c, 0);
        assert_eq!(special.b30, 1);
        assert_eq!(special.b34, 3);
        assert_eq!(special.b24, 0);

        let plain = sub_48b890_indices(false, false, 1, 1, 0, 0, 1, 0, 0, 1, 0, 0, 7, 0, 9, 0);
        assert_eq!(plain.b1c, 10);
        assert_eq!(plain.b20, 8);
        assert_eq!(plain.b24, 1);
        assert_eq!(plain.b2c, 1);
        assert_eq!(plain.b30, 0);

        let v40_4_nonzero =
            sub_48b890_indices(false, false, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 4, 0);
        assert_eq!(v40_4_nonzero.b1c, 5);
        let v40_5_nonzero =
            sub_48b890_indices(false, false, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0);
        assert_eq!(v40_5_nonzero.b20, 3);
    }

    #[test]
    fn sub_48f190_menu_bookkeeping() {
        let items: Vec<String> = ["Main", "OPTIONS", "Race"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(sub_48f190_find_existing(&items, "options"), Some(1));
        assert_eq!(sub_48f190_find_existing(&items, "main"), Some(0));
        assert_eq!(sub_48f190_find_existing(&items, "Credits"), None);
        assert_eq!(sub_48f190_begin(true, &items, "x"), MenuBegin::Reset);
        assert_eq!(
            sub_48f190_begin(false, &items, "race"),
            MenuBegin::Duplicate(2)
        );
        assert_eq!(
            sub_48f190_begin(false, &items, "Credits"),
            MenuBegin::Append(3)
        );
        assert_eq!(sub_48f190_begin(false, &[], "First"), MenuBegin::Append(0));

        assert!(sub_48f190_should_add_next_menu(6, true, true, false));
        assert!(!sub_48f190_should_add_next_menu(7, true, true, false));
        assert!(!sub_48f190_should_add_next_menu(6, false, true, false));
        assert!(!sub_48f190_should_add_next_menu(6, true, false, false));
        assert!(!sub_48f190_should_add_next_menu(6, true, true, true));

        let r = sub_48f190_playpanic_row();
        assert_eq!(r.word40, 209);
        assert_eq!(r.low42, 146);
        assert_eq!(r.w98, 338);
        assert_eq!(r.w9a, 250);
        assert_eq!(r.w9e, 151);
        assert_eq!(r.w9c, 1);
        assert_eq!(r.wa0, 146);
        assert_eq!(r.wa2, -16);
        assert_eq!(r.wa4, 321);
        assert_eq!(r.wa6, 17);
        assert_eq!(r.wa8, 16);
        assert_eq!(r.w8c, 1);

        assert_eq!(sub_48f190_push_page(1999), 2000);
        assert_eq!(sub_48f190_push_page(2000), 2000);
    }

    #[test]
    fn sub_49b540_menu_returns() {
        assert_eq!(sub_49b540_case1_result(1, 0), Some(45));
        assert_eq!(sub_49b540_case1_result(1, 4), Some(77));
        assert_eq!(sub_49b540_case1_result(1, 5), Some(75));
        assert_eq!(sub_49b540_case1_result(3, 0), Some(45));
        assert_eq!(sub_49b540_case1_result(3, 1), Some(70));
        assert_eq!(sub_49b540_case1_result(3, 3), Some(70));
        assert_eq!(sub_49b540_case1_result(3, 2), Some(95));
        assert_eq!(sub_49b540_case1_result(3, 5), Some(86));
        assert_eq!(sub_49b540_case1_result(0, 2), Some(100));
        assert_eq!(sub_49b540_case1_result(0, 4), Some(75));
        assert_eq!(sub_49b540_case1_result(0, 6), None);
        assert_eq!(sub_49b540_case1_result(3, 6), None);

        assert_eq!(sub_49b540_direct(2), Some(5));
        assert_eq!(sub_49b540_direct(3), Some(6));
        assert_eq!(sub_49b540_direct(4), Some(30));
        assert_eq!(sub_49b540_direct(1), None);

        let widths: Vec<i32> = (0..6).map(sub_49b540_width).collect();
        assert_eq!(widths, [5, 3, 3, 5, 5, 5]);
        assert_eq!(sub_49b540_cursor_x(0, 10), Some(12));
        assert_eq!(sub_49b540_cursor_x(1, 10), Some(13));
        assert_eq!(sub_49b540_cursor_x(3, 10), Some(12));
        assert_eq!(sub_49b540_cursor_x(6, 10), None);

        assert_eq!(sub_49b540_case7_arg(0), Some(1));
        assert_eq!(sub_49b540_case7_arg(1), Some(2));
        assert_eq!(sub_49b540_case7_arg(2), None);
        assert_eq!(sub_49b540_case7_arg(3), Some(4));
        assert_eq!(sub_49b540_case7_arg(4), Some(5));
        assert_eq!(sub_49b540_case7_arg(5), Some(7));
        assert_eq!(sub_49b540_case7_arg(99), Some(0));
        assert_eq!(sub_49b540_case9_result(0), 0);
        assert_eq!(sub_49b540_case9_result(1), 0);
        assert_eq!(sub_49b540_case9_result(2), 1);
        assert_eq!(sub_49b540_case9_result(3), 1);
    }

    #[test]
    fn sub_4b8160_streaming_state_machine() {
        let no = || false;
        let yes = || true;

        let s = sub_4b8160_step(0, true, true, 1, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (3, 0, 1));
        let s = sub_4b8160_step(0, true, true, 1, no, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (2, 1, 1));
        let s = sub_4b8160_step(0, true, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (0, 0, 0));
        assert!(s.clear_active && s.call_enter_helper);
        let s = sub_4b8160_step(0, false, true, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.result), (0, 0));

        let s = sub_4b8160_step(1, true, true, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (3, 0, 1));
        let s = sub_4b8160_step(2, true, true, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (4, 0, 1));
        let s = sub_4b8160_step(2, true, true, 0, no, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (0, 2, 1));
        let s = sub_4b8160_step(3, true, true, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (5, 0, 1));
        let s = sub_4b8160_step(4, true, true, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (7, 0, 1));
        let s = sub_4b8160_step(5, true, true, 3, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (7, 0, 1));

        let s = sub_4b8160_step(6, true, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (8, 0, 1));
        assert!(s.set_index_neg1);
        let s = sub_4b8160_step(6, true, false, 0, yes, no, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (0, 6, 1));
        let s = sub_4b8160_step(6, false, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.result), (6, 0));
        assert!(s.clear_active);

        let s = sub_4b8160_step(7, true, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (9, 0, 1));
        assert!(s.call_b8bb0);
        let s = sub_4b8160_step(7, true, false, 0, yes, yes, no, yes);
        assert_eq!((s.state408, s.event412, s.result), (0, 7, 1));

        let s = sub_4b8160_step(8, true, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (0, 0, 1));
        assert!(s.copy_228_to_236 && s.copy_228_to_232 && s.call_b6820 && s.clear_active);
        let s = sub_4b8160_step(8, true, false, 0, yes, yes, yes, no);
        assert_eq!((s.state408, s.event412, s.result), (0, 8, 1));
        assert!(s.copy_228_to_236 && !s.copy_228_to_232 && !s.clear_active);
        let s = sub_4b8160_step(8, false, false, 0, yes, yes, yes, yes);
        assert_eq!((s.state408, s.event412, s.result), (8, 0, 0));
        assert!(s.clear_active);
    }

    #[test]
    fn sub_4cd930_effect_math() {
        assert_eq!(sub_4cd930_phase_wrap(0.9, 0.2), 0.0);
        assert!((sub_4cd930_phase_wrap(0.1, 0.2) - 0.3).abs() < 1e-6);
        assert_eq!(sub_4cd930_phase_wrap(0.5, 0.5), 1.0);
        assert_eq!(sub_4cd930_clamp_level(-2.0), 0);
        assert_eq!(sub_4cd930_clamp_level(-0.5), 0);
        assert_eq!(sub_4cd930_clamp_level(0.0), 0);
        assert_eq!(sub_4cd930_clamp_level(5.9), 5);
        assert_eq!(sub_4cd930_clamp_level(12.0), 12);
        assert_eq!(sub_4cd930_clamp_level(13.0), 12);

        let (mut life, mut phase) = (0, 0.25);
        sub_4cd930_age_tick(&mut life, &mut phase, 0.1);
        assert_eq!((life, phase), (0, 0.25));
        let (mut life, mut phase) = (2, 0.25);
        sub_4cd930_age_tick(&mut life, &mut phase, 0.1);
        assert_eq!(life, 1);
        assert!((phase - 0.35).abs() < 1e-6);

        assert_eq!(sub_4cd930_spawn(0), (64, 67.5, 12, true));
        assert_eq!(sub_4cd930_spawn(63), (127, 67.5, 9, false));
        assert_eq!(sub_4cd930_spawn(8), (72, 67.5, 9, true));
        assert_eq!(sub_4cd930_spark_spawn(0), (96, 12));
        assert_eq!(sub_4cd930_spark_spawn(70), (102, 12));
        assert_eq!(sub_4cd930_jitter(0), -750);
        assert_eq!(sub_4cd930_jitter(749), -1);
        assert_eq!(sub_4cd930_jitter(750), 0);
        assert_eq!(sub_4cd930_jitter(1499), 749);
        assert_eq!(sub_4cd930_jitter(1500), -750);
        assert_eq!(sub_4cd930_halve_probability(255), 127);
        assert_eq!(sub_4cd930_halve_probability(1), 0);
        assert_eq!(sub_4cd930_halve_probability(-1), -1);
    }

    #[test]
    fn sub_4e1f10_depth_guard() {
        assert!(sub_4e1f10_depth_ok(1.0));
        assert!(!sub_4e1f10_depth_ok(0.999));
        assert!(sub_4e1f10_depth_ok(2.0));
        assert!(sub_4e1f10_depth_ok(2.001));
        assert!(sub_4e1f10_depth_ok(256.0));
        assert!(!sub_4e1f10_depth_ok(256.1));
        assert!(!sub_4e1f10_depth_ok(0.0));
        assert!(!sub_4e1f10_depth_ok(-1.0));
        // rhw = f32(f32(1/depth) * 1.05), with the shared zero guard.
        assert_eq!(sub_4e1f10_inv_depth(2.0), 0.525);
        assert_eq!(sub_4e1f10_inv_depth(0.0).to_bits(), 0x4786_65E0);
        assert_eq!(sub_4e1f10_inv_depth(0.0), 68811.75);
        // All five pairfinal tick 559 a5=13 light sprites: the dump's rhw
        // words are reproduced bit-exactly from the dump's depth words.
        for (depth_bits, rhw_bits) in [
            (0x4325_5607u32, 0x3BD0_198Du32),
            (0x436E_2E2Du32, 0x3B90_7489u32),
            (0x4370_6F65u32, 0x3B8F_19BEu32),
            (0x42AD_C9D1u32, 0x3C45_FA90u32),
            (0x42BA_9E20u32, 0x3C38_5E4Fu32),
        ] {
            assert_eq!(
                sub_4e1f10_inv_depth(f32::from_bits(depth_bits)).to_bits(),
                rhw_bits,
                "pairfinal tick 559 rhw for depth {depth_bits:#010x}"
            );
        }
        assert_eq!(sub_4e1f10_alpha_scale(1.0), 0xFF00);
        // x87 fistp rounds ties to even: 1.5 -> 2, 2.5 -> 2.
        assert_eq!(sub_4e1f10_alpha_scale(1.5), 0xFE00);
        assert_eq!(sub_4e1f10_alpha_scale(2.5), 0xFE00);
        assert_eq!(sub_4e1f10_alpha_scale(2.0), 0xFE00);
        assert_eq!(sub_4e1f10_alpha_scale(0.0), 0xFF00);
        // The five pairfinal tick 559 a5=13 light depths (bits from the dump):
        // 0x42ADC9D1 is the one where truncation and round-nearest disagree.
        assert_eq!(
            sub_4e1f10_alpha_scale(f32::from_bits(0x42AD_C9D1)),
            169 << 8
        );
        assert_eq!(sub_4e1f10_alpha_scale(f32::from_bits(0x4325_5607)), 91 << 8);
        assert_eq!(sub_4e1f10_alpha_scale(f32::from_bits(0x436E_2E2D)), 18 << 8);
        assert_eq!(sub_4e1f10_alpha_scale(f32::from_bits(0x4370_6F65)), 16 << 8);
        assert_eq!(
            sub_4e1f10_alpha_scale(f32::from_bits(0x42BA_9E20)),
            163 << 8
        );
        assert_eq!(
            sub_4e1f10_apply_quad_offsets([0.0; 8], 1.0, 2.0),
            [-1.0, 2.0, 2.0, 1.0, 1.0, -2.0, -2.0, -1.0]
        );
    }

    #[test]
    fn sub_509be0_render_buffer() {
        assert!(sub_509be0_should_draw(true, true));
        assert!(!sub_509be0_should_draw(true, false));
        assert!(!sub_509be0_should_draw(false, true));
        assert_eq!(sub_509be0_force_depth_bits(0), 931135616);
        assert_eq!(sub_509be0_force_depth_bits(0x8000_0000), 931135616);
        assert_eq!(sub_509be0_force_depth_bits(0x3F80_0000), 0x3F80_0000);
        assert_eq!(sub_509be0_reserve(0, 0, 1024), Some(288));
        assert_eq!(sub_509be0_reserve(700, 0, 1024), Some(992));
        assert_eq!(sub_509be0_reserve(900, 0, 1024), None);
        assert_eq!(sub_509be0_reserve(0, 0, 100), None);
        assert_eq!(
            sub_509be0_shift_quad_y([1.0, 2.0, 3.0, 4.0], 0.5),
            [1.5, 2.5, 3.5, 4.5]
        );
    }

    #[test]
    fn sub_51c6d0_loop_timing() {
        assert_eq!(sub_51c6d0_next_period(1000, 900, 62, 124), 125);
        assert_eq!(sub_51c6d0_next_period(900, 900, 62, 124), 124);
        assert_eq!(sub_51c6d0_next_period(1000, 900, 62, 128), 125);
        assert_eq!(sub_51c6d0_clamp_backlog(100, 80, 16), 100);
        assert_eq!(sub_51c6d0_clamp_backlog(100, 84, 16), 84);
        assert_eq!(sub_51c6d0_clamp_backlog(100, 85, 16), 85);
        assert_eq!(sub_51c6d0_clamp_backlog(100, 83, 16), 100);
        assert_eq!(sub_51c6d0_countdown_calls(0, 7), (0, true));
        assert_eq!(sub_51c6d0_countdown_calls(0, 8), (1, false));
        assert_eq!(sub_51c6d0_countdown_calls(1, 9), (0, true));
        assert_eq!(sub_51c6d0_countdown_calls(1, 10), (1, false));
        assert_eq!(sub_51c6d0_countdown_calls(2, 99), (1, false));
        assert_eq!(sub_51c6d0_countdown_calls(3, 9), (2, false));
        assert_eq!(sub_51c6d0_timer_window(5), (10005, 5));
    }

    #[test]
    fn sub_526220_and_sub_526650_forwarders() {
        assert_eq!(sub_526220_forward(41, |g| g * 2 + 1), 83);
        assert_eq!(sub_526650_forward(-7, |g| g - 1), -8);
        let mut seen = 0i32;
        let value = sub_526650_forward(0x1234_5678, |g| {
            seen = g;
            g
        });
        assert_eq!(seen, 0x1234_5678);
        assert_eq!(value, 0x1234_5678);
    }

    #[test]
    fn sub_528d40_smoke_records() {
        assert_eq!(sub_528d40_early_state(8), Some(8));
        assert_eq!(sub_528d40_early_state(14), Some(14));
        assert_eq!(sub_528d40_early_state(18), Some(18));
        assert_eq!(sub_528d40_early_state(0), None);
        assert_eq!(sub_528d40_early_state(7), None);
        assert_eq!(sub_528d40_record_offset(0, 0), Some(0));
        assert_eq!(sub_528d40_record_offset(1, 3), Some(3045));
        assert_eq!(sub_528d40_record_offset(0, 200), None);
        assert!(sub_528d40_should_process(true, 1));
        assert!(!sub_528d40_should_process(true, 0));
        assert!(sub_528d40_should_process(false, 0));
        assert!(!sub_528d40_should_process(false, 1));
        assert_eq!(
            sub_528d40_scale_corners([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], 0.5),
            [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0]
        );
        assert_eq!(SUB_528D40_VERTEX_W_BITS, 1065352960);
        assert!(!sub_528d40_uses_setup_path(1));
        assert!(!sub_528d40_uses_setup_path(2));
        assert!(!sub_528d40_uses_setup_path(3));
        assert!(sub_528d40_uses_setup_path(0));
        assert!(sub_528d40_uses_setup_path(4));
    }

    #[test]
    fn sub_532920_glyph_slots() {
        let slot = sub_532920_default_slot();
        assert_eq!(slot, [0, 0, 0, 0, 2, 256, 0, 2, 256]);
        assert_eq!(sub_532920_glyph_kind(b'm'), 7);
        assert_eq!(sub_532920_glyph_kind(b'x'), 4);
        assert_eq!(sub_532920_glyph_kind(b'z'), 1);
        assert_eq!(sub_532920_glyph_kind(b'{'), 2);
        assert_eq!(sub_532920_glyph_kind(b'}'), 6);
        assert_eq!(sub_532920_glyph_kind(b'~'), 3);
        assert_eq!(sub_532920_glyph_kind(b'a'), 0);
        assert_eq!(sub_532920_glyph_kind(0), 0);

        assert_eq!(sub_532920_fit_height(600, 0, 256, 256), 256);
        assert_eq!(sub_532920_fit_height(600, 0, 100, 512), 100);
        assert_eq!(sub_532920_fit_height(50, 0, 100, 512), 100);
        assert_eq!(sub_532920_fit_height(256, 300, 100, 256), 256);

        assert_eq!(sub_532920_normalize_state(2, true, false, false), 0);
        assert_eq!(sub_532920_normalize_state(5, true, false, false), 0);
        assert_eq!(sub_532920_normalize_state(4, true, false, true), 4);
        assert_eq!(sub_532920_normalize_state(4, false, false, false), 0);
        assert_eq!(sub_532920_normalize_state(4, true, true, true), 0);
        assert_eq!(sub_532920_normalize_state(6, true, false, true), 6);
        assert_eq!(sub_532920_normalize_state(7, true, true, false), 7);
        assert_eq!(sub_532920_normalize_state(0, false, true, true), 0);
    }

    #[test]
    fn sub_53e770_tile_rects() {
        assert_eq!(sub_53e770_bounds(2, 3), (9, 6));
        let (x, y) = sub_53e770_cell_rect(20, 10, 4, 4, 1, 2);
        assert_eq!(x, [26.0, 34.0]);
        assert_eq!(y, [27.0, 35.0]);
        let (x, y) = sub_53e770_cell_rect(20, 10, 4, 4, 2, 1);
        assert_eq!(x, [18.0, 26.0]);
        assert_eq!(y, [35.0, 43.0]);
        let (x, y) = sub_53e770_cell_rect(0, 0, 8, 8, 0, 0);
        assert_eq!(x, [0.0, 4.0]);
        assert_eq!(y, [0.0, 4.0]);
        assert_eq!(sub_53e770_tile_index(1, 2, 3, 2), 113);
        assert_eq!(sub_53e770_tile_index(0, 0, 0, 0), 0);
    }

    #[test]
    fn sub_53f490_emblem_paths() {
        let p = sub_53f490_plan(1, true, "R\\", "L\\", "F", "CM", 1, 0).unwrap();
        assert_eq!(p.layout24, "shp1");
        assert_eq!(p.path25, "R\\Cars\\F\\CM.qfs");
        assert_eq!(p.path27, p.path25);
        assert_eq!(p.model26, Some("shp2"));
        assert_eq!(p.next_toggle, None);

        let p = sub_53f490_plan(1, false, "R\\", "L\\", "F", "CM", 1, 0).unwrap();
        // The local branch uses the car model name ("CM"), not "shp2";
        // "shp2" is only the v49[26] model field.
        assert_eq!(p.path25, "L\\CM.qfs");
        assert_eq!(p.model26, Some("shp2"));

        let p = sub_53f490_plan(5, false, "R\\", "L\\", "F", "CM", 1, 0).unwrap();
        assert_eq!(p.path25, "L\\CM1.qfs");
        assert_eq!(p.model26, Some("shp1"));
        assert_eq!(p.next_toggle, Some(2));
        let p = sub_53f490_plan(5, false, "R\\", "L\\", "F", "CM", 2, 0).unwrap();
        assert_eq!(p.path25, "L\\CM2.qfs");
        assert_eq!(p.next_toggle, Some(1));
        let p = sub_53f490_plan(5, true, "R\\", "L\\", "F", "CM", 1, 0).unwrap();
        assert_eq!(p.path25, "R\\Cars\\F\\CM.qfs");
        assert_eq!(p.next_toggle, None);

        let p = sub_53f490_plan(6, false, "R\\", "L\\", "F", "CM", 1, 3).unwrap();
        assert_eq!(p.path25, "L\\T03.qfs");
        assert_eq!(p.model26, None);
        assert_eq!(p.layout24, "shp1");
        let p = sub_53f490_plan(7, false, "R\\", "L\\", "F", "CM", 1, 0).unwrap();
        assert_eq!(p.path25, "L\\black.qfs");
        assert_eq!(p.path27, "");
        assert_eq!(p.model26, None);
        assert!(sub_53f490_plan(-1, false, "R\\", "L\\", "F", "CM", 1, 0).is_none());
    }

    #[test]
    fn sub_53f490_emblem_paths_match_wave4a_dump_strings() {
        // pairfinal.full.bin (identical in all five dumps):
        // off_5BD2DC[1]="SaveData\\", off_5BD2DC[14]="Data\\FeArt\\VidWall\\";
        // dword_7C4B40=10 -> cache[10] model "Ldia", folder "LDIA",
        // u32@+888 & 4 == 0 (not downloaded);
        // dword_7C4B94=0/dword_68BFD4[0]=0 -> "Bmw5"/"BMW5";
        // dword_72B830=0 -> "Bmw5" for kind 5; dword_5BA1D0[0]=1.
        let remote = "SaveData\\";
        let local = "Data\\FeArt\\VidWall\\";

        let k1 = sub_53f490_plan(1, false, remote, local, "LDIA", "Ldia", 1, 1).unwrap();
        assert_eq!(k1.path25, "Data\\FeArt\\VidWall\\Ldia.qfs");
        assert_eq!(k1.path27, k1.path25);
        assert_eq!(k1.model26, Some("shp2"));
        let k1d = sub_53f490_plan(1, true, remote, local, "LDIA", "Ldia", 1, 1).unwrap();
        assert_eq!(k1d.path25, "SaveData\\Cars\\LDIA\\Ldia.qfs");

        for kind in [2, 4] {
            let k = sub_53f490_plan(kind, false, remote, local, "BMW5", "Bmw5", 1, 1).unwrap();
            assert_eq!(k.path25, "Data\\FeArt\\VidWall\\Bmw5.qfs");
            assert_eq!(k.model26, Some("shp2"));
        }
        let k5 = sub_53f490_plan(5, false, remote, local, "BMW5", "Bmw5", 1, 1).unwrap();
        assert_eq!(k5.path25, "Data\\FeArt\\VidWall\\Bmw51.qfs");
        assert_eq!(k5.model26, Some("shp1"));
        assert_eq!(k5.next_toggle, Some(2));
        let k5b = sub_53f490_plan(5, false, remote, local, "BMW5", "Bmw5", 2, 1).unwrap();
        assert_eq!(k5b.path25, "Data\\FeArt\\VidWall\\Bmw52.qfs");
        assert_eq!(k5b.next_toggle, Some(1));
        let k5d = sub_53f490_plan(5, true, remote, local, "BMW5", "Bmw5", 1, 1).unwrap();
        assert_eq!(k5d.path25, "SaveData\\Cars\\BMW5\\Bmw5.qfs");
        assert_eq!(k5d.model26, Some("shp1"));
        assert_eq!(k5d.next_toggle, None);

        let k6 = sub_53f490_plan(6, false, remote, local, "", "", 1, 1).unwrap();
        assert_eq!(k6.path25, "Data\\FeArt\\VidWall\\T01.qfs");
        assert_eq!(k6.model26, None);
        let k7 = sub_53f490_plan(7, false, remote, local, "", "", 1, 1).unwrap();
        assert_eq!(k7.path25, "Data\\FeArt\\VidWall\\black.qfs");
        assert_eq!(k7.path27, "");
        assert_eq!(k7.model26, None);
    }

    #[test]
    fn sub_541d50_grid_advance() {
        assert_eq!(sub_541d50_slot_index(0, 0), 0);
        assert_eq!(sub_541d50_slot_index(1, 2), 54);
        assert_eq!(sub_541d50_slot_index(3, 3), 135);
        assert_eq!(sub_541d50_speed(true, 77), 125);
        assert_eq!(sub_541d50_speed(false, 77), 77);

        let (mut counter, mut row, mut started) = (129, 0, false);
        let a = sub_541d50_advance(&mut counter, &mut row, &mut started, 29);
        assert!(a.start_grid && !a.next_row);
        assert_eq!((counter, row, started), (130, 0, true));
        let a = sub_541d50_advance(&mut counter, &mut row, &mut started, 29);
        assert!(!a.start_grid && !a.next_row);
        assert_eq!(counter, 131);

        let (mut counter, mut row, mut started) = (299, 28, true);
        let a = sub_541d50_advance(&mut counter, &mut row, &mut started, 29);
        assert!(a.next_row && !a.start_grid);
        assert_eq!((counter, row), (0, 0));
        let (mut counter, mut row, mut started) = (299, 31, true);
        let a = sub_541d50_advance(&mut counter, &mut row, &mut started, 33);
        assert!(a.next_row);
        assert_eq!(row, 32);
        let (mut counter, mut row, mut started) = (299, 32, true);
        let a = sub_541d50_advance(&mut counter, &mut row, &mut started, 33);
        assert!(a.next_row);
        assert_eq!(row, 0);

        assert_eq!(sub_541d50_predefined_color(0, 0x0002_0000), 4);
        assert_eq!(sub_541d50_predefined_color(0, 0x0001_0000), 2);
        assert_eq!(sub_541d50_predefined_color(1, 0x0002_0000), 0);
        let mut grid = [0i32; 144];
        assert!(sub_541d50_grid_complete(&grid, 4));
        grid[sub_541d50_slot_index(2, 1)] = 1;
        assert!(!sub_541d50_grid_complete(&grid, 4));
        assert!(sub_541d50_grid_complete(&grid, 1));
    }

    #[test]
    fn sub_5544a0_dialog_table() {
        let e = sub_5544a0_dispatch(1, false, false);
        assert!(e.parse_path && e.free_path && e.close_dialog && !e.reset_result);
        let e = sub_5544a0_dispatch(2, false, false);
        assert!(!e.parse_path && !e.free_path && e.reset_result && e.close_dialog);
        let e = sub_5544a0_dispatch(2, true, false);
        assert!(e.parse_path && e.free_path && e.reset_result && e.close_dialog);
        let e = sub_5544a0_dispatch(3, false, true);
        assert!(e.free_path && !e.clear_saved_state && e.close_dialog);
        let e = sub_5544a0_dispatch(3, false, false);
        assert!(!e.free_path && e.clear_saved_state && e.close_dialog);
        let e = sub_5544a0_dispatch(4, false, false);
        assert!(e.reset_result && e.close_dialog && !e.parse_path);
        let e = sub_5544a0_dispatch(0, true, true);
        assert!(!e.parse_path && !e.free_path && !e.reset_result && !e.close_dialog);
        assert_eq!(sub_5544a0_finish(true), (true, true, true, true));
        assert_eq!(sub_5544a0_finish(false), (false, true, true, true));
        assert!(sub_5544a0_should_continue(0));
        assert!(!sub_5544a0_should_continue(1));
    }

    #[test]
    fn sub_5619b4_format_specs() {
        assert_eq!(sub_5619b4_format_kind(b'd', false), FormatKind::Signed);
        assert_eq!(sub_5619b4_format_kind(b'i', false), FormatKind::Signed);
        assert_eq!(sub_5619b4_format_kind(b'u', false), FormatKind::Unsigned);
        assert_eq!(sub_5619b4_format_kind(b'o', false), FormatKind::Octal);
        assert_eq!(sub_5619b4_format_kind(b'x', false), FormatKind::HexLower);
        assert_eq!(sub_5619b4_format_kind(b'X', false), FormatKind::HexUpper);
        assert_eq!(sub_5619b4_format_kind(b'p', false), FormatKind::Pointer);
        assert_eq!(sub_5619b4_format_kind(b'P', false), FormatKind::Pointer);
        assert_eq!(sub_5619b4_format_kind(b's', false), FormatKind::String);
        assert_eq!(sub_5619b4_format_kind(b'S', false), FormatKind::WideString);
        assert_eq!(sub_5619b4_format_kind(b'c', false), FormatKind::Char);
        assert_eq!(sub_5619b4_format_kind(b'C', false), FormatKind::WideChar);
        assert_eq!(sub_5619b4_format_kind(b'f', true), FormatKind::Float);
        assert_eq!(sub_5619b4_format_kind(b'F', true), FormatKind::Float);
        assert_eq!(sub_5619b4_format_kind(b'f', false), FormatKind::Unsupported);
        assert_eq!(sub_5619b4_format_kind(b'e', true), FormatKind::Unsupported);
        assert_eq!(sub_5619b4_format_kind(b'g', true), FormatKind::Unsupported);
        assert_eq!(sub_5619b4_format_kind(b'G', true), FormatKind::Unsupported);
        assert_eq!(sub_5619b4_format_kind(b'E', true), FormatKind::Unsupported);
        assert_eq!(sub_5619b4_format_kind(b'z', true), FormatKind::Echo);
        assert_eq!(sub_5619b4_format_kind(b'%', true), FormatKind::Echo);

        assert_eq!(sub_5619b4_negate_pair(1, 0), (0xFFFF_FFFF, 0xFFFF_FFFF));
        assert_eq!(sub_5619b4_negate_pair(0, 5), (0, 0xFFFF_FFFB));
        assert_eq!(sub_5619b4_negate_pair(0, 0), (0, 0));
        assert_eq!(sub_5619b4_sign_prefix(true, false, false), Some(b'-'));
        assert_eq!(sub_5619b4_sign_prefix(false, true, false), Some(b'+'));
        assert_eq!(sub_5619b4_sign_prefix(false, false, true), Some(b' '));
        assert_eq!(sub_5619b4_sign_prefix(false, false, false), None);
        assert_eq!(sub_5619b4_pad_width(3, 5), 2);
        assert_eq!(sub_5619b4_pad_width(6, 5), 0);
        assert_eq!(sub_5619b4_pad_width(0, 0), 0);
        assert!(sub_5619b4_zero_precision_empty(0, true));
        assert!(!sub_5619b4_zero_precision_empty(1, true));
        assert!(!sub_5619b4_zero_precision_empty(0, false));
        assert_eq!(sub_5619b4_pointer_precision(true), 13);
        assert_eq!(sub_5619b4_pointer_precision(false), 8);
    }

    #[test]
    fn sub_5697b0_std_handles() {
        assert_eq!(sub_5697b0_std_ids(), [-10, -11, -12]);
        assert!(sub_5697b0_needs_reset(0));
        assert!(sub_5697b0_needs_reset(-1));
        assert!(!sub_5697b0_needs_reset(0x1234));
        assert!(!sub_5697b0_needs_reset(-2));
        assert!(sub_5697b0_init_access_always());
        for id in sub_5697b0_std_ids() {
            assert!(id < 0);
        }
    }

    #[test]
    fn sub_570ac0_protocol_ops() {
        assert_eq!(sub_570ac0_action(0x2A), ProtoAction::OpenSession);
        assert_eq!(sub_570ac0_action(0x3C), ProtoAction::CloseCallback);
        assert_eq!(sub_570ac0_action(0x3D), ProtoAction::LookupRecord);
        assert_eq!(sub_570ac0_action(0x3F), ProtoAction::Connect);
        assert_eq!(sub_570ac0_action(0x4B), ProtoAction::ResetSession);
        assert_eq!(sub_570ac0_action(0x61), ProtoAction::Ack);
        assert_eq!(sub_570ac0_action(0x62), ProtoAction::ResetSession);
        assert_eq!(sub_570ac0_action(0x64), ProtoAction::DataHeader);
        assert_eq!(sub_570ac0_action(0x67), ProtoAction::RecordTransfer);
        assert_eq!(sub_570ac0_action(0x6A), ProtoAction::ListRecords);
        assert_eq!(sub_570ac0_action(0x70), ProtoAction::ValidateToken);
        assert_eq!(sub_570ac0_action(0x71), ProtoAction::PollCallback);
        assert_eq!(sub_570ac0_action(0x72), ProtoAction::RequestRecord);
        assert_eq!(sub_570ac0_action(0x77), ProtoAction::WriteRecord);
        for op in [
            0x00u8, 0x2B, 0x3E, 0x63, 0x65, 0x68, 0x6B, 0x73, 0x76, 0x78, 0xFF,
        ] {
            assert_eq!(sub_570ac0_action(op), ProtoAction::NoOp);
        }
        assert_eq!(sub_570ac0_bswap(0x1234_5678), 0x7856_3412);
        assert_eq!(
            sub_570ac0_ack_accept(0x1122_3344, 0x4433_2211, 0x0100_0000),
            Some((1, true))
        );
        assert_eq!(
            sub_570ac0_ack_accept(0x1122_3344, 0x4433_2211, 2),
            Some((0x0200_0000, false))
        );
        assert_eq!(sub_570ac0_ack_accept(0x1122_3344, 0x0000_0001, 1), None);
        assert_eq!(sub_570ac0_query_finish(), (0, 1));
    }

    #[test]
    fn sub_5732e4_spawn_sizes() {
        assert_eq!(sub_5732e4_text_alloc_len(0), 270);
        assert_eq!(sub_5732e4_text_alloc_len(100), 370);
        assert_eq!(sub_5732e4_round_stack(0), 0);
        assert_eq!(sub_5732e4_round_stack(1), 4);
        assert_eq!(sub_5732e4_round_stack(4), 4);
        assert_eq!(sub_5732e4_round_stack(5), 8);
        assert!(sub_5732e4_early_exit(2, true, true));
        assert!(sub_5732e4_early_exit(1, false, true));
        assert!(sub_5732e4_early_exit(1, true, false));
        assert!(!sub_5732e4_early_exit(1, true, true));
        assert_eq!(sub_5732e4_failure_code(), -1);
    }
}
