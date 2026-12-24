//! Retail alignment batch 257 (p2-r103).
//!
//! Every item below models a deterministic core of one previously unclaimed
//! function from the 4.50 executable.  The source address is given in the
//! doc comment; the decompiled body lives in
//! `re/decompiled/all/<EA>_<name>.c`.  All numeric assertions come from the
//! decompiled formulas (or from the fixed literals they compare against),
//! never from rendered output.

// ---------------------------------------------------------------------------
// fn @ 0x0046D730 - joypad HID report decoding.
// ---------------------------------------------------------------------------

/// Axis limits and the report-to-state mapping used by the HID decoder.
#[derive(Debug, Clone, Copy)]
pub struct JoypadBounds {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

/// `sub_46D730` decoded state fields (the four globals it maintains).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JoypadState {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub buttons_low: u8,
    pub buttons_high: u8,
}

/// `sub_46D730`: an axis value is added to the accumulator, then confined to
/// `[low, high]` with the lower bound taking priority on the first compare.
pub fn sub_46d730_clamp_axis(accumulator: i32, delta: i32, low: i32, high: i32) -> i32 {
    let value = accumulator.wrapping_add(delta);
    if value >= low {
        if value > high {
            high
        } else {
            value
        }
    } else {
        low
    }
}

/// `sub_46D730`: buttons 12..15 map to bits 1,2,4,8.  With `swap` enabled the
/// pairs 12/13 and 14/15 exchange identities first.  A non-negative signed
/// byte toggles the low bit and records it in the high byte; a negative byte
/// only sets the low bit.
pub fn sub_46d730_decode_button(low: u8, high: u8, kind: u32, value: i32, swap: bool) -> (u8, u8) {
    let kind = if swap {
        match kind {
            12 => 13,
            13 => 12,
            14 => 15,
            15 => 14,
            other => other,
        }
    } else {
        kind
    };
    let bit = match kind {
        12 => 1u8,
        13 => 2,
        14 => 4,
        15 => 8,
        _ => return (low, high),
    };
    if (value as i8) >= 0 {
        (low ^ bit, high | bit)
    } else {
        (low | bit, high)
    }
}

/// `sub_46D730`: consume the 16-byte HID items.  Type 0 updates X, 4 updates
/// Y, 8 stores Z, and 12..15 update the button bytes.  Unknown types are
/// ignored, exactly like the empty default switch arm.
pub fn sub_46d730_apply_report(
    report: &[(u32, i32)],
    state: &mut JoypadState,
    swap: bool,
    bounds: &JoypadBounds,
) {
    for &(kind, value) in report {
        match kind {
            0 => {
                state.x = sub_46d730_clamp_axis(state.x, value, bounds.x_min, bounds.x_max);
            }
            4 => {
                state.y = sub_46d730_clamp_axis(state.y, value, bounds.y_min, bounds.y_max);
            }
            8 => state.z = value,
            12..=15 => {
                let (low, high) = sub_46d730_decode_button(
                    state.buttons_low,
                    state.buttons_high,
                    kind,
                    value,
                    swap,
                );
                state.buttons_low = low;
                state.buttons_high = high;
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x00537150 - clip flags for four integer rectangle corners.
// ---------------------------------------------------------------------------

/// Float clip thresholds holding the same values as `dword_680F78` ..
/// `dword_680F94` in the retail binary.
#[derive(Debug, Clone, Copy)]
pub struct ClipF32 {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub max_w: f32,
}

impl ClipF32 {
    pub const DEFAULT: ClipF32 = ClipF32 {
        min_x: 0.0,
        max_x: 640.0,
        min_y: 0.0,
        max_y: 480.0,
        max_w: 1.0e6,
    };
}

/// Shared clip-code computation.  Bit 16 (w) takes precedence; otherwise the
/// low nibble receives 8/4 for Y outside and 1/2 for X outside.  This is the
/// exact branch order used in `sub_537150`, `sub_51DC70`, `sub_51E030`,
/// `sub_50EF80` and `sub_4B4E30`.
pub fn clip_code_xyw(x: f32, y: f32, w: f32, t: &ClipF32) -> u8 {
    if w < 0.0 || w >= t.max_w {
        return 16;
    }
    let mut code = 0u8;
    if y < 0.0 || y < t.min_y {
        code = 8;
    } else if y > t.max_y {
        code = 4;
    }
    if x < 0.0 || x < t.min_x {
        code |= 1;
    } else if x > t.max_x {
        code |= 2;
    }
    code
}

/// `sub_537150`: the four projected corners are ordered
/// `(a1,a2)`, `(a4,a2)`, `(a4,a3)`, `(a1,a3)`; the fourth field is the W
/// value from the shared screen vertex template.
pub fn sub_537150_clip_codes(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    w: [f32; 4],
    t: &ClipF32,
) -> [u8; 4] {
    let pts = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)];
    [
        clip_code_xyw(pts[0].0, pts[0].1, w[0], t),
        clip_code_xyw(pts[1].0, pts[1].1, w[1], t),
        clip_code_xyw(pts[2].0, pts[2].1, w[2], t),
        clip_code_xyw(pts[3].0, pts[3].1, w[3], t),
    ]
}

// ---------------------------------------------------------------------------
// fn @ 0x0051DC70 - scaled four-corner vertices and clip flags.
// ---------------------------------------------------------------------------

/// `sub_51DC70`: when `enabled` is set every coordinate is scaled by
/// `width * value / 640` using 32-bit integer arithmetic.  The eight inputs
/// are reordered into the screen template order
/// `(a1,a2)`, `(a4,a3)`, `(a5,a6)`, `(a7,a8)`.
pub fn sub_51dc70_scaled_coords(coords: [i32; 8], width: i32, enabled: bool) -> [i32; 8] {
    let scale = |v: i32| -> i32 { v.wrapping_mul(width) / 640 };
    let s = |i: usize| if enabled { scale(coords[i]) } else { coords[i] };
    [s(0), s(1), s(3), s(2), s(4), s(5), s(6), s(7)]
}

/// `sub_51DC70`: apply the shared clip-code formula to the four resulting
/// vertices, with W values taken from the constant template.
pub fn sub_51dc70_clip_codes(scaled: [i32; 8], w: [f32; 4], t: &ClipF32) -> [u8; 4] {
    [
        clip_code_xyw(scaled[0] as f32, scaled[1] as f32, w[0], t),
        clip_code_xyw(scaled[2] as f32, scaled[3] as f32, w[1], t),
        clip_code_xyw(scaled[4] as f32, scaled[5] as f32, w[2], t),
        clip_code_xyw(scaled[6] as f32, scaled[7] as f32, w[3], t),
    ]
}

// ---------------------------------------------------------------------------
// fn @ 0x0051E030 - coloured, textured quad with scaled corners.
// ---------------------------------------------------------------------------

/// One vertex written by `sub_51E030`: position, texture coordinates and W.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadsVertex {
    pub x: f32,
    pub y: f32,
    pub u: f32,
    pub v: f32,
    pub w: f32,
    pub clip: u8,
}

/// `sub_51E030`: build the four vertices.  Scaling is the same integer
/// `width * value / 640` as in `sub_51DC70`; colours/texture coordinates are
/// copied straight through, in pairs, per vertex.
#[allow(clippy::too_many_arguments)]
pub fn sub_51e030_vertices(
    coords: [i32; 8],
    width: i32,
    enabled: bool,
    uv: [f32; 8],
    w: f32,
    t: &ClipF32,
) -> [QuadsVertex; 4] {
    let c = sub_51dc70_scaled_coords(coords, width, enabled);
    let mut out = [QuadsVertex {
        x: 0.0,
        y: 0.0,
        u: 0.0,
        v: 0.0,
        w,
        clip: 0,
    }; 4];
    for i in 0..4 {
        let x = c[2 * i] as f32;
        let y = c[2 * i + 1] as f32;
        out[i] = QuadsVertex {
            x,
            y,
            u: uv[2 * i],
            v: uv[2 * i + 1],
            w,
            clip: clip_code_xyw(x, y, w, t),
        };
    }
    out
}

// ---------------------------------------------------------------------------
// fn @ 0x0042CE90 - voice channel volume scaling.
// ---------------------------------------------------------------------------

/// Address-independent snapshot of the channel gain tables.
#[derive(Debug, Clone, Copy)]
pub struct AudioScaleEnv {
    pub dword_7c3d04: i32,
    pub dword_7c3d00: i32,
    pub dword_5cefe0: i32,
    pub dword_5cefe4: i32,
    pub dword_5cefe8: i32,
    pub dword_5cefec: i32,
}

/// Which of the four compared pointers `v17` resolved to.  `Other` covers all
/// remaining gain entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSelected {
    Slot0,
    Slot1,
    Bc,
    A4,
    Other,
}

/// `sub_42CE90`: `raw` is clamped into `[0, 127]`.
pub fn sub_42ce90_clamp(raw: i32) -> u8 {
    raw.clamp(0, 127) as u8
}

/// `sub_42CE90`: the gain chosen after the channel/selection dispatch.  This
/// is lines 77-118 of the decompiled function, including the signed `>> 14`
/// truncation.
pub fn sub_42ce90_gain(
    channel: i32,
    arg2: i32,
    clamped: u8,
    selected: AudioSelected,
    env: &AudioScaleEnv,
) -> i32 {
    let v15 = i32::from(clamped);
    let low = |x: i64| -> i32 { ((x) >> 14) as i32 };
    if selected == AudioSelected::Slot0 && arg2 == 2 {
        return low(i64::from(v15) * i64::from(env.dword_7c3d04) * i64::from(env.dword_5cefe0));
    }
    if selected == AudioSelected::Slot1 && arg2 == 2 {
        return low(i64::from(v15) * i64::from(env.dword_7c3d04) * i64::from(env.dword_5cefe4));
    }
    if (8..=11).contains(&channel) {
        return low(i64::from(v15) * i64::from(65 * env.dword_7c3d04));
    }
    if channel == 16 || channel == 17 {
        return low(i64::from(v15) * i64::from(80 * env.dword_7c3d00));
    }
    if selected == AudioSelected::Bc {
        return v15;
    }
    let category =
        (4..=7).contains(&channel) || (22..=25).contains(&channel) || (27..=30).contains(&channel);
    if !category {
        let gain = if channel == 37 || channel == 38 {
            env.dword_7c3d00 * (env.dword_5cefe8 + 10)
        } else {
            50 * env.dword_7c3d00
        };
        return low(i64::from(v15) * i64::from(gain));
    }
    let gain = if selected == AudioSelected::A4 {
        env.dword_7c3d00 * (env.dword_5cefe8 + 10)
    } else {
        95 * env.dword_7c3d00
    };
    low(i64::from(v15) * i64::from(gain))
}

// ---------------------------------------------------------------------------
// fn @ 0x00535060 - texture tile grid sizing and request clamping.
// ---------------------------------------------------------------------------

/// `sub_535060`: negative request indices are remapped to slot 0 and flag 3.
pub fn sub_535060_request(a2: i32) -> (i32, i32) {
    if a2 >= 0 {
        (a2, 0)
    } else {
        (0, 3)
    }
}

/// `sub_535060`: number of 32-unit tiles in one dimension, `ceil(dim / 32)`.
pub fn sub_535060_pages(dim: i32) -> i32 {
    (dim + 31) >> 5
}

/// `sub_535060`: tile count and the centring pads `(32 * pages - dim) / 2`.
pub fn sub_535060_grid(width: i32, height: i32) -> (i32, i32, i32, i32) {
    let px = sub_535060_pages(width);
    let py = sub_535060_pages(height);
    (px, py, (32 * px - width) / 2, (32 * py - height) / 2)
}

// ---------------------------------------------------------------------------
// fn @ 0x004820F0 - HUD bar clamping helpers.
// ---------------------------------------------------------------------------

/// `sub_4820F0`: requested row is confined to `[0, count - 1]` using the
/// decompiled unsigned comparison (`count - 1 < requested`).
pub fn sub_4820f0_clamp_row(requested: i32, count: i32) -> i32 {
    if requested < 0 {
        return 0;
    }
    let mut value = requested;
    if count == 0 || (count - 1) < value {
        value = count - 1;
    }
    value
}

/// `sub_4820F0`: colour channel limit is the nonzero byte below 256, or 255.
pub fn sub_4820f0_color_limit(raw: u32) -> u32 {
    if raw < 0x100 && raw != 0 {
        raw
    } else {
        255
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x00420E90 / 0x00421130 - paired pause/menu probes.
// ---------------------------------------------------------------------------

/// Outcome of one probe: return value, optional `(dword_7C3CE4, dword_689E14)`
/// flag pair, and optional `*a2` byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteResult {
    pub ret: i32,
    pub flags: Option<(u8, u8)>,
    pub out: Option<u8>,
}

fn route_outcome(flags: Option<(u8, u8)>, probe: bool, has_out: bool) -> RouteResult {
    let out = if has_out {
        Some(if probe { 1 } else { 0 })
    } else {
        None
    };
    RouteResult { ret: 2, flags, out }
}

/// `sub_420E90`: routes modes 1 and 3.  Mode 1 splits on `sub_4819F0`; a
/// result of 0 selects the active flag pair with `sub_420E40`, a result of 1
/// selects the inactive pair with `sub_420DC0`, other values only write 0 to
/// the output byte.  Mode 3 selects the inactive pair with `sub_420DC0`.
pub fn sub_420e90_route(
    mode: u32,
    sub_4819f0: i32,
    sub_420dc0: bool,
    sub_420e40: bool,
    has_out: bool,
) -> RouteResult {
    match mode {
        0 => RouteResult {
            ret: 0,
            flags: None,
            out: None,
        },
        1 => match sub_4819f0 {
            0 => route_outcome(Some((1, 1)), sub_420e40, has_out),
            1 => route_outcome(Some((0, 0)), sub_420dc0, has_out),
            _ => RouteResult {
                ret: 2,
                flags: None,
                out: if has_out { Some(0) } else { None },
            },
        },
        3 => route_outcome(Some((0, 0)), sub_420dc0, has_out),
        _ => RouteResult {
            ret: 0,
            flags: None,
            out: None,
        },
    }
}

/// `sub_421130`: the complementary router.  Here mode 1 with `sub_4819F0 == 0`
/// selects the inactive pair with `sub_420DC0`, result 1 selects the active
/// pair with `sub_420E40`, and mode 3 always selects the active pair.
pub fn sub_421130_route(
    mode: u32,
    sub_4819f0: i32,
    sub_420dc0: bool,
    sub_420e40: bool,
    has_out: bool,
) -> RouteResult {
    match mode {
        0 => RouteResult {
            ret: 0,
            flags: None,
            out: None,
        },
        1 => match sub_4819f0 {
            0 => route_outcome(Some((0, 0)), sub_420dc0, has_out),
            1 => route_outcome(Some((1, 1)), sub_420e40, has_out),
            _ => RouteResult {
                ret: 2,
                flags: None,
                out: if has_out { Some(0) } else { None },
            },
        },
        3 => route_outcome(Some((1, 1)), sub_420e40, has_out),
        _ => RouteResult {
            ret: 0,
            flags: None,
            out: None,
        },
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x004200A0 - menu movie selection.
// ---------------------------------------------------------------------------

/// Selected movie clip kind (the retail function builds `<base><name>.asf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovieKind {
    None,
    Menu(u32),
    Show,
    Garage,
    Credits,
    Game(u32),
}

/// Inputs read from globals/parameters by `sub_4200A0`.
#[derive(Debug, Clone, Copy)]
pub struct MovieSelectInput {
    pub a4: bool,
    pub dword_7c3ce4: i32,
    pub dword_7c3cf8: i32,
    pub dword_7c3cec: i32,
    pub dword_7c3cf4: i32,
    pub dword_5aebf8: bool,
    pub dword_7c3ce8: i32,
    pub code: i32,
    pub hash: u32,
}

/// Result fields of `sub_4200A0` that are numerically meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovieSelect {
    pub movie: MovieKind,
    pub play_kind: Option<u32>,
    pub delay: Option<u32>,
    pub camera_state: Option<i32>,
}

/// `sub_4200A0`: pure selection logic.  The 93 code path leaves
/// `dword_5ADCE8` derived from an unrecovered register in the decompilation,
/// so that path is only represented as `Show` plus `play_kind = 1` and is not
/// asserted here.
pub fn sub_4200a0_select(input: &MovieSelectInput) -> MovieSelect {
    let empty = MovieSelect {
        movie: MovieKind::None,
        play_kind: None,
        delay: None,
        camera_state: None,
    };
    if input.dword_7c3ce4 == 1 {
        let v4 = if input.a4 {
            input.dword_7c3cf8
        } else {
            input.dword_7c3cec
        };
        let camera_state = if v4 == 0 {
            -2
        } else if v4 == 1 {
            -1
        } else {
            v4 - 1
        };
        return MovieSelect {
            camera_state: Some(camera_state),
            ..empty
        };
    }
    if !input.dword_5aebf8 {
        return empty;
    }
    if !input.a4 {
        let (movie, play_kind) = sub_4200a0_game(input.dword_7c3ce8, input.hash);
        return MovieSelect {
            movie,
            play_kind: Some(play_kind),
            delay: None,
            camera_state: None,
        };
    }
    if input.dword_7c3cf4 != 0 {
        let movie = match input.dword_7c3cf4 {
            1 => MovieKind::Menu(1),
            2 => MovieKind::Menu(2),
            3 => MovieKind::Menu(3),
            4 => MovieKind::Menu(4),
            5 => MovieKind::Show,
            6 => MovieKind::Garage,
            7 => MovieKind::Credits,
            _ => MovieKind::None,
        };
        return MovieSelect {
            movie,
            play_kind: Some(1),
            delay: Some(32),
            camera_state: None,
        };
    }
    match input.code {
        93 => MovieSelect {
            movie: MovieKind::Show,
            play_kind: Some(1),
            delay: None,
            camera_state: None,
        },
        92 => MovieSelect {
            movie: MovieKind::Credits,
            play_kind: Some(1),
            delay: Some(64),
            camera_state: None,
        },
        94 => MovieSelect {
            movie: MovieKind::Garage,
            play_kind: Some(1),
            delay: Some(128),
            camera_state: None,
        },
        _ => MovieSelect {
            movie: MovieKind::Menu((input.hash & 3) + 1),
            play_kind: Some(1),
            delay: Some(32),
            camera_state: None,
        },
    }
}

/// `sub_4200A0`: game clip branch (`a4 == 0`).
pub fn sub_4200a0_game(dword_7c3ce8: i32, hash: u32) -> (MovieKind, u32) {
    let id = if dword_7c3ce8 != 0 {
        dword_7c3ce8 as u32
    } else {
        (hash & 0xF) + 1
    };
    (MovieKind::Game(id), 2)
}

// ---------------------------------------------------------------------------
// fn @ 0x0049C010 - results screen best-lap flags.
// ---------------------------------------------------------------------------

/// `sub_49C010`: early-out guard; same entry id or a cleared eligibility bit
/// prevents evaluation.
pub fn sub_49c010_should_run(same_entry: bool, eligible: bool) -> bool {
    !same_entry && eligible
}

/// `sub_49C010`: flag word after the leader comparison: bit 2 when this entry
/// is behind a present leader, otherwise bit 4.
pub fn sub_49c010_competition_flags(present: bool, value: u32, leader_value: u32) -> u32 {
    if present && value < leader_value {
        2
    } else {
        4
    }
}

/// `sub_49C010`: smallest nonzero entry of the per-racer array (0 means "no
/// candidate yet").
pub fn sub_49c010_min_time(entries: &[i32]) -> i32 {
    let mut best = 0;
    for &value in entries {
        if value != 0 && (value < best || best == 0) {
            best = value;
        }
    }
    best
}

/// `sub_49C010`: a candidate smaller than the stored best (or any candidate
/// when no best is stored) triggers the new-record path.
pub fn sub_49c010_is_record(candidate: i32, best: i32) -> bool {
    candidate != 0 && (candidate < best || best == 0)
}

// ---------------------------------------------------------------------------
// fn @ 0x004A3430 - menu row/index resolution.
// ---------------------------------------------------------------------------

/// `sub_4A3430`: `result[169] - 1` is valid only in `0..=7`.
pub fn sub_4a3430_round_index(raw: i32) -> Option<usize> {
    let index = raw - 1;
    if (0..=7).contains(&index) {
        Some(index as usize)
    } else {
        None
    }
}

/// `sub_4A3430`: row selector inside the first table: a nonzero `d54` selects
/// 0 for `d10 == 0`, 1 for `d10 == 1`, else the fallback index.
pub fn sub_4a3430_row_selector(dword_7c4d54: bool, dword_7c4d10: i32, fallback: i32) -> i32 {
    if dword_7c4d54 && dword_7c4d10 == 0 {
        0
    } else if dword_7c4d54 && dword_7c4d10 == 1 {
        1
    } else {
        fallback
    }
}

/// `sub_4A3430`: final command word keeps 15 bits (mask 0x7FFF) when above
/// 0x7FFF.
pub fn sub_4a3430_pack_word(value: i32) -> u16 {
    if value > 0x7FFF {
        (value & 0x7FFF) as u16
    } else {
        value as u16
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x0043B500 - ten-pass face/vertex projection state.
// ---------------------------------------------------------------------------

/// `sub_43B500`: the low five bits of the face flag byte, or 1 when there is
/// no face record.
pub fn sub_43b500_face_mask(has_face: bool, flag_byte: u8) -> u8 {
    if has_face {
        flag_byte & 0x1F
    } else {
        1
    }
}

/// `sub_43B500`: early return condition before the ten-step loop.
pub fn sub_43b500_early_exit(face_kind: i32, has_face: bool, mask: u8) -> bool {
    face_kind == 0 && has_face && mask != 0 && mask != 14
}

/// `sub_43B500`: each step scales `(position + delta)` by the projection
/// factor before feeding the next transform.
pub fn sub_43b500_blend(position: [f32; 3], delta: [f32; 3], factor: f32) -> [f32; 3] {
    [
        (position[0] + delta[0]) * factor,
        (position[1] + delta[1]) * factor,
        (position[2] + delta[2]) * factor,
    ]
}

// ---------------------------------------------------------------------------
// fn @ 0x0052A5A0 - movie screen rectangle and fixed-point clock.
// ---------------------------------------------------------------------------

/// `sub_52A5A0`: centring rectangle; mode nonzero uses half-screen origin,
/// otherwise it centres on the full screen.
pub fn sub_52a5a0_center(
    screen_w: i32,
    screen_h: i32,
    width: i32,
    height: i32,
    half_origin: bool,
) -> (i32, i32) {
    if half_origin {
        (screen_w / 2 - width, screen_h / 2 - height)
    } else {
        ((screen_w - width) / 2, (screen_h - height) / 2)
    }
}

/// `sub_52A5A0`: 16.16 fixed-point clock step.
pub fn sub_52a5a0_advance(position: i32, fraction: i32, step: i32) -> (i32, i32) {
    let new_fraction = fraction.wrapping_add(step);
    let new_position = position.wrapping_add(new_fraction >> 16);
    (new_position, new_fraction)
}

// ---------------------------------------------------------------------------
// fn @ 0x0056C3A0 - image block sizing and chain limit.
// ---------------------------------------------------------------------------

/// `sub_56C3A0`: texture size from the format LUT and the two high halves of
/// the packed size words, plus the 20-byte header.
pub fn sub_56c3a0_blob_size(
    lut: &[u8; 128],
    format_word: u32,
    packed_w: i32,
    packed_h: i32,
) -> i32 {
    i32::from(lut[(format_word & 0x7F) as usize]) * (packed_w >> 16) * (packed_h >> 16) + 20
}

/// `sub_56C3A0`: the `do ... while (--v41)` loop runs at most ten times and
/// stops on the first produced tag equal to `target`.
pub fn sub_56c3a0_chain_steps(tags: &[u8], target: u8) -> usize {
    let limit = tags.len().min(10);
    match tags[..limit].iter().position(|&tag| tag == target) {
        Some(index) => index + 1,
        None => 10,
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x0051EEA0 - results screen panel shift.
// ---------------------------------------------------------------------------

/// `sub_51EEA0`: split offset is `-8 * |split|`.
pub fn sub_51eea0_panel_offset(split: i32) -> i32 {
    -8 * split.abs()
}

/// `sub_51EEA0`: apply `width * offset / 640` to the panel origin.
pub fn sub_51eea0_shift_x(x: i32, width: i32, offset: i32) -> i32 {
    x.wrapping_add(width.wrapping_mul(offset) / 640)
}

// ---------------------------------------------------------------------------
// fn @ 0x0051F3D0 - results row geometry and colours.
// ---------------------------------------------------------------------------

/// `sub_51F3D0`: `v30 = i * v29[7] + v29[6]`.
pub fn sub_51f3d0_row_y(base: i32, step: i32, index: i32) -> i32 {
    base.wrapping_add(index.wrapping_mul(step))
}

/// `sub_51F3D0`: primary row text colour for the racer state.
pub fn sub_51f3d0_primary_color(state: i32) -> i32 {
    if state == 1 {
        -5_592_406
    } else {
        -1
    }
}

/// `sub_51F3D0`: colour of a highlighted row.
pub fn sub_51f3d0_marked_color(flag4: bool) -> i32 {
    if flag4 {
        -256
    } else {
        -1
    }
}

/// `sub_51F3D0`: footer lines after the racer loop.  `y_after_rows` is `v30`
/// at the end of the racer loop; `flags[0]` guards the separator line and
/// `flags[1..]` guard the `j = 1..` loop.  The `j == 2` row uses the second
/// x coordinate and every j row advances y by `2 * gap`.
pub fn sub_51f3d0_extra_rows(
    y_after_rows: i32,
    step: i32,
    gap: i32,
    x_first: i32,
    x_second: i32,
    flags: &[bool],
) -> Vec<(i32, i32)> {
    let mut rows = Vec::new();
    let mut y = y_after_rows.wrapping_add(step);
    if flags.first().copied().unwrap_or(false) {
        rows.push((x_first, y));
    }
    y = y.wrapping_add(step);
    let mut j = 1usize;
    while j < flags.len() && flags[j] {
        let x = if j == 2 { x_second } else { x_first };
        rows.push((x, y));
        y = y.wrapping_add(2 * gap);
        j += 1;
    }
    rows
}

// ---------------------------------------------------------------------------
// fn @ 0x0051F800 - filtered results row visibility and colours.
// ---------------------------------------------------------------------------

/// `sub_51F800`: rows whose entry id equals the live id are skipped.  A
/// visible row reports `(primary colour, v38)` where `v38` means state != 2.
pub fn sub_51f800_entry(entry_id: i32, state: i32, live_id: i32) -> Option<(i32, bool)> {
    if entry_id == live_id {
        return None;
    }
    let color = if state == 1 { -5_592_406 } else { -1 };
    Some((color, state != 2))
}

/// `sub_51F800`: middle-column colour, which depends on the state-2 flag and
/// the `dword_8554A0` alternate flag.
pub fn sub_51f800_secondary_color(state: i32, flag4: bool, alt_nonzero: bool) -> i32 {
    let base = if flag4 { -256 } else { -1 };
    if state != 2 || alt_nonzero {
        base
    } else {
        -5_636_096
    }
}

/// `sub_51F800`: right-column colour (state 1, alternate mode, or state 2
/// all use the dimmed colour).
pub fn sub_51f800_state_color(state: i32, alt_nonzero: bool) -> i32 {
    if state == 1 || alt_nonzero || state == 2 {
        -5_636_096
    } else {
        -1
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x0050EF80 - projection/depth visibility helpers.
// ---------------------------------------------------------------------------

/// `sub_50EF80`: zero W is replaced by the decompiled epsilon before the
/// reciprocal is taken.
pub fn sub_50ef80_safe_w(w: f32) -> f32 {
    if w.abs() == 0.0 {
        0.000_015_259_022
    } else {
        w
    }
}

/// `sub_50EF80`: per-vertex screen projection.
pub fn sub_50ef80_screen_xy(
    x: f32,
    y: f32,
    inv_w: f32,
    scale_x: f32,
    scale_y: f32,
    offset_x: f32,
    offset_y: f32,
) -> (f32, f32) {
    (
        scale_x * inv_w * x + offset_x,
        scale_y * inv_w * y + offset_y,
    )
}

/// `sub_50EF80`: after the eight clip codes are built, proceed only when at
/// least one of the first/second groups has no common clip bit.
pub fn sub_50ef80_proceed(codes: &[u8; 8]) -> bool {
    let front = codes[0] & codes[1] & codes[2] & codes[3];
    let back = codes[4] & codes[5] & codes[6] & codes[7];
    front == 0 || back == 0
}

/// `sub_50EF80`: final depth comparison returns 2 at or above the limit and
/// 1 below it.
pub fn sub_50ef80_compare(depth: f32, limit: f32) -> i32 {
    if depth >= limit {
        2
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x00536110 - tile grid span, flicker and origin.
// ---------------------------------------------------------------------------

/// `sub_536110`: entry guard: nonzero top colour byte, non-negative index and
/// the non-D3D9 global path.
pub fn sub_536110_eligible(tile_index: i32, color_hi: u32, d3d9_mode: bool) -> bool {
    (color_hi & 0xFF00_0000) != 0 && tile_index >= 0 && !d3d9_mode
}

/// `sub_536110`: flicker workaround fires when the width/height mismatch is
/// greater than ten.
pub fn sub_536110_flicker(width: i32, height: i32) -> bool {
    (width - height).abs() > 10
}

/// `sub_536110`: number of grid rows in the inclusive/exclusive loop.
pub fn sub_536110_span(start: i32, end: i32) -> i32 {
    (end - start).max(0)
}

/// `sub_536110`: tile origin from a base plus 32 times the high half of a
/// packed grid word.
pub fn sub_536110_tile_origin(base: i32, packed_grid: i32) -> i32 {
    base.wrapping_add(32 * (packed_grid >> 16))
}

// ---------------------------------------------------------------------------
// fn @ 0x00539120 - visibility slot map.
// ---------------------------------------------------------------------------

/// `sub_539120`: type codes 100..=105 map into the six visibility buckets.
pub fn sub_539120_slot(code: u16) -> Option<usize> {
    let offset = code.wrapping_sub(100);
    if offset < 6 {
        Some(offset as usize)
    } else {
        None
    }
}

/// `sub_539120`: resolve each sparse candidate index into the dense table.
/// Candidate -1 is ignored; later rows overwrite earlier ones.
pub fn sub_539120_index_map(candidates: &[i16], max_index: i32) -> Vec<Option<usize>> {
    let mut out = vec![None; (max_index + 1).max(0) as usize];
    for &candidate in candidates {
        if candidate >= 0 && i32::from(candidate) <= max_index {
            let index = candidate as usize;
            if index < out.len() {
                out[index] = Some(index);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// fn @ 0x00542610 - livery slot split and fixed-point scales.
// ---------------------------------------------------------------------------

/// `sub_542610`: slot index split into (group, group-remainder).
pub fn sub_542610_split(index: u32) -> (u32, u32) {
    (index / 3, index % 3)
}

/// `sub_542610`: fixed-point scale `(multiplier * (value << 16) / 100) >> 16`.
pub fn sub_542610_scaled(value: i32, multiplier: i32) -> i32 {
    ((value << 16) / 100).wrapping_mul(multiplier) >> 16
}

/// `sub_542610`: the float-bit compare clamps values at or below 1.0 up to
/// the bit pattern of 1.0f (0x3F800000).
pub fn sub_542610_floor_one(bits: i32) -> i32 {
    if bits <= 0x3F80_0000 {
        0x3F80_0000
    } else {
        bits
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x00508D70 - car model attach gates.
// ---------------------------------------------------------------------------

/// `sub_508D70`: direct attach path condition (`id <= 0x31` and either the
/// flag is clear or this is the active player entry).
pub fn sub_508d70_requires_direct(id: i32, flag20: bool, is_active_player: bool) -> bool {
    id <= 0x31 && (!flag20 || is_active_player)
}

/// `sub_508D70`: material kind from the two classification probes.
pub fn sub_508d70_material_kind(is_secondary: bool, is_primary: bool) -> i32 {
    if is_secondary {
        2
    } else if is_primary {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x005121D0 - menu player/index stepping.
// ---------------------------------------------------------------------------

/// `sub_5121D0`: one player normally, two in split-screen mode.
pub fn sub_5121d0_mode_count(link_mode: i32) -> i32 {
    if link_mode == 1 {
        2
    } else {
        1
    }
}

/// `sub_5121D0`: decrement the four-state selector and wrap 0 to 3.
pub fn sub_5121d0_decrement_wrap4(value: u32) -> u32 {
    if value == 0 {
        3
    } else {
        value - 1
    }
}

/// `sub_5121D0`: increment the four-state selector and return the quotient
/// `(value + 1) / 4` while the selector wraps modulo 4.
pub fn sub_5121d0_increment_wrap4(value: u32) -> (u32, u32) {
    ((value + 1) % 4, (value + 1) / 4)
}

// ---------------------------------------------------------------------------
// fn @ 0x00464C40 - results table row selection.
// ---------------------------------------------------------------------------

/// `sub_464C40`: total displayed rows = `v15 + v14`.
pub fn sub_464c40_row_count(first: i32, second: i32) -> i32 {
    first.wrapping_add(second)
}

/// `sub_464C40`: selected row for the caller shapes in the dumps
/// (`v34 == -1` -> last valid row `total_rows - 1`; non-negative -> the
/// parameter).  v29's compare is `== -1`, the loop's 452D30 argument uses
/// `>= 0`; the two agree on every observed caller value.
pub fn sub_464c40_last_row(selector: i32, total_rows: i32) -> i32 {
    if selector >= 0 {
        selector
    } else {
        total_rows - 1
    }
}

/// `sub_464C40`: cursor span `(base + 1) - selected`.
pub fn sub_464c40_cursor_span(base: i32, selector: i32, total_rows: i32) -> i32 {
    (base + 1).wrapping_sub(sub_464c40_last_row(selector, total_rows))
}

/// `sub_464C40` duplicate pass (Round663 oracle): walking the displayed rows
/// `i = 1..n`, the column-3 labels (parsed by `sscanf("%d")`) of rows `i`
/// and `i - 1` are compared.  When equal, the previous row's column-0 rank
/// number (`488FF0(..., i - 1, column 0)` then `sscanf("%d")`: "1st" -> 1,
/// "2nd" -> 2) is copied onto row `i` by `489310(rank, i)` ->
/// `4891C0(rank + 571, ...)`.  `labels` is the displayed-order column-3
/// label list and `ranks` the parsed column-0 ranks.
/// Returns `(row_index, rank_value)` for each duplicate.
pub fn sub_464c40_repeated_labels(labels: &[i32], ranks: &[i32]) -> Vec<(usize, i32)> {
    let mut out = Vec::new();
    for i in 1..labels.len().min(ranks.len()) {
        if labels[i] == labels[i - 1] {
            out.push((i, ranks[i - 1]));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// fn @ 0x00508000 - license plate name layout.
// ---------------------------------------------------------------------------

/// `sub_508000`: name length is clamped to at most seven characters; a
/// negative length becomes zero.
pub fn sub_508000_name_len(raw_len: i32) -> usize {
    if raw_len < 0 {
        0
    } else {
        raw_len.min(7) as usize
    }
}

/// `sub_508000`: text extents after clamping the width sum to 64 and the
/// maximum glyph height to 32.  `chars` holds (space, glyph width, glyph
/// height); a space adds 5 to the width and no height.
pub fn sub_508000_extents(chars: &[(bool, i32, i32)]) -> (i32, i32) {
    let mut width = 0;
    let mut height = 0;
    for &(is_space, char_width, char_height) in chars {
        if is_space {
            width += 5;
        } else {
            width += char_width;
            height = height.max(char_height);
        }
    }
    (width.min(64), height.min(32))
}

/// `sub_508000`: per-racer text origin and the two centring adjustments.
/// `index` is the car slot; even slots start at x=0 and odd at x=64, while y
/// starts at `32 * (index / 2)`.
pub fn sub_508000_place(index: i32, width: i32, height: i32) -> (i32, i32) {
    let base_x = if index & 1 != 0 { 64 } else { 0 };
    let base_y = 32 * (index / 2);
    let w = width.min(64);
    let h = height.min(32);
    (base_x + 32 - w / 2, base_y + 16 - h / 2)
}

// ---------------------------------------------------------------------------
// fn @ 0x004CB810 - custom rim ring index/visibility.
// ---------------------------------------------------------------------------

/// `sub_4CB810`: `v81 = i + v78`, folded once into `0..16`.
pub fn sub_4cb810_wrap16(index: i32, offset: i32) -> i32 {
    let wrapped = index + offset;
    if wrapped >= 16 {
        wrapped - 16
    } else {
        wrapped
    }
}

/// `sub_4CB810`: a ring quad is emitted when the four clip codes have no
/// common bit set.
pub fn sub_4cb810_visible(c0: u8, c1: u8, c2: u8, c3: u8) -> bool {
    (c0 & c1 & c2 & c3) == 0
}

/// `sub_4CB810`: the alternate source ordering is selected only in the
/// nonzero global mode and for wrapped indices above 7.
pub fn sub_4cb810_swap_sources(wrapped_index: i32, alternate_mode: bool) -> bool {
    alternate_mode && wrapped_index > 7
}

// ---------------------------------------------------------------------------
// fn @ 0x00467020 - audio option screen layout.
// ---------------------------------------------------------------------------

/// `sub_467020`: fixed layout values initialized at entry.
pub const SUB_467020_DEFAULTS: [i32; 6] = [400, 130, 120, 175, -1, -1];

/// `sub_467020`: item y is `20 * row + base + 40`.
pub fn sub_467020_item_y(row: i32, base: i32) -> i32 {
    20 * row + base + 40
}

/// `sub_467020`: 3/4 of the layout width, truncated through integer division.
pub fn sub_467020_three_quarters(width: i32) -> i32 {
    (3 * width) / 4
}

// ---------------------------------------------------------------------------
// fn @ 0x00510E30 - render orchestration mode dispatch.
// ---------------------------------------------------------------------------

/// `sub_510E30`: 0 = normal, 1 = replay, anything else skips the middle
/// block.  The sentinel 2 is "not a valid mode".
pub fn sub_510e30_mode(mode: i32) -> u8 {
    match mode {
        0 => 0,
        1 => 1,
        _ => 2,
    }
}

/// `sub_510E30`: entry-side nested reset when mode 0 and the low global flag
/// bit is set.
pub fn sub_510e30_needs_entry_reset(mode: i32, global_flags: u32) -> bool {
    mode == 0 && (global_flags & 1) != 0
}

/// `sub_510E30`: final teardown call gate.
pub fn sub_510e30_needs_exit_reset(global_flags: u32) -> bool {
    (global_flags & 1) != 0
}

// ---------------------------------------------------------------------------
// fn @ 0x0045B200 - pair collision response scalar core.
// ---------------------------------------------------------------------------

/// `sub_45B200`: the two per-object enable bytes are nulled only when both
/// objects are enabled.
pub fn sub_45b200_pair_flags(a: u8, b: u8) -> (u8, u8) {
    if a != 0 && b != 0 {
        (0, 0)
    } else {
        (a, b)
    }
}

/// `sub_45B200`: reciprocal of the summed inverse-mass weights.
pub fn sub_45b200_inverse_sum(mass_a: f32, mass_b: f32) -> f32 {
    1.0 / (mass_a + mass_b)
}

/// `sub_45B200`: weighted impulse split for a pair.
pub fn sub_45b200_impulse(vel_a: f32, vel_b: f32, mass_a: f32, mass_b: f32) -> (f32, f32) {
    ((vel_a - vel_b) * mass_a, (vel_b - vel_a) * mass_b)
}

/// `sub_45B200`: when the new contact extent exceeds the previous one, both
/// objects' accumulated scale factors are reduced by `1 - (1 - past/new) * a`.
pub fn sub_45b200_damping(
    past_total: f32,
    new_total: f32,
    factor_a: f32,
    factor_b: f32,
) -> (f32, f32) {
    if new_total > past_total {
        let ratio = past_total / new_total;
        let remainder = 1.0 - ratio;
        (1.0 - remainder * factor_a, 1.0 - remainder * factor_b)
    } else {
        (1.0, 1.0)
    }
}

// ---------------------------------------------------------------------------
// fn @ 0x0049EE90 - wrapped text height and window helper.
// ---------------------------------------------------------------------------

/// `sub_49EE90`: number of layout lines is `emitted + 1`.
pub fn sub_49ee90_line_count(emitted: i32) -> i32 {
    emitted + 1
}

/// `sub_49EE90`: extra height uses `14 * (emitted + 1)` scaled by the line
/// factor and truncated.
pub fn sub_49ee90_extra_height(emitted: i32, factor: f32) -> i32 {
    ((14 * (emitted + 1)) as f32 * factor) as i32
}

/// `sub_49EE90`: window membership.  Counting starts once `emitted` reaches
/// the positive window size, and also for a nonpositive window size; the
/// window ends when `begin + size <= emitted`.
pub fn sub_49ee90_in_window(emitted: i32, begin: i32, size: i32) -> bool {
    (size <= 0 || emitted >= size) && begin + size > emitted
}

/// `sub_49EE90`: a measured width above the limit is truncated by one
/// character and remeasured.
pub fn sub_49ee90_exceeds(width: i32, limit: i32) -> bool {
    width > limit
}

// ---------------------------------------------------------------------------
// fn @ 0x004B4E30 - eight projected point bounds.
// ---------------------------------------------------------------------------

/// `sub_4B4E30`: reciprocal W uses the same zero replacement as the other
/// projection helpers.
pub fn sub_4b4e30_safe_inv(w: f32) -> f32 {
    1.0 / sub_50ef80_safe_w(w)
}

/// `sub_4B4E30`: bounds stored into the output word array are
/// `[min_y, min_x, max_x - min_x, max_y - min_y]`, each truncated to int.
pub fn sub_4b4e30_bounds(points: &[(f32, f32)]) -> Option<[i32; 4]> {
    let &(first_x, first_y) = points.first()?;
    let mut min_x = first_x;
    let mut max_x = first_x;
    let mut min_y = first_y;
    let mut max_y = first_y;
    for &(x, y) in &points[1..] {
        if x > max_x {
            max_x = x;
        }
        if x < min_x {
            min_x = x;
        }
        if y > max_y {
            max_y = y;
        }
        if y < min_y {
            min_y = y;
        }
    }
    Some([
        min_y as i32,
        min_x as i32,
        (max_x - min_x) as i32,
        (max_y - min_y) as i32,
    ])
}

// ---------------------------------------------------------------------------
// fn @ 0x004543D0 - clip vertex interpolation.
// ---------------------------------------------------------------------------

/// `sub_4543D0`: the union of the two flag bytes selects the interpolation
/// path only when the AND is zero.
pub fn sub_4543d0_should_interpolate(flags_a: u8, flags_b: u8) -> bool {
    (flags_a & flags_b) == 0 && (flags_a | flags_b) != 0
}

/// `sub_4543D0`: fade amount from a 0..=1 intensity in float-bit space.  When
/// the bits exceed 0x3F800000 the remaining factor is zero and only the bias
/// survives.
pub fn sub_4543d0_fade(value: f32, scale: f32, bias: f32) -> f32 {
    let remaining = if value.to_bits() <= 0x3F80_0000 {
        1.0 - value
    } else {
        0.0
    };
    remaining * scale + bias
}

/// Bounds for the clip interpolation: left/right, top/bottom of the screen
/// and the extra W plane constant.
#[derive(Debug, Clone, Copy)]
pub struct ClipRect {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub extra_w: f32,
}

/// `sub_4543D0`: clip one vertex against the bounds listed in its flag byte.
/// Flag bits are applied in the decompiled order 0x10, 1, 2, 8, 4.  Returns
/// `None` when any final coordinate is outside the bounds or W is invalid.
pub fn sub_4543d0_clip_vertex(
    vertex: [f32; 4],
    other: [f32; 4],
    flags: u8,
    rect: &ClipRect,
) -> Option<[f32; 4]> {
    let [mut x, mut y, _, mut w] = vertex;
    let [ox, oy, _, ow] = other;
    if flags & 0x10 != 0 {
        let t = (w - rect.extra_w) / (w - ow);
        x -= (x - ox) * t;
        y -= (y - oy) * t;
        w = rect.extra_w;
    }
    if flags & 1 != 0 {
        let t = (x - rect.left) / (x - ox);
        y -= (y - oy) * t;
        w -= (w - ow) * t;
        x = rect.left;
    }
    if flags & 2 != 0 {
        let t = (x - rect.right) / (x - ox);
        y -= (y - oy) * t;
        w -= (w - ow) * t;
        x = rect.right;
    }
    if flags & 8 != 0 {
        let t = (y - rect.top) / (y - oy);
        x -= (x - ox) * t;
        w -= (w - ow) * t;
        y = rect.top;
    }
    if flags & 4 != 0 {
        let t = (y - rect.bottom) / (y - oy);
        x -= (x - ox) * t;
        w -= (w - ow) * t;
        y = rect.bottom;
    }
    if y < rect.top
        || y > rect.bottom
        || x < rect.left
        || x > rect.right
        || w < 0.0
        || w.to_bits() > 0x3F80_0000
    {
        return None;
    }
    Some([x, y, 0.0, w])
}

// ---------------------------------------------------------------------------
// fn @ 0x004CB1B0 - geometry vector helpers.
// ---------------------------------------------------------------------------

/// `sub_4CB1B0`: component-wise vector subtraction.
pub fn sub_4cb1b0_sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `sub_4CB1B0`: component-wise vector addition.
pub fn sub_4cb1b0_add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `sub_4CB1B0`: scale a vector by a scalar factor.
pub fn sub_4cb1b0_scale3(a: [f32; 3], factor: f32) -> [f32; 3] {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

// ---------------------------------------------------------------------------
// fn @ 0x00508770 - FCE loader gate and colour unpack.
// ---------------------------------------------------------------------------

/// `sub_508770`: resource pair must both be non-null.
pub fn sub_508770_resource_ready(kind: i32, pointer: i32) -> bool {
    pointer != 0 && kind != 0
}

/// `sub_508770`: after the optional texture reload, the existing resource is
/// kept only when the flag is set, the reload succeeded, and either the mode
/// is one of 0/1/4/5 or the default-mode probe succeeded.
pub fn sub_508770_uses_existing(flag20: bool, mode: i32, probe_ok: bool, reload_ok: bool) -> bool {
    flag20 && reload_ok && matches!(mode, 0 | 1 | 4 | 5) || flag20 && reload_ok && probe_ok
}

/// `sub_508770`: the four input bytes copied into the first four int slots
/// before the colour-space conversion.
pub fn sub_508770_unpack_rgba(bytes: [u8; 4]) -> [i32; 4] {
    [
        i32::from(bytes[0]),
        i32::from(bytes[1]),
        i32::from(bytes[2]),
        i32::from(bytes[3]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_46d730_axis_clamp_and_button_edges() {
        assert_eq!(sub_46d730_clamp_axis(100, 20, 0, 115), 115);
        assert_eq!(sub_46d730_clamp_axis(100, 5, 0, 115), 105);
        assert_eq!(sub_46d730_clamp_axis(100, -120, 0, 115), 0);
        assert_eq!(sub_46d730_clamp_axis(i32::MAX, 1, -10, 10), -10);
        assert_eq!(sub_46d730_decode_button(0, 0, 12, 1, false), (1, 1));
        assert_eq!(sub_46d730_decode_button(1, 1, 12, 1, false), (0, 1));
        assert_eq!(sub_46d730_decode_button(0, 0, 12, -1, false), (1, 0));
        assert_eq!(sub_46d730_decode_button(0, 0, 12, 1, true), (2, 2));
        assert_eq!(sub_46d730_decode_button(0, 0, 15, 0, true), (4, 4));
        let mut state = JoypadState::default();
        let bounds = JoypadBounds {
            x_min: 0,
            x_max: 115,
            y_min: 0,
            y_max: 110,
        };
        sub_46d730_apply_report(
            &[(0, 20), (4, -7), (8, 33), (12, 1), (12, 1), (14, -1)],
            &mut state,
            false,
            &bounds,
        );
        assert_eq!(
            state,
            JoypadState {
                x: 20,
                y: 0,
                z: 33,
                buttons_low: 4,
                buttons_high: 1
            }
        );
    }

    #[test]
    fn sub_537150_clip_codes_match_bounds() {
        let t = ClipF32::DEFAULT;
        assert_eq!(clip_code_xyw(100.0, 100.0, 1.0, &t), 0);
        assert_eq!(clip_code_xyw(-1.0, 100.0, 1.0, &t), 1);
        assert_eq!(clip_code_xyw(641.0, 100.0, 1.0, &t), 2);
        assert_eq!(clip_code_xyw(100.0, -1.0, 1.0, &t), 8);
        assert_eq!(clip_code_xyw(100.0, 481.0, 1.0, &t), 4);
        assert_eq!(clip_code_xyw(100.0, 100.0, -1.0, &t), 16);
        assert_eq!(clip_code_xyw(100.0, 100.0, 1.0e6, &t), 16);
        assert_eq!(clip_code_xyw(100.0, 100.0, 999_999.0, &t), 0);
        assert_eq!(clip_code_xyw(-1.0, 481.0, 1.0, &t), 5);
        assert_eq!(
            sub_537150_clip_codes(700.0, 100.0, 700.0, 500.0, [1.0; 4], &t),
            [2, 2, 6, 6]
        );
    }

    #[test]
    fn sub_51dc70_scaling_and_clip() {
        let coords = [100, 20, 4, 200, 3, 5, 7, 9];
        assert_eq!(
            sub_51dc70_scaled_coords(coords, 1280, false),
            [100, 20, 200, 4, 3, 5, 7, 9]
        );
        assert_eq!(
            sub_51dc70_scaled_coords(coords, 1280, true),
            [200, 40, 400, 8, 6, 10, 14, 18]
        );
        assert_eq!(
            sub_51dc70_scaled_coords([-100, 0, 0, 0, 0, 0, 0, 0], 1280, true)[0],
            -200
        );
        let t = ClipF32::DEFAULT;
        let scaled = [200, 40, 400, 8, 6, 10, 14, 18];
        assert_eq!(sub_51dc70_clip_codes(scaled, [1.0; 4], &t), [0; 4]);
        let outside = [-200, 40, 700, 8, 6, 10, 14, 18];
        assert_eq!(sub_51dc70_clip_codes(outside, [1.0; 4], &t), [1, 2, 0, 0]);
    }

    #[test]
    fn sub_51e030_vertex_packing() {
        let t = ClipF32::DEFAULT;
        let uv = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7];
        let v = sub_51e030_vertices([100, 20, 4, 200, 3, 5, 7, 9], 1280, true, uv, 0.5, &t);
        assert_eq!(
            (v[0].x, v[0].y, v[0].u, v[0].v, v[0].w),
            (200.0, 40.0, 0.0, 0.1, 0.5)
        );
        assert_eq!((v[1].x, v[1].y), (400.0, 8.0));
        assert_eq!((v[2].x, v[2].y, v[2].u, v[2].v), (6.0, 10.0, 0.4, 0.5));
        assert_eq!((v[3].x, v[3].y, v[3].u, v[3].v), (14.0, 18.0, 0.6, 0.7));
        assert!(v.iter().all(|item| item.clip == 0));
        let off = sub_51e030_vertices([-10, 0, 0, 0, 0, 0, 0, 0], 640, false, uv, -1.0, &t);
        assert_eq!(off[0].clip, 16);
    }

    #[test]
    fn sub_42ce90_scale_branches() {
        assert_eq!(sub_42ce90_clamp(-5), 0);
        assert_eq!(sub_42ce90_clamp(64), 64);
        assert_eq!(sub_42ce90_clamp(127), 127);
        assert_eq!(sub_42ce90_clamp(128), 127);
        let env = AudioScaleEnv {
            dword_7c3d04: 100,
            dword_7c3d00: 200,
            dword_5cefe0: 16384,
            dword_5cefe4: 8192,
            dword_5cefe8: 20,
            dword_5cefec: 100,
        };
        assert_eq!(sub_42ce90_gain(0, 2, 64, AudioSelected::Slot0, &env), 6400);
        assert_eq!(sub_42ce90_gain(0, 2, 64, AudioSelected::Slot1, &env), 3200);
        assert_eq!(sub_42ce90_gain(8, 0, 64, AudioSelected::Other, &env), 25);
        assert_eq!(sub_42ce90_gain(16, 0, 64, AudioSelected::Other, &env), 62);
        assert_eq!(sub_42ce90_gain(0, 0, 64, AudioSelected::Bc, &env), 64);
        assert_eq!(sub_42ce90_gain(0, 0, 64, AudioSelected::Other, &env), 39);
        assert_eq!(sub_42ce90_gain(37, 0, 64, AudioSelected::Other, &env), 23);
        assert_eq!(sub_42ce90_gain(4, 0, 64, AudioSelected::A4, &env), 23);
        assert_eq!(sub_42ce90_gain(4, 0, 64, AudioSelected::Other, &env), 74);
    }

    #[test]
    fn sub_535060_tile_grid_and_request() {
        assert_eq!(sub_535060_request(5), (5, 0));
        assert_eq!(sub_535060_request(0), (0, 0));
        assert_eq!(sub_535060_request(-1), (0, 3));
        assert_eq!(sub_535060_pages(1), 1);
        assert_eq!(sub_535060_pages(31), 1);
        assert_eq!(sub_535060_pages(32), 1);
        assert_eq!(sub_535060_pages(33), 2);
        assert_eq!(sub_535060_grid(64, 32), (2, 1, 0, 0));
        assert_eq!(sub_535060_grid(33, 50), (2, 2, 15, 7));
        assert_eq!(sub_535060_grid(1, 1), (1, 1, 15, 15));
    }

    #[test]
    fn sub_4820f0_clamps() {
        assert_eq!(sub_4820f0_clamp_row(-1, 8), 0);
        assert_eq!(sub_4820f0_clamp_row(0, 8), 0);
        assert_eq!(sub_4820f0_clamp_row(7, 8), 7);
        assert_eq!(sub_4820f0_clamp_row(8, 8), 7);
        assert_eq!(sub_4820f0_clamp_row(5, 1), 0);
        assert_eq!(sub_4820f0_color_limit(0), 255);
        assert_eq!(sub_4820f0_color_limit(1), 1);
        assert_eq!(sub_4820f0_color_limit(254), 254);
        assert_eq!(sub_4820f0_color_limit(255), 255);
        assert_eq!(sub_4820f0_color_limit(256), 255);
    }

    #[test]
    fn sub_420e90_and_sub_421130_routes() {
        let r = sub_420e90_route(0, 0, true, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 0,
                flags: None,
                out: None
            }
        );
        let r = sub_420e90_route(1, 0, false, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((1, 1)),
                out: Some(1)
            }
        );
        let r = sub_420e90_route(1, 1, true, false, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((0, 0)),
                out: Some(1)
            }
        );
        let r = sub_420e90_route(1, 1, false, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((0, 0)),
                out: Some(0)
            }
        );
        let r = sub_420e90_route(1, 9, true, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: None,
                out: Some(0)
            }
        );
        let r = sub_420e90_route(3, 0, true, false, false);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((0, 0)),
                out: None
            }
        );
        assert_eq!(sub_420e90_route(2, 0, true, true, true).ret, 0);

        let r = sub_421130_route(1, 0, true, false, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((0, 0)),
                out: Some(1)
            }
        );
        let r = sub_421130_route(1, 1, false, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((1, 1)),
                out: Some(1)
            }
        );
        let r = sub_421130_route(3, 0, false, true, false);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: Some((1, 1)),
                out: None
            }
        );
        let r = sub_421130_route(1, 5, true, true, true);
        assert_eq!(
            r,
            RouteResult {
                ret: 2,
                flags: None,
                out: Some(0)
            }
        );
        assert_eq!(sub_421130_route(2, 0, true, true, true).ret, 0);
    }

    #[test]
    fn sub_4200a0_movie_table() {
        let base = MovieSelectInput {
            a4: true,
            dword_7c3ce4: 0,
            dword_7c3cf8: 0,
            dword_7c3cec: 0,
            dword_7c3cf4: 0,
            dword_5aebf8: true,
            dword_7c3ce8: 0,
            code: 0,
            hash: 0,
        };
        for (code, movie, delay) in [
            (92, MovieKind::Credits, 64),
            (94, MovieKind::Garage, 128),
            (7, MovieKind::Menu(1), 32),
            (99, MovieKind::Menu(1), 32),
        ] {
            let r = sub_4200a0_select(&MovieSelectInput { code, ..base });
            assert_eq!(
                (r.movie, r.play_kind, r.delay),
                (movie, Some(1), Some(delay))
            );
        }
        let r = sub_4200a0_select(&MovieSelectInput {
            code: 99,
            hash: 0x1E,
            ..base
        });
        assert_eq!(r.movie, MovieKind::Menu(3));
        for mode in 1..=7 {
            let expected = match mode {
                1 => MovieKind::Menu(1),
                2 => MovieKind::Menu(2),
                3 => MovieKind::Menu(3),
                4 => MovieKind::Menu(4),
                5 => MovieKind::Show,
                6 => MovieKind::Garage,
                _ => MovieKind::Credits,
            };
            let r = sub_4200a0_select(&MovieSelectInput {
                dword_7c3cf4: mode,
                hash: 0,
                ..base
            });
            assert_eq!((r.movie, r.delay), (expected, Some(32)));
        }
        let r = sub_4200a0_select(&MovieSelectInput {
            dword_5aebf8: false,
            ..base
        });
        assert_eq!(r.movie, MovieKind::None);
        let r = sub_4200a0_select(&MovieSelectInput {
            dword_7c3ce4: 1,
            dword_7c3cf8: 5,
            dword_7c3cec: 2,
            ..base
        });
        assert_eq!(r.camera_state, Some(4));
        let r = sub_4200a0_select(&MovieSelectInput {
            a4: false,
            dword_7c3ce4: 1,
            dword_7c3cf8: 5,
            dword_7c3cec: 2,
            ..base
        });
        assert_eq!(r.camera_state, Some(1));
        let r = sub_4200a0_select(&MovieSelectInput {
            a4: false,
            dword_7c3ce8: 9,
            ..base
        });
        assert_eq!(
            (r.movie, r.play_kind, r.delay),
            (MovieKind::Game(9), Some(2), None)
        );
        let r = sub_4200a0_select(&MovieSelectInput {
            a4: false,
            hash: 0x1F,
            ..base
        });
        assert_eq!(r.movie, MovieKind::Game(16));
        assert_eq!(sub_4200a0_game(9, 0), (MovieKind::Game(9), 2));
        assert_eq!(sub_4200a0_game(0, 0x1F), (MovieKind::Game(16), 2));
    }

    #[test]
    fn sub_49c010_flags_and_minimum() {
        assert!(sub_49c010_should_run(false, true));
        assert!(!sub_49c010_should_run(true, true));
        assert!(!sub_49c010_should_run(false, false));
        assert_eq!(sub_49c010_competition_flags(true, 100, 200), 2);
        assert_eq!(sub_49c010_competition_flags(true, 200, 200), 4);
        assert_eq!(sub_49c010_competition_flags(false, 100, 200), 4);
        assert_eq!(sub_49c010_min_time(&[0, 500, 0, 300, 700]), 300);
        assert_eq!(sub_49c010_min_time(&[0, 0]), 0);
        assert!(sub_49c010_is_record(300, 450));
        assert!(sub_49c010_is_record(300, 0));
        assert!(!sub_49c010_is_record(300, 250));
        assert!(!sub_49c010_is_record(0, 450));
    }

    #[test]
    fn sub_4a3430_index_selector_and_mask() {
        assert_eq!(sub_4a3430_round_index(1), Some(0));
        assert_eq!(sub_4a3430_round_index(8), Some(7));
        assert_eq!(sub_4a3430_round_index(0), None);
        assert_eq!(sub_4a3430_round_index(9), None);
        assert_eq!(sub_4a3430_row_selector(true, 0, 9), 0);
        assert_eq!(sub_4a3430_row_selector(true, 1, 9), 1);
        assert_eq!(sub_4a3430_row_selector(true, 2, 9), 9);
        assert_eq!(sub_4a3430_row_selector(false, 0, 9), 9);
        assert_eq!(sub_4a3430_pack_word(0x8001), 1);
        assert_eq!(sub_4a3430_pack_word(0x7FFF), 0x7FFF);
        assert_eq!(sub_4a3430_pack_word(0x1234), 0x1234);
    }

    #[test]
    fn sub_43b500_mask_guard_and_blend() {
        assert_eq!(sub_43b500_face_mask(false, 0xFF), 1);
        assert_eq!(sub_43b500_face_mask(true, 0xFF), 0x1F);
        assert_eq!(sub_43b500_face_mask(true, 0x20), 0);
        assert!(sub_43b500_early_exit(0, true, 3));
        assert!(!sub_43b500_early_exit(1, true, 3));
        assert!(!sub_43b500_early_exit(0, false, 3));
        assert!(!sub_43b500_early_exit(0, true, 0));
        assert!(!sub_43b500_early_exit(0, true, 14));
        let out = sub_43b500_blend([1.0, 2.0, 3.0], [0.5, -1.0, 2.0], 0.25);
        assert_eq!(out, [0.375, 0.25, 1.25]);
    }

    #[test]
    fn sub_52a5a0_rect_and_clock() {
        assert_eq!(sub_52a5a0_center(640, 480, 300, 100, true), (20, 140));
        assert_eq!(sub_52a5a0_center(640, 480, 300, 100, false), (170, 190));
        assert_eq!(sub_52a5a0_center(641, 481, 320, 200, false), (160, 140));
        assert_eq!(sub_52a5a0_center(641, 481, 320, 200, true), (0, 40));
        assert_eq!(sub_52a5a0_advance(100, 0xFFFF, 2), (101, 0x10001));
        assert_eq!(sub_52a5a0_advance(100, 0x8000, 0x8000), (101, 0x10000));
        assert_eq!(sub_52a5a0_advance(100, 10, 20), (100, 30));
    }

    #[test]
    fn sub_56c3a0_sizes_and_chain() {
        let mut lut = [0u8; 128];
        lut[2] = 8;
        assert_eq!(sub_56c3a0_blob_size(&lut, 2, 64 << 16, 32 << 16), 16_404);
        assert_eq!(sub_56c3a0_blob_size(&lut, 0x82, 64 << 16, 32 << 16), 16_404);
        assert_eq!(sub_56c3a0_blob_size(&lut, 1, 64 << 16, 32 << 16), 20);
        assert_eq!(sub_56c3a0_chain_steps(&[1, 2, 3], 3), 3);
        assert_eq!(sub_56c3a0_chain_steps(&[1, 2, 3], 4), 10);
        assert_eq!(sub_56c3a0_chain_steps(&[], 0), 10);
        assert_eq!(sub_56c3a0_chain_steps(&[7; 12], 7), 1);
    }

    #[test]
    fn sub_51eea0_offset_and_shift() {
        assert_eq!(sub_51eea0_panel_offset(10), -80);
        assert_eq!(sub_51eea0_panel_offset(-10), -80);
        assert_eq!(sub_51eea0_panel_offset(0), 0);
        assert_eq!(sub_51eea0_shift_x(100, 320, -80), 60);
        assert_eq!(sub_51eea0_shift_x(100, 300, -80), 63);
    }

    #[test]
    fn sub_51f3d0_rows_and_colours() {
        assert_eq!(sub_51f3d0_row_y(100, 20, 0), 100);
        assert_eq!(sub_51f3d0_row_y(100, 20, 3), 160);
        assert_eq!(sub_51f3d0_primary_color(1), -5_592_406);
        assert_eq!(sub_51f3d0_primary_color(0), -1);
        assert_eq!(sub_51f3d0_marked_color(true), -256);
        assert_eq!(sub_51f3d0_marked_color(false), -1);
        let rows = sub_51f3d0_extra_rows(120, 20, 5, 10, 40, &[true, true, true, true, false]);
        assert_eq!(rows, vec![(10, 140), (10, 160), (40, 170), (10, 180)]);
        let rows = sub_51f3d0_extra_rows(120, 20, 5, 10, 40, &[false, true, false]);
        assert_eq!(rows, vec![(10, 160)]);
    }

    #[test]
    fn sub_51f800_filter_and_colours() {
        assert_eq!(sub_51f800_entry(5, 1, 5), None);
        assert_eq!(sub_51f800_entry(4, 1, 5), Some((-5_592_406, true)));
        assert_eq!(sub_51f800_entry(4, 2, 5), Some((-1, false)));
        assert_eq!(sub_51f800_entry(4, 0, 5), Some((-1, true)));
        assert_eq!(sub_51f800_secondary_color(0, false, false), -1);
        assert_eq!(sub_51f800_secondary_color(0, true, false), -256);
        assert_eq!(sub_51f800_secondary_color(2, false, false), -5_636_096);
        assert_eq!(sub_51f800_secondary_color(2, true, true), -256);
        assert_eq!(sub_51f800_state_color(0, false), -1);
        assert_eq!(sub_51f800_state_color(0, true), -5_636_096);
        assert_eq!(sub_51f800_state_color(1, false), -5_636_096);
        assert_eq!(sub_51f800_state_color(2, false), -5_636_096);
    }

    #[test]
    fn sub_50ef80_depth_helpers() {
        assert_eq!(sub_50ef80_safe_w(0.0), 0.000_015_259_022);
        assert_eq!(sub_50ef80_safe_w(-0.0), 0.000_015_259_022);
        assert_eq!(sub_50ef80_safe_w(2.0), 2.0);
        let (x, y) = sub_50ef80_screen_xy(10.0, 20.0, 0.5, 100.0, 50.0, 320.0, 240.0);
        assert_eq!((x, y), (820.0, 740.0));
        assert!(sub_50ef80_proceed(&[0; 8]));
        assert!(sub_50ef80_proceed(&[1, 1, 1, 1, 0, 0, 0, 0]));
        assert!(!sub_50ef80_proceed(&[1; 8]));
        assert!(!sub_50ef80_proceed(&[1, 1, 1, 1, 2, 2, 2, 2]));
        assert!(sub_50ef80_proceed(&[1, 1, 1, 0, 2, 2, 2, 2]));
        assert_eq!(sub_50ef80_compare(100.0, 120.0), 1);
        assert_eq!(sub_50ef80_compare(120.0, 120.0), 2);
        assert_eq!(sub_50ef80_compare(121.0, 120.0), 2);
    }

    #[test]
    fn sub_536110_span_and_flicker() {
        assert!(sub_536110_eligible(0, 0x0100_0000, false));
        assert!(!sub_536110_eligible(0, 0x0000_FFFF, false));
        assert!(!sub_536110_eligible(-1, 0x0100_0000, false));
        assert!(!sub_536110_eligible(0, 0x0100_0000, true));
        assert!(!sub_536110_flicker(100, 105));
        assert!(!sub_536110_flicker(100, 90));
        assert!(sub_536110_flicker(100, 111));
        assert!(sub_536110_flicker(100, 89));
        assert_eq!(sub_536110_span(10, 20), 10);
        assert_eq!(sub_536110_span(20, 20), 0);
        assert_eq!(sub_536110_span(20, 10), 0);
        assert_eq!(sub_536110_tile_origin(10, (3 << 16) | 123), 106);
    }

    #[test]
    fn sub_539120_slot_and_index_map() {
        assert_eq!(sub_539120_slot(100), Some(0));
        assert_eq!(sub_539120_slot(105), Some(5));
        assert_eq!(sub_539120_slot(106), None);
        assert_eq!(sub_539120_slot(99), None);
        assert_eq!(sub_539120_slot(u16::MAX), None);
        let map = sub_539120_index_map(&[3, -1, 0, 7, 3], 5);
        assert_eq!(map, vec![Some(0), None, None, Some(3), None, None]);
    }

    #[test]
    fn sub_542610_split_and_scales() {
        assert_eq!(sub_542610_split(0), (0, 0));
        assert_eq!(sub_542610_split(1), (0, 1));
        assert_eq!(sub_542610_split(3), (1, 0));
        assert_eq!(sub_542610_split(7), (2, 1));
        assert_eq!(sub_542610_scaled(150, 800), 1200);
        assert_eq!(sub_542610_scaled(50, 20), 10);
        assert_eq!(sub_542610_scaled(75, 20), 15);
        assert_eq!(sub_542610_scaled(33, 800), 263);
        assert_eq!(sub_542610_floor_one(0x3F00_0000), 0x3F80_0000);
        assert_eq!(sub_542610_floor_one(0x3F80_0000), 0x3F80_0000);
        assert_eq!(sub_542610_floor_one(0x4000_0000), 0x4000_0000);
    }

    #[test]
    fn sub_508d70_attach_gates() {
        assert!(sub_508d70_requires_direct(0, false, false));
        assert!(sub_508d70_requires_direct(49, false, false));
        assert!(!sub_508d70_requires_direct(50, false, false));
        assert!(!sub_508d70_requires_direct(49, true, false));
        assert!(sub_508d70_requires_direct(49, true, true));
        assert_eq!(sub_508d70_material_kind(true, true), 2);
        assert_eq!(sub_508d70_material_kind(false, true), 1);
        assert_eq!(sub_508d70_material_kind(false, false), 0);
    }

    #[test]
    fn sub_5121d0_selector_steps() {
        assert_eq!(sub_5121d0_mode_count(1), 2);
        assert_eq!(sub_5121d0_mode_count(0), 1);
        assert_eq!(sub_5121d0_mode_count(7), 1);
        assert_eq!(sub_5121d0_decrement_wrap4(0), 3);
        assert_eq!(sub_5121d0_decrement_wrap4(1), 0);
        assert_eq!(sub_5121d0_decrement_wrap4(3), 2);
        assert_eq!(sub_5121d0_increment_wrap4(0), (1, 0));
        assert_eq!(sub_5121d0_increment_wrap4(2), (3, 0));
        assert_eq!(sub_5121d0_increment_wrap4(3), (0, 1));
    }

    #[test]
    fn sub_464c40_row_selection() {
        assert_eq!(sub_464c40_row_count(5, 5), 10);
        assert_eq!(sub_464c40_last_row(-1, 10), 9);
        assert_eq!(sub_464c40_last_row(0, 10), 0);
        assert_eq!(sub_464c40_last_row(4, 10), 4);
        assert_eq!(sub_464c40_cursor_span(5, -1, 10), -3);
        assert_eq!(sub_464c40_cursor_span(5, 2, 10), 4);
        // Round663 dump-code oracle: v14=2, v15=1 -> total 3; mode 1 with
        // selector -1 uses row 2 (total-1), v29 = 6 - 2 = 4; selector 0
        // gives v29 = 6 and selector 2 gives 4.
        assert_eq!(sub_464c40_row_count(2, 1), 3);
        assert_eq!(sub_464c40_last_row(-1, 3), 2);
        assert_eq!(sub_464c40_last_row(0, 3), 0);
        assert_eq!(sub_464c40_last_row(2, 3), 2);
        assert_eq!(sub_464c40_cursor_span(5, -1, 3), 4);
        assert_eq!(sub_464c40_cursor_span(5, 0, 3), 6);
        assert_eq!(sub_464c40_cursor_span(5, 2, 3), 4);
        // Duplicate pass: labels are the displayed-order column-3 values,
        // ranks the column-0 "Nth" parses (1st=1, 2nd=2, ...).  Oracle:
        // displayed 90,90,85 -> sscanf 1 -> 489310(1,1) (the previous
        // row's rank, NOT the repeated label 90); displayed 90,85,85 ->
        // "2nd" -> 489310(2,2).
        assert_eq!(
            sub_464c40_repeated_labels(&[90, 90, 85], &[1, 2, 3]),
            vec![(1, 1)]
        );
        assert_eq!(
            sub_464c40_repeated_labels(&[90, 85, 85], &[1, 2, 3]),
            vec![(2, 2)]
        );
        assert!(sub_464c40_repeated_labels(&[85, 80, 76], &[1, 2, 3]).is_empty());
        assert_eq!(
            sub_464c40_repeated_labels(&[7, 7, 8, 9, 9], &[1, 2, 3, 4, 5]),
            vec![(1, 1), (4, 4)]
        );
        assert!(sub_464c40_repeated_labels(&[1, 2, 3], &[1, 2, 3]).is_empty());
    }

    #[test]
    fn sub_508000_name_and_placement() {
        assert_eq!(sub_508000_name_len(0), 0);
        assert_eq!(sub_508000_name_len(7), 7);
        assert_eq!(sub_508000_name_len(8), 7);
        assert_eq!(sub_508000_name_len(100), 7);
        assert_eq!(sub_508000_name_len(-1), 0);
        assert_eq!(
            sub_508000_extents(&[(false, 16, 14), (false, 20, 18), (true, 99, 99)]),
            (41, 18)
        );
        assert_eq!(
            sub_508000_extents(&[(false, 40, 50), (false, 40, 50)]),
            (64, 32)
        );
        assert_eq!(sub_508000_place(0, 30, 10), (17, 11));
        assert_eq!(sub_508000_place(1, 70, 40), (64, 0));
        assert_eq!(sub_508000_place(2, 30, 10), (17, 43));
        assert_eq!(sub_508000_place(3, 15, 9), (89, 44));
    }

    #[test]
    fn sub_4cb810_wrap_and_clip() {
        assert_eq!(sub_4cb810_wrap16(0, 0), 0);
        assert_eq!(sub_4cb810_wrap16(15, 0), 15);
        assert_eq!(sub_4cb810_wrap16(15, 1), 0);
        assert_eq!(sub_4cb810_wrap16(10, 7), 1);
        assert!(sub_4cb810_visible(0, 0, 0, 0));
        assert!(!sub_4cb810_visible(1, 1, 1, 1));
        assert!(sub_4cb810_visible(1, 1, 0, 1));
        assert!(sub_4cb810_visible(16, 16, 16, 0));
        assert!(!sub_4cb810_visible(16, 16, 16, 17));
        assert!(!sub_4cb810_swap_sources(8, false));
        assert!(sub_4cb810_swap_sources(8, true));
        assert!(!sub_4cb810_swap_sources(7, true));
    }

    #[test]
    fn sub_467020_layout_values() {
        assert_eq!(SUB_467020_DEFAULTS, [400, 130, 120, 175, -1, -1]);
        assert_eq!(sub_467020_item_y(0, 175), 215);
        assert_eq!(sub_467020_item_y(1, 175), 235);
        assert_eq!(sub_467020_item_y(2, 130), 210);
        assert_eq!(sub_467020_three_quarters(400), 300);
        assert_eq!(sub_467020_three_quarters(4), 3);
        assert_eq!(sub_467020_three_quarters(3), 2);
    }

    #[test]
    fn sub_510e30_mode_dispatch() {
        assert_eq!(sub_510e30_mode(0), 0);
        assert_eq!(sub_510e30_mode(1), 1);
        assert_eq!(sub_510e30_mode(2), 2);
        assert_eq!(sub_510e30_mode(-1), 2);
        assert!(sub_510e30_needs_entry_reset(0, 1));
        assert!(!sub_510e30_needs_entry_reset(0, 2));
        assert!(!sub_510e30_needs_entry_reset(1, 3));
        assert!(sub_510e30_needs_exit_reset(3));
        assert!(!sub_510e30_needs_exit_reset(2));
    }

    #[test]
    fn sub_45b200_collision_scalars() {
        assert_eq!(sub_45b200_pair_flags(1, 2), (0, 0));
        assert_eq!(sub_45b200_pair_flags(0, 2), (0, 2));
        assert_eq!(sub_45b200_pair_flags(3, 0), (3, 0));
        assert_eq!(sub_45b200_pair_flags(0, 0), (0, 0));
        assert_eq!(sub_45b200_inverse_sum(2.0, 3.0), 0.2);
        assert_eq!(sub_45b200_impulse(10.0, 4.0, 2.0, 3.0), (12.0, -18.0));
        let (fa, fb) = sub_45b200_damping(5.0, 10.0, 0.5, 0.25);
        assert_eq!((fa, fb), (0.75, 0.875));
        assert_eq!(sub_45b200_damping(10.0, 5.0, 0.5, 0.25), (1.0, 1.0));
        assert_eq!(sub_45b200_damping(10.0, 10.0, 0.5, 0.25), (1.0, 1.0));
    }

    #[test]
    fn sub_49ee90_wrapped_text_helpers() {
        assert_eq!(sub_49ee90_line_count(0), 1);
        assert_eq!(sub_49ee90_line_count(4), 5);
        assert_eq!(sub_49ee90_extra_height(0, 1.5), 21);
        assert_eq!(sub_49ee90_extra_height(3, 1.5), 84);
        assert!(!sub_49ee90_in_window(0, 2, 3));
        assert!(!sub_49ee90_in_window(2, 2, 3));
        assert!(sub_49ee90_in_window(3, 2, 3));
        assert!(sub_49ee90_in_window(4, 2, 3));
        assert!(!sub_49ee90_in_window(5, 2, 3));
        assert!(sub_49ee90_in_window(0, 2, 0));
        assert!(sub_49ee90_in_window(0, 2, -1));
        assert!(!sub_49ee90_in_window(1, 2, -1));
        assert!(sub_49ee90_exceeds(101, 100));
        assert!(!sub_49ee90_exceeds(100, 100));
    }

    #[test]
    fn sub_4b4e30_bounds_and_inverse_w() {
        let inv = sub_4b4e30_safe_inv(0.0);
        assert_eq!(inv, 65_535.0);
        assert_eq!(sub_4b4e30_safe_inv(2.0), 0.5);
        assert_eq!(sub_4b4e30_safe_inv(-4.0), -0.25);
        let bounds = sub_4b4e30_bounds(&[(10.5, 20.25), (3.2, -4.7), (30.9, 50.1), (-2.0, 7.0)]);
        assert_eq!(bounds, Some([-4, -2, 32, 54]));
        assert_eq!(sub_4b4e30_bounds(&[]), None);
    }

    #[test]
    fn sub_4543d0_clip_interpolation() {
        assert!(sub_4543d0_should_interpolate(1, 0));
        assert!(!sub_4543d0_should_interpolate(1, 1));
        assert!(!sub_4543d0_should_interpolate(0, 0));
        assert!((sub_4543d0_fade(0.25, 10.0, 2.0) - 9.5).abs() < 1e-6);
        assert_eq!(sub_4543d0_fade(1.0, 10.0, 2.0), 2.0);
        assert_eq!(sub_4543d0_fade(2.0, 10.0, 2.0), 2.0);
        let rect = ClipRect {
            left: -100.0,
            right: 100.0,
            top: -50.0,
            bottom: 50.0,
            extra_w: 1.0,
        };
        let clipped =
            sub_4543d0_clip_vertex([101.0, 20.0, 0.0, 0.5], [1.0, 40.0, 0.0, 1.0], 2, &rect);
        let v = clipped.expect("right edge should clip");
        assert!((v[0] - 100.0).abs() < 1e-4);
        assert!((v[3] - 0.505).abs() < 1e-5);
        let low = sub_4543d0_clip_vertex([10.0, -60.0, 0.0, 1.0], [10.0, 40.0, 0.0, 1.0], 8, &rect)
            .expect("top edge should clip");
        assert!((low[1] + 50.0).abs() < 1e-4);
        let invalid =
            sub_4543d0_clip_vertex([101.0, 20.0, 0.0, 2.0], [1.0, 40.0, 0.0, 2.0], 2, &rect);
        assert!(invalid.is_none());
        let inside = sub_4543d0_clip_vertex([10.0, 20.0, 0.0, 0.5], [0.0, 0.0, 0.0, 0.5], 0, &rect);
        assert_eq!(inside, Some([10.0, 20.0, 0.0, 0.5]));
        let neg_w = sub_4543d0_clip_vertex([10.0, 20.0, 0.0, -0.1], [0.0, 0.0, 0.0, 0.5], 0, &rect);
        assert!(neg_w.is_none());
        let extra =
            sub_4543d0_clip_vertex([10.0, 20.0, 0.0, 2.0], [0.0, 0.0, 0.0, 1.0], 0x10, &rect);
        let extra = extra.expect("extra W plane");
        assert_eq!(extra[3], 1.0);
        assert!((extra[0] - 0.0).abs() < 1e-5);
    }

    #[test]
    fn sub_4cb1b0_vector_helpers() {
        assert_eq!(
            sub_4cb1b0_sub3([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]),
            [-3.0, 1.0, 1.0]
        );
        assert_eq!(
            sub_4cb1b0_add3([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]),
            [5.0, 3.0, 5.0]
        );
        assert_eq!(sub_4cb1b0_scale3([1.0, 2.0, 3.0], 0.5), [0.5, 1.0, 1.5]);
    }

    #[test]
    fn sub_508770_loader_gates() {
        assert!(!sub_508770_resource_ready(0, 5));
        assert!(!sub_508770_resource_ready(1, 0));
        assert!(sub_508770_resource_ready(1, 5));
        assert!(!sub_508770_uses_existing(false, 0, true, true));
        assert!(!sub_508770_uses_existing(true, 0, true, false));
        assert!(sub_508770_uses_existing(true, 0, false, true));
        assert!(sub_508770_uses_existing(true, 5, false, true));
        assert!(!sub_508770_uses_existing(true, 2, false, true));
        assert!(sub_508770_uses_existing(true, 2, true, true));
        assert_eq!(sub_508770_unpack_rgba([1, 2, 3, 4]), [1, 2, 3, 4]);
    }
}
