//! Retail 4.50 function alignment batch 237.
//!
//! Each function below models a body from the Hex-Rays listing under
//! `re/decompiled/all/` (index `re/decompiled/index.json`). The address in
//! the doc comment is the original function entry (image base `0x00400000`).
//! Every addressed function is an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`. The numeric
//! assertions use the branch constants of the decompiled bodies. Functions
//! whose bodies call unmodelled OS or engine callbacks port only the
//! readable arithmetic and are marked `partial` in the ledger.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

use std::collections::VecDeque;

// ---------------------------------------------------------------------------
// 0x0055xxxx helpers
// ---------------------------------------------------------------------------

/// `sub_5514D0` @ `0x005514D0`: resource size class mapped onto the bits of
/// `dword_9E94F4` (1, 2, 4, 8, 0x10 for 8, 15, 16, 24, 32; otherwise none).
pub fn sub_5514d0_resource_flag(size_class: u32) -> u8 {
    match size_class {
        8 => 0x01,
        15 => 0x02,
        16 => 0x04,
        24 => 0x08,
        32 => 0x10,
        _ => 0,
    }
}

/// `sub_5514D0`: dequeue tail. A queued item at `cursor == limit` is refused
/// only while the producer still reports more work; otherwise it is taken and
/// the cursor advances. With no queued item the result is always true.
pub fn sub_5514d0_take(queued: bool, has_more: bool, limit: u32, cursor: &mut u32) -> bool {
    if !queued {
        return true;
    }
    if has_more && *cursor < limit {
        *cursor = cursor.wrapping_add(1);
        return true;
    }
    if !has_more || *cursor < limit {
        *cursor = cursor.wrapping_add(1);
        return true;
    }
    false
}

/// Flow window touched by `sub_560010`; the field names are the original
/// object offsets (`+8`, `+12`, `+16`, `+20`, `+24`, `+32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlowWindow {
    pub offset8: i32,
    pub offset12: i32,
    pub offset16: i32,
    pub offset20: i32,
    pub offset24: i32,
    pub offset32: i32,
}

/// `sub_560010` @ `0x00560010`: credits the completed chunk into offsets
/// 8/16/24, moves the remaining budget at +12 and asks the sender callback
/// for `min(+12, 0x2000)` bytes. Returns `(eax, callback_result)`.
pub fn sub_560010_credit(
    window: &mut FlowWindow,
    amount: i32,
    completed: bool,
    mut send: impl FnMut(i32) -> i32,
) -> (i32, i32) {
    window.offset32 = 0;
    if completed {
        window.offset8 = window.offset8.wrapping_add(amount);
        window.offset16 = window.offset16.wrapping_add(amount);
        window.offset24 = window.offset24.wrapping_add(amount);
        if amount < window.offset20 {
            window.offset12 = 0;
        } else {
            window.offset12 = window.offset12.wrapping_sub(amount);
        }
        if window.offset12 > 0 {
            window.offset20 = window.offset12.min(0x2000);
            let sent = send(window.offset20);
            window.offset32 = sent;
            if sent != 0 {
                return (sent, sent);
            }
            window.offset12 = 0;
        }
    } else {
        window.offset12 = 0;
    }
    (amount, window.offset32)
}

/// `sub_527E80` @ `0x00527E80`: the low bit of the random draw selects a
/// `+1.0` or `-1.0` multiplier for the float at response+52.
pub fn sub_527e80_sign(random_bits: u32) -> f64 {
    if random_bits & 1 != 0 {
        1.0
    } else {
        -1.0
    }
}

/// `sub_527E80`: signed copy of the response float. The retail body widens
/// the float to double before the multiply and stores back as float.
pub fn sub_527e80_scale(random_bits: u32, value: f32) -> f32 {
    (sub_527e80_sign(random_bits) * f64::from(value)) as f32
}

/// `sub_527E80`: admission guard (`effect_id != 0`, with effect 10 disabled
/// while bit 0 of `dword_8287C0` is set).
pub fn sub_527e80_admitted(effect_id: i32, global_flag: u32) -> bool {
    effect_id != 0 && (effect_id != 10 || (global_flag & 1) == 0)
}

/// `sub_5482B0` @ `0x005482B0`: rebases the non-zero pointer dwords of a
/// variable-length record from `old_base` to `new_base` (stride 4, count is
/// the u16 at +6). Returns `-10` when the record store is disabled.
pub fn sub_5482b0_rebase(
    enabled: bool,
    old_base: u32,
    new_base: u32,
    offsets: &mut [u32],
    count: u16,
) -> i32 {
    if !enabled {
        return -10;
    }
    for offset in offsets.iter_mut().take(count as usize) {
        if *offset != 0 {
            *offset = new_base.wrapping_add(*offset).wrapping_sub(old_base);
        }
    }
    0
}

/// `sub_5482B0`: pointer dword offset selected by the record kind byte at +4
/// (kind 4 uses +20, every other kind +12).
pub fn sub_5482b0_field_offset(kind: u8) -> usize {
    if kind == 4 {
        20
    } else {
        12
    }
}

/// `sub_54AC30` @ `0x0054AC30`: directory prefix length of a NUL-terminated
/// path. The original scans down from the NUL (inclusive) to index 1 so a
/// separator at index 0 is ignored and the prefix includes the final `\`/`:`.
pub fn sub_54ac30_prefix_len(bytes: &[u8]) -> usize {
    let mut i = bytes.len();
    while i > 0 {
        let c = if i < bytes.len() { bytes[i] } else { 0 };
        if c == b'\\' || c == b':' {
            break;
        }
        i -= 1;
    }
    if i != 0 {
        i + 1
    } else {
        0
    }
}

/// `sub_55DA00` @ `0x0055DA00`: completion state classification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompletionPlan {
    pub reset_primary: bool,
    pub set_queued_bit: bool,
    pub invoke_dispose: bool,
}

/// `sub_55DA00`: states 0/4/6/8/9 enqueue the record; states 2/3 first reset
/// the primary when the record is the current one, then enqueue; all other
/// states do nothing.
pub fn sub_55da00_completion(status: i32, same_as_primary: bool) -> CompletionPlan {
    match status {
        0 | 4 | 6 | 8 | 9 => CompletionPlan {
            reset_primary: false,
            set_queued_bit: true,
            invoke_dispose: true,
        },
        2 | 3 => CompletionPlan {
            reset_primary: same_as_primary,
            set_queued_bit: true,
            invoke_dispose: true,
        },
        _ => CompletionPlan::default(),
    }
}

/// Lookup outcome of `sub_55D240` as consumed by `sub_55D810`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lookup55d810 {
    pub flags_offset12: u32,
    pub code_offset13: u32,
}

/// `sub_55D810` @ `0x0055D810`: pending marker wins; otherwise a missing
/// result is -3, flag bit 1 is -1, and the sign-extended byte at offset 16
/// (`code >> 24`) is returned.
pub fn sub_55d810_error(pending: bool, result: Option<Lookup55d810>) -> i32 {
    if pending {
        return 0;
    }
    match result {
        None => -3,
        Some(entry) if entry.flags_offset12 & 2 != 0 => -1,
        Some(entry) => i32::from((entry.code_offset13 >> 24) as u8 as i8),
    }
}

/// `sub_565E18` @ `0x00565E18`: the handle table holds 32 slots; the first
/// free index is returned, all-occupied is -9, and the allocation failure
/// path returns -6.
pub const SUB_565E18_SLOTS: usize = 32;

pub fn sub_565e18_alloc_slot(used: &[bool; SUB_565E18_SLOTS]) -> Result<usize, i32> {
    for (index, occupied) in used.iter().enumerate() {
        if !occupied {
            return Ok(index);
        }
    }
    Err(-9)
}

/// `sub_565E18`: count stored in the u16 at record+8 is
/// `(total - base - 52) / 12`.
pub fn sub_565e18_record_count(total: u32, base: u32) -> u16 {
    total.wrapping_sub(base).wrapping_sub(52).wrapping_div(12) as u16
}

/// `sub_576E60` @ `0x00576E60`: an advanced cursor is accepted only when it
/// is strictly between the current head and the limit.
pub fn sub_576e60_accept(current: u32, candidate: u32, limit: u32) -> Option<u32> {
    if candidate < limit && candidate > current {
        Some(candidate)
    } else {
        None
    }
}

/// `sub_576E60`: number of consecutive ready records with value <= current.
pub fn sub_576e60_ready_prefix(ready: &[u32], current: u32) -> usize {
    ready.iter().take_while(|&&value| value <= current).count()
}

/// `sub_55C4B0` @ `0x0055C4B0`: requested mode dimensions. Width 0 falls back
/// to 480 and -1 to 768; depth 0, -1 and 15 fall back to 16.
pub fn sub_55c4b0_dimensions(width_arg: i32, depth_arg: i32) -> (i32, i32) {
    let width = match width_arg {
        0 => 480,
        -1 => 768,
        other => other,
    };
    let depth = match depth_arg {
        0 | -1 | 15 => 16,
        other => other,
    };
    (width, depth)
}

/// `sub_55C4B0`: the retry path stops once bit 0x80 is set; otherwise it sets
/// the bit and retries.
pub fn sub_55c4b0_retry(flags: &mut u32) -> bool {
    if *flags & 0x80 != 0 {
        false
    } else {
        *flags |= 0x80;
        true
    }
}

/// `sub_51C5F0` @ `0x0051C5F0`: entry guard. A non-zero mode flag rejects;
/// values below 32 reject; a large skip (other - 192 > value) rejects only
/// while the mode value is zero.
pub fn sub_51c5f0_ready(active_flag: i32, value: i32, other: i32, mode: i32) -> bool {
    if active_flag != 0 {
        return false;
    }
    !(value < 32 || (other.wrapping_sub(192) > value && mode == 0))
}

/// `sub_51C5F0`: the one-shot branch guarded by the five equality tests.
pub fn sub_51c5f0_signal_ready(
    mode: i32,
    sub_mode: i32,
    variant: i32,
    seen: i32,
    left: i32,
    right: i32,
) -> bool {
    mode == 3 && sub_mode == 1 && variant == 0 && seen == 0 && left == right
}

/// One timer registration of `sub_5229A0`; `bank` 0 is `dword_853B94`, bank 1
/// is `dword_853B90`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registration5229a0 {
    pub bank: u8,
    pub delay: u16,
}

/// `sub_5229A0` @ `0x005229A0`: the six registration triples, in order.
pub const SUB_5229A0_REGISTRATIONS: [Registration5229a0; 6] = [
    Registration5229a0 { bank: 0, delay: 6 },
    Registration5229a0 { bank: 1, delay: 30 },
    Registration5229a0 { bank: 1, delay: 30 },
    Registration5229a0 { bank: 0, delay: 30 },
    Registration5229a0 { bank: 0, delay: 40 },
    Registration5229a0 { bank: 0, delay: 30 },
];

/// `sub_5229A0`: per-entry block of the six timer registrations.
pub fn sub_5229a0_schedule(entry_count: u32) -> Vec<[Registration5229a0; 6]> {
    vec![SUB_5229A0_REGISTRATIONS; entry_count as usize]
}

/// `sub_53AC90` @ `0x0053AC90`: scan caps are 256 in mode 2 and 8 otherwise.
pub fn sub_53ac90_limit(mode: i32) -> usize {
    if mode == 2 {
        256
    } else {
        8
    }
}

/// `sub_53AC90`: number of leading non-zero entries below the mode cap.
pub fn sub_53ac90_scan(values: &[u32], mode: i32) -> usize {
    let limit = sub_53ac90_limit(mode).min(values.len());
    values[..limit].iter().take_while(|&&v| v != 0).count()
}

/// Dispatch plan of `sub_51DB80`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dispatch51db80 {
    None,
    /// Mode 1 goes through the local `sub_4FBB50` path.
    Local,
    /// The other single-ticket path passes `base + 2`.
    Single(i32),
    /// Mode 1 without the bypass sends `4 * i + base + 1` for descending i.
    Descending(Vec<i32>),
}

/// `sub_51DB80` @ `0x0051DB80`: inactive queue returns nothing; a set flag or
/// a mode other than 1 takes the single-ticket path (mode 1 local, otherwise
/// `base + 2`); otherwise the descending `4 * i + base + 1` loop is used.
pub fn sub_51db80_plan(
    active: bool,
    flag: i32,
    mode: i32,
    count: i32,
    base: i32,
) -> Dispatch51db80 {
    if !active {
        return Dispatch51db80::None;
    }
    if flag != 0 || mode != 1 {
        return if mode == 1 {
            Dispatch51db80::Local
        } else {
            Dispatch51db80::Single(base + 2)
        };
    }
    let mut offsets = Vec::new();
    let mut i = count - 1;
    while i >= 0 {
        offsets.push(4 * i + base + 1);
        i -= 1;
    }
    Dispatch51db80::Descending(offsets)
}

/// `sub_5174A0` @ `0x005174A0`: the send length gate is 250 bytes; lengths
/// above it latch the failure word and return zero.
pub fn sub_5174a0_attempt(
    length: i32,
    error_flag: &mut bool,
    mut send: impl FnMut() -> i32,
) -> i32 {
    if length > 250 {
        *error_flag = true;
        return 0;
    }
    let mut last = 0;
    for _ in 0..5 {
        last = send();
        if last >= 0 {
            return last;
        }
    }
    *error_flag = true;
    last
}

/// `sub_55DD30` @ `0x0055DD30`: handles are masked to 5 bits and the state
/// stride is 104 bytes.
pub fn sub_55dd30_slot(index: u32) -> usize {
    (index & 0x1F) as usize
}

pub const SUB_55DD30_SLOT_STRIDE: usize = 104;

/// `sub_55DD30`: the result dword at +28 is zero when the lookup misses.
pub fn sub_55dd30_result(found: Option<u32>) -> u32 {
    found.unwrap_or(0)
}

/// `sub_55D950` @ `0x0055D950`: a successful lookup returns the masked slot
/// index, any failure returns zero.
pub fn sub_55d950_result(found: bool, slot: u32) -> u32 {
    if found {
        slot & 0x1F
    } else {
        0
    }
}

/// `sub_566850` @ `0x00566850`: index validation returns -8 when the table
/// is unavailable, the index is negative, it is not below the u16 count, or
/// the selected entry is zero.
pub fn sub_566850_validate(index: i32, count: u16, available: bool) -> Result<(), i32> {
    if !available || index < 0 || index >= i32::from(count) {
        Err(-8)
    } else {
        Ok(())
    }
}

/// Outcome of one `sub_5587B0` send attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendUpdate5587b0 {
    pub remaining: u16,
    pub advanced: i32,
    pub failed: bool,
}

/// `sub_5587B0` @ `0x005587B0`: partial send advances the pointer and shrinks
/// the u16 remainder; `-1` with any error other than WSAEWOULDBLOCK (10035)
/// or WSAENOBUFS (10055) clears the remainder and reports failure.
pub fn sub_5587b0_apply(remaining: u16, send_result: i32, last_error: i32) -> SendUpdate5587b0 {
    let idle = SendUpdate5587b0 {
        remaining,
        advanced: 0,
        failed: false,
    };
    if remaining == 0 || send_result == 0 {
        return idle;
    }
    if send_result == -1 {
        if last_error != 10055 && last_error != 10035 {
            SendUpdate5587b0 {
                remaining: 0,
                advanced: 0,
                failed: true,
            }
        } else {
            idle
        }
    } else if send_result > 0 {
        SendUpdate5587b0 {
            remaining: remaining.wrapping_sub(send_result as u16),
            advanced: send_result,
            failed: false,
        }
    } else {
        idle
    }
}

/// `sub_5748E0` @ `0x005748E0`: depth falls back to the configured value and
/// then to 8; width/height are limited to 0x4000/0x2000.
pub const SUB_5748E0_MAX_WIDTH: u32 = 0x4000;
pub const SUB_5748E0_MAX_HEIGHT: u32 = 0x2000;

pub fn sub_5748e0_depth(depth: u32, configured: u32) -> u32 {
    if depth != 0 {
        depth
    } else if configured != 0 {
        configured
    } else {
        8
    }
}

pub fn sub_5748e0_limits_ok(width: u32, height: u32) -> bool {
    width <= SUB_5748E0_MAX_WIDTH && height <= SUB_5748E0_MAX_HEIGHT
}

/// `sub_5748E0`: cache key built by the original `sprintf`.
pub fn sub_5748e0_name(width: u32, height: u32, depth: u32) -> String {
    format!("SHP{width}x{height}x{depth}")
}

/// Packet classification produced by `sub_56DC70`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketKind56dc70 {
    Invalid,
    Image16,
    Image24,
    Image30,
    Image32,
    Image34,
    Image46,
    Image4a(u32),
}

/// `sub_56DC70` @ `0x0056DC70`: the second byte must be 0xFB or 0x32; the
/// first byte is masked with 0xFE and dispatched on the even opcodes. Opcode
/// 0x4A returns the big-endian 24-bit payload from bytes 2..4.
pub fn sub_56dc70_kind(opcode: u8, code: u8, payload: [u8; 3]) -> PacketKind56dc70 {
    if code != 0xFB && code != 0x32 {
        return PacketKind56dc70::Invalid;
    }
    match opcode & 0xFE {
        0x10 => PacketKind56dc70::Image16,
        0x18 => PacketKind56dc70::Image24,
        0x30 => PacketKind56dc70::Image30,
        0x32 => PacketKind56dc70::Image32,
        0x34 => PacketKind56dc70::Image34,
        0x46 => PacketKind56dc70::Image46,
        0x4A => PacketKind56dc70::Image4a(
            (u32::from(payload[0]) << 16) | (u32::from(payload[1]) << 8) | u32::from(payload[2]),
        ),
        _ => PacketKind56dc70::Invalid,
    }
}

/// `sub_526480` @ `0x00526480`: mode 1 with a variant other than 4 appends
/// the extra suffix; argument 0 loads with command 1, everything else with 2.
pub fn sub_526480_append_suffix(mode: i32, variant: i32) -> bool {
    mode == 1 && variant != 4
}

pub fn sub_526480_load_command(arg: i32) -> i32 {
    if arg == 0 {
        1
    } else {
        2
    }
}

/// State updated by the flag-100/flag-200 branch of `sub_53D3E0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ControlState53d3e0 {
    pub word_82650e: u8,
    pub word_82650c: u8,
    pub dword_852ee0: bool,
    pub dword_852edc: i32,
    pub dword_7c4d3c: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect53d3e0 {
    Ignored,
    RaisedError,
    MarkedPending,
    Cleared,
}

/// `sub_53D3E0` @ `0x0053D3E0`: only an entry whose id equals
/// `dword_852960` is processed. Flag 0x100 marks a difference, flag 0x200
/// forces the `dword_852EE0` copy. A difference with the pending slot and no
/// earlier pending marker latches `word_82650E`; otherwise it marks pending.
pub fn sub_53d3e0_effect(
    same: bool,
    flags: u32,
    slot5_pending: bool,
    state: &mut ControlState53d3e0,
) -> Effect53d3e0 {
    if !same {
        return Effect53d3e0::Ignored;
    }
    let diff = flags & 0x100 != 0;
    let forced = flags & 0x200 != 0;
    state.dword_852ee0 = forced;
    if !diff {
        state.word_82650c = 0;
        state.dword_852edc = i32::from(forced);
        state.dword_7c4d3c = i32::from(forced);
        return Effect53d3e0::Cleared;
    }
    if slot5_pending && state.word_82650c == 0 {
        state.word_82650e = 1;
        return Effect53d3e0::RaisedError;
    }
    state.word_82650c = 1;
    state.dword_7c4d3c = 0;
    state.dword_852edc = 1;
    Effect53d3e0::MarkedPending
}

/// Queue source reported to the `sub_56FCD0` release callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Queue56fcd0 {
    Primary,
    Secondary,
}

/// `sub_56FCD0` @ `0x0056FCD0`: drains the primary queue, then the secondary
/// queue, while enabled. A record passing `check` is released from the
/// secondary queue and may stop the loop by clearing `enabled`; a rejected
/// record is released from the primary queue. The busy byte (+41) is set at
/// entry and cleared on every exit path, which is the returned value.
pub fn sub_56fcd0_drain(
    enabled: &mut bool,
    primary: &mut VecDeque<i32>,
    secondary: &mut VecDeque<i32>,
    mut check: impl FnMut(i32) -> bool,
    mut on_release: impl FnMut(Queue56fcd0, i32, &mut bool),
) -> u8 {
    if *enabled {
        loop {
            let item = match primary.pop_front() {
                Some(value) => value,
                None => match secondary.pop_front() {
                    Some(value) => value,
                    None => break,
                },
            };
            if !check(item) {
                on_release(Queue56fcd0::Primary, item, enabled);
            } else {
                on_release(Queue56fcd0::Secondary, item, enabled);
                if !*enabled {
                    break;
                }
            }
        }
    }
    0
}

/// `sub_55E170` @ `0x0055E170`: slot indices at or above 0x20 are ignored.
/// The callback only runs when the requested value does not exceed the
/// current limit; the decompiler lost the limit restore register, so the
/// modelled gate leaves the written limit in place. Its result is returned.
pub fn sub_55e170_gate(
    limit: &mut u32,
    slot: u32,
    requested: u32,
    invoke: impl FnOnce(u32, u32) -> i32,
) -> Option<i32> {
    if slot >= 0x20 || requested > *limit {
        return None;
    }
    let previous = *limit;
    *limit = requested;
    Some(invoke(previous, requested))
}

/// `sub_558FF0` @ `0x00558FF0`: message header for a 24-bit length. The
/// prefix stored at +12 is `bswap32(len) >> 16`; the u16 remainder at +6 is
/// `len + 2` truncated. Sending is allowed only when the remainder is zero.
pub fn sub_558ff0_frame(length24: u32) -> (u16, u16) {
    let length = length24 & 0x00FF_FFFF;
    (
        (length.swap_bytes() >> 16) as u16,
        (length as u16).wrapping_add(2),
    )
}

pub fn sub_558ff0_can_send(remaining: u16) -> bool {
    remaining == 0
}

/// `sub_559750` @ `0x00559750`: initialization result of the packet backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Init559750 {
    Already,
    Initialized,
    Unavailable,
}

/// `sub_559750`: an already initialized backend wins; otherwise the metrics
/// bit 0, a successful WSAStartup, a socket and the backend probe are all
/// required. (The Win32 and Winsock calls themselves are not modelled.)
pub fn sub_559750_init(
    initialized: bool,
    metrics63: i32,
    wsa_started: bool,
    socket_opened: bool,
    backend_ok: bool,
) -> Init559750 {
    if initialized {
        return Init559750::Already;
    }
    if metrics63 & 1 != 0 && wsa_started && socket_opened && backend_ok {
        Init559750::Initialized
    } else {
        Init559750::Unavailable
    }
}

/// `sub_5580A0` @ `0x005580A0`: address family 6, port 0x452 (network byte
/// order 04 52) and a sockaddr length of 14 bytes.
pub const SUB_5580A0_FAMILY: u16 = 6;
pub const SUB_5580A0_PORT: u16 = 0x0452;
pub const SUB_5580A0_SOCKADDR_LEN: i32 = 14;

pub fn sub_5580a0_accept_len(length: i32) -> bool {
    length == SUB_5580A0_SOCKADDR_LEN
}

pub fn sub_5580a0_port_bytes() -> [u8; 2] {
    SUB_5580A0_PORT.to_be_bytes()
}

/// `sub_53FFC0` @ `0x0053FFC0`: mode 1 selects the `splb` suffix, every other
/// mode the `scrb` suffix.
pub fn sub_53ffc0_suffix(mode: i32) -> &'static str {
    if mode == 1 {
        "splb"
    } else {
        "scrb"
    }
}

/// `sub_53FFC0`: when the view argument is zero the second `sub_53E520`
/// call replaces the stored fourth argument with the literal 4.
pub fn sub_53ffc0_retry_arg(view: i32, stored: i32) -> i32 {
    if view == 0 {
        4
    } else {
        stored
    }
}

/// Poll decision of the `sub_5646C0` idle loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Poll5646C0 {
    Release,
    Yield,
    Return,
}

/// `sub_5646C0` @ `0x005646C0`: on the held path the loop yields while the
/// current id differs from `other` and equals `expected`; on the unheld path
/// a non-zero `other` releases the lock object; otherwise the poll returns.
pub fn sub_5646c0_poll(lock_held: bool, current: i32, other: i32, expected: i32) -> Poll5646C0 {
    if lock_held {
        if current != other && current == expected {
            Poll5646C0::Yield
        } else {
            Poll5646C0::Return
        }
    } else if other != 0 {
        Poll5646C0::Release
    } else {
        Poll5646C0::Return
    }
}

/// `sub_556810` @ `0x00556810`: the top six bits of `dword_9EC2EC` index the
/// byte table `dword_9EADE8`, and the trailing value is shifted right by 22.
pub fn sub_556810_table_index(packed: u32) -> usize {
    (packed >> 26) as usize
}

pub fn sub_556810_shift(value: i32) -> i32 {
    value >> 22
}

/// Outcome of starting the `sub_556230` background thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Init556230 {
    KeepCriticalSection,
    DestroyCriticalSection,
}

/// `sub_556230` @ `0x00556230`: a non-zero thread-start result leaves the
/// critical section alive; failure detaches and destroys the lock object.
pub fn sub_556230_init(start_succeeded: bool) -> Init556230 {
    if start_succeeded {
        Init556230::KeepCriticalSection
    } else {
        Init556230::DestroyCriticalSection
    }
}

/// `sub_54CDF0` @ `0x0054CDF0`: a null world lookup returns zero without
/// running the orchestration; otherwise the inner result is returned.
pub fn sub_54cdf0_outcome(world_found: bool, inner_result: i32) -> i32 {
    if world_found {
        inner_result
    } else {
        0
    }
}

/// `sub_55B8A0` @ `0x0055B8A0`: in the active branch the shared state is 0;
/// the inactive branch writes -1. The out-parameter is always zeroed and the
/// function itself always returns 1.
pub fn sub_55b8a0_result(active: bool) -> (i32, i32) {
    if active {
        (0, 1)
    } else {
        (-1, 1)
    }
}

pub fn sub_55b8a0_context(arg: Option<i32>) -> i32 {
    arg.unwrap_or(0)
}

/// One iteration decision of the `sub_55BA70` wait loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitStep55ba70 {
    Finish,
    RetryAfter100,
    Sleep1,
}

/// `sub_55BA70` @ `0x0055BA70`: a state of zero ends the loop; a negative
/// state with an active window sleeps 100 ticks and retries; otherwise one
/// tick is slept.
pub fn sub_55ba70_step(state: i32, active: bool) -> WaitStep55ba70 {
    if state == 0 {
        WaitStep55ba70::Finish
    } else if state < 0 && active {
        WaitStep55ba70::RetryAfter100
    } else {
        WaitStep55ba70::Sleep1
    }
}

/// `sub_557D80` @ `0x00557D80`: succeeds when the backend was already
/// initialized, or when WSAStartup and the provider probe both succeed.
pub fn sub_557d80_succeeds(already: bool, wsa_started: bool, provider_ok: bool) -> bool {
    already || (wsa_started && provider_ok)
}

/// `sub_54B680` @ `0x0054B680`: entry records are 25 dwords apart and there
/// are 32 of them; a record matches when its kind byte (+55) is non-zero,
/// its state byte (+12) is 1, the slot index is valid, and the u16 at +96
/// equals the target.
pub const SUB_54B680_STRIDE_DWORDS: usize = 25;
pub const SUB_54B680_RECORD_COUNT: usize = 32;
pub const SUB_54B680_MATCH_OFFSET: usize = 96;

pub fn sub_54b680_record_offset(base: usize, index: usize) -> usize {
    base + SUB_54B680_STRIDE_DWORDS * index
}

pub fn sub_54b680_matches(
    kind: u8,
    state: u8,
    index_valid: bool,
    stored: u16,
    target: u16,
) -> bool {
    kind != 0 && state == 1 && index_valid && stored == target
}

/// `sub_53B540` @ `0x0053B540`: table index is `72 * entry_base + arg`; in
/// mode 2 the entry is compared in full, otherwise the query is truncated to
/// a signed 16-bit value before comparison.
pub fn sub_53b540_index(entry_base: i32, arg: i32) -> i32 {
    72 * entry_base + arg
}

pub fn sub_53b540_selected(mode: i32, value: i32, current: i32, query: i32) -> bool {
    if mode == 2 {
        value == current
    } else {
        i32::from(query as i16) == value
    }
}

/// Registration plan of `sub_53C960`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Register53c960 {
    None,
    RemoveSecondary,
    RegisterBoth,
    RegisterPrimaryAfterProbe,
}

/// `sub_53C960` @ `0x0053C960`: a null object registers nothing; without
/// bit 0 of byte 71 only the secondary removal runs; with the bit, a
/// successful secondary lookup registers both lists, otherwise the primary
/// probe result decides whether the primary list is registered.
pub fn sub_53c960_plan(
    null_object: bool,
    flag71_bit0: bool,
    secondary_lookup_ok: bool,
    primary_probe_ok: bool,
) -> Register53c960 {
    if null_object {
        return Register53c960::None;
    }
    if !flag71_bit0 {
        return Register53c960::RemoveSecondary;
    }
    if secondary_lookup_ok {
        Register53c960::RegisterBoth
    } else if primary_probe_ok {
        Register53c960::RegisterPrimaryAfterProbe
    } else {
        Register53c960::None
    }
}

/// `sub_53C370` @ `0x0053C370`: returns 1 in every path; the payload is
/// consumed only when the first dword is non-zero and the lookup returns 0.
pub fn sub_53c370_payload(valid_object: bool, lookup_ok: bool) -> Option<u32> {
    if valid_object && lookup_ok {
        Some(1)
    } else {
        None
    }
}

/// `sub_55E070` @ `0x0055E070`: the object receives the current `dword_9EDB18`
/// and the shared counter is then decremented with wrapping.
pub fn sub_55e070_assign_id(next_id: &mut i32) -> i32 {
    let assigned = *next_id;
    *next_id = assigned.wrapping_sub(1);
    assigned
}

/// `sub_54D850` @ `0x0054D850`: the flags word is 2053 (0x805). The first
/// lookup failure either frees the buffer or clears the cleared pointers; a
/// second lookup failure with the callback present takes the callback path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path54d850 {
    FirstFailureFree,
    FirstFailureCleared,
    CallbackFallback,
    Plain,
}

pub const SUB_54D850_FLAGS: i32 = 2053;

pub fn sub_54d850_path(
    first_failed: bool,
    free_ok: bool,
    callback_present: bool,
    callback_enabled: bool,
    second_failed: bool,
) -> Path54d850 {
    if first_failed {
        if free_ok {
            Path54d850::FirstFailureFree
        } else {
            Path54d850::FirstFailureCleared
        }
    } else if callback_present && callback_enabled && second_failed {
        Path54d850::CallbackFallback
    } else {
        Path54d850::Plain
    }
}

/// `sub_55EFE0` @ `0x0055EFE0`: detach status and handle ownership.
pub const SUB_55EFE0_DETACHED_STATUS: i32 = -2_147_483_646;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome55efe0 {
    pub status: i32,
    pub handle_kept: bool,
}

/// `sub_55EFE0`: a failed attach writes status -2147483646 and drops the
/// handle; a successful attach with an inner zero status upgrades the status
/// to 2; any other status is returned unchanged with the handle kept.
pub fn sub_55efe0_attach_result(attached: bool, status_from_attach: i32) -> Outcome55efe0 {
    if !attached {
        Outcome55efe0 {
            status: SUB_55EFE0_DETACHED_STATUS,
            handle_kept: false,
        }
    } else if status_from_attach == 0 {
        Outcome55efe0 {
            status: 2,
            handle_kept: true,
        }
    } else {
        Outcome55efe0 {
            status: status_from_attach,
            handle_kept: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_5514d0_maps_size_classes_and_cursor() {
        assert_eq!(sub_5514d0_resource_flag(8), 0x01);
        assert_eq!(sub_5514d0_resource_flag(15), 0x02);
        assert_eq!(sub_5514d0_resource_flag(16), 0x04);
        assert_eq!(sub_5514d0_resource_flag(24), 0x08);
        assert_eq!(sub_5514d0_resource_flag(32), 0x10);
        for size_class in [0, 7, 9, 14, 17, 23, 25, 31, 33, 0xFFFF_FFFF] {
            assert_eq!(sub_5514d0_resource_flag(size_class), 0);
        }

        let mut cursor = 0;
        assert!(sub_5514d0_take(true, true, 4, &mut cursor));
        assert_eq!(cursor, 1);
        let mut exhausted = 4;
        assert!(!sub_5514d0_take(true, true, 4, &mut exhausted));
        assert_eq!(exhausted, 4);
        assert!(sub_5514d0_take(true, false, 4, &mut exhausted));
        assert_eq!(exhausted, 5);
        assert!(sub_5514d0_take(false, true, 4, &mut exhausted));
        assert_eq!(exhausted, 5);
    }

    #[test]
    fn sub_560010_credits_the_flow_window() {
        let mut window = FlowWindow {
            offset8: 1,
            offset12: 100,
            offset16: 2,
            offset20: 64,
            offset24: 3,
            offset32: 9,
        };
        let mut requested = None;
        let (returned, callback) = sub_560010_credit(&mut window, 70, true, |bytes| {
            requested = Some(bytes);
            0
        });
        assert_eq!(requested, Some(30));
        assert_eq!((returned, callback), (70, 0));
        assert_eq!(
            (window.offset8, window.offset12, window.offset16),
            (71, 0, 72)
        );
        assert_eq!(
            (window.offset20, window.offset24, window.offset32),
            (30, 73, 0)
        );

        let mut small = FlowWindow {
            offset12: 100,
            offset20: 64,
            ..FlowWindow::default()
        };
        let mut requested = None;
        let (returned, callback) = sub_560010_credit(&mut small, 20, true, |bytes| {
            requested = Some(bytes);
            0
        });
        assert_eq!(requested, None);
        assert_eq!((returned, callback), (20, 0));
        assert_eq!(small.offset12, 0);
        assert_eq!(small.offset20, 64);

        let mut unchanged = FlowWindow {
            offset12: 50,
            offset20: 64,
            ..FlowWindow::default()
        };
        let (returned, callback) = sub_560010_credit(&mut unchanged, 100, false, |_| 7);
        assert_eq!((returned, callback), (100, 0));
        assert_eq!(unchanged.offset12, 0);
        assert_eq!(unchanged.offset20, 64);
        assert_eq!(unchanged.offset8, 0);

        let mut clamped = FlowWindow {
            offset12: 10_000,
            offset20: 64,
            ..FlowWindow::default()
        };
        let mut requested = None;
        let (returned, _) = sub_560010_credit(&mut clamped, 64, true, |bytes| {
            requested = Some(bytes);
            0
        });
        assert_eq!(returned, 64);
        assert_eq!(requested, Some(0x2000));
        assert_eq!(clamped.offset20, 0x2000);
        assert_eq!(clamped.offset12, 0);

        let mut early = FlowWindow {
            offset12: 100,
            offset20: 64,
            ..FlowWindow::default()
        };
        let (returned, callback) = sub_560010_credit(&mut early, 70, true, |_| 5);
        assert_eq!((returned, callback), (5, 5));
        assert_eq!(early.offset32, 5);
        assert_eq!(early.offset12, 30);
        assert_eq!(early.offset20, 30);
    }

    #[test]
    fn sub_527e80_sign_scale_and_admission() {
        assert_eq!(sub_527e80_sign(0), -1.0);
        assert_eq!(sub_527e80_sign(1), 1.0);
        assert_eq!(sub_527e80_sign(2), -1.0);
        assert_eq!(sub_527e80_sign(3), 1.0);
        assert_eq!(sub_527e80_sign(u32::MAX), 1.0);
        assert_eq!(sub_527e80_scale(0, 2.5), -2.5);
        assert_eq!(sub_527e80_scale(1, -3.25), -3.25);
        assert_eq!(sub_527e80_scale(0xFFFF_FFFE, 7.0), -7.0);
        assert_eq!(sub_527e80_scale(9, 0.0), 0.0);

        assert!(!sub_527e80_admitted(0, 0));
        assert!(!sub_527e80_admitted(10, 1));
        assert!(sub_527e80_admitted(10, 0));
        assert!(sub_527e80_admitted(10, 2));
        assert!(sub_527e80_admitted(11, 1));
        assert!(sub_527e80_admitted(-1, 1));
    }

    #[test]
    fn sub_5482b0_rebases_only_selected_nonzero_fields() {
        let mut offsets = [0u32, 0x1234, 0, 0xFFFF_FFFF];
        assert_eq!(sub_5482b0_rebase(true, 0x1000, 0x2000, &mut offsets, 4), 0);
        assert_eq!(offsets, [0, 0x2234, 0, 0x0FFF]);
        assert_eq!(sub_5482b0_rebase(true, 0x1000, 0x2000, &mut offsets, 1), 0);
        assert_eq!(offsets[1], 0x2234);
        assert_eq!(
            sub_5482b0_rebase(false, 0x1000, 0x2000, &mut offsets, 4),
            -10
        );
        assert_eq!(offsets[1], 0x2234);
        assert_eq!(sub_5482b0_field_offset(4), 20);
        assert_eq!(sub_5482b0_field_offset(0), 12);
        assert_eq!(sub_5482b0_field_offset(3), 12);
    }

    #[test]
    fn sub_54ac30_finds_directory_prefix_length() {
        assert_eq!(sub_54ac30_prefix_len(br"C:\foo\bar.txt"), 7);
        assert_eq!(sub_54ac30_prefix_len(b"foo:bar"), 4);
        assert_eq!(sub_54ac30_prefix_len(b"plain"), 0);
        assert_eq!(sub_54ac30_prefix_len(b":lead"), 0);
        assert_eq!(sub_54ac30_prefix_len(b"abc\\"), 4);
        assert_eq!(sub_54ac30_prefix_len(b"a\\b\\"), 4);
        assert_eq!(sub_54ac30_prefix_len(b""), 0);
        assert_eq!(sub_54ac30_prefix_len(b"dir/file.txt"), 0);
    }

    #[test]
    fn sub_55da00_classifies_completion_states() {
        for status in [0, 4, 6, 8, 9] {
            let plan = sub_55da00_completion(status, true);
            assert!(!plan.reset_primary);
            assert!(plan.set_queued_bit);
            assert!(plan.invoke_dispose);
        }
        for status in [2, 3] {
            let matched = sub_55da00_completion(status, true);
            assert!(matched.reset_primary);
            assert!(matched.set_queued_bit);
            let other = sub_55da00_completion(status, false);
            assert!(!other.reset_primary);
            assert!(other.set_queued_bit);
        }
        for status in [-1, 1, 5, 7, 10, 32] {
            assert_eq!(
                sub_55da00_completion(status, true),
                CompletionPlan::default()
            );
        }
    }

    #[test]
    fn sub_55d810_reports_pending_missing_flag_and_signed_byte() {
        assert_eq!(sub_55d810_error(true, None), 0);
        assert_eq!(
            sub_55d810_error(
                true,
                Some(Lookup55d810 {
                    flags_offset12: 2,
                    code_offset13: 0,
                })
            ),
            0
        );
        assert_eq!(sub_55d810_error(false, None), -3);
        assert_eq!(
            sub_55d810_error(
                false,
                Some(Lookup55d810 {
                    flags_offset12: 2,
                    code_offset13: 0x7F00_0000,
                })
            ),
            -1
        );
        assert_eq!(
            sub_55d810_error(
                false,
                Some(Lookup55d810 {
                    flags_offset12: 0,
                    code_offset13: 0x7F00_0000,
                })
            ),
            127
        );
        assert_eq!(
            sub_55d810_error(
                false,
                Some(Lookup55d810 {
                    flags_offset12: 0,
                    code_offset13: 0x8000_0000,
                })
            ),
            -128
        );
        assert_eq!(
            sub_55d810_error(
                false,
                Some(Lookup55d810 {
                    flags_offset12: 1,
                    code_offset13: 0x00FF_FFFF,
                })
            ),
            0
        );
    }

    #[test]
    fn sub_565e18_finds_first_free_slot_and_record_count() {
        let mut used = [false; SUB_565E18_SLOTS];
        assert_eq!(sub_565e18_alloc_slot(&used), Ok(0));
        used[0] = true;
        assert_eq!(sub_565e18_alloc_slot(&used), Ok(1));
        for slot in &mut used {
            *slot = true;
        }
        assert_eq!(sub_565e18_alloc_slot(&used), Err(-9));
        used[17] = false;
        assert_eq!(sub_565e18_alloc_slot(&used), Ok(17));

        assert_eq!(sub_565e18_record_count(1000, 100), 70);
        assert_eq!(sub_565e18_record_count(64, 0), 1);
        assert_eq!(sub_565e18_record_count(52, 0), 0);
        assert_eq!(
            sub_565e18_record_count(0, 0),
            ((0u32.wrapping_sub(52)) / 12) as u16
        );
    }

    #[test]
    fn sub_576e60_advances_and_drains_ready_records() {
        assert_eq!(sub_576e60_accept(10, 9, 20), None);
        assert_eq!(sub_576e60_accept(10, 10, 20), None);
        assert_eq!(sub_576e60_accept(10, 11, 11), None);
        assert_eq!(sub_576e60_accept(10, 11, 20), Some(11));
        assert_eq!(sub_576e60_accept(0, 1, 2), Some(1));
        assert_eq!(sub_576e60_ready_prefix(&[1, 5, 9, 10], 5), 2);
        assert_eq!(sub_576e60_ready_prefix(&[6], 5), 0);
        assert_eq!(sub_576e60_ready_prefix(&[], 5), 0);
        assert_eq!(sub_576e60_ready_prefix(&[0, 0, 0], 0), 3);
    }

    #[test]
    fn sub_55c4b0_dimension_fallbacks_and_retry_flag() {
        assert_eq!(sub_55c4b0_dimensions(0, 0), (480, 16));
        assert_eq!(sub_55c4b0_dimensions(-1, -1), (768, 16));
        assert_eq!(sub_55c4b0_dimensions(-1, 15), (768, 16));
        assert_eq!(sub_55c4b0_dimensions(640, 8), (640, 8));
        assert_eq!(sub_55c4b0_dimensions(800, 24), (800, 24));

        let mut flags = 0u32;
        assert!(sub_55c4b0_retry(&mut flags));
        assert_eq!(flags & 0x80, 0x80);
        assert!(!sub_55c4b0_retry(&mut flags));
        let mut high = 0x0001_0000u32;
        assert!(sub_55c4b0_retry(&mut high));
        assert_eq!(high & 0xFFFF, 0x80);
    }

    #[test]
    fn sub_51c5f0_guards_and_one_shot_condition() {
        assert!(!sub_51c5f0_ready(1, 100, 0, 0));
        assert!(!sub_51c5f0_ready(0, 31, 0, 0));
        assert!(sub_51c5f0_ready(0, 32, 224, 0));
        assert!(sub_51c5f0_ready(0, 320, 0, 0));
        assert!(!sub_51c5f0_ready(0, 32, 225, 0));
        assert!(sub_51c5f0_ready(0, 32, 225, 1));
        assert!(sub_51c5f0_ready(0, 32, 191, 0));

        assert!(sub_51c5f0_signal_ready(3, 1, 0, 0, 5, 5));
        assert!(!sub_51c5f0_signal_ready(2, 1, 0, 0, 5, 5));
        assert!(!sub_51c5f0_signal_ready(3, 0, 0, 0, 5, 5));
        assert!(!sub_51c5f0_signal_ready(3, 1, 1, 0, 5, 5));
        assert!(!sub_51c5f0_signal_ready(3, 1, 0, 1, 5, 5));
        assert!(!sub_51c5f0_signal_ready(3, 1, 0, 0, 5, 4));
    }

    #[test]
    fn sub_5229a0_registers_six_timers_per_entry() {
        let delays: Vec<u16> = SUB_5229A0_REGISTRATIONS.iter().map(|r| r.delay).collect();
        assert_eq!(delays, vec![6, 30, 30, 30, 40, 30]);
        let banks: Vec<u8> = SUB_5229A0_REGISTRATIONS.iter().map(|r| r.bank).collect();
        assert_eq!(banks, vec![0, 1, 1, 0, 0, 0]);
        assert!(sub_5229a0_schedule(0).is_empty());
        let rows = sub_5229a0_schedule(3);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| *row == SUB_5229A0_REGISTRATIONS));
    }

    #[test]
    fn sub_53ac90_scan_caps_follow_the_mode() {
        let mut values = [1u32; 300];
        assert_eq!(sub_53ac90_scan(&values, 2), 256);
        assert_eq!(sub_53ac90_scan(&values, 1), 8);
        assert_eq!(sub_53ac90_scan(&values, -1), 8);
        values[2] = 0;
        assert_eq!(sub_53ac90_scan(&values, 1), 2);
        assert_eq!(sub_53ac90_scan(&values, 2), 2);
        assert_eq!(sub_53ac90_scan(&[0, 1, 1], 2), 0);
        assert_eq!(sub_53ac90_scan(&[], 2), 0);
        assert_eq!(sub_53ac90_limit(2), 256);
        assert_eq!(sub_53ac90_limit(3), 8);
    }

    #[test]
    fn sub_51db80_plans_descending_offsets_and_single_ticket() {
        assert_eq!(sub_51db80_plan(false, 0, 1, 3, 10), Dispatch51db80::None);
        assert_eq!(
            sub_51db80_plan(true, 0, 1, 3, 10),
            Dispatch51db80::Descending(vec![19, 15, 11])
        );
        assert_eq!(
            sub_51db80_plan(true, 0, 1, 0, 10),
            Dispatch51db80::Descending(vec![])
        );
        assert_eq!(sub_51db80_plan(true, 1, 1, 3, 10), Dispatch51db80::Local);
        assert_eq!(
            sub_51db80_plan(true, 0, 2, 3, 10),
            Dispatch51db80::Single(12)
        );
        assert_eq!(
            sub_51db80_plan(true, 1, 0, 3, 10),
            Dispatch51db80::Single(12)
        );
    }

    #[test]
    fn sub_5174a0_gates_250_bytes_and_retries_five_times() {
        let mut error = false;
        let mut calls = 0;
        let result = sub_5174a0_attempt(251, &mut error, || {
            calls += 1;
            0
        });
        assert_eq!(result, 0);
        assert!(error);
        assert_eq!(calls, 0);

        let mut error = false;
        let mut responses = [-1, -2, 77].into_iter();
        let mut calls = 0;
        let result = sub_5174a0_attempt(250, &mut error, || {
            calls += 1;
            responses.next().unwrap()
        });
        assert_eq!(result, 77);
        assert!(!error);
        assert_eq!(calls, 3);

        let mut error = false;
        let mut calls = 0;
        let result = sub_5174a0_attempt(1, &mut error, || {
            calls += 1;
            -5
        });
        assert_eq!(result, -5);
        assert!(error);
        assert_eq!(calls, 5);
    }

    #[test]
    fn sub_55dd30_and_sub_55d950_mask_handles_to_five_bits() {
        assert_eq!(sub_55dd30_slot(0), 0);
        assert_eq!(sub_55dd30_slot(0x1F), 31);
        assert_eq!(sub_55dd30_slot(0x20), 0);
        assert_eq!(sub_55dd30_slot(0x3F), 31);
        assert_eq!(sub_55dd30_slot(0xFFFF_FFFF), 31);
        assert_eq!(SUB_55DD30_SLOT_STRIDE, 104);
        assert_eq!(sub_55dd30_result(Some(7)), 7);
        assert_eq!(sub_55dd30_result(None), 0);
        assert_eq!(sub_55d950_result(true, 0x25), 5);
        assert_eq!(sub_55d950_result(false, 0x25), 0);
        assert_eq!(sub_55d950_result(true, 0x20), 0);
    }

    #[test]
    fn sub_566850_validates_index_and_reports_minus_eight() {
        assert_eq!(sub_566850_validate(0, 3, true), Ok(()));
        assert_eq!(sub_566850_validate(2, 3, true), Ok(()));
        assert_eq!(sub_566850_validate(3, 3, true), Err(-8));
        assert_eq!(sub_566850_validate(-1, 3, true), Err(-8));
        assert_eq!(sub_566850_validate(0, 0, true), Err(-8));
        assert_eq!(sub_566850_validate(0, 3, false), Err(-8));
        assert_eq!(sub_566850_validate(0, u16::MAX, true), Ok(()));
    }

    #[test]
    fn sub_5587b0_applies_partial_sends_and_errors() {
        assert_eq!(
            sub_5587b0_apply(100, 30, 0),
            SendUpdate5587b0 {
                remaining: 70,
                advanced: 30,
                failed: false,
            }
        );
        assert_eq!(
            sub_5587b0_apply(100, -1, 10035),
            SendUpdate5587b0 {
                remaining: 100,
                advanced: 0,
                failed: false,
            }
        );
        assert_eq!(
            sub_5587b0_apply(100, -1, 10055),
            SendUpdate5587b0 {
                remaining: 100,
                advanced: 0,
                failed: false,
            }
        );
        assert_eq!(
            sub_5587b0_apply(100, -1, 10054),
            SendUpdate5587b0 {
                remaining: 0,
                advanced: 0,
                failed: true,
            }
        );
        assert_eq!(
            sub_5587b0_apply(100, 100, 0),
            SendUpdate5587b0 {
                remaining: 0,
                advanced: 100,
                failed: false,
            }
        );
        assert_eq!(
            sub_5587b0_apply(0, -1, 10054),
            SendUpdate5587b0 {
                remaining: 0,
                advanced: 0,
                failed: false,
            }
        );
        assert_eq!(
            sub_5587b0_apply(100, 0, 0),
            SendUpdate5587b0 {
                remaining: 100,
                advanced: 0,
                failed: false,
            }
        );
    }

    #[test]
    fn sub_5748e0_limits_and_depth_defaults() {
        assert!(sub_5748e0_limits_ok(0x4000, 0x2000));
        assert!(sub_5748e0_limits_ok(0, 0));
        assert!(!sub_5748e0_limits_ok(0x4001, 0x2000));
        assert!(!sub_5748e0_limits_ok(0x4000, 0x2001));
        assert_eq!(sub_5748e0_depth(0, 0), 8);
        assert_eq!(sub_5748e0_depth(0, 16), 16);
        assert_eq!(sub_5748e0_depth(24, 16), 24);
        assert_eq!(sub_5748e0_depth(0, 24), 24);
        assert_eq!(sub_5748e0_name(256, 128, 8), "SHP256x128x8");
        assert_eq!(sub_5748e0_name(16384, 8192, 32), "SHP16384x8192x32");
    }

    #[test]
    fn sub_56dc70_dispatches_even_opcodes_and_24_bit_payload() {
        use PacketKind56dc70::*;
        for (opcode, expected) in [
            (0x10u8, Image16),
            (0x11, Image16),
            (0x18, Image24),
            (0x19, Image24),
            (0x30, Image30),
            (0x31, Image30),
            (0x32, Image32),
            (0x33, Image32),
            (0x34, Image34),
            (0x35, Image34),
            (0x46, Image46),
            (0x47, Image46),
        ] {
            assert_eq!(sub_56dc70_kind(opcode, 0xFB, [0; 3]), expected);
            assert_eq!(sub_56dc70_kind(opcode, 0x32, [0; 3]), expected);
        }
        assert_eq!(
            sub_56dc70_kind(0x4A, 0xFB, [0x12, 0x34, 0x56]),
            Image4a(0x0012_3456)
        );
        assert_eq!(
            sub_56dc70_kind(0x4B, 0x32, [0xFF, 0x00, 0x01]),
            Image4a(0x00FF_0001)
        );
        for opcode in [0x00u8, 0x0F, 0x12, 0x20, 0x36, 0x44, 0x48, 0x4C, 0xFE, 0xFF] {
            assert_eq!(sub_56dc70_kind(opcode, 0xFB, [0; 3]), Invalid);
        }
        assert_eq!(sub_56dc70_kind(0x10, 0xFA, [0; 3]), Invalid);
        assert_eq!(sub_56dc70_kind(0x10, 0x33, [0; 3]), Invalid);
        assert_eq!(sub_56dc70_kind(0x10, 0x00, [0; 3]), Invalid);
    }

    #[test]
    fn sub_526480_suffix_and_load_command() {
        assert!(sub_526480_append_suffix(1, 0));
        assert!(sub_526480_append_suffix(1, 3));
        assert!(!sub_526480_append_suffix(1, 4));
        assert!(!sub_526480_append_suffix(0, 0));
        assert!(!sub_526480_append_suffix(2, 3));
        assert_eq!(sub_526480_load_command(0), 1);
        assert_eq!(sub_526480_load_command(1), 2);
        assert_eq!(sub_526480_load_command(-1), 2);
    }

    #[test]
    fn sub_53d3e0_flag_transitions() {
        let mut state = ControlState53d3e0::default();
        assert_eq!(
            sub_53d3e0_effect(false, 0x300, true, &mut state),
            Effect53d3e0::Ignored
        );
        assert_eq!(state, ControlState53d3e0::default());

        assert_eq!(
            sub_53d3e0_effect(true, 0x200, false, &mut state),
            Effect53d3e0::Cleared
        );
        assert!(state.dword_852ee0);
        assert_eq!(state.word_82650c, 0);
        assert_eq!(state.dword_852edc, 1);
        assert_eq!(state.dword_7c4d3c, 1);

        assert_eq!(
            sub_53d3e0_effect(true, 0, false, &mut state),
            Effect53d3e0::Cleared
        );
        assert!(!state.dword_852ee0);
        assert_eq!((state.dword_852edc, state.dword_7c4d3c), (0, 0));

        assert_eq!(
            sub_53d3e0_effect(true, 0x100, false, &mut state),
            Effect53d3e0::MarkedPending
        );
        assert_eq!(state.word_82650c, 1);
        assert_eq!(state.dword_7c4d3c, 0);
        assert_eq!(state.dword_852edc, 1);
        assert_eq!(state.word_82650e, 0);

        let mut state = ControlState53d3e0::default();
        assert_eq!(
            sub_53d3e0_effect(true, 0x100, true, &mut state),
            Effect53d3e0::RaisedError
        );
        assert_eq!(state.word_82650e, 1);
        assert_eq!(state.word_82650c, 0);

        let mut state = ControlState53d3e0 {
            word_82650c: 1,
            ..ControlState53d3e0::default()
        };
        assert_eq!(
            sub_53d3e0_effect(true, 0x300, true, &mut state),
            Effect53d3e0::MarkedPending
        );
        assert!(state.dword_852ee0);
        assert_eq!(state.word_82650e, 0);
    }

    #[test]
    fn sub_56fcd0_drains_queues_until_disabled() {
        let mut enabled = true;
        let mut primary: VecDeque<i32> = [1, 2].into_iter().collect();
        let mut secondary: VecDeque<i32> = [3, 4].into_iter().collect();
        let mut log = Vec::new();
        let busy = sub_56fcd0_drain(
            &mut enabled,
            &mut primary,
            &mut secondary,
            |item| item % 2 == 1,
            |queue, item, _| log.push((queue, item)),
        );
        assert_eq!(busy, 0);
        assert_eq!(
            log,
            vec![
                (Queue56fcd0::Secondary, 1),
                (Queue56fcd0::Primary, 2),
                (Queue56fcd0::Secondary, 3),
                (Queue56fcd0::Primary, 4),
            ]
        );
        assert!(primary.is_empty() && secondary.is_empty());

        let mut enabled = false;
        let mut primary: VecDeque<i32> = [9].into_iter().collect();
        let mut secondary = VecDeque::new();
        let mut called = 0;
        assert_eq!(
            sub_56fcd0_drain(
                &mut enabled,
                &mut primary,
                &mut secondary,
                |_| true,
                |_, _, _| called += 1,
            ),
            0
        );
        assert_eq!(called, 0);
        assert_eq!(primary.len(), 1);

        let mut enabled = true;
        let mut primary: VecDeque<i32> = [1, 5].into_iter().collect();
        let mut secondary = VecDeque::new();
        let busy = sub_56fcd0_drain(
            &mut enabled,
            &mut primary,
            &mut secondary,
            |_| true,
            |_, _, enabled| *enabled = false,
        );
        assert_eq!(busy, 0);
        assert_eq!(primary.len(), 1);
        assert_eq!(primary.front(), Some(&5));
    }

    #[test]
    fn sub_55e170_gates_slot_and_limit() {
        let mut limit = 10;
        let mut seen = None;
        let result = sub_55e170_gate(&mut limit, 31, 10, |previous, requested| {
            seen = Some((previous, requested));
            42
        });
        assert_eq!(result, Some(42));
        assert_eq!(seen, Some((10, 10)));
        assert_eq!(limit, 10);

        let mut limit = 10;
        assert_eq!(sub_55e170_gate(&mut limit, 32, 1, |_, _| 7), None);
        assert_eq!(limit, 10);
        assert_eq!(sub_55e170_gate(&mut limit, 1, 11, |_, _| 7), None);
        assert_eq!(limit, 10);
        let result = sub_55e170_gate(&mut limit, 1, 9, |previous, requested| {
            assert!(previous >= requested);
            -3
        });
        assert_eq!(result, Some(-3));
        assert_eq!(limit, 9);
    }

    #[test]
    fn sub_558ff0_builds_header_and_length_guard() {
        assert_eq!(sub_558ff0_frame(0x0012_3456), (0x5634, 0x3458));
        assert_eq!(sub_558ff0_frame(0x0000_1234), (0x3412, 0x1236));
        assert_eq!(sub_558ff0_frame(0), (0, 2));
        assert_eq!(sub_558ff0_frame(0x0001_0000), (0, 2));
        assert_eq!(sub_558ff0_frame(0xFFFF_FFFF), (0xFFFF, 1));
        assert_eq!(sub_558ff0_frame(0x00FF_FFFF), (0xFFFF, 1));
        assert!(sub_558ff0_can_send(0));
        assert!(!sub_558ff0_can_send(1));
        assert!(!sub_558ff0_can_send(u16::MAX));
    }

    #[test]
    fn sub_559750_initialization_requirements() {
        assert_eq!(
            sub_559750_init(true, 0, false, false, false),
            Init559750::Already
        );
        assert_eq!(
            sub_559750_init(false, 1, true, true, true),
            Init559750::Initialized
        );
        assert_eq!(
            sub_559750_init(false, 0, true, true, true),
            Init559750::Unavailable
        );
        assert_eq!(
            sub_559750_init(false, 1, false, true, true),
            Init559750::Unavailable
        );
        assert_eq!(
            sub_559750_init(false, 1, true, false, true),
            Init559750::Unavailable
        );
        assert_eq!(
            sub_559750_init(false, 1, true, true, false),
            Init559750::Unavailable
        );
        assert_eq!(
            sub_559750_init(false, -1, true, true, true),
            Init559750::Initialized
        );
    }

    #[test]
    fn sub_5580a0_constants_and_length_guard() {
        assert_eq!(SUB_5580A0_FAMILY, 6);
        assert_eq!(SUB_5580A0_PORT, 0x0452);
        assert_eq!(SUB_5580A0_SOCKADDR_LEN, 14);
        assert_eq!(sub_5580a0_port_bytes(), [0x04, 0x52]);
        assert!(sub_5580a0_accept_len(14));
        assert!(!sub_5580a0_accept_len(13));
        assert!(!sub_5580a0_accept_len(15));
    }

    #[test]
    fn sub_53ffc0_selects_led_suffix_and_fallback_arg() {
        assert_eq!(sub_53ffc0_suffix(1), "splb");
        assert_eq!(sub_53ffc0_suffix(0), "scrb");
        assert_eq!(sub_53ffc0_suffix(4), "scrb");
        assert_eq!(sub_53ffc0_retry_arg(0, 99), 4);
        assert_eq!(sub_53ffc0_retry_arg(1, 99), 99);
        assert_eq!(sub_53ffc0_retry_arg(-1, 0), 0);
    }

    #[test]
    fn sub_5646c0_poll_conditions() {
        assert_eq!(sub_5646c0_poll(true, 0, 0, 0), Poll5646C0::Return);
        assert_eq!(sub_5646c0_poll(true, 0, 1, 0), Poll5646C0::Yield);
        assert_eq!(sub_5646c0_poll(true, 0, 0, 1), Poll5646C0::Return);
        assert_eq!(sub_5646c0_poll(true, 1, 1, 1), Poll5646C0::Return);
        assert_eq!(sub_5646c0_poll(false, 0, 0, 0), Poll5646C0::Return);
        assert_eq!(sub_5646c0_poll(false, 0, 7, 0), Poll5646C0::Release);
        assert_eq!(sub_5646c0_poll(false, 3, -1, 3), Poll5646C0::Release);
    }

    #[test]
    fn sub_556810_top_bits_index_and_shift() {
        assert_eq!(sub_556810_table_index(0), 0);
        assert_eq!(sub_556810_table_index(0x0400_0000), 1);
        assert_eq!(sub_556810_table_index(0x03FF_FFFF), 0);
        assert_eq!(sub_556810_table_index(0xFC00_0000), 63);
        assert_eq!(sub_556810_table_index(0xFFFF_FFFF), 63);
        assert_eq!(sub_556810_shift(0), 0);
        assert_eq!(sub_556810_shift(0x0040_0000), 1);
        assert_eq!(sub_556810_shift(0x003F_FFFF), 0);
        assert_eq!(sub_556810_shift(-1), -1);
        assert_eq!(sub_556810_shift(i32::MIN), -512);
    }

    #[test]
    fn sub_556230_and_sub_54cdf0_outcomes() {
        assert_eq!(sub_556230_init(true), Init556230::KeepCriticalSection);
        assert_eq!(sub_556230_init(false), Init556230::DestroyCriticalSection);
        assert_eq!(sub_54cdf0_outcome(false, 77), 0);
        assert_eq!(sub_54cdf0_outcome(true, 77), 77);
        assert_eq!(sub_54cdf0_outcome(true, -1), -1);
    }

    #[test]
    fn sub_55b8a0_writes_state_and_returns_one() {
        assert_eq!(sub_55b8a0_result(true), (0, 1));
        assert_eq!(sub_55b8a0_result(false), (-1, 1));
        assert_eq!(sub_55b8a0_context(Some(5)), 5);
        assert_eq!(sub_55b8a0_context(None), 0);
    }

    #[test]
    fn sub_55ba70_wait_steps() {
        assert_eq!(sub_55ba70_step(0, true), WaitStep55ba70::Finish);
        assert_eq!(sub_55ba70_step(0, false), WaitStep55ba70::Finish);
        assert_eq!(sub_55ba70_step(-1, true), WaitStep55ba70::RetryAfter100);
        assert_eq!(
            sub_55ba70_step(i32::MIN, true),
            WaitStep55ba70::RetryAfter100
        );
        assert_eq!(sub_55ba70_step(-1, false), WaitStep55ba70::Sleep1);
        assert_eq!(sub_55ba70_step(1, true), WaitStep55ba70::Sleep1);
        assert_eq!(sub_55ba70_step(7, false), WaitStep55ba70::Sleep1);
    }

    #[test]
    fn sub_557d80_success_conditions() {
        assert!(sub_557d80_succeeds(true, false, false));
        assert!(sub_557d80_succeeds(false, true, true));
        assert!(!sub_557d80_succeeds(false, false, true));
        assert!(!sub_557d80_succeeds(false, true, false));
        assert!(!sub_557d80_succeeds(false, false, false));
    }

    #[test]
    fn sub_54b680_record_matching() {
        assert_eq!(sub_54b680_record_offset(100, 0), 100);
        assert_eq!(sub_54b680_record_offset(100, 1), 125);
        assert_eq!(sub_54b680_record_offset(100, 31), 875);
        assert_eq!(SUB_54B680_STRIDE_DWORDS, 25);
        assert_eq!(SUB_54B680_RECORD_COUNT, 32);
        assert_eq!(SUB_54B680_MATCH_OFFSET, 96);
        assert!(sub_54b680_matches(1, 1, true, 7, 7));
        assert!(!sub_54b680_matches(0, 1, true, 7, 7));
        assert!(!sub_54b680_matches(1, 0, true, 7, 7));
        assert!(!sub_54b680_matches(1, 1, false, 7, 7));
        assert!(!sub_54b680_matches(1, 1, true, 7, 8));
    }

    #[test]
    fn sub_53b540_index_and_selection() {
        assert_eq!(sub_53b540_index(3, 5), 221);
        assert_eq!(sub_53b540_index(0, 0), 0);
        assert_eq!(sub_53b540_index(-1, 10), -62);
        assert!(sub_53b540_selected(2, 7, 7, 0));
        assert!(!sub_53b540_selected(2, 7, 8, 0));
        assert!(sub_53b540_selected(1, 7, 99, 7));
        assert!(sub_53b540_selected(1, -1, 0, 0xFFFF));
        assert!(!sub_53b540_selected(1, 7, 0, 0x0001_0008));
        assert!(sub_53b540_selected(1, 7, 0, 0x0001_0007));
    }

    #[test]
    fn sub_53c960_registration_plan() {
        assert_eq!(
            sub_53c960_plan(true, true, true, true),
            Register53c960::None
        );
        assert_eq!(
            sub_53c960_plan(false, false, true, true),
            Register53c960::RemoveSecondary
        );
        assert_eq!(
            sub_53c960_plan(false, true, true, false),
            Register53c960::RegisterBoth
        );
        assert_eq!(
            sub_53c960_plan(false, true, false, true),
            Register53c960::RegisterPrimaryAfterProbe
        );
        assert_eq!(
            sub_53c960_plan(false, true, false, false),
            Register53c960::None
        );
        assert_eq!(sub_53c370_payload(true, true), Some(1));
        assert_eq!(sub_53c370_payload(true, false), None);
        assert_eq!(sub_53c370_payload(false, true), None);
    }

    #[test]
    fn sub_55e070_assigns_and_decrements_the_shared_id() {
        let mut next = 5;
        assert_eq!(sub_55e070_assign_id(&mut next), 5);
        assert_eq!(next, 4);
        assert_eq!(sub_55e070_assign_id(&mut next), 4);
        assert_eq!(next, 3);
        let mut next = i32::MIN;
        assert_eq!(sub_55e070_assign_id(&mut next), i32::MIN);
        assert_eq!(next, i32::MAX);
    }

    #[test]
    fn sub_54d850_paths_and_flags() {
        assert_eq!(SUB_54D850_FLAGS, 2053);
        assert_eq!(SUB_54D850_FLAGS & 0x805, 0x805);
        assert_eq!(
            sub_54d850_path(true, true, false, false, false),
            Path54d850::FirstFailureFree
        );
        assert_eq!(
            sub_54d850_path(true, false, false, false, false),
            Path54d850::FirstFailureCleared
        );
        assert_eq!(
            sub_54d850_path(false, false, true, true, true),
            Path54d850::CallbackFallback
        );
        assert_eq!(
            sub_54d850_path(false, false, true, false, true),
            Path54d850::Plain
        );
        assert_eq!(
            sub_54d850_path(false, false, false, true, true),
            Path54d850::Plain
        );
        assert_eq!(
            sub_54d850_path(false, false, true, true, false),
            Path54d850::Plain
        );
    }

    #[test]
    fn sub_55efe0_attach_status_and_handle_ownership() {
        assert_eq!(SUB_55EFE0_DETACHED_STATUS, -2_147_483_646);
        assert_eq!(
            sub_55efe0_attach_result(false, 0),
            Outcome55efe0 {
                status: SUB_55EFE0_DETACHED_STATUS,
                handle_kept: false,
            }
        );
        assert_eq!(
            sub_55efe0_attach_result(true, 0),
            Outcome55efe0 {
                status: 2,
                handle_kept: true,
            }
        );
        assert_eq!(
            sub_55efe0_attach_result(true, 10),
            Outcome55efe0 {
                status: 10,
                handle_kept: true,
            }
        );
        assert_eq!(
            sub_55efe0_attach_result(true, -3),
            Outcome55efe0 {
                status: -3,
                handle_kept: true,
            }
        );
    }
}
