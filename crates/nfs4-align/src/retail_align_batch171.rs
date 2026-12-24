//! Alignment batch 171: retail 4.50 functions in `0x00480000..0x00500000`.
//!
//! Each item re-expresses one `re/decompiled/all/` Hex-Rays body as safe,
//! deterministic Rust.  The tests pin the decompiler's constants, biases and
//! bit patterns (no image or frame comparisons are involved).
//! Items whose full observable behaviour still depends on an un-modelled
//! callback or dispatch table are marked `partial` in the ledger snippet.
#![allow(dead_code)]

use nfs4_engine::retail_math::retail_dot3;

// ---------------------------------------------------------------------------
// Path / command-line flag helpers (0x486A50 .. 0x486FF0)
// ---------------------------------------------------------------------------

/// `sub_486A50`: keep the part after the last backslash, then cut at the first
/// dot.  The retail body copies the basename into a 256-byte scratch buffer and
/// writes a NUL where the extension begins.
pub fn sub_486a50_basename_without_extension(path: &str) -> String {
    let name = match path.rfind('\\') {
        Some(i) => &path[i + 1..],
        None => path,
    };
    match name.find('.') {
        Some(i) => name[..i].to_owned(),
        None => name.to_owned(),
    }
}

/// `sub_486B00`: parse a literal `0x` hex number with `sscanf("0x%X")` and OR
/// it into `*target`.  Always returns 0 in retail; the bool reports whether a
/// number was parsed so the caller can observe the logging path.
pub fn sub_486b00_or_hex_flag(target: &mut u32, text: &str) -> bool {
    let Some(rest) = text.strip_prefix("0x") else {
        return false;
    };
    let digits: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    if digits.is_empty() {
        return false;
    }
    match u32::from_str_radix(&digits, 16) {
        Ok(value) => {
            *target |= value;
            true
        }
        Err(_) => false,
    }
}

/// `sub_486BB0`: forward the string to `sub_486B00` with the inline target at
/// `a1 + 2`; the wrapper returns the callee's 0.
pub fn sub_486bb0_or_hex_flag(target: &mut u32, text: &str) -> u32 {
    let _ = sub_486b00_or_hex_flag(target, text);
    0
}

/// `sub_486BE0`: copy `dword_7C4708` over the 4-byte object, then copy
/// `dword_7274D8` into the saved-state global `dword_7C3ECC`; returns 1.
/// Returns `(return_value, new_saved_state)`.
pub fn sub_486be0_copy_state(
    destination: &mut u32,
    copy_value: u32,
    saved_value: u32,
) -> (i32, u32) {
    *destination = copy_value;
    (1, saved_value)
}

/// Common arithmetic of `sub_486EB0/EF0/F30/F70/FB0/FF0`: the unsigned count is
/// widened to double and multiplied by the shared float constant `0.01f`
/// (`0x3C23D70A`, stored at `0x5963F4..0x596408`).
fn scale_count_by_one_percent(count: u32) -> f64 {
    f64::from(count) * f64::from(f32::from_bits(0x3C23_D70A))
}

/// `sub_486EB0`: scale `dword_7C3ECC` by `0.01f`.
pub fn sub_486eb0_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

/// `sub_486EF0`: scale `dword_7C470C` by `0.01f`.
pub fn sub_486ef0_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

/// `sub_486F30`: scale `dword_7C4708` by `0.01f`.
pub fn sub_486f30_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

/// `sub_486F70`: scale `dword_7C4710` by `0.01f`.
pub fn sub_486f70_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

/// `sub_486FB0`: scale `dword_7C4714` by `0.01f`.
pub fn sub_486fb0_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

/// `sub_486FF0`: scale `dword_7C4718` by `0.01f`.
pub fn sub_486ff0_scale(count: u32) -> f64 {
    scale_count_by_one_percent(count)
}

// ---------------------------------------------------------------------------
// Lookup-table and mode-flag helpers (0x4883E0 .. 0x48FA30)
// ---------------------------------------------------------------------------

/// `sub_4883E0`: search the first `count` dwords of the table for `needle`.
/// The retail guard is the signed comparison `count - 1 >= needle`; the return
/// value is the index or -1.
pub fn sub_4883e0_find_index(count: i32, table: &[i32], needle: i32) -> i32 {
    if count - 1 >= needle {
        let mut i = 0i32;
        while count > i {
            if table.get(i as usize).copied() != Some(needle) {
                i += 1;
                continue;
            }
            return i;
        }
    }
    -1
}

/// `sub_48E060`: write the `sub_530080` result to field +88.  When the game
/// mode (`dword_7C4BF4`) is 4 the value is replaced by `sub_4C6C10()`.
/// Returns `(field_88, return_value)`.
pub fn sub_48e060_field88(mode: i32, normal_value: u32, mode4_value: u32) -> (u32, i32) {
    let mut field = normal_value;
    if mode == 4 {
        field = mode4_value;
    }
    (field, 0)
}

/// `sub_48E0A0`: clear bits 0 and 7 of both objects' flag byte (`&= 0x7E`),
/// then set both bits (`|= 0x81`) for mode 4.  Returns 0 in retail.
pub fn sub_48e0a0_adjust_flags(mode: i32, first: &mut u8, second: &mut u8) -> i32 {
    *first &= 0x7E;
    *second &= 0x7E;
    if mode == 4 {
        *first |= 0x81;
        *second |= 0x81;
    }
    0
}

/// `sub_48E910`: count consecutive successful `sub_48E800(index)` results,
/// starting at index 0 and stopping on -1.
pub fn sub_48e910_count(mut probe: impl FnMut(i32) -> i32) -> i32 {
    let mut count = 0;
    let mut result = probe(0);
    while result != -1 {
        count += 1;
        result = probe(count);
    }
    count
}

/// `sub_48E9F0`: count the leading indices for which `sub_48E940` succeeds
/// (`!= 0`).
pub fn sub_48e9f0_count(mut probe: impl FnMut(i32) -> bool) -> i32 {
    let mut i = 0;
    while probe(i) {
        i += 1;
    }
    i
}

/// `sub_48EB30`: count the leading indices for which `sub_48EA30` succeeds
/// (`!= 0`).
pub fn sub_48eb30_count(mut probe: impl FnMut(i32) -> bool) -> i32 {
    let mut i = 0;
    while probe(i) {
        i += 1;
    }
    i
}

/// `sub_48F100`: the retail expression
/// `(__int16)(*(WORD *)(a1 + 30) << 14) >> 15` is non-zero exactly when bit 1
/// of the state word is set.  It returns true when the one-shot start branch
/// is taken.
pub fn sub_48f100_bit_one_clear(state_word: u16) -> bool {
    ((state_word << 14) as i16 >> 15) == 0
}

/// Observable part of `sub_48F100`: on the bit-1-clear branch the start
/// callback is invoked if `a1[0] != 0`, bit 1 is OR-ed into the state word,
/// and a non-zero `a1[44]` requests the tail dispatch (`sub_4EBDD0`).
/// Returns `(entered, start_called, tail_requested)`.
pub fn sub_48f100_enter(
    state_word: &mut u16,
    has_start: bool,
    has_tail: bool,
) -> (bool, bool, bool) {
    if !sub_48f100_bit_one_clear(*state_word) {
        return (false, false, false);
    }
    *state_word |= 2;
    (true, has_start, has_tail)
}

/// Effect of `sub_48FA30` on the two objects and on field +88.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub48fa30Effect {
    pub field_88: u32,
    pub first_flags: u8,
    pub second_flags: u8,
    pub enabled: bool,
}

/// `sub_48FA30`: `enabled = (two_player && word_82650C == 0) || mode in {1,2}`;
/// then copy `sub_530080(a3)` to field +88 and set/clear bit 0 on both objects.
#[allow(clippy::too_many_arguments)]
pub fn sub_48fa30_enable(
    mode: i32,
    two_player: bool,
    network_word_is_zero: bool,
    lookup_result: u32,
    first_flags: u8,
    second_flags: u8,
) -> Sub48fa30Effect {
    let mut enabled = false;
    if two_player {
        enabled = network_word_is_zero;
    }
    if mode == 1 || mode == 2 {
        enabled = true;
    }
    let (first, second) = if enabled {
        (first_flags | 1, second_flags | 1)
    } else {
        (first_flags & !1, second_flags & !1)
    };
    Sub48fa30Effect {
        field_88: lookup_result,
        first_flags: first,
        second_flags: second,
        enabled,
    }
}

// ---------------------------------------------------------------------------
// Server history and menu-sort bookkeeping (0x4925B0 .. 0x49DC10)
// ---------------------------------------------------------------------------

/// `sub_4925B0`: unless the protocol is exactly `ipx` or `rnethost`, copy
/// history entries 0..=18 from `current` to `previous` and write the new value
/// into `current[0]`.  Returns 0 on the skipped protocols, otherwise a1.
pub fn sub_4925b0_record(
    protocol: &str,
    value: i32,
    current: &mut [i32; 20],
    previous: &mut [i32; 20],
) -> i32 {
    if protocol == "ipx" || protocol == "rnethost" {
        return 0;
    }
    for i in (0..=18).rev() {
        previous[i] = current[i];
    }
    current[0] = value;
    value
}

/// `sub_49A940`: the disassembly at `0x49A990..0x49A9A6` calls
/// `qsort(v2, count, sub_49A710, 4)` on the **stack array of slot pointers**
/// `v2`, where `v2[i] = dword_72B3E8 + 4 + 804*i` before the sort.  After
/// the sort (`0x49A9CA..0x49AA00`) each sorted pointer `v2[i]` is compared
/// with `dword_72B3E8 + 4 + 804*j` and the matching *original* slot index `j`
/// is written to `word_72B3F4[i]`: the table is `sorted_pos -> original_slot`.
///
/// `sorted_original_slots[i]` is therefore the original slot index now at
/// sorted position `i` (a permutation of `0..count` for a real run).  The
/// raw `word_72B3F4[10]` table starts as ten -1 words and the first `count`
/// positions are filled.  Returns `(map, count)`.
pub fn sub_49a940_remap_slots(count: i32, sorted_original_slots: &[i32]) -> (Vec<i32>, i32) {
    let mut map = vec![-1i32; 10];
    let n = count.max(0) as usize;
    for (i, original_slot) in sorted_original_slots
        .iter()
        .take(n.min(map.len()))
        .enumerate()
    {
        map[i] = *original_slot;
    }
    (map, count)
}

/// `sub_49AAC0`: fewer than 10 menu records always passes.  Otherwise the
/// sort runs and the tail record's field +784 must be absent (0) or strictly
/// greater than `a1`.
pub fn sub_49aac0_allows(count: i32, a1: i32, tail_limit: Option<i32>) -> bool {
    if count < 10 {
        return true;
    }
    match tail_limit {
        None => true,
        Some(limit) => a1 < limit,
    }
}

/// `sub_49DC10`: save the mode global, set it to 16, and only when the low
/// mode (`dword_729284`) is zero write `value` into `table[4 * dword_72B5BC]`
/// and run the flush callback.  Restores the mode and returns the old value.
pub fn sub_49dc10_with_mode(
    value: u32,
    low_mode: i32,
    index: usize,
    table: &mut [u32],
    mode: &mut u32,
    mut on_flush: impl FnMut(),
) -> u32 {
    let saved = *mode;
    *mode = 16;
    if low_mode == 0 {
        if let Some(slot) = table.get_mut(index) {
            *slot = value;
        }
        on_flush();
    }
    *mode = saved;
    saved
}

// ---------------------------------------------------------------------------
// Small layout / allocation sequences (0x4A6280 .. 0x4B3090)
// ---------------------------------------------------------------------------

/// `sub_4A7A60`: the two-branch text layout.  The non-zero branch runs after
/// `sub_4A6B20` (which is why `sub_4A7700` is partial); its field inputs here
/// are the post-call values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4a7a60Layout {
    pub word_22: i16,
    pub word_20: i16,
    pub word_19: i16,
    pub word_21: i16,
}

/// `sub_4A7A60` with the fields read after its optional `sub_4A6B20` hook.
pub fn sub_4a7a60_layout(
    flag_122: u16,
    word_54: i16,
    word_6: i16,
    word_7: i16,
    word_21: i16,
) -> Sub4a7a60Layout {
    if flag_122 != 0 {
        Sub4a7a60Layout {
            word_22: 16 * word_54 + 5,
            word_20: word_6 - word_21,
            word_19: word_7 + 17,
            word_21,
        }
    } else {
        Sub4a7a60Layout {
            word_22: 27,
            word_20: word_6 - 10,
            word_19: word_7,
            word_21: 30,
        }
    }
}

/// `sub_4A7740`: copy dword +100 to +104, clear flag word +122, then run the
/// flag-zero layout branch.  Returns `(dword_104, layout)`.
pub fn sub_4a7740_apply(
    dword_100: u32,
    word_54: i16,
    word_6: i16,
    word_7: i16,
) -> (u32, Sub4a7a60Layout) {
    let dword_104 = dword_100;
    (dword_104, sub_4a7a60_layout(0, word_54, word_6, word_7, 0))
}

/// `sub_4A7700`: copy dword +100 to +104, set flag word +122 to 1, then run
/// the non-zero layout branch.  `word_21_after_hook` is the value left by the
/// un-modelled `sub_4A6B20` call, hence this item is ledgered partial.
pub fn sub_4a7700_layout(
    dword_100: u32,
    word_54: i16,
    word_6: i16,
    word_7: i16,
    word_21_after_hook: i16,
) -> (u32, Sub4a7a60Layout) {
    let dword_104 = dword_100;
    (
        dword_104,
        sub_4a7a60_layout(1, word_54, word_6, word_7, word_21_after_hook),
    )
}

/// `sub_4A8DE0`: clear the active word (+92), default the hint word (+104) to
/// 11, allocate `(packed >> 16) + 1` bytes and store the returned handle in
/// dword +100.  The packed dword is the one read at +102.
pub fn sub_4a8de0_alloc(
    state_word: &mut u16,
    capacity_hint: &mut u16,
    packed_count: u32,
    buffer: &mut u32,
    allocate: impl FnOnce(usize) -> u32,
) -> u32 {
    *state_word = 0;
    if *capacity_hint == 0 {
        *capacity_hint = 11;
    }
    let size = (packed_count >> 16) as usize + 1;
    let result = allocate(size);
    *buffer = result;
    result
}

/// `sub_4A8E40`: clear the active word (+92); if dword +100 is non-zero run
/// the release callback and zero the handle.  Returns whether it was released.
pub fn sub_4a8e40_free(state_word: &mut u16, buffer: &mut u32, release: impl FnOnce()) -> bool {
    *state_word = 0;
    if *buffer != 0 {
        release();
        *buffer = 0;
        true
    } else {
        false
    }
}

/// Generic 4-field text layout written by `sub_4AB210` / `sub_4AF1B0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItemLayout {
    pub word_40: i16,
    pub word_38: i16,
    pub word_44: i16,
    pub word_42: i16,
}

/// `sub_4AB210`: copy the item origin (`+12`,`+14`), set height 29 and width
/// to the measured text width.
pub fn sub_4ab210_layout(word_12: i16, word_14: i16, measured_width: i32) -> MenuItemLayout {
    MenuItemLayout {
        word_40: word_12,
        word_38: word_14,
        word_44: 29,
        word_42: measured_width as i16,
    }
}

/// `sub_4AF1B0`: like `sub_4AB210`, but a visible extra label (`byte +94`)
/// shifts x by `measured + 10` and the width is `measured + 19`.
pub fn sub_4af1b0_layout(
    word_12: i16,
    word_14: i16,
    extra_visible: bool,
    measured_width: i32,
) -> MenuItemLayout {
    let measured = measured_width as i16;
    let x_offset = if extra_visible { measured + 10 } else { 0 };
    MenuItemLayout {
        word_40: word_12 + x_offset,
        word_38: word_14,
        word_44: 29,
        word_42: measured + 19,
    }
}

/// `sub_4A6280`: if the word at +92 is non-zero, run the release callback and
/// zero it.  Returns whether the callback ran.
pub fn sub_4a6280_release(state_word: &mut u16, release: impl FnOnce()) -> bool {
    if *state_word == 0 {
        return false;
    }
    release();
    *state_word = 0;
    true
}

/// `sub_4B3090`: always zero dword +100; run the release callback first only
/// if it was non-zero.
pub fn sub_4b3090_release(buffer: &mut u32, release: impl FnOnce()) {
    if *buffer != 0 {
        release();
    }
    *buffer = 0;
}

/// `sub_4B7040`: format table entry `index` into a scratch string with
/// `sprintf("%s", off_5B9414[index])`.  Returns whether the index was present.
pub fn sub_4b7040_format(index: usize, table: &[&str], out: &mut String) -> bool {
    match table.get(index) {
        Some(text) => {
            out.clear();
            out.push_str(text);
            true
        }
        None => false,
    }
}

/// `sub_4B9290`: `(int)((double)sub_4B9260(a1) * *(float *)(a1 + 112))` —
/// widen the integer delta to double, multiply by the f32 factor and truncate
/// toward zero.  `delta` is the `sub_4B9260` return value.
pub fn sub_4b9290_scaled(delta: i32, factor: f32) -> i32 {
    (f64::from(delta) * f64::from(factor)) as i32
}

/// `sub_4BFC50`: reset the two globals to -1 and 0, dispatch state 0xE/0, and
/// return `a1`.  Returns `(a1, [first, second])`.
pub fn sub_4bfc50_reset(a1: i32, mut dispatch: impl FnMut(u32, u32)) -> (i32, [i32; 2]) {
    dispatch(0xE, 0);
    (a1, [-1, 0])
}

// ---------------------------------------------------------------------------
// File times and object initialisers (0x4C1F70 .. 0x4C66B0)
// ---------------------------------------------------------------------------

/// `sub_4C1F70`: start from the global fallback `qword_741D80`; replace it
/// with the file's last-write time only when the file opens successfully.
pub fn sub_4c1f70_last_write(exists: bool, actual: u64, fallback: u64) -> u64 {
    if exists {
        actual
    } else {
        fallback
    }
}

/// `sub_4C1FE0`: read both timestamps through `sub_4C1F70` and return
/// `CompareFileTime(first, second) == -1`, i.e. first is strictly older.
pub fn sub_4c1fe0_is_older(first: Option<u64>, second: Option<u64>, fallback: u64) -> bool {
    let first = first.unwrap_or(fallback);
    let second = second.unwrap_or(fallback);
    first < second
}

/// Fields written by the `sub_4C33C0` constructor.  `matrix_bits` holds the 7
/// dwords copied from `flt_5BA268` (28 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c33c0Init {
    pub field_5: u32,
    pub field_6: u32,
    pub field_8: u32,
    pub field_9: u32,
    pub matrix_bits: [u32; 7],
    pub out_22: i32,
    pub out_23: i32,
    pub out_24: i32,
    pub out_25: i32,
}

/// `sub_4C33C0`: set field 5 to `dword_689FBC` (`0x3D83FC55`), field 8 to 1,
/// copy three dwords from the `sub_4728B0` result into fields 22..24, zero
/// fields 25/9/6 and copy the 28-byte matrix/vector constant.
pub fn sub_4c33c0_init(table: [i32; 3]) -> Sub4c33c0Init {
    Sub4c33c0Init {
        field_5: 0x3D83_FC55,
        field_6: 0,
        field_8: 1,
        field_9: 0,
        matrix_bits: [
            0x3F80_0000,
            0,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
        ],
        out_22: table[0],
        out_23: table[1],
        out_24: table[2],
        out_25: 0,
    }
}

/// Fields written by the `sub_4C4060` constructor.  All float fields are kept
/// as raw bits so the tests compare the retail constants exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c4060Init {
    pub byte_0: u8,
    pub field_20: u32,
    pub field_24: u32,
    pub field_28: u32,
    pub field_32: u32,
    pub field_56: u32,
    pub matrix_bits: [u32; 7],
    pub field_88_bits: u32,
    pub field_92: u32,
    pub field_96_bits: u32,
    pub field_100: u32,
}

/// `sub_4C4060`: field +20 = `sub_4C3160()` (supplied), +28 = 4, +32 = 1,
/// byte 0 = 0, +100 = 0, copy the 28-byte constant from `flt_5BA268`, +24 = 0,
/// and write the three zero constants at +88/+92/+96; +56 = 0.
pub fn sub_4c4060_init(selector_value: u32) -> Sub4c4060Init {
    Sub4c4060Init {
        byte_0: 0,
        field_20: selector_value,
        field_24: 0,
        field_28: 4,
        field_32: 1,
        field_56: 0,
        matrix_bits: [
            0x3F80_0000,
            0,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
        ],
        field_88_bits: 0,
        field_92: 0,
        field_96_bits: 0,
        field_100: 0,
    }
}

/// `sub_4C62F0`: trigger `sub_551720()` only for a non-null argument, a
/// single-player pair mode, game modes outside {1,2,4} and a non-zero
/// `sub_4C6CC0()` probe.  Returns 0 in retail.
pub fn sub_4c62f0_should_trigger(
    a1_nonzero: bool,
    pair_mode: i32,
    game_mode: i32,
    probe_nonzero: bool,
) -> bool {
    a1_nonzero
        && pair_mode == 0
        && game_mode != 1
        && game_mode != 4
        && game_mode != 2
        && probe_nonzero
}

/// `sub_4C66B0`: when the source pointer is present, seek to `offset` and write
/// `18 * dword_78477C + 6312` bytes.  Returns the `(offset, size)` plan.
pub fn sub_4c66b0_write_plan(present: bool, global: u32, offset: i32) -> Option<(i32, u32)> {
    if !present {
        return None;
    }
    let size = 18u32.wrapping_mul(global).wrapping_add(6312);
    Some((offset, size))
}

// ---------------------------------------------------------------------------
// State transitions, removals and searches (0x4D1BC0 .. 0x4F13E0)
// ---------------------------------------------------------------------------

/// `sub_4D1BC0`: force-override wins without callbacks; otherwise a positive
/// observation activates on the 0->1 edge and a negative observation
/// deactivates on the 1->0 edge.  Returns the new active flag.
pub fn sub_4d1bc0_transition(
    force_override: bool,
    observed: bool,
    active: bool,
    mut on_activate: impl FnMut(),
    mut on_deactivate: impl FnMut(),
) -> bool {
    if force_override {
        return true;
    }
    if observed {
        if !active {
            on_activate();
        }
        true
    } else if active {
        on_deactivate();
        false
    } else {
        false
    }
}

/// `sub_4EBDD0`: if `*(u32 *)(object + 44)` is non-zero pass it to
/// `sub_4EBC00`, otherwise leave the object untouched.  Returns whether the
/// dispatch happened.
pub fn sub_4ebdd0_dispatch(field_44: u32, mut invoke: impl FnMut(u32)) -> bool {
    if field_44 == 0 {
        return false;
    }
    invoke(field_44);
    true
}

/// `sub_4EC460`: search 16-byte records (four dwords) for `(a2, a4, a3, a5)`,
/// remove the first match by shifting the tail left, and decrement the dword
/// count at +12 by 4.  `count_dwords` is the raw table count in dwords.
pub fn sub_4ec460_remove(
    entries: &mut Vec<[u32; 4]>,
    count_dwords: &mut i32,
    key: [u32; 4],
) -> Option<usize> {
    let mut i = 0i32;
    while i < *count_dwords {
        let index = (i / 4) as usize;
        if index >= entries.len() {
            break;
        }
        if entries[index] == key {
            entries.remove(index);
            *count_dwords -= 4;
            return Some(index);
        }
        i += 4;
    }
    None
}

/// `sub_4EDB40`: return the index of the first of the `strings.len()`
/// NUL-terminated strings that contains `needle`; -1 for a null needle, no
/// count, or no match.  An empty needle matches the first string, as `strstr`
/// does.
pub fn sub_4edb40_find_substring(strings: &[&str], needle: Option<&str>) -> i32 {
    let Some(needle) = needle else {
        return -1;
    };
    for (i, text) in strings.iter().enumerate() {
        if text.contains(needle) {
            return i as i32;
        }
    }
    -1
}

/// `sub_4EDBA0`: if bit 0 of byte +12 is set return 3; otherwise return 7 and
/// log when bit 0 of byte +28 is clear.
pub fn sub_4edba0_status(flag_12: u8, flag_28: u8) -> (u32, bool) {
    if flag_12 & 1 != 0 {
        return (3, false);
    }
    let logged = flag_28 & 1 == 0;
    (7, logged)
}

/// `sub_4EF080`: when `count != 0`, copy two `12 * count`-byte blocks inside
/// the buffer (retail offsets are relative to +8248) and return the allocation
/// size `4 * count`.  Returns `None` for count 0 or out-of-range slices.
#[allow(clippy::too_many_arguments)]
pub fn sub_4ef080_compact(
    count: u32,
    first_src: usize,
    first_dst: usize,
    second_src: usize,
    second_dst: usize,
    buffer: &mut [u8],
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let bytes = count as usize * 12;
    let in_range = |start: usize| {
        start
            .checked_add(bytes)
            .is_some_and(|end| end <= buffer.len())
    };
    if !(in_range(first_src) && in_range(first_dst) && in_range(second_src) && in_range(second_dst))
    {
        return None;
    }
    buffer.copy_within(first_src..first_src + bytes, first_dst);
    buffer.copy_within(second_src..second_src + bytes, second_dst);
    Some(count as usize * 4)
}

/// `sub_4F13E0`: start from float `65535.0` (`0x477FFF00`) and keep the
/// smallest of `count` costs; the comparison is done as `f64` like the retail
/// x87 code.
pub fn sub_4f13e0_min(count: usize, mut cost: impl FnMut(usize) -> f32) -> f32 {
    let mut best = 65535.0_f32;
    for i in 0..count {
        let value = cost(i);
        if f64::from(value) < f64::from(best) {
            best = value;
        }
    }
    best
}

// ---------------------------------------------------------------------------
// Per-frame tables, predicates and vector maths (0x4F2110 .. 0x4FABF0)
// ---------------------------------------------------------------------------

/// `sub_4F2110`: scan indices 1..limit; for every word equal to 2 run the
/// reset callback and store 1.  Always returns the final index.
pub fn sub_4f2110_reset(words: &mut [u16], limit: i32, mut on_two: impl FnMut(usize)) -> i32 {
    let mut i = 1;
    loop {
        if i >= limit {
            return i;
        }
        let index = i as usize;
        if index < words.len() && words[index] == 2 {
            on_two(index);
            words[index] = 1;
        }
        i += 1;
    }
}

/// `sub_4F2EA0`: return `sub_4E5530(&dword_824444) <= 0`.
pub fn sub_4f2ea0_is_empty(pending: i32) -> bool {
    pending <= 0
}

/// `sub_4F3BF0`: after the external `sub_439FE0` probe succeeds, copy the
/// three source dwords (+2,+3,+4) to (+57,+58,+59) only when an object exists,
/// its flag byte low 5 bits are neither 0 nor 14, and field +81 is zero.
/// Returns the copied triple, or `None` when no copy happened.
pub fn sub_4f3bf0_commit(
    probe_nonzero: bool,
    has_object: bool,
    object_flag_byte: u8,
    field_81: u32,
    source: [u32; 3],
) -> Option<[u32; 3]> {
    if !probe_nonzero {
        return None;
    }
    let flag_byte = if has_object { object_flag_byte } else { 1 };
    let low_bits = flag_byte & 0x1F;
    if has_object && low_bits != 0 && low_bits != 14 && field_81 == 0 {
        Some(source)
    } else {
        None
    }
}

/// `sub_4F3DD0`: the signed dword at +180 is compared with `0x3DCCCCCD`
/// (`0.1f`).  At or below the threshold the function returns the float
/// `-32000.0` (`0xC6FA0000`) without calling the distance routine.
pub fn sub_4f3dd0_distance(threshold_bits: i32, computed: impl FnOnce() -> f32) -> f32 {
    if threshold_bits <= 0x3DCC_CCCD_i32 {
        -32000.0
    } else {
        computed()
    }
}

/// The clamp bounds read from `flt_59A531` / `flt_59A52D`.
pub const SUB_4F5F20_LOW: f32 = f32::from_bits(0xC019_999A);
pub const SUB_4F5F20_HIGH: f32 = f32::from_bits(0x4019_999A);

fn clamp_sub_4f5f20(value: f32) -> f32 {
    if value >= SUB_4F5F20_LOW {
        if value > SUB_4F5F20_HIGH {
            SUB_4F5F20_HIGH
        } else {
            value
        }
    } else {
        SUB_4F5F20_LOW
    }
}

/// `sub_4F5F20`: clamp the three floats at object offsets 22, 23 and 24 to
/// the range `[-2.4, 2.4]` using exactly the retail comparison order (a NaN
/// therefore becomes the lower bound, and `-0.0` is preserved).
pub fn sub_4f5f20_clamp_triplet(values: &mut [f32; 3]) {
    for value in values {
        *value = clamp_sub_4f5f20(*value);
    }
}

/// `sub_4F67D0`: dot product of `(object_point - table_point)` with the table
/// point.  The table has a stride of 84 bytes (`0x54`) and the point is at
/// table + index * 84; the object coordinates are at +8,+12,+16 and the index
/// at +248.  Its `sub_5470C0` dot evaluates z, y, x in that order.
pub fn sub_4f67d0_table_dot(object_point: [f32; 3], table_point: [f32; 3]) -> f64 {
    let delta = [
        object_point[0] - table_point[0],
        object_point[1] - table_point[1],
        object_point[2] - table_point[2],
    ];
    retail_dot3(delta, table_point)
}

/// `sub_4FABF0`: after a successful registry query, replace every `/` (47)
/// before the terminating NUL with `\` (92).  Returns true when a NUL was
/// found (the retail function always returns 1 after a successful query).
pub fn sub_4fabf0_normalize_path(buffer: &mut [u8]) -> bool {
    for byte in buffer.iter_mut() {
        if *byte == 0 {
            return true;
        }
        if *byte == b'/' {
            *byte = b'\\';
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_486a50_strips_path_and_first_extension() {
        assert_eq!(
            sub_486a50_basename_without_extension(r"C:\Saves\Player.One.gst"),
            "Player"
        );
        assert_eq!(
            sub_486a50_basename_without_extension(r"C:\Saves\Player.One.gst"),
            "Player"
        );
        assert_eq!(sub_486a50_basename_without_extension("a.b.c"), "a");
        assert_eq!(sub_486a50_basename_without_extension("noext"), "noext");
        assert_eq!(
            sub_486a50_basename_without_extension(r"dir.with.dot\name"),
            "name"
        );
        assert_eq!(sub_486a50_basename_without_extension(""), "");
    }

    #[test]
    fn sub_486b00_and_4b_or_hex_flag_into_existing_bits() {
        let mut target = 0x10u32;
        assert!(sub_486b00_or_hex_flag(&mut target, "0x1"));
        assert_eq!(target, 0x11);
        assert!(sub_486b00_or_hex_flag(&mut target, "0x100"));
        assert_eq!(target, 0x111);
        assert!(!sub_486b00_or_hex_flag(&mut target, "0xZZ"));
        assert!(!sub_486b00_or_hex_flag(&mut target, "0x"));
        assert!(!sub_486b00_or_hex_flag(&mut target, "10"));
        assert_eq!(target, 0x111);
        let mut wrapper = 0u32;
        assert_eq!(sub_486bb0_or_hex_flag(&mut wrapper, "0x80"), 0);
        assert_eq!(wrapper, 0x80);
    }

    #[test]
    fn sub_486be0_copies_the_object_and_the_saved_state() {
        let mut destination = 0xDEAD_BEEFu32;
        let (ret, saved) = sub_486be0_copy_state(&mut destination, 0x1122_3344, 0xA5A5_0001);
        assert_eq!(destination, 0x1122_3344);
        assert_eq!(ret, 1);
        assert_eq!(saved, 0xA5A5_0001);
    }

    #[test]
    fn six_global_scalers_use_the_same_0_01f_constant() {
        assert_eq!(f32::from_bits(0x3C23_D70A), 0.01_f32);
        assert_eq!(0.01_f32.to_bits(), 0x3C23_D70A);
        let one_hundredth = f64::from(0.01_f32);
        assert_eq!(sub_486eb0_scale(1), one_hundredth);
        assert_eq!(sub_486ef0_scale(1), one_hundredth);
        assert_eq!(sub_486f30_scale(1), one_hundredth);
        assert_eq!(sub_486f70_scale(1), one_hundredth);
        assert_eq!(sub_486fb0_scale(1), one_hundredth);
        assert_eq!(sub_486ff0_scale(1), one_hundredth);
        assert_eq!(sub_486eb0_scale(0), 0.0);
        assert_eq!(sub_486ef0_scale(100), 100.0 * one_hundredth);
        assert_eq!(sub_486f30_scale(100), 100.0 * one_hundredth);
        assert_eq!(sub_486f70_scale(100), 100.0 * one_hundredth);
        assert_eq!(sub_486fb0_scale(100), 100.0 * one_hundredth);
        assert_eq!(sub_486ff0_scale(100), 100.0 * one_hundredth);
        assert!(sub_486eb0_scale(100) < 1.0);
        assert!(sub_486eb0_scale(101) > 1.0);
    }

    #[test]
    fn sub_4883e0_finds_only_within_the_count_and_guard() {
        let table = [2, 1, 0];
        assert_eq!(sub_4883e0_find_index(3, &table, 1), 1);
        assert_eq!(sub_4883e0_find_index(3, &table, 0), 2);
        assert_eq!(sub_4883e0_find_index(3, &table, 2), 0);
        assert_eq!(sub_4883e0_find_index(3, &table, 3), -1);
        assert_eq!(sub_4883e0_find_index(3, &table, -1), -1);
        assert_eq!(sub_4883e0_find_index(2, &table, 2), -1);
        assert_eq!(sub_4883e0_find_index(2, &table, 1), 1);
        assert_eq!(sub_4883e0_find_index(0, &table, -1), -1);
    }

    #[test]
    fn sub_48e060_and_sub_48e0a0_select_mode_four_values() {
        assert_eq!(sub_48e060_field88(4, 0x1111, 0x2222), (0x2222, 0));
        for mode in [0, 1, 2, 3, 5, 17] {
            assert_eq!(sub_48e060_field88(mode, 0x1111, 0x2222), (0x1111, 0));
        }

        let mut first = 0xFFu8;
        let mut second = 0x81u8;
        assert_eq!(sub_48e0a0_adjust_flags(3, &mut first, &mut second), 0);
        assert_eq!(first, 0x7E);
        assert_eq!(second, 0x00);
        assert_eq!(sub_48e0a0_adjust_flags(4, &mut first, &mut second), 0);
        assert_eq!(first, 0xFF);
        assert_eq!(second, 0x81);
        assert_eq!(sub_48e0a0_adjust_flags(4, &mut first, &mut second), 0);
        assert_eq!(first, 0xFF);
        assert_eq!(second, 0x81);
    }

    #[test]
    fn sub_48e910_48e9f0_48eb30_count_leading_successes() {
        let mut seen = Vec::new();
        let count = sub_48e910_count(|index| {
            seen.push(index);
            if index < 3 {
                index * 10
            } else {
                -1
            }
        });
        assert_eq!(count, 3);
        assert_eq!(seen, vec![0, 1, 2, 3]);
        assert_eq!(sub_48e910_count(|_| -1), 0);

        assert_eq!(sub_48e9f0_count(|index| index < 5), 5);
        assert_eq!(sub_48e9f0_count(|_| false), 0);
        assert_eq!(sub_48eb30_count(|index| index < 2), 2);
        assert_eq!(sub_48eb30_count(|_| false), 0);
    }

    #[test]
    fn sub_48f100_shift_is_bit_one_test_and_enter_sets_the_flag() {
        for word in [0x0000u16, 0x0001, 0x0002, 0x0003, 0x8000, 0xFFFF] {
            assert_eq!(sub_48f100_bit_one_clear(word), word & 2 == 0);
        }
        let raw = (0x0002u16 << 14) as i16 >> 15;
        assert_eq!(raw, -1);
        let raw_clear = (0x0001u16 << 14) as i16 >> 15;
        assert_eq!(raw_clear, 0);

        let mut state = 0u16;
        assert_eq!(sub_48f100_enter(&mut state, true, true), (true, true, true));
        assert_eq!(state, 2);
        assert_eq!(
            sub_48f100_enter(&mut state, true, true),
            (false, false, false)
        );
        assert_eq!(state, 2);
        let mut state_high = 0x8000u16;
        assert_eq!(
            sub_48f100_enter(&mut state_high, false, false),
            (true, false, false)
        );
        assert_eq!(state_high, 0x8002);
    }

    #[test]
    fn sub_48fa30_enable_mode_logic_and_flag_preservation() {
        let forced = sub_48fa30_enable(1, false, false, 0x55, 0xAA, 0x00);
        assert_eq!(forced.field_88, 0x55);
        assert_eq!(forced.first_flags, 0xAB);
        assert_eq!(forced.second_flags, 0x01);
        assert!(forced.enabled);
        let forced2 = sub_48fa30_enable(2, false, false, 7, 0x02, 0x02);
        assert!(forced2.enabled);
        assert_eq!((forced2.first_flags, forced2.second_flags), (0x03, 0x03));

        let two_player_on = sub_48fa30_enable(3, true, true, 9, 0xFE, 0x00);
        assert!(two_player_on.enabled);
        assert_eq!(two_player_on.field_88, 9);
        assert_eq!(
            (two_player_on.first_flags, two_player_on.second_flags),
            (0xFF, 0x01)
        );
        let two_player_off = sub_48fa30_enable(3, true, false, 9, 0xFF, 0xFF);
        assert!(!two_player_off.enabled);
        assert_eq!(
            (two_player_off.first_flags, two_player_off.second_flags),
            (0xFE, 0xFE)
        );
        let single = sub_48fa30_enable(3, false, true, 9, 0xFD, 0xFD);
        assert!(!single.enabled);
        assert_eq!((single.first_flags, single.second_flags), (0xFC, 0xFC));
    }

    #[test]
    fn sub_4925b0_history_shift_only_for_other_protocols() {
        let mut current: [i32; 20] = std::array::from_fn(|i| i as i32);
        let mut previous = [0i32; 20];
        previous[19] = 0x7777;
        assert_eq!(sub_4925b0_record("ipx", 99, &mut current, &mut previous), 0);
        assert_eq!(current[0], 0);
        assert_eq!(&previous[..19], &[0i32; 19][..]);
        assert_eq!(previous[19], 0x7777);
        assert_eq!(
            sub_4925b0_record("rnethost", 99, &mut current, &mut previous),
            0
        );
        assert_eq!(current[0], 0);
        assert_eq!(
            sub_4925b0_record("IPX", 99, &mut current, &mut previous),
            99
        );
        assert_eq!(current[0], 99);
        for i in 0..=18 {
            assert_eq!(previous[i], i as i32);
        }
        assert_eq!(previous[19], 0x7777);
        assert_eq!(current[1], 1);
    }

    #[test]
    fn sub_49a940_remaps_after_sort_permutation() {
        // qsort(v2, count, sub_49A710, 4) sorts the local array of slot
        // pointers; the asm loop writes word_72B3F4[sorted_pos] =
        // original_slot_index.  The value is copied, not inverted.
        let (map, count) = sub_49a940_remap_slots(4, &[2, 0, 3, 1]);
        assert_eq!(count, 4);
        assert_eq!(map, vec![2, 0, 3, 1, -1, -1, -1, -1, -1, -1]);
        let (identity, _) = sub_49a940_remap_slots(3, &[0, 1, 2]);
        assert_eq!(&identity[..3], &[0, 1, 2]);
        let (empty, _) = sub_49a940_remap_slots(0, &[]);
        assert_eq!(empty, vec![-1; 10]);

        // pairfinal tick 559 (also the other four dumps): dword_72B3E8
        // count=10, stride 804, first dwords at 0x52FE844+804*i are
        // [4,8,1,0,9,5,6,7,3,2] (a permutation).  word_72B3F4[0..10] is
        // still zero and dword_72B408=0, i.e. the function has not run since
        // the table was cleared.  A real run writes the slot indices
        // themselves into sorted positions (never the inverse mapping).
        let dumped_original_at_sorted_pos = [4i32, 8, 1, 0, 9, 5, 6, 7, 3, 2];
        let (predicted, count) = sub_49a940_remap_slots(10, &dumped_original_at_sorted_pos);
        assert_eq!(count, 10);
        assert_eq!(predicted, dumped_original_at_sorted_pos.to_vec());
        assert_eq!(predicted.iter().sum::<i32>(), 45);
        let mut sorted = predicted.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn sub_49aac0_capacity_and_tail_limit() {
        assert!(sub_49aac0_allows(9, 1000, Some(0)));
        assert!(sub_49aac0_allows(10, 1000, None));
        assert!(sub_49aac0_allows(10, 99, Some(100)));
        assert!(!sub_49aac0_allows(10, 100, Some(100)));
        assert!(!sub_49aac0_allows(20, 101, Some(100)));
        assert!(sub_49aac0_allows(10, -1, Some(0)));
    }

    #[test]
    fn sub_49dc10_saves_mode_and_writes_only_in_low_mode() {
        let mut mode = 5u32;
        let mut table = [0u32; 4];
        let mut flushes = 0;
        let old = sub_49dc10_with_mode(0x1234, 0, 2, &mut table, &mut mode, || flushes += 1);
        assert_eq!(old, 5);
        assert_eq!(mode, 5);
        assert_eq!(table, [0, 0, 0x1234, 0]);
        assert_eq!(flushes, 1);

        let mut mode = 7u32;
        let mut table = [0u32; 4];
        let mut flushes = 0;
        let old = sub_49dc10_with_mode(0x1234, 1, 2, &mut table, &mut mode, || flushes += 1);
        assert_eq!(old, 7);
        assert_eq!(mode, 7);
        assert_eq!(table, [0; 4]);
        assert_eq!(flushes, 0);
    }

    #[test]
    fn sub_4a7740_and_sub_4a7700_layout_formulas() {
        let (dword_104, layout) = sub_4a7740_apply(0xABC, 9, 100, 50);
        assert_eq!(dword_104, 0xABC);
        assert_eq!(
            layout,
            Sub4a7a60Layout {
                word_22: 27,
                word_20: 90,
                word_19: 50,
                word_21: 30,
            }
        );
        let (dword_104, layout) = sub_4a7700_layout(0xABC, 3, 100, 50, 20);
        assert_eq!(dword_104, 0xABC);
        assert_eq!(layout.word_22, 53);
        assert_eq!(layout.word_20, 80);
        assert_eq!(layout.word_19, 67);
        assert_eq!(layout.word_21, 20);
    }

    #[test]
    fn sub_4a8de0_alloc_defaults_hint_and_uses_high_word() {
        let mut state = 9u16;
        let mut hint = 0u16;
        let mut buffer = 0xDEADu32;
        let mut requested = 0usize;
        let handle = sub_4a8de0_alloc(&mut state, &mut hint, 0x0003_0000, &mut buffer, |size| {
            requested = size;
            0x5000
        });
        assert_eq!(state, 0);
        assert_eq!(hint, 11);
        assert_eq!(requested, 4);
        assert_eq!(buffer, 0x5000);
        assert_eq!(handle, 0x5000);

        let mut state = 5u16;
        let mut hint = 7u16;
        let mut buffer = 0u32;
        let handle = sub_4a8de0_alloc(&mut state, &mut hint, 0, &mut buffer, |size| {
            assert_eq!(size, 1);
            0
        });
        assert_eq!(hint, 7);
        assert_eq!(handle, 0);
        assert_eq!(buffer, 0);
    }

    #[test]
    fn sub_4a8e40_and_sub_4a6280_release_only_when_nonzero() {
        let mut state = 4u16;
        let mut buffer = 0x1234u32;
        let mut releases = 0;
        assert!(sub_4a8e40_free(&mut state, &mut buffer, || releases += 1));
        assert_eq!((state, buffer, releases), (0, 0, 1));
        let mut state = 4u16;
        let mut buffer = 0u32;
        assert!(!sub_4a8e40_free(&mut state, &mut buffer, || releases += 1));
        assert_eq!((state, buffer, releases), (0, 0, 1));

        let mut word = 0x20u16;
        assert!(sub_4a6280_release(&mut word, || releases += 1));
        assert_eq!((word, releases), (0, 2));
        assert!(!sub_4a6280_release(&mut word, || releases += 1));
        assert_eq!((word, releases), (0, 2));
    }

    #[test]
    fn sub_4ab210_and_sub_4af1b0_layout_arithmetic() {
        assert_eq!(
            sub_4ab210_layout(10, 20, 40),
            MenuItemLayout {
                word_40: 10,
                word_38: 20,
                word_44: 29,
                word_42: 40,
            }
        );
        assert_eq!(
            sub_4af1b0_layout(10, 20, false, 50),
            MenuItemLayout {
                word_40: 10,
                word_38: 20,
                word_44: 29,
                word_42: 69,
            }
        );
        assert_eq!(
            sub_4af1b0_layout(10, 20, true, 50),
            MenuItemLayout {
                word_40: 70,
                word_38: 20,
                word_44: 29,
                word_42: 69,
            }
        );
    }

    #[test]
    fn sub_4b3090_zeros_field_and_sub_4b7040_copies_table_entry() {
        let mut releases = 0;
        let mut buffer = 0x99u32;
        sub_4b3090_release(&mut buffer, || releases += 1);
        assert_eq!((buffer, releases), (0, 1));
        sub_4b3090_release(&mut buffer, || releases += 1);
        assert_eq!((buffer, releases), (0, 1));

        let table = ["alpha", "beta"];
        let mut out = String::from("stale");
        assert!(sub_4b7040_format(1, &table, &mut out));
        assert_eq!(out, "beta");
        assert!(sub_4b7040_format(0, &table, &mut out));
        assert_eq!(out, "alpha");
        assert!(!sub_4b7040_format(2, &table, &mut out));
        assert_eq!(out, "alpha");
    }

    #[test]
    fn sub_4b9290_scales_and_truncates_toward_zero() {
        assert_eq!(sub_4b9290_scaled(7, 0.5), 3);
        assert_eq!(sub_4b9290_scaled(-7, 0.5), -3);
        assert_eq!(sub_4b9290_scaled(3, 1.5), 4);
        assert_eq!(sub_4b9290_scaled(0, -1.0), 0);
        assert_eq!(0.5_f32.to_bits(), 0x3F00_0000);
        assert_eq!(sub_4b9290_scaled(100, f32::from_bits(0x3DCC_CCCD)), 10);
    }

    #[test]
    fn sub_4bfc50_reset_dispatches_state_14_and_returns_a1() {
        let mut seen = (0u32, 0u32);
        let (ret, globals) = sub_4bfc50_reset(0x4242, |state, arg| seen = (state, arg));
        assert_eq!(seen, (0xE, 0));
        assert_eq!(ret, 0x4242);
        assert_eq!(globals, [-1, 0]);
    }

    #[test]
    fn sub_4c1f70_and_sub_4c1fe0_file_time_fallbacks() {
        assert_eq!(sub_4c1f70_last_write(true, 123, 999), 123);
        assert_eq!(sub_4c1f70_last_write(false, 123, 999), 999);

        assert!(sub_4c1fe0_is_older(Some(2), Some(3), 0));
        assert!(!sub_4c1fe0_is_older(Some(3), Some(2), 0));
        assert!(!sub_4c1fe0_is_older(Some(3), Some(3), 0));
        assert!(sub_4c1fe0_is_older(None, Some(100), 99));
        assert!(!sub_4c1fe0_is_older(None, Some(99), 99));
        assert!(!sub_4c1fe0_is_older(None, None, 99));
        assert!(sub_4c1fe0_is_older(Some(98), None, 99));
    }

    #[test]
    fn sub_4c33c0_and_sub_4c4060_store_the_retail_constants() {
        let init33 = sub_4c33c0_init([11, 22, 33]);
        assert_eq!(init33.field_5, 0x3D83_FC55);
        assert_eq!(init33.field_6, 0);
        assert_eq!(init33.field_8, 1);
        assert_eq!(init33.field_9, 0);
        assert_eq!(init33.out_22, 11);
        assert_eq!(init33.out_23, 22);
        assert_eq!(init33.out_24, 33);
        assert_eq!(init33.out_25, 0);
        assert_eq!(
            init33.matrix_bits,
            [
                0x3F80_0000,
                0,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000
            ]
        );

        let init40 = sub_4c4060_init(0x77);
        assert_eq!(init40.byte_0, 0);
        assert_eq!(init40.field_20, 0x77);
        assert_eq!(init40.field_24, 0);
        assert_eq!(init40.field_28, 4);
        assert_eq!(init40.field_32, 1);
        assert_eq!(init40.field_56, 0);
        assert_eq!(init40.field_88_bits, 0);
        assert_eq!(init40.field_92, 0);
        assert_eq!(init40.field_96_bits, 0);
        assert_eq!(init40.field_100, 0);
        assert_eq!(init40.matrix_bits, init33.matrix_bits);
        let first = f32::from_bits(init40.matrix_bits[0]);
        let zero = f32::from_bits(init40.matrix_bits[1]);
        assert_eq!((first, zero), (1.0, 0.0));
    }

    #[test]
    fn sub_4c62f0_and_sub_4c66b0_gate_and_size() {
        assert!(sub_4c62f0_should_trigger(true, 0, 0, true));
        assert!(sub_4c62f0_should_trigger(true, 0, 3, true));
        assert!(sub_4c62f0_should_trigger(true, 0, 5, true));
        for mode in [1, 2, 4] {
            assert!(!sub_4c62f0_should_trigger(true, 0, mode, true));
        }
        assert!(!sub_4c62f0_should_trigger(true, 1, 3, true));
        assert!(!sub_4c62f0_should_trigger(false, 0, 3, true));
        assert!(!sub_4c62f0_should_trigger(true, 0, 3, false));

        assert_eq!(sub_4c66b0_write_plan(false, 0, 17), None);
        assert_eq!(sub_4c66b0_write_plan(true, 0, 17), Some((17, 6312)));
        assert_eq!(sub_4c66b0_write_plan(true, 1, -5), Some((-5, 6330)));
        assert_eq!(sub_4c66b0_write_plan(true, 100, 0), Some((0, 8112)));
    }

    #[test]
    fn sub_4d1bc0_edge_callbacks_and_force_override() {
        let mut on = 0;
        let mut off = 0;
        assert!(sub_4d1bc0_transition(
            true,
            false,
            false,
            || on += 1,
            || off += 1
        ));
        assert_eq!((on, off), (0, 0));
        assert!(sub_4d1bc0_transition(
            false,
            true,
            false,
            || on += 1,
            || off += 1
        ));
        assert_eq!((on, off), (1, 0));
        assert!(sub_4d1bc0_transition(
            false,
            true,
            true,
            || on += 1,
            || off += 1
        ));
        assert_eq!((on, off), (1, 0));
        assert!(!sub_4d1bc0_transition(
            false,
            false,
            true,
            || on += 1,
            || off += 1
        ));
        assert_eq!((on, off), (1, 1));
        assert!(!sub_4d1bc0_transition(
            false,
            false,
            false,
            || on += 1,
            || off += 1
        ));
        assert_eq!((on, off), (1, 1));
    }

    #[test]
    fn sub_4ebdd0_dispatches_only_nonzero_field_44() {
        let mut got = 0u32;
        assert!(sub_4ebdd0_dispatch(0x1234, |value| got = value));
        assert_eq!(got, 0x1234);
        assert!(!sub_4ebdd0_dispatch(0, |value| got = value));
        assert_eq!(got, 0x1234);
    }

    #[test]
    fn sub_4ec460_removes_first_matching_record_and_decrements_count() {
        let mut entries = vec![[1u32, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        let mut count_dwords = 12i32;
        assert_eq!(
            sub_4ec460_remove(&mut entries, &mut count_dwords, [5, 6, 7, 8]),
            Some(1)
        );
        assert_eq!(entries, vec![[1u32, 2, 3, 4], [9, 10, 11, 12]]);
        assert_eq!(count_dwords, 8);
        assert_eq!(
            sub_4ec460_remove(&mut entries, &mut count_dwords, [5, 6, 7, 8]),
            None
        );
        assert_eq!(count_dwords, 8);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            sub_4ec460_remove(&mut entries, &mut count_dwords, [9, 10, 11, 12]),
            Some(1)
        );
        assert_eq!(entries, vec![[1u32, 2, 3, 4]]);
        assert_eq!(count_dwords, 4);
    }

    #[test]
    fn sub_4edb40_substring_lookup_uses_first_match_and_null_needle() {
        let strings = ["alpha.trn", "beta.gst", "gamma.trn"];
        assert_eq!(sub_4edb40_find_substring(&strings, Some("trn")), 0);
        assert_eq!(sub_4edb40_find_substring(&strings, Some("gst")), 1);
        assert_eq!(sub_4edb40_find_substring(&strings, Some("zzz")), -1);
        assert_eq!(sub_4edb40_find_substring(&strings, Some("")), 0);
        assert_eq!(sub_4edb40_find_substring(&strings, None), -1);
        assert_eq!(sub_4edb40_find_substring(&[], Some("x")), -1);
    }

    #[test]
    fn sub_4edba0_returns_3_or_7_from_flag_bits() {
        assert_eq!(sub_4edba0_status(1, 0), (3, false));
        assert_eq!(sub_4edba0_status(0xFF, 0xFF), (3, false));
        assert_eq!(sub_4edba0_status(0, 1), (7, false));
        assert_eq!(sub_4edba0_status(2, 3), (7, false));
        assert_eq!(sub_4edba0_status(0, 0), (7, true));
        assert_eq!(sub_4edba0_status(2, 2), (7, true));
    }

    #[test]
    fn sub_4ef080_moves_two_blocks_and_returns_allocation_size() {
        let mut buffer: Vec<u8> = (0..48).collect();
        assert_eq!(sub_4ef080_compact(1, 0, 12, 24, 36, &mut buffer), Some(4));
        assert_eq!(&buffer[12..24], &(0u8..12).collect::<Vec<_>>()[..]);
        assert_eq!(&buffer[36..48], &(24u8..36).collect::<Vec<_>>()[..]);
        assert_eq!(buffer[0], 0);
        assert_eq!(buffer[24], 24);
        let before = buffer.clone();
        assert_eq!(sub_4ef080_compact(0, 0, 1, 2, 3, &mut buffer), None);
        assert_eq!(buffer, before);
        assert_eq!(sub_4ef080_compact(2, 5, 0, 0, 0, &mut buffer), Some(8));
        assert_eq!(sub_4ef080_compact(1, 40, 0, 0, 0, &mut buffer), None);
    }

    #[test]
    fn sub_4f13e0_min_starts_at_65535_and_uses_f64_compare() {
        assert_eq!(65535.0_f32.to_bits(), 0x477F_FF00);
        assert_eq!(sub_4f13e0_min(0, |_| 1.0).to_bits(), 0x477F_FF00);
        assert_eq!(sub_4f13e0_min(3, |i| [10.0, 3.5, 8.0][i]), 3.5);
        assert_eq!(sub_4f13e0_min(2, |_| 70000.0), 65535.0);
        assert_eq!(sub_4f13e0_min(1, |_| 65535.0), 65535.0);
        assert_eq!(sub_4f13e0_min(2, |i| [f32::NAN, 4.0][i]), 4.0);
    }

    #[test]
    fn sub_4f2110_resets_two_words_and_returns_limit() {
        let mut words = [9u16, 2, 1, 2, 3];
        let mut hits = Vec::new();
        assert_eq!(sub_4f2110_reset(&mut words, 4, |i| hits.push(i)), 4);
        assert_eq!(&words, &[9, 1, 1, 1, 3]);
        assert_eq!(hits, vec![1, 3]);
        hits.clear();
        assert_eq!(sub_4f2110_reset(&mut words, 4, |i| hits.push(i)), 4);
        assert!(hits.is_empty());
        assert_eq!(sub_4f2110_reset(&mut words, 1, |i| hits.push(i)), 1);
        assert!(hits.is_empty());
    }

    #[test]
    fn sub_4f2ea0_compares_against_zero() {
        assert!(sub_4f2ea0_is_empty(-1));
        assert!(sub_4f2ea0_is_empty(0));
        assert!(!sub_4f2ea0_is_empty(1));
        assert!(sub_4f2ea0_is_empty(i32::MIN));
    }

    #[test]
    fn sub_4f3bf0_commit_conditions_and_copy() {
        let source = [0xAAu32, 0xBB, 0xCC];
        assert_eq!(sub_4f3bf0_commit(false, true, 1, 0, source), None);
        assert_eq!(sub_4f3bf0_commit(true, false, 1, 0, source), None);
        assert_eq!(sub_4f3bf0_commit(true, true, 0, 0, source), None);
        assert_eq!(sub_4f3bf0_commit(true, true, 14, 0, source), None);
        assert_eq!(sub_4f3bf0_commit(true, true, 0xE0, 0, source), None);
        assert_eq!(sub_4f3bf0_commit(true, true, 1, 1, source), None);
        assert_eq!(sub_4f3bf0_commit(true, true, 1, 0, source), Some(source));
        assert_eq!(sub_4f3bf0_commit(true, true, 0x0F, 0, source), Some(source));
        assert_eq!(sub_4f3bf0_commit(true, true, 0x1F, 0, source), Some(source));
        assert_eq!(sub_4f3bf0_commit(true, true, 0xE1, 0, source), Some(source));
    }

    #[test]
    fn sub_4f3dd0_threshold_bits_and_far_sentinel() {
        assert_eq!(0.1_f32.to_bits() as i32, 0x3DCC_CCCD);
        assert_eq!((-32000.0_f32).to_bits(), 0xC6FA_0000);
        let mut called = 0;
        let at = sub_4f3dd0_distance(0x3DCC_CCCD, || {
            called += 1;
            5.0
        });
        assert_eq!(at, -32000.0);
        assert_eq!(called, 0);
        assert_eq!(sub_4f3dd0_distance(0x3DCC_CCCC, || 5.0), -32000.0);
        let above = sub_4f3dd0_distance(0x3DCC_CCCE, || {
            called += 1;
            5.25
        });
        assert_eq!(above, 5.25);
        assert_eq!(called, 1);
        assert_eq!(sub_4f3dd0_distance(i32::MAX, || 0.0), 0.0);
    }

    #[test]
    fn sub_4f5f20_clamps_with_retail_bounds_and_comparison_order() {
        assert_eq!(SUB_4F5F20_LOW.to_bits(), 0xC019_999A);
        assert_eq!(SUB_4F5F20_HIGH.to_bits(), 0x4019_999A);
        let mut values = [3.0_f32, -3.0, 1.25];
        sub_4f5f20_clamp_triplet(&mut values);
        assert_eq!(
            values.map(f32::to_bits),
            [0x4019_999A, 0xC019_999A, 1.25_f32.to_bits()]
        );
        let mut boundaries = [SUB_4F5F20_LOW, SUB_4F5F20_HIGH, -0.0_f32];
        sub_4f5f20_clamp_triplet(&mut boundaries);
        assert_eq!(boundaries[0], SUB_4F5F20_LOW);
        assert_eq!(boundaries[1], SUB_4F5F20_HIGH);
        assert_eq!(boundaries[2].to_bits(), (-0.0_f32).to_bits());
        let mut triplet = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
        sub_4f5f20_clamp_triplet(&mut triplet);
        assert_eq!(triplet[0].to_bits(), SUB_4F5F20_LOW.to_bits());
        assert_eq!(triplet[1].to_bits(), SUB_4F5F20_HIGH.to_bits());
        assert_eq!(triplet[2].to_bits(), SUB_4F5F20_LOW.to_bits());
    }

    #[test]
    fn sub_4f67d0_table_dot_uses_delta_and_retail_dot_order() {
        assert_eq!(sub_4f67d0_table_dot([2.0, 4.0, 6.0], [2.0, 4.0, 6.0]), 0.0);
        assert_eq!(
            sub_4f67d0_table_dot([1.0, 2.0, 3.0], [2.0, 4.0, 6.0]),
            -28.0
        );
        assert_eq!(sub_4f67d0_table_dot([3.0, 6.0, 9.0], [2.0, 4.0, 6.0]), 28.0);
        assert_eq!(sub_4f67d0_table_dot([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]), -3.0);
        let a = [1.0_f32, 2.0, 3.0];
        let b = [4.0_f32, 5.0, 6.0];
        assert_eq!(
            sub_4f67d0_table_dot(a, b),
            retail_dot3([-3.0, -3.0, -3.0], b)
        );
    }

    #[test]
    fn sub_4fabf0_turns_forward_slashes_into_backslashes_until_nul() {
        let mut path = *b"C:/Saves/user/file.gst\0TAIL";
        assert!(sub_4fabf0_normalize_path(&mut path));
        assert_eq!(&path[..23], b"C:\\Saves\\user\\file.gst\0");
        assert_eq!(&path[23..], b"TAIL");
        let mut already = *b"C:\\ok\0";
        let before = already;
        assert!(sub_4fabf0_normalize_path(&mut already));
        assert_eq!(already, before);
        let mut empty = [0u8; 1];
        assert!(sub_4fabf0_normalize_path(&mut empty));
        let mut unterminated = *b"a/b";
        assert!(!sub_4fabf0_normalize_path(&mut unterminated));
        assert_eq!(unterminated, *b"a\\b");
        let mut slashes = *b"///\0";
        assert!(sub_4fabf0_normalize_path(&mut slashes));
        assert_eq!(&slashes[..4], b"\\\\\\\0");
    }
}
