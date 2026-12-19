//! Retail alignment batch 251 (`p2-r92`): forty untouched helpers whose
//! decompiled bodies in `re/decompiled/all` were read in full before porting.
//!
//! The forty names in this batch were checked against `status == untouched`,
//! non-library, non-thunk, `decompiled_ok`, and against every name already in
//! the first column of the ledger and the other ledger snippets.
//!
//! Two functions are modeled completely as numeric kernels:
//! * `sub_54CB40` — pixel-width dependent word unpacking (8/16/24/32 bit);
//! * `sub_512D70` — the per-player 32-slot sampling ring and flush snapshot.
//!
//! The remaining rows are closure-driven ports of the control flow and
//! arithmetic that the decompiled bodies fix; helpers that live outside the
//! ported function are represented by caller-supplied closures. Those rows are
//! `partial` in the ledger and their assertions cover guards, order, call
//! arguments and the literal constants recovered from the retail image.

/// `sub_54CB40` (`0x0054CB40`): unpack pixels of one row group.
///
/// `color_bits` is the packed field at `byte_5C448C`; the original rounds it
/// up to a multiple of eight with `(byte + 7) & 0xF8`. Each pixel is fetched
/// through `sub_568C00(cursor, column)`; we pass only the column index to the
/// sampler closure. `rows` is the count in `a3` (`a3` rows, decremented before
/// the first row), `a1..a1+a4` is the column loop.
///
/// Store behaviour, read straight from the x86 switch:
/// * 8-bit: write the low byte and advance the byte cursor by one;
/// * 16-bit: write the low word and advance two bytes;
/// * 24-bit: write the low word, skip the padding byte, write byte 2 and
///   advance four bytes (the original does `v6 += 3; v10 >>= 16; *++v6 = v10`);
/// * 32-bit: write the whole dword and advance four bytes;
/// * every other width consumes the sample but stores nothing.
///
/// Returns `(written_bytes, a1 + a4)` exactly like the retail return value.
pub fn sub_54cb40_unpack<F>(
    a1: i32,
    a2: i32,
    rows: i32,
    a4: i32,
    color_bits: u8,
    mut sample: F,
) -> (Vec<u8>, i32)
where
    F: FnMut(i32) -> u32,
{
    let end = a4.wrapping_add(a1);
    let width = color_bits.wrapping_add(7) & 0xF8;
    let mut out = Vec::new();
    let mut cursor = 0usize;
    let mut column = a2;
    let mut remaining_rows = rows;
    while remaining_rows > 0 {
        remaining_rows -= 1;
        let mut x = a1;
        while x < end {
            let value = sample(column);
            match width {
                8 => {
                    put_bytes(&mut out, cursor, &[value as u8]);
                    cursor += 1;
                }
                16 => {
                    put_bytes(&mut out, cursor, &(value as u16).to_le_bytes());
                    cursor += 2;
                }
                24 => {
                    put_bytes(&mut out, cursor, &(value as u16).to_le_bytes());
                    put_bytes(&mut out, cursor + 3, &[((value >> 16) & 0xFF) as u8]);
                    cursor += 4;
                }
                32 => {
                    put_bytes(&mut out, cursor, &value.to_le_bytes());
                    cursor += 4;
                }
                _ => {}
            }
            x = x.wrapping_add(1);
        }
        column = column.wrapping_add(1);
    }
    (out, end)
}

fn put_bytes(out: &mut Vec<u8>, offset: usize, bytes: &[u8]) {
    if out.len() < offset + bytes.len() {
        out.resize(offset + bytes.len(), 0);
    }
    out[offset..offset + bytes.len()].copy_from_slice(bytes);
}

/// `sub_512D70` (`0x00512D70`): append one four-lane sample to a player's
/// 32-entry ring, wrapping and flushing when the cursor reaches 32.
///
/// The four retail globals `byte_8290CC`, `byte_8290EC`, `byte_82910C` and
/// `byte_82912C` are 128-byte lanes (128 players x 32 samples). We store the
/// four lanes as 32-byte rows in sampling order, which is the same layout the
/// flush `qmemcpy(v3, &byte_8290CC[128 * player], 128)` hands to `sub_513260`.
/// `pre` corresponds to the leading `sub_4DF400(a1, a2)` call; `flush` receives
/// the 128-byte snapshot once per 32 samples. Returns the snapshot when a
/// flush happened, else `None` (the retail return value is then just `a1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub512d70Ring {
    pub cursor: usize,
    pub lanes: [[u8; 32]; 4],
}

impl Default for Sub512d70Ring {
    fn default() -> Self {
        Self {
            cursor: 0,
            lanes: [[0; 32]; 4],
        }
    }
}

pub fn sub_512d70_push<P, F>(
    ring: &mut Sub512d70Ring,
    player: i32,
    a2: i32,
    seed: [u8; 4],
    mut pre: P,
    mut flush: F,
) -> Option<[u8; 128]>
where
    P: FnMut(i32, i32),
    F: FnMut(&[u8; 128]),
{
    pre(player, a2);
    let slot = ring.cursor;
    for (lane, value) in ring.lanes.iter_mut().zip(seed.iter()) {
        lane[slot] = *value;
    }
    ring.cursor = slot + 1;
    if ring.cursor == 32 {
        ring.cursor = 0;
        let mut snapshot = [0u8; 128];
        for (lane, chunk) in snapshot.chunks_exact_mut(32).enumerate() {
            chunk.copy_from_slice(&ring.lanes[lane]);
        }
        flush(&snapshot);
        Some(snapshot)
    } else {
        None
    }
}

/// `sub_43E5D0` (`0x0043E5D0`): position part of the rider/camera anchor
/// update. The retail body reads three basis vectors at `base+52`, `base+64`
/// and `base+76`, a pivot gain at `a1+240`, and the speed/lean values.
///
/// Constants were read from the image: `dbl_592A7A = 0.85`, `flt_592A82 =
/// -1.0`, `flt_592A86 = 0.5`. The basis writeback (`sub_43A8A0`,
/// `sub_43A930`, `sub_43A960`) is not part of this numeric helper, so the row
/// stays `partial`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub43e5d0Base {
    /// `base+8`, `base+12`, `base+16`.
    pub position: [f32; 3],
    /// `base+52..=60`.
    pub basis_a: [f32; 3],
    /// `base+64..=72`.
    pub basis_b: [f32; 3],
    /// `base+76..=84`.
    pub basis_c: [f32; 3],
    /// `base+128`.
    pub f128: f32,
    /// `base+144`.
    pub f144: f32,
    /// `base+152`.
    pub f152: f32,
}

pub fn sub_43e5d0_position(base: &Sub43e5d0Base, pivot_gain: f32, state: i32) -> [f32; 3] {
    let v8 = pivot_gain * base.f128;
    let v9 = (f64::from(base.f152) * 0.85) as f32;
    let v1 = base.f152 + (-1.0f32);
    let mut v10 = if v9 > v1 { v1 } else { v9 };
    if state == 1 {
        v10 = -v10;
    }
    let v7 = match state {
        3 => base.f144 * 0.5f32,
        2 => -base.f144 * 0.5f32,
        _ => 0.0,
    };
    let v11 = v7 * base.basis_a[0] + v8 * base.basis_b[0] + v10 * base.basis_c[0];
    let v12 = v7 * base.basis_a[1] + v8 * base.basis_b[1] + v10 * base.basis_c[1];
    let v13 = v7 * base.basis_a[2] + v8 * base.basis_b[2] + v10 * base.basis_c[2];
    [
        base.position[0] + v11,
        base.position[1] + v12,
        base.position[2] + v13,
    ]
}

/// Inputs to the `sub_43B390` dwell-time update, with the external
/// `sub_439AB0` lookup and the 25/125 fallback constants exposed explicitly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub43b390Inputs {
    /// `sub_439AB0(a2, v12, a1+120)` returned non-zero.
    pub seat_lookup_hit: bool,
    /// `*(float*)(dword_65A9CC + 4*v12)`.
    pub seat_time: f32,
    /// `dword_7C4D60 > 0`.
    pub global_positive: bool,
    /// `*(i32*)(a1+184) != 0`.
    pub has_driver: bool,
    /// `*(u8*)(*(a1+188) + 8)` when a driver exists, else masked to 1.
    pub driver_flags: u8,
    /// `*(i32*)(a1+196) != 0`.
    pub local_mode: bool,
    /// `*(float*)(dword_64F1A4 + 84*v12 + 4)`.
    pub base_time: f32,
    /// `sub_4E9B50`/`sub_4E9A50` result for the animated branch.
    pub animated_time: f32,
}

/// `sub_43B390` (`0x0043B390`): raise the dwell timer `a2[1]` to at most the
/// computed deadline, never lowering it. The retail body clamps with
/// `min(a2[1], v4 + v11 - 1.5)`; `dbl_592A25 = -1.5`.
pub fn sub_43b390_advance(current: f32, inputs: &Sub43b390Inputs) -> f32 {
    let masked = if inputs.has_driver {
        inputs.driver_flags & 0x1F
    } else {
        1
    };
    let add = if inputs.seat_lookup_hit {
        inputs.seat_time
    } else if !inputs.global_positive {
        25.0
    } else {
        125.0
    };
    let v4 = if !inputs.has_driver || inputs.local_mode || masked == 0 || masked == 14 {
        inputs.base_time
    } else {
        inputs.animated_time
    };
    let target = ((v4 + add) as f64 - 1.5) as f32;
    if f64::from(current) >= f64::from(target) {
        target
    } else {
        current
    }
}

/// State consumed by `sub_449160` (`0x00449160`), the per-frame timer and
/// deceleration helper. Fields mirror the retail offsets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub449160State {
    /// `a1+2304`.
    pub countdown: i32,
    /// `a1+128`, compared through its bit pattern.
    pub f128: f32,
    /// `a1+220`, compared through its bit pattern.
    pub f220: f32,
    /// `a1+24` (used with `fabs`).
    pub f24: f32,
    /// `a1+412`.
    pub f412: f32,
    /// `a1+420`.
    pub word420: u16,
    /// `a1+88`, `a1+92`, `a1+96`.
    pub velocity: [f32; 3],
    /// `a1+312 != 0`.
    pub has_driver: bool,
    /// `*(u8*)(*(a1+316) + 8)`.
    pub driver_flags: u8,
    /// `*(u8*)(a1+504)`.
    pub flags504: u8,
    /// `*(u8*)(a1+505)`.
    pub flags505: u8,
    /// `*(u8*)(a1+1100)`.
    pub byte1100: u8,
    /// `*(u8*)(a1+1448) & 1`.
    pub bit1448: bool,
    /// `*(i32*)(a1+2048)`.
    pub dword2048: i32,
    /// `*(i32*)(a1+472)`.
    pub dword472: i32,
}

/// Two timer constants loaded from the retail globals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub449160Globals {
    /// `dword_676120`.
    pub reset_regular: i32,
    /// `dword_676124`.
    pub reset_with_flag: i32,
    /// `dword_7C4CCC != 0`.
    pub flag_7c4ccc: bool,
}

/// `sub_449160` (`0x00449160`): decrement or reload the frame timer. Returns
/// `true` when the retail body would tail-call `sub_448E60` (the despawn
/// request path, which is external to this port). The float comparisons use
/// the raw IEEE-754 words, matching the x86 integer compares
/// (`0x3dcccccd`, `0x40a00000`, `0x3f000000`, `0x3f400000`, `0x3f666666`)
/// and `flt_593135 = 0.015625`.
pub fn sub_449160_tick(state: &mut Sub449160State, globals: Sub449160Globals) -> bool {
    let f128_bits = state.f128.to_bits() as i32;
    let f220_bits = state.f220.to_bits() as i32;
    let mut count = state.countdown;
    if count > 0 {
        let v1 = if state.has_driver {
            state.driver_flags
        } else {
            1
        };
        if f128_bits < 1_036_831_949 || (state.flags504 & 4) == 0 {
            count = count.wrapping_sub(1);
        }
        if !state.has_driver || (v1 & 0x1F) == 0 || (v1 & 0x1F) == 14 {
            count = count.wrapping_sub(2);
        }
        if f220_bits < 1_084_227_584 && state.word420 == 0 && f128_bits < 1_056_964_608 {
            let k = 0.015625f32;
            state.velocity[0] -= state.velocity[0] * k;
            state.velocity[1] -= state.velocity[1] * k;
            state.velocity[2] -= k * state.velocity[2];
        }
        if state.f24.abs() + state.f412 < 1.0 && state.word420 == 0 {
            count = count.wrapping_sub(8);
        }
        if (state.flags504 & 4) != 0 && state.byte1100 > 0xC8 && f128_bits < 1_036_831_949 {
            count = count.wrapping_sub(1);
        }
        if !((state.flags505 & 2) != 0 && state.dword2048 == 1) {
            if count > 0 {
                state.countdown = count;
                return sub_449160_label31(state, globals);
            }
        }
        if (state.flags504 & 0x10) == 0 {
            state.countdown = 0;
            return (state.flags504 & 2) == 0 || !state.bit1448;
        }
        count = 0;
    }
    state.countdown = count;
    sub_449160_label31(state, globals)
}

fn sub_449160_label31(state: &mut Sub449160State, globals: Sub449160Globals) -> bool {
    let f128_bits = state.f128.to_bits() as i32;
    if f128_bits >= 1_061_158_912 && state.dword472 != 0 && state.dword472 != 14 {
        if state.word420 == 0 && f128_bits > 1_063_675_494 {
            state.countdown = 0;
        }
    } else if state.countdown <= 0 {
        state.countdown = if (state.flags504 & 4) != 0 && globals.flag_7c4ccc {
            globals.reset_with_flag
        } else {
            globals.reset_regular
        };
    }
    false
}

/// `sub_449960` (`0x00449960`) constant preparation. The retail body scales
/// the local axis `a1[36..38]` by the image doubles `0.75`, `0.45` and `0.5`
/// and folds `a1[5..7]` into `a1[2..4]` by `flt_59319D = 0.02083333395`
/// (1/48). The two per-slot transform routines (`sub_54BB90` and
/// `sub_439830`) are closure-driven.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub449960Prepared {
    /// The twelve scaled axis terms `v5..=v16`.
    pub terms: [f32; 12],
    /// `a1[2..4] + a1[5..7] * (1/48)`.
    pub offsets: [f32; 3],
}

pub fn sub_449960_prepare(axis: [f32; 3], anchor: [f32; 3], drift: [f32; 3]) -> Sub449960Prepared {
    let v20 = axis[0];
    let v21 = axis[1];
    let v22 = axis[2];
    let neg_v20 = -v20;
    let neg_v21 = -v21;
    let neg_v22 = -v22;
    let terms = [
        (f64::from(neg_v20) * 0.75) as f32,
        neg_v21,
        (f64::from(v22) * 0.45) as f32,
        (f64::from(v20) * 0.75) as f32,
        neg_v21,
        (f64::from(v22) * 0.45) as f32,
        (f64::from(v20) * 0.75) as f32,
        neg_v21,
        (f64::from(neg_v22) * 0.5) as f32,
        (0.75f64 * f64::from(neg_v20)) as f32,
        neg_v21,
        (0.5f64 * f64::from(neg_v22)) as f32,
    ];
    let k = 0.020_833_333_954_215_05f32;
    let offsets = [
        drift[0] * k + anchor[0],
        drift[1] * k + anchor[1],
        k * drift[2] + anchor[2],
    ];
    Sub449960Prepared { terms, offsets }
}

/// Apply the four per-slot placement calls of `sub_449960`: the external
/// `sub_439830` transform supplies the new point; `delta` is its y component
/// minus the old `a1[20*i+189]`. `old_y` carries those four values.
pub fn sub_449960_apply<F>(old_y: [f32; 4], mut transform: F) -> ([[f32; 3]; 4], [f32; 4])
where
    F: FnMut(usize) -> [f32; 3],
{
    let mut placed = [[0.0f32; 3]; 4];
    let mut delta = [0.0f32; 4];
    for (i, y) in old_y.iter().enumerate() {
        let point = transform(i);
        placed[i] = point;
        delta[i] = point[1] - *y;
    }
    (placed, delta)
}

/// `sub_463CC0` (`0x00463CC0`): call `sub_526630`, then `memset_`. Both
/// helpers live outside this port and are represented by closures; the test
/// pins the order (`sub_526630` first, zero-fill second).
pub fn sub_463cc0_reset<A, B>(mut before: A, mut zero_fill: B) -> i32
where
    A: FnMut(),
    B: FnMut() -> i32,
{
    before();
    zero_fill()
}

/// `sub_439D20` (`0x00439D20`): if `dword_65A9CC` is non-zero, call
/// `sub_545B30(0)` and write the returned/uninitialised register back to that
/// global. The write-back value is not recoverable from the decompiled body,
/// so only the guarded call is modeled (`partial`).
pub fn sub_439d20_release<R>(active: bool, mut release: R) -> Option<i32>
where
    R: FnMut(i32) -> i32,
{
    if active {
        Some(release(0))
    } else {
        None
    }
}

/// `sub_5047F8` (`0x005047F8`): probe with `sub_5669F0(this, 0)`; when the
/// probe succeeds and `sub_5668FC()` returns a callback, call it with
/// `(GetCurrentProcess(), 1)`, then store a second `sub_5669F0` result into
/// `dword_825D54`. The lost register argument of the second lookup is kept as
/// its own closure.
pub fn sub_5047f8_probe<Q1, G, C, Q2>(
    mut first: Q1,
    mut get_callback: G,
    mut call: C,
    mut second: Q2,
) -> i32
where
    Q1: FnMut() -> i32,
    G: FnMut() -> Option<i32>,
    C: FnMut(i32, i32),
    Q2: FnMut() -> i32,
{
    if first() != 0 {
        if let Some(callback) = get_callback() {
            call(callback, 1);
        }
    }
    second()
}

/// `sub_4518E0` (`0x004518E0`): walk the `sub_4515A0`/`sub_451750` iterator
/// and return `true` on the first case-insensitive name match. The iterator
/// and comparison are closures.
pub fn sub_4518e0_find<N, E>(mut next: N, name: &str, mut equals: E) -> bool
where
    N: FnMut() -> Option<i32>,
    E: FnMut(i32, &str) -> bool,
{
    while let Some(item) = next() {
        if equals(item, name) {
            return true;
        }
    }
    false
}

/// `sub_451930` (`0x00451930`): same name walk, but only accepts an entry
/// when the extra `sub_4522A0()` gate is zero. Any other entry continues the
/// loop.
pub fn sub_451930_find<N, E, G>(mut next: N, name: &str, mut equals: E, mut gate: G) -> bool
where
    N: FnMut() -> Option<i32>,
    E: FnMut(i32, &str) -> bool,
    G: FnMut(i32) -> bool,
{
    while let Some(item) = next() {
        if equals(item, name) && !gate(item) {
            return true;
        }
    }
    false
}

/// `sub_47C6B0` (`0x0047C6B0`): fetch four values with `sub_530080`, then
/// call `sub_4820F0(0, &unk_7C3C6E, 29, 1, sub_47C870, -1)`. Returns the four
/// captured values and the registration result.
pub fn sub_47c6b0_setup<Q, R>(mut query: Q, mut register: R) -> ([i32; 4], i32)
where
    Q: FnMut(usize) -> i32,
    R: FnMut() -> i32,
{
    let mut values = [0i32; 4];
    for (index, slot) in values.iter_mut().enumerate() {
        *slot = query(index);
    }
    let result = register();
    (values, result)
}

/// `sub_47C810` (`0x0047C810`): state probe. Mode 3 always sets the flag;
/// mode 1 queries `sub_4819F0(1)`, and either compares it with the threshold
/// or, on zero, queries the current name and resets when the check succeeds.
pub fn sub_47c810_probe<S, M, N, C, R>(
    mode: i32,
    mut status: S,
    mut matches_threshold: M,
    mut current_name: N,
    mut name_check: C,
    mut reset: R,
) -> bool
where
    S: FnMut(i32) -> i32,
    M: FnMut(i32) -> bool,
    N: FnMut() -> i32,
    C: FnMut(i32) -> bool,
    R: FnMut(i32),
{
    let mut flag = false;
    if mode == 1 {
        let value = status(1);
        if value != 0 {
            if matches_threshold(value) {
                flag = true;
            }
        } else {
            let name = current_name();
            if name_check(name) {
                reset(0);
            }
        }
    }
    if mode == 3 {
        flag = true;
    }
    flag
}

/// `sub_47C980` (`0x0047C980`): companion state probe. When the first gate
/// (`sub_4F1E40`) is zero, or the mode is 3, the flag is set; mode other than
/// 1/3 returns false. Mode 1 compares `sub_4819F0()` with the threshold.
pub fn sub_47c980_probe<S, Z, E>(
    mode: i32,
    gate_open: bool,
    mut status: S,
    threshold: i32,
    mut on_below_zero: Z,
    mut on_equal: E,
) -> bool
where
    S: FnMut() -> i32,
    Z: FnMut(),
    E: FnMut(),
{
    if !gate_open {
        return true;
    }
    if mode != 1 {
        return mode == 3;
    }
    let value = status();
    if value < threshold {
        if value == 0 {
            on_below_zero();
        }
        false
    } else if value <= threshold {
        on_equal();
        false
    } else {
        value == 2
    }
}

/// `sub_4323F0` (`0x004323F0`): teardown pass over `dword_655B9C + 1`
/// 378-byte records. The initial `sub_4323A0(&dword_64F194)` happens once,
/// then each record calls `sub_4323A0` on three sub-objects (offsets 345,
/// 347, 349) and `sub_432230` with its color/scale pair. Returns the last
/// record index. `destroy` receives `(record, slot)` with slot 0..=3.
pub fn sub_4323f0_loop<D, S>(
    last_index: i32,
    record_values: &[(i32, i32)],
    mut destroy: D,
    mut color_scale: S,
) -> i32
where
    D: FnMut(i32, usize),
    S: FnMut(i32, i32, i32),
{
    destroy(-1, 4);
    let mut result = -1;
    let mut i = 0i32;
    while i <= last_index {
        result = i;
        for slot in 0..3 {
            destroy(i, slot);
        }
        let (left, right) = record_values.get(i as usize).copied().unwrap_or((0, 0));
        color_scale(i, left, right);
        i = i.wrapping_add(1);
    }
    result
}

/// `sub_432560` (`0x00432560`): the mirror-image init pass (`sub_432510`
/// instead of `sub_4323A0`, `sub_432480` instead of `sub_432230`). Same
/// record stride and return value as `sub_4323F0`.
pub fn sub_432560_loop<D, S>(
    last_index: i32,
    record_values: &[(i32, i32)],
    mut destroy: D,
    mut color_scale: S,
) -> i32
where
    D: FnMut(i32, usize),
    S: FnMut(i32, i32, i32),
{
    destroy(-1, 4);
    let mut result = -1;
    let mut i = 0i32;
    while i <= last_index {
        result = i;
        for slot in 0..3 {
            destroy(i, slot);
        }
        let (left, right) = record_values.get(i as usize).copied().unwrap_or((0, 0));
        color_scale(i, left, right);
        i = i.wrapping_add(1);
    }
    result
}

/// `sub_5239F0` (`0x005239F0`): lazily create the global critical section,
/// then, when `dword_82651C == 2`, reset `dword_85356C` to zero and dispatch
/// `sub_517360(26, &dword_85356C, 0, 0)` and finally set it to one and
/// dispatch `sub_517360(34, &dword_85356C, 2, 0)`. Returns the lock handle.
pub fn sub_5239f0_sequence<C, K>(
    lock_present: bool,
    state_is_two: bool,
    mut create_lock: C,
    mut dispatch: K,
) -> (i32, Option<i32>)
where
    C: FnMut() -> i32,
    K: FnMut(i32, i32) -> i32,
{
    let lock = if lock_present { 1 } else { create_lock() };
    let mut last = None;
    if state_is_two {
        let _ = dispatch(26, 0);
        last = Some(dispatch(34, 1));
    }
    (lock, last)
}

/// `sub_576770` (`0x00576770`): refill and consume a stream. `state` holds the
/// three `a1[5..7]` words plus the abort byte at `v9+31` and the outer
/// `*(v8+40)` keep-alive flag. `refill` / `consume` / `move_tail` stand for
/// `sub_5766A0`-adjacent callbacks and the final `sub_548660` move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub576770State {
    pub abort31: bool,
    pub base5: i32,
    pub limit6: i32,
    pub loaded7: i32,
    pub keep40: bool,
}

pub fn sub_576770_run<R, C, M>(
    state: &mut Sub576770State,
    mut refill: R,
    mut consume: C,
    mut move_tail: M,
) -> i32
where
    R: FnMut(i32, i32) -> i32,
    C: FnMut(i32, i32) -> i32,
    M: FnMut(i32, i32, i32),
{
    if state.abort31 {
        state.loaded7 = 0;
    }
    if state.limit6 > state.loaded7 {
        let added = refill(state.loaded7, state.loaded7 + state.base5);
        state.loaded7 = state.loaded7.wrapping_add(added);
    }
    if state.loaded7 != 0 {
        let mut remaining = state.loaded7;
        let mut written = 0i32;
        loop {
            let used = consume(remaining, written + state.base5);
            if state.abort31 || used == 0 {
                break;
            }
            remaining = remaining.wrapping_sub(used);
            written = written.wrapping_add(used);
            if !state.keep40 {
                break;
            }
        }
        if !state.abort31 && written != 0 {
            move_tail(state.base5 + written, state.base5, remaining);
            state.loaded7 = remaining;
        }
    }
    0
}

/// `sub_413DA0` (`0x00413DA0`): pick a diegetic sound id. The first random
/// draw (`sub_5474D8`) is compared with `0x32` (50) after taking the modulus
/// supplied with the draw. Mode 1 uses ids 4/12, every other non-zero value
/// uses 3/11. `spawn` wraps `sub_413550(0, 0, a1, id)`.
pub fn sub_413da0_choose<F, S>(mode: i32, a1: i32, a2: i32, mut draw: F, mut spawn: S) -> i32
where
    F: FnMut(i32) -> (u32, u32),
    S: FnMut(i32, i32) -> i32,
{
    let (low_id, high_id) = if mode == 1 { (4, 12) } else { (3, 11) };
    if a2 != 0 {
        let (value, modulus) = draw(100);
        if modulus != 0 && value % modulus > 0x32 && a1 != 0 {
            spawn(a1, low_id);
        }
        spawn(a1, 10)
    } else {
        let (value, modulus) = draw(100);
        if modulus != 0 && value % modulus > 0x32 {
            return spawn(a1, high_id);
        }
        let (value2, modulus2) = draw(modulus as i32);
        if modulus2 != 0 && value2 % modulus2 > 0x32 {
            spawn(a1, low_id);
        }
        spawn(a1, 13)
    }
}

/// Parameters for `sub_523FA0`, which broadcasts a row of menu entries.
pub struct Sub523fa0Inputs<'a> {
    pub active: bool,
    pub mode: i32,
    pub target: u8,
    pub range_start: i32,
    pub range_end: i32,
    pub present: &'a [bool],
    pub menu_flag: bool,
}

/// `sub_523FA0` (`0x00523FA0`): when `dword_7C4D40 != 0 && dword_7C4BEC > 1`,
/// bracket the broadcast with `sub_4FBF90(90, 34)` / `(90, 35)`, seed the
/// packet with `[15, dword_7C4D24]`, and, if `word_82650C` is set, iterate
/// `dword_7C4D48..dword_7C4D44` emitting `[15, i]` for every non-zero
/// `dword_661A88[i]`. `fill` wraps `sub_548660`, `send` wraps the
/// `sub_4FB400(0, packet, _, 0xB2)` call (the trailing size 178 is fixed).
pub fn sub_523fa0_emit<I, F, S, O>(
    inputs: &Sub523fa0Inputs<'_>,
    mut phase: I,
    mut fill: F,
    mut send: S,
    mut other: O,
) where
    I: FnMut(i32, i32),
    F: FnMut(),
    S: FnMut([u8; 2]),
    O: FnMut(),
{
    if !inputs.active || inputs.mode <= 1 {
        return;
    }
    phase(90, 34);
    fill();
    send([15, inputs.target]);
    if inputs.menu_flag {
        let mut i = inputs.range_start;
        while i < inputs.range_end {
            let present = i >= 0 && inputs.present.get(i as usize).copied().unwrap_or(false);
            if present {
                fill();
                other();
                send([15, i as u8]);
            }
            i = i.wrapping_add(1);
        }
    }
    phase(90, 35);
}

/// `sub_516AD0` (`0x00516AD0`): two-phase wait loop built from the
/// `sub_517470` (pending), `sub_517920` (reset), `sub_517360` (dispatch) and
/// `sub_517890` (pump) hooks. The first pending block returns 0 if a pump
/// reports work; the second loop returns 1 if pending reappears, or 0 after
/// the trailing dispatch. `word_82650e_is_one` ends the second loop.
pub fn sub_516ad0_sync<P, R, D, Q, S>(
    mut pending: P,
    mut reset: R,
    mut dispatch: D,
    mut pump: Q,
    mut stop_flag: S,
    word_82650e_is_one: bool,
) -> i32
where
    P: FnMut() -> bool,
    R: FnMut(),
    D: FnMut(),
    Q: FnMut() -> bool,
    S: FnMut() -> bool,
{
    if pending() {
        reset();
        dispatch();
        while pending() {
            if pump() {
                return 0;
            }
        }
    }
    reset();
    dispatch();
    loop {
        if pending() {
            return 1;
        }
        if stop_flag() {
            return 0;
        }
        if word_82650e_is_one || pump() {
            break;
        }
    }
    dispatch();
    0
}

/// `sub_429F20` (`0x00429F20`): settle loop with 128 passes of 196605 inner
/// increments, then the ordered initialisation calls. `effect` receives a
/// tag per external call: 0 `sub_54AFF0`, 1 `sub_54A8AC`, 2 `sub_420630`,
/// 3 `sub_42E750`, 4 `sub_420470`, 5 `sub_54A5F0`, 6 `sub_525180`, 7
/// `sub_430130`, 8 `sub_414640`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub429f20Output {
    pub passes: i32,
    pub inner_ticks: i32,
    pub copied_5aebfc: i32,
    pub copied_5aec00: i32,
    pub byte_5aebf1: u8,
    pub byte_5aebf2: u8,
}

pub fn sub_429f20_init<E>(
    flag_5aebf4: bool,
    flag_5cf094: bool,
    dword_5aebfc: i32,
    dword_5aec00: i32,
    v1: u8,
    mut work: impl FnMut(),
    mut effect: E,
) -> Sub429f20Output
where
    E: FnMut(i32),
{
    let mut passes = 0;
    let mut v3 = 127i32;
    loop {
        let mut i = 0i32;
        while i < 196_605 {
            i += 1;
        }
        work();
        passes += 1;
        v3 -= 1;
        if v3 < 0 {
            break;
        }
    }
    if flag_5aebf4 {
        effect(0);
        effect(1);
        effect(2);
    }
    if flag_5cf094 {
        effect(3);
    }
    effect(4);
    effect(5);
    effect(6);
    effect(7);
    effect(7);
    effect(8);
    Sub429f20Output {
        passes,
        inner_ticks: 196_605,
        copied_5aebfc: dword_5aebfc,
        copied_5aec00: dword_5aec00,
        byte_5aebf1: v1,
        byte_5aebf2: v1,
    }
}

/// Result of the menu list loader `sub_4509D0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4509d0Result {
    pub tags: Vec<i32>,
    pub active: Vec<i32>,
    pub colors: Vec<i32>,
    pub word: Vec<i32>,
    pub ids: Vec<i32>,
    pub names: Vec<String>,
    pub last_result: i32,
}

/// `sub_4509D0` (`0x004509D0`): build the `2582+i` menu rows with the fixed
/// `dword_67945C = -15041429` (`0xFF1A4AEB`) colour, sort them, then fill
/// `dword_679588[i]` and the name copy (`sub_472590`). In mode 4 the trailing
/// `sub_4510F0(..., &dword_7C4CDC)` returning zero falls back to `sub_477220`.
pub fn sub_4509d0_load<L, I, S, T>(
    count: i32,
    word_v6: i32,
    mode: i32,
    mut label: L,
    mut identifier: I,
    mut select_final: S,
    mut tail: T,
) -> Sub4509d0Result
where
    L: FnMut(i32) -> String,
    I: FnMut(i32) -> i32,
    S: FnMut() -> i32,
    T: FnMut() -> i32,
{
    let count = count.max(0) as usize;
    let tags: Vec<i32> = (0..count).map(|i| i as i32 + 2582).collect();
    let active = vec![1; count];
    let colors = vec![-15_041_429; count];
    let word = vec![word_v6; count];
    let mut ids = Vec::with_capacity(count);
    let mut names = Vec::with_capacity(count);
    for i in 0..count {
        ids.push(identifier(i as i32));
        names.push(label(i as i32));
    }
    let mut last_result = count as i32;
    if mode == 4 {
        let selected = select_final();
        last_result = if selected == 0 { tail() } else { selected };
    }
    Sub4509d0Result {
        tags,
        active,
        colors,
        word,
        ids,
        names,
        last_result,
    }
}

/// `sub_4522C0` (`0x004522C0`): if `sub_4536F0(a2, 0)` finds a slot, take
/// the next id (`v8++`), call `sub_453660`, run `sub_4512A0`, then iterate
/// `sub_4515C0`/`sub_451770`; every iterator item with `v7[11] != 0` calls
/// `sub_452380`. Returns 1 once the iteration ends, or 0 on the early guards.
pub fn sub_4522c0_build<B, N, H>(
    found: bool,
    next_id: &mut i32,
    mut begin: B,
    mut next: N,
    mut handle: H,
) -> i32
where
    B: FnMut() -> bool,
    N: FnMut() -> Option<bool>,
    H: FnMut(),
{
    if !found {
        return 0;
    }
    *next_id = next_id.wrapping_add(1);
    if !begin() {
        return 0;
    }
    while let Some(has_field) = next() {
        if has_field {
            handle();
        }
    }
    1
}

/// `sub_475370` (`0x00475370`): resolve the object's texture id with
/// `sub_473450(a1+796)`, fill with `sub_472690` and build the path with
/// `sub_471E10`. Always returns 0.
pub fn sub_475370_probe<R, F, B>(a2: i32, mut resolve: R, mut fill: F, mut build: B) -> i32
where
    R: FnMut() -> i32,
    F: FnMut(i32),
    B: FnMut(i32),
{
    let id = resolve();
    fill(id);
    build(a2);
    0
}

/// Result of `sub_465DD0` (`0x00465DD0`): three generated menu rows and the
/// selector index written to `dword_682520`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub465dd0Result {
    pub titles: Vec<String>,
    pub active: [bool; 3],
    pub first_tags: [i32; 3],
    pub name_tags: [i32; 3],
    pub mode: i32,
}

/// `sub_465DD0` (`0x00465DD0`): generate three menu rows of the form
/// `"%s %d (%s)"`. For `i+1 == v8+1` the first lookup is `i+234`; for
/// `i+1 <= v8` it is 350 with the active flag cleared; otherwise 351. The
/// row tags are `i+2633` and the active flag is set except in the `<= v8`
/// branch. The selector is 0 if row 0 is active, else 1 if row 1 is active,
/// else 2.
pub fn sub_465dd0_menu<F>(v8: i32, mut name: F) -> Sub465dd0Result
where
    F: FnMut(i32) -> String,
{
    let mut titles = Vec::with_capacity(3);
    let mut active = [false; 3];
    let mut first_tags = [0i32; 3];
    let mut name_tags = [0i32; 3];
    for i in 0..3i32 {
        let next = i + 1;
        let first = if next == v8 + 1 {
            i + 234
        } else if next <= v8 {
            350
        } else {
            351
        };
        let name_tag = if next > v8 + 1 { 351 } else { next };
        active[i as usize] = !(next <= v8 && next != v8 + 1);
        first_tags[i as usize] = first;
        name_tags[i as usize] = name_tag;
        let a = name(first);
        let b = name(name_tag);
        titles.push(format!("{} {} ({})", a, i + 1, b));
    }
    let mode = if active[0] {
        0
    } else if active[1] {
        1
    } else {
        2
    };
    Sub465dd0Result {
        titles,
        active,
        first_tags,
        name_tags,
        mode,
    }
}

/// `sub_4668E0` (`0x004668E0`): poll each device once and derive the first
/// non-zero joystick/axis flag word. `items` carries `(device, Some((x, y,
/// extra)))` or `(device, None)` for the clearing path. The gate mirrors
/// `(dword_853B24 != 0 || dword_7C4BE4 >= 2)` and `calibration_ok` mirrors
/// `sub_54CE50() == 0`. The flag bits are 4 for x<127, 8 for x>381, 1 for
/// y<127, 2 for y>127, 0x10 for non-zero extra. Only the first contribution
/// while the flag word is still zero is taken, as in the retail condition.
pub fn sub_4668e0_scan<C, K>(
    gate: bool,
    items: &[(u8, Option<(i32, i32, i32)>)],
    mut calibration_ok: C,
    mut clear_axis: K,
) -> (i32, Vec<u8>)
where
    C: FnMut(u8) -> bool,
    K: FnMut(u8) -> [i32; 8],
{
    let mut flags = 0i32;
    let mut cleared = Vec::new();
    for &(device, item) in items {
        match item {
            Some((x, y, extra)) => {
                if gate && flags == 0 && calibration_ok(device) {
                    if x >= 127 {
                        if x > 381 {
                            flags |= 8;
                        }
                    } else {
                        flags |= 4;
                    }
                    if y >= 127 {
                        if y > 127 {
                            flags |= 2;
                        }
                    } else {
                        flags |= 1;
                    }
                    if extra != 0 {
                        flags |= 0x10;
                    }
                }
            }
            None => {
                let _values = clear_axis(device);
                cleared.push(device);
            }
        }
    }
    (flags, cleared)
}

/// `sub_46F020` (`0x0046F020`): dispatch a release request. `a1 == 16`
/// releases every non-zero `dword_689448[i]` and counts releases for which
/// `sub_46F190()` is non-zero; `a1 == 17` uses the `fSwap` slot, `a1 == 18`
/// the separate `dword_689444` slot, `a1 == 19` performs the three recursive
/// calls (`v4 + v5 + v6`), and 0..=15 release the indexed slot. Returns 0
/// when the gate is closed.
pub fn sub_46f020_release<R, A, C>(
    gate: bool,
    a1: i32,
    slots: &[bool; 16],
    swap_present: bool,
    slot18_present: bool,
    mut release: R,
    mut after: A,
    mut recurse: C,
) -> i32
where
    R: FnMut(i32),
    A: FnMut() -> i32,
    C: FnMut() -> i32,
{
    if !gate {
        return 0;
    }
    if a1 == 19 {
        let v4 = recurse();
        let v5 = recurse().wrapping_add(v4);
        return recurse().wrapping_add(v5);
    }
    if a1 < 0x11 {
        if a1 == 16 {
            let mut count = 0;
            for (i, present) in slots.iter().enumerate() {
                if *present {
                    release(i as i32);
                    if after() != 0 {
                        count += 1;
                    }
                }
            }
            return count;
        }
    } else {
        if a1 <= 0x11 {
            return if swap_present {
                release(17);
                after()
            } else {
                0
            };
        }
        if a1 == 18 {
            return if slot18_present {
                release(18);
                after()
            } else {
                0
            };
        }
        if a1 > 19 {
            return 0;
        }
    }
    if a1 >= 0 && (a1 as usize) < slots.len() && slots[a1 as usize] {
        release(a1);
        after()
    } else {
        0
    }
}

/// Outcome of `sub_46F290` (`0x0046F290`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub46f290Outcome {
    /// `dword_68952C[34*dword_689DAC]`: 4 for high byte 4, 2 for high byte 6,
    /// otherwise 1.
    pub class: i32,
    /// 0 when `sub_46EF20(slot, 9)` returned zero, otherwise 1.
    pub status: i32,
}

/// `sub_46F290` (`0x0046F290`): register an object. The high byte at `a1+37`
/// selects the class word; then the callback chain create → set interface →
/// query → `sub_46EF20(slot, 9)` is run. Any failure releases the object;
/// a non-zero final result also increments `dword_689DAC`.
pub fn sub_46f290_register<C, S, Q, R, L>(
    slot: &mut i32,
    kind_hi: u8,
    mut create: C,
    mut set_interface: S,
    mut query: Q,
    mut register: R,
    mut release: L,
) -> Sub46f290Outcome
where
    C: FnMut() -> Option<i32>,
    S: FnMut(i32) -> bool,
    Q: FnMut(i32) -> bool,
    R: FnMut(i32) -> i32,
    L: FnMut(i32),
{
    let class = match kind_hi {
        4 => 4,
        6 => 2,
        _ => 1,
    };
    let Some(object) = create() else {
        return Sub46f290Outcome { class, status: 1 };
    };
    if !set_interface(object) || !query(object) {
        release(object);
        return Sub46f290Outcome { class, status: 1 };
    }
    let result = register(*slot);
    if result != 0 {
        release(object);
        *slot = slot.wrapping_add(1);
        Sub46f290Outcome { class, status: 1 }
    } else {
        Sub46f290Outcome { class, status: 0 }
    }
}

/// `sub_47CB90` (`0x0047CB90`): a state probe mirroring `sub_47C810`. Mode 1
/// queries `sub_4819F0()` against the threshold: below and zero sets mode 3
/// and, when `sub_51B210()` is non-zero, runs `sub_481E20(1)` and
/// `sub_492760`, setting the flag and returning 5; equal advances the
/// `dword_7C3C48` cycle by `(threshold + counter) % 4` and calls
/// `sub_47C7E0(4)`; `== 2` sets the flag. `sub_49EA00` always runs for mode 1
/// and mode 3. Returns `(flag, return_value)`.
pub fn sub_47cb90_probe<E, F, G, H, J>(
    mode: i32,
    status: i32,
    threshold: i32,
    cycle_counter: &mut i32,
    sub_51b210: bool,
    mut on_mode3: E,
    mut on_481e20: F,
    mut on_492760: G,
    mut on_47c7e0: H,
    mut on_49ea00: J,
) -> (bool, i32)
where
    E: FnMut(),
    F: FnMut(i32),
    G: FnMut(),
    H: FnMut(i32),
    J: FnMut(),
{
    let mut flag = false;
    let mut ret = 0;
    if mode == 1 {
        if status < threshold {
            if status == 0 {
                on_mode3();
                if sub_51b210 {
                    on_481e20(1);
                    on_492760();
                    flag = true;
                    ret = 5;
                }
            }
        } else if status <= threshold {
            *cycle_counter = (threshold + *cycle_counter) % 4;
            on_47c7e0(4);
        } else if status == 2 {
            flag = true;
        }
        on_49ea00();
    }
    if mode == 3 {
        flag = true;
        on_49ea00();
    }
    (flag, ret)
}

/// Per-player 32-sample ring used by `sub_511FA0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub511fa0Player {
    pub cursor: usize,
    pub lanes: [[u8; 32]; 4],
}

impl Default for Sub511fa0Player {
    fn default() -> Self {
        Self {
            cursor: 0,
            lanes: [[0; 32]; 4],
        }
    }
}

/// `sub_511FA0` (`0x00511FA0`): pop one four-lane sample. At cursor zero it
/// refills from `sub_512BC0` when allowed, else signals mode 3. The four
/// lane bytes at the current cursor are returned. The cursor increments;
/// when it reaches 32 it wraps to zero. The `sub_511790` playback hook runs
/// for mode 1 on this player when `play_enabled`, or for the remaining
/// stream when mode >= 2 and `special_player` (or mode 0), when
/// `play0_enabled`.
#[allow(clippy::too_many_arguments)]
pub fn sub_511fa0_pop<R, M, P>(
    state: &mut Sub511fa0Player,
    player: i32,
    refill: Option<&[[u8; 32]; 4]>,
    refill_allowed: bool,
    mode: i32,
    special_player: bool,
    play_enabled: bool,
    play0_enabled: bool,
    mut on_refill: R,
    mut on_mode3: M,
    mut on_play: P,
) -> [u8; 4]
where
    R: FnMut(),
    M: FnMut(),
    P: FnMut(i32),
{
    if state.cursor == 0 {
        if refill_allowed {
            if let Some(lanes) = refill {
                on_refill();
                state.lanes = *lanes;
            }
        } else {
            on_mode3();
        }
    }
    let index = state.cursor.min(31);
    let out = [
        state.lanes[0][index],
        state.lanes[1][index],
        state.lanes[2][index],
        state.lanes[3][index],
    ];
    state.cursor += 1;
    if (mode < 2 || !special_player) && mode != 0 {
        if mode == 1 && play_enabled {
            on_play(player);
        }
    } else if play0_enabled {
        on_play(0);
    }
    if state.cursor == 32 {
        state.cursor = 0;
    }
    out
}

/// One racer row inspected by `sub_5133E0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5133e0Item {
    /// `*(u16*)(v4 + 420)`.
    pub field420: u16,
    /// `*(i32*)(v4 + 2348)`.
    pub field2348: i32,
    /// `*(u8*)(v4 + 492)`.
    pub field492: u8,
    /// `*(i32*)(v4 + 684)`.
    pub field684: i32,
    /// `*(u8*)(v4 + 504)`.
    pub flags504: u8,
    /// `dword_8524F8[i]` (cleared when consumed).
    pub override_slot: i32,
}

/// `sub_5133E0` (`0x005133E0`): update the per-racer incident score table
/// `dword_848E98[16*slot+i]`. Only when `dword_8290A0 == 0` and the elapsed
/// window divided by 120 is below 299. The descending check order is the
/// decompiled one: 11 (`flags504&1` and `field684==3`), 10 (pending
/// override, cleared), 9 (`sub_43E1D0(field492&1) != -1`), then the
/// unconditional 8. Stores only when the new value is larger.
pub fn sub_5133e0_scan<F>(
    diff_ms: i32,
    state_zero: bool,
    items: &mut [Sub5133e0Item],
    scores: &mut [i32],
    mut sub_43e1d0: F,
) -> i32
where
    F: FnMut(u8) -> i32,
{
    if !state_zero {
        return diff_ms;
    }
    let window = if diff_ms >= 0 { diff_ms / 120 } else { 0 };
    if window >= 299 {
        return window;
    }
    for (i, item) in items.iter_mut().enumerate() {
        let value = if (item.flags504 & 1) != 0 && item.field684 == 3 {
            11
        } else if item.override_slot != 0 {
            let v = item.override_slot;
            item.override_slot = 0;
            v
        } else if sub_43e1d0(item.field492 & 1) != -1 {
            9
        } else {
            8
        };
        if i < scores.len() && value > scores[i] {
            scores[i] = value;
        }
    }
    items.len() as i32
}

/// `sub_516340` (`0x00516340`): leave-game teardown. It clears the four
/// globals, asks `sub_517470` and dispatches `sub_517360` up to twice, waits
/// while pending with `Sleep(100)`, logs `Leaving -> "<name>"` through
/// `sub_44F750`, and finishes with `sub_517980`; returns 3.
pub fn sub_516340_leave<P, K, S, L, F>(
    mut pending: P,
    mut kick: K,
    mut sleep: S,
    name: &str,
    mut log: L,
    mut finalize: F,
) -> i32
where
    P: FnMut() -> bool,
    K: FnMut(),
    S: FnMut(i32),
    L: FnMut(&str),
    F: FnMut(),
{
    if pending() {
        kick();
    }
    if pending() {
        kick();
    }
    while pending() {
        sleep(100);
    }
    log(&format!("Leaving -> \"{}\"", name));
    finalize();
    3
}

/// `sub_517070` (`0x00517070`): refresh the enabled bit of each scenario
/// row starting at `start`. The loop advances while `row_exists(i)` holds
/// and returns `35 * i` of the first missing row. When `menu_flag` is set,
/// the low bit is cleared and re-set only if `a2 != 0` and one of the eleven
/// `sub_47ED80` location checks matches; when it is clear, only the
/// `Hostonly` check can re-set it. `matches_any`/`matches_hostonly` stand in
/// for those string comparisons.
pub fn sub_517070_scan<E, C, T, M, H>(
    start: i32,
    a2: i32,
    menu_flag: bool,
    mut row_exists: E,
    mut clear_flag: C,
    mut set_flag: T,
    mut matches_any: M,
    mut matches_hostonly: H,
) -> i32
where
    E: FnMut(i32) -> bool,
    C: FnMut(i32),
    T: FnMut(i32),
    M: FnMut(i32, i32) -> bool,
    H: FnMut(i32, i32) -> bool,
{
    let mut i = start;
    loop {
        let result = 35i32.wrapping_mul(i);
        if !row_exists(i) {
            return result;
        }
        if menu_flag {
            clear_flag(i);
            if a2 != 0 && matches_any(i, a2) {
                set_flag(i);
            }
        } else if matches_hostonly(i, a2) {
            set_flag(i);
        }
        i = i.wrapping_add(1);
    }
}

/// Result of the grid loader `sub_521060`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub521060Result {
    pub grid: Vec<[bool; 128]>,
    pub row_counts: [i32; 8],
    pub index_zero: i32,
    pub state_5bf268: i32,
    pub byte_857500: bool,
}

/// `sub_521060` (`0x00521060`): when `dword_7C4BE4 <= 1`, initialise the
/// eight 128-entry grids (entries below 4 set, the rest clear), set each row
/// count to 4, reset the running index, set `dword_5BF268 = 3`, invoke
/// `sub_51CC70(None)` and clear the busy flags; otherwise set
/// `dword_5BF268 = 0` and do nothing else.
pub fn sub_521060_init<P, R, A, B>(
    low_mode: bool,
    mut on_phase: P,
    mut on_prepare: R,
    mut on_reset: A,
    mut on_second_phase: B,
) -> Sub521060Result
where
    P: FnMut(i32, i32),
    R: FnMut(),
    A: FnMut(Option<i32>),
    B: FnMut(),
{
    if !low_mode {
        return Sub521060Result {
            grid: Vec::new(),
            row_counts: [0; 8],
            index_zero: 0,
            state_5bf268: 0,
            byte_857500: false,
        };
    }
    on_phase(60, 5);
    on_prepare();
    let mut grid = Vec::with_capacity(8);
    for _ in 0..8 {
        let mut row = [false; 128];
        for (i, slot) in row.iter_mut().enumerate() {
            *slot = i < 4;
        }
        grid.push(row);
    }
    on_reset(None);
    on_second_phase();
    Sub521060Result {
        grid,
        row_counts: [4; 8],
        index_zero: 0,
        state_5bf268: 3,
        byte_857500: false,
    }
}

/// State of the single opponent-selection slot modeled by `sub_525800`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub525800State {
    /// `dword_87F318[2*a4] != 0`.
    pub used: bool,
    /// `dword_5BF2AC`.
    pub last_roll: i32,
    /// `dword_87F314[2*a4]`.
    pub score: i32,
    /// `dword_87EE4C[a4]`.
    pub selected: i32,
}

/// `sub_525800` (`0x00525800`): pick a non-repeating roll in `[0, 10)`,
/// mark the slot used, fold `a3 << 6 >> 16` clamped to 127 into the last
/// `sub_42E290` argument, optionally fire the two `sub_54ADF0(5625, 0)`
/// audio preloads (slot 0 only), call
/// `sub_42E290(dword_5CF0F8, roll, 127 * (5625 - a2) / 5625, folded)`,
/// and return the roll. Re-entering an already used slot returns `a4`.
#[allow(clippy::too_many_arguments)]
pub fn sub_525800_process<F, A, S>(
    state: &mut Sub525800State,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut roll: F,
    mut preload: A,
    mut select: S,
    preload_a: bool,
    preload_b: bool,
) -> i32
where
    F: FnMut() -> i32,
    A: FnMut(i32, i32),
    S: FnMut(i32, i32, i32, i32) -> i32,
{
    if state.used {
        return a4;
    }
    let mut value = roll();
    while value == state.last_roll {
        value = roll();
    }
    state.used = true;
    state.score = a1;
    let folded = (((a3 << 6) >> 16) as i32).min(127);
    if preload_a && a4 == 0 {
        preload(5625, 0);
    }
    if preload_b && a4 == 0 {
        preload(5625, 0);
    }
    let scale = 127 * (5625 - a2) / 5625;
    state.selected = select(0, value, scale, folded);
    state.last_roll = value;
    value
}

/// `sub_443CD0` (`0x00443CD0`): remember the value behind `dword_661A0C`,
/// call `sub_4B10B0(a3, a2, a1)`, and if the value changed run the old-value
/// cleanup path (only when `is_valid`), the new-value notification and the
/// pair hook. Returns the result of `sub_4B10B0`.
pub fn sub_443cd0_run<T, W, V, O, N, P>(
    before: T,
    after: T,
    mut work: W,
    mut is_valid: V,
    mut on_old: O,
    mut on_new: N,
    mut on_pair: P,
) -> i32
where
    T: PartialEq,
    W: FnMut() -> i32,
    V: FnMut() -> bool,
    O: FnMut(T),
    N: FnMut(T),
    P: FnMut(),
{
    let result = work();
    if before != after {
        if is_valid() {
            on_old(before);
        }
        on_new(after);
        on_pair();
    }
    result
}

/// `sub_417AE0` (`0x00417AE0`): store 1 at `a1+1672` and run the nine
/// ordered setup calls (`sub_41AFD0`, `sub_416E00`, `sub_411FE0`,
/// `sub_411E20`, `sub_411B30`, `sub_41B020`, `sub_411890`, `sub_412150`,
/// `sub_41BB10`), returning the last result. `call` receives the call index
/// 0..9.
pub fn sub_417ae0_run<C>(value: &mut i32, mut call: C) -> i32
where
    C: FnMut(usize) -> i32,
{
    *value = 1;
    let mut last = 0;
    for index in 0..9 {
        last = call(index);
    }
    last
}

/// `sub_472620` (`0x00472620`): resolve an asset id. Not found returns -1
/// with an empty output; otherwise, if `sub_472D40()` is non-zero, use
/// `fill` (`sub_472690`), else use `format!("{}Art", prefix())`. Returns 0.
pub fn sub_472620_name<R, H, F, P>(
    mut resolve: R,
    mut has_art: H,
    mut fill: F,
    mut prefix: P,
) -> (i32, String)
where
    R: FnMut() -> bool,
    H: FnMut() -> bool,
    F: FnMut() -> String,
    P: FnMut() -> String,
{
    if !resolve() {
        return (-1, String::new());
    }
    let name = if has_art() {
        fill()
    } else {
        format!("{}Art", prefix())
    };
    (0, name)
}

/// `sub_417B50` (`0x00417B50`): the sibling of `sub_417AE0`; stores 1 at
/// `a1+1672` and runs the nine ordered setup calls, with `sub_416B30` in
/// place of `sub_416E00`. Returns the final call's result.
pub fn sub_417b50_run<C>(value: &mut i32, mut call: C) -> i32
where
    C: FnMut(usize) -> i32,
{
    *value = 1;
    let mut last = 0;
    for index in 0..9 {
        last = call(index);
    }
    last
}

/// Result of `sub_465F20` (`0x00465F20`): a `"%s: %s"` summary and the
/// selected row text. The decompiled body formats the summary with
/// `sub_49F820` and writes the chosen name through `sprintf_`; in mode 2 it
/// separately tests `sub_473580` against `stricmp_`, and both arms write
/// `sub_530080(v2)` into `unk_682728`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub465f20Result {
    pub summary: String,
    pub selection: String,
    pub matched: bool,
}

pub fn sub_465f20_format(
    label: &str,
    value_text: &str,
    selected: &str,
    mode2: bool,
    equal_to_alternate: bool,
) -> Sub465f20Result {
    Sub465f20Result {
        summary: format!("{label}: {value_text}"),
        selection: selected.to_string(),
        matched: mode2 && equal_to_alternate,
    }
}

/// `sub_575B80` (`0x00575B80`): close a serial slot. If the slot is valid,
/// mark it state 4, wait for the busy flag to clear, free it, and release the
/// lock when no other users remain. An invalid slot only releases the lock.
/// The lock creation (`sub_555490`), state mark (`sub_5754D0`), wait
/// (`sub_546790`) and free (`sub_545B30`) are closure-driven.
pub fn sub_575b80_close<C, S, W, F, L>(
    valid: bool,
    other_users: bool,
    lock_missing: bool,
    mut create_lock: C,
    mut mark_state: S,
    mut wait_loop: W,
    mut free_slot: F,
    mut release_lock: L,
) -> bool
where
    C: FnMut(),
    S: FnMut(i32),
    W: FnMut(),
    F: FnMut(),
    L: FnMut(),
{
    if lock_missing {
        create_lock();
    }
    if !valid {
        if !other_users {
            release_lock();
        }
        return false;
    }
    mark_state(4);
    wait_loop();
    free_slot();
    if !other_users {
        release_lock();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 1e-4 * (1.0 + expected.abs()),
            "{actual} != {expected}"
        );
    }

    #[test]
    fn unpack_width_dispatch_matches_sub_54cb40() {
        let mut columns = Vec::new();
        let (bytes16, end) = sub_54cb40_unpack(0, 7, 1, 2, 16, |column| {
            columns.push(column);
            0x1122_3344
        });
        assert_eq!(end, 2);
        assert_eq!(columns, vec![7, 7]);
        assert_eq!(bytes16, vec![0x44, 0x33, 0x44, 0x33]);

        let (bytes24, _) = sub_54cb40_unpack(0, 7, 1, 1, 24, |_| 0x1122_3344);
        assert_eq!(bytes24, vec![0x44, 0x33, 0x00, 0x22]);
        let (bytes32, _) = sub_54cb40_unpack(0, 7, 1, 1, 32, |_| 0x1122_3344);
        assert_eq!(bytes32, vec![0x44, 0x33, 0x22, 0x11]);
        let (bytes8, _) = sub_54cb40_unpack(0, 7, 1, 1, 8, |_| 0x1122_3344);
        assert_eq!(bytes8, vec![0x44]);
        let (bytes0, _) = sub_54cb40_unpack(0, 7, 1, 2, 0, |_| 0x1122_3344);
        assert!(bytes0.is_empty());

        let mut columns = Vec::new();
        let (rows, _) = sub_54cb40_unpack(3, 5, 2, 1, 8, |column| {
            columns.push(column);
            if column == 5 {
                0xAA
            } else {
                0xBB
            }
        });
        assert_eq!(columns, vec![5, 6]);
        assert_eq!(rows, vec![0xAA, 0xBB]);
    }

    #[test]
    fn sampling_ring_rolls_over_at_32_in_sub_512d70() {
        let mut ring = Sub512d70Ring::default();
        let mut pre = Vec::new();
        let mut flushed = Vec::new();
        for i in 0..32u8 {
            let seed = [i, i.wrapping_add(1), i.wrapping_add(2), i.wrapping_add(3)];
            let snapshot = sub_512d70_push(
                &mut ring,
                2,
                9,
                seed,
                |player, arg| pre.push((player, arg)),
                |data| flushed.push(*data),
            );
            assert_eq!(snapshot.is_some(), i == 31);
        }
        assert_eq!(pre.len(), 32);
        assert!(pre.iter().all(|&entry| entry == (2, 9)));
        assert_eq!(ring.cursor, 0);
        assert_eq!(flushed.len(), 1);
        let snapshot = flushed[0];
        assert_eq!(snapshot[31], 31);
        assert_eq!(snapshot[32 + 31], 32);
        assert_eq!(snapshot[64 + 31], 33);
        assert_eq!(snapshot[96 + 31], 34);
        assert_eq!(snapshot[0], 0);
        assert_eq!(ring.lanes[0][0], 0);
        assert_eq!(ring.lanes[3][31], 34);
    }

    #[test]
    fn position_update_matches_sub_43e5d0_constants() {
        let base = Sub43e5d0Base {
            position: [100.0, 200.0, 300.0],
            basis_a: [1.0, 2.0, 3.0],
            basis_b: [4.0, 5.0, 6.0],
            basis_c: [7.0, 8.0, 9.0],
            f128: 6.0,
            f144: 4.0,
            f152: 10.0,
        };
        let p0 = sub_43e5d0_position(&base, 0.5, 0);
        assert_close(p0[0], 171.5);
        assert_close(p0[1], 283.0);
        assert_close(p0[2], 394.5);
        let p1 = sub_43e5d0_position(&base, 0.5, 1);
        assert_close(p1[0], 52.5);
        assert_close(p1[1], 147.0);
        assert_close(p1[2], 241.5);
        let p2 = sub_43e5d0_position(&base, 0.5, 2);
        assert_close(p2[0], 169.5);
        assert_close(p2[1], 279.0);
        assert_close(p2[2], 388.5);
        let p3 = sub_43e5d0_position(&base, 0.5, 3);
        assert_close(p3[0], 173.5);
        assert_close(p3[1], 287.0);
        assert_close(p3[2], 400.5);
    }

    #[test]
    fn dwell_time_update_matches_sub_43b390_constants() {
        let base = Sub43b390Inputs {
            seat_lookup_hit: true,
            seat_time: 5.0,
            global_positive: false,
            has_driver: true,
            driver_flags: 2,
            local_mode: false,
            base_time: 10.0,
            animated_time: 100.0,
        };
        assert_eq!(sub_43b390_advance(50.0, &base), 50.0);
        assert_eq!(sub_43b390_advance(200.0, &base), 103.5);

        let masked = Sub43b390Inputs {
            driver_flags: 14,
            animated_time: 500.0,
            ..base
        };
        assert_eq!(sub_43b390_advance(200.0, &masked), 13.5);
        let fallback = Sub43b390Inputs {
            seat_lookup_hit: false,
            global_positive: false,
            local_mode: true,
            ..base
        };
        assert_eq!(sub_43b390_advance(200.0, &fallback), 33.5);
        let fast = Sub43b390Inputs {
            seat_lookup_hit: false,
            global_positive: true,
            local_mode: true,
            ..base
        };
        assert_eq!(sub_43b390_advance(500.0, &fast), 133.5);
    }

    fn timer_state(countdown: i32, f128: f32) -> Sub449160State {
        Sub449160State {
            countdown,
            f128,
            f220: 100.0,
            f24: 5.0,
            f412: 0.0,
            word420: 0,
            velocity: [0.0; 3],
            has_driver: true,
            driver_flags: 2,
            flags504: 0,
            flags505: 0,
            byte1100: 0,
            bit1448: false,
            dword2048: 0,
            dword472: 0,
        }
    }

    #[test]
    fn timer_decrement_reset_and_decay_match_sub_449160() {
        let globals = Sub449160Globals {
            reset_regular: 100,
            reset_with_flag: 200,
            flag_7c4ccc: true,
        };
        let mut state = timer_state(10, 1.0);
        assert!(!sub_449160_tick(&mut state, globals));
        assert_eq!(state.countdown, 9);

        let mut reset = timer_state(0, 0.5);
        reset.flags504 = 4;
        assert!(!sub_449160_tick(&mut reset, globals));
        assert_eq!(reset.countdown, 200);
        reset.countdown = 0;
        reset.flags504 = 0;
        assert!(!sub_449160_tick(&mut reset, globals));
        assert_eq!(reset.countdown, 100);

        let mut decay = timer_state(10, 0.25);
        decay.f220 = 1.0;
        decay.velocity = [1.0, 2.0, 4.0];
        assert!(!sub_449160_tick(&mut decay, globals));
        assert_eq!(decay.countdown, 9);
        assert_close(decay.velocity[0], 0.984_375);
        assert_close(decay.velocity[1], 1.968_75);
        assert_close(decay.velocity[2], 3.9375);

        let mut despawn = timer_state(1, 1.0);
        despawn.driver_flags = 1;
        assert!(sub_449160_tick(&mut despawn, globals));
        assert_eq!(despawn.countdown, 0);
        let mut no_despawn = timer_state(1, 1.0);
        no_despawn.driver_flags = 1;
        no_despawn.flags504 = 2;
        no_despawn.bit1448 = true;
        assert!(!sub_449160_tick(&mut no_despawn, globals));
    }

    #[test]
    fn axis_terms_match_sub_449960_constants() {
        let prepared = sub_449960_prepare([4.0, 2.0, 8.0], [1.0, 2.0, 3.0], [48.0, 24.0, 96.0]);
        let expected = [
            -3.0, -2.0, 3.6, 3.0, -2.0, 3.6, 3.0, -2.0, -4.0, -3.0, -2.0, -4.0,
        ];
        for (got, want) in prepared.terms.iter().zip(expected.iter()) {
            assert_close(*got, *want);
        }
        assert_close(prepared.offsets[0], 2.0);
        assert_close(prepared.offsets[1], 2.5);
        assert_close(prepared.offsets[2], 5.0);

        let (placed, delta) = sub_449960_apply([10.0, 20.0, 30.0, 40.0], |i| {
            [i as f32, 100.0 + i as f32, -(i as f32)]
        });
        assert_eq!(placed[1], [1.0, 101.0, -1.0]);
        assert_eq!(delta[1], 81.0);
        assert_eq!(delta[3], 63.0);
    }

    #[test]
    fn reset_and_release_wrappers_match_sub_463cc0_and_sub_439d20() {
        let order = RefCell::new(Vec::new());
        let result = sub_463cc0_reset(
            || order.borrow_mut().push(1),
            || {
                order.borrow_mut().push(2);
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(*order.borrow(), vec![1, 2]);

        let mut calls = Vec::new();
        assert_eq!(
            sub_439d20_release(false, |arg| {
                calls.push(arg);
                1
            }),
            None
        );
        assert!(calls.is_empty());
        assert_eq!(
            sub_439d20_release(true, |arg| {
                calls.push(arg);
                55
            }),
            Some(55)
        );
        assert_eq!(calls, vec![0]);
    }

    #[test]
    fn probe_wrappers_match_sub_5047f8_sub_47c810_and_sub_47c980() {
        let mut called = Vec::new();
        let result = sub_5047f8_probe(
            || 1,
            || Some(9),
            |callback, arg| called.push((callback, arg)),
            || 77,
        );
        assert_eq!(result, 77);
        assert_eq!(called, vec![(9, 1)]);
        let mut get_called = false;
        assert_eq!(
            sub_5047f8_probe(
                || 0,
                || {
                    get_called = true;
                    Some(1)
                },
                |_, _| {},
                || 8
            ),
            8
        );
        assert!(!get_called);

        let mut reset = Vec::new();
        assert!(sub_47c810_probe(
            3,
            |_| 0,
            |_| false,
            || 0,
            |_| false,
            |v| reset.push(v)
        ));
        assert!(reset.is_empty());
        assert!(sub_47c810_probe(
            1,
            |_| 5,
            |v| v == 5,
            || 0,
            |_| false,
            |_| {}
        ));
        assert!(!sub_47c810_probe(
            1,
            |_| 0,
            |_| false,
            || 4,
            |v| v == 4,
            |v| reset.push(v)
        ));
        assert_eq!(reset, vec![0]);

        let mut zero = 0;
        let mut equal = 0;
        assert!(sub_47c980_probe(
            2,
            false,
            || 0,
            5,
            || zero += 1,
            || equal += 1
        ));
        assert!(sub_47c980_probe(
            3,
            true,
            || 0,
            5,
            || zero += 1,
            || equal += 1
        ));
        assert!(!sub_47c980_probe(
            1,
            true,
            || 0,
            5,
            || zero += 1,
            || equal += 1
        ));
        assert_eq!(zero, 1);
        assert!(!sub_47c980_probe(
            1,
            true,
            || 5,
            5,
            || zero += 1,
            || equal += 1
        ));
        assert_eq!(equal, 1);
        assert!(sub_47c980_probe(
            1,
            true,
            || 2,
            1,
            || zero += 1,
            || equal += 1
        ));
    }

    #[test]
    fn record_loops_match_sub_4323f0_and_sub_432560() {
        let mut destroyed = Vec::new();
        let mut colors = Vec::new();
        let records = [(10, 20), (30, 40), (50, 60)];
        let result = sub_4323f0_loop(
            2,
            &records,
            |rec, slot| destroyed.push((rec, slot)),
            |i, a, b| colors.push((i, a, b)),
        );
        assert_eq!(result, 2);
        assert_eq!(destroyed.len(), 10);
        assert_eq!(destroyed[0], (-1, 4));
        assert_eq!(colors, vec![(0, 10, 20), (1, 30, 40), (2, 50, 60)]);

        let mut destroyed = Vec::new();
        let mut colors = Vec::new();
        let result = sub_432560_loop(
            1,
            &records,
            |rec, slot| destroyed.push((rec, slot)),
            |i, a, b| colors.push((i, a, b)),
        );
        assert_eq!(result, 1);
        assert_eq!(destroyed.len(), 7);
        assert_eq!(colors, vec![(0, 10, 20), (1, 30, 40)]);
    }

    #[test]
    fn dispatch_sequence_matches_sub_5239f0() {
        let mut created = 0;
        let mut calls = Vec::new();
        let (lock, last) = sub_5239f0_sequence(
            false,
            false,
            || {
                created += 1;
                77
            },
            |a, b| {
                calls.push((a, b));
                a * 10
            },
        );
        assert_eq!(lock, 77);
        assert_eq!(created, 1);
        assert!(calls.is_empty());
        assert_eq!(last, None);

        let mut calls = Vec::new();
        let (lock, last) = sub_5239f0_sequence(
            true,
            true,
            || 1,
            |a, b| {
                calls.push((a, b));
                a * 10
            },
        );
        assert_eq!(lock, 1);
        assert_eq!(calls, vec![(26, 0), (34, 1)]);
        assert_eq!(last, Some(340));
    }

    #[test]
    fn stream_refill_matches_sub_576770_control_flow() {
        let mut state = Sub576770State {
            abort31: false,
            base5: 100,
            limit6: 10,
            loaded7: 2,
            keep40: true,
        };
        let mut refill_calls = Vec::new();
        let mut consume_calls = Vec::new();
        let mut tail_calls = Vec::new();
        let mut used = [3, 4, 0].into_iter();
        let result = sub_576770_run(
            &mut state,
            |a, b| {
                refill_calls.push((a, b));
                5
            },
            |remaining, dst| {
                consume_calls.push((remaining, dst));
                used.next().unwrap_or(0)
            },
            |a, b, c| tail_calls.push((a, b, c)),
        );
        assert_eq!(result, 0);
        assert_eq!(refill_calls, vec![(2, 102)]);
        assert_eq!(consume_calls, vec![(7, 100), (4, 103), (0, 107)]);
        assert_eq!(tail_calls, vec![(107, 100, 0)]);
        assert_eq!(state.loaded7, 0);

        let mut aborted = Sub576770State {
            abort31: true,
            base5: 40,
            limit6: 8,
            loaded7: 5,
            keep40: true,
        };
        let mut refill_calls = Vec::new();
        let mut consume_calls = Vec::new();
        let mut tail_called = false;
        sub_576770_run(
            &mut aborted,
            |a, b| {
                refill_calls.push((a, b));
                6
            },
            |remaining, dst| {
                consume_calls.push((remaining, dst));
                2
            },
            |_, _, _| tail_called = true,
        );
        assert_eq!(refill_calls, vec![(0, 40)]);
        assert_eq!(consume_calls, vec![(6, 40)]);
        assert!(!tail_called);
        assert_eq!(aborted.loaded7, 6);
    }

    #[test]
    fn random_spawn_choice_matches_sub_413da0() {
        let mut spawns = Vec::new();
        let mut draws = Vec::new();
        let result = sub_413da0_choose(
            0,
            5,
            1,
            |max| {
                draws.push(max);
                (60, 100)
            },
            |a1, id| {
                spawns.push((a1, id));
                id
            },
        );
        assert_eq!(result, 10);
        assert_eq!(draws, vec![100]);
        assert_eq!(spawns, vec![(5, 3), (5, 10)]);

        let mut spawns = Vec::new();
        let mut values = [(10u32, 100u32), (75, 100)].into_iter();
        let result = sub_413da0_choose(
            1,
            6,
            0,
            |_| values.next().unwrap(),
            |a1, id| {
                spawns.push((a1, id));
                id
            },
        );
        assert_eq!(result, 13);
        assert_eq!(spawns, vec![(6, 4), (6, 13)]);

        let result = sub_413da0_choose(1, 6, 0, |_| (51, 100), |_, id| id);
        assert_eq!(result, 12);
    }

    #[test]
    fn menu_broadcast_matches_sub_523fa0() {
        let inputs = Sub523fa0Inputs {
            active: true,
            mode: 2,
            target: 7,
            range_start: 1,
            range_end: 4,
            present: &[false, true, false, true],
            menu_flag: true,
        };
        let mut phases = Vec::new();
        let mut fills = 0;
        let mut sends = Vec::new();
        let mut others = 0;
        sub_523fa0_emit(
            &inputs,
            |a, b| phases.push((a, b)),
            || fills += 1,
            |packet| sends.push(packet),
            || others += 1,
        );
        assert_eq!(phases, vec![(90, 34), (90, 35)]);
        assert_eq!(fills, 3);
        assert_eq!(others, 2);
        assert_eq!(sends, vec![[15, 7], [15, 1], [15, 3]]);

        let inactive = Sub523fa0Inputs {
            active: false,
            ..inputs
        };
        let mut phases = Vec::new();
        sub_523fa0_emit(&inactive, |a, b| phases.push((a, b)), || {}, |_| {}, || {});
        assert!(phases.is_empty());
    }

    #[test]
    fn sync_loop_matches_sub_516ad0() {
        let mut pending_values = [true, false, false].into_iter();
        let mut reset = 0;
        let mut dispatch = 0;
        let mut pump = 0;
        let result = sub_516ad0_sync(
            || pending_values.next().unwrap_or(false),
            || reset += 1,
            || dispatch += 1,
            || {
                pump += 1;
                true
            },
            || false,
            false,
        );
        assert_eq!(result, 0);
        assert_eq!(reset, 2);
        assert_eq!(dispatch, 3);
        assert_eq!(pump, 1);

        let mut pending_calls = 0;
        let result = sub_516ad0_sync(
            || {
                pending_calls += 1;
                pending_calls == 2
            },
            || {},
            || {},
            || false,
            || false,
            false,
        );
        assert_eq!(result, 1);
        assert_eq!(pending_calls, 2);

        let calls = RefCell::new(Vec::new());
        let result = sub_516ad0_sync(
            || false,
            || calls.borrow_mut().push("reset"),
            || calls.borrow_mut().push("dispatch"),
            || {
                calls.borrow_mut().push("pump");
                true
            },
            || false,
            false,
        );
        assert_eq!(result, 0);
        assert_eq!(
            *calls.borrow(),
            vec!["reset", "dispatch", "pump", "dispatch"]
        );
    }

    #[test]
    fn init_sequence_matches_sub_429f20() {
        let mut work = 0;
        let mut effects = Vec::new();
        let out = sub_429f20_init(
            true,
            true,
            11,
            22,
            7,
            || work += 1,
            |code| effects.push(code),
        );
        assert_eq!(out.passes, 128);
        assert_eq!(work, 128);
        assert_eq!(effects, vec![0, 1, 2, 3, 4, 5, 6, 7, 7, 8]);
        assert_eq!(out.copied_5aebfc, 11);
        assert_eq!(out.copied_5aec00, 22);
        assert_eq!(out.byte_5aebf1, 7);
        assert_eq!(out.byte_5aebf2, 7);

        let mut effects = Vec::new();
        sub_429f20_init(false, false, 0, 0, 0, || {}, |code| effects.push(code));
        assert_eq!(effects, vec![4, 5, 6, 7, 7, 8]);
    }

    #[test]
    fn menu_load_matches_sub_4509d0() {
        let mut tail_called = false;
        let out = sub_4509d0_load(
            2,
            77,
            0,
            |i| format!("n{i}"),
            |i| 10 + i * 5,
            || 0,
            || {
                tail_called = true;
                0
            },
        );
        assert_eq!(out.tags, vec![2582, 2583]);
        assert_eq!(out.active, vec![1, 1]);
        assert_eq!(out.colors, vec![-15_041_429, -15_041_429]);
        assert_eq!(out.word, vec![77, 77]);
        assert_eq!(out.ids, vec![10, 15]);
        assert_eq!(out.names, vec!["n0", "n1"]);
        assert_eq!(out.last_result, 2);
        assert!(!tail_called);

        let out = sub_4509d0_load(1, 0, 4, |_| String::new(), |_| 0, || 0, || 99);
        assert_eq!(out.last_result, 99);
        let out = sub_4509d0_load(1, 0, 4, |_| String::new(), |_| 0, || 5, || 99);
        assert_eq!(out.last_result, 5);
    }

    #[test]
    fn build_fallback_wrappers_match_sub_4522c0_sub_475370_sub_472620() {
        let mut next_id = 7;
        let mut begin = 0;
        let mut handled = 0;
        let mut items = [Some(false), Some(true), None::<bool>].into_iter();
        assert_eq!(
            sub_4522c0_build(
                false,
                &mut next_id,
                || {
                    begin += 1;
                    true
                },
                || items.next().flatten(),
                || handled += 1
            ),
            0
        );
        assert_eq!(next_id, 7);
        assert_eq!(begin, 0);
        let mut items = [Some(false), Some(true), None::<bool>].into_iter();
        assert_eq!(
            sub_4522c0_build(
                true,
                &mut next_id,
                || {
                    begin += 1;
                    true
                },
                || items.next().flatten(),
                || handled += 1
            ),
            1
        );
        assert_eq!(next_id, 8);
        assert_eq!(begin, 1);
        assert_eq!(handled, 1);

        let mut filled = Vec::new();
        let mut built = Vec::new();
        assert_eq!(
            sub_475370_probe(9, || 42, |id| filled.push(id), |a2| built.push(a2)),
            0
        );
        assert_eq!(filled, vec![42]);
        assert_eq!(built, vec![9]);

        assert_eq!(
            sub_472620_name(|| false, || true, || "unused".into(), || "unused".into()),
            (-1, String::new())
        );
        assert_eq!(
            sub_472620_name(|| true, || false, || "unused".into(), || "foo".into()),
            (0, "fooArt".into())
        );
        assert_eq!(
            sub_472620_name(|| true, || true, || "bar".into(), || "unused".into()),
            (0, "bar".into())
        );
    }

    #[test]
    fn menu_names_match_sub_465dd0() {
        let out = sub_465dd0_menu(1, |t| format!("n{t}"));
        assert_eq!(out.active, [false, true, true]);
        assert_eq!(out.first_tags, [350, 235, 351]);
        assert_eq!(out.name_tags, [1, 2, 351]);
        assert_eq!(
            out.titles,
            vec!["n350 1 (n1)", "n235 2 (n2)", "n351 3 (n351)"]
        );
        assert_eq!(out.mode, 1);
    }

    #[test]
    fn controller_scan_matches_sub_4668e0() {
        let items = [(0, Some((0, 0, 0))), (1, Some((400, 128, 1))), (7, None)];
        let mut calibration_calls = Vec::new();
        let mut cleared = Vec::new();
        let (flags, cleared_devices) = sub_4668e0_scan(
            true,
            &items,
            |device| {
                calibration_calls.push(device);
                true
            },
            |device| {
                cleared.push(device);
                [127; 8]
            },
        );
        assert_eq!(flags, 5);
        assert_eq!(calibration_calls, vec![0]);
        assert_eq!(cleared, vec![7]);
        assert_eq!(cleared_devices, vec![7]);

        let (flags, _) = sub_4668e0_scan(true, &[(0, Some((400, 128, 1)))], |_| true, |_| [0; 8]);
        assert_eq!(flags, 0x1A);
    }

    #[test]
    fn release_dispatch_matches_sub_46f020() {
        let slots = [
            true, false, true, false, false, true, false, false, false, false, false, false, false,
            false, false, false,
        ];
        let mut released = Vec::new();
        let result = sub_46f020_release(
            true,
            16,
            &slots,
            false,
            false,
            |id| released.push(id),
            || 1,
            || 0,
        );
        assert_eq!(result, 3);
        assert_eq!(released, vec![0, 2, 5]);
        assert_eq!(
            sub_46f020_release(false, 16, &slots, true, true, |_| {}, || 1, || 1),
            0
        );
        let mut released = Vec::new();
        assert_eq!(
            sub_46f020_release(
                true,
                17,
                &slots,
                true,
                false,
                |id| released.push(id),
                || 4,
                || 0
            ),
            4
        );
        assert_eq!(released, vec![17]);
        assert_eq!(
            sub_46f020_release(true, 19, &slots, false, false, |_| {}, || 0, || 1),
            3
        );
        assert_eq!(
            sub_46f020_release(true, 18, &slots, false, false, |_| {}, || 1, || 0),
            0
        );
    }

    #[test]
    fn registration_classes_match_sub_46f290() {
        for (kind, class) in [(4u8, 4), (6, 2), (9, 1)] {
            let mut slot = 5;
            let outcome =
                sub_46f290_register(&mut slot, kind, || None, |_| true, |_| true, |_| 0, |_| {});
            assert_eq!(outcome, Sub46f290Outcome { class, status: 1 });
        }
        let mut slot = 5;
        let mut released = Vec::new();
        let mut registered = Vec::new();
        let outcome = sub_46f290_register(
            &mut slot,
            4,
            || Some(77),
            |_| true,
            |_| true,
            |s| {
                registered.push(s);
                0
            },
            |o| released.push(o),
        );
        assert_eq!(
            outcome,
            Sub46f290Outcome {
                class: 4,
                status: 0
            }
        );
        assert_eq!(slot, 5);
        assert!(released.is_empty());
        assert_eq!(registered, vec![5]);

        let mut slot = 5;
        let mut released = Vec::new();
        let outcome = sub_46f290_register(
            &mut slot,
            6,
            || Some(77),
            |_| true,
            |_| true,
            |_| 3,
            |o| released.push(o),
        );
        assert_eq!(
            outcome,
            Sub46f290Outcome {
                class: 2,
                status: 1
            }
        );
        assert_eq!(slot, 6);
        assert_eq!(released, vec![77]);

        let mut slot = 5;
        let mut released = Vec::new();
        let outcome = sub_46f290_register(
            &mut slot,
            1,
            || Some(88),
            |_| false,
            |_| true,
            |_| 0,
            |o| released.push(o),
        );
        assert_eq!(
            outcome,
            Sub46f290Outcome {
                class: 1,
                status: 1
            }
        );
        assert_eq!(released, vec![88]);
    }

    #[test]
    fn state_probe_matches_sub_47cb90() {
        let mut cycle = 3;
        let events = RefCell::new(Vec::new());
        let (flag, ret) = sub_47cb90_probe(
            1,
            0,
            10,
            &mut cycle,
            true,
            || events.borrow_mut().push("mode3"),
            |v| {
                events
                    .borrow_mut()
                    .push(if v == 1 { "481e20" } else { "other" })
            },
            || events.borrow_mut().push("492760"),
            |v| {
                events
                    .borrow_mut()
                    .push(if v == 4 { "47c7e0" } else { "other" })
            },
            || events.borrow_mut().push("49ea00"),
        );
        assert!(flag);
        assert_eq!(ret, 5);
        assert_eq!(cycle, 3);
        assert_eq!(
            *events.borrow(),
            vec!["mode3", "481e20", "492760", "49ea00"]
        );

        let mut cycle = 3;
        let (flag, ret) = sub_47cb90_probe(
            1,
            10,
            10,
            &mut cycle,
            true,
            || {},
            |_| {},
            || {},
            |v| assert_eq!(v, 4),
            || {},
        );
        assert!(!flag);
        assert_eq!(ret, 0);
        assert_eq!(cycle, 1);
        assert!(sub_47cb90_probe(3, 0, 0, &mut 0, false, || {}, |_| {}, || {}, |_| {}, || {}).0);
        assert!(sub_47cb90_probe(1, 2, 1, &mut 0, false, || {}, |_| {}, || {}, |_| {}, || {}).0);
    }

    #[test]
    fn lane_pop_matches_sub_511fa0() {
        let mut lanes = [[0u8; 32]; 4];
        for lane in 0..4 {
            for i in 0..32 {
                lanes[lane][i] = (lane * 50 + i) as u8;
            }
        }
        let mut player = Sub511fa0Player::default();
        let mut refills = 0;
        let mut mode3 = 0;
        let mut plays = Vec::new();
        let first = sub_511fa0_pop(
            &mut player,
            3,
            Some(&lanes),
            true,
            0,
            false,
            true,
            true,
            || refills += 1,
            || mode3 += 1,
            |id| plays.push(id),
        );
        assert_eq!(first, [0, 50, 100, 150]);
        assert_eq!(refills, 1);
        assert_eq!(mode3, 0);
        assert_eq!(plays, vec![0]);
        assert_eq!(player.cursor, 1);
        for i in 1..32usize {
            let out = sub_511fa0_pop(
                &mut player,
                3,
                Some(&lanes),
                true,
                0,
                false,
                true,
                false,
                || refills += 1,
                || mode3 += 1,
                |id| plays.push(id),
            );
            assert_eq!(
                out,
                [(i) as u8, (50 + i) as u8, (100 + i) as u8, (150 + i) as u8]
            );
        }
        assert_eq!(player.cursor, 0);
        assert_eq!(refills, 1);

        let mut empty = Sub511fa0Player::default();
        let out = sub_511fa0_pop(
            &mut empty,
            1,
            None,
            false,
            1,
            true,
            true,
            false,
            || {},
            || mode3 += 1,
            |id| plays.push(id),
        );
        assert_eq!(out, [0, 0, 0, 0]);
        assert_eq!(mode3, 1);
    }

    #[test]
    fn incident_scan_matches_sub_5133e0() {
        let mut items = [
            Sub5133e0Item {
                override_slot: 5,
                ..Sub5133e0Item::default()
            },
            Sub5133e0Item {
                flags504: 1,
                field684: 3,
                ..Sub5133e0Item::default()
            },
            Sub5133e0Item {
                field492: 1,
                ..Sub5133e0Item::default()
            },
            Sub5133e0Item::default(),
        ];
        let mut scores = [0i32; 4];
        let result = sub_5133e0_scan(240, true, &mut items, &mut scores, |bit| {
            if bit == 1 {
                7
            } else {
                -1
            }
        });
        assert_eq!(result, 4);
        assert_eq!(scores, [5, 11, 9, 8]);
        assert_eq!(items[0].override_slot, 0);
        assert_eq!(items[1].override_slot, 0);

        let mut scores2 = [0i32; 4];
        assert_eq!(
            sub_5133e0_scan(240, false, &mut items, &mut scores2, |_| -1),
            240
        );
        assert_eq!(scores2, [0; 4]);
        assert_eq!(
            sub_5133e0_scan(35_880, true, &mut items, &mut scores2, |_| -1),
            299
        );
        assert_eq!(scores2, [0; 4]);
    }

    #[test]
    fn leave_sequence_matches_sub_516340() {
        let mut pending = [true, true, true, false].into_iter();
        let mut kicks = 0;
        let mut sleeps = Vec::new();
        let mut logs = Vec::new();
        let mut finalize = 0;
        let result = sub_516340_leave(
            || pending.next().unwrap_or(false),
            || kicks += 1,
            |ms| sleeps.push(ms),
            "UK",
            |line| logs.push(line.to_string()),
            || finalize += 1,
        );
        assert_eq!(result, 3);
        assert_eq!(kicks, 2);
        assert_eq!(sleeps, vec![100]);
        assert_eq!(finalize, 1);
        assert_eq!(logs, vec!["Leaving -> \"UK\""]);
    }

    #[test]
    fn scenario_flag_scan_matches_sub_517070() {
        let mut cleared = Vec::new();
        let mut set = Vec::new();
        let result = sub_517070_scan(
            5,
            1,
            true,
            |i| i < 7,
            |i| cleared.push(i),
            |i| set.push(i),
            |i, _| i == 5,
            |_, _| false,
        );
        assert_eq!(result, 245);
        assert_eq!(cleared, vec![5, 6]);
        assert_eq!(set, vec![5]);

        let mut cleared = Vec::new();
        let mut set = Vec::new();
        let result = sub_517070_scan(
            2,
            3,
            false,
            |i| i < 4,
            |i| cleared.push(i),
            |i| set.push(i),
            |_, _| false,
            |i, a2| i == 2 && a2 == 3,
        );
        assert_eq!(result, 140);
        assert!(cleared.is_empty());
        assert_eq!(set, vec![2]);
    }

    #[test]
    fn grid_loader_matches_sub_521060() {
        let mut phase = Vec::new();
        let mut prepared = 0;
        let mut resets = Vec::new();
        let mut second = 0;
        let out = sub_521060_init(
            true,
            |a, b| phase.push((a, b)),
            || prepared += 1,
            |v| resets.push(v),
            || second += 1,
        );
        assert_eq!(phase, vec![(60, 5)]);
        assert_eq!(prepared, 1);
        assert_eq!(resets, vec![None]);
        assert_eq!(second, 1);
        assert_eq!(out.grid.len(), 8);
        assert!(out
            .grid
            .iter()
            .all(|row| row[0] && row[3] && !row[4] && !row[127]));
        assert_eq!(out.row_counts, [4; 8]);
        assert_eq!(out.index_zero, 0);
        assert_eq!(out.state_5bf268, 3);
        assert!(!out.byte_857500);

        let out = sub_521060_init(false, |_, _| {}, || {}, |_| {}, || {});
        assert!(out.grid.is_empty());
        assert_eq!(out.state_5bf268, 0);
    }

    #[test]
    fn opponent_selection_matches_sub_525800() {
        let mut state = Sub525800State {
            last_roll: 3,
            ..Sub525800State::default()
        };
        let mut rolls = [3, 3, 7].into_iter();
        let mut preloads = Vec::new();
        let mut select_args = Vec::new();
        let result = sub_525800_process(
            &mut state,
            55,
            1125,
            2048,
            0,
            || rolls.next().unwrap(),
            |a, b| preloads.push((a, b)),
            |a, b, c, d| {
                select_args.push((a, b, c, d));
                900
            },
            true,
            true,
        );
        assert_eq!(result, 7);
        assert_eq!(preloads, vec![(5625, 0), (5625, 0)]);
        assert_eq!(select_args, vec![(0, 7, 101, 2)]);
        assert!(state.used);
        assert_eq!(state.last_roll, 7);
        assert_eq!(state.score, 55);
        assert_eq!(state.selected, 900);
        let mut roll_called = false;
        let result = sub_525800_process(
            &mut state,
            1,
            0,
            0,
            123,
            || {
                roll_called = true;
                0
            },
            |_, _| {},
            |_, _, _, _| 0,
            false,
            false,
        );
        assert_eq!(result, 123);
        assert!(!roll_called);
    }

    #[test]
    fn selection_hook_matches_sub_443cd0() {
        let events = RefCell::new(Vec::new());
        let result = sub_443cd0_run(
            5,
            6,
            || {
                events.borrow_mut().push("work");
                88
            },
            || true,
            |old| {
                events
                    .borrow_mut()
                    .push(if old == 5 { "old" } else { "bad" })
            },
            |_new| events.borrow_mut().push("new"),
            || events.borrow_mut().push("pair"),
        );
        assert_eq!(result, 88);
        assert_eq!(*events.borrow(), vec!["work", "old", "new", "pair"]);

        let events = RefCell::new(Vec::new());
        let result = sub_443cd0_run(
            5,
            5,
            || {
                events.borrow_mut().push("work");
                9
            },
            || true,
            |_| events.borrow_mut().push("old"),
            |_| events.borrow_mut().push("new"),
            || events.borrow_mut().push("pair"),
        );
        assert_eq!(result, 9);
        assert_eq!(*events.borrow(), vec!["work"]);
    }

    #[test]
    fn setup_dispatch_matches_sub_417ae0_and_sub_417b50() {
        let mut value = 0;
        let mut indices = Vec::new();
        let result = sub_417ae0_run(&mut value, |index| {
            indices.push(index);
            ((index + 1) * 10) as i32
        });
        assert_eq!(value, 1);
        assert_eq!(indices, (0..9).collect::<Vec<_>>());
        assert_eq!(result, 90);

        let mut value = 0;
        let mut indices = Vec::new();
        let result = sub_417b50_run(&mut value, |index| {
            indices.push(index);
            index as i32
        });
        assert_eq!(value, 1);
        assert_eq!(indices, (0..9).collect::<Vec<_>>());
        assert_eq!(result, 8);
    }

    #[test]
    fn format_and_close_helpers_match_sub_465f20_and_sub_575b80() {
        let out = sub_465f20_format("frontend", "42", "Track UK", true, true);
        assert_eq!(out.summary, "frontend: 42");
        assert_eq!(out.selection, "Track UK");
        assert!(out.matched);
        let out = sub_465f20_format("frontend", "7", "Track US", false, true);
        assert_eq!(out.summary, "frontend: 7");
        assert_eq!(out.selection, "Track US");
        assert!(!out.matched);

        let events = std::cell::RefCell::new(Vec::new());
        let result = sub_575b80_close(
            true,
            false,
            true,
            || events.borrow_mut().push("create"),
            |state| {
                events
                    .borrow_mut()
                    .push(if state == 4 { "mark4" } else { "bad" })
            },
            || events.borrow_mut().push("wait"),
            || events.borrow_mut().push("free"),
            || events.borrow_mut().push("release"),
        );
        assert!(result);
        assert_eq!(
            *events.borrow(),
            vec!["create", "mark4", "wait", "free", "release"]
        );

        let events = std::cell::RefCell::new(Vec::new());
        let result = sub_575b80_close(
            false,
            true,
            false,
            || events.borrow_mut().push("create"),
            |_| events.borrow_mut().push("mark"),
            || events.borrow_mut().push("wait"),
            || events.borrow_mut().push("free"),
            || events.borrow_mut().push("release"),
        );
        assert!(!result);
        assert!(events.borrow().is_empty());
    }
}
