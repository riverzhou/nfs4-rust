//! Retail 4.50 function alignment batch 246.
//!
//! Scope: untouched, non-library, non-thunk, `decompiled_ok` rows of
//! `docs/data/function_inventory.json` inside EA `0x005347D0..0x0054F4E0`.
//! Every helper cites the Hex-Rays body in `re/decompiled/all/`; the tests
//! assert the integer/bit/address constants taken from those bodies.  Action
//! that ends in Win32, audio or movie dispatch that this batch does not model
//! is reported `partial` in `build/recon/ledger_snippets/p2-r87.md`.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x005347D0: bounded string scan with -1 sentinel
// ---------------------------------------------------------------------------

/// `sub_5347D0` @ `0x005347D0`: returns -1 for a null key, otherwise scans
/// `i = 0 .. (i16)dword_8ADA80` and returns the first exact match.
pub fn sub_5347d0_find(table: &[&str], needle: Option<&str>) -> i32 {
    let Some(needle) = needle else {
        return -1;
    };
    for (i, entry) in table.iter().enumerate() {
        if *entry == needle {
            return i as i32;
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x00534AD0: first-byte mode, 16-byte allocation size and packed fields
// ---------------------------------------------------------------------------

/// `sub_534AD0`: `v12 = (first_byte == 126)`, ignored when the byte is 120.
pub fn sub_534ad0_mode(first_byte: u8) -> bool {
    first_byte == 126
}

/// `sub_534AD0`: `sub_545990(a3, 4 * a4 * a4 + 20)` dwords requested.
pub fn sub_534ad0_alloc_dwords(side: u32) -> u32 {
    4 * side * side + 20
}

/// `sub_534AD0`: `*(int*)(v10 + 2) >> 16` and `v10[1] >> 16` header words.
pub fn sub_534ad0_packed_header(bytes: &[u8; 16]) -> (i32, i32) {
    let a = i32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
    let b = i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    (a >> 16, b >> 16)
}

// ---------------------------------------------------------------------------
// 0x00537950: four border strips from a rectangle
// ---------------------------------------------------------------------------

/// `sub_537950`: four `sub_5374F0(x1, y1, x2, y2)` calls forming a 1-pixel
/// border around `(a1, a2) .. (a1 + a4, a2 + a3)`.
pub fn sub_537950_rects(a1: i32, a2: i32, a3: i32, a4: i32) -> [[i32; 4]; 4] {
    let right = a4 + a1 + 1;
    let bottom = a3 + a2 + 1;
    [
        [a1 - 1, a2 - 1, bottom, a1],
        [a4 + a1, a2 - 1, bottom, right],
        [a1 - 1, a2 - 1, a2, right],
        [a1 - 1, a3 + a2, bottom, right],
    ]
}

// ---------------------------------------------------------------------------
// 0x00537B20: four colour pairs when the overlay flag is clear
// ---------------------------------------------------------------------------

/// `sub_537B20` colour constants as unsigned ARGB.
pub const SUB_537B20_TINT: u32 = 0xFF72_7EB3;
pub const SUB_537B20_OPAQUE: u32 = 0xFF00_0000;

/// `sub_537B20`: `dword_729284 == 0` takes the four-call branch.
pub fn sub_537b20_strips(enabled: bool) -> Option<[[u32; 2]; 4]> {
    if !enabled {
        return None;
    }
    Some([
        [SUB_537B20_TINT, SUB_537B20_OPAQUE],
        [SUB_537B20_TINT, SUB_537B20_OPAQUE],
        [SUB_537B20_TINT, SUB_537B20_TINT],
        [SUB_537B20_OPAQUE, SUB_537B20_OPAQUE],
    ])
}

// ---------------------------------------------------------------------------
// 0x00538170: catch-up loop bound and pending-message mask
// ---------------------------------------------------------------------------

/// `sub_538170`: the loop continues while `dword_8AA5BC + 2 > dword_9E6D54`.
pub fn sub_538170_lag_exceeds(published: i32, now: i32) -> bool {
    published + 2 > now
}

/// `sub_538170`: `(dword_7274F4 & 0x7FFFFFFF) != 0` triggers message 46.
pub fn sub_538170_has_pending(mask: i32) -> bool {
    (mask & 0x7FFF_FFFF) != 0
}

// ---------------------------------------------------------------------------
// 0x005382E0: 9 x 10 cell name/index table
// ---------------------------------------------------------------------------

/// `sub_5382E0`: first coordinate array index, `20 * v4 + 2 * i`.
pub fn sub_5382e0_coord_index(row: usize, col: usize) -> usize {
    20 * row + 2 * col
}

/// `sub_5382E0`: second coordinate array index, `10 * v4 + i`.
pub fn sub_5382e0_entry_index(row: usize, col: usize) -> usize {
    10 * row + col
}

/// `sub_5382E0`: `sprintf(v3, "c%02d%d", v4, i)`.
pub fn sub_5382e0_cell_name(row: usize, col: usize) -> String {
    format!("c{row:02}{col}")
}

/// `sub_5382E0`: `*(int*)((char*)v7 + 6) >> 16` / `v7[2] >> 16`.
pub fn sub_5382e0_field(value: i32) -> i32 {
    value >> 16
}

// ---------------------------------------------------------------------------
// 0x005388D0: 150-entry reset layout
// ---------------------------------------------------------------------------

/// `sub_5388D0`: `dword_8ACED2[5*i]` high word offset = `20*i + 2`.
pub fn sub_5388d0_hiword_offset(i: usize) -> usize {
    20 * i + 2
}

/// `sub_5388D0`: every `HIWORD(dword_8ACED2[5*i])` is set to -1.
pub fn sub_5388d0_mark_words() -> Vec<u16> {
    vec![0xFFFF; 150]
}

/// `sub_5388D0`: `byte_8ACED8[20*j] = 0` for j in 0..150.
pub fn sub_5388d0_clear_bytes() -> Vec<u8> {
    vec![0; 150]
}

// ---------------------------------------------------------------------------
// 0x00539E60: height = trunc(13 * (a5 / 2) / 16)
// ---------------------------------------------------------------------------

/// `sub_539E60`: `v16 = (13 * (a5 / 2) - sign_correction) >> 4`.
pub fn sub_539e60_height(a5: i32) -> i32 {
    (13 * (a5 / 2)) / 16
}

/// `sub_539E60`: width/height arguments are converted to `f32` before the
/// projection call.
pub fn sub_539e60_sizes(a5: i32) -> (f32, f32) {
    (a5 as f32 / 2.0, sub_539e60_height(a5) as f32)
}

// ---------------------------------------------------------------------------
// 0x0053A9F0: four menu slot predicates
// ---------------------------------------------------------------------------

/// `sub_53A9F0`: when menu index is 1 the first slot uses `a1 = nullptr` and
/// both flags are 0, otherwise the flags are 1.
pub fn sub_53a9f0_first_flags(menu_index: i32) -> (i32, i32) {
    if menu_index == 1 {
        (0, 0)
    } else {
        (1, 1)
    }
}

/// `sub_53A9F0`: `dword_8AF1A8[72 * idx] != 0`.
pub fn sub_53a9f0_row_flag(flags: &[u8], index: i32) -> bool {
    let at = 72usize.wrapping_mul(index as usize);
    flags.get(at).copied().unwrap_or(0) != 0
}

/// `sub_53A9F0`: third slot needs index 0, `word_82650C != 0` and
/// `dword_7C4BEC == 4`.
pub fn sub_53a9f0_third_enabled(menu_index: i32, word_82650c: u16, dword_7c4bec: i32) -> bool {
    menu_index == 0 && word_82650c != 0 && dword_7c4bec == 4
}

/// `sub_53A9F0`: fourth slot requires `dword_82651C == 2`; menu 0 additionally
/// disables it when `sub_4E5530(...) > 40`.
pub fn sub_53a9f0_fourth_enabled(
    menu_index: i32,
    dword_82651c: i32,
    row_flag: bool,
    clock: i32,
) -> bool {
    if dword_82651c != 2 {
        return false;
    }
    if menu_index == 1 {
        row_flag
    } else {
        row_flag && clock <= 40
    }
}

// ---------------------------------------------------------------------------
// 0x0053ABF0: game mode select and slot clear
// ---------------------------------------------------------------------------

/// `sub_53ABF0`: `v2 = (dword_8AF08C == 1) ? 2 : 1`.
pub fn sub_53abf0_mode(menu_index: i32) -> u32 {
    if menu_index == 1 {
        2
    } else {
        1
    }
}

/// `sub_53ABF0`: `if (dword_82651C != 2) dword_8AF55C[dword_8AF558] = -1`.
pub fn sub_53abf0_clears_slot(dword_82651c: i32) -> bool {
    dword_82651c != 2
}

// ---------------------------------------------------------------------------
// 0x0053B0C0: menu row colours, base stride and score commit
// ---------------------------------------------------------------------------

/// `sub_53B0C0`: colour selection order is disabled (-1), selected
/// (-16712998), default (-16733794).
pub fn sub_53b0c0_row_color(disabled: bool, selected: bool) -> u32 {
    if disabled {
        0xFFFF_FFFF
    } else if selected {
        0xFF00_FADA
    } else {
        0xFF00_A99E
    }
}

/// `sub_53B0C0`: menu state offset `288 * *dword_8AF08C`.
pub fn sub_53b0c0_menu_base(menu_index: usize) -> usize {
    288 * menu_index
}

/// `sub_53B0C0`: `if (v7[68] >= 0) { if (sub_4E5530(v7) < v7[68]) v7[68] = sub_4E5530(v7); }
/// else v7[68] = 0;`
pub fn sub_53b0c0_commit_delta(previous: i32, measured: i32) -> i32 {
    if previous < 0 {
        0
    } else if measured < previous {
        measured
    } else {
        previous
    }
}

/// `sub_53B0C0`: `v4 = v7[3] != 0 ? 2 : 3` before the final enable call.
pub fn sub_53b0c0_submode(has_entry3: bool) -> i32 {
    if has_entry3 {
        2
    } else {
        3
    }
}

// ---------------------------------------------------------------------------
// 0x0053C490: optional 120-second remove dialog
// ---------------------------------------------------------------------------

/// `sub_53C490`: only `a1 == 0 && a2 != 0` enters `sub_547C8C(a3, 120)`.
pub fn sub_53c490_timeout(a1: i32, a2: i32) -> Option<i32> {
    if a1 == 0 && a2 != 0 {
        Some(120)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x0053DB90: player 1 / player 2 selector
// ---------------------------------------------------------------------------

/// `sub_53DB90`: `a1 == 0` selects player 1, `a1 == 1` selects player 2.
pub fn sub_53db90_slot(a1: i32) -> Option<u8> {
    match a1 {
        0 => Some(0),
        1 => Some(1),
        _ => None,
    }
}

/// `sub_53DB90`: the two menu state blocks are 0x708 bytes apart
/// (`&unk_8B0770 - &unk_8B0068`).
pub const SUB_53DB90_STATE_DELTA: u32 = 0x708;

// ---------------------------------------------------------------------------
// 0x0053DE60: movie selection table strides and retry rate
// ---------------------------------------------------------------------------

/// `sub_53DE60`: word index `72 * j + 18 * i` (j in 0..4).
pub fn sub_53de60_word_index(j: usize, i: usize) -> usize {
    72 * j + 18 * i
}

/// `sub_53DE60`: dword index `36 * j + 9 * i` (j in 0..4).
pub fn sub_53de60_dword_index(j: usize, i: usize) -> usize {
    36 * j + 9 * i
}

/// `sub_53DE60`: `(dword_8B0FA4 == 0) * 2 * (i16)v8 * (dword_5C37DE >> 16)`.
pub fn sub_53de60_rate(previous: i32, level: i16, dword_5c37de: i32) -> i32 {
    if previous == 0 {
        2 * i32::from(level) * (dword_5c37de >> 16)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0053E370: 3x3 cell tiling index and pixel origin
// ---------------------------------------------------------------------------

/// `sub_53E370`: encoded tile index `36*a2 + 12*i + 3*a1 + j`.
pub fn sub_53e370_tile_index(a1: usize, a2: usize, i: usize, j: usize) -> usize {
    36 * a2 + 12 * i + 3 * a1 + j
}

/// `sub_53E370`: per-axis tile count, `3 * a3` and `3 * a4`.
pub fn sub_53e370_extent(a3: usize, a4: usize) -> (usize, usize) {
    (3 * a3, 3 * a4)
}

/// `sub_53E370`: `sub_53E290(..., 32 * j, 30 * i)`.
pub fn sub_53e370_texel_origin(i: usize, j: usize) -> (i32, i32) {
    ((32 * j) as i32, (30 * i) as i32)
}

// ---------------------------------------------------------------------------
// 0x0053E520: direct-size test, half-shift and tile index
// ---------------------------------------------------------------------------

/// `sub_53E520`: direct branch when `x == 96*a3 && y == 90*a5`.
pub fn sub_53e520_direct(x: i32, y: i32, a3: i32, a5: i32) -> bool {
    x == 96 * a3 && y == 90 * a5
}

/// `sub_53E520`: `((int)v8 - HIDWORD(v8)) >> 1` equals truncating `v8 / 2`.
pub fn sub_53e520_half(v8: i32) -> i32 {
    v8 / 2
}

/// `sub_53E520`: encoded index `12*i + 36*a4 + j + 3*a2`.
pub fn sub_53e520_tile_index(a2: usize, a4: usize, i: usize, j: usize) -> usize {
    12 * i + 36 * a4 + j + 3 * a2
}

// ---------------------------------------------------------------------------
// 0x00540AC0 / 0x00540C10 / 0x00540E30 / 0x00540FC0: movie menu plans
// ---------------------------------------------------------------------------

/// `sub_540AC0`: allocation sizes `112, 5, 5, 260, 260` dwords.
pub const SUB_540AC0_ALLOC_DWORDS: [usize; 5] = [112, 5, 5, 260, 260];

/// `sub_540AC0`: `sub_53DE60(1)`, `sub_53F490(v8, 6, 0)`.
pub fn sub_540ac0_plan() -> (i32, i32) {
    (1, 6)
}

/// `sub_540C10`: each of the four clips gets a `T<track>_<clip>.mad` name.
pub fn sub_540c10_movie_name(track: i32, clip: usize) -> Option<String> {
    if clip < 4 {
        Some(format!("T{track}_{clip:02}.mad"))
    } else {
        None
    }
}

/// `sub_540C10`: `dword_8B0F8C = 4` and `sub_53F490(v9, 6, 0)`.
pub fn sub_540c10_plan() -> (i32, i32) {
    (4, 6)
}

/// `sub_540E30`: `if (a1 != 0) sub_52AD90()`, then menu 7 is enabled.
pub fn sub_540e30_plan(a1: i32) -> (bool, i32) {
    (a1 != 0, 7)
}

/// `sub_540FC0`: menu 5 is enabled and `a1` is returned unchanged.
pub fn sub_540fc0_plan(a1: i32) -> (i32, i32) {
    (5, a1)
}

// ---------------------------------------------------------------------------
// 0x00541110 / 0x005413D0: keyboard menu 9 with a non-zero field
// ---------------------------------------------------------------------------

/// `sub_541110` and `sub_5413D0`: `a2 == 9 && *(int*)(a1 + 92) != 0`.
pub fn sub_541110_applies(a2: i32, field_92: i32) -> bool {
    a2 == 9 && field_92 != 0
}

/// `sub_541110`: `sub_53F490(v10, 5, 0)`.
pub fn sub_541110_menu() -> i32 {
    5
}

/// `sub_5413D0`: `sub_53F490(v10, 1, 0)`.
pub fn sub_5413d0_menu() -> i32 {
    1
}

// ---------------------------------------------------------------------------
// 0x00541800: helper pair invocation and pass-through return
// ---------------------------------------------------------------------------

/// `sub_541800`: calls `sub_5400A0(1, 1)` and `sub_53FBD0(1)`, returns a1.
pub fn sub_541800_passthrough(a1: i32) -> i32 {
    a1
}

/// `sub_541800`: the two constant argument pairs.
pub fn sub_541800_arguments() -> ((i32, i32), i32) {
    ((1, 1), 1)
}

// ---------------------------------------------------------------------------
// 0x00544ED0: display-mode flags -> mode 0 / 1 / 2
// ---------------------------------------------------------------------------

/// `sub_544ED0`: default mode is 2; query success maps `0x2000 & 0x4000`
/// to 1 and `0x100 & 0x200` to 0.
pub fn sub_544ed0_mode(flags: i32) -> i32 {
    if flags & 0x3000 == 0x3000 {
        1
    } else if flags & 0x0300 == 0x0300 {
        0
    } else {
        2
    }
}

/// `sub_544ED0`: the display-mode query only runs when `a6 == 0`.
pub fn sub_544ed0_queries(a6: i32) -> bool {
    a6 == 0
}

// ---------------------------------------------------------------------------
// 0x00545020: release stale slot when the current id matches
// ---------------------------------------------------------------------------

/// `sub_545020`: release only when `current == expected && handle != 0`.
pub fn sub_545020_should_release(current: i32, expected: i32, handle: u32) -> bool {
    current == expected && handle != 0
}

// ---------------------------------------------------------------------------
// 0x00548640: zero the thread slot around the call, then restore it
// ---------------------------------------------------------------------------

/// `sub_548640`: saves `dword_5C39B0`, stores 0, calls `sub_548540`, restores.
pub fn sub_548640_with_locked_slot<R>(slot: &mut i32, call: impl FnOnce(&mut i32) -> R) -> R {
    let saved = *slot;
    *slot = 0;
    let result = call(slot);
    *slot = saved;
    result
}

// ---------------------------------------------------------------------------
// 0x005499C0: handle gate and per-entry byte store
// ---------------------------------------------------------------------------

/// `sub_5499C0`: `byte_9EF370 == 0 -> -10`, `sub_549CC4(a1) == 0 -> -8`,
/// otherwise stores `a2` at handle + 68.
pub fn sub_5499c0_set_flag(ready: bool, handle_found: bool, value: u8) -> Result<u8, i32> {
    if !ready {
        return Err(-10);
    }
    if !handle_found {
        return Err(-8);
    }
    Ok(value)
}

// ---------------------------------------------------------------------------
// 0x00549A40: initial cursor and default field
// ---------------------------------------------------------------------------

/// `sub_549A40`: `if ((_BYTE)dword_9EF372 == 0) LOBYTE(dword_9EF372) = 16`.
pub fn sub_549a40_default_field(current: u8) -> u8 {
    if current == 0 {
        16
    } else {
        current
    }
}

/// `sub_549A40`: `byte_9EF371 = 127` after the field defaults.
pub const SUB_549A40_CURSOR: u8 = 127;

// ---------------------------------------------------------------------------
// 0x0054A560: descriptor zeroing and millisecond conversion
// ---------------------------------------------------------------------------

/// `sub_54A560`: `1000 * (int)v6 / (u32)*(u16*)(...+28)` when the divisor
/// is non-zero and the descriptor byte at +22 is set.
pub fn sub_54a560_total_ms(low32: i32, divisor: u16) -> Option<u32> {
    if divisor == 0 {
        return None;
    }
    Some(((1000u64 * u64::from(low32 as u32)) / u64::from(divisor)) as u32)
}

/// `sub_54A560`: error codes before touching the descriptor.
pub fn sub_54a560_gate(ready: bool, handle_found: bool) -> Result<(), i32> {
    if !ready {
        return Err(-10);
    }
    if !handle_found {
        return Err(-8);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 0x0054A650: fallback from negative query result to packed high byte
// ---------------------------------------------------------------------------

/// `sub_54A650`: `if (v4 < 0) return *(int*)(v3 + 65) >> 24; else return v4`.
pub fn sub_54a650_result(v4: i32, packed: i32) -> i32 {
    if v4 < 0 {
        packed >> 24
    } else {
        v4
    }
}

// ---------------------------------------------------------------------------
// 0x0054A8B8: 32 x 100-byte record sweep and owner filter
// ---------------------------------------------------------------------------

/// `sub_54A8B8`: record width is 25 dwords = 100 bytes, and the table spans
/// `0x9F0038 - 0x9EF3B8 = 0xC80` bytes = 32 records.
pub const SUB_54A8B8_RECORD_BYTES: usize = 100;
pub const SUB_54A8B8_RECORD_COUNT: usize = 32;

/// `sub_54A8B8`: `a1 == -1` sweeps every slot recursively.
pub fn sub_54a8b8_is_sweep(a1: i32) -> bool {
    a1 == -1
}

/// `sub_54A8B8`: owner byte `*(int*)((char*)v5 + 7) >> 24`.
pub fn sub_54a8b8_owner(field_plus7: i32) -> i32 {
    field_plus7 >> 24
}

/// `sub_54A8B8`: clearing a slot zeroes `dword_9F0038[3*a1]` and
/// `byte_9F0040[12*a1]`.
pub fn sub_54a8b8_clear_target(a1: usize) -> (usize, usize) {
    (3 * a1, 12 * a1)
}

// ---------------------------------------------------------------------------
// 0x0054B010: group tag at record byte 55 and 32-slot scan predicate
// ---------------------------------------------------------------------------

/// `sub_54B010`: tag byte is record offset 55 (`byte_9EF3EF - dword_9EF3B8`).
pub const SUB_54B010_TAG_OFFSET: usize = 55;

/// `sub_54B010`: loop matches records with `record[55] == tag`,
/// `record[12] == 1` and a non-negative first dword.
pub fn sub_54b010_group_match(record: &[u8; 100], tag: u8) -> bool {
    let first = i32::from_le_bytes([record[0], record[1], record[2], record[3]]);
    record[SUB_54B010_TAG_OFFSET] == tag && record[12] == 1 && first >= 0
}

// ---------------------------------------------------------------------------
// 0x0054B2EC: three guard terms before sub_564154
// ---------------------------------------------------------------------------

/// `sub_54B2EC`: returns -8 when lookup < 0, slot < 0, or limit <= slot.
pub fn sub_54b2ec_valid(lookup: i32, slot: i32, limit: u16) -> bool {
    lookup >= 0 && slot >= 0 && i32::from(limit) > slot
}

// ---------------------------------------------------------------------------
// 0x0054B5F0: 4-dword row field assignment
// ---------------------------------------------------------------------------

/// `sub_54B5F0`: base is `&dword_9F0338[4*a1]`.
pub fn sub_54b5f0_row_base(a1: usize) -> usize {
    4 * a1
}

/// `sub_54B5F0`: writes field 0 = a3, field 2 = a2, field 3 = a4
/// (field 1 is left untouched).
pub fn sub_54b5f0_fields(a2: i32, a3: i32, a4: i32) -> [Option<i32>; 4] {
    [Some(a3), None, Some(a2), Some(a4)]
}

// ---------------------------------------------------------------------------
// 0x0054C4A0: only append the default extension when the last delimiter
// does not introduce a dot
// ---------------------------------------------------------------------------

/// `sub_54C4A0`: scans backwards for `.`, `:`, `/` or `\`; the extension is
/// appended only if the first hit is not a dot.
pub fn sub_54c4a0_has_extension(path: &[u8]) -> bool {
    for &byte in path.iter().rev() {
        match byte {
            b'.' => return true,
            b':' | b'/' | b'\\' => return false,
            _ => {}
        }
    }
    false
}

/// `sub_54C4A0`: the stack copy is `_DWORD v13[132]` = 528 bytes.
pub const SUB_54C4A0_BUFFER_BYTES: usize = 528;

// ---------------------------------------------------------------------------
// 0x0054CA40: 0x38-byte state record copy
// ---------------------------------------------------------------------------

/// `sub_54CA40`: `qmemcpy(&dword_5C4470, v2, 0x38)`.
pub const SUB_54CA40_RECORD_BYTES: usize = 0x38;

/// `sub_54CA40`: copies the selected 56-byte state record.
pub fn sub_54ca40_copy_record(dst: &mut [u8; 0x38], src: &[u8; 0x38]) {
    *dst = *src;
}

// ---------------------------------------------------------------------------
// 0x0054DDC0: circular input-queue index and word unpacking
// ---------------------------------------------------------------------------

/// `sub_54DDC0`: next ring slot is `(index + 1) % capacity`.
pub fn sub_54ddc0_next_index(index: usize, capacity: usize) -> usize {
    if capacity == 0 {
        0
    } else {
        (index + 1) % capacity
    }
}

/// `sub_54DDC0`: `v0 = word >> 16`, fallback when zero, plus
/// `BYTE1(word) << 16`.
pub fn sub_54ddc0_unpack(word: i32, fallback: i32) -> i32 {
    let high = word >> 16;
    let high = if high == 0 { fallback } else { high };
    high | (((word >> 8) & 0xFF) << 16)
}

// ---------------------------------------------------------------------------
// 0x0054E580: keyboard repeat count, scan map and shift flag
// ---------------------------------------------------------------------------

/// `sub_54E580`: `v6 = min((u16)a5, dword_9E94D0)`.
pub fn sub_54e580_repeat_count(low16: u16, limit: u32) -> u32 {
    u32::from(low16).min(limit)
}

/// `sub_54E580`: scan code is `HIWORD(a5) & 0x7F`, optionally translated
/// through `dword_5C4358`.
pub fn sub_54e580_scan_code(hi_word: u16, map: Option<&[u8]>) -> u8 {
    let index = usize::from(hi_word & 0x7F);
    match map {
        Some(table) => table.get(index).copied().unwrap_or(index as u8),
        None => index as u8,
    }
}

/// `sub_54E580`: `v8 = (a5 & 0x1000000) != 0`.
pub fn sub_54e580_shift_down(a5: u32) -> bool {
    a5 & 0x0100_0000 != 0
}

// ---------------------------------------------------------------------------
// 0x0054F1C0: client rectangle bookkeeping
// ---------------------------------------------------------------------------

/// `sub_54F1C0`: initial rectangle is
/// `(left=a1, top=a2, right=a1+a4, bottom=a2+a3)`.
pub fn sub_54f1c0_initial_rect(a1: i32, a2: i32, a3: i32, a4: i32) -> [i32; 4] {
    [a1, a2, a4 + a1, a3 + a2]
}

/// `sub_54F1C0`: after `GetClientRect`, width/height come from the two
/// opposite corners and the height is returned.
pub fn sub_54f1c0_client_size(rect: [i32; 4]) -> (i32, i32) {
    (rect[2] - rect[0], rect[3] - rect[1])
}

// ---------------------------------------------------------------------------
// 0x0054F4E0: 108-byte request, status 450 and keyboard reset words
// ---------------------------------------------------------------------------

/// `sub_54F4E0`: `*a3 = 108` before and after the vtable request.
pub const SUB_54F4E0_REQUEST_BYTES: i32 = 108;

/// `sub_54F4E0`: only `a1 != 0` with status 450 takes the recovery path.
pub fn sub_54f4e0_accepts(a1: i32, status: u16) -> bool {
    a1 != 0 && status == 450
}

/// `sub_54F4E0`: keyboard reset words at +1072/+1074 are 256 and -1.
pub fn sub_54f4e0_keyboard_words() -> (u16, u16) {
    (256, 0xFFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_scan_helpers_match_sub_5347d0() {
        assert_eq!(sub_5347d0_find(&["a", "b", "c"], None), -1);
        assert_eq!(sub_5347d0_find(&["a", "b", "c"], Some("b")), 1);
        assert_eq!(sub_5347d0_find(&["a", "b", "c"], Some("z")), -1);
        assert_eq!(sub_5347d0_find(&[], Some("a")), -1);
    }

    #[test]
    fn header_mode_and_pack_match_sub_534ad0() {
        assert!(!sub_534ad0_mode(120));
        assert!(sub_534ad0_mode(126));
        assert!(!sub_534ad0_mode(0));
        assert_eq!(sub_534ad0_alloc_dwords(32), 4 * 32 * 32 + 20);
        assert_eq!(sub_534ad0_alloc_dwords(1), 24);

        let mut bytes = [0u8; 16];
        bytes[2..6].copy_from_slice(&0x1234_0001u32.to_le_bytes());
        // The two 16-bit fields overlap at bytes 4..6 (offset +2 and +4).
        bytes[6] = 0x02;
        bytes[7] = 0x00;
        let (w, h) = sub_534ad0_packed_header(&bytes);
        assert_eq!(w, 0x1234);
        assert_eq!(h, 2);
    }

    #[test]
    fn four_border_strips_match_sub_537950() {
        let r = sub_537950_rects(10, 20, 30, 40);
        assert_eq!(
            r,
            [
                [9, 19, 51, 10],
                [50, 19, 51, 51],
                [9, 19, 20, 51],
                [9, 50, 51, 51]
            ]
        );
        assert_eq!(r[2][2] - r[2][0], 11);
        assert_eq!(r[3][3] - r[3][1], 1);
    }

    #[test]
    fn colour_pairs_match_sub_537b20() {
        assert!(sub_537b20_strips(false).is_none());
        let strips = sub_537b20_strips(true).expect("enabled");
        assert_eq!(SUB_537B20_TINT, (-9273677i32) as u32);
        assert_eq!(SUB_537B20_OPAQUE, (-16777216i32) as u32);
        assert_eq!(strips[0], [SUB_537B20_TINT, SUB_537B20_OPAQUE]);
        assert_eq!(strips[2], [SUB_537B20_TINT, SUB_537B20_TINT]);
        assert_eq!(strips[3], [SUB_537B20_OPAQUE, SUB_537B20_OPAQUE]);
    }

    #[test]
    fn catch_up_guard_and_pending_mask_match_sub_538170() {
        assert!(sub_538170_lag_exceeds(100, 100));
        assert!(sub_538170_lag_exceeds(100, 101));
        assert!(!sub_538170_lag_exceeds(100, 102));
        assert!(!sub_538170_lag_exceeds(100, 103));
        assert!(sub_538170_has_pending(1));
        assert!(sub_538170_has_pending(-1));
        assert!(!sub_538170_has_pending(i32::MIN));
        assert!(!sub_538170_has_pending(0));
    }

    #[test]
    fn cell_indices_match_sub_5382e0() {
        assert_eq!(sub_5382e0_cell_name(0, 0), "c000");
        assert_eq!(sub_5382e0_cell_name(8, 9), "c089");
        assert_eq!(sub_5382e0_cell_name(3, 5), "c035");
        assert_eq!(sub_5382e0_coord_index(8, 9), 178);
        assert_eq!(sub_5382e0_entry_index(8, 9), 89);
        assert_eq!(sub_5382e0_coord_index(0, 1), 2);
        assert_eq!(sub_5382e0_field(0x0003_0004), 3);
        assert_eq!(sub_5382e0_field(0xFFFF_0000u32 as i32), -1);
    }

    #[test]
    fn reset_layout_matches_sub_5388d0() {
        assert_eq!(sub_5388d0_hiword_offset(0), 2);
        assert_eq!(sub_5388d0_hiword_offset(149), 2982);
        let words = sub_5388d0_mark_words();
        assert_eq!(words.len(), 150);
        assert!(words.iter().all(|w| *w == 0xFFFF));
        let cleared = sub_5388d0_clear_bytes();
        assert_eq!(cleared.len(), 150);
        assert!(cleared.iter().all(|b| *b == 0));
    }

    #[test]
    fn height_formula_matches_sub_539e60() {
        assert_eq!(sub_539e60_height(2), 0);
        assert_eq!(sub_539e60_height(4), 1);
        assert_eq!(sub_539e60_height(32), 13);
        assert_eq!(sub_539e60_height(22), 8);
        assert_eq!(sub_539e60_height(-4), -1);
        assert_eq!(sub_539e60_height(-1), 0);
        assert_eq!(sub_539e60_sizes(32), (16.0, 13.0));
        assert_eq!(sub_539e60_sizes(2), (1.0, 0.0));
    }

    #[test]
    fn menu_predicates_match_sub_53a9f0() {
        assert_eq!(sub_53a9f0_first_flags(1), (0, 0));
        assert_eq!(sub_53a9f0_first_flags(0), (1, 1));
        let mut flags = vec![0u8; 72 * 2];
        flags[72] = 1;
        assert!(sub_53a9f0_row_flag(&flags, 1));
        assert!(!sub_53a9f0_row_flag(&flags, 0));
        assert!(sub_53a9f0_third_enabled(0, 1, 4));
        assert!(!sub_53a9f0_third_enabled(1, 1, 4));
        assert!(!sub_53a9f0_third_enabled(0, 0, 4));
        assert!(!sub_53a9f0_third_enabled(0, 1, 3));
        assert!(sub_53a9f0_fourth_enabled(1, 2, true, 100));
        assert!(sub_53a9f0_fourth_enabled(0, 2, true, 40));
        assert!(!sub_53a9f0_fourth_enabled(0, 2, true, 41));
        assert!(!sub_53a9f0_fourth_enabled(1, 1, true, 0));
        assert!(!sub_53a9f0_fourth_enabled(1, 2, false, 0));
    }

    #[test]
    fn mode_select_matches_sub_53abf0() {
        assert_eq!(sub_53abf0_mode(1), 2);
        assert_eq!(sub_53abf0_mode(0), 1);
        assert_eq!(sub_53abf0_mode(-5), 1);
        assert!(sub_53abf0_clears_slot(1));
        assert!(!sub_53abf0_clears_slot(2));
    }

    #[test]
    fn row_colours_and_commit_match_sub_53b0c0() {
        assert_eq!(sub_53b0c0_row_color(true, true), 0xFFFF_FFFF);
        assert_eq!(sub_53b0c0_row_color(false, true), 0xFF00_FADA);
        assert_eq!(sub_53b0c0_row_color(false, false), 0xFF00_A99E);
        assert_eq!(sub_53b0c0_row_color(false, true), (-16712998i32) as u32);
        assert_eq!(sub_53b0c0_row_color(false, false), (-16733794i32) as u32);
        assert_eq!(sub_53b0c0_menu_base(0), 0);
        assert_eq!(sub_53b0c0_menu_base(3), 864);
        assert_eq!(sub_53b0c0_commit_delta(-1, 50), 0);
        assert_eq!(sub_53b0c0_commit_delta(10, 5), 5);
        assert_eq!(sub_53b0c0_commit_delta(10, 15), 10);
        assert_eq!(sub_53b0c0_submode(true), 2);
        assert_eq!(sub_53b0c0_submode(false), 3);
    }

    #[test]
    fn remove_timeout_matches_sub_53c490() {
        assert_eq!(sub_53c490_timeout(0, 1), Some(120));
        assert_eq!(sub_53c490_timeout(0, 0), None);
        assert_eq!(sub_53c490_timeout(1, 5), None);
        assert_eq!(sub_53c490_timeout(0, -1), Some(120));
    }

    #[test]
    fn player_slots_match_sub_53db90() {
        assert_eq!(sub_53db90_slot(0), Some(0));
        assert_eq!(sub_53db90_slot(1), Some(1));
        assert_eq!(sub_53db90_slot(2), None);
        assert_eq!(sub_53db90_slot(-1), None);
        assert_eq!(SUB_53DB90_STATE_DELTA, 0x8B0770u32 - 0x8B0068u32);
    }

    #[test]
    fn movie_strides_match_sub_53de60() {
        assert_eq!(sub_53de60_word_index(3, 2), 252);
        assert_eq!(sub_53de60_dword_index(3, 2), 126);
        assert_eq!(sub_53de60_word_index(0, 0), 0);
        assert_eq!(sub_53de60_rate(0, 1, 0x0002_0000), 4);
        assert_eq!(sub_53de60_rate(0, 3, 0x0002_0000), 12);
        assert_eq!(sub_53de60_rate(5, 3, 0x0002_0000), 0);
        assert_eq!(sub_53de60_rate(0, 1, 0x0001_0000), 2);
    }

    #[test]
    fn tile_layout_matches_sub_53e370() {
        assert_eq!(sub_53e370_tile_index(1, 2, 2, 2), 101);
        assert_eq!(sub_53e370_tile_index(0, 0, 0, 0), 0);
        assert_eq!(sub_53e370_extent(2, 3), (6, 9));
        assert_eq!(sub_53e370_texel_origin(1, 2), (64, 30));
        assert_eq!(sub_53e370_texel_origin(0, 0), (0, 0));
    }

    #[test]
    fn tile_shift_and_direct_match_sub_53e520() {
        assert!(sub_53e520_direct(192, 270, 2, 3));
        assert!(!sub_53e520_direct(191, 270, 2, 3));
        assert!(!sub_53e520_direct(192, 271, 2, 3));
        assert_eq!(sub_53e520_half(3), 1);
        assert_eq!(sub_53e520_half(-3), -1);
        assert_eq!(sub_53e520_half(-4), -2);
        assert_eq!(sub_53e520_half(0), 0);
        assert_eq!(sub_53e520_tile_index(1, 2, 3, 2), 113);
    }

    #[test]
    fn movie_plans_match_sub_540ac0_and_friends() {
        assert_eq!(SUB_540AC0_ALLOC_DWORDS, [112, 5, 5, 260, 260]);
        assert_eq!(SUB_540AC0_ALLOC_DWORDS.iter().sum::<usize>(), 642);
        assert_eq!(sub_540ac0_plan(), (1, 6));
        assert_eq!(sub_540c10_plan(), (4, 6));
        assert_eq!(sub_540c10_movie_name(5, 0).as_deref(), Some("T5_00.mad"));
        assert_eq!(sub_540c10_movie_name(5, 3).as_deref(), Some("T5_03.mad"));
        assert!(sub_540c10_movie_name(5, 4).is_none());
        assert_eq!(sub_540e30_plan(2), (true, 7));
        assert_eq!(sub_540e30_plan(0), (false, 7));
        assert_eq!(sub_540fc0_plan(41), (5, 41));
    }

    #[test]
    fn keyboard_menu_matches_sub_541110_and_sub_5413d0() {
        assert!(sub_541110_applies(9, 1));
        assert!(!sub_541110_applies(9, 0));
        assert!(!sub_541110_applies(8, 1));
        assert_eq!(sub_541110_menu(), 5);
        assert_eq!(sub_5413d0_menu(), 1);
        assert_eq!(sub_541800_passthrough(77), 77);
        assert_eq!(sub_541800_arguments(), ((1, 1), 1));
    }

    #[test]
    fn display_mode_flags_match_sub_544ed0() {
        assert_eq!(sub_544ed0_mode(0x3000), 1);
        assert_eq!(sub_544ed0_mode(0x7000), 1);
        assert_eq!(sub_544ed0_mode(0x6000), 2);
        assert_eq!(sub_544ed0_mode(0x0300), 0);
        assert_eq!(sub_544ed0_mode(0x0100), 2);
        assert_eq!(sub_544ed0_mode(0x4000), 2);
        assert_eq!(sub_544ed0_mode(0), 2);
        assert!(sub_544ed0_queries(0));
        assert!(!sub_544ed0_queries(1));
    }

    #[test]
    fn stale_slot_release_matches_sub_545020() {
        assert!(sub_545020_should_release(7, 7, 1));
        assert!(!sub_545020_should_release(7, 7, 0));
        assert!(!sub_545020_should_release(6, 7, 1));
    }

    #[test]
    fn locked_slot_restore_matches_sub_548640() {
        use std::cell::Cell;

        let mut slot = 7;
        let seen = Cell::new(-1);
        let result = sub_548640_with_locked_slot(&mut slot, |inner| {
            seen.set(*inner);
            *inner = 99;
            42
        });
        assert_eq!(result, 42);
        assert_eq!(seen.get(), 0);
        assert_eq!(slot, 7);
    }

    #[test]
    fn handle_flag_store_matches_sub_5499c0() {
        assert_eq!(sub_5499c0_set_flag(false, true, 5), Err(-10));
        assert_eq!(sub_5499c0_set_flag(true, false, 5), Err(-8));
        assert_eq!(sub_5499c0_set_flag(true, true, 5), Ok(5));
        assert_eq!(sub_5499c0_set_flag(true, true, 0), Ok(0));
        assert_eq!(sub_549a40_default_field(0), 16);
        assert_eq!(sub_549a40_default_field(5), 5);
        assert_eq!(SUB_549A40_CURSOR, 127);
    }

    #[test]
    fn descriptor_rate_matches_sub_54a560() {
        assert_eq!(sub_54a560_total_ms(7, 2), Some(3500));
        assert_eq!(sub_54a560_total_ms(0, 2), Some(0));
        assert_eq!(sub_54a560_total_ms(1000, 1000), Some(1000));
        assert_eq!(sub_54a560_total_ms(7, 0), None);
        assert_eq!(sub_54a560_gate(true, true), Ok(()));
        assert_eq!(sub_54a560_gate(false, true), Err(-10));
        assert_eq!(sub_54a560_gate(true, false), Err(-8));
    }

    #[test]
    fn fallback_query_result_matches_sub_54a650() {
        assert_eq!(sub_54a650_result(-1, 0x0500_0000), 5);
        assert_eq!(sub_54a650_result(-8, 0xFF00_0000u32 as i32), -1);
        assert_eq!(sub_54a650_result(0, 0x0500_0000), 0);
        assert_eq!(sub_54a650_result(12, 0x0500_0000), 12);
    }

    #[test]
    fn record_sweep_matches_sub_54a8b8() {
        assert!(sub_54a8b8_is_sweep(-1));
        assert!(!sub_54a8b8_is_sweep(0));
        assert_eq!(sub_54a8b8_owner(0x0700_0000), 7);
        assert_eq!(sub_54a8b8_owner(0x00FF_FFFF), 0);
        assert_eq!(SUB_54A8B8_RECORD_BYTES, 25 * 4);
        assert_eq!(0x9F0038u32 - 0x9EF3B8u32, 0x0C80);
        assert_eq!(0x0C80 / SUB_54A8B8_RECORD_BYTES, SUB_54A8B8_RECORD_COUNT);
        assert_eq!(sub_54a8b8_clear_target(2), (6, 24));
        assert_eq!(sub_54a8b8_clear_target(0), (0, 0));
    }

    #[test]
    fn group_scan_matches_sub_54b010() {
        assert_eq!(SUB_54B010_TAG_OFFSET, 55);
        assert_eq!(0x9EF3EFu32 - 0x9EF3B8u32, 55);
        let mut record = [0u8; 100];
        record[0] = 1;
        record[12] = 1;
        record[55] = 9;
        assert!(sub_54b010_group_match(&record, 9));
        assert!(!sub_54b010_group_match(&record, 8));
        record[12] = 2;
        assert!(!sub_54b010_group_match(&record, 9));
        record[12] = 1;
        record[0] = 0xFF;
        record[1] = 0xFF;
        record[2] = 0xFF;
        record[3] = 0xFF;
        assert!(!sub_54b010_group_match(&record, 9));
    }

    #[test]
    fn slot_guards_match_sub_54b2ec() {
        assert!(sub_54b2ec_valid(0, 0, 1));
        assert!(!sub_54b2ec_valid(0, 0, 0));
        assert!(!sub_54b2ec_valid(0, 1, 1));
        assert!(!sub_54b2ec_valid(-1, 0, 1));
        assert!(!sub_54b2ec_valid(0, -1, 1));
        assert_eq!(sub_54b5f0_row_base(5), 20);
        assert_eq!(
            sub_54b5f0_fields(1, 2, 3),
            [Some(2), None, Some(1), Some(3)]
        );
    }

    #[test]
    fn extension_scan_matches_sub_54c4a0() {
        assert!(sub_54c4a0_has_extension(b"track.mad"));
        assert!(!sub_54c4a0_has_extension(b"track"));
        assert!(!sub_54c4a0_has_extension(b"dir.v1/track"));
        assert!(sub_54c4a0_has_extension(b"dir/track.mad"));
        assert!(!sub_54c4a0_has_extension(b"C:track"));
        assert!(sub_54c4a0_has_extension(b"C:x.mad"));
        assert!(!sub_54c4a0_has_extension(b"dir\\track"));
        assert_eq!(SUB_54C4A0_BUFFER_BYTES, 132 * 4);
    }

    #[test]
    fn state_record_copy_matches_sub_54ca40() {
        assert_eq!(SUB_54CA40_RECORD_BYTES, 0x38);
        let mut src = [0u8; 0x38];
        for (i, byte) in src.iter_mut().enumerate() {
            *byte = i as u8;
        }
        let mut dst = [0u8; 0x38];
        sub_54ca40_copy_record(&mut dst, &src);
        assert_eq!(dst, src);
        assert_eq!(dst[0], 0);
        assert_eq!(dst[0x37], 0x37);
    }

    #[test]
    fn ring_queue_helpers_match_sub_54ddc0() {
        assert_eq!(sub_54ddc0_next_index(7, 8), 0);
        assert_eq!(sub_54ddc0_next_index(2, 5), 3);
        assert_eq!(sub_54ddc0_next_index(0, 0), 0);
        assert_eq!(sub_54ddc0_unpack(0x1234_5678, 7), 0x0056_1234);
        assert_eq!(sub_54ddc0_unpack(0x0001_5678, 7), 0x0056_0001);
        assert_eq!(sub_54ddc0_unpack(0x0000_5678, 7), 0x0056_0007);
    }

    #[test]
    fn input_event_mapping_matches_sub_54e580() {
        assert_eq!(sub_54e580_repeat_count(60000, 100), 100);
        assert_eq!(sub_54e580_repeat_count(50, 100), 50);
        assert_eq!(sub_54e580_scan_code(0x8041, None), 0x41);
        let mut map = vec![0u8; 0x80];
        map[0x41] = 60;
        assert_eq!(sub_54e580_scan_code(0x8041, Some(&map)), 60);
        assert!(sub_54e580_shift_down(0x0100_0000));
        assert!(!sub_54e580_shift_down(0x00FF_FFFF));
    }

    #[test]
    fn client_rect_matches_sub_54f1c0() {
        let r = sub_54f1c0_initial_rect(10, 20, 300, 400);
        assert_eq!(r, [10, 20, 410, 320]);
        assert_eq!(sub_54f1c0_client_size(r), (400, 300));
        assert_eq!(sub_54f1c0_initial_rect(0, 0, 0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn request_state_matches_sub_54f4e0() {
        assert_eq!(SUB_54F4E0_REQUEST_BYTES, 108);
        assert!(sub_54f4e0_accepts(1, 450));
        assert!(sub_54f4e0_accepts(-1, 450));
        assert!(!sub_54f4e0_accepts(1, 449));
        assert!(!sub_54f4e0_accepts(0, 450));
        assert_eq!(sub_54f4e0_keyboard_words(), (256, 0xFFFF));
    }
}
