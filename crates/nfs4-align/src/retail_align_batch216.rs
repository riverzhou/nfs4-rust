//! Retail 4.50 alignment batch 216 (`0x00401000..0x0047FFFF`).
//!
//! Every item starts as an inventory row that is `untouched`, non-library,
//! non-thunk and `decompiled_ok`.  Bodies come from
//! `re/decompiled/all/*.c`; the numeric constants and initial words below were
//! read from `build/rdc/pairfinal.full.bin` (for example `dword_65A9D0 = 1087`,
//! `dbl_59326D = 7.5`, `dbl_593125 = 0.5`, `dbl_5933AD = 1024.0`, the viewport
//! bounds `0/3840/120/2040/1.0` and the FUN_ text-table words).
//!
//! Helpers isolate deterministic arithmetic, state transitions and record
//! layouts.  Tests compare integer words, IEEE-754 bit patterns and state only.
//! Rows whose core is a render/OS callback rather than the extracted kernel stay
//! `partial` in the batch ledger.

#![allow(dead_code)]

/// `sub_439C10`: the constant `1092616192` written into every entry of the
/// heights buffer (`f32` bits `0x4120_0000`, i.e. `10.0`).
pub const HEIGHT_ENTRY_BITS: u32 = 0x4120_0000;

/// `sub_439C10`: snapshot value of `dword_65A9D0` (number of lap nodes).
pub const PAIRFINAL_LAP_NODES: usize = 1087;

/// Builds the initialised heights buffer of `sub_439C10`: one `10.0f32` per lap
/// node, written with the `4 * dword_65A9D0` byte size.
pub fn sub_439c10_heights(count: usize) -> Vec<f32> {
    vec![f32::from_bits(HEIGHT_ENTRY_BITS); count]
}

// ---------------------------------------------------------------------------
// 0x00441840 -- pick the next race state for a driver slot
// ---------------------------------------------------------------------------

/// Inputs of `sub_441840` after replacing the global pointer reads by values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub441840Inputs {
    pub has_secondary: bool,
    pub secondary_state: u32,
    pub field6_nonzero: bool,
    pub flag_853b24_nonzero: bool,
    pub f2580_nonzero: bool,
    pub f2572_nonzero: bool,
    pub f1136_nonzero: bool,
    pub slot_matches: bool,
}

/// `sub_441840` state-selection kernel.  Returns the state passed to
/// `sub_43DC80` (or the forced 24 after a 24 -> 0 transition).
pub fn sub_441840_next_state(inputs: &Sub441840Inputs) -> u32 {
    let v15 = if inputs.has_secondary {
        inputs.secondary_state
    } else {
        0
    };
    let v14 = if inputs.field6_nonzero {
        if inputs.flag_853b24_nonzero {
            23
        } else if inputs.f2580_nonzero {
            0
        } else if inputs.f2572_nonzero {
            7
        } else if inputs.f1136_nonzero && inputs.slot_matches {
            24
        } else {
            0
        }
    } else if v15 == 31 {
        if inputs.flag_853b24_nonzero {
            23
        } else {
            31
        }
    } else {
        0
    };
    if v15 == 24 && v14 == 0 {
        24
    } else {
        v14
    }
}

// ---------------------------------------------------------------------------
// 0x00441D20 -- attract-mode animation state machine
// ---------------------------------------------------------------------------

/// The nine-state machine of `sub_441D20` (`dword_661980` 0..8).  `wave` is
/// `dword_661978`, `counter` is `dword_661988`, `active` is `dword_5B04E0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemoCycleState {
    pub state: u32,
    pub wave: f32,
    pub counter: u32,
    pub active: u32,
    pub flag_1984: u32,
    pub flag_197c: u32,
}

impl DemoCycleState {
    pub fn new() -> Self {
        Self {
            state: 0,
            wave: 0.0,
            counter: 0,
            active: 0,
            flag_1984: 0,
            flag_197c: 0,
        }
    }
}

impl Default for DemoCycleState {
    fn default() -> Self {
        Self::new()
    }
}

/// Steps `sub_441D20` once.  Returns `true` when the `sub_441C40` callback is
/// due on this state (2, 5 and 8).  `screen_active` is `dword_825D84 != 0`;
/// `keys_ready` represents `byte_5C3B08 != 0 && byte_5C3AE9 != 0` in state 0.
pub fn sub_441d20_step(state: &mut DemoCycleState, screen_active: bool, keys_ready: bool) -> bool {
    if !screen_active {
        return false;
    }
    let mut callback = false;
    match state.state {
        0 => {
            if keys_ready {
                state.state = 1;
                state.wave = 0.0;
                state.active = 1;
                state.counter = 0;
                state.flag_1984 = 0;
                state.flag_197c = 0;
            }
        }
        1 => state.state = 2,
        2 => {
            state.state = 1;
            callback = true;
            state.wave += 0.03125;
            state.counter += 1;
            if state.counter > 31 {
                state.state = 3;
            }
        }
        3 => {
            state.active = 0;
            state.counter = 0;
            state.flag_1984 = 0;
            state.state = 4;
            state.wave = 0.0;
        }
        4 => state.state = 5,
        5 => {
            state.state = 4;
            callback = true;
            state.wave += 0.03125;
            state.counter += 1;
            if state.counter > 31 {
                state.active = 1;
                state.wave = 0.0;
                state.state = 6;
            }
        }
        6 => {
            state.active = 0;
            state.flag_197c = 1;
            state.counter = 0;
            state.flag_1984 = 0;
            state.state = 7;
            state.wave = 0.0;
        }
        7 => state.state = 8,
        8 => {
            state.state = 7;
            callback = true;
            state.wave += 0.03125;
            state.counter += 1;
            if state.counter > 31 {
                state.active = 1;
                state.wave = 0.0;
                state.state = 0;
            }
        }
        _ => {}
    }
    callback
}

// ---------------------------------------------------------------------------
// 0x00442780 -- vehicle-menu availability flags
// ---------------------------------------------------------------------------

/// Inputs of `sub_442780` (the boolean feature predicates are passed in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VehicleMenuInputs {
    /// `sub_472A50() != 0`: clears the showcase item's enable bit.
    pub showcase_forbidden: bool,
    /// `sub_472EA0() != 0 || sub_473090() == 1`.
    pub color_edit_allowed: bool,
    /// `sub_472BE0() == 0 || sub_472C30() != 0`.
    pub convertible_branch: bool,
    /// `sub_472C30() != 0`.
    pub convertible_forced: bool,
    /// `sub_472EA0() != 0`.
    pub compare_allowed: bool,
}

/// The flag byte values written by `sub_442780` (starting from zeroed items).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VehicleMenuFlags {
    pub showcase: u8,
    pub car_color_select: u8,
    pub car_color_change: u8,
    pub convertible_a: u8,
    pub convertible_b: u8,
    pub car_compare: u8,
    pub color_toggle: u32,
}

/// Flag kernel of `sub_442780`: OR/AND masks `0x81`, `0x7E`, `1` and the two
/// convertible option items, plus `dword_7C4BA0` (the colour toggle).
pub fn sub_442780_flags(inputs: &VehicleMenuInputs) -> VehicleMenuFlags {
    let mut showcase = 0u8;
    showcase |= 1;
    if inputs.showcase_forbidden {
        showcase &= !1;
    }
    let car_color_select = if inputs.color_edit_allowed { 0x81 } else { 0 };
    let car_color_change = if inputs.color_edit_allowed { 1 } else { 0 };
    let (convertible_a, convertible_b) = if inputs.convertible_branch {
        (1u8, 1u8)
    } else {
        (0u8, 0u8)
    };
    let mut color_toggle = 0u32;
    if inputs.convertible_branch {
        color_toggle = 0;
    }
    if inputs.convertible_forced {
        color_toggle = 1;
    }
    VehicleMenuFlags {
        showcase,
        car_color_select,
        car_color_change,
        convertible_a,
        convertible_b,
        car_compare: u8::from(inputs.compare_allowed),
        color_toggle,
    }
}

// ---------------------------------------------------------------------------
// 0x00443FE0 -- two-slot menu table selection
// ---------------------------------------------------------------------------

/// The two widget tables referenced by `dword_661A0C`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuTable {
    First,
    Second,
}

/// Result of planning one `sub_443FE0` call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub443fe0Outcome {
    pub accepted: bool,
    pub mode: u32,
    pub table: Option<MenuTable>,
    pub writes_selected_mode: Option<u32>,
    pub writes_active_mode: Option<u32>,
    pub calls_49dd00: bool,
    pub runs_443e20: bool,
}

/// Mode arbitration of `sub_443FE0`: `mode_a08` is `dword_661A08`,
/// `mode_a04` is `dword_661A04`.  Modes 1..3 resolve to a widget table
/// (`1,3 -> First`, `2 -> Second`), mode 4 is accepted without a redirect,
/// anything else is rejected with 1.
pub fn sub_443fe0_plan(
    mode_a08: u32,
    mode_a04: u32,
    dword_729284_nonzero: bool,
) -> Sub443fe0Outcome {
    let resolved = match mode_a08 {
        1 => Some((1, Some(MenuTable::First), Some(1u32), None)),
        2 => Some((2, Some(MenuTable::Second), Some(2), None)),
        3 => Some((3, Some(MenuTable::First), Some(3), None)),
        4 => Some((4, None, None, None)),
        _ => match mode_a04 {
            1 => Some((1, Some(MenuTable::First), None, Some(1))),
            2 => Some((2, Some(MenuTable::Second), None, Some(2))),
            3 => Some((3, Some(MenuTable::First), None, Some(3))),
            _ => None,
        },
    };
    let Some((mode, table, writes_selected_mode, selection)) = resolved else {
        return Sub443fe0Outcome {
            accepted: false,
            mode: 0,
            table: None,
            writes_selected_mode: None,
            writes_active_mode: None,
            calls_49dd00: false,
            runs_443e20: false,
        };
    };
    let writes_active_mode = if mode_a08 <= 3 && mode_a08 >= 1 {
        None
    } else {
        Some(selection.unwrap_or(mode))
    };
    Sub443fe0Outcome {
        accepted: true,
        mode,
        table,
        writes_selected_mode,
        writes_active_mode,
        calls_49dd00: dword_729284_nonzero,
        runs_443e20: matches!(mode, 1..=3),
    }
}

// ---------------------------------------------------------------------------
// 0x004456E0 -- traffic car resource selection
// ---------------------------------------------------------------------------

/// Which car archive `sub_4456E0` loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficResource {
    TrafficSsv,
    TrafficPursuit,
    KnocCarViv,
    Single(u32),
}

/// Selects the traffic resource from `dword_7C4D30 & 2`, the mode word at
/// `dword_7C4D34`, and the car id at `*(a1 + 20)`.
pub fn sub_4456e0_resource(flag_mask: u32, mode_word: u32, car_id: u32) -> TrafficResource {
    if flag_mask & 2 != 0 {
        if mode_word >= 15 {
            if mode_word > 20 {
                TrafficResource::KnocCarViv
            } else {
                TrafficResource::TrafficPursuit
            }
        } else {
            TrafficResource::TrafficSsv
        }
    } else if car_id > 0x31 {
        if (500..=599).contains(&car_id) {
            TrafficResource::TrafficPursuit
        } else {
            TrafficResource::TrafficSsv
        }
    } else {
        TrafficResource::Single(car_id)
    }
}

// ---------------------------------------------------------------------------
// 0x004469D0 -- quad corner arithmetic
// ---------------------------------------------------------------------------

/// The four independently computed corner terms of `sub_4469D0`:
/// `(a8 - a1, a2 + a8, a3 + a10, a10 - a4)`.
pub fn sub_4469d0_corners(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a8: f32,
    a10: f32,
) -> (f32, f32, f32, f32) {
    (a8 - a1, a2 + a8, a3 + a10, a10 - a4)
}

// ---------------------------------------------------------------------------
// 0x00448680 -- racer reset field plan
// ---------------------------------------------------------------------------

/// Unconditionally zeroed dword offsets of `sub_448680`.
pub const SUB_448680_ZERO_OFFSETS: [usize; 23] = [
    88, 92, 96, 424, 428, 1064, 1068, 1072, 1088, 1092, 1096, 1136, 2336, 2344, 2348, 2412, 2416,
    2420, 2424, 2428, 2432, 2572, 2576,
];

/// Deterministic part of the `sub_448680` racer reset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RacerResetPlan {
    pub zeros: &'static [usize],
    pub word_420: u16,
    pub byte_422: u8,
    pub dword_424: i32,
    pub word_1449_mask: u8,
    pub float_432: f32,
    pub dword_436: u32,
    pub float_440: f32,
    pub copied_676128: u32,
    pub free_sizes: [u32; 2],
}

/// `sub_448680`: clears the listed racer words, initialises `+420 = 1` and the
/// three copied constants, duplicates `dword_676128` into `+460/+464`, clears
/// bit 0 of the byte at `+1449` and requests free blocks of 44 and 16 bytes.
pub fn sub_448680_plan(
    flt_5c3a30: f32,
    dword_5c3a34: u32,
    flt_5c3a38: f32,
    dword_676128: u32,
) -> RacerResetPlan {
    RacerResetPlan {
        zeros: &SUB_448680_ZERO_OFFSETS,
        word_420: 1,
        byte_422: 0,
        dword_424: 0,
        word_1449_mask: 0xFE,
        float_432: flt_5c3a30,
        dword_436: dword_5c3a34,
        float_440: flt_5c3a38,
        copied_676128: dword_676128,
        free_sizes: [44, 16],
    }
}

// ---------------------------------------------------------------------------
// 0x00448C20 -- five-lap neighbour sampling sweep
// ---------------------------------------------------------------------------

/// One sampled candidate of `sub_448C20`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeighborProbe {
    pub lap: usize,
    pub neighbor: u32,
    pub value: f32,
    /// `true` for the `(double)v16 * v20 + ...` branch, `false` for the negated
    /// `-(double)v16 * v13 - ...` branch.
    pub positive: bool,
}

/// Per-lap rates and limits read from the track table in `sub_448C20`:
/// `(v11, v12, v13, v20)`.
pub type NeighborLapParams = (u32, u32, f32, f32);

/// Runs the deterministic five-lap sweep of `sub_448C20`.  Each lap emits
/// `v16 = 0..max(v11, v12) - 1`, first the positive sample when `v16 <= v12`,
/// then the negative sample when `v16 <= v11`.  After a lap without a hit the
/// neighbour advances by one (reverse when `dword_7C4CF0 != 0`) modulo
/// `dword_65A9D0` (1087 in pairfinal).  The callback stops the sweep when it
/// returns `true`.
pub fn sub_448c20_sweep(
    start_neighbor: u32,
    wrap_count: u32,
    reverse: bool,
    half_step: f64,
    mut params: impl FnMut(usize) -> Option<NeighborLapParams>,
    mut probe: impl FnMut(&NeighborProbe) -> bool,
) -> (Vec<NeighborProbe>, bool) {
    let mut samples = Vec::new();
    if wrap_count == 0 {
        return (samples, false);
    }
    let mut neighbor = start_neighbor % wrap_count;
    for lap in 0..5 {
        let Some((v11, v12, v13, v20)) = params(lap) else {
            break;
        };
        let limit = v11.max(v12);
        for index in 0..limit {
            if index <= v12 {
                let value = index as f64 * f64::from(v20) + f64::from(v20) * half_step;
                let sample = NeighborProbe {
                    lap,
                    neighbor,
                    value: value as f32,
                    positive: true,
                };
                samples.push(sample);
                if probe(&sample) {
                    return (samples, true);
                }
            }
            if index <= v11 {
                let value = -(index as f64 * f64::from(v13)) - f64::from(v13) * half_step;
                let sample = NeighborProbe {
                    lap,
                    neighbor,
                    value: value as f32,
                    positive: false,
                };
                samples.push(sample);
                if probe(&sample) {
                    return (samples, true);
                }
            }
        }
        neighbor = if reverse {
            if neighbor == 0 {
                wrap_count - 1
            } else {
                neighbor - 1
            }
        } else if neighbor + 1 >= wrap_count {
            0
        } else {
            neighbor + 1
        };
    }
    (samples, false)
}

// ---------------------------------------------------------------------------
// 0x0044B9F0 -- clamp the steering assist factor
// ---------------------------------------------------------------------------

/// Dump constants used by `sub_44B9F0`.
pub const STEER_GATE_MIN: f32 = 0.9;
pub const STEER_GAIN: f64 = 7.5;
pub const STEER_CENTER_OFFSET: f32 = -0.15;
pub const STEER_ABS_SLOPE: f32 = 6.0;
pub const STEER_OUTPUT_SCALE: f32 = 0.1;
pub const STEER_ASSIST_SCALE: f32 = 0.022_369_863;
pub const STEER_BOOST: f32 = 2.5;

/// Racer fields read by the `sub_44B9F0` kernel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteeringAssistInputs {
    pub word_420: u16,
    pub field_128: f32,
    pub field_412: f32,
    pub field_1280: f32,
    pub field_1296: f32,
    pub field_1300: f32,
    pub byte_505: u8,
    pub byte_1918: u8,
    pub dword_7c4bec: u32,
    pub dword_2048: u32,
}

fn clamp01(value: f32) -> f32 {
    value.max(0.0).min(1.0)
}

/// `sub_44B9F0(result, a2)`: returns zero when the driver is inactive or the
/// threshold at `+128` is below 0.9.  Otherwise it clamps
/// `max((abs(f1280) - 0.15) * 6, gain) * 0.1` to `0..1`, where `gain` is
/// `f1296 * 7.5` for `a2 < 2` and `f1300` otherwise.  Modes above 1 with the
/// assist flags set replace the value with `clamp(f412 * 0.022369863)` and
/// optionally multiply by 2.5.
pub fn sub_44b9f0_steering_assist(a2: u32, inputs: &SteeringAssistInputs) -> f32 {
    if inputs.word_420 != 0 || inputs.field_128 < STEER_GATE_MIN {
        return 0.0;
    }
    let gain = if a2 >= 2 {
        inputs.field_1300
    } else {
        inputs.field_1296 * STEER_GAIN as f32
    };
    let shape = (inputs.field_1280.abs() + STEER_CENTER_OFFSET) * STEER_ABS_SLOPE;
    let mut value = clamp01(shape.max(gain) * STEER_OUTPUT_SCALE);
    if inputs.dword_7c4bec > 1 && (inputs.byte_505 & 2) != 0 && inputs.dword_2048 == 2 {
        if (inputs.byte_1918 & 0x20) != 0 && a2 < 2 {
            value = clamp01(inputs.field_412 * STEER_ASSIST_SCALE);
        }
        if (inputs.byte_1918 & 0x40) != 0 && a2 >= 2 {
            value = clamp01(inputs.field_412 * STEER_ASSIST_SCALE);
            if (inputs.byte_1918 & 0x10) != 0 {
                value = (value * STEER_BOOST).min(1.0);
            }
        }
    }
    value
}

// ---------------------------------------------------------------------------
// 0x0045FFA0 -- results-panel rectangle and gradient colours
// ---------------------------------------------------------------------------

/// Rectangle written by `sub_45FFA0`: `dword_6817F0 = 151`,
/// `dword_6817F4 = 281`, `dword_6817F8 = 490`, `dword_6817FC = 416`.
pub const SUB_45FFA0_RECT: [i32; 4] = [151, 281, 490, 416];
/// First four colour dwords of `sub_45FFA0`.
pub const SUB_45FFA0_HEADER_COLORS: [u32; 4] = [0x7F00_0008, 0x7F00_0008, 0x7F00_0011, 0x7F00_0011];
/// The two alternating gradient colours (seven repeats each).
pub const SUB_45FFA0_BAR_COLORS: [u32; 2] = [0xFF00_0040, 0xFF00_0008];

/// Deterministic plan of `sub_45FFA0`: the visible flag is the only other
/// state written (`dword_6817EC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub45ffa0Plan {
    pub rect: [i32; 4],
    pub header_colors: [u32; 4],
    pub bar_colors: [u32; 2],
    pub bar_pairs: usize,
    pub visible: u32,
}

/// `sub_45FFA0`: returns `None` when `word_82650E != 0` or `dword_826518 == 0`.
/// Otherwise it lays out the fixed rectangle and sets `dword_6817EC = 1` only
/// when the `sub_4ECA00(135, 281)` probe is non-zero and the `sub_480190()`
/// probe is zero.  The draw list itself is fixed (one header call and seven
/// alternating colour pairs).
pub fn sub_45ffa0_plan(
    word_82650e: u16,
    dword_826518: u32,
    area_probe_nonzero: bool,
    secondary_probe_nonzero: bool,
) -> Option<Sub45ffa0Plan> {
    if word_82650e != 0 || dword_826518 == 0 {
        return None;
    }
    let visible = u32::from(area_probe_nonzero && !secondary_probe_nonzero);
    Some(Sub45ffa0Plan {
        rect: SUB_45FFA0_RECT,
        header_colors: SUB_45FFA0_HEADER_COLORS,
        bar_colors: SUB_45FFA0_BAR_COLORS,
        bar_pairs: 7,
        visible,
    })
}

// ---------------------------------------------------------------------------
// 0x00462970 -- candidate sums for the car-select display
// ---------------------------------------------------------------------------

/// Result of the deterministic `sub_462970` accumulation loop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub462970Plan {
    /// `v13`, the running float sum.
    pub sum: f32,
    /// True when the `i == 0 && v10 != 0` branch diverted to the winner
    /// callback instead of adding the first value.
    pub winner_branch: bool,
    /// Value OR-ed into the two widget flag bytes and removed again in mode 2.
    pub widget_mask: u8,
    pub final_sum_skipped: bool,
}

/// `sub_462970` accumulation: the loop stops at the first `fabs(value) == 0`
/// or after 8 slots.  Slot 0 is skipped (and the winner callback runs) when
/// `v10 != 0`; every other visited value is added to a float accumulator.
/// `mode_is_two` represents `sub_453090(v4) == 2`, which clears the `0x80`
/// widget bit and skips the final sum call.
pub fn sub_462970_plan(samples: &[f32; 8], v10_nonzero: bool, mode_is_two: bool) -> Sub462970Plan {
    let mut sum = 0.0f32;
    let mut winner_branch = false;
    for (index, &value) in samples.iter().enumerate() {
        if value.abs() == 0.0 {
            break;
        }
        if index != 0 || !v10_nonzero {
            sum += value;
        } else {
            winner_branch = true;
        }
    }
    Sub462970Plan {
        sum,
        winner_branch,
        widget_mask: if mode_is_two { 0 } else { 0x80 },
        final_sum_skipped: mode_is_two,
    }
}

// ---------------------------------------------------------------------------
// 0x00462BA0 -- copy the selected car-record words
// ---------------------------------------------------------------------------

/// The five globals written when the list index matches the selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectedCarRecord {
    pub dword_7c4ce4: i32,
    pub dword_7c4cf4: i32,
    pub dword_7c4cfc: i32,
    pub dword_7c4cf8: i32,
    pub dword_7c4cf0: i32,
}

/// `sub_462BA0`: record `i` starts at `v4[7*i + 28]`; the selected record
/// copies fields `+28,+31,+29,+30,+32` to `7C4CE4,7C4CF4,7C4CFC,7C4CF8,7C4CF0`.
pub fn sub_462ba0_select(
    records: &[[i32; 7]],
    selected: Option<usize>,
) -> Option<SelectedCarRecord> {
    let index = selected?;
    let record = records.get(index)?;
    Some(SelectedCarRecord {
        dword_7c4ce4: record[0],
        dword_7c4cf4: record[3],
        dword_7c4cfc: record[1],
        dword_7c4cf8: record[2],
        dword_7c4cf0: record[4],
    })
}

// ---------------------------------------------------------------------------
// 0x00463F30 -- choose the unique menu candidate
// ---------------------------------------------------------------------------

/// Result category of the `sub_463F30` selection scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub463f30Status {
    /// `v15 < 2`: the host has fewer than two entries.
    NoHost,
    /// A record with `v9[2] != -1 && v9[1721] == dword_7C4CDC` exists.
    Conflict,
    /// Otherwise the count of `sub_473030() == v17` matches.
    Ready { matching: usize },
}

/// Scans the candidate records of `sub_463F30`.  The host and conflict checks
/// happen before the candidate count, and `v16` is 2 exactly when one record
/// matches `v17` (otherwise 1).
pub fn sub_463f30_scan(
    host_count_ge_two: bool,
    has_conflict: bool,
    matching: usize,
) -> (Sub463f30Status, u32) {
    if !host_count_ge_two {
        return (Sub463f30Status::NoHost, 1);
    }
    if has_conflict {
        return (Sub463f30Status::Conflict, 1);
    }
    let v16 = if matching == 1 { 2 } else { 1 };
    (Sub463f30Status::Ready { matching }, v16)
}

// ---------------------------------------------------------------------------
// 0x00466410 -- trailing-racer countdown sum
// ---------------------------------------------------------------------------

/// Returns `(-sum)` over `i = 1..=racer_count + 1` where `i > v7`, mirroring
/// the float accumulator in `sub_466410` that feeds `sub_476B80`.  `values[i]`
/// is the per-index `sub_475E20()` result (index 0 is unused).
pub fn sub_466410_trailing_sum(v7: i32, racer_count: i32, values: &[i32]) -> f32 {
    let mut sum = 0.0f64;
    let limit = racer_count.saturating_add(1);
    for i in 1..=limit {
        if v7 < i {
            if let Some(&value) = values.get(i as usize) {
                sum += f64::from(value);
            }
        }
    }
    -(sum as f32)
}

// ---------------------------------------------------------------------------
// 0x004673B0 -- update progress and status text
// ---------------------------------------------------------------------------

/// Text-category selected by the `sub_4673B0` switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateScreenKind {
    Initializing,
    VerifyingFile,
    CheckingForUpdates,
    Downloading,
    Installing,
    Finished,
    Quit,
}

/// The deterministic part of one `sub_4673B0` state evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4673b0Plan {
    pub kind: UpdateScreenKind,
    pub percent: Option<u32>,
    pub return_code: u32,
    pub clears_flag_when_7c3c10: bool,
    pub dynamic_message: bool,
}

/// `sub_4673B0(a1)`: state 3 formats `"Downloading Updates %d/%d..."` and
/// writes `100 * v37 / v36`; state 4 sets 100; state 5 sets 100 and finishes;
/// state 7 returns 10; states 8, 9, 10 and the default copy dynamic error
/// strings into the message buffer.
pub fn sub_4673b0_plan(state: u32, v37: u32, v36: u32) -> Sub4673b0Plan {
    let mut plan = Sub4673b0Plan {
        kind: UpdateScreenKind::Finished,
        percent: None,
        return_code: 0,
        clears_flag_when_7c3c10: true,
        dynamic_message: false,
    };
    match state {
        0 => plan.kind = UpdateScreenKind::Initializing,
        1 => plan.kind = UpdateScreenKind::VerifyingFile,
        2 => plan.kind = UpdateScreenKind::CheckingForUpdates,
        3 => {
            plan.kind = UpdateScreenKind::Downloading;
            plan.percent = Some(100u32.wrapping_mul(v37) / v36);
        }
        4 => {
            plan.kind = UpdateScreenKind::Installing;
            plan.percent = Some(100);
        }
        5 => {
            plan.kind = UpdateScreenKind::Finished;
            plan.percent = Some(100);
        }
        7 => {
            plan.kind = UpdateScreenKind::Quit;
            plan.return_code = 10;
        }
        8 | 9 | 10 => {
            plan.kind = UpdateScreenKind::Finished;
            plan.dynamic_message = true;
        }
        _ => plan.dynamic_message = true,
    }
    plan
}

// ---------------------------------------------------------------------------
// 0x00468010 -- label colour, shadow and clipping arithmetic
// ---------------------------------------------------------------------------

/// Colour words of `sub_468010`: `-13305387` and `-7104`, both OR-ed with
/// `0xFF000000`, then optionally replaced by the `0x66000000` highlight top.
pub fn sub_468010_color(a2_nonzero: bool, highlighted: bool) -> u32 {
    let mut color = if a2_nonzero {
        (-7104i32) as u32
    } else {
        (-13305387i32) as u32
    };
    color |= 0xFF00_0000;
    if highlighted {
        color = (color & 0x00FF_FFFF) | 0x6600_0000;
    }
    color
}

/// Vertical layout of `sub_468010`: `box_width` is the value at `+102`,
/// `text_width` / `char_width` are the two `sub_49F240` measurements, and
/// `text_len` is the string length without the terminator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub468010Vertical {
    pub y: i32,
    pub overflow_chars: i32,
    pub truncated: bool,
}

/// Vertical centring and overhang arithmetic of `sub_468010`.
pub fn sub_468010_vertical(
    mut y: i32,
    box_width: i32,
    text_width: i32,
    char_width: i32,
    text_len: i32,
) -> Sub468010Vertical {
    let half_box = box_width / 2;
    if text_width + 27 <= box_width {
        y += half_box + 1 - text_width / 2;
        return Sub468010Vertical {
            y,
            overflow_chars: 0,
            truncated: false,
        };
    }
    let mut overflow = (text_width + 27 - half_box) / char_width.max(1);
    let mut truncated = false;
    let mut count = text_len - 1;
    if text_len - 1 < overflow {
        count = text_len - 1;
        overflow = count;
        truncated = true;
    }
    Sub468010Vertical {
        y,
        overflow_chars: overflow,
        truncated,
    }
}

/// `sub_468010` shadow x for the non-network branch:
/// `((*(a1+12) >> 16) + (*(a1+42) >> 16)) - 90`.
pub fn sub_468010_shadow_x(field_12: i32, field_42: i32) -> i32 {
    (field_12 >> 16) + (field_42 >> 16) - 90
}

// ---------------------------------------------------------------------------
// 0x0046D4A0 -- mouse-init tail constants
// ---------------------------------------------------------------------------

/// The five-dword device descriptor passed to the DirectInput vtable call in
/// `sub_46D4A0`: `{20, 16, 0, 0, 32}`.
pub const SUB_46D4A0_DESC: [u32; 5] = [20, 16, 0, 0, 32];

/// Tail plan of `sub_46D4A0` after the DirectInput calls succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub46d4a0Tail {
    pub desc: [u32; 5],
    pub clears: [u32; 2],
    pub post_reset_call: (i32, i32),
    pub alloc_size: u32,
    pub callback_address: u32,
}

/// `sub_46D4A0` LABEL_19 tail: clears `689518/68951C`, calls
/// `sub_46D6E0(480, 0)`, returns 1.  The successful new-device path also
/// stores the descriptor above, allocates 32 bytes and registers `sub_46F240`.
pub fn sub_46d4a0_tail() -> Sub46d4a0Tail {
    Sub46d4a0Tail {
        desc: SUB_46D4A0_DESC,
        clears: [0, 0],
        post_reset_call: (480, 0),
        alloc_size: 32,
        callback_address: 0x0046_F240,
    }
}

// ---------------------------------------------------------------------------
// 0x0046FDD0 and 0x00470020 -- nine FUN_ text-field anchors
// ---------------------------------------------------------------------------

/// The word-table rows consumed by `sub_46FDD0` / `sub_470020`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextAnchorWords {
    /// `word_5B9268` (x anchor of the first item, used with `+ 156`).
    pub first_x: i32,
    /// `word_5B9258, 5B925A, ... 5B9266` (x anchors of items 2..10, `+ 150`).
    pub remaining_x: [i32; 8],
    /// `word_5B927E, 5B926E .. 5B927C` (y anchors in item order).
    pub y: [i32; 9],
}

/// The nine y words and ten x words read from the pairfinal snapshot: every
/// word is `6` for the x anchors and `90` for the y anchors.
pub const PAIRFINAL_FUN_TEXT_WORDS: TextAnchorWords = TextAnchorWords {
    first_x: 6,
    remaining_x: [6; 8],
    y: [90; 9],
};

/// Both routines set `dword_7419EC = 1`.
pub const FUN_TEXT_FLAG_VALUE: u32 = 1;

fn fun_text_layout(words: &TextAnchorWords) -> [(i32, i32); 9] {
    let mut layout = [(0, 0); 9];
    layout[0] = (words.first_x + 156, words.y[0]);
    for index in 1..9 {
        layout[index] = (words.remaining_x[index - 1] + 150, words.y[index]);
    }
    layout
}

/// `sub_46FDD0`: item 1 uses `word_5B9268 + 156`, items 2..10 use their
/// `word_5B9258..word_5B9266 + 150`; the y words are `5B927E, 5B926E..927C`
/// (with the two halves of `dword_5B9274` for items 5/6).
pub fn sub_46fdd0_layout(words: &TextAnchorWords) -> [(i32, i32); 9] {
    fun_text_layout(words)
}

/// `sub_470020`: same arithmetic as `sub_46FDD0` on the `_0` string set.
pub fn sub_470020_layout(words: &TextAnchorWords) -> [(i32, i32); 9] {
    fun_text_layout(words)
}

// ---------------------------------------------------------------------------
// 0x00470AC0 -- audio-test retry state machine
// ---------------------------------------------------------------------------

/// The fourteen constant dwords `unk_5B2DF0..unk_5B2E24` passed as the audio
/// test parameters in reverse argument order.
pub const SUB_470AC0_WORDS: [u32; 14] = [
    49152, 16383, 621, 622, 57344, 0, 8192, 24576, 40960, 278, 276, 277, 279, 280,
];

/// `sub_42E1F0(dword_5CF098[0], 8, 127, 64)`; the snapshot word is 0.
pub const SUB_470AC0_SOUND: [i32; 4] = [0, 8, 127, 64];

/// `dword_689DEC` (active) and `dword_689DF4` (retry counter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioTestState {
    pub active: bool,
    pub retry: u32,
}

/// Outcome of one `sub_470AC0` step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioTestStep {
    Idle,
    /// Show the widget and play the `(0,8,127,64)` sound, keeping the test.
    Play,
    /// Hide the widget / stop the test (`dword_689DEC = 0`).
    Stop,
}

/// `sub_470AC0` after the `sub_54AFB0` probe: mode 1 stops immediately
/// (`dword_689DF0 = 0`); mode 0 stops at the second retry, mode 2 at the
/// fifth; any other mode leaves the state alone.
pub fn sub_470ac0_step(state: &mut AudioTestState, mode: u32, probe_ok: bool) -> AudioTestStep {
    if !state.active || !probe_ok {
        return AudioTestStep::Idle;
    }
    match mode {
        1 => {
            state.active = false;
            state.retry = 0;
            AudioTestStep::Stop
        }
        0 => {
            state.retry += 1;
            if state.retry < 2 {
                AudioTestStep::Play
            } else {
                state.active = false;
                AudioTestStep::Stop
            }
        }
        2 => {
            state.retry += 1;
            if state.retry < 5 {
                AudioTestStep::Play
            } else {
                state.active = false;
                AudioTestStep::Stop
            }
        }
        _ => AudioTestStep::Idle,
    }
}

// ---------------------------------------------------------------------------
// 0x00470DE0 -- audio cue selection
// ---------------------------------------------------------------------------

/// One of the two `sub_41F4C0` / `sub_4200A0` cue forms used by `sub_470DE0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub470de0Action {
    /// `sub_41F4C0(10, value, a2)`
    Play10(i32),
    /// `sub_4200A0(98, arg, a2, flag)`
    Play98 { id: i32, arg: i32, flag: i32 },
}

/// Pairfinal/global inputs of `sub_470DE0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub470de0Inputs {
    /// `dword_729284 == 0` (the branch that never touches `5AEBF2`).
    pub local_mode: bool,
    pub dword_7c3cf0: i32,
    pub dword_5cea70: u32,
    pub dword_7c3cfc: i32,
    pub byte_5aebf1_nonzero: bool,
    pub byte_5aebf2_nonzero: bool,
    pub dword_5aebfc: u32,
    pub dword_5aec00: u32,
    pub dword_689de8_nonzero: bool,
    pub dword_689dec_nonzero: bool,
}

/// Deterministic plan of `sub_470DE0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub470de0Plan {
    pub action: Sub470de0Action,
    pub speed_copy: Option<(u32, u32)>,
    pub clears_689df8: bool,
    pub post_action: Option<Sub470de0Action>,
    pub callback_470c80: bool,
}

/// Selects the cue of `sub_470DE0`: local mode always plays
/// `sub_41F4C0(10, dword_7C3CF0, a2)`.  Network mode optionally copies
/// `5AEBFC/5AEC00`, then either plays mode 10 with a zeroed value (when
/// `5CEA70 == 3` or `byte_5AEBF1 == 0`) or `sub_4200A0(98, 7C3CFC, a2, 0)`.
pub fn sub_470de0_plan(inputs: &Sub470de0Inputs) -> Sub470de0Plan {
    let mut plan = Sub470de0Plan {
        action: Sub470de0Action::Play10(0),
        speed_copy: None,
        clears_689df8: true,
        post_action: None,
        callback_470c80: inputs.dword_689dec_nonzero,
    };
    if inputs.local_mode {
        plan.action = Sub470de0Action::Play10(inputs.dword_7c3cf0);
        if inputs.dword_689de8_nonzero {
            plan.post_action = Some(Sub470de0Action::Play98 {
                id: 98,
                arg: inputs.dword_7c3cf0,
                flag: 1,
            });
        }
        return plan;
    }
    if inputs.byte_5aebf2_nonzero {
        plan.speed_copy = Some((inputs.dword_5aebfc, inputs.dword_5aec00));
    }
    if inputs.dword_5cea70 != 0 || inputs.dword_7c3cfc == 0 {
        let value = if inputs.dword_5cea70 == 3 || !inputs.byte_5aebf1_nonzero {
            0
        } else {
            inputs.dword_7c3cfc
        };
        plan.action = Sub470de0Action::Play10(value);
    } else {
        plan.action = Sub470de0Action::Play98 {
            id: 98,
            arg: inputs.dword_7c3cfc,
            flag: 0,
        };
    }
    plan
}

// ---------------------------------------------------------------------------
// 0x004715D0 -- camera/escape menu handlers
// ---------------------------------------------------------------------------

/// `7C3C98..7C3CA4 -> 689E78..689E84`.
pub const SUB_4715D0_GLOBAL_COPY: [(u32, u32); 4] = [
    (0x007C_3C98, 0x0068_9E78),
    (0x007C_3C9C, 0x0068_9E7C),
    (0x007C_3CA0, 0x0068_9E80),
    (0x007C_3CA4, 0x0068_9E84),
];

/// `sub_4715D0`'s camera handlers in the order
/// `Cam1, Cam2, Cam3, Cam4, Cam1c, Cam2c, Cam3c, Cam4c`.
pub const SUB_4715D0_CAM_HANDLERS: [u32; 8] = [
    0x0054_1800,
    0x0054_1840,
    0x0054_1880,
    0x0054_18C0,
    0x0054_1800,
    0x0054_1840,
    0x0054_1880,
    0x0054_18C0,
];

/// `Escape -> sub_4714C0`.
pub const SUB_4715D0_ESCAPE_HANDLER: u32 = 0x0047_14C0;

/// Returns the camera-handler slots wired by `sub_4715D0` when the mode word
/// `dword_729284` is zero; in network mode the eight cameras are left alone.
pub fn sub_4715d0_camera_handlers(single_player: bool) -> [Option<u32>; 8] {
    let mut handlers = [None; 8];
    if single_player {
        for (slot, handler) in handlers.iter_mut().zip(SUB_4715D0_CAM_HANDLERS) {
            *slot = Some(handler);
        }
    }
    handlers
}

// ---------------------------------------------------------------------------
// 0x00476930 -- reset car-availability arrays
// ---------------------------------------------------------------------------

/// Initial dword colour written to every `dword_68BC74[i]` (`-15041429`).
pub const SUB_476930_INITIAL_COLOR: u32 = 0xFF1A_7C6B;
/// Disabled colour (`-7307136`) for rejected candidates.
pub const SUB_476930_DISABLED_COLOR: u32 = 0xFF90_8080;

/// Result of one `sub_476930` pass over `dword_68AB0C` candidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub476930Tables {
    pub marks: Vec<u8>,
    pub words: Vec<u16>,
    pub colors: Vec<u32>,
}

/// `sub_476930(flags, a2)`: fills `a2` with ones, sets every colour to
/// `-15041429`, then for each candidate whose probe matches the flag's
/// polarity writes `word_68BBA8[i] = 0` and the disabled colour.  The four
/// flags are tested independently: bit 4 selects `probe == 0`, bit 8 selects
/// `probe != 0`, bit 0x20 selects `probe != 0`, bit 0x10 selects `probe == 0`.
pub fn sub_476930_reset(count: usize, flags: u32, probes: &[bool]) -> Sub476930Tables {
    let mut tables = Sub476930Tables {
        marks: vec![1u8; count],
        words: vec![0u16; count],
        colors: vec![SUB_476930_INITIAL_COLOR; count],
    };
    for index in 0..count {
        let probe = probes.get(index).copied().unwrap_or(false);
        let disable = ((flags & 4) != 0 && !probe)
            || ((flags & 8) != 0 && probe)
            || ((flags & 0x20) != 0 && probe)
            || ((flags & 0x10) != 0 && !probe);
        if disable {
            tables.words[index] = 0;
            tables.colors[index] = SUB_476930_DISABLED_COLOR;
        }
    }
    tables
}

// ---------------------------------------------------------------------------
// 0x00479600 -- control-menu layout constants
// ---------------------------------------------------------------------------

/// Layout words written by `sub_479600`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub479600Layout {
    pub dword_68c340: u32,
    pub dword_68c440: u32,
    pub dword_68c438: u32,
    pub widget_word_12: u16,
    pub dword_5b37e8: u32,
    pub dword_68c43c: u32,
    pub widget_word_88: u16,
    pub loads_control_qfs: bool,
    pub jy_count: u32,
}

/// `sub_479600`: `dword_68C340 = 15` in mode 1 else 19.  The
/// `dword_729284 != 0` branch uses 200/110 (mode 1) or 200/165 with widget
/// word 60/150, `5B37E8 = 17`, `68C43C = 125`.  The other branch uses
/// 153/113 with widget word 200/267, `5B37E8 = 20`, `68C43C = 70`, loads
/// `control.qfs` and reads twelve `jy%2d` words.  `*(a1+88) = -1` in both.
pub fn sub_479600_layout(dword_7c4bec: u32, dword_729284_nonzero: bool) -> Sub479600Layout {
    let mode_one = dword_7c4bec == 1;
    let mut layout = Sub479600Layout {
        dword_68c340: if mode_one { 15 } else { 19 },
        dword_68c440: 0,
        dword_68c438: 0,
        widget_word_12: 0,
        dword_5b37e8: 0,
        dword_68c43c: 0,
        widget_word_88: 0xFFFF,
        loads_control_qfs: false,
        jy_count: 0,
    };
    if dword_729284_nonzero {
        layout.dword_68c440 = 200;
        if mode_one {
            layout.dword_68c438 = 110;
            layout.widget_word_12 = 60;
        } else {
            layout.dword_68c438 = 165;
            layout.widget_word_12 = 150;
        }
        layout.dword_5b37e8 = 17;
        layout.dword_68c43c = 125;
    } else {
        layout.dword_68c440 = 153;
        layout.widget_word_12 = if mode_one { 200 } else { 267 };
        layout.dword_68c438 = 113;
        layout.dword_68c43c = 70;
        layout.dword_5b37e8 = 20;
        layout.loads_control_qfs = true;
        layout.jy_count = 12;
    }
    layout
}

// ---------------------------------------------------------------------------
// 0x004799A0 -- control-menu widget wiring
// ---------------------------------------------------------------------------

/// Inputs of `sub_4799A0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4799a0Inputs {
    pub active: bool,
    pub cancel_widget: bool,
    pub forcefeed_widget: bool,
    pub deadzone_widget: bool,
    pub audiofeed_widget: bool,
    pub reset_widget: bool,
    pub dword_7c3e88: u32,
    pub mode_word: u32,
}

/// Deterministic wiring plan of `sub_4799A0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4799a0Plan {
    pub clears_68c3f4: bool,
    pub cancel_handler: Option<u32>,
    pub forcefeed_enabled: Option<bool>,
    pub deadzone_enabled: Option<bool>,
    pub audiofeed_enabled: Option<bool>,
    pub reset_handler: Option<u32>,
}

/// `sub_4799A0`: when `active` the routine clears `dword_68C3F4`, wires
/// Cancel to `sub_479820` and Reset to `sub_4798D0`, enables force-feed only
/// when bit 3 of `dword_7C3E88[0]` is clear, enables dead-zone only when
/// that dword is zero, and enables the audio-feed widget only in mode 1.
pub fn sub_4799a0_plan(inputs: &Sub4799a0Inputs) -> Sub4799a0Plan {
    if !inputs.active {
        return Sub4799a0Plan {
            clears_68c3f4: false,
            cancel_handler: None,
            forcefeed_enabled: None,
            deadzone_enabled: None,
            audiofeed_enabled: None,
            reset_handler: None,
        };
    }
    Sub4799a0Plan {
        clears_68c3f4: true,
        cancel_handler: inputs.cancel_widget.then_some(0x0047_9820),
        forcefeed_enabled: inputs
            .forcefeed_widget
            .then_some(inputs.dword_7c3e88 & 8 == 0),
        deadzone_enabled: inputs.deadzone_widget.then_some(inputs.dword_7c3e88 == 0),
        audiofeed_enabled: inputs.audiofeed_widget.then_some(inputs.mode_word == 1),
        reset_handler: inputs.reset_widget.then_some(0x0047_98D0),
    }
}

// ---------------------------------------------------------------------------
// 0x0047B040 -- screen-space clip flags for a projected quad
// ---------------------------------------------------------------------------

/// Clip bounds read from the pairfinal snapshot: x in `0..3840`,
/// y in `120..2040`, and `w < 1.0` (`dword_680F78..dword_680F94`).
pub const SUB_47B040_CLIP_BOUNDS: [f32; 5] = [0.0, 3840.0, 120.0, 2040.0, 1.0];

/// The two `w` values used by the four quads: `dword_5C2EB4` and
/// `dword_5C2EB8` from the snapshot.
pub const SUB_47B040_W_NEAR: f32 = f32::from_bits(0x3F7F_FF00);
pub const SUB_47B040_W_FAR: f32 = f32::from_bits(0x3780_0080);

/// Clip-flag byte of one projected corner: out-of-range `w` yields `16`;
/// otherwise x below the left edge sets bit 0, above the right edge bit 1,
/// y above the bottom edge bit 2 and y above the top edge bit 3.
pub fn sub_47b040_clip_flag(x: f32, y: f32, w: f32) -> u8 {
    if w < SUB_47B040_CLIP_BOUNDS[4] && w >= 0.0 {
        let mut flag = 0u8;
        if y < SUB_47B040_CLIP_BOUNDS[2] {
            flag = 8;
        } else if y > SUB_47B040_CLIP_BOUNDS[3] {
            flag = 4;
        }
        if x < SUB_47B040_CLIP_BOUNDS[0] {
            flag |= 1;
        } else if x > SUB_47B040_CLIP_BOUNDS[1] {
            flag |= 2;
        }
        flag
    } else {
        16
    }
}

/// Extracts the four corner coordinates of `sub_47B040` from the packed
/// `int >> 16` fields: `v39, v40, v41, v42` then the quad corners
/// `(v39,v41), (v40,v41), (v40,v42), (v39,v42)`.
pub fn sub_47b040_corners(
    field_10: i32,
    field_3: i32,
    field_35: i32,
    field_142: i32,
    field_138: i32,
    field_36: i32,
) -> [(f32, f32); 4] {
    let v39 = (field_10 >> 16) + (field_35 >> 16);
    let v40 = v39 + (field_142 >> 16);
    let v41 = (field_3 >> 16) + (field_138 >> 16);
    let v42 = (field_3 >> 16) + (field_36 >> 16) + (field_138 >> 16);
    [
        (v39 as f32, v41 as f32),
        (v40 as f32, v41 as f32),
        (v40 as f32, v42 as f32),
        (v39 as f32, v42 as f32),
    ]
}

/// The four clip bytes written by `sub_47B040` for the quad.
pub fn sub_47b040_flags(corners: &[(f32, f32); 4]) -> [u8; 4] {
    [
        sub_47b040_clip_flag(corners[0].0, corners[0].1, SUB_47B040_W_NEAR),
        sub_47b040_clip_flag(corners[1].0, corners[1].1, SUB_47B040_W_FAR),
        sub_47b040_clip_flag(corners[2].0, corners[2].1, SUB_47B040_W_FAR),
        sub_47b040_clip_flag(corners[3].0, corners[3].1, SUB_47B040_W_NEAR),
    ]
}

// ---------------------------------------------------------------------------
// 0x0047B9C0 -- volume / mode / balance key handling
// ---------------------------------------------------------------------------

/// Virtual keys handled by `sub_47B9C0`.
pub const KEY_TAB: u32 = 9;
pub const KEY_ENTER: u32 = 13;
pub const KEY_ESCAPE: u32 = 27;
pub const KEY_UP: u32 = 0x4800;
pub const KEY_DOWN: u32 = 0x4900;
pub const KEY_LEFT: u32 = 0x4B00;
pub const KEY_RIGHT: u32 = 0x4D00;
pub const KEY_HOME: u32 = 0x5000;
pub const KEY_END: u32 = 0x5100;

/// Which slider a `sub_47B9C0` adjustment moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAudioField {
    Mode,
    Balance,
    Volume,
}

/// Action requested by the key handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub47b9c0Action {
    HandledNoSound,
    /// `sub_42E0F0(37, 127, ...)` followed by `sub_4EC710(x)`.
    Send37 {
        cursor_x: i32,
    },
    /// `sub_42E0F0(36, 127, ...)` followed by the named callback.
    Send36(&'static str),
    Adjust {
        field: KeyAudioField,
        new_value: u16,
    },
}

/// Outcome of `sub_47B9C0` for one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub47b9c0Outcome {
    pub handled: bool,
    pub focus: u16,
    pub action: Option<Sub47b9c0Action>,
}

/// Audio-menu state read/written by `sub_47B9C0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyAudioState {
    /// `sub_47A2D0(a1) != 0`; a zero gate makes the routine return 0.
    pub gate_ok: bool,
    /// Word at `+172` (selected row).
    pub focus: u16,
    /// Byte at `+11`; bit `0x20` locks the focus to row 1.
    pub byte_11: u8,
    /// Dword at `+96` (mode), `+100` (balance), `+104` (volume).
    pub mode: u16,
    pub balance: u16,
    pub volume: u16,
    /// Packed fields for `+10,+12,+154,+156,+158,+160,+162,+164,+166,+168`.
    pub coords: [i32; 10],
}

fn sub_47b9c0_adjust(value: u16, delta: i32) -> u16 {
    let next = i32::from(value) + delta;
    if next < 0 {
        0
    } else if next > 255 {
        255
    } else {
        next as u16
    }
}

/// `sub_47B9C0(a1, key)`:
/// TAB toggles focus 1/2 (byte `+11 & 0x20` forces focus 1); ENTER confirms
/// the focused row (focus 1 -> `47A570`, focus 2 without the lock -> `47A3F0`,
/// focus 5 -> `47A5A0`); ESC runs `47A5A0`; UP/DOWN and HOME/END adjust
/// volume, LEFT/RIGHT adjust balance, and DOWN/HOME adjust mode, in steps of
/// 10 clamped to `0..255`.
pub fn sub_47b9c0_key(state: &mut KeyAudioState, key: u32) -> Sub47b9c0Outcome {
    if !state.gate_ok {
        return Sub47b9c0Outcome {
            handled: false,
            focus: state.focus,
            action: None,
        };
    }
    let outcome = |handled: bool, focus: u16, action: Option<Sub47b9c0Action>| Sub47b9c0Outcome {
        handled,
        focus,
        action,
    };
    if key == KEY_ESCAPE {
        return outcome(true, state.focus, Some(Sub47b9c0Action::Send36("47A5A0")));
    }
    match key {
        KEY_TAB => {
            if state.byte_11 & 0x20 != 0 {
                state.focus = 1;
                return outcome(true, state.focus, Some(Sub47b9c0Action::HandledNoSound));
            }
            state.focus = if state.focus == 1 { 2 } else { 1 };
            let action = if state.focus <= 1 {
                let c = state.coords;
                let cursor_x = (c[4] >> 16) / 2 + (c[0] >> 16) + (c[3] >> 16);
                Some(Sub47b9c0Action::Send37 { cursor_x })
            } else if state.focus == 2 {
                let c = state.coords;
                let cursor_x = (c[8] >> 16) / 2 + (c[7] >> 16) + (c[0] >> 16);
                let _cursor_y = (c[9] >> 16) / 2 + (c[1] >> 16) + (c[6] >> 16);
                Some(Sub47b9c0Action::Send37 { cursor_x })
            } else {
                None
            };
            outcome(true, state.focus, action)
        }
        KEY_ENTER => {
            let action = match state.focus {
                1 => Some(Sub47b9c0Action::Send36("47A570")),
                2 if state.byte_11 & 0x20 == 0 => Some(Sub47b9c0Action::Send36("47A3F0")),
                5 => Some(Sub47b9c0Action::Send36("47A5A0")),
                _ => None,
            };
            outcome(true, state.focus, action)
        }
        KEY_UP => {
            state.volume = sub_47b9c0_adjust(state.volume, 10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Volume,
                    new_value: state.volume,
                }),
            )
        }
        KEY_DOWN => {
            state.mode = sub_47b9c0_adjust(state.mode, -10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Mode,
                    new_value: state.mode,
                }),
            )
        }
        KEY_LEFT => {
            state.balance = sub_47b9c0_adjust(state.balance, 10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Balance,
                    new_value: state.balance,
                }),
            )
        }
        KEY_RIGHT => {
            state.balance = sub_47b9c0_adjust(state.balance, -10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Balance,
                    new_value: state.balance,
                }),
            )
        }
        KEY_HOME => {
            state.volume = sub_47b9c0_adjust(state.volume, -10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Volume,
                    new_value: state.volume,
                }),
            )
        }
        KEY_END => {
            state.mode = sub_47b9c0_adjust(state.mode, 10);
            outcome(
                true,
                state.focus,
                Some(Sub47b9c0Action::Adjust {
                    field: KeyAudioField::Mode,
                    new_value: state.mode,
                }),
            )
        }
        _ => outcome(false, state.focus, None),
    }
}

// ---------------------------------------------------------------------------
// 0x0047E4C0 -- odometer / response-time text position
// ---------------------------------------------------------------------------

/// Layout part of `sub_47E4C0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub47e4c0Plan {
    pub v8: i32,
    pub v9: i32,
    /// x shift after applying the `30 * (10 - timer)` response time.
    pub v12: i32,
    pub ghost_lines: i32,
    pub early_delegate: bool,
}

/// `sub_47E4C0(result, a2, a3, a4)`: `v8 = char_w * a4 + result + 1`,
/// `v9 = a3 * char_h + a2 + 1`.  With timer > 10 (or flag bits 0/8) the
/// shift stays `v8`; otherwise `v8 + 30 * (10 - timer)`.  A countdown under
/// 15 draws `6` ghost lines, decreasing after timer 10.
pub fn sub_47e4c0_layout(
    active: bool,
    char_w: i32,
    char_h: i32,
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    flags: u32,
    timer: u32,
    panel_mode: u32,
    ready: bool,
) -> Option<Sub47e4c0Plan> {
    if !active {
        return None;
    }
    let v8 = char_w.wrapping_mul(a4).wrapping_add(result).wrapping_add(1);
    let v9 = a3.wrapping_mul(char_h).wrapping_add(a2).wrapping_add(1);
    if ready {
        return Some(Sub47e4c0Plan {
            v8,
            v9,
            v12: v8,
            ghost_lines: 0,
            early_delegate: true,
        });
    }
    let suppressed = timer > 10 || flags & 1 != 0 || flags & 8 != 0;
    let v12 = if suppressed {
        v8
    } else {
        30i32.wrapping_mul(10 - timer as i32).wrapping_add(v8)
    };
    let ghost_lines = if timer < 15 && panel_mode == 0 && flags & 1 == 0 && flags & 8 == 0 {
        if timer <= 10 {
            6
        } else {
            6 - (timer as i32 - 10)
        }
    } else {
        0
    };
    Some(Sub47e4c0Plan {
        v8,
        v9,
        v12,
        ghost_lines,
        early_delegate: false,
    })
}

// ---------------------------------------------------------------------------
// 0x0047E7B0 -- scrolling player-list window
// ---------------------------------------------------------------------------

/// Scanner plan of `sub_47E7B0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub47e7b0Plan {
    pub band_lo: i32,
    pub band_hi: i32,
    pub iterations: u32,
    pub step: i32,
    pub wrap_reset: bool,
    pub scroll_after: i32,
}

/// `sub_47E7B0`: skipped in mode 1.  When flag bits 0 or 8 are set the band
/// is `0..a3-15`, otherwise `-15..a3`; the scan runs `1852..=2362`
/// (511 iterations) and advances 15 per item.  After the scan the scroll
/// counter moves by `+20` on the up key (capped at `dword_5B38D8 = 250`),
/// `-20` on the down key, and `-1` in the idle case.
pub fn sub_47e7b0_plan(
    active: bool,
    a3: i32,
    flags: u32,
    scroll: i32,
    max_scroll: i32,
    key_up: bool,
    key_down: bool,
    pause_mode: u32,
) -> Option<Sub47e7b0Plan> {
    if !active {
        return None;
    }
    let (band_lo, band_hi) = if flags & 1 != 0 || flags & 8 != 0 {
        (0, a3 - 15)
    } else {
        (-15, a3)
    };
    let end_scroll = scroll.wrapping_add(511 * 15);
    let wrap_reset = end_scroll < band_lo;
    let mut scroll_after = scroll;
    if wrap_reset {
        scroll_after = max_scroll;
    }
    if key_up {
        if scroll_after < max_scroll {
            scroll_after += 20;
        }
    } else if key_down {
        scroll_after -= 20;
    } else if pause_mode == 0 {
        scroll_after -= 1;
    }
    Some(Sub47e7b0Plan {
        band_lo,
        band_hi,
        iterations: 511,
        step: 15,
        wrap_reset,
        scroll_after,
    })
}

// ---------------------------------------------------------------------------
// 0x0047E9E0 -- photo rotation timer
// ---------------------------------------------------------------------------

/// Mutable timer state of `sub_47E9E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhotoTimerState {
    pub timer: u32,
    pub hover: bool,
    pub counter_834: u32,
}

/// Outcome of one `sub_47E9E0` timer step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub47e9e0Outcome {
    pub applied_widget_flags: bool,
    pub advanced: bool,
    pub limit: u32,
    pub reset_cycle: bool,
}

/// `sub_47E9E0`: with `dword_7C3CC4 == 0` nothing runs.  When the hover flag
/// is set, Pause and CreditMode are forced enabled and the timer returns
/// immediately.  Otherwise the timer advances only if mode is zero, the
/// key probes fired, or the timer is under 10; its limit is 10 when a key
/// probe fired and 60 otherwise.  On overflow the timer resets, hover clears
/// and increments `dword_68C834` when it was set, else the counter clears.
pub fn sub_47e9e0_tick(
    state: &mut PhotoTimerState,
    active: bool,
    hover_flag_838: bool,
    mode_3cc0: u32,
    probe_a: bool,
    probe_b: bool,
) -> Option<Sub47e9e0Outcome> {
    if !active {
        return None;
    }
    if hover_flag_838 {
        return Some(Sub47e9e0Outcome {
            applied_widget_flags: true,
            advanced: false,
            limit: 0,
            reset_cycle: false,
        });
    }
    let should_advance = mode_3cc0 == 0 || probe_a || probe_b || state.timer < 10;
    if !should_advance {
        return Some(Sub47e9e0Outcome {
            applied_widget_flags: true,
            advanced: false,
            limit: 0,
            reset_cycle: false,
        });
    }
    let limit = if probe_a || probe_b { 10 } else { 60 };
    state.timer += 1;
    let mut reset_cycle = false;
    if state.timer > limit {
        state.timer = 0;
        reset_cycle = true;
        if state.hover {
            state.hover = false;
            state.counter_834 += 1;
        } else {
            state.counter_834 = 0;
        }
    }
    Some(Sub47e9e0Outcome {
        applied_widget_flags: true,
        advanced: true,
        limit,
        reset_cycle,
    })
}

// ---------------------------------------------------------------------------
// 0x0044E150 -- per-racer speed word and side flag
// ---------------------------------------------------------------------------

/// `dbl_5933AD` in the pairfinal snapshot.
pub const SUB_44E150_SPEED_SCALE: f64 = 1024.0;

/// `*(v5 + 520) = (int)(v2 * 1024.0)` from `sub_44E150`.
pub fn sub_44e150_speed_word(v2: f64) -> i32 {
    (v2 * SUB_44E150_SPEED_SCALE) as i32
}

/// `*(v5 + 1364) = (dot <= 0.0) ^ dword_7C4CF0` from `sub_44E150`.
pub fn sub_44e150_side_flag(dot: f32, dword_7c4cf0: u32) -> u32 {
    u32::from(dot <= 0.0) ^ dword_7c4cf0
}

// ---------------------------------------------------------------------------
// 0x00402050 -- choose the nearest rival for the chase camera
// ---------------------------------------------------------------------------

/// `sub_402050` starts its distance search at `v13 = 10000.0`.
pub const SUB_402050_SENTINEL: f32 = 10000.0;

/// First scans `preferred` entries (`flags & 4` set), then, only if none was
/// found, scans the rest.  A strictly smaller distance replaces the choice.
pub fn sub_402050_select(distances: &[f32], preferred: &[bool]) -> Option<usize> {
    let mut best = SUB_402050_SENTINEL;
    let mut chosen = None;
    for (index, &distance) in distances.iter().enumerate() {
        if preferred.get(index).copied().unwrap_or(false) && distance < best {
            best = distance;
            chosen = Some(index);
        }
    }
    if chosen.is_none() {
        for (index, &distance) in distances.iter().enumerate() {
            if !preferred.get(index).copied().unwrap_or(false) && distance < best {
                best = distance;
                chosen = Some(index);
            }
        }
    }
    chosen
}

// ---------------------------------------------------------------------------
// 0x0041B400 -- track-node delta and gap stepping
// ---------------------------------------------------------------------------

/// Wraps `next - current` into `[0, 1087)` (or negative when `next <= 0`) in
/// the exact branch order of `sub_41B400`.
pub fn sub_41b400_wrap_delta(next: i32, current: i32, node_count: i32) -> i32 {
    if next > 0 {
        let delta = next - current;
        if delta >= 0 {
            delta
        } else {
            node_count + delta
        }
    } else if next - current < node_count {
        next - current
    } else {
        next - current - node_count
    }
}

/// `v34 = 2 * abs(v33); if (2 * abs(v33) < 4) v34 = 4`.
pub fn sub_41b400_gap(v33: i32) -> i32 {
    (2 * v33.abs()).max(4)
}

/// The `do { ... node += step ... } while (sub_41C550(node) == 0)` walk of
/// `sub_41B400`.  The starting node is tested first; `step` is the signed
/// direction and wraps around `node_count`.
pub fn sub_41b400_advance(
    start: i32,
    step: i32,
    node_count: i32,
    last_node: Option<i32>,
    mut hit: impl FnMut(i32) -> bool,
) -> Option<i32> {
    let mut node = start;
    loop {
        if hit(node) {
            return Some(node);
        }
        if last_node == Some(node) {
            return None;
        }
        let next = node + step;
        node = if step < 0 {
            if next < 0 {
                next + node_count
            } else {
                next
            }
        } else if next >= node_count {
            next - node_count
        } else {
            next
        };
    }
}

// ---------------------------------------------------------------------------
// 0x00431DF0 -- nested update-descriptor validation
// ---------------------------------------------------------------------------

/// The three preconditions of `sub_431DF0`: `v12 >= 1`, `v15 >= 0x10`, and
/// `v16 + v15 <= a3` (the 0x10-byte header plus the payload fits the buffer).
pub fn sub_431df0_header_ok(v12: i32, v15: u32, v16: u32, a3: u32) -> bool {
    v12 >= 1 && v15 >= 0x10 && v16.checked_add(v15).is_some_and(|size| size <= a3)
}

// ---------------------------------------------------------------------------
// 0x00452590 -- racer progress record update
// ---------------------------------------------------------------------------

/// Mutable state used by the `sub_452590` record update.
#[derive(Debug, Clone, PartialEq)]
pub struct Sub452590State {
    pub record: [i32; 16],
    pub counters: [i32; 22],
    /// `(v16, v17)`: sum of `a6` for `a5 == 0` and `a5 != 0`.
    pub sums: [f32; 2],
    /// `(v18, v19)`: counts for `a5 == 0` and `a5 != 0`.
    pub counts: [i32; 2],
}

impl Sub452590State {
    pub fn new() -> Self {
        Self {
            record: [0; 16],
            counters: [0; 22],
            sums: [0.0; 2],
            counts: [0; 2],
        }
    }
}

impl Default for Sub452590State {
    fn default() -> Self {
        Self::new()
    }
}

/// `sub_452590` record update: stores `sense` into `v13[15]`, `a4` into
/// `v13[13]`, increments `v15[a4]`, updates `v13[a4+2]/v13[a4+7]` only when
/// the previous value is `-1` or `>= a5`, mirrors `a5/a3` into
/// `v15[a4+5]/v15[a4+10]`, accumulates the `(a5 != 0)` or `(a5 == 0)` branch,
/// and returns `v13[12] == 0 && final_sense != -1`.
#[allow(clippy::too_many_arguments)]
pub fn sub_452590_apply(
    state: &mut Sub452590State,
    a4: usize,
    a3: i32,
    a5: i32,
    a6: f32,
    sense_initial: i32,
    sense_final: i32,
) -> bool {
    if a4 + 10 >= state.counters.len() || a4 + 7 >= state.record.len() {
        return false;
    }
    state.record[15] = sense_initial;
    state.record[13] = a4 as i32;
    state.counters[a4] += 1;
    if state.record[a4 + 2] == -1 || state.record[a4 + 2] >= a5 {
        state.record[a4 + 2] = a5;
        state.record[a4 + 7] = a3;
    }
    state.counters[a4 + 5] = a5;
    state.counters[a4 + 10] = a3;
    if a5 != 0 {
        state.sums[1] += a6;
        state.counts[1] += 1;
    } else {
        state.sums[0] += a6;
        state.counts[0] += 1;
    }
    state.record[12] == 0 && sense_final != -1
}

// ---------------------------------------------------------------------------
// 0x0041B8B0 -- racer update-path selection
// ---------------------------------------------------------------------------

/// Branch selected by `sub_41B8B0` from the flag byte at `racer + 1449`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacerUpdatePath {
    Base40,
    Base04,
    Base10,
    Base08,
    Base80,
    Falling,
    Other,
}

/// Priority order of `sub_41B8B0`: `0x40 -> 41B0A0`, `0x04 -> 41B110`,
/// `0x10 -> 41B1D0`, `0x08 -> 41B250`, signed bit `0x80 -> 41B400`, then the
/// tag-379 mismatch (`tag379 != 0 && tag379 != field62 && flt521 < 10.0`)
/// selects `41B7E0`.
pub fn sub_41b8b0_path(
    flags_1449: u8,
    tag379_nonzero: bool,
    tag_differs_from_62: bool,
    flt521_less_than_10: bool,
) -> RacerUpdatePath {
    if flags_1449 & 0x40 != 0 {
        RacerUpdatePath::Base40
    } else if flags_1449 & 0x04 != 0 {
        RacerUpdatePath::Base04
    } else if flags_1449 & 0x10 != 0 {
        RacerUpdatePath::Base10
    } else if flags_1449 & 0x08 != 0 {
        RacerUpdatePath::Base08
    } else if flags_1449 & 0x80 != 0 {
        RacerUpdatePath::Base80
    } else if tag379_nonzero && tag_differs_from_62 && flt521_less_than_10 {
        RacerUpdatePath::Falling
    } else {
        RacerUpdatePath::Other
    }
}

// ---------------------------------------------------------------------------
// 0x00414B30 -- throttle/brake assist branch gate
// ---------------------------------------------------------------------------

/// Plan of `sub_414B30` after the `dword_87EE74 + 4 < 14` gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub414b30Plan {
    /// `dword_87EE74 + 3 >= 14`: jumps to `sub_413DA0` instead of the
    /// `413EF0/413F20` pair and selects 38 or 123 from the probe.
    pub tail_branch: bool,
    /// `38` when `sub_4132E0(1)` is true, otherwise `123`.
    pub probe_code: Option<i32>,
    /// The `sub_413F90(0)` call when the random percentage is above 0x32.
    pub extra_negative_event: bool,
}

/// `sub_414B30`: returns `None` when `dword_87EE74 + 4 >= 14`.
pub fn sub_414b30_plan(
    dword_87ee74: i32,
    probe_true: bool,
    random_above_50: bool,
) -> Option<Sub414b30Plan> {
    if dword_87ee74 + 4 >= 14 {
        return None;
    }
    if dword_87ee74 + 3 >= 14 {
        return Some(Sub414b30Plan {
            tail_branch: true,
            probe_code: None,
            extra_negative_event: false,
        });
    }
    Some(Sub414b30Plan {
        tail_branch: false,
        probe_code: Some(if probe_true { 38 } else { 123 }),
        extra_negative_event: random_above_50,
    })
}

// ---------------------------------------------------------------------------
// 0x00415970 -- race-start offset selection
// ---------------------------------------------------------------------------

/// `sub_415970`: `dword_5CCE24 == 1` uses `dword_5CCDFC + 17`, `== 0` uses
/// `dword_5CCDFC + 25`; any other value leaves `v7` unwritten in the
/// decompiled function and is reported as `None`.
pub fn sub_415970_base_offset(dword_5cce24: u32, dword_5ccdfc: i32) -> Option<i32> {
    match dword_5cce24 {
        1 => Some(dword_5ccdfc + 17),
        0 => Some(dword_5ccdfc + 25),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch216_heights_buffer_matches_pairfinal_lap_nodes() {
        let heights = sub_439c10_heights(PAIRFINAL_LAP_NODES);
        assert_eq!(heights.len(), 1087);
        assert!(heights.iter().all(|v| v.to_bits() == 0x4120_0000));
        assert_eq!(heights[0], 10.0f32);
        assert_eq!(heights[1086], 10.0f32);
        assert_eq!(1087usize * 4, 4348);
    }

    #[test]
    fn batch216_race_state_selection_matches_sub_441840() {
        let mut input = Sub441840Inputs {
            has_secondary: false,
            secondary_state: 0,
            field6_nonzero: false,
            flag_853b24_nonzero: false,
            f2580_nonzero: false,
            f2572_nonzero: false,
            f1136_nonzero: false,
            slot_matches: false,
        };
        assert_eq!(sub_441840_next_state(&input), 0);
        input.has_secondary = true;
        input.secondary_state = 31;
        assert_eq!(sub_441840_next_state(&input), 31);
        input.flag_853b24_nonzero = true;
        assert_eq!(sub_441840_next_state(&input), 23);
        input.secondary_state = 24;
        input.flag_853b24_nonzero = false;
        assert_eq!(sub_441840_next_state(&input), 24);
        input.secondary_state = 3;
        input.field6_nonzero = true;
        assert_eq!(sub_441840_next_state(&input), 0);
        input.f2580_nonzero = true;
        assert_eq!(sub_441840_next_state(&input), 0);
        input.f2580_nonzero = false;
        input.f2572_nonzero = true;
        assert_eq!(sub_441840_next_state(&input), 7);
        input.f2572_nonzero = false;
        input.f1136_nonzero = true;
        assert_eq!(sub_441840_next_state(&input), 0);
        input.slot_matches = true;
        assert_eq!(sub_441840_next_state(&input), 24);
        input.field6_nonzero = false;
        input.secondary_state = 0;
        assert_eq!(sub_441840_next_state(&input), 0);
    }

    #[test]
    fn batch216_demo_cycle_matches_sub_441d20() {
        let mut state = DemoCycleState::new();
        assert!(!sub_441d20_step(&mut state, false, true));
        assert_eq!(state.state, 0);
        assert!(!sub_441d20_step(&mut state, true, false));
        assert_eq!(state.state, 0);
        assert!(!sub_441d20_step(&mut state, true, true));
        assert_eq!(state.state, 1);
        assert_eq!(state.active, 1);
        sub_441d20_step(&mut state, true, true);
        assert_eq!(state.state, 2);
        let mut callbacks = 0;
        for _ in 0..63 {
            if sub_441d20_step(&mut state, true, true) {
                callbacks += 1;
            }
        }
        assert_eq!(callbacks, 32);
        assert_eq!(state.counter, 32);
        assert_eq!(state.wave, 1.0);
        assert_eq!(state.state, 3);
        sub_441d20_step(&mut state, true, true);
        assert_eq!((state.state, state.active, state.wave), (4, 0, 0.0));
        sub_441d20_step(&mut state, true, true);
        assert_eq!(state.state, 5);
        for _ in 0..63 {
            sub_441d20_step(&mut state, true, true);
        }
        assert_eq!(state.state, 6);
        assert_eq!(state.active, 1);
        sub_441d20_step(&mut state, true, true);
        assert_eq!((state.state, state.flag_197c), (7, 1));
        sub_441d20_step(&mut state, true, true);
        assert_eq!(state.state, 8);
        for _ in 0..63 {
            sub_441d20_step(&mut state, true, true);
        }
        assert_eq!(state.state, 0);
        assert_eq!(state.active, 1);
    }

    #[test]
    fn batch216_vehicle_menu_flags_match_sub_442780() {
        let base = VehicleMenuInputs {
            showcase_forbidden: false,
            color_edit_allowed: false,
            convertible_branch: true,
            convertible_forced: false,
            compare_allowed: false,
        };
        let flags = sub_442780_flags(&base);
        assert_eq!(flags.showcase, 1);
        assert_eq!(flags.car_color_select, 0);
        assert_eq!(flags.car_color_change, 0);
        assert_eq!((flags.convertible_a, flags.convertible_b), (1, 1));
        assert_eq!(flags.car_compare, 0);
        assert_eq!(flags.color_toggle, 0);

        let allowed = VehicleMenuInputs {
            showcase_forbidden: true,
            color_edit_allowed: true,
            convertible_branch: false,
            convertible_forced: false,
            compare_allowed: true,
        };
        let flags = sub_442780_flags(&allowed);
        assert_eq!(flags.showcase, 0);
        assert_eq!(flags.car_color_select, 0x81);
        assert_eq!(flags.car_color_change, 1);
        assert_eq!((flags.convertible_a, flags.convertible_b), (0, 0));
        assert_eq!(flags.car_compare, 1);
        assert_eq!(flags.color_toggle, 0);

        let forced = VehicleMenuInputs {
            convertible_forced: true,
            ..base
        };
        let flags = sub_442780_flags(&forced);
        assert_eq!((flags.convertible_a, flags.convertible_b), (1, 1));
        assert_eq!(flags.color_toggle, 1);
    }

    #[test]
    fn batch216_menu_table_selection_matches_sub_443fe0() {
        let o = sub_443fe0_plan(1, 2, false);
        assert!(o.accepted);
        assert_eq!(o.mode, 1);
        assert_eq!(o.table, Some(MenuTable::First));
        assert_eq!(o.writes_selected_mode, Some(1));
        assert_eq!(o.writes_active_mode, None);
        assert!(!o.calls_49dd00);
        assert!(o.runs_443e20);

        let o = sub_443fe0_plan(2, 1, true);
        assert_eq!((o.mode, o.table), (2, Some(MenuTable::Second)));
        assert_eq!(o.writes_selected_mode, Some(2));
        assert!(o.calls_49dd00);

        let o = sub_443fe0_plan(4, 2, true);
        assert!(o.accepted);
        assert_eq!((o.mode, o.table), (4, None));
        assert!(!o.runs_443e20);
        assert!(o.calls_49dd00);

        let o = sub_443fe0_plan(0, 2, false);
        assert!(o.accepted);
        assert_eq!(o.mode, 2);
        assert_eq!(o.table, Some(MenuTable::Second));
        assert_eq!(o.writes_active_mode, Some(2));
        assert_eq!(o.writes_selected_mode, None);

        let o = sub_443fe0_plan(0, 0, false);
        assert!(!o.accepted);
        let o = sub_443fe0_plan(0, 4, false);
        assert!(!o.accepted);
    }

    #[test]
    fn batch216_traffic_resource_boundaries_match_sub_4456e0() {
        assert_eq!(sub_4456e0_resource(0, 0, 0), TrafficResource::Single(0));
        assert_eq!(sub_4456e0_resource(0, 0, 0x31), TrafficResource::Single(49));
        assert_eq!(sub_4456e0_resource(0, 0, 0x32), TrafficResource::TrafficSsv);
        assert_eq!(sub_4456e0_resource(0, 0, 499), TrafficResource::TrafficSsv);
        assert_eq!(
            sub_4456e0_resource(0, 0, 500),
            TrafficResource::TrafficPursuit
        );
        assert_eq!(
            sub_4456e0_resource(0, 0, 599),
            TrafficResource::TrafficPursuit
        );
        assert_eq!(sub_4456e0_resource(0, 0, 600), TrafficResource::TrafficSsv);
        assert_eq!(sub_4456e0_resource(2, 14, 0), TrafficResource::TrafficSsv);
        assert_eq!(
            sub_4456e0_resource(2, 15, 0),
            TrafficResource::TrafficPursuit
        );
        assert_eq!(
            sub_4456e0_resource(2, 20, 0),
            TrafficResource::TrafficPursuit
        );
        assert_eq!(sub_4456e0_resource(2, 21, 0), TrafficResource::KnocCarViv);
        assert_eq!(sub_4456e0_resource(1, 21, 0), TrafficResource::Single(0));
        assert_eq!(sub_4456e0_resource(1, 21, 100), TrafficResource::TrafficSsv);
        assert_eq!(sub_4456e0_resource(3, 21, 0), TrafficResource::KnocCarViv);
    }

    #[test]
    fn batch216_quad_corners_match_sub_4469d0_arithmetic() {
        let corners = sub_4469d0_corners(1.5, 2.25, 3.0, 4.5, 8.0, 6.5);
        assert_eq!(corners.0, 6.5);
        assert_eq!(corners.1, 10.25);
        assert_eq!(corners.2, 9.5);
        assert_eq!(corners.3, 2.0);
        let corners = sub_4469d0_corners(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(corners, (0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn batch216_racer_reset_plan_matches_sub_448680() {
        let plan = sub_448680_plan(0.0, 0, 0.0, 0);
        assert_eq!(plan.zeros.len(), 23);
        let mut sorted = plan.zeros.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 23);
        assert_eq!(plan.zeros[0], 88);
        assert_eq!(*plan.zeros.last().unwrap(), 2576);
        assert_eq!(plan.word_420, 1);
        assert_eq!(plan.byte_422, 0);
        assert_eq!(plan.dword_424, 0);
        assert_eq!(plan.word_1449_mask & 1, 0);
        assert_eq!(plan.free_sizes, [44, 16]);
        let plan = sub_448680_plan(1.25, 0x1234_5678, -2.5, 0xDEAD_BEEF);
        assert_eq!(plan.float_432.to_bits(), 1.25f32.to_bits());
        assert_eq!(plan.dword_436, 0x1234_5678);
        assert_eq!(plan.float_440.to_bits(), (-2.5f32).to_bits());
        assert_eq!(plan.copied_676128, 0xDEAD_BEEF);
    }

    #[test]
    fn batch216_neighbor_sweep_matches_sub_448c20() {
        let params = |_lap| Some((1u32, 2u32, 1.0f32, 2.0f32));
        let (samples, hit) = sub_448c20_sweep(2, 4, false, 0.5, params, |_| false);
        assert!(!hit);
        assert_eq!(samples.len(), 20);
        assert_eq!(
            samples[..4].iter().map(|s| s.neighbor).collect::<Vec<_>>(),
            vec![2, 2, 2, 2]
        );
        assert!(samples
            .iter()
            .all(|s| s.neighbor == 2 || s.neighbor == 3 || s.neighbor == 0 || s.neighbor == 1));
        assert_eq!(
            samples.iter().map(|s| s.neighbor).collect::<Vec<_>>(),
            vec![2, 2, 2, 2, 3, 3, 3, 3, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2]
        );
        assert!(samples[0].positive);
        assert_eq!(samples[0].value, 1.0);
        assert!(!samples[1].positive);
        assert_eq!(samples[1].value, -0.5);
        assert_eq!(samples[2].value, 3.0);
        assert_eq!(samples[3].value, -1.5);
        let (samples, hit) = sub_448c20_sweep(2, 4, true, 0.5, params, |_| false);
        assert!(!hit);
        assert_eq!(samples[0].neighbor, 2);
        assert_eq!(samples[4].neighbor, 1);
        assert_eq!(samples[8].neighbor, 0);
        let mut probes = 0;
        let (samples, hit) = sub_448c20_sweep(2, 4, false, 0.5, params, |_| {
            probes += 1;
            probes == 2
        });
        assert!(hit);
        assert_eq!(samples.len(), 2);
        let (samples, hit) = sub_448c20_sweep(2, 0, false, 0.5, params, |_| false);
        assert!(samples.is_empty());
        assert!(!hit);
        let (samples, hit) =
            sub_448c20_sweep(0, 2, false, 0.5, |_| Some((1, 0, 0.0, 0.0)), |_| false);
        assert_eq!(samples.len(), 10);
        assert!(!hit);
    }

    #[test]
    fn batch216_steering_assist_matches_sub_44b9f0() {
        let base = SteeringAssistInputs {
            word_420: 0,
            field_128: 1.0,
            field_412: 0.0,
            field_1280: 1.0,
            field_1296: 0.0,
            field_1300: 0.0,
            byte_505: 0,
            byte_1918: 0,
            dword_7c4bec: 0,
            dword_2048: 0,
        };
        let v = sub_44b9f0_steering_assist(0, &base);
        assert!((v - 0.51).abs() < 1e-6, "got {v}");
        let mut blocked = base;
        blocked.field_128 = 0.5;
        assert_eq!(sub_44b9f0_steering_assist(0, &blocked), 0.0);
        blocked.field_128 = 1.0;
        blocked.word_420 = 1;
        assert_eq!(sub_44b9f0_steering_assist(0, &blocked), 0.0);

        let mut low = base;
        low.field_1280 = 0.0;
        assert_eq!(sub_44b9f0_steering_assist(0, &low), 0.0);
        low.field_1296 = 0.2;
        assert!((sub_44b9f0_steering_assist(0, &low) - 0.15).abs() < 1e-6);
        low.field_1300 = 1.0;
        assert!((sub_44b9f0_steering_assist(2, &low) - 0.1).abs() < 1e-6);
        low.field_1300 = 0.0;
        assert_eq!(sub_44b9f0_steering_assist(2, &low), 0.0);

        let mut assist = base;
        assist.dword_7c4bec = 2;
        assist.byte_505 = 2;
        assist.dword_2048 = 2;
        assist.byte_1918 = 0x20;
        assist.field_412 = 10.0;
        let v = sub_44b9f0_steering_assist(1, &assist);
        assert!((v - 0.223_698_63).abs() < 1e-6, "got {v}");
        assert!((sub_44b9f0_steering_assist(2, &assist) - 0.51).abs() < 1e-6);
        assist.byte_1918 = 0x50;
        let v = sub_44b9f0_steering_assist(2, &assist);
        assert!((v - 0.559_246_6).abs() < 1e-6, "got {v}");
        assist.field_412 = 20.0;
        let v = sub_44b9f0_steering_assist(2, &assist);
        assert!((v - 1.0).abs() < 1e-6, "got {v}");
        assist.field_412 = 10.0;
        assist.byte_1918 = 0x40;
        assert!((sub_44b9f0_steering_assist(1, &assist) - 0.51).abs() < 1e-6);
        assist.byte_1918 = 0x60;
        let v = sub_44b9f0_steering_assist(2, &assist);
        assert!((v - 0.223_698_63).abs() < 1e-6, "got {v}");
        assist.byte_1918 = 0x30;
        let v = sub_44b9f0_steering_assist(1, &assist);
        assert!((v - 0.223_698_63).abs() < 1e-6, "got {v}");
        assist.dword_7c4bec = 1;
        assert!((sub_44b9f0_steering_assist(1, &assist) - 0.51).abs() < 1e-6);
        assist.dword_7c4bec = 2;
        assist.byte_505 = 0;
        assert!((sub_44b9f0_steering_assist(1, &assist) - 0.51).abs() < 1e-6);
        assert_eq!(STEER_GAIN, 7.5);
        assert_eq!(STEER_GATE_MIN.to_bits(), 0x3f66_6666);
    }

    #[test]
    fn batch216_results_panel_constants_match_sub_45ffa0() {
        assert!(sub_45ffa0_plan(1, 1, true, false).is_none());
        assert!(sub_45ffa0_plan(0, 0, true, false).is_none());
        let plan = sub_45ffa0_plan(0, 1, true, false).unwrap();
        assert_eq!(plan.rect, [151, 281, 490, 416]);
        assert_eq!(
            plan.header_colors,
            [0x7F00_0008, 0x7F00_0008, 0x7F00_0011, 0x7F00_0011]
        );
        assert_eq!(plan.bar_colors, [0xFF00_0040, 0xFF00_0008]);
        assert_eq!(plan.bar_pairs, 7);
        assert_eq!(plan.visible, 1);
        assert_eq!(sub_45ffa0_plan(0, 1, false, false).unwrap().visible, 0);
        assert_eq!(sub_45ffa0_plan(0, 1, true, true).unwrap().visible, 0);
        assert_eq!((-16777152i32) as u32, 0xFF00_0040);
        assert_eq!(2130706449u32, 0x7F00_0011);
    }

    #[test]
    fn batch216_car_select_sum_matches_sub_462970() {
        let samples = [1.0, 2.5, -0.5, 4.0, 0.0, 9.0, 9.0, 9.0];
        let plan = sub_462970_plan(&samples, false, false);
        assert_eq!(plan.sum, 7.0);
        assert!(!plan.winner_branch);
        assert_eq!(plan.widget_mask, 0x80);
        assert!(!plan.final_sum_skipped);
        let plan = sub_462970_plan(&samples, true, false);
        assert_eq!(plan.sum, 6.0);
        assert!(plan.winner_branch);
        let plan = sub_462970_plan(&samples, true, true);
        assert_eq!(plan.sum, 6.0);
        assert_eq!(plan.widget_mask, 0);
        assert!(plan.final_sum_skipped);
        let plan = sub_462970_plan(&[0.0; 8], false, false);
        assert_eq!(plan.sum, 0.0);
        assert!(!plan.winner_branch);
        let plan = sub_462970_plan(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], false, false);
        assert_eq!(plan.sum, 36.0);
    }

    #[test]
    fn batch216_car_record_selection_matches_sub_462ba0() {
        let records = [
            [10, 11, 12, 13, 14, 15, 16],
            [20, 21, 22, 23, 24, 25, 26],
            [30, 31, 32, 33, 34, 35, 36],
        ];
        let chosen = sub_462ba0_select(&records, Some(1)).unwrap();
        assert_eq!(chosen.dword_7c4ce4, 20);
        assert_eq!(chosen.dword_7c4cf4, 23);
        assert_eq!(chosen.dword_7c4cfc, 21);
        assert_eq!(chosen.dword_7c4cf8, 22);
        assert_eq!(chosen.dword_7c4cf0, 24);
        assert!(sub_462ba0_select(&records, None).is_none());
        assert!(sub_462ba0_select(&records, Some(3)).is_none());
        let chosen = sub_462ba0_select(&records, Some(2)).unwrap();
        assert_eq!(
            chosen,
            SelectedCarRecord {
                dword_7c4ce4: 30,
                dword_7c4cf4: 33,
                dword_7c4cfc: 31,
                dword_7c4cf8: 32,
                dword_7c4cf0: 34,
            }
        );
    }

    #[test]
    fn batch216_menu_candidate_scan_matches_sub_463f30() {
        assert_eq!(
            sub_463f30_scan(false, false, 1),
            (Sub463f30Status::NoHost, 1)
        );
        assert_eq!(
            sub_463f30_scan(true, true, 1),
            (Sub463f30Status::Conflict, 1)
        );
        assert_eq!(
            sub_463f30_scan(true, false, 0),
            (Sub463f30Status::Ready { matching: 0 }, 1)
        );
        assert_eq!(
            sub_463f30_scan(true, false, 1),
            (Sub463f30Status::Ready { matching: 1 }, 2)
        );
        assert_eq!(
            sub_463f30_scan(true, false, 3),
            (Sub463f30Status::Ready { matching: 3 }, 1)
        );
    }

    #[test]
    fn batch216_trailing_racer_sum_matches_sub_466410() {
        let values = [0, 10, 20, 30, 40];
        assert_eq!(sub_466410_trailing_sum(1, 3, &values), -90.0);
        assert_eq!(sub_466410_trailing_sum(0, 3, &values), -100.0);
        assert_eq!(sub_466410_trailing_sum(3, 3, &values), -40.0);
        assert_eq!(sub_466410_trailing_sum(4, 3, &values), -0.0);
        assert_eq!(sub_466410_trailing_sum(-1, 0, &values), -10.0);
        assert_eq!(sub_466410_trailing_sum(-1, 0, &[]), 0.0);
    }

    #[test]
    fn batch216_update_progress_matches_sub_4673b0() {
        let plan = sub_4673b0_plan(3, 37, 36);
        assert_eq!(plan.kind, UpdateScreenKind::Downloading);
        assert_eq!(plan.percent, Some(102));
        assert_eq!(plan.return_code, 0);
        assert!(plan.clears_flag_when_7c3c10);
        assert!(!plan.dynamic_message);
        assert_eq!(sub_4673b0_plan(3, 1, 4).percent, Some(25));
        assert_eq!(sub_4673b0_plan(4, 0, 0).percent, Some(100));
        assert_eq!(sub_4673b0_plan(5, 0, 0).percent, Some(100));
        assert!(!sub_4673b0_plan(5, 0, 0).dynamic_message);
        let plan = sub_4673b0_plan(7, 0, 0);
        assert_eq!(plan.kind, UpdateScreenKind::Quit);
        assert_eq!(plan.return_code, 10);
        for state in [8, 9, 10, 11] {
            let plan = sub_4673b0_plan(state, 0, 0);
            assert!(plan.dynamic_message);
            assert_eq!(plan.return_code, 0);
        }
        assert_eq!(
            sub_4673b0_plan(0, 0, 0).kind,
            UpdateScreenKind::Initializing
        );
        assert_eq!(
            sub_4673b0_plan(2, 0, 0).kind,
            UpdateScreenKind::CheckingForUpdates
        );
        assert_eq!(sub_4673b0_plan(4, 0, 0).kind, UpdateScreenKind::Installing);
    }

    #[test]
    fn batch216_label_geometry_matches_sub_468010() {
        assert_eq!(sub_468010_color(false, false), 0xFF34_F9D5);
        assert_eq!(sub_468010_color(true, false), 0xFFFF_E440);
        assert_eq!(sub_468010_color(false, true), 0x6634_F9D5);
        assert_eq!(sub_468010_color(true, true), 0x66FF_E440);
        assert_eq!(sub_468010_shadow_x(16 << 16, 8 << 16), 16 + 8 - 90);
        let v = sub_468010_vertical(100, 100, 50, 10, 10);
        assert_eq!((v.y, v.overflow_chars, v.truncated), (126, 0, false));
        let v = sub_468010_vertical(100, 100, 80, 10, 10);
        assert_eq!((v.y, v.overflow_chars, v.truncated), (100, 5, false));
        let v = sub_468010_vertical(100, 100, 80, 10, 4);
        // `v9 - 2` is `text_len - 1`, 3 < 5 so the overflow is clamped to 3.
        assert_eq!((v.y, v.overflow_chars, v.truncated), (100, 3, true));
        let v = sub_468010_vertical(100, 100, 80, 10, 2);
        assert_eq!(v.truncated, true);
        let v = sub_468010_vertical(100, 100, 73, 10, 10);
        assert_eq!((v.y, v.overflow_chars, v.truncated), (115, 0, false));
    }

    #[test]
    fn batch216_mouse_init_tail_matches_sub_46d4a0() {
        let tail = sub_46d4a0_tail();
        assert_eq!(tail.desc, [20, 16, 0, 0, 32]);
        assert_eq!(tail.clears, [0, 0]);
        assert_eq!(tail.post_reset_call, (480, 0));
        assert_eq!(tail.alloc_size, 32);
        assert_eq!(tail.callback_address, 0x0046_F240);
    }

    #[test]
    fn batch216_fun_text_layouts_match_sub_46fdd0_and_sub_470020() {
        let expected = [
            (162, 90),
            (156, 90),
            (156, 90),
            (156, 90),
            (156, 90),
            (156, 90),
            (156, 90),
            (156, 90),
            (156, 90),
        ];
        assert_eq!(sub_46fdd0_layout(&PAIRFINAL_FUN_TEXT_WORDS), expected);
        assert_eq!(sub_470020_layout(&PAIRFINAL_FUN_TEXT_WORDS), expected);
        assert_eq!(PAIRFINAL_FUN_TEXT_WORDS.first_x + 156, 162);
        assert_eq!(PAIRFINAL_FUN_TEXT_WORDS.remaining_x[7] + 150, 156);
        assert_eq!(PAIRFINAL_FUN_TEXT_WORDS.y[4], 90);
        assert_eq!(FUN_TEXT_FLAG_VALUE, 1);
        let words = TextAnchorWords {
            first_x: 1,
            remaining_x: [2, 3, 4, 5, 6, 7, 8, 9],
            y: [10, 11, 12, 13, 14, 15, 16, 17, 18],
        };
        let layout = sub_46fdd0_layout(&words);
        assert_eq!(layout[0], (157, 10));
        assert_eq!(layout[1], (152, 11));
        assert_eq!(layout[8], (159, 18));
    }

    #[test]
    fn batch216_audio_test_state_machine_matches_sub_470ac0() {
        assert_eq!(SUB_470AC0_WORDS[0], 49152);
        assert_eq!(SUB_470AC0_WORDS[1], 16383);
        assert_eq!(SUB_470AC0_WORDS[13], 280);
        assert_eq!(SUB_470AC0_SOUND, [0, 8, 127, 64]);

        let mut state = AudioTestState {
            active: true,
            retry: 0,
        };
        assert_eq!(sub_470ac0_step(&mut state, 0, false), AudioTestStep::Idle);
        assert!(state.active);
        assert_eq!(sub_470ac0_step(&mut state, 3, true), AudioTestStep::Idle);
        assert_eq!(sub_470ac0_step(&mut state, 0, true), AudioTestStep::Play);
        assert_eq!(state.retry, 1);
        assert_eq!(sub_470ac0_step(&mut state, 0, true), AudioTestStep::Stop);
        assert!(!state.active);
        assert_eq!(state.retry, 2);
        assert_eq!(sub_470ac0_step(&mut state, 0, true), AudioTestStep::Idle);

        let mut state = AudioTestState {
            active: true,
            retry: 0,
        };
        for expected in 1..=4 {
            assert_eq!(sub_470ac0_step(&mut state, 2, true), AudioTestStep::Play);
            assert_eq!(state.retry, expected);
        }
        assert_eq!(sub_470ac0_step(&mut state, 2, true), AudioTestStep::Stop);
        assert_eq!(state.retry, 5);
        assert!(!state.active);

        let mut state = AudioTestState {
            active: true,
            retry: 7,
        };
        assert_eq!(sub_470ac0_step(&mut state, 1, true), AudioTestStep::Stop);
        assert_eq!(state.retry, 0);
        assert!(!state.active);
    }

    #[test]
    fn batch216_audio_cue_selection_matches_sub_470de0() {
        let base = Sub470de0Inputs {
            local_mode: true,
            dword_7c3cf0: 123,
            dword_5cea70: 0,
            dword_7c3cfc: 456,
            byte_5aebf1_nonzero: false,
            byte_5aebf2_nonzero: false,
            dword_5aebfc: 11,
            dword_5aec00: 22,
            dword_689de8_nonzero: false,
            dword_689dec_nonzero: false,
        };
        let plan = sub_470de0_plan(&base);
        assert_eq!(plan.action, Sub470de0Action::Play10(123));
        assert_eq!(plan.speed_copy, None);
        assert_eq!(plan.post_action, None);
        assert!(plan.clears_689df8);
        let mut with_post = base;
        with_post.dword_689de8_nonzero = true;
        with_post.dword_689dec_nonzero = true;
        let plan = sub_470de0_plan(&with_post);
        assert_eq!(
            plan.post_action,
            Some(Sub470de0Action::Play98 {
                id: 98,
                arg: 123,
                flag: 1
            })
        );
        assert!(plan.callback_470c80);

        let mut network = base;
        network.local_mode = false;
        network.byte_5aebf2_nonzero = true;
        let plan = sub_470de0_plan(&network);
        assert_eq!(plan.speed_copy, Some((11, 22)));
        assert_eq!(
            plan.action,
            Sub470de0Action::Play98 {
                id: 98,
                arg: 456,
                flag: 0
            }
        );
        network.dword_5cea70 = 3;
        assert_eq!(sub_470de0_plan(&network).action, Sub470de0Action::Play10(0));
        network.dword_5cea70 = 0;
        network.byte_5aebf1_nonzero = true;
        assert_eq!(
            sub_470de0_plan(&network).action,
            Sub470de0Action::Play98 {
                id: 98,
                arg: 456,
                flag: 0
            }
        );
        network.byte_5aebf1_nonzero = false;
        assert_eq!(
            sub_470de0_plan(&network).action,
            Sub470de0Action::Play98 {
                id: 98,
                arg: 456,
                flag: 0
            }
        );
        network.dword_5cea70 = 2;
        assert_eq!(sub_470de0_plan(&network).action, Sub470de0Action::Play10(0));
        network.byte_5aebf1_nonzero = true;
        assert_eq!(
            sub_470de0_plan(&network).action,
            Sub470de0Action::Play10(456)
        );
        network.dword_7c3cfc = 0;
        assert_eq!(sub_470de0_plan(&network).action, Sub470de0Action::Play10(0));
    }

    #[test]
    fn batch216_camera_handlers_match_sub_4715d0() {
        assert_eq!(
            SUB_4715D0_GLOBAL_COPY,
            [
                (0x007C_3C98, 0x0068_9E78),
                (0x007C_3C9C, 0x0068_9E7C),
                (0x007C_3CA0, 0x0068_9E80),
                (0x007C_3CA4, 0x0068_9E84),
            ]
        );
        assert_eq!(SUB_4715D0_ESCAPE_HANDLER, 0x0047_14C0);
        assert_eq!(
            sub_4715d0_camera_handlers(true),
            SUB_4715D0_CAM_HANDLERS.map(Some)
        );
        assert_eq!(sub_4715d0_camera_handlers(false), [None; 8]);
        assert_eq!(SUB_4715D0_CAM_HANDLERS[0], SUB_4715D0_CAM_HANDLERS[4]);
        assert_eq!(SUB_4715D0_CAM_HANDLERS[3], SUB_4715D0_CAM_HANDLERS[7]);
    }

    #[test]
    fn batch216_car_availability_reset_matches_sub_476930() {
        assert_eq!(SUB_476930_INITIAL_COLOR, (-15041429i32) as u32);
        assert_eq!(SUB_476930_DISABLED_COLOR, (-7307136i32) as u32);
        let probes = [true, false, true];
        let base = sub_476930_reset(3, 0, &probes);
        assert_eq!(base.marks, vec![1, 1, 1]);
        assert_eq!(base.words, vec![0, 0, 0]);
        assert_eq!(base.colors, vec![SUB_476930_INITIAL_COLOR; 3]);
        let flags4 = sub_476930_reset(3, 4, &probes);
        assert_eq!(
            flags4.colors,
            vec![
                SUB_476930_INITIAL_COLOR,
                SUB_476930_DISABLED_COLOR,
                SUB_476930_INITIAL_COLOR
            ]
        );
        let flags8 = sub_476930_reset(3, 8, &probes);
        assert_eq!(
            flags8.colors,
            vec![
                SUB_476930_DISABLED_COLOR,
                SUB_476930_INITIAL_COLOR,
                SUB_476930_DISABLED_COLOR
            ]
        );
        assert_eq!(sub_476930_reset(3, 0x20, &probes), flags8);
        let flags10 = sub_476930_reset(3, 0x10, &probes);
        assert_eq!(flags10.colors, flags4.colors);
        let all = sub_476930_reset(3, 4 | 8, &probes);
        assert_eq!(all.colors, vec![SUB_476930_DISABLED_COLOR; 3]);
        assert_eq!(all.marks, vec![1, 1, 1]);
        assert!(sub_476930_reset(0, 4, &[]).colors.is_empty());
    }

    #[test]
    fn batch216_control_menu_layout_matches_sub_479600() {
        let layout = sub_479600_layout(1, true);
        assert_eq!(
            (
                layout.dword_68c340,
                layout.dword_68c440,
                layout.dword_68c438
            ),
            (15, 200, 110)
        );
        assert_eq!(layout.widget_word_12, 60);
        assert_eq!((layout.dword_5b37e8, layout.dword_68c43c), (17, 125));
        assert_eq!(layout.widget_word_88, 0xFFFF);
        assert!(!layout.loads_control_qfs);
        assert_eq!(layout.jy_count, 0);

        let layout = sub_479600_layout(0, true);
        assert_eq!(
            (
                layout.dword_68c340,
                layout.dword_68c440,
                layout.dword_68c438
            ),
            (19, 200, 165)
        );
        assert_eq!(layout.widget_word_12, 150);

        let layout = sub_479600_layout(1, false);
        assert_eq!(
            (
                layout.dword_68c340,
                layout.dword_68c440,
                layout.dword_68c438
            ),
            (15, 153, 113)
        );
        assert_eq!(layout.widget_word_12, 200);
        assert_eq!((layout.dword_5b37e8, layout.dword_68c43c), (20, 70));
        assert!(layout.loads_control_qfs);
        assert_eq!(layout.jy_count, 12);
        assert_eq!(layout.widget_word_88, 0xFFFF);

        let layout = sub_479600_layout(0, false);
        assert_eq!(layout.dword_68c340, 19);
        assert_eq!(layout.widget_word_12, 267);
        assert_eq!(layout.dword_68c43c, 70);
    }

    #[test]
    fn batch216_control_wiring_matches_sub_4799a0() {
        let base = Sub4799a0Inputs {
            active: true,
            cancel_widget: true,
            forcefeed_widget: true,
            deadzone_widget: true,
            audiofeed_widget: true,
            reset_widget: true,
            dword_7c3e88: 0,
            mode_word: 1,
        };
        let plan = sub_4799a0_plan(&base);
        assert!(plan.clears_68c3f4);
        assert_eq!(plan.cancel_handler, Some(0x0047_9820));
        assert_eq!(plan.forcefeed_enabled, Some(true));
        assert_eq!(plan.deadzone_enabled, Some(true));
        assert_eq!(plan.audiofeed_enabled, Some(true));
        assert_eq!(plan.reset_handler, Some(0x0047_98D0));

        let flagged = Sub4799a0Inputs {
            dword_7c3e88: 8,
            mode_word: 0,
            ..base
        };
        let plan = sub_4799a0_plan(&flagged);
        assert_eq!(plan.forcefeed_enabled, Some(false));
        assert_eq!(plan.deadzone_enabled, Some(false));
        assert_eq!(plan.audiofeed_enabled, Some(false));

        let no_widgets = Sub4799a0Inputs {
            active: true,
            cancel_widget: false,
            forcefeed_widget: false,
            deadzone_widget: false,
            audiofeed_widget: false,
            reset_widget: false,
            dword_7c3e88: 0,
            mode_word: 1,
        };
        let plan = sub_4799a0_plan(&no_widgets);
        assert_eq!(plan.cancel_handler, None);
        assert_eq!(plan.forcefeed_enabled, None);
        assert_eq!(plan.deadzone_enabled, None);
        assert_eq!(plan.audiofeed_enabled, None);
        assert_eq!(plan.reset_handler, None);
        assert!(plan.clears_68c3f4);

        let inactive = Sub4799a0Inputs {
            active: false,
            ..base
        };
        let plan = sub_4799a0_plan(&inactive);
        assert!(!plan.clears_68c3f4);
        assert_eq!(plan.cancel_handler, None);
        assert_eq!(plan.reset_handler, None);
    }

    #[test]
    fn batch216_quad_clip_flags_match_sub_47b040() {
        assert_eq!(SUB_47B040_CLIP_BOUNDS, [0.0, 3840.0, 120.0, 2040.0, 1.0]);
        assert_eq!(SUB_47B040_W_NEAR.to_bits(), 0x3F7F_FF00);
        assert_eq!(SUB_47B040_W_FAR.to_bits(), 0x3780_0080);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, 0.5), 0);
        assert_eq!(sub_47b040_clip_flag(-1.0, 1000.0, 0.5), 1);
        assert_eq!(sub_47b040_clip_flag(3841.0, 1000.0, 0.5), 2);
        assert_eq!(sub_47b040_clip_flag(1920.0, 119.0, 0.5), 8);
        assert_eq!(sub_47b040_clip_flag(1920.0, 2041.0, 0.5), 4);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, -0.1), 16);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, 1.0), 16);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, 0.0), 0);
        assert_eq!(sub_47b040_clip_flag(3841.0, 2041.0, 0.5), 2 | 4);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, SUB_47B040_W_NEAR), 0);
        assert_eq!(sub_47b040_clip_flag(1920.0, 1000.0, SUB_47B040_W_FAR), 0);

        let corners = sub_47b040_corners(
            100 << 16,
            100 << 16,
            200 << 16,
            500 << 16,
            50 << 16,
            150 << 16,
        );
        assert_eq!(
            corners,
            [
                (300.0, 150.0),
                (800.0, 150.0),
                (800.0, 300.0),
                (300.0, 300.0)
            ]
        );
        assert_eq!(sub_47b040_flags(&corners), [0, 0, 0, 0]);
        let outside = [
            (-1.0, 1000.0),
            (4000.0, 1000.0),
            (10.0, 50.0),
            (10.0, 3000.0),
        ];
        assert_eq!(sub_47b040_flags(&outside), [1, 2, 8, 4]);
    }

    #[test]
    fn batch216_audio_keys_match_sub_47b9c0() {
        let coords = [
            10 << 16,
            20 << 16,
            30 << 16,
            40 << 16,
            50 << 16,
            60 << 16,
            70 << 16,
            80 << 16,
            90 << 16,
            100 << 16,
        ];
        let mut state = KeyAudioState {
            gate_ok: true,
            focus: 0,
            byte_11: 0,
            mode: 100,
            balance: 100,
            volume: 100,
            coords,
        };
        let out = sub_47b9c0_key(&mut state, KEY_TAB);
        assert_eq!(out.focus, 1);
        assert!(out.handled);
        assert_eq!(out.action, Some(Sub47b9c0Action::Send37 { cursor_x: 75 }));
        let out = sub_47b9c0_key(&mut state, KEY_TAB);
        assert_eq!(out.focus, 2);
        assert_eq!(out.action, Some(Sub47b9c0Action::Send37 { cursor_x: 135 }));
        let out = sub_47b9c0_key(&mut state, KEY_TAB);
        assert_eq!(out.focus, 1);

        state.focus = 0;
        state.byte_11 = 0x20;
        let out = sub_47b9c0_key(&mut state, KEY_TAB);
        assert_eq!(out.focus, 1);
        assert!(out.handled);
        assert_eq!(out.action, Some(Sub47b9c0Action::HandledNoSound));

        state.byte_11 = 0;
        state.focus = 1;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_ENTER).action,
            Some(Sub47b9c0Action::Send36("47A570"))
        );
        state.focus = 2;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_ENTER).action,
            Some(Sub47b9c0Action::Send36("47A3F0"))
        );
        state.byte_11 = 0x20;
        let out = sub_47b9c0_key(&mut state, KEY_ENTER);
        assert!(out.handled);
        assert_eq!(out.action, None);
        state.byte_11 = 0;
        state.focus = 5;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_ENTER).action,
            Some(Sub47b9c0Action::Send36("47A5A0"))
        );
        state.focus = 0;
        let out = sub_47b9c0_key(&mut state, KEY_ENTER);
        assert!(out.handled);
        assert_eq!(out.action, None);
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_ESCAPE).action,
            Some(Sub47b9c0Action::Send36("47A5A0"))
        );

        state.mode = 100;
        state.balance = 100;
        state.volume = 100;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_UP).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Volume,
                new_value: 110
            })
        );
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_DOWN).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Mode,
                new_value: 90
            })
        );
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_LEFT).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Balance,
                new_value: 110
            })
        );
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_RIGHT).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Balance,
                new_value: 100
            })
        );
        state.volume = 250;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_UP).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Volume,
                new_value: 255
            })
        );
        state.volume = 0;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_HOME).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Volume,
                new_value: 0
            })
        );
        state.mode = 250;
        assert_eq!(
            sub_47b9c0_key(&mut state, KEY_END).action,
            Some(Sub47b9c0Action::Adjust {
                field: KeyAudioField::Mode,
                new_value: 255
            })
        );
        assert_eq!(sub_47b9c0_key(&mut state, 0x4A00).handled, false);
        assert_eq!(sub_47b9c0_key(&mut state, 14).handled, false);
        state.gate_ok = false;
        assert!(!sub_47b9c0_key(&mut state, KEY_TAB).handled);
        assert_eq!(state.focus, 0);
    }

    #[test]
    fn batch216_odometer_layout_matches_sub_47e4c0() {
        assert!(sub_47e4c0_layout(false, 6, 10, 5, 7, 4, 3, 0, 0, 0, false).is_none());
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 7, 0, false).unwrap();
        assert_eq!((plan.v8, plan.v9), (24, 48));
        assert_eq!(plan.v12, 24 + 30 * 3);
        assert_eq!(plan.ghost_lines, 6);
        assert!(!plan.early_delegate);
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 12, 0, false).unwrap();
        assert_eq!(plan.v12, 24);
        assert_eq!(plan.ghost_lines, 4);
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 14, 0, false).unwrap();
        assert_eq!(plan.ghost_lines, 2);
        assert_eq!(
            sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 15, 0, false)
                .unwrap()
                .ghost_lines,
            0
        );
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 1, 3, 0, false).unwrap();
        assert_eq!(plan.v12, 24);
        assert_eq!(plan.ghost_lines, 0);
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 3, 1, false).unwrap();
        assert_eq!(plan.ghost_lines, 0);
        assert_eq!(plan.v12, 24 + 30 * 7);
        let plan = sub_47e4c0_layout(true, 6, 10, 5, 7, 4, 3, 0, 3, 0, true).unwrap();
        assert!(plan.early_delegate);
        assert_eq!(plan.ghost_lines, 0);
    }

    #[test]
    fn batch216_scroll_band_matches_sub_47e7b0() {
        assert!(sub_47e7b0_plan(false, 480, 0, 68, 250, false, false, 0).is_none());
        let plan = sub_47e7b0_plan(true, 480, 0, 68, 250, false, false, 0).unwrap();
        assert_eq!((plan.band_lo, plan.band_hi), (-15, 480));
        assert_eq!(plan.iterations, 511);
        assert_eq!(plan.step, 15);
        assert!(!plan.wrap_reset);
        assert_eq!(plan.scroll_after, 67);
        let plan = sub_47e7b0_plan(true, 480, 1, 68, 250, false, false, 0).unwrap();
        assert_eq!((plan.band_lo, plan.band_hi), (0, 465));
        assert_eq!(
            sub_47e7b0_plan(true, 480, 0, 68, 250, true, false, 0)
                .unwrap()
                .scroll_after,
            88
        );
        assert_eq!(
            sub_47e7b0_plan(true, 480, 0, 240, 250, true, false, 0)
                .unwrap()
                .scroll_after,
            260
        );
        assert_eq!(
            sub_47e7b0_plan(true, 480, 0, 250, 250, true, false, 0)
                .unwrap()
                .scroll_after,
            250
        );
        assert_eq!(
            sub_47e7b0_plan(true, 480, 0, 68, 250, false, true, 0)
                .unwrap()
                .scroll_after,
            48
        );
        assert_eq!(
            sub_47e7b0_plan(true, 480, 0, 68, 250, false, false, 1)
                .unwrap()
                .scroll_after,
            68
        );
        let plan = sub_47e7b0_plan(true, 480, 0, -10000, 250, false, false, 1).unwrap();
        assert!(plan.wrap_reset);
        assert_eq!(plan.scroll_after, 250);
    }

    #[test]
    fn batch216_photo_timer_matches_sub_47e9e0() {
        let mut state = PhotoTimerState {
            timer: 0,
            hover: false,
            counter_834: 0,
        };
        assert!(sub_47e9e0_tick(&mut state, false, false, 0, false, false).is_none());
        assert_eq!(state.timer, 0);

        let out = sub_47e9e0_tick(&mut state, true, true, 0, false, false).unwrap();
        assert!(out.applied_widget_flags);
        assert!(!out.advanced);
        assert_eq!(state.timer, 0);

        let out = sub_47e9e0_tick(&mut state, true, false, 0, false, false).unwrap();
        assert!(out.advanced);
        assert_eq!(out.limit, 60);
        assert_eq!(state.timer, 1);
        assert!(!out.reset_cycle);

        state.timer = 10;
        let out = sub_47e9e0_tick(&mut state, true, false, 1, false, false).unwrap();
        assert!(!out.advanced);
        assert_eq!(state.timer, 10);

        state.timer = 10;
        let out = sub_47e9e0_tick(&mut state, true, false, 0, false, false).unwrap();
        assert!(out.advanced);
        assert_eq!(out.limit, 60);
        assert_eq!(state.timer, 11);

        state.timer = 10;
        let out = sub_47e9e0_tick(&mut state, true, false, 1, true, false).unwrap();
        assert!(out.reset_cycle);
        assert_eq!(out.limit, 10);
        assert_eq!(state.timer, 0);
        assert_eq!(state.counter_834, 0);

        state.timer = 10;
        state.hover = true;
        state.counter_834 = 3;
        let out = sub_47e9e0_tick(&mut state, true, false, 1, false, true).unwrap();
        assert!(out.reset_cycle);
        assert_eq!(state.timer, 0);
        assert!(!state.hover);
        assert_eq!(state.counter_834, 4);

        state.timer = 59;
        state.counter_834 = 9;
        state.hover = false;
        let out = sub_47e9e0_tick(&mut state, true, false, 0, false, false).unwrap();
        assert!(out.advanced);
        assert_eq!(out.limit, 60);
        assert_eq!(state.timer, 60);
        assert!(!out.reset_cycle);
        let out = sub_47e9e0_tick(&mut state, true, false, 0, false, false).unwrap();
        assert!(out.reset_cycle);
        assert_eq!(state.timer, 0);
        assert_eq!(state.counter_834, 0);

        state.timer = 0;
        state.hover = true;
        state.counter_834 = 1;
        let _ = sub_47e9e0_tick(&mut state, true, false, 0, false, false);
        assert!(state.hover);
        state.timer = 60;
        let _ = sub_47e9e0_tick(&mut state, true, false, 0, false, false);
        assert!(!state.hover);
        assert_eq!(state.counter_834, 2);
    }

    #[test]
    fn batch216_speed_word_and_side_flag_match_sub_44e150() {
        assert_eq!(SUB_44E150_SPEED_SCALE, 1024.0);
        assert_eq!(sub_44e150_speed_word(1.5), 1536);
        assert_eq!(sub_44e150_speed_word(-2.25), -2304);
        assert_eq!(sub_44e150_speed_word(1.0009), 1024);
        assert_eq!(sub_44e150_speed_word(0.0), 0);
        assert_eq!(sub_44e150_side_flag(-1.0, 0), 1);
        assert_eq!(sub_44e150_side_flag(1.0, 0), 0);
        assert_eq!(sub_44e150_side_flag(0.0, 0), 1);
        assert_eq!(sub_44e150_side_flag(-1.0, 1), 0);
        assert_eq!(sub_44e150_side_flag(1.0, 1), 1);
        assert_eq!(sub_44e150_side_flag(1.0, 2), 2);
        assert_eq!(sub_44e150_side_flag(-1.0, 2), 3);
    }

    #[test]
    fn batch216_nearest_rival_selection_matches_sub_402050() {
        assert_eq!(SUB_402050_SENTINEL, 10000.0);
        let distances = [500.0, 100.0, 50.0, 200.0];
        let preferred = [false, false, true, true];
        assert_eq!(sub_402050_select(&distances, &preferred), Some(2));
        let none_preferred = [false, false, false, false];
        assert_eq!(sub_402050_select(&distances, &none_preferred), Some(2));
        let all_preferred = [true, true, true, true];
        assert_eq!(sub_402050_select(&distances, &all_preferred), Some(2));
        let tie = [50.0, 50.0];
        assert_eq!(sub_402050_select(&tie, &[true, true]), Some(0));
        assert_eq!(sub_402050_select(&[10000.0, 10001.0], &[true, true]), None);
        assert_eq!(sub_402050_select(&[], &[]), None);
        let preferred_outranks_distance = [1.0, 2.0];
        let preferred = [false, true];
        assert_eq!(
            sub_402050_select(&preferred_outranks_distance, &preferred),
            Some(1)
        );
    }

    #[test]
    fn batch216_track_node_stepping_matches_sub_41b400() {
        assert_eq!(sub_41b400_wrap_delta(120, 100, 1087), 20);
        assert_eq!(sub_41b400_wrap_delta(5, 100, 1087), 992);
        assert_eq!(sub_41b400_wrap_delta(-2, 5, 1087), -7);
        assert_eq!(sub_41b400_wrap_delta(2000, 5, 1087), 1995);
        assert_eq!(sub_41b400_gap(0), 4);
        assert_eq!(sub_41b400_gap(1), 4);
        assert_eq!(sub_41b400_gap(2), 4);
        assert_eq!(sub_41b400_gap(3), 6);
        assert_eq!(sub_41b400_gap(-3), 6);
        assert_eq!(sub_41b400_advance(0, -1, 5, None, |n| n == 3), Some(3));
        assert_eq!(sub_41b400_advance(4, 1, 5, None, |n| n == 1), Some(1));
        assert_eq!(sub_41b400_advance(0, -1, 5, Some(0), |_| false), None);
        assert_eq!(sub_41b400_advance(2, 1, 5, None, |_| true), Some(2));
        assert_eq!(sub_41b400_advance(0, -1, 5, Some(3), |n| n == 4), Some(4));
    }

    #[test]
    fn batch216_update_header_validation_matches_sub_431df0() {
        assert!(sub_431df0_header_ok(1, 0x10, 0, 0x10));
        assert!(!sub_431df0_header_ok(0, 0x10, 0, 0x10));
        assert!(!sub_431df0_header_ok(1, 0x0F, 0, 0x10));
        assert!(!sub_431df0_header_ok(1, 0x10, 1, 0x10));
        assert!(sub_431df0_header_ok(1, 0x10, 0x10, 0x20));
        assert!(sub_431df0_header_ok(2, 0x20, 0x30, 0x50));
        assert!(!sub_431df0_header_ok(1, u32::MAX, 1, u32::MAX));
    }

    #[test]
    fn batch216_progress_record_update_matches_sub_452590() {
        let mut state = Sub452590State::new();
        state.record[3] = -1;
        state.record[12] = 0;
        let live = sub_452590_apply(&mut state, 1, 77, 5, 0.5, 100, 200);
        assert!(live);
        assert_eq!(state.record[13], 1);
        assert_eq!(state.record[15], 100);
        assert_eq!(state.record[3], 5);
        assert_eq!(state.record[8], 77);
        assert_eq!(state.counters[1], 1);
        assert_eq!(state.counters[6], 5);
        assert_eq!(state.counters[11], 77);
        assert_eq!(state.sums[1], 0.5);
        assert_eq!(state.counts[1], 1);
        assert_eq!(state.sums[0], 0.0);

        let unchanged_high = sub_452590_apply(&mut state, 1, 88, 6, 0.25, 101, -1);
        assert!(!unchanged_high);
        assert_eq!(state.record[3], 5);
        assert_eq!(state.record[8], 77);
        assert_eq!(state.record[15], 101);
        assert_eq!(state.counters[1], 2);
        assert_eq!(state.counters[6], 6);
        assert_eq!(state.counters[11], 88);
        assert_eq!(state.sums[1], 0.75);
        assert_eq!(state.counts[1], 2);

        let mut zero_branch = Sub452590State::new();
        zero_branch.record[3] = -1;
        let live = sub_452590_apply(&mut zero_branch, 1, 55, 0, 1.5, 10, 20);
        assert!(live);
        assert_eq!(zero_branch.record[3], 0);
        assert_eq!(zero_branch.record[8], 55);
        assert_eq!(zero_branch.sums[0], 1.5);
        assert_eq!(zero_branch.counts[0], 1);
        assert_eq!(zero_branch.sums[1], 0.0);
        assert_eq!(zero_branch.counters[1], 1);
        zero_branch.record[12] = 2;
        assert!(!sub_452590_apply(&mut zero_branch, 1, 56, 0, 2.5, 11, 21));
        assert_eq!(zero_branch.sums[0], 4.0);
        assert_eq!(zero_branch.counts[0], 2);
    }

    #[test]
    fn batch216_racer_update_path_priority_matches_sub_41b8b0() {
        assert_eq!(
            sub_41b8b0_path(0x40, false, false, false),
            RacerUpdatePath::Base40
        );
        assert_eq!(
            sub_41b8b0_path(0xC4, false, false, false),
            RacerUpdatePath::Base40
        );
        assert_eq!(
            sub_41b8b0_path(0x04, false, false, false),
            RacerUpdatePath::Base04
        );
        assert_eq!(
            sub_41b8b0_path(0x10, false, false, false),
            RacerUpdatePath::Base10
        );
        assert_eq!(
            sub_41b8b0_path(0x08, false, false, false),
            RacerUpdatePath::Base08
        );
        assert_eq!(
            sub_41b8b0_path(0x80, false, false, false),
            RacerUpdatePath::Base80
        );
        assert_eq!(
            sub_41b8b0_path(0, true, true, true),
            RacerUpdatePath::Falling
        );
        assert_eq!(
            sub_41b8b0_path(0, true, false, true),
            RacerUpdatePath::Other
        );
        assert_eq!(
            sub_41b8b0_path(0, true, true, false),
            RacerUpdatePath::Other
        );
        assert_eq!(
            sub_41b8b0_path(0, false, true, true),
            RacerUpdatePath::Other
        );
    }

    #[test]
    fn batch216_assist_branch_gate_matches_sub_414b30() {
        assert!(sub_414b30_plan(10, false, false).is_none());
        assert!(!sub_414b30_plan(9, false, false).unwrap().tail_branch);
        let plan = sub_414b30_plan(8, false, false).unwrap();
        assert!(!plan.tail_branch);
        assert_eq!(plan.probe_code, Some(123));
        assert!(!plan.extra_negative_event);
        let plan = sub_414b30_plan(8, true, true).unwrap();
        assert_eq!(plan.probe_code, Some(38));
        assert!(plan.extra_negative_event);
        let plan = sub_414b30_plan(0, true, true).unwrap();
        assert!(!plan.tail_branch);
        assert_eq!(plan.probe_code, Some(38));
        assert!(sub_414b30_plan(11, true, true).is_none());
        let plan = sub_414b30_plan(9, true, true).unwrap();
        assert!(!plan.tail_branch);
        assert_eq!(plan.probe_code, Some(38));
        assert!(plan.extra_negative_event);
    }

    #[test]
    fn batch216_race_start_offset_matches_sub_415970() {
        assert_eq!(sub_415970_base_offset(0, 100), Some(125));
        assert_eq!(sub_415970_base_offset(1, 100), Some(117));
        assert_eq!(sub_415970_base_offset(2, 100), None);
        assert_eq!(sub_415970_base_offset(0, 0), Some(25));
        assert_eq!(sub_415970_base_offset(1, -20), Some(-3));
    }
}
