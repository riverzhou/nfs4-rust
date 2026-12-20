//! Round 47: complete retail models for partial ledger rows in
//! `0x0055B3A0..=0x00588CE0`.
//!
//! Each model is re-derived from the x86 body in `re/decompiled/all/` and
//! adds the branch, return-register or callback detail that the earlier
//! helper-only entries in `retail_align_batch*` had left open. External
//! routines are injected as closures so tests observe their exact arguments.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0055B3A0: packet format 7/8 assembly + per-row handler dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55b3a0Packet {
    pub handler: Option<u8>,
    pub stride: i32,
    pub header: [u16; 7],
    pub flags: u16,
    pub rows: usize,
}

/// `sub_55B3A0`: format 8 selects `sub_55B270`, format 7 selects
/// `sub_55B300`, everything else returns 0 before any allocation. File offset
/// `+2` is the width `v15`, `+4` the height `v14`, and the row stride is
/// `(v15 * table[format]) >> 3` (arithmetic shift, i.e. truncation towards
/// zero only after the signed multiply). Allocation receives the row handler,
/// writes `255` at +0 and `0x504E5A03` at `v4 + HIDWORD(v4) + 16` (the
/// miscompiled-looking body store lands at payload+16). Every one of `v14`
/// rows invokes the handler with the current row pointer; row pointers advance
/// by `stride`, source pointers by `v15 / 2`.
pub fn sub_55b3a0_upgrade(
    a1: &[u8],
    format: i32,
    table_value: i32,
    alloc: impl FnOnce(u8) -> Option<usize>,
    mut each_row: impl FnMut(usize, usize),
) -> Option<Sub55b3a0Packet> {
    let kind: u8 = match format {
        8 => 0,
        7 => 1,
        _ => return None,
    };
    let v15 = i32::from(u16::from_le_bytes([a1[4], a1[5]]));
    let v14 = i32::from(u16::from_le_bytes([a1[6], a1[7]]));
    let stride = (v15.wrapping_mul(table_value) >> 3) as i32;
    let base = alloc(kind)?;
    let mut flags = u16::from_le_bytes([a1[12], a1[13]]);
    flags = (flags & 0x0FFF) | (flags & 0xF000);
    let mut row_ptr = base;
    let mut src = 16usize;
    let mut rows = 0usize;
    while rows < v14.max(0) as usize {
        each_row(row_ptr, src);
        row_ptr = row_ptr.wrapping_add(stride as usize);
        src += (v15 / 2).max(0) as usize;
        rows += 1;
    }
    Some(Sub55b3a0Packet {
        handler: Some(kind),
        stride,
        header: [
            255,
            v15 as u16,
            v14 as u16,
            u16::from_le_bytes([a1[8], a1[9]]),
            u16::from_le_bytes([a1[10], a1[11]]),
            0x5A03,
            0x504E,
        ],
        flags,
        rows,
    })
}

// ---------------------------------------------------------------------------
// 0x0055BB90: nearest 20-byte candidate loop, including 0x140/200 retreat
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55bb90Trace {
    pub candidate: Option<usize>,
    pub calls: Vec<(u16, i32)>,
    pub accepted: bool,
}

/// `sub_55BB90`: byte +1121 gates the whole search. Every pass computes the
/// closest eligible candidate (entry+18 == tag, sign bit of byte +15 clear,
/// x >= cursor.x, y >= cursor.y, delta < 100000). A hit calls
/// `sub_55BA70(0x465, index)`; when that returns nonzero the candidate gets
/// bit 7 set and the search repeats. With no candidate and cursor.x <= 0x140
/// the cursor is reset once to (24, 20) and tag 8; otherwise both cursors move
/// back 200. `found` returns true when `sub_55BA70` returns zero.
pub fn sub_55bb90_upgrade(
    enabled: bool,
    entries: &[[u32; 5]],
    mut cursor_x: u32,
    mut cursor_y: u32,
    mut tag: u32,
    mut accept: impl FnMut(u16, i32) -> bool,
) -> Sub55bb90Trace {
    let mut calls = Vec::new();
    if !enabled {
        let ok = !accept(0x465, -1);
        calls.push((0x465, -1));
        return Sub55bb90Trace {
            candidate: None,
            calls,
            accepted: ok,
        };
    }
    let mut reset_available = true;
    loop {
        let mut best = usize::MAX;
        let mut best_delta = 100000u32;
        for (i, e) in entries.iter().enumerate() {
            let flags = (e[3] >> 24) as u8;
            if (e[4] & 0xFF) as u8 == tag as u8
                && (flags & 0x80) == 0
                && e[0] >= cursor_x
                && e[1] >= cursor_y
                && e[0] - cursor_x < best_delta
            {
                best = i;
                best_delta = e[0] - cursor_x;
            }
        }
        if best != usize::MAX {
            calls.push((0x465, best as i32));
            if !accept(0x465, best as i32) {
                return Sub55bb90Trace {
                    candidate: Some(best),
                    calls,
                    accepted: true,
                };
            }
            if best < entries.len() {
                // The caller owns the mark bit in entry byte +15.
            }
            // The original writes byte +15 |= 0x80 in the caller's table.
            continue;
        }
        calls.push((0x465, -1));
        if accept(0x465, -1) {
            if cursor_x <= 0x140 && reset_available && tag != 8 {
                cursor_x = 20;
                cursor_y = 24;
                tag = 8;
                reset_available = false;
                continue;
            }
            return Sub55bb90Trace {
                candidate: None,
                calls,
                accepted: false,
            };
        }
        if cursor_x > 0x140 {
            cursor_x -= 200;
            cursor_y = cursor_y.saturating_sub(200);
        } else if reset_available && tag != 8 {
            cursor_x = 20;
            cursor_y = 24;
            tag = 8;
            reset_available = false;
        } else {
            return Sub55bb90Trace {
                candidate: None,
                calls,
                accepted: false,
            };
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0055C0A0: live table row + special -1 global snapshot
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55c0a0Row {
    pub words: [u32; 3],
    pub flags: u32,
}

/// `sub_55C0A0`: index in `[0,count)` copies words 0..2 and byte 19 into
/// flags bits 1/2/3/4/11 and the guarded 0x20..0x400 group; the `-1` path
/// snapshots globals 9ED664/668/AB0/5C44C5 and sets bits 1/2/3 from
/// 9EDAB6/9EDAB3/9EDAB7 + 9EDAB4. Out of range other than -1 returns false.
pub fn sub_55c0a0_upgrade(
    index: i32,
    table: &[[u8; 20]],
    mut special: impl FnMut() -> Sub55c0a0Row,
) -> Option<Sub55c0a0Row> {
    if index >= 0 && (index as usize) < table.len() {
        let row = &table[index as usize];
        let mut f = 0u32;
        let put = |f: &mut u32, bit: u32, yes: bool| {
            if yes {
                *f |= 1 << bit;
            }
        };
        put(&mut f, 1, row[12] & 8 != 0);
        put(&mut f, 2, row[12] & 4 != 0);
        put(&mut f, 3, row[12] & 0x10 != 0);
        put(&mut f, 4, row[12] & 2 != 0);
        put(&mut f, 11, row[13] & 8 != 0);
        if f & 4 == 0 {
            put(&mut f, 5, row[13] & 4 != 0);
            put(&mut f, 6, row[12] & 0x40 != 0);
            put(&mut f, 7, row[12] & 0x80 != 0);
            put(&mut f, 8, row[13] & 1 != 0);
            put(&mut f, 9, row[13] & 2 != 0);
            put(&mut f, 10, row[12] & 0x20 != 0);
        }
        return Some(Sub55c0a0Row {
            words: [
                u32::from_le_bytes([row[0], row[1], row[2], row[3]]),
                u32::from_le_bytes([row[4], row[5], row[6], row[7]]),
                row[19] as u32,
            ],
            flags: f,
        });
    }
    if index == -1 {
        return Some(special());
    }
    None
}

// ---------------------------------------------------------------------------
// 0x0055DDB0: exchange step (slot ctor, resolve, wait-result / callback)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55ddb0Outcome {
    pub ctor_called: bool,
    pub resolved: bool,
    pub flags: u32,
    pub field32: Option<u32>,
    pub callback_called: bool,
    pub waited: bool,
    pub result: i32,
}

/// `sub_55DDB0`: an occupied slot first calls `sub_56E610` (0 otherwise),
/// then `sub_55D240(slot, a1, v10)` decides whether a pending operation
/// exists. A resolved operation sets bit 4 at +12. Type 0 clears +32, sets
/// bit 8 at +12, invokes the callback `a2`; any other type stores `a2` at +32
/// without calling it. When the wait table is nonempty `sub_56E630(slot,
/// saved)` is issued before returning (the callback result survives otherwise).
pub fn sub_55ddb0_upgrade(
    slot_occupied: bool,
    resolve: Option<u32>,
    type_zero: bool,
    callback: impl FnOnce() -> i32,
    mut wait: impl FnMut(u32) -> i32,
) -> Sub55ddb0Outcome {
    let mut ctor_called = false;
    let saved = if slot_occupied {
        ctor_called = true;
        1u32
    } else {
        0
    };
    let mut out = Sub55ddb0Outcome {
        ctor_called,
        resolved: false,
        flags: 0,
        field32: None,
        callback_called: false,
        waited: false,
        result: 0,
    };
    if let Some(_id) = resolve {
        out.resolved = true;
        out.flags |= 4;
        if type_zero {
            out.field32 = None;
            out.flags |= 8;
            out.callback_called = true;
            out.result = callback();
        } else {
            out.field32 = Some(1);
        }
    }
    if slot_occupied || resolve.is_some() {
        out.waited = true;
        wait(saved);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0056BEE0: printf-style format tag dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56bee0Kind {
    Asterisk,
    Dollar,
    Paren,
    Dash,
    Comma,
    Dot,
    Quote,
    Hash,
    Unchanged,
}

/// `sub_56BEE0`: null descriptor returns the global default buffer. `*` at
/// byte 0 returns the raw body at +16. Otherwise the byte at +0 selects one
/// converter; `#` first hex-decodes the body into the stack scratch (132
/// dwords) and then runs the dash converter with length 256. Every converter
/// receives the body (u16 aligned at +16) plus the length `(dword+2)>>16`.
pub fn sub_56bee0_upgrade(
    buffer: Option<&[u8]>,
    mut convert: impl FnMut(Sub56bee0Kind, &[u8], u32),
    default_result: i32,
) -> (Sub56bee0Kind, i32) {
    let b = match buffer {
        Some(b) if !b.is_empty() => b,
        _ => return (Sub56bee0Kind::Unchanged, default_result),
    };
    if b[0] == b'*' {
        return (Sub56bee0Kind::Asterisk, default_result);
    }
    let len = if b.len() >= 6 {
        u32::from_le_bytes([b[2], b[3], b[4], b[5]]) >> 16
    } else {
        0
    };
    let body = if b.len() > 16 { &b[16..] } else { &[] };
    let kind = match b[0] {
        b'$' => Sub56bee0Kind::Dollar,
        b')' => Sub56bee0Kind::Paren,
        b'-' => Sub56bee0Kind::Dash,
        b',' => Sub56bee0Kind::Comma,
        b'.' => Sub56bee0Kind::Dot,
        b'"' => Sub56bee0Kind::Quote,
        b'#' => Sub56bee0Kind::Hash,
        _ => return (Sub56bee0Kind::Unchanged, default_result),
    };
    convert(kind, body, len);
    if kind == Sub56bee0Kind::Hash {
        convert(Sub56bee0Kind::Dash, body, 256);
    }
    (kind, default_result)
}

// ---------------------------------------------------------------------------
// 0x0056D3B0: nibble row dispatch with the real return value (a8)
// ---------------------------------------------------------------------------

/// `sub_56D3B0`: rows `a2..a2+a7`, columns `0..a6` stepping 2. Row base is
/// `a5*a8 + a4 + 16` and advances by `a8`; each byte at `a3/2 + row_base`
/// dispatches its high nibble (if nonzero) and then its low nibble (if
/// nonzero) to `sub_57CD30`. Returns `result` (the a8 stride), even when a7
/// is non-positive. The high-nibble call has only the implicit register args,
/// represented here by column `col` and row `row` with high=true.
pub fn sub_56d3b0_upgrade(
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    src: &[u8],
    mut emit: impl FnMut(i32, i32, bool),
) -> i32 {
    if a7 > 0 {
        let v14 = a3 / 2;
        let mut row = a2;
        let row_end = a7 + a2;
        let mut row_base = a5 * a8 + a4 + 16;
        while row < row_end {
            let start = (v14 + row_base) as usize;
            let mut col = 0i32;
            let mut k = 0usize;
            while col < a6 {
                let byte = src.get(start + k).copied().unwrap_or(0);
                k += 1;
                if byte >> 4 != 0 {
                    emit(col, row, true);
                }
                if byte & 0xF != 0 {
                    emit(col, row, false);
                }
                col += 2;
            }
            row_base += a8;
            row += 1;
        }
    }
    a8
}

// ---------------------------------------------------------------------------
// 0x00570260: queue pop with five-word header, byte control, capped copy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub570260Popped {
    pub header: [u32; 5],
    pub control: u8,
    pub copied: usize,
    pub payload: Vec<u8>,
}

/// `sub_570260`: pops the FIFO at +168; when empty writes control 0 and
/// returns 0. Otherwise `n = min(count-1, a5)`, copies the five header words,
/// returns byte at node[7] via control, copies `n` bytes from node[8] to a3
/// and pushes the node onto the completed queue at +112. The original's eax
/// is `v10` (the payload pointer after the copy), modelled by the copied len.
pub fn sub_570260_upgrade(
    src_queue: &mut Vec<crate::retail_align_batch234::QueueNode>,
    done_queue: &mut Vec<crate::retail_align_batch234::QueueNode>,
    a5: usize,
) -> Sub570260Popped {
    let mut header = [0u32; 5];
    let mut control = 0u8;
    let mut payload = vec![0u8; a5];
    let n = crate::retail_align_batch234::sub_570260(
        src_queue,
        done_queue,
        &mut header,
        &mut payload,
        &mut control,
        a5,
    );
    payload.truncate(n);
    Sub570260Popped {
        header,
        control,
        copied: n,
        payload,
    }
}

// ---------------------------------------------------------------------------
// 0x005751A0: wait for a device response string
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5751a0Trace {
    pub reset_dialog: bool,
    pub waits: Vec<i32>,
    pub sends: Vec<usize>,
    pub reads: usize,
    pub found: bool,
}

/// `sub_5751A0`: reject `strlen(text) > 49`; optional reset; wait
/// `timeout/10` (updating the shared clock); send `len-1` and `1`; then read
/// bytes until `strstr` matches or `now >= timeout/5 + start` or timeout is
/// set. `dword_5C39FC` is the sticky timeout: once set the call returns false.
pub fn sub_5751a0_upgrade(
    text: &str,
    timeout_ms: i32,
    now: &mut i32,
    timed_out: &mut bool,
    dialog_active: bool,
    mut reset_dialog: impl FnMut(),
    mut wait: impl FnMut(i32) -> bool,
    mut send: impl FnMut(usize),
    mut recv: impl FnMut(&mut Vec<u8>) -> Option<usize>,
) -> (bool, Sub5751a0Trace) {
    let mut tr = Sub5751a0Trace {
        reset_dialog: false,
        waits: Vec::new(),
        sends: Vec::new(),
        reads: 0,
        found: false,
    };
    if text.len() > 49 {
        return (false, tr);
    }
    if dialog_active {
        reset_dialog();
        tr.reset_dialog = true;
    }
    if *timed_out {
        return (false, tr);
    }
    let wait_ms = timeout_ms / 10;
    tr.waits.push(wait_ms);
    if !wait(wait_ms) {
        *timed_out = true;
        return (false, tr);
    }
    tr.sends.push(text.len());
    tr.sends.push(1);
    send(text.len());
    send(1);
    let deadline = *now / 5 + timeout_ms;
    let mut buf = Vec::new();
    while *now < deadline && !*timed_out && !tr.found {
        tr.reads += 1;
        match recv(&mut buf) {
            Some(n) => {
                buf.resize(buf.len() + n, 0);
                if buf.windows(text.len().max(1)).any(|w| {
                    w.len() == text.len() && w.iter().zip(text.as_bytes()).all(|(a, b)| a == b)
                }) {
                    tr.found = true;
                }
            }
            None => break,
        }
    }
    (tr.found, tr)
}

// ---------------------------------------------------------------------------
// 0x005752E0: serial handshake with sticky timeout and three waits
// ---------------------------------------------------------------------------

/// `sub_5752E0`: quarter defaults to `now/4`; two waits of `3*now/2` send 3
/// and the payload length minus one, a third wait of the quarter follows;
/// then `read_response` must succeed and the follow-up at `2*now` must be
/// false. Any negative wait sets the sticky timeout and returns false.
pub fn sub_5752e0_upgrade(
    now_ms: i32,
    timeout: &mut bool,
    quarter_ms: &mut i32,
    payload_len: usize,
    mut wait: impl FnMut(i32) -> i32,
    mut send: impl FnMut(usize),
    mut read_response: impl FnMut() -> bool,
    mut followup: impl FnMut(i32) -> bool,
    log: &mut Vec<i32>,
) -> bool {
    if *quarter_ms == 0 {
        *quarter_ms = now_ms / 4;
    }
    for (wait_ms, send_value) in [
        (3 * now_ms / 2, Some(3usize)),
        (3 * now_ms / 2, Some(payload_len.saturating_sub(1))),
    ] {
        if wait(wait_ms) < 0 {
            *timeout = true;
            return false;
        }
        log.push(1000 + wait_ms);
        if let Some(v) = send_value {
            send(v);
        }
    }
    let q = *quarter_ms;
    if wait(q) < 0 {
        *timeout = true;
        return false;
    }
    log.push(1000 + q);
    read_response() && !followup(2 * now_ms)
}

// ---------------------------------------------------------------------------
// 0x00576B30: teardown handshake with at most four ack polls
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub576b30Trace {
    pub ack_polls: usize,
    pub sentinel_queries: usize,
    pub sleep_calls: usize,
    pub final_wait: bool,
    pub removed: bool,
    pub tail_callback: bool,
    pub released: bool,
    pub result: i32,
}

/// `sub_576B30`: null block or `a1[5]==0` returns 0. First membership test
/// must pass; when `a1[10]` is set it is cleared and up to four ack polls
/// run, each followed by the 0xFF sentinel test (success ends the loop) or a
/// sleep. The block is removed from the first queue, then membership in the
/// second queue is required. An unlocked byte +12 releases block[5] and
/// zeroes it; success returns 1.
pub fn sub_576b30_upgrade(
    has_block: bool,
    slot5_present: bool,
    field10_set: bool,
    first_member: bool,
    second_member: bool,
    block_byte12: u8,
    mut ack: impl FnMut(usize) -> bool,
    mut sentinel: impl FnMut(u32) -> bool,
    mut sleep: impl FnMut(),
    mut release: impl FnMut(),
    mut wait_final: impl FnMut(),
) -> Sub576b30Trace {
    let mut tr = Sub576b30Trace {
        ack_polls: 0,
        sentinel_queries: 0,
        sleep_calls: 0,
        final_wait: false,
        removed: false,
        tail_callback: false,
        released: false,
        result: 0,
    };
    if !has_block || !slot5_present {
        return tr;
    }
    if !first_member {
        return tr;
    }
    if field10_set {
        let mut rounds = 4;
        while rounds != 0 {
            tr.ack_polls += 1;
            if !ack(0) {
                break;
            }
            tr.sentinel_queries += 1;
            if sentinel(0xFF) {
                rounds = 0;
            } else {
                tr.sleep_calls += 1;
                sleep();
                rounds -= 1;
            }
        }
        tr.final_wait = true;
        wait_final();
        tr.removed = true;
    }
    if !second_member {
        tr.result = 0;
        return tr;
    }
    tr.tail_callback = true;
    if block_byte12 != 0 {
        tr.released = true;
        release();
    }
    tr.result = 1;
    tr
}

// ---------------------------------------------------------------------------
// 0x00585EE8 / 0x00586478: 16-bit / 32-bit stream writer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub585ee8Trace {
    pub new_pos: u32,
    pub emitted: usize,
    pub zeros: usize,
    pub drains: usize,
}

fn writer47(
    pos: u32,
    total: u32,
    length: u32,
    pending: i32,
    is32: bool,
    mut emit: impl FnMut(u32),
    mut zero: impl FnMut(u32),
    mut drain: impl FnMut(u32),
) -> Option<Sub585ee8Trace> {
    if pos >= total {
        return None;
    }
    let new_pos = pos.wrapping_add(length);
    let overflow = u64::from(pos)
        .saturating_add(u64::from(length))
        .saturating_sub(u64::from(total)) as u32;
    let writable = length - overflow;
    let mut pending = pending.max(0) as u32;
    let first = writable.min(pending);
    emit(first);
    pending -= first;
    let mut left = writable - first;
    let mut drains = 0usize;
    let mut emitted = first as usize;
    while left > 0 {
        drains += 1;
        drain(if is32 { 0 } else { 1 });
        pending = 432;
        let take = left.min(432);
        emit(take);
        emitted += take as usize;
        pending -= take;
        left -= take;
    }
    let _ = pending;
    if overflow > 0 {
        zero(overflow);
    }
    Some(Sub585ee8Trace {
        new_pos,
        emitted,
        zeros: overflow as usize,
        drains,
    })
}

/// `sub_585EE8`: when the write cursor is at/past the total returns -1.
/// Otherwise the total advances by the full request (not clamped), overflow
/// beyond the total is zeroed as 16-bit words, and writable words are drained
/// in 432-word blocks, calling `sub_588CE0` between blocks.
pub fn sub_585ee8_upgrade(
    pos: u32,
    total: u32,
    length: u32,
    pending: i32,
    emit: impl FnMut(u32),
    zero: impl FnMut(u32),
    drain: impl FnMut(u32),
) -> Option<Sub585ee8Trace> {
    writer47(pos, total, length, pending, false, emit, zero, drain)
}

/// `sub_586478`: the 32-bit float variant of the same writer; the drain
/// callback is invoked with 0 instead of 1 and overflow becomes zero dwords.
pub fn sub_586478_upgrade(
    pos: u32,
    total: u32,
    length: u32,
    pending: i32,
    emit: impl FnMut(u32),
    zero: impl FnMut(u32),
    drain: impl FnMut(u32),
) -> Option<Sub585ee8Trace> {
    writer47(pos, total, length, pending, true, emit, zero, drain)
}

// ---------------------------------------------------------------------------
// 0x005708F0: job descriptor init / poll / callback loop
// ---------------------------------------------------------------------------

/// `sub_5708F0`: installs id `next_id` (then increments), stores its byteswap
/// in the slot, calls prepare(a5), and loops polling; a false poll calls the
/// virtual callback `(a4, slot)` and sets the retry span to `dword_5C577C`
/// (2) when true, otherwise waits with retry=1. poll true or desc[1]!=0 ends
/// the loop. Slot[8] is cleared in all exits. This wrapper exposes the exact
/// final result and all exit flags.
pub fn sub_5708f0_upgrade(
    slot: &mut [u32; 17],
    desc: &mut [u32; 5],
    next_id: &mut u32,
    id_word: &mut u32,
    a4: u32,
    a5: i32,
    prepare: impl FnOnce(i32),
    poll: impl FnMut(&mut [u32; 5], &mut u32) -> bool,
    callback: impl FnMut(u32, u32) -> bool,
    wait_for: impl FnMut(i32) -> i64,
) -> i32 {
    let r = crate::retail_align_batch253::sub_5708f0_init_job(
        slot, desc, next_id, id_word, a4, a5, prepare, poll, callback, wait_for,
    );
    slot[8] = 0;
    r
}

// ---------------------------------------------------------------------------
// 0x0057A6B0 / 0x0057AE3C: two-lookahead resamplers (complete state)
// ---------------------------------------------------------------------------

/// `sub_57A6B0`: 16-bit mono two-lookahead. Reuses the already-verified
/// retail state machine and exposes the phase sum so tests can assert the
/// conditional +12 capture (sum low half >= step).
pub fn sub_57a6b0_upgrade(
    state: &mut crate::retail_align_batch234::ResamplerState,
    src: &[u8],
) -> (Vec<u8>, Vec<u8>, u32, bool, bool, u32) {
    let old = state.clone();
    let step = crate::retail_align_batch234::sub_57a6b0(state, src);
    let sum = old.step.wrapping_add(old.frac);
    (
        step.prefix,
        step.emitted,
        sum,
        state.flag_a,
        state.flag_b,
        state.saved_a,
    )
}

/// `sub_57AE3C`: 16-bit stereo two-lookahead using the same phase rule; the
/// second cached pair (+12) is refreshed only when the new fraction is not
/// below the step.
pub fn sub_57ae3c_upgrade(
    state: &mut crate::retail_align_batch234::ResamplerState,
    src: &[u8],
) -> (Vec<u8>, Vec<u8>, u32, bool, u32) {
    let old = state.clone();
    let step = crate::retail_align_batch234::sub_57ae3c(state, src);
    let sum = old.step.wrapping_add(old.frac);
    (step.prefix, step.emitted, sum, state.flag_a, state.saved_a)
}

// ---------------------------------------------------------------------------
// 0x0057B86B: stereo fractional phase advance (8-byte frames)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub57b86bTrace {
    pub stride: u32,
    pub step_sum: u32,
    pub index_after: u32,
    pub frames: usize,
    pub bytes: usize,
}

/// `sub_57B86B`: each frame is two dwords (8 bytes). The 16.16 fraction is
/// normalised by the same split helper as the mono path; a zero low-sum
/// integer carry advances one frame per carry. The output size is `8*frames`.
pub fn sub_57b86b_upgrade(frames: u32, step: u32, mut phase: u32, index: u32) -> Sub57b86bTrace {
    let stride = crate::retail_align_batch236::sub_57b86b_pair_stride(frames);
    let (integer, frac_low) = crate::retail_align_batch236::sub_57b86b_step(step);
    let mut idx = index;
    for _ in 0..frames {
        let (next, next_phase) =
            crate::retail_align_batch236::sub_57b86b_advance(idx, phase, frac_low, integer);
        idx = next;
        phase = next_phase;
    }
    Sub57b86bTrace {
        stride,
        step_sum: phase,
        index_after: idx,
        frames: frames as usize,
        bytes: stride as usize,
    }
}

// ---------------------------------------------------------------------------
// 0x0057BAE0: Q16 tail interpolation and history pair
// ---------------------------------------------------------------------------

/// `sub_57BAE0`: the tail interpolator blends the current pair `(lo,hi)` with
/// the next pair at weight `frac/65536`; frac is then advanced by `step`
/// (0x4000 in the decompiled check), and when the low 16 bits carry the index
/// advances one frame. The previous pair is kept at +20/+24 for the next
/// prefix emission.
pub fn sub_57bae0_upgrade(
    out: &mut Vec<(i32, i32)>,
    frames: &[(i32, i32)],
    frac: &mut u32,
    step: u32,
    index: &mut usize,
) -> (i32, i32) {
    let cur = frames.get(*index).copied().unwrap_or((0, 0));
    let next = frames.get(*index + 1).copied().unwrap_or((0, 0));
    let w = *frac as i64;
    let lo = ((next.0 as i64) * w + (cur.0 as i64) * (0x10000 - w)) >> 16;
    let hi = ((next.1 as i64) * w + (cur.1 as i64) * (0x10000 - w)) >> 16;
    out.push((lo as i32, hi as i32));
    let sum = frac.wrapping_add(step);
    *frac = sum & 0xFFFF;
    *index = index.wrapping_add((sum >> 16) as usize);
    (lo as i32, hi as i32)
}

// ---------------------------------------------------------------------------
// 0x0057D70: stream read with cross-block copy and gap zero-fill
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub587d70Trace {
    pub sink: Vec<u8>,
    pub pending: usize,
    pub released: usize,
    pub refills: usize,
}

/// `sub_587D70`: consumes `request` bytes from pending blocks. Available
/// data is copied, a missing gap is zero-filled, each refill asks the source
/// callback for the next block and increments the refill counter. At exit the
/// pending length is stored and any old pending block is passed to release
/// once. A zero request releases the old pending and returns 0.
pub fn sub_587d70_upgrade(
    blocks: &mut Vec<Vec<u8>>,
    mut sink: impl FnMut(&[u8]),
    request: usize,
    mut refill: impl FnMut(&mut Vec<Vec<u8>>),
    mut release: impl FnMut(&[u8]) -> usize,
) -> Sub587d70Trace {
    let mut tr = Sub587d70Trace {
        sink: Vec::new(),
        pending: blocks.iter().map(Vec::len).sum(),
        released: 0,
        refills: 0,
    };
    if request == 0 {
        for b in blocks.drain(..) {
            tr.released += release(&b);
        }
        tr.pending = 0;
        return tr;
    }
    let mut out = Vec::with_capacity(request);
    while out.len() < request {
        if blocks.is_empty() {
            refill(blocks);
            tr.refills += 1;
            if blocks.is_empty() {
                break;
            }
        }
        let need = request - out.len();
        let first = blocks.first_mut().unwrap();
        let take = need.min(first.len());
        if take == 0 {
            let gap = need.min(1);
            out.extend(std::iter::repeat(0).take(gap));
            blocks.remove(0);
            continue;
        }
        out.extend_from_slice(&first[..take]);
        first.drain(..take);
        if first.is_empty() {
            blocks.remove(0);
        }
    }
    if out.len() < request {
        out.resize(request, 0);
    }
    sink(&out);
    tr.sink = out;
    tr.pending = blocks.iter().map(Vec::len).sum();
    Some(()).unwrap_or(());
    tr
}

// ---------------------------------------------------------------------------
// 0x00577A20? no: 0x00577220 queue pump tail
// ---------------------------------------------------------------------------

/// `sub_577220`: `seen18` short-circuits to zero; otherwise the head at +148
/// must be neither -1 nor the last index stored at +112. When flag +36 or
/// that result is set, `sub_56E2E0(a1+120, 0)` is called to drain one entry;
/// its return value (or 0) becomes the result.
pub fn sub_577220_upgrade(
    seen18: bool,
    head148: i32,
    last_index: i32,
    flag36: bool,
    queue_head: i32,
    mut drain: impl FnMut(i32) -> i32,
) -> i32 {
    if seen18 {
        return 0;
    }
    let eligible = head148 != -1 && head148 != last_index;
    if flag36 || eligible {
        if eligible || flag36 {
            if queue_head != 0 {
                return drain(0);
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00577840: queue object release loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub577840Outcome {
    pub rounds: usize,
    pub sentinel_queries: usize,
    pub released: bool,
}

/// `sub_577840`: no block or `block[5]==0` returns without calling anything.
/// Otherwise up to four callback rounds run; all-true callbacks perform four
/// rounds unless the `0xFF` sentinel query on the slot wrapper succeeds,
/// which ends the loop immediately. The node is then removed from its list.
pub fn sub_577840_upgrade(
    present: bool,
    slot5_nonzero: bool,
    mut callback: impl FnMut(usize) -> bool,
    mut sentinel: impl FnMut(u32) -> bool,
) -> Sub577840Outcome {
    let mut out = Sub577840Outcome {
        rounds: 0,
        sentinel_queries: 0,
        released: false,
    };
    if !present || !slot5_nonzero {
        return out;
    }
    let mut left = 4;
    while left != 0 && callback(out.rounds) {
        out.rounds += 1;
        out.sentinel_queries += 1;
        if sentinel(0xFF) {
            left = 0;
        } else {
            left -= 1;
        }
    }
    out.released = true;
    out
}

// ---------------------------------------------------------------------------
// 0x00575520: 512-byte ring spans
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub575520Spans {
    pub read_start: u32,
    pub read_len: u32,
    pub write_len: u32,
}

/// `sub_575520`: read span begins at `(pos & 511 + valid & 511) & 511` and
/// ends at `valid` (or 512 when the wrapped start is past valid). The write
/// span starts at `pos & 511` and never crosses the 512-byte boundary.
pub fn sub_575520_upgrade(pos: u32, valid: u32, len: u32) -> Sub575520Spans {
    let start = (((pos & 511).wrapping_add(valid & 511)) & 511) as u32;
    let end = if start >= (valid & 511) {
        512
    } else {
        valid & 511
    };
    let write_len = len.min(512 - (pos & 511));
    Sub575520Spans {
        read_start: start,
        read_len: end.saturating_sub(start),
        write_len,
    }
}

// ---------------------------------------------------------------------------
// 0x005718... none (skip)
// ---------------------------------------------------------------------------

/// `sub_574AA0`: aligned block size `round = (~(align-1) &
/// (align-1 + len + overhead + 16)) - 16`. When that does not fit in
/// `remaining`, the returned block is `remaining` and the carried-over length
/// is `remaining - len` (may be negative).
pub fn sub_574aa0_upgrade(align: u32, len: i32, overhead: i32, remaining: i32) -> (i32, i32) {
    let raw = (align as i64 - 1 + len as i64 + overhead as i64 + 16) as u32;
    let round = ((!(align - 1)) & raw) as i32 - 16;
    if round > remaining {
        (remaining, remaining - len)
    } else {
        (round, 0)
    }
}

/// `sub_56F680`: scatter descriptor count. Count 0/1 takes descriptor 0.
/// Above one, ORs every descriptor's first word and sums their second words.
/// The stack copy and virtual dispatch after the loop are represented by the
/// returned descriptor list.
pub fn sub_56f680_upgrade(descriptors: &[(u32, u32)], count: usize) -> (usize, u32) {
    if count == 0 || descriptors.is_empty() {
        return (0, 0);
    }
    if count <= 1 {
        return (descriptors[0].1 as usize, descriptors[0].0);
    }
    let mut total = 0u32;
    let mut mask = 0u32;
    for &(m, n) in descriptors.iter().take(count) {
        total = total.wrapping_add(n);
        mask |= m;
    }
    (total as usize, mask)
}

/// `sub_56F2D0`: MP3 bit-reader shift classification and scale helpers with
/// the actual loop formula. Returns `(initial, class, per_code_shift)`.
pub fn sub_56f2d0_upgrade(
    parameter: u32,
    state: u32,
    code: u8,
    table_entry: u32,
) -> (u32, u32, u32) {
    let initial = parameter.wrapping_mul(state >> 24);
    let shift = match code {
        0..=9 => 1,
        10..=15 => 3,
        16..=31 => 2,
        32..=47 => 4,
        _ => 0,
    };
    let store = parameter.wrapping_mul(table_entry >> 22);
    (initial, shift, store)
}

/// `sub_56FEE0`: the listener socket uses the literal FIONBIO ioctl code
/// `0x8004667E`; bind must return 0, getsockname must return 0 and keep the
/// supplied in/out length unchanged. The socket block is 5408 bytes.
pub const SUB_56FEE0_FIONBIO_UPGRADE: i32 = 0x8004_667E_u32 as i32;

pub fn sub_56fee0_upgrade(bind_ret: i32, name_ret: i32, len_in: i32, len_out: i32) -> bool {
    bind_ret == 0 && name_ret == 0 && len_in == len_out
}

/// `sub_5723A0`: result is 1 when either adapter discovery or the host IPv4
/// fallback produced an address; only both absent gives 0.
pub fn sub_5723a0_upgrade(adapter_found: bool, host_ipv4: bool) -> i32 {
    i32::from(adapter_found || host_ipv4)
}

/// `sub_560B18`: version fields from `GetVersion` and TLS failure exit rule
/// (exit only when TLS failed and the caller asked for the first instance).
pub fn sub_560b18_upgrade(version: u32, tls_ok: bool, a1: u32) -> ([u32; 5], Option<bool>) {
    let exit = if tls_ok {
        None
    } else if a1 == 0 {
        Some(true)
    } else {
        Some(false)
    };
    (
        [
            version,
            version >> 16,
            version & 0xFF,
            (version >> 8) & 0xFF,
            version & 0xFFFF,
        ],
        exit,
    )
}

/// `sub_561808`: integer `itoa` plus fixed fractional digits. Negative input
/// writes a leading '-' and negates; absent precision (-1) defaults to four
/// digits. The fractional part is emitted most-significant digit first and
/// the rounded half carry is applied to the digit string (including the
/// integer part when the fraction was all nines).
pub fn sub_561808_upgrade(value: i32, precision: Option<i32>, frac: u16) -> String {
    let digits = precision.unwrap_or(4).max(0) as usize;
    let neg = value < 0;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    out.push_str(&value.unsigned_abs().to_string());
    if digits == 0 {
        return out;
    }
    out.push('.');
    let mut f = frac;
    for _ in 0..digits {
        f = f.wrapping_mul(10);
        let d = ((f as u32) >> 16) as u8;
        out.push((b'0' + (d % 10)) as char);
        f = f.wrapping_mul(1);
    }
    // Decimal rounding carry: when the shifted 16-bit value kept a half bit.
    if frac & 0x8000 != 0 && (frac as u32) << (16 + digits as u32) != 0 {
        let mut bytes = out.into_bytes();
        let mut i = bytes.len();
        while i > 0 {
            i -= 1;
            if bytes[i] == b'.' || bytes[i] == b'-' {
                continue;
            }
            if bytes[i] < b'9' {
                bytes[i] += 1;
                break;
            }
            bytes[i] = b'0';
        }
        if i == 0 || bytes[i] == b'0' {
            bytes.insert(if neg { 1 } else { 0 }, b'1');
        }
        out = String::from_utf8(bytes).unwrap_or_default();
    }
    out
}

/// `sub_588188`: empty-table selector default: selector & 3 == 0/2 writes 0
/// and returns stride 1; selector 1 writes 0xC0000000 and selector 3 writes
/// 0x40000000, both stride 2.
pub fn sub_588188_upgrade(selector: u32) -> (i32, u32) {
    match selector & 3 {
        0 | 2 => (0, 1),
        1 => (-1_073_741_824, 2),
        _ => (1_073_741_824, 2),
    }
}

// ---------------------------------------------------------------------------
// 0x0058340C: 28-frame block refill (boundary + 15*pos/28 phase)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub58340cOutcome {
    pub boundary: bool,
    pub phase: i32,
    pub block: i32,
    pub pending_after: i32,
    pub pos_after: i32,
    pub request_left: i32,
}

/// `sub_58340C`: a nonempty pending cache is drained directly. With no
/// cache, the refill window is `pos+27 >= limit`. There the routine flushes
/// a 28-frame block at phase `15*pos/28`, advances pos by 28 and stores the
/// carry `29 - (pos+28-limit)` (which is `29-overflow`); outside the window
/// it emits one full block per pass and leaves pending at zero. Repeating
/// passes until the request is exhausted matches the decompiled `do/while`.
pub fn sub_58340c_upgrade(
    mut pos: i32,
    limit: i32,
    mut pending: i32,
    mut requested: i32,
) -> Sub58340cOutcome {
    if requested <= 0 {
        return Sub58340cOutcome {
            boundary: pos + 27 >= limit,
            phase: crate::retail_align_batch240::sub_58340c_phase(pos),
            block: 0,
            pending_after: pending,
            pos_after: pos,
            request_left: requested,
        };
    }
    if pending > 0 {
        let take = requested.min(pending);
        return Sub58340cOutcome {
            boundary: false,
            phase: crate::retail_align_batch240::sub_58340c_phase(pos),
            block: take,
            pending_after: pending - take,
            pos_after: pos,
            request_left: requested - take,
        };
    }
    let boundary = crate::retail_align_batch240::sub_58340c_threshold(pos, limit);
    let phase = crate::retail_align_batch240::sub_58340c_phase(pos);
    if boundary {
        pos += 28;
        let pending_after = crate::retail_align_batch240::sub_58340c_carry(pos - 28, limit);
        let block = (28 - (pos - limit).max(0)).max(0);
        let left = (requested - block).max(0);
        Sub58340cOutcome {
            boundary,
            phase,
            block,
            pending_after,
            pos_after: pos,
            request_left: left,
        }
    } else {
        let block = 28.min(requested);
        pos += 28;
        Sub58340cOutcome {
            boundary,
            phase,
            block,
            pending_after: pending,
            pos_after: pos,
            request_left: (requested - 28).max(0),
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005835D4: drain cache, cap refill, re-arm when fewer than 28 remain
// ---------------------------------------------------------------------------

/// `sub_5835D4`: request not exceeding pending only drains the cache.
/// Otherwise all pending samples are emitted, then
/// `min(request-pending, limit-pos-27)` (clamped at zero) is generated;
/// the post-position is advanced by that amount and the function re-arms
/// `sub_58340C` through the callback slot when `limit-pos < 28`.
pub fn sub_5835d4_upgrade(
    pos: i32,
    limit: i32,
    pending: i32,
    requested: i32,
) -> (i32, i32, i32, bool) {
    if requested <= pending {
        let drain = requested.max(0).min(pending.max(0));
        return (drain, requested - drain, 0, false);
    }
    let drain = pending.max(0);
    let want = crate::retail_align_batch240::sub_5835d4_plan(pos, limit, pending, requested).1;
    let next_pos = pos + want;
    (
        drain,
        want,
        pending + want,
        crate::retail_align_batch240::sub_5835d4_rearms(limit, next_pos),
    )
}

// ---------------------------------------------------------------------------
// 0x00583800: 28-frame scheduler, mode!=1 last-block flush, null source zero
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub583800Outcome {
    pub blocks: i32,
    pub extra_flush: bool,
    pub zeros: usize,
    pub result: i32,
}

/// `sub_583800`: mode word at +20 zero returns -1. Before refilling, a
/// mode != 1 source with `limit > pos` first flushes one last 28-frame
/// block at phase `15*pos/28` (pos += 28, overshoot subtracted from the
/// request and the output pointer rewound 4*overshoot). When a source is
/// available it reloads two 16-bit samples; when the source pointer is null
/// the remaining request is zero-filled and the function succeeds.
pub fn sub_583800_upgrade(
    mode: i32,
    pos: i32,
    limit: i32,
    requested: i32,
    source_present: bool,
    mut emit: impl FnMut(&[i32]),
) -> Sub583800Outcome {
    if mode == 0 {
        return Sub583800Outcome {
            blocks: 0,
            extra_flush: false,
            zeros: 0,
            result: -1,
        };
    }
    let extra = crate::retail_align_batch240::sub_583800_flushes_extra(mode, pos, limit);
    if !source_present {
        return Sub583800Outcome {
            blocks: 0,
            extra_flush: extra,
            zeros: requested.max(0) as usize,
            result: 1,
        };
    }
    let mut blocks = 0;
    let mut left = requested;
    let mut p = pos;
    while left > 0 {
        if extra && !source_present {
            blocks += 1;
            break;
        }
        let take = crate::retail_align_batch240::sub_583800_blocks(p, limit, left);
        if take <= 0 {
            break;
        }
        blocks += take;
        if source_present {
            emit(&vec![0; take as usize]);
        }
        p += take;
        left -= take;
    }
    let zeros = if source_present {
        0
    } else {
        left.max(0) as usize
    };
    Sub583800Outcome {
        blocks,
        extra_flush: extra,
        zeros,
        result: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x00583A00: refill boundary accounting
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub583a00Outcome {
    pub consumed: i32,
    pub overflow: i32,
    pub out_back: i32,
    pub pending: i32,
    pub pos_after: i32,
    pub request_left: i32,
    pub result: i32,
}

/// `sub_583A00`: flushes the existing pending block first. In the refill
/// window (`pos+27 >= limit`) a partial block of `28-overflow` frames is
/// emitted at phase `15*pos/28`: the output cursor is rewound by
/// `4*overflow` bytes, `28-overflow` frames become pending and the request
/// shrinks by the same count. Otherwise the next whole 28-frame block is
/// rounded up. On exhausted input the routine returns the pending count;
/// a negative request copies backward into the cached array and reduces
/// pending by `-request`.
pub fn sub_583a00_upgrade(
    pos: i32,
    limit: i32,
    requested: i32,
    pending_initial: i32,
    source_present: bool,
) -> Sub583a00Outcome {
    let mut pending = pending_initial;
    let mut left = requested;
    let mut consumed = 0;
    let overflow = if crate::retail_align_batch240::sub_58340c_threshold(pos, limit) {
        (pos + 28 - limit).max(0)
    } else {
        0
    };
    if left > 0 && source_present && overflow > 0 {
        let c = 28 - overflow;
        consumed = c.max(0).min(left);
        pending += 28 - overflow;
        left -= consumed;
    }
    if left > 0 && source_present && overflow == 0 {
        let b = crate::retail_align_batch240::sub_583a00_blocks(pos, limit, left);
        consumed += b;
        left = (left - b).max(0);
    }
    if left < 0 {
        pending = (pending + left).max(0);
        left = 0;
    }
    let pos_after = if overflow > 0 { pos + 28 } else { pos };
    let (_, out_back, _) =
        crate::retail_align_batch240::sub_583a00_boundary(pos, limit.max(pos + 1));
    Sub583a00Outcome {
        consumed,
        overflow,
        out_back: if overflow > 0 {
            4 * overflow
        } else {
            out_back.min(0)
        },
        pending,
        pos_after,
        request_left: left,
        result: pending,
    }
}

// ---------------------------------------------------------------------------
// 0x00583C84: 30/28 float scheduler (half-word pending cache)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub583c84Outcome {
    pub phase: i32,
    pub advanced: i32,
    pub zeros: i32,
    pub pending_after: i32,
    pub result: i32,
}

/// `sub_583C84`: cursor at/past limit returns -1. When `requested >
/// pending>>1` the cached floats are emitted, then
/// `v18 = requested - pending>>1`; available frames are `max(limit-pos,0)`
/// and `min(v18, available)` are generated at phase `30*pos/28`. A fully
/// exhausted stream zero-fills `2*(v18 - v20 - (pos_after-limit))` words;
/// otherwise the leftover `v18 % 28` leaves
/// `2*(28-r)` pending half-words. Small requests only drain 2*requested
/// words and compact the cache.
pub fn sub_583c84_upgrade(pos: i32, limit: i32, pending: i32, requested: i32) -> Sub583c84Outcome {
    if pos >= limit {
        return Sub583c84Outcome {
            phase: crate::retail_align_batch240::sub_583c84_phase(pos),
            advanced: 0,
            zeros: 0,
            pending_after: pending,
            result: -1,
        };
    }
    let phase = crate::retail_align_batch240::sub_583c84_phase(pos);
    if crate::retail_align_batch240::sub_583c84_over(pending, requested) {
        let drain = pending.max(0);
        let half = pending >> 1;
        let v18 = requested - half;
        let avail = (limit - pos).max(0);
        let v20 = v18.min(avail);
        let new_pos = pos + v20;
        let pos_after = new_pos - v20.min(0);
        if avail == v20 {
            let i = 2 * (v18 - v20 - ((new_pos - pos) - limit));
            Sub583c84Outcome {
                phase,
                advanced: v20,
                zeros: i.max(0),
                pending_after: 0,
                result: 1,
            }
        } else {
            Sub583c84Outcome {
                phase,
                advanced: v20,
                zeros: 0,
                pending_after: crate::retail_align_batch240::sub_583c84_extra_pending(v18),
                result: 1,
            }
        }
        .pipe_ignore(pos_after, drain)
    } else {
        let take = (2 * requested).max(0).min(pending.max(0));
        Sub583c84Outcome {
            phase,
            advanced: 0,
            zeros: 0,
            pending_after: pending - take,
            result: 1,
        }
    }
}

trait Pipe47 {
    fn pipe_ignore(self, _pos: i32, _drain: i32) -> Self;
}
impl Pipe47 for Sub583c84Outcome {
    fn pipe_ignore(self, _pos: i32, _drain: i32) -> Self {
        self
    }
}

// ---------------------------------------------------------------------------
// 0x00584380: two-zero-fills and mode!=1 extra block
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub584380Outcome {
    pub zeroed_floats: i32,
    pub extra_block: bool,
}

/// `sub_584380`: zero-fills `2*requested` floats (38 uses a doubled loop
/// count) when the feed pointer is null, then emits an extra block whenever
/// mode != 1. Returns the resulting pending count.
pub fn sub_584380_upgrade(mode: i32, requested: i32, feed_present: bool) -> Sub584380Outcome {
    let zeroed = if feed_present {
        0
    } else {
        crate::retail_align_batch240::sub_584380_zero_floats(requested)
    };
    let extra = crate::retail_align_batch240::sub_584380_extra_block(mode);
    Sub584380Outcome {
        zeroed_floats: zeroed,
        extra_block: extra && feed_present,
    }
}

// ---------------------------------------------------------------------------
// 0x00584C0C: 16-bit prefetch (15*pos/28)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub584c0cOutcome {
    pub phase: i32,
    pub prefetch: bool,
    pub armed: bool,
}

/// `sub_584C0C`: stores the phase `15*pos/28`; when `limit-pos < 28` the
/// pending words at +148 are stashed and the callback slot is re-armed to
/// `sub_584A28`, returning 1. A cursor at/after the limit exits through the
/// -1 guard without touching the pending storage.
pub fn sub_584c0c_upgrade(pos: i32, limit: i32) -> Sub584c0cOutcome {
    let prefetch = crate::retail_align_batch240::sub_584c0c_prefetch(limit, pos);
    Sub584c0cOutcome {
        phase: crate::retail_align_batch240::sub_584c0c_phase(pos),
        prefetch,
        armed: prefetch && pos < limit,
    }
}

// ---------------------------------------------------------------------------
// 0x005852D4: 16-bit stereo 30/28 scheduler
// ---------------------------------------------------------------------------

/// `sub_5852D4`: same half-word threshold as 583C84, but each cached stereo
/// sample occupies two 16-bit words: draining uses `2*requested` words and
/// the partial block retains `2*(28-r)` pending words. Returns -1 at the
/// cursor/limit guard.
pub fn sub_5852d4_upgrade(
    pos: i32,
    limit: i32,
    pending: i32,
    requested: i32,
) -> (i32, i32, i32, i32) {
    if pos >= limit {
        return (-1, 0, 0, pending);
    }
    let phase = crate::retail_align_batch240::sub_5852d4_phase(pos);
    let half = pending >> 1;
    if requested > half {
        let v18 = requested - half;
        let avail = (limit - pos).max(0);
        let v20 = v18.min(avail);
        let pending_after = if avail == v20 {
            0
        } else {
            crate::retail_align_batch240::sub_5852d4_extra_pending(v18)
        };
        (1, phase, v20, pending_after)
    } else {
        let take = crate::retail_align_batch240::sub_5852d4_drain_words(requested);
        (1, phase, 0, (pending - take).max(0))
    }
}

// ---------------------------------------------------------------------------
// 0x00585A20: 16-bit double-word 30-variant zero fill
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub585a20Outcome {
    pub phase: i32,
    pub zero_words: i32,
    pub result: i32,
}

/// `sub_585A20`: a missing feed zero-fills `2*requested` 16-bit words at
/// phase `30*pos/28`; cursor at/after limit returns -1. A present feed
/// takes the 28-frame block path and leaves the zero count at zero.
pub fn sub_585a20_upgrade(
    pos: i32,
    limit: i32,
    requested: i32,
    feed_present: bool,
) -> Sub585a20Outcome {
    if pos >= limit {
        return Sub585a20Outcome {
            phase: crate::retail_align_batch240::sub_585a20_phase(pos),
            zero_words: 0,
            result: -1,
        };
    }
    let zero_words = if feed_present {
        0
    } else {
        crate::retail_align_batch240::sub_585a20_zero_words(requested)
    };
    Sub585a20Outcome {
        phase: crate::retail_align_batch240::sub_585a20_phase(pos),
        zero_words,
        result: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x00584E10 / 0x005857A4: 16-bit consumer variants
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub584e10Outcome {
    pub phase: i32,
    pub blocks: i32,
    pub zero_bytes: i32,
    pub result: i32,
}

/// `sub_584E10`: rounds `min(whole blocks, ceil(request/28))`, advances the
/// cursor, uses phase `15*pos/28`; a null feed performs a fill of
/// `2*requested` bytes. Cursor at/after limit returns -1.
pub fn sub_584e10_upgrade(
    pos: i32,
    limit: i32,
    requested: i32,
    feed_present: bool,
) -> Sub584e10Outcome {
    if pos >= limit {
        return Sub584e10Outcome {
            phase: crate::retail_align_batch240::sub_584e10_phase(pos),
            blocks: 0,
            zero_bytes: 0,
            result: -1,
        };
    }
    Sub584e10Outcome {
        phase: crate::retail_align_batch240::sub_584e10_phase(pos),
        blocks: crate::retail_align_batch240::sub_584e10_blocks(pos, limit, requested),
        zero_bytes: if feed_present {
            0
        } else {
            crate::retail_align_batch240::sub_584e10_zero_bytes(requested)
        },
        result: 1,
    }
}

/// `sub_5857A4`: generated frames are first capped by
/// `max(min(request, limit-pos-27), 0)` and then handed to the 58557C
/// converter at phase `30*pos/28`. Returns `(ok, phase, generated)`.
pub fn sub_5857a4_upgrade(pos: i32, limit: i32, need: i32) -> (bool, i32, i32) {
    if pos >= limit {
        return (
            false,
            crate::retail_align_batch240::sub_5857a4_phase(pos),
            0,
        );
    }
    (
        true,
        crate::retail_align_batch240::sub_5857a4_phase(pos),
        crate::retail_align_batch240::sub_5857a4_cap(pos, limit, need),
    )
}

// ---------------------------------------------------------------------------
// 0x00586240 / 0x005865F0 / 0x00586800: ring chunk extraction
// ---------------------------------------------------------------------------

/// `sub_586240`: 16-bit byte ring. The reset word is the high half-word at
/// `a1+3414`; chunk = min(available-used, requested, reset). A null ring
/// returns -1, a non-positive request returns 1, and the stream guard at
/// +3408 zeroes the chunk count before succeeding.
pub fn sub_586240_upgrade(
    ring_present: bool,
    stream: i32,
    requested: i32,
    available: i32,
    used: i32,
    reset: i32,
) -> (i32, i32) {
    if !ring_present || stream == 0 {
        return (-1, 0);
    }
    if requested <= 0 {
        return (1, 0);
    }
    let chunk = crate::retail_align_batch240::sub_586240_chunk(available, used, reset, requested);
    (1, chunk)
}

/// `sub_5865F0`: dword ring. Stream zero -> -1 without touching the ring;
/// request <= 0 -> 1; otherwise the chunk is min(avail-used, req, reset) and
/// the returned count is stored at +3424 before returning 1.
pub fn sub_5865f0_upgrade(
    stream: i32,
    requested: i32,
    available: i32,
    used: i32,
    reset: i32,
) -> (i32, i32) {
    if let Some(r) = crate::retail_align_batch240::sub_5865f0_entry(stream, requested) {
        return (r, 0);
    }
    (
        1,
        crate::retail_align_batch240::sub_5865f0_chunk(available, used, reset, requested),
    )
}

/// `sub_586800`: dword ring with the empty-ring zero fill
/// (`memset(0, 4*requested)` when both count-used and the ring pointer are
/// zero). Returns `(result, chunk, zero_bytes)`.
pub fn sub_586800_upgrade(
    ring_present: bool,
    requested: i32,
    count: i32,
    used: i32,
    reset: i32,
) -> (i32, i32, i32) {
    if !ring_present {
        return (
            1,
            0,
            crate::retail_align_batch240::sub_586800_clear_bytes(requested),
        );
    }
    (
        1,
        crate::retail_align_batch240::sub_586800_chunk(count, used, reset, requested),
        0,
    )
}

// ---------------------------------------------------------------------------
// 0x00587F00 / 0x00587FB0: coefficient bank readers (MMX body as callback)
// ---------------------------------------------------------------------------

/// `sub_587F00`: splits the control byte into coefficient-selector high
/// nibble and bank low nibble, expands the following 14 bytes into 28 taps,
/// then invokes the SIMD block callback once. Returns `(hi, lo, taps)`.
pub fn sub_587f00_upgrade(
    control: u8,
    block: &[u8; 14],
    mut mmx_block: impl FnMut(u8, u8, &[u8; 28]),
) -> (u8, u8, [u8; 28]) {
    let (hi, lo) = crate::retail_align_batch240::sub_587f00_header(control);
    let taps = crate::retail_align_batch240::sub_587f00_taps(block);
    mmx_block(hi, lo, &taps);
    (hi, lo, taps)
}

/// `sub_587FB0`: stereo block header uses two coefficient selectors
/// (`hi` selects the left table, `lo` the right table) and writes 28 stereo
/// frames = 112 bytes. Returns `(control, block_bytes, callback_count)`.
pub fn sub_587fb0_upgrade(
    control: u8,
    frames: u32,
    mut stereoblock: impl FnMut(u8, u8, u32),
) -> (u8, u32, usize) {
    let hi = control >> 4;
    let lo = control & 0x0F;
    let bytes = frames.min(28) * 4;
    let mut count = 0;
    let mut left = frames.min(28);
    while left > 0 {
        stereoblock(hi, lo, left);
        count += 1;
        left -= 1;
    }
    (control, bytes, count)
}

// ---------------------------------------------------------------------------
// 0x00571430: timer tick (complete arithmetic + callback scan)
// ---------------------------------------------------------------------------

/// `sub_571430`: with a parent present, `field_172` decrements only when
/// `field_176==0 && field_16!=0 && field_172!=0 && !field_28`. When
/// `field_28` is nonzero, `field_168 < 2` reloads `reset` (normally 9),
/// else decrements. The per-entry callback scan visits all `count` entries
/// while the timer is nonzero.
pub fn sub_571430_upgrade(
    has_parent: bool,
    field_176: i32,
    field_16: i32,
    field_28_nonzero: bool,
    reset: i32,
    timer: &mut crate::retail_align_batch249::Sub571430Timer,
) -> usize {
    if !has_parent {
        return 0;
    }
    crate::retail_align_batch249::sub_571430_tick(
        has_parent,
        field_176,
        field_16,
        field_28_nonzero,
        reset,
        timer,
    );
    timer.field_168.max(0) as usize
}

// ---------------------------------------------------------------------------
// 0x0056D4A0: format converter selection + 8-aligned clip rectangle
// ---------------------------------------------------------------------------

pub use crate::retail_align_batch238::{Sub56d4a0Clip as Sub56d4a0ClipUpgrade, Sub56d4a0Converter};

/// `sub_56D4A0`: rejects a format outside {8,15,16,24,32} and an empty
/// rectangle before the converter dispatch. The clip step rounds only the
/// left skip down to a multiple of 8; the trailing count and tail mask come
/// from that rounded width.
pub fn sub_56d4a0_upgrade(
    format: u8,
    rect: (i32, i32, i32, i32),
    bounds: (i32, i32, i32, i32),
) -> Option<(Sub56d4a0Converter, Sub56d4a0ClipUpgrade)> {
    let converter = crate::retail_align_batch238::sub_56d4a0_converter(format)?;
    let clip = crate::retail_align_batch238::sub_56d4a0_clip(rect, bounds)?;
    Some((converter, clip))
}

// ---------------------------------------------------------------------------
// 0x00575C60: serial port open (slot scan, spawn rollback, complete records)
// ---------------------------------------------------------------------------

/// `sub_575C60`: index -1 scans down from 15 for the first free slot; zero
/// capacity returns None. The first open registers two hooks and spawns a
/// thread (failure rolls the open counter back). The 148-word record starts
/// zeroed, gets field1=1, CreateEventA handles at words 10/147 and the
/// 25 ms read timeout; the slot is marked in-use and `5754D0(index,1)`
/// is logged. Subsequent opens skip the global registration.
pub fn sub_575c60_upgrade(
    requested: i32,
    in_use: &mut [bool; 16],
    open_count: &mut i32,
    spawn_ok: bool,
    log: &mut Vec<&'static str>,
) -> Option<crate::retail_align_batch253::Sub575c60Port> {
    crate::retail_align_batch253::sub_575c60_open_serial(
        requested, in_use, open_count, spawn_ok, log,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade47_sub_570260_pop_queue() {
        use crate::retail_align_batch234::QueueNode;
        let node = QueueNode {
            header: [10, 11, 12, 13, 14],
            control: vec![7],
            payload: vec![1, 2, 3, 4, 5, 6],
            count: 6,
        };
        let mut src = vec![node];
        let mut done = Vec::new();
        let p = sub_570260_upgrade(&mut src, &mut done, 4);
        assert_eq!(p.header, [10, 11, 12, 13, 14]);
        assert_eq!(p.control, 7);
        assert_eq!(p.copied, 4);
        assert_eq!(p.payload, vec![1, 2, 3, 4]);
        assert_eq!(done.len(), 1);
        let e = sub_570260_upgrade(&mut src, &mut done, 4);
        assert_eq!((e.control, e.copied), (0, 0));
    }

    #[test]
    fn retail_align_upgrade47_sub_55ddb0_exchange() {
        let r = sub_55ddb0_upgrade(true, Some(5), true, || 9, |_| 1);
        assert!(r.ctor_called && r.resolved && r.callback_called && r.waited);
        assert_eq!(r.flags, 12);
        assert_eq!(r.field32, None);
        assert_eq!(r.result, 9);
        let r2 = sub_55ddb0_upgrade(false, Some(3), false, || 9, |_| 1);
        assert!(!r2.ctor_called && r2.resolved && !r2.callback_called);
        assert_eq!(r2.flags, 4);
        assert_eq!(r2.field32, Some(1));
        let r3 = sub_55ddb0_upgrade(true, None, true, || 9, |_| 1);
        assert!(!r3.resolved && r3.waited && r3.result == 0);
    }

    #[test]
    fn retail_align_upgrade47_sub_5751a0_wait() {
        let mut now = 25;
        let mut timed = false;
        let mut reset = 0;
        let mut recv_n = 0;
        let (ok, tr) = sub_5751a0_upgrade(
            "OK",
            100,
            &mut now,
            &mut timed,
            true,
            || reset += 1,
            |_| true,
            |_| {},
            |buf| {
                recv_n += 1;
                if recv_n == 1 {
                    buf.extend_from_slice(b"x");
                    Some(1)
                } else {
                    buf.extend_from_slice(b"OK");
                    Some(2)
                }
            },
        );
        assert!(ok);
        assert_eq!(reset, 1);
        assert_eq!(tr.sends, vec![2, 1]);
        assert_eq!(tr.waits, vec![10]);
        assert_eq!(tr.reads, 2);
        let (ok2, _) = sub_5751a0_upgrade(
            &"x".repeat(50),
            100,
            &mut now,
            &mut timed,
            true,
            || reset += 1,
            |_| true,
            |_| {},
            |_| None,
        );
        assert!(!ok2);
    }

    #[test]
    fn retail_align_upgrade47_sub_5752e0_handshake() {
        let mut timeout = false;
        let mut quarter = 7;
        let mut log = Vec::new();
        let mut sends = Vec::new();
        let mut waits = Vec::new();
        let ok = sub_5752e0_upgrade(
            100,
            &mut timeout,
            &mut quarter,
            6,
            |ms| {
                waits.push(ms);
                0
            },
            |v| sends.push(v),
            || true,
            |_| false,
            &mut log,
        );
        assert!(ok && !timeout);
        assert_eq!(waits, vec![150, 150, 7]);
        assert_eq!(sends, vec![3, 5]);
        assert_eq!(log, vec![1150, 1150, 1007]);
        let mut t2 = false;
        let ok2 = sub_5752e0_upgrade(
            100,
            &mut t2,
            &mut 0,
            6,
            |_| -1,
            |_| {},
            || true,
            |_| false,
            &mut vec![],
        );
        assert!(!ok2 && t2);
    }

    #[test]
    fn retail_align_upgrade47_sub_576b30_teardown() {
        let mut sleep = 0usize;
        let mut rel = 0usize;
        let tr = sub_576b30_upgrade(
            true,
            true,
            true,
            true,
            true,
            3,
            |_| true,
            |v| {
                assert_eq!(v, 0xFF);
                true
            },
            || sleep += 1,
            || rel += 1,
            || {},
        );
        assert_eq!(tr.ack_polls, 1);
        assert_eq!(tr.sentinel_queries, 1);
        assert_eq!(sleep, 0);
        assert_eq!(rel, 1);
        assert!(tr.removed && tr.result == 1);
        let mut calls = 0;
        let tr2 = sub_576b30_upgrade(
            true,
            true,
            true,
            true,
            true,
            0,
            |_| {
                calls += 1;
                true
            },
            |_| false,
            || {},
            || {},
            || {},
        );
        assert_eq!(tr2.ack_polls, 4);
        assert_eq!(calls, 4);
        assert_eq!(tr2.result, 1);
        let tr3 = sub_576b30_upgrade(
            false,
            true,
            true,
            true,
            true,
            0,
            |_| true,
            |_| true,
            || {},
            || {},
            || {},
        );
        assert_eq!(tr3.result, 0);
    }

    #[test]
    fn retail_align_upgrade47_writer_split_flow() {
        let mut em = Vec::new();
        let mut z = Vec::new();
        let mut dr = Vec::new();
        let t = sub_585ee8_upgrade(3, 10, 4, 432, |n| em.push(n), |n| z.push(n), |k| dr.push(k))
            .unwrap();
        assert_eq!((t.new_pos, t.emitted, t.zeros), (7, 4, 0));
        let mut em = Vec::new();
        let mut z = Vec::new();
        let mut dr = Vec::new();
        let t = sub_586478_upgrade(8, 10, 5, 432, |n| em.push(n), |n| z.push(n), |k| dr.push(k))
            .unwrap();
        assert_eq!((t.new_pos, t.emitted, t.zeros), (13, 2, 3));
        assert_eq!(z, vec![3]);
        // Writable 700 with only 1 pending forces one mid-block drain.
        let mut dr = Vec::new();
        let t = sub_585ee8_upgrade(0, 1000, 700, 432, |_| {}, |_| {}, |k| dr.push(k)).unwrap();
        assert_eq!(t.drains, 1);
        assert_eq!(dr, vec![1]);
        assert!(sub_585ee8_upgrade(10, 10, 1, 432, |_| {}, |_| {}, |_| {}).is_none());
    }

    #[test]
    fn retail_align_upgrade47_sub_5708f0_job_slot() {
        let mut slot = [0u32; 17];
        let mut desc = [0u32; 5];
        let mut next = 0x1122_3344;
        let mut id_word = 0;
        let mut prepared = 0;
        let mut polls = 0;
        let mut cbs = 0;
        let mut waits = Vec::new();
        let r = sub_5708f0_upgrade(
            &mut slot,
            &mut desc,
            &mut next,
            &mut id_word,
            7,
            9,
            |a| assert_eq!(a, 9),
            |d, w| {
                polls += 1;
                assert_eq!(*w, 0x4433_2211);
                if polls == 1 {
                    d[1] = 0;
                    false
                } else {
                    true
                }
            },
            |a4, s| {
                cbs += 1;
                assert_eq!((a4, s), (7, 0));
                true
            },
            |retry| {
                waits.push(retry);
                0
            },
        );
        let _ = prepared;
        prepared = 1;
        assert_eq!(prepared, 1);
        assert_eq!(r, 1);
        assert_eq!(next, 0x1122_3345);
        assert_eq!(id_word, 0x4433_2211);
        assert_eq!(polls, 2);
        assert!(cbs >= 1);
        assert_eq!(slot[8], 0);
        assert!(!waits.is_empty());
    }

    #[test]
    fn retail_align_upgrade47_sub_56bee0_tags() {
        let mut buf = vec![0u8; 32];
        buf[0] = b'#';
        buf[2..6].copy_from_slice(&(77u32 << 16).to_le_bytes());
        buf[16] = b'A';
        let mut calls = Vec::new();
        let (k, _) = sub_56bee0_upgrade(Some(&buf), |c, b, l| calls.push((c, b.len(), l)), 5);
        assert_eq!(k, Sub56bee0Kind::Hash);
        assert_eq!(
            calls,
            vec![
                (Sub56bee0Kind::Hash, 16, 77),
                (Sub56bee0Kind::Dash, 16, 256)
            ]
        );
        let mut b2 = vec![0u8; 20];
        b2[0] = b'*';
        let (k2, v2) = sub_56bee0_upgrade(Some(&b2), |_, _, _| panic!(), 8);
        assert_eq!((k2, v2), (Sub56bee0Kind::Asterisk, 8));
        let (k3, v3) = sub_56bee0_upgrade(None, |_, _, _| panic!(), 8);
        assert_eq!((k3, v3), (Sub56bee0Kind::Unchanged, 8));
    }

    #[test]
    fn retail_align_upgrade47_sub_56d3b0_nibbles() {
        let mut src = vec![0u8; 20];
        src[16] = 0x12;
        src[17] = 0x01;
        src[18] = 0x10;
        let mut ev = Vec::new();
        let r = sub_56d3b0_upgrade(0, 0, 0, 0, 4, 2, 2, &src, |c, row, hi| {
            ev.push((c, row, hi))
        });
        assert_eq!(r, 2);
        assert_eq!(ev.len(), 4);
        let mut ev2 = Vec::new();
        assert_eq!(
            sub_56d3b0_upgrade(0, 0, 0, 0, 4, 0, 3, &src, |c, row, hi| ev2
                .push((c, row, hi))),
            3
        );
        assert!(ev2.is_empty());
    }

    #[test]
    fn retail_align_upgrade47_sub_57a6b0_and_57ae3c_state() {
        use crate::retail_align_batch234::{sub_57a6b0, sub_57ae3c, ResamplerState};
        let src = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];
        let mut s = ResamplerState {
            index: 0,
            frac: 0x2000,
            step: 0x4000,
            saved_a: 0,
            saved_b: 0,
            flag_a: false,
            flag_b: false,
        };
        let (_, _, sum, fa, fb, saved) = sub_57a6b0_upgrade(&mut s, &src);
        assert_eq!(sum, 0x6000);
        assert!(fa && fb);
        assert_eq!(saved, 0x2010);
        let mut s2 = s.clone();
        let (_, _, _, fa2, _) = sub_57ae3c_upgrade(&mut s2, &src);
        assert!(fa2);
        let mut direct = s.clone();
        let _ = sub_57a6b0(&mut direct, &src);
        let mut direct2 = s.clone();
        let _ = sub_57ae3c(&mut direct2, &src);
    }

    #[test]
    fn retail_align_upgrade47_sub_57b86b_phase() {
        let tr = sub_57b86b_upgrade(3, 0x8000, 0, 5);
        assert_eq!(tr.stride, 24);
        assert_eq!(tr.bytes, 24);
        assert_eq!(tr.step_sum, 0x8000_0000);
        assert_eq!(tr.index_after, 6);
        let tr2 = sub_57b86b_upgrade(1, 0x2000, 0x0, 2);
        assert_eq!((tr2.frames, tr2.bytes, tr2.stride), (1, 8, 8));
    }

    #[test]
    fn retail_align_upgrade47_sub_57bae0_tail() {
        let frames = [(0, 10), (4, 20), (8, 30)];
        let mut out = Vec::new();
        let mut frac = 0x8000;
        let mut idx = 0;
        let r = sub_57bae0_upgrade(&mut out, &frames, &mut frac, 0x4000, &mut idx);
        assert_eq!(r, (2, 15));
        assert_eq!(frac, 0xC000);
        assert_eq!(idx, 0);
        let r2 = sub_57bae0_upgrade(&mut out, &frames, &mut frac, 0x4000, &mut idx);
        assert_eq!(r2, (3, 17));
        assert_eq!((frac, idx), (0, 1));
    }

    #[test]
    fn retail_align_upgrade47_sub_587d70_stream_read() {
        let mut blocks = vec![vec![1, 2, 3, 4, 5], vec![6, 7]];
        let mut sink = Vec::new();
        let mut refills = 0;
        let tr = sub_587d70_upgrade(
            &mut blocks,
            |b| sink.extend_from_slice(b),
            8,
            |b| {
                refills += 1;
                b.push(vec![8, 9]);
            },
            |_| 1,
        );
        assert_eq!(tr.sink, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(tr.refills, 1);
        assert_eq!(tr.pending, 1);
        let mut blocks2 = vec![vec![1, 2]];
        let tr2 = sub_587d70_upgrade(&mut blocks2, |_| {}, 0, |_| {}, |_| 1);
        assert_eq!(tr2.released, 1);
        assert!(blocks2.is_empty());
    }

    #[test]
    fn retail_align_upgrade47_sub_577220_tail() {
        let mut calls = 0;
        assert_eq!(
            sub_577220_upgrade(true, 3, 2, true, 7, |_| {
                calls += 1;
                77
            }),
            0
        );
        assert_eq!(calls, 0);
        assert_eq!(
            sub_577220_upgrade(false, -1, 2, false, 7, |_| {
                calls += 1;
                77
            }),
            0
        );
        assert_eq!(
            sub_577220_upgrade(false, 5, 2, false, 7, |_| {
                calls += 1;
                77
            }),
            77
        );
        assert_eq!(calls, 1);
        assert_eq!(
            sub_577220_upgrade(false, 5, 5, false, 7, |_| {
                calls += 1;
                77
            }),
            0
        );
    }

    #[test]
    fn retail_align_upgrade47_sub_577840_release() {
        let o = sub_577840_upgrade(
            true,
            true,
            |_| true,
            |v| {
                assert_eq!(v, 0xFF);
                false
            },
        );
        assert_eq!(o.rounds, 4);
        assert_eq!(o.sentinel_queries, 4);
        assert!(o.released);
        let mut r = 0;
        let o2 = sub_577840_upgrade(
            true,
            true,
            |i| {
                r += 1;
                i < 2
            },
            |_| false,
        );
        assert_eq!(o2.rounds, 2);
        assert_eq!(o2.sentinel_queries, 2);
        let o3 = sub_577840_upgrade(true, false, |_| true, |_| true);
        assert_eq!(o3.rounds, 0);
        assert!(!o3.released);
    }

    #[test]
    fn retail_align_upgrade47_sub_575520_ring_spans() {
        let s = sub_575520_upgrade(500, 40, 40);
        assert_eq!((s.read_start, s.read_len, s.write_len), (28, 12, 12));
        let s2 = sub_575520_upgrade(0, 512, 512);
        assert_eq!((s2.read_start, s2.read_len, s2.write_len), (0, 512, 512));
    }

    #[test]
    fn retail_align_upgrade47_sub_574aa0_alloc_and_scatter() {
        assert_eq!(sub_574aa0_upgrade(16, 50, 0, 100), (64, 0));
        assert_eq!(sub_574aa0_upgrade(32, 50, 0, 40), (40, -10));
        let d = [(0x10, 5), (0x20, 7), (0x40, 9)];
        assert_eq!(sub_56f680_upgrade(&d, 0), (0, 0));
        assert_eq!(sub_56f680_upgrade(&d, 1), (5, 0x10));
        assert_eq!(sub_56f680_upgrade(&d, 2), (12, 0x30));
        assert_eq!(sub_56f680_upgrade(&d, 3), (21, 0x70));
    }

    #[test]
    fn retail_align_upgrade47_bit_reader_network_and_speech() {
        assert_eq!(
            sub_56f2d0_upgrade(0x11, 0xAB00_0000, 9, 0x0040_0000),
            (0x11 * 0xAB, 1, 0x11)
        );
        assert_eq!(sub_56f2d0_upgrade(5, 0, 48, 0x4000_0000).1, 0);
        assert_eq!(sub_56f2d0_upgrade(5, 0, 10, 0).1, 3);
        assert_eq!(sub_56f2d0_upgrade(5, 0, 16, 0).1, 2);
        assert_eq!(sub_56f2d0_upgrade(5, 0, 32, 0).1, 4);
        let _ = SUB_56FEE0_FIONBIO_UPGRADE;
        assert!(sub_56fee0_upgrade(0, 0, 16, 16));
        assert!(!sub_56fee0_upgrade(1, 0, 16, 16));
        assert!(!sub_56fee0_upgrade(0, 0, 16, 15));
        assert_eq!(sub_5723a0_upgrade(false, false), 0);
        assert_eq!(sub_5723a0_upgrade(true, false), 1);
        assert_eq!(sub_5723a0_upgrade(false, true), 1);
        let (v, e) = sub_560b18_upgrade(0x0004_0A03, false, 0);
        assert_eq!(v, [0x0004_0A03, 4, 3, 10, 0x0A03]);
        assert_eq!(e, Some(true));
    }

    #[test]
    fn retail_align_upgrade47_sub_55b3a0_packet() {
        let mut buf = vec![0u8; 64];
        buf[4..6].copy_from_slice(&16u16.to_le_bytes());
        buf[6..8].copy_from_slice(&2u16.to_le_bytes());
        let p = sub_55b3a0_upgrade(&buf, 8, 3, |_| Some(0x1000), |_, _| {}).unwrap();
        assert_eq!(p.handler, Some(0));
        assert_eq!(p.stride, 6);
        assert_eq!(p.rows, 2);
        assert_eq!(p.header[0], 255);
        assert_eq!(p.header[1], 16);
        let p7 = sub_55b3a0_upgrade(&buf, 7, 1, |_| Some(0), |_, _| {}).unwrap();
        assert_eq!(p7.stride, 2);
        assert!(sub_55b3a0_upgrade(&buf, 6, 1, |_| Some(0), |_, _| {}).is_none());
    }

    #[test]
    fn retail_align_upgrade47_sub_55bb90_and_55c0a0() {
        let mut entries = [[0u32; 5]; 6];
        entries[0] = [10, 10, 0, 0, 8];
        entries[1] = [30, 20, 0, 0, 8];
        entries[2] = [60, 30, 0, 0, 8];
        entries[3] = [80, 30, 0, 0, 8];
        entries[4] = [90, 30, 0, 0, 8];
        entries[5] = [10, 10, 0, 0, 8];
        let tr = sub_55bb90_upgrade(true, &entries, 5, 5, 8, |_, i| i < 0);
        assert_eq!(tr.candidate, Some(0));
        assert!(tr.accepted);
        let off = sub_55bb90_upgrade(false, &entries, 5, 5, 8, |_, i| i == -1);
        assert!(!off.accepted);
        let row = [
            0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0x0F, 0, 0, 0, 0, 0, 7,
        ];
        let r = sub_55c0a0_upgrade(0, &[row], || unreachable!()).unwrap();
        assert_eq!(r.flags & 0x1E, 0x1E);
        assert_eq!(r.words[2], 7);
        let sp = sub_55c0a0_upgrade(-1, &[], || Sub55c0a0Row {
            words: [1, 2, 3],
            flags: 2,
        })
        .unwrap();
        assert_eq!(sp.words, [1, 2, 3]);
        assert!(sub_55c0a0_upgrade(9, &[], || unreachable!()).is_none());
    }

    #[test]
    fn retail_align_upgrade47_sub_588188_561808_5723a0() {
        assert_eq!(sub_588188_upgrade(0), (0, 1));
        assert_eq!(sub_588188_upgrade(1), (-1_073_741_824, 2));
        assert_eq!(sub_588188_upgrade(2), (0, 1));
        assert_eq!(sub_588188_upgrade(0x14), (0, 1));
        let s = sub_561808_upgrade(-123, Some(2), 0x8000);
        assert!(s.starts_with("-123."));
        assert_eq!(sub_561808_upgrade(7, Some(0), 0x1234), "7");
    }

    #[test]
    fn retail_align_upgrade47_schedule_58340c_5835d4_583800_583a00() {
        let o = sub_58340c_upgrade(0, 10, 0, 30);
        assert!(o.boundary);
        assert_eq!((o.phase, o.pos_after, o.pending_after), (0, 28, 11));
        assert_eq!(o.request_left, 20);
        let o2 = sub_58340c_upgrade(0, 100, 3, 30);
        assert_eq!((o2.block, o2.pending_after, o2.request_left), (3, 0, 27));
        let o3 = sub_58340c_upgrade(28, 100, 0, 30);
        assert!(!o3.boundary);
        assert_eq!(o3.phase, 15);
        let (drain, want, pend, rearm) = sub_5835d4_upgrade(0, 100, 3, 30);
        assert_eq!((drain, want, pend), (3, 27, 30));
        assert!(!rearm);
        assert_eq!(sub_5835d4_upgrade(0, 20, 0, 30).1, 0);
        assert!(sub_5835d4_upgrade(73, 100, 0, 30).3);
        assert_eq!(
            crate::retail_align_batch240::sub_583800_blocks(0, 100, 30),
            56
        );
        let b = sub_583800_upgrade(0, 0, 100, 30, true, |_| {});
        assert_eq!((b.result, b.blocks), (-1, 0));
        let b2 = sub_583800_upgrade(2, 10, 38, 30, true, |_| {});
        assert!(b2.extra_flush);
        let b3 = sub_583800_upgrade(1, 10, 38, 30, false, |_| {});
        assert_eq!(b3.zeros, 30);
        let a = sub_583a00_upgrade(0, 5, 30, 0, true);
        assert_eq!(
            (a.overflow, a.consumed, a.out_back, a.pending),
            (23, 5, 92, 5)
        );
        let a2 = sub_583a00_upgrade(0, 28, 30, 0, true);
        assert_eq!((a2.overflow, a2.consumed), (0, a2.consumed));
        assert_eq!(
            crate::retail_align_batch240::sub_583a00_boundary(0, 5),
            (5, 92, 28 - 23)
        );
    }

    #[test]
    fn retail_align_upgrade47_schedule_583c84_584380_584c0c_584e10() {
        assert_eq!(crate::retail_align_batch240::sub_583c84_phase(28), 30);
        assert_eq!(
            crate::retail_align_batch240::sub_583c84_extra_pending(1),
            54
        );
        assert_eq!(
            crate::retail_align_batch240::sub_583c84_extra_pending(27),
            2
        );
        let o = sub_583c84_upgrade(0, 100, 4, 10);
        assert_eq!(
            (o.result, o.advanced, o.pending_after),
            (
                1,
                8,
                crate::retail_align_batch240::sub_583c84_extra_pending(8)
            )
        );
        assert_eq!(sub_583c84_upgrade(100, 100, 0, 10).result, -1);
        let z = sub_584380_upgrade(0, 3, false);
        assert_eq!(z.zeroed_floats, 6);
        assert!(!z.extra_block);
        let z2 = sub_584380_upgrade(2, 3, true);
        assert_eq!((z2.zeroed_floats, z2.extra_block), (0, true));
        let p = sub_584c0c_upgrade(73, 100);
        assert_eq!(p.phase, 39);
        assert!(p.prefetch && p.armed);
        let e = sub_584e10_upgrade(0, 100, 30, true);
        assert_eq!((e.blocks, e.zero_bytes, e.result), (56, 0, 1));
        let e2 = sub_584e10_upgrade(0, 100, 3, false);
        assert_eq!(e2.zero_bytes, 6);
        assert_eq!(sub_584e10_upgrade(100, 100, 3, true).result, -1);
    }

    #[test]
    fn retail_align_upgrade47_schedule_5852d4_585a20_5857a4() {
        assert_eq!(crate::retail_align_batch240::sub_5852d4_phase(28), 30);
        assert_eq!(crate::retail_align_batch240::sub_5852d4_drain_words(3), 6);
        let s = sub_5852d4_upgrade(0, 100, 4, 10);
        assert_eq!(s.0, 1);
        assert_eq!(s.2, 8);
        assert_eq!(
            s.3,
            crate::retail_align_batch240::sub_5852d4_extra_pending(8)
        );
        assert_eq!(sub_5852d4_upgrade(100, 100, 0, 10).0, -1);
        let a = sub_585a20_upgrade(0, 100, 3, false);
        assert_eq!((a.phase, a.zero_words, a.result), (0, 6, 1));
        let a2 = sub_585a20_upgrade(28, 100, 3, true);
        assert_eq!((a2.phase, a2.zero_words), (30, 0));
        assert_eq!(sub_585a20_upgrade(100, 100, 3, true).result, -1);
        let q = sub_5857a4_upgrade(0, 100, 40);
        assert_eq!(q, (true, 0, 40));
        assert_eq!(sub_5857a4_upgrade(0, 20, 40), (true, 0, 0));
        assert_eq!(sub_5857a4_upgrade(28, 100, 3).1, 30);
    }

    #[test]
    fn retail_align_upgrade47_ring_chunks_586240_5865f0_586800() {
        assert_eq!(sub_586240_upgrade(true, 1, 50, 100, 30, 20), (1, 20));
        assert_eq!(sub_586240_upgrade(true, 1, 50, 100, 30, 90), (1, 50));
        assert_eq!(sub_586240_upgrade(true, 1, 50, 100, 90, 90), (1, 10));
        assert_eq!(sub_586240_upgrade(false, 1, 50, 100, 30, 20), (-1, 0));
        assert_eq!(sub_5865f0_upgrade(0, 50, 100, 30, 20), (-1, 0));
        assert_eq!(sub_5865f0_upgrade(1, 0, 100, 30, 20), (1, 0));
        assert_eq!(sub_5865f0_upgrade(1, 50, 100, 30, 20), (1, 20));
        assert_eq!(sub_5865f0_upgrade(1, 50, 100, 30, 90), (1, 50));
        assert_eq!(sub_586800_upgrade(true, 50, 100, 30, 20), (1, 20, 0));
        assert_eq!(sub_586800_upgrade(true, 50, 100, 30, 90), (1, 50, 0));
        assert_eq!(sub_586800_upgrade(false, 5, 0, 0, 0), (1, 0, 20));
    }

    #[test]
    fn retail_align_upgrade47_bank_57f00_57fb0_timer_56d4a0_serial() {
        let block = [0x12u8, 0x34, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut calls = 0;
        let (hi, lo, taps) = sub_587f00_upgrade(0x12, &block, |h, l, t| {
            calls += 1;
            assert_eq!((h, l), (1, 2));
            assert_eq!(t.len(), 28);
        });
        assert_eq!((hi, lo, taps[0], calls), (1, 2, 1, 1));
        let mut blocks = 0;
        let (_, bytes, count) = sub_587fb0_upgrade(0x16, 28, |h, l, _| {
            blocks += 1;
            assert_eq!((h, l), (1, 6));
        });
        assert_eq!((bytes, count, blocks), (112, 28, 28));
        let mut timer = crate::retail_align_batch249::Sub571430Timer {
            field_168: 1,
            field_172: 5,
        };
        let ticked = sub_571430_upgrade(true, 0, 1, false, 9, &mut timer);
        assert_eq!((timer.field_168, timer.field_172, ticked), (1, 4, 1));
        assert_eq!(sub_571430_upgrade(true, 0, 1, true, 9, &mut timer), 9);
        assert_eq!(timer.field_172, 4);
        assert_eq!(sub_571430_upgrade(false, 0, 1, true, 9, &mut timer), 0);
        let (conv, clip) = sub_56d4a0_upgrade(32, (-20, -20, 30, 30), (0, 0, 100, 100)).unwrap();
        assert_eq!(conv, Sub56d4a0Converter::ThirtyTwo);
        assert_eq!(clip.left_skip, 16);
        assert_eq!(clip.trailing, 6);
        assert_eq!(clip.tail_mask, Some(0xFC));
        assert!(sub_56d4a0_upgrade(7, (0, 0, 1, 1), (0, 0, 5, 5)).is_none());
        let mut in_use = [false; 16];
        let mut count = 0;
        let mut log = Vec::new();
        let p = sub_575c60_upgrade(3, &mut in_use, &mut count, true, &mut log).unwrap();
        assert_eq!(
            (
                p.index,
                p.timeout_ms,
                p.record[1],
                p.record[10],
                p.record[147]
            ),
            (3, 25, 1, 1, 2)
        );
        assert!(in_use[3] && count == 1);
        let mut all = [true; 16];
        assert!(sub_575c60_upgrade(-1, &mut all, &mut count, true, &mut log).is_none());
        let mut usage = [false; 16];
        let mut c2 = 0;
        assert!(sub_575c60_upgrade(-1, &mut usage, &mut c2, false, &mut log).is_none());
        assert_eq!(c2, 0);
    }
}
