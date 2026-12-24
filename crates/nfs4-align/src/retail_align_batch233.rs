//! Retail 4.50 alignment batch 233.
//!
//! Bodies come from the Hex-Rays exports in `re/decompiled/all/` (index
//! `re/decompiled/index.json`).  Every function is an `untouched`, non-library,
//! non-thunk, `decompiled_ok` row of `docs/data/function_inventory.json`, and
//! none of the names occurred in `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs`
//! or any pending ledger snippet when this batch was started.
//!
//! State that lived in the retail process globals is kept in plain structs or
//! caller-owned slices.  Win32 handles and COM vtables are replaced by small
//! deterministic state transitions and caller-supplied closures.  Numeric
//! constants in the codec tests were read from `build/rdc/pairfinal.full.bin`
//! (the range table is `pairfinal.full.bin.ranges.json`).

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// sub_5213D0 (0x005213D0) - insert one binding and compact the 128-entry ring
// ---------------------------------------------------------------------------

/// One player's binding ring.  The retail code uses three parallel arrays:
/// `dword_8574D4` (count), `byte_8554D0` (128 dwords), `dword_8564D0` (128
/// occupancy flags).
#[derive(Clone, Debug)]
pub struct Retail5213d0Rings {
    pub counts: [i32; 8],
    pub slots: [[i32; 128]; 8],
    pub occupied: [[u8; 128]; 8],
    /// `dword_8574FC`, a reserve added to `counts[0]` by the caller's test.
    pub reserve: i32,
}

impl Default for Retail5213d0Rings {
    fn default() -> Self {
        Self {
            counts: [0; 8],
            slots: [[0; 128]; 8],
            occupied: [[0; 128]; 8],
            reserve: 0,
        }
    }
}

/// Original: `sub_5213D0` @ `0x005213D0`.
///
/// `blocked` is the return value of the (separately ported) gate at
/// `sub_5218E0`: a nonzero value is returned unchanged.  Otherwise an
/// occupied tail slot returns its flag.  When `counts[0] + reserve` is smaller
/// than this player's count the retail code first drops the last slot (the
/// counter is decremented and the final slot overwritten later).  The new
/// value is then stored at `count & 0x7F`, the occupancy flag set and the
/// count incremented.  The return value is 1 after a successful insert, i.e.
/// the player index in the original (player `a1` is returned as `a1`).
pub fn sub_5213d0(rings: &mut Retail5213d0Rings, player: usize, value: i32, blocked: i32) -> i32 {
    if blocked != 0 {
        return blocked;
    }
    let mut tail = (rings.counts[player] & 0x7F) as usize;
    let existing = rings.occupied[player][tail];
    if existing != 0 {
        return existing as i32;
    }
    if rings.reserve + rings.counts[0] < rings.counts[player] {
        rings.counts[player] -= 1;
        let first = rings.counts[0].max(0) as usize;
        let last = rings.counts[player].max(0) as usize;
        let mut i = first;
        while i < last {
            let src = (i + 1) & 0x7F;
            rings.slots[player][i & 0x7F] = rings.slots[player][src];
            i += 1;
        }
        tail = (rings.counts[player] & 0x7F) as usize;
    }
    rings.slots[player][tail] = value;
    rings.occupied[player][tail] = 1;
    rings.counts[player] += 1;
    player as i32
}

// ---------------------------------------------------------------------------
// sub_52D7B0 (0x0052D7B0) - validate and store one audio stream filter row
// ---------------------------------------------------------------------------

/// A row of the retail stream filter table (12 bytes in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail52d7b0Entry {
    pub tag_hi: u32,
    pub tag_lo: u32,
    pub value: i32,
}

/// The caller-visible part of the table queried through `sub_52C700`.
#[derive(Clone, Debug, Default)]
pub struct Retail52d7b0Stream {
    pub entries: Vec<Retail52d7b0Entry>,
    pub max_index: i32,
    pub max_value: i32,
    pub busy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retail52d7b0Error {
    LookupFailed,
    IndexOutOfRange,
    TrailingRowNonZero,
    ValueOutOfRange,
    Busy,
}

/// Original: `sub_52D7B0` @ `0x0052D7B0`.
///
/// `index` is one-based (`1..=max_index`); `tag_hi`/`tag_lo` are the two
/// dwords of `v6` (`__PAIR64__(a3, a4)`); `value` is `a5`.  The last row may
/// only be written with an all-zero tag and is normally the trailing
/// terminator.  `value` may be `1..=max_value` or the unsigned near-`-1`
/// values `0xFFFFFFFE`/`0xFFFFFFFF`; zero is rejected.  A non-empty
/// `busy` slot rejects every write.  The original prints a message on each
/// failure, here the error variant identifies the same branch.
pub fn sub_52d7b0(
    stream: &mut Retail52d7b0Stream,
    index: i32,
    tag_hi: u32,
    tag_lo: u32,
    value: i32,
) -> Result<(), Retail52d7b0Error> {
    if index < 1 || index > stream.max_index {
        return Err(Retail52d7b0Error::IndexOutOfRange);
    }
    if index == stream.max_index && (tag_hi != 0 || tag_lo != 0) {
        return Err(Retail52d7b0Error::TrailingRowNonZero);
    }
    if !(value >= 1 || value as u32 >= 0xFFFF_FFFE) || value > stream.max_value {
        return Err(Retail52d7b0Error::ValueOutOfRange);
    }
    if stream.busy {
        return Err(Retail52d7b0Error::Busy);
    }
    let slot = &mut stream.entries[(index - 1) as usize];
    slot.tag_hi = tag_hi;
    slot.tag_lo = tag_lo;
    slot.value = value;
    Ok(())
}

// ---------------------------------------------------------------------------
// sub_561738 (0x00561738) - capped multibyte length of a wide string
// ---------------------------------------------------------------------------

/// Original: `sub_561738` @ `0x00561738`.
///
/// Walks a NUL-terminated UTF-16 string calling the C runtime `wctomb` (the
/// caller-supplied `encode` closure).  `-1` means "measure everything";
/// otherwise the loop stops as soon as the accumulated length exceeds `max`
/// and the result is clamped to `max`.  A failing conversion contributes
/// nothing (C's `wctomb` returns `-1`).
pub fn sub_561738<F: FnMut(u16) -> i32>(units: &[u16], max: i32, mut encode: F) -> i32 {
    let mut total: i32 = 0;
    if max == -1 {
        for &unit in units {
            if unit == 0 {
                break;
            }
            let n = encode(unit);
            if n != -1 {
                total += n;
            }
        }
        return total;
    }
    for &unit in units {
        if unit == 0 || total > max {
            break;
        }
        let n = encode(unit);
        if n != -1 {
            total += n;
        }
    }
    if total <= max {
        total
    } else {
        max
    }
}

// ---------------------------------------------------------------------------
// sub_564E04 (0x00564E04) - 32-slot stream group state machine
// ---------------------------------------------------------------------------

/// One 100-byte entry of `dword_9EF3B8`: signed handle at +0, a state byte at
/// +12 (0=idle, 1=active, 2=promoted), the temporal tag at +16 (the original
/// writes `dword_9EF378`), a primary flag at byte +54 and the group id at
/// byte +55.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail564e04Slot {
    pub handle: i32,
    pub state: u8,
    pub tag: i32,
    pub primary: bool,
    pub group: u8,
}

/// Original: `sub_564E04` @ `0x00564E04`.
///
/// A zero group only clears the slot.  For a non-zero group the body counts
/// active entries with the same group and non-negative handle.  A unique
/// match clears the slot and stamps `timestamp`.  Otherwise the last primary
/// entry drives the promotion rules: state 1 is promoted to state 2 when the
/// selected entry is the primary one; two matching entries with a state-2
/// primary clear both and return `100 * primary`.  All other paths clear the
/// selected slot and return the timestamp, as does an inconsistent state with
/// no primary (the original would dereference index -1 there; the guard keeps
/// the Rust port defined).
pub fn sub_564e04(slots: &mut [Retail564e04Slot; 32], index: usize, timestamp: i32) -> i32 {
    let group = slots[index].group;
    if group == 0 {
        slots[index].state = 0;
        slots[index].tag = timestamp;
        return timestamp;
    }
    let mut matches = 0i32;
    let mut primary: Option<usize> = None;
    for i in 0..32 {
        let slot = &slots[i];
        if slot.group == group && slot.handle >= 0 && slot.state != 0 {
            matches += 1;
            if slot.primary {
                primary = Some(i);
            }
        }
    }
    if matches == 1 {
        slots[index].state = 0;
        slots[index].tag = timestamp;
        return timestamp;
    }
    if let Some(k) = primary {
        let primary_state = slots[k].state;
        if primary_state == 2 && index != k && matches == 2 {
            slots[index].state = 0;
            slots[index].tag = timestamp;
            slots[k].state = 0;
            slots[k].tag = timestamp;
            return 100 * k as i32;
        }
        if primary_state == 1 && index == k {
            slots[k].state = 2;
            return 100 * k as i32;
        }
        slots[index].state = 0;
        slots[index].tag = timestamp;
        return timestamp;
    }
    slots[index].state = 0;
    slots[index].tag = timestamp;
    timestamp
}

// ---------------------------------------------------------------------------
// sub_5660D8 / sub_5661F0 (0x005660D8 / 0x005661F0) - 12-byte event ring
// ---------------------------------------------------------------------------

/// One 12-byte queue record.  `zero` is compared against a range by
/// `sub_5661F0`; `amount` is accumulated in the ring's running sum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5660Entry {
    pub zero: i32,
    pub amount: i32,
    pub extra: i32,
}

/// The 3-dword-header + 12-byte-entry ring used by the stream scheduler.
/// Offsets from the original: +8 capacity, +10 read start, +14 count,
/// +16 sum, +4 sequence, +40 entries.
#[derive(Clone, Debug, Default)]
pub struct Retail5660Queue {
    pub capacity: i32,
    pub start: i32,
    pub count: i32,
    pub sum: i32,
    pub sequence: i32,
    pub entries: Vec<Retail5660Entry>,
}

impl Retail5660Queue {
    pub fn new(capacity: usize, start: usize) -> Self {
        Self {
            capacity: capacity as i32,
            start: start as i32,
            count: 0,
            sum: 0,
            sequence: 0,
            entries: vec![Retail5660Entry::default(); capacity],
        }
    }
}

/// Original: `sub_5660D8` @ `0x005660D8`.
///
/// Rejects a full ring (`count >= capacity - 1`) with `-13`.  Otherwise the
/// tail slot is `(start + count) % capacity`; its three dwords become
/// `(sequence, source[+4], source[+12])`, then the count grows, the sum adds
/// `source[+4]` and the sequence is incremented.  The locking helpers only
/// guard the update and have no observable value, so the Rust port returns 0.
pub fn sub_5660d8(queue: &mut Retail5660Queue, source_amount: i32, source_extra: i32) -> i32 {
    if queue.capacity <= 0 {
        return -13;
    }
    if queue.count >= queue.capacity - 1 {
        return -13;
    }
    let mut index = queue.count + queue.start;
    if index >= queue.capacity {
        index -= queue.capacity;
    }
    let slot = &mut queue.entries[index as usize];
    slot.zero = queue.sequence;
    slot.amount = source_amount;
    slot.extra = source_extra;
    queue.count += 1;
    queue.sum = queue.sum.wrapping_add(source_amount);
    queue.sequence += 1;
    0
}

/// Original: `sub_5661F0` @ `0x005661F0`.
///
/// Compacts the ring in place.  Each of the original `count` records is read
/// from the read cursor; records whose `zero` field lies in `lo..=hi` are
/// removed (count decremented, `amount` subtracted from the sum, and the
/// optional original callback invoked with the current write cursor).
/// Remaining records are copied to the write cursor, which is the old start
/// on entry and also wraps at capacity.  Returns 0 like the original.
pub fn sub_5661f0<F: FnMut(usize)>(
    queue: &mut Retail5660Queue,
    lo: i32,
    hi: i32,
    mut on_removed: F,
) -> i32 {
    if queue.capacity <= 0 {
        return 0;
    }
    let capacity = queue.capacity as usize;
    let mut write = queue.start.rem_euclid(queue.capacity) as usize;
    let mut read = write;
    let original_count = queue.count.max(0);
    for _ in 0..original_count {
        let entry = queue.entries[read];
        if entry.zero < lo || entry.zero > hi {
            queue.entries[write] = entry;
            write += 1;
            if write >= capacity {
                write = 0;
            }
        } else {
            queue.count -= 1;
            queue.sum = queue.sum.wrapping_sub(entry.amount);
            on_removed(write);
        }
        read += 1;
        if read >= capacity {
            read = 0;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// sub_566EE0 (0x00566EE0) - find and claim the first free 32-byte channel slot
// ---------------------------------------------------------------------------

/// Original: `sub_566EE0` @ `0x00566EE0`.
///
/// Scans at most `used.len()` entries of `dword_5C6244`, where the first byte
/// of every 32-byte record is the in-use flag.  The first zero flag is set to
/// 1 and its index returned; when all records are busy the count is returned
/// (the original returns `v1 == dword_5C6240` and the caller compares it
/// against the count).  The lock around the scan is irrelevant to the value.
pub fn sub_566ee0(used: &mut [u8]) -> usize {
    for (index, flag) in used.iter_mut().enumerate() {
        if *flag == 0 {
            *flag = 1;
            return index;
        }
    }
    used.len()
}

// ---------------------------------------------------------------------------
// sub_56AA90 (0x0056AA90) - shrink/current clip rectangle update
// ---------------------------------------------------------------------------

/// Original: `sub_56AA90` @ `0x0056AA90`.
///
/// `rect` is the 12-dword retail rectangle/clip object (minus the leading
/// vtable-like fields that the body never reads):
/// `[0] unused, [1] x, [2] y, [3] min_x, [4] min_y, [5] clipped_x,
/// [6] clipped_y, [7] unused, [8] limit, [9] unused, [10] clip, [11] handle`.
///
/// `limit` (`a3`) is always stored at `[8]`.  When `new_clip` differs from
/// `[10]` and an old handle exists the original releases it; then it stores
/// `new_clip` and rebuilds the handle via `rebuild(y, new_clip)` (the old
/// replacement for `sub_56AE10`).  Next the min bounds shrink to the current
/// x/y, the clipped x is clamped into `[min_x, x]` (preferring `x` when it is
/// below/equal the minimum), and clipped y into `[min_y, y]`.  The return
/// value is the *old* clipped y, exactly like the original's `result`.
pub fn sub_56aa90<F: FnMut(i32, i32) -> i32>(
    rect: &mut [i32; 12],
    new_clip: i32,
    new_limit: i32,
    mut rebuild: F,
) -> i32 {
    rect[8] = new_limit;
    if new_clip != rect[10] {
        rect[10] = new_clip;
        rect[11] = rebuild(rect[2], new_clip);
    }
    if rect[1] < rect[3] {
        rect[3] = rect[1];
    }
    if rect[2] < rect[4] {
        rect[4] = rect[2];
    }
    let x = rect[1];
    if rect[5] <= x {
        if rect[5] < rect[3] {
            rect[5] = rect[3];
        }
    } else {
        rect[5] = x;
    }
    let y = rect[2];
    let old = rect[6];
    if old > y {
        rect[6] = y;
    } else if old < rect[4] {
        rect[6] = rect[4];
    }
    old
}

// ---------------------------------------------------------------------------
// sub_56CBF0 (0x0056CBF0) - build the 16-entry ARGB gradient table
// ---------------------------------------------------------------------------

fn mix_argb_weighted(a: u32, b: u32, weight_a: i32, weight_b: i32) -> u32 {
    let total = weight_a + weight_b;
    let channel = |shift: u32| -> u32 {
        let av = ((a >> shift) & 0xFF) as i32;
        let bv = ((b >> shift) & 0xFF) as i32;
        let mut value = (weight_a * av + weight_b * bv) / total;
        if value > 255 {
            value = 255;
        } else if value < 0 {
            value = 0;
        }
        value as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// Original: `sub_56CBF0` @ `0x0056CBF0`.
///
/// Fills `a1[0..16]` from the three ARGB colours `a3` (edge A), `a2` (edge B)
/// and `a4` (middle, only used when its alpha byte is nonzero; else zero).
/// `sub_56CA50(a, wa, wb, b)` is implemented as byte-wise weighted averaging
/// and truncating division.  The table stores the endpoints plus the three
/// and four-part mixes, `[14]`/`[15]` are cleared.  Returns `a1[13]` as the
/// original does.
pub fn sub_56cbf0(a2: u32, a3: u32, a4: u32) -> [u32; 16] {
    let middle = if (a4 & 0xFF00_0000) != 0 { a4 } else { 0 };
    let mut out = [0u32; 16];
    out[0] = middle;
    out[1] = a3;
    out[2] = mix_argb_weighted(a3, middle, 3, 1);
    out[3] = mix_argb_weighted(a3, middle, 2, 2);
    out[4] = mix_argb_weighted(a3, middle, 1, 3);
    out[5] = mix_argb_weighted(middle, a2, 4, 1);
    out[6] = mix_argb_weighted(middle, a2, 3, 2);
    out[7] = mix_argb_weighted(middle, a2, 2, 3);
    out[8] = mix_argb_weighted(middle, a2, 1, 4);
    out[9] = a2;
    out[10] = mix_argb_weighted(a2, a3, 4, 1);
    out[11] = mix_argb_weighted(a2, a3, 3, 2);
    out[12] = mix_argb_weighted(a2, a3, 2, 3);
    out[13] = mix_argb_weighted(a2, a3, 1, 4);
    out[14] = 0;
    out[15] = 0;
    out
}

// ---------------------------------------------------------------------------
// Codec tables read from pairfinal.full.bin
// ---------------------------------------------------------------------------

/// `flt_5C7B40[0..4]` bits: `0x00000000 00000000 bf500000 bf5c0000`.
const CODEC_A: [f32; 4] = [0.0, 0.0, -0.8125, -0.859375];
/// `flt_5C7B30[0..4]` bits: `0x00000000 3f700000 3fe60000 3fc40000`.
const CODEC_B: [f32; 4] = [0.0, 0.9375, 1.796875, 1.53125];

/// `flt_A127B0` is 16 rows of 16 floats: row `r <= 12` holds
/// `tri(c) * 2^(12-r)` where `tri` is `0..7` then `-8..-1`; rows 13..15 are
/// zero.  The table is stored row-major with a 64-byte row stride.
fn codec_table(row: usize, column: usize) -> f32 {
    if row > 12 {
        return 0.0;
    }
    let tri = if column < 8 {
        column as i32
    } else {
        -(16 - column as i32)
    };
    let exponent = (127 + 12 - row as i32) as u32;
    (tri as f32) * f32::from_bits(exponent << 23)
}

// ---------------------------------------------------------------------------
// sub_565A90 (0x00565A90) - stereo lattice decoding, 28 input bytes per block
// ---------------------------------------------------------------------------

/// Mutable cursor/state of the `sub_565A90` decoder.  `remaining` is the
/// byte budget (`a1[0]`), `s1..s4` are the four f32 state words at
/// `dword_5C6220..dword_5C622C`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Retail565a90State {
    pub remaining: i32,
    pub s1: f32,
    pub s2: f32,
    pub s3: f32,
    pub s4: f32,
}

/// Original: `sub_565A90` @ `0x00565A90`.
///
/// Every 28-byte block starts with two selector bytes.  The first byte's
/// nibbles index `flt_5C7B40` / `flt_5C7B30`; the second byte's nibbles are
/// the two table rows.  Thirteen iterations consume two bytes each and emit
/// four f32 values: the two global f32 state words at `5C6220..2C` are
/// updated after every step (so the next product reads the rounded f32), and
/// the accumulation order is `state * coef + state * coef + table`.
///
/// Returns the number of f32 values written (52 per full block).  The
/// original treats `remaining` as a byte count and subtracts 28 per block.
pub fn sub_565a90(state: &mut Retail565a90State, input: &[u8], output: &mut [f32]) -> usize {
    let mut pos = 0usize;
    let mut written = 0usize;
    let (mut s1, mut s2, mut s3, mut s4) = (state.s1, state.s2, state.s3, state.s4);
    while state.remaining > 0 {
        state.remaining -= 28;
        let selector = input[pos];
        pos += 1;
        let hi = (selector >> 4) as usize;
        let lo = (selector & 0xF) as usize;
        let v5 = CODEC_A[lo];
        let v6 = CODEC_B[lo];
        let v7 = CODEC_A[hi];
        let v8 = CODEC_B[hi];
        let rows = input[pos];
        pos += 1;
        let row1 = (rows >> 4) as usize;
        let row2 = (rows & 0xF) as usize;
        for _ in 0..13 {
            let first = input[pos];
            let second = input[pos + 1];
            pos += 2;
            let v14 = (s1 as f64) * (v8 as f64)
                + (s2 as f64) * (v7 as f64)
                + codec_table(row1, (first >> 4) as usize) as f64;
            s2 = v14 as f32;
            output[written] = s2;
            written += 1;
            let v15 = (s3 as f64) * (v6 as f64)
                + (s4 as f64) * (v5 as f64)
                + codec_table(row2, (first & 0xF) as usize) as f64;
            s4 = v15 as f32;
            output[written] = s4;
            written += 1;
            let v16 = (s2 as f64) * (v8 as f64)
                + (s1 as f64) * (v7 as f64)
                + codec_table(row1, (second >> 4) as usize) as f64;
            s1 = v16 as f32;
            output[written] = s1;
            written += 1;
            let v17 = (s4 as f64) * (v6 as f64)
                + (s3 as f64) * (v5 as f64)
                + codec_table(row2, (second & 0xF) as usize) as f64;
            s3 = v17 as f32;
            output[written] = s3;
            written += 1;
        }
    }
    state.s1 = s1;
    state.s2 = s2;
    state.s3 = s3;
    state.s4 = s4;
    written
}

// ---------------------------------------------------------------------------
// sub_565C10 (0x00565C10) - 14-tap float decoder, 15 input bytes per block
// ---------------------------------------------------------------------------

/// Mutable cursor/state of `sub_565C10`: the byte budget (`a1[0]`) and the two
/// f32 words at `dword_5C6230` (`odd`) and `dword_5C6234` (`even`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Retail565c10State {
    pub remaining: i32,
    pub odd: f32,
    pub even: f32,
}

/// Original: `sub_565C10` @ `0x00565C10`.
///
/// A block is 15 bytes: one selector byte followed by 14 samples.  The
/// selector's high nibble indexes the coefficient tables and its low nibble
/// selects the table row (`row << 6` byte offset).  Fourteen iterations emit
/// two f32 values each.  Inside one block the running even/odd values stay in
/// x87 doubles; only the final pair is stored back to the two f32 states at
/// the end of the block.  The expression order
/// `(even_prev * c4 + odd_prev * c5 + table)` is kept explicitly.
pub fn sub_565c10(state: &mut Retail565c10State, input: &[u8], output: &mut [f32]) -> usize {
    let mut pos = 0usize;
    let mut written = 0usize;
    while state.remaining > 0 {
        state.remaining -= 28;
        let selector = input[pos];
        pos += 1;
        let hi = (selector >> 4) as usize;
        let c4 = CODEC_A[hi];
        let c5 = CODEC_B[hi];
        let row = (selector & 0xF) as usize;
        let mut v9 = (state.even as f64) * (c4 as f64);
        let mut v10 = state.odd as f64;
        let mut v11 = state.odd as f64;
        let mut v15 = 0.0f64;
        for i in 0..14 {
            let sample = input[pos + i];
            let v12 = v10 * (c4 as f64);
            let v13 = v9 + v11 * (c5 as f64) + codec_table(row, (sample >> 4) as usize) as f64;
            output[written] = v13 as f32;
            written += 1;
            v9 = v13 * (c4 as f64);
            v11 = v12 + v13 * (c5 as f64) + codec_table(row, (sample & 0xF) as usize) as f64;
            output[written] = v11 as f32;
            written += 1;
            v10 = v11;
            v15 = v13;
        }
        pos += 14;
        state.odd = v11 as f32;
        state.even = v15 as f32;
    }
    written
}

// ---------------------------------------------------------------------------
// sub_56EEE0, sub_56F03D, sub_56F147 (0x0056EEE0 / 0x0056F03D / 0x0056F147)
// - fixed-point 8-point IDCT stages
// ---------------------------------------------------------------------------

/// `flt_5C717C` bits `0x3f0a8bd4`, `flt_5C7180` bits `0x3fa73d75`,
/// `flt_5C7184` bits `0x3ec3ef15`, `flt_5C7188` bits `0x59c00000`.
const IDCT_C1: f32 = f32::from_bits(0x3f0a_8bd4);
const IDCT_C2: f32 = f32::from_bits(0x3fa7_3d75);
const IDCT_C3: f32 = f32::from_bits(0x3ec3_ef15);
/// `f32::from_bits(0x59c00000)` = 2^52 + 2^51, the x87 double-to-integer
/// rounding magic used by `LODWORD(__int64)` on the stored double.
const IDCT_MAGIC: f64 = 6755399441055744.0;
/// `dword_5C7178` in `pairfinal.full.bin` (sin(pi/4) in Q31).
const IDCT_SIN45_Q31: i64 = 0x5A82_799A;

fn idct8_pass(c: &[i32; 8]) -> [i32; 8] {
    let v1 = c[5];
    let v2 = c[3];
    let v3 = c[1];
    let v4 = c[7];
    let v5 = v1.wrapping_add(v2);
    let v6 = v3.wrapping_add(v4).wrapping_add(v5);
    let v7 = v3.wrapping_sub(v4) as f64;
    let v8 = v1.wrapping_sub(v2) as f64;
    let v9 = v8 * (IDCT_C1 as f64);
    let v10 = (v7 + v8) * (IDCT_C3 as f64);
    let v11 = c[2];
    let v12 = c[6];
    let sum3 = v3.wrapping_add(v4).wrapping_sub(v5) as i64;
    let product = sum3 * IDCT_SIN45_Q31;
    let v13 = ((((product as u64) >> 32) as u32) as i32).wrapping_mul(2);
    let d70 = v7 * (IDCT_C2 as f64) - v10 + IDCT_MAGIC;
    let d68 = v9 + v10 + IDCT_MAGIC;
    let l70 = d70.to_bits() as u32 as i32;
    let l68 = d68.to_bits() as u32 as i32;
    let v14 = v6.wrapping_add(l70);
    let h68 = v13.wrapping_add(l68);
    let l70b = l70.wrapping_add(v13);
    let v15 = c[0];
    let v16 = c[4];
    let v17 = v11.wrapping_add(v12);
    let v18 = v11.wrapping_sub(v12);
    let v19 = v15.wrapping_add(v16);
    let v20 = v15.wrapping_sub(v16);
    let product2 = (v18 as i64) * IDCT_SIN45_Q31;
    let v21 = ((((product2 as u64) >> 32) as u32) as i32).wrapping_mul(2);
    let v23 = v21.wrapping_add(v17);
    let v24 = v20.wrapping_add(v21);
    let v25 = v20.wrapping_sub(v21);
    let v26 = v19.wrapping_add(v23);
    let v27 = v19.wrapping_sub(v23);
    let v28 = v25.wrapping_add(h68);
    let v29 = v25.wrapping_sub(h68);
    let v30 = l68;
    let v31 = l70b;
    let v34 = v14;
    [
        v26.wrapping_add(v34),
        v24.wrapping_add(v31),
        v28,
        v27.wrapping_add(v30),
        v27.wrapping_sub(v30),
        v29,
        v24.wrapping_sub(v31),
        v26.wrapping_sub(v34),
    ]
}

/// Original: `sub_56EEE0` @ `0x0056EEE0`.
///
/// Runs the eight-point pass on one column of coefficients and writes the
/// eight results with a 9-dword stride (`*out`, `out[9]`, ... `out[63]`),
/// avoiding the nine-dword scratch gap.  The zero-input fast path stores
/// `a1[0]` at the same eight positions.  Returns `result[6]` like the
/// original's final `result`.
pub fn sub_56eee0(coeffs: &[i32; 8], output: &mut [i32]) -> i32 {
    if coeffs.iter().all(|&v| v == 0) {
        let zero = 0;
        for index in 0..8 {
            output[index * 9] = zero;
        }
        return 0;
    }
    let result = idct8_pass(coeffs);
    for index in 0..8 {
        output[index * 9] = result[index];
    }
    result[6]
}

/// Original: `sub_56F03D` @ `0x0056F03D`.
///
/// Same eight-point pass, but the eight results are stored contiguously at
/// `output[0..8]`.  The returned value is `result[6]`.
pub fn sub_56f03d(coeffs: &[i32; 8], output: &mut [i32]) -> i32 {
    if coeffs.iter().all(|&v| v == 0) {
        for value in output.iter_mut().take(8) {
            *value = 0;
        }
        return 0;
    }
    let result = idct8_pass(coeffs);
    output[..8].copy_from_slice(&result);
    result[6]
}

/// Original: `sub_56F147` @ `0x0056F147`.
///
/// Two-stage 8x8 IDCT.  The first stage runs `sub_56EEE0` on each input row
/// and places the result into the transposed scratch matrix (nine-dword row
/// stride), then the second stage runs `sub_56F03D` on each scratch row and
/// writes `8` dwords at `output[row * row_stride]`.  In the original the
/// output pointer advances by `dword_5C7160 = 4 * a2` bytes, i.e. `a2` dwords.
pub fn sub_56f147(input: &[[i32; 8]; 8], output: &mut [i32], row_stride: usize) -> i32 {
    let mut scratch = [0i32; 72];
    for row in 0..8 {
        let coeffs = input[row];
        sub_56eee0(&coeffs, &mut scratch[row..]);
    }
    let mut result = 0;
    for row in 0..8 {
        let mut coeffs = [0i32; 8];
        coeffs.copy_from_slice(&scratch[row * 9..row * 9 + 8]);
        result = sub_56f03d(&coeffs, &mut output[row * row_stride..]);
    }
    result
}

// ---------------------------------------------------------------------------
// sub_56D8C0 (0x0056D8C0) - 16-entry RGBA palette ramp
// ---------------------------------------------------------------------------

/// Original: `sub_56D8C0` @ `0x0056D8C0`.
///
/// `seed` is the dword returned by `sub_57CDE0` (caller-supplied).  Its low
/// three bytes are the per-entry increments for red, green and blue.  The
/// 64-byte output has 16 RGBA entries: channel values are `accumulator / 15`
/// where alpha always accumulates 255 per entry and each colour accumulates
/// its byte.  When `low_palette` (retail `byte_5C448C <= 8`) is set the
/// finished bytes are passed to the `remap` closure standing in for
/// `sub_56D6E0(output, dword_5C712C + 64)` and its value is returned;
/// otherwise the original returns `output + 64` (modelled as 0).
pub fn sub_56d8c0<R: FnOnce(&[u8; 64]) -> i32>(seed: u32, low_palette: bool, remap: R) -> i32 {
    let increments = [seed & 0xFF, (seed >> 8) & 0xFF, (seed >> 16) & 0xFF, 255];
    let mut out = [0u8; 64];
    let mut accumulators = [0u32; 4];
    for entry in 0..16 {
        out[entry * 4] = (accumulators[0] / 15) as u8;
        out[entry * 4 + 1] = (accumulators[1] / 15) as u8;
        out[entry * 4 + 2] = (accumulators[2] / 15) as u8;
        out[entry * 4 + 3] = (accumulators[3] / 15) as u8;
        for channel in 0..4 {
            accumulators[channel] += increments[channel];
        }
    }
    if low_palette {
        remap(&out)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_576250 (0x00576250) - wrap-around write into the 512-byte serial buffer
// ---------------------------------------------------------------------------

/// Serial port slot for the ring writer.  Offsets from `dword_A11EB0[a1]`:
/// +12 index (next write position), +16 maximum accepted request, +44 the
/// 512-byte buffer.  The original validity helper `sub_5759B0` is the `valid`
/// parameter and the critical section has no observable value.
#[derive(Clone, Debug)]
pub struct Retail576250Slot {
    pub index: i32,
    pub max_write: i32,
    pub buffer: [u8; 512],
}

impl Default for Retail576250Slot {
    fn default() -> Self {
        Self {
            index: 0,
            max_write: 0,
            buffer: [0; 512],
        }
    }
}

/// Original: `sub_576250` @ `0x00576250`.
///
/// The requested count is clamped to `max_write`.  Bytes are copied into
/// `buffer[index..]`; when `index + count > 512` the overflow is written at
/// the start of the buffer.  Returns the number of bytes accepted (the sum of
/// the two chunks).  An invalid slot returns 0, matching the skipped `if`.
pub fn sub_576250(slot: &mut Retail576250Slot, bytes: &[u8], requested: u32, valid: bool) -> usize {
    if !valid {
        return 0;
    }
    let mut count = requested as i32;
    if count > slot.max_write {
        count = slot.max_write;
    }
    if count <= 0 {
        return 0;
    }
    let count = (count as usize).min(bytes.len());
    let index = slot.index.rem_euclid(512) as usize;
    let first = (512 - index).min(count);
    slot.buffer[index..index + first].copy_from_slice(&bytes[..first]);
    let second = count - first;
    if second > 0 {
        slot.buffer[..second].copy_from_slice(&bytes[first..first + second]);
    }
    first + second
}

// ---------------------------------------------------------------------------
// sub_566428 (0x00566428) - audio format chunk parser
// ---------------------------------------------------------------------------

/// The two-word format description written at `a2`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail566428Format {
    pub rate: u16,
    pub flags: u16,
}

/// The auxiliary block written through `a3`/`a4`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail566428Config {
    pub out_tag: i32,
    pub dword0: i32,
    pub byte6: u8,
    pub byte9: u8,
    pub byte10: u8,
    pub byte11: u8,
}

/// Original: `sub_566428` @ `0x00566428`.
///
/// Starts from rate 22050 and flags `(initial_flags & 0xFFFC) | 1`, then
/// consumes the `(opcode, value)` record stream produced by `sub_5799D0`.
/// The opcodes update the rate (`132`), low two flag bits (`130`), the
/// auxiliary fields (`145`, `19`, `10`, `5`, `6`) and the two remembered
/// values `v15` (initial 16) and `v5` (initial 0; opcodes `129` and `131`).
/// After the stream, a nonzero `v5` maps 5/7/9 onto flag patterns 0x18,
/// 0x0C and 0x10; otherwise `v15==16` clears the low bits and `v15==8` sets
/// bit 3.  Returns the original zero result together with both structures.
pub fn sub_566428(
    events: &[(i32, i32)],
    initial_flags: u16,
) -> (Retail566428Format, Retail566428Config) {
    let mut format = Retail566428Format {
        rate: 22050,
        flags: (initial_flags & 0xFFFC) | 1,
    };
    let mut config = Retail566428Config::default();
    let mut v15 = 16i32;
    let mut v5 = 0i32;
    for &(opcode, value) in events {
        match opcode {
            129 => v15 = value,
            131 => v5 = value,
            145 => config.byte11 = value as u8,
            130 => format.flags = (format.flags & 0xFFFC) | (value as u16 & 3),
            132 => format.rate = value as u16,
            133 => config.out_tag = value,
            19 => config.byte9 = value as u8,
            10 => config.byte10 = value as u8,
            5 => config.dword0 = value,
            6 => config.byte6 = value as u8,
            _ => {}
        }
    }
    if v5 != 0 {
        match v5 {
            5 => format.flags = (format.flags & 3) | 0x18,
            7 => format.flags = (format.flags & 3) | 0x0C,
            9 => format.flags = (format.flags & 3) | 0x10,
            _ => {}
        }
    } else if v15 == 16 {
        format.flags &= 3;
    } else if v15 == 8 {
        format.flags = (format.flags & 3) | 8;
    }
    (format, config)
}

// ---------------------------------------------------------------------------
// sub_570310 / sub_56E410 (0x00570310 / 0x0056E410) - pool draining / lookup
// ---------------------------------------------------------------------------

/// Original: `sub_570310` @ `0x00570310`.
///
/// Repeatedly removes the head returned by `sub_56E3A0` from `pool` and adds
/// it to `free` through `sub_56DF30` until the source is empty, then returns
/// 1.  The callback passed to `sub_56E3A0` (`sub_56FC80`) only computes the
/// matching node, which a `Vec::pop` models here.
pub fn sub_570310<T>(pool: &mut Vec<T>, free: &mut Vec<T>) -> i32 {
    while let Some(node) = pool.pop() {
        free.push(node);
    }
    1
}

/// Original: `sub_56E410` @ `0x0056E410`.
///
/// Looks up `index` in the non-empty list: index 0 is the head (`*(a1+8)`),
/// any other index calls `sub_56DDB0(head, index-1)`.  The result is
/// returned only when `sub_56DDD0(a1, node)` is nonzero (the `validate`
/// predicate); null/empty or a failed predicate returns `None`.  Locks are
/// irrelevant to the returned value.
pub fn sub_56e410<T: Clone, F: FnOnce(&T) -> bool>(
    list: &[T],
    index: usize,
    validate: F,
) -> Option<T> {
    let node = if index == 0 {
        list.first()
    } else {
        list.get(index - 1)
    };
    match node {
        Some(value) if validate(value) => Some(value.clone()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// sub_571B90 (0x00571B90) - finish an asynchronous media event
// ---------------------------------------------------------------------------

/// Original: `sub_571B90` @ `0x00571B90`.
///
/// `flag8` is the dword at `a1[7]+8`; a zero buffer or zero flag returns 0.
/// The flag is cleared, the reset hook (`sub_5706F0`) is called, then the
/// completion hook at `a1[3]+40` decides the branch.  On success `a42` is set
/// to 1 and every record in `0..count-1` (100-byte stride in the original)
/// receives `stamp` (`dword_5C5774`) at offset +128.  On failure flag8 stays
/// zero and the function returns 0 (the original writes zero again here).
pub fn sub_571b90<F: FnOnce() -> bool, R: FnOnce()>(
    flag8: &mut i32,
    count: i32,
    slot_stamps: &mut [i32],
    a42: &mut i32,
    stamp: i32,
    reset: R,
    finish: F,
) -> i32 {
    if *flag8 == 0 {
        return 0;
    }
    *flag8 = 0;
    reset();
    if finish() {
        *a42 = 1;
        let slots = (count - 1).max(0) as usize;
        for i in 0..slots.min(slot_stamps.len()) {
            slot_stamps[i] = stamp;
        }
        1
    } else {
        *flag8 = 0;
        0
    }
}

// ---------------------------------------------------------------------------
// sub_571C50 (0x00571C50) - close an asynchronous media event
// ---------------------------------------------------------------------------

/// Original: `sub_571C50` @ `0x00571C50`.
///
/// Without an active event (`a43 == 0`) it returns 1.  Otherwise the packet
/// header is stamped from `seq` (the original `dword_5C7638`, incremented)
/// and `a9..a13`.  If a buffer is attached and its `flag8` is zero, the reset
/// hook runs and every bit set in `mask80` dispatches one 24-byte record
/// (clearing that bit).  The buffer is then released.  Without a buffer the
/// 24-byte header itself is dispatched.  Finally `a43`/`a42` clear and 1 is
/// returned.  The hooks model the original vtable calls.
pub fn sub_571c50<R: FnMut(), E: FnMut(&[i32; 5])>(
    active: &mut i32,
    armed: &mut i32,
    seq: &mut i32,
    a9_13: &[i32; 5],
    buffer: &mut Option<(i32, i32, i32)>,
    mut reset: R,
    mut emit: E,
) -> i32 {
    if *active == 0 {
        return 1;
    }
    let header = *a9_13;
    *seq += 1;
    if let Some((flag8, mut mask80, count)) = buffer.take() {
        if flag8 == 0 {
            reset();
            let limit = count - 1;
            let mut bit = 0i32;
            while bit < limit {
                if mask80 != 0 && (mask80 & (1 << bit)) != 0 {
                    mask80 &= !(1 << bit);
                    emit(&header);
                }
                bit += 1;
            }
        }
    } else {
        emit(&header);
    }
    *active = 0;
    *armed = 0;
    1
}

// ---------------------------------------------------------------------------
// sub_571910 / sub_572180 (0x00571910 / 0x00572180) - event template dispatch
// ---------------------------------------------------------------------------

/// Original: `sub_571910` @ `0x00571910`.
///
/// The predicate around `setup` is the original two nested conditions:
/// a non-null setup while `state[43] != 0` returns false, a null setup while
/// `state[43] == 0` returns false, and a null setup with an active event
/// (or a non-null setup with no active event) runs the dispatch hook
/// (`sub_5708F0`).  The non-null/live case first copies the five setup dwords
/// into `state[9..14]`.  Afterwards 13 dwords (52 bytes) of the template's
/// `[7..20]` are copied to `output` and the function returns whether the
/// template's second dword is nonzero.
pub fn sub_571910<F: FnOnce(&mut [i32; 20], &mut [i32; 43])>(
    state: &mut [i32; 45],
    setup: Option<&[i32; 5]>,
    output: &mut [i32; 13],
    template: &mut [i32; 20],
    run: F,
) -> bool {
    if setup.is_some() || state[43] == 0 {
        if setup.is_none() || state[43] != 0 {
            return false;
        }
        if let Some(values) = setup {
            state[9..14].copy_from_slice(values);
        }
    }
    let mut scratch = [0i32; 43];
    run(template, &mut scratch);
    output.copy_from_slice(&template[7..20]);
    template[1] != 0
}

/// Original: `sub_572180` @ `0x00572180`.
///
/// Builds/dispatches a 20-dword template with `template[4] = state` (modelled
/// by storing the packet in `active` when it was empty).  If `armed44` is
/// zero the original invokes the vtable hook with `(0, 0)`, represented by
/// the `report` closure.  Returns true only for value 61 and writes
/// `value != 33` through `out`.
pub fn sub_572180<D: FnMut(&mut [i32; 20]), R: FnMut()>(
    active: &mut Option<[i32; 20]>,
    armed44: i32,
    mut template: [i32; 20],
    value: u8,
    out: &mut i32,
    mut dispatch: D,
    mut report: R,
) -> bool {
    let newly_attached = active.is_none();
    if newly_attached {
        *active = Some(template);
    }
    if let Some(packet) = active.as_mut() {
        packet[4] = if newly_attached { 0 } else { packet[4] };
        dispatch(packet);
        template = *packet;
    }
    let _ = template;
    if newly_attached {
        *active = None;
    }
    if armed44 == 0 {
        report();
    }
    *out = if value != 33 { 1 } else { 0 };
    value == 61
}

// ---------------------------------------------------------------------------
// sub_5715B0 (0x00575B0) - begin an asynchronous media event
// ---------------------------------------------------------------------------

/// Original: `sub_5715B0` @ `0x005715B0`.
///
/// The global reference count (`dword_5C7640`) gates the one-time init and
/// acquire hooks.  The ready hook's result is stored in `a4`; on success the
/// original calls the vtable +68 hook, sets `a41 = 1`, copies 16 bytes into
/// `a37`, copies the 51-byte `a3` name and the 19-byte `a4` string and returns
/// 250.  A zero ready result is returned unchanged.  All vtable calls are
/// caller-supplied closures.
pub fn sub_5715b0<I: FnMut() -> bool, A: FnMut(), Q: FnOnce() -> i32, N: FnMut()>(
    counter: &mut i32,
    state: &mut Retail5715b0State,
    a2: &[u8; 16],
    a3: &[u8],
    a4: &[u8],
    mut init: I,
    mut acquire: A,
    ready: Q,
    mut notify: N,
) -> i32 {
    *counter += 1;
    if *counter == 1 {
        if !init() {
            return 0;
        }
        acquire();
    }
    let result = ready();
    state.a4 = result;
    if result != 0 {
        notify();
        state.a41 = 1;
        state.a37 = *a2;
        state.name[..51.min(a3.len())].copy_from_slice(&a3[..51.min(a3.len())]);
        state.other[..19.min(a4.len())].copy_from_slice(&a4[..19.min(a4.len())]);
        return 250;
    }
    result
}

/// State of `sub_5715B0`: `a4` is the ready result, `a41` the armed flag,
/// `a37` the 16-byte header, `name` the 51-byte name and `other` the
/// 19-byte secondary string.
#[derive(Clone, Debug)]
pub struct Retail5715b0State {
    pub a4: i32,
    pub a41: i32,
    pub a37: [u8; 16],
    pub name: [u8; 51],
    pub other: [u8; 19],
}

impl Default for Retail5715b0State {
    fn default() -> Self {
        Self {
            a4: 0,
            a41: 0,
            a37: [0; 16],
            name: [0; 51],
            other: [0; 19],
        }
    }
}

// ---------------------------------------------------------------------------
// sub_575810 / sub_5759E0 / sub_575A50 / sub_575AC0 / sub_575DD0
// (0x00575810 / 0x005759E0 / 0x00575A50 / 0x00575AC0 / 0x00575DD0)
// ---------------------------------------------------------------------------

/// One entry of the 16-slot serial device table `dword_A11EB0`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Retail575810Device {
    pub flag_a: bool,
    pub handle_a: usize,
    pub flag_b: bool,
    pub handle_b: usize,
}

/// Original: `sub_575810` @ `0x00575810`.
///
/// Starts the wait list with `first` (`dword_5C79AC`) and then, for each of
/// the 16 devices, appends `handle_a` when `flag_a` (`v3[2]`) is set and
/// `handle_b` when `flag_b` (`v3[139]`) is set.  Passes the list to
/// `sub_546AA0`; the Rust port returns the assembled list.
pub fn sub_575810(first: usize, devices: &[Option<Retail575810Device>]) -> Vec<usize> {
    let mut handles = vec![first];
    for device in devices.iter().take(16).flatten() {
        if device.flag_a {
            handles.push(device.handle_a);
        }
        if device.flag_b {
            handles.push(device.handle_b);
        }
    }
    handles
}

fn serial_escape<E: FnMut(u32, u32)>(
    devices: &[Option<u32>],
    index: usize,
    code: u32,
    call: &mut E,
) -> bool {
    match devices.get(index).copied().flatten() {
        Some(handle) => {
            call(handle, code);
            true
        }
        None => false,
    }
}

/// Original: `sub_5759E0` @ `0x005759E0`.
///
/// When `sub_5759B0(index)` succeeds calls `EscapeCommFunction(handle, 5)`.
/// The lock and `SetLastError(0)` do not change the result.
pub fn sub_5759e0<E: FnMut(u32, u32)>(devices: &[Option<u32>], index: usize, call: &mut E) -> bool {
    serial_escape(devices, index, 5, call)
}

/// Original: `sub_575A50` @ `0x00575A50`.  Same as `sub_5759E0` with command 6.
pub fn sub_575a50<E: FnMut(u32, u32)>(devices: &[Option<u32>], index: usize, call: &mut E) -> bool {
    serial_escape(devices, index, 6, call)
}

/// Original: `sub_575AC0` @ `0x00575AC0`.
///
/// Validates the device, reads the modem status through `GetCommModemStatus`
/// and returns `SLOBYTE(status) < 0`, i.e. bit 7 (`0x80`) of the status word.
/// Returns false without querying when the index is not a live device.
pub fn sub_575ac0<S: FnOnce(u32) -> u32>(devices: &[Option<u32>], index: usize, status: S) -> bool {
    match devices.get(index).copied().flatten() {
        Some(handle) => {
            let value = status(handle) as u8;
            value & 0x80 != 0
        }
        None => false,
    }
}

/// Original: `sub_575DD0` @ `0x00575DD0`.
///
/// If slot `index` has no handle it formats `\\.\COM[index+1]` and calls
/// `CreateFileA`; success attaches the new handle through `sub_575C60`.
/// Existing slots do not call `open`.  Returns whether a new handle was
/// attached (the original is a void function).
pub fn sub_575dd0<O: FnOnce(u32) -> Option<u32>>(
    devices: &mut [Option<u32>],
    index: usize,
    open: O,
) -> bool {
    if devices.get(index).copied().flatten().is_some() {
        return false;
    }
    if let Some(handle) = open(index as u32 + 1) {
        if index < devices.len() {
            devices[index] = Some(handle);
        }
    }
    devices.get(index).copied().flatten().is_some()
}

// ---------------------------------------------------------------------------
// sub_576020 (0x00576020) - build the serial DCB and call SetCommState
// ---------------------------------------------------------------------------

/// The subset of Win32 `DCB` that `sub_576020` changes: baud, flags word,
/// byte size, parity and stop bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail576020Dcb {
    pub baud: u32,
    pub flags: u16,
    pub byte_size: u8,
    pub parity: u8,
    pub stop_bits: u8,
}

/// Original: `sub_576020` @ `0x00576020`.
///
/// `GetCommState` succeeds (the `valid_device`/`have_state` flags model its
/// condition).  It sets bit 0 of the flags byte, masks the flags word with
/// `0xB0FD`, replaces `baud` with `baud_lookup[a2]` when `a2 <= 16`, sets
/// `byte_size = a5 + 5`, stop bits 2 only for `a3 == 1` (else 0), and parity
/// 1 for `a4 == 1`, 2 for `a4 == 3`, otherwise 0.  Returns whether the caller
/// would invoke `SetCommState`.
pub fn sub_576020(
    dcb: &mut Retail576020Dcb,
    a2: i32,
    a3: i32,
    a4: u32,
    a5: u8,
    baud_lookup: &[i32; 17],
    have_state: bool,
) -> bool {
    if !have_state {
        return false;
    }
    dcb.flags |= 1;
    dcb.flags &= 0xB0FD;
    let baud = if a2 <= 16 && a2 >= 0 {
        baud_lookup[a2 as usize]
    } else {
        a2
    };
    dcb.baud = baud as u32;
    dcb.byte_size = a5.wrapping_add(5);
    dcb.stop_bits = if a3 == 1 { 2 } else { 0 };
    dcb.parity = if a4 != 0 {
        if a4 <= 1 {
            1
        } else if a4 == 3 {
            2
        } else {
            0
        }
    } else {
        0
    };
    true
}

// ---------------------------------------------------------------------------
// sub_55BCF0 (0x0055BCF0), sub_564590 (0x00564590), sub_56A940 (0x0056A940)
// ---------------------------------------------------------------------------

/// The seven option bytes written by `sub_55BCF0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail55bcf0Bytes {
    pub ab1: u8,
    pub a84: u8,
    pub a85: u8,
    pub a86: u8,
    pub a87: u8,
    pub ab2: u8,
    pub ab7: u8,
}

impl Retail55bcf0Bytes {
    pub fn as_array(&self) -> [u8; 7] {
        [
            self.ab1, self.a84, self.a85, self.a86, self.a87, self.ab2, self.ab7,
        ]
    }
}

/// Original: `sub_55BCF0` @ `0x0055BCF0`.
///
/// Maps `flags` (`dword_5C3934`) and `value` (`dword_5C3938`) onto the seven
/// option bytes.  `ab1` is bit 0 of the flags (the old value is returned by
/// the caller's comparison).  When bit 4 is set the fixed pattern
/// `(a84,a85,a86,a87,ab2,ab7) = (0,0,0,2,1,2)` is used; otherwise the bits
/// 2/1/3 map to a84/a85/a86, ab2 is 0, a87 is `value`, and ab7 is 1 when
/// bit 6 or a86 is set, otherwise `value`.  The remaining bookkeeping and
/// `sub_54CA30` call are driven by the returned tuple; the function returns
/// `(new_bytes, changed)` where changed is `ab1 != previous`.
pub fn sub_55bcf0(flags: u32, value: u8, previous_ab1: u8) -> (Retail55bcf0Bytes, bool) {
    let mut bytes = Retail55bcf0Bytes::default();
    bytes.ab1 = (flags & 1) as u8;
    if (flags & 0x10) != 0 {
        bytes.a84 = 0;
        bytes.a85 = 0;
        bytes.ab2 = 1;
        bytes.a87 = 2;
        bytes.ab7 = 2;
        bytes.a86 = 0;
    } else {
        bytes.a86 = (flags & 8 != 0) as u8;
        bytes.a85 = (flags & 2 != 0) as u8;
        bytes.a84 = (flags & 4 != 0) as u8;
        bytes.ab2 = 0;
        bytes.a87 = value;
        bytes.ab7 = if (flags & 0x40) != 0 || bytes.a86 != 0 {
            1
        } else {
            value
        };
    }
    let changed = bytes.ab1 != previous_ab1;
    (bytes, changed)
}

/// Original: `sub_564590` @ `0x00564590`.
///
/// If a timer callback (`dword_9F0348`) is installed, clears the timer flag
/// `dword_5C6208` and calls it; otherwise sets the flag to 1 and calls
/// `sub_5469D0` (the `reset_timer` hook).  `lock_needed` records the
/// `!sub_5467E0(0)` result used to enter the critical section around the
/// callback.  Returns the flag value written.
pub fn sub_564590<C: FnOnce(), R: FnOnce()>(
    has_callback: bool,
    lock_needed: bool,
    callback: C,
    reset_timer: R,
) -> i32 {
    let _ = lock_needed;
    if has_callback {
        callback();
        0
    } else {
        reset_timer();
        1
    }
}

/// Original: `sub_56A940` @ `0x0056A940`.
///
/// Initializes the 56-byte clip/rectangle object.  The first dword is the
/// constant 1464421956 (0x57494E44), byte 30 is -1, `a40 = a3`, `a4 = a2`,
/// `a8 = a4`, `a20 = a2`, `a24 = a4`, `a28` is caller-supplied (the
/// decompiler lost the source register; pass 0), `a29` is the
/// `sub_56AD10` hook, `a32 = a6`, `a52 = a7`, and the two handles at +44/+48
/// come from `sub_56AE10(a4, a3)` and `sub_56AE10(a2, rounded_width)`.
/// Returns the second handle.  `rounded_width`: `w = a5 or default_width
/// (8 if that is zero)`, `(w + 1) & 0xFE`.
pub fn sub_56a940<F: FnMut(i32, i32) -> i32, D: FnOnce() -> i32>(
    out: &mut [i32; 14],
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    default_width: i32,
    make_handle: &mut F,
    mode: D,
) -> i32 {
    let mut width = a5;
    if width == 0 {
        width = default_width;
    }
    if width == 0 {
        width = 8;
    }
    let rounded_width = (width + 1) & !1;
    out[0] = 1464421956;
    out[1] = a2;
    out[2] = a4;
    out[5] = a2;
    out[6] = a4;
    // Byte 28 was the lost `v12` (left 0 here); byte 30 is -1, which is
    // bits 16..23 of this dword.  Byte 29 is the external sub_56AD10 hook.
    out[7] = 0x00FF_0000 | ((mode() as u32 & 0xFF) << 8) as i32;
    out[8] = a6;
    out[10] = a3;
    out[11] = make_handle(a4, a3);
    out[12] = make_handle(a2, rounded_width);
    out[13] = a7;
    out[12]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_5213d0_inserts_and_compacts_the_binding_ring() {
        let mut rings = Retail5213d0Rings::default();
        assert_eq!(sub_5213d0(&mut rings, 1, 0x1234, 7), 7);
        assert_eq!(rings.counts[1], 0);
        assert_eq!(sub_5213d0(&mut rings, 1, 0x1234, 0), 1);
        assert_eq!(rings.counts[1], 1);
        assert_eq!(rings.slots[1][0], 0x1234);
        assert_eq!(rings.occupied[1][0], 1);

        // Occupied tail: the gate returns the existing flag and changes nothing.
        let mut occupied = Retail5213d0Rings::default();
        occupied.counts[1] = 2;
        occupied.occupied[1][2] = 5;
        assert_eq!(sub_5213d0(&mut occupied, 1, 9, 0), 5);
        assert_eq!(occupied.counts[1], 2);

        // counts[0] + reserve < player count -> drop the old tail and shift.
        let mut rings = Retail5213d0Rings::default();
        rings.counts[0] = 1;
        rings.counts[1] = 3;
        rings.reserve = 0;
        rings.slots[1][0] = 10;
        rings.slots[1][1] = 20;
        rings.slots[1][2] = 30;
        rings.occupied[1][0] = 1;
        rings.occupied[1][1] = 1;
        rings.occupied[1][2] = 1;
        assert_eq!(sub_5213d0(&mut rings, 1, 99, 0), 1);
        assert_eq!(rings.counts[1], 3);
        assert_eq!(&rings.slots[1][..3], &[10, 30, 99]);
        assert_eq!(rings.occupied[1][2], 1);
    }

    #[test]
    fn sub_52d7b0_validates_every_branch_and_stores_both_tag_words() {
        let mut stream = Retail52d7b0Stream {
            entries: vec![Default::default(); 3],
            max_index: 3,
            max_value: 10,
            busy: false,
        };
        assert_eq!(
            sub_52d7b0(&mut stream, 0, 1, 2, 3),
            Err(Retail52d7b0Error::IndexOutOfRange)
        );
        assert_eq!(
            sub_52d7b0(&mut stream, 4, 1, 2, 3),
            Err(Retail52d7b0Error::IndexOutOfRange)
        );
        assert_eq!(
            sub_52d7b0(&mut stream, 3, 1, 0, 3),
            Err(Retail52d7b0Error::TrailingRowNonZero)
        );
        assert_eq!(
            sub_52d7b0(&mut stream, 1, 1, 2, 0),
            Err(Retail52d7b0Error::ValueOutOfRange)
        );
        assert_eq!(
            sub_52d7b0(&mut stream, 1, 1, 2, 11),
            Err(Retail52d7b0Error::ValueOutOfRange)
        );
        assert_eq!(
            sub_52d7b0(&mut stream, 1, 0x1122_3344, 0x5566_7788, -2),
            Ok(())
        );
        assert_eq!(stream.entries[0].tag_hi, 0x1122_3344);
        assert_eq!(stream.entries[0].tag_lo, 0x5566_7788);
        assert_eq!(stream.entries[0].value, -2);
        assert_eq!(sub_52d7b0(&mut stream, 2, 7, 8, 10), Ok(()));
        assert_eq!(sub_52d7b0(&mut stream, 3, 0, 0, -1), Ok(()));
        stream.busy = true;
        assert_eq!(
            sub_52d7b0(&mut stream, 1, 0, 0, 1),
            Err(Retail52d7b0Error::Busy)
        );
    }

    #[test]
    fn sub_561738_measures_and_caps_multibyte_lengths() {
        let encode = |unit: u16| -> i32 {
            match unit {
                0x0041 => 1,
                0x20AC => 3,
                0x03A9 => 2,
                0xD800 => -1,
                _ => 0,
            }
        };
        let units = [0x0041, 0x20AC, 0x03A9, 0xD800, 0x0041, 0];
        assert_eq!(sub_561738(&units, -1, encode), 7);
        assert_eq!(sub_561738(&units, 0, encode), 0);
        assert_eq!(sub_561738(&units, 2, encode), 2);
        assert_eq!(sub_561738(&units, 5, encode), 5);
        assert_eq!(sub_561738(&units, 6, encode), 6);
        assert_eq!(sub_561738(&units, 7, encode), 7);
        assert_eq!(sub_561738(&units, 100, encode), 7);
        assert_eq!(sub_561738(&[], -1, encode), 0);
    }

    #[test]
    fn sub_564e04_state_machine_covers_single_promotion_and_pair_removal() {
        let mut slots: [Retail564e04Slot; 32] =
            std::array::from_fn(|_| Retail564e04Slot::default());
        slots[0].state = 2;
        slots[0].tag = 7;
        assert_eq!(sub_564e04(&mut slots, 0, 99), 99);
        assert_eq!(slots[0].state, 0);
        assert_eq!(slots[0].tag, 99);

        // Unique active member of a group clears only the selected slot.
        slots[5] = Retail564e04Slot {
            handle: 5,
            state: 1,
            tag: 0,
            primary: false,
            group: 3,
        };
        assert_eq!(sub_564e04(&mut slots, 5, 123), 123);
        assert_eq!(slots[5].state, 0);
        assert_eq!(slots[5].tag, 123);

        // Selected primary in state 1 is promoted to state 2.
        slots[2] = Retail564e04Slot {
            handle: 10,
            state: 1,
            tag: 0,
            primary: true,
            group: 9,
        };
        slots[4] = Retail564e04Slot {
            handle: 11,
            state: 1,
            tag: 0,
            primary: false,
            group: 9,
        };
        assert_eq!(sub_564e04(&mut slots, 2, 555), 200);
        assert_eq!(slots[2].state, 2);

        // State-2 primary plus one other member: both clear, return 100*primary.
        assert_eq!(sub_564e04(&mut slots, 4, 777), 200);
        assert_eq!(slots[2].state, 0);
        assert_eq!(slots[4].state, 0);
        assert_eq!(slots[2].tag, 777);
        assert_eq!(slots[4].tag, 777);

        // With three matching members the pair branch is skipped.
        slots[2] = Retail564e04Slot {
            handle: 10,
            state: 2,
            tag: 0,
            primary: true,
            group: 9,
        };
        slots[4] = Retail564e04Slot {
            handle: 11,
            state: 1,
            tag: 0,
            primary: false,
            group: 9,
        };
        slots[6] = Retail564e04Slot {
            handle: 12,
            state: 1,
            tag: 0,
            primary: false,
            group: 9,
        };
        assert_eq!(sub_564e04(&mut slots, 4, 888), 888);
        assert_eq!(slots[4].state, 0);
        assert_eq!(slots[2].state, 2);
        assert_eq!(slots[6].state, 1);
    }

    #[test]
    fn sub_5660d8_and_sub_5661f0_update_the_twelve_byte_event_ring() {
        let mut queue = Retail5660Queue::new(4, 2);
        assert_eq!(sub_5660d8(&mut queue, 10, 100), 0);
        assert_eq!(sub_5660d8(&mut queue, 20, 200), 0);
        assert_eq!(sub_5660d8(&mut queue, 30, 300), 0);
        assert_eq!(queue.count, 3);
        assert_eq!(queue.sum, 60);
        assert_eq!(queue.sequence, 3);
        assert_eq!(
            queue.entries[2],
            Retail5660Entry {
                zero: 0,
                amount: 10,
                extra: 100
            }
        );
        assert_eq!(
            queue.entries[3],
            Retail5660Entry {
                zero: 1,
                amount: 20,
                extra: 200
            }
        );
        assert_eq!(
            queue.entries[0],
            Retail5660Entry {
                zero: 2,
                amount: 30,
                extra: 300
            }
        );
        assert_eq!(sub_5660d8(&mut queue, 40, 400), -13);
        assert_eq!(queue.count, 3);

        let mut q = Retail5660Queue::new(4, 2);
        q.count = 3;
        q.sum = 20;
        q.entries[2] = Retail5660Entry {
            zero: 1,
            amount: 5,
            extra: 0,
        };
        q.entries[3] = Retail5660Entry {
            zero: 15,
            amount: 7,
            extra: 0,
        };
        q.entries[0] = Retail5660Entry {
            zero: 30,
            amount: 8,
            extra: 0,
        };
        let mut removed = Vec::new();
        assert_eq!(sub_5661f0(&mut q, 10, 20, |idx| removed.push(idx)), 0);
        assert_eq!(removed, vec![3]);
        assert_eq!(q.count, 2);
        assert_eq!(q.sum, 13);
        assert_eq!(
            q.entries[2],
            Retail5660Entry {
                zero: 1,
                amount: 5,
                extra: 0
            }
        );
        assert_eq!(
            q.entries[3],
            Retail5660Entry {
                zero: 30,
                amount: 8,
                extra: 0
            }
        );
    }

    #[test]
    fn sub_566ee0_claims_first_free_slot_or_returns_count() {
        let mut used = [1u8, 0, 1, 0];
        assert_eq!(sub_566ee0(&mut used), 1);
        assert_eq!(used, [1, 1, 1, 0]);
        assert_eq!(sub_566ee0(&mut used), 3);
        assert_eq!(used, [1, 1, 1, 1]);
        assert_eq!(sub_566ee0(&mut used), 4);
        assert_eq!(sub_566ee0(&mut []), 0);
    }

    #[test]
    fn sub_56aa90_shrinks_bounds_clamps_and_returns_the_old_limit() {
        let mut rect = [0i32, 10, 20, 15, 25, 100, 5, 0, 0, 0, 7, 9];
        let mut called_with = None;
        let old = sub_56aa90(&mut rect, 8, 42, |y, clip| {
            called_with = Some((y, clip));
            1000
        });
        assert_eq!(called_with, Some((20, 8)));
        assert_eq!(old, 5);
        assert_eq!(rect, [0, 10, 20, 10, 20, 10, 20, 0, 42, 0, 8, 1000]);
        // Same clip value: rebuild is not invoked; limit still updates.
        let before = rect[11];
        let old = sub_56aa90(&mut rect, 8, 7, |_, _| panic!("must not rebuild"));
        assert_eq!(rect[11], before);
        assert_eq!(old, 20);
        assert_eq!(rect[6], 20);
        assert_eq!(rect[8], 7);
    }

    #[test]
    fn sub_56cbf0_builds_the_sixteen_entry_argb_gradient_table() {
        let t = sub_56cbf0(0x1020_3040, 0x5060_7080, 0x90a0_b0c0);
        let expected = [
            0x90a0_b0c0,
            0x5060_7080,
            0x6070_8090,
            0x7080_90a0,
            0x8090_a0b0,
            0x7686_96a6,
            0x5c6c_7c8c,
            0x4353_6373,
            0x2939_4959,
            0x1020_3040,
            0x1c2c_3c4c,
            0x2939_4959,
            0x3646_5666,
            0x4353_6373,
            0,
            0,
        ];
        assert_eq!(t, expected);
        // Zero alpha in a4 selects the all-zero middle colour.
        let t = sub_56cbf0(0x1020_3040, 0x5060_7080, 0x0011_2233);
        assert_eq!(t[0], 0);
        assert_eq!(t[2], 0x3c48_5460);
        assert_eq!(t[5], 0x0306_090c);
        assert_eq!(t[13], 0x4353_6373);
        assert_eq!(
            &mix_argb_weighted(0xFF00_0000, 0x0000_0000, 3, 1).to_le_bytes(),
            &[0, 0, 0, 0xBF]
        );
    }

    #[test]
    fn codec_tables_match_pairfinal_bits() {
        assert_eq!(CODEC_A[2].to_bits(), 0xbf50_0000);
        assert_eq!(CODEC_A[3].to_bits(), 0xbf5c_0000);
        assert_eq!(CODEC_B[1].to_bits(), 0x3f70_0000);
        assert_eq!(CODEC_B[2].to_bits(), 0x3fe6_0000);
        assert_eq!(CODEC_B[3].to_bits(), 0x3fc4_0000);
        assert_eq!(codec_table(0, 0).to_bits(), 0);
        assert_eq!(codec_table(0, 1), 4096.0);
        assert_eq!(codec_table(0, 7), 28672.0);
        assert_eq!(codec_table(0, 8), -32768.0);
        assert_eq!(codec_table(0, 15), -4096.0);
        assert_eq!(codec_table(12, 7), 7.0);
        assert_eq!(codec_table(12, 15), -1.0);
        assert_eq!(codec_table(13, 1), 0.0);
        for row in 0..16 {
            for column in 0..16 {
                let expected = if row > 12 {
                    0.0f32
                } else {
                    let tri = if column < 8 {
                        column as i32
                    } else {
                        -(16 - column as i32)
                    };
                    (tri as f32) * (2.0f32).powi(12 - row as i32)
                };
                assert_eq!(codec_table(row, column).to_bits(), expected.to_bits());
            }
        }
    }

    #[test]
    fn sub_565a90_matches_pairfinal_reference_bits_for_one_block() {
        let mut input = vec![0x12u8, 0x34];
        for _ in 0..13 {
            input.extend_from_slice(&[0x56, 0x78]);
        }
        let mut state = Retail565a90State {
            remaining: 28,
            s1: 1.0,
            s2: -0.5,
            s3: 0.25,
            s4: 0.75,
        };
        let mut out = [0f32; 52];
        assert_eq!(sub_565a90(&mut state, &input, &mut out), 52);
        assert_eq!(state.remaining, 0);
        let first: [u32; 6] = [
            0x4520_0f00,
            0x44bf_fae0,
            0x45bb_0708,
            0x4431_e095,
            0x45ff_5698,
            0x44c3_d3f0,
        ];
        for (i, bits) in first.iter().enumerate() {
            assert_eq!(out[i].to_bits(), *bits, "out[{i}]");
        }
        assert_eq!(out.len(), 52);
        assert_eq!(state.s1.to_bits(), 0x471c_fc1f);
        assert_eq!(state.s2.to_bits(), 0x4718_8465);
        assert_eq!(state.s3.to_bits(), 0xc674_c022);
        assert_eq!(state.s4.to_bits(), 0xc660_5ef2);
    }

    #[test]
    fn sub_565c10_matches_pairfinal_reference_bits_for_one_block() {
        let mut input = vec![0x12u8];
        input.extend_from_slice(&[0x34u8; 14]);
        let mut state = Retail565c10State {
            remaining: 28,
            odd: 0.5,
            even: -0.25,
        };
        let mut out = [0f32; 28];
        assert_eq!(sub_565c10(&mut state, &input, &mut out), 28);
        assert_eq!(state.remaining, 0);
        let first: [u32; 6] = [
            0x4540_0780,
            0x45da_0384,
            0x4616_31a6,
            0x464c_ce8c,
            0x4670_01a3,
            0x4690_80c4,
        ];
        for (i, bits) in first.iter().enumerate() {
            assert_eq!(out[i].to_bits(), *bits, "out[{i}]");
        }
        assert_eq!(out[26].to_bits(), 0x4737_920e);
        assert_eq!(out[27].to_bits(), 0x473c_18ed);
        assert_eq!(state.odd.to_bits(), 0x473c_18ed);
        assert_eq!(state.even.to_bits(), 0x4737_920e);
    }

    #[test]
    fn idct_constants_and_both_output_layouts_match_reference_values() {
        assert_eq!(IDCT_C1.to_bits(), 0x3f0a_8bd4);
        assert_eq!(IDCT_C2.to_bits(), 0x3fa7_3d75);
        assert_eq!(IDCT_C3.to_bits(), 0x3ec3_ef15);
        assert_eq!(IDCT_MAGIC, 6755399441055744.0);

        let mut spaced = [0i32; 72];
        let coeffs = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(sub_56eee0(&coeffs, &mut spaced), -2);
        let expected = [26, -14, 0, 0, 0, 0, -2, -2];
        for k in 0..8 {
            assert_eq!(spaced[k * 9], expected[k], "spaced[{k}]");
        }
        for k in 0..8 {
            if k != 0 && k != 6 {
                assert_eq!(spaced[k * 9 + 1], 0);
            }
        }

        let mut dense = [0i32; 8];
        let coeffs2 = [-7, 11, 0, 3, -2, 17, -5, 9];
        assert_eq!(sub_56f03d(&coeffs2, &mut dense), 1);
        assert_eq!(dense, [24, -7, 7, 8, -20, -21, 1, -48]);

        // Zero fast path and DC-only transform.
        let mut zero = [0i32; 72];
        assert_eq!(sub_56eee0(&[0; 8], &mut zero), 0);
        assert!(zero.iter().all(|&v| v == 0));
        let mut dc = [0i32; 8];
        sub_56f03d(&[8, 0, 0, 0, 0, 0, 0, 0], &mut dc);
        assert_eq!(dc, [8; 8]);

        // Two-stage layout: a row-0 DC basis spreads across all 8 rows.
        let mut input = [[0i32; 8]; 8];
        input[0][0] = 8;
        let mut out = vec![0i32; 8 * 12];
        assert_eq!(sub_56f147(&input, &mut out, 12), 8);
        for row in 0..8 {
            for col in 0..8 {
                assert_eq!(out[row * 12 + col], 8, "out[{row}][{col}]");
            }
            for col in 8..12 {
                assert_eq!(out[row * 12 + col], 0);
            }
        }
        // The second stage returns the last row's result[6].
        let mut full = [[0i32; 8]; 8];
        full[3] = [1, 2, 3, 4, 5, 6, 7, 8];
        let mut out2 = vec![0i32; 64];
        let _ = sub_56f147(&full, &mut out2, 8);
        let mut scratch = [0i32; 72];
        for row in 0..8 {
            sub_56eee0(&full[row], &mut scratch[row..]);
        }
        let mut expected2 = [0i32; 64];
        for row in 0..8 {
            let mut row_in = [0i32; 8];
            row_in.copy_from_slice(&scratch[row * 9..row * 9 + 8]);
            sub_56f03d(&row_in, &mut expected2[row * 8..]);
        }
        assert_eq!(out2, expected2);
    }

    #[test]
    fn sub_56d8c0_builds_the_ramp_and_gates_the_remap() {
        let seen = RefCell::new(0u8);
        let result = sub_56d8c0(0x0000_000F, true, |bytes| {
            assert_eq!(bytes.len(), 64);
            assert_eq!(bytes[0..4], [0, 0, 0, 0]);
            assert_eq!(bytes[4..8], [1, 0, 0, 17]);
            assert_eq!(bytes[60..64], [15, 0, 0, 255]);
            *seen.borrow_mut() = bytes[16];
            1234
        });
        assert_eq!(result, 1234);
        assert_eq!(*seen.borrow(), 4);

        let mut all = None;
        let result = sub_56d8c0(0x000F_0F0F, true, |bytes| {
            all = Some(*bytes);
            0
        });
        assert_eq!(result, 0);
        let all = all.unwrap();
        for i in 0..16 {
            assert_eq!(all[i * 4], i as u8);
            assert_eq!(all[i * 4 + 1], i as u8);
            assert_eq!(all[i * 4 + 2], i as u8);
            assert_eq!(all[i * 4 + 3], (i * 17) as u8);
        }
        let mut called = false;
        let result = sub_56d8c0(0x000F_0F0F, false, |_| {
            called = true;
            7
        });
        assert_eq!(result, 0);
        assert!(!called);
    }

    #[test]
    fn sub_576250_writes_and_wraps_the_serial_ring() {
        let mut slot = Retail576250Slot {
            index: 508,
            max_write: 10,
            ..Default::default()
        };
        let data: Vec<u8> = (0u8..20).collect();
        assert_eq!(sub_576250(&mut slot, &data, 10, true), 10);
        assert_eq!(&slot.buffer[508..512], &[0, 1, 2, 3]);
        assert_eq!(&slot.buffer[..6], &[4, 5, 6, 7, 8, 9]);

        let mut slot = Retail576250Slot {
            index: 5,
            max_write: 4,
            ..Default::default()
        };
        assert_eq!(sub_576250(&mut slot, &data, 10, true), 4);
        assert_eq!(&slot.buffer[5..9], &[0, 1, 2, 3]);
        assert_eq!(slot.buffer[9], 0);
        assert_eq!(sub_576250(&mut slot, &data, 4, false), 0);
        // Request becomes zero after clamp.
        slot.max_write = 0;
        assert_eq!(sub_576250(&mut slot, &data, 4, true), 0);
    }

    #[test]
    fn sub_566428_parses_format_events_and_applies_flag_rules() {
        let events = [
            (129, 8),
            (131, 0),
            (132, 48000),
            (130, 2),
            (133, 0x1234),
            (145, 7),
            (19, 9),
            (10, 10),
            (5, 0x0A0B_0C0D),
            (6, 0x55),
        ];
        let (format, config) = sub_566428(&events, 0);
        assert_eq!(format.rate, 48000);
        assert_eq!(format.flags, 0x0A);
        assert_eq!(config.out_tag, 0x1234);
        assert_eq!(config.dword0, 0x0A0B_0C0D);
        assert_eq!(config.byte6, 0x55);
        assert_eq!(config.byte9, 9);
        assert_eq!(config.byte10, 10);
        assert_eq!(config.byte11, 7);

        let (format, _) = sub_566428(&[(129, 16), (131, 5)], 0);
        assert_eq!(format.rate, 22050);
        assert_eq!(format.flags, 0x19);
        let (format, _) = sub_566428(&[(129, 16), (131, 7), (130, 1)], 0);
        assert_eq!(format.flags, 0x0D);
        let (format, _) = sub_566428(&[(129, 16), (131, 9), (130, 1)], 0);
        assert_eq!(format.flags, 0x11);
        let (format, _) = sub_566428(&[(129, 16), (130, 3)], 0);
        assert_eq!(format.flags, 3);
        let (format, _) = sub_566428(&[(129, 8), (130, 2)], 0xFF00);
        assert_eq!(format.flags, 0x0A);
        let (format, _) = sub_566428(&[(129, 8), (130, 2)], 0);
        assert_eq!(format.flags, 0x0A);
    }

    #[test]
    fn sub_570310_and_sub_56e410_drain_and_lookup() {
        let mut pool = vec![1, 2, 3];
        let mut free = vec![0];
        assert_eq!(sub_570310(&mut pool, &mut free), 1);
        assert!(pool.is_empty());
        let mut got = free.clone();
        got.sort_unstable();
        assert_eq!(got, vec![0, 1, 2, 3]);
        assert_eq!(sub_570310::<i32>(&mut pool, &mut free), 1);

        let list = [10, 20, 30];
        assert_eq!(sub_56e410(&list, 0, |_| true), Some(10));
        assert_eq!(sub_56e410(&list, 1, |_| true), Some(10));
        assert_eq!(sub_56e410(&list, 2, |_| true), Some(20));
        assert_eq!(sub_56e410(&list, 2, |v| *v == 10), None);
        assert_eq!(sub_56e410(&list, 9, |_| true), None);
        let empty: [i32; 0] = [];
        assert_eq!(sub_56e410(&empty, 0, |_| true), None);
    }

    #[test]
    fn sub_571b90_finishes_and_stamps_all_but_the_last_slot() {
        let mut flag8 = 1;
        let mut stamps = [0i32; 4];
        let mut a42 = 0;
        let mut reset_calls = 0;
        let result = sub_571b90(
            &mut flag8,
            3,
            &mut stamps,
            &mut a42,
            77,
            || reset_calls += 1,
            || true,
        );
        assert_eq!(result, 1);
        assert_eq!(flag8, 0);
        assert_eq!(reset_calls, 1);
        assert_eq!(a42, 1);
        assert_eq!(stamps, [77, 77, 0, 0]);

        let mut flag8 = 1;
        let mut a42 = 0;
        let result = sub_571b90(&mut flag8, 3, &mut stamps, &mut a42, 88, || {}, || false);
        assert_eq!(result, 0);
        assert_eq!(flag8, 0);
        assert_eq!(a42, 0);
        let mut flag8 = 0;
        let result = sub_571b90(
            &mut flag8,
            3,
            &mut stamps,
            &mut a42,
            88,
            || panic!("reset"),
            || true,
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn sub_571c50_closes_active_events_and_dispatches_set_bits() {
        let mut active = 1;
        let mut armed = 1;
        let mut seq = 5;
        let a9 = [1, 2, 3, 4, 5];
        let mut buffer = Some((0, 0b101, 4));
        let mut resets = 0;
        let mut emitted = Vec::new();
        let result = sub_571c50(
            &mut active,
            &mut armed,
            &mut seq,
            &a9,
            &mut buffer,
            || resets += 1,
            |header| emitted.push(*header),
        );
        assert_eq!(result, 1);
        assert_eq!(resets, 1);
        assert_eq!(seq, 6);
        assert_eq!(emitted.len(), 2);
        assert_eq!(emitted[0], a9);
        assert_eq!(active, 0);
        assert_eq!(armed, 0);
        assert!(buffer.is_none());

        // No buffer: dispatch the header itself.
        let mut active = 1;
        let mut armed = 1;
        let mut seq = 5;
        let mut buffer: Option<(i32, i32, i32)> = None;
        let mut emitted = Vec::new();
        assert_eq!(
            sub_571c50(
                &mut active,
                &mut armed,
                &mut seq,
                &a9,
                &mut buffer,
                || {},
                |h| emitted.push(*h)
            ),
            1
        );
        assert_eq!(emitted.len(), 1);
        // flag8 != 0 skips reset and bit dispatch.
        let mut active = 1;
        let mut armed = 1;
        let mut seq = 5;
        let mut buffer = Some((1, 0b101, 4));
        let mut emitted = Vec::new();
        let mut resets = 0;
        let _ = sub_571c50(
            &mut active,
            &mut armed,
            &mut seq,
            &a9,
            &mut buffer,
            || resets += 1,
            |h| emitted.push(*h),
        );
        assert_eq!(resets, 0);
        assert_eq!(emitted.len(), 0);
        // Inactive is a no-op.
        let mut active = 0;
        assert_eq!(
            sub_571c50(
                &mut active,
                &mut armed,
                &mut seq,
                &a9,
                &mut buffer,
                || panic!("reset"),
                |_| panic!("emit")
            ),
            1
        );
    }

    #[test]
    fn sub_571910_and_sub_572180_gate_setup_and_template_dispatch() {
        let mut state = [0i32; 45];
        let mut output = [0i32; 13];
        let mut template = [0i32; 20];
        template[1] = 1;
        // setup None, state[43] == 0: rejected before run.
        let mut ran = false;
        assert!(!sub_571910(
            &mut state,
            None,
            &mut output,
            &mut template,
            |_, _| ran = true
        ));
        assert!(!ran);

        state[43] = 1;
        let result = sub_571910(&mut state, None, &mut output, &mut template, |t, _| {
            t[7] = 42;
            t[8] = 43;
        });
        assert!(result);
        assert_eq!(output[0], 42);
        assert_eq!(output[1], 43);

        let setup = [11, 22, 33, 44, 55];
        assert!(!sub_571910(
            &mut state,
            Some(&setup),
            &mut output,
            &mut template,
            |_, _| panic!("run")
        ));
        state[43] = 0;
        template = [0i32; 20];
        template[1] = 0;
        assert!(!sub_571910(
            &mut state,
            Some(&setup),
            &mut output,
            &mut template,
            |_, _| {}
        ));
        assert_eq!(&state[9..14], &setup);
        assert_eq!(output, [0i32; 13]);

        let mut active: Option<[i32; 20]> = None;
        let mut out = 0;
        let mut reported = 0;
        let mut dispatches = 0;
        let mut tmpl = [0i32; 20];
        tmpl[3] = 9;
        assert!(sub_572180(
            &mut active,
            1,
            tmpl,
            61,
            &mut out,
            |p| {
                dispatches += 1;
                assert_eq!(p[3], 9);
            },
            || reported += 1
        ));
        assert_eq!(out, 1);
        assert_eq!(reported, 0);
        assert_eq!(dispatches, 1);
        assert!(active.is_none());

        assert!(!sub_572180(
            &mut active,
            0,
            tmpl,
            33,
            &mut out,
            |_| {},
            || reported += 1
        ));
        assert_eq!(out, 0);
        assert_eq!(reported, 1);
        assert!(
            sub_572180(
                &mut active,
                1,
                tmpl,
                0,
                &mut out,
                |_| {},
                || panic!("report")
            ) == false
        );
        assert_eq!(out, 1);
    }

    #[test]
    fn sub_5715b0_runs_one_time_initialization_and_copies_on_ready() {
        let mut counter = 0;
        let mut state = Retail5715b0State::default();
        let mut init_calls = 0;
        let mut acquire_calls = 0;
        let mut notify_calls = 0;
        let a2 = [0x5A; 16];
        let name = [b'N'; 51];
        let other = [b'O'; 19];
        assert_eq!(
            sub_5715b0(
                &mut counter,
                &mut state,
                &a2,
                &name,
                &other,
                || {
                    init_calls += 1;
                    false
                },
                || acquire_calls += 1,
                || 5,
                || notify_calls += 1,
            ),
            0
        );
        assert_eq!((init_calls, acquire_calls, notify_calls), (1, 0, 0));
        assert_eq!(counter, 1);

        counter = 0;
        let result = sub_5715b0(
            &mut counter,
            &mut state,
            &a2,
            &name,
            &other,
            || {
                init_calls += 1;
                true
            },
            || acquire_calls += 1,
            || 7,
            || notify_calls += 1,
        );
        assert_eq!(result, 250);
        assert_eq!((init_calls, acquire_calls, notify_calls), (2, 1, 1));
        assert_eq!(state.a4, 7);
        assert_eq!(state.a41, 1);
        assert_eq!(state.a37, a2);
        assert_eq!(state.name, name);
        assert_eq!(state.other, other);

        // Second call keeps the reference count above 1: no repeat init/acquire.
        let result = sub_5715b0(
            &mut counter,
            &mut state,
            &a2,
            &name,
            &other,
            || panic!("init again"),
            || panic!("acquire again"),
            || 9,
            || notify_calls += 1,
        );
        assert_eq!(result, 250);
        assert_eq!(state.a4, 9);
        assert_eq!((init_calls, acquire_calls, notify_calls), (2, 1, 2));
    }

    #[test]
    fn serial_helpers_collect_handles_and_map_modem_commands() {
        let mut devices = vec![None; 16];
        devices[0] = Some(Retail575810Device {
            flag_a: true,
            handle_a: 11,
            flag_b: false,
            handle_b: 99,
        });
        devices[1] = Some(Retail575810Device {
            flag_a: false,
            handle_a: 88,
            flag_b: true,
            handle_b: 22,
        });
        assert_eq!(sub_575810(7, &devices), vec![7, 11, 22]);

        let handles = [None, Some(0x100), None];
        let mut calls = Vec::new();
        assert!(sub_5759e0(&handles, 1, &mut |h, c| calls.push((h, c))));
        assert_eq!(calls, vec![(0x100, 5)]);
        calls.clear();
        assert!(sub_575a50(&handles, 1, &mut |h, c| calls.push((h, c))));
        assert_eq!(calls, vec![(0x100, 6)]);
        calls.clear();
        assert!(!sub_5759e0(&handles, 0, &mut |h, c| calls.push((h, c))));
        assert!(calls.is_empty());

        assert!(sub_575ac0(&handles, 1, |_| 0x80));
        assert!(!sub_575ac0(&handles, 1, |_| 0x7F));
        let queried = RefCell::new(false);
        assert!(!sub_575ac0(&handles, 0, |_| {
            *queried.borrow_mut() = true;
            0x80
        }));
        assert!(!*queried.borrow());

        let mut slots = vec![None, Some(0x555)];
        let opened = RefCell::new(false);
        assert!(!sub_575dd0(&mut slots, 1, |_| {
            *opened.borrow_mut() = true;
            Some(1)
        }));
        assert!(!*opened.borrow());
        assert!(sub_575dd0(&mut slots, 0, |com| {
            assert_eq!(com, 1);
            Some(0xABC)
        }));
        assert_eq!(slots[0], Some(0xABC));
    }

    #[test]
    fn sub_576020_builds_the_serial_dcb() {
        let mut lookup = [0i32; 17];
        lookup[2] = 56000;
        lookup[7] = 115200;
        let mut dcb = Retail576020Dcb::default();
        assert!(sub_576020(&mut dcb, 2, 1, 1, 3, &lookup, true));
        assert_eq!(
            dcb,
            Retail576020Dcb {
                baud: 56000,
                flags: 1,
                byte_size: 8,
                parity: 1,
                stop_bits: 2
            }
        );

        let mut dcb = Retail576020Dcb {
            flags: 0xFFFF,
            ..Default::default()
        };
        assert!(sub_576020(&mut dcb, 99, 0, 2, 0, &lookup, true));
        assert_eq!(
            dcb,
            Retail576020Dcb {
                baud: 99,
                flags: 0xB0FD,
                byte_size: 5,
                parity: 0,
                stop_bits: 0
            }
        );

        assert!(sub_576020(&mut dcb, 7, 0, 3, 1, &lookup, true));
        assert_eq!(dcb.baud, 115200);
        assert_eq!(dcb.byte_size, 6);
        assert_eq!(dcb.parity, 2);
        assert!(!sub_576020(&mut dcb, 7, 1, 0, 0, &lookup, false));
        assert_eq!(dcb.baud, 115200);
    }

    #[test]
    fn sub_55bcf0_and_sub_564590_follow_the_flag_and_timer_branches() {
        let (bytes, changed) = sub_55bcf0(0, 5, 1);
        assert_eq!(bytes.as_array(), [0, 0, 0, 0, 5, 0, 5]);
        assert!(changed);
        let (bytes, changed) = sub_55bcf0(0x5E, 5, 0);
        assert_eq!(bytes.as_array(), [0, 0, 0, 0, 2, 1, 2]);
        assert!(!changed);
        let (bytes, changed) = sub_55bcf0(0x0A, 7, 0);
        assert_eq!(bytes.as_array(), [0, 0, 1, 1, 7, 0, 1]);
        assert!(!changed);
        let (bytes, _) = sub_55bcf0(0x41, 0, 0);
        assert_eq!(bytes.as_array(), [1, 0, 0, 0, 0, 0, 1]);

        let calls = RefCell::new(Vec::new());
        assert_eq!(
            sub_564590(
                true,
                true,
                || calls.borrow_mut().push("callback"),
                || calls.borrow_mut().push("reset")
            ),
            0
        );
        assert_eq!(
            sub_564590(
                false,
                false,
                || calls.borrow_mut().push("callback"),
                || calls.borrow_mut().push("reset")
            ),
            1
        );
        assert_eq!(*calls.borrow(), vec!["callback", "reset"]);
    }

    #[test]
    fn sub_56a940_initializes_the_magic_and_handle_fields() {
        let mut out = [0i32; 14];
        let mut calls = Vec::new();
        let result = sub_56a940(
            &mut out,
            1,
            2,
            3,
            0,
            4,
            5,
            0,
            &mut |x, y| {
                calls.push((x, y));
                x * 100 + y
            },
            || 0,
        );
        assert_eq!(calls, vec![(3, 2), (1, 8)]);
        assert_eq!(result, 108);
        assert_eq!(out[0], 0x5749_4E44);
        assert_eq!(out[1], 1);
        assert_eq!(out[2], 3);
        assert_eq!(out[5], 1);
        assert_eq!(out[6], 3);
        assert_eq!(out[7], 0x00FF_0000);
        assert_eq!(out[8], 4);
        assert_eq!(out[10], 2);
        assert_eq!(out[11], 302);
        assert_eq!(out[12], 108);
        assert_eq!(out[13], 5);

        let mut out = [0i32; 14];
        let mut calls2 = Vec::new();
        let result = sub_56a940(
            &mut out,
            1,
            2,
            3,
            5,
            4,
            5,
            8,
            &mut |x, y| {
                calls2.push((x, y));
                x + y
            },
            || 0,
        );
        assert_eq!(calls2, vec![(3, 2), (1, 6)]);
        assert_eq!(result, 7);
    }
}
