//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade19.md`.
//!
//! Every row covered here has a retail address at least `0x004D0000`.  The
//! models were re-derived from the Hex-Rays bodies in
//! `re/decompiled/all/*.c` and the actual x86 instruction stream of the
//! retail image (image base `0x400000`).  Where the earlier partial rows only
//! kept the arithmetic visible in the C output, these models pin down the
//! register-only arguments, critical-section/callback ordering, real `EAX`
//! return values, and the state transitions that were missing.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

use std::collections::VecDeque;

// ---------------------------------------------------------------------------
// 0x00576330 / 0x005761E0 / 0x00575E40 / 0x005763C0 / 0x005764B0:
// 512-byte packet queue window helpers
// ---------------------------------------------------------------------------

/// State of the two queue fields updated by `sub_576330`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576Row {
    pub field_12: i32,
    pub field_16: i32,
}

/// `sub_576330` @ `0x00576330`.
///
/// Disassembly: create `dword_5C79B0` with `sub_555490(a3)` (ECX) when null,
/// `EnterCriticalSection`, call `sub_576250(a1, a2, a3, a4)` with
/// `EAX=a1 EDX=a2 ECX=a3 EBX=a4`, then on a non-zero delta update the row at
/// `dword_A11EB0[a1]`: `+16 -= delta`, `+12 = (+12 + delta) & 0x1FF`, call
/// `sub_5754D0(a1, 1)`, leave the section and return the delta.  A zero delta
/// leaves the row untouched and returns 0.
pub fn sub_576330_upgrade(
    lock: &mut Option<u32>,
    row: &mut Sub576Row,
    a1: u32,
    a2: i32,
    a3: u32,
    a4: u32,
    mut create_lock: impl FnMut(u32) -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    mut work: impl FnMut(u32, i32, u32, u32) -> i32,
    mut notify: impl FnMut(u32, i32),
) -> i32 {
    let id = match *lock {
        Some(v) => v,
        None => {
            let v = create_lock(a3);
            *lock = Some(v);
            v
        }
    };
    enter(id);
    let delta = work(a1, a2, a3, a4);
    let result = if delta != 0 {
        row.field_16 = row.field_16.wrapping_sub(delta);
        row.field_12 = row.field_12.wrapping_add(delta) & 0x1ff;
        notify(a1, 1);
        delta
    } else {
        0
    };
    leave(id);
    result
}

/// `sub_5761E0` @ `0x005761E0`.
///
/// Create `dword_5C79B0` via `sub_555490(ECX=a2)` when null, enter it, and when
/// `sub_5759B0(a1)` is true return `512 - *(row + 0x564)`; otherwise return 0.
/// The critical section is left on both paths.
pub fn sub_5761e0_upgrade(
    lock: &mut Option<u32>,
    a1: u32,
    a2: u32,
    mut create_lock: impl FnMut(u32) -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    mut valid: impl FnMut(u32) -> bool,
    field_564: i32,
) -> i32 {
    let id = match *lock {
        Some(v) => v,
        None => {
            let v = create_lock(a2);
            *lock = Some(v);
            v
        }
    };
    enter(id);
    let result = if valid(a1) { 512 - field_564 } else { 0 };
    leave(id);
    result
}

/// `sub_575E40` @ `0x00575E40`.
///
/// Under the same global lock: `sub_5759B0(a1)` and then the nested
/// `sub_5761E0(a1)` (EAX=a1) must report at least `a2`; only then
/// `sub_575F00(EAX=a1, EDX=a2)` is called and its result returned.  All other
/// paths return 0 after leaving the critical section.
pub fn sub_575e40_upgrade(
    lock: &mut Option<u32>,
    a1: u32,
    a2: i32,
    a3: u32,
    mut create_lock: impl FnMut(u32) -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    mut valid: impl FnMut(u32) -> bool,
    mut remaining: impl FnMut(u32) -> i32,
    mut take: impl FnMut(u32, i32) -> i32,
) -> i32 {
    let id = match *lock {
        Some(v) => v,
        None => {
            let v = create_lock(a3);
            *lock = Some(v);
            v
        }
    };
    enter(id);
    let result = if valid(a1) && remaining(a1) >= a2 {
        take(a1, a2)
    } else {
        0
    };
    leave(id);
    result
}

/// `sub_5763C0` @ `0x005763C0`.
///
/// The real gate is a wait loop, not a rejection: after creating/entering the
/// lock and testing `sub_5759B0(a1)`, it reloads `*(dword_A11EB0[a1] + 16)` and
/// calls `sub_546790(0)` until `a2 <= row+16`; only then it calls
/// `sub_576330(a1, a2, ..., a4)` and returns that value.  An invalid row
/// leaves the lock and returns 0.
pub fn sub_5763c0_upgrade(
    lock: &mut Option<u32>,
    a1: u32,
    a2: i32,
    a3: u32,
    a4: u32,
    mut create_lock: impl FnMut(u32) -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    mut valid: impl FnMut(u32) -> bool,
    mut row_ready: impl FnMut(u32) -> i32,
    mut sleep: impl FnMut(u32),
    mut work: impl FnMut(u32, i32, u32, u32) -> i32,
) -> i32 {
    let id = match *lock {
        Some(v) => v,
        None => {
            let v = create_lock(a3);
            *lock = Some(v);
            v
        }
    };
    enter(id);
    let result = if valid(a1) {
        while a2 > row_ready(a1) {
            sleep(0);
        }
        work(a1, a2, a3, a4)
    } else {
        0
    };
    leave(id);
    result
}

/// `sub_5764B0` @ `0x005764B0`.
///
/// Register arguments: `EAX=a1` (row index), `EDX=ready_at`, `ECX=delta`
/// added once to `dword_9E6D50` to form a fixed deadline, `EBX=forward_arg`.
/// With `sub_5759B0(a1)` true it loops while `ready_at > row+16` **and**
/// `deadline > dword_9E6D50`, sleeping with `sub_546790(0)` and reloading the
/// row each round.  Afterwards it always calls `sub_576330(a1, ready_at, ..)`
/// (even when the deadline expired first) and returns its result.  The sleep
/// closure returns the updated global clock `dword_9E6D50`.
pub fn sub_5764b0_upgrade(
    a1: u32,
    ready_at: i32,
    deadline_delta: i32,
    forward_arg: u32,
    mut valid: impl FnMut(u32) -> bool,
    mut row_ready: impl FnMut(u32) -> i32,
    now: &mut i32,
    mut sleep: impl FnMut(u32) -> i32,
    mut work: impl FnMut(u32, i32, u32) -> i32,
) -> i32 {
    if !valid(a1) {
        return 0;
    }
    let deadline = now.wrapping_add(deadline_delta);
    while ready_at > row_ready(a1) && deadline > *now {
        *now = sleep(0);
    }
    work(a1, ready_at, forward_arg)
}

// ---------------------------------------------------------------------------
// 0x00576AD0 / 0x005777B0 / 0x005771D0: retry-counted completion callbacks
// ---------------------------------------------------------------------------

/// Block state for `sub_576AD0` (offsets +0x14/+0x20/+0x28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576ad0Block {
    pub self_ptr: u32,
    pub object_ptr: u32,
    pub counter_28: i32,
}

/// Object state for `sub_576AD0` (`*(object + 0x20)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576ad0Object {
    pub field_20: i32,
}

/// `sub_576AD0` @ `0x00576AD0`.
///
/// `--[a1+0x28]`; when it reaches zero the `[a1+0x20]` callback is invoked
/// with `ECX = [a1+0x14]` (the object) and its EAX is stored back into
/// `[a1+0x28]`.  A zero retry or a false virtual `[object.vtable+8](a1,object)`
/// calls `sub_576660(object, forward_arg)` and returns 1.  Otherwise it
/// decrements `[object+0x20]` and only calls `sub_5765F0(object, 0)` when the
/// **old** value was `<= 0` (the `test edx,edx; jle` branch) and returns 1.
pub fn sub_576ad0_upgrade(
    block: &mut Sub576ad0Block,
    object: &mut Sub576ad0Object,
    forward_arg: u32,
    mut retry: impl FnMut(u32) -> i32,
    mut object_ok: impl FnMut(u32, u32) -> bool,
    mut teardown_660: impl FnMut(u32, u32),
    mut teardown_5f0: impl FnMut(u32, i32),
) -> i32 {
    block.counter_28 = block.counter_28.wrapping_sub(1);
    if block.counter_28 == 0 {
        block.counter_28 = retry(block.object_ptr);
    }
    if block.counter_28 == 0 || !object_ok(block.self_ptr, block.object_ptr) {
        teardown_660(block.object_ptr, forward_arg);
        return 1;
    }
    let old = object.field_20;
    object.field_20 = old.wrapping_sub(1);
    if old > 0 {
        return 1;
    }
    teardown_5f0(block.object_ptr, 0);
    1
}

/// Block state for `sub_5771D0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5771d0Block {
    pub self_ptr: u32,
    pub cooldown_8: i32,
}

/// Queue object at `EDX` of `sub_5771D0`: `[0]=item`, `[+4]=remaining`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5771d0Queue {
    pub item: u32,
    pub remaining: i32,
}

/// `sub_5771D0` @ `0x005771D0`.
///
/// The cooldown at `a1+8` is decremented only when positive; if it is still
/// positive the function returns 1.  With `a2[1] > 0` it pops one item,
/// decrements the count, and calls `sub_576D20(EAX=a1, EDX=item)`.  On a zero
/// exchange result the assembly writes zero to `a2[1]` (`mov [ecx+4], eax`),
/// i.e. it clears the *remaining queue count* — not a field of the item.  It
/// always returns 1.
pub fn sub_5771d0_upgrade(
    block: &mut Sub5771d0Block,
    queue: &mut Sub5771d0Queue,
    mut exchange: impl FnMut(u32, u32) -> bool,
) -> i32 {
    if block.cooldown_8 > 0 {
        block.cooldown_8 -= 1;
    }
    if block.cooldown_8 > 0 {
        return 1;
    }
    if queue.remaining <= 0 {
        return 1;
    }
    let item = queue.item;
    queue.remaining -= 1;
    if !exchange(block.self_ptr, item) {
        queue.remaining = 0;
    }
    1
}

/// Block state for `sub_5777B0` (+0x14/+0x20/+0x28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5777b0Block {
    pub self_ptr: u32,
    pub object_ptr: u32,
    pub counter_28: i32,
}

/// Object state for `sub_5777B0` (+0x14/+0x28/+0x34).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5777b0Object {
    pub ctx_14: u32,
    pub counter_28: i32,
    pub timer_34: i32,
}

/// `sub_5777B0` @ `0x005777B0`.
///
/// Same retry gate as `sub_576AD0`, but success instead increments
/// `[object+0x34]`, registers the `sub_5771D0` timer callback for
/// `object+0x54` with the new counter value (`sub_56E5E0`), and decrements
/// `[object+0x28]`.  Only when the old value was `<= 0` does it send the
/// `0xFB` message via `sub_576DA0(EAX=object+0x14, EDX=object, EBX=0xFB)`.
/// A failed retry or object check runs `sub_576F20(object, forward_arg)`.
pub fn sub_5777b0_upgrade(
    block: &mut Sub5777b0Block,
    object: &mut Sub5777b0Object,
    forward_arg: u32,
    mut retry: impl FnMut(u32) -> i32,
    mut object_ok: impl FnMut(u32, u32) -> bool,
    mut teardown: impl FnMut(u32, u32),
    mut register_timer: impl FnMut(u32, i32),
    mut send_fb: impl FnMut(u32, u32, u8),
) -> i32 {
    block.counter_28 = block.counter_28.wrapping_sub(1);
    if block.counter_28 == 0 {
        block.counter_28 = retry(block.object_ptr);
    }
    if block.counter_28 == 0 || !object_ok(block.self_ptr, block.object_ptr) {
        teardown(block.object_ptr, forward_arg);
        return 1;
    }
    object.timer_34 = object.timer_34.wrapping_add(1);
    register_timer(block.object_ptr, object.timer_34);
    let old = object.counter_28;
    object.counter_28 = old.wrapping_sub(1);
    if old > 0 {
        return 1;
    }
    send_fb(object.ctx_14, block.object_ptr, 0xfb);
    1
}

// ---------------------------------------------------------------------------
// 0x00576CB0 / 0x00576D20 / 0x00576DA0: sequence header and exchanges
// ---------------------------------------------------------------------------

/// `sub_576CB0` @ `0x00576CB0`.
///
/// Register/stack arguments: `EAX=a1` (18-byte header), `EDX=a2` (object),
/// `ECX=a3` (byte), `EBX=a4` (context), stack `a5`.
/// With `a5 != 0`: `sub_56E610(object+0x54)` locks, the dword at
/// `object+0x2C` is read and incremented, the old value is stored at
/// `a1+4`, `sub_56E630` unlocks, `a1+8 = -1`, and `a1+14 = (old low byte) &
/// 0x7F`.  With `a5 == 0` the assembly only writes `a1+14 = 0xFC` (it does not
/// touch `a1+4`/`a1+8`, so a fresh zeroed header keeps them zero).  Both paths
/// write `a1+12 = 0xFE`, `a1+13 = a3`, and return
/// `sub_548660(EAX=a4, EDX=a1+18, len=a5, tag=a3)`.
pub fn sub_576cb0_upgrade(
    header: &mut [u8; 18],
    a2: u32,
    a3: u8,
    a4: u32,
    a5: i32,
    seq: &mut i32,
    mut lock: impl FnMut(u32),
    mut unlock: impl FnMut(u32),
    mut emit: impl FnMut(u32, &[u8; 18], i32, u8) -> i32,
) -> i32 {
    if a5 != 0 {
        lock(a2);
        let old = *seq;
        *seq = old.wrapping_add(1);
        header[4..8].copy_from_slice(&(old as u32).to_le_bytes());
        unlock(a2);
        header[8..12].copy_from_slice(&0xffff_ffffu32.to_le_bytes());
        header[14] = ((old as u32) & 0xff) as u8 & 0x7f;
    } else {
        header[14] = 0xfc;
    }
    header[12] = 0xfe;
    header[13] = a3;
    let snapshot = *header;
    emit(a4, &snapshot, a5, a3)
}

/// Target descriptor for `sub_576D20` (`EDX` points at `{object, transport}`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576d20Target {
    pub descriptor_ptr: u32,
    pub object_ptr: u32,
    pub transport_ptr: u32,
    pub word_50: u16,
}

/// `sub_576D20` @ `0x00576D20`.
///
/// `EAX=a1` (packet buffer), `EDX=a2` (target descriptor).
/// `a1[15] = sub_576C80(a2)` (a byte), expected length = `a1[13] + 6`;
/// `sub_576C20(a1+12, expected)` fills the two checksum bytes at `a1+16/17`;
/// the transport callback `[*(a2+4)+0x18](EAX=*a2, EDX=a1+12)` returns the
/// reply length.  If it equals the expected length the dword at `a1+8` is
/// `(high16(expected) ^ high16(reply_len)) | word[*a2+0x32]` (high16 is zero
/// on the equal path) and the return is 1; otherwise `a1+8 = 0` and the
/// return is 0.
pub fn sub_576d20_upgrade(
    header: &mut [u8],
    target: Sub576d20Target,
    mut checksum: impl FnMut(u32) -> u8,
    mut fill_checksum: impl FnMut(&mut [u8], usize),
    mut transport: impl FnMut(u32, &mut [u8]) -> i32,
) -> i32 {
    header[15] = checksum(target.descriptor_ptr);
    let expected = header[13] as usize + 6;
    let expected_u32 = expected as u32;
    fill_checksum(&mut header[12..], expected);
    let reply = transport(target.object_ptr, &mut header[12..12 + expected]);
    if reply as u32 == expected_u32 {
        let stored = (expected_u32 & 0xffff_0000)
            ^ (((reply as u32) & 0xffff_0000) | u32::from(target.word_50));
        header[8..12].copy_from_slice(&stored.to_le_bytes());
        1
    } else {
        header[8..12].copy_from_slice(&0u32.to_le_bytes());
        0
    }
}

/// Target descriptor for `sub_576DA0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576da0Target {
    pub descriptor_ptr: u32,
    pub object_ptr: u32,
    pub transport_ptr: u32,
    pub word_48: u16,
}

/// `sub_576DA0` @ `0x00576DA0`.
///
/// `EAX=a1` (packet buffer), `EDX=a2` (target descriptor), `EBX=value`.
/// Writes the six-byte message at `a1+12`: `FE, 00, value, checksum`, then
/// `sub_576C20(a1+12, 6)` fills `a1+16/17`.  The transport returns the reply
/// length; only a 6-byte reply sets EAX=1.  The stored dword at `a1+8` is
/// `word[*a2+0x30]` when the reply is 6 and `value <= 0x7F`, else 0 (notably
/// a 6-byte reply with `value > 0x7F` still returns 1 while storing zero).
pub fn sub_576da0_upgrade(
    header: &mut [u8],
    value: u8,
    target: Sub576da0Target,
    mut checksum: impl FnMut(u32) -> u8,
    mut fill_checksum: impl FnMut(&mut [u8], usize),
    mut transport: impl FnMut(u32, &mut [u8]) -> i32,
) -> i32 {
    header[12] = 0xfe;
    header[13] = 0;
    header[14] = value;
    header[15] = checksum(target.descriptor_ptr);
    fill_checksum(&mut header[12..], 6);
    let reply = transport(target.object_ptr, &mut header[12..18]);
    if reply == 6 {
        let stored = if value <= 0x7f {
            u32::from(target.word_48)
        } else {
            0
        };
        header[8..12].copy_from_slice(&stored.to_le_bytes());
        1
    } else {
        header[8..12].copy_from_slice(&0u32.to_le_bytes());
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005766A0: marker / length framed packet parser
// ---------------------------------------------------------------------------

/// Parser context for `sub_5766A0`: `object` supplies `[0x28]`, the helper at
/// `ctx+4` supplies `[0x1F]`, `ctx+8` is max_len and `ctx+13` is the flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5766a0Ctx {
    pub object_timer_28: i32,
    pub max_len: u32,
    pub scan_enabled: bool,
    pub flag_0d: u8,
}

/// Value written by `0x004FB9C0` into `dword_5C5790` (`mov dword_5C5790, 3200`).
pub const SUB_5766A0_RESET_TIMER: i32 = 3200;

/// `sub_5766A0` @ `0x005766A0` (`EAX=ctx, ECX=len, EBX=buf`).
///
/// Scans to the first `0xFE` only when helper byte `[0x1F] == 0`.  No marker
/// returns the full input length.  A marker needs 4 header bytes; the size
/// byte (also the type tag) above `ctx.max_len` advances 1 for `0xFE` and 2
/// for anything else.  A frame that does not fit returns the marker offset;
/// a failed validator (`sub_576540(buf+offset, size+4)`) returns offset+2.
/// On success: if `[object+0x28] != 0` it is set to `dword_5C5790 = 3200` and
/// `ctx+13` becomes 1; tag `0xFF` calls `sub_576660(ctx)`, a non-zero tag
/// calls `sub_56F930(object, payload, tag)`, tag zero calls nothing; the
/// returned value is `offset + size + 4`.
pub fn sub_5766a0_upgrade(
    ctx: &mut Sub5766a0Ctx,
    buf: &[u8],
    mut validate: impl FnMut(&[u8]) -> bool,
    mut on_full: impl FnMut(&mut Sub5766a0Ctx),
    mut on_entry: impl FnMut(&mut Sub5766a0Ctx, u8, &[u8]),
) -> u32 {
    let len = buf.len() as u32;
    let mut off = 0usize;
    if ctx.scan_enabled {
        while off < buf.len() && buf[off] != 0xfe {
            off += 1;
        }
    }
    if off >= buf.len() || buf[off] != 0xfe {
        return len;
    }
    if off + 4 > buf.len() {
        return off as u32;
    }
    let size = buf[off + 1] as u32;
    if size > ctx.max_len {
        return (off as u32) + if size == 0xfe { 1 } else { 2 };
    }
    let total = off + 4 + size as usize;
    if total > buf.len() {
        return off as u32;
    }
    let frame_len = total - off;
    if !validate(&buf[off..total]) {
        return (off as u32) + 2;
    }
    if ctx.object_timer_28 != 0 {
        ctx.object_timer_28 = SUB_5766A0_RESET_TIMER;
        ctx.flag_0d = 1;
    }
    if size == 0xff {
        on_full(ctx);
    } else if size != 0 {
        on_entry(ctx, size as u8, &buf[off + 4..total]);
    }
    let _ = frame_len;
    total as u32
}

// ---------------------------------------------------------------------------
// 0x00574D10 / 0x00574D80: string assembly before sub_5751A0
// ---------------------------------------------------------------------------

/// `sub_574D10` @ `0x00574D10` (`EAX=a1, EDX=a2`).
///
/// Calls `sub_574CD0(a1, a2)`, copies the literal `"ATD"` and appends the
/// `a2` string, then calls `sub_5751A0(EAX=a1, EDX=joined, EBX=1)` and
/// returns its boolean.  The decompiler's `~strlen` / first-dword values are
/// the stack text's own contents read by `sub_5751A0`; the assembly computes
/// no length complement before the call.
pub fn sub_574d10_upgrade(
    a1: u32,
    a2: &str,
    mut before: impl FnMut(u32, &str),
    mut submit: impl FnMut(u32, &str, i32) -> i32,
) -> i32 {
    before(a1, a2);
    let mut text = String::from("ATD");
    text.push_str(a2);
    submit(a1, &text, 1)
}

/// `sub_574D80` @ `0x00574D80` (`EAX=a1, EDX=a2, EBX=a3, ECX=flag`).
///
/// Calls `sub_574CD0(a1, a3)`, copies prefix `a3`, appends `"T"` when flag
/// (`ECX`) is non-zero or `"P"` when it is zero, then appends suffix `a2` and
/// calls `sub_5751A0(EAX=a1, EDX=joined, EBX=1)`.
pub fn sub_574d80_upgrade(
    a1: u32,
    a2: &str,
    a3: &str,
    flag: bool,
    mut before: impl FnMut(u32, &str),
    mut submit: impl FnMut(u32, &str, i32) -> i32,
) -> i32 {
    before(a1, a3);
    let mut text = String::from(a3);
    text.push(if flag { 'T' } else { 'P' });
    text.push_str(a2);
    submit(a1, &text, 1)
}

// ---------------------------------------------------------------------------
// 0x00549D80 / 0x0054933C / 0x0054A560: RPC / startup / rate helpers
// ---------------------------------------------------------------------------

/// One 44-byte request slot of the container used by `sub_549D80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549d80Node {
    pub id: i32,
    pub used: u32,
    pub limit: u32,
    pub remaining: u32,
}

/// `sub_549D80` @ `0x00549D80`.
///
/// Container index: the dword read at `table[selector]` is arithmetic-shifted
/// right 24 (`mov eax, ds:unk_9E7041[eax]; sar eax, 18h`) and indexes
/// `dword_9E6FC4`.  The loop below that consumes `amount` against the head
/// node: if amount exceeds `remaining` it keeps the excess in `carry`,
/// otherwise clamps; updates `used += take` and `remaining -= take`; when
/// `used >= limit` (unsigned) it reports `id` via `sub_549CD8(id)`, which
/// compacts that record out of the container (modeled by popping the head).
/// A non-zero carry continues against the compacted head.  The function is
/// void.
pub fn sub_549d80_upgrade(
    nodes: &mut VecDeque<Sub549d80Node>,
    amount: u32,
    mut on_limit: impl FnMut(i32),
) {
    let mut a2 = amount;
    loop {
        let Some(front) = nodes.front_mut() else {
            return;
        };
        let carry;
        let take;
        if a2 > front.remaining {
            carry = a2 - front.remaining;
            take = front.remaining;
        } else {
            carry = 0;
            take = a2;
        }
        front.used = front.used.wrapping_add(take);
        front.remaining = front.remaining.wrapping_sub(take);
        let reached = front.used >= front.limit;
        let id = front.id;
        if reached {
            on_limit(id);
            nodes.pop_front();
        }
        if carry == 0 {
            return;
        }
        if take == 0 {
            return;
        }
        a2 = carry;
    }
}

/// Table-index step of `sub_549D80`: load the little-endian dword at
/// `table[selector]` and arithmetic-shift it right by 24.
pub fn sub_549d80_table_index(selector: u32, table: &[u8]) -> Option<usize> {
    let start = selector as usize;
    let raw = table.get(start..start + 4)?;
    let word = i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
    let index = word >> 24;
    if index < 0 {
        None
    } else {
        Some(index as usize)
    }
}

/// Globals used by `sub_54933C`; the fifth field is `dword_5C39C4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub54933cState {
    pub flag_63: u8,
    pub flag_60: u8,
    pub flag_61: u8,
    pub dword_68: u32,
    pub dword_5c39c4: u32,
}

/// `sub_54933C` @ `0x0054933C`.
///
/// Clears `byte_9E6D63`, then calls `sub_54DC20(EAX=0x8200, EDX=1, ECX=0,
/// EBX=0)`.  On success it spins on `sub_546790(0)` until `byte_9E6D63 != 0`.
/// On failure it conditionally clears `byte_9E6D60` and calls `sub_5487C0`,
/// conditionally calls `sub_54DCB0` and clears `byte_9E6D61`, and zeroes
/// `dword_9E6D68`.  Both paths call `sub_549068`, set `dword_5C39C4 = 0`
/// and return **`dword_9E6D68`** (not a tail-call value and not 31).
pub fn sub_54933c_upgrade(
    state: &mut Sub54933cState,
    mut poll: impl FnMut(&mut Sub54933cState, u32, u32, u32, u32) -> i32,
    mut sleep: impl FnMut(&mut Sub54933cState, u32),
    mut reinit_60: impl FnMut(&mut Sub54933cState),
    mut teardown_61: impl FnMut(&mut Sub54933cState),
    mut finalize: impl FnMut(&mut Sub54933cState),
) -> u32 {
    state.flag_63 = 0;
    if poll(state, 0x8200, 1, 0, 0) != 0 {
        while state.flag_63 == 0 {
            sleep(state, 0);
        }
    } else {
        if state.flag_60 != 0 {
            state.flag_60 = 0;
            reinit_60(state);
        }
        if state.flag_61 != 0 {
            teardown_61(state);
            state.flag_61 = 0;
        }
        state.dword_68 = 0;
    }
    finalize(state);
    state.dword_5c39c4 = 0;
    state.dword_68
}

/// Output triple of `sub_54A560` (three dwords at `EDX`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub54a560Out {
    pub field0: i32,
    pub field1: u32,
    pub field2: u32,
}

/// Resource descriptor consumed by `sub_54A560`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub54a560Desc {
    pub handle: u32,
    pub field_c: u32,
    pub status_byte_16: i8,
    pub ptr_field4: u32,
    pub word_1c: u16,
}

/// `sub_54A560` @ `0x0054A560` (`EAX=a1, EDX=out, ECX=a3`).
///
/// Zeroes all three output dwords.  Enabled byte `9EF370 == 0` returns -10.
/// `sub_549CC4(a1)` lookup returns 0 -> -8.  Otherwise
/// `sub_54B904(EAX=descriptor)` enters the counter, `out[0] =
/// sign_extend8(desc+0x16)`; when that byte is non-zero `out[1] =
/// *(*(desc)+4)`; when word `desc+0x1C` is non-zero,
/// `out[2] = 1000 * sub_566198(desc[0xC]) / word(desc+0x1C)` (unsigned
/// divide, multiply built from shifts but equal to 1000*n).  Then
/// `sub_54B91C()` leaves and the return is 0.
pub fn sub_54a560_upgrade(
    ready: bool,
    a1: u32,
    mut lookup: impl FnMut(u32) -> Option<Sub54a560Desc>,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(),
    mut time_query: impl FnMut(u32) -> u32,
) -> (i32, Sub54a560Out) {
    let mut out = Sub54a560Out::default();
    if !ready {
        return (-10, out);
    }
    let Some(desc) = lookup(a1) else {
        return (-8, out);
    };
    enter(desc.handle);
    out.field0 = i32::from(desc.status_byte_16);
    if desc.status_byte_16 != 0 {
        out.field1 = desc.ptr_field4;
        if desc.word_1c != 0 {
            let ticks = time_query(desc.field_c);
            out.field2 = ticks.wrapping_mul(1000) / u32::from(desc.word_1c);
        }
    }
    leave();
    (0, out)
}

// ---------------------------------------------------------------------------
// 0x0055C8A0 / 0x0052E540 / 0x0054CDF0: audio packing and stream lookup
// ---------------------------------------------------------------------------

/// Base of the four-byte audio record array written by `sub_55C8A0`.
pub const SUB_55C8A0_RECORD_BASE: u32 = 0x00a1_133c;
/// `EAX` state pointer passed to the `sub_55C610` tail call.
pub const SUB_55C8A0_TAIL_STATE: u32 = 0x009e_d650;

fn sub_55c8a0_transform(value: u8) -> u8 {
    (((u32::from(value) << 2) | (u32::from(value) >> 4)) & 0xff) as u8
}

/// `sub_55C8A0` @ `0x0055C8A0` (`EAX=a1, EDX=count, EBX=src`).
///
/// For `count` three-byte source records writes a four-byte record at
/// `dword_A1133C[a1 + i]`: `[T(src[2]), T(src[1]), T(src[0]), 0xFF]` where
/// `T(v) = ((v << 2) | (v >> 4)) & 0xFF`.  It then tail-calls
/// `sub_55C610(EAX=0x9ED650, EDX=a1, EBX=count)` and returns that EAX.
pub fn sub_55c8a0_upgrade(
    a1: u32,
    count: u32,
    src: &[u8],
    dst: &mut [[u8; 4]],
    mut tail: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    for i in 0..count as usize {
        let base = i * 3;
        let b0 = src[base];
        let b1 = src[base + 1];
        let b2 = src[base + 2];
        let out = a1 as usize + i;
        dst[out] = [
            sub_55c8a0_transform(b2),
            sub_55c8a0_transform(b1),
            sub_55c8a0_transform(b0),
            0xff,
        ];
    }
    tail(SUB_55C8A0_TAIL_STATE, a1, count)
}

/// `sub_52E540` @ `0x0052E540` (`EAX=a1, EDX=a2`).
///
/// Calls `sub_52C700(a1, &desc, &len)`; non-zero prints
/// `"STREAM_requeststate - invalid stream handle\n"` via `sub_4010E0` and
/// returns 0.  Otherwise `sub_52C980(desc, a2)` yields a record pointer;
/// a null record returns 0, otherwise `*(record+4)` is returned.
pub fn sub_52e540_upgrade(
    a1: u32,
    a2: i32,
    mut parse: impl FnMut(u32, &mut u32, &mut u32) -> i32,
    mut report_invalid: impl FnMut(&'static str),
    mut find: impl FnMut(u32, i32) -> Option<u32>,
    mut record_field4: impl FnMut(u32) -> u32,
) -> u32 {
    let mut desc = 0u32;
    let mut len = 0u32;
    if parse(a1, &mut desc, &mut len) != 0 {
        report_invalid("STREAM_requeststate - invalid stream handle\n");
        return 0;
    }
    match find(desc, a2) {
        Some(record) => record_field4(record),
        None => 0,
    }
}

/// `sub_54CDF0` @ `0x0054CDF0` (`EAX=a1`).
///
/// Assembly sequence: `sub_54CBF0()` -> `v0`; `sub_545C20(v0)` -> object
/// `v1` (null returns 0); `sub_54CC50(ECX=v1)`; fill the 0x70-byte local
/// scratch via `sub_568FF0(EAX=buf)`; `sub_54CA30`; save
/// `sub_551720(EAX=a1, EDX=ECX)`; `sub_569020(EAX=buf)`; `sub_545C40(push
/// ECX)`; return the saved `sub_551720` result (eax is preserved in esi).
pub fn sub_54cdf0_upgrade(
    a1: u32,
    buf: &mut [u8; 0x70],
    mut make_key: impl FnMut() -> u32,
    mut lookup: impl FnMut(u32) -> u32,
    mut on_found: impl FnMut(u32),
    mut fill_scratch: impl FnMut(&mut [u8; 0x70]),
    mut mid: impl FnMut(&mut [u8; 0x70], u32) -> u32,
    mut finish_main: impl FnMut(u32, u32, &mut [u8; 0x70]) -> i32,
    mut consume_scratch: impl FnMut(&mut [u8; 0x70]),
    mut release: impl FnMut(u32),
) -> i32 {
    let key = make_key();
    let obj = lookup(key);
    if obj == 0 {
        return 0;
    }
    on_found(obj);
    fill_scratch(buf);
    let ctx = mid(buf, obj);
    let result = finish_main(a1, ctx, buf);
    consume_scratch(buf);
    release(obj);
    result
}

// ---------------------------------------------------------------------------
// 0x0057CA4C / 0x0057C9F0: four-ring weight tables
// ---------------------------------------------------------------------------

/// One ring segment in the 11200-dword audio table: byte offsets relative to
/// `unk_A133C0` (`dword_A133BC + 4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub57ca4cRing {
    pub start: u32,
    pub end: u32,
}

/// Result of the `sub_57CA4C` initialisation.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub57ca4cInit {
    pub cleared: Vec<u32>,
    pub weights_bits: [u32; 4],
    pub inverse_bits: [u32; 4],
    pub primes: [i32; 4],
    pub sizes: [u32; 4],
    pub rings: [Sub57ca4cRing; 4],
    pub cursor: u32,
}

fn sub_57c9f0_prime_at_least(a1: i32, weight: f32) -> i32 {
    // x87: fild a1; fmul weight; call __CHP; fistp -> round to nearest-even
    // under the default x87 control word.
    let mut i = ((a1 as f64) * (weight as f64)).round_ties_even() as i32;
    loop {
        let mut j = 2i32;
        while j <= i {
            if i % j == 0 {
                break;
            }
            j += 1;
        }
        if j == i {
            break;
        }
        i += 1;
    }
    i
}

/// `sub_57C9F0` @ `0x0057C9F0`: `i = round(a1 * weight)` and then the first
/// prime `>= i` (`for j=2..=i if i % j == 0 break; if j == i return i; ++i`).
pub fn sub_57c9f0_upgrade(a1: i32, weight: f32) -> i32 {
    sub_57c9f0_prime_at_least(a1, weight)
}

/// `sub_57CA4C` @ `0x0057CA4C`.
///
/// Clears 11200 dwords at `dword_A133BC`; then for the four ring indices
/// `d = 1..=4`: stores the current buffer pointer into `dword_A1E2DC[d]`
/// (starting at `unk_A133C0`), calls `sub_57C9F0(a1, weight)` with weights
/// starting at `0.1f` and multiplied after each round by `dbl_5AB474 = 0.7`,
/// writes inverse `flt_5C7B8C[d] = 1.0 - flt_5C7B7C[d]`, records
/// `[start, start + 4*prime - 4]`, advances the pointer by `4*prime`, and
/// zeroes `dword_A1E2EC[d]`.  Returns 0 in EAX.
pub fn sub_57ca4c_upgrade(a1: i32, source_weights: [f32; 4]) -> Sub57ca4cInit {
    let mut cleared = vec![0u32; 11200];
    let mut weight = 0.1f32;
    let mut cursor = 0u32;
    let mut weights_bits = [0u32; 4];
    let mut inverse_bits = [0u32; 4];
    let mut primes = [0i32; 4];
    let mut sizes = [0u32; 4];
    let mut rings = [Sub57ca4cRing { start: 0, end: 0 }; 4];
    for d in 0..4 {
        weights_bits[d] = weight.to_bits();
        let inverse = 1.0f32 - source_weights[d];
        inverse_bits[d] = inverse.to_bits();
        let prime = sub_57c9f0_prime_at_least(a1, weight);
        let size = 4u32.wrapping_mul(prime as u32);
        primes[d] = prime;
        sizes[d] = size;
        rings[d] = Sub57ca4cRing {
            start: cursor,
            end: cursor + size - 4,
        };
        cursor += size;
        weight = ((weight as f64) * 0.7f64) as f32;
        cleared[0] = 0;
    }
    Sub57ca4cInit {
        cleared,
        weights_bits,
        inverse_bits,
        primes,
        sizes,
        rings,
        cursor,
    }
}

// ---------------------------------------------------------------------------
// 0x00566C50 / 0x0057C7F0 / 0x00549AC4 / 0x0054AE20
// ---------------------------------------------------------------------------

/// `sub_566C50` @ `0x00566C50` (`EAX=path`).
///
/// Scans the path byte-wise; a `'|'` returns 0 immediately.  Otherwise calls
/// `GetFullPathNameA(path, 0x105, Buffer, &FilePart)` (null path selects the
/// `"."` default at `unk_5AAA64`), then `CharUpperA(Buffer)`.  If the returned
/// length is `<= 1` or `Buffer[1] != ':'` the result is 0; else the result
/// is the upper-cased `Buffer[0]`.
pub fn sub_566c50_upgrade(
    path: Option<&str>,
    mut get_full_path: impl FnMut(&str) -> (i32, Vec<u8>),
    mut char_upper: impl FnMut(&mut [u8]),
) -> u8 {
    let source = path.unwrap_or(".");
    if source.as_bytes().contains(&b'|') {
        return 0;
    }
    let (len, mut buffer) = get_full_path(source);
    char_upper(&mut buffer);
    if len <= 1 || buffer.get(1) != Some(&b':') {
        return 0;
    }
    buffer[0]
}

/// `sub_57C7F0` @ `0x0057C7F0`.
///
/// `EAX=a1` range, `ECX=&a2`, `EBX=&a3`, stack `a4`, `a5`; calls
/// `sub_586A40` first.  The region code 1..4 selected by the `a4`/`a5` sign
/// and magnitude tree is then refined by the `a1 in [0x4000,0xC000)` range
/// and the `*a3 >= *a2` comparison.  Finally each negative `a4`/`a5` negates
/// `*a3`/`*a2` respectively and overwrites EAX with the negated value; v7==1
/// negates `*a3` again, v7==2 negates `*a2` again.  Hence the returned value
/// is the last negation value whenever any flip happened, and only the plain
/// region code when no flip happened.
pub fn sub_57c7f0_upgrade(
    a1: i32,
    a4: i32,
    a5: i32,
    a2: &mut i32,
    a3: &mut i32,
    mut normalize_586a40: impl FnMut(),
) -> i32 {
    normalize_586a40();
    let mut result;
    if a4 >= 0 || a5 >= 0 {
        if a4 < 0 || a5 < 0 {
            let v10 = if a4 <= 0 { a4.wrapping_neg() } else { a4 };
            if a5 <= 0 {
                result = if v10 > a5.wrapping_neg() { 4 } else { 3 };
            } else {
                result = if v10 > a5 { 4 } else { 3 };
            }
        } else {
            result = if a5 <= a4 { 1 } else { 2 };
        }
    } else {
        result = if a5 > a4 { 1 } else { 2 };
    }
    let mut v7 = 0;
    if a1 < 0x4000 || a1 >= 49152 {
        let v11 = if *a3 >= *a2 { 1 } else { 2 };
        if result >= 3 {
            v7 = 2;
            if v11 == 2 && result == 3 {
                v7 = 1;
            }
        }
    } else {
        let v8 = if *a3 >= *a2 { 4 } else { 3 };
        if result <= 2 {
            v7 = 2;
            if v8 == 3 && result == 2 {
                v7 = 1;
            }
        }
    }
    if a4 < 0 {
        let v = a3.wrapping_neg();
        *a3 = v;
        result = v;
    }
    if a5 < 0 {
        let v = a2.wrapping_neg();
        *a2 = v;
        result = v;
    }
    if v7 == 1 {
        let v = a3.wrapping_neg();
        *a3 = v;
        result = v;
    } else if v7 == 2 {
        let v = a2.wrapping_neg();
        *a2 = v;
        result = v;
    }
    result
}

/// Call tags used by `sub_549AC4` (`0x00549AC4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub549ac4Call {
    Hook(u8),
    Sub54aff0,
    Sub54933c,
    Sub555510,
}

/// Globals read/written by `sub_549AC4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549ac4State {
    pub enabled: bool,
    pub dword_9ef380: u32,
}

/// `sub_549AC4` @ `0x00549AC4`.
///
/// Disabled -> -10.  Otherwise: optional `dword_9EF3B0` hook (slot 0), then
/// optional `9EF3B4`, `9EF3A8`, `9EF3AC`, `9EF3A4` (slots 1..4) in that
/// order, mandatory `sub_54AFF0`, optional `9EF3A0` hook (slot 5) called with
/// **`EAX = -1`**, then `sub_54933C` (pushing EDX/EBX; its EAX result is
/// saved), clear `byte_9EF370`, call `sub_555510(EAX=dword_9EF380)`, and
/// return the saved `sub_54933C` result.  Up to each call EAX carries the
/// previous call's return value.
pub fn sub_549ac4_upgrade(
    state: &mut Sub549ac4State,
    hooks: [bool; 6],
    entry_eax: u32,
    mut call: impl FnMut(Sub549ac4Call, u32) -> i32,
) -> i32 {
    if !state.enabled {
        return -10;
    }
    let mut eax = entry_eax;
    for (slot, present) in hooks.iter().take(5).enumerate() {
        if *present {
            eax = call(Sub549ac4Call::Hook(slot as u8), eax) as u32;
        }
    }
    eax = call(Sub549ac4Call::Sub54aff0, eax) as u32;
    if hooks[5] {
        eax = call(Sub549ac4Call::Hook(5), 0xffff_ffff) as u32;
    }
    let result = call(Sub549ac4Call::Sub54933c, eax);
    state.enabled = false;
    let lock = state.dword_9ef380;
    call(Sub549ac4Call::Sub555510, lock);
    result
}

/// One 100-byte record of `sub_54AE20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub54ae20Entry {
    pub value: i32,
    pub active_byte_12: u8,
    pub field_5: i32,
    pub field_6: i32,
    pub field_7: i32,
    pub group: u8,
}

/// `sub_54AE20` @ `0x0054AE20`.
///
/// `EAX=lookup_arg`, `EDX=divisor(a1)`, `EBX=target(a2)`.
/// Disabled -> -10 (before the lock).  `sub_54B904(EAX=lookup_arg)` enters,
/// `sub_564F18(EAX=lookup_arg)` returns the 0..31 index (<0 -> leave and
/// return -8).  Divisor `<= 0` becomes 1, `target = a2 << 16`.  Record fields:
/// `+0x00 value, +0x0C active==1, +0x14 field_5, +0x18 field_6,
/// +0x1C field_7, +0x37 group`.  group==0 updates the selected record only
/// (`field_6=target`, `field_5=(target-field_7)/divisor` signed).  A non-zero
/// group scans all 32 records and updates every record with the same group,
/// `active_byte_12 == 1`, and `value >= 0`.  Then `sub_54B91C()` leaves and
/// the return is 0.
pub fn sub_54ae20_upgrade(
    state_enabled: bool,
    lookup_arg: u32,
    divisor_a1: i32,
    target_a2: i32,
    mut enter_counter: impl FnMut(u32),
    mut leave_counter: impl FnMut(),
    mut lookup: impl FnMut(u32) -> i32,
    entries: &mut [Sub54ae20Entry],
) -> i32 {
    if !state_enabled {
        return -10;
    }
    enter_counter(lookup_arg);
    let index = lookup(lookup_arg);
    if index < 0 {
        leave_counter();
        return -8;
    }
    let index = index as usize;
    let divisor = if divisor_a1 <= 0 { 1 } else { divisor_a1 };
    let target = target_a2.wrapping_shl(16);
    let group = entries[index].group;
    if group == 0 {
        let e = &mut entries[index];
        e.field_6 = target;
        e.field_5 = (target.wrapping_sub(e.field_7)) / divisor;
    } else {
        for e in entries.iter_mut() {
            if e.group == group && e.active_byte_12 == 1 && e.value >= 0 {
                e.field_6 = target;
                e.field_5 = (target.wrapping_sub(e.field_7)) / divisor;
            }
        }
    }
    leave_counter();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade19_sub_576330_locks_updates_row_and_notifies() {
        let log = RefCell::new(Vec::<String>::new());
        let mut lock = None;
        let mut row = Sub576Row {
            field_12: 10,
            field_16: 50,
        };
        let ret = sub_576330_upgrade(
            &mut lock,
            &mut row,
            7,
            5,
            0xa3,
            0xa4,
            |a| {
                log.borrow_mut().push(format!("create {a:#x}"));
                0x111
            },
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |a1, a2, a3, a4| {
                log.borrow_mut()
                    .push(format!("work {a1} {a2} {a3:#x} {a4:#x}"));
                5
            },
            |a1, v| log.borrow_mut().push(format!("notify {a1} {v}")),
        );
        assert_eq!(ret, 5);
        assert_eq!(
            row,
            Sub576Row {
                field_12: 15,
                field_16: 45
            }
        );
        assert_eq!(lock, Some(0x111));
        assert_eq!(
            log.borrow().as_slice(),
            [
                "create 0xa3",
                "enter 0x111",
                "work 7 5 0xa3 0xa4",
                "notify 7 1",
                "leave 0x111"
            ]
        );

        log.borrow_mut().clear();
        let ret = sub_576330_upgrade(
            &mut lock,
            &mut row,
            7,
            0,
            0xa3,
            0xa4,
            |_| panic!("lock already exists"),
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |_, _, _, _| {
                log.borrow_mut().push("work".into());
                0
            },
            |_, _| panic!("zero delta must not notify"),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            row,
            Sub576Row {
                field_12: 15,
                field_16: 45
            }
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["enter 0x111", "work", "leave 0x111"]
        );

        let mut row = Sub576Row {
            field_12: 510,
            field_16: 5,
        };
        let mut lock = Some(0x222);
        let ret = sub_576330_upgrade(
            &mut lock,
            &mut row,
            0,
            5,
            0,
            0,
            |_| unreachable!(),
            |_| {},
            |_| {},
            |_, _, _, _| 5,
            |_, _| {},
        );
        assert_eq!((ret, row.field_12, row.field_16), (5, 3, 0));
    }

    #[test]
    fn upgrade19_sub_5761e0_sub_575e40_lock_gates_and_remaining() {
        let log = RefCell::new(Vec::<String>::new());
        let mut lock = None;
        let r = sub_5761e0_upgrade(
            &mut lock,
            3,
            0x55,
            |a| {
                log.borrow_mut().push(format!("create {a:#x}"));
                0x777
            },
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |row| row == 3,
            100,
        );
        assert_eq!(r, 412);
        assert_eq!(lock, Some(0x777));
        assert_eq!(
            log.borrow().as_slice(),
            ["create 0x55", "enter 0x777", "leave 0x777"]
        );
        log.borrow_mut().clear();
        let r = sub_5761e0_upgrade(
            &mut lock,
            4,
            0x66,
            |_| unreachable!(),
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |_| false,
            100,
        );
        assert_eq!(r, 0);

        log.borrow_mut().clear();
        let mut lock = Some(0x888);
        let r = sub_575e40_upgrade(
            &mut lock,
            2,
            4,
            0x33,
            |_| unreachable!(),
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |row| row == 2,
            |_| 10,
            |row, n| {
                log.borrow_mut().push(format!("take {row} {n}"));
                9
            },
        );
        assert_eq!(r, 9);
        assert_eq!(
            log.borrow().as_slice(),
            ["enter 0x888", "take 2 4", "leave 0x888"]
        );
        let r = sub_575e40_upgrade(
            &mut lock,
            2,
            4,
            0x33,
            |_| unreachable!(),
            |_| {},
            |_| {},
            |_| true,
            |_| 3,
            |_, _| panic!("insufficient remaining must not take"),
        );
        assert_eq!(r, 0);
        let r = sub_575e40_upgrade(
            &mut lock,
            2,
            4,
            0x33,
            |_| unreachable!(),
            |_| {},
            |_| {},
            |_| false,
            |_| 100,
            |_, _| panic!("invalid row must not take"),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn upgrade19_sub_5763c0_waits_for_ready_tick_before_forwarding() {
        let log = RefCell::new(Vec::<String>::new());
        let ready = Cell::new(100);
        let sleeps = Cell::new(0);
        let mut lock = None;
        let ret = sub_5763c0_upgrade(
            &mut lock,
            7,
            105,
            0xa3,
            0xa4,
            |a| {
                log.borrow_mut().push(format!("create {a:#x}"));
                0x111
            },
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |row| row == 7,
            |_| ready.get(),
            |arg| {
                sleeps.set(sleeps.get() + 1);
                log.borrow_mut().push(format!("sleep {arg}"));
                ready.set(110);
            },
            |a1, a2, a3, a4| {
                log.borrow_mut()
                    .push(format!("work {a1} {a2} {a3:#x} {a4:#x}"));
                88
            },
        );
        assert_eq!(ret, 88);
        assert_eq!(sleeps.get(), 1);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "create 0xa3",
                "enter 0x111",
                "sleep 0",
                "work 7 105 0xa3 0xa4",
                "leave 0x111"
            ]
        );

        log.borrow_mut().clear();
        let ret = sub_5763c0_upgrade(
            &mut lock,
            8,
            105,
            0,
            0,
            |_| unreachable!(),
            |id| log.borrow_mut().push(format!("enter {id:#x}")),
            |id| log.borrow_mut().push(format!("leave {id:#x}")),
            |row| row == 7,
            |_| panic!("invalid row must not read readiness"),
            |_| panic!("invalid row must not sleep"),
            |_, _, _, _| panic!("invalid row must not forward"),
        );
        assert_eq!(ret, 0);
        assert_eq!(log.borrow().as_slice(), ["enter 0x111", "leave 0x111"]);
    }

    #[test]
    fn upgrade19_sub_5764b0_deadline_drives_wait_loop_and_forwards() {
        let log = RefCell::new(Vec::<String>::new());
        let ready = Cell::new(100);
        let time = Cell::new(50);
        let mut now = 50;
        let sleeps = Cell::new(0);
        let ret = sub_5764b0_upgrade(
            7,
            105,
            10,
            0xa4,
            |_| true,
            |_| ready.get(),
            &mut now,
            |arg| {
                let n = time.get() + 3;
                time.set(n);
                sleeps.set(sleeps.get() + 1);
                log.borrow_mut().push(format!("sleep {arg}"));
                if sleeps.get() == 2 {
                    ready.set(110);
                }
                n
            },
            |a1, a2, a3| {
                log.borrow_mut().push(format!("work {a1} {a2} {a3:#x}"));
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(now, 56);
        assert_eq!(sleeps.get(), 2);
        assert_eq!(
            log.borrow().as_slice(),
            ["sleep 0", "sleep 0", "work 7 105 0xa4"]
        );

        // Deadline expires first, but the original still forwards the work.
        let ready = Cell::new(100);
        let time = Cell::new(50);
        let mut now = 50;
        let sleeps = Cell::new(0);
        let ret = sub_5764b0_upgrade(
            7,
            105,
            2,
            0xa4,
            |_| true,
            |_| ready.get(),
            &mut now,
            |_| {
                sleeps.set(sleeps.get() + 1);
                time.get() + 5
            },
            |a1, a2, a3| {
                assert_eq!((a1, a2, a3), (7, 105, 0xa4));
                55
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(now, 55);
        assert_eq!(sleeps.get(), 1);
        assert_eq!(ready.get(), 100);
        assert_eq!(
            sub_5764b0_upgrade(
                7,
                105,
                2,
                0,
                |_| false,
                |_| panic!(),
                &mut 0,
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            0
        );
    }

    #[test]
    fn upgrade19_sub_576ad0_retry_object_check_and_field20_teardown() {
        let log = RefCell::new(Vec::<String>::new());
        let mut block = Sub576ad0Block {
            self_ptr: 0xb000,
            object_ptr: 0x0b0b,
            counter_28: 2,
        };
        let mut object = Sub576ad0Object { field_20: 5 };
        let ret = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |obj| {
                log.borrow_mut().push(format!("retry {obj:#x}"));
                3
            },
            |b, o| {
                log.borrow_mut().push(format!("ok {b:#x} {o:#x}"));
                true
            },
            |o, a| log.borrow_mut().push(format!("660 {o:#x} {a:#x}")),
            |o, a| log.borrow_mut().push(format!("5f0 {o:#x} {a}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(block.counter_28, 1);
        assert_eq!(object.field_20, 4);
        assert_eq!(log.borrow().as_slice(), ["ok 0xb000 0xb0b"]);

        log.borrow_mut().clear();
        let ret = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |obj| {
                log.borrow_mut().push(format!("retry {obj:#x}"));
                3
            },
            |b, o| {
                log.borrow_mut().push(format!("ok {b:#x} {o:#x}"));
                true
            },
            |o, a| log.borrow_mut().push(format!("660 {o:#x} {a:#x}")),
            |o, a| log.borrow_mut().push(format!("5f0 {o:#x} {a}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(block.counter_28, 3);
        assert_eq!(object.field_20, 3);
        assert_eq!(log.borrow().as_slice(), ["retry 0xb0b", "ok 0xb000 0xb0b"]);

        // Counter reaches zero and the retry returns zero: short-circuit to 660.
        log.borrow_mut().clear();
        let mut block = Sub576ad0Block {
            self_ptr: 0xb000,
            object_ptr: 0x0b0b,
            counter_28: 1,
        };
        let ret = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |_| 0,
            |_, _| panic!("zero retry must short-circuit object check"),
            |o, a| log.borrow_mut().push(format!("660 {o:#x} {a:#x}")),
            |_, _| panic!("field20 must not be touched"),
        );
        assert_eq!(ret, 1);
        assert_eq!(log.borrow().as_slice(), ["660 0xb0b 0xf00d"]);

        log.borrow_mut().clear();
        let mut block = Sub576ad0Block {
            self_ptr: 0xb000,
            object_ptr: 0x0b0b,
            counter_28: 3,
        };
        let ret = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |_| panic!("non-zero counter must not retry"),
            |_, _| false,
            |o, a| log.borrow_mut().push(format!("660 {o:#x} {a:#x}")),
            |_, _| panic!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(log.borrow().as_slice(), ["660 0xb0b 0xf00d"]);

        // Old field20 > 0 returns without 5f0; old <= 0 calls it.
        log.borrow_mut().clear();
        block.counter_28 = 5;
        object.field_20 = 1;
        let _ = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0,
            |_| unreachable!(),
            |_, _| true,
            |_, _| panic!(),
            |_, _| panic!("old value 1 > 0 must not call 5f0"),
        );
        assert_eq!(object.field_20, 0);
        let _ = sub_576ad0_upgrade(
            &mut block,
            &mut object,
            0,
            |_| unreachable!(),
            |_, _| true,
            |_, _| panic!(),
            |o, a| log.borrow_mut().push(format!("5f0 {o:#x} {a}")),
        );
        assert_eq!(object.field_20, -1);
        assert_eq!(log.borrow().as_slice(), ["5f0 0xb0b 0"]);
    }

    #[test]
    fn upgrade19_sub_5771d0_sub_5777b0_cooldown_queue_and_timer_contract() {
        let log = RefCell::new(Vec::<String>::new());
        let mut block = Sub5771d0Block {
            self_ptr: 0xb100,
            cooldown_8: 2,
        };
        let mut queue = Sub5771d0Queue {
            item: 0x99,
            remaining: 2,
        };
        let ret = sub_5771d0_upgrade(&mut block, &mut queue, |_, _| panic!());
        assert_eq!(ret, 1);
        assert_eq!(block.cooldown_8, 1);
        assert_eq!(queue.remaining, 2);
        let ret = sub_5771d0_upgrade(&mut block, &mut queue, |b, item| {
            log.borrow_mut().push(format!("exchange {b:#x} {item:#x}"));
            true
        });
        assert_eq!(ret, 1);
        assert_eq!(block.cooldown_8, 0);
        assert_eq!(queue.remaining, 1);
        assert_eq!(log.borrow().as_slice(), ["exchange 0xb100 0x99"]);
        log.borrow_mut().clear();
        let ret = sub_5771d0_upgrade(&mut block, &mut queue, |b, item| {
            log.borrow_mut().push(format!("exchange {b:#x} {item:#x}"));
            false
        });
        assert_eq!(ret, 1);
        assert_eq!(queue.remaining, 0);
        assert_eq!(log.borrow().as_slice(), ["exchange 0xb100 0x99"]);
        let ret = sub_5771d0_upgrade(&mut block, &mut queue, |_, _| {
            panic!("empty queue must not exchange")
        });
        assert_eq!(ret, 1);

        log.borrow_mut().clear();
        let mut block = Sub5777b0Block {
            self_ptr: 0xb200,
            object_ptr: 0x0c0c,
            counter_28: 2,
        };
        let mut object = Sub5777b0Object {
            ctx_14: 0xc14,
            counter_28: 5,
            timer_34: 0,
        };
        let ret = sub_5777b0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |_| panic!(),
            |b, o| {
                log.borrow_mut().push(format!("ok {b:#x} {o:#x}"));
                true
            },
            |_, _| panic!(),
            |o, v| log.borrow_mut().push(format!("timer {o:#x} {v}")),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(block.counter_28, 1);
        assert_eq!(object.timer_34, 1);
        assert_eq!(object.counter_28, 4);
        assert_eq!(
            log.borrow().as_slice(),
            ["ok 0xb200 0xc0c", "timer 0xc0c 1"]
        );

        log.borrow_mut().clear();
        object.counter_28 = 0;
        let ret = sub_5777b0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |o| {
                log.borrow_mut().push(format!("retry {o:#x}"));
                7
            },
            |_, _| true,
            |_, _| panic!(),
            |o, v| log.borrow_mut().push(format!("timer {o:#x} {v}")),
            |ctx, o, v| log.borrow_mut().push(format!("fb {ctx:#x} {o:#x} {v:#x}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(block.counter_28, 7);
        assert_eq!(object.timer_34, 2);
        assert_eq!(
            log.borrow().as_slice(),
            ["retry 0xc0c", "timer 0xc0c 2", "fb 0xc14 0xc0c 0xfb"]
        );

        log.borrow_mut().clear();
        let mut block = Sub5777b0Block {
            self_ptr: 0xb200,
            object_ptr: 0x0c0c,
            counter_28: 1,
        };
        let ret = sub_5777b0_upgrade(
            &mut block,
            &mut object,
            0xf00d,
            |_| 0,
            |_, _| panic!(),
            |o, a| log.borrow_mut().push(format!("teardown {o:#x} {a:#x}")),
            |_, _| panic!(),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(log.borrow().as_slice(), ["teardown 0xc0c 0xf00d"]);
    }

    #[test]
    fn upgrade19_sub_576cb0_sequence_header_and_emit_arguments() {
        let log = RefCell::new(Vec::<String>::new());
        let mut header = [0xaau8; 18];
        let mut seq = 0x1ff;
        let ret = sub_576cb0_upgrade(
            &mut header,
            0x222,
            0x55,
            0x4444,
            1,
            &mut seq,
            |o| log.borrow_mut().push(format!("lock {o:#x}")),
            |o| log.borrow_mut().push(format!("unlock {o:#x}")),
            |a4, snap, len, tag| {
                log.borrow_mut()
                    .push(format!("emit {a4:#x} {snap:02x?} {len} {tag:#x}"));
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(seq, 0x200);
        assert_eq!(&header[4..8], &0x1ffu32.to_le_bytes());
        assert_eq!(&header[8..12], &0xffff_ffffu32.to_le_bytes());
        assert_eq!(&header[12..16], &[0xfe, 0x55, 0x7f, 0xaa]);
        assert_eq!(&header[15..18], &[0xaa, 0xaa, 0xaa]);
        assert_eq!(log.borrow()[0], "lock 0x222");
        assert_eq!(log.borrow()[1], "unlock 0x222");
        assert!(log.borrow()[2].starts_with("emit 0x4444 [aa, aa, aa, aa, ff, 01, 00, 00, ff, ff, ff, ff, fe, 55, 7f, aa, aa, aa] 1 0x55"));

        log.borrow_mut().clear();
        let mut header = [0xaau8; 18];
        let mut seq = 0x10;
        let ret = sub_576cb0_upgrade(
            &mut header,
            0x222,
            0x56,
            0x4444,
            0,
            &mut seq,
            |_| panic!("a5==0 must not lock"),
            |_| panic!("a5==0 must not unlock"),
            |a4, snap, len, tag| {
                log.borrow_mut()
                    .push(format!("emit {a4:#x} {snap:02x?} {len} {tag:#x}"));
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(seq, 0x10);
        assert_eq!(&header[4..12], &[0xaa; 8]);
        assert_eq!(&header[12..15], &[0xfe, 0x56, 0xfc]);
        assert!(log.borrow()[0].starts_with("emit 0x4444 "));
        assert!(log.borrow()[0].ends_with(" 0 0x56"));
    }

    #[test]
    fn upgrade19_sub_576d20_sub_576da0_checksum_and_transport_contract() {
        let log = RefCell::new(Vec::<String>::new());
        let mut header = [0u8; 288];
        header[12] = 0xfe;
        header[13] = 4;
        let target = Sub576d20Target {
            descriptor_ptr: 0xd020,
            object_ptr: 0x0b0b,
            transport_ptr: 0x7070,
            word_50: 0x1234,
        };
        let ret = sub_576d20_upgrade(
            &mut header,
            target,
            |d| {
                log.borrow_mut().push(format!("checksum {d:#x}"));
                0xab
            },
            |slice, len| {
                log.borrow_mut().push(format!("fill {len}"));
                assert_eq!(&slice[..2], &[0xfe, 4]);
                slice[4] = 0x34;
                slice[5] = 0x12;
            },
            |obj, slice| {
                log.borrow_mut()
                    .push(format!("transport {obj:#x} {}", slice.len()));
                assert_eq!(slice[0], 0xfe);
                assert_eq!(slice[1], 4);
                assert_eq!(slice[3], 0xab);
                assert_eq!(slice[4], 0x34);
                assert_eq!(slice[5], 0x12);
                10
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(&header[8..12], &0x1234u32.to_le_bytes());
        assert_eq!(
            log.borrow().as_slice(),
            ["checksum 0xd020", "fill 10", "transport 0xb0b 10"]
        );

        let mut header = [0u8; 288];
        header[12] = 0xfe;
        header[13] = 4;
        let ret = sub_576d20_upgrade(&mut header, target, |_| 0, |_, _| {}, |_, _| 9);
        assert_eq!(ret, 0);
        assert_eq!(&header[8..12], &[0; 4]);

        let mut header = [0u8; 288];
        let target = Sub576da0Target {
            descriptor_ptr: 0xd0a0,
            object_ptr: 0x0d0d,
            transport_ptr: 0x7070,
            word_48: 0xbeef,
        };
        let ret = sub_576da0_upgrade(
            &mut header,
            0x7f,
            target,
            |d| {
                assert_eq!(d, 0xd0a0);
                0xcd
            },
            |slice, len| {
                log.borrow_mut().push(format!("da0 fill {len}"));
                assert_eq!(&slice[..4], &[0xfe, 0, 0x7f, 0xcd]);
                slice[4] = 0x11;
                slice[5] = 0x22;
            },
            |obj, slice| {
                assert_eq!(obj, 0x0d0d);
                assert_eq!(slice, &[0xfe, 0, 0x7f, 0xcd, 0x11, 0x22]);
                6
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(&header[8..12], &0xbeefu32.to_le_bytes());
        assert_eq!(log.borrow().last().unwrap(), "da0 fill 6");

        let mut header = [0u8; 288];
        let ret = sub_576da0_upgrade(&mut header, 0x80, target, |_| 0, |_, _| {}, |_, _| 6);
        assert_eq!(ret, 1);
        assert_eq!(&header[8..12], &[0; 4]);
        let ret = sub_576da0_upgrade(&mut header, 0x7f, target, |_| 0, |_, _| {}, |_, _| 5);
        assert_eq!(ret, 0);
        assert_eq!(&header[8..12], &[0; 4]);
    }

    #[test]
    fn upgrade19_sub_5766a0_marker_bounds_validation_and_dispatch() {
        let mut ctx = Sub5766a0Ctx {
            object_timer_28: 0,
            max_len: 4,
            scan_enabled: true,
            flag_0d: 0,
        };
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                b"abc",
                |_| panic!("no marker means no validation"),
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            3
        );
        assert_eq!(ctx.flag_0d, 0);

        // Template length limit: 5 > 4 -> marker offset + 2; 0xFE -> +1.
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 5, 0, 0],
                |_| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            2
        );
        ctx.max_len = 0;
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 0xfe, 0, 0],
                |_| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            1
        );
        ctx.max_len = 16;
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 1, 2],
                |_| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            0
        );
        // Frame overruns the buffer.
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 5, 0, 0, 0],
                |_| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            0
        );
        // Validator failure at a non-zero marker offset returns offset + 2.
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0x78, 0xfe, 1, 2, 3, 4],
                |frame| {
                    assert_eq!(frame, &[0xfe, 1, 2, 3, 4]);
                    false
                },
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            3
        );

        // Successful entry: frame [FE, 03, AA, BB, payload 3 bytes].
        let log = RefCell::new(Vec::<String>::new());
        ctx.object_timer_28 = 5;
        let ret = sub_5766a0_upgrade(
            &mut ctx,
            &[0x78, 0xfe, 3, 0xaa, 0xbb, 1, 2, 3],
            |frame| {
                assert_eq!(frame.len(), 7);
                true
            },
            |_| panic!(),
            |c, tag, payload| {
                log.borrow_mut().push(format!(
                    "entry {tag} {payload:?} {} {}",
                    c.object_timer_28, c.flag_0d
                ));
            },
        );
        assert_eq!(ret, 8);
        assert_eq!(ctx.object_timer_28, 3200);
        assert_eq!(ctx.flag_0d, 1);
        assert_eq!(log.borrow().as_slice(), ["entry 3 [1, 2, 3] 3200 1"]);

        // 0xFF tag calls the full-message hook; zero tag calls nothing.
        ctx.object_timer_28 = 0;
        ctx.flag_0d = 0;
        ctx.max_len = 255;
        let mut buf = vec![0u8; 4 + 255];
        buf[0] = 0xfe;
        buf[1] = 0xff;
        let mut full = 0;
        let ret = sub_5766a0_upgrade(
            &mut ctx,
            &buf,
            |_| true,
            |c| {
                full += 1;
                assert_eq!(c.object_timer_28, 0);
            },
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 259);
        assert_eq!(full, 1);
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 0, 0, 0],
                |_| true,
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            4
        );

        // Scan disabled: marker at offset 0 is still accepted directly.
        ctx.scan_enabled = false;
        assert_eq!(
            sub_5766a0_upgrade(
                &mut ctx,
                &[0xfe, 0, 0, 0],
                |_| true,
                |_| panic!(),
                |_, _, _| panic!(),
            ),
            4
        );
    }

    #[test]
    fn upgrade19_sub_574d10_sub_574d80_join_strings_and_forward_flag_1() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_574d10_upgrade(
            0xa1,
            "xyz",
            |a, t| log.borrow_mut().push(format!("before {a:#x} {t}")),
            |a, t, f| {
                log.borrow_mut().push(format!("submit {a:#x} {t} {f}"));
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(
            log.borrow().as_slice(),
            ["before 0xa1 xyz", "submit 0xa1 ATDxyz 1"]
        );
        log.borrow_mut().clear();
        assert_eq!(
            sub_574d10_upgrade(
                0xa1,
                "",
                |_, _| {},
                |a, t, f| {
                    log.borrow_mut().push(format!("submit {a:#x} {t} {f}"));
                    1
                },
            ),
            1
        );
        assert_eq!(log.borrow().as_slice(), ["submit 0xa1 ATD 1"]);

        log.borrow_mut().clear();
        let ret = sub_574d80_upgrade(
            0xa2,
            "suf",
            "pre",
            true,
            |a, t| log.borrow_mut().push(format!("before {a:#x} {t}")),
            |a, t, f| {
                log.borrow_mut().push(format!("submit {a:#x} {t} {f}"));
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(
            log.borrow().as_slice(),
            ["before 0xa2 pre", "submit 0xa2 preTsuf 1"]
        );
        log.borrow_mut().clear();
        let _ = sub_574d80_upgrade(
            0xa2,
            "suf",
            "pre",
            false,
            |_, _| {},
            |a, t, f| {
                log.borrow_mut().push(format!("submit {a:#x} {t} {f}"));
                5
            },
        );
        assert_eq!(log.borrow().as_slice(), ["submit 0xa2 prePsuf 1"]);
    }

    #[test]
    fn upgrade19_sub_549d80_carry_chain_limit_callback_and_table_index() {
        let mut table = vec![0u8; 16];
        table[12..16].copy_from_slice(&(5i32 << 24).to_le_bytes());
        assert_eq!(sub_549d80_table_index(12, &table), Some(5));
        assert_eq!(sub_549d80_table_index(13, &table), None);

        let log = RefCell::new(Vec::<i32>::new());
        let mut nodes = VecDeque::from([
            Sub549d80Node {
                id: 0x99,
                used: 0,
                limit: 100,
                remaining: 100,
            },
            Sub549d80Node {
                id: 0x77,
                used: 90,
                limit: 100,
                remaining: 10,
            },
        ]);
        sub_549d80_upgrade(&mut nodes, 105, |id| log.borrow_mut().push(id));
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].id, 0x77);
        assert_eq!(nodes[0].used, 95);
        assert_eq!(nodes[0].remaining, 5);
        assert_eq!(log.borrow().as_slice(), [0x99]);

        log.borrow_mut().clear();
        let mut nodes = VecDeque::from([Sub549d80Node {
            id: 0x99,
            used: 10,
            limit: 100,
            remaining: 90,
        }]);
        sub_549d80_upgrade(&mut nodes, 80, |id| panic!("limit not reached: {id}"));
        assert_eq!(nodes[0].used, 90);
        assert_eq!(nodes[0].remaining, 10);
        sub_549d80_upgrade(&mut nodes, 10, |id| log.borrow_mut().push(id));
        assert!(nodes.is_empty());
        assert_eq!(log.borrow().as_slice(), [0x99]);
    }

    #[test]
    fn upgrade19_sub_54933c_poll_cleanup_and_return_value() {
        let log = RefCell::new(Vec::<String>::new());
        let mut state = Sub54933cState {
            flag_63: 1,
            flag_60: 0,
            flag_61: 0,
            dword_68: 31,
            dword_5c39c4: 0x777,
        };
        let sleeps = Cell::new(0);
        let ret = sub_54933c_upgrade(
            &mut state,
            |s, eax, edx, ecx, ebx| {
                log.borrow_mut().push(format!(
                    "poll {eax:#x} {edx} {ecx} {ebx} flag={}",
                    s.flag_63
                ));
                1
            },
            |s, arg| {
                sleeps.set(sleeps.get() + 1);
                log.borrow_mut().push(format!("sleep {arg}"));
                if sleeps.get() == 3 {
                    s.flag_63 = 1;
                }
            },
            |_| panic!(),
            |_| panic!(),
            |_| log.borrow_mut().push("finalize".into()),
        );
        assert_eq!(ret, 31);
        assert_eq!(state.dword_68, 31);
        assert_eq!(state.dword_5c39c4, 0);
        assert_eq!(state.flag_63, 1);
        assert_eq!(sleeps.get(), 3);
        assert_eq!(log.borrow()[0], "poll 0x8200 1 0 0 flag=0");
        assert_eq!(log.borrow()[4], "finalize");

        log.borrow_mut().clear();
        let mut state = Sub54933cState {
            flag_63: 0,
            flag_60: 1,
            flag_61: 1,
            dword_68: 99,
            dword_5c39c4: 0x777,
        };
        let ret = sub_54933c_upgrade(
            &mut state,
            |_, _, _, _, _| 0,
            |_, _| panic!("failure path must not sleep"),
            |_| log.borrow_mut().push("reinit60".into()),
            |_| log.borrow_mut().push("teardown61".into()),
            |_| log.borrow_mut().push("finalize".into()),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.dword_68, 0);
        assert_eq!(state.dword_5c39c4, 0);
        assert_eq!((state.flag_60, state.flag_61), (0, 0));
        assert_eq!(
            log.borrow().as_slice(),
            ["reinit60", "teardown61", "finalize"]
        );
    }

    #[test]
    fn upgrade19_sub_54a560_full_descriptor_gate_and_ms_math() {
        let log = RefCell::new(Vec::<String>::new());
        let (ret, out) = sub_54a560_upgrade(
            false,
            7,
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
        );
        assert_eq!((ret, out), (-10, Sub54a560Out::default()));
        let (ret, out) =
            sub_54a560_upgrade(true, 7, |_| None, |_| panic!(), || panic!(), |_| panic!());
        assert_eq!((ret, out), (-8, Sub54a560Out::default()));

        let bare = Sub54a560Desc {
            handle: 0xabcd,
            field_c: 9,
            status_byte_16: -3,
            ptr_field4: 0x11223344,
            word_1c: 0,
        };
        let (ret, out) = sub_54a560_upgrade(
            true,
            7,
            |a| {
                assert_eq!(a, 7);
                Some(bare)
            },
            |h| log.borrow_mut().push(format!("enter {h:#x}")),
            || log.borrow_mut().push("leave".into()),
            |_| panic!("zero divisor must not query"),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            out,
            Sub54a560Out {
                field0: -3,
                field1: 0x11223344,
                field2: 0
            }
        );
        assert_eq!(log.borrow().as_slice(), ["enter 0xabcd", "leave"]);
        log.borrow_mut().clear();

        let full = Sub54a560Desc {
            handle: 0xabc0,
            field_c: 0x99,
            status_byte_16: 2,
            ptr_field4: 0x55667788,
            word_1c: 7,
        };
        let (ret, out) = sub_54a560_upgrade(
            true,
            7,
            |_| Some(full),
            |h| log.borrow_mut().push(format!("enter {h:#x}")),
            || log.borrow_mut().push("leave".into()),
            |c| {
                log.borrow_mut().push(format!("time {c:#x}"));
                3
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            out,
            Sub54a560Out {
                field0: 2,
                field1: 0x55667788,
                field2: 3000 / 7
            }
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["enter 0xabc0", "time 0x99", "leave"]
        );

        let zero_status = Sub54a560Desc {
            status_byte_16: 0,
            ..full
        };
        let (ret, out) = sub_54a560_upgrade(
            true,
            7,
            |_| Some(zero_status),
            |_| {},
            || {},
            |_| panic!("zero status must not query"),
        );
        assert_eq!(ret, 0);
        assert_eq!(out, Sub54a560Out::default());
    }

    #[test]
    fn upgrade19_sub_55c8a0_packs_records_and_tail_call_contract() {
        let tail = RefCell::new(Vec::<(u32, u32, u32)>::new());
        let mut out = vec![[0u8; 4]; 6];
        let src = [0x12, 0x34, 0x56, 0xab, 0xcd, 0xef];
        let ret = sub_55c8a0_upgrade(2, 2, &src, &mut out, |state, a1, count| {
            tail.borrow_mut().push((state, a1, count));
            0x12345678
        });
        assert_eq!(ret, 0x12345678);
        assert_eq!(tail.borrow().as_slice(), [(0x9ed650, 2, 2)]);
        assert_eq!(out[2], [0x5d, 0xd3, 0x49, 0xff]);
        assert_eq!(out[3], [0xbe, 0x3c, 0xae, 0xff]);
        assert_eq!(out[0], [0; 4]);
        assert_eq!(out[4], [0; 4]);
        let mut out = [[0u8; 4]; 1];
        let ret = sub_55c8a0_upgrade(0, 0, &[], &mut out, |_, _, _| 42);
        assert_eq!(ret, 42);
        assert_eq!(out[0], [0; 4]);
    }

    #[test]
    fn upgrade19_sub_52e540_parse_error_find_and_field4_contract() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_52e540_upgrade(
            0x1000,
            0x55,
            |a, desc, len| {
                log.borrow_mut().push(format!("parse {a:#x}"));
                *desc = 0x42;
                *len = 7;
                0
            },
            |_| panic!(),
            |d, k| {
                log.borrow_mut().push(format!("find {d:#x} {k:#x}"));
                Some(0x5000)
            },
            |rec| {
                log.borrow_mut().push(format!("field4 {rec:#x}"));
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(
            log.borrow().as_slice(),
            ["parse 0x1000", "find 0x42 0x55", "field4 0x5000"]
        );

        log.borrow_mut().clear();
        let ret = sub_52e540_upgrade(
            1,
            2,
            |_, _, _| 1,
            |msg| {
                log.borrow_mut().push(msg.to_string());
            },
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            log.borrow().as_slice(),
            ["STREAM_requeststate - invalid stream handle\n"]
        );
        log.borrow_mut().clear();
        let ret = sub_52e540_upgrade(1, 2, |_, _, _| 0, |_| panic!(), |_, _| None, |_| panic!());
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade19_sub_54cdf0_call_sequence_and_result_preservation() {
        let log = RefCell::new(Vec::<String>::new());
        let mut buf = [0u8; 0x70];
        let ret = sub_54cdf0_upgrade(
            7,
            &mut buf,
            || {
                log.borrow_mut().push("key".into());
                0x42
            },
            |k| {
                log.borrow_mut().push(format!("lookup {k:#x}"));
                0x99
            },
            |o| log.borrow_mut().push(format!("found {o:#x}")),
            |b| {
                b[0] = 1;
                log.borrow_mut().push("fill".into());
            },
            |b, o| {
                assert_eq!(b[0], 1);
                log.borrow_mut().push(format!("mid {o:#x}"));
                0x77
            },
            |a1, ecx, _b| {
                log.borrow_mut().push(format!("finish {a1:#x} {ecx:#x}"));
                0x123
            },
            |_| log.borrow_mut().push("consume".into()),
            |o| log.borrow_mut().push(format!("release {o:#x}")),
        );
        assert_eq!(ret, 0x123);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "key",
                "lookup 0x42",
                "found 0x99",
                "fill",
                "mid 0x99",
                "finish 0x7 0x77",
                "consume",
                "release 0x99"
            ]
        );

        log.borrow_mut().clear();
        let ret = sub_54cdf0_upgrade(
            7,
            &mut buf,
            || {
                log.borrow_mut().push("key".into());
                0x42
            },
            |k| {
                log.borrow_mut().push(format!("lookup {k:#x}"));
                0
            },
            |_| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(log.borrow().as_slice(), ["key", "lookup 0x42"]);
    }

    #[test]
    fn upgrade19_sub_57ca4c_ring_primes_weights_and_cleared_table() {
        assert_eq!(sub_57c9f0_upgrade(1000, 0.1), 101);
        assert_eq!(sub_57c9f0_upgrade(1000, 0.07), 71);
        assert_eq!(sub_57c9f0_upgrade(10, 0.5), 5);
        assert_eq!(sub_57c9f0_upgrade(8, 0.5), 5);
        assert_eq!(sub_57c9f0_upgrade(2, 0.5), 2);

        let init = sub_57ca4c_upgrade(1000, [0.0, 0.75, 0.0, 0.75]);
        assert_eq!(init.cleared.len(), 11200);
        assert!(init.cleared.iter().all(|&v| v == 0));
        assert_eq!(init.primes, [101, 71, 53, 37]);
        assert_eq!(init.sizes, [404, 284, 212, 148]);
        assert_eq!(
            init.weights_bits,
            [0x3dcccccd, 0x3d8f5c29, 0x3d48b439, 0x3d0c7e28]
        );
        assert_eq!(
            init.inverse_bits,
            [0x3f800000, 0x3e800000, 0x3f800000, 0x3e800000]
        );
        assert_eq!(init.rings[0], Sub57ca4cRing { start: 0, end: 400 });
        assert_eq!(
            init.rings[1],
            Sub57ca4cRing {
                start: 404,
                end: 684
            }
        );
        assert_eq!(
            init.rings[2],
            Sub57ca4cRing {
                start: 688,
                end: 896
            }
        );
        assert_eq!(
            init.rings[3],
            Sub57ca4cRing {
                start: 900,
                end: 1044
            }
        );
        assert_eq!(init.cursor, 1048);
    }

    #[test]
    fn upgrade19_sub_566c50_rejects_pipe_and_returns_uppercased_drive() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_566c50_upgrade(
            Some("c:\\game\\x"),
            |p| {
                log.borrow_mut().push(format!("full {p}"));
                (9, b"c:\\game\\x".to_vec())
            },
            |buf| {
                log.borrow_mut().push("upper".into());
                for b in buf.iter_mut() {
                    *b = b.to_ascii_uppercase();
                }
            },
        );
        assert_eq!(ret, b'C');
        assert_eq!(log.borrow().as_slice(), ["full c:\\game\\x", "upper"]);

        log.borrow_mut().clear();
        assert_eq!(
            sub_566c50_upgrade(
                Some("c:\\bad|path"),
                |_| {
                    log.borrow_mut().push("full".into());
                    (1, vec![])
                },
                |_| log.borrow_mut().push("upper".into()),
            ),
            0
        );
        assert!(log.borrow().is_empty());

        assert_eq!(
            sub_566c50_upgrade(
                None,
                |p| {
                    assert_eq!(p, ".");
                    (9, b".\\game\\x".to_vec())
                },
                |_| {},
            ),
            0
        );
        assert_eq!(
            sub_566c50_upgrade(Some("C"), |_| (1, b"C".to_vec()), |_| {}),
            0
        );
        assert_eq!(
            sub_566c50_upgrade(Some("AB:\\x"), |_| (5, b"AB:\\X".to_vec()), |_| {},),
            0
        );
        assert_eq!(
            sub_566c50_upgrade(Some("d:\\"), |_| (3, b"d:\\".to_vec()), |buf| buf[0] = b'D',),
            b'D'
        );
    }

    #[test]
    fn upgrade19_sub_57c7f0_returns_negated_axis_when_any_flip_happens() {
        let calls = Cell::new(0);
        let mut normalize = || calls.set(calls.get() + 1);
        let cases = [
            (0x4000, 0, 0, 10, 5, -10, -10, 5),
            (0x4000, 0, 1, 10, 5, -5, 10, -5),
            (0x4000, 0, 1, 5, 5, -5, -5, 5),
            (0x100, -3, 2, 10, 5, -10, -10, -5),
            (0x100, -1, 5, 10, 5, 5, 10, 5),
            (0x100, -1, 5, 5, 10, -5, -5, -10),
            (0x100, 3, 2, 10, 5, 1, 10, 5),
            (0x100, -1, -2, 10, 5, -10, -10, -5),
        ];
        for (range, a4, a5, a2, a3, ret, ea2, ea3) in cases {
            let mut a2 = a2;
            let mut a3 = a3;
            let got = sub_57c7f0_upgrade(range, a4, a5, &mut a2, &mut a3, &mut normalize);
            assert_eq!(
                (got, a2, a3),
                (ret, ea2, ea3),
                "range={range:#x} a4={a4} a5={a5}"
            );
        }
        assert_eq!(calls.get(), cases.len());
    }

    #[test]
    fn upgrade19_sub_549ac4_call_order_eax_threading_and_result() {
        let log = RefCell::new(Vec::<(Sub549ac4Call, u32)>::new());
        let mut state = Sub549ac4State {
            enabled: true,
            dword_9ef380: 0x777,
        };
        let ret = sub_549ac4_upgrade(&mut state, [true; 6], 0xaaaa, |call, eax| {
            log.borrow_mut().push((call, eax));
            match call {
                Sub549ac4Call::Hook(0) => 0x10,
                Sub549ac4Call::Hook(1) => 0x11,
                Sub549ac4Call::Hook(2) => 0x12,
                Sub549ac4Call::Hook(3) => 0x13,
                Sub549ac4Call::Hook(4) => 0x14,
                Sub549ac4Call::Sub54aff0 => 0x15,
                Sub549ac4Call::Hook(5) => 0x16,
                Sub549ac4Call::Sub54933c => 31,
                Sub549ac4Call::Sub555510 => 99,
                _ => 0,
            }
        });
        assert_eq!(ret, 31);
        assert!(!state.enabled);
        assert_eq!(
            log.borrow().as_slice(),
            [
                (Sub549ac4Call::Hook(0), 0xaaaa),
                (Sub549ac4Call::Hook(1), 0x10),
                (Sub549ac4Call::Hook(2), 0x11),
                (Sub549ac4Call::Hook(3), 0x12),
                (Sub549ac4Call::Hook(4), 0x13),
                (Sub549ac4Call::Sub54aff0, 0x14),
                (Sub549ac4Call::Hook(5), 0xffff_ffff),
                (Sub549ac4Call::Sub54933c, 0x16),
                (Sub549ac4Call::Sub555510, 0x777),
            ]
        );

        log.borrow_mut().clear();
        let mut state = Sub549ac4State {
            enabled: true,
            dword_9ef380: 0x888,
        };
        let ret = sub_549ac4_upgrade(
            &mut state,
            [false, true, false, false, true, false],
            0x5,
            |call, eax| {
                log.borrow_mut().push((call, eax));
                match call {
                    Sub549ac4Call::Sub54933c => 77,
                    _ => 0x20,
                }
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(
            log.borrow().as_slice(),
            [
                (Sub549ac4Call::Hook(1), 0x5),
                (Sub549ac4Call::Hook(4), 0x20),
                (Sub549ac4Call::Sub54aff0, 0x20),
                (Sub549ac4Call::Sub54933c, 0x20),
                (Sub549ac4Call::Sub555510, 0x888),
            ]
        );
        log.borrow_mut().clear();
        let mut state = Sub549ac4State {
            enabled: false,
            dword_9ef380: 0x999,
        };
        let ret = sub_549ac4_upgrade(&mut state, [true; 6], 0, |call, _| {
            log.borrow_mut().push((call, 0));
            0
        });
        assert_eq!(ret, -10);
        assert!(log.borrow().is_empty());
        assert_eq!(state.dword_9ef380, 0x999);
    }

    #[test]
    fn upgrade19_sub_54ae20_group_selection_active_byte_and_lock_order() {
        let base = || {
            [
                Sub54ae20Entry {
                    value: 10,
                    active_byte_12: 1,
                    field_5: 0,
                    field_6: 0,
                    field_7: 100,
                    group: 5,
                },
                Sub54ae20Entry {
                    value: 20,
                    active_byte_12: 0,
                    field_5: 0,
                    field_6: 0,
                    field_7: 200,
                    group: 5,
                },
                Sub54ae20Entry {
                    value: -1,
                    active_byte_12: 1,
                    field_5: 0,
                    field_6: 0,
                    field_7: 300,
                    group: 5,
                },
                Sub54ae20Entry {
                    value: 10,
                    active_byte_12: 1,
                    field_5: 0,
                    field_6: 0,
                    field_7: 400,
                    group: 6,
                },
                Sub54ae20Entry {
                    value: 0,
                    active_byte_12: 1,
                    field_5: 0,
                    field_6: 0,
                    field_7: 500,
                    group: 5,
                },
                Sub54ae20Entry {
                    value: 10,
                    active_byte_12: 1,
                    field_5: 0,
                    field_6: 0,
                    field_7: 600,
                    group: 0,
                },
            ]
        };
        let log = RefCell::new(Vec::<String>::new());
        let mut entries = base();
        let ret = sub_54ae20_upgrade(
            true,
            0xa5,
            3,
            4,
            |eax| log.borrow_mut().push(format!("enter {eax:#x}")),
            || log.borrow_mut().push("leave".into()),
            |arg| {
                log.borrow_mut().push(format!("lookup {arg:#x}"));
                4
            },
            &mut entries,
        );
        assert_eq!(ret, 0);
        let target = 4i32 << 16;
        assert_eq!(entries[0].field_6, target);
        assert_eq!(entries[0].field_5, (target - 100) / 3);
        assert_eq!(entries[1].field_5, 0);
        assert_eq!(entries[2].field_5, 0);
        assert_eq!(entries[3].field_5, 0);
        assert_eq!(entries[4].field_6, target);
        assert_eq!(entries[4].field_5, (target - 500) / 3);
        assert_eq!(entries[5].field_5, 0);
        assert_eq!(
            log.borrow().as_slice(),
            ["enter 0xa5", "lookup 0xa5", "leave"]
        );

        // Divisor <= 0 clamps to 1; group 0 updates the selected entry only.
        log.borrow_mut().clear();
        let mut entries = base();
        let ret = sub_54ae20_upgrade(true, 0xa5, 0, 4, |_| {}, || {}, |_| 5, &mut entries);
        assert_eq!(ret, 0);
        assert_eq!(entries[5].field_6, target);
        assert_eq!(entries[5].field_5, target - 600);
        assert_eq!(entries[0].field_5, 0);

        log.borrow_mut().clear();
        let mut entries = base();
        let ret = sub_54ae20_upgrade(
            true,
            0xa5,
            3,
            4,
            |eax| log.borrow_mut().push(format!("enter {eax:#x}")),
            || log.borrow_mut().push("leave".into()),
            |_| -1,
            &mut entries,
        );
        assert_eq!(ret, -8);
        assert_eq!(log.borrow().as_slice(), ["enter 0xa5", "leave"]);
        log.borrow_mut().clear();
        let mut entries = base();
        let ret = sub_54ae20_upgrade(
            false,
            0xa5,
            3,
            4,
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            &mut entries,
        );
        assert_eq!(ret, -10);
    }
}
