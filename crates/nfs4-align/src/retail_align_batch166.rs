//! Alignment batch 166: small retail 4.50 functions in `0x004F0000..0x00590000`.
//!
//! Each item is a deterministic, safe Rust re-expression of one Hex-Rays
//! function from `re/decompiled/all/`.  Tests pin the decompiler literals or
//! numeric values read from `build/rdc/pairfinal.full.bin`.
#![allow(dead_code)]

use nfs4_engine::retail_math::{retail_float_div, retail_sincos_turns};

/// `sub_4F07E0`: minimum of the `f32` at offset 8 of every 32-byte entry.
/// The retail loop starts at `65535.0`.  The raw `fcom st(1); fnstsw ax; sahf;
/// jbe` sequence keeps the old accumulator only when `value > best`, and
/// stores `value` otherwise (including equality and x87 unordered).
/// Trailing bytes shorter than one 32-byte entry are ignored.
pub fn sub_4f07e0_min_at_offset_8(bytes: &[u8]) -> f32 {
    let mut best = 65535.0_f32;
    for entry in bytes.chunks_exact(32) {
        let value = f32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]);
        if !(value > best) {
            best = value;
        }
    }
    best
}

/// `sub_4FB960`: the progress/deadline poll gate.  `word_82650C != 0`,
/// `dword_826518 == 3` and `sub_4F2490() < dword_9E6D54`, or a latched button
/// (`byte_5C3AD1 != 0`), make the poll succeed.
pub fn sub_4fb960_is_due(
    service_on: bool,
    state: i32,
    progress: i32,
    deadline: i32,
    pressed: bool,
) -> bool {
    (service_on && state == 3 && progress < deadline) || pressed
}

/// `sub_4FC340`: the eight-byte slot message with tag byte 2 and the argument
/// copied to the dword at offset 4.
pub fn sub_4fc340_slot_message(argument: i32) -> [u8; 8] {
    let mut message = [0u8; 8];
    message[0] = 2;
    message[4..8].copy_from_slice(&argument.to_le_bytes());
    message
}

/// `sub_4FC5E0`: when `word_82650C == 0`, emit the eight-byte timer message
/// with tag byte 3 and `dword_9E6D54` at offset 4.
pub fn sub_4fc5e0_timer_message(service_on: bool, tick: u32) -> Option<[u8; 8]> {
    if service_on {
        return None;
    }
    let mut message = [0u8; 8];
    message[0] = 3;
    message[4..8].copy_from_slice(&tick.to_le_bytes());
    Some(message)
}

/// `sub_504140`: OR bit `i` into the mask when the `i`-th of four probes
/// succeeds.  Bit 0 is the low bit; the loop covers exactly four slots.
pub fn sub_504140_slot_mask(present: [bool; 4]) -> u32 {
    let mut mask = 0_u32;
    for (index, &hit) in present.iter().enumerate() {
        if hit {
            mask |= 1_u32 << index;
        }
    }
    mask
}

/// `sub_5047C0`: clamp the queried value to 32..=512 then scale by `1 << 20`.
pub fn sub_5047c0_clamped_shift(raw: i32) -> i32 {
    raw.clamp(32, 512) << 20
}

/// `sub_504B90`: rewrite a resource name into the 52-byte scratch buffer.
/// `/` becomes `\`, `@` terminates the copied name (the zero byte is copied),
/// at most 51 bytes are written, and a decimal suffix after `@` is returned.
/// The original keeps reading until a NUL; the bounded slice here stops at the
/// end of the supplied input instead of reading past it.
pub fn sub_504b90_normalise_resource(input: &[u8]) -> (Vec<u8>, Option<u32>) {
    let mut out = Vec::new();
    let mut index = 0_usize;
    let mut budget = 52_usize;
    if input.first().copied().unwrap_or(0) == 0 {
        return (out, None);
    }
    loop {
        budget = budget.saturating_sub(1);
        if budget == 0 {
            break;
        }
        let byte = input.get(index).copied().unwrap_or(0);
        index += 1;
        let byte = if byte == b'/' { b'\\' } else { byte };
        let byte = if byte == b'@' { 0 } else { byte };
        out.push(byte);
        if byte == 0 {
            break;
        }
        if index >= input.len() {
            // The original sees the C string's terminating NUL just past the
            // last supplied byte.
            out.push(0);
            break;
        }
    }
    let ended_at_at = index > 0 && input.get(index - 1) == Some(&b'@');
    let suffix = if ended_at_at {
        match input.get(index).copied() {
            Some(byte) if byte.is_ascii_digit() => {
                let mut end = index;
                while end < input.len() && input[end].is_ascii_digit() {
                    end += 1;
                }
                std::str::from_utf8(&input[index..end])
                    .ok()
                    .and_then(|text| text.parse::<u32>().ok())
            }
            _ => None,
        }
    } else {
        None
    };
    (out, suffix)
}

/// `sub_505480`: set bit 7 (`0x80`) in the flags byte of a screen entry.
pub fn sub_505480_set_flag(flag: &mut u8) {
    *flag |= 0x80;
}

/// `sub_5054B0`: clear bit 7 (`0x80`) in the flags byte of a screen entry.
pub fn sub_5054b0_clear_flag(flag: &mut u8) {
    *flag &= !0x80;
}

/// `sub_5054E0`: walk a list of screen selectors with stride 28 until the
/// dword at offset 4 is zero, applying set (`clear == false`) or clear
/// (`clear == true`) of bit 7 to the indexed flag byte.  Returns how many
/// non-zero selectors were applied.
pub fn sub_5054e0_apply(selectors: &[u32], flags: &mut [u8], clear: bool) -> usize {
    let mut applied = 0_usize;
    for &selector in selectors {
        if selector == 0 {
            break;
        }
        if let Some(flag) = flags.get_mut(selector as usize) {
            if clear {
                sub_5054b0_clear_flag(flag);
            } else {
                sub_505480_set_flag(flag);
            }
        }
        applied += 1;
    }
    applied
}

/// `sub_505F40`: the medium-term countdown globals.  The original stores
/// `limit`/`remaining`, computes `limit / 384` (minimum 1) as the step, clears
/// the active flag, and calls `sub_505400(0x180)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailMediumTimer {
    pub limit: i32,
    pub remaining: i32,
    pub step: i32,
    pub active: bool,
}

/// Starts the medium-term timer at `now` ticks (dump value `dword_9E6D54`).
pub fn sub_505f40_set_limit(now: i32) -> RetailMediumTimer {
    RetailMediumTimer {
        limit: now,
        remaining: now,
        step: (now / 384).max(1),
        active: false,
    }
}

/// `sub_506050`: one timer tick.  Only an active timer changes state.  A zero
/// remaining value finishes immediately; otherwise `step` is subtracted and the
/// timer finishes when the old remaining minus the step is not positive.
/// Returns the new remaining value and whether the finish callback is due;
/// `None` means the timer is not active.
pub fn sub_506050_advance(active: bool, remaining: i32, step: i32) -> Option<(i32, bool)> {
    if !active {
        return None;
    }
    if remaining == 0 {
        return Some((0, true));
    }
    let next = remaining - step;
    if next <= 0 {
        Some((0, true))
    } else {
        Some((next, false))
    }
}

/// `sub_508B90`: choose the two texture-dimension globals.  A negative flags
/// byte (`< 0`), `(flags & 0xF) == 1` with size above `0x200000`, or any size
/// above `0x400000` selects `(256, 256)`; otherwise `(128, 256)`.
pub fn sub_508b90_split_and_scale(negative_flag_byte: bool, flags: u32, size: i32) -> (i32, i32) {
    let high = negative_flag_byte || ((flags & 0xF) == 1 && size > 0x20_0000) || size > 0x40_0000;
    if high {
        (256, 256)
    } else {
        (128, 256)
    }
}

/// `sub_50BB40`: fade weights written to float fields 615 and 616 from
/// `fabs(field 609)` and the sub-tick timer fraction.  Returns `(w615, w616)`;
/// `w615 = -timer * |source|` and `w616 = -(1 - timer) * |source|`.  The
/// intermediate casts follow the decompiled `float` stores.
pub fn sub_50bb40_fade_weights(source: f32, timer: f32) -> (f32, f32) {
    let magnitude = f64::from(source.abs());
    let rest = (-(1.0_f64 - f64::from(timer))) as f32;
    let weight616 = (magnitude * f64::from(rest)) as f32;
    let weight615 = (magnitude * f64::from(-timer)) as f32;
    (weight615, weight616)
}

/// `sub_511240`: the next deadline is `dword_9E6D54 + 640`.
pub const fn sub_511240_deadline(now: i32) -> i32 {
    now.wrapping_add(640)
}

/// `sub_513030`: the pause/continue gate.  `dword_7C4BE8` must be non-zero,
/// either `dword_7C4BEC <= 1` or `dword_7C4D40 == 0`, and the probed value
/// must be zero.
pub fn sub_513030_allows(flag_7c4be8: u32, selector: i32, flag_7c4d40: u32, probe: i32) -> bool {
    flag_7c4be8 != 0 && (selector <= 1 || flag_7c4d40 == 0) && probe == 0
}

/// `sub_513580`: add `delta`, fold the result once into 0..4 (`>= 5 -> 0`,
/// `< 0 -> 4`), and repeat while `ready()` is false and the result differs
/// from `start`.  This walks the five menu states without changing the
/// single-fold behaviour for out-of-range deltas.
pub fn sub_513580_wrap5(start: i32, delta: i32, mut ready: impl FnMut() -> bool) -> i32 {
    let mut value = start;
    loop {
        value += delta;
        if value >= 5 {
            value = 0;
        }
        if value < 0 {
            value = 4;
        }
        if ready() || value == start {
            break;
        }
    }
    value
}

/// `sub_514810`: returns 1 (true) only when both the first and last byte are
/// not the space character 32.  An empty slice is treated as false here; the
/// original would read one byte before the buffer for an empty string.
pub fn sub_514810_is_tight(text: &[u8]) -> bool {
    !text.is_empty() && text[0] != 32 && text[text.len() - 1] != 32
}

/// `sub_51C4B0`: run when `dword_6813B4 >= dword_853B28` and
/// `dword_853B70 == 0`.
pub const fn sub_51c4b0_should_run(now: i32, threshold: i32, flag: i32) -> bool {
    now >= threshold && flag == 0
}

/// `sub_52A260`: the three accepted stream magics (little-endian ASCII
/// `MADm`, `MADe`, `MADk`).
pub fn sub_52a260_is_stream_magic(magic: u32) -> bool {
    matches!(magic, 0x6D44_414D | 0x6544_414D | 0x6B44_414D)
}

/// `sub_530120`: scan `rows * cols` words.  `0xF000` in the top nibble is
/// skipped, another non-zero top nibble aborts with 2, and any zero top
/// nibble sets the "saw zero" result to 1.  With no zero nibble the result is
/// 0; the first unexpected nibble returns 2.
pub fn sub_530120_classify_words(words: &[u16], rows: usize, cols: usize) -> i32 {
    let mut saw_zero = false;
    for &word in words.iter().take(rows.saturating_mul(cols)) {
        let high = word & 0xF000;
        if high == 0xF000 {
            continue;
        }
        if high != 0 {
            return 2;
        }
        saw_zero = true;
    }
    if saw_zero {
        1
    } else {
        0
    }
}

/// `sub_5301B0`: the dword variant of `sub_530120`; tests the top byte
/// (`0xFF000000`) instead of the top nibble.
pub fn sub_5301b0_classify_dwords(words: &[u32], rows: usize, cols: usize) -> i32 {
    let mut saw_zero = false;
    for &word in words.iter().take(rows.saturating_mul(cols)) {
        let high = word & 0xFF00_0000;
        if high == 0xFF00_0000 {
            continue;
        }
        if high != 0 {
            return 2;
        }
        saw_zero = true;
    }
    if saw_zero {
        1
    } else {
        0
    }
}

/// `sub_534470`: clear rows `start..9` of the 9-by-10 dword grid, returning
/// the number of dwords cleared.  A start at or past 9 clears nothing.
pub fn sub_534470_clear_rows(start: usize, grid: &mut [u32; 90]) -> usize {
    if start >= 9 {
        return 0;
    }
    let first = start * 10;
    grid[first..].fill(0);
    90 - first
}

/// `sub_53A960`: the refresh predicate.  A time going backwards (`now < last`)
/// or an elapsed interval of `1920` ticks (mode != 2) / `7680` ticks
/// (mode == 2) triggers a refresh.
pub fn sub_53a960_should_refresh(now: i32, last: i32, selector: i32) -> bool {
    let interval = if selector == 2 { 7680 } else { 1920 };
    now < last || last.wrapping_add(interval) <= now
}

/// The three values `sub_53B040` derives before calling `sub_45FE20`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailProgressFlags {
    pub count: u32,
    pub nonempty: bool,
    pub behind: bool,
}

/// `sub_53B040`: with no entries both predicates are false.  Otherwise
/// `nonempty` is `field68 > 0` and `behind` is
/// `field68 < used.wrapping_sub(8)`, exactly the unsigned comparison in the
/// decompiled expression `*((DWORD*)record + 68) < sub_4E5530(record) - 8`.
pub fn sub_53b040_progress_flags(count: u32, field68: u32, used: u32) -> RetailProgressFlags {
    if count == 0 {
        RetailProgressFlags {
            count,
            nonempty: false,
            behind: false,
        }
    } else {
        RetailProgressFlags {
            count,
            nonempty: field68 > 0,
            behind: field68 < used.wrapping_sub(8),
        }
    }
}

/// `sub_53BD70`: compare six-dword records in order and return the first
/// matching index, or -1.  The original copies each record into a local
/// buffer before calling `sub_4ECA60`; the closure keeps that per-record
/// value semantics.
pub fn sub_53bd70_find_matching(
    records: &[[i32; 6]],
    mut matches: impl FnMut(&[i32; 6]) -> bool,
) -> i32 {
    for (index, record) in records.iter().enumerate() {
        if matches(record) {
            return index as i32;
        }
    }
    -1
}

/// Base of the two 36-byte record tables used by `sub_53D630`/`sub_53D9C0`.
pub const RETAIL_RECORD_TABLE0: u32 = 0x008B_0068;
/// The `selector == 1` table at `unk_8B0770`.
pub const RETAIL_RECORD_TABLE1: u32 = 0x008B_0770;

/// `sub_53D630`: resolve `selector` and lookup index to `base + 36 * index + 8`;
/// -1 from the lookup means no record and returns zero.  The base is
/// `0x8B0770` when `selector == 1`, otherwise `0x8B0068`.
pub fn sub_53d630_record_address(selector: i32, index: i32) -> u32 {
    if index == -1 {
        return 0;
    }
    let base = if selector == 1 {
        RETAIL_RECORD_TABLE1
    } else {
        RETAIL_RECORD_TABLE0
    };
    base.wrapping_add((index as u32).wrapping_mul(36))
        .wrapping_add(8)
}

/// `sub_53D9C0`: copy 36-byte records from `src` into the table selected by
/// `selector` (1 selects `table1`), at most 50 records.  A source shorter
/// than one record copies nothing.  Returns the number of bytes copied, which
/// is what the original's `v4` counter holds when its loop exits.
pub fn sub_53d9c0_copy_records(
    selector: i32,
    src: &[u8],
    table0: &mut [u8],
    table1: &mut [u8],
) -> usize {
    let dst = if selector == 1 { table1 } else { table0 };
    if src.len() < 36 {
        return 0;
    }
    let mut source_offset = 0_usize;
    let mut copied = 0_usize;
    while source_offset + 36 <= src.len() && copied < 50 {
        dst[copied * 36..copied * 36 + 36].copy_from_slice(&src[source_offset..source_offset + 36]);
        source_offset += 36;
        copied += 1;
    }
    copied * 36
}

/// `sub_53E220`: the quadratic response curve.  With the pairfinal constants
/// `flt_5A994D = -60.0`, `dword_5C37E8 = 360`, `dbl_5A9951 = 0.9`,
/// `flt_5A9959 = 65536.0`:
/// `v5 = (a1 - 60) / 360 * 0.9` (f32 store), `v1 = v5 * v5`, clamped to
/// 0..=1, and the returned integer is `f32(v1) * 65536` truncated.
pub fn sub_53e220_volume_curve(a1: f32) -> f32 {
    let v5 = ((f64::from(a1) + f64::from(-60.0_f32)) / 360.0 * 0.9) as f32;
    let v1 = f64::from(v5) * f64::from(v5);
    let clamped = if v1 >= 0.0 {
        if v1 > 1.0 {
            1.0
        } else {
            v1
        }
    } else {
        0.0
    };
    clamped as f32
}

/// The integer scaling tail of `sub_53E220` with the dump constant 65536.0.
pub fn sub_53e220_scaled(a1: f32) -> i32 {
    (sub_53e220_volume_curve(a1) * 65536.0_f32) as i32
}

/// `sub_53FF40`: the seven arguments passed to `sub_53E770`.  The first two
/// are `a2`/`a4`, then `90*a3 + 60`, `96*a2 + 249`, two ones, and the alpha
/// term `((a1 * dword_8B0F84 / 24) << 24) + 0xFFFFFF` (wrapping 32-bit).
pub fn sub_53ff40_glyph_parameters(a1: i32, a2: i32, a3: i32, a4: i32, max_alpha: i32) -> [i32; 7] {
    let x = 90_i32.wrapping_mul(a3).wrapping_add(60);
    let y = 96_i32.wrapping_mul(a2).wrapping_add(249);
    let alpha = a1
        .wrapping_mul(max_alpha)
        .wrapping_div(24)
        .wrapping_shl(24)
        .wrapping_add(0x00FF_FFFF);
    [a2, a4, x, y, 1, 1, alpha]
}

/// `sub_54505A`: advance through 12-byte ring entries while the first dword is
/// non-zero.  Advancing past `0x9E690B` wraps back to `0x8C198C`.
pub fn sub_54505a_find_slot(mut cursor: u32, occupied: impl Fn(u32) -> bool) -> u32 {
    while occupied(cursor) {
        cursor = cursor.wrapping_add(12);
        if cursor > 0x009E_690B {
            cursor = 0x008C_198C;
        }
    }
    cursor
}

/// `sub_545870`: free the slot selected by the low nibble of `slot` when its
/// table entry is non-zero, clearing that entry; returns whether it was freed.
pub fn sub_545870_release_slot(table: &mut [u32; 16], slot: i32) -> bool {
    let index = (slot as u32 & 0xF) as usize;
    if table[index] == 0 {
        return false;
    }
    table[index] = 0;
    true
}

/// `sub_547220`: `sin(turns) / cos(turns)` through the retail turn wrappers:
/// the sine and cosine are each rounded to `f32`, then divided via
/// `sub_547190` to a double.
pub fn sub_547220_tan_turns(a1: f32) -> f64 {
    let (sin, cos) = retail_sincos_turns(a1);
    retail_float_div(sin, cos)
}

/// `sub_548660`: overlapping forward-copy fallback.  When `dst` is strictly
/// inside `(src, src + len)` the copy runs backwards from the end; otherwise
/// the original calls an outside memcpy helper and this function returns
/// `false` without touching the buffer.
pub fn sub_548660_overlap_copy(buffer: &mut [u8], src: usize, dst: usize, len: usize) -> bool {
    if dst <= src || dst >= src + len {
        return false;
    }
    for offset in (0..len).rev() {
        buffer[dst + offset] = buffer[src + offset];
    }
    true
}

/// Routing result of `sub_5493C0`: kinds 0..=2 use the low-level path, kind 3
/// calls the entry handler, and everything else returns -7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailStreamRoute {
    Low,
    Handler,
    Unsupported,
}

/// The -7 return code of `sub_5493C0` for kinds other than 0..=3.
pub const RETAIL_STREAM_UNSUPPORTED: i32 = -7;

/// `sub_5493C0`: read byte `16 * index + 5` from the stream table and route
/// it: 0..=2 to the low path, 3 to the handler, otherwise unsupported.
pub fn sub_5493c0_route_from_table(table: &[u8], index: usize) -> RetailStreamRoute {
    let kind = table.get(index * 16 + 5).copied().unwrap_or(0xFF);
    match kind {
        0..=2 => RetailStreamRoute::Low,
        3 => RetailStreamRoute::Handler,
        _ => RetailStreamRoute::Unsupported,
    }
}

/// Handler selected by the `sub_549F70` dword magic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailStreamOpcode {
    Scd,
    Sch,
    Sce,
    Scc,
}

/// `sub_549F70`: dispatch the four stream opcode dwords; any other value
/// releases the message and returns the (decompiled) uninitialised value, so
/// this model returns `None`.
pub fn sub_549f70_opcode(magic: u32) -> Option<RetailStreamOpcode> {
    match magic {
        0x6C44_4353 => Some(RetailStreamOpcode::Scd),
        0x6C48_4353 => Some(RetailStreamOpcode::Sch),
        0x6C45_4353 => Some(RetailStreamOpcode::Sce),
        0x6C43_4353 => Some(RetailStreamOpcode::Scc),
        _ => None,
    }
}

/// `sub_54A860`: initialise every third dword of a 768-dword scratch array to
/// -1 (the indices 0, 3, ..., 765) and emit `(j + 1, j)` for `j` in
/// `0..count`.  Returns zero as the original does.
pub fn sub_54a860_init(
    sentinels: &mut [u32; 768],
    count: usize,
    mut link: impl FnMut(u32, u32),
) -> usize {
    for index in (0..768).step_by(3) {
        sentinels[index] = u32::MAX;
    }
    for j in 0..count {
        link(j as u32 + 1, j as u32);
    }
    0
}

/// `sub_54D570`: the eight-entry cache of dwords.  Returns the byte offset
/// (`slot * 4`) of the existing entry, else inserts into slot 0 or the first
/// empty slot and returns its byte offset.  When all eight slots are occupied
/// and none matches, the original returns `8 * 4 = 32`.
pub fn sub_54d570_slot(cache: &mut [u32; 8], value: u32) -> usize {
    if value != cache[0] {
        for index in 1..8 {
            if cache[index] == value {
                return index * 4;
            }
        }
        if cache[0] != 0 {
            for index in 1..8 {
                if cache[index] == 0 {
                    cache[index] = value;
                    return index * 4;
                }
            }
            return 32;
        }
        cache[0] = value;
    }
    0
}

/// `sub_54F680`: when the ids match, add `(dx, dy, dx, dy)` to the four
/// dwords of the point.  Returns whether the translation happened.
pub fn sub_54f680_translate(
    point: &mut [i32; 4],
    expected_id: i32,
    actual_id: i32,
    dx: i32,
    dy: i32,
) -> bool {
    if expected_id != actual_id {
        return false;
    }
    point[0] = point[0].wrapping_add(dx);
    point[1] = point[1].wrapping_add(dy);
    point[2] = point[2].wrapping_add(dx);
    point[3] = point[3].wrapping_add(dy);
    true
}

/// `sub_5509F0`: convert 256 source entries whose first three bytes are
/// red/green/blue into `0xFFRRGGBB` dwords.  The fourth byte is not read.
pub fn sub_5509f0_decode_palette(source: &[[u8; 4]; 256]) -> [u32; 256] {
    let mut palette = [0_u32; 256];
    for (out, pixel) in palette.iter_mut().zip(source.iter()) {
        *out = 0xFF00_0000
            | (u32::from(pixel[0]) << 16)
            | (u32::from(pixel[1]) << 8)
            | u32::from(pixel[2]);
    }
    palette
}

/// `sub_551BD0`: for each of the low `nibbles` nibbles, read the source nibble
/// (low first for even positions, high for odd) and, when it is non-zero,
/// replace that nibble in the destination byte while preserving the other
/// nibble.  Zero source nibbles leave the destination untouched.
pub fn sub_551bd0_merge_nibbles(source: &[u8], destination: &mut [u8], nibbles: usize) {
    for position in 0..nibbles {
        let byte = source[position >> 1];
        let value = if position & 1 != 0 {
            (byte >> 4) as u8
        } else {
            byte & 0xF
        };
        if value == 0 {
            continue;
        }
        let dst = &mut destination[position >> 1];
        if position & 1 != 0 {
            *dst = (*dst & 0x0F) | (value << 4);
        } else {
            *dst = (*dst & 0xF0) | value;
        }
    }
}

/// Result of the two-level table lookup in `sub_551FF0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailKeyAction {
    Invoked(Option<u32>),
    Fallback(u16),
}

/// `sub_551FF0`: values below 256 index the low byte table; larger values
/// index the high table with `value >> 8`.  A non-zero handler id dispatches
/// its function pointer (if non-null) and yields 0 from the original; a zero
/// id returns the value unchanged.
pub fn sub_551ff0_route(
    value: u16,
    low_table: &[u8; 256],
    high_table: &[u8],
    handlers: &[Option<u32>],
) -> RetailKeyAction {
    let id = if value >= 256 {
        high_table.get((value >> 8) as usize).copied().unwrap_or(0)
    } else {
        low_table[value as usize]
    };
    if id != 0 {
        let handler = handlers.get(id as usize).copied().flatten();
        RetailKeyAction::Invoked(handler)
    } else {
        RetailKeyAction::Fallback(value)
    }
}

/// `sub_552AA0`: write the four float fields at indices 52..=55:
/// `[x, x + width, y, y + height]`.
pub fn sub_552aa0_rect(x: f32, y: f32, width: f32, height: f32) -> [f32; 4] {
    [x, x + width, y, y + height]
}

/// `sub_552BD0`: build the identity sequence `0..count`; a zero request uses
/// the decompiled default 400.  The original fills `dword_5C4464`.
pub fn sub_552bd0_sequence(count: u32) -> Vec<u32> {
    let count = if count == 0 { 400 } else { count };
    (0..count).collect()
}

/// `sub_553240`: the binary search used for 11-u16 record keys.  `count` is the
/// initial subspace length; a larger-than-mid key shrinks the lower half and
/// advances the base, otherwise only the length is halved.  Returns the key
/// index or `None` (the original returns a null pointer).
pub fn sub_553240_binary_search(keys: &[u16], key: u16, count: usize) -> Option<usize> {
    let mut base = 0_usize;
    let mut length = count.min(keys.len());
    loop {
        if length == 0 {
            return None;
        }
        let index = base + (length >> 1);
        let current = *keys.get(index)?;
        if key == current {
            return Some(index);
        }
        if i32::from(key) - i32::from(current) > 0 {
            length -= 1;
            base = index + 1;
        }
        length >>= 1;
        if length == 0 {
            return None;
        }
    }
}

/// `sub_5532E0`: direct probe at record `(key - 32) * 11`, falling back to the
/// 11-stride binary search of `sub_553240` over `count` records when the direct
/// record does not hold `key`.
pub fn sub_5532e0_lookup(key: u16, records: &[u16], count: usize) -> Option<usize> {
    if let Some(slot) = (key as usize)
        .checked_sub(32)
        .and_then(|i| i.checked_mul(11))
    {
        if slot < count.saturating_mul(11) && records.get(slot) == Some(&key) {
            return Some(slot);
        }
    }
    let mut base = 0_usize;
    let mut length = count.min(records.len() / 11);
    loop {
        if length == 0 {
            return None;
        }
        let index = base + (length >> 1);
        let current = *records.get(index * 11)?;
        if key == current {
            return Some(index * 11);
        }
        if i32::from(key) - i32::from(current) > 0 {
            length -= 1;
            base = index + 1;
        }
        length >>= 1;
        if length == 0 {
            return None;
        }
    }
}

/// Tags that terminate the walk in `sub_5553A0`.
const RETAIL_TRAVERSAL_TAGS: [u8; 8] = [34, 36, 35, 41, 42, 44, 45, 46];

/// `sub_5553A0`: follow the signed 24-bit relative offset stored in bits
/// 8..31 of each record dword.  Records whose low byte is one of the eight
/// termination tags return their byte offset; a zero offset or a failed tag
/// returns `None`.  The model is bounded to the supplied blob.
pub fn sub_5553a0_walk(blob: &[u8]) -> Option<usize> {
    let mut offset = 0_usize;
    for _ in 0..=blob.len() {
        let head = *blob.get(offset)?;
        if RETAIL_TRAVERSAL_TAGS.contains(&head) {
            return Some(offset);
        }
        let b1 = *blob.get(offset + 1)?;
        let b2 = *blob.get(offset + 2)?;
        let b3 = *blob.get(offset + 3)?;
        let delta = i32::from_le_bytes([0, b1, b2, b3]) >> 8;
        if delta == 0 {
            return None;
        }
        let next = offset as i64 + i64::from(delta);
        if next < 0 || next as usize >= blob.len() {
            return None;
        }
        offset = next as usize;
    }
    None
}

/// The 32-byte pool nodes used by `sub_555410`/`sub_555490`/`sub_555510`.
/// The magic dword 1179796805 (`0x46524545`, little-endian `EERF`) lives at
/// offset 28 and the next-node pointer at offset 24.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailPoolNode {
    pub next: Option<usize>,
    pub magic: u32,
}

/// The pool-node magic 1179796805 (`0x46524545`).
pub const RETAIL_POOL_MAGIC: u32 = 0x4652_4545;

/// `sub_555410`: initialise `count` 32-byte nodes.  Each gets the magic dword
/// and points to the previous node; the free-list head becomes the last node.
pub fn sub_555410_init_nodes(count: usize) -> Vec<RetailPoolNode> {
    let mut nodes = vec![
        RetailPoolNode {
            next: None,
            magic: 0,
        };
        count
    ];
    for (index, node) in nodes.iter_mut().enumerate() {
        node.magic = RETAIL_POOL_MAGIC;
        node.next = index.checked_sub(1);
    }
    nodes
}

/// `sub_555490`: pop the free-list head (clearing the node) or return `None`
/// when the list is empty.  The original also memsets and initialises the
/// critical section; those OS side effects are not modelled.
pub fn sub_555490_alloc(nodes: &mut [RetailPoolNode], head: &mut Option<usize>) -> Option<usize> {
    let index = (*head)?;
    *head = nodes[index].next;
    nodes[index].next = None;
    nodes[index].magic = 0;
    Some(index)
}

/// `sub_555510`: push `index` back onto the free-list head with the pool
/// magic, returning the previous head (the decompiled return value).
pub fn sub_555510_release(
    nodes: &mut [RetailPoolNode],
    head: &mut Option<usize>,
    index: usize,
) -> Option<usize> {
    let previous = *head;
    nodes[index].next = previous;
    nodes[index].magic = RETAIL_POOL_MAGIC;
    *head = Some(index);
    previous
}

/// `sub_557950`: true when the dword at `a1 + 76` is non-zero and the dword
/// at `*(a1 + 80) + 164` is non-zero.
pub const fn sub_557950_has_links(field76: u32, indirect164: u32) -> bool {
    field76 != 0 && indirect164 != 0
}

/// `sub_559300`: the UDP payload cap.  Zero `iMaxUdpDg` yields 1024; otherwise
/// the result is `max_udp - 2` clamped above at 1024.
pub fn sub_559300_udp_payload_limit(max_udp: u16) -> i32 {
    if max_udp == 0 {
        1024
    } else {
        (i32::from(max_udp) - 2).min(1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_f32(entry: &mut [u8], value: f32) {
        entry[8..12].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn sub_4f07e0_minimum_uses_stride_32_and_initial_65535() {
        let mut bytes = vec![0_u8; 96];
        put_f32(&mut bytes[0..32], 70_000.0);
        put_f32(&mut bytes[32..64], 12.5);
        put_f32(&mut bytes[64..96], 70_000.0);
        // Wrong offsets must not be considered.
        bytes[7] = 0x80;
        bytes[40 + 9] = 0x80;
        assert_eq!(
            sub_4f07e0_min_at_offset_8(&bytes).to_bits(),
            12.5_f32.to_bits()
        );
        let mut all_large = vec![0_u8; 64];
        put_f32(&mut all_large[0..32], 70_000.0);
        put_f32(&mut all_large[32..64], 80_000.0);
        assert_eq!(sub_4f07e0_min_at_offset_8(&all_large), 65535.0);

        // fcom + jbe stores the value when the comparison is unordered.
        let mut nan_then_small = vec![0_u8; 64];
        put_f32(&mut nan_then_small[0..32], f32::NAN);
        put_f32(&mut nan_then_small[32..64], 12.5);
        assert_eq!(sub_4f07e0_min_at_offset_8(&nan_then_small), 12.5);
        let mut small_then_nan = vec![0_u8; 64];
        put_f32(&mut small_then_nan[0..32], 12.5);
        put_f32(&mut small_then_nan[32..64], f32::NAN);
        assert!(sub_4f07e0_min_at_offset_8(&small_then_nan).is_nan());
    }

    #[test]
    fn sub_4fb960_gate_combines_deadline_and_pressed() {
        // pairfinal: dword_9E6D54 = 4066, dword_826518 = 0.
        assert!(sub_4fb960_is_due(true, 3, 4065, 4066, false));
        assert!(!sub_4fb960_is_due(true, 3, 4066, 4066, false));
        assert!(!sub_4fb960_is_due(true, 0, 0, 4066, false));
        assert!(!sub_4fb960_is_due(false, 3, 0, 4066, false));
        assert!(sub_4fb960_is_due(false, 0, 5000, 4066, true));
    }

    #[test]
    fn sub_4fc340_and_4fc5e0_message_layouts() {
        let message = sub_4fc340_slot_message(0x1234_5678);
        assert_eq!(message[0], 2);
        assert_eq!(&message[1..4], &[0, 0, 0]);
        assert_eq!(
            u32::from_le_bytes(message[4..8].try_into().unwrap()),
            0x1234_5678
        );

        assert_eq!(sub_4fc5e0_timer_message(true, 4066), None);
        let timer = sub_4fc5e0_timer_message(false, 4066).unwrap();
        assert_eq!(timer[0], 3);
        assert_eq!(u32::from_le_bytes(timer[4..8].try_into().unwrap()), 4066);
    }

    #[test]
    fn sub_504140_masks_four_probe_bits() {
        assert_eq!(sub_504140_slot_mask([false; 4]), 0);
        assert_eq!(sub_504140_slot_mask([true, false, true, true]), 13);
        assert_eq!(sub_504140_slot_mask([false, true, false, false]), 2);
        assert_eq!(sub_504140_slot_mask([true; 4]), 15);
    }

    #[test]
    fn sub_5047c0_clamps_32_to_512_then_shifts_20() {
        assert_eq!(sub_5047c0_clamped_shift(0), 32 << 20);
        assert_eq!(sub_5047c0_clamped_shift(31), 32 << 20);
        assert_eq!(sub_5047c0_clamped_shift(32), 33_554_432);
        assert_eq!(sub_5047c0_clamped_shift(100), 104_857_600);
        assert_eq!(sub_5047c0_clamped_shift(512), 536_870_912);
        assert_eq!(sub_5047c0_clamped_shift(9999), 536_870_912);
    }

    #[test]
    fn sub_504b90_rewrites_resource_name_and_suffix() {
        let (name, suffix) = sub_504b90_normalise_resource(b"dir/sub@12");
        assert_eq!(name, b"dir\\sub\0");
        assert_eq!(suffix, Some(12));

        let (name, suffix) = sub_504b90_normalise_resource(b"dir/sub");
        assert_eq!(name, b"dir\\sub\0");
        assert_eq!(suffix, None);

        let (_, suffix) = sub_504b90_normalise_resource(b"car@x");
        assert_eq!(suffix, None);

        assert_eq!(sub_504b90_normalise_resource(b""), (Vec::new(), None));

        let long = vec![b'x'; 60];
        let (name, suffix) = sub_504b90_normalise_resource(&long);
        assert_eq!(name.len(), 51);
        assert!(name.iter().all(|&byte| byte == b'x'));
        assert_eq!(suffix, None);
    }

    #[test]
    fn sub_505480_and_5054b0_flip_only_bit_7() {
        let mut flag = 0x7F_u8;
        sub_505480_set_flag(&mut flag);
        assert_eq!(flag, 0xFF);
        assert_eq!(flag & 0x7F, 0x7F);
        sub_5054b0_clear_flag(&mut flag);
        assert_eq!(flag, 0x7F);
        flag = 0x80;
        sub_5054b0_clear_flag(&mut flag);
        assert_eq!(flag, 0);
        flag = 0x7F;
        sub_5054b0_clear_flag(&mut flag);
        assert_eq!(flag, 0x7F);
    }

    #[test]
    fn sub_5054e0_applies_selectors_until_zero() {
        let selectors = [1_u32, 3, 0, 5];
        let mut flags = [0_u8; 8];
        assert_eq!(sub_5054e0_apply(&selectors, &mut flags, false), 2);
        assert_eq!(flags[1], 0x80);
        assert_eq!(flags[3], 0x80);
        assert_eq!(flags[5], 0);
        flags[1] = 0xFF;
        flags[3] = 0x9F;
        assert_eq!(sub_5054e0_apply(&selectors, &mut flags, true), 2);
        assert_eq!(flags[1], 0x7F);
        assert_eq!(flags[3], 0x1F);
    }

    #[test]
    fn sub_505f40_medium_timer_uses_384() {
        let timer = sub_505f40_set_limit(4066);
        assert_eq!(timer.limit, 4066);
        assert_eq!(timer.remaining, 4066);
        assert_eq!(timer.step, 10);
        assert!(!timer.active);
        assert_eq!(sub_505f40_set_limit(0).step, 1);
        assert_eq!(sub_505f40_set_limit(383).step, 1);
        assert_eq!(sub_505f40_set_limit(384).step, 1);
        assert_eq!(sub_505f40_set_limit(768).step, 2);
    }

    #[test]
    fn sub_506050_timer_advance_reports_finish() {
        assert_eq!(sub_506050_advance(false, 100, 10), None);
        assert_eq!(sub_506050_advance(true, 100, 10), Some((90, false)));
        assert_eq!(sub_506050_advance(true, 10, 10), Some((0, true)));
        assert_eq!(sub_506050_advance(true, 7, 10), Some((0, true)));
        assert_eq!(sub_506050_advance(true, 0, 10), Some((0, true)));
    }

    #[test]
    fn sub_508b90_picks_256_or_128_with_256() {
        assert_eq!(sub_508b90_split_and_scale(false, 0, 0), (128, 256));
        assert_eq!(sub_508b90_split_and_scale(true, 0, 0), (256, 256));
        assert_eq!(sub_508b90_split_and_scale(false, 1, 0x20_0000), (128, 256));
        assert_eq!(sub_508b90_split_and_scale(false, 1, 0x20_0001), (256, 256));
        assert_eq!(sub_508b90_split_and_scale(false, 0, 0x40_0000), (128, 256));
        assert_eq!(sub_508b90_split_and_scale(false, 0, 0x40_0001), (256, 256));
        assert_eq!(
            sub_508b90_split_and_scale(false, 0xF, 0x30_0000),
            (128, 256)
        );
    }

    #[test]
    fn sub_50bb40_fade_weights_match_pairfinal_timer() {
        let (w615, w616) = sub_50bb40_fade_weights(2.0, 0.25);
        assert_eq!(w615, -0.5);
        assert_eq!(w616, -1.5);
        let (w615, w616) = sub_50bb40_fade_weights(-1.0, 0.5);
        assert_eq!(w615, -0.5);
        assert_eq!(w616, -0.5);
        // pairfinal: dword_828F58=0x22E (558), dword_853B5C=0x22F (559),
        // and the counter timer fraction is 52453 / 65536.
        assert_ne!(558_u32, 559_u32);
        let timer = 52453.0_f32 / 65536.0_f32;
        let (w615, w616) = sub_50bb40_fade_weights(1.0, timer);
        assert!((w615 - (-timer)).abs() < 1e-6);
        assert!((w616 - (-(1.0 - timer))).abs() < 1e-6);
    }

    #[test]
    fn sub_511240_deadline_is_now_plus_640() {
        assert_eq!(sub_511240_deadline(4066), 4706);
        assert_eq!(sub_511240_deadline(0), 640);
        assert_eq!(sub_511240_deadline(-640), 0);
    }

    #[test]
    fn sub_513030_pause_gate_matches_pairfinal_fields() {
        // pairfinal: dword_7C4BE8=558, dword_7C4BEC=0, dword_7C4D40=0.
        assert!(sub_513030_allows(558, 0, 0, 0));
        assert!(sub_513030_allows(558, 1, 7, 0));
        assert!(!sub_513030_allows(0, 0, 0, 0));
        assert!(!sub_513030_allows(558, 2, 1, 0));
        assert!(sub_513030_allows(558, 2, 0, 0));
        assert!(!sub_513030_allows(558, 0, 0, 1));
    }

    #[test]
    fn sub_513580_wraps_five_states_once_per_iteration() {
        assert_eq!(sub_513580_wrap5(4, 2, || true), 0);
        assert_eq!(sub_513580_wrap5(0, -1, || true), 4);
        assert_eq!(sub_513580_wrap5(0, -6, || true), 4);
        assert_eq!(sub_513580_wrap5(0, 9, || true), 0);
        assert_eq!(sub_513580_wrap5(2, 0, || true), 2);
        let mut seen = Vec::new();
        let result = sub_513580_wrap5(4, 2, || {
            seen.push(());
            false
        });
        assert_eq!(result, 4);
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn sub_514810_rejects_space_at_either_edge() {
        assert!(sub_514810_is_tight(b"abc"));
        assert!(!sub_514810_is_tight(b" abc"));
        assert!(!sub_514810_is_tight(b"abc "));
        assert!(!sub_514810_is_tight(b" abc "));
        assert!(!sub_514810_is_tight(b""));
        assert!(sub_514810_is_tight(b"a b"));
    }

    #[test]
    fn sub_51c4b0_compares_tick_and_zero_flag() {
        // pairfinal: dword_6813B4=291, dword_853B28=0, dword_853B70=0.
        assert!(sub_51c4b0_should_run(291, 0, 0));
        assert!(sub_51c4b0_should_run(0, 0, 0));
        assert!(!sub_51c4b0_should_run(290, 291, 0));
        assert!(!sub_51c4b0_should_run(291, 0, 1));
    }

    #[test]
    fn sub_52a260_accepts_the_three_stream_magics() {
        for magic in [1_833_189_709_u32, 1_698_971_981, 1_799_635_277] {
            assert!(sub_52a260_is_stream_magic(magic));
        }
        assert_eq!(0x6D44_414D, 1_833_189_709);
        assert_eq!(0x6544_414D, 1_698_971_981);
        assert_eq!(0x6B44_414D, 1_799_635_277);
        assert!(!sub_52a260_is_stream_magic(0));
        assert!(!sub_52a260_is_stream_magic(0x6D44_414C));
    }

    #[test]
    fn sub_530120_scans_word_high_nibbles() {
        assert_eq!(sub_530120_classify_words(&[0xF000; 6], 2, 3), 0);
        let with_zero = [0xF000_u16, 0x0000, 0xF000, 0xF000, 0xF000, 0xF000];
        assert_eq!(sub_530120_classify_words(&with_zero, 2, 3), 1);
        let with_other = [0x0000_u16, 0x1000, 0xF000, 0xF000, 0xF000, 0xF000];
        assert_eq!(sub_530120_classify_words(&with_other, 2, 3), 2);
        // Only rows * cols words are examined.
        let limited = [0xF000_u16, 0x1000, 0xF000];
        assert_eq!(sub_530120_classify_words(&limited, 1, 1), 0);
    }

    #[test]
    fn sub_5301b0_scans_dword_high_bytes() {
        let all_ff = [0xFF00_0000_u32; 6];
        assert_eq!(sub_5301b0_classify_dwords(&all_ff, 2, 3), 0);
        let with_zero = [
            0xFF00_0000_u32,
            0,
            0xFF00_0000,
            0xFF00_0000,
            0xFF00_0000,
            0xFF00_0000,
        ];
        assert_eq!(sub_5301b0_classify_dwords(&with_zero, 2, 3), 1);
        let with_other = [0xFF00_0000_u32, 0x0100_0000, 0xFF00_0000];
        assert_eq!(sub_5301b0_classify_dwords(&with_other, 1, 3), 2);
    }

    #[test]
    fn sub_534470_clears_nine_by_ten_rows_from_start() {
        let mut grid = [7_u32; 90];
        assert_eq!(sub_534470_clear_rows(7, &mut grid), 20);
        assert_eq!(grid[69], 7);
        assert!(grid[70..].iter().all(|&cell| cell == 0));
        let mut grid = [9_u32; 90];
        assert_eq!(sub_534470_clear_rows(9, &mut grid), 0);
        assert!(grid.iter().all(|&cell| cell == 9));
        let mut grid = [9_u32; 90];
        assert_eq!(sub_534470_clear_rows(0, &mut grid), 90);
        assert!(grid.iter().all(|&cell| cell == 0));
    }

    #[test]
    fn sub_53a960_refreshes_at_1920_or_7680_ticks() {
        assert!(!sub_53a960_should_refresh(1919, 0, 0));
        assert!(sub_53a960_should_refresh(1920, 0, 0));
        assert!(sub_53a960_should_refresh(1920, 0, 1));
        assert!(!sub_53a960_should_refresh(7679, 0, 2));
        assert!(sub_53a960_should_refresh(7680, 0, 2));
        assert!(sub_53a960_should_refresh(-1, 0, 0));
        // pairfinal: now 4066, last 0, selector 0 -> 1920 <= 4066.
        assert!(sub_53a960_should_refresh(4066, 0, 0));
    }

    #[test]
    fn sub_53b040_progress_flags_use_field68_and_minus_8() {
        let flags = sub_53b040_progress_flags(3, 5, 13);
        assert_eq!(flags.count, 3);
        assert!(flags.nonempty);
        assert!(!flags.behind);
        let flags = sub_53b040_progress_flags(3, 5, 14);
        assert!(flags.behind);
        let flags = sub_53b040_progress_flags(3, 0, 100);
        assert!(!flags.nonempty);
        assert!(flags.behind);
        let flags = sub_53b040_progress_flags(0, 100, 100);
        assert!(!flags.nonempty);
        assert!(!flags.behind);
    }

    #[test]
    fn sub_53bd70_returns_first_matching_six_dword_record() {
        let records = [
            [1, 2, 3, 4, 5, 6],
            [7, 8, 9, 10, 11, 12],
            [13, 14, 15, 16, 17, 18],
        ];
        assert_eq!(
            sub_53bd70_find_matching(&records, |record| record[0] == 7),
            1
        );
        assert_eq!(
            sub_53bd70_find_matching(&records, |record| record[5] == 18),
            2
        );
        assert_eq!(sub_53bd70_find_matching(&records, |_| false), -1);
        assert_eq!(sub_53bd70_find_matching(&[], |_| true), -1);
    }

    #[test]
    fn sub_53d630_selects_base_and_stride_36() {
        assert_eq!(sub_53d630_record_address(0, 0), 0x008B_0070);
        assert_eq!(sub_53d630_record_address(0, 3), 0x008B_00DC);
        assert_eq!(sub_53d630_record_address(1, 2), 0x008B_07C0);
        assert_eq!(sub_53d630_record_address(1, 0), 0x008B_0778);
        assert_eq!(sub_53d630_record_address(0, -1), 0);
        assert_eq!(0x008B_0070, 0x008B_0068 + 8);
        assert_eq!(0x008B_07C0, 0x008B_0770 + 36 * 2 + 8);
    }

    #[test]
    fn sub_53d9c0_copies_at_most_fifty_records_of_36_bytes() {
        let src: Vec<u8> = (0..72).map(|value| value as u8).collect();
        let mut table0 = [0_u8; 50 * 36];
        let mut table1 = [0_u8; 50 * 36];
        assert_eq!(
            sub_53d9c0_copy_records(0, &src, &mut table0, &mut table1),
            72
        );
        assert_eq!(&table0[..36], &src[..36]);
        assert_eq!(&table0[36..72], &src[36..72]);
        assert!(table1.iter().all(|&byte| byte == 0));
        assert_eq!(
            sub_53d9c0_copy_records(1, &src, &mut table0, &mut table1),
            72
        );
        assert_eq!(table1[71], 71);
        assert_eq!(
            sub_53d9c0_copy_records(1, &[0_u8; 35], &mut table0, &mut table1),
            0
        );
        let huge = vec![1_u8; 2000];
        let mut table1 = [0_u8; 50 * 36];
        assert_eq!(
            sub_53d9c0_copy_records(1, &huge, &mut table0, &mut table1),
            1800
        );
    }

    #[test]
    fn sub_53e220_curve_matches_dump_constants() {
        assert_eq!(sub_53e220_scaled(60.0), 0);
        assert_eq!(sub_53e220_scaled(-60.0), 5898);
        assert_eq!(sub_53e220_scaled(0.0), 1474);
        assert_eq!(sub_53e220_scaled(300.0), 23592);
        assert_eq!(sub_53e220_scaled(420.0), 53084);
        assert_eq!(sub_53e220_scaled(-300.0), 53084);
        assert_eq!(sub_53e220_scaled(600.0), 65536);
        assert_eq!(sub_53e220_volume_curve(600.0), 1.0);
        assert_eq!(sub_53e220_volume_curve(60.0), 0.0);
        // 0.81 rounded through the f32 square is 0x3f4f5c28.
        assert_eq!(sub_53e220_volume_curve(420.0).to_bits(), 0x3F4F_5C28);
    }

    #[test]
    fn sub_53ff40_geometry_and_alpha_formula() {
        let parameters = sub_53ff40_glyph_parameters(0, 2, 3, 7, 255);
        assert_eq!(parameters, [2, 7, 330, 441, 1, 1, 0x00FF_FFFF]);
        assert_eq!(90 * 3 + 60, 330);
        assert_eq!(96 * 2 + 249, 441);
        let full = sub_53ff40_glyph_parameters(24, 0, 0, 0, 255);
        assert_eq!(full[6], -1);
        assert_eq!(24 * 255 / 24, 255);
        let half = sub_53ff40_glyph_parameters(12, 0, 0, 0, 255);
        assert_eq!(half[6], 0x7FFF_FFFF);
    }

    #[test]
    fn sub_54505a_ring_advances_by_12_and_wraps_at_limit() {
        let base = 0x008C_198Cu32;
        let limit = 0x009E_690Bu32;
        assert_eq!(sub_54505a_find_slot(base, |_| false), base);
        let busy = [base, base + 12];
        assert_eq!(
            sub_54505a_find_slot(base, |address| busy.contains(&address)),
            base + 24
        );
        assert_eq!(
            sub_54505a_find_slot(0x009E_6900, |address| address == 0x009E_6900),
            base
        );
        assert_eq!((base + 12) - base, 12);
        assert!(0x009E_6900_u32 + 12 > limit);
    }

    #[test]
    fn sub_545870_uses_low_nibble_and_pairfinal_table() {
        let mut table = [0_u32; 16];
        table[0] = 0x052E_0040;
        table[1] = 0x052E_0040;
        assert_eq!(0x0487_9204 & 0xF, 4);
        assert!(sub_545870_release_slot(&mut table, 0));
        assert_eq!(table[0], 0);
        assert!(sub_545870_release_slot(&mut table, 17));
        assert_eq!(table[1], 0);
        assert!(!sub_545870_release_slot(&mut table, 2));
        assert!(!sub_545870_release_slot(&mut table, 0));
        table[2] = 0x052E_0040;
        assert!(sub_545870_release_slot(&mut table, -14));
        assert_eq!(table[2], 0);
        assert_eq!((-14_i32 as u32 & 0xF) as usize, 2);
    }

    #[test]
    fn sub_547220_tangent_is_sin_over_cos_in_retail_turns() {
        assert_eq!(sub_547220_tan_turns(0.0).to_bits(), 0);
        let tangent = sub_547220_tan_turns(0.125);
        assert!((tangent - 1.0).abs() < 1e-5);
        let (sin, cos) = retail_sincos_turns(0.125);
        assert_eq!(
            sub_547220_tan_turns(0.125).to_bits(),
            retail_float_div(sin, cos).to_bits()
        );
        let (sin, cos) = retail_sincos_turns(0.5);
        assert_eq!(
            sub_547220_tan_turns(0.5).to_bits(),
            retail_float_div(sin, cos).to_bits()
        );
    }

    #[test]
    fn sub_548660_overlap_copies_backwards_only_when_needed() {
        let mut buffer = *b"ABCDEF";
        assert!(sub_548660_overlap_copy(&mut buffer, 0, 2, 4));
        assert_eq!(&buffer, b"ABABCD");
        let mut buffer = *b"ABCDEF";
        assert!(!sub_548660_overlap_copy(&mut buffer, 0, 4, 2));
        assert_eq!(&buffer, b"ABCDEF");
        assert!(!sub_548660_overlap_copy(&mut buffer, 2, 0, 2));
        assert_eq!(&buffer, b"ABCDEF");
        assert!(!sub_548660_overlap_copy(&mut buffer, 0, 0, 3));
        assert_eq!(&buffer, b"ABCDEF");
    }

    #[test]
    fn sub_5493c0_routes_table_byte_at_16n_plus_5() {
        assert_eq!(RETAIL_STREAM_UNSUPPORTED, -7);
        let mut table = vec![0_u8; 64];
        table[5] = 2;
        assert_eq!(
            sub_5493c0_route_from_table(&table, 0),
            RetailStreamRoute::Low
        );
        table[16 + 5] = 3;
        assert_eq!(
            sub_5493c0_route_from_table(&table, 1),
            RetailStreamRoute::Handler
        );
        table[32 + 5] = 4;
        assert_eq!(
            sub_5493c0_route_from_table(&table, 2),
            RetailStreamRoute::Unsupported
        );
        // First 8 bytes of pairfinal byte_9E6DC0: 22 56 10 02 00 02 00 00.
        let dump_row = [0x22_u8, 0x56, 0x10, 0x02, 0x00, 0x02, 0x00, 0x00];
        assert_eq!(
            sub_5493c0_route_from_table(&dump_row, 0),
            RetailStreamRoute::Low
        );
    }

    #[test]
    fn sub_549f70_selects_four_stream_opcodes() {
        assert_eq!(
            sub_549f70_opcode(1_816_413_011),
            Some(RetailStreamOpcode::Scd)
        );
        assert_eq!(
            sub_549f70_opcode(1_816_675_155),
            Some(RetailStreamOpcode::Sch)
        );
        assert_eq!(
            sub_549f70_opcode(1_816_478_547),
            Some(RetailStreamOpcode::Sce)
        );
        assert_eq!(
            sub_549f70_opcode(1_816_347_475),
            Some(RetailStreamOpcode::Scc)
        );
        assert_eq!(sub_549f70_opcode(0x6C44_4352), None);
        assert_eq!(sub_549f70_opcode(0), None);
    }

    #[test]
    fn sub_54a860_initialises_every_third_dword_and_links() {
        let mut sentinels = [123_u32; 768];
        let mut links = Vec::new();
        assert_eq!(
            sub_54a860_init(&mut sentinels, 3, |a, b| links.push((a, b))),
            0
        );
        assert_eq!(sentinels[0], u32::MAX);
        assert_eq!(sentinels[1], 123);
        assert_eq!(sentinels[3], u32::MAX);
        assert_eq!(sentinels[765], u32::MAX);
        assert_eq!(sentinels[766], 123);
        assert_eq!(links, vec![(1, 0), (2, 1), (3, 2)]);
        let filled = (0..768).step_by(3).count();
        assert_eq!(filled, 256);
    }

    #[test]
    fn sub_54d570_cache_lookup_and_insertion_matches_pairfinal_table() {
        // pairfinal dword_9E6CE0: [0x00459E10, 0, 0, 0, 0, 0, 0, 0].
        let mut cache = [0_u32; 8];
        cache[0] = 0x0045_9E10;
        assert_eq!(sub_54d570_slot(&mut cache, 0x0045_9E10), 0);
        assert_eq!(cache[0], 0x0045_9E10);
        assert_eq!(sub_54d570_slot(&mut cache, 0x1234), 4);
        assert_eq!(cache[1], 0x1234);
        assert_eq!(sub_54d570_slot(&mut cache, 0x1234), 4);
        let mut full = [0_u32; 8];
        for (index, value) in full.iter_mut().enumerate() {
            *value = 10 + index as u32;
        }
        assert_eq!(sub_54d570_slot(&mut full, 13), 12);
        assert_eq!(sub_54d570_slot(&mut full, 99), 32);
        assert_eq!(full, [10, 11, 12, 13, 14, 15, 16, 17]);
        let mut empty = [0_u32; 8];
        assert_eq!(sub_54d570_slot(&mut empty, 77), 0);
        assert_eq!(empty[0], 77);
    }

    #[test]
    fn sub_54f680_translations_add_dx_dy_pairwise() {
        let mut point = [10, 20, 30, 40];
        assert!(!sub_54f680_translate(&mut point, 0, 1, 7, -3));
        assert_eq!(point, [10, 20, 30, 40]);
        assert!(sub_54f680_translate(&mut point, 0, 0, 0, 0));
        assert_eq!(point, [10, 20, 30, 40]);
        assert!(sub_54f680_translate(&mut point, 0, 0, 7, -3));
        assert_eq!(point, [17, 17, 37, 37]);
    }

    #[test]
    fn sub_5509f0_palette_is_argb_from_three_bytes() {
        let mut source = [[0_u8; 4]; 256];
        source[0] = [0x12, 0x34, 0x56, 0x78];
        source[1] = [0x00, 0x00, 0x00, 0xFF];
        source[255] = [0xFF, 0xFF, 0xFF, 0x00];
        let palette = sub_5509f0_decode_palette(&source);
        assert_eq!(palette[0], 0xFF12_3456);
        assert_eq!(palette[1], 0xFF00_0000);
        assert_eq!(palette[255], 0xFFFF_FFFF);
        assert_eq!(palette[2], 0xFF00_0000);
        assert_eq!((palette[0] >> 24) & 0xFF, 0xFF);
    }

    #[test]
    fn sub_551bd0_merges_non_zero_nibbles_into_destination() {
        let source = [0xA5_u8, 0x0F];
        let mut destination = [0xF0_u8, 0x3C];
        sub_551bd0_merge_nibbles(&source, &mut destination, 4);
        assert_eq!(destination, [0xA5, 0x3F]);
        let mut destination = [0x00_u8, 0x00];
        sub_551bd0_merge_nibbles(&[0xFF], &mut destination, 2);
        assert_eq!(destination, [0xFF, 0x00]);
        let mut destination = [0xAB_u8];
        sub_551bd0_merge_nibbles(&[0x00], &mut destination, 2);
        assert_eq!(destination, [0xAB]);
        let mut destination = [0xAB_u8];
        sub_551bd0_merge_nibbles(&[0x10], &mut destination, 1);
        assert_eq!(destination, [0xAB]);
    }

    #[test]
    fn sub_551ff0_two_level_dispatch_and_fallback() {
        let mut low = [0_u8; 256];
        low[5] = 2;
        let mut high = [0_u8; 32];
        high[0x12] = 3;
        let handlers = [None, None, Some(0x1234), Some(0x5678)];
        assert_eq!(
            sub_551ff0_route(5, &low, &high, &handlers),
            RetailKeyAction::Invoked(Some(0x1234))
        );
        assert_eq!(
            sub_551ff0_route(0x1234, &low, &high, &handlers),
            RetailKeyAction::Invoked(Some(0x5678))
        );
        assert_eq!(
            sub_551ff0_route(7, &low, &high, &handlers),
            RetailKeyAction::Fallback(7)
        );
        assert_eq!(
            sub_551ff0_route(0x200, &low, &high, &handlers),
            RetailKeyAction::Fallback(0x200)
        );
        assert_eq!(low[5], 2);
        assert_eq!(high[0x12], 3);
        assert_eq!((0x1234_u16 >> 8), 0x12);
    }

    #[test]
    fn sub_552aa0_rect_fields_at_52_through_55() {
        let rect = sub_552aa0_rect(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect, [10.0, 110.0, 20.0, 70.0]);
        assert_eq!(sub_552aa0_rect(0.0, 0.0, 0.0, 0.0), [0.0; 4]);
        assert_eq!(
            sub_552aa0_rect(-1.5, 2.5, 3.5, -0.25),
            [-1.5, 2.0, 2.5, 2.25]
        );
    }

    #[test]
    fn sub_552bd0_sequence_defaults_to_400() {
        let sequence = sub_552bd0_sequence(0);
        assert_eq!(sequence.len(), 400);
        assert_eq!(sequence[0], 0);
        assert_eq!(sequence[399], 399);
        assert_eq!(sequence.iter().sum::<u32>(), 79_800);
        assert_eq!(sub_552bd0_sequence(3), vec![0, 1, 2]);
        assert!(sub_552bd0_sequence(1).len() == 1);
    }

    #[test]
    fn sub_553240_binary_search_matches_decompiled_halving() {
        let keys = [10_u16, 20, 30, 40, 50];
        assert_eq!(sub_553240_binary_search(&keys, 30, 5), Some(2));
        assert_eq!(sub_553240_binary_search(&keys, 50, 5), Some(4));
        assert_eq!(sub_553240_binary_search(&keys, 10, 5), Some(0));
        assert_eq!(sub_553240_binary_search(&keys, 40, 5), Some(3));
        assert_eq!(sub_553240_binary_search(&keys, 60, 5), None);
        assert_eq!(sub_553240_binary_search(&keys, 5, 5), None);
        assert_eq!(sub_553240_binary_search(&keys, 30, 0), None);
    }

    #[test]
    fn sub_5532e0_direct_key_32_or_binary_search() {
        let mut records = vec![0_u16; 4 * 11];
        records[0] = 32;
        records[11] = 33;
        records[22] = 34;
        records[33] = 35;
        assert_eq!(sub_5532e0_lookup(32, &records, 4), Some(0));
        assert_eq!(sub_5532e0_lookup(33, &records, 4), Some(11));
        assert_eq!(sub_5532e0_lookup(34, &records, 4), Some(22));
        assert_eq!(sub_5532e0_lookup(35, &records, 4), Some(33));
        assert_eq!(sub_5532e0_lookup(99, &records, 4), None);
        assert_eq!(sub_5532e0_lookup(31, &records, 4), None);
        let slot = (34usize - 32) * 11;
        assert_eq!(slot, 22);
    }

    #[test]
    fn sub_5553a0_follows_relative_offsets_to_termination_tags() {
        for tag in [34_u8, 36, 35, 41, 42, 44, 45, 46] {
            assert_eq!(sub_5553a0_walk(&[tag, 0, 0, 0]), Some(0));
        }
        assert_eq!(sub_5553a0_walk(&[1, 0, 0, 0]), None);
        let mut blob = vec![0_u8; 20];
        blob[0] = 1;
        blob[1] = 0x10; // dword 0x1001 >> 8 = 16.
        blob[16] = 34;
        assert_eq!(sub_5553a0_walk(&blob), Some(16));
        let mut blob = vec![0_u8; 20];
        blob[0] = 1;
        blob[1] = 0xF0; // negative delta: sign-extended 24-bit value.
        blob[2] = 0xFF;
        blob[3] = 0xFF;
        assert_eq!(sub_5553a0_walk(&blob), None);
    }

    #[test]
    fn sub_555410_init_nodes_uses_magic_and_backward_links() {
        let nodes = sub_555410_init_nodes(3);
        assert_eq!(nodes.len(), 3);
        assert_eq!(RETAIL_POOL_MAGIC, 1_179_796_805);
        assert_eq!(RETAIL_POOL_MAGIC, 0x4652_4545);
        for node in &nodes {
            assert_eq!(node.magic, 1_179_796_805);
        }
        assert_eq!(nodes[0].next, None);
        assert_eq!(nodes[1].next, Some(0));
        assert_eq!(nodes[2].next, Some(1));
    }

    #[test]
    fn sub_555490_alloc_and_555510_release_round_trip() {
        let mut nodes = sub_555410_init_nodes(3);
        let mut head = Some(2);
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), Some(2));
        assert_eq!(nodes[2].magic, 0);
        assert_eq!(head, Some(1));
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), Some(1));
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), Some(0));
        assert_eq!(head, None);
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), None);
        let previous = sub_555510_release(&mut nodes, &mut head, 2);
        assert_eq!(previous, None);
        assert_eq!(head, Some(2));
        assert_eq!(nodes[2].magic, RETAIL_POOL_MAGIC);
        let previous = sub_555510_release(&mut nodes, &mut head, 1);
        assert_eq!(previous, Some(2));
        assert_eq!(nodes[1].next, Some(2));
        assert_eq!(head, Some(1));
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), Some(1));
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), Some(2));
        assert_eq!(sub_555490_alloc(&mut nodes, &mut head), None);
        assert_eq!(head, None);
    }

    #[test]
    fn sub_557950_requires_both_nonzero_links() {
        assert!(sub_557950_has_links(1, 1));
        assert!(!sub_557950_has_links(0, 1));
        assert!(!sub_557950_has_links(1, 0));
        assert!(!sub_557950_has_links(0, 0));
        assert!(sub_557950_has_links(0xFFFF_FFFF, 0x8000_0000));
    }

    #[test]
    fn sub_559300_udp_payload_limit_caps_at_1024() {
        assert_eq!(sub_559300_udp_payload_limit(0), 1024);
        assert_eq!(sub_559300_udp_payload_limit(512), 510);
        assert_eq!(sub_559300_udp_payload_limit(1025), 1023);
        assert_eq!(sub_559300_udp_payload_limit(1026), 1024);
        assert_eq!(sub_559300_udp_payload_limit(1500), 1024);
        assert_eq!(0x101, 257);
    }
}
