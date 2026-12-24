//! Retail 4.50 alignment batch 188 (`0x00401000..0x00480000`).
//!
//! Every function was selected from `docs/data/function_inventory.json` rows
//! that were still `untouched`, non-library, non-thunk, had Hex-Rays output in
//! `re/decompiled/all/`, and whose identifier did not occur in
//! `docs/FUNCTION_ALIGNMENT.md` or any `crates/**/*.rs` file at selection time.
//! Numeric constants tagged "pairfinal" were read from the process-memory dump
//! (`build/rdc/pairfinal.full.bin` through
//! `build/rdc/pairfinal.full.bin.ranges.json`); all floating constants keep
//! their original bit pattern.  Pure arithmetic or branch semantics have
//! numeric assertions; functions whose control flow is only partly modelled
//! are marked `partial` in the ledger.

/// Little-endian bit pattern helper for a pairfinal float.
const fn f32_bits(bits: u32) -> f32 {
    f32::from_bits(bits)
}

/// Little-endian bit pattern helper for a pairfinal double.
const fn f64_bits(bits: u64) -> f64 {
    f64::from_bits(bits)
}

fn wrap_once(value: i32, count: i32) -> i32 {
    if value < 0 {
        value + count
    } else if value >= count {
        value - count
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x00401CD0 - gear/engine ratio and signed visual offsets
// ---------------------------------------------------------------------------

/// pairfinal `dbl_591057` = 0.00097656 (0x3f4ffffa1a9c4774).
pub const SUB_401CD0_POSITIVE_SLOPE: f64 = f64_bits(0x3f4f_fffa_1a9c_4774);
/// pairfinal `dbl_59105F` = 1/1024 (0x3f50000000000000).
pub const SUB_401CD0_NEGATIVE_SLOPE: f64 = f64_bits(0x3f50_0000_0000_0000);
/// pairfinal `dbl_591067` = 0.5 (0x3fe0000000000000).
pub const SUB_401CD0_NEGATIVE_OFFSET: f64 = f64_bits(0x3fe0_0000_0000_0000);

/// `sub_401CD0` ratio: negative/non-positive indices are shifted by 512 and
/// mapped through `slope + 0.5`; positive indices use the smaller slope.
pub fn sub_401cd0_ratio(field520: i32) -> f64 {
    if field520 <= 0 {
        (f64::from(field520) + 512.0) * SUB_401CD0_NEGATIVE_SLOPE + SUB_401CD0_NEGATIVE_OFFSET
    } else {
        f64::from(field520) * SUB_401CD0_POSITIVE_SLOPE
    }
}

/// `sub_401CD0` visual terms: reverse playback selects `(-2.0, -0.2)`,
/// forward playback selects `(2.0, 0.2)`.  Returns `(v4, v10)` where
/// `v4 = f32(ratio) + v8`.
pub fn sub_401cd0_visual(field520: i32, reverse: bool) -> (f32, f32) {
    let v11 = sub_401cd0_ratio(field520) as f32;
    let (v10, v8) = if reverse {
        (-2.0_f32, -0.2_f32)
    } else {
        (2.0_f32, 0.2_f32)
    };
    (v11 + v8, v10)
}

// ---------------------------------------------------------------------------
// 0x00402400 - close-range and health gates
// ---------------------------------------------------------------------------

/// pairfinal `dword_5CBC08` as a float = 11.175749778747559 (0x4132cfdf).
pub const SUB_402400_LOW_HEALTH: f32 = f32_bits(0x4132_cfdf);
/// pairfinal `dbl_59106F` = 16.0.
pub const SUB_402400_CLOSE_RANGE: f64 = 16.0;
/// pairfinal `dbl_591077` = 0.2.
pub const SUB_402400_HEALTH_FLOOR: f64 = 0.2;

/// `sub_402400` distance/health test that precedes the cooldown branch.
pub fn sub_402400_close_and_weak(distance: f32, link_health: f32) -> bool {
    distance < 20.0 && link_health <= SUB_402400_LOW_HEALTH
}

/// `sub_402400` cooldown contrast `dword_853B5C > v11[2]`.
pub fn sub_402400_cooldown_elapsed(tick: i32, expiry: i32) -> bool {
    tick > expiry
}

// ---------------------------------------------------------------------------
// 0x004026B0 - mode-1 speed/energy driver
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59107F` = 4.0 (0x4010000000000000).
pub const SUB_4026B0_FAST_SLOPE: f64 = 4.0;
/// pairfinal `dbl_591087` = 0.08 (0x3fb47ae147ae147b).
pub const SUB_4026B0_SLOW_SLOPE: f64 = f64_bits(0x3fb4_7ae1_47ae_147b);

/// `sub_4026B0` mode-1 branch: when the fast flag is set the value is
/// `dword_5CB41C * 4.0`; otherwise it is `target_speed * (0.08 * ticks + 1)`.
pub fn sub_4026b0_mode1_speed(
    field2100: u32,
    fast_flag: i32,
    ticks: i32,
    target_speed: f32,
) -> Option<f32> {
    if field2100 != 1 {
        return None;
    }
    if fast_flag != 0 {
        Some((f64::from(ticks) * SUB_4026B0_FAST_SLOPE) as f32)
    } else {
        let factor = (f64::from(ticks) * SUB_4026B0_SLOW_SLOPE + 1.0) as f32;
        Some(target_speed * factor)
    }
}

// ---------------------------------------------------------------------------
// 0x00402C40 - distance-to-track gate and 0.8 energy scale
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5910B7` = 0.8 (0x3fe999999999999a).
pub const SUB_402C40_SCALE_DOWN: f64 = f64_bits(0x3fe9_9999_9999_999a);

/// `sub_402C40` small-distance gate `|dword_5CB41C| <= 13`.
pub fn sub_402c40_near_track(dword_5cb41c: i32) -> bool {
    dword_5cb41c.abs() <= 13
}

/// `sub_402C40` final multiply when `dword_7C4CF8 != 0`, the linked car has
/// bit 2 and `field1524 == 0`.
pub fn sub_402c40_adjust(field2052: f32, flag_7c4cf8: bool, link_ok: bool) -> f32 {
    if flag_7c4cf8 && link_ok {
        (f64::from(field2052) * SUB_402C40_SCALE_DOWN) as f32
    } else {
        field2052
    }
}

// ---------------------------------------------------------------------------
// 0x004032F0 - crossing gate and direction-dependent toggle
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5910C7` = 3.0 (0x4008000000000000).
pub const SUB_4032F0_SPEED_GATE: f64 = 3.0;

/// `sub_4032F0` preconditions: linked speed at least 3.0 and both cars point
/// to opposite sides of zero.
pub fn sub_4032f0_crossing(link_speed: f32, link_negative: bool, own_negative: bool) -> bool {
    f64::from(link_speed) >= SUB_4032F0_SPEED_GATE && link_negative != own_negative
}

/// `sub_4032F0` final branch.  `v5` is the truncated crossing measure and
/// `own_flag` is bit 2 of `a1+1449`.
pub fn sub_4032f0_trigger(
    dword_5cb418: i32,
    dword_5cb41c: i32,
    v5: i32,
    helper_ok: bool,
    own_flag: bool,
) -> bool {
    if !helper_ok {
        return false;
    }
    if dword_5cb418 != 0 {
        -v5 < dword_5cb41c && own_flag
    } else {
        dword_5cb41c < v5 && !own_flag
    }
}

// ---------------------------------------------------------------------------
// 0x004038F0 - state thresholds and status-mask clears
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5910EF` = 0.2.
pub const SUB_4038F0_THRESH_20: f64 = f64_bits(0x3fc9_9999_9999_999a);
/// pairfinal `dbl_5910F7` = 0.4.
pub const SUB_4038F0_THRESH_40: f64 = f64_bits(0x3fd9_9999_9999_999a);
/// pairfinal `dbl_5910FF` = 1.2.
pub const SUB_4038F0_THRESH_120: f64 = f64_bits(0x3ff3_3333_3333_3333);
/// pairfinal `dbl_591107` = 22.3515.
pub const SUB_4038F0_THRESH_223515: f64 = 22.3515;
/// pairfinal `dbl_59110F` = 3.0.
pub const SUB_4038F0_THRESH_30: f64 = 3.0;
/// pairfinal `dword_5CBC94` = 0x00004000.
pub const SUB_4038F0_CLEAR_A: u32 = 0x0000_4000;
/// pairfinal `dword_5CBC98` = 0x00008000.
pub const SUB_4038F0_CLEAR_B: u32 = 0x0000_8000;
/// pairfinal `dword_5CBC5C` = 0x01000000.
pub const SUB_4038F0_CLEAR_C: u32 = 0x0100_0000;

/// Mutable fields read by `sub_4038F0`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sub4038f0Entity {
    pub field128: f32,
    pub field220: f32,
    pub field2084: f32,
    pub word420: u16,
    pub flags1452: u32,
}

/// `sub_4038F0` with its `sub_41E620` target test supplied as `link_ok`.
/// Emits the `sub_409600` event ids `0`, `14` and `15` through `event`.
pub fn sub_4038f0_run(
    a1: &mut Sub4038f0Entity,
    linked: Option<&mut Sub4038f0Entity>,
    link_ok: bool,
    event: &mut impl FnMut(u8),
) {
    if let Some(v3) = linked {
        if link_ok {
            if f64::from(v3.field128) >= SUB_4038F0_THRESH_20 || v3.word420 != 0 {
                v3.flags1452 &= !SUB_4038F0_CLEAR_A;
            } else {
                event(14);
            }
            if f64::from(v3.field128) > SUB_4038F0_THRESH_40
                && f64::from(v3.field220) > SUB_4038F0_THRESH_120
                && f64::from(v3.field2084) > SUB_4038F0_THRESH_223515
                && v3.word420 != 0
            {
                event(15);
            } else {
                v3.flags1452 &= !SUB_4038F0_CLEAR_B;
            }
        }
    }
    if f64::from(a1.field128) < SUB_4038F0_THRESH_20
        && f64::from(a1.field2084) < SUB_4038F0_THRESH_30
        && a1.word420 == 0
    {
        event(0);
        return;
    }
    a1.flags1452 &= !SUB_4038F0_CLEAR_C;
}

// ---------------------------------------------------------------------------
// 0x00403CD0 - absent-slot trigger and bit-8 latch
// ---------------------------------------------------------------------------

/// `sub_403CD0` returns whether the zero slot triggered the three callbacks;
/// the bit-8 latch is always set.
pub fn sub_403cd0_trigger(slot_present: bool, flags1733: &mut u8) -> bool {
    let triggered = !slot_present;
    *flags1733 |= 8;
    triggered
}

// ---------------------------------------------------------------------------
// 0x00405790 - closest of three wrapped track samples
// ---------------------------------------------------------------------------

/// `sub_405790` selection.  `half` is `(*(int *)(packed + 2) >> 16)` and the
/// three candidate indices are `base`, `base + half/2`, `base + half` with a
/// single wrap at `points.len()`.  The original stores the *third* squared
/// distance in field 676 regardless of which candidate won; that value is
/// returned as the second tuple element.
pub fn sub_405790_pick(
    center: (f32, f32),
    points: &[(f32, f32)],
    base: i32,
    half: i32,
) -> Option<(i32, f32, f32)> {
    let count = points.len() as i32;
    if count <= 0 {
        return None;
    }
    let at = |index: i32| points[index as usize];
    let idx0 = wrap_once(base, count);
    let idx1 = wrap_once(base + half / 2, count);
    let idx2 = wrap_once(base + half, count);
    let delta = |index: i32| {
        let (x, z) = at(index);
        (x - center.0, z - center.1)
    };
    let (dx0, dz0) = delta(idx0);
    let (dx1, dz1) = delta(idx1);
    let (dx2, dz2) = delta(idx2);
    let d0 = dx0 * dx0 + dz0 * dz0;
    let d1 = dx1 * dx1 + dz1 * dz1;
    let d2 = dx2 * dx2 + dz2 * dz2;
    let mut best = d0;
    let mut chosen = 0;
    if d1 < best {
        best = d1;
        chosen = 1;
    }
    if d2 < best {
        best = d2;
        chosen = 2;
    }
    let index = [idx0, idx1, idx2][chosen];
    Some((index, d2, best))
}

// ---------------------------------------------------------------------------
// 0x00405F30 - pursuit trigger and bit-4 latch
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59115F` = 0.2.
pub const SUB_405F30_SPEED_GATE: f64 = f64_bits(0x3fc9_9999_9999_999a);
/// pairfinal `dbl_591167` = 0.75.
pub const SUB_405F30_DISTANCE_GATE: f64 = f64_bits(0x3fe8_0000_0000_0000);

/// `sub_405F30` gating sequence.  Returns whether the bit-4 latch ends up set
/// and whether the outer block executed (clear + possible set).
pub fn sub_405f30_run(
    link_present: bool,
    flag_7c4d30: u32,
    dword_5cbc3c: i32,
    field812: f32,
    distance: f32,
    link_flags1692: &mut u8,
) -> bool {
    if !link_present || flag_7c4d30 & 0x20 == 0 {
        return false;
    }
    *link_flags1692 &= !4;
    if i64::from(dword_5cbc3c) < 1_114_636_288 && f64::from(field812) < SUB_405F30_SPEED_GATE {
        if f64::from(distance) > SUB_405F30_DISTANCE_GATE {
            *link_flags1692 |= 4;
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 0x00406C00 - derived distances and the 500-unit bit-4 test
// ---------------------------------------------------------------------------

/// pairfinal float at `1140457472` = 500.0.
pub const SUB_406C00_RADIUS: f32 = 500.0;

/// `sub_406C00` numeric core.  The first rooted value is what the original
/// stores at `dword_5CBC3C`; the second rooted value (from the sampled
/// direction) is compared against 500.0 to set or clear bit 4 of `flags`.
pub fn sub_406c00_eval(
    dx: f32,
    dz: f32,
    direction_x: f32,
    direction_z: f32,
    flags: &mut u8,
) -> (f32, i32) {
    let first = (ds_q(dx) + ds_q(dz)).sqrt();
    let second = (ds_q(direction_x) + ds_q(direction_z)).sqrt();
    if second <= SUB_406C00_RADIUS {
        *flags |= 4;
    } else {
        *flags &= !4;
    }
    (first, 1)
}

fn ds_q(value: f32) -> f32 {
    value * value
}

// ---------------------------------------------------------------------------
// 0x00407BA0 - per-frame range timer state
// ---------------------------------------------------------------------------

/// `sub_407BA0` state initialisation on a 26-dword block.  Only `mem[0..=25]`
/// fields touched by the decompiled function are modelled.
pub fn sub_407ba0_init(mem: &mut [i32; 26], tick: i32, entity: i32) -> bool {
    let initialised = mem[0] == 0;
    if initialised {
        mem[0] = 1;
        mem[1] = tick;
        mem[2] = 0x00FF_FFFF;
        mem[15] = 0;
        mem[24] = 0;
        mem[25] = 0;
        mem[4] = entity;
    }
    mem[9] += 1;
    mem[10] = 0;
    mem[5] = 0;
    initialised
}

// ---------------------------------------------------------------------------
// 0x00408150 - find entities owned by a given sound/context pointer
// ---------------------------------------------------------------------------

/// Fields of one entity row used by `sub_408150`.
#[derive(Clone, Copy, Debug)]
pub struct Sub408150Entity {
    pub context: i32,
    pub mode: u8,
    pub field648: i32,
}

/// `sub_408150` scans all entities and returns the indices whose context
/// equals `own_context`, whose mode byte is 5 and whose field 648 is 3.
pub fn sub_408150_matches(own_context: i32, entities: &[Sub408150Entity]) -> Vec<usize> {
    entities
        .iter()
        .enumerate()
        .filter(|(_, e)| e.context == own_context && e.mode == 5 && e.field648 == 3)
        .map(|(i, _)| i)
        .collect()
}

// ---------------------------------------------------------------------------
// 0x004081D0 - first entity mode dispatch
// ---------------------------------------------------------------------------

/// `sub_4081D0` gate: at least one entity, a non-null field 664 and its first
/// byte not equal to 5.  The `field816 != 0` pre-call is returned separately.
pub fn sub_4081d0_decide(
    entity_count: i32,
    has_field664: bool,
    mode_byte: u8,
    field816_nonzero: bool,
) -> (bool, bool) {
    let dispatch = entity_count > 0 && has_field664 && mode_byte != 5;
    (dispatch, dispatch && field816_nonzero)
}

// ---------------------------------------------------------------------------
// 0x00408260 - per-mode inner-entity action list
// ---------------------------------------------------------------------------

/// `sub_408260` action order: 1 = `sub_407F30`, 2 = `sub_407C60`,
/// 3 = `sub_407B80`.
pub fn sub_408260_actions(mode: u8, inner_present: bool) -> Vec<u8> {
    match mode {
        3 | 5 => vec![2],
        4 => {
            if inner_present {
                vec![1, 2]
            } else {
                vec![2]
            }
        }
        7 => vec![3],
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// 0x00408380 - per-entity cleanup and 50-unit respawn calls
// ---------------------------------------------------------------------------

/// `sub_408380` returns how many entity rows were cleaned and how many
/// `sub_407AA0(0, 1, 50, 0, 1, 0)` calls were issued.
pub fn sub_408380_counts(clean_rows: usize, respawn_rows: i32) -> (usize, i32) {
    (clean_rows, if respawn_rows > 0 { respawn_rows } else { 0 })
}

// ---------------------------------------------------------------------------
// 0x0040B510 - equipment-loss event dispatch
// ---------------------------------------------------------------------------

/// `sub_40B510` dispatch counts.  Returns `(group1_calls, group2_calls,
/// event25_sent)`; when `dword_7C4BEC != 0` nothing is emitted.
pub fn sub_40b510_dispatch(
    flag_7c4bec: i32,
    byte1132: u8,
    byte1134: u8,
    flags504: u8,
    matched_entities: usize,
    slot_active: bool,
    slot_self_flag4: bool,
) -> (usize, usize, bool) {
    if flag_7c4bec != 0 {
        return (0, 0, false);
    }
    let mut group1 = 0;
    let mut event25 = false;
    if byte1132 != 0 {
        group1 = matched_entities;
        if matched_entities == 0 && flags504 & 4 != 0 && slot_active && !slot_self_flag4 {
            event25 = true;
        }
    }
    let group2 = if byte1134 != 0 { matched_entities } else { 0 };
    (group1, group2, event25)
}

// ---------------------------------------------------------------------------
// 0x0040B750 - detach children and clear the pending target
// ---------------------------------------------------------------------------

/// `sub_40B750` clears `field364` on every entity except `parent` whose
/// `field364 == parent`.  It always sends event 29, then clears `target1772`
/// unless `flag1732 & 0x10` is set.  Returns `(children_detached, cleared)`.
pub fn sub_40b750_detach(
    child_parents: &mut [i32],
    parent: i32,
    target1772: &mut i32,
    flag1732: u8,
) -> (usize, bool) {
    let mut detached = 0;
    for (index, field364) in child_parents.iter_mut().enumerate() {
        if index as i32 != parent && *field364 == parent {
            *field364 = 0;
            detached += 1;
        }
    }
    let cleared = *target1772 != 0 && flag1732 & 0x10 == 0;
    if cleared {
        *target1772 = 0;
    }
    (detached, cleared)
}

// ---------------------------------------------------------------------------
// 0x0040C1B0 - distance thresholds 65/50 and closing-speed maximum
// ---------------------------------------------------------------------------

/// `sub_40C1B0`: clears bit 2, sets it for any `|distance| <= 65`, and for
/// each `|distance| <= 50` raises `height_max` to `target_height - own_height`.
pub fn sub_40c1b0_update(
    flags1733: &mut u8,
    distances: &[i32],
    own_height: f32,
    target_heights: &[f32],
    height_max: &mut f32,
) {
    *flags1733 &= !2;
    for (distance, target_height) in distances.iter().zip(target_heights.iter()) {
        let magnitude = distance.abs();
        if magnitude <= 65 {
            *flags1733 |= 2;
        }
        if magnitude <= 50 {
            let value = *target_height - own_height;
            if *height_max < value {
                *height_max = value;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0040D0E0 - row-vector times 3x3 matrix and two timed actions
// ---------------------------------------------------------------------------

/// `sub_40D0E0` result: the three transformed coordinates plus the optional
/// `sub_40CF60(car, mode, 160)` action.
pub fn sub_40d0e0_transform(
    enabled: bool,
    matrix: [f32; 9],
    weights: [f32; 3],
    field2100: u32,
    field2084: f32,
) -> ([f32; 3], Option<(u32, i32)>) {
    if !enabled {
        return ([0.0; 3], None);
    }
    let x = weights[0] * matrix[1] + weights[1] * matrix[4] + weights[2] * matrix[7];
    let z = weights[0] * matrix[2] + weights[1] * matrix[5] + weights[2] * matrix[8];
    let y = weights[0] * matrix[0] + weights[1] * matrix[3] + weights[2] * matrix[6];
    let action = if field2100 == 1 {
        Some((1, 160))
    } else if field2100 == 0 && field2084 < 10.0 && z < 0.0 {
        Some((0, 160))
    } else {
        None
    };
    ([y, x, z], action)
}

// ---------------------------------------------------------------------------
// 0x0040D2E0 - steering-rate band selection and smoothing
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5914F8` = 10.0.
pub const SUB_40D2E0_DEADBAND: f64 = 10.0;
/// pairfinal `dbl_591500` = 0.4 and `dbl_591510` = 0.8.
pub const SUB_40D2E0_WIDE_SCALE: f64 = 0.4;
/// pairfinal `dbl_591508` = 20.0.
pub const SUB_40D2E0_CLOSE_BAND: f64 = 20.0;
/// pairfinal `dbl_591518` = 0.2, `dbl_591520` = 0.5.
pub const SUB_40D2E0_LOW_SCALE: f64 = 0.2;
/// pairfinal `dbl_591520` = 0.5.
pub const SUB_40D2E0_HIGH_SCALE: f64 = 0.5;
/// pairfinal `dbl_591510` = 0.8.
pub const SUB_40D2E0_WIDE_HIGH: f64 = 0.8;

/// `sub_40D2E0` chooses the two speed-looking bounds `(v14, v8)`.
pub fn sub_40d2e0_bands(field2052: f32, limit: f32, field376: i32, field2084: f32) -> (i32, i32) {
    if f64::from(field2052.abs()) <= f64::from(limit) + SUB_40D2E0_DEADBAND {
        (
            (f64::from(field376) * SUB_40D2E0_LOW_SCALE) as i32,
            (f64::from(field376) * SUB_40D2E0_HIGH_SCALE) as i32,
        )
    } else {
        let v8 = if f64::from(field2052.abs()) <= f64::from(field2084) + SUB_40D2E0_CLOSE_BAND {
            (f64::from(field376) * SUB_40D2E0_WIDE_HIGH) as i32
        } else {
            field376 - 200
        };
        ((f64::from(field376) * SUB_40D2E0_WIDE_SCALE) as i32, v8)
    }
}

/// `sub_40D2E0` final one-eighth slew toward `target`.
pub fn sub_40d2e0_slew(current: i32, target: i32) -> i32 {
    if target > current {
        current + ((target - current) >> 3)
    } else if target < current {
        current - ((current - target) >> 3)
    } else {
        current
    }
}

// ---------------------------------------------------------------------------
// 0x0040DFA0 - run-loop phase and wrapped difference
// ---------------------------------------------------------------------------

/// pairfinal `dbl_5915C8` = 0.00097656 (0x3f4ffffa1a9c4774).
pub const SUB_40DFA0_POSITIVE_SLOPE: f64 = f64_bits(0x3f4f_fffa_1a9c_4774);
/// pairfinal `dbl_5915D0` = 1/1024 (0x3f50000000000000).
pub const SUB_40DFA0_NEGATIVE_SLOPE: f64 = f64_bits(0x3f50_0000_0000_0000);
/// pairfinal `dbl_5915D8` = 0.5.
pub const SUB_40DFA0_HALF: f64 = 0.5;
/// pairfinal `dbl_5915E0` = 0.159154943092 (0x3fc45f306dc9d73e).
pub const SUB_40DFA0_TURN_SCALE: f64 = f64_bits(0x3fc4_5f30_6dc9_d73e);
/// pairfinal `dbl_5915E8` = -0.5.
pub const SUB_40DFA0_NEG_HALF: f64 = -0.5;

/// `sub_40DFA0` phase arithmetic.  Returns `(flt_5CCB34, flt_5CCB2C,
/// flt_5CCB30)`: the loop position, the atan2-derived phase made positive, and
/// the wrapped difference in `[-0.5, 0.5]`.
pub fn sub_40dfa0_phase(field130: i32, angle: f32) -> (f32, f32, f32) {
    let v1 = if field130 <= 0 {
        (f64::from(field130) + 512.0) * SUB_40DFA0_NEGATIVE_SLOPE + SUB_40DFA0_HALF
    } else {
        f64::from(field130) * SUB_40DFA0_POSITIVE_SLOPE
    };
    let mut phase = (f64::from(angle) * SUB_40DFA0_TURN_SCALE) as f32;
    if phase < 0.0 {
        phase += 1.0;
    }
    let mut difference = (v1 as f32) - phase;
    if f64::from(difference) < SUB_40DFA0_NEG_HALF {
        difference += 1.0;
    }
    if f64::from(difference) > SUB_40DFA0_HALF {
        difference -= 1.0;
    }
    (v1 as f32, phase, difference)
}

// ---------------------------------------------------------------------------
// 0x0040FD90 / 0x0040FB90 - per-frame update route selection
// ---------------------------------------------------------------------------

/// pairfinal float bits `1050253722` = 0.30000001192092896.
pub const SUB_40FD90_LOW_SPEED_BITS: i32 = 1_050_253_722;
/// pairfinal float bits `1116671155` = 71.5248031616211.
pub const SUB_40FD90_SPECIAL_BITS: u32 = 1_116_671_155;
/// pairfinal `dbl_591798` = 13.4109.
pub const SUB_40FD90_HEALTH_GATE: f64 = 13.4109;
/// pairfinal `flt_5917A0` = 4.0.
pub const SUB_40FD90_FAST_FACTOR: f32 = 4.0;

/// Route chosen by `sub_40FD90` from the health word, speed bits and the
/// alternate branch flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub40fd90Route {
    NoOp,
    LowSpeed,
    Fast,
    Slow,
}

/// `sub_40FD90` branch dispatch.
pub fn sub_40fd90_route(word420: u16, field68_bits: i32, byte1135: u8) -> Sub40fd90Route {
    if word420 != 0 {
        Sub40fd90Route::NoOp
    } else if field68_bits < SUB_40FD90_LOW_SPEED_BITS {
        Sub40fd90Route::LowSpeed
    } else if byte1135 != 0 {
        Sub40fd90Route::Fast
    } else {
        Sub40fd90Route::Slow
    }
}

/// `sub_40FD90` multiplier applied when `field2052` has the special bit
/// pattern.  The neighboring `sub_40FB90` uses the same `flt_5917A0` factor.
pub fn sub_40fd90_multiplier(field2052_bits: u32) -> f32 {
    if field2052_bits == SUB_40FD90_SPECIAL_BITS {
        SUB_40FD90_FAST_FACTOR
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// 0x00411720 - three-rival closing bonus
// ---------------------------------------------------------------------------

/// pairfinal `flt_591844` = 2.5.
pub const SUB_411720_SPEED_OFFSET: f32 = 2.5;
/// pairfinal `dbl_591848` = 0.21666666666666667.
pub const SUB_411720_SPEED_SCALE: f64 = f64_bits(0x3fcb_bbbb_bbbb_bbbc);

/// `sub_411720` adds 15 to the closing counter when `v7 < 13` and `v7`
/// exceeds the speed-scaled threshold `(sum + 2.5) * 0.216666...`.
pub fn sub_411720_bonus(v7: i32, speed_sum: f32) -> i32 {
    let threshold = ((f64::from(speed_sum) + f64::from(SUB_411720_SPEED_OFFSET))
        * SUB_411720_SPEED_SCALE) as i32;
    if v7 < 13 && v7 > threshold {
        15
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004140E0 - speed/health class code selection
// ---------------------------------------------------------------------------

/// pairfinal `dbl_591D78` = 80.4654.
pub const SUB_4140E0_T80: f64 = 80.4654;
/// pairfinal `dbl_591D80` = 62.5842.
pub const SUB_4140E0_T62: f64 = 62.5842;
/// pairfinal `dbl_591D88` = 53.6436.
pub const SUB_4140E0_T53: f64 = 53.6436;
/// pairfinal `dbl_591D90` = 44.703.
pub const SUB_4140E0_T44: f64 = 44.703;
/// pairfinal `flt_591D98` = 3.5999999046325684.
pub const SUB_4140E0_SCALE_KMH: f32 = f32_bits(0x4066_6666);
/// pairfinal `flt_591D9C` = 2.236989974975586.
pub const SUB_4140E0_SCALE_MPH: f32 = f32_bits(0x400f_2ad8);

/// `sub_4140E0` code selection.  `near_ok` is the truthiness of
/// `sub_4132E0(1)`; `mode_7c3dc0` and `flag_7c3c10` drive the alternate
/// multiplier selection.
pub fn sub_4140e0_code(
    speed: f32,
    near_ok: bool,
    mode_7c3dc0: u32,
    flag_7c3c10: u32,
) -> Option<i32> {
    if near_ok {
        let v = f64::from(speed);
        if v > SUB_4140E0_T80 {
            return Some(68);
        }
        if v > SUB_4140E0_T62 {
            return Some(67);
        }
        if v > SUB_4140E0_T53 {
            return Some(66);
        }
        if v > SUB_4140E0_T44 {
            return Some(65);
        }
        return None;
    }
    let scaled = if mode_7c3dc0 == 2 || mode_7c3dc0 == 3 || (mode_7c3dc0 == 4 && flag_7c3c10 != 0) {
        speed * SUB_4140E0_SCALE_KMH
    } else {
        speed * SUB_4140E0_SCALE_MPH
    };
    let v = scaled as i32;
    let code = if v > 280 {
        133
    } else if v > 260 {
        132
    } else if v > 240 {
        131
    } else if v > 220 {
        130
    } else if v > 200 {
        129
    } else if v > 180 {
        128
    } else if v > 160 {
        127
    } else if v > 140 {
        126
    } else if v > 120 {
        125
    } else if v > 100 {
        124
    } else {
        return None;
    };
    Some(code)
}

// ---------------------------------------------------------------------------
// 0x00418630 - mode-dependent speed cap
// ---------------------------------------------------------------------------

/// pairfinal `flt_591E70` = 15.646050453186035.
pub const SUB_418630_CAP_MODE63: f32 = f32_bits(0x417a_5639);
/// pairfinal `flt_591E74` = 11.175749778747559.
pub const SUB_418630_CAP_MODE64: f32 = f32_bits(0x4132_cfdf);

/// `sub_418630` applies a cap only when bit 4 of flags is set: mode 63 caps at
/// 15.64605, mode 64 caps at 11.17575, any other mode leaves the value alone.
pub fn sub_418630_clamp(value: f32, mode: Option<u32>, flags504: u8) -> f32 {
    if flags504 & 0x10 == 0 {
        return value;
    }
    match mode {
        Some(0x3f) => value.min(SUB_418630_CAP_MODE63),
        Some(0x40) => value.min(SUB_418630_CAP_MODE64),
        _ => value,
    }
}

// ---------------------------------------------------------------------------
// 0x00418BB0 - absolute-angle difference triggers
// ---------------------------------------------------------------------------

/// pairfinal `dbl_591E88` = 20.0.
pub const SUB_418BB0_DIFF_20: f64 = 20.0;
/// pairfinal `dbl_591E90` = 23.0.
pub const SUB_418BB0_DIFF_23: f64 = 23.0;

/// `sub_418BB0` threshold helper: returns `(|diff| > 20, |diff| > 23)`.
pub fn sub_418bb0_thresholds(diff: f32) -> (bool, bool) {
    let magnitude = f64::from(diff.abs());
    (
        magnitude > SUB_418BB0_DIFF_20,
        magnitude > SUB_418BB0_DIFF_23,
    )
}

/// `sub_418BB0` full branch shape.  Returns `(called_41bbc0,
/// called_41bb30, called_mbt)`; rival scan short-circuits after finding a
/// flagged rival.
pub fn sub_418bb0_run(
    flags1448: u8,
    flags1449: u8,
    target_present: bool,
    target_mode7: bool,
    signs_differ: bool,
    target_flag4: bool,
    own_angle: f32,
    target_angle: f32,
    hood_present: bool,
    rivals_flag4: &[bool],
) -> (bool, bool, bool) {
    if flags1448 & 8 != 0 {
        return (true, false, false);
    }
    if flags1449 & 2 == 0 {
        return (false, false, false);
    }
    let mut called_41bb30 = false;
    let mut called_mbt = false;
    if target_present && target_mode7 && signs_differ && target_flag4 {
        let diff = own_angle - target_angle;
        let (gt20, gt23) = sub_418bb0_thresholds(diff);
        called_41bb30 = gt20;
        called_mbt = gt23;
    }
    if hood_present {
        for &flag in rivals_flag4 {
            if flag {
                called_41bb30 = true;
                break;
            }
        }
    }
    (false, called_41bb30, called_mbt)
}

// ---------------------------------------------------------------------------
// 0x0041A6B0 - nearby-rival counter decrement and 0.9 scale
// ---------------------------------------------------------------------------

/// pairfinal `dbl_591EF0` = 0.9 (0x3feccccccccccccd).
pub const SUB_41A6B0_SCALE: f64 = f64_bits(0x3fec_cccc_cccc_cccd);

/// `sub_41A6B0` processes eight candidate rivals.  `row_track[i]` is
/// `dword_87F39C[20*i]` and `distances[i]` is the raw `sub_41C9C0` result.
pub fn sub_41a6b0_bonus(
    flag1449: u8,
    flag_7c4cf0: bool,
    entity_present: &[bool; 8],
    distances: &[i32; 8],
    row_track: &[i32; 8],
    field1476: i32,
    counters: &mut [i32; 3],
    speed_scale: &mut f32,
) {
    let sign = if flag_7c4cf0 != ((flag1449 & 2) == 0) {
        1
    } else {
        -1
    };
    for i in 0..8 {
        if !entity_present[i] {
            continue;
        }
        let distance = distances[i] * sign;
        if distance > 0 && distance <= 15 {
            for j in 0..3 {
                if field1476 + j as i32 - 1 == row_track[i] {
                    counters[j] -= 80;
                    if j == 1 {
                        *speed_scale = ((f64::from(*speed_scale) * SUB_41A6B0_SCALE) as f32);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0041A7D0 - weighted rival-table bonuses
// ---------------------------------------------------------------------------

/// pairfinal `flt_591EF8` = 0.5.
pub const SUB_41A7D0_THRESHOLD: f32 = 0.5;
/// pairfinal `flt_591EFC` = -19.0.
pub const SUB_41A7D0_BONUS: f32 = -19.0;
/// pairfinal `dbl_591F00` = 0.9.
pub const SUB_41A7D0_SCALE: f64 = f64_bits(0x3fec_cccc_cccc_cccd);

/// One row of the 548-byte rival table: `threshold` is `v10[8]`,
/// `angle_key` is `sub_41CCE0(v10[104])`.
#[derive(Clone, Copy, Debug)]
pub struct Sub41a7d0Entry {
    pub threshold: f32,
    pub angle_key: i32,
}

/// `sub_41A7D0` scans rival entries, applying `-19.0 * threshold * field36`
/// to matching counters and scaling speed by 0.9 for the middle counter when
/// the weighted value exceeds 0.75 bits-wise.
pub fn sub_41a7d0_bonus(
    flag504: u8,
    flag1449: u8,
    flag_7c4cf0: bool,
    field32: f32,
    field36: f32,
    field1476: i32,
    distances: &[i32],
    entries: &[Sub41a7d0Entry],
    counters: &mut [i32; 3],
    speed_scale: &mut f32,
) {
    let sign = if flag_7c4cf0 != ((flag1449 & 2) == 0) {
        1
    } else {
        -1
    };
    for (index, entry) in entries.iter().enumerate() {
        if !(field32 * SUB_41A7D0_THRESHOLD <= entry.threshold || flag504 & 0x10 != 0) {
            continue;
        }
        let distance = distances.get(index).copied().unwrap_or(0) * sign;
        if distance <= 0 || distance > 15 {
            continue;
        }
        let weighted = entry.threshold * field36;
        for j in 0..3 {
            if j as i32 + field1476 - 1 == entry.angle_key {
                let delta = (f64::from(weighted) * f64::from(SUB_41A7D0_BONUS)) as i32;
                counters[j] += delta;
                if j == 1 && (weighted.to_bits() as i32) > 0x3f40_0000 {
                    *speed_scale = (f64::from(*speed_scale) * SUB_41A7D0_SCALE) as f32;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0041B2D0 - direction sign, special track range and wrapped step
// ---------------------------------------------------------------------------

/// `sub_41B2D0` direction: `-1` when the two flags disagree, otherwise `+1`.
pub fn sub_41b2d0_direction(flag_7c4cf0: bool, flag1449: u8) -> i32 {
    if flag_7c4cf0 != ((flag1449 & 2) != 0) {
        -1
    } else {
        1
    }
}

/// `sub_41B2D0` early return for the special track range 549..=565.
pub fn sub_41b2d0_special_track(game_mode: u32, track: i32) -> bool {
    game_mode == 10 && track > 548 && track < 566
}

/// The single-wrap index shift used by the search loop.
pub fn sub_41b2d0_shift(step: i32, track: i32, count: i32) -> i32 {
    let sum = step + track;
    if step < 0 {
        if sum < 0 {
            sum + count
        } else {
            sum
        }
    } else if sum >= count {
        sum - count
    } else {
        sum
    }
}

// ---------------------------------------------------------------------------
// 0x0041E760 - menu-can coordinate conversion
// ---------------------------------------------------------------------------

/// pairfinal `flt_592010` = 1.52587890625e-05.
pub const SUB_41E760_SCALE: f32 = f32_bits(0x3780_0000);
/// pairfinal `dbl_592018` = 0.7692307692307693.
pub const SUB_41E760_RATIO: f64 = f64_bits(0x3fe8_9d89_9d89_9dd9);
/// pairfinal `flt_592020` = 65536.0.
pub const SUB_41E760_OUT: f32 = 65536.0;

/// Coordinate conversion inside `sub_41E760`: each of the first three ints of
/// an entry is multiplied by `0.0000152587890625`, by `0.7692307692307693`,
/// then by `65536.0` and truncated.
pub fn sub_41e760_scale_coords(x: i32, y: i32, z: i32) -> (i32, i32, i32) {
    let scale = |value: i32| -> i32 {
        let first = (f64::from(value) * f64::from(SUB_41E760_SCALE)) as f32;
        let second = f64::from(first) * SUB_41E760_RATIO;
        ((second as f32) * SUB_41E760_OUT) as i32
    };
    (scale(x), scale(y), scale(z))
}

// ---------------------------------------------------------------------------
// 0x00429A00 - turntable/context match
// ---------------------------------------------------------------------------

/// `sub_429A00` only runs its pair of updates when `dword_7C4D24` equals the
/// linked context id; when `mode_one` is set it first calls `sub_43C380`.
pub fn sub_429a00_matches(
    global_mode: i32,
    context_id: i32,
    has_link: bool,
    mode_one: bool,
) -> (bool, bool) {
    let matched = has_link && global_mode == context_id;
    (matched, matched && mode_one)
}

// ---------------------------------------------------------------------------
// 0x004302A0 - translucent polygon/entity state initialiser
// ---------------------------------------------------------------------------

/// Fields produced by `sub_4302A0` for the new fade entity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4302a0Block {
    pub alpha: f32,
    pub expiry: u32,
    pub matrix: [f32; 9],
    pub owner: u32,
    pub scale: f32,
    pub depth: u32,
    pub pair: f32,
    pub table: u32,
}

/// pairfinal `flt_5927A4` = 0.2.
pub const SUB_4302A0_BIAS: f32 = f32_bits(0x3e4c_cccd);

/// `sub_4302A0` numeric initialisation: alpha 0, expiry `tick + 100000`, an
/// identity 3x3 matrix, the three owner words, `scale = a4 + 0.2` and the
/// shared table pointer.
pub fn sub_4302a0_init(
    tick: u32,
    owner: u32,
    scale: u32,
    depth: u32,
    table: u32,
) -> Sub4302a0Block {
    let scale = (scale as f32) + SUB_4302A0_BIAS;
    Sub4302a0Block {
        alpha: 0.0,
        expiry: tick.wrapping_add(100_000),
        matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        owner,
        scale,
        depth,
        pair: scale,
        table,
    }
}

// ---------------------------------------------------------------------------
// 0x00430CD0 - three-slot distance-60 trigger
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59280C` = 60.0.
pub const SUB_430CD0_DISTANCE: f64 = 60.0;

/// `sub_430CD0` slot readiness `tick + 60 <= slot[1]`.
pub fn sub_430cd0_ready(tick: i32, slot_tick: i32) -> bool {
    tick + 60 <= slot_tick
}

/// Once a slot marks the whole frame, every later ready slot is drawn.  A
/// slot marks the frame when its distance is below 60.0 (the mode-one branch
/// tests the same value a second time).
pub fn sub_430cd0_mark(previous: bool, ready: bool, distance: f32, mode_one: bool) -> bool {
    previous
        || (ready
            && (f64::from(distance) < SUB_430CD0_DISTANCE
                || mode_one && f64::from(distance) < SUB_430CD0_DISTANCE))
}

// ---------------------------------------------------------------------------
// 0x004380E0 - two-axis control interpolation
// ---------------------------------------------------------------------------

/// pairfinal `flt_5928C5` = 1.52587890625e-05.
pub const SUB_4380E0_UNIT: f32 = f32_bits(0x3780_0000);

/// `sub_4380E0` interpolation: `(v12, v18, v17)` where
/// `v18 = a1*unit`, `v17 = a4*unit`, `v14 = a2*unit`,
/// `v13 = 1 - v18`, `v12 = -v17*v13 - v14*v18`.
pub fn sub_4380e0_angle(a1: i32, a2: i32, a4: i32) -> (f32, f32, f32) {
    let unit = f64::from(SUB_4380E0_UNIT);
    let v14 = (f64::from(a2) * unit) as f32;
    let v17 = (f64::from(a4) * unit) as f32;
    let v18 = (f64::from(a1) * unit) as f32;
    let v13 = (1.0 - f64::from(v18)) as f32;
    let v12 = (-f64::from(v17) * f64::from(v13) - f64::from(v14) * f64::from(v18)) as f32;
    (v12, v18, v17)
}

// ---------------------------------------------------------------------------
// 0x004381A0 - single-axis control interpolation
// ---------------------------------------------------------------------------

/// pairfinal `flt_5928C9` = 1.52587890625e-05.
pub const SUB_4381A0_UNIT: f32 = f32_bits(0x3780_0000);

/// `sub_4381A0` returns the two matrix inputs `(-a1*unit, a2*unit)`.
pub fn sub_4381a0_angle(a1: i32, a2: i32) -> (f32, f32) {
    let unit = f64::from(SUB_4381A0_UNIT);
    let v12 = (f64::from(a1) * unit) as f32;
    let v13 = (f64::from(a2) * unit) as f32;
    (-v12, v13)
}

// ---------------------------------------------------------------------------
// 0x0043BB50 - separation vector and normal replacement threshold
// ---------------------------------------------------------------------------

/// pairfinal `dbl_592A3D` = 0.99.
pub const SUB_43BB50_REPLACE_COS: f64 = f64_bits(0x3fef_ae14_7ae1_47ae);

/// `sub_43BB50` stores the source-minus-target vector at fields 68/72/76.
pub fn sub_43bb50_delta(source: [f32; 3], target: [f32; 3]) -> [f32; 3] {
    [
        source[0] - target[0],
        source[1] - target[1],
        source[2] - target[2],
    ]
}

/// When the absolute cosine exceeds 0.99 the original replaces its normal
/// with the stored one at offset 56.
pub fn sub_43bb50_keep_normal(abs_cos: f32) -> bool {
    f64::from(abs_cos) <= SUB_43BB50_REPLACE_COS
}

// ---------------------------------------------------------------------------
// 0x0043BE50 - transform tail and 0.5 branch
// ---------------------------------------------------------------------------

/// pairfinal `dbl_592A4D` = 0.5.
pub const SUB_43BE50_FLAG128_GATE: f64 = 0.5;
/// pairfinal `dbl_592A25` = -1.5 (used by the sibling `sub_43B390`).
pub const SUB_43B390_OFFSET: f64 = -1.5;

/// `sub_43BE50` calls `sub_43B940` when `a1[51] != 2` or `a1[1].field128 < 0.5`.
pub fn sub_43be50_needs_b940(mode51: u32, field128: f32) -> bool {
    mode51 != 2 || f64::from(field128) < SUB_43BE50_FLAG128_GATE
}

/// Final copy in `sub_43BE50`: `a3 == 1` selects the rotated matrix, otherwise
/// the raw 9 floats from `a1 + 11` are copied verbatim.
pub fn sub_43be50_final_matrix(a3: i32, raw: [f32; 9], rotated: [f32; 9]) -> [f32; 9] {
    if a3 == 1 {
        rotated
    } else {
        raw
    }
}

// ---------------------------------------------------------------------------
// 0x00440A10 - symmetric five-sample 1/3 filter
// ---------------------------------------------------------------------------

/// pairfinal `flt_592AE2` = 0.5.
pub const SUB_440A10_HALF: f32 = f32_bits(0x3f00_0000);
/// pairfinal `flt_592AE6` = 0.3333333432674408.
pub const SUB_440A10_THIRD: f32 = f32_bits(0x3eaa_aaab);

/// `sub_440A10` combines five wrapped track samples at offsets
/// `[-4, -2, 0, +2, +4]` with weights `(0.5, 0.5, 1, 0.5, 0.5) / 3`.
pub fn sub_440a10_filter(samples: [[f32; 3]; 5]) -> [f32; 3] {
    let mut out = [0.0_f32; 3];
    for k in 0..3 {
        let outer =
            (samples[0][k] * SUB_440A10_HALF + samples[4][k] * SUB_440A10_HALF) * SUB_440A10_THIRD;
        let inner =
            (samples[1][k] * SUB_440A10_HALF + samples[3][k] * SUB_440A10_HALF) * SUB_440A10_THIRD;
        out[k] = outer + inner + samples[2][k] * SUB_440A10_THIRD;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00441FA0 - replay capture state machine
// ---------------------------------------------------------------------------

/// pairfinal `flt_592B52` = 0.03125.
pub const SUB_441FA0_STEP: f32 = f32_bits(0x3d00_0000);

/// State words touched by `sub_441FA0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub441fa0State {
    pub phase: i32,
    pub accumulated: f32,
    pub frame_counter: i32,
    pub flag_5b04e0: i32,
}

/// Action emitted by one `sub_441fa0` step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub441fa0Event {
    None,
    Capture(u32),
    Start,
}

/// `sub_441FA0` phase machine: 0 → 1 on start, 1 → 2, 2 → 1 with
/// `accum += 0.03125` and `counter += 1`; after counter exceeds 31 the phase
/// returns to 0.  The capture call is `sub_441CA0(mode, 100)`.
pub fn sub_441fa0_step(
    state: &mut Sub441fa0State,
    enabled: bool,
    can_start: bool,
    mode: u32,
) -> Sub441fa0Event {
    if !enabled {
        return Sub441fa0Event::None;
    }
    if state.phase == 0 {
        if can_start {
            state.phase = 1;
            state.accumulated = 0.0;
            state.frame_counter = 0;
            state.flag_5b04e0 = 1;
            return Sub441fa0Event::Start;
        }
        return Sub441fa0Event::None;
    }
    if state.phase <= 1 {
        state.phase = 2;
        return Sub441fa0Event::None;
    }
    if state.phase == 2 {
        state.phase = 1;
        state.accumulated += SUB_441FA0_STEP;
        state.frame_counter += 1;
        if state.frame_counter > 31 {
            state.phase = 0;
        }
        return Sub441fa0Event::Capture(mode);
    }
    Sub441fa0Event::None
}

// ---------------------------------------------------------------------------
// 0x00444220 - six-stage abort-gated initialisation
// ---------------------------------------------------------------------------

/// `sub_444220` runs its stages with abort checks `dword_82581C != 0` after
/// the first, second, third, fourth and fifth `sub_4F7340` calls; the fourth
/// stage additionally aborts when `sub_4458B0` is non-zero.  Returns 1 on any
/// abort and 0 when the whole sequence completed.
pub fn sub_444220_run(v4458b0_nonzero: bool, abort_after: [bool; 5]) -> i32 {
    if abort_after[0] {
        return 1;
    }
    if abort_after[1] {
        return 1;
    }
    if abort_after[2] {
        return 1;
    }
    if v4458b0_nonzero {
        return 1;
    }
    if abort_after[3] {
        return 1;
    }
    if abort_after[4] {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004496D0 - low-health boost gate and 0.8 lower clamp
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59315D` = 0.9.
pub const SUB_4496D0_HEALTH_GATE: f64 = f64_bits(0x3fec_cccc_cccc_cccd);
/// pairfinal `flt_593165` = 0.800000011920929.
pub const SUB_4496D0_BOOST_FLOOR: f32 = f32_bits(0x3f4c_cccd);

/// `sub_4496D0` runs the boost loop when health is above 0.9, `word420 == 0`,
/// `sub_401530` is non-zero and the returned mask `v7` is non-zero.
pub fn sub_4496d0_gate(field128: f32, word420: u16, link_ok: bool, mask: u32) -> bool {
    f64::from(field128) > SUB_4496D0_HEALTH_GATE && word420 == 0 && link_ok && mask != 0
}

/// For each bit set in `mask` the matching float is raised to 0.8 if lower;
/// returns which of the four lanes changed.
pub fn sub_4496d0_raise(values: &mut [f32; 4], mask: u32) -> [bool; 4] {
    let mut changed = [false; 4];
    for i in 0..4 {
        if mask & (1 << i) != 0 && values[i] < SUB_4496D0_BOOST_FLOOR {
            values[i] = SUB_4496D0_BOOST_FLOOR;
            changed[i] = true;
        }
    }
    changed
}

// ---------------------------------------------------------------------------
// 0x004497D0 - coprime blend of three angles and 1.0 ceiling
// ---------------------------------------------------------------------------

/// pairfinal `dbl_59316D` = 0.08.
pub const SUB_4497D0_ANGLE_SCALE: f64 = f64_bits(0x3fb4_7ae1_47ae_147b);
/// pairfinal `dbl_593175` = 0.4.
pub const SUB_4497D0_BLEND: f64 = f64_bits(0x3fd9_9999_9999_999a);
/// pairfinal `flt_59317D` = 0.2.
pub const SUB_4497D0_BASE: f32 = f32_bits(0x3e4c_cccd);
/// pairfinal `flt_593181` = 0.015625.
pub const SUB_4497D0_GAIN: f32 = f32_bits(0x3c80_0000);

/// `sub_4497D0` blends the two table floats with `v18`; returns the value
/// stored through the output pointer.
pub fn sub_4497d0_angle(v18: f32, field653: f32, field651: f32) -> f32 {
    (f64::from(v18) * f64::from(field653) * SUB_4497D0_BLEND
        + f64::from(1.0 - v18) * f64::from(field651)) as f32
}

/// `sub_4497D0` health/confidence blend with the `[0.2, 1.0]` floor logic.
pub fn sub_4497d0_strength(
    short_index: bool,
    field314: f32,
    field313: f32,
    v20: f32,
    v18: f32,
    floor: f32,
) -> f32 {
    let v6 = if short_index { field314 } else { field313 };
    let v17 = SUB_4497D0_BASE + v6.abs() * SUB_4497D0_BASE + v20 * SUB_4497D0_GAIN * v18;
    let mut v7 = v17;
    if v17 >= floor {
        if v7 > 1.0 {
            v7 = 1.0;
        }
    } else {
        v7 = floor;
    }
    v7
}

// ---------------------------------------------------------------------------
// 0x0045CDE0 - four-node minimum and health threshold
// ---------------------------------------------------------------------------

/// pairfinal `dbl_593915` = -2.0.
pub const SUB_45CDE0_THRESHOLD_AI: f64 = -2.0;
/// pairfinal `dbl_59391D` = -0.6.
pub const SUB_45CDE0_THRESHOLD_PLAYER: f64 = -0.6;

/// Inputs read by `sub_45CDE0` from its two objects.
#[derive(Clone, Copy, Debug)]
pub struct Sub45cde0Input {
    pub has_field16: bool,
    pub byte17_bitfield: u8,
    pub field19_nonzero: bool,
    pub track_match: bool,
    pub field12: f32,
    pub word420: u16,
    pub node_min_values: [f32; 4],
}

/// `sub_45CDE0` returns 1 for missing/irrelevant data or when `field12` is
/// below the minimum node value plus the -2.0 / -0.6 threshold; otherwise 0.
pub fn sub_45cde0_result(input: Sub45cde0Input) -> i32 {
    let mask = if input.has_field16 {
        input.byte17_bitfield & 0x1F
    } else {
        1
    };
    if !input.has_field16 || input.field19_nonzero || !input.track_match || mask == 0 || mask == 14
    {
        return 1;
    }
    let mut minimum = input.node_min_values[0];
    for &value in &input.node_min_values[1..] {
        if value < minimum {
            minimum = value;
        }
    }
    let threshold = if input.word420 != 0 {
        SUB_45CDE0_THRESHOLD_AI
    } else {
        SUB_45CDE0_THRESHOLD_PLAYER
    };
    if f64::from(input.field12) < f64::from(minimum) + threshold {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00461DC0 - speed magnitude and drag/clamp step
// ---------------------------------------------------------------------------

/// pairfinal float bits `1058642330` = 0.6000000238418579.
pub const SUB_461DC0_DRAG_GATE: f32 = f32_bits(0x3f19_999a);
/// pairfinal `flt_593BD5` = -0.30656251311302185.
pub const SUB_461DC0_DRAG: f32 = f32_bits(0xbe9c_f5c3);
/// pairfinal float bits `1050253722` = 0.30000001192092896.
pub const SUB_461DC0_SPEED_GATE: f32 = f32_bits(0x3e99_999a);

/// `sub_461DC0` magnitude `sqrt(field20^2 + field1c^2)` stored into field 412.
pub fn sub_461dc0_magnitude(a: f32, b: f32) -> f32 {
    (a * a + b * b).sqrt()
}

/// `sub_461DC0` drag branch: at or above 0.6 subtract 0.3065625; otherwise a
/// non-zero flag clamps the value from below at zero.
pub fn sub_461dc0_drag(field220: f32, field18: f32, flag816_nonzero: bool) -> (f32, bool) {
    if field220 >= SUB_461DC0_DRAG_GATE {
        (field18 + SUB_461DC0_DRAG, true)
    } else if flag816_nonzero {
        (field18.max(0.0), false)
    } else {
        (field18, false)
    }
}

// ---------------------------------------------------------------------------
// 0x004684A0 - CEB text baseline and 240 ceiling
// ---------------------------------------------------------------------------

/// pairfinal `flt_59416C` = 5.0.
pub const SUB_4684A0_BASELINE_BIAS: f64 = 5.0;

/// `sub_4684A0` baseline: a non-positive line argument becomes 255, the two
/// signed glyph samples scale and add, and the stored integer is capped at 240.
pub fn sub_4684a0_baseline(glyph_lo: i16, glyph_hi: i16, line: i32) -> i32 {
    let v13 = if line <= 0 { 255 } else { line };
    let v14 = (f64::from(glyph_lo) * f64::from(v13)) as f32;
    let v7 = f64::from(glyph_hi) + f64::from(v14) + SUB_4684A0_BASELINE_BIAS;
    let stored = v7 as i32;
    if stored > 240 {
        240
    } else {
        stored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 1e-5_f32.max(expected.abs() * 1e-6),
            "{actual} != {expected}"
        );
    }

    #[test]
    fn sub_401cd0_ratio_and_signed_visuals() {
        assert_eq!(sub_401cd0_ratio(0), 1.0);
        assert_eq!(sub_401cd0_ratio(-512), 0.5);
        approx(sub_401cd0_ratio(256) as f32, 0.25);
        let (v4, v10) = sub_401cd0_visual(0, false);
        assert_eq!(v4.to_bits(), 1.2_f32.to_bits());
        assert_eq!(v10.to_bits(), 2.0_f32.to_bits());
        let (v4, v10) = sub_401cd0_visual(0, true);
        assert_eq!(v4.to_bits(), 0.8_f32.to_bits());
        assert_eq!(v10.to_bits(), (-2.0_f32).to_bits());
    }

    #[test]
    fn sub_402400_and_sub_4026b0_thresholds() {
        assert!(sub_402400_close_and_weak(19.9, 11.0));
        assert!(!sub_402400_close_and_weak(20.0, 11.0));
        assert!(!sub_402400_close_and_weak(19.9, 11.2));
        assert!(!sub_402400_cooldown_elapsed(100, 100));
        assert!(sub_402400_cooldown_elapsed(101, 100));
        assert_eq!(sub_4026b0_mode1_speed(0, 0, 10, 1.5), None);
        approx(sub_4026b0_mode1_speed(1, 0, 10, 1.5).unwrap(), 2.7);
        assert_eq!(sub_4026b0_mode1_speed(1, 1, 10, 1.5).unwrap(), 40.0);
    }

    #[test]
    fn sub_402c40_and_sub_4032f0_gates() {
        assert!(sub_402c40_near_track(13));
        assert!(sub_402c40_near_track(-13));
        assert!(!sub_402c40_near_track(14));
        assert_eq!(
            sub_402c40_adjust(1.0, true, true).to_bits(),
            0.8_f32.to_bits()
        );
        assert_eq!(sub_402c40_adjust(1.0, false, true), 1.0);
        assert!(sub_4032f0_crossing(3.0, true, false));
        assert!(!sub_4032f0_crossing(2.99, true, false));
        assert!(!sub_4032f0_crossing(4.0, true, true));
        assert!(sub_4032f0_trigger(0, 3, 4, true, false));
        assert!(!sub_4032f0_trigger(0, 3, 4, true, true));
        assert!(sub_4032f0_trigger(1, 3, 4, true, true));
        assert!(!sub_4032f0_trigger(1, 3, 4, false, true));
    }

    #[test]
    fn sub_4038f0_thresholds_masks_and_events() {
        let mut a1 = Sub4038f0Entity {
            field128: 0.1,
            field2084: 2.0,
            flags1452: 0xFFFF_FFFF,
            ..Sub4038f0Entity::default()
        };
        let mut target = Sub4038f0Entity {
            field128: 0.1,
            field220: 0.0,
            field2084: 0.0,
            word420: 0,
            flags1452: 0xFFFF_FFFF,
        };
        let mut events = Vec::new();
        sub_4038f0_run(&mut a1, Some(&mut target), true, &mut |e| events.push(e));
        assert_eq!(events, vec![14, 0]);
        // Event 0 returns before the final clear; event 14 does not clear the
        // first mask either.
        assert_eq!(a1.flags1452, 0xFFFF_FFFF);
        assert_eq!(target.flags1452, 0xFFFF_FFFF & !0x0000_8000);
        assert!(target.flags1452 & 0x0000_4000 != 0);

        let mut target2 = Sub4038f0Entity {
            field128: 0.5,
            field220: 1.3,
            field2084: 23.0,
            word420: 1,
            flags1452: 0xFFFF_FFFF,
        };
        events.clear();
        sub_4038f0_run(&mut a1, Some(&mut target2), true, &mut |e| events.push(e));
        assert_eq!(events, vec![15, 0]);
        assert_eq!(target2.flags1452, 0xFFFF_FFFF & !0x0000_4000);
    }

    #[test]
    fn sub_403cd0_and_sub_405f30_latches() {
        let mut flags = 0u8;
        assert!(sub_403cd0_trigger(false, &mut flags));
        assert_eq!(flags, 8);
        assert!(!sub_403cd0_trigger(true, &mut flags));
        assert_eq!(flags, 8);

        let mut link_flags = 0xFFu8;
        assert!(sub_405f30_run(true, 0x20, 0, 0.1, 0.8, &mut link_flags));
        assert_eq!(link_flags, 0xFF);
        let mut link_flags = 0xFFu8;
        assert!(!sub_405f30_run(true, 0x20, 0, 0.1, 0.7, &mut link_flags));
        assert_eq!(link_flags, 0xFB);
        assert!(!sub_405f30_run(true, 0, -1, 0.1, 2.0, &mut link_flags));
    }

    #[test]
    fn sub_405790_three_wrapped_samples_and_field676() {
        let mut points = vec![(100.0_f32, 100.0_f32); 10];
        points[8] = (10.0, 0.0);
        points[0] = (0.0, 0.0);
        points[2] = (5.0, 0.0);
        let (index, stored, best) = sub_405790_pick((0.0, 0.0), &points, 8, 4).unwrap();
        assert_eq!(index, 0);
        assert_eq!(stored, 25.0);
        assert_eq!(best, 0.0);
        assert_eq!(wrap_once(-1, 10), 9);
        assert_eq!(wrap_once(10, 10), 0);
    }

    #[test]
    fn sub_406c00_radius_500_sets_and_clears_bit4() {
        let mut flags = 0u8;
        let (first, ret) = sub_406c00_eval(3.0, 4.0, 300.0, 400.0, &mut flags);
        assert_eq!(first, 5.0);
        assert_eq!(ret, 1);
        assert_eq!(flags, 4);
        let (_, _) = sub_406c00_eval(0.0, 0.0, 400.0, 400.0, &mut flags);
        assert_eq!(flags, 0);
    }

    #[test]
    fn sub_407ba0_timer_state_init_and_increment() {
        let mut mem = [0i32; 26];
        assert!(sub_407ba0_init(&mut mem, 100, 0x1234));
        assert_eq!(mem[0], 1);
        assert_eq!(mem[1], 100);
        assert_eq!(mem[2], 0x00FF_FFFF);
        assert_eq!(mem[4], 0x1234);
        assert_eq!((mem[5], mem[9], mem[10]), (0, 1, 0));
        assert!(!sub_407ba0_init(&mut mem, 101, 0x5678));
        assert_eq!(mem[1], 100);
        assert_eq!(mem[4], 0x1234);
        assert_eq!(mem[9], 2);
    }

    #[test]
    fn sub_408_entity_filters_and_action_tables() {
        let rows = [
            Sub408150Entity {
                context: 7,
                mode: 5,
                field648: 3,
            },
            Sub408150Entity {
                context: 7,
                mode: 5,
                field648: 4,
            },
            Sub408150Entity {
                context: 8,
                mode: 5,
                field648: 3,
            },
        ];
        assert_eq!(sub_408150_matches(7, &rows), vec![0]);
        assert_eq!(sub_4081d0_decide(2, true, 5, false), (false, false));
        assert_eq!(sub_4081d0_decide(2, true, 3, false), (true, false));
        assert_eq!(sub_4081d0_decide(2, true, 3, true), (true, true));
        assert_eq!(sub_4081d0_decide(0, true, 3, true), (false, false));
        assert_eq!(sub_408260_actions(3, false), vec![2]);
        assert_eq!(sub_408260_actions(4, true), vec![1, 2]);
        assert_eq!(sub_408260_actions(4, false), vec![2]);
        assert_eq!(sub_408260_actions(7, false), vec![3]);
        assert!(sub_408260_actions(0, true).is_empty());
        assert_eq!(sub_408380_counts(2, 3), (2, 3));
        assert_eq!(sub_408380_counts(2, -1), (2, 0));
    }

    #[test]
    fn sub_40b510_and_sub_40b750_detach_semantics() {
        assert_eq!(
            sub_40b510_dispatch(0, 1, 1, 4, 0, true, false),
            (0, 0, true)
        );
        assert_eq!(
            sub_40b510_dispatch(0, 1, 0, 4, 2, true, false),
            (2, 0, false)
        );
        assert_eq!(
            sub_40b510_dispatch(1, 1, 1, 4, 2, true, false),
            (0, 0, false)
        );
        let mut parents = [1, 1, 0, 1];
        let mut target = 99;
        assert_eq!(
            sub_40b750_detach(&mut parents, 1, &mut target, 0),
            (2, true)
        );
        assert_eq!(parents, [0, 1, 0, 0]);
        assert_eq!(target, 0);
        let mut parents = [0, 1];
        let mut target = 99;
        assert_eq!(
            sub_40b750_detach(&mut parents, 0, &mut target, 0x10),
            (0, false)
        );
        assert_eq!(target, 99);
    }

    #[test]
    fn sub_40c1b0_thresholds_and_height_maximum() {
        let mut flags = 0xFFu8;
        let mut height = 0.0f32;
        sub_40c1b0_update(
            &mut flags,
            &[66, -65, 50, -51],
            8.0,
            &[10.0, 10.0, 10.0, 10.0],
            &mut height,
        );
        assert_eq!(flags, 0xFF);
        assert_eq!(height, 2.0);
        let mut flags = 0u8;
        let mut height = 5.0f32;
        sub_40c1b0_update(&mut flags, &[66, -66], 8.0, &[10.0, 10.0], &mut height);
        assert_eq!(flags, 0);
        assert_eq!(height, 5.0);
        sub_40c1b0_update(&mut flags, &[-51], 8.0, &[10.0], &mut height);
        assert_eq!(flags, 2);
        assert_eq!(height, 5.0);
    }

    #[test]
    fn sub_40d0e0_matrix_and_actions() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let (out, action) = sub_40d0e0_transform(true, identity, [1.0, 2.0, 3.0], 1, 5.0);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert_eq!(action, Some((1, 160)));
        let (out, action) = sub_40d0e0_transform(true, identity, [1.0, 2.0, 3.0], 0, 5.0);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert_eq!(action, None);
        let flipped = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0];
        assert_eq!(
            sub_40d0e0_transform(true, flipped, [0.0, 0.0, 3.0], 0, 5.0).1,
            Some((0, 160))
        );
        assert_eq!(
            sub_40d0e0_transform(false, identity, [0.0; 3], 1, 5.0).1,
            None
        );
    }

    #[test]
    fn sub_40d2e0_bands_and_slew() {
        assert_eq!(sub_40d2e0_bands(5.0, 0.0, 100, 0.0), (20, 50));
        assert_eq!(sub_40d2e0_bands(15.0, 0.0, 100, 0.0), (40, 80));
        assert_eq!(sub_40d2e0_bands(50.0, 0.0, 100, 0.0), (40, -100));
        assert_eq!(sub_40d2e0_slew(100, 108), 101);
        assert_eq!(sub_40d2e0_slew(100, 92), 99);
        assert_eq!(sub_40d2e0_slew(100, 100), 100);
    }

    #[test]
    fn sub_40dfa0_phase_wraps_to_half_open_interval() {
        let (loop_pos, phase, diff) = sub_40dfa0_phase(0, 0.0);
        assert_eq!(loop_pos, 1.0);
        assert_eq!(phase, 0.0);
        assert_eq!(diff, 0.0);
        let (_, phase, diff) = sub_40dfa0_phase(0, 1.0);
        approx(phase, 0.15915494);
        approx(diff, -0.15915494);
        let (_, phase, diff) = sub_40dfa0_phase(0, -1.0);
        approx(phase, 0.84084506);
        approx(diff, 0.15915494);
    }

    #[test]
    fn sub_40fd90_routes_and_special_multiplier() {
        assert_eq!(sub_40fd90_route(1, 0, 0), Sub40fd90Route::NoOp);
        assert_eq!(sub_40fd90_route(0, 0, 1), Sub40fd90Route::LowSpeed);
        assert_eq!(
            sub_40fd90_route(0, SUB_40FD90_LOW_SPEED_BITS, 1),
            Sub40fd90Route::Fast
        );
        assert_eq!(
            sub_40fd90_route(0, SUB_40FD90_LOW_SPEED_BITS, 0),
            Sub40fd90Route::Slow
        );
        assert_eq!(sub_40fd90_multiplier(SUB_40FD90_SPECIAL_BITS), 4.0);
        assert_eq!(sub_40fd90_multiplier(0), 1.0);
    }

    #[test]
    fn sub_411720_speed_weighted_closing_bonus() {
        assert_eq!(sub_411720_bonus(12, 40.0), 15);
        assert_eq!(sub_411720_bonus(8, 40.0), 0);
        assert_eq!(sub_411720_bonus(13, 0.0), 0);
    }

    #[test]
    fn sub_4140e0_speed_class_codes() {
        assert_eq!(sub_4140e0_code(81.0, true, 0, 0), Some(68));
        assert_eq!(sub_4140e0_code(63.0, true, 0, 0), Some(67));
        assert_eq!(sub_4140e0_code(54.0, true, 0, 0), Some(66));
        assert_eq!(sub_4140e0_code(45.0, true, 0, 0), Some(65));
        assert_eq!(sub_4140e0_code(44.0, true, 0, 0), None);
        assert_eq!(sub_4140e0_code(60.0, false, 2, 0), Some(129));
        assert_eq!(sub_4140e0_code(60.0, false, 4, 0), Some(125));
        assert_eq!(sub_4140e0_code(60.0, false, 4, 1), Some(129));
        assert_eq!(sub_4140e0_code(300.0, false, 2, 0), Some(133));
        assert_eq!(sub_4140e0_code(28.0, false, 2, 0), None);
    }

    #[test]
    fn sub_418630_caps_by_mode() {
        assert_eq!(
            sub_418630_clamp(20.0, Some(63), 0x10),
            SUB_418630_CAP_MODE63
        );
        assert_eq!(
            sub_418630_clamp(20.0, Some(64), 0x10),
            SUB_418630_CAP_MODE64
        );
        assert_eq!(sub_418630_clamp(20.0, Some(62), 0x10), 20.0);
        assert_eq!(sub_418630_clamp(20.0, Some(63), 0), 20.0);
        assert_eq!(sub_418630_clamp(5.0, Some(63), 0x10), 5.0);
    }

    #[test]
    fn sub_418bb0_angle_threshold_driver() {
        assert_eq!(sub_418bb0_thresholds(21.0), (true, false));
        assert_eq!(sub_418bb0_thresholds(-24.0), (true, true));
        assert_eq!(sub_418bb0_thresholds(20.0), (false, false));
        assert_eq!(
            sub_418bb0_run(0, 2, true, true, true, true, 30.0, 5.0, false, &[]),
            (false, true, true)
        );
        assert_eq!(
            sub_418bb0_run(8, 2, true, true, true, true, 30.0, 5.0, false, &[]),
            (true, false, false)
        );
        assert_eq!(
            sub_418bb0_run(0, 2, true, true, true, true, 26.0, 5.0, false, &[]),
            (false, true, false)
        );
        assert_eq!(
            sub_418bb0_run(
                0,
                2,
                false,
                false,
                false,
                false,
                0.0,
                0.0,
                true,
                &[false, true]
            ),
            (false, true, false)
        );
    }

    #[test]
    fn sub_41a6b0_and_sub_41a7d0_counter_scaling() {
        let mut present = [false; 8];
        present[0] = true;
        let mut distances = [0i32; 8];
        distances[0] = 10;
        let mut row = [0i32; 8];
        row[0] = 5;
        let mut counters = [0i32; 3];
        let mut speed = 1.0f32;
        sub_41a6b0_bonus(
            0,
            false,
            &present,
            &distances,
            &row,
            5,
            &mut counters,
            &mut speed,
        );
        assert_eq!(counters, [0, -80, 0]);
        approx(speed, 0.9);
        let mut speed = 1.0f32;
        let mut counters = [0i32; 3];
        sub_41a6b0_bonus(
            2,
            false,
            &present,
            &distances,
            &row,
            5,
            &mut counters,
            &mut speed,
        );
        assert_eq!(counters, [0, 0, 0]);

        let entries = [Sub41a7d0Entry {
            threshold: 1.0,
            angle_key: 2,
        }];
        let mut counters = [0i32; 3];
        let mut speed = 1.0f32;
        sub_41a7d0_bonus(
            0,
            0,
            false,
            2.0,
            2.0,
            2,
            &[10],
            &entries,
            &mut counters,
            &mut speed,
        );
        assert_eq!(counters, [0, -38, 0]);
        approx(speed, 0.9);
        let mut counters = [0i32; 3];
        let mut speed = 1.0f32;
        sub_41a7d0_bonus(
            0,
            0,
            false,
            2.0,
            0.5,
            2,
            &[10],
            &entries,
            &mut counters,
            &mut speed,
        );
        assert_eq!(counters, [0, -9, 0]);
        assert_eq!(speed, 1.0);
        let mut counters = [0i32; 3];
        let mut speed = 1.0f32;
        sub_41a7d0_bonus(
            0,
            0,
            false,
            2.0,
            2.0,
            2,
            &[10],
            &entries,
            &mut counters,
            &mut speed,
        );
        assert_eq!(counters, [0, -38, 0]);
    }

    #[test]
    fn sub_41b2d0_and_sub_41e760_direction_and_scaling() {
        assert_eq!(sub_41b2d0_direction(false, 0), 1);
        assert_eq!(sub_41b2d0_direction(false, 2), -1);
        assert_eq!(sub_41b2d0_direction(true, 0), -1);
        assert_eq!(sub_41b2d0_direction(true, 2), 1);
        assert!(sub_41b2d0_special_track(10, 549));
        assert!(!sub_41b2d0_special_track(10, 566));
        assert!(!sub_41b2d0_special_track(9, 550));
        assert_eq!(sub_41b2d0_shift(-4, 2, 100), 98);
        assert_eq!(sub_41b2d0_shift(4, 98, 100), 2);
        assert_eq!(sub_41b2d0_shift(4, 50, 100), 54);
        assert_eq!(
            sub_41e760_scale_coords(0, 65536, -65536),
            (0, 50412, -50412)
        );
    }

    #[test]
    fn sub_429a00_and_sub_4302a0_state_setup() {
        assert_eq!(sub_429a00_matches(3, 3, true, true), (true, true));
        assert_eq!(sub_429a00_matches(3, 4, true, true), (false, false));
        assert_eq!(sub_429a00_matches(3, 3, true, false), (true, false));
        let block = sub_4302a0_init(1000, 7, 10, 20, 99);
        assert_eq!(block.alpha, 0.0);
        assert_eq!(block.expiry, 101_000);
        assert_eq!(block.matrix, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(block.owner, 7);
        approx(block.scale, 10.2);
        assert_eq!(block.pair, block.scale);
        assert_eq!(block.depth, 20);
        assert_eq!(block.table, 99);
    }

    #[test]
    fn sub_430cd0_slot_distance_trigger() {
        assert!(sub_430cd0_ready(100, 160));
        assert!(!sub_430cd0_ready(101, 160));
        assert!(sub_430cd0_mark(false, true, 59.9, false));
        assert!(!sub_430cd0_mark(false, true, 60.0, true));
        assert!(sub_430cd0_mark(true, false, 100.0, false));
    }

    #[test]
    fn sub_4380e0_and_sub_4381a0_angle_interpolation() {
        let (v12, v18, v17) = sub_4380e0_angle(65536, 65536, 65536);
        assert_eq!((v18, v17), (1.0, 1.0));
        assert_eq!(v12, -1.0);
        let (v12, v18, v17) = sub_4380e0_angle(32768, 65536, 0);
        assert_eq!((v18, v17), (0.5, 0.0));
        assert_eq!(v12, -0.5);
        assert_eq!(sub_4381a0_angle(65536, 32768), (-1.0, 0.5));
    }

    #[test]
    fn sub_43bb50_and_sub_43be50_threshold_and_tail() {
        assert_eq!(
            sub_43bb50_delta([1.0, 2.0, 3.0], [0.0, 1.0, 1.0]),
            [1.0, 1.0, 2.0]
        );
        assert!(sub_43bb50_keep_normal(0.98999995));
        assert!(!sub_43bb50_keep_normal(0.99));
        assert!(sub_43be50_needs_b940(2, 0.4));
        assert!(!sub_43be50_needs_b940(2, 0.5));
        assert!(sub_43be50_needs_b940(3, 1.0));
        assert_eq!(sub_43be50_final_matrix(1, [0.0; 9], [2.0; 9]), [2.0; 9]);
        assert_eq!(sub_43be50_final_matrix(0, [3.0; 9], [2.0; 9]), [3.0; 9]);
    }

    #[test]
    fn sub_440a10_five_sample_filter() {
        let all = sub_440a10_filter([[3.0; 3]; 5]);
        for value in all {
            approx(value, 3.0);
        }
        let mut samples = [[0.0; 3]; 5];
        samples[2] = [3.0, 3.0, 3.0];
        let only_center = sub_440a10_filter(samples);
        for value in only_center {
            approx(value, 1.0);
        }
        let mut samples = [[0.0; 3]; 5];
        samples[0][0] = 3.0;
        samples[4][0] = 3.0;
        let outer = sub_440a10_filter(samples);
        approx(outer[0], 1.0);
    }

    #[test]
    fn sub_441fa0_phase_machine_counts_to_32() {
        let mut state = Sub441fa0State::default();
        assert_eq!(
            sub_441fa0_step(&mut state, true, true, 7),
            Sub441fa0Event::Start
        );
        assert_eq!(state.phase, 1);
        assert_eq!(
            sub_441fa0_step(&mut state, true, false, 7),
            Sub441fa0Event::None
        );
        assert_eq!(state.phase, 2);
        assert_eq!(
            sub_441fa0_step(&mut state, true, false, 7),
            Sub441fa0Event::Capture(7)
        );
        assert_eq!(state.phase, 1);
        assert_eq!(state.frame_counter, 1);
        let mut captures = 1;
        while state.phase != 0 && captures < 100 {
            if sub_441fa0_step(&mut state, true, false, 7) == Sub441fa0Event::Capture(7) {
                captures += 1;
            }
        }
        assert_eq!(captures, 32);
        assert_eq!(state.phase, 0);
        assert_eq!(state.accumulated, 1.0);
    }

    #[test]
    fn sub_444220_abort_gate_ordering() {
        assert_eq!(sub_444220_run(false, [false; 5]), 0);
        for i in 0..5 {
            let mut abort = [false; 5];
            abort[i] = true;
            assert_eq!(sub_444220_run(false, abort), 1);
        }
        assert_eq!(sub_444220_run(true, [false; 5]), 1);
        assert_eq!(sub_444220_run(true, [true, false, false, false, false]), 1);
    }

    #[test]
    fn sub_4496d0_and_sub_4497d0_boost_and_blend() {
        assert!(sub_4496d0_gate(1.0, 0, true, 1));
        assert!(!sub_4496d0_gate(0.9, 0, true, 1));
        assert!(!sub_4496d0_gate(1.0, 1, true, 1));
        assert!(!sub_4496d0_gate(1.0, 0, false, 1));
        assert!(!sub_4496d0_gate(1.0, 0, true, 0));
        let mut values = [0.2, 1.0, 0.79, 0.8];
        assert_eq!(
            sub_4496d0_raise(&mut values, 0b0111),
            [true, false, true, false]
        );
        assert_eq!(values[0], SUB_4496D0_BOOST_FLOOR);
        assert_eq!(values[1], 1.0);
        assert_eq!(values[2], SUB_4496D0_BOOST_FLOOR);
        assert_eq!(values[3], 0.8);
        approx(sub_4497d0_angle(0.5, 1.0, 2.0), 1.2);
        approx(
            sub_4497d0_strength(true, -1.0, 5.0, 10.0, 0.5, 0.3),
            0.478125,
        );
        assert_eq!(sub_4497d0_strength(true, -1.0, 5.0, 10.0, 0.5, 0.7), 0.7);
        assert_eq!(sub_4497d0_strength(true, 5.0, 0.0, 0.0, 0.5, 0.0), 1.0);
    }

    #[test]
    fn sub_45cde0_min_node_threshold_returns_one() {
        let base = Sub45cde0Input {
            has_field16: true,
            byte17_bitfield: 3,
            field19_nonzero: false,
            track_match: true,
            field12: 0.0,
            word420: 1,
            node_min_values: [1.5, 2.0, 3.0, 4.0],
        };
        assert_eq!(sub_45cde0_result(base), 0);
        assert_eq!(
            sub_45cde0_result(Sub45cde0Input {
                field12: -0.6,
                ..base
            }),
            1
        );
        assert_eq!(sub_45cde0_result(Sub45cde0Input { word420: 0, ..base }), 1);
        assert_eq!(
            sub_45cde0_result(Sub45cde0Input {
                has_field16: false,
                ..base
            }),
            1
        );
        assert_eq!(
            sub_45cde0_result(Sub45cde0Input {
                byte17_bitfield: 14,
                ..base
            }),
            1
        );
        assert_eq!(
            sub_45cde0_result(Sub45cde0Input {
                track_match: false,
                ..base
            }),
            1
        );
        assert_eq!(
            sub_45cde0_result(Sub45cde0Input {
                node_min_values: [2.0, 1.0, 0.5, 4.0],
                field12: -0.2,
                word420: 0,
                ..base
            }),
            1
        );
    }

    #[test]
    fn sub_461dc0_drag_and_magnitude() {
        assert_eq!(sub_461dc0_magnitude(3.0, 4.0), 5.0);
        let (value, dragged) = sub_461dc0_drag(0.7, 2.0, false);
        approx(value, 2.0 + SUB_461DC0_DRAG);
        assert!(dragged);
        assert_eq!(sub_461dc0_drag(0.5, -2.0, true), (0.0, false));
        assert_eq!(sub_461dc0_drag(0.5, -2.0, false), (-2.0, false));
        assert_eq!(sub_461dc0_drag(SUB_461DC0_DRAG_GATE, 1.0, false).1, true);
    }

    #[test]
    fn sub_4684a0_text_baseline_and_240_cap() {
        assert_eq!(sub_4684a0_baseline(1, 10, 1), 16);
        assert_eq!(sub_4684a0_baseline(1, 10, 0), 240);
        assert_eq!(sub_4684a0_baseline(1, 10, -5), 240);
        assert_eq!(sub_4684a0_baseline(-1, 10, 1), 14);
    }
}
