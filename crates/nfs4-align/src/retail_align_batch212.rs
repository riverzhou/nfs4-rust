//! Phase-2 retail alignment batch 212.
//!
//! Every item below follows a Hex-Rays function from `re/decompiled/all` in the
//! address range `0x401000..0x480000` (NFS4 4.50, image base `0x400000`).
//! The Rust side is an idiomatic, deterministic model of the numeric logic;
//! native side effects are represented by explicit event vectors or callbacks
//! so the decompiled constants and branch predicates can be asserted in tests.
//! Nothing here is tuned against rendered output; the evidence consists of the
//! decompiled arithmetic, constants read from the retail image (`idalib`
//! database queries), and bit-level assertions.

/// 28-byte triangle reference record + vertex data from `sub_433950`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212ShadeVertex {
    pub depth: f32,
    /// Visibility/opacity byte at `+20` in the pointed vertex record.
    pub flags: u8,
    pub color: [u8; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212ShadeRef {
    pub vertex: usize,
    pub word4: u16,
    pub word6: u16,
    pub primary: [u8; 3],
    pub secondary: [u8; 3],
}

/// `sub_433950`: index-triangle visibility test plus per-channel max blending.
///
/// The original walks a `(count, pointer)` pair from `dword_5E05B4`, converts
/// each `u16` index through `28 * index + base`, rejects triangles when the
/// first vertex is farther than `dword_655B94 + 44`, and rejects when all four
/// vertex opacity bytes share a bit. Otherwise it raises the three color
/// bytes of each of the four pointed vertices to the maximum of the reference
/// record's primary (`+20..22`) / secondary (`+24..26`) colors when `+4`/`+6`
/// are zero respectively.
pub fn sub_433950_shade(
    vertices: &mut [Batch212ShadeVertex],
    refs: &[Batch212ShadeRef],
    triangles: &[[u16; 4]],
    depth_limit: f32,
) -> usize {
    let mut accepted = 0usize;
    for tri in triangles {
        let r = [
            refs[tri[0] as usize],
            refs[tri[1] as usize],
            refs[tri[2] as usize],
            refs[tri[3] as usize],
        ];
        let v = [r[0].vertex, r[1].vertex, r[2].vertex, r[3].vertex];
        if (vertices[v[0]].depth as f64) > depth_limit as f64 {
            continue;
        }
        let shared = vertices[v[0]].flags
            & vertices[v[1]].flags
            & vertices[v[2]].flags
            & vertices[v[3]].flags;
        if shared != 0 {
            continue;
        }
        for reference in r {
            let vertex = &mut vertices[reference.vertex];
            if reference.word4 == 0 {
                for (dst, src) in vertex.color.iter_mut().zip(reference.primary) {
                    *dst = (*dst).max(src);
                }
            }
            if reference.word6 == 0 {
                for (dst, src) in vertex.color.iter_mut().zip(reference.secondary) {
                    *dst = (*dst).max(src);
                }
            }
        }
        accepted += 1;
    }
    accepted
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212CursorEvent {
    Scroll(i32),
    Color(i32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212CursorState {
    pub flags11: u8,
    pub word10: i32,
    pub word156: i32,
    pub word164: i32,
    pub kind172: u16,
}

/// `sub_47AA90`: two cursor readouts laid out from 16.16 fixed point fields.
///
/// The upper half of `+10` is added to the upper half of `+164` (first row) and
/// `+156` (second row); each row emits the position event twice. A flag bit
/// `0x20` suppresses the first row. The selected row (kind `2` / `1`) uses the
/// highlight color `-1`, otherwise `-13305387`.
pub fn sub_47aa90_cursor(state: &Batch212CursorState) -> Vec<Batch212CursorEvent> {
    let mut events = Vec::new();
    let base = state.word10 >> 16;
    if state.flags11 & 0x20 == 0 {
        let y = (state.word164 >> 16) + base;
        events.push(Batch212CursorEvent::Scroll(y));
        events.push(Batch212CursorEvent::Scroll(y));
        let color = if state.kind172 == 2 { -1 } else { -133_053_87 };
        events.push(Batch212CursorEvent::Color(color));
    }
    let y = (state.word156 >> 16) + base;
    events.push(Batch212CursorEvent::Scroll(y));
    events.push(Batch212CursorEvent::Scroll(y));
    let color = if state.kind172 == 1 { -1 } else { -133_053_87 };
    events.push(Batch212CursorEvent::Color(color));
    events
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212Panel {
    pub field10: i32,
    pub field12: i32,
    pub field130: i32,
    pub field132: i32,
    pub field134: i32,
    pub field136: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch212FrameRect {
    pub x: i32,
    pub y: i32,
    pub fill: i32,
    pub edge_a: i32,
    pub edge_b: i32,
}

/// `sub_47AE70`: three repeatedly drawn panel rectangles.
///
/// The x coordinate is `(x10>>16)+(x132>>16)+(x134>>16)/2`; y is
/// `(y12>>16)+(y130>>16)+(y136>>16)`. The first rectangle is offset by
/// `(+3,+3)`, the second by `(0,+1)`, and the third by `(0,0)`.
/// `fill_rgb` is the channel-replicated value the decompiler kept in the live
/// register `v1` after `sub_4EE210`; it becomes `0xAF000000 | rgb` for the
/// middle rectangle and `0xFF000000 | rgb` for the front one.
pub fn sub_47ae70_rects(panel: &Batch212Panel, fill_rgb: u32) -> [Batch212FrameRect; 3] {
    let x = (panel.field10 >> 16) + (panel.field132 >> 16) + (panel.field134 >> 16) / 2;
    let y = (panel.field12 >> 16) + (panel.field130 >> 16) + (panel.field136 >> 16);
    let rgb = fill_rgb & 0x00FF_FFFF;
    [
        Batch212FrameRect {
            x: x + 3,
            y: y + 3,
            fill: -16_777_216,
            edge_a: -16_777_216,
            edge_b: -16_777_216,
        },
        Batch212FrameRect {
            x,
            y: y + 1,
            fill: (0xAF00_0000 | rgb) as i32,
            edge_a: -1_342_177_281,
            edge_b: -1_358_954_496,
        },
        Batch212FrameRect {
            x,
            y,
            fill: (0xFF00_0000 | rgb) as i32,
            edge_a: -1,
            edge_b: -16_777_216,
        },
    ]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212StrengthState {
    pub s0: u8,
    pub s1: u8,
    pub s2: u8,
    pub s3: u8,
    pub f0: f32,
    pub f1: f32,
    pub f2: f32,
    pub f3: f32,
    pub active_a: bool,
    pub active_b: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch212BarDraw {
    pub mode: i32,
    pub group: i32,
    pub channel: i32,
    pub strength: u8,
    pub value: f32,
    pub aux: i32,
}

/// `sub_44B0F0`: bridge the two pairs of tire/wheel slip strengths to five
/// `sub_448540` draw commands.
///
/// Constants read from the image: `flt_593221 = 0.5` (`0x3F000000`) and
/// `flt_593225 = 10.0` (`0x41200000`). Both inputs present averages them before
/// scaling; the second pair uses modes `4`/`5` and channel `10` instead of
/// `2`/`3` and channel `8`.
pub fn sub_44b0f0_strength(state: &mut Batch212StrengthState) -> Vec<Batch212BarDraw> {
    let mut draws = Vec::new();
    if state.s0 != 0 && state.s1 != 0 {
        let v = ((state.f0 + state.f1) * 0.5) * 10.0;
        draws.push(Batch212BarDraw {
            mode: 2,
            group: 6,
            channel: 8,
            strength: state.s0,
            value: v,
            aux: 0,
        });
        state.active_a = true;
    } else if state.s0 != 0 {
        draws.push(Batch212BarDraw {
            mode: 2,
            group: 6,
            channel: 8,
            strength: state.s0,
            value: state.f0 * 10.0,
            aux: 0,
        });
        state.active_a = true;
    } else if state.s1 != 0 {
        draws.push(Batch212BarDraw {
            mode: 2,
            group: 6,
            channel: 8,
            strength: state.s1,
            value: state.f1 * 10.0,
            aux: 0,
        });
        state.active_a = true;
    } else if state.active_a {
        draws.push(Batch212BarDraw {
            mode: 3,
            group: 6,
            channel: 8,
            strength: 0,
            value: 0.0,
            aux: 0,
        });
        state.active_a = false;
    }

    if state.s2 != 0 && state.s3 != 0 {
        let v = ((state.f2 + state.f3) * 0.5) * 10.0;
        draws.push(Batch212BarDraw {
            mode: 2,
            group: 6,
            channel: 10,
            strength: state.s3,
            value: v,
            aux: 0,
        });
        state.active_b = true;
    } else if state.s2 != 0 {
        draws.push(Batch212BarDraw {
            mode: 4,
            group: 6,
            channel: 10,
            strength: state.s2,
            value: state.f2 * 10.0,
            aux: 0,
        });
        state.active_b = true;
    } else if state.s3 != 0 {
        draws.push(Batch212BarDraw {
            mode: 4,
            group: 6,
            channel: 10,
            strength: state.s3,
            value: state.f3 * 10.0,
            aux: 0,
        });
        state.active_b = true;
    } else if state.active_b {
        draws.push(Batch212BarDraw {
            mode: 5,
            group: 6,
            channel: 10,
            strength: 0,
            value: 0.0,
            aux: 0,
        });
        state.active_b = false;
    }
    draws
}

/// `sub_435A30`: drain a six-entry handle table into an output table.
///
/// For each of the six slots: when `a3[i] != 0`, write `(a3[i], a1[i])` and
/// clear the pointee of `a1[i]`; otherwise write the 64-bit zero marker
/// (`qword_829058`). Both source entries become zero. The original then issues
/// its GL state calls and finally `sub_510CD0(0.0)`.
pub fn sub_435a30_drain(
    a1: &mut [i32; 6],
    a3: &mut [i32; 6],
    zero_pair: (i32, i32),
) -> [(i32, i32); 6] {
    let mut out = [(0, 0); 6];
    for i in 0..6 {
        if a3[i] != 0 {
            let ptr = a1[i];
            out[i] = (a3[i], ptr);
        } else {
            out[i] = zero_pair;
        }
        a3[i] = 0;
        a1[i] = 0;
    }
    out
}

/// `sub_44FAA0`: auto-repeat cursor counter + 30-tick blink phase.
///
/// `now - 12` is the repeat deadline; while the stepped time readout is above
/// it the counter increments. After the advance check the phase becomes
/// `(phase+1) % 30`; a phase below `15` emits the `-1` text color.
pub fn sub_44faa0_update(
    enabled: bool,
    scroll: &mut i32,
    phase: &mut i32,
    now: i32,
    steps: &mut impl Iterator<Item = i32>,
    advanced: bool,
) -> (i32, Vec<i32>) {
    let mut count = 0;
    let mut colors = Vec::new();
    if !enabled {
        return (count, colors);
    }
    let deadline = now - 12;
    if *scroll != 0 {
        while let Some(step) = steps.next() {
            if step <= deadline {
                break;
            }
            count += 1;
        }
    }
    colors.push(-1);
    if advanced {
        if *scroll != 0 {
            let _ = steps.next();
        }
        let next = *phase + 1;
        let _quotient = next / 30;
        *phase = next % 30;
        if *phase < 15 {
            colors.push(-1);
        }
    }
    (count, colors)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212ClearEvent {
    FreeFirst(i32),
    FreeSecond(i32),
    FreeMode,
    FreeAux,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Batch212Effect {
    pub kind4: i32,
    pub entries: [[i32; 2]; 16],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch212EffectSlot {
    pub effect: Option<Batch212Effect>,
    pub aux: [i32; 3],
}

/// `sub_430130`: tear down one effect slot.
///
/// Constant geometry from the decompilation: 16 records of 12 bytes, first
/// handle at `+36` and second handle at `+228`. Every `-1` sentinel is skipped;
/// non-sentinel entries are freed and reset to `-1`. Mode 1 does not free the
/// per-slot extras unless this is slot 1; slot 0 is freed in other modes.
pub fn sub_430130_clear(
    slot: usize,
    slots: &mut [Batch212EffectSlot; 2],
    mode: i32,
    events: &mut Vec<Batch212ClearEvent>,
) -> usize {
    let Some(effect) = slots[slot].effect.as_mut() else {
        return slot;
    };
    effect.kind4 = 0;
    for entry in &mut effect.entries {
        if entry[0] != -1 {
            events.push(Batch212ClearEvent::FreeFirst(entry[0]));
            if entry[1] != -1 {
                events.push(Batch212ClearEvent::FreeSecond(entry[1]));
            }
            *entry = [-1, -1];
        }
    }
    if (mode != 1 && slot == 0) || slot == 1 {
        events.push(Batch212ClearEvent::FreeMode);
        events.push(Batch212ClearEvent::FreeAux);
        events.push(Batch212ClearEvent::FreeAux);
        events.push(Batch212ClearEvent::FreeAux);
    }
    slots[slot].effect = None;
    slot
}

/// `sub_41CDC0`: seven-column piece rows for a player's 14 piece slots.
///
/// `present[i]` is `sub_41CC00(player, i) != 0`. With `head = 6 - start` and
/// `tail = end + 7`: an available piece is `S` on the exact boundary, `O` when
/// outside the boundary window, else `P` when inside (`7-start ..= end+6`).
/// Row two uses the same rules for piece indices `7..14`.
pub fn sub_41cdc0_rows(present: &[bool; 14], start: i32, end: i32) -> String {
    let mut row_a = ['-'; 7];
    let mut row_b = ['-'; 7];
    for i in 0..7i32 {
        if present[i as usize] {
            if 6 - start == i || end + 7 == i {
                row_a[i as usize] = 'S';
            }
            if 6 - start > i || end + 7 < i {
                row_a[i as usize] = 'O';
            }
            if 7 - start <= i && end + 6 >= i {
                row_a[i as usize] = 'P';
            }
        }
        let piece = i + 7;
        if present[piece as usize] {
            if piece == 6 - start || piece == end + 7 {
                row_b[i as usize] = 'S';
            }
            if piece < 6 - start || piece > end + 7 {
                row_b[i as usize] = 'O';
            }
            if piece >= 7 - start && piece <= end + 6 {
                row_b[i as usize] = 'P';
            }
        }
    }
    let a: String = row_a.iter().collect();
    let b: String = row_b.iter().collect();
    format!("{a} {b}")
}

/// `sub_437ED0`: impact-state cache update. Returns `2` (kind 3), `1` (kind 1,
/// too-far/ineligible) or `-1` when a new impact entry was spawned, `0` while
/// the cached entry is still alive.
///
/// `flags504 & 2` selects the 0 threshold instead of 11. The distance input is
/// `|y| + |x|` truncated to `i32`. At 25 or more the random bucket probe uses
/// argument 3, otherwise argument 2. A negative sampled byte is replaced by
/// `-2`; otherwise byte 1 is filled from the high byte of a clock sample and
/// byte 2 is cleared.
pub fn sub_437ed0_impact(
    kind: u8,
    flags504: u8,
    x: f32,
    y: f32,
    cache: &mut [i8; 3],
    mut probe: impl FnMut(i32) -> u8,
    clock: u16,
    emits: &mut Vec<u8>,
) -> i32 {
    let threshold = if flags504 & 2 != 0 { 0 } else { 11 };
    let dist = (x.abs() + y.abs()) as i32;
    if kind != 2 {
        return if kind == 3 { 2 } else { 1 };
    }
    if cache[0] != -1 {
        return 0;
    }
    if dist < threshold {
        return 1;
    }
    let sampled = if dist >= 25 { probe(3) } else { probe(2) };
    cache[0] = sampled as i8;
    if cache[0] < 0 {
        cache[0] = -2;
    } else {
        cache[1] = (clock >> 8) as i8;
        emits.push(clock as u8);
        cache[2] = 0;
    }
    -1
}

/// `sub_432070`: allocate `first + second` bytes and fill them.
///
/// The original sets `*a2 = 0`, computes `first = sub_431D40(a1)` and
/// `second = sub_431DA0(a1)`, allocates the sum, and only writes the size
/// back after the fill reports success. Allocation or fill failure frees the
/// block and returns null.
pub fn sub_432070_alloc(
    first: usize,
    second: usize,
    alloc: &mut impl FnMut(usize) -> Option<Vec<u8>>,
    fill: &mut impl FnMut(&mut Vec<u8>) -> bool,
    free: &mut impl FnMut(),
) -> Option<usize> {
    let total = first + second;
    if let Some(mut block) = alloc(total) {
        if fill(&mut block) {
            return Some(total);
        }
        free();
    }
    None
}

/// Result of `sub_47BFA0`'s widget default block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch212WidgetDefaults {
    pub width88: u16,
    pub height90: u16,
    pub w132: u16,
    pub w134: u16,
    pub w136: u16,
    pub w138: u16,
    pub w140: u16,
    pub w142: u16,
    pub w144: u16,
    pub w146: u16,
    pub w148: u16,
    pub w150: u16,
    pub w152: u16,
    pub w154: u16,
    pub w156: u16,
    pub w158: u16,
    pub w164: u16,
    pub w166: u16,
    pub d96: i32,
    pub d100: i32,
    pub d104: i32,
    pub d108: i32,
    pub d128: i32,
    pub kind172: u16,
    pub kind174: u16,
    pub glyphs: [u16; 6],
    pub text0: u16,
    pub text1: u16,
    pub line0: u16,
    pub line1: u16,
    pub flags8: u8,
}

/// `sub_47BFA0`: apply the fixed 22x40/163x187 widget geometry.
///
/// `flt` fields read by callers (`+160/+168`) are `sub_49F240(...) + 15`, and
/// the two lines at `+162/+170` are 18. The first two writes (`80` when zero)
/// are immediately overwritten by `163` and `187`. Six glyph widths are taken
/// from `sub_534620`; the final two flags set bit 7 and clear bit 5.
pub fn sub_47bfa0_widget(widths: [u16; 6], text_widths: [u16; 2]) -> Batch212WidgetDefaults {
    let mut width88 = 80;
    let mut height90 = 80;
    width88 = 163;
    height90 = 187;
    Batch212WidgetDefaults {
        width88,
        height90,
        w132: 22,
        w134: 40,
        w136: 100,
        w138: 100,
        w140: 22,
        w142: 15,
        w144: 15,
        w146: 100,
        w148: 107,
        w150: 115,
        w152: 40,
        w154: 15,
        w156: 162,
        w158: 15,
        w164: 138,
        w166: 15,
        d96: 127,
        d100: 223,
        d104: 79,
        d108: 127,
        d128: 0,
        kind172: 0,
        kind174: 0,
        glyphs: widths,
        text0: text_widths[0] + 15,
        text1: text_widths[1] + 15,
        line0: 18,
        line1: 18,
        flags8: 0x80,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212MenuEvent {
    Arg(i32, i32),
    Refresh,
}

/// `sub_465B90`: three-state transition for the results-grid intro.
///
/// State 1 moves to 2 only when `dword_676170 != 0`; with `dword_676188` in
/// `0..=2` it emits `(27,0)`, `(34 - index, 0)` and, when the two level values
/// differ, `(29,0)`. State 2 advances to 3 when the poll succeeds; state 3
/// resets to 0. Every state-1 exit refreshes with `sub_452880()`.
pub fn sub_465b90_step(
    state: &mut i32,
    has_mode: bool,
    profile_index: i32,
    level: i32,
    level_base: i32,
    poll_done: bool,
    events: &mut Vec<Batch212MenuEvent>,
) -> i32 {
    match *state {
        1 => {
            if has_mode {
                *state = 2;
                if profile_index != -1 && profile_index < 3 {
                    events.push(Batch212MenuEvent::Arg(27, 0));
                    events.push(Batch212MenuEvent::Arg(34 - profile_index, 0));
                    if level != level_base {
                        events.push(Batch212MenuEvent::Arg(29, 0));
                    }
                }
            } else {
                *state = 0;
            }
            events.push(Batch212MenuEvent::Refresh);
        }
        2 => {
            if poll_done {
                *state = 3;
            }
        }
        3 => *state = 0,
        _ => return 0,
    }
    0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212InitEvent {
    ClearBit(usize),
    QueryMain,
    QueryRows,
    ApplyRows,
    Audio,
    Lookup(i32),
    Preset(i32),
    Finish,
}

/// `sub_4761B0`: clear four widget option bits and, when `dword_676170 != 0`,
/// run the main/row queries and apply the resulting preset when the lookup
/// returns `0..3`.
pub fn sub_4761b0_init(
    has_mode: bool,
    lookup: i32,
    preset_value: i32,
    events: &mut Vec<Batch212InitEvent>,
) -> i32 {
    for widget in 0..4 {
        events.push(Batch212InitEvent::ClearBit(widget));
    }
    if has_mode {
        events.push(Batch212InitEvent::QueryMain);
        events.push(Batch212InitEvent::QueryRows);
        events.push(Batch212InitEvent::ApplyRows);
        events.push(Batch212InitEvent::Audio);
        events.push(Batch212InitEvent::Lookup(lookup));
        if lookup != -1 && lookup < 3 {
            events.push(Batch212InitEvent::Preset(preset_value));
        }
    }
    events.push(Batch212InitEvent::Finish);
    0
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212CarUi {
    pub change_enabled: bool,
    pub select_enabled: bool,
    pub buy_enabled: bool,
    pub credit_visible: bool,
}

/// `sub_464A10`: car colour controls and the buy button availability flags.
///
/// Both colour widgets are cleared then re-enabled when `speed_mode == 1` or
/// `allow_colors` is true. The buy widget is enabled only when `money < price`
/// (`price` is the float conversion of `sub_475E50`). The credit widget starts
/// visible and is hidden when `hide_credit` is true.
pub fn sub_464a10_car_ui(
    speed_mode_one: bool,
    allow_colors: bool,
    price: f32,
    money: f32,
    hide_credit: bool,
    ui: &mut Batch212CarUi,
) -> Batch212CarUi {
    let colors = speed_mode_one || allow_colors;
    ui.change_enabled = colors;
    ui.select_enabled = colors;
    ui.buy_enabled = money < price;
    ui.credit_visible = !hide_credit;
    *ui
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212ArenaSlot {
    pub flags8: u8,
    pub flags11: u8,
}

/// `sub_462500`: apply the `A00..A03` arena slot visibility flags.
///
/// All four entries get bit 7 of `+8`. When `selected` names an entry, `+11`
/// bit 3 is cleared (and set when the selection is 3) and `+8` bit 7 is
/// cleared. The decompiler formats the names with `"A%02d"`.
pub fn sub_462500_arena(selected: i32, slots: &mut [Batch212ArenaSlot; 4]) -> i32 {
    for (index, slot) in slots.iter_mut().enumerate() {
        slot.flags8 |= 0x80;
        if selected != -1 && index == selected as usize && (0..4).contains(&selected) {
            slot.flags11 &= !0x08;
            if selected == 3 {
                slot.flags11 |= 0x08;
            }
            slot.flags8 &= !0x80;
        }
    }
    selected
}

/// `sub_4651A0`: build the `word_5B26DC` / `word_5B26F2` lookup rows.
///
/// Entry `i` in `1..count` is `i + 697`; its boolean is `i - 1 < selected`.
/// Entry `count` is the zero terminator. A negative selection is replaced by 0.
pub fn sub_4651a0_rows(count: i32, selected: i32) -> (Vec<u16>, Vec<bool>) {
    let count = if count < 0 { 0 } else { count as usize };
    let selected = if selected == -1 { 0 } else { selected };
    let mut words = vec![0u16; count + 1];
    let mut masks = vec![false; count + 1];
    let mut i = 1usize;
    while i < count {
        words[i] = (i as u16).wrapping_add(697);
        masks[i] = ((i as i32) - 1) < selected;
        i += 1;
    }
    (words, masks)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212PhotoState {
    pub d830: i32,
    pub d834: i32,
    pub d838: i32,
    pub d8: i32,
    pub word828: u16,
    pub word824_hi: u16,
    pub word824_lo: u16,
    pub c8: i32,
    pub cc: i32,
    pub c4: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212PhotoMenu {
    pub pause_present: bool,
    pub credit_present: bool,
    pub flags8: u8,
    pub pause_cb: Option<i32>,
    pub pause_text: Option<i32>,
}

/// `sub_47EC30`: initialise the photo/pause overlay state.
///
/// Fixed values: three zero words, `dword_5B38D8 = 200`, `word_68C828 = 1`, the
/// high word of `dword_68C824` is 1. If `dword_7C3CC0 == 0` then the mirror
/// triple is `(dword_7C3CC8, 7C3CCC, 7C3CC4) = (200, 0, 0)`. The measured text
/// width becomes the low word of `dword_68C824`; the pause entry clears its
/// bit 0 and the credit entry masks its byte with `0x7E`.
pub fn sub_47ec30_photo(
    ratio_is_zero: bool,
    measured_width: u16,
    pause_present: bool,
    credit_present: bool,
    flags8: u8,
) -> (Batch212PhotoState, Batch212PhotoMenu) {
    let mut state = Batch212PhotoState {
        d830: 0,
        d834: 0,
        d838: 0,
        d8: 200,
        word828: 1,
        word824_hi: 1,
        word824_lo: measured_width,
        c8: 0,
        cc: 0,
        c4: 0,
    };
    if ratio_is_zero {
        state.c8 = 200;
        state.cc = 0;
        state.c4 = 0;
    }
    let mut menu = Batch212PhotoMenu {
        pause_present,
        credit_present,
        flags8,
        pause_cb: None,
        pause_text: None,
    };
    if pause_present {
        menu.pause_cb = Some(1);
        menu.pause_text = Some(1);
        menu.flags8 &= !1;
    }
    if credit_present {
        menu.flags8 &= 0x7E;
    }
    (state, menu)
}

fn batch212_eq_ascii_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `sub_473A00`: path/name resolution that appends one selected name.
///
/// The primary lookup returns `None` when the path slot is empty. A primary
/// equal to `"traffic"` is replaced by the alternate lookup. If the result is
/// still empty, an `a1 == 0` input returns `None`; otherwise the retry closure
/// is invoked once and its result is appended. A successful name is copied to
/// the end of `buffer`.
pub fn sub_473a00_resolve(
    a1_is_zero: bool,
    primary: Option<&str>,
    traffic_alt: Option<&str>,
    retry: &mut impl FnMut() -> Option<String>,
    buffer: &mut String,
) -> Option<()> {
    let mut chosen: Option<String> = primary.map(str::to_owned);
    if let Some(name) = chosen.as_deref() {
        if batch212_eq_ascii_ignore_case(name, "traffic") {
            chosen = traffic_alt.map(str::to_owned);
        }
    }
    let name = match chosen {
        Some(name) => name,
        None => {
            if a1_is_zero {
                return None;
            }
            retry()?
        }
    };
    buffer.push_str(&name);
    Some(())
}

/// `sub_473AC0`: second path/name lookup variant.
///
/// The first lookup is consulted, and a `"traffic"` name takes the alternate
/// lookup. If the name is still empty, the `dword_68A5BC != 0` case returns
/// `false`; otherwise the fallback `sub_473A00(0)` path is tried and must have
/// produced a name for this function to report success.
pub fn sub_473ac0_resolve(
    a1_zero_state: bool,
    first: Option<&str>,
    traffic_alt: Option<&str>,
    retry: &mut impl FnMut() -> Option<String>,
    buffer: &mut String,
) -> bool {
    let mut chosen: Option<String> = first.map(str::to_owned);
    if let Some(name) = chosen.as_deref() {
        if batch212_eq_ascii_ignore_case(name, "traffic") {
            chosen = traffic_alt.map(str::to_owned);
        }
    }
    if let Some(name) = chosen {
        buffer.push_str(&name);
        return true;
    }
    if a1_zero_state {
        return false;
    }
    match retry() {
        Some(name) => {
            buffer.push_str(&name);
            true
        }
        None => false,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212TriVertex {
    /// Float at `+8` (written back as the scaled alpha/coverage).
    pub alpha: f32,
    /// Float at `+12`; must be `<= 1.0` to be eligible.
    pub field12: f32,
    /// Signed byte at `+15`; the high bit rejects the vertex.
    pub signed_flag15: i8,
    /// Byte at `+20`; OR/AND of these drives the dispatch.
    pub opacity20: u8,
}

/// `sub_4549C0`: dispatch an indexed triangle batch by its opacity masks.
///
/// OR of all `+20` bytes in the batch selects the `sub_454CD0` per-triangle
/// path; AND selects the early exit. When both are zero each vertex with a
/// non-negative `+15` and `+12 <= 1.0` gets `alpha = 0.75 * (1 - field12) + 0.25`
/// (`flt_5B0830 = 0.75`, `flt_5B0834 = 0.25`); all other vertices get
/// `0.75 * 0 + 0.25`. The full-opaque path returns the last loop index.
pub fn sub_4549c0_batch(
    vertices: &mut [Batch212TriVertex],
    triangles: &[[usize; 3]],
    mut translucent: impl FnMut(usize),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    if triangles.is_empty() {
        return 0;
    }
    let mut or = 0u8;
    let mut and = 0xFFu8;
    for tri in triangles {
        for &index in tri {
            let opacity = vertices[index].opacity20;
            or |= opacity;
            and &= opacity;
        }
    }
    if and == 0 {
        if or != 0 {
            for tri in triangles {
                translucent(tri[1]);
            }
        } else {
            for tri in triangles {
                for &index in tri {
                    let v = &mut vertices[index];
                    let t = if v.signed_flag15 >= 0 && v.field12 <= 1.0 {
                        1.0 - v.field12
                    } else {
                        0.0
                    };
                    v.alpha = 0.75 * t + 0.25;
                }
            }
            return finish();
        }
    }
    triangles.len() as i32
}

/// A 32-byte vertex as raw words for `sub_455870` (`+8` is `words[2]`,
/// opacity byte `+20` is the low byte of `words[5]`).
pub fn batch212_word_byte(word: u32, index: usize) -> u8 {
    ((word >> (index * 8)) & 0xFF) as u8
}

/// Per-vertex depth rescale shared by `sub_455870`.
pub fn batch212_blend_scaled_depth(depth_bits: u32) -> u32 {
    let inv = if depth_bits & 0x7FFF_FFFF != 0 {
        1.0f32 / f32::from_bits(depth_bits)
    } else {
        65535.0f32
    };
    let t = if inv.to_bits() <= 0x3F80_0000 {
        1.0f32 - inv
    } else {
        0.0f32
    };
    (0.75f32 * t + 0.25f32).to_bits()
}

/// `sub_455870`: three-vertex alpha blend dispatch.
///
/// Returns a packed low/high byte result when all three vertices already
/// share an opacity bit. Otherwise: a nonzero OR calls the partial blend
/// routine; a zero OR reciprocates each depth (`0 -> 65535`), computes
/// `t = 1 - 1/depth` only when that reciprocal is `<= 1.0` (`0x3F800000`),
/// writes `0.75 * t + 0.25` to `+8`, zeroes `+20`, calls the opaque blend when
/// none of the six checked words is a quiet NaN (`0x7FC00000`), and finally
/// restores the saved `+8` words.
pub fn sub_455870_blend(
    v1: &mut [u32; 8],
    v2: &mut [u32; 8],
    v3: &mut [u32; 8],
    mut partial: impl FnMut(),
    mut opaque: impl FnMut(),
) -> u16 {
    let o1 = batch212_word_byte(v1[5], 0);
    let o2 = batch212_word_byte(v2[5], 0);
    let o3 = batch212_word_byte(v3[5], 0);
    let lo = o2 & o1;
    let hi = lo & o3;
    if hi != 0 {
        return ((hi as u16) << 8) | lo as u16;
    }
    if (o2 | o1 | o3) != 0 {
        partial();
        return 0;
    }
    let saved = [v1[2], v2[2], v3[2]];
    for v in [&mut *v1, &mut *v2, &mut *v3] {
        v[5] = 0;
        v[2] = batch212_blend_scaled_depth(v[2]);
    }
    let is_nan_word = |w: u32| w & 0x7FFF_FFFF == 0x7FC0_0000;
    let any_nan = [&*v1, &*v2, &*v3]
        .iter()
        .any(|v| [0usize, 1, 2, 3, 6, 7].iter().any(|&i| is_nan_word(v[i])));
    if !any_nan {
        opaque();
    }
    v1[2] = saved[0];
    v2[2] = saved[1];
    v3[2] = saved[2];
    (saved[2] & 0xFFFF) as u16
}

#[derive(Clone, Debug, PartialEq)]
pub struct Batch212SoundInit {
    pub setup_args: Vec<i32>,
    pub handles: usize,
    pub mode: i32,
    pub d40: i32,
    pub zero_a: bool,
    pub zero_b: bool,
    pub registered: bool,
}

/// `sub_47C4F0`: bind the sound-source handles and select the volume mode.
///
/// `sub_547C8C` is called with `20, 20, 8, 12`; twelve handle queries precede
/// the mode selection. Mode `a1 == 0` forces `(mode, d40) = (1, hi)`, `a1 <= 1`
/// forces `(1, 1)`, and `a1 == 2` writes `hi` to both. Other `a1` values leave
/// both untouched. The two zero flags are true exactly when the stored values
/// are zero.
pub fn sub_47c4f0_init(
    a1: u32,
    hi_dword: u32,
    initial_mode: i32,
    initial_d40: i32,
) -> Batch212SoundInit {
    let setup_args = vec![20, 20, 8, 12];
    let handle_count = 12usize;
    let mut mode = initial_mode;
    let mut d40 = initial_d40;
    if a1 != 0 {
        if a1 <= 1 {
            mode = 1;
            d40 = 1;
        } else if a1 == 2 {
            mode = hi_dword as i32;
            d40 = hi_dword as i32;
        }
    } else {
        mode = 1;
        d40 = hi_dword as i32;
    }
    Batch212SoundInit {
        setup_args,
        handles: handle_count,
        mode,
        d40,
        zero_a: mode == 0,
        zero_b: d40 == 0,
        registered: true,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Batch212SoundModeState {
    pub aec04: i32,
    pub cea60: i32,
    pub cf098: [i32; 29],
    pub cea74: i32,
    pub aebf4: i32,
    pub aebf8: i32,
}

impl Default for Batch212SoundModeState {
    fn default() -> Self {
        Self {
            aec04: 0,
            cea60: 0,
            cf098: [0; 29],
            cea74: 0,
            aebf4: 0,
            aebf8: 0,
        }
    }
}

/// `sub_41F900`: menu/movie sound mode switch and 29-entry table reset.
///
/// Mode 1 clears `dword_5AEC04` and mode 0 sets it; other modes leave it.
/// All 29 entries of `dword_5CF098` (stride 3) are set to `-1`, and
/// `dword_5CEA60` is cleared. Mode 2 forces `(result, v4, dword_5CEA74)` to
/// `(0, 0, 1)` else `dword_5CEA74 = 0`. When either enabled flag is set the
/// first poll runs; only if the selected mode pair is in `0..=1` does the
/// second poll set the start result. A non-negative start commits and returns
/// `begin()`, otherwise both enabled flags are cleared.
pub fn sub_41f900_update(
    state: &mut Batch212SoundModeState,
    mode: i32,
    cdc: i32,
    ce0: i32,
    mut first_poll: impl FnMut() -> i32,
    mut try_start: impl FnMut() -> i32,
    mut commit: impl FnMut(),
    mut begin: impl FnMut() -> i32,
) -> i32 {
    if mode == 1 {
        state.aec04 = 0;
    } else if mode == 0 {
        state.aec04 = 1;
    }
    state.cea60 = 0;
    state.cf098 = [-1; 29];
    let mut v3 = cdc;
    let mut v4 = mode;
    let mut result = ce0;
    if mode == 2 {
        result = 0;
        state.cea74 = 1;
        v4 = 0;
    } else {
        state.cea74 = 0;
    }
    if state.aebf4 != 0 || state.aebf8 != 0 {
        result = first_poll();
        let mut v1 = -1;
        if (v3 == 0 && v4 == 0)
            || (v3 == 0 && v4 == 1)
            || (v3 == 1 && v4 == 0)
            || (v3 == 1 && v4 == 1)
        {
            result = try_start();
            v1 = result;
        }
        if v1 >= 0 {
            commit();
            return begin();
        }
        state.aebf8 = 0;
        state.aebf4 = 0;
        let _ = v3;
        v3 = 0;
    }
    result
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Batch212TrackNode {
    pub f56: f32,
    pub f60: f32,
    pub i68: i32,
    pub i72: i32,
}

fn batch212_wrap_node(value: i32, laps: i32) -> i32 {
    value.rem_euclid(laps)
}

/// `sub_41DA90`: lap/next-node proximity and segment constraint test.
///
/// The gate compares the raw bits of `+2084` against `1099893939`
/// (`0x418F0CB3`, the float 17.8812008). `+2080 > 0` chooses forward (+1)
/// direction, otherwise -1. The iteration count is `(bits * 6.0 * 1/6)` cast
/// to `i32`, clamped to `1..=50`; each candidate node wraps modulo `dword_65A9D0`.
/// It fails on: `sub_41D9E0` true, the lane dot below `0.5`, `+144 * 2.5`
/// greater than `i68 * f56 + i72 * f60`, the current node's `i68 + i72` greater
/// than the candidate's, or `sub_41DE40` true.
#[allow(clippy::too_many_arguments)]
pub fn sub_41da90_collision(
    laps: i32,
    speed_abs_2084: f32,
    direction_2080: f32,
    speed_field_144: f32,
    current_node: i32,
    track: &[Batch212TrackNode],
    mut on_lap: impl FnMut() -> bool,
    mut next_node: impl FnMut() -> i32,
    mut lane_dot: impl FnMut(usize) -> f64,
    mut near_check: impl FnMut() -> bool,
) -> bool {
    if speed_abs_2084.to_bits() as i32 >= 1_099_893_939 {
        if on_lap() {
            return true;
        }
        let v11 = next_node();
        let dot = lane_dot((v11.max(0) as usize).min(track.len().saturating_sub(1)));
        if dot < 0.5 {
            return true;
        }
        let count = (speed_abs_2084 * 6.0f32) as f64 * (1.0f64 / 6.0);
        let mut n = count as i32;
        if n >= 1 {
            if n > 50 {
                n = 50;
            }
        } else {
            n = 1;
        }
        let step = if direction_2080 <= 0.0 { -1 } else { 1 };
        for i in 0..n {
            let delta = i * step;
            let candidate = batch212_wrap_node(current_node + delta, laps);
            let node = track[candidate as usize];
            let lhs = speed_field_144 as f64 * 2.5;
            let rhs = node.i68 as f64 * node.f56 as f64 + node.i72 as f64 * node.f60 as f64;
            if lhs > rhs {
                return true;
            }
            let cur = track[current_node as usize];
            if cur.i72 + cur.i68 > node.i68 + node.i72 {
                return true;
            }
            if near_check() {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212VehicleOutcome {
    Fallback,
    Updated { position: [f32; 3], steering: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch212Vehicle {
    pub valid: bool,
    pub gate: i32,
    pub active_racer: bool,
    pub mode_is_one: bool,
    pub state: i32,
    pub steering: f32,
    pub spin: f32,
    pub base: [f32; 3],
    /// Three floats added to the base position (`+236/+240/+244`).
    pub speed: [f32; 3],
    /// Row-major 3x3 basis stored at `+52..84`.
    pub basis: [f32; 9],
}

/// `sub_43E3B0`: per-vehicle steering integrator and matrix-projected move.
///
/// Early exits (invalid flag, `dword_7CBACC == 0`, not the active racer,
/// `dword_7C4BEC == 1`, or state 1 with `sub_4D1C40() == 0`) return
/// `Fallback`. State 1 writes 0.5; state 3 clamps to 0.25 (`0x3E800000`) else
/// adds 0.03125; state 2 clamps to -0.25 (`0xBE800000`) else adds -0.03125;
/// other states write 0. The position delta is `basis * speed` using the
/// decompiled row order, added to `base`.
pub fn sub_43e3b0_update(
    vehicle: &mut Batch212Vehicle,
    dword_7cbacc: i32,
    sub_4d1c40: impl Fn() -> i32,
) -> Batch212VehicleOutcome {
    if !vehicle.valid
        || vehicle.gate == 0
        || dword_7cbacc == 0
        || !vehicle.active_racer
        || vehicle.mode_is_one
    {
        return Batch212VehicleOutcome::Fallback;
    }
    if vehicle.state == 1 && sub_4d1c40() == 0 {
        return Batch212VehicleOutcome::Fallback;
    }
    match vehicle.state {
        1 => vehicle.steering = 0.5,
        3 => {
            if vehicle.steering < 0.0 || (vehicle.steering.to_bits() as i32) >= 1_048_576_000 {
                vehicle.steering = f32::from_bits(1_048_576_000);
            } else {
                vehicle.steering += 0.03125;
            }
        }
        2 => {
            if vehicle.steering > 0.0 || vehicle.steering <= -0.25 {
                vehicle.steering = f32::from_bits((-1_098_907_648i32) as u32);
            } else {
                vehicle.steering -= 0.03125;
            }
        }
        _ => vehicle.steering = 0.0,
    }
    let b = &vehicle.basis;
    let s = &vehicle.speed;
    let dx = s[0] * b[0] + s[1] * b[3] + s[2] * b[6];
    let dy = s[0] * b[1] + s[1] * b[4] + s[2] * b[7];
    let dz = s[0] * b[2] + s[1] * b[5] + s[2] * b[8];
    let position = [
        vehicle.base[0] + dx,
        vehicle.base[1] + dy,
        vehicle.base[2] + dz,
    ];
    Batch212VehicleOutcome::Updated {
        position,
        steering: vehicle.steering,
    }
}

/// `sub_42CB70` (volume-scaling branch): `127 * a3 / 655360`, capped at 127.
///
/// Negative results are not clamped (the decompiled code only tests `<= 127`).
pub fn sub_42cb70_scale(a3: i32) -> i32 {
    let value = 127i32.wrapping_mul(a3) / 655_360;
    if value <= 127 {
        value
    } else {
        127
    }
}

/// `sub_44F370` (leading copy): copy the `"System"` literal into the local
/// 132-byte buffer two bytes at a time and return the number of bytes copied.
/// The trailing `strncpy_`, `sub_4E4FC0` call and `word_8264DA = 1` side
/// effects are not modelled; status: partial.
pub fn sub_44f370_seed_system(buffer: &mut [u8; 132]) -> usize {
    const SYSTEM: &[u8] = b"System";
    let mut src = 0usize;
    let mut dst = 0usize;
    loop {
        let first = *SYSTEM.get(src).unwrap_or(&0);
        buffer[dst] = first;
        if first == 0 {
            break;
        }
        let second = *SYSTEM.get(src + 1).unwrap_or(&0);
        src += 2;
        buffer[dst + 1] = second;
        dst += 2;
        if second == 0 {
            break;
        }
    }
    buffer[130] = 0;
    SYSTEM.len()
}

/// `sub_44F500` (register-visible slice): the decompiler lost `v0`, but the
/// sequence is clear: call the sample routine with argument 1, call it again
/// with the second argument, then store the two returned dwords as a pair.
/// Status: partial (the uninitialised-call placeholder has no retail value).
pub fn sub_44f500_pair(second_arg: i32, mut call: impl FnMut(i32) -> i32) -> (i32, i32, i32) {
    let _first = call(1);
    let result = call(second_arg);
    (result, 0, 0)
}

/// `sub_47A840`: the four `sub_537820` colour tuples and three line widths.
/// Status: verified for the constants; the register-only first arguments of
/// the final three `sub_536A10` calls are not present in the decompilation.
pub fn sub_47a840_constants() -> ([[i32; 4]; 4], [i32; 3]) {
    (
        [
            [
                -1_072_559_305,
                -1_072_361_156,
                -1_072_757_454,
                -1_072_559_305,
            ],
            [-16_231_995, -16_231_995, -16_115_110, -16_115_110],
            [-16_115_110, -16_115_110, -16_231_995, -16_231_995],
            [-16_231_995, -16_231_995, -16_231_995, -16_231_995],
        ],
        [198, 192, 198],
    )
}

/// `sub_42A170`: rival search plus flag promotion.
///
/// The target is `rival_key + 1 == leader_key`. When `flags_7c4d30 & 0x40`
/// is set, `mode_7c4bf4 != 3`, `selection_7c4bec <= 1`, the matched racer's
/// `+504` bit 2 is clear and its status is not one of `{1, 4, 18, 31}`, then
/// `+1449` bit 0 and `+2572` low nibble are set and the matched index is
/// returned. Otherwise returns `-1`. Status: verified for this numeric core.
#[allow(clippy::too_many_arguments)]
pub fn sub_42a170_rival(
    leader_key: i32,
    rival_keys: &[i32],
    rival_flags504: &[u8],
    rival_status: &[i32],
    flags_7c4d30: u32,
    mode_7c4bf4: i32,
    selection_7c4bec: i32,
    rival_flags1449: &mut [u8],
    rival_flags2572: &mut [u8],
) -> i32 {
    let mut matched: Option<usize> = None;
    for (i, key) in rival_keys.iter().enumerate() {
        if leader_key.wrapping_sub(1) == *key {
            matched = Some(i);
        }
    }
    let Some(i) = matched else {
        return -1;
    };
    let gate = flags_7c4d30 & 0x40 != 0 && mode_7c4bf4 != 3 && selection_7c4bec <= 1;
    if !gate {
        return -1;
    }
    if rival_flags504[i] & 4 != 0 {
        return -1;
    }
    if matches!(rival_status[i], 1 | 4 | 18 | 31) {
        return -1;
    }
    rival_flags1449[i] |= 1;
    rival_flags2572[i] |= 0x0F;
    i as i32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212FrameEvent {
    Selected(usize),
    Pre(usize),
    Update(usize),
    Extra(usize),
    Multiplayer,
}

/// `sub_44EFE0`: choose the active racer, copy the two lookup arrays and
/// run the per-racer update callbacks.
///
/// `dword_7C4BEC == 1` selects index 0, otherwise the active-slot index. A
/// nonzero `racer492` for that racer adds `Pre(0)`. All `count` entries are
/// copied into both tables and then updated; `dword_7C4BF4 != 4` adds one
/// `Extra(j)` call. With mode 4 and a two-player count of at least 2 the
/// multiplayer update is requested instead of the loop result.
/// Status: partial (callbacks are logged as events, no engine state).
pub fn sub_44efe0_frame(
    mode_one: bool,
    active_slot: usize,
    racers: &[i32],
    racer492: i32,
    mode_4: i32,
    two_player_count: i32,
    events: &mut Vec<Batch212FrameEvent>,
) -> i32 {
    let selected = if mode_one { 0 } else { active_slot };
    let count = racers.len();
    events.push(Batch212FrameEvent::Selected(
        selected.min(count.saturating_sub(1)),
    ));
    if racer492 != 0 {
        events.push(Batch212FrameEvent::Pre(0));
    }
    for j in 0..count {
        events.push(Batch212FrameEvent::Update(j));
        if mode_4 != 4 {
            events.push(Batch212FrameEvent::Extra(j));
        }
    }
    if mode_4 == 4 && two_player_count >= 2 {
        events.push(Batch212FrameEvent::Multiplayer);
        return -1;
    }
    count as i32
}

/// `sub_46F7A0`: formatted car label/window colour of the HUD row.
///
/// The label is `prefix + number` zero-padded to `4 - prefix.len()` columns;
/// the colour is `(255 << 24) | 0xFFFFFF` normally, or `(64 << 24) | 0xFFFFFF`
/// when byte `+11` bit 3 is set. The y coordinate is the arithmetic shift of
/// the dword at `+10` by 16. Returns `None` when the pointer at `+88` is zero.
/// Status: partial (second label, glyph measurement and text drawing skipped).
pub fn sub_46f7a0_label(
    enabled: bool,
    narrow_color: bool,
    field10: i32,
    prefix: &str,
    number: i32,
) -> Option<(String, u32, i32)> {
    if !enabled {
        return None;
    }
    let channel = if narrow_color { 64u32 } else { 255u32 };
    let color = (channel << 24) | 0x00FF_FFFF;
    let width = 4usize.saturating_sub(prefix.len());
    let label = format!("{prefix}{number:0width$}");
    Some((label, color, field10 >> 16))
}

/// `sub_44B500` (selector branch): choose the `v16` table selector.
///
/// If the word at `+420` is nonzero or the per-racer dword at
/// `+80*index + 808` is zero, use the dword at `+472`; otherwise read the
/// byte at `+8` of the pointer at `+80*index + 812` and mask with `0x1F`.
/// Status: partial (the table lookup/float branch is not modelled).
pub fn sub_44b500_selector(
    word420: u16,
    per_racer_ptr_zero: bool,
    dword472: i32,
    indexed_flags_byte: u8,
) -> i32 {
    if word420 != 0 || per_racer_ptr_zero {
        dword472
    } else {
        (indexed_flags_byte & 0x1F) as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212UiCall {
    Start(i32),
    Setup(i32),
    Colors,
    Transform(i32),
    State(i32, i32),
    Draw(i32),
    Finish(i32),
}

/// `sub_47B920`: sequence of HUD row setup calls gated by `sub_47A2D0`.
///
/// When the initial call returns zero it is returned unchanged. Otherwise the
/// sequence is: `47BF30`, `47B850`, `47A840`, `47A9C0`, optional `(6,1)`,
/// `47AE70`, optional `(6,0)`, `47B040`, `47AD00`, `47AA90`, then returns 0.
/// The GL state calls `(6,1)/(6,0)` occur only when `dword_8287C0 & 1` is set.
pub fn sub_47b920_ui(
    initial: i32,
    state_bit: bool,
    arg_a: i32,
    arg_b: i32,
) -> (i32, Vec<Batch212UiCall>) {
    let mut events = Vec::new();
    if initial == 0 {
        return (initial, events);
    }
    events.push(Batch212UiCall::Start(1));
    events.push(Batch212UiCall::Setup(2));
    events.push(Batch212UiCall::Colors);
    events.push(Batch212UiCall::Transform(arg_a));
    if state_bit {
        events.push(Batch212UiCall::State(6, 1));
    }
    events.push(Batch212UiCall::Draw(3));
    if state_bit {
        events.push(Batch212UiCall::State(6, 0));
    }
    events.push(Batch212UiCall::Draw(4));
    events.push(Batch212UiCall::Draw(5));
    events.push(Batch212UiCall::Finish(arg_b));
    (0, events)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212HudInitEvent {
    QueryMain,
    QueryRows,
    ApplyRows,
    Audio,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch212HudInit {
    pub callbacks: [i32; 4],
    pub option_bits: [usize; 3],
    pub widget_event: i32,
}

/// `sub_463570`: overwrite four HUD callbacks and enable three option bits.
///
/// With `dword_676170 != 0` the four main/row queries run first. The callback
/// slots at `+84`, `+17`, `+18`, `+19` always become
/// `4637A0/463B80/463BB0/463C10`; the three option bytes at `+8` set bit 0
/// (`0x2270`, `0x228C`, `0x22C4`). The new `"00"` widget gets event callback
/// `463530` at `+268`.
pub fn sub_463570_init(has_mode: bool, events: &mut Vec<Batch212HudInitEvent>) -> Batch212HudInit {
    if has_mode {
        events.push(Batch212HudInitEvent::QueryMain);
        events.push(Batch212HudInitEvent::QueryRows);
        events.push(Batch212HudInitEvent::ApplyRows);
        events.push(Batch212HudInitEvent::Audio);
    }
    Batch212HudInit {
        callbacks: [0x4637A0, 0x463B80, 0x463BB0, 0x463C10],
        option_bits: [0x2270, 0x228C, 0x22C4],
        widget_event: 0x463530,
    }
}

/// `sub_444420` (flag-mask core): racer registration bits.
///
/// `v18` is the dword at `*(a1[134] + 28)`. Bit 0 sets `+504` bit 2, and bit 3
/// adds bit 5 or else bit 0. Bit 1 adds bits 1, 2 and 3. Bit 2 adds bits 1
/// and 4. Bit 3 without bit 0 adds bits 1 and 5. A matching id in mode 2 adds
/// bit 7. Status: partial (table cursor arithmetic not modelled).
pub fn sub_444420_registration_flags(v18: i32, mode: i32, same_id: bool) -> u8 {
    let mut flags = 0u8;
    if v18 & 1 != 0 {
        flags |= 0x04;
        flags |= if v18 & 8 != 0 { 0x20 } else { 0x01 };
    }
    if v18 & 2 != 0 {
        flags |= 0x0B;
    }
    if v18 & 4 != 0 {
        flags |= 0x12;
    }
    if v18 & 8 != 0 && v18 & 1 == 0 {
        flags |= 0x22;
    }
    if same_id && mode == 2 {
        flags |= 0x80;
    }
    flags
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Batch212FrameInitEvent {
    Step,
    Poll,
    Hook,
    StartRace,
}

/// `sub_42E4A0`: 128-step frame reset/pump.
///
/// The original calls `sub_54A5F0`, `sub_420470`, `sub_54AFF0`, then resets
/// from the lost `v3` cursor up to 127 (each iteration calling `54A5F0`).
/// A nonzero `byte_5CF094` calls `sub_42E750`; mode 3 returns
/// `sub_41F4C0(100, dword_7C3CF0)`.
/// Status: partial (lost register inputs; cursor must be supplied).
pub fn sub_42e4a0_frame(
    cursor_start: i32,
    poll_result: i32,
    toggle: bool,
    mode3: bool,
    events: &mut Vec<Batch212FrameInitEvent>,
) -> i32 {
    events.push(Batch212FrameInitEvent::Step);
    events.push(Batch212FrameInitEvent::Poll);
    let mut result = poll_result;
    let mut cursor = cursor_start.max(0);
    while cursor < 128 {
        events.push(Batch212FrameInitEvent::Step);
        result = cursor;
        cursor += 1;
    }
    if toggle {
        events.push(Batch212FrameInitEvent::Hook);
        result = 1;
    }
    if mode3 {
        events.push(Batch212FrameInitEvent::StartRace);
        return 100;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch212_sub_433950_shading_and_visibility() {
        let mut vertices = [
            Batch212ShadeVertex {
                depth: 0.5,
                flags: 0,
                color: [1, 2, 3],
            },
            Batch212ShadeVertex {
                depth: 0.75,
                flags: 0,
                color: [5, 6, 7],
            },
            Batch212ShadeVertex {
                depth: 1.0,
                flags: 0,
                color: [10, 20, 30],
            },
            Batch212ShadeVertex {
                depth: 0.25,
                flags: 0,
                color: [0, 0, 0],
            },
        ];
        let refs = [
            Batch212ShadeRef {
                vertex: 0,
                word4: 0,
                word6: 0,
                primary: [100, 200, 50],
                secondary: [10, 10, 10],
            },
            Batch212ShadeRef {
                vertex: 1,
                word4: 0,
                word6: 0,
                primary: [7, 8, 9],
                secondary: [90, 0, 0],
            },
            Batch212ShadeRef {
                vertex: 2,
                word4: 0,
                word6: 0,
                primary: [0, 0, 0],
                secondary: [0, 40, 80],
            },
            Batch212ShadeRef {
                vertex: 3,
                word4: 0,
                word6: 0,
                primary: [1, 1, 1],
                secondary: [2, 2, 2],
            },
        ];
        assert_eq!(
            sub_433950_shade(&mut vertices, &refs, &[[0, 1, 2, 3]], 1.0),
            1
        );
        assert_eq!(vertices[0].color, [100, 200, 50]);
        assert_eq!(vertices[1].color, [90, 8, 9]);
        assert_eq!(vertices[2].color, [10, 40, 80]);
        assert_eq!(vertices[3].color, [2, 2, 2]);
        vertices[0].depth = 2.0;
        assert_eq!(
            sub_433950_shade(&mut vertices, &refs, &[[0, 1, 2, 3]], 1.0),
            0
        );
        vertices[0].depth = 0.5;
        for vertex in &mut vertices {
            vertex.flags = 9;
        }
        assert_eq!(
            sub_433950_shade(&mut vertices, &refs, &[[0, 1, 2, 3]], 1.0),
            0
        );
        vertices[0].flags = 8;
        for vertex in vertices.iter_mut().skip(1) {
            vertex.flags = 1;
        }
        assert_eq!(
            sub_433950_shade(&mut vertices, &refs, &[[0, 1, 2, 3]], 1.0),
            1
        );
    }

    #[test]
    fn batch212_sub_47aa90_cursor_positions_and_colors() {
        let state = Batch212CursorState {
            flags11: 0,
            word10: 0x0010_0000,
            word156: 0x0030_0000,
            word164: 0x0020_0000,
            kind172: 2,
        };
        assert_eq!(
            sub_47aa90_cursor(&state),
            vec![
                Batch212CursorEvent::Scroll(48),
                Batch212CursorEvent::Scroll(48),
                Batch212CursorEvent::Color(-1),
                Batch212CursorEvent::Scroll(64),
                Batch212CursorEvent::Scroll(64),
                Batch212CursorEvent::Color(-13_305_387),
            ]
        );
        let hidden = Batch212CursorState {
            flags11: 0x20,
            word10: -0x0010_0000,
            word156: 0x0030_0000,
            word164: 0x0020_0000,
            kind172: 1,
        };
        assert_eq!(
            sub_47aa90_cursor(&hidden),
            vec![
                Batch212CursorEvent::Scroll(32),
                Batch212CursorEvent::Scroll(32),
                Batch212CursorEvent::Color(-1)
            ]
        );
    }

    #[test]
    fn batch212_sub_47ae70_rect_formulas() {
        let panel = Batch212Panel {
            field10: 0x0010_0000,
            field12: 0x0001_0000,
            field130: 0x0002_0000,
            field132: 0x0020_0000,
            field134: 0x0040_0000,
            field136: 0x0003_0000,
        };
        let rects = sub_47ae70_rects(&panel, 0x0012_3456);
        assert_eq!(
            rects[0],
            Batch212FrameRect {
                x: 83,
                y: 9,
                fill: -16_777_216,
                edge_a: -16_777_216,
                edge_b: -16_777_216
            }
        );
        assert_eq!(rects[1].x, 80);
        assert_eq!(rects[1].y, 7);
        assert_eq!(rects[1].fill, 0xAF12_3456u32 as i32);
        assert_eq!(
            (rects[1].edge_a, rects[1].edge_b),
            (-1_342_177_281, -1_358_954_496)
        );
        assert_eq!(
            rects[2],
            Batch212FrameRect {
                x: 80,
                y: 6,
                fill: 0xFF12_3456u32 as i32,
                edge_a: -1,
                edge_b: -16_777_216
            }
        );
    }

    #[test]
    fn batch212_sub_44b0f0_strength_modes() {
        let mut state = Batch212StrengthState {
            s0: 1,
            s1: 3,
            s2: 0,
            s3: 0,
            f0: 1.0,
            f1: 3.0,
            f2: 0.0,
            f3: 0.0,
            active_a: false,
            active_b: false,
        };
        let draws = sub_44b0f0_strength(&mut state);
        assert_eq!(draws.len(), 1);
        assert_eq!(
            draws[0],
            Batch212BarDraw {
                mode: 2,
                group: 6,
                channel: 8,
                strength: 1,
                value: 20.0,
                aux: 0
            }
        );
        assert!(state.active_a);
        state.s0 = 0;
        state.s1 = 0;
        state.s2 = 5;
        state.f2 = 0.25;
        let draws = sub_44b0f0_strength(&mut state);
        assert_eq!(draws.len(), 2);
        assert_eq!(
            draws[0],
            Batch212BarDraw {
                mode: 3,
                group: 6,
                channel: 8,
                strength: 0,
                value: 0.0,
                aux: 0
            }
        );
        assert_eq!(
            draws[1],
            Batch212BarDraw {
                mode: 4,
                group: 6,
                channel: 10,
                strength: 5,
                value: 2.5,
                aux: 0
            }
        );
        state.s2 = 5;
        state.s3 = 7;
        state.f2 = 1.0;
        state.f3 = 3.0;
        let draws = sub_44b0f0_strength(&mut state);
        assert_eq!(
            draws,
            vec![Batch212BarDraw {
                mode: 2,
                group: 6,
                channel: 10,
                strength: 7,
                value: 20.0,
                aux: 0
            }]
        );
        state.s2 = 0;
        state.s3 = 0;
        let draws = sub_44b0f0_strength(&mut state);
        assert_eq!(
            draws,
            vec![Batch212BarDraw {
                mode: 5,
                group: 6,
                channel: 10,
                strength: 0,
                value: 0.0,
                aux: 0
            }]
        );
        assert!(!state.active_b);
    }

    #[test]
    fn batch212_sub_435a30_drain_and_clear() {
        let mut a1 = [10, 20, 30, 40, 50, 60];
        let mut a3 = [1, 0, 3, 0, 0, 5];
        let out = sub_435a30_drain(&mut a1, &mut a3, (0, 0));
        assert_eq!(out, [(1, 10), (0, 0), (3, 30), (0, 0), (0, 0), (5, 60)]);
        assert_eq!(a1, [0; 6]);
        assert_eq!(a3, [0; 6]);
    }

    #[test]
    fn batch212_sub_44faa0_repeat_timer() {
        let mut phase = 14;
        let mut scroll = 1;
        let mut steps = [10, 9, 8, 3].into_iter();
        let (count, colors) =
            sub_44faa0_update(true, &mut scroll, &mut phase, 20, &mut steps, true);
        assert_eq!(count, 2);
        assert_eq!(phase, 15);
        assert_eq!(colors, vec![-1]);
        let mut steps = [9, 8, 3].into_iter();
        let (count, colors) =
            sub_44faa0_update(true, &mut scroll, &mut phase, 20, &mut steps, true);
        assert_eq!(count, 1);
        assert_eq!(phase, 16);
        assert_eq!(colors, vec![-1]);
        phase = 29;
        let mut steps = [5, 4, 3].into_iter();
        let (count, colors) =
            sub_44faa0_update(true, &mut scroll, &mut phase, 20, &mut steps, true);
        assert_eq!(count, 0);
        assert_eq!(phase, 0);
        assert_eq!(colors, vec![-1, -1]);
        let (count, colors) = sub_44faa0_update(
            false,
            &mut scroll,
            &mut phase,
            20,
            &mut core::iter::empty(),
            false,
        );
        assert_eq!(count, 0);
        assert!(colors.is_empty());
    }

    #[test]
    fn batch212_sub_430130_effect_teardown() {
        let mut entries = [[-1, -1]; 16];
        entries[0] = [5, -1];
        entries[1] = [-1, 9];
        entries[2] = [7, 8];
        let mut slots = [
            Batch212EffectSlot {
                effect: Some(Batch212Effect { kind4: 3, entries }),
                aux: [1, 2, 3],
            },
            Batch212EffectSlot {
                effect: Some(Batch212Effect { kind4: 4, entries }),
                aux: [4, 5, 6],
            },
        ];
        let mut events = Vec::new();
        assert_eq!(sub_430130_clear(0, &mut slots, 1, &mut events), 0);
        assert_eq!(
            events,
            vec![
                Batch212ClearEvent::FreeFirst(5),
                Batch212ClearEvent::FreeFirst(7),
                Batch212ClearEvent::FreeSecond(8)
            ]
        );
        assert!(slots[0].effect.is_none());
        let mut events = Vec::new();
        assert_eq!(sub_430130_clear(1, &mut slots, 1, &mut events), 1);
        assert_eq!(
            events,
            vec![
                Batch212ClearEvent::FreeFirst(5),
                Batch212ClearEvent::FreeFirst(7),
                Batch212ClearEvent::FreeSecond(8),
                Batch212ClearEvent::FreeMode,
                Batch212ClearEvent::FreeAux,
                Batch212ClearEvent::FreeAux,
                Batch212ClearEvent::FreeAux
            ]
        );
        let mut events = Vec::new();
        assert_eq!(sub_430130_clear(0, &mut slots, 1, &mut events), 0);
        assert!(events.is_empty());
    }

    #[test]
    fn batch212_sub_41cdc0_piece_rows() {
        let present = [true; 14];
        assert_eq!(sub_41cdc0_rows(&present, 2, 3), "OOOOSPP PPPSOOO");
        assert_eq!(sub_41cdc0_rows(&[false; 14], 2, 3), "------- -------");
    }

    #[test]
    fn batch212_sub_437ed0_impact_cache() {
        let mut cache = [-1i8, 0, 0];
        let mut emits = Vec::new();
        let probes = std::cell::RefCell::new(Vec::new());
        let mut probe = |arg: i32| -> u8 {
            probes.borrow_mut().push(arg);
            7
        };
        assert_eq!(
            sub_437ed0_impact(2, 0, 5.0, 6.0, &mut cache, &mut probe, 0x1234, &mut emits),
            -1
        );
        assert_eq!(*probes.borrow(), vec![2]);
        assert_eq!(cache, [7, 0x12, 0]);
        assert_eq!(emits, vec![0x34]);
        assert_eq!(
            sub_437ed0_impact(2, 0, 5.0, 6.0, &mut cache, &mut probe, 0x1234, &mut emits),
            0
        );
        let mut fresh = [-1i8, 0, 0];
        let probes = std::cell::RefCell::new(Vec::new());
        let mut probe = |arg: i32| -> u8 {
            probes.borrow_mut().push(arg);
            200
        };
        assert_eq!(
            sub_437ed0_impact(2, 2, 0.0, 0.0, &mut fresh, &mut probe, 1, &mut emits),
            -1
        );
        assert_eq!(*probes.borrow(), vec![2]);
        assert_eq!(fresh[0], -2);
        let mut far = [-1i8, 0, 0];
        let probes = std::cell::RefCell::new(Vec::new());
        let mut probe = |arg: i32| -> u8 {
            probes.borrow_mut().push(arg);
            9
        };
        assert_eq!(
            sub_437ed0_impact(2, 0, 12.0, 13.0, &mut far, &mut probe, 0xA100, &mut emits),
            -1
        );
        assert_eq!(*probes.borrow(), vec![3]);
        assert_eq!(far, [9, -95, 0]);
        assert_eq!(
            sub_437ed0_impact(3, 0, 0.0, 0.0, &mut far, &mut probe, 0, &mut emits),
            2
        );
        assert_eq!(
            sub_437ed0_impact(1, 0, 0.0, 0.0, &mut far, &mut probe, 0, &mut emits),
            1
        );
    }

    #[test]
    fn batch212_sub_432070_alloc() {
        let allocs = std::cell::RefCell::new(Vec::new());
        let frees = std::cell::Cell::new(0);
        let mut alloc = |n: usize| -> Option<Vec<u8>> {
            allocs.borrow_mut().push(n);
            Some(vec![0u8; n])
        };
        let mut fill = |block: &mut Vec<u8>| {
            block[31] = 7;
            true
        };
        let mut free = || frees.set(frees.get() + 1);
        assert_eq!(
            sub_432070_alloc(12, 20, &mut alloc, &mut fill, &mut free),
            Some(32)
        );
        assert_eq!(*allocs.borrow(), vec![32]);
        assert_eq!(frees.get(), 0);
        let mut fill_fail = |_block: &mut Vec<u8>| false;
        assert_eq!(
            sub_432070_alloc(12, 20, &mut alloc, &mut fill_fail, &mut free),
            None
        );
        assert_eq!(*allocs.borrow(), vec![32, 32]);
        assert_eq!(frees.get(), 1);
        let mut alloc_fail = |_n: usize| -> Option<Vec<u8>> { None };
        assert_eq!(
            sub_432070_alloc(12, 20, &mut alloc_fail, &mut fill, &mut free),
            None
        );
        assert_eq!(frees.get(), 1);
    }

    #[test]
    fn batch212_sub_47bfa0_widget_constants() {
        let widget = sub_47bfa0_widget([1, 2, 3, 4, 5, 6], [40, 50]);
        assert_eq!((widget.width88, widget.height90), (163, 187));
        assert_eq!(
            (widget.w132, widget.w134, widget.w136, widget.w138),
            (22, 40, 100, 100)
        );
        assert_eq!(
            (widget.w140, widget.w142, widget.w144, widget.w146),
            (22, 15, 15, 100)
        );
        assert_eq!(
            (widget.w148, widget.w150, widget.w152, widget.w154),
            (107, 115, 40, 15)
        );
        assert_eq!(
            (widget.w156, widget.w158, widget.w164, widget.w166),
            (162, 15, 138, 15)
        );
        assert_eq!(
            (
                widget.d96,
                widget.d100,
                widget.d104,
                widget.d108,
                widget.d128
            ),
            (127, 223, 79, 127, 0)
        );
        assert_eq!(widget.glyphs, [1, 2, 3, 4, 5, 6]);
        assert_eq!(
            (widget.text0, widget.text1, widget.line0, widget.line1),
            (55, 65, 18, 18)
        );
        assert_eq!(
            (widget.kind172, widget.kind174, widget.flags8),
            (0, 0, 0x80)
        );
    }

    #[test]
    fn batch212_sub_465b90_state_machine() {
        let mut state = 1;
        let mut events = Vec::new();
        assert_eq!(
            sub_465b90_step(&mut state, true, 2, 1, 0, false, &mut events),
            0
        );
        assert_eq!(state, 2);
        assert_eq!(
            events,
            vec![
                Batch212MenuEvent::Arg(27, 0),
                Batch212MenuEvent::Arg(32, 0),
                Batch212MenuEvent::Arg(29, 0),
                Batch212MenuEvent::Refresh
            ]
        );
        events.clear();
        sub_465b90_step(&mut state, true, 2, 0, 0, false, &mut events);
        assert_eq!(state, 2);
        sub_465b90_step(&mut state, true, 2, 0, 0, true, &mut events);
        assert_eq!(state, 3);
        sub_465b90_step(&mut state, true, 2, 0, 0, false, &mut events);
        assert_eq!(state, 0);
        state = 1;
        events.clear();
        sub_465b90_step(&mut state, false, 2, 0, 0, false, &mut events);
        assert_eq!(state, 0);
        assert_eq!(events, vec![Batch212MenuEvent::Refresh]);
        state = 1;
        events.clear();
        sub_465b90_step(&mut state, true, 3, 0, 0, false, &mut events);
        assert_eq!(events, vec![Batch212MenuEvent::Refresh]);
    }

    #[test]
    fn batch212_sub_4761b0_init() {
        let mut events = Vec::new();
        assert_eq!(sub_4761b0_init(true, 2, 77, &mut events), 0);
        assert_eq!(events.len(), 11);
        assert_eq!(events[0], Batch212InitEvent::ClearBit(0));
        assert!(events.contains(&Batch212InitEvent::QueryMain));
        assert!(events.contains(&Batch212InitEvent::Preset(77)));
        assert_eq!(
            *events.last().unwrap_or(&Batch212InitEvent::Finish),
            Batch212InitEvent::Finish
        );
        let mut events = Vec::new();
        sub_4761b0_init(false, 2, 77, &mut events);
        assert_eq!(events.len(), 5);
        assert!(!events.contains(&Batch212InitEvent::Preset(77)));
        let mut events = Vec::new();
        sub_4761b0_init(true, 3, 77, &mut events);
        assert!(events.contains(&Batch212InitEvent::Lookup(3)));
        assert!(!events.contains(&Batch212InitEvent::Preset(77)));
    }

    #[test]
    fn batch212_sub_464a10_car_ui() {
        let mut ui = Batch212CarUi::default();
        let out = sub_464a10_car_ui(false, false, 100.0, 99.0, false, &mut ui);
        assert_eq!(
            out,
            Batch212CarUi {
                change_enabled: false,
                select_enabled: false,
                buy_enabled: true,
                credit_visible: true
            }
        );
        let out = sub_464a10_car_ui(true, false, 100.0, 100.0, true, &mut ui);
        assert_eq!(
            out,
            Batch212CarUi {
                change_enabled: true,
                select_enabled: true,
                buy_enabled: false,
                credit_visible: false
            }
        );
        let out = sub_464a10_car_ui(false, true, 10.0, 12.0, false, &mut ui);
        assert!(out.change_enabled && out.select_enabled && !out.buy_enabled && out.credit_visible);
    }

    #[test]
    fn batch212_sub_462500_arena() {
        let mut slots = [
            Batch212ArenaSlot {
                flags8: 0x01,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0x02,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0x04,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0x10,
                flags11: 0,
            },
        ];
        assert_eq!(sub_462500_arena(3, &mut slots), 3);
        assert_eq!(slots.map(|s| s.flags8), [0x81, 0x82, 0x84, 0x10]);
        assert_eq!(slots[3].flags11, 0x08);
        let mut slots = [
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0x08,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0x08,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
        ];
        assert_eq!(sub_462500_arena(1, &mut slots), 1);
        assert_eq!(slots[0].flags8, 0x80);
        assert_eq!(slots[1].flags8, 0x00);
        assert_eq!(slots[0].flags11, 0x08);
        let mut slots = [
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
            Batch212ArenaSlot {
                flags8: 0,
                flags11: 0,
            },
        ];
        sub_462500_arena(-1, &mut slots);
        assert_eq!(slots.map(|s| s.flags8), [0x80; 4]);
    }

    #[test]
    fn batch212_sub_4651a0_rows() {
        let (words, masks) = sub_4651a0_rows(4, 2);
        assert_eq!(words, vec![0, 698, 699, 700, 0]);
        assert_eq!(masks, vec![false, true, true, false, false]);
        let (_, masks) = sub_4651a0_rows(4, -1);
        assert_eq!(masks, vec![false, false, false, false, false]);
    }

    #[test]
    fn batch212_sub_47ec30_photo() {
        let (state, menu) = sub_47ec30_photo(true, 321, true, true, 0xFF);
        assert_eq!(
            (state.d830, state.d834, state.d838, state.d8),
            (0, 0, 0, 200)
        );
        assert_eq!(
            (state.word828, state.word824_hi, state.word824_lo),
            (1, 1, 321)
        );
        assert_eq!((state.c8, state.cc, state.c4), (200, 0, 0));
        assert_eq!(menu.flags8, 0x7E);
        assert_eq!(menu.pause_cb, Some(1));
        let (state, menu) = sub_47ec30_photo(false, 5, false, false, 0x01);
        assert_eq!((state.c8, state.cc, state.c4), (0, 0, 0));
        assert_eq!(menu.flags8, 0x01);
        assert_eq!(menu.pause_cb, None);
    }

    #[test]
    fn batch212_sub_473a00_and_473ac0_names() {
        let mut buffer = String::new();
        let mut retry = || -> Option<String> { Some("retry".into()) };
        assert_eq!(
            sub_473a00_resolve(false, Some("traffic"), Some("alt"), &mut retry, &mut buffer),
            Some(())
        );
        assert_eq!(buffer, "alt");
        buffer.push('x');
        assert_eq!(
            sub_473a00_resolve(false, Some("route"), None, &mut retry, &mut buffer),
            Some(())
        );
        assert_eq!(buffer, "altxroute");
        let called = std::cell::Cell::new(false);
        let mut retry = || -> Option<String> {
            called.set(true);
            Some("fb".into())
        };
        assert_eq!(
            sub_473a00_resolve(true, None, None, &mut retry, &mut buffer),
            None
        );
        assert!(!called.get());
        assert_eq!(
            sub_473a00_resolve(false, None, None, &mut retry, &mut buffer),
            Some(())
        );
        assert!(called.get());
        assert_eq!(buffer, "altxroutefb");

        let mut buffer = String::new();
        let mut retry = || -> Option<String> { None };
        assert!(sub_473ac0_resolve(
            false,
            Some("Traffic"),
            Some("alt2"),
            &mut retry,
            &mut buffer
        ));
        assert_eq!(buffer, "alt2");
        assert!(!sub_473ac0_resolve(
            true,
            None,
            None,
            &mut retry,
            &mut buffer
        ));
        assert!(!sub_473ac0_resolve(
            false,
            None,
            None,
            &mut retry,
            &mut buffer
        ));
        let mut retry = || -> Option<String> { Some("fb".into()) };
        assert!(sub_473ac0_resolve(
            false,
            None,
            None,
            &mut retry,
            &mut buffer
        ));
        assert_eq!(buffer, "alt2fb");
    }

    #[test]
    fn batch212_sub_4549c0_batch() {
        let mut vertices = [
            Batch212TriVertex {
                alpha: 0.0,
                field12: 0.0,
                signed_flag15: 0,
                opacity20: 0,
            },
            Batch212TriVertex {
                alpha: 0.0,
                field12: 0.5,
                signed_flag15: 0,
                opacity20: 0,
            },
            Batch212TriVertex {
                alpha: 0.0,
                field12: 2.0,
                signed_flag15: 0,
                opacity20: 0,
            },
            Batch212TriVertex {
                alpha: 0.0,
                field12: 0.25,
                signed_flag15: -1,
                opacity20: 0,
            },
        ];
        let triangles = [[0, 1, 2], [2, 3, 0]];
        let mut translucent = Vec::new();
        let result = sub_4549c0_batch(&mut vertices, &triangles, |i| translucent.push(i), || 7);
        assert_eq!(result, 7);
        assert!(translucent.is_empty());
        assert_eq!(vertices[0].alpha, 1.0);
        assert_eq!(vertices[1].alpha, 0.625);
        assert_eq!(vertices[2].alpha, 0.25);
        assert_eq!(vertices[3].alpha, 0.25);

        let mut vertices = [
            Batch212TriVertex {
                alpha: 3.0,
                field12: 0.0,
                signed_flag15: 0,
                opacity20: 1,
            },
            Batch212TriVertex {
                alpha: 4.0,
                field12: 0.0,
                signed_flag15: 0,
                opacity20: 0,
            },
            Batch212TriVertex {
                alpha: 5.0,
                field12: 0.0,
                signed_flag15: 0,
                opacity20: 0,
            },
        ];
        let triangles = [[0, 1, 2]];
        let mut translucent = Vec::new();
        assert_eq!(
            sub_4549c0_batch(&mut vertices, &triangles, |i| translucent.push(i), || 0),
            1
        );
        assert_eq!(translucent, vec![1]);
        assert_eq!(
            (vertices[0].alpha, vertices[1].alpha, vertices[2].alpha),
            (3.0, 4.0, 5.0)
        );

        let mut vertices = [Batch212TriVertex {
            alpha: 0.0,
            field12: 0.0,
            signed_flag15: 0,
            opacity20: 1,
        }; 3];
        assert_eq!(sub_4549c0_batch(&mut vertices, &triangles, |_| {}, || 0), 1);
    }

    #[test]
    fn batch212_sub_455870_blend() {
        assert_eq!(
            batch212_blend_scaled_depth(4.0f32.to_bits()),
            0.8125f32.to_bits()
        );
        assert_eq!(
            batch212_blend_scaled_depth(2.0f32.to_bits()),
            0.625f32.to_bits()
        );
        assert_eq!(
            batch212_blend_scaled_depth(0.0f32.to_bits()),
            0.25f32.to_bits()
        );
        assert_eq!(
            batch212_blend_scaled_depth(0.5f32.to_bits()),
            0.25f32.to_bits()
        );

        let mut v1 = [0u32; 8];
        let mut v2 = [0u32; 8];
        let mut v3 = [0u32; 8];
        v1[2] = 4.0f32.to_bits();
        v2[2] = 2.0f32.to_bits();
        v3[2] = 0.0f32.to_bits();
        v1[5] = 1;
        v2[5] = 1;
        v3[5] = 1;
        let mut partial = 0;
        let mut opaque = 0;
        let result = sub_455870_blend(&mut v1, &mut v2, &mut v3, || partial += 1, || opaque += 1);
        assert_eq!(result, 0x0101);
        assert_eq!((partial, opaque), (0, 0));

        v2[5] = 0;
        v3[5] = 0;
        v1[5] = 1;
        let result = sub_455870_blend(&mut v1, &mut v2, &mut v3, || partial += 1, || opaque += 1);
        assert_eq!(result, 0);
        assert_eq!((partial, opaque), (1, 0));

        v1[5] = 0;
        let result = sub_455870_blend(&mut v1, &mut v2, &mut v3, || partial += 1, || opaque += 1);
        assert_eq!(partial, 1);
        assert_eq!(opaque, 1);
        assert_eq!(v1[2], 4.0f32.to_bits());
        assert_eq!(v2[2], 2.0f32.to_bits());
        assert_eq!(v3[2], 0.0f32.to_bits());
        assert_eq!((v1[5], v2[5], v3[5]), (0, 0, 0));
        assert_eq!(result, 0);

        v1[5] = 0;
        v1[2] = 4.0f32.to_bits();
        v1[0] = 0x7FC0_0000;
        let result = sub_455870_blend(&mut v1, &mut v2, &mut v3, || partial += 1, || opaque += 1);
        assert_eq!(opaque, 1);
        assert_eq!(result, 0);
        assert_eq!(v1[2], 4.0f32.to_bits());
    }

    #[test]
    fn batch212_sub_47c4f0_sound() {
        let init = sub_47c4f0_init(0, 5, 9, 9);
        assert_eq!(init.setup_args, vec![20, 20, 8, 12]);
        assert_eq!(init.handles, 12);
        assert_eq!((init.mode, init.d40), (1, 5));
        assert!(!init.zero_a && !init.zero_b && init.registered);
        let init = sub_47c4f0_init(1, 0, 0, 0);
        assert_eq!((init.mode, init.d40), (1, 1));
        let init = sub_47c4f0_init(2, 0, 5, 7);
        assert_eq!((init.mode, init.d40), (0, 0));
        assert!(init.zero_a && init.zero_b);
        let init = sub_47c4f0_init(3, 5, 9, 9);
        assert_eq!((init.mode, init.d40), (9, 9));
        let init = sub_47c4f0_init(2, 1, 0, 0);
        assert_eq!((init.mode, init.d40), (1, 1));
    }

    #[test]
    fn batch212_sub_41f900_modes() {
        let mut state = Batch212SoundModeState {
            aebf4: 1,
            ..Default::default()
        };
        let mut committed = 0;
        let result = sub_41f900_update(&mut state, 0, 1, 22, || 11, || 5, || committed += 1, || 77);
        assert_eq!(result, 77);
        assert_eq!(committed, 1);
        assert_eq!(state.aec04, 1);
        assert_eq!(state.cea60, 0);
        assert_eq!(state.cea74, 0);
        assert!(state.cf098.iter().all(|&v| v == -1));
        assert_eq!((state.aebf4, state.aebf8), (1, 0));

        let mut state = Batch212SoundModeState {
            aebf4: 1,
            ..Default::default()
        };
        let result = sub_41f900_update(&mut state, 2, 0, 33, || 11, || -1, || {}, || 77);
        assert_eq!(result, -1);
        assert_eq!(state.aec04, 0);
        assert_eq!(state.cea74, 1);
        assert_eq!((state.aebf4, state.aebf8), (0, 0));
        assert_eq!(state.cf098.len(), 29);
    }

    #[test]
    fn batch212_sub_41da90_collision() {
        let track = [Batch212TrackNode::default(); 4];
        let below = f32::from_bits(1_099_893_938);
        assert!(!sub_41da90_collision(
            4,
            below,
            1.0,
            0.0,
            0,
            &track,
            || false,
            || 0,
            |_| 1.0,
            || false
        ));
        let gate = f32::from_bits(1_099_893_939);
        assert_eq!(gate, 17.881_2);
        let mut near_calls = 0;
        let expected_n = ((gate * 6.0f32) as f64 * (1.0f64 / 6.0)) as i32;
        assert!(!sub_41da90_collision(
            4,
            gate,
            1.0,
            0.0,
            0,
            &track,
            || false,
            || 0,
            |_| 1.0,
            || {
                near_calls += 1;
                false
            }
        ));
        assert_eq!(near_calls, expected_n);
        assert!(sub_41da90_collision(
            4,
            gate,
            1.0,
            0.0,
            0,
            &track,
            || false,
            || 0,
            |_| 0.25,
            || false
        ));
        assert!(sub_41da90_collision(
            4,
            gate,
            1.0,
            0.0,
            0,
            &track,
            || false,
            || 0,
            |_| 1.0,
            || true
        ));
        let mut speed_track = [Batch212TrackNode::default(); 4];
        speed_track[1] = Batch212TrackNode {
            f56: 1.0,
            f60: 1.0,
            i68: 1,
            i72: 1,
        };
        assert!(sub_41da90_collision(
            4,
            gate,
            1.0,
            1.0,
            1,
            &speed_track,
            || false,
            || 0,
            |_| 1.0,
            || false
        ));
        let mut wrap_track = [Batch212TrackNode::default(); 4];
        wrap_track[0] = Batch212TrackNode {
            i68: 1,
            i72: 0,
            ..Default::default()
        };
        wrap_track[1] = Batch212TrackNode {
            i68: 5,
            i72: 5,
            ..Default::default()
        };
        wrap_track[2] = Batch212TrackNode {
            i68: 5,
            i72: 5,
            ..Default::default()
        };
        wrap_track[3] = Batch212TrackNode {
            i68: 5,
            i72: 5,
            ..Default::default()
        };
        assert!(sub_41da90_collision(
            4,
            gate,
            1.0,
            0.0,
            1,
            &wrap_track,
            || false,
            || 0,
            |_| 1.0,
            || false
        ));
    }

    fn batch212_vehicle() -> Batch212Vehicle {
        Batch212Vehicle {
            valid: true,
            gate: 1,
            active_racer: true,
            mode_is_one: false,
            state: 3,
            steering: 0.24,
            spin: 2.0,
            base: [10.0, 20.0, 30.0],
            speed: [1.0, 0.0, 0.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn batch212_sub_43e3b0_vehicle() {
        let mut vehicle = batch212_vehicle();
        let outcome = sub_43e3b0_update(&mut vehicle, 1, || 0);
        assert_eq!(
            outcome,
            Batch212VehicleOutcome::Updated {
                position: [11.0, 20.0, 30.0],
                steering: 0.24f32 + 0.03125f32
            }
        );
        vehicle.steering = 0.25;
        assert!(
            matches!(sub_43e3b0_update(&mut vehicle, 1, || 0), Batch212VehicleOutcome::Updated { steering, .. } if steering == 0.25)
        );
        vehicle.state = 2;
        vehicle.steering = 0.0;
        assert!(
            matches!(sub_43e3b0_update(&mut vehicle, 1, || 0), Batch212VehicleOutcome::Updated { steering, .. } if steering == -0.03125)
        );
        vehicle.steering = -0.25;
        assert!(
            matches!(sub_43e3b0_update(&mut vehicle, 1, || 0), Batch212VehicleOutcome::Updated { steering, .. } if steering == -0.25)
        );
        vehicle.state = 1;
        assert_eq!(
            sub_43e3b0_update(&mut vehicle, 1, || 0),
            Batch212VehicleOutcome::Fallback
        );
        assert_eq!(
            sub_43e3b0_update(&mut vehicle, 1, || 1),
            Batch212VehicleOutcome::Updated {
                position: [11.0, 20.0, 30.0],
                steering: 0.5
            }
        );
        vehicle.basis = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        vehicle.speed = [1.0, 2.0, 3.0];
        assert_eq!(
            sub_43e3b0_update(&mut vehicle, 1, || 1),
            Batch212VehicleOutcome::Updated {
                position: [12.0, 26.0, 42.0],
                steering: 0.5
            }
        );
        vehicle.valid = false;
        assert_eq!(
            sub_43e3b0_update(&mut vehicle, 1, || 1),
            Batch212VehicleOutcome::Fallback
        );
    }

    #[test]
    fn batch212_sub_42cb70_scale() {
        assert_eq!(sub_42cb70_scale(655_360), 127);
        assert_eq!(sub_42cb70_scale(655_359), 126);
        assert_eq!(sub_42cb70_scale(327_680), 63);
        assert_eq!(sub_42cb70_scale(65_536), 12);
        assert_eq!(sub_42cb70_scale(0), 0);
        assert_eq!(sub_42cb70_scale(2 * 655_360), 127);
        assert_eq!(sub_42cb70_scale(-655_360), -127);
        assert_eq!(sub_42cb70_scale(-2 * 655_360), -254);
    }

    #[test]
    fn batch212_sub_44f370_system_literal() {
        let mut buffer = [0xAAu8; 132];
        assert_eq!(sub_44f370_seed_system(&mut buffer), 6);
        assert_eq!(&buffer[..7], b"System\0");
        assert_eq!(buffer[130], 0);
    }

    #[test]
    fn batch212_sub_44f500_pair() {
        let mut args = Vec::new();
        let mut call = |arg: i32| -> i32 {
            args.push(arg);
            if arg == 1 {
                10
            } else {
                20
            }
        };
        assert_eq!(sub_44f500_pair(7, &mut call), (20, 0, 0));
        assert_eq!(args, vec![1, 7]);
    }

    #[test]
    fn batch212_sub_47a840_constants() {
        let (colors, widths) = sub_47a840_constants();
        assert_eq!(
            colors[0],
            [
                -1_072_559_305,
                -1_072_361_156,
                -1_072_757_454,
                -1_072_559_305
            ]
        );
        assert_eq!(
            colors[1],
            [-16_231_995, -16_231_995, -16_115_110, -16_115_110]
        );
        assert_eq!(
            colors[2],
            [-16_115_110, -16_115_110, -16_231_995, -16_231_995]
        );
        assert_eq!(colors[3], [-16_231_995; 4]);
        assert_eq!(widths, [198, 192, 198]);
    }

    #[test]
    fn batch212_sub_42a170_rival() {
        let keys = [4, 5];
        let flags504 = [0u8, 0];
        let status = [0, 0];
        let mut f1449 = [0u8, 0];
        let mut f2572 = [0u8, 0];
        assert_eq!(
            sub_42a170_rival(6, &keys, &flags504, &status, 0x40, 1, 0, &mut f1449, &mut f2572),
            1
        );
        assert_eq!((f1449, f2572), ([0, 1], [0, 0x0F]));
        assert_eq!(
            sub_42a170_rival(6, &keys, &flags504, &status, 0x40, 3, 0, &mut f1449, &mut f2572),
            -1
        );
        assert_eq!(
            sub_42a170_rival(6, &keys, &flags504, &status, 0x40, 1, 2, &mut f1449, &mut f2572),
            -1
        );
        assert_eq!(
            sub_42a170_rival(6, &keys, &flags504, &status, 0x00, 1, 0, &mut f1449, &mut f2572),
            -1
        );
        let blocked = [0u8, 4];
        let mut a = [0u8, 0];
        let mut b = [0u8, 0];
        assert_eq!(
            sub_42a170_rival(6, &keys, &blocked, &status, 0x40, 1, 0, &mut a, &mut b),
            -1
        );
        let excluded = [0, 18];
        assert_eq!(
            sub_42a170_rival(6, &keys, &flags504, &excluded, 0x40, 1, 0, &mut a, &mut b),
            -1
        );
        assert_eq!(
            sub_42a170_rival(99, &keys, &flags504, &status, 0x40, 1, 0, &mut a, &mut b),
            -1
        );
    }

    #[test]
    fn batch212_sub_44efe0_frame() {
        let mut events = Vec::new();
        assert_eq!(
            sub_44efe0_frame(false, 2, &[10, 20, 30], 0, 2, 0, &mut events),
            3
        );
        assert_eq!(
            events,
            vec![
                Batch212FrameEvent::Selected(2),
                Batch212FrameEvent::Update(0),
                Batch212FrameEvent::Extra(0),
                Batch212FrameEvent::Update(1),
                Batch212FrameEvent::Extra(1),
                Batch212FrameEvent::Update(2),
                Batch212FrameEvent::Extra(2),
            ]
        );
        let mut events = Vec::new();
        assert_eq!(
            sub_44efe0_frame(true, 1, &[10, 20, 30], 1, 4, 2, &mut events),
            -1
        );
        assert_eq!(
            events,
            vec![
                Batch212FrameEvent::Selected(0),
                Batch212FrameEvent::Pre(0),
                Batch212FrameEvent::Update(0),
                Batch212FrameEvent::Update(1),
                Batch212FrameEvent::Update(2),
                Batch212FrameEvent::Multiplayer,
            ]
        );
    }

    #[test]
    fn batch212_sub_46f7a0_label() {
        assert_eq!(sub_46f7a0_label(false, false, 0, "A", 12), None);
        assert_eq!(
            sub_46f7a0_label(true, false, 0x0012_0000, "A", 12),
            Some(("A012".to_string(), 0xFFFF_FFFF, 18))
        );
        assert_eq!(
            sub_46f7a0_label(true, true, -0x0001_0000, "AB", 3),
            Some(("AB03".to_string(), 0x40FF_FFFF, -1))
        );
    }

    #[test]
    fn batch212_sub_44b500_selector() {
        assert_eq!(sub_44b500_selector(0, true, 99, 0xAB), 99);
        assert_eq!(sub_44b500_selector(1, false, 99, 0xAB), 99);
        assert_eq!(sub_44b500_selector(0, false, 99, 0xAB), 0x0B);
    }

    #[test]
    fn batch212_sub_47b920_ui_sequence() {
        let (result, events) = sub_47b920_ui(0, true, 7, 8);
        assert_eq!((result, events.len()), (0, 0));
        let (result, events) = sub_47b920_ui(5, true, 7, 8);
        assert_eq!(result, 0);
        assert_eq!(
            events,
            vec![
                Batch212UiCall::Start(1),
                Batch212UiCall::Setup(2),
                Batch212UiCall::Colors,
                Batch212UiCall::Transform(7),
                Batch212UiCall::State(6, 1),
                Batch212UiCall::Draw(3),
                Batch212UiCall::State(6, 0),
                Batch212UiCall::Draw(4),
                Batch212UiCall::Draw(5),
                Batch212UiCall::Finish(8),
            ]
        );
        let (_, events) = sub_47b920_ui(5, false, 7, 8);
        assert_eq!(events.len(), 8);
        assert!(!events.contains(&Batch212UiCall::State(6, 1)));
    }

    #[test]
    fn batch212_sub_463570_hud() {
        let mut events = Vec::new();
        let init = sub_463570_init(true, &mut events);
        assert_eq!(
            events,
            vec![
                Batch212HudInitEvent::QueryMain,
                Batch212HudInitEvent::QueryRows,
                Batch212HudInitEvent::ApplyRows,
                Batch212HudInitEvent::Audio
            ]
        );
        assert_eq!(init.callbacks, [0x4637A0, 0x463B80, 0x463BB0, 0x463C10]);
        assert_eq!(init.option_bits, [0x2270, 0x228C, 0x22C4]);
        assert_eq!(init.widget_event, 0x463530);
        events.clear();
        sub_463570_init(false, &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn batch212_sub_444420_flags() {
        assert_eq!(sub_444420_registration_flags(1, 1, false), 0x05);
        assert_eq!(sub_444420_registration_flags(9, 1, false), 0x24);
        assert_eq!(sub_444420_registration_flags(2, 1, false), 0x0B);
        assert_eq!(sub_444420_registration_flags(4, 1, false), 0x12);
        assert_eq!(sub_444420_registration_flags(8, 1, false), 0x22);
        assert_eq!(sub_444420_registration_flags(3, 1, false), 0x0F);
        assert_eq!(sub_444420_registration_flags(15, 1, false), 0x3F);
        assert_eq!(sub_444420_registration_flags(2, 2, true), 0x8B);
        assert_eq!(sub_444420_registration_flags(1, 2, true), 0x85);
        assert_eq!(sub_444420_registration_flags(0, 2, true), 0x80);
        assert_eq!(sub_444420_registration_flags(0, 1, true), 0x00);
    }

    #[test]
    fn batch212_sub_42e4a0_frame() {
        let mut events = Vec::new();
        assert_eq!(sub_42e4a0_frame(126, 55, false, false, &mut events), 127);
        assert_eq!(
            events
                .iter()
                .filter(|&&e| e == Batch212FrameInitEvent::Step)
                .count(),
            3
        );
        assert!(events.contains(&Batch212FrameInitEvent::Poll));
        events.clear();
        assert_eq!(sub_42e4a0_frame(128, 55, false, false, &mut events), 55);
        assert_eq!(events.len(), 2);
        events.clear();
        assert_eq!(sub_42e4a0_frame(127, 55, true, true, &mut events), 100);
        assert!(events.contains(&Batch212FrameInitEvent::Hook));
        assert!(events.contains(&Batch212FrameInitEvent::StartRace));
    }
}
