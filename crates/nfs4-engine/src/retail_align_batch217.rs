//! Retail 4.50 alignment batch 217 (`0x00480000..0x00500000`).
//!
//! Each item began as an `untouched`, non-library, non-thunk, `decompiled_ok`
//! inventory entry.  The bodies live in `re/decompiled/all/*.c`; numeric
//! constants quoted below were read from `build/rdc/pairfinal.full.bin`.
//! Helpers isolate deterministic arithmetic, state transitions and word
//! layouts.  External UI, audio and rendering calls stay outside those pure
//! kernels and rows with a substantial unmodelled path are `partial`.
//!
//! Tests compare integer words, state records and IEEE-754 bit patterns; no
//! test uses rendered output.

#![allow(dead_code)]

fn f32_bits(value: f32) -> u32 {
    value.to_bits()
}

// ---------------------------------------------------------------------------
// 0x00482DF0 -- lane window setup arithmetic
// ---------------------------------------------------------------------------

/// `sub_482DF0` clamps the requested start row `a10` to `[0, a7 - 1]`.
pub fn sub_482df0_index_limit(index: i32, count: i32) -> i32 {
    if index >= 0 {
        if count - 1 < index {
            count - 1
        } else {
            index
        }
    } else {
        0
    }
}

/// `sub_482DF0`: `v42 = max(max(v36, v38), v40)` where `v40` is an integer
/// extent converted to double.
pub fn sub_482df0_cross_extent(v36: f32, v38: f32, v40: i32) -> f32 {
    let mut v42 = if f64::from(v38) <= f64::from(v36) {
        v36
    } else {
        v38
    };
    if f64::from(v42) < f64::from(v40) {
        v42 = v40 as f32;
    }
    v42
}

/// `sub_482DF0`: the four rectangle sides written at `flt_726C50..C5C`
/// with the snapshot constant `flt_5960C3 = 0.5`.
pub fn sub_482df0_rect_corners(v34: f32, v35: f32, v42: f32, v43: f32, half: f32) -> [f32; 4] {
    let h = f64::from(half);
    [
        (f64::from(v35) - f64::from(v43) * h) as f32,
        (f64::from(v34) - f64::from(v42) * h) as f32,
        (f64::from(v42) * h + f64::from(v34)) as f32,
        (h * f64::from(v43) + f64::from(v35)) as f32,
    ]
}

/// `sub_482DF0`: `dword_726EA0 = (int)(v34 - v40 * 0.5 + 15.0)`.
pub fn sub_482df0_vertical_origin(v34: f32, v40: i32, half: f32) -> i32 {
    (f64::from(v34) - f64::from(v40) * f64::from(half) + 15.0) as i32
}

/// `sub_482DF0`: `dword_726EA4 = (int)(30 * a1 + v35 - v43 * 0.5 + 35.0)`.
pub fn sub_482df0_horizontal_origin(a1: i32, v35: f32, v43: f32, half: f32) -> i32 {
    (30.0 * f64::from(a1) + f64::from(v35) - f64::from(v43) * f64::from(half) + 35.0) as i32
}

// ---------------------------------------------------------------------------
// 0x00483A20 -- tabbed race setup window bounds
// ---------------------------------------------------------------------------

/// `sub_483A20`: `v15 = (a12 >= 0) ? min(a12, a10 - 1) : 0`.
pub fn sub_483a20_count_limit(a10: i32, a12: i32) -> i32 {
    if a12 >= 0 {
        if a10 - 1 >= a12 {
            a12
        } else {
            a10 - 1
        }
    } else {
        0
    }
}

/// `sub_483A20`: tab index clamped to ten and to the loaded row count.
pub fn sub_483a20_tab_index(a13: i32, a10: i32) -> i32 {
    let mut v16 = if a13 < 0 {
        0
    } else if a13 > 10 {
        10
    } else {
        a13
    };
    if v16 >= a10 {
        v16 = a10;
    }
    v16
}

/// `sub_483A20` lines 135-148: returns `(v15, v16, v19, v18)` after the tab
/// window limits are applied.
pub fn sub_483a20_tab_range(a10: i32, a12: i32, a13: i32) -> (i32, i32, i32, i32) {
    let v15 = sub_483a20_count_limit(a10, a12);
    let v16 = sub_483a20_tab_index(a13, a10);
    if v16 <= v15 && v16 <= a10 {
        let mut v19 = a10 - v16;
        if v19 > v15 {
            v19 = v15;
        }
        (v15, v16, v19, v16 + v19)
    } else {
        (v15, v16, 0, v16 - 1)
    }
}

// ---------------------------------------------------------------------------
// 0x00483F80 -- text entry key classification
// ---------------------------------------------------------------------------

/// Semantic classification of the key codes handled by `sub_483F80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key483f80 {
    Backspace,
    Enter,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Delete,
    Text,
    Other,
}

/// `sub_483F80`: key-code decision tree (`0x4800` up, `0x4B00` left,
/// `0x4D00` right, `0x5000` down, `0x5300` delete, `8` backspace,
/// `13` enter, `27` escape).  Other keys below `0x4800` are text input.
pub fn sub_483f80_classify_key(key: u16) -> Key483f80 {
    if key >= 0x4800 {
        if key == 0x4800 {
            return Key483f80::Up;
        }
        if key < 0x4D00 {
            if key == 0x4B00 {
                Key483f80::Left
            } else {
                Key483f80::Text
            }
        } else if key == 0x4D00 {
            Key483f80::Right
        } else if key < 0x5000 {
            Key483f80::Text
        } else if key == 0x5000 {
            Key483f80::Down
        } else if key == 0x5300 {
            Key483f80::Delete
        } else {
            Key483f80::Text
        }
    } else if key < 0x0D {
        if key == 8 {
            Key483f80::Backspace
        } else {
            Key483f80::Text
        }
    } else if key == 0x0D {
        Key483f80::Enter
    } else if key == 0x1B {
        Key483f80::Escape
    } else {
        Key483f80::Text
    }
}

/// `sub_483F80`: backspace decrements the text length only when non-zero.
pub fn sub_483f80_backspace(length: usize) -> usize {
    length.saturating_sub(1)
}

// ---------------------------------------------------------------------------
// 0x00484610 -- hover cursor highlight state
// ---------------------------------------------------------------------------

/// Pairfinal word written to `dword_5B8468` while the hover state is being
/// recomputed: `0x3F666666` (0.9).
pub const SUB_484610_HOVER_SCALE: u32 = 0x3F66_6666;
/// Pairfinal word written when the routine returns: `0x3F800000` (1.0).
pub const SUB_484610_RESTORED_SCALE: u32 = 0x3F80_0000;

/// `sub_484610`: highlight alpha ramps by +10 to 255 while hovered and
/// decays by 15 to zero while not hovered.
pub fn sub_484610_alpha_step(hovered: bool, alpha: i32) -> i32 {
    if hovered {
        (alpha + 10).min(255)
    } else if alpha > 0 {
        (alpha - 15).max(0)
    } else {
        0
    }
}

/// `sub_484610`: cursor changed -> arm the 100 ms re-arm timestamp; inside
/// the window only a different selection is accepted.
pub fn sub_484610_hover_ready(
    now: i32,
    deadline: i32,
    same_anchor: bool,
    same_selection: bool,
) -> bool {
    same_anchor && deadline > now && !same_selection
}

/// `sub_484610`: dialog placement clamped to the 630 x 460 screen bounds.
/// Returns `(dialog_x, dialog_y, menu_x, menu_y)`.
pub fn sub_484610_clamp_dialog(
    cursor_x: i32,
    _cursor_y: i32,
    _label_w: i32,
    label_h: i32,
    menu_w: i32,
    menu_h: i32,
) -> (i32, i32, i32, i32) {
    let dialog_x = cursor_x + 14;
    let dialog_y = label_h + 3;
    let mut menu_x = menu_w;
    if dialog_x + menu_w > 630 {
        menu_x = 630 - dialog_x;
    }
    let mut menu_y = menu_h + 22;
    if dialog_y + menu_h + 22 > 460 {
        menu_y = menu_h - dialog_y - 8;
    }
    (dialog_x, dialog_y, menu_x, menu_y)
}

// ---------------------------------------------------------------------------
// 0x00485B80 -- save slot outcome and extension
// ---------------------------------------------------------------------------

/// `sub_485B80`: extension selected for `dword_7273A0 = 0..3`.
pub fn sub_485b80_extension(mode: u32) -> Option<&'static str> {
    match mode {
        0 => Some(".rp4"),
        1 => Some(".gst"),
        2 => Some(".kot"),
        3 => Some(".trn"),
        _ => None,
    }
}

/// `sub_485B80`: final return code after probing the selected save type.
/// `probe_nonzero` is the result of the corresponding `sub_485*` probe;
/// zero continues with `sub_485B20` and returns 2.
pub fn sub_485b80_outcome(mode: u32, probe_nonzero: bool) -> i32 {
    match mode {
        0 => {
            if probe_nonzero {
                7
            } else {
                2
            }
        }
        1 | 2 | 3 => {
            if probe_nonzero {
                6
            } else {
                2
            }
        }
        _ => 2,
    }
}

// ---------------------------------------------------------------------------
// 0x0048A170 -- list row limits and colors
// ---------------------------------------------------------------------------

/// `sub_48A170`: a row fits while `row_y + row_h - top <= bottom`.
pub fn sub_48a170_row_fits(row_y: i32, row_h: i32, top: i32, bottom: i32) -> bool {
    row_y + row_h - top <= bottom
}

/// `sub_48A170`: `v31 = (float)((v21 - base) / count)` uses integer division
/// before the float conversion.
pub fn sub_48a170_row_fraction(v21: i32, base: i32, count: i32) -> f32 {
    if count == 0 {
        0.0
    } else {
        ((v21 - base) / count) as f32
    }
}

/// `sub_48A170`: the tail-state color is `0xFF0849BD` when there is more to
/// show and `0xFF505050` when the list is complete.
pub fn sub_48a170_tail_color(more: bool) -> u32 {
    if more {
        0xFF08_49BD
    } else {
        0xFF50_5050
    }
}

// ---------------------------------------------------------------------------
// 0x0048D1A0 -- race menu derived option state
// ---------------------------------------------------------------------------

/// Derived fields written by `sub_48D1A0` from the copied option block
/// `v17[0..24]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuDerived48d1a0 {
    pub v728b1c: i32,
    pub v728b20: i32,
    pub v728b38: i32,
    pub v728b28: i32,
    pub v728b34: i32,
    pub v728b24: bool,
    pub v728b30: bool,
    pub v728b2c: bool,
}

/// `sub_48D1A0`: derived option ids.  `cf_active` is the `v19` bit from the
/// racer flag byte (`0x20`); `v18` is `dword_7C4BEC == 1`.
pub fn sub_48d1a0_derive(v17: &[i32; 24], v18: bool, cf_active: bool) -> MenuDerived48d1a0 {
    let v728b1c = if v17[22] == 4 {
        if v17[4] != 0 {
            5
        } else {
            0
        }
    } else if v17[2] != 0 {
        v17[22] + 1
    } else {
        0
    };
    let v728b20 = if v17[20] == 2 {
        if v17[5] != 0 {
            3
        } else {
            0
        }
    } else if v17[3] != 0 {
        v17[20] + 1
    } else {
        0
    };
    MenuDerived48d1a0 {
        v728b1c,
        v728b20,
        v728b38: if v17[7] != 0 { v17[23] + 1 } else { 0 },
        v728b28: if v17[8] != 0 { v17[19] + 1 } else { 0 },
        v728b34: if v17[12] != 0 { v17[21] + 1 } else { 0 },
        v728b24: if v18 { false } else { v17[6] != 0 },
        v728b30: if cf_active { v17[10] != 0 } else { false },
        v728b2c: if cf_active { false } else { v17[9] != 0 },
    }
}

/// `sub_48D1A0`: map scale `(v17[18] + flt_596B98) * flt_596B9C` with the
/// snapshot constants `-1.0` and `0x3eaaaaab` (1/3).
pub fn sub_48d1a0_map_scale(v17_18: f32) -> f32 {
    ((f64::from(v17_18) + f64::from(-1.0_f32)) * f64::from(f32::from_bits(0x3eaa_aaab))) as f32
}

// ---------------------------------------------------------------------------
// 0x0048EBA0 -- property table element width
// ---------------------------------------------------------------------------

/// `sub_48EBA0`: switch on the property kind at `dword_5B669C[4 * a2]`.
/// Returns the scalar byte width for kinds that the C routine copies with
/// a fixed-width write, or `None` for variable-length string/array kinds.
pub fn sub_48eba0_scalar_width(kind: u32) -> Option<u32> {
    match kind {
        0 => Some(1),
        1 => Some(2),
        2 | 3 | 4 | 6 => Some(4),
        5 | 7 | 8 | 9 | 10 | 11 | 12 => None,
        _ => None,
    }
}

/// `sub_48EBA0`: kind 6 stores a float scalar, kinds 2/3 a dword.
pub fn sub_48eba0_kind_is_float(kind: u32) -> bool {
    kind == 6
}

// ---------------------------------------------------------------------------
// 0x0048FB30 -- race-mode option enable bits
// ---------------------------------------------------------------------------

/// `sub_48FB30`: pursuit options are active only in mode 3.
pub fn sub_48fb30_pursuit(mode: u32) -> bool {
    mode == 3
}

/// `sub_48FB30`: the game-level rows are active in modes 1 and 2.
pub fn sub_48fb30_game_level(mode: u32) -> bool {
    mode == 1 || mode == 2
}

/// `sub_48FB30`: single option enable bit.  `bit` is `0x80` for the standard
/// rows or `0x01` for the main-opponent rows.
pub fn sub_48fb30_set_enabled(prior: u8, enabled: bool, bit: u8) -> u8 {
    if enabled {
        prior & !bit
    } else {
        prior | bit
    }
}

/// `sub_48FB30`: the main-opponent car option is force-disabled in mode 3
/// (`| 0x81`) and enabled otherwise (`& 0x7E`).
pub fn sub_48fb30_opponent_car_flags(prior: u8, mode: u32) -> u8 {
    if mode == 3 {
        prior | 0x81
    } else {
        prior & 0x7E
    }
}

// ---------------------------------------------------------------------------
// 0x004927B0 -- main menu loop continuation
// ---------------------------------------------------------------------------

/// `sub_4927B0`: the two loop variables that survive one menu page result
/// (`v29` = keep running, `v30` = result code).  Cases 6/7/10/11 and the
/// non-Setup root result 3/1 terminate the loop.
pub fn sub_4927b0_continue(result: i32, is_root: bool, root_is_setup: bool) -> (bool, i32) {
    match result {
        6 | 7 | 10 | 11 => (false, result),
        1 | 3 => {
            if is_root && !root_is_setup {
                (false, 11)
            } else {
                (true, result)
            }
        }
        _ => (true, result),
    }
}

/// `sub_4927B0`: root menu setup check selects the result code 11.
pub fn sub_4927b0_root_rejects(result: i32, is_root: bool, root_is_setup: bool) -> bool {
    (result == 3 || result == 1) && is_root && !root_is_setup
}

// ---------------------------------------------------------------------------
// 0x00492FF0 -- menu action result mapping
// ---------------------------------------------------------------------------

/// `sub_492FF0`: when `v6` is zero the final switch maps the action code
/// `v7` to the public return code.  Code 15 and a satisfied `PSE Continue`
/// option both return 1.
pub fn sub_492ff0_return_code(v7: i32, continue_accepts: bool) -> i32 {
    match v7 {
        10 => 5,
        11 => 4,
        12 => 3,
        13 => 6,
        14 => 2,
        15 => 1,
        17 => 7,
        _ => {
            if continue_accepts {
                1
            } else {
                0
            }
        }
    }
}

/// `sub_492FF0`: codes 6, 10..15 and 17 consume the menu action; codes 9
/// and 5 keep the `v6` flag set; code 3/1 pops one level.
pub fn sub_492ff0_consumes_action(v7: i32) -> bool {
    matches!(v7, 6 | 10 | 11 | 12 | 13 | 14 | 15 | 17)
}

// ---------------------------------------------------------------------------
// 0x004949B0 -- fire billboard projection and cull flags
// ---------------------------------------------------------------------------

/// Output of the deterministic part of `sub_4949B0`'s per-sprite loop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FireBillboard4949b0 {
    pub scale_ratio: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub inv_w: f32,
    pub cull: u8,
}

/// `sub_4949B0`: the cull byte derived from `inv_w` and the projected
/// center (snapshot limits: x < 0 or > 3840, y < 0 or < 120, y > 2040,
/// inv_w < 0 or >= 1.0).
pub fn sub_4949b0_cull(x: f32, y: f32, inv_w: f32) -> u8 {
    if inv_w < 0.0 || inv_w >= 1.0 {
        16
    } else {
        let mut flags = 0u8;
        if y < 0.0 || y < 120.0 {
            flags |= 8;
        } else if y > 2040.0 {
            flags |= 4;
        }
        if x < 0.0 {
            flags |= 1;
        } else if x > 3840.0 {
            flags |= 2;
        }
        flags
    }
}

/// `sub_4949B0`: one fire sprite -> `(scale_ratio, center_x, center_y,
/// inv_w, cull_flags)`.  `frame_ratio` is `*(int*)v17 / *((int*)v17 + 15)`;
/// `near`/`far` are the two floats at +9/+10; `x`/`z` are the +1/+2 floats.
pub fn sub_4949b0_billboard(
    frame_ratio: f32,
    near: f32,
    far: f32,
    x: f32,
    z: f32,
    w: f32,
) -> FireBillboard4949b0 {
    let scale_ratio = f64::from(far) * (1.0 - f64::from(frame_ratio)) + f64::from(near);
    let w = if w.to_bits() & 0x7FFF_FFFF == 0 {
        f32::from_bits(0x3780_0000)
    } else {
        w
    };
    let inv_w = 1.0f64 / f64::from(w);
    let v1 = f64::from(f32::from_bits(0xC4B4_DA6E)) * inv_w * f64::from(z);
    let center_x = (f64::from(f32::from_bits(0x44B4_DA6E)) * inv_w * f64::from(x) + 1920.0) as f32;
    let center_y = (v1 + 1020.0) as f32;
    let cull = sub_4949b0_cull(center_x, center_y, inv_w as f32);
    FireBillboard4949b0 {
        scale_ratio: scale_ratio as f32,
        center_x,
        center_y,
        inv_w: inv_w as f32,
        cull,
    }
}

/// `sub_4949B0`: the four quad offsets around the projected center.  The
/// horizontal and vertical radii are computed by caller side trig calls.
pub fn sub_4949b0_quad(center: [f32; 2], radius_x: f32, radius_y: f32) -> [[f32; 4]; 4] {
    let cx = f64::from(center[0]);
    let cy = f64::from(center[1]);
    let rx = f64::from(radius_x);
    let ry = f64::from(radius_y);
    [
        [(cx - rx) as f32, (cy + ry) as f32, 0.0, 0.0],
        [(cx + ry) as f32, (cy + rx) as f32, 1.0, 0.0],
        [(cx + rx) as f32, (cy - ry) as f32, 1.0, 1.0],
        [(cx - ry) as f32, (cy - rx) as f32, 0.0, 1.0],
    ]
}

// ---------------------------------------------------------------------------
// 0x00495210 -- race menu table row count and id
// ---------------------------------------------------------------------------

/// `sub_495210`: the row count `v42` selected by the career/two-player mode
/// gates (`v40 = dword_7C4BE4 >= 2`).
#[allow(clippy::too_many_arguments)]
pub fn sub_495210_row_count(
    v40: bool,
    v853b40: bool,
    mode: u32,
    v38: bool,
    v39: bool,
    v7c4be8: bool,
    v7c4bec_le_1: bool,
) -> i32 {
    if v40 {
        if v853b40 {
            if mode == 4 {
                3
            } else {
                4
            }
        } else {
            3
        }
    } else if v38 {
        3
    } else if v39 {
        4
    } else if mode == 4 {
        3
    } else if v7c4be8 && v7c4bec_le_1 {
        5
    } else {
        4
    }
}

/// `sub_495210`: base id `v41` starts at 817 and becomes 270 or 271 in the
/// one/two player branches.
pub fn sub_495210_base_id(mode: u32) -> i32 {
    if mode != 0 {
        if mode <= 1 {
            270
        } else if mode == 2 {
            271
        } else {
            817
        }
    } else {
        817
    }
}

/// `sub_495210`: the trailing mode flag (word at +100 etc.) selected by the
/// career row branch.
pub fn sub_495210_tail_flag(v42: i32, career: bool) -> i32 {
    if v42 == 3 {
        if career {
            11
        } else {
            12
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004959E0 -- save/replay/restart button enable state
// ---------------------------------------------------------------------------

/// `sub_4959E0`: the Save Game row is enabled for career>=? only when the
/// mode is 1 or 2 and the menu is single-player/not advanced.
pub fn sub_4959e0_save_enabled(menu: i32, v7c4be4: i32, mode: u32) -> bool {
    menu <= 1 && v7c4be4 == 0 && (mode == 1 || mode == 2)
}

/// `sub_4959E0`: apply the Save Game button enable mask.  Enabled clears
/// bits 0 and 7 (`& 0x7E`); disabled sets them (`| 0x81`).
pub fn sub_4959e0_save_flags(prior: u8, enabled: bool) -> u8 {
    if enabled {
        prior & 0x7E
    } else {
        prior | 0x81
    }
}

/// `sub_4959E0`: Save Game title word is 290, Save Replay is 260, unless
/// `dword_7C4BEC == 1`.
pub fn sub_4959e0_title_word(menu: i32, replay: bool) -> u16 {
    if menu != 1 {
        if replay {
            260
        } else {
            290
        }
    } else {
        0
    }
}

/// `sub_4959E0`: restart row disable condition from the three OR terms.
pub fn sub_4959e0_restart_disabled(
    menu: i32,
    word_82650c: u16,
    v82651c: i32,
    v7c4be4: i32,
    v853b40: i32,
    mode: u32,
) -> bool {
    (menu > 1 && (word_82650c == 0 || v82651c == 2)) || (v7c4be4 != 0 && v853b40 == 0) || mode == 4
}

/// `sub_4959E0`: Save Replay row enable bit / callback choice.
pub fn sub_4959e0_replay_enabled(probe_nonzero: bool) -> bool {
    probe_nonzero
}

// ---------------------------------------------------------------------------
// 0x004967E0 -- speed graph polyline geometry
// ---------------------------------------------------------------------------

/// Geometry computed by `sub_4967E0` for the HUD speed graph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedGraph4967e0 {
    pub title_y: i32,
    pub title_y2: i32,
    pub curve_y: i32,
    pub mid_y: i32,
    pub line_y: i32,
    pub line_width: i32,
    pub center_y: i32,
    pub tail_y: Option<i32>,
}

/// `sub_4967E0`: `base_x`/`base_y` are the high words at +10/+12,
/// `width` is the dword at +100, `x0`/`x1` the floats at +88/+92.
/// Snapshot constants: 7.0, 6.0, -7.0 and -2.0 at 0x59760C..0x597618.
pub fn sub_4967e0_geometry(
    base_x: i32,
    base_y: i32,
    width: i32,
    x0: f32,
    x1: f32,
    flag_40_clear: bool,
) -> SpeedGraph4967e0 {
    let x0d = f64::from(x0);
    let x1d = f64::from(x1);
    let origin = f64::from(width) + f64::from(base_x);
    let curve_y = if x0 != x1 {
        (origin + 250.0 * x1d - 7.0) as i32
    } else {
        0
    };
    let line_y = if 250.0 * x0d >= 6.0 {
        (origin + 250.0 * x0d - 7.0) as i32
    } else {
        width + base_x + 7
    };
    let center_y = (origin + 250.0 * x0d - 2.0) as i32;
    let tail_y = if flag_40_clear {
        Some((origin + 250.0 * x1d) as i32)
    } else {
        None
    };
    SpeedGraph4967e0 {
        title_y: base_x - 5,
        title_y2: base_x + 100,
        curve_y,
        mid_y: base_y + 14,
        line_y,
        line_width: ((x1d - x0d) * 250.0 + 1.0) as i32,
        center_y,
        tail_y,
    }
}

// ---------------------------------------------------------------------------
// 0x00497500 -- race result position lookup
// ---------------------------------------------------------------------------

/// `sub_497500`: gate before applying a selected row.  Returns true when
/// the `v21[3 * v31 + 19]` / `+20` result positions should be read.
pub fn sub_497500_should_apply(v15: i32, v18: i32, v19: i32, v31: i32) -> bool {
    if v19 != 0 {
        v31 < 3
    } else {
        v15 != 0 && (v18 == -1 || v31 < v18) && v31 < 3
    }
}

/// `sub_497500`: read the two position words for row `v31`.
pub fn sub_497500_positions(table: &[i32], v31: i32) -> Option<(i32, i32)> {
    if v31 < 0 {
        return None;
    }
    let index = 3 * v31 as usize + 19;
    Some((*table.get(index)?, *table.get(index + 1)?))
}

// ---------------------------------------------------------------------------
// 0x00498530 -- statistics row result and geometry
// ---------------------------------------------------------------------------

/// `sub_498530`: result code switch for row kind `v12`.
pub fn sub_498530_result(v12: i32, v10: u32, one_player: bool) -> i32 {
    match v12 {
        1 => {
            if v10 == 0 {
                150
            } else if v10 <= 2 {
                120
            } else {
                0
            }
        }
        2 | 8 => 5,
        3 => {
            if one_player {
                3
            } else {
                2
            }
        }
        4 => 30,
        _ => 0,
    }
}

/// `sub_498530`: per-row anchor `(x, y)` from the packed word pair.
pub fn sub_498530_row_anchor(
    x_word: u32,
    y_word: u32,
    half_word: i16,
    kind_is_5: bool,
) -> (i32, i32) {
    let x = (x_word >> 16) as i32;
    let y = (y_word >> 16) as i32;
    let cx = if kind_is_5 { x + y / 2 } else { x + 5 };
    let cy = i32::from(half_word) + y / 2 - 5;
    (cx, cy)
}

/// `sub_498530`: option text color from the `BYTE2 & 2` highlight gate.
pub fn sub_498530_color(flags: u32) -> u32 {
    if flags & 0x0002_0000 != 0 {
        0xFF00_4A96
    } else {
        0xFF34_F9D5
    }
}

// ---------------------------------------------------------------------------
// 0x00498BC0 -- car-stat row result and detail colors
// ---------------------------------------------------------------------------

/// `sub_498BC0`: result code switch for row kind `a1`.
pub fn sub_498bc0_result(a1: i32, v15: u32, extra_sum: i32) -> i32 {
    match a1 {
        1 => match v15 {
            0 => 180,
            1 => 120,
            2 => 100,
            _ => 0,
        },
        2 => 8,
        3 => 3,
        4 => 30,
        8 => extra_sum,
        _ => 0,
    }
}

/// `sub_498BC0`: generic option color from the highlight bits; `-1` is the
/// highlighted text color.  The `second_bit` is `HIWORD(v15) & 2`.
pub fn sub_498bc0_option_color(flags: u32) -> u32 {
    if flags & 0x0002_0000 != 0 {
        0xFF00_4A96
    } else if (flags >> 16) & 2 != 0 {
        0xFFFF_FFFF
    } else {
        0xFF34_F9D5
    }
}

/// `sub_498BC0`: detail row color, with the row-disabled branch.
pub fn sub_498bc0_detail_color(flags: u32, active: bool) -> u32 {
    let base = if flags & 0x0002_0000 != 0 {
        0xFF00_4A96
    } else {
        0xFF1A_7C6B
    };
    if active {
        0xFFFF_FFFF
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// 0x004991A0 -- tournament row result and option color
// ---------------------------------------------------------------------------

/// `sub_4991A0`: result code switch for row kind `a1`.
pub fn sub_4991a0_result(a1: i32, v13: u32, dword_741404_ge_2: bool) -> i32 {
    match a1 {
        1 => {
            if v13 == 0 {
                180
            } else if v13 <= 2 {
                110
            } else {
                0
            }
        }
        2 => 4,
        3 => 3,
        4 => 30,
        8 => v13 as i32,
        9 => {
            if dword_741404_ge_2 {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// `sub_4991A0`: generic option color from the highlight bits.
pub fn sub_4991a0_option_color(flags: u32) -> u32 {
    if flags & 0x0002_0000 != 0 {
        0xFF00_4A96
    } else if (flags >> 16) & 2 != 0 {
        0xFFFF_FFFF
    } else {
        0xFF34_F9D5
    }
}

/// `sub_4991A0`: detail color when the second flag is set, or when the
/// `v31` "two player" flag selects `0xFF80_0000`.
pub fn sub_4991a0_detail_color(flags: u32, v31_two_player: bool) -> u32 {
    if flags & 0x0002_0000 != 0 {
        0xFF00_4A96
    } else if v31_two_player {
        0xFF80_0000
    } else {
        0xFF1A_7C6B
    }
}

// ---------------------------------------------------------------------------
// 0x00499910 -- race sheet state normalization
// ---------------------------------------------------------------------------

/// Sheet slots referenced by `sub_499910` (`dword_72AF24` switch).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetSlot499910 {
    Performance,
    HpRecords,
    Records,
    Racesummary,
    Tournament,
    Cop,
}

/// `sub_499910`: if a sheet word is not 3 it is normalized to 2.
pub fn sub_499910_normalize_sheet_word(word: u16) -> u16 {
    if word == 3 {
        3
    } else {
        2
    }
}

/// `sub_499910`: the active sheet selected by the `dword_72AF24` switch.
/// Returns `None` when the mode rejects the action (case 3, mode 2/3/5).
pub fn sub_499910_active_sheet(index: i32, mode: u32) -> Option<SheetSlot499910> {
    match index {
        0 => {
            if mode == 3 {
                Some(SheetSlot499910::Cop)
            } else {
                Some(SheetSlot499910::Racesummary)
            }
        }
        1 => {
            if mode == 3 {
                Some(SheetSlot499910::HpRecords)
            } else {
                Some(SheetSlot499910::Records)
            }
        }
        2 => Some(SheetSlot499910::Performance),
        3 => {
            if mode == 0 || (mode > 1 && mode != 4) {
                None
            } else {
                Some(SheetSlot499910::Tournament)
            }
        }
        _ => None,
    }
}

/// `sub_499910`: sheet word reads at offset 236 (or 166 for race summary),
/// and clears bit 0 of the enable byte when the sheet becomes active.
pub fn sub_499910_clear_enable(prior: u8) -> u8 {
    prior & 0xFE
}

// ---------------------------------------------------------------------------
// 0x00499C20 -- race summary sheet setup
// ---------------------------------------------------------------------------

/// `sub_499C20`: sheet geometry constants written for each sheet row.
pub const SUB_499C20_SHEET_WORD_A: u16 = 3;
pub const SUB_499C20_SHEET_WORD_B: u16 = 680;

/// `sub_499C20`: tournament selection word at +234.
pub fn sub_499c20_tournament_word(setup: bool, prior: u16) -> u16 {
    if setup {
        2
    } else {
        prior
    }
}

/// `sub_499C20`: find the first highlighted row for the current selection.
/// `records[i]` holds the record's `+488` id and whether it is usable.
pub fn sub_499c20_first_highlight(
    records: &[(i32, bool)],
    v37: i32,
    selection: i32,
    dword_7c4bec: i32,
) -> Option<i32> {
    for (i, &(id, usable)) in records.iter().enumerate() {
        let i = i as i32;
        if usable && (selection == id || (dword_7c4bec == 1 && id == 1)) && i >= v37 {
            return Some(i - v37 + 1);
        }
    }
    None
}

/// `sub_499C20`: summary sheet state constants written at +232..+238 and
/// +166..+168.
pub fn sub_499c20_sheet_state(which: u8) -> (u16, u16) {
    match which {
        0 => (SUB_499C20_SHEET_WORD_A, SUB_499C20_SHEET_WORD_B),
        1 => (2, SUB_499C20_SHEET_WORD_B),
        _ => (3, SUB_499C20_SHEET_WORD_B),
    }
}

// ---------------------------------------------------------------------------
// 0x0049E0B0 -- proportional text line layout
// ---------------------------------------------------------------------------

/// Layout of one `sub_49E0B0` text line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextLine49e0b0 {
    pub ratio: f32,
    pub color_high: u32,
    pub color_argb: u32,
    pub x: i32,
    pub y: i32,
    pub gradient_lines: bool,
}

/// `sub_49E0B0`: convert the running split offset into the line fraction
/// used for fade/highlight (`1/7`, `1/30`, `255.0`, `20.0`, `6.0`, `4.0`).
pub fn sub_49e0b0_line_fraction(split_y: i32, cumulative_before: i32) -> (f64, i32) {
    let v19 = f64::from(split_y) - f64::from(cumulative_before) * (1.0 / 7.0);
    let v65 = v19 as i32;
    let mut v60 = if v65 >= 0 {
        f64::from(v65) * (1.0 / 30.0)
    } else {
        0.1
    };
    if v60 > 1.0 {
        v60 = 1.0;
    }
    (v60, v65)
}

/// `sub_49E0B0`: line alpha byte and shift color.  Fully opaque lines use
/// `0xFF00_0000`; other lines shift the green channel by
/// `(int)(v60 * 255.0) << 24` and interpolate x by `v60 * (2/3)`.
pub fn sub_49e0b0_style(v60: f64, v77: f32, base_x: i32, base_y: i32) -> (u32, i32, i32, bool) {
    if v60 == 1.0 {
        (0xFF00_0000, v77 as i32 + base_x, base_y, false)
    } else {
        let a = (v60 * 255.0) as i32;
        let charged = a << 24;
        let x = (f64::from(v77) * 2.0 * (1.0 / 3.0) + f64::from(base_x)
            - f64::from(v77) * v60 * (2.0 / 3.0)) as i32;
        let y = (f64::from(v77) * 0.5 + f64::from(base_y)) as i32;
        (charged as u32, x, y, v60 > 0.2 && v60 < 1.0)
    }
}

/// `sub_49E0B0`: the 15 gradient guide vertices use `(33*i, 30*i)` scaled
/// by `1 - v60`, with alpha `1 + 4 * (1 - v60)`.
pub fn sub_49e0b0_guide_points(v60: f64) -> Vec<[i32; 3]> {
    if !(v60 > 0.2 && v60 < 1.0) {
        return Vec::new();
    }
    let inv = 1.0 - v60;
    (0..15)
        .map(|i| {
            let alpha = (inv * 4.0 + 1.0) as i32;
            [
                (33.0 * i as f64 * inv) as i32,
                (30.0 * i as f64 * inv) as i32,
                alpha,
            ]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 0x0049FF10 -- code entry state machine
// ---------------------------------------------------------------------------

/// `sub_49FF10`: advance the `T`, `R`, two-digit state machine
/// (`dword_72B5A4` 0..3, accumulator `dword_72B5A8`).  Returns `Some(value)`
/// when a complete value `0..=14` is accepted; a complete value above 14 is
/// rejected and resets the machine.
pub fn sub_49ff10_advance(state: &mut u32, value: &mut u32, key: u32) -> Option<u32> {
    let key = if (b'a' as u32..=b'z' as u32).contains(&key) {
        key - 32
    } else {
        key
    };
    match *state {
        0 => {
            if key == b'T' as u32 {
                *state = 1;
            }
        }
        1 => {
            if key == b'R' as u32 {
                *state = 2;
            } else {
                *state = 0;
            }
        }
        2 => {
            if (b'0' as u32..=b'9' as u32).contains(&key) {
                *state = 3;
                *value = 10 * (key - b'0' as u32);
            } else {
                *state = 0;
            }
        }
        3 => {
            if (b'0' as u32..=b'9' as u32).contains(&key) {
                *value += key - b'0' as u32;
                let result = if *value <= 14 { Some(*value) } else { None };
                *state = 0;
                return result;
            }
            *state = 0;
        }
        _ => *state = 0,
    }
    None
}

/// `sub_49FF10`: shortcut option 0..5 sets its own bit; option 6 arms all
/// six bits (`0x3F`).  Returns the new mask and whether a shortcut fired.
pub fn sub_49ff10_shortcut(mask: u32, option: u32) -> Option<u32> {
    match option {
        0..=5 => {
            let bit = 1u32 << option;
            if mask & bit == 0 {
                Some(mask | bit)
            } else {
                None
            }
        }
        6 => Some(mask | 0x3F),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x004A21C0 -- slideshow tick/cache restore
// ---------------------------------------------------------------------------

/// `sub_4A21C0`: save the cache dword, then at the end restore it and stamp
/// the frame tick.  The clear request flag is consumed on the same call.
/// Returns `(restored_cache, stamp, new_clear_flag)`.
pub fn sub_4a21c0_restore(
    saved_cache: i32,
    now_tick: i32,
    clear_requested: bool,
) -> (i32, i32, bool) {
    let stamp = now_tick;
    let flag = if clear_requested {
        false
    } else {
        clear_requested
    };
    (saved_cache, stamp, flag)
}

// ---------------------------------------------------------------------------
// 0x004A2B70 -- dyno bar heights and colors
// ---------------------------------------------------------------------------

/// One of the two mirrored bars drawn per graph slot by `sub_4A2B70`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynoBar4a2b70 {
    pub value: i32,
    pub height: i32,
    pub color: u32,
}

/// `sub_4A2B70`: `145 * value / 20 + 458`, snapped to 469 when the result
/// lies in the 463..468 band.
pub fn sub_4a2b70_bar_height(value: i32) -> i32 {
    let height = 145 * value / 20 + 458;
    if height - 463 < 6 {
        469
    } else {
        height
    }
}

/// `sub_4A2B70`: color selection for the two bars at index `i`
/// (`v18[i]` and `v18[i + 5]`).  Returns `(first, second)` where `first`
/// is the bar for `v18[i + 5]`.
pub fn sub_4a2b70_bars(
    v18: &[i32],
    i: usize,
    alpha: u32,
) -> Option<(DynoBar4a2b70, DynoBar4a2b70)> {
    let a = *v18.get(i)?;
    let b = *v18.get(i + 5)?;
    let high = alpha << 24;
    let (c_a0, c_a1) = if b < a {
        (0x006D_0000 | high, 0x00FD_0004 | high)
    } else {
        (0x0000_6D01 | high, 0x0002_FE01 | high)
    };
    let (c_b0, c_b1) = if a >= b {
        (0x0000_6D01 | high, 0x0002_FE01 | high)
    } else {
        (0x006D_0000 | high, 0x00FD_0004 | high)
    };
    let _ = (c_a1, c_b1);
    Some((
        DynoBar4a2b70 {
            value: b,
            height: sub_4a2b70_bar_height(b),
            color: c_a0,
        },
        DynoBar4a2b70 {
            value: a,
            height: sub_4a2b70_bar_height(a),
            color: c_b0,
        },
    ))
}

// ---------------------------------------------------------------------------
// 0x004AAC80 -- text row color mapping
// ---------------------------------------------------------------------------

/// `sub_4AAC80`: color switch for `*(a1 + 108)`.
pub fn sub_4aac80_row_color(index: i32) -> u32 {
    match index {
        0 => 0xFF0B_5BC8,
        1 => 0xFF34_F9D5,
        2 => 0xFFD5_9428,
        3 => 0xFF5A_BEFF,
        4 => 0xFFFF_FFFF,
        5 => 0xFF00_4A96,
        6 => 0xFF1A_7C6B,
        7 => 0xFFFF_E440,
        other => other as u32,
    }
}

/// `sub_4AAC80`: final render color, including the disabled override and
/// the panel alpha (`0xFF000000`, or `0x66000000` when the panel state is
/// active).
pub fn sub_4aac80_render_color(index: i32, disabled: bool, panel_alpha: u32) -> u32 {
    let base = if disabled {
        0xFF90_8080
    } else {
        sub_4aac80_row_color(index)
    };
    (base & 0x00FF_FFFF) | panel_alpha
}

/// `sub_4AAC80`: text kind switch: 0 -> 0, 1 -> 4, 2 -> 5.
pub fn sub_4aac80_text_kind(selector: u16) -> i32 {
    match selector {
        0 => 0,
        1 => 4,
        2 => 5,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x004ACC60 -- result row vertical metrics
// ---------------------------------------------------------------------------

/// `sub_4ACC60`: the two score-derived vertical values
/// `count * 480.0 / total` and `bonus * 480.0 / total + first`.
pub fn sub_4acc60_score_y(count: i32, bonus: i32, total: i32) -> (i32, i32) {
    if total == 0 {
        return (0, 0);
    }
    let v33 = f64::from(count) * 480.0 / f64::from(total);
    let v21 = f64::from(bonus) * 480.0 / f64::from(total) + v33;
    (v33 as i32, v21 as i32)
}

/// `sub_4ACC60`: the short-row height uses the measured text height + 10
/// followed by the snapshot constant 48.0.
pub fn sub_4acc60_short_row_height(measured_text_height: i32) -> i32 {
    (f64::from(measured_text_height + 10) + 48.0) as i32
}

/// `sub_4ACC60`: the elapsed-style correction
/// `(double)v42 + 15.0` or `(double)v42 - 15.0`.
pub fn sub_4acc60_apply_shift(v42: i32, up: bool) -> i32 {
    if up {
        (f64::from(v42) + 15.0) as i32
    } else {
        (f64::from(v42) - 15.0) as i32
    }
}

// ---------------------------------------------------------------------------
// 0x004AD830 -- car-name category resolution
// ---------------------------------------------------------------------------

/// Name-category predicates for the `sub_4AD830` cascade.
#[derive(Debug, Clone, Copy, Default)]
pub struct CarNameFlags4ad830 {
    pub is_opcars: bool,
    pub is_car2: bool,
    pub is_cars: bool,
    pub is_showroom: bool,
    pub is_owned: bool,
}

/// `sub_4AD830`: resolve the car index from the later matching name rule.
/// `*a2` is the current category/index.
pub fn sub_4ad830_car_index(
    category: i32,
    flags: CarNameFlags4ad830,
    owned_index: i32,
) -> Option<i32> {
    let mut v46 = -1;
    if flags.is_opcars && category >= 5 {
        v46 = category - 5;
    }
    if flags.is_car2 {
        v46 = category;
    }
    if flags.is_cars {
        v46 = category;
    }
    if flags.is_showroom {
        v46 = category;
    }
    if flags.is_owned {
        v46 = owned_index;
    }
    if v46 == -1 {
        None
    } else {
        Some(v46)
    }
}

/// `sub_4AD830`: the final `"%s (%d %s)"` track label takes the lap count and
/// the translated track name.
pub fn sub_4ad830_track_label(name: &str, laps: i32, extra: &str) -> String {
    format!("{name} ({laps} {extra})")
}

// ---------------------------------------------------------------------------
// 0x004AE8F0 -- list box navigation state
// ---------------------------------------------------------------------------

/// Cursor/window state of the `sub_4AE8F0` list box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListWindow4ae8f0 {
    pub cursor: u16,
    pub top: u16,
    pub bottom: u16,
}

/// `sub_4AE8F0`: clamp a row index into `[0, count - 1]`.
pub fn sub_4ae8f0_clamp(value: i32, count: i32) -> u16 {
    if value >= 0 {
        if value <= count - 1 {
            value as u16
        } else {
            (count - 1) as u16
        }
    } else {
        0
    }
}

/// `sub_4AE8F0`: enter edit mode on the selected row and centre the
/// `page`-row window on it.
pub fn sub_4ae8f0_enter_layout(selection: u16, page: u16) -> ListWindow4ae8f0 {
    if selection < page {
        ListWindow4ae8f0 {
            cursor: selection,
            top: 0,
            bottom: page.wrapping_sub(1),
        }
    } else {
        ListWindow4ae8f0 {
            cursor: selection,
            bottom: selection,
            top: selection.wrapping_sub(page.wrapping_sub(1)),
        }
    }
}

/// `sub_4AE8F0`: one cursor step with the window following at the edges.
/// `delta` is +1/-1; `page` is the paging increment for `0x4900/0x5100`.
pub fn sub_4ae8f0_step(window: &mut ListWindow4ae8f0, delta: i32, count: i32, page: i32) -> bool {
    let cursor = sub_4ae8f0_clamp(i32::from(window.cursor) + delta, count);
    window.cursor = cursor;
    if delta > 0 {
        if i32::from(window.cursor) > i32::from(window.bottom) {
            window.bottom = window.bottom.saturating_add(1);
            window.top = window.top.saturating_add(1);
        }
    } else if i32::from(window.cursor) < i32::from(window.top) {
        window.bottom = window.bottom.saturating_sub(1);
        window.top = window.top.saturating_sub(1);
    }
    let _ = page;
    true
}

/// `sub_4AE8F0`: page-step cursor movement (`0x4900` page up / `0x5100`
/// page down) from the low key branch.
pub fn sub_4ae8f0_page(window: &mut ListWindow4ae8f0, direction: i32, count: i32, page: i32) {
    let cursor = i32::from(window.cursor) + direction * page;
    window.cursor = sub_4ae8f0_clamp(cursor, count);
    if direction > 0 {
        if i32::from(window.cursor) > i32::from(window.bottom) {
            window.bottom = window.cursor;
            window.top = window.bottom.saturating_sub((page - 1) as u16);
        }
    } else if i32::from(window.cursor) < i32::from(window.top) {
        window.top = window.cursor;
        window.bottom = window.top.saturating_add((page - 1) as u16);
    }
}

// ---------------------------------------------------------------------------
// 0x004AF7A0 -- second list box navigation
// ---------------------------------------------------------------------------

/// `sub_4AF7A0`: clamp a 32-bit cursor into `[0, count - 1]`.
pub fn sub_4af7a0_clamp(value: i32, count: i32) -> i32 {
    if value >= 0 {
        if count - 1 >= value {
            value
        } else {
            count - 1
        }
    } else {
        0
    }
}

/// `sub_4AF7A0`: click-to-row mapping.  `row` is `sub_4EC950(.., 16)`;
/// `rows_visible` is the high word at +108 and `top` the high word at +110.
pub fn sub_4af7a0_click_row(
    row: i32,
    rows_visible: i32,
    count: i32,
    current: i32,
    top: i32,
) -> Option<i32> {
    if row >= 0 && rows_visible > row && row < count && row + top != current {
        Some(sub_4af7a0_clamp(top + row, count))
    } else {
        None
    }
}

/// `sub_4AF7A0`: cursor change for the 0x4800 / 0x5000 keys.
pub fn sub_4af7a0_step_cursor(
    cursor: i32,
    top: i32,
    bottom: i32,
    count: i32,
    down: bool,
) -> (i32, i32, i32) {
    let new_cursor = sub_4af7a0_clamp(if down { cursor + 1 } else { cursor - 1 }, count);
    let mut new_top = top;
    let mut new_bottom = bottom;
    if down {
        if new_cursor > bottom {
            new_bottom += 1;
            new_top += 1;
        }
    } else if top > new_cursor {
        new_bottom -= 1;
        new_top -= 1;
    }
    (new_cursor, new_top, new_bottom)
}

/// `sub_4AF7A0`: page movement for the 0x4900 / 0x5100 keys.
pub fn sub_4af7a0_page_cursor(cursor: i32, count: i32, delta: i32) -> i32 {
    sub_4af7a0_clamp(cursor + delta, count)
}

// ---------------------------------------------------------------------------
// 0x004B5FE0 -- gauge fade and sample clamp
// ---------------------------------------------------------------------------

/// `sub_4B5FE0`: fade the gauge value by 0.95 and zero it below 0.01.
/// Returns `(new_value, mode_word)` where `mode_word` is 0 while fading
/// (dword_728CD8 != 0) and 1 otherwise.
pub fn sub_4b5fe0_fade(value: f32, fading: bool) -> (f32, u16) {
    if fading {
        let scaled = value * f32::from_bits(0x3F73_3333);
        let out = if f64::from(scaled).abs() < 0.01 {
            0.0
        } else {
            scaled
        };
        (out, 0)
    } else {
        (value, 1)
    }
}

/// `sub_4B5FE0`: clamp the hardware sample into `[0, 0x10000]`.
pub fn sub_4b5fe0_clamp_sample(sample: i32) -> i32 {
    if sample >= 0 {
        if sample <= 0x10000 {
            sample
        } else {
            0x10000
        }
    } else {
        0
    }
}

/// `sub_4B5FE0`: object headroom offset `v16 - height * 2.0`.
pub fn sub_4b5fe0_overhead_y(y: f32, height: f32) -> f32 {
    let v16 = f64::from(y) - f64::from(height) * 2.0;
    v16 as f32
}

// ---------------------------------------------------------------------------
// 0x004B7290 -- menu car preview selection
// ---------------------------------------------------------------------------

/// `sub_4B7290`: one random acceptance test.  `candidate % count` is
/// rejected when it equals the previous index and more than two choices
/// exist; the caller retries until `Some` is produced.
pub fn sub_4b7290_pick_index(candidate: u32, count: u32, previous: i32) -> Option<i32> {
    if count == 0 {
        return None;
    }
    let index = (candidate % count) as i32;
    if count > 2 && index == previous {
        None
    } else {
        Some(index)
    }
}

/// `sub_4B7290`: the directly indexed preview ids for menu kinds 1, 2, 5.
pub fn sub_4b7290_direct_car_id(
    kind: u16,
    v7c4b40: i32,
    v7c4b94: i32,
    v7c4ce4: i32,
) -> Option<i32> {
    match kind {
        1 => Some(v7c4b40),
        2 => Some(v7c4b94),
        5 => Some(v7c4ce4),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x004BEB60 -- scrolling panel height animation
// ---------------------------------------------------------------------------

/// `sub_4BEB60`: opening (state 2) grows the panel by 20 to 680, closing
/// (state 1) shrinks by 20 until `min_y`.  Returns the new `(state, y)`.
pub fn sub_4beb60_scroll_step(state: u16, y: i32, min_y: i32) -> (u16, i32) {
    let mut state = state;
    let mut y = y;
    if state == 2 {
        y += 20;
        if y >= 680 {
            state = 3;
            y = 680;
        }
    }
    if state == 1 {
        y -= 20;
        if y <= min_y {
            state = 0;
            y = min_y;
        }
    }
    (state, y)
}

/// `sub_4BEB60`: row-count arithmetic: `v2 = min(scroll, total)` and
/// `v22 = (v2 + 1) * row_height`.
pub fn sub_4beb60_visible_rows(scroll: i32, total: i32, row_height: i32) -> (i32, i32) {
    let v2 = if scroll >= total { total } else { scroll };
    (v2, (v2 + 1) * row_height)
}

/// `sub_4BEB60`: the per-row selected flag bits (`1` selected, `2` when
/// highlighted, `4` when active).
pub fn sub_4beb60_row_flags(selected: bool, highlighted: bool, active: bool) -> i32 {
    let mut v29 = if selected { 1 } else { 0 };
    if highlighted {
        v29 |= 2;
    }
    if active {
        v29 |= 4;
    }
    v29
}

// ---------------------------------------------------------------------------
// 0x004C3B10 -- opponent selection rejection and bucket choice
// ---------------------------------------------------------------------------

/// `sub_4C3B10`: sample adjustment `(double)v46 + v57 + (-50.0)`.
pub fn sub_4c3b10_adjust(sample: i32, mid: f32) -> f64 {
    f64::from(sample) + f64::from(mid) - 50.0
}

/// `sub_4C3B10`: the retry condition for the two rejection loops.
pub fn sub_4c3b10_needs_reroll(adjusted: f64, low: f32, high: f32) -> bool {
    adjusted < f64::from(low) || adjusted > f64::from(high)
}

/// `sub_4C3B10`: choose the non-empty candidate bucket for the sampled
/// index: >67 picks the last bucket, >34 the middle one when available.
pub fn sub_4c3b10_bucket(sample: i32, counts: [i32; 3]) -> usize {
    if sample > 67 && counts[2] != 0 {
        2
    } else if sample > 34 && counts[1] != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004C4F40 -- result score tier and speed range helpers
// ---------------------------------------------------------------------------

/// `sub_4C4F40`: the printed rating uses `sub_472530(..) * 20.0` truncated.
pub fn sub_4c4f40_rating(raw_rating: f64) -> i32 {
    (raw_rating * 20.0) as i32
}

/// `sub_4C4F40`: tier from `v29`: below 1.0 -> 0, up to 2.0 -> 1, else 2.
pub fn sub_4c4f40_tier(v29: f32) -> i32 {
    if v29 >= 1.0 {
        if f64::from(v29) >= 2.0 {
            2
        } else {
            1
        }
    } else {
        0
    }
}

/// `sub_4C4F40`: `dword_7C4D18 = (int)((v29 - trunc(v29)) * 6.0 + 0.5)`.
pub fn sub_4c4f40_fraction_percent(v29: f32) -> i32 {
    let whole = v29.trunc();
    ((f64::from(v29) - f64::from(whole)) * 6.0 + 0.5) as i32
}

/// `sub_4C4F40`: a loaded record count raises the tier by one, capped at 2.
pub fn sub_4c4f40_adjusted_tier(base: i32, v32: i32) -> i32 {
    let mut v64 = base;
    if v32 > 0 {
        v64 += 1;
    }
    if v32 > 1 {
        v64 += 1;
    }
    v64.min(2)
}

/// `sub_4C4F40`: candidate selection range for the speed sweep
/// (`base - 50 + rng % 51 + offset`, retried until inside `[lo, hi]`).
pub fn sub_4c4f40_sweep_in_range(value: i32, lo: i32, hi: i32) -> bool {
    value >= lo && value <= hi
}

// ---------------------------------------------------------------------------
// 0x004C5A30 -- career standings bucket allocation
// ---------------------------------------------------------------------------

/// `sub_4C5A30`: tier selected from `word_5B46CA[dword_7C4CE4]`.
pub fn sub_4c5a30_tier(track_word: u16) -> i32 {
    if track_word < 0x211 {
        1
    } else if track_word == 530 {
        2
    } else {
        1
    }
}

/// `sub_4C5A30`: distribution `(dword_7C4CA0, dword_7C4D5C, dword_7C4D54,
/// dword_7C4D58)` for `available` (dword_7C4D4C) and `owned`
/// (dword_7C4D50) cars in the mode 2/3/4 branch.
pub fn sub_4c5a30_fill(available: i32, owned: i32) -> (i32, i32, i32, i32) {
    if owned == 0 {
        let d5c = if available >= 4 { owned } else { 1 };
        let mut d58 = 8 - d5c - available;
        if d58 > 5 {
            d58 = 5;
        }
        if d58 <= 1 {
            d58 = 1;
        }
        (9, d5c, 0, d58)
    } else if available != 0 {
        let mut v6 = 8 - available - owned;
        if v6 > 4 {
            v6 = 4;
        }
        if v6 <= 0 {
            v6 = 0;
        }
        (8, v6, 0, 0)
    } else {
        let d5c = if owned >= 5 { available } else { 1 };
        let mut d54 = 8 - d5c - owned;
        if d54 > 5 {
            d54 = 5;
        }
        if d54 <= 1 {
            d54 = 1;
        }
        (7, d5c, d54, 0)
    }
}

/// `sub_4C5A30`: the two total fields at +0x48 and +0x44.
pub fn sub_4c5a30_totals(available: i32, owned: i32, d5c: i32, d54: i32, d58: i32) -> (i32, i32) {
    (owned + available, d5c + d54 + d58 + owned + available)
}

// ---------------------------------------------------------------------------
// 0x004C9050 -- wheel radius / angle scaling
// ---------------------------------------------------------------------------

/// `sub_4C9050`: the six stored floats `a4 * 3000^k`, k = 1..6.  The
/// snapshot constants are `dbl_5994FB = 3000.0` and `flt_5994F3 =
/// 0.0027777778` (1/360).
pub fn sub_4c9050_series(a4: f64) -> [f32; 6] {
    let mut value = a4;
    let mut out = [0.0f32; 6];
    for slot in &mut out {
        value *= 3000.0;
        *slot = value as f32;
    }
    out
}

/// `sub_4C9050`: `flt_7C8AA4 = (double)v31 * flt_5994F3`.
pub fn sub_4c9050_parse_angle(raw: i32) -> f32 {
    (f64::from(raw) * f64::from(f32::from_bits(0x3B36_0B61))) as f32
}

/// `sub_4C9050`: the `v22 = flt_7C8AA8 + dbl_599503` offset with the
/// snapshot constant -0.25.
pub fn sub_4c9050_angle_offset(angle: f32) -> f32 {
    (f64::from(angle) - 0.25) as f32
}

// ---------------------------------------------------------------------------
// 0x004D1C80 -- opponent row mode classification
// ---------------------------------------------------------------------------

/// Classification bits computed at the top of `sub_4D1C80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeFlags4d1c80 {
    pub v51: bool,
    pub v43: bool,
    pub v52: bool,
}

/// `sub_4D1C80`: `kind` is `dword_661968[a1[1]]`; when `dword_7C4CF4` is
/// non-zero, kinds 2 and 3 swap their `v43`/`v52` roles.
pub fn sub_4d1c80_mode_flags(kind: i32, cf_override: bool) -> ModeFlags4d1c80 {
    let v51 = kind == 1;
    let mut v43 = kind == 3;
    let mut v52 = kind == 2;
    if cf_override {
        v43 = kind == 2;
        v52 = kind == 3;
    }
    ModeFlags4d1c80 { v51, v43, v52 }
}

/// `sub_4D1C80`: row gate `!v51 || sub_4D1C40() != 0`.
pub fn sub_4d1c80_row_gate(flags: ModeFlags4d1c80, gate: bool) -> bool {
    !flags.v51 || gate
}

/// `sub_4D1C80`: the four-byte color split from a packed color word.
pub fn sub_4d1c80_color_bytes(packed: i32) -> [i32; 4] {
    let bytes = packed.to_le_bytes();
    [
        i32::from(bytes[2]),
        i32::from(bytes[1]),
        i32::from(bytes[0]),
        127,
    ]
}

/// `sub_4D1C80`: the secondary alpha is `255 - v28`.
pub fn sub_4d1c80_inverse_alpha(v28: i32) -> i32 {
    255 - v28
}

// ---------------------------------------------------------------------------
// 0x004D3CF0 -- gauge labels, colors and curve offsets
// ---------------------------------------------------------------------------

/// `sub_4D3CF0`: gear label from `byte + 1107`: 0 -> 'R', 1 -> 'N', else
/// the digit for `(byte - 1)`.
pub fn sub_4d3cf0_gear_label(gear_byte: u8) -> char {
    let v63 = i32::from(gear_byte) - 1;
    if v63 == -1 {
        'R'
    } else if v63 <= 0 {
        'N'
    } else {
        char::from_u32((v63 + 48) as u32).unwrap_or('?')
    }
}

/// `sub_4D3CF0`: `(v64, v65) = (v32 / 1000, v32 / 100 % 10)`.
pub fn sub_4d3cf0_speed_digits(v54: f32) -> (i32, i32) {
    let v32 = v54 as i32;
    (v32 / 1000, v32 / 100 % 10)
}

/// `sub_4D3CF0`: decimal separator chosen by `dword_7C3C10`.
pub fn sub_4d3cf0_speed_separator(race_mode: i32) -> char {
    if matches!(race_mode, 1 | 2 | 5) {
        ','
    } else {
        '.'
    }
}

/// `sub_4D3CF0`: `v51 = 5 * max_speed / 6 < speed_value`.
pub fn sub_4d3cf0_over_speed(max_speed: i32, speed_value: i32) -> bool {
    5 * max_speed / 6 < speed_value
}

/// `sub_4D3CF0`: choose the tachometer color word.  `v63` is gear-1,
/// `v62` the current gear count, `flags` is `dword_853B5C`.
pub fn sub_4d3cf0_tach_color(
    v62: i32,
    v63: i32,
    v51: bool,
    is_player: bool,
    flags: u32,
    gear_count_minus_two: i32,
) -> u32 {
    let mut color = 0xFFC0_C0C0;
    if v62 != 0 && is_player && flags & 0x10 == 0 {
        if v62 - 1 >= v63 {
            color = 0x9FFA_0000;
        } else {
            color = 0x9FFA_FA00;
        }
    }
    if v51 && flags & 0x10 == 0 && gear_count_minus_two != v63 {
        0x9FFA_0000
    } else {
        color
    }
}

/// `sub_4D3CF0`: the two curve offsets before the endpoint update
/// (`v66` and `v61` in the decompiled body).
pub fn sub_4d3cf0_curve_offsets(
    v47: f32,
    v48: f32,
    v49: f32,
    v50: f32,
    tach: i32,
    ticks: i32,
) -> (f64, f64) {
    let v18 = f64::from(tach);
    let v19 = f64::from(ticks);
    let v66 = (f64::from(v50) - f64::from(v48)) * 0.5 - v18 * 32.0 * 0.001_171_875;
    let v61 = 0.5 * (f64::from(v49) - f64::from(v47)) - 0.002_083_333_4 * 32.0 * v19;
    (v66, v61)
}

// ---------------------------------------------------------------------------
// 0x004E5DE0 -- text scroll box key handling
// ---------------------------------------------------------------------------

/// State of the `sub_4E5DE0` scroll box: `top` is word +150, `cursor` word
/// +152, `max_visible` word +142.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scroll4e5de0 {
    pub top: i32,
    pub cursor: i32,
    pub max_visible: i32,
}

/// `sub_4E5DE0`: arrow/page key handling.  Returns true when the key was
/// consumed (C returns 2).
pub fn sub_4e5de0_nav(state: &mut Scroll4e5de0, key: u16, item_count: i32) -> bool {
    match key {
        0x5000 => {
            state.cursor += 1;
            if state.cursor >= item_count {
                state.cursor -= 1;
                return false;
            }
            if state.cursor >= state.max_visible {
                state.cursor -= 1;
                state.top += 1;
            }
            true
        }
        0x5100 => {
            state.top += state.max_visible;
            if state.top > item_count {
                state.top = (item_count - state.max_visible).max(0);
                state.cursor = 0;
            }
            true
        }
        0x4900 => {
            state.top -= state.max_visible;
            if state.top < 0 {
                state.top = 0;
                state.cursor = 0;
            }
            true
        }
        0x4800 => {
            if state.cursor != 0 {
                state.cursor -= 1;
            } else if state.top == 0 {
                return false;
            } else {
                state.top -= 1;
            }
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 0x004E80D0 -- tile grid geometry
// ---------------------------------------------------------------------------

/// Grid description produced by `sub_4E80D0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileGrid4e80d0 {
    pub cols: i32,
    pub rows: i32,
    pub step: i32,
    pub cell: i32,
}

/// `sub_4E80D0`: `(size + 63) >> 6` tile count.
pub fn sub_4e80d0_tile_count(size: i32) -> i32 {
    (size + 63) >> 6
}

/// `sub_4E80D0`: grid dimensions for a `width x height` render target.
pub fn sub_4e80d0_grid(width: i32, height: i32, two_player: bool) -> TileGrid4e80d0 {
    let step = if two_player { 2 } else { 1 };
    TileGrid4e80d0 {
        cols: sub_4e80d0_tile_count(width),
        rows: sub_4e80d0_tile_count(height),
        step,
        cell: step << 6,
    }
}

/// `sub_4E80D0`: tile origin in target coordinates for grid slot `(k, j)`.
pub fn sub_4e80d0_tile_origin(
    base_x: i32,
    base_y: i32,
    grid: TileGrid4e80d0,
    k: i32,
    j: i32,
) -> (f32, f32) {
    (
        (base_x + k * grid.cell) as f32,
        (base_y + j * grid.cell) as f32,
    )
}

/// `sub_4E80D0`: four quad corners for one tile starting at `(x, y)`:
/// `[(x,y), (x+cell,y), (x+cell,y+cell), (x,y+cell)]`.
pub fn sub_4e80d0_tile_quad(x: f32, y: f32, cell: i32) -> [[f32; 2]; 4] {
    let c = cell as f32;
    [[x, y], [x + c, y], [x + c, y + c], [x, y + c]]
}

/// `sub_4E80D0`: partial edge tile scaling
/// `((remainder) - 1/step) * 0.015625`.
pub fn sub_4e80d0_edge_scale(remainder: i32, step: i32) -> f32 {
    ((f64::from(remainder) - 1.0 / f64::from(step)) * 0.015625) as f32
}

// ---------------------------------------------------------------------------
// 0x004F5480 -- steering dead zone helpers
// ---------------------------------------------------------------------------

/// `sub_4F5480`: clamp the steering correction into `[-0.5, 0.5]` using
/// the snapshot floats `flt_59A4E5 = 0.5` and `flt_59A4E9 = -0.5`.
pub fn sub_4f5480_clamp_half(value: f32) -> f32 {
    let hi = f32::from_bits(0x3F00_0000);
    let lo = f32::from_bits(0xBF00_0000);
    if value > hi {
        hi
    } else if value < lo {
        lo
    } else {
        value
    }
}

/// `sub_4F5480`: `v111` is `+1.0` when the lateral value is negative and
/// `-1.0` otherwise.
pub fn sub_4f5480_direction(lateral: f32) -> f32 {
    if lateral < 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// `sub_4F5480`: the steering blend weight gate compares `abs(value)`
/// with `dword_676134`, snapshot word `0x3f5eb852` (0.87).
pub fn sub_4f5480_past_dead_zone(value: f32) -> bool {
    value.abs() >= f32::from_bits(0x3F5E_B852)
}

/// `sub_4F5480`: `1.0 - abs(corrected - lateral)`-style blend weight.
pub fn sub_4f5480_blend_weight(corrected: f32, lateral: f32) -> f32 {
    (1.0 - (f64::from(corrected) - f64::from(lateral)).abs()) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch217_sub_482df0_window_geometry() {
        assert_eq!(sub_482df0_index_limit(5, 10), 5);
        assert_eq!(sub_482df0_index_limit(20, 10), 9);
        assert_eq!(sub_482df0_index_limit(-1, 10), 0);
        assert_eq!(sub_482df0_cross_extent(3.0, 2.0, 4), 4.0);
        assert_eq!(sub_482df0_cross_extent(3.0, 5.0, 4), 5.0);
        assert_eq!(
            sub_482df0_rect_corners(100.0, 50.0, 40.0, 20.0, 0.5),
            [40.0, 80.0, 120.0, 60.0]
        );
        assert_eq!(sub_482df0_vertical_origin(100.0, 40, 0.5), 95);
        assert_eq!(sub_482df0_horizontal_origin(2, 50.0, 20.0, 0.5), 135);
        assert_eq!(f32_bits(-15.0), 0xC170_0000);
        assert_eq!(f32_bits(35.0), 0x420C_0000);
        assert_eq!(f32_bits(0.5), 0x3F00_0000);
    }

    #[test]
    fn batch217_sub_483a20_tab_window() {
        assert_eq!(sub_483a20_count_limit(5, 3), 3);
        assert_eq!(sub_483a20_count_limit(5, -1), 0);
        assert_eq!(sub_483a20_count_limit(5, 9), 4);
        assert_eq!(sub_483a20_tab_index(13, 10), 10);
        assert_eq!(sub_483a20_tab_index(-1, 10), 0);
        assert_eq!(sub_483a20_tab_index(2, 2), 2);
        assert_eq!(sub_483a20_tab_range(5, 3, 2), (3, 2, 3, 5));
        assert_eq!(sub_483a20_tab_range(5, 3, 9), (3, 5, 0, 4));
        assert_eq!(f32_bits(90.0), 0x42B4_0000);
        assert_eq!(f32_bits(5.0), 0x40A0_0000);
    }

    #[test]
    fn batch217_sub_483f80_key_classification() {
        assert_eq!(sub_483f80_classify_key(0x4800), Key483f80::Up);
        assert_eq!(sub_483f80_classify_key(0x4B00), Key483f80::Left);
        assert_eq!(sub_483f80_classify_key(0x4D00), Key483f80::Right);
        assert_eq!(sub_483f80_classify_key(0x5000), Key483f80::Down);
        assert_eq!(sub_483f80_classify_key(0x5300), Key483f80::Delete);
        assert_eq!(sub_483f80_classify_key(8), Key483f80::Backspace);
        assert_eq!(sub_483f80_classify_key(13), Key483f80::Enter);
        assert_eq!(sub_483f80_classify_key(27), Key483f80::Escape);
        assert_eq!(sub_483f80_classify_key(65), Key483f80::Text);
        assert_eq!(sub_483f80_classify_key(0x4C00), Key483f80::Text);
        assert_eq!(sub_483f80_backspace(0), 0);
        assert_eq!(sub_483f80_backspace(3), 2);
    }

    #[test]
    fn batch217_sub_484610_hover_state() {
        assert_eq!(sub_484610_alpha_step(true, 250), 255);
        assert_eq!(sub_484610_alpha_step(true, 100), 110);
        assert_eq!(sub_484610_alpha_step(false, 100), 85);
        assert_eq!(sub_484610_alpha_step(false, 10), 0);
        assert_eq!(sub_484610_alpha_step(true, 0), 10);
        assert!(sub_484610_hover_ready(100, 150, true, false));
        assert!(!sub_484610_hover_ready(100, 100, true, false));
        assert!(!sub_484610_hover_ready(100, 150, true, true));
        assert!(!sub_484610_hover_ready(100, 150, false, false));
        assert_eq!(
            sub_484610_clamp_dialog(100, 50, 50, 20, 400, 100),
            (114, 23, 400, 122)
        );
        assert_eq!(
            sub_484610_clamp_dialog(500, 400, 50, 20, 400, 100),
            (514, 23, 116, 122)
        );
        assert_eq!(SUB_484610_HOVER_SCALE, 0x3F66_6666);
        assert_eq!(SUB_484610_RESTORED_SCALE, 0x3F80_0000);
    }

    #[test]
    fn batch217_sub_485b80_save_outcomes() {
        assert_eq!(sub_485b80_extension(0), Some(".rp4"));
        assert_eq!(sub_485b80_extension(1), Some(".gst"));
        assert_eq!(sub_485b80_extension(2), Some(".kot"));
        assert_eq!(sub_485b80_extension(3), Some(".trn"));
        assert_eq!(sub_485b80_extension(4), None);
        assert_eq!(sub_485b80_outcome(0, true), 7);
        assert_eq!(sub_485b80_outcome(0, false), 2);
        assert_eq!(sub_485b80_outcome(1, true), 6);
        assert_eq!(sub_485b80_outcome(1, false), 2);
        assert_eq!(sub_485b80_outcome(2, true), 6);
        assert_eq!(sub_485b80_outcome(3, true), 6);
    }

    #[test]
    fn batch217_sub_48a170_row_limits() {
        assert!(sub_48a170_row_fits(100, 20, 30, 90));
        assert!(!sub_48a170_row_fits(101, 20, 30, 90));
        assert_eq!(sub_48a170_row_fraction(105, 100, 5), 1.0);
        assert_eq!(sub_48a170_row_fraction(104, 100, 5), 0.0);
        assert_eq!(sub_48a170_row_fraction(110, 100, 5), 2.0);
        assert_eq!(sub_48a170_row_fraction(105, 100, 0), 0.0);
        assert_eq!(sub_48a170_tail_color(true), 0xFF08_49BD);
        assert_eq!(sub_48a170_tail_color(false), 0xFF50_5050);
    }

    #[test]
    fn batch217_sub_48d1a0_derived() {
        let mut v = [0i32; 24];
        v[22] = 4;
        v[4] = 1;
        assert_eq!(sub_48d1a0_derive(&v, false, false).v728b1c, 5);
        v[22] = 2;
        v[2] = 1;
        assert_eq!(sub_48d1a0_derive(&v, false, false).v728b1c, 3);
        v[20] = 2;
        v[5] = 1;
        assert_eq!(sub_48d1a0_derive(&v, false, false).v728b20, 3);
        v[20] = 1;
        v[3] = 1;
        assert_eq!(sub_48d1a0_derive(&v, false, false).v728b20, 2);
        v[7] = 1;
        v[23] = 7;
        v[8] = 1;
        v[19] = 4;
        v[12] = 1;
        v[21] = 3;
        v[6] = 1;
        let d = sub_48d1a0_derive(&v, false, false);
        assert_eq!(d.v728b38, 8);
        assert_eq!(d.v728b28, 5);
        assert_eq!(d.v728b34, 4);
        assert!(d.v728b24);
        assert!(!sub_48d1a0_derive(&v, true, false).v728b24);
        v[10] = 1;
        assert!(sub_48d1a0_derive(&v, false, true).v728b30);
        assert!(!sub_48d1a0_derive(&v, false, true).v728b2c);
        v[9] = 1;
        assert!(sub_48d1a0_derive(&v, false, false).v728b2c);
        assert_eq!(sub_48d1a0_map_scale(4.0).to_bits(), 0x3F80_0000);
        assert_eq!(f32_bits(-1.0), 0xBF80_0000);
        assert_eq!(f32_bits(f32::from_bits(0x3EAA_AAAB)), 0x3EAA_AAAB);
    }

    #[test]
    fn batch217_sub_48eba0_property_widths() {
        assert_eq!(sub_48eba0_scalar_width(0), Some(1));
        assert_eq!(sub_48eba0_scalar_width(1), Some(2));
        for kind in [2, 3, 4, 6] {
            assert_eq!(sub_48eba0_scalar_width(kind), Some(4));
        }
        for kind in [5, 7, 8, 9, 10, 11, 12, 13] {
            assert_eq!(sub_48eba0_scalar_width(kind), None);
        }
        assert!(sub_48eba0_kind_is_float(6));
        assert!(!sub_48eba0_kind_is_float(3));
    }

    #[test]
    fn batch217_sub_48fb30_option_flags() {
        assert!(sub_48fb30_pursuit(3));
        assert!(!sub_48fb30_pursuit(2));
        assert!(sub_48fb30_game_level(1));
        assert!(sub_48fb30_game_level(2));
        assert!(!sub_48fb30_game_level(3));
        assert_eq!(sub_48fb30_set_enabled(0, true, 0x80), 0);
        assert_eq!(sub_48fb30_set_enabled(0, false, 0x80), 0x80);
        assert_eq!(sub_48fb30_set_enabled(0x80, true, 0x80), 0);
        assert_eq!(sub_48fb30_set_enabled(0, true, 1), 0);
        assert_eq!(sub_48fb30_opponent_car_flags(0, 3), 0x81);
        assert_eq!(sub_48fb30_opponent_car_flags(0x81, 1), 0x00);
        assert_eq!(sub_48fb30_opponent_car_flags(0x81, 3), 0x81);
    }

    #[test]
    fn batch217_sub_4927b0_menu_continue() {
        assert_eq!(sub_4927b0_continue(6, false, false), (false, 6));
        assert_eq!(sub_4927b0_continue(9, false, false), (true, 9));
        assert_eq!(sub_4927b0_continue(3, true, false), (false, 11));
        assert_eq!(sub_4927b0_continue(3, true, true), (true, 3));
        assert_eq!(sub_4927b0_continue(3, false, false), (true, 3));
        assert_eq!(sub_4927b0_continue(18, false, false), (true, 18));
        assert!(sub_4927b0_root_rejects(1, true, false));
        assert!(!sub_4927b0_root_rejects(1, true, true));
        assert!(!sub_4927b0_root_rejects(9, true, false));
    }

    #[test]
    fn batch217_sub_492ff0_action_codes() {
        assert_eq!(sub_492ff0_return_code(10, false), 5);
        assert_eq!(sub_492ff0_return_code(11, false), 4);
        assert_eq!(sub_492ff0_return_code(12, false), 3);
        assert_eq!(sub_492ff0_return_code(13, false), 6);
        assert_eq!(sub_492ff0_return_code(14, false), 2);
        assert_eq!(sub_492ff0_return_code(15, false), 1);
        assert_eq!(sub_492ff0_return_code(17, false), 7);
        assert_eq!(sub_492ff0_return_code(3, true), 1);
        assert_eq!(sub_492ff0_return_code(3, false), 0);
        for code in [6, 10, 11, 12, 13, 14, 15, 17] {
            assert!(sub_492ff0_consumes_action(code));
        }
        for code in [5, 9, 3, 1, 18] {
            assert!(!sub_492ff0_consumes_action(code));
        }
    }

    #[test]
    fn batch217_sub_4949b0_billboard_and_cull() {
        assert_eq!(sub_4949b0_cull(1920.0, 1020.0, 0.5), 0);
        assert_eq!(sub_4949b0_cull(-1.0, 1000.0, 0.5), 1);
        assert_eq!(sub_4949b0_cull(4000.0, 1000.0, 0.5), 2);
        assert_eq!(sub_4949b0_cull(100.0, 50.0, 0.5), 8);
        assert_eq!(sub_4949b0_cull(100.0, 2100.0, 0.5), 4);
        assert_eq!(sub_4949b0_cull(100.0, 100.0, 0.0), 8);
        assert_eq!(sub_4949b0_cull(100.0, 100.0, -0.1), 16);
        assert_eq!(sub_4949b0_cull(100.0, 100.0, 1.0), 16);

        let b = sub_4949b0_billboard(0.5, 3.0, 5.0, 0.0, 1.0, 2.0);
        assert_eq!(b.scale_ratio, 5.5);
        assert_eq!(b.inv_w.to_bits(), 0x3F00_0000);
        assert_eq!(b.center_x.to_bits(), 0x44F0_0000);
        assert_eq!(b.center_y.to_bits(), 0x4394_4B24);
        assert_eq!(b.cull, 0);

        let z = sub_4949b0_billboard(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(z.inv_w, 65536.0);
        assert_eq!(z.cull, 16);

        assert_eq!(
            sub_4949b0_quad([100.0, 200.0], 10.0, 20.0),
            [
                [90.0, 220.0, 0.0, 0.0],
                [120.0, 210.0, 1.0, 0.0],
                [110.0, 180.0, 1.0, 1.0],
                [80.0, 190.0, 0.0, 1.0]
            ]
        );
        assert_eq!(0x44B4_DA6E_u32, f32_bits(1446.8259));
        assert_eq!(0x44F0_0000_u32, f32_bits(1920.0));
        assert_eq!(0x447F_0000_u32, f32_bits(1020.0));
    }

    #[test]
    fn batch217_sub_495210_row_counts() {
        assert_eq!(
            sub_495210_row_count(false, false, 0, false, false, false, true),
            4
        );
        assert_eq!(
            sub_495210_row_count(true, true, 4, false, false, false, false),
            3
        );
        assert_eq!(
            sub_495210_row_count(true, false, 0, false, false, false, false),
            3
        );
        assert_eq!(
            sub_495210_row_count(false, false, 0, true, false, false, false),
            3
        );
        assert_eq!(
            sub_495210_row_count(false, false, 0, false, true, false, false),
            4
        );
        assert_eq!(
            sub_495210_row_count(false, false, 4, false, false, false, false),
            3
        );
        assert_eq!(
            sub_495210_row_count(false, false, 0, false, false, true, true),
            5
        );
        assert_eq!(
            sub_495210_row_count(false, false, 0, false, false, true, false),
            4
        );
        assert_eq!(sub_495210_base_id(0), 817);
        assert_eq!(sub_495210_base_id(1), 270);
        assert_eq!(sub_495210_base_id(2), 271);
        assert_eq!(sub_495210_base_id(3), 817);
        assert_eq!(sub_495210_base_id(4), 817);
        assert_eq!(sub_495210_tail_flag(3, true), 11);
        assert_eq!(sub_495210_tail_flag(3, false), 12);
        assert_eq!(sub_495210_tail_flag(4, true), 0);
    }

    #[test]
    fn batch217_sub_4959e0_button_state() {
        assert!(sub_4959e0_save_enabled(1, 0, 2));
        assert!(!sub_4959e0_save_enabled(2, 0, 2));
        assert!(!sub_4959e0_save_enabled(1, 1, 2));
        assert!(!sub_4959e0_save_enabled(1, 0, 3));
        assert_eq!(sub_4959e0_save_flags(0xFF, true), 0x7E);
        assert_eq!(sub_4959e0_save_flags(0, false), 0x81);
        assert_eq!(sub_4959e0_title_word(2, false), 290);
        assert_eq!(sub_4959e0_title_word(2, true), 260);
        assert_eq!(sub_4959e0_title_word(1, false), 0);
        assert!(sub_4959e0_restart_disabled(2, 0, 0, 0, 1, 1));
        assert!(!sub_4959e0_restart_disabled(1, 1, 0, 0, 1, 1));
        assert!(sub_4959e0_restart_disabled(1, 1, 0, 1, 0, 1));
        assert!(sub_4959e0_restart_disabled(1, 1, 0, 0, 1, 4));
        assert!(!sub_4959e0_restart_disabled(1, 1, 0, 0, 1, 1));
        assert!(sub_4959e0_replay_enabled(true));
        assert!(!sub_4959e0_replay_enabled(false));
    }

    #[test]
    fn batch217_sub_4967e0_speed_graph() {
        let g = sub_4967e0_geometry(10, 20, 100, 0.0, 0.08, true);
        assert_eq!(g.title_y, 5);
        assert_eq!(g.title_y2, 110);
        assert_eq!(g.mid_y, 34);
        assert_eq!(g.curve_y, 122);
        assert_eq!(g.line_y, 117);
        assert_eq!(g.line_width, 20);
        assert_eq!(g.center_y, 108);
        assert_eq!(g.tail_y, Some(129));
        let s = sub_4967e0_geometry(10, 20, 100, 0.0, 0.0, false);
        assert_eq!(s.curve_y, 0);
        assert_eq!(s.line_y, 117);
        assert_eq!(s.line_width, 1);
        assert_eq!(s.center_y, 108);
        assert_eq!(s.tail_y, None);
        assert_eq!(f32_bits(7.0), 0x40E0_0000);
        assert_eq!(f32_bits(6.0), 0x40C0_0000);
        assert_eq!(f32_bits(-7.0), 0xC0E0_0000);
        assert_eq!(f32_bits(-2.0), 0xC000_0000);
    }

    #[test]
    fn batch217_sub_497500_positions() {
        assert!(sub_497500_should_apply(0, 0, 1, 2));
        assert!(!sub_497500_should_apply(0, 0, 1, 3));
        assert!(!sub_497500_should_apply(0, 0, 0, 0));
        assert!(sub_497500_should_apply(1, 3, 0, 2));
        assert!(!sub_497500_should_apply(1, 2, 0, 2));
        assert!(!sub_497500_should_apply(1, 2, 0, 2));
        assert!(!sub_497500_should_apply(1, -1, 0, 3));
        let mut table = vec![0i32; 40];
        table[25] = 101;
        table[26] = 202;
        assert_eq!(sub_497500_positions(&table, 2), Some((101, 202)));
        assert_eq!(sub_497500_positions(&table, -1), None);
        assert_eq!(sub_497500_positions(&table, 30), None);
    }

    #[test]
    fn batch217_sub_498530_row_and_colors() {
        assert_eq!(sub_498530_result(1, 0, false), 150);
        assert_eq!(sub_498530_result(1, 2, false), 120);
        assert_eq!(sub_498530_result(1, 3, false), 0);
        assert_eq!(sub_498530_result(2, 0, false), 5);
        assert_eq!(sub_498530_result(8, 0, false), 5);
        assert_eq!(sub_498530_result(3, 0, true), 3);
        assert_eq!(sub_498530_result(3, 0, false), 2);
        assert_eq!(sub_498530_result(4, 0, false), 30);
        assert_eq!(sub_498530_result(7, 0, false), 0);
        assert_eq!(
            sub_498530_row_anchor(20 << 16, 30 << 16, 100, true),
            (35, 110)
        );
        assert_eq!(
            sub_498530_row_anchor(20 << 16, 30 << 16, 100, false),
            (25, 110)
        );
        assert_eq!(sub_498530_color(0), 0xFF34_F9D5);
        assert_eq!(sub_498530_color(0x0002_0000), 0xFF00_4A96);
    }

    #[test]
    fn batch217_sub_498bc0_result_and_colors() {
        assert_eq!(sub_498bc0_result(1, 0, 0), 180);
        assert_eq!(sub_498bc0_result(1, 1, 0), 120);
        assert_eq!(sub_498bc0_result(1, 2, 0), 100);
        assert_eq!(sub_498bc0_result(1, 3, 0), 0);
        assert_eq!(sub_498bc0_result(2, 0, 0), 8);
        assert_eq!(sub_498bc0_result(3, 0, 0), 3);
        assert_eq!(sub_498bc0_result(4, 0, 0), 30);
        assert_eq!(sub_498bc0_result(8, 0, 42), 42);
        assert_eq!(sub_498bc0_option_color(0), 0xFF34_F9D5);
        assert_eq!(sub_498bc0_option_color(0x0002_0000), 0xFF00_4A96);
        assert_eq!(sub_498bc0_detail_color(0, false), 0xFF1A_7C6B);
        assert_eq!(sub_498bc0_detail_color(0, true), 0xFFFF_FFFF);
        assert_eq!(sub_498bc0_detail_color(0x0002_0000, true), 0xFFFF_FFFF);
        assert_eq!(sub_498bc0_detail_color(0x0002_0000, false), 0xFF00_4A96);
    }

    #[test]
    fn batch217_sub_4991a0_result_and_colors() {
        assert_eq!(sub_4991a0_result(1, 0, false), 180);
        assert_eq!(sub_4991a0_result(1, 1, false), 110);
        assert_eq!(sub_4991a0_result(1, 2, false), 110);
        assert_eq!(sub_4991a0_result(1, 3, false), 0);
        assert_eq!(sub_4991a0_result(2, 0, false), 4);
        assert_eq!(sub_4991a0_result(3, 0, false), 3);
        assert_eq!(sub_4991a0_result(4, 0, false), 30);
        assert_eq!(sub_4991a0_result(8, 42, false), 42);
        assert_eq!(sub_4991a0_result(9, 0, true), 1);
        assert_eq!(sub_4991a0_result(9, 0, false), 0);
        assert_eq!(sub_4991a0_option_color(0), 0xFF34_F9D5);
        assert_eq!(sub_4991a0_option_color(0x0002_0000), 0xFF00_4A96);
        assert_eq!(sub_4991a0_detail_color(0, false), 0xFF1A_7C6B);
        assert_eq!(sub_4991a0_detail_color(0, true), 0xFF80_0000);
        assert_eq!(sub_4991a0_detail_color(0x0002_0000, true), 0xFF00_4A96);
    }

    #[test]
    fn batch217_sub_499910_sheet_states() {
        assert_eq!(sub_499910_normalize_sheet_word(3), 3);
        assert_eq!(sub_499910_normalize_sheet_word(0), 2);
        assert_eq!(sub_499910_normalize_sheet_word(2), 2);
        assert_eq!(sub_499910_normalize_sheet_word(7), 2);
        assert_eq!(sub_499910_active_sheet(0, 3), Some(SheetSlot499910::Cop));
        assert_eq!(
            sub_499910_active_sheet(0, 0),
            Some(SheetSlot499910::Racesummary)
        );
        assert_eq!(
            sub_499910_active_sheet(1, 3),
            Some(SheetSlot499910::HpRecords)
        );
        assert_eq!(
            sub_499910_active_sheet(1, 1),
            Some(SheetSlot499910::Records)
        );
        assert_eq!(
            sub_499910_active_sheet(2, 0),
            Some(SheetSlot499910::Performance)
        );
        assert_eq!(sub_499910_active_sheet(3, 0), None);
        assert_eq!(
            sub_499910_active_sheet(3, 1),
            Some(SheetSlot499910::Tournament)
        );
        assert_eq!(sub_499910_active_sheet(3, 2), None);
        assert_eq!(sub_499910_active_sheet(3, 3), None);
        assert_eq!(
            sub_499910_active_sheet(3, 4),
            Some(SheetSlot499910::Tournament)
        );
        assert_eq!(sub_499910_clear_enable(0xFF), 0xFE);
    }

    #[test]
    fn batch217_sub_499c20_sheet_setup() {
        assert_eq!(sub_499c20_sheet_state(0), (3, 680));
        assert_eq!(sub_499c20_sheet_state(1), (2, 680));
        assert_eq!(sub_499c20_sheet_state(2), (3, 680));
        assert_eq!(sub_499c20_tournament_word(true, 99), 2);
        assert_eq!(sub_499c20_tournament_word(false, 99), 99);
        let records = [(5, true), (7, false), (1, true)];
        assert_eq!(sub_499c20_first_highlight(&records, 0, 1, 0), Some(3));
        assert_eq!(sub_499c20_first_highlight(&records, 0, 5, 0), Some(1));
        assert_eq!(sub_499c20_first_highlight(&records, 1, 1, 0), Some(2));
        assert_eq!(sub_499c20_first_highlight(&records, 0, 4, 0), None);
        let records2 = [(5, true), (1, true)];
        assert_eq!(sub_499c20_first_highlight(&records2, 0, 99, 1), Some(2));
    }

    #[test]
    fn batch217_sub_49e0b0_text_line() {
        let (v60, v65) = sub_49e0b0_line_fraction(30, 0);
        assert_eq!(v65, 30);
        assert_eq!(v60, 1.0);
        let (v60, v65) = sub_49e0b0_line_fraction(15, 0);
        assert_eq!(v65, 15);
        assert!((v60 - 0.5).abs() < 1e-12);
        let (v60, v65) = sub_49e0b0_line_fraction(0, 7);
        assert_eq!(v65, -1);
        assert_eq!(v60, 0.1);
        let (v60, _) = sub_49e0b0_line_fraction(1000, 0);
        assert_eq!(v60, 1.0);
        assert_eq!(
            sub_49e0b0_style(1.0, 0.0, 10, 20),
            (0xFF00_0000, 10, 20, false)
        );
        assert_eq!(
            sub_49e0b0_style(0.5, 60.0, 100, 200),
            (0x7F00_0000, 120, 230, true)
        );
        assert!(sub_49e0b0_guide_points(1.0).is_empty());
        assert!(sub_49e0b0_guide_points(0.0).is_empty());
        let pts = sub_49e0b0_guide_points(0.5);
        assert_eq!(pts.len(), 15);
        assert_eq!(pts[0], [0, 0, 3]);
        assert_eq!(pts[1], [16, 15, 3]);
        assert_eq!(pts[14], [231, 210, 3]);
        assert_eq!(f32_bits(20.0), 0x41A0_0000);
        assert_eq!(0.2_f64.to_bits(), 0x3FC9_9999_9999_999A);
    }

    #[test]
    fn batch217_sub_49ff10_code_entry() {
        let mut state = 0u32;
        let mut value = 0u32;
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b't' as u32),
            None
        );
        assert_eq!(state, 1);
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'R' as u32),
            None
        );
        assert_eq!(state, 2);
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'0' as u32),
            None
        );
        assert_eq!(state, 3);
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'7' as u32),
            Some(7)
        );
        assert_eq!(state, 0);
        assert_eq!(value, 7);

        state = 1;
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'X' as u32),
            None
        );
        assert_eq!(state, 0);
        state = 2;
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'A' as u32),
            None
        );
        assert_eq!(state, 0);
        state = 0;
        advance_to_digits(&mut state, &mut value);
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'3' as u32),
            None
        );
        assert_eq!(
            sub_49ff10_advance(&mut state, &mut value, b'4' as u32),
            None
        );
        assert_eq!(value, 34);
        assert_eq!(state, 0);

        assert_eq!(sub_49ff10_shortcut(0, 0), Some(1));
        assert_eq!(sub_49ff10_shortcut(1, 0), None);
        assert_eq!(sub_49ff10_shortcut(0, 5), Some(0x20));
        assert_eq!(sub_49ff10_shortcut(0, 6), Some(0x3F));
        assert_eq!(sub_49ff10_shortcut(0xFF, 6), Some(0xFF));
        assert_eq!(sub_49ff10_shortcut(0, 7), None);
    }

    fn advance_to_digits(state: &mut u32, value: &mut u32) {
        sub_49ff10_advance(state, value, b'T' as u32);
        sub_49ff10_advance(state, value, b'R' as u32);
    }

    #[test]
    fn batch217_sub_4a21c0_restore() {
        assert_eq!(sub_4a21c0_restore(42, 1000, true), (42, 1000, false));
        assert_eq!(sub_4a21c0_restore(42, 1000, false), (42, 1000, false));
        assert_eq!(sub_4a21c0_restore(-7, 0, true), (-7, 0, false));
    }

    #[test]
    fn batch217_sub_4a2b70_dyno_bars() {
        assert_eq!(sub_4a2b70_bar_height(0), 469);
        assert_eq!(sub_4a2b70_bar_height(1), 469);
        assert_eq!(sub_4a2b70_bar_height(20), 603);
        assert_eq!(sub_4a2b70_bar_height(40), 748);
        let v18 = [0, 10, 20, 30, 40, 40, 30, 20, 10, 0];
        let (a, b) = sub_4a2b70_bars(&v18, 0, 255).unwrap();
        assert_eq!(a.color, 0xFF00_6D01);
        assert_eq!(b.color, 0xFF6D_0000);
        assert_eq!(a.height, 748);
        assert_eq!(b.height, 469);
        let (a, b) = sub_4a2b70_bars(&v18, 4, 255).unwrap();
        assert_eq!(a.color, 0xFF6D_0000);
        assert_eq!(b.color, 0xFF00_6D01);
        let (a, b) = sub_4a2b70_bars(&v18, 2, 255).unwrap();
        assert_eq!(a.color, 0xFF00_6D01);
        assert_eq!(b.color, 0xFF00_6D01);
        assert_eq!(a.height, 603);
        assert_eq!(b.height, 603);
        assert_eq!(sub_4a2b70_bars(&v18, 5, 255), None);
        let (_, b) = sub_4a2b70_bars(&v18, 0, 0x7F).unwrap();
        assert_eq!(b.color, 0x7F6D_0000);
    }

    #[test]
    fn batch217_sub_4aac80_colors() {
        assert_eq!(sub_4aac80_row_color(0), 0xFF0B_5BC8);
        assert_eq!(sub_4aac80_row_color(1), 0xFF34_F9D5);
        assert_eq!(sub_4aac80_row_color(2), 0xFFD5_9428);
        assert_eq!(sub_4aac80_row_color(3), 0xFF5A_BEFF);
        assert_eq!(sub_4aac80_row_color(4), 0xFFFF_FFFF);
        assert_eq!(sub_4aac80_row_color(5), 0xFF00_4A96);
        assert_eq!(sub_4aac80_row_color(6), 0xFF1A_7C6B);
        assert_eq!(sub_4aac80_row_color(7), 0xFFFF_E440);
        assert_eq!(sub_4aac80_row_color(42), 42);
        assert_eq!(sub_4aac80_render_color(0, false, 0xFF00_0000), 0xFF0B_5BC8);
        assert_eq!(sub_4aac80_render_color(0, true, 0xFF00_0000), 0xFF90_8080);
        assert_eq!(sub_4aac80_render_color(1, false, 0x6600_0000), 0x6634_F9D5);
        assert_eq!(sub_4aac80_text_kind(0), 0);
        assert_eq!(sub_4aac80_text_kind(1), 4);
        assert_eq!(sub_4aac80_text_kind(2), 5);
        assert_eq!(sub_4aac80_text_kind(3), 0);
    }

    #[test]
    fn batch217_sub_4acc60_score_metrics() {
        assert_eq!(sub_4acc60_score_y(100, 50, 1000), (48, 72));
        assert_eq!(sub_4acc60_score_y(100, 50, 0), (0, 0));
        assert_eq!(sub_4acc60_short_row_height(100), 158);
        assert_eq!(sub_4acc60_apply_shift(130, true), 145);
        assert_eq!(sub_4acc60_apply_shift(130, false), 115);
        assert_eq!(f64::from(480.0_f32).to_bits(), 0x407E_0000_0000_0000);
        assert_eq!(f32_bits(48.0), 0x4240_0000);
        assert_eq!(f32_bits(15.0), 0x4170_0000);
        assert_eq!(f32_bits(-15.0), 0xC170_0000);
    }

    #[test]
    fn batch217_sub_4ad830_car_names() {
        let mut flags = CarNameFlags4ad830::default();
        flags.is_opcars = true;
        assert_eq!(sub_4ad830_car_index(7, flags, 0), Some(2));
        assert_eq!(sub_4ad830_car_index(4, flags, 0), None);
        let mut flags = CarNameFlags4ad830::default();
        flags.is_car2 = true;
        assert_eq!(sub_4ad830_car_index(3, flags, 0), Some(3));
        let mut flags = CarNameFlags4ad830::default();
        flags.is_owned = true;
        assert_eq!(sub_4ad830_car_index(3, flags, 12), Some(12));
        let mut flags = CarNameFlags4ad830::default();
        flags.is_opcars = true;
        flags.is_owned = true;
        assert_eq!(sub_4ad830_car_index(7, flags, 12), Some(12));
        assert_eq!(
            sub_4ad830_car_index(7, CarNameFlags4ad830::default(), 0),
            None
        );
        assert_eq!(sub_4ad830_track_label("UK", 2, "A"), "UK (2 A)");
    }

    #[test]
    fn batch217_sub_4ae8f0_list_window() {
        assert_eq!(sub_4ae8f0_clamp(5, 10), 5);
        assert_eq!(sub_4ae8f0_clamp(-1, 10), 0);
        assert_eq!(sub_4ae8f0_clamp(15, 10), 9);
        assert_eq!(
            sub_4ae8f0_enter_layout(2, 5),
            ListWindow4ae8f0 {
                cursor: 2,
                top: 0,
                bottom: 4
            }
        );
        assert_eq!(
            sub_4ae8f0_enter_layout(7, 5),
            ListWindow4ae8f0 {
                cursor: 7,
                top: 3,
                bottom: 7
            }
        );
        let mut w = ListWindow4ae8f0 {
            cursor: 5,
            top: 2,
            bottom: 5,
        };
        assert!(sub_4ae8f0_step(&mut w, 1, 10, 5));
        assert_eq!(
            w,
            ListWindow4ae8f0 {
                cursor: 6,
                top: 3,
                bottom: 6
            }
        );
        let mut w = ListWindow4ae8f0 {
            cursor: 2,
            top: 2,
            bottom: 5,
        };
        assert!(sub_4ae8f0_step(&mut w, -1, 10, 5));
        assert_eq!(
            w,
            ListWindow4ae8f0 {
                cursor: 1,
                top: 1,
                bottom: 4
            }
        );
        let mut w = ListWindow4ae8f0 {
            cursor: 2,
            top: 0,
            bottom: 4,
        };
        sub_4ae8f0_page(&mut w, 1, 10, 5);
        assert_eq!(
            w,
            ListWindow4ae8f0 {
                cursor: 7,
                top: 3,
                bottom: 7
            }
        );
        let mut w = ListWindow4ae8f0 {
            cursor: 7,
            top: 3,
            bottom: 7,
        };
        sub_4ae8f0_page(&mut w, -1, 10, 5);
        assert_eq!(
            w,
            ListWindow4ae8f0 {
                cursor: 2,
                top: 2,
                bottom: 6
            }
        );
    }

    #[test]
    fn batch217_sub_4af7a0_cursor() {
        assert_eq!(sub_4af7a0_clamp(5, 10), 5);
        assert_eq!(sub_4af7a0_clamp(-1, 10), 0);
        assert_eq!(sub_4af7a0_clamp(15, 10), 9);
        assert_eq!(sub_4af7a0_click_row(2, 5, 10, 0, 0), Some(2));
        assert_eq!(sub_4af7a0_click_row(2, 5, 10, 2, 0), None);
        assert_eq!(sub_4af7a0_click_row(2, 2, 10, 0, 0), None);
        assert_eq!(sub_4af7a0_click_row(10, 20, 10, 0, 0), None);
        assert_eq!(sub_4af7a0_click_row(3, 5, 10, 0, 7), Some(9));
        assert_eq!(sub_4af7a0_step_cursor(2, 0, 5, 10, true), (3, 0, 5));
        assert_eq!(sub_4af7a0_step_cursor(5, 0, 5, 10, true), (6, 1, 6));
        assert_eq!(sub_4af7a0_step_cursor(3, 3, 6, 10, false), (2, 2, 5));
        assert_eq!(sub_4af7a0_step_cursor(9, 5, 9, 10, true), (9, 5, 9));
        assert_eq!(sub_4af7a0_page_cursor(3, 10, 5), 8);
        assert_eq!(sub_4af7a0_page_cursor(8, 10, 5), 9);
    }

    #[test]
    fn batch217_sub_4b5fe0_fade_and_clamp() {
        let (v, mode) = sub_4b5fe0_fade(100.0, true);
        assert_eq!(v.to_bits(), 0x42BE_0000);
        assert_eq!(mode, 0);
        let (v, mode) = sub_4b5fe0_fade(0.005, true);
        assert_eq!(v, 0.0);
        assert_eq!(mode, 0);
        let (v, mode) = sub_4b5fe0_fade(5.0, false);
        assert_eq!(v, 5.0);
        assert_eq!(mode, 1);
        assert_eq!(sub_4b5fe0_clamp_sample(-1), 0);
        assert_eq!(sub_4b5fe0_clamp_sample(70000), 0x10000);
        assert_eq!(sub_4b5fe0_clamp_sample(100), 100);
        assert_eq!(sub_4b5fe0_overhead_y(100.0, 10.0), 80.0);
        assert_eq!(f32_bits(0.95), 0x3F73_3333);
        assert_eq!(0.01_f64.to_bits(), 0x3F84_7AE1_47AE_147B);
    }

    #[test]
    fn batch217_sub_4b7290_preview() {
        assert_eq!(sub_4b7290_pick_index(10, 3, -1), Some(1));
        assert_eq!(sub_4b7290_pick_index(10, 3, 1), None);
        assert_eq!(sub_4b7290_pick_index(10, 2, 1), Some(0));
        assert_eq!(sub_4b7290_pick_index(10, 0, -1), None);
        assert_eq!(sub_4b7290_direct_car_id(1, 10, 20, 30), Some(10));
        assert_eq!(sub_4b7290_direct_car_id(2, 10, 20, 30), Some(20));
        assert_eq!(sub_4b7290_direct_car_id(5, 10, 20, 30), Some(30));
        assert_eq!(sub_4b7290_direct_car_id(3, 10, 20, 30), None);
    }

    #[test]
    fn batch217_sub_4beb60_scroll() {
        assert_eq!(sub_4beb60_scroll_step(2, 660, 100), (3, 680));
        assert_eq!(sub_4beb60_scroll_step(2, 100, 100), (2, 120));
        assert_eq!(sub_4beb60_scroll_step(1, 120, 100), (0, 100));
        assert_eq!(sub_4beb60_scroll_step(1, 130, 100), (1, 110));
        assert_eq!(sub_4beb60_scroll_step(0, 50, 100), (0, 50));
        assert_eq!(sub_4beb60_visible_rows(5, 10, 20), (5, 120));
        assert_eq!(sub_4beb60_visible_rows(12, 10, 16), (10, 176));
        assert_eq!(sub_4beb60_row_flags(true, false, false), 1);
        assert_eq!(sub_4beb60_row_flags(true, true, true), 7);
        assert_eq!(sub_4beb60_row_flags(false, true, false), 2);
    }

    #[test]
    fn batch217_sub_4c3b10_bucket_and_reroll() {
        assert_eq!(sub_4c3b10_adjust(10, 50.0), 10.0);
        assert_eq!(sub_4c3b10_adjust(10, 100.0), 60.0);
        assert_eq!(sub_4c3b10_adjust(0, 0.0), -50.0);
        assert!(!sub_4c3b10_needs_reroll(10.0, 5.0, 100.0));
        assert!(sub_4c3b10_needs_reroll(4.0, 5.0, 100.0));
        assert!(sub_4c3b10_needs_reroll(101.0, 5.0, 100.0));
        assert_eq!(sub_4c3b10_bucket(70, [1, 1, 1]), 2);
        assert_eq!(sub_4c3b10_bucket(70, [1, 1, 0]), 1);
        assert_eq!(sub_4c3b10_bucket(50, [1, 1, 1]), 1);
        assert_eq!(sub_4c3b10_bucket(30, [1, 1, 1]), 0);
        assert_eq!(sub_4c3b10_bucket(70, [0, 0, 0]), 0);
        assert_eq!(f32_bits(100.0), 0x42C8_0000);
        assert_eq!(f32_bits(-50.0), 0xC248_0000);
        assert_eq!(0.01_f64.to_bits(), 0x3F84_7AE1_47AE_147B);
    }

    #[test]
    fn batch217_sub_4c4f40_result_metrics() {
        assert_eq!(sub_4c4f40_rating(4.0), 80);
        assert_eq!(sub_4c4f40_rating(4.5), 90);
        assert_eq!(sub_4c4f40_tier(0.99), 0);
        assert_eq!(sub_4c4f40_tier(1.0), 1);
        assert_eq!(sub_4c4f40_tier(1.99), 1);
        assert_eq!(sub_4c4f40_tier(2.0), 2);
        assert_eq!(sub_4c4f40_fraction_percent(1.5), 3);
        assert_eq!(sub_4c4f40_fraction_percent(1.25), 2);
        assert_eq!(sub_4c4f40_fraction_percent(2.0), 0);
        assert_eq!(sub_4c4f40_adjusted_tier(0, 0), 0);
        assert_eq!(sub_4c4f40_adjusted_tier(1, 1), 2);
        assert_eq!(sub_4c4f40_adjusted_tier(2, 2), 2);
        assert_eq!(sub_4c4f40_adjusted_tier(0, 2), 2);
        assert_eq!(sub_4c4f40_adjusted_tier(1, 0), 1);
        assert!(sub_4c4f40_sweep_in_range(50, 40, 60));
        assert!(!sub_4c4f40_sweep_in_range(39, 40, 60));
    }

    #[test]
    fn batch217_sub_4c5a30_career_buckets() {
        assert_eq!(sub_4c5a30_tier(0x210), 1);
        assert_eq!(sub_4c5a30_tier(0x211), 1);
        assert_eq!(sub_4c5a30_tier(530), 2);
        assert_eq!(sub_4c5a30_tier(531), 1);
        assert_eq!(sub_4c5a30_fill(0, 0), (9, 1, 0, 5));
        assert_eq!(sub_4c5a30_fill(0, 5), (7, 0, 3, 0));
        assert_eq!(sub_4c5a30_fill(2, 3), (8, 3, 0, 0));
        assert_eq!(sub_4c5a30_fill(0, 1), (7, 1, 5, 0));
        assert_eq!(sub_4c5a30_fill(4, 0), (9, 0, 0, 4));
        assert_eq!(sub_4c5a30_fill(5, 0), (9, 0, 0, 3));
        assert_eq!(sub_4c5a30_totals(2, 3, 3, 0, 0), (5, 8));
        assert_eq!(sub_4c5a30_totals(0, 5, 0, 3, 0), (5, 8));
    }

    #[test]
    fn batch217_sub_4c9050_series() {
        let series = sub_4c9050_series(1e-7);
        let bits: Vec<u32> = series.iter().map(|v| v.to_bits()).collect();
        assert_eq!(
            bits,
            vec![
                0x399D_4952,
                0x3F66_6666,
                0x4528_C000,
                0x4AF7_3140,
                0x50B5_0C92,
                0x5684_9AB5
            ]
        );
        assert_eq!(sub_4c9050_parse_angle(360).to_bits(), 0x3F80_0000);
        assert_eq!(sub_4c9050_parse_angle(180).to_bits(), 0x3F00_0000);
        assert_eq!(sub_4c9050_angle_offset(1.0), 0.75);
        assert_eq!(sub_4c9050_angle_offset(0.0), -0.25);
        assert!((f64::from(f32::from_bits(0x3B36_0B61)) - 1.0 / 360.0).abs() < 1e-9);
    }

    #[test]
    fn batch217_sub_4d1c80_mode_flags() {
        let f = sub_4d1c80_mode_flags(1, false);
        assert!(f.v51 && !f.v43 && !f.v52);
        let f = sub_4d1c80_mode_flags(2, false);
        assert!(!f.v51 && !f.v43 && f.v52);
        let f = sub_4d1c80_mode_flags(2, true);
        assert!(!f.v51 && f.v43 && !f.v52);
        let f = sub_4d1c80_mode_flags(3, true);
        assert!(!f.v51 && !f.v43 && f.v52);
        let f = sub_4d1c80_mode_flags(1, false);
        assert!(!sub_4d1c80_row_gate(f, false));
        assert!(sub_4d1c80_row_gate(f, true));
        let f = sub_4d1c80_mode_flags(3, false);
        assert!(sub_4d1c80_row_gate(f, false));
        assert_eq!(sub_4d1c80_color_bytes(0x0011_2233), [0x11, 0x22, 0x33, 127]);
        assert_eq!(sub_4d1c80_inverse_alpha(28), 227);
    }

    #[test]
    fn batch217_sub_4d3cf0_gauges() {
        assert_eq!(sub_4d3cf0_gear_label(0), 'R');
        assert_eq!(sub_4d3cf0_gear_label(1), 'N');
        assert_eq!(sub_4d3cf0_gear_label(2), '1');
        assert_eq!(sub_4d3cf0_gear_label(5), '4');
        assert_eq!(sub_4d3cf0_speed_digits(1234.0), (1, 2));
        assert_eq!(sub_4d3cf0_speed_digits(999.9), (0, 9));
        assert_eq!(sub_4d3cf0_speed_digits(100.0), (0, 1));
        assert_eq!(sub_4d3cf0_speed_digits(12345.0), (12, 3));
        assert_eq!(sub_4d3cf0_speed_separator(1), ',');
        assert_eq!(sub_4d3cf0_speed_separator(2), ',');
        assert_eq!(sub_4d3cf0_speed_separator(5), ',');
        assert_eq!(sub_4d3cf0_speed_separator(0), '.');
        assert_eq!(sub_4d3cf0_speed_separator(3), '.');
        assert!(!sub_4d3cf0_over_speed(1000, 833));
        assert!(sub_4d3cf0_over_speed(1000, 834));
        assert_eq!(sub_4d3cf0_tach_color(0, 0, false, false, 0, 0), 0xFFC0_C0C0);
        assert_eq!(sub_4d3cf0_tach_color(5, 2, false, true, 0, 3), 0x9FFA_0000);
        assert_eq!(sub_4d3cf0_tach_color(2, 2, false, true, 0, 3), 0x9FFA_FA00);
        assert_eq!(sub_4d3cf0_tach_color(0, 2, true, false, 0, 3), 0x9FFA_0000);
        assert_eq!(
            sub_4d3cf0_tach_color(0, 2, true, false, 0x10, 3),
            0xFFC0_C0C0
        );
        let (v66, v61) = sub_4d3cf0_curve_offsets(0.0, 10.0, 20.0, 30.0, 2, 4);
        assert!((v66 - 9.925).abs() < 1e-9);
        assert!((v61 - 9.733_333_3).abs() < 1e-6);
    }

    #[test]
    fn batch217_sub_4e5de0_scroll() {
        let mut s = Scroll4e5de0 {
            top: 0,
            cursor: 0,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x5000, 5));
        assert_eq!(s.cursor, 1);
        assert!(sub_4e5de0_nav(&mut s, 0x4800, 5));
        assert_eq!(s.cursor, 0);
        assert!(!sub_4e5de0_nav(&mut s, 0x4800, 5));
        let mut s = Scroll4e5de0 {
            top: 2,
            cursor: 0,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x4800, 5));
        assert_eq!(s.top, 1);
        let mut s = Scroll4e5de0 {
            top: 0,
            cursor: 3,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x5000, 10));
        assert_eq!((s.top, s.cursor), (1, 3));
        let mut s = Scroll4e5de0 {
            top: 3,
            cursor: 0,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x4900, 10));
        assert_eq!((s.top, s.cursor), (0, 0));
        let mut s = Scroll4e5de0 {
            top: 0,
            cursor: 0,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x5100, 10));
        assert_eq!(s.top, 3);
        let mut s = Scroll4e5de0 {
            top: 8,
            cursor: 0,
            max_visible: 3,
        };
        assert!(sub_4e5de0_nav(&mut s, 0x5100, 10));
        assert_eq!((s.top, s.cursor), (7, 0));
        assert!(!sub_4e5de0_nav(&mut s, 0x4B00, 10));
    }

    #[test]
    fn batch217_sub_4e80d0_tile_grid() {
        assert_eq!(sub_4e80d0_tile_count(64), 1);
        assert_eq!(sub_4e80d0_tile_count(65), 2);
        assert_eq!(sub_4e80d0_tile_count(100), 2);
        assert_eq!(sub_4e80d0_tile_count(0), 0);
        let grid = sub_4e80d0_grid(100, 70, true);
        assert_eq!(
            grid,
            TileGrid4e80d0 {
                cols: 2,
                rows: 2,
                step: 2,
                cell: 128
            }
        );
        assert_eq!(sub_4e80d0_tile_origin(10, 20, grid, 1, 1), (138.0, 148.0));
        assert_eq!(
            sub_4e80d0_tile_quad(10.0, 20.0, 128),
            [[10.0, 20.0], [138.0, 20.0], [138.0, 148.0], [10.0, 148.0]]
        );
        assert_eq!(sub_4e80d0_edge_scale(36, 2).to_bits(), 0x3F0E_0000);
        assert_eq!(sub_4e80d0_edge_scale(35, 1).to_bits(), 0x3F08_0000);
        assert_eq!(0.015625_f64.to_bits(), 0x3F90_0000_0000_0000);
    }

    #[test]
    fn batch217_sub_4f5480_steering() {
        assert_eq!(sub_4f5480_clamp_half(0.75), 0.5);
        assert_eq!(sub_4f5480_clamp_half(-0.75), -0.5);
        assert_eq!(sub_4f5480_clamp_half(0.25), 0.25);
        assert_eq!(sub_4f5480_direction(-0.1), 1.0);
        assert_eq!(sub_4f5480_direction(0.0), -1.0);
        assert_eq!(sub_4f5480_direction(1.0), -1.0);
        assert!(!sub_4f5480_past_dead_zone(0.86));
        assert!(sub_4f5480_past_dead_zone(0.87));
        assert!(sub_4f5480_past_dead_zone(-0.88));
        assert!(!sub_4f5480_past_dead_zone(0.02));
        assert_eq!(sub_4f5480_blend_weight(0.25, 0.25), 1.0);
        assert_eq!(sub_4f5480_blend_weight(0.5, 0.25), 0.75);
        assert_eq!(sub_4f5480_blend_weight(0.75, 0.25), 0.5);
        assert_eq!(f32_bits(0.5), 0x3F00_0000);
        assert_eq!(f32_bits(-0.5), 0xBF00_0000);
    }
}
