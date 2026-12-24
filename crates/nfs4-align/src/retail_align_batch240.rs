//! Retail 4.50 function alignment batch 240.
//!
//! The functions below transcribe bodies selected from the Hex-Rays listing
//! under `re/decompiled/all/` (index `re/decompiled/index.json`).  Every
//! address is the original entry point in the image based at `0x00400000`.
//! Each addressed function is an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`, re-checked
//! against `docs/FUNCTION_ALIGNMENT.md`, all Rust sources and the pending
//! ledger snippets before landing.
//!
//! The batch covers the clean tail window `0x00579560..0x00589810` (audio
//! synthesis, decoder scheduling and the MPEG/L2-like block helpers).
//! Arithmetic-only
//! bodies are rendered as ordinary Rust with explicit saturation and wrapping;
//! bodies whose work is delegated to large external decoders model the
//! deterministic part and are reported as `partial`.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00579560: output format selection
// ---------------------------------------------------------------------------

/// Resolved output configuration written by `sub_579560`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioOutConfig {
    pub sample_rate: i32,
    pub bits: i32,
    pub channels: i32,
    pub block: i32,
    pub flag: i32,
    pub handle_a: i32,
    pub handle_b: i32,
    pub extra: i32,
    pub mode_tag: i32,
    pub stereo_hint: i32,
}

impl AudioOutConfig {
    /// Defaults assigned before the option loop: 22050 Hz, 16-bit mono.
    pub const fn defaults() -> Self {
        Self {
            sample_rate: 22050,
            bits: 16,
            channels: 1,
            block: 0,
            flag: 0,
            handle_a: -1,
            handle_b: -1,
            extra: 0,
            mode_tag: 0,
            stereo_hint: 0,
        }
    }
}

/// `sub_579560` option switch: tags 129..147 update the fifteen fields and
/// tag 254 terminates the list.  The `mode == 2` pass resets the two handles
/// and the block length; otherwise handle A is clamped to `-1` and handle B
/// below `-1` becomes `-1`, while a positive B raises the stereo hint.
pub fn sub_579560_resolve(mode: i32, tags: &[(u32, i32)]) -> AudioOutConfig {
    let mut cfg = AudioOutConfig::defaults();
    for &(tag, value) in tags {
        match tag {
            129 => cfg.bits = value,
            130 => cfg.channels = value,
            131 => cfg.flag = value,
            132 => cfg.sample_rate = value,
            133 => cfg.block = value,
            134 => cfg.handle_a = value,
            135 => cfg.handle_b = value,
            145 => cfg.extra = value,
            146 => cfg.mode_tag = value,
            254 => break,
            _ => {}
        }
    }
    if mode == 2 {
        cfg.handle_a = -1;
        cfg.block = 0;
        cfg.handle_b = -1;
    } else {
        if cfg.handle_a < -1 {
            cfg.handle_a = -1;
        }
        if cfg.handle_b >= -1 {
            if cfg.handle_b > 0 {
                cfg.stereo_hint = 1;
            }
        } else {
            cfg.handle_b = -1;
        }
    }
    cfg
}

/// Number of bytes per interleaved sample selected by the final format
/// switch at `0x00579A1E` (16/1 -> 4, 16/2 -> 8, 8/1 -> 1, 8/2 -> 2).
pub fn sub_579560_sample_bytes(bits: i32, channels: i32) -> Option<i32> {
    match (bits, channels) {
        (16, 1) => Some(4),
        (16, 2) => Some(8),
        (8, 1) => Some(1),
        (8, 2) => Some(2),
        _ => None,
    }
}

/// Tail of `sub_579560`: the channel-drop threshold is read from the low
/// word of `dword_9E6D70` (22050 in the pairfinal dump) and the amplitude is
/// scaled by 1/4096 and 65536 (2^-12 and 2^16).
pub fn sub_579560_output_params(a5: i32, cfg: &AudioOutConfig, global: u32) -> (i64, i32) {
    let low = (global & 0xFFFF) as f64;
    let threshold = ((global >> 16) as i32 + cfg.extra).clamp(0, 100);
    let scaled = (a5 as f64) * 0.000244140625_f64 * (cfg.sample_rate as f64) / low * 65536.0_f64;
    (scaled as i64, threshold)
}

// ---------------------------------------------------------------------------
// 0x00579E5D / 0x00579F47: MMX fixed-point accumulator helpers
// ---------------------------------------------------------------------------

#[inline]
fn b240_pmulhw(a: i16, b: i16) -> i16 {
    (((a as i32) * (b as i32)) >> 16) as i16
}

#[inline]
fn b240_paddsw(a: i16, b: i16) -> i16 {
    (a as i32)
        .saturating_add(b as i32)
        .clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

/// `sub_579E5D`: four packed source bytes per iteration are unpacked with
/// the four low bytes of the state register (PUNPCKLBW), multiplied high by
/// two four-lane coefficient sets (`pmulhw`), interleaved low/high with
/// PUNPCKLWD/PUNPCKHWD, and saturated-added into eight 16-bit accumulators.
/// The final partial group consumes one source byte and adds `coef[0]` and
/// `coef[4]` times the byte placed in the high half of a word.  The state
/// register is carried between full iterations exactly as in the listing.
pub fn sub_579e5d_mmx_add(
    seed: [u8; 4],
    coefs: [i16; 8],
    samples: &[u8],
    accum: &mut [i16],
) -> Result<(), &'static str> {
    if accum.len() < samples.len() * 2 {
        return Err("accumulator too short");
    }
    let groups = samples.len() / 4;
    let mut low = seed;
    for g in 0..groups {
        let s = &samples[4 * g..4 * g + 4];
        let inter = [low[0], s[0], low[1], s[1], low[2], s[2], low[3], s[3]];
        let mut lanes = [0i16; 4];
        for i in 0..4 {
            lanes[i] = u16::from_le_bytes([inter[2 * i], inter[2 * i + 1]]) as i16;
        }
        let mut p6 = [0i16; 4];
        let mut p7 = [0i16; 4];
        for i in 0..4 {
            p6[i] = b240_pmulhw(coefs[i], lanes[i]);
            p7[i] = b240_pmulhw(coefs[i + 4], lanes[i]);
        }
        let adds = [p6[0], p7[0], p6[1], p7[1], p6[2], p7[2], p6[3], p7[3]];
        for k in 0..8 {
            accum[8 * g + k] = b240_paddsw(accum[8 * g + k], adds[k]);
        }
        low = [inter[0], inter[1], inter[2], inter[3]];
    }
    let base = groups * 4;
    for j in 0..samples.len() - base {
        let shifted = ((samples[base + j] as u16) << 8) as i16;
        let idx = 2 * (base + j);
        accum[idx] = b240_paddsw(accum[idx], b240_pmulhw(coefs[0], shifted));
        accum[idx + 1] = b240_paddsw(accum[idx + 1], b240_pmulhw(coefs[4], shifted));
    }
    Ok(())
}

/// `sub_579F47`: the low half of the state register is unpacked with the low
/// four bytes of each eight-byte source block and the high half with the
/// high four bytes (PUNPCKLBW/PUNPCKHBW).  Both four-lane results multiply
/// the same coefficient register with `pmulhw`; the tail adds two bytes as
/// `src0 << 8` and `src1 << 8` into the first two lanes.
pub fn sub_579f47_mmx_add(
    seed_low: [u8; 4],
    seed_high: [u8; 4],
    coefs: [i16; 4],
    samples: &[u8],
    accum: &mut [i16],
) -> Result<(), &'static str> {
    if samples.len() % 2 != 0 {
        return Err("odd sample byte count");
    }
    let frames = samples.len() / 2;
    if accum.len() < frames * 2 {
        return Err("accumulator too short");
    }
    let groups = frames / 4;
    let mut low = seed_low;
    let mut high = seed_high;
    for g in 0..groups {
        let s = &samples[8 * g..8 * g + 8];
        let inter1 = [low[0], s[0], low[1], s[1], low[2], s[2], low[3], s[3]];
        let inter2 = [high[0], s[4], high[1], s[5], high[2], s[6], high[3], s[7]];
        for i in 0..4 {
            let l1 = u16::from_le_bytes([inter1[2 * i], inter1[2 * i + 1]]) as i16;
            let l2 = u16::from_le_bytes([inter2[2 * i], inter2[2 * i + 1]]) as i16;
            accum[8 * g + i] = b240_paddsw(accum[8 * g + i], b240_pmulhw(coefs[i], l1));
            accum[8 * g + 4 + i] = b240_paddsw(accum[8 * g + 4 + i], b240_pmulhw(coefs[i], l2));
        }
        low = [low[0], s[0], low[1], s[1]];
        high = [high[2], s[6], high[3], s[7]];
    }
    for j in 0..frames - 4 * groups {
        let s0 = samples[8 * groups + 2 * j];
        let s1 = samples[8 * groups + 2 * j + 1];
        let idx = 2 * (4 * groups + j);
        let v0 = ((s0 as u16) << 8) as i16;
        let v1 = ((s1 as u16) << 8) as i16;
        accum[idx] = b240_paddsw(accum[idx], b240_pmulhw(coefs[0], v0));
        accum[idx + 1] = b240_paddsw(accum[idx + 1], b240_pmulhw(coefs[1], v1));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 0x0057BAE0: fixed-point resampler tail
// ---------------------------------------------------------------------------

/// State words of `sub_57BAE0`: `a1[0]` sample index, `a1[1]` Q16 fraction,
/// `a1[2]` Q16 step, booleans at byte +28 / +29 and cached pairs at a1[3..7].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub57bae0Resampler {
    pub index: i32,
    pub frac: i32,
    pub step: i32,
    pub has_prev: bool,
    pub has_out: bool,
    pub prev_a: f32,
    pub prev_b: f32,
}

impl Sub57bae0Resampler {
    pub const fn new(step: i32) -> Self {
        Self {
            index: 0,
            frac: 0,
            step,
            has_prev: false,
            has_out: false,
            prev_a: 0.0,
            prev_b: 0.0,
        }
    }
}

/// Last-frame interpolation of `sub_57BAE0` (after the polyphase helper at
/// `0x00582BB0` has filled the earlier frames).  Weight is Q16/65536; the
/// phase accumulator advances in wrapping 32-bit arithmetic and the carry
/// into the index is the high word.  When the new low word is at least the
/// step the previous input pair is refreshed from `frames[new_index]`.
pub fn sub_57bae0_interpolate_tail(
    state: &mut Sub57bae0Resampler,
    frames: &[[f32; 2]],
) -> Option<[f32; 2]> {
    let index = state.index;
    if index < 0 || (index as usize) + 1 >= frames.len() {
        return None;
    }
    let w = (state.frac as f64) * (1.0 / 65536.0);
    let cur = frames[index as usize];
    let next = frames[index as usize + 1];
    let out = [
        (next[0] as f64 * w + cur[0] as f64 * (1.0 - w)) as f32,
        (w * next[1] as f64 + (1.0 - w) * cur[1] as f64) as f32,
    ];
    let old_index = state.index;
    let old_step = state.step;
    state.prev_a = next[0];
    state.prev_b = next[1];
    let sum = old_step.wrapping_add(state.frac);
    state.frac = sum & 0xFFFF;
    state.index = old_index.wrapping_add(sum >> 16);
    state.has_prev = state.frac >= old_step;
    if state.has_prev {
        if let Some(pair) = frames.get(state.index as usize) {
            state.prev_a = pair[0];
            state.prev_b = pair[1];
        }
    }
    state.has_out = true;
    Some(out)
}

// ---------------------------------------------------------------------------
// 0x0057CE90: final prefix-sum passes of the codec
// ---------------------------------------------------------------------------

/// `sub_57CE90` ends with two output transforms keyed by the header word:
/// 13051 (`0x32FB`) performs a wrapping prefix sum, 13563 (`0x34FB`) performs
/// the prefix sum twice.  Any other header leaves the decoded bytes alone.
pub fn sub_57ce90_finish(tag: i32, data: &mut [u8]) {
    if tag == 13051 {
        let mut running = 0u8;
        for byte in data.iter_mut() {
            running = running.wrapping_add(*byte);
            *byte = running;
        }
    } else if tag == 13563 {
        let mut running = 0u8;
        let mut total = 0u8;
        for byte in data.iter_mut() {
            running = running.wrapping_add(*byte);
            total = total.wrapping_add(running);
            *byte = total;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00580440: CRT stack / argv reservation
// ---------------------------------------------------------------------------

/// Plan for `sub_580440`: EDX = `(heap + 3) & ~3`; the stack is grown when
/// EDX >= stackavail (the unsigned `jnb`), otherwise the rounded request is
/// reserved on the stack.  Only the heap-growth path adds the request to the
/// committed heap top (`dword_5C61C4 = eax + dword_5C61C0`; the stack path
/// has EAX = 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrtStackPlan {
    pub request: u32,
    pub grow_heap: bool,
    pub alloca_bytes: u32,
    pub committed_top_delta: u32,
}

pub fn sub_580440_stack_plan(heap_size: u32, stack_avail: u32) -> CrtStackPlan {
    let request = heap_size.wrapping_add(3) & !3u32;
    let grow_heap = request >= stack_avail;
    CrtStackPlan {
        request,
        grow_heap,
        alloca_bytes: request,
        committed_top_delta: if grow_heap { request } else { 0 },
    }
}

// ---------------------------------------------------------------------------
// 0x005831D4: drain of the float block cache
// ---------------------------------------------------------------------------

/// State read by `sub_5831D4` from its argument block.  `pending` is the
/// `a1[8]` count together with the float samples beginning at `a1[9]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5831d4State {
    pub block_count: i32,
    pub phase: i32,
    pub phase_base: i32,
    pub limit: i32,
    pub pos: i32,
    pub pending: Vec<f32>,
}

/// `sub_5831D4`: if `pos >= limit` return -1.  When the request fits in the
/// pending float cache it copies that many cached values and shifts the
/// remainder down.  Otherwise it drains the cache, emits
/// `min(request-pending, limit-pos)` frames through the injected block
/// decoder (whose pre-state is `a1[0] = frames`, `a1[3] = 15*pos/28 + a1[5]`
/// and whose return is the remaining block count), advances `pos` by
/// `frames - remaining`, and either zero-fills the exhausted tail or keeps
/// the overshoot (`-remaining` samples) as the new pending list.
pub fn sub_5831d4_run(
    state: &mut Sub5831d4State,
    requested: i32,
    out: &mut Vec<f32>,
    emit: &mut dyn FnMut(&mut Sub5831d4State, i32, &mut Vec<f32>) -> i32,
) -> i32 {
    if state.pos >= state.limit {
        return -1;
    }
    let pending_count = state.pending.len() as i32;
    if requested > pending_count {
        out.extend_from_slice(&state.pending);
        state.pending.clear();
        let remaining_request = requested - pending_count;
        let avail = (state.limit - state.pos).max(0);
        let want = remaining_request.min(avail);
        state.block_count = want;
        state.phase = 15 * state.pos / 28 + state.phase_base;
        let start = out.len();
        let remain = emit(state, want, out);
        state.pos = state.pos + want - remain;
        if avail == want {
            let zeros = remaining_request - want - (state.pos - state.limit);
            for _ in 0..zeros.max(0) {
                out.push(0.0);
            }
            return 1;
        }
        if remain < 0 {
            let carry = (-remain) as usize;
            let written = out.len() - start;
            let take = carry.min(written);
            state.pending.extend_from_slice(&out[out.len() - take..]);
        }
        1
    } else {
        let take = requested.max(0) as usize;
        out.extend_from_slice(&state.pending[..take]);
        state.pending.drain(..take);
        1
    }
}

// ---------------------------------------------------------------------------
// 0x005847F4: drain of the 16-bit block cache
// ---------------------------------------------------------------------------

/// State of `sub_5847F4`.  The pending count lives at byte +28 and the cached
/// 16-bit samples begin at byte +30 (`a1[3]` is the output cursor).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub5847f4State {
    pub block_count: i32,
    pub phase: i32,
    pub phase_base: i32,
    pub limit: i32,
    pub pos: i32,
    pub pending: Vec<i16>,
}

/// `sub_5847F4`: 16-bit variant of the consumer above.  The guard is
/// `pos >= limit`; the full-block cache copy shifts `pending` left by the
/// requested word count; draining emits through `sub_587F00`
/// (`a1[2] = 15*pos/28 + a1[4]`) and also zero-fills the exhausted request
/// when all remaining input is consumed; negative leftovers (`a1[0]`) are
/// appended to the pending region.
pub fn sub_5847f4_run(
    state: &mut Sub5847f4State,
    requested: i32,
    out: &mut Vec<i16>,
    emit: &mut dyn FnMut(&mut Sub5847f4State, i32, &mut Vec<i16>) -> i32,
) -> i32 {
    if state.pos >= state.limit {
        return -1;
    }
    let pending_count = state.pending.len() as i32;
    if requested <= pending_count {
        let take = requested.max(0) as usize;
        out.extend_from_slice(&state.pending[..take]);
        state.pending.drain(..take);
        return 1;
    }
    out.extend_from_slice(&state.pending);
    state.pending.clear();
    let remaining_request = requested - pending_count;
    let avail = (state.limit - state.pos).max(0);
    let want = remaining_request.min(avail);
    state.block_count = want;
    state.phase = 15 * state.pos / 28 + state.phase_base;
    let start = out.len();
    let remain = emit(state, want, out);
    state.pos = state.pos + want - remain;
    if avail == want {
        let zeros = remaining_request - want - (state.pos - state.limit);
        for _ in 0..zeros.max(0) {
            out.push(0);
        }
    } else if remain < 0 {
        let carry = (-remain) as usize;
        let written = out.len() - start;
        let take = carry.min(written);
        state.pending.extend_from_slice(&out[out.len() - take..]);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0058340C .. 0x00586800: block decoder scheduling helpers
// ---------------------------------------------------------------------------

/// `sub_58340C`: boundary test `pos + 27 >= limit` (byte offset `a1 + 28`
/// plus 27 against `a1 + 36`), frame phase `15*pos/28`, budget rounded up to
/// 28-frame blocks, and carried pending count `29 - (pos + 28 - limit)`.
pub fn sub_58340c_threshold(pos: i32, limit: i32) -> bool {
    pos + 27 >= limit
}
pub fn sub_58340c_phase(pos: i32) -> i32 {
    15 * pos / 28
}
pub fn sub_58340c_round_up_frames(budget: i32) -> i32 {
    28 * (budget + 27) / 28
}
pub fn sub_58340c_carry(pos: i32, limit: i32) -> i32 {
    29 - (pos + 28 - limit)
}

/// `sub_5835D4`: drain `pending` floats, then emit
/// `min(request - pending, limit - pos - 27)` clamped at zero; once the
/// post-state has `limit - pos < 28` the listing re-arms `sub_58340C`.
pub fn sub_5835d4_plan(pos: i32, limit: i32, pending: i32, requested: i32) -> (i32, i32) {
    let cap = (limit - pos - 27).max(0);
    let want = (requested - pending).min(cap);
    (pending.max(0), want)
}
pub fn sub_5835d4_rearms(limit: i32, pos: i32) -> bool {
    limit - pos < 28
}

/// `sub_583800`: `v8 = 28*((limit-pos)/28)`; a smaller request is rounded
/// up to whole 28-frame blocks (`28*((requested+27)/28)`).  In the refill
/// window a mode other than 1 and `limit > pos` first flushes one last block.
pub fn sub_583800_blocks(pos: i32, limit: i32, requested: i32) -> i32 {
    let v8 = 28 * ((limit - pos) / 28);
    if requested < v8 {
        28 * ((requested + 27) / 28)
    } else {
        v8
    }
}
pub fn sub_583800_flushes_extra(mode: i32, pos: i32, limit: i32) -> bool {
    mode != 1 && limit > pos
}

/// `sub_583A00`: in the refill boundary (`pos+28` vs `limit`) the overshoot
/// is `overflow = pos + 28 - limit`, the request is reduced by
/// `28 - overflow`, the output cursor moves back `4*overflow` bytes and
/// `28 - overflow` frames become pending.
pub fn sub_583a00_boundary(pos: i32, limit: i32) -> (i32, i32, i32) {
    let overflow = pos + 28 - limit;
    let consumed = 28 - overflow;
    (consumed, 4 * overflow, 28 - overflow)
}
pub fn sub_583a00_blocks(pos: i32, limit: i32, requested: i32) -> i32 {
    let mut v9 = 28 * ((limit - pos) / 28);
    if v9 > requested {
        v9 = 28 * ((requested + 27) / 28);
    }
    v9
}

/// `sub_583C84`: the pending cache is measured in half-words
/// (`a1[10] >> 1`), the phase is `30*pos/28`, and the partial block keeps
/// `2*(28 - v18 % 28)` pending words (`0` for a multiple of 28).
pub fn sub_583c84_over(pending: i32, requested: i32) -> bool {
    requested > (pending >> 1)
}
pub fn sub_583c84_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_583c84_extra_pending(v18: i32) -> i32 {
    let r = v18 % 28;
    if r == 0 {
        0
    } else {
        2 * (28 - r)
    }
}

/// `sub_583F00`: 16-bit stream, phase `30*pos/28`; a boundary refill keeps
/// `29 - overflow` pending entries and the temporary 224-byte block copies
/// from byte index `4*(56 - 2*overflow)`.
pub fn sub_583f00_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_583f00_boundary(pos: i32, limit: i32) -> (i32, i32) {
    let overflow = pos + 28 - limit;
    (29 - overflow, 4 * (56 - 2 * overflow))
}

/// `sub_584130`: capability clamp `min(limit-pos-27, need)` at zero (the
/// listing calls `a1+508` as a callback slot and sets it to `sub_583F00`),
/// and the phase is `30*pos/28`.
pub fn sub_584130_cap(limit: i32, pos: i32, need: i32) -> i32 {
    (limit - pos - 27).min(need).max(0)
}
pub fn sub_584130_phase(pos: i32) -> i32 {
    30 * pos / 28
}

/// `sub_584380`: the float zero-fill loop runs `2*requested` iterations of
/// one float (C `for (v4 *= 2; ... )`), and an extra 28-frame block is
/// released whenever the mode word at `a1+28` is not 1.
pub fn sub_584380_zero_floats(requested: i32) -> i32 {
    2 * requested
}
pub fn sub_584380_extra_block(mode: i32) -> bool {
    mode != 1
}

/// `sub_584580`: zero-fill `memset(0, 8*requested)` bytes; frame phase is
/// `30*pos/28`.
pub fn sub_584580_zero_bytes(requested: i32) -> i32 {
    8 * requested
}
pub fn sub_584580_phase(pos: i32) -> i32 {
    30 * pos / 28
}

/// `sub_584A28`: phase `15*pos/28`; boundary bookkeeping (overflow =
/// `pos+28-limit`) copies `overflow` 16-bit words from byte index
/// `2*(28-overflow)` of the temporary buffer and leaves `29-overflow`
/// pending entries.
pub fn sub_584a28_phase(pos: i32) -> i32 {
    15 * pos / 28
}
pub fn sub_584a28_boundary(pos: i32, limit: i32) -> (i32, i32, i32) {
    let overflow = pos + 28 - limit;
    (2 * (28 - overflow), overflow, 29 - overflow)
}

/// `sub_584C0C`: phase `15*pos/28`; when `limit-pos < 28` it stores the
/// pending words at `a1+148/+150` and re-arms `sub_584A28`.
pub fn sub_584c0c_phase(pos: i32) -> i32 {
    15 * pos / 28
}
pub fn sub_584c0c_prefetch(limit: i32, pos: i32) -> bool {
    limit - pos < 28
}

/// `sub_584E10`: phase `15*pos/28`; block rounding is the same
/// `28*((limit-pos)/28)` / `28*((requested+27)/28)` pair, and a missing feed
/// pointer zeroes `2*requested` bytes.
pub fn sub_584e10_phase(pos: i32) -> i32 {
    15 * pos / 28
}
pub fn sub_584e10_zero_bytes(requested: i32) -> i32 {
    2 * requested
}
pub fn sub_584e10_blocks(pos: i32, limit: i32, requested: i32) -> i32 {
    let mut v21 = 28 * ((limit - pos) / 28);
    if requested < v21 {
        v21 = 28 * ((requested + 27) / 28);
    }
    v21
}

/// `sub_585040`: phase `15*pos/28`, missing feed zeroes `2*requested`
/// bytes, and the pending word is added to the output block count at +32.
pub fn sub_585040_phase(pos: i32) -> i32 {
    15 * pos / 28
}
pub fn sub_585040_zero_bytes(requested: i32) -> i32 {
    2 * requested
}

/// `sub_5852D4`: phase `30*pos/28`; the cached stream drains
/// `2*requested` 16-bit words and the partial block keeps `2*(28 - r)`.
pub fn sub_5852d4_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_5852d4_drain_words(requested: i32) -> i32 {
    2 * requested
}
pub fn sub_5852d4_extra_pending(v18: i32) -> i32 {
    let r = v18 % 28;
    if r == 0 {
        0
    } else {
        2 * (28 - r)
    }
}

/// `sub_58557C`: phase `30*pos/28`; boundary overflow
/// `pos+28-limit` copies `overflow` frame pairs from byte index
/// `4*(28-overflow)` of the temporary buffer.
pub fn sub_58557c_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_58557c_boundary(pos: i32, limit: i32) -> (i32, i32) {
    let overflow = pos + 28 - limit;
    (4 * (28 - overflow), overflow)
}

/// `sub_5857A4`: phase `30*pos/28`; generated frames are capped by
/// `min(request, limit-pos-27)` at zero before dispatching to `sub_58557C`.
pub fn sub_5857a4_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_5857a4_cap(pos: i32, limit: i32, need: i32) -> i32 {
    (limit - pos - 27).min(need).max(0)
}

/// `sub_585A20`: phase `30*pos/28`; a missing feed zeroes
/// `2*requested` 16-bit words.
pub fn sub_585a20_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_585a20_zero_words(requested: i32) -> i32 {
    2 * requested
}

/// `sub_585C20`: phase `30*pos/28`; missing feed zeroes `4*requested`
/// bytes.
pub fn sub_585c20_phase(pos: i32) -> i32 {
    30 * pos / 28
}
pub fn sub_585c20_zero_bytes(requested: i32) -> i32 {
    4 * requested
}

/// `sub_586240`: byte ring chunk `min(available-used, requested, reset)`,
/// where the used word is `a1+3412` and the reset word is the high half of
/// `*(int*)(a1+3412)` i.e. the word at `a1+3414`.
pub fn sub_586240_chunk(available: i32, used: i32, reset: i32, requested: i32) -> i32 {
    let mut v8 = available - used;
    if requested < v8 {
        v8 = requested;
    }
    if reset < v8 {
        v8 = reset;
    }
    v8
}

/// `sub_5865F0`: entry guard (stream 0 -> -1, non-positive request -> 1)
/// and dword-ring chunk `min(available-used, requested, reset)`.
pub fn sub_5865f0_entry(stream: i32, requested: i32) -> Option<i32> {
    if stream == 0 {
        Some(-1)
    } else if requested <= 0 {
        Some(1)
    } else {
        None
    }
}
pub fn sub_5865f0_chunk(available: i32, used: i32, reset: i32, requested: i32) -> i32 {
    let mut v5 = available - used;
    if v5 > requested {
        v5 = requested;
    }
    if v5 > reset {
        v5 = reset;
    }
    v5
}

/// `sub_586800`: dword ring chunk `min(count-used, requested, reset)`;
/// when the ring is empty and its pointer is null, `memset(0, 4*requested)`
/// is performed.
pub fn sub_586800_chunk(count: i32, used: i32, reset: i32, requested: i32) -> i32 {
    let mut v8 = count - used;
    if requested < v8 {
        v8 = requested;
    }
    if reset < v8 {
        v8 = reset;
    }
    v8
}
pub fn sub_586800_clear_bytes(requested: i32) -> i32 {
    4 * requested
}

// ---------------------------------------------------------------------------
// 0x00587F00 / 0x00587FB0: coefficient-bank extraction
// ---------------------------------------------------------------------------

/// `sub_587F00`: each block starts with a control byte split into `hi` and
/// `lo` nibbles.  `hi` indexes the two four-lane coefficient tables at
/// `0x5C7B50` / `0x5C7B60`; `lo << 6` selects one of sixteen 64-byte banks
/// inside `0xA12BB0`.  The following 14 bytes yield 28 nibble taps read in
/// reverse order from byte -14 through -1.
pub fn sub_587f00_header(byte: u8) -> (u8, u8) {
    (byte >> 4, byte & 0x0F)
}
pub fn sub_587f00_taps(block: &[u8; 14]) -> [u8; 28] {
    let mut taps = [0u8; 28];
    for (i, &byte) in block.iter().enumerate() {
        taps[2 * i] = byte >> 4;
        taps[2 * i + 1] = byte & 0x0F;
    }
    taps
}
/// Bank entries observed in the pairfinal dump: bank 0 starts
/// `0,0x01000000,..,0x07000000,-0x00800000,..`; bank 1 uses step
/// `0x00080000`, bank 2 uses `0x00040000`.
pub fn sub_587f00_bank_entry(low_nibble: u8, data_nibble: u8) -> Option<u32> {
    if data_nibble >= 16 {
        return None;
    }
    let d = data_nibble as u32;
    Some(match low_nibble {
        0 => {
            if d < 8 {
                d << 24
            } else {
                0xFF80_0000u32.wrapping_add((d - 8) << 20)
            }
        }
        1 => {
            if d < 8 {
                d << 19
            } else {
                0xFFC0_0000u32.wrapping_add((d - 8) << 19)
            }
        }
        2 => {
            if d < 8 {
                d << 18
            } else {
                0xFFE0_0000u32.wrapping_add((d - 8) << 18)
            }
        }
        _ => return None,
    })
}

/// `sub_587FB0`: the control byte supplies two pairs of coefficient
/// selectors (`5C7B50[hi]`, `5C7B60[hi]`, `5C7B50[lo]`, `5C7B60[lo]`); the
/// following control byte selects two 64-byte banks with its two nibbles;
/// each 28-frame block writes 112 bytes and swaps two 16-bit halves per
/// output pair.
pub fn sub_587fb0_header(byte: u8) -> (u8, u8) {
    (byte >> 4, byte & 0x0F)
}
pub fn sub_587fb0_seed_tables(hi: u8, lo: u8) -> Option<(u32, u32, u32, u32)> {
    let scale_a = |n: u8| -> Option<u32> {
        Some(match n {
            0 => 0,
            1 => 0x00F0_0000,
            2 => 0x01CC_FF30,
            3 => 0x0188_FF24,
            4 => 0,
            5 => 0x0000_00F0,
            6 => 0xFF30_01CC,
            7 => 0xFF24_0188,
            _ => return None,
        })
    };
    let scale_b = |n: u8| -> Option<u32> {
        Some(match n {
            0 => 0,
            1 => 0x0000_00F0,
            2 => 0xFF30_01CC,
            3 => 0xFF24_0188,
            4..=7 => 0,
            _ => return None,
        })
    };
    Some((scale_a(hi)?, scale_b(hi)?, scale_a(lo)?, scale_b(lo)?))
}
pub fn sub_587fb0_block_bytes(frames: i32) -> i32 {
    4 * frames
}

// ---------------------------------------------------------------------------
// 0x00588438: twelve-tap circular FIR with optional fixed bias
// ---------------------------------------------------------------------------

/// `sub_588438`: twelve coefficients from the caller populate a double
/// accumulator; the circular history lives in `a1[81..92]`.  For output i
/// the slot `w = 92 - (i % 12)` is overwritten and the taps read history in
/// cyclic ascending order from `w + 1`: `c[j] * hist[(w+1+j) mod 12]`.
/// The pre-existing output-buffer value is added after the first product;
/// when `a3 != 0` the stored output adds the exact constant `12582912.0`
/// (`3 * 2^22`) but the value written back into history is the unbiased
/// sum.  All adds are performed in double and stored as float, matching the
/// x87 body.
pub fn sub_588438_fir(history: &mut [f32; 12], coeffs: &[f32; 12], buffer: &mut [f32], bias: bool) {
    let extra = if bias { 12582912.0_f64 } else { 0.0_f64 };
    for (i, slot) in buffer.iter_mut().enumerate() {
        let w = 11 - (i % 12);
        let start = (w + 1) % 12;
        let mut sum = coeffs[0] as f64 * history[start] as f64;
        sum += *slot as f64;
        for j in 1..12 {
            sum += coeffs[j] as f64 * history[(start + j) % 12] as f64;
        }
        history[w] = sum as f32;
        *slot = (sum + extra) as f32;
    }
}

// ---------------------------------------------------------------------------
// 0x00588CE0: synthesis band gain and mixing constants
// ---------------------------------------------------------------------------

/// Values pinned from the pairfinal dump and the x87 constants used by
/// `sub_588CE0`: table bases `flt_5C8FB4` / `flt_5C8FF4`, first entries
/// `0.0` / `-0.99677598`, gain scale `0.25`, step scale `1/15`, alternate
/// half scale `0.5`, band base 216 and stride 108, and 324 copied dwords
/// from offset 2096 to 372.
pub const SUB588CE0_GAIN_SCALE: f64 = 0.25;
pub const SUB588CE0_STEP_SCALE: f64 = 0.06666666666666667;
pub const SUB588CE0_ALT_HALF: f64 = 0.5;
pub const SUB588CE0_BAND_BASE: i32 = 216;
pub const SUB588CE0_BAND_STRIDE: i32 = 108;
pub const SUB588CE0_COPIED_WORDS: usize = 324;
pub const SUB588CE0_RAW_GAIN_ZERO: f32 = 0.0;
pub const SUB588CE0_RAW_GAIN_ONE: f32 = -0.9967759847640991;

pub fn sub_588ce0_gain(raw_gain: f32, state276: f32) -> f32 {
    (((raw_gain as f64) - (state276 as f64)) * SUB588CE0_GAIN_SCALE) as f32
}
pub fn sub_588ce0_mix(prev: f32, excitation: f32, gain: f32, step: f32) -> f32 {
    ((step as f64) * (prev as f64) + (gain as f64) * (excitation as f64)) as f32
}
pub fn sub_588ce0_band_offset(band: i32, v12: i32) -> i32 {
    SUB588CE0_BAND_BASE + SUB588CE0_BAND_STRIDE * band - v12
}

// ---------------------------------------------------------------------------
// 0x00589810: indirect dispatch
// ---------------------------------------------------------------------------

/// `sub_589810`: the entire body forwards `this` to the function pointer
/// `off_5C61F3` and returns its result.  The pointer target is external, so
/// the deterministic call-through is modelled here.
pub fn sub_589810_dispatch<T>(this: &mut T, target: impl FnOnce(&mut T) -> i32) -> i32 {
    target(this)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_579560_resolves_tags_and_format() {
        let tags = [
            (132, 44100),
            (129, 16),
            (130, 2),
            (131, 0),
            (146, 3),
            (145, 1),
            (134, -5),
            (135, 7),
            (254, 0),
        ];
        let cfg = sub_579560_resolve(0, &tags);
        assert_eq!(cfg.sample_rate, 44100);
        assert_eq!(cfg.bits, 16);
        assert_eq!(cfg.channels, 2);
        assert_eq!(cfg.flag, 0);
        assert_eq!(cfg.mode_tag, 3);
        assert_eq!(cfg.extra, 1);
        assert_eq!(cfg.handle_a, -1);
        assert_eq!(cfg.handle_b, 7);
        assert_eq!(cfg.stereo_hint, 1);
        assert_eq!(sub_579560_sample_bytes(16, 1), Some(4));
        assert_eq!(sub_579560_sample_bytes(16, 2), Some(8));
        assert_eq!(sub_579560_sample_bytes(8, 1), Some(1));
        assert_eq!(sub_579560_sample_bytes(8, 2), Some(2));
        assert_eq!(sub_579560_sample_bytes(24, 1), None);
        let mode2 = sub_579560_resolve(2, &tags);
        assert_eq!(mode2.handle_a, -1);
        assert_eq!(mode2.handle_b, -1);
        assert_eq!(mode2.block, 0);
        let plain = sub_579560_resolve(0, &[]);
        let (scale, threshold) = sub_579560_output_params(100, &plain, 22050);
        assert_eq!(scale, 1600);
        assert_eq!(threshold, 0);
        let (_, threshold) = sub_579560_output_params(100, &cfg, 22050);
        assert_eq!(threshold, 1);
    }

    #[test]
    fn sub_579e5d_fixed_point_lanes_match() {
        let seed = [1u8, 2, 3, 4];
        let coefs = [16384i16, 16384, -8192, 32767, 8192, -16384, 0, 16384];
        let samples = [0x12u8, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0];
        let mut accum = [0i16; 16];
        sub_579e5d_mmx_add(seed, coefs, &samples, &mut accum).unwrap();
        assert_eq!(
            accum,
            [
                1152, 576, 3328, -3329, -2753, 0, 15361, 7681, -6528, -3264, -4348, 4347, 1087, 0,
                -2022, -1011
            ]
        );
        // Tail path: three bytes use only coefficient lanes 0 and 4.
        let mut tail = [0i16; 6];
        sub_579e5d_mmx_add(
            [0; 4],
            [16384, 0, 0, 0, 8192, 0, 0, 0],
            &[0x40, 0x40, 0x40],
            &mut tail,
        )
        .unwrap();
        assert_eq!(tail, [4096, 2048, 4096, 2048, 4096, 2048]);
        assert!(sub_579e5d_mmx_add([0; 4], [0; 8], &[0, 0, 0], &mut [0i16; 5]).is_err());
    }

    #[test]
    fn sub_579f47_fixed_point_lanes_match() {
        let coefs = [16384i16, -8192, 32767, 0];
        let samples = [0x12u8, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x11, 0x22];
        let mut accum = [0i16; 10];
        sub_579f47_mmx_add([1, 2, 3, 4], [5, 6, 7, 8], coefs, &samples, &mut accum).unwrap();
        assert_eq!(
            accum,
            [1152, -1665, 11009, 0, -6527, 2175, -4349, 0, 1088, -1088]
        );
        assert!(sub_579f47_mmx_add([0; 4], [0; 4], coefs, &[0; 3], &mut [0i16; 4]).is_err());
    }

    #[test]
    fn sub_57bae0_phase_and_interpolation() {
        let frames = [[0.0f32, 10.0], [4.0, 20.0], [8.0, 40.0]];
        let mut state = Sub57bae0Resampler {
            index: 0,
            frac: 0x8000,
            step: 0x4000,
            has_prev: false,
            has_out: false,
            prev_a: 0.0,
            prev_b: 0.0,
        };
        let out = sub_57bae0_interpolate_tail(&mut state, &frames).unwrap();
        assert_eq!(out, [2.0, 15.0]);
        assert_eq!(state.frac, 0xC000);
        assert_eq!(state.index, 0);
        assert!(state.has_prev);
        assert_eq!((state.prev_a, state.prev_b), (0.0, 10.0));
        let out = sub_57bae0_interpolate_tail(&mut state, &frames).unwrap();
        assert_eq!(out, [3.0, 17.5]);
        assert_eq!(state.frac, 0);
        assert_eq!(state.index, 1);
        assert!(!state.has_prev);
        assert!(state.has_out);
    }

    #[test]
    fn sub_57ce90_restores_prefix_sums() {
        let mut first = [1u8, 2, 3, 4, 250, 1];
        sub_57ce90_finish(13051, &mut first);
        assert_eq!(first, [1, 3, 6, 10, 4, 5]);
        let mut twice = [1u8, 2, 3, 4];
        sub_57ce90_finish(13563, &mut twice);
        assert_eq!(twice, [1, 4, 10, 20]);
        let mut same = [1u8, 2, 3, 4];
        sub_57ce90_finish(12, &mut same);
        assert_eq!(same, [1, 2, 3, 4]);
    }

    #[test]
    fn sub_580440_aligns_and_grows_stack() {
        let p = sub_580440_stack_plan(7, 8);
        assert_eq!(p.request, 8);
        assert!(p.grow_heap);
        assert_eq!(p.alloca_bytes, 8);
        assert_eq!(p.committed_top_delta, 8);
        let p = sub_580440_stack_plan(8, 12);
        assert_eq!(p.request, 8);
        assert!(!p.grow_heap);
        assert_eq!(p.alloca_bytes, 8);
        assert_eq!(p.committed_top_delta, 0);
        let p = sub_580440_stack_plan(0, 1);
        assert_eq!(p.request, 0);
        assert!(!p.grow_heap);
    }

    #[test]
    fn sub_5831d4_drains_pending_and_emits_blocks() {
        let mut state = Sub5831d4State {
            limit: 100,
            pending: vec![1.0, 2.0, 3.0],
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut emit = |_s: &mut Sub5831d4State, _n: i32, _o: &mut Vec<f32>| 0;
        assert_eq!(sub_5831d4_run(&mut state, 2, &mut out, &mut emit), 1);
        assert_eq!(out, vec![1.0, 2.0]);
        assert_eq!(state.pending, vec![3.0]);
        state.pending.clear();
        let mut emitted = 0;
        let mut emit = |s: &mut Sub5831d4State, n: i32, o: &mut Vec<f32>| {
            assert_eq!(s.block_count, n);
            for i in 0..n {
                o.push(10.0 + i as f32);
            }
            emitted += n;
            0
        };
        out.clear();
        assert_eq!(sub_5831d4_run(&mut state, 28, &mut out, &mut emit), 1);
        assert_eq!(emitted, 28);
        assert_eq!(state.pos, 28);
        assert_eq!(state.phase, 0);
        assert_eq!(out.len(), 28);
        // Overshoot of 23 is carried as pending samples.
        let mut state = Sub5831d4State {
            limit: 100,
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut emit = |_s: &mut Sub5831d4State, _n: i32, o: &mut Vec<f32>| {
            for _ in 0..28 {
                o.push(7.0);
            }
            -23
        };
        assert_eq!(sub_5831d4_run(&mut state, 5, &mut out, &mut emit), 1);
        assert_eq!(state.pos, 28);
        assert_eq!(state.pending.len(), 23);
        assert_eq!(state.pending[0], 7.0);
        assert_eq!(out.len(), 28);
        state.limit = state.pos;
        assert_eq!(sub_5831d4_run(&mut state, 1, &mut out, &mut emit), -1);
    }

    #[test]
    fn sub_5847f4_drains_pending_and_emits_blocks() {
        let mut state = Sub5847f4State {
            limit: 100,
            pending: vec![1, 2, 3],
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut emit = |_s: &mut Sub5847f4State, _n: i32, _o: &mut Vec<i16>| 0;
        assert_eq!(sub_5847f4_run(&mut state, 2, &mut out, &mut emit), 1);
        assert_eq!(out, vec![1, 2]);
        assert_eq!(state.pending, vec![3]);
        state.pending.clear();
        let mut emitted = 0;
        let mut emit = |s: &mut Sub5847f4State, n: i32, o: &mut Vec<i16>| {
            assert_eq!(s.block_count, n);
            for _ in 0..n {
                o.push(9);
            }
            emitted += n;
            0
        };
        out.clear();
        assert_eq!(sub_5847f4_run(&mut state, 28, &mut out, &mut emit), 1);
        assert_eq!(emitted, 28);
        assert_eq!(state.pos, 28);
        assert_eq!(state.phase, 0);
        assert_eq!(out.len(), 28);
        let mut state = Sub5847f4State {
            limit: 100,
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut emit = |_s: &mut Sub5847f4State, _n: i32, o: &mut Vec<i16>| {
            o.extend(std::iter::repeat_n(7i16, 28));
            -23
        };
        assert_eq!(sub_5847f4_run(&mut state, 5, &mut out, &mut emit), 1);
        assert_eq!(state.pos, 28);
        assert_eq!(state.pending.len(), 23);
        out.clear();
        let mut state = Sub5847f4State {
            limit: 28,
            ..Default::default()
        };
        let mut emit = |_s: &mut Sub5847f4State, _n: i32, o: &mut Vec<i16>| {
            o.extend(std::iter::repeat_n(5i16, 28));
            0
        };
        assert_eq!(sub_5847f4_run(&mut state, 30, &mut out, &mut emit), 1);
        assert_eq!(out.len(), 30);
        assert_eq!(&out[..28], &[5i16; 28][..]);
        assert_eq!(&out[28..], &[0i16; 2]);
    }

    #[test]
    fn sub_58340c_5835d4_583800_583a00_schedule_constants() {
        assert!(!sub_58340c_threshold(0, 28));
        assert!(sub_58340c_threshold(1, 28));
        assert_eq!(sub_58340c_phase(28), 15);
        assert_eq!(sub_58340c_phase(56), 30);
        assert_eq!(sub_58340c_round_up_frames(1), 28);
        assert_eq!(sub_58340c_round_up_frames(29), 56);
        assert_eq!(sub_58340c_carry(0, 10), 11);
        assert_eq!(sub_5835d4_plan(0, 100, 3, 30), (3, 27));
        assert_eq!(sub_5835d4_plan(0, 20, 0, 30), (0, 0));
        assert!(sub_5835d4_rearms(100, 73));
        assert!(!sub_5835d4_rearms(100, 72));
        assert_eq!(sub_583800_blocks(0, 100, 30), 56);
        assert_eq!(sub_583800_blocks(0, 100, 100), 84);
        assert_eq!(sub_583800_blocks(0, 100, 84), 84);
        assert!(sub_583800_flushes_extra(0, 10, 38));
        assert!(!sub_583800_flushes_extra(1, 10, 38));
        assert_eq!(sub_583a00_boundary(0, 5), (5, 92, 5));
        assert_eq!(sub_583a00_boundary(0, 28), (28, 0, 28));
        assert_eq!(sub_583a00_blocks(0, 100, 30), 56);
    }

    #[test]
    fn sub_583c84_583f00_584130_584380_584580_constants() {
        assert!(sub_583c84_over(4, 3));
        assert!(!sub_583c84_over(4, 2));
        assert_eq!(sub_583c84_phase(28), 30);
        assert_eq!(sub_583c84_extra_pending(1), 54);
        assert_eq!(sub_583c84_extra_pending(27), 2);
        assert_eq!(sub_583c84_extra_pending(28), 0);
        assert_eq!(sub_583f00_phase(28), 30);
        assert_eq!(sub_583f00_boundary(0, 20), (21, 160));
        assert_eq!(sub_584130_cap(100, 0, 40), 40);
        assert_eq!(sub_584130_cap(20, 0, 40), 0);
        assert_eq!(sub_584130_phase(28), 30);
        assert_eq!(sub_584380_zero_floats(3), 6);
        assert!(sub_584380_extra_block(0));
        assert!(!sub_584380_extra_block(1));
        assert_eq!(sub_584580_zero_bytes(3), 24);
        assert_eq!(sub_584580_phase(56), 60);
    }

    #[test]
    fn sub_584a28_to_585c20_schedule_constants() {
        assert_eq!(sub_584a28_phase(28), 15);
        assert_eq!(sub_584a28_boundary(0, 20), (40, 8, 21));
        assert_eq!(sub_584c0c_phase(28), 15);
        assert!(sub_584c0c_prefetch(100, 73));
        assert_eq!(sub_584e10_zero_bytes(3), 6);
        assert_eq!(sub_584e10_blocks(0, 100, 30), 56);
        assert_eq!(sub_585040_zero_bytes(3), 6);
        assert_eq!(sub_585040_phase(28), 15);
        assert_eq!(sub_5852d4_phase(28), 30);
        assert_eq!(sub_5852d4_drain_words(3), 6);
        assert_eq!(sub_5852d4_extra_pending(1), 54);
        assert_eq!(sub_58557c_phase(28), 30);
        assert_eq!(sub_58557c_boundary(0, 20), (80, 8));
        assert_eq!(sub_5857a4_cap(0, 100, 40), 40);
        assert_eq!(sub_5857a4_cap(0, 20, 40), 0);
        assert_eq!(sub_5857a4_phase(28), 30);
        assert_eq!(sub_585a20_zero_words(3), 6);
        assert_eq!(sub_585a20_phase(28), 30);
        assert_eq!(sub_585c20_zero_bytes(3), 12);
        assert_eq!(sub_585c20_phase(28), 30);
    }

    #[test]
    fn sub_586240_5865f0_586800_ring_chunks() {
        assert_eq!(sub_586240_chunk(100, 30, 20, 50), 20);
        assert_eq!(sub_586240_chunk(100, 30, 90, 50), 50);
        assert_eq!(sub_586240_chunk(100, 90, 90, 50), 10);
        assert_eq!(sub_5865f0_entry(0, 10), Some(-1));
        assert_eq!(sub_5865f0_entry(1, 0), Some(1));
        assert_eq!(sub_5865f0_entry(1, 10), None);
        assert_eq!(sub_5865f0_chunk(100, 30, 20, 50), 20);
        assert_eq!(sub_5865f0_chunk(100, 30, 90, 50), 50);
        assert_eq!(sub_586800_chunk(100, 30, 20, 50), 20);
        assert_eq!(sub_586800_chunk(100, 30, 90, 50), 50);
        assert_eq!(sub_586800_clear_bytes(5), 20);
    }

    #[test]
    fn sub_587f00_587fb0_bank_and_control_bytes() {
        assert_eq!(sub_587f00_header(0x12), (1, 2));
        let taps = sub_587f00_taps(&[
            0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 1, 2, 3, 4, 5, 6,
        ]);
        assert_eq!(&taps[..8], &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(&taps[26..], &[0, 6]);
        assert_eq!(sub_587f00_bank_entry(0, 1), Some(0x0100_0000));
        assert_eq!(sub_587f00_bank_entry(0, 9), Some(0xFF90_0000));
        assert_eq!(sub_587f00_bank_entry(1, 1), Some(0x0008_0000));
        assert_eq!(sub_587f00_bank_entry(2, 8), Some(0xFFE0_0000));
        assert_eq!(sub_587f00_bank_entry(9, 1), None);
        assert_eq!(sub_587fb0_header(0x61), (6, 1));
        assert_eq!(
            sub_587fb0_seed_tables(1, 6),
            Some((0x00F0_0000, 0x0000_00F0, 0xFF30_01CC, 0))
        );
        assert_eq!(sub_587fb0_seed_tables(9, 0), None);
        assert_eq!(sub_587fb0_block_bytes(28), 112);
    }

    #[test]
    fn sub_588438_fir_rotates_and_biases() {
        let mut history = [
            1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let mut coeffs = [0.0f32; 12];
        coeffs[0] = 0.5;
        coeffs[1] = 0.25;
        coeffs[2] = 0.125;
        let mut buffer = [100.0f32, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0];
        sub_588438_fir(&mut history, &coeffs, &mut buffer, false);
        assert_eq!(
            buffer,
            [
                101.375,
                251.1875,
                451.0625,
                701.0,
                994.6640625,
                1328.96484375,
                1700.7734375
            ]
        );
        assert_eq!(history[11], 101.375);
        assert_eq!(history[5], 1700.7734375);
        let mut biased = [100.0f32, 200.0, 300.0];
        let mut hist2 = [
            1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        sub_588438_fir(&mut hist2, &coeffs, &mut biased, true);
        assert_eq!(biased[0], 101.375 + 12582912.0);
        assert_eq!(biased[1], 251.1875 + 12582912.0);
        assert_eq!(hist2[11], 101.375);
    }

    #[test]
    fn sub_588ce0_gain_constants_and_dispatch_callback() {
        assert_eq!(sub_588ce0_gain(0.25, 0.0), 0.0625);
        assert_eq!(sub_588ce0_mix(2.0, 1.0, 3.0, 0.5), 4.0);
        assert_eq!(sub_588ce0_band_offset(0, 10), 206);
        assert_eq!(sub_588ce0_band_offset(4, 0), 648);
        assert_eq!(SUB588CE0_COPIED_WORDS, 324);
        assert_eq!(SUB588CE0_RAW_GAIN_ZERO, 0.0);
        assert_eq!(SUB588CE0_RAW_GAIN_ONE, -0.9967759847640991);
        assert_eq!(SUB588CE0_STEP_SCALE, 0.06666666666666667);
        assert_eq!(SUB588CE0_ALT_HALF, 0.5);
        let mut seen = Vec::new();
        let mut target = |x: &mut i32| {
            seen.push(*x);
            *x += 1;
            *x
        };
        let mut value = 41;
        assert_eq!(sub_589810_dispatch(&mut value, target), 42);
        assert_eq!(seen, vec![41]);
    }
}
