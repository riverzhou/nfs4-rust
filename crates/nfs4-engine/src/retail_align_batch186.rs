//! Retail 4.50 alignment batch 186 (`0x00480000..0x00500000`).
//!
//! Each item mirrors a decompiled function from `re/decompiled/all/` and is
//! checked with numeric assertions.  Constants marked as pairfinal values were
//! read from the process-memory dump (`build/rdc/pairfinal.full.bin`); the
//! comments carry the virtual address of the original global or the literal in
//! the decompiled function.

// ---------------------------------------------------------------------------
// 0x004D36D0 / 0x004D3A70 / 0x004D4980 / 0x004D4C00: glow ribbon builders
// ---------------------------------------------------------------------------

/// Constants used by the four glow ribbon builders.  The four functions have
/// the same shape but each reads its own block of float constants from .rdata.
#[derive(Clone, Copy, Debug)]
pub struct RibbonSpec {
    /// `flt_599903`-style chord scale.
    pub chord_scale: f32,
    /// `flt_599907`-style midpoint fraction applied to the chord.
    pub midpoint: f32,
    /// `flt_59990B`-style midpoint fraction applied to the width.
    pub x_midpoint: f32,
    /// Linear angle scale applied to the turn input.
    pub angle_scale: f32,
    /// Constant angle offset.
    pub angle_bias: f32,
    /// Angle turn frequency (2*pi in the retail table).
    pub angle_cycles: f32,
    /// Radial amplitude scale.
    pub radial_scale: f32,
    /// Height frequency.
    pub height_scale: f32,
    /// Half-width scale.
    pub edge_scale: f32,
    /// Y bias applied for the first draw call only.
    pub first_pass_bias: f32,
}

pub const RIBBON_4D36D0: RibbonSpec = RibbonSpec {
    chord_scale: 0.015625,
    midpoint: 0.5,
    x_midpoint: 0.5,
    angle_scale: 0.007456333_376_467_228,
    angle_bias: 0.25,
    angle_cycles: 6.283185_482_025_146_5,
    radial_scale: 1.25,
    height_scale: 21.333_334,
    edge_scale: 4.0,
    first_pass_bias: -1.0,
};

pub const RIBBON_4D3A70: RibbonSpec = RibbonSpec {
    chord_scale: 0.01,
    midpoint: 0.5,
    x_midpoint: 0.55,
    angle_scale: 0.006391_142_960_637_808,
    angle_bias: 0.35,
    angle_cycles: 6.283185_482_025_146_5,
    radial_scale: 1.25,
    height_scale: 33.333_332,
    edge_scale: 4.0,
    first_pass_bias: -1.0,
};

pub const RIBBON_4D4980: RibbonSpec = RibbonSpec {
    chord_scale: 0.015625,
    midpoint: 0.5,
    x_midpoint: 0.5,
    angle_scale: 8.547_008_474_124_596e-05,
    angle_bias: 0.319999_992_847_442_6,
    angle_cycles: 6.283185_482_025_146_5,
    radial_scale: 1.25,
    height_scale: 21.333_334,
    edge_scale: 4.0,
    first_pass_bias: -1.0,
};

pub const RIBBON_4D4C00: RibbonSpec = RibbonSpec {
    chord_scale: 0.012345_679_104_328_156,
    midpoint: 0.5,
    x_midpoint: 0.5,
    angle_scale: 8.547_008_474_124_596e-05,
    angle_bias: 0.349999_994_039_535_5,
    angle_cycles: 6.283185_482_025_146_5,
    radial_scale: 1.25,
    height_scale: 27.0,
    edge_scale: 4.0,
    first_pass_bias: -1.0,
};

/// Per-pass vertices and layer colour of a ribbon.  `first_pass` has the
/// decompiled `-1.0` y bias; `second_pass` is the base geometry after the
/// `+1.0` correction that precedes the second draw.
#[derive(Clone, Debug, PartialEq)]
pub struct RibbonOutput {
    pub first_pass: [[f32; 2]; 3],
    pub second_pass: [[f32; 2]; 3],
    pub first_color: u32,
    pub second_color: u32,
}

fn glow_ribbon(rect: [f32; 4], turns: f32, spec: &RibbonSpec) -> RibbonOutput {
    let chord = rect[3] - rect[1];
    let v11 = chord * spec.chord_scale;
    let v12 = chord * spec.midpoint + rect[1];
    let v13 = spec.x_midpoint * (rect[2] - rect[0]) + rect[0];
    let angle = (turns * spec.angle_scale + spec.angle_bias) * spec.angle_cycles;
    let cos_v = (angle as f64).cos() as f32;
    let mut sin_v = (angle as f64).sin() as f32;
    if sin_v == 0.0 {
        // `COERCE_FLOAT(&unk_800000)`: smallest positive normal bit pattern.
        sin_v = f32::from_bits(0x0080_0000);
    }
    let head = [
        v11 * spec.radial_scale * spec.height_scale * cos_v + v12,
        spec.radial_scale * v11 * spec.height_scale * sin_v + v13,
    ];
    let ratio = cos_v / sin_v;
    let length = (ratio * ratio + 1.0).sqrt();
    let slope = -ratio;
    let v5 = v11 * spec.edge_scale * spec.midpoint / length;
    let v7 = spec.edge_scale * v11 * spec.midpoint / length * slope;
    let first = [
        v12 + v5 - cos_v * spec.height_scale * spec.midpoint,
        v13 + v7 - sin_v * spec.height_scale * spec.midpoint,
    ];
    let second = [
        v12 - v5 - cos_v * spec.height_scale * spec.midpoint,
        v13 - v7 - spec.midpoint * (spec.height_scale * sin_v),
    ];
    let base = [head, first, second];
    let mut early = base;
    for point in &mut early {
        point[1] += spec.first_pass_bias;
    }
    RibbonOutput {
        first_pass: early,
        second_pass: base,
        first_color: 0xff20_2020,
        second_color: 0xffff_0000,
    }
}

/// `sub_4D36D0`: first glow ribbon (constants at `0x5998DF..0x5998FF`).
pub fn sub_4d36d0_glow_ribbon(rect: [f32; 4], turns: f32) -> RibbonOutput {
    glow_ribbon(rect, turns, &RIBBON_4D36D0)
}

/// `sub_4D3A70`: second glow ribbon (constants at `0x599903..0x599927`).
pub fn sub_4d3a70_glow_ribbon(rect: [f32; 4], turns: f32) -> RibbonOutput {
    glow_ribbon(rect, turns, &RIBBON_4D3A70)
}

/// `sub_4D4980`: third glow ribbon (constants at `0x59997F..0x59999F`).
pub fn sub_4d4980_glow_ribbon(rect: [f32; 4], turns: f32) -> RibbonOutput {
    glow_ribbon(rect, turns, &RIBBON_4D4980)
}

/// `sub_4D4C00`: fourth glow ribbon (constants at `0x5999A3..0x5999C3`).
pub fn sub_4d4c00_glow_ribbon(rect: [f32; 4], turns: f32) -> RibbonOutput {
    glow_ribbon(rect, turns, &RIBBON_4D4C00)
}

// ---------------------------------------------------------------------------
// 0x004D2F10: glow batch vertex array layout
// ---------------------------------------------------------------------------

/// Decompiled `sub_4D2F10` writes 12 interior vertices and 4 overlay vertices
/// into the THRASH vertex buffers.  Only x, y and colour are written by the
/// function; the remaining `Rvx` fields come from the caller's buffer state.
#[derive(Clone, Debug, PartialEq)]
pub struct GlowBatch {
    pub interior: [[f32; 2]; 12],
    pub overlay: [[f32; 2]; 4],
    pub interior_colors: [Option<u32>; 12],
    pub draw_modes: [u32; 2],
}

/// `sub_4D2F10`: x/y coordinate generation for the four pass glow batch.
///
/// `lift` is `flt_7CB07C` (72.0) for `tall`, otherwise `flt_7CB080` (27.0);
/// `low` is always `flt_7CB080` and `inset` is `flt_7CB08C` (4.5).  These
/// three pairfinal values were read from `0x7CB07C/0x7CB080/0x7CB08C`.
pub fn sub_4d2f10_glow_batch(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: u32,
    tall: bool,
) -> GlowBatch {
    let lift = if tall { 72.0_f32 } else { 27.0_f32 };
    let low = 27.0_f32;
    let inset = 4.5_f32;
    let x1 = x + width;
    let top_outer = y + lift - inset;
    let bottom_outer = y + height - low;
    let bottom_inner = y + height - low - inset;
    let bottom_inner_full = y + height - low - inset; // repeated for clarity
    let _ = bottom_inner_full;
    let interior = [
        [x, top_outer],
        [x1, top_outer],
        [x1, bottom_outer],
        [x, bottom_outer],
        [x, y],
        [x1, y],
        [x1, y + lift],
        [x, y + lift],
        [x, bottom_inner],
        [x1, bottom_inner],
        [x1, y + height],
        [x, y + height],
    ];
    let overlay = [[x, y], [x1, y], [x1, y + height], [x, y + height]];
    let mut interior_colors = [None; 12];
    for item in interior_colors.iter_mut().take(4) {
        *item = Some(color);
    }
    GlowBatch {
        interior,
        overlay,
        interior_colors,
        draw_modes: [3, 4],
    }
}

// ---------------------------------------------------------------------------
// 0x004D51C0: fade quad geometry and alpha
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct FadeQuad {
    pub corners: [[f32; 2]; 4],
    pub colors: [u32; 4],
    pub alpha: u8,
}

/// `sub_4D51C0`: triangular fade wave over the phase, quad extents and colour.
///
/// Constants: `flt_599A1F`=2.0, `dbl_599A23`=2.0, `flt_599A2B`=0.25,
/// `flt_599A2F`=1.5 (all read from the executable image).
#[allow(clippy::too_many_arguments)]
pub fn sub_4d51c0_fade_quad(
    a1: i32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: i32,
    a7: i32,
    a8: u32,
    call_set_colour: bool,
    set_colour: impl FnOnce(u32),
) -> FadeQuad {
    let v15 = f64::from((a7 + a1) % a6) / f64::from(a6);
    let mut v16 = (v15 * 2.0) as f32;
    if v16 > 1.0 {
        v16 = 2.0 - v16;
    }
    let v8 = 1.0 - f64::from(v16);
    let v9: f64 = if 0.25_f64 < v8 { v8 } else { 0.25 };
    let v13 = (v9 * 1.5) as f32;
    let mut alpha = v13 as i32;
    if alpha < 0 {
        alpha = 0;
    } else if alpha > 255 {
        alpha = 255;
    }
    let v17 = a4 * v13;
    let v18 = a5 * v13;
    let color = ((alpha as u32) << 24) | (a8 & 0x00ff_ffff);
    let corners = [
        [a2 - v17, a3 - v18],
        [a2 + v17, a3 - v18],
        [a2 + v17, a3 + v18],
        [a2 - v17, a3 + v18],
    ];
    if call_set_colour {
        set_colour(color);
    }
    FadeQuad {
        corners,
        colors: [color; 4],
        alpha: alpha as u8,
    }
}

// ---------------------------------------------------------------------------
// 0x00488BB0 / 0x0048A740 / 0x00488CB0: layout helpers
// ---------------------------------------------------------------------------

/// `sub_488BB0`: layout offset from two 16.16 fixed-point fields, optionally
/// reduced by the variable phantom width plus one.
pub fn sub_488bb0_layout_offset(
    field86: i32,
    field10: i32,
    alt: bool,
    phantom: impl FnOnce() -> i32,
) -> i32 {
    let mut value = (field86 >> 16) + (field10 >> 16);
    if alt {
        value -= phantom() + 1;
    }
    value
}

/// `sub_48A740`: compute the two scroll anchor globals.
///
/// `flag11_and2` is the `*(a1+11) & 2` test, `root16` is `v6[4]`,
/// `node16` is the shared `*(v7+16)` word, and `alt` drives `sub_488AF0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_48a740_scroll_anchor(
    field12: i32,
    field10: i32,
    field86: i32,
    field94: i32,
    field96: i32,
    field98: i32,
    flag11_and2: bool,
    root16: i32,
    node16: i32,
    alt: bool,
    phantom: impl FnOnce(i32) -> i32,
) -> (i32, i32) {
    let mut count = (field98 >> 16) - (field96 >> 16);
    let mut v1 = field12 >> 16;
    if !flag11_and2 {
        v1 += root16;
    }
    while count != 0 {
        v1 += node16;
        count -= 1;
    }
    let v2 = node16 / 2 + v1;
    let mut y = (field10 >> 16) + (field86 >> 16) - 5;
    if field94 >> 16 > 1 {
        let v3 = if alt { phantom(v2) } else { 0 };
        y -= v3;
    }
    (v2, y)
}

/// `sub_488CB0`: rebuilt panel geometry counters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListLayout {
    pub word88: u16,
    pub word90: u16,
    pub word96: u16,
}

/// `sub_488CB0`: counted list layout (list at +216, root at +220).
#[allow(clippy::too_many_arguments)]
pub fn sub_488cb0_list_layout(
    field92: i32,
    flag11: u8,
    list216: &[i32],
    root_count: i32,
    root_nodes: &[i32],
    alt: bool,
    phantom: u16,
) -> ListLayout {
    let mut v7: i32 = 1;
    for count in list216 {
        v7 += *count + 1;
    }
    let mut word88 = v7 as u16;
    let mut v9 = field92 >> 16;
    let mut v8: i32 = 1;
    if flag11 & 2 == 0 {
        v8 = root_count + 2;
        v9 -= root_count + 1;
    }
    let mut v10: i32 = 0;
    loop {
        v10 += 1;
        let step = root_nodes.get((v10 - 1) as usize).copied().unwrap_or(0) + 1;
        v8 += step;
        v9 -= step;
        if v9 <= 0 || v10 as usize >= root_nodes.len() {
            break;
        }
    }
    if alt {
        word88 = word88.wrapping_add(phantom).wrapping_add(1);
    }
    ListLayout {
        word88,
        word90: v8 as u16,
        word96: v10 as u16,
    }
}

// ---------------------------------------------------------------------------
// 0x004B4D00: automatic brake / deceleration update
// ---------------------------------------------------------------------------

/// State touched by `sub_4B4D00` (offsets relative to the racer object).
#[derive(Clone, Debug, PartialEq)]
pub struct BrakeState {
    pub cooldown224: i32,
    pub active204: u16,
    pub flags8: u8,
    pub engaged208: bool,
    pub last_clock210: u16,
    pub speed180: f32,
    pub accel192: f32,
}

/// `sub_4B4D00`: auto-brake timing gate.
///
/// `flt_5988A2` = 0.0015625, `flt_5988A6` = 128.0, `dbl_5988AA` = 0.25;
/// threshold `flt_7CB08C`-style timer bound is passed as `timer_limit`.
/// `mode` comes from `sub_4EC810()`, `byte260` is the guard at +260.
pub fn sub_4b4d00_auto_brake(
    state: &mut BrakeState,
    a2: bool,
    mode: i32,
    byte260: u8,
    timer_limit: i32,
    now_clock: i32,
) -> bool {
    if state.cooldown224 + 4 > timer_limit {
        return false;
    }
    state.cooldown224 = timer_limit;
    if state.active204 == 0 {
        return true;
    }
    if mode != 13 || byte260 != 0 {
        state.flags8 &= !0x20;
        state.engaged208 = false;
        return true;
    }
    if a2 && !state.engaged208 {
        state.flags8 |= 0x20;
        state.last_clock210 = now_clock as u16;
        state.engaged208 = true;
        state.accel192 = 0.0;
    }
    if state.engaged208 {
        let delta = now_clock - i32::from(state.last_clock210);
        let v6 = f64::from(delta) * f64::from(0.001_562_5_f32);
        state.speed180 -= v6 as f32;
        state.accel192 = (-(v6 * f64::from(128.0_f32)) * 0.25_f64) as f32;
        state.last_clock210 = now_clock as u16;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x004E8D30: race clock accumulator with 264-unit cap
// ---------------------------------------------------------------------------

/// Result of one `sub_4E8D30` call plus the mutated globals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimerAccumulator {
    pub clock: i32,
    pub base: i32,
    pub max_seen: i32,
    pub remainder: i32,
}

/// `sub_4E8D30`: integrate `sub_5563F0` measurements into the race clock.
pub fn sub_4e8d30_accumulate(
    mut acc: TimerAccumulator,
    clock: i32,
    flag52c: bool,
    v5: i32,
) -> (TimerAccumulator, i32) {
    let mut v7 = clock - acc.base;
    if flag52c && v5 > acc.max_seen {
        acc.max_seen = v5;
        let v0 = acc.remainder / 8;
        let mut v1 = v5 - v7 + acc.remainder - v0;
        let v2 = if v1 <= 0 { -v1 } else { v1 };
        if v2 > 264 {
            let v3 = acc.base - (v1 / 8);
            v1 = 0;
            acc.base = v3;
            v7 = clock - v3;
        }
        acc.remainder = v1;
    }
    acc.clock = clock;
    (acc, v7)
}

// ---------------------------------------------------------------------------
// 0x00486C20 / 0x00486D70 / 0x00486E00: slider value helpers
// ---------------------------------------------------------------------------

/// `sub_486C20`: convert a 0..1 slider fraction to a percentage stored at
/// `dword_7C3ECC`, then run five update notifications.
pub fn sub_486c20_slider_percent(value: f32, mut notify: impl FnMut()) -> i32 {
    let v1 = f64::from(value) * f64::from(100.0_f32);
    let result = v1 as i32;
    for _ in 0..5 {
        notify();
    }
    result
}

/// Global writeback produced by `sub_486D70` / `sub_486E00`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SliderWriteback {
    pub dword_7c4714: i32,
    pub dword_7c4718: i32,
    pub reset_calls: u32,
    pub notify_calls: u32,
}

/// `sub_486D70`: horizontal slider.  `flt_5963EC` = 100.0.
pub fn sub_486d70_horizontal_slider(
    value: f32,
    mut writeback: SliderWriteback,
    mut notify: impl FnMut(),
) -> SliderWriteback {
    let v1 = f64::from(value) * f64::from(100.0_f32);
    let mut reset_calls = 0;
    for _ in 0..2 {
        notify();
    }
    if v1 as i32 != 0 {
        writeback.dword_7c4714 = v1 as i32;
        writeback.dword_7c4718 = 0;
        reset_calls += 1;
    }
    for _ in 0..2 {
        notify();
    }
    writeback.reset_calls = reset_calls;
    writeback.notify_calls = 4;
    writeback
}

/// `sub_486E00`: vertical slider.  `flt_5963F0` = 100.0.
pub fn sub_486e00_vertical_slider(
    value: f32,
    mut writeback: SliderWriteback,
    mut notify: impl FnMut(),
) -> SliderWriteback {
    let v1 = f64::from(value) * f64::from(100.0_f32);
    let mut reset_calls = 0;
    for _ in 0..2 {
        notify();
    }
    if v1 as i32 != 0 {
        writeback.dword_7c4718 = v1 as i32;
        writeback.dword_7c4714 = 0;
        reset_calls += 1;
    }
    for _ in 0..2 {
        notify();
    }
    writeback.reset_calls = reset_calls;
    writeback.notify_calls = 4;
    writeback
}

/// `sub_481450`: menu fade colour, only active when the UI flag is clear.
///
/// `((60 * level / 255) << 24) + 32`; returned only when `level >= 255`.
pub fn sub_481450_fade_colour(level: i32, dword_729284: i32) -> Option<[u32; 4]> {
    if dword_729284 != 0 {
        return None;
    }
    let v = ((60 * level / 255) << 24) + 32;
    if level >= 255 {
        Some([v as u32; 4])
    } else {
        None
    }
}

/// `sub_4A6200`: four sequential 16-bit reads from `sub_534620`.
pub fn sub_4a6200_read_settings(mut next: impl FnMut() -> i32) -> [i32; 4] {
    [
        i32::from(next() as i16),
        i32::from(next() as i16),
        i32::from(next() as i16),
        i32::from(next() as i16),
    ]
}

/// `sub_484930`: 16 ordered gauge defaults plus the optional `dword_726C78`
/// read when bit 0 of `dword_8287C0` is clear.
pub fn sub_484930_read_gauge_defaults(
    mut next: impl FnMut() -> i32,
    dword_8287c0_bit0: bool,
) -> (Vec<i32>, Option<i32>) {
    let mut out = Vec::with_capacity(17);
    for _ in 0..16 {
        out.push(i32::from(next() as i16));
    }
    let c78 = if !dword_8287c0_bit0 {
        Some(i32::from(next() as i16))
    } else {
        None
    };
    (out, c78)
}

// ---------------------------------------------------------------------------
// 0x004EF160: FCE face/vertex array copy and flag clear
// ---------------------------------------------------------------------------

/// `sub_4EF160`: copies the two 12-byte-per-face arrays, zeroes the
/// 4-byte-per-face array at `a1[15]` (`0x4EF228` calls `sub_547C8C` with
/// `EAX=base+a1[15]`, `EDX=4*n`, `EBX=0`), and clears bit 0 of every
/// 4-byte vertex flag.  All offsets are relative to +8248 and are taken from
/// the FCE header words described by `docs/FCE_STRUCTS.md`.
pub fn sub_4ef160_copy_face_arrays(
    data: &mut [u8],
    face_count: usize,
    dst_a: usize,
    src_a: usize,
    dst_b: usize,
    src_b: usize,
    zero_off: usize,
    flags_off: usize,
) -> bool {
    if face_count == 0 {
        return true;
    }
    let bytes = face_count * 12;
    let base = 8248usize;
    // Two sequential qmemcpy calls in the original; snapshot each source at
    // its own copy point (matches `r601z_4ef160_apply` for overlapping spans).
    let a = data[base + src_a..base + src_a + bytes].to_vec();
    data[base + dst_a..base + dst_a + bytes].copy_from_slice(&a);
    let b = data[base + src_b..base + src_b + bytes].to_vec();
    data[base + dst_b..base + dst_b + bytes].copy_from_slice(&b);
    data[base + zero_off..base + zero_off + 4 * face_count].fill(0);
    for i in 0..face_count {
        data[base + flags_off + 4 * i] &= !1;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00488700 / 0x00488760 / 0x004888E0: linked-list helpers
// ---------------------------------------------------------------------------

/// `sub_488700`: append `new_node` to the tail of a singly linked list whose
/// head lives at +212 and whose nodes store `next` as an `Option<usize>`.
pub fn sub_488700_append(
    count: &mut i32,
    head: &mut Option<usize>,
    next: &mut [Option<usize>],
    new_node: usize,
) -> bool {
    *count += 1;
    match *head {
        None => *head = Some(new_node),
        Some(mut cur) => loop {
            match next[cur] {
                None => {
                    next[cur] = Some(new_node);
                    break;
                }
                Some(n) => cur = n,
            }
        },
    }
    true
}

fn append_allocated(
    head: &mut Option<usize>,
    next: &mut [Option<usize>],
    allocated: Option<usize>,
) -> bool {
    let Some(new_node) = allocated else {
        return false;
    };
    match *head {
        None => *head = Some(new_node),
        Some(mut cur) => loop {
            match next[cur] {
                None => {
                    next[cur] = Some(new_node);
                    break;
                }
                Some(n) => cur = n,
            }
        },
    }
    true
}

/// `sub_488760`: allocate a 28-byte node and append it to the list at +220.
pub fn sub_488760_alloc_append(
    head: &mut Option<usize>,
    next: &mut [Option<usize>],
    allocated: Option<usize>,
) -> bool {
    append_allocated(head, next, allocated)
}

/// `sub_4888E0`: allocate a 12-byte node and append it to the list at +4.
pub fn sub_4888e0_alloc_append(
    head: &mut Option<usize>,
    next: &mut [Option<usize>],
    allocated: Option<usize>,
) -> bool {
    append_allocated(head, next, allocated)
}

// ---------------------------------------------------------------------------
// 0x00491990 / 0x00497A60 / 0x00497BA0: small state machines
// ---------------------------------------------------------------------------

/// `sub_491990`: choose the directly encoded entry or the scan fallback.
pub fn sub_491990_select_entry(
    paused: bool,
    byte_729454: bool,
    word26: u16,
    row_has_flag20: bool,
    field24: i32,
    fallback: impl FnOnce() -> i32,
) -> i32 {
    if paused || byte_729454 || (word26 != 100 && row_has_flag20) {
        field24 >> 16
    } else {
        fallback()
    }
}

/// `sub_497A60`: code-to-request mapping with an equality short-circuit.
pub fn sub_497a60_map_code(
    code: i32,
    current: i32,
    expected: i32,
    mut on_switch: impl FnMut(),
) -> (i32, bool) {
    if code == 3 {
        return (0, true);
    }
    if code != 1 {
        return (0, false);
    }
    if current == expected {
        return (0, true);
    }
    on_switch();
    (11, true)
}

/// `sub_497BA0`: menu state selection.
pub fn sub_497ba0_select(
    word_82650c_zero: bool,
    dword_826518_nonzero: bool,
    word_82650e_zero: bool,
    post_ready: bool,
    mut on_9c0: impl FnMut(),
    mut on_ac0: impl FnMut(),
) -> i32 {
    if word_82650c_zero {
        if dword_826518_nonzero && word_82650e_zero {
            on_ac0();
            return 2;
        }
        return 11;
    }
    if !post_ready {
        on_9c0();
        return 11;
    }
    on_ac0();
    2
}

/// `sub_4D1B70`: race overlay gate.
pub fn sub_4d1b70_overlay_gate(
    selector: i32,
    v0: i32,
    v2: i32,
    xor_result: i32,
    dword_828fdc_nonzero: bool,
    dword_7cbacc_nonzero: bool,
) -> i32 {
    if selector == 1 {
        return 0;
    }
    if v0 != v2 {
        return 0;
    }
    if xor_result != 1 || dword_828fdc_nonzero || !dword_7cbacc_nonzero {
        return 0;
    }
    xor_result
}

/// `sub_494ED0`: first update always, second only when byte at +8 is >= 0.
pub fn sub_494ed0_dispatch(flag8: i8, mut first: impl FnMut(), mut second: impl FnMut()) -> i32 {
    first();
    if flag8 >= 0 {
        second();
    }
    0
}

/// `sub_4C1740`: 0x10-byte selector tick when the active index is not -1.
pub fn sub_4c1740_poll(dword_741cc4: i32, mut send: impl FnMut(u32)) -> Option<()> {
    if dword_741cc4 == -1 {
        return None;
    }
    send(0x10);
    Some(())
}

/// `sub_4C6620`: copy the current settings snapshot when `dword_7C4BE4` is 0.
pub fn sub_4c6620_snapshot(
    dword_7c4be4: i32,
    src: &[u32],
    mut allocate: impl FnMut(i32, i32),
) -> Option<Vec<u32>> {
    if dword_7c4be4 != 0 {
        return None;
    }
    allocate(1577, 265_512);
    Some(src.to_vec())
}

// ---------------------------------------------------------------------------
// 0x004EA750: pack the race option bits into the control block
// ---------------------------------------------------------------------------

/// Input bits of `sub_4EA750` (the `dword_7C4...` option globals).
#[derive(Clone, Copy, Debug)]
pub struct OptionBits {
    pub at_7c4bf4: i32,
    pub at_7c4ce4: i32,
    pub at_7c4d38: i32,
    pub at_7c4cec: i32,
    pub at_7c4d04: i32,
    pub at_7c4d00: i32,
    pub at_7c4cf4: i32,
    pub at_7c4d0c: i32,
    pub at_7c4cfc: i32,
    pub at_7c4cf0: i32,
    pub at_7c4cf8: i32,
    pub at_7c4bf0: i32,
    pub at_7c4c9c: i32,
    pub at_7c4cb4: i32,
    pub at_7c4cb8: i32,
    pub at_7c4cbc: i32,
    pub at_7c4cc0: i32,
    pub at_7c4cc4: i32,
}

/// Packed 37-byte block `0x821574..0x821598` plus the callback argument v0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedOptionBlock {
    pub bytes: [u8; 37],
    pub callback_arg: u16,
}

/// `sub_4EA750`: pack option bits.  A `prev` byte (0x821575) preserves its
/// upper bits.  `lookup` models `sub_472920(dword_7C4D04 - 5)` when the
/// selector is at least 5.
pub fn sub_4ea750_pack_options(
    opt: &OptionBits,
    prev_821575: u8,
    lookup: impl FnOnce(u8) -> u8,
) -> PackedOptionBlock {
    let mut bytes = [0u8; 37];
    bytes[0] = 4;
    bytes[2] = opt.at_7c4bf4 as u8;
    bytes[3] = opt.at_7c4ce4 as u8;
    bytes[4] = opt.at_7c4d38 as u8;
    bytes[5] = opt.at_7c4cec as u8;
    bytes[6] = opt.at_7c4d04 as u8;
    bytes[7] = 0; // set below when the selector is >= 5
    bytes[8] = opt.at_7c4d00 as u8;
    let low = (prev_821575 & 0xf8) | (((opt.at_7c4cf4 & 1) as u8) << 1) | (opt.at_7c4d0c & 1) as u8;
    let high = ((opt.at_7c4cfc & 1) as u16) << 10;
    let callback_arg = high | u16::from(low);
    let new_575 = (prev_821575 & 0xe0)
        | (((opt.at_7c4cf0 & 1) as u8) << 4)
        | (((opt.at_7c4cf8 & 1) as u8) << 3)
        | (((opt.at_7c4cfc & 1) as u8) << 2)
        | (((opt.at_7c4cf4 & 1) as u8) << 1)
        | (opt.at_7c4d0c & 1) as u8;
    bytes[1] = new_575;
    if (opt.at_7c4d04 as u8) >= 5 {
        bytes[7] = lookup((opt.at_7c4d04 as u8) - 5);
    }
    bytes[12..16].copy_from_slice(&opt.at_7c4bf0.to_le_bytes());
    bytes[16] = opt.at_7c4c9c as u8;
    bytes[20..24].copy_from_slice(&opt.at_7c4cb4.to_le_bytes());
    bytes[24..28].copy_from_slice(&opt.at_7c4cb8.to_le_bytes());
    bytes[28..32].copy_from_slice(&opt.at_7c4cbc.to_le_bytes());
    bytes[32..36].copy_from_slice(&opt.at_7c4cc0.to_le_bytes());
    bytes[36] = opt.at_7c4cc4 as u8;
    PackedOptionBlock {
        bytes,
        callback_arg,
    }
}

// ---------------------------------------------------------------------------
// 0x004AD2B0: racer word refresh from the gauge table
// ---------------------------------------------------------------------------

/// Fields mutated by `sub_4AD2B0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RacerWordState {
    pub kind: u16,
    pub index: i32,
    pub word6: u16,
    pub word7: u16,
    pub word63: u16,
    pub word64: u16,
    pub dword_7419f0: bool,
}

/// `sub_4AD2B0`: refresh word6/word7 from the two gauge tables for kind
/// 1, 3 or 20 and evaluate the kind-17 flag.
pub fn sub_4ad2b0_refresh(
    state: RacerWordState,
    a2_nonzero: bool,
    sub_480190_zero: bool,
    table_a: &[u16],
    table_b: &[u16],
) -> RacerWordState {
    let mut out = state;
    if a2_nonzero {
        out.dword_7419f0 = false;
        if sub_480190_zero && state.kind == 17 {
            out.dword_7419f0 = true;
        }
    }
    if matches!(state.kind, 1 | 3 | 20) {
        let idx = state.index as usize;
        if table_a.get(idx).copied() != Some(state.word63)
            || table_b.get(idx).copied() != Some(state.word64)
        {
            if let (Some(&wa), Some(&wb)) = (table_a.get(idx), table_b.get(idx)) {
                out.word6 = wa;
                out.word7 = wb;
                out.word63 = wa;
                out.word64 = wb;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0048D040 / 0x0048D910: gauge default tables
// ---------------------------------------------------------------------------

/// `sub_48D040`: select speed/tach default tables for the HUD gauges.
///
/// The default tables are the pairfinal dumps at `0x5B7C64`, `0x5B7C72`,
/// `0x5B7C7C` and `0x5B7C8A`:
/// speed-a `[1,1,1,1,1,0,0]`, tach-a `[1,1,1,0,0]`,
/// speed-b `[1,0,0,0,0,1,0]`, tach-b `[1,0,0,1,0]`.
#[allow(clippy::too_many_arguments)]
pub fn sub_48d040_gauge_defaults(
    mode_728b14: i32,
    dword_7c3c10_nonzero: bool,
    speed_a: &[i16; 7],
    tach_a: &[i16; 5],
    speed_b: &[i16; 7],
    tach_b: &[i16; 5],
    dword_728b1c: &mut i32,
    dword_728b20: &mut i32,
) -> ([i16; 7], [i16; 5], i32) {
    let speed;
    let tach;
    if mode_728b14 == 1 {
        speed = *speed_b;
        if *dword_728b1c != 0 {
            *dword_728b1c = 5;
        }
        tach = *tach_b;
        if *dword_728b20 != 0 {
            *dword_728b20 = 3;
        }
    } else {
        speed = *speed_a;
        *dword_728b1c = if dword_7c3c10_nonzero { 4 } else { 2 };
        tach = *tach_a;
        while *dword_728b20 > 0 && tach[*dword_728b20 as usize] == 0 {
            *dword_728b20 -= 1;
        }
    }
    (speed, tach, mode_728b14)
}

/// `sub_48D910`: the complementary duplicate of `sub_48D040`; mode 0 now
/// refreshes the tach cursor, mode 1 seeds the default cursor.
#[allow(clippy::too_many_arguments)]
pub fn sub_48d910_gauge_defaults(
    mode_728b14: i32,
    dword_7c3c10_nonzero: bool,
    speed_a: &[i16; 7],
    tach_a: &[i16; 5],
    speed_b: &[i16; 7],
    tach_b: &[i16; 5],
    dword_728b1c: &mut i32,
    dword_728b20: &mut i32,
) -> ([i16; 7], [i16; 5], i32) {
    let mut speed = *speed_a;
    let mut tach = *tach_a;
    if mode_728b14 == 0 {
        speed = *speed_a;
        *dword_728b1c = if dword_7c3c10_nonzero { 4 } else { 2 };
        tach = *tach_a;
        while *dword_728b20 > 0 && tach[*dword_728b20 as usize] == 0 {
            *dword_728b20 -= 1;
        }
    }
    if mode_728b14 == 1 {
        speed = *speed_b;
        if *dword_728b1c != 0 {
            *dword_728b1c = 5;
        }
        tach = *tach_b;
        if *dword_728b20 != 0 {
            *dword_728b20 = 3;
        }
    }
    (speed, tach, 0)
}

// ---------------------------------------------------------------------------
// 0x004A2140 / 0x004A6950 / 0x004A1510: small call-sequence helpers
// ---------------------------------------------------------------------------

/// `sub_4A2140`: walk list entries down from 20 until a load succeeds.
pub fn sub_4a2140_load_list(counter: i32, mut present: impl FnMut(i32) -> bool) -> (i32, i32) {
    let mut c = counter;
    if c <= 1 {
        let mut v1 = 20;
        loop {
            c = v1 - 1;
            let ok = present(v1 - 1);
            v1 = c;
            if ok {
                break;
            }
        }
    } else {
        c -= 1;
    }
    (c, 9)
}

/// Call sequence of `sub_4A6950`; returns the sampled counter value.
pub fn sub_4a6950_boot(
    flag_74146c: i32,
    mut step: impl FnMut(u32, i32),
    mut counter: impl FnMut() -> i32,
) -> i32 {
    step(0x551970, 16);
    step(0x54ca40, 0);
    step(0x551990, 0);
    if flag_74146c != 0 {
        step(0x54cf60, 0);
        step(0x551b50, 0);
    }
    step(0x54ca30, 0);
    let v1 = counter();
    step(0x551e40, 0);
    v1
}

/// `sub_4A1510`: publish three page results after a status probe.
pub fn sub_4a1510_publish(probe_result: i32, mut publish: impl FnMut(i32, i32) -> bool) -> bool {
    publish(0, probe_result);
    publish(1, i32::from(probe_result == 0));
    publish(2, probe_result)
}

/// `sub_4A6950` uses the literal 16 as the first `sub_551970` argument.
pub const SUB_4A6950_FIRST_ARG: i32 = 16;

// ---------------------------------------------------------------------------
// 0x00488FF0 / 0x00489310 / 0x004EF160: list and string helpers
// ---------------------------------------------------------------------------

/// `sub_488FF0`: copy the `index`-th entry of a list of strings.
pub fn sub_488ff0_copy_entry(entries: &[&str], index: usize) -> Option<String> {
    entries.get(index).map(|s| (*s).to_string())
}

/// Table fields touched by `sub_489410`: row count @+0x84, columns @+0x88,
/// row head @+0xD4, index array @+0xE0.  Row pointers are represented by
/// their append order only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub489410Table {
    pub columns: u32,
    pub row_values: Vec<u32>,
    pub child_counts: Vec<u32>,
    pub index_array: Vec<u32>,
}

impl Sub489410Table {
    pub fn row_count(&self) -> u32 {
        self.row_values.len() as u32
    }
}

/// `sub_489410` (`0x00489410`): append a row to a table object.
///
/// `sub_488960` really allocates a fresh 12-byte row plus one 12-byte child
/// per column (`+0x88`) every time; there is no "existed"/dedup input and no
/// pre-lookup.  `alloc_budget` is the number of 12-byte allocations still
/// available.  Returns 1 after appending the row, rebuilding the index array
/// (`sub_488700` + `sub_488620`) and, when `index_out` is non-null, storing
/// `count - 1` there.  Returns 0 and leaves the table untouched if the row or
/// a child allocation fails.
pub fn sub_489410_register(
    table: &mut Sub489410Table,
    node_value: u32,
    alloc_budget: &mut u32,
    index_out: Option<&mut i32>,
) -> i32 {
    let needed = 1u32 + table.columns;
    if *alloc_budget < needed {
        return 0;
    }
    *alloc_budget -= needed;
    let index = table.row_count();
    table.row_values.push(node_value);
    table.child_counts.push(table.columns);
    table.index_array.push(index);
    if let Some(out) = index_out {
        *out = index as i32;
    }
    1
}

/// `sub_4A1560`: return the `index`-th enumerated entry.
pub fn sub_4a1560_select_entry(entries: &[String], index: usize) -> Option<String> {
    entries.get(index).cloned()
}

/// `sub_488550`: rebuild the index array 0..count.
pub fn sub_488550_index_array(
    count: usize,
    mut allocate: impl FnMut(usize) -> Option<usize>,
) -> Option<Vec<usize>> {
    if count == 0 {
        return None;
    }
    let base = allocate(4 * count)?;
    Some((0..count).map(|i| base + i).collect())
}

// ---------------------------------------------------------------------------
// 0x004A3360 / 0x004C2C00: screen enter/leave sequences
// ---------------------------------------------------------------------------

/// Side effects of `sub_4A3360`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenEnterState {
    pub dword_72b980: i32,
    pub dword_72b830: i32,
    pub dword_72b82c: i32,
    pub handler_set: bool,
}

/// `sub_4A3360`: enter the zoom/glam menu and install `sub_4A32F0`.
pub fn sub_4a3360_enter(
    state: ScreenEnterState,
    mut find_control: impl FnMut(&'static str) -> Option<usize>,
    mut enter: impl FnMut(),
) -> ScreenEnterState {
    let mut out = state;
    out.dword_72b980 = state.dword_72b830;
    out.dword_72b830 = 0;
    out.dword_72b82c = 0;
    let _ = find_control("zoomslider");
    enter();
    let _ = find_control("glamnext");
    out.handler_set = true;
    out
}

/// `sub_4C2C00`: leave the postgame screen and restore its flag and driver.
pub fn sub_4c2c00_leave(
    postgame_result: i32,
    mut step: impl FnMut(u32),
    mut set_postgame: impl FnMut(i32) -> i32,
) -> i32 {
    use sub_4c2c00_ids::*;
    step(RESET_FLAG);
    step(CLEAR_7C4BE4); // dword_7C4BE4 = 0
    step(SET_8ADA84);
    step(GET_POSTGAME);
    step(GET_POSTGAME);
    let v3 = set_postgame(postgame_result);
    step(GLOBAL_POSTGAME);
    step(DROP_DRIVER);
    step(CLEAR_8ADA84);
    step(REENTER);
    v3
}

/// Marker ids used in the `sub_4C2C00` sequence test.
pub mod sub_4c2c00_ids {
    pub const RESET_FLAG: u32 = 0x4c27c0;
    pub const CLEAR_7C4BE4: u32 = 0x4c27d0;
    pub const SET_8ADA84: u32 = 0x008a_da84;
    pub const GET_POSTGAME: u32 = 0x526480;
    pub const GLOBAL_POSTGAME: u32 = 0x526660;
    pub const DROP_DRIVER: u32 = 0x497dd0;
    pub const CLEAR_8ADA84: u32 = 0x008a_da85;
    pub const REENTER: u32 = 0x4c2820;
}

// ---------------------------------------------------------------------------
// 0x0049D4D0 / 0x004E4E70: two-way flag toggle helpers
// ---------------------------------------------------------------------------

/// `sub_49D4D0`: clear bit 7 on the first node and set it on the second,
/// swapping the pair when pairfinal bit 0 (`0x8287C0`) is set.
pub fn sub_49d4d0_toggle_flags(first_flags: u8, second_flags: u8, flagged_pair: bool) -> (u8, u8) {
    let mut a = first_flags & !0x80;
    let mut b = second_flags | 0x80;
    if flagged_pair {
        a |= 0x80;
        b &= !0x80;
    }
    (a, b)
}

/// `sub_4E4E70`: clear the head pointer and free every node in the list.
pub fn sub_4e4e70_clear_list(count: usize, mut free: impl FnMut()) -> usize {
    let freed = count + 1;
    for _ in 0..freed {
        free();
    }
    freed
}

// ---------------------------------------------------------------------------
// 0x004E52A0 / 0x004E5350: critical-section wrapped list operations
// ---------------------------------------------------------------------------

/// `sub_4E52A0`: returns 1 only when the list exists and `sub_4E5880` matched.
pub fn sub_4e52a0_remove(
    list_exists: bool,
    matched: bool,
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut on_match: impl FnMut(),
) -> bool {
    if !list_exists {
        return false;
    }
    lock();
    if matched {
        on_match();
        unlock();
        true
    } else {
        unlock();
        false
    }
}

/// `sub_4E5350`: matched-list update with optional replacement callback.
pub fn sub_4e5350_update(
    list_exists: bool,
    matched: bool,
    has_replacement: bool,
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut replace: impl FnMut(),
) -> bool {
    if !list_exists || !matched {
        return false;
    }
    lock();
    if has_replacement {
        replace();
    }
    unlock();
    true
}

// ---------------------------------------------------------------------------
// 0x004F25A0: TCP/EA entries
// ---------------------------------------------------------------------------

/// `sub_4F25A0`: append the TCP and EA NPS server entries to the list.
pub fn sub_4f25a0_register_servers(
    dword_823e04_nonzero: bool,
    mut probe_tcp: impl FnMut() -> bool,
    mut probe_ea: impl FnMut() -> bool,
    mut store_entry: impl FnMut(&'static str, i32, bool),
) -> usize {
    let mut count = 0usize;
    if dword_823e04_nonzero {
        store_entry("TCP", 2, true);
        count += 1;
    }
    if probe_tcp() {
        if probe_ea() {
            store_entry("EA NPS", 3, true);
            count += 1;
        } else {
            count = 0;
        }
    }
    count
}

// ---------------------------------------------------------------------------
// 0x004D3950: glow quad mode gate and corner scaling
// ---------------------------------------------------------------------------

/// `sub_4D3950`: for mode 1 select the half extents from the corner scale
/// `min(abs(speed), radius)` and call the quad builder.
pub fn sub_4d3950_quad_scale(speed1084: f32, radius: f32) -> f32 {
    let abs = speed1084.abs();
    if abs >= radius {
        radius
    } else {
        abs
    }
}

// ---------------------------------------------------------------------------
// 0x004A05B0: file copy helper used by the replay tools
// ---------------------------------------------------------------------------

/// `sub_4A05B0`: copy `len` bytes, returning -1 if either handle is missing,
/// 1 on a short write, otherwise 0.
pub fn sub_4a05b0_copy(src: Option<&[u8]>, dst: &mut [u8]) -> i32 {
    let Some(src) = src else {
        return -1;
    };
    if src.len() > dst.len() {
        let n = dst.len();
        dst.copy_from_slice(&src[..n]);
        return 1;
    }
    dst[..src.len()].copy_from_slice(src);
    0
}

// ---------------------------------------------------------------------------
// 0x004E1130: per-racer input event descriptors
// ---------------------------------------------------------------------------

/// `sub_4E1130`: select the combo event codes for a racer slot.
///
/// The decompiled function fills a local descriptor array; only the option
/// slots below are recoverable from the pseudocode (see the partial entry in
/// the ledger for the unresolved descriptor positions).
pub fn sub_4e1130_event_codes(
    slot: i32,
    combo: bool,
    flag_byte_8: bool,
    flag_byte_4: bool,
) -> [Option<i32>; 8] {
    let shift = slot << 28;
    let mut out = [None; 8];
    if combo {
        out[0] = Some(shift + 0x0080_ff01);
        out[1] = Some(shift + 0x007f_0001);
        out[2] = Some(shift + 0x017f_0001);
        out[3] = Some(shift + 0x0180_ff01);
        out[5] = Some(shift + 2);
        out[6] = Some(shift + 258);
    } else {
        out[2] = Some(shift + 2);
        out[3] = Some(shift + 258);
    }
    if flag_byte_8 {
        out[4] = Some(shift + 770);
    }
    if flag_byte_4 {
        out[7] = Some(shift + 514);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004D1910: post-race overlay teardown gate
// ---------------------------------------------------------------------------

/// `sub_4D1910`: returns true when both flags are set and the overlay is torn
/// down (the function itself returns an uninitialised register otherwise).
pub fn sub_4d1910_teardown(dword_7cbad0: i32, dword_7cbacc: i32) -> bool {
    dword_7cbad0 != 0 && dword_7cbacc != 0
}

// ---------------------------------------------------------------------------
// 0x004E8D30 companion constant
// ---------------------------------------------------------------------------

/// `sub_4E8D30` caps the accumulated remainder at 264 ticks.
pub const SUB_4E8D30_CAP: i32 = 264;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glow_ribbons_match_decompiled_constants_and_pairfinal_rect() {
        let rect = [10.0_f32, 20.0, 30.0, 50.0];
        let turns = 0.25_f32;
        let a = sub_4d36d0_glow_ribbon(rect, turns);
        let b = sub_4d3a70_glow_ribbon(rect, turns);
        let c = sub_4d4980_glow_ribbon(rect, turns);
        let d = sub_4d4c00_glow_ribbon(rect, turns);

        // pairfinal RIBBON colours from the decompiled negative literals:
        // -14671840 -> 0xFF202020 and -65536 -> 0xFFFF0000.
        for out in [&a, &b, &c, &d] {
            assert_eq!(out.first_color, 0xff20_2020);
            assert_eq!(out.second_color, 0xffff_0000);
            for i in 0..3 {
                assert!((out.first_pass[i][1] - (out.second_pass[i][1] - 1.0)).abs() < 1e-5);
            }
        }

        let expect = |got: f32, want: f64| assert!((f64::from(got) - want).abs() < 2e-3);
        // The expected numbers were produced independently with the same
        // float constants and the decompiled expression order.
        expect(a.second_pass[0][0], 34.853_599_548_339_844);
        expect(a.second_pass[0][1], 32.499_141_693_115_234);
        expect(a.second_pass[1][0], 36.062_362_670_898_44);
        expect(a.second_pass[1][1], 9.345_045_089_721_68);
        expect(a.second_pass[2][0], 34.187_492_370_605_47);
        expect(a.second_pass[2][1], 9.323_083_877_563_477);

        expect(b.second_pass[0][0], 27.551_532_745_361_328);
        expect(b.second_pass[0][1], 31.038_442_611_694_336);
        expect(c.second_pass[0][0], 29.676_239_013_671_875);
        expect(c.second_pass[0][1], 31.309_623_718_261_72);
        expect(d.second_pass[0][0], 27.651_327_133_178_71);
        expect(d.second_pass[0][1], 30.111_726_760_864_258);
    }

    #[test]
    fn glow_batch_matches_pairfinal_72_27_4_5_constants() {
        let out = sub_4d2f10_glow_batch(10.0, 20.0, 200.0, 100.0, 0xff00_ff00, false);
        assert_eq!(out.draw_modes, [3, 4]);
        assert_eq!(out.interior[0], [10.0, 42.5]);
        assert_eq!(out.interior[1], [210.0, 42.5]);
        assert_eq!(out.interior[2], [210.0, 93.0]);
        assert_eq!(out.interior[3], [10.0, 93.0]);
        assert_eq!(out.interior[4], [10.0, 20.0]);
        assert_eq!(out.interior[6], [210.0, 47.0]);
        assert_eq!(out.interior[8], [10.0, 88.5]);
        assert_eq!(out.interior[10], [210.0, 120.0]);
        assert_eq!(out.interior_colors[0], Some(0xff00_ff00));
        assert_eq!(out.interior_colors[4], None);
        assert_eq!(
            out.overlay,
            [[10.0, 20.0], [210.0, 20.0], [210.0, 120.0], [10.0, 120.0]]
        );
        let tall = sub_4d2f10_glow_batch(10.0, 20.0, 200.0, 100.0, 0xff00_ff00, true);
        assert_eq!(tall.interior[0], [10.0, 87.5]); // 20 + 72 - 4.5
        assert_eq!(tall.interior[2], [210.0, 93.0]);
    }

    #[test]
    fn fade_quad_uses_triangle_wave_and_clamped_alpha() {
        let mut colours = Vec::new();
        let q = sub_4d51c0_fade_quad(0, 10.0, 20.0, 3.0, 4.0, 8, 2, 0x0011_2233, true, |c| {
            colours.push(c)
        });
        assert_eq!(q.corners[0], [7.75, 17.0]);
        assert_eq!(q.corners[1], [12.25, 17.0]);
        assert_eq!(q.corners[2], [12.25, 23.0]);
        assert_eq!(q.corners[3], [7.75, 23.0]);
        assert_eq!(q.alpha, 0);
        assert_eq!(q.colors[0], 0x0011_2233);
        assert_eq!(colours, vec![0x0011_2233]);
        let q2 = sub_4d51c0_fade_quad(0, 10.0, 20.0, 3.0, 4.0, 8, 0, 0x0011_2233, false, |_| {});
        assert_eq!(q2.alpha, 1);
        assert_eq!(q2.colors[0], 0x0111_2233);
        assert_eq!(q2.corners[0], [5.5, 14.0]);
        assert_eq!(q2.corners[2], [14.5, 26.0]);
    }

    #[test]
    fn layout_helpers_match_decompiled_16_16_arithmetic() {
        assert_eq!(sub_488bb0_layout_offset(3 << 16, 4 << 16, false, || 99), 7);
        assert_eq!(sub_488bb0_layout_offset(3 << 16, 4 << 16, true, || 8), -2);
        assert_eq!(
            sub_488bb0_layout_offset(0x0003_ffff, 0x0002_0001, false, || 0),
            5
        );

        let (v2, y) = sub_48a740_scroll_anchor(
            2 << 16,
            5 << 16,
            7 << 16,
            2 << 16,
            1 << 16,
            4 << 16,
            false,
            3,
            4,
            true,
            |_| 2,
        );
        assert_eq!(v2, 2 + 3 + 3 * 4 + 2); // 19
        assert_eq!(y, 5 + 7 - 5 - 2); // 5
        let (v2b, yb) = sub_48a740_scroll_anchor(
            2 << 16,
            5 << 16,
            7 << 16,
            1 << 16,
            1 << 16,
            4 << 16,
            true,
            3,
            4,
            false,
            |_| 0,
        );
        assert_eq!(v2b, 2 + 3 * 4 + 2);
        assert_eq!(yb, 7);

        let l = sub_488cb0_list_layout(5 << 16, 0, &[2], 3, &[1, 2, 1], false, 0);
        assert_eq!(l.word88, 4);
        assert_eq!(l.word90, 7);
        assert_eq!(l.word96, 1);
        let l2 = sub_488cb0_list_layout(5 << 16, 2, &[], 3, &[1, 2, 1], true, 5);
        assert_eq!(l2.word88, 7);
        assert_eq!(l2.word90, 6);
        assert_eq!(l2.word96, 2);
    }

    #[test]
    fn auto_brake_update_matches_0_0015625_128_0_25_constants() {
        let mut state = BrakeState {
            cooldown224: 100,
            active204: 1,
            flags8: 0,
            engaged208: false,
            last_clock210: 0,
            speed180: 50.0,
            accel192: 7.0,
        };
        assert!(!sub_4b4d00_auto_brake(&mut state, true, 13, 0, 50, 500));
        assert_eq!(state.cooldown224, 100);
        assert!(sub_4b4d00_auto_brake(&mut state, true, 13, 0, 200, 500));
        assert_eq!(state.cooldown224, 200);
        assert_eq!(state.flags8, 0x20);
        assert!(state.engaged208);
        assert_eq!(state.accel192, 0.0);
        assert_eq!(state.last_clock210, 500);
        // 100 ticks * 0.0015625 = 0.15625; accel = -(0.15625 * 128) * 0.25 = -5
        assert!(sub_4b4d00_auto_brake(&mut state, true, 13, 0, 300, 600));
        assert!((state.speed180 - 49.84375).abs() < 1e-6);
        assert!((state.accel192 + 5.0).abs() < 1e-6);
        assert_eq!(state.last_clock210, 600);
        // Wrong mode clears the engaged flag and bit 0x20.
        let mut cleared = state.clone();
        assert!(sub_4b4d00_auto_brake(&mut cleared, true, 12, 0, 400, 700));
        assert_eq!(cleared.flags8, 0);
        assert!(!cleared.engaged208);
    }

    #[test]
    fn timer_accumulator_caps_at_264() {
        let acc = TimerAccumulator {
            clock: 0,
            base: 0,
            max_seen: 0,
            remainder: 0,
        };
        let (acc, v7) = sub_4e8d30_accumulate(acc, 1000, true, 300);
        // Disassembly at 0x4E8DCA shows signed divide by 8 rounding to zero:
        // trunc(-700 / 8) = -87, so base = 87 and clock = 1000 - 87 = 913.
        assert_eq!(v7, 913);
        assert_eq!(acc.base, 87);
        assert_eq!(acc.remainder, 0);
        assert_eq!(acc.max_seen, 300);
        assert_eq!(SUB_4E8D30_CAP, 264);

        let acc = TimerAccumulator {
            clock: 0,
            base: 0,
            max_seen: 0,
            remainder: 0,
        };
        let (acc2, v7b) = sub_4e8d30_accumulate(acc, 1000, true, 900);
        assert_eq!(v7b, 1000);
        assert_eq!(acc2.remainder, -100);
        let (acc3, v7c) = sub_4e8d30_accumulate(acc2, 1000, false, 9999);
        assert_eq!(v7c, 1000);
        assert_eq!(acc3.remainder, -100);
        // Negative remainder uses truncating /8: v0 = -12, v1 = 112.
        let (acc4, _) = sub_4e8d30_accumulate(acc3, 1000, true, 1200);
        assert_eq!(acc4.remainder, 112);
    }

    #[test]
    fn slider_helpers_scale_by_100_and_write_the_right_global() {
        let mut calls = 0;
        let p = sub_486c20_slider_percent(0.37, || calls += 1);
        assert_eq!(p, 37);
        assert_eq!(calls, 5);

        let st = SliderWriteback {
            dword_7c4714: 0,
            dword_7c4718: 0,
            reset_calls: 0,
            notify_calls: 0,
        };
        let mut calls2 = 0;
        let h = sub_486d70_horizontal_slider(0.5, st, || calls2 += 1);
        assert_eq!(h.dword_7c4714, 50);
        assert_eq!(h.dword_7c4718, 0);
        assert_eq!(h.reset_calls, 1);
        assert_eq!(h.notify_calls, 4);
        assert_eq!(calls2, 4);
        let v = sub_486e00_vertical_slider(0.5, st, || {});
        assert_eq!(v.dword_7c4718, 50);
        // 0.42_f32 * 100 truncates to 41, matching the C cast.
        assert_eq!(
            sub_486d70_horizontal_slider(0.42, st, || {}).dword_7c4714,
            41
        );
        assert_eq!(v.dword_7c4714, 0);
        let zero = sub_486d70_horizontal_slider(0.004, st, || {});
        assert_eq!(zero.dword_7c4714, 0);
        assert_eq!(zero.reset_calls, 0);

        assert_eq!(sub_481450_fade_colour(255, 0), Some([0x3c00_0020; 4]));
        assert_eq!(sub_481450_fade_colour(255, 1), None);
        assert_eq!(sub_481450_fade_colour(254, 0), None);
        let c0 = sub_481450_fade_colour(0, 0);
        assert_eq!(c0, None);
    }

    #[test]
    fn sequential_setting_reads_preserve_order_and_i16_truncation() {
        let mut values = [1, -2, 0x12345, -70000].into_iter();
        let got = sub_4a6200_read_settings(|| values.next().unwrap());
        assert_eq!(got, [1, -2, 0x2345, -4464]);

        let mut seq = (0..17).map(|i| 100 + i);
        let mut calls = 0;
        let (out, c78) = sub_484930_read_gauge_defaults(
            || {
                calls += 1;
                seq.next().unwrap()
            },
            false,
        );
        assert_eq!(calls, 17);
        assert_eq!(out, (100..116).collect::<Vec<i32>>());
        assert_eq!(c78, Some(116));
        let mut calls2 = 0;
        let (out2, c78b) = sub_484930_read_gauge_defaults(
            || {
                calls2 += 1;
                7
            },
            true,
        );
        assert_eq!(calls2, 16);
        assert_eq!(out2.len(), 16);
        assert_eq!(c78b, None);
    }

    #[test]
    fn fce_copy_moves_twelve_byte_faces_and_clears_bit_zero() {
        let mut data = vec![0u8; 8248 + 256];
        for i in 0..24 {
            data[8248 + 100 + i] = (i + 1) as u8;
        }
        for i in 0..24 {
            data[8248 + 140 + i] = (0x80 + i) as u8;
        }
        for i in 0..3 {
            data[8248 + 200 + 4 * i] = 0xff;
        }
        for i in 0..12 {
            data[8248 + 60 + i] = 0xaa;
        }
        let original = data.clone();
        assert!(sub_4ef160_copy_face_arrays(
            &mut data, 3, 0, 100, 24, 140, 60, 200
        ));
        assert_eq!(&data[8248..8248 + 24], &original[8248 + 100..8248 + 124]);
        assert_eq!(
            &data[8248 + 24..8248 + 60],
            &original[8248 + 140..8248 + 176]
        );
        for i in 0..3 {
            assert_eq!(data[8248 + 200 + 4 * i], 0xfe);
        }
        assert!(data[8248 + 60..8248 + 72].iter().all(|&b| b == 0));
        assert!(sub_4ef160_copy_face_arrays(&mut data, 0, 0, 0, 0, 0, 0, 0));
    }

    #[test]
    fn fce_copy_dump_shape_zeroes_a15_four_byte_array() {
        // Pairfinal FCE0 shape from the dump: 1244 faces, off5=0, off6=14928,
        // off11=191864, off12=206792, off15=251576, off16=256552.
        let n = 1244usize;
        let base = 8248usize;
        let off5 = 0usize;
        let off6 = 14928usize;
        let off11 = 191864usize;
        let off12 = 206792usize;
        let off15 = 251576usize;
        let off16 = 256552usize;
        let mut data = vec![0u8; base + off16 + 4 * n];
        for i in 0..12 * n {
            data[base + off11 + i] = (i.wrapping_mul(37).wrapping_add(11)) as u8;
            data[base + off12 + i] = (i.wrapping_mul(73).wrapping_add(29)) as u8;
        }
        // The dump has this 4*n array all zero after the call; fill it with
        // nonzero bytes first to prove the memset runs.
        data[base + off15..base + off15 + 4 * n].fill(0xee);
        for i in 0..n {
            data[base + off16 + 4 * i] = 0xff;
        }
        let original = data.clone();
        assert!(sub_4ef160_copy_face_arrays(
            &mut data, n, off5, off11, off6, off12, off15, off16
        ));
        assert_eq!(
            &data[base + off5..base + off5 + 12 * n],
            &original[base + off11..base + off11 + 12 * n]
        );
        assert_eq!(
            &data[base + off6..base + off6 + 12 * n],
            &original[base + off12..base + off12 + 12 * n]
        );
        assert!(data[base + off15..base + off15 + 4 * n]
            .iter()
            .all(|&b| b == 0));
        for i in 0..n {
            assert_eq!(data[base + off16 + 4 * i], 0xfe);
        }
    }

    #[test]
    fn linked_list_append_and_alloc_helpers_match_28_12_sizes() {
        let mut next = [None, None, None];
        let mut head = None;
        let mut count = 0;
        assert!(sub_488700_append(&mut count, &mut head, &mut next, 0));
        assert!(sub_488700_append(&mut count, &mut head, &mut next, 1));
        assert!(sub_488700_append(&mut count, &mut head, &mut next, 2));
        assert_eq!(count, 3);
        assert_eq!(head, Some(0));
        assert_eq!(next, [Some(1), Some(2), None]);

        let mut head2 = None;
        let mut next2 = [None, None, None];
        assert!(!sub_488760_alloc_append(&mut head2, &mut next2, None));
        assert!(sub_488760_alloc_append(&mut head2, &mut next2, Some(1)));
        assert!(sub_488760_alloc_append(&mut head2, &mut next2, Some(2)));
        assert_eq!(head2, Some(1));
        assert_eq!(next2[1], Some(2));
        let mut head3 = Some(0);
        let mut next3 = [Some(1), None];
        assert!(sub_4888e0_alloc_append(&mut head3, &mut next3, Some(2)));
        assert_eq!(next3[1], Some(2));
        assert_eq!(next3[0], Some(1));
    }

    #[test]
    fn small_state_gates_match_decompiled_branches() {
        let mut a = 0;
        assert_eq!(
            sub_491990_select_entry(false, false, 100, true, 7 << 16, || {
                a += 1;
                77
            }),
            77
        );
        assert_eq!(a, 1);
        assert_eq!(
            sub_491990_select_entry(false, false, 100, true, 7 << 16, || 88),
            88
        );
        assert_eq!(
            sub_491990_select_entry(false, false, 101, true, 7 << 16, || 88),
            7
        );
        assert_eq!(
            sub_491990_select_entry(true, false, 100, true, 7 << 16, || 88),
            7
        );
        assert_eq!(
            sub_491990_select_entry(false, true, 100, false, 9 << 16, || 88),
            9
        );
        assert_eq!(
            sub_491990_select_entry(false, false, 99, true, 9 << 16, || 88),
            9
        );
        assert_eq!(
            sub_491990_select_entry(false, false, 99, false, 9 << 16, || 88),
            88
        );

        let mut switched = 0;
        assert_eq!(sub_497a60_map_code(3, 0, 0, || switched += 1), (0, true));
        assert_eq!(sub_497a60_map_code(1, 4, 4, || switched += 1), (0, true));
        assert_eq!(sub_497a60_map_code(1, 4, 5, || switched += 1), (11, true));
        assert_eq!(switched, 1);
        assert_eq!(sub_497a60_map_code(2, 4, 4, || switched += 1), (0, false));

        let mut n9 = 0;
        let mut nac = 0;
        assert_eq!(
            sub_497ba0_select(false, false, false, false, || n9 += 1, || nac += 1),
            11
        );
        assert_eq!((n9, nac), (1, 0));
        assert_eq!(
            sub_497ba0_select(false, true, true, true, || n9 += 1, || nac += 1),
            2
        );
        assert_eq!((n9, nac), (1, 1));
        assert_eq!(
            sub_497ba0_select(true, true, true, false, || n9 += 1, || nac += 1),
            2
        );
        assert_eq!(nac, 2);
        assert_eq!(
            sub_497ba0_select(true, false, false, false, || {}, || {}),
            11
        );

        assert_eq!(sub_4d1b70_overlay_gate(1, 5, 5, 1, false, true), 0);
        assert_eq!(sub_4d1b70_overlay_gate(0, 5, 5, 1, false, true), 1);
        assert_eq!(sub_4d1b70_overlay_gate(0, 5, 6, 1, false, true), 0);
        assert_eq!(sub_4d1b70_overlay_gate(0, 5, 5, 1, true, true), 0);
        assert_eq!(sub_4d1b70_overlay_gate(0, 5, 5, 1, false, false), 0);

        let mut f = 0;
        let mut s = 0;
        assert_eq!(sub_494ed0_dispatch(0, || f += 1, || s += 1), 0);
        assert_eq!((f, s), (1, 1));
        assert_eq!(sub_494ed0_dispatch(-1, || f += 1, || s += 1), 0);
        assert_eq!((f, s), (2, 1));

        let mut sent = Vec::new();
        assert_eq!(sub_4c1740_poll(-1, |v| sent.push(v)), None);
        assert_eq!(sub_4c1740_poll(0, |v| sent.push(v)), Some(()));
        assert_eq!(sent, vec![0x10]);

        let mut alloc_args = Vec::new();
        let snap = sub_4c6620_snapshot(0, &[1, 2, 3], |a, b| alloc_args.push((a, b)));
        assert_eq!(snap, Some(vec![1, 2, 3]));
        assert_eq!(alloc_args, vec![(1577, 265_512)]);
        assert_eq!(sub_4c6620_snapshot(1, &[1], |_, _| {}), None);
    }

    fn pairfinal_options() -> OptionBits {
        OptionBits {
            at_7c4bf4: 0,
            at_7c4ce4: 0,
            at_7c4d38: 4,
            at_7c4cec: 2,
            at_7c4d04: 2,
            at_7c4d00: 7,
            at_7c4cf4: 0,
            at_7c4d0c: 0,
            at_7c4cfc: 0,
            at_7c4cf0: 0,
            at_7c4cf8: 0,
            at_7c4bf0: 81_753_234,
            at_7c4c9c: 0,
            at_7c4cb4: 0,
            at_7c4cb8: 0,
            at_7c4cbc: 0,
            at_7c4cc0: 0,
            at_7c4cc4: 0,
        }
    }

    #[test]
    fn option_block_packs_bits_like_sub_4ea750() {
        let pair = sub_4ea750_pack_options(&pairfinal_options(), 0, |_| 0xaa);
        assert_eq!(pair.callback_arg, 0);
        assert_eq!(&pair.bytes[..9], &[4, 0, 0, 0, 4, 2, 2, 0, 7]);
        assert_eq!(
            i32::from_le_bytes([
                pair.bytes[12],
                pair.bytes[13],
                pair.bytes[14],
                pair.bytes[15]
            ]),
            81_753_234
        );
        assert_eq!(&pair.bytes[20..], &[0u8; 17]);

        let opt = OptionBits {
            at_7c4bf4: 1,
            at_7c4ce4: 2,
            at_7c4d38: 3,
            at_7c4cec: 4,
            at_7c4d04: 7,
            at_7c4d00: 5,
            at_7c4cf4: 1,
            at_7c4d0c: 1,
            at_7c4cfc: 1,
            at_7c4cf0: 1,
            at_7c4cf8: 1,
            at_7c4bf0: 0x1122_3344,
            at_7c4c9c: 0x55,
            at_7c4cb4: 0x6677_8899,
            at_7c4cb8: 0xaabb_ccddu32 as i32,
            at_7c4cbc: 0x0102_0304,
            at_7c4cc0: 0x0506_0708,
            at_7c4cc4: 0x09,
        };
        let all = sub_4ea750_pack_options(&opt, 0xe3, |idx| {
            assert_eq!(idx, 2);
            0x77
        });
        assert_eq!(all.bytes[0], 4);
        assert_eq!(all.bytes[1], 0xff);
        assert_eq!(all.bytes[2], 1);
        assert_eq!(all.bytes[6], 7);
        assert_eq!(all.bytes[7], 0x77);
        assert_eq!(all.bytes[8], 5);
        assert_eq!(all.callback_arg, 0x4e3);
        assert_eq!(&all.bytes[12..16], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&all.bytes[20..24], &0x6677_8899u32.to_le_bytes());
    }

    #[test]
    fn racer_word_refresh_and_gauge_tables_match_pairfinal_values() {
        let base = RacerWordState {
            kind: 3,
            index: 2,
            word6: 0,
            word7: 0,
            word63: 0,
            word64: 0,
            dword_7419f0: false,
        };
        let a = [10u16, 11, 12, 13];
        let b = [20u16, 21, 22, 23];
        let out = sub_4ad2b0_refresh(base, true, true, &a, &b);
        assert_eq!(
            (out.word6, out.word7, out.word63, out.word64),
            (12, 22, 12, 22)
        );
        assert!(!out.dword_7419f0);
        let kind17 = RacerWordState { kind: 17, ..base };
        assert!(sub_4ad2b0_refresh(kind17, true, true, &a, &b).dword_7419f0);
        assert!(!sub_4ad2b0_refresh(kind17, false, true, &a, &b).dword_7419f0);
        let same = RacerWordState {
            kind: 3,
            index: 2,
            word6: 99,
            word7: 99,
            word63: 12,
            word64: 22,
            dword_7419f0: false,
        };
        let kept = sub_4ad2b0_refresh(same, false, true, &a, &b);
        assert_eq!((kept.word6, kept.word7), (99, 99));

        let speed_a = [1i16, 1, 1, 1, 1, 0, 0];
        let tach_a = [1i16, 1, 1, 0, 0];
        let speed_b = [1i16, 0, 0, 0, 0, 1, 0];
        let tach_b = [1i16, 0, 0, 1, 0];
        let mut b1c = 0;
        let mut b20 = 4;
        let (s, t, r) = sub_48d040_gauge_defaults(
            0, false, &speed_a, &tach_a, &speed_b, &tach_b, &mut b1c, &mut b20,
        );
        assert_eq!(s, speed_a);
        assert_eq!(t, tach_a);
        assert_eq!(b1c, 2);
        assert_eq!(b20, 2);
        assert_eq!(r, 0);
        let mut b1c = 7;
        let mut b20 = 4;
        let (s, t, _) = sub_48d040_gauge_defaults(
            1, false, &speed_a, &tach_a, &speed_b, &tach_b, &mut b1c, &mut b20,
        );
        assert_eq!(s, speed_b);
        assert_eq!(t, tach_b);
        assert_eq!(b1c, 5);
        assert_eq!(b20, 3);
        let mut b1c = 0;
        let mut b20 = 2;
        let (s, t, _) = sub_48d910_gauge_defaults(
            0, true, &speed_a, &tach_a, &speed_b, &tach_b, &mut b1c, &mut b20,
        );
        assert_eq!(s, speed_a);
        assert_eq!(t, tach_a);
        assert_eq!(b1c, 4);
        assert_eq!(b20, 2);
    }

    #[test]
    fn boot_and_list_sequence_helpers_preserve_call_order() {
        let mut present_calls = Vec::new();
        let (c, ret) = sub_4a2140_load_list(0, |i| {
            present_calls.push(i);
            i == 18
        });
        assert_eq!(present_calls, vec![19, 18]);
        assert_eq!((c, ret), (18, 9));
        let (c2, _) = sub_4a2140_load_list(3, |_| true);
        assert_eq!(c2, 2);

        let mut steps = Vec::new();
        let v = sub_4a6950_boot(1, |id, arg| steps.push((id, arg)), || 55);
        assert_eq!(v, 55);
        assert_eq!(
            steps,
            vec![
                (0x551970, 16),
                (0x54ca40, 0),
                (0x551990, 0),
                (0x54cf60, 0),
                (0x551b50, 0),
                (0x54ca30, 0),
                (0x551e40, 0)
            ]
        );
        let mut steps2 = Vec::new();
        sub_4a6950_boot(0, |id, arg| steps2.push((id, arg)), || 0);
        assert_eq!(steps2.len(), 5);
        assert_eq!(SUB_4A6950_FIRST_ARG, 16);

        let mut published = Vec::new();
        assert!(sub_4a1510_publish(5, |a, b| {
            published.push((a, b));
            true
        }));
        assert_eq!(published, vec![(0, 5), (1, 0), (2, 5)]);
        let mut published2 = Vec::new();
        sub_4a1510_publish(0, |a, b| {
            published2.push((a, b));
            true
        });
        assert_eq!(published2, vec![(0, 0), (1, 1), (2, 0)]);
    }

    #[test]
    fn list_string_and_index_helpers_behave_like_retail_loops() {
        let entries = ["a", "bb", "ccc"];
        assert_eq!(sub_488ff0_copy_entry(&entries, 1), Some("bb".to_string()));
        assert_eq!(sub_488ff0_copy_entry(&entries, 3), None);

        // 0x00489410 appends unconditionally (no `existed`/dedup gate),
        // returns 0/1 and reports count-1 through its out argument.
        let mut table = Sub489410Table {
            columns: 2,
            ..Sub489410Table::default()
        };
        let mut budget = 3; // one 12-byte row + two 12-byte children
        let mut index = -1;
        assert_eq!(
            sub_489410_register(&mut table, 0x1234, &mut budget, Some(&mut index)),
            1
        );
        assert_eq!(index, 0);
        assert_eq!((budget, table.row_count()), (0, 1));
        assert_eq!(table.row_values, vec![0x1234]);
        assert_eq!(table.child_counts, vec![2]);
        assert_eq!(table.index_array, vec![0]);

        // Same value appended again: retail allocates another row (no dedup).
        let mut budget = 3;
        assert_eq!(
            sub_489410_register(&mut table, 0x1234, &mut budget, None),
            1
        );
        assert_eq!(table.row_values, vec![0x1234, 0x1234]);
        assert_eq!(table.child_counts, vec![2, 2]);
        assert_eq!(table.index_array, vec![0, 1]);

        // The dialogue table in the dump is 3 rows x 2 children, index [0,1,2].
        let mut budget = 3;
        assert_eq!(
            sub_489410_register(&mut table, 0x55, &mut budget, Some(&mut index)),
            1
        );
        assert_eq!(index, 2);
        assert_eq!(table.row_count(), 3);
        assert_eq!(table.child_counts, vec![2, 2, 2]);
        assert_eq!(table.index_array, vec![0, 1, 2]);

        // A second dumped dialogue table has 2 rows x 4 children, [0,1].
        let mut wide = Sub489410Table {
            columns: 4,
            ..Sub489410Table::default()
        };
        for expected in 0..2i32 {
            let mut budget = 5; // one row + four children
            let mut index = -1;
            assert_eq!(
                sub_489410_register(&mut wide, 0, &mut budget, Some(&mut index)),
                1
            );
            assert_eq!(index, expected);
        }
        assert_eq!(wide.child_counts, vec![4, 4]);
        assert_eq!(wide.index_array, vec![0, 1]);

        // Allocation failure (only 2 of the needed 3 blocks) is a no-op.
        let before = table.clone();
        let mut small_budget = 2;
        let mut index = -99;
        assert_eq!(
            sub_489410_register(&mut table, 0x77, &mut small_budget, Some(&mut index)),
            0
        );
        assert_eq!(table, before);
        assert_eq!((small_budget, index), (2, -99));

        let strings: Vec<String> = entries.iter().map(|s| s.to_string()).collect();
        assert_eq!(
            sub_4a1560_select_entry(&strings, 2),
            Some("ccc".to_string())
        );
        assert_eq!(sub_4a1560_select_entry(&strings, 9), None);

        let mut alloc_sizes = Vec::new();
        let idx = sub_488550_index_array(4, |n| {
            alloc_sizes.push(n);
            Some(10)
        });
        assert_eq!(alloc_sizes, vec![16]);
        assert_eq!(idx, Some(vec![10, 11, 12, 13]));
        assert_eq!(sub_488550_index_array(0, |_| Some(0)), None);
    }

    #[test]
    fn screen_sequences_and_flag_swaps_follow_decompiled_literals() {
        let st = ScreenEnterState {
            dword_72b980: 0,
            dword_72b830: 0x1111,
            dword_72b82c: 0x2222,
            handler_set: false,
        };
        let mut controls = Vec::new();
        let mut entered = 0;
        let out = sub_4a3360_enter(
            st,
            |name| {
                controls.push(name);
                Some(1)
            },
            || entered += 1,
        );
        assert_eq!(out.dword_72b980, 0x1111);
        assert_eq!(out.dword_72b830, 0);
        assert_eq!(out.dword_72b82c, 0);
        assert!(out.handler_set);
        assert_eq!(controls, vec!["zoomslider", "glamnext"]);
        assert_eq!(entered, 1);

        use sub_4c2c00_ids::*;
        let mut steps = Vec::new();
        let r = sub_4c2c00_leave(
            9,
            |id| steps.push(id),
            |v| {
                assert_eq!(v, 9);
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(steps.len(), 9);
        assert_eq!(steps[0], RESET_FLAG);
        assert_eq!(steps[2], SET_8ADA84);
        assert_eq!(steps[3], GET_POSTGAME);
        assert_eq!(steps[4], GET_POSTGAME);
        assert_eq!(steps[5], GLOBAL_POSTGAME);
        assert_eq!(steps[6], DROP_DRIVER);
        assert_eq!(steps[7], CLEAR_8ADA84);
        assert_eq!(steps[8], REENTER);

        assert_eq!(sub_49d4d0_toggle_flags(0xff, 0x00, false), (0x7f, 0x80));
        assert_eq!(sub_49d4d0_toggle_flags(0xff, 0x00, true), (0xff, 0x00));
        assert_eq!(sub_49d4d0_toggle_flags(0x00, 0xff, true), (0x80, 0x7f));

        let mut freed = 0;
        assert_eq!(sub_4e4e70_clear_list(3, || freed += 1), 4);
        assert_eq!(freed, 4);
    }

    #[test]
    fn locked_list_operations_and_server_entries_match_branch_counts() {
        let mut locks = 0;
        let mut unlocks = 0;
        let mut removed = 0;
        assert!(sub_4e52a0_remove(
            true,
            true,
            || locks += 1,
            || unlocks += 1,
            || removed += 1
        ));
        assert_eq!((locks, unlocks, removed), (1, 1, 1));
        assert!(!sub_4e52a0_remove(
            false,
            true,
            || {},
            || {},
            || removed += 1
        ));
        assert!(!sub_4e52a0_remove(
            true,
            false,
            || locks += 1,
            || unlocks += 1,
            || removed += 1
        ));
        assert_eq!((locks, unlocks, removed), (2, 2, 1));

        let mut replaced = 0;
        assert!(sub_4e5350_update(
            true,
            true,
            true,
            || {},
            || {},
            || replaced += 1
        ));
        assert_eq!(replaced, 1);
        assert!(!sub_4e5350_update(
            true,
            false,
            true,
            || {},
            || {},
            || replaced += 1
        ));
        assert!(!sub_4e5350_update(
            false,
            true,
            true,
            || {},
            || {},
            || replaced += 1
        ));
        assert_eq!(replaced, 1);
        assert!(sub_4e5350_update(
            true,
            true,
            false,
            || {},
            || {},
            || replaced += 1
        ));
        assert_eq!(replaced, 1);

        let mut entries = Vec::new();
        let mut probed = 0;
        let n = sub_4f25a0_register_servers(
            true,
            || {
                probed += 1;
                true
            },
            || true,
            |name, kind, flag| entries.push((name, kind, flag)),
        );
        assert_eq!(n, 2);
        assert_eq!(entries, vec![("TCP", 2, true), ("EA NPS", 3, true)]);
        assert_eq!(probed, 1);
        let mut entries2 = Vec::new();
        assert_eq!(
            sub_4f25a0_register_servers(
                true,
                || true,
                || false,
                |n, k, f| entries2.push((n, k, f))
            ),
            0
        );
        assert_eq!(entries2, vec![("TCP", 2, true)]);

        assert_eq!(sub_4d3950_quad_scale(-10.0, 4.0), 4.0);
        assert_eq!(sub_4d3950_quad_scale(-2.5, 4.0), 2.5);
    }

    #[test]
    fn replay_copy_and_event_codes_match_numeric_constants() {
        let src = [1u8, 2, 3, 4];
        let mut dst = [0u8; 4];
        assert_eq!(sub_4a05b0_copy(Some(&src), &mut dst), 0);
        assert_eq!(dst, src);
        let mut small = [0u8; 2];
        assert_eq!(sub_4a05b0_copy(Some(&src), &mut small), 1);
        assert_eq!(small, [1, 2]);
        let mut none: [u8; 0] = [];
        assert_eq!(sub_4a05b0_copy(None, &mut none), -1);

        let normal = sub_4e1130_event_codes(0, false, false, false);
        assert_eq!(normal[2], Some(2));
        assert_eq!(normal[3], Some(258));
        assert_eq!(normal[0], None);
        let combo = sub_4e1130_event_codes(1, true, true, true);
        assert_eq!(combo[2], Some(0x1000_0000 + 0x017f_0001));
        assert_eq!(combo[3], Some(0x1000_0000 + 0x0180_ff01));
        assert_eq!(combo[4], Some(0x1000_0000 + 770));
        assert_eq!(combo[7], Some(0x1000_0000 + 514));
        assert_eq!(combo[0], Some(0x1000_0000 + 0x0080_ff01));
        assert_eq!(combo[1], Some(0x1000_0000 + 0x007f_0001));
        assert_eq!(combo[5], Some(0x1000_0000 + 2));
        assert_eq!(combo[6], Some(0x1000_0000 + 258));
        assert!(sub_4d1910_teardown(1, 1));
        assert!(!sub_4d1910_teardown(0, 1));
        assert!(!sub_4d1910_teardown(1, 0));
    }
}
