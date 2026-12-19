//! Alignment batch 170: retail 4.50 functions in `0x00401000..0x00480000`.
//!
//! Each item re-expresses one Hex-Rays body from `re/decompiled/all/` as safe
//! Rust.  Tests pin either the decompiler literals or numeric values read from
//! `build/rdc/pairfinal.full.bin` (addresses in the doc comments).
#![allow(dead_code)]

fn record_u32(record: &[u8], offset: usize) -> u32 {
    match record.get(offset..offset + 4) {
        Some(bytes) => u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        None => 0,
    }
}

fn record_u8(record: &[u8], offset: usize) -> u8 {
    record.get(offset).copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x00401xxx / 0x00404xxx
// ---------------------------------------------------------------------------

/// `sub_401080`: request a 0x0100_0000-byte allocation through `sub_401060`.
pub fn sub_401080<F: FnOnce(usize) -> i32>(allocate: F) -> i32 {
    allocate(0x0100_0000)
}

/// `sub_404650`: a successful link sets bit 3 of the byte at `object + 1449`.
///
/// The original returns 0 on failure and the object pointer on success.
pub fn sub_404650(link_ok: bool, flags: u8) -> (bool, u8) {
    if link_ok {
        (true, flags | 8)
    } else {
        (false, flags)
    }
}

/// `sub_404740`: link state byte must exist, be zero, and pass `sub_404360`.
pub fn sub_404740(link_state: Option<u8>, link_ok: bool) -> bool {
    link_state == Some(0) && link_ok
}

/// `sub_408350`: kind 3 takes the recomputed `sub_407C60` result.
pub fn sub_408350<T>(kind: u8, current: T, fallback: impl FnOnce() -> T) -> T {
    if kind == 3 {
        fallback()
    } else {
        current
    }
}

// ---------------------------------------------------------------------------
// 0x0040Cxxx / 0x0040Dxxx
// ---------------------------------------------------------------------------

/// `sub_40C570`: gate with byte mask 0x10, the 300.0 threshold, and the
/// linked object's flag bit 0 / state 3 exception.
pub fn sub_40c570(flag_0x10: bool, distance: f64, linked: Option<(u8, i32)>) -> bool {
    if flag_0x10 && distance <= 300.0 {
        if let Some((flags, state)) = linked {
            if flags & 1 == 0 || state != 3 {
                return false;
            }
        }
    }
    true
}

/// `sub_40CAC0`: first entry whose flags have bit 0 or bit 5 and whose
/// `sub_41C9C0` distance has absolute value below 49.
pub fn sub_40cac0(candidates: &[(u8, i32)]) -> Option<usize> {
    for (i, &(flags, distance)) in candidates.iter().enumerate() {
        if flags & 1 != 0 || flags & 0x20 != 0 {
            let magnitude = distance.wrapping_abs();
            if magnitude < 49 {
                return Some(i);
            }
        }
    }
    None
}

/// `sub_40D1E0`: flags 504/505 mask 2, non-zero speed field (bit 31 ignored),
/// height below 10.0, then `sub_40CF60(a1, 2, 160)` and the state-1 counter.
pub fn sub_40d1e0(
    flags_504: u8,
    flags_505: u8,
    speed_field: u32,
    height: f32,
    state_2100: i32,
    counter_1508: &mut u32,
    mut trigger: impl FnMut(u32, i32),
) -> bool {
    let gate = ((flags_504 & 2) != 0 || (flags_505 & 2) != 0)
        && (speed_field & 0x7FFF_FFFF) != 0
        && height < 10.0;
    if !gate {
        return false;
    }
    trigger(2, 160);
    if state_2100 == 1 {
        *counter_1508 = counter_1508.wrapping_add(1);
    }
    true
}

/// `sub_40D260`: same non-zero speed/height guards, then the dot product must
/// be strictly below -0.5 before calling `sub_40CF60(a1, 2, 160)`.
pub fn sub_40d260(
    speed_field: u32,
    height: f32,
    dot_value: f32,
    state_2100: i32,
    counter_1508: &mut u32,
    mut trigger: impl FnMut(u32, i32),
) -> bool {
    let gate = (speed_field & 0x7FFF_FFFF) != 0 && height < 10.0 && dot_value < -0.5;
    if !gate {
        return false;
    }
    trigger(2, 160);
    if state_2100 == 1 {
        *counter_1508 = counter_1508.wrapping_add(1);
    }
    true
}

/// `sub_410B70`: store the `sub_41D600` value at +2052 and XOR its sign bit for
/// `dword_7C4CF0 != 0` and for flag bit 1 at +1449.
pub fn sub_410b70(value: f32, global_7c4cf0_nonzero: bool, flag_1449_bit1: bool) -> f32 {
    let mut bits = value.to_bits();
    if global_7c4cf0_nonzero {
        bits ^= 0x8000_0000;
    }
    if flag_1449_bit1 {
        bits ^= 0x8000_0000;
    }
    f32::from_bits(bits)
}

// ---------------------------------------------------------------------------
// 0x0041Exxx / 0x00420xxx
// ---------------------------------------------------------------------------

/// `sub_41E940`: release the non-zero handles among seven slots and clear them.
/// The loop leaves `i == 6` in the result register (increment happens after the
/// body).  The release call is a closure because `sub_545B30` is a resource
/// layer primitive.
pub fn sub_41e940(handles: &mut [u32; 7], mut release: impl FnMut(u32)) -> usize {
    let mut result = 0;
    for i in 0..7 {
        if handles[i] != 0 {
            release(handles[i]);
            handles[i] = 0;
        }
        result = i;
    }
    result
}

/// `sub_420630`: for each of 29 entries whose active slot at +8 is non-zero,
/// write -1 to the +0 slot, release, and clear the active slot.
pub fn sub_420630(
    heads: &mut [i32; 29],
    active: &mut [i32; 29],
    mut release: impl FnMut(),
) -> usize {
    let mut result = 0;
    for i in 0..29 {
        if active[i] != 0 {
            heads[i] = -1;
            release();
            active[i] = 0;
        }
        result = i;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00427440
// ---------------------------------------------------------------------------

/// `sub_427440`: delta = a2[2..5] - a1[0..3], dot delta with a2[19..22],
/// multiply by 65536.0 and convert with the x87 round-to-nearest-even `fistp`.
pub fn sub_427440(a1: &[f32; 3], a2: &[f32; 22]) -> i32 {
    let delta = [a2[2] - a1[0], a2[3] - a1[1], a2[4] - a1[2]];
    let dot = f64::from(delta[2]) * f64::from(a2[21])
        + f64::from(delta[1]) * f64::from(a2[20])
        + f64::from(delta[0]) * f64::from(a2[19]);
    (dot * 65536.0).round_ties_even() as i32
}

// ---------------------------------------------------------------------------
// 0x0042Fxxx
// ---------------------------------------------------------------------------

/// `sub_42F100`: store a monotonically increasing value in `current[index]`;
/// only an increase invokes `sub_42F080`.  A decrease is stored silently.
pub fn sub_42f100(
    current: &mut [i32],
    index: usize,
    value: i32,
    mut on_increase: impl FnMut(i32, usize),
) -> i32 {
    let old = current[index];
    if old != value {
        if old < value {
            on_increase(value, index);
        }
        current[index] = value;
        return value;
    }
    old
}

/// `sub_42F150`: voice volume is `(127 * master) >> 7`, passed with the
/// constant 64 to `sub_42E1F0(dword_5CF0D4, a1, volume, 64)`.
pub fn sub_42f150(
    voice: i32,
    input: i32,
    master: i32,
    mut submit: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    let scaled = (127_i32.wrapping_mul(master)) >> 7;
    submit(voice, input, scaled, 64)
}

// ---------------------------------------------------------------------------
// 0x00431xxx
// ---------------------------------------------------------------------------

/// `sub_431730`: for every entry call `sub_431550(base + 548*i,
/// base + 548*i + 476)`; the result is the final loop index.
pub fn sub_431730(count: i32, mut call: impl FnMut(usize, usize)) -> i32 {
    let mut i = 0;
    while i < count {
        let base = 548 * i as usize;
        call(base, base + 476);
        i += 1;
    }
    i
}

/// `sub_431AE0`: walk the `+40` next chain, capturing the next pointer before
/// clearing each node with `sub_431860`; the head is cleared once.
pub fn sub_431ae0(
    first: u32,
    mut next_of: impl FnMut(u32) -> u32,
    mut clear: impl FnMut(u32),
) -> u32 {
    let mut current = first;
    loop {
        let next = next_of(current);
        clear(current);
        if next == 0 {
            return 0;
        }
        current = next;
    }
}

// ---------------------------------------------------------------------------
// 0x0043Axxx / 0x0043Exxx
// ---------------------------------------------------------------------------

/// `sub_43A740`: gear indicator selection.  `table` is `unk_5B0434`, read from
/// pairfinal as `[4, 10, 20, 40, 60, 80, 112, 140]`.  `dword_7C4BEC == 1`
/// selects `token & 1`, otherwise slot 0.  Inactive racers do not write.
pub fn sub_43a740(
    token: usize,
    two_player: bool,
    active: bool,
    speed: f32,
    position: i32,
    lap_len: i32,
    table: &[f32; 8],
) -> Option<(usize, usize, i32)> {
    if !active {
        return None;
    }
    let slot = if two_player { token & 1 } else { 0 };
    let mut index = 0usize;
    while index + 1 < table.len() && speed > table[index + 1] {
        index += 1;
    }
    let fraction = (speed - table[index]).trunc() as i32;
    let step = if fraction < 0 {
        -3
    } else if fraction < 3 {
        3
    } else if fraction < 20 {
        5
    } else {
        7
    };
    let mut new_position = position + step;
    if step > 0 {
        if new_position >= lap_len {
            new_position -= lap_len;
        }
    } else if new_position < 0 {
        new_position += lap_len;
    }
    Some((slot, index, new_position))
}

/// `sub_43E310`: clamp `x` (`*(float *)(a1 + 0x430)`) to [-3, 3], compute
/// `t = (x + 3) * (1/6)`, `factor = 1 - (1 - t) * a2`, then scale
/// `result = [x*factor, y*factor^2, z*factor]`.  A zero `a2` (bit 31 ignored)
/// leaves the vector untouched.
pub fn sub_43e310(x: f32, a2: f32, result: &mut [f32; 3]) {
    if a2.to_bits() & 0x7FFF_FFFF == 0 {
        return;
    }
    let clamped = if x < -3.0 {
        -3.0
    } else if x > 3.0 {
        3.0
    } else {
        x
    };
    let t = (clamped + 3.0) * f32::from_bits(0x3E2A_AAAB);
    let u = 1.0 - t;
    let factor = 1.0 - u * a2;
    result[0] *= factor;
    result[1] *= factor * factor;
    result[2] *= factor;
}

// ---------------------------------------------------------------------------
// 0x0044Dxxx
// ---------------------------------------------------------------------------

/// `sub_44DFD0`: weighted sum of three absolute dot products.  The shared
/// direction is `a1[41..44]`, the three vectors are `a1[13..16]`,
/// `a1[16..19]`, `a1[19..22]`, and the weights are `a1[36..39]`.
pub fn sub_44dfd0(a1: &[f32; 44]) -> f32 {
    fn dot(x: &[f32], y: &[f32]) -> f32 {
        x[2] * y[2] + x[1] * y[1] + x[0] * y[0]
    }
    let direction = &a1[41..44];
    let mut acc = dot(direction, &a1[13..16]).abs() * a1[36];
    acc = dot(direction, &a1[16..19]).abs() * a1[37] + acc;
    acc = dot(direction, &a1[19..22]).abs() * a1[38] + acc;
    acc
}

// ---------------------------------------------------------------------------
// 0x00450xxx
// ---------------------------------------------------------------------------

/// `sub_450000`: insert or update a 60-entry table of {key, 42 dwords}.  The
/// gate requires selector 1 and three equal tag values.  Returns whether the
/// row was written (the retail function's own eax is always 0).
pub fn sub_450000(
    selector: i32,
    key: i32,
    client_tag: i32,
    payload: &[u32; 42],
    global_7c4b80: i32,
    global_67be74: i32,
    keys: &mut [i32; 60],
    rows: &mut [[u32; 42]; 60],
) -> bool {
    if selector != 1 || global_7c4b80 != global_67be74 || global_7c4b80 != client_tag {
        return false;
    }
    let mut first_free = None;
    for i in 0..60 {
        if keys[i] == -1 && first_free.is_none() {
            first_free = Some(i);
        }
        if keys[i] == key {
            rows[i] = *payload;
            return true;
        }
    }
    if let Some(slot) = first_free {
        keys[slot] = key;
        rows[slot] = *payload;
        return true;
    }
    false
}

/// `sub_450FC0`: repeatedly ask the `sub_450EC0` step while it returns
/// non-zero; the loop count becomes `*a3` and the function returns 1.
pub fn sub_450fc0(mut step: impl FnMut(i32) -> bool) -> i32 {
    let mut i = 0;
    while step(i) {
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x00460xxx / 0x00461xxx
// ---------------------------------------------------------------------------

/// `sub_460DB0`: `(float)sub_547250(*(float *)(a1 + 24), *(float *)(a1 + 32))`.
/// The helper is the verified atan2-turn wrapper in `retail_state_ops104`.
pub fn sub_460db0(a1: &[f32; 9]) -> f32 {
    crate::retail_state_ops104::sub_547250(a1[6], a1[8]) as f32
}

/// `sub_4618D0`: rotation input for the inverse Y and X matrices.
/// Non-zero `a1`: `(-(tick & 63) * 0.05, +(tick & 63) * 0.05)`.  Zero `a1`:
/// `(0.1, 0.2)`.
pub fn sub_4618d0(animated: bool, tick: u32) -> (f32, f32) {
    if animated {
        let low = (tick & 0x3F) as i32;
        ((-(low as f64) * 0.05) as f32, ((low as f64) * 0.05) as f32)
    } else {
        (0.1, 0.2)
    }
}

/// `sub_464850`: first enabled word (non-zero in `word_5B2EA4`) whose
/// `sub_475E50` threshold is not above `sub_476BF0`, else the entry count.
pub fn sub_464850(enabled: &[u8], score: f32, threshold: f32) -> usize {
    for (i, &flag) in enabled.iter().enumerate() {
        if flag != 0 && score >= threshold {
            return i;
        }
    }
    enabled.len()
}

/// `sub_4654B0`: call `sub_484B80(a2)` only when the first argument is
/// non-zero; a zero first argument is returned unchanged.
pub fn sub_4654b0(result: i32, call: impl FnOnce() -> i32) -> i32 {
    if result != 0 {
        call()
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x00469xxx
// ---------------------------------------------------------------------------

/// `sub_469390`: `sub_469130()` then the documented `sub_469170` commands.
pub fn sub_469390(mut reset: impl FnMut(), mut set_state: impl FnMut(u32, i32) -> i32) -> i32 {
    reset();
    let mut last = 0;
    for &(key, value) in &[(0xD, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0)] {
        last = set_state(key, value);
    }
    last
}

/// `sub_4693E0`: same reset, commands in a different order.
pub fn sub_4693e0(mut reset: impl FnMut(), mut set_state: impl FnMut(u32, i32) -> i32) -> i32 {
    reset();
    let mut last = 0;
    for &(key, value) in &[(4, 0), (0xD, 0), (0x15, 0), (0x68, 0), (2, 0)] {
        last = set_state(key, value);
    }
    last
}

/// `sub_4694D0`: same reset, ends with `sub_469170(0x2C2, 1)`.
pub fn sub_4694d0(mut reset: impl FnMut(), mut set_state: impl FnMut(u32, i32) -> i32) -> i32 {
    reset();
    let mut last = 0;
    for &(key, value) in &[(0xD, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0), (0x2C2, 1)] {
        last = set_state(key, value);
    }
    last
}

/// `sub_469430`: compute `dword_8287C8` from 7C3D48/8287CC, replace the low
/// byte of `dword_8287D0` with `sub_442760() != 0`, call `sub_523900`,
/// `sub_469130`, then six `sub_469170` commands.
///
/// pairfinal: dword_7C3D48=1, dword_8287CC=1, dword_8287D0=1, dword_8287C8=1.
pub fn sub_469430(
    flag_7c3d48_nonzero: bool,
    global_8287cc: i32,
    global_8287d0: u32,
    probe_nonzero: bool,
    mut reset: impl FnMut(),
    mut other: impl FnMut(),
    mut set_state: impl FnMut(u32, i32) -> i32,
) -> (i32, u32, i32) {
    let flag_c8 = if flag_7c3d48_nonzero {
        global_8287cc
    } else {
        0
    };
    let flag_d0 = (global_8287d0 & !0xFF) | u32::from(probe_nonzero);
    other();
    reset();
    let mut last = 0;
    for &(key, value) in &[
        (4, flag_c8),
        (0x6A, 1),
        (0x15, flag_d0 as i32),
        (0x68, 0),
        (2, 0),
        (0xD, 0),
    ] {
        last = set_state(key, value);
    }
    (flag_c8, flag_d0, last)
}

// ---------------------------------------------------------------------------
// 0x0046Dxxx
// ---------------------------------------------------------------------------

/// `sub_46D6E0`: with `fSwap` enabled store `(a1, a2, a4, a3)` at
/// 689500/04/08/0C and call `sub_46D630(dword_689510, dword_689514)`.
pub fn sub_46d6e0<F: FnOnce(i32, i32) -> i32>(
    swap_enabled: bool,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    state: &mut [i32; 4],
    call_args: (i32, i32),
    next: F,
) -> i32 {
    if swap_enabled {
        state.copy_from_slice(&[a1, a2, a4, a3]);
        next(call_args.0, call_args.1)
    } else {
        a1
    }
}

// ---------------------------------------------------------------------------
// 0x00470xxx
// ---------------------------------------------------------------------------

const SCALE_1_OVER_127: u64 = 0x3F80_2040_8102_0408;

fn scale_1_over_127(value: i32) -> f32 {
    (f64::from(value) * f64::from_bits(SCALE_1_OVER_127)) as f32
}

/// `sub_4702D0`: when `dword_729284 == 0`, scale `dword_7C3CF0` by the double
/// constant 1/127 and pass `(value, 0)` to `sub_4BC770`.
pub fn sub_4702d0(master: i32, submit: impl FnOnce(f32, i32)) -> f32 {
    let value = scale_1_over_127(master);
    submit(value, 0);
    value
}

/// `sub_470310`: scale `dword_7C3CFC` by 1/127 and call `sub_4BC770(v, 0)`.
pub fn sub_470310(master: i32, submit: impl FnOnce(f32, i32)) -> f32 {
    let value = scale_1_over_127(master);
    submit(value, 0);
    value
}

/// `sub_470350`: choose `dword_5AEBFC` when `dword_729284 != 0`, otherwise
/// `dword_7C3D00`, scale by 1/127 and call `sub_4BC770(v, 0)`.
pub fn sub_470350(
    master: i32,
    alternative: i32,
    probe_nonzero: bool,
    submit: impl FnOnce(f32, i32),
) -> f32 {
    let source = if probe_nonzero { alternative } else { master };
    let value = scale_1_over_127(source);
    submit(value, 0);
    value
}

/// `sub_4703A0`: same override with `dword_5AEC00` / `dword_7C3D04`.
pub fn sub_4703a0(
    master: i32,
    alternative: i32,
    probe_nonzero: bool,
    submit: impl FnOnce(f32, i32),
) -> f32 {
    let source = if probe_nonzero { alternative } else { master };
    let value = scale_1_over_127(source);
    submit(value, 0);
    value
}

/// `sub_4703F0`: scale `dword_7C3D08` by 1/127 and call `sub_4BC770(v, 0)`.
pub fn sub_4703f0(master: i32, submit: impl FnOnce(f32, i32)) -> f32 {
    let value = scale_1_over_127(master);
    submit(value, 0);
    value
}

// ---------------------------------------------------------------------------
// 0x00472xxx: vehicle-record flag getters.
//
// The retail body resolves `a1` to the record with `sub_4734F0(a1)` and then
// reads a fixed field.  Here the caller hands over the record bytes directly;
// the offsets and masks are unchanged.
// ---------------------------------------------------------------------------

fn record_flags(record: &[u8]) -> u32 {
    record_u32(record, 888)
}

/// `sub_472A00`: `*(u32 *)(record + 888) & 0x400`.
pub fn sub_472a00(record: &[u8]) -> u32 {
    record_flags(record) & 0x400
}

/// `sub_472A50`: `*(u32 *)(record + 888) & 0x800`.
pub fn sub_472a50(record: &[u8]) -> u32 {
    record_flags(record) & 0x800
}

/// `sub_472AA0`: `*(u32 *)(record + 888) & 0x1000`.
pub fn sub_472aa0(record: &[u8]) -> u32 {
    record_flags(record) & 0x1000
}

/// `sub_472AF0`: `(*(u8 *)(record + 889) & 0x40) == 0`.
pub fn sub_472af0(record: &[u8]) -> bool {
    record_u8(record, 889) & 0x40 == 0
}

/// `sub_472B40`: `*(u32 *)(record + 888) & 0x2000`.
pub fn sub_472b40(record: &[u8]) -> u32 {
    record_flags(record) & 0x2000
}

/// `sub_472B90`: `*(u32 *)(record + 888) & 0x80`.
pub fn sub_472b90(record: &[u8]) -> u32 {
    record_flags(record) & 0x80
}

/// `sub_472BE0`: `*(u32 *)(record + 888) & 0x100`.
pub fn sub_472be0(record: &[u8]) -> u32 {
    record_flags(record) & 0x100
}

/// `sub_472C30`: `*(u32 *)(record + 888) & 0x200`.
pub fn sub_472c30(record: &[u8]) -> u32 {
    record_flags(record) & 0x200
}

/// `sub_472CC0`: `*(u32 *)(record + 888) & 0x40`.
pub fn sub_472cc0(record: &[u8]) -> u32 {
    record_flags(record) & 0x40
}

/// `sub_472D10`: `*(u32 *)(record + 888) & 8`.
pub fn sub_472d10(record: &[u8]) -> u32 {
    record_flags(record) & 8
}

/// `sub_472D40`: `*(u32 *)(record + 888) & 4`.
pub fn sub_472d40(record: &[u8]) -> u32 {
    record_flags(record) & 4
}

/// `sub_472D70`: `*(u32 *)(record + 888) & 2`.
pub fn sub_472d70(record: &[u8]) -> u32 {
    record_flags(record) & 2
}

/// `sub_472E00`: `*(u32 *)(record + 888) & 1`.
pub fn sub_472e00(record: &[u8]) -> u32 {
    record_flags(record) & 1
}

/// `sub_472E50`: `*(u32 *)(record + 888) & 0x8000`.
pub fn sub_472e50(record: &[u8]) -> u32 {
    record_flags(record) & 0x8000
}

/// `sub_472FD0`: zero-extended byte at `record + 953`.
pub fn sub_472fd0(record: &[u8]) -> u32 {
    u32::from(record_u8(record, 953))
}

/// `sub_473090`: `*(u32 *)(record + 812) + 1`.
pub fn sub_473090(record: &[u8]) -> i32 {
    record_u32(record, 812).wrapping_add(1) as i32
}

/// `sub_4730C0`: `sub_473090(a1) - 1`, i.e. the raw dword at `record + 812`.
pub fn sub_4730c0(record: &[u8]) -> i32 {
    sub_473090(record).wrapping_sub(1)
}

// ---------------------------------------------------------------------------
// 0x00473xxx
// ---------------------------------------------------------------------------

/// `sub_473770`: if the dword at +4 is non-zero, release it; returns 0.
pub fn sub_473770(has_pointer: bool, mut release: impl FnMut()) -> i32 {
    if has_pointer {
        release();
    }
    0
}

/// `sub_4736D0`: null returns -1; otherwise run `sub_473770` and return 0.
pub fn sub_4736d0(object_present: bool, has_pointer: bool, release: impl FnMut()) -> i32 {
    if !object_present {
        return -1;
    }
    sub_473770(has_pointer, release);
    0
}

/// `sub_473920`: for each i in `0..count`, call `sub_472920(i)` and then
/// `sub_472920(j)` for every `j` in `i+1..count`.
pub fn sub_473920(count: usize, mut visit: impl FnMut(usize)) -> usize {
    for i in 0..count {
        visit(i);
        for j in (i + 1)..count {
            visit(j);
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_401080_forwards_16mb_alloc_request() {
        let mut requested = 0usize;
        let result = sub_401080(|size| {
            requested = size;
            0x1234
        });
        assert_eq!(requested, 0x0100_0000);
        assert_eq!(result, 0x1234);
    }

    #[test]
    fn sub_404650_and_404740_gate_and_set_link_flags() {
        assert_eq!(sub_404650(true, 0), (true, 8));
        assert_eq!(sub_404650(true, 0xF7), (true, 0xFF));
        assert_eq!(sub_404650(false, 0x10), (false, 0x10));
        assert!(sub_404740(Some(0), true));
        assert!(!sub_404740(Some(0), false));
        assert!(!sub_404740(Some(1), true));
        assert!(!sub_404740(None, true));
        assert!(!sub_404740(None, false));
    }

    #[test]
    fn sub_408350_follows_fallback_only_for_kind_three() {
        assert_eq!(sub_408350(3, 10, || 0xABC), 0xABC);
        assert_eq!(sub_408350(2, 10, || 0xABC), 10);
        assert_eq!(sub_408350(0xFF, 10, || 0xABC), 10);
    }

    #[test]
    fn sub_40c570_thresholds_use_pairfinal_constants() {
        // dbl_5914C0 read from pairfinal.full.bin is 300.0.
        assert_eq!(f64::from_bits(0x4072_C000_0000_0000), 300.0);
        assert!(!sub_40c570(true, 300.0, Some((0, 0))));
        assert!(!sub_40c570(true, 10.0, Some((0, 3))));
        assert!(sub_40c570(true, 10.0, Some((1, 3))));
        assert!(!sub_40c570(true, 10.0, Some((1, 2))));
        assert!(sub_40c570(true, 300.000_000_1, Some((0, 0))));
        assert!(sub_40c570(false, 0.0, Some((0, 0))));
        assert!(sub_40c570(true, 0.0, None));
    }

    #[test]
    fn sub_40cac0_scans_first_flagged_within_49() {
        let entries = [(0u8, 0i32), (2, 0), (1, 49), (1, -48)];
        assert_eq!(sub_40cac0(&entries), Some(3));
        assert_eq!(sub_40cac0(&[(0, 0), (0x20, 48)]), Some(1));
        assert_eq!(sub_40cac0(&[(0x10, 0)]), None);
        assert_eq!(sub_40cac0(&[(0x21, -50)]), None);
        assert_eq!(sub_40cac0(&[(0x21, -49)]), None);
        assert_eq!(sub_40cac0(&[(1, 48)]), Some(0));
        assert_eq!(sub_40cac0(&[]), None);
    }

    #[test]
    fn sub_40d1e0_gates_and_increments_state_counter() {
        let mut triggers = Vec::new();
        let mut counter = 0u32;
        assert!(sub_40d1e0(0, 2, 1, 9.5, 1, &mut counter, |a, b| {
            triggers.push((a, b))
        }));
        assert_eq!(triggers, vec![(2, 160)]);
        assert_eq!(counter, 1);
        assert!(sub_40d1e0(2, 0, 1, 9.5, 0, &mut counter, |_, _| {}));
        assert_eq!(counter, 1);
        assert!(!sub_40d1e0(0, 0, 1, 9.5, 1, &mut counter, |_, _| {}));
        assert!(!sub_40d1e0(2, 2, 1, 10.0, 1, &mut counter, |_, _| {}));
        assert!(!sub_40d1e0(
            2,
            2,
            0x8000_0000,
            0.0,
            1,
            &mut counter,
            |_, _| {}
        ));
        assert!(sub_40d1e0(
            2,
            0,
            0x8000_0001,
            -1.0,
            1,
            &mut counter,
            |_, _| {}
        ));
        assert_eq!(counter, 2);
    }

    #[test]
    fn sub_40d260_uses_dot_threshold_minus_half() {
        let mut counter = 0u32;
        let mut calls = 0;
        assert!(!sub_40d260(1, 10.0, -1.0, 1, &mut counter, |_, _| calls += 1));
        assert_eq!(calls, 0);
        assert!(sub_40d260(1, 9.99, -0.5001, 1, &mut counter, |_, _| {
            calls += 1
        }));
        assert_eq!(calls, 1);
        assert_eq!(counter, 1);
        assert!(!sub_40d260(1, 9.99, -0.5, 0, &mut counter, |_, _| calls += 1));
        assert!(!sub_40d260(
            0x8000_0000,
            0.0,
            -2.0,
            0,
            &mut counter,
            |_, _| calls += 1
        ));
        assert_eq!(calls, 1);
        // dbl_5914F0 is -0.5; dbl_5914E0/E8 are 10.0.
        assert_eq!(f64::from_bits(0xBFE0_0000_0000_0000), -0.5);
        assert_eq!(f64::from_bits(0x4024_0000_0000_0000), 10.0);
    }

    #[test]
    fn sub_410b70_toggles_sign_bit_on_two_conditions() {
        assert_eq!(sub_410b70(1.0, false, false).to_bits(), 0x3F80_0000);
        assert_eq!(sub_410b70(1.0, true, false).to_bits(), 0xBF80_0000);
        assert_eq!(sub_410b70(1.0, false, true).to_bits(), 0xBF80_0000);
        assert_eq!(sub_410b70(1.0, true, true).to_bits(), 0x3F80_0000);
        assert_eq!(sub_410b70(-2.5, true, false).to_bits(), 0x4020_0000);
        assert_eq!(sub_410b70(-2.5, false, false).to_bits(), 0xC020_0000);
    }

    #[test]
    fn sub_41e940_clears_seven_handles_and_returns_six() {
        let mut handles = [0u32, 5, 0, 7, 0, 0, 9];
        let mut released = Vec::new();
        let result = sub_41e940(&mut handles, |h| released.push(h));
        assert_eq!(released, vec![5, 7, 9]);
        assert_eq!(handles, [0; 7]);
        assert_eq!(result, 6);
        let mut none = [0u32; 7];
        let mut calls = 0;
        assert_eq!(sub_41e940(&mut none, |_| calls += 1), 6);
        assert_eq!(calls, 0);
    }

    #[test]
    fn sub_420630_clears_twenty_nine_active_slots() {
        let mut heads = [99i32; 29];
        let mut active = [0i32; 29];
        heads[0] = 5;
        heads[28] = 7;
        active[0] = 1;
        active[5] = 2;
        active[28] = 3;
        active[3] = -1;
        let mut calls = 0;
        let result = sub_420630(&mut heads, &mut active, || calls += 1);
        assert_eq!(result, 28);
        assert_eq!(calls, 4);
        assert_eq!(active, [0; 29]);
        assert_eq!(heads[0], -1);
        assert_eq!(heads[5], -1);
        assert_eq!(heads[28], -1);
        assert_eq!(heads[1], 99);
        assert_eq!(heads[27], 99);
    }

    #[test]
    fn sub_427440_dot_times_65536_rounds_ties_to_even() {
        assert_eq!(f32::from_bits(0x4780_0000), 65536.0);
        let a1 = [1.0f32, 2.0, 3.0];
        let mut a2 = [0.0f32; 22];
        a2[2..5].copy_from_slice(&[4.0, 6.0, 8.0]);
        a2[19..22].copy_from_slice(&[0.0, 0.0, 1.0]);
        assert_eq!(sub_427440(&a1, &a2), 327_680);
        a2[19..22].copy_from_slice(&[1.0, 1.0, 1.0]);
        assert_eq!(sub_427440(&a1, &a2), 786_432);

        let zero = [0.0f32; 3];
        let mut scaled = [0.0f32; 22];
        scaled[2] = 1.0;
        scaled[19] = 1.5 / 65536.0;
        assert_eq!(sub_427440(&zero, &scaled), 2);
        scaled[19] = 2.5 / 65536.0;
        assert_eq!(sub_427440(&zero, &scaled), 2);
        scaled[19] = -1.5 / 65536.0;
        assert_eq!(sub_427440(&zero, &scaled), -2);
        scaled[19] = -2.5 / 65536.0;
        assert_eq!(sub_427440(&zero, &scaled), -2);
    }

    #[test]
    fn sub_42f100_raises_slot_calling_callback_only_on_increase() {
        let mut current = [10i32, 20];
        let mut calls = Vec::new();
        assert_eq!(sub_42f100(&mut current, 1, 5, |v, i| calls.push((v, i))), 5);
        assert_eq!(current, [10, 5]);
        assert!(calls.is_empty());
        assert_eq!(sub_42f100(&mut current, 1, 9, |v, i| calls.push((v, i))), 9);
        assert_eq!(current, [10, 9]);
        assert_eq!(calls, vec![(9, 1)]);
        assert_eq!(sub_42f100(&mut current, 1, 9, |v, i| calls.push((v, i))), 9);
        assert_eq!(calls.len(), 1);
    }

    #[test]
    fn sub_42f150_scales_127_master_by_100_to_99() {
        assert_eq!(
            sub_42f150(-1, 5, 100, |v, i, s, c| {
                assert_eq!((v, i, s, c), (-1, 5, 99, 64));
                7
            }),
            7
        );
        assert_eq!((127i32 * 100) >> 7, 99);
        assert_eq!((127i32 * 127) >> 7, 126);
        assert_eq!((127i32 * 255) >> 7, 253);
        for (n, expected) in [(0i32, 0i32), (1, 0)] {
            assert_eq!((127i32 * n) >> 7, expected);
        }
        let value = sub_42f150(3, 1, 1, |_, _, s, _| s);
        assert_eq!(value, 0);
    }

    #[test]
    fn sub_431730_visits_548_stride_pairs_with_476_span() {
        let mut pairs = Vec::new();
        let result = sub_431730(3, |a, b| pairs.push((a, b)));
        assert_eq!(result, 3);
        assert_eq!(pairs, vec![(0, 476), (548, 1024), (1096, 1572)]);
        assert_eq!(sub_431730(0, |_, _| panic!("must not be called")), 0);
    }

    #[test]
    fn sub_431ae0_walks_next_chain_and_clears_every_node() {
        let mut visits = Vec::new();
        let mut next = |n: u32| match n {
            1 => 2,
            2 => 3,
            3 => 0,
            _ => 0,
        };
        let result = sub_431ae0(1, &mut next, |n| visits.push(n));
        assert_eq!(visits, vec![1, 2, 3]);
        assert_eq!(result, 0);
        let mut single = Vec::new();
        assert_eq!(sub_431ae0(9, |_| 0, |n| single.push(n)), 0);
        assert_eq!(single, vec![9]);
    }

    #[test]
    fn sub_43a740_gear_shift_uses_pairfinal_threshold_table() {
        let table = [4.0f32, 10.0, 20.0, 40.0, 60.0, 80.0, 112.0, 140.0];
        assert_eq!(
            sub_43a740(0, false, true, 2.0, 5, 100, &table),
            Some((0, 0, 2))
        );
        assert_eq!(
            sub_43a740(0, false, true, 5.0, 5, 100, &table),
            Some((0, 0, 8))
        );
        assert_eq!(
            sub_43a740(0, false, true, 15.0, 99, 100, &table),
            Some((0, 1, 4))
        );
        assert_eq!(
            sub_43a740(0, false, true, 35.0, 98, 100, &table),
            Some((0, 2, 3))
        );
        assert_eq!(
            sub_43a740(0, false, true, 65.0, 5, 100, &table),
            Some((0, 4, 10))
        );
        assert_eq!(
            sub_43a740(0, false, true, 100.0, 95, 100, &table),
            Some((0, 5, 2))
        );
        assert_eq!(
            sub_43a740(0, false, true, 130.0, 5, 100, &table),
            Some((0, 6, 10))
        );
        assert_eq!(
            sub_43a740(0, false, true, 139.9, 5, 100, &table),
            Some((0, 6, 12))
        );
        assert_eq!(
            sub_43a740(0, false, true, 140.0, 5, 100, &table),
            Some((0, 6, 12))
        );
        assert_eq!(
            sub_43a740(0, false, true, 141.0, 5, 100, &table),
            Some((0, 7, 8))
        );
        assert_eq!(
            sub_43a740(0, false, true, 2.0, 1, 100, &table),
            Some((0, 0, 98))
        );
        assert_eq!(
            sub_43a740(0, false, true, 2.0, 0, 100, &table),
            Some((0, 0, 97))
        );
        assert_eq!(sub_43a740(0, false, false, 2.0, 0, 100, &table), None);
        assert_eq!(
            sub_43a740(5, true, true, 5.0, 5, 100, &table),
            Some((1, 0, 8))
        );
        assert_eq!(
            sub_43a740(4, true, true, 5.0, 5, 100, &table),
            Some((0, 0, 8))
        );
    }

    #[test]
    fn sub_43e310_curve_scales_xz_and_squared_y_clamps_3() {
        assert_eq!(f32::from_bits(0x4040_0000), 3.0);
        assert_eq!(f32::from_bits(0xC040_0000), -3.0);
        assert_eq!(f32::from_bits(0x3E2A_AAAB), 1.0 / 6.0);
        let mut v = [1.0f32, 1.0, 1.0];
        sub_43e310(0.0, 0.5, &mut v);
        assert_eq!(v[0].to_bits(), 0x3F40_0000);
        assert_eq!(v[1].to_bits(), 0x3F10_0000);
        assert_eq!(v[2].to_bits(), 0x3F40_0000);
        let mut v = [2.0f32, 3.0, 4.0];
        sub_43e310(30.0, 0.5, &mut v);
        assert_eq!(v, [2.0, 3.0, 4.0]);
        let mut v = [2.0f32, 3.0, 4.0];
        sub_43e310(-99.0, 0.5, &mut v);
        assert_eq!(v, [1.0, 0.75, 2.0]);
        let mut v = [2.0f32, 3.0, 4.0];
        sub_43e310(0.0, 0.0, &mut v);
        assert_eq!(v, [2.0, 3.0, 4.0]);
        let mut v = [2.0f32, 3.0, 4.0];
        sub_43e310(0.0, f32::from_bits(0x8000_0000), &mut v);
        assert_eq!(v, [2.0, 3.0, 4.0]);
    }

    #[test]
    fn sub_44dfd0_weighted_abs_dots_match_fields_41_13_16_19() {
        let mut a = [0.0f32; 44];
        a[41..44].copy_from_slice(&[1.0, 2.0, 0.0]);
        a[13] = 1.0;
        a[17] = 1.0;
        a[21] = 1.0;
        a[36] = 2.0;
        a[37] = 3.0;
        a[38] = 4.0;
        assert_eq!(sub_44dfd0(&a), 8.0);
        a[13] = -1.0;
        assert_eq!(sub_44dfd0(&a), 8.0);
        a[41..44].copy_from_slice(&[0.0, 0.0, 1.0]);
        assert_eq!(sub_44dfd0(&a), 4.0);
    }

    #[test]
    fn sub_450000_inserts_or_updates_60_slot_table() {
        let mut keys = [-1i32; 60];
        let mut rows = [[0u32; 42]; 60];
        let mut payload = [0u32; 42];
        payload[0] = 0xAA;
        payload[41] = 0x55;
        assert!(sub_450000(1, 42, 7, &payload, 7, 7, &mut keys, &mut rows));
        assert_eq!(keys[0], 42);
        assert_eq!(rows[0], payload);
        assert_eq!(keys[59], -1);
        let mut payload2 = [0u32; 42];
        payload2[0] = 0xBB;
        assert!(sub_450000(1, 42, 7, &payload2, 7, 7, &mut keys, &mut rows));
        assert_eq!(keys[0], 42);
        assert_eq!(rows[0], payload2);
        assert_eq!(keys.iter().filter(|&&k| k == 42).count(), 1);
        assert!(!sub_450000(0, 5, 7, &payload, 7, 7, &mut keys, &mut rows));
        assert!(!sub_450000(1, 5, 8, &payload, 7, 7, &mut keys, &mut rows));
        assert!(!sub_450000(1, 5, 7, &payload, 8, 7, &mut keys, &mut rows));
        keys[59] = -1;
        assert!(sub_450000(1, 5, 7, &payload, 7, 7, &mut keys, &mut rows));
        assert_eq!(keys[1], 5);
        assert_eq!(keys[59], -1);
        keys.fill(1);
        keys[59] = -1;
        assert!(sub_450000(1, 9, 7, &payload, 7, 7, &mut keys, &mut rows));
        assert_eq!(keys[59], 9);
        keys.fill(1);
        assert!(!sub_450000(1, 9, 7, &payload, 7, 7, &mut keys, &mut rows));
    }

    #[test]
    fn sub_450fc0_counts_until_step_returns_zero() {
        assert_eq!(sub_450fc0(|i| i < 5), 5);
        assert_eq!(sub_450fc0(|_| false), 0);
        assert_eq!(sub_450fc0(|i| i < 100), 100);
        let mut seen = Vec::new();
        assert_eq!(
            sub_450fc0(|i| {
                seen.push(i);
                i < 2
            }),
            2
        );
        assert_eq!(seen, vec![0, 1, 2]);
    }

    #[test]
    fn sub_460db0_atan2_turn_fraction_matches_helper() {
        let mut a = [0.0f32; 9];
        a[6] = 1.0;
        a[8] = 1.0;
        assert_eq!(sub_460db0(&a).to_bits(), 0x3E00_0001);
        a[8] = 0.0;
        assert_eq!(sub_460db0(&a).to_bits(), 0x3E80_0001);
        a[6] = -1.0;
        assert_eq!(sub_460db0(&a).to_bits(), 0xBE80_0001);
        a[6] = 0.0;
        assert_eq!(sub_460db0(&a).to_bits(), 0);
        assert_eq!(f64::from_bits(0x3FC4_5F30_8DCD_99B8), 0.159154958);
    }

    #[test]
    fn sub_4618d0_uses_tick_low_six_bits_and_fallback_01_02() {
        let (yi, xi) = sub_4618d0(true, 559);
        assert_eq!(yi.to_bits(), 0xC016_6666);
        assert_eq!(xi.to_bits(), 0x4016_6666);
        let (yi, xi) = sub_4618d0(true, 64);
        assert_eq!(yi.to_bits(), 0x8000_0000);
        assert_eq!(xi.to_bits(), 0);
        let (yi, xi) = sub_4618d0(false, 559);
        assert_eq!(yi.to_bits(), 0x3DCC_CCCD);
        assert_eq!(xi.to_bits(), 0x3E4C_CCCD);
        assert_eq!(f64::from_bits(0x3FA9_9999_9999_999A), 0.05);
    }

    #[test]
    fn sub_464850_selects_first_enabled_below_threshold() {
        assert_eq!(sub_464850(&[0, 0, 1, 1], 5.0, 5.0), 2);
        assert_eq!(sub_464850(&[0, 0, 1, 1], 4.9, 5.0), 4);
        assert_eq!(sub_464850(&[0, 0, 0, 0], 99.0, 0.0), 4);
        assert_eq!(sub_464850(&[], 1.0, 0.0), 0);
        assert_eq!(sub_464850(&[1, 0, 1], 10.0, 10.0), 0);
    }

    #[test]
    fn sub_4654b0_returns_early_for_zero_argument() {
        let mut called = false;
        assert_eq!(
            sub_4654b0(0, || {
                called = true;
                9
            }),
            0
        );
        assert!(!called);
        assert_eq!(sub_4654b0(5, || 0x55), 0x55);
        assert_eq!(sub_4654b0(-1, || 7), 7);
    }

    #[test]
    fn sub_469390_4693e0_4694d0_emit_verified_state_commands() {
        let mut cmds = Vec::new();
        let mut resets = 0;
        let r = sub_469390(
            || resets += 1,
            |k, v| {
                cmds.push((k, v));
                cmds.len() as i32
            },
        );
        assert_eq!(resets, 1);
        assert_eq!(cmds, vec![(0xD, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0)]);
        assert_eq!(r, 5);

        let mut cmds = Vec::new();
        let mut resets = 0;
        let r = sub_4693e0(
            || resets += 1,
            |k, v| {
                cmds.push((k, v));
                cmds.len() as i32
            },
        );
        assert_eq!(resets, 1);
        assert_eq!(cmds, vec![(4, 0), (0xD, 0), (0x15, 0), (0x68, 0), (2, 0)]);
        assert_eq!(r, 5);

        let mut cmds = Vec::new();
        let mut resets = 0;
        let r = sub_4694d0(
            || resets += 1,
            |k, v| {
                cmds.push((k, v));
                cmds.len() as i32
            },
        );
        assert_eq!(resets, 1);
        assert_eq!(
            cmds,
            vec![(0xD, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0), (0x2C2, 1)]
        );
        assert_eq!(r, 6);
    }

    #[test]
    fn sub_469430_computes_flags_and_emits_six_commands() {
        // pairfinal: dword_7C3D48=1, dword_8287CC=1, dword_8287D0=1.
        let mut cmds = Vec::new();
        let mut resets = 0;
        let mut others = 0;
        let out = sub_469430(
            true,
            1,
            1,
            false,
            || resets += 1,
            || others += 1,
            |k, v| {
                cmds.push((k, v));
                7
            },
        );
        assert_eq!(out, (1, 0, 7));
        assert_eq!(resets, 1);
        assert_eq!(others, 1);
        assert_eq!(
            cmds,
            vec![(4, 1), (0x6A, 1), (0x15, 0), (0x68, 0), (2, 0), (0xD, 0)]
        );

        let out = sub_469430(false, 0x55, 0xABCD_0001, true, || {}, || {}, |_, _| 0);
        assert_eq!(out.0, 0);
        assert_eq!(out.1, 0xABCD_0001);
        let out = sub_469430(false, 0x55, 0xABCD_0001, false, || {}, || {}, |_, _| 0);
        assert_eq!(out.1, 0xABCD_0000);
    }

    #[test]
    fn sub_46d6e0_reorders_state_calls_scheduler_when_swap_enabled() {
        let mut state = [1i32, 2, 3, 4];
        let mut called = None;
        let r = sub_46d6e0(true, 10, 20, 30, 40, &mut state, (0x16D, 0x1CC), |a, b| {
            called = Some((a, b));
            99
        });
        assert_eq!(state, [10, 20, 40, 30]);
        assert_eq!(called, Some((0x16D, 0x1CC)));
        assert_eq!(r, 99);
        let mut state = [1i32, 2, 3, 4];
        let r = sub_46d6e0(false, 10, 20, 30, 40, &mut state, (0, 0), |_, _| {
            panic!("must not be called")
        });
        assert_eq!(state, [1, 2, 3, 4]);
        assert_eq!(r, 10);
    }

    #[test]
    fn sub_4702d0_through_4703f0_scale_values_by_one_over_127() {
        let k = f64::from_bits(SCALE_1_OVER_127);
        assert!((k - 1.0 / 127.0).abs() < 1e-18);
        let mut seen = None;
        let v = sub_4702d0(100, |value, flag| seen = Some((value, flag)));
        assert_eq!(v.to_bits(), 0x3F49_9326);
        assert_eq!(seen, Some((v, 0)));
        assert_eq!(sub_4702d0(0, |_, _| {}).to_bits(), 0);
        assert_eq!(sub_4702d0(127, |_, _| {}).to_bits(), 0x3F80_0000);
        assert_eq!(sub_4702d0(255, |_, _| {}).to_bits(), 0x4000_8102);
        assert_eq!(sub_470310(100, |_, _| {}).to_bits(), 0x3F49_9326);
        assert_eq!(sub_4703f0(100, |_, _| {}).to_bits(), 0x3F49_9326);
        assert_eq!(sub_470350(100, 50, false, |_, _| {}).to_bits(), 0x3F49_9326);
        let alt = (50.0f64 * k) as f32;
        assert_eq!(sub_470350(100, 50, true, |_, _| {}), alt);
        assert_ne!(alt.to_bits(), 0x3F49_9326);
        assert_eq!(sub_4703a0(100, 50, false, |_, _| {}).to_bits(), 0x3F49_9326);
        assert_eq!(sub_4703a0(100, 50, true, |_, _| {}), alt);
        assert!(sub_470350(100, 50, true, |_, _| {}).is_sign_positive());
    }

    fn pairfinal_record(flags: u32, value_812: u32, byte_953: u8) -> Vec<u8> {
        let mut record = vec![0u8; 956];
        record[888..892].copy_from_slice(&flags.to_le_bytes());
        record[812..816].copy_from_slice(&value_812.to_le_bytes());
        record[953] = byte_953;
        record
    }

    #[test]
    fn flag_getters_472a00_to_472e50_match_mask_constants() {
        // slot 0: flags 0x3802, field +812=8, byte +953=0
        let r0 = pairfinal_record(0x3802, 8, 0);
        assert_eq!(record_u8(&r0, 889), 0x38);
        assert_eq!(sub_472a00(&r0), 0);
        assert_eq!(sub_472a50(&r0), 0x800);
        assert_eq!(sub_472aa0(&r0), 0x1000);
        assert_eq!(sub_472b40(&r0), 0x2000);
        assert_eq!(sub_472b90(&r0), 0);
        assert_eq!(sub_472be0(&r0), 0);
        assert_eq!(sub_472c30(&r0), 0);
        assert_eq!(sub_472cc0(&r0), 0);
        assert_eq!(sub_472d10(&r0), 0);
        assert_eq!(sub_472d40(&r0), 0);
        assert_eq!(sub_472d70(&r0), 2);
        assert_eq!(sub_472e00(&r0), 0);
        assert_eq!(sub_472e50(&r0), 0);
        assert!(sub_472af0(&r0));

        // slot 2: flags 0xc103
        let r2 = pairfinal_record(0xc103, 1, 0);
        assert_eq!(sub_472be0(&r2), 0x100);
        assert_eq!(sub_472d70(&r2), 2);
        assert_eq!(sub_472e00(&r2), 1);
        assert_eq!(sub_472e50(&r2), 0x8000);
        assert_eq!(sub_472a50(&r2), 0);
        assert_eq!(sub_472aa0(&r2), 0);
        assert_eq!(sub_472b40(&r2), 0);
        assert_eq!(sub_472b90(&r2), 0);
        assert_eq!(sub_472c30(&r2), 0);
        assert_eq!(sub_472cc0(&r2), 0);
        assert_eq!(sub_472d10(&r2), 0);
        assert_eq!(sub_472d40(&r2), 0);
        assert!(!sub_472af0(&r2));

        // slot 7: flags 0x3aa2, field +812=5, byte +953=1
        let r7 = pairfinal_record(0x3aa2, 5, 1);
        assert_eq!(sub_472b90(&r7), 0x80);
        assert_eq!(sub_472c30(&r7), 0x200);
        assert_eq!(sub_472d70(&r7), 2);
        assert_eq!(sub_472fd0(&r7), 1);

        let all = pairfinal_record(0xFFFF, 0, 255);
        assert_eq!(sub_472a00(&all), 0x400);
        assert_eq!(sub_472a50(&all), 0x800);
        assert_eq!(sub_472aa0(&all), 0x1000);
        assert_eq!(sub_472b40(&all), 0x2000);
        assert_eq!(sub_472b90(&all), 0x80);
        assert_eq!(sub_472be0(&all), 0x100);
        assert_eq!(sub_472c30(&all), 0x200);
        assert_eq!(sub_472cc0(&all), 0x40);
        assert_eq!(sub_472d10(&all), 8);
        assert_eq!(sub_472d40(&all), 4);
        assert_eq!(sub_472d70(&all), 2);
        assert_eq!(sub_472e00(&all), 1);
        assert_eq!(sub_472e50(&all), 0x8000);
        assert!(!sub_472af0(&all));
        assert_eq!(sub_472fd0(&all), 255);
    }

    #[test]
    fn byte_getters_4730c0_return_record_fields() {
        let r0 = pairfinal_record(0x3802, 8, 0);
        assert_eq!(sub_473090(&r0), 9);
        assert_eq!(sub_4730c0(&r0), 8);
        let r2 = pairfinal_record(0xc103, 1, 0);
        assert_eq!(sub_473090(&r2), 2);
        assert_eq!(sub_4730c0(&r2), 1);
        let r7 = pairfinal_record(0x3aa2, 5, 1);
        assert_eq!(sub_473090(&r7), 6);
        assert_eq!(sub_4730c0(&r7), 5);
        assert_eq!(sub_472fd0(&r7), 1);
        assert_eq!(sub_472fd0(&r0), 0);
        let max = pairfinal_record(0, 0xFFFF_FFFF, 0);
        assert_eq!(sub_473090(&max), 0);
        assert_eq!(sub_4730c0(&max), -1);
    }

    #[test]
    fn sub_4736d0_and_473770_release_attached_buffer() {
        let mut calls = 0;
        assert_eq!(sub_4736d0(false, true, || calls += 1), -1);
        assert_eq!(calls, 0);
        assert_eq!(sub_4736d0(true, true, || calls += 1), 0);
        assert_eq!(calls, 1);
        assert_eq!(sub_4736d0(true, false, || calls += 1), 0);
        assert_eq!(calls, 1);
        assert_eq!(sub_473770(false, || calls += 1), 0);
        assert_eq!(sub_473770(true, || calls += 1), 0);
        assert_eq!(calls, 2);
    }

    #[test]
    fn sub_473920_calls_472920_for_upper_triangle_pairs() {
        let mut visits = Vec::new();
        let result = sub_473920(3, |i| visits.push(i));
        assert_eq!(result, 3);
        assert_eq!(visits, vec![0, 1, 2, 1, 2, 2]);
        let mut visits = Vec::new();
        assert_eq!(sub_473920(0, |i| visits.push(i)), 0);
        assert!(visits.is_empty());
        let mut visits = Vec::new();
        assert_eq!(sub_473920(1, |i| visits.push(i)), 1);
        assert_eq!(visits, vec![0]);
    }
}
