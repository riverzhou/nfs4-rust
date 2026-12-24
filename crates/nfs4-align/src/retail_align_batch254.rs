//! Retail alignment batch 254 (`p2-r97`): thirty-five helpers that were still
//! `untouched` in the function inventory and whose names did not occur in any
//! ledger/snippet first column or workspace `fn`.
//!
//! Every function below was read from its full Hex-Rays translation in
//! `re/decompiled/all/` before porting. The pure arithmetic gates are closed
//! numeric kernels and are `verified`; wrappers that still need an external
//! object, callback, or an unrecovered register are `partial`.

/// Clipping thresholds used by the retail homogeneous clip classifier.
///
/// The decompiled code compares the raw float bits against the four live
/// globals `dword_680F78..dword_680F84` and `dword_680F94`; because these are
/// non-negative screen-space bounds the bit comparison is the normal float
/// ordering. The values are passed in instead of reading process memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipWindow {
    pub x_lo: f32,
    pub x_hi: f32,
    pub y_lo: f32,
    pub y_hi: f32,
    pub w_limit: f32,
}

/// Classifies one homogeneous point exactly like the common tail of
/// `sub_537530` / `sub_536D50` / `sub_46CFD0`: bit 0/1 for left/right,
/// bit 2/3 for down/up, and bit 4 for outside the w range.
fn classify_clip(x: f32, y: f32, w: f32, win: ClipWindow) -> u8 {
    if w < 0.0 || w >= win.w_limit {
        return 16;
    }
    let mut flags = 0u8;
    if y < win.y_lo {
        flags = 8;
    } else if y > win.y_hi {
        flags = 4;
    }
    if x < win.x_lo {
        flags |= 1;
    } else if x > win.x_hi {
        flags |= 2;
    }
    flags
}

/// `sub_51E5F0` (`0x0051E5F0`): minimap frame geometry.
///
/// `sub_519FA0` supplies the four starting rectangle components `(x, y, w,
/// h)`; the function expands them by a twentieth, shrinks by a tenth and
/// emits the five fill/quads plus three textured border quads. The geometry
/// is reproduced exactly; `tex_color` models the `dword_7CB094` argument and
/// the last sub-call's return value is not observable here.
#[derive(Clone, Debug, PartialEq)]
pub struct HudDraw {
    pub points: [i32; 8],
    pub color: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HudTexturedQuad {
    pub points: [i32; 8],
    pub uv: [f32; 8],
    pub color: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HudFrame {
    pub fills: Vec<HudDraw>,
    pub borders: Vec<HudTexturedQuad>,
}

pub fn sub_51e5f0_hud_frame(
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
    tex_color: u32,
) -> HudFrame {
    let v6 = 32 * height / 960;
    let v7 = 21 * width / 640;
    let v8 = 16 * width / 640;
    let v5 = (3 * width + 320) / 640;
    x += width / 20;
    y += height / 20 + v6;
    width = 18 * width / 20;
    height = 18 * height / 20;

    let fills = vec![
        HudDraw {
            points: [x, y, y, width + x, width + x, height + y, x, height + y],
            color: 1_058_014_783,
        },
        HudDraw {
            points: [
                v5 + x,
                height + y - v5,
                height + y - v5,
                width + x - v5,
                width + x,
                height + y,
                x,
                height + y,
            ],
            color: 0x2000_0000,
        },
        HudDraw {
            points: [
                width + x - v5,
                v5 + y,
                y,
                width + x,
                width + x,
                height + y,
                width + x - v5,
                height + y - v5,
            ],
            color: 0x2000_0000,
        },
        HudDraw {
            points: [x, y, y, width + x, width + x - v5, v5 + y, v5 + x, v5 + y],
            color: 553_648_127,
        },
        HudDraw {
            points: [x, y, v5 + y, v5 + x, v5 + x, height + y - v5, x, height + y],
            color: 553_648_127,
        },
    ];

    y -= v6;
    x -= v8;
    width += 2 * v8;
    let borders = vec![
        HudTexturedQuad {
            points: [x, y - v6, y - v6, v7 + x, v7 + x, v6 + y, x, v6 + y],
            uv: [
                0.26171875, 0.703125, 0.34765625, 0.703125, 0.34765625, 0.83203125, 0.26171875,
                0.83203125,
            ],
            color: tex_color,
        },
        HudTexturedQuad {
            points: [
                v7 + x,
                y - v6,
                y - v6,
                width + x - v7,
                width + x - v7,
                v6 + y,
                v7 + x,
                v6 + y,
            ],
            uv: [
                0.34765625, 0.703125, 0.375, 0.703125, 0.375, 0.83203125, 0.34765625, 0.83203125,
            ],
            color: tex_color,
        },
        HudTexturedQuad {
            points: [
                width + x - v7,
                y - v6,
                y - v6,
                width + x,
                width + x,
                v6 + y,
                width + x - v7,
                v6 + y,
            ],
            uv: [
                0.37695312, 0.703125, 0.51171875, 0.703125, 0.51171875, 0.83203125, 0.37695312,
                0.83203125,
            ],
            color: tex_color,
        },
    ];
    HudFrame { fills, borders }
}

/// `sub_46CFD0` (`0x0046CFD0`): clip-classify the 32×32 window delta.
///
/// `sub_46D730` returns a window `(right, bottom, left, top)`; the function
/// forms `dx = right - left`, `dy = bottom - top` and classifies the four
/// corners of `[dx, dx+32] × [dy, dy+32]`. The margin is the retail
/// `flt_59419F = 32.0f`. `sub_469170`/`sub_454E60` are the caller's submit.
pub fn sub_46cfd0_classify_delta_window(dx: i32, dy: i32, win: ClipWindow) -> [u8; 4] {
    let x0 = dx as f32;
    let y0 = dy as f32;
    let x1 = x0 + 32.0;
    let y1 = y0 + 32.0;
    let w = 1.0f32;
    if win.w_limit <= 0.99998474 {
        return [16, 16, 16, 16];
    }
    [
        classify_clip(x0, y0, w, win),
        classify_clip(x1, y0, w, win),
        classify_clip(x1, y1, w, win),
        classify_clip(x0, y1, w, win),
    ]
}

/// `sub_537530` (`0x00537530`): classify three transformed vertices.
///
/// The unscaled path mirrors `dword_729284 == 0`: `w` is the common
/// `dword_5C2EB8`, the three pairs are `(v13, a2)`, `(v15, a3)` and
/// `(a5, a6)`, and the result is the three clip flag bytes. The alternate
/// path in the retail function rescales each component in place with
/// `sub_49DDA0`/`sub_49DDF0` before running the same classifier.
pub fn sub_537530_classify_triplet(xy: [(f32, f32); 3], w: f32, win: ClipWindow) -> [u8; 3] {
    [
        classify_clip(xy[0].0, xy[0].1, w, win),
        classify_clip(xy[1].0, xy[1].1, w, win),
        classify_clip(xy[2].0, xy[2].1, w, win),
    ]
}

/// `sub_536D50` (`0x00536D50`): classify a quad after the width/height swap.
///
/// With `reverse == false` the x pair is `a2..a2+a3` and the y pair is
/// `a4..a4+a5`; with `reverse == true` the two pairs are exchanged. Four
/// clip flags are produced in `(x0,y0), (x1,y0), (x1,y1), (x0,y1)` order.
pub fn sub_536d50_classify_quad(
    a2: f32,
    a3: f32,
    a4: f32,
    a5: f32,
    reverse: bool,
    w: f32,
    win: ClipWindow,
) -> [u8; 4] {
    let (x0, x1, y0, y1) = if reverse {
        (a2 + a3, a2, a4 + a5, a4)
    } else {
        (a2, a2 + a3, a4, a4 + a5)
    };
    [
        classify_clip(x0, y0, w, win),
        classify_clip(x1, y0, w, win),
        classify_clip(x1, y1, w, win),
        classify_clip(x0, y1, w, win),
    ]
}

/// One cell row of the `sub_451150` output table consumed by `sub_452DA0`:
/// nine signed slots, with `-1` terminating a row or a column.
pub type StatCells = [[i32; 9]; 8];

/// `sub_452DA0` (`0x00452DA0`): accumulate per-column ranking statistics.
///
/// `record_count` is `v9[12]`, `records` is the `v9[13..]` array, `index` is
/// `v11`; `mode` and `row_count` are `v7[1]` and `v7[3]`; `max_col` is
/// `v7[4]` (the stack slot that overlaps `v8`). `a5 == -1` asks for all
/// `row_count` rows, otherwise only `a5 + 1` rows are visited. The output
/// pairs are `(score, column)` for columns `0..=max_col`; a `mode == 2`
/// table counts zero values, a lexical table adds the caller's 16-bit score.
pub fn sub_452da0_accumulate_stats<Score>(
    record_count: usize,
    index: usize,
    max_col: usize,
    row_count: usize,
    a5: Option<usize>,
    mode: i32,
    cells: &StatCells,
    mut score: Score,
) -> Option<[(i32, i32); 8]>
where
    Score: FnMut(i32) -> i32,
{
    if record_count == 0 || index >= record_count || max_col >= 8 {
        return None;
    }
    if row_count == 0 || a5.is_some_and(|n| n >= row_count) {
        return None;
    }
    let rows = match a5 {
        None => row_count,
        Some(n) => n + 1,
    };
    let mut out = [(0i32, 0i32); 8];
    for j in 0..rows {
        if cells[j][0] == -1 {
            break;
        }
        for k in 0..=max_col {
            let value = cells[j][k];
            if value == -1 {
                break;
            }
            let add = if mode == 2 {
                i32::from(value == 0)
            } else {
                score(value)
            };
            out[k].0 = out[k].0.wrapping_add(add);
            out[k].1 = k as i32;
        }
    }
    Some(out)
}

/// Per-racer state consumed by `sub_5133E0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BucketEntry {
    pub field420: u16,
    pub field2348: u32,
    pub field492: u8,
    pub forced: i32,
    pub field504: u8,
    pub field684: i32,
}

/// `sub_5133E0` (`0x005133E0`): scan race events into the 299×16 bucket table.
///
/// `tick`/`base` are `dword_853B5C`/`dword_853B64`; `already` models
/// `dword_8290A0` (non-zero disables the scan). `check_430` is the
/// `sub_43E1D0(byte + 492 & 1) != -1` predicate. Each entry's largest fired
/// event code (13 down through 6) is merged into its bucket with `max`.
pub fn sub_5133e0_scan_buckets(
    tick: i32,
    base: i32,
    already: bool,
    entries: &mut [BucketEntry],
    buckets: &mut [[i32; 16]; 299],
    mut check_430: impl FnMut(u8) -> bool,
) -> i32 {
    if already {
        return 0;
    }
    let elapsed = if tick - base >= 0 { tick - base } else { 0 };
    let bucket = elapsed / 120;
    if bucket >= 299 {
        return bucket;
    }
    for (i, entry) in entries.iter_mut().enumerate() {
        let mut code = 0;
        let mut step = 13;
        while {
            step -= 1;
            step != 0
        } && code == 0
        {
            match step {
                6 => {
                    if entry.field420 > 0x20 {
                        code = 6;
                    }
                }
                7 => {
                    if entry.field2348 != 0 {
                        code = 7;
                        break;
                    }
                }
                8 => code = 8,
                9 => {
                    if check_430(entry.field492 & 1) {
                        code = 9;
                    }
                }
                10 => {
                    if entry.forced != 0 {
                        code = entry.forced;
                        entry.forced = 0;
                    }
                }
                11 => {
                    if entry.field504 & 1 != 0 && entry.field684 == 3 {
                        code = 11;
                    }
                }
                _ => {}
            }
        }
        let slot = &mut buckets[bucket as usize][i];
        // The retail table is indexed with `16 * bucket + i` into a flat
        // array; the destination column here is the same per-entry index.
        if code > *slot {
            *slot = code;
        }
    }
    bucket
}

/// `sub_57E9C0` (`0x0057E9C0`): expand the compact dictionary stream.
///
/// A stream starts with a 24-bit big-endian return value, one escape byte
/// (tagged `1`), a leaf count and `(symbol, left, right)` triples, followed
/// by the byte stream. Codes tagged `0` are literals; codes tagged `255` are
/// grammar symbols that recursively emit their left and right children in
/// order; the escape byte emits the following byte and a following zero ends
/// the stream. `sub_57E970` is the recursive child emitter.
pub fn sub_57e9c0_expand_dictionary(input: &[u8]) -> Option<(u32, Vec<u8>)> {
    let header = if input.len() >= 2 && u16::from_be_bytes([input[0], input[1]]) == 18427 {
        5
    } else {
        2
    };
    if input.len() < header + 3 {
        return None;
    }
    let v3 = &input[header..];
    let ret = ((v3[0] as u32) << 16) | ((v3[1] as u32) << 8) | v3[2] as u32;
    let mut tags = [0u8; 256];
    tags[v3[3] as usize] = 1;
    let leaves = v3[4] as usize;
    if v3.len() < 5 + leaves * 3 + 1 {
        return None;
    }
    let mut left = [0u8; 256];
    let mut right = [0u8; 256];
    for i in 0..leaves {
        let at = 5 + i * 3;
        let symbol = v3[at] as usize;
        left[symbol] = v3[at + 1];
        right[symbol] = v3[at + 2];
        tags[symbol] = 0xFF;
    }
    let mut out = Vec::new();
    fn emit(symbol: u8, tags: &[u8; 256], left: &[u8; 256], right: &[u8; 256], out: &mut Vec<u8>) {
        let mut current = symbol;
        while tags[current as usize] != 0 {
            emit(left[current as usize], tags, left, right, out);
            current = right[current as usize];
        }
        out.push(current);
    }
    let mut pos = 5 + leaves * 3;
    while pos < v3.len() {
        let tag_byte = v3[pos];
        let tag = tags[tag_byte as usize];
        pos += 1;
        if tag == 0 {
            out.push(tag_byte);
        } else if tag == 0xFF {
            emit(left[tag_byte as usize], &tags, &left, &right, &mut out);
            emit(right[tag_byte as usize], &tags, &left, &right, &mut out);
        } else {
            let next = *v3.get(pos)?;
            pos += 1;
            if next == 0 {
                break;
            }
            out.push(next);
        }
    }
    Some((ret, out))
}

/// One device settings slot used by `sub_46EB20`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceSettingsSlot {
    pub balance_hundredths: i32,
    pub delay_ms: i32,
    pub volume_hundredths: i32,
    pub descriptor: Vec<u8>,
    pub volume_step: i32,
    pub guard: [i32; 4],
}

/// `sub_46EB20` (`0x0046EB20`): clamp and commit one device's settings.
///
/// The retail function takes a slot index and optional new values: `a4` is a
/// balance in degrees (0..=360, stored ×100, bit 64), `a3` a delay where
/// `0xFFFFFF` means -1 and otherwise goes through `×1000` (bit 1), `a5` a
/// percentage stored ×100 clipped to 10000 (bit 4), `a6` a descriptor
/// (bit 0x100), `a7` a volume step `< 32` stored as `+48` (bit 8), and `a8`
/// four guard words (bit 0x80). The return value is whether any field
/// changed; when it did, `notify` (the COM call at vtbl+24) receives the
/// mask, and `e960`/`eac` model the two post-commit branches.
#[allow(clippy::too_many_arguments)]
pub fn sub_46eb20_apply_device_request(
    a1: i32,
    a2: i32,
    slot: &mut DeviceSettingsSlot,
    mut a3: Option<i32>,
    mut a4: Option<i32>,
    a5: Option<i32>,
    a6: Option<&[u8]>,
    a7: Option<i32>,
    a8: Option<[i32; 4]>,
    mut notify: impl FnMut(i32, i32),
    mut probe: impl FnMut() -> i32,
    mut e960: impl FnMut(i32),
    mut eac: impl FnMut(i32),
) -> bool {
    if a1 < 0 {
        return false;
    }
    let mut changed = 0i32;
    if let Some(degrees) = a4.as_mut() {
        *degrees = (*degrees).clamp(0, 360);
        *degrees *= 100;
        if slot.balance_hundredths != *degrees {
            slot.balance_hundredths = *degrees;
            changed = 64;
        }
    }
    if let Some(delay) = a3.as_mut() {
        if *delay == 0x00FF_FFFF {
            *delay = -1;
        } else {
            if *delay > 1500 {
                *delay = 1500;
            }
            *delay *= 1000;
        }
        if slot.delay_ms != *delay {
            slot.delay_ms = *delay;
            changed |= 1;
        }
    }
    if let Some(percent) = a5 {
        let scaled = 100i32.wrapping_mul(percent).min(10000);
        if slot.volume_hundredths != scaled {
            slot.volume_hundredths = scaled;
            changed |= 4;
        }
    }
    if let Some(desc) = a6 {
        if slot.descriptor.as_slice() != desc {
            slot.descriptor = desc.to_vec();
            changed |= 0x100;
        }
    }
    if let Some(step) = a7 {
        if step < 32 {
            slot.volume_step = if step == -1 { -1 } else { step + 48 };
            changed |= 8;
        }
    }
    if let Some(guard) = a8 {
        if slot.guard != guard {
            slot.guard = guard;
            changed |= 0x80;
        }
    }
    if changed != 0 {
        notify(a2, changed);
        if a2 == 3 {
            eac(a1);
        } else if (a2 == 1 || a2 == 2) && probe() == 0 {
            e960(a1);
        }
        true
    } else {
        if a2 == 1 && probe() == 0 {
            e960(a1);
        }
        if a2 == 3 {
            eac(a1);
        }
        false
    }
}

/// Live state of `sub_4176E0`: the AI steering/brake state machine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AiDriveState {
    pub state: i32,
    pub distance: i32,
    pub angle_high16: i32,
    pub lateral: f32,
    pub change_tick: i32,
    pub last_state: i32,
}

/// `sub_4176E0` (`0x004176E0`): advance the six-state AI steering machine.
///
/// States 1/2 test `distance <= 32` and the high half of `+2042`; state 4
/// re-enters 6 through `sub_417570`, state 5 is a hysteresis hold, state 3
/// falls straight back to 1, and state 6 checks `|+2036| > threshold`
/// (`flt_591E20` in retail). A transition into 1 or 5 records the tick in
/// `+1716` and updates `dword_5CCE28` (`last_state`).
pub fn sub_4176e0_advance_ai(
    st: &mut AiDriveState,
    tick: i32,
    threshold: f32,
    mut enter1: impl FnMut() -> bool,
    mut enter2: impl FnMut() -> bool,
) -> i32 {
    let dist = st.distance;
    let angle = st.angle_high16.abs();
    let mut next = st.state;
    match st.state {
        1 => {
            if dist > 256 {
                next = 5;
            } else if dist > 32 {
                next = 4;
            } else if enter1() {
                next = 3;
            } else if angle <= 5 {
                next = 2;
            }
        }
        2 => {
            if dist > 256 {
                next = 5;
            } else if dist > 32 {
                next = 4;
            } else if angle <= 5 {
                if enter2() {
                    next = 6;
                }
            } else {
                next = 1;
            }
        }
        3 => next = 1,
        4 => {
            if dist > 256 {
                next = 5;
            } else if dist >= 32 {
                if enter2() {
                    next = 6;
                }
            } else {
                next = 1;
            }
        }
        5 => {
            if dist < 32 && angle <= 5 {
                next = if enter2() { 6 } else { 2 };
            } else if dist < 32 {
                next = 1;
            }
        }
        6 => {
            if dist > 256 {
                next = 5;
            } else if angle <= 5 {
                if st.lateral.abs() > threshold {
                    next = 2;
                }
            } else {
                next = 1;
            }
        }
        _ => next = 2,
    }
    st.state = next;
    if st.last_state != next && (next == 1 || next == 5) {
        st.change_tick = tick;
    }
    st.last_state = next;
    next
}

/// One entity considered by `sub_52BD50`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundEntity {
    pub flag504: u8,
    pub state684: i32,
    pub field544: i32,
    pub field560: i32,
    pub field700: i32,
    pub field1135: bool,
}

/// `sub_52BD50` (`0x0052BD50`): round/timer gate over three entity lists.
///
/// In mode 2, a parity match calls `on_parity` and marks every `a` entity
/// `+1135`, and a gap of 448 ticks (or more) of `other` behind `now` holds
/// the gate open. Otherwise the b-list is counted by the flag/state rules
/// (with optional state-4 marking through `marked_b`), then the c-list is
/// checked when only b-flagged entities remain. When open, every a entity
/// gets `+700` set to `now - base - 448`, or to `+560` for flagged state-3
/// entities; mode 2 also rewrites ordinary states to 2.
#[allow(clippy::too_many_arguments)]
pub fn sub_52bd50_round_gate(
    mode: i32,
    now: i32,
    other: i32,
    base: i32,
    a: &mut [RoundEntity],
    b: &mut [RoundEntity],
    c: &[RoundEntity],
    mut marked_b: impl FnMut(usize) -> bool,
    mut on_parity: impl FnMut(),
) -> bool {
    let mut open = false;
    if mode == 2 {
        if (other & !1) == (now & !1) {
            on_parity();
            for entity in a.iter_mut() {
                entity.field1135 = true;
            }
        }
        if other + 448 < now {
            open = true;
        }
    }
    let mut flagged = 0usize;
    let mut plain = 0usize;
    if !open {
        for (i, entity) in b.iter_mut().enumerate() {
            if mode == 4 && marked_b(i) {
                entity.state684 = 1;
            }
            let flagged_flag = entity.flag504 & 1 != 0;
            if (!flagged_flag || entity.state684 != 4)
                && (!flagged_flag || entity.state684 != 3 || entity.field544 + 448 >= now)
                && entity.state684 != 1
            {
                if entity.flag504 & 0x20 != 0 {
                    flagged += 1;
                } else {
                    plain += 1;
                }
            }
        }
        if plain == 0 && flagged == 0 {
            open = true;
        }
    }
    if !open {
        let mut blocked = false;
        for entity in c {
            let flagged_flag = entity.flag504 & 1 != 0;
            if (!flagged_flag || entity.state684 != 4)
                && (!flagged_flag || entity.state684 != 3 || entity.field544 + 448 >= now)
            {
                blocked = true;
                break;
            }
        }
        if plain == 0 && !blocked && flagged != 0 {
            open = true;
        }
    }
    if open {
        for entity in a.iter_mut() {
            if entity.flag504 & 1 != 0 && entity.state684 == 3 {
                entity.field700 = entity.field560;
                continue;
            }
            if entity.flag504 & 1 == 0 || entity.state684 != 4 {
                if mode == 2 {
                    entity.state684 = 2;
                }
                entity.field700 = now - base - 448;
            }
        }
    }
    open
}

/// Inputs of `sub_48C330`; each bool is one live option word of the HUD/menu
/// layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiOptionInputs {
    pub players: i32,
    pub controller: i32,
    pub score_mode: i32,
    pub leader_mode: i32,
    pub mirrored: i32,
    pub draw_mode: i32,
    pub race_mode: i32,
    pub laps_mode: i32,
    pub info_mode: i32,
    pub session_mode: i32,
    pub time_mode: i32,
    pub special_round: i32,
}

/// Outputs of `sub_48C330`; the `dword_728C*` option words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiLayoutFlags {
    pub split_or_wide: bool,
    pub player_1: bool,
    pub player_3: bool,
    pub player_5: bool,
    pub controller_1: bool,
    pub controller_2: bool,
    pub controller_3: bool,
    pub score_1: bool,
    pub score_2: bool,
    pub score_3: bool,
    pub leader_a: bool,
    pub leader_b: bool,
    pub laps_0: bool,
    pub info_0: bool,
    pub info_1: bool,
    pub info_2: bool,
    pub laps_1: bool,
    pub time_mode: i32,
    pub timed_round: bool,
    pub checkpoint_a: bool,
    pub checkpoint_b: bool,
    pub zeroed: bool,
}

/// `sub_48C330` (`0x0048C330`): derive HUD/menu layout flags from the option
/// words. Widget lookups (`sub_47EE80` image-name toggles) and their return
/// values stay with the caller; the flag computation itself is closed here.
pub fn sub_48c330_build_ui_flags(input: UiOptionInputs) -> UiLayoutFlags {
    let mut out = UiLayoutFlags {
        split_or_wide: input.players == 2 || input.players == 4,
        player_1: input.players == 1,
        player_3: input.players == 3,
        player_5: input.players == 5,
        controller_1: input.controller == 1,
        controller_2: input.controller == 2,
        controller_3: input.controller == 3,
        score_1: input.score_mode == 1,
        score_2: input.score_mode == 2,
        score_3: input.score_mode == 3,
        leader_a: input.mirrored == 0 && input.leader_mode != 0,
        leader_b: input.mirrored != 0 && input.leader_mode != 0,
        laps_0: input.laps_mode == 0,
        laps_1: input.laps_mode == 1,
        info_0: input.mirrored == 0 && input.info_mode == 0,
        info_1: input.mirrored == 0 && input.info_mode == 1,
        info_2: input.mirrored != 0 && input.session_mode == 1,
        time_mode: input.time_mode,
        timed_round: input.special_round == 3 && input.mirrored == 0,
        checkpoint_a: false,
        checkpoint_b: false,
        zeroed: true,
    };
    if input.special_round == 3 {
        if input.mirrored != 0 {
            out.checkpoint_a = true;
        } else {
            out.checkpoint_b = true;
        }
    }
    if input.race_mode == 0 {
        out.player_1 = false;
        out.player_3 = false;
        out.player_5 = false;
        out.controller_1 = false;
        out.controller_2 = false;
        out.controller_3 = false;
        out.score_1 = false;
        out.score_2 = false;
        out.score_3 = false;
        out.leader_a = false;
        out.leader_b = false;
        out.laps_0 = false;
        out.laps_1 = false;
        out.info_0 = false;
        out.info_1 = false;
        out.info_2 = false;
        out.timed_round = false;
        out.checkpoint_a = false;
        out.checkpoint_b = false;
        out.split_or_wide = false;
    }
    out
}

/// `sub_46DDA0` (`0x0046DDA0`): decode a probed device-capability buffer.
///
/// After the caller's device probe (`a2` is 80 raw bytes followed by the
/// fixed fields), the function copies words 0..8 to 20..27, clears word 28,
/// walks the 32 usage bits at byte +48 (negative entries activate the
/// `dword_687C4C` bitmap; either set bit 28 for an already-known usage or
/// toggle the sign bit on first sight), and maps the four channel values at
/// `+8..+11` to enum 1..=8 (0, 4500, ..., 31500) when the channel mask has
/// the corresponding bit and the value is below `0xFFFF`.
pub fn sub_46dda0_decode_device_caps(
    device: usize,
    exists: bool,
    probed: bool,
    buf: &mut [u32; 33],
    known: &mut [bool; 16 * 32],
    channel_mask: u32,
) -> Option<[u32; 33]> {
    if device >= 16 || !exists || !probed {
        return None;
    }
    for i in 0..8 {
        buf[20 + i] = buf[i];
    }
    buf[28] = 0;
    for i in 0..32 {
        let byte_index = 48 + i;
        let word = byte_index / 4;
        let shift = (byte_index % 4) * 8;
        let raw = (buf[word] >> shift) as u8;
        let bit = device * 32 + i;
        if (raw as i8) >= 0 {
            known[bit] = false;
        } else {
            if known[bit] {
                buf[28] |= 1 << i;
            } else {
                buf[word] = (buf[word] & !(0xFF << shift)) | (((raw ^ 0x80) as u32) << shift);
            }
            known[bit] = true;
        }
    }
    for j in 0..4 {
        let value = buf[j + 8];
        let class = if channel_mask & (1 << j) != 0 && value < 0xFFFF {
            match value {
                0 => 1,
                4500 => 2,
                9000 => 3,
                13500 => 4,
                18000 => 5,
                22500 => 6,
                27000 => 7,
                31500 => 8,
                _ => 0,
            }
        } else {
            0
        };
        buf[j + 29] = class;
    }
    Some(*buf)
}

/// `sub_55C610` (`0x0055C610`): unpack big-endian 24-bit sample words.
///
/// The first half copies `a3` 24-bit big-endian records into
/// `v3[a2+12..]`; the second half writes the two low bytes back to the byte
/// buffer. The sample conversion kernel is reproduced here; the gate fields
/// (`dword_5C3908`, `v3[7]`, `v3[271]`, callbacks) are caller state.
pub fn sub_55c610_unpack_samples24(dst: &mut [u32], dst_index: usize, src: &[u8]) -> usize {
    let mut copied = 0usize;
    for (i, chunk) in src.chunks_exact(3).enumerate() {
        if let Some(slot) = dst.get_mut(dst_index + i) {
            *slot = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | chunk[2] as u32;
            copied += 1;
        } else {
            break;
        }
    }
    copied
}

/// Mutable counters of the `sub_50FF60` capture mode.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptureState {
    pub roll_mode0: i32,
    pub roll_mode1: i32,
    pub roll_mode2: i32,
    pub lap_mode0: i32,
    pub lap_mode1: i32,
    pub lap_mode2: i32,
    pub sum_mode0: i32,
    pub sum_mode1: i32,
    pub sum_mode2: i32,
    pub all_sum: i32,
    pub mark_mode0: i32,
    pub mark_all: i32,
    pub computed_id: i32,
}

/// The tag values `sub_50FF60` packs into its 64-byte request.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapturePacket {
    pub v13: Option<i16>,
    pub v14: Option<i16>,
    pub v15: Option<i16>,
    pub v16: Option<i16>,
    pub v17: Option<i16>,
    pub v18: Option<i16>,
    pub v19: Option<i16>,
    pub v20: Option<i32>,
    pub v21: Option<i32>,
    pub v22: Option<i32>,
    pub v23: Option<i32>,
    pub v24: Option<i32>,
    pub v25: Option<i32>,
}

/// `sub_50FF60` (`0x0050FF60`): update one replay/capture packet.
///
/// `local_mode` is the first argument (0 increments the attempt counter,
/// 2 advances a lap and 1 is a no-op), `race_mode` is `dword_7C4BF4`, and
/// `delta` is the signed 16-bit sector time. The three race modes keep
/// separate `(count, sum)` pairs; the totals at `all_sum` are formed from
/// the three sum slots. The trailing `sub_5105D0`/`sub_514AC0`/`vtable`
/// calls in retail are the transport layer and are not part of this kernel.
#[allow(clippy::too_many_arguments)]
pub fn sub_50ff60_update_capture(
    state: &mut CaptureState,
    local_mode: i32,
    race_mode: i32,
    delta: i32,
    computed_id: i32,
) -> Option<CapturePacket> {
    if local_mode == 1 {
        return None;
    }
    let delta16 = delta as i16 as i32;
    let mut packet = CapturePacket::default();
    if local_mode == 0 {
        if !(0..=2).contains(&race_mode) {
            return None;
        }
        packet.v13 = Some(3);
        match race_mode {
            0 => {
                packet.v14 = Some(5);
                state.roll_mode0 += 1;
                packed_assign(&mut packet.v20, Some(state.roll_mode0));
            }
            1 => {
                packet.v14 = Some(8);
                state.roll_mode1 += 1;
                packed_assign(&mut packet.v20, Some(state.roll_mode1));
            }
            _ => {
                packet.v14 = Some(2);
                state.roll_mode2 += 1;
                packed_assign(&mut packet.v20, Some(state.roll_mode2));
            }
        }
        packet.v15 = Some(11);
        state.mark_mode0 += 1;
        packet.v21 = Some(state.mark_mode0);
        packet.v16 = Some(13);
        packet.v22 = Some(computed_id);
        return Some(packet);
    }
    if local_mode != 2 {
        return None;
    }
    packet.v13 = Some(6);
    match race_mode {
        0 => {
            packet.v14 = Some(6);
            state.lap_mode0 += 1;
            state.sum_mode0 = state.sum_mode0.wrapping_add(delta16);
            packet.v20 = Some(state.lap_mode0);
            packet.v15 = Some(4);
            packet.v21 = Some(state.sum_mode0);
            packet.v16 = Some(5);
            packet.v22 = Some(state.lap_mode0.max(state.roll_mode0));
        }
        1 => {
            packet.v14 = Some(9);
            state.lap_mode1 += 1;
            state.sum_mode1 = state.sum_mode1.wrapping_add(delta16);
            packet.v20 = Some(state.lap_mode1);
            packet.v15 = Some(7);
            packet.v21 = Some(state.sum_mode1);
            packet.v16 = Some(8);
            packet.v22 = Some(state.lap_mode1.max(state.roll_mode1));
        }
        2 => {
            packet.v14 = Some(3);
            state.lap_mode2 += 1;
            state.sum_mode2 = state.sum_mode2.wrapping_add(delta16);
            packet.v20 = Some(state.lap_mode2);
            packet.v15 = Some(1);
            packet.v21 = Some(state.sum_mode2);
            packet.v16 = Some(2);
            packet.v22 = Some(state.lap_mode2.max(state.roll_mode2));
        }
        _ => return None,
    }
    packet.v17 = Some(12);
    state.all_sum = state
        .sum_mode2
        .wrapping_add(state.sum_mode1)
        .wrapping_add(state.sum_mode0);
    state.mark_all += 1;
    packet.v23 = Some(state.mark_all);
    packet.v18 = Some(10);
    packet.v24 = Some(state.all_sum);
    state.computed_id = computed_id;
    packet.v19 = Some(13);
    packet.v25 = Some(computed_id);
    Some(packet)
}

fn packed_assign(slot: &mut Option<i32>, value: Option<i32>) {
    *slot = value;
}

/// `sub_463CC0` (`0x00463CC0`): let `sub_526630` re-initialise state and
/// zero the pointer it returns (`memset_(v0, 0)`).
pub fn sub_463cc0_reset_after_setup<Setup>(ctx: &mut [u8], setup: Setup)
where
    Setup: FnOnce() -> usize,
{
    let _ = setup();
    ctx.fill(0);
}

/// `sub_439D20` (`0x00439D20`): refresh the selected release slot only when
/// `dword_65A9CC` is non-zero; the returned value becomes the new slot.
pub fn sub_439d20_refresh_if_active(
    active: &mut bool,
    mut release: impl FnMut(i32) -> i32,
    new_value: i32,
) -> i32 {
    if *active {
        let result = release(0);
        *active = new_value != 0;
        result
    } else {
        0
    }
}

/// `sub_4518E0` (`0x004518E0`): walk the list until a case-insensitive name
/// match is found. The list iterator models the
/// `sub_4515A0`/`sub_451750` pair.
pub fn sub_4518e0_contains_name(name: &str, mut next_name: impl FnMut() -> Option<String>) -> bool {
    while let Some(candidate) = next_name() {
        if candidate.eq_ignore_ascii_case(name) {
            return true;
        }
    }
    false
}

/// `sub_451930` (`0x00451930`): like `sub_4518E0` but the matched entry is
/// accepted only when `sub_4522A0` returns zero.
pub fn sub_451930_contains_name_checked(
    name: &str,
    mut next_name: impl FnMut() -> Option<String>,
    mut accept: impl FnMut() -> bool,
) -> bool {
    while let Some(candidate) = next_name() {
        if candidate.eq_ignore_ascii_case(name) && accept() {
            return true;
        }
    }
    false
}

/// `sub_443CD0` (`0x00443CD0`): reload a resource and reconcile its old
/// generation. `version_slot` models `*(dword_661A0C)`; a change triggers
/// the old-object release (only if `accept_old`) followed by the two
/// notifications. The return value is always the load result.
pub fn sub_443cd0_reload_with_version<Load, AcceptOld, ReleaseOld, NotifyNew, NotifyChanged>(
    version_slot: &mut i32,
    load: Load,
    a2: i32,
    accept_old: AcceptOld,
    mut release_old: ReleaseOld,
    mut notify_new: NotifyNew,
    mut notify_changed: NotifyChanged,
) -> i32
where
    Load: FnOnce(&mut i32) -> i32,
    AcceptOld: FnOnce(i32) -> bool,
    ReleaseOld: FnMut(i32),
    NotifyNew: FnMut(i32),
    NotifyChanged: FnMut(i32),
{
    let before = *version_slot;
    let result = load(version_slot);
    let after = *version_slot;
    if before != after {
        if accept_old(a2) {
            release_old(before);
        }
        notify_new(after);
        notify_changed(a2);
    }
    result
}

fn track_scale_loop<Begin, Row, Pair>(
    count: i32,
    mut begin: Begin,
    mut row: Row,
    mut pair: Pair,
) -> i32
where
    Begin: FnMut(),
    Row: FnMut(usize),
    Pair: FnMut(usize),
{
    begin();
    let mut i = 0i32;
    loop {
        let result = i;
        if i > count {
            return result;
        }
        row(i as usize);
        pair(i as usize);
        i += 1;
    }
}

/// `sub_4323F0` (`0x004323F0`): apply the ambient scale tables to the
/// singleton at `dword_64F194` and to every track row `0..=count`
/// (`sub_4323A0` for the singleton and row fields, `sub_432230` for the
/// ambient pair). Returns the terminating index `count + 1`.
pub fn sub_4323f0_apply_track_scales<Begin, Row, Pair>(
    count: i32,
    begin: Begin,
    row: Row,
    pair: Pair,
) -> i32
where
    Begin: FnMut(),
    Row: FnMut(usize),
    Pair: FnMut(usize),
{
    track_scale_loop(count, begin, row, pair)
}

/// `sub_432560` (`0x00432560`): inverse of `sub_4323F0`; the same loop calls
/// `sub_432510` (singleton/fields) and `sub_432480` (ambient pair).
pub fn sub_432560_unapply_track_scales<Begin, Row, Pair>(
    count: i32,
    begin: Begin,
    row: Row,
    pair: Pair,
) -> i32
where
    Begin: FnMut(),
    Row: FnMut(usize),
    Pair: FnMut(usize),
{
    track_scale_loop(count, begin, row, pair)
}

/// Outcome of the `sub_54E0E0` keyboard hook: `Swallow` returns 1,
/// `Next` delegates to `CallNextHookEx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyHookOutcome {
    Swallow,
    Next,
}

/// `sub_54E0E0` (`0x0054E0E0`): menu keyboard hook.
///
/// A non-zero hook code or a disabled menu passes through. When the
/// alternate flag (`dword_5C4338`) and the injected bit (`lParam &
/// 0x20000000`) are set, `9→15`, `27→1`, and Ctrl+`32→57` are translated.
/// Otherwise Ctrl+`27→1`, and with no Ctrl only `91/92/93/44` pass. The
/// optional callback (`dword_5C433C`) can veto by returning zero.
pub fn sub_54e0e0_keyboard_hook(
    code: i32,
    wparam: u32,
    lparam: u32,
    menu_enabled: bool,
    alternate: bool,
    ctrl_down: bool,
    mut callback: Option<&mut dyn FnMut(u32) -> i32>,
) -> KeyHookOutcome {
    let mut swallowed = false;
    if code == 0 && menu_enabled {
        let translated;
        if alternate && (lparam & 0x2000_0000) != 0 {
            if wparam == 9 {
                swallowed = true;
                translated = 15;
            } else if wparam == 27 {
                translated = 1;
                swallowed = true;
            } else if ctrl_down && wparam == 32 {
                swallowed = true;
                translated = 57;
            } else {
                return KeyHookOutcome::Next;
            }
        } else if ctrl_down {
            if wparam != 27 {
                return KeyHookOutcome::Next;
            }
            translated = 1;
            swallowed = true;
        } else {
            if !matches!(wparam, 91 | 92 | 93 | 44) {
                return KeyHookOutcome::Next;
            }
            swallowed = true;
            translated = wparam;
        }
        if let Some(cb) = callback.as_mut() {
            swallowed = cb(translated) != 0;
        }
    }
    if swallowed {
        KeyHookOutcome::Swallow
    } else {
        KeyHookOutcome::Next
    }
}

/// Outcome of the `sub_4414E0` effect dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectOutcome {
    Missing,
    Skipped,
    Handled,
    Audio,
}

/// `sub_4414E0` (`0x004414E0`): dispatch one effect object.
///
/// A missing table entry returns immediately. Otherwise the slot at
/// `v5+312` is cleared, the common `sub_4411E0` initialiser runs and either
/// the kind's handler (kinds 1..24 except 0/15/22/25) runs followed by
/// `sub_441250` when `+56` is set, or the object's `sub_4413C0` fallback
/// runs when the state object has flag `+6` set. The caller records the
/// handler id and side effects.
#[allow(clippy::too_many_arguments)]
pub fn sub_4414e0_effect_dispatch(
    kind: i32,
    slot: i32,
    has_object: bool,
    has_state: bool,
    state_flag6: u8,
    has_audio: bool,
    reset_slot: &mut bool,
    mut common_init: impl FnMut(i32),
    mut handler: impl FnMut(i32),
    mut skip: impl FnMut(i32),
) -> EffectOutcome {
    if !has_object {
        return EffectOutcome::Missing;
    }
    *reset_slot = true;
    if !has_state || state_flag6 != 0 {
        common_init(slot);
        if matches!(
            kind,
            1 | 2
                | 3
                | 4
                | 5
                | 6
                | 7
                | 8
                | 9
                | 10
                | 11
                | 12
                | 13
                | 14
                | 16
                | 17
                | 18
                | 19
                | 20
                | 21
                | 23
                | 24
        ) {
            handler(kind);
        }
        if has_audio {
            EffectOutcome::Audio
        } else {
            EffectOutcome::Handled
        }
    } else {
        skip(kind);
        EffectOutcome::Skipped
    }
}

/// One effect slot consumed by `sub_441A00`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncEffect {
    pub kind: i32,
    pub field85: i32,
    pub byte6: u8,
    pub flag504: u8,
    pub state684: i32,
    pub byte1135: u8,
    pub field83: i32,
    pub field84: i32,
}

/// `sub_441A00` (`0x00441A00`): synchronise the active effect list.
///
/// The loop visits `0..=(dword_7C4BEC == 1)`. An effect of kind 16/17 with
/// `field85 == 0`, an active `byte6`, and either a flagged state-3 object or
/// `byte1135` is promoted: `field85=1`, old handle `field84` is released,
/// `field83` becomes 6 (mirrored) or 1, and a new handle is allocated.
/// `sub_441670`/`sub_441840`/`sub_4414E0`/`sub_43AEA0` run per entry via
/// `on_entry`.
#[allow(clippy::too_many_arguments)]
pub fn sub_441a00_sync_effects(
    effects: &mut [SyncEffect],
    mirrored: bool,
    single_slot: bool,
    mut release: impl FnMut(i32),
    mut alloc: impl FnMut(i32) -> i32,
    mut on_entry: impl FnMut(usize, i32),
) -> i32 {
    let last = i32::from(single_slot);
    let mut result = 0i32;
    for i in 0..=(last as usize) {
        let Some(effect) = effects.get_mut(i) else {
            break;
        };
        result = i as i32;
        let field85 = if effect.kind == 16 || effect.kind == 17 {
            effect.field85
        } else {
            0
        };
        if effect.byte6 != 0
            && field85 == 0
            && ((effect.flag504 & 1 != 0 && effect.state684 == 3) || effect.byte1135 != 0)
        {
            effect.field85 = 1;
            if effect.field84 != -1 {
                release(effect.field84);
                effect.field84 = -1;
            }
            effect.field83 = if mirrored { 6 } else { 1 };
            effect.field84 = alloc(effect.field83);
        }
        on_entry(i, effect.kind);
    }
    result
}

/// One of the eight controller slots selected by `sub_47F730`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControllerSlot {
    pub byte89: u8,
    pub byte8: u8,
    pub field92: u16,
    /// 0 = untouched, 1 = `sub_47F6A0`, 2 = `sub_4BC880`.
    pub callback: u8,
}

/// `sub_47F730` (`0x0047F730`): install per-controller callbacks.
///
/// For the eight non-null controller slots: a non-host flag (`dword_729284
/// == 0`) writes `+89 = 1`; when the controller bit is in the active mask
/// (`v7[16]`), the callback becomes `sub_47F6A0`, `+8` clears bit 0x80 and
/// `+92` receives the running index (returned as the count); otherwise the
/// callback is `sub_4BC880` and `+8` sets bit 0x80.
pub fn sub_47f730_select_controllers(
    present: &[bool; 8],
    active_mask: u32,
    non_host: bool,
) -> ([ControllerSlot; 8], u16) {
    let mut slots = [ControllerSlot::default(); 8];
    let mut count = 0u16;
    for (i, slot) in slots.iter_mut().enumerate() {
        if !present[i] {
            continue;
        }
        if non_host {
            slot.byte89 = 1;
        }
        if active_mask & (1 << i) != 0 {
            slot.callback = 1;
            slot.byte8 &= !0x80;
            slot.field92 = count;
            count += 1;
        } else {
            slot.callback = 2;
            slot.byte8 |= 0x80;
        }
    }
    (slots, count)
}

/// One slot allocated by `sub_54A150`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionSlot {
    pub field4: u32,
    pub field8: i32,
    pub field12: i32,
    pub field16: i32,
    pub field21: u8,
    pub field24: u8,
    pub fields: [u32; 5],
}

/// `sub_54A150` (`0x0054A150`): acquire one of the 32 session slots.
///
/// A disabled subsystem returns -10; a full table returns -9. The first
/// zero slot (`dword_9E6FC4`) is used after `sub_565E18` reports a
/// non-negative status (`field12`). `a6` selects the supplied handle
/// (`a5`, byte 24 = 1) over the allocated buffer (`alloc(a2+1)`, byte 24 =
/// 0). The five words of `a1` are copied to `+60..+76`, `+8` becomes -1 and
/// `+21` is the stream index.
#[allow(clippy::too_many_arguments)]
pub fn sub_54a150_acquire_session(
    enabled: bool,
    active: &mut [u32; 32],
    a2: i32,
    slot: &mut SessionSlot,
    a1: [u32; 5],
    a5: u32,
    a6: bool,
    query_result: i32,
    mut alloc: impl FnMut(i32) -> u32,
) -> i32 {
    if !enabled {
        return -10;
    }
    let index = match active.iter().position(|&used| used == 0) {
        Some(i) => i,
        None => return -9,
    };
    slot.field12 = query_result;
    if query_result < 0 {
        return query_result;
    }
    if a6 {
        slot.field4 = a5;
        slot.field24 = 1;
    } else {
        slot.field4 = alloc(a2 + 1);
        slot.field24 = 0;
    }
    slot.field16 = 0;
    slot.field8 = -1;
    slot.field21 = a2 as u8;
    slot.fields = a1;
    active[index] = 1;
    index as i32
}

/// One linked command node consumed by `sub_55DB00`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommandNode {
    pub kind: i32,
    pub flags: u32,
    pub byte16: u8,
    pub field24: i32,
    pub field36: i32,
    pub field40: i32,
    pub payload_present: bool,
    pub payload_field4: i32,
    pub payload_field12: i32,
    pub payload_byte16: u8,
}

/// `sub_55DB00` (`0x0055DB00`): resolve one linked-list command.
///
/// The node type at `+8` selects the value: type 1 calls the
/// `sub_567900` dispatcher, types 2/3 take `+40`, types 4/6 take `+36`,
/// type 8 is zero, types 9/10 release the `+44` payload (type 9 uses the
/// payload's `+4` when the state is not a split and its byte 16 is 1,
/// otherwise dispatches and releases), and the default returns byte16 == 1.
/// The flag bit 0 gates `sub_56EE80(v4)`, `+4` is cleared, and
/// `sub_56DF70(v4, node)` is the link update.
pub fn sub_55db00_process_command(
    node: &mut CommandNode,
    v3: i32,
    a2: i32,
    mut dispatch: impl FnMut(i32, i32, i32) -> i32,
    mut release: impl FnMut(i32),
    mut notify: impl FnMut(i32),
) -> i32 {
    let mut v4 = 0i32;
    match node.kind {
        0 => {
            if node.flags & 2 != 0 && node.field24 != 0 {
                let _ = dispatch(v4, v3, a2);
            } else {
                v4 = node.field24;
            }
        }
        1 => v4 = dispatch(v4, v3, a2),
        2 | 3 => v4 = node.field40,
        4 | 6 => v4 = node.field36,
        8 => v4 = 0,
        9 => {
            if node.payload_present {
                if node.flags & 2 == 0 && node.payload_byte16 == 1 {
                    v4 = node.payload_field4;
                } else {
                    if node.payload_field12 != 0 {
                        let _ = dispatch(v4, v3, a2);
                    }
                    release(node.payload_field4);
                }
            }
        }
        10 => {
            if node.payload_present {
                let _ = dispatch(v4, v3, a2);
                release(node.payload_field4);
            }
        }
        _ => v4 = if node.byte16 == 1 { 1 } else { 0 },
    }
    if node.flags & 1 != 0 {
        notify(v4);
    }
    node.field24 = 0;
    v4
}

/// One car-menu row produced by `sub_476730`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarMenuRow {
    pub name: String,
    pub id: u16,
    pub enabled: u16,
    pub color: i32,
    pub value: i32,
}

/// `sub_476730` (`0x00476730`): build the car menu from the script tables.
///
/// Bit 0 takes every entry `i < dword_68AB0C` with `sub_451120(i)`'s name
/// and value; bit 1 scans `j = 1..=dword_68AB0C` and keeps the entries for
/// which `sub_4510C0` accepts, using `v12[1]` as the value. Both variants
/// assign ids from 2482, enable flag 1, and the fixed colour -15041429;
/// the table terminator at index `len` is zero.
pub fn sub_476730_build_car_entries<NameAt, FilterAt>(
    mode_bits: u8,
    total: usize,
    mut name_at: NameAt,
    mut filter_at: FilterAt,
) -> Vec<CarMenuRow>
where
    NameAt: FnMut(usize) -> Option<(String, i32)>,
    FilterAt: FnMut(usize) -> Option<(String, i32)>,
{
    let mut rows = Vec::new();
    if mode_bits & 1 != 0 {
        for i in 0..total {
            if let Some((name, value)) = name_at(i) {
                rows.push(CarMenuRow {
                    name,
                    id: (i + 2482) as u16,
                    enabled: 1,
                    color: -15_041_429,
                    value,
                });
            }
        }
    } else if mode_bits & 2 != 0 {
        for j in 1..=total {
            if let Some((name, value)) = filter_at(j) {
                let i = rows.len();
                rows.push(CarMenuRow {
                    name,
                    id: (i + 2482) as u16,
                    enabled: 1,
                    color: -15_041_429,
                    value,
                });
            }
        }
    }
    rows
}

/// Result of the `sub_4FB400` retry loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetrySendOutcome {
    Completed { attempts: usize, timeout: i32 },
    Aborted { attempts: usize, timeout: i32 },
    SendFailed { attempts: usize, timeout: i32 },
}

/// `sub_4FB400` (`0x004FB400`): bounded resend loop with quadratic backoff.
///
/// Each successful `send` (retail return 0) increments the attempt count
/// and subtracts `50 * attempts + 10` from the 2000-unit budget. A non-zero
/// send stops immediately, an abort flag (`word_82650E`) stops with abort,
/// and exhausting the budget or clearing the pending flag completes the
/// wait.
pub fn sub_4fb400_wait_send(
    timeout: i32,
    mut pending: impl FnMut() -> bool,
    mut aborted: impl FnMut() -> bool,
    mut pump: impl FnMut(),
    mut send: impl FnMut() -> bool,
) -> RetrySendOutcome {
    let mut remaining = timeout;
    let mut attempts = 0usize;
    loop {
        if remaining <= 0 || !pending() {
            return RetrySendOutcome::Completed {
                attempts,
                timeout: remaining,
            };
        }
        if aborted() {
            return RetrySendOutcome::Aborted {
                attempts,
                timeout: remaining,
            };
        }
        pump();
        if !send() {
            return RetrySendOutcome::SendFailed {
                attempts,
                timeout: remaining,
            };
        }
        attempts += 1;
        remaining -= 50 * attempts as i32 + 10;
    }
}

/// The first branch of `sub_4FB400`: a send is allowed for a short message
/// (`a4 < 0xFA`) or in protocol mode 2; otherwise the abort flag is set.
pub fn sub_4fb400_send_allowed(a4: u32, mode: i32) -> bool {
    a4 < 0xFA || mode == 2
}

/// Format parameters passed to `sub_46E630`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceFormatRequest {
    pub kind: i32,
    pub f13: i32,
    pub f14: i32,
    pub f15: i32,
    pub f16: i32,
    pub f17: i32,
    pub f18: i32,
}

/// Row produced by `sub_46E630`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredDeviceFormat {
    pub new_index: i32,
    pub delay_ms: i32,
    pub field15_cls: i32,
    pub volume_step: i32,
    pub guard: i32,
    pub volume_hundredths: i32,
    pub memory_len: i32,
}

/// `sub_46E630` (`0x0046E630`): register a company format with a device.
///
/// Gates on the 30-entry table, 16 devices, a live device and its flag
/// `8`. The format kind selects a record size (4/8/16/24/48 bytes); delay
/// `0xFFFFFF` becomes -1 else ×1000, step `-1` stays -1 else +48, volume
/// is ×100. `register` models the vtable call; zero means success and the
/// slot index increments afterwards.
#[allow(clippy::too_many_arguments)]
pub fn sub_46e630_register_device_format(
    slot: usize,
    count: i32,
    device_exists: bool,
    device_flags: u32,
    req: DeviceFormatRequest,
    mut register: impl FnMut(i32) -> bool,
) -> Option<RegisteredDeviceFormat> {
    if count >= 30 || slot >= 16 || !device_exists || device_flags & 8 == 0 || count < 0 {
        return None;
    }
    let memory_len = match req.kind {
        0 => 4,
        1 => 8,
        2 => 16,
        3..=7 => 16,
        8 | 10 | 11 | 12 => 24,
        9 => 48,
        _ => return None,
    };
    if !register(req.kind) {
        return None;
    }
    let delay_ms = if req.f13 == 0x00FF_FFFF {
        -1
    } else {
        1000 * req.f13
    };
    let field15_cls = match req.f15 {
        0 => 1,
        1 => 2,
        2 => 2,
        _ => 1,
    };
    let volume_step = if req.f16 == -1 { -1 } else { req.f16 + 48 };
    Some(RegisteredDeviceFormat {
        new_index: count,
        delay_ms,
        field15_cls,
        volume_step,
        guard: req.f17,
        volume_hundredths: 100 * req.f18,
        memory_len,
    })
}

/// `sub_43B390` (`0x0043B390`): clamp a vertical pitch delta.
///
/// The decompiled body computes `v4 + v11 + dbl_592A25` (the constant at
/// `0x592A25` is 0.0) as double, rounds it to float (`v13`), and stores it
/// in `a2[1]` only when the current `a2[1]` is at least that value; the
/// selection uses the double comparison `a2[1] >= (double)v13`.
pub fn sub_43b390_clamp_progress(a2_y: f32, v4: f32, v11: f32) -> f32 {
    let v13 = (v4 as f64 + v11 as f64) as f32;
    if a2_y as f64 >= v13 as f64 {
        v13
    } else {
        a2_y
    }
}

/// State consumed by the `sub_448FC0` slide update.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlideState {
    pub busy: i32,
    pub locked: bool,
    pub pos: i32,
    pub vertical: f32,
    pub field20: i32,
    pub field460: i32,
    pub field464: i32,
}

/// `sub_448FC0` (`0x00448FC0`): slide one step around the cyclic track.
///
/// `enabled` models `dword_853B58 != 0` plus the complex flag guard,
/// `blocked` its negated subcondition. The direction is -1 in the reversed
/// session, otherwise +1; the new position wraps modulo `total`. The
/// vertical speed is added to `+12`, optionally scaled by `extra_scale`
/// when `above_zero` (the `sub_439AB0` predicate fired), the three pitch
/// fields are cleared, and the latches become 64, 64 and 32.
#[allow(clippy::too_many_arguments)]
pub fn sub_448fc0_slide(
    state: &mut SlideState,
    delta: i32,
    reverse: bool,
    enabled: bool,
    blocked: bool,
    above_zero: bool,
    total: i32,
    pitch_speed: f32,
    extra_scale: f32,
    mut on_move: impl FnMut(i32),
) -> bool {
    if state.busy != 0 || state.locked || !enabled || blocked {
        return false;
    }
    let dir = if reverse { -1 } else { 1 };
    let step = dir * delta;
    let raw = state.pos + step;
    let wrapped = if step < 0 && raw < 0 {
        total + raw
    } else if step >= 0 && raw >= total {
        raw - total
    } else {
        raw
    };
    on_move(wrapped);
    state.pos = wrapped;
    let pitch = if above_zero {
        pitch_speed * extra_scale
    } else {
        pitch_speed
    };
    state.vertical += pitch;
    state.field20 = 0;
    state.field460 = 64;
    state.field464 = 64;
    state.busy = 32;
    true
}

/// `sub_4CE1A0` (`0x004CE1A0`): collect the drawable submaps.
///
/// `mode` is `dword_7C8580` (0 disables the pass, 1 gives flag 67, 2/3
/// give 66), `have_dim` is `dword_7C8590 != 0` and `two_player` the
/// `sub_442760() == 2` result. The flag byte gains 8 in either case. The
/// 12×12 grid is visited `v7` outer, `i` inner; `qualifies(i, v7)` stands
/// for the four-byte AND visibility test.
pub fn sub_4ce1a0_collect_batches(
    mode: i32,
    have_dim: bool,
    two_player: bool,
    mut qualifies: impl FnMut(usize, usize) -> bool,
) -> Option<(u8, Vec<(usize, usize)>)> {
    if mode == 0 {
        return None;
    }
    let mut flags = if mode == 1 { 67u8 } else { 66u8 };
    if !have_dim {
        flags |= 8;
    }
    if two_player {
        flags |= 8;
    }
    let mut found = Vec::new();
    for v7 in 0..12 {
        for i in 0..12 {
            if qualifies(i, v7) {
                found.push((v7, i));
            }
        }
    }
    Some((flags, found))
}

/// `sub_419D10` (`0x00419D10`): build the up-to-20 cyclic track candidates.
///
/// `positive` is the retail `dword_7C4CF0 != ((+1449 & 2) == 0)` direction
/// choice. The first word is always `start`; each next `±i` is wrapped at
/// 0 and `total`, stopping as soon as `target` is hit. The returned count is
/// the number of candidates (0 when `start == target`, which returns
/// immediately in retail).
pub fn sub_419d10_scan_offsets(
    start: i32,
    target: i32,
    total: i32,
    positive: bool,
) -> (Vec<i32>, usize) {
    let mut candidates = vec![start];
    if start == target {
        return (candidates, 0);
    }
    for i in 1..20 {
        let step = if positive { i } else { -i };
        let raw = start + step;
        let wrapped = if step < 0 {
            if raw >= 0 {
                raw
            } else {
                total + raw
            }
        } else if raw < total {
            raw
        } else {
            raw - total
        };
        candidates.push(wrapped);
        if wrapped == target {
            return (candidates, i as usize);
        }
    }
    (candidates, 20)
}

/// State consumed by `sub_5241C0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RacePositionState {
    pub field1912: i32,
    pub field1996: i32,
    pub field2036: f32,
    pub field2040: i32,
    pub field2044: i16,
}

/// `sub_5241C0` (`0x005241C0`): update the ±100 race-position window.
///
/// `field1996 = base_time - field1912`; `field2040` is the rounded scaled
/// phase term (`field2036 * 1/384 * field1996`, negated when reversed)
/// plus the table offset; the low word is `track_pos` (or `total -
/// track_pos` when reversed) + `total * clamp(field508-field512, -10, 10)`
/// - `field2040`, then wrapped modulo `total` only when its magnitude
/// exceeds 100 and it lies beyond half the track.
#[allow(clippy::too_many_arguments)]
pub fn sub_5241c0_position_update(
    state: &mut RacePositionState,
    reverse: bool,
    total: i32,
    base_time: i32,
    table_pos: i32,
    track_pos: i32,
    field508: i32,
    field512: i32,
) {
    state.field1996 = base_time - state.field1912;
    let mut v16 = (state.field2036 * (1.0 / 384.0f32) * state.field1996 as f32) as i32;
    if reverse {
        v16 = -v16;
    }
    state.field2040 = v16 + table_pos;
    let mut diff = field508 - field512;
    if diff > 10 {
        diff = 10;
    } else if diff < -10 {
        diff = -10;
    }
    let v15 = total.wrapping_mul(diff) as i16 as i32;
    let v10 = if reverse {
        total - track_pos
    } else {
        track_pos
    };
    let mut value = (v10
        .wrapping_add(v15)
        .wrapping_sub(state.field2040 as i16 as i32)) as i16;
    let value_i32 = i32::from(value);
    if value_i32 < -100 || value_i32 > 100 {
        if value_i32 < -(total / 2) || value_i32 > total / 2 {
            while i32::from(value) > total / 2 {
                value = value.wrapping_sub(total as i16);
            }
            while i32::from(value) < -(total / 2) {
                value = value.wrapping_add(total as i16);
            }
        }
    }
    state.field2044 = value;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip_window() -> ClipWindow {
        ClipWindow {
            x_lo: -1.0,
            x_hi: 1.0,
            y_lo: -1.0,
            y_hi: 1.0,
            w_limit: 2.0,
        }
    }

    #[test]
    fn sub_51e5f0_hud_frame_matches() {
        let frame = sub_51e5f0_hud_frame(100, 200, 640, 480, 0x1234_5678);
        assert_eq!(frame.fills.len(), 5);
        assert_eq!(frame.borders.len(), 3);
        assert_eq!(
            frame.fills[0].points,
            [132, 240, 240, 708, 708, 672, 132, 672]
        );
        assert_eq!(frame.fills[0].color, 0x3f10_063f);
        assert_eq!(
            frame.fills[1].points,
            [135, 669, 669, 705, 708, 672, 132, 672]
        );
        assert_eq!(
            frame.fills[2].points,
            [705, 243, 240, 708, 708, 672, 705, 669]
        );
        assert_eq!(
            frame.fills[3].points,
            [132, 240, 240, 708, 705, 243, 135, 243]
        );
        assert_eq!(
            frame.fills[4].points,
            [132, 240, 243, 135, 135, 669, 132, 672]
        );
        assert_eq!(
            frame.borders[0].points,
            [116, 208, 208, 137, 137, 240, 116, 240]
        );
        assert_eq!(
            frame.borders[2].points,
            [703, 208, 208, 724, 724, 240, 703, 240]
        );
        assert_eq!(frame.borders[0].uv[0], 0.26171875);
        assert_eq!(frame.borders[2].uv[7], 0.83203125);
        assert_eq!(frame.borders[1].color, 0x1234_5678);
    }

    #[test]
    fn sub_46cfd0_classify_delta_window_matches() {
        let win = clip_window();
        assert_eq!(
            sub_46cfd0_classify_delta_window(-0x110, 0, win),
            [1, 1, 5, 5]
        );
        assert_eq!(sub_46cfd0_classify_delta_window(0x40, 0x40, win), [6; 4]);
        assert_eq!(sub_46cfd0_classify_delta_window(0, 0, win), [0, 2, 6, 4]);
        let narrow = ClipWindow {
            w_limit: 0.999,
            ..win
        };
        assert_eq!(sub_46cfd0_classify_delta_window(0, 0, narrow), [16; 4]);
    }

    #[test]
    fn sub_537530_classify_triplet_matches() {
        let win = clip_window();
        let out = sub_537530_classify_triplet([(0.5, 0.5), (-5.0, 0.5), (0.0, 150.0)], 1.0, win);
        assert_eq!(out, [0, 1, 4]);
        assert_eq!(
            sub_537530_classify_triplet([(0.0, 0.0); 3], 2.0, win),
            [16, 16, 16]
        );
    }

    #[test]
    fn sub_536d50_classify_quad_matches() {
        let win = clip_window();
        let out = sub_536d50_classify_quad(0.0, 2.0, 0.0, 2.0, false, 0.5, win);
        assert_eq!(out, [0, 2, 6, 4]);
        let reversed = sub_536d50_classify_quad(0.0, 2.0, 0.0, 2.0, true, 0.5, win);
        assert_eq!(reversed, [6, 4, 0, 2]);
        let mut swapped = out;
        swapped.rotate_left(1);
        assert_eq!(out[0], 0);
    }

    #[test]
    fn sub_452da0_accumulate_stats_matches() {
        let mut cells = [[0i32; 9]; 8];
        cells[0] = [0, 3, -1, 0, 0, 0, 0, 0, 0];
        cells[1] = [1, 0, -1, 0, 0, 0, 0, 0, 0];
        cells[2] = [-1; 9];
        let out = sub_452da0_accumulate_stats(4, 1, 2, 3, None, 2, &cells, |_| 0).unwrap();
        assert_eq!(out[0], (1, 0));
        assert_eq!(out[1], (1, 1));
        assert_eq!(out[2], (0, 0));
        assert_eq!(
            sub_452da0_accumulate_stats(4, 1, 2, 3, Some(3), 2, &cells, |_| 0),
            None
        );
        assert_eq!(
            sub_452da0_accumulate_stats(4, 4, 2, 3, None, 2, &cells, |_| 0),
            None
        );
        let mut col_scores = [0i32; 8];
        let out = sub_452da0_accumulate_stats(4, 1, 1, 3, Some(1), 1, &cells, |v| {
            col_scores[0] += v;
            v * 10
        })
        .unwrap();
        assert_eq!(out[0], (10, 0));
        assert_eq!(out[1], (30, 1));
        assert_eq!(col_scores[0], 4);
    }

    #[test]
    fn sub_5133e0_scan_buckets_matches() {
        let mut entries = [
            BucketEntry {
                field420: 0x21,
                ..Default::default()
            },
            BucketEntry {
                field2348: 7,
                ..Default::default()
            },
            BucketEntry {
                forced: 15,
                ..Default::default()
            },
            BucketEntry {
                field504: 1,
                field684: 3,
                ..Default::default()
            },
            BucketEntry {
                field492: 1,
                ..Default::default()
            },
        ];
        let mut buckets = [[0i32; 16]; 299];
        buckets[0][4] = 20;
        let ret =
            sub_5133e0_scan_buckets(240, 0, false, &mut entries, &mut buckets, |bit| bit == 1);
        assert_eq!(ret, 2);
        assert_eq!(buckets[2][0], 8);
        assert_eq!(buckets[2][1], 8);
        assert_eq!(buckets[2][2], 15);
        assert_eq!(entries[2].forced, 0);
        assert_eq!(buckets[2][3], 11);
        assert_eq!(buckets[2][4], 9);
        assert_eq!(buckets[0][4], 20);
        let mut frozen = [[0i32; 16]; 299];
        assert_eq!(
            sub_5133e0_scan_buckets(240, 0, true, &mut entries, &mut frozen, |_| true),
            0
        );
        assert_eq!(frozen[2][0], 0);
    }

    #[test]
    fn sub_57e9c0_expand_dictionary_matches() {
        let stream = [
            0, 0, // header selector, not the magic 0x47FB
            1, 2, 3, // BE return value 0x010203
            1, // escape tag
            2, // two leaf triples
            2, 5, 4, // symbol 2 -> (5, 4)
            5, 3, 6, // symbol 5 -> (3, 6), where 3 and 6 are literals
            65, 2, 1, 90, 1, 0, // 'A', symbol 2, escape 'Z', escape terminator
        ];
        let (ret, out) = sub_57e9c0_expand_dictionary(&stream).unwrap();
        assert_eq!(ret, 0x010203);
        assert_eq!(out, vec![65, 3, 6, 4, 90]);
        let magic = [0x47, 0xFB, 0, 0, 0, 0, 0, 1, 1, 1, 2, 3, 4, 65, 1, 0];
        let (ret, out) = sub_57e9c0_expand_dictionary(&magic).unwrap();
        assert_eq!(ret, 1);
        assert_eq!(out, vec![65]);
    }

    #[test]
    fn sub_46eb20_apply_device_request_matches() {
        let mut slot = DeviceSettingsSlot::default();
        let mut notified = Vec::new();
        let mut e960 = 0;
        let mut eac = 0;
        let changed = sub_46eb20_apply_device_request(
            3,
            3,
            &mut slot,
            Some(0x00FF_FFFF),
            Some(400),
            Some(200),
            Some(&[1, 2, 3]),
            Some(5),
            Some([9, 8, 7, 6]),
            |a2, mask| notified.push((a2, mask)),
            || 0,
            |_| e960 += 1,
            |_| eac += 1,
        );
        assert!(changed);
        assert_eq!(slot.balance_hundredths, 36_000);
        assert_eq!(slot.delay_ms, -1);
        assert_eq!(slot.volume_hundredths, 10_000);
        assert_eq!(slot.descriptor, vec![1, 2, 3]);
        assert_eq!(slot.volume_step, 53);
        assert_eq!(slot.guard, [9, 8, 7, 6]);
        assert_eq!(notified, vec![(3, 0x1CD)]);
        assert_eq!(e960, 0);
        assert_eq!(eac, 1);

        let changed = sub_46eb20_apply_device_request(
            3,
            3,
            &mut slot,
            Some(0x00FF_FFFF),
            Some(360),
            Some(100),
            Some(&[1, 2, 3]),
            None,
            Some([9, 8, 7, 6]),
            |_, _| panic!("unchanged call must not notify"),
            || 0,
            |_| {},
            |_| eac += 1,
        );
        assert!(!changed);
        assert_eq!(eac, 2);

        let mut probe = 0;
        assert!(!sub_46eb20_apply_device_request(
            3,
            1,
            &mut slot,
            None,
            None,
            None,
            None,
            None,
            None,
            |_, _| {},
            || {
                probe += 1;
                0
            },
            |_| {},
            |_| {}
        ));
        assert_eq!(probe, 1);

        let mut slot = DeviceSettingsSlot::default();
        assert!(!sub_46eb20_apply_device_request(
            -1,
            0,
            &mut slot,
            None,
            None,
            None,
            None,
            Some(-1),
            None,
            |_, _| {},
            || 1,
            |_| {},
            |_| {}
        ));
        assert!(sub_46eb20_apply_device_request(
            0,
            0,
            &mut slot,
            None,
            None,
            None,
            None,
            Some(-1),
            None,
            |_, _| {},
            || 1,
            |_| {},
            |_| {}
        ));
        assert_eq!(slot.volume_step, -1);
    }

    #[test]
    fn sub_4176e0_advance_ai_matches() {
        let mut st = AiDriveState {
            state: 1,
            distance: 10,
            angle_high16: 0,
            lateral: 0.0,
            change_tick: 0,
            last_state: 0,
        };
        let mut enter1_calls = 0;
        let next = sub_4176e0_advance_ai(
            &mut st,
            100,
            0.5,
            || {
                enter1_calls += 1;
                true
            },
            || false,
        );
        assert_eq!(next, 3);
        assert_eq!(enter1_calls, 1);
        assert_eq!(st.last_state, 3);
        assert_eq!(st.change_tick, 0);

        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 101, 0.5, || panic!(), || panic!()),
            1
        );
        assert_eq!(st.change_tick, 101);
        st.distance = 100;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 102, 0.5, || panic!(), || panic!()),
            4
        );
        st.distance = 20;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 103, 0.5, || panic!(), || panic!()),
            1
        );
        assert_eq!(st.change_tick, 103);
        st.state = 5;
        st.distance = 40;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 104, 0.5, || false, || false),
            5
        );
        assert_eq!(st.change_tick, 104);
        st.distance = 20;
        st.angle_high16 = 2;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 105, 0.5, || false, || false),
            2
        );
        st.state = 2;
        st.angle_high16 = 6;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 106, 0.5, || false, || true),
            1
        );
        st.state = 6;
        st.distance = 10;
        st.angle_high16 = 1;
        st.lateral = 0.25;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 107, 0.5, || false, || false),
            6
        );
        st.lateral = 0.75;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 108, 0.5, || false, || false),
            2
        );
        st.state = 6;
        st.angle_high16 = 8;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 109, 0.5, || false, || false),
            1
        );
        st.state = 6;
        st.distance = 300;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 110, 0.5, || false, || false),
            5
        );
        st.state = 0;
        assert_eq!(
            sub_4176e0_advance_ai(&mut st, 111, 0.5, || false, || false),
            2
        );
    }

    #[test]
    fn sub_52bd50_round_gate_matches() {
        let mut a = [RoundEntity {
            field700: -1,
            ..Default::default()
        }];
        let mut b = [RoundEntity::default()];
        assert!(!sub_52bd50_round_gate(
            0,
            1000,
            0,
            0,
            &mut a,
            &mut b,
            &[],
            |_| false,
            || {}
        ));
        assert_eq!(a[0].field700, -1);
        assert_eq!(a[0].field1135, false);

        b[0].flag504 = 1;
        b[0].state684 = 4;
        assert!(sub_52bd50_round_gate(
            0,
            1000,
            0,
            0,
            &mut a,
            &mut b,
            &[],
            |_| false,
            || {}
        ));
        assert_eq!(a[0].field700, 552);

        let mut a = [RoundEntity {
            flag504: 1,
            state684: 3,
            field560: 55,
            field700: -1,
            ..Default::default()
        }];
        let b = [RoundEntity {
            flag504: 1,
            state684: 4,
            ..Default::default()
        }];
        assert!(sub_52bd50_round_gate(
            0,
            1000,
            0,
            0,
            &mut a,
            &mut b.clone(),
            &[],
            |_| false,
            || {}
        ));
        assert_eq!(a[0].field700, 55);

        let mut a = [RoundEntity {
            field700: -1,
            field560: 9,
            ..Default::default()
        }];
        let mut parity = 0;
        let b = [RoundEntity::default()];
        assert!(!sub_52bd50_round_gate(
            2,
            2,
            2,
            0,
            &mut a,
            &mut b.clone(),
            &[],
            |_| false,
            || parity += 1
        ));
        assert_eq!(parity, 1);
        assert!(a[0].field1135);
        assert_eq!(a[0].field700, -1);

        let mut a = [
            RoundEntity {
                flag504: 1,
                state684: 3,
                field560: 55,
                field700: -1,
                ..Default::default()
            },
            RoundEntity {
                field700: -1,
                ..Default::default()
            },
        ];
        let b: [RoundEntity; 0] = [];
        let mut parity = 0;
        assert!(sub_52bd50_round_gate(
            2,
            1000,
            0,
            0,
            &mut a,
            &mut b.clone(),
            &[],
            |_| false,
            || parity += 1
        ));
        assert_eq!(parity, 0);
        assert_eq!(a[0].field700, 55);
        assert_eq!(a[1].state684, 2);
        assert_eq!(a[1].field700, 552);
    }

    #[test]
    fn sub_48c330_build_ui_flags_matches() {
        let flags = sub_48c330_build_ui_flags(UiOptionInputs {
            players: 2,
            controller: 1,
            score_mode: 2,
            leader_mode: 1,
            mirrored: 0,
            draw_mode: 1,
            race_mode: 1,
            laps_mode: 0,
            info_mode: 1,
            session_mode: 0,
            time_mode: 7,
            special_round: 3,
        });
        assert!(flags.split_or_wide);
        assert!(flags.controller_1);
        assert!(flags.score_2);
        assert!(flags.leader_a);
        assert!(flags.laps_0);
        assert!(flags.info_1);
        assert!(flags.timed_round);
        assert!(flags.checkpoint_b);
        assert_eq!(flags.time_mode, 7);
        assert!(!flags.player_1 && !flags.info_0 && !flags.checkpoint_a);

        let flags0 = sub_48c330_build_ui_flags(UiOptionInputs {
            race_mode: 0,
            time_mode: 5,
            ..Default::default()
        });
        assert_eq!(flags0.time_mode, 5);
        assert!(!flags0.split_or_wide && !flags0.controller_1 && !flags0.score_2);
        assert!(!flags0.leader_a && !flags0.laps_0 && !flags0.info_1);
        assert!(!flags0.timed_round && !flags0.checkpoint_b);

        let flags_c = sub_48c330_build_ui_flags(UiOptionInputs {
            mirrored: 1,
            race_mode: 1,
            special_round: 3,
            ..Default::default()
        });
        assert!(flags_c.checkpoint_a && !flags_c.checkpoint_b);
        assert!(!flags_c.timed_round);
    }

    #[test]
    fn sub_46dda0_decode_device_caps_matches() {
        let mut buf = [0u32; 33];
        for (i, value) in [1, 4500, 9000, 13500, 18000, 22500, 27000, 31500]
            .into_iter()
            .enumerate()
        {
            buf[i] = value;
        }
        buf[8] = 0;
        buf[9] = 4500;
        buf[10] = 9000;
        buf[11] = 13500;
        buf[12] = 0x00FF_807F;
        let mut known = [false; 512];
        known[32 + 2] = true;
        let out =
            sub_46dda0_decode_device_caps(1, true, true, &mut buf, &mut known, 0b1111).unwrap();
        assert_eq!(
            &out[20..28],
            &[1, 4500, 9000, 13500, 18000, 22500, 27000, 31500]
        );
        assert_eq!(out[28], 4);
        assert_eq!(&out[29..33], &[1, 2, 3, 4]);
        assert!(!known[32]);
        assert!(known[33] && known[34]);
        assert_eq!(out[12] & 0x0000_00FF, 0x7F);
        assert_eq!((out[12] >> 8) & 0xFF, 0x00);
        assert_eq!((out[12] >> 16) & 0xFF, 0xFF);
        assert!(sub_46dda0_decode_device_caps(16, true, true, &mut buf, &mut known, 0).is_none());
        assert!(sub_46dda0_decode_device_caps(1, false, true, &mut buf, &mut known, 0).is_none());
        assert!(sub_46dda0_decode_device_caps(1, true, false, &mut buf, &mut known, 0).is_none());
    }

    #[test]
    fn sub_55c610_unpack_samples24_matches() {
        let mut dst = [0u32; 4];
        let src = [0x01, 0x02, 0x03, 0xFF, 0x00, 0x10];
        assert_eq!(sub_55c610_unpack_samples24(&mut dst, 1, &src), 2);
        assert_eq!(dst, [0, 0x010203, 0xFF0010, 0]);
        let mut short = [0u32; 2];
        assert_eq!(sub_55c610_unpack_samples24(&mut short, 1, &src), 1);
        assert_eq!(short[1], 0x010203);
    }

    #[test]
    fn sub_50ff60_update_capture_matches() {
        let mut state = CaptureState::default();
        let p0 = sub_50ff60_update_capture(&mut state, 0, 0, 0, 555).unwrap();
        assert_eq!(p0.v13, Some(3));
        assert_eq!(p0.v14, Some(5));
        assert_eq!(p0.v20, Some(1));
        assert_eq!(p0.v15, Some(11));
        assert_eq!(p0.v21, Some(1));
        assert_eq!(p0.v16, Some(13));
        assert_eq!(p0.v22, Some(555));
        assert_eq!(p0.v17, None);
        let p1 = sub_50ff60_update_capture(&mut state, 0, 1, 0, 555).unwrap();
        assert_eq!((p1.v14, p1.v20), (Some(8), Some(1)));
        let p2 = sub_50ff60_update_capture(&mut state, 0, 2, 0, 555).unwrap();
        assert_eq!((p2.v14, p2.v20), (Some(2), Some(1)));

        let lap0 = sub_50ff60_update_capture(&mut state, 2, 0, -50, 777).unwrap();
        assert_eq!(lap0.v14, Some(6));
        assert_eq!(lap0.v20, Some(1));
        assert_eq!(lap0.v21, Some(-50));
        assert_eq!(lap0.v22, Some(1));
        assert_eq!(lap0.v23, Some(1));
        assert_eq!(lap0.v24, Some(-50));
        assert_eq!(lap0.v25, Some(777));
        let lap1 = sub_50ff60_update_capture(&mut state, 2, 1, 100, 777).unwrap();
        assert_eq!(lap1.v14, Some(9));
        assert_eq!((lap1.v20, lap1.v21), (Some(1), Some(100)));
        assert_eq!(lap1.v24, Some(50));
        let lap2 = sub_50ff60_update_capture(&mut state, 2, 2, 0x1000A, 777).unwrap();
        assert_eq!(lap2.v14, Some(3));
        assert_eq!((lap2.v20, lap2.v21), (Some(1), Some(10)));
        assert_eq!(lap2.v24, Some(60));
        assert_eq!(state.all_sum, 60);
        assert_eq!(sub_50ff60_update_capture(&mut state, 1, 0, 0, 0), None);
        assert_eq!(sub_50ff60_update_capture(&mut state, 2, 5, 0, 0), None);
    }

    #[test]
    fn sub_463cc0_reset_after_setup_matches() {
        let mut ctx = [1u8, 2, 3, 4];
        let mut setup_calls = 0;
        sub_463cc0_reset_after_setup(&mut ctx, || {
            setup_calls += 1;
            7
        });
        assert_eq!(setup_calls, 1);
        assert_eq!(ctx, [0; 4]);
    }

    #[test]
    fn sub_439d20_refresh_if_active_matches() {
        let mut active = true;
        let mut released = Vec::new();
        let ret = sub_439d20_refresh_if_active(
            &mut active,
            |value| {
                released.push(value);
                55
            },
            3,
        );
        assert_eq!(ret, 55);
        assert_eq!(released, vec![0]);
        assert!(active);
        let mut active = false;
        assert_eq!(
            sub_439d20_refresh_if_active(&mut active, |_| panic!(), 3),
            0
        );
        assert!(!active);
        let mut active = true;
        assert_eq!(sub_439d20_refresh_if_active(&mut active, |_| 1, 0), 1);
        assert!(!active);
    }

    #[test]
    fn sub_4518e0_contains_name_matches() {
        let names = ["Alpha", "BETA"];
        let mut idx = 0;
        assert!(sub_4518e0_contains_name("beta", || {
            let value = names.get(idx).map(|s| s.to_string());
            idx += 1;
            value
        }));
        let mut idx = 0;
        assert!(!sub_4518e0_contains_name("gamma", || {
            let value = names.get(idx).map(|s| s.to_string());
            idx += 1;
            value
        }));
    }

    #[test]
    fn sub_451930_contains_name_checked_matches() {
        let names = ["Alpha", "BETA"];
        let mut idx = 0;
        let mut accepts = 0;
        assert!(sub_451930_contains_name_checked(
            "beta",
            || {
                let value = names.get(idx).map(|s| s.to_string());
                idx += 1;
                value
            },
            || {
                accepts += 1;
                true
            }
        ));
        assert_eq!(accepts, 1);
        let mut idx = 0;
        assert!(!sub_451930_contains_name_checked(
            "beta",
            || {
                let value = names.get(idx).map(|s| s.to_string());
                idx += 1;
                value
            },
            || false
        ));
    }

    #[test]
    fn sub_443cd0_reload_with_version_matches() {
        let mut version = 1;
        let events = std::cell::RefCell::new(Vec::<String>::new());
        let ret = sub_443cd0_reload_with_version(
            &mut version,
            |slot| {
                *slot = 2;
                99
            },
            7,
            |a2| {
                events.borrow_mut().push(format!("accept {a2}"));
                true
            },
            |old| events.borrow_mut().push(format!("release {old}")),
            |new| events.borrow_mut().push(format!("new {new}")),
            |a2| events.borrow_mut().push(format!("changed {a2}")),
        );
        assert_eq!(ret, 99);
        assert_eq!(
            *events.borrow(),
            vec!["accept 7", "release 1", "new 2", "changed 7"]
        );
        let events = std::cell::RefCell::new(Vec::<String>::new());
        let ret = sub_443cd0_reload_with_version(
            &mut version,
            |_| 5,
            3,
            |_| true,
            |_| events.borrow_mut().push("release".to_string()),
            |_| events.borrow_mut().push("new".to_string()),
            |_| events.borrow_mut().push("changed".to_string()),
        );
        assert_eq!(ret, 5);
        assert!(events.borrow().is_empty());
        let mut v = 10;
        let events = std::cell::RefCell::new(Vec::<String>::new());
        let _ = sub_443cd0_reload_with_version(
            &mut v,
            |slot| {
                *slot = 11;
                1
            },
            4,
            |_| false,
            |_| events.borrow_mut().push("release".to_string()),
            |_| events.borrow_mut().push("new".to_string()),
            |_| events.borrow_mut().push("changed".to_string()),
        );
        assert_eq!(*events.borrow(), vec!["new", "changed"]);
    }

    #[test]
    fn sub_4323f0_apply_track_scales_matches() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let ret = sub_4323f0_apply_track_scales(
            2,
            move || l1.borrow_mut().push("begin".into()),
            move |i| l2.borrow_mut().push(format!("row {i}")),
            move |i| l3.borrow_mut().push(format!("pair {i}")),
        );
        assert_eq!(ret, 3);
        assert_eq!(
            *log.borrow(),
            vec!["begin", "row 0", "pair 0", "row 1", "pair 1", "row 2", "pair 2"]
        );
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let ret = sub_432560_unapply_track_scales(
            -1,
            move || l1.borrow_mut().push("begin".into()),
            move |i| l2.borrow_mut().push(format!("row {i}")),
            move |i| l3.borrow_mut().push(format!("pair {i}")),
        );
        assert_eq!(ret, 0);
        assert_eq!(*log.borrow(), vec!["begin"]);
    }

    #[test]
    fn sub_54e0e0_keyboard_hook_matches() {
        assert_eq!(
            sub_54e0e0_keyboard_hook(1, 9, 0x2000_0000, true, true, false, None),
            KeyHookOutcome::Next
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 9, 0x2000_0000, false, true, false, None),
            KeyHookOutcome::Next
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 9, 0x2000_0000, true, true, false, None),
            KeyHookOutcome::Swallow
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 32, 0x2000_0000, true, true, false, None),
            KeyHookOutcome::Next
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 32, 0x2000_0000, true, true, true, None),
            KeyHookOutcome::Swallow
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 27, 0, true, false, true, None),
            KeyHookOutcome::Swallow
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 32, 0, true, false, true, None),
            KeyHookOutcome::Next
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 91, 0, true, false, false, None),
            KeyHookOutcome::Swallow
        );
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 65, 0, true, false, false, None),
            KeyHookOutcome::Next
        );
        let mut seen = Vec::new();
        let mut cb = |w: u32| {
            seen.push(w);
            0
        };
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 9, 0x2000_0000, true, true, false, Some(&mut cb)),
            KeyHookOutcome::Next
        );
        assert_eq!(seen, vec![15]);
        let mut cb = |w: u32| {
            assert_eq!(w, 57);
            1
        };
        assert_eq!(
            sub_54e0e0_keyboard_hook(0, 32, 0x2000_0000, true, true, true, Some(&mut cb)),
            KeyHookOutcome::Swallow
        );
    }

    #[test]
    fn sub_4414e0_effect_dispatch_matches() {
        let mut reset = false;
        let mut common = Vec::new();
        let mut handlers = Vec::new();
        let mut skipped = Vec::new();
        assert_eq!(
            sub_4414e0_effect_dispatch(
                1,
                0,
                false,
                false,
                0,
                false,
                &mut reset,
                |s| common.push(s),
                |k| handlers.push(k),
                |k| skipped.push(k)
            ),
            EffectOutcome::Missing
        );
        assert!(!reset);
        assert_eq!(
            sub_4414e0_effect_dispatch(
                1,
                5,
                true,
                false,
                0,
                false,
                &mut reset,
                |s| common.push(s),
                |k| handlers.push(k),
                |k| skipped.push(k)
            ),
            EffectOutcome::Handled
        );
        assert!(reset);
        assert_eq!(common, vec![5]);
        assert_eq!(handlers, vec![1]);
        let mut reset = false;
        let mut handlers = Vec::new();
        assert_eq!(
            sub_4414e0_effect_dispatch(
                15,
                0,
                true,
                false,
                0,
                true,
                &mut reset,
                |_| {},
                |k| handlers.push(k),
                |_| {}
            ),
            EffectOutcome::Audio
        );
        assert!(handlers.is_empty());
        let mut reset = false;
        let mut skipped = Vec::new();
        assert_eq!(
            sub_4414e0_effect_dispatch(
                2,
                0,
                true,
                true,
                0,
                false,
                &mut reset,
                |_| {},
                |_| panic!(),
                |k| skipped.push(k)
            ),
            EffectOutcome::Skipped
        );
        assert_eq!(skipped, vec![2]);
        let mut reset = false;
        let mut handlers = Vec::new();
        assert_eq!(
            sub_4414e0_effect_dispatch(
                24,
                0,
                true,
                true,
                3,
                false,
                &mut reset,
                |_| {},
                |k| handlers.push(k),
                |_| {}
            ),
            EffectOutcome::Handled
        );
        assert_eq!(handlers, vec![24]);
    }

    #[test]
    fn sub_441a00_sync_effects_matches() {
        let mut effects = [
            SyncEffect {
                kind: 17,
                byte6: 1,
                flag504: 1,
                state684: 3,
                field84: 5,
                ..Default::default()
            },
            SyncEffect::default(),
        ];
        let mut released = Vec::new();
        let mut allocated = Vec::new();
        let mut entries = Vec::new();
        let ret = sub_441a00_sync_effects(
            &mut effects,
            false,
            true,
            |old| released.push(old),
            |cls| {
                allocated.push(cls);
                42
            },
            |i, kind| entries.push((i, kind)),
        );
        assert_eq!(ret, 1);
        assert_eq!(released, vec![5]);
        assert_eq!(allocated, vec![1]);
        assert_eq!(entries, vec![(0, 17), (1, 0)]);
        assert_eq!(effects[0].field85, 1);
        assert_eq!(effects[0].field83, 1);
        assert_eq!(effects[0].field84, 42);
        assert_eq!(effects[1].field85, 0);

        let mut effects = [SyncEffect {
            kind: 16,
            byte6: 1,
            byte1135: 1,
            field84: -1,
            ..Default::default()
        }];
        let mut classes = Vec::new();
        let ret = sub_441a00_sync_effects(
            &mut effects,
            true,
            false,
            |_| panic!("no old handle"),
            |cls| {
                classes.push(cls);
                7
            },
            |_, _| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(classes, vec![6]);
        assert_eq!(effects[0].field84, 7);
    }

    #[test]
    fn sub_47f730_select_controllers_matches() {
        let present = [true, true, true, true, false, false, false, false];
        let (slots, count) = sub_47f730_select_controllers(&present, 0b0101, true);
        assert_eq!(count, 2);
        assert_eq!(slots[0].callback, 1);
        assert_eq!(slots[0].field92, 0);
        assert_eq!(slots[0].byte89, 1);
        assert_eq!(slots[0].byte8, 0);
        assert_eq!(slots[1].callback, 2);
        assert_eq!(slots[1].byte8, 0x80);
        assert_eq!(slots[2].callback, 1);
        assert_eq!(slots[2].field92, 1);
        assert_eq!(slots[3].callback, 2);
        assert_eq!(slots[4].callback, 0);
        let (slots, _) = sub_47f730_select_controllers(&present, 0, false);
        assert_eq!(slots[0].byte89, 0);
        assert_eq!(slots[0].callback, 2);
    }

    #[test]
    fn sub_54a150_acquire_session_matches() {
        assert_eq!(
            sub_54a150_acquire_session(
                false,
                &mut [0; 32],
                0,
                &mut SessionSlot::default(),
                [0; 5],
                0,
                true,
                0,
                |_| panic!()
            ),
            -10
        );
        let mut active = [0u32; 32];
        let mut slot = SessionSlot::default();
        let ret = sub_54a150_acquire_session(
            true,
            &mut active,
            4,
            &mut slot,
            [1, 2, 3, 4, 5],
            999,
            true,
            0,
            |_| panic!("explicit handle path must not allocate"),
        );
        assert_eq!(ret, 0);
        assert_eq!(slot.field4, 999);
        assert_eq!(slot.field8, -1);
        assert_eq!(slot.field12, 0);
        assert_eq!(slot.field16, 0);
        assert_eq!(slot.field21, 4);
        assert_eq!(slot.field24, 1);
        assert_eq!(slot.fields, [1, 2, 3, 4, 5]);
        assert_eq!(active[0], 1);

        active[0] = 1;
        active[1] = 1;
        let mut slot = SessionSlot::default();
        let ret = sub_54a150_acquire_session(
            true,
            &mut active,
            4,
            &mut slot,
            [0; 5],
            0,
            true,
            -5,
            |_| panic!(),
        );
        assert_eq!(ret, -5);
        assert_eq!(active[2], 0);
        assert_eq!(slot.field12, -5);
        let mut alloc_arg = 0;
        let ret = sub_54a150_acquire_session(
            true,
            &mut active,
            4,
            &mut slot,
            [0; 5],
            0,
            false,
            0,
            |arg| {
                alloc_arg = arg;
                0xABCD
            },
        );
        assert_eq!(ret, 2);
        assert_eq!(alloc_arg, 5);
        assert_eq!(slot.field4, 0xABCD);
        assert_eq!(slot.field24, 0);
        let mut full = [1u32; 32];
        assert_eq!(
            sub_54a150_acquire_session(true, &mut full, 0, &mut slot, [0; 5], 0, true, 0, |_| 0),
            -9
        );
    }

    #[test]
    fn sub_55db00_process_command_matches() {
        let mut notifies = Vec::new();
        let mut node = CommandNode {
            kind: 2,
            field40: 77,
            flags: 1,
            ..Default::default()
        };
        let ret = sub_55db00_process_command(
            &mut node,
            10,
            20,
            |_, _, _| 9,
            |_| {},
            |v| notifies.push(v),
        );
        assert_eq!(ret, 77);
        assert_eq!(notifies, vec![77]);
        assert_eq!(node.field24, 0);
        let mut node = CommandNode {
            kind: 6,
            field36: 33,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(&mut node, 0, 0, |_, _, _| 0, |_| {}, |_| {}),
            33
        );
        let mut node = CommandNode {
            kind: 8,
            field40: 99,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(&mut node, 0, 0, |_, _, _| 0, |_| {}, |_| {}),
            0
        );
        let mut node = CommandNode {
            kind: 5,
            byte16: 1,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(&mut node, 0, 0, |_, _, _| 0, |_| {}, |_| {}),
            1
        );
        let mut node = CommandNode {
            kind: 5,
            byte16: 0,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(&mut node, 0, 0, |_, _, _| 0, |_| {}, |_| {}),
            0
        );
        let mut node = CommandNode {
            kind: 1,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(&mut node, 0, 0, |_, _, _| 9, |_| {}, |_| {}),
            9
        );
        let mut node = CommandNode {
            kind: 9,
            payload_present: true,
            payload_byte16: 1,
            payload_field4: 44,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(
                &mut node,
                0,
                0,
                |_, _, _| panic!("must not dispatch"),
                |_| panic!(),
                |_| {}
            ),
            44
        );
        let mut dispatched = 0;
        let mut released = Vec::new();
        let mut node = CommandNode {
            kind: 9,
            payload_present: true,
            payload_field12: 3,
            payload_field4: 7,
            ..Default::default()
        };
        assert_eq!(
            sub_55db00_process_command(
                &mut node,
                0,
                0,
                |_, _, _| {
                    dispatched += 1;
                    0
                },
                |v| released.push(v),
                |_| {}
            ),
            0
        );
        assert_eq!(dispatched, 1);
        assert_eq!(released, vec![7]);
        let mut node = CommandNode {
            kind: 10,
            payload_present: true,
            payload_field4: 8,
            ..Default::default()
        };
        let mut dispatched = 0;
        let mut released = Vec::new();
        assert_eq!(
            sub_55db00_process_command(
                &mut node,
                0,
                0,
                |_, _, _| {
                    dispatched += 1;
                    0
                },
                |v| released.push(v),
                |_| {}
            ),
            0
        );
        assert_eq!(dispatched, 1);
        assert_eq!(released, vec![8]);
    }

    #[test]
    fn sub_476730_build_car_entries_matches() {
        let names = ["A", "B", "C"];
        let rows = sub_476730_build_car_entries(
            1,
            3,
            |i| Some((names[i].to_string(), (i as i32 + 1) * 10)),
            |_| None,
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].id, 2482);
        assert_eq!(rows[2].id, 2484);
        assert_eq!(rows[0].enabled, 1);
        assert_eq!(rows[0].color, -15_041_429);
        assert_eq!(rows[2].value, 30);
        assert_eq!(rows[1].name, "B");

        let rows = sub_476730_build_car_entries(
            2,
            3,
            |_| panic!(),
            |j| match j {
                1 => Some(("One".to_string(), 11)),
                3 => Some(("Three".to_string(), 33)),
                _ => None,
            },
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, 2482);
        assert_eq!(rows[1].id, 2483);
        assert_eq!(rows[0].name, "One");
        assert_eq!(rows[1].name, "Three");
        assert_eq!(rows[1].value, 33);
        assert!(sub_476730_build_car_entries(0, 3, |_| None, |_| None).is_empty());
    }

    #[test]
    fn sub_4fb400_wait_send_matches() {
        let mut pumps = 0;
        let outcome = sub_4fb400_wait_send(2000, || true, || false, || pumps += 1, || true);
        assert_eq!(
            outcome,
            RetrySendOutcome::Completed {
                attempts: 9,
                timeout: -340
            }
        );
        assert_eq!(pumps, 9);
        let mut sends = 0;
        let outcome = sub_4fb400_wait_send(
            2000,
            || true,
            || false,
            || {},
            || {
                sends += 1;
                sends < 3
            },
        );
        assert_eq!(
            outcome,
            RetrySendOutcome::SendFailed {
                attempts: 2,
                timeout: 1830
            }
        );
        assert_eq!(
            sub_4fb400_wait_send(2000, || true, || true, || {}, || true),
            RetrySendOutcome::Aborted {
                attempts: 0,
                timeout: 2000
            }
        );
        assert_eq!(
            sub_4fb400_wait_send(2000, || false, || false, || {}, || true),
            RetrySendOutcome::Completed {
                attempts: 0,
                timeout: 2000
            }
        );
        assert!(sub_4fb400_send_allowed(249, 0));
        assert!(!sub_4fb400_send_allowed(250, 0));
        assert!(sub_4fb400_send_allowed(250, 2));
    }

    #[test]
    fn sub_46e630_register_device_format_matches() {
        let req = DeviceFormatRequest {
            kind: 0,
            f13: 2,
            f14: 7,
            f15: 0,
            f16: 3,
            f17: 9,
            f18: 4,
        };
        let out = sub_46e630_register_device_format(3, 2, true, 8, req, |_| true).unwrap();
        assert_eq!(out.new_index, 2);
        assert_eq!(out.delay_ms, 2000);
        assert_eq!(out.field15_cls, 1);
        assert_eq!(out.volume_step, 51);
        assert_eq!(out.guard, 9);
        assert_eq!(out.volume_hundredths, 400);
        assert_eq!(out.memory_len, 4);
        let req9 = DeviceFormatRequest {
            kind: 9,
            f13: 0x00FF_FFFF,
            ..req
        };
        let out = sub_46e630_register_device_format(0, 0, true, 8, req9, |_| true).unwrap();
        assert_eq!(out.delay_ms, -1);
        assert_eq!(out.memory_len, 48);
        let req12 = DeviceFormatRequest { kind: 12, ..req };
        assert_eq!(
            sub_46e630_register_device_format(0, 0, true, 8, req12, |_| true)
                .unwrap()
                .memory_len,
            24
        );
        let req13 = DeviceFormatRequest { kind: 13, ..req };
        assert!(sub_46e630_register_device_format(0, 0, true, 8, req13, |_| true).is_none());
        assert!(sub_46e630_register_device_format(0, 0, true, 8, req, |_| false).is_none());
        assert!(sub_46e630_register_device_format(0, 30, true, 8, req, |_| true).is_none());
        assert!(sub_46e630_register_device_format(16, 0, true, 8, req, |_| true).is_none());
        assert!(sub_46e630_register_device_format(0, 0, false, 8, req, |_| true).is_none());
        assert!(sub_46e630_register_device_format(0, 0, true, 0, req, |_| true).is_none());
    }

    #[test]
    fn sub_43b390_clamp_progress_matches() {
        assert_eq!(sub_43b390_clamp_progress(30.0, 20.0, 12.5), 30.0);
        assert_eq!(sub_43b390_clamp_progress(100.0, 20.0, 25.0), 45.0);
        assert_eq!(sub_43b390_clamp_progress(45.0, 20.0, 25.0), 45.0);
        assert_eq!(sub_43b390_clamp_progress(-10.0, 1.0, 2.0), -10.0);
    }

    #[test]
    fn sub_448fc0_slide_matches() {
        let mut st = SlideState {
            pos: 10,
            vertical: 1.0,
            ..Default::default()
        };
        let mut moves = Vec::new();
        assert!(sub_448fc0_slide(
            &mut st,
            5,
            false,
            true,
            false,
            false,
            100,
            0.5,
            2.0,
            |v| moves.push(v)
        ));
        assert_eq!(moves, vec![15]);
        assert_eq!(st.pos, 15);
        assert_eq!(st.vertical, 1.5);
        assert_eq!(st.field460, 64);
        assert_eq!(st.field464, 64);
        assert_eq!(st.field20, 0);
        assert_eq!(st.busy, 32);
        assert!(!sub_448fc0_slide(
            &mut st,
            5,
            false,
            true,
            false,
            false,
            100,
            0.5,
            2.0,
            |_| panic!()
        ));

        let mut st = SlideState {
            pos: 10,
            vertical: 1.0,
            ..Default::default()
        };
        assert!(sub_448fc0_slide(
            &mut st,
            20,
            true,
            true,
            false,
            true,
            100,
            0.5,
            2.0,
            |_| {}
        ));
        assert_eq!(st.pos, 90);
        assert_eq!(st.vertical, 2.0);
        let mut st = SlideState {
            pos: 95,
            ..Default::default()
        };
        assert!(sub_448fc0_slide(
            &mut st,
            10,
            false,
            true,
            false,
            false,
            100,
            0.5,
            2.0,
            |_| {}
        ));
        assert_eq!(st.pos, 5);
        let before = st;
        assert!(!sub_448fc0_slide(
            &mut st,
            10,
            false,
            false,
            false,
            false,
            100,
            0.5,
            2.0,
            |_| panic!()
        ));
        assert_eq!(st, before);
        let mut st = SlideState {
            locked: true,
            ..Default::default()
        };
        assert!(!sub_448fc0_slide(
            &mut st,
            10,
            false,
            true,
            false,
            false,
            100,
            0.5,
            2.0,
            |_| panic!()
        ));
        let mut st = SlideState::default();
        assert!(!sub_448fc0_slide(
            &mut st,
            10,
            false,
            true,
            true,
            false,
            100,
            0.5,
            2.0,
            |_| panic!()
        ));
    }

    #[test]
    fn sub_4ce1a0_collect_batches_matches() {
        assert!(sub_4ce1a0_collect_batches(0, true, false, |_, _| true).is_none());
        let (flags, found) =
            sub_4ce1a0_collect_batches(1, true, false, |i, v7| i == 1 && v7 == 2).unwrap();
        assert_eq!(flags, 67);
        assert_eq!(found, vec![(2, 1)]);
        let (flags, found) = sub_4ce1a0_collect_batches(2, false, true, |_, _| true).unwrap();
        assert_eq!(flags, 66 | 8);
        assert_eq!(found.len(), 144);
        let (flags, found) = sub_4ce1a0_collect_batches(1, false, false, |_, _| false).unwrap();
        assert_eq!(flags, 67 | 8);
        assert!(found.is_empty());
    }

    #[test]
    fn sub_419d10_scan_offsets_matches() {
        let (candidates, count) = sub_419d10_scan_offsets(0, 5, 100, true);
        assert_eq!(candidates, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(count, 5);
        let (candidates, count) = sub_419d10_scan_offsets(0, 99, 100, false);
        assert_eq!(candidates, vec![0, 99]);
        assert_eq!(count, 1);
        let (candidates, count) = sub_419d10_scan_offsets(50, 50, 100, true);
        assert_eq!(candidates, vec![50]);
        assert_eq!(count, 0);
        let (candidates, count) = sub_419d10_scan_offsets(10, 1000, 100, true);
        assert_eq!(candidates.len(), 20);
        assert_eq!(count, 20);
        assert_eq!(candidates[1], 11);
        assert_eq!(candidates[19], 29);
    }

    #[test]
    fn sub_5241c0_position_update_matches() {
        let mut state = RacePositionState {
            field1912: 500,
            field2036: 1.0,
            ..Default::default()
        };
        sub_5241c0_position_update(&mut state, false, 1000, 1000, 10, 200, 5, 5);
        assert_eq!(state.field1996, 500);
        assert_eq!(state.field2040, 11);
        assert_eq!(state.field2044, 189);

        let mut state = RacePositionState {
            field1912: 500,
            field2036: 0.0,
            ..Default::default()
        };
        sub_5241c0_position_update(&mut state, false, 1000, 1000, 9400, 200, 10, 0);
        assert_eq!(state.field2040, 9400);
        assert_eq!(state.field2044, -200);

        let mut state = RacePositionState::default();
        sub_5241c0_position_update(&mut state, true, 1000, 1000, 10, 200, 0, 0);
        assert_eq!(state.field2040, 10);
        assert_eq!(state.field2044, -210);
    }
}
