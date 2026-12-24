//! Batch 159: deterministic arithmetic, table-lookup and state-operator ports
//! of retail 4.50 functions from address range 0x401000..0x450000.
//!
//! Every port names the decompiled routine it mirrors. The numeric assertions
//! pin constants taken from the decompiled function (or its callers), and
//! never use visual metrics.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceSetting159 {
    pub level: u8,
    pub flag: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceUpdate159 {
    Inactive,
    NoVoice,
    Applied(VoiceSetting159),
}

/// `sub_42E1F0`: engine flag guarded voice update. The special voice id scales
/// `a3 * dword_7C3D00 * dword_5CEFEC >> 14`; other voices keep `a3 & 0xFF`.
/// The packed word is (level = low byte, flag = a4). `voice_id == -1` is the
/// early-return skip, and an inactive engine returns -1 (`Inactive`).
pub fn sub_42e1f0(
    engine_active: bool,
    voice_id: i32,
    a3: i32,
    a4: u8,
    special_voice: i32,
    master_scale: i32,
    special_scale: i32,
) -> VoiceUpdate159 {
    if !engine_active {
        return VoiceUpdate159::Inactive;
    }
    if voice_id == -1 {
        return VoiceUpdate159::NoVoice;
    }
    let level = if voice_id == special_voice {
        (a3.wrapping_mul(master_scale).wrapping_mul(special_scale) >> 14) as u8
    } else {
        a3 as u8
    };
    VoiceUpdate159::Applied(VoiceSetting159 { level, flag: a4 })
}

/// `sub_42E0F0`: gate is `dword_729284 == 0 && dword_5AEBF4 != 0`. The packed
/// SFX parameter is `(a2 * 50 * dword_7C3D00) >> 14` in the low byte and 64 in
/// the high byte; a closed gate returns None.
pub fn sub_42e0f0(gate_open: bool, a2: i32, master_scale: i32) -> Option<VoiceSetting159> {
    if !gate_open {
        return None;
    }
    let level = (a2.wrapping_mul(50).wrapping_mul(master_scale) >> 14) as u8;
    Some(VoiceSetting159 { level, flag: 64 })
}

/// `sub_42E290`: inactive engine → None (decompiled -1). Otherwise the low
/// byte is `(a3 * 127 * dword_7C3D08) >> 14` and the high byte is a4.
pub fn sub_42e290(
    engine_active: bool,
    a3: i32,
    a4: u8,
    master_scale: i32,
) -> Option<VoiceSetting159> {
    if !engine_active {
        return None;
    }
    let level = (a3.wrapping_mul(127).wrapping_mul(master_scale) >> 14) as u8;
    Some(VoiceSetting159 { level, flag: a4 })
}

/// `sub_413330`: pan is 49152 when a2 == 0, 0 when a2 == 2, else 0x3FFF.
/// The slot is `(random % 0xC) + 32`; fixed volume is 127 and field is 64.
pub fn sub_413330(a2: i32, random: u32) -> (u32, i32) {
    let pan = match a2 {
        0 => 49152,
        2 => 0,
        _ => 0x3FFF,
    };
    ((random % 0xC) + 32, pan)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeDispatch159 {
    SpecialMode,
    Direct(i32),
    Volume(i32),
}

/// `sub_41F4C0`: `v4 = (100 * a2) >> 7`, capped at 127. Mode
/// `dword_7C3CE4 == 1` dispatches specially; otherwise a1 != 0 is a direct
/// level and a1 == 0 selects the scaled volume.
pub fn sub_41f4c0(mode_special: bool, a1: i32, a2: i32) -> VolumeDispatch159 {
    let mut v4 = (100 * a2) >> 7;
    if v4 > 127 {
        v4 = 127;
    }
    if mode_special {
        VolumeDispatch159::SpecialMode
    } else if a1 != 0 {
        VolumeDispatch159::Direct(a1)
    } else {
        VolumeDispatch159::Volume(v4)
    }
}

/// `sub_413E80`: mode 0 selects event 39, mode 1 selects event 40. A tick
/// below the stored deadline returns None (decompiled 0). Otherwise the
/// deadline becomes `tick + 120` and the event id is returned.
pub fn sub_413e80(mode: i32, tick: i32, deadline: &mut i32) -> Option<i32> {
    let event = match mode {
        0 => 39,
        1 => 40,
        _ => return None,
    };
    if tick < *deadline {
        return None;
    }
    *deadline = tick + 120;
    Some(event)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotReset159 {
    pub field_5cf348: i32,
    pub field_5cf360: i32,
    pub field_5aed50: i32,
    pub field_5aed68: i32,
    pub field_5cf378: i32,
    pub released_voice: i32,
}

/// `sub_42ED40`: reset the five parallel per-voice slots to 0, 0, 240, 120, 0
/// and release the same index; the explicit index == 5 branch releases 5 too.
pub fn sub_42ed40(index: i32) -> SlotReset159 {
    SlotReset159 {
        field_5cf348: 0,
        field_5cf360: 0,
        field_5aed50: 240,
        field_5aed68: 120,
        field_5cf378: 0,
        released_voice: index,
    }
}

/// `sub_427670`: volume curve before the +42EDE0/+42EC20 dispatch. The scale
/// is 10000 when `dword_7C4BE4 != 0`, else 5625. `v3 = 127 * (scale - a1)`,
/// `v7 = v3 / scale`, and negative results clamp to 0.
pub fn sub_427670_volume(a1: i32, extended: bool) -> i32 {
    let scale = if extended { 10000 } else { 5625 };
    let v3 = 127 * (scale - a1);
    let v7 = v3 / scale;
    if v7 < 0 {
        0
    } else {
        v7
    }
}

/// `sub_40FE70`: if the signed byte at +1449 has its sign bit (force_snap),
/// copy target (+2056) into current (+2088). Otherwise move current toward
/// target by step a3, snapping to target when the step crosses it.
pub fn sub_40fe70(current: f32, target: f32, step: f32, force_snap: bool) -> f32 {
    if force_snap {
        return target;
    }
    if current == target {
        return current;
    }
    if current >= target {
        let next = current - step;
        if next >= target {
            next
        } else {
            target
        }
    } else {
        let next = current + step;
        if next > target {
            target
        } else {
            next
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlignRatio159 {
    pub xyz_20: [u32; 3],
    pub ratio_84: f32,
}

/// `sub_43ECA0`: copies the three dwords at a2 to +20/+24/+28, then writes
/// +84 as `distance / a4` only if distance is strictly greater than a4 and
/// abs(a4) is nonzero; otherwise +84 becomes zero.
pub fn sub_43eca0(source_xyz: [u32; 3], distance: f32, threshold: f32) -> AlignRatio159 {
    let ratio_84 = if distance > threshold && threshold.abs() != 0.0 {
        distance / threshold
    } else {
        0.0
    };
    AlignRatio159 {
        xyz_20: source_xyz,
        ratio_84,
    }
}

/// `sub_401670`: clamp computed `sub_41D600()*a2+a3` to the +401630 limit,
/// then toggle the float sign bit (byte +2055 ^= 0x80) when dword_7C4CF0 is
/// nonzero and again when byte +1449 has bit 2 set.
pub fn sub_401670(computed: f32, limit: f32, flip_7c4cf0: bool, flip_1449_bit1: bool) -> f32 {
    let mut value = if computed > limit { limit } else { computed };
    if flip_7c4cf0 {
        value = f32::from_bits(value.to_bits() ^ 0x8000_0000);
    }
    if flip_1449_bit1 {
        value = f32::from_bits(value.to_bits() ^ 0x8000_0000);
    }
    value
}

/// `sub_404680`: when the state (+1460), contender (+1456) and metric gate
/// (> `dbl_59111F` = 6.5, parameterised) are present, a timeout fires signal 24.
/// Timeout is 1280*(laps-1) when laps > 1, else 640; comparison is strict.
pub fn sub_404680(
    state_present: bool,
    contender_present: bool,
    contender_metric: f32,
    metric_threshold: f32,
    tick: i32,
    started_tick: i32,
    laps: i32,
) -> Option<i32> {
    if !state_present || !contender_present || contender_metric <= metric_threshold {
        return None;
    }
    let timeout = if laps > 1 { 1280 * (laps - 1) } else { 640 };
    if tick - started_tick > timeout {
        Some(24)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacerReset159 {
    pub handler_1460: u32,
    pub contender_1456: u32,
    pub flags_1732: u16,
    pub flags_1449: u8,
    pub mode_1772: u32,
}

/// `sub_401B90`: zero +1460, +1456 and +1772; mask +1732 with 0xF31F and
/// +1449 with 0xC3; clear bit 0x10 in +1732 as well (0xF30F net); then run
/// sub_401B30 (external tail call, not modelled).
pub fn sub_401b90(state: &mut RacerReset159) {
    state.handler_1460 = 0;
    state.contender_1456 = 0;
    state.flags_1732 &= 0xF31F;
    state.flags_1449 &= 0xC3;
    state.flags_1732 &= !0x10;
    state.mode_1772 = 0;
}

/// `sub_41E620`: baseline threshold 150.0. When `field_1524 == 0`, optionally
/// multiply by `dbl_591FE8` (0.9) and then `dbl_591FF0` (0.6).
/// A distance strictly below the resulting threshold returns true.
pub fn sub_41e620(
    distance: f32,
    field_1524: i32,
    flag_7c4cfc: bool,
    mul_591fe8: f32,
    flag_7c4cf8: bool,
    mul_591ff0: f32,
) -> bool {
    let mut threshold = 150.0f32;
    if field_1524 == 0 {
        if flag_7c4cfc {
            threshold = (150.0f64 * mul_591fe8 as f64) as f32;
        }
        if flag_7c4cf8 {
            threshold = (threshold as f64 * mul_591ff0 as f64) as f32;
        }
    }
    distance < threshold
}

/// `sub_41E6B0`: returns false when the five-mask gap aggregate is nonzero or
/// when bit 1 of the byte at `dword_5CD09C + 4*a1 + 1` is set; else true.
pub fn sub_41e6b0(gap_aggregate_nonzero: bool, feedback_bit1: bool) -> bool {
    !(gap_aggregate_nonzero || feedback_bit1)
}

/// `sub_41DE40`: the 32-bit mask at `dword_64F1A4 + 84*a1 + 76` has a zero
/// bit between its lowest and highest set bit (non-contiguous) → true.
/// An all-zero mask has no span and returns false.
pub fn sub_41de40(mask: u32) -> bool {
    if mask == 0 {
        return false;
    }
    let low = mask.trailing_zeros();
    let high = 31 - mask.leading_zeros();
    (mask >> low) != ((1u64 << (high - low + 1)) - 1) as u32
}

/// `sub_41DDA0`: OR together the sub_41DE40 results for positions
/// `pos-2 ..= pos+2`, each wrapped once by `track_len_65a9d0`. The mask at
/// each position comes from the supplied resolver.
pub fn sub_41dda0(pos: i32, track_len: i32, mut gap_at: impl FnMut(i32) -> bool) -> bool {
    let mut any_gap = false;
    for offset in -2..=2 {
        let mut wrapped = pos + offset;
        if wrapped < 0 {
            wrapped += track_len;
        }
        if wrapped >= track_len {
            wrapped -= track_len;
        }
        any_gap |= gap_at(wrapped);
    }
    any_gap
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LookupSlot159 {
    pub key: u32,
    pub tick: i32,
    pub state: i32,
    pub flag_a: i32,
    pub flag_b: i32,
}

/// `sub_41E9F0`: free slot lookup, then `a1 < 256` check and `table[a1]`
/// copy. Zero table entries or a missing slot return None. A valid entry
/// writes tick and the state pair 2/1/0 (offsets via stride 6).
pub fn sub_41e9f0(
    free_slot: Option<usize>,
    a1: i32,
    table: &[u32],
    slot: &mut LookupSlot159,
    tick: i32,
) -> Option<usize> {
    let slot_index = free_slot?;
    if !(0..256).contains(&a1) {
        return None;
    }
    let value = table.get(a1 as usize).copied().unwrap_or(0);
    slot.key = value;
    if value == 0 {
        return None;
    }
    slot.tick = tick;
    slot.state = 2;
    slot.flag_a = 1;
    slot.flag_b = 0;
    Some(slot_index)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolSlot159 {
    pub state: i32,
    pub field2: i32,
    pub count: usize,
    pub referenced_flags: Vec<bool>,
}

/// `sub_4084B0`: four-slot pool. Prefer a slot in state 0 (set state 1 and
/// field2 0). Otherwise recycle the first state-2 slot: clear the referenced
/// +4 byte of each of `count` entries, set count 0, field2 0, state 1.
pub fn sub_4084b0(slots: &mut [PoolSlot159; 4]) -> Option<usize> {
    if let Some(i) = slots.iter().position(|s| s.state == 0) {
        slots[i].field2 = 0;
        slots[i].state = 1;
        return Some(i);
    }
    if let Some(i) = slots.iter().position(|s| s.state == 2) {
        let count = slots[i].count;
        for flag in slots[i].referenced_flags.iter_mut().take(count) {
            *flag = false;
        }
        slots[i].count = 0;
        slots[i].field2 = 0;
        slots[i].state = 1;
        return Some(i);
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct AimState159 {
    pub direction_76: [f32; 3],
    pub speed_2084: f32,
    pub position_20: [f32; 3],
    pub zero_88: [u32; 3],
    pub zero_420: u16,
    pub zero_1296: u32,
    pub zero_1300: u32,
    pub zero_1496: u32,
}

/// `sub_419780`: velocity at +2084 scales direction (+76/+80/+84) into
/// position (+20/+24/+28), then clears +88/+92/+96, word +420, +1296,
/// +1300 and +1496. The sub_4F4590 side call is external to this calculation.
pub fn sub_419780(state: &mut AimState159) {
    let v1 = state.speed_2084;
    state.position_20 = [
        state.direction_76[0] * v1,
        state.direction_76[1] * v1,
        state.direction_76[2] * v1,
    ];
    state.zero_88 = [0; 3];
    state.zero_420 = 0;
    state.zero_1296 = 0;
    state.zero_1300 = 0;
    state.zero_1496 = 0;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateResult159 {
    pub first_call_arg: Option<i32>,
    pub magnitude: i32,
    pub cleared: bool,
}

/// `sub_41AC70`: only active when byte +1449 has bit 0x10. A mismatching
/// state field (0x200 mask against dword_7C4CF0) first calls with -512.
/// `abs(v3)` in the open interval (200, 300) clears the flag.
pub fn sub_41ac70(flag_16: bool, mode_mismatch: bool, v3: i32) -> Option<GateResult159> {
    if !flag_16 {
        return None;
    }
    let magnitude = v3.abs();
    Some(GateResult159 {
        first_call_arg: mode_mismatch.then_some(-512),
        magnitude,
        cleared: magnitude > 200 && magnitude < 300,
    })
}

/// `sub_4094D0`: if the action's bit is already in the +656 mask return false.
/// Action indices 2..=17 set their mask bit; every other index clears it.
/// (The sub_4161A0 call on the accepting path is external side work.)
pub fn sub_4094d0(action: usize, mask: &mut u32, bits: &[u32]) -> bool {
    let Some(&bit) = bits.get(action) else {
        return false;
    };
    if *mask & bit != 0 {
        return false;
    }
    if (2..=17).contains(&action) {
        *mask |= bit;
    } else {
        *mask &= !bit;
    }
    true
}

/// `sub_412240`: clear bit 0 of byte +1692, scan the `matches` ids and on the
/// first true set bit 0 again and return that index; exhausted → None.
pub fn sub_412240(matches: &[bool], flag_1692: &mut u8) -> Option<usize> {
    *flag_1692 &= !1u8;
    for (i, &matched) in matches.iter().enumerate() {
        if matched {
            *flag_1692 |= 1u8;
            return Some(i);
        }
    }
    None
}

#[derive(Debug, Clone, Copy)]
pub struct ScoreInputs159 {
    pub mode_684: i32,
    pub penalty_100: i32,
    pub eligible: bool,
    pub target_racer: bool,
    pub flag_36: i32,
    pub flag_504_bit4: bool,
    pub flag_1449_bit1: bool,
    pub progress_60: i32,
    pub count_20: i32,
    pub count_40: i32,
    pub frac_44: f32,
}

/// `sub_402970`: racer score. mode 4, a nonzero +100 field or a failed
/// eligibility check gives 0. Base is 1, upgraded to 101 for the target
/// racer, then +100/+10/+200 for flags. With progress +60 < 8 the result is
/// `(4*count20 + 3*count40 + base + frac44) as i32`; otherwise only the base.
pub fn sub_402970(x: &ScoreInputs159) -> i32 {
    if x.mode_684 == 4 || x.penalty_100 != 0 || !x.eligible {
        return 0;
    }
    let mut v9 = if x.target_racer { 101 } else { 1 };
    if x.flag_36 != 0 {
        v9 += 100;
    }
    if x.flag_504_bit4 {
        v9 += 10;
    }
    if x.flag_1449_bit1 {
        v9 += 200;
    }
    if x.progress_60 < 8 {
        let base = 4 * x.count_20 + 3 * x.count_40 + v9;
        return (base as f64 + x.frac_44 as f64) as i32;
    }
    v9
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerAction159 {
    Idle,
    CallRewind,
    ClearTimer,
}

/// `sub_40D080`: only state +2100 == 1 does work. With byte +1448 & 0x40 and
/// a tick strictly after +2096 it calls the rewind with (1, 0); otherwise
/// clears +2088. Other states are idle.
pub fn sub_40d080(
    state_2100: i32,
    flag_1448_40: bool,
    tick: i32,
    deadline_2096: i32,
) -> TimerAction159 {
    if state_2100 != 1 {
        return TimerAction159::Idle;
    }
    if flag_1448_40 && tick > deadline_2096 {
        TimerAction159::CallRewind
    } else {
        TimerAction159::ClearTimer
    }
}

/// `sub_4206B0`: when flag `dword_5CF0A0[0]` is nonzero, clear it and set
/// `dword_5CF098[0] = -1`, returning the reset-call result; otherwise return
/// the first-call result unchanged.
pub fn sub_4206b0(
    flag_5cf0a0: &mut i32,
    value_5cf098: &mut i32,
    first_result: i32,
    reset_result: i32,
) -> i32 {
    if *flag_5cf0a0 != 0 {
        *value_5cf098 = -1;
        *flag_5cf0a0 = 0;
        reset_result
    } else {
        first_result
    }
}

/// `sub_42E790`: release voices 4..=11 then 14..=38 through the callback;
/// the decompiled return value is the final loop index, 38.
pub fn sub_42e790(mut release: impl FnMut(i32)) -> i32 {
    let mut last = 0;
    for i in 4..=11 {
        release(i);
        last = i;
    }
    for j in 14..39 {
        release(j);
        last = j;
    }
    last
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanDispatch159 {
    pub path_a1: i32,
    pub pan: i32,
}

/// `sub_421C10`: inactive when `dword_5CEFDC != 0`. With the 4:1 flag set the
/// pan is 49152 if a5 else 0x3FFF, otherwise a4. The disassembly also adds
/// 0x0E to the path voice handle a1 in the 4:1 + a5 branch. Mode 10 + a2 == 4
/// only dispatches when the random remainder is <= 0x32; other paths dispatch.
pub fn sub_421c10(
    initialized: bool,
    four_way: bool,
    a1: i32,
    a2: i32,
    a4: i32,
    a5: bool,
    mode10: bool,
    sample: u64,
    range: u32,
) -> Option<PanDispatch159> {
    if initialized {
        return None;
    }
    let (pan, path_a1) = if four_way {
        if a5 {
            (49152, a1 + 0x0E)
        } else {
            (0x3FFF, a1)
        }
    } else {
        (a4, a1)
    };
    if !mode10 || a2 != 4 {
        return Some(PanDispatch159 { path_a1, pan });
    }
    if range == 0 {
        return None;
    }
    if sample % range as u64 <= 0x32 {
        Some(PanDispatch159 { path_a1, pan })
    } else {
        None
    }
}

/// `sub_41CA10`: scaled signed progress.
/// `v13 = (speed_2084 * a2 * dbl_591F98) as i32` (`dbl_591F98` = 1/6), clamped to [a3, a4],
/// negated when state_2100 == 1, then sign-selected by
/// `dword_7C4CF0 != (byte[1449] & 2 == 0)`. The delta wraps once by
/// `track_len_65a9d0` at either boundary.
pub fn sub_41ca10(
    speed_2084: f32,
    a2: f32,
    scale_591f98: f64,
    a3: i32,
    a4: i32,
    state_2100: i32,
    reverse_1449_bit1: bool,
    flag_7c4cf0: bool,
    pos_248: i32,
    track_len_65a9d0: i32,
) -> i32 {
    let mut v13 = (speed_2084 as f64 * a2 as f64 * scale_591f98) as i32;
    if v13 < a3 {
        v13 = a3;
    }
    if v13 > a4 {
        v13 = a4;
    }
    if state_2100 == 1 {
        v13 = -v13;
    }
    let delta = if flag_7c4cf0 != !reverse_1449_bit1 {
        v13
    } else {
        -v13
    };
    let next = pos_248 + delta;
    if delta < 0 {
        if next >= 0 {
            next
        } else {
            track_len_65a9d0 + next
        }
    } else if next < track_len_65a9d0 {
        next
    } else {
        next - track_len_65a9d0
    }
}

/// `sub_41D060`: null actor returns -1; otherwise index the dword table at
/// `dword_5CD09C` by the wrapped result of sub_41CA10 (a3=0, a4=150).
pub fn sub_41d060(a1_missing: bool, wrapped_index: i32, table: &[i32]) -> i32 {
    if a1_missing {
        return -1;
    }
    if wrapped_index < 0 {
        return 0;
    }
    table.get(wrapped_index as usize).copied().unwrap_or(0)
}

/// `sub_41D0D0`: store three lookups at +1476/+1480/+1484. The two outer
/// angles are `angle_2072 - half_width_532 + 0.5` and
/// `angle_2072 + half_width_532 - 0.5` (`dbl_591FB0` / `dbl_591FB8`);
/// all share position +248.
pub fn sub_41d0d0(
    pos_248: i32,
    angle_2072: f32,
    half_width_532: f32,
    bias_591fb0: f32,
    bias_591fb8: f32,
    mut lookup: impl FnMut(i32, f32) -> i32,
) -> [i32; 3] {
    let first = lookup(pos_248, angle_2072);
    let second = lookup(pos_248, angle_2072 - half_width_532 + bias_591fb0);
    let third = lookup(pos_248, angle_2072 + half_width_532 + bias_591fb8);
    [first, second, third]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateTick159 {
    pub state_1468: i32,
    pub returned: i32,
    pub event_4f4590: Option<i32>,
}

/// `sub_41BC40`: state machine on +1468 after the entry gate. State 1 needs
/// the +40CCC0 gate then becomes 2 and returns 1. State 2 needs the +40CB50
/// gate then becomes 1 and returns 0, else stays 2 and returns 1. Any other
/// state becomes 2, returns 0, and with byte +1448 & 2 fires the +4F4590
/// event with dword_7C4CF0 and moves to state 1.
pub fn sub_41bc40(
    gate_401300: bool,
    state_1468: i32,
    gate_40ccc0: bool,
    gate_40cb50: bool,
    flag_1448_bit1: bool,
    global_7c4cf0: i32,
) -> StateTick159 {
    if !gate_401300 {
        return StateTick159 {
            state_1468,
            returned: 0,
            event_4f4590: None,
        };
    }
    if state_1468 == 1 {
        if gate_40ccc0 {
            return StateTick159 {
                state_1468: 2,
                returned: 1,
                event_4f4590: None,
            };
        }
        return StateTick159 {
            state_1468,
            returned: 0,
            event_4f4590: None,
        };
    }
    if state_1468 == 2 {
        if gate_40cb50 {
            return StateTick159 {
                state_1468: 1,
                returned: 0,
                event_4f4590: None,
            };
        }
        return StateTick159 {
            state_1468: 2,
            returned: 1,
            event_4f4590: None,
        };
    }
    if flag_1448_bit1 {
        StateTick159 {
            state_1468: 1,
            returned: 0,
            event_4f4590: Some(global_7c4cf0),
        }
    } else {
        StateTick159 {
            state_1468: 2,
            returned: 0,
            event_4f4590: None,
        }
    }
}

/// `sub_4205E0`: only runs when `dword_7C3C18 == 0`. A nonzero +5CEA5C calls
/// the first subroutine; an active audio flag plus nonzero +5CEA7C clears
/// that flag and returns the second subroutine's result (overriding).
pub fn sub_4205e0(
    locked_7c3c18: bool,
    flag_5cea5c: bool,
    active_5aebf8: bool,
    flag_5cea7c: &mut i32,
    result_a: i32,
    result_b: i32,
) -> Option<i32> {
    if locked_7c3c18 {
        return None;
    }
    let mut result = None;
    if flag_5cea5c {
        result = Some(result_a);
    }
    if active_5aebf8 && *flag_5cea7c != 0 {
        *flag_5cea7c = 0;
        result = Some(result_b);
    }
    result
}

/// `sub_43AEA0`: copies 0x50 bytes from `[a1+4]+248` into `a1+120` (the
/// following sub_439FE0(a2, a1+120) call is external to the copy).
pub fn sub_43aea0(src_248: &[u8; 0x50], dst_120: &mut [u8; 0x50]) {
    *dst_120 = *src_248;
}

/// `sub_407C60`: unpack the 20-byte-strided record at the +1736 index:
/// byte 0, u16 at byte 2 (HIWORD of the first dword), u16 at byte 4 (HIWORD
/// of the dword at byte 2), byte 6. These are passed to sub_407B10.
pub fn sub_407c60_entry(table: &[u8], index: usize) -> Option<(u8, u16, u16, u8)> {
    let base = index.checked_mul(20)?;
    let rec = table.get(base..base + 7)?;
    Some((
        rec[0],
        u16::from_le_bytes([rec[2], rec[3]]),
        u16::from_le_bytes([rec[4], rec[5]]),
        rec[6],
    ))
}

/// `sub_404360`: road node is the first dword of the pointer at a1+1908
/// shifted right by 16; the raw pointer dword is passed through unchanged.
pub fn sub_404360(block_first_dword: i32, raw_ptr_dword: i32) -> (i32, i32) {
    (block_first_dword >> 16, raw_ptr_dword)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComboState159 {
    pub timer_1680: i32,
    pub last_target_1456: i32,
    pub streak_1684: i32,
}

/// `sub_40A560`: combo/punishment counter. Closed by global `dword_7C4D14`,
/// nonzero +1680, missing racer flag bits (a2 & 4, a1 & 8), a2 & 0x20, or a
/// nonzero +41DD20 result. A different target resets the streak; each hit
/// increments it. Above the 24*+488 table limit, set the cooldown timer from
/// the companion table, reset the streak, and return the timer value.
pub fn sub_40a560(
    global_7c4d14: bool,
    state: &mut ComboState159,
    a1_flags_504: u8,
    a2_flags_504: u8,
    a2_id: i32,
    table_limit: i32,
    table_timer: i32,
    call_41dd20_result: i32,
) -> Option<i32> {
    if global_7c4d14 || state.timer_1680 > 0 {
        return None;
    }
    if a2_flags_504 & 4 == 0
        || a1_flags_504 & 8 == 0
        || a2_flags_504 & 0x20 != 0
        || call_41dd20_result != 0
    {
        return None;
    }
    state.timer_1680 = 0;
    if state.last_target_1456 != a2_id {
        state.last_target_1456 = a2_id;
        state.streak_1684 = 0;
    }
    state.streak_1684 += 1;
    if state.streak_1684 > table_limit {
        state.timer_1680 = table_timer;
        state.streak_1684 = 0;
        return Some(table_timer);
    }
    None
}

/// `sub_419880`: when word +420 is zero and float +128 is strictly greater
/// than the threshold (`dbl_591ED8` = 0.9 in the retail image, parameterised here),
/// clear +1496, set byte +1105 to -1 (0xFF), and run the two side calls.
pub fn sub_419880(
    word_420: u16,
    value_128: f32,
    threshold: f32,
    field_1496: &mut i32,
    byte_1105: &mut u8,
) -> bool {
    if word_420 == 0 && value_128 > threshold {
        *field_1496 = 0;
        *byte_1105 = 0xFF;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // IDA-read literal constants from the retail image (little-endian doubles):
    // 0x591ED8 = 0.9, 0x591FE8 = 0.9, 0x591FF0 = 0.6, 0x591FB0 = 0.5,
    // 0x591FB8 = -0.5, 0x591F98 = 1/6, 0x59111F = 6.5.
    const DBL_591ED8: f32 = 0.9;
    const DBL_591FE8: f32 = 0.9;
    const DBL_591FF0: f32 = 0.6;
    const DBL_591FB0: f32 = 0.5;
    const DBL_591FB8: f32 = -0.5;
    const DBL_591F98: f64 = 0.16666666666666666;
    const DBL_59111F: f32 = 6.5;

    #[test]
    fn voice_gain_pan_and_release_ranges_match_decompile() {
        assert_eq!(
            sub_42e1f0(false, 1, 10, 9, 7, 1024, 256),
            VoiceUpdate159::Inactive
        );
        assert_eq!(
            sub_42e1f0(true, -1, 10, 9, 7, 1024, 256),
            VoiceUpdate159::NoVoice
        );
        let normal = sub_42e1f0(true, 1, 200, 9, 7, 1024, 256);
        assert_eq!(
            normal,
            VoiceUpdate159::Applied(VoiceSetting159 {
                level: 200,
                flag: 9
            })
        );
        // 33 * 1024 * 256 >> 14 = 528, low byte = 16.
        let special = sub_42e1f0(true, 7, 33, 9, 7, 1024, 256);
        assert_eq!(
            special,
            VoiceUpdate159::Applied(VoiceSetting159 { level: 16, flag: 9 })
        );
        // 10 * 50 * 16384 >> 14 = 500, low byte = 244, high byte = 64.
        assert_eq!(sub_42e0f0(false, 10, 16384), None);
        assert_eq!(
            sub_42e0f0(true, 10, 16384),
            Some(VoiceSetting159 {
                level: 244,
                flag: 64
            })
        );
        // 100 * 127 * 16384 >> 14 = 12700, low byte = 156.
        assert_eq!(sub_42e290(false, 100, 7, 16384), None);
        assert_eq!(
            sub_42e290(true, 100, 7, 16384),
            Some(VoiceSetting159 {
                level: 156,
                flag: 7
            })
        );
        assert_eq!(sub_413330(0, 47), (43, 49152));
        assert_eq!(sub_413330(2, 47), (43, 0));
        assert_eq!(sub_413330(1, 47), (43, 0x3FFF));
        assert_eq!(sub_41f4c0(true, 5, 200), VolumeDispatch159::SpecialMode);
        assert_eq!(sub_41f4c0(false, 5, 200), VolumeDispatch159::Direct(5));
        assert_eq!(sub_41f4c0(false, 0, 200), VolumeDispatch159::Volume(127));
        assert_eq!(sub_41f4c0(false, 0, 128), VolumeDispatch159::Volume(100));
        let mut deadline = 100;
        assert_eq!(sub_413e80(0, 99, &mut deadline), None);
        assert_eq!(deadline, 100);
        assert_eq!(sub_413e80(0, 100, &mut deadline), Some(39));
        assert_eq!(deadline, 220);
        assert_eq!(sub_413e80(0, 219, &mut deadline), None);
        assert_eq!(sub_413e80(1, 500, &mut deadline), Some(40));
        assert_eq!(deadline, 620);
        let reset = sub_42ed40(5);
        assert_eq!(
            (
                reset.field_5cf348,
                reset.field_5cf360,
                reset.field_5aed50,
                reset.field_5aed68,
                reset.field_5cf378,
                reset.released_voice
            ),
            (0, 0, 240, 120, 0, 5)
        );
        let mut ids = Vec::new();
        let last = sub_42e790(|i| ids.push(i));
        assert_eq!(last, 38);
        assert_eq!(ids.len(), 33);
        assert_eq!((ids[0], ids[7], ids[8], ids[32]), (4, 11, 14, 38));
        assert!(!ids.contains(&12) && !ids.contains(&13) && !ids.contains(&39));
        assert_eq!(
            sub_421c10(true, false, 7, 0, 777, false, false, 0, 100),
            None
        );
        assert_eq!(
            sub_421c10(false, false, 7, 0, 777, false, false, 0, 100),
            Some(PanDispatch159 {
                path_a1: 7,
                pan: 777
            })
        );
        assert_eq!(
            sub_421c10(false, true, 7, 0, 777, true, false, 0, 100),
            Some(PanDispatch159 {
                path_a1: 21,
                pan: 49152
            })
        );
        assert_eq!(
            sub_421c10(false, true, 7, 0, 777, false, false, 0, 100),
            Some(PanDispatch159 {
                path_a1: 7,
                pan: 0x3FFF
            })
        );
        assert_eq!(
            sub_421c10(false, false, 7, 4, 777, false, true, 150, 100),
            Some(PanDispatch159 {
                path_a1: 7,
                pan: 777
            })
        );
        assert_eq!(
            sub_421c10(false, false, 7, 4, 777, false, true, 151, 100),
            None
        );
        assert_eq!(
            sub_421c10(false, false, 7, 0, 777, false, false, 151, 100),
            Some(PanDispatch159 {
                path_a1: 7,
                pan: 777
            })
        );
    }

    #[test]
    fn mask_gap_and_distance_guards_match_decompile() {
        assert!(!sub_41de40(0));
        assert!(!sub_41de40(0xFFFF_FFFF));
        assert!(!sub_41de40(0x0000_0001));
        assert!(!sub_41de40(0x7E));
        assert!(sub_41de40(0xE7));
        assert!(sub_41de40(0x8000_0001));
        let mut positions = Vec::new();
        let has_gap = sub_41dda0(0, 10, |pos| {
            positions.push(pos);
            matches!(pos, 9)
        });
        assert!(has_gap);
        assert_eq!(positions, vec![8, 9, 0, 1, 2]);
        assert!(!sub_41dda0(0, 10, |_| false));
        assert!(!sub_41e6b0(true, false));
        assert!(!sub_41e6b0(false, true));
        assert!(!sub_41e6b0(true, true));
        assert!(sub_41e6b0(false, false));
        assert!(sub_41e620(149.0, 0, false, DBL_591FE8, false, DBL_591FF0));
        assert!(!sub_41e620(150.0, 0, false, DBL_591FE8, false, DBL_591FF0));
        assert!(sub_41e620(149.0, 1, true, DBL_591FE8, true, DBL_591FF0));
        // 150 * 0.9 = 135; both multipliers: 135 * 0.6 = 81.
        assert!(!sub_41e620(135.0, 0, true, DBL_591FE8, false, DBL_591FF0));
        assert!(sub_41e620(134.9, 0, true, DBL_591FE8, false, DBL_591FF0));
        assert!(!sub_41e620(81.0, 0, true, DBL_591FE8, true, DBL_591FF0));
        assert!(sub_41e620(80.9, 0, true, DBL_591FE8, true, DBL_591FF0));
        let mut table = [0u32; 3];
        table[1] = 42;
        let mut slot = LookupSlot159::default();
        assert_eq!(sub_41e9f0(Some(3), 1, &table, &mut slot, 900), Some(3));
        assert_eq!(
            (slot.key, slot.tick, slot.state, slot.flag_a, slot.flag_b),
            (42, 900, 2, 1, 0)
        );
        assert_eq!(sub_41e9f0(Some(3), 0, &table, &mut slot, 900), None);
        assert_eq!(slot.key, 0);
        assert_eq!(sub_41e9f0(Some(3), 256, &table, &mut slot, 900), None);
        assert_eq!(sub_41e9f0(None, 1, &table, &mut slot, 900), None);
        let make = |state: i32, field2: i32, count: usize| PoolSlot159 {
            state,
            field2,
            count,
            referenced_flags: vec![true; 3],
        };
        let mut fresh = [make(1, 9, 3), make(1, 8, 2), make(0, 7, 1), make(2, 6, 3)];
        assert_eq!(sub_4084b0(&mut fresh), Some(2));
        assert_eq!((fresh[2].state, fresh[2].field2), (1, 0));
        let mut recycle = [make(1, 9, 3), make(2, 7, 2), make(1, 5, 1), make(2, 4, 3)];
        assert_eq!(sub_4084b0(&mut recycle), Some(1));
        assert_eq!(
            (recycle[1].state, recycle[1].field2, recycle[1].count),
            (1, 0, 0)
        );
        assert_eq!(recycle[1].referenced_flags, vec![false, false, true]);
        let mut none = [make(1, 1, 1), make(1, 1, 1), make(1, 1, 1), make(1, 1, 1)];
        assert_eq!(sub_4084b0(&mut none), None);
    }

    #[test]
    fn numeric_step_clamp_and_ratio_formulas_match_decompile() {
        assert_eq!(sub_427670_volume(0, false), 127);
        assert_eq!(sub_427670_volume(2812, false), 63);
        assert_eq!(sub_427670_volume(5625, false), 0);
        assert_eq!(sub_427670_volume(6000, false), 0);
        assert_eq!(sub_427670_volume(5000, true), 63);
        assert_eq!(sub_427670_volume(10000, true), 0);
        assert_eq!(sub_40fe70(0.0, 10.0, 3.0, false), 3.0);
        assert_eq!(sub_40fe70(9.0, 10.0, 3.0, false), 10.0);
        assert_eq!(sub_40fe70(10.0, 0.0, 3.0, false), 7.0);
        assert_eq!(sub_40fe70(1.0, 0.0, 3.0, false), 0.0);
        assert_eq!(sub_40fe70(5.0, 10.0, 3.0, true), 10.0);
        let ratio = sub_43eca0([1, 2, 3], 5.0, 3.0);
        assert_eq!(ratio.xyz_20, [1, 2, 3]);
        assert_eq!(ratio.ratio_84, 5.0 / 3.0);
        assert_eq!(sub_43eca0([0; 3], 5.0, 6.0).ratio_84, 0.0);
        assert_eq!(sub_43eca0([0; 3], 5.0, 0.0).ratio_84, 0.0);
        assert_eq!(sub_43eca0([0; 3], 5.0, -2.0).ratio_84, -2.5);
        assert_eq!(sub_401670(25.0, 20.0, false, false), 20.0);
        assert_eq!(sub_401670(12.0, 20.0, false, false), 12.0);
        assert_eq!(sub_401670(25.0, 20.0, true, false), -20.0);
        assert_eq!(sub_401670(25.0, 20.0, false, true), -20.0);
        assert_eq!(sub_401670(25.0, 20.0, true, true), 20.0);
        assert_eq!(sub_404680(false, true, 7.0, DBL_59111F, 2000, 0, 3), None);
        assert_eq!(
            sub_404680(true, true, DBL_59111F, DBL_59111F, 2000, 0, 3),
            None
        );
        assert_eq!(
            sub_404680(true, true, 7.0, DBL_59111F, 1641, 1000, 1),
            Some(24)
        );
        assert_eq!(sub_404680(true, true, 7.0, DBL_59111F, 1640, 1000, 1), None);
        assert_eq!(
            sub_404680(true, true, 7.0, DBL_59111F, 2561, 0, 3),
            Some(24)
        );
        assert_eq!(sub_404680(true, true, 7.0, DBL_59111F, 2560, 0, 3), None);
        let mut rs = RacerReset159 {
            handler_1460: 111,
            contender_1456: 222,
            flags_1732: 0xFFFF,
            flags_1449: 0xFF,
            mode_1772: 333,
        };
        sub_401b90(&mut rs);
        assert_eq!(
            (
                rs.handler_1460,
                rs.contender_1456,
                rs.flags_1732,
                rs.flags_1449,
                rs.mode_1772
            ),
            (0, 0, 0xF30F, 0xC3, 0)
        );
    }

    #[test]
    fn score_timer_combo_and_event_guards_match_decompile() {
        let base = ScoreInputs159 {
            mode_684: 0,
            penalty_100: 0,
            eligible: true,
            target_racer: false,
            flag_36: 0,
            flag_504_bit4: false,
            flag_1449_bit1: false,
            progress_60: 3,
            count_20: 2,
            count_40: 3,
            frac_44: 0.5,
        };
        assert_eq!(sub_402970(&base), 18);
        let mut top = ScoreInputs159 {
            target_racer: true,
            flag_36: 1,
            flag_504_bit4: true,
            flag_1449_bit1: true,
            count_20: 5,
            count_40: 7,
            frac_44: 0.75,
            ..base
        };
        assert_eq!(sub_402970(&top), 452);
        top.progress_60 = 8;
        assert_eq!(sub_402970(&top), 411);
        assert_eq!(
            sub_402970(&ScoreInputs159 {
                mode_684: 4,
                ..base
            }),
            0
        );
        assert_eq!(
            sub_402970(&ScoreInputs159 {
                penalty_100: 1,
                ..base
            }),
            0
        );
        assert_eq!(
            sub_402970(&ScoreInputs159 {
                eligible: false,
                ..base
            }),
            0
        );
        assert_eq!(sub_40d080(0, true, 101, 100), TimerAction159::Idle);
        assert_eq!(sub_40d080(1, true, 101, 100), TimerAction159::CallRewind);
        assert_eq!(sub_40d080(1, true, 100, 100), TimerAction159::ClearTimer);
        assert_eq!(sub_40d080(1, false, 500, 100), TimerAction159::ClearTimer);
        let mut flag = 1;
        let mut value = 123;
        assert_eq!(sub_4206b0(&mut flag, &mut value, 7, 9), 9);
        assert_eq!((flag, value), (0, -1));
        let mut flag0 = 0;
        let mut value0 = 123;
        assert_eq!(sub_4206b0(&mut flag0, &mut value0, 7, 9), 7);
        assert_eq!((flag0, value0), (0, 123));
        let mut combo = ComboState159::default();
        assert_eq!(sub_40a560(false, &mut combo, 0x08, 0x04, 5, 2, 30, 0), None);
        assert_eq!(
            combo,
            ComboState159 {
                timer_1680: 0,
                last_target_1456: 5,
                streak_1684: 1
            }
        );
        assert_eq!(sub_40a560(false, &mut combo, 0x08, 0x04, 5, 2, 30, 0), None);
        assert_eq!(combo.streak_1684, 2);
        assert_eq!(
            sub_40a560(false, &mut combo, 0x08, 0x04, 5, 2, 30, 0),
            Some(30)
        );
        assert_eq!(
            combo,
            ComboState159 {
                timer_1680: 30,
                last_target_1456: 5,
                streak_1684: 0
            }
        );
        assert_eq!(sub_40a560(false, &mut combo, 0x08, 0x04, 5, 2, 30, 0), None);
        assert_eq!(combo.timer_1680, 30);
        assert_eq!(sub_40a560(true, &mut combo, 0x08, 0x04, 5, 2, 30, 0), None);
        let mut unchanged = ComboState159::default();
        assert_eq!(
            sub_40a560(false, &mut unchanged, 0x08, 0x04, 5, 2, 30, 1),
            None
        );
        assert_eq!(
            sub_40a560(false, &mut unchanged, 0x00, 0x04, 5, 2, 30, 0),
            None
        );
        assert_eq!(
            sub_40a560(false, &mut unchanged, 0x08, 0x24, 5, 2, 30, 0),
            None
        );
        assert_eq!(
            sub_40a560(false, &mut unchanged, 0x08, 0x00, 5, 2, 30, 0),
            None
        );
        assert_eq!(unchanged, ComboState159::default());
        let mut f = 9;
        let mut b = 9;
        assert!(sub_419880(0, 1.5, DBL_591ED8, &mut f, &mut b));
        assert_eq!((f, b), (0, 0xFF));
        let mut f = 9;
        let mut b = 9;
        assert!(!sub_419880(0, DBL_591ED8, DBL_591ED8, &mut f, &mut b));
        assert!(!sub_419880(1, 2.0, DBL_591ED8, &mut f, &mut b));
        assert_eq!((f, b), (9, 9));
    }

    #[test]
    fn pose_progress_lookup_and_table_extraction_match_decompile() {
        let mut aim = AimState159 {
            direction_76: [1.0, 2.0, -3.0],
            speed_2084: 2.5,
            position_20: [9.0; 3],
            zero_88: [7; 3],
            zero_420: 7,
            zero_1296: 7,
            zero_1300: 7,
            zero_1496: 7,
        };
        sub_419780(&mut aim);
        assert_eq!(aim.position_20, [2.5, 5.0, -7.5]);
        assert_eq!(
            (
                aim.zero_88,
                aim.zero_420,
                aim.zero_1296,
                aim.zero_1300,
                aim.zero_1496
            ),
            ([0; 3], 0, 0, 0, 0)
        );
        let g = sub_41ac70(true, true, -256).unwrap();
        assert_eq!(
            g,
            GateResult159 {
                first_call_arg: Some(-512),
                magnitude: 256,
                cleared: true
            }
        );
        assert!(!sub_41ac70(true, false, 300).unwrap().cleared);
        assert!(!sub_41ac70(true, false, 200).unwrap().cleared);
        assert!(sub_41ac70(true, false, 201).unwrap().cleared);
        assert!(sub_41ac70(true, false, -299).unwrap().cleared);
        assert_eq!(sub_41ac70(false, true, -256), None);
        assert_eq!(
            sub_41ca10(12.0, 1.0, DBL_591F98, 0, 150, 0, false, false, 0, 1000),
            2
        );
        assert_eq!(
            sub_41ca10(1000.0, 1.0, DBL_591F98, 0, 150, 0, false, false, 0, 1000),
            150
        );
        assert_eq!(
            sub_41ca10(12.0, 1.0, DBL_591F98, 0, 150, 0, false, false, 999, 1000),
            1
        );
        assert_eq!(
            sub_41ca10(12.0, 1.0, DBL_591F98, 0, 150, 0, true, false, 1, 1000),
            999
        );
        assert_eq!(
            sub_41ca10(12.0, 1.0, DBL_591F98, 0, 150, 1, false, true, 999, 1000),
            1
        );
        assert_eq!(
            sub_41ca10(12.0, 1.0, DBL_591F98, 10, 150, 0, false, false, 0, 1000),
            10
        );
        let mut table = vec![0i32; 151];
        table[150] = 0x1234;
        assert_eq!(sub_41d060(true, 150, &table), -1);
        assert_eq!(sub_41d060(false, 150, &table), 0x1234);
        let idx = sub_41ca10(900.0, 1.0, DBL_591F98, 0, 150, 0, false, false, 0, 1000);
        assert_eq!(idx, 150);
        assert_eq!(sub_41d060(false, idx, &table), 0x1234);
        let mut seen = Vec::new();
        let out = sub_41d0d0(10, 5.0, 2.0, DBL_591FB0, DBL_591FB8, |pos, angle| {
            seen.push((pos, angle));
            pos * 1000 + (angle * 10.0) as i32
        });
        assert_eq!(out, [10050, 10035, 10065]);
        assert_eq!(seen, vec![(10, 5.0), (10, 3.5), (10, 6.5)]);
        let mut bytes = vec![0u8; 60];
        bytes[40] = 0x11;
        bytes[42] = 0x33;
        bytes[43] = 0x44;
        bytes[44] = 0x55;
        bytes[45] = 0x66;
        bytes[46] = 0x77;
        assert_eq!(
            sub_407c60_entry(&bytes, 2),
            Some((0x11, 0x4433, 0x6655, 0x77))
        );
        assert_eq!(sub_407c60_entry(&bytes, 3), None);
        assert_eq!(sub_404360(0x1234_5678, 0x00AB_CDEF), (0x1234, 0x00AB_CDEF));
        let src = [0x5Au8; 0x50];
        let src = std::array::from_fn::<u8, 0x50, _>(|i| src[i].wrapping_add(i as u8));
        let mut dst = [0u8; 0x50];
        sub_43aea0(&src, &mut dst);
        assert_eq!(dst, src);
        assert_eq!(dst[0x4F], 0x5A_u8.wrapping_add(0x4F));
    }

    #[test]
    fn action_masks_and_state_cleanup_match_decompile() {
        let bits: Vec<u32> = (0..24).map(|i| 1u32 << i).collect();
        let mut mask = 0;
        assert!(sub_4094d0(2, &mut mask, &bits));
        assert_eq!(mask, 4);
        assert!(!sub_4094d0(2, &mut mask, &bits));
        assert_eq!(mask, 4);
        assert!(sub_4094d0(17, &mut mask, &bits));
        assert_eq!(mask, 4 | (1 << 17));
        assert!(sub_4094d0(1, &mut mask, &bits));
        assert_eq!(mask, 4 | (1 << 17));
        let mut mask2 = 3;
        assert!(sub_4094d0(20, &mut mask2, &bits));
        assert_eq!(mask2, 3);
        let mut mask3 = (1 << 18) | 1;
        assert!(!sub_4094d0(18, &mut mask3, &bits));
        assert_eq!(mask3, (1 << 18) | 1);
        let mut flag = 0xFE;
        assert_eq!(sub_412240(&[false, false, true, true], &mut flag), Some(2));
        assert_eq!(flag, 0xFF);
        let mut flag = 0xFF;
        assert_eq!(sub_412240(&[false, false], &mut flag), None);
        assert_eq!(flag, 0xFE);
        let mut flag = 0;
        assert_eq!(sub_412240(&[true], &mut flag), Some(0));
        assert_eq!(flag, 1);
        assert_eq!(
            sub_41bc40(false, 1, true, true, true, 77),
            StateTick159 {
                state_1468: 1,
                returned: 0,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 1, false, true, false, 77),
            StateTick159 {
                state_1468: 1,
                returned: 0,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 1, true, false, false, 77),
            StateTick159 {
                state_1468: 2,
                returned: 1,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 2, true, false, false, 77),
            StateTick159 {
                state_1468: 2,
                returned: 1,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 2, false, true, false, 77),
            StateTick159 {
                state_1468: 1,
                returned: 0,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 0, false, false, false, 77),
            StateTick159 {
                state_1468: 2,
                returned: 0,
                event_4f4590: None
            }
        );
        assert_eq!(
            sub_41bc40(true, 5, false, false, true, 77),
            StateTick159 {
                state_1468: 1,
                returned: 0,
                event_4f4590: Some(77)
            }
        );
        let mut a7c = 5;
        assert_eq!(sub_4205e0(true, true, true, &mut a7c, 11, 22), None);
        assert_eq!(a7c, 5);
        assert_eq!(sub_4205e0(false, true, true, &mut a7c, 11, 22), Some(22));
        assert_eq!(a7c, 0);
        let mut a7c = 5;
        assert_eq!(sub_4205e0(false, true, false, &mut a7c, 11, 22), Some(11));
        assert_eq!(a7c, 5);
        let mut a7c = 0;
        assert_eq!(sub_4205e0(false, true, true, &mut a7c, 11, 22), Some(11));
        assert_eq!(sub_4205e0(false, false, true, &mut a7c, 11, 22), None);
    }
}
