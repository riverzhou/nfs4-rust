//! Retail 4.50 alignment batch 260 (`0x00449B30..0x00529580`).
//!
//! Each item restates a Hex-Rays body from `re/decompiled/all/*.c` for an
//! inventory entry that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json` and whose name did
//! not occur in any earlier ledger first column.  Constants marked "pairfinal"
//! were read from `build/rdc/pairfinal.full.bin` at the original virtual
//! address (32-bit image base `0x00400000`).  The unit tests compare integer
//! and float bit patterns, thresholds, offsets, packed colours and loop
//! bounds numerically; no image metric is involved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00456C00 -- clip-space triangle clipping and vertex packing
// ---------------------------------------------------------------------------

/// Clip planes read from the pairfinal dump: `dword_680F68..0x680F94`.
pub const SUB_456C00_X_MIN: f32 = 0.0;
pub const SUB_456C00_X_MAX: f32 = 3840.0;
pub const SUB_456C00_Y_MIN: f32 = 120.0;
pub const SUB_456C00_Y_MAX: f32 = 2040.0;
pub const SUB_456C00_W_LIMIT: f32 = 1.0;

/// A clipping vertex is nine floats: `x`, `y`, homogeneous `w`, two
/// interpolated payload components (later divided by `w`) and four colour
/// components.  The decompiler names the colour block `v[5..8]`.
pub type Sub456c00Vertex = [f32; 9];

/// `sub_456C00`: clip code of one generated vertex.
///
/// `w` (index 2) is tested first with the inclusive-upper rule from the dump
/// (`w < 0.0 || bits(w) >= bits(1.0)`), so a `w`-out vertex gets only bit 16.
/// Otherwise `y < 120` sets 8, `y > 2040` sets 4, `x < 0` sets 1 and
/// `x > 3840` sets 2.  This mirrors the repeated blocks in the C body.
pub fn sub_456c00_clip_code(v: &Sub456c00Vertex) -> u8 {
    let w = v[2];
    if w < 0.0 || w >= SUB_456C00_W_LIMIT {
        return 16;
    }
    let mut code = 0u8;
    if v[1] < SUB_456C00_Y_MIN {
        code |= 8;
    } else if v[1] > SUB_456C00_Y_MAX {
        code |= 4;
    }
    if v[0] < SUB_456C00_X_MIN {
        code |= 1;
    } else if v[0] > SUB_456C00_X_MAX {
        code |= 2;
    }
    code
}

/// Linear interpolation of the nine vertex components at parameter `t`.
fn sub_456c00_lerp(a: &Sub456c00Vertex, b: &Sub456c00Vertex, t: f32) -> Sub456c00Vertex {
    let mut out = [0.0f32; 9];
    for i in 0..9 {
        out[i] = a[i] + (b[i] - a[i]) * t;
    }
    out
}

fn sub_456c00_clip_plane(
    input: &[Sub456c00Vertex],
    bit: u8,
    coord: usize,
    plane: f32,
    fallback_to_zero: bool,
) -> Vec<Sub456c00Vertex> {
    let mut out = Vec::new();
    if input.is_empty() {
        return out;
    }
    let mut prev = input[input.len() - 1];
    let mut prev_out = (sub_456c00_clip_code(&prev) & bit) != 0;
    for &cur in input {
        let cur_out = (sub_456c00_clip_code(&cur) & bit) != 0;
        if cur_out != prev_out {
            let denom = cur[coord] - prev[coord];
            let mut t = (cur[coord] - plane) / denom;
            // The C body guards t with "bits(t) > bits(1.0) || t < 0" and
            // falls back to the parameter that hits coordinate zero.
            if t > 1.0 || t < 0.0 {
                if fallback_to_zero {
                    t = cur[coord] / denom;
                }
            }
            let mut hit = sub_456c00_lerp(&cur, &prev, t);
            hit[coord] = plane;
            out.push(hit);
        }
        if !cur_out {
            out.push(cur);
        }
        prev = cur;
        prev_out = cur_out;
    }
    out
}

/// `sub_456C00`: Sutherland-Hodgman clipping in the original plane order
/// `w <= 1`, `y <= 2040`, `y >= 120`, `x >= 0`, `x <= 3840`.
///
/// The C body clips the three input vertices against the 0x10 (w) plane
/// first, then the 0x4/0x8 y planes and finally the 0x1/0x2 x planes.  It
/// returns -1 as soon as fewer than three vertices remain.  New vertices are
/// interpolated with `a + (b - a) * t` (equivalent to the decompiled
/// `a - (a - b) * t`).
pub fn sub_456c00_clip_triangle(triangle: &[Sub456c00Vertex; 3]) -> Option<Vec<Sub456c00Vertex>> {
    let mut poly: Vec<Sub456c00Vertex> = triangle.to_vec();
    let planes = [
        (0x10u8, 2usize, SUB_456C00_W_LIMIT, true),
        (0x04u8, 1usize, SUB_456C00_Y_MAX, false),
        (0x08u8, 1usize, SUB_456C00_Y_MIN, false),
        (0x01u8, 0usize, SUB_456C00_X_MIN, false),
        (0x02u8, 0usize, SUB_456C00_X_MAX, false),
    ];
    for (bit, coord, plane, fallback) in planes {
        let all_codes = poly
            .iter()
            .fold(0u8, |acc, v| acc | sub_456c00_clip_code(v));
        if all_codes & bit == 0 {
            continue;
        }
        poly = sub_456c00_clip_plane(&poly, bit, coord, plane, fallback);
        if poly.len() < 3 {
            return None;
        }
    }
    Some(poly)
}

/// `sub_456C00`: final eight-float output record written to `unk_680660`.
///
/// `[0] = x`, `[1] = y`, `[2] = 0.2 + 0.8 * (1 - w)` for `0 <= w <= 1`
/// (else 0.2), `[3] = w`, `[4]` packs the four colour bytes from
/// `v[5..8]` (A at the top), `[5] = 0`, `[6] = v[3] / w`, `[7] = v[4] / w`.
pub fn sub_456c00_pack_vertex(v: &Sub456c00Vertex) -> [f32; 8] {
    let inv = 1.0 / v[2];
    let shade = if v[2] >= 0.0 && v[2] <= 1.0 {
        1.0 - v[2]
    } else {
        0.0
    };
    let a = (v[5] as i32 & 0xff) as u32;
    let r = (v[6] as i32 & 0xff) as u32;
    let g = (v[7] as i32 & 0xff) as u32;
    let b = (v[8] as i32 & 0xff) as u32;
    let color = b | (g << 8) | (r << 16) | (a << 24);
    [
        v[0],
        v[1],
        0.2f32 + 0.8f32 * shade,
        v[2],
        f32::from_bits(color),
        0.0,
        v[3] * inv,
        v[4] * inv,
    ]
}

// ---------------------------------------------------------------------------
// 0x00449B30 -- wheel-slip clamp update
// ---------------------------------------------------------------------------

/// `sub_449B30`: early-out predicate.  `field456` is masked with
/// `0xEFFF0000`, its low byte is compared against the special 9/11 slots.
pub fn sub_449b30_should_update(
    mode: u32,
    flags504: u8,
    field684: u32,
    speed: f32,
    field456: u32,
) -> bool {
    if mode != 0 && mode != 2 {
        return false;
    }
    if flags504 & 1 != 0 && (field684 == 3 || field684 == 4) {
        return false;
    }
    if speed == 0.0 {
        return false;
    }
    let masked = field456 & 0xEFFF_0000;
    let low = field456 as u8;
    if masked < 0x1_0000 {
        if masked == 0 {
            return false;
        }
    } else if masked > 0x1_0000 && masked == 0x6_0000 && (low == 11 || low == 9) {
        return false;
    }
    true
}

/// `sub_449B30`: velocity-dependent slip step coefficient.
///
/// For `speed > 10` the C body multiplies the three dumped doubles
/// `0.2 * 0.1 * 0.023809523809523808`; below that only `0.2 * 1/42` is used.
/// The special `0x60000` kind first halves the incoming delta.
pub fn sub_449b30_slip_coefficient(speed: f32) -> f64 {
    if speed > 10.0 {
        0.2 * 0.1 * (1.0 / 42.0)
    } else {
        0.2 * (1.0 / 42.0)
    }
}

/// `sub_449B30`: the special 0x60000 slip slot halves the base delta and is
/// skipped entirely for low-byte 9 and 11.
pub fn sub_449b30_special_half(field456: u32) -> Option<f64> {
    let masked = field456 & 0xEFFF_0000;
    let low = field456 as u8;
    if masked == 0x6_0000 {
        if low == 9 || low == 11 {
            None
        } else {
            Some(0.5)
        }
    } else {
        Some(1.0)
    }
}

/// `sub_449B30`: repeated x87 selection clamps `current + delta` into
/// `[-limit, +limit]` (the three-value sequence `-limit, sum, +limit`).
pub fn sub_449b30_clamped_add(current: f32, delta: f32, limit: f32) -> f32 {
    (current + delta).clamp(-limit, limit)
}

// ---------------------------------------------------------------------------
// 0x0044BD80 -- yaw-rate damping and steering counters
// ---------------------------------------------------------------------------

/// `sub_44BD80`: symmetric x87 clamp used for the two yaw-rate accumulators.
pub fn sub_44bd80_clamp(value: f32, limit: f32) -> f32 {
    value.clamp(-limit, limit)
}

/// `sub_44BD80`: the repeated `fld dword_67613C / dword_676140` gains.
/// Pairfinal bits: `0x3BFA4FA5` (`0.0076388889`) and `0x3C4CCCCD` (`0.0125`).
pub fn sub_44bd80_rotational_gains(angle: f32) -> (f32, f32) {
    (
        f32::from_bits(0x3BFA4FA5) * angle,
        f32::from_bits(0x3C4CCCCD) * angle,
    )
}

/// `sub_44BD80`: steering acceleration factor `flt_5932AD` (pairfinal
/// `0x3C2AAAAB`, about `0.010416667`).
pub fn sub_44bd80_steer_accel(angle: f32) -> f32 {
    angle * f32::from_bits(0x3C2AAAAB)
}

/// `sub_44BD80`: the 0.75 decay applied before the 4.5 rad/s threshold test.
pub fn sub_44bd80_decay(value: f32) -> f32 {
    value * 0.75
}

/// `sub_44BD80`: countdown decrement at the end of the body.  With grip bits
/// `>= 0.5` (or a counter of one) it steps by one, otherwise by two.
pub fn sub_44bd80_counter_step(counter: i32, grip: f32) -> i32 {
    if counter <= 0 {
        return counter;
    }
    if grip >= 0.5 || counter <= 1 {
        counter - 1
    } else {
        counter - 2
    }
}

// ---------------------------------------------------------------------------
// 0x0044C430 -- collision response classification
// ---------------------------------------------------------------------------

/// `sub_44C430`: maps the masked collision kind and low profile byte to the
/// TAZ action code (`v179`).  `None` is the C early return path.
pub const SUB_44C430_PROFILE_ACTIONS: [u8; 16] =
    [8, 8, 8, 18, 8, 19, 18, 18, 5, 6, 6, 6, 5, 5, 5, 0];

/// `sub_44C430`: the 0x40000 collision action table `dword_5B0654` read from
/// the pairfinal dump.
pub fn sub_44c430_profile_action(profile: u8) -> Option<u8> {
    SUB_44C430_PROFILE_ACTIONS.get(profile as usize).copied()
}

pub fn sub_44c430_action(
    kind: u32,
    profile: u8,
    table7: u8,
    object_present: bool,
    object_state48: u32,
) -> Option<u8> {
    match kind {
        0x1_0000 | 0x2_0000 => Some(table7),
        0x3_0000 => None,
        0x4_0000 => sub_44c430_profile_action(profile),
        0x5_0000 => Some(if !object_present {
            5
        } else {
            match object_state48 {
                0 => 5,
                1 | 2 => 10,
                3 => 9,
                _ => 0,
            }
        }),
        0x6_0000 => Some(profile),
        _ => None,
    }
}

/// `sub_44C430`: collision damage effect code from the 0x80 speed field.
/// Boundaries from the C body: 100 (`0x42C80000`), 500 (`0x43FA0000`),
/// 1000 (`0x447A0000`); `field12 == 3` forces code 9.
pub fn sub_44c430_impact_effect(speed80: f32, field12: u32) -> u8 {
    if speed80 < 100.0 || field12 == 3 {
        9
    } else if speed80 >= 1000.0 {
        5
    } else if speed80 >= 500.0 {
        18
    } else {
        19
    }
}

/// `sub_44C430`: 0x20000 collisions override the action to 5 when the
/// `+0x80` field is below 0.9 (`0x3F666666`).
pub fn sub_44c430_medium_hit(speed80: f32) -> u8 {
    if speed80 < f32::from_bits(0x3F666666) {
        5
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00480C70 -- list-row quad edges and colours
// ---------------------------------------------------------------------------

/// `sub_480C70`: x coordinates of the three progress-bar quads.
/// Pairfinal `flt_596043 = 15`, `flt_59604B = -48`, `flt_59604F = 33`.
pub fn sub_480c70_bar_edges(x: i32, width: i32) -> [i32; 4] {
    [x, x + 15, x + width - 48, x + width - 15]
}

/// `sub_480C70`: row y origin (`flt_596047 = 16`).
pub fn sub_480c70_row_y(y: i32) -> i32 {
    y + 16
}

/// `sub_480C70`: selected-row colours `(primary, secondary)`.  The primary
/// is always `(row<<24)+0xFFFFFF`; in the non-enhanced path the secondary is
/// `0xFFFFFF` or `0xFF000040` from the `dword_8287C0 & 1` branch.  The first
/// selected/enhanced quad call uses an unrecovered stack colour, so
/// `secondary` is `None` there and that call stays partial.
pub fn sub_480c70_selected_colors(
    row_byte: u32,
    enhanced: bool,
    flag0: bool,
) -> (u32, Option<u32>) {
    let primary = (row_byte << 24).wrapping_add(0x00FF_FFFF);
    if enhanced {
        (primary, None)
    } else {
        (primary, Some(if flag0 { 0xFF00_0040 } else { 0x00FF_FFFF }))
    }
}

/// `sub_480C70`: non-selected row colours.  Enhanced rows use
/// `(row<<24)+0xFFFFFF`; otherwise the primary is `(row<<24)+0x34F9D5`
/// and the secondary is `0xFF000040` or `0x34F9D5` without the row byte.
pub fn sub_480c70_unselected_colors(
    row_byte: u32,
    enhanced: bool,
    flag0: bool,
) -> (u32, Option<u32>) {
    let base = row_byte << 24;
    if enhanced {
        let c = base.wrapping_add(0x00FF_FFFF);
        (c, Some(c))
    } else {
        let c = base.wrapping_add(0x0034_F9D5);
        (c, Some(if flag0 { 0xFF00_0040 } else { 0x0034_F9D5 }))
    }
}

// ---------------------------------------------------------------------------
// 0x00483270 -- menu list geometry and scrolling
// ---------------------------------------------------------------------------

/// `sub_483270`: footer button positions for a menu rectangle.  Pairfinal
/// `flt_5960D7=-5`, `flt_5960DB=-16`, `flt_5960DF=15`, `flt_5960E3=-15`,
/// `flt_5960E7=-1`; the third button is offset by `(width - 30) / 2`.
pub fn sub_483270_footer_positions(x0: i32, _y0: i32, x1: i32, y1: i32) -> [(i32, i32); 4] {
    let half = (x1 - x0 - 30) / 2;
    let y = y1 - 16;
    [(x0 - 5, y), (x0 + 15, y), (x0 + 15 + half, y), (x1 - 16, y)]
}

/// `sub_483270`: item x/y origins (`x0 + 15*i`, `y0 + 5`).
pub fn sub_483270_item_position(x0: i32, y0: i32, index: u32) -> (i32, i32) {
    (x0 + 15 * index as i32, y0 + 5)
}

/// `sub_483270`: hover scroll target.  A negative pick decrements the current
/// row; a pick below `page` selects `base + pick`; otherwise the page index
/// advances by one.  Returns the new index and whether `sub_42E0F0` fires.
pub fn sub_483270_scroll_result(
    picked: Option<i32>,
    page: i32,
    base: i32,
    current: i32,
) -> (i32, bool) {
    let next = match picked {
        None => current,
        Some(v) if v < 0 => current - 1,
        Some(v) if v < page => base + v,
        Some(_) => current + 1,
    };
    (next, next != current)
}

/// `sub_483270`: text colour argument: current row is `-1`, other rows are
/// `(row_byte<<24) | 0x1A7C6B`.
pub fn sub_483270_text_color(row_byte: u32, is_current: bool) -> u32 {
    if is_current {
        0xFFFF_FFFF
    } else {
        (row_byte << 24) | 0x001A_7C6B
    }
}

// ---------------------------------------------------------------------------
// 0x004B9540 / 0x004BB410 -- dialog table geometry and palette
// ---------------------------------------------------------------------------

/// `sub_4B9540`: palette selected by flag bit 0 and the alternate module
/// condition.  The literals are `0xFF908080`, `0x00444444`, `0xFFFFFFFF`,
/// `0xFF34F9D5` and `0x00FFFFFF` from the C body.
pub fn sub_4b9540_colors(
    flags8: u8,
    field36: u8,
    module_active: bool,
    alternate: bool,
) -> (u32, u32) {
    let mut flags = flags8;
    if module_active && field36 & 1 == 0 {
        flags |= 1;
    }
    if flags & 1 != 0 {
        (0xFF90_8080, 0x0044_4444)
    } else if alternate {
        (0xFFFF_FFFF, 0x00FF_FFFF)
    } else {
        (0xFF34_F9D5, 0x00FF_FFFF)
    }
}

/// `sub_4B9540`: the two nested inner rectangles.  Inputs are the shifted
/// fields `x=(*(v46+140)>>16)`, `y=(*(v46+138)>>16)`, `w=(+142>>16)`,
/// `h=(+144>>16)`.  First rect: `(x+16,y+2,x+w-16,y+h-2)`, second:
/// `(x+1,y+2,x+w-1,y+h-2)`.
pub fn sub_4b9540_inner_rects(x: i32, y: i32, w: i32, h: i32) -> [[i32; 4]; 2] {
    [
        [x + 16, y + 2, x + w - 16, y + h - 2],
        [x + 1, y + 2, x + w - 1, y + h - 2],
    ]
}

/// `sub_4BB410`: bar-segment x boundaries in the case-0 layout.
/// `s0 = x140+16`, then `x164+x166-3`, `x180+x182-3`, `x188+3`, `x172+3`
/// and finally `x140+x142-16`.
pub fn sub_4bb410_bar_edges(
    x140: i32,
    x142: i32,
    x164: i32,
    x166: i32,
    x180: i32,
    x182: i32,
    x188: i32,
    x172: i32,
) -> [i32; 6] {
    [
        x140 + 16,
        x164 + x166 - 3,
        x180 + x182 - 3,
        x188 + 3,
        x172 + 3,
        x140 + x142 - 16,
    ]
}

/// `sub_4BB410`: signed rounding bias applied before the integer cast:
/// positive values add 0.005, negative values subtract 0.005.
pub fn sub_4bb410_percent_cast(value: f32) -> i32 {
    let biased = if value >= 0.0 {
        value + 0.005
    } else {
        value - 0.005
    };
    biased as i32
}

// ---------------------------------------------------------------------------
// 0x004CBCF0 -- particle/light grid and ARGB channel scaling
// ---------------------------------------------------------------------------

/// `sub_4CBCF0`: light grid dimension clamps the raw count into 1..=12.
pub fn sub_4cbcf0_level(raw: i32) -> i32 {
    raw.clamp(1, 12)
}

/// `sub_4CBCF0`: the 8-bit factor derived from an alpha ratio
/// (`(int)(ratio*65536)` then `BYTE1`, saturated at 65535).
pub fn sub_4cbcf0_alpha_factor(ratio: f32) -> u8 {
    let v = (ratio * f32::from_bits(0x4780_0000)) as i64;
    if v >= 0x1_0000 {
        0xff
    } else {
        ((v as u32) >> 8 & 0xff) as u8
    }
}

/// `sub_4CBCF0`: channel-wise ARGB multiply by an 8-bit factor.  The C code
/// applies `(factor * channel) >> 8` to both byte pairs with the exact
/// `0xFF00FF` / `0xFF00FF00` masks shown in the body.
pub fn sub_4cbcf0_scale_argb(color: u32, factor: u8) -> u32 {
    let f = factor as u32;
    let rb = (f * (color & 0x00FF_00FF) >> 8) & 0x00FF_00FF;
    let ag = (f * ((color & 0xFF00_FF00) >> 8) >> 8) & 0xFF00_FF00;
    rb | ag
}

/// `sub_4CBCF0`: fade ratio of one light (`1 - done/total`) written into the
/// x87 float before the colour scaling path.
pub fn sub_4cbcf0_fade(done: i32, total: i32) -> f32 {
    (1.0 - done as f64 / total as f64) as f32
}

/// `sub_4CBCF0`: alpha trim `(1 - depth/6000) * base`.  Pairfinal
/// `flt_599603 = 0x392EC33E` (about 1/6000).
pub fn sub_4cbcf0_depth_alpha(depth: f32, base: f32) -> f32 {
    (1.0 - depth * f32::from_bits(0x392E_C33E)) * base
}

/// `sub_4CBCF0`: the `depth <= 6000.0` guard (`0x45BB8000`).
pub fn sub_4cbcf0_depth_in_range(depth: f32) -> bool {
    depth <= f32::from_bits(0x45BB_8000)
}

/// `sub_4CBCF0`: grid record count and byte size (`192 * level^2`).
pub fn sub_4cbcf0_grid_bytes(level: i32) -> usize {
    let n = level.clamp(1, 12) as usize;
    192 * n * n
}

// ---------------------------------------------------------------------------
// 0x004F8610 -- diagnostic/network module binding dispatch
// ---------------------------------------------------------------------------

/// `sub_4F8610`: number of DLL entry-point slots per switch case.  Counted
/// from the 172 unique `GetProcAddress` target globals in the C body.
pub fn sub_4f8610_slot_count(case: u32) -> Option<u32> {
    match case {
        0 => Some(45),
        1 => Some(42),
        2 => Some(10),
        3 => Some(66),
        4 => Some(9),
        _ => None,
    }
}

/// `sub_4F8610`: return value after a binding pass.  Cases 0..=4 return -1
/// for the sentinel module (-1); a normal HMODULE is echoed back.  Case 5
/// always echoes its argument; unknown cases return -1.
pub fn sub_4f8610_return_value(case: u32, module: i32) -> i32 {
    match case {
        0..=4 if module == -1 => -1,
        0..=5 => module,
        _ => -1,
    }
}

/// The binding result class for one slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4f8610Binding {
    SentinelStub,
    MissingStub,
    Resolved(u32),
}

/// `sub_4F8610`: sentinel modules map every slot to `sub_4F85E0`; a real
/// module uses the resolved address or `sub_4F85C0` when `GetProcAddress`
/// returns null.
pub fn sub_4f8610_binding(module: i32, resolved: Option<u32>) -> Sub4f8610Binding {
    if module == -1 {
        Sub4f8610Binding::SentinelStub
    } else if let Some(address) = resolved {
        Sub4f8610Binding::Resolved(address)
    } else {
        Sub4f8610Binding::MissingStub
    }
}

// ---------------------------------------------------------------------------
// 0x00500F20 -- steering lock accumulation and positive slip clamp
// ---------------------------------------------------------------------------

/// `sub_500F20`: steering-lock counter update.  `rate` 1 adds 3, 2 adds 4 and
/// every other value adds 1, all capped at 384.  `enabled == false` clears it.
pub fn sub_500f20_steer_lock(enabled: bool, rate: u32, current: i32) -> i32 {
    if !enabled {
        return 0;
    }
    let step = match rate {
        1 => 3,
        2 => 4,
        _ => 1,
    };
    (current + step).min(384)
}

/// `sub_500F20`: positive-pair clamp branch.  The original only clamps the
/// first value to `min(a, b)` when both are positive and either
/// `field1360 <= 0.25` or byte 1107 is non-zero.
pub fn sub_500f20_positive_slip_clamp(
    a: f32,
    b: f32,
    field1360_bits: u32,
    byte1107: u8,
) -> (f32, bool) {
    if a > 0.0 && b > 0.0 && (field1360_bits <= 0x3E80_0000 || byte1107 != 0) {
        (a.min(b), true)
    } else {
        (a, false)
    }
}

/// `sub_500F20`: final speed magnitude `sqrt(a2[36]^2 + a2[28]^2)`.
pub fn sub_500f20_speed_magnitude(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// `sub_500F20`: the `*a2 *= *(a1+1140)+0x1FC` pre-scale.
pub fn sub_500f20_prescale(value: f32, scale: f32) -> f32 {
    value * scale
}

// ---------------------------------------------------------------------------
// 0x00501860 -- chassis inertia terms, gear ratio and damping
// ---------------------------------------------------------------------------

/// `sub_501860`: the three inertia terms at +75/+76/+77:
/// `-(x * 32.0) * 0.5`, `-(y * 32.0) * 0.5`, `0.5 * -(32.0 * z)`.
pub fn sub_501860_inertia_terms(x: f32, y: f32, z: f32) -> [f32; 3] {
    [-(x * 32.0) * 0.5, -(y * 32.0) * 0.5, -(32.0 * z) * 0.5]
}

/// `sub_501860`: automatic-gear scale.  If the float bits of the speed are
/// greater than `0x4132CFDF` (11.17575, pairfinal) the C body computes
/// `0.0694444477558136 / (speed - 11.175749778747559) + 0.02777777798473835`.
pub fn sub_501860_gear_scale(speed_bits: u32) -> Option<f64> {
    if speed_bits <= 0x4132_CFDF {
        return None;
    }
    let speed = f32::from_bits(speed_bits) as f64;
    Some(0.0694444477558136 / (speed - 11.175749778747559) + 0.02777777798473835)
}

/// `sub_501860`: the three `(1 - field * 0.25)` channel scalings applied
/// when `dword_7C4CD4` is 0 or 2.  Pairfinal `flt_59BD94 = 0.25`.
pub fn sub_501860_damping_scale(amount: f32) -> f32 {
    1.0 - amount * 0.25
}

/// `sub_501860`: side-force cap `min(force, abs(speed * 32.0))`.
pub fn sub_501860_side_force_cap(force: f32, speed: f32) -> f32 {
    force.min((speed * 32.0).abs())
}

// ---------------------------------------------------------------------------
// 0x00507900 -- plate quad sizing and corners
// ---------------------------------------------------------------------------

/// `sub_507900`: half-width/half-height of the plate quad.
/// Pairfinal float bits: highlight uses `-0.3 / +0.3` depending on the sign
/// of the centre z and height `0.05`; normal uses `-0.2 / +0.2` and `0.08`.
pub fn sub_507900_plate_size(highlight: bool, center_z_nonnegative: bool) -> (f32, f32) {
    if highlight {
        let half_w = if center_z_nonnegative { -0.3 } else { 0.3 };
        (half_w, 0.05)
    } else {
        let half_w = if center_z_nonnegative { -0.2 } else { 0.2 };
        (half_w, 0.08)
    }
}

/// `sub_507900`: the four corner offsets in order `(-,+), (+,+), (+,-), (-,-)`.
pub fn sub_507900_plate_corners(center: [f32; 3], half_w: f32, half_h: f32) -> [[f32; 3]; 4] {
    [
        [center[0] - half_w, center[1] + half_h, center[2]],
        [center[0] + half_w, center[1] + half_h, center[2]],
        [center[0] + half_w, center[1] - half_h, center[2]],
        [center[0] - half_w, center[1] - half_h, center[2]],
    ]
}

// ---------------------------------------------------------------------------
// 0x005092F0 -- vehicle sprite projection and clip codes
// ---------------------------------------------------------------------------

/// `sub_5092F0`: rotate a world point into the camera basis and normalise.
/// Matrix indices follow the C body: x uses `m[0],m[3],m[6]`, y uses
/// `m[1],m[4],m[7]`, z uses `m[2],m[5],m[8]`; output is `0.5*(x+1), 0.5*(z+1)`.
pub fn sub_5092f0_project(point: [f32; 3], camera_pos: [f32; 3], basis: [f32; 9]) -> (f32, f32) {
    let x = point[0] - camera_pos[0];
    let y = point[1] - camera_pos[1];
    let z = point[2] - camera_pos[2];
    let px = x * basis[0] + y * basis[3] + z * basis[6];
    let pz = x * basis[2] + y * basis[5] + z * basis[8];
    ((px + 1.0) * 0.5, (pz + 1.0) * 0.5)
}

/// `sub_5092F0`: first-stage unit-square clip code (`<0` = 1/2, `>1.0` = 4/8).
pub fn sub_5092f0_unit_clip_code(x: f32, y: f32) -> u8 {
    let mut code = 0u8;
    if x >= 0.0 {
        if x.to_bits() > 1.0f32.to_bits() {
            code |= 4;
        }
    } else {
        code |= 1;
    }
    if y >= 0.0 {
        if y.to_bits() > 1.0f32.to_bits() {
            code |= 8;
        }
    } else {
        code |= 2;
    }
    code
}

/// `sub_5092F0`: screen-space projection `h*inv*x+cx`, `v*inv*y+cy`.
/// Zero depth is replaced by `0.000015259022` before inversion (inverse
/// 65535).  Pairfinal: `h=0x44B4DA6E`, `v=0xC4B4DA6E`, cx=1920, cy=1020.
pub fn sub_5092f0_screen_point(x: f32, y: f32, depth: f32) -> (f32, f32, f32) {
    let w = if depth.abs() == 0.0 {
        0.000015259022f32
    } else {
        depth
    };
    let inv = 1.0 / w;
    let h = f32::from_bits(0x44B4_DA6E);
    let v = f32::from_bits(0xC4B4_DA6E);
    (h * inv * x + 1920.0, v * inv * y + 1020.0, inv)
}

/// `sub_5092F0`: screen-space clip code computed from the integer bit
/// patterns in the original: inverse-depth bit test first (16), then
/// y<120/2040 (8/4) and x<0/3840 (1/2).
pub fn sub_5092f0_screen_clip_code(sx: f32, sy: f32, inv_w: f32) -> u8 {
    let wb = inv_w.to_bits() as i32;
    if wb < 0 || wb >= 0x3F80_0000 {
        return 16;
    }
    let mut code = 0u8;
    let yi = sy.to_bits() as i32;
    if yi < 0 || yi < 120.0f32.to_bits() as i32 {
        code |= 8;
    } else if yi > 2040.0f32.to_bits() as i32 {
        code |= 4;
    }
    let xi = sx.to_bits() as i32;
    if xi < 0 {
        code |= 1;
    } else if xi > 3840.0f32.to_bits() as i32 {
        code |= 2;
    }
    code
}

// ---------------------------------------------------------------------------
// 0x0050A3B0 -- particle sprite palette, phase and brightness
// ---------------------------------------------------------------------------

/// `sub_50A3B0`: sprite-kind characters accepted by the C switch.
pub fn sub_50a3b0_is_sprite_kind(kind: u8) -> bool {
    matches!(kind, b'H' | b'T' | b'S' | b'R' | b'B' | b'P')
}

/// `sub_50A3B0`: colour selected from the second sprite character.
pub fn sub_50a3b0_palette(sub: u8) -> u32 {
    let mut color = 0x00FF_FFFF;
    if sub < 0x52 {
        if sub >= 0x42 {
            if sub <= 0x42 {
                color = 255;
            } else if sub == 79 {
                color = 14_984_192;
            }
        }
    } else if sub <= 0x52 {
        color = 16_711_680;
    } else if sub >= 0x57 {
        if sub <= 0x57 {
            color = 0x00FF_FFFF;
        } else if sub == 89 {
            color = 16_776_960;
        }
    }
    color
}

/// `sub_50A3B0`: the ARGB multiply by 166/256 used in every sprite branch.
pub fn sub_50a3b0_scale_166(color: u32) -> u32 {
    let low = ((166u64 * (color & 0x00FF_00FF) as u64) >> 8) as u32 & 0x00FF_00FF;
    let high = ((166u64 * ((color & 0xFF00_FF00) >> 8) as u64) >> 8) as u32 & 0xFF00_FF00;
    low | high
}

/// `sub_50A3B0`: headlight/beacon phase `(3*digit + tick) % (1 << shift)`.
pub fn sub_50a3b0_phase(digit: u32, tick: u32, shift: u32) -> Option<u32> {
    if shift >= 32 {
        return None;
    }
    Some((3 * digit).wrapping_add(tick) % (1u32 << shift))
}

/// `sub_50A3B0`: the headlight gate shared by the H and S branches:
/// `flags & 0x20`, field 1772 and the blob category test.
pub fn sub_50a3b0_headlight_allowed(flags504: u8, field1772_nonzero: bool) -> bool {
    flags504 & 0x20 != 0 && field1772_nonzero
}

/// `sub_50A3B0`: time-based brightness: first `1 - seconds * 1/765 * 0.3`,
/// then clamped into `[0.7, 1.0]` (pairfinal floats `0.7` and `1.0`).
pub fn sub_50a3b0_brightness(seconds: f64) -> f64 {
    let v = 1.0 - seconds * 0.0013071895424836603 * 0.3;
    v.clamp(0.7, 1.0)
}

/// `sub_50A3B0`: clamping of the x87 integer alpha before packing
/// `(alpha << 24) | color`.
pub fn sub_50a3b0_alpha_byte(value: i32) -> u8 {
    value.clamp(0, 255) as u8
}

// ---------------------------------------------------------------------------
// 0x0050DD60 -- vehicle sprite state gates and depth alpha
// ---------------------------------------------------------------------------

/// `sub_50DD60`: the `v7 = field[692]` visibility predicate.
pub fn sub_50dd60_show_state(mode: u32, child36: u32) -> bool {
    match mode {
        0 => true,
        1 => child36 == 0,
        _ => false,
    }
}

/// `sub_50DD60`: forced disable when enhanced detail is enabled or the view
/// kind is 3.
pub fn sub_50dd60_allow_primary(show: bool, enhanced: bool, view_kind: u32) -> bool {
    show && !enhanced && view_kind != 3
}

/// `sub_50DD60`: repeated three-value clamp into `[-0.1, 0.1]`.
pub fn sub_50dd60_clamp_depth(value: f32) -> f32 {
    value.clamp(-0.1, 0.1)
}

/// `sub_50DD60`: accumulation followed by the depth clamp.
pub fn sub_50dd60_accumulate_depth(base: f32, extra: f32) -> f32 {
    sub_50dd60_clamp_depth(base + extra)
}

/// `sub_50DD60`: detail gate `field[2312] < 100.0` (`0x42C80000`).
pub fn sub_50dd60_detail_below_100(field2312: f32) -> bool {
    field2312 < 100.0
}

/// `sub_50DD60`: `flags & mask == 0` sub-draw gates for the car body parts.
pub fn sub_50dd60_mask_clear(flags: u8, mask: u8) -> bool {
    flags & mask == 0
}

// ---------------------------------------------------------------------------
// 0x0050F5F0 -- wheel-box corners, thresholds and classification
// ---------------------------------------------------------------------------

/// `sub_50F5F0`: the 24-float corner block starting at `v24[0]`.
/// Order: `(-,+,+), (+,+,+), (+,+,-), (-,+,-), (-,-,+), (+,-,+), (+,-,-), (-,-,-)`.
pub fn sub_50f5f0_wheel_corners(x: f32, y: f32, z: f32) -> [[f32; 3]; 8] {
    [
        [-x, y, z],
        [x, y, z],
        [x, y, -z],
        [-x, y, -z],
        [-x, -y, z],
        [x, -y, z],
        [x, -y, -z],
        [-x, -y, -z],
    ]
}

/// `sub_50F5F0`: handbrake flag 0x10 scales the first three thresholds by
/// 1.5; `alt_mode` then scales those three by 0.85 (`dbl_59E407`), and the
/// final common scale is applied to all four.  Base thresholds from the
/// pairfinal table `flt_5BEC6C..78` are 25, 50, 100, 300.
pub fn sub_50f5f0_thresholds(handbrake: bool, alt_mode: bool, common_scale: f32) -> [f32; 4] {
    let mut t = [25.0f32, 50.0, 100.0, 300.0];
    let first_scale = if handbrake { 1.5 } else { 1.0 };
    for v in t.iter_mut().take(3) {
        *v *= first_scale;
        if alt_mode {
            *v *= 0.85;
        }
    }
    for v in t.iter_mut() {
        *v *= common_scale;
    }
    t
}

/// `sub_50F5F0`: final return-code cascade.  The first threshold is only
/// compared when non-zero.  Returns -1 above/equal to the fourth threshold.
pub fn sub_50f5f0_classify(total: f64, t: [f64; 4]) -> i32 {
    if t[0] != 0.0 && total < t[0] {
        return 0;
    }
    if total < t[1] {
        return 1;
    }
    if total < t[2] {
        return 2;
    }
    if total >= t[3] {
        -1
    } else {
        3
    }
}

/// `sub_50F5F0`: flag 0x10 on the `+504` byte raises radius scale to 1.5.
pub fn sub_50f5f0_radius_scale(flags504: u8) -> f64 {
    if flags504 & 0x10 != 0 {
        1.5
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// 0x00516570 -- awaited file/resource startup
// ---------------------------------------------------------------------------

/// `sub_516570`: the two NUL-terminated string copies use a two-byte stride
/// and include the terminating zero.  This safe equivalent returns the
/// number of bytes copied (`min(src.len(), dst.len())`).
pub fn sub_516570_copy_cstr(src: &[u8], dst: &mut [u8]) -> usize {
    let limit = src.len().min(dst.len());
    let mut n = 0;
    while n < limit {
        let v = src[n];
        dst[n] = v;
        n += 1;
        if v == 0 {
            break;
        }
    }
    n
}

/// `sub_516570`: initial flag block (`word_82650C=1`, `dword_852EE0=0`,
/// `dword_852EDC=0`, `dword_7C4D3C=0`, `dword_853568=0`).
pub fn sub_516570_initial_flags() -> [u32; 5] {
    [1, 0, 0, 0, 0]
}

/// `sub_516570`: final wait loop result.  An abort condition returns 5; the
/// completed flag returns 0; otherwise the loop keeps polling.
pub fn sub_516570_wait_result(abort_ready: bool, completed: bool) -> Option<i32> {
    if abort_ready {
        Some(5)
    } else if completed {
        Some(0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00529580 -- billboard batch records and visibility offsets
// ---------------------------------------------------------------------------

/// `sub_529580`: the fixed batch reserve is 600 records of 192 bytes
/// (`115200` bytes).  Returns false when the end pointer would exceed the
/// render arena limit.
pub fn sub_529580_can_allocate(used: u32, limit: u32) -> bool {
    used.checked_add(115_200).is_some_and(|end| end <= limit)
}

/// `sub_529580`: byte offset of the per-entry visibility byte
/// (`&v122[2*slot + 116 + (player==1)]`).
pub fn sub_529580_visibility_offset(slot: u32, player: bool) -> usize {
    116 + 2 * slot as usize + usize::from(player)
}

/// `sub_529580`: byte offset of the per-vehicle corner pick
/// (`&v122[16*slot + 84 + 8*(player==1)]`).
pub fn sub_529580_vertex_offset(slot: u32, player: bool) -> usize {
    84 + 16 * slot as usize + 8 * usize::from(player)
}

/// `sub_529580`: record screening.  Mode 1 suppresses entries whose flag byte
/// 121 has bit 0; a zero type word also suppresses the entry.
pub fn sub_529580_entry_visible(mode: u32, flag121: u8, entry_type: u32) -> bool {
    if mode == 1 && flag121 & 1 != 0 {
        return false;
    }
    entry_type != 0
}

/// `sub_529580`: inverse depth with the `0.000015259022` zero replacement
/// (inverse 65535, as in the C's `fabs(v114)==0.0` branch).
pub fn sub_529580_inv_depth(depth: f32) -> f32 {
    let w = if depth == 0.0 { 0.000015259022 } else { depth };
    1.0 / w
}

/// `sub_529580`: buffer gate for `n` records: `192*n <= 115200` and
/// `n <= 600`.
pub fn sub_529580_batch_bytes(n: u32) -> Option<u32> {
    if n <= 600 {
        Some(n * 192)
    } else {
        None
    }
}

/// `sub_529580`: the fast-path disjunction that skips `sub_5273C0`.
/// `None` means the C body calls `sub_5273C0` and its result decides.
pub fn sub_529580_skip_surface_check(
    has_object: bool,
    special_kind: bool,
    clip_code: u8,
    vehicle_selector: u32,
    depth: f32,
) -> Option<bool> {
    if !has_object || special_kind || clip_code != 0 || vehicle_selector != 0 || depth >= 3.0 {
        Some(true)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_456c00_clip_and_pack() {
        let inside: Sub456c00Vertex = [100.0, 300.0, 0.5, 2.0, 4.0, 10.0, 20.0, 30.0, 40.0];
        assert_eq!(sub_456c00_clip_code(&inside), 0);
        assert_eq!(
            sub_456c00_clip_code(&[-1.0, 300.0, 0.5, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
            1
        );
        assert_eq!(
            sub_456c00_clip_code(&[3841.0, 300.0, 0.5, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
            2
        );
        assert_eq!(
            sub_456c00_clip_code(&[100.0, 119.9, 0.5, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
            8
        );
        assert_eq!(
            sub_456c00_clip_code(&[100.0, 2040.1, 0.5, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
            4
        );
        assert_eq!(
            sub_456c00_clip_code(&[100.0, 300.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
            16
        );

        let tri = [
            [-10.0, 300.0, 0.5, 0.0, 0.0, 10.0, 20.0, 30.0, 40.0],
            [10.0, 300.0, 0.5, 0.0, 0.0, 10.0, 20.0, 30.0, 40.0],
            [10.0, 400.0, 0.5, 0.0, 0.0, 10.0, 20.0, 30.0, 40.0],
        ];
        let clipped = sub_456c00_clip_triangle(&tri).unwrap();
        assert_eq!(clipped.len(), 4);
        assert!(clipped.iter().all(|v| v[0] >= 0.0));
        let has_300 = clipped
            .iter()
            .any(|v| (v[0] - 0.0).abs() < 1e-4 && (v[1] - 300.0).abs() < 1e-4);
        let has_350 = clipped
            .iter()
            .any(|v| (v[0] - 0.0).abs() < 1e-4 && (v[1] - 350.0).abs() < 1e-4);
        assert!(has_300 && has_350);

        let depth_tri = [
            [100.0, 500.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [200.0, 500.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [200.0, 600.0, 0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        ];
        let depth_clipped = sub_456c00_clip_triangle(&depth_tri).unwrap();
        assert!(depth_clipped.len() >= 3);
        assert!(depth_clipped.iter().all(|v| v[2] >= 0.0 && v[2] <= 1.0));
        assert_eq!(
            depth_clipped
                .iter()
                .filter(|v| (v[2] - 1.0).abs() < 1e-5)
                .count(),
            2
        );

        let packed = sub_456c00_pack_vertex(&inside);
        assert_eq!(packed[0], 100.0);
        assert_eq!(packed[1], 300.0);
        assert!((packed[2] - 0.6).abs() < 1e-6);
        assert_eq!(packed[3], 0.5);
        assert_eq!(packed[4].to_bits(), 0x0A14_1E28);
        assert_eq!(packed[5], 0.0);
        assert_eq!(packed[6], 4.0);
        assert_eq!(packed[7], 8.0);
        let outside = sub_456c00_pack_vertex(&[0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert!((outside[2] - 0.2).abs() < 1e-6);
    }

    #[test]
    fn sub_449b30_slip_update() {
        assert!(!sub_449b30_should_update(1, 0, 0, 1.0, 0x1_0000));
        assert!(sub_449b30_should_update(0, 0, 0, 1.0, 0x1_0000));
        assert!(sub_449b30_should_update(2, 0, 0, 1.0, 0x80000));
        assert!(sub_449b30_should_update(0, 0, 0, 1.0, 0x8000_0000));
        assert!(!sub_449b30_should_update(0, 0, 0, 1.0, 0));
        assert!(!sub_449b30_should_update(0, 1, 3, 1.0, 0x1_0000));
        assert!(!sub_449b30_should_update(0, 1, 4, 1.0, 0x1_0000));
        assert!(!sub_449b30_should_update(0, 0, 0, 0.0, 0x1_0000));
        assert!(!sub_449b30_should_update(0, 0, 0, 1.0, 0x6_0000 | 9));
        assert!(!sub_449b30_should_update(0, 0, 0, 1.0, 0x6_0000 | 11));
        assert!(sub_449b30_should_update(0, 0, 0, 1.0, 0x6_0000 | 10));

        let hi = sub_449b30_slip_coefficient(12.0);
        let lo = sub_449b30_slip_coefficient(6.0);
        assert!((hi - 0.2 * 0.1 / 42.0).abs() < 1e-15);
        assert!((lo - 0.2 / 42.0).abs() < 1e-12);
        assert_eq!(sub_449b30_special_half(0x6_0000 | 9), None);
        assert_eq!(sub_449b30_special_half(0x6_0000 | 11), None);
        assert_eq!(sub_449b30_special_half(0x6_0000 | 10), Some(0.5));
        assert_eq!(sub_449b30_special_half(0x1_0000), Some(1.0));
        assert_eq!(sub_449b30_clamped_add(0.9, 0.2, 1.0), 1.0);
        assert_eq!(sub_449b30_clamped_add(-0.9, -0.2, 1.0), -1.0);
        assert_eq!(sub_449b30_clamped_add(0.2, 0.1, 0.25), 0.25);
    }

    #[test]
    fn sub_44bd80_damping_numbers() {
        assert_eq!(sub_44bd80_clamp(1.5, 1.0), 1.0);
        assert_eq!(sub_44bd80_clamp(-1.5, 1.0), -1.0);
        assert_eq!(sub_44bd80_clamp(0.25, 1.0), 0.25);
        let (a, b) = sub_44bd80_rotational_gains(10.0);
        assert_eq!(a.to_bits(), (f32::from_bits(0x3BFA4FA5) * 10.0).to_bits());
        assert_eq!(b.to_bits(), (0.0125f32 * 10.0).to_bits());
        assert!((sub_44bd80_steer_accel(96.0) - 1.0).abs() < 1e-6);
        assert_eq!(sub_44bd80_decay(8.0), 6.0);
        assert_eq!(sub_44bd80_counter_step(5, 0.5), 4);
        assert_eq!(sub_44bd80_counter_step(5, 0.49), 3);
        assert_eq!(sub_44bd80_counter_step(1, 0.0), 0);
        assert_eq!(sub_44bd80_counter_step(0, 0.0), 0);
    }

    #[test]
    fn sub_44c430_collision_codes() {
        assert_eq!(sub_44c430_action(0x1_0000, 3, 7, true, 0), Some(7));
        assert_eq!(sub_44c430_action(0x2_0000, 3, 4, true, 0), Some(4));
        assert_eq!(sub_44c430_action(0x3_0000, 3, 4, true, 0), None);
        assert_eq!(sub_44c430_action(0x4_0000, 3, 4, true, 0), Some(18));
        assert_eq!(sub_44c430_action(0x4_0000, 6, 4, true, 0), Some(18));
        assert_eq!(sub_44c430_action(0x4_0000, 9, 4, true, 0), Some(6));
        assert_eq!(sub_44c430_profile_action(8), Some(5));
        assert_eq!(sub_44c430_profile_action(16), None);
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, false, 0), Some(5));
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, true, 0), Some(5));
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, true, 1), Some(10));
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, true, 2), Some(10));
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, true, 3), Some(9));
        assert_eq!(sub_44c430_action(0x5_0000, 3, 4, true, 4), Some(0));
        assert_eq!(sub_44c430_action(0x6_0000, 3, 4, true, 0), Some(3));
        assert_eq!(sub_44c430_action(0x7_0000, 3, 4, true, 0), None);
        assert_eq!(sub_44c430_impact_effect(99.9, 0), 9);
        assert_eq!(sub_44c430_impact_effect(100.0, 0), 19);
        assert_eq!(sub_44c430_impact_effect(499.0, 0), 19);
        assert_eq!(sub_44c430_impact_effect(500.0, 0), 18);
        assert_eq!(sub_44c430_impact_effect(999.0, 0), 18);
        assert_eq!(sub_44c430_impact_effect(1000.0, 0), 5);
        assert_eq!(sub_44c430_impact_effect(1000.0, 3), 9);
        assert_eq!(sub_44c430_medium_hit(0.89), 5);
        assert_eq!(sub_44c430_medium_hit(0.9), 0);
    }

    #[test]
    fn sub_480c70_row_geometry() {
        assert_eq!(sub_480c70_bar_edges(100, 160), [100, 115, 212, 245]);
        assert_eq!(sub_480c70_row_y(50), 66);
        assert_eq!(
            sub_480c70_unselected_colors(0, false, false),
            (0x0034_F9D5, Some(0x0034_F9D5))
        );
        assert_eq!(
            sub_480c70_unselected_colors(0, true, false),
            (0x00FF_FFFF, Some(0x00FF_FFFF))
        );
        assert_eq!(
            sub_480c70_unselected_colors(1, false, true),
            (0x0134_F9D5, Some(0xFF00_0040))
        );
        assert_eq!(
            sub_480c70_selected_colors(0, true, false),
            (0x00FF_FFFF, None)
        );
        assert_eq!(
            sub_480c70_selected_colors(0, false, true),
            (0x00FF_FFFF, Some(0xFF00_0040))
        );
        assert_eq!(
            sub_480c70_selected_colors(1, false, false),
            (0x01FF_FFFF, Some(0x00FF_FFFF))
        );
    }

    #[test]
    fn sub_483270_menu_layout() {
        assert_eq!(
            sub_483270_footer_positions(100, 80, 740, 560),
            [(95, 544), (115, 544), (420, 544), (724, 544)]
        );
        assert_eq!(sub_483270_item_position(100, 80, 2), (130, 85));
        assert_eq!(sub_483270_scroll_result(None, 5, 10, 10), (10, false));
        assert_eq!(sub_483270_scroll_result(Some(-1), 5, 10, 10), (9, true));
        assert_eq!(sub_483270_scroll_result(Some(0), 5, 10, 10), (10, false));
        assert_eq!(sub_483270_scroll_result(Some(3), 5, 10, 10), (13, true));
        assert_eq!(sub_483270_scroll_result(Some(5), 5, 10, 10), (11, true));
        assert_eq!(sub_483270_text_color(0, true), 0xFFFF_FFFF);
        assert_eq!(sub_483270_text_color(0, false), 0x001A_7C6B);
        assert_eq!(sub_483270_text_color(2, false), 0x021A_7C6B);
    }

    #[test]
    fn sub_4b9540_and_sub_4bb410_layout() {
        assert_eq!(
            sub_4b9540_colors(0, 0, true, false),
            (0xFF90_8080, 0x0044_4444)
        );
        assert_eq!(
            sub_4b9540_colors(0, 1, true, false),
            (0xFF34_F9D5, 0x00FF_FFFF)
        );
        assert_eq!(
            sub_4b9540_colors(0, 1, true, true),
            (0xFFFF_FFFF, 0x00FF_FFFF)
        );
        assert_eq!(
            sub_4b9540_colors(0, 0, false, false),
            (0xFF34_F9D5, 0x00FF_FFFF)
        );
        assert_eq!(
            sub_4b9540_colors(1, 0, false, false),
            (0xFF90_8080, 0x0044_4444)
        );
        assert_eq!(
            sub_4b9540_inner_rects(100, 50, 200, 40),
            [[116, 52, 284, 88], [101, 52, 299, 88]]
        );
        assert_eq!(
            sub_4bb410_bar_edges(100, 200, 10, 20, 30, 40, 50, 60),
            [116, 27, 67, 53, 63, 284]
        );
        assert_eq!(sub_4bb410_percent_cast(12.344), 12);
        assert_eq!(sub_4bb410_percent_cast(-12.344), -12);
        assert_eq!(sub_4bb410_percent_cast(0.0), 0);
    }

    #[test]
    fn sub_4cbcf0_grid_and_colours() {
        assert_eq!(sub_4cbcf0_level(-3), 1);
        assert_eq!(sub_4cbcf0_level(0), 1);
        assert_eq!(sub_4cbcf0_level(12), 12);
        assert_eq!(sub_4cbcf0_level(13), 12);
        assert_eq!(sub_4cbcf0_alpha_factor(1.0), 0xff);
        assert_eq!(sub_4cbcf0_alpha_factor(1.5), 0xff);
        assert_eq!(sub_4cbcf0_alpha_factor(0.5), 0x80);
        assert_eq!(sub_4cbcf0_alpha_factor(0.0), 0);
        assert_eq!(sub_4cbcf0_scale_argb(0xFF80_FF80, 0x80), 0x0040_8040);
        assert_eq!(sub_4cbcf0_scale_argb(0xFFFF_FFFF, 0xFF), 0x00FE_01FE);
        assert!((sub_4cbcf0_fade(60, 100) - 0.4).abs() < 1e-6);
        assert!((sub_4cbcf0_depth_alpha(3000.0, 1.0) - 0.5).abs() < 1e-5);
        assert!(sub_4cbcf0_depth_in_range(6000.0));
        assert!(!sub_4cbcf0_depth_in_range(6000.1));
        assert_eq!(sub_4cbcf0_grid_bytes(1), 192);
        assert_eq!(sub_4cbcf0_grid_bytes(2), 768);
        assert_eq!(sub_4cbcf0_grid_bytes(12), 27648);
    }

    #[test]
    fn sub_4f8610_binding_dispatch() {
        assert_eq!(sub_4f8610_slot_count(0), Some(45));
        assert_eq!(sub_4f8610_slot_count(1), Some(42));
        assert_eq!(sub_4f8610_slot_count(2), Some(10));
        assert_eq!(sub_4f8610_slot_count(3), Some(66));
        assert_eq!(sub_4f8610_slot_count(4), Some(9));
        assert_eq!(sub_4f8610_slot_count(5), None);
        assert_eq!(sub_4f8610_return_value(0, -1), -1);
        assert_eq!(sub_4f8610_return_value(4, -1), -1);
        assert_eq!(sub_4f8610_return_value(0, 0x1234), 0x1234);
        assert_eq!(sub_4f8610_return_value(5, -1), -1);
        assert_eq!(sub_4f8610_return_value(5, 0x1234), 0x1234);
        assert_eq!(sub_4f8610_return_value(6, 0x1234), -1);
        assert_eq!(
            sub_4f8610_binding(-1, Some(0x1111)),
            Sub4f8610Binding::SentinelStub
        );
        assert_eq!(
            sub_4f8610_binding(0x1000, Some(0x1111)),
            Sub4f8610Binding::Resolved(0x1111)
        );
        assert_eq!(
            sub_4f8610_binding(0x1000, None),
            Sub4f8610Binding::MissingStub
        );
    }

    #[test]
    fn sub_500f20_steering_and_speed() {
        assert_eq!(sub_500f20_steer_lock(false, 2, 10), 0);
        assert_eq!(sub_500f20_steer_lock(true, 1, 0), 3);
        assert_eq!(sub_500f20_steer_lock(true, 2, 0), 4);
        assert_eq!(sub_500f20_steer_lock(true, 0, 0), 1);
        assert_eq!(sub_500f20_steer_lock(true, 1, 382), 384);
        assert_eq!(sub_500f20_steer_lock(true, 1, 384), 384);
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3E80_0000, 0),
            (1.0, true)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3F00_0000, 0),
            (2.0, false)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(2.0, 1.0, 0x3F00_0000, 1),
            (1.0, true)
        );
        assert_eq!(
            sub_500f20_positive_slip_clamp(-2.0, 1.0, 0x3E80_0000, 1),
            (-2.0, false)
        );
        assert_eq!(sub_500f20_speed_magnitude(3.0, 4.0), 5.0);
        assert_eq!(sub_500f20_prescale(2.0, 1.5), 3.0);
    }

    #[test]
    fn sub_501860_inertia_and_gear_scale() {
        assert_eq!(
            sub_501860_inertia_terms(1.0, 2.0, 3.0),
            [-16.0, -32.0, -48.0]
        );
        assert_eq!(sub_501860_gear_scale(11.0f32.to_bits()), None);
        assert!(sub_501860_gear_scale(11.2f32.to_bits()).is_some());
        let got = sub_501860_gear_scale(20.0f32.to_bits()).unwrap();
        let want = 0.0694444477558136f64 / (20.0 - 11.175749778747559) + 0.02777777798473835;
        assert!((got - want).abs() < 1e-15);
        assert_eq!(sub_501860_damping_scale(0.0), 1.0);
        assert_eq!(sub_501860_damping_scale(1.0), 0.75);
        assert_eq!(sub_501860_damping_scale(4.0), 0.0);
        assert!((sub_501860_side_force_cap(10.0, 0.1) - 3.2).abs() < 1e-6);
        assert_eq!(sub_501860_side_force_cap(1.0, 0.1), 1.0);
    }

    #[test]
    fn sub_507900_plate_geometry() {
        assert_eq!(sub_507900_plate_size(true, true), (-0.3, 0.05));
        assert_eq!(sub_507900_plate_size(true, false), (0.3, 0.05));
        assert_eq!(sub_507900_plate_size(false, true), (-0.2, 0.08));
        assert_eq!(sub_507900_plate_size(false, false), (0.2, 0.08));
        let c = sub_507900_plate_corners([1.0, 2.0, 3.0], 0.3, 0.05);
        assert_eq!(
            c,
            [
                [0.7, 2.05, 3.0],
                [1.3, 2.05, 3.0],
                [1.3, 1.95, 3.0],
                [0.7, 1.95, 3.0]
            ]
        );
    }

    #[test]
    fn sub_5092f0_projection_and_clip() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_5092f0_project([1.0, 2.0, 3.0], [0.0, 0.0, 0.0], identity),
            (1.0, 2.0)
        );
        assert_eq!(
            sub_5092f0_project([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], identity),
            (0.5, 0.5)
        );
        assert_eq!(sub_5092f0_unit_clip_code(0.5, 0.5), 0);
        assert_eq!(sub_5092f0_unit_clip_code(-0.1, 0.5), 1);
        assert_eq!(sub_5092f0_unit_clip_code(0.5, -0.1), 2);
        assert_eq!(sub_5092f0_unit_clip_code(1.1, 0.5), 4);
        assert_eq!(sub_5092f0_unit_clip_code(0.5, 1.1), 8);
        assert_eq!(sub_5092f0_unit_clip_code(1.0, 1.0), 0);
        let (sx, sy, inv) = sub_5092f0_screen_point(1.0, 2.0, 2.0);
        let h = f32::from_bits(0x44B4_DA6E);
        let v = f32::from_bits(0xC4B4_DA6E);
        assert!((sx - (1920.0 + h * 0.5)).abs() < 1e-3);
        assert!((sy - (1020.0 + v)).abs() < 1e-3);
        assert_eq!(inv, 0.5);
        let (_, _, inv0) = sub_5092f0_screen_point(1.0, 1.0, 0.0);
        assert!((inv0 - 65535.0).abs() < 1.0);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 100.0, 0.5), 8);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 3000.0, 0.5), 4);
        assert_eq!(sub_5092f0_screen_clip_code(-1.0, 500.0, 0.5), 1);
        assert_eq!(sub_5092f0_screen_clip_code(5000.0, 500.0, 0.5), 2);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 500.0, 1.0), 16);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 500.0, -0.5), 16);
        assert_eq!(sub_5092f0_screen_clip_code(100.0, 500.0, 0.9999), 0);
    }

    #[test]
    fn sub_50a3b0_particle_numbers() {
        for k in b"HTSRBP" {
            assert!(sub_50a3b0_is_sprite_kind(*k));
        }
        assert!(!sub_50a3b0_is_sprite_kind(b'X'));
        assert_eq!(sub_50a3b0_palette(b'B'), 255);
        assert_eq!(sub_50a3b0_palette(b'O'), 14_984_192);
        assert_eq!(sub_50a3b0_palette(b'R'), 16_711_680);
        assert_eq!(sub_50a3b0_palette(b'W'), 0x00FF_FFFF);
        assert_eq!(sub_50a3b0_palette(b'Y'), 16_776_960);
        assert_eq!(sub_50a3b0_palette(b'P'), 0x00FF_FFFF);
        assert_eq!(sub_50a3b0_palette(b'X'), 0x00FF_FFFF);
        assert_eq!(sub_50a3b0_scale_166(0xFFFF_FFFF), 0x00A5_5AA5);
        assert_eq!(sub_50a3b0_scale_166(0x80FF_8040), 0x00A5_0029);
        assert_eq!(sub_50a3b0_phase(2, 100, 3), Some(2));
        assert_eq!(sub_50a3b0_phase(0, 8, 3), Some(0));
        assert_eq!(sub_50a3b0_phase(1, 0, 32), None);
        assert!(sub_50a3b0_headlight_allowed(0x20, true));
        assert!(!sub_50a3b0_headlight_allowed(0x00, true));
        assert!(!sub_50a3b0_headlight_allowed(0x20, false));
        assert!((sub_50a3b0_brightness(0.0) - 1.0).abs() < 1e-12);
        assert!((sub_50a3b0_brightness(1000.0) - 0.7).abs() < 1e-12);
        assert!((sub_50a3b0_brightness(250.0) - 0.9019607843137255).abs() < 1e-12);
        assert_eq!(sub_50a3b0_alpha_byte(-1), 0);
        assert_eq!(sub_50a3b0_alpha_byte(256), 255);
        assert_eq!(sub_50a3b0_alpha_byte(128), 128);
    }

    #[test]
    fn sub_50dd60_draw_gates() {
        assert!(sub_50dd60_show_state(0, 1));
        assert!(sub_50dd60_show_state(1, 0));
        assert!(!sub_50dd60_show_state(1, 1));
        assert!(!sub_50dd60_show_state(2, 0));
        assert!(!sub_50dd60_show_state(3, 0));
        assert!(sub_50dd60_allow_primary(true, false, 0));
        assert!(!sub_50dd60_allow_primary(true, true, 0));
        assert!(!sub_50dd60_allow_primary(true, false, 3));
        assert!(!sub_50dd60_allow_primary(false, false, 0));
        assert_eq!(sub_50dd60_clamp_depth(-0.2), -0.1);
        assert_eq!(sub_50dd60_clamp_depth(0.0), 0.0);
        assert_eq!(sub_50dd60_clamp_depth(0.2), 0.1);
        assert_eq!(sub_50dd60_accumulate_depth(0.08, 0.05), 0.1);
        assert!(sub_50dd60_detail_below_100(99.9));
        assert!(!sub_50dd60_detail_below_100(100.0));
        assert!(sub_50dd60_mask_clear(0xFE, 1));
        assert!(!sub_50dd60_mask_clear(0xFF, 1));
    }

    #[test]
    fn sub_50f5f0_wheels_and_thresholds() {
        let corners = sub_50f5f0_wheel_corners(1.0, 2.0, 3.0);
        assert_eq!(
            corners,
            [
                [-1.0, 2.0, 3.0],
                [1.0, 2.0, 3.0],
                [1.0, 2.0, -3.0],
                [-1.0, 2.0, -3.0],
                [-1.0, -2.0, 3.0],
                [1.0, -2.0, 3.0],
                [1.0, -2.0, -3.0],
                [-1.0, -2.0, -3.0]
            ]
        );
        assert_eq!(
            sub_50f5f0_thresholds(false, false, 1.0),
            [25.0, 50.0, 100.0, 300.0]
        );
        let hs = sub_50f5f0_thresholds(true, false, 1.0);
        assert_eq!(hs, [37.5, 75.0, 150.0, 300.0]);
        let alt = sub_50f5f0_thresholds(false, true, 0.5);
        for (got, want) in alt.iter().zip([10.625f32, 21.25, 42.5, 150.0]) {
            assert!((got - want).abs() < 1e-4);
        }
        assert_eq!(sub_50f5f0_classify(10.0, [25.0, 50.0, 100.0, 300.0]), 0);
        assert_eq!(sub_50f5f0_classify(30.0, [25.0, 50.0, 100.0, 300.0]), 1);
        assert_eq!(sub_50f5f0_classify(60.0, [25.0, 50.0, 100.0, 300.0]), 2);
        assert_eq!(sub_50f5f0_classify(200.0, [25.0, 50.0, 100.0, 300.0]), 3);
        assert_eq!(sub_50f5f0_classify(300.0, [25.0, 50.0, 100.0, 300.0]), -1);
        assert_eq!(sub_50f5f0_classify(10.0, [0.0, 50.0, 100.0, 300.0]), 1);
        assert_eq!(sub_50f5f0_radius_scale(0x10), 1.5);
        assert_eq!(sub_50f5f0_radius_scale(0x00), 1.0);
    }

    #[test]
    fn sub_516570_startup_helpers() {
        let mut dst = [0xAAu8; 5];
        assert_eq!(sub_516570_copy_cstr(b"AB\0Z", &mut dst), 3);
        assert_eq!(&dst[..3], b"AB\0");
        assert_eq!(dst[3], 0xAA);
        let mut dst2 = [0xAAu8; 2];
        assert_eq!(sub_516570_copy_cstr(b"ABC", &mut dst2), 2);
        assert_eq!(sub_516570_initial_flags(), [1, 0, 0, 0, 0]);
        assert_eq!(sub_516570_wait_result(true, false), Some(5));
        assert_eq!(sub_516570_wait_result(false, true), Some(0));
        assert_eq!(sub_516570_wait_result(false, false), None);
        assert_eq!(sub_516570_wait_result(true, true), Some(5));
    }

    #[test]
    fn sub_529580_batch_records() {
        assert!(sub_529580_can_allocate(0, 115_200));
        assert!(!sub_529580_can_allocate(1, 115_200));
        assert_eq!(sub_529580_visibility_offset(0, false), 116);
        assert_eq!(sub_529580_visibility_offset(0, true), 117);
        assert_eq!(sub_529580_visibility_offset(1, true), 119);
        assert_eq!(sub_529580_vertex_offset(0, false), 84);
        assert_eq!(sub_529580_vertex_offset(1, true), 108);
        assert!(sub_529580_entry_visible(0, 1, 5));
        assert!(!sub_529580_entry_visible(1, 1, 5));
        assert!(sub_529580_entry_visible(1, 0, 5));
        assert!(!sub_529580_entry_visible(0, 0, 0));
        assert_eq!(sub_529580_inv_depth(2.0), 0.5);
        assert!((sub_529580_inv_depth(0.0) - 65535.0).abs() < 1.0);
        assert_eq!(sub_529580_batch_bytes(0), Some(0));
        assert_eq!(sub_529580_batch_bytes(600), Some(115_200));
        assert_eq!(sub_529580_batch_bytes(601), None);
        assert_eq!(
            sub_529580_skip_surface_check(false, false, 0, 0, 1.0),
            Some(true)
        );
        assert_eq!(
            sub_529580_skip_surface_check(true, false, 0, 0, 3.0),
            Some(true)
        );
        assert_eq!(
            sub_529580_skip_surface_check(true, false, 1, 0, 1.0),
            Some(true)
        );
        assert_eq!(
            sub_529580_skip_surface_check(true, false, 0, 1, 1.0),
            Some(true)
        );
        assert_eq!(
            sub_529580_skip_surface_check(true, true, 0, 0, 1.0),
            Some(true)
        );
        assert_eq!(sub_529580_skip_surface_check(true, false, 0, 0, 1.0), None);
    }
}
