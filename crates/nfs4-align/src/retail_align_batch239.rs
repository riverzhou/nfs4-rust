//! Retail 4.50 function alignment batch 239.
//!
//! Every function below models a body from the Hex-Rays listing under
//! `re/decompiled/all/` (index `re/decompiled/index.json`).  The address in
//! each doc comment is the original function entry (image base `0x00400000`).
//! Each addressed function is an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`, checked again
//! against `docs/FUNCTION_ALIGNMENT.md`, every Rust source file and the
//! pending ledger snippets before landing.  The tests pin the branch
//! constants, field offsets and arithmetic of the decompiled bodies; helpers
//! whose decompiled body depends on OS or engine callbacks are marked
//! `partial` in the ledger and model only the readable deterministic part.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0057E3E4: QFS stream decoder
// ---------------------------------------------------------------------------

/// Result of the QFS decoder at `0x0057E3E4`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded57e3e4 {
    /// The 24-bit big-endian length stored after the block header.
    pub declared_size: u32,
    /// Decoded bytes (empty when the caller asked for header parsing only).
    pub output: Vec<u8>,
}

fn read_u32_le_padded(input: &[u8], at: usize) -> u32 {
    let mut value = 0u32;
    for i in 0..4 {
        if let Some(byte) = input.get(at + i) {
            value |= (*byte as u32) << (8 * i);
        }
    }
    value
}

fn copy_literals57e3e4(
    input: &[u8],
    at: usize,
    count: usize,
    out: &mut Vec<u8>,
) -> Result<(), &'static str> {
    let end = at.checked_add(count).ok_or("literal overflow")?;
    let source = input.get(at..end).ok_or("literal out of range")?;
    out.extend_from_slice(source);
    Ok(())
}

fn copy_history57e3e4(
    out: &mut Vec<u8>,
    distance: usize,
    count: usize,
) -> Result<(), &'static str> {
    if distance == 0 || distance > out.len() {
        return Err("history distance out of range");
    }
    for _ in 0..count {
        let byte = out[out.len() - distance];
        out.push(byte);
    }
    Ok(())
}

/// `sub_57E3E4` @ `0x0057E3E4`: decode one QFS command stream.
///
/// The header word decides whether the payload length starts at byte +2 or
/// byte +5 (`word & 1`), the length is three bytes big-endian, and the four
/// command classes are 0x00..0x7F (up to three literals + short back
/// reference), 0x80..0xBF (two-bit literal count + six-bit length),
/// 0xC0..0xDF (two-bit literal count + ten-bit length) and 0xE0..0xFF
/// (either a 4*((word & 0x1F)+1) literal run or the terminating
/// `(word & 3)` literal run).  Back references are copied byte-wise so the
/// overlapping run semantics of `qmemcpy` are preserved.
pub fn sub_57e3e4_decode(input: &[u8], decompress: bool) -> Result<Decoded57e3e4, &'static str> {
    if input.len() < 5 {
        return Err("short QFS header");
    }
    let start = if (input[0] & 1) != 0 { 5 } else { 2 };
    if input.len() < start + 3 {
        return Err("short QFS length");
    }
    let declared_size = ((input[start] as u32) << 16)
        | ((input[start + 1] as u32) << 8)
        | (input[start + 2] as u32);
    if !decompress {
        return Ok(Decoded57e3e4 {
            declared_size,
            output: Vec::new(),
        });
    }
    let mut out = Vec::new();
    let mut p = start + 3;
    loop {
        let first = *input.get(p).ok_or("truncated QFS token")?;
        let word = read_u32_le_padded(input, p);
        if first < 0x80 {
            let literals = (first & 3) as usize;
            if literals != 0 {
                copy_literals57e3e4(input, p + 2, literals, &mut out)?;
            }
            p += literals + 2;
            let distance = ((((word & 0xFF) >> 5) << 8) | ((word >> 8) & 0xFF)) as usize + 1;
            let length = ((word & 0x1C) >> 2) as usize + 3;
            copy_history57e3e4(&mut out, distance, length)?;
            continue;
        }
        if (first & 0x40) == 0 {
            let literals = ((word >> 14) & 3) as usize;
            copy_literals57e3e4(input, p + 3, literals, &mut out)?;
            p += literals + 3;
            let distance = (((word >> 16) & 0xFF) | (((word >> 8) & 0x3F) << 8)) as usize + 1;
            let length = (word & 0x3F) as usize + 4;
            copy_history57e3e4(&mut out, distance, length)?;
            continue;
        }
        if (first & 0x20) == 0 {
            let literals = (word & 3) as usize;
            copy_literals57e3e4(input, p + 4, literals, &mut out)?;
            p += literals + 4;
            let distance =
                (((word >> 16) & 0xFF) | (word & 0xFF00) | ((word & 0x10) << 12)) as usize + 1;
            let length = (((word >> 24) & 0xFF) | (((word >> 16) & 3) << 8)) as usize + 5;
            copy_history57e3e4(&mut out, distance, length)?;
            continue;
        }
        if first >= 0xFC {
            let literals = (word & 3) as usize;
            copy_literals57e3e4(input, p + 1, literals, &mut out)?;
            break;
        }
        let words = ((word & 0x1F) as usize) + 1;
        copy_literals57e3e4(input, p + 1, words * 4, &mut out)?;
        p += words * 4 + 1;
    }
    Ok(Decoded57e3e4 {
        declared_size,
        output: out,
    })
}

// ---------------------------------------------------------------------------
// 0x00528C20: renderer colour presets
// ---------------------------------------------------------------------------

/// Result of `sub_528C20` @ `0x00528C20`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub528c20Colors {
    /// Eight bytes for `0x5BF750..0x5BF757`, present only when flag 8 is set.
    pub tuning: Option<[u8; 8]>,
    /// Four bytes for `0x5BFA28..0x5BFA2B`.
    pub mode: [u8; 4],
}

/// `sub_528C20`: colour table branch.  Bit 3 of `dword_8287C0` publishes
/// `[127,127,127,127,127,63,0,127]`; `dword_7C4CE4 == 4` zeroes the mode
/// block, all other modes publish `[255,127,0,0]` (the decompiled stores use
/// `-1` for the first byte).
pub fn sub_528c20_colors(flag8: bool, mode_four: bool) -> Sub528c20Colors {
    Sub528c20Colors {
        tuning: flag8.then_some([127, 127, 127, 127, 127, 63, 0, 127]),
        mode: if mode_four {
            [0, 0, 0, 0]
        } else {
            [255, 127, 0, 0]
        },
    }
}

// ---------------------------------------------------------------------------
// 0x0055F630: resolution-independent sample accumulator
// ---------------------------------------------------------------------------

/// Quantised sample result written by `sub_55F630`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55f630Accumulator {
    pub shift: u32,
    pub cell: u32,
    pub tile: u32,
    pub region: u32,
    pub region_area: u32,
    pub fixed_bias: u32,
}

impl Sub55f630Accumulator {
    /// `sub_55F630` prologue: derive the shifts from the fractional bits.
    pub fn new(bits: u32) -> Self {
        let bits = bits & 7;
        let cell = 1u32 << (8 - bits);
        let region = 1u32 << bits;
        Sub55f630Accumulator {
            shift: 8 - bits,
            cell,
            tile: 1u32 << (2 * (8 - bits)),
            region,
            region_area: region * region,
            fixed_bias: cell / 2,
        }
    }

    /// Per-sample arithmetic of `sub_55F630`.  The sample is laid out like
    /// the three bytes read from `v8[0]`, `v8[1]`, `v8[2]`; the returned
    /// tuple holds the squared quantisation error, the three doubled
    /// correction terms, the source cell offset and the output offset.
    pub fn sample(&self, rgb: [u8; 3], a3: i32, a5: i32) -> Sub55f630Sample {
        let r = rgb[0] as i32;
        let g = rgb[1] as i32;
        let b = rgb[2] as i32;
        let r_cell = (r >> self.shift) as i32;
        let g_cell = (g >> self.shift) as i32;
        let b_cell = (b >> self.shift) as i32;
        let rem_r = r - (self.cell as i32 * r_cell + self.fixed_bias as i32);
        let rem_g = g - (self.fixed_bias as i32 + self.cell as i32 * g_cell);
        let rem_b = b - (self.cell as i32 * b_cell + self.fixed_bias as i32);
        let tile = self.tile as i32;
        let cell = self.cell as i32;
        Sub55f630Sample {
            error_squared: rem_r * rem_r + rem_g * rem_g + rem_b * rem_b,
            correction_r: 2 * (tile * (r_cell + 1) - cell * r),
            correction_g: 2 * (tile * (g_cell + 1) - cell * g),
            correction_b: 2 * (tile * (b_cell + 1) - cell * b),
            source_offset: a5
                + (self.region_area as i32) * b_cell
                + (self.region as i32) * g_cell
                + r_cell,
            output_offset: 4 * r_cell
                + 4 * (self.region as i32) * g_cell
                + a3
                + 4 * (self.region_area as i32) * b_cell,
        }
    }
}

/// Output of one `sub_55F630` sample iteration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55f630Sample {
    pub error_squared: i32,
    pub correction_r: i32,
    pub correction_g: i32,
    pub correction_b: i32,
    pub source_offset: i32,
    pub output_offset: i32,
}

// ---------------------------------------------------------------------------
// 0x0053D060: synchronisation state difference test
// ---------------------------------------------------------------------------

/// Snapshot of the fields `sub_53D060` reads from its state record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub53d060Record {
    pub byte31: u8,
    pub word32: u16,
    pub byte34: u8,
    pub byte35: u8,
    pub word38: u16,
}

/// Snapshot of the globals the comparison at the end of `sub_53D060` uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub53d060World {
    pub flag_852edc: u8,
    pub flag_852ee0: u8,
    pub flag_7c4b48: u8,
    pub word_852ee4: u16,
    pub dword_7c4b50: u32,
}

/// The tail predicate of `sub_53D060` @ `0x0053D060`.  The first byte is
/// compared whole, the next two fields are extracted as `(b << 6) >> 7` and
/// `(32 * b) >> 7`, the distance of the two 16-bit words is compared to 100,
/// and the low three bytes are packed into `dword_7C4B50`.
pub fn sub_53d060_mismatch(record: &Sub53d060Record, world: &Sub53d060World) -> bool {
    let packed = (world.dword_7c4b50 & 0xFF)
        | ((world.dword_7c4b50 >> 8) & 0xFF) << 8
        | ((world.dword_7c4b50 >> 16) & 0xFF) << 16;
    let distance = record.word38.abs_diff(world.word_852ee4) as i32;
    let b = record.byte35;
    let bit1 = ((((b as u16) << 6) & 0xFF) >> 7) as u8;
    let bits2 = (((32u16 * (b as u16)) & 0xFF) >> 7) as u8;
    (b & 1) != world.flag_852edc
        || bit1 != world.flag_852ee0
        || bits2 != world.flag_7c4b48
        || distance > 100
        || (record.word38 == 0 && world.word_852ee4 != 0)
        || (world.dword_7c4b50 as u8) != record.byte31
        || ((packed >> 8) as u16) != record.word32
        || ((world.dword_7c4b50 >> 24) & 0xFF) as u8 != record.byte34
}

// ---------------------------------------------------------------------------
// 0x0051C0E0: camera target selection
// ---------------------------------------------------------------------------

/// Outcome of `sub_51C0E0` @ `0x0051C0E0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51c0e0Selection {
    pub slot: usize,
    pub selected: i32,
    pub applied: bool,
}

/// The selection expression of `sub_51C0E0`.  With `dword_7C4BEC == 1` the
/// slot is 1 when `threshold <= measured` (and the candidate is 1), else
/// slot 0 / candidate 0.  Any other mode uses slot 0 and the fallback
/// candidate `dword_7C4D24`.  A differing candidate is written only when
/// `byte_821B39 & 2` allows it and the candidate is neither a state-3 nor a
/// state-4 camera with bit 0 set.
pub fn sub_51c0e0_select(
    mode: i32,
    threshold: i32,
    measured: i32,
    table: &mut [i32; 2],
    fallback: i32,
    allow_switch: bool,
    camera_flag_bit0: [bool; 2],
    camera_state: [i32; 2],
) -> Sub51c0e0Selection {
    let slot;
    let candidate;
    if mode == 1 {
        if threshold <= measured {
            slot = 1usize;
            candidate = 1;
        } else {
            slot = 0usize;
            candidate = 0;
        }
    } else {
        slot = 0usize;
        candidate = fallback;
    }
    let candidate_index = candidate.clamp(0, 1) as usize;
    let existing = table[slot];
    let blocked = camera_flag_bit0[candidate_index]
        && (camera_state[candidate_index] == 3 || camera_state[candidate_index] == 4);
    if existing != candidate && allow_switch && !blocked {
        table[slot] = candidate;
        Sub51c0e0Selection {
            slot,
            selected: candidate,
            applied: true,
        }
    } else {
        Sub51c0e0Selection {
            slot,
            selected: existing,
            applied: false,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005707C0: 172-byte peer header builder
// ---------------------------------------------------------------------------

/// The 172-byte header produced by `sub_5707C0` @ `0x005707C0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5707c0Packet {
    pub bytes: [u8; 172],
    pub sent: bool,
}

fn put_be_dword57(buffer: &mut [u8; 172], at: usize, value: u32) {
    buffer[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

fn get_le_dword57(buffer: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([buffer[at], buffer[at + 1], buffer[at + 2], buffer[at + 3]])
}

fn get_le_word57(buffer: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([buffer[at], buffer[at + 1]])
}

/// `sub_5707C0`: serialise the caller record, the local name and the device
/// block into the 172-byte header.  The guard is `a3 != 0 || local[8] == 0`.
/// `v9[1..5]` and the eight device bytes at +156 are copied raw, while the
/// fields at +148/+152/+154, +120/+122, +124/+128/+132 and +80 are stored
/// byte-swapped.  The two words at +118 and +120 are overlapping reads; the
/// first becomes the big-endian word read from +120.
pub fn sub_5707c0_packet(
    local: &[u8; 136],
    device: &[u8; 164],
    a3: u32,
    active: bool,
) -> Sub5707c0Packet {
    let mut bytes = [0u8; 172];
    if !(active || local[8] == 0) {
        return Sub5707c0Packet { bytes, sent: false };
    }
    put_be_dword57(&mut bytes, 0, a3);
    bytes[4..24].copy_from_slice(&device[36..56]);
    put_be_dword57(&mut bytes, 24, get_le_dword57(device, 148));
    bytes[28..30].copy_from_slice(&get_le_word57(device, 152).to_be_bytes());
    bytes[30..32].copy_from_slice(&get_le_word57(device, 154).to_be_bytes());
    bytes[32..40].copy_from_slice(&device[156..164]);
    bytes[40..72].copy_from_slice(&local[84..116]);
    bytes[72..76].copy_from_slice(&local[116..120]);
    bytes[76..78].copy_from_slice(&get_le_word57(local, 120).to_be_bytes());
    bytes[78..80].copy_from_slice(&get_le_word57(local, 122).to_be_bytes());
    put_be_dword57(&mut bytes, 80, get_le_dword57(local, 124));
    put_be_dword57(&mut bytes, 84, get_le_dword57(local, 128));
    put_be_dword57(&mut bytes, 88, get_le_dword57(local, 132));
    put_be_dword57(&mut bytes, 108, get_le_dword57(local, 80));
    Sub5707c0Packet { bytes, sent: true }
}

// ---------------------------------------------------------------------------
// 0x0052CE20: streaming progress counters
// ---------------------------------------------------------------------------

/// Outcome of `sub_52CE20` @ `0x0052CE20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub52ce20Outcome {
    /// The decompiled function takes `sub_52CF60`.
    Finalize,
    /// The decompiled function takes `sub_52D150` and keeps the caller value.
    Continue,
}

/// Mutable state used by `sub_52CE20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52ce20State {
    pub code: i32,
    pub kind: u32,
    pub limit: u32,
    pub offset_356: u32,
    pub offset_72: u32,
    pub offset_364: u32,
}

/// `sub_52CE20`: for `kind == 1` the delta is the saved offset 364 and the
/// window is reached when `offset_364 + offset_356 >= limit`; otherwise the
/// supplied delta is used and the window is reached when `delta <
/// offset_364`.  The delta is added to the counters at +356 and +72.  Code 4
/// always finalises; a reached window or `ready` forces code 3.
pub fn sub_52ce20_advance(
    state: &mut Sub52ce20State,
    supplied_delta: u32,
    ready: bool,
) -> Sub52ce20Outcome {
    let (delta, reached) = if state.kind == 1 {
        let delta = state.offset_364;
        (delta, delta.saturating_add(state.offset_356) >= state.limit)
    } else {
        (supplied_delta, supplied_delta < state.offset_364)
    };
    state.offset_356 = state.offset_356.wrapping_add(delta);
    state.offset_72 = state.offset_72.wrapping_add(delta);
    if state.code == 4 {
        return Sub52ce20Outcome::Finalize;
    }
    if reached || ready {
        if state.code != 4 {
            state.code = 3;
        }
        Sub52ce20Outcome::Finalize
    } else {
        Sub52ce20Outcome::Continue
    }
}

// ---------------------------------------------------------------------------
// 0x00523B60 and 0x0051DA60: packet construction predicates
// ---------------------------------------------------------------------------

/// `sub_523B60` @ `0x00523B60`: returns the constructed message length.
/// The guard is `dword_7C4BE4 <= 1 && dword_7C4D40 != 0`; the low three bits
/// of `dword_853B34` must all be set and either the target is not state 3,
/// a second player is present, or all five low bits are set.  Without a
/// second player the message is 39 bytes, otherwise `33 * players + 39`.
pub fn sub_523b60_packet_len(
    sync_mode: i32,
    enabled: bool,
    mask: u32,
    target_state: i32,
    two_player: bool,
    players: i32,
) -> Option<u32> {
    if sync_mode > 1 || !enabled {
        return None;
    }
    if (mask & 7) != 7 {
        return None;
    }
    if target_state == 3 || two_player || (mask & 0x1F) == 0x1F {
        Some(if two_player {
            33u32 * (players.max(0) as u32) + 39
        } else {
            39
        })
    } else {
        None
    }
}

/// `sub_51DA60` @ `0x0051DA60`: which packet the scheduler emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51da60Packet {
    None,
    Burst33,
    Single6,
}

impl Sub51da60Packet {
    pub fn length(self) -> usize {
        match self {
            Sub51da60Packet::None => 0,
            Sub51da60Packet::Burst33 => 33,
            Sub51da60Packet::Single6 => 6,
        }
    }
}

/// The readable selection logic of `sub_51DA60`: in two-player mode with
/// the gate set, a failed lookup or the one-player force flag suppresses
/// the burst, otherwise a 33-byte packet (tag 9) is sent.  With the force
/// flag set the function always returns.  Otherwise a non-zero mode or a
/// successful lookup emits the 6-byte packet with the same tag.
pub fn sub_51da60_packet(
    two_player_gate: bool,
    mode: i32,
    force_single: bool,
    lookup_nonzero: bool,
) -> Sub51da60Packet {
    if two_player_gate {
        if force_single || !lookup_nonzero {
            return Sub51da60Packet::None;
        }
        return Sub51da60Packet::Burst33;
    }
    if force_single {
        return Sub51da60Packet::None;
    }
    if mode != 0 || lookup_nonzero {
        Sub51da60Packet::Single6
    } else {
        Sub51da60Packet::None
    }
}

// ---------------------------------------------------------------------------
// 0x0052D8C0: stream object teardown loop
// ---------------------------------------------------------------------------

/// `sub_52D8C0` @ `0x0052D8C0`: keep pumping while the stream state at
/// `v1[10]` is exactly 1.  The loop body calls the pump, conditionally
/// drains, and then ticks the service.  Once the state leaves 1 the object
/// is marked dead (`*v1 = 0`), released and notified.
pub fn sub_52d8c0_continue(state: i32) -> bool {
    state == 1
}

/// Run the teardown loop with a caller-provided state transition.  A step
/// budget keeps a malformed host callback from spinning forever.
pub fn sub_52d8c0_drain(
    mut state: i32,
    mut next: impl FnMut(i32) -> i32,
    max_steps: usize,
) -> (usize, i32) {
    let mut steps = 0;
    while sub_52d8c0_continue(state) && steps < max_steps {
        state = next(state);
        steps += 1;
    }
    (steps, state)
}

// ---------------------------------------------------------------------------
// 0x0055BED0: media layer default size selection
// ---------------------------------------------------------------------------

/// `sub_55BED0` @ `0x0055BED0`: the two flags are `fresh =
/// (dword_9ED650 == 0)` and `proceed = fresh || a1 != 0`.  When fresh and
/// `byte_9EDAB1` is set, zero width/height become 640 and 480.
pub fn sub_55bed0_defaults(
    zero_flag: bool,
    arg_nonzero: bool,
    autodetect: bool,
    width: i32,
    height: i32,
) -> (bool, bool, i32, i32) {
    let mut width = width;
    let mut height = height;
    if zero_flag && autodetect {
        if width == 0 {
            width = 640;
        }
        if height == 0 {
            height = 480;
        }
    }
    (zero_flag, zero_flag || arg_nonzero, width, height)
}

// ---------------------------------------------------------------------------
// 0x00580620: window bootstrap defaults and cache
// ---------------------------------------------------------------------------

/// `sub_580620` @ `0x00580620`: return the cached success flag when set,
/// otherwise fill zero dimensions with 640x480, create a window only when
/// none exists, and return 1 after the backend initialises successfully.
/// On a failed create or backend initialisation the cached flag is returned.
pub fn sub_580620_bootstrap(
    cached: u8,
    width: u32,
    height: u32,
    window_present: bool,
    create_ok: bool,
    backend_ok: bool,
) -> (u32, u32, u8) {
    let width = if width == 0 { 640 } else { width };
    let height = if height == 0 { 480 } else { height };
    if cached != 0 {
        return (width, height, cached);
    }
    let exists = window_present || create_ok;
    if !exists || !backend_ok {
        return (width, height, cached);
    }
    (width, height, 1)
}

// ---------------------------------------------------------------------------
// 0x005576B0: request retry loop
// ---------------------------------------------------------------------------

/// `sub_5576B0` @ `0x005576B0`: after the optional lookup/callback block,
/// the send loop runs only when the object's service flag at `+64` is set
/// and the lookup returned a negative value.  Each iteration copies the
/// 20-byte request into the 172-byte buffer, marks the completion byte 61,
/// invokes the message builder and then the sink when the builder returns
/// non-zero or the completion byte was changed.  The loop repeats while
/// the builder returns non-zero.
pub fn sub_5576b0_retry(
    service_enabled: bool,
    lookup_failed: bool,
    mut attempt: impl FnMut(&mut [u8; 172], [u8; 20]) -> (i32, bool),
    mut deliver: impl FnMut(&[u8; 172], [u8; 20], i32),
    request: [u8; 20],
    max_attempts: usize,
) -> (usize, i32) {
    if !service_enabled || !lookup_failed {
        return (0, 0);
    }
    let mut buffer = [0u8; 172];
    let mut attempts = 0usize;
    let mut last = 0i32;
    loop {
        if attempts >= max_attempts {
            return (attempts, last);
        }
        let (result, completion_changed) = attempt(&mut buffer, request);
        last = result;
        if result != 0 || completion_changed {
            deliver(&buffer, request, result);
        }
        attempts += 1;
        if result == 0 {
            break;
        }
    }
    (attempts, last)
}

// ---------------------------------------------------------------------------
// 0x00556540: audio sample clamp table and decoder seeds
// ---------------------------------------------------------------------------

/// The clamp loop that opens `sub_556540` @ `0x00556540`.  Every signed
/// byte from -128 through 126 is clamped into -64..63 and shifted by +64;
/// index 127 is never written (returns `None`).  The table stores the
/// clamped byte at the original byte index.
pub fn sub_556540_clamp_table() -> [i16; 256] {
    let mut table = [-1i16; 256];
    let mut v0: i32 = -128;
    while v0 < 127 {
        let clamped = if v0 >= -64 {
            if v0 > 63 {
                63
            } else {
                v0
            }
        } else {
            -64
        };
        table[(v0 as u8) as usize] = (clamped + 64) as i16;
        v0 += 1;
    }
    table
}

/// Initial seed constants written by `sub_556540`.
pub fn sub_556540_seeds() -> ([u32; 9], [u32; 8], [u32; 128]) {
    let mut primary = [0u32; 9];
    primary[0] = 15; // dword_9EB6E8
    for slot in 2..9 {
        primary[slot] = 31;
    }
    let mut secondary = [0u32; 8];
    for slot in secondary.iter_mut() {
        *slot = 47;
    }
    let mut third = [0u32; 128];
    for slot in third.iter_mut() {
        *slot = 63;
    }
    (primary, secondary, third)
}

// ---------------------------------------------------------------------------
// 0x005696A8: standard-handle slot table
// ---------------------------------------------------------------------------

/// The readable behaviour of `sub_5696A8` @ `0x005696A8`: the stream index
/// chooses the standard-handle code (-10, -11, -12 for 0, 1, 2), and a
/// non-negative slot stores the handle.  Growing the table zero-fills the
/// newly exposed slots up to `index + 1`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5696a8Table {
    pub entries: Vec<u32>,
}

impl Sub5696a8Table {
    pub fn set(&mut self, value: u32, index: i32) -> bool {
        if index < 0 {
            return false;
        }
        let index = index as usize;
        if index >= self.entries.len() {
            self.entries.resize(index + 1, 0);
        }
        self.entries[index] = value;
        true
    }
}

/// Map the stream index from the handle notification to `SetStdHandle`'s
/// pre-defined negative handle ids.
pub fn sub_5696a8_stdio_code(stream: u8) -> Option<u32> {
    match stream {
        0 => Some(0xFFFF_FFF6),
        1 => Some(0xFFFF_FFF5),
        2 => Some(0xFFFF_FFF4),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x0055ED20 / 0x0055EF20: TAPI capability retry decisions
// ---------------------------------------------------------------------------

/// Result classes shared by the two capability loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub55ed20Outcome {
    Error(i32),
    Done,
    Retry,
}

/// `sub_55ED20` @ `0x0055ED20`: a non-zero RPC result is returned directly;
/// otherwise a reported size not greater than the requested size sets up
/// the line and succeeds (the function returns zero); a larger size frees
/// the buffer and retries.  The requested size is the initial 240.
pub fn sub_55ed20_outcome(rpc_result: i32, actual: i32, requested: i32) -> Sub55ed20Outcome {
    if rpc_result != 0 {
        Sub55ed20Outcome::Error(rpc_result)
    } else if actual <= requested {
        Sub55ed20Outcome::Done
    } else {
        Sub55ed20Outcome::Retry
    }
}

/// `sub_55EF20` @ `0x0055EF20`: the same loop for the modem entry, with the
/// requested size 24 and the decompiled failure return -1.
pub fn sub_55ef20_outcome(rpc_result: i32, actual: i32) -> Sub55ed20Outcome {
    if rpc_result != 0 {
        Sub55ed20Outcome::Error(-1)
    } else if actual <= 24 {
        Sub55ed20Outcome::Done
    } else {
        Sub55ed20Outcome::Retry
    }
}

// ---------------------------------------------------------------------------
// 0x0052E460: stream node lookup walk
// ---------------------------------------------------------------------------

/// One node of the linked list walked by `sub_52E460` @ `0x0052E460`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52e460Node {
    pub next: Option<usize>,
    pub kind: i32,
    pub value: u32,
}

/// Walk from `start` while the next node exists, its kind is not 1, and
/// the test callback accepts `(current_value, next_value, clock)`.  Returns
/// the index of the last accepted node.
pub fn sub_52e460_walk(
    start: usize,
    clock: u32,
    seed_value: u32,
    nodes: &[Sub52e460Node],
    mut reject: impl FnMut(u32, u32, u32) -> bool,
) -> usize {
    let mut current = start;
    let mut value = seed_value;
    loop {
        let Some(next) = nodes.get(current).and_then(|node| node.next) else {
            break;
        };
        let Some(node) = nodes.get(next) else {
            break;
        };
        if node.kind == 1 {
            break;
        }
        if reject(value, node.value, clock) {
            break;
        }
        value = node.value;
        current = next;
    }
    current
}

// ---------------------------------------------------------------------------
// 0x0053AD70: handshake scheduling decision
// ---------------------------------------------------------------------------

/// Outcome of `sub_53AD70` @ `0x0053AD70`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub53ad70Outcome {
    pub gated: bool,
    pub special: bool,
    pub finished: bool,
    pub clock: i32,
    pub cap_cleared: bool,
    pub table_added: i32,
}

/// The decision tree of `sub_53AD70`: the guard `dword_729284 == 0` must
/// hold; code 13 with a successful first probe fires the special path; a
/// failed first probe returns without touching the clock; a failed third
/// probe records -1; a third probe result of -1 clears the cap at
/// `dword_8AF54C`; otherwise the clock is `third_value + table_value` and
/// the function finishes.  `two_player` mirrors `dword_72B5B8`.
pub fn sub_53ad70_decide(
    guard_zero: bool,
    code: i32,
    first_ok: bool,
    third_ok: bool,
    third_value: i32,
    table_value: i32,
    two_player: bool,
) -> Sub53ad70Outcome {
    let mut out = Sub53ad70Outcome::default();
    if !guard_zero {
        out.gated = true;
        return out;
    }
    let special = code == 13 && first_ok;
    out.special = special || (code == 13 && two_player);
    if !first_ok {
        return out;
    }
    if !third_ok {
        out.clock = -1;
        return out;
    }
    if third_value == -1 {
        out.cap_cleared = true;
        return out;
    }
    out.clock = third_value.wrapping_add(table_value);
    out.table_added = table_value;
    out.finished = true;
    out
}

// ---------------------------------------------------------------------------
// 0x00512F40: record dump geometry
// ---------------------------------------------------------------------------

/// `sub_512F40` @ `0x00512F40`: with a valid file handle the loop writes
/// the 4-byte, 80-byte and 40-byte records for each index from the seek
/// position up to the count, and additionally appends `v8` bytes when both
/// `v7` and `v8` are non-zero.  Returns the loop index (the count).
pub fn sub_512f40_dump_count(start: i32, count: i32, file_ok: bool) -> i32 {
    if !file_ok {
        start
    } else {
        count
    }
}

/// Bytes written for one index by `sub_512F40`.
pub fn sub_512f40_record_bytes(v7: i32, v8: i32) -> usize {
    let extra = if v7 != 0 && v8 != 0 {
        v8.max(0) as usize
    } else {
        0
    };
    4 + 80 + 40 + extra
}

// ---------------------------------------------------------------------------
// 0x00523CA0: reliable packet sequence gate
// ---------------------------------------------------------------------------

/// Stride of the 40-byte slots read by `sub_523CA0` @ `0x00523CA0` in
/// dwords: `dword_87EBE0[10 * stream]` is the stored sequence.
pub const SUB_523CA0_SLOT_DWORDS: usize = 10;

/// Accept a packet only while the lock is present and the stream's stored
/// sequence is not newer than the incoming one (`table[10*stream] <= timestamp`).
pub fn sub_523ca0_accepts(stream: usize, timestamp: u32, table: &[u32]) -> bool {
    table
        .get(SUB_523CA0_SLOT_DWORDS * stream)
        .is_some_and(|stored| *stored <= timestamp)
}

/// The broadcast loop: enabled only when the gate word is non-zero and the
/// mode word is not 2; iterates `1..count` and skips the sender's stream.
pub fn sub_523ca0_broadcast(stream: usize, gate: bool, mode: i32, count: usize) -> Vec<usize> {
    if !gate || mode == 2 {
        return Vec::new();
    }
    (1..count).filter(|index| *index != stream).collect()
}

// ---------------------------------------------------------------------------
// 0x00566E30: audio stream table teardown
// ---------------------------------------------------------------------------

/// `sub_566E30` @ `0x00566E30`: walk the 32-byte entries, notify every
/// non-zero entry, then clear the 128-byte (32-dword) shared array.
pub fn sub_566e30_teardown(count: usize, present: &[bool]) -> (usize, usize) {
    let notified = (0..count.min(present.len()))
        .filter(|index| present[*index])
        .count();
    (notified, 128 / 4)
}

// ---------------------------------------------------------------------------
// 0x00518BD0: lobby path registration
// ---------------------------------------------------------------------------

/// The readable fields assembled by `sub_518BD0` @ `0x00518BD0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub518bd0Plan {
    pub name_from_arg: bool,
    pub field_8528cc: i32,
    pub field_8528d0: i32,
    pub registered: bool,
}

/// `sub_518BD0`: a non-zero argument supplies the lobby path (and its
/// mapped value), otherwise the fallback mapping supplies `dword_8528CC`;
/// the second mapped value always goes to `dword_8528D0` and the callback
/// record is registered.
pub fn sub_518bd0_plan(arg_nonzero: bool, mapped: i32, fallback: i32) -> Sub518bd0Plan {
    Sub518bd0Plan {
        name_from_arg: arg_nonzero,
        field_8528cc: if arg_nonzero { mapped } else { fallback },
        field_8528d0: mapped,
        registered: true,
    }
}

// ---------------------------------------------------------------------------
// 0x005159C0: string copy and game-registration descriptor
// ---------------------------------------------------------------------------

/// Copy through the first NUL inclusive, mirroring the paired `do/while`
/// loop of `sub_5159C0` @ `0x005159C0` (two bytes are written per pass
/// until the second byte is zero).  Returns the number of bytes written or
/// `None` when the source has no terminator.
pub fn sub_5159c0_copy_name(dst: &mut [u8], src: &[u8]) -> Option<usize> {
    let mut written = 0usize;
    for &byte in src {
        if written >= dst.len() {
            return None;
        }
        dst[written] = byte;
        written += 1;
        if byte == 0 {
            return Some(written);
        }
    }
    None
}

/// Constant argument sizes passed to the registration helper by
/// `sub_5159C0`: group size 2, descriptor size 12 and three identifiers.
pub const SUB_5159C0_REGISTRATION_SHAPE: (u32, u32, u32) = (2, 12, 3);

// ---------------------------------------------------------------------------
// 0x0052FB30 / 0x0052FCB0 / 0x0052FD80: resource sample descriptors
// ---------------------------------------------------------------------------

/// Precision value installed around the sampler calls by the three
/// wrappers (`dword_5C3998 = 16`, restored afterwards).
pub const SUB_52FB30_SAMPLE_PRECISION: u32 = 16;

/// The 8-byte request descriptor shared by `sub_52FB30`, `sub_52FCB0` and
/// `sub_52FD80`: byte 0 and byte 4 are the caller's flag, byte 1 is the
/// high byte of the static word (`word_89A346` for FB30, `word_89A348` for
/// FCB0/FD80), and the remaining bytes are zeroed.
pub fn sub_52fb30_descriptor(a1: u8, static_word_high_byte: u8) -> [u8; 8] {
    [a1, static_word_high_byte, 0, 0, a1, 0, 0, 0]
}

// ---------------------------------------------------------------------------
// 0x0055D160: command line split at the option separator
// ---------------------------------------------------------------------------

/// `sub_55D160` @ `0x0055D160`: the unrolled loop checks every byte for
/// either `|` (124) or NUL.  On `|` the prefix before it is copied and the
/// suffix starts after it; on NUL the function falls back to the mapping
/// helper and clears the name buffer.  Returns `(prefix, suffix)`.
pub fn sub_55d160_split(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut index = 0usize;
    loop {
        let byte = *line.get(index)?;
        if byte == b'|' {
            return Some((&line[..index], &line[index + 1..]));
        }
        if byte == 0 {
            return None;
        }
        index += 1;
    }
}

/// `sub_55D160`: the cleanup at the end runs only when the third argument
/// is non-zero and the split helper found no separator (`v11` is zero).
pub fn sub_55d160_cleanup_needed(third_arg_nonzero: bool, had_separator: bool) -> bool {
    third_arg_nonzero && !had_separator
}

// ---------------------------------------------------------------------------
// 0x00519140: launch command from the Leave registry entry
// ---------------------------------------------------------------------------

/// `sub_519140` @ `0x00519140`: when the registry read succeeds the stored
/// command is extended with the literal suffix (the decompiled code copies
/// the suffix's two bytes at a time through its terminator) and the
/// combined command is passed to `WinExec` with show flag 4.
pub fn sub_519140_command(registry: Option<&[u8]>, suffix: &[u8]) -> Option<Vec<u8>> {
    let value = registry?;
    let end = value
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(value.len());
    let suffix_end = suffix
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(suffix.len());
    let mut command = value[..end].to_vec();
    command.extend_from_slice(&suffix[..suffix_end]);
    Some(command)
}

/// Constant `WinExec` show flag in `sub_519140`.
pub const SUB_519140_WINEXEC_SHOW: u32 = 4;

// ---------------------------------------------------------------------------
// 0x0054516F: timed trace record formatting
// ---------------------------------------------------------------------------

/// `sub_54516F` @ `0x0054516F`: with the timing gate non-zero the elapsed
/// TSC delta is printed as `%s  %lX%lX\n` after `indent` spaces.  The
/// record is absent when the gate is zero.  Returns the line bytes.
pub fn sub_54516f_record(
    gate_nonzero: bool,
    elapsed_hi: u32,
    elapsed_lo: u32,
    indent: i32,
    name: &[u8],
) -> Option<Vec<u8>> {
    if !gate_nonzero {
        return None;
    }
    let mut line = vec![b' '; indent.max(0) as usize];
    let name_end = name
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(name.len());
    line.extend_from_slice(&name[..name_end]);
    line.extend_from_slice(b"  ");
    line.extend_from_slice(format!("{:X}{:X}\n", elapsed_hi, elapsed_lo).as_bytes());
    Some(line)
}

// ---------------------------------------------------------------------------
// 0x0055B700: audio object construction dataflow
// ---------------------------------------------------------------------------

/// `sub_55B700` @ `0x0055B700`: a five-dword record whose first two dwords
/// are the caller's `(a1, a2)` id pair, whose third field is the result of
/// the `sub_55B1E0` provider, whose fourth is `sub_55B130(a1, a2)` and
/// whose fifth is the factory `dword_9E8008(field3, field3, field2,
/// sub_55B180(a3), 0)`.  The closures are the callbacks in call order.
pub fn sub_55b700_build(
    a1: u32,
    a2: u32,
    a3: u32,
    third_for: impl FnOnce(u32, u32) -> u32,
    provider: impl FnOnce() -> u32,
    a3_mapper: impl FnOnce(u32) -> u32,
    factory: impl FnOnce(u32, u32, u32, u32, u32) -> u32,
) -> [u32; 5] {
    let field3 = third_for(a1, a2);
    let field2 = provider();
    let mapped = a3_mapper(a3);
    let field4 = factory(field3, field3, field2, mapped, 0);
    [a1, a2, field2, field3, field4]
}

// ---------------------------------------------------------------------------
// 0x0055D730: helper pool sizing
// ---------------------------------------------------------------------------

/// `sub_55D730` @ `0x0055D730`: the first init wins (returns 1 when the
/// pool already exists).  A zero argument becomes 64; the array holds
/// 48-byte entries and the init loop touches every one of `bytes / stride`
/// entries; the shared id starts at -1.
pub fn sub_55d730_size(arg: i32) -> i32 {
    if arg == 0 {
        64
    } else {
        arg
    }
}

/// Number of 48-byte entries walked by `sub_55D730`'s pre-initialisation
/// loop (`v7 = (48 * count) / 48`).  A zero quotient is not walked.
pub fn sub_55d730_iterations(byte_count: usize, stride: usize) -> usize {
    if stride == 0 {
        0
    } else {
        byte_count / stride
    }
}

// ---------------------------------------------------------------------------
// 0x0054? no: 0x00544A40 renderer mode branches
// ---------------------------------------------------------------------------

/// Path taken by `sub_544A40` @ `0x00544A40`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub544a40Path {
    /// `sub_510C00` only.
    Direct,
    /// The `dword_7C3D44 == 2` shortcut.
    Short,
    /// `sub_539F30`, optionally `sub_543640`, `sub_539F80`, `sub_510C00`.
    Full { migrate: bool },
}

/// `sub_544A40`: only a zero first field with `dword_8B1BCC` set enters the
/// long path; mode 2 uses the short path; otherwise the 8B1BCC value being
/// at most 2 enables the migration call.
pub fn sub_544a40_path(
    first_zero: bool,
    enabled: bool,
    mode_two: bool,
    state: u32,
) -> Sub544a40Path {
    if !(first_zero && enabled) {
        return Sub544a40Path::Direct;
    }
    if mode_two {
        return Sub544a40Path::Short;
    }
    Sub544a40Path::Full {
        migrate: state <= 2,
    }
}

// ---------------------------------------------------------------------------
// 0x00574AA0: block allocation rounding
// ---------------------------------------------------------------------------

/// Allocation plan computed by `sub_574AA0` @ `0x00574AA0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub574aa0Plan {
    pub size: i32,
    pub a2: i32,
}

/// `sub_574AA0`: `size = (~(align - 1) & (align - 1 + len + overhead + 16)) - 16`.
/// When that exceeds the remaining space the size is clamped to the
/// remaining space and the offset becomes `remaining - len`.
pub fn sub_574aa0_plan(align: u32, len: i32, overhead: i32, remaining: i32) -> Sub574aa0Plan {
    let mask = !align.wrapping_sub(1);
    let total = align
        .wrapping_sub(1)
        .wrapping_add(len as u32)
        .wrapping_add(overhead as u32)
        .wrapping_add(16);
    let rounded = (mask & total).wrapping_sub(16) as i32;
    if rounded > remaining {
        Sub574aa0Plan {
            size: remaining,
            a2: remaining.wrapping_sub(len),
        }
    } else {
        Sub574aa0Plan {
            size: rounded,
            a2: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005776B0: request buffer sizing
// ---------------------------------------------------------------------------

/// `sub_5776B0` @ `0x005776B0`: a negative `a2` is treated as a 24-bit
/// length; the stack buffer size is `((a2 & 0xFFFFFF) + 21) & ~3`.  A
/// non-negative `a2` selects the preallocated packet path (size 0).
pub fn sub_5776b0_stack_size(a2: i32) -> u32 {
    if a2 >= 0 {
        0
    } else {
        ((a2 as u32 & 0x00FF_FFFF).wrapping_add(21)) & !3
    }
}

// ---------------------------------------------------------------------------
// 0x00558680: framed socket peek
// ---------------------------------------------------------------------------

/// Decision made by `sub_558680` @ `0x00558680` for one peeked header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub558680Frame {
    pub accepted: bool,
    pub wanted: usize,
    pub error: bool,
}

/// `sub_558680`: the two-byte header is read big-endian (`bswap32(*(u32*)buf)
/// >> 16`); the frame is accepted only when its payload length does not
/// exceed the limit at `v13 + 4`, and the follow-up receive asks for
/// `length + 2` bytes.  A short peek (less than 2 bytes) or a rejected
/// length sets the error return.
pub fn sub_558680_frame(peek_result: i32, header: [u8; 2], max_payload: u16) -> Sub558680Frame {
    if peek_result <= 0 || peek_result < 2 {
        return Sub558680Frame {
            accepted: false,
            wanted: 0,
            error: true,
        };
    }
    let length = u16::from_be_bytes(header);
    let wanted = length as usize + 2;
    if length <= max_payload {
        Sub558680Frame {
            accepted: true,
            wanted,
            error: false,
        }
    } else {
        Sub558680Frame {
            accepted: false,
            wanted,
            error: true,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0050BA00: vehicle light intensity gate
// ---------------------------------------------------------------------------

/// Integer bit pattern compared at `a1 + 128` by `sub_50BA00`
/// @ `0x0050BA00` (0x3F666666, the float 0.9).
pub const SUB_50BA00_SMALL_LIMIT_BITS: i32 = 1_063_675_494;

/// The gate of `sub_50BA00`: the slot at `80 * a2 + 808` must be non-zero,
/// its pointed flags byte's low five bits must be non-zero and must not be
/// 14.  Only then is the light term evaluated; otherwise the result is 0.
pub fn sub_50ba00_gate(slot_nonzero: bool, flags_byte: u8) -> bool {
    slot_nonzero && (flags_byte & 0x1F) != 0 && (flags_byte & 0x1F) != 14
}

/// The x87 min/max sequence of `sub_50BA00` clamps the term into
/// `[0, ceiling]`.
pub fn sub_50ba00_clamp(value: f32, ceiling: f32) -> f32 {
    value.max(0.0).min(ceiling)
}

// ---------------------------------------------------------------------------
// 0x005131B0: render-state transition plan
// ---------------------------------------------------------------------------

/// Action plan of `sub_5131B0` @ `0x005131B0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5131b0Plan {
    pub early_out: bool,
    pub clear_state: bool,
    pub mode_arg: i32,
    pub special_after: bool,
}

/// `sub_5131B0`: if the current probe result already equals `a2` the
/// function returns immediately.  Otherwise `a2 == 31` selects mode 31
/// (without the state clear), all other codes clear to 0 through
/// `sub_43DB90`/`sub_43DC80`; code 9 returns through `sub_43A740`.
pub fn sub_5131b0_plan(current: Option<i32>, a2: i32) -> Sub5131b0Plan {
    if current == Some(a2) {
        return Sub5131b0Plan {
            early_out: true,
            clear_state: false,
            mode_arg: a2,
            special_after: false,
        };
    }
    Sub5131b0Plan {
        early_out: false,
        clear_state: a2 != 31,
        mode_arg: if a2 == 31 { 31 } else { 0 },
        special_after: a2 == 9,
    }
}

// ---------------------------------------------------------------------------
// 0x0052F560: ffn resolution selection
// ---------------------------------------------------------------------------

/// `sub_52F560` @ `0x0052F560`: below 400 the `320.ffn` asset is selected
/// and `dword_898B2C` becomes 1; from 400 onwards `640.ffn` is selected
/// and the flag becomes 0.  The drawing rectangle uses the two dimensions
/// as floats with a zero origin.
pub fn sub_52f560_resolution(width: i32) -> (&'static str, u32) {
    if width < 400 {
        ("320.ffn", 1)
    } else {
        ("640.ffn", 0)
    }
}

// ---------------------------------------------------------------------------
// 0x00576870: packet pump setup sizes
// ---------------------------------------------------------------------------

/// Plan computed before the allocation in `sub_576870` @ `0x00576870`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576870Plan {
    pub fanout: i32,
    pub buffer_size: u32,
    pub allocate: bool,
}

/// `sub_576870`: the fanout is at least 6 and at least the byte at +30;
/// buffer size is `base + 36` with base 508 when the byte at +31 is zero
/// (otherwise 254); an object without a preallocated buffer needs a fresh
/// allocation.
pub fn sub_576870_plan(a3: i32, min_fanout: u8, size_byte: u8, has_buffer: bool) -> Sub576870Plan {
    let mut fanout = a3;
    if fanout < 6 {
        fanout = 6;
    }
    if fanout < min_fanout as i32 {
        fanout = min_fanout as i32;
    }
    let base = if size_byte == 0 { 508 } else { 254 };
    Sub576870Plan {
        fanout,
        buffer_size: base + 36,
        allocate: !has_buffer,
    }
}

// ---------------------------------------------------------------------------
// 0x00505970: four-row label value selection
// ---------------------------------------------------------------------------

/// `sub_505970` @ `0x00505970`: the four labels read dword 40 for index 3
/// and dwords 37, 38, 39 for the earlier indices.  Index 0 with
/// `sub_4C7040() == 2` formats the same value through a different helper.
pub fn sub_505970_label_value(index: usize, table: &[i32; 44]) -> Option<i32> {
    match index {
        0..=2 => Some(table[index + 37]),
        3 => Some(table[40]),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00525BE0: radio channel random selection helpers
// ---------------------------------------------------------------------------

/// `sub_525BE0` @ `0x00525BE0`: the high half equal to 1 is gated by a
/// random modulo 100 against 70 (`<= 70` takes the first branch).
pub fn sub_525be0_percent_gate(random_mod_100: u32) -> bool {
    random_mod_100 <= 70
}

/// High half equal to 8 chooses `(random & 1) + 7`, then increments the
/// resulting index before calling `sub_525B60`; other non-1 high halves
/// use `high - 1` and also increment, which is the identity for 2..=255.
pub fn sub_525be0_choice(high: u32, random_mod_100: u32, random_bit: u32) -> u32 {
    if high == 8 {
        (random_bit & 1) + 7 + 1
    } else if high == 1 {
        if sub_525be0_percent_gate(random_mod_100) {
            1
        } else {
            10
        }
    } else {
        (high - 1) + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_57e3e4_decodes_qfs_variants() {
        let mut stream = vec![0x01u8, 0, 0, 0, 0];
        stream.extend_from_slice(&[0, 0, 7]);
        stream.extend_from_slice(&[0x03, 0x00, b'a', b'b', b'c', 0xFD, b'x']);
        let decoded = sub_57e3e4_decode(&stream, true).unwrap();
        assert_eq!(decoded.declared_size, 7);
        assert_eq!(decoded.output, b"abccccx");

        let mut long_stream = vec![0x01u8, 0, 0, 0, 0];
        long_stream.extend_from_slice(&[0, 0, 11]);
        long_stream.extend_from_slice(&[0x03, 0x00, b'a', b'b', b'c']);
        long_stream.extend_from_slice(&[0x80, 0, 0]);
        long_stream.extend_from_slice(&[0xFD, b'x']);
        let decoded = sub_57e3e4_decode(&long_stream, true).unwrap();
        let mut expected = b"ab".to_vec();
        expected.extend_from_slice(&[b'c'; 8]);
        expected.push(b'x');
        assert_eq!(decoded.declared_size, 11);
        assert_eq!(decoded.output, expected);

        let even_header = [0x00u8, 0x00, 0x00, 0x00, 0x01, 0xFD, b'w'];
        let decoded = sub_57e3e4_decode(&even_header, true).unwrap();
        assert_eq!(decoded.declared_size, 1);
        assert_eq!(decoded.output, b"w");

        let header_only = sub_57e3e4_decode(&stream, false).unwrap();
        assert_eq!(header_only.declared_size, 7);
        assert!(header_only.output.is_empty());

        let bad_backref = [0x01u8, 0, 0, 0, 0, 0, 0, 7, 0x00, 0x00];
        assert!(sub_57e3e4_decode(&bad_backref, true).is_err());
    }

    #[test]
    fn sub_528c20_publishes_colour_presets() {
        let both = sub_528c20_colors(true, false);
        assert_eq!(both.tuning, Some([127, 127, 127, 127, 127, 63, 0, 127]));
        assert_eq!(both.mode, [255, 127, 0, 0]);
        let mode_four = sub_528c20_colors(false, true);
        assert_eq!(mode_four.tuning, None);
        assert_eq!(mode_four.mode, [0, 0, 0, 0]);
    }

    #[test]
    fn sub_55f630_sample_arithmetic_is_exact() {
        let acc = Sub55f630Accumulator::new(4);
        assert_eq!(acc.shift, 4);
        assert_eq!(acc.cell, 16);
        assert_eq!(acc.tile, 256);
        assert_eq!(acc.region, 16);
        assert_eq!(acc.region_area, 256);
        assert_eq!(acc.fixed_bias, 8);
        let sample = acc.sample([17, 34, 51], 11, 7);
        assert_eq!(
            sample,
            Sub55f630Sample {
                error_squared: 110,
                correction_r: 480,
                correction_g: 448,
                correction_b: 416,
                source_offset: 808,
                output_offset: 3215,
            }
        );
        let top = Sub55f630Accumulator::new(7);
        assert_eq!((top.shift, top.cell, top.tile, top.region), (1, 2, 4, 128));
        assert_eq!(top.region_area, 16_384);
        let full = Sub55f630Accumulator::new(0);
        assert_eq!((full.shift, full.cell, full.tile), (8, 256, 65_536));
        let sample = full.sample([255, 128, 0], 0, 0);
        assert_eq!(sample.error_squared, 32_513);
        assert_eq!(sample.correction_r, 512);
        assert_eq!(sample.correction_b, 131_072);
    }

    #[test]
    fn sub_53d060_mismatch_covers_every_compare() {
        let record = Sub53d060Record {
            byte31: 0x11,
            word32: 0x2233,
            byte34: 0x44,
            byte35: 6,
            word38: 0x0102,
        };
        let world = Sub53d060World {
            flag_852edc: 0,
            flag_852ee0: 1,
            flag_7c4b48: 1,
            word_852ee4: 0x0102,
            dword_7c4b50: 0x4422_3311,
        };
        assert!(!sub_53d060_mismatch(&record, &world));
        let mut changed = record;
        changed.byte35 |= 1;
        assert!(sub_53d060_mismatch(&changed, &world));
        let mut changed_world = world;
        changed_world.flag_852ee0 = 0;
        assert!(sub_53d060_mismatch(&record, &changed_world));
        let mut changed_world = world;
        changed_world.flag_7c4b48 = 0;
        assert!(sub_53d060_mismatch(&record, &changed_world));
        let mut changed = record;
        changed.word38 = 0x0102 + 100;
        assert!(!sub_53d060_mismatch(&changed, &world));
        changed.word38 = 0x0102 + 101;
        assert!(sub_53d060_mismatch(&changed, &world));
        let mut changed = record;
        changed.word38 = 0;
        assert!(sub_53d060_mismatch(&changed, &world));
        let mut changed = record;
        changed.byte31 = 0x12;
        assert!(sub_53d060_mismatch(&changed, &world));
        let mut changed = record;
        changed.word32 = 0x2234;
        assert!(sub_53d060_mismatch(&changed, &world));
        let mut changed = record;
        changed.byte34 = 0x45;
        assert!(sub_53d060_mismatch(&changed, &world));
    }

    #[test]
    fn sub_51c0e0_selects_and_respects_camera_states() {
        let mut table = [5, 3];
        let selection = sub_51c0e0_select(1, 100, 150, &mut table, 9, true, [false; 2], [0; 2]);
        assert_eq!(selection.slot, 1);
        assert!(selection.applied);
        assert_eq!(selection.selected, 1);
        assert_eq!(table, [5, 1]);

        let mut table = [5, 3];
        let selection = sub_51c0e0_select(1, 200, 150, &mut table, 9, true, [false; 2], [0; 2]);
        assert_eq!(selection.slot, 0);
        assert_eq!(selection.selected, 0);
        assert_eq!(table, [0, 3]);

        let mut table = [1, 8];
        let selection = sub_51c0e0_select(2, 0, 0, &mut table, 1, true, [false; 2], [0; 2]);
        assert!(!selection.applied);
        assert_eq!(selection.selected, 1);

        let mut table = [5, 3];
        let selection = sub_51c0e0_select(1, 100, 150, &mut table, 9, false, [false; 2], [0; 2]);
        assert!(!selection.applied);
        assert_eq!(table, [5, 3]);

        for state in [3, 4] {
            let mut table = [5, 3];
            let selection =
                sub_51c0e0_select(1, 100, 150, &mut table, 9, true, [false, true], [0, state]);
            assert!(!selection.applied);
            assert_eq!(table, [5, 3]);
        }
        let mut table = [5, 3];
        let selection = sub_51c0e0_select(1, 100, 150, &mut table, 9, true, [false, true], [0, 2]);
        assert!(selection.applied);
        assert_eq!(table, [5, 1]);
    }

    #[test]
    fn sub_5707c0_serialises_the_header_fields() {
        let mut local = [0u8; 136];
        let mut device = [0u8; 164];
        for (index, byte) in device[36..56].iter_mut().enumerate() {
            *byte = 0x10 + index as u8;
        }
        local[84..116].fill(b'A');
        local[116..120].copy_from_slice(&[9, 8, 7, 6]);
        local[120..122].copy_from_slice(&0x1234u16.to_le_bytes());
        local[122..124].copy_from_slice(&0xCDABu16.to_le_bytes());
        local[124..128].copy_from_slice(&0xA1B2_C3D4u32.to_le_bytes());
        local[128..132].copy_from_slice(&0x0102_0304u32.to_le_bytes());
        local[132..136].copy_from_slice(&0x0506_0708u32.to_le_bytes());
        local[80..84].copy_from_slice(&0x5566_7788u32.to_le_bytes());
        device[148..152].copy_from_slice(&0x0102_0304u32.to_le_bytes());
        device[152..154].copy_from_slice(&0x1234u16.to_le_bytes());
        device[154..156].copy_from_slice(&0xBEEFu16.to_le_bytes());
        for (index, byte) in device[156..164].iter_mut().enumerate() {
            *byte = index as u8;
        }
        let packet = sub_5707c0_packet(&local, &device, 0x1122_3344, true);
        assert!(packet.sent);
        assert_eq!(packet.bytes[0..4], [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(packet.bytes[4..24], device[36..56]);
        assert_eq!(packet.bytes[24..28], [1, 2, 3, 4]);
        assert_eq!(packet.bytes[28..30], [0x12, 0x34]);
        assert_eq!(packet.bytes[30..32], [0xBE, 0xEF]);
        assert_eq!(packet.bytes[32..40], [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(packet.bytes[40..72], [b'A'; 32]);
        assert_eq!(packet.bytes[72..76], [9, 8, 7, 6]);
        assert_eq!(packet.bytes[76..78], [0x12, 0x34]);
        assert_eq!(packet.bytes[78..80], [0xCD, 0xAB]);
        assert_eq!(packet.bytes[80..84], [0xA1, 0xB2, 0xC3, 0xD4]);
        assert_eq!(packet.bytes[84..88], [1, 2, 3, 4]);
        assert_eq!(packet.bytes[88..92], [5, 6, 7, 8]);
        assert_eq!(packet.bytes[108..112], [0x55, 0x66, 0x77, 0x88]);

        local[8] = 1;
        let packet = sub_5707c0_packet(&local, &device, 1, false);
        assert!(!packet.sent);
        assert_eq!(packet.bytes, [0u8; 172]);
    }

    #[test]
    fn sub_52ce20_advances_the_stream_window() {
        let mut state = Sub52ce20State {
            code: 1,
            kind: 1,
            limit: 8,
            offset_356: 3,
            offset_72: 0,
            offset_364: 5,
        };
        assert_eq!(
            sub_52ce20_advance(&mut state, 99, false),
            Sub52ce20Outcome::Finalize
        );
        assert_eq!(state.offset_356, 8);
        assert_eq!(state.offset_72, 5);
        assert_eq!(state.code, 3);

        let mut state = Sub52ce20State {
            code: 2,
            kind: 2,
            limit: 100,
            offset_356: 1,
            offset_72: 1,
            offset_364: 10,
        };
        assert_eq!(
            sub_52ce20_advance(&mut state, 12, false),
            Sub52ce20Outcome::Continue
        );
        assert_eq!((state.offset_356, state.offset_72, state.code), (13, 13, 2));
        assert_eq!(
            sub_52ce20_advance(&mut state, 7, false),
            Sub52ce20Outcome::Finalize
        );
        assert_eq!((state.offset_356, state.offset_72, state.code), (20, 20, 3));

        let mut state = Sub52ce20State {
            code: 2,
            kind: 2,
            limit: 100,
            offset_356: 0,
            offset_72: 0,
            offset_364: 10,
        };
        assert_eq!(
            sub_52ce20_advance(&mut state, 10, true),
            Sub52ce20Outcome::Finalize
        );
        assert_eq!(state.code, 3);

        let mut state = Sub52ce20State {
            code: 4,
            kind: 2,
            limit: 100,
            offset_356: 0,
            offset_72: 0,
            offset_364: 1,
        };
        assert_eq!(
            sub_52ce20_advance(&mut state, 3, false),
            Sub52ce20Outcome::Finalize
        );
        assert_eq!((state.offset_356, state.offset_72, state.code), (3, 3, 4));
    }

    #[test]
    fn sub_523b60_and_sub_51da60_packet_lengths() {
        assert_eq!(sub_523b60_packet_len(1, true, 0x1F, 0, false, 1), Some(39));
        assert_eq!(sub_523b60_packet_len(1, true, 0x07, 3, false, 1), Some(39));
        assert_eq!(sub_523b60_packet_len(1, true, 0x07, 0, false, 1), None);
        assert_eq!(sub_523b60_packet_len(1, true, 0x07, 0, true, 2), Some(105));
        assert_eq!(sub_523b60_packet_len(2, true, 0x1F, 0, false, 1), None);
        assert_eq!(sub_523b60_packet_len(1, false, 0x1F, 0, false, 1), None);
        assert_eq!(sub_523b60_packet_len(1, true, 0x06, 0, false, 1), None);

        assert_eq!(
            sub_51da60_packet(true, 0, false, true),
            Sub51da60Packet::Burst33
        );
        assert_eq!(
            sub_51da60_packet(true, 0, false, false),
            Sub51da60Packet::None
        );
        assert_eq!(
            sub_51da60_packet(true, 0, true, true),
            Sub51da60Packet::None
        );
        assert_eq!(
            sub_51da60_packet(false, 0, true, true),
            Sub51da60Packet::None
        );
        assert_eq!(
            sub_51da60_packet(false, 2, false, false),
            Sub51da60Packet::Single6
        );
        assert_eq!(
            sub_51da60_packet(false, 0, false, true),
            Sub51da60Packet::Single6
        );
        assert_eq!(
            sub_51da60_packet(false, 0, false, false),
            Sub51da60Packet::None
        );
        assert_eq!(Sub51da60Packet::Burst33.length(), 33);
        assert_eq!(Sub51da60Packet::Single6.length(), 6);
        assert_eq!(Sub51da60Packet::None.length(), 0);
    }

    #[test]
    fn sub_52d8c0_loops_only_while_state_is_one() {
        let sequence = [1, 0];
        let mut iter = sequence.iter();
        let (steps, state) = sub_52d8c0_drain(1, |_| *iter.next().unwrap_or(&0), 10);
        assert_eq!((steps, state), (2, 0));
        let (steps, state) = sub_52d8c0_drain(1, |_| 1, 3);
        assert_eq!((steps, state), (3, 1));
        let (steps, state) = sub_52d8c0_drain(2, |_| 1, 3);
        assert_eq!((steps, state), (0, 2));
        assert!(sub_52d8c0_continue(1));
        assert!(!sub_52d8c0_continue(0));
        assert!(!sub_52d8c0_continue(2));
    }

    #[test]
    fn sub_55bed0_and_sub_580620_apply_defaults() {
        assert_eq!(
            sub_55bed0_defaults(true, false, true, 0, 0),
            (true, true, 640, 480)
        );
        assert_eq!(
            sub_55bed0_defaults(true, false, true, 800, 0),
            (true, true, 800, 480)
        );
        assert_eq!(
            sub_55bed0_defaults(true, false, false, 0, 0),
            (true, true, 0, 0)
        );
        assert_eq!(
            sub_55bed0_defaults(false, true, true, 0, 0),
            (false, true, 0, 0)
        );
        assert_eq!(
            sub_55bed0_defaults(false, false, true, 0, 0),
            (false, false, 0, 0)
        );

        assert_eq!(
            sub_580620_bootstrap(0, 0, 0, false, true, true),
            (640, 480, 1)
        );
        assert_eq!(
            sub_580620_bootstrap(0, 0, 0, false, true, false),
            (640, 480, 0)
        );
        assert_eq!(
            sub_580620_bootstrap(7, 0, 0, false, true, true),
            (640, 480, 7)
        );
        assert_eq!(
            sub_580620_bootstrap(0, 800, 600, true, false, true),
            (800, 600, 1)
        );
        assert_eq!(
            sub_580620_bootstrap(0, 800, 600, false, false, true),
            (800, 600, 0)
        );
    }

    #[test]
    fn sub_5576b0_retries_and_delivers_until_zero() {
        let mut results = std::collections::VecDeque::from([(1i32, false), (1, true), (0, false)]);
        let mut delivered = 0usize;
        let (attempts, last) = sub_5576b0_retry(
            true,
            true,
            |_, _| results.pop_front().unwrap_or((0, false)),
            |_, _, _| delivered += 1,
            [0u8; 20],
            10,
        );
        assert_eq!((attempts, last, delivered), (3, 0, 2));
        let (attempts, _) = sub_5576b0_retry(
            false,
            true,
            |_, _| (1, false),
            |_, _, _| panic!("no delivery expected"),
            [0u8; 20],
            10,
        );
        assert_eq!(attempts, 0);
        let (attempts, _) = sub_5576b0_retry(
            true,
            false,
            |_, _| (1, false),
            |_, _, _| panic!("no delivery expected"),
            [0u8; 20],
            10,
        );
        assert_eq!(attempts, 0);
        let (attempts, _) =
            sub_5576b0_retry(true, true, |_, _| (1, false), |_, _, _| {}, [0u8; 20], 4);
        assert_eq!(attempts, 4);
    }

    #[test]
    fn sub_556540_clamp_and_seeds() {
        let table = sub_556540_clamp_table();
        assert_eq!(table[128], 0);
        assert_eq!(table[192], 0);
        assert_eq!(table[255], 63);
        assert_eq!(table[0], 64);
        assert_eq!(table[63], 127);
        assert_eq!(table[64], 127);
        assert_eq!(table[126], 127);
        assert_eq!(table[127], -1);
        let (primary, secondary, third) = sub_556540_seeds();
        assert_eq!(primary[0], 15);
        assert_eq!(primary[1], 0);
        assert_eq!(primary[2..9], [31; 7]);
        assert_eq!(secondary, [47; 8]);
        assert_eq!(third, [63; 128]);
    }

    #[test]
    fn sub_5696a8_and_tapi_retry_decisions() {
        let mut table = Sub5696a8Table::default();
        assert!(table.set(7, 2));
        assert_eq!(table.entries, vec![0, 0, 7]);
        assert!(table.set(9, 0));
        assert_eq!(table.entries, vec![9, 0, 7]);
        let len = table.entries.len();
        assert!(!table.set(1, -1));
        assert_eq!(table.entries.len(), len);
        assert_eq!(sub_5696a8_stdio_code(0), Some(0xFFFF_FFF6));
        assert_eq!(sub_5696a8_stdio_code(1), Some(0xFFFF_FFF5));
        assert_eq!(sub_5696a8_stdio_code(2), Some(0xFFFF_FFF4));
        assert_eq!(sub_5696a8_stdio_code(3), None);

        assert_eq!(sub_55ed20_outcome(5, 0, 240), Sub55ed20Outcome::Error(5));
        assert_eq!(sub_55ed20_outcome(0, 240, 240), Sub55ed20Outcome::Done);
        assert_eq!(sub_55ed20_outcome(0, 241, 240), Sub55ed20Outcome::Retry);
        assert_eq!(sub_55ef20_outcome(5, 0), Sub55ed20Outcome::Error(-1));
        assert_eq!(sub_55ef20_outcome(0, 24), Sub55ed20Outcome::Done);
        assert_eq!(sub_55ef20_outcome(0, 25), Sub55ed20Outcome::Retry);
    }

    #[test]
    fn sub_52e460_walks_the_stream_chain() {
        let nodes = [
            Sub52e460Node {
                next: Some(1),
                kind: 0,
                value: 30,
            },
            Sub52e460Node {
                next: Some(2),
                kind: 0,
                value: 40,
            },
            Sub52e460Node {
                next: None,
                kind: 1,
                value: 222,
            },
            Sub52e460Node {
                next: Some(4),
                kind: 1,
                value: 50,
            },
        ];
        assert_eq!(sub_52e460_walk(0, 99, 10, &nodes, |_, _, _| false), 1);
        assert_eq!(sub_52e460_walk(0, 99, 10, &nodes, |_, _, _| true), 0);
        assert_eq!(sub_52e460_walk(2, 99, 10, &nodes, |_, _, _| false), 2);
        assert_eq!(
            sub_52e460_walk(0, 99, 10, &nodes, |_, next, _| next == 40),
            0
        );
    }

    #[test]
    fn sub_53ad70_scheduling_tree() {
        let gated = sub_53ad70_decide(false, 13, true, true, 50, 7, false);
        assert!(gated.gated);
        assert!(!gated.finished);
        let failed_first = sub_53ad70_decide(true, 13, false, true, 50, 7, false);
        assert!(!failed_first.finished);
        assert_eq!(failed_first.clock, 0);
        let failed_third = sub_53ad70_decide(true, 13, true, false, 50, 7, false);
        assert_eq!(failed_third.clock, -1);
        assert!(!failed_third.finished);
        let cleared = sub_53ad70_decide(true, 13, true, true, -1, 7, false);
        assert!(cleared.cap_cleared);
        assert!(!cleared.finished);
        let done = sub_53ad70_decide(true, 13, true, true, 50, 7, false);
        assert!(done.finished);
        assert!(done.special);
        assert_eq!(done.clock, 57);
        assert_eq!(done.table_added, 7);
        let two = sub_53ad70_decide(true, 13, true, true, 50, 7, true);
        assert!(two.special);
        assert_eq!(two.clock, 57);
    }

    #[test]
    fn sub_512f40_523ca0_566e30_record_helpers() {
        assert_eq!(sub_512f40_dump_count(2, 5, true), 5);
        assert_eq!(sub_512f40_dump_count(2, 5, false), 2);
        assert_eq!(sub_512f40_record_bytes(0, 0), 124);
        assert_eq!(sub_512f40_record_bytes(0, 8), 124);
        assert_eq!(sub_512f40_record_bytes(1, 0), 124);
        assert_eq!(sub_512f40_record_bytes(1, 8), 132);

        let mut table = vec![0u32; 21];
        table[SUB_523CA0_SLOT_DWORDS] = 5;
        assert!(!sub_523ca0_accepts(1, 4, &table));
        assert!(sub_523ca0_accepts(1, 5, &table));
        assert!(sub_523ca0_accepts(2, 100, &table));
        assert!(!sub_523ca0_accepts(3, 100, &table));
        assert_eq!(sub_523ca0_broadcast(2, true, 1, 4), vec![1, 3]);
        assert!(sub_523ca0_broadcast(2, true, 2, 4).is_empty());
        assert!(sub_523ca0_broadcast(2, false, 1, 4).is_empty());
        assert!(sub_523ca0_broadcast(2, true, 1, 1).is_empty());

        assert_eq!(sub_566e30_teardown(3, &[true, false, true]), (2, 32));
        assert_eq!(sub_566e30_teardown(5, &[true]), (1, 32));
        assert_eq!(sub_566e30_teardown(0, &[]), (0, 32));
    }

    #[test]
    fn sub_518bd0_5159c0_52fb30_55d160_helpers() {
        let plan = sub_518bd0_plan(true, 7, 9);
        assert!(plan.name_from_arg);
        assert_eq!((plan.field_8528cc, plan.field_8528d0), (7, 7));
        assert!(plan.registered);
        let plan = sub_518bd0_plan(false, 7, 9);
        assert!(!plan.name_from_arg);
        assert_eq!((plan.field_8528cc, plan.field_8528d0), (9, 7));

        let mut dst = [0u8; 16];
        assert_eq!(sub_5159c0_copy_name(&mut dst, b"A\0tail"), Some(2));
        assert_eq!(&dst[..2], b"A\0");
        let mut dst = [0u8; 16];
        assert_eq!(sub_5159c0_copy_name(&mut dst, b"AB\0"), Some(3));
        assert_eq!(&dst[..3], b"AB\0");
        let mut tiny = [0u8; 1];
        assert_eq!(sub_5159c0_copy_name(&mut tiny, b"AB"), None);
        assert_eq!(SUB_5159C0_REGISTRATION_SHAPE, (2, 12, 3));

        assert_eq!(
            sub_52fb30_descriptor(0x12, 0xAB),
            [0x12, 0xAB, 0, 0, 0x12, 0, 0, 0]
        );
        assert_eq!(SUB_52FB30_SAMPLE_PRECISION, 16);

        assert_eq!(
            sub_55d160_split(b"abc|def"),
            Some((&b"abc"[..], &b"def"[..]))
        );
        assert_eq!(sub_55d160_split(b"|x"), Some((&b""[..], &b"x"[..])));
        assert_eq!(sub_55d160_split(b"abc\0|"), None);
        assert_eq!(sub_55d160_split(b"abc"), None);
        assert!(sub_55d160_cleanup_needed(true, false));
        assert!(!sub_55d160_cleanup_needed(true, true));
        assert!(!sub_55d160_cleanup_needed(false, false));
    }

    #[test]
    fn sub_519140_54516f_55b700_55d730_helpers() {
        assert_eq!(
            sub_519140_command(Some(b"C:\\game\0junk"), b" -leave\0"),
            Some(b"C:\\game -leave".to_vec())
        );
        assert_eq!(sub_519140_command(None, b" -leave\0"), None);
        assert_eq!(
            sub_519140_command(Some(b"run\0"), b" -x"),
            Some(b"run -x".to_vec())
        );
        assert_eq!(SUB_519140_WINEXEC_SHOW, 4);

        assert_eq!(
            sub_54516f_record(true, 0x1A2B, 0x3C4D, 2, b"X\0"),
            Some(b"  X  1A2B3C4D\n".to_vec())
        );
        assert_eq!(sub_54516f_record(false, 0, 0, 0, b"X\0"), None);
        assert_eq!(
            sub_54516f_record(true, 0, 2, 0, b"n"),
            Some(b"n  02\n".to_vec())
        );

        let record = sub_55b700_build(
            10,
            5,
            3,
            |a, b| a + b,
            || 7,
            |value| value * 2,
            |a, b, c, d, e| a + b + c + d + e,
        );
        assert_eq!(record, [10, 5, 7, 15, 43]);

        assert_eq!(sub_55d730_size(0), 64);
        assert_eq!(sub_55d730_size(10), 10);
        assert_eq!(sub_55d730_iterations(480, 48), 10);
        assert_eq!(sub_55d730_iterations(100, 48), 2);
        assert_eq!(sub_55d730_iterations(100, 0), 0);
    }

    #[test]
    fn sub_544a40_574aa0_5776b0_558680_helpers() {
        assert_eq!(sub_544a40_path(true, true, true, 0), Sub544a40Path::Short);
        assert_eq!(
            sub_544a40_path(true, true, false, 2),
            Sub544a40Path::Full { migrate: true }
        );
        assert_eq!(
            sub_544a40_path(true, true, false, 3),
            Sub544a40Path::Full { migrate: false }
        );
        assert_eq!(
            sub_544a40_path(false, true, false, 0),
            Sub544a40Path::Direct
        );
        assert_eq!(
            sub_544a40_path(true, false, false, 0),
            Sub544a40Path::Direct
        );

        assert_eq!(
            sub_574aa0_plan(16, 50, 0, 100),
            Sub574aa0Plan { size: 64, a2: 0 }
        );
        assert_eq!(
            sub_574aa0_plan(32, 50, 0, 40),
            Sub574aa0Plan { size: 40, a2: -10 }
        );

        assert_eq!(sub_5776b0_stack_size(0), 0);
        assert_eq!(sub_5776b0_stack_size(12), 0);
        assert_eq!(sub_5776b0_stack_size(-24), 0x00FF_FFFC);

        let accepted = sub_558680_frame(2, [0x01, 0x04], 1000);
        assert!(accepted.accepted);
        assert!(!accepted.error);
        assert_eq!(accepted.wanted, 262);
        let rejected = sub_558680_frame(2, [0x01, 0x04], 100);
        assert!(!rejected.accepted);
        assert!(rejected.error);
        assert_eq!(rejected.wanted, 262);
        let short = sub_558680_frame(1, [0, 0], 100);
        assert!(!short.accepted);
        assert!(short.error);
        assert_eq!(sub_558680_frame(0, [0, 0], 100).error, true);
    }

    #[test]
    fn sub_50ba00_5131b0_52f560_576870_505970_525be0_tables() {
        assert!(sub_50ba00_gate(true, 1));
        assert!(!sub_50ba00_gate(true, 14));
        assert!(!sub_50ba00_gate(true, 0));
        assert!(!sub_50ba00_gate(false, 1));
        assert!(sub_50ba00_gate(true, 0x0F));
        assert_eq!(sub_50ba00_clamp(-1.0, 4.0), 0.0);
        assert_eq!(sub_50ba00_clamp(2.5, 4.0), 2.5);
        assert_eq!(sub_50ba00_clamp(9.0, 4.0), 4.0);
        assert_eq!(
            (SUB_50BA00_SMALL_LIMIT_BITS as u32).to_be_bytes(),
            [0x3F, 0x66, 0x66, 0x66]
        );

        assert!(sub_5131b0_plan(Some(5), 5).early_out);
        let plan = sub_5131b0_plan(Some(5), 9);
        assert!(!plan.early_out);
        assert!(plan.clear_state);
        assert_eq!(plan.mode_arg, 0);
        assert!(plan.special_after);
        let plan = sub_5131b0_plan(None, 31);
        assert!(!plan.clear_state);
        assert_eq!(plan.mode_arg, 31);
        assert!(!plan.special_after);

        assert_eq!(sub_52f560_resolution(399), ("320.ffn", 1));
        assert_eq!(sub_52f560_resolution(400), ("640.ffn", 0));

        assert_eq!(
            sub_576870_plan(0, 5, 0, false),
            Sub576870Plan {
                fanout: 6,
                buffer_size: 544,
                allocate: true
            }
        );
        assert_eq!(
            sub_576870_plan(10, 5, 1, true),
            Sub576870Plan {
                fanout: 10,
                buffer_size: 290,
                allocate: false
            }
        );
        assert_eq!(sub_576870_plan(2, 7, 0, false).fanout, 7);

        let mut table = [0i32; 44];
        for (index, value) in table.iter_mut().enumerate() {
            *value = index as i32;
        }
        assert_eq!(sub_505970_label_value(0, &table), Some(37));
        assert_eq!(sub_505970_label_value(1, &table), Some(38));
        assert_eq!(sub_505970_label_value(2, &table), Some(39));
        assert_eq!(sub_505970_label_value(3, &table), Some(40));
        assert_eq!(sub_505970_label_value(4, &table), None);

        assert!(sub_525be0_percent_gate(70));
        assert!(!sub_525be0_percent_gate(71));
        assert_eq!(sub_525be0_choice(8, 0, 0), 8);
        assert_eq!(sub_525be0_choice(8, 0, 1), 9);
        assert_eq!(sub_525be0_choice(5, 0, 0), 5);
        assert_eq!(sub_525be0_choice(1, 70, 0), 1);
        assert_eq!(sub_525be0_choice(1, 71, 0), 10);
    }
}
