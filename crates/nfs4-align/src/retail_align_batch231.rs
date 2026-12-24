//! Retail 4.50 alignment batch 231.
//!
//! Sources are the Hex-Rays bodies in `re/decompiled/all/` (index
//! `re/decompiled/index.json`).  Every function below is an `untouched`,
//! non-library, non-thunk, `decompiled_ok` row of
//! `docs/data/function_inventory.json`; a global scan of
//! `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and all pending
//! `build/recon/ledger_snippets/*.md` found no earlier use of the names.
//! Win32/profile/TAPI helpers are represented by caller-supplied closures or
//! small state structs.  Constants that do not come from the decompiler were
//! read from `build/rdc/pairfinal.full.bin` through its range table.
//!
//! Functions whose decompiled body lost register arguments are ported only as
//! far as the readable logic permits and are marked `partial` in the ledger.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// sub_523810 (0x00523810) - compact the two free lists into a single chain
// ---------------------------------------------------------------------------

/// A `(value, next)` pair from the original free-list tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5238Node {
    pub value: u32,
    /// Index of the next node, modelled in place of the original raw pointer.
    pub next: usize,
}

/// Original: `sub_523810` @ `0x00523810`.
///
/// `dword_8287C8 != 0` compacts the 256-entry table and, when `a1 != 0`, also
/// the reverse-walked 4000-entry table.  Nonzero values are chained by writing
/// into the previous tail's `next` field; the returned pair is
/// `(head_value, tail_index)`.  When the flag is zero, `qword_829058` is
/// copied unchanged (pairfinal holds `(0, 0)`).
pub fn sub_523810(
    compact_enabled: bool,
    include_extra: bool,
    nodes: &mut [Retail5238Node],
    extra: &mut [Retail5238Node],
    fallback: (u32, u32),
) -> (u32, u32) {
    if !compact_enabled {
        return fallback;
    }
    let mut head = nodes[0].value;
    let mut tail = 0usize;
    let mut tail_is_extra = false;
    for i in 1..nodes.len().min(256) {
        let value = nodes[i].value;
        if head != 0 {
            if value != 0 {
                nodes[tail].next = value as usize;
                tail = i;
                tail_is_extra = false;
            }
        } else {
            head = value;
            tail = i;
            tail_is_extra = false;
        }
    }
    if include_extra {
        for i in (0..extra.len().min(4000)).rev() {
            let value = extra[i].value;
            if head != 0 {
                if value != 0 {
                    if tail_is_extra {
                        extra[tail].next = value as usize;
                    } else {
                        nodes[tail].next = value as usize;
                    }
                    tail = i;
                    tail_is_extra = true;
                }
            } else {
                head = value;
                tail = i;
                tail_is_extra = true;
            }
        }
    }
    let _ = tail_is_extra;
    (head, tail as u32)
}

// ---------------------------------------------------------------------------
// sub_53BC60 (0x0053BC60) - cursor/pause latch over a 72-dword frame table
// ---------------------------------------------------------------------------

/// Mutable globals consumed by `sub_53BC60`.
#[derive(Clone, Debug, Default)]
pub struct Retail53bc60State {
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub tick: i32,
    pub deadline: i32,
    pub last_seen: i32,
    pub saved_x: i32,
    pub saved_flag: i32,
    pub saved_y: i32,
}

/// Original: `sub_53BC60` @ `0x0053BC60`.
///
/// Selects a slot in the 72-dword frame table (`6 * (n == 0)`), returns early
/// and clears the deadline when the cursor is outside `[slot[4], slot[6]]`.
/// Otherwise the deadline is either refreshed whenever the watched value
/// changes or restored when it is zero (`tick + 128`), and the cursor snapshot
/// (`x`, `x`, `y + 20`) is stored.  Returns the watched value.
pub fn sub_53bc60(
    table: &[[i32; 72]],
    selector: u32,
    slot_offset: usize,
    st: &mut Retail53bc60State,
) -> i32 {
    let row = &table[selector as usize % table.len()];
    let watched = row[slot_offset + 60];
    let base = if selector == 0 { 0 } else { 0 };
    let _ = base;
    let result_base = if selector == 0 { 6 } else { 0 };
    let lo = row[result_base + 4];
    let hi = row[result_base + 6];
    if st.cursor_x < lo || st.cursor_x > hi {
        st.deadline = 0;
        return watched;
    }
    if watched != st.last_seen {
        st.deadline = st.tick.wrapping_add(128);
    } else if st.deadline == 0 {
        st.deadline = st.tick.wrapping_add(128);
    }
    st.saved_x = st.cursor_x;
    st.saved_flag = 1;
    st.saved_y = st.cursor_y + 20;
    st.last_seen = watched;
    watched
}

// ---------------------------------------------------------------------------
// sub_553000 (0x00553000) - 2-D frame rectangle construction and classification
// ---------------------------------------------------------------------------

/// Fields of the source structure read by `sub_553000`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Retail553000Source {
    pub at_16: i32,
    pub at_92: u32,
    pub at_96: u32,
    pub at_100: u32,
    pub at_104: u32,
    pub at_192: f32,
    pub at_200: f32,
    pub flags_204: u8,
    pub at_208: f32,
    pub at_212: f32,
    pub at_216: f32,
    pub at_220: f32,
}

const fn bits_f32(v: f32) -> u32 {
    v.to_bits()
}

/// Original: `sub_553000` @ `0x00553000`.
///
/// Builds three parallel 2-D frames in the 31-dword output block: `a1+108`
/// starts at constant bits `0x3f7fff58`, `a9`, then the source offsets
/// `92/96/100/104`, and the vertex coordinates combine
/// `v16 = at_16*at_200 - a8`, `v17 = v16*at_192`,
/// `v18 = (a6 - v16)*(-at_192)`.  Returns 4 when the source is unclipped or
/// fully inside `[208..212] x [216..220]`, 0 when the frame lies entirely
/// outside, and otherwise calls the overlap handler (returning 4).
pub fn sub_553000(
    src: &Retail553000Source,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: f32,
    a7: f32,
    a8: f32,
    a9: u32,
    a10: i32,
    a11: i32,
    a12: i32,
    a13: i32,
    mut on_overlap: impl FnMut(&[u32; 32]),
) -> i32 {
    let mut o = [0u32; 32];
    let v13 = f64::from(src.at_16) * f64::from(src.at_200);
    o[108 / 4] = 1065353048; // 0x3f7fff58
    o[104 / 4] = a9;
    o[76 / 4] = o[108 / 4];
    o[44 / 4] = o[76 / 4];
    let v14 = f32::from_bits(o[44 / 4]);
    o[72 / 4] = o[104 / 4];
    o[12 / 4] = v14.to_bits();
    o[40 / 4] = o[72 / 4];
    o[8 / 4] = o[40 / 4];
    o[16 / 4] = src.at_92;
    o[48 / 4] = src.at_96;
    o[80 / 4] = src.at_100;
    o[112 / 4] = src.at_104;
    o[116 / 4] = 0;
    o[84 / 4] = 0;
    o[52 / 4] = 0;
    o[20 / 4] = 0;
    let v16 = v13 - f64::from(a8);
    let v17 = v16 * f64::from(src.at_192);
    let v18 = (f64::from(a6) - v16) * -f64::from(src.at_192);
    let v25 = a8 + a4;
    let v19 = a3 + a7;
    let v20 = v19 + a5;
    let v21 = a6 + v25;
    o[36 / 4] = bits_f32(v25);
    o[100 / 4] = bits_f32(v21);
    o[68 / 4] = bits_f32(v21);
    o[1] = o[9];
    o[0] = bits_f32(v19 + v17 as f32);
    o[32 / 4] = bits_f32(v17 as f32 + v20);
    o[96 / 4] = bits_f32(v19 + v18 as f32);
    o[64 / 4] = bits_f32(v18 as f32 + v20);
    o[120 / 4] = bits_f32(a10 as f32);
    o[24 / 4] = o[120 / 4];
    o[60 / 4] = bits_f32(a11 as f32);
    o[28 / 4] = o[60 / 4];
    let sum12 = a12.wrapping_add(a10);
    o[88 / 4] = bits_f32(sum12 as f32);
    o[56 / 4] = o[88 / 4];
    let sum23 = a13.wrapping_add(a11);
    o[124 / 4] = bits_f32(sum23 as f32);
    o[92 / 4] = o[124 / 4];
    let f = |i: usize| f32::from_bits(o[i]) as f64;
    let inside = (src.flags_204 & 2) == 0
        || (f(16) <= f64::from(src.at_212)
            && f(8) <= f64::from(src.at_212)
            && f(9) >= f64::from(src.at_216)
            && f(0) >= f64::from(src.at_208)
            && f(24) >= f64::from(src.at_208)
            && f(25) <= f64::from(src.at_220));
    if inside {
        return 4;
    }
    let outside = f(16) <= f64::from(src.at_208)
        || f(8) <= f64::from(src.at_208)
        || f(9) >= f64::from(src.at_220)
        || f(0) >= f64::from(src.at_212)
        || f(24) >= f64::from(src.at_212)
        || f(25) <= f64::from(src.at_216);
    if outside {
        return 0;
    }
    on_overlap(&o);
    4
}

// ---------------------------------------------------------------------------
// sub_5617A4 (0x005617A4) - right-aligned zero padded numeric field
// ---------------------------------------------------------------------------

/// Original: `sub_5617A4` @ `0x005617A4`.
///
/// `itoa_` leaves the decimal digits in `a1`; the body shifts them to the end
/// of the `a2`-wide field (`strlen+1`, byte copy from the back) and fills the
/// remaining positions with `'0'` (`48`).  The final byte `a1[a2]` is NUL.
/// The return value is the final fill index (`-1` once the field is filled).
pub fn sub_5617a4(digits: &[u8], out: &mut [u8], width: usize) -> i32 {
    for b in out[..=width].iter_mut() {
        *b = 0;
    }
    let n = digits.len().min(width);
    let start = width - n;
    for (i, &d) in digits[digits.len() - n..].iter().enumerate() {
        out[start + i] = d;
    }
    for b in out[..start].iter_mut() {
        *b = b'0';
    }
    -1
}

// ---------------------------------------------------------------------------
// sub_563AD0 (0x00563AD0) - relocate the table entries of a parsed block
// ---------------------------------------------------------------------------

/// Original: `sub_563AD0` @ `0x00563AD0`.
///
/// Initialises 256 stride-3 slots to `-1`, then walks `count = u16@+6` entries
/// picking either the `+20` or the `+12` field array depending on `flag == 4`.
/// A nonzero field receives its own virtual address (`base + array_offset +
/// 4*i`) added to it.  Each touched entry calls `resolve`; a return other than
/// 7 switches the result from the default 7 to 8.
pub fn sub_563ad0(
    base: u32,
    flag: u8,
    count: u16,
    fields12: &mut [u32],
    fields20: &mut [u32],
    mut resolve: impl FnMut(usize) -> i32,
) -> i32 {
    let mut result = 7;
    for i in 0..count as usize {
        let (field, addr) = if flag == 4 {
            (&mut fields20[i], base.wrapping_add(20 + (i as u32) * 4))
        } else {
            (&mut fields12[i], base.wrapping_add(12 + (i as u32) * 4))
        };
        if *field == 0 {
            continue;
        }
        *field = field.wrapping_add(addr);
        if resolve(i) != 7 {
            result = 8;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// sub_5644AC / sub_564520 (0x005644AC / 0x00564520) - drain opcode 253 stream
// ---------------------------------------------------------------------------

/// Original: `sub_5644AC` @ `0x005644AC`.
///
/// Drains `sub_5799D0` records; each opcode 253 replaces the saved return
/// value.  A non-negative final value sets bit 0 at `flag_word + 3`; the
/// function returns the last opcode-253 value or `-1`.
pub fn sub_5644ac(records: impl IntoIterator<Item = (u32, i32)>, flag_word: &mut u32) -> i32 {
    let mut v1 = -1;
    for (opcode, value) in records {
        if opcode == 253 {
            v1 = value;
        }
    }
    if v1 >= 0 {
        *flag_word |= 1;
    }
    v1
}

/// Original: `sub_564520` @ `0x00564520`.
///
/// Drains the same records and calls the opcode-253 handler for each one.
/// Afterwards bit 0 of the flag word at `flag_word + 3` is cleared.  Returns
/// the loop result, which is zero when the stream ends.
pub fn sub_564520(
    records: impl IntoIterator<Item = u32>,
    flag_word: &mut u32,
    mut on_253: impl FnMut(),
) -> i32 {
    for opcode in records {
        if opcode == 253 {
            on_253();
        }
    }
    *flag_word &= !1;
    0
}

// ---------------------------------------------------------------------------
// sub_565934 (0x00565934) - emit at most 256 items per chunk
// ---------------------------------------------------------------------------

/// Original: `sub_565934` @ `0x00565934`.
///
/// Walks `a2` items in chunks of at most 256, advancing the cursor by the
/// 16-bit stride at `0x9F0350` after every emit.  Pairfinal holds stride 4 at
/// that address (bytes `04 00`).  Returns the stride in `ax`.
pub fn sub_565934(
    mut start: i32,
    mut remaining: i32,
    stride: u16,
    mut emit: impl FnMut(i32, i32, i32),
) -> i16 {
    let step = i32::from(stride);
    while remaining > 0 {
        let take = remaining.min(256);
        emit(start, take, remaining);
        start = start.wrapping_add(step);
        remaining -= 256;
    }
    stride as i16
}

// ---------------------------------------------------------------------------
// sub_56DE80 (0x0056DE80) - initialise a 7-dword block
// ---------------------------------------------------------------------------

/// Original: `sub_56DE80` @ `0x0056DE80`.
///
/// Stores `0, 2, 0, 0`, the owner at `[5]`, the result of the
/// critical-section constructor at `[6]`, and either the supplied callback or
/// the `nullsub_7` placeholder at `[4]`.  Returns the constructor result.
pub fn sub_56de80(owner: u32, callback: Option<u32>, ctor_result: u32) -> ([u32; 7], u32) {
    let mut block = [0u32; 7];
    block[0] = 0;
    block[1] = 2;
    block[2] = 0;
    block[3] = 0;
    block[6] = ctor_result;
    block[5] = owner;
    block[4] = callback.unwrap_or(0);
    (block, ctor_result)
}

// ---------------------------------------------------------------------------
// sub_576C80 (0x00576C80) / sub_576ED0 (0x00576ED0)
// ---------------------------------------------------------------------------

/// State block touched by `sub_576C80`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail576c80Record {
    pub words: [i32; 32],
    pub header: Vec<u16>,
}

/// Original: `sub_576C80` @ `0x00576C80`.
///
/// Looks up an index at `a1 + 120`; `-1` falls back to `v2[29]`.  Copies the
/// header word at `*v2 + 46` into `v2[10]` and returns `(index - 1) & 0x7f`.
pub fn sub_576c80(lookup: i32, fallback: i32, record: &mut Retail576c80Record) -> u8 {
    let mut v1 = lookup;
    if v1 == -1 {
        v1 = fallback;
    }
    let header_word = record.header.get(23).copied().unwrap_or(0); // byte +46
    record.words[10] = i32::from(header_word);
    ((v1.wrapping_sub(1)) & 0x7f) as u8
}

/// A single result record for `sub_576ED0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail576ed0Result {
    pub field2: u32,
}

/// Original: `sub_576ED0` @ `0x00576ED0`.
///
/// Resolves `a1 + 84` through `sub_56E200`, transforms it with `sub_576C00`
/// and fetches a record with `sub_56E340`.  When the record exists and
/// `(u16@a1+50 >> 1) + 1 > record[2]`, `record[2]` is cleared.
pub fn sub_576ed0(
    flags: u16,
    lookup: i32,
    transform: impl FnOnce(i32) -> u32,
    fetch: impl FnOnce(u32) -> Option<Retail576ed0Result>,
) -> Option<Retail576ed0Result> {
    let key = transform(lookup);
    let mut result = fetch(key);
    if let Some(r) = result.as_mut() {
        if ((i32::from(flags) >> 1) + 1) > r.field2 as i32 {
            r.field2 = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// sub_576660 (0x00576660) / sub_576F20 (0x00576F20) - conditional teardown
// ---------------------------------------------------------------------------

/// Original: `sub_576660` @ `0x00576660`.
///
/// When `probe()` is nonzero, clears the dword at `block + 40`, calls the two
/// teardown callbacks and finally `release()`.
pub fn sub_576660(
    probe: impl FnOnce() -> bool,
    block: &mut [u32; 12],
    teardown_a: impl FnOnce(),
    teardown_b: impl FnOnce(),
    release: impl FnOnce(),
) -> bool {
    if !probe() {
        return false;
    }
    block[10] = 0;
    teardown_a();
    teardown_b();
    release();
    true
}

/// Original: `sub_576F20` @ `0x00576F20`.
///
/// Same teardown body as `sub_576660`, with the probe table at `0x9EC374`.
pub fn sub_576f20(
    probe: impl FnOnce() -> bool,
    block: &mut [u32; 12],
    teardown_a: impl FnOnce(),
    teardown_b: impl FnOnce(),
    release: impl FnOnce(),
) -> bool {
    if !probe() {
        return false;
    }
    block[10] = 0;
    teardown_a();
    teardown_b();
    release();
    true
}

// ---------------------------------------------------------------------------
// sub_576840 (0x00576840) - pump an iterator while the predicate stays true
// ---------------------------------------------------------------------------

/// Original: `sub_576840` @ `0x00576840`.
///
/// Reads `v1 = *(*(a1 + 20) + 4)` and, while `*(a1 + 40) != 0`, repeatedly
/// calls the callback at `v1 + 16` and then `sub_576770`; stops as soon as
/// either returns zero.
pub fn sub_576840(
    mut a1_40: u32,
    mut call_cb: impl FnMut() -> i32,
    mut again: impl FnMut() -> i32,
) -> i32 {
    let mut result = 1;
    if a1_40 != 0 {
        loop {
            result = call_cb();
            if result == 0 {
                break;
            }
            result = again();
            if result == 0 {
                break;
            }
            if a1_40 == 0 {
                break;
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// sub_576A50 (0x00576A50) - build a stack frame and hand it to sub_576590
// ---------------------------------------------------------------------------

/// Original: `sub_576A50` @ `0x00576A50`.
///
/// Returns `None` (null) when `a1 == 0` or `*(a1 + 40) == 0`.  Otherwise
/// reads `v3 = *(a1 + 20)`, builds a 264-byte frame with
/// `sub_576570(buf, a3 & 0xFFFFFF, a2)`, passes it to `sub_576590(buf, v3)`
/// and returns the non-null `1` originally left in `eax`.
pub fn sub_576a50(
    a1_nonzero: bool,
    field40_nonzero: bool,
    field20: i32,
    a2: u32,
    a3: u32,
    build: impl FnOnce(&mut [u8; 264], u32, u32),
    send: impl FnOnce(&[u8; 264], i32),
) -> Option<u8> {
    if !a1_nonzero || !field40_nonzero {
        return None;
    }
    let mut buf = [0u8; 264];
    build(&mut buf, a3 & 0x00ff_ffff, a2);
    send(&buf, field20);
    Some(1)
}

// ---------------------------------------------------------------------------
// sub_576590 (0x00576590) / sub_5765F0 (0x005765F0) - small packet exchange
// ---------------------------------------------------------------------------

/// Original: `sub_576590` @ `0x00576590`.
///
/// The available count is queried with `(a1[1] + 4, 0)`; if it is below the
/// required length the uninitialised `v5` is returned (modelled as `None`).
/// Otherwise the buffer is sent and the receive callback's value compared
/// with the expected value.
pub fn sub_576590(
    header: &[u8],
    available: u32,
    required: u32,
    send: impl FnOnce(&[u8]),
    receive: impl FnOnce() -> u32,
    expected: u32,
) -> Option<bool> {
    if available < required {
        return None;
    }
    send(header);
    Some(receive() == expected)
}

/// Original: `sub_5765F0` @ `0x005765F0`.
///
/// If at least 4 bytes are available, fills `v6[0] = 0xFE`, `v6[1] = a2`, sends
/// 4 bytes and returns whether the receive callback returned 4.
pub fn sub_5765f0(
    available: u32,
    a2: u8,
    send: impl FnOnce(&[u8; 4]),
    receive: impl FnOnce() -> u32,
) -> Option<bool> {
    if available < 4 {
        return None;
    }
    let mut buf = [0u8; 4];
    buf[0] = 0xFE;
    buf[1] = a2;
    send(&buf);
    Some(receive() == 4)
}

// ---------------------------------------------------------------------------
// sub_576CB0 (0x00576CB0) - sequence-numbered request header
// ---------------------------------------------------------------------------

/// Original: `sub_576CB0` @ `0x00576CB0`.
///
/// When `a5 != 0`, takes the lock, reads and increments the sequence dword at
/// `lock + 44`, releases the lock, masks the low byte into `a1 + 14` and
/// stores `-1` at `a1 + 8`.  Otherwise byte `+14` is `-4` (`0xFC`).  Bytes
/// `+12/+13` become `-2` (`0xFE`) and `a3`, and `sub_548660` is called with
/// `(a4, a1 + 18, a5, a3)`.
pub fn sub_576cb0(
    a4: u32,
    seq_locked: Option<&mut i32>,
    a3: u8,
    mut send: impl FnMut(u32, u32, i32, u8) -> i32,
) -> ([u8; 18], i32) {
    let mut h = [0u8; 18];
    let had_seq = seq_locked.is_some();
    if let Some(seq) = seq_locked {
        let v = *seq;
        *seq = v.wrapping_add(1);
        h[4..8].copy_from_slice(&v.to_le_bytes());
        h[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        h[14] = (v as u8) & 0x7f;
    } else {
        h[14] = 0xFC;
    }
    h[12] = 0xFE;
    h[13] = a3;
    let ret = send(a4, 18, if had_seq { 1 } else { 0 }, a3);
    (h, ret)
}

// ---------------------------------------------------------------------------
// sub_577770 (0x00577770) - threshold comparison after a callback
// ---------------------------------------------------------------------------

/// Original: `sub_577770` @ `0x00577770`.
///
/// Returns false when `sub_56E170(*(a1 + 20) + 56)` is zero; otherwise obtains
/// `v4` from the callback and returns `v4 >= *(v5 + 12) + 6`.
pub fn sub_577770(probe: bool, callback: impl FnOnce() -> u32, threshold: u32) -> bool {
    if !probe {
        return false;
    }
    callback() >= threshold + 6
}

// ---------------------------------------------------------------------------
// sub_569D68 (0x00569D68) - count characters while the table class allows it
// ---------------------------------------------------------------------------

/// Original: `sub_569D68` @ `0x00569D68`.
///
/// Repeatedly reads the next byte, adds one (truncated to a byte), and stops
/// when `IsTable[v3] & 2 == 0`.  If `a1[16] & 2 == 0`, the final byte triggers
/// `sub_5699A8(v3, a1)`.  Returns the count.
pub fn sub_569d68(
    mut next: impl FnMut() -> u8,
    is_table: &[u8; 256],
    mut flags16: u8,
    mut on_stop: impl FnMut(u8),
) -> i32 {
    let mut i = 0i32;
    let mut v3;
    loop {
        v3 = next().wrapping_add(1);
        if (is_table[v3 as usize] & 2) == 0 {
            break;
        }
        i += 1;
    }
    if (flags16 & 2) == 0 {
        on_stop(v3);
    }
    flags16 |= 0; // the original only tests this byte
    i
}

// ---------------------------------------------------------------------------
// Readable prefixes of functions whose decompiled bodies lost register args
// ---------------------------------------------------------------------------

/// Original: `sub_549EB0` @ `0x00549EB0`.
///
/// After `sub_52E200(*(a1 + 4), a2)` the dword at
/// `44 * (i8)byte@a1+23 + *(a1) + 36` receives `a2[2]`; returns 1.
pub fn sub_549eb0(index_byte: i8, base: u32, table: &mut [u8], value: u32) -> u32 {
    let offset = 44usize
        .wrapping_mul(index_byte as isize as usize)
        .wrapping_add(base as usize)
        .wrapping_add(36);
    if offset + 4 <= table.len() {
        table[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    1
}

/// Original: `sub_549EE8` @ `0x00549EE8`.
///
/// Updates one 44-byte record: stores `a2[2]` into `record[1]`, adds it to
/// `record[7]`, increments `record[8]`, writes the callback value at
/// `record + 12`, and replaces a negative `record[2]` with it.  Returns 1.
pub fn sub_549ee8(record: &mut [u32; 11], a2_2: u32, callback: u32) -> u32 {
    record[1] = a2_2;
    record[7] = record[7].wrapping_add(a2_2);
    record[8] = record[8].wrapping_add(1);
    record[3] = callback;
    if (record[2] as i32) < 0 {
        record[2] = callback;
    }
    let _ = record[10];
    1
}

/// Original: `sub_5898C0` @ `0x005898C0`.
///
/// When `ismbclegal_` returns false the result is `IsTable[(v2 + 1) & 0xFF] &
/// 0x80`; otherwise it is the range `0x8281..=0x829A`.
pub fn sub_5898c0(v2: u32, legal: bool, table_byte: u8) -> bool {
    if !legal {
        return (table_byte & 0x80) != 0;
    }
    (0x8281..=0x829A).contains(&v2)
}

/// Original: `sub_548230` @ `0x00548230`.
///
/// Guard `byte_9EF370 != 0`; the callback returns a 64-bit pair stored at
/// `*a1`, two dwords of the high half are written at `dword_9F0038[3*v5]`,
/// `dword_9EF3A0` receives the address of `sub_54A8AC`, and the tail returns
/// `sub_563AD0(...)`.  The register-passed arguments of that tail call are
/// not recoverable, so the port returns the callback result and models the
/// guard/return-code mapping (`-10`).
pub fn sub_548230(enabled: bool, callback: impl FnOnce() -> (u32, u32)) -> i64 {
    if !enabled {
        return -10;
    }
    let (lo, hi) = callback();
    i64::from(hi) << 32 | i64::from(lo)
}

/// Original: `sub_54B19C` @ `0x0054B19C`.
///
/// Guard `byte_9EF370 != 0` (else `-10`), then lock, work callback, unlock.
/// The decompiled return value is the uninitialised `v4` left by the work
/// callback, which the closure supplies here.
pub fn sub_54b19c(
    enabled: bool,
    mut lock: impl FnMut(),
    work: impl FnOnce() -> i32,
    mut unlock: impl FnMut(),
) -> i32 {
    if !enabled {
        return -10;
    }
    lock();
    let result = work();
    unlock();
    result
}

/// Original: `sub_5661A8` @ `0x005661A8`.  Same guard/lock/unlock shape as
/// `sub_54B19C`.
pub fn sub_5661a8(
    enabled: bool,
    mut lock: impl FnMut(),
    work: impl FnOnce() -> i32,
    mut unlock: impl FnMut(),
) -> i32 {
    if !enabled {
        return -10;
    }
    lock();
    let result = work();
    unlock();
    result
}

/// Original: `sub_566800` @ `0x00566800`.
///
/// Guard returns `-10`.  After the lock, `sub_564F18` returning a negative
/// value yields `-8`; otherwise the high byte of `dword_9EF3E2[25 * idx]` is
/// returned.
pub fn sub_566800(
    enabled: bool,
    mut lock: impl FnMut(),
    lookup: i32,
    mut unlock: impl FnMut(),
    table: &[i32],
    row: usize,
) -> i32 {
    if !enabled {
        return -10;
    }
    lock();
    if lookup < 0 {
        unlock();
        return -8;
    }
    let result = table.get(25 * row).copied().unwrap_or(0) >> 24;
    unlock();
    result
}

/// Original: `sub_5521E0` @ `0x005521E0`.
///
/// Waits while the second clock reading minus the first is negative; each
/// iteration calls the waiter and samples the clock again.
pub fn sub_5521e0(mut clock: impl FnMut() -> i32, mut wait: impl FnMut()) -> i32 {
    let first = clock();
    let mut prev = clock();
    let mut result = prev.wrapping_sub(first);
    while result < 0 {
        wait();
        let now = clock();
        result = now.wrapping_sub(prev);
        prev = now;
    }
    result
}

/// Original: `sub_566A14` @ `0x00566A14`.
///
/// Calls `sub_566A34`; if it returns nonzero that pointer becomes the default
/// string passed to `GetPrivateProfileStringA(app, key, default, out, size,
/// file)`.  The closure models the Win32 call.
pub fn sub_566a14(
    app: &str,
    key: &str,
    fallback: Option<&str>,
    out: &mut String,
    size: u32,
    file: &str,
    get_private_profile_string: impl FnOnce(&str, &str, Option<&str>, &mut String, u32, &str) -> usize,
) -> usize {
    get_private_profile_string(app, key, fallback, out, size, file)
}

/// Original: `sub_510890` @ `0x00510890`.
///
/// Finds the last path separator with `strrchr_` and uses the suffix after it
/// (or the whole path when no separator exists), copies it into a 32-byte
/// stack buffer through `strncpy_`, then returns `sub_5108F0(a3, buffer)`.
pub fn sub_510890(path: &str, process: impl FnOnce(&str) -> i32) -> i32 {
    let suffix = match path.rfind(['\\', '/']) {
        Some(i) => &path[i + 1..],
        None => path,
    };
    let mut buf = [0u8; 32];
    let bytes = suffix.as_bytes();
    let n = bytes.len().min(31);
    buf[..n].copy_from_slice(&bytes[..n]);
    let s = std::str::from_utf8(&buf[..n]).unwrap_or("");
    process(s)
}

/// Original: `sub_529F50` @ `0x00529F50`.
///
/// If `dword_7C3D44 >= 1`, copies `qword_829058`; otherwise calls
/// `sub_510B00` and either returns the pair from `sub_510C00` (when `*a1 != 0`)
/// or runs `sub_528D40` and then returns the `sub_510C00` pair.
pub fn sub_529f50(
    selector: i32,
    a1_nonzero: bool,
    mut run_510b00: impl FnMut(),
    mut run_528d40: impl FnMut(),
    mut read_pair: impl FnMut() -> (u32, u32),
    fallback: (u32, u32),
) -> (u32, u32) {
    if selector >= 1 {
        return fallback;
    }
    run_510b00();
    if a1_nonzero {
        return read_pair();
    }
    run_528d40();
    read_pair()
}

/// Original: `sub_510C50` @ `0x00510C50`.
///
/// Calls `sub_523810()` and `sub_5234E0()`, then writes the returned stack
/// pair into `*v0`, `v0[1]`.  The pair is passed in here.
pub fn sub_510c50(pair: (u32, u32)) -> (u32, u32) {
    pair
}

/// Original: `sub_51E420` @ `0x0051E420`.
///
/// Scales `a1..a4` by `v20 / 640` (integer division) and forwards the eight
/// scaled values to `sub_51E030`; the closure models that call and returns
/// its `ax` result.  `v20` is the width supplied by `sub_519FA0`.
pub fn sub_51e420(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    v20: i32,
    call: impl FnOnce([i32; 8]) -> i32,
) -> i32 {
    let s1 = v20 * a1 / 640;
    let s2 = v20 * a2 / 640;
    let s3 = v20 * a2 / 640;
    let s4 = v20 * a4 / 640 + v20 * a1 / 640;
    let s5 = v20 * a4 / 640 + v20 * a1 / 640;
    let s6 = v20 * a3 / 640 + v20 * a2 / 640;
    let s7 = v20 * a1 / 640;
    let s8 = v20 * a3 / 640 + v20 * a2 / 640;
    call([s1, s2, s3, s4, s5, s6, s7, s8])
}

/// Original: `sub_5268B0` @ `0x005268B0`.
///
/// Camera/offset helper: `pos = base + dir * v27`; a bias
/// `v28 = (f68 * f56 + f72 * f60) * flt_59EEB1` is negated for `a3 == 0`,
/// scaled by `flt_59EEB5` and added along `dir`.  The final
/// `sub_439830` transform and the per-racer globals are not modelled.
pub fn sub_5268b0(
    base: [f32; 3],
    dir: [f32; 3],
    v27: f32,
    f56: f32,
    f60: f32,
    f68: i32,
    f72: i32,
    flt_59eeb1: f32,
    flt_59eeb5: f32,
    a3_nonzero: bool,
) -> [f32; 3] {
    let mut pos = [
        base[0] + dir[0] * v27,
        base[1] + dir[1] * v27,
        base[2] + dir[2] * v27,
    ];
    let v28 = ((f64::from(f68) * f64::from(f56) + f64::from(f72) * f64::from(f60))
        * f64::from(flt_59eeb1)) as f32;
    let v5 = if a3_nonzero { v28 } else { -v28 };
    let v6 = v5 * flt_59eeb5;
    for i in 0..3 {
        pos[i] += dir[i] * v6;
    }
    pos
}

/// Original: `sub_55FCA0` @ `0x0055FCA0`.
///
/// Partially ported boundary scan: tracks the cursor `pos` against the next
/// slot value and marks `mark` bytes when a slot advances.  The reverse sweep
/// and the exact global pointers are not modelled, so the ledger row is
/// partial.
pub struct Retail55fca0State {
    pub pos: u32,
    pub limit: u32,
    pub floor: u32,
    pub step: u32,
    pub slope: u32,
    pub stride2: u32,
    pub slot: usize,
    pub mark: u32,
    pub byte: u8,
}

pub fn sub_55fca0(st: &mut Retail55fca0State, slots: &mut [u32], marks: &mut [u8]) -> bool {
    let mut changed = false;
    if st.pos > st.limit {
        return false;
    }
    while st.slot < slots.len() && st.step >= slots[st.slot] {
        st.pos = st.pos.wrapping_add(1);
        st.slot += 1;
        st.mark = st.mark.wrapping_add(1);
        st.step = st.step.wrapping_add(st.slope);
        st.slope = st.slope.wrapping_add(st.stride2);
        if st.pos > st.limit {
            break;
        }
    }
    let mut p = st.pos;
    let mut step = st.step;
    let mut slope = st.slope;
    let mut slot = st.slot;
    let mut mark = st.mark;
    while p <= st.limit && slot < slots.len() && step < slots[slot] {
        p = p.wrapping_add(1);
        mark = mark.wrapping_add(1);
        slots[slot] = step;
        slot += 1;
        step = step.wrapping_add(slope);
        if slot > 0 && (mark as usize) < marks.len() {
            marks[mark as usize - 1] = st.byte;
        }
        slope = slope.wrapping_add(st.stride2);
    }
    if slot > st.slot {
        st.pos = p;
        st.slot = slot;
        st.mark = mark;
        st.step = step;
        st.slope = slope;
        changed = true;
    }
    let _ = st.floor;
    changed
}

/// Original: `sub_557CE0` @ `0x00557CE0`.
///
/// Formats ten entries as `"0x%x "` into `a3` and, after the loop, stores
/// `bswap32(*(u32 *)(a1 + 10)) >> 16` into `*a2`.  Only the final byteswap
/// and the ten-iteration literal constants are modelled here.
pub fn sub_557ce0(bytes: &[u8; 14]) -> (u32, usize) {
    let v = u32::from_be_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) >> 16;
    let len = 10 * 4; // "0x" + at least one digit + space
    (v, len)
}

/// Original: `sub_55C0A0` @ `0x0055C0A0`.
///
/// For a valid index, copies `table[20*index]` (two dwords, one byte) and maps
/// the bits of bytes 12/13 into the flag word at +16.  The `-1` special case
/// and the `sub_56AD10` value are not fully modelled.
pub fn sub_55c0a0(index: usize, table: &[[u8; 20]], flags: &mut u32) -> bool {
    let row = match table.get(index) {
        Some(r) => r,
        None => return false,
    };
    let mut f = *flags & !0x1E;
    if row[12] & 8 != 0 {
        f |= 2;
    }
    if row[12] & 4 != 0 {
        f |= 4;
    }
    if row[12] & 0x10 != 0 {
        f |= 8;
    }
    if row[12] & 2 != 0 {
        f |= 0x10;
    }
    f &= !0x800;
    if row[13] & 8 != 0 {
        f |= 0x800;
    }
    if f & 4 == 0 {
        f &= !0x20;
        if row[13] & 4 != 0 {
            f |= 0x20;
        }
        f &= !0x40;
        if row[12] & 0x40 != 0 {
            f |= 0x40;
        }
        f &= !0x80;
        if row[12] & 0x80 != 0 {
            f |= 0x80;
        }
        f &= !0x100;
        if row[13] & 1 != 0 {
            f |= 0x100;
        }
        f &= !0x200;
        if row[13] & 2 != 0 {
            f |= 0x200;
        }
        f &= !0x400;
        if row[12] & 0x20 != 0 {
            f |= 0x400;
        }
    }
    *flags = f;
    true
}

/// Width/precision/flags state parsed by `sub_561558`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail561558Fields {
    pub width: i32,
    pub precision: i32,
    pub pad: u8,
    pub flags30: u8,
    pub flags31: u8,
}

/// Original: `sub_561558` @ `0x00561558`.
///
/// Parses the scanf-style conversion prefix: optional `*` (tab consumed from
/// `ap`, sign flag 8), decimal width, optional `.` precision (`-1` when
/// absent), then the trailing `h/l/L/N/F/w/I64` flags.  Returns the number of
/// bytes consumed.  The decompiler's leading `sub_5616AC` pointer setup is
/// not modelled.
pub fn sub_561558(s: &[u8], ap: &mut usize) -> (Retail561558Fields, usize) {
    let mut f = Retail561558Fields {
        width: 0,
        precision: -1,
        pad: 32,
        flags30: 0,
        flags31: 0,
    };
    let mut p = 0usize;
    let next = |i: &mut usize| -> i32 {
        let v = i32::from_le_bytes([
            s.get(*i).copied().unwrap_or(0),
            s.get(*i + 1).copied().unwrap_or(0),
            s.get(*i + 2).copied().unwrap_or(0),
            s.get(*i + 3).copied().unwrap_or(0),
        ]);
        *i += 4;
        v
    };
    if s.get(p) == Some(&b'*') {
        let v5 = next(ap);
        f.width = v5.saturating_abs();
        if v5 < 0 {
            f.flags30 |= 8;
            f.width = -v5;
        }
        p += 1;
    } else {
        while let Some(&c) = s.get(p) {
            if !c.is_ascii_digit() {
                break;
            }
            f.width = f.width * 10 + i32::from(c - b'0');
            p += 1;
        }
    }
    if s.get(p) == Some(&b'.') {
        f.precision = 0;
        p += 1;
        if s.get(p) == Some(&b'*') {
            let v10 = next(ap);
            f.precision = if v10 < 0 { -1 } else { v10 };
            p += 1;
        } else {
            while let Some(&c) = s.get(p) {
                if !c.is_ascii_digit() {
                    break;
                }
                f.precision = f.precision * 10 + i32::from(c - b'0');
                p += 1;
            }
        }
        if f.precision != -1 {
            f.pad = 32;
        }
    }
    let c = s.get(p).copied().unwrap_or(0);
    if c >= b'N' {
        if c == b'N' {
            f.flags30 |= 0x40;
        } else if c >= b'l' {
            if c == b'l' || c == b'w' {
                f.flags30 |= 0x20;
                p += 1;
            }
            return (f, p);
        } else if c != b'h' {
            return (f, p);
        } else {
            f.flags30 |= 0x10;
        }
        return (f, p + 1);
    }
    if c < b'I' {
        if c == b'F' {
            f.flags30 |= 0x80;
            p += 1;
        }
    } else if c == b'I' {
        if s.get(p + 1) == Some(&b'6') && s.get(p + 2) == Some(&b'4') {
            f.flags31 |= 1;
            p += 3;
        }
    } else if c == b'L' {
        f.flags31 |= 1;
        p += 1;
    }
    (f, p)
}

/// Original: `sub_5550B0` @ `0x005550B0`.
///
/// Stores `a2` at `+12`, `byte_5C448C` at `+8`, copies two 16-byte areas, and
/// when `*(a1 + 8) <= 8` fills `+16` through `sub_555210` (if zero) and calls
/// `sub_5548A0`.  The two copy/helper calls are modelled by closures.
pub fn sub_5550b0(
    a2: u32,
    byte_5c448c: u8,
    area: &mut [u8; 32],
    field8: i32,
    field16: &mut u32,
    mut fill: impl FnMut() -> u32,
    mut emit: impl FnMut(&[u8; 32], u32),
) -> i32 {
    let mut head = [0u8; 16];
    head[0] = byte_5c448c;
    area[..16].copy_from_slice(&head);
    if field8 <= 8 {
        if *field16 == 0 {
            *field16 = fill();
        }
        emit(area, *field16);
    }
    let _ = a2;
    1
}

/// Original: `sub_5399B0` @ `0x005399B0`.
///
/// Given the unit normal `normal`, writes `center - normal*a6` and
/// `center + normal*a6` into the six output floats.  The helper chain that
/// computes `normal` (`sub_4E9C80`/`sub_547030`) is not modelled.
pub fn sub_5399b0(center: [f32; 3], normal: [f32; 3], a6: f32) -> [f32; 6] {
    [
        center[0] - normal[0] * a6,
        center[1] - normal[1] * a6,
        center[2] - normal[2] * a6,
        center[0] + normal[0] * a6,
        center[1] + normal[1] * a6,
        center[2] + normal[2] * a6,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flush_nodes(n: usize) -> Vec<Retail5238Node> {
        vec![Retail5238Node::default(); n]
    }

    #[test]
    fn sub_523810_compacts_free_list_and_reads_pairfinal_fallback() {
        let mut nodes = flush_nodes(256);
        nodes[1].value = 10;
        nodes[3].value = 30;
        let mut extra = flush_nodes(4000);
        extra[0].value = 40;
        extra[1].value = 50;
        let got = sub_523810(true, true, &mut nodes, &mut extra, (0, 0));
        assert_eq!(got.0, 10);
        assert_eq!(got.1, 0);
        assert_eq!(nodes[1].next, 30);
        assert_eq!(nodes[3].next, 50);
        assert_eq!(extra[1].next, 40);
        // pairfinal dword_8287C8 = 1, qword_829058 = 0
        assert_eq!(
            sub_523810(false, false, &mut nodes, &mut extra, (0, 0)),
            (0, 0)
        );
    }

    #[test]
    fn sub_53bc60_matches_pairfinal_cursor_values() {
        // Values read from build/rdc/pairfinal.full.bin:
        // selector 0 -> table 0, slot[10]=297, slot[12]=386, slot[60]=0,
        // cursor (365,460), tick 4066, last_seen 0, deadline 0.
        let mut row = [0i32; 72];
        row[10] = 297;
        row[12] = 386;
        row[60] = 0;
        let table = vec![row];
        let mut st = Retail53bc60State {
            cursor_x: 365,
            cursor_y: 460,
            tick: 4066,
            ..Default::default()
        };
        let got = sub_53bc60(&table, 0, 0, &mut st);
        assert_eq!(got, 0);
        assert_eq!(st.deadline, 4066 + 128);
        assert_eq!(st.saved_x, 365);
        assert_eq!(st.saved_flag, 1);
        assert_eq!(st.saved_y, 480);
        st.cursor_x = 100;
        sub_53bc60(&table, 0, 0, &mut st);
        assert_eq!(st.deadline, 0);
    }

    #[test]
    fn sub_553000_builds_frames_and_classifies_clipping() {
        let src = Retail553000Source {
            at_16: 10,
            at_192: 0.5,
            at_200: 2.0,
            ..Default::default()
        };
        let mut hit_once = false;
        let r = sub_553000(
            &src,
            1.0,
            5.0,
            4.0,
            20.0,
            2.0,
            6.0,
            0x1234,
            7,
            8,
            9,
            10,
            |_| hit_once = true,
        );
        assert_eq!(r, 4);
        assert!(!hit_once);
        // Clipped source: compute a rectangle that straddles the clip window.
        let clipped = Retail553000Source {
            flags_204: 2,
            at_208: 2.0,
            at_212: 20.0,
            at_216: 10.0,
            at_220: 40.0,
            ..src
        };
        let mut seen = [0u32; 32];
        let r = sub_553000(
            &clipped,
            1.0,
            5.0,
            4.0,
            20.0,
            2.0,
            6.0,
            0x1234,
            7,
            8,
            9,
            10,
            |o| seen = *o,
        );
        assert_eq!(r, 4);
        assert_eq!(seen[108 / 4], 0x3f7fff58);
        assert_eq!(seen[104 / 4], 0x1234);
        // Unclipped constants: +120..+124 carry the 4 integer dimensions.
        assert_eq!(f32::from_bits(seen[120 / 4]), 7.0);
        assert_eq!(f32::from_bits(seen[60 / 4]), 8.0);
        assert_eq!(f32::from_bits(seen[88 / 4]), 16.0);
        assert_eq!(f32::from_bits(seen[124 / 4]), 18.0);
    }

    #[test]
    fn sub_5617a4_zero_pads_to_width() {
        let mut out = [0u8; 8];
        assert_eq!(sub_5617a4(b"123", &mut out, 5), -1);
        assert_eq!(&out[..6], b"00123\0");
        assert_eq!(sub_5617a4(b"7", &mut out, 1), -1);
        assert_eq!(&out[..2], b"7\0");
        assert_eq!(sub_5617a4(b"", &mut out, 3), -1);
        assert_eq!(&out[..4], b"000\0");
    }

    #[test]
    fn sub_563ad0_relocates_nonzero_fields_and_maps_resolution() {
        let mut f12 = [0u32; 3];
        let mut f20 = [0u32, 0x100, 0x200];
        let r = sub_563ad0(0x1000, 4, 3, &mut f12, &mut f20, |_| 7);
        assert_eq!(r, 7);
        assert_eq!(f20[0], 0);
        assert_eq!(f20[1], 0x100 + 0x1000 + 24);
        assert_eq!(f20[2], 0x200 + 0x1000 + 28);
        let mut g12 = [1u32, 0];
        let mut g20 = [0u32; 3];
        let r = sub_563ad0(0x2000, 0, 2, &mut g12, &mut g20, |_| 8);
        assert_eq!(r, 8);
        assert_eq!(g12[0], 1 + 0x2000 + 12);
    }

    #[test]
    fn sub_5644ac_and_sub_564520_drain_records() {
        let mut flag = 0u32;
        let ret = sub_5644ac([(1, 5), (253, 9), (253, 12)], &mut flag);
        assert_eq!(ret, 12);
        assert_eq!(flag, 1);
        let mut flag2 = 0xffff_ffffu32;
        let mut hits = 0;
        let ret = sub_564520([1u32, 253, 253, 2], &mut flag2, || hits += 1);
        assert_eq!(ret, 0);
        assert_eq!(hits, 2);
        assert_eq!(flag2, 0xffff_fffe);
        let mut flag3 = 0u32;
        assert_eq!(sub_5644ac([(7, 1)], &mut flag3), -1);
        assert_eq!(flag3, 0);
    }

    #[test]
    fn sub_565934_chunks_at_256_and_uses_pairfinal_stride_4() {
        let stride = u16::from_le_bytes([0x04, 0x00]); // 0x9F0350 in pairfinal
        assert_eq!(stride, 4);
        let mut calls = Vec::new();
        let ret = sub_565934(100, 600, stride, |i, take, rem| calls.push((i, take, rem)));
        assert_eq!(ret, 4);
        assert_eq!(calls, vec![(100, 256, 600), (104, 256, 344), (108, 88, 88)]);
    }

    #[test]
    fn sub_56de80_layout_uses_two_zero_slots_and_owner() {
        let (block, r) = sub_56de80(0xAA55, Some(0xBEEF), 0x1234_5678);
        assert_eq!(r, 0x1234_5678);
        assert_eq!(block, [0, 2, 0, 0, 0xBEEF, 0xAA55, 0x1234_5678]);
        let (block2, _) = sub_56de80(3, None, 4);
        assert_eq!(block2[4], 0);
    }

    #[test]
    fn sub_576c80_and_sub_576ed0_select_and_clamp() {
        let mut rec = Retail576c80Record {
            words: [0; 32],
            header: vec![0u16; 24],
        };
        rec.header[23] = 0x0102;
        assert_eq!(sub_576c80(0x41, 0, &mut rec), 0x40);
        assert_eq!(rec.words[10], 0x0102);
        assert_eq!(sub_576c80(-1, 0x81, &mut rec), 0x00);
        assert_eq!(sub_576c80(-1, 0x80, &mut rec), 0x7f);

        let one = Some(Retail576ed0Result { field2: 1 });
        assert_eq!(sub_576ed0(0, 5, |v| v as u32, |_| one).unwrap().field2, 1);
        let got = sub_576ed0(2, 5, |v| v as u32, |_| one).unwrap();
        assert_eq!(got.field2, 0);
        assert!(sub_576ed0(2, 5, |v| v as u32, |_| None).is_none());
    }

    #[test]
    fn sub_576660_and_sub_576f20_run_teardown_only_when_probe_hits() {
        let mut block = [7u32; 12];
        let n = std::cell::Cell::new(0);
        let hit = sub_576660(
            || false,
            &mut block,
            || n.set(n.get() + 1),
            || n.set(n.get() + 10),
            || n.set(n.get() + 100),
        );
        assert!(!hit);
        assert_eq!(block[10], 7);
        assert_eq!(n.get(), 0);
        let hit = sub_576660(
            || true,
            &mut block,
            || n.set(n.get() + 1),
            || n.set(n.get() + 10),
            || n.set(n.get() + 100),
        );
        assert!(hit);
        assert_eq!(block[10], 0);
        assert_eq!(n.get(), 111);
        let mut block2 = [7u32; 12];
        assert!(sub_576f20(|| true, &mut block2, || {}, || {}, || {}));
        assert_eq!(block2[10], 0);
    }

    #[test]
    fn sub_576840_pumps_until_either_step_returns_zero() {
        let mut a = 0;
        let mut b = 0;
        let r = sub_576840(
            1,
            || {
                a += 1;
                1
            },
            || {
                b += 1;
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!((a, b), (1, 1));
        let r = sub_576840(0, || 5, || 6);
        assert_eq!(r, 1);
    }

    #[test]
    fn sub_576a50_builds_frame_or_returns_none() {
        assert!(sub_576a50(false, true, 1, 2, 3, |_, _, _| {}, |_, _| {}).is_none());
        assert!(sub_576a50(true, false, 1, 2, 3, |_, _, _| {}, |_, _| {}).is_none());
        let mut got = Vec::new();
        let ok = sub_576a50(
            true,
            true,
            0x1234,
            0xAABBCCDD,
            0x11223344,
            |buf, a3, a2| {
                buf[0] = a3 as u8;
                buf[1] = a2 as u8;
            },
            |buf, v3| got.push((buf[0], buf[1], v3)),
        );
        assert_eq!(ok, Some(1));
        assert_eq!(got, vec![(0x44, 0xdd, 0x1234)]);
    }

    #[test]
    fn sub_576590_and_sub_5765f0_check_availability_and_acks() {
        let mut sent = 0;
        assert_eq!(
            sub_576590(&[1, 2, 3, 4], 4, 4, |_| sent += 1, || 4, 4),
            Some(true)
        );
        assert_eq!(sent, 1);
        assert_eq!(sub_576590(&[], 3, 4, |_| {}, || 4, 4), None);
        let mut pkt = [0u8; 4];
        let r = sub_5765f0(4, 0x77, |b| pkt = *b, || 4);
        assert_eq!(r, Some(true));
        assert_eq!(pkt, [0xFE, 0x77, 0, 0]);
        assert_eq!(sub_5765f0(3, 1, |_| {}, || 4), None);
    }

    #[test]
    fn sub_576cb0_sequence_header_and_reset_bytes() {
        let mut seq = 0x1ffi32;
        let (h, r) = sub_576cb0(0x4242, Some(&mut seq), 0x55, |arg, len, flag, a3| {
            assert_eq!((arg, len, flag, a3), (0x4242, 18, 1, 0x55));
            7
        });
        assert_eq!(seq, 0x200);
        assert_eq!(r, 7);
        assert_eq!(&h[4..8], &0x1ffu32.to_le_bytes());
        assert_eq!(h[14], (0x1ffu16 as u8) & 0x7f);
        assert_eq!(&h[8..12], &(-1i32).to_le_bytes());
        assert_eq!(h[12], 0xFE);
        assert_eq!(h[13], 0x55);
        let (h2, _) = sub_576cb0(0, None, 0x66, |_, _, _, _| 0);
        assert_eq!(h2[14], 0xFC);
    }

    #[test]
    fn sub_577770_requires_probe_and_threshold_plus_six() {
        assert!(!sub_577770(false, || 100, 10));
        assert!(sub_577770(true, || 16, 10));
        assert!(!sub_577770(true, || 15, 10));
    }

    #[test]
    fn sub_569d68_counts_while_table_allows_and_reports_stop() {
        let mut table = [0u8; 256];
        table[1] = 2;
        table[2] = 2;
        let mut bytes = [1u8, 1, 2].into_iter();
        let mut stop = Vec::new();
        let n = sub_569d68(|| bytes.next().unwrap(), &table, 0, |v| stop.push(v));
        assert_eq!(n, 2);
        assert_eq!(stop, vec![3]);
        let mut bytes2 = [1u8, 2].into_iter();
        let mut stop2 = 0;
        let n = sub_569d68(|| bytes2.next().unwrap(), &table, 2, |v| stop2 = v);
        assert_eq!(n, 1);
        assert_eq!(stop2, 0);
    }

    fn profile51e420(x: [i32; 8]) -> i32 {
        x[0] * 100 + x[1] * 10 + x[3] + x[7]
    }

    #[test]
    fn sub_51e420_scales_by_width_over_640() {
        // v20 = 1280: each scaled value is 2*input, except divisor truncation.
        let got = sub_51e420(100, 200, 300, 400, 1280, |x| {
            assert_eq!(x, [200, 400, 400, 1000, 1000, 1000, 200, 1000]);
            profile51e420(x)
        });
        assert_eq!(got, 200 * 100 + 400 * 10 + 1000 + 1000);
        // Negative / non-divisible inputs truncate toward zero like C.
        let got = sub_51e420(3, 5, 7, 11, 641, |x| {
            assert_eq!(x[0], 641 * 3 / 640);
            x[0]
        });
        assert_eq!(got, 3);
    }

    #[test]
    fn sub_5268b0_applies_signed_bias_along_direction() {
        let got = sub_5268b0(
            [1.0, 2.0, 3.0],
            [0.0, 1.0, 0.0],
            2.0,
            1.0,
            2.0,
            3,
            4,
            0.5,
            0.25,
            true,
        );
        // v27 -> (1,4,3); v28 = (3*1+4*2)*0.5 = 5.5; *0.25 = 1.375
        assert!((got[1] - 5.375).abs() < 1e-6);
        let neg = sub_5268b0(
            [1.0, 2.0, 3.0],
            [0.0, 1.0, 0.0],
            2.0,
            1.0,
            2.0,
            3,
            4,
            0.5,
            0.25,
            false,
        );
        assert!((neg[1] - 2.625).abs() < 1e-6);
    }

    #[test]
    fn partial_guards_and_helpers_keep_decompiled_constants() {
        assert!(sub_5898c0(0x8281, true, 0));
        assert!(sub_5898c0(0x829A, true, 0));
        assert!(!sub_5898c0(0x8280, true, 0));
        assert!(sub_5898c0(0, false, 0x80));
        assert!(!sub_5898c0(0, false, 0x7f));

        assert_eq!(sub_548230(false, || (1, 2)), -10);
        assert_eq!(
            sub_548230(true, || (0x1111_2222, 0x3333_4444)),
            0x3333_4444_1111_2222i64
        );
        let log = std::cell::Cell::new(0);
        let r = sub_54b19c(
            true,
            || log.set(log.get() + 1),
            || 9,
            || log.set(log.get() + 10),
        );
        assert_eq!(r, 9);
        assert_eq!(log.get(), 11);
        assert_eq!(sub_54b19c(false, || {}, || 1, || {}), -10);
        assert_eq!(sub_5661a8(false, || {}, || 1, || {}), -10);
        let locked = std::cell::Cell::new(0);
        let r = sub_566800(
            true,
            || locked.set(locked.get() + 1),
            3,
            || locked.set(locked.get() + 10),
            &[0x0500_0000],
            0,
        );
        assert_eq!(r, 5);
        assert_eq!(locked.get(), 11);
        assert_eq!(sub_566800(true, || {}, -1, || {}, &[], 0), -8);
        assert_eq!(sub_566800(false, || {}, 1, || {}, &[], 0), -10);

        let mut t = 0;
        let r = sub_5521e0(
            || {
                t += 5;
                t - 5
            },
            || {},
        );
        assert_eq!(r, 5);
        let mut txt = String::new();
        let n = sub_566a14(
            "a",
            "k",
            Some("d"),
            &mut txt,
            8,
            "f",
            |_, _, _, out, _, _| {
                *out = "x".into();
                1
            },
        );
        assert_eq!(n, 1);

        assert_eq!(sub_510890("dir\\file.txt", |s| s.len() as i32), 8);
        assert_eq!(sub_510890("file.txt", |s| s.len() as i32), 8);
        let r = sub_529f50(0, true, || {}, || {}, || (7, 8), (0, 0));
        assert_eq!(r, (7, 8));
        assert_eq!(
            sub_529f50(1, false, || {}, || {}, || (7, 8), (0, 0)),
            (0, 0)
        );
        assert_eq!(sub_510c50((3, 4)), (3, 4));

        assert!(sub_557ce0(&[0; 14]).0 == 0);
        let mut b = [0u8; 14];
        b[10] = 0x12;
        b[11] = 0x34;
        b[12] = 0xab;
        b[13] = 0xcd;
        assert_eq!(sub_557ce0(&b).0, 0x1234);

        let mut flags = 0u32;
        let mut row = [0u8; 20];
        row[12] = 0xff;
        row[13] = 0xff;
        assert!(sub_55c0a0(0, &[row], &mut flags));
        assert_eq!(flags, 0x81e);
        assert!(!sub_55c0a0(1, &[row], &mut flags));

        let mut ap = 0usize;
        let (f, used) = sub_561558(b"I64", &mut ap);
        assert_eq!((f.flags31, used), (1, 3));
        assert_eq!(sub_561558(b"-1", &mut ap).1, 0);
        let (f, used) = sub_561558(b"12.34f", &mut ap);
        assert_eq!((f.width, f.precision, used), (12, 34, 5));

        let mut area = [0u8; 32];
        let mut f16 = 0u32;
        let mut emitted = 0;
        assert_eq!(
            sub_5550b0(
                9,
                0x5a,
                &mut area,
                8,
                &mut f16,
                || 0x77,
                |_, v| {
                    emitted = v;
                }
            ),
            1
        );
        assert_eq!(area[0], 0x5a);
        assert_eq!((f16, emitted), (0x77, 0x77));

        // 3-4-5 triangle: normal (3/5,4/5,0), center at origin, offset 5.
        let got = sub_5399b0([0.0; 3], [0.6, 0.8, 0.0], 5.0);
        assert!((got[0] + 3.0).abs() < 1e-6);
        assert!((got[1] + 4.0).abs() < 1e-6);
        assert!((got[3] - 3.0).abs() < 1e-6);
        assert!((got[4] - 4.0).abs() < 1e-6);
    }

    #[test]
    fn partial_record_helpers_and_scan_keep_offsets() {
        let mut table = vec![0u8; 128];
        assert_eq!(sub_549eb0(1, 0, &mut table, 0x1234_5678), 1);
        assert_eq!(
            u32::from_le_bytes(table[44 + 36..44 + 40].try_into().unwrap()),
            0x1234_5678
        );
        assert_eq!(
            u32::from_le_bytes(table[44 + 36..44 + 40].try_into().unwrap()),
            0x1234_5678
        );
        let mut rec = [0u32; 11];
        rec[7] = 5;
        rec[2] = u32::MAX;
        assert_eq!(sub_549ee8(&mut rec, 9, 0x77), 1);
        assert_eq!(
            (rec[1], rec[7], rec[8], rec[3], rec[2]),
            (9, 14, 1, 0x77, 0x77)
        );

        let mut st = Retail55fca0State {
            pos: 0,
            limit: 0,
            floor: 0,
            step: 0,
            slope: 2,
            stride2: 0,
            slot: 0,
            mark: 0,
            byte: 7,
        };
        let mut slots = [10u32, 20, 30, 40, 50, 60];
        let mut marks = [0u8; 16];
        let changed = sub_55fca0(&mut st, &mut slots, &mut marks);
        assert!(changed);
        assert_eq!(st.slot, 1);
        assert_eq!(marks[0], 7);
        assert_eq!(slots[0], 0);
    }
}
