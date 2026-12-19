//! Retail 4.50 function alignment batch 238.
//!
//! Every body here comes from the Hex-Rays listing under
//! `re/decompiled/all/` (indexed by `re/decompiled/index.json`). The address
//! in each doc comment is the original function entry (image base
//! `0x00400000`). Each addressed function is an `untouched`, non-library,
//! non-thunk, `decompiled_ok` row of `docs/data/function_inventory.json`.
//! Numeric assertions use branch constants, fixed-point widths and bit
//! layouts read from those bodies. A row is only `verified` when the tested
//! helper covers the decoded arithmetic or branch table; rows whose driver
//! callbacks or runtime tables remain unmodelled are marked `partial` in the
//! ledger snippet.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// sub_518D10: network command classification and fatal-error gate.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub518d10Class {
    Ignore,
    Poison,
    ResetError,
    Handshake,
    Stats,
}

/// `sub_518D10` @ `0x00518D10`: classifies the 16-bit command id.
///
/// - 0x202 (514): handshake path, looks up a client and calls its vtable +28
/// - 0x203 (515): stats path, stores the id or calls `sub_4F2C20`
/// - 0x201 (513), 0x209 (521), 0x21D (541), 0x2A0 (672): poison the session
///   (set `word_82650E = 1`)
/// - 0x20F (527): clears the session error word
/// - everything else (including 0x206 and 0x204/0x205) is ignored
pub fn sub_518d10_classify(opcode: u16) -> Sub518d10Class {
    if opcode >= 0x206 {
        if opcode == 0x206 {
            Sub518d10Class::Ignore
        } else if opcode < 0x20F {
            if opcode == 0x209 {
                Sub518d10Class::Poison
            } else {
                Sub518d10Class::Ignore
            }
        } else if opcode <= 0x20F {
            Sub518d10Class::ResetError
        } else if opcode < 0x21D || (opcode > 0x21D && opcode != 0x2A0) {
            Sub518d10Class::Ignore
        } else {
            Sub518d10Class::Poison
        }
    } else if opcode < 0x202 {
        if opcode == 0x201 {
            Sub518d10Class::Poison
        } else {
            Sub518d10Class::Ignore
        }
    } else if opcode == 0x202 {
        Sub518d10Class::Handshake
    } else if opcode == 0x203 {
        Sub518d10Class::Stats
    } else {
        Sub518d10Class::Ignore
    }
}

/// `sub_518D10`: the error gate at the entry (`word_82650E != 0`) discards
/// every command, including the reset command.
pub fn sub_518d10_gated_classify(already_poisoned: bool, opcode: u16) -> Sub518d10Class {
    if already_poisoned {
        Sub518d10Class::Ignore
    } else {
        sub_518d10_classify(opcode)
    }
}

// ---------------------------------------------------------------------------
// sub_56D4A0: format selection and clip box.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub56d4a0Converter {
    Eight,
    Sixteen,
    TwentyFour,
    ThirtyTwo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub56d4a0Clip {
    /// `left_clip & !7` (the body rounds the left skip down to a multiple of 8).
    pub left_skip: i32,
    pub top_skip: i32,
    pub width: i32,
    pub height: i32,
    pub trailing: i32,
    pub tail_mask: Option<u8>,
}

/// `sub_56D4A0` @ `0x0056D4A0`: the format byte table accepts exactly
/// 8 (sub_56DAF0), 15/16 (sub_56DB40), 24 (sub_56DB90) and 32 (sub_56DC20).
/// Every other format returns early.
pub fn sub_56d4a0_converter(format: u8) -> Option<Sub56d4a0Converter> {
    match format {
        8 => Some(Sub56d4a0Converter::Eight),
        15 | 16 => Some(Sub56d4a0Converter::Sixteen),
        24 => Some(Sub56d4a0Converter::TwentyFour),
        32 => Some(Sub56d4a0Converter::ThirtyTwo),
        _ => None,
    }
}

/// `sub_56D4A0`: clips `(x, y, w, h)` to bounds `(left, top, right, bottom)`:
/// the left/top skips are the out-of-bounds amounts, width/height are
/// clipped at the right/bottom edge, negative sizes are rejected, and the
/// skip must be strictly below the clipped size. The left skip is then
/// rounded down to a multiple of 8; the trailing count and its mask
/// (`0xFF << (8 - trailing)`) come from that rounded width.
pub fn sub_56d4a0_clip(
    rect: (i32, i32, i32, i32),
    bounds: (i32, i32, i32, i32),
) -> Option<Sub56d4a0Clip> {
    let (x, y, mut width, mut height) = rect;
    let (left, top, right, bottom) = bounds;
    let left_skip_raw = if x < left { left - x } else { 0 };
    let top_skip = if y < top { top - y } else { 0 };
    if x + width > right {
        width = right - x;
    }
    if y + height > bottom {
        height = bottom - y;
    }
    if width < 0 || height < 0 || left_skip_raw >= width || top_skip >= height {
        return None;
    }
    let left_skip = left_skip_raw & !7;
    let remaining = width - left_skip;
    let trailing = remaining & 7;
    let tail_mask = if trailing == 0 {
        None
    } else {
        Some(0xFFu8 << (8 - trailing))
    };
    Some(Sub56d4a0Clip {
        left_skip,
        top_skip,
        width,
        height,
        trailing,
        tail_mask,
    })
}

// ---------------------------------------------------------------------------
// Shared clipping flag model (sub_535B40 / sub_536A40 / sub_537C00 /
// sub_538970 / sub_538CD0 all compute the same five-bit vertex clip mask).
// ---------------------------------------------------------------------------

/// Signed bit-pattern bounds used by the retail vertex clippers
/// (`dword_680F78`, `dword_680F7C`, `dword_680F80`, `dword_680F84`,
/// `dword_680F94`). The body compares the float bit patterns as signed ints
/// after an explicit negative-float test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipBands {
    pub x_low: i32,
    pub x_high: i32,
    pub y_low: i32,
    pub y_high: i32,
    pub z_high: i32,
}

impl ClipBands {
    pub fn from_floats(x_low: f32, x_high: f32, y_low: f32, y_high: f32, z_high: f32) -> Self {
        Self {
            x_low: x_low.to_bits() as i32,
            x_high: x_high.to_bits() as i32,
            y_low: y_low.to_bits() as i32,
            y_high: y_high.to_bits() as i32,
            z_high: z_high.to_bits() as i32,
        }
    }
}

/// Clip flag word written at vertex offset +20. Bit 16 is the "behind/too
/// far z" reject, 8/4 are y low/high, 1/2 are x low/high. The `f32`
/// comparisons are the original `fld/fcom`-style negative checks; the
/// remaining comparisons are the signed-order bit-pattern compares.
pub fn sub_536a40_clip_flag(x: f32, y: f32, z: f32, bands: &ClipBands) -> u8 {
    let xb = x.to_bits() as i32;
    let yb = y.to_bits() as i32;
    let zb = z.to_bits() as i32;
    if z < 0.0 || zb >= bands.z_high {
        return 16;
    }
    let mut flags = 0u8;
    if y < 0.0 || yb < bands.y_low {
        flags = 8;
    } else if yb > bands.y_high {
        flags = 4;
    }
    if x < 0.0 || xb < bands.x_low {
        flags |= 1;
    } else if xb > bands.x_high {
        flags |= 2;
    }
    flags
}

/// A retail screen-space quad: four vertices in the order the clipper
/// fills them (top-left, top-right, bottom-right, bottom-left) and the four
/// resulting clip bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailClipQuad {
    pub vertices: [(f32, f32, f32); 4],
    pub flags: [u8; 4],
    pub color: u32,
}

fn clip_four(vertices: [(f32, f32, f32); 4], bands: &ClipBands) -> [u8; 4] {
    [
        sub_536a40_clip_flag(vertices[0].0, vertices[0].1, vertices[0].2, bands),
        sub_536a40_clip_flag(vertices[1].0, vertices[1].1, vertices[1].2, bands),
        sub_536a40_clip_flag(vertices[2].0, vertices[2].1, vertices[2].2, bands),
        sub_536a40_clip_flag(vertices[3].0, vertices[3].1, vertices[3].2, bands),
    ]
}

/// `sub_535B40` @ `0x00535B40`: four world-space points are projected to the
/// rotated screen rectangle and each receives the clip flag word. The table
/// lookup (`dword_8ACECA`/`dword_8ACED2`) and retail sin/cos calls are not
/// modelled here; the port exposes the clipping half only.
pub fn sub_535b40_clip_flags(points: [(f32, f32, f32); 4], bands: &ClipBands) -> [u8; 4] {
    clip_four(points, bands)
}

/// `sub_536A40` @ `0x00536A40`: solid-colour axis-aligned quad. The body
/// sets the four vertex coordinates from `(x, y)`, `(x + width, y)`,
/// `(x + width, y + height)`, `(x, y + height)` and then evaluates the
/// shared clip flags. `sub_454E60` (the actual emit) is external.
pub fn sub_536a40_quad(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    z: f32,
    color: u32,
    bands: &ClipBands,
) -> RetailClipQuad {
    let x1 = x + width;
    let y1 = y + height;
    let vertices = [(x, y, z), (x1, y, z), (x1, y1, z), (x, y1, z)];
    RetailClipQuad {
        vertices,
        flags: clip_four(vertices, bands),
        color,
    }
}

/// `sub_537C00` @ `0x00537C00`: textured quad with direct corner
/// coordinates `(x0, y0)`, `(x1, y0)`, `(x1, y1)`, `(x0, y1)`. The
/// texture-table pick (`dword_8ACED2`) and `sub_469170` state binding are
/// left to the caller.
pub fn sub_537c00_quad(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    z: f32,
    a6: u32,
    a7: u32,
    bands: &ClipBands,
) -> RetailClipQuad {
    let vertices = [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)];
    RetailClipQuad {
        vertices,
        flags: clip_four(vertices, bands),
        color: a6 ^ a7,
    }
}

/// `sub_538970` @ `0x00538970`: scale four arbitrary corner pairs by the
/// viewport width/height and the two double scale factors. The body stores
/// each coordinate as
/// `((double)value * viewport * scale) as f32`; the template copy and state
/// calls are external.
pub fn sub_538970_scaled_vertices(
    viewport_width: i32,
    viewport_height: i32,
    scale_x: f64,
    scale_y: f64,
    inputs: [(f32, f32); 4],
) -> [(f32, f32); 4] {
    let sx = viewport_width as f64 * scale_x;
    let sy = viewport_height as f64 * scale_y;
    let mut out = [(0.0f32, 0.0f32); 4];
    for (slot, (x, y)) in out.iter_mut().zip(inputs) {
        slot.0 = (x as f64 * sx) as f32;
        slot.1 = (y as f64 * sy) as f32;
    }
    out
}

/// `sub_538CD0` @ `0x00538CD0`: same scale-and-store shape for four corner
/// pairs passed in the scrambled stack order `(a1,a2)`, `(a4,a3)`,
/// `(a5,a6)`, `(a7,a8)`.
pub fn sub_538cd0_scaled_vertices(
    viewport_width: i32,
    viewport_height: i32,
    scale_x: f64,
    scale_y: f64,
    inputs: [(f32, f32); 4],
) -> [(f32, f32); 4] {
    let sx = viewport_width as f64 * scale_x;
    let sy = viewport_height as f64 * scale_y;
    let mut out = [(0.0f32, 0.0f32); 4];
    for (slot, (x, y)) in out.iter_mut().zip(inputs) {
        slot.0 = (x as f64 * sx) as f32;
        slot.1 = (y as f64 * sy) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// sub_50C580: per-object light coverage accumulation.
// ---------------------------------------------------------------------------

/// `sub_50C580` @ `0x0050C580`: the per-hit weight is
/// `1.0 - distance / range` in f64. The caller sums `channel * weight` into
/// three integer accumulators and counts hits.
pub fn sub_50c580_weight(distance: f32, range: f32) -> f64 {
    1.0 - distance as f64 / range as f64
}

/// `sub_50C580` @ `0x0050C580`: after all lights, the body divides each
/// channel sum by the hit count (C truncating integer division), adds the
/// base colour channel and saturates to 0..=255 (the `-1` byte path is
/// 255). Alpha is forced to `0xFF`; with no hits the argument is returned
/// unchanged.
pub fn sub_50c580_blend(base_argb: u32, channel_sums: [i32; 3], hits: u32) -> u32 {
    if hits == 0 {
        return base_argb;
    }
    let hits = hits as i32;
    let add_r = channel_sums[0] / hits;
    let add_g = channel_sums[1] / hits;
    let add_b = channel_sums[2] / hits;
    let sat = |v: i32| -> u32 { v.clamp(0, 255) as u32 };
    let r = sat(((base_argb >> 16) & 0xFF) as i32 + add_r);
    let g = sat(((base_argb >> 8) & 0xFF) as i32 + add_g);
    let b = sat((base_argb & 0xFF) as i32 + add_b);
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

// ---------------------------------------------------------------------------
// sub_524CB0: status word bit packing and clamped score offset.
// ---------------------------------------------------------------------------

/// Inputs read by `sub_524CB0` for the packed status word at +31 and the
/// score word at +29. Offsets in the names are the original struct offsets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sub524cb0Input {
    pub flag_1110: u8,
    pub counter_2568: i32,
    pub word_1524: u16,
    pub byte_1105: u8,
    pub dword_1296: u32,
    pub dword_1300: u32,
    pub byte_1107: u8,
    pub dword_1136: u32,
    pub word_420: u16,
    pub dword_508: i32,
    pub dword_512: i32,
    pub word_248: u16,
}

/// Output of the two scalar sections of `sub_524CB0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub524cb0Output {
    pub packed: u16,
    pub diff: i32,
    pub score: u16,
}

/// `sub_524CB0` @ `0x00524CB0`: packs bits 0..12 into the word at +31:
/// bit0 = flag1104 bit0, bit1 = counter2568 >= 64, bits2..3 = word1524 & 3,
/// bit4 = byte1105 != 0, bit5 = dword1296 > 0x3DCCCCCD, bit6 = dword1300 >
/// 0x3DCCCCCD, bits7..10 = byte1107 & 0xF, bit11 = dword1136 != 0,
/// bit12 = word420 != 0. It then clamps `dword508 - dword512` to -10..=10
/// and stores `(u16)(speed_table * diff) + offset` at +29, where offset is
/// `speed_table - word248` when `reverse` is set and `word248` otherwise.
pub fn sub_524cb0_status(
    input: &Sub524cb0Input,
    speed_table: i32,
    reverse: bool,
) -> Sub524cb0Output {
    let mut packed = 0u16;
    if input.flag_1110 & 1 != 0 {
        packed |= 1 << 0;
    }
    if input.counter_2568 >= 64 {
        packed |= 1 << 1;
    }
    packed |= ((input.word_1524 & 3) as u16) << 2;
    if input.byte_1105 != 0 {
        packed |= 1 << 4;
    }
    if input.dword_1296 > 1_036_831_949 {
        packed |= 1 << 5;
    }
    if input.dword_1300 > 1_036_831_949 {
        packed |= 1 << 6;
    }
    packed |= ((input.byte_1107 & 0xF) as u16) << 7;
    if input.dword_1136 != 0 {
        packed |= 1 << 11;
    }
    if input.word_420 != 0 {
        packed |= 1 << 12;
    }
    let diff = (input.dword_508 - input.dword_512).clamp(-10, 10);
    let offset = if reverse {
        speed_table - input.word_248 as i32
    } else {
        input.word_248 as i32
    };
    let score = speed_table.wrapping_mul(diff).wrapping_add(offset) as u16;
    Sub524cb0Output {
        packed,
        diff,
        score,
    }
}

// ---------------------------------------------------------------------------
// sub_5517B0 / sub_54F940 / sub_54FC20: format, pitch and mode setup.
// ---------------------------------------------------------------------------

/// Result of the pure size validation and pitch computation in
/// `sub_5517B0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PitchInfo {
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
    pub pitch_bytes: u32,
}

/// `sub_5517B0` @ `0x005517B0`: zero depth selects the default from
/// `dword_5C3930`; a zero default becomes 8 and depth 15 becomes 16; the
/// accepted limits are width <= 0x4000 and height <= 0x2000. The aligned row
/// size is `rounded = (bpp * width + 7) & !7` and the pitch stored in
/// `v11[10]` is `(bpp * (rounded / bpp)) >> 3`.
pub fn sub_5517b0_pitch(
    width: u32,
    height: u32,
    requested_depth: u32,
    default_depth: u32,
) -> Option<PitchInfo> {
    let mut depth = requested_depth;
    if depth == 0 {
        depth = default_depth;
    }
    if depth == 0 {
        depth = 8;
    } else if depth == 15 {
        depth = 16;
    }
    if width > 0x4000 || height > 0x2000 {
        return None;
    }
    let rounded = bpp_mul(depth, width).wrapping_add(7) & !7;
    let pitch_bytes = depth.wrapping_mul(rounded / depth) >> 3;
    Some(PitchInfo {
        width,
        height,
        bpp: depth,
        pitch_bytes,
    })
}

fn bpp_mul(depth: u32, width: u32) -> u32 {
    depth.wrapping_mul(width)
}

/// `sub_54F940` @ `0x0054F940`: video-capability bytes are folded into the
/// feature dword `dword_5C4374`. `v10..v15` are the capability bytes at the
/// fixed offsets read by the body (364-byte DD caps block).
///
/// - `if v13 & 8` -> byte0 bit3 (8)
/// - `if v12 & 8` -> byte1 bit3 (0x800)
/// - `if (v10 & 1)==0 || (v10 & 2)==0`: set byte0 bit5 (0x20); then
///   `v10&0x40` -> 0x40, `v13&4` -> 0x80, `v11&2` -> byte1 bit0 (0x100),
///   `v13` sign bit -> byte1 bit2 (0x400)
/// - `if v13&1 && v14&2` -> byte1 bit1 (0x200)
/// - `if v15&0x10` -> byte0 bit4 (0x10)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sub54f940Caps {
    pub v10: u8,
    pub v11: u8,
    pub v12: u8,
    pub v13: u8,
    pub v14: u8,
    pub v15: u8,
}

pub fn sub_54f940_feature_flags(c: &Sub54f940Caps) -> u32 {
    let mut flags = 0u32;
    if c.v13 & 8 != 0 {
        flags |= 0x08;
    }
    if c.v12 & 8 != 0 {
        flags |= 0x0800;
    }
    if (c.v10 & 1) == 0 || (c.v10 & 2) == 0 {
        flags |= 0x20;
        if c.v10 & 0x40 != 0 {
            flags |= 0x40;
        }
        if c.v13 & 4 != 0 {
            flags |= 0x80;
        }
        if c.v11 & 2 != 0 {
            flags |= 0x100;
        }
        if c.v13 & 0x80 != 0 {
            flags |= 0x400;
        }
    }
    if c.v13 & 1 != 0 && c.v14 & 2 != 0 {
        flags |= 0x200;
    }
    if c.v15 & 0x10 != 0 {
        flags |= 0x10;
    }
    flags
}

/// `sub_54FC20` @ `0x0054FC20`: requested cooperative level is 8 normally,
/// 17 for windowed, or 81 when the DirectDraw flag is set. After the mode
/// enumeration the display mode count is clamped to at least 16 and the
/// mode table occupies `20 * count` bytes; the fixed mode caps are 768 and
/// 256.
pub fn sub_54fc20_cooperative_level(windowed: bool, flag_4378: bool) -> u32 {
    if windowed {
        if flag_4378 {
            81
        } else {
            17
        }
    } else {
        8
    }
}

/// `sub_54FC20`: mode count used for allocation (`max(16, enumerated)`).
pub fn sub_54fc20_mode_count(enumerated: u32) -> u32 {
    enumerated.max(16)
}

// ---------------------------------------------------------------------------
// sub_50ED00: lightmap/fade byte selection and timer fold.
// ---------------------------------------------------------------------------

/// `sub_50ED00` @ `0x0050ED00`: when both counters are non-zero, the fade
/// is `v7 = 1.0 - current / total` in f64; the two bytes become
/// `(int)(v7 * fade_max)` and `(int)(63.0 * v7)`.
pub fn sub_50ed00_fade(current: i32, total: i32, fade_max: f32) -> Option<(i32, i32)> {
    if current == 0 || total == 0 {
        return None;
    }
    let v7 = 1.0 - current as f64 / total as f64;
    Some(((v7 * fade_max as f64) as i32, (63.0f64 * v7) as i32))
}

/// `sub_50ED00`: the switch on `*(v5+2308)` only accepts 0..=3 directly;
/// every other value returns without updating.
pub fn sub_50ed00_direct_choice(selector: i32) -> Option<u8> {
    match selector {
        0..=3 => Some(selector as u8),
        _ => None,
    }
}

/// `sub_50ED00`: timer wrap tracking: if `now != last_seen` the miss counter
/// at +2324 increments and last_seen is refreshed. The early-out condition
/// after that is `(counter & 1) == 0 || dword_853B24 != 0`.
pub fn sub_50ed00_timer_fold(
    miss_counter: &mut u32,
    last_seen: &mut i32,
    now: i32,
    gate: bool,
) -> bool {
    if now != *last_seen {
        *miss_counter = miss_counter.wrapping_add(1);
    }
    *last_seen = now;
    (*miss_counter & 1) != 0 && !gate
}

// ---------------------------------------------------------------------------
// sub_5408E0: display brightness threshold and menu allocation layout.
// ---------------------------------------------------------------------------

/// `sub_5408E0` @ `0x005408E0`: both brightness globals become 255 when the
/// progress value is at least 5, and also when either room/progress flag is
/// zero; otherwise they become 125.
pub fn sub_5408e0_brightness(progress: i32, room_zero: bool) -> u8 {
    if progress >= 5 || progress == 0 || room_zero {
        255
    } else {
        125
    }
}

/// `sub_5408E0`: resource allocation layout when `progress == 0 ||
/// room_zero`: 112-byte block + 5/5/260/260 byte string buffers.
pub const SUB_5408E0_SIZES: [usize; 5] = [112, 5, 5, 260, 260];

// ---------------------------------------------------------------------------
// sub_53C6A0: pending queue colors and admission guards.
// ---------------------------------------------------------------------------

/// `sub_53C6A0` @ `0x0053C6A0`: the guard returns 1 when the pending count at
/// index 61 is at least 8; with 61 empty it compares the pending file id at
/// 59 against `a1_word`; with both empty it compares slot 58 against `a2`.
pub fn sub_53c6a0_reject(
    pending61: i32,
    pending59: i32,
    pending58: i32,
    a1_word: i32,
    a2: i32,
) -> bool {
    if pending61 != 0 {
        pending61 >= 8
    } else if pending59 != 0 {
        pending59 != a1_word
    } else {
        pending58 != a2
    }
}

/// `sub_53C6A0`: chosen text colour. An active slot with option bit 0 uses
/// 0xFF908080; an inactive slot with a matching last id (or any active
/// slot) uses white; otherwise 0xFF28E8E7 is mapped to 0xFF73CC7F.
pub fn sub_53c6a0_color(active: bool, option_bit0: bool, last_id: i32, a2: i32) -> i32 {
    let mut v6;
    if active && option_bit0 {
        v6 = -7_307_136;
    } else if last_id == a2 || active {
        v6 = -1;
    } else {
        v6 = -14_109_481;
    }
    if v6 == -14_109_481 {
        -9_189_121
    } else {
        v6
    }
}

// ---------------------------------------------------------------------------
// sub_56C0D0: script VM operator byte dispatch.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub56c0d0Op {
    Comma,
    Dollar,
    Paren,
    Minus,
    Dot,
    Star,
    Quote,
    Hash,
    Other,
}

/// `sub_56C0D0` @ `0x0056C0D0`: the first byte of the command record selects
/// the evaluator. A comma returns `record + 16` directly, `$` runs the
/// variable formatter, `)` and `#` share the BBCode-ish path, `-` the
/// negative form, `.` a fixed formatter, `*` copies the remainder, `"` a
/// quoted string, and every other byte copies the original command.
pub fn sub_56c0d0_opcode(byte: u8) -> Sub56c0d0Op {
    match byte {
        b',' => Sub56c0d0Op::Comma,
        b'$' => Sub56c0d0Op::Dollar,
        b')' => Sub56c0d0Op::Paren,
        b'-' => Sub56c0d0Op::Minus,
        b'.' => Sub56c0d0Op::Dot,
        b'*' => Sub56c0d0Op::Star,
        b'"' => Sub56c0d0Op::Quote,
        b'#' => Sub56c0d0Op::Hash,
        _ => Sub56c0d0Op::Other,
    }
}

// ---------------------------------------------------------------------------
// sub_5348B0: compressed texture payload descriptor.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureBlockSpec {
    pub kind: u8,
    pub byte_len: usize,
}

/// `sub_5348B0` @ `0x005348B0`: the first byte of the payload must be at
/// least 0x78. A value of 0x7E selects kind 1 (otherwise kind 0). The block
/// allocated by `sub_545990` is `4 * side * side + 20` bytes and the colour
/// payload starts at block + 16.
pub fn sub_5348b0_block_spec(first_byte: u8, side: u32) -> Option<TextureBlockSpec> {
    if first_byte < 0x78 {
        return None;
    }
    let kind = u8::from(first_byte == 0x7E);
    let byte_len = 4usize
        .checked_mul(side as usize)?
        .checked_mul(side as usize)?
        .checked_add(20)?;
    Some(TextureBlockSpec { kind, byte_len })
}

// ---------------------------------------------------------------------------
// sub_51C550: session mode state transitions.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub51c550Action {
    None,
    Setup,
    Clear,
}

/// `sub_51C550` @ `0x0051C550`: no action until either session flag is set.
/// With `dword_7C4BEC > 1` the body clears `dword_853B40` and
/// `dword_853B20`; with `dword_7C4BEC <= 1` it sets up the session only when
/// `dword_7C4BE4 == 0`.
pub fn sub_51c550_action(
    active_a: bool,
    active_b: bool,
    mode: i32,
    sub_mode: i32,
) -> Sub51c550Action {
    if !(active_a || active_b) {
        return Sub51c550Action::None;
    }
    if mode > 1 {
        Sub51c550Action::Clear
    } else if sub_mode == 0 {
        Sub51c550Action::Setup
    } else {
        Sub51c550Action::None
    }
}

// ---------------------------------------------------------------------------
// sub_5569C0: fixed-point mixer volume table.
// ---------------------------------------------------------------------------

/// `sub_5569C0` @ `0x005569C0`: two 16-bit words at `a1` and `a1+2` are
/// packed as `(low << 16) | high` into `dword_9EC2EC`. The table entries are
/// built by a 32x32->64 multiply shifted right by 16; channel 0 uses a
/// shift of 15 on the table value and channels 1..=63 use 12.
pub fn sub_5569c0_pack_words(low: u16, high: u16) -> u32 {
    (low as u32) | ((high as u32) << 16)
}

pub fn sub_5569c0_fixed_volume(coefficient: u32, scale: u32, table: u32, value_shift: u32) -> u32 {
    let scaled = scale.wrapping_mul(table) << value_shift;
    ((coefficient as u64 * scaled as u64) >> 16) as u32
}

// ---------------------------------------------------------------------------
// sub_514180: setup loop exit classification.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub514180Exit {
    Running,
    NormalExit,
    ErrorExit,
}

/// `sub_514180` @ `0x00514180`: the loop leaves success when
/// `dword_853568 == -17` (returns 1), otherwise any
/// non-zero exit flag returns 0; zero keeps waiting.
pub fn sub_514180_exit(exit_flag: i32) -> Sub514180Exit {
    match exit_flag {
        0 => Sub514180Exit::Running,
        -17 => Sub514180Exit::NormalExit,
        _ => Sub514180Exit::ErrorExit,
    }
}

// ---------------------------------------------------------------------------
// sub_548380: allocation table probe.
// ---------------------------------------------------------------------------

/// `sub_548380` @ `0x00548380`: disabled store returns -10, a busy helper
/// returns -8, an exhausted table with no free slot returns -9. Otherwise
/// the first entry whose +20 dword is zero is returned by index; the caller
/// writes the handle and writes the index through `a1`.
pub fn sub_548380_probe(
    enabled: bool,
    busy: bool,
    entries: &[u32],
    count: usize,
) -> Result<usize, i32> {
    if !enabled {
        return Err(-10);
    }
    if busy {
        return Err(-8);
    }
    for (index, entry) in entries.iter().enumerate().take(count) {
        if *entry == 0 {
            return Ok(index);
        }
    }
    Err(-9)
}

// ---------------------------------------------------------------------------
// sub_553700: dynamic text command buffer growth.
// ---------------------------------------------------------------------------

/// `sub_553700` @ `0x00553700`: a command needs `4 * strlen` bytes. When
/// that exceeds the current buffer capacity, the buffer is grown to at
/// least double the existing capacity (never shrinking below the request).
pub fn sub_553700_growth(text_len: usize, capacity: usize) -> (usize, usize) {
    let required = text_len.saturating_mul(4);
    if required <= capacity {
        (required, capacity)
    } else {
        (required, required.max(capacity.saturating_mul(2)))
    }
}

// ---------------------------------------------------------------------------
// sub_546680: worker-thread start record.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadSpawnRecord {
    pub handle: u32,
    pub stack_size: u32,
    pub argument: u32,
    pub reserved: u32,
    pub thread_id: u32,
}

/// `sub_546680` @ `0x00546680`: when `CreateThread` succeeds the control
/// block receives handle at +0, stack size at +4, caller argument at +8,
/// zero at +12 and the thread id at +16. A null handle leaves the record
/// untouched.
pub fn sub_546680_fill_record(
    handle: u32,
    stack_size: u32,
    argument: u32,
    thread_id: u32,
) -> Option<ThreadSpawnRecord> {
    if handle == 0 {
        return None;
    }
    Some(ThreadSpawnRecord {
        handle,
        stack_size,
        argument,
        reserved: 0,
        thread_id,
    })
}

// ---------------------------------------------------------------------------
// sub_561808: Q16-like binary fraction rendered as decimal text with carry.
// ---------------------------------------------------------------------------

/// `sub_561808` @ `0x00561808`: a fractional digit count of -1 becomes 4.
pub fn sub_561808_prepare_digits(field: i32) -> usize {
    if field == -1 {
        4
    } else {
        field.max(0) as usize
    }
}

/// `sub_561808`: fractional decimal text. Starting with the 16-bit binary
/// fraction, each step multiplies by 10 and emits the carry bits (shifted
/// right by 16) as the next ASCII digit. If the remaining fraction has bit
/// 15 set, the last digit is rounded by decimal carry propagation (9 -> 0,
/// possibly overflowing into a `carry = true` return).
pub fn sub_561808_fraction_digits(fraction: u16, digits: usize) -> (bool, String) {
    let mut remainder = fraction;
    let mut out = Vec::with_capacity(digits);
    for _ in 0..digits {
        let scaled = (remainder as u32) * 10;
        let digit = ((scaled >> 16) & 0xFF) as u8;
        out.push(b'0' + digit);
        remainder = scaled as u16;
    }
    if remainder & 0x8000 == 0 || out.is_empty() {
        return (false, String::from_utf8(out).unwrap_or_default());
    }
    let mut index = out.len();
    loop {
        if index == 0 {
            return (true, "0".repeat(digits));
        }
        index -= 1;
        if out[index] != b'9' {
            out[index] += 1;
            return (false, String::from_utf8(out).unwrap_or_default());
        }
        out[index] = b'0';
    }
}

// ---------------------------------------------------------------------------
// sub_525C70: AI pace / rubber-band target.
// ---------------------------------------------------------------------------

/// `sub_525C70` @ `0x00525C70`: flag bit 0 together with state 3 returns 0
/// before any pace lookup.
pub fn sub_525c70_early_skip(flags: u32, state684: i32) -> bool {
    flags & 1 != 0 && state684 == 3
}

/// `sub_525C70`: the target starts at the first-place racer's gap (or 0).
/// A zero `field244` forces 896. With `a3 != 0`, a sub-64 target is lifted
/// to 64, or replaced by 10 + (random & 1) when the racer is first. Above
/// 768 the target is left unchanged and the random slot 29/30 is used by
/// subsequent audio/state code.
pub fn sub_525c70_target(
    first_place_gap: Option<i32>,
    field244: u32,
    a3: u32,
    rank_is_first: bool,
    random_bit: u32,
) -> i32 {
    let mut target = first_place_gap.unwrap_or(0);
    if field244 == 0 {
        target = 896;
    }
    if a3 != 0 && target < 64 {
        if rank_is_first {
            target = 10 + (random_bit & 1) as i32;
        } else {
            target = 64;
        }
    }
    target
}

/// `sub_525C70`: the non-early branch converts 64..=768 into the 16-base
/// tone index `(target >> 6) + 16`; above 768 the 29/30 random pair is used
/// instead.
pub fn sub_525c70_tone_index(target: i32) -> Option<u32> {
    if (64..=768).contains(&target) {
        Some(((target as u32) >> 6) + 16)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_579A80: RIFF-style audio chunk state machine.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub579a80Chunk {
    OffsetBase,
    SizePointer,
    OutputHandlePointer,
    Field133,
    BitsPerSample,
    Channels,
    SampleRate,
    FormatTag,
    Field134,
    Field135,
    FormatBlock,
    Stop,
    Other,
}

/// `sub_579A80` @ `0x00579A80`: decimal ids are 136 -> offset base, 138 ->
/// size pointer, 147 -> handle pointer, 133 -> field, 129 -> bits, 130 ->
/// channels, 132 -> rate, 131 -> format tag, 134/135 -> fields, 146 -> format
/// block, 254 -> stop, anything else is ignored.
pub fn sub_579a80_chunk(kind: u16) -> Sub579a80Chunk {
    match kind {
        136 => Sub579a80Chunk::OffsetBase,
        138 => Sub579a80Chunk::SizePointer,
        147 => Sub579a80Chunk::OutputHandlePointer,
        133 => Sub579a80Chunk::Field133,
        129 => Sub579a80Chunk::BitsPerSample,
        130 => Sub579a80Chunk::Channels,
        132 => Sub579a80Chunk::SampleRate,
        131 => Sub579a80Chunk::FormatTag,
        134 => Sub579a80Chunk::Field134,
        135 => Sub579a80Chunk::Field135,
        146 => Sub579a80Chunk::FormatBlock,
        254 => Sub579a80Chunk::Stop,
        _ => Sub579a80Chunk::Other,
    }
}

/// `sub_579A80`: only `block == 2` attempts setup. Tag 7 becomes format 3,
/// tag 9 becomes 4; tag 0 maps 16-bit input to format 0 and 8-bit input to
/// format 2. Every other combination leaves the selection unset.
pub fn sub_579a80_audio_format(block: i32, tag: i32, bits: i32) -> Option<u32> {
    if block != 2 {
        return None;
    }
    match tag {
        7 => Some(3),
        9 => Some(4),
        0 if bits == 16 => Some(0),
        0 if bits == 8 => Some(2),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// sub_5259B0: checkered flag voice / alpha selection.
// ---------------------------------------------------------------------------

/// `sub_5259B0` @ `0x005259B0`: slot 0 uses base 32 with span 8, slot 1
/// uses base 48 with span 7, slot 2 uses base 40 with span 1, and every
/// other slot uses 32/8. The alpha is `127 * (5625 - a3) / 5625`.
pub fn sub_5259b0_voice_params(slot: u32) -> (i32, i32) {
    match slot {
        1 => (48, 7),
        2 => (40, 1),
        _ => (32, 8),
    }
}

pub fn sub_5259b0_alpha(a3: i32) -> i32 {
    127 * (5625 - a3) / 5625
}

/// `sub_5259B0`: when `normalize` is set the voices 48, 50 and 54 collapse
/// to 49. A candidate equal to the previous voice is redrawn (the body
/// loops until it differs, unless the span is 1). The redraw path does not
/// apply the 48/50/54 collapse.
pub fn sub_5259b0_choose_voice(
    first_random: u32,
    retry_random: u32,
    base: i32,
    span: i32,
    previous: i32,
    normalize: bool,
) -> i32 {
    let mut voice = (first_random % span as u32) as i32 + base;
    if normalize && matches!(voice, 48 | 50 | 54) {
        voice = 49;
    }
    if span != 1 && voice == previous {
        voice = (retry_random % span as u32) as i32 + base;
    }
    voice
}

// ---------------------------------------------------------------------------
// sub_53D190: telemetry snapshot packing.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryView {
    /// Bit 0 online/active, bit 1..2 mode flags; upper bits are opaque.
    pub flags: u8,
    pub depth: u16,
    /// Packed colour bytes corresponding to offsets +31..+34.
    pub color: [u8; 4],
    pub stamp_a: u32,
    pub stamp_b: u32,
}

/// Inputs for the packing done by `sub_53D190`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sub53d190Input {
    /// Low bit of `word_82650C`, stored as flag bit 4.
    pub word_82650c: u16,
    /// Low bit of `dword_852EDC`, stored as flag bit 0.
    pub dword_852edc: u32,
    /// Low bit of `dword_852EE0`, stored as flag bit 1.
    pub dword_852ee0: u32,
    /// Low bit of `dword_7C4B48`, stored as flag bit 2.
    pub dword_7c4b48: u32,
    /// Bit 4 of the state block at +888, stored as flag bit 3.
    pub block_flags_888: u32,
    pub word_852ee4: u16,
    pub dword_7c4b50: u32,
    pub dword_852954: u32,
    pub dword_852958: u32,
}

/// `sub_53D190` @ `0x0053D190`: rewrites bits 0..4 of the stored flag byte
/// (leaving bits 5..7 intact), copies depth word, the packed colour bytes
/// (little-endian dword), and the two stamp dwords.
pub fn sub_53d190_build(existing_flags: u8, input: &Sub53d190Input) -> TelemetryView {
    let mut flags = existing_flags & 0xE0;
    flags |= (input.dword_852edc & 1) as u8;
    flags |= ((input.dword_852ee0 & 1) as u8) << 1;
    flags |= ((input.dword_7c4b48 & 1) as u8) << 2;
    flags |= u8::from(input.block_flags_888 & 0x10 != 0) << 3;
    flags |= ((input.word_82650c & 1) as u8) << 4;
    TelemetryView {
        flags,
        depth: input.word_852ee4,
        color: input.dword_7c4b50.to_le_bytes(),
        stamp_a: input.dword_852954,
        stamp_b: input.dword_852958,
    }
}

// ---------------------------------------------------------------------------
// sub_541530 / sub_541690: two-route menu build plans.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuBuildPlan {
    pub mode: u32,
    pub start: i32,
}

pub const SUB_541530_ALLOC_SIZES: [usize; 5] = [112, 5, 5, 260, 260];

/// `sub_541530` @ `0x00541530`: only `a2 == 9` with `*(a1+92) != 0` builds
/// anything. It allocates the 112-byte block plus 5/5/260/260 buffers and
/// calls the builder with mode 2 and start offset 0, then frees everything.
pub fn sub_541530_plan(a2: u32, field92: u32) -> Option<MenuBuildPlan> {
    if a2 == 9 && field92 != 0 {
        Some(MenuBuildPlan { mode: 2, start: 0 })
    } else {
        None
    }
}

/// `sub_541690` @ `0x00541690`: the same guard and allocation layout, but
/// the builder receives mode 3 and start `*(a1+228) - 5`.
pub fn sub_541690_plan(a2: u32, field92: u32, field228: i32) -> Option<MenuBuildPlan> {
    if a2 == 9 && field92 != 0 {
        Some(MenuBuildPlan {
            mode: 3,
            start: field228.wrapping_sub(5),
        })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_5719B0: net-server structure sizing.
// ---------------------------------------------------------------------------

/// `sub_5719B0` @ `0x005719B0`: config field +2 reads `a2[12]`; zero turns
/// into 32. The allocation is `100 * (count - 2) + 236` bytes. The block
/// header copies 0x34 bytes of config, clears +8/+80, stores the socket at
/// +76, copies 5 dwords from a1+56..+72 into a1+36..+52 and copies an
/// optional 16-byte name at block+60.
pub fn sub_5719b0_netbuf_size(config: &mut u32) -> u32 {
    if *config == 0 {
        *config = 32;
    }
    100i32.wrapping_mul(*config as i32 - 2).wrapping_add(236) as u32
}

// ---------------------------------------------------------------------------
// sub_53D300: telemetry message opcode dispatch.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub53d300Action {
    None,
    CopyState,
    Notify,
    StateSync,
}

/// `sub_53D300` @ `0x0053D300`: opcode 0 copies the 120-byte state block
/// and forwards to `sub_53C910`; opcode 1 notifies (and restores via
/// `sub_53CA20`) when `dword_852960 == a2[0]`; opcode 2 refreshes the
/// telemetry snapshot state only when the ids match and then calls
/// `sub_53C960`; any other opcode does nothing.
pub fn sub_53d300_action(opcode: u32) -> Sub53d300Action {
    match opcode {
        0 => Sub53d300Action::CopyState,
        1 => Sub53d300Action::Notify,
        2 => Sub53d300Action::StateSync,
        _ => Sub53d300Action::None,
    }
}

// ---------------------------------------------------------------------------
// sub_514E50 / sub_5158D0 / sub_514340: lobby menu setup constants.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub514e50Config {
    pub buffer_bytes: usize,
    pub mode: u32,
    pub sub_mode: u32,
}

/// `sub_514E50` @ `0x00514E50`: after binding Escape/Join/ShiftMe/LobbyList
/// callbacks the body allocates 4500 bytes, sets `dword_7C4BEC = 4` and
/// `dword_826518 = 3`.
pub fn sub_514e50_constants() -> Sub514e50Config {
    Sub514e50Config {
        buffer_bytes: 4500,
        mode: 4,
        sub_mode: 3,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub5158d0Action {
    None,
    AskJoin,
    Join,
}

/// `sub_5158D0` @ `0x005158D0`: after room selection, a non-empty room name
/// with state byte 1 chooses `sub_515A70` when variant is 1, otherwise it
/// clears `byte_853250` and calls `sub_5163F0`.
pub fn sub_5158d0_action(room_name_nonempty: bool, state: u8, variant: u16) -> Sub5158d0Action {
    if !room_name_nonempty || state != 1 {
        Sub5158d0Action::None
    } else if variant == 1 {
        Sub5158d0Action::AskJoin
    } else {
        Sub5158d0Action::Join
    }
}

/// `sub_514340` @ `0x00514340`: the delete-confirm callback chooses prompt
/// mode 2 when the record byte at +158 is non-zero and 3 otherwise.
pub fn sub_514340_delete_mode(record_byte_158: u8) -> u32 {
    if record_byte_158 != 0 {
        2
    } else {
        3
    }
}

// ---------------------------------------------------------------------------
// sub_567440 / sub_567610: buffered file read/write validation and clamps.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferedFileSlot {
    pub active: bool,
    pub chunk_size: u32,
    pub offset: u32,
    pub limit: u32,
    pub buffered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferedReadPlan {
    pub slot_index: u32,
    pub want: u32,
    pub chunk_cap: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferedWritePlan {
    pub slot_index: u32,
    pub want: u32,
    pub chunk_cap: u32,
}

fn buffered_slot_index(
    handle: i32,
    table_present: bool,
    slot_count: u32,
    slot: &BufferedFileSlot,
) -> Result<u32, u32> {
    if !table_present {
        return Err(0);
    }
    if handle >= 0 {
        return Err(0);
    }
    let index = !handle as u32;
    if index >= slot_count {
        return Err(0);
    }
    if !slot.active {
        return Err(0);
    }
    Ok(index)
}

/// `sub_567440` @ `0x00567440`: a read is rejected (0) unless the table is
/// present, `a1` is negative, `~a1` is below the slot count and the slot's
/// active byte is set. The entry cursor at +24 is clamped to the +28 limit,
/// then the caller's count is clamped to `limit - cursor`; the first chunk
/// is capped by the +12 chunk size.
pub fn sub_567440_plan_read(
    handle: i32,
    table_present: bool,
    slot_count: u32,
    slot: &BufferedFileSlot,
    want: u32,
) -> Result<BufferedReadPlan, u32> {
    let index = buffered_slot_index(handle, table_present, slot_count, slot)?;
    let offset = slot.offset.min(slot.limit);
    let want = if offset.saturating_add(want) > slot.limit {
        slot.limit.saturating_sub(offset)
    } else {
        want
    };
    Ok(BufferedReadPlan {
        slot_index: index,
        want,
        chunk_cap: slot.chunk_size,
    })
}

/// `sub_567610` @ `0x00567610`: write validation matches the read path.
/// When the slot owns a buffer (`buffered` / +20 non-zero) the requested
/// count is clamped to `limit - cursor`; unbuffered writes keep the count
/// and are capped only by the chunk size. The +24 cursor is clamped to the
/// +28 limit before this.
pub fn sub_567610_plan_write(
    handle: i32,
    table_present: bool,
    slot_count: u32,
    slot: &BufferedFileSlot,
    want: u32,
) -> Result<BufferedWritePlan, u32> {
    let index = buffered_slot_index(handle, table_present, slot_count, slot)?;
    let offset = slot.offset.min(slot.limit);
    let want = if slot.buffered && offset.saturating_add(want) > slot.limit {
        slot.limit.saturating_sub(offset)
    } else {
        want
    };
    Ok(BufferedWritePlan {
        slot_index: index,
        want,
        chunk_cap: slot.chunk_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_518d10_classifies_opcodes_and_gates_on_poison() {
        use Sub518d10Class::*;
        assert_eq!(sub_518d10_classify(0x201), Poison);
        assert_eq!(sub_518d10_classify(0x202), Handshake);
        assert_eq!(sub_518d10_classify(0x203), Stats);
        assert_eq!(sub_518d10_classify(0x209), Poison);
        assert_eq!(sub_518d10_classify(0x20F), ResetError);
        assert_eq!(sub_518d10_classify(0x21D), Poison);
        assert_eq!(sub_518d10_classify(0x2A0), Poison);
        for ignored in [
            0u16, 0x200, 0x204, 0x205, 0x206, 0x207, 0x208, 0x20A, 0x20E, 0x210, 0x21C, 0x21E,
            0x29F, 0x2A1, 0xFFFF,
        ] {
            assert_eq!(sub_518d10_classify(ignored), Ignore, "opcode {ignored:#x}");
        }
        assert_eq!(sub_518d10_gated_classify(true, 0x20F), Ignore);
        assert_eq!(sub_518d10_gated_classify(true, 0x201), Ignore);
        assert_eq!(sub_518d10_gated_classify(false, 0x20F), ResetError);
    }

    #[test]
    fn sub_56d4a0_formats_and_clip_rounding_match_the_decompiled_branches() {
        use Sub56d4a0Converter::*;
        for format in 0u8..=40 {
            let expected = match format {
                8 => Some(Eight),
                15 | 16 => Some(Sixteen),
                24 => Some(TwentyFour),
                32 => Some(ThirtyTwo),
                _ => None,
            };
            assert_eq!(sub_56d4a0_converter(format), expected, "format {format}");
        }

        let clip = sub_56d4a0_clip((0, 0, 10, 10), (0, 0, 100, 100)).expect("inside bounds");
        assert_eq!(clip.left_skip, 0);
        assert_eq!(clip.top_skip, 0);
        assert_eq!((clip.width, clip.height), (10, 10));
        assert_eq!(clip.trailing, 2);
        assert_eq!(clip.tail_mask, Some(0xC0));

        let clipped = sub_56d4a0_clip((-20, -20, 30, 30), (0, 0, 100, 100)).expect("partial clip");
        assert_eq!(clipped.left_skip, 16);
        assert_eq!(clipped.top_skip, 20);
        assert_eq!((clipped.width, clipped.height), (30, 30));
        assert_eq!(clipped.trailing, 6);
        assert_eq!(clipped.tail_mask, Some(0xFC));

        let right = sub_56d4a0_clip((0, 0, 101, 100), (0, 0, 100, 100)).expect("right clipped");
        assert_eq!((right.width, right.height), (100, 100));
        assert_eq!(right.trailing, 4);
        assert_eq!(right.tail_mask, Some(0xF0));

        assert!(sub_56d4a0_clip((-20, 0, 10, 10), (0, 0, 100, 100)).is_none());
        assert!(sub_56d4a0_clip((0, -20, 10, 10), (0, 0, 100, 100)).is_none());
        assert!(sub_56d4a0_clip((0, 0, -1, 10), (0, 0, 100, 100)).is_none());

        let exact = sub_56d4a0_clip((0, 0, 8, 8), (0, 0, 100, 100)).expect("multiple of eight");
        assert_eq!(exact.trailing, 0);
        assert_eq!(exact.tail_mask, None);
    }

    #[test]
    fn clip_bits_and_quad_vertices_match_sub_536a40_and_friends() {
        let bands = ClipBands::from_floats(0.0, 100.0, 0.0, 50.0, 1000.0);
        assert_eq!(sub_536a40_clip_flag(0.0, 0.0, 0.0, &bands), 0);
        assert_eq!(sub_536a40_clip_flag(100.0, 50.0, 999.0, &bands), 0);
        assert_eq!(sub_536a40_clip_flag(-0.5, 1.0, 1.0, &bands), 1);
        assert_eq!(sub_536a40_clip_flag(101.0, 1.0, 1.0, &bands), 2);
        assert_eq!(sub_536a40_clip_flag(1.0, -1.0, 1.0, &bands), 8);
        assert_eq!(sub_536a40_clip_flag(1.0, 51.0, 1.0, &bands), 4);
        assert_eq!(sub_536a40_clip_flag(1.0, 1.0, -1.0, &bands), 16);
        assert_eq!(sub_536a40_clip_flag(1.0, 1.0, 1000.0, &bands), 16);
        assert_eq!(sub_536a40_clip_flag(-1.0, 51.0, 1.0, &bands), 5);
        assert_eq!(sub_536a40_clip_flag(101.0, 51.0, 1.0, &bands), 6);

        let quad = sub_536a40_quad(10.0, 20.0, 100.0, 40.0, 1.0, 0x1122_3344, &bands);
        assert_eq!(
            quad.vertices,
            [
                (10.0, 20.0, 1.0),
                (110.0, 20.0, 1.0),
                (110.0, 60.0, 1.0),
                (10.0, 60.0, 1.0)
            ]
        );
        assert_eq!(quad.flags, [0, 2, 6, 4]);
        assert_eq!(quad.color, 0x1122_3344);

        let inside = sub_537c00_quad(0.0, 0.0, 100.0, 50.0, 1.0, 0x10, 0x20, &bands);
        assert_eq!(inside.flags, [0, 0, 0, 0]);
        let outside = sub_537c00_quad(0.0, 0.0, 101.0, 51.0, 1.0, 0x10, 0x20, &bands);
        assert_eq!(outside.flags, [0, 2, 6, 4]);
        assert_eq!(outside.color, 0x30);

        let inputs = [(1.0f32, 2.0f32), (3.0, 4.0), (-1.0, 0.5), (0.25, 8.0)];
        let scaled = sub_538970_scaled_vertices(100, 50, 0.5, 0.25, inputs);
        assert_eq!(
            scaled,
            [(50.0, 25.0), (150.0, 50.0), (-50.0, 6.25), (12.5, 100.0)]
        );
        let scaled_alt = sub_538cd0_scaled_vertices(100, 50, 0.5, 0.25, inputs);
        assert_eq!(scaled_alt, scaled);

        let flags = sub_535b40_clip_flags(
            [
                (1.0, 1.0, 1.0),
                (-1.0, 1.0, 1.0),
                (1.0, 51.0, 1.0),
                (1.0, 1.0, 1000.0),
            ],
            &bands,
        );
        assert_eq!(flags, [0, 1, 4, 16]);
    }

    #[test]
    fn sub_50c580_weights_and_blends_cover_and_clamp() {
        assert!((sub_50c580_weight(40.0, 100.0) - 0.6).abs() < 1e-12);
        assert_eq!(sub_50c580_weight(100.0, 100.0), 0.0);
        assert!((sub_50c580_weight(25.0, 100.0) - 0.75).abs() < 1e-12);

        let base = 0xFF10_2030;
        assert_eq!(sub_50c580_blend(base, [0, 0, 0], 0), base);
        assert_eq!(sub_50c580_blend(base, [300, 200, 3], 3), 0xFF74_6231);
        assert_eq!(
            sub_50c580_blend(base, [3_000_000, -300, 1500], 3),
            0xFFFF_00FF
        );
        assert_eq!(sub_50c580_blend(0x8012_3456, [6, 6, 6], 2), 0xFF15_3759);
    }

    #[test]
    fn sub_524cb0_packs_all_thirteen_bits_and_clamps_diff() {
        let zero = Sub524cb0Input::default();
        let out = sub_524cb0_status(&zero, 3, false);
        assert_eq!(out.packed, 0);
        assert_eq!(out.diff, 0);
        assert_eq!(out.score, 0);

        let full = Sub524cb0Input {
            flag_1110: 1,
            counter_2568: 64,
            word_1524: 3,
            byte_1105: 7,
            dword_1296: 1_036_831_950,
            dword_1300: u32::MAX,
            byte_1107: 0xF,
            dword_1136: 1,
            word_420: 9,
            dword_508: 100,
            dword_512: 0,
            word_248: 7,
        };
        let out = sub_524cb0_status(&full, 3, false);
        assert_eq!(out.packed, 0x1FFF);
        assert_eq!(out.diff, 10);
        assert_eq!(out.score, 37);

        let low = Sub524cb0Input {
            counter_2568: 63,
            dword_1296: 1_036_831_949,
            byte_1107: 0x10,
            ..Default::default()
        };
        let out = sub_524cb0_status(&low, 0, false);
        assert_eq!(out.packed, 0);

        let negative = Sub524cb0Input {
            dword_508: -100,
            dword_512: 0,
            word_248: 7,
            ..Default::default()
        };
        let out = sub_524cb0_status(&negative, 3, false);
        assert_eq!(out.diff, -10);
        assert_eq!(out.score, 65513);
        let reversed = sub_524cb0_status(&negative, 3, true);
        assert_eq!(reversed.score, 65502);

        for (a, b, expected) in [
            (9, 0, 9),
            (10, 0, 10),
            (11, 0, 10),
            (0, -10, 10),
            (0, -11, 10),
            (5, 3, 2),
            (-5, 3, -8),
        ] {
            let input = Sub524cb0Input {
                dword_508: a,
                dword_512: b,
                ..Default::default()
            };
            assert_eq!(sub_524cb0_status(&input, 0, false).diff, expected);
        }
    }

    #[test]
    fn sub_5517b0_depth_limits_and_pitch_follow_the_original_arithmetic() {
        assert_eq!(
            sub_5517b0_pitch(640, 480, 16, 0),
            Some(PitchInfo {
                width: 640,
                height: 480,
                bpp: 16,
                pitch_bytes: 1280
            })
        );
        assert_eq!(
            sub_5517b0_pitch(5, 5, 16, 0),
            Some(PitchInfo {
                width: 5,
                height: 5,
                bpp: 16,
                pitch_bytes: 10
            })
        );
        assert_eq!(
            sub_5517b0_pitch(5, 5, 24, 0),
            Some(PitchInfo {
                width: 5,
                height: 5,
                bpp: 24,
                pitch_bytes: 15
            })
        );
        let defaulted = sub_5517b0_pitch(5, 5, 0, 0).expect("zero depth defaults to eight");
        assert_eq!(defaulted.bpp, 8);
        assert_eq!(defaulted.pitch_bytes, 5);
        assert_eq!(
            sub_5517b0_pitch(1, 1, 15, 0)
                .expect("15 promotes to 16")
                .bpp,
            16
        );
        assert_eq!(sub_5517b0_pitch(1, 1, 0, 32).expect("default used").bpp, 32);

        assert!(sub_5517b0_pitch(0x4000, 0x2000, 8, 0).is_some());
        assert!(sub_5517b0_pitch(0x4001, 1, 8, 0).is_none());
        assert!(sub_5517b0_pitch(1, 0x2001, 8, 0).is_none());
    }

    #[test]
    fn sub_54f940_packs_video_caps_into_feature_bits() {
        let zeros = Sub54f940Caps::default();
        assert_eq!(sub_54f940_feature_flags(&zeros), 0x20);

        let simple = Sub54f940Caps {
            v10: 3,
            v13: 8,
            ..Default::default()
        };
        assert_eq!(sub_54f940_feature_flags(&simple), 0x08);

        let all = Sub54f940Caps {
            v10: 0xFF,
            v11: 0xFF,
            v12: 0xFF,
            v13: 0xFF,
            v14: 0xFF,
            v15: 0xFF,
        };
        assert_eq!(sub_54f940_feature_flags(&all), 0xA18);

        let block = Sub54f940Caps {
            v10: 0x40,
            v11: 0x02,
            v12: 0,
            v13: 0x04,
            v14: 0,
            v15: 0x10,
        };
        assert_eq!(sub_54f940_feature_flags(&block), 0x1F0);

        let signed = Sub54f940Caps {
            v10: 0x40,
            v11: 0,
            v12: 0,
            v13: 0x84,
            v14: 0,
            v15: 0,
        };
        assert_eq!(sub_54f940_feature_flags(&signed), 0x4E0);

        assert_eq!(sub_54fc20_cooperative_level(false, false), 8);
        assert_eq!(sub_54fc20_cooperative_level(true, false), 17);
        assert_eq!(sub_54fc20_cooperative_level(true, true), 81);
        assert_eq!(sub_54fc20_mode_count(0), 16);
        assert_eq!(sub_54fc20_mode_count(15), 16);
        assert_eq!(sub_54fc20_mode_count(16), 16);
        assert_eq!(sub_54fc20_mode_count(17), 17);
    }

    #[test]
    fn sub_50ed00_fade_bytes_and_timer_fold_match_the_branches() {
        assert_eq!(sub_50ed00_fade(25, 100, 255.0), Some((191, 47)));
        assert_eq!(sub_50ed00_fade(50, 100, 255.0), Some((127, 31)));
        assert_eq!(sub_50ed00_fade(75, 100, 255.0), Some((63, 15)));
        assert_eq!(sub_50ed00_fade(0, 100, 255.0), None);
        assert_eq!(sub_50ed00_fade(10, 0, 255.0), None);

        assert_eq!(sub_50ed00_direct_choice(0), Some(0));
        assert_eq!(sub_50ed00_direct_choice(3), Some(3));
        assert_eq!(sub_50ed00_direct_choice(4), None);
        assert_eq!(sub_50ed00_direct_choice(-1), None);

        let mut misses = 0u32;
        let mut last = 0i32;
        assert!(sub_50ed00_timer_fold(&mut misses, &mut last, 5, false));
        assert_eq!(misses, 1);
        assert!(sub_50ed00_timer_fold(&mut misses, &mut last, 5, false));
        assert_eq!(misses, 1);
        assert!(!sub_50ed00_timer_fold(&mut misses, &mut last, 6, false));
        assert_eq!(misses, 2);
        assert!(!sub_50ed00_timer_fold(&mut misses, &mut last, 7, true));
        assert_eq!(misses, 3);
    }

    #[test]
    fn sub_5408e0_brightness_switches_at_five() {
        assert_eq!(sub_5408e0_brightness(0, false), 255);
        assert_eq!(sub_5408e0_brightness(1, false), 125);
        assert_eq!(sub_5408e0_brightness(4, false), 125);
        assert_eq!(sub_5408e0_brightness(5, false), 255);
        assert_eq!(sub_5408e0_brightness(9, false), 255);
        assert_eq!(sub_5408e0_brightness(-1, false), 125);
        assert_eq!(sub_5408e0_brightness(1, true), 255);
        assert_eq!(SUB_5408E0_SIZES, [112, 5, 5, 260, 260]);
    }

    #[test]
    fn sub_53c6a0_queue_guards_and_palette_constants() {
        assert!(sub_53c6a0_reject(8, 0, 0, 0, 0));
        assert!(!sub_53c6a0_reject(7, 0, 0, 0, 0));
        assert!(sub_53c6a0_reject(0, 3, 0, 2, 0));
        assert!(!sub_53c6a0_reject(0, 3, 0, 3, 0));
        assert!(sub_53c6a0_reject(0, 0, 5, 0, 6));
        assert!(!sub_53c6a0_reject(0, 0, 5, 0, 5));

        assert_eq!(sub_53c6a0_color(true, true, 0, 0), -7_307_136);
        assert_eq!(sub_53c6a0_color(true, false, 1, 2), -1);
        assert_eq!(sub_53c6a0_color(false, false, 5, 5), -1);
        assert_eq!(sub_53c6a0_color(false, false, 5, 6), -9_189_121);
        assert_eq!(sub_53c6a0_color(false, true, 5, 6), -9_189_121);
    }

    #[test]
    fn sub_56c0d0_operator_byte_table_is_exhaustive() {
        use Sub56c0d0Op::*;
        assert_eq!(sub_56c0d0_opcode(b','), Comma);
        assert_eq!(sub_56c0d0_opcode(b'$'), Dollar);
        assert_eq!(sub_56c0d0_opcode(b')'), Paren);
        assert_eq!(sub_56c0d0_opcode(b'-'), Minus);
        assert_eq!(sub_56c0d0_opcode(b'.'), Dot);
        assert_eq!(sub_56c0d0_opcode(b'*'), Star);
        assert_eq!(sub_56c0d0_opcode(b'"'), Quote);
        assert_eq!(sub_56c0d0_opcode(b'#'), Hash);
        for byte in 0u8..=255 {
            if !b",$)-.*\"#".contains(&byte) {
                assert_eq!(sub_56c0d0_opcode(byte), Other, "byte {byte:#x}");
            }
        }
    }

    #[test]
    fn sub_5348b0_block_kind_and_size_checks() {
        assert_eq!(sub_5348b0_block_spec(0x77, 4), None);
        assert_eq!(
            sub_5348b0_block_spec(0x78, 2),
            Some(TextureBlockSpec {
                kind: 0,
                byte_len: 36
            })
        );
        assert_eq!(
            sub_5348b0_block_spec(0x7E, 3),
            Some(TextureBlockSpec {
                kind: 1,
                byte_len: 56
            })
        );
        assert_eq!(
            sub_5348b0_block_spec(0xFF, 1),
            Some(TextureBlockSpec {
                kind: 0,
                byte_len: 24
            })
        );
        assert_eq!(sub_5348b0_block_spec(0x78, u32::MAX), None);
    }

    #[test]
    fn sub_51c550_session_actions_follow_mode_thresholds() {
        use Sub51c550Action::*;
        assert_eq!(sub_51c550_action(false, false, 0, 0), None);
        assert_eq!(sub_51c550_action(true, false, 2, 0), Clear);
        assert_eq!(sub_51c550_action(false, true, 3, 1), Clear);
        assert_eq!(sub_51c550_action(true, false, 1, 0), Setup);
        assert_eq!(sub_51c550_action(true, false, 0, 0), Setup);
        assert_eq!(sub_51c550_action(true, false, 1, 1), None);
        assert_eq!(sub_51c550_action(true, true, -1, 0), Setup);
    }

    #[test]
    fn sub_5569c0_sub_514180_and_sub_514e50_constants() {
        assert_eq!(sub_5569c0_pack_words(0x1234, 0x5678), 0x5678_1234);
        assert_eq!(sub_5569c0_fixed_volume(0x10000, 1, 1, 12), 4096);
        assert_eq!(sub_5569c0_fixed_volume(0x10000, 1, 1, 15), 32768);
        assert_eq!(sub_5569c0_fixed_volume(0x10000, 7, 3, 12), 86016);
        assert_eq!(sub_5569c0_fixed_volume(0x8000, 65536, 1, 12), 0x0800_0000);

        assert_eq!(sub_514180_exit(0), Sub514180Exit::Running);
        assert_eq!(sub_514180_exit(-17), Sub514180Exit::NormalExit);
        assert_eq!(sub_514180_exit(1), Sub514180Exit::ErrorExit);

        let cfg = sub_514e50_constants();
        assert_eq!(cfg.buffer_bytes, 4500);
        assert_eq!((cfg.mode, cfg.sub_mode), (4, 3));
    }

    #[test]
    fn sub_548380_probe_reports_error_codes_and_first_free_slot() {
        assert_eq!(sub_548380_probe(false, false, &[0, 0], 2), Err(-10));
        assert_eq!(sub_548380_probe(true, true, &[0, 0], 2), Err(-8));
        assert_eq!(sub_548380_probe(true, false, &[1, 0, 1], 3), Ok(1));
        assert_eq!(sub_548380_probe(true, false, &[1, 1], 2), Err(-9));
        assert_eq!(sub_548380_probe(true, false, &[1], 0), Err(-9));
        assert_eq!(sub_548380_probe(true, false, &[0, 0], 2), Ok(0));
    }

    #[test]
    fn sub_553700_growth_doubles_capacity_only_when_needed() {
        assert_eq!(sub_553700_growth(10, 100), (40, 100));
        assert_eq!(sub_553700_growth(10, 20), (40, 40));
        assert_eq!(sub_553700_growth(3, 10), (12, 20));
        assert_eq!(sub_553700_growth(3, 30), (12, 30));
        assert_eq!(sub_553700_growth(0, 0), (0, 0));
        assert_eq!(sub_553700_growth(1, 4), (4, 4));
    }

    #[test]
    fn sub_546680_thread_records_are_only_filled_on_success() {
        assert_eq!(sub_546680_fill_record(0, 64, 7, 9), None);
        assert_eq!(
            sub_546680_fill_record(0x100, 0x2000, 7, 9),
            Some(ThreadSpawnRecord {
                handle: 0x100,
                stack_size: 0x2000,
                argument: 7,
                reserved: 0,
                thread_id: 9
            })
        );
    }

    #[test]
    fn sub_561808_fraction_digits_round_with_decimal_carry() {
        assert_eq!(sub_561808_prepare_digits(-1), 4);
        assert_eq!(sub_561808_prepare_digits(0), 0);
        assert_eq!(sub_561808_prepare_digits(3), 3);
        assert_eq!(sub_561808_prepare_digits(-2), 0);

        assert_eq!(sub_561808_fraction_digits(0x0000, 2), (false, "00".into()));
        assert_eq!(sub_561808_fraction_digits(0x8000, 2), (false, "50".into()));
        assert_eq!(sub_561808_fraction_digits(0x4000, 2), (false, "25".into()));
        assert_eq!(sub_561808_fraction_digits(0x9999, 2), (false, "60".into()));
        assert_eq!(sub_561808_fraction_digits(0x9999, 3), (false, "600".into()));
        assert_eq!(sub_561808_fraction_digits(0xFFFF, 2), (true, "00".into()));
        assert_eq!(sub_561808_fraction_digits(0xC000, 1), (false, "8".into()));
        assert_eq!(sub_561808_fraction_digits(0xFFFF, 1), (true, "0".into()));
        assert_eq!(sub_561808_fraction_digits(0x8000, 0), (false, "".into()));
    }

    #[test]
    fn sub_525c70_pace_target_and_tone_selection() {
        assert!(sub_525c70_early_skip(1, 3));
        assert!(!sub_525c70_early_skip(2, 3));
        assert!(!sub_525c70_early_skip(1, 2));

        assert_eq!(sub_525c70_target(Some(120), 100, 1, false, 0), 120);
        assert_eq!(sub_525c70_target(Some(50), 100, 1, false, 0), 64);
        assert_eq!(sub_525c70_target(Some(50), 100, 1, true, 0), 10);
        assert_eq!(sub_525c70_target(Some(50), 100, 1, true, 1), 11);
        assert_eq!(sub_525c70_target(Some(50), 0, 0, false, 0), 896);
        assert_eq!(sub_525c70_target(None, 3, 0, false, 0), 0);
        assert_eq!(sub_525c70_target(Some(800), 100, 1, false, 1), 800);

        assert_eq!(sub_525c70_tone_index(64), Some(17));
        assert_eq!(sub_525c70_tone_index(128), Some(18));
        assert_eq!(sub_525c70_tone_index(768), Some(28));
        assert_eq!(sub_525c70_tone_index(63), None);
        assert_eq!(sub_525c70_tone_index(769), None);
    }

    #[test]
    fn sub_579a80_chunk_ids_and_audio_format_mapping() {
        use Sub579a80Chunk::*;
        let expected = [
            (136, OffsetBase),
            (138, SizePointer),
            (147, OutputHandlePointer),
            (133, Field133),
            (129, BitsPerSample),
            (130, Channels),
            (132, SampleRate),
            (131, FormatTag),
            (134, Field134),
            (135, Field135),
            (146, FormatBlock),
            (254, Stop),
        ];
        for (id, class) in expected {
            assert_eq!(sub_579a80_chunk(id), class, "chunk {id}");
        }
        for id in [0u16, 128, 137, 145, 148, 253, 255, 0xFFFF] {
            assert_eq!(sub_579a80_chunk(id), Other, "chunk {id}");
        }
        assert_eq!(sub_579a80_audio_format(2, 7, 16), Some(3));
        assert_eq!(sub_579a80_audio_format(2, 9, 16), Some(4));
        assert_eq!(sub_579a80_audio_format(2, 0, 16), Some(0));
        assert_eq!(sub_579a80_audio_format(2, 0, 8), Some(2));
        assert_eq!(sub_579a80_audio_format(2, 0, 24), None);
        assert_eq!(sub_579a80_audio_format(2, 1, 16), None);
        assert_eq!(sub_579a80_audio_format(3, 7, 16), None);
    }

    #[test]
    fn sub_5259b0_voice_params_alpha_and_retry() {
        assert_eq!(sub_5259b0_voice_params(0), (32, 8));
        assert_eq!(sub_5259b0_voice_params(1), (48, 7));
        assert_eq!(sub_5259b0_voice_params(2), (40, 1));
        assert_eq!(sub_5259b0_voice_params(3), (32, 8));
        assert_eq!(sub_5259b0_alpha(0), 127);
        assert_eq!(sub_5259b0_alpha(5625), 0);
        assert_eq!(sub_5259b0_alpha(2812), 63);

        assert_eq!(sub_5259b0_choose_voice(0, 0, 48, 7, 0, false), 48);
        assert_eq!(sub_5259b0_choose_voice(0, 0, 48, 7, 0, true), 49);
        assert_eq!(sub_5259b0_choose_voice(2, 0, 48, 7, 0, true), 49);
        assert_eq!(sub_5259b0_choose_voice(5, 5, 40, 1, 42, false), 40);
        assert_eq!(sub_5259b0_choose_voice(0, 3, 32, 8, 32, false), 35);
        assert_eq!(sub_5259b0_choose_voice(1, 4, 32, 8, 32, true), 33);
    }

    #[test]
    fn sub_53d190_build_rewrites_low_flag_bits_and_copies_fields() {
        let zero = Sub53d190Input::default();
        let built = sub_53d190_build(0xE0, &zero);
        assert_eq!(built.flags, 0xE0);
        assert_eq!(built.depth, 0);
        assert_eq!(built.color, [0, 0, 0, 0]);
        assert_eq!((built.stamp_a, built.stamp_b), (0, 0));

        let all = Sub53d190Input {
            word_82650c: 1,
            dword_852edc: 1,
            dword_852ee0: 1,
            dword_7c4b48: 1,
            block_flags_888: 0x10,
            word_852ee4: 0x1234,
            dword_7c4b50: 0xA1B2_C3D4,
            dword_852954: 0x1111_1111,
            dword_852958: 0x2222_2222,
        };
        let built = sub_53d190_build(0xE0, &all);
        assert_eq!(built.flags, 0xFF);
        assert_eq!(built.depth, 0x1234);
        assert_eq!(built.color, [0xD4, 0xC3, 0xB2, 0xA1]);
        assert_eq!(built.stamp_a, 0x1111_1111);
        assert_eq!(built.stamp_b, 0x2222_2222);
        assert_eq!(sub_53d190_build(0xA0, &all).flags, 0xBF);

        let partial = Sub53d190Input {
            word_82650c: 3,
            block_flags_888: 0x20,
            dword_852edc: 2,
            ..Default::default()
        };
        assert_eq!(sub_53d190_build(0x00, &partial).flags, 0x10);
    }

    #[test]
    fn sub_541530_and_sub_541690_menu_build_plans() {
        assert_eq!(sub_541530_plan(8, 1), None);
        assert_eq!(sub_541530_plan(9, 0), None);
        assert_eq!(
            sub_541530_plan(9, 1),
            Some(MenuBuildPlan { mode: 2, start: 0 })
        );
        assert_eq!(
            sub_541690_plan(9, 1, 20),
            Some(MenuBuildPlan { mode: 3, start: 15 })
        );
        assert_eq!(
            sub_541690_plan(9, 1, 5),
            Some(MenuBuildPlan { mode: 3, start: 0 })
        );
        assert_eq!(sub_541690_plan(9, 1, 4).map(|p| p.start), Some(-1));
        assert_eq!(sub_541690_plan(8, 1, 20), None);
        assert_eq!(sub_541690_plan(9, 0, 20), None);
        assert_eq!(SUB_541530_ALLOC_SIZES, [112, 5, 5, 260, 260]);
    }

    #[test]
    fn sub_5719b0_netbuf_size_and_default_config() {
        let mut config = 0u32;
        assert_eq!(sub_5719b0_netbuf_size(&mut config), 3236);
        assert_eq!(config, 32);
        let mut config = 32;
        assert_eq!(sub_5719b0_netbuf_size(&mut config), 3236);
        let mut config = 16;
        assert_eq!(sub_5719b0_netbuf_size(&mut config), 1636);
        let mut config = 2;
        assert_eq!(sub_5719b0_netbuf_size(&mut config), 236);
        let mut config = 3;
        assert_eq!(sub_5719b0_netbuf_size(&mut config), 336);
    }

    #[test]
    fn sub_53d300_dispatch_table() {
        use Sub53d300Action::*;
        assert_eq!(sub_53d300_action(0), CopyState);
        assert_eq!(sub_53d300_action(1), Notify);
        assert_eq!(sub_53d300_action(2), StateSync);
        assert_eq!(sub_53d300_action(3), None);
        assert_eq!(sub_53d300_action(u32::MAX), None);
    }

    #[test]
    fn sub_5158d0_and_sub_514340_pick_lobby_branches() {
        use Sub5158d0Action::*;
        assert_eq!(sub_5158d0_action(false, 1, 1), None);
        assert_eq!(sub_5158d0_action(true, 0, 1), None);
        assert_eq!(sub_5158d0_action(true, 1, 1), AskJoin);
        assert_eq!(sub_5158d0_action(true, 1, 0), Join);
        assert_eq!(sub_5158d0_action(true, 1, 2), Join);

        assert_eq!(sub_514340_delete_mode(0), 3);
        assert_eq!(sub_514340_delete_mode(1), 2);
        assert_eq!(sub_514340_delete_mode(0xFF), 2);
    }

    #[test]
    fn sub_567440_read_plan_validates_handle_and_clamps_to_limit() {
        let slot = BufferedFileSlot {
            active: true,
            chunk_size: 4,
            offset: 10,
            limit: 20,
            buffered: true,
        };
        assert_eq!(
            sub_567440_plan_read(-1, true, 8, &slot, 100),
            Ok(BufferedReadPlan {
                slot_index: 0,
                want: 10,
                chunk_cap: 4
            })
        );
        assert_eq!(
            sub_567440_plan_read(-2, true, 8, &slot, 5),
            Ok(BufferedReadPlan {
                slot_index: 1,
                want: 5,
                chunk_cap: 4
            })
        );
        assert_eq!(sub_567440_plan_read(0, true, 8, &slot, 5), Err(0));
        assert_eq!(sub_567440_plan_read(-1, false, 8, &slot, 5), Err(0));
        assert_eq!(sub_567440_plan_read(-9, true, 8, &slot, 5), Err(0));
        let inactive = BufferedFileSlot {
            active: false,
            ..slot
        };
        assert_eq!(sub_567440_plan_read(-1, true, 8, &inactive, 5), Err(0));

        let past_limit = BufferedFileSlot { offset: 30, ..slot };
        assert_eq!(
            sub_567440_plan_read(-1, true, 8, &past_limit, 5),
            Ok(BufferedReadPlan {
                slot_index: 0,
                want: 0,
                chunk_cap: 4
            })
        );
    }

    #[test]
    fn sub_567610_write_plan_clamps_only_the_buffered_path() {
        let buffered = BufferedFileSlot {
            active: true,
            chunk_size: 8,
            offset: 10,
            limit: 20,
            buffered: true,
        };
        assert_eq!(
            sub_567610_plan_write(-1, true, 4, &buffered, 100),
            Ok(BufferedWritePlan {
                slot_index: 0,
                want: 10,
                chunk_cap: 8
            })
        );
        let unbuffered = BufferedFileSlot {
            buffered: false,
            ..buffered
        };
        assert_eq!(
            sub_567610_plan_write(-1, true, 4, &unbuffered, 100),
            Ok(BufferedWritePlan {
                slot_index: 0,
                want: 100,
                chunk_cap: 8
            })
        );
        assert_eq!(sub_567610_plan_write(1, true, 4, &buffered, 10), Err(0));
        assert_eq!(sub_567610_plan_write(-1, false, 4, &buffered, 10), Err(0));
        assert_eq!(sub_567610_plan_write(-5, true, 4, &buffered, 10), Err(0));
        let inactive = BufferedFileSlot {
            active: false,
            ..buffered
        };
        assert_eq!(sub_567610_plan_write(-1, true, 4, &inactive, 10), Err(0));
    }
}
