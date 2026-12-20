//! Round 44: finish partial ledger rows in `0x004A8480..=0x004EB320`.
//!
//! Each model was re-derived from the Hex-Rays body in
//! `re/decompiled/all/` and the surrounding x86 instruction stream.  The
//! models preserve the branch order, the field offsets and the closure call
//! arguments; every function carries a fresh test that walks the guarded
//! branches that the old partial ledger row left unmodelled.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x004A8480 / 0x004A8EC0 - numeric field label/value drawing
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4aDraw44 {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub color: u32,
    pub editable: bool,
    pub aux: u32,
}

fn sub_4a_color44(highlight: bool) -> u32 {
    if highlight {
        (-7104i32) as u32
    } else {
        (-13305387i32) as u32
    }
}

/// `sub_4A8480`: label (`+88`) is measured through `sub_49F240` and drawn
/// with `sub_49F990`; the 32-bit value (`+116`) is edited via `sub_49FA40`
/// when word `+92 == 1`, otherwise formatted as `"%d %s"` for suffix kind
/// 1 (`+108`) or 2 (`+112`) and `"%d"` without a suffix.  Returns 0.
pub fn sub_4a8480_upgrade(
    x: i32,
    y: i32,
    label: Option<&str>,
    label_width: i32,
    value: Option<i32>,
    suffix_kind: u8,
    suffix1: Option<&str>,
    suffix2: Option<&str>,
    highlight: bool,
    editing: bool,
    edit_text: Option<&str>,
    edit_aux: u32,
) -> Vec<Sub4aDraw44> {
    let color = sub_4a_color44(highlight);
    let mut out = Vec::new();
    if let Some(text) = label {
        out.push(Sub4aDraw44 {
            text: text.to_string(),
            x,
            y,
            color,
            editable: false,
            aux: 0,
        });
    }
    if let Some(value) = value {
        if editing {
            out.push(Sub4aDraw44 {
                text: edit_text.unwrap_or("").to_string(),
                x: x + label_width,
                y,
                color,
                editable: true,
                aux: edit_aux,
            });
        } else {
            let suffix = match suffix_kind {
                1 => suffix1,
                2 => suffix2,
                _ => None,
            };
            let text = match suffix {
                Some(s) => format!("{value} {s}"),
                None => value.to_string(),
            };
            out.push(Sub4aDraw44 {
                text,
                x: x + label_width,
                y,
                color,
                editable: false,
                aux: 0,
            });
        }
    }
    out
}

/// `sub_4A8EC0`: same layout as `sub_4A8480`, but the value pointer at
/// `+108` is an unsigned byte (`**(_BYTE **)`) and the editing text lives
/// at `+116` behind word `+92 == 1`.  Returns 0.
pub fn sub_4a8ec0_upgrade(
    x: i32,
    y: i32,
    label: Option<&str>,
    label_width: i32,
    value: Option<u8>,
    suffix_kind: u8,
    suffix1: Option<&str>,
    suffix2: Option<&str>,
    highlight: bool,
    editing: bool,
    edit_text: Option<&str>,
    edit_aux: u32,
) -> Vec<Sub4aDraw44> {
    let color = sub_4a_color44(highlight);
    let mut out = Vec::new();
    if let Some(text) = label {
        out.push(Sub4aDraw44 {
            text: text.to_string(),
            x,
            y,
            color,
            editable: false,
            aux: 0,
        });
    }
    if let Some(value) = value {
        if editing {
            out.push(Sub4aDraw44 {
                text: edit_text.unwrap_or("").to_string(),
                x: x + label_width,
                y,
                color,
                editable: true,
                aux: edit_aux,
            });
        } else {
            let suffix = match suffix_kind {
                1 => suffix1,
                2 => suffix2,
                _ => None,
            };
            let text = match suffix {
                Some(s) => format!("{value} {s}"),
                None => value.to_string(),
            };
            out.push(Sub4aDraw44 {
                text,
                x: x + label_width,
                y,
                color,
                editable: false,
                aux: 0,
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004B2750 - high-bit entry label and multi-line frame
// ---------------------------------------------------------------------------

/// Formats one entry: the caller clears bit 7 before comparing and restores
/// it afterwards.  A set bit wraps the text in `<...>` and forces colour
/// `-1`; a plain last row also uses `-1`, other rows use `-7307136`.
pub fn sub_4b2750_format_entry(label: &str, high_bit: bool, last_row: bool) -> (String, u32) {
    if high_bit || last_row {
        (format!("<{label}>"), u32::MAX)
    } else {
        (label.to_string(), (-7307136i32) as u32)
    }
}

/// Only multi-line controls draw the frame.  `v12` is true when the scroll
/// field (`+94`) is set or the item count exceeds top + visible.  Returns
/// `(dirty, colour)` - the colour doubles the three `sub_5374F0` values.
pub fn sub_4b2750_show_frame(
    line_count: u16,
    scroll_field: u16,
    total: u16,
    visible: u16,
    top: u16,
) -> Option<(bool, u32, u32)> {
    if line_count == 1 {
        return None;
    }
    let dirty = scroll_field != 0 || total > visible.wrapping_add(top);
    let normal = (-11513776i32) as u32;
    let selected = (-5635926i32) as u32;
    Some((
        dirty,
        if dirty { selected } else { normal },
        if dirty {
            (-5615616i32) as u32
        } else {
            (-16777216i32) as u32
        },
    ))
}

// ---------------------------------------------------------------------------
// 0x004B5FE0 - fade, sample clamp and overhead anchor
// ---------------------------------------------------------------------------

pub fn sub_4b5fe0_fade(value: f32) -> f32 {
    let scaled = value * 0.95f32;
    if scaled.abs() < 0.01f32 {
        0.0
    } else {
        scaled
    }
}

pub fn sub_4b5fe0_clamp_sample(value: i32) -> i32 {
    value.clamp(0, 0x10000)
}

pub fn sub_4b5fe0_overhead_y(y: i32, height: i32) -> i32 {
    y - height * 2
}

// ---------------------------------------------------------------------------
// 0x004B64F0 - tick delta, angular decay, free displacement
// ---------------------------------------------------------------------------

pub fn sub_4b64f0_tick_delta(previous: &mut i32, now: i32) -> i32 {
    if *previous == 0 {
        *previous = now;
        0
    } else {
        let delta = now - *previous;
        *previous = now;
        delta
    }
}

pub fn sub_4b64f0_decay(rate: f32, dt: i32) -> f32 {
    if rate >= 1200.0 {
        return rate;
    }
    let mut out = rate;
    for _ in 0..dt.max(0) {
        out *= f32::from_bits(0x3f7ae148);
    }
    out
}

pub fn sub_4b64f0_integrate(value: f32, dt: i32) -> f32 {
    value * dt as f32 * (1.0 / 128.0)
}

// ---------------------------------------------------------------------------
// 0x004B7290 - preview index and direct car-id tables
// ---------------------------------------------------------------------------

pub fn sub_4b7290_pick_index(
    count: u32,
    previous: Option<u32>,
    mut rand: impl FnMut(u32) -> u32,
) -> Option<u32> {
    if count == 0 {
        return None;
    }
    loop {
        let picked = rand(count) % count;
        if count > 2 && Some(picked) == previous {
            continue;
        }
        return Some(picked);
    }
}

/// Menu kinds 1/2/5 select the car-id tables at `7C4B40/7C4B94/7C4CE4`.
pub fn sub_4b7290_direct_car_id(kind: u32) -> Option<u8> {
    match kind {
        1 => Some(0),
        2 => Some(1),
        5 => Some(2),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x004B8900 - indexed colour rows / first-row fallback
// ---------------------------------------------------------------------------

pub fn sub_4b8900_indexed_color(table: &[[u32; 4]], key: u32, kind: u32) -> Option<[u32; 4]> {
    match kind {
        3 | 8 => {
            if table.is_empty() {
                None
            } else {
                Some(table[(key as usize) % table.len()])
            }
        }
        9 | 10 | 13 => table.first().copied(),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x004BE620 - list left/right movement
// ---------------------------------------------------------------------------

pub fn sub_4be620_move(current: u32, key: u32) -> u32 {
    match key {
        19200 => current.saturating_sub(1),
        19712 => current.saturating_add(1).min(3),
        _ => current,
    }
}

// ---------------------------------------------------------------------------
// 0x004BF6A0 - list navigation and confirm
// ---------------------------------------------------------------------------

pub fn sub_4bf6a0_move(current: u32, count: u32, key: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let last = count - 1;
    match key {
        19200 => current.saturating_sub(1).min(last),
        19712 => current.saturating_add(1).min(last),
        _ => current.min(last),
    }
}

pub fn sub_4bf6a0_confirm(key: u32, enabled: bool, hovered: i32, count: u32) -> Option<i32> {
    if key == 13 && enabled && hovered >= 0 && (hovered as u32) < count {
        Some(hovered)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x004BFF10 - four controller configurations
// ---------------------------------------------------------------------------

/// The four explicit `(field offset, value)` sets handed to `sub_46E630`.
/// Stack fields not written by the function are `MOTION_UNSPECIFIED` (0).
pub fn sub_4bff10_config(flag_bit1: bool) -> [Vec<(usize, i32)>; 4] {
    let last = if flag_bit1 { 90 } else { 0 };
    [
        vec![
            (0, 0),
            (4, 10000),
            (16, 200),
            (17, 10000),
            (18, 2),
            (19, -1),
            (20, 0),
            (21, last),
        ],
        vec![
            (0, 3),
            (4, 10000),
            (5, 0),
            (6, 0),
            (7, 29412),
            (16, 0xFFFFFF),
        ],
        vec![
            (0, 4),
            (4, 2000),
            (5, 0),
            (6, 0),
            (7, 100000),
            (16, 0xFFFFFF),
        ],
        vec![
            (0, 9),
            (4, 0),
            (5, 10000),
            (6, 10000),
            (7, 10000),
            (8, 10000),
            (9, 0),
            (10, 0),
            (11, 10000),
            (12, 10000),
            (13, 10000),
            (14, 10000),
            (15, 0),
        ],
    ]
}

pub fn sub_4bff10_upgrade(
    controller: u32,
    flag_bit1: bool,
    mut submit: impl FnMut(u32, &[(usize, i32)]) -> u32,
) -> Option<([u32; 4], [u32; 2])> {
    let configs = sub_4bff10_config(flag_bit1);
    let mut ids = [0u32; 4];
    for (slot, cfg) in configs.iter().enumerate() {
        ids[slot] = submit(controller, cfg);
    }
    let mut low_words = [0u32; 4];
    low_words[0] = ids[0] & 0xFFFF;
    low_words[1] = ids[1] & 0xFFFF;
    low_words[2] = ids[2] & 0xFFFF;
    low_words[3] = ids[3] & 0xFFFF;
    let dword1 = (ids[0] & 0xFFFF) | ((ids[1] & 0xFFFF) << 16);
    let dword2 = (ids[2] & 0xFFFF) | ((ids[3] & 0xFFFF) << 16);
    let words = [dword1 & 0xFFFF, dword1 >> 16, dword2 & 0xFFFF, dword2 >> 16];
    Some((words, [low_words[0], low_words[2]]))
}

// ---------------------------------------------------------------------------
// 0x004C1570 - target mode/timer state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4c1570State {
    pub cc0: u32,
    pub ccc: u32,
    pub cd0: u32,
    pub d60: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c1570Input {
    pub target_ok: bool,
    pub same_target: bool,
    pub mode: i32,
    pub other: i32,
    pub offset220_negative: bool,
    pub word420_nonzero: bool,
    pub g470c: bool,
    pub g4714: bool,
    pub g4718: bool,
    pub g4710: bool,
    pub field412_nonzero: bool,
}

pub fn sub_4c1570_upgrade(
    state: &mut Sub4c1570State,
    input: Sub4c1570Input,
    mut log: impl FnMut(&'static str),
) {
    if !(input.target_ok && input.same_target) {
        return;
    }
    if !(input.mode <= 1 || input.other == 2) {
        log("4C1850");
        log("4C1890");
        return;
    }
    if !input.offset220_negative {
        state.cd0 = 0;
        if input.word420_nonzero {
            log("4C1850");
            log("4C1890");
            state.ccc = 0;
            return;
        }
        if state.ccc != 0 {
            if input.field412_nonzero {
                log("4C1760(10000)");
                state.cc0 = 2;
            }
            state.ccc = 0;
        }
        if state.d60 != 0 {
            state.d60 -= 1;
            if state.d60 == 1 {
                log("4C1850");
            }
        }
        if state.ccc == 0 && state.cd0 == 0 && input.g470c {
            log("4C11B0");
        }
        if state.cc0 > 0 {
            state.cc0 -= 1;
        } else {
            if input.g4714 {
                log("4C0960");
            } else if input.g4718 {
                log("4C0CB0");
            }
            state.cc0 = 0;
        }
        if input.g4710 {
            log("4C1030");
        }
    } else if state.cd0 == 0 {
        log("4C1850");
        log("4C1890");
        state.cd0 = 1;
    }
}

// ---------------------------------------------------------------------------
// 0x004C1AE0 - UI/race defaults
// ---------------------------------------------------------------------------

pub fn sub_4c1ae0_defaults() -> Vec<(u32, i32)> {
    let mut out = vec![
        (0x7C3C9C, 3),
        (0x7C3CA0, 5),
        (0x7C3CA4, 1),
        (0x7C4CEC, 2),
        (0x7C4D04, 2),
        (0x7C4D00, 7),
        (0x7C3D24, 640),
        (0x7C3D28, 16),
        (0x7C3D38, 1),
        (0x7C3D3C, 2),
        (0x7C3D40, 3),
        (0x7C4D38, 4),
    ];
    for slot in 0..5 {
        out.push((0x7C3D10 + slot as u32 * 4, 100));
    }
    out.push((0x7C3D60, 0x3f800000));
    out.push((0x7274F4, 0x3f800000));
    out
}

// ---------------------------------------------------------------------------
// 0x004C2030 - 6308-byte configuration validation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4c2030Plan {
    pub loaded: bool,
    pub copied: usize,
    pub rebuild: bool,
    pub reset_defaults: bool,
    pub effective_mode: i32,
    pub trigger_4c2200: bool,
}

pub fn sub_4c2030_upgrade(
    size: usize,
    option_mode: i32,
    stored_mode: i32,
    force_mode3: bool,
    global_5b9a50: bool,
) -> Sub4c2030Plan {
    let valid = size == 6308 && option_mode == stored_mode;
    let rebuild = !valid;
    let effective_mode = if force_mode3 { 3 } else { stored_mode };
    Sub4c2030Plan {
        loaded: valid,
        copied: if size == 6308 { 6308 } else { 0 },
        rebuild,
        reset_defaults: rebuild,
        effective_mode,
        trigger_4c2200: global_5b9a50,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade44_sub_4a8480_text_and_edit() {
        let a = sub_4a8480_upgrade(
            10,
            20,
            Some("SPD"),
            30,
            Some(42),
            1,
            Some("km"),
            Some("mph"),
            false,
            false,
            None,
            0,
        );
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].text, "SPD");
        assert_eq!((a[0].x, a[0].y, a[0].color), (10, 20, 0xFF34F9D5));
        assert_eq!(
            (&a[1].text, a[1].x, a[1].color),
            (&"42 km".to_string(), 40, 0xFF34F9D5)
        );
        let b = sub_4a8480_upgrade(
            10,
            20,
            None,
            30,
            Some(42),
            2,
            Some("km"),
            Some("mph"),
            true,
            false,
            None,
            0,
        );
        assert_eq!(b[0].text, "42 mph");
        assert_eq!(b[0].color, 0xFFFFE440);
        let c = sub_4a8480_upgrade(1, 2, None, 0, Some(7), 0, None, None, false, false, None, 0);
        assert_eq!(c[0].text, "7");
        let d = sub_4a8480_upgrade(
            0,
            0,
            None,
            0,
            Some(7),
            0,
            None,
            None,
            false,
            true,
            Some("edit"),
            99,
        );
        assert!(d[0].editable);
        assert_eq!((&d[0].text, d[0].x, d[0].aux), (&"edit".to_string(), 0, 99));
        assert!(
            sub_4a8480_upgrade(0, 0, None, 0, None, 0, None, None, false, false, None, 0)
                .is_empty()
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4a8ec0_byte_text_and_edit() {
        let a = sub_4a8ec0_upgrade(
            10,
            20,
            Some("THR"),
            20,
            Some(5),
            1,
            Some("g"),
            Some("pct"),
            false,
            false,
            None,
            0,
        );
        assert_eq!(a[0].text, "THR");
        assert_eq!(
            (a[1].text.as_str(), a[1].x, a[1].color),
            ("5 g", 30, 0xFF34F9D5)
        );
        let b = sub_4a8ec0_upgrade(
            0,
            0,
            None,
            0,
            Some(250),
            2,
            None,
            Some("pct"),
            true,
            false,
            None,
            0,
        );
        assert_eq!(b[0].text, "250 pct");
        assert_eq!(b[0].color, 0xFFFFE440);
        let c = sub_4a8ec0_upgrade(
            5,
            6,
            Some("X"),
            7,
            Some(1),
            0,
            None,
            None,
            false,
            true,
            Some("abc"),
            12,
        );
        assert_eq!(c.len(), 2);
        assert!(c[1].editable);
        assert_eq!((c[1].text.as_str(), c[1].x, c[1].aux), ("abc", 12, 12));
        assert!(
            sub_4a8ec0_upgrade(0, 0, None, 0, None, 0, None, None, false, false, None, 0)
                .is_empty()
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4b2750_entry_and_frame() {
        assert_eq!(
            sub_4b2750_format_entry("A", false, false),
            ("A".to_string(), 0xFF908080)
        );
        assert_eq!(
            sub_4b2750_format_entry("A", true, false),
            ("<A>".to_string(), u32::MAX)
        );
        assert_eq!(
            sub_4b2750_format_entry("A", false, true),
            ("<A>".to_string(), u32::MAX)
        );
        assert_eq!(sub_4b2750_show_frame(1, 1, 10, 5, 0), None);
        assert_eq!(
            sub_4b2750_show_frame(3, 0, 5, 5, 0),
            Some((false, 0xFF505050, 0xFF000000))
        );
        assert_eq!(
            sub_4b2750_show_frame(3, 1, 5, 5, 0),
            Some((true, 0xFFAA00AA, 0xFFAA5000))
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4b5fe0_fade_clamp_overhead() {
        assert_eq!(sub_4b5fe0_fade(100.0), 95.0);
        assert_eq!(sub_4b5fe0_fade(100.0).to_bits(), 0x42be0000);
        assert_eq!(sub_4b5fe0_fade(0.005), 0.0);
        assert_eq!(sub_4b5fe0_fade(-100.0), -95.0);
        assert_eq!(sub_4b5fe0_clamp_sample(-1), 0);
        assert_eq!(sub_4b5fe0_clamp_sample(70000), 0x10000);
        assert_eq!(sub_4b5fe0_clamp_sample(100), 100);
        assert_eq!(sub_4b5fe0_overhead_y(100, 10), 80);
    }

    #[test]
    fn retail_align_upgrade44_sub_4b64f0_tick_decay_integrate() {
        let mut prev = 0;
        assert_eq!(sub_4b64f0_tick_delta(&mut prev, 4066), 0);
        assert_eq!(prev, 4066);
        assert_eq!(sub_4b64f0_tick_delta(&mut prev, 4070), 4);
        assert_eq!(prev, 4070);
        let mut expected = 100.0f32;
        for _ in 0..3 {
            expected *= f32::from_bits(0x3f7ae148);
        }
        assert_eq!(sub_4b64f0_decay(100.0, 3), expected);
        assert_eq!(sub_4b64f0_decay(1200.0, 3), 1200.0);
        assert_eq!(sub_4b64f0_integrate(128.0, 1), 1.0);
        assert_eq!(sub_4b64f0_integrate(1.0, 128), 1.0);
    }

    #[test]
    fn retail_align_upgrade44_sub_4b7290_pick_and_direct() {
        let mut seq = [1u32, 4].into_iter();
        assert_eq!(
            sub_4b7290_pick_index(10, Some(1), |_| seq.next().unwrap()),
            Some(4)
        );
        assert_eq!(sub_4b7290_pick_index(2, Some(1), |_| 1), Some(1));
        assert_eq!(sub_4b7290_pick_index(0, None, |_| 0), None);
        assert_eq!(sub_4b7290_direct_car_id(1), Some(0));
        assert_eq!(sub_4b7290_direct_car_id(2), Some(1));
        assert_eq!(sub_4b7290_direct_car_id(5), Some(2));
        assert_eq!(sub_4b7290_direct_car_id(3), None);
    }

    #[test]
    fn retail_align_upgrade44_sub_4b8900_colors() {
        let table = [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 3), Some([5, 6, 7, 8]));
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 8), Some([5, 6, 7, 8]));
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 9), Some([1, 2, 3, 4]));
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 10), Some([1, 2, 3, 4]));
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 13), Some([1, 2, 3, 4]));
        assert_eq!(sub_4b8900_indexed_color(&[], 7, 3), None);
        assert_eq!(sub_4b8900_indexed_color(&table, 7, 4), None);
    }

    #[test]
    fn retail_align_upgrade44_sub_4be620_move_and_confirm() {
        assert_eq!(sub_4be620_move(0, 19200), 0);
        assert_eq!(sub_4be620_move(2, 19712), 3);
        assert_eq!(sub_4be620_move(3, 19712), 3);
        assert_eq!(sub_4be620_move(2, 999), 2);
        assert_eq!(sub_4bf6a0_move(2, 5, 19712), 3);
        assert_eq!(sub_4bf6a0_move(4, 5, 19712), 4);
        assert_eq!(sub_4bf6a0_move(0, 5, 19200), 0);
        assert_eq!(sub_4bf6a0_move(9, 5, 1), 4);
        assert_eq!(sub_4bf6a0_confirm(13, true, 2, 5), Some(2));
        assert_eq!(sub_4bf6a0_confirm(13, false, 2, 5), None);
        assert_eq!(sub_4bf6a0_confirm(13, true, 5, 5), None);
        assert_eq!(sub_4bf6a0_confirm(12, true, 2, 5), None);
    }

    #[test]
    fn retail_align_upgrade44_sub_4bff10_controller_configs() {
        let cfg = sub_4bff10_config(true);
        assert!(cfg[0].contains(&(21, 90)));
        assert!(cfg[1].contains(&(7, 29412)));
        assert!(cfg[2].contains(&(7, 100000)));
        assert_eq!(cfg[3].iter().filter(|(_, v)| *v == 10000).count(), 8);
        assert!(!sub_4bff10_config(false)[0].contains(&(21, 90)));
        let mut calls = 0;
        let mut seen = Vec::new();
        let (words, low) = sub_4bff10_upgrade(2, true, |controller, fields| {
            calls += 1;
            seen.push((controller, fields[0].1));
            100 * calls
        })
        .unwrap();
        assert_eq!(calls, 4);
        assert_eq!(
            seen.iter().map(|c| c.0).collect::<Vec<_>>(),
            vec![2, 2, 2, 2]
        );
        assert_eq!(low, [100, 300]);
        assert_eq!(words, [100, 200, 300, 400]);
    }

    #[test]
    fn retail_align_upgrade44_sub_4c1570_branches() {
        let mut state = Sub4c1570State {
            cc0: 0,
            ccc: 0,
            cd0: 0,
            d60: 2,
        };
        let mut events: Vec<&'static str> = Vec::new();
        let mut input = Sub4c1570Input {
            target_ok: true,
            same_target: true,
            mode: 1,
            other: 0,
            offset220_negative: false,
            word420_nonzero: false,
            g470c: true,
            g4714: true,
            g4718: false,
            g4710: true,
            field412_nonzero: true,
        };
        sub_4c1570_upgrade(&mut state, input, |e| events.push(e));
        assert_eq!(events, vec!["4C1850", "4C11B0", "4C0960", "4C1030"]);
        assert_eq!(state.d60, 1);
        assert_eq!(state.cc0, 0);
        events.clear();
        state.cc0 = 0;
        state.ccc = 5;
        sub_4c1570_upgrade(&mut state, input, |e| events.push(e));
        assert!(events.contains(&"4C1760(10000)"));
        assert_eq!(state.cc0, 1);
        events.clear();
        input.word420_nonzero = true;
        sub_4c1570_upgrade(&mut state, input, |e| events.push(e));
        assert_eq!(events, vec!["4C1850", "4C1890"]);
        events.clear();
        input.word420_nonzero = false;
        input.offset220_negative = true;
        state.cd0 = 0;
        sub_4c1570_upgrade(&mut state, input, |e| events.push(e));
        assert_eq!(events, vec!["4C1850", "4C1890"]);
        assert_eq!(state.cd0, 1);
        events.clear();
        input.same_target = false;
        sub_4c1570_upgrade(&mut state, input, |e| events.push(e));
        assert!(events.is_empty());
    }

    #[test]
    fn retail_align_upgrade44_sub_4c1ae0_defaults() {
        let d = sub_4c1ae0_defaults();
        let get = |addr: u32| d.iter().find(|(a, _)| *a == addr).map(|(_, v)| *v);
        assert_eq!(get(0x7C3CA0), Some(5));
        assert_eq!(get(0x7C3CA4), Some(1));
        assert_eq!(get(0x7C3C9C), Some(3));
        assert_eq!(get(0x7C4CEC), Some(2));
        assert_eq!(get(0x7C4D04), Some(2));
        assert_eq!(get(0x7C4D00), Some(7));
        assert_eq!(get(0x7C3D24), Some(640));
        assert_eq!(get(0x7C3D28), Some(16));
        assert_eq!(get(0x7C3D60), Some(0x3f800000));
        assert_eq!(get(0x7274F4), Some(0x3f800000));
        assert_eq!(
            d.iter()
                .filter(|(a, v)| (*a >= 0x7C3D10 && *a <= 0x7C3D20) && *v == 100)
                .count(),
            5
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4c2030_config_validation() {
        let a = sub_4c2030_upgrade(6308, 1, 1, false, false);
        assert!(
            a.loaded
                && !a.rebuild
                && !a.reset_defaults
                && a.copied == 6308
                && a.effective_mode == 1
        );
        let b = sub_4c2030_upgrade(6307, 1, 1, false, true);
        assert!(!b.loaded && b.rebuild && b.reset_defaults && b.trigger_4c2200);
        let c = sub_4c2030_upgrade(6308, 1, 2, true, false);
        assert!(c.rebuild && c.effective_mode == 3 && c.loaded == false);
        let d = sub_4c2030_upgrade(6308, 1, 1, true, false);
        assert!(d.loaded && d.effective_mode == 3 && !d.rebuild);
    }

    #[test]
    fn retail_align_upgrade44_sub_4c3570_select_and_copy() {
        let mode = sub_4c3570_choose_mode(&mut [2u32, 3, 0, 5].into_iter(), |x| x);
        assert_eq!(mode, 5);
        let table: [u32; 24] = [
            0, 0, 0, 0, 11, 0, 33, 44, 0, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let fixed = sub_4c3570_upgrade(&table, false, [9, 8, 7, 6], 77, false, 0);
        assert_eq!(
            (fixed.v20, fixed.v32, fixed.v36, fixed.v24, fixed.v28, fixed.v104),
            (11, 33, 44, 0, 1, 77)
        );
        assert_eq!(fixed.v44, [1, 2, 3, 4]);
        assert_eq!(fixed.colors, [0u8; 4]);
        let measured = sub_4c3570_upgrade(&table, true, [9, 8, 7, 6], 77, true, 0);
        assert_eq!(measured.colors, [9, 8, 7, 6]);
        assert_eq!(measured.random_mode_used, true);
    }

    #[test]
    fn retail_align_upgrade44_sub_4c41b0_grid_plan() {
        let a = sub_4c41b0_grid_plan(1, 7, 2);
        assert_eq!((a.filled, a.requested, a.remaining), (1, 2, 5));
        let b = sub_4c41b0_grid_plan(2, 6, 2);
        assert_eq!((b.filled, b.requested, b.remaining), (2, 2, 4));
        let c = sub_4c41b0_grid_plan(3, 5, -1);
        assert_eq!((c.filled, c.requested, c.remaining), (5, 0, 3));
        let d = sub_4c41b0_grid_plan(0, 7, 99);
        assert_eq!((d.filled, d.requested, d.remaining), (1, 7, 0));
    }

    #[test]
    fn retail_align_upgrade44_sub_4c45c0_seed_order() {
        let mut order = [0u32; 17];
        assert!(sub_4c45c0_seed_order(&mut order));
        assert_eq!(
            order,
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
        );
        assert!(!sub_4c45c0_seed_order(&mut order));
        let mut other = [7u32; 17];
        assert!(!sub_4c45c0_seed_order(&mut other));
        assert_eq!(other, [7u32; 17]);
    }

    #[test]
    fn retail_align_upgrade44_sub_4c4b30_plan() {
        let a = sub_4c4b30_plan(0, 4);
        assert_eq!((a.filled, a.retry_limit), (1, 4));
        let b = sub_4c4b30_plan(1, 4);
        assert_eq!((b.filled, b.retry_limit), (2, 4));
        let c = sub_4c4b30_plan(3, 5);
        assert_eq!((c.filled, c.retry_limit), (5, 2));
        let d = sub_4c4b30_plan(2, 20);
        assert_eq!((d.filled, d.retry_limit), (8, 2));
    }

    #[test]
    fn retail_align_upgrade44_sub_4c9050_series_and_angle() {
        let s = sub_4c9050_series(1e-7);
        assert_eq!(s[0].to_bits(), 0x399d4952);
        assert_eq!(s[1].to_bits(), 0x3f666666);
        assert_eq!(s[2].to_bits(), 0x4528c000);
        assert_eq!(s[3].to_bits(), 0x4af73140);
        assert_eq!(s[4].to_bits(), 0x50b50c92);
        assert_eq!(s[5].to_bits(), 0x56849ab5);
        assert!((sub_4c9050_parse_angle(360.0) - 1.0).abs() < 1e-5);
        assert!((sub_4c9050_parse_angle(180.0) - 0.5).abs() < 1e-5);
        assert_eq!(sub_4c9050_angle_offset(), -0.25);
    }
}

// ---------------------------------------------------------------------------
// 0x004C3570 - selector offsets and mode table
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4c3570Fields {
    pub v20: i32,
    pub v24: i32,
    pub v100: i32,
    pub v32: i32,
    pub v36: i32,
    pub v28: i32,
    pub v44: [i32; 4],
    pub v104: i32,
    pub colors: [u8; 4],
    pub random_mode_used: bool,
}

pub fn sub_4c3570_choose_mode(
    mut rand: impl Iterator<Item = u32>,
    mut map: impl FnMut(u32) -> u32,
) -> u32 {
    loop {
        let raw = rand.next().unwrap_or(1);
        let value = map(raw) & 7;
        if value != 0 && value != 2 && value != 3 {
            return value;
        }
    }
}

pub fn sub_4c3570_upgrade(
    table: &[u32; 24],
    force_random: bool,
    measured: [u8; 4],
    a2: i32,
    _copy_table_offsets: bool,
    _chosen: u32,
) -> Sub4c3570Fields {
    let colors = if force_random {
        measured
    } else {
        let b = table[8].to_le_bytes();
        [b[0], b[1], b[2], b[3]]
    };
    Sub4c3570Fields {
        v20: table[4] as i32,
        v24: 0,
        v100: 0,
        v32: table[6] as i32,
        v36: table[7] as i32,
        v28: 1,
        v44: [
            table[9] as i32,
            table[10] as i32,
            table[11] as i32,
            table[12] as i32,
        ],
        v104: a2,
        colors,
        random_mode_used: force_random,
    }
}

// ---------------------------------------------------------------------------
// 0x004C41B0 - grid seeding plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c41b0Plan {
    pub filled: u32,
    pub requested: u32,
    pub remaining: u32,
}

pub fn sub_4c41b0_grid_plan(mode: u32, riders: u32, request: i32) -> Sub4c41b0Plan {
    let filled = match mode {
        0 | 1 => 1,
        2 => 2,
        3 | 4 => riders.min(8),
        _ => 0,
    };
    let open = 8u32.saturating_sub(filled);
    let requested = if request < 0 {
        0
    } else {
        (request as u32).min(open)
    };
    Sub4c41b0Plan {
        filled,
        requested,
        remaining: open - requested,
    }
}

// ---------------------------------------------------------------------------
// 0x004C45C0 - identity order seeding
// ---------------------------------------------------------------------------

pub fn sub_4c45c0_seed_order(order: &mut [u32; 17]) -> bool {
    if order[0] != 0 || order.iter().enumerate().all(|(i, v)| *v == i as u32) {
        return false;
    }
    for (i, slot) in order.iter_mut().enumerate() {
        *slot = i as u32;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x004C4B30 - rider grid plan/retry limit
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c4b30Plan {
    pub filled: u32,
    pub retry_limit: u32,
}

pub fn sub_4c4b30_plan(mode: u32, active_riders: u32) -> Sub4c4b30Plan {
    let filled = match mode {
        0 => 1,
        1 => 2,
        2..=4 => active_riders.min(8),
        _ => 0,
    };
    Sub4c4b30Plan {
        filled,
        retry_limit: if mode <= 1 { 4 } else { 2 },
    }
}

// ---------------------------------------------------------------------------
// 0x004C9050 - radial series and angle parse
// ---------------------------------------------------------------------------

pub fn sub_4c9050_series(a4: f64) -> [f32; 6] {
    let mut out = [0.0f32; 6];
    let mut pow = 3000.0f64;
    for slot in &mut out {
        *slot = (a4 * pow) as f32;
        pow *= 3000.0;
    }
    out
}

pub fn sub_4c9050_parse_angle(raw: f32) -> f32 {
    raw * f32::from_bits(0x3b360b61)
}

pub fn sub_4c9050_angle_offset() -> f32 {
    -0.25
}

// ---------------------------------------------------------------------------
// 0x004CE1A0 - visible sub-image batch collection
// ---------------------------------------------------------------------------

pub fn sub_4ce1a0_collect_batches(mode: u32, dim: bool, two: bool) -> Option<(u32, Vec<(u8, u8)>)> {
    if mode == 0 {
        return None;
    }
    let flags = 64 | 2 | if two || !dim { 8 } else { 0 } | if two { 0 } else { 1 };
    if dim {
        return Some((flags, vec![(2, 1)]));
    }
    let mut cells = Vec::with_capacity(144);
    if two || mode == 1 {
        for i in 0..12u8 {
            for j in 0..12u8 {
                cells.push((i, j));
            }
        }
    }
    Some((flags, cells))
}

// ---------------------------------------------------------------------------
// 0x004CEB30 - display speed and bucket label
// ---------------------------------------------------------------------------

pub fn sub_4ceb30_scaled_speed(v: u32) -> u32 {
    (5 * v) / 6
}

pub fn sub_4ceb30_label(scaled: u32) -> u32 {
    if scaled <= 4250 {
        400
    } else if scaled <= 4750 {
        450
    } else if scaled <= 5000 {
        500
    } else if scaled <= 8250 {
        800
    } else if scaled <= 8750 {
        850
    } else {
        900
    }
}

// ---------------------------------------------------------------------------
// 0x004D1950 - camera vector scaling and 3x3 transform
// ---------------------------------------------------------------------------

pub fn sub_4d1950_upgrade(v: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    let scaled = v.map(|x| x * -77.0f32);
    [
        m[0][0] * scaled[0] + m[0][1] * scaled[1] + m[0][2] * scaled[2],
        m[1][0] * scaled[0] + m[1][1] * scaled[1] + m[1][2] * scaled[2],
        m[2][0] * scaled[0] + m[2][1] * scaled[1] + m[2][2] * scaled[2],
    ]
}

// ---------------------------------------------------------------------------
// 0x004D24C0 - row shift and safe divide
// ---------------------------------------------------------------------------

pub fn sub_4d24c0_div(value: f32, divisor: f32) -> Option<f32> {
    if divisor == 0.0 {
        None
    } else {
        Some(value / divisor)
    }
}

pub fn sub_4d24c0_shift_row(row: [f32; 4], scroll: f32, rise: f32) -> [f32; 4] {
    [row[0] - scroll, row[1], row[0], row[1] + rise]
}

// ---------------------------------------------------------------------------
// 0x004D2960 - rounded panel insets and edges
// ---------------------------------------------------------------------------

pub fn sub_4d2960_vertical_insets(a6: bool) -> (f32, f32) {
    if a6 {
        (72.0, 27.0)
    } else {
        (27.0, 27.0)
    }
}

pub fn sub_4d2960_edges(x: f32, y: f32, w: f32, h: f32, a6: bool) -> ([f32; 4], [f32; 4]) {
    let (top, bottom) = sub_4d2960_vertical_insets(a6);
    (
        [x, x + w, y + top, y + h - bottom],
        if a6 {
            [x, x + w, y + 72.0, y + h - 27.0]
        } else {
            [x, x + w, y + 27.0, y + h - 27.0]
        },
    )
}

// ---------------------------------------------------------------------------
// 0x004D3250 - speed cap, variant flags and label scale
// ---------------------------------------------------------------------------

pub fn sub_4d3250_speed_cap(value: i32, limit: i32) -> i32 {
    value.abs().min(limit)
}

pub fn sub_4d3250_variants(v: u32) -> (bool, bool) {
    (v == 3 || v == 1, v == 3 || v == 2)
}

pub fn sub_4d3250_label_scale(width: f32) -> (i32, i32) {
    ((width * 3.6f32) as i32, (width * 2.2369f32) as i32)
}

// ---------------------------------------------------------------------------
// 0x004D4490 - gear letter, high rpm and gauge colour
// ---------------------------------------------------------------------------

pub fn sub_4d4490_gear_letter(gear: i32) -> char {
    match gear {
        0 => 'R',
        1 => 'N',
        n => char::from_digit((n - 1) as u32, 10).unwrap_or('?'),
    }
}

pub fn sub_4d4490_high_rpm(current: i32, max: i32) -> bool {
    5 * max / 6 < current
}

pub fn sub_4d4490_gauge_color(red: bool, orange: bool) -> u32 {
    if red {
        (-1611005952i32) as u32
    } else if orange {
        (-1610941952i32) as u32
    } else {
        (-4144960i32) as u32
    }
}

// ---------------------------------------------------------------------------
// 0x004D4E80 - HUD label/timer/extra layout
// ---------------------------------------------------------------------------

pub fn sub_4d4e80_layout(
    rect: [i32; 4],
    label_w: i32,
    timer_w: i32,
    label_h: i32,
    timer_h: i32,
) -> ((i32, i32), (i32, i32), (i32, i32)) {
    let (x1, y0) = (rect[2], rect[1]);
    let label = (x1 - label_w / 2, y0 + label_h);
    let timer = (x1 - timer_w / 2, label.1 + timer_h);
    let extra = (x1 - timer_w / 2, timer.1 + timer_h);
    (label, timer, extra)
}

pub fn sub_4d4e80_replay_shift(tick: i32) -> f32 {
    tick as f32 * 0.5f32
}

// ---------------------------------------------------------------------------
// 0x004D5370 - strip anchors
// ---------------------------------------------------------------------------

pub fn sub_4d5370_anchors(w: i32, h: i32, variant: bool) -> (i32, i32, i32, i32) {
    let x = w / 2 - 7 * 18;
    let split = x + 8 * 18;
    let mut y = (h as f32 * 0.1f32) as i32;
    if variant {
        y += (h as f32 * 0.5f32) as i32;
    }
    (x, y, split, y)
}

// ---------------------------------------------------------------------------
// 0x004D6BF0 - backup row rect, replay shift, lap text
// ---------------------------------------------------------------------------

pub fn sub_4d6bf0_rect(rect: [i32; 4], backup_y0: Option<i32>, tick: i32) -> [i32; 4] {
    let shift = (tick as f32 * 0.5f32) as i32;
    let mut out = [rect[0], rect[1], rect[2], rect[3]];
    if let Some(y0) = backup_y0 {
        out[1] = y0;
        out[3] = y0 + (rect[3] - rect[1]);
    }
    out[0] += shift;
    out[2] += shift;
    out
}

pub fn sub_4d6bf0_lap_text(lap: u32) -> Option<String> {
    if lap > 0 {
        Some(format!("/{lap}"))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x004D6E40 - HUD quad normalisation
// ---------------------------------------------------------------------------

pub fn sub_4d6e40_quad(
    rect: [i32; 4],
    shift: i32,
    inset_x: i32,
    inset_top: i32,
    inset_bottom: i32,
) -> [i32; 4] {
    [
        rect[0] + inset_x,
        rect[1] + shift + inset_top,
        rect[2] - inset_x,
        rect[3] + shift + inset_bottom,
    ]
}

pub fn sub_4d6e40_inset(scale_a: f32, scale_b: f32) -> i32 {
    (scale_a * scale_b) as i32
}

// ---------------------------------------------------------------------------
// 0x004D6FE0 - list row quads
// ---------------------------------------------------------------------------

pub fn sub_4d6fe0_rows(
    x: i32,
    y0: i32,
    w: i32,
    h: i32,
    unit_x: i32,
    gap: i32,
    count: u32,
) -> Vec<[i32; 4]> {
    let x = x + unit_x * 4;
    let mut y = y0 + gap;
    let mut out = Vec::new();
    for _ in 0..count {
        out.push([x, y, x + w, y + h]);
        y += h;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004DDF90 - HUD glyph metrics
// ---------------------------------------------------------------------------

pub fn sub_4ddf90_metrics(
    ax: f32,
    bx: f32,
    ay: f32,
    by: f32,
    scale: f32,
    aspect: f32,
) -> (f32, f32, f32) {
    let dx = (ax - bx).abs();
    let dy = (ay - by).abs();
    (
        (ax + bx) * 0.5,
        (ay + by) * 0.5,
        dx.min(dy) * scale * aspect,
    )
}

// ---------------------------------------------------------------------------
// 0x004DF090 - driver binding + menu ring decoding
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4df090Binding {
    pub value: i16,
    pub active: bool,
}

pub fn sub_4df090_decode_driver_input(bindings: &[Sub4df090Binding]) -> [i16; 4] {
    let mut out = [0i16; 4];
    for (slot, binding) in bindings.iter().take(15).enumerate() {
        if binding.active {
            out[slot % 4] = binding.value.clamp(-32767, 32767);
        }
    }
    out
}

pub fn sub_4df090_decode_menu_mask(bindings: &[bool; 32]) -> u32 {
    let mut mask = 0u32;
    for (bit, active) in bindings.iter().enumerate() {
        if *active {
            mask |= 1 << bit;
        }
    }
    mask
}

pub fn sub_4df090_store_menu_mask(ring: &mut [u32; 8], cursor: &mut u32, mask: u32) {
    *cursor = cursor.wrapping_add(1);
    ring[(*cursor & 7) as usize] = mask;
}

// ---------------------------------------------------------------------------
// 0x004E1A40 - 24-byte record line parser
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4e1a40Record {
    pub packed: u32,
    pub offset4: i32,
    pub byte6: u8,
    pub byte7: u8,
    pub float12: f32,
    pub at16: i32,
    pub at20: i32,
    pub at24: i32,
}

pub fn sub_4e1a40_parse_line(line: &str) -> Option<Sub4e1a40Record> {
    let tok: Vec<&str> = line.split_whitespace().collect();
    if tok.len() != 11 {
        return None;
    }
    let n = |s: &str| -> Option<i64> {
        if let Some(h) = s.strip_prefix("0x") {
            i64::from_str_radix(h, 16).ok()
        } else {
            s.parse::<i64>().ok()
        }
    };
    let a = n(tok[0])? as u32;
    let b = n(tok[1])? as u32;
    let c = n(tok[2])? as u32;
    let d = n(tok[3])? as u32;
    Some(Sub4e1a40Record {
        packed: a | (b << 8) | (c << 16) | (d << 24),
        offset4: n(tok[4])? as i32,
        byte6: n(tok[5])? as u8,
        byte7: n(tok[6])? as u8,
        float12: tok[7].parse::<f32>().ok()?,
        at16: (n(tok[8])? as i32) << 6,
        at20: (n(tok[9])? as i32) << 6,
        at24: n(tok[10])? as i32,
    })
}

// ---------------------------------------------------------------------------
// 0x004E5630 - list predicate count and compare ordering
// ---------------------------------------------------------------------------

pub fn sub_4e5630_count(items: &[i32], predicate: impl Fn(i32) -> bool) -> usize {
    let mut count = 0;
    for &item in items {
        if !predicate(item) {
            break;
        }
        count += 1;
    }
    count
}

pub fn sub_4e5630_order(
    items: &[i32],
    mode: u32,
    compare: impl Fn(i32, i32) -> i32,
    target: i32,
) -> Vec<i32> {
    let mut out = items.to_vec();
    match mode {
        0 => {}
        1 => out.retain(|&x| compare(x, target) == 0),
        2 => out.sort_by(|a, b| compare(*b, *a).cmp(&0)),
        3 => out.sort_by(|a, b| compare(*a, *b).cmp(&0)),
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004E5DE0 - text scroller navigation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4e5de0State {
    pub top: i32,
    pub cursor: i32,
}

pub fn sub_4e5de0_nav(state: &mut Sub4e5de0State, key: u32, total: i32, max_visible: i32) -> bool {
    if total <= 0 || max_visible <= 0 {
        return false;
    }
    match key {
        0x5000 => {
            if state.cursor + 1 < total {
                state.cursor += 1;
            }
            if state.cursor >= state.top + max_visible {
                state.top = state.cursor - max_visible + 1;
            }
            true
        }
        0x4800 => {
            if state.cursor > state.top {
                state.cursor -= 1;
            } else if state.top > 0 {
                state.top -= 1;
                state.cursor -= 1;
                if state.cursor < 0 {
                    state.cursor = 0;
                }
            }
            true
        }
        0x5100 => {
            let max_top = (total - max_visible).max(0);
            state.top = (state.top + max_visible).min(max_top);
            state.cursor = state.top;
            true
        }
        0x4900 => {
            state.top = (state.top - max_visible).max(0);
            state.cursor = state.top;
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 0x004E6F80 - fade colour and clip flags
// ---------------------------------------------------------------------------

pub fn sub_4e6f80_color(count: u32, suppress: bool) -> u32 {
    if suppress {
        return 0;
    }
    let alpha = ((510 * count) / 24).min(255);
    (alpha << 24) | 0x00E2E2FF
}

pub fn sub_4e6f80_clip(z: f32, x: f32, y: f32) -> u8 {
    if z < 0.0 || z >= 1.0 {
        return 16;
    }
    let mut flags = 0u8;
    if y < 120.0 {
        flags |= 8;
    } else if y > 2040.0 {
        flags |= 4;
    }
    if x < 0.0 {
        flags |= 1;
    } else if x > 3840.0 {
        flags |= 2;
    }
    flags
}

// ---------------------------------------------------------------------------
// 0x004E7B80 - fade progress and second edge
// ---------------------------------------------------------------------------

pub fn sub_4e7b80_progress(a: f32) -> f32 {
    let v = if a >= 93.0 { 101.0 } else { a };
    v * 0.01f32
}

pub fn sub_4e7b80_second_edge(p: f32) -> f32 {
    (615.0 - 277.800262f32) * p + 277.800262f32
}

// ---------------------------------------------------------------------------
// 0x004E7FA0 - slides path prefix
// ---------------------------------------------------------------------------

pub fn sub_4e7fa0_join_prefix(prefix: &str) -> String {
    format!("{prefix}slides")
}

pub fn sub_4e7fa0_full_path(prefix: &str, qfs_suffix: &str) -> String {
    format!("{prefix}slides{qfs_suffix}")
}

// ---------------------------------------------------------------------------
// 0x004E8EC0 - loading-picture centre and scan accumulator
// ---------------------------------------------------------------------------

pub fn sub_4e8ec0_center(
    width: i32,
    height: i32,
    image_width: i32,
    image_height: i32,
    split: bool,
) -> (i32, i32) {
    let mut x = (width - image_width) / 2;
    let mut y = (height - image_height) / 2;
    if split {
        x -= image_width / 2;
        y -= image_height / 2;
    }
    (x, y)
}

pub fn sub_4e8ec0_step(acc: &mut u32, delta: u32) {
    *acc = acc.wrapping_add(delta);
}

pub fn sub_4e8ec0_split(acc: u32) -> (i32, u32) {
    ((acc >> 16) as i32, acc & 0xFFFF)
}

// ---------------------------------------------------------------------------
// 0x004E94A0 - showroom display entry
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4e94a0Plan {
    pub mounted: Vec<&'static str>,
    pub height: i32,
    pub stereo: bool,
    pub level: i32,
}

pub fn sub_4e94a0_upgrade(gate: u32, raw_level: i32, flags_8287c0: u32) -> Option<Sub4e94a0Plan> {
    if gate == 0 {
        return None;
    }
    let level = (raw_level - 1).clamp(1, 3);
    Some(Sub4e94a0Plan {
        mounted: vec!["sub_4E8EC0", "sub_41FD40"],
        height: 480,
        stereo: (flags_8287c0 & 8) != 0,
        level,
    })
}

// ---------------------------------------------------------------------------
// 0x004E9F60 - UI cache dirty checks
// ---------------------------------------------------------------------------

pub fn sub_4e9f60_primary_dirty(old: &[u8; 20], new: &[u8; 20], flags: u32) -> bool {
    if old == new {
        return false;
    }
    if flags & 1 != 0 {
        return true;
    }
    if flags & 2 != 0 {
        for i in (0..20).step_by(2) {
            if old[i..i + 2] != new[i..i + 2] {
                return true;
            }
        }
    }
    if flags & 4 != 0 {
        for i in (0..20).step_by(4) {
            if old[i..i + 4] != new[i..i + 4] {
                return true;
            }
        }
    }
    if flags & 8 != 0 {
        return old.iter().zip(new).any(|(a, b)| (a ^ b) & 0x80 != 0);
    }
    false
}

// ---------------------------------------------------------------------------
// 0x004EA310 - player sync flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4ea310Entry {
    pub active: bool,
    pub name: u32,
    pub extra: u32,
    pub word10: u32,
    pub strength: u8,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4ea310Sync {
    pub active_id: u32,
    pub name: u32,
    pub extra: u32,
    pub word10: u32,
    pub flags: u8,
}

pub fn sub_4ea310_upgrade(entries: &[Sub4ea310Entry; 8]) -> [Option<Sub4ea310Sync>; 8] {
    let mut out = [None; 8];
    for (i, entry) in entries.iter().enumerate() {
        if !entry.active || entry.name == 0xFFFF {
            continue;
        }
        let mut flags = 0u8;
        if entry.flags & 1 != 0 {
            flags |= 2 | 4 | 8;
        }
        if entry.flags & 0x40 != 0 {
            flags |= 16;
        }
        let _ = entry.strength;
        out[i] = Some(Sub4ea310Sync {
            active_id: (i as u32) + 1,
            name: entry.name.wrapping_add(12),
            extra: entry.extra.wrapping_add(24),
            word10: entry.word10,
            flags,
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004EB320 - streaming writer state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4eb320Sink {
    pub expected: u32,
    pub written: u32,
    pub done: bool,
    pub finalized: bool,
    pub closed: bool,
    pub is_file: bool,
    pub fail: bool,
}

impl Sub4eb320Sink {
    pub fn new(expected: u32, is_file: bool) -> Self {
        Self {
            expected,
            written: 0,
            done: false,
            finalized: false,
            closed: false,
            is_file,
            fail: false,
        }
    }
}

pub fn sub_4eb320_write(sink: &mut Sub4eb320Sink, bytes: &[u8]) -> i32 {
    if sink.fail {
        sink.done = true;
        sink.written = 0;
        return -1;
    }
    if sink.done {
        return 0;
    }
    let room = sink.expected.saturating_sub(sink.written) as usize;
    let take = room.min(bytes.len());
    sink.written += take as u32;
    if sink.written == sink.expected {
        sink.done = true;
        sink.finalized = true;
        if sink.is_file {
            sink.closed = true;
        }
    }
    take as i32
}

// ---------------------------------------------------------------------------
// 0x004BBC50 - 0.01 degree snap and percent rounding
// ---------------------------------------------------------------------------

pub fn sub_4bbc50_quantize(step: f32, value: f32) -> f32 {
    ((value / step).round()) * step
}

pub fn sub_4bbc50_percent(value: f32) -> i32 {
    ((value * 100.0).round() as i32).clamp(0, 100)
}

// ---------------------------------------------------------------------------
// 0x004BB080 - progress ratio
// ---------------------------------------------------------------------------

pub fn sub_4bb080_ratio(value_bits: u16, limit: u32) -> Option<f64> {
    if limit == 0 {
        return None;
    }
    if value_bits & 0x8000 != 0 {
        return Some(0.0);
    }
    let v = (value_bits as i32).min(limit as i32);
    Some(v as f64 / limit as f64)
}

// ---------------------------------------------------------------------------
// 0x004BAAA0 - 16.16 offset scale and axis delta
// ---------------------------------------------------------------------------

pub fn sub_4baaa0_scale_delta(delta_16_16: i32, scale: f64) -> i32 {
    ((delta_16_16 as f64 * scale) as i64 >> 16) as i32
}

pub fn sub_4baaa0_axis_offset(start: i32, end: i32) -> i32 {
    end - start
}

// ---------------------------------------------------------------------------
// 0x004DBC20 - vehicle segment projection and clipping
// ---------------------------------------------------------------------------

pub fn sub_4dbc20_color() -> u32 {
    (-13395627i32) as u32
}

pub fn sub_4dbc20_project(
    base: [i32; 2],
    dir: [i32; 2],
    mirror: bool,
    clip_x_max: Option<i32>,
) -> Option<([f32; 2], [f32; 2])> {
    let sign = if mirror { -1 } else { 1 };
    let p1 = [
        (base[0] + sign * 10 * dir[0]) as f32,
        (base[1] - 10 * dir[1]) as f32,
    ];
    let p2 = [
        (base[0] - sign * 10 * dir[0]) as f32,
        (base[1] + 10 * dir[1]) as f32,
    ];
    if let Some(max_x) = clip_x_max {
        let max_x = max_x as f32;
        if p1[0] > max_x && p2[0] > max_x {
            return None;
        }
        let mut q1 = p1;
        let mut q2 = p2;
        for (q, other) in [(&mut q1, p2), (&mut q2, p1)] {
            if q[0] > max_x {
                let t = (q[0] - max_x) / (q[0] - other[0]);
                q[1] = q[1] + t * (other[1] - q[1]);
                q[0] = max_x;
            }
        }
        return Some((q1, q2));
    }
    Some((p1, p2))
}

// ---------------------------------------------------------------------------
// 0x004E3610 - sample count and fade clamp
// ---------------------------------------------------------------------------

pub fn sub_4e3610_sample_count(x: f32) -> i32 {
    ((x * 12.0f32) as i32).clamp(3, 12)
}

pub fn sub_4e3610_fade(raw: f32) -> f32 {
    (raw * 5.0f32).clamp(0.05f32, 1.0f32)
}

#[cfg(test)]
mod tests2 {
    use super::*;

    #[test]
    fn retail_align_upgrade44_sub_4ce1a0_batches() {
        assert_eq!(sub_4ce1a0_collect_batches(0, true, false), None);
        let (flags, cells) = sub_4ce1a0_collect_batches(1, true, false).unwrap();
        assert_eq!(flags, 67);
        assert_eq!(cells, vec![(2, 1)]);
        let (flags2, cells2) = sub_4ce1a0_collect_batches(2, false, true).unwrap();
        assert_eq!(flags2, 74);
        assert_eq!(cells2.len(), 144);
        let (flags3, cells3) = sub_4ce1a0_collect_batches(1, false, false).unwrap();
        assert_eq!(flags3, 75);
        assert_eq!(cells3.len(), 144);
    }

    #[test]
    fn retail_align_upgrade44_sub_4ceb30_speed_labels() {
        assert_eq!(sub_4ceb30_scaled_speed(5100), 4250);
        assert_eq!(sub_4ceb30_scaled_speed(5101), 4250);
        assert_eq!(sub_4ceb30_scaled_speed(5102), 4251);
        for (v, expect) in [
            (4250, 400),
            (4251, 450),
            (4750, 450),
            (5000, 500),
            (5001, 800),
            (8250, 800),
            (8251, 850),
            (8750, 850),
            (8751, 900),
        ] {
            assert_eq!(sub_4ceb30_label(v), expect, "scaled {v}");
        }
    }

    #[test]
    fn retail_align_upgrade44_sub_4d1950_transform() {
        let unit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_4d1950_upgrade([1.0, 2.0, 3.0], unit),
            [-77.0, -154.0, -231.0]
        );
        let perm = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        assert_eq!(
            sub_4d1950_upgrade([1.0, 2.0, 3.0], perm),
            [-231.0, -77.0, -154.0]
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4d24c0_shift_div() {
        assert_eq!(sub_4d24c0_div(10.5, 2.0), Some(5.25));
        assert_eq!(sub_4d24c0_div(1.0, 0.0), None);
        assert_eq!(
            sub_4d24c0_shift_row([100.0, 20.0, 7.0, 9.0], 8.0, 15.0),
            [92.0, 20.0, 100.0, 35.0]
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4d2960_insets() {
        assert_eq!(sub_4d2960_vertical_insets(false), (27.0, 27.0));
        assert_eq!(sub_4d2960_vertical_insets(true), (72.0, 27.0));
        let (a, b) = sub_4d2960_edges(10.0, 20.0, 100.0, 200.0, false);
        assert_eq!(a, [10.0, 110.0, 47.0, 193.0]);
        assert_eq!(b, [10.0, 110.0, 47.0, 193.0]);
        let (c, _) = sub_4d2960_edges(10.0, 20.0, 100.0, 200.0, true);
        assert_eq!(c, [10.0, 110.0, 92.0, 193.0]);
    }

    #[test]
    fn retail_align_upgrade44_sub_4d3250_variants() {
        assert_eq!(sub_4d3250_speed_cap(-300, 250), 250);
        assert_eq!(sub_4d3250_speed_cap(100, 250), 100);
        assert_eq!(sub_4d3250_variants(1), (true, false));
        assert_eq!(sub_4d3250_variants(2), (false, true));
        assert_eq!(sub_4d3250_variants(3), (true, true));
        assert_eq!(sub_4d3250_variants(0), (false, false));
        assert_eq!(sub_4d3250_label_scale(5.0), (18, 11));
        assert_eq!(sub_4d3250_label_scale(10.0), (36, 22));
    }

    #[test]
    fn retail_align_upgrade44_sub_4d4490_gear_gauge() {
        assert_eq!(sub_4d4490_gear_letter(0), 'R');
        assert_eq!(sub_4d4490_gear_letter(1), 'N');
        assert_eq!(sub_4d4490_gear_letter(2), '1');
        assert_eq!(sub_4d4490_gear_letter(5), '4');
        assert!(!sub_4d4490_high_rpm(5000, 6000));
        assert!(sub_4d4490_high_rpm(5001, 6000));
        assert_eq!(sub_4d4490_gauge_color(false, false), (-4144960i32) as u32);
        assert_eq!(sub_4d4490_gauge_color(false, true), (-1610941952i32) as u32);
        assert_eq!(sub_4d4490_gauge_color(true, false), (-1611005952i32) as u32);
    }

    #[test]
    fn retail_align_upgrade44_sub_4d4e80_layout() {
        let (label, timer, extra) = sub_4d4e80_layout([20, 10, 60, 110], 20, 30, 10, 12);
        assert_eq!(label, (50, 20));
        assert_eq!(timer, (45, 32));
        assert_eq!(extra, (45, 44));
        assert_eq!(sub_4d4e80_replay_shift(8), 4.0);
    }

    #[test]
    fn retail_align_upgrade44_sub_4d5370_anchors() {
        assert_eq!(sub_4d5370_anchors(640, 480, false), (194, 48, 338, 48));
        assert_eq!(sub_4d5370_anchors(640, 480, true), (194, 288, 338, 288));
    }

    #[test]
    fn retail_align_upgrade44_sub_4d6bf0_rect_and_lap() {
        let r = sub_4d6bf0_rect([24, 10, 64, 110], None, 0);
        assert_eq!(r, [24, 10, 64, 110]);
        let shifted = sub_4d6bf0_rect([24, 10, 64, 110], Some(1), 20);
        assert_eq!(shifted, [34, 1, 74, 101]);
        let backup = sub_4d6bf0_rect([24, 10, 64, 110], Some(1), 0);
        assert_eq!(backup[3] - backup[1], 100);
        assert_eq!(sub_4d6bf0_lap_text(3), Some("/3".to_string()));
        assert_eq!(sub_4d6bf0_lap_text(0), None);
    }

    #[test]
    fn retail_align_upgrade44_sub_4d6e40_quad() {
        let q = sub_4d6e40_quad([10, 20, 110, 80], 500, 18, 9, 13);
        assert_eq!(q, [28, 529, 92, 593]);
        assert_eq!(
            sub_4d6e40_quad([10, 20, 110, 80], 0, 18, 9, 13),
            [28, 29, 92, 93]
        );
        assert_eq!(sub_4d6e40_inset(4.5, 4.0), 18);
    }

    #[test]
    fn retail_align_upgrade44_sub_4d6fe0_rows() {
        let rows = sub_4d6fe0_rows(10, 21, 100, 12, 1, 2, 3);
        assert_eq!(rows[0], [14, 23, 114, 35]);
        assert_eq!(rows[1][1], 35);
        assert_eq!(rows[2][1], 47);
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn retail_align_upgrade44_sub_4ddf90_metrics() {
        let (x, y, s) = sub_4ddf90_metrics(0.2, 0.8, 0.1, 0.7, 0.5, 0.75);
        assert!((x - 0.5).abs() < 1e-6 && (y - 0.4).abs() < 1e-6 && (s - 0.225).abs() < 1e-6);
        let (x, y, s) = sub_4ddf90_metrics(1.0, 2.0, 3.0, 4.0, 0.5, 0.25);
        assert_eq!((x, y, s), (1.5, 3.5, 0.125));
    }

    #[test]
    fn retail_align_upgrade44_sub_4df090_input() {
        let bindings = [Sub4df090Binding {
            value: 32767,
            active: true,
        }; 15];
        assert_eq!(
            sub_4df090_decode_driver_input(&bindings),
            [32767, 32767, 32767, 32767]
        );
        let zeros = [Sub4df090Binding {
            value: 0,
            active: false,
        }; 15];
        assert_eq!(sub_4df090_decode_driver_input(&zeros), [0; 4]);
        let mut bits = [false; 32];
        bits[0] = true;
        bits[31] = true;
        assert_eq!(sub_4df090_decode_menu_mask(&bits), 0x8000_0001);
        let mut ring = [0u32; 8];
        let mut cursor = 0x123u32;
        sub_4df090_store_menu_mask(&mut ring, &mut cursor, 99);
        assert_eq!(cursor, 0x124);
        assert_eq!(ring[4], 99);
        assert!(ring.iter().enumerate().all(|(i, v)| i == 4 || *v == 0));
    }

    #[test]
    fn retail_align_upgrade44_sub_4e1a40_parse() {
        let r = sub_4e1a40_parse_line("1 2 3 4 13 14 15 2.5 4 5 6").unwrap();
        assert_eq!(r.packed, 0x04030201);
        assert_eq!((r.offset4, r.byte6, r.byte7), (13, 14, 15));
        assert_eq!(r.float12, 2.5);
        assert_eq!((r.at16, r.at20, r.at24), (256, 320, 6));
        assert!(sub_4e1a40_parse_line("garbage").is_none());
        assert!(sub_4e1a40_parse_line("1 2 x 4 5 6 7 8 9 10 11").is_none());
    }

    #[test]
    fn retail_align_upgrade44_sub_4e5630_list_order() {
        assert_eq!(sub_4e5630_count(&[5, 6, 7, 8], |v| v > 0), 4);
        assert_eq!(sub_4e5630_count(&[5, 6, 7, 8], |v| v != 7), 2);
        assert_eq!(sub_4e5630_count(&[5, 6, 7, 8], |_| false), 0);
        assert_eq!(
            sub_4e5630_order(&[1, 2, 3], 0, |a, b| a.cmp(&b) as i32, 0),
            vec![1, 2, 3]
        );
        assert_eq!(
            sub_4e5630_order(&[1, 2, 3], 2, |a, b| a.cmp(&b) as i32, 1),
            vec![3, 2, 1]
        );
        assert_eq!(
            sub_4e5630_order(&[1, 2, 3], 3, |a, b| a.cmp(&b) as i32, -1),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4e5de0_scroll() {
        let mut s = Sub4e5de0State { top: 0, cursor: 0 };
        assert!(sub_4e5de0_nav(&mut s, 0x5000, 10, 3));
        assert_eq!(s, Sub4e5de0State { top: 0, cursor: 1 });
        s.cursor = 3;
        assert!(sub_4e5de0_nav(&mut s, 0x5000, 10, 3));
        assert_eq!(s, Sub4e5de0State { top: 2, cursor: 4 });
        assert!(sub_4e5de0_nav(&mut s, 0x4900, 10, 3));
        assert_eq!(s, Sub4e5de0State { top: 0, cursor: 0 });
        assert!(sub_4e5de0_nav(&mut s, 0x5100, 10, 3));
        assert_eq!(s.top, 3);
        s.top = 8;
        s.cursor = 8;
        assert!(sub_4e5de0_nav(&mut s, 0x5100, 11, 3));
        assert_eq!(s.top, 8);
        assert!(!sub_4e5de0_nav(&mut s, 0x4B00, 10, 3));
    }

    #[test]
    fn retail_align_upgrade44_sub_4e6f80_color_clip() {
        assert_eq!(sub_4e6f80_color(12, false), 0xFFE2E2FF);
        assert_eq!(sub_4e6f80_color(1, false), 0x15E2E2FF);
        assert_eq!(sub_4e6f80_color(13, false), 0xFFE2E2FF);
        assert_eq!(sub_4e6f80_color(12, true), 0);
        assert_eq!(sub_4e6f80_clip(0.5, 0.0, 120.0), 0);
        assert_eq!(sub_4e6f80_clip(0.5, 3841.0, 120.0), 2);
        assert_eq!(sub_4e6f80_clip(0.5, 0.0, 119.0), 8);
        assert_eq!(sub_4e6f80_clip(0.5, 0.0, 2041.0), 4);
        assert_eq!(sub_4e6f80_clip(1.0, 0.0, 120.0), 16);
        assert_eq!(sub_4e6f80_clip(-0.1, 0.0, 120.0), 16);
    }

    #[test]
    fn retail_align_upgrade44_sub_4e7b80_progress() {
        assert_eq!(sub_4e7b80_progress(50.0), 0.5);
        assert_eq!(sub_4e7b80_progress(100.0), 1.01);
        assert_eq!(sub_4e7b80_progress(93.0), 1.01);
        assert_eq!(sub_4e7b80_progress(92.999), 0.92999);
        assert_eq!(
            sub_4e7b80_second_edge(sub_4e7b80_progress(100.0)),
            sub_4e7b80_second_edge(sub_4e7b80_progress(93.0))
        );
        assert!(sub_4e7b80_second_edge(sub_4e7b80_progress(93.0)) > 6.0);
    }

    #[test]
    fn retail_align_upgrade44_sub_4e7fa0_paths() {
        assert_eq!(sub_4e7fa0_join_prefix("C:\\nfs4\\"), "C:\\nfs4\\slides");
        assert_eq!(sub_4e7fa0_join_prefix(""), "slides");
        assert_eq!(
            sub_4e7fa0_full_path("C:\\nfs4\\", "qfs=1"),
            "C:\\nfs4\\slidesqfs=1"
        );
    }

    #[test]
    fn retail_align_upgrade44_sub_4e8ec0_center_step() {
        assert_eq!(sub_4e8ec0_center(640, 480, 100, 50, false), (270, 215));
        assert_eq!(sub_4e8ec0_center(640, 480, 100, 50, true), (220, 190));
        assert_eq!(sub_4e8ec0_center(800, 600, 50, 40, false), (375, 280));
        let mut acc = 0u32;
        for _ in 0..4 {
            sub_4e8ec0_step(&mut acc, 32768);
        }
        assert_eq!(sub_4e8ec0_split(acc), (2, 0));
        let mut one = 0u32;
        sub_4e8ec0_step(&mut one, 1);
        assert_eq!(sub_4e8ec0_split(one), (0, 1));
        let mut two = 0u32;
        sub_4e8ec0_step(&mut two, 65536);
        assert_eq!(sub_4e8ec0_split(two), (1, 0));
        sub_4e8ec0_step(&mut two, 65536);
        assert_eq!(sub_4e8ec0_split(two), (2, 0));
    }

    #[test]
    fn retail_align_upgrade44_sub_4e94a0_showroom() {
        assert_eq!(sub_4e94a0_upgrade(0, 2, 9), None);
        let a = sub_4e94a0_upgrade(1, 4, 9).unwrap();
        assert_eq!(a.level, 3);
        assert!(a.stereo);
        assert_eq!(a.height, 480);
        assert_eq!(a.mounted, vec!["sub_4E8EC0", "sub_41FD40"]);
        let b = sub_4e94a0_upgrade(1, 2, 2).unwrap();
        assert_eq!(b.level, 1);
        assert!(!b.stereo);
        assert_eq!(sub_4e94a0_upgrade(1, 99, 0).unwrap().level, 3);
    }

    #[test]
    fn retail_align_upgrade44_sub_4e9f60_dirty() {
        let old = [1u8; 20];
        let same = [1u8; 20];
        let mut changed = old;
        changed[5] = 0x81;
        assert!(!sub_4e9f60_primary_dirty(&old, &same, 0xFF));
        assert!(sub_4e9f60_primary_dirty(&old, &changed, 1));
        assert!(sub_4e9f60_primary_dirty(&old, &changed, 2));
        assert!(sub_4e9f60_primary_dirty(&old, &changed, 8));
        assert!(!sub_4e9f60_primary_dirty(&old, &changed, 0));
    }

    #[test]
    fn retail_align_upgrade44_sub_4ea310_sync() {
        let mut entries = [Sub4ea310Entry {
            active: false,
            name: 0,
            extra: 0,
            word10: 0,
            strength: 0,
            flags: 0,
        }; 8];
        entries[0] = Sub4ea310Entry {
            active: true,
            name: 100,
            extra: 200,
            word10: 7,
            strength: 1,
            flags: 0x43,
        };
        entries[1] = Sub4ea310Entry {
            active: true,
            name: 0xFFFF,
            extra: 0,
            word10: 0,
            strength: 2,
            flags: 0x43,
        };
        let sync = sub_4ea310_upgrade(&entries);
        let first = sync[0].unwrap();
        assert_eq!(first.active_id, 1);
        assert_eq!(first.flags, 2 + 4 + 8 + 16);
        assert_eq!((first.name, first.extra, first.word10), (112, 224, 7));
        assert!(sync[1].is_none());
        assert!(sync[2..].iter().all(|s| s.is_none()));
    }

    #[test]
    fn retail_align_upgrade44_sub_4eb320_writer() {
        let mut mem = Sub4eb320Sink::new(5, false);
        assert_eq!(sub_4eb320_write(&mut mem, b"abc"), 3);
        assert_eq!((mem.written, mem.done, mem.finalized), (3, false, false));
        assert_eq!(sub_4eb320_write(&mut mem, b"de"), 2);
        assert_eq!((mem.written, mem.done, mem.finalized), (5, true, true));
        assert_eq!(sub_4eb320_write(&mut mem, b"x"), 0);
        assert_eq!(mem.written, 5);
        let mut file = Sub4eb320Sink::new(4, true);
        assert_eq!(sub_4eb320_write(&mut file, b"ab"), 2);
        assert_eq!(sub_4eb320_write(&mut file, b"cd"), 2);
        assert_eq!(
            (file.written, file.done, file.finalized, file.closed),
            (4, true, true, true)
        );
        let mut bad = Sub4eb320Sink::new(4, true);
        bad.fail = true;
        assert_eq!(sub_4eb320_write(&mut bad, b"ab"), -1);
        assert_eq!((bad.written, bad.done), (0, true));
    }

    #[test]
    fn retail_align_upgrade44_sub_4bbc50_quantize() {
        assert!((sub_4bbc50_quantize(0.01, 0.4567) - 0.46).abs() < 1e-6);
        assert_eq!(sub_4bbc50_percent(0.4567), 46);
        assert_eq!(sub_4bbc50_percent(0.0), 0);
        assert_eq!(sub_4bbc50_percent(1.0), 100);
        assert_eq!(sub_4bbc50_percent(1.5), 100);
        assert_eq!(sub_4bbc50_percent(-0.1), 0);
        assert_eq!(sub_4bbc50_percent(0.999), 100);
    }

    #[test]
    fn retail_align_upgrade44_sub_4bb080_ratio() {
        assert!((sub_4bb080_ratio(10, 19).unwrap() - 10.0 / 19.0).abs() < 1e-12);
        assert_eq!(sub_4bb080_ratio(25, 19), Some(1.0));
        assert_eq!(sub_4bb080_ratio(0x8000, 19), Some(0.0));
        assert_eq!(sub_4bb080_ratio(10, 0), None);
    }

    #[test]
    fn retail_align_upgrade44_sub_4baaa0_scale() {
        assert_eq!(sub_4baaa0_scale_delta(100 << 16, 1.5), 150);
        assert_eq!(sub_4baaa0_scale_delta(-(10 << 16), 1.5), -15);
        assert_eq!(sub_4baaa0_axis_offset(3, 11), 8);
    }

    #[test]
    fn retail_align_upgrade44_sub_4dbc20_project() {
        let (a, b) = sub_4dbc20_project([100, 100], [2, 1], false, None).unwrap();
        assert_eq!(a, [120.0, 90.0]);
        assert_eq!(b, [80.0, 110.0]);
        let (c, d) = sub_4dbc20_project([100, 100], [2, 1], true, None).unwrap();
        assert_eq!(c, [80.0, 90.0]);
        assert_eq!(d, [120.0, 110.0]);
        let (e, f) = sub_4dbc20_project([100, 100], [2, 1], false, Some(110)).unwrap();
        assert_eq!(e, [110.0, 95.0]);
        assert_eq!(f, [80.0, 110.0]);
        assert_eq!(
            sub_4dbc20_project([100, 100], [2, 1], false, Some(70)),
            None
        );
        assert_eq!(sub_4dbc20_color(), (-13395627i32) as u32);
    }

    #[test]
    fn retail_align_upgrade44_sub_4e3610_samples() {
        assert_eq!(sub_4e3610_sample_count(0.0), 3);
        assert_eq!(sub_4e3610_sample_count(0.3), 3);
        assert_eq!(sub_4e3610_sample_count(0.5), 6);
        assert_eq!(sub_4e3610_sample_count(1.0), 12);
        assert_eq!(sub_4e3610_sample_count(2.0), 12);
        assert_eq!(sub_4e3610_fade(0.0), 0.05f32);
        assert_eq!(sub_4e3610_fade(0.0) as f64, 0.05000000074505806);
        assert_eq!(sub_4e3610_fade(0.1), 0.5);
        assert_eq!(sub_4e3610_fade(0.5), 1.0);
        assert_eq!(sub_4e3610_fade(2.0), 1.0);
    }
}
