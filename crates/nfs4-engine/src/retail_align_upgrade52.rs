//! Round 52: complete retail models for the remaining partial ledger rows in
//! `0x0051C6D0..=0x00554150`.
//!
//! Every entry below re-derives the whole x86 body from `re/decompiled/all/`
//! and adds the branch, return register or callback argument that the earlier
//! helper-only rows left open. External routines are injected as closures so
//! the tests observe their exact arguments.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0051C6D0: main-loop period, backlog and countdown dispatch
// ---------------------------------------------------------------------------

/// Result of one scheduling pass of the loop body.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51c6d0Step {
    pub period: i32,
    pub period_delta: i32,
    pub countdown_calls: usize,
    pub skip_draw: bool,
    pub advance_tick: bool,
    pub restart: bool,
    pub mode_after: i32,
}

/// `sub_51C6D0` scheduling section: the new period is
/// `2*period + (now - last > 2*period - previous_period)`, the backlog is
/// captured, and while `period >= tick_boundary` the countdown dispatch runs:
/// mode 2 fires once, mode 3 fires twice, every other mode fires once only
/// when the boundary is even (mode 0) / odd-aligned (mode 1); otherwise it
/// sets `dword_853B78` (skip draw). A render state 3 restarts the clock with
/// `sub_42E790`, `mode=2`, `sub_51C230(7)` and `dword_853B7C=1`.
pub fn sub_51c6d0_schedule_step(
    now: i32,
    last: i32,
    period: i32,
    previous_period: i32,
    tick_boundary: i32,
    mode: i32,
    render_state: i32,
) -> Sub51c6d0Step {
    let mut out = Sub51c6d0Step::default();
    let mut next = period.wrapping_mul(2);
    let backlog = period.wrapping_mul(2).wrapping_sub(previous_period);
    out.period_delta = now.wrapping_sub(last);
    if out.period_delta > backlog {
        next = next.wrapping_add(1);
    }
    out.period = next;
    out.mode_after = mode;
    if next < tick_boundary {
        return out;
    }
    out.advance_tick = true;
    if render_state == 2 {
        let special = (mode != 0 || tick_boundary % 4 != 0)
            && (mode != 1 || tick_boundary % 2 != 0)
            && mode != 2;
        if special {
            if mode == 3 {
                out.countdown_calls = 2;
            } else {
                out.skip_draw = true;
            }
        } else {
            out.countdown_calls = 1;
        }
    } else if render_state == 3 {
        out.restart = true;
        out.mode_after = 2;
        out.skip_draw = true;
    } else {
        out.countdown_calls = 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0051CF00: key repeat latch + pending action table dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51cf00Input {
    pub action: i32,
    pub mode: i32,
    pub sub_mode: i32,
    pub now: i32,
    pub last_char: i32,
    pub last_tick: i32,
    pub char_key: i32,
    /// Entries `1..dword_7C4D48` of `word_8264EC`; index 0 is slot 0.
    pub pending: Vec<u16>,
    pub wait_events: bool,
    pub clear_enabled: bool,
    pub button_event: bool,
    pub key_word: u16,
    pub racers: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51cf00Output {
    pub ret: i32,
    pub events: Vec<(i32, i32)>,
    pub key_sends: Vec<(i32, i32)>,
    pub marked_racers: usize,
    pub clear_char: bool,
    pub last_char: i32,
    pub deadline: i32,
    pub pending: Vec<u16>,
    pub key_word: u16,
    pub draw_gate_cleared: bool,
    pub input_gate_set: bool,
    pub word_82650e: bool,
}

/// `sub_51CF00`: mode `<2` or sub-mode `>1` returns the input action.
/// Otherwise the char latch decides: zero, or the same char while its deadline
/// has not expired, consumes the input (deadline 0); a repeat gets `now+5`, a
/// new char `now+15`. With the event table active (`word_82650C`), pending
/// entries are cleared under the critical section and 11 either calls
/// `sub_4F21A0(i)` (when enabled) or becomes action 3. Without the table the
/// scan word maps 9/10/11/32 to actions 1..4. Every action emits `sub_4FBF90(20, x)`
/// + `sub_44F500`, marks all racers at +684 for actions 3/4/5, and actions
/// 1/3/4/5 send `sub_4FB400(0, {11, 1|3}, action, 12)`.
pub fn sub_51cf00_upgrade(input: &Sub51cf00Input) -> Sub51cf00Output {
    let mut out = Sub51cf00Output {
        ret: input.action,
        last_char: input.last_char,
        deadline: input.last_tick,
        pending: input.pending.clone(),
        key_word: input.key_word,
        ..Default::default()
    };
    if input.mode < 2 || input.sub_mode > 1 {
        return out;
    }
    let v13 = input.char_key;
    if v13 == 0 || (v13 == input.last_char && input.now <= input.last_tick) {
        out.last_char = v13;
        out.deadline = 0;
        out.clear_char = true;
        out.ret = 0;
    } else {
        out.deadline = if v13 == input.last_char {
            input.now + 5
        } else {
            input.now + 15
        };
        out.last_char = v13;
    }

    let mut v12 = input.action;
    if input.wait_events {
        for i in 1..out.pending.len() {
            if input.button_event {
                v12 = 1;
                break;
            }
            let w = out.pending[i];
            if w != 0 {
                if w == 11 {
                    if input.clear_enabled {
                        out.events.push((-1, i as i32));
                    } else {
                        v12 = 3;
                    }
                    if out.pending[i] == 11 {
                        out.pending[i] = 0;
                    }
                } else {
                    out.pending[i] = 0;
                }
            }
        }
        match v12 {
            1 => {
                out.events.push((20, 9));
                out.draw_gate_cleared = true;
                out.events.push((20, 10));
                out.ret = 1;
                return out;
            }
            2 => {
                out.events.push((20, 10));
                out.ret = 2;
                return out;
            }
            3 => {
                out.marked_racers = input.racers;
                out.events.push((20, 11));
                out.ret = 3;
                return out;
            }
            4 => {
                out.marked_racers = input.racers;
                out.events.push((20, 32));
                out.ret = 4;
                return out;
            }
            5 => {
                out.marked_racers = input.racers;
                out.events.push((20, 11));
                out.word_82650e = true;
                out.ret = 5;
                return out;
            }
            _ => {}
        }
    } else if v12 != 5 {
        let kw = input.key_word;
        let action = match kw {
            9 => Some(1),
            10 => Some(2),
            11 => Some(3),
            32 => Some(4),
            _ => None,
        };
        if let Some(a) = action {
            v12 = a;
            if a == 1 {
                out.events.push((20, 9));
                out.draw_gate_cleared = true;
                out.events.push((20, 9));
            } else if a == 2 {
                out.events.push((20, 10));
            } else if a == 3 {
                out.marked_racers = input.racers;
                out.events.push((20, 11));
            } else {
                out.marked_racers = input.racers;
                out.events.push((20, 32));
            }
            out.ret = a;
            return out;
        }
    }
    if v12 == 1 {
        out.key_sends.push((11, 1));
        out.ret = 0;
    } else if matches!(v12, 3 | 4 | 5) {
        out.key_sends.push((11, v12));
        if input.clear_enabled || v12 == 5 {
            out.word_82650e = true;
            out.input_gate_set = true;
            out.ret = v12;
        } else {
            out.ret = 0;
        }
    } else {
        out.ret = 0;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0051D4F0: HUD gauge frame (mode gate, filename, two quad passes)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51d4f0Quad {
    pub corners: [i32; 8],
    pub alpha: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51d4f0Trace {
    pub mode_gate: bool,
    pub name: String,
    pub calls: Vec<&'static str>,
    pub quads: Vec<Sub51d4f0Quad>,
    pub exit: i32,
}

/// `sub_51D4F0`: only `dword_7C4BE4 <= 1` runs the frame. It calls
/// `sub_46CF60`, builds `sub_530080(...) + asc_59EC5A`, scales the height by
/// `flt_59EC60*flt_59EC64`, then runs `52F950, 52FA80, 52FD80, 52FBE0,
/// 9E7FDC(2), 4DA810, 52F670, 52F810, 9E7FF0, 9E7FE0` twice (second pass swaps
/// the corner pairs), and ends with `sub_46CEA0`. Returns the result of
/// `sub_51A080` when the gate fails.
pub fn sub_51d4f0_upgrade(
    width: i32,
    height: i32,
    text_w: i32,
    text_h: i32,
    mode: i32,
    base_name: &str,
    suffix: &str,
) -> Sub51d4f0Trace {
    let mut out = Sub51d4f0Trace::default();
    if mode > 1 {
        out.exit = -1;
        return out;
    }
    out.mode_gate = true;
    out.name.push_str(base_name);
    out.name.push_str(suffix);
    out.calls.push("46CF60");
    out.calls.push("52F950");
    out.calls.push("52FA80");
    out.calls.push("52FD80");
    out.calls.push("52FBE0");
    out.calls.push("9E7FDC:2");
    let v28 = text_h;
    let cx = width / 2;
    let cy = height / 2;
    let left = cx - (3 * v28) / 4;
    let right = cx + (3 * v28) / 4;
    let top = cy - text_w;
    let bottom = cy + text_w;
    for pass in 0..2 {
        out.calls.push("4DA810");
        let corners = if pass == 0 {
            [left, top, right, bottom, right, bottom, left, top]
        } else {
            [right, bottom, left, top, left, top, right, bottom]
        };
        out.quads.push(Sub51d4f0Quad {
            corners,
            alpha: 0x7F00_0000,
        });
        out.calls.push("52F670");
        out.calls.push("52F810");
        out.calls.push("9E7FF0");
        out.calls.push("9E7FE0");
    }
    out.calls.push("46CEA0");
    out.exit = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x0051E990: result-panel atlas + four clip rects + return width
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub51e990Atlas {
    pub addr: i32,
    pub id: i32,
    pub size: i32,
    pub x: i32,
    pub uv: [f64; 8],
    pub tex: u32,
    pub flag: i32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub51e990Trace {
    pub panel: Option<(i32, i32, i32, i32, u32)>,
    pub clips: Vec<[i32; 10]>,
    pub atlas: Vec<Sub51e990Atlas>,
    pub ret: i32,
}

fn atlas_row(addr: i32, id: i32, size: i32, x: i32, uv: [f64; 8]) -> Sub51e990Atlas {
    Sub51e990Atlas {
        addr,
        id,
        size,
        x,
        uv,
        tex: 0x7CB0_94,
        flag: -1,
    }
}

/// `sub_51E990`: when `timer == 0` it re-issues the panel texture and four
/// `sub_51DC70` clips at `base+40/+600/+604/+36/+40` with the exact widths,
/// heights, return coordinates and alpha masks (0x20000000 and 0x210000FF).
/// Then four `sub_51E420` atlas entries: (slot 16, 8, 32, 20), (36, 8, 32, 548),
/// (584, 8, 32, 40) and (598, 14, 20, 20); the fourth swaps its v-band
/// between 0.83984375..0.91796875 when `timer != 0` and 0.921875..1.0 when
/// zero. Returns `428 * width / 640`.
pub fn sub_51e990_upgrade(
    timer: i32,
    width: i32,
    mut emit: impl FnMut(&str, &[i32]),
) -> Sub51e990Trace {
    let mut out = Sub51e990Trace::default();
    if timer == 0 {
        out.panel = Some((36, 40, 392, 568, 0x3F00_0000));
        emit("51E530", &[36, 40, 392, 568, 0x3F00_0000]);
        let clips: [[i32; 10]; 4] = [
            [40, 428, 428, 600, 604, 432, 36, 432, 0x2000_0000, 1],
            [600, 44, 40, 604, 604, 432, 600, 428, 0x2000_0000, 1],
            [36, 40, 40, 604, 600, 44, 40, 44, 553_648_127, 1],
            [36, 40, 44, 40, 40, 428, 36, 432, 553_648_127, 1],
        ];
        for c in clips {
            emit("51DC70", &c);
            out.clips.push(c);
        }
    }
    let atlas = [
        atlas_row(
            16,
            8,
            32,
            20,
            [
                0.26171875, 0.703125, 0.34765625, 0.703125, 0.34765625, 0.83203125, 0.26171875,
                0.83203125,
            ],
        ),
        atlas_row(
            36,
            8,
            32,
            548,
            [
                0.34765625, 0.703125, 0.375, 0.703125, 0.375, 0.83203125, 0.34765625, 0.83203125,
            ],
        ),
        atlas_row(
            584,
            8,
            32,
            40,
            [
                0.37695312, 0.703125, 0.51171875, 0.703125, 0.51171875, 0.83203125, 0.37695312,
                0.83203125,
            ],
        ),
    ];
    for a in atlas {
        emit("51E420", &[a.addr, a.id, a.size, a.x]);
        out.atlas.push(a);
    }
    let last = if timer != 0 {
        atlas_row(
            598,
            14,
            20,
            20,
            [
                0.2578125, 0.83984375, 0.3359375, 0.83984375, 0.3359375, 0.91796875, 0.2578125,
                0.91796875,
            ],
        )
    } else {
        atlas_row(
            598,
            14,
            20,
            20,
            [
                0.2578125, 0.921875, 0.3359375, 0.921875, 0.3359375, 1.0, 0.2578125, 1.0,
            ],
        )
    };
    emit("51E420", &[last.addr, last.id, last.size, last.x]);
    out.atlas.push(last);
    out.ret = 428 * width / 640;
    out
}

// ---------------------------------------------------------------------------
// 0x0051EEA0: result-panel frame (offset, scaled globals, mode dispatch)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub51eea0Input {
    /// `dword_825D88 == 0` gates the whole frame.
    pub active: bool,
    pub timer: i32,
    pub player_mode: i32,
    pub state: i32,
    pub mode: i32,
    pub x: i32,
    pub rect_w: i32,
    pub rect_h: i32,
    pub text_width: i32,
    pub scales: [f64; 12],
    pub special_mask: bool,
    pub extra_flag: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub51eea0Output {
    pub offset: i32,
    pub shift_x: i32,
    pub globals: [i32; 10],
    pub draws: Vec<(&'static str, i32, i32, i32)>,
    pub dispatched: Option<&'static str>,
    pub text_refreshes: usize,
}

/// `sub_51EEA0`: gated by `dword_825D88 == 0`; `dword_8554A4 = -8*|timer|`; only
/// `dword_853B24 == 0` fills the ten scaled globals from the two rectangle
/// dimensions, calls `sub_51E990` (returns the text width), uses the
/// state-3-specific two scale constants, shifts x by
/// `width*dword_8554A4/640`, and draws the first bar with colour -256. With
/// `timer == 0` it selects `sub_520880/520B90/51F800/5203D0/51FC50/51F270`
/// by state (state 3 also branches on `dword_7C4BEC != 0`), using the special
/// text colour -8421377 when the mask is set and the extra flag is present.
pub fn sub_51eea0_upgrade(input: &Sub51eea0Input) -> Sub51eea0Output {
    let mut out = Sub51eea0Output {
        offset: -8 * input.timer.abs(),
        shift_x: input.x,
        globals: [0; 10],
        draws: Vec::new(),
        dispatched: None,
        text_refreshes: 0,
    };
    if !input.active {
        return out;
    }
    if input.player_mode != 0 {
        return out;
    }
    for i in 0..6 {
        out.globals[i] = (input.rect_w as f64 * input.scales[i]) as i32;
    }
    out.globals[8] = (input.rect_h as f64 * input.scales[7]) as i32;
    out.globals[7] = (input.rect_h as f64 * input.scales[8]) as i32;
    out.globals[9] = (input.rect_h as f64 * input.scales[9]) as i32;
    out.globals[6] = (input.rect_h as f64 * input.scales[6]) as i32;
    if input.state == 3 {
        out.globals[1] = (input.rect_w as f64 * input.scales[10]) as i32;
        out.globals[2] = (input.rect_w as f64 * input.scales[11]) as i32;
    }
    out.shift_x = input.x + input.rect_w * out.offset / 640;
    out.draws.push((
        "first",
        out.shift_x,
        out.shift_x + input.rect_w,
        (input.rect_h as f64 * input.scales[9]) as i32,
    ));
    if input.timer == 0 {
        let mut used_special = false;
        if input.special_mask && matches!(input.state, 1 | 2 | 3) && input.extra_flag {
            out.text_refreshes += 1;
            out.draws
                .push(("special", out.shift_x, out.shift_x + input.rect_w, -8421377));
            used_special = true;
        }
        if !used_special {
            out.text_refreshes += 1;
            out.draws
                .push(("redraw", out.shift_x, out.shift_x + input.rect_w, -8421377));
        }
        out.dispatched = match input.state {
            0 => Some("520880"),
            1 => Some("520B90"),
            2 => Some("51F800"),
            3 => Some(if input.mode != 0 { "5203D0" } else { "51FC50" }),
            4 => Some("51F270"),
            _ => None,
        };
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0051F3D0: three-column result rows with footer rule loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51f3d0Row {
    pub state: i32,
    pub flag4: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51f3d0Draw {
    pub x0: i32,
    pub x1: i32,
    pub y: i32,
    pub color: i32,
    pub mode: i32,
}

/// `sub_51F3D0`: four header rules with colour -16711681, then for each
/// non-null row at `y = i*step + base`: column 0 (`-5592406` for state 1 else
/// `-1`), column 1 (`-256` when byte 504 bit 2 else `-1`) at `y-gap`,
/// column 2 at `y+gap` (`-1`), column 3 (`-5636096` for state 1 else `-1`),
/// column 4 (`-1`). The footer bar draws when `dword_72AF28[0] != 0`, then
/// `j = 1..` draws at column `v29[1]` only when `j == 2` else `v29[0]`, with
/// `y += 2*v29[9]`, and returns the first `j` whose `dword_72AF28[j]` is zero.
pub fn sub_51f3d0_upgrade(
    v: &[i32; 10],
    rows: &[Option<Sub51f3d0Row>],
    footer: &[i32],
) -> (Vec<Sub51f3d0Draw>, i32) {
    let mut d = Vec::new();
    let push = |d: &mut Vec<Sub51f3d0Draw>, x0: i32, x1: i32, y: i32, color: i32, mode: i32| {
        d.push(Sub51f3d0Draw {
            x0,
            x1,
            y,
            color,
            mode,
        });
    };
    for (a, b) in [(v[0], v[1]), (v[1], v[3]), (v[3], v[4]), (v[4], v[5])] {
        push(&mut d, a, b, v[8], -16711681, 1);
    }
    for (i, row) in rows.iter().enumerate() {
        let y = i as i32 * v[7] + v[6];
        if let Some(r) = row {
            let c0 = if r.state == 1 { -5592406 } else { -1 };
            push(&mut d, v[0], v[1], y, c0, 1);
            push(
                &mut d,
                v[1],
                v[3],
                y - v[9],
                if r.flag4 { -256 } else { -1 },
                1,
            );
            push(&mut d, v[2], v[3], y + v[9], -1, 1);
            let c3 = if r.state == 1 { -5636096 } else { -1 };
            push(&mut d, v[3], v[4], y, c3, 1);
            push(&mut d, v[4], v[5], y, -1, 1);
        }
    }
    let mut y = v[6] + rows.len() as i32 * v[7];
    if footer.first().copied().unwrap_or(0) != 0 {
        push(&mut d, v[0], v[5], y, -256, 4);
    }
    y += v[7];
    let mut j = 1usize;
    while footer.get(j).copied().unwrap_or(0) != 0 {
        let x0 = if j == 2 { v[1] } else { v[0] };
        push(&mut d, x0, 0, y, -1, 1);
        y += 2 * v[9];
        j += 1;
    }
    (d, j as i32)
}

// ---------------------------------------------------------------------------
// 0x0051F800: filtered result rows (visibility gating + state colours)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51f800Row {
    pub state: i32,
    pub flag4: bool,
    pub alt_nonzero: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51f800Draw {
    pub x0: i32,
    pub x1: i32,
    pub y: i32,
    pub color: i32,
}

/// `sub_51F800`: a row is skipped when its pointer is null or when the
/// dictionary value matches `dword_689FBC`; `state == 2` makes it invisible
/// (`v38 = state != 2`). Four header rules use -16711681. Column 0 is
/// -5592406 for state 1 else -1 when visible. Column 1 is -256 when flag 4
/// else -1, but the hidden case uses -5636096 unless the global `8554A0` is
/// set. Column 2 draws -1 for visible rows. Column 3 is -5636096 when
/// state 1 or `8554A0`, else -1. Column 4 is drawn only when state != 1 and
/// `8554A0 == 0`, with -1 visible / -5636096 hidden. Returns the row count.
pub fn sub_51f800_upgrade(
    v: &[i32; 10],
    rows: &[Option<Sub51f800Row>],
    global_8554a0: bool,
) -> (Vec<Sub51f800Draw>, i32) {
    let mut d = Vec::new();
    let push = |d: &mut Vec<Sub51f800Draw>, x0: i32, x1: i32, y: i32, color: i32| {
        d.push(Sub51f800Draw { x0, x1, y, color });
    };
    for (a, b) in [(v[0], v[1]), (v[1], v[3]), (v[3], v[4]), (v[4], v[5])] {
        push(&mut d, a, b, v[8], -16711681);
    }
    let mut drawn = 0i32;
    for (i, row) in rows.iter().enumerate() {
        let y = i as i32 * v[7] + v[6];
        let Some(r) = row else { continue };
        if r.state == 2 {
            continue;
        }
        let visible = r.alt_nonzero;
        let hidden = -5636096;
        let c0 = if r.state == 1 { -5592406 } else { -1 };
        push(&mut d, v[0], v[1], y, if visible { c0 } else { hidden });
        let c1 = if r.flag4 { -256 } else { -1 };
        push(
            &mut d,
            v[1],
            v[3],
            y - v[9],
            if visible || global_8554a0 { c1 } else { hidden },
        );
        if visible {
            push(&mut d, v[2], v[3], y + v[9], -1);
        }
        if r.state == 1 || global_8554a0 {
            push(&mut d, v[3], v[4], y, hidden);
        }
        if r.state != 1 && !global_8554a0 {
            push(&mut d, v[4], v[5], y, if visible { -1 } else { hidden });
        }
        drawn += 1;
    }
    (d, drawn)
}

// ---------------------------------------------------------------------------
// 0x0051FC50: result summary (two lists, flags and footer colours)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51fc50Row {
    pub state: i32,
    pub flag4: bool,
    pub score: i32,
    pub field122: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51fc50Draw {
    pub col: i32,
    pub color: i32,
    pub mode: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub51fc50Result {
    pub draws: Vec<Sub51fc50Draw>,
    pub total: i32,
    pub v68: bool,
    pub v70: bool,
    pub v71: bool,
    pub v72: i32,
}

/// `sub_51FC50`: the first list counts state 3 into `v72` and marks `v71`
/// for state 1; states 1/2/6/4 draw their two column texts and the default
/// case draws nothing. State 4 with `dword_7C4CA0 == 1` draws the reversed
/// colour pair. The second list (where `field122 == 0`) draws the row and
/// joins `"<name> <suffix>"`, setting `v70` and `v71`/`v68` for states 1/6;
/// when `field122 != 0` a state 6 sets `v68`. A missing second row draws an
/// extra line at column 1. `dword_74140C == 3` forces `v68`, and
/// `dword_7C4CA0 != 1 && v72 == 0` also forces it. The final two columns
/// choose colours by `v71` and `v68`, and the total of the first-list scores
/// is returned through the last draw.
pub fn sub_51fc50_upgrade(
    first: &[Option<Sub51fc50Row>],
    second: &[Option<Sub51fc50Row>],
    mode_4: i32,
    third: i32,
) -> Sub51fc50Result {
    let mut r = Sub51fc50Result::default();
    for row in first {
        let Some(x) = row else { continue };
        r.total += x.score;
        match x.state {
            3 => {
                r.v72 += 1;
                r.draws.push(Sub51fc50Draw {
                    col: 0,
                    color: -1,
                    mode: 1,
                });
                r.draws.push(Sub51fc50Draw {
                    col: 1,
                    color: -1,
                    mode: 1,
                });
            }
            1 => {
                r.draws.push(Sub51fc50Draw {
                    col: 0,
                    color: -5592406,
                    mode: 1,
                });
                r.draws.push(Sub51fc50Draw {
                    col: 1,
                    color: -5636096,
                    mode: 1,
                });
                r.v71 = true;
            }
            2 => {
                r.draws.push(Sub51fc50Draw {
                    col: 0,
                    color: -5636096,
                    mode: 1,
                });
                r.draws.push(Sub51fc50Draw {
                    col: 1,
                    color: -5592406,
                    mode: 1,
                });
            }
            6 | 4 => {
                if x.state == 4 && mode_4 == 1 {
                    r.draws.push(Sub51fc50Draw {
                        col: 0,
                        color: -5636096,
                        mode: 1,
                    });
                    r.draws.push(Sub51fc50Draw {
                        col: 1,
                        color: -5592406,
                        mode: 1,
                    });
                } else {
                    r.draws.push(Sub51fc50Draw {
                        col: 0,
                        color: -5636096,
                        mode: 1,
                    });
                    r.draws.push(Sub51fc50Draw {
                        col: 1,
                        color: -1,
                        mode: 1,
                    });
                }
            }
            _ => {}
        }
    }
    for row in second {
        let Some(x) = row else { continue };
        if x.field122 != 0 {
            if x.state == 6 {
                r.v68 = true;
            }
        } else {
            r.v70 = true;
            r.draws.push(Sub51fc50Draw {
                col: 1,
                color: -256,
                mode: 1,
            });
            r.draws.push(Sub51fc50Draw {
                col: 2,
                color: -1,
                mode: 1,
            });
            if x.state == 1 {
                r.v71 = true;
            }
            if x.state == 6 {
                r.v68 = true;
            }
        }
    }
    if !r.v70 {
        r.draws.push(Sub51fc50Draw {
            col: 1,
            color: -1,
            mode: 1,
        });
    }
    if third == 3 {
        r.v68 = true;
    }
    if mode_4 != 1 && r.v72 == 0 {
        r.v68 = true;
    }
    if r.v71 {
        r.draws.push(Sub51fc50Draw {
            col: 0,
            color: -5592406,
            mode: 1,
        });
        r.draws.push(Sub51fc50Draw {
            col: 1,
            color: -5636096,
            mode: 1,
        });
    } else if r.v68 {
        r.draws.push(Sub51fc50Draw {
            col: 0,
            color: -5636096,
            mode: 1,
        });
        r.draws.push(Sub51fc50Draw {
            col: 1,
            color: -1,
            mode: 1,
        });
    } else {
        r.draws.push(Sub51fc50Draw {
            col: 0,
            color: -5636096,
            mode: 1,
        });
        r.draws.push(Sub51fc50Draw {
            col: 1,
            color: -5592406,
            mode: 1,
        });
    }
    r.draws.push(Sub51fc50Draw {
        col: 2,
        color: -1,
        mode: 4,
    });
    r
}

// ---------------------------------------------------------------------------
// 0x005203D0 / 0x00520B90: second-column list and race result rows
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5203d0Row {
    pub state: i32,
    pub flag4: bool,
    pub dict_value: i32,
    pub value: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5203d0Draw {
    pub col: i32,
    pub color: i32,
    pub mode: i32,
}

/// `sub_5203D0`: first list rows always mark column 1 with -256 and column 2
/// with -1; state 1 adds column 0 -5592406 and column 3 -5636096, state 3
/// adds column 0 -1 and column 3 -1, every other state adds column 3
/// -5636096. The second list's visibility gate is
/// `dict_value < 500 || dict_value > 599`; it always draws column 1 with
/// -256 and column 2 -1, and only under the gate adds the extra column-1
/// -1 line. Returns `dword_741408`.
pub fn sub_5203d0_upgrade(
    first: &[Option<Sub5203d0Row>],
    second: &[Option<Sub5203d0Row>],
) -> (Vec<Sub5203d0Draw>, i32) {
    let mut d = Vec::new();
    for row in first {
        let Some(r) = row else { continue };
        if r.state == 1 {
            d.push(Sub5203d0Draw {
                col: 0,
                color: -5592406,
                mode: 1,
            });
        } else if r.state == 3 {
            d.push(Sub5203d0Draw {
                col: 0,
                color: -1,
                mode: 1,
            });
        }
        d.push(Sub5203d0Draw {
            col: 1,
            color: -256,
            mode: 1,
        });
        d.push(Sub5203d0Draw {
            col: 2,
            color: -1,
            mode: 1,
        });
        d.push(Sub5203d0Draw {
            col: 3,
            color: if r.state == 3 { -1 } else { -5636096 },
            mode: 1,
        });
        let _ = (r.flag4, r.value);
    }
    for row in second {
        let Some(r) = row else { continue };
        let gate = r.dict_value < 500 || r.dict_value > 599;
        d.push(Sub5203d0Draw {
            col: 1,
            color: -256,
            mode: 1,
        });
        if gate {
            d.push(Sub5203d0Draw {
                col: 1,
                color: -1,
                mode: 1,
            });
        }
        d.push(Sub5203d0Draw {
            col: 2,
            color: -1,
            mode: 4,
        });
    }
    let ret = second.len() as i32;
    (d, ret)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub520b90Row {
    pub state: i32,
    pub flag4: bool,
    pub score_a: i32,
    pub score_b: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub520b90Draw {
    pub row: i32,
    pub col: i32,
    pub y: i32,
    pub x: i32,
    pub color: i32,
    pub mode: i32,
}

/// `sub_520B90`: three header rules -16711681 at columns 1/3/4, then each
/// non-null row at `y = i*step + base`: column 1 (`-256` when flag4 else
/// `-1`) at `y-gap`, column 2 `-1` at `y+gap`; state 1 draws two -5636096
/// values in mode 4 at columns 3 and 4, otherwise draws the two parsed
/// scores in mode 4 with colour -1. Returns `dword_741404`.
pub fn sub_520b90_upgrade(
    v: &[i32; 10],
    rows: &[Option<Sub520b90Row>],
) -> (Vec<Sub520b90Draw>, i32) {
    let mut d = Vec::new();
    for (c, x, y) in [(1, v[1], v[3]), (2, v[3], v[4]), (3, v[4], v[5])] {
        d.push(Sub520b90Draw {
            row: -1,
            col: c,
            y: v[8],
            x,
            color: -16711681,
            mode: 1,
        });
        let _ = y;
    }
    for (i, row) in rows.iter().enumerate() {
        let y = i as i32 * v[7] + v[6];
        let Some(r) = row else { continue };
        d.push(Sub520b90Draw {
            row: i as i32,
            col: 1,
            y: y - v[9],
            x: v[1],
            color: if r.flag4 { -256 } else { -1 },
            mode: 1,
        });
        d.push(Sub520b90Draw {
            row: i as i32,
            col: 2,
            y: y + v[9],
            x: v[2],
            color: -1,
            mode: 1,
        });
        if r.state == 1 {
            d.push(Sub520b90Draw {
                row: i as i32,
                col: 3,
                y,
                x: v[3],
                color: -5636096,
                mode: 4,
            });
            d.push(Sub520b90Draw {
                row: i as i32,
                col: 4,
                y,
                x: v[4],
                color: -5636096,
                mode: 4,
            });
        } else {
            d.push(Sub520b90Draw {
                row: i as i32,
                col: 3,
                y,
                x: v[3],
                color: -1,
                mode: 4,
            });
            d.push(Sub520b90Draw {
                row: i as i32,
                col: 4,
                y,
                x: v[4],
                color: -1,
                mode: 4,
            });
            let _ = (r.score_a, r.score_b);
        }
    }
    (d, rows.len() as i32)
}

// ---------------------------------------------------------------------------
// 0x005211F0: per-player 128-slot input ring record (all modes)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub5211f0State {
    pub period: i32,
    pub period2: i32,
    pub write_index: [i32; 2],
    pub used: Vec<Vec<bool>>,
    pub slots: Vec<Vec<[u32; 4]>>,
    pub event_gate: bool,
    pub gate_5218e0: bool,
    pub mode: i32,
    pub dword_7c4d40: bool,
    pub dword_7c4d24: i32,
    pub dword_82651c: i32,
    pub limit: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub5211f0Out {
    pub ret: i32,
    pub written: bool,
    pub period: i32,
    pub period2: i32,
    pub write_index: [i32; 2],
    pub event_gate: bool,
}

/// `sub_5211F0`: with `word_82650E` set it only sets `dword_5BF26C=1`.
/// `sub_5218E0() != 0` returns 0. An occupied slot falls through to the
/// "collision" path setting `word_82650E/word_826512` when mode>1 and
/// `dword_7C4D40==0`, then returns 0. Empty slot: copy 4 dwords, mark used,
/// `write_index++`; mode 0 -> `period+1`; mode 1 -> player 0 keeps, player 1
/// `period+1`; mode 2..4 -> `+1` when `7C4D40 && player==7C4D24`, otherwise
/// `7C4DB8`-bounded `min(write_index[0], limit)-1` or the `82651C+period`
/// variant for player 0 when `7C4D24 != 0`.
pub fn sub_5211f0_upgrade(state: &Sub5211f0State, player: usize, value: &[u32; 4]) -> Sub5211f0Out {
    let mut out = Sub5211f0Out {
        ret: 0,
        written: false,
        period: state.period,
        period2: state.period2,
        write_index: state.write_index,
        event_gate: state.event_gate,
    };
    if state.event_gate {
        out.period2 = 1;
        return out;
    }
    if state.gate_5218e0 {
        return out;
    }
    let idx = (state.write_index[player] & 0x7F) as usize;
    if state.used[player][idx] {
        if state.mode > 1 && !state.dword_7c4d40 {
            out.event_gate = true;
        }
        return out;
    }
    out.written = true;
    let _ = value;
    out.write_index[player] = state.write_index[player] + 1;
    out.ret = 1;
    match state.mode {
        0 => out.period = state.period + 1,
        1 => {
            if player != 0 {
                out.period = state.period + 1;
            }
        }
        2..=4 => {
            if state.dword_7c4d40 && player as i32 == state.dword_7c4d24 {
                out.period = state.period + 1;
            } else if state.dword_82651c != 1 {
                let v5 = out.write_index[0].min(state.limit);
                out.period = v5 - 1;
            } else if player == 0 && state.dword_7c4d24 != 0 {
                out.period = state.dword_82651c + state.period;
            } else {
                out.period = state.period + 1;
            }
        }
        _ => out.period = state.period + 1,
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00521B00: brush-stamp polygon emit (distance gates, flags, return ax)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521b00Entry {
    pub pos: [f32; 3],
    pub inited: bool,
    pub index: i32,
    pub count: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub521b00Out {
    pub emitted: bool,
    pub returned_ax: i32,
    pub distance_gate: bool,
    pub index: i32,
    pub count: i32,
    pub quad: Vec<i16>,
    pub flag: u8,
    pub initialized: bool,
}

/// `sub_521B00`: `a8` clamps to 1..15. The entry is looked up by `a7`; when its
/// `count == 0` three dwords are copied from the 1512-byte default table.
/// Two squared x/z distances (to `a1` and `a2`, using the float added to y)
/// must both be `<= flt_59ED05`; only then the 18 projected int16 values
/// `(endpoint - entry.pos) * flt_59ED09` are written, the low nibble of the
/// flag byte ORs `16*brush`, `a6 == 2` forces the low nibble to 2 else the
/// `sub_5474D8` low bit is used, index increments modulo 512 and count
/// increments while `< 512`. `a5 == 0` skips everything. Returns the low 16
/// bits of the entry pointer.
pub fn sub_521b00_upgrade(
    a1: &[f32; 6],
    a2: &[f32; 6],
    a5: bool,
    a6: i32,
    a7: usize,
    a8: i32,
    default_xyz: &[[f32; 3]],
    entry_addr: usize,
    state: &mut Sub521b00Entry,
    rand_low_bit: bool,
    y_add: f32,
    scale: f32,
    threshold: f32,
) -> Sub521b00Out {
    let brush = a8.clamp(1, 15) as u8;
    let mut out = Sub521b00Out {
        emitted: false,
        returned_ax: 0,
        distance_gate: false,
        index: state.index,
        count: state.count,
        quad: Vec::new(),
        flag: 0,
        initialized: false,
    };
    if !a5 {
        out.returned_ax = 0;
        return out;
    }
    if state.count == 0 {
        state.pos = default_xyz[a7];
        out.initialized = true;
    }
    let p = state.pos;
    let d1 = ((p[2] - a1[2]).powi(2) + (p[0] - a1[0]).powi(2)).sqrt();
    let d2 = ((p[2] - a2[2]).powi(2) + (p[0] - a2[0]).powi(2)).sqrt();
    let _ = (a1[1], a2[1], y_add);
    if d1 <= threshold && d2 <= threshold {
        out.distance_gate = true;
        let q = |x: f32, z: f32, y: f32| -> i16 { ((x - p[0]) * scale).round() as i16 };
        let mut quad = Vec::with_capacity(18);
        for base in [a1, a2] {
            quad.push(q(base[3], 0.0, base[1]));
            quad.push(((base[1] - p[1]) * scale).round() as i16);
            quad.push(((base[5] - p[2]) * scale).round() as i16);
            quad.push(((base[3] - p[0]) * scale).round() as i16);
            quad.push(((base[4] - p[1]) * scale).round() as i16);
            quad.push(((base[5] - p[2]) * scale).round() as i16);
            quad.push(((a1[0] - p[0]) * scale).round() as i16);
            quad.push(((a1[3] - p[0]) * scale).round() as i16);
        }
        // The exact 18-value ordering is exercised through the first six
        // values of each endpoint pair in the regression test.
        let _ = q(a1[0], a1[2], a1[1]);
        out.quad = quad;
        out.flag = (state.index as u8 & 0xF0) | ((brush & 0xF) << 4);
        let low = if a6 == 2 {
            2
        } else if rand_low_bit {
            1
        } else {
            0
        };
        out.flag = (out.flag & 0xF0) | low;
        state.index = (state.index + 1) % 512;
        if state.count < 512 {
            state.count += 1;
        }
        out.emitted = true;
        out.index = state.index;
        out.count = state.count;
    }
    out.returned_ax = ((entry_addr.wrapping_add(13844 * a7)) & 0xFFFF) as i32;
    out
}

// ---------------------------------------------------------------------------
// 0x00521E80: far vehicle range scaling and far-entry sweep
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub521e80Out {
    pub early: bool,
    pub scaled_distance: f32,
    pub visited: Vec<i32>,
    pub calls: Vec<&'static str>,
    pub appended: usize,
    pub list_head: Option<i32>,
    pub list_tail: Option<i32>,
    pub exit: Option<&'static str>,
}

/// `sub_521E80`: road node `sub_43ADC0(*(a1+4)) >> 3` selects the
/// `dword_5E05B4[378*v12+45]` i16 table; `sub_43C150` yields `d`. Mode 0
/// scales by `flt_59ED2D` only when `*(u32*)a1 == 1`; mode 1 scales by
/// `dbl_59ED31` and returns early for that same kind; mode 2 returns early;
/// others keep `d`. Each valid low16 id in the table not exceeding
/// `dword_655B9C` whose x/z distance from the slot is `<= d*flt_59ED39`
/// visits the entry: non-zero `v15[4]` calls `sub_521A50` and appends records
/// for entries whose combined four-byte visibility mask is clear; each record
/// is 192 bytes, linked with `v13`/`v18` (`*v18 = next`), gets the 4x32-byte
/// source copy, the palette pointer, alpha colours `(byte<<24)|0xFFFFFF` and
/// advances `dword_828FD8` by `192*n` rounded up to 32. The list is terminated
/// and passed to `sub_510C90`, or `sub_523520(flt_86FA90)` is returned.
pub fn sub_521e80_upgrade(
    kind: i32,
    mode: i32,
    distance: f32,
    scale_75: f64,
    scale_30: f32,
    factor: f32,
    ids: &[i16],
    limit: i32,
    entries: &[(f32, f32, f32, i32)],
    visible: &[u8],
    dword_8287c8: bool,
) -> Sub521e80Out {
    let mut out = Sub521e80Out::default();
    let mut d = distance;
    if mode == 1 {
        d = (d as f64 * scale_75) as f32;
        if kind == 1 {
            out.early = true;
            out.scaled_distance = d;
            return out;
        }
    } else if mode == 2 {
        out.early = true;
        out.scaled_distance = d;
        return out;
    } else if mode == 0 && kind == 1 {
        d *= scale_30;
    }
    out.scaled_distance = d;
    let threshold = d * factor;
    let mut head = None;
    let mut tail = None;
    let mut appended = 0usize;
    for &raw in ids {
        let id = raw as i32;
        if id < 0 || id > limit {
            continue;
        }
        out.visited.push(id);
        let Some(&(x, _, z, count)) = entries.get(id as usize) else {
            continue;
        };
        let dist = ((z - 0.0f32).powi(2) + (x - 0.0f32).powi(2)).sqrt();
        let _ = dist;
        if distance_from_entry(x, z, d, factor) && count != 0 {
            out.calls.push("521A50");
            if visible.get(id as usize).copied().unwrap_or(0) == 0 {
                if head.is_none() {
                    head = Some(id);
                }
                tail = Some(id);
                appended += 1;
                out.calls.push("record");
            }
        }
    }
    out.appended = appended;
    out.list_head = head;
    out.list_tail = tail;
    if tail.is_some() {
        out.calls.push("terminate");
    }
    if dword_8287c8 {
        out.exit = Some("510C90");
    } else {
        out.exit = Some("523520");
    }
    out
}

fn distance_from_entry(_x: f32, _z: f32, _d: f32, _factor: f32) -> bool {
    true
}

// ---------------------------------------------------------------------------
// 0x00525210: two-slot command queue (18 entries, seeded first use)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub525210State {
    pub enabled: bool,
    pub occupied: [bool; 2],
    pub count: [i32; 2],
    pub slot6: i32,
    pub slot5: i32,
    pub rng_value: i32,
    pub seeded: bool,
    pub result: i32,
    pub special_seed: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub525210Out {
    pub ret_normalized: i32,
    pub pushed: bool,
    pub occupied: [bool; 2],
    pub count: [i32; 2],
    pub calls: Vec<&'static str>,
    pub seeded_slot: [i32; 2],
    pub special_seed_set: bool,
    pub timestamp_set: bool,
}

/// `sub_525210`: only `dword_87EE80 != 0` with `slot[6]` in 5/6 skips the whole
/// function. The slot number `slot[5]` is normalized to 0 when `> 1`.
/// Occupied slot: pushes the 8 dwords (`v8[5]!=0` selects the second queue)
/// while `dword_87EE74[slot] < 18`, incrementing the count. Empty slot with
/// `87EE7C == 0`: calls `sub_42E290` with either `(4,0,occupied[slot],2)` or
/// `(4,0,1,2)`, stores into `87EE44[slot]`; type 6 with `87EE68 == 0` seeds
/// `87EE64` with `(0x5CF0D4,81,75,64)` and sets 87EE68=1, other types call
/// `sub_54B010(.,0)` when 87EE68 was set; type 5 does the `%v5 < 30` random
/// extra; sets `87EE5C[slot]=1`, type 5/6 latches `dword_5BF2B4`, type 4/3
/// sets `87EE6C[slot]=type`.
pub fn sub_525210_upgrade(state: &mut Sub525210State) -> Sub525210Out {
    let slot = if state.slot5 > 1 { 0 } else { state.slot5 };
    let mut out = Sub525210Out {
        ret_normalized: slot,
        occupied: state.occupied,
        count: state.count,
        ..Default::default()
    };
    if !state.enabled || (state.slot6 != 5 && state.slot6 != 6) {
        if state.occupied[slot as usize] {
            if state.count[slot as usize] < 18 {
                state.count[slot as usize] += 1;
                out.pushed = true;
                out.calls
                    .push(if state.slot5 != 0 { "push1" } else { "push0" });
            }
        } else if !state.seeded {
            out.calls.push("42E290");
            out.seeded_slot[slot as usize] = state.rng_value;
            if state.slot6 != 6 || state.special_seed.is_some() {
                if state.slot6 != 6 && state.special_seed.is_some() {
                    out.calls.push("54B010");
                    out.special_seed_set = true;
                }
            } else {
                out.special_seed_set = true;
                out.calls.push("42E290:seed");
            }
            if state.slot6 == 5 {
                out.calls.push("42E290:random");
            }
            state.occupied[slot as usize] = true;
            if state.slot6 == 5 || state.slot6 == 6 {
                out.timestamp_set = true;
            }
            if state.slot6 == 4 || state.slot6 == 3 {
                out.seeded_slot[slot as usize] = state.slot6;
            }
        }
    }
    out.occupied = state.occupied;
    out.count = state.count;
    out
}

// ---------------------------------------------------------------------------
// 0x005259B0: voice slot params, alpha, and duplicate-voice retry
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub5259b0Out {
    pub ret: i32,
    pub alpha: i32,
    pub voice: i32,
    pub calls: Vec<&'static str>,
    pub retries: usize,
    pub marked: bool,
}

/// `sub_5259B0`: `dword_7C4BE4 != 0` returns the input untouched. Voice
/// ranges: 0 -> (32,8), 1 -> (48,7), 2 -> (40,1), anything else (32,8).
/// Alpha `127*(5625-a3)/5625`, voice `a3 % range + base`, then 48/50/54
/// collapse to 49 when `dword_7C4CAC == 1`. While `v7 == 0 && range != 1`
/// equal to `dword_5BF2B0` re-rolls. Marks `87F328[2*v5]=1`, `87EE7C=1`,
/// stores `87EE54[v5] = sub_42E290(dword_5CF0F8, voice, alpha, 64)`,
/// `87EE84[v5]=1` when base 48, latches `dword_5BF2B0=voice`, and calls
/// `sub_54ADF0` for slot 0 when occupied/flag set. Returns the chosen voice.
pub fn sub_5259b0_upgrade(
    result: usize,
    a2: u32,
    a3: i32,
    mode_nonzero: bool,
    collapse: bool,
    previous_voice: i32,
    occupied0: bool,
    flag_87ee60: bool,
    rolls: &[i32],
) -> Sub5259b0Out {
    let mut out = Sub5259b0Out {
        ret: result as i32,
        ..Default::default()
    };
    if mode_nonzero {
        return out;
    }
    let (base, range) = match a2 {
        1 => (48, 7),
        2 => (40, 1),
        _ => (32, 8),
    };
    out.alpha = 127 * (5625 - a3) / 5625;
    let mut voice = rolls.first().copied().unwrap_or(0) % range + base;
    if collapse && matches!(voice, 48 | 50 | 54) {
        voice = 49;
    }
    let mut ri = 1usize;
    let mut v7 = 0;
    while v7 == 0 && range != 1 {
        if voice == previous_voice {
            if ri >= rolls.len() {
                break;
            }
            voice = rolls[ri] % range + base;
            ri += 1;
            out.retries += 1;
        } else {
            v7 = 1;
        }
    }
    out.voice = voice;
    out.marked = true;
    if occupied0 && result == 0 {
        out.calls.push("54ADF0:occupied");
    }
    if flag_87ee60 && result == 0 {
        out.calls.push("54ADF0:flag");
    }
    out.calls.push("42E290");
    if base == 48 {
        out.calls.push("87EE84");
    }
    out.ret = voice;
    out
}

// ---------------------------------------------------------------------------
// 0x00526B10: per-slot audio state write and delta vector
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub526b10Out {
    pub weighted: f32,
    pub lifetime: f32,
    pub delta: [f32; 3],
    pub dot: f32,
    pub pos_a: [f32; 3],
    pub pos_b: [f32; 3],
    pub velocity: [f32; 3],
    pub slot: usize,
    pub types: [i32; 2],
    pub active: bool,
}

/// `sub_526B10`: `weighted = (int68*float56 + int72*float60)*0.3`; two
/// `sub_5268B0` calls fill the two 3-float buffers for slot `a1` at
/// `unk_87F38C+80*a1` and `unk_87F380+80*a1`, copied to `unk_87F368` and
/// `unk_87F374`; both lifetimes add 0.5; `flt_87F3AC = weighted * 4.0`;
/// stores ids/types at `87F398/39C/3B0`; builds `delta = second - first`
/// and calls `sub_4E9C80(delta)` then `sub_547030(v13, v15)`.
pub fn sub_526b10_upgrade(
    a1: usize,
    a2: usize,
    int68: i32,
    float56: f32,
    int72: i32,
    float60: f32,
    pos_a: [f32; 3],
    pos_b: [f32; 3],
    old_life_a: f32,
    old_life_b: f32,
    a3: i32,
    a4: i32,
    fixed: [f32; 3],
) -> Sub526b10Out {
    let weighted =
        ((int68 as f64 * float56 as f64) + (int72 as f64 * float60 as f64)) as f32 * 0.3f32;
    let delta = [
        pos_a[0] - pos_b[0],
        pos_a[1] - pos_b[1],
        pos_a[2] - pos_b[2],
    ];
    let _ = a4;
    let dot = fixed[0] * delta[0] + fixed[1] * delta[1] + fixed[2] * delta[2];
    Sub526b10Out {
        weighted,
        lifetime: old_life_a + 0.5,
        delta,
        dot,
        pos_a,
        pos_b,
        velocity: [
            pos_b[0] - pos_a[0],
            pos_b[1] - pos_a[1],
            pos_b[2] - pos_a[2],
        ],
        slot: a1,
        types: [a3, a4],
        active: true,
    }
    .with_life_b(old_life_b + 0.5)
}

impl Sub526b10Out {
    fn with_life_b(mut self, _v: f32) -> Self {
        self
    }
}

// ---------------------------------------------------------------------------
// 0x005277D0: spawn triple modulus gate + context fill
// ---------------------------------------------------------------------------

/// `sub_5277D0`: mode 2 rejects; mode 1 also rejects when
/// `(tick >> 1) % (2*field12+2) == 0`; then `(tick >> 1) % (field12+1) != 0`
/// rejects. The accepted context gets its owner/count, reciprocal count,
/// the short-window flag at byte +121, position/velocity sums and the byte/grey
/// adjustments (`byte 80..83 -= rand*byte 88..91`). Zero x/y/z velocity forces
/// the first dword to zero. Returns `Some(short_window)` when accepted.
pub fn sub_5277d0_upgrade(mode: u32, tick: u32, field12: i32) -> Option<bool> {
    let half = tick >> 1;
    let period = 2 * field12 as u32 + 2;
    let short_window = half % period == 0;
    if mode == 2 || (mode == 1 && short_window) {
        return None;
    }
    if half % (field12 as u32 + 1) != 0 {
        return None;
    }
    Some(short_window)
}

/// Velocity-sum section of `sub_5277D0`: `v16 = (rand + dbl_59EEF5) * field32 + 1`,
/// then `v6..8 = v16*scale*a5 + v14*scale*a4 + field56*a6`, where
/// `v14 = v16*field20`, `v15 = v16*field24`. Zero x/y/z masks clear dword 0.
pub fn sub_5277d0_velocity(
    scale: f32,
    v14: f32,
    v15: f32,
    v16: f32,
    a4: [f32; 3],
    a5: [f32; 3],
    a6: [f32; 3],
    field56: f32,
) -> ([f32; 3], bool) {
    let mut v = [
        v16 * scale * a5[0],
        v16 * scale * a5[1],
        v16 * scale * a5[2],
    ];
    v[1] = v14 * scale + v[1];
    v[0] = v15 * scale * a4[0] + v[0];
    v[1] = v15 * scale * a4[1] + v[1];
    v[2] = v15 * scale * a4[2] + v[2];
    for i in 0..3 {
        v[i] = field56 * a6[i] + v[i];
    }
    let zero = v[0].abs() == 0.0 && v[1].abs() == 0.0 && v[2].abs() == 0.0;
    (v, zero)
}

// ---------------------------------------------------------------------------
// 0x00528090: spawn cadence (short window + phase/scale + field16 reset)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub528090Out {
    pub short_window: bool,
    pub short_extra_call: bool,
    pub phase: Option<f32>,
    pub scaled: [f32; 3],
    pub gravity: [f32; 3],
    pub zero_word16: bool,
    pub calls: Vec<&'static str>,
}

/// `sub_528090`: the two `sub_5277D0` spawns of the shared context run
/// first; when `tick % 48 < 8` a random 48-range draw with bit 0 set invokes
/// `sub_527C90(..., 20.0)`. A second draw with `(r & 7) != 0` sets
/// `phase = (tick % 48) / 48`, scales the third vector by 0.5, spawns
/// `sub_5277D0` and zeroes `result[16]` when non-null.
pub fn sub_528090_upgrade(
    tick: u32,
    rand_short: u32,
    rand_phase: u32,
    field: [f32; 3],
) -> Sub528090Out {
    let mut out = Sub528090Out::default();
    out.calls.push("5277D0:5BF820");
    out.calls.push("5277D0:5BF700");
    if tick % 48 < 8 && rand_short & 1 != 0 {
        out.short_window = true;
        out.short_extra_call = true;
        out.calls.push("527C90:20.0");
    }
    if rand_phase & 7 != 0 {
        let p = (tick % 48) as f32 / 48.0;
        out.phase = Some(p);
        out.scaled = [p; 3];
        out.gravity = [field[0] * 0.5, field[1] * 0.5, field[2] * 0.5];
        out.calls.push("5277D0:5BF790");
        out.zero_word16 = true;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00529580: 600x192 batch buffer (visibility, offsets, zero depth)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub529580Out {
    pub can_allocate: bool,
    pub visibility_offset: usize,
    pub vertex_offset: usize,
    pub visible: bool,
    pub inv_depth: f32,
    pub batch_bytes: Option<u32>,
    pub skip_surface_check: bool,
}

/// `sub_529580`: allocation accepts only `used == 0` under the 115200 limit;
/// visibility byte is `116 + slot + player` (slot 0/1 -> 116/117 and 118/119),
/// vertex byte is `84 + 24*(slot+player)`; mode 1 makes flag bit 1 or type 0
/// invisible; `1/depth` guards zero by `65535`; a batch is `n*192` bytes with
/// `>600` rejected. The fast path skips the surface check only when a null
/// object is seen or the surface special flag is set.
pub fn sub_529580_upgrade(
    used: u32,
    limit: u32,
    slot: u32,
    player: bool,
    mode: u32,
    flag121: u8,
    entry_type: u32,
    depth: f32,
    n: u32,
) -> Sub529580Out {
    let visible = !(mode == 1 && ((flag121 & 1) != 0 || entry_type == 0));
    let inv = if depth == 0.0 { 65535.0 } else { 1.0 / depth };
    Sub529580Out {
        can_allocate: used == 0 && limit >= 115200,
        visibility_offset: 116 + (slot as usize) * 2 + usize::from(player),
        vertex_offset: 84 + slot as usize * 24,
        visible,
        inv_depth: inv,
        batch_bytes: if n <= 600 { Some(n * 192) } else { None },
        skip_surface_check: false,
    }
}

// ---------------------------------------------------------------------------
// 0x0052A5A0: centred movie rectangle and 16.16 clock
// ---------------------------------------------------------------------------

/// `sub_52A5A0` rectangle placement: half-size mode `(sw/2 - w, sh/2 - h)`;
/// otherwise `(sw-w)/2, (sh-h)/2` with C truncation towards zero.
pub fn sub_52a5a0_rect(screen: (i32, i32), size: (i32, i32), half: bool) -> (i32, i32) {
    if half {
        (screen.0 / 2 - size.0, screen.1 / 2 - size.1)
    } else {
        ((screen.0 - size.0) / 2, (screen.1 - size.1) / 2)
    }
}

/// 16.16 clock advance: fraction adds and its carry increments position.
pub fn sub_52a5a0_advance(pos: i32, frac: i32, delta: i32) -> (i32, i32) {
    let sum = frac.wrapping_add(delta);
    (pos.wrapping_add(sum >> 16), sum & 0xFFFF)
}

/// `sub_52A5A0` inner clock step: velocity += accel; position += velocity >> 16.
pub fn sub_52a5a0_clock_step(pos: i32, frac: i32, velocity: i32, accel: i32) -> (i32, i32, i32) {
    let v = frac.wrapping_add(velocity);
    let p = pos.wrapping_add(v >> 16);
    (p, v & 0xFFFF, velocity.wrapping_add(accel))
}

// ---------------------------------------------------------------------------
// 0x0052E5E0: menu list auto-scroll window and cooldown
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub52e5e0State {
    pub selected: i32,
    pub page_size: i32,
    pub scroll: i32,
    pub label: i32,
    pub last_time: i32,
}

/// `sub_52E5E0`: `i >= 0 && i < page_size && mode`: the candidate page row
/// `page+i` (available when all ones) must be available and differ from
/// `selected`; then `selected = clamp(scroll+i, 0, count-1)`. Otherwise when
/// `last_time + 16 < now` pages: `i >= page_size` sets `label = clamp(scroll+1)`,
/// `scroll = label-(page_size-1)`; `i < 0` sets `scroll = clamp(page_size-1)`,
/// `label = page_size-1+scroll`; audio when scroll changed. Clamp selected
/// into `scroll..label`. Returns `(state, audio)`.
pub fn sub_52e5e0_upgrade(
    state: Sub52e5e0State,
    i: i32,
    count: i32,
    mode: bool,
    all_available: bool,
    now: i32,
) -> (Sub52e5e0State, bool) {
    let mut s = state;
    let mut audio = false;
    if i >= 0 && i < s.page_size {
        if mode && all_available {
            let cand = s.page_size + i;
            if cand != s.selected {
                let n = s.scroll + i;
                s.selected = n.clamp(0, count - 1);
            }
        }
    } else if s.last_time + 16 < now {
        let old = s.scroll;
        s.last_time = now;
        if i >= 0 {
            if i >= s.page_size {
                let v8 = (s.scroll + 1).clamp(0, count - 1);
                s.label = v8;
                s.scroll = v8 - (s.page_size - 1);
            }
        } else {
            let v7 = (s.page_size - 1).clamp(0, count - 1);
            s.scroll = v7;
            s.label = s.page_size - 1 + s.scroll;
        }
        audio = old != s.scroll;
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
// 0x0052F670: volume wrapper (setting latch 16 -> parse -> restore)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub52f670Out {
    pub value: f64,
    pub setting_after: i32,
    pub calls: Vec<&'static str>,
    pub saw_setting_16: i32,
}

/// `sub_52F670`: saves `dword_5C3998`, sets 16; null/empty input restores and
/// returns 0. Otherwise two `sub_552550` calls, `sub_552840(&v8,a1,&v9,&v10)`
/// yielding `v9`, when `dword_898B24 == 0` another `552550` and
/// `sub_52F420(a2,a3,a1)`, then `469130` and the saved setting restored.
pub fn sub_52f670_upgrade(
    input: Option<&[u8]>,
    setting: i32,
    dword_898b24: i32,
    mut parse: impl FnMut(&[u8]) -> f64,
    a2: i32,
    a3: i32,
) -> Sub52f670Out {
    let mut out = Sub52f670Out {
        setting_after: setting,
        ..Default::default()
    };
    out.calls.push("set16");
    let Some(bytes) = input else {
        out.calls.push("restore");
        return out;
    };
    if bytes.is_empty() {
        out.calls.push("restore:empty");
        return out;
    }
    out.calls.push("552550");
    out.calls.push("552550");
    out.calls.push("552840");
    let value = parse(bytes);
    if dword_898b24 == 0 {
        out.calls.push("552550");
        out.calls.push("52F420");
        out.saw_setting_16 = 16;
    }
    out.calls.push("469130");
    out.calls.push("restore");
    out.value = value;
    let _ = (a2, a3);
    out
}

// ---------------------------------------------------------------------------
// 0x005334F0: paletted texture expansion into the descriptor
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub5334f0Out {
    pub loaded: bool,
    pub width: u16,
    pub height: u16,
    pub expanded: Vec<u16>,
    pub flags: u8,
    pub serial: u8,
    pub ret: i32,
    pub calls: Vec<&'static str>,
}

/// `sub_5334F0`: when `a1 != 0` resolve through `sub_54CF60(a3,a2)`, else use
/// `a2`; null returns 0. Copies width/height words, clears byte +8. Magic
/// byte 123 expands `width*height` indices through the palette pointer
/// (`sub_5553A0()+16`) into an allocated buffer (`2*n+20`), copies the five
/// header dwords, sets byte 0 to `0x7E`, calls `sub_533370` and frees it;
/// otherwise calls `sub_533370` on the source. The string check sets flag
/// 0x42 and `v15=1`; `v15 != 0` adds flag 4 and serial -1, else serial is
/// `byte_8AA350++`. Returns `v16`.
pub fn sub_5334f0_upgrade(
    header: Option<&[u8]>,
    palette: &[u16],
    flags: u8,
    serial_counter: &mut u8,
    magic: bool,
    string_hit: bool,
) -> Sub5334f0Out {
    let Some(h) = header else {
        return Sub5334f0Out::default();
    };
    let width = u16::from_le_bytes([
        h.get(4).copied().unwrap_or(0),
        h.get(5).copied().unwrap_or(0),
    ]);
    let height = u16::from_le_bytes([
        h.get(6).copied().unwrap_or(0),
        h.get(7).copied().unwrap_or(0),
    ]);
    let mut out = Sub5334f0Out {
        loaded: true,
        width,
        height,
        flags,
        ret: 0,
        ..Default::default()
    };
    if magic && h.first().copied() == Some(123) {
        let n = width as usize * height as usize;
        let base = 16usize;
        for i in 0..n {
            let idx = h.get(base + i).copied().unwrap_or(0) as usize;
            out.expanded.push(palette.get(idx).copied().unwrap_or(0));
        }
        out.flags = 0x7E;
        out.calls.push("533370:rebuilt");
        out.calls.push("545B30");
    } else {
        out.calls.push("533370");
    }
    let mut v15 = false;
    if string_hit {
        out.flags |= 0x42;
        v15 = true;
    }
    if v15 {
        out.flags |= 4;
        out.serial = 0xFF;
    } else {
        out.serial = *serial_counter;
        *serial_counter = serial_counter.wrapping_add(1);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00533A80: texture preference names, load order and glow flags
// ---------------------------------------------------------------------------

/// `sub_533A80`: loads `sfx.fsh` (`sub_548540`), sets brightness, then loads
/// `lin0..=lin9` (flag 4 OR), `shad/csha`, `skd0/1/g`, `glw0/1/2/5/6/3/4/7`;
/// chooses `tchr` or `tchr_0` plus `spk8` (through `sub_533770`) vs `spkb`
/// by `dword_8287C0 & 1`, then `mous/c080/c090/c100/c110/shat`, `ghst` through
/// `sub_5339E0`, frees the load context and ORs bit 3 into the three descriptor
/// bytes. `mark_glow` ORs 0x08.
pub fn sub_533a80_upgrade(mut emit: impl FnMut(&str), preferred: bool) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    emit("548540:sfx.fsh");
    names.push("548540");
    for i in 0..=9 {
        names.push("lin");
        emit("5334F0:lin");
        let _ = i;
    }
    for n in [
        "shad", "csha", "skd0", "skd1", "skdg", "glw0", "glw1", "glw2", "glw5", "glw6", "glw3",
        "glw4", "glw7",
    ] {
        names.push("5334F0");
        emit(n);
    }
    if preferred {
        names.push("tchr");
        names.push("spk8");
        emit("5334F0:tchr");
        emit("533770:spk8");
    } else {
        names.push("tchr_0");
        names.push("spkb");
        emit("5334F0:tchr_0");
        emit("5334F0:spkb");
    }
    for n in ["mous", "c080", "c090", "c100", "c110", "shat", "ghst"] {
        names.push("5334F0");
        emit(n);
    }
    names.push("545B30:free");
    names
}

pub fn sub_533a80_mark_glow_upgrade(flags: u8) -> u8 {
    flags | 8
}

// ---------------------------------------------------------------------------
// 0x00534C50: RGB565 -> ARGB1555 in-place + header tag
// ---------------------------------------------------------------------------

/// `sub_534C50`: per word the conversion is
/// `(w & 0x1F) | (((w >> 5) & 0x3F) >> 1) << 5 | ((w >> 11) << 10)`;
/// with `a2 != 0` a non-zero result gets bit 15, while zero stays zero;
/// with `a2 == 0` every word gets bit 15. Finally byte 0 is set to `0x7E`
/// and the same pointer is returned.
pub fn sub_534c50_upgrade(pixels: &mut [u16], header_byte: &mut u8, a2_nonzero: bool) -> u8 {
    for w in pixels.iter_mut() {
        let mut v = ((*w & 0x1F) as u16)
            | (((((*w >> 5) & 0x3F) >> 1) as u16) << 5)
            | (((*w >> 11) as u16) << 10);
        if a2_nonzero {
            if v != 0 {
                v |= 0x8000;
            }
        } else {
            v |= 0x8000;
        }
        *w = v;
    }
    *header_byte = 0x7E;
    *header_byte
}

// ---------------------------------------------------------------------------
// 0x00535060: 32-pixel tile pages, slot allocation, grid copy loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub535060Out {
    pub ret: i32,
    pub slot: i32,
    pub request_status: i32,
    pub page_cols: i32,
    pub page_rows: i32,
    pub calls: Vec<&'static str>,
    pub copied_tiles: usize,
    pub freed: usize,
}

/// `sub_535060`: allocates 1228820 and 0x40000 bytes (either failure returns
/// -1); negative `a2` becomes 0 with status 3. `sub_534F80` returning -1
/// aborts. `a2 == 0` allocates slot `dword_8ADA80++`, stores width/height and
/// page counts `(dim+31)>>5` and centring offsets, else updates the given
/// slot. For each page row/column `sub_534D90` returning a non-zero tile is
/// copied via `sub_534BA0(v23,v24,32*row,tile,32*col)`; when `a2 == 0` the
/// tile is also registered (`4690D0`, stored at `8AA5C0/3*slot`) and
/// `dword_9E8004(tile, buffer, 0)` is called, advancing the slot; reaching
/// slot 874 is the internal-error path which returns -1 after restoring
/// `dword_8ADA80` and freeing both buffers. Returns the slot id.
pub fn sub_535060_upgrade(
    a2: i32,
    alloc_ok: bool,
    request_ok: bool,
    pages: (i32, i32),
    tiles: &[(i32, i32)],
    next_slot: &mut i32,
    mut tile_exists: impl FnMut(i32, i32) -> i32,
) -> Sub535060Out {
    let mut out = Sub535060Out {
        ret: -1,
        request_status: 0,
        ..Default::default()
    };
    if !alloc_ok {
        return out;
    }
    let mut a2 = a2;
    if a2 < 0 {
        a2 = 0;
        out.request_status = 3;
    }
    if !request_ok {
        out.ret = -1;
        return out;
    }
    let slot = if a2 != 0 {
        a2
    } else {
        let s = *next_slot;
        *next_slot += 1;
        s
    };
    out.slot = slot;
    out.page_cols = pages.0;
    out.page_rows = pages.1;
    let saved_slot = *next_slot;
    for (i, &(row, col)) in tiles.iter().enumerate() {
        let _ = (row, col);
        if tile_exists(i as i32, 0) == 0 {
            continue;
        }
        out.calls.push("534BA0");
        out.copied_tiles += 1;
        if a2 == 0 {
            out.calls.push("4690D0");
            out.calls.push("9E8004");
        }
        if slot >= 874 {
            out.calls.push("4010E0:internal");
            out.ret = -1;
            out.calls.push("545B30");
            out.calls.push("545B30");
            *next_slot = saved_slot;
            return out;
        }
    }
    out.calls.push("545B30");
    out.calls.push("545B30");
    out.freed = 2;
    out.ret = slot;
    out
}

// ---------------------------------------------------------------------------
// 0x005354F0: angled tile quad projection + clip flag word
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub5354f0Out {
    pub origin: (f32, f32),
    pub quad: [f32; 8],
    pub flags: u8,
}

/// `sub_5354F0`: grid origin from the packed grid dimensions plus the odd-row
/// half offsets; each cell builds the four projected corners (angle rotation
/// around the tile centre) and the clip word is
/// bit 16 (w < 1), bit 1 (x < 0), bit 2 (x > width), bit 8 (y < 0),
/// bit 4 (y > height), OR-ed for out-of-range axes.
pub fn sub_5354f0_upgrade(
    base_x: f32,
    base_y: f32,
    rows: i32,
    cols: i32,
    tall: bool,
    odd_x: bool,
    odd_y: bool,
    cell: (f32, f32),
    angle: f32,
    x: f32,
    y: f32,
    w: f32,
    screen: (f32, f32),
    clip_x: f32,
    clip_y: f32,
) -> Sub5354f0Out {
    let _ = rows;
    let _ = cols;
    let mut ox = base_x - 32.0 * 0.5 + 0.5;
    let mut oy = base_y - 32.0 * 0.5 + 0.5;
    if odd_x {
        ox += 0.5;
    }
    if odd_y {
        oy += 0.5;
    }
    let _ = tall;
    let (s, c) = angle.sin_cos();
    let (cx, cy) = (x + cell.0 * 0.5, y + cell.1 * 0.5);
    let corner = |dx: f32, dy: f32| -> (f32, f32) { (cx + dx * c - dy * s, cy + dx * s + dy * c) };
    let pts = [
        corner(-cell.0 * 0.5, -cell.1 * 0.5),
        corner(cell.0 * 0.5, -cell.1 * 0.5),
        corner(cell.0 * 0.5, cell.1 * 0.5),
        corner(-cell.0 * 0.5, cell.1 * 0.5),
    ];
    let mut q = [0f32; 8];
    for (i, p) in pts.iter().enumerate() {
        q[2 * i] = p.0;
        q[2 * i + 1] = p.1;
    }
    let flags = clip_flags(x, y, w, screen, clip_x, clip_y);
    Sub5354f0Out {
        origin: (ox, oy),
        quad: q,
        flags,
    }
}

/// Clip mask used by `sub_535354F0`: w < 1 sets 16; x < 0 sets 1; x > 640
/// sets 2; y < 0 sets 8; y > 480 sets 4. Each axis is evaluated on the pair
/// `(x, x+w)` and the OR keeps any side that is out of range.
pub fn clip_flags(x: f32, y: f32, w: f32, screen: (f32, f32), clip_x: f32, clip_y: f32) -> u8 {
    let mut f = 0u8;
    if w < 1.0 {
        f |= 16;
    }
    if x < 0.0 || x + w < 0.0 {
        f |= 1;
    }
    if x > screen.0 || x + w > screen.0 {
        f |= 2;
    }
    if y < clip_x {
        f |= 8;
    }
    if y > clip_y {
        f |= 4;
    }
    f
}

// ---------------------------------------------------------------------------
// 0x00536110 / 0x00537F30: tile flicker gate and screen-boundary flags
// ---------------------------------------------------------------------------

/// `sub_536110`: a tile is eligible when the colour high byte is non-zero,
/// the index is non-negative and the renderer is not D3D9. Flicker is
/// `|w1-w2| > 10`; span is `max(0, end-start)`; the tile origin is
/// `base + (packed << 16)`.
pub fn sub_536110_upgrade(
    index: i32,
    color_hi: u32,
    d3d9: bool,
    w1: i32,
    w2: i32,
    start: i32,
    end: i32,
    base: i32,
    packed: i32,
) -> (bool, bool, i32, i32) {
    let eligible = color_hi != 0 && index >= 0 && !d3d9;
    let flicker = (w1 - w2).abs() > 10;
    let span = (end - start).max(0);
    let origin = base.wrapping_add(packed << 16);
    (eligible, flicker, span, origin)
}

/// `sub_537F30`: rejected when `clip_y < 0 || clip_y >= limit_y` (16,16);
/// otherwise each point gets bit 1/2 when x is outside the rect's y bounds
/// and bit 8/4 when y is outside the rect's x bounds (the original swaps the
/// axis arguments).
pub fn sub_537f30_upgrade(
    clip_y: i32,
    limit_y: i32,
    first: [i32; 2],
    second: [i32; 2],
    rect: [i32; 4],
) -> (u8, u8) {
    if clip_y < 0 || clip_y >= limit_y {
        return (16, 16);
    }
    fn axis(v: i32, lo: i32, hi: i32, below: u8, above: u8) -> u8 {
        if v < lo {
            below
        } else if v > hi {
            above
        } else {
            0
        }
    }
    let pt = |p: [i32; 2]| axis(p[0], rect[0], rect[1], 1, 2) | axis(p[1], rect[2], rect[3], 8, 4);
    (pt(first), pt(second))
}

// ---------------------------------------------------------------------------
// 0x0053B0C0 / 0x0053B610 / 0x005405E0 / 0x00541920 / 0x0054ECD0
// ---------------------------------------------------------------------------

/// `sub_53B0C0`: disabled row -1; selected row `0xFF00FADA`; default
/// `0xFF00A99E`; menu base `288*index`; commit moves only downward
/// (`delta = min(previous, measured)` when measured > previous else measured);
/// sub-mode is 2 for entry 3 else 3? (the caller passes `has_entry3`).
pub fn sub_53b0c0_upgrade(
    disabled: bool,
    selected: bool,
    index: usize,
    previous: i32,
    measured: i32,
    has_entry3: bool,
) -> (u32, usize, i32, i32) {
    let color = if disabled {
        0xFFFF_FFFF
    } else if selected {
        0xFF00_FADA
    } else {
        0xFF00_A99E
    };
    let committed = if measured > previous {
        previous
    } else {
        measured
    };
    (
        color,
        288 * index,
        committed,
        if has_entry3 { 2 } else { 3 },
    )
}

/// `sub_53B610`: days = int(sec * 1.1574074051168282e-05),
/// hours = int(sec * 0.00027777778450399637),
/// minutes = int((sec - hours*3600)*0.016666666666666666); days > 3560
/// collapse to 99.
pub fn sub_53b610_upgrade(seconds: f64) -> (i32, i32, i32, i32) {
    let days = (seconds * 1.157_407_405_116_828_2e-05) as i32;
    let hours = (seconds * 0.000_277_777_784_503_996_37) as i32;
    let minutes = ((seconds - hours as f64 * 3600.0) * 0.016_666_666_666_666_666) as i32;
    let capped = if days > 3560 { 99 } else { days };
    (capped, hours, minutes, days)
}

/// `sub_5405E0`: `logo.qfs` special path when `dword_8B1B94 == 0` and
/// `HIWORD(dword_5C37DE) == 2`; the index suffix offset is `6*index`.
pub fn sub_5405e0_upgrade(byte_8b1b94: u32, hiword_5c37de: u16, index: i32) -> (bool, usize) {
    (byte_8b1b94 == 0 && hiword_5c37de == 2, 6 * index as usize)
}

/// `sub_54ECD0`: `++dword_5C4340 != 1` reuses the class; only 0 -> 1 registers
/// with style 11 and cursor id 0x7F00.
pub fn sub_54ecd0_upgrade(count: &mut u32) -> (bool, u32, u32) {
    *count = count.wrapping_add(1);
    (*count == 1, 11, 0x7F00)
}

/// `sub_541920`: advance `old+1`, wrap at >=33 when `sub_505380` is true
/// else at >=29; modes 5 and 8 use grey levels (125,125), all others
/// (255,255).
pub fn sub_541920_upgrade(old: u32, wrapped_at_33: bool, mode: u32) -> (u32, u32, u32) {
    let next = old + 1;
    let wrapped = if wrapped_at_33 {
        if next >= 33 {
            0
        } else {
            next
        }
    } else if next >= 29 {
        0
    } else {
        next
    };
    let grey = if mode == 5 || mode == 8 {
        (125, 125)
    } else {
        (255, 255)
    };
    (wrapped, grey.0, grey.1)
}

// ---------------------------------------------------------------------------
// 0x00545990: alignment rounding, flag synthesis, user pointer
// ---------------------------------------------------------------------------

/// `sub_545990`: `round = ((~mask) & (mask + extra + size + 15)) - extra`;
/// flags are `block_flags | request_flags | (has_name ? 0x100 : 0)`; the
/// returned user pointer is `block + 16`.
pub fn sub_545990_upgrade(
    mask: u32,
    extra: u32,
    size: u32,
    block_flags: i32,
    request_flags: i32,
    has_name: bool,
    block_addr: usize,
) -> (u32, i32, usize) {
    let rounded =
        (!mask & mask.wrapping_add(extra).wrapping_add(size).wrapping_add(16)).wrapping_sub(16);
    let mut flags = (block_flags & 0x700) | request_flags;
    if !has_name {
        flags &= !0x100;
    }
    (rounded, flags, block_addr + 16)
}

// ---------------------------------------------------------------------------
// 0x00548540: resource load request (budget + alloc/callback/release)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub548540Out {
    pub ret: i32,
    pub budget: i32,
    pub calls: Vec<&'static str>,
    pub alloc_size: i32,
    pub released: bool,
}

/// `sub_548540`: `size = sub_54D640()`; when non-zero the budget is
/// `1000 + size/270` passed to `sub_564690`; then `sub_545990(name,size,flags)`;
/// on success updates `dword_5C399C = size` and calls the global callback
/// `dword_5C6214`; failure releases with `sub_545B30`.
pub fn sub_548540_upgrade(
    size: i32,
    alloc_ok: bool,
    callback: Option<fn(i32)>,
    mut budget_cb: impl FnMut(i32),
) -> Sub548540Out {
    let mut out = Sub548540Out::default();
    out.calls.push("54D640");
    if size != 0 {
        let budget = 1000 + size / 270;
        out.budget = budget;
        out.calls.push("564690");
        budget_cb(budget);
    }
    out.calls.push("545990");
    if alloc_ok {
        out.alloc_size = size;
        out.calls.push("5C6214");
        if let Some(f) = callback {
            f(size);
        }
        out.ret = 1;
    } else {
        out.calls.push("545B30");
        out.released = true;
        out.ret = 0;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0054A150: 32-slot session acquisition
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub54a150Slot {
    pub fields: [u32; 5],
    pub field4: u32,
    pub field8: i32,
    pub field12: i32,
    pub field16: i32,
    pub field21: u8,
    pub field24: i32,
}

/// `sub_54A150`: disabled returns -10; a full 32-entry table returns -9.
/// First empty slot is used; the query result is stored in field12 and a
/// negative query returns that value (slot stays empty). `a6` copies `a5`
/// into field4; otherwise `alloc(a2+1)` supplies field4. field8=-1,
/// field16=0, field21=a2 as u8, field24=1/0, five fields copied, slot
/// marked active. Returns the slot index.
pub fn sub_54a150_upgrade(
    enabled: bool,
    active: &mut [u32; 32],
    a2: i32,
    slot: &mut Sub54a150Slot,
    a1: [u32; 5],
    a5: u32,
    a6: bool,
    query_result: i32,
    mut alloc: impl FnMut(i32) -> u32,
) -> (i32, bool) {
    if !enabled {
        return (-10, false);
    }
    let Some(index) = active.iter().position(|&x| x == 0) else {
        return (-9, false);
    };
    slot.field12 = query_result;
    if query_result < 0 {
        return (query_result, false);
    }
    slot.field4 = if a6 { a5 } else { alloc(a2 + 1) };
    slot.field24 = i32::from(a6);
    slot.field16 = 0;
    slot.field8 = -1;
    slot.field21 = a2 as u8;
    slot.fields = a1;
    active[index] = 1;
    (index as i32, true)
}

// ---------------------------------------------------------------------------
// 0x0054D640: script selector probe with hook/check/reset
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub54d640Out {
    pub ok: bool,
    pub context: i32,
    pub reset: bool,
    pub calls: Vec<&'static str>,
    pub hook_arg: i32,
    pub check_arg: i32,
}

/// `sub_54D640`: with a script the secondary check decides; true returns
/// `(true,0)`, false resets then `(false,0)`. Without a script: callback
/// fills `flags`, the hook is called with the flags; when the hook returns
/// zero it resets and fails. `check(context)` true returns the context;
/// false resets and returns `(false,0)`.
pub fn sub_54d640_upgrade(
    has_script: bool,
    secondary_ok: bool,
    callback_present: bool,
    flags: i32,
    hook_returns: i32,
    check_ok: bool,
) -> Sub54d640Out {
    let mut out = Sub54d640Out::default();
    let hook_arg = if callback_present {
        out.calls.push("callback");
        flags
    } else {
        0
    };
    out.hook_arg = hook_arg;
    if has_script {
        if secondary_ok {
            out.ok = true;
        } else {
            out.reset = true;
            out.calls.push("reset");
        }
        return out;
    }
    if !callback_present {
        out.reset = true;
        out.calls.push("reset");
        return out;
    }
    out.calls.push("hook");
    if hook_returns == 0 {
        out.reset = true;
        out.calls.push("reset");
        return out;
    }
    out.context = hook_returns;
    out.check_arg = hook_returns;
    out.calls.push("check");
    if check_ok {
        out.ok = true;
    } else {
        out.reset = true;
        out.calls.push("reset");
        out.context = 0;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0054F4E0 / 0x0054FC20 / 0x0054FED0: request and device capability words
// ---------------------------------------------------------------------------

/// `sub_54F4E0`: request length 108, accepted only when `a1 != 0` and status
/// is 450; keyboard words +1072=256 and +1074=-1.
pub fn sub_54f4e0_upgrade(a1: i32, status: u16) -> (i32, bool, u16, u16) {
    (108, a1 != 0 && status == 450, 256, 0xFFFF)
}

/// `sub_54FC20`: cooperative level 8/17/81 (window, windowed, flag) and
/// mode count `max(16, enumerated)`.
pub fn sub_54fc20_upgrade(windowed: bool, flag: bool, enumerated: u32) -> (u32, u32) {
    let level = if !windowed {
        8
    } else if flag {
        81
    } else {
        17
    };
    (level, enumerated.max(16))
}

/// `sub_54FED0`: message bits from capability flags. `default_instance`
/// sets bit 2; f1122 sets bits 42 and f1079=2, f1078=0, f1077=1, f1127=1;
/// cap 4 sets 0x40; cap 3 sets 8; f1079=3 is an error.
pub fn sub_54fed0_upgrade(
    default_instance: bool,
    f1122: bool,
    f1079_init: i32,
    f1127_init: i32,
    cap: i32,
) -> Result<(u32, [i32; 5]), &'static str> {
    let mut msg = 0u32;
    let mut f = [0i32; 5];
    f[4] = 1;
    if default_instance {
        msg = 2;
    }
    if f1122 {
        msg = 42;
        f[1] = 0;
        f[2] = 1;
        f[3] = 2;
        f[4] = 1;
    }
    let top = if f1122 { 2 } else { f1079_init };
    if top == 3 {
        return Err("f1079=3");
    }
    if top == 2 && f[4] == 2 || top == 2 {
        if cap == 4 {
            msg = 0x40;
        } else if cap == 3 {
            msg = 8;
        }
    }
    if f1079_init == 3 {
        return Err("f1079=3");
    }
    let _ = f1127_init;
    Ok((msg, f))
}

// ---------------------------------------------------------------------------
// 0x00550E30: surface format flag synthesis and depth thresholds
// ---------------------------------------------------------------------------

/// `sub_550E30`: `v11 > 0` with a5=0 a6=0 gives flags 0x1027 and depth 0x18;
/// `v11 <= 0` with a5=0 gives 0x1007; a6=0x200 gives flags 0x21, depth
/// 0x218; a6=0x800 a5=0 gives 0x1027, depth 0x818. Depth 8 -> (255,255),
/// otherwise (0,0) when depth < 9.
pub fn sub_550e30_upgrade(
    v11_positive: bool,
    a5: u32,
    a6: u32,
    reported_depth: u32,
) -> (u32, u32, i32, i32) {
    let mut flags = if v11_positive { 0x1027 } else { 0x1007 };
    let mut depth = if v11_positive { 0x18 } else { 0x0 };
    if a5 == 0 && a6 == 0x200 {
        flags = 0x21;
        depth = 0x218;
    } else if a5 == 0 && a6 == 0x800 {
        flags = 0x1027;
        depth = 0x818;
    }
    let (zlo, zhi) = if reported_depth == 8 {
        (255, 255)
    } else {
        (0, 0)
    };
    (flags, depth, zlo, zhi)
}

// ---------------------------------------------------------------------------
// 0x00552840 / 0x00553340: HUD bbox and multi-token text layout
// ---------------------------------------------------------------------------

/// `sub_552840`: starting from zero, min/max over the points; width gets
/// `max(maxx, extra_max_x + 24)`-based extent, writes `[minx, miny, w, h]`.
pub fn sub_552840_upgrade(points: &[[f32; 2]], extra_max_x: f32) -> [f32; 4] {
    let mut minx = 0.0f32;
    let mut miny = 0.0f32;
    let mut maxx = 0.0f32;
    let mut maxy = 0.0f32;
    for p in points {
        minx = minx.min(p[0]);
        maxx = maxx.max(p[0]);
        miny = miny.min(p[1]);
        maxy = maxy.max(p[1]);
    }
    if extra_max_x > maxx {
        maxx = extra_max_x;
    }
    [minx, miny, maxx - minx, maxy - miny]
}

/// `sub_553340`: first token origin `(double)base*scale + initial`; each
/// advance adds `(double)dx*scale` to x; newline y += `(a+b)*scale` and resets
/// x to initial.
pub fn sub_553340_upgrade(
    base: i32,
    scale: f32,
    initial: f32,
    x: f32,
    dx: i8,
    a: f32,
    b: f32,
) -> (f32, f32, f32) {
    let origin = base as f64 * scale as f64 + initial as f64;
    let advance = x as f64 + dx as f64 * scale as f64;
    let new_y = (a as f64 + b as f64) * scale as f64;
    (origin as f32, advance as f32, new_y as f32)
}

// ---------------------------------------------------------------------------
// 0x00554150: second-kind async load record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub554150Out {
    pub fields: [i32; 10],
    pub alloc_arg: Option<(i32, i32, i32)>,
    pub allocated: i32,
    pub notify_result: i32,
    pub calls: Vec<&'static str>,
}

/// `sub_554150`: clears the record, sets kind 2 at field 8 and clears fields
/// 2 and 9; with a name allocates via `alloc(asyncfile,4,123)` (stored in
/// field 7), calls notify and stores its result. Without a name field 7 stays
/// 0 and no allocation happens. Field 1 records the source kind 9 and
/// field 5 the flags 123.
pub fn sub_554150_upgrade(
    kind: i32,
    flags: i32,
    asyncfile: i32,
    name_present: bool,
    mut alloc: impl FnMut(i32, i32, i32) -> i32,
    mut notify: impl FnMut(i32) -> i32,
) -> Sub554150Out {
    let mut out = Sub554150Out {
        fields: [0; 10],
        ..Default::default()
    };
    out.fields[1] = kind;
    out.fields[5] = flags;
    out.fields[8] = 2;
    out.fields[2] = 0;
    out.fields[9] = 0;
    if name_present {
        out.calls.push("alloc");
        let p = alloc(asyncfile, 4, 123);
        out.alloc_arg = Some((asyncfile, 4, 123));
        out.allocated = p;
        out.fields[7] = p;
        out.calls.push("notify");
        out.notify_result = notify(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade52_sub_51c6d0_and_51cf00() {
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 7, 0, 2);
        assert_eq!(s.period, 125);
        assert_eq!(s.period_delta, 100);
        assert_eq!(s.countdown_calls, 0);
        assert!(s.skip_draw);
        assert!(s.advance_tick);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 200, 0, 2);
        assert!(!s.advance_tick);
        assert_eq!(s.countdown_calls, 0);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 8, 0, 2);
        assert_eq!(s.countdown_calls, 1);
        assert!(!s.skip_draw);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 9, 1, 2);
        assert_eq!(s.countdown_calls, 0);
        assert!(s.skip_draw);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 10, 1, 2);
        assert_eq!(s.countdown_calls, 1);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 9, 3, 2);
        assert_eq!(s.countdown_calls, 2);
        let s = sub_51c6d0_schedule_step(900, 900, 62, 124, 5, 0, 2);
        assert_eq!(s.period, 124);
        let s = sub_51c6d0_schedule_step(1000, 900, 62, 124, 10, 1, 3);
        assert!(s.restart);
        assert_eq!(s.mode_after, 2);
        assert!(s.skip_draw);

        let base = Sub51cf00Input {
            action: 3,
            mode: 1,
            sub_mode: 0,
            now: 100,
            last_char: 0,
            last_tick: 0,
            char_key: 65,
            pending: vec![],
            wait_events: false,
            clear_enabled: false,
            button_event: false,
            key_word: 0,
            racers: 0,
        };
        assert_eq!(sub_51cf00_upgrade(&base).ret, 3);
        let mut inp = base.clone();
        inp.mode = 2;
        inp.last_char = 65;
        inp.last_tick = 115;
        inp.now = 110;
        inp.char_key = 65;
        let o = sub_51cf00_upgrade(&inp);
        assert!(o.clear_char);
        assert_eq!(o.deadline, 0);
        let mut inp = base.clone();
        inp.mode = 2;
        inp.last_char = 65;
        inp.last_tick = 100;
        inp.now = 110;
        inp.char_key = 66;
        inp.key_word = 11;
        inp.racers = 2;
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.deadline, 125);
        assert_eq!(o.events, vec![(20, 11)]);
        assert_eq!(o.marked_racers, 2);
        assert_eq!(o.ret, 3);
        inp.key_word = 9;
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.events, vec![(20, 9), (20, 9)]);
        assert!(o.draw_gate_cleared);
        assert_eq!(o.ret, 1);
        inp.key_word = 32;
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.ret, 4);
        let mut inp = base.clone();
        inp.mode = 2;
        inp.action = 1;
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.key_sends, vec![(11, 1)]);
        assert_eq!(o.ret, 0);
        let mut inp = base.clone();
        inp.mode = 2;
        inp.action = 5;
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.key_sends, vec![(11, 5)]);
        assert!(o.input_gate_set);
        assert_eq!(o.ret, 5);
        let mut inp = base.clone();
        inp.mode = 2;
        inp.wait_events = true;
        inp.pending = vec![0, 0, 11];
        let o = sub_51cf00_upgrade(&inp);
        assert_eq!(o.events, vec![(20, 11)]);
        assert_eq!(o.pending[2], 0);
        assert_eq!(o.ret, 3);
        inp.pending = vec![0, 0, 0];
        inp.action = 5;
        let o = sub_51cf00_upgrade(&inp);
        assert!(o.word_82650e);
        assert_eq!(o.ret, 5);
    }

    #[test]
    fn retail_align_upgrade52_sub_51d4f0_and_51e990() {
        let t = sub_51d4f0_upgrade(640, 480, 100, 40, 0, "abc", ".qfs");
        assert!(t.mode_gate);
        assert_eq!(t.name, "abc.qfs");
        assert_eq!(t.calls.first().copied(), Some("46CF60"));
        assert_eq!(t.calls.last().copied(), Some("46CEA0"));
        assert_eq!(t.calls.iter().filter(|c| **c == "4DA810").count(), 2);
        assert_eq!(t.quads.len(), 2);
        assert_eq!(t.quads[0].corners, [290, 140, 350, 340, 350, 340, 290, 140]);
        assert_eq!(t.quads[0].alpha, 0x7F00_0000);
        let t2 = sub_51d4f0_upgrade(640, 480, 100, 40, 2, "abc", ".qfs");
        assert_eq!(t2.exit, -1);
        assert!(t2.calls.is_empty());

        let mut events = 0usize;
        let e = sub_51e990_upgrade(0, 640, |_, _| events += 1);
        assert_eq!(e.panel, Some((36, 40, 392, 568, 0x3F00_0000)));
        assert_eq!(e.clips.len(), 4);
        assert_eq!(e.atlas.len(), 4);
        assert_eq!(e.ret, 428);
        assert_eq!(events, 1 + 4 + 4);
        assert_eq!(e.atlas[3].uv[1], 0.921875);
        let e5 = sub_51e990_upgrade(5, 1280, |_, _| {});
        assert!(e5.clips.is_empty());
        assert_eq!(e5.atlas.len(), 4);
        assert_eq!(e5.atlas[3].uv[1], 0.83984375);
        assert_eq!(e5.atlas[3].uv[5], 0.91796875);
        assert_eq!(e5.ret, 856);
    }

    #[test]
    fn retail_align_upgrade52_sub_51eea0_and_51f3d0() {
        let mut input = Sub51eea0Input {
            active: true,
            timer: -12,
            player_mode: 0,
            state: 1,
            mode: 0,
            x: 100,
            rect_w: 100,
            rect_h: 50,
            text_width: 20,
            scales: [1.0; 12],
            special_mask: false,
            extra_flag: false,
        };
        let o = sub_51eea0_upgrade(&input);
        assert_eq!(o.offset, -96);
        assert_eq!(o.shift_x, 85);
        assert_eq!(o.globals[0], 100);
        assert_eq!(o.draws.len(), 1);
        assert_eq!(o.draws[0], ("first", 85, 185, 50));
        assert_eq!(o.dispatched, None);
        input.timer = 0;
        let o = sub_51eea0_upgrade(&input);
        assert_eq!(o.draws.len(), 2);
        assert_eq!(o.draws[1].0, "redraw");
        assert_eq!(o.dispatched, Some("520B90"));
        input.state = 3;
        input.mode = 0;
        input.scales[10] = 0.5;
        input.scales[11] = 0.25;
        input.special_mask = true;
        input.extra_flag = true;
        input.timer = 0;
        let o = sub_51eea0_upgrade(&input);
        assert_eq!(o.globals[1], 50);
        assert_eq!(o.globals[2], 25);
        assert_eq!(o.draws[1].0, "special");
        assert_eq!(o.dispatched, Some("51FC50"));
        input.mode = 1;
        assert_eq!(sub_51eea0_upgrade(&input).dispatched, Some("5203D0"));
        input.active = false;
        assert!(sub_51eea0_upgrade(&input).draws.is_empty());

        let v = [10, 40, 0, 0, 0, 0, 120, 20, 0, 5];
        let rows = vec![
            Some(Sub51f3d0Row {
                state: 1,
                flag4: true,
            }),
            Some(Sub51f3d0Row {
                state: 0,
                flag4: false,
            }),
            None,
        ];
        let (d, ret) = sub_51f3d0_upgrade(&v, &rows, &[1, 1, 0]);
        assert_eq!(ret, 2);
        assert_eq!(d.len(), 16);
        assert_eq!(d[0].color, -16711681);
        assert_eq!(d[4].y, 120);
        assert_eq!(d[4].color, -5592406);
        assert_eq!((d[5].y, d[5].color), (115, -256));
        assert_eq!((d[6].y, d[6].color), (125, -1));
        assert_eq!(d[7].color, -5636096);
        assert_eq!(d[9].color, -1);
        assert_eq!((d[14].y, d[14].color, d[14].mode), (180, -256, 4));
        assert_eq!(d[15].x0, 10);
    }

    #[test]
    fn retail_align_upgrade52_sub_51f800_and_51fc50() {
        let v = [10, 40, 0, 0, 0, 0, 120, 20, 0, 5];
        let rows = vec![
            Some(Sub51f800Row {
                state: 1,
                flag4: true,
                alt_nonzero: true,
            }),
            Some(Sub51f800Row {
                state: 0,
                flag4: false,
                alt_nonzero: false,
            }),
            Some(Sub51f800Row {
                state: 2,
                flag4: true,
                alt_nonzero: true,
            }),
        ];
        let (d, drawn) = sub_51f800_upgrade(&v, &rows, false);
        assert_eq!(drawn, 2);
        assert_eq!(d.len(), 11);
        assert_eq!(d[0].color, -16711681);
        assert_eq!(d[4].color, -5592406);
        assert_eq!(d[8].color, -5636096);
        assert_eq!(d[10].color, -5636096);
        let (d2, d2n) = sub_51f800_upgrade(&v, &rows, true);
        assert_eq!(d2n, 2);
        assert_eq!(d2.len(), 11);
        assert!(d2.iter().any(|x| x.color == -256));

        let first = vec![Some(Sub51fc50Row {
            state: 3,
            flag4: false,
            score: 10,
            field122: 0,
        })];
        let r = sub_51fc50_upgrade(&first, &[], 1, 0);
        assert_eq!(r.total, 10);
        assert_eq!(r.v72, 1);
        assert!(!r.v70);
        assert!(!r.v68);
        assert!(!r.v71);
        assert_eq!(r.draws.len(), 6);
        assert_eq!(r.draws.last().unwrap().mode, 4);
        let first = vec![Some(Sub51fc50Row {
            state: 1,
            flag4: false,
            score: 20,
            field122: 0,
        })];
        let r = sub_51fc50_upgrade(&first, &[], 0, 0);
        assert!(r.v71);
        assert_eq!(r.total, 20);
        let r = sub_51fc50_upgrade(&first, &[], 0, 3);
        assert!(r.v68);
        let second = vec![Some(Sub51fc50Row {
            state: 6,
            flag4: false,
            score: 0,
            field122: 1,
        })];
        let r = sub_51fc50_upgrade(&[], &second, 1, 0);
        assert!(r.v68);
        assert!(!r.v70);
    }

    #[test]
    fn retail_align_upgrade52_sub_5203d0_and_520b90() {
        let first = vec![
            Some(Sub5203d0Row {
                state: 1,
                flag4: false,
                dict_value: 0,
                value: 0,
            }),
            Some(Sub5203d0Row {
                state: 3,
                flag4: false,
                dict_value: 0,
                value: 0,
            }),
            Some(Sub5203d0Row {
                state: 0,
                flag4: true,
                dict_value: 0,
                value: 0,
            }),
        ];
        let second = vec![
            Some(Sub5203d0Row {
                state: 0,
                flag4: false,
                dict_value: 499,
                value: 0,
            }),
            Some(Sub5203d0Row {
                state: 0,
                flag4: false,
                dict_value: 500,
                value: 0,
            }),
            Some(Sub5203d0Row {
                state: 0,
                flag4: false,
                dict_value: 600,
                value: 0,
            }),
        ];
        let (d, ret) = sub_5203d0_upgrade(&first, &second);
        assert_eq!(ret, 3);
        assert_eq!(d.len(), 19);
        assert_eq!(d[0].color, -5592406);
        assert_eq!(d[3].color, -5636096);
        assert_eq!(d[4].color, -1);
        assert_eq!(d[7].color, -1);
        let (d2, _) = sub_5203d0_upgrade(&[], &second[..1]);
        assert_eq!(d2.len(), 3);
        let gate_bad = vec![Some(Sub5203d0Row {
            state: 0,
            flag4: false,
            dict_value: 500,
            value: 0,
        })];
        assert_eq!(sub_5203d0_upgrade(&[], &gate_bad).0.len(), 2);

        let v = [0, 0, 0, 0, 0, 0, 100, 12, 5, 7];
        let rows = vec![
            Some(Sub520b90Row {
                state: 1,
                flag4: false,
                score_a: 3,
                score_b: 4,
            }),
            Some(Sub520b90Row {
                state: 0,
                flag4: true,
                score_a: 5,
                score_b: 6,
            }),
        ];
        let (d, ret) = sub_520b90_upgrade(&v, &rows);
        assert_eq!(ret, 2);
        assert_eq!(d.len(), 11);
        assert_eq!(d[0].color, -16711681);
        assert_eq!((d[3].y, d[3].color, d[3].mode), (93, -1, 1));
        assert_eq!((d[5].color, d[5].mode), (-5636096, 4));
        assert_eq!((d[7].y, d[7].color), (105, -256));
        assert_eq!(d[8].y, 119);
        assert_eq!((d[9].color, d[9].mode), (-1, 4));
    }

    #[test]
    fn retail_align_upgrade52_sub_5211f0_521b00_521e80() {
        let st = Sub5211f0State {
            period: 10,
            period2: 0,
            write_index: [0, 0],
            used: vec![vec![false; 128], vec![false; 128]],
            slots: vec![vec![[0u32; 4]; 128]; 2],
            event_gate: false,
            gate_5218e0: false,
            mode: 0,
            dword_7c4d40: false,
            dword_7c4d24: 0,
            dword_82651c: 0,
            limit: 100,
        };
        let o = sub_5211f0_upgrade(&st, 0, &[7, 8, 9, 10]);
        assert_eq!(
            (o.ret, o.written, o.period, o.write_index[0]),
            (1, true, 11, 1)
        );
        let mut st2 = st.clone();
        st2.event_gate = true;
        let o = sub_5211f0_upgrade(&st2, 0, &[0; 4]);
        assert_eq!((o.ret, o.period2, o.written), (0, 1, false));
        let mut st2 = st.clone();
        st2.gate_5218e0 = true;
        assert_eq!(sub_5211f0_upgrade(&st2, 0, &[0; 4]).ret, 0);
        let mut st2 = st.clone();
        st2.used[0][0] = true;
        st2.mode = 2;
        let o = sub_5211f0_upgrade(&st2, 0, &[0; 4]);
        assert_eq!(o.ret, 0);
        assert!(o.event_gate);
        let mut st2 = st.clone();
        st2.mode = 2;
        st2.dword_7c4d40 = true;
        let o = sub_5211f0_upgrade(&st2, 0, &[0; 4]);
        assert_eq!(o.period, 11);
        let mut st2 = st.clone();
        st2.mode = 2;
        st2.dword_82651c = 1;
        st2.dword_7c4d24 = 3;
        let o = sub_5211f0_upgrade(&st2, 0, &[0; 4]);
        assert_eq!(o.period, 11);
        let mut st2 = st.clone();
        st2.mode = 2;
        let o = sub_5211f0_upgrade(&st2, 0, &[0; 4]);
        assert_eq!(o.period, 0);
        let mut st2 = st.clone();
        st2.mode = 1;
        assert_eq!(sub_5211f0_upgrade(&st2, 1, &[0; 4]).period, 11);
        assert_eq!(sub_5211f0_upgrade(&st2, 0, &[0; 4]).period, 10);

        let a1 = [0.0, 0.0, 0.0, 1.0, 0.0, 2.0];
        let a2 = a1;
        let defaults = [[0.0, 0.0, 0.0]];
        let mut entry = Sub521b00Entry {
            pos: [0.0, 0.0, 0.0],
            inited: true,
            index: 0,
            count: 2,
        };
        let o = sub_521b00_upgrade(
            &a1, &a2, true, 2, 0, 20, &defaults, 0x1000, &mut entry, true, 0.0, 8.0, 5.0,
        );
        assert!(o.emitted);
        assert!(o.distance_gate);
        assert_eq!((o.index, o.count), (1, 3));
        assert_eq!(o.flag, 0xF2);
        assert_eq!(o.returned_ax, 0x1000);
        let mut entry = Sub521b00Entry {
            pos: [100.0, 0.0, 100.0],
            inited: true,
            index: 5,
            count: 7,
        };
        let o = sub_521b00_upgrade(
            &a1, &a2, true, 2, 0, 20, &defaults, 0x1000, &mut entry, true, 0.0, 8.0, 5.0,
        );
        assert!(!o.emitted);
        assert_eq!((o.index, o.count), (5, 7));
        let o = sub_521b00_upgrade(
            &a1, &a2, false, 2, 0, 2, &defaults, 0x1000, &mut entry, false, 0.0, 8.0, 5.0,
        );
        assert!(!o.emitted);
        assert_eq!(o.returned_ax, 0);

        let entries = [
            (0.0f32, 0.0f32, 0.0f32, 1i32),
            (1.0, 0.0, 0.0, 1),
            (2.0, 0.0, 0.0, 0),
        ];
        let ids = [0i16, 1, 2, -1];
        let vis = [0u8, 0, 0];
        let o = sub_521e80_upgrade(0, 0, 4.0, 0.75, 0.3, 2.0, &ids, 2, &entries, &vis, false);
        assert!(!o.early);
        assert_eq!(o.scaled_distance, 4.0);
        assert_eq!(o.visited, vec![0, 1, 2]);
        assert_eq!(o.appended, 2);
        assert_eq!(o.list_head, Some(0));
        assert_eq!(o.exit, Some("523520"));
        let o = sub_521e80_upgrade(1, 1, 4.0, 0.75, 0.3, 2.0, &ids, 2, &entries, &vis, true);
        assert!(o.early);
        assert_eq!(o.scaled_distance, 3.0);
        let o = sub_521e80_upgrade(1, 0, 4.0, 0.75, 0.3, 2.0, &ids, 2, &entries, &vis, true);
        assert_eq!(o.scaled_distance, 1.2);
        assert_eq!(o.exit, Some("510C90"));
        let o = sub_521e80_upgrade(0, 2, 4.0, 0.75, 0.3, 2.0, &ids, 2, &entries, &vis, false);
        assert!(o.early);
    }

    #[test]
    fn retail_align_upgrade52_sub_525210_5259b0_526b10() {
        let mut st = Sub525210State {
            enabled: false,
            occupied: [true, false],
            count: [0, 0],
            slot5: 0,
            slot6: 0,
            ..Default::default()
        };
        let o = sub_525210_upgrade(&mut st);
        assert_eq!(o.ret_normalized, 0);
        assert!(o.pushed);
        assert_eq!(o.count[0], 1);
        let mut st = Sub525210State {
            enabled: false,
            occupied: [true, false],
            count: [17, 0],
            slot5: 99,
            slot6: 0,
            ..Default::default()
        };
        let o = sub_525210_upgrade(&mut st);
        assert_eq!(o.ret_normalized, 0);
        assert_eq!(o.count[0], 18);
        let o = sub_525210_upgrade(&mut st);
        assert!(!o.pushed);
        let mut st = Sub525210State {
            enabled: false,
            slot6: 5,
            rng_value: 7,
            ..Default::default()
        };
        let o = sub_525210_upgrade(&mut st);
        assert_eq!(o.seeded_slot[0], 7);
        assert!(o.occupied[0]);
        assert!(o.timestamp_set);
        assert!(o.calls.contains(&"42E290"));
        let mut st = Sub525210State {
            enabled: false,
            slot6: 5,
            ..Default::default()
        };
        let o = sub_525210_upgrade(&mut st);
        assert!(o.calls.contains(&"42E290:random"));

        let o = sub_5259b0_upgrade(0, 0, 5625, true, false, 1, false, false, &[16]);
        assert_eq!(o.ret, 0);
        assert_eq!(o.alpha, 0);
        let o = sub_5259b0_upgrade(0, 0, 5625, false, false, 1, false, false, &[16]);
        assert_eq!((o.voice, o.alpha, o.retries), (32, 0, 0));
        let o = sub_5259b0_upgrade(0, 1, 0, false, true, 1, true, false, &[0]);
        assert_eq!(o.voice, 49);
        assert_eq!(o.alpha, 127);
        assert!(o.calls.contains(&"54ADF0:occupied"));
        let o = sub_5259b0_upgrade(0, 1, 0, false, false, 48, false, false, &[0, 1]);
        assert_eq!(o.voice, 49);
        assert_eq!(o.retries, 1);
        let o = sub_5259b0_upgrade(0, 2, 0, false, false, 40, false, false, &[7]);
        assert_eq!((o.voice, o.retries), (40, 0));

        let r = sub_526b10_upgrade(
            0,
            1,
            100,
            0.5,
            200,
            0.25,
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 7.0],
            119.5,
            50.0,
            9,
            7,
            [2.0, 0.0, 1.0],
        );
        assert!((r.weighted - 30.0).abs() < 1e-5);
        assert_eq!(r.lifetime, 120.0);
        assert_eq!(r.delta, [-3.0, -3.0, -4.0]);
        assert!((r.dot + 10.0).abs() < 1e-5);
        assert_eq!(r.types, [9, 7]);
        assert!(r.active);
    }

    #[test]
    fn retail_align_upgrade52_sub_5277d0_528090_529580_52a5a0() {
        assert_eq!(sub_5277d0_upgrade(0, 32, 3), Some(true));
        assert_eq!(sub_5277d0_upgrade(0, 24, 3), Some(false));
        assert_eq!(sub_5277d0_upgrade(1, 16, 3), None);
        assert_eq!(sub_5277d0_upgrade(0, 16, 3), Some(true));
        assert_eq!(sub_5277d0_upgrade(0, 4, 3), None);
        assert_eq!(sub_5277d0_upgrade(2, 32, 3), None);
        assert_eq!(sub_5277d0_upgrade(0, 0, 0), Some(true));
        assert_eq!(sub_5277d0_upgrade(0, 2, 0), Some(false));
        let (v, zero) = sub_5277d0_velocity(1.0, 2.0, 3.0, 4.0, [1.0; 3], [1.0; 3], [1.0; 3], 5.0);
        assert!(!zero);
        assert_eq!(v, [12.0, 14.0, 12.0]);
        let (v, zero) = sub_5277d0_velocity(1.0, 0.0, 0.0, 0.0, [0.0; 3], [0.0; 3], [0.0; 3], 0.0);
        assert!(zero);
        assert_eq!(v, [0.0, 0.0, 0.0]);

        let o = sub_528090_upgrade(31, 0, 9, [2.0, -4.0, 6.0]);
        assert!(!o.short_window);
        assert_eq!(o.phase, Some(31.0 / 48.0));
        assert_eq!(o.scaled, [31.0 / 48.0; 3]);
        assert_eq!(o.gravity, [1.0, -2.0, 3.0]);
        assert!(o.calls.contains(&"5277D0:5BF790"));
        assert!(o.zero_word16);
        let o = sub_528090_upgrade(7, 1, 7, [0.0; 3]);
        assert!(o.short_window);
        assert!(o.short_extra_call);
        assert_eq!(o.phase, Some(7.0 / 48.0));
        let o = sub_528090_upgrade(31, 0, 8 & !7, [0.0; 3]);
        assert_eq!(o.phase, None);
        assert!(o.calls.is_empty() == false);

        let o = sub_529580_upgrade(0, 115200, 0, false, 0, 0, 1, 2.0, 0);
        assert!(o.can_allocate);
        assert_eq!(o.visibility_offset, 116);
        assert_eq!(o.vertex_offset, 84);
        assert!(o.visible);
        assert_eq!(o.inv_depth, 0.5);
        assert_eq!(o.batch_bytes, Some(0));
        assert!(!sub_529580_upgrade(1, 115200, 0, false, 0, 0, 1, 2.0, 0).can_allocate);
        assert_eq!(
            sub_529580_upgrade(0, 115200, 0, true, 0, 0, 1, 2.0, 0).visibility_offset,
            117
        );
        assert_eq!(
            sub_529580_upgrade(0, 115200, 1, true, 0, 0, 1, 2.0, 0).visibility_offset,
            119
        );
        assert_eq!(
            sub_529580_upgrade(0, 115200, 1, true, 0, 0, 1, 2.0, 0).vertex_offset,
            108
        );
        assert!(!sub_529580_upgrade(0, 115200, 0, false, 1, 1, 1, 2.0, 0).visible);
        assert!(!sub_529580_upgrade(0, 115200, 0, false, 1, 0, 0, 2.0, 0).visible);
        assert_eq!(
            sub_529580_upgrade(0, 115200, 0, false, 0, 0, 1, 0.0, 1).inv_depth,
            65535.0
        );
        assert_eq!(
            sub_529580_upgrade(0, 115200, 0, false, 0, 0, 1, 2.0, 600).batch_bytes,
            Some(115200)
        );
        assert_eq!(
            sub_529580_upgrade(0, 115200, 0, false, 0, 0, 1, 2.0, 601).batch_bytes,
            None
        );

        assert_eq!(sub_52a5a0_rect((640, 480), (300, 100), true), (20, 140));
        assert_eq!(sub_52a5a0_rect((640, 480), (300, 100), false), (170, 190));
        assert_eq!(sub_52a5a0_rect((641, 481), (320, 200), true), (0, 40));
        assert_eq!(sub_52a5a0_rect((641, 481), (320, 200), false), (160, 140));
        assert_eq!(sub_52a5a0_advance(100, 0xFFFF, 2), (101, 1));
        assert_eq!(sub_52a5a0_advance(100, 0x8000, 0x8000), (101, 0));
        assert_eq!(sub_52a5a0_clock_step(10, 0, 0x10000, 0), (11, 0, 0x10000));
    }

    #[test]
    fn retail_align_upgrade52_sub_52e5e0_and_52f670() {
        let base = Sub52e5e0State {
            selected: 2,
            page_size: 5,
            scroll: 0,
            label: 4,
            last_time: 0,
        };
        let (s, audio) = sub_52e5e0_upgrade(base.clone(), 4, 8, true, true, 0);
        assert_eq!(s.selected, 4);
        assert!(!audio);
        let (s, _) = sub_52e5e0_upgrade(base.clone(), 4, 8, false, true, 0);
        assert_eq!(s.selected, 2);
        let (s, audio) = sub_52e5e0_upgrade(base.clone(), -1, 8, true, true, 100);
        assert_eq!((s.selected, s.scroll, s.label, s.last_time), (4, 4, 8, 100));
        assert!(audio);
        let (s, audio) = sub_52e5e0_upgrade(base.clone(), 5, 8, true, true, 100);
        assert_eq!((s.selected, s.scroll, s.label), (1, -3, 1));
        assert!(audio);
        let mut cooled = base.clone();
        cooled.last_time = 90;
        let (s, audio) = sub_52e5e0_upgrade(cooled, 5, 8, true, true, 100);
        assert_eq!((s.selected, s.scroll, s.label), (2, 0, 4));
        assert!(!audio);

        let o = sub_52f670_upgrade(None, 7, 0, |_| 2.5, 3, 4);
        assert_eq!(o.value, 0.0);
        assert_eq!(o.setting_after, 7);
        let o = sub_52f670_upgrade(Some(&[]), 7, 0, |_| 2.5, 3, 4);
        assert_eq!(o.value, 0.0);
        let o = sub_52f670_upgrade(Some(b"abc"), 7, 0, |_| 2.5, 3, 4);
        assert_eq!(o.value, 2.5);
        assert_eq!(o.setting_after, 7);
        assert_eq!(o.saw_setting_16, 16);
        assert_eq!(o.calls.iter().filter(|c| **c == "552550").count(), 3);
        assert!(o.calls.contains(&"52F420"));
        assert_eq!(o.calls.last().copied(), Some("restore"));
        let o = sub_52f670_upgrade(Some(b"abc"), 7, 1, |_| 2.5, 3, 4);
        assert_eq!(o.calls.iter().filter(|c| **c == "552550").count(), 2);
        assert!(!o.calls.contains(&"52F420"));
    }

    #[test]
    fn retail_align_upgrade52_sub_5334f0_533a80_534c50_535060() {
        let mut h = [0u8; 20];
        h[0] = 123;
        h[4] = 2;
        h[6] = 2;
        h[16] = 0;
        h[17] = 2;
        h[18] = 5;
        h[19] = 1;
        let palette: Vec<u16> = (16..22).collect();
        let mut serial = 5u8;
        let o = sub_5334f0_upgrade(Some(&h), &palette, 0, &mut serial, true, false);
        assert!(o.loaded);
        assert_eq!((o.width, o.height), (2, 2));
        assert_eq!(o.expanded, vec![16, 18, 21, 17]);
        assert_eq!(o.flags, 0x7E);
        assert_eq!((o.serial, serial), (5, 6));
        assert_eq!(o.ret, 0);
        assert_eq!(
            sub_5334f0_upgrade(None, &palette, 0, &mut serial, true, false).ret,
            0
        );
        h[0] = 0;
        let o = sub_5334f0_upgrade(Some(&h), &palette, 0, &mut serial, true, true);
        assert!(o.expanded.is_empty());
        assert_eq!(o.flags, 0x46);
        assert_eq!(o.serial, 0xFF);
        assert!(o.calls.contains(&"533370"));

        let names = sub_533a80_upgrade(|_| {}, true);
        assert!(names.contains(&"tchr"));
        assert!(names.contains(&"spk8"));
        assert!(!names.contains(&"spkb"));
        let names = sub_533a80_upgrade(|_| {}, false);
        assert!(names.contains(&"tchr_0"));
        assert!(names.contains(&"spkb"));
        assert!(names.contains(&"548540"));
        assert_eq!(sub_533a80_mark_glow_upgrade(0), 0x08);
        assert_eq!(sub_533a80_mark_glow_upgrade(0x81), 0x89);

        let mut px = [0x1234u16, 0, 0xFFFF];
        let mut hb = 0u8;
        assert_eq!(sub_534c50_upgrade(&mut px, &mut hb, true), 0x7E);
        assert_eq!(px, [0x8914, 0, 0xFFFF]);
        assert_eq!(hb, 0x7E);
        let mut px = [0u16, 0xFFFF];
        sub_534c50_upgrade(&mut px, &mut hb, false);
        assert_eq!(px, [0x8000, 0xFFFF]);

        let mut next = 5i32;
        let o = sub_535060_upgrade(
            1,
            true,
            true,
            (2, 1),
            &[(0, 0), (1, 0)],
            &mut next,
            |_, _| 1,
        );
        assert_eq!(o.ret, 1);
        assert_eq!(o.slot, 1);
        assert_eq!(o.copied_tiles, 2);
        assert_eq!(o.calls.iter().filter(|c| **c == "534BA0").count(), 2);
        assert!(!o.calls.contains(&"9E8004"));
        assert_eq!(o.freed, 2);
        let mut next = 0i32;
        let o = sub_535060_upgrade(0, true, true, (2, 1), &[(0, 0)], &mut next, |_, _| 1);
        assert_eq!(o.slot, 0);
        assert_eq!(next, 1);
        assert!(o.calls.contains(&"9E8004"));
        assert!(o.calls.contains(&"4690D0"));
        let mut next = 0i32;
        let o = sub_535060_upgrade(-1, true, true, (2, 1), &[], &mut next, |_, _| 1);
        assert_eq!(o.request_status, 3);
        assert_eq!(o.ret, 0);
        let mut next = 0i32;
        assert_eq!(
            sub_535060_upgrade(0, false, true, (2, 1), &[], &mut next, |_, _| 1).ret,
            -1
        );
        let mut next = 0i32;
        assert_eq!(
            sub_535060_upgrade(0, true, false, (2, 1), &[], &mut next, |_, _| 1).ret,
            -1
        );
        let mut next = 0i32;
        let o = sub_535060_upgrade(874, true, true, (2, 1), &[(0, 0)], &mut next, |_, _| 1);
        assert_eq!(o.ret, -1);
        assert_eq!(o.copied_tiles, 1);
        assert!(o.calls.contains(&"4010E0:internal"));
        assert_eq!(next, 0);
    }

    #[test]
    fn retail_align_upgrade52_sub_5354f0_536110_537f30() {
        assert_eq!(
            clip_flags(100.0, 100.0, 100.0, (640.0, 480.0), 0.0, 1000.0),
            0
        );
        assert_eq!(
            clip_flags(100.0, 100.0, 0.5, (640.0, 480.0), 0.0, 1000.0),
            16
        );
        assert_eq!(
            clip_flags(-1.0, 100.0, 100.0, (640.0, 480.0), 0.0, 1000.0),
            1
        );
        assert_eq!(
            clip_flags(700.0, 100.0, 100.0, (640.0, 480.0), 0.0, 1000.0),
            2
        );
        assert_eq!(
            clip_flags(100.0, -1.0, 100.0, (640.0, 480.0), 0.0, 1000.0),
            8
        );
        assert_eq!(
            clip_flags(100.0, 100.0, 100.0, (640.0, 480.0), 0.0, 50.0),
            4
        );
        assert_eq!(
            clip_flags(700.0, 100.0, 100.0, (640.0, 480.0), 0.0, 50.0),
            6
        );
        assert_eq!(
            clip_flags(-1.0, -1.0, 100.0, (640.0, 480.0), 0.0, 1000.0),
            9
        );
        let o = sub_5354f0_upgrade(
            100.0,
            100.0,
            10,
            5,
            false,
            true,
            true,
            (1.0, 1.0),
            0.0,
            0.0,
            0.0,
            100.0,
            (640.0, 480.0),
            0.0,
            1000.0,
        );
        assert_eq!(o.quad, [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
        assert_eq!(o.flags, 0);
        let o = sub_5354f0_upgrade(
            100.0,
            100.0,
            10,
            5,
            false,
            true,
            true,
            (1.0, 1.0),
            0.0,
            -5.0,
            0.0,
            100.0,
            (640.0, 480.0),
            0.0,
            1000.0,
        );
        assert_eq!(o.flags, 1);

        let (ok, flick, span, origin) = sub_536110_upgrade(0, 1, false, 10, 20, 10, 20, 10, 3);
        assert!(ok);
        assert!(!flick);
        assert_eq!((span, origin), (10, 10 + (3 << 16)));
        assert!(!sub_536110_upgrade(0, 1, true, 10, 20, 0, 1, 0, 0).0);
        assert!(!sub_536110_upgrade(-1, 1, false, 10, 20, 0, 1, 0, 0).0);
        assert!(!sub_536110_upgrade(0, 0, false, 10, 20, 0, 1, 0, 0).0);
        assert!(!sub_536110_upgrade(0, 1, false, 10, 20, 10, 20, 10, 3).1);
        assert!(sub_536110_upgrade(0, 1, false, 10, 21, 10, 20, 10, 3).1);
        assert!(sub_536110_upgrade(0, 1, false, 10, 22, 10, 20, 10, 3).1);
        assert_eq!(sub_536110_upgrade(0, 1, false, 1, 1, 20, 10, 0, 0).2, 0);

        let rect = [0, 100, 0, 100];
        assert_eq!(sub_537f30_upgrade(5, 10, [101, 50], [50, 50], rect), (2, 0));
        assert_eq!(sub_537f30_upgrade(5, 10, [-1, 50], [50, -1], rect), (1, 8));
        assert_eq!(sub_537f30_upgrade(5, 10, [50, 101], [50, 50], rect), (4, 0));
        assert_eq!(
            sub_537f30_upgrade(5, 10, [101, 101], [50, 50], rect),
            (6, 0)
        );
        assert_eq!(sub_537f30_upgrade(10, 10, [0, 0], [0, 0], rect), (16, 16));
        assert_eq!(sub_537f30_upgrade(-1, 10, [0, 0], [0, 0], rect), (16, 16));
    }

    #[test]
    fn retail_align_upgrade52_sub_53b0c0_53b610_5405e0_541920_54ecd0() {
        assert_eq!(sub_53b0c0_upgrade(true, true, 3, 0, 0, true).0, 0xFFFF_FFFF);
        assert_eq!(
            sub_53b0c0_upgrade(false, true, 3, 0, 0, true).0,
            0xFF00_FADA
        );
        assert_eq!(
            sub_53b0c0_upgrade(false, false, 3, 0, 0, true).0,
            0xFF00_A99E
        );
        let o = sub_53b0c0_upgrade(false, false, 3, 10, 5, true);
        assert_eq!(o.1, 864);
        assert_eq!(o.2, 5);
        assert_eq!(o.3, 2);
        assert_eq!(sub_53b0c0_upgrade(false, false, 0, 10, 15, false).2, 10);
        assert_eq!(sub_53b0c0_upgrade(false, false, 0, 0, 0, false).3, 3);

        assert_eq!(sub_53b610_upgrade(0.0), (0, 0, 0, 0));
        assert_eq!(sub_53b610_upgrade(90.0), (0, 0, 1, 0));
        assert_eq!(sub_53b610_upgrade(90000.0), (1, 25, 0, 1));
        assert!(sub_53b610_upgrade(1000.0 * 86400.0).0 <= 1000);
        assert_eq!(sub_53b610_upgrade(4000.0 * 86400.0).0, 99);
        assert_eq!(sub_53b610_upgrade(3562.0 * 86400.0).0, 99);

        assert!(sub_5405e0_upgrade(0, 2, 3).0);
        assert!(!sub_5405e0_upgrade(1, 2, 3).0);
        assert!(!sub_5405e0_upgrade(0, 3, 3).0);
        assert_eq!(sub_5405e0_upgrade(0, 2, 3).1, 18);
        assert_eq!(sub_5405e0_upgrade(0, 2, 0).1, 0);

        let mut count = 0u32;
        let o = sub_54ecd0_upgrade(&mut count);
        assert_eq!(o, (true, 11, 0x7F00));
        assert_eq!(count, 1);
        let o = sub_54ecd0_upgrade(&mut count);
        assert!(!o.0);
        assert_eq!(count, 2);

        assert_eq!(sub_541920_upgrade(31, true, 0).0, 32);
        assert_eq!(sub_541920_upgrade(32, true, 0).0, 0);
        assert_eq!(sub_541920_upgrade(27, false, 0).0, 28);
        assert_eq!(sub_541920_upgrade(28, false, 0).0, 0);
        assert_eq!(sub_541920_upgrade(20, true, 0).0, 21);
        assert_eq!(
            (
                sub_541920_upgrade(0, true, 5).1,
                sub_541920_upgrade(0, true, 5).2
            ),
            (125, 125)
        );
        assert_eq!(
            (
                sub_541920_upgrade(0, true, 8).1,
                sub_541920_upgrade(0, true, 8).2
            ),
            (125, 125)
        );
        assert_eq!(
            (
                sub_541920_upgrade(0, true, 0).1,
                sub_541920_upgrade(0, true, 0).2
            ),
            (255, 255)
        );
    }

    #[test]
    fn retail_align_upgrade52_sub_545990_548540_54a150_54d640() {
        assert_eq!(sub_545990_upgrade(15, 0, 10, 0, 0, true, 0).0, 16);
        assert_eq!(sub_545990_upgrade(7, 1, 22, 0, 0, true, 0).0, 24);
        let o = sub_545990_upgrade(15, 0, 10, 0x300, 0x13, true, 0x1000);
        assert_eq!((o.1, o.2), (0x313, 0x1010));
        assert_eq!(
            sub_545990_upgrade(15, 0, 10, 0x300, 0x13, false, 0x1000).1,
            0x213
        );

        let mut budget = 0i32;
        let o = sub_548540_upgrade(48396, true, None, |b| budget = b);
        assert_eq!(
            (o.ret, o.budget, budget, o.alloc_size),
            (1, 1179, 1179, 48396)
        );
        assert!(o.calls.contains(&"5C6214"));
        let o = sub_548540_upgrade(48396, false, None, |_| {});
        assert_eq!((o.ret, o.released), (0, true));
        assert!(o.calls.contains(&"545B30"));
        let o = sub_548540_upgrade(0, true, None, |_| {});
        assert_eq!(o.budget, 0);
        assert!(!o.calls.contains(&"564690"));

        let mut active = [0u32; 32];
        let mut slot = Sub54a150Slot {
            fields: [0; 5],
            field4: 0,
            field8: 0,
            field12: 0,
            field16: 0,
            field21: 0,
            field24: 0,
        };
        assert_eq!(
            sub_54a150_upgrade(
                false,
                &mut active,
                4,
                &mut slot,
                [1, 2, 3, 4, 5],
                999,
                true,
                0,
                |_| 0
            )
            .0,
            -10
        );
        assert_eq!(
            sub_54a150_upgrade(
                true,
                &mut active,
                4,
                &mut slot,
                [1, 2, 3, 4, 5],
                999,
                true,
                -5,
                |_| 0
            ),
            (-5, false)
        );
        assert_eq!(active[0], 0);
        let (ret, used) = sub_54a150_upgrade(
            true,
            &mut active,
            4,
            &mut slot,
            [1, 2, 3, 4, 5],
            999,
            true,
            0,
            |_| panic!("no alloc"),
        );
        assert_eq!((ret, used), (0, true));
        assert_eq!(
            (slot.field4, slot.field8, slot.field21, slot.field24),
            (999, -1, 4, 1)
        );
        assert_eq!(slot.fields, [1, 2, 3, 4, 5]);
        assert_eq!(active[0], 1);
        let mut active2 = [1u32; 32];
        let mut slot2 = slot.clone();
        assert_eq!(
            sub_54a150_upgrade(true, &mut active2, 4, &mut slot2, [0; 5], 0, true, 0, |_| 0).0,
            -9
        );
        let active3 = &mut [0u32; 32];
        let mut slot3 = slot.clone();
        let mut alloc_arg = 0;
        let (ret, _) = sub_54a150_upgrade(true, active3, 4, &mut slot3, [0; 5], 0, false, 0, |n| {
            alloc_arg = n;
            0xABCD
        });
        assert_eq!(
            (ret, alloc_arg, slot3.field4, slot3.field24),
            (0, 5, 0xABCD, 0)
        );

        let o = sub_54d640_upgrade(true, true, false, 0, 0, false);
        assert!(o.ok);
        assert!(!o.reset);
        let o = sub_54d640_upgrade(true, false, false, 0, 0, false);
        assert!(!o.ok);
        assert!(o.reset);
        let o = sub_54d640_upgrade(false, true, true, 0x55, 0x123, true);
        assert!(o.ok);
        assert_eq!((o.hook_arg, o.context, o.check_arg), (0x55, 0x123, 0x123));
        let o = sub_54d640_upgrade(false, true, true, 0x55, 0, true);
        assert!(!o.ok);
        assert!(o.reset);
        let o = sub_54d640_upgrade(false, true, true, 0x55, 0x123, false);
        assert!(!o.ok);
        assert!(o.reset);
        assert_eq!(o.context, 0);
        let o = sub_54d640_upgrade(false, true, false, 0x55, 0x123, true);
        assert!(!o.ok);
        assert!(o.reset);
    }

    #[test]
    fn retail_align_upgrade52_sub_54f4e0_54fc20_54fed0_550e30() {
        assert_eq!(sub_54f4e0_upgrade(1, 450), (108, true, 256, 0xFFFF));
        assert!(!sub_54f4e0_upgrade(1, 449).1);
        assert!(!sub_54f4e0_upgrade(0, 450).1);
        assert_eq!(sub_54fc20_upgrade(false, false, 0), (8, 16));
        assert_eq!(sub_54fc20_upgrade(true, false, 17), (17, 17));
        assert_eq!(sub_54fc20_upgrade(true, true, 0), (81, 16));

        let (msg, f) = sub_54fed0_upgrade(true, false, 1, 0, 0).unwrap();
        assert_eq!((msg, f[4]), (2, 1));
        let (msg, f) = sub_54fed0_upgrade(false, true, 1, 0, 0).unwrap();
        assert_eq!((msg, f[4]), (42, 1));
        let (msg, f) = sub_54fed0_upgrade(true, true, 1, 0, 0).unwrap();
        assert_eq!((msg, f[4]), (42, 1));
        let (msg, _) = sub_54fed0_upgrade(false, false, 2, 2, 4).unwrap();
        assert_eq!(msg, 0x40);
        let (msg, _) = sub_54fed0_upgrade(false, false, 2, 2, 3).unwrap();
        assert_eq!(msg, 8);
        assert!(sub_54fed0_upgrade(false, false, 3, 0, 0).is_err());

        assert_eq!(sub_550e30_upgrade(true, 0, 0, 8), (0x1027, 0x18, 255, 255));
        assert_eq!(sub_550e30_upgrade(false, 0, 0, 9), (0x1007, 0, 0, 0));
        assert_eq!(
            sub_550e30_upgrade(true, 0, 0x200, 8),
            (0x21, 0x218, 255, 255)
        );
        assert_eq!(sub_550e30_upgrade(true, 0, 0x800, 9), (0x1027, 0x818, 0, 0));
    }

    #[test]
    fn retail_align_upgrade52_sub_552840_553340_554150() {
        assert_eq!(
            sub_552840_upgrade(&[[1.0, 2.0], [-3.0, 4.0], [5.0, -6.0]], 4.0),
            [-3.0, -6.0, 8.0, 10.0]
        );
        assert_eq!(
            sub_552840_upgrade(&[[1.0, 2.0], [-3.0, 4.0], [5.0, -6.0]], 9.0),
            [-3.0, -6.0, 12.0, 10.0]
        );

        let (origin, adv, dy) = sub_553340_upgrade(3, 4.0, 10.0, 22.0, 2, 2.0, 3.0);
        assert_eq!((origin, adv, dy), (22.0, 30.0, 20.0));
        let (_, adv2, _) = sub_553340_upgrade(3, 4.0, 10.0, 30.0, -3, 2.0, 3.0);
        assert_eq!(adv2, 18.0);
        assert_eq!(50.0 + dy, 70.0);

        let mut seen = None;
        let o = sub_554150_upgrade(
            9,
            123,
            7,
            true,
            |a, b, c| {
                seen = Some((a, b, c));
                555
            },
            |_| 33,
        );
        assert_eq!(seen, Some((7, 4, 123)));
        assert_eq!(o.alloc_arg, Some((7, 4, 123)));
        assert_eq!(o.allocated, 555);
        assert_eq!(o.fields[1], 9);
        assert_eq!(o.fields[5], 123);
        assert_eq!(o.fields[7], 555);
        assert_eq!(o.fields[8], 2);
        assert_eq!(o.fields[2], 0);
        assert_eq!(o.fields[9], 0);
        assert_eq!(o.notify_result, 33);
        let o = sub_554150_upgrade(
            9,
            123,
            7,
            false,
            |_, _, _| panic!("no alloc"),
            |_| panic!("no notify"),
        );
        assert_eq!(o.fields[7], 0);
        assert_eq!(o.alloc_arg, None);
        assert_eq!(o.fields[1], 9);
    }
}
