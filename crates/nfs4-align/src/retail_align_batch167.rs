//! Alignment batch 167: untouched retail 4.50 functions in `0x00401000..0x00480000`.
//!
//! Each item is a deterministic, safe Rust re-expression of one Hex-Rays function
//! from `re/decompiled/all/`.  Tests pin the decompiler literals, and where the
//! snapshot already has the address, the values read from
//! `build/rdc/pairfinal.full.bin`.
#![allow(dead_code)]

use nfs4_engine::retail_math::retail_dot3;

/// `sub_401300`: racer state gate around `*(u32 *)(a1 + 1464)`.
/// State `2` is only left when `(*(u8 *)(a1 + 1448) & 1) == 0`; in that case the
/// function stores `1` and returns true.  Every other incoming state is first
/// rewritten to `1`; a set flag then stores `2` and returns false, otherwise
/// the `sub_5191E0(a2, *(u32 *)a1) == 0` outcome is returned.
pub fn sub_401300_transition(
    state: &mut u32,
    flag_1448_bit0: bool,
    sub_5191e0_is_zero: bool,
) -> bool {
    if *state == 2 {
        if flag_1448_bit0 {
            return false;
        }
        *state = 1;
        return true;
    }
    *state = 1;
    if flag_1448_bit0 {
        *state = 2;
        return false;
    }
    sub_5191e0_is_zero
}

/// Output globals written by `sub_401810`.
#[derive(Debug, PartialEq)]
pub struct Sub401810Outputs {
    pub dword_5cb414: bool,
    pub dword_5cb418: bool,
    pub dword_5cb41c: i32,
    pub dword_5cb424: bool,
    pub dword_5cb420: u32,
}

/// `sub_401810`: derive the five HUD/aim globals from racer fields.
/// `field_1084` is the float at `racer+1084`; `flags_504`, `field_1364`,
/// `flags_1449` belong to the same `result[364]` sub-object.  `field_369` is
/// the dword at `+1476` of the inner object (`v5`) and of the racer (`v6`).
pub fn sub_401810_update(
    field_1084: f32,
    flags_504: u8,
    field_1364: u32,
    flags_1449: u8,
    sub_41c9c0_result: i32,
    inner_field_1476: i32,
    self_field_1476: i32,
    dword_7c4cf0_nonzero: bool,
) -> Sub401810Outputs {
    let dword_5cb414 = field_1084 > 0.0;
    let dword_5cb418 = if flags_504 & 4 != 0 {
        field_1364 == 0
    } else {
        flags_1449 & 2 == 0
    };
    let mut dword_5cb41c = sub_41c9c0_result;
    if dword_7c4cf0_nonzero {
        dword_5cb41c = dword_5cb41c.wrapping_neg();
    }
    let dword_5cb424 = dword_5cb418 ^ (dword_5cb41c >= 0);
    let dword_5cb420 = if inner_field_1476 >= self_field_1476 {
        if inner_field_1476 == self_field_1476 {
            1
        } else {
            2
        }
    } else {
        0
    };
    Sub401810Outputs {
        dword_5cb414,
        dword_5cb418,
        dword_5cb41c,
        dword_5cb424,
        dword_5cb420,
    }
}

/// Counters touched by `sub_401BF0` (all inside the object at `*(a1 + 1460)`).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub401bf0Counters {
    pub field_0: i32,
    pub max_6: i32,
    pub counter_10: u32,
    pub field_25: i32,
}

/// `sub_401BF0`: only when `v5[15] == 0` increment `v5[10]`, raise `v5[6]` to
/// at least `(int)value_44`, then clear `v5[0]` and `v5[25]`.
pub fn sub_401bf0_advance(field_15: i32, value_44: f32, counters: &mut Sub401bf0Counters) -> bool {
    if field_15 != 0 {
        return false;
    }
    counters.counter_10 = counters.counter_10.wrapping_add(1);
    let candidate = value_44 as i32;
    if candidate > counters.max_6 {
        counters.max_6 = candidate;
    }
    counters.field_0 = 0;
    counters.field_25 = 0;
    true
}

/// `sub_403220`: `(dword_7C4CF0 != (sub_41C9C0(...) >= 0)) ? flags&2 : !(flags&2)`.
pub fn sub_403220_same_side(
    dword_7c4cf0: i32,
    sub_41c9c0_nonnegative: bool,
    flags_1449: u8,
) -> bool {
    let side = flags_1449 & 2 != 0;
    if dword_7c4cf0 != i32::from(sub_41c9c0_nonnegative) {
        side
    } else {
        !side
    }
}

/// One racer entry consumed by `sub_403A30`.
#[derive(Clone, Copy, Debug)]
pub struct Sub403a30Racer {
    pub flags_504: u8,
    pub state_684: u32,
    pub distance: i32,
}

/// `sub_403A30`: first clears `flags_1733 & ~2`; every racer that is not in the
/// `(flags_504 & 1) && (state_684 == 3 || state_684 == 4)` skip set with
/// `|distance| < 65` sets bit 1 (`2`) again.
pub fn sub_403a30_proximity(racers: &[Sub403a30Racer]) -> bool {
    let mut flagged = false;
    for racer in racers {
        let skipped = racer.flags_504 & 1 != 0 && (racer.state_684 == 3 || racer.state_684 == 4);
        if skipped {
            continue;
        }
        if racer.distance.unsigned_abs() < 65 {
            flagged = true;
        }
    }
    flagged
}

/// `sub_40AB50`: gate around the `field_428` float.  Modes 2/1 require the raw
/// float bits to be at least `1097859072` (`0x41700000` = 15.0f) or `1092616192`
/// (`0x41200000` = 10.0f); a value above `5.0` contributes its truncated integer
/// part, otherwise the `(tick >> 5) & 7 == 0` lane can contribute `1`.  Only
/// when the result is non-zero is `field_2052` multiplied by `1.85`.
pub fn sub_40ab50_gate(
    enabled_424: bool,
    mode_7c4d10: u32,
    field_428: f32,
    sub_40a140_is_zero: bool,
    dword_853b5c: u32,
    field_2052: &mut f32,
) -> bool {
    if !enabled_424 {
        return false;
    }
    let raw_bits = field_428.to_bits() as i32;
    if mode_7c4d10 == 2 && raw_bits < 1097859072 {
        return false;
    }
    if mode_7c4d10 == 1 && raw_bits < 1092616192 {
        return false;
    }
    let mut value: i32 = if field_428 > 5.0 { field_428 as i32 } else { 0 };
    if sub_40a140_is_zero {
        value |= i32::from((dword_853b5c >> 5) & 7 == 0);
    }
    if value == 0 {
        return false;
    }
    *field_2052 = (f64::from(*field_2052) * 1.85_f64) as f32;
    true
}

/// One racer entry consumed by `sub_40C0A0`.
#[derive(Clone, Copy, Debug)]
pub struct Sub40c0a0Racer {
    pub flags_504: u8,
    pub state_684: u32,
    pub field_676: u32,
    pub field_248: u32,
}

/// `sub_40C0A0`: pick the eligible racer with the smallest `field_676`
/// (initial best `10000`, strict `<`); ineligible are `(flags_504 & 1)` racers
/// whose state is 3 or 4.  Returns the index, or `None` when no candidate is
/// below `10000`.
pub fn sub_40c0a0_select(racers: &[Sub40c0a0Racer]) -> Option<usize> {
    let mut selected = None;
    let mut best = 10000_u32;
    for (index, racer) in racers.iter().enumerate() {
        let skipped = racer.flags_504 & 1 != 0 && (racer.state_684 == 3 || racer.state_684 == 4);
        if !skipped && racer.field_676 < best {
            selected = Some(index);
            best = racer.field_676;
        }
    }
    selected
}

/// `sub_40C0A0` lap step: once `dword_853B64 + 640 < dword_853B5C`, the chosen
/// racer's `field_248` becomes its previous lap.  The decompiler keeps the
/// negative case (`dword_65A9D0 + field - 1`) as a separate branch.
pub fn sub_40c0a0_previous_lap(field_248: u32, total_laps: u32, near_finish: bool) -> u32 {
    if !near_finish {
        return field_248;
    }
    let current = field_248 as i32;
    let previous = if current - 1 >= 0 {
        current - 1
    } else {
        total_laps as i32 + current - 1
    };
    previous as u32
}

/// `sub_40C2B0`: call gate requiring `(flags_1732 & 0x10) != 0`, no racer at
/// `field_1456`, a non-null `field_1768`, and a non-zero `sub_401530` result.
pub fn sub_40c2b0_calls(
    flags_1732: u8,
    field_1456: u32,
    field_1768: u32,
    sub_401530_nonzero: bool,
) -> bool {
    flags_1732 & 0x10 != 0 && field_1456 == 0 && field_1768 != 0 && sub_401530_nonzero
}

/// `sub_40CC60`: clears bit 2 of `flags_1448`, sets `byte_4 = 1`, decrements
/// `dword_5CCA3C` (wrapping) and reports which of the two follow-up calls
/// `flags_504 & 0x10` / `& 0x20` are selected.
pub fn sub_40cc60_apply(
    flags_1448: &mut u8,
    byte_4: &mut u8,
    dword_5cca3c: &mut u32,
    flags_504: u8,
) -> (bool, bool) {
    *flags_1448 &= !4;
    *byte_4 = 1;
    *dword_5cca3c = dword_5cca3c.wrapping_sub(1);
    (flags_504 & 0x10 != 0, flags_504 & 0x20 != 0)
}

/// Follow-up selected by `sub_40CCC0`.
#[derive(Debug, PartialEq)]
pub enum Sub40ccc0Action {
    CallNoArgument,
    CallWithArgument,
    Nothing,
}

/// `sub_40CCC0`: `flags_504 & 0x10` first selects the no-argument call, else
/// `flags_504 & 0x20` selects the call with `a1`.
pub fn sub_40ccc0_action(flags_504: u8) -> Sub40ccc0Action {
    if flags_504 & 0x10 != 0 {
        Sub40ccc0Action::CallNoArgument
    } else if flags_504 & 0x20 != 0 {
        Sub40ccc0Action::CallWithArgument
    } else {
        Sub40ccc0Action::Nothing
    }
}

/// `sub_410290`: `flags_1450` bit 0 is cleared and immediately set again, so it
/// ends set.  The two branches (`sub_473030() == 0` and `field_536[16] == 42`)
/// only re-set that same bit; returns whether the `42` branch was taken.
pub fn sub_410290_flags(
    flags_1450: &mut u8,
    field_536_state: u32,
    sub_473030_is_zero: bool,
) -> bool {
    *flags_1450 &= !1;
    *flags_1450 |= 1;
    if sub_473030_is_zero {
        *flags_1450 |= 1;
    }
    field_536_state == 42
}

/// `sub_411190`: truncate the `field_2072 - sub_41C590(...)` difference to an
/// integer, take its absolute value in `f32`, and when its bits exceed
/// `0x40A00000` (5.0f) scale `field_2052` by `1.0 - |diff| * 0.005f32`
/// (`flt_591800` bits `0x3BA3D70A`), flooring it at `1096192780` bits
/// (`0x4156930C`).
pub fn sub_411190_damage(diff_2072: f32, field_2052: f32) -> f32 {
    let magnitude = (diff_2072 as i32 as f32).abs();
    let mut result = field_2052;
    if magnitude.to_bits() > 1084227584 {
        result = ((1.0_f64 - f64::from(magnitude) * f64::from(0.005_f32)) * f64::from(field_2052))
            as f32;
        if (result.to_bits() as i32) < 1096192780 {
            result = f32::from_bits(1096192780);
        }
    }
    result
}

/// `sub_418CE0`: start `field_2052` at `1096192780` bits (`0x4156930C`), lower
/// it to `sub_4180F0` when that is smaller, then XOR `0x80` into byte `2055`
/// for a non-zero `dword_7C4CF0` and again for `flags_1449 & 2`.
pub fn sub_418ce0_apply(
    sub_4180f0_result: f32,
    dword_7c4cf0_nonzero: bool,
    flags_1449: u8,
    byte_2055: &mut u8,
) -> f32 {
    let mut value = f32::from_bits(1096192780);
    if f64::from(value) > f64::from(sub_4180f0_result) {
        value = sub_4180f0_result;
    }
    if dword_7c4cf0_nonzero {
        *byte_2055 ^= 0x80;
    }
    if flags_1449 & 2 != 0 {
        *byte_2055 ^= 0x80;
    }
    value
}

/// Inputs of `sub_41B6D0` after its helper calls returned `node` and the
/// 84-byte node row position.
#[derive(Clone, Copy, Debug)]
pub struct Sub41b6d0Inputs {
    pub node: i32,
    pub node_position: [f32; 3],
    pub orientation: [f32; 3],
    pub racer_position: [f32; 3],
    pub scale_522: f32,
    pub game_selector_is_10: bool,
}

/// `sub_41B6D0`: node position + orientation * scale - racer position.
/// For node indices 517..=527 with `dword_7C4CE4 == 10` and a negative scale
/// the scale is shifted by `-10.0`.
pub fn sub_41b6d0_position(
    node: i32,
    node_position: [f32; 3],
    orientation: [f32; 3],
    racer_position: [f32; 3],
    scale_522: f32,
    game_selector_is_10: bool,
) -> [f32; 3] {
    let shift = if node < 528 && node > 516 && game_selector_is_10 && scale_522 < 0.0 {
        -10.0_f32
    } else {
        0.0_f32
    };
    let scale = f64::from(scale_522) + f64::from(shift);
    let x_offset = (f64::from(orientation[0]) * scale) as f32;
    let y_offset = (f64::from(orientation[1]) * scale) as f32;
    let z_offset = (f64::from(orientation[2]) * scale) as f32;
    [
        (node_position[0] + x_offset) - racer_position[0],
        (node_position[1] + y_offset) - racer_position[1],
        (node_position[2] + z_offset) - racer_position[2],
    ]
}

/// Input-struct wrapper around `sub_41b6d0_position`.
pub fn sub_41b6d0_position_from_inputs(inputs: &Sub41b6d0Inputs) -> [f32; 3] {
    sub_41b6d0_position(
        inputs.node,
        inputs.node_position,
        inputs.orientation,
        inputs.racer_position,
        inputs.scale_522,
        inputs.game_selector_is_10,
    )
}

/// `sub_41F170`: when `flags & 1` is set the decompiler swaps `a5[3]`/`a5[6]`
/// and negates the new `a5[6]` (likewise 4/7 and 5/8); returns 1.
pub fn sub_41f170_apply(a5: &mut [i32; 9], flags: u8) -> bool {
    if flags & 1 != 0 {
        let old = *a5;
        for lane in 0..3 {
            a5[3 + lane] = old[6 + lane];
            a5[6 + lane] = old[3 + lane].wrapping_neg();
        }
    }
    true
}

/// `sub_420900`'s persistent deck: `dword_5CEA4C` is `remaining`, `dword_5CEA50`
/// is the remembered size, and `dword_5CE8C0` holds `slots[0..remaining]`.
#[derive(Clone, Debug, Default)]
pub struct Sub420900Deck {
    pub size: u32,
    pub remaining: u32,
    pub slots: Vec<u32>,
}

impl Sub420900Deck {
    /// One `sub_420900` draw.  A zero `remaining` or a changed `new_size`
    /// refills the slots with `1..=new_size` and restores `remaining`.  The
    /// returned card is removed from its slot, the tail shifts left, and the
    /// card is appended at `remaining - 1` (the old last slot).
    pub fn draw(&mut self, new_size: u32, random: u32) -> Option<u32> {
        let mut count = self.remaining;
        if self.remaining == 0 || new_size != self.size {
            self.size = new_size;
            self.slots = (1..=new_size).collect();
            count = new_size;
        }
        self.remaining = count;
        if self.remaining == 0 {
            return None;
        }
        let length = self.remaining as usize;
        let index = (random as usize) % length;
        let picked = self.slots[index];
        for slot in index..length - 1 {
            self.slots[slot] = self.slots[slot + 1];
        }
        self.slots[length - 1] = picked;
        self.remaining = self.remaining.wrapping_sub(1);
        Some(picked)
    }
}

/// Standalone entry point for `sub_420900`: one `draw` step on `Sub420900Deck`.
pub fn sub_420900_draw(deck: &mut Sub420900Deck, new_size: u32, random: u32) -> Option<u32> {
    deck.draw(new_size, random)
}

/// `sub_427710`: the `field_2568` tick counter.  A forced zero or a
/// non-negative dot-product clears it; otherwise, when the three blockers are
/// clear, it increments and reports a call when it is in `64..148` and a
/// multiple of 32.
pub fn sub_427710_tick(
    force_zero: bool,
    dot_nonnegative: bool,
    blockers_clear: bool,
    counter_2568: &mut u32,
) -> bool {
    if force_zero || dot_nonnegative {
        *counter_2568 = 0;
        return false;
    }
    if !blockers_clear {
        return false;
    }
    *counter_2568 = counter_2568.wrapping_add(1);
    let value = *counter_2568;
    (64..148).contains(&value) && value & 0x1F == 0
}

/// `sub_42CDF0`: release selector slot `result`.  Only does work when
/// `dword_5AEBF4 != 0`, `result != -1` and `dword_5CF1F4[2*result] != -1`;
/// both selector words become `-1`, `dword_5CF090` is decremented (wrapping)
/// and `result` is returned.
pub fn sub_42cdf0_release(
    active: bool,
    result: i32,
    slot_primary: &mut i32,
    slot_secondary: &mut [i32],
    count: &mut u32,
) -> i32 {
    if active && result != -1 && *slot_primary != -1 {
        *slot_primary = -1;
        slot_secondary[0] = -1;
        *count = count.wrapping_sub(1);
    }
    result
}

/// `sub_42DDD0` brightness ramp: `127 * (threshold - a5) / threshold`, clipped
/// to `127`; threshold is `10000` when `dword_7C4BE4 != 0`, otherwise `5625`.
pub fn sub_42ddd0_intensity(dual_mode: bool, a5: i32) -> i32 {
    let threshold: i32 = if dual_mode { 10000 } else { 5625 };
    let value = if threshold <= a5 {
        0
    } else {
        127 * (threshold - a5) / threshold
    };
    value.min(127)
}

/// `sub_42DDD0`'s `(a3 * a4) >> 16` extent (the `__CFSHL__` form is signed
/// arithmetic shift right by 16).
pub fn sub_42ddd0_extent(a3: i32, a4: i32) -> i32 {
    a3.wrapping_mul(a4) >> 16
}

/// Bump allocator state for `sub_439020`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub439020Allocator {
    pub cursor: u32,
    pub base: u32,
    pub limit: u32,
}

/// `sub_439020`: hand out the current cursor, advance it to
/// `(cursor + size + 31) & !31`, and report whether the used span from `base`
/// is still `<= limit`.  The caller-facing allocation start is returned too.
pub fn sub_439020_bump(allocator: &mut Sub439020Allocator, size: u32, out_start: &mut u32) -> bool {
    *out_start = allocator.cursor;
    let advanced = allocator.cursor.wrapping_add(size).wrapping_add(31);
    allocator.cursor = advanced & !31;
    allocator.cursor.wrapping_sub(allocator.base) <= allocator.limit
}

/// `sub_4399D0`: `dot(normal, point - base)` (decompiled as the two float
/// triples) decides which face code (`+80` or `+81`) must equal `2`.
pub fn sub_4399d0_visible(
    base: [f32; 3],
    normal: [f32; 3],
    point: [f32; 3],
    front_code: u8,
    back_code: u8,
) -> bool {
    let delta = [point[0] - base[0], point[1] - base[1], point[2] - base[2]];
    if retail_dot3(normal, delta) <= 0.0 {
        front_code == 2
    } else {
        back_code == 2
    }
}

/// `sub_440770`: initialize `[a1+59, a1+60, a1+61]` to `[-2.5, 1.324, -2.5]`
/// and clamp them against `0.5` (`flt_592AD6`) minus/plus the parent values at
/// `+144/+148/+152`.  The decompiled final store is to `a1[59]`, not `a1[61]`,
/// so the returned third lane remains the initial `-2.5`.
pub fn sub_440770_clip(parent: [f32; 3]) -> [f32; 3] {
    let mut out = [-2.5_f32, 1.324_f32, -2.5_f32];
    let low = 0.5_f32 - parent[0];
    if out[0] < low {
        out[0] = low;
    }
    let high = parent[1] + 0.5_f32;
    if out[1] > high {
        out[1] = high;
    }
    let last = 0.5_f32 - parent[2];
    if out[2] < last {
        out[2] = last;
    }
    out[0] = out[2];
    out[2] = -2.5;
    out
}

/// `sub_44FE60`: expired when the name is absent/empty, otherwise
/// `(i16)sub_49F240() <= sub_460990() - 94`.
pub fn sub_44fe60_expired(empty_or_null: bool, sub_460990: i32, sub_49f240: i32) -> bool {
    if empty_or_null {
        return true;
    }
    (sub_49f240 as i16 as i32) <= sub_460990.wrapping_sub(94)
}

/// `sub_453310`: only consumes the trailing 2 bytes when the first read
/// returned 1 with the `0x50` (80) tag and the 80-byte payload read returned 1.
/// The function itself always returns 0.
pub fn sub_453310_consumes_trailer(tag_ok: bool, tag: u16, payload_ok: bool) -> bool {
    tag_ok && tag == 80 && payload_ok
}

/// Counters used by `sub_459E10`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub459e10Counters {
    pub dword_6813ac: u32,
    pub dword_6813bc: u32,
    pub dword_6813b0: u32,
    pub dword_6813b4: u32,
}

/// `sub_459E10`: increment `6813AC`, return old `6813BC` and post-increment it.
/// Only when `6813AC` is even does `6813B0` get incremented; if that is also
/// even, `6813B4` increments and the `sub_5469D0` call is reported.
pub fn sub_459e10_step(counters: &mut Sub459e10Counters) -> (u32, bool) {
    counters.dword_6813ac = counters.dword_6813ac.wrapping_add(1);
    let old_b = counters.dword_6813bc;
    counters.dword_6813bc = counters.dword_6813bc.wrapping_add(1);
    if counters.dword_6813ac & 1 == 0 {
        counters.dword_6813b0 = counters.dword_6813b0.wrapping_add(1);
        if counters.dword_6813b0 & 1 == 0 {
            counters.dword_6813b4 = counters.dword_6813b4.wrapping_add(1);
            return (old_b, true);
        }
    }
    (old_b, false)
}

/// `sub_45D610`: probe up to 33 times (`i = 32..=0`) and stop at the first
/// zero; `v4` is set after any non-zero probe, so only a non-zero first probe
/// leaves `v4 != 0` and selects `sub_45B4C0`.
pub fn sub_45d610_needs_resolve(probe: impl FnMut() -> bool) -> (bool, u32) {
    let mut probe = probe;
    let mut resolved = false;
    let mut attempts = 0;
    for _ in 0..33 {
        attempts += 1;
        if !probe() {
            break;
        }
        resolved = true;
    }
    (resolved, attempts)
}

/// Shared `a2 == 9 && field_92 != 0` gate of `sub_463530`, `sub_464180` and
/// `sub_4663D0`, which clears `field_276` and returns 1.
fn sub_463530_core(a2: i32, field_92: u32, field_276: &mut u32) -> bool {
    if a2 == 9 && field_92 != 0 {
        *field_276 = 0;
        true
    } else {
        false
    }
}

/// `sub_463530`: reset `field_276` on `a2 == 9` with a non-zero `field_92`;
/// otherwise returns 1 untouched.
pub fn sub_463530_reset(a2: i32, field_92: u32, field_276: &mut u32) -> bool {
    sub_463530_core(a2, field_92, field_276)
}

/// `sub_464180`: same reset as `sub_463530` plus the `sub_5413D0` call.
pub fn sub_464180_reset(a2: i32, field_92: u32, field_276: &mut u32) -> bool {
    sub_463530_core(a2, field_92, field_276)
}

/// `sub_4663D0`: same reset as `sub_463530`.
pub fn sub_4663d0_reset(a2: i32, field_92: u32, field_276: &mut u32) -> bool {
    sub_463530_core(a2, field_92, field_276)
}

/// `sub_465110`: set bit 7 (`0x80`) of the `+8` flag byte on `dword_5B2740` and
/// `dword_5B275C`.  When `word_118 != 0` clear it again on `dword_5B275C` and,
/// if the high 16 bits of `dword_5B2778+116` (`v5`) is non-zero, call
/// `sub_464C40(dword_5B275C, v5 - 1, 1)`; otherwise clear bit 7 on
/// `dword_5B2740`.
pub fn sub_465110_update(
    v5: i32,
    word_118: u16,
    flags_2740: &mut u8,
    flags_275c: &mut u8,
) -> Option<(i32, i32)> {
    *flags_2740 |= 0x80;
    *flags_275c |= 0x80;
    if word_118 != 0 {
        *flags_275c &= !0x80;
        if v5 == 0 {
            return None;
        }
        Some((v5 - 1, 1))
    } else {
        *flags_2740 &= !0x80;
        None
    }
}

/// Bitfields decoded by `sub_466E90` from `v7[3]` and `v7[1]`.
#[derive(Debug, PartialEq)]
pub struct Sub466e90Fields {
    pub mask_12_bit: u32,
    pub page_12_bit: u32,
    pub signed_low16: i32,
    pub high16: i32,
}

/// `sub_466E90`: decode the five dwords stored per `"xs%02d"` slot:
/// `v7[3] & 0xFFF`, `(16 * v7[3]) >> 20`, `*(int *)((char *)v7 + 2) >> 16`
/// and `v7[1] >> 16`.
pub fn sub_466e90_decode(v7_3: u32, v7_1: i32) -> Sub466e90Fields {
    Sub466e90Fields {
        mask_12_bit: v7_3 & 0xFFF,
        page_12_bit: 16_u32.wrapping_mul(v7_3) >> 20,
        signed_low16: (v7_1 as u32 & 0xFFFF) as u16 as i16 as i32,
        high16: v7_1 >> 16,
    }
}

/// Byte offset of the `sub_466E90` slot `index`: the loop writes 16 slots at
/// `28 * i` from `unk_683448`, then the tail slot lands at `unk_683608`
/// (`= 448 = 16 * 28`).
pub fn sub_466e90_slot_offset(index: u32) -> u32 {
    index * 28
}

/// `sub_468580`: the two dwords derived from the 70-dword table row:
/// `dword_821B30 = (slot10 >> 16) / 2 + (int)(*(int *)(&slot9 + 2) >> 16)` and
/// `dword_821B34 = (*(int *)(&slot10 + 2) >> 16) / 2 + SHIWORD(slot9)`.
/// The out-of-range index leaves the globals untouched (`None`).
pub fn sub_468580_offsets(
    count: i32,
    index: i32,
    slot9: u32,
    slot10: u32,
    slot11: u32,
) -> Option<(i32, i32)> {
    if index < 0 || index >= count {
        return None;
    }
    let low = |value: u32| (value as u16 as i16) as i64;
    let high = |value: u32| ((value >> 16) as u16 as i16) as i64;
    let first = (slot10 >> 16) as i64 / 2 + low(slot10);
    let second = low(slot11) / 2 + high(slot9);
    Some((first as i32, second as i32))
}

/// Row offsets written by `sub_469840`.
#[derive(Debug, PartialEq)]
pub struct Sub469840Offsets {
    pub at_687b8c_words: u32,
    pub at_687b94_words: u32,
    pub at_687b90_bytes: u32,
    pub wide_row: bool,
}

/// `sub_469840`: only active when `dword_5B2B94 == 1`.  With bytes
/// `b3..b0` of `x`, the three `>> 11` products select 32-word rows at
/// `687B8C`/`687B94`; the third row at `687B90` uses 64-byte steps when
/// `dword_5C3930 == 15` and 128-byte steps otherwise.
pub fn sub_469840_offsets(gate: bool, x: u32, selector_is_15: bool) -> Option<Sub469840Offsets> {
    if !gate {
        return None;
    }
    let b3 = x >> 24;
    let b2 = (x >> 16) & 0xFF;
    let b1 = (x >> 8) & 0xFF;
    let b0 = x & 0xFF;
    let first = (b3 * b0) >> 11;
    let second = (b3 * b2) >> 11;
    let third = (b3 * b1) >> 11;
    let row_bytes = if selector_is_15 {
        third << 6
    } else {
        third << 7
    };
    Some(Sub469840Offsets {
        at_687b8c_words: first * 32,
        at_687b94_words: second * 32,
        at_687b90_bytes: row_bytes,
        wide_row: !selector_is_15,
    })
}

/// Handler family chosen by `sub_46C820` from `dword_8287C0`.
#[derive(Debug, PartialEq)]
pub enum Sub46c820Family {
    Bit8,
    Bit1,
    Default,
}

/// `sub_46C820`: first `mask & 8`, else `mask & 1`, else the default family.
pub fn sub_46c820_select(mask: u32) -> Sub46c820Family {
    if mask & 8 != 0 {
        Sub46c820Family::Bit8
    } else if mask & 1 != 0 {
        Sub46c820Family::Bit1
    } else {
        Sub46c820Family::Default
    }
}

/// `sub_46CE10`: the order of the indirect calls it performs.  `9E7FDC` is
/// called twice with argument 2; `9E7FF0` only for non-zero `a2`, `9E7FE0`
/// only for non-zero `a1`; `9E8010` only when `dword_8287C0 & 1 == 0`.
pub fn sub_46ce10_call_plan(
    a1_nonzero: bool,
    a2_nonzero: bool,
    mask_8287c0: u32,
) -> Vec<&'static str> {
    let mut calls = vec!["9E7FDC(2)"];
    if a2_nonzero {
        calls.push("9E7FF0");
    }
    calls.push("46CA20");
    if a1_nonzero {
        calls.push("9E7FE0");
    }
    calls.push("9E7FDC(2)");
    if mask_8287c0 & 1 == 0 {
        calls.push("9E8010");
    }
    calls
}

/// `sub_46F5E0` literal `dword_5B2C44 = -126570751`.
pub const SUB_46F5E0_MIX_CONSTANT: u32 = 0xF874AF01;

/// `sub_46F5E0` after `sub_46F5A0(a1, 3*a1)` has written
/// `dword_5B2C48 = a1 | 1`: seven 32-bit multiplies by the seed feed the
/// `(unsigned __int16)` inner product, which is multiplied by the seed once
/// more, stored in `dword_689DBC`, and returned as `(v1 & 0xFFFF00) >> 8`.
/// The eighth multiply yields the new low-16 `dword_5B2C44`.
pub fn sub_46f5e0_run(a1: u32) -> (u32, u32, u32) {
    let seed = a1 | 1;
    let mut inner = SUB_46F5E0_MIX_CONSTANT;
    for _ in 0..7 {
        inner = inner.wrapping_mul(seed);
    }
    let inner16 = u32::from(inner as u16);
    let v1 = seed.wrapping_mul(inner16);
    let next = inner.wrapping_mul(seed);
    let new_5b2c44 = u32::from(next as u16);
    (v1, new_5b2c44, (v1 & 0xFFFF00) >> 8)
}

/// `sub_471760`: when all four `dword_7C3C98..A4` are zero, set the first to
/// `1` and report whether `sub_541800` is called (`dword_729284 == 0`).
pub fn sub_471760_init(flags: &mut [u32; 4], dword_729284: u32) -> bool {
    if flags.iter().all(|&value| value == 0) {
        flags[0] = 1;
        dword_729284 == 0
    } else {
        false
    }
}

/// `sub_472590` lookup result class.
#[derive(Debug, PartialEq)]
pub enum Sub472590Class {
    TableSlot(i32),
    SharedBlock,
    RecordPlus16(i32),
}

/// `sub_472590`: 500..=599 indexes `dword_5B26C4[a1]`; 50..=499 returns the
/// shared `&unk_5B2E28`; everything else returns `sub_4734F0(a1) + 16`.
pub fn sub_472590_class(a1: i32) -> Sub472590Class {
    if (500..=599).contains(&a1) {
        Sub472590Class::TableSlot(a1)
    } else if (50..=499).contains(&a1) {
        Sub472590Class::SharedBlock
    } else {
        Sub472590Class::RecordPlus16(a1)
    }
}

/// `sub_4729A0`: 0 when `sub_472EA0() != 0`, else `field_888 & 0x20`.
pub fn sub_4729a0_flag(blocked: bool, field_888: u32) -> u32 {
    if blocked {
        0
    } else {
        field_888 & 0x20
    }
}

/// `sub_472F40`: the guarded switch with mode `a2` and state word `v2`.
/// Modes 0/1/4/5 produce `v7 = 1`, modes 2/3/6/10..=18 produce `v7 = 0`,
/// modes 7/8/9 always return false, every other mode uses `v7 = 0`.
/// States 11/20/21/32 return `v7 == 0`, states 12/22 return `v7 != 0`, and
/// every other state returns true.
pub fn sub_472f40_allows(a2: i32, v2: u32) -> bool {
    let v7 = match a2 {
        0 | 1 | 4 | 5 => 1,
        7 | 8 | 9 => return false,
        2 | 3 | 6 | 10..=18 => 0,
        _ => 0,
    };
    match v2 {
        11 | 20 | 21 | 32 => v7 == 0,
        12 | 22 => v7 != 0,
        _ => true,
    }
}

/// `sub_473580` result class.
#[derive(Debug, PartialEq)]
pub enum Sub473580Class {
    MissingRecord,
    IndexedEntry,
    EmptyEntry,
}

/// `sub_473580`: missing `sub_4734F0(a1)` gives `&unk_5944EA`; otherwise the
/// signed word at record `+2` minus one compared `>= a2` gives
/// `sub_4735D0(a1)` else `&unk_5944EB`.
pub fn sub_473580_class(lookup_present: bool, word_at_2: u16, a2: i32) -> Sub473580Class {
    if !lookup_present {
        Sub473580Class::MissingRecord
    } else if i32::from(word_at_2) - 1 >= a2 {
        Sub473580Class::IndexedEntry
    } else {
        Sub473580Class::EmptyEntry
    }
}

/// `sub_4737A0`: the `dword_7C480C` mask rejects specific `value` entries.
/// First requires bit 0 of `field_888`, then `(value as i32) < 50`
/// (`sub_472DE0`); when `mask != 0`, values 20/24/36/39/41/42/49 require the
/// mask bits `0x8/0x1/0x10/0x4/0x1/0x2/0x20` respectively to be clear.
pub fn sub_4737a0_allows(field_888: u32, value: u32, mask_7c480c: u32) -> bool {
    if field_888 & 1 == 0 {
        return false;
    }
    if !((value as i32) < 50) {
        return false;
    }
    if mask_7c480c != 0 {
        let blocked = match value {
            20 => mask_7c480c & 8 != 0,
            24 => mask_7c480c & 1 != 0,
            36 => mask_7c480c & 0x10 != 0,
            39 => mask_7c480c & 4 != 0,
            41 => mask_7c480c & 1 != 0,
            42 => mask_7c480c & 2 != 0,
            49 => mask_7c480c & 0x20 != 0,
            _ => false,
        };
        if blocked {
            return false;
        }
    }
    true
}

/// `sub_47A5A0`: set bit 7 and clear bit 5 of the flag byte at `+8`, then copy
/// the four dwords at `+112..+124` down to `+96..+108`.  The tail call
/// `sub_47A3F0(a1)` is not part of this pure transformation.
pub fn sub_47a5a0_prepare(flags_8: &mut u8, dst_96_108: &mut [u32; 4], src_112_124: [u32; 4]) {
    *flags_8 |= 0x80;
    *flags_8 &= !0x20;
    *dst_96_108 = src_112_124;
}

/// `sub_47EF50`: first lookup (`aAudiob`) sets bit 0 of the entry flag when
/// `dword_7C3C18 != 0`; second lookup (`aLoad`) sets `0x81` when
/// `dword_7C4BEC > 1`.  Both return booleans describing whether the entry was
/// found and modified.
pub fn sub_47ef50_flags(
    audiob_found: bool,
    dword_7c3c18_nonzero: bool,
    load_found: bool,
    dword_7c4bec_gt_1: bool,
) -> (bool, bool) {
    (
        audiob_found && dword_7c3c18_nonzero,
        load_found && dword_7c4bec_gt_1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_401300_transition_matches_state_branches() {
        let mut state = 2;
        assert!(!sub_401300_transition(&mut state, true, true));
        assert_eq!(state, 2);

        let mut state = 2;
        assert!(sub_401300_transition(&mut state, false, false));
        assert_eq!(state, 1);

        let mut state = 0;
        assert!(!sub_401300_transition(&mut state, true, false));
        assert_eq!(state, 2);

        let mut state = 7;
        assert!(sub_401300_transition(&mut state, false, true));
        assert_eq!(state, 1);

        let mut state = 7;
        assert!(!sub_401300_transition(&mut state, false, false));
        assert_eq!(state, 1);
    }

    #[test]
    fn sub_401810_update_reproduces_five_global_flags() {
        let out = sub_401810_update(0.5, 0, 0, 0, 7, 10, 5, false);
        assert_eq!(
            out,
            Sub401810Outputs {
                dword_5cb414: true,
                dword_5cb418: true,
                dword_5cb41c: 7,
                dword_5cb424: false,
                dword_5cb420: 2,
            }
        );

        let out = sub_401810_update(-1.0, 4, 0, 2, -3, -1, 0, true);
        assert!(!out.dword_5cb414);
        assert!(out.dword_5cb418);
        assert_eq!(out.dword_5cb41c, 3);
        assert!(!out.dword_5cb424);
        assert_eq!(out.dword_5cb420, 0);

        let out = sub_401810_update(1.0, 4, 9, 0, -3, 4, 4, true);
        assert!(!out.dword_5cb418);
        assert_eq!(out.dword_5cb41c, 3);
        assert!(out.dword_5cb424);
        assert_eq!(out.dword_5cb420, 1);
    }

    #[test]
    fn sub_401bf0_advance_updates_counter_and_max() {
        let mut counters = Sub401bf0Counters {
            field_0: 7,
            max_6: 10,
            counter_10: 2,
            field_25: 9,
        };
        assert!(sub_401bf0_advance(0, 12.9, &mut counters));
        assert_eq!(counters.counter_10, 3);
        assert_eq!(counters.max_6, 12);
        assert_eq!((counters.field_0, counters.field_25), (0, 0));

        let before = counters.clone();
        assert!(!sub_401bf0_advance(1, 99.0, &mut counters));
        assert_eq!(counters, before);

        let mut counters = Sub401bf0Counters {
            field_0: 1,
            max_6: -1,
            counter_10: 0,
            field_25: 1,
        };
        assert!(sub_401bf0_advance(0, -3.7, &mut counters));
        assert_eq!(counters.max_6, -1);
        assert_eq!(counters.counter_10, 1);
    }

    #[test]
    fn sub_403220_same_side_xors_side_with_flag() {
        assert!(sub_403220_same_side(0, true, 2));
        assert!(!sub_403220_same_side(0, true, 0));
        assert!(!sub_403220_same_side(1, true, 2));
        assert!(sub_403220_same_side(1, true, 0));
        assert!(!sub_403220_same_side(0, false, 2));
        assert!(sub_403220_same_side(0, false, 0));
        assert!(sub_403220_same_side(1, false, 2));
        assert!(!sub_403220_same_side(1, false, 0));
    }

    #[test]
    fn sub_403a30_proximity_skips_retired_racers_and_uses_65_cutoff() {
        assert!(!sub_403a30_proximity(&[]));
        assert!(!sub_403a30_proximity(&[Sub403a30Racer {
            flags_504: 1,
            state_684: 3,
            distance: 0,
        }]));
        assert!(sub_403a30_proximity(&[
            Sub403a30Racer {
                flags_504: 1,
                state_684: 3,
                distance: 0,
            },
            Sub403a30Racer {
                flags_504: 1,
                state_684: 5,
                distance: 64,
            }
        ]));
        assert!(sub_403a30_proximity(&[Sub403a30Racer {
            flags_504: 0,
            state_684: 0,
            distance: -64,
        }]));
        assert!(!sub_403a30_proximity(&[Sub403a30Racer {
            flags_504: 0,
            state_684: 0,
            distance: 65,
        }]));
        assert!(!sub_403a30_proximity(&[Sub403a30Racer {
            flags_504: 0,
            state_684: 0,
            distance: -65,
        }]));
    }

    #[test]
    fn sub_40ab50_gate_uses_15_and_10_thresholds_then_scales_by_1_85() {
        let mut field = 20.0_f32;
        assert!(!sub_40ab50_gate(false, 0, 20.0, false, 0, &mut field));
        assert_eq!(field.to_bits(), 20.0_f32.to_bits());

        let mut field = 20.0_f32;
        assert!(!sub_40ab50_gate(true, 2, 10.0, false, 0, &mut field));

        let mut field = 20.0_f32;
        assert!(!sub_40ab50_gate(true, 1, 9.0, false, 0, &mut field));

        // pairfinal dword_7C4D10 = 1 (10.0f threshold lane).
        let mut field = 10.0_f32;
        assert!(sub_40ab50_gate(true, 1, 10.0, false, 0, &mut field));
        assert_eq!(field, 18.5_f32);

        let mut field = 20.0_f32;
        assert!(sub_40ab50_gate(true, 2, 20.0, true, 559, &mut field));
        assert_eq!(field.to_bits(), 0x4214_0000); // 20.0 * 1.85 = 37.0

        let mut field = 4.0_f32;
        assert!(sub_40ab50_gate(true, 0, 4.0, true, 0, &mut field));
        assert_eq!(field.to_bits(), 0x40EC_CCCD); // 4.0 * 1.85 = 7.4

        let mut field = 4.0_f32;
        assert!(!sub_40ab50_gate(true, 0, 4.0, true, 32, &mut field));
        assert_eq!(field, 4.0_f32);
    }

    #[test]
    fn sub_40c0a0_selects_lowest_eligible_racer_field_676() {
        let racers = [
            Sub40c0a0Racer {
                flags_504: 1,
                state_684: 3,
                field_676: 0,
                field_248: 0,
            },
            Sub40c0a0Racer {
                flags_504: 0,
                state_684: 0,
                field_676: 50,
                field_248: 0,
            },
            Sub40c0a0Racer {
                flags_504: 0,
                state_684: 0,
                field_676: 20,
                field_248: 0,
            },
        ];
        assert_eq!(sub_40c0a0_select(&racers), Some(2));
        assert_eq!(
            sub_40c0a0_select(&[Sub40c0a0Racer {
                flags_504: 0,
                state_684: 0,
                field_676: 10000,
                field_248: 0,
            }]),
            None
        );
        // Ties keep the first eligible racer (strict `<`).
        let tie = [
            Sub40c0a0Racer {
                flags_504: 0,
                state_684: 0,
                field_676: 5,
                field_248: 0,
            },
            Sub40c0a0Racer {
                flags_504: 0,
                state_684: 0,
                field_676: 5,
                field_248: 0,
            },
        ];
        assert_eq!(sub_40c0a0_select(&tie), Some(0));

        assert_eq!(sub_40c0a0_previous_lap(2, 3, true), 1);
        assert_eq!(sub_40c0a0_previous_lap(0, 3, true), 2);
        assert_eq!(sub_40c0a0_previous_lap(0, 3, false), 0);
    }

    #[test]
    fn sub_40c2b0_calls_requires_flag_zero_field_and_nonzero_result() {
        assert!(sub_40c2b0_calls(0x10, 0, 1, true));
        assert!(!sub_40c2b0_calls(0x00, 0, 1, true));
        assert!(!sub_40c2b0_calls(0x10, 1, 1, true));
        assert!(!sub_40c2b0_calls(0x10, 0, 0, true));
        assert!(!sub_40c2b0_calls(0x10, 0, 1, false));
    }

    #[test]
    fn sub_40cc60_apply_clears_flag_sets_byte_and_decrements_counter() {
        let mut flags = 0xFF_u8;
        let mut byte_4 = 0_u8;
        let mut counter = 5_u32;
        assert_eq!(
            sub_40cc60_apply(&mut flags, &mut byte_4, &mut counter, 0x30),
            (true, true)
        );
        assert_eq!(flags, 0xFB);
        assert_eq!(byte_4, 1);
        assert_eq!(counter, 4);

        let mut flags = 0_u8;
        let mut byte_4 = 0_u8;
        let mut counter = 0_u32;
        assert_eq!(
            sub_40cc60_apply(&mut flags, &mut byte_4, &mut counter, 0x80),
            (false, false)
        );
        assert_eq!(counter, u32::MAX);
    }

    #[test]
    fn sub_40ccc0_action_prefers_bit_4_and_reports_both_calls() {
        assert_eq!(sub_40ccc0_action(0), Sub40ccc0Action::Nothing);
        assert_eq!(sub_40ccc0_action(0x10), Sub40ccc0Action::CallNoArgument);
        assert_eq!(sub_40ccc0_action(0x20), Sub40ccc0Action::CallWithArgument);
        assert_eq!(sub_40ccc0_action(0x30), Sub40ccc0Action::CallNoArgument);
        assert_eq!(sub_40ccc0_action(0xEF), Sub40ccc0Action::CallWithArgument);
        assert_eq!(sub_40ccc0_action(0x0F), Sub40ccc0Action::Nothing);
    }

    #[test]
    fn sub_410290_flags_sets_bit_zero_and_detects_state_42() {
        let mut flags = 0xFE_u8;
        assert!(!sub_410290_flags(&mut flags, 41, false));
        assert_eq!(flags & 1, 1);
        let mut flags = 0_u8;
        assert!(sub_410290_flags(&mut flags, 42, true));
        assert_eq!(flags, 1);
    }

    #[test]
    fn sub_411190_damage_scales_above_five_and_floors_at_13_4109() {
        assert_eq!(
            sub_411190_damage(10.7, 100.0).to_bits(),
            0x42BE_0000 // 95.0
        );
        assert_eq!(sub_411190_damage(-10.7, 100.0).to_bits(), 0x42BE_0000);
        assert_eq!(sub_411190_damage(10.0, 50.0), 47.5_f32);
        assert_eq!(sub_411190_damage(4.9, 100.0), 100.0_f32);
        assert_eq!(
            sub_411190_damage(200.0, 50.0).to_bits(),
            0x4156_930C // 13.4109f floor
        );
        assert_eq!(sub_411190_damage(-5.0, 100.0), 100.0_f32);
    }

    #[test]
    fn sub_418ce0_apply_clamps_to_ceiling_and_xors_sign_bit_twice() {
        let mut sign = 0_u8;
        let value = sub_418ce0_apply(5.0, true, 0, &mut sign);
        assert_eq!(value, 5.0_f32);
        assert_eq!(sign, 0x80);

        let mut sign = 0_u8;
        let value = sub_418ce0_apply(20.0, false, 2, &mut sign);
        assert_eq!(value.to_bits(), 0x4156_930C);
        assert_eq!(sign, 0x80);

        let mut sign = 0x01_u8;
        let value = sub_418ce0_apply(f32::from_bits(1096192780), true, 2, &mut sign);
        assert_eq!(value.to_bits(), 0x4156_930C);
        assert_eq!(sign, 0x01); // toggled twice

        let mut sign = 0_u8;
        let value = sub_418ce0_apply(100.0, false, 0, &mut sign);
        assert_eq!(value.to_bits(), 0x4156_930C);
        assert_eq!(sign, 0);
    }

    #[test]
    fn sub_41b6d0_position_adds_oriented_offset_and_applies_minus_ten_gate() {
        let base = Sub41b6d0Inputs {
            node: 600,
            node_position: [10.0, 20.0, 30.0],
            orientation: [1.0, 2.0, 3.0],
            racer_position: [0.5, 0.5, 0.5],
            scale_522: -2.0,
            game_selector_is_10: false,
        };
        assert_eq!(sub_41b6d0_position_from_inputs(&base), [7.5, 15.5, 23.5]);

        let gated = Sub41b6d0Inputs {
            node: 517,
            game_selector_is_10: true,
            ..base
        };
        assert_eq!(sub_41b6d0_position_from_inputs(&gated), [-2.5, -4.5, -6.5]);

        let at_516 = Sub41b6d0Inputs {
            node: 516,
            game_selector_is_10: true,
            ..base
        };
        assert_eq!(sub_41b6d0_position_from_inputs(&at_516)[0], 7.5);
        let at_528 = Sub41b6d0Inputs {
            node: 528,
            game_selector_is_10: true,
            ..base
        };
        assert_eq!(sub_41b6d0_position_from_inputs(&at_528)[0], 7.5);
    }

    #[test]
    fn sub_41f170_apply_swaps_and_negates_three_lanes_only_when_flagged() {
        let mut values = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        assert!(sub_41f170_apply(&mut values, 0));
        assert_eq!(values, [0, 1, 2, 3, 4, 5, 6, 7, 8]);

        let mut values = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        assert!(sub_41f170_apply(&mut values, 1));
        assert_eq!(values, [0, 1, 2, 6, 7, 8, -3, -4, -5]);

        let mut values = [0; 9];
        assert!(sub_41f170_apply(&mut values, 1));
        assert_eq!(values, [0; 9]);
    }

    #[test]
    fn sub_420900_draw_removes_picked_card_and_refills_on_size_change() {
        let mut deck = Sub420900Deck::default();
        assert_eq!(sub_420900_draw(&mut deck, 3, 0), Some(1));
        assert_eq!(deck.remaining, 2);
        assert_eq!(&deck.slots[..2], &[2, 3]);
        assert_eq!(sub_420900_draw(&mut deck, 3, 1), Some(3));
        assert_eq!(deck.remaining, 1);
        assert_eq!(&deck.slots[..1], &[2]);
        assert_eq!(sub_420900_draw(&mut deck, 3, 0), Some(2));
        assert_eq!(deck.remaining, 0);
        assert_eq!(sub_420900_draw(&mut deck, 3, 0), Some(1));
        assert_eq!(deck.remaining, 2);

        // A changed size refills even when slots are still remaining.
        assert_eq!(sub_420900_draw(&mut deck, 2, 0), Some(1));
        assert_eq!(deck.remaining, 1);
        assert_eq!(&deck.slots[..1], &[2]);
        assert_eq!(sub_420900_draw(&mut deck, 0, 0), None);
    }

    #[test]
    fn sub_427710_tick_clears_and_triggers_only_on_64_to_147_multiple_of_32() {
        let mut counter = 9_u32;
        assert!(!sub_427710_tick(true, false, true, &mut counter));
        assert_eq!(counter, 0);

        let mut counter = 9_u32;
        assert!(!sub_427710_tick(false, true, true, &mut counter));
        assert_eq!(counter, 0);

        let mut counter = 9_u32;
        assert!(!sub_427710_tick(false, false, false, &mut counter));
        assert_eq!(counter, 9);

        let mut counter = 63_u32;
        assert!(sub_427710_tick(false, false, true, &mut counter));
        assert_eq!(counter, 64);

        assert!(!sub_427710_tick(false, false, true, &mut counter));
        assert_eq!(counter, 65);

        let mut counter = 95_u32;
        assert!(sub_427710_tick(false, false, true, &mut counter));
        assert_eq!(counter, 96);

        let mut counter = 147_u32;
        assert!(!sub_427710_tick(false, false, true, &mut counter));
        assert_eq!(counter, 148);

        let mut counter = 31_u32;
        assert!(!sub_427710_tick(false, false, true, &mut counter));
        assert_eq!(counter, 32);
    }

    #[test]
    fn sub_42cdf0_release_clears_both_words_and_decrements_count() {
        let mut primary = 5_i32;
        let mut secondary = [7_i32];
        let mut count = 4_u32;
        assert_eq!(
            sub_42cdf0_release(true, 2, &mut primary, &mut secondary, &mut count),
            2
        );
        assert_eq!(primary, -1);
        assert_eq!(secondary, [-1]);
        assert_eq!(count, 3);

        // Inactive, sentinel and already-released slots are left alone.
        let mut primary = -1_i32;
        let mut secondary = [9_i32];
        let mut count = 4_u32;
        assert_eq!(
            sub_42cdf0_release(true, 2, &mut primary, &mut secondary, &mut count),
            2
        );
        assert_eq!(secondary, [9]);
        assert_eq!(count, 4);
        assert_eq!(
            sub_42cdf0_release(false, 0, &mut 3, &mut [4], &mut count),
            0
        );
        assert_eq!(
            sub_42cdf0_release(true, -1, &mut 3, &mut [4], &mut count),
            -1
        );
    }

    #[test]
    fn sub_42ddd0_intensity_and_extent_use_5625_or_10000_thresholds() {
        assert_eq!(sub_42ddd0_intensity(false, 0), 127);
        assert_eq!(sub_42ddd0_intensity(false, 5624), 0);
        assert_eq!(sub_42ddd0_intensity(false, 5581), 0);
        assert_eq!(sub_42ddd0_intensity(false, 5625), 0);
        assert_eq!(sub_42ddd0_intensity(false, 6000), 0);
        assert_eq!(sub_42ddd0_intensity(true, 5625), 55);
        assert_eq!(sub_42ddd0_intensity(true, 0), 127);
        assert_eq!(sub_42ddd0_intensity(true, -10000), 127);
        assert_eq!(sub_42ddd0_extent(0x10000, 1), 1);
        assert_eq!(sub_42ddd0_extent(1, 0x10000), 1);
        assert_eq!(sub_42ddd0_extent(-0x10000, 1), -1);
        assert_eq!(sub_42ddd0_extent(0x1234, 0x5678), 1574);
    }

    #[test]
    fn sub_439020_bump_aligns_to_32_and_checks_used_span() {
        let mut allocator = Sub439020Allocator {
            cursor: 0x053D_DCA0,
            base: 0x053A_1A10,
            limit: 0x007F_FF9C,
        };
        let mut start = 0;
        assert!(sub_439020_bump(&mut allocator, 1, &mut start));
        assert_eq!(start, 0x053D_DCA0);
        assert_eq!(allocator.cursor, 0x053D_DCC0);

        // pairfinal dword_828FD8=0x053DDCA0, D0=0x053A1A10, D4=0x007FFF9C.
        let mut allocator = Sub439020Allocator {
            cursor: 0x053D_DCA0,
            base: 0x053A_1A10,
            limit: 0x007F_FF9C,
        };
        let mut start = 0;
        assert!(sub_439020_bump(&mut allocator, 0x123, &mut start));
        assert_eq!(allocator.cursor, 0x053D_DDE0);

        let mut allocator = Sub439020Allocator {
            cursor: 0x10A0,
            base: 0x1000,
            limit: 0x100,
        };
        let mut start = 0;
        assert!(sub_439020_bump(&mut allocator, 0x60, &mut start));
        assert_eq!(allocator.cursor, 0x1100);

        let mut allocator = Sub439020Allocator {
            cursor: 0x10A0,
            base: 0x1000,
            limit: 0x100,
        };
        assert!(!sub_439020_bump(&mut allocator, 0x61, &mut start));
        assert_eq!(allocator.cursor, 0x1120); // cursor still advances on failure
        assert_eq!(start, 0x10A0);
    }

    #[test]
    fn sub_4399d0_visible_uses_dot_sign_to_pick_face_code() {
        let base = [1.0, 1.0, 1.0];
        let normal = [0.0, 0.0, 1.0];
        // Positive dot product -> the +81 (back) byte must be 2.
        assert!(sub_4399d0_visible(base, normal, [1.0, 1.0, 2.0], 5, 2));
        assert!(!sub_4399d0_visible(base, normal, [1.0, 1.0, 2.0], 2, 5));
        assert!(!sub_4399d0_visible(base, normal, [1.0, 1.0, 2.0], 2, 1));
        // Negative dot product -> the +80 (front) byte must be 2.
        assert!(sub_4399d0_visible(base, normal, [1.0, 1.0, 0.0], 2, 5));
        assert!(!sub_4399d0_visible(base, normal, [1.0, 1.0, 0.0], 1, 2));
        // Zero takes the <= 0 branch (also the front byte).
        assert!(sub_4399d0_visible(base, normal, [1.0, 1.0, 1.0], 2, 5));
        assert!(!sub_4399d0_visible(base, normal, [1.0, 1.0, 1.0], 1, 2));
        // A far point exercises both sides of the plane.
        assert!(sub_4399d0_visible(base, normal, [5.0, 5.0, 0.0], 2, 5));
        assert!(sub_4399d0_visible(base, normal, [5.0, 5.0, 2.0], 1, 2));
    }

    #[test]
    fn sub_440770_clip_uses_minus_2_5_and_1_324_and_duplicate_final_store() {
        assert_eq!(sub_440770_clip([0.0, 0.0, 0.0]), [0.5, 0.5, -2.5]);
        assert_eq!(sub_440770_clip([2.0, 2.0, 2.0]), [-1.5, 1.324, -2.5]);
        assert_eq!(sub_440770_clip([-10.0, 10.0, 10.0]), [-2.5, 1.324, -2.5]);
        assert_eq!(sub_440770_clip([0.0, -10.0, 0.0]), [0.5, -9.5, -2.5]);
    }

    #[test]
    fn sub_44fe60_expired_compares_signed_low16_to_timer_minus_94() {
        assert!(sub_44fe60_expired(true, 0, 0));
        assert!(sub_44fe60_expired(false, 94, 0));
        assert!(!sub_44fe60_expired(false, 93, 0));
        assert!(sub_44fe60_expired(false, 93, 0xFFFF));
        assert!(sub_44fe60_expired(false, 93, 0x8000));
        assert!(!sub_44fe60_expired(false, 93, 0x0001));
        assert!(sub_44fe60_expired(false, 0, -94));
        assert!(!sub_44fe60_expired(false, 0, -93));
    }

    #[test]
    fn sub_453310_consumes_trailer_only_for_80_tag_and_good_payload() {
        assert!(sub_453310_consumes_trailer(true, 80, true));
        assert!(!sub_453310_consumes_trailer(true, 79, true));
        assert!(!sub_453310_consumes_trailer(false, 80, true));
        assert!(!sub_453310_consumes_trailer(true, 80, false));
        assert!(!sub_453310_consumes_trailer(false, 0, false));
    }

    #[test]
    fn sub_459e10_step_matches_counter_lane_parity() {
        let mut counters = Sub459e10Counters::default();
        assert_eq!(sub_459e10_step(&mut counters), (0, false));
        assert_eq!(
            counters,
            Sub459e10Counters {
                dword_6813ac: 1,
                dword_6813bc: 1,
                dword_6813b0: 0,
                dword_6813b4: 0,
            }
        );
        assert_eq!(sub_459e10_step(&mut counters), (1, false));
        assert_eq!(counters.dword_6813b0, 1);
        assert_eq!(sub_459e10_step(&mut counters), (2, false));
        assert_eq!(counters.dword_6813ac, 3);
        assert_eq!(sub_459e10_step(&mut counters), (3, true));
        assert_eq!(counters.dword_6813b0, 2);
        assert_eq!(counters.dword_6813b4, 1);
        assert_eq!(counters.dword_6813bc, 4);
    }

    #[test]
    fn sub_45d610_needs_resolve_tries_until_first_zero() {
        let mut calls = 0;
        let (resolved, attempts) = sub_45d610_needs_resolve(|| {
            calls += 1;
            false
        });
        assert!(!resolved);
        assert_eq!(attempts, 1);
        assert_eq!(calls, 1);

        let mut calls = 0;
        let (resolved, attempts) = sub_45d610_needs_resolve(|| {
            calls += 1;
            calls < 3
        });
        assert!(resolved);
        assert_eq!(attempts, 3);
        assert_eq!(calls, 3);

        let (resolved, attempts) = sub_45d610_needs_resolve(|| true);
        assert!(resolved);
        assert_eq!(attempts, 33);
    }

    #[test]
    fn sub_463530_reset_requires_state_9_and_nonzero_field_92() {
        let mut field = 77_u32;
        assert!(sub_463530_reset(9, 1, &mut field));
        assert_eq!(field, 0);
        let mut field = 77_u32;
        assert!(!sub_463530_reset(8, 1, &mut field));
        assert_eq!(field, 77);
        let mut field = 77_u32;
        assert!(!sub_463530_reset(9, 0, &mut field));
        assert_eq!(field, 77);
    }

    #[test]
    fn sub_464180_reset_same_state_9_gate() {
        let mut field = 5_u32;
        assert!(sub_464180_reset(9, 3, &mut field));
        assert_eq!(field, 0);
        let mut field = 5_u32;
        assert!(!sub_464180_reset(9, 0, &mut field));
        assert_eq!(field, 5);
        assert!(!sub_464180_reset(3, 1, &mut field));
        assert_eq!(field, 5);
    }

    #[test]
    fn sub_4663d0_reset_same_state_9_gate() {
        let mut field = 5_u32;
        assert!(sub_4663d0_reset(9, 1, &mut field));
        assert_eq!(field, 0);
        let mut field = 5_u32;
        assert!(!sub_4663d0_reset(1, 1, &mut field));
        assert_eq!(field, 5);
    }

    #[test]
    fn sub_465110_update_sets_then_clears_bit_7_and_reports_sub_464c40() {
        let (mut a, mut b) = (0x01_u8, 0x01_u8);
        assert_eq!(sub_465110_update(2, 0, &mut a, &mut b), None);
        assert_eq!((a, b), (0x01, 0x81));

        let (mut a, mut b) = (0x01_u8, 0x01_u8);
        assert_eq!(sub_465110_update(2, 1, &mut a, &mut b), Some((1, 1)));
        assert_eq!((a, b), (0x81, 0x01));

        let (mut a, mut b) = (0x01_u8, 0x01_u8);
        assert_eq!(sub_465110_update(0, 1, &mut a, &mut b), None);
        assert_eq!((a, b), (0x81, 0x01));

        let (mut a, mut b) = (0_u8, 0_u8);
        assert_eq!(sub_465110_update(0x0001_0000, 0, &mut a, &mut b), None);
        assert_eq!((a, b), (0, 0x80));
    }

    #[test]
    fn sub_466e90_bitfields_and_28_byte_slot_stride() {
        let fields = sub_466e90_decode(0x0001_2345, 0x1234_5678);
        assert_eq!(
            fields,
            Sub466e90Fields {
                mask_12_bit: 0x345,
                page_12_bit: 1,
                signed_low16: 0x5678,
                high16: 0x1234,
            }
        );
        let negative = sub_466e90_decode(0xFFFA_BCDE, 0x8001_FFFF_u32 as i32);
        assert_eq!(negative.mask_12_bit, 0xCDE);
        assert_eq!(negative.page_12_bit, 0xFFA);
        assert_eq!(negative.signed_low16, -1);
        assert_eq!(negative.high16, -32767);
        assert_eq!(sub_466e90_slot_offset(0), 0);
        assert_eq!(sub_466e90_slot_offset(1), 28);
        assert_eq!(sub_466e90_slot_offset(15), 420);
        assert_eq!(sub_466e90_slot_offset(16), 448);
    }

    #[test]
    fn sub_468580_offsets_combine_high16_half_and_signed_low16_fields() {
        assert_eq!(
            sub_468580_offsets(5, 0, 0x000A_0002, 0x0008_0004, 0x0006_0008),
            Some((8, 14))
        );
        assert_eq!(
            sub_468580_offsets(5, 4, 0x000A_0002, 0x0008_FFFE, 0x0006_FFFE),
            Some((2, 9))
        );
        assert_eq!(sub_468580_offsets(0, 0, 0, 0, 0), None);
        assert_eq!(sub_468580_offsets(5, 5, 0, 0, 0), None);
        assert_eq!(sub_468580_offsets(5, -1, 0, 0, 0), None);
    }

    #[test]
    fn sub_469840_offsets_use_high_byte_product_shifts() {
        let offsets = sub_469840_offsets(true, 0xE122_3344, true).unwrap();
        assert_eq!(
            offsets,
            Sub469840Offsets {
                at_687b8c_words: 224,
                at_687b94_words: 96,
                at_687b90_bytes: 320,
                wide_row: false,
            }
        );
        let wide = sub_469840_offsets(true, 0xE122_3344, false).unwrap();
        assert_eq!(wide.at_687b90_bytes, 640);
        assert!(wide.wide_row);
        assert_eq!(sub_469840_offsets(false, 0xE122_3344, true), None);
        let zeros = sub_469840_offsets(true, 0, true).unwrap();
        assert_eq!(zeros.at_687b8c_words, 0);
        assert_eq!(zeros.at_687b90_bytes, 0);
    }

    #[test]
    fn sub_46c820_select_prefers_bit_3_over_bit_0() {
        assert_eq!(sub_46c820_select(8), Sub46c820Family::Bit8);
        assert_eq!(sub_46c820_select(9), Sub46c820Family::Bit8);
        assert_eq!(sub_46c820_select(1), Sub46c820Family::Bit1);
        assert_eq!(sub_46c820_select(0), Sub46c820Family::Default);
        assert_eq!(sub_46c820_select(0x10), Sub46c820Family::Default);
        // pairfinal dword_8287C0 = 0x08
        assert_eq!(sub_46c820_select(0x08), Sub46c820Family::Bit8);
    }

    #[test]
    fn sub_46ce10_call_plan_orders_indirect_calls() {
        assert_eq!(
            sub_46ce10_call_plan(true, true, 8),
            vec![
                "9E7FDC(2)",
                "9E7FF0",
                "46CA20",
                "9E7FE0",
                "9E7FDC(2)",
                "9E8010"
            ]
        );
        assert_eq!(
            sub_46ce10_call_plan(false, false, 1),
            vec!["9E7FDC(2)", "46CA20", "9E7FDC(2)"]
        );
        assert_eq!(
            sub_46ce10_call_plan(false, true, 0),
            vec!["9E7FDC(2)", "9E7FF0", "46CA20", "9E7FDC(2)", "9E8010"]
        );
    }

    #[test]
    fn sub_46f5e0_mix_matches_32bit_truncation_arithmetic() {
        assert_eq!(SUB_46F5E0_MIX_CONSTANT, 0xF874_AF01);
        assert_eq!(sub_46f5e0_run(0), (0x0000_AF01, 0x0000_AF01, 0xAF));
        assert_eq!(sub_46f5e0_run(2), (0x0000_28A1, 0x0000_28A1, 0x28));
        assert_eq!(sub_46f5e0_run(4), (0x0004_C4E1, 0x0000_C4E1, 0x4C4));
        assert_eq!(
            sub_46f5e0_run(0xFFFF_FFFF),
            (0xFFFF_AF01, 0x0000_AF01, 0xFFAF)
        );
    }

    #[test]
    fn sub_471760_init_only_when_all_four_globals_are_zero() {
        let mut flags = [0_u32; 4];
        assert!(sub_471760_init(&mut flags, 0));
        assert_eq!(flags, [1, 0, 0, 0]);

        let mut flags = [0_u32; 4];
        assert!(!sub_471760_init(&mut flags, 1));
        assert_eq!(flags, [1, 0, 0, 0]);

        // pairfinal: 7C3C98..A4 = [2, 3, 5, 1], 729284 = 1.
        let mut flags = [2, 3, 5, 1];
        assert!(!sub_471760_init(&mut flags, 1));
        assert_eq!(flags, [2, 3, 5, 1]);

        let mut flags = [0, 0, 0, 6];
        assert!(!sub_471760_init(&mut flags, 0));
        assert_eq!(flags, [0, 0, 0, 6]);
    }

    #[test]
    fn sub_472590_class_uses_50_499_500_599_ranges() {
        assert_eq!(sub_472590_class(500), Sub472590Class::TableSlot(500));
        assert_eq!(sub_472590_class(599), Sub472590Class::TableSlot(599));
        assert_eq!(sub_472590_class(49), Sub472590Class::RecordPlus16(49));
        assert_eq!(sub_472590_class(0), Sub472590Class::RecordPlus16(0));
        assert_eq!(sub_472590_class(-1), Sub472590Class::RecordPlus16(-1));
        assert_eq!(sub_472590_class(50), Sub472590Class::SharedBlock);
        assert_eq!(sub_472590_class(499), Sub472590Class::SharedBlock);
        assert_eq!(sub_472590_class(600), Sub472590Class::RecordPlus16(600));
    }

    #[test]
    fn sub_4729a0_flag_returns_zero_when_blocked_else_mask_20() {
        assert_eq!(sub_4729a0_flag(true, 0x20), 0);
        assert_eq!(sub_4729a0_flag(false, 0x20), 0x20);
        assert_eq!(sub_4729a0_flag(false, 0xDF), 0);
        assert_eq!(sub_4729a0_flag(false, 0xFF), 0x20);
    }

    #[test]
    fn sub_472f40_allows_matches_guarded_switch_truth_table() {
        assert_eq!(
            (sub_472f40_allows(0, 0), sub_472f40_allows(0, 11)),
            (true, false)
        );
        assert_eq!(
            (sub_472f40_allows(2, 11), sub_472f40_allows(2, 12)),
            (true, false)
        );
        assert_eq!(
            (sub_472f40_allows(0, 12), sub_472f40_allows(0, 22)),
            (true, true)
        );
        assert!(!sub_472f40_allows(7, 0));
        assert!(!sub_472f40_allows(8, 11));
        assert!(!sub_472f40_allows(9, 12));
        assert!(!sub_472f40_allows(5, 20));
        assert!(!sub_472f40_allows(5, 21));
        assert!(!sub_472f40_allows(5, 32));
        assert!(sub_472f40_allows(2, 21));
        assert!(!sub_472f40_allows(2, 22));
        assert!(sub_472f40_allows(2, 33));
        assert!(sub_472f40_allows(2, 10));
        assert!(sub_472f40_allows(19, 32));
    }

    #[test]
    fn sub_473580_class_compares_word_minus_one_against_a2() {
        assert_eq!(sub_473580_class(false, 3, 2), Sub473580Class::MissingRecord);
        assert_eq!(sub_473580_class(true, 3, 2), Sub473580Class::IndexedEntry);
        assert_eq!(sub_473580_class(true, 3, 3), Sub473580Class::EmptyEntry);
        assert_eq!(sub_473580_class(true, 0, -1), Sub473580Class::IndexedEntry);
        assert_eq!(sub_473580_class(true, 0, 0), Sub473580Class::EmptyEntry);
    }

    #[test]
    fn sub_4737a0_allows_applies_value_masks_behind_flag_and_limit_gate() {
        assert!(!sub_4737a0_allows(0, 20, 0));
        assert!(!sub_4737a0_allows(1, 50, 0));
        assert!(sub_4737a0_allows(1, 20, 0));
        assert!(!sub_4737a0_allows(1, 20, 8));
        assert!(sub_4737a0_allows(1, 20, 0x10));
        assert!(!sub_4737a0_allows(1, 24, 1));
        assert!(!sub_4737a0_allows(1, 36, 0x10));
        assert!(!sub_4737a0_allows(1, 39, 4));
        assert!(!sub_4737a0_allows(1, 41, 1));
        assert!(!sub_4737a0_allows(1, 42, 2));
        assert!(!sub_4737a0_allows(1, 49, 0x20));
        assert!(sub_4737a0_allows(1, 49, 0x01));
        assert!(sub_4737a0_allows(1, 23, 0x20));
        // pairfinal dword_7C480C = 0, so every < 50 value passes behind the flag.
        assert!(sub_4737a0_allows(1, 24, 0));
    }

    #[test]
    fn sub_47a5a0_prepare_sets_bits_and_copies_four_dwords() {
        let mut flags = 0x25_u8;
        let mut dst = [0_u32; 4];
        sub_47a5a0_prepare(&mut flags, &mut dst, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(flags, 0x85);
        assert_eq!(dst, [0x11, 0x22, 0x33, 0x44]);

        let mut flags = 0x00_u8;
        let mut dst = [9_u32; 4];
        sub_47a5a0_prepare(&mut flags, &mut dst, [0, 0, 0, 0]);
        assert_eq!(flags, 0x80);
        assert_eq!(dst, [0; 4]);
    }

    #[test]
    fn sub_47ef50_flags_apply_audiob_and_load_conditions() {
        assert_eq!(sub_47ef50_flags(true, true, true, true), (true, true));
        assert_eq!(sub_47ef50_flags(true, false, true, true), (false, true));
        assert_eq!(sub_47ef50_flags(false, true, false, true), (false, false));
        assert_eq!(sub_47ef50_flags(true, true, true, false), (true, false));
        assert_eq!(sub_47ef50_flags(true, false, false, false), (false, false));
    }
}
