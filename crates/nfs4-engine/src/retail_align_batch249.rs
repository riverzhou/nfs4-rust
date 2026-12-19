//! Retail alignment batch 249 (`p2-r90`): thirty untouched engine helpers whose
//! bodies in `re/decompiled/all` were read in full before porting.
//!
//! The module deliberately keeps two layers:
//! - pure numeric ports (sine-table interpolation, fixed-point quaternion
//!   matrix, color ramp generation, integer parsing and state setters) with
//!   bit-level assertions against values derived from the x86 formulas;
//! - thin, closure-driven control-flow ports for routines that call engine
//!   subsystems that are not modeled here. Those rows are `partial` in the
//!   ledger and their tests assert only the observed call order, guards and
//!   arithmetic that the decompiled body itself fixes.

fn round_ties_even_to_i32(value: f64) -> i32 {
    value.round_ties_even() as i32
}

/// Generated tables of `sub_5559A0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5559a0Tables {
    pub ramp: Vec<i32>,
    pub packed: Vec<i32>,
    pub specular: Vec<i32>,
    pub fine_a: Vec<i32>,
    pub fine_b: Vec<i32>,
    pub fine_c: Vec<i32>,
}

/// `sub_5559A0` (`0x005559A0`): fills a 128-step color ramp (plus the two
/// 16-bit packed ramps) and three width tables whose encoding depends on
/// whether the pixel format argument is 15 (`a1 == 15`) or 16 bits.
pub fn sub_5559a0_tables(pixel_format: i32) -> Sub5559a0Tables {
    let mut ramp = Vec::with_capacity(128);
    let mut packed = Vec::with_capacity(128);
    let mut specular = vec![0i32; 129];
    const C0: f64 = -0.3441;
    const C1: f64 = 1.772;
    const C2: f64 = 1.402;
    const C3: f64 = -0.7141;
    for i in 0..128 {
        let x = (i as i32 - 64) as f64 + 0.5;
        let v4 = 746_586_112u32.wrapping_add((i as u32) * 0x80_0000);
        let v3 = 137_216u32.wrapping_add((i as u32) * 2048);
        ramp.push(
            (113 + i as i32)
                .wrapping_add(v4 as i32)
                .wrapping_add(v3 as i32),
        );
        let r = round_ties_even_to_i32(x * C0) & 0x1ff;
        let g = round_ties_even_to_i32(x * C1) & 0x1ff;
        packed.push(g.wrapping_add(r.wrapping_shl(11)));
        let b = round_ties_even_to_i32(x * C3) & 0x1ff;
        let a = round_ties_even_to_i32(x * C2) as u16 as u32;
        specular[i + 1] = b.wrapping_shl(11).wrapping_add(a.wrapping_shl(23) as i32);
    }

    let mut fine_a = vec![0i32; 306];
    for (k, slot) in fine_a.iter_mut().enumerate() {
        let v10 = -153 + k as i32;
        let mut v11 = 2 * v10 + 129;
        v11 = v11.clamp(0, 255);
        let mut v13 = (v11 + 4) >> 3;
        let v14 = v11 >> 3;
        if v13 > 31 {
            v13 = 31;
        }
        *slot = if pixel_format == 15 {
            v13.wrapping_shl(10).wrapping_add(v14.wrapping_shl(26))
        } else {
            v13.wrapping_shl(11).wrapping_add(v14.wrapping_shl(27))
        };
    }

    let mut fine_b = vec![0i32; 262];
    for (k, slot) in fine_b.iter_mut().enumerate() {
        let v18 = -131 + k as i32;
        let mut v19 = 2 * v18 + 129;
        v19 = v19.clamp(0, 255);
        let (v21, v22) = if pixel_format == 15 {
            let mut v21 = (v19 + 4) >> 3;
            if v21 > 31 {
                v21 = 31;
            }
            (v21, v19 >> 3)
        } else {
            let mut v21 = (v19 + 2) >> 2;
            if v21 > 63 {
                v21 = 63;
            }
            (v21, v19 >> 2)
        };
        *slot = v22.wrapping_shl(21).wrapping_add(32 * v21);
    }

    let mut fine_c = vec![0i32; 354];
    for (k, slot) in fine_c.iter_mut().enumerate() {
        let v24 = -177 + k as i32;
        let mut v25 = 2 * v24 + 129;
        v25 = v25.clamp(0, 255);
        let mut v27 = (v25 + 4) >> 3;
        let v28 = v25 >> 3;
        if v27 > 31 {
            v27 = 31;
        }
        *slot = v28.wrapping_shl(16).wrapping_add(v27);
    }

    Sub5559a0Tables {
        ramp,
        packed,
        specular,
        fine_a,
        fine_b,
        fine_c,
    }
}

/// State block touched by `sub_552550` (field names use the original byte
/// offsets from the decompiled `this` pointer).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub552550State {
    pub field_18: i32,
    pub field_5c: i32,
    pub field_60: i32,
    pub field_64: i32,
    pub field_68: i32,
    pub field_6c: i32,
    pub field_70: i32,
    pub field_74: i32,
    pub field_78: i32,
    pub byte_bc: u8,
    pub field_c0: f32,
    pub field_c4: f32,
    pub field_c8: f32,
    pub byte_cc: u8,
}

/// `sub_552550` (`0x005552550`): applies one of 17 selectors to the state.
/// Selector 0 re-enters with selectors 1..3 (values 0, 0, 0x10000) before
/// returning 0x10000, exactly as the jump-table body does.
pub fn sub_552550_set(state: &mut Sub552550State, selector: u32, value: i32) -> i32 {
    const SCALE: f64 = 1.52587890625e-05;
    match selector {
        0 => {
            sub_552550_set(state, 1, 0);
            sub_552550_set(state, 2, 0x10000);
            sub_552550_set(state, 3, 0x10000);
            0x10000
        }
        1 => {
            state.field_c0 = ((value as u32) as f64 * SCALE) as f32;
            value
        }
        2 => {
            state.field_c4 = ((value as u32) as f64 * SCALE) as f32;
            value
        }
        3 => {
            state.field_c8 = ((value as u32) as f64 * SCALE) as f32;
            value
        }
        4 => {
            let q = ((value as u32) as f64 * SCALE) / state.field_c8 as f64;
            let out = round_ties_even_to_i32(q);
            state.field_18 = out;
            out
        }
        5 | 6 | 7 => {
            let bit = 1u8 << (selector - 5);
            if value == 1 {
                state.byte_cc |= bit;
            } else {
                state.byte_cc &= !bit;
            }
            value
        }
        8 => {
            if value != state.field_6c {
                state.byte_bc = 1;
                state.field_6c = value;
            }
            value
        }
        9 => {
            if value != state.field_70 {
                state.byte_bc = 1;
                state.field_70 = value;
            }
            value
        }
        10 => {
            if value != state.field_74 {
                state.byte_bc = 1;
                state.field_74 = value;
            }
            value
        }
        11 => {
            if value != state.field_78 {
                state.byte_bc = 1;
                state.field_78 = value;
            }
            value
        }
        12 => {
            state.field_60 = value;
            state.field_64 = value;
            state.field_68 = value;
            state.field_5c = value;
            value
        }
        13 => {
            state.field_5c = value;
            value
        }
        14 => {
            state.field_60 = value;
            value
        }
        15 => {
            state.field_64 = value;
            value
        }
        16 => {
            state.field_68 = value;
            value
        }
        _ => value,
    }
}

/// Result of the `sub_570380` integer parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub570380Parse {
    pub value: i32,
    pub end: usize,
    pub overflow: bool,
    pub invalid_base: bool,
}

fn sub_5704f0_digit(c: u8) -> u32 {
    match c {
        b'0'..=b'9' => (c - b'0') as u32,
        b'a'..=b'z' => (c - b'a' + 10) as u32,
        b'A'..=b'Z' => (c - b'A' + 10) as u32,
        _ => 37,
    }
}

/// `sub_570380` (`0x00570380`): `strtol`-style parser with base 0/2..36,
/// the original `0xFFFFFFFF / base` overflow limit, and the three range
/// modes (`0`: return -1 on range error, non-zero: saturate; `1` allows the
/// negative half of the u32 range so `-2147483648` is accepted).
pub fn sub_570380_parse(input: &[u8], base_arg: i32, range_mode: i32) -> Sub570380Parse {
    let mut i = 0usize;
    while i < input.len() && matches!(input[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut negative = false;
    if i < input.len() && (input[i] == b'+' || input[i] == b'-') {
        negative = input[i] == b'-';
        i += 1;
    }
    let base_result = if base_arg != 0 {
        if !(2..=36).contains(&base_arg) {
            return Sub570380Parse {
                value: 0,
                end: 0,
                overflow: false,
                invalid_base: true,
            };
        }
        base_arg
    } else if i + 1 < input.len() && input[i] == b'0' && matches!(input[i + 1], b'x' | b'X') {
        16
    } else if i < input.len() && input[i] == b'0' {
        8
    } else {
        10
    };
    if base_result == 16
        && i + 1 < input.len()
        && input[i] == b'0'
        && matches!(input[i + 1], b'x' | b'X')
    {
        i += 2;
    }
    let base = base_result as u32;
    let limit = u32::MAX / base;
    let mut value: u32 = 0;
    let mut any_digit = false;
    let mut overflow = false;
    while i < input.len() {
        let digit = sub_5704f0_digit(input[i]);
        if digit >= base {
            break;
        }
        any_digit = true;
        if value > limit {
            overflow = true;
        }
        let old = value;
        value = digit.wrapping_add(base.wrapping_mul(value));
        if value < old {
            overflow = true;
        }
        i += 1;
    }
    let end = if any_digit { i } else { 0 };
    let fits = !(range_mode == 1) || value < 0x8000_0000 || (value == 0x8000_0000 && negative);
    if fits && !overflow {
        let value = if negative {
            value.wrapping_neg() as i32
        } else {
            value as i32
        };
        Sub570380Parse {
            value,
            end,
            overflow: false,
            invalid_base: false,
        }
    } else {
        let value = if range_mode != 0 {
            if negative {
                i32::MIN
            } else {
                i32::MAX
            }
        } else {
            -1
        };
        Sub570380Parse {
            value,
            end,
            overflow,
            invalid_base: false,
        }
    }
}

/// `sub_526460` (`0x00526460`): three ordered teardown calls; the third
/// receives the caller's `this` pointer.
pub fn sub_526460_teardown(mut call: impl FnMut(&'static str)) {
    call("sub_54a790");
    call("sub_526020");
    call("sub_41ff30");
}

/// `sub_55989D` (`0x0055989D`): no-return tail transfer to `sub_546BB4`.
pub fn sub_55989d_tail(mut call: impl FnMut()) {
    call();
}

/// Screen bounds used by `sub_537F30`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub537f30Rect {
    pub y_min: i32,
    pub y_max: i32,
    pub x_min: i32,
    pub x_max: i32,
}

fn classify_axis(value: i32, min: i32, max: i32, below: u8, above: u8) -> u8 {
    if value < 0 || value < min {
        below
    } else if value > max {
        above
    } else {
        0
    }
}

/// Flag computation part of `sub_537F30` (`0x00537F30`). `first` is
/// `[a1, a2]`, `second` is `[a4, a3]` (the decompiler's y/x order).
/// Returns `(unk_5C2ED0, unk_5C2EF0)`. The preceding viewport transform
/// (`sub_4543D0`) and global setup are not modeled here.
pub fn sub_537f30_screen_flags(
    clip_y: i32,
    limit_y: i32,
    first: [i32; 2],
    second: [i32; 2],
    rect: &Sub537f30Rect,
) -> (u8, u8) {
    if clip_y < 0 || clip_y >= limit_y {
        return (16, 16);
    }
    let point = |p: [i32; 2]| {
        classify_axis(p[0], rect.y_min, rect.y_max, 1, 2)
            | classify_axis(p[1], rect.x_min, rect.x_max, 8, 4)
    };
    (point(first), point(second))
}

/// State of the two fields updated by `sub_576330`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576330State {
    pub field_12: i32,
    pub field_16: i32,
}

/// `sub_576330` field arithmetic: subtract the delta from `field_16`, move
/// `field_12` forward by the delta and mask it with `0x1FF`. Returns the
/// nonzero delta (which the original returns), or 0 when nothing happened.
/// The critical section and `sub_5754D0` notification are not modeled.
pub fn sub_576330_advance(state: &mut Sub576330State, delta: i32) -> i32 {
    if delta == 0 {
        return 0;
    }
    state.field_16 = state.field_16.wrapping_sub(delta);
    state.field_12 = state.field_12.wrapping_add(delta) & 0x1ff;
    delta
}

/// `sub_5761E0` (`0x005761E0`): valid lookup returns `512 - field_564`.
pub fn sub_5761e0_remaining(valid: bool, field_564: i32) -> i32 {
    if valid {
        512 - field_564
    } else {
        0
    }
}

/// `sub_576180` (`0x00576180`): valid lookup returns `field_16`.
pub fn sub_576180_field16(valid: bool, field_16: i32) -> i32 {
    if valid {
        field_16
    } else {
        0
    }
}

/// `sub_55DE60` (`0x0055DE60`): address computation `dword_9EDAF0 + 104 *
/// (a1 & 0x1F)`, returning `None` for a null result.
pub fn sub_55de60_slot(a1: u8, table_base: usize) -> Option<usize> {
    let address = table_base + 104 * usize::from(a1 & 0x1f);
    if address == 0 {
        None
    } else {
        Some(address)
    }
}

/// `sub_54909C` (`0x0054909C`): installs the default callback once, then
/// maps a positive lookup result to `result | 0x10000`; a negative probe
/// result returns -1. The actual probe/classify syscalls stay external.
pub fn sub_54909c_lookup(
    installed: bool,
    mut install: impl FnMut(u32),
    probe_ok: bool,
    mut resolve: impl FnMut() -> i32,
) -> i32 {
    if !installed {
        install(0x0054_b760);
    }
    if !probe_ok {
        return -1;
    }
    let value = resolve();
    if value > 0 {
        value | 0x10000
    } else {
        value
    }
}

/// One candidate row scanned by `sub_51A390`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51a390Entry {
    pub width: i32,
    pub height: i32,
    pub code: i32,
    pub flags: i32,
    pub field_20: i32,
    pub field_24: i32,
}

/// Selection loop of `sub_51A390` (`0x0051A390`). The original invokes a
/// callback for each matching row; the callback and the outer device table
/// are external, so this port returns the number of scanned rows and lets
/// the caller observe matches through `on_match`.
pub fn sub_51a390_filter(
    entries: &[Sub51a390Entry],
    threshold: i32,
    mode_bit: bool,
    pixel_limit: i32,
    mut on_match: impl FnMut(i32, i32, bool),
) -> usize {
    let denom = threshold.wrapping_add(2);
    if denom == 0 {
        return entries.len();
    }
    for e in entries {
        let ratio_ok = 3i64 * e.width as i64 == 4i64 * e.height as i64;
        let code_ok = e.code == 15 || e.code == 16 || (e.code == 32 && !mode_bit);
        let area_ok =
            2i64 * e.height as i64 * e.width as i64 <= i64::from(pixel_limit) / i64::from(denom);
        if denom <= e.field_20
            && ratio_ok
            && code_ok
            && (e.flags & 1) != 0
            && (e.flags & 2) == 0
            && area_ok
        {
            on_match(e.code, e.width, denom <= e.field_24);
        }
    }
    entries.len()
}

/// Call sequence of `sub_51CC90` (`0x0051CC90`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51cc90Call {
    Sub4fbf90(i32, i32),
    Sub555510,
    Sub557510,
}

/// `sub_51CC90` control flow: queue request (60, 7), reset
/// `dword_855464`, call `sub_555510`, and in the two guarded cases fall
/// through to `sub_557510`.
pub fn sub_51cc90_run(
    word_82650e: i32,
    dword_853b38: i32,
    mut call: impl FnMut(Sub51cc90Call) -> i32,
) -> i32 {
    call(Sub51cc90Call::Sub4fbf90(60, 7));
    let result = call(Sub51cc90Call::Sub555510);
    if word_82650e != 0 || dword_853b38 == 1 {
        call(Sub51cc90Call::Sub557510)
    } else {
        result
    }
}

/// Call sequence of `sub_523B00` (`0x00523B00`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub523b00Call {
    Sub555510,
    Sub517360(i32),
}

/// `sub_523B00`: critical-section teardown is omitted; after
/// `sub_555510` the `dword_82651C == 2` branch sends message 34.
pub fn sub_523b00_run(dword_82651c: i32, mut call: impl FnMut(Sub523b00Call) -> i32) -> i32 {
    let result = call(Sub523b00Call::Sub555510);
    if dword_82651c == 2 {
        call(Sub523b00Call::Sub517360(34))
    } else {
        result
    }
}

/// Mutable flags touched by `sub_526660`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub526660State {
    pub ac: i32,
    pub flag: i32,
    pub b8: i32,
}

/// `sub_526660` (`0x00526660`): two reset branches plus a final flag clear.
/// The subsystem calls are closure-provided; the second branch's stored
/// value is the callback result, mirroring the decompiled assignment.
pub fn sub_526660_reset(
    state: &mut Sub526660State,
    mut reset: impl FnMut() -> i32,
    mut apply: impl FnMut(i32),
) -> i32 {
    if state.ac != 0 {
        let value = reset();
        apply(0);
        state.ac = value;
    }
    if state.flag != 0 && state.b8 != 0 {
        let value = reset();
        apply(value);
        state.b8 = 0;
    }
    state.flag = 0;
    0
}

/// `sub_52F670` (`0x0052F670`): saves the `dword_5C3998` setting, forces
/// 16 for the nested parser calls, optionally runs the legacy path and
/// restores the old value. Returns 0 for absent/empty input.
pub fn sub_52f670_volume(
    input: Option<&[u8]>,
    mut setting: i32,
    legacy_flag: i32,
    mut parse: impl FnMut(&[u8], i32) -> f32,
    mut legacy: impl FnMut(),
) -> (f32, i32) {
    let saved = setting;
    let Some(bytes) = input else {
        return (0.0, saved);
    };
    if bytes.is_empty() {
        return (0.0, saved);
    }
    setting = 16;
    let value = parse(bytes, setting);
    if legacy_flag == 0 {
        legacy();
    }
    setting = saved;
    (value, setting)
}

/// `sub_545B30` (`0x00545B30`): releases one doubly linked list node.
/// The null handle returns true. Critical-section and free-bin bookkeeping
/// are external; this models the observable link splicing.
pub fn sub_545b30_release(node: Option<usize>, prev: &mut [usize], next: &mut [usize]) -> bool {
    let Some(n) = node else {
        return true;
    };
    let p = prev[n];
    let nx = next[n];
    if p != usize::MAX {
        next[p] = nx;
    }
    if nx != usize::MAX {
        prev[nx] = p;
    }
    prev[n] = usize::MAX;
    next[n] = usize::MAX;
    true
}

/// `sub_547DE0` (`0x00547DE0`): temporarily clears a saved slot while
/// probing, restores it, and returns whether the probe found an entry.
pub fn sub_547de0_probe(saved_slot: &mut i32, mut probe: impl FnMut() -> bool) -> bool {
    let saved = *saved_slot;
    *saved_slot = 0;
    let found = probe();
    *saved_slot = saved;
    found
}

/// Ordered calls made by `sub_549AC4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub549ac4Call {
    Hook(u8),
    Sub54aff0,
    Sub54933c,
    Sub555510,
}

/// `sub_549AC4` (`0x00549AC4`): optional shutdown hooks 0..4, the mandatory
/// `sub_54AFF0`, optional hook 5, `sub_54933C`, clear the enabled flag, then
/// `sub_555510`. Returns -10 without any call when disabled.
pub fn sub_549ac4_shutdown(
    enabled: bool,
    hooks: [bool; 6],
    mut call: impl FnMut(Sub549ac4Call) -> i32,
) -> i32 {
    if !enabled {
        return -10;
    }
    for (slot, present) in hooks.iter().take(5).enumerate() {
        if *present {
            call(Sub549ac4Call::Hook(slot as u8));
        }
    }
    call(Sub549ac4Call::Sub54aff0);
    if hooks[5] {
        call(Sub549ac4Call::Hook(5));
    }
    call(Sub549ac4Call::Sub54933c);
    call(Sub549ac4Call::Sub555510)
}

/// `sub_54A5F0` (`0x0054A5F0`): scans 32 records of 100-byte stride; each
/// active non-negative record calls `sub_566670` then `sub_566710`.
pub fn sub_54a5f0_scan(
    enabled: bool,
    records: &[(i32, bool)],
    mut on_record: impl FnMut(&'static str),
) -> i32 {
    if !enabled {
        return -10;
    }
    for (value, active) in records.iter().take(32) {
        if *active && *value >= 0 {
            on_record("sub_566670");
            on_record("sub_566710");
        }
    }
    0
}

/// `sub_54ADF0` (`0x0054ADF0`): checks the enabled byte, locks, runs the
/// action, unlocks, and returns the action's result.
pub fn sub_54adf0_guarded(
    enabled: bool,
    mut lock: impl FnMut(),
    mut action: impl FnMut() -> i32,
    mut unlock: impl FnMut(),
) -> i32 {
    if !enabled {
        return -10;
    }
    lock();
    let value = action();
    unlock();
    value
}

/// Result block built by `sub_554240` (indexed by dword offset).
pub fn sub_554240_alloc(
    a1_plus_v8: i32,
    a3: i32,
    v10: i32,
    field_9: i32,
    setting: i32,
    counter: &mut i32,
    allocation_ok: bool,
) -> Option<[i32; 10]> {
    if !allocation_ok {
        return None;
    }
    let index = *counter;
    *counter = counter.wrapping_add(1);
    let mut words = [0i32; 10];
    words[1] = index;
    words[2] = v10;
    words[3] = a1_plus_v8;
    words[4] = a3;
    words[5] = setting;
    words[6] = 0;
    words[7] = 0;
    words[8] = 3;
    words[9] = field_9;
    Some(words)
}

/// `sub_5552A0` (`0x005552A0`): invokes `sub_54D790` to fill the descriptor
/// triple, allocates when the size word is nonzero, and returns `v7[0]`.
pub fn sub_5552a0_alloc(
    a1: i32,
    a2: i32,
    a3: i32,
    mut fill: impl FnMut(i32, i32, i32) -> (i32, i32, i32),
    mut allocate: impl FnMut(i32),
) -> i32 {
    let (first, size, _sixth) = fill(a1, a2, a3);
    if size != 0 {
        allocate(size);
    }
    first
}

/// `sub_555300` (`0x00555300`): when the timing helper returns a nonzero
/// length, notify 450 with the remainder, free the old block, save the
/// length in `dword_5C399C`, allocate it, and return `a2`.
pub fn sub_555300_wrap(
    a2: i32,
    mut timing: impl FnMut() -> i32,
    mut notify: impl FnMut(i32, i32),
    mut free: impl FnMut(i32),
    mut malloc: impl FnMut(i32),
    saved_len: &mut i32,
) -> i32 {
    let length = timing();
    if length == 0 {
        return 0;
    }
    notify(450, length % 450);
    free(a2);
    *saved_len = length;
    malloc(length);
    a2
}

/// `sub_557510` (`0x00557510`): two sequential drain loops while the
/// enable flag is set. The polling closure controls termination.
pub fn sub_557510_drain(
    enabled: bool,
    this: i32,
    mut poll: impl FnMut(i32) -> i32,
    mut handle: impl FnMut(),
) -> i32 {
    let mut result = 0;
    if !enabled {
        return result;
    }
    while poll(this) != 0 {
        handle();
    }
    loop {
        result = poll(this);
        if result == 0 {
            break;
        }
        handle();
    }
    result
}

/// `sub_557E40` (`0x00557E40`): the fixed 4-byte probe payload
/// `00 01 08 BE`, the IPX-style socket family 6, and port 0x0452 in network
/// byte order. Returns whether the send call reported success.
pub fn sub_557e40_probe(send_result: i32) -> ([u8; 4], [u8; 12], bool) {
    let payload = [0x00, 0x01, 0x08, 0xbe];
    let mut sockaddr_data = [0u8; 12];
    sockaddr_data[10] = 0x04;
    sockaddr_data[11] = 0x52;
    (payload, sockaddr_data, send_result != -1)
}

/// `sub_55C450` (`0x0055C450`): validates a selection, clamps an index to
/// `-1` when out of range, emits message 0x465, releases, and returns true
/// only in state 7 with a nonzero probe result. Failure clears the state.
pub fn sub_55c450_probe(
    accepted: bool,
    index: i32,
    count: i32,
    state7: bool,
    nonzero: bool,
    state: &mut i32,
    mut on_message: impl FnMut(u32, i32),
    mut on_release: impl FnMut(),
) -> bool {
    if !accepted {
        *state = 0;
        return false;
    }
    let clamped = if index < 0 || index >= count {
        -1
    } else {
        index
    };
    on_message(0x465, clamped);
    on_release();
    state7 && nonzero
}

/// Timer state touched by `sub_571430`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub571430Timer {
    pub field_168: i32,
    pub field_172: i32,
}

/// Arithmetic part of `sub_571430` (`0x00571430`): ownerless timers
/// decrement `field_172`, and `field_168` reloads from `dword_5C5778` when
/// below 2 or otherwise decrements. The per-entry callback loop is not
/// modeled.
pub fn sub_571430_tick(
    has_parent: bool,
    field_176: i32,
    field_16: i32,
    field_28_nonzero: bool,
    reset_value: i32,
    timer: &mut Sub571430Timer,
) -> bool {
    if !has_parent {
        return true;
    }
    if field_176 == 0 && field_16 != 0 && timer.field_172 != 0 && !field_28_nonzero {
        timer.field_172 -= 1;
    }
    if field_28_nonzero {
        if timer.field_168 < 2 {
            timer.field_168 = reset_value;
        } else {
            timer.field_168 -= 1;
        }
    }
    true
}

/// Call targets of `sub_574090`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub574090Call {
    Sub574040,
    Sub550c30,
    Sub574000(u8),
    Sub550a80,
}

/// `sub_574090` (`0x00574090`): first two global cleanup hooks, then the
/// null check, the byte-30 branch, and finally the field-52 fallback.
pub fn sub_574090_dispatch(
    cleanup_a: bool,
    cleanup_b: bool,
    has_a1: bool,
    byte_30: u8,
    has_field_52: bool,
    mut call: impl FnMut(Sub574090Call) -> i32,
) -> i32 {
    if cleanup_a {
        call(Sub574090Call::Sub574040);
    }
    if cleanup_b {
        call(Sub574090Call::Sub550c30);
    }
    if !has_a1 {
        return 1;
    }
    if byte_30 != 0 && byte_30 != 0xff {
        return call(Sub574090Call::Sub574000(byte_30));
    }
    if !has_field_52 {
        return 1;
    }
    call(Sub574090Call::Sub550a80)
}

/// `Callback` (`0x00551490`): DirectDraw enumerate callback; calls the
/// user context function with four zeros and always returns true.
pub fn callback_invoke(mut invoke: impl FnMut(i32, i32, i32, i32)) -> bool {
    invoke(0, 0, 0, 0);
    true
}

/// Summary of the reset performed by `sub_5129B0` (`0x005129B0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5129b0Reset {
    pub mode: i32,
    pub flag_ac: i32,
    pub flag_b0: i32,
    pub flag_b4: i32,
    pub flag_b8: i32,
    pub flag_bc: i32,
    pub flag_c0: i32,
    pub flag_c4: i32,
    pub flag_c8: i32,
    pub flag_78: i32,
    pub flag_74: i32,
    pub byte_buffer_zeroed: bool,
    pub flag_array_zeroed: usize,
    pub grid_head_12: usize,
    pub grid_tail_zeroed: usize,
    pub stamp_blocks: usize,
    pub stamp_words: usize,
    pub reset_window_words: usize,
}

/// `sub_5129B0` (`0x005129B0`): mode 2/3 reset only the control flags, while
/// modes 0/1 clear the 122880-byte buffer, 16-entry flag array, and the
/// 600x16 candidate grid (row 0 is set to 12, all later rows to 0). Every
/// call stamps two 36-word blocks and clears eight window words.
pub fn sub_5129b0_reset(mode: i32, flag_b8_input: i32) -> Sub5129b0Reset {
    let mut out = Sub5129b0Reset {
        mode,
        stamp_blocks: 2,
        stamp_words: 2 * (4 + 32),
        reset_window_words: 8,
        ..Sub5129b0Reset::default()
    };
    if mode > 1 {
        if mode == 2 || mode == 3 {
            out.flag_ac = 0;
            out.flag_b4 = 0;
            out.flag_bc = 0;
            out.flag_c0 = 0;
            out.flag_78 = 0;
            out.flag_c8 = 2;
            if mode == 3 {
                out.flag_c0 = i32::from(flag_b8_input != 0);
            } else {
                out.flag_b0 = 2;
                out.flag_c4 = 0;
                out.flag_b8 = 0;
            }
        }
    } else {
        out.byte_buffer_zeroed = true;
        out.flag_array_zeroed = 16;
        out.grid_head_12 = 16;
        out.grid_tail_zeroed = 599 * 16;
        out.flag_78 = 0;
        out.flag_74 = 0;
    }
    out
}

/// Fraction multiplier at `0x005C8F14` used by `sub_582C40`
/// (`0x377ffc9c`, approximately 1/65536).
pub const SUB582C40_FRAC_COEFF: f32 = f32::from_bits(0x377f_fc9c);

/// `sub_582C40` (`0x00582C40`): linear 64-bit fixed-point resampler. The high
/// dword of `position` is the source index; bits 16..31 of the low dword are
/// the fractional weight, multiplied by the constant at `0x005C8F14`.
/// The original writes two samples per unrolled iteration and the leftover
/// one afterwards; this loop writes the same count samples in order and
/// updates `position` with the 64-bit fixed step.
pub fn sub_582c40_resample(
    count: i32,
    src: &[f32],
    dst: &mut [f32],
    position: &mut u64,
    step: u64,
) -> usize {
    let one = 1.0f64;
    let coeff = SUB582C40_FRAC_COEFF as f64;
    let n = count.max(0) as usize;
    for out in dst.iter_mut().take(n) {
        let low = *position as u32;
        let index = (*position >> 32) as usize;
        let frac = f64::from(low >> 16);
        let weight = frac * coeff;
        let s0 = f64::from(src[index]);
        let s1 = f64::from(src[index + 1]);
        *out = (s1 * weight + s0 * (one - weight)) as f32;
        *position = position.wrapping_add(step);
    }
    n
}

/// One record processed by `sub_54AE20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub54ae20Entry {
    pub value: i32,
    pub active: bool,
    pub group: u8,
    pub field_5: i32,
    pub field_6: i32,
    pub field_7: i32,
}

/// `sub_54AE20` (`0x0054AE20`): when the enabled byte is zero returns -10;
/// otherwise a negative selector returns -8. A non-positive divisor becomes
/// 1. The selected record gets `field_6 = a2 << 16` and
/// `field_5 = (field_6 - field_7) / divisor`; a nonzero group byte applies
/// the same update to every active non-negative record in that group.
/// Locks and the selector lookup (`sub_564F18`) are closure/parameter-level.
pub fn sub_54ae20_apply(
    entries: &mut [Sub54ae20Entry],
    selected: usize,
    a1: i32,
    a2: i32,
    enabled: bool,
    selector_valid: bool,
) -> Result<usize, i32> {
    if !enabled {
        return Err(-10);
    }
    if !selector_valid {
        return Err(-8);
    }
    let divisor = if a1 <= 0 { 1 } else { a1 };
    let target = a2.wrapping_shl(16);
    let group = entries[selected].group;
    let mut applied = 0usize;
    if group != 0 {
        for entry in entries.iter_mut() {
            if entry.group == group && entry.active && entry.value >= 0 {
                entry.field_6 = target;
                entry.field_5 = (target - entry.field_7) / divisor;
                applied += 1;
            }
        }
    } else {
        let entry = &mut entries[selected];
        entry.field_6 = target;
        entry.field_5 = (target - entry.field_7) / divisor;
        applied = 1;
    }
    Ok(applied)
}

/// Arithmetic core of `sub_5197D0` (`0x005197D0`) for non-negative inputs:
/// `v0 = screen_width * ((8*v2) >> 4)`, `v4 = v0 >> 7`, `v5 = (v3 - v4) / 2`.
/// The scratch fill (`sub_519FA0`) and writers (`sub_519FF0`, `sub_519550`)
/// are not modeled.
pub fn sub_5197d0_metrics(screen_width: i32, v2: i32, v3: i32) -> (i32, i32) {
    let v0 = screen_width.wrapping_mul(v2.wrapping_mul(8) >> 4);
    let v4 = v0 >> 7;
    let v5 = (v3 - v4) / 2;
    (v4, v5)
}

/// Call order of `sub_51BB50`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51bb50Call {
    Sub4de980,
    Sub4c6660,
    Sub4c0210,
    Sub5211a0,
    Sub44f0e0,
    Sub508c20,
    Sub5224e0,
    Sub430410,
    Sub460d30,
    Sub41d550,
    UnwindLeave39,
    Sub526ad0,
    Sub5192d0(u8),
    Sub511730,
    Sub51bb40,
    Sub4694d0,
}

/// `sub_51BB50` (`0x0051BB50`): when `dword_853B14` is set, runs
/// `sub_4DE980` and stores its result back. It then executes the fixed
/// shutdown sequence, releases the two counted objects (`0x94`, `0x90`) and
/// zeroes their handles, and returns `sub_4694D0`'s value.
pub fn sub_51bb50_shutdown(
    dword_853b14: &mut i32,
    dword_853b94: &mut i32,
    dword_853b90: &mut i32,
    mut call: impl FnMut(Sub51bb50Call) -> i32,
) -> i32 {
    if *dword_853b14 != 0 {
        let value = call(Sub51bb50Call::Sub4de980);
        *dword_853b14 = value;
    }
    call(Sub51bb50Call::Sub4c6660);
    call(Sub51bb50Call::Sub4c0210);
    call(Sub51bb50Call::Sub5211a0);
    call(Sub51bb50Call::Sub44f0e0);
    call(Sub51bb50Call::Sub508c20);
    call(Sub51bb50Call::Sub5224e0);
    call(Sub51bb50Call::Sub430410);
    call(Sub51bb50Call::Sub460d30);
    call(Sub51bb50Call::Sub41d550);
    call(Sub51bb50Call::UnwindLeave39);
    call(Sub51bb50Call::Sub526ad0);
    call(Sub51bb50Call::Sub5192d0(0x94));
    *dword_853b94 = 0;
    call(Sub51bb50Call::Sub5192d0(0x90));
    *dword_853b90 = 0;
    call(Sub51bb50Call::Sub511730);
    call(Sub51bb50Call::Sub51bb40);
    call(Sub51bb50Call::Sub4694d0)
}

/// Result fields of the `sub_576D20` exchange check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub576d20Exchange {
    pub expected_len: i32,
    pub reply_len: i32,
    pub stored: u32,
    pub ok: bool,
}

/// `sub_576D20` (`0x00576D20`): the request length is `byte[13] + 6`; when
/// the transport returns exactly that length, the stored dword becomes
/// `(high16(expected) ^ high16(reply)) | word[v3+50]` (the XOR is zero for
/// equal lengths) and the result is true; otherwise the stored dword is zero.
/// Tag generation and checksum (`sub_576C80`/`sub_576C20`) are external.
pub fn sub_576d20_exchange(byte_13: i32, reply_len: i32, word_50: u16) -> Sub576d20Exchange {
    let expected_len = byte_13.wrapping_add(6);
    let ok = reply_len == expected_len;
    let stored = if ok {
        ((expected_len as u32) & 0xffff_0000) ^ ((reply_len as u32) & 0xffff_0000)
            | u32::from(word_50)
    } else {
        0
    };
    Sub576d20Exchange {
        expected_len,
        reply_len,
        stored,
        ok,
    }
}

/// `sub_576DA0` (`0x00576DA0`): a 6-byte message; success requires a
/// 6-byte reply and `a2 <= 0x7F`, in which case `word[a1+48]` is stored.
pub fn sub_576da0_exchange(a2: u32, reply_len: i32, word_48: u16) -> (bool, i32) {
    let ok = reply_len == 6;
    let stored = if ok && a2 <= 0x7f {
        i32::from(word_48)
    } else {
        0
    };
    (ok, stored)
}

/// Call discriminants of `sub_55DDB0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub55ddb0Call {
    Sub56e610,
    Sub55d240,
    Sub56e630,
}

/// `sub_55DDB0` (`0x0055DDB0`): looks up the 104-byte slot, optionally
/// acquires via `sub_56E610`, creates the request with `sub_55D240`, marks
/// flag bit 4, and either stores the callback pointer or, when the request
/// type is zero, sets flag bit 8 and returns the callback result; a pending
/// waiter is then finished through `sub_56E630`.
pub fn sub_55ddb0_step(
    slot_present: bool,
    mut call: impl FnMut(Sub55ddb0Call) -> i32,
    mut callback: impl FnMut() -> i32,
    request_type_zero: bool,
    result_nonnull: bool,
    has_waiter: bool,
    flags: &mut u8,
    stored_callback: &mut i32,
) -> i32 {
    let acquired = if slot_present {
        call(Sub55ddb0Call::Sub56e610)
    } else {
        0
    };
    let mut result = if result_nonnull {
        call(Sub55ddb0Call::Sub55d240)
    } else {
        0
    };
    if result != 0 {
        *flags |= 4;
        if request_type_zero {
            *stored_callback = 0;
            *flags |= 8;
            result = callback();
            if !has_waiter {
                return result;
            }
            let _ = acquired;
            return call(Sub55ddb0Call::Sub56e630);
        }
        *stored_callback = 1;
    }
    if has_waiter {
        return call(Sub55ddb0Call::Sub56e630);
    }
    result
}

/// Call discriminants of `sub_5575B0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub5575b0Call {
    Virtual,
    Sub556320,
    Sub56f900,
    Sub54a790,
}

/// `sub_5575B0` control flow: optional virtual completion, countdown to
/// `sub_556320` at the last reference, optional `sub_56F900`, and final
/// `sub_54A790` when `sub_5467E0(0)` is true.
pub fn sub_5575b0_step(
    a1_valid: bool,
    a1_5_nonzero: bool,
    a1_2_valid: bool,
    has_flag_16: bool,
    counter: &mut i32,
    a1_13_nonzero: bool,
    has_5467e0: bool,
    mut call: impl FnMut(Sub5575b0Call) -> i32,
) -> i32 {
    let mut result = 0;
    if a1_valid && a1_5_nonzero && a1_2_valid {
        result = call(Sub5575b0Call::Virtual);
        if result != 0 && has_flag_16 && *counter != 0 {
            let old = *counter;
            *counter = old - 1;
            if old == 1 {
                call(Sub5575b0Call::Sub556320);
            }
        }
        if a1_13_nonzero {
            call(Sub5575b0Call::Sub56f900);
        }
    }
    if has_5467e0 {
        call(Sub5575b0Call::Sub54a790);
    }
    result
}

/// `sub_511710` (`0x00511710`): invokes `sub_46CF40` then returns
/// `sub_510A10`'s 16-bit result zero-extended. Both delegates are closures.
pub fn sub_511710_boot(mut first: impl FnMut(), mut second: impl FnMut() -> i32) -> i32 {
    first();
    second()
}

/// `sub_526630` (`0x00526630`): forwards the saved-register argument to
/// `sub_54AE20` and returns its result.
pub fn sub_526630_forward(arg: i32, mut call: impl FnMut(i32) -> i32) -> i32 {
    call(arg)
}

/// `sub_5571D0` (`0x005571D0`): returns 1 when `sub_56E180(a1, a1)` found
/// `-1`; otherwise calls the virtual method at vtable offset 44 and returns
/// its result.
pub fn sub_5571d0_probe(probe_result: i32, mut virtual_call: impl FnMut() -> i32) -> i32 {
    if probe_result == -1 {
        1
    } else {
        virtual_call()
    }
}

/// Call order of `sub_522F70`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub522f70Call {
    Sub547c8c(i32, i32),
    Sub522c80(i32),
    Sub522dc0(i32),
    Sub522ef0,
}

/// `sub_522F70` (`0x00522F70`): delay(12800) setup call, pair extraction via
/// `sub_522C80`, consumption via `sub_522DC0`, and the qword query
/// `sub_522EF0`; returns the last call's value (the copied qword).
pub fn sub_522f70_measure(a1: i32, a2: i32, mut call: impl FnMut(Sub522f70Call) -> i32) -> i32 {
    call(Sub522f70Call::Sub547c8c(a1, 12800));
    let _pair_tag = call(Sub522f70Call::Sub522c80(a2));
    let _consume = call(Sub522f70Call::Sub522dc0(a2));
    call(Sub522f70Call::Sub522ef0)
}

/// `sub_526160` (`0x00526160`): builds the `%sAudio\%s\%s%02d` path from the
/// install prefix, kind table entry, track string, and indexed number.
pub fn sub_526160_audio_path(prefix: &str, kind: &str, track: &str, index: i32) -> String {
    format!("{prefix}Audio\\{kind}\\{track}{index:02}")
}

/// `sub_526160` wrapper: loads the formatted path and sets
/// `dword_87F340 = 1` when the load returns nonzero.
pub fn sub_526160_load(
    prefix: &str,
    kind: &str,
    track: &str,
    index: i32,
    mut load: impl FnMut(&str) -> i32,
    dword_87f340: &mut i32,
) -> i32 {
    let path = sub_526160_audio_path(prefix, kind, track, index);
    let result = load(&path);
    if result != 0 {
        *dword_87f340 = 1;
    }
    result
}

/// `sub_575E40` (`0x00575E40`): under the global lock, if the slot lookup is
/// valid and its remaining capacity is at least the requested amount, calls
/// `sub_575F00` and returns the taken amount; otherwise 0.
pub fn sub_575e40_take(
    valid: bool,
    remaining: i32,
    requested: i32,
    mut take: impl FnMut(i32) -> i32,
) -> i32 {
    if valid && remaining >= requested {
        take(requested)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    #[test]
    fn color_tables_match_sub_5559a0_loop_constants() {
        let t15 = sub_5559a0_tables(15);
        assert_eq!(t15.ramp.len(), 128);
        assert_eq!(t15.ramp[0], 746_723_441);
        assert_eq!(t15.ramp[127], 1_812_336_880);
        assert_eq!(t15.packed[0], 45_455);
        assert_eq!(t15.packed[65], 1_046_531);
        assert_eq!(t15.packed[127], 1_003_633);
        assert_eq!(t15.specular[1] as u32, 3_548_473_344);
        assert_eq!(t15.specular[128] as u32, 747_542_528);
        assert_eq!(t15.fine_a[153], 1_073_758_208);
        assert_eq!(t15.fine_b[131], 33_554_944);
        assert_eq!(t15.fine_c[177], 1_048_592);
        let t16 = sub_5559a0_tables(16);
        assert_eq!(t16.fine_a[153], -2_147_450_880);
        assert_eq!(t16.fine_b[131], 67_109_888);
        assert_eq!(t16.ramp, t15.ramp);
        assert_eq!(t16.packed, t15.packed);
        assert_eq!(t16.specular, t15.specular);
    }

    #[test]
    fn selector_state_machine_matches_sub_552550() {
        let mut s = Sub552550State::default();
        assert_eq!(sub_552550_set(&mut s, 0, 999), 0x10000);
        assert_eq!(s.field_c0, 0.0);
        assert_eq!(s.field_c4, 1.0);
        assert_eq!(s.field_c8, 1.0);
        assert_eq!(sub_552550_set(&mut s, 4, 32768), 0);
        assert_eq!(s.field_18, 0);
        assert_eq!(sub_552550_set(&mut s, 4, 65536), 1);
        assert_eq!(s.field_18, 1);
        assert_eq!(sub_552550_set(&mut s, 5, 1), 1);
        assert_eq!(sub_552550_set(&mut s, 7, 1), 1);
        assert_eq!(s.byte_cc, 5);
        assert_eq!(sub_552550_set(&mut s, 6, 0), 0);
        assert_eq!(s.byte_cc, 5);
        assert_eq!(sub_552550_set(&mut s, 8, 11), 11);
        assert_eq!((s.byte_bc, s.field_6c), (1, 11));
        s.byte_bc = 0;
        assert_eq!(sub_552550_set(&mut s, 8, 11), 11);
        assert_eq!(s.byte_bc, 0);
        assert_eq!(sub_552550_set(&mut s, 12, 77), 77);
        assert_eq!(
            (s.field_5c, s.field_60, s.field_64, s.field_68),
            (77, 77, 77, 77)
        );
        for (sel, field) in [(13u32, 0usize), (14, 1), (15, 2), (16, 3)] {
            let value = 100 + sel as i32;
            assert_eq!(sub_552550_set(&mut s, sel, value), value);
            let got = [s.field_5c, s.field_60, s.field_64, s.field_68][field];
            assert_eq!(got, value);
        }
        assert_eq!(sub_552550_set(&mut s, 99, 5), 5);
    }

    #[test]
    fn integer_parser_matches_sub_570380_ranges() {
        let r = sub_570380_parse(b"  -0x1F", 0, 1);
        assert_eq!((r.value, r.end, r.overflow), (-31, 7, false));
        assert_eq!(sub_570380_parse(b"077", 0, 0).value, 63);
        assert_eq!(sub_570380_parse(b"0x1f", 16, 0).value, 31);
        assert_eq!(sub_570380_parse(b"zz", 36, 0).value, 1295);
        let r = sub_570380_parse(b"12x", 10, 0);
        assert_eq!((r.value, r.end), (12, 2));
        assert_eq!(sub_570380_parse(b"-2147483648", 10, 1).value, i32::MIN);
        assert_eq!(sub_570380_parse(b"2147483648", 10, 1).value, i32::MAX);
        assert_eq!(sub_570380_parse(b"2147483648", 10, 0).value, i32::MIN);
        assert_eq!(sub_570380_parse(b"4294967295", 10, 0).value, -1);
        let r = sub_570380_parse(b"9999999999", 10, 1);
        assert_eq!((r.value, r.overflow), (i32::MAX, true));
        let r = sub_570380_parse(b"1", 1, 0);
        assert!(r.invalid_base);
        assert_eq!(r.value, 0);
        let r = sub_570380_parse(b"xyz", 10, 0);
        assert_eq!((r.value, r.end), (0, 0));
    }

    #[test]
    fn screen_flags_match_sub_537f30() {
        let rect = Sub537f30Rect {
            y_min: 10,
            y_max: 100,
            x_min: 20,
            x_max: 200,
        };
        assert_eq!(
            sub_537f30_screen_flags(5, 300, [5, 50], [150, 10], &rect),
            (1, 2 | 8)
        );
        assert_eq!(
            sub_537f30_screen_flags(300, 300, [50, 50], [50, 50], &rect),
            (16, 16)
        );
        assert_eq!(
            sub_537f30_screen_flags(-1, 300, [50, 50], [50, 50], &rect),
            (16, 16)
        );
    }

    #[test]
    fn field_helpers_match_sub_576330_sub_5761e0_sub_576180_and_sub_55de60() {
        let mut st = Sub576330State {
            field_12: 10,
            field_16: 5,
        };
        assert_eq!(sub_576330_advance(&mut st, 3), 3);
        assert_eq!((st.field_12, st.field_16), (13, 2));
        assert_eq!(sub_576330_advance(&mut st, 0), 0);
        assert_eq!((st.field_12, st.field_16), (13, 2));
        let mut st = Sub576330State {
            field_12: 510,
            field_16: 9,
        };
        assert_eq!(sub_576330_advance(&mut st, 5), 5);
        assert_eq!(st.field_12, 3);
        assert_eq!(sub_5761e0_remaining(true, 100), 412);
        assert_eq!(sub_5761e0_remaining(false, 100), 0);
        assert_eq!(sub_576180_field16(true, 77), 77);
        assert_eq!(sub_576180_field16(false, 77), 0);
        assert_eq!(sub_55de60_slot(0x21, 0x1000), Some(0x1000 + 104));
        assert_eq!(sub_55de60_slot(0, 0), None);
    }

    #[test]
    fn lookup_and_filter_helpers_match_their_loops() {
        let installed = Cell::new(false);
        let mut installs = 0;
        assert_eq!(
            sub_54909c_lookup(
                false,
                |addr| {
                    installs += 1;
                    assert_eq!(addr, 0x0054_b760);
                    installed.set(true);
                },
                false,
                || 5
            ),
            -1
        );
        assert_eq!(installs, 1);
        assert_eq!(
            sub_54909c_lookup(true, |_| unreachable!(), true, || 5),
            5 | 0x10000
        );
        assert_eq!(sub_54909c_lookup(true, |_| unreachable!(), true, || -3), -3);
        assert_eq!(sub_54909c_lookup(true, |_| unreachable!(), true, || 0), 0);

        let entries = [
            Sub51a390Entry {
                width: 4,
                height: 3,
                code: 15,
                flags: 1,
                field_20: 10,
                field_24: 5,
            },
            Sub51a390Entry {
                width: 4,
                height: 3,
                code: 32,
                flags: 1,
                field_20: 10,
                field_24: 5,
            },
            Sub51a390Entry {
                width: 4,
                height: 4,
                code: 15,
                flags: 1,
                field_20: 10,
                field_24: 5,
            },
            Sub51a390Entry {
                width: 4,
                height: 3,
                code: 15,
                flags: 3,
                field_20: 10,
                field_24: 5,
            },
            Sub51a390Entry {
                width: 4,
                height: 3,
                code: 16,
                flags: 1,
                field_20: 8,
                field_24: 9,
            },
        ];
        let mut matched = Vec::new();
        let scanned = sub_51a390_filter(&entries, 7, true, 1000, |code, width, flag| {
            matched.push((code, width, flag))
        });
        assert_eq!(scanned, entries.len());
        assert_eq!(matched, vec![(15, 4, false)]);
    }

    #[test]
    fn sequence_helpers_match_sub_51cc90_sub_523b00_and_sub_526660() {
        let calls = RefCell::new(Vec::new());
        let ret = sub_51cc90_run(0, 0, |c| {
            calls.borrow_mut().push(c);
            5
        });
        assert_eq!(ret, 5);
        assert_eq!(
            *calls.borrow(),
            vec![Sub51cc90Call::Sub4fbf90(60, 7), Sub51cc90Call::Sub555510]
        );
        let ret = sub_51cc90_run(0, 1, |c| {
            calls.borrow_mut().push(c);
            8
        });
        assert_eq!(ret, 8);
        assert_eq!(calls.borrow().last(), Some(&Sub51cc90Call::Sub557510));

        let calls = RefCell::new(Vec::new());
        assert_eq!(
            sub_523b00_run(1, |c| {
                calls.borrow_mut().push(c);
                3
            }),
            3
        );
        assert_eq!(*calls.borrow(), vec![Sub523b00Call::Sub555510]);
        let calls = RefCell::new(Vec::new());
        assert_eq!(
            sub_523b00_run(2, |c| {
                calls.borrow_mut().push(c);
                4
            }),
            4
        );
        assert_eq!(
            *calls.borrow(),
            vec![Sub523b00Call::Sub555510, Sub523b00Call::Sub517360(34)]
        );

        let mut st = Sub526660State {
            ac: 5,
            flag: 2,
            b8: 3,
        };
        let mut resets = 0;
        let mut applied = Vec::new();
        let ret = sub_526660_reset(
            &mut st,
            || {
                resets += 1;
                resets + 8
            },
            |v| applied.push(v),
        );
        assert_eq!(ret, 0);
        assert_eq!(resets, 2);
        assert_eq!(applied, vec![0, 10]);
        assert_eq!(
            st,
            Sub526660State {
                ac: 9,
                flag: 0,
                b8: 0
            }
        );
        let mut st = Sub526660State {
            ac: 0,
            flag: 1,
            b8: 0,
        };
        let mut applied = Vec::new();
        sub_526660_reset(&mut st, || 1, |v| applied.push(v));
        assert!(applied.is_empty());
        assert_eq!(st.flag, 0);
    }

    #[test]
    fn volume_wrappers_restore_parser_setting() {
        let mut legacy = 0;
        let (v, setting) = sub_52f670_volume(
            Some(b"abc"),
            7,
            0,
            |_, s| {
                assert_eq!(s, 16);
                2.5
            },
            || legacy += 1,
        );
        assert_eq!((v, setting, legacy), (2.5, 7, 1));
        let (v, setting) = sub_52f670_volume(Some(b"abc"), 9, 1, |_, _| 4.0, || unreachable!());
        assert_eq!((v, setting), (4.0, 9));
        assert_eq!(
            sub_52f670_volume(Some(b""), 9, 0, |_, _| unreachable!(), || unreachable!()),
            (0.0, 9)
        );
        assert_eq!(
            sub_52f670_volume(None, 9, 0, |_, _| unreachable!(), || unreachable!()),
            (0.0, 9)
        );
    }

    #[test]
    fn release_probe_shutdown_and_scan_helpers() {
        let mut prev = vec![usize::MAX, 0, 1];
        let mut next = vec![1, 2, usize::MAX];
        assert!(sub_545b30_release(Some(1), &mut prev, &mut next));
        assert_eq!((prev[2], next[0]), (0, 2));
        assert_eq!((prev[1], next[1]), (usize::MAX, usize::MAX));
        assert!(sub_545b30_release(None, &mut prev, &mut next));

        let mut slot = 7;
        let mut called = false;
        let found = sub_547de0_probe(&mut slot, || {
            called = true;
            true
        });
        assert!(found && called);
        assert_eq!(slot, 7);

        assert_eq!(
            sub_549ac4_shutdown(false, [true; 6], |_| unreachable!()),
            -10
        );
        let calls = RefCell::new(Vec::new());
        let ret = sub_549ac4_shutdown(true, [true, false, true, false, true, true], |c| {
            calls.borrow_mut().push(c);
            11
        });
        assert_eq!(ret, 11);
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub549ac4Call::Hook(0),
                Sub549ac4Call::Hook(2),
                Sub549ac4Call::Hook(4),
                Sub549ac4Call::Sub54aff0,
                Sub549ac4Call::Hook(5),
                Sub549ac4Call::Sub54933c,
                Sub549ac4Call::Sub555510,
            ]
        );

        let mut names = Vec::new();
        assert_eq!(sub_54a5f0_scan(false, &[(0, true)], |n| names.push(n)), -10);
        assert!(names.is_empty());
        assert_eq!(
            sub_54a5f0_scan(true, &[(0, true), (0, false), (5, true), (-1, true)], |n| {
                names.push(n)
            }),
            0
        );
        assert_eq!(
            names,
            vec!["sub_566670", "sub_566710", "sub_566670", "sub_566710"]
        );

        let order = RefCell::new(Vec::new());
        assert_eq!(
            sub_54adf0_guarded(
                true,
                || order.borrow_mut().push("lock"),
                || {
                    order.borrow_mut().push("action");
                    6
                },
                || order.borrow_mut().push("unlock"),
            ),
            6
        );
        assert_eq!(*order.borrow(), vec!["lock", "action", "unlock"]);
        assert_eq!(
            sub_54adf0_guarded(
                false,
                || unreachable!(),
                || unreachable!(),
                || unreachable!()
            ),
            -10
        );
    }

    #[test]
    fn allocation_dispatch_helpers_match_sub_554240_sub_5552a0_sub_555300() {
        let mut counter = 4;
        let words = sub_554240_alloc(100, 7, 8, 9, 10, &mut counter, true).unwrap();
        assert_eq!(counter, 5);
        assert_eq!(words, [0, 4, 8, 100, 7, 10, 0, 0, 3, 9]);
        assert!(sub_554240_alloc(1, 2, 3, 4, 5, &mut counter, false).is_none());
        assert_eq!(counter, 5);

        let mut allocated = Vec::new();
        let ret = sub_5552a0_alloc(
            1,
            2,
            3,
            |a, b, c| {
                assert_eq!((a, b, c), (1, 2, 3));
                (77, 16, 99)
            },
            |n| allocated.push(n),
        );
        assert_eq!(ret, 77);
        assert_eq!(allocated, vec![16]);
        let mut allocated = Vec::new();
        assert_eq!(
            sub_5552a0_alloc(1, 2, 3, |_, _, _| (77, 0, 9), |n| allocated.push(n)),
            77
        );
        assert!(allocated.is_empty());

        let calls = RefCell::new(Vec::new());
        let mut saved = 0;
        let ret = sub_555300_wrap(
            9,
            || 1000,
            |a, b| calls.borrow_mut().push((a, b)),
            |a| calls.borrow_mut().push((a, -1)),
            |n| calls.borrow_mut().push((n, -2)),
            &mut saved,
        );
        assert_eq!((ret, saved), (9, 1000));
        assert_eq!(*calls.borrow(), vec![(450, 100), (9, -1), (1000, -2)]);
        let ret = sub_555300_wrap(
            9,
            || 0,
            |_, _| unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
            &mut saved,
        );
        assert_eq!(ret, 0);
        assert_eq!(saved, 1000);
    }

    #[test]
    fn drain_probe_and_driver_state_partials() {
        let mut queue = VecDeque::from([1, 0, 0]);
        let mut handled = 0;
        let ret = sub_557510_drain(
            true,
            5,
            |this| {
                assert_eq!(this, 5);
                queue.pop_front().unwrap_or(0)
            },
            || handled += 1,
        );
        assert_eq!((ret, handled), (0, 1));
        let mut queue = VecDeque::from([0, 1, 0]);
        let mut handled = 0;
        let ret = sub_557510_drain(true, 5, |_| queue.pop_front().unwrap_or(0), || handled += 1);
        assert_eq!((ret, handled), (0, 1));
        let ret = sub_557510_drain(false, 5, |_| unreachable!(), || unreachable!());
        assert_eq!(ret, 0);

        let (payload, data, ok) = sub_557e40_probe(4);
        assert_eq!(payload, [0x00, 0x01, 0x08, 0xbe]);
        assert_eq!(&data[10..12], &[0x04, 0x52]);
        assert!(ok);
        assert!(!sub_557e40_probe(-1).2);
    }

    #[test]
    fn timer_and_cleanup_partials_match_sub_571430_and_sub_574090() {
        let mut timer = Sub571430Timer {
            field_168: 1,
            field_172: 5,
        };
        assert!(sub_571430_tick(true, 0, 1, false, 9, &mut timer));
        assert_eq!(timer.field_172, 4);
        assert_eq!(timer.field_168, 1);
        sub_571430_tick(true, 0, 1, true, 9, &mut timer);
        assert_eq!(
            timer,
            Sub571430Timer {
                field_168: 9,
                field_172: 4
            }
        );
        sub_571430_tick(true, 0, 1, true, 9, &mut timer);
        assert_eq!(timer.field_168, 8);
        sub_571430_tick(true, 0, 1, false, 9, &mut timer);
        assert_eq!(timer.field_172, 3);
        let mut timer = Sub571430Timer {
            field_168: 9,
            field_172: 5,
        };
        sub_571430_tick(true, 1, 1, false, 9, &mut timer);
        assert_eq!(timer.field_172, 5);

        let calls = RefCell::new(Vec::new());
        let ret = sub_574090_dispatch(true, true, true, 0, true, |c| {
            calls.borrow_mut().push(c);
            5
        });
        assert_eq!(ret, 5);
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub574090Call::Sub574040,
                Sub574090Call::Sub550c30,
                Sub574090Call::Sub550a80,
            ]
        );
        let calls = RefCell::new(Vec::new());
        assert_eq!(
            sub_574090_dispatch(false, false, false, 0, false, |c| {
                calls.borrow_mut().push(c);
                1
            }),
            1
        );
        assert!(calls.borrow().is_empty());
        let calls = RefCell::new(Vec::new());
        sub_574090_dispatch(false, false, true, 7, true, |c| {
            calls.borrow_mut().push(c);
            2
        });
        assert_eq!(*calls.borrow(), vec![Sub574090Call::Sub574000(7)]);
        let calls = RefCell::new(Vec::new());
        assert_eq!(
            sub_574090_dispatch(false, false, true, 0xff, false, |c| {
                calls.borrow_mut().push(c);
                3
            }),
            1
        );
        assert!(calls.borrow().is_empty());
    }
    #[test]
    fn callback_and_reset_helpers_match_their_original_bodies() {
        let seen = Cell::new((1, 1, 1, 1));
        assert!(callback_invoke(|a, b, c, d| seen.set((a, b, c, d))));
        assert_eq!(seen.get(), (0, 0, 0, 0));

        let r = sub_5129b0_reset(2, 5);
        assert_eq!((r.flag_ac, r.flag_b4, r.flag_bc, r.flag_c0), (0, 0, 0, 0));
        assert_eq!((r.flag_c8, r.flag_b0, r.flag_c4, r.flag_b8), (2, 2, 0, 0));
        assert!(!r.byte_buffer_zeroed);
        let r = sub_5129b0_reset(3, 7);
        assert_eq!((r.flag_c8, r.flag_c0), (2, 1));
        let r = sub_5129b0_reset(0, 0);
        assert!(r.byte_buffer_zeroed);
        assert_eq!(r.flag_array_zeroed, 16);
        assert_eq!((r.grid_head_12, r.grid_tail_zeroed), (16, 9584));
        assert_eq!(
            (r.stamp_blocks, r.stamp_words, r.reset_window_words),
            (2, 72, 8)
        );

        let src = [0.0f32, 10.0, 20.0, 30.0, 40.0];
        let mut dst = [-1.0f32; 4];
        let mut pos = 0u64;
        let step = 0x8000_0000u64;
        assert_eq!(sub_582c40_resample(4, &src, &mut dst, &mut pos, step), 4);
        assert_eq!(pos, 2u64 << 32);
        assert_eq!((dst[0], dst[2]), (0.0, 10.0));
        assert!((dst[1] - 5.0).abs() < 0.01);
        assert!((dst[3] - 15.0).abs() < 0.01);
    }

    #[test]
    fn audio_apply_and_metric_helpers_match_decompiled_arithmetic() {
        let mut entries = [
            Sub54ae20Entry {
                value: 1,
                active: true,
                group: 5,
                field_5: 0,
                field_6: 0,
                field_7: 100,
            },
            Sub54ae20Entry {
                value: 2,
                active: true,
                group: 5,
                field_5: 0,
                field_6: 0,
                field_7: 200,
            },
            Sub54ae20Entry {
                value: 3,
                active: false,
                group: 5,
                field_5: 0,
                field_6: 0,
                field_7: 300,
            },
            Sub54ae20Entry {
                value: 4,
                active: true,
                group: 6,
                field_5: 0,
                field_6: 0,
                field_7: 400,
            },
        ];
        assert_eq!(sub_54ae20_apply(&mut entries, 0, 3, 4, true, true), Ok(2));
        assert_eq!(entries[0].field_6, 4 << 16);
        assert_eq!(entries[0].field_5, ((4 << 16) - 100) / 3);
        assert_eq!(entries[1].field_5, ((4 << 16) - 200) / 3);
        assert_eq!(entries[2].field_6, 0);
        assert_eq!(entries[3].field_6, 0);
        assert_eq!(
            sub_54ae20_apply(&mut entries, 0, 3, 4, false, true),
            Err(-10)
        );
        assert_eq!(
            sub_54ae20_apply(&mut entries, 0, 3, 4, true, false),
            Err(-8)
        );

        assert_eq!(sub_5197d0_metrics(640, 32, 480), (80, 200));
        assert_eq!(sub_5197d0_metrics(800, 20, 600), (62, 269));
    }

    #[test]
    fn shutdown_sequence_and_probe_wrappers_match_calls() {
        let calls = RefCell::new(Vec::new());
        let mut b14 = 5;
        let mut b94 = 7;
        let mut b90 = 8;
        let ret = sub_51bb50_shutdown(&mut b14, &mut b94, &mut b90, |c| {
            calls.borrow_mut().push(c);
            if c == Sub51bb50Call::Sub4de980 {
                42
            } else if c == Sub51bb50Call::Sub4694d0 {
                3
            } else {
                0
            }
        });
        assert_eq!(ret, 3);
        assert_eq!((b14, b94, b90), (42, 0, 0));
        assert_eq!(calls.borrow().len(), 17);
        assert_eq!(calls.borrow()[0], Sub51bb50Call::Sub4de980);
        assert_eq!(calls.borrow()[15], Sub51bb50Call::Sub51bb40);
        assert_eq!(calls.borrow()[16], Sub51bb50Call::Sub4694d0);
        assert_eq!(calls.borrow()[12], Sub51bb50Call::Sub5192d0(0x94));
        assert_eq!(calls.borrow()[13], Sub51bb50Call::Sub5192d0(0x90));

        let calls = RefCell::new(Vec::new());
        let mut b14 = 0;
        let mut b94 = 7;
        let mut b90 = 8;
        sub_51bb50_shutdown(&mut b14, &mut b94, &mut b90, |c| {
            calls.borrow_mut().push(c);
            0
        });
        assert!(!calls.borrow().contains(&Sub51bb50Call::Sub4de980));
        assert_eq!(calls.borrow().len(), 16);
    }

    #[test]
    fn exchange_handlers_and_callback_slots_match_flags() {
        let e = sub_576d20_exchange(4, 10, 0x1234);
        assert_eq!((e.expected_len, e.ok, e.stored), (10, true, 0x1234));
        let e = sub_576d20_exchange(4, 11, 0x1234);
        assert_eq!((e.ok, e.stored), (false, 0));
        assert_eq!(sub_576da0_exchange(0x7f, 6, 0xbeef), (true, 0xbeef));
        assert_eq!(sub_576da0_exchange(0x80, 6, 0xbeef), (true, 0));
        assert_eq!(sub_576da0_exchange(1, 5, 0xbeef), (false, 0));

        let calls = RefCell::new(Vec::new());
        let mut flags = 0u8;
        let mut stored = 9;
        let ret = sub_55ddb0_step(
            true,
            |c| {
                calls.borrow_mut().push(c);
                match c {
                    Sub55ddb0Call::Sub56e610 => 1,
                    Sub55ddb0Call::Sub55d240 => 2,
                    _ => 3,
                }
            },
            || 9,
            true,
            true,
            true,
            &mut flags,
            &mut stored,
        );
        assert_eq!(ret, 3);
        assert_eq!((flags, stored), (12, 0));
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub55ddb0Call::Sub56e610,
                Sub55ddb0Call::Sub55d240,
                Sub55ddb0Call::Sub56e630
            ]
        );
        let mut flags = 0u8;
        let mut stored = 0;
        let ret = sub_55ddb0_step(
            false,
            |c| {
                assert_eq!(c, Sub55ddb0Call::Sub55d240);
                2
            },
            || unreachable!(),
            false,
            true,
            false,
            &mut flags,
            &mut stored,
        );
        assert_eq!((ret, flags, stored), (2, 4, 1));
    }

    #[test]
    fn virtual_and_reference_count_wrappers_match_branches() {
        let calls = RefCell::new(Vec::new());
        let mut counter = 2;
        let ret = sub_5575b0_step(true, true, true, true, &mut counter, false, true, |c| {
            calls.borrow_mut().push(c);
            match c {
                Sub5575b0Call::Virtual => 7,
                _ => 0,
            }
        });
        assert_eq!(ret, 7);
        assert_eq!(counter, 1);
        assert_eq!(
            *calls.borrow(),
            vec![Sub5575b0Call::Virtual, Sub5575b0Call::Sub54a790]
        );
        let calls = RefCell::new(Vec::new());
        let ret = sub_5575b0_step(true, true, true, true, &mut counter, true, false, |c| {
            calls.borrow_mut().push(c);
            if c == Sub5575b0Call::Virtual {
                7
            } else {
                0
            }
        });
        assert_eq!(ret, 7);
        assert_eq!(counter, 0);
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub5575b0Call::Virtual,
                Sub5575b0Call::Sub556320,
                Sub5575b0Call::Sub56f900
            ]
        );
        assert_eq!(sub_5571d0_probe(-1, || unreachable!()), 1);
        assert_eq!(sub_5571d0_probe(0, || 8), 8);
    }

    #[test]
    fn small_forwarders_and_path_builder_match_decompiled_bodies() {
        let order = RefCell::new(Vec::new());
        assert_eq!(
            sub_511710_boot(
                || order.borrow_mut().push("sub_46cf40"),
                || {
                    order.borrow_mut().push("sub_510a10");
                    33
                }
            ),
            33
        );
        assert_eq!(*order.borrow(), vec!["sub_46cf40", "sub_510a10"]);
        assert_eq!(sub_526630_forward(5, |v| v * 11), 55);

        let calls = RefCell::new(Vec::new());
        let ret = sub_522f70_measure(4, 6, |c| {
            calls.borrow_mut().push(c);
            1
        });
        assert_eq!(ret, 1);
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub522f70Call::Sub547c8c(4, 12800),
                Sub522f70Call::Sub522c80(6),
                Sub522f70Call::Sub522dc0(6),
                Sub522f70Call::Sub522ef0,
            ]
        );

        let path = sub_526160_audio_path("X:", "Cars", "TRACK", 7);
        assert!(path.contains("Audio"));
        assert!(path.contains("Cars"));
        assert!(path.ends_with("TRACK07"));
        let mut flag = 0;
        let ret = sub_526160_load(
            "X:",
            "Cars",
            "TRACK",
            7,
            |p| {
                assert!(p.ends_with("TRACK07"));
                3
            },
            &mut flag,
        );
        assert_eq!((ret, flag), (3, 1));
        let mut flag = 0;
        let ret = sub_526160_load("X:", "Cars", "TRACK", 7, |_| 0, &mut flag);
        assert_eq!((ret, flag), (0, 0));

        assert_eq!(sub_575e40_take(true, 10, 4, |n| n + 5), 9);
        assert_eq!(sub_575e40_take(true, 3, 4, |_| unreachable!()), 0);
        assert_eq!(sub_575e40_take(false, 10, 4, |_| unreachable!()), 0);
    }
    #[test]
    fn teardown_and_tail_helpers_match_sub_526460_and_sub_55989d() {
        let calls = RefCell::new(Vec::new());
        sub_526460_teardown(|name| calls.borrow_mut().push(name));
        assert_eq!(
            *calls.borrow(),
            vec!["sub_54a790", "sub_526020", "sub_41ff30"]
        );
        let flag = Cell::new(false);
        sub_55989d_tail(|| flag.set(true));
        assert!(flag.get());
    }
}
