//! Alignment batch 180: retail 4.50 functions in `0x00480000..0x00500000`.
//!
//! Each item restates one `re/decompiled/all/*.c` body as safe Rust.  The
//! tests pin the literal constants taken from the decompiled functions and,
//! where useful, the corresponding values observed in
//! `build/rdc/pairfinal.full.bin` (read through its ranges map).
//! Functions that keep a callback behind a closure abstraction only claim the
//! locally verified arithmetic/packing/control-flow part in the ledger.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Save-path builders
// ---------------------------------------------------------------------------

fn save_path(prefix: &str, stem: &str, extension: &str) -> String {
    format!("{prefix}Saves\\{stem}.{extension}")
}

/// `sub_485390`: `sprintf("%sSaves\\%s.kot", prefix, stem)` followed by the
/// existence test `sub_547DE0(path) != 0`.
pub fn sub_485390_save_kot_path(
    prefix: &str,
    stem: &str,
    exists: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = save_path(prefix, stem, "kot");
    let found = exists(&path);
    (path, found)
}

/// `sub_4855F0`: format suffix from `aGst` (dump `0x59620F` = `"gst"`).
pub fn sub_4855f0_save_gst_path(
    prefix: &str,
    stem: &str,
    exists: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = save_path(prefix, stem, "gst");
    let found = exists(&path);
    (path, found)
}

/// `sub_485860`: format suffix from `aTrn` (dump `0x59624F` = `"trn"`).
pub fn sub_485860_save_trn_path(
    prefix: &str,
    stem: &str,
    exists: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = save_path(prefix, stem, "trn");
    let found = exists(&path);
    (path, found)
}

/// `sub_485A20`: format suffix from `aRp4_0` (dump `0x59629F` = `"rp4"`).
pub fn sub_485a20_save_rp4_path(
    prefix: &str,
    stem: &str,
    exists: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = save_path(prefix, stem, "rp4");
    let found = exists(&path);
    (path, found)
}

// ---------------------------------------------------------------------------
// Archive / object names
// ---------------------------------------------------------------------------

/// `sub_4B6FB0`: `sprintf(a1, "%sgengo.viv", prefix)`.
pub fn sub_4b6fb0_gengo_path(prefix: &str) -> String {
    format!("{prefix}gengo.viv")
}

/// `sub_4B7010`: `sprintf(a1, "%strkgo.viv", prefix)`.
pub fn sub_4b7010_trkgo_path(prefix: &str) -> String {
    format!("{prefix}trkgo.viv")
}

/// `sub_4B7170`: the result of `sub_472780(track)`; if the optional value is
/// non-zero the decimal value is appended with `"%s%d"`, otherwise `"%s"`.
pub fn sub_4b7170_track_name(track: &str, optional: i32) -> String {
    if optional != 0 {
        format!("{track}{optional}")
    } else {
        track.to_string()
    }
}

/// `sub_4B32C0`: when the object-handle cache is zero, build
/// `"%s3dobj.fsh"`, load it and store the returned handle; always return the
/// incoming value unchanged.
pub fn sub_4b32c0_ensure_object_handle(
    a1: i32,
    handle: &mut u32,
    prefix: &str,
    load: impl FnOnce(&str) -> u32,
) -> i32 {
    if *handle == 0 {
        let filename = format!("{prefix}3dobj.fsh");
        *handle = load(&filename);
    }
    a1
}

/// `sub_4B7130`: `(v1[3] << 16) | dword_7C4CDC`, i.e. the upper 16-bit half is
/// shifted into place and OR-ed with the full low word.
pub fn sub_4b7130_combined_handle(low_word: u32, upper_third: u32) -> u32 {
    (upper_third << 16) | low_word
}

// ---------------------------------------------------------------------------
// Small bit / flag transitions
// ---------------------------------------------------------------------------

/// `sub_487500`: clear bit 0, then set it when the decompiled `v5 == 0`
/// condition holds.  Other bits are preserved.
pub fn sub_487500_update_first_bit(byte: u8, condition: bool) -> u8 {
    (byte & !1u8) | u8::from(condition)
}

/// `sub_487550`: `byte &= 0x7E`, then `byte |= 0x81` when the condition holds.
/// Bits 1..=6 are preserved in both branches.
pub fn sub_487550_update_low_high_bits(byte: u8, condition: bool) -> u8 {
    (byte & 0x7E) | if condition { 0x81 } else { 0 }
}

/// `sub_48B6A0`: for each of the two state bytes take `old & 0xFE`; the first
/// byte receives that value and the second `value | 1`.
pub fn sub_48b6a0_clear_and_set_bit0(first: u8, second: u8) -> (u8, u8) {
    let first = first & 0xFE;
    let second = second & 0xFE | 1;
    (first, second)
}

// ---------------------------------------------------------------------------
// Release / rebuild control flow
// ---------------------------------------------------------------------------

/// `sub_487CB0`: release when both fields are non-zero, then release again
/// unconditionally; the last call's result is returned.
pub fn sub_487cb0_release_if_both_words(
    word4: u32,
    word8: u32,
    arg: u32,
    mut release: impl FnMut(u32) -> i32,
) -> i32 {
    if word4 != 0 && word8 != 0 {
        release(arg);
    }
    release(arg)
}

/// `sub_487CF0`: same as `sub_487CB0` but the second condition tests bit 0 of
/// the byte at `+8` rather than the whole dword.
pub fn sub_487cf0_release_if_word_and_flag(
    word4: u32,
    flag_byte: u8,
    arg: u32,
    mut release: impl FnMut(u32) -> i32,
) -> i32 {
    if word4 != 0 && flag_byte & 1 != 0 {
        release(arg);
    }
    release(arg)
}

/// `sub_4894F0`: below count 2 return 0 without doing anything, otherwise
/// invoke the rebuild and return 1.
pub fn sub_4894f0_rebuild_when_ready(count: i32, mut rebuild: impl FnMut()) -> i32 {
    if count < 2 {
        return 0;
    }
    rebuild();
    1
}

/// `sub_48B510`: the same strict `> 1` boundary as `sub_4894F0`, but the
/// function itself always returns zero.
pub fn sub_48b510_rebuild_above_one(count: i32, mut rebuild: impl FnMut()) -> i32 {
    if count > 1 {
        rebuild();
    }
    0
}

/// `sub_49BFE0`: call the reset helper unless the selector is exactly 3;
/// always returns 0.
pub fn sub_49bfe0_reset_unless_selector_three(selector: i32, mut reset: impl FnMut()) -> i32 {
    if selector != 3 {
        reset();
    }
    0
}

/// `sub_4A69F0`: if the active flag is non-zero clear it and call the two
/// close helpers with the two globals (the first helper takes both values).
pub fn sub_4a69f0_close_if_active(
    active: &mut bool,
    first_global: u32,
    second_global: u32,
    mut close_pair: impl FnMut(u32, u32),
    mut close_second: impl FnMut(),
) -> i32 {
    if *active {
        *active = false;
        close_pair(first_global, second_global);
        close_second();
    }
    0
}

/// `sub_4A1620`: `v3 = -1; for (i = 1; i != 0; i = probe(v3)) ++v3; return v3;`.
pub fn sub_4a1620_count_probe_steps(mut probe: impl FnMut(i32) -> i32) -> i32 {
    let mut result = -1i32;
    let mut i = 1i32;
    while i != 0 {
        result += 1;
        i = probe(result);
    }
    result
}

// ---------------------------------------------------------------------------
// Selector / level helpers
// ---------------------------------------------------------------------------

/// `sub_4C3080`: tail call `sub_4C2CC0(2, 7)`.
pub fn sub_4c3080_lookup_pair(mut lookup: impl FnMut(i32, i32) -> i32) -> i32 {
    lookup(2, 7)
}

/// `sub_4C30B0`: `sub_4C2CC0(3, 8) + 7`.
pub fn sub_4c30b0_lookup_pair_plus_seven(mut lookup: impl FnMut(i32, i32) -> i32) -> i32 {
    lookup(3, 8) + 7
}

/// `sub_4C2FF0`: selector >= 5 returns `selector - 5`.  Otherwise look up
/// `dword_68A9A8[selector]`, call `sub_4C2CC0(1, entry)`, compute its remainder
/// modulo the entry, feed that through `sub_474790`, and commit with
/// `sub_4C2D50(1, remainder)`.
pub fn sub_4c2ff0_selector_remainder(
    selector: i32,
    table: &[i32; 5],
    mut lookup: impl FnMut(i32, i32) -> i32,
    mut combine: impl FnMut(i32, i32) -> i32,
    mut commit: impl FnMut(i32, i32),
) -> i32 {
    if selector >= 5 {
        return selector - 5;
    }
    let entry = table[selector as usize];
    let value = lookup(1, entry);
    let remainder = value % entry;
    let result = combine(remainder, selector);
    commit(1, remainder);
    result
}

/// `sub_4EC690`: a non-zero `*length` is halved (integer division), passed to
/// the release helper with the two adjacent buffers, and the length is zeroed.
pub fn sub_4ec690_release_sized(length: &mut u32, mut release: impl FnMut(u32)) {
    if *length != 0 {
        release(*length / 2);
        *length = 0;
    }
}

/// `sub_4EFEA0`: when the global mode is non-zero call the first helper with
/// the input pointer and both words; otherwise call the second with the words
/// and the float.  In both cases the 8-byte replacement value is stored into
/// the words and the helper's result is returned.
pub fn sub_4efea0_dispatch(
    first_mode: bool,
    pointer: i32,
    words: [i32; 2],
    scale: f32,
    replacement: u64,
    mut first: impl FnMut(i32, i32, i32) -> i32,
    mut second: impl FnMut(i32, i32, f32) -> i32,
) -> (i32, u64) {
    let result = if first_mode {
        first(pointer, words[0], words[1])
    } else {
        second(words[0], words[1], scale)
    };
    (result, replacement)
}

/// `sub_4BFE20`: when the handle table is active (`dword_741CC4 != -1`) pass
/// the constant 16 plus the two arguments to `sub_46E4D0`; otherwise return
/// the first argument unchanged.
pub fn sub_4bfe20_emit_handle_event(
    active: bool,
    result: i32,
    a2: i32,
    mut dispatch: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    if active {
        dispatch(16, result, a2)
    } else {
        result
    }
}

/// `sub_4BFB00`: when the lighting flag is enabled store the input in
/// `dword_741CB4` and return `sub_469170(15, input)`; otherwise return the
/// input unchanged.
pub fn sub_4bfb00_set_lighting_flag(
    enabled: bool,
    value: i32,
    saved: &mut i32,
    mut dispatch: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if enabled {
        *saved = value;
        dispatch(0xF, value)
    } else {
        value
    }
}

/// `sub_4E9830`: `(float)sub_547600()` — the retail helper's float return is
/// widened to double by the wrapper ABI.
pub fn sub_4e9830_timer_to_double(value: f32) -> f64 {
    value as f64
}

/// `sub_4CEF70`: unpack `r = (argb >> 16) & 0xFF`, `g = (argb >> 8) & 0xFF`,
/// `b = argb & 0xFF`, `a = 128`; the probe fills the brightness.  Brightness
/// >= 80 returns the original word.  Otherwise brightness is raised to 80, the
/// callback may rewrite the four components, and the result is always packed
/// with alpha `0xFF` as `b | (r << 16) | 0xFF000000 | (g << 8)`.
pub fn sub_4cef70_adjust_level_color(
    argb: u32,
    brightness: i32,
    transform: impl FnOnce(&mut [i32; 4]),
) -> u32 {
    if brightness >= 80 {
        return argb;
    }
    let mut channels = [
        ((argb >> 16) & 0xFF) as i32,
        ((argb >> 8) & 0xFF) as i32,
        (argb & 0xFF) as i32,
        128,
    ];
    transform(&mut channels);
    channels[2] as u32 | ((channels[0] as u32) << 16) | 0xFF00_0000 | ((channels[1] as u32) << 8)
}

/// `sub_4C6F40`: validate the magic word 6308, then for each of
/// `words[1104]` records at stride 28 take the source at index 1117.  A source
/// above 49 (0x31) writes 0xFFFFFFFF to index 1116; otherwise the lookup
/// result is copied.  A missing lookup returns false.
pub fn sub_4c6f40_validate_entries(words: &mut [u32], lookup: impl Fn(u32) -> Option<u32>) -> bool {
    if words.first().copied() != Some(6308) {
        return false;
    }
    let count = words[1104] as usize;
    for i in 0..count {
        let source = 28 * i + 1117;
        let destination = 28 * i + 1116;
        if source >= words.len() || destination >= words.len() {
            return false;
        }
        if words[source] > 0x31 {
            words[destination] = u32::MAX;
        } else {
            match lookup(words[source]) {
                Some(value) => words[destination] = value,
                None => return false,
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Tiny reset thunks and UI mode dispatchers
// ---------------------------------------------------------------------------

/// `sub_496230`: call the reset helper once and return 2.
pub fn sub_496230_reset_and_report_two(mut reset: impl FnMut()) -> i32 {
    reset();
    2
}

/// `sub_49A470`: call the reset helper once and return 0.
pub fn sub_49a470_reset_and_report_zero(mut reset: impl FnMut()) -> i32 {
    reset();
    0
}

/// `sub_4A6B00`: call the reset helper once and return 0.
pub fn sub_4a6b00_reset_and_report_zero(mut reset: impl FnMut()) -> i32 {
    reset();
    0
}

/// `sub_495810`: `sub_4950D0(this, 14); return 2;`.
pub fn sub_495810_select_event_fourteen(this: i32, mut select: impl FnMut(i32, i32)) -> i32 {
    select(this, 14);
    2
}

/// `sub_497930`: `sub_486910(0, this)` followed by `return 2`.
pub fn sub_497930_dispatch_mode_zero(this: i32, mut dispatch: impl FnMut(i32, i32)) -> i32 {
    dispatch(0, this);
    2
}

/// `sub_497960`: `sub_486910(1, this)` followed by `return 2`.
pub fn sub_497960_dispatch_mode_one(this: i32, mut dispatch: impl FnMut(i32, i32)) -> i32 {
    dispatch(1, this);
    2
}

/// `sub_497990`: `sub_486910(3, this)` followed by `return 2`.
pub fn sub_497990_dispatch_mode_three(this: i32, mut dispatch: impl FnMut(i32, i32)) -> i32 {
    dispatch(3, this);
    2
}

/// `sub_497C60`: `sub_486910(2, this)` followed by `return 2`.
pub fn sub_497c60_dispatch_mode_two(this: i32, mut dispatch: impl FnMut(i32, i32)) -> i32 {
    dispatch(2, this);
    2
}

/// `sub_495840`: when `dword_7C4BE4 == 0` call the preliminary helper, then
/// call `sub_486910(2, this)` and return 2.
pub fn sub_495840_dispatch_mode_two_with_pre(
    pre_condition: bool,
    this: i32,
    mut pre: impl FnMut(),
    mut dispatch: impl FnMut(i32, i32),
) -> i32 {
    if pre_condition {
        pre();
    }
    dispatch(2, this);
    2
}

/// `sub_48AF20`: call `sub_487E40(a1)` and return `a1`.
pub fn sub_48af20_visit_and_return(a1: i32, mut visit: impl FnMut(i32)) -> i32 {
    visit(a1);
    a1
}

/// `sub_48B090`: call `sub_488FB0(a1)` and return `a1`.
pub fn sub_48b090_visit_and_return(a1: i32, mut visit: impl FnMut(i32)) -> i32 {
    visit(a1);
    a1
}

/// `sub_488FB0`: drain while `sub_487C50(a1) != 0` (calling `sub_4893D0`),
/// zero the word at `+100`, and return 1.
pub fn sub_488fb0_drain_and_clear(
    mut remaining: impl FnMut() -> i32,
    mut step: impl FnMut(),
    counter: &mut u16,
) -> i32 {
    while remaining() != 0 {
        step();
    }
    *counter = 0;
    1
}

/// `sub_4896D0`: store `a4` in field 1 and `a3` in field 2 of the entry;
/// release only when both old fields are non-zero.  A missing entry returns 0.
pub fn sub_4896d0_store_pair(
    entry: Option<&mut [u32; 3]>,
    a3: u32,
    a4: u32,
    mut release: impl FnMut(),
) -> u8 {
    let Some(entry) = entry else {
        return 0;
    };
    if entry[1] != 0 && entry[2] != 0 {
        release();
    }
    entry[1] = a4;
    entry[2] = a3;
    1
}

/// `sub_4897B0`: store `a3` in field 4 of the entry and refresh; a missing
/// entry returns 0.
pub fn sub_4897b0_store_fifth(
    entry: Option<&mut [u32; 5]>,
    a3: u32,
    mut refresh: impl FnMut(),
) -> u8 {
    let Some(entry) = entry else {
        return 0;
    };
    entry[4] = a3;
    refresh();
    1
}

/// `sub_489310`: a non-negative index is shifted by 571 and formatted through
/// the first helper; a negative index uses the fallback string path with a
/// trailing zero flag.
pub fn sub_489310_route_offset<P, F>(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut preferred: P,
    mut fallback: F,
) -> i32
where
    P: FnMut(i32, i32, i32, i32) -> i32,
    F: FnMut(i32, i32, i32, i32, i32) -> i32,
{
    if a3 >= 0 {
        preferred(a1, a2, a3 + 571, a4)
    } else {
        fallback(a1, a2, 0, a4, 0)
    }
}

/// `sub_4960E0`: when `a3 == 13` clear `dword_729D34`, then call
/// `sub_4ACA70(a2, a1)` and return its result.
pub fn sub_4960e0_clear_on_thirteen(
    a1: i32,
    a2: i32,
    a3: i16,
    event_word: &mut i32,
    mut dispatch: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if a3 == 13 {
        *event_word = 0;
    }
    dispatch(a2, a1)
}

// ---------------------------------------------------------------------------
// Min/max UI parameter formatters
// ---------------------------------------------------------------------------

/// The six integer arguments after the two label pointers in `sub_481A00`
/// (`2, off_5B8C08, off_5B8C10, 1, 0, 1, 0, 0`).
pub const RETAIL_MINMAX_UI_ARGS: [i32; 6] = [2, 1, 0, 1, 0, 0];

/// `sub_4A8640`: format `"Min Value %d, Max Value %d"` and show it.
pub fn sub_4a8640_minmax_i32(
    a1: i32,
    a2: i32,
    mut show: impl FnMut(String, [i32; 6]) -> i32,
) -> i32 {
    let text = format!("Min Value {a1}, Max Value {a2}");
    show(text, RETAIL_MINMAX_UI_ARGS)
}

/// `sub_4A90B0`: `al`/`dl` are unsigned byte inputs to the same integer
/// formatter, so the printed values cover 0..=255.
pub fn sub_4a90b0_minmax_u8(a1: u8, a2: u8, mut show: impl FnMut(String, [i32; 6]) -> i32) -> i32 {
    let text = format!("Min Value {a1}, Max Value {a2}");
    show(text, RETAIL_MINMAX_UI_ARGS)
}

/// `sub_4A9670`: the two floats are promoted to double for `"%f"` (six
/// fractional digits).
pub fn sub_4a9670_minmax_f32(
    a1: f32,
    a2: f32,
    mut show: impl FnMut(String, [i32; 6]) -> i32,
) -> i32 {
    let text = format!(
        "Min Value {:.6}, Max Value {:.6}",
        f64::from(a1),
        f64::from(a2)
    );
    show(text, RETAIL_MINMAX_UI_ARGS)
}

/// `flt_59812B` in pairfinal (`0x59812B`) is `0x37800000` = 1/65536.
pub const RETAIL_MINMAX_SCALE_BITS: u32 = 0x3780_0000;

/// `sub_4A9C20`: scale both integers by `flt_59812B` in double precision and
/// print them with the same `"%f"` format.
pub fn sub_4a9c20_minmax_fixed(
    a1: i32,
    a2: i32,
    mut show: impl FnMut(String, [i32; 6]) -> i32,
) -> i32 {
    let scale = f64::from(f32::from_bits(RETAIL_MINMAX_SCALE_BITS));
    let text = format!(
        "Min Value {:.6}, Max Value {:.6}",
        f64::from(a1) * scale,
        f64::from(a2) * scale
    );
    show(text, RETAIL_MINMAX_UI_ARGS)
}

/// `sub_494E50` and `sub_494EA0`: both zero the 2176-byte state block.
const fn zero_state_block() -> usize {
    2176
}

/// `sub_494E50`: zero the fixed 2176-byte block.
pub fn sub_494e50_zero_state_block(block: &mut [u8; 2176]) {
    debug_assert_eq!(block.len(), zero_state_block());
    block.fill(0);
}

/// `sub_494EA0`: zero the fixed 2176-byte block (duplicate thunk body).
pub fn sub_494ea0_zero_state_block(block: &mut [u8; 2176]) {
    debug_assert_eq!(block.len(), zero_state_block());
    block.fill(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn save_path_suffixes_match_decompiled_and_dump_strings() {
        let expected = "E:\\NFS4\\Saves\\career.kot";
        let (path, found) = sub_485390_save_kot_path("E:\\NFS4\\", "career", |p| p == expected);
        assert_eq!(path, expected);
        assert!(found);
        let (_, missing) = sub_485390_save_kot_path("E:\\NFS4\\", "career", |_| false);
        assert!(!missing);

        let (path, _) = sub_4855f0_save_gst_path("P/", "ghost", |_| true);
        assert_eq!(path, "P/Saves\\ghost.gst");
        let (path, _) = sub_485860_save_trn_path("P/", "ghost", |_| true);
        assert_eq!(path, "P/Saves\\ghost.trn");
        let (path, _) = sub_485a20_save_rp4_path("P/", "ghost", |_| true);
        assert_eq!(path, "P/Saves\\ghost.rp4");
    }

    #[test]
    fn archive_names_and_track_name_match_format_literals() {
        assert_eq!(sub_4b6fb0_gengo_path("DATA\\"), "DATA\\gengo.viv");
        assert_eq!(sub_4b7010_trkgo_path("DATA\\"), "DATA\\trkgo.viv");
        assert_eq!(sub_4b7170_track_name("UK", 0), "UK");
        assert_eq!(sub_4b7170_track_name("UK", 12), "UK12");
        assert_eq!(sub_4b7170_track_name("UK", -3), "UK-3");
    }

    #[test]
    fn object_handle_cache_builds_3dobj_name_once() {
        let mut handle = 0u32;
        let mut requested = String::new();
        let ret = sub_4b32c0_ensure_object_handle(1234, &mut handle, "D:\\nfs4\\", |name| {
            requested = name.to_string();
            77
        });
        assert_eq!(ret, 1234);
        assert_eq!(handle, 77);
        assert_eq!(requested, "D:\\nfs4\\3dobj.fsh");

        let calls = Cell::new(0);
        let ret = sub_4b32c0_ensure_object_handle(4321, &mut handle, "D:\\nfs4\\", |_| {
            calls.set(calls.get() + 1);
            99
        });
        assert_eq!(ret, 4321);
        assert_eq!(handle, 77);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn combined_handle_uses_upper_shift_and_full_low_word() {
        assert_eq!(sub_4b7130_combined_handle(0x0000_ABCD, 0x1234), 0x1234_ABCD);
        assert_eq!(sub_4b7130_combined_handle(0x0000_5678, 0xABCD), 0xABCD_5678);
        assert_eq!(sub_4b7130_combined_handle(0xFFFF_0001, 0x5678), 0xFFFF_0001);
        assert_eq!(sub_4b7130_combined_handle(0xFFFF_FFFF, 0x0000), 0xFFFF_FFFF);
        assert_eq!(sub_4b7130_combined_handle(0x0000_0000, 0xFFFF), 0xFFFF_0000);
    }

    #[test]
    fn bit_transitions_preserve_unrelated_bits() {
        assert_eq!(sub_487500_update_first_bit(0xFF, false), 0xFE);
        assert_eq!(sub_487500_update_first_bit(0xFF, true), 0xFF);
        assert_eq!(sub_487500_update_first_bit(0xAA, true), 0xAB);
        assert_eq!(sub_487500_update_first_bit(0xAA, false), 0xAA);

        assert_eq!(sub_487550_update_low_high_bits(0xFF, true), 0xFF);
        assert_eq!(sub_487550_update_low_high_bits(0xFF, false), 0x7E);
        assert_eq!(sub_487550_update_low_high_bits(0x55, true), 0xD5);
        assert_eq!(sub_487550_update_low_high_bits(0x00, false), 0x00);

        assert_eq!(sub_48b6a0_clear_and_set_bit0(0xFF, 0xFF), (0xFE, 0xFF));
        assert_eq!(sub_48b6a0_clear_and_set_bit0(0x00, 0x00), (0x00, 0x01));
        assert_eq!(sub_48b6a0_clear_and_set_bit0(0xAB, 0xCD), (0xAA, 0xCD));
    }

    #[test]
    fn release_guards_count_double_and_single_calls() {
        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_487cb0_release_if_both_words(1, 2, 0xAA, |arg| {
            calls.borrow_mut().push(arg);
            calls.borrow().len() as i32
        });
        assert_eq!(result, 2);
        assert_eq!(&*calls.borrow(), &[0xAA, 0xAA]);

        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_487cb0_release_if_both_words(1, 0, 0xAA, |arg| {
            calls.borrow_mut().push(arg);
            7
        });
        assert_eq!(result, 7);
        assert_eq!(&*calls.borrow(), &[0xAA]);

        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_487cf0_release_if_word_and_flag(1, 0xFE, 0x55, |arg| {
            calls.borrow_mut().push(arg);
            9
        });
        assert_eq!(result, 9);
        assert_eq!(&*calls.borrow(), &[0x55]);

        let calls = std::cell::RefCell::new(Vec::new());
        let _ = sub_487cf0_release_if_word_and_flag(1, 0xFF, 0x55, |arg| {
            calls.borrow_mut().push(arg);
            0
        });
        assert_eq!(&*calls.borrow(), &[0x55, 0x55]);
        let calls = std::cell::RefCell::new(Vec::new());
        let _ = sub_487cf0_release_if_word_and_flag(0, 0xFF, 0x55, |arg| {
            calls.borrow_mut().push(arg);
            0
        });
        assert_eq!(&*calls.borrow(), &[0x55]);
    }

    #[test]
    fn rebuild_thresholds_match_the_strict_greater_than_one_guard() {
        for (count, expected_calls, expected_result) in
            [(-3, 0, 0), (1, 0, 0), (2, 1, 1), (3, 1, 1)]
        {
            let calls = Cell::new(0);
            let result = sub_4894f0_rebuild_when_ready(count, || calls.set(calls.get() + 1));
            assert_eq!(result, expected_result);
            assert_eq!(calls.get(), expected_calls);
        }
        for (count, expected_calls) in [(-3, 0), (1, 0), (2, 1)] {
            let calls = Cell::new(0);
            assert_eq!(
                sub_48b510_rebuild_above_one(count, || calls.set(calls.get() + 1)),
                0
            );
            assert_eq!(calls.get(), expected_calls);
        }
        let calls = Cell::new(0);
        assert_eq!(
            sub_49bfe0_reset_unless_selector_three(3, || calls.set(1)),
            0
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(
            sub_49bfe0_reset_unless_selector_three(2, || calls.set(1)),
            0
        );
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn close_if_active_zeroes_flag_and_calls_both_helpers() {
        let mut active = true;
        let seen = std::cell::RefCell::new(Vec::new());
        let result = sub_4a69f0_close_if_active(
            &mut active,
            0x11,
            0x22,
            |a, b| seen.borrow_mut().push((a, b)),
            || seen.borrow_mut().push((0xFFFF, 0xFFFF)),
        );
        assert_eq!(result, 0);
        assert!(!active);
        assert_eq!(&*seen.borrow(), &[(0x11, 0x22), (0xFFFF, 0xFFFF)]);

        let mut active = false;
        let calls = Cell::new(0);
        assert_eq!(
            sub_4a69f0_close_if_active(
                &mut active,
                1,
                2,
                |_, _| calls.set(calls.get() + 1),
                || { calls.set(calls.get() + 1) }
            ),
            0
        );
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn probe_count_stops_on_zero_and_returns_last_index() {
        assert_eq!(sub_4a1620_count_probe_steps(|_| 0), 0);
        assert_eq!(
            sub_4a1620_count_probe_steps(|value| if value < 2 { 1 } else { 0 }),
            2
        );
        assert_eq!(
            sub_4a1620_count_probe_steps(|value| if value < 8 { -1 } else { 0 }),
            8
        );
    }

    #[test]
    fn selector_thunks_pass_literal_arguments_and_preserve_return() {
        let seen = Cell::new((-1, -1));
        let result = sub_4c3080_lookup_pair(|a, b| {
            seen.set((a, b));
            42
        });
        assert_eq!(seen.get(), (2, 7));
        assert_eq!(result, 42);

        let seen = Cell::new((-1, -1));
        let result = sub_4c30b0_lookup_pair_plus_seven(|a, b| {
            seen.set((a, b));
            35
        });
        assert_eq!(seen.get(), (3, 8));
        assert_eq!(result, 42);
    }

    #[test]
    fn selector_remainder_uses_pairfinal_table_and_high_branch() {
        // pairfinal dword_68A9A8 = [13, 2, 5, 4, 2], dword_7C4D04 = 2.
        let table = [13, 2, 5, 4, 2];
        let events = std::cell::RefCell::new(Vec::new());
        let result = sub_4c2ff0_selector_remainder(
            2,
            &table,
            |a, b| {
                events.borrow_mut().push(format!("lookup:{a}:{b}"));
                13
            },
            |rem, selector| {
                events
                    .borrow_mut()
                    .push(format!("combine:{rem}:{selector}"));
                11
            },
            |a, b| events.borrow_mut().push(format!("commit:{a}:{b}")),
        );
        assert_eq!(result, 11);
        assert_eq!(
            &*events.borrow(),
            &["lookup:1:5", "combine:3:2", "commit:1:3"]
        );
        let called = Cell::new(0);
        let high = sub_4c2ff0_selector_remainder(
            9,
            &table,
            |_, _| {
                called.set(1);
                0
            },
            |_, _| {
                called.set(1);
                0
            },
            |_, _| called.set(1),
        );
        assert_eq!(high, 4);
        assert_eq!(called.get(), 0);
    }

    #[test]
    fn release_sized_halves_length_and_clears_it() {
        let values = std::cell::RefCell::new(Vec::new());
        let mut length = 10u32;
        sub_4ec690_release_sized(&mut length, |half| values.borrow_mut().push(half));
        assert_eq!(length, 0);
        assert_eq!(&*values.borrow(), &[5]);

        let mut length = 0u32;
        sub_4ec690_release_sized(&mut length, |half| values.borrow_mut().push(half));
        assert_eq!(&*values.borrow(), &[5]);

        let mut length = 1u32;
        sub_4ec690_release_sized(&mut length, |half| values.borrow_mut().push(half));
        assert_eq!(length, 0);
        assert!(values.borrow().ends_with(&[0]));

        let mut length = u32::MAX;
        sub_4ec690_release_sized(&mut length, |half| values.borrow_mut().push(half));
        assert_eq!(length, 0);
        assert!(values.borrow().ends_with(&[2_147_483_647]));
    }

    #[test]
    fn dispatch_helpers_preserve_arguments_and_returns() {
        let seen = Cell::new((0, 0, 0, 0));
        let (result, replacement) = sub_4efea0_dispatch(
            true,
            0x1234,
            [5, 6],
            1.5,
            0x1122_3344_5566_7788,
            |pointer, x, y| {
                seen.set((pointer, x, y, 1));
                70
            },
            |_, _, _| 0,
        );
        assert_eq!(result, 70);
        assert_eq!(replacement, 0x1122_3344_5566_7788);
        assert_eq!(seen.get(), (0x1234, 5, 6, 1));

        let (result, replacement) = sub_4efea0_dispatch(
            false,
            0x1234,
            [5, 6],
            -2.5,
            0x0011_2233_4455_6677,
            |_, _, _| 0,
            |x, y, scale| {
                assert_eq!((x, y), (5, 6));
                assert_eq!(scale.to_bits(), (-2.5f32).to_bits());
                71
            },
        );
        assert_eq!(result, 71);
        assert_eq!(replacement, 0x0011_2233_4455_6677);

        let seen = Cell::new((0, 0, 0));
        assert_eq!(
            sub_4bfe20_emit_handle_event(true, 0xAA, 0xBB, |a, b, c| {
                seen.set((a, b, c));
                99
            }),
            99
        );
        assert_eq!(seen.get(), (16, 0xAA, 0xBB));
        assert_eq!(
            sub_4bfe20_emit_handle_event(false, 0xAA, 0xBB, |_, _, _| 99),
            0xAA
        );

        let mut saved = 0;
        let seen = Cell::new((0, 0));
        let ret = sub_4bfb00_set_lighting_flag(true, 0x77, &mut saved, |a, b| {
            seen.set((a, b));
            123
        });
        assert_eq!(ret, 123);
        assert_eq!(saved, 0x77);
        assert_eq!(seen.get(), (0xF, 0x77));
        let mut saved = 0;
        assert_eq!(
            sub_4bfb00_set_lighting_flag(false, 0x77, &mut saved, |_, _| 123),
            0x77
        );
        assert_eq!(saved, 0);
    }

    #[test]
    fn timer_widening_matches_ieee754_bits() {
        assert_eq!(
            sub_4e9830_timer_to_double(1.0f32).to_bits(),
            0x3FF0_0000_0000_0000
        );
        assert_eq!(
            sub_4e9830_timer_to_double(-0.75f32).to_bits(),
            0xBFE8_0000_0000_0000
        );
        assert_eq!(
            sub_4e9830_timer_to_double(0.1f32).to_bits(),
            0x3FB9_9999_A000_0000
        );
        assert_eq!(sub_4e9830_timer_to_double(0.0f32).to_bits(), 0);
    }

    #[test]
    fn level_color_unpacks_repacks_and_forces_alpha_ff() {
        let called = Cell::new(false);
        let unchanged = sub_4cef70_adjust_level_color(0x1234_5678, 80, |_| called.set(true));
        assert_eq!(unchanged, 0x1234_5678);
        assert!(!called.get());
        let unchanged = sub_4cef70_adjust_level_color(0x1234_5678, 255, |_| called.set(true));
        assert_eq!(unchanged, 0x1234_5678);
        assert!(!called.get());

        let mut before = [0i32; 4];
        let adjusted = sub_4cef70_adjust_level_color(0x1234_5678, 79, |channels| {
            before = *channels;
            channels[0] = 0x0A;
            channels[1] = 0x0B;
            channels[2] = 0x0C;
        });
        assert_eq!(before, [0x34, 0x56, 0x78, 128]);
        assert_eq!(adjusted, 0xFF0A_0B0C);
        let adjusted = sub_4cef70_adjust_level_color(0x0000_0000, -1, |channels| {
            channels[0] = 1;
            channels[1] = 2;
            channels[2] = 3;
        });
        assert_eq!(adjusted, 0xFF01_0203);
    }

    #[test]
    fn word_table_validation_handles_magic_boundary_and_missing_lookup() {
        let mut words = vec![0u32; 1200];
        words[0] = 6308;
        words[1104] = 2;
        words[1117] = 10;
        words[28 + 1117] = 50;
        let result = sub_4c6f40_validate_entries(&mut words, |index| match index {
            10 => Some(0x1234),
            _ => None,
        });
        assert!(result);
        assert_eq!(words[1116], 0x1234);
        assert_eq!(words[28 + 1116], u32::MAX);

        let mut bad_magic = vec![0u32; 1200];
        bad_magic[0] = 6307;
        assert!(!sub_4c6f40_validate_entries(&mut bad_magic, |_| Some(1)));

        let mut missing = vec![0u32; 1200];
        missing[0] = 6308;
        missing[1104] = 1;
        missing[1117] = 7;
        assert!(!sub_4c6f40_validate_entries(&mut missing, |_| None));

        let mut boundary = vec![0u32; 1200];
        boundary[0] = 6308;
        boundary[1104] = 2;
        boundary[1117] = 49;
        boundary[28 + 1117] = 50;
        assert!(sub_4c6f40_validate_entries(&mut boundary, |_| Some(0xABCD)));
        assert_eq!(boundary[1116], 0xABCD);
        assert_eq!(boundary[28 + 1116], u32::MAX);
    }

    #[test]
    fn reset_thunks_call_once_and_return_decompiled_constants() {
        let calls = Cell::new(0);
        assert_eq!(
            sub_496230_reset_and_report_two(|| calls.set(calls.get() + 1)),
            2
        );
        assert_eq!(calls.get(), 1);
        let calls = Cell::new(0);
        assert_eq!(
            sub_49a470_reset_and_report_zero(|| calls.set(calls.get() + 1)),
            0
        );
        assert_eq!(calls.get(), 1);
        let calls = Cell::new(0);
        assert_eq!(
            sub_4a6b00_reset_and_report_zero(|| calls.set(calls.get() + 1)),
            0
        );
        assert_eq!(calls.get(), 1);

        let seen = Cell::new((0, 0));
        assert_eq!(
            sub_495810_select_event_fourteen(0x1234, |this, event| seen.set((this, event))),
            2
        );
        assert_eq!(seen.get(), (0x1234, 14));
    }

    #[test]
    fn mode_thunks_dispatch_exact_modes_and_return_two() {
        macro_rules! check_mode {
            ($function:expr, $expected_mode:expr) => {{
                let seen = Cell::new((-1, -1));
                let result = $function(0x55AA, |mode, this| {
                    seen.set((mode, this));
                });
                assert_eq!(result, 2);
                assert_eq!(seen.get(), ($expected_mode, 0x55AA));
            }};
        }
        check_mode!(sub_497930_dispatch_mode_zero, 0);
        check_mode!(sub_497960_dispatch_mode_one, 1);
        check_mode!(sub_497990_dispatch_mode_three, 3);
        check_mode!(sub_497c60_dispatch_mode_two, 2);

        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_495840_dispatch_mode_two_with_pre(
            true,
            0x99,
            || calls.borrow_mut().push("pre".to_string()),
            |mode, this| calls.borrow_mut().push(format!("dispatch:{mode}:{this}")),
        );
        assert_eq!(result, 2);
        assert_eq!(&*calls.borrow(), &["pre", "dispatch:2:153"]);
        let calls = std::cell::RefCell::new(Vec::new());
        let _ = sub_495840_dispatch_mode_two_with_pre(
            false,
            0x99,
            || calls.borrow_mut().push("pre".to_string()),
            |mode, this| calls.borrow_mut().push(format!("dispatch:{mode}:{this}")),
        );
        assert_eq!(&*calls.borrow(), &["dispatch:2:153"]);
    }

    #[test]
    fn pass_through_visitors_return_their_argument() {
        let seen = Cell::new(0);
        assert_eq!(
            sub_48af20_visit_and_return(0x1357, |value| seen.set(value)),
            0x1357
        );
        assert_eq!(seen.get(), 0x1357);
        assert_eq!(sub_48b090_visit_and_return(-9, |_| {}), -9);
    }

    #[test]
    fn drain_loop_runs_until_remaining_is_zero_and_clears_word() {
        let left = Cell::new(3i32);
        let steps = Cell::new(0);
        let mut counter = 0x1234u16;
        let result = sub_488fb0_drain_and_clear(
            || left.get(),
            || {
                steps.set(steps.get() + 1);
                left.set(left.get() - 1);
            },
            &mut counter,
        );
        assert_eq!(result, 1);
        assert_eq!(steps.get(), 3);
        assert_eq!(left.get(), 0);
        assert_eq!(counter, 0);

        let steps = Cell::new(0);
        let mut counter = 0xFFFFu16;
        assert_eq!(
            sub_488fb0_drain_and_clear(|| 0, || steps.set(1), &mut counter),
            1
        );
        assert_eq!(steps.get(), 0);
        assert_eq!(counter, 0);
    }

    #[test]
    fn entry_store_helpers_update_fields_and_guard_missing_entries() {
        let releases = Cell::new(0);
        let mut entry = [0u32, 0, 0];
        assert_eq!(
            sub_4896d0_store_pair(Some(&mut entry), 0xAA, 0xBB, || {
                releases.set(releases.get() + 1)
            }),
            1
        );
        assert_eq!(entry, [0, 0xBB, 0xAA]);
        assert_eq!(releases.get(), 0);
        assert_eq!(
            sub_4896d0_store_pair(Some(&mut entry), 0xCC, 0xDD, || {
                releases.set(releases.get() + 1)
            }),
            1
        );
        assert_eq!(entry, [0, 0xDD, 0xCC]);
        assert_eq!(releases.get(), 1);
        assert_eq!(sub_4896d0_store_pair(None, 1, 2, || {}), 0);

        let refreshes = Cell::new(0);
        let mut fifth = [0u32; 5];
        assert_eq!(
            sub_4897b0_store_fifth(Some(&mut fifth), 0x1234_5678, || {
                refreshes.set(refreshes.get() + 1)
            }),
            1
        );
        assert_eq!(fifth[4], 0x1234_5678);
        assert_eq!(refreshes.get(), 1);
        assert_eq!(sub_4897b0_store_fifth(None, 1, || {}), 0);
    }

    #[test]
    fn route_offset_uses_571_and_fallback_zero_flag() {
        let seen = Cell::new((0, 0, 0, 0));
        let result = sub_489310_route_offset(
            1,
            2,
            0,
            4,
            |a, b, c, d| {
                seen.set((a, b, c, d));
                10
            },
            |_, _, _, _, _| 0,
        );
        assert_eq!(result, 10);
        assert_eq!(seen.get(), (1, 2, 571, 4));

        let seen = Cell::new((0, 0, 0, 0, 0));
        let result = sub_489310_route_offset(
            1,
            2,
            -1,
            4,
            |_, _, _, _| 0,
            |a, b, c, d, e| {
                seen.set((a, b, c, d, e));
                11
            },
        );
        assert_eq!(result, 11);
        assert_eq!(seen.get(), (1, 2, 0, 4, 0));

        let seen = Cell::new((0, 0, 0, 0));
        assert_eq!(
            sub_489310_route_offset(
                1,
                2,
                5,
                4,
                |a, b, c, d| {
                    seen.set((a, b, c, d));
                    12
                },
                |_, _, _, _, _| 0
            ),
            12
        );
        assert_eq!(seen.get(), (1, 2, 576, 4));
    }

    #[test]
    fn thirteen_event_clears_word_then_dispatches_reversed_arguments() {
        let mut event = 1234;
        let seen = Cell::new((0, 0));
        let result = sub_4960e0_clear_on_thirteen(0xAA, 0xBB, 13, &mut event, |a, b| {
            seen.set((a, b));
            55
        });
        assert_eq!(result, 55);
        assert_eq!(event, 0);
        assert_eq!(seen.get(), (0xBB, 0xAA));

        let mut event = 1234;
        let _ = sub_4960e0_clear_on_thirteen(0xAA, 0xBB, 12, &mut event, |_, _| 56);
        assert_eq!(event, 1234);
    }

    #[test]
    fn minmax_formatters_match_printf_text_and_ui_argument_constants() {
        let seen = std::cell::RefCell::new((String::new(), [0i32; 6]));
        let result = sub_4a8640_minmax_i32(-7, 9, |text, args| {
            *seen.borrow_mut() = (text, args);
            8
        });
        assert_eq!(result, 8);
        assert_eq!(seen.borrow().0, "Min Value -7, Max Value 9");
        assert_eq!(seen.borrow().1, [2, 1, 0, 1, 0, 0]);

        let seen = std::cell::RefCell::new(String::new());
        let _ = sub_4a90b0_minmax_u8(0, 255, |text, args| {
            assert_eq!(args, RETAIL_MINMAX_UI_ARGS);
            *seen.borrow_mut() = text;
            0
        });
        assert_eq!(*seen.borrow(), "Min Value 0, Max Value 255");

        let seen = std::cell::RefCell::new(String::new());
        let _ = sub_4a9670_minmax_f32(1.5, -0.25, |text, _| {
            *seen.borrow_mut() = text;
            0
        });
        assert_eq!(*seen.borrow(), "Min Value 1.500000, Max Value -0.250000");

        let seen = std::cell::RefCell::new(String::new());
        let _ = sub_4a9c20_minmax_fixed(65536, -32768, |text, _| {
            *seen.borrow_mut() = text;
            0
        });
        assert_eq!(*seen.borrow(), "Min Value 1.000000, Max Value -0.500000");
        assert_eq!(RETAIL_MINMAX_SCALE_BITS, 0x3780_0000);
        assert_eq!(f32::from_bits(RETAIL_MINMAX_SCALE_BITS), 1.0 / 65536.0);
    }

    #[test]
    fn state_block_zeroing_covers_all_2176_bytes() {
        let mut first = [0xAAu8; 2176];
        sub_494e50_zero_state_block(&mut first);
        assert!(first.iter().all(|&byte| byte == 0));
        let mut second = [0x55u8; 2176];
        sub_494ea0_zero_state_block(&mut second);
        assert!(second.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn pairfinal_constants_match_the_dump_bytes() {
        // Loaded from build/rdc/pairfinal.full.bin via its range map:
        // 0x59620F "gst", 0x59624F "trn", 0x59629F "rp4",
        // 0x59812B 0x37800000, 0x68A9A8 [13,2,5,4,2], 0x7C4D04 2.
        assert_eq!(
            0x3780_0000u32,
            f32::from_bits(RETAIL_MINMAX_SCALE_BITS).to_bits()
        );
        assert_eq!(RETAIL_MINMAX_SCALE_BITS, 0x3780_0000);
        assert_eq!(RETAIL_MINMAX_UI_ARGS, [2, 1, 0, 1, 0, 0]);
        assert_eq!(save_path("", "x", "gst"), "Saves\\x.gst");
        assert_eq!(save_path("", "x", "trn"), "Saves\\x.trn");
        assert_eq!(save_path("", "x", "rp4"), "Saves\\x.rp4");
    }
}
