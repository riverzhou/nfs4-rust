//! Retail 4.50 alignment batch 234.
//!
//! Sources are the Hex-Rays bodies in `re/decompiled/all/` (index
//! `re/decompiled/index.json`).  Every function below is an `untouched`,
//! non-library, non-thunk, `decompiled_ok` row of
//! `docs/data/function_inventory.json`; a global scan of
//! `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and all pending
//! `build/recon/ledger_snippets/*.md` found no earlier use of the names.
//! The numeric assertions use the constants and branch formulas from the
//! decompiled bodies (and, where noted, pairfinal bit values).  Functions
//! whose Hex-Rays body lost register arguments or an untyped helper are
//! ported only as far as the readable logic permits and are marked `partial`
//! in the ledger.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// Pure integer helpers
// ---------------------------------------------------------------------------

/// Original: `sub_516F30` @ `0x00516F30`.
///
/// Detects whether the live network status has diverged from the mirrored
/// copy.  The seven low bits of `raw` are compared against `mirror.bits[0..7]`
/// (`(byte << 6) >> 7` is bit 1, `(byte << 5) >> 7` bit 2, and so on); four
/// further raw bytes and one trailing flag are compared verbatim.  When
/// `active` is zero the original performs no comparison.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusMirror {
    pub bits: [u8; 7],
    pub mid: [u8; 4],
    pub last: u8,
}

pub fn sub_516f30(
    active: bool,
    raw: u8,
    current: &[u8; 4],
    current_last: u8,
    mirror: &StatusMirror,
) -> bool {
    if !active {
        return false;
    }
    let mut changed = false;
    for k in 0..7 {
        if ((raw >> k) & 1) != mirror.bits[k] {
            changed = true;
        }
    }
    if current != &mirror.mid {
        changed = true;
    }
    if mirror.last != current_last {
        changed = true;
    }
    changed
}

// ---------------------------------------------------------------------------
// Audio resampling helpers (0x0057Axxx)
// ---------------------------------------------------------------------------

/// State shared by the `sub_57Axxx` resampling helpers.
///
/// Original layout (`int *a1`): `+0` source index, `+4` 16.16 phase
/// (upper 16 bits cleared after every update), `+8` 16.16 step, then two
/// saved output samples at `+12` and `+12 + sample_size`, followed by their
/// two "carry" flags.  For 8-bit mono `saved_a`/`saved_b` hold one byte,
/// for 16-bit mono one LE word, for 16-bit stereo a LE dword.  The three
/// `*_two` routines reset `+0` to zero before the interpolation, exactly as
/// the decompiled bodies do.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResamplerState {
    pub index: i32,
    pub frac: u32,
    pub step: u32,
    pub saved_a: u32,
    pub saved_b: u32,
    pub flag_a: bool,
    pub flag_b: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResamplerStep {
    /// Bytes emitted before the current sample (saved carry samples).
    pub prefix: Vec<u8>,
    /// Bytes emitted for the current sample.
    pub emitted: Vec<u8>,
}

#[inline]
fn phase_finish(state: &mut ResamplerState, old_index: i32) -> u32 {
    let sum = state.step.wrapping_add(state.frac);
    state.frac = sum & 0xFFFF;
    state.index = old_index.wrapping_add((sum >> 16) as i32);
    sum
}

#[inline]
fn interp8(frac: u32, from: i8, to: i8) -> u8 {
    let a = frac.wrapping_mul(((to as i32) << 8) as u32) >> 16;
    let b = (0xFFFF - frac).wrapping_mul(((from as i32) << 8) as u32) >> 16;
    ((a.wrapping_add(b) as u16) >> 8) as u8
}

#[inline]
fn interp16(frac: u32, from: u16, to: u16) -> u16 {
    let a = (0xFFFF - frac).wrapping_mul(from as u32) >> 16;
    let b = frac.wrapping_mul(to as u32) >> 16;
    a.wrapping_add(b) as u16
}

fn le16(src: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([src[at], src[at + 1]])
}

fn le32(src: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([src[at], src[at + 1], src[at + 2], src[at + 3]])
}

/// Original: `sub_57A30C` @ `0x0057A30C` (two-lookahead 8-bit mono).
///
/// Same interpolation as `sub_57A22C`, but the phase reset `*a1 = 0` happens
/// first and, after the step, a second lookahead byte is captured only when
/// the new 16-bit fraction is not smaller than the step.
pub fn sub_57a30c(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.push(state.saved_b as u8);
    }
    if state.flag_a {
        prefix.push(state.saved_a as u8);
    }
    state.index = 0;
    let frac = state.frac;
    let out = interp8(frac, src[0] as i8, src[1] as i8);
    state.saved_b = src[1] as u32;
    let old = state.index;
    let sum = phase_finish(state, old);
    if (sum & 0xFFFF) < state.step {
        state.flag_a = false;
    } else {
        state.flag_a = true;
        state.saved_a = src[state.index as usize] as u32;
    }
    state.flag_b = true;
    ResamplerStep {
        prefix,
        emitted: vec![out],
    }
}

/// Original: `sub_57A57C` @ `0x0057A57C` (single-lookahead 16-bit mono).
///
/// Both bytes of the little-endian 16-bit sample are interpolated separately
/// with the same 16.16 fraction, then written as one LE word.  The next
/// source word is saved at +14 and its flag at +17.
pub fn sub_57a57c(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.extend_from_slice(&(state.saved_b as u16).to_le_bytes());
    }
    let idx = state.index as usize;
    let frac = state.frac;
    let lo = interp8(frac, src[2 * idx] as i8, src[2 * idx + 2] as i8);
    let hi = interp8(frac, src[2 * idx + 1] as i8, src[2 * idx + 3] as i8);
    state.saved_b = le16(src, 2 * idx + 2) as u32;
    let old = state.index;
    let _ = phase_finish(state, old);
    state.flag_b = true;
    ResamplerStep {
        prefix,
        emitted: vec![lo, hi],
    }
}

/// Original: `sub_57A6B0` @ `0x0057A6B0` (two-lookahead 16-bit mono).
///
/// Same per-byte interpolation as `sub_57A57C`; resets `+0`, stores the next
/// word at +14, and conditionally saves another lookahead word at +12 when
/// `(new_frac >= step)`.
pub fn sub_57a6b0(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.extend_from_slice(&(state.saved_b as u16).to_le_bytes());
    }
    if state.flag_a {
        prefix.extend_from_slice(&(state.saved_a as u16).to_le_bytes());
    }
    state.index = 0;
    let frac = state.frac;
    let lo = interp8(frac, src[0] as i8, src[2] as i8);
    let hi = interp8(frac, src[1] as i8, src[3] as i8);
    state.saved_b = le16(src, 2) as u32;
    let old = state.index;
    let sum = phase_finish(state, old);
    if (sum & 0xFFFF) < state.step {
        state.flag_a = false;
    } else {
        state.flag_a = true;
        state.saved_a = le16(src, 2 * state.index as usize) as u32;
    }
    state.flag_b = true;
    ResamplerStep {
        prefix,
        emitted: vec![lo, hi],
    }
}

/// Original: `sub_57AA64` @ `0x0057AA64` (two-lookahead 16-bit mono, word
/// arithmetic).  Same formula as `sub_57A96C`, with the `*a1 = 0` reset and
/// the conditional second lookahead word at +12.
pub fn sub_57aa64(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.extend_from_slice(&(state.saved_b as u16).to_le_bytes());
    }
    if state.flag_a {
        prefix.extend_from_slice(&(state.saved_a as u16).to_le_bytes());
    }
    state.index = 0;
    let frac = state.frac;
    let out = interp16(frac, le16(src, 0), le16(src, 2));
    state.saved_b = le16(src, 2) as u32;
    let old = state.index;
    let sum = phase_finish(state, old);
    if (sum & 0xFFFF) < state.step {
        state.flag_a = false;
    } else {
        state.flag_a = true;
        state.saved_a = le16(src, 2 * state.index as usize) as u32;
    }
    state.flag_b = true;
    ResamplerStep {
        prefix,
        emitted: out.to_le_bytes().to_vec(),
    }
}

/// Original: `sub_57ACEC` @ `0x0057ACEC` (two-lookahead 16-bit stereo).
///
/// Interleaved L/R words: L blends `word[2i]` with `word[2i+2]`, R blends
/// `word[2i+1]` with `word[2i+3]`; the next sample pair is saved at +16 and
/// its flag at +21.  A second saved pair lives at +12 with its flag at +20.
pub fn sub_57acec(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.extend_from_slice(&(state.saved_b as u32).to_le_bytes());
    }
    if state.flag_a {
        prefix.extend_from_slice(&(state.saved_a as u32).to_le_bytes());
    }
    let idx = state.index as usize;
    let frac = state.frac;
    let base = 4 * idx;
    let l = interp16(frac, le16(src, base), le16(src, base + 4));
    let r = interp16(frac, le16(src, base + 2), le16(src, base + 6));
    state.saved_b = le32(src, base + 4);
    let old = state.index;
    let _ = phase_finish(state, old);
    state.flag_b = true;
    let mut emitted = Vec::with_capacity(4);
    emitted.extend_from_slice(&l.to_le_bytes());
    emitted.extend_from_slice(&r.to_le_bytes());
    ResamplerStep { prefix, emitted }
}

/// Original: `sub_57AE3C` @ `0x0057AE3C` (two-lookahead 16-bit stereo with
/// the `*a1 = 0` reset and conditional second saved pair at +12).
pub fn sub_57ae3c(state: &mut ResamplerState, src: &[u8]) -> ResamplerStep {
    let mut prefix = Vec::new();
    if state.flag_b {
        prefix.extend_from_slice(&(state.saved_b as u32).to_le_bytes());
    }
    if state.flag_a {
        prefix.extend_from_slice(&(state.saved_a as u32).to_le_bytes());
    }
    state.index = 0;
    let frac = state.frac;
    let l = interp16(frac, le16(src, 0), le16(src, 4));
    let r = interp16(frac, le16(src, 2), le16(src, 6));
    state.saved_b = le32(src, 4);
    let old = state.index;
    let sum = phase_finish(state, old);
    if (sum & 0xFFFF) < state.step {
        state.flag_a = false;
    } else {
        state.flag_a = true;
        state.saved_a = le32(src, 4 * state.index as usize);
    }
    state.flag_b = true;
    let mut emitted = Vec::with_capacity(4);
    emitted.extend_from_slice(&l.to_le_bytes());
    emitted.extend_from_slice(&r.to_le_bytes());
    ResamplerStep { prefix, emitted }
}

// ---------------------------------------------------------------------------
// Audio chunk consumption (0x00587xxx)
// ---------------------------------------------------------------------------

/// Original: `sub_587A54` @ `0x00587A54`.
///
/// Consumes `request` samples from a ring-backed chunk beginning at `pos`
/// (limit = end of chunk).  When the request crosses the limit only
/// `limit - pos` samples are converted, the rest of the output is zeroed,
/// and 1 is returned (the new position is `pos + request`, not clamped).
/// A cursor already at or past the limit returns -1 without calling the
/// converter.
pub fn sub_587a54(
    pos: &mut u32,
    limit: u32,
    request: u32,
    stride_shift: u32,
    out_shift: u32,
    src_shift: u32,
    is_16bit: bool,
    mut convert: impl FnMut(bool, u32, u32),
) -> (i32, u32) {
    let start = *pos;
    if start >= limit {
        return (-1, 0);
    }
    *pos = start.wrapping_add(request);
    let n = if start.wrapping_add(request) >= limit {
        limit - start
    } else {
        request
    };
    convert(
        is_16bit,
        n.wrapping_shl(src_shift),
        start.wrapping_shl(stride_shift),
    );
    let zeroed = if start.wrapping_add(request) >= limit {
        request.wrapping_sub(n).wrapping_shl(out_shift)
    } else {
        0
    };
    (1, zeroed)
}

/// Original: `sub_587B80` @ `0x00587B80`.
///
/// Loops until `request` samples were converted; each iteration converts at
/// most `limit - pos + 1` samples and wraps `pos` back to `reset` whenever it
/// passes the chunk limit.  Always returns 1.
pub fn sub_587b80(
    pos: &mut u32,
    limit: u32,
    reset: u32,
    request: u32,
    stride_shift: u32,
    out_shift: u32,
    src_shift: u32,
    is_16bit: bool,
    mut convert: impl FnMut(bool, u32, u32),
) -> i32 {
    let mut remaining = request;
    while remaining > 0 {
        let mut n = limit.wrapping_sub(*pos).wrapping_add(1);
        if remaining < n {
            n = remaining;
        }
        convert(
            is_16bit,
            n.wrapping_shl(src_shift),
            (*pos).wrapping_shl(stride_shift),
        );
        let _ = out_shift;
        *pos = pos.wrapping_add(n);
        remaining -= n;
        if *pos > limit {
            *pos = reset;
        }
    }
    1
}

/// Original: `sub_587C50` @ `0x00587C50`.
///
/// Drafts from the region between `len` (+8) and `pos` (+4).  When that
/// region is exhausted it asks the refill callback; a successful refill
/// restarts at `len = 0`, a failed refill zeroes the whole remainder and
/// resets both cursors.  A null buffer returns -1, `request <= 0` returns 1.
pub fn sub_587c50(
    buf_present: bool,
    pos: &mut u32,
    len: &mut u32,
    request: i32,
    stride_shift: u32,
    out_shift: u32,
    src_shift: u32,
    is_16bit: bool,
    mut convert: impl FnMut(bool, u32, u32),
    mut refill: impl FnMut() -> bool,
) -> i32 {
    if !buf_present {
        return -1;
    }
    if request <= 0 {
        return 1;
    }
    let mut remaining = request;
    while *len < *pos {
        let mut n = *pos - *len;
        if remaining < n as i32 {
            n = remaining as u32;
        }
        convert(
            is_16bit,
            n.wrapping_shl(src_shift),
            (*len).wrapping_shl(stride_shift),
        );
        *len += n;
        remaining -= n as i32;
        if remaining <= 0 {
            return 1;
        }
    }
    if refill() {
        let zeroed = (remaining as u32).wrapping_shl(out_shift);
        let _ = zeroed;
        *len = 0;
        *pos = 0;
        return 1;
    }
    *len = 0;
    let mut n = *pos;
    if remaining < n as i32 {
        n = remaining as u32;
    }
    convert(
        is_16bit,
        n.wrapping_shl(src_shift),
        (*len).wrapping_shl(stride_shift),
    );
    *len = n;
    1
}

// ---------------------------------------------------------------------------
// Small packet header helpers (0x0056Fxxx)
// ---------------------------------------------------------------------------

/// Original: `sub_56FAD0` @ `0x0056FAD0`.
///
/// Inverse of `sub_56FA60` for the same two modes: mode 0 copies
/// `*(u32 *)(a1 + 52)` bytes from src to dst and writes the native LE word
/// 2 at dst+2; mode 1 assembles [src+2..6 → dst+0..4, src+6..12 → dst+4..10,
/// src+12..14 → dst+10..12] and writes the native LE word 6 at dst+12.
/// The first argument (`a1`) only contributes the mode/length fields.
pub fn sub_56fad0(mode: u32, len: u32, dst: &mut [u8], src: &[u8]) -> u16 {
    match mode {
        0 => {
            let n = (len as usize).min(dst.len()).min(src.len());
            dst[..n].copy_from_slice(&src[..n]);
            if dst.len() >= 4 {
                dst[2..4].copy_from_slice(&2u16.to_le_bytes());
            }
            2
        }
        1 => {
            if dst.len() >= 14 && src.len() >= 14 {
                dst[0..4].copy_from_slice(&src[2..6]);
                dst[4..10].copy_from_slice(&src[6..12]);
                dst[10..12].copy_from_slice(&src[12..14]);
                dst[12..14].copy_from_slice(&6u16.to_le_bytes());
            }
            6
        }
        _ => 0,
    }
}

/// Original: `sub_56FB30` @ `0x0056FB30`.
///
/// Builds the fixed part of a datagram header.  mode 0 writes LE word 2 at
/// dst+0, big-endian `host_word` at dst+2 and the dword `-1` at dst+4.
/// mode 1 writes LE word 6 at dst+0 and the big-endian `host_word` at
/// dst+12.  The remaining zero fill in the original goes through the
/// register-argument helper `sub_547C8C`, so it is not asserted here.
pub fn sub_56fb30(mode: u32, host_word: u16, dst: &mut [u8]) -> bool {
    match mode {
        0 => {
            if dst.len() < 8 {
                return false;
            }
            dst[0..2].copy_from_slice(&2u16.to_le_bytes());
            dst[2..4].copy_from_slice(&host_word.to_be_bytes());
            dst[4..8].copy_from_slice(&(-1i32).to_le_bytes());
            true
        }
        1 => {
            if dst.len() < 14 {
                return false;
            }
            dst[0..2].copy_from_slice(&6u16.to_le_bytes());
            dst[12..14].copy_from_slice(&host_word.to_be_bytes());
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Queue/packet plumbing (0x00570xxx)
// ---------------------------------------------------------------------------

/// Payload node used by the `0x0056Fxxx`/`0x00570xxx` queue helpers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueueNode {
    pub header: [u32; 5],
    /// Byte at `node + 7*4` (control byte).
    pub control: Vec<u8>,
    /// Buffer at `node + 8*4`.
    pub payload: Vec<u8>,
    /// Count at `node + 9*4`.
    pub count: i32,
}

/// Original: `sub_5701E0` @ `0x005701E0`.
///
/// Takes a node from the free list at `a1+140`; returns 0 when none is
/// available.  Stores `a5 + 1` in node.count, writes the control byte `a4`,
/// copies `a5` payload bytes, fills the five-word header from `a2` (or zeros
/// the "flag" word when `a2` is null) and pushes the node onto the queue at
/// `a1+196` before the delay callback `a1+44`.  The original return value is
/// the untouched register `v12`.
pub fn sub_5701e0(
    free: &mut Vec<QueueNode>,
    queue: &mut Vec<QueueNode>,
    header: Option<[u32; 5]>,
    payload: &[u8],
    a4: u8,
    a5: usize,
    mut delay: impl FnMut(),
) -> Option<usize> {
    let mut node = free.pop()?;
    node.count = a5 as i32 + 1;
    if node.control.is_empty() {
        node.control.push(0);
    }
    node.control[0] = a4;
    if node.payload.len() < a5 {
        node.payload.resize(a5, 0);
    }
    node.payload[..a5].copy_from_slice(&payload[..a5]);
    node.header = match header {
        Some(h) => h,
        None => [1, 0, 0, 0, 0],
    };
    let id = queue.len();
    queue.push(node);
    delay();
    Some(id)
}

/// Original: `sub_570260` @ `0x00570260`.
///
/// Pops a queued node from `a1+168`, copies its five header words into `a2`,
/// returns the control byte via `a4`, copies `min(count - 1, a5)` bytes back
/// to `a3`, pushes the node onto the queue at `a1+112` and returns `a4=0`
/// when the source queue is empty.  The original's return register `v10` is
/// unresolved and is modelled here as the number of copied bytes.
pub fn sub_570260(
    src_queue: &mut Vec<QueueNode>,
    done_queue: &mut Vec<QueueNode>,
    header_out: &mut [u32; 5],
    payload_out: &mut [u8],
    control_out: &mut u8,
    a5: usize,
) -> usize {
    let node = match src_queue.pop() {
        Some(n) => n,
        None => {
            *control_out = 0;
            return 0;
        }
    };
    let mut n = (node.count - 1).max(0) as usize;
    if n > a5 {
        n = a5;
    }
    *header_out = node.header;
    *control_out = *node.control.first().unwrap_or(&0);
    let copy_n = n.min(payload_out.len()).min(node.payload.len());
    payload_out[..copy_n].copy_from_slice(&node.payload[..copy_n]);
    done_queue.push(node);
    copy_n
}

// ---------------------------------------------------------------------------
// Decompression / blit helpers
// ---------------------------------------------------------------------------

/// Original: `sub_56D3B0` @ `0x0056D3B0`.
///
/// Decodes `a7` rows by `a6` columns of nibble pairs.  The source row base is
/// `a5 * a8 + a4 + 16`, row stride `a8`, and each row starts at
/// `(a3 / 2) + row_base`; a row visits `a6 / 2` bytes.  Every non-zero high
/// nibble calls the decoder dispatch once and every non-zero low nibble calls
/// it once with `(column_word, row)`; `column_word` advances by 2 per byte.
pub fn sub_56d3b0(
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    src: &[u8],
    mut emit: impl FnMut(i32, i32),
) -> i32 {
    let mut result = a8;
    if a7 > 0 {
        let v14 = a3 / 2;
        let mut row = a2;
        let row_end = a7 + a2;
        let mut row_base = a5 * a8 + a4 + 16;
        while row < row_end {
            let start = (v14 + row_base) as usize;
            let mut col = 0i32;
            if a6 > 0 {
                let mut k = 0usize;
                while col < a6 {
                    let byte = src[start + k];
                    k += 1;
                    if byte >> 4 != 0 {
                        emit(col, row);
                    }
                    if byte & 0xF != 0 {
                        emit(col, row);
                    }
                    col += 2;
                }
            }
            row_base += a8;
            row += 1;
            result = a8;
        }
    }
    result
}

/// Original: `sub_57E8B0` @ `0x0057E8B0`.
///
/// Codec block loop: `rows = (be32(p+2) >> 8)`, `cols = (be16(p+6))`.
/// When `a3 != 0`, traverses a `cols x rows` block in 4-wide groups calling
/// `sub_57E560(out, 2*cols, block_ptr)`; the output pointer advances by a
/// whole block of `8*cols` bytes per row and the pointer per block is
/// re-read as `v7 = v10 + 8` after every inner iteration.
pub fn sub_57e8b0(
    p: &[u8],
    out: &mut [u8],
    a3: bool,
    mut decode_block: impl FnMut(&mut [u8], usize, &[u8]),
) -> u32 {
    let rows = (u32::from_be_bytes([p[2], p[3], p[4], p[5]]) >> 8) as usize;
    let cols = u16::from_be_bytes([p[6], p[7]]) as usize;
    if a3 {
        let mut v7 = 8usize;
        let mut out_pos = 0usize;
        let mut count = 0usize;
        while count < rows {
            let mut i = 0usize;
            while i < cols {
                let block = &p[v7..v7 + 8];
                decode_block(&mut out[out_pos + i * 2..], cols * 2, block);
                i += 4;
                v7 += 8;
            }
            out_pos += cols * 8;
            count += 1;
        }
    }
    rows as u32
}

// ---------------------------------------------------------------------------
// Control-flow helpers ported with explicit state and closures
// ---------------------------------------------------------------------------

/// State for `sub_516730` (networking mode toggle).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetMode {
    pub flag_852ee0: u32,
    pub flag_7c4d3c: u32,
    pub flag_8535ac: u32,
}

/// Original: `sub_516730` @ `0x00516730`.  Returns whether the fallback
/// teardown (`sub_4FB9C0`) was invoked.
pub fn sub_516730(
    mode: &mut NetMode,
    dword_729288: u32,
    word_82650c: u16,
    probe: impl FnOnce() -> bool,
) -> bool {
    if dword_729288 != 0 {
        let v2 = (mode.flag_852ee0 == 0) as u32;
        mode.flag_852ee0 = v2;
        mode.flag_7c4d3c = v2;
        return false;
    }
    if word_82650c == 0 {
        mode.flag_8535ac = (mode.flag_852ee0 == 0) as u32;
        if mode.flag_8535ac == 0 && probe() {
            return true;
        }
        return false;
    }
    if mode.flag_852ee0 != 0 {
        mode.flag_7c4d3c = 1;
    } else {
        mode.flag_8535ac = 1;
    }
    false
}

/// Original: `sub_5099C0` @ `0x005099C0`.  Applies the four camera/vector
/// transforms in place: entry `i` is a 12-byte triple whose second word
/// (`+4`) is overwritten by `eval(&entry)`; the other two words stay
/// untouched.  `prepare()` stands for `sub_54BB90(a2)`.  Returns 3, the last
/// loop index.
pub fn sub_5099c0(
    entries: &mut [[u32; 3]; 4],
    mut prepare: impl FnMut(),
    mut eval: impl FnMut(usize, &[u8; 12]) -> f32,
) -> usize {
    prepare();
    for i in 0..4 {
        let mut bytes = [0u8; 12];
        for (w, slot) in entries[i].iter().enumerate() {
            bytes[w * 4..w * 4 + 4].copy_from_slice(&slot.to_le_bytes());
        }
        let value = eval(i, &bytes);
        entries[i][1] = value.to_bits();
    }
    3
}

/// Original: `sub_559280` @ `0x00559280`.
///
/// If object field +16 is zero returns 1 immediately.  Otherwise calls
/// `sub_5571D0` when field +168 is non-zero, invokes vtable+32, clears field
/// +164, reads field +12, clears field +16 and returns vtable+24(field+12).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StreamObj {
    pub field_12: u32,
    pub field_16: u32,
    pub field_164: u32,
    pub field_168: u32,
}

pub fn sub_559280(
    obj: &mut StreamObj,
    mut cleanup: impl FnMut(&mut StreamObj),
    mut vtable32: impl FnMut(&mut StreamObj),
    mut vtable24: impl FnMut(u32) -> i32,
) -> i32 {
    if obj.field_16 == 0 {
        return 1;
    }
    if obj.field_168 != 0 {
        cleanup(obj);
    }
    vtable32(obj);
    obj.field_164 = 0;
    let v5 = obj.field_12;
    obj.field_16 = 0;
    vtable24(v5)
}

/// Original: `sub_559500` @ `0x00559500` (`sub_55950` in inventory:
/// `sub_559500` @ `0x00559500`).
///
/// Marks field +74 when the +75 flag is set and spins while it stays set,
/// calling the scheduler pump once per iteration; then closes the socket at
/// +24 unless it is `-1`, frees the object and returns 1.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetCloseState {
    pub socket: i32,
    pub field_74: u8,
    pub field_75: u8,
}

pub fn sub_559500(
    state: &mut NetCloseState,
    mut pump: impl FnMut(&mut NetCloseState),
    mut closesocket: impl FnMut(i32),
    mut free: impl FnMut(),
) -> i32 {
    if state.field_75 != 0 {
        state.field_74 = 1;
        while state.field_75 != 0 {
            pump(state);
        }
    }
    if state.socket != -1 {
        closesocket(state.socket);
    }
    free();
    1
}

/// Original: `sub_52CD80` @ `0x0052CD80`.
///
/// Opens a stream endpoint and stores the result at +360: a non-zero handle
/// is handed to the success callback, zero reports through the failure
/// callback.  The initial `sub_55DB00()` call is represented by `init`.
pub fn sub_52cd80(
    field_360: &mut u32,
    mut init: impl FnMut(),
    mut open: impl FnMut(u32) -> u32,
    mut on_success: impl FnMut(u32),
    mut on_failure: impl FnMut(),
) -> u32 {
    init();
    let handle = open(1);
    *field_360 = handle;
    if handle != 0 {
        on_success(handle);
    } else {
        on_failure();
    }
    handle
}

/// Original: `sub_53B330` @ `0x0053B330`.
///
/// Health/segment bar: draws the background bar `(a1, a2, a2+9, a1+31)` with
/// colour `a3`, then up to five segments `(x, a2+1, a2+8, x+5)` at
/// `x = a1+1, a1+7, ...` with a colour selected by `a4`:
/// `<250` → -16739840, `<500` → -7171584, otherwise -7208960.  The number
/// of segment draws is: `a4<=0`: 0; `<=125`: 5; `<=250`: 4; `<=375`: 3;
/// `<=500`: 2; `>500`: 1.  Each draw is `(x0, y0, y1, x1, colour)`.
pub fn sub_53b330(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut draw: impl FnMut(i32, i32, i32, i32, i32),
) {
    draw(a1, a2, a2 + 9, a1 + 31, a3);
    if a4 == 0 {
        return;
    }
    let color = if a4 >= 250 {
        if a4 >= 500 {
            -7_208_960
        } else {
            -7_171_584
        }
    } else {
        -16_739_840
    };
    let v11 = a2 + 1;
    let v6 = a1 + 1;
    draw(v6, v11, v11 + 7, v6 + 5, color);
    if a4 <= 500 {
        let v7 = v6 + 6;
        draw(v7, v11, v11 + 7, v7 + 5, color);
        if a4 <= 375 {
            let v8 = v7 + 6;
            draw(v8, v11, v11 + 7, v8 + 5, color);
            if a4 <= 250 {
                let v9 = v8 + 6;
                draw(v9, v11, v11 + 7, v9 + 5, color);
                if a4 <= 125 {
                    draw(v9 + 6, v11, v11 + 7, v9 + 11, color);
                }
            }
        }
    }
}

/// Rectangle and flags produced by `sub_551320`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlitPlan {
    pub dest: [i32; 4],
    pub src: [i32; 4],
    pub flags: u32,
    pub param: Option<[i32; 2]>,
}

/// Original: `sub_551320` @ `0x00551320`.
///
/// Builds two clamped rectangles and the blt flags from `a11`:
/// bits0..1: 3→32, 2→16, 1→64; bit2 → |2; bit3 → |4; bit0x10 → flag
/// 0x00800000; any low-nibble flag → `prepare` supplies the second parameter
/// word and sets 0x800 on top of the initial 0x01000000.  The final virtual
/// call's `== 0` result is returned.
pub fn sub_551320(
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: u8,
    mut prepare: impl FnMut() -> i32,
    mut blit: impl FnMut(&BlitPlan) -> bool,
) -> bool {
    let mut flags: u32 = 0x0100_0000;
    let mut v13: u32 = 0;
    if (a11 & 3) == 3 {
        v13 = 32;
    } else if (a11 & 2) != 0 {
        v13 = 16;
    } else if (a11 & 1) != 0 {
        v13 = 64;
    }
    if (a11 & 4) != 0 {
        v13 |= 2;
    }
    if (a11 & 8) != 0 {
        v13 |= 4;
    }
    if (a11 & 0x10) != 0 {
        flags |= 0x0080_0000;
    }
    let mut param = None;
    if v13 != 0 {
        let p = prepare();
        flags |= 0x0800;
        param = Some([100, p]);
    }
    let plan = BlitPlan {
        dest: [a2, a4, a2 + a3, a4 + a5],
        src: [a7, a8, a9 + a7, a10 + a8],
        flags,
        param,
    };
    blit(&plan)
}

/// One 20-byte request entry in the `sub_55BB90` list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestEntry {
    pub x: u32,
    pub y: u32,
    /// Signed byte at +15; bit 0x80 marks an entry whose send failed.
    pub flags: u8,
    /// Byte at +18 (kind selector).
    pub kind: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestList {
    pub active: u32,
    pub count: i32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub entries: Vec<RequestEntry>,
}

// ---------------------------------------------------------------------------
// Replacement helpers (selected after a parallel batch picked up 7 names)
// ---------------------------------------------------------------------------

/// Original: `sub_557F00` @ `0x00557F00`.
///
/// Validates a network-order service header and walks `(a3 - 2) >> 6`
/// 64-byte blocks at packet offset 2 (magic word at block start, NUL-terminated
/// 48-byte string at block offset 2).  A block whose big-endian high half is
/// 2238 and whose first 48 string bytes equal `mac` invokes the callback with
/// `strlen(string) + 1`.  Returns false on either header mismatch.
pub fn sub_557f00(
    mac: &[u8; 48],
    header: &[u8],
    a3: usize,
    packet: &[u8],
    mut on_match: impl FnMut(usize),
) -> bool {
    if header.len() < 14 || u16::from_le_bytes([header[12], header[13]]) != 0x5204 {
        return false;
    }
    if packet.len() < 4
        || u32::from_be_bytes([packet[0], packet[1], packet[2], packet[3]]) >> 16 != 2
    {
        return false;
    }
    let blocks = a3.wrapping_sub(2) >> 6;
    for k in 0..blocks {
        let base = 2 + 64 * k;
        let text_base = 4 + 64 * k;
        if packet.len() < text_base + 48 {
            break;
        }
        let magic = u32::from_be_bytes([
            packet[base],
            packet[base + 1],
            packet[base + 2],
            packet[base + 3],
        ]) >> 16;
        if magic == 2238 && &packet[text_base..text_base + 48] == mac {
            let len = packet[text_base..]
                .iter()
                .position(|&b| b == 0)
                .unwrap_or(packet.len() - text_base);
            on_match(len + 1);
        }
    }
    true
}

/// Original: `sub_549A10` @ `0x00549A10`.
///
/// Three branches of the small add-on hook: disabled flag returns -10; a null
/// probe returns -8; otherwise the probe object gets `dl` written at +44, the
/// dword at +8 is passed to the finisher and 0 is returned.  The `dl` byte is
/// supplied explicitly because its origin is outside the body.
pub fn sub_549a10(
    enabled: bool,
    probe: impl FnOnce() -> Option<u32>,
    dl: u8,
    write44: impl FnOnce(u32, u8),
    read8: impl FnOnce(u32) -> u32,
    finish: impl FnOnce(u32),
) -> i32 {
    if !enabled {
        return -10;
    }
    let p = match probe() {
        Some(p) => p,
        None => return -8,
    };
    write44(p, dl);
    finish(read8(p));
    0
}

/// Original: `sub_5602C0` @ `0x005602C0` (`sub_55DEB0` lookup, then release
/// and format with the register byte `dl`).  A failed lookup returns 0 without
/// releasing or formatting.
pub fn sub_5602c0(
    name: &str,
    a2: i32,
    dl: u8,
    lookup: impl FnOnce(&str) -> Option<u32>,
    release: impl FnOnce(u32),
    format: impl FnOnce(u8, i32) -> i32,
) -> i32 {
    match lookup(name) {
        None => 0,
        Some(v) => {
            release(v);
            format(dl, a2)
        }
    }
}

/// Original: `sub_5602F0` @ `0x005602F0` (same wrapper as `sub_5602C0` but
/// with the `sub_55DEE0` lookup).
pub fn sub_5602f0(
    name: &str,
    a2: i32,
    dl: u8,
    lookup: impl FnOnce(&str) -> Option<u32>,
    release: impl FnOnce(u32),
    format: impl FnOnce(u8, i32) -> i32,
) -> i32 {
    match lookup(name) {
        None => 0,
        Some(v) => {
            release(v);
            format(dl, a2)
        }
    }
}

/// The two reference words of a racer cleared by `sub_509220`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RacerRefs {
    pub field_2584: i32,
    pub field_2588: i32,
}

/// Original: `sub_509220` @ `0x00509220`.
///
/// Releases the active global reference (`dword_828F54`) when this racer is
/// the current table entry, `dword_7C3C00 == 1` and the global is non-zero;
/// releases this racer's +2588 reference; then, if +2584 held a reference at
/// entry, releases it and clears +2584 on every slot still pointing at the
/// same value.  `Err(())` stands for the original returning the `a1` pointer
/// (no +2584 reference), `Ok(n)` for the loop ending at the slot count `n`.
pub fn sub_509220(
    a1: &mut RacerRefs,
    is_current: bool,
    dword_7c3c00: i32,
    global_828f54: &mut i32,
    slots: &mut [RacerRefs],
    mut release: impl FnMut(i32),
) -> Result<usize, ()> {
    let v5 = a1.field_2584;
    if is_current && dword_7c3c00 == 1 && *global_828f54 != 0 {
        release(*global_828f54);
        *global_828f54 = 0;
    }
    if a1.field_2588 != 0 {
        release(a1.field_2588);
        a1.field_2588 = 0;
    }
    if v5 != 0 {
        release(v5);
        for i in 0..slots.len() {
            if slots[i].field_2584 == v5 {
                slots[i].field_2584 = 0;
            }
        }
        return Ok(slots.len());
    }
    Err(())
}

/// Original: `sub_553880` @ `0x00553880`.
///
/// Copies `32 * count` bytes from the object's +8 buffer into a temporary
/// sized `align4(32 * count)` and hands it to `sub_552F90`.  A null object
/// returns 0.  The virtual-call target and its first argument are lost in the
/// decompiled body, so the finisher is supplied as a closure.
pub fn sub_553880(obj: Option<(&[u8], u32)>, mut finish: impl FnMut(&[u8]) -> i32) -> i32 {
    let Some((data, count)) = obj else {
        return 0;
    };
    let bytes = (count as usize).saturating_mul(32);
    let mut buf = vec![0u8; (bytes + 3) & !3];
    let n = bytes.min(data.len());
    buf[..n].copy_from_slice(&data[..n]);
    finish(&buf[..bytes])
}

/// Original: `sub_55D8D0` @ `0x0055D8D0`.
///
/// Looks up the queue slot `104 * (a1 & 0x1F)`; when the slot is active
/// acquires a lock token, calls `sub_55D240` and returns the dword at +20 of
/// the found entry (0 when not found), then releases the token.  The lock
/// helpers are closures because the slot flag pointer `v8` was not recovered.
pub fn sub_55d8d0(
    a1: u32,
    slot_active: bool,
    mut acquire: impl FnMut() -> u32,
    mut release: impl FnMut(u32),
    mut lookup: impl FnMut(u32) -> Option<u32>,
) -> u32 {
    let token = if slot_active { acquire() } else { 0 };
    let result = lookup(a1).unwrap_or(0);
    if slot_active {
        release(token);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_516f30_compares_seven_bits_four_bytes_and_the_trailing_flag() {
        let mirror = StatusMirror {
            bits: [1, 0, 1, 1, 0, 0, 1],
            mid: [1, 2, 3, 4],
            last: 0,
        };
        let raw = 1 | (1 << 2) | (1 << 3) | (1 << 6);
        assert!(!sub_516f30(true, raw, &[1, 2, 3, 4], 0, &mirror));
        assert!(!sub_516f30(false, 0xFF, &[9, 9, 9, 9], 1, &mirror));
        for bit in 0..7 {
            assert!(sub_516f30(
                true,
                raw ^ (1 << bit),
                &[1, 2, 3, 4],
                0,
                &mirror
            ));
        }
        for i in 0..4 {
            let mut cur = [1u8, 2, 3, 4];
            cur[i] ^= 1;
            assert!(sub_516f30(true, raw, &cur, 0, &mirror));
        }
        assert!(sub_516f30(true, raw, &[1, 2, 3, 4], 1, &mirror));
    }

    fn frac_state(frac: u32, step: u32) -> ResamplerState {
        ResamplerState {
            frac,
            step,
            ..Default::default()
        }
    }

    #[test]
    fn sub_57a30c_resets_index_and_conditionally_captures_lookahead() {
        let src = [0x10u8, 0x30, 0x50, 0x70, 0x90];
        let mut st = frac_state(0x8000, 0x10000);
        st.index = 9;
        st.flag_a = true;
        st.saved_a = 0xAA;
        let r = sub_57a30c(&mut st, &src);
        assert_eq!(r.prefix, vec![0xAA]);
        assert_eq!(r.emitted, vec![0x1F]);
        assert_eq!(st.saved_b, 0x30);
        // (0 + 0x10000 + 0x8000) & 0xffff = 0x8000 < step 0x10000
        assert!(!st.flag_a);
        assert_eq!(st.index, 1);
        assert!(st.flag_b);
        let mut st2 = frac_state(0x2000, 0x4000);
        st2.index = 7;
        let r2 = sub_57a30c(&mut st2, &src);
        assert_eq!(r2.emitted, vec![0x13]);
        assert!(st2.flag_a);
        assert_eq!(st2.saved_a, src[0] as u32);
        assert_eq!(st2.index, 0);
    }

    #[test]
    fn sub_57a57c_interpolates_both_bytes_of_a_sixteen_bit_mono_sample() {
        let src = [0x10u8, 0x20, 0x30, 0x40, 0x50, 0x60];
        let mut st = frac_state(0x8000, 0x10000);
        let r = sub_57a57c(&mut st, &src);
        assert_eq!(r.emitted, vec![0x1F, 0x2F]);
        assert_eq!(st.saved_b, 0x4030);
        assert_eq!(st.index, 1);
        assert_eq!(st.frac, 0x8000);
        let r2 = sub_57a57c(&mut st, &src);
        assert_eq!(r2.prefix, vec![0x30, 0x40]);
        assert_eq!(r2.emitted, vec![0x3F, 0x4F]);
        let mut st0 = frac_state(0, 0x10000);
        assert_eq!(sub_57a57c(&mut st0, &src).emitted, vec![0x0F, 0x1F]);
    }

    #[test]
    fn sub_57a6b0_two_lookahead_sixteen_bit_mono_matches_the_formula() {
        let src = [0x10u8, 0x20, 0x30, 0x40, 0x50, 0x60];
        let mut st = frac_state(0x8000, 0x10000);
        st.index = 5;
        let r = sub_57a6b0(&mut st, &src);
        assert_eq!(r.emitted, vec![0x1F, 0x2F]);
        assert_eq!(st.saved_b, 0x4030);
        assert_eq!(st.index, 1);
        assert!(!st.flag_a);
        let mut st2 = frac_state(0x2000, 0x4000);
        let r2 = sub_57a6b0(&mut st2, &src);
        assert_eq!(r2.emitted, vec![0x13, 0x23]);
        assert!(st2.flag_a);
        assert_eq!(st2.saved_a, 0x2010);
        assert_eq!(st2.index, 0);
    }

    #[test]
    fn sub_57aa64_two_lookahead_word_arithmetic() {
        let src = [0x00u8, 0x10, 0x00, 0x20, 0x00, 0x30];
        let mut st = frac_state(0x8000, 0x10000);
        st.index = 3;
        let r = sub_57aa64(&mut st, &src);
        assert_eq!(r.emitted, vec![0xFF, 0x17]);
        assert_eq!(st.saved_b, 0x2000);
        assert_eq!(st.index, 1);
        assert!(!st.flag_a);
        let mut st2 = frac_state(0x2000, 0x4000);
        let r2 = sub_57aa64(&mut st2, &src);
        assert_eq!(r2.emitted, vec![0xFF, 0x11]);
        assert!(st2.flag_a);
        assert_eq!(st2.saved_a, 0x1000);
        assert_eq!(st2.index, 0);
    }

    #[test]
    fn sub_57acec_interleaves_left_and_right_sixteen_bit_words() {
        let src = [0x00u8, 0x10, 0x00, 0x20, 0x00, 0x30, 0x00, 0x40, 0x00, 0x50];
        let mut st = frac_state(0x8000, 0x10000);
        let r = sub_57acec(&mut st, &src);
        assert_eq!(r.emitted, vec![0xFF, 0x1F, 0xFF, 0x2F]);
        assert_eq!(st.saved_b, 0x4000_3000);
        assert_eq!(st.index, 1);
        let mut st0 = frac_state(0, 0x10000);
        assert_eq!(
            sub_57acec(&mut st0, &src).emitted,
            vec![0xFF, 0x0F, 0xFF, 0x1F]
        );
    }

    #[test]
    fn sub_57ae3c_two_lookahead_stereo_matches_the_formula() {
        let src = [
            0x00u8, 0x10, 0x00, 0x20, 0x00, 0x30, 0x00, 0x40, 0x00, 0x50, 0x00, 0x60,
        ];
        let mut st = frac_state(0x8000, 0x10000);
        st.index = 4;
        let r = sub_57ae3c(&mut st, &src);
        assert_eq!(r.emitted, vec![0xFF, 0x1F, 0xFF, 0x2F]);
        assert_eq!(st.saved_b, 0x4000_3000);
        assert_eq!(st.index, 1);
        assert!(!st.flag_a);
        let mut st2 = frac_state(0x2000, 0x4000);
        let r2 = sub_57ae3c(&mut st2, &src);
        assert_eq!(r2.emitted, vec![0xFF, 0x13, 0xFF, 0x23]);
        assert!(st2.flag_a);
        assert_eq!(st2.saved_a, 0x2000_1000);
        assert_eq!(st2.index, 0);
    }

    #[test]
    fn sub_587a54_consumes_across_the_limit_and_zeroes_the_remainder() {
        let mut calls = Vec::new();
        let mut pos = 2u32;
        let (ret, zeroed) = sub_587a54(&mut pos, 5, 2, 1, 2, 1, false, |is16, n, off| {
            calls.push((is16, n, off))
        });
        assert_eq!((ret, zeroed, pos), (1, 0, 4));
        assert_eq!(calls, vec![(false, 4, 4)]);
        calls.clear();
        let mut pos = 4u32;
        let (ret, zeroed) = sub_587a54(&mut pos, 5, 3, 0, 2, 1, true, |is16, n, off| {
            calls.push((is16, n, off))
        });
        assert_eq!((ret, zeroed, pos), (1, 8, 7));
        assert_eq!(calls, vec![(true, 2, 4)]);
        calls.clear();
        let mut pos = 5u32;
        assert_eq!(
            sub_587a54(&mut pos, 5, 1, 0, 0, 0, false, |_, _, _| calls
                .push((false, 0, 0))),
            (-1, 0)
        );
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_587b80_wraps_the_cursor_and_always_returns_one() {
        let mut calls = Vec::new();
        let mut pos = 3u32;
        let r = sub_587b80(&mut pos, 4, 1, 5, 1, 1, 1, false, |is16, n, off| {
            calls.push((is16, n, off))
        });
        assert_eq!(r, 1);
        assert_eq!(pos, 4);
        assert_eq!(calls, vec![(false, 4, 6), (false, 6, 2)]);
        let mut pos = 1u32;
        let mut calls = Vec::new();
        let r = sub_587b80(&mut pos, 4, 1, 2, 0, 0, 0, true, |is16, n, off| {
            calls.push((is16, n, off))
        });
        assert_eq!((r, pos), (1, 3));
        assert_eq!(calls, vec![(true, 2, 1)]);
    }

    #[test]
    fn sub_587c50_handles_drafting_refill_failure_and_null_buffer() {
        let mut pos = 6u32;
        let mut len = 2u32;
        let mut calls: Vec<(bool, u32, u32)> = Vec::new();
        let r = sub_587c50(
            true,
            &mut pos,
            &mut len,
            5,
            1,
            1,
            1,
            false,
            |_, _, _| {},
            || true,
        );
        assert_eq!((r, pos, len), (1, 0, 0));
        let mut pos = 6u32;
        let mut len = 2u32;
        let mut calls2 = Vec::new();
        let r = sub_587c50(
            true,
            &mut pos,
            &mut len,
            5,
            0,
            0,
            0,
            false,
            |is16, n, off| calls2.push((is16, n, off)),
            || false,
        );
        let _ = &mut calls;
        assert_eq!((r, pos, len), (1, 6, 1));
        assert_eq!(calls2, vec![(false, 4, 2), (false, 1, 0)]);
        let mut pos = 0;
        let mut len = 0;
        assert_eq!(
            sub_587c50(
                false,
                &mut pos,
                &mut len,
                1,
                0,
                0,
                0,
                false,
                |_, _, _| {},
                || true
            ),
            -1
        );
        assert_eq!(
            sub_587c50(
                true,
                &mut pos,
                &mut len,
                0,
                0,
                0,
                0,
                false,
                |_, _, _| {},
                || true
            ),
            1
        );
    }

    #[test]
    fn sub_56fad0_writes_the_native_length_words() {
        let src = [
            0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0x12, 0x34, 0x56, 0x78,
        ];
        let mut dst = [0u8; 16];
        assert_eq!(sub_56fad0(0, 8, &mut dst, &src), 2);
        assert_eq!(&dst[0..2], &src[0..2]);
        assert_eq!(&dst[2..4], &[2, 0]);
        assert_eq!(&dst[4..8], &src[4..8]);
        let mut d1 = [0u8; 16];
        assert_eq!(sub_56fad0(1, 0, &mut d1, &src), 6);
        assert_eq!(&d1[0..4], &src[2..6]);
        assert_eq!(&d1[4..10], &src[6..12]);
        assert_eq!(&d1[10..12], &src[12..14]);
        assert_eq!(&d1[12..14], &[6, 0]);
        assert_eq!(sub_56fad0(9, 0, &mut d1, &src), 0);
    }

    #[test]
    fn sub_56fb30_builds_each_datagram_header_branch() {
        let mut dst = [0xEEu8; 16];
        assert!(sub_56fb30(0, 0x1234, &mut dst));
        assert_eq!(&dst[0..2], &[2, 0]);
        assert_eq!(&dst[2..4], &[0x12, 0x34]);
        assert_eq!(&dst[4..8], &[0xFF, 0xFF, 0xFF, 0xFF]);
        let mut d1 = [0xEEu8; 16];
        assert!(sub_56fb30(1, 0xABCD, &mut d1));
        assert_eq!(&d1[0..2], &[6, 0]);
        assert_eq!(&d1[12..14], &[0xAB, 0xCD]);
        let mut d2 = [0u8; 4];
        assert!(!sub_56fb30(1, 1, &mut d2));
        assert!(!sub_56fb30(2, 1, &mut dst));
    }

    fn node(count: i32, payload: &[u8]) -> QueueNode {
        QueueNode {
            header: [10, 11, 12, 13, 14],
            control: vec![0, 0],
            payload: payload.to_vec(),
            count,
        }
    }

    #[test]
    fn sub_5701e0_takes_a_free_node_fills_it_and_pushes_it() {
        let mut free = vec![node(0, &[])];
        let mut queue = Vec::new();
        let mut delayed = 0;
        let id = sub_5701e0(
            &mut free,
            &mut queue,
            Some([1, 2, 3, 4, 5]),
            &[7, 8, 9, 10, 11, 12],
            0x42,
            5,
            || delayed += 1,
        );
        assert_eq!(id, Some(0));
        assert_eq!(delayed, 1);
        assert_eq!(free.len(), 0);
        assert_eq!(queue[0].count, 6);
        assert_eq!(queue[0].control[0], 0x42);
        assert_eq!(&queue[0].payload[..5], &[7, 8, 9, 10, 11]);
        assert_eq!(queue[0].header, [1, 2, 3, 4, 5]);
        let mut empty = Vec::new();
        let mut q2 = Vec::new();
        assert_eq!(
            sub_5701e0(&mut empty, &mut q2, None, &[1], 1, 1, || {}),
            None
        );
        free.push(node(0, &[]));
        assert_eq!(
            sub_5701e0(&mut free, &mut q2, None, &[1], 1, 1, || {}),
            Some(0)
        );
        assert_eq!(q2[0].header[0], 1);
        assert_eq!(q2[0].header[1..], [0, 0, 0, 0]);
    }

    #[test]
    fn sub_570260_pops_a_node_and_caps_the_payload_copy() {
        let mut src = vec![node(6, &[1, 2, 3, 4, 5, 6])];
        let mut done = Vec::new();
        let mut header = [0u32; 5];
        let mut out = [0u8; 4];
        let mut ctl = 0u8;
        assert_eq!(
            sub_570260(&mut src, &mut done, &mut header, &mut out, &mut ctl, 4),
            4
        );
        assert_eq!(header, [10, 11, 12, 13, 14]);
        assert_eq!(ctl, 0);
        assert_eq!(out, [1, 2, 3, 4]);
        assert_eq!(done.len(), 1);
        assert!(src.is_empty());
        let mut header = [0u32; 5];
        let mut out = [9u8; 4];
        let mut ctl = 9u8;
        let mut none: Vec<QueueNode> = Vec::new();
        assert_eq!(
            sub_570260(&mut none, &mut done, &mut header, &mut out, &mut ctl, 4),
            0
        );
        assert_eq!(ctl, 0);
        assert_eq!(out, [9u8; 4]);
    }

    #[test]
    fn sub_56d3b0_visits_nibble_pairs_and_advances_by_the_configured_strides() {
        // a3=2 -> column base 1; row_base = a5*a8 + a4 + 16 = 0*2 + 0 + 16 = 16
        let mut src = vec![0u8; 32];
        src[17] = 0x12; // row 0: high nibble -> emit(0,0); low nibble -> emit(0,0)
        src[18] = 0x00;
        src[19] = 0x01; // row 1 (row_base 18 + base 1): low nibble only
        let mut calls = Vec::new();
        let r = sub_56d3b0(0, 2, 0, 0, 4, 2, 2, &src, |c, r| calls.push((c, r)));
        assert_eq!(r, 2);
        assert_eq!(calls, vec![(0, 0), (0, 0), (0, 1)]);
        let mut calls2 = Vec::new();
        let r2 = sub_56d3b0(5, 4, 0, 0, 4, 0, 3, &src, |c, r| calls2.push((c, r)));
        assert_eq!(r2, 3);
        assert!(calls2.is_empty());
    }

    #[test]
    fn sub_57e8b0_iterates_rows_and_four_column_groups() {
        // be32(p+2)>>8 = rows (3 bytes starting at +3); be16(p+6) = cols
        let mut p = vec![0u8; 40];
        p[2] = 0x00;
        p[3] = 0x00;
        p[4] = 0x02;
        p[5] = 0x00; // rows = 2
        p[6] = 0x00;
        p[7] = 0x06; // cols = 6
        let mut out = vec![0u8; 2 * 6 * 8];
        let base = out.as_ptr() as usize;
        let mut calls = Vec::new();
        let rows = sub_57e8b0(&p, &mut out, true, |o, cols2, block| {
            calls.push((o.as_ptr() as usize - base, cols2, block[0]));
        });
        assert_eq!(rows, 2);
        // 6 cols -> two 4-wide groups per row (i=0,4); block pointer starts at 8
        assert_eq!(calls.len(), 4);
        assert_eq!(calls[0].1, 12);
        assert_eq!(calls[0].0, 0);
        assert_eq!(calls[1].0, 8);
        assert_eq!(calls[2].0, 48);
        let mut out2 = vec![0u8; 96];
        let mut n = 0;
        assert_eq!(sub_57e8b0(&p, &mut out2, false, |_, _, _| n += 1), 2);
        assert_eq!(n, 0);
    }

    #[test]
    fn sub_516730_toggles_and_probes_in_each_branch() {
        let mut m = NetMode::default();
        assert!(!sub_516730(&mut m, 1, 0, || panic!("no probe")));
        assert_eq!((m.flag_852ee0, m.flag_7c4d3c), (1, 1));
        assert!(!sub_516730(&mut m, 1, 0, || true));
        assert_eq!((m.flag_852ee0, m.flag_7c4d3c), (0, 0));

        let mut m = NetMode::default();
        assert!(!sub_516730(&mut m, 0, 0, || panic!("no probe")));
        assert_eq!(m.flag_8535ac, 1);
        m.flag_852ee0 = 1;
        assert!(sub_516730(&mut m, 0, 0, || true));
        assert_eq!(m.flag_8535ac, 0);
        assert!(!sub_516730(&mut m, 0, 0, || false));

        let mut m = NetMode {
            flag_852ee0: 1,
            ..Default::default()
        };
        assert!(!sub_516730(&mut m, 0, 1, || true));
        assert_eq!(m.flag_7c4d3c, 1);
        let mut m = NetMode::default();
        assert!(!sub_516730(&mut m, 0, 1, || true));
        assert_eq!(m.flag_8535ac, 1);
    }

    #[test]
    fn sub_5099c0_overwrites_only_the_second_word_of_each_entry() {
        let mut entries = [
            [0xAAAA_0001u32, 0, 0xCCCC_0001],
            [0xAAAA_0002, 0, 0xCCCC_0002],
            [0xAAAA_0003, 0, 0xCCCC_0003],
            [0xAAAA_0004, 0, 0xCCCC_0004],
        ];
        let mut prep = 0;
        let mut seen = Vec::new();
        let r = sub_5099c0(
            &mut entries,
            || prep += 1,
            |i, bytes| {
                let w0 = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                seen.push(w0);
                (i as f32) + 0.5
            },
        );
        assert_eq!(r, 3);
        assert_eq!(prep, 1);
        assert_eq!(
            seen,
            vec![0xAAAA_0001, 0xAAAA_0002, 0xAAAA_0003, 0xAAAA_0004]
        );
        for i in 0..4 {
            assert_eq!(entries[i][0], 0xAAAA_0001 + i as u32);
            assert_eq!(entries[i][1], ((i as f32) + 0.5).to_bits());
            assert_eq!(entries[i][2], 0xCCCC_0001 + i as u32);
        }
    }

    #[test]
    fn sub_559280_early_return_call_order_and_field_clearing() {
        let mut obj = StreamObj {
            field_12: 5,
            field_16: 0,
            field_164: 9,
            field_168: 7,
        };
        let calls = std::cell::RefCell::new(Vec::<char>::new());
        let r = sub_559280(
            &mut obj,
            |_| calls.borrow_mut().push('c'),
            |_| calls.borrow_mut().push('3'),
            |v| {
                calls.borrow_mut().push('2');
                (v as i32) + 1
            },
        );
        assert_eq!((r, calls.borrow().len()), (1, 0));
        assert_eq!(obj.field_164, 9);

        let mut obj = StreamObj {
            field_12: 5,
            field_16: 3,
            field_164: 9,
            field_168: 7,
        };
        let order = std::cell::RefCell::new(Vec::<char>::new());
        let r = sub_559280(
            &mut obj,
            |o| {
                order.borrow_mut().push('c');
                o.field_168 = 0;
            },
            |o| {
                order.borrow_mut().push('3');
                o.field_12 = 77;
            },
            |v| {
                order.borrow_mut().push('2');
                (v as i32) + 1
            },
        );
        assert_eq!(r, 78);
        assert_eq!(*order.borrow(), vec!['c', '3', '2']);
        assert_eq!(obj.field_164, 0);
        assert_eq!(obj.field_16, 0);
        let mut obj2 = StreamObj {
            field_12: 5,
            field_16: 3,
            field_164: 9,
            field_168: 0,
        };
        let order2 = std::cell::RefCell::new(Vec::<char>::new());
        let _ = sub_559280(
            &mut obj2,
            |_| order2.borrow_mut().push('c'),
            |_| order2.borrow_mut().push('3'),
            |_| {
                order2.borrow_mut().push('2');
                0
            },
        );
        assert_eq!(*order2.borrow(), vec!['3', '2']);
    }

    #[test]
    fn sub_559500_marks_closing_spins_until_cleared_and_closes_the_socket() {
        let mut st = NetCloseState {
            socket: 123,
            field_74: 0,
            field_75: 1,
        };
        let mut pumps = 0;
        let mut closed = Vec::new();
        let mut freed = 0;
        let r = sub_559500(
            &mut st,
            |s| {
                pumps += 1;
                if pumps == 2 {
                    s.field_75 = 0;
                }
            },
            |s| closed.push(s),
            || freed += 1,
        );
        assert_eq!(r, 1);
        assert_eq!(st.field_74, 1);
        assert_eq!(pumps, 2);
        assert_eq!(closed, vec![123]);
        assert_eq!(freed, 1);

        let mut st2 = NetCloseState {
            socket: -1,
            field_74: 0,
            field_75: 0,
        };
        let mut pumps = 0;
        let mut freed = 0;
        assert_eq!(
            sub_559500(
                &mut st2,
                |_| pumps += 1,
                |_| panic!("must not close"),
                || freed += 1
            ),
            1
        );
        assert_eq!((pumps, freed, st2.field_74), (0, 1, 0));
    }

    #[test]
    fn sub_52cd80_stores_the_handle_and_calls_exactly_one_callback() {
        let mut f = 0u32;
        let order = std::cell::RefCell::new(Vec::<char>::new());
        let h = sub_52cd80(
            &mut f,
            || order.borrow_mut().push('i'),
            |_| 42,
            |v| order.borrow_mut().push(if v == 42 { 's' } else { '?' }),
            || order.borrow_mut().push('f'),
        );
        assert_eq!((h, f), (42, 42));
        assert_eq!(*order.borrow(), vec!['i', 's']);
        let mut f = 9;
        let order = std::cell::RefCell::new(Vec::<char>::new());
        assert_eq!(
            sub_52cd80(
                &mut f,
                || {},
                |_| 0,
                |_| order.borrow_mut().push('s'),
                || order.borrow_mut().push('f')
            ),
            0
        );
        assert_eq!((f, order.borrow().clone()), (0, vec!['f']));
    }

    #[test]
    fn sub_53b330_draws_the_bar_and_segment_count_by_health_threshold() {
        let collect = |a4: i32| {
            let mut calls = Vec::new();
            sub_53b330(10, 20, 0x11223344, a4, |x0, y0, y1, x1, c| {
                calls.push([x0, y0, y1, x1, c]);
            });
            calls
        };
        let c0 = collect(0);
        assert_eq!(c0.len(), 1);
        assert_eq!(c0[0], [10, 20, 29, 41, 0x11223344]);
        let mut c = collect(1);
        assert_eq!(c.len(), 6);
        assert_eq!(c[1], [11, 21, 28, 16, -16_739_840]);
        assert_eq!(c[5], [35, 21, 28, 40, -16_739_840]);
        assert_eq!(collect(125).len(), 6);
        c = collect(126);
        assert_eq!(c.len(), 5);
        assert_eq!(c[1][4], -16_739_840);
        c = collect(250);
        assert_eq!(c.len(), 5);
        c = collect(251);
        assert_eq!(c.len(), 4);
        assert_eq!(c[1][4], -7_171_584);
        c = collect(375);
        assert_eq!(c.len(), 4);
        c = collect(376);
        assert_eq!(c.len(), 3);
        c = collect(500);
        assert_eq!(c.len(), 3);
        assert_eq!(c[1][4], -7_208_960);
        c = collect(501);
        assert_eq!(c.len(), 2);
        assert_eq!(c[1][4], -7_208_960);
        let c = collect(-1);
        assert_eq!(c.len(), 6);
        assert_eq!(c[1][4], -16_739_840);
    }

    #[test]
    fn sub_551320_maps_blit_flags_and_fills_both_rectangles() {
        let run = |a11: u8, prep: &mut i32| {
            let mut got: Option<BlitPlan> = None;
            let r = sub_551320(
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                a11,
                || {
                    *prep += 1;
                    0x1234
                },
                |p| {
                    got = Some(*p);
                    true
                },
            );
            (r, got.unwrap())
        };
        let mut prep = 0;
        let (r, p) = run(0, &mut prep);
        assert!(r);
        assert_eq!(prep, 0);
        assert_eq!(p.dest, [1, 3, 3, 7]);
        assert_eq!(p.src, [5, 6, 12, 14]);
        assert_eq!(p.flags, 0x0100_0000);
        assert_eq!(p.param, None);

        let mut prep = 0;
        let (_, p) = run(1, &mut prep);
        assert_eq!(prep, 1);
        assert_eq!(p.flags, 0x0100_0800);
        assert_eq!(p.param, Some([100, 0x1234]));
        let (_, p) = run(2, &mut prep);
        assert_eq!(p.flags, 0x0100_0800);
        let (_, p) = run(3, &mut prep);
        assert_eq!(p.flags, 0x0100_0800);
        let (_, p) = run(4, &mut prep);
        assert_eq!(p.flags, 0x0100_0800);
        let (_, p) = run(12, &mut prep);
        assert_eq!(p.flags, 0x0100_0800);
        let (_, p) = run(0x10 | 8, &mut prep);
        assert_eq!(p.flags, 0x0180_0800);
        assert_eq!(p.param, Some([100, 0x1234]));
        let (_, p) = run(0x10, &mut prep);
        assert_eq!(p.flags, 0x0180_0000);
        assert_eq!(p.param, None);
    }

    #[test]
    fn sub_557f00_validates_the_header_and_reports_matching_blocks() {
        let mut header = [0u8; 16];
        header[12] = 0x04;
        header[13] = 0x52;
        let mut packet = vec![0u8; 4 + 64 * 2 + 64];
        packet[0] = 0;
        packet[1] = 2;
        let mut mac = [b'A'; 48];
        let base = 66usize;
        let text_base = 68usize;
        packet[base] = 0x08;
        packet[base + 1] = 0xBE;
        packet[text_base..text_base + 48].copy_from_slice(&mac);
        packet[text_base + 48] = 0;
        let mut hits = Vec::new();
        assert!(sub_557f00(&mac, &header, 2 + 128, &packet, |n| hits.push(n)));
        assert_eq!(hits, vec![49]);
        mac[0] = b'B';
        let mut hits = Vec::new();
        assert!(sub_557f00(&mac, &header, 2 + 128, &packet, |n| hits.push(n)));
        assert!(hits.is_empty());
        let mut bad_header = header;
        bad_header[12] = 0;
        assert!(!sub_557f00(
            &[b'A'; 48],
            &bad_header,
            2 + 128,
            &packet,
            |_| panic!("no callback")
        ));
        packet[1] = 3;
        assert!(!sub_557f00(
            &[b'A'; 48],
            &header,
            2 + 128,
            &packet,
            |_| panic!("no callback")
        ));
        packet[1] = 2;
        assert!(sub_557f00(&[b'A'; 48], &header, 2, &packet, |_| panic!(
            "no blocks"
        )));
    }

    #[test]
    fn sub_549a10_covers_disabled_null_probe_and_write_paths() {
        let mut calls = std::cell::RefCell::new(Vec::<u32>::new());
        let r = sub_549a10(
            false,
            || panic!("must not probe"),
            0x5A,
            |_, _| panic!("no write"),
            |_| panic!("no read"),
            |_| panic!("no finish"),
        );
        assert_eq!(r, -10);
        let r = sub_549a10(
            true,
            || None,
            0x5A,
            |_, _| panic!("no write"),
            |_| panic!("no read"),
            |_| panic!("no finish"),
        );
        assert_eq!(r, -8);
        let r = sub_549a10(
            true,
            || Some(0x1000),
            0x5A,
            |p, v| calls.borrow_mut().push(p | v as u32),
            |p| p + 8,
            |v| calls.borrow_mut().push(v),
        );
        assert_eq!(r, 0);
        assert_eq!(*calls.borrow(), vec![0x1000 | 0x5A, 0x1008]);
    }

    #[test]
    fn sub_5602c0_and_sub_5602f0_share_lookup_release_format_flow() {
        let order = std::cell::RefCell::new(Vec::<char>::new());
        let r = sub_5602c0(
            "name",
            7,
            3,
            |s| {
                order.borrow_mut().push('l');
                assert_eq!(s, "name");
                Some(0x55)
            },
            |v| {
                order.borrow_mut().push('r');
                assert_eq!(v, 0x55);
            },
            |dl, a2| {
                order.borrow_mut().push('f');
                dl as i32 + a2
            },
        );
        assert_eq!(r, 10);
        assert_eq!(*order.borrow(), vec!['l', 'r', 'f']);
        let r = sub_5602f0(
            "name",
            7,
            3,
            |_| None,
            |_| panic!("no release"),
            |_, _| panic!("no format"),
        );
        assert_eq!(r, 0);
        let r = sub_5602f0("name", 9, 1, |_| Some(1), |_| {}, |dl, a2| a2 - dl as i32);
        assert_eq!(r, 8);
    }

    #[test]
    fn sub_509220_releases_global_local_and_racer_references() {
        let mut a1 = RacerRefs {
            field_2584: 7,
            field_2588: 0,
        };
        let mut g = 33;
        let mut slots = [
            RacerRefs {
                field_2584: 7,
                field_2588: 0,
            },
            RacerRefs {
                field_2584: 9,
                field_2588: 0,
            },
            RacerRefs {
                field_2584: 7,
                field_2588: 0,
            },
        ];
        let mut released = Vec::new();
        let r = sub_509220(&mut a1, false, 1, &mut g, &mut slots, |v| released.push(v));
        assert_eq!(r, Ok(3));
        assert_eq!(released, vec![7]);
        assert_eq!(g, 33);
        assert_eq!(slots[0].field_2584, 0);
        assert_eq!(slots[1].field_2584, 9);
        assert_eq!(slots[2].field_2584, 0);

        let mut a1 = RacerRefs {
            field_2584: 0,
            field_2588: 5,
        };
        let mut g = 33;
        let mut slots = [RacerRefs::default()];
        let mut released = Vec::new();
        let r = sub_509220(&mut a1, true, 1, &mut g, &mut slots, |v| released.push(v));
        assert_eq!(r, Err(()));
        assert_eq!(released, vec![33, 5]);
        assert_eq!(g, 0);
        assert_eq!(a1.field_2588, 0);
        assert_eq!(a1.field_2584, 0);

        // global cleared but +2584 still cleared on the table even without release
        let mut a1 = RacerRefs {
            field_2584: 0,
            field_2588: 0,
        };
        let mut g = 0;
        let mut released = Vec::new();
        let r = sub_509220(&mut a1, true, 0, &mut g, &mut slots, |v| released.push(v));
        assert_eq!(r, Err(()));
        assert!(released.is_empty());
    }

    #[test]
    fn sub_553880_copies_count_times_thirty_two_bytes_and_delegates() {
        let data: Vec<u8> = (0..80u8).collect();
        let mut got = Vec::new();
        let r = sub_553880(Some((&data, 2)), |b| {
            got = b.to_vec();
            77
        });
        assert_eq!(r, 77);
        assert_eq!(got, data[..64].to_vec());
        let r = sub_553880(None, |_| panic!("must not delegate"));
        assert_eq!(r, 0);
        let r = sub_553880(Some((&data, 0)), |b| {
            assert!(b.is_empty());
            1
        });
        assert_eq!(r, 1);
    }

    #[test]
    fn sub_55d8d0_locks_only_active_slots_and_returns_the_looked_up_field() {
        let mut order = std::cell::RefCell::new(Vec::<char>::new());
        let r = sub_55d8d0(
            5 | (2 << 5),
            true,
            || {
                order.borrow_mut().push('a');
                0x77
            },
            |t| {
                order.borrow_mut().push('r');
                assert_eq!(t, 0x77);
            },
            |k| {
                order.borrow_mut().push('l');
                assert_eq!(k, 5 | (2 << 5));
                Some(0x1133)
            },
        );
        assert_eq!(r, 0x1133);
        assert_eq!(*order.borrow(), vec!['a', 'l', 'r']);
        let mut order = std::cell::RefCell::new(Vec::<char>::new());
        let r = sub_55d8d0(
            9,
            false,
            || panic!("no acquire"),
            |_| panic!("no release"),
            |_| {
                order.borrow_mut().push('l');
                None
            },
        );
        assert_eq!(r, 0);
        assert_eq!(*order.borrow(), vec!['l']);
    }
}
