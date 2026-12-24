//! Alignment batch 176: retail 4.50 functions in `0x00400000..0x00480000`.
//!
//! Every function restates one `re/decompiled/all/*.c` body as safe Rust.
//! Numeric tests pin the Hex-Rays constants and the retail capture values in
//! `build/rdc/pairfinal.full.bin` (little-endian, image base `0x400000`).
#![allow(dead_code)]

/// pairfinal `flt_592AC2 = 0x3C000000 = 0.0078125`, used by `sub_43F630`.
pub const RETAIL_ANGLE_STEP_BITS: u32 = 0x3c00_0000;
/// pairfinal `flt_592AC6 = 0xBE800000 = -0.25`, the wheel-angle bias.
pub const RETAIL_ANGLE_BIAS_BITS: u32 = 0xbe80_0000;
/// pairfinal `flt_592ACA = 0x40C90FDB = 2*pi` (f32), the turn factor.
pub const RETAIL_TWO_PI_BITS: u32 = 0x40c9_0fdb;
/// `sub_440550` compares the body's +128 dword against 1060437492
/// (`0x3F34FDF4`, f32 0.707000017).
pub const RETAIL_BODY_SPEED_LIMIT: i32 = 0x3f34_fdf4;
/// `sub_440550` sets the timer at +232 to 64 when the speed gate passes.
pub const RETAIL_BODY_TIMER: i32 = 64;
/// `sub_40CBD0` state pair captured in pairfinal: `dword_5B2C44 = 0xB597`,
/// `dword_5B2C48 = 0x04DF7493`, product `0xDD39B1B5`, new low word `0xB1B5`.
pub const RETAIL_PRNG_STATE_5B2C44: u32 = 0x0000_b597;
pub const RETAIL_PRNG_MULT_5B2C48: u32 = 0x04df_7493;
pub const RETAIL_PRNG_PRODUCT: u32 = 0xdd39_b1b5;
/// pairfinal `dword_5B380C = 0xFF1A7C6B` (`-15041429`).
pub const RETAIL_COLOR_5B380C: i32 = -15_041_429;

// ---------------------------------------------------------------------------
// Predicates and small bit-table helpers
// ---------------------------------------------------------------------------

/// `sub_4059A0 @ 0x004059A0`: the +324 field must be zero, then the probe
/// receives `**(int**)(a1 + 664) >> 16` together with the two raw pointers.
pub fn sub_4059a0_probe(
    field_324: i32,
    node_first: i32,
    a1: usize,
    node_pointer: usize,
    probe: impl FnOnce(i32, usize, usize) -> i32,
) -> bool {
    field_324 == 0 && probe(node_first >> 16, a1, node_pointer) != 0
}

/// `sub_408400 @ 0x00408400`: build the three bit masks used by the retail
/// record tables: 30, 11 and 19 entries of `1 << i`.
pub fn sub_408400_bit_tables() -> ([u32; 30], [u32; 11], [u32; 19]) {
    let mut a = [0u32; 30];
    for (i, slot) in a.iter_mut().enumerate() {
        *slot = 1u32 << i;
    }
    let mut b = [0u32; 11];
    for (i, slot) in b.iter_mut().enumerate() {
        *slot = 1u32 << i;
    }
    let mut c = [0u32; 19];
    for (i, slot) in c.iter_mut().enumerate() {
        *slot = 1u32 << i;
    }
    (a, b, c)
}

/// `sub_40CB50 @ 0x0040CB50`: both flag masks must be present and the cached
/// entry must not satisfy the probe; a rebuild of zero reports success.
/// Returns `(result, cached_after)`.
pub fn sub_40cb50_refresh(
    flags_1448: u8,
    flags_504: u8,
    cached: i32,
    probe: impl FnOnce(i32) -> bool,
    rebuild: impl FnOnce() -> i32,
) -> (bool, i32) {
    if (flags_1448 & 2) != 0 && (flags_504 & 0x10) != 0 && !probe(cached) {
        let next = rebuild();
        if next == 0 {
            return (true, 0);
        }
        return (false, next);
    }
    (false, cached)
}

/// State mutated by `sub_40CBD0 @ 0x0040CBD0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub40cbd0State {
    pub seed_5b2c44: u32,
    pub multiplier_5b2c48: u32,
    pub product_689dbc: u32,
    pub field_1500: u32,
    pub flags_1448: u8,
    pub byte_4: u8,
    pub field_1660: i32,
    pub counter_5cca3c: i32,
}

impl Default for Sub40cbd0State {
    fn default() -> Self {
        Self {
            seed_5b2c44: RETAIL_PRNG_STATE_5B2C44,
            multiplier_5b2c48: RETAIL_PRNG_MULT_5B2C48,
            product_689dbc: 0,
            field_1500: 0,
            flags_1448: 0,
            byte_4: 0xff,
            field_1660: 7,
            counter_5cca3c: 0,
        }
    }
}

/// `sub_40CBD0 @ 0x0040CBD0`: multiply the two PRNG state words, keep only
/// the low 16 bits, and derive `field_1500` from the 64-bit result of the
/// `sub_41D840` call: `((u32)(v2 * high32(v2)) >> 16) + 1`.
pub fn sub_40cbd0_step(state: &mut Sub40cbd0State, random64: u64) -> u32 {
    let product = state.multiplier_5b2c48.wrapping_mul(state.seed_5b2c44);
    state.product_689dbc = product;
    state.seed_5b2c44 = product & 0xffff;
    let low = random64 as u32;
    let high = (random64 >> 32) as u32;
    state.field_1500 = (low.wrapping_mul(high) >> 16) + 1;
    state.field_1660 = 0;
    state.byte_4 = 0;
    state.flags_1448 |= 4;
    state.counter_5cca3c = state.counter_5cca3c.wrapping_add(1);
    state.field_1500
}

/// `sub_439AB0 @ 0x00439AB0`: a non-null node whose +68 object has bit 0x20
/// set in its +8 byte short-circuits the float predicate. Returns `(result,
/// fallback_called)`.
pub fn sub_439ab0_flag_or_probe(
    node_present: bool,
    child_68_present: bool,
    child_flag_8: u8,
    fallback: impl FnOnce() -> bool,
) -> (bool, bool) {
    if node_present && child_68_present && (child_flag_8 & 0x20) != 0 {
        return (true, false);
    }
    (fallback(), true)
}

/// `sub_47A570 @ 0x0047A570`: set bit 7 in the +8 byte, clear bit 5, then
/// return whatever `sub_47A3F0` yields.
pub fn sub_47a570_activate(flags_8: &mut u8, after: impl FnOnce() -> i32) -> i32 {
    *flags_8 |= 0x80;
    *flags_8 &= !0x20;
    after()
}

/// Fields touched by `sub_47A500 @ 0x0047A500`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub47a500Output {
    pub field_128: i32,
    pub byte_8: u8,
    pub word_12: u16,
    pub word_14: u16,
    pub result: i32,
}

/// `sub_47A500 @ 0x0047A500`: store `a2` at +128, store `0x5F`/`0x20` flag
/// bits, write 35 at +12 and table[index] + 16 at +14.
pub fn sub_47a500_setup(
    byte_8: u8,
    field_90: i32,
    a2: i32,
    table_5b926e: &[u16],
) -> Sub47a500Output {
    let shifted = field_90 >> 16;
    let index = shifted as u32 as usize;
    let table_word = table_5b926e.get(index).copied().unwrap_or(0);
    let v2 = ((shifted as u32) & 0xffff_0000) | u32::from(table_word);
    let result = v2.wrapping_add(16);
    Sub47a500Output {
        field_128: a2,
        byte_8: (byte_8 & 0x5f) | 0x20,
        word_12: 35,
        word_14: result as u16,
        result: result as i32,
    }
}

/// `sub_45F270 @ 0x0045F270`: clear bits 1..6 of the +8 byte of the object
/// reached through +40, clear `word_681714`, run the cleanup, return 0.
pub fn sub_45f270_cleanup(flags_8: &mut u8, word_681714: &mut i32, cleanup: impl FnOnce()) -> i32 {
    *flags_8 &= 0x7e;
    *word_681714 = 0;
    cleanup();
    0
}

// ---------------------------------------------------------------------------
// Grid / index arithmetic
// ---------------------------------------------------------------------------

/// Result of `sub_41EEB0 @ 0x0041EEB0` for one sheet-lookup step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub41eeb0Span {
    pub frame: i32,
    pub next: i32,
    pub phase_q16: i32,
    pub offset: i32,
    pub period: i32,
}

/// `sub_41EEB0 @ 0x0041EEB0`: clamp the element count to 6 except for
/// 1..=400, optionally reject out-of-range frames, and split the remaining
/// counter into a frame index and a 16-bit phase.
pub fn sub_41eeb0_span(
    span_count: u16,
    field_4: u16,
    a2: i32,
    a4: i32,
    visit: impl FnOnce(i32),
) -> Option<Sub41eeb0Span> {
    let per_span = if span_count != 0 && span_count <= 400 {
        i32::from(span_count)
    } else {
        6
    };
    let cells = i32::from(field_4) - 1;
    if cells <= 0 {
        return None;
    }
    let mut frame = a4 / per_span;
    if (a2 & 2) != 0 && cells <= frame {
        return None;
    }
    frame %= cells;
    let next = frame;
    let frame = frame + 1;
    let phase_q16 = ((a4 % per_span) << 16) / per_span;
    visit(phase_q16);
    let period = cells * per_span;
    let offset = a4 % period;
    Some(Sub41eeb0Span {
        frame,
        next,
        phase_q16,
        offset,
        period,
    })
}

/// `sub_41F0E0 @ 0x0041F0E0`: select entry `count - 1` from a 20-byte-stride
/// table, copy its first three dwords and hand its last two dwords to
/// `sub_506720`.
pub fn sub_41f0e0_select(
    count: u16,
    entries: &[[i32; 5]],
    a2: i32,
    tail_call: impl FnOnce(i32, i32),
) -> Option<([i32; 3], i32)> {
    let index = usize::from(count).checked_sub(1)?;
    let entry = entries.get(index)?;
    tail_call(entry[3], entry[4]);
    Some(([entry[0], entry[1], entry[2]], a2))
}

/// `sub_436980 @ 0x00436980`: walk `count` records (16-byte stride) and call
/// `sub_4E1F10(a1, dword0, dword1, dword2, word6)`, returning the last result.
pub fn sub_436980_walk(
    a1: i32,
    records: &[[i32; 4]],
    mut call: impl FnMut(i32, i32, i32, i32, u16) -> i32,
) -> Option<i32> {
    let mut result = None;
    for record in records {
        let word6 = (record[3] & 0xffff) as u16;
        result = Some(call(a1, record[0], record[1], record[2], word6));
    }
    result
}

/// `sub_439120 @ 0x00439120`: walk 96-byte records; when dword 23 is non-zero
/// call `sub_41EC50(dword23, 1, record, 0, &record[3])` and zero dwords 17..19.
pub fn sub_439120_walk(records: &mut [[i32; 24]], mut call: impl FnMut(usize, i32)) -> usize {
    for (i, record) in records.iter_mut().enumerate() {
        if record[23] != 0 {
            call(i, record[23]);
            record[17] = 0;
            record[18] = 0;
            record[19] = 0;
        }
    }
    records.len()
}

/// `sub_43AC40 @ 0x0043AC40`: in two-player mode scan two sources, otherwise
/// one; each source is shifted right by 3 to select a 378-dword slot, then
/// `0..=max_j` low words at offset 45 are compared with `query`.
pub fn sub_43ac40_contains(
    query: i16,
    two_player: bool,
    sources: &[i32],
    table: &[[i32; 378]],
    max_j: i32,
) -> bool {
    let players = if two_player { 2 } else { 1 };
    for &source in sources.iter().take(players) {
        let slot = (source >> 3) as usize;
        let row = match table.get(slot) {
            Some(row) => row,
            None => continue,
        };
        if max_j < 0 {
            continue;
        }
        for j in 0..=max_j as usize {
            if let Some(&value) = row.get(45 + j) {
                if value as i16 == query {
                    return true;
                }
            }
        }
    }
    false
}

/// `sub_452BB0 @ 0x00452BB0`: success requires `sub_451120` to succeed and
/// every one of its `v2[12]` slots at `a1 + 8 + 4*i` to differ from -1.
pub fn sub_452bb0_all_present(read_ok: bool, slot_count: i32, slots: &[i32]) -> bool {
    if !read_ok {
        return false;
    }
    for i in 0..slot_count.max(0) as usize {
        if slots.get(i).copied().unwrap_or(-1) == -1 {
            return false;
        }
    }
    true
}

/// `sub_452D30 @ 0x00452D30`: after `sub_451060` succeeds, index
/// `128 * a2 + 3 + 16 * a4 + a3` into the returned buffer.
pub fn sub_452d30_lookup(
    a1: i32,
    a2: usize,
    a3: usize,
    a4: usize,
    read_ok: bool,
    buffer: &[i32],
) -> i32 {
    if a1 < 0 || !read_ok {
        return -1;
    }
    let index = 128 * a2 + 3 + 16 * a4 + a3;
    buffer.get(index).copied().unwrap_or(-1)
}

/// `sub_475DF0 @ 0x00475DF0`: read dword `(924 + 4*a2)` from the object
/// returned by `sub_4734F0`; 924 / 4 = 231 dwords of header.
pub fn sub_475df0_field(resolved: Option<&[i32]>, a2: usize) -> Option<i32> {
    resolved.and_then(|fields| fields.get(231 + a2).copied())
}

/// `sub_4652E0 @ 0x004652E0`: for slots 1..12 set bit 0x80 and clear it again
/// when `sub_452C20 > -1` or `sub_4510C0 != 0`.
pub fn sub_4652e0_update(probe: impl Fn(usize) -> (i32, bool), slot_flags: &mut [u8; 12]) -> usize {
    for i in 1..12 {
        let (v5, v3_nonzero) = probe(i);
        slot_flags[i] |= 0x80;
        if v5 > -1 || v3_nonzero {
            slot_flags[i] &= !0x80;
        }
    }
    0
}

/// `sub_477320 @ 0x00477320`: the dword at `0x679522 + 2*index` is shifted
/// right arithmetically by 16 - with a little-endian load that is the signed
/// second word. The loaded value is resolved only when non-zero.
/// Returns `(selector, resolved_or_loaded)`.
pub fn sub_477320_select(
    index: usize,
    words_679522: &[u16],
    load: impl FnOnce(i32) -> i32,
    resolve: impl FnOnce(i32) -> i32,
) -> (i32, i32) {
    let high_word = words_679522.get(index + 1).copied().unwrap_or(0);
    let selector = i32::from(high_word as i16);
    let loaded = load(selector);
    let resolved = if loaded != 0 { resolve(loaded) } else { loaded };
    (selector, resolved)
}

// ---------------------------------------------------------------------------
// Waypoint / steering / body-step arithmetic
// ---------------------------------------------------------------------------

/// `sub_421A50 @ 0x00421A50`: the first call (cache == -1) measures the
/// distance from `target` to the current point, selects mode 7 at <= 750
/// else 6, adds 10 when the target's y is below the current y, and caches
/// `distance >> 1`. Returns `(cached_after, Some(mode))`; a warm cache is
/// returned unchanged with `None`.
pub fn sub_421a50_waypoint(
    cached: i32,
    point: (f32, f32),
    target: (f32, f32),
) -> (i32, Option<i32>) {
    if cached != -1 {
        return (cached, None);
    }
    let dx = f64::from(point.0) - f64::from(target.0);
    let dy = f64::from(point.1) - f64::from(target.1);
    let distance = (dx * dx + dy * dy).sqrt() as f32;
    let truncated = distance.round_ties_even() as i32;
    let mut mode = if truncated <= 750 { 7 } else { 6 };
    if point.1 > target.1 {
        mode += 10;
    }
    (truncated >> 1, Some(mode))
}

/// Body state behind the `a1 + 4` pointer in `sub_440550` / `sub_43F630`.
/// `basis[k]` is the column stored at `52 + 12*k .. +8` (the decompiled
/// reads use 52/64/76 for row 0, 56/68/80 for row 1, 60/72/84 for row 2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub440550Body {
    pub present_6: u8,
    pub pos: [f32; 3],
    pub basis: [[f32; 3]; 3],
    pub field_128: i32,
    pub field_2568: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sub440550Actor {
    pub pos: [f32; 3],
    pub velocity: [f32; 3],
    pub dir: [f32; 3],
    pub field_12: i32,
    pub field_216: i32,
    pub timer_232: i32,
    pub flags_247: u8,
}

/// `sub_440550 @ 0x00440550`: latch the body-relative velocity once, arm the
/// 64-tick timer while the body is present and slower than 0.707000017, flip
/// bit 0x80 of +247 when `dword_661968[field_12] == 1`, then advance the
/// actor position by `dir * basis`.
pub fn sub_440550_step(actor: &mut Sub440550Actor, body: &Sub440550Body, mode_table_is_one: bool) {
    let body_pos = body.pos;
    if body.present_6 != 0 && body.field_128 < RETAIL_BODY_SPEED_LIMIT {
        if actor.timer_232 == 0 {
            actor.field_216 = i32::from(body.field_2568 > 0);
            for k in 0..3 {
                actor.velocity[k] = actor.pos[k] - body_pos[k];
            }
        }
        actor.timer_232 = RETAIL_BODY_TIMER;
    }
    if mode_table_is_one {
        actor.flags_247 ^= 0x80;
    }
    let mut delta = [0f64; 3];
    for (row, slot) in delta.iter_mut().enumerate() {
        *slot = f64::from(actor.dir[0]) * f64::from(body.basis[0][row])
            + f64::from(actor.dir[1]) * f64::from(body.basis[1][row])
            + f64::from(actor.dir[2]) * f64::from(body.basis[2][row]);
    }
    actor.pos[0] = (f64::from(body_pos[0]) + delta[0]) as f32;
    actor.pos[1] = (f64::from(body_pos[1]) + delta[1]) as f32;
    actor.pos[2] = (f64::from(body_pos[2]) + delta[2]) as f32;
}

/// Body state behind the `a1 + 4` pointer in `sub_43F630`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub43f630Body {
    pub active_6: u8,
    pub pos: [f32; 3],
    pub basis: [[f32; 3]; 3],
    pub flags_248: u8,
    pub counter_1136: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sub43f630Actor {
    pub pos: [f32; 3],
    pub delta: [f32; 3],
    pub field_260: f32,
    pub field_264: f32,
    pub field_268: f32,
    pub angle_284: f32,
}

/// `sub_43F630 @ 0x0043F630`: `angle_284 = counter * 0.0078125 - 0.25`, the
/// wheel delta is built from `cos(angle * 2*pi) * sign * field_260`,
/// `field_264` and `sin(angle * 2*pi) * field_268`, rotated through the body
/// basis, added to the body position and stored at +20/+32. Returns false
/// for the `sub_43E5D0` fallback path when the body is inactive.
pub fn sub_43f630_step(actor: &mut Sub43f630Actor, body: &Sub43f630Body) -> bool {
    if body.active_6 == 0 {
        return false;
    }
    let angle = (f64::from(body.counter_1136) * f64::from(f32::from_bits(RETAIL_ANGLE_STEP_BITS))
        + f64::from(f32::from_bits(RETAIL_ANGLE_BIAS_BITS))) as f32;
    actor.angle_284 = angle;
    let sign = if (body.flags_248 & 1) != 0 {
        1.0f32
    } else {
        -1.0f32
    };
    let phase = f64::from(angle) * f64::from(f32::from_bits(RETAIL_TWO_PI_BITS));
    let cosine = phase.cos() as f32;
    let sine = phase.sin() as f32;
    let v7 = cosine * sign * actor.field_260;
    let v9 = actor.field_268 * sine;
    let v8 = actor.field_264;
    let mut delta = [0f32; 3];
    for (row, slot) in delta.iter_mut().enumerate() {
        let value = f64::from(v7) * f64::from(body.basis[0][row])
            + f64::from(v8) * f64::from(body.basis[1][row])
            + f64::from(v9) * f64::from(body.basis[2][row]);
        *slot = value as f32;
    }
    for k in 0..3 {
        actor.pos[k] = (f64::from(body.pos[k]) + f64::from(delta[k])) as f32;
    }
    actor.delta = delta;
    true
}

// ---------------------------------------------------------------------------
// String / roster table helpers
// ---------------------------------------------------------------------------

/// Output of `sub_414590 @ 0x00414590`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub414590Output {
    pub ring: [i16; 16],
    pub labels: Vec<Option<String>>,
    pub marker_5ace20: i32,
}

/// `sub_414590 @ 0x00414590`: mark the even entries of the 16-word ring as
/// -1, set `dword_5ACE20 = 1`, then for every record whose +504 byte lacks
/// bit 4 format its label as `name || id`.
pub fn sub_414590_labels(
    ids: &[i32],
    flags_504: &[u8],
    name_of: impl Fn(i32) -> &'static str,
) -> Sub414590Output {
    let mut ring = [0i16; 16];
    for i in 0..8 {
        ring[2 * i] = -1;
    }
    let labels = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            if flags_504.get(i).copied().unwrap_or(0) & 4 == 0 {
                Some(format!("{}{}", name_of(id), id))
            } else {
                None
            }
        })
        .collect();
    Sub414590Output {
        ring,
        labels,
        marker_5ace20: 1,
    }
}

/// Doubly linked node built by `sub_431A10 @ 0x00431A10`. `prev_40` is the
/// previous list head stored at +40, `next_44` is the +44 back-pointer set on
/// that previous head, and `owner` is the owner argument stored at +44.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub431a10Node {
    pub name: String,
    pub field_32: i32,
    pub field_36: i32,
    pub prev_40: Option<usize>,
    pub next_44: Option<usize>,
    pub owner: usize,
}

/// `sub_431A10 @ 0x00431A10`: insert a freshly allocated 48-byte node at the
/// head of an owner list. `a1` is copied as a NUL-terminated string, `a2` and
/// `a4` go to +32 and +36, the old head's +44 is updated and the owner head
/// (owner[10]) becomes the new node. Returns the new node index (or null
/// when the `sub_431820` allocation fails, which the caller models as
/// `allocate == false`).
pub fn sub_431a10_insert(
    nodes: &mut Vec<Sub431a10Node>,
    owner_head: &mut Option<usize>,
    owner: usize,
    name: &str,
    a2: i32,
    a4: i32,
    allocate: bool,
) -> Option<usize> {
    if !allocate {
        return None;
    }
    let id = nodes.len();
    let old = *owner_head;
    nodes.push(Sub431a10Node {
        name: name.to_owned(),
        field_32: a2,
        field_36: a4,
        prev_40: old,
        next_44: None,
        owner,
    });
    if let Some(old_head) = old {
        if let Some(node) = nodes.get_mut(old_head) {
            node.next_44 = Some(id);
        }
    }
    *owner_head = Some(id);
    Some(id)
}

/// `sub_4323A0 @ 0x004323A0`: call `sub_432230` with the two dwords at +32
/// and +40 of every 52-byte record and return the last record address.
pub fn sub_4323a0_walk(
    entry_count: i32,
    base: usize,
    records: &[(i32, u32)],
    mut call: impl FnMut(i32, u32),
) -> usize {
    let mut result = base;
    for i in 0..entry_count.max(0) as usize {
        if let Some(&(a, b)) = records.get(i) {
            call(a, b);
            result = base + 52 * i;
        }
    }
    result
}

/// Output written by `sub_445DF0 @ 0x00445DF0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub445df0Output {
    pub at_661d08: i32,
    pub at_661d0c: i32,
    pub at_661d10: i32,
    pub at_661d14: i32,
}

/// `sub_445DF0 @ 0x00445DF0`: prepare `0..dword_7C4D44` records, then pick
/// the first player's values. In two-player mode (mode == 1) both 661D08 and
/// 661D10 receive `a88[0]`, 661D0C gets `a8c` and 661D14 gets `a8c`; in the
/// single-player branch 661D0C and 661D14 become zero and the selected
/// `a88` entry fills 661D08 and 661D10.
pub fn sub_445df0_select(
    mode_7c4bec: i32,
    selected_7c4d24: usize,
    count_7c4d44: i32,
    a88: &[i32],
    a8c: i32,
    mut prepare: impl FnMut(usize),
) -> Sub445df0Output {
    for i in 0..count_7c4d44.max(0) as usize {
        prepare(i);
    }
    if mode_7c4bec == 1 {
        let first = a88.first().copied().unwrap_or(0);
        Sub445df0Output {
            at_661d08: first,
            at_661d0c: a8c,
            at_661d10: first,
            at_661d14: a8c,
        }
    } else {
        let selected = a88.get(selected_7c4d24).copied().unwrap_or(0);
        Sub445df0Output {
            at_661d08: selected,
            at_661d0c: 0,
            at_661d10: selected,
            at_661d14: 0,
        }
    }
}

/// `sub_44FF70 @ 0x0044FF70`: only with `a1 == 1`, both global/current values
/// equal, scan the 60-entry, 43-dword-stride table for `a2`; a hit returns
/// `a2 ^ entry` (zero), otherwise `sub_450000` is called.
pub fn sub_44ff70_lookup(
    a1: i32,
    a2: i32,
    table: &[i32; 60],
    global_7c4b80: i32,
    global_67be74: i32,
    current: i32,
    fallback: impl FnOnce() -> i32,
) -> i32 {
    if a1 != 1 || global_7c4b80 != global_67be74 || global_7c4b80 != current {
        return 0;
    }
    for &value in table {
        if value == a2 {
            return a2 ^ value;
        }
    }
    fallback()
}

/// `sub_463D00 @ 0x00463D00`: when `sub_526650` succeeds and the first dword
/// is non-zero, shift the 27 dwords at indices 3..30 down to 0..27 (nine
/// triplets) and call `sub_5265A0(header)`.
pub fn sub_463d00_shift(ok: bool, arr: &mut [i32], finalize: impl FnOnce(i32)) -> bool {
    if !ok || arr.len() < 30 || arr[0] == 0 {
        return ok;
    }
    let header = arr[0];
    arr.copy_within(3..30, 0);
    finalize(header);
    true
}

/// `sub_47CEB0 @ 0x0047CEB0`: map `a1` (plus the `sub_4819F0` result for
/// a1 <= 1) to a code and an optional out byte.
///   0 -> (0, None); 1 with probe 1 -> (2, Some(1)); 1 with other non-zero
///   probe -> (2, Some(0)); 1 with probe 0 -> (3, Some(1)); 3 -> (2, Some(1));
///   any other value -> (0, None).
pub fn sub_47ceb0_map(a1: u32, probe: impl FnOnce() -> i32) -> (i32, Option<u8>) {
    if a1 == 0 {
        return (0, None);
    }
    if a1 <= 1 {
        let v5 = probe();
        if v5 != 0 {
            if v5 == 1 {
                return (2, Some(1));
            }
            return (2, Some(0));
        }
        return (3, Some(1));
    }
    if a1 != 3 {
        return (0, None);
    }
    (2, Some(1))
}

/// `sub_47E430 @ 0x0047E430`: move the cyclic index backwards (when the
/// `sub_54CE50` probe is non-zero) or forwards; reaching a null table entry
/// wraps back to zero. The 12-byte stride is represented by the `occupied`
/// slice of `off_5B38DC[3*i] != nullptr`.
pub fn sub_47e430_cycle(index: &mut i32, occupied: &[bool], go_back: impl FnOnce() -> bool) -> i32 {
    let len = occupied.len() as i32;
    if go_back() {
        if *index <= 0 {
            while *index >= 0 && *index < len && occupied[*index as usize] {
                *index += 1;
            }
            *index -= 1;
        } else {
            *index -= 1;
        }
    } else {
        *index += 1;
        if *index < 0 || *index >= len || !occupied[*index as usize] {
            *index = 0;
        }
    }
    *index
}

/// `sub_47EE00 @ 0x0047EE00`: select the row group `*(a1 + 22) >> 16`, walk
/// the 70-dword stride table until a zero entry, and return the first index
/// whose key satisfies `sub_47ED80(key, a2, a2) != 0`, or -1.
pub fn sub_47ee00_find(
    field_22: i32,
    a2: i32,
    keys: &[i32],
    probe: impl Fn(i32, i32) -> bool,
) -> i32 {
    let group = (field_22 >> 16) as u32 as usize;
    let mut i = 0usize;
    loop {
        let index = 70 * group + 70 * i;
        match keys.get(index).copied() {
            None | Some(0) => return -1,
            Some(key) => {
                if probe(key, a2) {
                    return i as i32;
                }
            }
        }
        i += 1;
    }
}

/// Fields touched by `sub_47EFB0 @ 0x0047EFB0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub47efb0Fields {
    pub dwords_0_16: [i32; 5],
    pub byte_30: u8,
    pub word_32: u16,
}

/// One entry of the 7-pointer-stride table scanned by `sub_47EFB0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub47efb0Entry<'a> {
    pub name: &'a str,
    pub fields: [i32; 5],
    pub flags: u16,
}

/// `sub_47EFB0 @ 0x0047EFB0`: case-insensitive name match against the table's
/// name pointer, copy its 5 dwords to offsets 0..16, OR bit 4 into the +30
/// byte when the flags bit 0 is set and store `flags & 0xF0` at +32. Returns
/// the low byte of that mask, or 0 when no entry matches.
pub fn sub_47efb0_match(
    fields: &mut Sub47efb0Fields,
    wanted: &str,
    table: &[Sub47efb0Entry<'_>],
) -> u8 {
    for entry in table {
        if wanted.eq_ignore_ascii_case(entry.name) {
            fields.dwords_0_16 = entry.fields;
            if entry.flags & 1 != 0 {
                fields.byte_30 |= 4;
            }
            fields.word_32 = entry.flags & 0xf0;
            return (entry.flags & 0xf0) as u8;
        }
    }
    0
}

/// `sub_479E60 @ 0x00479E60`: for each active record whose `sub_46DDA0`
/// probe succeeds, copy `v1[j + 20] >> 8` into `out[8*i + j]` for every set
/// bit `j` of the record's mask.
pub fn sub_479e60_update(
    count: usize,
    active: &[bool],
    masks: &[u32],
    probe: impl Fn(usize) -> Option<[i32; 33]>,
    out: &mut [i32],
) -> usize {
    for i in 0..count {
        if active.get(i).copied().unwrap_or(false) {
            if let Some(values) = probe(i) {
                let mask = masks.get(i).copied().unwrap_or(0);
                for j in 0..8 {
                    if (mask & (1u32 << j)) != 0 {
                        if let Some(slot) = out.get_mut(8 * i + j) {
                            *slot = values[j + 20] >> 8;
                        }
                    }
                }
            }
        }
    }
    count
}

/// Output of `sub_479F80 @ 0x00479F80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub479f80Result {
    pub value: i32,
    pub word_5b37ec: i16,
    pub color_5b380c: Option<i32>,
}

/// `sub_479F80 @ 0x00479F80`: out-of-range indices clear `word_5B37EC[a1]`
/// and return the name lookup; in-range indices pick the record's +4 field
/// when its 136-byte record flag is non-zero (otherwise the lookup), then
/// write `word_5B37EC[a1] = 1` and `dword_5B380C[a1] = -15041429`.
pub fn sub_479f80_pick(
    a1: usize,
    a2: i32,
    limit_7c471c: usize,
    entry_flags_136: &[bool],
    entry_values: &[i32],
    lookup: impl FnOnce(i32) -> i32,
) -> Sub479f80Result {
    if a1 >= limit_7c471c {
        return Sub479f80Result {
            value: lookup(a2),
            word_5b37ec: 0,
            color_5b380c: None,
        };
    }
    let value = if entry_flags_136.get(a1).copied().unwrap_or(false) {
        entry_values.get(a1).copied().unwrap_or(0)
    } else {
        lookup(a2)
    };
    Sub479f80Result {
        value,
        word_5b37ec: 1,
        color_5b380c: Some(RETAIL_COLOR_5B380C),
    }
}

// ---------------------------------------------------------------------------
// File-size / directory helpers
// ---------------------------------------------------------------------------

/// `sub_4502A0 @ 0x004502A0`: resolve the entry size (cached value at
/// `*off_5B076C[a1]` or `sub_450220(a1)`), fail on zero, otherwise store the
/// seek-to-zero / ftell division result at `*a2`.
pub fn sub_4502a0_count(
    file_size: u32,
    entry_bytes: u32,
    cached_entry: u32,
    resolve: impl FnOnce() -> u32,
) -> Option<u32> {
    let resolved = if cached_entry != 0 {
        cached_entry
    } else {
        resolve()
    };
    if resolved == 0 || entry_bytes == 0 {
        return None;
    }
    Some(file_size / entry_bytes)
}

/// `sub_453790 @ 0x00453790`: same entry-size resolution, then seek to
/// `dword_5B0734[a1] * a2`. Returns the byte offset or `None` on zero size.
pub fn sub_453790_seek(
    entry_bytes: u32,
    index: u32,
    cached_entry: u32,
    resolve: impl FnOnce() -> u32,
) -> Option<u32> {
    let resolved = if cached_entry != 0 {
        cached_entry
    } else {
        resolve()
    };
    if resolved == 0 {
        return None;
    }
    Some(entry_bytes.wrapping_mul(index))
}

/// `sub_460540 @ 0x00460540`: pass `a1 - (dword_6817A8 >> 17)` with `a2` to
/// `sub_536A10`.
pub fn sub_460540_shift(
    a1: i32,
    a2: i32,
    dword_6817a8: i32,
    after: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    after(a2, a1.wrapping_sub(dword_6817a8 >> 17))
}

/// `sub_463680 @ 0x00463680`: clear bit 0 of the +8 byte, call `sub_462830`
/// while it is clear, xor bit 0 back in (so an originally clear byte becomes
/// set), then store the name result at +92 of `dword_5B244C` and return 0.
pub fn sub_463680_toggle(
    flags_8: &mut u8,
    middle: impl FnOnce(u8),
    store_92: &mut i32,
    name_value: i32,
) -> i32 {
    *flags_8 &= !1u8;
    middle(*flags_8);
    *flags_8 ^= 1u8;
    *store_92 = name_value;
    0
}

/// `sub_471BF0 @ 0x00471BF0`: advance a directory enumeration. Only
/// directories (`attr & 0x10`) whose name differs from both excluded names
/// match; exhausting the enumeration closes the handle (`active = false`).
pub fn sub_471bf0_next_dir(
    active: &mut bool,
    entries: &[(u32, &str)],
    excluded: (&str, &str),
) -> Option<usize> {
    if !*active {
        return None;
    }
    for (i, &(attr, name)) in entries.iter().enumerate() {
        if (attr & 0x10) != 0 && name != excluded.0 && name != excluded.1 {
            return Some(i);
        }
    }
    *active = false;
    None
}

/// `sub_471DA0 @ 0x00471DA0`: return the first entry whose attribute lacks
/// the directory bit 0x10; close the handle when the list is exhausted.
pub fn sub_471da0_next_file(active: &mut bool, entries: &[(u32, &str)]) -> Option<usize> {
    if !*active {
        return None;
    }
    for (i, &(attr, _name)) in entries.iter().enumerate() {
        if (attr & 0x10) == 0 {
            return Some(i);
        }
    }
    *active = false;
    None
}

/// `sub_4275D0 @ 0x004275D0`: set `byte_5AEBF0 = 4`, zero the 7-stride
/// entries 0/7/14 of the two result arrays, choose `per_track[track]` when
/// `base_64F3C0 != 0` (otherwise zero), and clear `off_5AE5E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4275d0Init {
    pub byte_5aebf0: u8,
    pub selected_5cefc0: i32,
    pub pointer_5ae5e0: Option<usize>,
}

pub fn sub_4275d0_init(
    base_64f3c0: i32,
    track: usize,
    per_track_5ae910: &[i32],
    table_a: &mut [i32; 21],
    table_b: &mut [i32; 21],
) -> Sub4275d0Init {
    for i in 0..3 {
        table_a[7 * i] = 0;
        table_b[7 * i] = 0;
    }
    let selected = if base_64f3c0 != 0 {
        per_track_5ae910.get(track).copied().unwrap_or(0)
    } else {
        0
    };
    Sub4275d0Init {
        byte_5aebf0: 4,
        selected_5cefc0: selected,
        pointer_5ae5e0: None,
    }
}

/// `sub_430E60 @ 0x00430E60`: over `dword_5E05B0` records of 548 bytes, call
/// `sub_4F4310` whenever the record's +4 byte is non-zero; returns `a1`.
pub fn sub_430e60_scan(
    active_flags: &[u8],
    a1: i32,
    mut invoke: impl FnMut(usize),
) -> (i32, usize) {
    let mut calls = 0;
    for (i, &flag) in active_flags.iter().enumerate() {
        if flag != 0 {
            invoke(i);
            calls += 1;
        }
    }
    (a1, calls)
}

/// `sub_4310A0 @ 0x004310A0`: same 548-byte scan, invoking `sub_45E2B0`.
pub fn sub_4310a0_scan(
    active_flags: &[u8],
    a1: i32,
    mut invoke: impl FnMut(usize),
) -> (i32, usize) {
    let mut calls = 0;
    for (i, &flag) in active_flags.iter().enumerate() {
        if flag != 0 {
            invoke(i);
            calls += 1;
        }
    }
    (a1, calls)
}

/// `sub_431110 @ 0x00431110`: same 548-byte scan, invoking `sub_4F7000`.
pub fn sub_431110_scan(
    active_flags: &[u8],
    a1: i32,
    mut invoke: impl FnMut(usize),
) -> (i32, usize) {
    let mut calls = 0;
    for (i, &flag) in active_flags.iter().enumerate() {
        if flag != 0 {
            invoke(i);
            calls += 1;
        }
    }
    (a1, calls)
}

/// `sub_418E70 @ 0x00418E70`: any record with bit 0x10 in its +1732 byte
/// whose `sub_41C9C0` distance has abs below `2*sub_418D60 + a2 + 22`
/// returns true. `entries` carries `(flags_1732, distance)` pairs.
pub fn sub_418e70_near(entries: &[(u8, i32)], a2: i32, twice_418d60: i32) -> bool {
    let threshold = twice_418d60 as i64 + a2 as i64 + 22;
    entries
        .iter()
        .any(|&(flags, distance)| (flags & 0x10) != 0 && i64::from(distance.abs()) < threshold)
}

/// `sub_438550 @ 0x00438550`: advance the global selector modulo 4 and return
/// `sub_438250()`.
pub fn sub_438550_advance(index: &mut i32, after: impl FnOnce() -> i32) -> i32 {
    *index = (*index + 1) % 4;
    after()
}

/// `sub_4411E0 @ 0x004411E0`: with a +4 body present, both predicates gate
/// an increment or a reset of `dword_65A9D8[2*a2]`; returns `a2`. A missing
/// body returns the original `a1` value.
pub fn sub_4411e0_gate(
    a1: i32,
    a2: usize,
    first: impl FnOnce() -> bool,
    second: impl FnOnce() -> bool,
    counters: &mut [i32],
) -> i32 {
    if a1 == 0 {
        return a1;
    }
    let pass = first() && second();
    if let Some(slot) = counters.get_mut(2 * a2) {
        if pass {
            *slot = slot.wrapping_add(1);
        } else {
            *slot = 0;
        }
    }
    a2 as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn flag_predicates_and_prng_constants_match_pairfinal() {
        // sub_4059A0: short-circuit on the +324 field and high-half pass.
        let seen = Cell::new(None);
        assert!(sub_4059a0_probe(
            0,
            0x1234_5678,
            0x1000,
            0x2000,
            |hi, a, p| {
                seen.set(Some((hi, a, p)));
                1
            }
        ));
        assert_eq!(seen.get(), Some((0x1234, 0x1000, 0x2000)));
        let called = Cell::new(false);
        assert!(!sub_4059a0_probe(1, 0x1234_5678, 0, 0, |_, _, _| {
            called.set(true);
            1
        }));
        assert!(!called.get());

        // sub_408400: 30/11/19 bit tables.
        let (a, b, c) = sub_408400_bit_tables();
        assert_eq!((a.len(), b.len(), c.len()), (30, 11, 19));
        assert_eq!((a[0], a[29]), (1, 0x2000_0000));
        assert_eq!((b[0], b[10]), (1, 0x400));
        assert_eq!((c[0], c[18]), (1, 0x0004_0000));
        assert_eq!(a[17], 0x0002_0000);

        // sub_40CB50: flags 2/0x10, cache probe and zero-rebuild success.
        let (result, cache) = sub_40cb50_refresh(
            0x02 | 0x04,
            0x10,
            9,
            |v| {
                assert_eq!(v, 9);
                false
            },
            || 0,
        );
        assert_eq!((result, cache), (true, 0));
        let (result, cache) = sub_40cb50_refresh(0x02, 0x10, 9, |_| false, || 5);
        assert_eq!((result, cache), (false, 5));
        let called = Cell::new(false);
        let (result, cache) = sub_40cb50_refresh(
            0,
            0x10,
            9,
            |_| {
                called.set(true);
                false
            },
            || 0,
        );
        assert_eq!((result, cache), (false, 9));
        assert!(!called.get());
        let (result, cache) = sub_40cb50_refresh(0x02, 0x10, 9, |_| true, || 0);
        assert_eq!((result, cache), (false, 9));

        // sub_40CBD0: pairfinal 0xB597 * 0x04DF7493 = 0xDD39B1B5 -> low 0xB1B5.
        let mut state = Sub40cbd0State::default();
        assert_eq!(sub_40cbd0_step(&mut state, 0x0000_0001_0001_0000), 2);
        assert_eq!(state.product_689dbc, RETAIL_PRNG_PRODUCT);
        assert_eq!(state.seed_5b2c44, 0x0000_b1b5);
        assert_eq!(state.field_1500, 2);
        assert_eq!(state.field_1660, 0);
        assert_eq!(state.byte_4, 0);
        assert_eq!(state.flags_1448 & 4, 4);
        assert_eq!(state.counter_5cca3c, 1);
        let mut state = Sub40cbd0State::default();
        assert_eq!(sub_40cbd0_step(&mut state, 0x0000_0002_0001_8000), 4);
        assert_eq!(state.seed_5b2c44, 0x0000_b1b5);

        // sub_439AB0: short-circuit predicate and fallback flag.
        let fallback = Cell::new(false);
        let (hit, called) = sub_439ab0_flag_or_probe(true, true, 0x20, || {
            fallback.set(true);
            false
        });
        assert!(hit && !called && !fallback.get());
        let (hit, called) = sub_439ab0_flag_or_probe(true, true, 0x1f, || true);
        assert!(hit && called);
        let (hit, called) = sub_439ab0_flag_or_probe(true, false, 0x20, || false);
        assert!(!hit && called);

        // sub_47A570: set 0x80, clear 0x20.
        let mut flags = 0x20u8;
        assert_eq!(sub_47a570_activate(&mut flags, || 77), 77);
        assert_eq!(flags, 0x80);
        let mut flags = 0x01u8;
        sub_47a570_activate(&mut flags, || 0);
        assert_eq!(flags, 0x81);

        // sub_47A500: flags, 35, table+16 and -0x8000 high-half carry.
        let table = [0x0010u16, 0x0020, 0x0030, 0x005a];
        let out = sub_47a500_setup(0xff, 3 << 16, 4242, &table);
        assert_eq!(out.field_128, 4242);
        assert_eq!(out.byte_8, 0x7f);
        assert_eq!(out.word_12, 35);
        assert_eq!(out.word_14, 0x005a + 16);
        assert_eq!(out.result, 0x6a);
        let out = sub_47a500_setup(0, i32::MIN, 0, &table);
        assert_eq!(out.word_14, 0x0010);
        assert_eq!(out.result as u32, 0xffff_0010);
        let out = sub_47a500_setup(0, 3 << 16, 0, &[0; 4]);
        assert_eq!((out.word_14, out.result), (16, 16));

        // sub_45F270: clear bits 1..6, zero the word, run cleanup, return 0.
        let mut flags = 0xffu8;
        let mut word = 12345;
        let cleaned = Cell::new(false);
        assert_eq!(
            sub_45f270_cleanup(&mut flags, &mut word, || cleaned.set(true)),
            0
        );
        assert_eq!((flags, word, cleaned.get()), (0x7e, 0, true));
    }

    #[test]
    fn grid_index_and_ring_arithmetic_pin_decompiled_offsets() {
        // sub_41EEB0: 3 elements, 4 cells, a4=7 -> frame 3, phase 21845.
        let visited = Cell::new(0);
        let span = sub_41eeb0_span(3, 4, 0, 7, |v| visited.set(v)).expect("frame fits");
        assert_eq!(span.frame, 3);
        assert_eq!(span.next, 2);
        assert_eq!(span.phase_q16, (1i32 << 16) / 3);
        assert_eq!(visited.get(), 21845);
        assert_eq!((span.offset, span.period), (7, 9));
        // count 0 -> 6, and a2 bit 1 rejects cells <= frame.
        assert_eq!(sub_41eeb0_span(0, 4, 0, 12, |_| {}).unwrap().frame, 3);
        assert!(sub_41eeb0_span(3, 4, 2, 9, |_| {}).is_none());
        assert!(sub_41eeb0_span(3, 4, 2, 12, |_| {}).is_none());
        assert_eq!(sub_41eeb0_span(500, 4, 0, 13, |_| {}).unwrap().frame, 3);
        assert_eq!(
            sub_41eeb0_span(0, 4, 0, 13, |_| {}).unwrap().phase_q16,
            10922
        );

        // sub_41F0E0: count-1 selects third of three 5-dword rows.
        let rows = [[1, 2, 3, 4, 5], [6, 7, 8, 9, 10], [11, 12, 13, 14, 15]];
        let tail = Cell::new((0, 0));
        let (head, a2) = sub_41f0e0_select(3, &rows, 99, |p, q| tail.set((p, q))).unwrap();
        assert_eq!(head, [11, 12, 13]);
        assert_eq!((a2, tail.get()), (99, (14, 15)));
        assert!(sub_41f0e0_select(0, &rows, 0, |_, _| {}).is_none());

        // sub_436980: stride 16 records, u16 at offset 12, last result wins.
        let seen = RefCell::new(Vec::new());
        let result = sub_436980_walk(
            9,
            &[[1, 2, 3, 0x0004_0005], [6, 7, 8, 0x000a_000b]],
            |a, b, c, d, w| {
                seen.borrow_mut().push((a, b, c, d, w));
                w as i32
            },
        );
        assert_eq!(result, Some(11));
        assert_eq!(*seen.borrow(), vec![(9, 1, 2, 3, 5), (9, 6, 7, 8, 11)]);
        assert_eq!(sub_436980_walk(0, &[], |_, _, _, _, _| 1), None);

        // sub_439120: pairfinal count 8, dword 23 active at records 2 and 5.
        let mut records = [[7i32; 24]; 8];
        for record in records.iter_mut() {
            record[23] = 0;
        }
        records[2][23] = 0x44;
        records[5][23] = 0x55;
        let calls = RefCell::new(Vec::new());
        let visited = sub_439120_walk(&mut records, |i, v| calls.borrow_mut().push((i, v)));
        assert_eq!(visited, 8);
        assert_eq!(*calls.borrow(), vec![(2, 0x44), (5, 0x55)]);
        for i in 0..8 {
            let expect = if i == 2 || i == 5 { 0 } else { 7 };
            assert_eq!(
                (records[i][17], records[i][18], records[i][19]),
                (expect, expect, expect)
            );
        }

        // sub_43AC40: source >> 3 picks slot; offset 45+j holds low words.
        let mut table = vec![[0i32; 378]; 16];
        table[8][45 + 7] = 0x0001_2345;
        table[2][45 + 135] = -0x789b;
        assert!(sub_43ac40_contains(0x2345, false, &[64], &table, 135));
        assert!(!sub_43ac40_contains(0x2346, false, &[64], &table, 135));
        assert!(!sub_43ac40_contains(-0x789b, false, &[64], &table, 135));
        assert!(sub_43ac40_contains(-0x789b, true, &[64, 16], &table, 135));
        assert!(!sub_43ac40_contains(-0x789b, true, &[64, 24], &table, 135));

        // sub_452BB0: slot count from v2[12], reject a -1 slot.
        assert!(sub_452bb0_all_present(true, 4, &[5, 6, 7, 8]));
        assert!(!sub_452bb0_all_present(true, 4, &[5, -1, 7, 8]));
        assert!(!sub_452bb0_all_present(false, 4, &[5, 6, 7, 8]));
        assert!(sub_452bb0_all_present(true, 0, &[]));

        // sub_452D30: 128*a2 + 3 + 16*a4 + a3 = 326 for (2,3,4).
        let buffer: Vec<i32> = (0..900).collect();
        assert_eq!(sub_452d30_lookup(5, 2, 3, 4, true, &buffer), 326);
        assert_eq!(sub_452d30_lookup(-1, 2, 3, 4, true, &buffer), -1);
        assert_eq!(sub_452d30_lookup(5, 2, 3, 4, false, &buffer), -1);

        // sub_475DF0: 924 bytes = 231 dwords before a2.
        let mut fields = vec![0i32; 234];
        fields[231] = 0x11;
        fields[233] = 0x1234;
        assert_eq!(sub_475df0_field(Some(&fields), 0), Some(0x11));
        assert_eq!(sub_475df0_field(Some(&fields), 2), Some(0x1234));
        assert_eq!(sub_475df0_field(None, 2), None);

        // sub_4652E0: slot 1..12, set 0x80 then conditional clear.
        let mut slot_flags = [0x01u8; 12];
        let ret = sub_4652e0_update(
            |i| {
                if i == 3 {
                    (-1, false)
                } else if i == 4 {
                    (-1, true)
                } else {
                    (0, false)
                }
            },
            &mut slot_flags,
        );
        assert_eq!(ret, 0);
        assert_eq!(slot_flags[0], 0x01);
        assert_eq!(slot_flags[3], 0x81);
        assert_eq!(slot_flags[4], 0x01);
        assert_eq!(slot_flags[11], 0x01);
        assert!(slot_flags[1..].iter().all(|&f| f == 0x01 || f == 0x81));

        // sub_477320: high word of dword at 0x679522 + 2*index, sign-extended.
        let words = [0x1111u16, 0xfffe];
        let (selector, resolved) = sub_477320_select(
            0,
            &words,
            |s| {
                assert_eq!(s, -2);
                0x55
            },
            |v| v + 0x22,
        );
        assert_eq!((selector, resolved), (-2, 0x77));
        let (selector, resolved) =
            sub_477320_select(0, &words, |_| 0, |_| panic!("must not resolve"));
        assert_eq!((selector, resolved), (-2, 0));
        // pairfinal dword at 0x679522 = 0 and dword_68AB00 = 0 -> selector 0.
        assert_eq!(sub_477320_select(0, &[0, 0], |_| 5, |v| v - 4), (0, 1));
    }

    #[test]
    fn angle_velocity_and_waypoint_constants_match_pairfinal() {
        // Constants pinned by pairfinal 0x592AC2 / 0x592AC6 / 0x592ACA.
        assert_eq!(f32::from_bits(RETAIL_ANGLE_STEP_BITS), 0.0078125);
        assert_eq!(f32::from_bits(RETAIL_ANGLE_BIAS_BITS), -0.25);
        assert_eq!(f32::from_bits(RETAIL_TWO_PI_BITS), 6.2831855);

        // sub_421A50: 3-4-5 triangle, y=0 > -4, so mode 7 + 10 = 17, cache 2.
        let (cache, mode) = sub_421a50_waypoint(-1, (0.0, 0.0), (3.0, -4.0));
        assert_eq!((cache, mode), (2, Some(17)));
        let (cache, mode) = sub_421a50_waypoint(-1, (0.0, 0.0), (0.0, 800.0));
        assert_eq!((cache, mode), (400, Some(6)));
        let (cache, mode) = sub_421a50_waypoint(-1, (0.0, 0.0), (0.0, 750.0));
        assert_eq!((cache, mode), (375, Some(7)));
        assert_eq!(
            sub_421a50_waypoint(77, (0.0, 0.0), (999.0, -999.0)),
            (77, None)
        );

        // sub_440550: identity basis, counter below 0x3F34FDF4, timer branch.
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let body = Sub440550Body {
            present_6: 1,
            pos: [1.0, 2.0, 3.0],
            basis: identity,
            field_128: RETAIL_BODY_SPEED_LIMIT - 1,
            field_2568: 1,
        };
        let mut actor = Sub440550Actor {
            pos: [10.0, 20.0, 30.0],
            dir: [1.0, 0.0, 0.0],
            field_12: 3,
            flags_247: 1,
            ..Default::default()
        };
        sub_440550_step(&mut actor, &body, true);
        assert_eq!(actor.velocity, [9.0, 18.0, 27.0]);
        assert_eq!(actor.pos, [2.0, 2.0, 3.0]);
        assert_eq!((actor.field_216, actor.timer_232), (1, 64));
        assert_eq!(actor.flags_247, 0x81);
        // Second call: timer already 64, so velocity is not re-latched.
        actor.pos = [10.0, 20.0, 30.0];
        sub_440550_step(&mut actor, &body, false);
        assert_eq!(actor.velocity, [9.0, 18.0, 27.0]);
        assert_eq!(actor.pos, [2.0, 2.0, 3.0]);
        assert_eq!(actor.flags_247, 0x81);
        // Gate equality (not less-than) and absent body skip the timer.
        let mut gated = actor;
        gated.timer_232 = 0;
        gated.velocity = [0.0; 3];
        let slow_equal = Sub440550Body {
            field_128: RETAIL_BODY_SPEED_LIMIT,
            ..body
        };
        sub_440550_step(&mut gated, &slow_equal, false);
        assert_eq!((gated.timer_232, gated.velocity), (0, [0.0; 3]));

        // sub_43F630: counter 32 -> angle 0, cos 1, sin 0, delta (2,3,0).
        let body = Sub43f630Body {
            active_6: 1,
            pos: [10.0, 20.0, 30.0],
            basis: identity,
            flags_248: 1,
            counter_1136: 32,
        };
        let mut actor = Sub43f630Actor {
            field_260: 2.0,
            field_264: 3.0,
            field_268: 4.0,
            ..Default::default()
        };
        assert!(sub_43f630_step(&mut actor, &body));
        assert_eq!(actor.angle_284, 0.0);
        assert_eq!(actor.delta, [2.0, 3.0, 0.0]);
        assert_eq!(actor.pos, [12.0, 23.0, 30.0]);
        // counter 64 -> angle 0.25, quarter turn: delta (0,3,4).
        let body = Sub43f630Body {
            flags_248: 0,
            counter_1136: 64,
            ..body
        };
        let mut actor2 = actor;
        actor2.pos = [0.0; 3];
        assert!(sub_43f630_step(&mut actor2, &body));
        assert_eq!(actor2.angle_284, 0.25);
        assert!((actor2.delta[0]).abs() < 1e-5);
        assert!((actor2.delta[1] - 3.0).abs() < 1e-5);
        assert!((actor2.delta[2] - 4.0).abs() < 1e-5);
        // Inactive body takes the sub_43E5D0 fallback and returns false.
        let inactive = Sub43f630Body {
            active_6: 0,
            ..body
        };
        let mut unchanged = Sub43f630Actor::default();
        assert!(!sub_43f630_step(&mut unchanged, &inactive));
        assert_eq!(unchanged.pos, [0.0; 3]);
    }

    #[test]
    fn labels_tables_and_roster_copies_pin_decompiled_offsets() {
        // sub_414590: even ring words -1, labels only when bit 4 clear.
        let out = sub_414590_labels(&[7, 12, 3], &[0, 4, 1], |_| "car");
        assert_eq!(out.ring, {
            let mut ring = [0i16; 16];
            for i in 0..8 {
                ring[2 * i] = -1;
            }
            ring
        });
        assert_eq!(
            out.labels,
            vec![Some("car7".to_string()), None, Some("car3".to_string())]
        );
        assert_eq!(out.marker_5ace20, 1);

        // sub_431A10: head insertion updates old head +44 and owner +40.
        let mut nodes = Vec::new();
        let mut owner_head = None;
        assert_eq!(
            sub_431a10_insert(&mut nodes, &mut owner_head, 0xAA, "first", 10, 20, true),
            Some(0)
        );
        assert_eq!(owner_head, Some(0));
        assert_eq!(
            (
                nodes[0].field_32,
                nodes[0].field_36,
                nodes[0].prev_40,
                nodes[0].next_44
            ),
            (10, 20, None, None)
        );
        assert_eq!(
            sub_431a10_insert(&mut nodes, &mut owner_head, 0xAA, "second", 30, 40, true),
            Some(1)
        );
        assert_eq!(owner_head, Some(1));
        assert_eq!(nodes[1].prev_40, Some(0));
        assert_eq!(nodes[0].next_44, Some(1));
        assert_eq!(nodes[1].owner, 0xAA);
        assert_eq!(nodes[0].name, "first");
        assert_eq!(
            sub_431a10_insert(&mut nodes, &mut owner_head, 0xAA, "no-alloc", 0, 0, false),
            None
        );
        assert_eq!(nodes.len(), 2);

        // sub_4323A0: 52-byte stride, call (+32,+40), return last address.
        let calls = RefCell::new(Vec::new());
        let last = sub_4323a0_walk(3, 0x100, &[(11, 22), (33, 44), (55, 66)], |a, b| {
            calls.borrow_mut().push((a, b))
        });
        assert_eq!(last, 0x100 + 104);
        assert_eq!(*calls.borrow(), vec![(11, 22), (33, 44), (55, 66)]);
        assert_eq!(
            sub_4323a0_walk(0, 0x100, &[], |_, _| panic!("no calls")),
            0x100
        );

        // sub_445DF0: pairfinal mode 0, count 8, selected 1.
        let a88 = [0x11, 0x22, 0x33];
        let prep = RefCell::new(Vec::new());
        let out = sub_445df0_select(0, 1, 8, &a88, 0x99, |i| prep.borrow_mut().push(i));
        assert_eq!(*prep.borrow(), (0..8).collect::<Vec<_>>());
        assert_eq!(
            out,
            Sub445df0Output {
                at_661d08: 0x22,
                at_661d0c: 0,
                at_661d10: 0x22,
                at_661d14: 0
            }
        );
        let out = sub_445df0_select(1, 2, 0, &a88, 0x99, |_| {});
        assert_eq!(
            out,
            Sub445df0Output {
                at_661d08: 0x11,
                at_661d0c: 0x99,
                at_661d10: 0x11,
                at_661d14: 0x99
            }
        );

        // sub_44FF70: mode is only 1, both global/current match, table hits.
        let mut table = [-1i32; 60];
        table[41] = 99;
        let fallback_called = Cell::new(false);
        assert_eq!(
            sub_44ff70_lookup(1, 99, &table, 1, 1, 1, || {
                fallback_called.set(true);
                55
            }),
            0
        );
        assert!(!fallback_called.get());
        assert_eq!(sub_44ff70_lookup(1, 123, &table, 1, 1, 1, || 55), 55);
        assert_eq!(sub_44ff70_lookup(2, 99, &table, 1, 1, 1, || 55), 0);
        assert_eq!(sub_44ff70_lookup(1, 99, &table, 1, 2, 1, || 55), 0);
        assert_eq!(sub_44ff70_lookup(1, 99, &table, 1, 1, 2, || 55), 0);

        // sub_463D00: nine triplets shifted by 3 dwords; header passed on.
        let mut arr: Vec<i32> = (0..32).collect();
        arr[0] = 0x2a;
        let header = Cell::new(0);
        assert!(sub_463d00_shift(true, &mut arr, |h| header.set(h)));
        assert_eq!(header.get(), 0x2a);
        assert_eq!(&arr[0..27], &(3..30).collect::<Vec<i32>>()[..]);
        assert_eq!(&arr[27..32], &[27, 28, 29, 30, 31]);
        let mut untouched = vec![1i32; 30];
        let called = Cell::new(false);
        assert!(!sub_463d00_shift(false, &mut untouched, |_| called.set(true)));
        assert!(!called.get());
        assert!(untouched.iter().all(|&v| v == 1));

        // sub_47CEB0: code/byte mapping.
        assert_eq!(sub_47ceb0_map(0, || panic!("no probe")), (0, None));
        assert_eq!(sub_47ceb0_map(1, || 1), (2, Some(1)));
        assert_eq!(sub_47ceb0_map(1, || 2), (2, Some(0)));
        assert_eq!(sub_47ceb0_map(1, || 0), (3, Some(1)));
        assert_eq!(sub_47ceb0_map(3, || panic!("no probe")), (2, Some(1)));
        assert_eq!(sub_47ceb0_map(2, || panic!("no probe")), (0, None));

        // sub_47E430: cyclic navigation over occupied = [T,T,T,F].
        let occupied = [true, true, true, false];
        let mut index = 0;
        assert_eq!(sub_47e430_cycle(&mut index, &occupied, || true), 2);
        assert_eq!(sub_47e430_cycle(&mut index, &occupied, || true), 1);
        let mut index = 2;
        assert_eq!(sub_47e430_cycle(&mut index, &occupied, || false), 0);
        let mut index = 0;
        assert_eq!(sub_47e430_cycle(&mut index, &occupied, || false), 1);

        // sub_47EE00: group = field_22 >> 16, 70-dword stride, zero terminates.
        let mut keys = vec![0i32; 280];
        keys[70] = 100;
        keys[140] = 200;
        keys[210] = 0;
        assert_eq!(
            sub_47ee00_find(1 << 16, 5, &keys, |k, a| k == 200 && a == 5),
            1
        );
        assert_eq!(sub_47ee00_find(1 << 16, 5, &keys, |_, _| false), -1);
        assert_eq!(sub_47ee00_find(0, 5, &keys, |_, _| true), -1);

        // sub_47EFB0: case-insensitive name match and flag/word copies.
        let table = [
            Sub47efb0Entry {
                name: "Hello",
                fields: [1, 2, 3, 4, 5],
                flags: 0x31,
            },
            Sub47efb0Entry {
                name: "Other",
                fields: [9; 5],
                flags: 0x40,
            },
        ];
        let mut fields = Sub47efb0Fields::default();
        let ret = sub_47efb0_match(&mut fields, "hello", &table);
        assert_eq!(ret, 0x30);
        assert_eq!(fields.dwords_0_16, [1, 2, 3, 4, 5]);
        assert_eq!(fields.byte_30, 4);
        assert_eq!(fields.word_32, 0x30);
        let mut fields = Sub47efb0Fields::default();
        let ret = sub_47efb0_match(&mut fields, "other", &table);
        assert_eq!(ret, 0x40);
        assert_eq!(fields.byte_30, 0);
        let mut fields = Sub47efb0Fields::default();
        assert_eq!(sub_47efb0_match(&mut fields, "missing", &table), 0);
        assert_eq!(fields, Sub47efb0Fields::default());

        // sub_479E60: pairfinal active + mask 0x3F copies 6 of 8 slots, >>8.
        let mut values = [0i32; 33];
        for j in 0..8 {
            values[20 + j] = (j as i32 + 1) << 8;
        }
        let mut out = [0i32; 8];
        let count = sub_479e60_update(1, &[true], &[0x3f], |_| Some(values), &mut out);
        assert_eq!(count, 1);
        assert_eq!(out, [1, 2, 3, 4, 5, 6, 0, 0]);
        let mut out2 = [-1i32; 8];
        sub_479e60_update(1, &[false], &[0xff], |_| Some(values), &mut out2);
        assert_eq!(out2, [-1; 8]);

        // sub_479F80: pairfinal dword_7C471C=1, color -15041429.
        let out = sub_479f80_pick(1, 7, 1, &[true], &[555], |a| 100 + a);
        assert_eq!(
            out,
            Sub479f80Result {
                value: 107,
                word_5b37ec: 0,
                color_5b380c: None
            }
        );
        let out = sub_479f80_pick(0, 7, 1, &[true], &[555], |_| panic!("must use entry"));
        assert_eq!(
            out,
            Sub479f80Result {
                value: 555,
                word_5b37ec: 1,
                color_5b380c: Some(-15041429)
            }
        );
        let out = sub_479f80_pick(0, 7, 1, &[false], &[555], |a| a + 1);
        assert_eq!(
            out,
            Sub479f80Result {
                value: 8,
                word_5b37ec: 1,
                color_5b380c: Some(RETAIL_COLOR_5B380C)
            }
        );
    }

    #[test]
    fn file_size_and_directory_scans_match_retail_loops() {
        // sub_4502A0: ftell / entry_bytes via cached or resolved entry size.
        assert_eq!(sub_4502a0_count(1000, 40, 0, || 7), Some(25));
        assert_eq!(sub_4502a0_count(1000, 40, 9, || panic!("cached")), Some(25));
        assert_eq!(sub_4502a0_count(1000, 40, 0, || 0), None);
        // sub_453790: seek offset is entry_bytes * index.
        assert_eq!(sub_453790_seek(40, 7, 0, || 3), Some(280));
        assert_eq!(sub_453790_seek(40, 7, 3, || panic!("cached")), Some(280));
        assert_eq!(sub_453790_seek(40, 7, 0, || 0), None);
        // sub_460540: pairfinal dword_6817A8 = 0; then >>17 = 3.
        assert_eq!(sub_460540_shift(100, 7, 0, |x, y| x * 1000 + y), 7100);
        assert_eq!(
            sub_460540_shift(100, 7, 0x0006_0000, |x, y| x * 1000 + y),
            7 * 1000 + 97
        );
        // sub_463680: cleared bit is observed by the middle call, then toggled.
        let mut flags = 0x03u8;
        let seen = Cell::new(0);
        let mut store = 0;
        assert_eq!(
            sub_463680_toggle(&mut flags, |v| seen.set(v), &mut store, 0x1234),
            0
        );
        assert_eq!((seen.get(), flags, store), (0x02, 0x03, 0x1234));
        let mut flags = 0u8;
        let mut store = 0;
        sub_463680_toggle(&mut flags, |_| {}, &mut store, 0);
        assert_eq!((flags, store), (1, 0));

        // sub_471BF0 / sub_471DA0: directory attribute is 0x10.
        let entries = [
            (0x20, "file"),
            (0x10, "Cars"),
            (0x10, "Keep"),
            (0x20, "other"),
        ];
        let mut active = true;
        assert_eq!(
            sub_471bf0_next_dir(&mut active, &entries, ("Cars", "Skip")),
            Some(2)
        );
        assert_eq!(
            sub_471bf0_next_dir(&mut active, &[(0x20, "file")], ("Cars", "Skip")),
            None
        );
        assert!(!active);
        assert_eq!(
            sub_471bf0_next_dir(&mut active, &entries, ("Cars", "Skip")),
            None
        );
        let mut active = true;
        assert_eq!(
            sub_471da0_next_file(&mut active, &[(0x10, "Cars"), (0x20, "file")]),
            Some(1)
        );
        assert_eq!(sub_471da0_next_file(&mut active, &[(0x10, "Cars")]), None);
        assert!(!active);

        // sub_4275D0: pairfinal dword_5E05B0=12, dword_7C4CE4=0, tables stride 7.
        let mut a = [9i32; 21];
        let mut b = [9i32; 21];
        let init = sub_4275d0_init(0, 0, &[0x23], &mut a, &mut b);
        assert_eq!(
            init,
            Sub4275d0Init {
                byte_5aebf0: 4,
                selected_5cefc0: 0,
                pointer_5ae5e0: None
            }
        );
        for i in 0..21 {
            let expect = if i % 7 == 0 { 0 } else { 9 };
            assert_eq!((a[i], b[i]), (expect, expect));
        }
        let mut a = [9i32; 21];
        let mut b = [9i32; 21];
        let init = sub_4275d0_init(1, 0, &[0x23], &mut a, &mut b);
        assert_eq!(init.selected_5cefc0, 0x23);
        assert_eq!(init.byte_5aebf0, 4);

        // sub_430E60 / sub_4310A0 / sub_431110: 12 records, stride 548.
        let flags = [0u8, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0];
        let calls = RefCell::new(Vec::new());
        let (ret, n) = sub_430e60_scan(&flags, 0x77, |i| calls.borrow_mut().push(i));
        assert_eq!((ret, n), (0x77, 3));
        assert_eq!(*calls.borrow(), vec![2, 5, 9]);
        let calls = RefCell::new(Vec::new());
        let (ret, n) = sub_4310a0_scan(&flags, 0x78, |i| calls.borrow_mut().push(i));
        assert_eq!((ret, n), (0x78, 3));
        assert_eq!(*calls.borrow(), vec![2, 5, 9]);
        let calls = RefCell::new(Vec::new());
        let (ret, n) = sub_431110_scan(&flags, 0x79, |i| calls.borrow_mut().push(i));
        assert_eq!((ret, n), (0x79, 3));
        assert_eq!(*calls.borrow(), vec![2, 5, 9]);

        // sub_418E70: limit = 2*10 + 5 + 22 = 47; abs(distance) < 47.
        let entries = [(0x10, -46), (0x10, 47), (0x00, 1), (0x10, 46)];
        assert!(sub_418e70_near(&entries, 5, 20));
        assert!(!sub_418e70_near(&entries[1..3], 5, 20));
        assert!(sub_418e70_near(&[(0x10, -46)], 5, 20));
        // sub_438550: selector wraps 0..3 modulo 4.
        let mut index = 3;
        assert_eq!(sub_438550_advance(&mut index, || 77), 77);
        assert_eq!(index, 0);
        let mut index = 0;
        sub_438550_advance(&mut index, || 0);
        assert_eq!(index, 1);
        // sub_4411E0: both predicates gate increment/reset of dword_65A9D8[2*a2].
        let mut counters = [0i32, 0, 5, 0, 9, 0];
        assert_eq!(
            sub_4411e0_gate(
                0,
                2,
                || panic!("missing body"),
                || panic!("missing body"),
                &mut counters
            ),
            0
        );
        assert_eq!(counters[4], 9);
        assert_eq!(sub_4411e0_gate(1, 2, || true, || true, &mut counters), 2);
        assert_eq!(counters[4], 10);
        assert_eq!(
            sub_4411e0_gate(1, 2, || false, || panic!("short-circuit"), &mut counters),
            2
        );
        assert_eq!(counters[4], 0);
        assert_eq!(sub_4411e0_gate(1, 1, || true, || false, &mut counters), 1);
        assert_eq!(counters[2], 0);
        assert_eq!(counters[3], 0);
    }
}
