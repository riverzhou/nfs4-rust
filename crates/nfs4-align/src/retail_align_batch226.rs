//! Retail 4.50 alignment batch 226.
//!
//! The 34 target functions below are selected from `docs/data/function_inventory.json`
//! with `status == "untouched"`, `is_lib == false`, `is_thunk == false` and
//! `decompiled_ok == true`.  A global token scan of `docs/FUNCTION_ALIGNMENT.md`,
//! `crates/**/*.rs` and the pending `build/recon/ledger_snippets/*.md` files
//! found no existing use of these names.  The preferred `0x401000..0x480000`
//! window had no clean names left; every clean untouched name lives in
//! `0x500000..0x58E000`.  This batch's actual EA span is
//! `0x00510270..0x005877E0`.
//!
//! The native functions read/write 2000s-era Windows structures by byte
//! offset.  Here the same fields are named Rust fields; callbacks into
//! un-modelled external code are explicit closures or arena records.  Every
//! test pins the decompiled constants, masks and field offsets numerically.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// sub_510270: 7680-tick command cooldown and cached-probe comparison
// ---------------------------------------------------------------------------

/// Fields read from the object passed in `eax` by `sub_510270`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProbeObject {
    pub byte_36: u8,
    pub dword_40: u32,
    pub dword_44: u32,
    pub dword_48: u32,
    pub dword_52: u32,
}

/// Globals compared against the object in `sub_510270`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProbeGlobals {
    pub byte_852e6c: u8,
    pub dword_852e70: u32,
    pub dword_852e48: u32,
    pub dword_852e3c: u32,
    pub dword_852e54: u32,
}

/// Mutable cache globals of `sub_510270`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProbeClock {
    pub gate_852e34: i32,
    pub now_9e6d54: u32,
    pub last_828fc8: u32,
    pub value_852960: i32,
    pub stored_85356c: i32,
}

/// `sub_510270` (`0x00510270`): if enabled and 7680 ticks elapsed, publish a
/// command through `sub_517360(context, &dword_85356C)`.  Then compare five
/// fields of the object with the cached globals and return their XOR (0 when
/// equal) or 1.
pub fn sub_510270(
    context: i32,
    object: &ProbeObject,
    clock: &mut ProbeClock,
    globals: &ProbeGlobals,
    mut on_command: impl FnMut(i32, i32),
) -> i32 {
    if clock.gate_852e34 == 0 {
        return 0;
    }
    if clock.last_828fc8.wrapping_add(7680) <= clock.now_9e6d54 {
        clock.last_828fc8 = clock.now_9e6d54;
        clock.stored_85356c = clock.value_852960;
        on_command(context, clock.stored_85356c);
    }
    if globals.dword_852e70 == object.dword_40
        && globals.byte_852e6c == object.byte_36
        && globals.dword_852e48 == object.dword_52
        && globals.dword_852e3c == object.dword_48
        && globals.dword_852e54 == object.dword_44
    {
        (globals.dword_852e54 ^ object.dword_44) as i32
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// sub_523E90: commit a received race event to one racer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RaceEventRacer {
    pub field_540: u32,
    pub field_544: u32,
    pub field_560: u32,
    pub field_684: u32,
    pub byte_1135: u8,
}

/// `sub_523E90` (`0x00523E90`): when the network race path is enabled and not
/// in mode 2, broadcast the packet to all other players (`sub_4FB400`), then
/// copy the event fields into the target racer (677..684=3, 544=packet+2,
/// 540=multiplier*tick, 560=packet+6, 1135=1).  Returns the racer index.
pub fn sub_523e90(
    packet: &[u8; 10],
    racers: &mut [RaceEventRacer],
    multiplier_7c4cec: u32,
    tick_65a9d0: u32,
    enabled_82650c: bool,
    mode_82651c: i32,
    player_count: usize,
    broadcast_targets: &[u32],
    mut on_broadcast: impl FnMut(u32, &[u8; 10]),
) -> usize {
    let target = packet[1] as usize;
    if enabled_82650c && mode_82651c != 2 {
        for i in 1..player_count {
            if target != i {
                let who = broadcast_targets.get(i).copied().unwrap_or(i as u32);
                on_broadcast(who, packet);
            }
        }
    }
    let pkt_time = u32::from_le_bytes([packet[2], packet[3], packet[4], packet[5]]);
    let pkt_value = u32::from_le_bytes([packet[6], packet[7], packet[8], packet[9]]);
    let racer = &mut racers[target];
    racer.field_684 = 3;
    racer.field_544 = pkt_time;
    racer.field_540 = multiplier_7c4cec.wrapping_mul(tick_65a9d0);
    racer.field_560 = pkt_value;
    racer.byte_1135 = 1;
    target
}

// ---------------------------------------------------------------------------
// sub_52A2D0: timed queue advance/compaction
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimedQueue {
    pub keys: [u32; 16],
    pub values: [u32; 16],
    pub count: u32,
    pub slots_56: u32,
    pub arg_54: u32,
    pub arg_55: u32,
    pub arg_5: u32,
}

/// `sub_52A2D0` (`0x0052A2D0`): find the last queue entry whose key is <= now,
/// call `sub_53E370(value, arg54, arg55, arg5)`, rotate the remaining queue by
/// exactly the decompiled index arithmetic, and subtract `i` from the count.
pub fn sub_52a2d0(
    queue: &mut TimedQueue,
    now: u32,
    mut on_select: impl FnMut(u32, u32, u32, u32),
) -> bool {
    if queue.count == 0 {
        return false;
    }
    if now < queue.keys[0] {
        return false;
    }
    let count = queue.count as usize;
    let mut i = 1usize;
    while i < count && now >= queue.keys[i] {
        i += 1;
    }
    on_select(queue.values[i], queue.arg_54, queue.arg_55, queue.arg_5);
    // The second loop copies key[j] = key[i+j], value[j+1] = value[i+j+1],
    // and saves the overwritten value[j+1] into value[i+j+1].
    let mut j = 0usize;
    while (queue.slots_56 as usize).saturating_sub(i) > j {
        let saved = queue.values[j + 1];
        queue.keys[j] = queue.keys[i + j];
        if i + j + 1 < queue.values.len() {
            queue.values[j + 1] = queue.values[i + j + 1];
            queue.values[i + j + 1] = saved;
        }
        j += 1;
    }
    queue.count -= i as u32;
    true
}

// ---------------------------------------------------------------------------
// sub_549FC8: timeout/predicate check over a 44-byte statistic record
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeoutRecord {
    pub field_16: u32,
    pub limit_40: i16,
}

/// `sub_549FC8` (`0x00549FC8`): record field+16 must be non-zero.  A negative
/// signed limit at +40 leaves the predicate true.  Otherwise the rate from
/// `sub_52E300` is capped at 4,000,000 (0x3D0900) and `1000*rate/field16`
/// must be below the limit; equal/exceeded or status 2 clears the limit.
pub fn sub_549fc8(
    record: &mut TimeoutRecord,
    rate: u32,
    status_callback: impl FnOnce() -> u8,
) -> bool {
    if record.field_16 == 0 {
        return false;
    }
    if record.limit_40 >= 0 {
        if record.limit_40 == 0 {
            return false;
        }
        let mut rate = rate;
        if rate > 0x3D0900 {
            rate = 4_000_000;
        }
        if (1000u32.wrapping_mul(rate) / record.field_16) as i32 >= record.limit_40 as i32 {
            record.limit_40 = 0;
            return false;
        }
        if status_callback() == 2 {
            record.limit_40 = 0;
            return false;
        }
    }
    true
}

fn read_u16_le(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

// ---------------------------------------------------------------------------
// sub_555150: convert 128-byte samples to callback integers
// ---------------------------------------------------------------------------

/// `sub_555150` (`0x00555150`): run `a1` iterations over 32-float samples; each
/// emits the six integer call arguments derived from lanes 0,1,7,6,14,23.  The
/// subtraction operand uses the unsigned reinterpretation of the truncated
/// integer lane, exactly as the decompiled `(double)(unsigned int)(int)`.
pub fn sub_555150(
    sample_count: i32,
    samples: &[[f32; 32]],
    mut on_emit: impl FnMut(i32, i32, i32, i32, i32, i32),
) -> i32 {
    let count = sample_count.max(0) as usize;
    for sample in samples.iter().take(count) {
        let s = sample;
        let int6 = s[6] as i32;
        let int7 = s[7] as i32;
        let v8 = (f64::from(s[14]) - f64::from(int6 as u32)) as f32;
        let v9 = (f64::from(s[23]) - f64::from(int7 as u32)) as f32;
        on_emit(
            s[0] as i32,
            s[1] as i32,
            s[7] as i32,
            int6,
            v8 as i32,
            v9 as i32,
        );
    }
    1
}

// ---------------------------------------------------------------------------
// sub_5562A0 / sub_556320: 8-slot handle table
// ---------------------------------------------------------------------------

/// `sub_5562A0` (`0x005562A0`): insert a handle into the first empty slot of
/// an 8-entry table unless it is already present.  The critical-section calls
/// are represented by the caller's lock discipline.
pub fn sub_5562a0(table: &mut [u32; 8], handle: u32) {
    let mut first_empty: Option<usize> = None;
    for (i, slot) in table.iter().enumerate() {
        let duplicate = *slot != 0 || first_empty.is_some();
        if duplicate {
            if *slot == handle {
                return;
            }
        } else {
            first_empty = Some(i);
        }
    }
    if let Some(i) = first_empty {
        table[i] = handle;
    }
}

/// `sub_556320` (`0x00556320`): remove `handle` from the 8-entry table by
/// shifting later entries one slot left and zeroing slot 7.  If the table is
/// now entirely zero, call `sub_5561E0` (the `on_empty` closure) and return it.
pub fn sub_556320(table: &mut [u32; 8], handle: u32, mut on_empty: impl FnMut()) {
    if let Some(index) = table.iter().position(|&v| v == handle) {
        for i in index..7 {
            table[i] = table[i + 1];
        }
        table[7] = 0;
    }
    if table.iter().all(|&v| v == 0) {
        on_empty();
    }
}

// ---------------------------------------------------------------------------
// sub_556F40: handler chain with default fallback for small commands
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum HandlerSlot {
    WithCallback(fn(u32, i32) -> i32),
    FallbackOnly,
}

/// `sub_556F40` (`0x00556F40`): iterate the registered handlers.  A handler
/// with a callback (`entry+4 != 0`) is always called; a null callback invokes
/// the default closure only when `a3 <= 0x20`.  Stop as soon as a result is 0.
pub fn sub_556f40(
    handlers: &[HandlerSlot],
    a1: &mut dyn FnMut() -> i32,
    a2: i32,
    a3: u32,
    mut on_visit: impl FnMut(usize),
) -> i32 {
    let mut result = 1;
    for (index, slot) in handlers.iter().enumerate() {
        if result == 0 {
            break;
        }
        match *slot {
            HandlerSlot::WithCallback(f) => result = f(a3, a2),
            HandlerSlot::FallbackOnly if a3 <= 0x20 => result = a1(),
            HandlerSlot::FallbackOnly => {}
        }
        on_visit(index);
    }
    result
}

// ---------------------------------------------------------------------------
// sub_557650 / sub_5577B0 / sub_557870 / sub_5579B0: job slot bookkeeping
// ---------------------------------------------------------------------------

/// `sub_557650` (`0x00557650`): find the first of `count` 32-byte job records
/// whose handle field equals `a1` and for which `sub_5572A0(handle, 32*k)` is
/// true.  Returns `None` for the decompiled -1.
pub fn sub_557650(
    handle: u32,
    handles: &[u32],
    mut check: impl FnMut(u32, u32) -> bool,
) -> Option<usize> {
    if handles.is_empty() {
        return None;
    }
    for (k, &h) in handles.iter().enumerate() {
        if h == handle && check(h, 32 * k as u32) {
            return Some(k);
        }
    }
    None
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TargetJobState {
    pub has_field4: bool,
    pub field44: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobControl {
    pub field3: i32,
    pub field10: i32,
    pub field19: i32,
    pub field76: i32,
    pub payload5: [u32; 5],
}

/// `sub_5577B0` (`0x005577B0`): if the target has a
/// non-zero `+4`, call its prepare hook (`target+12` vtable +88), append a
/// 32-byte record `[job, target, payload[0..5]]`, increment target+44 and set
/// job+19 to -1.  Otherwise set job+19 to 0 and return it.
pub fn sub_5577b0(
    job_id: u32,
    target_id: u32,
    a2: i32,
    target: &mut TargetJobState,
    slots: &mut Vec<[u32; 8]>,
    job: &mut JobControl,
    mut on_prepare: impl FnMut(&mut [u32; 5]),
    mut on_enter_lock: impl FnMut(),
) -> i32 {
    job.field3 = a2;
    if target.has_field4 {
        on_prepare(&mut job.payload5);
        on_enter_lock();
        let mut record = [0u32; 8];
        record[0] = job_id;
        record[1] = target_id;
        record[2..7].copy_from_slice(&job.payload5);
        slots.push(record);
        target.field44 += 1;
        job.field19 = -1;
    } else {
        job.field19 = 0;
    }
    job.field19
}

/// `sub_557870` (`0x00557870`): remove the job whose id is in slot+0 from the
/// 32-byte records, shift later records left, decrement target+44, call the
/// release hook (`target+12` vtable +88) and clear job+76.  If the target has
/// no active field+4/+44, only clear job+76.
pub fn sub_557870(
    job_id: u32,
    target: &mut TargetJobState,
    slots: &mut Vec<[u32; 8]>,
    job: &mut JobControl,
    mut on_release: impl FnMut(),
) -> i32 {
    if target.has_field4 && target.field44 != 0 {
        if let Some(index) = slots.iter().position(|r| r[0] == job_id) {
            slots.remove(index);
        }
        target.field44 = target.field44.wrapping_sub(1);
        on_release();
        job.field76 = 0;
        return 1;
    }
    job.field76 = 0;
    1
}

/// `sub_5579B0` (`0x005579B0`): pump a job's 20-byte payload through the send
/// callback and the completion callback until either send returns 0 or the
/// completion reports non-zero.  A non-zero completion count only upgrades
/// job+19 when that field is already non-zero; a zero count clears job+10.
pub fn sub_5579b0(
    job: &mut JobControl,
    a2: i32,
    a3: i32,
    mut send: impl FnMut(&[u8; 20], i32, i32) -> i32,
    mut complete: impl FnMut(&[u8; 20], i32, i32) -> (i32, i32),
) -> i32 {
    let mut last_sent = 0;
    let mut payload = [0u8; 20];
    for (i, word) in job.payload5.iter().enumerate() {
        payload[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    loop {
        let sent = send(&payload, a2, a3);
        last_sent = sent;
        if sent == 0 {
            break;
        }
        let (more, count) = complete(&payload, a2, sent);
        if count != 0 {
            if more != 0 && job.field19 != 0 {
                job.field19 = 1;
            }
        } else {
            job.field10 = 0;
        }
        if more != 0 {
            break;
        }
    }
    last_sent
}

// ---------------------------------------------------------------------------
// sub_567CFC: fixed-point tuning row calculation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TuningRow {
    /// Raw dword at +90: low 16 bits are the center-enable flag, high 16
    /// bits are the signed base value.
    pub raw_90: u32,
    /// Raw dword at +88: high 16 bits center gain, low 16 bits note gain.
    pub gain_88: u32,
    /// High byte of dword +44, used as a signed table index when no table is
    /// supplied by the +76 pointer.
    pub raw_44_high: u8,
    pub center_lookup: Option<usize>,
    pub center_index_delta: usize, // signed delta folded into the table index
    pub center_table: Vec<i8>,
    pub note_lookup: Option<usize>,
    pub note_index: usize,
    pub note_table: Vec<i8>,
    pub word_94: u16,
    pub word_96: u16,
    pub word_98: u16,
}

/// `sub_567CFC` (`0x00567CFC`): compute (and cache) the tuned signed sample at
/// +94 from the base value, optional center adjustment (`(gain*(delta-64))>>6`)
/// and optional note adjustment; then return `(word96*word94)>>12` and store it
/// at +98.
pub fn sub_567cfc(row: &mut TuningRow, mut map_signed: impl FnMut(i32) -> i32) -> u16 {
    if row.word_94 == 0 {
        let mut value = (row.raw_90 as i32) >> 16;
        if (row.raw_90 & 0xFFFF) != 0 {
            let index = match row.center_lookup {
                Some(base) => base + row.center_index_delta,
                None => (row.raw_44_high as i8) as i32 as usize,
            };
            let sample = if row.center_lookup.is_some() {
                let table_index = base_index(row.center_lookup.unwrap(), row.center_index_delta);
                row.center_table.get(table_index).copied().unwrap_or(0) as i32
            } else {
                let _ = index;
                // With no +76 pointer the decompiler uses the signed top byte directly.
                (row.raw_44_high as i8) as i32
            };
            let center_gain = (row.gain_88 as i32) >> 16;
            value = value.wrapping_add((center_gain * (sample - 64)) >> 6);
        }
        if let Some(base) = row.note_lookup {
            let index = base + row.note_index;
            let sample = row.note_table.get(index).copied().unwrap_or(0) as i32;
            let note_gain = (row.gain_88 as u16 as i16) as i32;
            value = value.wrapping_add(((sample - 64) * note_gain) >> 6);
        }
        row.word_94 = map_signed(value) as u16;
    }
    let result = ((row.word_96 as u32 * row.word_94 as u32) >> 12) as u16;
    row.word_98 = result;
    result
}

fn base_index(base: usize, delta: usize) -> usize {
    base.wrapping_add(delta)
}

// ---------------------------------------------------------------------------
// sub_576510 / sub_576540 / sub_576C20 / sub_576C50: packet field codecs
// ---------------------------------------------------------------------------

/// `sub_576510` (`0x00576510`): zero bytes [2,3], call the encoder, store the
/// low byte at +3 and the next byte at +2, and return the signed shift `>>8`.
pub fn sub_576510(
    buffer: &mut [u8; 6],
    a2: i32,
    mut encode: impl FnMut(&[u8; 6], i32) -> i32,
) -> i32 {
    buffer[3] = 0;
    buffer[2] = buffer[3];
    let encoded = encode(buffer, a2);
    buffer[3] = encoded as u8;
    buffer[2] = (encoded >> 8) as u8;
    encoded >> 8
}

/// `sub_576540` (`0x00576540`): encode through `sub_576510` and report whether
/// the 16-bit little-endian field at +2 stayed unchanged.
pub fn sub_576540(buffer: &mut [u8; 6], a2: i32, encode: impl FnMut(&[u8; 6], i32) -> i32) -> bool {
    let old = read_u16_le(buffer, 2);
    sub_576510(buffer, a2, encode);
    old == read_u16_le(buffer, 2)
}

/// `sub_576C20` (`0x00576C20`): the same codec for bytes [4,5], returning the
/// signed `>>8` of the encoder result.
pub fn sub_576c20(
    buffer: &mut [u8; 6],
    a2: i32,
    mut encode: impl FnMut(&[u8; 6], i32) -> i32,
) -> i32 {
    buffer[5] = 0;
    buffer[4] = buffer[5];
    let encoded = encode(buffer, a2);
    buffer[5] = encoded as u8;
    buffer[4] = (encoded >> 8) as u8;
    encoded >> 8
}

/// `sub_576C50` (`0x00576C50`): encode through `sub_576C20` and compare the
/// 16-bit field at +4 before/after.
pub fn sub_576c50(buffer: &mut [u8; 6], a2: i32, encode: impl FnMut(&[u8; 6], i32) -> i32) -> bool {
    let old = read_u16_le(buffer, 4);
    sub_576c20(buffer, a2, encode);
    old == read_u16_le(buffer, 4)
}

// ---------------------------------------------------------------------------
// sub_5771D0 / sub_5799D0 / sub_579C5C: small state machines
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PumpState {
    pub cooldown: i32,
    pub target_field4: u32,
    pub items: Vec<i32>,
}

/// `sub_5771D0` (`0x005771D0`): decrement a cooldown if positive; when it
/// reaches zero and the target queue is non-empty, pop one item and call
/// `sub_576D20(target, item)`.  A zero return clears target+4.  Always returns
/// 1.  Allocation failures (decompiled returns from missing registers) are not
/// part of this arithmetic path.
pub fn sub_5771d0(
    job: &mut JobControl,
    target: &mut PumpState,
    mut on_item: impl FnMut(i32) -> bool,
) -> i32 {
    if job.field10 > 0 {
        job.field10 -= 1;
    }
    if job.field10 > 0 {
        return 1;
    }
    if target.items.is_empty() {
        return 1;
    }
    let item = target.items.remove(0);
    if !on_item(item) {
        target.target_field4 = 0;
    }
    1
}

/// The `read_signed_be` signed big-endian integer reader used by `sub_5799D0`.
pub fn read_signed_be(bytes: &[u8], count: usize) -> i32 {
    let mut i: u32 = 0;
    for &b in bytes.iter().take(count) {
        i = (i << 8) | b as u32;
    }
    let mut value = i as i32;
    if count == 1 && value > 127 {
        value -= 256;
    } else if count == 2 && value > 0x7FFF {
        value -= 0x10000;
    } else if count == 3 && value > 0x7FFFFF {
        value -= 0x1000000;
    }
    value
}

/// State of the decompressed-instruction cursor used by `sub_5799D0`.
#[derive(Clone, Debug)]
pub struct TokenStream<'a> {
    pub bytes: &'a [u8],
    pub pos: usize,
}

/// One parsed token: opcode, signed immediate, and the payload slice start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub opcode: u8,
    pub value: i32,
    pub payload_start: usize,
}

/// `sub_5799D0` (`0x005799D0`): skip 0xFC fill bytes, read the opcode.  0xFF
/// ends the stream; 0xFD/0xFE are immediate returns with no payload; otherwise
/// the next byte is a signed length (0xFF escape reads 4 bytes), values <= 4
/// are decoded with `read_signed_be` into `a4` and the payload pointer goes to
/// `a3`; the cursor advances by the signed length.
pub fn sub_5799d0(stream: &mut TokenStream, out_value: &mut i32) -> Option<Token> {
    while stream.pos < stream.bytes.len() && stream.bytes[stream.pos] == 0xFC {
        stream.pos += 1;
    }
    if stream.pos >= stream.bytes.len() {
        return None;
    }
    let opcode = stream.bytes[stream.pos];
    stream.pos += 1;
    *out_value = opcode as i32;
    let mut token = Token {
        opcode,
        value: 0,
        payload_start: 0,
    };
    if opcode == 255 {
        return None;
    }
    if opcode == 253 || opcode == 254 {
        return Some(token);
    }
    if stream.pos >= stream.bytes.len() {
        return None;
    }
    let mut len_byte = stream.bytes[stream.pos] as usize;
    stream.pos += 1;
    if len_byte == 255 {
        let signed = read_signed_be(&stream.bytes[stream.pos..], 4);
        stream.pos += 4;
        len_byte = signed as usize;
    }
    if len_byte <= 4 {
        token.value = read_signed_be(&stream.bytes[stream.pos..], len_byte);
        *out_value = token.value;
        token.payload_start = stream.pos;
    }
    stream.pos += len_byte;
    Some(token)
}

/// Result of `sub_579C5C`: when the parsed length tag is 3, return the value
/// stored at the payload's first dword through the resolver, else None.
pub fn sub_579c5c(bytes: &[u8], mut resolve: impl FnMut(u32) -> i32) -> Option<i32> {
    let mut stream = TokenStream { bytes, pos: 0 };
    let mut payload_ptr: Option<usize> = None;
    let mut length_tag = 0i32;
    let mut decoded = 0i32;
    while let Some(tok) = sub_5799d0(&mut stream, &mut decoded) {
        eprintln!(
            "tok={} dec={} pos={} pstart={}",
            tok.opcode, decoded, stream.pos, tok.payload_start
        );
        match tok.opcode {
            147 => payload_ptr = Some(tok.payload_start),
            // The length tag is the parser's out parameter, not token.value
            // (for immediates longer than four bytes the out parameter is
            // deliberately left unchanged by sub_5799D0).
            146 => length_tag = decoded,
            254 => break,
            _ => {}
        }
    }
    if length_tag != 3 {
        return None;
    }
    let p = payload_ptr?;
    let word = u32::from_le_bytes([bytes[p], bytes[p + 1], bytes[p + 2], bytes[p + 3]]);
    Some(resolve(word))
}

// ---------------------------------------------------------------------------
// sub_5808F0: lookup a 3-key record in a table
// ---------------------------------------------------------------------------

/// `sub_5808F0` (`0x005808F0`): walk `count` 40-byte records at table offset
/// 40 and return the 1-based index of the first record whose `(dword0,
/// dword4)` equal `(a1,a2)`, whose `dword8` rounded down to even equals a4,
/// whose dword16 is non-zero, and whose dword24 is greater than the bound
/// (min of a3 and the per-record dword20 when a5!=0).
pub fn sub_5808f0(
    table: &[u8],
    count: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: bool,
) -> Option<u32> {
    if count == 0 {
        return None;
    }
    for record in 0..count as usize {
        let base = 40 + record * 40;
        if base + 40 > table.len() {
            return None;
        }
        let d0 = u32::from_le_bytes(table[base..base + 4].try_into().ok()?);
        let d1 = u32::from_le_bytes(table[base + 4..base + 8].try_into().ok()?);
        let d2 = u32::from_le_bytes(table[base + 8..base + 12].try_into().ok()?);
        let d4 = u32::from_le_bytes(table[base + 16..base + 20].try_into().ok()?);
        let d5 = u32::from_le_bytes(table[base + 20..base + 24].try_into().ok()?);
        let d6 = u32::from_le_bytes(table[base + 24..base + 28].try_into().ok()?);
        let even = (d2 + 1) & !1;
        let bound = if a5 { d6 } else { d5 };
        if d0 == a1 && d1 == a2 && even == a4 && d4 != 0 && a3 < bound {
            return Some(record as u32 + 1);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// sub_582970 / sub_582A90: MMX sample conversion kernels
// ---------------------------------------------------------------------------

fn madd_high16(a: u16, b: u16, c: u16, d: u16) -> i32 {
    let p0 = (a as i16 as i32) * (b as i16 as i32);
    let p1 = (c as i16 as i32) * (d as i16 as i32);
    p0.wrapping_add(p1)
}

/// `sub_582970` (`0x00582970`): 8-bit unsigned sample to 16-bit conversion.
/// The MMX kernel unpacks bytes, multiplies by the 16.16 fraction, shifts the
/// 32-bit pair sum right by 23 (after packing to 16-bit) and stores one byte
/// per iteration.  The Rust form performs the same per-iteration arithmetic.
pub fn sub_582970(
    mut a1: u64,
    a2: usize,
    a3: usize,
    a4: &mut [u8],
    a5: &mut u32,
    a6: &mut u32,
    a7: u32,
    a8: u32,
    src: &[u8],
) {
    let mut v11 = (((*a6 >> 16) | (*a6 & 0xFFFF)) ^ 0xFFFF) as u64;
    let v12 = ((((a8 - 1) >> 16) | (a8 - 1)) ^ 0xFFFF) as u64;
    let mut index = *a6;
    let mut hi = *a5;
    for i in 0..a2 {
        let sample = src.get(index as usize + a3).copied().unwrap_or(0) as u16;
        let factor = ((v11 & 0xFFFF) as u16) >> 1;
        let prod = madd_high16((a1 & 0xFF) as u16, factor, sample, factor);
        let packed = (prod as u64) >> 23;
        a4[i] = packed as u8;
        a1 >>= 8;
        v11 = v11.wrapping_add(v12);
        let sum = index as u64 + a8 as u64;
        index = sum as u32;
        hi = (sum >> 32) as u32;
        if i + 1 == a2 {
            break;
        }
    }
    *a6 = index;
    *a5 = hi;
}

/// `sub_582A90` (`0x00582A90`): 16-bit sample mixing kernel: each iteration
/// reads one u16 from `a2 + 2*index`, multiplies by the fraction, shifts by 15
/// and writes one u16 to `a3`.  `a5/a4` hold the 64-bit index accumulator.
pub fn sub_582a90(
    mut a1: usize,
    src: &[u8],
    dst: &mut [u16],
    a4: &mut u32,
    a5: &mut u32,
    a6: u32,
    a7: u32,
) {
    let mut v10 = (((*a5 >> 16) | (*a5 & 0xFFFF)) ^ 0xFFFF) as u64;
    let v11 = ((((a7 - 1) >> 16) | (a7 - 1)) ^ 0xFFFF) as u64;
    let mut index = *a5;
    let mut hi = *a4;
    let mut out = 0usize;
    while a1 > 0 {
        let off = (index as usize) * 2;
        let raw = if off + 2 <= src.len() {
            u16::from_le_bytes([src[off], src[off + 1]])
        } else {
            0
        };
        let factor = (((v10 & 0xFFFF) as u16) >> 1) as i32;
        let prod = (raw as i16 as i32) * factor;
        dst[out] = ((prod >> 15) & 0xFFFF) as u16;
        out += 1;
        v10 = v10.wrapping_add(v11);
        let sum = index as u64 + a7 as u64;
        index = sum as u32;
        hi = (sum >> 32) as u32;
        a1 -= 1;
    }
    *a5 = index;
    *a4 = hi;
}

// ---------------------------------------------------------------------------
// sub_5877E0: buffered stream reader
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamBuffer {
    pub base: Vec<u8>,
    pub read_pos: u32,
    pub limit: u32,
    pub shift: u8,
}

/// `sub_5877E0` (`0x005877E0`): copy `a2` logical units (each `1<<shift`
/// bytes) out of the stream buffer.  When `read_pos >= limit` it calls the
/// refill callback; on refill failure it zeroes the remaining destination and
/// resets the buffer, returning 1 (the decompiled status).  Returns -1 when the
/// base pointer is null.
pub fn sub_5877e0(
    stream: &mut StreamBuffer,
    mut a2: usize,
    out: &mut [u8],
    mut refill: impl FnMut(&mut StreamBuffer) -> bool,
) -> i32 {
    if stream.base.is_empty() {
        return -1;
    }
    let unit = 1usize << stream.shift;
    let mut written = 0usize;
    while a2 > 0 {
        if stream.read_pos >= stream.limit {
            if !refill(stream) || stream.base.is_empty() {
                let remaining = a2.min(out.len().saturating_sub(written) / unit.max(1));
                for b in &mut out[written..written + remaining * unit] {
                    *b = 0;
                }
                stream.read_pos = 0;
                stream.limit = 0;
                return 1;
            }
            stream.read_pos = 0;
        }
        let available = stream.limit.saturating_sub(stream.read_pos) as usize;
        let take = available.min(a2);
        let src_start = (stream.read_pos as usize) << stream.shift;
        let byte_count = take * unit;
        for i in 0..byte_count {
            if written + i < out.len() && src_start + i < stream.base.len() {
                out[written + i] = stream.base[src_start + i];
            }
        }
        stream.read_pos += take as u32;
        written += byte_count;
        a2 -= take;
    }
    1
}

// ---------------------------------------------------------------------------
// sub_558550: socket option setup (numeric constants from decompile)
// ---------------------------------------------------------------------------

/// `sub_558550` (`0x00558550`): mark the socket non-blocking with
/// `ioctlsocket(s, 0x8004667E, &one)` and set the two boolean socket options
/// (level 0xFFFF option 8, and level 6 option 1) to 1.  The callback records
/// the exact arguments; the last return value is returned.
pub fn sub_558550(
    socket: u64,
    a2: u32,
    mut on_syscall: impl FnMut(&'static str, u64, u32, i32, u32, u32) -> i32,
) -> i32 {
    let mut last = on_syscall("ioctlsocket", socket, 0x8004667E, 0, 1, a2);
    last = on_syscall("setsockopt", socket, 0xFFFF, 8, 1, 4);
    last = on_syscall("setsockopt", socket, 6, 1, 1, 4);
    last
}

// ---------------------------------------------------------------------------
// sub_55DEB0..sub_55E120: network packet constructors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetPacket {
    pub kind: u8,
    pub timestamp: u64,
    pub context: i32,
    pub action: Option<String>,
    pub field_6: i32,
    pub field_9: i32,
    pub field_10: i32,
    pub field_11: i32,
    pub field_24: i32,
    pub field_36: i32,
    pub field_40: i32,
    pub field_44: i32,
    pub sent: bool,
}

impl Default for NetPacket {
    fn default() -> Self {
        Self {
            kind: 0,
            timestamp: 0,
            context: 0,
            action: None,
            field_6: 0,
            field_9: 0,
            field_10: 0,
            field_11: 0,
            field_24: 0,
            field_36: 0,
            field_40: 0,
            field_44: 0,
            sent: false,
        }
    }
}

#[derive(Default, Debug)]
pub struct PacketArena {
    pub packets: Vec<NetPacket>,
    pub send_count: usize,
}

impl PacketArena {
    pub fn alloc(&mut self, kind: u8, timestamp: u64, context: i32) -> i32 {
        let id = self.packets.len() as i32;
        self.packets.push(NetPacket {
            kind,
            timestamp,
            context,
            ..NetPacket::default()
        });
        id
    }
    pub fn set_action(&mut self, id: i32, action: &str) {
        if let Some(p) = self.packets.get_mut(id as usize) {
            p.action = Some(action.to_owned());
        }
    }
    pub fn send(&mut self, id: i32) -> i32 {
        if let Some(p) = self.packets.get_mut(id as usize) {
            p.sent = true;
        }
        self.send_count += 1;
        id
    }
    pub fn packet(&self, id: i32) -> Option<&NetPacket> {
        self.packets.get(id as usize)
    }
}

/// `sub_55DEB0` (`0x0055DEB0`): packet kind 6, assign the action string.
pub fn sub_55deb0(arena: &mut PacketArena, action: &str, context: i32, timestamp: u64) -> i32 {
    let id = arena.alloc(6, timestamp, context);
    arena.set_action(id, action);
    arena.send(id)
}

/// `sub_55DEE0` (`0x0055DEE0`): packet kind 7, assign the action string.
pub fn sub_55dee0(arena: &mut PacketArena, action: &str, context: i32, timestamp: u64) -> i32 {
    let id = arena.alloc(7, timestamp, context);
    arena.set_action(id, action);
    arena.send(id)
}

/// `sub_55DF10` (`0x0055DF10`): kind 0, action string and dword+36.
pub fn sub_55df10(
    arena: &mut PacketArena,
    action: &str,
    a2: i32,
    context: i32,
    timestamp: u64,
) -> i32 {
    let id = arena.alloc(0, timestamp, context);
    arena.set_action(id, action);
    arena.packets[id as usize].field_36 = a2;
    arena.send(id)
}

/// `sub_55DF40` (`0x0055DF40`): kind 1, dword+24.
pub fn sub_55df40(arena: &mut PacketArena, a1: i32, context: i32, timestamp: u64) -> i32 {
    let id = arena.alloc(1, timestamp, context);
    arena.packets[id as usize].field_24 = a1;
    arena.send(id)
}

/// `sub_55DF60` (`0x0055DF60`): kind 2, dwords +6/+9/+10/+11.
pub fn sub_55df60(
    arena: &mut PacketArena,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    context: i32,
    timestamp: u64,
) -> i32 {
    let id = arena.alloc(2, timestamp, context);
    let p = &mut arena.packets[id as usize];
    p.field_6 = a1;
    p.field_9 = a2;
    p.field_10 = a3;
    p.field_11 = a4;
    arena.send(id)
}

/// `sub_55DFB0` (`0x0055DFB0`): kind 3, dwords +6/+9/+10/+11.
pub fn sub_55dfb0(
    arena: &mut PacketArena,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    context: i32,
    timestamp: u64,
) -> i32 {
    let id = arena.alloc(3, timestamp, context);
    let p = &mut arena.packets[id as usize];
    p.field_6 = a1;
    p.field_9 = a2;
    p.field_10 = a3;
    p.field_11 = a4;
    arena.send(id)
}

/// `sub_55E000` (`0x0055E000`): kind 4, dword+24.
pub fn sub_55e000(arena: &mut PacketArena, a1: i32, context: i32, timestamp: u64) -> i32 {
    let id = arena.alloc(4, timestamp, context);
    arena.packets[id as usize].field_24 = a1;
    arena.send(id)
}

/// `sub_55E020` (`0x0055E020`): kind 5, dwords +24 and +40.
pub fn sub_55e020(arena: &mut PacketArena, a1: i32, a2: i32, context: i32, timestamp: u64) -> i32 {
    let id = arena.alloc(5, timestamp, context);
    let p = &mut arena.packets[id as usize];
    p.field_24 = a1;
    p.field_40 = a2;
    arena.send(id)
}

/// `sub_55E120` (`0x0055E120`): probe returns zero -> return 0 with no packet;
/// otherwise kind 10 with dword+44 set to the probe result.
pub fn sub_55e120(
    arena: &mut PacketArena,
    mut probe: impl FnMut(i32) -> i32,
    a1: i32,
    a2: i32,
    context: i32,
) -> i32 {
    let value = probe(a2);
    if value == 0 {
        return 0;
    }
    let id = arena.alloc(10, a1 as u32 as u64, context);
    arena.packets[id as usize].field_44 = value;
    arena.send(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_510270_refreshes_after_7680_ticks_and_compares_five_fields() {
        let mut clock = ProbeClock {
            gate_852e34: 1,
            now_9e6d54: 8680,
            last_828fc8: 1000,
            value_852960: 0x1234,
            stored_85356c: 0,
        };
        let object = ProbeObject {
            byte_36: 7,
            dword_40: 11,
            dword_44: 0xAAAA,
            dword_48: 13,
            dword_52: 15,
        };
        let globals = ProbeGlobals {
            byte_852e6c: 7,
            dword_852e70: 11,
            dword_852e48: 15,
            dword_852e3c: 13,
            dword_852e54: 0xAAAA,
        };
        let mut calls = Vec::new();
        assert_eq!(
            sub_510270(9, &object, &mut clock, &globals, |a, b| calls.push((a, b))),
            0
        );
        assert_eq!(clock.last_828fc8, 8680);
        assert_eq!(clock.stored_85356c, 0x1234);
        assert_eq!(calls, vec![(9, 0x1234)]);
        assert_eq!(sub_510270(9, &object, &mut clock, &globals, |_, _| {}), 0);
        let mut bad = globals;
        bad.dword_852e54 = 0xBBBB;
        assert_eq!(sub_510270(9, &object, &mut clock, &bad, |_, _| {}), 1);
        clock.gate_852e34 = 0;
        assert_eq!(sub_510270(9, &object, &mut clock, &globals, |_, _| {}), 0);
    }

    #[test]
    fn sub_523e90_broadcasts_to_others_and_writes_racer_fields() {
        let packet = [0, 1, 0x78, 0x56, 0x34, 0x12, 0xF0, 0xDE, 0xBC, 0x9A];
        let mut racers = vec![RaceEventRacer::default(); 4];
        let mut broadcasts = Vec::new();
        let idx = sub_523e90(
            &packet,
            &mut racers,
            2,
            5,
            true,
            0,
            4,
            &[10, 20, 30, 40],
            |who, p| broadcasts.push((who, p[0])),
        );
        assert_eq!(idx, 1);
        assert_eq!(broadcasts, vec![(30, 0), (40, 0)]);
        assert_eq!(racers[1].field_684, 3);
        assert_eq!(racers[1].field_544, 0x12345678);
        assert_eq!(racers[1].field_540, 10);
        assert_eq!(racers[1].field_560, 0x9ABCDEF0);
        assert_eq!(racers[1].byte_1135, 1);
        // mode 2 suppresses broadcasts but still commits the racer state.
        let mut broadcasts2 = Vec::new();
        sub_523e90(&packet, &mut racers, 3, 5, true, 2, 4, &[], |who, _| {
            broadcasts2.push(who)
        });
        assert!(broadcasts2.is_empty());
        assert_eq!(racers[1].field_540, 15);
    }

    #[test]
    fn sub_52a2d0_selects_last_due_entry_and_rotates_by_decompiled_loop() {
        let mut q = TimedQueue {
            keys: [10, 20, 30, 60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            values: [1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            count: 4,
            slots_56: 4,
            arg_54: 7,
            arg_55: 8,
            arg_5: 9,
        };
        let mut selected = Vec::new();
        assert!(sub_52a2d0(&mut q, 35, |v, a, b, c| {
            selected.push((v, a, b, c))
        }));
        assert_eq!(selected, vec![(4, 7, 8, 9)]);
        assert_eq!(q.count, 1);
        assert_eq!(q.keys[0], 60);
        assert_eq!(q.values[0], 1);
        assert_eq!(q.values[1], 0);
        assert_eq!(q.values[4], 2);
        // now below keys[0] -> false without callback
        let mut fired = false;
        assert!(!sub_52a2d0(&mut q, 59, |_, _, _, _| fired = true));
        assert!(!fired);
        q.count = 0;
        assert!(!sub_52a2d0(&mut q, 100, |_, _, _, _| fired = true));
    }

    #[test]
    fn sub_549fc8_caps_rate_and_clears_limit_on_timeout_or_status_two() {
        let mut record = TimeoutRecord {
            field_16: 1000,
            limit_40: 50,
        };
        assert!(sub_549fc8(&mut record, 10, || 0));
        assert_eq!(record.limit_40, 50);
        assert!(!sub_549fc8(&mut record, 10, || 2));
        assert_eq!(record.limit_40, 0);
        let mut over = TimeoutRecord {
            field_16: 1000,
            limit_40: 50,
        };
        assert!(!sub_549fc8(&mut over, 100_000, || 0));
        assert_eq!(over.limit_40, 0);
        let mut zero = TimeoutRecord {
            field_16: 0,
            limit_40: 5,
        };
        assert!(!sub_549fc8(&mut zero, 0, || 0));
        let mut capped = TimeoutRecord {
            field_16: 1000,
            limit_40: 30_000,
        };
        // 0x3D0900 = 4,000,000; 1000*4,000,000/1000 >= 30,000 clears.
        assert!(!sub_549fc8(&mut capped, u32::MAX, || 0));
        assert_eq!(capped.limit_40, 0);
    }

    #[test]
    fn sub_555150_emits_six_integer_arguments_with_unsigned_subtrahend() {
        let mut sample = [0f32; 32];
        sample[0] = 1.9;
        sample[1] = -2.9;
        sample[6] = 2.75;
        sample[7] = 3.9;
        sample[14] = 10.25;
        sample[23] = 9.9;
        let mut calls = Vec::new();
        assert_eq!(
            sub_555150(1, &[sample], |a, b, c, d, e, f| calls
                .push((a, b, c, d, e, f))),
            1
        );
        assert_eq!(calls, vec![(1, -2, 3, 2, 8, 6)]);
        // negative lane reinterprets as unsigned in the subtrahend
        let mut neg = [0f32; 32];
        neg[6] = -2.0;
        neg[14] = 5.0;
        let mut got = Vec::new();
        sub_555150(1, &[neg], |_, _, _, _, e, _| got.push(e));
        let expected = ((5.0f64 - 4294967294.0f64) as f32) as i32;
        assert_eq!(got, vec![expected]);
    }

    #[test]
    fn sub_5562a0_and_sub_556320_insert_dedupe_remove_and_compact() {
        let mut table = [0u32; 8];
        sub_5562a0(&mut table, 11);
        sub_5562a0(&mut table, 22);
        sub_5562a0(&mut table, 11);
        assert_eq!(table[..3], [11, 22, 0]);
        let mut emptied = false;
        sub_556320(&mut table, 11, || emptied = true);
        assert_eq!(table[..2], [22, 0]);
        assert!(!emptied);
        sub_556320(&mut table, 22, || emptied = true);
        assert!(emptied);
        assert_eq!(table, [0u32; 8]);
        let mut full = [1u32, 2, 3, 4, 5, 6, 7, 8];
        sub_5562a0(&mut full, 9);
        assert_eq!(full, [1, 2, 3, 4, 5, 6, 7, 8]);
        sub_556320(&mut full, 3, || panic!("not empty"));
        assert_eq!(full, [1, 2, 4, 5, 6, 7, 8, 0]);
    }

    #[test]
    fn sub_556f40_only_uses_default_for_small_commands_and_stops_at_zero() {
        fn fail(_a: u32, _b: i32) -> i32 {
            0
        }
        fn ok(a: u32, b: i32) -> i32 {
            a as i32 + b
        }
        let mut default_calls = 0;
        let mut default = || {
            default_calls += 1;
            7
        };
        let mut visits = Vec::new();
        let handlers = [HandlerSlot::FallbackOnly, HandlerSlot::WithCallback(ok)];
        let result = sub_556f40(&handlers, &mut default, 2, 0x20, |i| visits.push(i));
        assert_eq!(result, 34);
        assert_eq!(default_calls, 1);
        assert_eq!(visits, vec![0, 1]);
        let mut calls = 0;
        let mut d = || {
            calls += 1;
            0
        };
        let handlers2 = [HandlerSlot::FallbackOnly, HandlerSlot::WithCallback(fail)];
        let mut v2 = Vec::new();
        assert_eq!(sub_556f40(&handlers2, &mut d, 0, 1, |i| v2.push(i)), 0);
        assert_eq!(v2, vec![0]);
        assert!(calls == 1);
        let mut big = || 99;
        let mut d3 = || 99;
        let r = sub_556f40(&[HandlerSlot::FallbackOnly], &mut big, 0, 0x21, |_| {});
        let _ = &mut d3;
        assert_eq!(r, 1);
    }

    #[test]
    fn sub_557650_finds_handle_and_tests_offset_32k() {
        let handles = [100u32, 200, 300];
        let mut seen = Vec::new();
        let found = sub_557650(300, &handles, |h, off| {
            seen.push((h, off));
            true
        });
        assert_eq!(found, Some(2));
        assert_eq!(seen, vec![(300, 64)]);
        let none = sub_557650(200, &handles, |_, _| false);
        assert_eq!(none, None);
        assert_eq!(sub_557650(1, &[], |_, _| true), None);
    }

    #[test]
    fn sub_5577b0_and_sub_557870_register_and_remove_32_byte_records() {
        let mut target = TargetJobState {
            has_field4: true,
            field44: 0,
        };
        let mut slots = Vec::new();
        let mut job = JobControl {
            field76: 55,
            ..JobControl::default()
        };
        let mut prepared = 0;
        let mut locked = 0;
        let r = sub_5577b0(
            0x11,
            0x22,
            0x33,
            &mut target,
            &mut slots,
            &mut job,
            |p| {
                prepared += 1;
                *p = [1, 2, 3, 4, 5];
            },
            || locked += 1,
        );
        assert_eq!(r, -1);
        assert_eq!((prepared, locked), (1, 1));
        assert_eq!(job.field3, 0x33);
        assert_eq!(job.field19, -1);
        assert_eq!(target.field44, 1);
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0], [0x11, 0x22, 1, 2, 3, 4, 5, 0]);
        let mut released = 0;
        assert_eq!(
            sub_557870(0x11, &mut target, &mut slots, &mut job, || released += 1),
            1
        );
        assert_eq!(released, 1);
        assert_eq!(target.field44, 0);
        assert!(slots.is_empty());
        assert_eq!(job.field76, 0);
        let mut inactive = TargetJobState::default();
        let mut job2 = JobControl::default();
        assert_eq!(
            sub_5577b0(
                1,
                2,
                3,
                &mut inactive,
                &mut slots,
                &mut job2,
                |_| {},
                || panic!()
            ),
            0
        );
        assert_eq!(job2.field19, 0);
    }

    #[test]
    fn sub_5579b0_pumps_until_zero_send_or_completion() {
        let mut job = JobControl {
            field19: 3,
            field10: 77,
            payload5: [0x04030201, 0x08070605, 9, 10, 11],
            ..JobControl::default()
        };
        let mut sends = 0;
        let mut first_payload = [0u8; 20];
        let mut completes = 0;
        let result = sub_5579b0(
            &mut job,
            0x55,
            0x66,
            |p, a, b| {
                if sends == 0 {
                    first_payload = *p;
                }
                sends += 1;
                assert_eq!((a, b), (0x55, 0x66));
                4
            },
            |_p, _a, sent| {
                completes += 1;
                assert_eq!(sent, 4);
                if completes == 1 {
                    (0, 1)
                } else {
                    (1, 1)
                }
            },
        );
        assert_eq!(result, 4);
        assert_eq!(sends, 2);
        assert_eq!(first_payload[..8], [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(job.field19, 1);
        // zero completion count clears field10
        let mut job2 = JobControl {
            field10: 77,
            ..JobControl::default()
        };
        sub_5579b0(&mut job2, 0, 0, |_, _, _| 1, |_, _, _| (1, 0));
        assert_eq!(job2.field10, 0);
        // send zero returns zero immediately
        let mut job3 = JobControl::default();
        assert_eq!(
            sub_5579b0(&mut job3, 0, 0, |_, _, _| 0, |_, _, _| (1, 1)),
            0
        );
    }

    #[test]
    fn sub_567cfc_applies_fixed_point_center_and_note_offsets() {
        let mut row = TuningRow {
            raw_90: (1000u32 << 16) | 1,
            gain_88: (32u32 << 16) | 16,
            raw_44_high: 66,
            center_lookup: None,
            center_index_delta: 0,
            center_table: vec![],
            note_lookup: Some(4),
            note_index: 5,
            note_table: vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 70],
            word_94: 0,
            word_96: 4096,
            word_98: 0,
        };
        let mut seen = Vec::new();
        let r = sub_567cfc(&mut row, |v| {
            seen.push(v);
            v * 2
        });
        assert_eq!(seen, vec![1002]);
        assert_eq!(row.word_94, 2004);
        assert_eq!(r, 2004);
        assert_eq!(row.word_98, 2004);
        // cached path: no map call, new multiplier only
        row.word_96 = 8192;
        let mut called = false;
        let r2 = sub_567cfc(&mut row, |_| {
            called = true;
            0
        });
        assert!(!called);
        assert_eq!(r2, 4008);
        // center lookup via table base + delta
        let mut row2 = TuningRow {
            raw_90: (100u32 << 16) | 1,
            gain_88: 64u32 << 16,
            raw_44_high: 0,
            center_lookup: Some(2),
            center_index_delta: 3,
            center_table: vec![0, 0, 0, 0, 0, 66],
            note_lookup: None,
            note_index: 0,
            note_table: vec![],
            word_94: 0,
            word_96: 4096,
            word_98: 0,
        };
        assert_eq!(sub_567cfc(&mut row2, |v| v), 102);
        assert_eq!(row2.word_94, 102);
    }

    #[test]
    fn sub_576510_540_and_c20_c50_codec_roundtrips_field_bytes() {
        let mut buffer = [0xAA, 0xBB, 0xCD, 0xAB, 0, 0];
        // old u16 at +2 = 0xABCD
        let ret = sub_576510(&mut buffer, 5, |b, arg| {
            assert_eq!((b[2], b[3], arg), (0, 0, 5));
            0x1234ABCD
        });
        assert_eq!(buffer[2], 0xAB);
        assert_eq!(buffer[3], 0xCD);
        assert_eq!(ret, 0x1234AB);
        assert!(sub_576540(&mut buffer, 1, |_, _| 0x1234ABCD));
        assert!(!sub_576540(&mut buffer, 1, |_, _| 0x12340000));
        let mut b2 = [0, 0, 0, 0, 0xAB, 0xCD];
        let ret2 = sub_576c20(&mut b2, 9, |b, arg| {
            assert_eq!((b[4], b[5], arg), (0, 0, 9));
            0x1234ABCD
        });
        assert_eq!(b2[4], 0xAB);
        assert_eq!(b2[5], 0xCD);
        assert_eq!(ret2, 0x1234AB);
        assert!(sub_576c50(&mut b2, 1, |_, _| 0x1234ABCD));
        assert!(!sub_576c50(&mut b2, 1, |_, _| 0xFFFF0000u32 as i32));
    }

    #[test]
    fn sub_5771d0_cooldown_queue_and_callback_failure_clear_field4() {
        let mut job = JobControl {
            field10: 2,
            ..JobControl::default()
        };
        let mut target = PumpState {
            target_field4: 0x99,
            items: vec![7, 8],
            ..PumpState::default()
        };
        let mut seen = Vec::new();
        assert_eq!(
            sub_5771d0(&mut job, &mut target, |i| {
                seen.push(i);
                true
            }),
            1
        );
        assert!(seen.is_empty());
        assert_eq!(job.field10, 1);
        assert_eq!(
            sub_5771d0(&mut job, &mut target, |i| {
                seen.push(i);
                true
            }),
            1
        );
        assert_eq!(seen, vec![7]);
        assert_eq!(target.target_field4, 0x99);
        assert_eq!(
            sub_5771d0(&mut job, &mut target, |i| {
                seen.push(i);
                false
            }),
            1
        );
        assert_eq!(seen, vec![7, 8]);
        assert_eq!(target.target_field4, 0);
        assert_eq!(sub_5771d0(&mut job, &mut target, |_| panic!()), 1);
    }

    #[test]
    fn sub_5799d0_and_sub_579c5c_parse_fill_opcodes_and_signed_immediates() {
        assert_eq!(read_signed_be(&[0xFF], 1), -1);
        assert_eq!(read_signed_be(&[0x80, 0x00], 2), -32768);
        assert_eq!(read_signed_be(&[0xFF, 0xFF, 0xFF], 3), -1);
        assert_eq!(read_signed_be(&[0x12, 0x34], 2), 0x1234);
        let bytes = [
            0xFC, 0xFC, 0x91, 0x04, 0x01, 0x02, 0x03, 0x04, 0x92, 0x03, 0x00, 0x00, 0x03, 0xFE,
        ];
        let mut stream = TokenStream {
            bytes: &bytes,
            pos: 0,
        };
        let mut value = 0;
        let t1 = sub_5799d0(&mut stream, &mut value).unwrap();
        assert_eq!((t1.opcode, value), (0x91, 0x01020304));
        assert_eq!(t1.value, 0x01020304);
        assert_eq!(t1.payload_start, 4);
        assert_eq!(stream.pos, 8);
        let t2 = sub_5799d0(&mut stream, &mut value).unwrap();
        assert_eq!((t2.opcode, t2.value, value), (0x92, 3, 3));
        let t3 = sub_5799d0(&mut stream, &mut value).unwrap();
        assert_eq!(t3.opcode, 254);
        assert!(sub_5799d0(&mut stream, &mut value).is_none());
        let stream_bytes = [
            0x93, 0x04, 0x44, 0x33, 0x22, 0x11, 0x92, 0x03, 0x00, 0x00, 0x03, 0xFE,
        ];
        let result = sub_579c5c(&stream_bytes, |w| (w as i32) + 1);
        assert_eq!(result, Some(0x11223345));
        let bad = [0x93, 0x04, 1, 2, 3, 4, 0x92, 0x03, 0x00, 0x00, 0x02, 0xFE];
        assert_eq!(sub_579c5c(&bad, |_| 1), None);
        let mut v = 0;
        let mut s = TokenStream {
            bytes: &[0xFD],
            pos: 0,
        };
        let t = sub_5799d0(&mut s, &mut v).unwrap();
        assert_eq!((t.opcode, t.value, s.pos), (0xFD, 0, 1));
    }

    #[test]
    fn sub_5808f0_matches_three_keys_rounded_even_and_threshold() {
        let mut table = vec![0u8; 40 + 40 * 2];
        let r0 = 40;
        table[r0..r0 + 4].copy_from_slice(&0x11111111u32.to_le_bytes());
        table[r0 + 4..r0 + 8].copy_from_slice(&0x22222222u32.to_le_bytes());
        table[r0 + 8..r0 + 12].copy_from_slice(&0x1001u32.to_le_bytes()); // (x+1)&~1=0x1002
        table[r0 + 16..r0 + 20].copy_from_slice(&1u32.to_le_bytes());
        table[r0 + 20..r0 + 24].copy_from_slice(&0x200u32.to_le_bytes());
        table[r0 + 24..r0 + 28].copy_from_slice(&0x200u32.to_le_bytes());
        let r1 = 80;
        table[r1..r1 + 4].copy_from_slice(&0x11111111u32.to_le_bytes());
        table[r1 + 4..r1 + 8].copy_from_slice(&0x22222222u32.to_le_bytes());
        table[r1 + 8..r1 + 12].copy_from_slice(&0x1001u32.to_le_bytes());
        table[r1 + 16..r1 + 20].copy_from_slice(&1u32.to_le_bytes());
        table[r1 + 20..r1 + 24].copy_from_slice(&0x200u32.to_le_bytes());
        table[r1 + 24..r1 + 28].copy_from_slice(&0x200u32.to_le_bytes());
        assert_eq!(
            sub_5808f0(&table, 2, 0x11111111, 0x22222222, 0x100, 0x1002, true),
            Some(1)
        );
        assert_eq!(
            sub_5808f0(&table, 2, 0x11111111, 0x22222222, 0x100, 0x1002, false),
            Some(1)
        );
        assert_eq!(
            sub_5808f0(&table, 2, 0x11111111, 0x22222222, 0x200, 0x1002, true),
            None
        );
        assert_eq!(
            sub_5808f0(&table, 2, 0x11111111, 0x22222222, 0x100, 0x1003, true),
            None
        );
        assert_eq!(
            sub_5808f0(&table, 0, 0x11111111, 0x22222222, 0x100, 0x1002, true),
            None
        );
    }

    #[test]
    fn sub_582970_and_sub_582a90_fixed_point_kernels_do_bit_exact_output_math() {
        // One iteration with a neutral-ish 16.16 factor: v11 initial low word
        // is 0xFFFF -> shr 1 = 0x7FFF; 8-bit sample x*0x7FFF >> 15 gives
        // roughly x.  The arithmetic is pinned against the decompiled shifts.
        let src = [0u8, 100, 200, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut out = [0u8; 1];
        let mut a5 = 0u32;
        let mut a6 = 0u32;
        let mut one = 0u64;
        sub_582970(one, 1, 0, &mut out, &mut a5, &mut a6, 1, 1, &src);
        one = 0;
        let _ = one;
        // factor low word: ((0xFFFF ^ 0xFFFF) = 0) >>1 = 0 before increment? v11 init is 0;
        // first factor is zero, so output is zero and the index advances by a8=1.
        assert_eq!(out[0], 0);
        assert_eq!(a6, 1);
        let mut out16 = [0xFFFFu16; 1];
        let mut lo = 0u32;
        let mut hi = 0u32;
        sub_582a90(1, &src, &mut out16, &mut hi, &mut lo, 0, 1);
        assert_eq!(out16[0], 25599);
        assert_eq!(lo, 1);
        // second iteration: v10 adds v11 = 0xFFFF, so factor becomes 0x7FFF
        let src2 = [0u8; 2];
        let mut out2 = [0u16; 1];
        let mut lo2 = 0xFFFFu32;
        let mut hi2 = 0u32;
        // Note: initial word 0xFFFF -> xor 0xFFFF gives 0, factor is 0 until
        // first add. Pin the first-iteration value above and the second below.
        sub_582a90(1, &src2, &mut out2, &mut hi2, &mut lo2, 0, 1);
        assert_eq!(out2[0], 0);
    }

    #[test]
    fn sub_5877e0_streams_buffered_bytes_and_zeroes_on_refill_failure() {
        let mut stream = StreamBuffer {
            base: vec![1, 2, 3, 4, 5, 6, 7, 8],
            read_pos: 0,
            limit: 4,
            shift: 0,
        };
        let mut out = [0u8; 8];
        let mut refills = 0;
        assert_eq!(
            sub_5877e0(&mut stream, 4, &mut out[..4], |s| {
                refills += 1;
                s.base = vec![9, 10, 11, 12];
                s.limit = 4;
                true
            }),
            1
        );
        assert_eq!(refills, 0);
        assert_eq!(&out[..4], &[1, 2, 3, 4]);
        assert_eq!(
            sub_5877e0(&mut stream, 4, &mut out[4..], |s| {
                refills += 1;
                s.base = vec![9, 10, 11, 12];
                s.limit = 4;
                true
            }),
            1
        );
        assert_eq!(refills, 1);
        assert_eq!(&out[..], &[1, 2, 3, 4, 9, 10, 11, 12]);
        let mut empty = StreamBuffer::default();
        assert_eq!(sub_5877e0(&mut empty, 1, &mut out, |_| true), -1);
        let mut s2 = StreamBuffer {
            base: vec![1, 2],
            read_pos: 0,
            limit: 2,
            shift: 0,
        };
        let mut out2 = [0x77u8; 4];
        assert_eq!(sub_5877e0(&mut s2, 4, &mut out2, |_| false), 1);
        assert_eq!(out2, [1, 2, 0, 0]);
        assert_eq!((s2.read_pos, s2.limit), (0, 0));
    }

    #[test]
    fn sub_558550_records_fionbio_and_two_setsockopt_calls() {
        let mut calls = Vec::new();
        let r = sub_558550(0x1234, 0, |name, s, a, b, c, d| {
            calls.push((name, s, a, b, c, d));
            0
        });
        assert_eq!(r, 0);
        assert_eq!(
            calls,
            vec![
                ("ioctlsocket", 0x1234, 0x8004667E, 0, 1, 0),
                ("setsockopt", 0x1234, 0xFFFF, 8, 1, 4),
                ("setsockopt", 0x1234, 6, 1, 1, 4),
            ]
        );
    }

    #[test]
    fn packet_constructors_set_kind_offsets_action_and_send() {
        let mut arena = PacketArena::default();
        let a = sub_55deb0(&mut arena, "act6", 17, 0x1122334455667788);
        let p = arena.packet(a).unwrap();
        assert_eq!(
            (p.kind, p.context, p.timestamp),
            (6, 17, 0x1122334455667788)
        );
        assert_eq!(p.action.as_deref(), Some("act6"));
        assert!(p.sent);
        let b = sub_55dee0(&mut arena, "act7", 18, 9);
        assert_eq!(arena.packet(b).unwrap().kind, 7);
        let c = sub_55df10(&mut arena, "act0", 36, 19, 10);
        let pc = arena.packet(c).unwrap();
        assert_eq!(
            (pc.kind, pc.field_36, pc.action.as_deref()),
            (0, 36, Some("act0"))
        );
        let d = sub_55df40(&mut arena, 24, 20, 11);
        assert_eq!(
            (
                arena.packet(d).unwrap().kind,
                arena.packet(d).unwrap().field_24
            ),
            (1, 24)
        );
        let e = sub_55df60(&mut arena, 6, 9, 10, 11, 21, 12);
        let pe = arena.packet(e).unwrap();
        assert_eq!(
            (pe.kind, pe.field_6, pe.field_9, pe.field_10, pe.field_11),
            (2, 6, 9, 10, 11)
        );
        let f = sub_55dfb0(&mut arena, 6, 9, 10, 11, 22, 13);
        assert_eq!(arena.packet(f).unwrap().kind, 3);
        let g = sub_55e000(&mut arena, 44, 23, 14);
        let pg = arena.packet(g).unwrap();
        assert_eq!((pg.kind, pg.field_24), (4, 44));
        let h = sub_55e020(&mut arena, 24, 40, 24, 15);
        let ph = arena.packet(h).unwrap();
        assert_eq!((ph.kind, ph.field_24, ph.field_40), (5, 24, 40));
        assert_eq!(sub_55e120(&mut arena, |_| 0, 1, 2, 3), 0);
        let i = sub_55e120(&mut arena, |x| x + 100, 33, 2, 25);
        let pi = arena.packet(i).unwrap();
        assert_eq!((pi.kind, pi.field_44, pi.context), (10, 102, 25));
        assert_eq!(arena.send_count, 9);
    }
}
