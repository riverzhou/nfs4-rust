//! Retail 4.50 alignment batch 227.
//!
//! Every function below starts from an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`.  A global scan
//! of `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and the pending
//! `build/recon/ledger_snippets/*.md` files found no earlier use of those
//! names.  The preferred window `0x00480000..0x00550000` still had clean
//! entries, so the actual span of this batch is
//! `0x00506100..0x0054FE30` (some small helpers in the 0x480000..0x500000
//! range were already claimed by other batches; two overlaps with batch 226
//! were dropped before landing, leaving 43 unique names).
//!
//! The sources are the Hex-Rays bodies in `re/decompiled/all/` and calls
//! recorded in `re/ida/out/`.  External Win32/DirectX calls and other
//! un-modelled callees are represented by closures or caller-supplied plan
//! inputs; constants, structure offsets, masks and return codes are taken
//! from the decompiler output.  Pair-final values for globals were read from
//! `build/rdc/pairfinal.full.bin` (see the individual assertions).  Anything
//! whose arguments the decompiler lost keeps the `partial` status in the
//! ledger instead of a `verified` claim.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// `atoi` used by `sub_513620`: optional sign, decimal digits, wrapping i32.
fn batch227_atoi(bytes: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut value = 0i32;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .wrapping_mul(10)
            .wrapping_add(i32::from(bytes[i] - b'0'));
        i += 1;
    }
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}

fn batch227_set_bit0(slot: &mut Option<u8>) {
    if let Some(byte) = slot {
        *byte |= 1;
    }
}

fn batch227_clear_bit0(slot: &mut Option<u8>) {
    if let Some(byte) = slot {
        *byte &= !1;
    }
}

// ---------------------------------------------------------------------------
// 0x00510270..0x005149F0: state probes, parsers and dialog handlers
// ---------------------------------------------------------------------------

/// Globals used by `sub_512110`: `dword_829070` (pending dialog status) and
/// `dword_8290C8` (accepted value).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail512110State {
    pub pending: u32,
    pub stored: u32,
}

/// Results of the three helper calls inside `sub_512110`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail512110Input {
    /// `v2` written by `sub_46D730` (dialog status).
    pub dialog_status: u32,
    /// Non-zero result of `sub_4DB530(&v6, v4, v5)`.
    pub lookup_ok: bool,
    /// `v6` after `sub_4DB530` adjusted it.
    pub new_value: u32,
    /// Result of `sub_5121A0()`.
    pub accept_update: bool,
}

/// `sub_512110` (`0x00512110`): returns true only when the lookup succeeds
/// with a zero dialog status, the previous pending status was non-zero and
/// the old stored value equals the adjusted value.  The stored value is
/// committed only when `sub_5121A0()` is non-zero.  The pending status is
/// copied unconditionally at the end.
pub fn sub_512110(state: &mut Retail512110State, input: Retail512110Input) -> bool {
    let old_stored = state.stored;
    let mut result = false;
    if input.lookup_ok && input.dialog_status == 0 {
        result = state.pending != 0 && old_stored == input.new_value;
        if input.accept_update {
            state.stored = input.new_value;
        }
    }
    state.pending = input.dialog_status;
    result
}

/// `sub_512BC0` (`0x00512BC0`): consume four consecutive records with
/// `sub_511E70`, copy 32 bytes from each into a 128-byte result and advance
/// `dword_829078` after each read.  The parser is supplied as a closure that
/// returns the 32 bytes plus the consumed length.  Returns `None` when the
/// source runs out (a defensive addition; the retail body assumes valid data).
pub fn sub_512bc0<F>(buf: &[u8], cursor: &mut usize, mut parse: F) -> Option<[u8; 128]>
where
    F: FnMut(&[u8]) -> Option<([u8; 32], usize)>,
{
    let mut out = [0u8; 128];
    for block in 0..4 {
        let start = *cursor;
        let src = buf.get(start..)?;
        let (chunk, used) = parse(src)?;
        out[block * 32..block * 32 + 32].copy_from_slice(&chunk);
        *cursor = start.checked_add(used)?;
    }
    Some(out)
}

/// Globals of `sub_513260`: `dword_829074` (write cursor),
/// `dword_82909C` (retry value), `dword_8290A0` (overflow flag) and
/// `dword_853B5C` (clock).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail513260State {
    pub buffer: Vec<u8>,
    pub cursor: usize,
    pub retry_flag: u32,
    pub fail_flag: u32,
    pub clock: u32,
}

/// `sub_513260` (`0x00513260`): append four encoded 32-byte argument groups
/// when `cursor + 128 < 122880` (strict), advancing the cursor by each
/// encoded length and returning the last encoded length.  In the overflow
/// branch it stores `dword_853B5C` in `dword_82909C`, sets `dword_8290A0=1`
/// and returns the clock.
pub fn sub_513260<F>(state: &mut Retail513260State, records: &[[u8; 32]; 4], mut encode: F) -> u32
where
    F: FnMut(&[u8; 32]) -> Vec<u8>,
{
    if state.cursor.saturating_add(128) < 122880 {
        let mut last = 0u32;
        for record in records {
            let encoded = encode(record);
            let len = encoded.len();
            let end = state.cursor + len;
            if end <= state.buffer.len() {
                state.buffer[state.cursor..end].copy_from_slice(&encoded);
            }
            state.cursor = end;
            last = len as u32;
        }
        last
    } else {
        state.retry_flag = state.clock;
        state.fail_flag = 1;
        state.clock
    }
}

/// `sub_513620` (`0x00513620`): advance over bytes that fail `is_token`,
/// skipping a `/.../` run, collect the following token bytes, write a
/// terminator and parse the token with `atoi`.  `pos` is the caller's
/// `*a1` cursor.  Returns the parsed integer (0 for an empty token).
pub fn sub_513620(bytes: &[u8], pos: &mut usize, is_token: impl Fn(u8) -> bool) -> i32 {
    let len = bytes.len();
    let mut i = *pos;
    while i < len && !is_token(bytes[i]) {
        let c = bytes[i];
        i += 1;
        if c == b'/' {
            while i < len {
                let c2 = bytes[i];
                i += 1;
                if c2 == b'/' {
                    break;
                }
            }
        }
    }
    let start = i;
    while i < len && is_token(bytes[i]) {
        i += 1;
    }
    *pos = i;
    batch227_atoi(&bytes[start..i])
}

/// `sub_513830` (`0x00513830`): select a comma separated field from a
/// newline separated buffer.  `line` and `field` are zero based.  Lines end
/// at `\n` (both `\r` and `\n` terminate a field search without a comma).
/// A field that runs to the end of the supplied buffer is shortened by one
/// byte, matching the decompiled `--v13` edge case.  Returns `None` for an
/// out-of-range line/field or an empty field.
pub fn sub_513830(data: &[u8], line: u32, field: u32) -> Option<Vec<u8>> {
    let len = data.len();
    let mut v7 = 0usize;
    let mut v9 = 0usize;
    let mut v11 = 0u32;
    if line > 0 {
        loop {
            if v11 >= line {
                break;
            }
            let mut found = false;
            while v7 < len {
                let c = data[v7];
                v7 += 1;
                if c == b'\n' {
                    v9 = v7;
                    v11 += 1;
                    found = true;
                    break;
                }
            }
            if !found {
                return None;
            }
        }
    }
    let mut v10 = v9;
    let mut v8 = v9;
    let mut v12 = 0u32;
    while v12 < field {
        loop {
            if v8 >= len {
                return None;
            }
            match data[v8] {
                b'\n' | b'\r' => return None,
                b',' => {
                    v8 += 1;
                    v10 = v8;
                    v12 += 1;
                    break;
                }
                _ => v8 += 1,
            }
        }
    }
    if v10 == len {
        return None;
    }
    let mut v13 = v10;
    while v13 < len {
        let c = data[v13];
        if c == b',' || c == b'\r' || c == b'\n' {
            break;
        }
        v13 += 1;
    }
    if v13 == len {
        v13 -= 1;
    }
    if v13 > v10 {
        Some(data[v10..v13].to_vec())
    } else {
        None
    }
}

/// `sub_514070` (`0x00514070`): when `sub_4E5560` succeeds, enable/disable
/// menu entries according to `sub_4E5530`: non-zero clears bit 0 of the
/// `Select_3`/`Delete_1` entry bytes; zero sets bit 0 of `Select_2`/
/// `Delete_0`.  `Create_1` gets bit 0 set only when the probe value is at
/// least 9.  Always returns 0 (the probe result when the probe fails).
///
/// Entry order: `[Select_2, Select_3, Delete_0, Delete_1, Create_1]`.
pub fn sub_514070(enabled: bool, probe_value: u32, entries: &mut [Option<u8>; 5]) -> u32 {
    if !enabled {
        return 0;
    }
    if probe_value != 0 {
        batch227_clear_bit0(&mut entries[1]);
        batch227_clear_bit0(&mut entries[3]);
    } else {
        batch227_set_bit0(&mut entries[0]);
        batch227_set_bit0(&mut entries[2]);
    }
    if let Some(byte) = entries[4].as_mut() {
        if probe_value >= 9 {
            *byte |= 1;
        } else {
            *byte &= !1;
        }
    }
    0
}

/// `sub_514870` (`0x00514870`): return table for menu confirmation callbacks.
/// `0` returns 0; `1` asks `sub_4819F0`: non-zero returns 2 and writes
/// `*a2 = (probe == 1)`, zero triggers the two notifications and returns 0;
/// `3` writes `*a2 = 1` and returns 2; every other value returns 0.
pub fn sub_514870(
    value: u32,
    probe_4819f0: u32,
    flag: &mut u8,
    notify_value: u32,
    mut on_zero: impl FnMut(),
    mut on_notify: impl FnMut(u32),
) -> u32 {
    if value == 0 {
        return 0;
    }
    if value == 1 {
        if probe_4819f0 != 0 {
            *flag = u8::from(probe_4819f0 == 1);
            return 2;
        }
        on_zero();
        on_notify(notify_value);
        return 0;
    }
    if value == 3 {
        *flag = 1;
        return 2;
    }
    0
}

/// State shared by `sub_514930`/`sub_5149F0`: `dword_853568` (result code)
/// and `dword_85356C` (notified dword).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail514930State {
    pub code: i32,
    pub field_56c: u32,
}

fn batch227_tail_len(payload: &[u8]) -> usize {
    let tail = &payload[4..];
    tail.iter().position(|&b| b == 0).unwrap_or(tail.len())
}

fn batch227_copy_payload(payload: &[u8], out: &mut [u8; 0x510]) {
    let n = payload.len().min(0x50C);
    out[..n].copy_from_slice(&payload[..n]);
}

fn batch227_payload_field(payload: &[u8]) -> u32 {
    if payload.len() >= 60 {
        u32::from_le_bytes([payload[56], payload[57], payload[58], payload[59]])
    } else {
        0
    }
}

/// `sub_514930` (`0x00514930`): message handler.  With a zero `msg` and a
/// non-null payload whose `payload[4..]` C-string is shorter than 11 bytes:
/// copy `0x50C` bytes, clear the dword at `0x50C`, notify the unregister
/// hook, publish `payload+56` in `dword_85356C` and notify with it.  A null
/// payload sets the result to -17 while an over-long payload leaves the
/// result at 0.  `dword_853568` is always updated and returned.
pub fn sub_514930(
    msg: i32,
    payload: Option<&[u8]>,
    out: &mut [u8; 0x510],
    state: &mut Retail514930State,
    mut on_unregister: impl FnMut(),
    mut on_notify: impl FnMut(u32),
) -> i32 {
    out.fill(0);
    let mut code = msg;
    if code == 0 {
        match payload {
            Some(payload) => {
                if batch227_tail_len(payload) < 11 {
                    batch227_copy_payload(payload, out);
                    out[0x50C..0x510].copy_from_slice(&0u32.to_le_bytes());
                    on_unregister();
                    let value = batch227_payload_field(payload);
                    state.field_56c = value;
                    on_notify(value);
                }
            }
            None => code = -17,
        }
    }
    state.code = code;
    code
}

/// `sub_5149F0` (`0x005149F0`): the companion handler.  A valid payload
/// copies `0x50C` bytes, sets the dword at `0x50C` to 1, notifies the
/// unregister hook, sets the result to -17 and publishes `payload+56`.  A
/// null or over-long payload sets the result to -1.  `dword_853568` is
/// updated and returned.
pub fn sub_5149f0(
    msg: i32,
    payload: Option<&[u8]>,
    out: &mut [u8; 0x510],
    state: &mut Retail514930State,
    mut on_unregister: impl FnMut(),
    mut on_notify: impl FnMut(u32),
) -> i32 {
    out.fill(0);
    let mut code = msg;
    if code == 0 {
        let valid = payload.is_some_and(|p| batch227_tail_len(p) < 11);
        if valid {
            let payload = payload.unwrap_or(&[]);
            batch227_copy_payload(payload, out);
            out[0x50C..0x510].copy_from_slice(&1u32.to_le_bytes());
            on_unregister();
            code = -17;
            let value = batch227_payload_field(payload);
            state.field_56c = value;
            on_notify(value);
        } else {
            code = -1;
        }
    }
    state.code = code;
    code
}

// ---------------------------------------------------------------------------
// 0x00515390..0x00518A60: UI drawing, dialog and directory-probe wrappers
// ---------------------------------------------------------------------------

/// The one draw request emitted by `sub_515390`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retail515390Draw {
    pub text: String,
    pub x: i32,
    pub base: i32,
    pub style: i32,
    pub color: u32,
    pub font: u8,
}

/// `sub_515390` (`0x00515390`): select a text draw request.  The colour is
/// `-1` when the high half of the tag at `a7+150` equals `a4`, otherwise
/// `-13305387` (`0xFF34F9D5`).  A zero selector draws `text`; selector 1
/// formats `number_raw >> 16` as `%d`.  The x coordinate is
/// `x + font_height/2` and the call arguments are `(text, x', 0, 5, colour,
/// font_height)`.  Returns 1; selector values other than 0/1 draw nothing.
pub fn sub_515390(
    text: &str,
    number_raw: i32,
    selector: i32,
    tag_matches: bool,
    font_height: u8,
    x: i32,
) -> (i32, Option<Retail515390Draw>) {
    let color = if tag_matches { u32::MAX } else { 0xFF34_F9D5 };
    let draw = match selector {
        0 => Some(text.to_owned()),
        1 => Some((number_raw >> 16).to_string()),
        _ => None,
    }
    .map(|text| Retail515390Draw {
        text,
        x: x + i32::from(font_height >> 1),
        base: 0,
        style: 5,
        color,
        font: font_height,
    });
    (1, draw)
}

/// State copied by `sub_515CC0`: `word_853258` and the `byte_853250` string.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail515cc0State {
    pub word_853258: u16,
    pub path: Vec<u8>,
}

/// `sub_515CC0` (`0x00515CC0`): menu callback.  Clears `*flag`; value 0
/// returns 0, value 3 sets `*flag` and returns 0.  For value 1, a probe
/// result of 1 sets `*flag` and returns 0; otherwise the text is copied to
/// `byte_853250`; `word_853258 == 1` calls `sub_5163F0(1)` and otherwise
/// `*flag = 1` and `sub_516570()` is called.
pub fn sub_515cc0(
    value: i32,
    probe_4819f0: u32,
    text: &str,
    state: &mut Retail515cc0State,
    flag: &mut u8,
    mut call_5163f0: impl FnMut(i32) -> i32,
    mut call_516570: impl FnMut() -> i32,
) -> i32 {
    *flag = 0;
    if value != 1 {
        if value == 3 {
            *flag = 1;
        }
        return 0;
    }
    if probe_4819f0 == 1 {
        *flag = 1;
        return 0;
    }
    state.path = text.as_bytes().to_vec();
    if state.word_853258 == 1 {
        return call_5163f0(1);
    }
    *flag = 1;
    call_516570()
}

/// `sub_517BA0` (`0x00517BA0`): enumeration loop.  `stop_after` is the
/// number of records for which the enumerator returns zero before it returns
/// non-zero.  Each delivered record is passed to the optional callback as
/// `(a1, Some(record))`, then the loop terminates with `(a1, None)`; the
/// return value is that final callback result, or `a1` without a callback.
pub fn sub_517ba0<F>(
    a1: i32,
    records: &[Vec<u8>],
    stop_after: usize,
    mut callback: Option<F>,
) -> i32
where
    F: FnMut(i32, Option<&[u8]>) -> i32,
{
    let count = stop_after.min(records.len());
    for record in records.iter().take(count) {
        if let Some(cb) = callback.as_mut() {
            cb(a1, Some(record));
        }
    }
    if let Some(cb) = callback.as_mut() {
        return cb(a1, None);
    }
    a1
}

/// The structure assembled by `sub_518100`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retail518100Out {
    pub name_a: Vec<u8>,
    pub name_b: Vec<u8>,
    /// 2 when `name_b` is empty, otherwise 1.
    pub kind: u16,
    pub payload40: [u8; 40],
    /// The constant word `8` stored at `v16[129]`.
    pub word: u16,
}

/// `sub_518100` (`0x00518100`): copy the strings at `+4` and `+36`, select
/// `kind = (second string empty) ? 2 : 1`, copy 40 bytes from `+44`, probe
/// with `sub_825FB0`, optionally invoke the `+84` callback and set
/// `dword_853690 = (probe_result == 0)`.  Returns the callback result or
/// `a1`.
pub fn sub_518100<F>(
    a1: i32,
    name_a: &str,
    name_b: &str,
    payload40: &[u8; 40],
    probe_result: i32,
    mut callback: Option<F>,
) -> (i32, bool, Retail518100Out)
where
    F: FnMut(i32, i32) -> i32,
{
    let out = Retail518100Out {
        name_a: name_a.as_bytes().to_vec(),
        name_b: name_b.as_bytes().to_vec(),
        kind: if name_b.is_empty() { 2 } else { 1 },
        payload40: *payload40,
        word: 8,
    };
    let result = match callback.as_mut() {
        Some(cb) => cb(a1, 0),
        None => a1,
    };
    (result, probe_result == 0, out)
}

/// `sub_518480` (`0x00518480`): when `dword_853690` or `dword_85368C` is
/// non-zero, copy 64 bytes from `a1+4`, run the two probes (`0x825F7C`,
/// `0x825F84`) with that copy, then optionally call the `+84` callback and
/// return its value; without the gate no probe or callback happens and `a1`
/// is returned.
pub fn sub_518480<F>(
    a1: i32,
    gate_690: bool,
    gate_68c: bool,
    source64: &[u8; 64],
    mut probe: impl FnMut(u8, &[u8; 64]),
    mut callback: Option<F>,
) -> i32
where
    F: FnMut() -> i32,
{
    if !gate_690 && !gate_68c {
        return a1;
    }
    probe(0x7c, source64);
    probe(0x84, source64);
    if let Some(cb) = callback.as_mut() {
        return cb();
    }
    a1
}

/// `sub_518850` (`0x00518850`): the gated enumeration loop (`sub_825ECC`
/// obtains a record, `sub_825ED0` advances).  It runs only when both
/// `dword_8535E8` is non-zero and `dword_853688` is set.
pub fn sub_518850<F>(
    a1: i32,
    handle: u32,
    flag_688: bool,
    records: &[Vec<u8>],
    stop_after: usize,
    mut callback: Option<F>,
) -> i32
where
    F: FnMut(i32, Option<&[u8]>) -> i32,
{
    if handle == 0 || !flag_688 {
        return a1;
    }
    let count = stop_after.min(records.len());
    for record in records.iter().take(count) {
        if let Some(cb) = callback.as_mut() {
            cb(a1, Some(record));
        }
    }
    if let Some(cb) = callback.as_mut() {
        return cb(a1, None);
    }
    a1
}

/// The 20-byte request built by `sub_518900`.
pub type Retail518900Request = [u8; 20];

/// `sub_518900` (`0x00518900`): when `dword_8535E8` and `dword_853688` are
/// both non-zero, build the request `{ handle, *(a1+4), u16 1, u16 0, ... }`
/// (20 bytes total), call `sub_825ED4`, then optionally call the `+84`
/// callback with the request; its result is returned, otherwise `a1`.
pub fn sub_518900<F>(
    a1: i32,
    handle: u32,
    flag_688: bool,
    field4: u32,
    mut probe: impl FnMut(&Retail518900Request),
    mut callback: Option<F>,
) -> i32
where
    F: FnMut(i32, &Retail518900Request) -> i32,
{
    if handle == 0 || !flag_688 {
        return a1;
    }
    let mut request = [0u8; 20];
    request[0..4].copy_from_slice(&handle.to_le_bytes());
    request[4..8].copy_from_slice(&field4.to_le_bytes());
    request[8..10].copy_from_slice(&1u16.to_le_bytes());
    probe(&request);
    if let Some(cb) = callback.as_mut() {
        return cb(a1, &request);
    }
    a1
}

/// Globals tracked by `sub_518A60`: `dword_8535DC` (gate),
/// `dword_8528C8` (one-time init flag), `word_852EE4` (stored result).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail518A60State {
    pub gate_5dc: bool,
    pub inited_8528c8: bool,
    pub word_852ee4: u16,
}

/// `sub_518A60` (`0x00518A60`): when `dword_8535DC` is non-zero, lazily
/// initialise (`sub_825F4C`, set `dword_8528C8=1`), probe with
/// `sub_825F58(..., 5, ...)`: a non-negative result is stored (zero becomes
/// 1), a negative one stores 0.  The optional callback receives
/// `(a1, result)` and its value is returned; otherwise `a1`.
pub fn sub_518a60<F>(
    state: &mut Retail518A60State,
    a1: i32,
    probe_result: i32,
    mut on_init: impl FnMut(),
    mut on_probe: impl FnMut(&mut i32),
    mut callback: Option<F>,
) -> i32
where
    F: FnMut(i32, i32) -> i32,
{
    if !state.gate_5dc {
        return a1;
    }
    if !state.inited_8528c8 {
        on_init();
        state.inited_8528c8 = true;
    }
    let mut v4 = probe_result;
    on_probe(&mut v4);
    state.word_852ee4 = if v4 >= 0 {
        if v4 == 0 {
            1
        } else {
            v4 as u16
        }
    } else {
        0
    };
    if let Some(cb) = callback.as_mut() {
        return cb(a1, v4);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x0052EC40..0x00549FC8: counters, timing and scalar helpers
// ---------------------------------------------------------------------------

/// `sub_52EC40` (`0x0052EC40`): initialise the u16 word block at `a1`.
/// `+96` is cleared, `+124` defaults to 2000, the probe fills `+122` (and
/// `dword_898B20 = word(+122)`) only when both its result and word pointer
/// are non-zero, `+128 = +122`, `+130 = +124 - 1`, then twelve calls to
/// `sub_534620` fill the words at offsets 102, 104, 108, 106, 110, 120, 112,
/// 114, 116, 118, 132 and 134 in that order.  Returns the last value.
pub fn sub_52ec40(
    words: &mut [u16; 68],
    probe_result: i32,
    probe_word: Option<u16>,
    global_898b20: &mut u32,
    mut next_word: impl FnMut() -> u16,
) -> u16 {
    if words[62] == 0 {
        words[62] = 2000;
    }
    words[48] = 0;
    if probe_result != 0 {
        if let Some(word) = probe_word {
            words[61] = word;
            *global_898b20 = u32::from(words[61]);
        }
    }
    words[64] = words[61];
    words[65] = words[62].wrapping_sub(1);
    const ORDER: [usize; 12] = [51, 52, 54, 53, 55, 60, 56, 57, 58, 59, 66, 67];
    let mut last = 0;
    for index in ORDER {
        last = next_word();
        words[index] = last;
    }
    last
}

/// `sub_52FBE0` (`0x0052FBE0`): save `dword_5C3998`, force it to 16, build
/// the 8-byte input `[a1, HIBYTE(word_89A344), 0, 0, a1, 0, 0, 0]`, call
/// `sub_552550(0)`, `sub_552550(second_arg)`, `sub_552840(&v5, input, &v6,
/// &v7)` and `sub_469130()`, restore the saved word and return `(int)v5`.
pub fn sub_52fbe0<F, G>(
    a1: u8,
    word_89a344_hi: u8,
    clock_state: &mut u32,
    second_arg: i32,
    mut call_552550: F,
    mut call_552840: G,
    mut call_469130: impl FnMut(),
) -> i32
where
    F: FnMut(i32),
    G: FnMut(&[u8; 8]) -> f32,
{
    let saved = *clock_state;
    *clock_state = 16;
    let mut v9 = [0u8; 8];
    v9[0] = a1;
    v9[1] = word_89a344_hi;
    v9[4] = a1;
    call_552550(0);
    call_552550(second_arg);
    let v5 = call_552840(&v9);
    call_469130();
    *clock_state = saved;
    v5 as i32
}

/// Globals of `sub_5450DE`: `dword_5C38B4` (gate), `qword_9E690C` (head) and
/// `dword_5C38B8` (depth).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5450deState {
    pub gate: bool,
    pub head: u64,
    pub depth: u32,
}

/// The three dwords written for one `sub_5450DE` entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retail5450deEntry {
    pub header: u32,
    pub ts_hi: u32,
    pub ts_lo: u32,
}

/// `sub_5450DE` (`0x005450DE`): when `dword_5C38B4` is non-zero, store the
/// 64-bit argument in `qword_9E690C`, request a slot with `sub_54505A`, write
/// `arg_low - 4` into the slot header and, only when the slot is non-null,
/// increment `dword_5C38B8` and store the high then low dwords of `rdtsc`
/// at slot+4 and slot+8.  Returns the entry, or `None` when the gate is off
/// or the allocation fails.  The decompiler lost the exact memory link for
/// the pre-header dword (`*(u32*)(HIDWORD(qword_9E690C)-4)`), hence the
/// ledger entry is partial.
pub fn sub_5450de(
    state: &mut Retail5450deState,
    arg: u64,
    alloc: impl FnOnce() -> Option<u32>,
    rdtsc: u64,
) -> Option<Retail5450deEntry> {
    if !state.gate {
        return None;
    }
    state.head = arg;
    alloc()?;
    state.depth = state.depth.wrapping_add(1);
    Some(Retail5450deEntry {
        header: (arg as u32).wrapping_sub(4),
        ts_hi: (rdtsc >> 32) as u32,
        ts_lo: rdtsc as u32,
    })
}

/// `sub_54537B` (`0x0054537B`): when the gate is on, subtract the saved
/// 64-bit stamp built from `(hi, lo)` from `rdtsc`, write
/// `"root  %lX%lX\n"` when the file opens, and decrement the depth.  Returns
/// the elapsed value (None with the gate off).
pub fn sub_54537b(
    gate: bool,
    depth: &mut u32,
    saved: (u32, u32),
    rdtsc: u64,
    file_open: bool,
    mut write: impl FnMut(String),
) -> Option<u64> {
    if !gate {
        return None;
    }
    let stamp = (u64::from(saved.0) << 32) | u64::from(saved.1);
    let elapsed = rdtsc.wrapping_sub(stamp);
    if file_open {
        write(format!(
            "root  {:X}{:X}\n",
            (elapsed >> 32) as u32,
            elapsed as u32
        ));
    }
    *depth = depth.wrapping_sub(1);
    Some(elapsed)
}

/// One step of the `sub_5486C0` fixed accumulator: `v1 += 1193 * elapsed`,
/// and when the result exceeds 0xFFFF, carry `v1 >> 16` and keep the low 16
/// bits.
pub fn sub_5486c0_accumulate(remainder: u32, elapsed_ms: u32) -> (u32, u32) {
    let total = remainder.wrapping_add(1193u32.wrapping_mul(elapsed_ms));
    if total > 0xFFFF {
        (total >> 16, total & 0xFFFF)
    } else {
        (0, total)
    }
}

/// Globals driven by `sub_5486C0`: `dword_9E6D34` (running), `dword_9E6D54`
/// (ticks), `dword_9E6D50` (tick counter), `dword_9E6D38` (carry), the
/// thread handle `dword_9E6D10` and the mirror `dword_5C397C`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5486c0State {
    pub running: bool,
    pub tick: u32,
    pub tick50: u32,
    pub carry38: u32,
    pub handle: u32,
    pub mirror_5c397c: bool,
}

/// `sub_5486C0` (`0x005486C0`): start the periodic timer thread, then while
/// `dword_9E6D34` is non-zero increment the two tick counters, accumulate
/// `1193 * elapsed_ms` (carry into `dword_9E6D38`), and call each non-null
/// callback slot 0..8 with its index.  `iterations` is the number of body
/// passes before the timer thread clears the running flag.  Finally the
/// thread handle and `dword_5C397C` are cleared and 0 is returned.
pub fn sub_5486c0(
    state: &mut Retail5486c0State,
    iterations: usize,
    deltas_ms: &[u32],
    callback_mask: u8,
    start_handle: u32,
    mut on_loop_start: impl FnMut(u32),
    mut on_timer: impl FnMut(u32),
) -> i32 {
    state.handle = start_handle;
    let mut remainder = 0u32;
    let mut processed = 0usize;
    loop {
        on_loop_start(state.handle);
        if !state.running || processed >= iterations {
            break;
        }
        state.tick = state.tick.wrapping_add(1);
        state.tick50 = state.tick50.wrapping_add(1);
        let elapsed = deltas_ms.get(processed).copied().unwrap_or(0);
        processed += 1;
        let total = remainder.wrapping_add(1193u32.wrapping_mul(elapsed));
        remainder = total;
        if remainder > 0xFFFF {
            state.carry38 = state.carry38.wrapping_add(remainder >> 16);
            remainder &= 0xFFFF;
        }
        for slot in 0..8u32 {
            if callback_mask & (1u8 << slot) != 0 {
                on_timer(slot);
            }
        }
    }
    state.handle = 0;
    state.mirror_5c397c = false;
    0
}

/// State used by `sub_5487C0`: `dword_9E6D0C` (callback), `dword_9E6D30`
/// (running/pump state) and `dword_9E6D14` (thread token).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5487c0State {
    pub callback: Option<u32>,
    pub thread: u32,
    pub token: u32,
}

/// `sub_5487C0` (`0x005487C0`): store the callback in `dword_9E6D0C`.
/// With a callback and no running thread, start the thread
/// (`sub_5465A0(sub_548770, 0, 3, token)`) and pump until `dword_9E6D30`
/// becomes non-zero.  With no callback and a running thread, delay that
/// thread and pump until `dword_9E6D30` becomes zero.  Each pump returns
/// `(new_thread_state, result)`.
pub fn sub_5487c0<F, G, H>(
    state: &mut Retail5487c0State,
    callback: Option<u32>,
    mut start: F,
    mut pump: G,
    mut wait: H,
) -> u32
where
    F: FnMut(u32, u32) -> u32,
    G: FnMut() -> (u32, u32),
    H: FnMut(u32),
{
    state.callback = callback;
    if callback.is_some() && state.thread == 0 {
        let mut result = start(state.token, 0);
        while state.thread == 0 {
            let (new_thread, new_result) = pump();
            state.thread = new_thread;
            result = new_result;
        }
        return result;
    }
    if callback.is_none() && state.thread != 0 {
        wait(state.thread);
        let mut result = 0;
        while state.thread != 0 {
            let (new_thread, new_result) = pump();
            state.thread = new_thread;
            result = new_result;
        }
        return result;
    }
    0
}

/// Globals used by `fptc` (`0x00548850`): the 16.16 timer fraction
/// (`dword_9E6D2C`, increment `dword_9E6D00`), deadline (`dword_9E6D08`),
/// timer period/state and the two thread handles woken at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailFptcState {
    pub frac: u32,
    pub increment: u32,
    pub due: u32,
    pub running: bool,
    pub missed: u32,
    pub period: u32,
    pub timer_handle: u32,
    pub beat_handle: u32,
    pub beat_enabled: bool,
    pub thread_handle: u32,
    pub mirror_5c397c: bool,
}

/// Observable effects of one `fptc` invocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailFptcAction {
    pub carry: u32,
    pub scheduled_delay: Option<u32>,
    pub timer_failed: bool,
    pub end_period: bool,
    pub missed_reset: bool,
    pub beat_wake: bool,
    pub thread_wake: bool,
    pub housekeeping: bool,
}

/// `fptc` (`0x00548850`): add `dword_9E6D00` to the 16-bit fraction at
/// `dword_9E6D2C`, carry the upper bits into the deadline `dword_9E6D08`.
/// While `dword_9E6D34` is set, compute `due - now - 1`; if it is below 1
/// and below -1000 first reset the deadline to `now + 1` and bump the
/// missed counter, then always schedule at least 1 ms with `timeSetEvent`.
/// A zero timer handle clears the running flag and ends the period.
pub fn fptc(
    state: &mut RetailFptcState,
    now_ms: u32,
    mut set_event: impl FnMut(u32, u32) -> u32,
) -> RetailFptcAction {
    let total = state.frac.wrapping_add(state.increment);
    let carry = total >> 16;
    state.frac = total & 0xFFFF;
    state.due = state.due.wrapping_add(carry);
    let mut action = RetailFptcAction {
        carry,
        ..RetailFptcAction::default()
    };
    if state.running {
        let mut delay = i64::from(state.due) - i64::from(now_ms) - 1;
        if delay < 1 {
            if delay < -1000 {
                state.due = now_ms.wrapping_add(1);
                state.missed = state.missed.wrapping_add(1);
                action.missed_reset = true;
            }
            delay = 1;
        }
        let scheduled = delay as u32;
        action.scheduled_delay = Some(scheduled);
        let handle = set_event(scheduled, state.period);
        state.timer_handle = handle;
        if handle == 0 {
            action.timer_failed = true;
            action.end_period = true;
            state.running = false;
            state.mirror_5c397c = false;
        }
    }
    if state.beat_handle != 0 && !state.beat_enabled {
        action.beat_wake = true;
    }
    if state.thread_handle != 0 {
        action.thread_wake = true;
    }
    action.housekeeping = true;
    action
}

/// State reset by `sub_548980`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail548980State {
    pub running: bool,
    pub mirror_5c397c: u32,
    pub timer: u32,
    pub period: u32,
    pub thread: u32,
    pub flag_5c3a8c: u32,
    pub ptr_5c39c0: u32,
    pub frac: u32,
}

/// `sub_548980` (`0x00548980`): when running, clear `dword_9E6D34` and
/// `dword_5C397C`, kill the non-zero timer, end the period, delay the
/// thread handle and pump `sub_546790(1)` while both timer and thread stay
/// non-zero.  Afterwards always clear `dword_5C3A8C`, `uPeriod`, `uTimerID`,
/// `dword_5C39C0` and `dword_9E6D2C`.  Returns whether the running branch
/// was taken.
pub fn sub_548980(
    state: &mut Retail548980State,
    mut kill_timer: impl FnMut(u32),
    mut end_period: impl FnMut(u32),
    mut delay_thread: impl FnMut(u32),
    mut pump: impl FnMut(u32) -> (u32, u32),
) -> bool {
    let was_running = state.running;
    if was_running {
        state.running = false;
        state.mirror_5c397c = 0;
        if state.timer != 0 {
            kill_timer(state.timer);
        }
        end_period(state.period);
        if state.thread != 0 {
            delay_thread(state.thread);
        }
        while state.timer != 0 && state.thread != 0 {
            let (new_timer, new_thread) = pump(1);
            state.timer = new_timer;
            state.thread = new_thread;
        }
    }
    state.flag_5c3a8c = 0;
    state.period = 0;
    state.timer = 0;
    state.ptr_5c39c0 = 0;
    state.frac = 0;
    was_running
}

/// The five sample-rate cases tested by `sub_549118`, in their original
/// priority order.  Returns `None` when no supported flag is set.
pub fn sub_549118_sample_rate(flags: u32) -> Option<u16> {
    if flags & 0x800 != 0 {
        Some(22050)
    } else if flags & 0x400 != 0 {
        Some(16000)
    } else if flags & 0x1000 != 0 {
        Some(32000)
    } else if flags & 0x2000 != 0 {
        Some(0xAC44)
    } else if flags & 0x200 != 0 {
        Some(11025)
    } else {
        None
    }
}

/// Globals of `sub_549118`: the two setup flags (`byte_9E6D60`,
/// `byte_9E6D61`), `byte_9E6D62`/`byte_9E6D63`, the stored rate
/// `dword_9E6D70 & 0xFFFF`, `dword_9E6D64` and the status `dword_9E6D68`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail549118State {
    pub init_hook: bool,
    pub mixer: bool,
    pub started: bool,
    pub dirty: bool,
    pub sample_rate: u16,
    pub last_flags: u32,
    pub status: i32,
}

/// `sub_549118` (`0x00549118`): shutdown (`a5 != 0`) unwinds the hook and
/// mixer and calls `dword_9E6D80`; otherwise a non-positive probe returns
/// immediately with that status.  A positive probe selects a sample rate by
/// flag bits (`0x800 -> 22050`, `0x400 -> 16000`, `0x1000 -> 32000`,
/// `0x2000 -> 44100`, `0x200 -> 11025`, else status -8), initialises the
/// hook/mixer and sets status 0 only when the stream result is non-negative.
pub fn sub_549118(
    flags: u32,
    probe: i32,
    shutdown: bool,
    state: &mut Retail549118State,
    stream_result: i32,
    has_callback: bool,
    mut on_flow: impl FnMut(&'static str),
) -> i32 {
    if shutdown {
        if state.init_hook {
            state.init_hook = false;
            on_flow("5487c0(null)");
        }
        if state.mixer {
            on_flow("54dcb0");
            state.mixer = false;
        }
        on_flow("9e6d80");
        state.status = 0;
        return 0;
    }
    if probe <= 0 {
        state.status = probe;
        state.started = true;
        return 0;
    }
    let Some(rate) = sub_549118_sample_rate(flags) else {
        state.status = -8;
        state.started = true;
        return 0;
    };
    state.sample_rate = rate;
    state.last_flags = flags;
    if !state.dirty {
        on_flow("atexit");
        state.dirty = true;
    }
    on_flow("5651a8");
    if has_callback {
        on_flow("9e6dbc");
    }
    state.status = stream_result;
    if stream_result >= 0 {
        if !state.init_hook {
            on_flow("5487c0(5490f0)");
            state.init_hook = true;
        }
        if !state.mixer {
            on_flow("54dcb0");
            state.mixer = true;
        }
        state.status = 0;
    }
    state.started = true;
    0
}

// ---------------------------------------------------------------------------
// 0x0054AD30..0x0054E0E0: record tables, display modes and the input hook
// ---------------------------------------------------------------------------

/// One 100-byte / 25-dword record from the slot table at `dword_9EF3B8`.
/// Keeping the raw bytes makes the odd offsets of the original readable and
/// lets the tests assert exact masks and words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailSlotRecord {
    pub bytes: [u8; 100],
}

impl RetailSlotRecord {
    pub fn zero() -> Self {
        Self { bytes: [0; 100] }
    }

    pub fn u32_at(&self, offset: usize) -> u32 {
        u32::from_le_bytes([
            self.bytes[offset],
            self.bytes[offset + 1],
            self.bytes[offset + 2],
            self.bytes[offset + 3],
        ])
    }

    pub fn i32_at(&self, offset: usize) -> i32 {
        self.u32_at(offset) as i32
    }

    pub fn u16_at(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }

    pub fn byte_at(&self, offset: usize) -> u8 {
        self.bytes[offset]
    }

    pub fn set_u32(&mut self, offset: usize, value: u32) {
        self.bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    pub fn set_u16(&mut self, offset: usize, value: u16) {
        self.bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    pub fn set_byte(&mut self, offset: usize, value: u8) {
        self.bytes[offset] = value;
    }
}

/// `sub_54AD30` (`0x0054AD30`): look up the active record (`sub_564F18`).
/// A negative lookup returns -8.  If `a2 << 16` already equals the dword at
/// record+28, return their xor (0) without changes.  Otherwise, when the
/// active record's byte 55 is non-zero, every record with the same byte 55,
/// byte 12 == 1 and a non-negative first dword gets dword+28 = `a2 << 16`,
/// dword+20 = 0 and the `sub_566710` notification using the signed high byte
/// of its dword at +42.  With byte 55 == 0 only the active record is
/// updated and notified.  Always returns 0 after a successful lookup.
pub fn sub_54ad30(
    table: &mut [RetailSlotRecord],
    active: Option<usize>,
    a2: u32,
    mut notify: impl FnMut(usize, i32),
) -> i32 {
    let Some(index) = active else {
        return -8;
    };
    let shifted = a2 << 16;
    let current = table[index].u32_at(28);
    if shifted == current {
        return (current ^ shifted) as i32;
    }
    let group = table[index].byte_at(55);
    if group != 0 {
        for (i, record) in table.iter_mut().enumerate() {
            if record.byte_at(55) == group && record.byte_at(12) == 1 && record.i32_at(0) >= 0 {
                record.set_u32(28, shifted);
                record.set_u32(20, 0);
                notify(i, record.i32_at(42) >> 24);
            }
        }
    } else {
        let record = &mut table[index];
        record.set_u32(28, shifted);
        record.set_u32(20, 0);
        notify(index, record.i32_at(42) >> 24);
    }
    0
}

/// `sub_54B0B0` (`0x0054B0B0`): set a byte selector in a record group.
/// A negative lookup returns -8.  With active byte 55 non-zero, every
/// record sharing that group, having byte 12 == 1, a non-negative first
/// dword, byte 47 != `a2` and word+90 != 0 gets word+94 = 0, byte 47 = `a2`
/// and the two notifications (`0x567CFC`, `0x567DA0` with word+98).  With
/// active byte 55 zero the same happens only to the active record when its
/// byte 47 != `a2` and word+90 != 0.  Returns 0.
pub fn sub_54b0b0(
    table: &mut [RetailSlotRecord],
    active: Option<usize>,
    a2: u8,
    mut notify: impl FnMut(&'static str, usize, u16),
) -> i32 {
    let Some(index) = active else {
        return -8;
    };
    let group = table[index].byte_at(55);
    if group != 0 {
        for (i, record) in table.iter_mut().enumerate() {
            if record.byte_at(55) == group
                && record.byte_at(12) == 1
                && record.i32_at(0) >= 0
                && record.byte_at(47) != a2
                && record.u16_at(90) != 0
            {
                record.set_u16(94, 0);
                record.set_byte(47, a2);
                notify("567cfc", i, 0);
                let word98 = record.u16_at(98);
                notify("567da0", i, word98);
            }
        }
    } else if table[index].byte_at(47) != a2 && table[index].u16_at(90) != 0 {
        let record = &mut table[index];
        record.set_byte(47, a2);
        record.set_u16(94, 0);
        notify("567cfc", index, 0);
        let word98 = record.u16_at(98);
        notify("567da0", index, word98);
    }
    0
}

/// `sub_54B1D0` (`0x0054B1D0`): gate `byte_9EF370` first (return -10 when
/// clear), call `sub_54B904`, then resolve the active record with
/// `sub_564F18` (negative -> `sub_54B91C`, return -8).  With active byte 55
/// non-zero, every record with the same byte 55, byte 12 == 1 and a
/// non-negative first dword receives `sub_567E60`; then `sub_54B91C(32)` is
/// called and 0 returned.  Otherwise `sub_567E60` and `sub_54B91C` are each
/// called once (the latter's argument was lost by the decompiler).
pub fn sub_54b1d0(
    table: &mut [RetailSlotRecord],
    gate_enabled: bool,
    active: Option<usize>,
    mut log: impl FnMut(&'static str, Option<i32>),
) -> i32 {
    if !gate_enabled {
        return -10;
    }
    log("54b904", None);
    let Some(index) = active else {
        log("54b91c", None);
        return -8;
    };
    let group = table[index].byte_at(55);
    if group != 0 {
        for (i, record) in table.iter_mut().enumerate() {
            if record.byte_at(55) == group && record.byte_at(12) == 1 && record.i32_at(0) >= 0 {
                log("567e60", Some(i as i32));
            }
        }
        log("54b91c", Some(table.len() as i32));
    } else {
        log("567e60", None);
        log("54b91c", None);
    }
    0
}

/// The five globals used by `sub_54CC50` (display geometry and bit depth).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54cc50Colors {
    pub dword_5c4478: u32,
    pub dword_5c447c: u32,
    pub dword_5c4480: u32,
    pub dword_5c4484: u32,
    pub dword_5c4488: u32,
    pub byte_5c448c: u8,
}

/// The first 18 bytes produced by `sub_54CC50`: flags, bit depth, a 256
/// byte-palette marker for 8-bit modes, four geometry words and the aligned
/// depth byte.
pub fn sub_54cc50_header(colors: &Retail54cc50Colors) -> [u8; 18] {
    let aligned = colors.byte_5c448c.wrapping_add(7) & 0xF8;
    let mut h = [0u8; 18];
    h[0] = 0;
    h[1] = u8::from(aligned == 8);
    h[2] = if aligned == 8 { 1 } else { 2 };
    let palette_words: u16 = if aligned == 8 { 256 } else { 0 };
    h[5..7].copy_from_slice(&palette_words.to_le_bytes());
    h[7] = if aligned == 8 { 24 } else { 0 };
    h[8..10].copy_from_slice(&((colors.dword_5c447c as u16).to_le_bytes()));
    let offset10 = (colors.dword_5c4478 as u16).wrapping_sub(colors.dword_5c4488 as u16);
    h[10..12].copy_from_slice(&offset10.to_le_bytes());
    let offset12 = colors.dword_5c4484.wrapping_sub(colors.dword_5c447c) as u16;
    h[12..14].copy_from_slice(&offset12.to_le_bytes());
    let offset14 = colors.dword_5c4488.wrapping_sub(colors.dword_5c4480) as u16;
    h[14..16].copy_from_slice(&offset14.to_le_bytes());
    h[16] = aligned;
    h[17] = 32;
    h
}

/// The 8-bit palette swap inside `sub_54CC50`: 256 triples become reversed
/// `[source+2, source+1, source+0]`.
pub fn sub_54cc50_palette(source: &[u8; 768]) -> [u8; 768] {
    let mut out = [0u8; 768];
    for i in (0..768).step_by(3) {
        out[i] = source[i + 2];
        out[i + 1] = source[i + 1];
        out[i + 2] = source[i];
    }
    out
}

/// `sub_54CC50` (`0x0054CC50`): build the 18-byte header, for an aligned
/// depth of 8 append the palette returned by `sub_55C800` after the triple
/// swap, then dispatch the rectangle to `sub_54CB40(a7c, a80, a88-a80,
/// a84-a7c, cursor)`.  When `byte_5C448C == 16` the result of the dispatch
/// is discarded and `sub_568CB8()` supplies the return value instead.
pub fn sub_54cc50(
    colors: &Retail54cc50Colors,
    mut palette_source: impl FnMut() -> [u8; 768],
    mut fill: impl FnMut(i32, i32, i32, i32) -> i32,
    mode16_return: impl FnOnce() -> i32,
) -> (Vec<u8>, i32) {
    let header = sub_54cc50_header(colors);
    let mut out = Vec::with_capacity(18 + 768);
    out.extend_from_slice(&header);
    if header[16] == 8 {
        let source = palette_source();
        out.extend_from_slice(&sub_54cc50_palette(&source));
    }
    let fill_result = fill(
        colors.dword_5c447c as i32,
        colors.dword_5c4480 as i32,
        colors.dword_5c4488.wrapping_sub(colors.dword_5c4480) as i32,
        colors.dword_5c4484.wrapping_sub(colors.dword_5c447c) as i32,
    );
    let result = if colors.byte_5c448c == 16 {
        mode16_return()
    } else {
        fill_result
    };
    (out, result)
}

/// `sub_54D7C0` (`0x0054D7C0`): three-way probe result.  `probe == false`
/// clears all three outputs and returns 0.  `probe == true` and
/// `check == true` clears only the third output and returns 1.  With
/// `check == false`, `sub_566F90` and `sub_567900` run and all outputs are
/// cleared; returns 0.
pub fn sub_54d7c0(
    probe: bool,
    check: bool,
    outputs: &mut [i32; 3],
    mut log: impl FnMut(&'static str),
) -> i32 {
    log("566f90");
    if !probe {
        *outputs = [0, 0, 0];
        return 0;
    }
    log("567300");
    if check {
        outputs[2] = 0;
        return 1;
    }
    log("567900");
    *outputs = [0, 0, 0];
    0
}

/// Lock state of `sub_54DB30`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54db30State {
    pub lock_initialized: bool,
}

/// `sub_54DB30` (`0x0054DB30`): lazily create the lock (`sub_555490`),
/// enter it, binary-search the sorted `(key, value)` table (128 entries
/// maximum) for `key`.  An existing row is either updated or, when `value`
/// is zero, removed; a missing key is inserted (after sorting) only when
/// `value` is non-zero and the table is not full.  Returns 1 when the table
/// changed and 0 otherwise; the lock is always left.
pub fn sub_54db30(
    state: &mut Retail54db30State,
    table: &mut Vec<(u32, u32)>,
    key: u32,
    value: u32,
    mut log: impl FnMut(&'static str, usize),
) -> i32 {
    if !state.lock_initialized {
        log("555490", 0);
        state.lock_initialized = true;
    }
    log("enter", 0);
    let mut result = 0;
    if let Some(pos) = table.iter().position(|&(k, _)| k == key) {
        if value != 0 {
            table[pos].1 = value;
        } else {
            log("sort", table.len());
            table.remove(pos);
            table.sort_by_key(|&(k, _)| k);
        }
        result = 1;
    } else if value != 0 && table.len() < 128 {
        table.push((key, value));
        table.sort_by_key(|&(k, _)| k);
        log("sort", table.len());
        result = 1;
    }
    log("leave", 0);
    result
}

/// `sub_54DCC0` (`0x0054DCC0`): call `sub_54CA30(a1, a2)`, unregister the
/// current routine (`sub_54A740(0x0054DCC0)`) and call `sub_55989D()`.
pub fn sub_54dcc0<T>(
    a1: i32,
    a2: i32,
    mut stop: impl FnMut(i32, i32),
    mut unregister: impl FnMut(u32),
    mut exit_fn: impl FnMut() -> T,
) -> T {
    stop(a1, a2);
    unregister(0x0054_DCC0);
    exit_fn()
}

/// `sub_54DE70` (`0x0054DE70`): locked scan of the 32-entry ring from the
/// cursor until `end`, stopping early when a decoded value is non-zero.
/// For a zero upper 16 bits the fallback `sub_551F20` is consulted; a zero
/// result advances the cursor modulo 32.  Returns `v0 | (byte1 << 16)`
/// where `byte1 = (word >> 8) & 0xFF`.  The cursor is left at the last
/// examined slot.
pub fn sub_54de70(
    ring: &[u32; 32],
    cursor: &mut usize,
    end: usize,
    mut fallback: impl FnMut() -> u32,
    mut log: impl FnMut(&'static str),
) -> u32 {
    log("enter");
    let mut v0 = 0u32;
    let mut v2 = 0u32;
    let mut v1 = *cursor;
    let mut guard = 0usize;
    while v1 != end && guard <= ring.len() * 2 {
        if v0 != 0 {
            break;
        }
        guard += 1;
        let word = ring[v1];
        *cursor = v1;
        v0 = word >> 16;
        v2 = (word >> 8) & 0xFF;
        if v0 == 0 {
            v0 = fallback();
        }
        v1 = *cursor;
        if v0 == 0 {
            v1 = (*cursor + 1) % ring.len();
        }
    }
    *cursor = v1;
    log("leave");
    v0 | (v2 << 16)
}

// ---------------------------------------------------------------------------
// 0x0054E220..0x0054FE30: window procedure state and display helpers
// ---------------------------------------------------------------------------

/// Globals tracked by `sub_54E220`: `dword_5C4334` (hook requested),
/// `dwThreadId != 0` (installed) and `dword_5C4368` (active dialog state).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54e220State {
    pub hook_requested: bool,
    pub hook_installed: bool,
    pub active: bool,
}

/// `sub_54E220` (`0x0054E220`): dialog message callback.  Only a non-zero
/// `a1` for the matching window is processed.  A message with non-zero low
/// `wParam` word and zero high word marks the dialog active, calls
/// `DefWindowProc`, optionally installs the hook (`dword_5C4334`) and calls
/// the resume callback (`dword_5C4348`).  Every other message calls the
/// resume callback when active, clears the active flag, removes an
/// installed hook, restores the cursor (`ShowCursor(true)`), calls
/// `sub_547C8C` and stores `DefWindowProc` in `*a6`.  Always returns 1.
pub fn sub_54e220(
    state: &mut Retail54e220State,
    a1_present: bool,
    hwnd_match: bool,
    wparam: u32,
    has_resume_cb: bool,
    out_a6: &mut i32,
    mut def_window_proc: impl FnMut() -> i32,
    mut log: impl FnMut(&'static str),
) -> i32 {
    if !a1_present || !hwnd_match {
        return 1;
    }
    let low = wparam & 0xFFFF;
    let high = wparam >> 16;
    if low != 0 && high == 0 {
        *out_a6 = def_window_proc();
        state.active = true;
        if state.hook_requested && !state.hook_installed {
            state.hook_installed = true;
            log("set_hook");
        }
        if has_resume_cb {
            log("resume");
        }
        return 1;
    }
    if has_resume_cb && state.active {
        log("resume");
    }
    if state.active {
        state.active = false;
    }
    if state.hook_requested && state.hook_installed {
        log("unhook");
        state.hook_installed = false;
    }
    log("show_cursor");
    log("547c8c");
    *out_a6 = def_window_proc();
    1
}

/// Position pair stored by `sub_54E490` at `a1+1128`/`a1+1132`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54e490Position {
    pub left: i32,
    pub top: i32,
}

/// `sub_54E490` (`0x0054E490`): for a present object, matching window and
/// non-fullscreen flag: read the client rectangle, convert it to screen
/// coordinates and store its left/top at `+1128`/`+1132`; call
/// `off_5C5974` when non-null.  Always returns 0.
pub fn sub_54e490(
    a1_present: bool,
    hwnd_match: bool,
    fullscreen: bool,
    rect: (i32, i32, i32, i32),
    has_callback: bool,
    position: &mut Retail54e490Position,
    mut log: impl FnMut(&'static str),
) -> i32 {
    if !a1_present || !hwnd_match || fullscreen {
        return 0;
    }
    log("get_client_rect");
    log("client_to_screen");
    position.left = rect.0;
    position.top = rect.1;
    if has_callback {
        log("5c5974");
    }
    0
}

/// `sub_54E510` (`0x0054E510`): message dispatch loop.  For a present
/// matching window, the low 16 bits of `wparam` give the repeat count,
/// clamped to `dword_9E94D0`; each iteration calls
/// `sub_54DD30(a4, (wparam >> 16) & 0x7F, (wparam & 0x01000000) != 0)`.
/// The disassembly around `0x0054E541..0x0054E54F` confirms the `dec ecx`
/// loop counter that Hex-Rays dropped.  Always returns 1.
pub fn sub_54e510(
    a1_present: bool,
    hwnd_match: bool,
    a4: i32,
    wparam: u32,
    limit: u32,
    mut dispatch: impl FnMut(i32, u32, bool),
) -> i32 {
    if a1_present && hwnd_match {
        let count = (wparam & 0xFFFF).min(limit);
        let byte2 = (wparam >> 16) & 0x7F;
        let flagged = (wparam & 0x0100_0000) != 0;
        for _ in 0..count {
            dispatch(a4, byte2, flagged);
        }
    }
    1
}

/// `sub_54E780` (`0x0054E780`): paint handler.  For a present matching
/// non-null window: if `*(a1+1121)` is set call `SetForegroundWindow`;
/// enter the paint critical section, `BeginPaint`, `EndPaint`, leave it;
/// call `off_5C5974` when it exists and the window is not fullscreen; set
/// `*a6 = 1`.  Always returns 1 and returns the resulting `*a6`.
pub fn sub_54e780(
    valid_window: bool,
    fullscreen: bool,
    has_callback: bool,
    mut log: impl FnMut(&'static str),
) -> (i32, i32) {
    let mut out = 0;
    if valid_window {
        if fullscreen {
            log("set_foreground");
        }
        log("enter_cs");
        log("begin_paint");
        log("end_paint");
        log("leave_cs");
        if has_callback && !fullscreen {
            log("5c5974");
        }
        out = 1;
    }
    (1, out)
}

/// `sub_54E890` (`0x0054E890`): binary-search the window handler table
/// (`sub_54DAB0`).  If found, its callback receives the default window
/// object and the three message arguments plus a scratch dword; a non-zero
/// return value yields the scratch dword.  Otherwise (or for a zero return)
/// `DefWindowProcA` supplies the result.
pub fn sub_54e890<F>(handler: Option<F>, def_result: i32) -> i32
where
    F: FnOnce(&mut i32) -> i32,
{
    let mut scratch = 0i32;
    let handled = match handler {
        Some(callback) => callback(&mut scratch),
        None => 0,
    };
    if handled != 0 {
        scratch
    } else {
        def_result
    }
}

/// Source record fields read by `sub_54F6F0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54f6f0Source {
    pub f4: u8,
    pub f5: u8,
    pub f6: u8,
    pub f8: u32,
    pub f12: u32,
    pub f20: u8,
    pub f24: u32,
    pub f84: u32,
    pub f88: u32,
    pub f92: u32,
    pub f96: u32,
    pub f106: u8,
}

/// Target fields updated by `sub_54F6F0` at `a1+20`, `+24`, `+28`, `+1120`,
/// `+1121` and `+1124`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54f6f0Target {
    pub f20: u32,
    pub f24: u32,
    pub f28: u32,
    pub f1120: u8,
    pub f1121: bool,
    pub f1124: bool,
}

/// `sub_54F6F0` (`0x0054F6F0`): build one 20-byte display mode record.
/// The mode byte at +19 is either the byte at source `+84` or the low byte
/// of the sum of `sub_54F6D0` over source `+88/+92/+96`; the sum is used
/// when source byte +5 lacks 0x10 or source dword +84 equals 16.  The record
/// receives source +12 at offset 0, source +8 at 4, dword `0x5C4374` at 12,
/// `u16 1` at 16, source +84 at 18 and the mode byte at 19; source +6 bit 2
/// replaces offset 8 with source +24, source +4 bit 5 adds source +20 to
/// the word at 16, and bits 7/6/0 (with source +106 bit 5) set bits
/// 1/2/4 of byte 12.  The optional `a3` branch adjusts bit 4 using target
/// +1124 and copies fields to the target.  Returns the mode byte.
pub fn sub_54f6f0(
    table: &mut [[u8; 20]],
    a2: i32,
    a3: bool,
    source: &Retail54f6f0Source,
    base_word: u32,
    target: &mut Retail54f6f0Target,
    mut sum_54f6d0: impl FnMut(u32, u32, u32) -> u8,
) -> u8 {
    let v11 = if (source.f5 & 0x10) == 0 || source.f84 == 16 {
        sum_54f6d0(source.f88, source.f92, source.f96)
    } else {
        source.f84 as u8
    };
    if a2 >= 0 {
        if let Some(record) = table.get_mut(a2 as usize) {
            record[0..4].copy_from_slice(&source.f12.to_le_bytes());
            record[4..8].copy_from_slice(&source.f8.to_le_bytes());
            record[18] = source.f84 as u8;
            record[19] = v11;
            record[16..18].copy_from_slice(&1u16.to_le_bytes());
            record[12..16].copy_from_slice(&base_word.to_le_bytes());
            if source.f6 & 4 != 0 {
                record[8..12].copy_from_slice(&source.f24.to_le_bytes());
            }
            if source.f4 & 0x20 != 0 {
                let word = u16::from_le_bytes([record[16], record[17]])
                    .wrapping_add(u16::from(source.f20));
                record[16..18].copy_from_slice(&word.to_le_bytes());
            }
            if source.f4 & 0x80 != 0 {
                record[12] |= 1;
            }
            if source.f4 & 0x40 != 0 {
                record[12] |= 2;
            }
            if source.f4 & 1 != 0 && source.f106 & 0x20 != 0 {
                record[12] |= 4;
            }
        }
    }
    if a3 {
        if a2 >= 0 {
            if let Some(record) = table.get_mut(a2 as usize) {
                if target.f1124 {
                    record[12] |= 0x10;
                } else {
                    record[12] &= !0x10;
                }
            }
        }
        if target.f1121 {
            target.f20 = source.f12;
            target.f24 = source.f8;
        }
        target.f28 = source.f84;
        target.f1120 = v11;
    }
    v11
}

/// Globals read/written by `sub_54FB40`: `dword_9E94F0` (enumeration count)
/// and `dword_9E94F4` (last enumerated value).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54fb40State {
    pub count: i32,
    pub last: i32,
}

/// `sub_54FB40` (`0x0054FB40`): query the 364-byte display mode structure
/// through vtable slot 44.  The decompiler places the flag byte at +7
/// (only bit 3 is reported), and the two dwords at +60 and +64.  On a
/// successful query the optional outputs receive those fields; when the
/// `a5` enumeration callback is supplied, `dword_9E94F0`/`dword_9E94F4`
/// are cleared, the vtable callback runs and `*a5` gets the final
/// `dword_9E94F4`.  Returns `dword_9E94F0 > 0`.
pub fn sub_54fb40(
    state: &mut Retail54fb40State,
    present: bool,
    query_ok: bool,
    field7: u8,
    field60: i32,
    field64: i32,
    enumerate: Option<impl FnOnce() -> (i32, i32)>,
) -> (bool, Option<i32>, Option<bool>, Option<i32>, Option<i32>) {
    if !present || !query_ok {
        return (false, None, None, None, None);
    }
    let out_a2 = Some(field60);
    let out_a3 = Some(field7 & 8 != 0);
    let out_a4 = Some(field64);
    let mut out_a5 = None;
    if let Some(callback) = enumerate {
        state.count = 0;
        state.last = 0;
        let (count, last) = callback();
        state.count = count;
        state.last = last;
        out_a5 = Some(last);
    }
    (state.count > 0, out_a2, out_a3, out_a4, out_a5)
}

/// Fields cleaned by `sub_54FE30`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54fe30State {
    pub f274: u32,
    pub f275: u32,
    pub f276: u32,
    pub f277: u32,
}

/// `sub_54FE30` (`0x0054FE30`): release the dword at +1096 when the base
/// object pointer is non-zero (vtable slot 40), free the +1104/+1108
/// resources with `sub_56AB20` (277 first, then 276), clear those words,
/// then release +1100 (if non-zero) and +1096 through `sub_551040`, and
/// clear both.  Returns 1.
pub fn sub_54fe30(
    state: &mut Retail54fe30State,
    base0: u32,
    mut on_release: impl FnMut(u32, u32),
    mut on_free_56ab20: impl FnMut(u32),
    mut on_release_551040: impl FnMut(u32),
) -> i32 {
    if state.f274 != 0 && base0 != 0 {
        on_release(base0, state.f274);
    }
    if state.f277 != 0 {
        on_free_56ab20(277);
    }
    if state.f276 != 0 {
        on_free_56ab20(276);
    }
    state.f276 = 0;
    let v3 = state.f275;
    state.f277 = 0;
    if v3 != 0 {
        on_release_551040(v3);
    }
    if state.f274 != 0 {
        on_release_551040(state.f274);
    }
    state.f274 = 0;
    state.f275 = 0;
    1
}

/// Globals changed by `sub_506100`: `word_5BE930`, the word at `a1+12`,
/// the limit at `a1+106` and `dword_8288C0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail506100State {
    pub word_5be930: i16,
    pub w12: i16,
    pub w106: i16,
    pub dword_8288c0: u32,
}

/// `sub_506100` (`0x00506100`): vertical scroll animation.  With a non-zero
/// dword through `a1+132` whose value is 1: when the word held through
/// `a1+124` is non-zero, the current value at +12 steps up by 20 and clamps
/// to the maximum at +106 (clearing `dword_8288C0` on equality); otherwise
/// it steps down by 20 and clamps to `word_5BE930` (pairfinal value 0xFF51,
/// i.e. -175), again clearing `dword_8288C0` on equality.  Hex-Rays lost
/// which pointer low word is returned in the first sub-branch, hence the
/// ledger status is partial; the state transitions are exact.
pub fn sub_506100(
    state: &mut Retail506100State,
    ptr132_nonzero: bool,
    ptr132_value: u32,
    p124_word_nonzero: bool,
) -> i16 {
    let v1 = state.word_5be930;
    if ptr132_nonzero && ptr132_value == 1 {
        if p124_word_nonzero {
            if state.w12 < state.w106 {
                state.w12 = state.w12.wrapping_add(20);
            }
            if state.w12 > state.w106 {
                state.w12 = state.w106;
            }
            if state.w12 == state.w106 {
                state.dword_8288c0 = 0;
            }
        } else {
            if state.w12 > v1 {
                state.w12 = state.w12.wrapping_sub(20);
            }
            if state.w12 < v1 {
                state.w12 = v1;
            }
            if state.w12 == v1 {
                state.dword_8288c0 = 0;
            }
        }
    }
    state.word_5be930 = v1;
    state.w12
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_512110_pending_lookup_and_commit() {
        let mut state = Retail512110State {
            pending: 1,
            stored: 5,
        };
        let input = Retail512110Input {
            dialog_status: 0,
            lookup_ok: true,
            new_value: 5,
            accept_update: true,
        };
        assert!(sub_512110(&mut state, input));
        assert_eq!(state.stored, 5);
        assert_eq!(state.pending, 0);
        let mut second = input;
        second.new_value = 9;
        assert!(!sub_512110(&mut state, second));
        assert_eq!(state.stored, 9);
        assert_eq!(state.pending, 0);
        let mut state2 = Retail512110State {
            pending: 3,
            stored: 5,
        };
        let mut third = input;
        third.new_value = 7;
        third.accept_update = false;
        assert!(!sub_512110(&mut state2, third));
        assert_eq!(state2.stored, 5);
        assert_eq!(state2.pending, 0);
        let mut state3 = Retail512110State {
            pending: 1,
            stored: 5,
        };
        let fourth = Retail512110Input {
            new_value: 5,
            accept_update: false,
            ..input
        };
        assert!(sub_512110(&mut state3, fourth));
        assert_eq!(state3.stored, 5);
        let mut state4 = Retail512110State {
            pending: 4,
            stored: 6,
        };
        let fifth = Retail512110Input {
            lookup_ok: false,
            accept_update: true,
            ..input
        };
        assert!(!sub_512110(&mut state4, fifth));
        assert_eq!(state4.stored, 6);
        assert_eq!(state4.pending, 0);
        let mut state5 = Retail512110State {
            pending: 1,
            stored: 5,
        };
        let sixth = Retail512110Input {
            dialog_status: 2,
            ..input
        };
        assert!(!sub_512110(&mut state5, sixth));
        assert_eq!(state5.stored, 5);
        assert_eq!(state5.pending, 2);
    }

    #[test]
    fn sub_512bc0_consumes_four_blocks_tracking_cursor() {
        let buf: Vec<u8> = (0..200u16).map(|i| (i % 251) as u8).collect();
        let mut cursor = 10usize;
        let mut seen = Vec::new();
        let out = sub_512bc0(&buf, &mut cursor, |src| {
            seen.push(usize::from(src[0]));
            let mut chunk = [0u8; 32];
            chunk[0] = src[0];
            chunk[31] = src[1];
            Some((chunk, 5))
        })
        .unwrap();
        assert_eq!(seen, vec![10, 15, 20, 25]);
        assert_eq!(cursor, 30);
        for block in 0..4 {
            assert_eq!(out[block * 32], buf[10 + 5 * block]);
            assert_eq!(out[block * 32 + 31], buf[11 + 5 * block]);
        }
        let mut cursor2 = 10;
        assert!(sub_512bc0(&buf, &mut cursor2, |_| None).is_none());
    }

    #[test]
    fn sub_513260_appends_four_records_and_checks_strict_limit() {
        let records = [[1u8; 32], [2u8; 32], [3u8; 32], [4u8; 32]];
        let mut state = Retail513260State {
            buffer: vec![0u8; 122880],
            cursor: 122751,
            clock: 0xFEED,
            ..Retail513260State::default()
        };
        let ret = sub_513260(&mut state, &records, |r| vec![r[0]; r[0] as usize]);
        assert_eq!(ret, 4);
        assert_eq!(state.cursor, 122761);
        assert_eq!(&state.buffer[122751..122752], &[1]);
        assert_eq!(&state.buffer[122752..122754], &[2, 2]);
        assert_eq!(&state.buffer[122754..122757], &[3, 3, 3]);
        assert_eq!(&state.buffer[122757..122761], &[4, 4, 4, 4]);
        assert_eq!(state.fail_flag, 0);
        assert_eq!(state.retry_flag, 0);
        let mut overflow = Retail513260State {
            buffer: vec![0u8; 122880],
            cursor: 122752,
            clock: 0x1234,
            ..Retail513260State::default()
        };
        let mut called = 0;
        let ret2 = sub_513260(&mut overflow, &records, |_| {
            called += 1;
            vec![0]
        });
        assert_eq!(ret2, 0x1234);
        assert_eq!(called, 0);
        assert_eq!(overflow.cursor, 122752);
        assert_eq!(overflow.retry_flag, 0x1234);
        assert_eq!(overflow.fail_flag, 1);
    }

    #[test]
    fn sub_513620_skips_to_token_and_parses_atoi() {
        let digit = |b: u8| b.is_ascii_digit() || b == b'-';
        let bytes = b"xx/12/345,rest\0";
        let mut pos = 0;
        assert_eq!(sub_513620(bytes, &mut pos, digit), 345);
        assert_eq!(bytes[pos], b',');
        let mut pos = 0;
        assert_eq!(sub_513620(b"abc123x\0", &mut pos, digit), 123);
        assert_eq!(pos, 6);
        let mut pos = 0;
        assert_eq!(sub_513620(b"z-17,\0", &mut pos, digit), -17);
        let mut pos = 0;
        assert_eq!(sub_513620(b"zzzz\0", &mut pos, digit), 0);
    }

    #[test]
    fn sub_513830_selects_line_and_csv_field() {
        let data = b"a,b,cc\n1,22,333\nx,y\n";
        assert_eq!(sub_513830(data, 0, 0).as_deref(), Some(&b"a"[..]));
        assert_eq!(sub_513830(data, 0, 2).as_deref(), Some(&b"cc"[..]));
        assert_eq!(sub_513830(data, 1, 2).as_deref(), Some(&b"333"[..]));
        assert_eq!(sub_513830(data, 2, 1).as_deref(), Some(&b"y"[..]));
        assert_eq!(sub_513830(data, 3, 0), None);
        assert_eq!(sub_513830(data, 0, 3), None);
        assert_eq!(sub_513830(data, 1, 4), None);
        assert_eq!(sub_513830(b"\n", 0, 0), None);
        assert_eq!(sub_513830(b"ab,cd", 0, 1).as_deref(), Some(&b"c"[..]));
        assert_eq!(sub_513830(b"ab,", 0, 1), None);
        assert_eq!(
            sub_513830(b"a,b\r\nc,d\n", 0, 1).as_deref(),
            Some(&b"b"[..])
        );
    }

    #[test]
    fn sub_514070_updates_five_menu_entries_by_probe() {
        let mut entries = [Some(0xABu8); 5];
        assert_eq!(sub_514070(false, 0, &mut entries), 0);
        assert_eq!(entries, [Some(0xABu8); 5]);
        assert_eq!(sub_514070(true, 0, &mut entries), 0);
        assert_eq!(
            entries,
            [Some(0xAB), Some(0xAB), Some(0xAB), Some(0xAB), Some(0xAA)]
        );
        assert_eq!(sub_514070(true, 8, &mut entries), 0);
        assert_eq!(
            entries,
            [Some(0xAB), Some(0xAA), Some(0xAB), Some(0xAA), Some(0xAA)]
        );
        assert_eq!(sub_514070(true, 9, &mut entries), 0);
        assert_eq!(
            entries,
            [Some(0xAB), Some(0xAA), Some(0xAB), Some(0xAA), Some(0xAB)]
        );
        let mut with_none = [None, Some(0xAB), None, Some(0xAB), None];
        assert_eq!(sub_514070(true, 5, &mut with_none), 0);
        assert_eq!(with_none, [None, Some(0xAA), None, Some(0xAA), None]);
    }

    #[test]
    fn sub_514870_returns_two_for_probe_one_or_three() {
        let mut flag = 0xEEu8;
        let mut zero = 0;
        let mut notes = Vec::new();
        assert_eq!(
            sub_514870(0, 1, &mut flag, 0x99, || zero += 1, |v| notes.push(v)),
            0
        );
        assert_eq!((flag, zero, notes.len()), (0xEE, 0, 0));
        assert_eq!(
            sub_514870(1, 1, &mut flag, 0x99, || zero += 1, |v| notes.push(v)),
            2
        );
        assert_eq!(flag, 1);
        flag = 0xEE;
        assert_eq!(
            sub_514870(1, 7, &mut flag, 0x99, || zero += 1, |v| notes.push(v)),
            2
        );
        assert_eq!(flag, 0);
        flag = 0xEE;
        assert_eq!(
            sub_514870(1, 0, &mut flag, 0x99, || zero += 1, |v| notes.push(v)),
            0
        );
        assert_eq!((flag, zero, notes), (0xEE, 1, vec![0x99]));
        assert_eq!(sub_514870(2, 1, &mut flag, 0x99, || {}, |_| {}), 0);
        flag = 0;
        assert_eq!(sub_514870(3, 0, &mut flag, 0x99, || {}, |_| {}), 2);
        assert_eq!(flag, 1);
    }

    #[test]
    fn sub_514930_and_sub_5149f0_accept_reject_payloads() {
        let mut payload = vec![0x33u8; 0x510];
        payload[4..8].copy_from_slice(b"ABC\0");
        payload[56..60].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        let mut state = Retail514930State::default();
        let mut out = [0xEEu8; 0x510];
        let mut unregister = 0;
        let mut notes = Vec::new();
        let ret = sub_514930(
            0,
            Some(&payload),
            &mut out,
            &mut state,
            || unregister += 1,
            |v| notes.push(v),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.code, 0);
        assert_eq!(state.field_56c, 0x1122_3344);
        assert_eq!(&out[..0x50C], &payload[..0x50C]);
        assert_eq!(&out[0x50C..0x510], &[0, 0, 0, 0]);
        assert_eq!((unregister, notes), (1, vec![0x1122_3344]));
        let mut out2 = [0xEEu8; 0x510];
        let mut state2 = Retail514930State::default();
        let mut unregister2 = 0;
        assert_eq!(
            sub_514930(0, None, &mut out2, &mut state2, || unregister2 += 1, |_| {}),
            -17
        );
        assert_eq!(state2.code, -17);
        assert_eq!(unregister2, 0);
        assert!(out2.iter().all(|&b| b == 0));
        let long = vec![0x41u8; 0x510];
        let mut out3 = [0xEEu8; 0x510];
        let mut state3 = Retail514930State::default();
        assert_eq!(
            sub_514930(
                0,
                Some(&long),
                &mut out3,
                &mut state3,
                || panic!("not called"),
                |_| panic!("not called")
            ),
            0
        );
        assert_eq!(state3.code, 0);
        assert!(out3.iter().all(|&b| b == 0));
        let mut out4 = [0xEEu8; 0x510];
        let mut state4 = Retail514930State::default();
        let mut unregister4 = 0;
        let mut notes4 = Vec::new();
        let ret4 = sub_5149f0(
            0,
            Some(&payload),
            &mut out4,
            &mut state4,
            || unregister4 += 1,
            |v| notes4.push(v),
        );
        assert_eq!(ret4, -17);
        assert_eq!(state4.code, -17);
        assert_eq!(state4.field_56c, 0x1122_3344);
        assert_eq!(&out4[..0x50C], &payload[..0x50C]);
        assert_eq!(&out4[0x50C..0x510], &[1, 0, 0, 0]);
        assert_eq!((unregister4, notes4), (1, vec![0x1122_3344]));
        let mut state5 = Retail514930State::default();
        let mut out5 = [0u8; 0x510];
        assert_eq!(
            sub_5149f0(
                0,
                Some(&long),
                &mut out5,
                &mut state5,
                || panic!("not called"),
                |_| panic!("not called")
            ),
            -1
        );
        assert_eq!(state5.code, -1);
        let mut state6 = Retail514930State::default();
        assert_eq!(
            sub_5149f0(
                5,
                Some(&payload),
                &mut out5,
                &mut state6,
                || panic!("not called"),
                |_| panic!("not called")
            ),
            5
        );
        assert_eq!(state6.code, 5);
    }

    #[test]
    fn sub_515390_formats_and_colours_text_draws() {
        let (ret, draw) = sub_515390("SCORE", 0x1234_5678, 0, true, 16, 100);
        assert_eq!(ret, 1);
        assert_eq!(
            draw,
            Some(Retail515390Draw {
                text: "SCORE".to_owned(),
                x: 108,
                base: 0,
                style: 5,
                color: 0xFFFF_FFFF,
                font: 16,
            })
        );
        let (_, draw) = sub_515390("SCORE", 0x0012_3456, 1, false, 24, 100);
        let draw = draw.unwrap();
        assert_eq!(draw.text, "18");
        assert_eq!(draw.x, 112);
        assert_eq!(draw.color, 0xFF34_F9D5);
        let (ret, draw) = sub_515390("x", 0, 2, false, 16, 0);
        assert_eq!(ret, 1);
        assert_eq!(draw, None);
    }

    #[test]
    fn sub_515cc0_copies_text_and_branches_on_word_853258() {
        let mut state = Retail515cc0State::default();
        let mut flag = 9u8;
        let mut c1 = 0;
        let mut c2 = 0;
        assert_eq!(
            sub_515cc0(
                0,
                0,
                "abc",
                &mut state,
                &mut flag,
                |_| {
                    c1 += 1;
                    0
                },
                || {
                    c2 += 1;
                    0
                }
            ),
            0
        );
        assert_eq!(flag, 0);
        assert!(state.path.is_empty());
        flag = 9;
        assert_eq!(
            sub_515cc0(3, 0, "abc", &mut state, &mut flag, |_| 0, || 0),
            0
        );
        assert_eq!(flag, 1);
        flag = 9;
        assert_eq!(
            sub_515cc0(1, 1, "abc", &mut state, &mut flag, |_| 0, || 0),
            0
        );
        assert_eq!(flag, 1);
        assert!(state.path.is_empty());
        flag = 9;
        assert_eq!(
            sub_515cc0(
                1,
                0,
                "hello",
                &mut state,
                &mut flag,
                |_| {
                    c1 += 1;
                    0
                },
                || {
                    c2 += 1;
                    0x77
                }
            ),
            0x77
        );
        assert_eq!(flag, 1);
        assert_eq!(state.path, b"hello");
        assert_eq!((c1, c2), (0, 1));
        let mut state2 = Retail515cc0State {
            word_853258: 1,
            ..Retail515cc0State::default()
        };
        let mut flag2 = 9u8;
        let mut arg = 0;
        assert_eq!(
            sub_515cc0(
                1,
                0,
                "hi",
                &mut state2,
                &mut flag2,
                |v| {
                    arg = v;
                    0x66
                },
                || 0x77
            ),
            0x66
        );
        assert_eq!(arg, 1);
        assert_eq!(flag2, 0);
        assert_eq!(state2.path, b"hi");
    }

    #[test]
    fn sub_517ba0_delivers_records_then_none_and_returns_callback() {
        let records = vec![b"AA".to_vec(), b"BB".to_vec()];
        let mut seen = Vec::new();
        let r = sub_517ba0(0x55, &records, 2, {
            Some(|a: i32, rec: Option<&[u8]>| {
                match rec {
                    Some(bytes) => seen.push(format!("{:X}:{}", a, String::from_utf8_lossy(bytes))),
                    None => seen.push(format!("{:X}:none", a)),
                }
                0
            })
        });
        assert_eq!(r, 0);
        assert_eq!(seen, vec!["55:AA", "55:BB", "55:none"]);
        assert_eq!(
            sub_517ba0(0x55, &records, 1, None::<fn(i32, Option<&[u8]>) -> i32>),
            0x55
        );
        let mut seen2 = Vec::new();
        let r2 = sub_517ba0(0x55, &records, 0, {
            Some(|a: i32, rec: Option<&[u8]>| {
                seen2.push((a, rec.is_some()));
                0x88
            })
        });
        assert_eq!(r2, 0x88);
        assert_eq!(seen2, vec![(0x55, false)]);
        let mut final_seen = Vec::new();
        let r3 = sub_517ba0(0x55, &records, 1, {
            Some(|a: i32, rec: Option<&[u8]>| {
                final_seen.push(rec.is_some());
                if rec.is_some() {
                    0
                } else {
                    0x77
                }
            })
        });
        assert_eq!(r3, 0x77);
        assert_eq!(final_seen, vec![true, false]);
    }

    #[test]
    fn sub_518100_builds_record_and_derives_probe_flag() {
        let mut payload = [0u8; 40];
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte = i as u8;
        }
        let mut cb_arg = -1;
        let (ret, flag, out) = sub_518100(
            0x55,
            "FIRST",
            "",
            &payload,
            0,
            Some(|_a: i32, x: i32| {
                cb_arg = x;
                0x77
            }),
        );
        assert_eq!(ret, 0x77);
        assert!(flag);
        assert_eq!(cb_arg, 0);
        assert_eq!(out.name_a, b"FIRST");
        assert!(out.name_b.is_empty());
        assert_eq!(out.kind, 2);
        assert_eq!(out.payload40, payload);
        assert_eq!(out.word, 8);
        let (ret, flag, out) = sub_518100(0x55, "A", "B", &payload, 5, None::<fn(i32, i32) -> i32>);
        assert_eq!(ret, 0x55);
        assert!(!flag);
        assert_eq!(out.kind, 1);
        assert_eq!(out.name_b, b"B");
    }

    #[test]
    fn sub_518480_and_sub_518850_are_gated_and_pass_copies() {
        let mut src = [0u8; 64];
        for (i, byte) in src.iter_mut().enumerate() {
            *byte = (i * 3) as u8;
        }
        let mut probe_log = Vec::new();
        let ret = sub_518480(
            0x55,
            true,
            false,
            &src,
            |stage, bytes| probe_log.push((stage, *bytes)),
            Some(|| 0x99),
        );
        assert_eq!(ret, 0x99);
        assert_eq!(probe_log, vec![(0x7c, src), (0x84, src)]);
        let mut probe_calls = 0;
        let ret = sub_518480(
            0x55,
            false,
            false,
            &src,
            |_, _| probe_calls += 1,
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(probe_calls, 0);
        let ret = sub_518480(
            0x55,
            false,
            true,
            &src,
            |_, _| probe_calls += 1,
            None::<fn() -> i32>,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(probe_calls, 2);
        let records = vec![b"r0".to_vec(), b"r1".to_vec()];
        let mut seen = Vec::new();
        let r = sub_518850(0x22, 0x99, true, &records, 2, {
            Some(|_a: i32, rec: Option<&[u8]>| {
                seen.push(rec.is_some());
                0x44
            })
        });
        assert_eq!(r, 0x44);
        assert_eq!(seen, vec![true, true, false]);
        let mut seen2 = 0;
        let mut seen3 = 0;
        assert_eq!(
            sub_518850(0x22, 0, true, &records, 2, {
                Some(|_a: i32, _rec: Option<&[u8]>| {
                    seen2 += 1;
                    0
                })
            }),
            0x22
        );
        assert_eq!(seen2, 0);
        assert_eq!(
            sub_518850(0x22, 0x99, false, &records, 2, {
                Some(|_a: i32, _rec: Option<&[u8]>| {
                    seen3 += 1;
                    0
                })
            }),
            0x22
        );
        assert_eq!(seen3, 0);
        assert_eq!(
            sub_518850(
                0x22,
                0x99,
                true,
                &records,
                1,
                None::<fn(i32, Option<&[u8]>) -> i32>
            ),
            0x22
        );
    }

    #[test]
    fn sub_518900_builds_twenty_byte_request() {
        let mut captured = [0u8; 20];
        let mut called = 0;
        let ret = sub_518900(
            0x55,
            0x1234_5678,
            true,
            0xAABB_CCDD,
            |req| captured = *req,
            Some(|_a: i32, _req: &Retail518900Request| {
                called += 1;
                0x77
            }),
        );
        assert_eq!(ret, 0x77);
        assert_eq!(called, 1);
        assert_eq!(
            captured,
            [0x78, 0x56, 0x34, 0x12, 0xDD, 0xCC, 0xBB, 0xAA, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        let mut probes = 0;
        assert_eq!(
            sub_518900(
                0x55,
                0,
                true,
                9,
                |_| probes += 1,
                None::<fn(i32, &Retail518900Request) -> i32>
            ),
            0x55
        );
        assert_eq!(probes, 0);
        assert_eq!(
            sub_518900(
                0x55,
                1,
                false,
                9,
                |_| probes += 1,
                None::<fn(i32, &Retail518900Request) -> i32>
            ),
            0x55
        );
        assert_eq!(probes, 0);
        assert_eq!(
            sub_518900(
                0x55,
                7,
                true,
                9,
                |_| probes += 1,
                None::<fn(i32, &Retail518900Request) -> i32>
            ),
            0x55
        );
        assert_eq!(probes, 1);
    }

    #[test]
    fn sub_518a60_clamps_probe_result_and_inits_once() {
        let mut state = Retail518A60State {
            gate_5dc: true,
            ..Retail518A60State::default()
        };
        let mut inits = 0;
        let mut probes = 0;
        let r = sub_518a60(
            &mut state,
            0x55,
            0,
            || inits += 1,
            |_v| probes += 1,
            None::<fn(i32, i32) -> i32>,
        );
        assert_eq!(r, 0x55);
        assert_eq!(state.word_852ee4, 1);
        assert_eq!((inits, probes), (1, 1));
        let mut args = None;
        let r = sub_518a60(
            &mut state,
            0x55,
            5,
            || inits += 1,
            |_v| probes += 1,
            Some(|a: i32, v: i32| {
                args = Some((a, v));
                0x77
            }),
        );
        assert_eq!(r, 0x77);
        assert_eq!(state.word_852ee4, 5);
        assert_eq!((inits, probes), (1, 2));
        assert_eq!(args, Some((0x55, 5)));
        let mut args2 = None;
        let r = sub_518a60(
            &mut state,
            0x55,
            -3,
            || inits += 1,
            |_v| {},
            Some(|a: i32, v: i32| {
                args2 = Some((a, v));
                0x88
            }),
        );
        assert_eq!(r, 0x88);
        assert_eq!(state.word_852ee4, 0);
        assert_eq!(args2, Some((0x55, -3)));
        let mut state2 = Retail518A60State::default();
        let touched = Cell::new(0);
        assert_eq!(
            sub_518a60(
                &mut state2,
                0x55,
                5,
                || touched.set(touched.get() + 1),
                |_v| touched.set(touched.get() + 1),
                Some(|_, _| {
                    touched.set(touched.get() + 1);
                    0
                })
            ),
            0x55
        );
        assert_eq!(touched.get(), 0);
    }

    #[test]
    fn sub_52ec40_initialises_words_and_publishes_probe_word() {
        let mut words = [0u16; 68];
        let mut global = 0xDEAD_BEEF;
        let mut next = 0x100u16;
        let ret = sub_52ec40(&mut words, 0, None, &mut global, || {
            let value = next;
            next += 1;
            value
        });
        assert_eq!(ret, 0x10B);
        assert_eq!(words[62], 2000);
        assert_eq!(words[48], 0);
        assert_eq!(words[64], 0);
        assert_eq!(words[65], 1999);
        assert_eq!(words[51], 0x100);
        assert_eq!(words[52], 0x101);
        assert_eq!(words[54], 0x102);
        assert_eq!(words[53], 0x103);
        assert_eq!(words[55], 0x104);
        assert_eq!(words[60], 0x105);
        assert_eq!(words[56], 0x106);
        assert_eq!(words[57], 0x107);
        assert_eq!(words[58], 0x108);
        assert_eq!(words[59], 0x109);
        assert_eq!(words[66], 0x10A);
        assert_eq!(words[67], 0x10B);
        assert_eq!(global, 0xDEAD_BEEF);
        let mut words = [0u16; 68];
        words[62] = 50;
        words[60] = 0xABCD;
        let mut global = 0;
        let mut next = 0u16;
        let ret = sub_52ec40(&mut words, 1, Some(0x1234), &mut global, || {
            next += 1;
            next
        });
        assert_eq!(words[62], 50);
        assert_eq!(words[61], 0x1234);
        assert_eq!(words[64], 0x1234);
        assert_eq!(words[65], 49);
        assert_eq!(global, 0x1234);
        assert_eq!(ret, 12);
        assert_eq!(words[67], 12);
        assert_eq!(words[66], 11);
        assert_eq!(words[60], 6);
    }

    #[test]
    fn sub_52fbe0_builds_input_restores_clock_and_truncates() {
        let mut clock = 0x5A5A;
        let log = RefCell::new(Vec::new());
        let mut captured = [0u8; 8];
        let ret = sub_52fbe0(
            0x42,
            0x99,
            &mut clock,
            0xCAFE,
            |v| log.borrow_mut().push(format!("552550:{:X}", v)),
            |input| {
                captured = *input;
                log.borrow_mut().push("552840".to_owned());
                -3.75_f32
            },
            || log.borrow_mut().push("469130".to_owned()),
        );
        assert_eq!(ret, -3);
        assert_eq!(clock, 0x5A5A);
        assert_eq!(captured, [0x42, 0x99, 0, 0, 0x42, 0, 0, 0]);
        assert_eq!(
            *log.borrow(),
            vec!["552550:0", "552550:CAFE", "552840", "469130"]
        );
    }

    #[test]
    fn sub_5450de_and_sub_54537b_store_and_report_rdtsc_entries() {
        let mut state = Retail5450deState::default();
        let called = Cell::new(false);
        let r = sub_5450de(
            &mut state,
            0x2000,
            || {
                called.set(true);
                Some(0x1000)
            },
            0x1122_3344_5566_7788,
        );
        assert!(r.is_none());
        assert!(!called.get());
        assert_eq!(state.head, 0);
        state.gate = true;
        let r = sub_5450de(&mut state, 0x4455_6677, || None, 0x1122_3344_5566_7788);
        assert!(r.is_none());
        assert_eq!(state.head, 0x4455_6677);
        assert_eq!(state.depth, 0);
        let r = sub_5450de(
            &mut state,
            0x4455_6677,
            || Some(0x1000),
            0x1122_3344_5566_7788,
        )
        .unwrap();
        assert_eq!(
            r,
            Retail5450deEntry {
                header: 0x4455_6673,
                ts_hi: 0x1122_3344,
                ts_lo: 0x5566_7788,
            }
        );
        assert_eq!(state.depth, 1);
        let mut depth = 3;
        let mut out = Vec::new();
        assert_eq!(
            sub_54537b(
                false,
                &mut depth,
                (0x1122_3344, 0x5566_7788),
                0x1122_3344_5566_7799,
                true,
                |s| out.push(s)
            ),
            None
        );
        assert_eq!(depth, 3);
        assert!(out.is_empty());
        let r = sub_54537b(
            true,
            &mut depth,
            (0x1122_3344, 0x5566_7788),
            0x1122_3344_5566_7799,
            true,
            |s| out.push(s),
        );
        assert_eq!(r, Some(0x11));
        assert_eq!(out, vec!["root  011\n".to_owned()]);
        assert_eq!(depth, 2);
        let r = sub_54537b(
            true,
            &mut depth,
            (0, 5),
            0x0000_0001_0000_0002,
            false,
            |s| out.push(s),
        );
        assert_eq!(r, Some(0xFFFF_FFFD));
        assert_eq!(depth, 1);
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn sub_5486c0_accumulates_1193_per_ms_and_runs_callbacks() {
        assert_eq!(sub_5486c0_accumulate(0xFFFF, 100), (2, 0xD203));
        assert_eq!(sub_5486c0_accumulate(0, 1000), (18, 13352));
        assert_eq!(sub_5486c0_accumulate(0, 50), (0, 59650));
        let mut state = Retail5486c0State {
            running: true,
            tick: 4066,
            tick50: 0,
            carry38: 0,
            handle: 0,
            mirror_5c397c: true,
        };
        let mut starts = Vec::new();
        let mut timers = Vec::new();
        let ret = sub_5486c0(
            &mut state,
            2,
            &[1000, 50],
            0b101,
            0xB74,
            |h| starts.push(h),
            |i| timers.push(i),
        );
        assert_eq!(ret, 0);
        assert_eq!((state.tick, state.tick50, state.carry38), (4068, 2, 19));
        assert_eq!(state.handle, 0);
        assert!(!state.mirror_5c397c);
        assert_eq!(starts, vec![0xB74, 0xB74, 0xB74]);
        assert_eq!(timers, vec![0, 2, 0, 2]);
        let mut state2 = Retail5486c0State {
            running: false,
            tick: 7,
            ..Retail5486c0State::default()
        };
        let mut starts2 = Vec::new();
        let ret = sub_5486c0(
            &mut state2,
            5,
            &[1, 2, 3],
            0xFF,
            0xB74,
            |h| starts2.push(h),
            |_| panic!("no timer"),
        );
        assert_eq!(ret, 0);
        assert_eq!(starts2.len(), 1);
        assert_eq!(state2.tick, 7);
        assert_eq!(state2.handle, 0);
    }

    #[test]
    fn sub_5487c0_starts_and_stops_the_thread_state() {
        let mut state = Retail5487c0State {
            callback: None,
            thread: 0,
            token: 0x14,
        };
        let mut start_args = None;
        let mut pumps = 0;
        let mut waited = None;
        let r = sub_5487c0(
            &mut state,
            Some(0x5490F0),
            |token, a2| {
                start_args = Some((token, a2));
                0x1000
            },
            || {
                pumps += 1;
                if pumps == 1 {
                    (0, 0xAA)
                } else {
                    (1, 0xBB)
                }
            },
            |t| waited = Some(t),
        );
        assert_eq!(r, 0xBB);
        assert_eq!(state.thread, 1);
        assert_eq!(state.callback, Some(0x5490F0));
        assert_eq!(start_args, Some((0x14, 0)));
        assert_eq!(pumps, 2);
        assert_eq!(waited, None);
        let r = sub_5487c0(
            &mut state,
            None,
            |_, _| panic!("no start"),
            || (0, 0xCC),
            |t| waited = Some(t),
        );
        assert_eq!(r, 0xCC);
        assert_eq!(state.thread, 0);
        assert_eq!(state.callback, None);
        assert_eq!(waited, Some(1));
        let r = sub_5487c0(
            &mut state,
            None,
            |_, _| panic!("no start"),
            || panic!("no pump"),
            |_| panic!("no wait"),
        );
        assert_eq!(r, 0);
        let mut state2 = Retail5487c0State {
            callback: None,
            thread: 5,
            token: 0,
        };
        assert_eq!(
            sub_5487c0(
                &mut state2,
                Some(1),
                |_, _| panic!("no start"),
                || panic!("no pump"),
                |_| panic!("no wait")
            ),
            0
        );
    }

    #[test]
    fn fptc_carries_fraction_and_schedules_with_missed_guard() {
        let mut state = RetailFptcState {
            frac: 0x7000,
            increment: 0x7D000,
            due: 81_780_757,
            running: true,
            period: 5,
            ..RetailFptcState::default()
        };
        let mut called = None;
        let action = fptc(&mut state, 81_780_757, |delay, period| {
            called = Some((delay, period));
            0x123
        });
        assert_eq!(state.frac, 0x4000);
        assert_eq!(state.due, 81_780_765);
        assert_eq!(called, Some((7, 5)));
        assert_eq!(action.carry, 8);
        assert_eq!(action.scheduled_delay, Some(7));
        assert_eq!(state.timer_handle, 0x123);
        assert!(!action.timer_failed);
        assert!(action.housekeeping);
        let mut state2 = RetailFptcState {
            due: 100,
            running: true,
            period: 2,
            beat_handle: 0x22,
            beat_enabled: false,
            thread_handle: 0x33,
            ..RetailFptcState::default()
        };
        let mut args = None;
        let action = fptc(&mut state2, 2000, |delay, period| {
            args = Some((delay, period));
            0
        });
        assert_eq!(args, Some((1, 2)));
        assert_eq!(state2.due, 2001);
        assert_eq!(state2.missed, 1);
        assert!(action.missed_reset);
        assert!(action.timer_failed);
        assert!(action.end_period);
        assert!(!state2.running);
        assert!(action.beat_wake);
        assert!(action.thread_wake);
        let mut state3 = RetailFptcState {
            frac: 0xFFFF,
            increment: 1,
            ..RetailFptcState::default()
        };
        let action = fptc(&mut state3, 0, |_, _| panic!("not running"));
        assert_eq!((action.carry, state3.frac, state3.due), (1, 0, 1));
        assert!(action.housekeeping);
    }

    #[test]
    fn sub_548980_resets_timer_state_and_pumps_until_both_clear() {
        let mut state = Retail548980State {
            running: true,
            mirror_5c397c: 5,
            timer: 7,
            period: 1,
            thread: 9,
            flag_5c3a8c: 3,
            ptr_5c39c0: 0x44,
            frac: 0x7000,
        };
        let log = RefCell::new(Vec::new());
        let r = sub_548980(
            &mut state,
            |t| log.borrow_mut().push(format!("kill:{t}")),
            |p| log.borrow_mut().push(format!("end:{p}")),
            |t| log.borrow_mut().push(format!("delay:{t}")),
            |arg| {
                log.borrow_mut().push(format!("pump:{arg}"));
                (7, 0)
            },
        );
        assert!(r);
        assert_eq!(*log.borrow(), vec!["kill:7", "end:1", "delay:9", "pump:1"]);
        assert_eq!(state, Retail548980State::default());
        let mut state2 = Retail548980State {
            running: false,
            timer: 7,
            period: 1,
            thread: 9,
            flag_5c3a8c: 3,
            ptr_5c39c0: 0x44,
            frac: 0x7000,
            mirror_5c397c: 5,
        };
        let calls = Cell::new(0);
        let r = sub_548980(
            &mut state2,
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
            |_| {
                calls.set(calls.get() + 1);
                (0, 0)
            },
        );
        assert!(!r);
        assert_eq!(calls.get(), 0);
        assert_eq!(
            state2,
            Retail548980State {
                running: false,
                mirror_5c397c: 5,
                timer: 0,
                period: 0,
                thread: 9,
                flag_5c3a8c: 0,
                ptr_5c39c0: 0,
                frac: 0,
            }
        );
    }

    #[test]
    fn sub_549118_selects_sample_rate_by_flag_bits() {
        assert_eq!(sub_549118_sample_rate(0), None);
        assert_eq!(sub_549118_sample_rate(0x200), Some(11025));
        assert_eq!(sub_549118_sample_rate(0x400), Some(16000));
        assert_eq!(sub_549118_sample_rate(0x800), Some(22050));
        assert_eq!(sub_549118_sample_rate(0x1000), Some(32000));
        assert_eq!(sub_549118_sample_rate(0x2000), Some(0xAC44));
        assert_eq!(sub_549118_sample_rate(0x2800), Some(22050));
        assert_eq!(sub_549118_sample_rate(0x1400), Some(16000));
        assert_eq!(sub_549118_sample_rate(0x300), Some(11025));
        let mut state = Retail549118State::default();
        let mut flow = Vec::new();
        let r = sub_549118(0x400, 1, false, &mut state, 0, false, |s| flow.push(s));
        assert_eq!(r, 0);
        assert_eq!(state.sample_rate, 16000);
        assert_eq!(state.status, 0);
        assert_eq!(state.last_flags, 0x400);
        assert!(state.init_hook && state.mixer && state.started && state.dirty);
        assert_eq!(flow, vec!["atexit", "5651a8", "5487c0(5490f0)", "54dcb0"]);
        flow.clear();
        let r = sub_549118(0, 0, true, &mut state, 0, false, |s| flow.push(s));
        assert_eq!(r, 0);
        assert_eq!(flow, vec!["5487c0(null)", "54dcb0", "9e6d80"]);
        assert_eq!(state.status, 0);
        assert!(!state.init_hook);
        assert!(!state.mixer);
        let mut state2 = Retail549118State::default();
        let mut flow2 = Vec::new();
        assert_eq!(
            sub_549118(0x100, 1, false, &mut state2, 1, true, |s| flow2.push(s)),
            0
        );
        assert_eq!(state2.status, -8);
        assert!(state2.started);
        assert!(flow2.is_empty());
        assert_eq!(state2.sample_rate, 0);
        let mut state3 = Retail549118State::default();
        assert_eq!(
            sub_549118(0x400, 0, false, &mut state3, 1, false, |_| panic!()),
            0
        );
        assert_eq!(state3.status, 0);
        assert!(state3.started);
        let mut state4 = Retail549118State::default();
        assert_eq!(
            sub_549118(0x400, -5, false, &mut state4, 1, false, |_| panic!()),
            0
        );
        assert_eq!(state4.status, -5);
        assert!(state4.started);
        let mut state5 = Retail549118State::default();
        let mut flow5 = Vec::new();
        assert_eq!(
            sub_549118(0x800, 1, false, &mut state5, 0, true, |s| flow5.push(s)),
            0
        );
        assert_eq!(state5.sample_rate, 22050);
        assert_eq!(
            flow5,
            vec!["atexit", "5651a8", "9e6dbc", "5487c0(5490f0)", "54dcb0"]
        );
        flow5.clear();
        let mut state6 = Retail549118State::default();
        assert_eq!(
            sub_549118(0x800, 1, false, &mut state6, -7, false, |s| flow5.push(s)),
            0
        );
        assert_eq!(state6.status, -7);
        assert_eq!(flow5, vec!["atexit", "5651a8"]);
        assert!(!state6.init_hook);
        assert!(!state6.mixer);
        assert!(state6.started);
    }

    fn slot_table() -> Vec<RetailSlotRecord> {
        let mut table = vec![RetailSlotRecord::zero(); 32];
        for (i, record) in table.iter_mut().enumerate() {
            record.set_u32(0, i as u32);
        }
        table
    }

    #[test]
    fn sub_54ad30_updates_active_or_matching_group_records() {
        let mut table = slot_table();
        table[2].set_u32(0, 10);
        table[2].set_byte(12, 1);
        table[2].set_byte(55, 3);
        table[2].set_u32(42, 0x7F00_0000);
        table[2].set_u32(28, 0x1111);
        table[5].set_u32(0, 20);
        table[5].set_byte(12, 1);
        table[5].set_byte(55, 3);
        table[5].set_u32(42, 0x7F00_0000);
        table[5].set_u32(20, 99);
        table[3].set_byte(12, 2);
        table[3].set_byte(55, 3);
        table[4].set_u32(0, 0xFFFF_FFFF);
        table[4].set_byte(12, 1);
        table[4].set_byte(55, 3);
        let mut notes = Vec::new();
        assert_eq!(
            sub_54ad30(&mut table, Some(2), 0x1234, |i, v| notes.push((i, v))),
            0
        );
        assert_eq!(notes, vec![(2, 127), (5, 127)]);
        assert_eq!(table[2].u32_at(28), 0x1234_0000);
        assert_eq!(table[2].u32_at(20), 0);
        assert_eq!(table[5].u32_at(28), 0x1234_0000);
        assert_eq!(table[5].u32_at(20), 0);
        assert_eq!(table[3].u32_at(28), 0);
        assert_eq!(table[4].u32_at(28), 0);
        let mut notes2 = Vec::new();
        assert_eq!(
            sub_54ad30(&mut table, Some(2), 0x1234, |i, v| notes2.push((i, v))),
            0
        );
        assert!(notes2.is_empty());
        table[7].set_u32(0, 70);
        table[7].set_byte(12, 1);
        table[7].set_byte(55, 0);
        table[7].set_u32(42, 0x7F00_0000);
        table[7].set_u32(28, 0);
        let mut notes3 = Vec::new();
        assert_eq!(
            sub_54ad30(&mut table, Some(7), 0x55, |i, v| notes3.push((i, v))),
            0
        );
        assert_eq!(notes3, vec![(7, 127)]);
        assert_eq!(table[7].u32_at(28), 0x0055_0000);
        assert_eq!(table[7].u32_at(20), 0);
        assert_eq!(
            sub_54ad30(&mut table, None, 1, |_, _| panic!("no notify")),
            -8
        );
    }

    #[test]
    fn sub_54b0b0_sets_selector_byte_for_group_and_single_record() {
        let mut table = slot_table();
        table[1].set_byte(12, 1);
        table[1].set_byte(55, 0);
        table[1].set_byte(47, 5);
        table[1].set_u16(90, 7);
        table[1].set_u16(94, 0xFFFF);
        table[1].set_u16(98, 0xBEEF);
        let mut notes = Vec::new();
        assert_eq!(
            sub_54b0b0(&mut table, Some(1), 9, |name, i, w| {
                notes.push((name, i, w));
            }),
            0
        );
        assert_eq!(notes, vec![("567cfc", 1, 0), ("567da0", 1, 0xBEEF)]);
        assert_eq!(table[1].byte_at(47), 9);
        assert_eq!(table[1].u16_at(94), 0);
        notes.clear();
        assert_eq!(
            sub_54b0b0(&mut table, Some(1), 9, |name, i, w| {
                notes.push((name, i, w));
            }),
            0
        );
        assert!(notes.is_empty());
        table[1].set_u16(90, 0);
        table[1].set_byte(47, 5);
        assert_eq!(
            sub_54b0b0(&mut table, Some(1), 9, |name, i, w| {
                notes.push((name, i, w));
            }),
            0
        );
        assert!(notes.is_empty());
        let mut table = slot_table();
        table[0].set_byte(55, 3);
        table[0].set_byte(12, 1);
        table[0].set_byte(47, 1);
        table[0].set_u16(90, 1);
        table[0].set_u16(98, 0x11);
        table[2].set_byte(55, 3);
        table[2].set_byte(12, 1);
        table[2].set_byte(47, 2);
        table[2].set_u16(90, 2);
        table[2].set_u16(98, 0x22);
        table[3].set_byte(55, 3);
        table[3].set_byte(12, 2);
        table[3].set_byte(47, 3);
        table[3].set_u16(90, 1);
        table[4].set_byte(55, 3);
        table[4].set_byte(12, 1);
        table[4].set_byte(47, 9);
        table[4].set_u16(90, 1);
        let mut notes = Vec::new();
        assert_eq!(
            sub_54b0b0(&mut table, Some(0), 9, |name, i, w| {
                notes.push((name, i, w));
            }),
            0
        );
        assert_eq!(
            notes,
            vec![
                ("567cfc", 0, 0),
                ("567da0", 0, 0x11),
                ("567cfc", 2, 0),
                ("567da0", 2, 0x22)
            ]
        );
        assert_eq!(table[0].byte_at(47), 9);
        assert_eq!(table[2].byte_at(47), 9);
        assert_eq!(table[3].byte_at(47), 3);
        assert_eq!(table[4].byte_at(47), 9);
        assert_eq!(table[0].u16_at(94), 0);
        assert_eq!(sub_54b0b0(&mut table, None, 9, |_, _, _| panic!()), -8);
    }

    #[test]
    fn sub_54b1d0_logs_gate_active_group_and_negative_lookup() {
        let mut table = slot_table();
        table[0].set_byte(55, 3);
        table[0].set_byte(12, 1);
        table[1].set_byte(55, 3);
        table[1].set_byte(12, 1);
        table[2].set_byte(55, 3);
        table[2].set_byte(12, 2);
        table[3].set_byte(55, 4);
        table[3].set_byte(12, 1);
        let mut log = Vec::new();
        assert_eq!(
            sub_54b1d0(&mut table, true, Some(1), |s, v| log.push((s, v))),
            0
        );
        assert_eq!(
            log,
            vec![
                ("54b904", None),
                ("567e60", Some(0)),
                ("567e60", Some(1)),
                ("54b91c", Some(32))
            ]
        );
        log.clear();
        table[1].set_byte(55, 0);
        assert_eq!(
            sub_54b1d0(&mut table, true, Some(1), |s, v| log.push((s, v))),
            0
        );
        assert_eq!(
            log,
            vec![("54b904", None), ("567e60", None), ("54b91c", None)]
        );
        log.clear();
        assert_eq!(
            sub_54b1d0(&mut table, true, None, |s, v| log.push((s, v))),
            -8
        );
        assert_eq!(log, vec![("54b904", None), ("54b91c", None)]);
        log.clear();
        assert_eq!(
            sub_54b1d0(&mut table, false, Some(1), |s, v| log.push((s, v))),
            -10
        );
        assert!(log.is_empty());
    }

    #[test]
    fn sub_54cc50_builds_header_palette_and_dispatch() {
        let colors = Retail54cc50Colors {
            dword_5c4478: 0x10FF,
            dword_5c447c: 0x0100,
            dword_5c4480: 0x0020,
            dword_5c4484: 0x0300,
            dword_5c4488: 0x0200,
            byte_5c448c: 8,
        };
        let header = sub_54cc50_header(&colors);
        assert_eq!(
            header,
            [
                0x00, 0x01, 0x01, 0, 0, 0x00, 0x01, 0x18, 0x00, 0x01, 0xFF, 0x0E, 0x00, 0x02, 0xE0,
                0x01, 0x08, 0x20
            ]
        );
        let mut source = [0u8; 768];
        for (i, byte) in source.iter_mut().enumerate() {
            *byte = (i * 7 + 3) as u8;
        }
        let palette = sub_54cc50_palette(&source);
        for i in 0..256 {
            assert_eq!(palette[i * 3], source[i * 3 + 2]);
            assert_eq!(palette[i * 3 + 1], source[i * 3 + 1]);
            assert_eq!(palette[i * 3 + 2], source[i * 3]);
        }
        let mut fill_args = None;
        let mut palette_calls = 0;
        let (out, ret) = sub_54cc50(
            &colors,
            || {
                palette_calls += 1;
                source
            },
            |x0, x0b, w, h| {
                fill_args = Some((x0, x0b, w, h));
                0x55
            },
            || 0x99,
        );
        assert_eq!(palette_calls, 1);
        assert_eq!(ret, 0x55);
        assert_eq!(
            fill_args,
            Some((0x0100, 0x0020, 0x0200 - 0x0020, 0x0300 - 0x0100))
        );
        assert_eq!(out.len(), 18 + 768);
        assert_eq!(&out[..18], &header);
        assert_eq!(&out[18..], &palette);
        let colors16 = Retail54cc50Colors {
            byte_5c448c: 16,
            ..Retail54cc50Colors::default()
        };
        let header16 = sub_54cc50_header(&colors16);
        assert_eq!(&header16[..8], &[0, 0, 2, 0, 0, 0, 0, 0]);
        assert_eq!(&header16[8..], &[0, 0, 0, 0, 0, 0, 0, 0, 16, 32]);
        let mut fill_calls = 0;
        let (out, ret) = sub_54cc50(
            &colors16,
            || panic!("no palette"),
            |_, _, _, _| {
                fill_calls += 1;
                0x11
            },
            || 0x99,
        );
        assert_eq!(ret, 0x99);
        assert_eq!(fill_calls, 1);
        assert_eq!(out.len(), 18);
        assert_eq!(&out[..], &header16);
        let colors15 = Retail54cc50Colors {
            byte_5c448c: 15,
            ..Retail54cc50Colors::default()
        };
        assert_eq!(sub_54cc50_header(&colors15)[16], 16);
    }

    #[test]
    fn sub_54d7c0_handles_probe_and_check_outcomes() {
        let mut outputs = [7, 8, 9];
        let mut log = Vec::new();
        assert_eq!(sub_54d7c0(false, false, &mut outputs, |s| log.push(s)), 0);
        assert_eq!(outputs, [0, 0, 0]);
        assert_eq!(log, vec!["566f90"]);
        let mut outputs = [7, 8, 9];
        log.clear();
        assert_eq!(sub_54d7c0(true, true, &mut outputs, |s| log.push(s)), 1);
        assert_eq!(outputs, [7, 8, 0]);
        assert_eq!(log, vec!["566f90", "567300"]);
        let mut outputs = [7, 8, 9];
        log.clear();
        assert_eq!(sub_54d7c0(true, false, &mut outputs, |s| log.push(s)), 0);
        assert_eq!(outputs, [0, 0, 0]);
        assert_eq!(log, vec!["566f90", "567300", "567900"]);
    }

    #[test]
    fn sub_54db30_updates_deletes_and_inserts_sorted_rows() {
        let mut state = Retail54db30State::default();
        let mut table = Vec::new();
        let mut log = Vec::new();
        assert_eq!(
            sub_54db30(&mut state, &mut table, 30, 1, |s, n| {
                log.push(format!("{s}:{n}"))
            }),
            1
        );
        assert_eq!(table, vec![(30, 1)]);
        assert_eq!(log, vec!["555490:0", "enter:0", "sort:1", "leave:0"]);
        log.clear();
        assert_eq!(
            sub_54db30(&mut state, &mut table, 10, 2, |s, n| {
                log.push(format!("{s}:{n}"))
            }),
            1
        );
        assert_eq!(table, vec![(10, 2), (30, 1)]);
        assert_eq!(log, vec!["enter:0", "sort:2", "leave:0"]);
        log.clear();
        assert_eq!(
            sub_54db30(&mut state, &mut table, 30, 9, |s, n| {
                log.push(format!("{s}:{n}"))
            }),
            1
        );
        assert_eq!(table, vec![(10, 2), (30, 9)]);
        assert_eq!(log, vec!["enter:0", "leave:0"]);
        log.clear();
        assert_eq!(
            sub_54db30(&mut state, &mut table, 10, 0, |s, n| {
                log.push(format!("{s}:{n}"))
            }),
            1
        );
        assert_eq!(table, vec![(30, 9)]);
        assert_eq!(log, vec!["enter:0", "sort:2", "leave:0"]);
        log.clear();
        assert_eq!(
            sub_54db30(&mut state, &mut table, 5, 0, |s, n| {
                log.push(format!("{s}:{n}"))
            }),
            0
        );
        assert_eq!(table, vec![(30, 9)]);
        assert_eq!(log, vec!["enter:0", "leave:0"]);
        for k in 100u32..227 {
            sub_54db30(&mut state, &mut table, k, k, |_, _| {});
        }
        assert_eq!(table.len(), 128);
        assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let before = table.clone();
        assert_eq!(sub_54db30(&mut state, &mut table, 9999, 1, |_, _| {}), 0);
        assert_eq!(table, before);
        assert_eq!(sub_54db30(&mut state, &mut table, 100, 777, |_, _| {}), 1);
        assert!(table.contains(&(100, 777)));
    }

    #[test]
    fn sub_54dcc0_calls_stop_unregister_and_exit() {
        let log = RefCell::new(Vec::new());
        let r = sub_54dcc0(
            7,
            8,
            |a, b| log.borrow_mut().push(format!("stop:{a}:{b}")),
            |u| log.borrow_mut().push(format!("unreg:{u:X}")),
            || {
                log.borrow_mut().push("exit".to_owned());
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(*log.borrow(), vec!["stop:7:8", "unreg:54DCC0", "exit"]);
    }

    #[test]
    fn sub_54de70_scans_ring_stops_on_nonzero_and_uses_fallback() {
        let mut ring = [0u32; 32];
        ring[0] = 0x0001_2A00;
        let mut cursor = 0usize;
        let mut log = Vec::new();
        let r = sub_54de70(&ring, &mut cursor, 1, || 0, |s| log.push(s));
        assert_eq!(r, 0x002A_0001);
        assert_eq!(cursor, 0);
        assert_eq!(log, vec!["enter", "leave"]);
        let mut ring = [0u32; 32];
        ring[0] = 0x0000_0100;
        let mut cursor = 0usize;
        let r = sub_54de70(&ring, &mut cursor, 2, || 0x0002_0000, |_| {});
        assert_eq!(r, 0x0003_0000);
        assert_eq!(cursor, 0);
        let mut ring = [0u32; 32];
        ring[0] = 0;
        ring[1] = 0x0003_0000;
        let mut cursor = 0usize;
        let r = sub_54de70(&ring, &mut cursor, 2, || 0, |_| {});
        assert_eq!(r, 3);
        assert_eq!(cursor, 1);
        let mut ring = [0u32; 32];
        ring[18] = 0x8800_0000;
        let mut cursor = 18usize;
        let r = sub_54de70(&ring, &mut cursor, 19, || 0, |_| {});
        assert_eq!(r, 0x8800);
        assert_eq!(cursor, 18);
        let mut cursor = 5usize;
        let r = sub_54de70(&ring, &mut cursor, 5, || panic!("not called"), |_| {});
        assert_eq!(r, 0);
        assert_eq!(cursor, 5);
    }

    #[test]
    fn sub_54e220_tracks_dialog_activation_hook_and_resume() {
        let mut state = Retail54e220State {
            hook_requested: true,
            ..Retail54e220State::default()
        };
        let mut out = 0;
        let mut log = Vec::new();
        assert_eq!(
            sub_54e220(
                &mut state,
                true,
                true,
                0x0001_0000,
                true,
                &mut out,
                || 0x55,
                |s| log.push(s)
            ),
            1
        );
        assert_eq!(out, 0x55);
        assert_eq!(log, vec!["show_cursor", "547c8c"]);
        assert!(!state.active);
        log.clear();
        assert_eq!(
            sub_54e220(
                &mut state,
                true,
                true,
                5,
                true,
                &mut out,
                || 0x66,
                |s| log.push(s)
            ),
            1
        );
        assert_eq!(out, 0x66);
        assert_eq!(log, vec!["set_hook", "resume"]);
        assert!(state.active);
        assert!(state.hook_installed);
        log.clear();
        assert_eq!(
            sub_54e220(
                &mut state,
                true,
                true,
                0x0002_0000,
                true,
                &mut out,
                || 0x77,
                |s| log.push(s)
            ),
            1
        );
        assert_eq!(out, 0x77);
        assert_eq!(log, vec!["resume", "unhook", "show_cursor", "547c8c"]);
        assert!(!state.active);
        assert!(!state.hook_installed);
        let mut untouched = 0x99;
        let mut log2 = Vec::new();
        assert_eq!(
            sub_54e220(
                &mut state,
                false,
                true,
                5,
                true,
                &mut untouched,
                || 0x11,
                |s| log2.push(s)
            ),
            1
        );
        assert_eq!(untouched, 0x99);
        assert!(log2.is_empty());
        assert_eq!(
            sub_54e220(
                &mut state,
                true,
                false,
                5,
                true,
                &mut untouched,
                || 0x11,
                |s| log2.push(s)
            ),
            1
        );
        assert_eq!(untouched, 0x99);
        assert!(log2.is_empty());
    }

    #[test]
    fn sub_54e490_stores_client_origin_only_when_active() {
        let mut position = Retail54e490Position { left: -1, top: -1 };
        let mut log = Vec::new();
        assert_eq!(
            sub_54e490(
                true,
                true,
                false,
                (10, 20, 300, 400),
                true,
                &mut position,
                |s| log.push(s)
            ),
            0
        );
        assert_eq!(position, Retail54e490Position { left: 10, top: 20 });
        assert_eq!(log, vec!["get_client_rect", "client_to_screen", "5c5974"]);
        log.clear();
        assert_eq!(
            sub_54e490(true, true, false, (1, 2, 3, 4), false, &mut position, |s| {
                log.push(s)
            }),
            0
        );
        assert_eq!(position, Retail54e490Position { left: 1, top: 2 });
        assert_eq!(log, vec!["get_client_rect", "client_to_screen"]);
        log.clear();
        assert_eq!(
            sub_54e490(true, true, true, (9, 9, 9, 9), true, &mut position, |s| log
                .push(s)),
            0
        );
        assert_eq!(position, Retail54e490Position { left: 1, top: 2 });
        assert!(log.is_empty());
        assert_eq!(
            sub_54e490(false, true, false, (9, 9, 9, 9), true, &mut position, |s| {
                log.push(s)
            }),
            0
        );
        assert_eq!(
            sub_54e490(true, false, false, (9, 9, 9, 9), true, &mut position, |s| {
                log.push(s)
            }),
            0
        );
        assert!(log.is_empty());
    }

    #[test]
    fn sub_54e510_clamps_repeat_count_and_unpacks_wparam() {
        let mut calls = Vec::new();
        assert_eq!(
            sub_54e510(true, true, 0xCAFE, 0x0107_0064, 32, |a, b, f| calls
                .push((a, b, f))),
            1
        );
        assert_eq!(calls.len(), 32);
        assert!(calls.iter().all(|&c| c == (0xCAFE, 7, true)));
        calls.clear();
        assert_eq!(
            sub_54e510(true, true, 1, 1, 32, |a, b, f| calls.push((a, b, f))),
            1
        );
        assert_eq!(calls, vec![(1, 0, false)]);
        calls.clear();
        assert_eq!(
            sub_54e510(true, true, 1, 0x0007_0064, 32, |a, b, f| calls
                .push((a, b, f))),
            1
        );
        assert_eq!(calls.len(), 32);
        assert!(calls.iter().all(|&c| c == (1, 7, false)));
        calls.clear();
        assert_eq!(
            sub_54e510(false, true, 0, 0x0107_0064, 32, |a, b, f| calls
                .push((a, b, f))),
            1
        );
        assert!(calls.is_empty());
        assert_eq!(
            sub_54e510(true, false, 0, 0x0107_0064, 32, |a, b, f| calls
                .push((a, b, f))),
            1
        );
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_54e780_paints_and_optionally_calls_callback() {
        let mut log = Vec::new();
        assert_eq!(sub_54e780(true, true, true, |s| log.push(s)), (1, 1));
        assert_eq!(
            log,
            vec![
                "set_foreground",
                "enter_cs",
                "begin_paint",
                "end_paint",
                "leave_cs"
            ]
        );
        log.clear();
        assert_eq!(sub_54e780(true, false, true, |s| log.push(s)), (1, 1));
        assert_eq!(
            log,
            vec!["enter_cs", "begin_paint", "end_paint", "leave_cs", "5c5974"]
        );
        log.clear();
        assert_eq!(sub_54e780(true, false, false, |s| log.push(s)), (1, 1));
        assert_eq!(log.len(), 4);
        log.clear();
        assert_eq!(sub_54e780(false, false, true, |s| log.push(s)), (1, 0));
        assert!(log.is_empty());
    }

    #[test]
    fn sub_54e890_returns_scratch_only_when_handler_handles() {
        assert_eq!(
            sub_54e890(
                Some(|scratch: &mut i32| {
                    *scratch = 0x1234;
                    1
                }),
                0x55
            ),
            0x1234
        );
        assert_eq!(
            sub_54e890(
                Some(|scratch: &mut i32| {
                    *scratch = 0x1234;
                    0
                }),
                0x55
            ),
            0x55
        );
        assert_eq!(
            sub_54e890(
                Some(|scratch: &mut i32| {
                    let before = *scratch;
                    *scratch = before + 8;
                    1
                }),
                0x55
            ),
            8
        );
        assert_eq!(sub_54e890(None::<fn(&mut i32) -> i32>, 0x55), 0x55);
    }

    #[test]
    fn sub_54f6f0_builds_twenty_byte_mode_record_with_flags() {
        let source = Retail54f6f0Source {
            f4: 0xE1,
            f5: 0x10,
            f6: 4,
            f8: 0x5566_7788,
            f12: 0x1122_3344,
            f20: 3,
            f24: 0xA1B2_C3D4,
            f84: 0x1234_5678,
            f88: 1,
            f92: 2,
            f96: 3,
            f106: 0x20,
        };
        let mut target = Retail54f6f0Target::default();
        let mut table = vec![[0u8; 20]; 2];
        let mut sum_called = false;
        let mode = sub_54f6f0(
            &mut table,
            0,
            false,
            &source,
            0xAABB_CCDD,
            &mut target,
            |a, b, c| {
                sum_called = true;
                (a + b + c) as u8
            },
        );
        assert_eq!(mode, 0x78);
        assert!(!sum_called);
        let record = &table[0];
        assert_eq!(
            u32::from_le_bytes([record[0], record[1], record[2], record[3]]),
            0x1122_3344
        );
        assert_eq!(
            u32::from_le_bytes([record[4], record[5], record[6], record[7]]),
            0x5566_7788
        );
        assert_eq!(
            u32::from_le_bytes([record[8], record[9], record[10], record[11]]),
            0xA1B2_C3D4
        );
        assert_eq!(
            u32::from_le_bytes([record[12], record[13], record[14], record[15]]),
            0xAABB_CCDF
        );
        assert_eq!(u16::from_le_bytes([record[16], record[17]]), 4);
        assert_eq!((record[18], record[19]), (0x78, 0x78));
        assert_eq!(target, Retail54f6f0Target::default());
        let source2 = Retail54f6f0Source {
            f4: 0,
            f5: 0,
            f6: 0,
            f8: 0x0102_0304,
            f12: 0x0506_0708,
            f20: 0,
            f24: 0,
            f84: 0x22,
            f88: 0x10,
            f92: 0x20,
            f96: 0x30,
            f106: 0,
        };
        let mut target2 = Retail54f6f0Target {
            f1121: true,
            f1124: false,
            ..Retail54f6f0Target::default()
        };
        let mut table2 = vec![[0xFFu8; 20]; 2];
        let mut sum_seen = Vec::new();
        let mode2 = sub_54f6f0(
            &mut table2,
            1,
            true,
            &source2,
            0x0BAD_F01D,
            &mut target2,
            |a, b, c| {
                sum_seen.push((a, b, c));
                (a as u16 + b as u16 + c as u16) as u8
            },
        );
        assert_eq!(sum_seen, vec![(0x10, 0x20, 0x30)]);
        assert_eq!(mode2, 0x60);
        assert_eq!(target2.f20, 0x0506_0708);
        assert_eq!(target2.f24, 0x0102_0304);
        assert_eq!(target2.f28, 0x22);
        assert_eq!(target2.f1120, 0x60);
        let record = &table2[1];
        assert_eq!((record[18], record[19]), (0x22, 0x60));
        assert_eq!(
            u32::from_le_bytes([record[12], record[13], record[14], record[15]]),
            0x0BAD_F00D
        );
        target2.f1124 = true;
        let _ = sub_54f6f0(
            &mut table2,
            1,
            true,
            &source2,
            0x0BAD_F00D,
            &mut target2,
            |a, b, c| (a + b + c) as u8,
        );
        assert_eq!(
            u32::from_le_bytes([table2[1][12], table2[1][13], table2[1][14], table2[1][15]]),
            0x0BAD_F01D
        );
        let source3 = Retail54f6f0Source {
            f5: 0x10,
            f84: 16,
            ..source2
        };
        let mut table3 = vec![[0u8; 20]; 1];
        let mut target3 = Retail54f6f0Target::default();
        let mode3 = sub_54f6f0(
            &mut table3,
            0,
            false,
            &source3,
            0,
            &mut target3,
            |a, b, c| (a + b + c) as u8,
        );
        assert_eq!(mode3, 0x60);
        assert_eq!((table3[0][18], table3[0][19]), (16, 0x60));
        let mut table4 = vec![[0u8; 20]; 1];
        let mut target4 = Retail54f6f0Target::default();
        let mode4 = sub_54f6f0(
            &mut table4,
            -1,
            true,
            &source2,
            0,
            &mut target4,
            |a, b, c| (a + b + c) as u8,
        );
        assert_eq!(mode4, 0x60);
        assert_eq!(table4[0], [0u8; 20]);
        assert_eq!(target4.f20, 0);
        assert_eq!(target4.f28, 0x22);
        assert_eq!(target4.f1120, 0x60);
    }

    #[test]
    fn sub_54fb40_reports_query_fields_and_enumeration() {
        let mut state = Retail54fb40State::default();
        assert_eq!(
            sub_54fb40(
                &mut state,
                false,
                true,
                8,
                0x640,
                0x480,
                None::<fn() -> (i32, i32)>
            ),
            (false, None, None, None, None)
        );
        assert_eq!(
            sub_54fb40(
                &mut state,
                true,
                false,
                8,
                0x640,
                0x480,
                None::<fn() -> (i32, i32)>
            ),
            (false, None, None, None, None)
        );
        state.count = 5;
        state.last = 0x77;
        assert_eq!(
            sub_54fb40(
                &mut state,
                true,
                true,
                8,
                0x640,
                0x480,
                None::<fn() -> (i32, i32)>
            ),
            (true, Some(0x640), Some(true), Some(0x480), None)
        );
        assert_eq!(
            sub_54fb40(
                &mut state,
                true,
                true,
                0,
                0x640,
                0x480,
                Some(|| (2, 0x1234))
            ),
            (true, Some(0x640), Some(false), Some(0x480), Some(0x1234))
        );
        assert_eq!((state.count, state.last), (2, 0x1234));
        assert_eq!(
            sub_54fb40(&mut state, true, true, 0, 0, 0, Some(|| (0, 0))),
            (false, Some(0), Some(false), Some(0), Some(0))
        );
    }

    #[test]
    fn sub_54fe30_releases_resources_in_order_and_clears_fields() {
        let mut state = Retail54fe30State {
            f274: 0x11,
            f275: 0x22,
            f276: 0x33,
            f277: 0x44,
        };
        let log = RefCell::new(Vec::new());
        let r = sub_54fe30(
            &mut state,
            0x100,
            |a, b| log.borrow_mut().push(format!("rel:{a:X}:{b:X}")),
            |id| log.borrow_mut().push(format!("free:{id}")),
            |v| log.borrow_mut().push(format!("551040:{v:X}")),
        );
        assert_eq!(r, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                "rel:100:11",
                "free:277",
                "free:276",
                "551040:22",
                "551040:11"
            ]
        );
        assert_eq!(state, Retail54fe30State::default());
        let mut state2 = Retail54fe30State::default();
        let calls = Cell::new(0);
        let r = sub_54fe30(
            &mut state2,
            0x100,
            |_, _| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
        );
        assert_eq!(r, 1);
        assert_eq!(calls.get(), 0);
        let mut state3 = Retail54fe30State {
            f274: 0,
            f275: 5,
            f276: 7,
            f277: 0,
        };
        let log3 = RefCell::new(Vec::new());
        let r = sub_54fe30(
            &mut state3,
            0x100,
            |_, _| log3.borrow_mut().push("rel"),
            |id| {
                log3.borrow_mut()
                    .push(if id == 276 { "free276" } else { "free277" })
            },
            |v| {
                log3.borrow_mut()
                    .push(if v == 5 { "551040:5" } else { "other" })
            },
        );
        assert_eq!(r, 1);
        assert_eq!(*log3.borrow(), vec!["free276", "551040:5"]);
        assert_eq!(state3, Retail54fe30State::default());
    }

    #[test]
    fn sub_506100_steps_up_and_down_then_clamps() {
        let mut state = Retail506100State {
            word_5be930: -175,
            w12: 100,
            w106: 140,
            dword_8288c0: 1,
        };
        assert_eq!(sub_506100(&mut state, true, 1, true), 120);
        assert_eq!((state.w12, state.dword_8288c0), (120, 1));
        assert_eq!(sub_506100(&mut state, true, 1, true), 140);
        assert_eq!((state.w12, state.dword_8288c0), (140, 0));
        let mut state2 = Retail506100State {
            word_5be930: -175,
            w12: 135,
            w106: 140,
            dword_8288c0: 1,
        };
        assert_eq!(sub_506100(&mut state2, true, 1, true), 140);
        assert_eq!((state2.w12, state2.dword_8288c0), (140, 0));
        let mut state3 = Retail506100State {
            word_5be930: -175,
            w12: -160,
            w106: 140,
            dword_8288c0: 1,
        };
        assert_eq!(sub_506100(&mut state3, true, 1, false), -175);
        assert_eq!((state3.w12, state3.dword_8288c0), (-175, 0));
        let mut state4 = Retail506100State {
            word_5be930: -175,
            w12: 50,
            w106: 100,
            dword_8288c0: 9,
        };
        assert_eq!(sub_506100(&mut state4, false, 1, true), 50);
        assert_eq!((state4.w12, state4.dword_8288c0), (50, 9));
        assert_eq!(sub_506100(&mut state4, true, 2, true), 50);
        assert_eq!((state4.w12, state4.dword_8288c0), (50, 9));
        let mut state5 = Retail506100State {
            word_5be930: -175,
            w12: 140,
            w106: 140,
            dword_8288c0: 7,
        };
        assert_eq!(sub_506100(&mut state5, true, 1, true), 140);
        assert_eq!(state5.dword_8288c0, 0);
        assert_eq!(state5.word_5be930, -175);
    }
}
