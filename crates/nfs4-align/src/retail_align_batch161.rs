//! Batch 161: retail 4.50 text-table lookup, timer dispatch, text extent /
//! placement arithmetic and 3x3 basis rotations.
//!
//! Sources are `re/decompiled/all/0047ED80_sub_47ED80.c`,
//! `0047EE80_sub_47EE80.c`, `0049F240_sub_49F240.c`, `0049F990_sub_49F990.c`,
//! `00530080_sub_530080.c`, `00548540_sub_548540.c`,
//! `0054A790_sub_54A790.c`, `00547340_sub_547340.c` and
//! `00547410_sub_547410.c`, cross-checked against the IDA disassembly.
//! Numeric samples come from `build/rdc/pairfinal.full.bin` (EAs are absolute
//! in the retail 4.50 image) or from literals pushed by callers.

use nfs4_engine::retail_math::retail_sincos_turns;
use nfs4_engine::retail_misc::sanitize_track_selector;

/// `sub_530080` compares the signed id against `0x959` (2393). Ids below that
/// index the offset table directly; larger ids are delegated to `sub_52FF20`.
pub const RETAIL_TEXT_INDEX_LIMIT: u32 = 2393;

/// `sub_530080` direct branch: return `base + table[index]` where the base is
/// `dword_89A34C` and `table` is the `dword` array starting there.
///
/// Returns `None` for the `a1 >= 0x959` branch (handled by `sub_52FF20`) and
/// for an index missing from the supplied slice. The original has no length
/// check and would read past a short table, so the slice bound is a safe
/// superset of the retail contract.
///
/// Pairfinal dump: `dword_89A34C = 0x5BA1A20`, `dword_7C3C10 = 0`, and the
/// loaded block is `0xBD0C` bytes: 2363 offsets (`0x24EC` bytes) followed by
/// the string data. `table[0] = 0x24EC` and `table[2362] = 0xBD0B`; the next
/// dwords (`0x20444142`, ...) are the first string bytes, so ids 2363..2392
/// below the guard read string bytes as offsets.
pub fn retail_text_index_address(base: u32, table: &[u32], index: u32) -> Option<u32> {
    if index >= RETAIL_TEXT_INDEX_LIMIT {
        return None;
    }
    table
        .get(index as usize)
        .map(|offset| base.wrapping_add(*offset))
}

/// `sub_47ED80`: `strtok(copy_of_names, " ")` tokens are compared with
/// `strcmp(token, target)`. Only ASCII space separates tokens; repeated spaces
/// are skipped, and an empty target never matches. A null name pointer (modeled
/// as `None` by the caller) returns false.
pub fn retail_screen_name_matches(names: &str, target: &str) -> bool {
    !target.is_empty()
        && names
            .split(' ')
            .any(|token| !token.is_empty() && token == target)
}

/// The initial scan index of `sub_47EE80`: it loads the dword at `a1 + 0x16`
/// and arithmetic-shifts it right by 16. On a little-endian x86 image this is
/// the `u16` at `a1 + 0x18`.
pub const fn retail_screen_start_index(word_at_0x16: u32) -> u32 {
    word_at_0x16 >> 16
}

/// One 280-byte entry of the table at `0x68DB34`, reduced to the two fields
/// `sub_47EE80` reads. `kind` is the first dword (`dword_68DB34[70 * i]`): a
/// zero terminates the scan even if later slots are occupied. `names` is the
/// pointer at entry offset `0x18` (`dword_68DB4C[70 * i]`), a NUL-terminated
/// string whose space-separated tokens are matched by `sub_47ED80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailScreenEntry<'a> {
    pub kind: u32,
    pub names: Option<&'a str>,
}

/// `sub_47EE80`: scan occupied entries starting at `start` until the first
/// zero `kind`, returning the first index whose name token list contains
/// `target`. Returning `None` covers the original's null return.
///
/// Pairfinal dump: the table at `0x68DB34` has groups
/// `0..=12`, `14..=23`, `25..=30`, `32..=38`, `40..=56`, `58..=70`, `72..=82`,
/// `84..=95`, `97..=105`; the slots between them and slot 106 hold zero.
/// `dword_72939C = 0x68C870` and its dword at `+0x16` is `0x59`, so the
/// front-end context starts at index 0.
pub fn find_retail_screen_entry(
    entries: &[RetailScreenEntry<'_>],
    start: u32,
    target: &str,
) -> Option<usize> {
    let mut index = start as usize;
    while let Some(entry) = entries.get(index) {
        if entry.kind == 0 {
            return None;
        }
        if entry
            .names
            .is_some_and(|names| retail_screen_name_matches(names, target))
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// `sub_49F240` early return when the text pointer is null.
pub const RETAIL_NULL_TEXT_EXTENT: i32 = 5;
/// Pairfinal `flt_59799D` at `0x59799D` (unaligned dword bits `0x44200000`).
pub const RETAIL_WIDE_TEXT_NUMERATOR: f32 = 640.0;
/// Pairfinal `dword_853A98 = 3840` (matches the 3840-wide frame).
pub const RETAIL_WIDE_TEXT_DENOMINATOR: i32 = 3840;

/// `sub_49F240` numeric core. A null text returns 5. With
/// `dword_729284 != 0` (pairfinal value is 1) the measured width is multiplied
/// by `flt_59799D = 640.0` and divided by `dword_853A98 = 3840`; otherwise the
/// measured width is used directly. Both paths end in `__CHP`/`fistp`, which
/// truncate toward zero (`(int)v3` in the decompilation). The x87 arithmetic is
/// mirrored by converting exactly to f64 before the cast.
///
/// The actual glyph measurement (`sub_52F9D0` / `sub_552840`) stays in the
/// renderer; this function owns the null and scaling arithmetic only.
pub fn retail_text_extent(measured_width: Option<f32>, wide_scale: bool) -> i32 {
    let Some(width) = measured_width else {
        return RETAIL_NULL_TEXT_EXTENT;
    };
    if wide_scale {
        let scaled = f64::from(width) * f64::from(RETAIL_WIDE_TEXT_NUMERATOR)
            / f64::from(RETAIL_WIDE_TEXT_DENOMINATOR);
        scaled as i32
    } else {
        width as i32
    }
}

/// The content gate of `sub_49F990`: text must be a non-null, non-empty
/// string and the top byte of the packed color (`a6 & 0xFF000000`) must be
/// nonzero. Pairfinal's stored text color `dword_5C09A0 = 0xFFC0C0C0` passes
/// this gate.
pub fn retail_text_should_draw(text: Option<&str>, packed_color: u32) -> bool {
    matches!(text, Some(text) if !text.is_empty()) && (packed_color & 0xFF00_0000) != 0
}

/// Result of the `sub_49F990` width adjustment phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailTextPlacement {
    pub selector: i32,
    pub x: i32,
    pub draw: bool,
}

/// `sub_49F990`: normalize the selector (`sub_49F4B0`: 18/36 -> 0) before the
/// gate, then if the text passes the gate and `a5` is 1/4 subtract the full
/// measured width from `x`; for 2/5 subtract `trunc(width / 2)` (the original
/// computes a signed truncating division). Other `a5` values leave `x`
/// untouched. The width is first truncated to a signed 16-bit value (`cwde`
/// for 1/4, `movsx ax` for 2/5), mirrored by the `as i16` cast.
pub fn place_retail_text(
    text: Option<&str>,
    x: i32,
    selector: i32,
    align_mode: i32,
    packed_color: u32,
    mut measure: impl FnMut(&str, i32) -> i32,
) -> RetailTextPlacement {
    let selector = sanitize_track_selector(selector);
    if !retail_text_should_draw(text, packed_color) {
        return RetailTextPlacement {
            selector,
            x,
            draw: false,
        };
    }
    let width = i32::from(measure(text.unwrap_or_default(), selector) as i16);
    let x = match align_mode {
        1 | 4 => x - width,
        2 | 5 => x - width / 2,
        _ => x,
    };
    RetailTextPlacement {
        selector,
        x,
        draw: true,
    }
}

/// `sub_548540` helper value: the second `sub_564690` call gets
/// `sub_5646F0(...) + size / 0x10E = 1000 + size / 270` while
/// `sub_564700(...)` is zero. Pairfinal's `dword_5C399C = 0xBD0C` (48396)
/// yields 1000 + 179 = 1179; the same `0xBD0C` is the loaded text block's
/// total byte size.
pub fn retail_load_request_budget(size: u32) -> u32 {
    1000 + size / 270
}

/// `sub_547340`: left-multiply a row-major 3x3 matrix by the retail Y inverse
/// rotation `[[c,0,-s],[0,1,0],[s,0,c]]`, i.e.
/// `out = retail_rotation_y_inverse(turns) * src`.
///
/// The original computes the products with x87 loads of f32 values and stores
/// f32 results; using f64 for the intermediate sum and casting at the end
/// mirrors the extended-precision x87 form. The original copies the source
/// when destination aliases it, which taking `src` by value preserves.
pub fn retail_left_mul_y_inverse(src: [f32; 9], turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    let (s, c) = (f64::from(s), f64::from(c));
    let m = |i: usize| f64::from(src[i]);
    [
        (m(0) * c - m(6) * s) as f32,
        (m(1) * c - m(7) * s) as f32,
        (m(2) * c - m(8) * s) as f32,
        src[3],
        src[4],
        src[5],
        (m(0) * s + m(6) * c) as f32,
        (m(1) * s + m(7) * c) as f32,
        (m(2) * s + m(8) * c) as f32,
    ]
}

/// `sub_547410`: left-multiply a row-major 3x3 matrix by the retail Z inverse
/// rotation `[[c,s,0],[-s,c,0],[0,0,1]]`, i.e.
/// `out = retail_rotation_z_inverse(turns) * src`. Row 2 is copied verbatim;
/// destination aliasing is handled by the by-value `src`.
pub fn retail_left_mul_z_inverse(src: [f32; 9], turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    let (s, c) = (f64::from(s), f64::from(c));
    let m = |i: usize| f64::from(src[i]);
    [
        (m(0) * c + m(3) * s) as f32,
        (m(1) * c + m(4) * s) as f32,
        (m(2) * c + m(5) * s) as f32,
        (m(3) * c - m(0) * s) as f32,
        (m(4) * c - m(1) * s) as f32,
        (m(5) * c - m(2) * s) as f32,
        src[6],
        src[7],
        src[8],
    ]
}

/// Number of 16-byte timer slots iterated by `sub_54A790` (`ecx` runs from 0
/// to `0x100` in steps of `0x10`).
pub const RETAIL_TIMER_SLOT_COUNT: usize = 16;

/// One 16-byte slot of the timer bank at `0x9E7064`: callback pointer,
/// interval, next-due time (`dword_9E706C`), and the reentrancy busy flag
/// (`dword_9E7070`). `callback == None` models the null pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailTimerSlot {
    pub callback: Option<u32>,
    pub interval: u32,
    pub next_due: u32,
    pub busy: bool,
}

/// `sub_54A790`: if the cached poll time `dword_5C3AB8` (`last_poll`) differs
/// from the clock `dword_9E6D50` (`*clock`), store the clock and walk all 16
/// slots in increasing address order. A slot fires when its callback is
/// non-null, `clock >= next_due` (signed comparison) and `busy == 0`. The busy
/// flag is set around the call, the callback receives the caller's `eax`
/// context and `clock - next_due`, its return values are OR-ed together, and
/// `next_due` is then set to `clock + interval` using the clock as it stands
/// after the callback. The busy flag is cleared after the call.
pub fn poll_retail_timers(
    clock: &mut u32,
    last_poll: &mut u32,
    slots: &mut [RetailTimerSlot; RETAIL_TIMER_SLOT_COUNT],
    context: u32,
    mut invoke: impl FnMut(u32, u32, i32, &mut u32) -> i32,
) -> i32 {
    if *last_poll == *clock {
        return 0;
    }
    *last_poll = *clock;
    let mut combined = 0i32;
    for slot in slots.iter_mut() {
        let Some(callback) = slot.callback else {
            continue;
        };
        if (*clock as i32) < (slot.next_due as i32) || slot.busy {
            continue;
        }
        slot.busy = true;
        let elapsed = clock.wrapping_sub(slot.next_due) as i32;
        combined |= invoke(callback, context, elapsed, clock);
        slot.busy = false;
        slot.next_due = clock.wrapping_add(slot.interval);
    }
    combined
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfs4_engine::retail_math::{
        retail_mat3_mul, retail_rotation_y_inverse, retail_rotation_z_inverse,
    };

    const PAIRFINAL_TEXT_BASE: u32 = 0x5BA1A20;
    const PAIRFINAL_TEXT_LOADED_SIZE: u32 = 0xBD0C;
    const PAIRFINAL_TEXT_TABLE_ENTRIES: u32 = 0x24EC / 4;

    #[test]
    fn text_index_lookup_matches_pairfinal_offsets_and_2393_guard() {
        assert_eq!(PAIRFINAL_TEXT_TABLE_ENTRIES, 2363);
        assert_eq!(PAIRFINAL_TEXT_TABLE_ENTRIES * 4, 0x24EC);
        let mut table = vec![0u32; 2393];
        for (index, offset) in [
            (0usize, 0x24ECu32),
            (1, 0x24FD),
            (10, 0x25C8),
            (739, 0x5B7A),
            (1849, 0x93DF),
            (2362, 0xBD0B),
        ] {
            table[index] = offset;
        }
        assert_eq!(table[2362] + 1, PAIRFINAL_TEXT_LOADED_SIZE);
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 0),
            Some(0x5BA3F0C)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 1),
            Some(0x5BA3F1D)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 10),
            Some(0x5BA3FE8)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 739),
            Some(0x5BA759A)
        );
        // Caller 0x41460e passes 0x739 = 1849 to sprintf("%s%d", ...).
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 1849),
            Some(0x5BAADFF)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 2362),
            Some(0x5BAD72B)
        );

        // The guard is 2393, not the real 2363-entry table length: the dword
        // at table[2363] is the ASCII bytes of "BAD TEXT INDEX 0".
        table[2363] = 0x20444142;
        table[2392] = 0x2E296E6F;
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 2363),
            Some(0x25FE5B62)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 2392),
            Some(0x33E3888F)
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &table, 2393),
            None
        );
        assert_eq!(
            retail_text_index_address(PAIRFINAL_TEXT_BASE, &[0x24EC], 1),
            None
        );
    }

    /// Occupancy spans and selected aliases from the pairfinal dump at
    /// `0x68DB34 + 280 * i`; names come from the string pointers at entry
    /// offset `0x18` (`0x68DB4C`).
    fn pairfinal_screen_entries() -> Vec<RetailScreenEntry<'static>> {
        let mut entries = vec![
            RetailScreenEntry {
                kind: 0,
                names: None
            };
            107
        ];
        for (lo, hi) in [
            (0usize, 12usize),
            (14, 23),
            (25, 30),
            (32, 38),
            (40, 56),
            (58, 70),
            (72, 82),
            (84, 95),
            (97, 105),
        ] {
            for entry in &mut entries[lo..=hi] {
                entry.kind = 1;
            }
        }
        for (index, kind) in [
            (0, 4),
            (1, 6),
            (2, 6),
            (3, 6),
            (4, 6),
            (5, 6),
            (8, 6),
            (14, 6),
            (15, 6),
            (16, 20),
            (23, 4),
            (25, 6),
            (28, 6),
            (40, 6),
            (53, 20),
            (58, 4),
            (64, 20),
            (84, 6),
            (88, 20),
            (97, 6),
            (105, 20),
        ] {
            entries[index].kind = kind;
        }
        for (index, name) in [
            (0, "pstitle"),
            (1, "PSE_CONTINUE escape"),
            (2, "PSE_RESTARTBUTTON"),
            (3, "PSE_QUITBUTTON"),
            (5, "PS_CONTROLS"),
            (8, "Hud"),
            (11, "SAVE_REPLAY"),
            (12, "SAVE_GAME"),
            (14, "escape DONE_AUDIO_OPTIONS"),
            (15, "CANCEL_AUDIO_OPTIONS"),
            (23, "pstitle"),
            (25, "escape done"),
            (26, "cancel"),
            (28, "CTRL1_DEADZONE"),
            (29, "CTRL1_FORCEFEED"),
        ] {
            entries[index].names = Some(name);
        }
        entries
    }

    #[test]
    fn screen_name_search_matches_pairfinal_groups_and_terminators() {
        let entries = pairfinal_screen_entries();
        assert_eq!(find_retail_screen_entry(&entries, 0, "pstitle"), Some(0));
        assert_eq!(find_retail_screen_entry(&entries, 0, "SAVE_GAME"), Some(12));
        assert_eq!(find_retail_screen_entry(&entries, 0, "escape"), Some(1));
        assert_eq!(
            find_retail_screen_entry(&entries, 0, "PSE_RESTARTBUTTON"),
            Some(2)
        );
        assert_eq!(find_retail_screen_entry(&entries, 14, "escape"), Some(14));
        assert_eq!(
            find_retail_screen_entry(&entries, 14, "DONE_AUDIO_OPTIONS"),
            Some(14)
        );
        assert_eq!(
            find_retail_screen_entry(&entries, 14, "CANCEL_AUDIO_OPTIONS"),
            Some(15)
        );
        assert_eq!(find_retail_screen_entry(&entries, 14, "pstitle"), Some(23));
        assert_eq!(
            find_retail_screen_entry(&entries, 12, "SAVE_GAME"),
            Some(12)
        );
        // Empty slots 13, 24, 31, ... stop the scan.
        assert_eq!(find_retail_screen_entry(&entries, 13, "SAVE_GAME"), None);
        assert_eq!(find_retail_screen_entry(&entries, 24, "pstitle"), None);
        assert_eq!(find_retail_screen_entry(&entries, 0, "missing"), None);
        assert_eq!(find_retail_screen_entry(&entries, 107, "pstitle"), None);
        assert_eq!(find_retail_screen_entry(&entries, 0, ""), None);
        assert!(!retail_screen_name_matches(
            "PSE_CONTINUE escape",
            "continu"
        ));
        assert!(!retail_screen_name_matches("escape done", "escape\tdone"));
        assert!(retail_screen_name_matches("escape done", "done"));

        // pairfinal: dword_72939C -> 0x68C870, and dword at +0x16 = 0x59.
        assert_eq!(retail_screen_start_index(0x59), 0);
        assert_eq!(retail_screen_start_index(0x000E_0059), 14);
    }

    #[test]
    fn text_extent_scaling_matches_pairfinal_640_over_3840_constants() {
        assert_eq!(RETAIL_WIDE_TEXT_NUMERATOR.to_bits(), 0x4420_0000);
        assert_eq!(RETAIL_WIDE_TEXT_DENOMINATOR, 3840);
        assert_eq!(retail_text_extent(None, false), 5);
        assert_eq!(retail_text_extent(None, true), 5);
        assert_eq!(retail_text_extent(Some(3840.0), true), 640);
        assert_eq!(retail_text_extent(Some(1920.0), true), 320);
        // 21 * 640 / 3840 = 3.5 -> trunc toward zero = 3.
        assert_eq!(retail_text_extent(Some(21.0), true), 3);
        assert_eq!(retail_text_extent(Some(383.9), false), 383);
        assert_eq!(retail_text_extent(Some(-7.5), false), -7);
    }

    #[test]
    fn text_placement_matches_sub_49f990_align_modes_and_alpha_gate() {
        // pairfinal dword_729284 = 1 selects the wide scaling path; the last
        // stored text color dword_5C09A0 = 0xFFC0C0C0 passes the top-byte gate.
        const PAIRFINAL_TEXT_COLOR: u32 = 0xFFC0C0C0;
        fn wide_width(_: &str, _: i32) -> i32 {
            retail_text_extent(Some(3840.0), true)
        }
        assert_eq!(wide_width("", 0), 640);
        assert!(retail_text_should_draw(Some("text"), PAIRFINAL_TEXT_COLOR));
        assert!(!retail_text_should_draw(
            Some("text"),
            PAIRFINAL_TEXT_COLOR & 0x00FF_FFFF
        ));

        let half = place_retail_text(Some("text"), 1000, 18, 2, PAIRFINAL_TEXT_COLOR, wide_width);
        assert_eq!(
            half,
            RetailTextPlacement {
                selector: 0,
                x: 680,
                draw: true
            }
        );
        let full = place_retail_text(Some("text"), 1000, 36, 4, PAIRFINAL_TEXT_COLOR, wide_width);
        assert_eq!(
            full,
            RetailTextPlacement {
                selector: 0,
                x: 360,
                draw: true
            }
        );
        let full_left =
            place_retail_text(Some("text"), 1000, 1, 1, PAIRFINAL_TEXT_COLOR, wide_width);
        assert_eq!(full_left.x, 360);
        let half_alt =
            place_retail_text(Some("text"), 1000, 36, 5, PAIRFINAL_TEXT_COLOR, wide_width);
        assert_eq!(half_alt.x, 680);
        assert_eq!(half_alt.selector, 0);
        let no_align =
            place_retail_text(Some("text"), 1000, 1, 3, PAIRFINAL_TEXT_COLOR, wide_width);
        assert_eq!(no_align.x, 1000);
        assert!(no_align.draw);

        // Gate failures must not call the measurement closure.
        let no_measure = |_: &str, _: i32| -> i32 { panic!("gate failure measured") };
        let empty = place_retail_text(Some(""), 1000, 36, 4, PAIRFINAL_TEXT_COLOR, no_measure);
        assert_eq!(
            empty,
            RetailTextPlacement {
                selector: 0,
                x: 1000,
                draw: false
            }
        );
        let absent = place_retail_text(None, 1000, 18, 1, PAIRFINAL_TEXT_COLOR, no_measure);
        assert_eq!(absent.draw, false);
        assert_eq!(absent.selector, 0);
        let transparent = place_retail_text(Some("text"), 1000, 1, 4, 0x00C0_C0C0, no_measure);
        assert_eq!(transparent.draw, false);
        assert_eq!(transparent.x, 1000);

        // The original sign-extends the low 16 bits (`cwde` / `movsx ax`).
        let wrapped = place_retail_text(Some("text"), 1000, 1, 4, PAIRFINAL_TEXT_COLOR, |_, _| {
            0x1_0003
        });
        assert_eq!(wrapped.x, 997);
        let negative = place_retail_text(Some("text"), 1000, 1, 1, PAIRFINAL_TEXT_COLOR, |_, _| {
            0x0000_8000
        });
        assert_eq!(negative.x, 1000 - (-32768));
    }

    #[test]
    fn load_request_budget_uses_1000_and_270_constants() {
        assert_eq!(0xBD0C, 48396);
        assert_eq!(0xBD0C / 270, 179);
        assert_eq!(retail_load_request_budget(0xBD0C), 1179);
        assert_eq!(retail_load_request_budget(270), 1001);
        assert_eq!(retail_load_request_budget(269), 1000);
        assert_eq!(retail_load_request_budget(0), 1000);
    }

    const PAIRFINAL_CAMERA_BASIS: [f32; 9] = [
        -0.5862345099449158,
        3.725290298461914e-7,
        -0.8100292682647705,
        0.1021728515625,
        0.991973876953125,
        -0.073944091796875,
        0.8035888671875,
        -0.12615966796875,
        -0.581573486328125,
    ];

    #[test]
    fn y_inverse_left_mul_matches_decompiled_columns_on_pairfinal_basis() {
        let m = PAIRFINAL_CAMERA_BASIS;
        assert_eq!(retail_left_mul_y_inverse(m, 0.0), m);
        // Angles pushed by real callers: 0xBCCCCCCD (-0.025), 0xBE800000 (-0.25).
        for angle in [f32::from_bits(0xBCCC_CCCD), f32::from_bits(0xBE80_0000)] {
            let matrix = retail_left_mul_y_inverse(m, angle);
            let expected = retail_mat3_mul(retail_rotation_y_inverse(angle), m);
            for i in 0..9 {
                assert!(
                    (matrix[i] - expected[i]).abs() < 1e-6,
                    "angle {angle} element {i}: {} vs {}",
                    matrix[i],
                    expected[i]
                );
            }
            // Middle row is copied verbatim by the decompiled code.
            assert_eq!(&matrix[3..6], &m[3..6]);
        }
        // -0.25 turn: sin = -1, cos ~ 1.48e-7. Row 0 is nearly row 2 and
        // row 2 is nearly -row 0 (see the x87 f64 intermediates in the impl).
        let quarter = f32::from_bits(0xBE80_0000);
        let rotated = retail_left_mul_y_inverse(m, quarter);
        assert!((rotated[0] - m[6]).abs() < 1e-5);
        assert!((rotated[1] - m[7]).abs() < 1e-5);
        assert!((rotated[2] - m[8]).abs() < 1e-5);
        assert!((rotated[6] + m[0]).abs() < 1e-5);
        assert!((rotated[7] + m[1]).abs() < 1e-5);
        assert!((rotated[8] + m[2]).abs() < 1e-5);

        // In-place use is the original's alias branch (source copied first).
        let mut aliased = m;
        aliased = retail_left_mul_y_inverse(aliased, quarter);
        assert_eq!(aliased, rotated);
    }

    #[test]
    fn z_inverse_left_mul_matches_decompiled_columns_on_pairfinal_basis() {
        let m = PAIRFINAL_CAMERA_BASIS;
        assert_eq!(retail_left_mul_z_inverse(m, 0.0), m);
        // Angle pushed by caller 0x430929/0x430934: 0x3C75C28F (0.015).
        for angle in [f32::from_bits(0x3C75_C28F), 0.25f32] {
            let matrix = retail_left_mul_z_inverse(m, angle);
            let expected = retail_mat3_mul(retail_rotation_z_inverse(angle), m);
            for i in 0..9 {
                assert!(
                    (matrix[i] - expected[i]).abs() < 1e-6,
                    "angle {angle} element {i}: {} vs {}",
                    matrix[i],
                    expected[i]
                );
            }
            // Third row is copied verbatim by the decompiled code.
            assert_eq!(&matrix[6..9], &m[6..9]);
        }
        let mut aliased = m;
        let angle = f32::from_bits(0x3C75_C28F);
        let rotated = retail_left_mul_z_inverse(m, angle);
        aliased = retail_left_mul_z_inverse(aliased, angle);
        assert_eq!(aliased, rotated);
    }

    #[test]
    fn timer_poll_fires_pairfinal_due_slots_and_reschedules() {
        // Pairfinal: dword_9E6D50 (clock) = 0x0FE3, dword_5C3AB8 (last) =
        // 0x0FE0. Slots at 0x9E7064: (0x5804A0,1,0x0FE1,0),
        // (0x553C90,4,0x0FE4,0), (0x54A068,0,0x0FE0,0); remaining 13 empty.
        let mut clock = 0x0FE3u32;
        let mut last_poll = 0x0FE0u32;
        let mut slots = [RetailTimerSlot::default(); RETAIL_TIMER_SLOT_COUNT];
        slots[0] = RetailTimerSlot {
            callback: Some(0x5804A0),
            interval: 1,
            next_due: 0x0FE1,
            busy: false,
        };
        slots[1] = RetailTimerSlot {
            callback: Some(0x553C90),
            interval: 4,
            next_due: 0x0FE4,
            busy: false,
        };
        slots[2] = RetailTimerSlot {
            callback: Some(0x54A068),
            interval: 0,
            next_due: 0x0FE0,
            busy: false,
        };
        let mut calls = Vec::new();
        let combined = poll_retail_timers(
            &mut clock,
            &mut last_poll,
            &mut slots,
            0x1234_5678,
            |callback, context, elapsed, _| {
                calls.push((callback, context, elapsed));
                if callback == 0x5804A0 {
                    0x10
                } else {
                    0x01
                }
            },
        );
        assert_eq!(
            calls,
            vec![(0x5804A0, 0x1234_5678, 2), (0x54A068, 0x1234_5678, 3)]
        );
        assert_eq!(combined, 0x11);
        assert_eq!(last_poll, 0x0FE3);
        assert_eq!(slots[0].next_due, 0x0FE4);
        assert_eq!(slots[1].next_due, 0x0FE4);
        assert_eq!(slots[2].next_due, 0x0FE3);
        assert!(slots.iter().all(|slot| !slot.busy));

        // Same clock again: the cache check short-circuits every slot.
        let again = poll_retail_timers(&mut clock, &mut last_poll, &mut slots, 0, |_, _, _, _| {
            panic!("cached clock must not fire callbacks")
        });
        assert_eq!(again, 0);

        // Advance to 0x0FE4: slot 0 (interval 1), slot 1 (first due at 0x0FE4)
        // and slot 2 (interval 0, next_due 0x0FE3) all become due in order.
        clock = 0x0FE4;
        let mut fired = Vec::new();
        let _ = poll_retail_timers(
            &mut clock,
            &mut last_poll,
            &mut slots,
            0,
            |callback, _, elapsed, _| {
                fired.push((callback, elapsed));
                0
            },
        );
        assert_eq!(fired, vec![(0x5804A0, 0), (0x553C90, 0), (0x54A068, 1)]);
        assert_eq!(slots[0].next_due, 0x0FE5);
        assert_eq!(slots[1].next_due, 0x0FE8);
        assert_eq!(slots[2].next_due, 0x0FE4);
    }

    #[test]
    fn timer_poll_respects_busy_and_reads_clock_after_callback() {
        let mut clock = 100u32;
        let mut last_poll = 0u32;
        let mut slots = [RetailTimerSlot::default(); RETAIL_TIMER_SLOT_COUNT];
        slots[0] = RetailTimerSlot {
            callback: Some(7),
            interval: 5,
            next_due: 90,
            busy: true,
        };
        let result = poll_retail_timers(&mut clock, &mut last_poll, &mut slots, 0, |_, _, _, _| {
            panic!("busy slot must not fire")
        });
        assert_eq!(result, 0);
        assert_eq!(last_poll, 100);
        assert_eq!(slots[0].next_due, 90);
        assert!(slots[0].busy);

        // Not busy: elapsed is clock - next_due at entry, and the callback's
        // clock change is used for the reschedule (100 + 7 + 5 = 112).
        clock = 100;
        last_poll = 0;
        slots[0].busy = false;
        let result = poll_retail_timers(
            &mut clock,
            &mut last_poll,
            &mut slots,
            0xDEAD_BEEF,
            |callback, context, elapsed, now| {
                assert_eq!(callback, 7);
                assert_eq!(context, 0xDEAD_BEEF);
                assert_eq!(elapsed, 10);
                *now += 7;
                -1
            },
        );
        assert_eq!(result, -1);
        assert_eq!(clock, 107);
        assert_eq!(last_poll, 100);
        assert_eq!(slots[0].next_due, 112);
        assert!(!slots[0].busy);
    }
}
