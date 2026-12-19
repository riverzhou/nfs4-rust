//! Retail function alignment batch 236.
//!
//! Each item models a function from the retail 4.50 executable using the
//! Hex-Rays listing under `re/decompiled/all`. The address in every doc comment
//! is the original function entry (image base `0x00400000`); tests assert the
//! numeric constants, formulas, and branch outcomes from those listings.

/// `StartAddress` (0x005464F0): thread entry point. It clears the parameter's
/// handle slot, runs the primary callback when present and otherwise the
/// fallback, and always returns zero.
pub fn run_start_address<P, F>(primary: Option<P>, fallback: F) -> u32
where
    P: FnOnce(),
    F: FnOnce(),
{
    if let Some(primary) = primary {
        primary();
    } else {
        fallback();
    }
    0
}

/// `sub_55CE20` (0x0055CE20): entry gate. Returns 1 on a name mismatch, or
/// when the incoming name is empty and the lookup failed; otherwise 0.
pub fn sub_55ce20_gate(incoming_empty: bool, names_equal: bool, lookup_found: bool) -> u8 {
    if !incoming_empty && !names_equal {
        return 1;
    }
    if !lookup_found && incoming_empty {
        return 1;
    }
    0
}

/// `sub_55B1E0` (0x0055B1E0): first accepted table entry with value no larger
/// than the record limit; an environment override wins when present.
pub fn sub_55b1e0_pick(entries: &[(u32, bool)], limit: u32, env_override: Option<u32>) -> u32 {
    if let Some(value) = env_override {
        return value;
    }
    for &(value, accepted) in entries {
        if accepted && value <= limit {
            return value;
        }
    }
    0
}

/// `sub_5600A0` (0x005600A0): requested callback length is capped at `0x2000`.
pub fn sub_5600a0_clamped_size(requested: i32) -> i32 {
    requested.min(0x2000)
}

/// `sub_565318` (0x00565318): select a handler slot from effect flags and
/// event/type arguments. `event == 7` rewrites flag-4/flag-8 slots to 16/20,
/// `event == 9` rewrites a flag-4 slot to 24. Kind 0 adds 3, kind 1 adds 1
/// only when `a10 > 0`, and kind 2 adds 2.
pub fn sub_565318_slot(flags: u8, event: i32, handler_kind: i32, a10: i32) -> Option<i32> {
    let mut slot = if flags & 4 != 0 {
        8
    } else if flags & 8 != 0 {
        12
    } else if flags & 1 != 0 {
        0
    } else if flags & 2 != 0 {
        4
    } else {
        return None;
    };
    if event == 7 {
        if flags & 4 != 0 {
            slot = 16;
        } else if flags & 8 != 0 {
            slot = 20;
        }
    } else if event == 9 && flags & 4 != 0 {
        slot = 24;
    }
    match handler_kind {
        0 => slot += 3,
        1 if a10 > 0 => slot += 1,
        2 => slot += 2,
        _ => {}
    }
    Some(slot)
}

/// `sub_565318` (0x00565318): callback length is clamped to `0x80000`.
pub fn sub_565318_clamp_len(len: u32) -> u32 {
    len.min(0x80000)
}

/// `sub_55F430` (0x0055F430): the completion field becomes 1 only when both
/// the readiness probe and the wait probe report success; failures return 0.
pub fn sub_55f430_result(ready_ok: bool, wait_ok: bool) -> i32 {
    i32::from(ready_ok && wait_ok)
}

/// `sub_573D80` (0x005573D80): acquire the window critical section. Returns
/// (acquired, shown); showing uses ShowWindow command 6.
pub fn sub_573d80_acquire(
    mutex_present: bool,
    early_failure: bool,
    hwnd_present: bool,
) -> (bool, bool) {
    if early_failure || !mutex_present {
        return (false, false);
    }
    (true, hwnd_present)
}

/// `sub_5492B8` (0x005492B8): error precedence. A negative base init yields
/// -1, a missing channel or failed probe yields -16, success has no error.
pub fn sub_5492b8_error(init_negative: bool, channel_ok: bool) -> Option<i32> {
    if init_negative {
        Some(-1)
    } else if !channel_ok {
        Some(-16)
    } else {
        None
    }
}

/// `sub_549DC4` (0x00549DC4): state update after comparing identifiers. A
/// mismatch with a nonzero prefix word enters state 2; otherwise a state other
/// than 1 becomes 1 and an existing state 1 is preserved.
pub fn sub_549dc4_next_state(ids_equal: bool, prefix_word: u16, state: u8) -> u8 {
    if !ids_equal && prefix_word != 0 {
        return 2;
    }
    if state != 1 {
        1
    } else {
        state
    }
}

/// `sub_553D10` (0x00553D10): async-reader allocation is `40 * (2 * streams) +
/// 140` bytes.
pub fn sub_553d10_alloc_size(streams: u32) -> u32 {
    40 * (2 * streams) + 140
}

/// `sub_5651A8` (0x005651A8): three tables are aligned up to eight bytes and
/// the 32 voice records of 3556 bytes (113792 total) are cleared.
pub const RETAIL_VOICE_RECORD_BYTES: u32 = 113792;
pub const RETAIL_VOICE_RECORD_STRIDE: u32 = 3556;

/// `sub_5651A8` (0x005651A8): `(ptr + 7) & !7`.
pub fn align8_up(ptr: u32) -> u32 {
    (ptr + 7) & !7
}

/// `sub_5651A8` (0x005651A8): zero-fill stride count.
pub fn sub_5651a8_voice_record_count() -> u32 {
    RETAIL_VOICE_RECORD_BYTES / RETAIL_VOICE_RECORD_STRIDE
}

/// `sub_557B10` (0x00557B10): connect sockaddr with family 6 and the
/// network-order port in bytes 12..14.
pub fn sub_557b10_sockaddr(port: u16) -> [u8; 14] {
    let mut addr = [0u8; 14];
    addr[0..2].copy_from_slice(&6u16.to_le_bytes());
    addr[12..14].copy_from_slice(&port.to_be_bytes());
    addr
}

/// `sub_557C60` (0x00557C60): a converted value must fit in one byte.
pub fn sub_557c60_accept_value(value: u32) -> Option<u8> {
    u8::try_from(value).ok()
}

/// `sub_557C60` (0x00557C60): completion requires ten converted values, then
/// writes `bswap(a3) >> 16` as the trailing word.
pub fn sub_557c60_finish(count: u32, a3: u32) -> Option<u16> {
    if count < 10 {
        None
    } else {
        Some((a3.swap_bytes() >> 16) as u16)
    }
}

/// `sub_55EC90` (0x0055EC90): true only when the query succeeds, its length
/// does not exceed the buffer, and the set call succeeds. The byte at offset
/// 92 is masked with 0xF8 before the set call.
pub const RETAIL_COMM_MASK: u8 = 0xF8;

/// `sub_55EC90` (0x0055EC90): guarded boolean result.
pub fn sub_55ec90_result(query_error: bool, oversized: bool, set_ok: bool) -> bool {
    !query_error && !oversized && set_ok
}

/// `sub_567A60` (0x00567A60): valid table indices are `0 <= id < count`.
pub fn sub_567a60_index_ok(id: i32, count: i32) -> bool {
    id >= 0 && id < count
}

/// `sub_567A60` (0x00567A60): the output index is `~id`.
pub fn sub_567a60_negate_index(id: i32) -> i32 {
    !id
}

/// `__InitAccessH__0` (0x00569624): allocate a slot. The first zero entry is
/// reused; otherwise the handle is appended and its old length returned.
pub fn init_access_handle_slots(slots: &mut Vec<u32>, handle: u32) -> usize {
    if let Some(index) = slots.iter().position(|&value| value == 0) {
        slots[index] = handle;
        index
    } else {
        let index = slots.len();
        slots.push(handle);
        index
    }
}

/// `sub_56ABB0` (0x0056ABB0): returns (success, released). Failed creation
/// returns null; a failed decode releases the created resource.
pub fn sub_56abb0_outcome(create_ok: bool, decode_ok: bool) -> (bool, bool) {
    if !create_ok {
        (false, false)
    } else if decode_ok {
        (true, false)
    } else {
        (false, true)
    }
}

/// `sub_56F830` (0x0056F830): stack buffer size is `12 * frames` bytes.
pub fn sub_56f830_frame_bytes(frames: i32) -> i32 {
    12 * frames
}

/// `sub_56F830` (0x0056F830): forwarded encoded count is `count - 1`.
pub fn sub_56f830_forwarded(count: i32) -> i32 {
    count - 1
}

/// `sub_571670` (0x00571670): release one reference. A zero reference is a
/// no-op; otherwise the old count one signals the last release.
pub fn sub_571670_release(reference: u32) -> (u32, bool) {
    if reference == 0 {
        (0, false)
    } else {
        (reference - 1, reference == 1)
    }
}

/// `sub_5777B0` (0x005777B0): pre-decrement a count and report whether it
/// reached zero.
pub fn sub_5777b0_countdown(counter: &mut i32) -> bool {
    *counter -= 1;
    *counter == 0
}

/// `sub_57CCA0` (0x0057CCA0): compressed-header check. Bit 7 selects the
/// expanded form and is cleared; the remaining seven bits are preserved.
pub fn sub_57cca0_header(flags: u8) -> (bool, u8) {
    (flags & 0x80 != 0, flags & 0x7F)
}

/// `sub_57CCA0` (0x0057CCA0): the expanded form adds 16 bytes.
pub fn sub_57cca0_expanded_size(base: u32, expanded: bool) -> u32 {
    if expanded {
        base + 16
    } else {
        base
    }
}

/// `sub_57B71B` (0x0057B71B): the 0x10000 fraction fast path writes the
/// output count directly.
pub fn sub_57b71b_fast_path(fraction: u32, count: u32) -> Option<u32> {
    if fraction == 0x10000 {
        Some(count)
    } else {
        None
    }
}

/// `sub_57B71B` (0x0057B71B): split a 16.16 step into its integer part and
/// the fractional accumulator shifted into the high word.
pub fn sub_57b71b_step(fraction: u32) -> (u32, u32) {
    (fraction >> 16, (fraction & 0xFFFF) << 16)
}

/// `sub_57B71B` (0x0057B71B): one phase advance. The carry of the low-word
/// fraction addition is added to the index together with the integer step.
pub fn sub_57b71b_advance(index: u32, phase: u32, fraction_low: u32, integer: u32) -> (u32, u32) {
    let sum = u64::from(phase) + u64::from(fraction_low);
    let next = index.wrapping_add(integer).wrapping_add((sum >> 32) as u32);
    (next, sum as u32)
}

/// `sub_57B86B` (0x0057B86B): stereo variant; each output is eight bytes.
pub fn sub_57b86b_pair_stride(frames: u32) -> u32 {
    8 * frames
}

/// `sub_57B86B` (0x0057B86B): split the 16.16 step as on the mono path.
pub fn sub_57b86b_step(fraction: u32) -> (u32, u32) {
    sub_57b71b_step(fraction)
}

/// `sub_57B86B` (0x0057B86B): phase advance for the stereo decoder.
pub fn sub_57b86b_advance(index: u32, phase: u32, fraction_low: u32, integer: u32) -> (u32, u32) {
    sub_57b71b_advance(index, phase, fraction_low, integer)
}

/// `sub_586060` (0x00586060): early returns. Zero capacity gives -1, a
/// nonpositive request gives 1, otherwise the writer continues.
pub fn sub_586060_precheck(total: u32, length: i32) -> Option<i32> {
    if total == 0 {
        Some(-1)
    } else if length <= 0 {
        Some(1)
    } else {
        None
    }
}

/// `sub_586060` (0x00586060): next chunk is the minimum of the request,
/// remaining capacity, and pending window.
pub fn sub_586060_chunk(length: i32, total: i32, pos: i32, pending: i32) -> i32 {
    length.min(total - pos).min(pending)
}

/// `sub_585EE8` (0x00585EE8): plan a 16-bit writer advance as
/// `(new_pos, written, zero_tail)`; no write happens once `pos >= total`.
pub fn sub_585ee8_split(pos: u32, total: u32, length: u32) -> Option<(u32, u32, u32)> {
    if pos >= total {
        return None;
    }
    let room = total - pos;
    let written = length.min(room);
    let zero_tail = (u64::from(pos) + u64::from(length)).saturating_sub(u64::from(total)) as u32;
    Some((pos.wrapping_add(length), written, zero_tail))
}

/// `sub_586478` (0x00586478): the 32-bit writer shares the same split rule.
pub fn sub_586478_split(pos: u32, total: u32, length: u32) -> Option<(u32, u32, u32)> {
    sub_585ee8_split(pos, total, length)
}

/// `sub_541270` (0x00541270): always returns 1; cleanup runs only when the
/// event is 9 and the dword at offset 92 is nonzero.
pub fn sub_541270_result(event: i32, field_nonzero: bool) -> (i32, bool) {
    (1, event == 9 && field_nonzero)
}

/// `sub_55E2E0` (0x0055E2E0): when `checked` is true the two values must be
/// equal; otherwise the default result is true.
pub fn sub_55e2e0_result(checked: bool, expected: i32, actual: i32) -> bool {
    !checked || expected == actual
}

/// `sub_515FF0` (0x00515FF0): colour decision table. Precedence: equal high
/// word -> -1; word at +48 == 1 -> -8388608; byte at +828 == 4 -> -7307136;
/// otherwise -13305387.
pub fn sub_515ff0_color(high_word_equal: bool, word_48: u16, byte_828: u8) -> i32 {
    if high_word_equal {
        -1
    } else if word_48 == 1 {
        -8_388_608
    } else if byte_828 == 4 {
        -7_307_136
    } else {
        -13_305_387
    }
}

/// `sub_515FF0` (0x00515FF0): the visible return value is always 1.
pub fn sub_515ff0_return_value() -> i32 {
    1
}

/// `sub_524100` (0x00524100): equal table entry and current value yield 0;
/// otherwise the entry is refreshed and the result is 1.
pub fn sub_524100_changed(table_entry: u32, current: u32) -> (i32, bool) {
    if table_entry == current {
        (0, false)
    } else {
        (1, true)
    }
}

/// `sub_514760` (0x00514760): login mode flag. Mode 1 continues into the
/// account flow; mode 3 sets the flag to 1; other modes leave it 0.
pub fn sub_514760_mode_flag(mode: i32) -> Option<u8> {
    match mode {
        1 => None,
        3 => Some(1),
        _ => Some(0),
    }
}

/// `sub_52DB50` (0x0052DB50): queue registration state. A zero prior state is
/// replaced with 1 and asks the caller to start the worker.
pub fn sub_52db50_queue_state(prev_state: i32) -> (i32, bool) {
    if prev_state == 0 {
        (1, true)
    } else {
        (prev_state, false)
    }
}

/// `sub_55EBE0` (0x0055EBE0): modem comm-property probe constants: packet
/// length 4096 and provider spec 0xE73CF52E. Success needs both the open and
/// the property query to succeed.
pub const RETAIL_COMM_PACKET_LENGTH: u32 = 4096;
pub const RETAIL_COMM_PROV_SPEC1: i32 = -415_435_474;

/// `sub_55EBE0` (0x0055EBE0): boolean probe result.
pub fn sub_55ebe0_result(open_ok: bool, properties_ok: bool) -> i32 {
    i32::from(open_ok && properties_ok)
}

/// `sub_550390` (0x00550390): negative mode index falls back to 640x480x16.
pub fn sub_550390_default_mode(index: i32) -> Option<(u32, u32, u32)> {
    if index < 0 {
        Some((640, 480, 16))
    } else {
        None
    }
}

/// `sub_550390` (0x00550390): classify the mode-change result. Success needs
/// a zero create result and matching bit depth; 225 maps to -1; every other
/// mismatch marks the entry and returns 0.
pub fn sub_550390_mode_result(
    create_result: u32,
    selected_bpp: u32,
    actual_bpp: u32,
) -> (i32, bool) {
    if create_result == 0 && selected_bpp == actual_bpp {
        (1, false)
    } else if create_result == 225 {
        (-1, false)
    } else {
        (0, true)
    }
}

/// `sub_54E920` (0x0054E920): window style and extended style. Fullscreen
/// (byte 1121 != 0) uses ex-style 8 and adds 0x80000000. Windowed uses
/// ex-style 0x40000; when `dword_5C3934 & 0x20` is set the style gets
/// 0xCF0000, otherwise ex-style becomes 262400 and the style gets
/// 0x800000 | 0xCA0000.
pub fn sub_54e920_style(fullscreen: bool, windowed_flag: bool, base: u32) -> (u32, u32) {
    if fullscreen {
        (8, base | 0x8000_0000)
    } else if windowed_flag {
        (0x40000, base | 0x00CF_0000)
    } else {
        (262_400, base | 0x0080_0000 | 0x00CA_0000)
    }
}

/// `sub_54E920` (0x0054E920): initial window position is the stored pair when
/// present, otherwise (-8192, -8192).
pub fn sub_54e920_origin(stored: bool, x: i32, y: i32) -> (i32, i32) {
    if stored {
        (x, y)
    } else {
        (-8192, -8192)
    }
}

/// `sub_588188` (0x005588188): default channel value and advance for each low
/// two-bit selector when the table is empty: 0/2 -> (0, 1), 1 -> (0xC0000000,
/// 2), 3 -> (0x40000000, 2).
pub fn sub_588188_default_channel(selector: u32) -> (i32, u32) {
    match selector & 3 {
        0 | 2 => (0, 1),
        1 => (-1_073_741_824, 2),
        _ => (1_073_741_824, 2),
    }
}

/// `sub_513E80` (0x00513E80): initial output flag: mode 3 sets it to 1 and
/// every other mode leaves it at 0; mode 1 still needs the account strings.
pub fn sub_513e80_initial_flag(mode: i32) -> u8 {
    u8::from(mode == 3)
}

/// `sub_513E80` (0x00513E80): only mode 1 enters the string-dependent path.
pub fn sub_513e80_needs_account_strings(mode: i32) -> bool {
    mode == 1
}

/// `sub_542520` (0x00542520): overlay names use the `DRP<id>` and `SPL<id>`
/// format strings; the weather texture path appends `weather.fsh`.
pub fn sub_542520_overlay_names(weather_id: u32) -> (String, String) {
    (format!("DRP{weather_id}"), format!("SPL{weather_id}"))
}

/// `sub_542520` (0x00542520): weather texture path.
pub fn sub_542520_weather_file(base: &str) -> String {
    format!("{base}weather.fsh")
}

/// `sub_515A70` (0x00515A70): the callback mode is 2 when the flag is nonzero
/// and 1 otherwise; the fixed trailing arguments are 7 and 2.
pub fn sub_515a70_mode(flag: bool) -> u32 {
    if flag {
        2
    } else {
        1
    }
}

/// `sub_515A70` (0x00515A70): fixed trailing arguments.
pub const RETAIL_ACCOUNT_FLAGS: u32 = 7;

/// `sub_515A70` (0x00515A70): fixed trailing count.
pub const RETAIL_ACCOUNT_COUNT: u32 = 2;

/// `sub_574D10` (0x00574D10): the two strings are joined in place. The result
/// length is the first string length plus one; `~length` is passed to the
/// completion helper and the first dword is the little-endian first four bytes.
pub fn sub_574d10_joined_length(first: &[u8], second: &[u8]) -> u32 {
    (first.len() + second.len() + 1) as u32
}

/// `sub_574D10` (0x00574D10): first length plus one, bitwise complemented.
pub fn sub_574d10_complement(first_len: usize) -> i32 {
    !((first_len + 1) as i32)
}

/// `sub_574D10` (0x00574D10): little-endian dword at the start of the buffer.
pub fn sub_574d10_first_dword(bytes: &[u8]) -> u32 {
    let mut word = [0u8; 4];
    let n = bytes.len().min(4);
    word[..n].copy_from_slice(&bytes[..n]);
    u32::from_le_bytes(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn start_address_prefers_primary_and_returns_zero() {
        let calls = Cell::new(0);
        let ret = run_start_address(Some(|| calls.set(calls.get() + 1)), || {
            panic!("fallback must not run")
        });
        assert_eq!((ret, calls.get()), (0, 1));
        let ret = run_start_address(None::<fn()>, || calls.set(calls.get() + 10));
        assert_eq!((ret, calls.get()), (0, 11));
    }

    #[test]
    fn entry_gate_truth_table() {
        assert_eq!(sub_55ce20_gate(false, false, true), 1);
        assert_eq!(sub_55ce20_gate(false, true, false), 0);
        assert_eq!(sub_55ce20_gate(true, false, false), 1);
        assert_eq!(sub_55ce20_gate(true, false, true), 0);
        let entries = [(300, true), (100, false), (120, true), (90, true)];
        assert_eq!(sub_55b1e0_pick(&entries, 200, None), 120);
        assert_eq!(sub_55b1e0_pick(&entries, 200, Some(99)), 99);
        assert_eq!(sub_55b1e0_pick(&entries, 50, None), 0);
        assert_eq!(sub_5600a0_clamped_size(0x2000), 0x2000);
        assert_eq!(sub_5600a0_clamped_size(0x2001), 0x2000);
        assert_eq!(sub_5600a0_clamped_size(17), 17);
    }

    #[test]
    fn effect_slot_selection_and_clamp() {
        assert_eq!(sub_565318_slot(4, 0, 3, 0), Some(8));
        assert_eq!(sub_565318_slot(8, 0, 3, 0), Some(12));
        assert_eq!(sub_565318_slot(1, 0, 3, 0), Some(0));
        assert_eq!(sub_565318_slot(2, 0, 3, 0), Some(4));
        assert_eq!(sub_565318_slot(0, 0, 0, 0), None);
        assert_eq!(sub_565318_slot(4, 7, 0, 0), Some(19));
        assert_eq!(sub_565318_slot(8, 7, 0, 0), Some(23));
        assert_eq!(sub_565318_slot(4, 9, 2, 0), Some(26));
        assert_eq!(sub_565318_slot(1, 0, 1, 0), Some(0));
        assert_eq!(sub_565318_slot(1, 0, 1, 5), Some(1));
        assert_eq!(sub_565318_clamp_len(0x80000), 0x80000);
        assert_eq!(sub_565318_clamp_len(0x80001), 0x80000);
        assert_eq!(sub_565318_clamp_len(7), 7);
    }

    #[test]
    fn completion_and_error_result_tables() {
        assert_eq!(sub_55f430_result(true, true), 1);
        assert_eq!(sub_55f430_result(true, false), 0);
        assert_eq!(sub_55f430_result(false, true), 0);
        assert_eq!(sub_55f430_result(false, false), 0);
        assert_eq!(sub_573d80_acquire(true, false, true), (true, true));
        assert_eq!(sub_573d80_acquire(true, false, false), (true, false));
        assert_eq!(sub_573d80_acquire(false, false, true), (false, false));
        assert_eq!(sub_573d80_acquire(true, true, true), (false, false));
        assert_eq!(sub_5492b8_error(true, false), Some(-1));
        assert_eq!(sub_5492b8_error(false, false), Some(-16));
        assert_eq!(sub_5492b8_error(false, true), None);
        assert_eq!(sub_549dc4_next_state(true, 0, 0), 1);
        assert_eq!(sub_549dc4_next_state(true, 7, 1), 1);
        assert_eq!(sub_549dc4_next_state(true, 7, 4), 1);
        assert_eq!(sub_549dc4_next_state(false, 0, 0), 1);
        assert_eq!(sub_549dc4_next_state(false, 1, 0), 2);
    }

    #[test]
    fn allocation_and_alignment_formulas() {
        assert_eq!(sub_553d10_alloc_size(0), 140);
        assert_eq!(sub_553d10_alloc_size(1), 220);
        assert_eq!(sub_553d10_alloc_size(2), 300);
        assert_eq!(align8_up(0x9F0420), 0x9F0420);
        assert_eq!(align8_up(0x9F0421), 0x9F0428);
        assert_eq!(align8_up(0x9F4D90), 0x9F4D90);
        assert_eq!(sub_5651a8_voice_record_count(), 32);
        assert_eq!(RETAIL_VOICE_RECORD_BYTES, 32 * 3556);
    }

    #[test]
    fn sockaddr_value_and_comm_checks() {
        let addr = sub_557b10_sockaddr(0x0452);
        assert_eq!(&addr[0..2], &[6, 0]);
        assert_eq!(&addr[12..14], &[0x04, 0x52]);
        assert_eq!(sub_557c60_accept_value(0xFF), Some(0xFF));
        assert_eq!(sub_557c60_accept_value(0x100), None);
        assert_eq!(sub_557c60_finish(9, 0x1234_5678), None);
        assert_eq!(sub_557c60_finish(10, 0x1234_5678), Some(0x7856));
        assert_eq!(sub_55ec90_result(false, false, true), true);
        assert_eq!(sub_55ec90_result(true, false, true), false);
        assert_eq!(sub_55ec90_result(false, true, true), false);
        assert_eq!(sub_55ec90_result(false, false, false), false);
        assert_eq!(0xFF & RETAIL_COMM_MASK, 0xF8);
    }

    #[test]
    fn index_helpers_and_access_handle_allocation() {
        assert!(sub_567a60_index_ok(0, 4));
        assert!(sub_567a60_index_ok(3, 4));
        assert!(!sub_567a60_index_ok(4, 4));
        assert!(!sub_567a60_index_ok(-1, 4));
        assert_eq!(sub_567a60_negate_index(0), -1);
        assert_eq!(sub_567a60_negate_index(3), -4);
        let mut slots = vec![7, 0, 5];
        assert_eq!(init_access_handle_slots(&mut slots, 9), 1);
        assert_eq!(slots, vec![7, 9, 5]);
        assert_eq!(init_access_handle_slots(&mut slots, 11), 3);
        assert_eq!(slots, vec![7, 9, 5, 11]);
        assert_eq!(init_access_handle_slots(&mut Vec::new(), 2), 0);
    }

    #[test]
    fn resource_outcome_frame_sizes_and_release() {
        assert_eq!(sub_56abb0_outcome(false, true), (false, false));
        assert_eq!(sub_56abb0_outcome(true, true), (true, false));
        assert_eq!(sub_56abb0_outcome(true, false), (false, true));
        assert_eq!(sub_56f830_frame_bytes(1), 12);
        assert_eq!(sub_56f830_frame_bytes(8), 96);
        assert_eq!(sub_56f830_forwarded(1), 0);
        assert_eq!(sub_571670_release(0), (0, false));
        assert_eq!(sub_571670_release(2), (1, false));
        assert_eq!(sub_571670_release(1), (0, true));
        let mut countdown = 2;
        assert!(!sub_5777b0_countdown(&mut countdown));
        assert_eq!(countdown, 1);
        assert!(sub_5777b0_countdown(&mut countdown));
        assert_eq!(countdown, 0);
        assert!(!sub_5777b0_countdown(&mut countdown));
    }

    #[test]
    fn cursor_and_header_flag_checks() {
        assert_eq!(sub_57cca0_header(0x80), (true, 0));
        assert_eq!(sub_57cca0_header(0xFF), (true, 0x7F));
        assert_eq!(sub_57cca0_header(0x7F), (false, 0x7F));
        assert_eq!(sub_57cca0_expanded_size(5, true), 21);
        assert_eq!(sub_57cca0_expanded_size(5, false), 5);
    }

    #[test]
    fn fractional_phase_advance_matches_mono_and_stereo() {
        assert_eq!(sub_57b71b_fast_path(0x10000, 9), Some(9));
        assert_eq!(sub_57b71b_fast_path(0x18000, 9), None);
        let (integer, low) = sub_57b71b_step(0x18000);
        assert_eq!((integer, low), (1, 0x8000_0000));
        let (index, phase) = sub_57b71b_advance(5, 0, low, integer);
        assert_eq!((index, phase), (6, 0x8000_0000));
        let (index, phase) = sub_57b71b_advance(index, phase, low, integer);
        assert_eq!((index, phase), (8, 0));
        assert_eq!(sub_57b86b_step(0x18000), (1, 0x8000_0000));
        assert_eq!(sub_57b86b_advance(5, 0, low, integer), (6, 0x8000_0000));
        assert_eq!(sub_57b86b_pair_stride(3), 24);
    }

    #[test]
    fn writer_precheck_chunk_and_split_math() {
        assert_eq!(sub_586060_precheck(0, 5), Some(-1));
        assert_eq!(sub_586060_precheck(10, 0), Some(1));
        assert_eq!(sub_586060_precheck(10, -3), Some(1));
        assert_eq!(sub_586060_precheck(10, 5), None);
        assert_eq!(sub_586060_chunk(10, 100, 95, 432), 5);
        assert_eq!(sub_586060_chunk(10, 100, 0, 4), 4);
        assert_eq!(sub_586060_chunk(10, 100, 0, 432), 10);
        assert_eq!(sub_585ee8_split(3, 10, 4), Some((7, 4, 0)));
        assert_eq!(sub_585ee8_split(8, 10, 5), Some((13, 2, 3)));
        assert_eq!(sub_585ee8_split(10, 10, 1), None);
        assert_eq!(sub_585ee8_split(11, 10, 1), None);
        assert_eq!(sub_586478_split(8, 10, 5), Some((13, 2, 3)));
        assert_eq!(sub_541270_result(9, true), (1, true));
        assert_eq!(sub_541270_result(9, false), (1, false));
        assert_eq!(sub_541270_result(8, true), (1, false));
    }

    #[test]
    fn comparison_colour_and_queue_state() {
        assert!(sub_55e2e0_result(false, 1, 2));
        assert!(sub_55e2e0_result(true, 3, 3));
        assert!(!sub_55e2e0_result(true, 3, 4));
        assert_eq!(sub_515ff0_color(true, 1, 4), -1);
        assert_eq!(sub_515ff0_color(false, 1, 4), -8_388_608);
        assert_eq!(sub_515ff0_color(false, 2, 4), -7_307_136);
        assert_eq!(sub_515ff0_color(false, 2, 5), -13_305_387);
        assert_eq!(sub_515ff0_return_value(), 1);
        assert_eq!(sub_524100_changed(5, 5), (0, false));
        assert_eq!(sub_524100_changed(5, 6), (1, true));
        assert_eq!(sub_514760_mode_flag(1), None);
        assert_eq!(sub_514760_mode_flag(3), Some(1));
        assert_eq!(sub_514760_mode_flag(0), Some(0));
        assert_eq!(sub_52db50_queue_state(0), (1, true));
        assert_eq!(sub_52db50_queue_state(2), (2, false));
    }

    #[test]
    fn comm_probe_and_mode_classification() {
        assert_eq!(RETAIL_COMM_PACKET_LENGTH, 4096);
        assert_eq!(RETAIL_COMM_PROV_SPEC1 as u32, 0xE73C_F52E);
        assert_eq!(sub_55ebe0_result(false, true), 0);
        assert_eq!(sub_55ebe0_result(true, false), 0);
        assert_eq!(sub_55ebe0_result(true, true), 1);
        assert_eq!(sub_550390_default_mode(-1), Some((640, 480, 16)));
        assert_eq!(sub_550390_default_mode(0), None);
        assert_eq!(sub_550390_mode_result(0, 16, 16), (1, false));
        assert_eq!(sub_550390_mode_result(225, 16, 16), (-1, false));
        assert_eq!(sub_550390_mode_result(0, 16, 32), (0, true));
        assert_eq!(sub_550390_mode_result(5, 16, 16), (0, true));
    }

    #[test]
    fn window_style_and_origin_constants() {
        assert_eq!(sub_54e920_style(true, false, 0x100), (8, 0x8000_0100));
        assert_eq!(sub_54e920_style(false, true, 0x100), (0x40000, 0x00CF_0100));
        assert_eq!(
            sub_54e920_style(false, false, 0x100),
            (262_400, 0x00CA_0100)
        );
        assert_eq!(0x0080_0000 | 0x00CA_0000, 0x00CA_0000);
        assert_eq!(sub_54e920_origin(true, 10, 20), (10, 20));
        assert_eq!(sub_54e920_origin(false, 10, 20), (-8192, -8192));
    }

    #[test]
    fn channel_defaults_account_flag_and_weather_names() {
        assert_eq!(sub_588188_default_channel(0), (0, 1));
        assert_eq!(sub_588188_default_channel(1), (-1_073_741_824, 2));
        assert_eq!(sub_588188_default_channel(2), (0, 1));
        assert_eq!(sub_588188_default_channel(3), (1_073_741_824, 2));
        assert_eq!(sub_588188_default_channel(0x14), (0, 1));
        assert_eq!(sub_513e80_initial_flag(3), 1);
        assert_eq!(sub_513e80_initial_flag(1), 0);
        assert_eq!(sub_513e80_initial_flag(0), 0);
        assert!(sub_513e80_needs_account_strings(1));
        assert!(!sub_513e80_needs_account_strings(3));
        let (drp, spl) = sub_542520_overlay_names(12);
        assert_eq!(drp, "DRP12");
        assert_eq!(spl, "SPL12");
        assert_eq!(sub_542520_weather_file("A"), "Aweather.fsh");
        assert_eq!(sub_515a70_mode(false), 1);
        assert_eq!(sub_515a70_mode(true), 2);
        assert_eq!(RETAIL_ACCOUNT_FLAGS, 7);
        assert_eq!(RETAIL_ACCOUNT_COUNT, 2);
    }

    #[test]
    fn string_join_length_and_first_dword() {
        assert_eq!(sub_574d10_joined_length(b"abc", b"de"), 6);
        assert_eq!(sub_574d10_complement(3), -5);
        assert_eq!(sub_574d10_first_dword(b"ABC\x00XYZ"), 0x0043_4241);
    }
}
