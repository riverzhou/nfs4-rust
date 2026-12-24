//! Retail 4.50 function alignment batch 244.
//!
//! Each section ports the deterministic arithmetic or decision stated by the
//! Hex-Rays / disassembly body of one untouched, non-library, non-thunk
//! function below `0x00590000`.  Every helper names its original entry point.
//! Engine callbacks and Windows side effects are kept out of the pure helpers
//! and fed in as explicit arguments; the ledger marks such entries `partial`
//! when the surrounding effectful part is not wired.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

fn read_i32_le(bytes: &[u8], offset: usize) -> i32 {
    assert!(
        bytes.len() >= offset + 4,
        "need a dword at the given offset"
    );
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

// ---------------------------------------------------------------------------
// 0x00513B30: two-row text layout coordinates
// ---------------------------------------------------------------------------

/// `sub_513B30` @ `0x00513B30`.
///
/// The two row origins are the high words of the dwords at `+10` and `+12`.
pub fn sub_513b30_row_fields(record: &[u8]) -> (i32, i32) {
    assert!(record.len() >= 16, "need 16 record bytes");
    (read_i32_le(record, 10) >> 16, read_i32_le(record, 12) >> 16)
}

/// After measuring the first row the decompiled body does
/// `v13 += v11 + 10` before drawing the second row.
pub fn sub_513b30_next_y(y: i32, measured_height: i32) -> i32 {
    y.wrapping_add(measured_height).wrapping_add(10)
}

// ---------------------------------------------------------------------------
// 0x00520E40: rendering-stage branch selector
// ---------------------------------------------------------------------------

/// `sub_520E40` @ `0x00520E40` branch selected by the `a7` stage argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub520e40Branch {
    Mode1,
    Mode2,
    Other,
}

/// `*result == 0` returns immediately.  Otherwise `a7 == 1` measures a timer,
/// `a7 == 2` returns through the `sub_52F7B0` path and every other value
/// falls into the `sub_52FA80` / `sub_52F670` path.
pub fn sub_520e40_branch(active: bool, a7: i32) -> Option<Sub520e40Branch> {
    if !active {
        return None;
    }
    Some(match a7 {
        1 => Sub520e40Branch::Mode1,
        2 => Sub520e40Branch::Mode2,
        _ => Sub520e40Branch::Other,
    })
}

/// Mode 1 gate from the decompiled body:
/// `(double)a4 + v9 >= (float)dword_853A98`.
pub fn sub_520e40_mode1_hits(a4: i32, v9: f32, limit: u32) -> bool {
    (a4 as f64 + v9 as f64) >= limit as f64
}

// ---------------------------------------------------------------------------
// 0x00525EB0: BNK stream open state
// ---------------------------------------------------------------------------

/// `sub_525EB0` @ `0x00525EB0` result state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub525eb0State {
    pub field_34c: i32,
    pub field_354: i32,
    pub loaded: bool,
}

/// The decompiled body appends the `aBnk_0` suffix to the caller's base name.
pub fn sub_525eb0_bnk_name(base: &str) -> String {
    format!("{base}.bnk")
}

/// Models the gates and the final commits of `sub_525EB0`: the global enable,
/// the already-loaded flag, the open result, the stream kind check and the
/// special kind-7 replacement buffer.  A negative kind returns failure without
/// touching the committed state.
pub fn sub_525eb0_decide(
    available: bool,
    already_loaded: bool,
    open_ok: bool,
    stream_kind: i32,
    field_34c: i32,
    field_354: i32,
    replacement: i32,
) -> Option<Sub525eb0State> {
    if !available || already_loaded || !open_ok || stream_kind < 0 {
        return None;
    }
    Some(Sub525eb0State {
        field_34c,
        field_354: if stream_kind == 7 {
            replacement
        } else {
            field_354
        },
        loaded: true,
    })
}

// ---------------------------------------------------------------------------
// 0x00577840: queued object release
// ---------------------------------------------------------------------------

/// `sub_577840` @ `0x00577840` entry gate: null object or a zero `a1[5]`
/// returns zero before any table lookup.
pub fn sub_577840_needs_release(a1_present: bool, slot5_nonzero: bool) -> bool {
    a1_present && slot5_nonzero
}

/// The handler poll loop runs at most four times; the `0xFF` sentinel
/// (`sub_576DA0(v4, 0xFF)`) clears the counter after the current callback.
/// Returns the number of executed callback polls.
pub fn sub_577840_retry_count(callbacks_nonzero: &[bool; 4], abort_sentinel: bool) -> usize {
    let mut v6 = 4usize;
    let mut polls = 0usize;
    while v6 != 0 && callbacks_nonzero[polls] {
        polls += 1;
        if abort_sentinel {
            v6 = 0;
        } else {
            v6 -= 1;
        }
    }
    polls
}

// ---------------------------------------------------------------------------
// 0x00508C30: FCE/ART loader gates
// ---------------------------------------------------------------------------

/// `sub_508C30` @ `0x00508C30`: an asset is allocated only when both the
/// table size and offset are non-zero, and is kept only when the FCE header
/// resolved and both ART fields are non-zero.
pub fn sub_508c30_alloc_possible(size: i32, offset: i32) -> bool {
    size != 0 && offset != 0
}

pub fn sub_508c30_asset_offset(file_base: i32, raw_offset: i32) -> i32 {
    file_base.wrapping_add(raw_offset)
}

pub fn sub_508c30_result(fce_header_ok: bool, art_size: i32, art_offset: i32) -> bool {
    fce_header_ok && art_size != 0 && art_offset != 0
}

// ---------------------------------------------------------------------------
// 0x00577220: queue pump tail
// ---------------------------------------------------------------------------

/// `sub_577220` @ `0x00577220` tail decision.  `seen18` is the byte at
/// `v1+18`; `head148` is `sub_56E200(v1+148)`; `flag36` is `*(v1+36)`.
/// When the queue is triggered the zero/non-zero queue head decides whether
/// the forwarding call (`sub_576E30`) runs.
pub fn sub_577220_tail(
    seen18: bool,
    head148: i32,
    last_index: i32,
    flag36: bool,
    queue_head: i32,
) -> i32 {
    let result = if seen18 {
        false
    } else {
        head148 != -1 && head148 != last_index
    };
    if flag36 || result {
        if queue_head != 0 {
            queue_head
        } else {
            0
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0053DA50: player profile selection
// ---------------------------------------------------------------------------

/// `sub_53DA50` @ `0x0053DA50` player selector.  `0` selects Player 1's state
/// block at `0x008B0068`, `1` selects Player 2's at `0x008B0770`, and any
/// other value leaves both pointers null.
pub fn sub_53da50_player_selection(a1: i32) -> Option<(i32, usize)> {
    match a1 {
        0 => Some((0, 0x008b_0068)),
        1 => Some((1, 0x008b_0770)),
        _ => None,
    }
}

/// When the profile loader leaves `v10 == 0` the body falls back to
/// `sub_53D740` instead of installing the buffer.
pub fn sub_53da50_falls_back(v10: i32) -> bool {
    v10 == 0
}

// ---------------------------------------------------------------------------
// 0x005113E0: frame-phase step
// ---------------------------------------------------------------------------

/// `sub_5113E0` @ `0x005113E0`: phase-1 calls `sub_511120(0, ...)` and then
/// unconditionally the extra `sub_511120(0, ...)`; other phases invoke the
/// extra `sub_511120(1, ...)` only when `sub_510DF0()` is non-zero.
/// `None` models the jump to `LABEL_8` that skips the extra call.
pub fn sub_5113e0_extra_call(mode_is_one: bool, helper_nonzero: bool) -> Option<i32> {
    if mode_is_one {
        Some(0)
    } else if helper_nonzero {
        Some(1)
    } else {
        None
    }
}

/// The `finit` branch copies `dword_821560` into `dword_821564` and clears
/// bits 8..11 of the x87 control word copy.
pub fn sub_5113e0_fpu_clear(control: u32) -> u32 {
    control & 0xffff_f0ff
}

// ---------------------------------------------------------------------------
// 0x005593B0: listening socket setup
// ---------------------------------------------------------------------------

/// `sub_5593B0` @ `0x005593B0`: listen backlog is hard-coded to five.
pub const SUB_5593B0_BACKLOG: i32 = 5;

/// The port is the explicit port when non-zero, otherwise the `getsockname`
/// result translated by `ntohs`.
pub fn sub_5593b0_port(explicit_port: u16, bound_port: Option<u16>) -> Option<u16> {
    if explicit_port != 0 {
        Some(explicit_port)
    } else {
        bound_port
    }
}

/// Socket creation, `listen(..., 5) == 0`, handler registration and the final
/// ready byte all succeed before the context is returned.
pub fn sub_5593b0_listen_ok(
    socket_ok: bool,
    listen_result: i32,
    registered: bool,
    ready_byte: u8,
) -> bool {
    socket_ok && listen_result == 0 && registered && ready_byte != 0
}

// ---------------------------------------------------------------------------
// 0x00505820: timing-margin accumulator
// ---------------------------------------------------------------------------

/// `sub_505820` @ `0x00505820`: `v5 = v19 + v23 + v21 + v22 +
/// (double)(unsigned int)v18`, then `v18 = (__int64)v5`.  The source margins
/// are the four `float`s passed by the caller.
pub fn sub_505820_accumulate(acc: u32, margins: [f32; 4]) -> u32 {
    let total =
        margins[0] as f64 + margins[1] as f64 + margins[2] as f64 + margins[3] as f64 + acc as f64;
    total as u32
}

// ---------------------------------------------------------------------------
// 0x00505C00 / 0x00505A60: list row helpers
// ---------------------------------------------------------------------------

/// `sub_505C00` @ `0x00505C00`: `for (i = 0; i < v8[3]; ++i)` leaves the
/// final `i` as the return value.
pub fn sub_505c00_row_count(list_count: i32) -> i32 {
    list_count.max(0)
}

/// A lookup result `v16 >= 0` selects the numeric draw path, otherwise the
/// fixed string at `asc_59E08C` is used.
pub fn sub_505c00_row_is_number(lookup: i32) -> bool {
    lookup >= 0
}

/// `sub_505A60` @ `0x00505A60` always lays out four rows.
pub const SUB_505A60_ROWS: i32 = 4;

/// `if (v14[1] < i)` draws the placeholder, otherwise the numeric value from
/// `sub_475E20(v14, i)` is used.
pub fn sub_505a60_has_value(valid_count: i32, i: i32) -> bool {
    valid_count >= i
}

// ---------------------------------------------------------------------------
// 0x00542AF0: particle spawn position/tint generation
// ---------------------------------------------------------------------------

/// `sub_542AF0` @ `0x00542AF0` spawn position for three sampled floats.
/// The decompiled expressions are evaluated in single precision and in the
/// same order: `r * x_scale * xz_factor - x_scale + origin`.
pub fn sub_542af0_spawn(
    r: [f32; 3],
    x_scale: f32,
    xz_factor: f32,
    y_scale: f32,
    y_bias: f32,
    origin: [f32; 3],
) -> [f32; 3] {
    [
        r[0] * x_scale * xz_factor - x_scale + origin[0],
        r[1] * y_scale + y_bias + origin[1],
        r[2] * x_scale * xz_factor - x_scale + origin[2],
    ]
}

/// The write offsets use three parallel strided arrays:
/// `9600 * v5 + 12 * i` (byte tint), `2400 * v5 + 3 * i` (float position).
pub const fn sub_542af0_tint_offset(base: usize, i: usize) -> usize {
    9600 * base + 12 * i
}

pub const fn sub_542af0_position_offset(base: usize, i: usize) -> usize {
    2400 * base + 3 * i
}

// ---------------------------------------------------------------------------
// 0x00527010: point / box visibility masks
// ---------------------------------------------------------------------------

/// `sub_527010` @ `0x00527010`: per-corner mask.  `upper` is `dbl_59EED5`
/// and `lower` is `dbl_59EEDD`; the bit assignment is x+ = 2, y+ = 8,
/// z+ = 0x20, x- = 1, y- = 4, z- = 0x10.
pub fn sub_527010_corner_mask(p: [f32; 3], upper: f64, lower: f64) -> u8 {
    let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
    let mut mask = 0u8;
    if x > upper {
        mask |= 2;
    }
    if y > upper {
        mask |= 8;
    }
    if z > upper {
        mask |= 0x20;
    }
    if x < lower {
        mask |= 1;
    }
    if y < lower {
        mask |= 4;
    }
    if z < lower {
        mask |= 0x10;
    }
    mask
}

/// A box survives when the AND of all four corner masks is zero.
pub fn sub_527010_any_visible(masks: [u8; 4]) -> bool {
    (masks[0] & masks[1] & masks[2] & masks[3]) == 0
}

/// The decompiled loop computes `v16 = *v5 * v11[0] + v5[1] * v11[3] +
/// v5[2] * v11[6]` and likewise for entries [1,4,7] and [2,5,8].  With a
/// row-major 3×3 matrix that is `m^T * v`.
pub fn sub_527010_rotate(v: [f32; 3], matrix: &[[f32; 3]; 3]) -> [f32; 3] {
    [
        v[0] * matrix[0][0] + v[1] * matrix[1][0] + v[2] * matrix[2][0],
        v[0] * matrix[0][1] + v[1] * matrix[1][1] + v[2] * matrix[2][1],
        v[0] * matrix[0][2] + v[1] * matrix[1][2] + v[2] * matrix[2][2],
    ]
}

// ---------------------------------------------------------------------------
// 0x00548C58: stereo decoder buffer plumbing
// ---------------------------------------------------------------------------

/// `sub_548C58` @ `0x00548C58`: allocation size `8 * LODWORD(a6) + 20000`.
pub fn sub_548c58_alloc_bytes(count_bits: u32) -> u32 {
    count_bits.wrapping_mul(8).wrapping_add(20_000)
}

/// When `a5 > 0` the decoder window starts at `a4` and has `a5 - a4 + 1`
/// samples, otherwise the full `count` is processed.
pub fn sub_548c58_window(count: u32, a4: u32, a5: i32) -> u32 {
    if a5 > 0 {
        (a5 as u32).wrapping_sub(a4).wrapping_add(1)
    } else {
        count
    }
}

/// `a3 == 1` walks the float pairs from the end to the start and writes
/// `out[2n] = in[2n + 1]`, `out[2n + 1] = in[2n]` in place.
pub fn sub_548c58_swap_pairs(buf: &mut [[f32; 2]]) {
    for pair in buf.iter_mut().rev() {
        pair.swap(0, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x00528200: emitter budget scaling
// ---------------------------------------------------------------------------

/// The count base is `dword_5BF314[36 * a5]`, then scaled when
/// `a5 != 0 && (a5 != 10 || (dword_8287C0 & 1) == 0)` by
/// `(int)((double)base * a6)`.
pub fn sub_528200_enabled(emitter: i32, render_mode: i32) -> bool {
    emitter != 0 && (emitter != 10 || (render_mode & 1) == 0)
}

pub fn sub_528200_emitter_count(base: i32, scale: f32) -> i32 {
    (base as f64 * scale as f64) as i32
}

/// The random parity (`sub_5474D8(...) & 1`) selects the sign multiplier
/// applied to the spawned record's field 13.
pub fn sub_528200_sign(parity: u32) -> f32 {
    if parity & 1 != 0 {
        1.0
    } else {
        -1.0
    }
}

// ---------------------------------------------------------------------------
// 0x00527C90: secondary emitter count
// ---------------------------------------------------------------------------

/// `sub_527C90` @ `0x00527C90`: the comparison is on the raw float bits
/// `SLODWORD(a5) < 1101004800` (`0x41A00000`, i.e. 20.0).  Below that the
/// count becomes `(int)((double)base * a5 / (double)(int)divisor)`.
pub const SUB_527C90_THRESHOLD_BITS: i32 = 0x41A0_0000;

pub fn sub_527c90_count(base: i32, a5: f32, divisor: f32) -> i32 {
    if (a5.to_bits() as i32) < SUB_527C90_THRESHOLD_BITS {
        let divisor_i = divisor as i32;
        if divisor_i == 0 {
            return base;
        }
        (base as f64 * a5 as f64 / divisor_i as f64) as i32
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// 0x0050FC70: render-object pass predicates
// ---------------------------------------------------------------------------

/// `sub_50FC70` @ `0x0050FC70` condition to call `sub_50CC00`:
/// `(*(BYTE *)(v9 + 504) & 0x20) == 0 && *(DWORD *)(v9 + 2580) != 0 &&
///  *(DWORD *)(v9 + 2352) != 0 && *(DWORD *)(v9 + 2356) != 0`.
pub fn sub_50fc70_needs_cc00(
    flags_504: u32,
    field_2580: u32,
    field_2352: u32,
    field_2356: u32,
) -> bool {
    flags_504 & 0x20 == 0 && field_2580 != 0 && field_2352 != 0 && field_2356 != 0
}

/// The outer pass calls `sub_50ED00` only when byte `+4` is set and the
/// score at `+2308` is at least zero.
pub fn sub_50fc70_eligible(flag4: bool, score: i32) -> bool {
    flag4 && score >= 0
}

// ---------------------------------------------------------------------------
// 0x00505D70: selection-row marker
// ---------------------------------------------------------------------------

/// `sub_505D70` @ `0x00505D70` marker decision per row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub505d70Cell {
    Highlight,
    Missing,
    Value(i32),
}

pub fn sub_505d70_cell(i: i32, has_current: bool, current: i32, lookup: i32) -> Sub505d70Cell {
    if has_current && current != -1 && current == i {
        Sub505d70Cell::Highlight
    } else if lookup == -1 {
        Sub505d70Cell::Missing
    } else {
        Sub505d70Cell::Value(lookup)
    }
}

// ---------------------------------------------------------------------------
// 0x00525930: clear eligible slots
// ---------------------------------------------------------------------------

/// `sub_525930` @ `0x00525930` (disassembly fallback).  For each of the two
/// slots whose probe (`sub_54AFB0(dword_87EE54[i])`) is non-zero and whose
/// flag (`dword_87F328[2*i]`) is non-zero, the slot value at `87EE84+4*i`
/// and the flag are zeroed; the selected id `dword_87EE7C` is cleared too.
pub fn sub_525930_clear(probe: [bool; 2], slots: &mut [u32; 2], flags: &mut [u32; 2]) -> u32 {
    let mut selected = 0u32;
    for i in 0..2 {
        if !probe[i] || flags[i] == 0 {
            continue;
        }
        slots[i] = 0;
        flags[i] = 0;
        selected = 0;
    }
    selected
}

// ---------------------------------------------------------------------------
// 0x00526020: audio-device step
// ---------------------------------------------------------------------------

/// Outcome of the `sub_526020` state step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub526020Outcome {
    Idle,
    Restart,
    StartAttempt,
    RunNextIndex(i32),
    WaitNext,
}

/// `sub_526020` @ `0x00526020` (disassembly fallback).  The state word is
/// compared against `0x33`; a non-zero probe switches the fatal path and the
/// otherwise path advances `dword_87F33C` by one, forwarding the new index to
/// `sub_55FFA0`.
pub fn sub_526020_step(
    active: bool,
    status: i32,
    flag_348: i32,
    probe_ok: bool,
    next_index: i32,
    advance_ok: bool,
) -> Sub526020Outcome {
    if !active {
        return Sub526020Outcome::Idle;
    }
    if status == 0x33 {
        if flag_348 == 0 {
            return Sub526020Outcome::Idle;
        }
        return Sub526020Outcome::Restart;
    }
    if flag_348 == 0 {
        if probe_ok {
            Sub526020Outcome::StartAttempt
        } else {
            Sub526020Outcome::Idle
        }
    } else if advance_ok {
        Sub526020Outcome::RunNextIndex(next_index)
    } else {
        Sub526020Outcome::WaitNext
    }
}

/// `dword_87F33C = dword_87F33C + 1` in the advancing branch.
pub fn sub_526020_next_index(current: i32) -> i32 {
    current.wrapping_add(1)
}

// ---------------------------------------------------------------------------
// 0x005254A0: selection queue maintenance
// ---------------------------------------------------------------------------

/// `sub_5254A0` @ `0x005254A0`: `if (v > 1) v = 0` after `sub_525930`.
pub fn sub_5254a0_normalize_selector(selector: i32) -> i32 {
    if selector > 1 {
        0
    } else {
        selector
    }
}

/// When the selected slot leaves, `dword_87EE74[arg]` is decremented and the
/// 32-byte blocks are compacted left (`block[j] = block[j + 1]`).
pub fn sub_5254a0_compact<T: Copy>(blocks: &mut [T], count: &mut i32) {
    if *count > 0 {
        let new_count = (*count - 1) as usize;
        assert!(blocks.len() > new_count, "block storage is too short");
        for j in 0..new_count {
            blocks[j] = blocks[j + 1];
        }
        *count -= 1;
    }
}

// ---------------------------------------------------------------------------
// 0x005256A0: voice fade envelope arithmetic
// ---------------------------------------------------------------------------

/// `sub_5256A0` @ `0x005256A0` first branch:
/// `((base << 6) - base) << 8 + base`, arithmetic shift right by 14.
pub fn sub_5256a0_rate_fast(base: i32) -> i32 {
    ((base as i64 * 16129) >> 14) as i32
}

/// `(0x15F9 - progress) * 127 / 0x15F9` when `progress < 0x15F9`, else zero.
pub fn sub_5256a0_fade_level(progress: i32) -> i32 {
    if progress < 0x15f9 {
        ((0x15f9 - progress) as i64 * 127 / 0x15f9) as i32
    } else {
        0
    }
}

/// `(base * 127 * fade_level) >> 14`.
pub fn sub_5256a0_fade_rate(base: i32, progress: i32) -> i32 {
    let fade = sub_5256a0_fade_level(progress) as i64;
    ((base as i64 * 127 * fade) >> 14) as i32
}

/// The signed `var_C` block: `(var_C << 6)` divided by 65536 with
/// truncation towards zero (the decompiled sign-extension/sbb sequence).
pub fn sub_5256a0_q10_round(sample: i32) -> i32 {
    ((sample as i64 * 64) / 65536) as i32
}

// ---------------------------------------------------------------------------
// 0x00553E20: audio teardown helpers
// ---------------------------------------------------------------------------

/// `sub_553E20` @ `0x00553E20` runs three identical drain passes.
pub const SUB_553E20_DRAIN_PASSES: usize = 3;

/// Each queued record frees field `+28` and then field `+24` when non-zero.
/// The input pair is `[field_24, field_28]`; the result keeps that order.
pub fn sub_553e20_free_pair(slot: [u32; 2]) -> [Option<u32>; 2] {
    [
        if slot[0] != 0 { Some(slot[0]) } else { None },
        if slot[1] != 0 { Some(slot[1]) } else { None },
    ]
}

/// The header's third dword (`dword_9E9510 + 8`) is copied only when non-zero.
pub fn sub_553e20_preserve_size(header: [u32; 3]) -> Option<u32> {
    if header[2] != 0 {
        Some(header[2])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00504BDC: renderer type character
// ---------------------------------------------------------------------------

/// `sub_504BDC` @ `0x00504BDC`: `d -> 8`, `v -> 4`, `s -> 1`, otherwise 0
/// stored into `dword_8287C0`.
pub fn sub_504bdc_render_mode(first_char: u8) -> u32 {
    match first_char {
        b'd' => 8,
        b'v' => 4,
        b's' => 1,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x00558190: network pump timing
// ---------------------------------------------------------------------------

/// The advertised probe port is `htons(0x452)`.
pub const SUB_558190_PORT: u16 = 0x0452;

pub fn sub_558190_timeout_ms(now_ms: i64) -> i64 {
    now_ms + 4
}

pub fn sub_558190_next_deadline(now_ms: i64) -> i64 {
    now_ms + 60_000
}

/// Only a four-byte datagram that passes the validator triggers good-byte
/// handling.
pub fn sub_558190_recv_ok(len: i32, validated: bool) -> bool {
    len == 4 && validated
}

/// The deadline comparison is `v0 < sub_556150()`, i.e. `now > deadline`.
pub fn sub_558190_heartbeat_due(deadline_ms: i64, now_ms: i64) -> bool {
    now_ms > deadline_ms
}

// ---------------------------------------------------------------------------
// 0x0054EAD0: message pump helpers
// ---------------------------------------------------------------------------

/// If the window mode byte is non-zero the stored origin is reset to `(0, 0)`;
/// otherwise the client rectangle top-left is stored.
pub fn sub_54ead0_window_origin(foreground_mode: bool, client_origin: (i32, i32)) -> (i32, i32) {
    if foreground_mode {
        (0, 0)
    } else {
        client_origin
    }
}

/// `TranslateMessage` is skipped when the suppress flag is set or when the
/// filter returns non-zero; it also only runs for a non-zero message.
pub fn sub_54ead0_should_translate(
    message_nonzero: bool,
    suppressed: bool,
    filter_result: i32,
) -> bool {
    message_nonzero && !suppressed && filter_result == 0
}

// ---------------------------------------------------------------------------
// 0x005168D0: LAN racer wait helpers
// ---------------------------------------------------------------------------

/// After the setup the wait deadline is `dword_9E6D54 + 5760`.
pub const SUB_5168D0_TIMEOUT: i32 = 5760;

pub fn sub_5168d0_deadline(now: i32) -> i32 {
    now.wrapping_add(SUB_5168D0_TIMEOUT)
}

/// The loop ends successfully once the contacted count equals the expected
/// racer count (`dword_826566 >> 16 == v11`).
pub fn sub_5168d0_success(contacted: i32, expected: i32) -> bool {
    contacted == expected
}

/// The progress text uses `v8 - 1` and `v11 - 1` for the seven-segment-style
/// "Contacted %d of %d racers." message.
pub fn sub_5168d0_progress(contacted: u32, expected: u32) -> (u32, u32) {
    (contacted.wrapping_sub(1), expected.wrapping_sub(1))
}

// ---------------------------------------------------------------------------
// 0x005522A0: stream header fields
// ---------------------------------------------------------------------------

/// Fields read by `sub_5522A0` @ `0x005522A0`.  `*(int *)(v4 + 13) >> 24`
/// reads byte 16, the next two dwords read bytes 17, 18 and 19; the two dword
/// fields at `+15` and `+16` are added into both counts; the word at `+10`
/// and the relative dword at `+20` are copied verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub5522a0Fields {
    pub at16: u8,
    pub at17: u8,
    pub at18: u8,
    pub at19: u8,
    pub sum: u32,
    pub word_at10: u16,
    pub rel_at20: i32,
}

pub fn sub_5522a0_parse(v4: &[u8]) -> Sub5522a0Fields {
    assert!(v4.len() >= 24, "need 24 header bytes");
    Sub5522a0Fields {
        at16: v4[16],
        at17: v4[17],
        at18: v4[18],
        at19: v4[19],
        sum: v4[18] as u32 + v4[19] as u32,
        word_at10: u16::from_le_bytes([v4[10], v4[11]]),
        rel_at20: read_i32_le(v4, 20),
    }
}

/// `v9 = v8 * v6 + 7; LOBYTE(v9) &= 0xF8;` and the result is `v9 >> 3`.
pub fn sub_5522a0_round_blocks(width: i32, height: i32) -> i32 {
    let v9 = width.wrapping_mul(height).wrapping_add(7);
    (v9 & !7) >> 3
}

/// `sub_56C9F0` is selected when the tag bits equal two, the word at `+10`
/// exceeds 255, or the high word at `+30` exceeds 0xFF; otherwise `sub_56C9B0`.
pub fn sub_5522a0_choose_word(tag_bits: u32, word_at10: u16, hiword_at30: u16) -> bool {
    tag_bits == 2 || word_at10 > 255 || hiword_at30 > 255
}

// ---------------------------------------------------------------------------
// 0x0050CC00: camera-follow depth gate
// ---------------------------------------------------------------------------

/// `sub_50CC00` @ `0x0050CC00`: with a non-1 view kind and a live `v14`
/// stream, `v6 = pos.x * m19 + pos.y * m22 + pos.z * m25 + m16`; the body
/// proceeds only when `v6 <= 100.0` and `-v14[21] <= v6`.
pub fn sub_50cc00_gate(
    mode: i32,
    has_v14: bool,
    pos: [f32; 3],
    matrix: [f32; 3],
    trans: f32,
    v14_field21: f32,
) -> Option<f32> {
    if mode == 1 || !has_v14 {
        return None;
    }
    let v6 = pos[0] * matrix[0] + pos[1] * matrix[1] + pos[2] * matrix[2] + trans;
    if v6 <= 100.0 && -v14_field21 <= v6 {
        Some(v6)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x005433D0: particle-matrix projection
// ---------------------------------------------------------------------------

/// `sub_5433D0` @ `0x005433D0`: `v14/v16/v18` are column-wise products of the
/// matrix rows at `+68`, `+80`, `+92` with `(a2, a3, a4)`, followed by the
/// translation at `+56`, `+60`, `+64`.
pub fn sub_5433d0_transform(rows: &[[f32; 3]; 3], origin: [f32; 3], input: [f32; 3]) -> [f32; 3] {
    [
        input[0] * rows[0][0] + input[1] * rows[1][0] + input[2] * rows[2][0] + origin[0],
        input[0] * rows[0][1] + input[1] * rows[1][1] + input[2] * rows[2][1] + origin[1],
        input[0] * rows[0][2] + input[1] * rows[1][2] + input[2] * rows[2][2] + origin[2],
    ]
}

/// `fabs(v19) != 0 ? 1.0 / v19 : 65535.0` with the result stored as `float`.
pub fn sub_5433d0_inv_depth(z: f32) -> f32 {
    if z != 0.0 {
        1.0 / z
    } else {
        65535.0
    }
}

/// `v22 = v7 * dword_8B1C20`, lower bound `dword_8B1C20 * dbl_5A9DA3`; values
/// are clamped into the inclusive range above the lower bound and below the
/// maximum.
pub fn sub_5433d0_clamp_metric(value: f32, maximum: f32, lower_ratio: f64) -> f32 {
    let lower = maximum as f64 * lower_ratio;
    let v = value as f64;
    if v >= lower {
        if v > maximum as f64 {
            maximum
        } else {
            value
        }
    } else {
        lower as f32
    }
}

/// `100 * v21 + 5 * i` indexes the state dword arrays.
pub const fn sub_5433d0_state_index(base: usize, i: usize) -> usize {
    100 * base + 5 * i
}

// ---------------------------------------------------------------------------
// 0x005395C0: sun-flare position
// ---------------------------------------------------------------------------

/// `sub_5395C0` @ `0x005395C0`: `v11 = base + row6 * s1`, then
/// `v12 = v11 + row9 * s2` for both flare blocks; the redraw calls are
/// intentionally left to the caller.
pub fn sub_5395c0_flare_position(
    base: [f32; 3],
    row6: [f32; 3],
    row9: [f32; 3],
    s1: f32,
    s2: f32,
) -> [f32; 3] {
    let x0 = base[0] + row6[0] * s1;
    let y0 = base[1] + row6[1] * s1;
    let z0 = base[2] + row6[2] * s1;
    [x0 + row9[0] * s2, y0 + row9[1] * s2, z0 + row9[2] * s2]
}

/// `(dword_853B5C & 0x3F) * flt_5A976C`.
pub fn sub_5395c0_phase(tick: i32, step: f32) -> f32 {
    (tick & 0x3f) as f32 * step
}

// ---------------------------------------------------------------------------
// 0x0050BBB0: steering integration helpers
// ---------------------------------------------------------------------------

/// `v19 = field1084 * c1 + (double)field1256 * c2`.
pub fn sub_50bbb0_weight(field1084: f32, field1256: i32, c1: f32, c2: f64) -> f64 {
    field1084 as f64 * c1 as f64 + field1256 as f64 * c2
}

/// The decompiled range test: below the lower bound use the bound, above the
/// upper bound clamp to the maximum, otherwise keep the value.
pub fn sub_50bbb0_clamp(value: f64, lower: f64, upper: f64) -> f64 {
    if value >= lower {
        if value > upper {
            upper
        } else {
            value
        }
    } else {
        lower
    }
}

/// Integration, wrap-to-1.0 loop and minimum lift loop of `sub_50BBB0`.
/// `wrap_step` is `flt_59E2E7` (negative in retail); the iteration guard only
/// protects against a non-terminating parameter choice in tests.
pub fn sub_50bbb0_integrate(
    acc: f32,
    dt: i32,
    v19: f64,
    rate: f64,
    wrap_step: f32,
    floor: f64,
) -> f32 {
    let mut value = acc;
    if v19.abs() != 0.0 && dt > 0 {
        value = (dt as f64 * rate * v19 + acc as f64) as f32;
    }
    let mut guard = 0usize;
    while value > 1.0 && wrap_step < 0.0 && guard < 100_000 {
        value = (value + wrap_step) as f32;
        guard += 1;
    }
    guard = 0;
    while (value as f64) < floor && guard < 100_000 {
        value += 1.0;
        guard += 1;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x00511790: menu state timing helpers
// ---------------------------------------------------------------------------

/// `v1 = max(0, now - start); v5 = v1 / 120`.
pub fn sub_511790_elapsed_slices(now: i32, start: i32) -> i32 {
    let delta = now as i64 - start as i64;
    let v1 = if delta >= 0 { delta } else { 0 };
    (v1 / 120) as i32
}

/// The case table is active only while `v5 < 600`.
pub fn sub_511790_short_window(slices: i32) -> bool {
    slices < 600
}

/// The first stage writes `1` into all 32 entries of the `dword_8294DC` row.
pub fn sub_511790_reset_row() -> [i32; 32] {
    [1; 32]
}

/// The probe path falls through to `sub_512880` when the probed slot is zero
/// or the helper result `v6` is non-zero.
pub fn sub_511790_should_fallback(probe_slot: i32, v6: i32) -> bool {
    probe_slot == 0 || v6 != 0
}

// ---------------------------------------------------------------------------
// 0x00514450: lobby connection gates
// ---------------------------------------------------------------------------

/// Mode 2 when byte `+158` is non-zero, otherwise mode 3.
pub fn sub_514450_mode(flag158: bool) -> i32 {
    if flag158 {
        2
    } else {
        3
    }
}

/// Full gate of `sub_514450`: live node with non-zero `[43]`, banner present,
/// not online, and a non-zero lobby wait result.  Success returns the trailing
/// `5`; any failed gate returns `None` (the zero return path).
pub fn sub_514450_gate(
    node_present: bool,
    node43_nonzero: bool,
    banner_present: bool,
    online: bool,
    lobby_ok: bool,
) -> Option<i32> {
    if !node_present || !node43_nonzero || !banner_present || online {
        return None;
    }
    if !lobby_ok {
        return None;
    }
    Some(5)
}

// ---------------------------------------------------------------------------
// 0x00520880: race-list row arithmetic
// ---------------------------------------------------------------------------

/// `v24 = i * v25[7] + v25[6]`.
pub fn sub_520880_row_offset(i: i32, step: i32, base: i32) -> i32 {
    i.wrapping_mul(step).wrapping_add(base)
}

/// Bit 2 of the row flags (`v26[504] & 4`) selects the alternate colour.
pub fn sub_520880_alternate_colour(flags_504: u32) -> bool {
    flags_504 & 4 != 0
}

/// The player row check is `*((DWORD *)v26 + 171) == 1`.
pub fn sub_520880_is_player(row_171: i32) -> bool {
    row_171 == 1
}

// ---------------------------------------------------------------------------
// 0x00574D80: serial-buffer key composition
// ---------------------------------------------------------------------------

/// `sub_574D80` @ `0x00574D80`: copies `prefix`, appends the suffix selected
/// by the incoming `v6` flag (passed as `suffix`), measures
/// `v14 = strlen(buffer) + 1`, appends `tail` over the terminator and returns
/// `~v14` together with the composed string.
pub fn sub_574d80_compose(prefix: &str, suffix: &str, tail: &str) -> (String, u32) {
    let mut buffer = String::with_capacity(prefix.len() + suffix.len() + tail.len());
    buffer.push_str(prefix);
    buffer.push_str(suffix);
    let v14 = (buffer.len() + 1) as u32;
    buffer.push_str(tail);
    let negative = !v14;
    (buffer, negative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_513b30_row_layout_matches_decompiled_fields() {
        let mut record = [0u8; 16];
        record[10] = 0x05;
        record[12] = 0x07;
        record[14] = 0x09;
        assert_eq!(sub_513b30_row_fields(&record), (7, 9));
        assert_eq!(sub_513b30_next_y(120, 23), 153);
        assert_eq!(sub_513b30_next_y(0, 0), 10);
    }

    #[test]
    fn sub_520e40_branch_and_threshold() {
        assert_eq!(sub_520e40_branch(false, 1), None);
        assert_eq!(sub_520e40_branch(true, 1), Some(Sub520e40Branch::Mode1));
        assert_eq!(sub_520e40_branch(true, 2), Some(Sub520e40Branch::Mode2));
        assert_eq!(sub_520e40_branch(true, 0), Some(Sub520e40Branch::Other));
        assert_eq!(sub_520e40_branch(true, 3), Some(Sub520e40Branch::Other));
        assert!(sub_520e40_mode1_hits(100, 0.5, 100));
        assert!(!sub_520e40_mode1_hits(100, 0.25, 101));
    }

    #[test]
    fn sub_525eb0_bnk_gate_table() {
        assert_eq!(sub_525eb0_bnk_name("track01"), "track01.bnk");
        assert_eq!(
            sub_525eb0_decide(true, false, true, 3, 77, 1234, 0),
            Some(Sub525eb0State {
                field_34c: 77,
                field_354: 1234,
                loaded: true
            })
        );
        assert_eq!(
            sub_525eb0_decide(true, false, true, 7, 77, 1234, 999),
            Some(Sub525eb0State {
                field_34c: 77,
                field_354: 999,
                loaded: true
            })
        );
        assert_eq!(sub_525eb0_decide(false, false, true, 3, 1, 2, 3), None);
        assert_eq!(sub_525eb0_decide(true, true, true, 3, 1, 2, 3), None);
        assert_eq!(sub_525eb0_decide(true, false, false, 3, 1, 2, 3), None);
        assert_eq!(sub_525eb0_decide(true, false, true, -1, 1, 2, 3), None);
    }

    #[test]
    fn sub_577840_release_gate_and_retry_cap() {
        assert!(sub_577840_needs_release(true, true));
        assert!(!sub_577840_needs_release(true, false));
        assert!(!sub_577840_needs_release(false, true));
        assert_eq!(sub_577840_retry_count(&[true; 4], false), 4);
        assert_eq!(sub_577840_retry_count(&[true, false, true, true], false), 1);
        assert_eq!(sub_577840_retry_count(&[true, true, false, true], false), 2);
        assert_eq!(sub_577840_retry_count(&[false; 4], false), 0);
        assert_eq!(sub_577840_retry_count(&[true; 4], true), 1);
    }

    #[test]
    fn sub_508c30_fce_art_asset_gates() {
        assert!(sub_508c30_alloc_possible(100, 20));
        assert!(!sub_508c30_alloc_possible(0, 20));
        assert!(!sub_508c30_alloc_possible(100, 0));
        assert_eq!(sub_508c30_asset_offset(1000, 24), 1024);
        assert!(sub_508c30_result(true, 100, 20));
        assert!(!sub_508c30_result(false, 100, 20));
        assert!(!sub_508c30_result(true, 0, 20));
        assert!(!sub_508c30_result(true, 100, 0));
    }

    #[test]
    fn sub_577220_queue_tail_table() {
        assert_eq!(sub_577220_tail(true, 5, 5, false, 77), 0);
        assert_eq!(sub_577220_tail(true, 5, 5, true, 77), 77);
        assert_eq!(sub_577220_tail(false, 3, 2, false, 88), 88);
        assert_eq!(sub_577220_tail(false, 2, 2, false, 88), 0);
        assert_eq!(sub_577220_tail(false, -1, 2, true, 88), 88);
        assert_eq!(sub_577220_tail(false, 3, 2, false, 0), 0);
    }

    #[test]
    fn sub_53da50_player_selection_table() {
        assert_eq!(sub_53da50_player_selection(0), Some((0, 0x008b_0068)));
        assert_eq!(sub_53da50_player_selection(1), Some((1, 0x008b_0770)));
        assert_eq!(sub_53da50_player_selection(2), None);
        assert!(sub_53da50_falls_back(0));
        assert!(!sub_53da50_falls_back(5));
    }

    #[test]
    fn sub_5113e0_extra_call_and_fpu_mask() {
        assert_eq!(sub_5113e0_extra_call(true, false), Some(0));
        assert_eq!(sub_5113e0_extra_call(true, true), Some(0));
        assert_eq!(sub_5113e0_extra_call(false, true), Some(1));
        assert_eq!(sub_5113e0_extra_call(false, false), None);
        assert_eq!(sub_5113e0_fpu_clear(0x1234_5678), 0x1234_5078);
        assert_eq!(sub_5113e0_fpu_clear(0xffff_f0ff), 0xffff_f0ff);
    }

    #[test]
    fn sub_5593b0_socket_setup_helpers() {
        assert_eq!(SUB_5593B0_BACKLOG, 5);
        assert_eq!(sub_5593b0_port(5000, Some(1234)), Some(5000));
        assert_eq!(sub_5593b0_port(0, Some(1234)), Some(1234));
        assert_eq!(sub_5593b0_port(0, None), None);
        assert!(sub_5593b0_listen_ok(true, 0, true, 1));
        assert!(!sub_5593b0_listen_ok(false, 0, true, 1));
        assert!(!sub_5593b0_listen_ok(true, -1, true, 1));
        assert!(!sub_5593b0_listen_ok(true, 0, false, 1));
        assert!(!sub_5593b0_listen_ok(true, 0, true, 0));
    }

    #[test]
    fn sub_505820_margin_accumulation() {
        assert_eq!(sub_505820_accumulate(10, [0.4; 4]), 11);
        assert_eq!(sub_505820_accumulate(7, [0.6; 4]), 9);
        assert_eq!(sub_505820_accumulate(0, [1.9, 0.0, 0.0, 0.0]), 1);
        assert_eq!(sub_505820_accumulate(3, [0.5, 0.25, 0.25, 0.0]), 4);
    }

    #[test]
    fn sub_505c00_and_sub_505a60_row_helpers() {
        assert_eq!(sub_505c00_row_count(5), 5);
        assert_eq!(sub_505c00_row_count(0), 0);
        assert_eq!(sub_505c00_row_count(-3), 0);
        assert!(sub_505c00_row_is_number(0));
        assert!(!sub_505c00_row_is_number(-1));
        assert!(sub_505c00_row_is_number(7));
        assert_eq!(SUB_505A60_ROWS, 4);
        assert!(sub_505a60_has_value(1, 0));
        assert!(sub_505a60_has_value(1, 1));
        assert!(!sub_505a60_has_value(1, 2));
        assert!(!sub_505a60_has_value(-1, 0));
    }

    #[test]
    fn sub_542af0_spawn_position_and_offsets() {
        let p = sub_542af0_spawn([0.5, 2.0, 1.0], 10.0, 0.25, 3.0, -1.0, [100.0, 5.0, 50.0]);
        assert!((p[0] - 91.25).abs() < 1e-4);
        assert!((p[1] - 10.0).abs() < 1e-5);
        assert!((p[2] - 42.5).abs() < 1e-4);
        assert_eq!(sub_542af0_tint_offset(2, 3), 19_236);
        assert_eq!(sub_542af0_position_offset(2, 3), 4_809);
        assert_eq!(sub_542af0_tint_offset(0, 0), 0);
    }

    #[test]
    fn sub_527010_box_mask_and_rotation() {
        assert_eq!(sub_527010_corner_mask([2.0, 0.0, -2.0], 1.0, -1.0), 0x12);
        assert_eq!(sub_527010_corner_mask([0.0, 0.0, 0.0], 1.0, -1.0), 0);
        assert_eq!(sub_527010_corner_mask([-2.0, 2.0, 2.0], 1.0, -1.0), 0x29);
        assert!(!sub_527010_any_visible([0x12; 4]));
        assert!(sub_527010_any_visible([0x12, 0x12, 0x12, 0]));
        let matrix = [[1.0, 4.0, 7.0], [2.0, 5.0, 8.0], [3.0, 6.0, 9.0]];
        assert_eq!(sub_527010_rotate([1.0, 0.0, 0.0], &matrix), [1.0, 4.0, 7.0]);
        assert_eq!(
            sub_527010_rotate([1.0, 1.0, 1.0], &matrix),
            [6.0, 15.0, 24.0]
        );
    }

    #[test]
    fn sub_548c58_stereo_buffer_helpers() {
        assert_eq!(sub_548c58_alloc_bytes(100), 20_800);
        assert_eq!(sub_548c58_alloc_bytes(0), 20_000);
        assert_eq!(sub_548c58_window(10, 2, 5), 4);
        assert_eq!(sub_548c58_window(10, 0, 1), 2);
        assert_eq!(sub_548c58_window(10, 2, 0), 10);
        let mut pairs = [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]];
        sub_548c58_swap_pairs(&mut pairs);
        assert_eq!(pairs, [[2.0, 1.0], [4.0, 3.0], [6.0, 5.0]]);
    }

    #[test]
    fn sub_528200_and_sub_527c90_emitter_budgets() {
        assert!(sub_528200_enabled(3, 1));
        assert!(sub_528200_enabled(10, 0));
        assert!(!sub_528200_enabled(10, 1));
        assert!(!sub_528200_enabled(0, 0));
        assert_eq!(sub_528200_emitter_count(100, 0.5), 50);
        assert_eq!(sub_528200_emitter_count(7, 0.5), 3);
        assert_eq!(sub_528200_emitter_count(-7, 0.5), -3);
        assert_eq!(sub_528200_sign(1), 1.0);
        assert_eq!(sub_528200_sign(2), -1.0);
        assert_eq!(sub_527c90_count(100, 19.5, 10.0), 195);
        assert_eq!(sub_527c90_count(100, 2.5, 10.9), 25);
        assert_eq!(sub_527c90_count(100, 20.0, 10.0), 100);
        assert_eq!(sub_527c90_count(100, 0.0, 10.0), 0);
        assert_eq!(sub_527c90_count(100, -10.0, 10.0), -100);
    }

    #[test]
    fn sub_50fc70_and_sub_505d70_render_predicates() {
        assert!(sub_50fc70_needs_cc00(0, 1, 1, 1));
        assert!(!sub_50fc70_needs_cc00(0x20, 1, 1, 1));
        assert!(!sub_50fc70_needs_cc00(0, 0, 1, 1));
        assert!(!sub_50fc70_needs_cc00(0, 1, 0, 1));
        assert!(!sub_50fc70_needs_cc00(0, 1, 1, 0));
        assert!(sub_50fc70_eligible(true, 0));
        assert!(!sub_50fc70_eligible(true, -1));
        assert!(!sub_50fc70_eligible(false, 5));
        assert_eq!(sub_505d70_cell(2, true, 2, -1), Sub505d70Cell::Highlight);
        assert_eq!(sub_505d70_cell(2, true, -1, -1), Sub505d70Cell::Missing);
        assert_eq!(sub_505d70_cell(2, true, -1, 5), Sub505d70Cell::Value(5));
        assert_eq!(sub_505d70_cell(0, false, 0, -1), Sub505d70Cell::Missing);
    }

    #[test]
    fn sub_525930_clear_eligible_slots() {
        let mut slots = [7u32, 8];
        let mut flags = [1u32, 0];
        assert_eq!(sub_525930_clear([true, true], &mut slots, &mut flags), 0);
        assert_eq!(slots, [0, 8]);
        assert_eq!(flags, [0, 0]);

        let mut slots = [7u32, 8];
        let mut flags = [1u32, 1];
        sub_525930_clear([false, true], &mut slots, &mut flags);
        assert_eq!(slots, [7, 0]);
        assert_eq!(flags, [1, 0]);
    }

    #[test]
    fn sub_526020_and_5254a0_state_tables() {
        use Sub526020Outcome::*;
        assert_eq!(sub_526020_step(false, 0x33, 1, true, 5, true), Idle);
        assert_eq!(sub_526020_step(true, 0x33, 0, true, 5, true), Idle);
        assert_eq!(sub_526020_step(true, 0x33, 1, true, 5, true), Restart);
        assert_eq!(sub_526020_step(true, 0, 0, false, 5, true), Idle);
        assert_eq!(sub_526020_step(true, 0, 0, true, 5, true), StartAttempt);
        assert_eq!(sub_526020_step(true, 0, 1, true, 5, true), RunNextIndex(5));
        assert_eq!(sub_526020_step(true, 0, 1, true, 5, false), WaitNext);
        assert_eq!(sub_526020_next_index(-1), 0);
        assert_eq!(sub_526020_next_index(i32::MAX), i32::MIN);

        assert_eq!(sub_5254a0_normalize_selector(2), 0);
        assert_eq!(sub_5254a0_normalize_selector(3), 0);
        assert_eq!(sub_5254a0_normalize_selector(1), 1);
        assert_eq!(sub_5254a0_normalize_selector(0), 0);
        assert_eq!(sub_5254a0_normalize_selector(-1), -1);
        let mut blocks = [[0u32], [1], [2], [3]];
        let mut count = 4i32;
        sub_5254a0_compact(&mut blocks, &mut count);
        assert_eq!(count, 3);
        assert_eq!(blocks, [[1], [2], [3], [3]]);
    }

    #[test]
    fn sub_5256a0_voice_envelope_formulas() {
        assert_eq!(sub_5256a0_rate_fast(0), 0);
        assert_eq!(sub_5256a0_rate_fast(1000), 984);
        assert_eq!(sub_5256a0_rate_fast(16384), 16129);
        assert_eq!(sub_5256a0_fade_level(0), 127);
        assert_eq!(sub_5256a0_fade_level(2812), 63);
        assert_eq!(sub_5256a0_fade_level(5000), 14);
        assert_eq!(sub_5256a0_fade_level(5625), 0);
        assert_eq!(sub_5256a0_fade_rate(1000, 2812), 488);
        assert_eq!(sub_5256a0_fade_rate(0, 0), 0);
        assert_eq!(sub_5256a0_q10_round(1024), 1);
        assert_eq!(sub_5256a0_q10_round(-1024), -1);
        assert_eq!(sub_5256a0_q10_round(1023), 0);
        assert_eq!(sub_5256a0_q10_round(-1023), 0);
        assert_eq!(sub_5256a0_q10_round(1025), 1);
    }

    #[test]
    fn sub_553e20_audio_teardown_helpers() {
        assert_eq!(SUB_553E20_DRAIN_PASSES, 3);
        assert_eq!(sub_553e20_free_pair([0, 28]), [None, Some(28)]);
        assert_eq!(sub_553e20_free_pair([24, 0]), [Some(24), None]);
        assert_eq!(sub_553e20_free_pair([0, 0]), [None, None]);
        assert_eq!(sub_553e20_preserve_size([0, 0, 0]), None);
        assert_eq!(sub_553e20_preserve_size([1, 2, 4096]), Some(4096));
    }

    #[test]
    fn sub_504bdc_render_mode_character() {
        assert_eq!(sub_504bdc_render_mode(b'd'), 8);
        assert_eq!(sub_504bdc_render_mode(b'v'), 4);
        assert_eq!(sub_504bdc_render_mode(b's'), 1);
        assert_eq!(sub_504bdc_render_mode(b'x'), 0);
        assert_eq!(sub_504bdc_render_mode(0), 0);
    }

    #[test]
    fn sub_558190_network_pump_arithmetic() {
        assert_eq!(SUB_558190_PORT, 0x0452);
        assert_eq!(sub_558190_timeout_ms(100), 104);
        assert_eq!(sub_558190_next_deadline(100), 60_100);
        assert!(sub_558190_recv_ok(4, true));
        assert!(!sub_558190_recv_ok(4, false));
        assert!(!sub_558190_recv_ok(5, true));
        assert!(sub_558190_heartbeat_due(100, 101));
        assert!(!sub_558190_heartbeat_due(100, 100));
    }

    #[test]
    fn sub_54ead0_message_pump_helpers() {
        assert_eq!(sub_54ead0_window_origin(true, (11, 22)), (0, 0));
        assert_eq!(sub_54ead0_window_origin(false, (11, 22)), (11, 22));
        assert!(sub_54ead0_should_translate(true, false, 0));
        assert!(!sub_54ead0_should_translate(false, false, 0));
        assert!(!sub_54ead0_should_translate(true, true, 0));
        assert!(!sub_54ead0_should_translate(true, false, 1));
    }

    #[test]
    fn sub_5168d0_lan_wait_helpers() {
        assert_eq!(SUB_5168D0_TIMEOUT, 5760);
        assert_eq!(sub_5168d0_deadline(1000), 6760);
        assert!(sub_5168d0_success(8, 8));
        assert!(!sub_5168d0_success(7, 8));
        assert_eq!(sub_5168d0_progress(3, 8), (2, 7));
        assert_eq!(sub_5168d0_progress(0, 8), (u32::MAX, 7));
    }

    #[test]
    fn sub_5522a0_stream_header_fields() {
        let mut header = [0u8; 24];
        header[10] = 0x34;
        header[11] = 0x12;
        header[16] = 1;
        header[17] = 2;
        header[18] = 3;
        header[19] = 4;
        header[20] = 0xd0;
        header[21] = 0x02;
        assert_eq!(
            sub_5522a0_parse(&header),
            Sub5522a0Fields {
                at16: 1,
                at17: 2,
                at18: 3,
                at19: 4,
                sum: 7,
                word_at10: 0x1234,
                rel_at20: 720
            }
        );
        assert_eq!(sub_5522a0_round_blocks(5, 7), 5);
        assert_eq!(sub_5522a0_round_blocks(13, 3), 5);
        assert_eq!(sub_5522a0_round_blocks(0, 0), 0);
        assert!(sub_5522a0_choose_word(2, 10, 10));
        assert!(sub_5522a0_choose_word(0, 256, 10));
        assert!(sub_5522a0_choose_word(0, 10, 256));
        assert!(!sub_5522a0_choose_word(1, 10, 10));
    }

    #[test]
    fn sub_50cc00_camera_follow_gate() {
        assert_eq!(
            sub_50cc00_gate(0, true, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0], 0.0, 0.0),
            Some(6.0)
        );
        assert_eq!(
            sub_50cc00_gate(0, true, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0], 0.0, -6.0),
            Some(6.0)
        );
        assert_eq!(
            sub_50cc00_gate(0, true, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0], 0.0, -6.5),
            None
        );
        assert_eq!(
            sub_50cc00_gate(1, true, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0], 0.0, 0.0),
            None
        );
        assert_eq!(
            sub_50cc00_gate(0, false, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0], 0.0, 0.0),
            None
        );
        assert_eq!(
            sub_50cc00_gate(0, true, [101.0, 0.0, 0.0], [1.0, 1.0, 1.0], 0.0, 0.0),
            None
        );
    }

    #[test]
    fn sub_5433d0_particle_projection_helpers() {
        let rows = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        assert_eq!(
            sub_5433d0_transform(&rows, [10.0, 20.0, 30.0], [1.0, 0.0, 0.0]),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(
            sub_5433d0_transform(&rows, [10.0, 20.0, 30.0], [1.0, 1.0, 1.0]),
            [22.0, 35.0, 48.0]
        );
        assert_eq!(sub_5433d0_inv_depth(2.0), 0.5);
        assert_eq!(sub_5433d0_inv_depth(0.0), 65535.0);
        assert_eq!(sub_5433d0_inv_depth(-4.0), -0.25);
        assert_eq!(sub_5433d0_clamp_metric(5.0, 10.0, 0.25), 5.0);
        assert_eq!(sub_5433d0_clamp_metric(20.0, 10.0, 0.25), 10.0);
        assert_eq!(sub_5433d0_clamp_metric(1.0, 10.0, 0.25), 2.5);
        assert_eq!(sub_5433d0_state_index(2, 3), 215);
    }

    #[test]
    fn sub_5395c0_flare_position_rows() {
        assert_eq!(
            sub_5395c0_flare_position(
                [10.0, 20.0, 30.0],
                [1.0, 2.0, 3.0],
                [4.0, 5.0, 6.0],
                2.0,
                0.5
            ),
            [14.0, 26.5, 39.0]
        );
        assert_eq!(sub_5395c0_phase(65, 0.125), 0.125);
        assert_eq!(sub_5395c0_phase(63, 0.5), 31.5);
    }

    #[test]
    fn sub_50bbb0_steering_integration_helpers() {
        assert_eq!(sub_50bbb0_weight(2.0, 4, 0.5, 0.25), 2.0);
        assert_eq!(sub_50bbb0_clamp(2.0, 0.1, 1.5), 1.5);
        assert_eq!(sub_50bbb0_clamp(-1.0, 0.1, 1.5), 0.1);
        assert_eq!(sub_50bbb0_clamp(1.0, 0.1, 1.5), 1.0);
        let a = sub_50bbb0_integrate(0.5, 10, 0.01, 0.5, -0.25, 0.0);
        assert!((a - 0.55).abs() < 1e-6);
        let b = sub_50bbb0_integrate(1.3, 0, 0.01, 0.5, -0.25, 0.0);
        assert!((b - 0.8).abs() < 1e-5);
        let c = sub_50bbb0_integrate(0.3, 0, 0.0, 0.5, -0.25, 0.9);
        assert!((c - 1.3).abs() < 1e-5);
    }

    #[test]
    fn sub_511790_menu_timing_helpers() {
        assert_eq!(sub_511790_elapsed_slices(1000, 900), 0);
        assert_eq!(sub_511790_elapsed_slices(1020, 900), 1);
        assert_eq!(sub_511790_elapsed_slices(119, 120), 0);
        assert_eq!(sub_511790_elapsed_slices(72_900, 900), 600);
        assert!(sub_511790_short_window(599));
        assert!(!sub_511790_short_window(600));
        assert_eq!(sub_511790_reset_row(), [1; 32]);
        assert!(sub_511790_should_fallback(0, 0));
        assert!(!sub_511790_should_fallback(1, 0));
        assert!(sub_511790_should_fallback(1, 5));
    }

    #[test]
    fn sub_514450_lobby_gate_table() {
        assert_eq!(sub_514450_mode(true), 2);
        assert_eq!(sub_514450_mode(false), 3);
        assert_eq!(sub_514450_gate(true, true, true, false, true), Some(5));
        assert_eq!(sub_514450_gate(false, true, true, false, true), None);
        assert_eq!(sub_514450_gate(true, false, true, false, true), None);
        assert_eq!(sub_514450_gate(true, true, false, false, true), None);
        assert_eq!(sub_514450_gate(true, true, true, true, true), None);
        assert_eq!(sub_514450_gate(true, true, true, false, false), None);
    }

    #[test]
    fn sub_520880_race_list_arithmetic() {
        assert_eq!(sub_520880_row_offset(3, 64, 10), 202);
        assert_eq!(sub_520880_row_offset(0, 64, 10), 10);
        assert!(sub_520880_alternate_colour(4));
        assert!(!sub_520880_alternate_colour(0));
        assert!(sub_520880_alternate_colour(0xffff_fffc));
        assert!(sub_520880_is_player(1));
        assert!(!sub_520880_is_player(2));
    }

    #[test]
    fn sub_574d80_composes_key_and_negative_length() {
        let (text, negative) = sub_574d80_compose("ab", "Z", "xy");
        assert_eq!(text, "abZxy");
        assert_eq!(negative, 0xffff_fffb);
        let (text, negative) = sub_574d80_compose("", "", "");
        assert_eq!(text, "");
        assert_eq!(negative, 0xffff_fffe);
    }
}
