//! Retail 4.50 alignment batch 206 (`0x00401000..0x00480000`).
//!
//! Each entry was selected from `docs/data/function_inventory.json` with
//! `status == untouched`, `is_lib == false`, `is_thunk == false` and
//! `decompiled_ok == true`; names were checked against
//! `docs/FUNCTION_ALIGNMENT.md` and every `crates/**/*.rs` file first.  The
//! behavior follows `re/decompiled/all/<EA>_<name>.c`, with a few call
//! arguments recovered from the existing IDA database (noted where it matters).
//! Every test is a pure integer/bit-level assertion or a fixed float-bit
//! expectation derived from the decompiled constants; no screenshot, MAE or
//! SSIM signal is involved.

#![allow(dead_code)]

use crate::retail_align_batch161::retail_screen_name_matches;
use crate::retail_state_ops11::sub_4eca00;
use nfs4_engine::retail_getters::sub_480190;

// ---------------------------------------------------------------------------
// 0x00402FB0
// ---------------------------------------------------------------------------

/// `dbl_5910BF` in the retail image (`0x402f4ac710cb295f` = 15.64605).
pub const SUB_402FB0_DBL_5910BF_BITS: u64 = 0x402f_4ac7_10cb_295f;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub402fb0State {
    /// `result[364] != 0`
    pub has_364: bool,
    /// `result[365]` (a pointer) is non-null
    pub has_365: bool,
    /// `*(float *)(result[364] + 2084)`
    pub rec_float_2084: f32,
    /// `*(float *)(result[364] + 2080)`
    pub rec_float_2080: f32,
    /// `result[525]`
    pub state_dword_525: i32,
    /// `*((float *)result + 520)` = float at byte offset 2080
    pub state_float_2080: f32,
    /// `*(int *)result[365]`
    pub other_first_dword: i32,
    /// byte at `result + 1449`
    pub flags_1449: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub402fb0Globals {
    pub dword_5cb41c: i32,
    pub dword_5cb424: i32,
    pub dword_5cb420: usize,
    pub dword_5ccf1c: [i32; 3],
    pub dword_5ccec8: [i32; 3],
    pub dword_5ccf20: i32,
    pub dword_5ccf24: i32,
}

/// `sub_402FB0`: guarded score update on the racer/game globals.  The
/// decompiled body starts with `result[364] != 0 && result[365] != null`;
/// when the state is inside the score window (`rec+2084 < dbl_5910BF`,
/// `result[525] == 0`, `|dword_5CB41C| < 5`) the low priority bit 4 of
/// `result+1449` is set.  `dword_5CB424` then adds 10 to
/// `dword_5CCF1C[index]`; otherwise the sign mismatch adds 70 to
/// `dword_5CCEC8[index]`, high `dword_5CB41C`/`*result[365]==2` adds 10, and
/// the low-index fallback splits 30/10 between `dword_5CCF20/24/1C` exactly
/// as the switch-like branch below.  The last branch sets flag 4 too.
pub fn sub_402fb0(
    state: &mut Sub402fb0State,
    globals: &mut Sub402fb0Globals,
    threshold_5910bf: f64,
    mut sub_41de40_is_nonzero: impl FnMut() -> bool,
) -> i32 {
    if !(state.has_364 && state.has_365) {
        return 0;
    }
    if (state.rec_float_2084 as f64) < threshold_5910bf && state.state_dword_525 == 0 {
        if globals.dword_5cb41c.wrapping_abs() < 5 {
            state.flags_1449 |= 4;
        }
    }
    if globals.dword_5cb424 != 0 {
        globals.dword_5ccf1c[globals.dword_5cb420] += 10;
    } else if globals.dword_5cb41c != 0 || sub_41de40_is_nonzero() {
        if (state.rec_float_2080 < 0.0) != (state.state_float_2080 < 0.0) {
            globals.dword_5ccec8[globals.dword_5cb420] += 70;
        } else if globals.dword_5cb41c > 6 || state.other_first_dword == 2 {
            globals.dword_5ccf1c[globals.dword_5cb420] += 10;
        } else {
            match globals.dword_5cb420 {
                0 => {
                    globals.dword_5ccf20 += 30;
                    globals.dword_5ccf1c[0] += 10;
                }
                1 => {
                    globals.dword_5ccf20 += 10;
                    globals.dword_5ccf24 += 30;
                    globals.dword_5ccf1c[0] += 30;
                }
                2 => {
                    globals.dword_5ccf24 += 10;
                    globals.dword_5ccf20 += 30;
                }
                _ => {}
            }
        }
    } else {
        state.flags_1449 |= 4;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004067A0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4067a0Rec {
    /// byte at `v9 + 504`
    pub flag_504: u8,
    /// dword at `v9 + 684`
    pub field_684: i32,
    /// dword at `v9 + 248`, passed to `sub_41C9C0`
    pub field_248: i32,
    /// `*(int *)(*(a1 + 664) + 8 + 60)` (tested only when `distance >= 50`)
    pub link_flag_60: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4067a0Input {
    /// `*(int *)(a1 + 664) != 0`
    pub has_664: bool,
    /// `*(int *)(*(a1 + 664) + 8)` is non-null
    pub entry_present: bool,
    /// `***(a1 + 664)` as an integer (zero means empty)
    pub entry_first_dword: i32,
    pub rec: Option<Sub4067a0Rec>,
    /// integer identity of the `v9` pointer
    pub v9_id: i32,
    /// byte at `dword_5CD09C + 4 * v10 + 1` has bit 2
    pub axis_blocked: bool,
    pub dword_7c4cf8: i32,
    pub dword_7c4cfc: i32,
    pub byte_496: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4067a0Output {
    pub dword_668: i32,
    pub byte_496: u8,
    pub word_2: u16,
    pub word_4: u16,
    pub returned: i32,
}

/// `sub_4067A0`: start from `*(a1+668)=0` and clear bit 0 of `*(a1+496)`.
/// When the entry selected by `*(a1+664)` has a record, the record is rejected
/// if its byte 504 has bit 0 together with dword 684 equal to 3 or 4, or if the
/// axis byte `dword_5CD09C[4*v10+1]` has bit 2.  `sub_41C9C0(a2,v10)` is
/// reduced to its absolute value: `>= 50` returns 1 and writes the word at
/// `*(a1+664)+2` = `v10` and `+4` = 10 when the link flag is set; `< 50`
/// stores the record pointer in `*(a1+668)` and sets bit 0 of `*(a1+496)`
/// when either global `7C4CF8`/`7C4CFC` is non-zero.
pub fn sub_4067a0(
    input: &Sub4067a0Input,
    mut sub_41c9c0: impl FnMut(i32) -> i32,
) -> Sub4067a0Output {
    let mut output = Sub4067a0Output {
        dword_668: 0,
        byte_496: input.byte_496 & !1,
        ..Sub4067a0Output::default()
    };
    if !input.has_664 || !input.entry_present || input.entry_first_dword == 0 {
        return output;
    }
    let Some(rec) = input.rec else {
        return output;
    };
    let selection_rejected = (rec.flag_504 & 1) != 0 && (rec.field_684 == 3 || rec.field_684 == 4);
    if selection_rejected || input.axis_blocked {
        return output;
    }
    let delta = sub_41c9c0(rec.field_248);
    let magnitude = delta.wrapping_abs();
    if magnitude < 50 {
        output.dword_668 = input.v9_id;
        if input.dword_7c4cf8 != 0 || input.dword_7c4cfc != 0 {
            output.byte_496 |= 1;
        }
        return output;
    }
    if rec.link_flag_60 {
        output.word_2 = rec.field_248 as u16;
        output.word_4 = 10;
        output.returned = 1;
    }
    output
}

// ---------------------------------------------------------------------------
// 0x004096... is not part of this batch; 0x0040B340 follows
// ---------------------------------------------------------------------------

/// `sub_40B340`: the per-entry progress lane calculation.  `dbl_5914A0` was
/// read from the retail image as `0.5` (`000000000000e03f`).  The helper
/// `sub_444820` writes the current progress value that the decompiler called
/// `v17`; here it is the `progress` closure result.  For every matching racer
/// id the lane is `2*(i/2)+2`, forward wraps once at `dword_65A9D0`, and the
/// reverse direction subtracts the lane from progress and wraps once at the
/// lap length.  The final weight is `int68*float56` (negated) or
/// `int72*float60`, selected by parity versus `dword_5ACEB0 > 0`, and
/// multiplied by 0.5.  The returned float triples's tail is fixed to
/// `a3[1] = 0.5`, `a3[2] = 0.0`.
pub fn sub_40b340(
    racer_id: i32,
    lap_length: i32,
    racer_count: usize,
    ids: &[i32],
    direction_flag_7c4cf0: i32,
    player_order_5aceb0: i32,
    mut progress: impl FnMut() -> i32,
    car_field_56: impl Fn(i32) -> f32,
    car_field_60: impl Fn(i32) -> f32,
    car_field_68: impl Fn(i32) -> i32,
    car_field_72: impl Fn(i32) -> i32,
) -> (i32, [f32; 3]) {
    let mut out_index = 0i32;
    let mut out = [0.0f32; 3];
    for i in 0..racer_count.min(ids.len()) {
        if racer_id != ids[i] {
            continue;
        }
        let current = progress();
        let lane = 2 * (i as i32 / 2) + 2;
        let lane_index = if direction_flag_7c4cf0 != 0 {
            let shifted = lane + current;
            if lane < 0 {
                if shifted < 0 {
                    shifted + lap_length
                } else {
                    shifted
                }
            } else if shifted >= lap_length {
                shifted - lap_length
            } else {
                shifted
            }
        } else {
            let minus_lane = -lane;
            let shifted = current - lane;
            if minus_lane < 0 {
                if shifted < 0 {
                    current - lane + lap_length
                } else {
                    shifted
                }
            } else if shifted >= lap_length {
                shifted - lap_length
            } else {
                shifted
            }
        };
        out_index = lane_index;
        let even = i % 2 == 0;
        let mid = if even != (player_order_5aceb0 > 0) {
            -(car_field_68(lane_index) as f64) * (car_field_56(lane_index) as f64)
        } else {
            (car_field_72(lane_index) as f64) * (car_field_60(lane_index) as f64)
        };
        out[0] = (mid * 0.5) as f32;
    }
    out[2] = 0.0;
    out[1] = 0.5;
    (out_index, out)
}

// ---------------------------------------------------------------------------
// 0x0040B800
// ---------------------------------------------------------------------------

/// `sub_40B800`: slot queue bookkeeping.  If table `dword_5CCA20[slot]` is
/// empty insert `a1`; in mode `dword_7C4BEC == 0`, a non-zero byte at
/// `a1+1115` walks the chain with `sub_40B6A0` until it no longer returns
/// `a1` and then stamps `dword_5CCA28[slot] = dword_853B5C + 640`.  A node
/// whose first byte at `a1+1908` equals 8 is rewritten to 2 and returns its
/// `+16` dword.  Otherwise a non-zero byte at `a1+1133` pops `a1` from the
/// queue, clears the timestamp and returns the next entry.
pub fn sub_40b800(
    a1: i32,
    slot: usize,
    byte_1115: bool,
    byte_1133: bool,
    dword_7c4bec: i32,
    dword_853b5c: i32,
    roots_5cca20: &mut [i32],
    times_5cca28: &mut [i32],
    node_kind_1908: &mut i32,
    node_value_16: i32,
    mut next_40b6a0: impl FnMut(i32) -> i32,
) -> i32 {
    if slot >= roots_5cca20.len() || slot >= times_5cca28.len() {
        return 0;
    }
    if roots_5cca20[slot] == 0 {
        roots_5cca20[slot] = a1;
    }
    if dword_7c4bec == 0 {
        if byte_1115 {
            loop {
                roots_5cca20[slot] = next_40b6a0(roots_5cca20[slot]);
                if roots_5cca20[slot] != a1 {
                    break;
                }
            }
            times_5cca28[slot] = dword_853b5c + 640;
        }
        if *node_kind_1908 == 8 {
            *node_kind_1908 = 2;
            return node_value_16;
        }
        if byte_1133 {
            if roots_5cca20[slot] == a1 {
                roots_5cca20[slot] = next_40b6a0(roots_5cca20[slot]);
            }
            times_5cca28[slot] = 0;
            return roots_5cca20[slot];
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00409170
// ---------------------------------------------------------------------------

/// `sub_409170`: time-gated choice between two racer classes.  The gate is
/// `last_tick + 960 < now_tick`; a random remainder modulo 6 selects the
/// visible-agent scan (0..=3) or the candidate list (4|5, or when the first
/// scan produced no result).  `sub_5474D8` is supplied as the `roll`
/// closure; the IDA disassembly shows `div ecx` with `ecx = 6` (the
/// decompiler printed the lost divisor as `v2`).  A hit calls the shared
/// trigger callback and returns its non-zero status; the second class picks
/// `roll % candidate_count` from entries passing the flag tests and then
/// returns 1.
pub fn sub_409170(
    last_tick_5bf2b4: i32,
    now_tick_853b5c: i32,
    visible_agent_count: usize,
    candidate_count: usize,
    mut roll: impl FnMut() -> u32,
    mut visible_agent_field_16: impl FnMut(usize) -> Option<i32>,
    mut trigger_416590: impl FnMut(i32) -> i32,
    mut candidate_value: impl FnMut(usize) -> Option<i32>,
) -> i32 {
    if last_tick_5bf2b4.wrapping_add(960) >= now_tick_853b5c {
        return 0;
    }
    let class = roll() % 6;
    match class {
        0..=3 => {
            for i in 0..visible_agent_count {
                if let Some(field) = visible_agent_field_16(i) {
                    let hit = trigger_416590(field);
                    if hit != 0 {
                        return hit;
                    }
                    break;
                }
            }
        }
        4 | 5 => {}
        _ => return 0,
    }
    let mut choices = Vec::new();
    for i in 0..candidate_count {
        if let Some(value) = candidate_value(i) {
            choices.push(value);
        }
    }
    if choices.is_empty() {
        return 0;
    }
    let index = (roll() % choices.len() as u32) as usize;
    let _ = trigger_416590(choices[index]);
    1
}

// ---------------------------------------------------------------------------
// 0x00413420
// ---------------------------------------------------------------------------

/// `sub_413420`: select the helicopter banter audio queue and send the fixed
/// `sub_525210` tuple.  Entry base is `dword_5CCB94 + 8*result`: `kind` is
/// the second dword, kind 97 offsets the base by `dword_5ACE24`, kinds 97/98/99
/// use the base unchanged, all other kinds add `random % kind`.  If
/// `dword_5CF1DC < 0` the fixed diagnostic arguments 15 and 991 are emitted.
pub fn sub_413420(
    result: i32,
    dword_5aebf4_nonzero: bool,
    entry: Option<(i32, i32)>,
    dword_5ace24: i32,
    dword_5cf1dc: i32,
    random_5474d8: u64,
    mut on_failed_bank: impl FnMut(i32, i32),
    mut play_525210: impl FnMut([i32; 8]) -> i32,
) -> i32 {
    let Some((base, kind)) = entry else {
        return result;
    };
    if !dword_5aebf4_nonzero || base == -1 {
        return result;
    }
    let shifted_base = if kind == 97 {
        dword_5ace24.wrapping_add(base)
    } else {
        base
    };
    let mut value = shifted_base;
    if kind != 99 && kind != 97 && kind != 98 {
        value = shifted_base.wrapping_add((random_5474d8 % kind as u64) as i32);
    }
    if dword_5cf1dc < 0 {
        on_failed_bank(15, 991);
    }
    play_525210([value, 127, 64, 0, dword_5cf1dc, 0, 6, 0])
}

// ---------------------------------------------------------------------------
// 0x0041A5C0
// ---------------------------------------------------------------------------

/// `sub_41A5C0`: rank-based lane counter adjustment.  `v2` is +1 when
/// `dword_7C4CF0` differs from `((a1[1449] & 2) == 0)` and -1 otherwise;
/// the signed rank delta `sub_41C9C0(a2, a1[248]) * v2` triggers only in
/// `1..=13`.  Then `sub_41E4E0()` is compared against
/// `j + a1[1476] - 1` for j=0..3 and matching `dword_5CCEBC[j]` is reduced by
/// 19.  `a1[1449]` and `a1[1476]` are byte/dword fields of the racer.
pub fn sub_41a5c0(
    a1_1449_byte: u8,
    a1_248: i32,
    a1_1476: i32,
    dword_7c4cf0: i32,
    visible_count_86fa88: usize,
    mut visible_entry_byte4: impl FnMut(usize) -> bool,
    mut rank_delta_41c9c0: impl FnMut(i32) -> i32,
    mut slot_41e4e0: impl FnMut() -> i32,
    lane_counters_5ccebc: &mut [i32; 4],
) -> usize {
    let sign = if (dword_7c4cf0 != 0) != ((a1_1449_byte & 2) == 0) {
        1
    } else {
        -1
    };
    for i in 0..visible_count_86fa88 {
        if !visible_entry_byte4(i) {
            continue;
        }
        let weighted = rank_delta_41c9c0(a1_248) * sign;
        if weighted > 0 && weighted <= 13 {
            let slot = slot_41e4e0();
            for (j, counter) in lane_counters_5ccebc.iter_mut().enumerate().take(3) {
                if j as i32 + a1_1476 - 1 == slot {
                    *counter -= 19;
                }
            }
        }
    }
    visible_count_86fa88
}

// ---------------------------------------------------------------------------
// 0x0041C360
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub41c360Layout {
    /// `dword_5CD090`
    pub base: i32,
    /// `dword_5CD094`
    pub half_offset: i32,
    /// `dword_5CD098`
    pub data_offset: i32,
    /// floats written at `dword_5CD098 + 4*i`
    pub fill_bits: Vec<u32>,
}

/// `sub_41C360`: speed-file allocation layout.  `half = (count+1)/2` and
/// `need = 5*count + half`.  A non-zero `sub_548540(a1)` block is laid out as
/// `base`, `base+half`, `base+half+count`; when the live heap `sub_545940()`
/// is below `need`, a new block from `sub_545990()` replaces it, is
/// registered with `sub_548660(new,new)`, the old block is released and the
/// loop calls `sub_41C550(i,0)`, `sub_41E0D0(2.0)` and writes the `a2` f64
/// truncated to f32 at `data + 4*i`.  The final heap size must equal `need`
/// or `sub_4010E0("Invalid speed file...")` is invoked.
pub fn sub_41c360(
    count: i32,
    fill_value: f64,
    existing_block: i32,
    mut heap_used_545940: impl FnMut() -> i32,
    mut allocate_545990: impl FnMut() -> i32,
    mut register_548660: impl FnMut(i32),
    mut release_545b30: impl FnMut(i32),
    mut cycle_41c550: impl FnMut(i32, i32),
    mut step_41e0d0: impl FnMut(f64),
    mut on_invalid_speed_file: impl FnMut(),
) -> Sub41c360Layout {
    let half = (count + 1) / 2;
    let need = 5 * count + half;
    let mut layout = Sub41c360Layout::default();
    let mut block = existing_block;
    if block != 0 {
        layout.base = block;
        layout.half_offset = half + block;
        layout.data_offset = count + half + block;
        if heap_used_545940() < need {
            let old_block = block;
            block = allocate_545990();
            layout.base = block;
            layout.half_offset = (count + 1) / 2 + layout.base;
            layout.data_offset = count + layout.half_offset;
            register_548660(layout.base);
            release_545b30(old_block);
            for i in 0..count.max(0) {
                cycle_41c550(i, 0);
                step_41e0d0(2.0);
                layout.fill_bits.push((fill_value as f32).to_bits());
            }
        }
    }
    if heap_used_545940() != need {
        on_invalid_speed_file();
    }
    layout
}

// ---------------------------------------------------------------------------
// 0x0041FD10
// ---------------------------------------------------------------------------

/// `sub_41FD10`: if `dword_5CEA5C != 0` first call `sub_421720`; then when
/// either `dword_5AEBF4` or `dword_5AEBF8` is non-zero return
/// `sub_549AC4()`, otherwise return the first call's result.  The original
/// leaves `result` uninitialized when both flags are clear, so `None` models
/// that never-assigned path.
pub fn sub_41fd10(
    dword_5cea5c_nonzero: bool,
    dword_5aebf4_nonzero: bool,
    dword_5aebf8_nonzero: bool,
    mut sub_421720: impl FnMut() -> i32,
    mut sub_549ac4: impl FnMut() -> i32,
) -> Option<i32> {
    let first = if dword_5cea5c_nonzero {
        Some(sub_421720())
    } else {
        None
    };
    if dword_5aebf4_nonzero || dword_5aebf8_nonzero {
        return Some(sub_549ac4());
    }
    first
}

// ---------------------------------------------------------------------------
// 0x004213C0 / 0x00421550 (shared text-widget state)
// ---------------------------------------------------------------------------

/// Text ids read from the `mov eax, imm` immediates in the IDA disassembly of
/// `sub_4213C0` and `sub_421550`; the decompiler lost the `eax` values.
pub const SUB_4213C0_TEXT_IDS: [u32; 3] = [0x0E0, 0x2A1, 0x2A0];
pub const SUB_421550_TEXT_IDS_LOCATION: [u32; 2] = [0x0E1, 0x0E0];
pub const SUB_421550_TEXT_IDS_CAR: [u32; 2] = [0x0E2, 0x0E0];
pub const SUB_421550_TEXT_IDS_DEFAULT: [u32; 3] = [0x0E0, 0x2A1, 0x2A0];
pub const SUB_421550_TEXT_IDS_OTHER: [u32; 3] = [0x0E0, 0x2A0, 0x2A1];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub421xState {
    /// `dword_5CEA5C` / initialization latch
    pub initialized: bool,
    /// `dword_5CEA60`
    pub active: bool,
    /// low dword of `qword_5CEB98`
    pub qword_low: i32,
    /// high dword of `qword_5CEB98`
    pub qword_high: i32,
    /// `dword_5CEBA0`
    pub dword_a0: i32,
    /// `dword_5CEBA4`
    pub dword_a4: i32,
}

/// Argument words recovered from the IDA disassembly of `call sub_481A00`
/// (`eax, edx, ecx, ebx, stack slots`, callback in the last stack slot):
/// `[mode, edx, ecx, ebx, 0, 0, 0, callback]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub481a00Call {
    pub words: [i32; 8],
}

pub const SUB_481A00_QWORD_5CEB98: i32 = 0x005C_EB98;
/// Dump code bytes at `0x421622` and `0x42167B` are `b9 a0 eb 5c 00`
/// (`mov ecx, 0x5CEBA0`); the previous `0x5CEB94` value was wrong.
pub const SUB_481A00_DWORD_5CEBA0: i32 = 0x005C_EBA0;
pub const SUB_421130: i32 = 0x0042_1130;
pub const SUB_420E90: i32 = 0x0042_0E90;
pub const SUB_462DA0: i32 = 0x0046_2DA0;

/// `sub_4213C0`: initialize the text widget group (if `dword_5CEA5C` is zero),
/// set `dword_5CEA60=1`, resolve text ids `0xE0`, `0x2A1`, `0x2A0`, store
/// `&unk_59225B` as the high qword half and schedule `sub_481A00` with
/// callback `sub_420E90`.
pub fn sub_4213c0(
    state: &mut Sub421xState,
    mut init_4216e0: impl FnMut(),
    mut text_530080: impl FnMut(u32) -> i32,
    mut schedule_481a00: impl FnMut(Sub481a00Call) -> i32,
) -> i32 {
    if !state.initialized {
        init_4216e0();
        state.initialized = true;
    }
    state.active = true;
    state.qword_low = text_530080(SUB_4213C0_TEXT_IDS[0]);
    state.qword_high = 0x0059_225B;
    state.dword_a0 = text_530080(SUB_4213C0_TEXT_IDS[1]);
    state.dword_a4 = text_530080(SUB_4213C0_TEXT_IDS[2]);
    schedule_481a00(Sub481a00Call {
        words: [
            2,
            SUB_481A00_QWORD_5CEB98,
            SUB_481A00_DWORD_5CEBA0,
            2,
            0,
            0,
            0,
            SUB_420E90,
        ],
    })
}

/// `sub_421550(a1)`: the CD-audio menu variant.  It first executes the fixed
/// MCI command `set cdaudio door open`; for `a1 == 3` the two text widgets are
/// `0xE1/0xE0`, for `a1 == 2` they are `0xE2/0xE0`, for `a1 == 0` the default
/// pair is `0xE0` plus `&unk_592288` with `0x2A1/0x2A0`, and any other value
/// uses `&unk_592289`, `0x2A0/0x2A1` and callback `sub_421130`.
pub fn sub_421550(
    a1: i32,
    state: &mut Sub421xState,
    mut init_4216e0: impl FnMut(),
    mut mci_send_string: impl FnMut(&str, i32, i32, i32) -> i32,
    mut text_530080: impl FnMut(u32) -> i32,
    mut schedule_481a00: impl FnMut(Sub481a00Call) -> i32,
) -> i32 {
    if !state.initialized {
        init_4216e0();
        state.initialized = true;
    }
    state.active = true;
    let _ = mci_send_string("set cdaudio door open", 0, 0, 0);
    if a1 == 3 {
        state.qword_low = text_530080(SUB_421550_TEXT_IDS_LOCATION[0]);
        state.qword_high = text_530080(SUB_421550_TEXT_IDS_LOCATION[1]);
        return state.qword_high;
    }
    if a1 == 2 {
        state.qword_low = text_530080(SUB_421550_TEXT_IDS_CAR[0]);
        state.qword_high = text_530080(SUB_421550_TEXT_IDS_CAR[1]);
        return state.qword_high;
    }
    let (ids, high_pointer, callback) = if a1 == 0 {
        (SUB_421550_TEXT_IDS_DEFAULT, 0x0059_2288, SUB_420E90)
    } else {
        (SUB_421550_TEXT_IDS_OTHER, 0x0059_2289, SUB_421130)
    };
    state.qword_low = text_530080(ids[0]);
    state.qword_high = high_pointer;
    state.dword_a0 = text_530080(ids[1]);
    state.dword_a4 = text_530080(ids[2]);
    schedule_481a00(Sub481a00Call {
        words: [
            2,
            SUB_481A00_QWORD_5CEB98,
            SUB_481A00_DWORD_5CEBA0,
            2,
            0,
            0,
            0,
            callback,
        ],
    })
}

// ---------------------------------------------------------------------------
// 0x00429170
// ---------------------------------------------------------------------------

/// Distance cutoff `75` and tags `37` (selection 0) / `38` (selection != 0)
/// from `sub_429170`; `100000` is the initial top score.
pub const SUB_429170_DISTANCE_LIMIT: i32 = 75;
pub const SUB_429170_INITIAL_SCORE: i32 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub429170Entry {
    pub id: i32,
    pub score: i32,
    pub score_squared: i32,
    pub tag: i32,
}

/// `sub_429170`: keep the best `capacity` candidates whose distance from
/// `sub_4293F0` is `< 75`, sorted ascending by distance (insertion into the
/// pair buffer `v5[4*i-1]=id`, `v5[4*i]=score`).  Each kept entry writes four
/// dwords at `dword_5CED9C[49*selection + 22 + 4*i]`: id, score, `score*score`
/// and tag `i+37` (selection 0) or `i+38`; the counter is
/// `dword_5CEDF0[49*selection]`.  The distance oracle's lost parameters are
/// represented by the `distance(id)` closure.
pub fn sub_429170(
    selection: i32,
    capacity: usize,
    candidate_count: usize,
    mut candidate_id: impl FnMut(usize) -> i32,
    mut distance: impl FnMut(i32) -> i32,
) -> (Vec<Sub429170Entry>, usize) {
    let mut ids = vec![0i32; capacity];
    let mut scores = vec![i32::MAX; capacity];
    if capacity > 0 {
        ids[0] = 0;
        scores[0] = SUB_429170_INITIAL_SCORE;
    }
    for i in 0..candidate_count {
        let id = candidate_id(i);
        let score = distance(id);
        if score >= SUB_429170_DISTANCE_LIMIT {
            continue;
        }
        for j in 0..capacity {
            if score < scores[j] {
                let mut k = capacity - 1;
                while k > j {
                    ids[k] = ids[k - 1];
                    scores[k] = scores[k - 1];
                    k -= 1;
                }
                ids[j] = id;
                scores[j] = score;
                break;
            }
        }
    }
    let mut entries = Vec::new();
    for i in 0..capacity {
        if ids[i] != 0 {
            let score = scores[i];
            entries.push(Sub429170Entry {
                id: ids[i],
                score,
                score_squared: score.wrapping_mul(score),
                tag: if selection != 0 {
                    i as i32 + 38
                } else {
                    i as i32 + 37
                },
            });
        }
    }
    (entries, capacity)
}

// ---------------------------------------------------------------------------
// 0x0042A260
// ---------------------------------------------------------------------------

/// `sub_42A260`: when the field at `*(a1+536)+20` is in `0..=0x31` and
/// `sub_472EA0(value)` is zero, optionally lower `a1[248]` by 10 (when
/// `dword_7C4CF0 != 0` and it is > 10), then scan racers `dword_661D58[i]`:
/// when `sub_41D960(racer248, lowered, 10)` is non-zero and byte `+504` lacks
/// bit 4, call `sub_448FC0(racer, 1)`.
pub fn sub_42a260(
    field_248: i32,
    guard_536_plus_20: i32,
    dword_7c4cf0: i32,
    racer_count: usize,
    mut racer_248: impl FnMut(usize) -> i32,
    mut racer_504: impl FnMut(usize) -> u8,
    racer_present: impl Fn(usize) -> bool,
    mut sub_472ea0: impl FnMut(i32) -> i32,
    mut sub_41d960: impl FnMut(i32, i32, i32) -> bool,
    mut sub_448fc0: impl FnMut(usize, i32),
) {
    if !(0..=0x31).contains(&guard_536_plus_20) {
        return;
    }
    if sub_472ea0(guard_536_plus_20) != 0 {
        return;
    }
    let mut lowered = field_248;
    if dword_7c4cf0 != 0 && lowered > 10 {
        lowered -= 10;
    }
    for i in 0..racer_count {
        if sub_41d960(racer_248(i), lowered, 10) && racer_present(i) && (racer_504(i) & 4) == 0 {
            sub_448fc0(i, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00431C60
// ---------------------------------------------------------------------------

pub const SUB_431C60_MAGIC: u32 = 0x4249_4746; // "BIGF", decimal 1112098630

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub431c60 {
    pub magic: u32,
    pub first: u32,
    pub second: u32,
}

/// `sub_431C60`: allocate 12 bytes (`sub_545990(0x59284F, 12, 16)`), write
/// the "BIGF" magic (`0x42494746`), zero the two pointer words, then call
/// `sub_431AB0()`.  Zero from that call frees the block and returns null;
/// otherwise both words 1 and 2 become the handle.
pub fn sub_431c60(
    mut allocate: impl FnMut() -> Option<u32>,
    mut sub_431ab0: impl FnMut() -> i32,
    mut free_545b30: impl FnMut(u32),
) -> Option<Sub431c60> {
    let block = allocate()?;
    let handle = sub_431ab0();
    if handle == 0 {
        free_545b30(block);
        return None;
    }
    let handle = handle as u32;
    Some(Sub431c60 {
        magic: SUB_431C60_MAGIC,
        first: handle,
        second: handle,
    })
}

// ---------------------------------------------------------------------------
// 0x00432F80
// ---------------------------------------------------------------------------

/// `sub_432F80`: when `dword_7C4CF8` is non-zero, try `"n" + a1` first.  The
/// formatted path is passed to `sub_438590`, and if `sub_547DE0()` on the
/// result is non-zero that handle is returned; otherwise fall back to
/// `sub_438590(a1)`.  When `dword_7C4CF8 == 0` the plain input is looked up.
pub fn sub_432f80(
    a1: &str,
    dword_7c4cf8: i32,
    mut lookup_438590: impl FnMut(&str) -> i32,
    mut probe_547de0: impl FnMut(i32) -> i32,
) -> i32 {
    if dword_7c4cf8 != 0 {
        let prefixed = format!("n{a1}");
        let handle = lookup_438590(&prefixed);
        if probe_547de0(handle) != 0 {
            return handle;
        }
    }
    lookup_438590(a1)
}

// ---------------------------------------------------------------------------
// 0x0043F790
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub43f790State {
    /// `v7[74..78]`
    pub fields_74_77: [i32; 4],
    /// `v7[78]`
    pub flag_78: i32,
    /// `*((float *)v7 + 79)`
    pub float_79: f32,
}

/// `sub_43F790`: call `sub_5070B0(a3,a2)` first (the decompiler shows this as
/// a bare call).  If flag `[78]` is zero, copy the second quartet of the
/// produced 8 dwords (`v6[4..8]`) into `[74..78]` and set the flag to 1.
/// Otherwise, in mode `dword_8290A0 == 2 && dword_8290B0 < 2` just clear the
/// flag; else recompute 4 dwords through `sub_506E50(float_79, &v6)` into
/// `[74..78]` and return `sub_5072D0(v6[0], v6[1])`.
pub fn sub_43f790(
    state: &mut Sub43f790State,
    produced: &[i32; 8],
    dword_8290a0: i32,
    dword_8290b0: i32,
    mut sub_506e50: impl FnMut(f32) -> [i32; 4],
    mut sub_5072d0: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if state.flag_78 == 0 {
        state.fields_74_77.copy_from_slice(&produced[4..8]);
        state.flag_78 = 1;
        return 0;
    }
    if dword_8290a0 == 2 && dword_8290b0 < 2 {
        state.flag_78 = 0;
        return 0;
    }
    let computed = sub_506e50(state.float_79);
    state.fields_74_77 = computed;
    sub_5072d0(computed[0], computed[1])
}

// ---------------------------------------------------------------------------
// 0x00445440
// ---------------------------------------------------------------------------

/// The ten scalars cleared by `sub_445440`: `dword_661A60..dword_661A84`.
pub const SUB_445440_SCALARS: [u32; 10] = [
    0x0066_1A60,
    0x0066_1A64,
    0x0066_1A68,
    0x0066_1A6C,
    0x0066_1A70,
    0x0066_1A74,
    0x0066_1A78,
    0x0066_1A7C,
    0x0066_1A80,
    0x0066_1A84,
];

/// The fourteen zero-fill calls (`(address, byte length)`) recovered from the
/// IDA disassembly of `sub_445440`.
pub const SUB_445440_ZERO_CALLS: [(u32, u32); 14] = [
    (0x0066_1A88, 64),
    (0x0066_1AC8, 64),
    (0x0066_1B08, 64),
    (0x0066_1B48, 64),
    (0x0066_1B88, 64),
    (0x0066_1BC8, 64),
    (0x0066_1C08, 64),
    (0x0066_1C48, 64),
    (0x0066_1C88, 64),
    (0x0066_1CC8, 64),
    (0x0066_1D08, 8),
    (0x0066_1D10, 8),
    (0x0066_1D18, 64),
    (0x0066_1D58, 64),
];

/// `sub_445440`: clear the ten racer-table count scalars and then zero the
/// fourteen arrays, ten of 64 bytes, two of 8 bytes and the final two of 64
/// bytes (`sub_547C8C(addr, size)`).
pub fn sub_445440(mut zero_547c8c: impl FnMut(u32, u32)) {
    for &scalar in &SUB_445440_SCALARS {
        zero_547c8c(scalar, 4);
    }
    for &(address, length) in &SUB_445440_ZERO_CALLS {
        zero_547c8c(address, length);
    }
}

// ---------------------------------------------------------------------------
// 0x00445560
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub445560Racer {
    pub flag_504: u8,
    pub field_1408: i32,
    pub field_1420: i32,
    pub field_1424: i32,
    pub field_1428: i32,
    pub field_1432: i32,
    pub field_1436: i32,
    pub field_1440: i32,
    pub field_1444: i32,
}

pub const SUB_445560_CALLBACK_448520: i32 = 0x0044_8520;
pub const SUB_445560_CALLBACK_44E380: i32 = 0x0044_E380;
pub const SUB_445560_CALLBACK_44E620: i32 = 0x0044_E620;

/// `sub_445560`: per-racer registration in table `dword_661A88` up to
/// `dword_7C4D44`.  Calls are emitted in this exact order and with these
/// event ids: `(6,1408)`, `(21,sub_448520)`, optional `(25,1420)` when
/// `flag_504 & 8` or `flag_504 & 4`, `(30,1428)`, `(30,1424)`,
/// `(40,1440)`, `(50,1444)`, `(30,1432)`, optional `(100,sub_44E380)` when
/// `flag_504 & 0x20`, `(100,sub_44E620)`, `(30,1436)`.
pub fn sub_445560(racers: &[Sub445560Racer], mut dispatch_519300: impl FnMut(i32, i32)) -> usize {
    for racer in racers {
        dispatch_519300(6, racer.field_1408);
        dispatch_519300(21, SUB_445560_CALLBACK_448520);
        if (racer.flag_504 & 8) != 0 || (racer.flag_504 & 4) != 0 {
            dispatch_519300(25, racer.field_1420);
        }
        dispatch_519300(30, racer.field_1428);
        dispatch_519300(30, racer.field_1424);
        dispatch_519300(40, racer.field_1440);
        dispatch_519300(50, racer.field_1444);
        dispatch_519300(30, racer.field_1432);
        if (racer.flag_504 & 0x20) != 0 {
            dispatch_519300(100, SUB_445560_CALLBACK_44E380);
        }
        dispatch_519300(100, SUB_445560_CALLBACK_44E620);
        dispatch_519300(30, racer.field_1436);
    }
    racers.len()
}

// ---------------------------------------------------------------------------
// 0x0044DC60
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub44dc60Input {
    pub byte_422: u8,
    /// raw bits of the dword at `a1 + 428` (the sign bit is masked out)
    pub bits_428: u32,
    /// `a1 + 0x14`
    pub cond_vector: [f32; 3],
    /// `a1 + 0xB0`
    pub direction: [f32; 3],
    /// `a1 + 0x58`
    pub forward: [f32; 3],
    /// `a1 + 0x34`
    pub axis0: [f32; 3],
    /// `a1 + 0x40`
    pub axis1: [f32; 3],
    /// `a1 + 0x4c`
    pub axis2: [f32; 3],
    /// float at `a1 + 0x430`
    pub field_430: f32,
    /// float at `a1 + 0x428`
    pub field_428: f32,
    pub byte_504: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub44dc60Output {
    pub ran: bool,
    pub out_440: f32,
    pub out_444: f32,
    pub out_448: f32,
    pub forward: [f32; 3],
}

/// `sub_44DC60`: when `byte_422 != 0`, `(dword_428 & 0x7fffffff) == 0` and
/// `dot(a1+0x14, a1+0xB0) > 0`, compute three dot products of
/// `forward = a1+0x58` with `a1+0x34`, `a1+0x40`, `a1+0x4c`, scale the first
/// by `dword_676110` and the third by `dword_676108`; when `byte_504 & 4` add
/// `field_430 * dword_676114` to `out_440` and subtract
/// `field_428 * dword_67610C` from `out_448`.  Finally transpose the 3x3
/// basis at `a1+0x34` (`sub_546FE0`) and write the dot products of the
/// `[out_440,out_444,out_448]` vector with its three rows into `a1+0x58..0x60`.
pub fn sub_44dc60(
    input: &Sub44dc60Input,
    dword_676110: f32,
    dword_676108: f32,
    dword_676114: f32,
    dword_67610c: f32,
) -> Sub44dc60Output {
    let mut output = Sub44dc60Output {
        ran: false,
        out_440: 0.0,
        out_444: 0.0,
        out_448: 0.0,
        forward: input.forward,
    };
    if input.byte_422 == 0 || (input.bits_428 & 0x7fff_ffff) != 0 {
        return output;
    }
    if nfs4_engine::retail_math::retail_dot3(input.cond_vector, input.direction) <= 0.0 {
        return output;
    }
    let dot = |a: [f32; 3], b: [f32; 3]| nfs4_engine::retail_math::retail_dot3(a, b) as f32;
    let mut out_440 = dot(input.forward, input.axis0) * dword_676110;
    let out_444 = dot(input.forward, input.axis1);
    let mut out_448 = dot(input.forward, input.axis2) * dword_676108;
    if (input.byte_504 & 4) != 0 {
        out_440 += input.field_430 * dword_676114;
        out_448 -= input.field_428 * dword_67610c;
    }
    let transposed = nfs4_engine::view_cache::transpose3_row_major([
        input.axis0[0],
        input.axis0[1],
        input.axis0[2],
        input.axis1[0],
        input.axis1[1],
        input.axis1[2],
        input.axis2[0],
        input.axis2[1],
        input.axis2[2],
    ]);
    let out_vector = [out_440, out_444, out_448];
    output.forward = [
        dot(out_vector, [transposed[0], transposed[1], transposed[2]]),
        dot(out_vector, [transposed[3], transposed[4], transposed[5]]),
        dot(out_vector, [transposed[6], transposed[7], transposed[8]]),
    ];
    output.out_440 = out_440;
    output.out_444 = out_444;
    output.out_448 = out_448;
    output.ran = true;
    output
}

// ---------------------------------------------------------------------------
// 0x00451D70
// ---------------------------------------------------------------------------

/// `sub_451D70`: load the three 11-entry dword tables from `"%smam.dat"`
/// opened in `"rb"` mode.  Each table is stored with stride 3 (`[3*i]`), and a
/// short read returns 0 immediately without `fclose`; a successful 33-dword
/// load closes the file and returns 1.
pub fn sub_451d70(
    base_directory: &str,
    mut fopen: impl FnMut(&str, &str) -> Option<i32>,
    mut fread_u32: impl FnMut(i32) -> Option<u32>,
    mut fclose: impl FnMut(i32),
    tables: &mut [[u32; 11]; 3],
) -> bool {
    let path = format!("{base_directory}mam.dat");
    let Some(handle) = fopen(&path, "rb") else {
        return false;
    };
    for table in tables.iter_mut() {
        for entry in table.iter_mut() {
            let Some(value) = fread_u32(handle) else {
                return false;
            };
            *entry = value;
        }
    }
    fclose(handle);
    true
}

// ---------------------------------------------------------------------------
// 0x004523D0
// ---------------------------------------------------------------------------

/// `sub_4523D0`: `a1+8` is the selected index.  If it is not -1, first read
/// the 27-dword block from `sub_451120(a1+4, 0, ...)`; then read the child
/// block at `&base[a1[8] + 13]` through `sub_451150`; zero from either read
/// returns 0.  Finally iterate `i < child[4]` and call
/// `sub_451510(*(a1 + 112*(i+1) + 7032))`; the return value is 1 once the
/// loop completes (or when `a1+8 == -1`).
pub fn sub_4523d0(
    selector: i32,
    has_selector: bool,
    mut fill_base_451120: impl FnMut(&mut [i32; 27]) -> bool,
    mut fill_child_451150: impl FnMut(&[i32; 27], i32, &mut [i32; 27]) -> bool,
    mut item_at_7032: impl FnMut(usize) -> i32,
    mut process_451510: impl FnMut(i32) -> i32,
) -> i32 {
    if !has_selector {
        return 1;
    }
    let mut base = [0i32; 27];
    if !fill_base_451120(&mut base) {
        return 0;
    }
    let mut child = [0i32; 27];
    if !fill_child_451150(&base, selector, &mut child) {
        return 0;
    }
    let count = child[4];
    for i in 0..count.max(0) as usize {
        let value = item_at_7032(i + 1);
        let _ = process_451510(value);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00452FD0 / 0x00452F80
// ---------------------------------------------------------------------------

/// `sub_452F80`: three-way comparator used by the `qsort_` in `sub_452FD0`.
/// Equal first fields return 0, ascending first fields return 1 and descending
/// first fields return -1, so the C `qsort` sorts in descending order.
pub fn sub_452f80_cmp(a: (i32, i32), b: (i32, i32)) -> i32 {
    if a.0 == b.0 {
        0
    } else if a.0 <= b.0 {
        1
    } else {
        -1
    }
}

/// Result of `sub_452FD0`: `(written_group_index, returned_one)`; when the
/// scan finds no group the output index stays `-1` and the return value is 0.
pub fn sub_452fd0(
    target: i32,
    mut fill_452da0: impl FnMut(&mut Vec<(i32, i32)>) -> bool,
) -> (i32, bool) {
    let mut out = -1;
    let mut pairs = Vec::new();
    if !fill_452da0(&mut pairs) {
        return (out, false);
    }
    pairs.sort_by(|a, b| b.0.cmp(&a.0));
    let mut group = 0i32;
    for i in 0..pairs.len() {
        if i != 0 && pairs[i].0 != pairs[i - 1].0 {
            group = i as i32;
        }
        if pairs[i].1 == target {
            out = group;
            return (out, true);
        }
    }
    (out, false)
}

// ---------------------------------------------------------------------------
// 0x00453C90
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub453c90Exception {
    /// `**a1` exception code (e.g. 0xC0000005)
    pub code: i32,
    /// `v5[5]`; non-zero selects "write" in an access violation
    pub violation_kind: i32,
    /// `v5[6]` address printed as `@0x%08X`
    pub address: u32,
    /// argument passed to `sub_453B90(*(v7+4))`
    pub context: i32,
}

pub const SUB_453C90_ACCESS_VIOLATION: i32 = 0xC000_0005u32 as i32;

/// `sub_453C90`: with `a3 != 0` return -1 when `a2 != 0`, else 0.  With
/// `a3 == 0` clear `byte_67EC20`; code `0xC0000005` formats
/// `EXCEPTION_ACCESS_VIOLATION: %s attempted @0x%08X\n` with write when the
/// violation kind is non-zero ("read" otherwise); other codes use
/// `sub_453A10(code)` followed by `" \n"`.  Then `sub_453B90(context)` runs
/// and returns whether it produced a non-zero value.
pub fn sub_453c90(
    exception: &Sub453c90Exception,
    a2: i32,
    a3: i32,
    mut describe_453a10: impl FnMut(i32) -> String,
    mut sub_453b90: impl FnMut(i32) -> bool,
) -> (i32, String) {
    if a3 != 0 {
        return (if a2 != 0 { -1 } else { 0 }, String::new());
    }
    let message = if exception.code == SUB_453C90_ACCESS_VIOLATION {
        let access = if exception.violation_kind != 0 {
            "write"
        } else {
            "read"
        };
        format!(
            "EXCEPTION_ACCESS_VIOLATION: {} attempted @0x{:08X}\n",
            access, exception.address
        )
    } else {
        format!("{} \n", describe_453a10(exception.code))
    };
    let non_zero = sub_453b90(exception.context);
    (if non_zero { 1 } else { 0 }, message)
}

// ---------------------------------------------------------------------------
// 0x00453D79
// ---------------------------------------------------------------------------

/// `sub_453D79`: the exception filter around `UnhandledExceptionFilter`.
/// `dword_825818` becomes `filter(exception_pointers) == 0`; an unknown helper
/// (`unknown_libname_4`) runs, then the dword at `a1-32` is returned.  The
/// caller supplies the exception pointers by value and the saved return dword.
pub fn sub_453d79(
    exception_pointers: [u32; 3],
    saved_return_at_minus_32: i32,
    mut unhandled_exception_filter: impl FnMut([u32; 3]) -> i32,
    mut unknown_libname_4: impl FnMut(),
) -> (bool, i32) {
    let filter_result = unhandled_exception_filter(exception_pointers);
    unknown_libname_4();
    (filter_result == 0, saved_return_at_minus_32)
}

// ---------------------------------------------------------------------------
// 0x00459DD0
// ---------------------------------------------------------------------------

/// `sub_459DD0`: `dword_6813C0 = sub_5469B0()` followed by the
/// `sub_546A20(); sub_4DF090();` main loop.  The loop never returns in the
/// original; `keep_running` lets a test stop after a fixed number of frames
/// while preserving the body order.
pub fn sub_459dd0(
    sub_5469b0: impl FnOnce() -> i32,
    mut sub_546a20: impl FnMut(),
    mut sub_4df090: impl FnMut(),
    mut keep_running: impl FnMut() -> bool,
) -> i32 {
    let stamp = sub_5469b0();
    while keep_running() {
        sub_546a20();
        sub_4df090();
    }
    stamp
}

// ---------------------------------------------------------------------------
// 0x0045D690
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub45d690Frame {
    /// `a1[2]`
    pub anchor_x: f32,
    /// `a1[4]`
    pub anchor_z: f32,
    /// `a1[13..16]` = floats at byte offset 0x34
    pub axis_x: [f32; 3],
    /// `a1[19..22]` = floats at byte offset 0x4c
    pub axis_z: [f32; 3],
    /// `a1[36]` = float at byte offset 0x90
    pub margin_x: f32,
    /// `a1[38]` = float at byte offset 0x98
    pub margin_z: f32,
}

/// `sub_45D690`: build the offset `[a2[0]-a1[2], 0, a2[2]-a1[4]]` and write
/// it to `a5`; check `|dot(a1+0x34, offset)| <= a1[36] + a4` first, then
/// `|dot(a1+0x4c, offset)| <= a1[38] + a4`.  The `eax`/`edx` dot arguments
/// were recovered from the IDA disassembly.  Returns the written vector and
/// the combined predicate.
pub fn sub_45d690(frame: &Sub45d690Frame, point: [f32; 3], extra: f32) -> ([f32; 3], bool) {
    let offset = [point[0] - frame.anchor_x, 0.0, point[2] - frame.anchor_z];
    let dot = |a: [f32; 3], b: [f32; 3]| nfs4_engine::retail_math::retail_dot3(a, b);
    if dot(frame.axis_x, offset).abs() > f64::from(frame.margin_x + extra) {
        return (offset, false);
    }
    if dot(frame.axis_z, offset).abs() > f64::from(frame.margin_z + extra) {
        return (offset, false);
    }
    (offset, true)
}

// ---------------------------------------------------------------------------
// 0x00460800
// ---------------------------------------------------------------------------

/// `sub_460800`: resolution check.  With `dword_729284 != 0`, the rectangle
/// globals `[6817F0,6817F4,6817F8,6817FC]` give `v1=F0`, `v2=F4`, `v3=F8-F0`
/// and `v4=FC-F4`; `sub_4ECA00(eax=v1, edx=v2, ecx=v4, ebx=v3)` is the
/// four-term containment predicate (the swap of ecx/ebx is from the IDA
/// disassembly).  When it is zero the check is skipped; otherwise
/// `sub_480190()` must be zero to set `dword_6817EC=1`; any failure writes 0.
/// The `dword_729284 == 0` branch calls the same predicate with `eax =
/// dword_681720 + 0x10A`, `edx=261`, `ecx=183`, `ebx=373` and returns 1 only
/// when the predicate holds and `sub_480190()` is zero.
pub fn sub_460800(
    dword_729284: i32,
    rect_6817f0: [i32; 4],
    dword_681720: i32,
    bounds_d30_d34: [i32; 2],
    sub_480190_byte: u8,
) -> i32 {
    let (a1, a2, a3, a4) = if dword_729284 != 0 {
        (
            rect_6817f0[0],
            rect_6817f0[1],
            rect_6817f0[3].wrapping_sub(rect_6817f0[1]),
            rect_6817f0[2].wrapping_sub(rect_6817f0[0]),
        )
    } else {
        (dword_681720.wrapping_add(0x10A), 261, 183, 373)
    };
    if !sub_4eca00(
        bounds_d30_d34[1] as u32,
        bounds_d30_d34[0] as u32,
        a1 as u32,
        a2 as u32,
        a3 as u32,
        a4 as u32,
    ) {
        return 0;
    }
    if sub_480190(sub_480190_byte) != 0 {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004608C0
// ---------------------------------------------------------------------------

/// `sub_4608C0`: first field `*a1 == 40` immediately allows the item.  Else
/// the name at `*(a1+0x18)` is token-matched by `sub_47ED80` against
/// `"bChat"`, `"bWhisper"` and `"bAddRemoveBuddy"`; any match allows it.
/// When none matches, `dword_82651C == 2` is required; then if
/// `sub_515880() != 0` call `sub_515890()`; otherwise return 0.
pub fn sub_4608c0(
    first_field: i32,
    name: &str,
    dword_82651c: i32,
    sub_515880_nonzero: bool,
    mut sub_515890: impl FnMut(),
) -> i32 {
    if first_field == 40 {
        return 1;
    }
    if retail_screen_name_matches(name, "bChat")
        || retail_screen_name_matches(name, "bWhisper")
        || retail_screen_name_matches(name, "bAddRemoveBuddy")
    {
        return 1;
    }
    if dword_82651c != 2 {
        return 0;
    }
    if !sub_515880_nonzero {
        return 0;
    }
    sub_515890();
    1
}

// ---------------------------------------------------------------------------
// 0x00462EB0
// ---------------------------------------------------------------------------

/// Text ids read from the `mov eax, imm` immediates of `sub_462EB0`.
pub const SUB_462EB0_TEXT_IDS: [u32; 4] = [0x17D, 0x17C, 0x2FB, 0x2FC];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub462eb0State {
    pub dword_681de0: i32,
    pub dword_681de4: i32,
    pub dword_681de8: i32,
    pub dword_681dec: i32,
}

/// `sub_462EB0`: resolve text widgets `0x17D`, `0x17C`, `0x2FB`, `0x2FC` into
/// `dword_681DE0..681DEC` and schedule `sub_481A00` with callback
/// `sub_462DA0`; returns 0.
pub fn sub_462eb0(
    state: &mut Sub462eb0State,
    mut text_530080: impl FnMut(u32) -> i32,
    mut schedule_481a00: impl FnMut(Sub481a00Call),
) -> i32 {
    state.dword_681de0 = text_530080(SUB_462EB0_TEXT_IDS[0]);
    state.dword_681de4 = text_530080(SUB_462EB0_TEXT_IDS[1]);
    state.dword_681de8 = text_530080(SUB_462EB0_TEXT_IDS[2]);
    state.dword_681dec = text_530080(SUB_462EB0_TEXT_IDS[3]);
    schedule_481a00(Sub481a00Call {
        words: [2, 0x0068_1DE0, 0x0068_1DE8, 2, 0, 0, 0, SUB_462DA0],
    });
    0
}

// ---------------------------------------------------------------------------
// 0x00464B30
// ---------------------------------------------------------------------------

/// `sub_464B30`: resolve text id `0xF7` (stored in `dword_68230C`) and call
/// `sub_450FC0(1, &dword_7C4B80, &count, nullptr)` (the IDA disassembly gives
/// the four registers `eax=1, edx=&7C4B80, ecx=&count, ebx=0`).  A non-positive
/// count calls `sub_481E40(0)` and returns 0; otherwise `dword_682310=0` and
/// the function returns 5.
pub fn sub_464b30(
    mut text_530080: impl FnMut(u32) -> i32,
    mut enumerate_450fc0: impl FnMut([i32; 4]) -> i32,
    mut sub_481e40: impl FnMut(i32),
) -> (i32, i32, i32) {
    let handle = text_530080(0xF7);
    let count = enumerate_450fc0([1, 0x007C_4B80, 0, 0]);
    if count <= 0 {
        sub_481e40(0);
        return (handle, 0, 0);
    }
    (handle, 0, 5)
}

// ---------------------------------------------------------------------------
// 0x00464BF0
// ---------------------------------------------------------------------------

/// `sub_464BF0`: zero the 0x150-byte global `dword_682368`, fill the 27-dword
/// block via `sub_451120(a1+4, 0, ...)`, then call
/// `sub_451150(&block[a2+13], 0, dword_682368)` and return that global.
/// The `+13` dword base offset and the 336-byte zero size are from the IDA
/// disassembly (`memset(..., 0, 0x150)`, `lea eax,[ebp-0x40]; shl edx,2`).
pub fn sub_464bf0(
    a1: i32,
    a2: i32,
    out: &mut [u8; 336],
    mut fill_451120: impl FnMut(i32) -> [i32; 27],
    mut copy_451150: impl FnMut(&[i32], &mut [u8; 336]),
) {
    out.fill(0);
    let block = fill_451120(a1 + 4);
    let start = (a2 + 13).max(0) as usize;
    copy_451150(&block[start.min(block.len())..], out);
}

// ---------------------------------------------------------------------------
// 0x00466D50
// ---------------------------------------------------------------------------

pub const SUB_466D50_FORMAT: &str = " -PID=%u -PKG=\"%s\" -ONEXIT=\"%snfshs.exe /PatchRestart\"";

/// `sub_466D50`: copy `sub_4FC9D0()` into a 256-byte buffer and clear its last
/// character (`v8[strlen(v8)-1]=0`), call `dword_826084(&unk_686068, 256)`,
/// then `pid = sub_54DA40(stripped_path, sub_4FC9D0())` and format into
/// `unk_686168` with ` -PID=%u -PKG="%s" -ONEXIT="%snfshs.exe /PatchRestart"`.
/// The two `%s` arguments are not present in the decompiled body (the format
/// string is longer than the recovered argument list); the caller supplies
/// the package and on-exit prefix, so only the prefix/PID portion and the
/// truncation/call order are verified here.
pub fn sub_466d50(
    base_directory: &str,
    mut register_826084: impl FnMut(&str, usize),
    mut pid_54da40: impl FnMut(&str, &str) -> u32,
    package: &str,
    on_exit_prefix: &str,
) -> String {
    let mut buffer = base_directory.as_bytes().to_vec();
    buffer.resize(256, 0);
    if !buffer.is_empty() {
        buffer[base_directory.len().min(255).saturating_sub(1)] = 0;
    }
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(256);
    let stripped = String::from_utf8_lossy(&buffer[..end]).into_owned();
    register_826084(&stripped, 256);
    let pid = pid_54da40(&stripped, base_directory);
    format!(" -PID={pid} -PKG=\"{package}\" -ONEXIT=\"{on_exit_prefix}nfshs.exe /PatchRestart\"")
}

// ---------------------------------------------------------------------------
// 0x00466FA0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub466fa0 {
    pub word_2a: u16,
    pub word_2c: u16,
    pub word_6c: u16,
    pub word_6e: u16,
    pub word_70: u16,
    pub word_7a: u16,
    pub word_7c: u16,
}

/// `sub_466FA0`: the IDA disassembly shows the three literal lookup names
/// `"bk02"`, `"bk01"`, `"bk03"` and the returned record: `bk02` gives word
/// `[54]` (`+0x6C`) and its record words `+4`/`+6` go to `[21]` (`+0x2A`)
/// and `[22]` (`+0x2C`); `bk01` gives `[55]` (`+0x6E`), `bk03` gives `[56]`
/// (`+0x70`); then `[61]=11` (`+0x7A`) and `[62]=0` (`+0x7C`).
pub fn sub_466fa0(mut lookup_5346e0: impl FnMut(&str) -> (u16, u16, u16)) -> Sub466fa0 {
    let (v54, w4, w6) = lookup_5346e0("bk02");
    let (v55, _, _) = lookup_5346e0("bk01");
    let (v56, _, _) = lookup_5346e0("bk03");
    Sub466fa0 {
        word_2a: w4,
        word_2c: w6,
        word_6c: v54,
        word_6e: v55,
        word_70: v56,
        word_7a: 11,
        word_7c: 0,
    }
}

// ---------------------------------------------------------------------------
// 0x004709A0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4709a0Result {
    /// `*(int *)(v3 + 0x58)`; `wrote_field_58` records whether text touched it
    pub field_58: i32,
    pub wrote_field_58: bool,
    pub dword_689df0: i32,
    pub dword_689df4: i32,
    pub returned: i32,
}

/// `sub_4709A0`: lookup `"audiotestText"` first.  Mode 0 sets text `0x114`,
/// mode 1 sets `0x26D`, mode 2 sets `0x116` on the found item's field `+88`
/// (`+0x58`), then calls `sub_42E1F0(dword_5CF098, 8, 127, 64)` and stores
/// `dword_689DF0=result`, `dword_689DF4=0`.  Any other mode returns the mode
/// without side effects.  The text ids and fixed call arguments are from the
/// IDA disassembly (`0x114`, `0x26D`, `0x116`; `8`, `127`, `64`).
pub fn sub_4709a0(
    screen_found: bool,
    mode_7c3d0c: i32,
    audio_target_5cf098: i32,
    mut text_530080: impl FnMut(u32) -> i32,
    mut audio_42e1f0: impl FnMut(i32, i32, i32, i32) -> i32,
) -> Sub4709a0Result {
    let mut result = Sub4709a0Result {
        returned: mode_7c3d0c,
        ..Sub4709a0Result::default()
    };
    let text_id = match mode_7c3d0c {
        0 => 0x114,
        1 => 0x26D,
        2 => 0x116,
        other => {
            result.returned = other;
            return result;
        }
    };
    if screen_found {
        result.field_58 = text_530080(text_id);
        result.wrote_field_58 = true;
    }
    let audio = audio_42e1f0(audio_target_5cf098, 8, 127, 64);
    result.dword_689df0 = audio;
    result.dword_689df4 = 0;
    result.returned = audio;
    result
}

// ---------------------------------------------------------------------------
// 0x00471950 / 0x00471A10
// ---------------------------------------------------------------------------

/// `sub_471950`: for `n = 0, 1, 2, ...` format `P%03d`, append it to `base`
/// (the copy of the incoming path) and call `sub_4718A0(path, ~(len(path)+1))`.
/// The first zero return ends the loop and is returned.  The second argument is
/// the bitwise complement of `strlen(path)+1` (`~v9` in the decompiled body).
pub fn sub_471950(base: &str, mut exists_4718a0: impl FnMut(&str, u32) -> i32) -> i32 {
    let mut index = 0u32;
    loop {
        let suffix = format!("P{index:03}");
        let path = format!("{base}{suffix}");
        let probe = !(path.len() as u32).wrapping_add(1);
        let result = exists_4718a0(&path, probe);
        if result == 0 {
            return result;
        }
        index = index.wrapping_add(1);
    }
}

/// `sub_471A10`: path `sub_4FC9D0() + "Cars"` and tail call `sub_471950`.
pub fn sub_471a10(
    base_directory: &str,
    out_arg: i32,
    mut exists_471950: impl FnMut(&str, i32) -> i32,
) -> i32 {
    let path = format!("{base_directory}Cars");
    exists_471950(&path, out_arg)
}

// ---------------------------------------------------------------------------
// 0x00471C90
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub471c90Find {
    pub file_name: String,
    pub is_directory: bool,
}

/// `sub_471C90`: copy the directory path, append `"*.*"`, and enumerate with
/// `FindFirstFileA`/`FindNextFileA`.  A non-directory entry returns its
/// `cFileName`; when enumeration is exhausted, or the first call fails, the
/// handle is closed (when present), `dword_68A4B0` is cleared and null is
/// returned.  The appended literal `"*.*"` is from the IDA disassembly.
pub fn sub_471c90(
    input_directory: &str,
    mut find_first: impl FnMut(&str) -> Option<(i32, Sub471c90Find)>,
    mut find_next: impl FnMut(i32) -> Option<Sub471c90Find>,
    mut find_close: impl FnMut(i32),
) -> Option<String> {
    let pattern = format!("{input_directory}*.*");
    let Some((handle, mut entry)) = find_first(&pattern) else {
        return None;
    };
    loop {
        if !entry.is_directory {
            return Some(entry.file_name);
        }
        match find_next(handle) {
            Some(next) => entry = next,
            None => {
                find_close(handle);
                return None;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00475800
// ---------------------------------------------------------------------------

/// `sub_475800`: copy `sub_4FC9D0()` into the global buffer and append
/// `"data\\plac.viv"` (the IDA disassembly string is lowercase).
pub fn sub_475800(base_directory: &str) -> String {
    format!("{base_directory}data\\plac.viv")
}

// ---------------------------------------------------------------------------
// 0x00479B20
// ---------------------------------------------------------------------------

/// `sub_479B20`: repeat the scan until no entry reports `field[28] != 0`.
/// Each pass starts with the flag 0; `sub_46DDA0(flag, &record)` is called
/// for indices `0..dword_7C471C` and a non-zero result with `record[28] != 0`
/// sets the flag to 1 (the IDA disassembly confirms the flag, not the index,
/// is passed as the first argument).  `sub_54A790()` runs at the end of each
/// pass and its final return value is returned.
pub fn sub_479b20(
    count_7c471c: usize,
    mut probe_46dda0: impl FnMut(i32, usize) -> Option<i32>,
    mut tick_54a790: impl FnMut() -> i32,
) -> i32 {
    loop {
        let mut flag = 0i32;
        for i in 0..count_7c471c {
            if let Some(field_28) = probe_46dda0(flag, i) {
                if field_28 != 0 {
                    flag = 1;
                }
            }
        }
        let result = tick_54a790();
        if flag == 0 {
            return result;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0047D370
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub47d370Flags {
    pub main_location_button: u8,
    pub main_location_cascade: u8,
    pub main_opponent_button: u8,
    pub main_opponent_cascade: u8,
    pub assists_button: u8,
    pub assists: u8,
}

/// `sub_47D370`: four main-menu button/cascade byte flags plus the assists
/// pair.  `index` picks `dword_5B3898[index]` (mode stored in `dword_7C4BF4`)
/// and `dword_5B38B8[index]` (stored in `dword_7C4C9C`).  The main-location
/// and main-opponent pairs clear bit 0, clear/modify by the mode in {1,2}:
/// buttons get bit 0 when `word_82650C == 0` or mode in {1,2}; cascades clear
/// with `&= 0x7E`, get `|= 0x81` in mode 1 or 2 and `|= 1` when `word == 0`.
/// The assists lookup is delegated to `assists_lookup`, which sees the two
/// names `"ASSISTS_BUTTON"` and `"ASSISTS"` (from the IDA string table).
pub fn sub_47d370(
    index: usize,
    modes_5b3898: &[i32],
    levels_5b38b8: &[i32],
    word_82650c: u16,
    mut flags: Sub47d370Flags,
    mut assists_lookup: impl FnMut(&str) -> u8,
) -> (i32, Sub47d370Flags) {
    let mode = modes_5b3898.get(index).copied().unwrap_or(0);
    let _level = levels_5b38b8.get(index).copied().unwrap_or(0);
    flags.main_location_button &= !1;
    if word_82650c == 0 || mode == 1 || mode == 2 {
        flags.main_location_button |= 1;
    }
    flags.main_location_cascade &= 0x7E;
    if mode == 1 || mode == 2 {
        flags.main_location_cascade |= 0x81;
    }
    if word_82650c == 0 {
        flags.main_location_cascade |= 1;
    }
    flags.main_opponent_button &= !1;
    if word_82650c == 0 || mode == 1 || mode == 2 {
        flags.main_opponent_button |= 1;
    }
    flags.main_opponent_cascade &= 0x7E;
    if mode == 1 || mode == 2 {
        flags.main_opponent_cascade |= 0x81;
    }
    if word_82650c == 0 {
        flags.main_opponent_cascade |= 1;
    }
    flags.assists_button = assists_lookup("ASSISTS_BUTTON");
    flags.assists = assists_lookup("ASSISTS");
    (0, flags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    // ---- 0x00402FB0 ------------------------------------------------------

    fn state_402fb0() -> Sub402fb0State {
        Sub402fb0State {
            has_364: true,
            has_365: true,
            rec_float_2084: 1.0,
            rec_float_2080: -1.0,
            state_dword_525: 0,
            state_float_2080: 1.0,
            other_first_dword: 0,
            flags_1449: 0,
        }
    }

    #[test]
    fn sub_402fb0_matches_the_sign_branch_and_score_branches() {
        let threshold = f64::from_bits(SUB_402FB0_DBL_5910BF_BITS);
        assert_eq!(threshold.to_bits(), 0x402f_4ac7_10cb_295f);
        assert!((threshold - 15.64605).abs() < 1e-9);

        // |dword_5CB41C| = 4 < 5 and low float threshold -> flag 4 set.
        // Sign mismatch (-1 vs +1) adds 70 to dword_5CCEC8[index].
        let mut state = state_402fb0();
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: -4,
            dword_5cb420: 1,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(state.flags_1449, 4);
        assert_eq!(globals.dword_5ccec8, [0, 70, 0]);
        assert_eq!(globals.dword_5ccf1c, [0, 0, 0]);

        // dword_5CB424 != 0: add 10 at index without touching the flag.
        let mut state = state_402fb0();
        state.rec_float_2084 = 20.0;
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 9,
            dword_5cb424: 1,
            dword_5cb420: 2,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(state.flags_1449, 0);
        assert_eq!(globals.dword_5ccf1c, [0, 0, 10]);

        // Same sign, |dword| > 6 -> +10 at the selected index.
        let mut state = state_402fb0();
        state.rec_float_2084 = 20.0;
        state.rec_float_2080 = 1.0;
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 7,
            dword_5cb420: 2,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(globals.dword_5ccf1c, [0, 0, 10]);

        // Low-index fallback with *result[365] == 2 also takes the +10 path.
        let mut state = state_402fb0();
        state.rec_float_2084 = 20.0;
        state.rec_float_2080 = 1.0;
        state.other_first_dword = 2;
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 3,
            dword_5cb420: 1,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(globals.dword_5ccf1c, [0, 10, 0]);

        // index 0 -> ccf20 += 30, ccf1c[0] += 10
        let mut state = state_402fb0();
        state.rec_float_2084 = 20.0;
        state.rec_float_2080 = 1.0;
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 3,
            dword_5cb420: 0,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(globals.dword_5ccf1c, [10, 0, 0]);
        assert_eq!((globals.dword_5ccf20, globals.dword_5ccf24), (30, 0));

        // index 1 -> ccf20 += 10, ccf24 += 30, ccf1c[0] += 30
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 3,
            dword_5cb420: 1,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(globals.dword_5ccf1c, [30, 0, 0]);
        assert_eq!((globals.dword_5ccf20, globals.dword_5ccf24), (10, 30));

        // index 2 -> ccf24 += 10, ccf20 += 30
        let mut globals = Sub402fb0Globals {
            dword_5cb41c: 3,
            dword_5cb420: 2,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!((globals.dword_5ccf20, globals.dword_5ccf24), (30, 10));

        // dword_5CB41C == 0 and sub_41DE40() == 0 -> only flag 4.
        let mut state = state_402fb0();
        state.flags_1449 = 0x80;
        let mut globals = Sub402fb0Globals::default();
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(state.flags_1449, 0x84);

        // Missing either pointer short-circuits every branch.
        let mut state = state_402fb0();
        state.has_364 = false;
        let mut globals = Sub402fb0Globals {
            dword_5cb424: 1,
            ..Sub402fb0Globals::default()
        };
        sub_402fb0(&mut state, &mut globals, threshold, || false);
        assert_eq!(globals.dword_5ccf1c, [0, 0, 0]);
    }

    // ---- 0x004067A0 ------------------------------------------------------

    fn input_4067a0() -> Sub4067a0Input {
        Sub4067a0Input {
            has_664: true,
            entry_present: true,
            entry_first_dword: 1,
            rec: Some(Sub4067a0Rec {
                flag_504: 0,
                field_684: 0,
                field_248: 5,
                link_flag_60: true,
            }),
            v9_id: 0x1234,
            axis_blocked: false,
            dword_7c4cf8: 0,
            dword_7c4cfc: 0,
            byte_496: 0xFE,
        }
    }

    #[test]
    fn sub_4067a0_accepts_distance_at_least_50_and_writes_the_pair() {
        let input = input_4067a0();
        let seen = RefCell::new(Vec::new());
        let out = sub_4067a0(&input, |value| {
            seen.borrow_mut().push(value);
            -60
        });
        assert_eq!(*seen.borrow(), vec![5]);
        assert_eq!(out.byte_496, 0xFE);
        assert_eq!(out.word_2, 5);
        assert_eq!(out.word_4, 10);
        assert_eq!(out.returned, 1);
        assert_eq!(out.dword_668, 0);
        // distance == 50 is also accepted.
        let out = sub_4067a0(&input, |_| 50);
        assert_eq!((out.word_2, out.word_4, out.returned), (5, 10, 1));
        // distance == 49 falls into the non-accepted branch.
        let out = sub_4067a0(&input, |_| 49);
        assert_eq!(out.returned, 0);
        assert_eq!(out.dword_668, 0x1234);
        assert_eq!(out.byte_496, 0xFE);
    }

    #[test]
    fn sub_4067a0_rejects_the_decompiled_conditions() {
        let mut input = input_4067a0();
        input.rec.as_mut().unwrap().flag_504 = 1;
        input.rec.as_mut().unwrap().field_684 = 3;
        let out = sub_4067a0(&input, |_| 99);
        assert_eq!(
            out,
            Sub4067a0Output {
                dword_668: 0,
                byte_496: 0xFE,
                ..Default::default()
            }
        );
        input.rec.as_mut().unwrap().field_684 = 4;
        let out = sub_4067a0(&input, |_| 99);
        assert_eq!(out.returned, 0);
        input.rec.as_mut().unwrap().field_684 = 5;
        let out = sub_4067a0(&input, |_| 99);
        assert_eq!(out.returned, 1);

        let mut input = input_4067a0();
        input.axis_blocked = true;
        assert_eq!(sub_4067a0(&input, |_| 99).returned, 0);
        let mut input = input_4067a0();
        input.dword_7c4cf8 = 3;
        assert_eq!(sub_4067a0(&input, |_| 20).byte_496, 0xFF);
        let mut input = input_4067a0();
        input.dword_7c4cfc = -1;
        assert_eq!(sub_4067a0(&input, |_| 20).byte_496, 0xFF);
        let mut input = input_4067a0();
        input.has_664 = false;
        assert_eq!(sub_4067a0(&input, |_| 99).returned, 0);
        let mut input = input_4067a0();
        input.rec = None;
        assert_eq!(sub_4067a0(&input, |_| 99).returned, 0);
        let mut input = input_4067a0();
        input.rec.as_mut().unwrap().link_flag_60 = false;
        let out = sub_4067a0(&input, |_| 99);
        assert_eq!((out.word_2, out.word_4, out.returned), (0, 0, 0));
    }

    // ---- 0x0040B340 ------------------------------------------------------

    #[derive(Default)]
    struct CarTable {
        calls: Vec<i32>,
    }

    fn run_40b340(
        racer_id: i32,
        ids: &[i32],
        direction_flag: i32,
        player_order: i32,
        progress_value: i32,
    ) -> (i32, [f32; 3], usize) {
        let mut calls = 0usize;
        let result = sub_40b340(
            racer_id,
            100,
            ids.len(),
            ids,
            direction_flag,
            player_order,
            || {
                calls += 1;
                progress_value
            },
            |_| 2.5,
            |_| 1.5,
            |_| 3,
            |_| 4,
        );
        (result.0, result.1, calls)
    }

    #[test]
    fn sub_40b340_forward_and_reverse_lane_wraps() {
        let ids = [3, 7, 11, 15, 19, 23, 27, 31];
        let (index, out, calls) = run_40b340(11, &ids, 0, 0, 0);
        assert_eq!(calls, 1);
        // i=2 -> lane=4, 0-4 wraps to 96; even != false -> negative branch.
        assert_eq!(index, 96);
        assert_eq!(out, [-3.75f32, 0.5, 0.0]);
        assert_eq!(out[0].to_bits(), 0xc070_0000);
        assert_eq!(out[1].to_bits(), 0x3f00_0000);
        assert_eq!(out[2].to_bits(), 0);

        let (index, out, _) = run_40b340(11, &ids, 0, 1, 0);
        assert_eq!(index, 96);
        assert_eq!(out[0], 3.0);
        assert_eq!(out[0].to_bits(), 0x4040_0000);

        // direction_flag != 0: 2*(3/2)+2 = 4, -3+4 = 1 without wrapping.
        let (index, out, _) = run_40b340(11, &ids, 1, 0, -3);
        assert_eq!(index, 1);
        assert_eq!(out[0], -3.75);

        // i=3, lap=100: progress 0-4 -> 96 (also wraps).
        let (index, _, _) = run_40b340(15, &ids, 0, 0, 0);
        assert_eq!(index, 96);
        // No id match still returns the fixed tail.
        let (index, out, calls) = run_40b340(999, &ids, 0, 0, 0);
        assert_eq!(calls, 0);
        assert_eq!(index, 0);
        assert_eq!((out[0], out[1], out[2]), (0.0, 0.5, 0.0));
    }

    // ---- 0x0040B800 ------------------------------------------------------

    #[test]
    fn sub_40b800_walks_the_queue_and_handles_node_kind_8() {
        let mut roots = [0i32; 4];
        let mut times = [0i32; 4];
        let mut kind = 3;
        let mut next_calls = Vec::new();
        let mut next_step = 0;
        let mut next = |value: i32| {
            next_calls.push(value);
            next_step += 1;
            if next_step == 1 {
                // The first walk returns a1 again, so the do/while repeats.
                0x100
            } else {
                0x200
            }
        };
        let result = sub_40b800(
            0x100, 2, true, false, 0, 559, &mut roots, &mut times, &mut kind, 0xABC, &mut next,
        );
        assert_eq!(result, 0);
        assert_eq!(next_calls, vec![0x100, 0x100]);
        assert_eq!(roots[2], 0x200);
        assert_eq!(times[2], 559 + 640);
        assert_eq!(kind, 3);

        // Node kind 8 is rewritten to 2 and its +16 value returned.
        let mut kind = 8;
        let result = sub_40b800(
            0x100,
            1,
            false,
            false,
            0,
            559,
            &mut roots,
            &mut times,
            &mut kind,
            0xABC,
            &mut |_| 0,
        );
        assert_eq!(result, 0xABC);
        assert_eq!(kind, 2);
        assert_eq!(roots[1], 0x100);

        // byte_1133 pops a1 and clears the timestamp.
        let mut kind = 3;
        let result = sub_40b800(
            0x100,
            1,
            false,
            true,
            0,
            559,
            &mut roots,
            &mut times,
            &mut kind,
            0,
            &mut |_| 0x333,
        );
        assert_eq!(result, 0x333);
        assert_eq!(roots[1], 0x333);
        assert_eq!(times[1], 0);

        // Non-zero dword_7C4BEC only inserts, no walk/pop.
        let mut roots = [0i32; 4];
        let mut times = [0i32; 4];
        let mut kind = 8;
        let result = sub_40b800(
            0x100,
            3,
            true,
            true,
            2,
            559,
            &mut roots,
            &mut times,
            &mut kind,
            0xABC,
            &mut |_| panic!("must not walk"),
        );
        assert_eq!(result, 0);
        assert_eq!(roots[3], 0x100);
        assert_eq!(times[3], 0);
        assert_eq!(kind, 8);
    }

    // ---- 0x00409170 ------------------------------------------------------

    #[test]
    fn sub_409170_uses_roll_mod_6_and_two_candidate_classes() {
        // last+960 == now fails the strict `<` gate.
        let mut rolls = 0;
        let result = sub_409170(
            100,
            1060,
            3,
            2,
            || {
                rolls += 1;
                0
            },
            |_| None,
            |_| 0,
            |_| None,
        );
        assert_eq!(result, 0);
        assert_eq!(rolls, 0);

        // roll 0 -> visible-agent class; first ready agent's field 16 is 42.
        let mut roll_iter = [0u32, 3].into_iter();
        let mut triggers = Vec::new();
        let result = sub_409170(
            100,
            1061,
            3,
            3,
            || roll_iter.next().unwrap(),
            |i| if i == 1 { Some(42) } else { None },
            |value| {
                triggers.push(value);
                99
            },
            |_| None,
        );
        assert_eq!(result, 99);
        assert_eq!(triggers, vec![42]);

        // A zero trigger result falls through to candidate class, where
        // roll (0) % 2 chooses 77 and returns 1.
        let mut roll_iter = [0u32, 3].into_iter();
        let mut triggers = Vec::new();
        let result = sub_409170(
            100,
            1061,
            3,
            3,
            || roll_iter.next().unwrap(),
            |i| if i == 0 { Some(41) } else { None },
            |value| {
                triggers.push(value);
                0
            },
            |i| match i {
                0 => Some(77),
                2 => Some(88),
                _ => None,
            },
        );
        assert_eq!(result, 1);
        assert_eq!(triggers, vec![41, 88]);

        // First roll 4 skips the visible-agent class entirely; roll2 % 2 = 1.
        let mut roll_iter = [4u32, 3].into_iter();
        let mut triggers = Vec::new();
        let result = sub_409170(
            100,
            1061,
            3,
            3,
            || roll_iter.next().unwrap(),
            |_| panic!("must skip visible agents"),
            |value| {
                triggers.push(value);
                1
            },
            |i| match i {
                0 => Some(77),
                2 => Some(88),
                _ => None,
            },
        );
        assert_eq!(result, 1);
        assert_eq!(triggers, vec![88]);
    }

    // ---- 0x00413420 ------------------------------------------------------

    #[test]
    fn sub_413420_builds_the_eight_word_banter_call() {
        let mut errors = Vec::new();
        let mut played = Vec::new();
        let result = sub_413420(
            0x55,
            true,
            Some((1000, 50)),
            200,
            7,
            123,
            |a, b| errors.push((a, b)),
            |args| {
                played.push(args);
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(played, vec![[1023, 127, 64, 0, 7, 0, 6, 0]]);
        assert!(errors.is_empty());

        for (kind, expected) in [(97, 1200), (98, 1000), (99, 1000)] {
            let mut seen = None;
            let _ = sub_413420(
                0x55,
                true,
                Some((1000, kind)),
                200,
                3,
                0,
                |_, _| {},
                |args| {
                    seen = Some(args[0]);
                    0
                },
            );
            assert_eq!(seen, Some(expected));
        }

        // v6 < 0 emits both the 15/991 diagnostic pair and still plays.
        let mut errors = Vec::new();
        let mut played = 0;
        let _ = sub_413420(
            0x55,
            true,
            Some((10, 99)),
            0,
            -1,
            0,
            |a, b| errors.push((a, b)),
            |_| {
                played += 1;
                0
            },
        );
        assert_eq!(errors, vec![(15, 991)]);
        assert_eq!(played, 1);

        let called = std::cell::Cell::new(false);
        let result = sub_413420(
            0x55,
            false,
            Some((10, 99)),
            0,
            0,
            0,
            |_, _| called.set(true),
            |_| {
                called.set(true);
                0
            },
        );
        assert_eq!(result, 0x55);
        assert!(!called.get());
        // base -1 is also skipped.
        let result = sub_413420(
            0x66,
            true,
            Some((-1, 99)),
            0,
            0,
            0,
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0x66);
    }

    // ---- 0x0041A5C0 ------------------------------------------------------

    #[test]
    fn sub_41a5c0_uses_the_decompiled_rank_and_slot_window() {
        let mut lanes = [100i32, 200, 300, 400];
        let mut rank = |_| 3;
        let mut slot = || 2;
        let result = sub_41a5c0(0, 5, 1, 0, 2, |i| i == 1, &mut rank, &mut slot, &mut lanes);
        assert_eq!(result, 2);
        // Only j=2 satisfies j + 1 - 1 == 2.
        assert_eq!(lanes, [100, 200, 281, 400]);

        // Negative rank delta times -1 becomes +3 in the window.
        let lanes_backup = lanes;
        let mut lanes = [100i32, 200, 300, 400];
        let _ = sub_41a5c0(2, 5, 0, 0, 1, |_| true, |_| -3, || 0, &mut lanes);
        assert_eq!(lanes, [100, 181, 300, 400]);
        assert_eq!(lanes_backup, [100, 200, 281, 400]);

        // weight 14 is out of 1..=13, zero is also out.
        let mut lanes = [100i32; 4];
        let _ = sub_41a5c0(0, 0, 1, 0, 1, |_| true, |_| 14, || 2, &mut lanes);
        assert_eq!(lanes, [100; 4]);
        let _ = sub_41a5c0(0, 0, 1, 0, 1, |_| true, |_| 0, || 2, &mut lanes);
        assert_eq!(lanes, [100; 4]);
        // inactive entries never call the rank/slot helpers.
        let _ = sub_41a5c0(
            0,
            0,
            1,
            0,
            2,
            |_| false,
            |_| panic!(),
            || panic!(),
            &mut lanes,
        );
    }

    // ---- 0x0041C360 ------------------------------------------------------

    #[test]
    fn sub_41c360_layout_and_reallocation_formulas_match() {
        // count=4 -> half=2, need=5*4+2=22.  Existing block is large enough.
        let mut failed = 0;
        let mut registered = Vec::new();
        let mut released = Vec::new();
        let mut slots = Vec::new();
        let mut steps = Vec::new();
        let layout = sub_41c360(
            4,
            1.25,
            0x1000,
            || 22,
            || panic!("must not allocate"),
            |v| registered.push(v),
            |v| released.push(v),
            |i, key| {
                assert_eq!(key, 0);
                slots.push(i);
            },
            |v| steps.push(v.to_bits()),
            || failed += 1,
        );
        assert_eq!(layout.base, 0x1000);
        assert_eq!(layout.half_offset, 0x1002);
        assert_eq!(layout.data_offset, 0x1006);
        assert!(layout.fill_bits.is_empty());
        assert!(registered.is_empty() && released.is_empty() && slots.is_empty());
        assert_eq!(failed, 0);

        // Heap below need -> allocate a new block, register it, release old,
        // and fill count floats with a2 truncated to f32 (0x3fa00000).
        let mut heap_read = 0;
        let mut failed = 0;
        let layout = sub_41c360(
            4,
            1.25,
            0x1000,
            || {
                heap_read += 1;
                if heap_read == 1 {
                    10
                } else {
                    22
                }
            },
            || 0x2000,
            |v| registered.push(v),
            |v| released.push(v),
            |i, key| {
                assert_eq!(key, 0);
                slots.push(i);
            },
            |v| steps.push(v.to_bits()),
            || failed += 1,
        );
        assert_eq!(layout.base, 0x2000);
        assert_eq!(layout.half_offset, 0x2002);
        assert_eq!(layout.data_offset, 0x2006);
        assert_eq!(layout.fill_bits, vec![0x3fa0_0000; 4]);
        assert_eq!(registered, vec![0x2000]);
        assert_eq!(released, vec![0x1000]);
        assert_eq!(slots, vec![0, 1, 2, 3]);
        assert_eq!(steps, vec![2.0f64.to_bits(); 4]);
        assert_eq!(failed, 0);

        // No existing block: no fill even when heap mismatches; invalid fires.
        let mut failed = 0;
        let layout = sub_41c360(
            1,
            1.0,
            0,
            || 0,
            || 0x3000,
            |_| {},
            |_| {},
            |_, _| panic!(),
            |_| panic!(),
            || failed += 1,
        );
        assert_eq!(layout, Sub41c360Layout::default());
        assert_eq!(failed, 1);
        // count=1 -> half=1, need=6; count=5 -> half=3, need=28.
        assert_eq!((5 * 4 + (4 + 1) / 2), 22);
        assert_eq!((5 * 5 + (5 + 1) / 2), 28);
    }

    // ---- 0x0041FD10 ------------------------------------------------------

    #[test]
    fn sub_41fd10_returns_the_flagged_helpers_result() {
        let calls = RefCell::new(Vec::new());
        let result = sub_41fd10(
            true,
            false,
            false,
            || {
                calls.borrow_mut().push("421720");
                7
            },
            || {
                calls.borrow_mut().push("549ac4");
                11
            },
        );
        assert_eq!(result, Some(7));
        assert_eq!(*calls.borrow(), vec!["421720"]);

        let result = sub_41fd10(
            true,
            true,
            false,
            || {
                calls.borrow_mut().push("421720");
                7
            },
            || {
                calls.borrow_mut().push("549ac4");
                11
            },
        );
        assert_eq!(result, Some(11));
        assert_eq!(*calls.borrow(), vec!["421720", "421720", "549ac4"]);

        let called = std::cell::Cell::new(false);
        assert_eq!(
            sub_41fd10(
                false,
                false,
                false,
                || {
                    called.set(true);
                    0
                },
                || {
                    called.set(true);
                    0
                },
            ),
            None
        );
        assert!(!called.get());
        // dword_5AEBF8 alone also takes the final helper.
        assert_eq!(sub_41fd10(false, false, true, || 1, || 12), Some(12));
    }

    // ---- 0x004213C0 / 0x00421550 ----------------------------------------

    #[test]
    fn sub_4213c0_resolves_three_text_ids_and_schedules_420e90() {
        let mut state = Sub421xState::default();
        let mut init_calls = 0;
        let mut text_calls = Vec::new();
        let mut scheduled = Vec::new();
        let result = sub_4213c0(
            &mut state,
            || init_calls += 1,
            |id| {
                text_calls.push(id);
                0x1000 + id as i32
            },
            |call| {
                scheduled.push(call.words);
                7
            },
        );
        assert_eq!(result, 7);
        assert_eq!(init_calls, 1);
        assert!(state.initialized && state.active);
        assert_eq!(text_calls, vec![0xE0, 0x2A1, 0x2A0]);
        assert_eq!(state.qword_low, 0x10E0);
        assert_eq!(state.qword_high, 0x0059_225B);
        assert_eq!(state.dword_a0, 0x12A1);
        assert_eq!(state.dword_a4, 0x12A0);
        assert_eq!(
            scheduled,
            vec![[2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, 0x0042_0E90]]
        );

        // Second call does not initialize again but does retouch text.
        state.initialized = true;
        text_calls.clear();
        scheduled.clear();
        let _ = sub_4213c0(
            &mut state,
            || init_calls += 1,
            |id| {
                text_calls.push(id);
                0
            },
            |call| {
                scheduled.push(call.words);
                0
            },
        );
        assert_eq!(init_calls, 1);
        assert_eq!(text_calls.len(), 3);
        assert_eq!(scheduled.len(), 1);
    }

    #[test]
    fn sub_421550_selects_the_cd_audio_variants_by_mode() {
        let mut state = Sub421xState::default();
        let mut text_calls = Vec::new();
        let mut mci_calls = Vec::new();
        let mut scheduled = Vec::new();
        let text = |id: u32| 0x2000 + id as i32;

        // mode 3 -> text 0xE1/0xE0, no schedule.
        let result = sub_421550(
            3,
            &mut state,
            || {},
            |cmd, a, b, c| {
                mci_calls.push((cmd.to_string(), a, b, c));
                0
            },
            |id| {
                text_calls.push(id);
                text(id)
            },
            |call| {
                scheduled.push(call.words);
                0
            },
        );
        assert_eq!(result, 0x20E0);
        assert_eq!(text_calls, vec![0xE1, 0xE0]);
        assert_eq!(state.qword_low, 0x20E1);
        assert_eq!(state.qword_high, 0x20E0);
        assert_eq!(
            mci_calls,
            vec![("set cdaudio door open".to_string(), 0, 0, 0)]
        );
        assert!(scheduled.is_empty());

        // mode 2 -> text 0xE2/0xE0.
        text_calls.clear();
        let result = sub_421550(
            2,
            &mut state,
            || {},
            |_, _, _, _| 0,
            |id| {
                text_calls.push(id);
                text(id)
            },
            |_| 0,
        );
        assert_eq!(result, 0x20E0);
        assert_eq!(text_calls, vec![0xE2, 0xE0]);

        // mode 0 -> default pair and callback 420E90.
        text_calls.clear();
        let _ = sub_421550(
            0,
            &mut state,
            || {},
            |_, _, _, _| 0,
            |id| {
                text_calls.push(id);
                text(id)
            },
            |call| {
                scheduled.push(call.words);
                5
            },
        );
        assert_eq!(text_calls, vec![0xE0, 0x2A1, 0x2A0]);
        assert_eq!(state.qword_high, 0x0059_2288);
        assert_eq!(
            scheduled,
            vec![[2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, 0x0042_0E90]]
        );

        // any other mode (1/4/...) -> 0xE0, text 0x2A0/0x2A1, callback 421130.
        text_calls.clear();
        scheduled.clear();
        let _ = sub_421550(
            4,
            &mut state,
            || {},
            |_, _, _, _| 0,
            |id| {
                text_calls.push(id);
                text(id)
            },
            |call| {
                scheduled.push(call.words);
                0
            },
        );
        assert_eq!(text_calls, vec![0xE0, 0x2A0, 0x2A1]);
        assert_eq!(state.qword_high, 0x0059_2289);
        assert_eq!(state.dword_a0, 0x22A0);
        assert_eq!(state.dword_a4, 0x22A1);
        assert_eq!(
            scheduled,
            vec![[2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, 0x0042_1130]]
        );
    }

    // ---- 0x00429170 ------------------------------------------------------

    #[test]
    fn sub_429170_keeps_sorted_best_entries_and_writes_the_decompiled_tag() {
        let ids = [11, 22, 33];
        let mut cursor = 0;
        let (entries, cap) = sub_429170(
            0,
            2,
            3,
            |_| {
                let id = ids[cursor];
                cursor += 1;
                id
            },
            |id| match id {
                11 => 10,
                22 => 20,
                33 => 5,
                _ => 999,
            },
        );
        assert_eq!(cap, 2);
        assert_eq!(
            entries,
            vec![
                Sub429170Entry {
                    id: 33,
                    score: 5,
                    score_squared: 25,
                    tag: 37
                },
                Sub429170Entry {
                    id: 11,
                    score: 10,
                    score_squared: 100,
                    tag: 38
                },
            ]
        );

        // selection != 0 switches tags to 38/39; 75 is out, 74 is in.
        let mut cursor = 0;
        let ids2 = [7, 8];
        let (entries, _) = sub_429170(
            9,
            3,
            2,
            |_| {
                let id = ids2[cursor];
                cursor += 1;
                id
            },
            |id| if id == 7 { 74 } else { 75 },
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0],
            Sub429170Entry {
                id: 7,
                score: 74,
                score_squared: 5476,
                tag: 38
            }
        );
        assert_eq!(SUB_429170_DISTANCE_LIMIT, 75);
        assert_eq!(SUB_429170_INITIAL_SCORE, 100_000);
    }

    // ---- 0x0042A260 ------------------------------------------------------

    #[test]
    fn sub_42a260_guards_and_lowers_the_distance_window() {
        let mut calls = Vec::new();
        let mut check_inputs = Vec::new();
        sub_42a260(
            210,
            49,
            1,
            3,
            |i| [210, 200, 300][i],
            |i| [0, 0, 4][i],
            |_| true,
            |value| {
                assert_eq!(value, 49);
                0
            },
            |racer_248, lowered, step| {
                check_inputs.push((racer_248, lowered, step));
                racer_248 == lowered
            },
            |i, flag| calls.push((i, flag)),
        );
        assert_eq!(
            check_inputs,
            vec![(210, 200, 10), (200, 200, 10), (300, 200, 10)]
        );
        assert_eq!(calls, vec![(1, 1)]);
        // Bit 4 on the matching racer blocks the callback.
        calls.clear();
        sub_42a260(
            210,
            49,
            1,
            3,
            |i| [210, 200, 300][i],
            |i| [0, 4, 4][i],
            |_| true,
            |_| 0,
            |racer_248, lowered, _| racer_248 == lowered,
            |i, flag| calls.push((i, flag)),
        );
        assert!(calls.is_empty());

        // guard > 0x31 or < 0 skips; sub_472EA0 non-zero skips.
        let mut called = false;
        sub_42a260(
            210,
            50,
            1,
            1,
            |_| 200,
            |_| 0,
            |_| true,
            |_| 0,
            |_, _, _| true,
            |_, _| called = true,
        );
        sub_42a260(
            210,
            -1,
            1,
            1,
            |_| 200,
            |_| 0,
            |_| true,
            |_| 0,
            |_, _, _| true,
            |_, _| called = true,
        );
        sub_42a260(
            210,
            49,
            1,
            1,
            |_| 200,
            |_| 0,
            |_| true,
            |_| 1,
            |_, _, _| true,
            |_, _| called = true,
        );
        assert!(!called);
        // dword_7C4CF0 == 0 does not subtract 10.
        let mut inputs = Vec::new();
        sub_42a260(
            210,
            0,
            0,
            1,
            |_| 210,
            |_| 0,
            |_| true,
            |_| 0,
            |racer_248, lowered, _| {
                inputs.push((racer_248, lowered));
                true
            },
            |_, _| {},
        );
        assert_eq!(inputs, vec![(210, 210)]);
        // racer_present false blocks the callback even when the predicate hits.
        let mut hit = false;
        sub_42a260(
            210,
            0,
            0,
            1,
            |_| 210,
            |_| 0,
            |_| false,
            |_| 0,
            |_, _, _| true,
            |_, _| hit = true,
        );
        assert!(!hit);
    }

    // ---- 0x00431C60 ------------------------------------------------------

    #[test]
    fn sub_431c60_writes_bigf_magic_and_frees_on_zero_handle() {
        let mut freed = Vec::new();
        let out = sub_431c60(|| Some(0x55), || 0, |p| freed.push(p));
        assert_eq!(out, None);
        assert_eq!(freed, vec![0x55]);

        let mut init_calls = 0;
        let out = sub_431c60(
            || Some(0x66),
            || {
                init_calls += 1;
                0x1234_5678
            },
            |_| panic!("success must not free"),
        );
        assert_eq!(init_calls, 1);
        let out = out.unwrap();
        assert_eq!(out.magic, SUB_431C60_MAGIC);
        assert_eq!(out.magic, 1_112_098_630);
        assert_eq!(out.first, 0x1234_5678);
        assert_eq!(out.second, 0x1234_5678);

        let out = sub_431c60(|| None, || panic!(), |_| panic!());
        assert_eq!(out, None);
    }

    // ---- 0x00432F80 ------------------------------------------------------

    #[test]
    fn sub_432f80_prefers_the_n_prefixed_lookup_when_the_probe_matches() {
        let mut lookups = Vec::new();
        let mut probed = Vec::new();
        let result = sub_432f80(
            "track.qfs",
            1,
            |path| {
                lookups.push(path.to_string());
                if path == "ntrack.qfs" {
                    100
                } else {
                    200
                }
            },
            |handle| {
                probed.push(handle);
                7
            },
        );
        assert_eq!(result, 100);
        assert_eq!(lookups, vec!["ntrack.qfs"]);
        assert_eq!(probed, vec![100]);

        // Probe zero -> fall back to plain lookup.
        lookups.clear();
        probed.clear();
        let result = sub_432f80(
            "track.qfs",
            1,
            |path| {
                lookups.push(path.to_string());
                if path == "ntrack.qfs" {
                    100
                } else {
                    200
                }
            },
            |handle| {
                probed.push(handle);
                0
            },
        );
        assert_eq!(result, 200);
        assert_eq!(lookups, vec!["ntrack.qfs", "track.qfs"]);
        assert_eq!(probed, vec![100]);

        // Flag zero -> plain lookup only.
        lookups.clear();
        let result = sub_432f80(
            "x",
            0,
            |path| {
                lookups.push(path.to_string());
                9
            },
            |_| panic!(),
        );
        assert_eq!(result, 9);
        assert_eq!(lookups, vec!["x"]);
    }

    // ---- 0x0043F790 ------------------------------------------------------

    #[test]
    fn sub_43f790_copies_a_quartet_and_toggles_the_mode_guard() {
        let mut state = Sub43f790State {
            fields_74_77: [0; 4],
            flag_78: 0,
            float_79: 3.5,
        };
        let produced = [10, 11, 12, 13, 20, 21, 22, 23];
        let result = sub_43f790(
            &mut state,
            &produced,
            0,
            0,
            |_| panic!("flag 0 must not call 506E50"),
            |_, _| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(state.fields_74_77, [20, 21, 22, 23]);
        assert_eq!(state.flag_78, 1);

        // mode 2 with dword_8290B0 < 2 clears flag 78 without copying.
        let result = sub_43f790(&mut state, &produced, 2, 1, |_| panic!(), |_, _| panic!());
        assert_eq!(result, 0);
        assert_eq!(state.flag_78, 0);
        assert_eq!(state.fields_74_77, [20, 21, 22, 23]);

        // Otherwise sub_506E50(float_79) fills [74..78] and the first two
        // dwords go to sub_5072D0.
        let mut state = Sub43f790State {
            fields_74_77: [0; 4],
            flag_78: 1,
            float_79: 3.5,
        };
        let mut seen_value = Vec::new();
        let mut seen_pair = Vec::new();
        let result = sub_43f790(
            &mut state,
            &produced,
            2,
            2,
            |value| {
                seen_value.push(value.to_bits());
                [30, 31, 32, 33]
            },
            |a, b| {
                seen_pair.push((a, b));
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(seen_value, vec![3.5f32.to_bits()]);
        assert_eq!(seen_pair, vec![(30, 31)]);
        assert_eq!(state.fields_74_77, [30, 31, 32, 33]);
        assert_eq!(state.flag_78, 1);
    }

    // ---- 0x00445440 ------------------------------------------------------

    #[test]
    fn sub_445440_clears_ten_scalars_then_fourteen_arrays_with_exact_sizes() {
        let mut calls = Vec::new();
        sub_445440(|address, length| calls.push((address, length)));
        let mut expected = Vec::new();
        for address in SUB_445440_SCALARS {
            expected.push((address, 4));
        }
        expected.extend(SUB_445440_ZERO_CALLS);
        assert_eq!(calls, expected);
        assert_eq!(calls.len(), 24);
        assert_eq!(calls[0], (0x0066_1A60, 4));
        assert_eq!(calls[9], (0x0066_1A84, 4));
        assert_eq!(calls[10], (0x0066_1A88, 64));
        assert_eq!(calls[20], (0x0066_1D08, 8));
        assert_eq!(calls[21], (0x0066_1D10, 8));
        assert_eq!(calls[23], (0x0066_1D58, 64));
    }

    // ---- 0x00445560 ------------------------------------------------------

    #[test]
    fn sub_445560_dispatches_event_ids_in_the_decompiled_order() {
        let racer = Sub445560Racer {
            flag_504: 0x2C,
            field_1408: 0x1408,
            field_1420: 0x1420,
            field_1424: 0x1424,
            field_1428: 0x1428,
            field_1432: 0x1432,
            field_1436: 0x1436,
            field_1440: 0x1440,
            field_1444: 0x1444,
        };
        let mut calls = Vec::new();
        let n = sub_445560(&[racer], |id, value| calls.push((id, value)));
        assert_eq!(n, 1);
        assert_eq!(
            calls,
            vec![
                (6, 0x1408),
                (21, 0x0044_8520),
                (25, 0x1420),
                (30, 0x1428),
                (30, 0x1424),
                (40, 0x1440),
                (50, 0x1444),
                (30, 0x1432),
                (100, 0x0044_E380),
                (100, 0x0044_E620),
                (30, 0x1436),
            ]
        );

        // Without any optional flag only the unconditional calls remain.
        let mut plain = racer;
        plain.flag_504 = 0;
        calls.clear();
        sub_445560(&[plain], |id, value| calls.push((id, value)));
        assert_eq!(calls.len(), 9);
        assert!(!calls
            .iter()
            .any(|&(id, value)| id == 25 || value == 0x0044_E380));
        assert_eq!(calls[2], (30, 0x1428));
        assert_eq!(calls[8], (30, 0x1436));
        // flag 4 or 8 both enable event 25.
        for flag in [4u8, 8u8] {
            let mut one = racer;
            one.flag_504 = flag;
            calls.clear();
            sub_445560(&[one], |id, value| calls.push((id, value)));
            assert!(calls.contains(&(25, 0x1420)));
            assert!(!calls.contains(&(100, 0x0044_E380)));
        }
    }

    // ---- 0x0044DC60 ------------------------------------------------------

    fn input_44dc60() -> Sub44dc60Input {
        Sub44dc60Input {
            byte_422: 1,
            bits_428: (-0.0f32).to_bits(),
            cond_vector: [1.0, 0.0, 0.0],
            direction: [1.0, 0.0, 0.0],
            forward: [1.0, 2.0, 3.0],
            axis0: [1.0, 0.0, 0.0],
            axis1: [0.0, 1.0, 0.0],
            axis2: [0.0, 0.0, 1.0],
            field_430: 0.0,
            field_428: 0.0,
            byte_504: 0,
        }
    }

    #[test]
    fn sub_44dc60_projects_and_transposes_the_three_axes() {
        let input = input_44dc60();
        let out = sub_44dc60(&input, 2.0, 0.5, 1.0, 1.0);
        assert!(out.ran);
        assert_eq!(out.out_440.to_bits(), 0x4000_0000); // 1*2
        assert_eq!(out.out_444.to_bits(), 0x4000_0000); // 2
        assert_eq!(out.out_448.to_bits(), 0x3fc0_0000); // 3*0.5
        assert_eq!(
            out.forward.map(f32::to_bits),
            [0x4000_0000, 0x4000_0000, 0x3fc0_0000]
        );

        // byte_504 bit 2: out440 += field_430 * scale676114 (0+1*2=2 extra),
        // out448 -= field_428 * scale67610C (1.5 - 2*0.5 = 0.5).
        let mut input = input_44dc60();
        input.byte_504 = 4;
        input.field_430 = 1.0;
        input.field_428 = 2.0;
        let out = sub_44dc60(&input, 2.0, 0.5, 2.0, 0.5);
        assert_eq!(out.out_440, 4.0);
        assert_eq!(out.out_444, 2.0);
        assert_eq!(out.out_448, 0.5);
        assert_eq!(
            out.forward.map(f32::to_bits),
            [0x4080_0000, 0x4000_0000, 0x3f00_0000]
        );

        // Guard failures leave the input untouched and report ran == false.
        let mut input = input_44dc60();
        input.byte_422 = 0;
        let out = sub_44dc60(&input, 2.0, 0.5, 2.0, 0.5);
        assert!(!out.ran);
        assert_eq!(out.forward, input.forward);
        let mut input = input_44dc60();
        input.bits_428 = 1;
        assert!(!sub_44dc60(&input, 2.0, 0.5, 2.0, 0.5).ran);
        let mut input = input_44dc60();
        input.direction = [-1.0, 0.0, 0.0];
        assert!(!sub_44dc60(&input, 2.0, 0.5, 2.0, 0.5).ran);
        // +0.0 and -0.0 both pass the 0x7fffffff mask.
        let mut input = input_44dc60();
        input.bits_428 = 0x7fff_ffff;
        assert!(!sub_44dc60(&input, 2.0, 0.5, 2.0, 0.5).ran);
    }

    // ---- 0x00451D70 ------------------------------------------------------

    #[test]
    fn sub_451d70_reads_three_eleven_dword_tables_from_mam_dat() {
        let mut tables = [[0u32; 11]; 3];
        let mut opened = Vec::new();
        let mut closed = Vec::new();
        let mut next_value = 100u32;
        let mut reads = 0;
        let ok = sub_451d70(
            "C:\\NFS4\\",
            |path, mode| {
                opened.push((path.to_string(), mode.to_string()));
                Some(0x77)
            },
            |handle| {
                assert_eq!(handle, 0x77);
                reads += 1;
                let value = next_value;
                next_value += 1;
                Some(value)
            },
            |handle| closed.push(handle),
            &mut tables,
        );
        assert!(ok);
        assert_eq!(reads, 33);
        assert_eq!(
            opened,
            vec![("C:\\NFS4\\mam.dat".to_string(), "rb".to_string())]
        );
        assert_eq!(closed, vec![0x77]);
        assert_eq!(
            tables[0],
            [100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110]
        );
        assert_eq!(
            tables[1],
            [111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121]
        );
        assert_eq!(
            tables[2],
            [122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132]
        );

        // Short read returns false without closing (matches decompiled body).
        let mut tables = [[0u32; 11]; 3];
        let mut closed = Vec::new();
        let mut reads = 0;
        let ok = sub_451d70(
            "",
            |path, _| {
                assert_eq!(path, "mam.dat");
                Some(1)
            },
            |_| {
                reads += 1;
                if reads <= 12 {
                    Some(reads as u32)
                } else {
                    None
                }
            },
            |handle| closed.push(handle),
            &mut tables,
        );
        assert!(!ok);
        assert_eq!(reads, 13);
        assert!(closed.is_empty());
        assert_eq!(tables[0][0], 1);
        assert_eq!(tables[0][10], 11);
        assert_eq!(tables[1][0], 12);
        assert_eq!(tables[1][1], 0);

        // fopen failure also returns false without reading.
        let mut tables = [[0u32; 11]; 3];
        let mut read_called = false;
        let ok = sub_451d70(
            "x",
            |_, _| None,
            |_| {
                read_called = true;
                Some(0)
            },
            |_| panic!(),
            &mut tables,
        );
        assert!(!ok);
        assert!(!read_called);
    }

    // ---- 0x004523D0 ------------------------------------------------------

    #[test]
    fn sub_4523d0_reads_the_base_and_child_block_then_processes_entries() {
        let mut base_inputs = Vec::new();
        let mut child_inputs = Vec::new();
        let mut items = Vec::new();
        let mut processed = Vec::new();
        let result = sub_4523d0(
            2,
            true,
            |base| {
                base_inputs.push(base[0]);
                for (i, value) in base.iter_mut().enumerate() {
                    *value = i as i32;
                }
                true
            },
            |base, selector, child| {
                assert_eq!(selector, 2);
                child_inputs.push(base[15]); // &base[selector+13]
                child[4] = 3;
                true
            },
            |index| {
                items.push(index);
                1000 + index as i32
            },
            |value| {
                processed.push(value);
                1
            },
        );
        assert_eq!(result, 1);
        assert_eq!(base_inputs, vec![0]);
        assert_eq!(child_inputs, vec![15]);
        assert_eq!(items, vec![1, 2, 3]);
        assert_eq!(processed, vec![1001, 1002, 1003]);

        // has_selector false returns 1 without touching any helper.
        let result = sub_4523d0(
            -1,
            false,
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 1);
        // Either zero return ends with 0.
        let result = sub_4523d0(
            0,
            true,
            |_| false,
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);
        let result = sub_4523d0(
            0,
            true,
            |_| true,
            |_, _, _| false,
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);
    }

    // ---- 0x00452FD0 / 0x00452F80 ----------------------------------------

    #[test]
    fn sub_452f80_comparator_and_sub_452fd0_group_scan_match() {
        assert_eq!(sub_452f80_cmp((2, 0), (2, 9)), 0);
        assert_eq!(sub_452f80_cmp((2, 0), (3, 0)), 1);
        assert_eq!(sub_452f80_cmp((3, 0), (2, 0)), -1);

        let pairs = vec![(2, 9), (1, 7), (2, 5), (3, 4)];
        let (out, found) = sub_452fd0(4, |dst| {
            *dst = pairs.clone();
            true
        });
        // Sorted descending: (3,4),(2,9),(2,5),(1,7); first match is i=0.
        assert_eq!((out, found), (0, true));

        let (out, found) = sub_452fd0(5, |dst| {
            *dst = pairs.clone();
            true
        });
        // Group starts at i=1 (first 2), its member has second==5.
        assert_eq!((out, found), (1, true));

        let (out, found) = sub_452fd0(7, |dst| {
            *dst = pairs.clone();
            true
        });
        assert_eq!((out, found), (3, true));

        let (out, found) = sub_452fd0(999, |dst| {
            *dst = pairs.clone();
            true
        });
        assert_eq!((out, found), (-1, false));

        let (out, found) = sub_452fd0(4, |_| false);
        assert_eq!((out, found), (-1, false));
    }

    // ---- 0x00453C90 ------------------------------------------------------

    #[test]
    fn sub_453c90_formats_access_violations_and_defers_other_codes() {
        let exception = Sub453c90Exception {
            code: SUB_453C90_ACCESS_VIOLATION,
            violation_kind: 1,
            address: 0x1234_ABCD,
            context: 0x77,
        };
        let mut contexts = Vec::new();
        let (ret, message) = sub_453c90(
            &exception,
            0,
            0,
            |_| panic!("AV must not call 453A10"),
            |context| {
                contexts.push(context);
                true
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(contexts, vec![0x77]);
        assert_eq!(
            message,
            "EXCEPTION_ACCESS_VIOLATION: write attempted @0x1234ABCD\n"
        );
        assert_eq!(SUB_453C90_ACCESS_VIOLATION, -1_073_741_819);

        let mut read_exception = exception;
        read_exception.violation_kind = 0;
        let (ret, message) = sub_453c90(&read_exception, 0, 0, |_| String::new(), |_| false);
        assert_eq!(ret, 0);
        assert_eq!(
            message,
            "EXCEPTION_ACCESS_VIOLATION: read attempted @0x1234ABCD\n"
        );

        // Non-AV code goes through sub_453A10(code) + " \n".
        let other = Sub453c90Exception {
            code: 0x8000_0003u32 as i32,
            violation_kind: 0,
            address: 0,
            context: 8,
        };
        let (_, message) = sub_453c90(&other, 0, 0, |code| format!("CODE_{code}"), |_| true);
        assert_eq!(message, format!("CODE_{} \n", 0x8000_0003u32 as i32));

        // a3 != 0 short-circuits before any formatting.
        let (ret, message) = sub_453c90(&exception, 1, 1, |_| panic!(), |_| panic!());
        assert_eq!((ret, message.as_str()), (-1, ""));
        let (ret, message) = sub_453c90(&exception, 0, 1, |_| panic!(), |_| panic!());
        assert_eq!((ret, message.as_str()), (0, ""));
    }

    // ---- 0x00453D79 ------------------------------------------------------

    #[test]
    fn sub_453d79_sets_the_filter_flag_and_returns_the_saved_dword() {
        let mut seen_pointers = Vec::new();
        let mut helper_calls = 0;
        let (flag, value) = sub_453d79(
            [1, 2, 3],
            -77,
            |pointers| {
                seen_pointers.push(pointers);
                0
            },
            || helper_calls += 1,
        );
        assert!(flag);
        assert_eq!(value, -77);
        assert_eq!(seen_pointers, vec![[1, 2, 3]]);
        assert_eq!(helper_calls, 1);

        let (flag, value) = sub_453d79([4, 5, 6], 123, |_| -1, || {});
        assert!(!flag);
        assert_eq!(value, 123);
        // unknown_libname_4 still runs when the filter returns non-zero.
        let mut helper_calls = 0;
        let (flag, _) = sub_453d79([0; 3], 0, |_| 1, || helper_calls += 1);
        assert!(!flag);
        assert_eq!(helper_calls, 1);
    }

    // ---- 0x00459DD0 ------------------------------------------------------

    #[test]
    fn sub_459dd0_sets_the_stamp_then_alternates_present_and_poll() {
        let events = RefCell::new(Vec::new());
        let mut turns = 0;
        let stamp = sub_459dd0(
            || {
                events.borrow_mut().push("init");
                0x1234
            },
            || events.borrow_mut().push("present"),
            || events.borrow_mut().push("poll"),
            || {
                turns += 1;
                turns <= 2
            },
        );
        assert_eq!(stamp, 0x1234);
        assert_eq!(turns, 3);
        assert_eq!(
            *events.borrow(),
            vec!["init", "present", "poll", "present", "poll"]
        );
    }

    // ---- 0x0045D690 ------------------------------------------------------

    fn frame_45d690() -> Sub45d690Frame {
        Sub45d690Frame {
            anchor_x: 1.0,
            anchor_z: 4.0,
            axis_x: [1.0, 0.0, 0.0],
            axis_z: [0.0, 0.0, 1.0],
            margin_x: 2.0,
            margin_z: 3.0,
        }
    }

    #[test]
    fn sub_45d690_builds_the_xz_offset_and_checks_both_abs_dot_margins() {
        let frame = frame_45d690();
        let (offset, ok) = sub_45d690(&frame, [3.0, 99.0, 6.0], 0.0);
        assert_eq!(offset, [2.0, 0.0, 2.0]);
        assert!(ok);

        // |dot(axis_x, offset)| = 4 > margin_x + 0 -> false.
        let (offset, ok) = sub_45d690(&frame, [5.0, 0.0, 6.0], 0.0);
        assert_eq!(offset, [4.0, 0.0, 2.0]);
        assert!(!ok);
        // extra is added to both margins: 4 <= 2+2 and 2 <= 3+2 -> true.
        let (_, ok) = sub_45d690(&frame, [5.0, 0.0, 6.0], 2.0);
        assert!(ok);
        // Second axis fails when z offset 4 > margin_z 3.
        let (offset, ok) = sub_45d690(&frame, [3.0, 0.0, 8.0], 0.0);
        assert_eq!(offset, [2.0, 0.0, 4.0]);
        assert!(dot_le_3(offset, &frame));
        assert!(!ok);
    }

    fn dot_le_3(offset: [f32; 3], frame: &Sub45d690Frame) -> bool {
        nfs4_engine::retail_math::retail_dot3(frame.axis_x, offset).abs() <= 2.0
    }

    // ---- 0x00460800 ------------------------------------------------------

    #[test]
    fn sub_460800_checks_both_resolution_branches_with_the_swapped_arguments() {
        // dword_729284 != 0: v1=10, v2=20, v3=100, v4=60; eax=v1, edx=v2,
        // ecx=v4=60, ebx=v3=100.  bounds d34=40, d30=50 passes all four terms.
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [50, 40], 0), 1);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [50, 40], 1), 0);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [5, 40], 0), 0);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [50, 20], 0), 0);
        // sub_4ECA00's d34 > a2 check and a3+a2 > d34 check (a3=v4=60).
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [50, 80], 0), 0);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [50, 79], 0), 1);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [10, 40], 0), 0);
        assert_eq!(sub_460800(1, [10, 20, 110, 80], 0, [11, 40], 0), 1);

        // dword_729284 == 0: a1 = dword_681720 + 0x10A = 266, a2=261, a3=183,
        // a4=373.  bounds d34=400, d30=300 passes all four terms.
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 400], 0), 1);
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 400], 1), 0);
        assert_eq!(sub_460800(0, [0; 4], 0, [266, 400], 0), 0);
        assert_eq!(sub_460800(0, [0; 4], 0, [267, 400], 0), 1);
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 444], 0), 0);
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 443], 0), 1);
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 261], 0), 0);
        assert_eq!(sub_460800(0, [0; 4], 0, [300, 262], 0), 1);
        // dword_681720 also shifts a1.
        assert_eq!(sub_460800(0, [0; 4], 10, [300, 400], 0), 1);
        assert_eq!(sub_460800(0, [0; 4], 10, [276, 400], 0), 0);
        assert_eq!(sub_460800(0, [0; 4], 10, [277, 400], 0), 1);
    }

    // ---- 0x004608C0 ------------------------------------------------------

    #[test]
    fn sub_4608c0_matches_the_three_names_and_the_two_chat_clear_paths() {
        let mut clears = 0;
        assert_eq!(sub_4608c0(40, "anything", 0, false, || clears += 1), 1);
        assert_eq!(clears, 0);
        for name in ["bChat", "foo bWhisper bar", "x bAddRemoveBuddy y"] {
            assert_eq!(sub_4608c0(0, name, 0, false, || clears += 1), 1);
        }
        assert_eq!(clears, 0);
        // No match: requires dword_82651C == 2.
        assert_eq!(sub_4608c0(0, "other", 1, true, || clears += 1), 0);
        assert_eq!(clears, 0);
        assert_eq!(sub_4608c0(0, "other", 2, false, || clears += 1), 0);
        assert_eq!(clears, 0);
        assert_eq!(sub_4608c0(0, "other", 2, true, || clears += 1), 1);
        assert_eq!(clears, 1);
        // Token match must be exact (empty or substring does not count).
        assert_eq!(sub_4608c0(0, "bChatter", 1, false, || clears += 1), 0);
        assert_eq!(sub_4608c0(0, "", 1, false, || clears += 1), 0);
    }

    // ---- 0x00462EB0 ------------------------------------------------------

    #[test]
    fn sub_462eb0_resolves_four_text_ids_and_schedules_462da0() {
        let mut state = Sub462eb0State::default();
        let mut text_calls = Vec::new();
        let mut scheduled = Vec::new();
        let result = sub_462eb0(
            &mut state,
            |id| {
                text_calls.push(id);
                0x3000 + id as i32
            },
            |call| scheduled.push(call.words),
        );
        assert_eq!(result, 0);
        assert_eq!(text_calls, vec![0x17D, 0x17C, 0x2FB, 0x2FC]);
        assert_eq!(state.dword_681de0, 0x317D);
        assert_eq!(state.dword_681de4, 0x317C);
        assert_eq!(state.dword_681de8, 0x32FB);
        assert_eq!(state.dword_681dec, 0x32FC);
        assert_eq!(
            scheduled,
            vec![[2, 0x0068_1DE0, 0x0068_1DE8, 2, 0, 0, 0, 0x0046_2DA0]]
        );
    }

    // ---- 0x00464B30 ------------------------------------------------------

    #[test]
    fn sub_464b30_returns_five_or_reports_failure_after_enumerating() {
        let mut text_calls = Vec::new();
        let mut enumerate_args = Vec::new();
        let mut failures = Vec::new();
        let out = sub_464b30(
            |id| {
                text_calls.push(id);
                0x7777
            },
            |args| {
                enumerate_args.push(args);
                3
            },
            |value| failures.push(value),
        );
        assert_eq!(out, (0x7777, 0, 5));
        assert_eq!(text_calls, vec![0xF7]);
        assert_eq!(enumerate_args, vec![[1, 0x007C_4B80, 0, 0]]);
        assert!(failures.is_empty());

        let out = sub_464b30(|_| 0x8888, |_| 0, |value| failures.push(value));
        assert_eq!(out, (0x8888, 0, 0));
        assert_eq!(failures, vec![0]);
        let out = sub_464b30(|_| 0x9999, |_| -1, |value| failures.push(value));
        assert_eq!(out, (0x9999, 0, 0));
        assert_eq!(failures, vec![0, 0]);
    }

    // ---- 0x00464BF0 ------------------------------------------------------

    #[test]
    fn sub_464bf0_zeroes_336_bytes_and_uses_the_a2_plus_13_dword_slice() {
        let mut out = [0xAAu8; 336];
        let mut fill_arg = 0;
        let mut saw_zeroed = false;
        let mut slice_len = 0;
        let mut first_value = 0;
        sub_464bf0(
            5,
            2,
            &mut out,
            |arg| {
                fill_arg = arg;
                let mut block = [0i32; 27];
                for (i, value) in block.iter_mut().enumerate() {
                    *value = i as i32;
                }
                block
            },
            |slice, out| {
                saw_zeroed = out.iter().all(|&b| b == 0);
                slice_len = slice.len();
                first_value = slice[0];
                out[0] = slice[0] as u8;
                out[335] = 0x5A;
            },
        );
        assert_eq!(fill_arg, 9);
        assert!(saw_zeroed);
        assert_eq!(slice_len, 12);
        assert_eq!(first_value, 15);
        assert_eq!(out[0], 15);
        assert_eq!(out[1], 0);
        assert_eq!(out[335], 0x5A);

        // a2 = 0 starts at dword 13; a2 = 14 is clamped to the empty tail of
        // the 27-dword block (the Rust slice bound prevents an out-of-bounds
        // read for the negative case).
        let mut lengths = Vec::new();
        let mut out = [0u8; 336];
        sub_464bf0(
            5,
            0,
            &mut out,
            |_| [7i32; 27],
            |slice, _| lengths.push(slice.len()),
        );
        sub_464bf0(
            5,
            14,
            &mut out,
            |_| [7i32; 27],
            |slice, _| lengths.push(slice.len()),
        );
        assert_eq!(lengths, vec![14, 0]);
    }

    // ---- 0x00466D50 ------------------------------------------------------

    #[test]
    fn sub_466d50_strips_the_last_path_byte_and_formats_the_pid_prefix() {
        let mut registered = Vec::new();
        let mut pid_inputs = Vec::new();
        let text = sub_466d50(
            "C:\\NFS4\\",
            |stripped, length| registered.push((stripped.to_string(), length)),
            |stripped, base| {
                pid_inputs.push((stripped.to_string(), base.to_string()));
                1234
            },
            "PKG",
            "EXIT\\",
        );
        assert_eq!(registered, vec![("C:\\NFS4".to_string(), 256)]);
        assert_eq!(
            pid_inputs,
            vec![("C:\\NFS4".to_string(), "C:\\NFS4\\".to_string())]
        );
        assert_eq!(
            text,
            " -PID=1234 -PKG=\"PKG\" -ONEXIT=\"EXIT\\nfshs.exe /PatchRestart\""
        );
        assert_eq!(
            SUB_466D50_FORMAT,
            " -PID=%u -PKG=\"%s\" -ONEXIT=\"%snfshs.exe /PatchRestart\""
        );

        // Removing the final byte of a one-character path leaves the empty
        // string; a 256-byte buffer is still handed to register_826084.
        let mut registered = Vec::new();
        let text = sub_466d50(
            "A",
            |stripped, length| registered.push((stripped.to_string(), length)),
            |_, _| 1,
            "P",
            "E",
        );
        assert_eq!(registered, vec![(String::new(), 256)]);
        assert!(text.starts_with(" -PID=1 -PKG=\"P\" -ONEXIT=\"Enfshs.exe /PatchRestart\""));
    }

    // ---- 0x00466FA0 ------------------------------------------------------

    #[test]
    fn sub_466fa0_uses_bk02_bk01_bk03_and_writes_the_word_offsets() {
        let calls = RefCell::new(Vec::new());
        let out = sub_466fa0(|name| {
            calls.borrow_mut().push(name.to_string());
            match name {
                "bk02" => (0x6202, 0x2A02, 0x2C02),
                "bk01" => (0x6101, 0x9999, 0x8888),
                "bk03" => (0x6303, 0x7777, 0x6666),
                _ => panic!("unexpected lookup name"),
            }
        });
        assert_eq!(*calls.borrow(), vec!["bk02", "bk01", "bk03"]);
        assert_eq!(out.word_6c, 0x6202);
        assert_eq!(out.word_2a, 0x2A02);
        assert_eq!(out.word_2c, 0x2C02);
        assert_eq!(out.word_6e, 0x6101);
        assert_eq!(out.word_70, 0x6303);
        assert_eq!(out.word_7a, 11);
        assert_eq!(out.word_7c, 0);
        // word indices 54, 21, 22, 55, 56, 61, 62 correspond to byte offsets
        // 0x6C, 0x2A, 0x2C, 0x6E, 0x70, 0x7A, 0x7C.
        assert_eq!(54 * 2, 0x6C);
        assert_eq!(21 * 2, 0x2A);
        assert_eq!(22 * 2, 0x2C);
        assert_eq!(55 * 2, 0x6E);
        assert_eq!(56 * 2, 0x70);
        assert_eq!(61 * 2, 0x7A);
        assert_eq!(62 * 2, 0x7C);
    }

    // ---- 0x004709A0 ------------------------------------------------------

    #[test]
    fn sub_4709a0_maps_the_three_modes_to_text_ids_and_the_fixed_audio_call() {
        let text_calls = RefCell::new(Vec::new());
        let audio_calls = RefCell::new(Vec::new());
        let make = || {
            sub_4709a0(
                true,
                0,
                0x5CF098,
                |id| {
                    text_calls.borrow_mut().push(id);
                    0x5000 + id as i32
                },
                |a, b, c, d| {
                    audio_calls.borrow_mut().push((a, b, c, d));
                    0x1001
                },
            )
        };
        let out = make();
        assert_eq!(*text_calls.borrow(), vec![0x114]);
        assert_eq!(*audio_calls.borrow(), vec![(0x5CF098, 8, 127, 64)]);
        assert_eq!(out.field_58, 0x5114);
        assert!(out.wrote_field_58);
        assert_eq!(out.dword_689df0, 0x1001);
        assert_eq!(out.dword_689df4, 0);
        assert_eq!(out.returned, 0x1001);

        text_calls.borrow_mut().clear();
        audio_calls.borrow_mut().clear();
        let out = sub_4709a0(
            false,
            1,
            0x5CF098,
            |id| {
                text_calls.borrow_mut().push(id);
                0
            },
            |a, b, c, d| {
                audio_calls.borrow_mut().push((a, b, c, d));
                0x2002
            },
        );
        assert_eq!(out.wrote_field_58, false);
        assert_eq!(out.field_58, 0);
        assert_eq!(out.dword_689df0, 0x2002);
        assert_eq!(out.dword_689df4, 0);
        assert_eq!(audio_calls.borrow().len(), 1);

        text_calls.borrow_mut().clear();
        let _ = sub_4709a0(
            true,
            2,
            0,
            |id| {
                text_calls.borrow_mut().push(id);
                0
            },
            |_, _, _, _| 0,
        );
        assert_eq!(*text_calls.borrow(), vec![0x116]);

        // mode > 2 is returned unchanged and makes no calls.
        text_calls.borrow_mut().clear();
        audio_calls.borrow_mut().clear();
        let out = sub_4709a0(
            true,
            3,
            0,
            |_| {
                text_calls.borrow_mut().push(0xFFFF);
                0
            },
            |_, _, _, _| {
                audio_calls.borrow_mut().push((0, 0, 0, 0));
                0
            },
        );
        assert_eq!(out.returned, 3);
        assert!(text_calls.borrow().is_empty());
        assert!(audio_calls.borrow().is_empty());
    }

    // ---- 0x00471950 / 0x00471A10 ----------------------------------------

    #[test]
    fn sub_471950_builds_p000_p001_paths_and_passes_the_inverted_length() {
        let mut seen = Vec::new();
        let result = sub_471950("dir/", |path, probe| {
            seen.push((path.to_string(), probe));
            if seen.len() < 3 {
                1
            } else {
                0
            }
        });
        assert_eq!(result, 0);
        assert_eq!(seen.len(), 3);
        assert_eq!(seen[0].0, "dir/P000");
        assert_eq!(seen[1].0, "dir/P001");
        assert_eq!(seen[2].0, "dir/P002");
        for (path, probe) in &seen {
            assert_eq!(*probe, !(path.len() as u32 + 1));
        }
        assert_eq!(seen[0].1, 0xFFFF_FFF6); // !(8+1)

        let mut args = Vec::new();
        let result = sub_471a10("C:\\NFS4\\", 0x1234, |path, out_arg| {
            args.push((path.to_string(), out_arg));
            5
        });
        assert_eq!(result, 5);
        assert_eq!(args, vec![("C:\\NFS4\\Cars".to_string(), 0x1234)]);
    }

    // ---- 0x00471C90 ------------------------------------------------------

    fn entry_471c90(name: &str, is_directory: bool) -> Sub471c90Find {
        Sub471c90Find {
            file_name: name.to_string(),
            is_directory,
        }
    }

    #[test]
    fn sub_471c90_appends_star_dot_star_and_skips_directories() {
        let mut first_paths = Vec::new();
        let mut closed = Vec::new();
        let result = sub_471c90(
            "D:\\data\\",
            |pattern| {
                first_paths.push(pattern.to_string());
                Some((0x11, entry_471c90("file.qfs", false)))
            },
            |_| panic!("a file entry must return before FindNextFileA"),
            |handle| closed.push(handle),
        );
        assert_eq!(result, Some("file.qfs".to_string()));
        assert_eq!(first_paths, vec!["D:\\data\\*.*"]);
        assert!(closed.is_empty());

        let mut next_calls = 0;
        let result = sub_471c90(
            "D:\\data\\",
            |_| Some((0x22, entry_471c90("subdir", true))),
            |handle| {
                assert_eq!(handle, 0x22);
                next_calls += 1;
                if next_calls == 1 {
                    Some(entry_471c90("second.qfs", false))
                } else {
                    None
                }
            },
            |_| panic!("must not close after finding a file"),
        );
        assert_eq!(result, Some("second.qfs".to_string()));
        assert_eq!(next_calls, 1);

        // Only directories then exhausted: FindClose is called and null is
        // returned.
        let mut closed = Vec::new();
        let result = sub_471c90(
            "D:\\data\\",
            |_| Some((0x33, entry_471c90("subdir", true))),
            |_| None,
            |handle| closed.push(handle),
        );
        assert_eq!(result, None);
        assert_eq!(closed, vec![0x33]);

        // First call failure is INVALID_HANDLE_VALUE -> no close.
        let mut closed = Vec::new();
        let result = sub_471c90("D:\\data\\", |_| None, |_| panic!(), |h| closed.push(h));
        assert_eq!(result, None);
        assert!(closed.is_empty());
    }

    // ---- 0x00475800 ------------------------------------------------------

    #[test]
    fn sub_475800_appends_the_lowercase_data_plac_viv_path() {
        assert_eq!(sub_475800("C:\\NFS4\\"), "C:\\NFS4\\data\\plac.viv");
        assert_eq!(sub_475800(""), "data\\plac.viv");
        assert_eq!(sub_475800("root/"), "root/data\\plac.viv");
    }

    // ---- 0x00479B20 ------------------------------------------------------

    #[test]
    fn sub_479b20_repeats_scan_passes_with_the_boolean_first_argument() {
        let calls = RefCell::new(Vec::new());
        let mut ticks = 0;
        let mut hit_once = false;
        let result = sub_479b20(
            2,
            |flag, index| {
                calls.borrow_mut().push((flag, index));
                if !hit_once && flag == 0 && index == 1 {
                    hit_once = true;
                    Some(1)
                } else {
                    Some(0)
                }
            },
            || {
                ticks += 1;
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(ticks, 2);
        assert_eq!(*calls.borrow(), vec![(0, 0), (0, 1), (0, 0), (0, 1)]);

        // Returning None for the probe result never sets the flag.
        let mut calls = 0;
        let result = sub_479b20(
            3,
            |_, _| {
                calls += 1;
                None
            },
            || 5,
        );
        assert_eq!(result, 5);
        assert_eq!(calls, 3);
    }

    // ---- 0x0047D370 ------------------------------------------------------

    #[test]
    fn sub_47d370_updates_the_four_menu_flags_and_looks_up_assists() {
        let modes = [1, 3];
        let levels = [0x1111, 0x2222];
        let mut assists = Vec::new();
        let (ret, flags) = sub_47d370(0, &modes, &levels, 5, Sub47d370Flags::default(), |name| {
            assists.push(name.to_string());
            if name == "ASSISTS_BUTTON" {
                0xB1
            } else {
                0xA5
            }
        });
        assert_eq!(ret, 0);
        assert_eq!(flags.main_location_button, 1);
        assert_eq!(flags.main_location_cascade, 0x81);
        assert_eq!(flags.main_opponent_button, 1);
        assert_eq!(flags.main_opponent_cascade, 0x81);
        assert_eq!(flags.assists_button, 0xB1);
        assert_eq!(flags.assists, 0xA5);
        assert_eq!(assists, vec!["ASSISTS_BUTTON", "ASSISTS"]);

        // mode 3 with word != 0: buttons clear bit 0, cascades &= 0x7E.
        let (_, flags) = sub_47d370(
            1,
            &modes,
            &levels,
            7,
            Sub47d370Flags {
                main_location_button: 0xFF,
                main_location_cascade: 0xFF,
                main_opponent_button: 0xFF,
                main_opponent_cascade: 0xFF,
                assists_button: 0,
                assists: 0,
            },
            |_| 0,
        );
        assert_eq!(flags.main_location_button, 0xFE);
        assert_eq!(flags.main_location_cascade, 0x7E);
        assert_eq!(flags.main_opponent_button, 0xFE);
        assert_eq!(flags.main_opponent_cascade, 0x7E);

        // mode 3 with word == 0: buttons get bit 0 back, cascades get 0x7F.
        let (_, flags) = sub_47d370(
            1,
            &modes,
            &levels,
            0,
            Sub47d370Flags {
                main_location_button: 0xFF,
                main_location_cascade: 0xFF,
                main_opponent_button: 0xFF,
                main_opponent_cascade: 0xFF,
                assists_button: 0,
                assists: 0,
            },
            |_| 0,
        );
        assert_eq!(flags.main_location_button, 0xFF);
        assert_eq!(flags.main_location_cascade, 0x7F);
        assert_eq!(flags.main_opponent_button, 0xFF);
        assert_eq!(flags.main_opponent_cascade, 0x7F);
    }

    #[test]
    fn r644_u0_421550_dump_code_oracle_modes() {
        // Round644 observed-state oracle: Unicorn ran 0x00421550 from all 7
        // dumps with recording stubs for 0x4216E0 / 0x530080 (returns
        // 0x2000+id) / 0x481A00 (returns 0x777), and the dump's
        // mciSendStringA IAT slot.  All seven dumps agreed: init x1,
        // 0x5CEA60:=1, mci "set cdaudio door open" (ecx=1) x1 and the four
        // dispatch variants below; mode 1/4/-1 are byte-identical.
        let cases: [(i32, u32, u32, u32, u32, Option<u32>, &[u32], u32); 5] = [
            (
                0,
                0x20E0,
                0x0059_2288,
                0x22A1,
                0x22A0,
                Some(0x0042_0E90),
                &[0xE0, 0x2A1, 0x2A0],
                0x777,
            ),
            (
                1,
                0x20E0,
                0x0059_2289,
                0x22A0,
                0x22A1,
                Some(0x0042_1130),
                &[0xE0, 0x2A0, 0x2A1],
                0x777,
            ),
            (2, 0x20E2, 0x20E0, 0, 0, None, &[0xE2, 0xE0], 0x20E0),
            (3, 0x20E1, 0x20E0, 0, 0, None, &[0xE1, 0xE0], 0x20E0),
            (
                4,
                0x20E0,
                0x0059_2289,
                0x22A0,
                0x22A1,
                Some(0x0042_1130),
                &[0xE0, 0x2A0, 0x2A1],
                0x777,
            ),
        ];
        for (mode, low, high, a0, a4, callback, ids, want_ret) in cases {
            let mut state = Sub421xState::default();
            let mut init_calls = 0;
            let mut text_calls = Vec::new();
            let mut mci_calls = Vec::new();
            let mut scheduled = Vec::new();
            let ret = sub_421550(
                mode,
                &mut state,
                || init_calls += 1,
                |cmd, a, b, c| {
                    mci_calls.push((cmd.to_string(), a, b, c));
                    0
                },
                |id| {
                    text_calls.push(id);
                    0x2000 + id as i32
                },
                |call| {
                    scheduled.push(call.words);
                    0x777
                },
            );
            assert_eq!(ret as u32, want_ret, "mode {mode}");
            assert_eq!(init_calls, 1, "mode {mode}");
            assert!(state.active, "mode {mode}");
            assert_eq!(state.qword_low as u32, low, "mode {mode}");
            assert_eq!(state.qword_high as u32, high, "mode {mode}");
            assert_eq!(state.dword_a0 as u32, a0, "mode {mode}");
            assert_eq!(state.dword_a4 as u32, a4, "mode {mode}");
            assert_eq!(text_calls, ids.to_vec(), "mode {mode}");
            assert_eq!(
                mci_calls,
                vec![("set cdaudio door open".to_string(), 0, 0, 0)],
                "mode {mode}"
            );
            match callback {
                Some(cb) => assert_eq!(
                    scheduled,
                    vec![[2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, cb as i32]],
                    "mode {mode}"
                ),
                None => assert!(scheduled.is_empty(), "mode {mode}"),
            }
        }
    }
}
