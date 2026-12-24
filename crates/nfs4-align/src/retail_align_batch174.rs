//! Alignment batch 174: retail 4.50 functions in `0x00480000..0x00500000`.
//!
//! Every function below restates one `re/decompiled/all/*.c` body as safe
//! Rust.  Tests pin the Hex-Rays constants, the structure offsets and, where
//! the state is present in `build/rdc/pairfinal.full.bin`, the captured
//! values.  Functions whose retail body forwards to engine services take
//! those services as closures, so the argument order and return values can be
//! asserted without linking the original globals.
#![allow(dead_code)]

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let chunk = bytes.get(offset..end)?;
    Some(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
}

fn read_i32_le(bytes: &[u8], offset: usize) -> Option<i32> {
    read_u32_le(bytes, offset).map(|value| value as i32)
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let chunk = bytes.get(offset..end)?;
    Some(u16::from_le_bytes([chunk[0], chunk[1]]))
}

// ---------------------------------------------------------------------------
// Speed / display setters (0x49D...)
// ---------------------------------------------------------------------------

/// `sub_49DD00`: with `dword_729284 != 0` pick one of three display scale
/// factors (`flt_7CB078` = 2.25, `flt_7CB074` = 2.7, `flt_7CB06C` = 4.5) from
/// the f32 input and pass its **bit pattern** to `sub_52F950`.  Otherwise
/// call `sub_49DC90(value)` then `sub_49DC10(bits)`.
///
/// The low threshold is the double `dbl_597945 = 0.6`; the f32 nearest 0.6 is
/// slightly larger, so exactly `0.6f32` takes the 2.7 branch.
pub fn sub_49dd00_update_speed_setting(
    a1_bits: u32,
    fast_mode: bool,
    mut on_slow_a: impl FnMut(f32),
    mut on_slow_b: impl FnMut(u32),
    mut on_fast: impl FnMut(u32),
) {
    let value = f32::from_bits(a1_bits);
    if fast_mode {
        let chosen = if value < 1.0 {
            if f64::from(value) < 0.6 {
                0x4010_0000
            } else {
                0x402c_cccd
            }
        } else {
            0x4090_0000
        };
        on_fast(chosen);
    } else {
        on_slow_a(value);
        on_slow_b(a1_bits);
    }
}

/// `sub_49DBA0`: save `dword_5C3998`, temporarily store 16, call
/// `sub_552550` when `dword_729284 == 0`, restore the saved value and return
/// it.  The f32 argument is unused by the retail body.
pub fn sub_49dba0_force_dpi_16(
    stored: &mut u32,
    dword_729284: i32,
    mut on_zero_mode: impl FnMut(),
) -> u32 {
    let saved = *stored;
    *stored = 16;
    if dword_729284 == 0 {
        on_zero_mode();
    }
    *stored = saved;
    saved
}

/// `sub_49DC90`: byte-for-byte the same body as `sub_49DBA0`.
pub fn sub_49dc90_force_dpi_16(
    stored: &mut u32,
    dword_729284: i32,
    mut on_zero_mode: impl FnMut(),
) -> u32 {
    let saved = *stored;
    *stored = 16;
    if dword_729284 == 0 {
        on_zero_mode();
    }
    *stored = saved;
    saved
}

// ---------------------------------------------------------------------------
// Small forwarding helpers and registry (0x4A1... / 0x4A4... / 0x4F2...)
// ---------------------------------------------------------------------------

/// `sub_4A1EE0`: forward three signed fields shifted right by 16 bits to
/// `sub_4A1BB0`: `read_i32(a1 + 10) >> 16`, `read_i32(a1 + 12) >> 16` and
/// `read_i32(a1 + 102) >> 16`.  Always returns 0.
pub fn sub_4a1ee0_forward_fields(bytes: &[u8], mut call: impl FnMut(i32, i32, i32)) -> i32 {
    let first = read_i32_le(bytes, 10).unwrap_or(0) >> 16;
    let second = read_i32_le(bytes, 12).unwrap_or(0) >> 16;
    let third = read_i32_le(bytes, 102).unwrap_or(0) >> 16;
    call(first, second, third);
    0
}

fn copy_until_nul(bytes: &[u8]) -> Vec<u8> {
    match bytes.iter().position(|&byte| byte == 0) {
        Some(end) => bytes[..end].to_vec(),
        None => bytes.to_vec(),
    }
}

fn car_label_index(a1: Option<&[u8]>) -> Option<u32> {
    a1.and_then(|bytes| read_u32_le(bytes, 488))
}

fn car_label_lookup_offset(index: u32) -> Option<usize> {
    28usize.checked_mul(index as usize)?.checked_add(5)
}

/// `sub_4A4F40`: copy the NUL-terminated label reached through
/// `sub_472590(*(u32*)(unk_7C4D64 + 4*(28*index + 5)))` into `a2`; for a null
/// object pointer the output is just the empty string.
pub fn sub_4a4f40_copy_label(
    a1: Option<&[u8]>,
    table: &[u32],
    lookup: impl FnOnce(u32) -> Vec<u8>,
) -> Vec<u8> {
    let Some(index) = car_label_index(a1) else {
        return Vec::new();
    };
    let value = car_label_lookup_offset(index)
        .and_then(|offset| table.get(offset).copied())
        .unwrap_or(0);
    copy_until_nul(&lookup(value))
}

/// `sub_4A4FB0`: identical to `sub_4A4F40` except the lookup is
/// `sub_473580(value, 0)`.
pub fn sub_4a4fb0_copy_label_selector_zero(
    a1: Option<&[u8]>,
    table: &[u32],
    lookup: impl FnOnce(u32, bool) -> Vec<u8>,
) -> Vec<u8> {
    let Some(index) = car_label_index(a1) else {
        return Vec::new();
    };
    let value = car_label_lookup_offset(index)
        .and_then(|offset| table.get(offset).copied())
        .unwrap_or(0);
    copy_until_nul(&lookup(value, false))
}

/// `sub_4A5020`: identical to `sub_4A4F40` except the lookup is
/// `sub_473580(value, 1)`.
pub fn sub_4a5020_copy_label_selector_one(
    a1: Option<&[u8]>,
    table: &[u32],
    lookup: impl FnOnce(u32, bool) -> Vec<u8>,
) -> Vec<u8> {
    let Some(index) = car_label_index(a1) else {
        return Vec::new();
    };
    let value = car_label_lookup_offset(index)
        .and_then(|offset| table.get(offset).copied())
        .unwrap_or(0);
    copy_until_nul(&lookup(value, true))
}

/// Mutable view of the retail global block used by `sub_4F2A20`
/// (`dword_823F3A` high half = count, `word_823F3C` = registration counter,
/// `unk_823F40` = 64-byte name records, `dword_823F5C` = four dwords per
/// record).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RetailNameRegistry {
    pub count_hi: i32,
    pub registrations: u16,
    pub names: Vec<Vec<u8>>,
    pub ids: Vec<[u32; 4]>,
    pub payloads: Vec<Vec<u8>>,
}

/// `sub_4F2A20`: reject when the high word of `unk_823F3A` is >= 20; scan
/// existing records with `sub_5572A0` (nonzero means duplicate, return 1);
/// otherwise copy the NUL-terminated name, four `u32` id values from
/// `a2[32..36]`, 20 bytes of `a1`, increment `word_823F3C` and return 1.
pub fn sub_4f2a20_register(
    state: &mut RetailNameRegistry,
    a1: &[u8],
    a2: &[u8],
    mut duplicate: impl FnMut(&[u8]) -> bool,
) -> i32 {
    if state.count_hi >= 20 {
        return 0;
    }
    for _ in 0..state.count_hi.max(0) {
        if duplicate(a1) {
            return 1;
        }
    }
    let name_len = a2
        .iter()
        .position(|&byte| byte == 0)
        .map_or(a2.len(), |end| end + 1)
        .min(64);
    state.names.push(a2[..name_len].to_vec());
    let mut id = [0u32; 4];
    for (slot, value) in id.iter_mut().enumerate() {
        *value = u32::from(a2.get(32 + slot).copied().unwrap_or(0));
    }
    state.ids.push(id);
    state.payloads.push(a1.iter().take(20).copied().collect());
    state.registrations = state.registrations.wrapping_add(1);
    1
}

// ---------------------------------------------------------------------------
// Row copying, random scaling and screen/quality logic
// ---------------------------------------------------------------------------

/// `sub_4CEAC0`: strided row copy loop.  The first row index is
/// `a5 + a8*a6`; after the first pass `i` becomes `a8`.  `a2` is advanced by
/// `4*i` before the `--a10 == -1` break; `sub_548660(a3, a2)` is called for
/// each non-final iteration.  `a1`, `a4` only feed the dead `v12` accumulator
/// and `a9` is unused.  Returns the final `4*i`.
pub fn sub_4ceac0_copy_rows(
    _a1: i32,
    mut a2: i32,
    a3: i32,
    _a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    _a9: i32,
    mut a10: i32,
    mut copy: impl FnMut(i32, i32),
) -> i32 {
    let mut i = a5.wrapping_add(a8.wrapping_mul(a6));
    loop {
        let result = i.wrapping_mul(4);
        a2 = a2.wrapping_add(result);
        a10 -= 1;
        if a10 == -1 {
            return result;
        }
        copy(a3, a2);
        let _ = a7;
        i = a8;
    }
}

/// `sub_4E7AD0`: scale four 2D vectors in place by two independent factors.
/// `seed_x` stands for the dword `v10`, `seed_y` for `v11[0]`; the factors are
/// `(double)seed * f32_constant` truncated to f32, with constants
/// `flt_59A0C6 = 0x3ACCCCCD` and `flt_59A0CA = 0x3B088889`.
pub fn sub_4e7ad0_scale_quads(
    a1: &mut [f32; 2],
    a2: &mut [f32; 2],
    a3: &mut [f32; 2],
    a4: &mut [f32; 2],
    seed_x: i32,
    seed_y: i32,
) -> [f32; 2] {
    let scale_x = ((seed_x as f64) * f64::from(f32::from_bits(0x3acc_cccd))) as f32;
    let scale_y = ((seed_y as f64) * f64::from(f32::from_bits(0x3b08_8889))) as f32;
    for vector in [&mut *a1, &mut *a2, &mut *a4, &mut *a3] {
        vector[0] *= scale_x;
        vector[1] *= scale_y;
    }
    *a3
}

/// `sub_4E8E20`: drain the `sub_52E0F0` queue; each nonzero result triggers
/// `sub_52E200()` and the loop stops at the first zero result, which is
/// returned.
pub fn sub_4e8e20_drain(mut next: impl FnMut() -> i32, mut release: impl FnMut()) -> i32 {
    loop {
        let result = next();
        if result == 0 {
            return 0;
        }
        release();
    }
}

/// `sub_4E8E50`: three accepted magic dwords, in decompiled order:
/// 1833189709 (`0x6D44414D`), 1698971981 (`0x6544414D`) and 1799635277
/// (`0x6B44414D`).  Non-matching items are released with `sub_52E200`; on a
/// match `dword_821548` is incremented.  A null probe ends the scan.
pub fn sub_4e8e50_take_magic(
    mut next: impl FnMut() -> Option<u32>,
    mut discard: impl FnMut(),
    mut exhausted: impl FnMut() -> bool,
) -> (Option<u32>, u32) {
    const MAGICS: [u32; 3] = [1_833_189_709, 1_698_971_981, 1_799_635_277];
    loop {
        if let Some(word) = next() {
            if MAGICS.contains(&word) {
                return (Some(word), 1);
            }
            discard();
        }
        if exhausted() {
            return (None, 0);
        }
    }
}

/// `sub_4EA890`: `dword_826518 != 0`, at least two entries in the high word
/// of `dword_826566`, and every `sub_4FBBA0()` slot from 1..count must be
/// nonnegative and have a nonzero byte at `byte_8215A4 + 60*slot`.
pub fn sub_4ea890_players_ready(
    dword_826518: i32,
    dword_826566: u32,
    mut next_slot: impl FnMut() -> i32,
    present: &[u8],
) -> i32 {
    if dword_826518 == 0 {
        return 0;
    }
    let count = (dword_826566 >> 16) as i32;
    if count < 2 {
        return 0;
    }
    for _ in 1..count {
        let slot = next_slot();
        if slot == -1 {
            return 0;
        }
        let index = (slot as usize).wrapping_mul(60);
        if present.get(index).copied().unwrap_or(0) == 0 {
            return 0;
        }
    }
    1
}

fn sub_4ef440_cost<F: FnMut(i32, i32) -> i32>(
    entries: &[(i32, i32)],
    quality: i32,
    estimate: &mut F,
) -> i32 {
    let mut total = 0i32;
    for &(first, _) in entries {
        let v = estimate(first, quality);
        total = total.wrapping_add(2i32.wrapping_mul(v).wrapping_mul(v));
    }
    total
}

/// `sub_4EF440`: cost `sum(2*v*v)` with `v = sub_4EEBA0(first, quality)`.
/// While the cost exceeds `dword_5BCFC8` (pairfinal and PE: 131072), halve
/// the quality with an arithmetic shift and recompute.  Each table entry is
/// `(first, second)` and the retail walk advances by
/// `first*second + 2` ints; only `first` feeds the estimator.
pub fn sub_4ef440_halve_quality(
    entries: &[(i32, i32)],
    mut quality: i32,
    budget: i32,
    mut estimate: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let mut total = sub_4ef440_cost(entries, quality, &mut estimate);
    while total > budget {
        quality >>= 1;
        total = sub_4ef440_cost(entries, quality, &mut estimate);
    }
    quality
}

/// `sub_4F32C0`: when the handle `dword_824654` is nonzero, call
/// `dword_824668(handle)`, set the request dword `v0[0] = 160`, and poll
/// `dword_824664(handle, v0)` with `GetTickCount`.  The loop ends when the
/// poll code is 6 and the elapsed ticks are <= `0xBB8` (3000).  If the tick
/// counter appears to go backwards, `start` is reset to the current tick and
/// the elapsed value is the current tick itself, matching the decompiled
/// `else TickCount = v3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PollResult {
    pub polls: u32,
    pub last_code: i32,
    pub last_elapsed: u32,
}

pub fn sub_4f32c0_poll(
    handle: i32,
    mut now: impl FnMut() -> u32,
    mut prepare: impl FnMut(i32),
    mut poll: impl FnMut(i32, &mut [i32; 40]) -> i32,
) -> Option<PollResult> {
    if handle == 0 {
        return None;
    }
    prepare(handle);
    let mut request = [0i32; 40];
    request[0] = 160;
    let mut start = now();
    let mut polls = 0u32;
    loop {
        let code = poll(handle, &mut request);
        polls = polls.wrapping_add(1);
        let tick = now();
        let elapsed = if start <= tick {
            tick - start
        } else {
            start = tick;
            tick
        };
        if code == 6 && elapsed <= 0x0bb8 {
            return Some(PollResult {
                polls,
                last_code: code,
                last_elapsed: elapsed,
            });
        }
    }
}

// ---------------------------------------------------------------------------
// Vertex-list helpers and suspension record copies
// ---------------------------------------------------------------------------

/// `sub_4F1480`: walk `count = *(u32*)(a1 + 8)` eight-byte descriptors at
/// `a1 + 16`.  Each descriptor's second dword is an offset into the same
/// buffer; the two overlapping unaligned dwords at `offset + 2` and
/// `offset + 4` are shifted right by 16 (effectively the u16 at `+4` and
/// `+6`).  Call `sub_4F1500(x, x*y)` for each descriptor and return the
/// final loop index.
pub fn sub_4f1480_emit_products(bytes: &[u8], mut emit: impl FnMut(i32, i32)) -> i32 {
    let count = read_i32_le(bytes, 8).unwrap_or(0);
    let mut index = 0i32;
    while index < count {
        let descriptor = 16usize.wrapping_add((index as usize).wrapping_mul(8));
        let offset = read_u32_le(bytes, descriptor + 4).unwrap_or(0) as usize;
        let x = read_i32_le(bytes, offset.wrapping_add(2)).unwrap_or(0) >> 16;
        let y = read_i32_le(bytes, offset.wrapping_add(4)).unwrap_or(0) >> 16;
        emit(x, x.wrapping_mul(y));
        index = index.wrapping_add(1);
    }
    index
}

/// Fields copied by `sub_4F4130` from the selected 84-byte record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformCopy {
    pub basis: [f32; 9],
    pub position: [u32; 3],
    pub resolved: i32,
}

/// `sub_4F4130`: when the byte at object+4 is nonzero, call `sub_4F3BF0`.
/// If `*(u32*)(object+312) == 0` or (`*(u32*)(object+324) == 0` and
/// `*(u16*)(object+320) != 0`), copy the 84-byte record at
/// `dword_64F1A4 + 84*index`: basis floats from record offsets
/// 36,40,44,12,16,20,24,28,32 to object+164..196, three dwords from record
/// offsets 0,4,8 to object+200..208, and `sub_4F3C90(index)` to object+212.
/// Afterwards object+468 is set to 1 and object+472 to 1 & 0x1F.  Returns
/// `None` when the outer byte is zero (object untouched), otherwise the two
/// tail values written.
pub fn sub_4f4130_apply(
    enabled: bool,
    cond_312_zero: bool,
    cond_324_zero: bool,
    cond_320_nonzero: bool,
    index: u32,
    record: &[u8],
    mut resolve: impl FnMut(u32) -> i32,
    mut prelude: impl FnMut(),
    mut on_copy: impl FnMut(TransformCopy),
) -> Option<(u32, u32)> {
    if !enabled {
        return None;
    }
    prelude();
    if cond_312_zero || (cond_324_zero && cond_320_nonzero) {
        let float_at =
            |offset: usize| -> f32 { f32::from_bits(read_u32_le(record, offset).unwrap_or(0)) };
        let basis = [
            float_at(36),
            float_at(40),
            float_at(44),
            float_at(12),
            float_at(16),
            float_at(20),
            float_at(24),
            float_at(28),
            float_at(32),
        ];
        let position = [
            read_u32_le(record, 0).unwrap_or(0),
            read_u32_le(record, 4).unwrap_or(0),
            read_u32_le(record, 8).unwrap_or(0),
        ];
        let resolved = resolve(index);
        on_copy(TransformCopy {
            basis,
            position,
            resolved,
        });
    }
    Some((1, 1))
}

/// `sub_4F2160`: set `word_8264C2 = 1`, call `sub_5575B0()` and return the
/// result of `sub_557210()`.
pub fn sub_4f2160_activate(mut step: impl FnMut(), mut finish: impl FnMut() -> i32) -> (u32, i32) {
    let flag = 1u32;
    step();
    (flag, finish())
}

// ---------------------------------------------------------------------------
// Inertia setup and speed curve interpolation
// ---------------------------------------------------------------------------

/// Fields written by `sub_4F4A20`.  Offsets in the retail object are noted
/// in the field names; `field_44` is the immediate 1065017672
/// (`0x3F7AE148`, 0.98f) and `field_32` is the scale (1000.0f = 1148846080
/// when the incoming `a4` has all mantissa/exponent bits clear).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RetailInertia {
    pub target: i32,
    pub field_32: f32,
    pub field_36: f32,
    pub field_40: i32,
    pub field_44: u32,
    pub field_48: i32,
    pub field_100: f32,
    pub field_104: f32,
    pub field_108: f32,
    pub inv_100: f32,
    pub inv_104: f32,
    pub inv_108: f32,
    pub field_144: f32,
    pub field_148: f32,
    pub field_152: f32,
    pub field_156: f32,
    pub field_160: i32,
    pub field_312: i32,
}

/// `sub_4F4A20`: initialise a 476-byte inertia/input object.
/// `dbl_59A495 = 4.0`, `dbl_59A49D = 0x3FB55554C62AF21C` (~0.0833333); for
/// `a8` in {0,1,3} the diagonal is `scale * dbl * (sum of squares with 4.0)`;
/// for `a8 == 2` it is `(v16*4 + v19*8) * (scale*0.0125)`,
/// `scale*0.05*(v18+v16)`, `(4*v18 + 8*v19)*(0.0125*scale)` in f32.
/// Inverses are double `1.0 / field` casts to f32; `field_312` is zeroed and
/// `sub_4F48D0(a1)` is called for the return value.
pub fn sub_4f4a20_init_inertia(
    a2: i32,
    a4_bits: u32,
    a5: f32,
    a6: f32,
    a7: f32,
    a8: i32,
    a9: i32,
    a10: i32,
    mut init_block: impl FnMut(i32, i32) -> i32,
    mut timestamp: impl FnMut() -> f32,
    mut finalize: impl FnMut(&RetailInertia) -> i32,
) -> (RetailInertia, i32) {
    let mut out = RetailInertia::default();
    let _ = init_block(0, 476);
    out.target = a2;
    out.field_160 = a8;
    out.field_48 = a9;
    out.field_40 = a10;
    out.field_144 = a5;
    out.field_148 = a6;
    out.field_152 = a7;
    out.field_156 = timestamp();
    out.field_44 = 1_065_017_672;
    let scale_bits = if a4_bits & 0x7fff_ffff == 0 {
        1_148_846_080
    } else {
        a4_bits
    };
    out.field_32 = f32::from_bits(scale_bits);
    out.field_36 = (1.0f64 / f64::from(out.field_32)) as f32;
    let v18 = ((a5 * a5) as f64 * 4.0) as f32;
    let v19 = ((a6 * a6) as f64 * 4.0) as f32;
    let v16 = (4.0 * (a7 * a7) as f64) as f32;
    let dbl_const = f64::from_bits(0x3fb5_5554_c62a_f21c);
    match a8 {
        0 | 1 | 3 => {
            out.field_100 = (f64::from(out.field_32) * dbl_const * f64::from(v19 + v16)) as f32;
            out.field_104 = (f64::from(out.field_32) * dbl_const * f64::from(v18 + v16)) as f32;
            out.field_108 = (dbl_const * f64::from(out.field_32) * f64::from(v18 + v19)) as f32;
        }
        2 => {
            out.field_100 = (v16 * 4.0 + v19 * 8.0) * (out.field_32 * 0.0125);
            out.field_104 = (out.field_32 * 0.05) * (v18 + v16);
            out.field_108 = (4.0 * v18 + 8.0 * v19) * (0.0125 * out.field_32);
        }
        _ => {}
    }
    out.inv_100 = (1.0f64 / f64::from(out.field_100)) as f32;
    out.inv_104 = (1.0f64 / f64::from(out.field_104)) as f32;
    out.inv_108 = (1.0f64 / f64::from(out.field_108)) as f32;
    out.field_312 = 0;
    let result = finalize(&out);
    (out, result)
}

/// `sub_4FDAC0`: convert speed with `flt_59BBC4 = 0x3B03126F` (~0.002),
/// clamp to 0..20.0, interpolate a 21-entry f32 table at
/// `*(ptr + 1140) + 4*i + 280` and, when `dword_7C4CD4` is 0 or 2, scale by
/// `(1.0 - *(f32*)(obj+1404) * 0.25)` (flt_59BBC8 = 0.25).  The fractional
/// interpolation computes the f32 delta first, then double arithmetic, then
/// stores an f32.
pub fn sub_4fdac0_speed_curve(speed: i32, table: &[f32], dword_7c4cd4: i32, damping: f32) -> f32 {
    let mut v = (speed as f64 * f64::from(f32::from_bits(0x3b03_126f))) as f32;
    if (v.to_bits() as i32) <= 1_101_004_800 {
        if v < 0.0 {
            v = 0.0;
        }
    } else {
        v = 20.0;
    }
    let floor = v.floor();
    let index = floor as usize;
    let frac = v - floor;
    let value = if frac != 0.0 {
        let y0 = table.get(index).copied().unwrap_or(0.0);
        let y1 = table.get(index + 1).copied().unwrap_or(y0);
        let delta = y1 - y0;
        let intercept = f64::from(y0) - (index as f64) * f64::from(delta);
        (f64::from(delta) * f64::from(v) + intercept) as f32
    } else {
        table.get(index).copied().unwrap_or(0.0)
    };
    if dword_7c4cd4 == 0 || dword_7c4cd4 == 2 {
        ((1.0f64 - f64::from(damping) * 0.25) * f64::from(value)) as f32
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// Frame-distance gate and small service wrappers
// ---------------------------------------------------------------------------

/// `sub_4FF350`: skip when bit 0 of `*(u8*)(obj+504)` is set and
/// `*(u32*)(obj+684)` is 3 or 4.  Otherwise recompute the two distances
/// (`sub_5470C0` with the two vectors at obj+328 / obj+352) and clear
/// obj+1252, +1280, +1296 and +1300.  The decompiler leaves the second
/// call's `ecx` as an unassigned `v2`, so the closure is invoked twice with
/// the same source context; the gate and the four zeroed dwords are exact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4ff350Update {
    pub distance_a: f32,
    pub distance_b: f32,
    pub cleared: [u32; 4],
}

pub fn sub_4ff350_refresh(
    flags_byte: u8,
    mode_at_684: u32,
    mut distance_a: impl FnMut() -> f32,
    mut distance_b: impl FnMut() -> f32,
) -> Option<Sub4ff350Update> {
    let skip = (flags_byte & 1) != 0 && (mode_at_684 == 3 || mode_at_684 == 4);
    if skip {
        return None;
    }
    Some(Sub4ff350Update {
        distance_a: distance_a(),
        distance_b: distance_b(),
        cleared: [0; 4],
    })
}

/// `sub_4FF350`'s decompiled guard table, exposed for the gate assertions:
/// rows 3 and 4 are skipped only when bit 0 of the flags byte is set.
pub const SUB_4FF350_SKIPPED_MODES: [u32; 2] = [3, 4];

/// `sub_486060`: call `sub_4860C0()` and return 0.
pub fn sub_486060_refresh(mut refresh: impl FnMut()) -> i32 {
    refresh();
    0
}

/// `sub_487610`: call `sub_4875D0(a1)` then `sub_4875F0(a1)`, return 0.
pub fn sub_487610_reset(a1: i32, mut first: impl FnMut(i32), mut second: impl FnMut(i32)) -> i32 {
    first(a1);
    second(a1);
    0
}

/// `sub_487670`: call `sub_487630(a1)` then `sub_487650(a1)`, return 0.
pub fn sub_487670_reset(a1: i32, mut first: impl FnMut(i32), mut second: impl FnMut(i32)) -> i32 {
    first(a1);
    second(a1);
    0
}

/// `sub_487810`: clear `dword_727524`, call `sub_547C8C(this, 42)` and
/// return `sub_51A390()`.
pub fn sub_487810_rebuild(
    this: i32,
    mut reserve: impl FnMut(i32, i32),
    mut after: impl FnMut() -> i32,
) -> (i32, i32) {
    let counter = 0;
    reserve(this, 42);
    (counter, after())
}

/// `sub_48B0C0`: forward `(a1, a2)` to `sub_487D70`.
pub fn sub_48b0c0_forward(a1: i32, a2: i32, mut forward: impl FnMut(i32, i32) -> i32) -> i32 {
    forward(a1, a2)
}

/// `sub_48F8D0`: call `sub_4A0D40(this, 0x7C4B30)` and return 2.
pub fn sub_48f8d0_setup(this: i32, mut install: impl FnMut(i32, i32)) -> i32 {
    install(this, 0x7c4b30);
    2
}

/// `sub_48F900`: call `sub_4A0D40(this, 0x7C4B84)` and return 2.
pub fn sub_48f900_setup(this: i32, mut install: impl FnMut(i32, i32)) -> i32 {
    install(this, 0x7c4b84);
    2
}

/// `sub_49DF90`: when `a2 == 1` return `sub_49DF30(result)`, otherwise
/// return the input unchanged.
pub fn sub_49df90_dispatch(a2: i32, result: i32, mut transform: impl FnMut(i32) -> i32) -> i32 {
    if a2 == 1 {
        transform(result)
    } else {
        result
    }
}

/// `sub_49EA00`: store the key in `vKey`, then call `sub_54DDC0(key)` until
/// it returns zero; return that zero.
pub fn sub_49ea00_dispatch(key: i32, mut step: impl FnMut(i32) -> i32) -> i32 {
    loop {
        let result = step(key);
        if result == 0 {
            return 0;
        }
    }
}

/// `sub_4A13C0` outcome: four globals and the function result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4a13c0Outcome {
    pub dword_7c4bec: i32,
    pub dword_7c4d40: i32,
    pub word_82650c: u16,
    pub dword_826518: i32,
    pub returned: i32,
}

/// `sub_4A13C0`: zero `dword_7C4BEC`, `dword_7C4D40`, `dword_826518`, set
/// `word_82650C = 1`, call `sub_4A10C0(this)` and return 2.
pub fn sub_4a13c0_reset(this: i32, mut apply: impl FnMut(i32)) -> Sub4a13c0Outcome {
    apply(this);
    Sub4a13c0Outcome {
        dword_7c4bec: 0,
        dword_7c4d40: 0,
        word_82650c: 1,
        dword_826518: 0,
        returned: 2,
    }
}

/// `sub_4A14D0`: return 9 when `sub_4E9610()` is nonzero, otherwise 0.
pub fn sub_4a14d0_probe(mut probe: impl FnMut() -> i32) -> i32 {
    if probe() != 0 {
        9
    } else {
        0
    }
}

/// `sub_4A17D0`: call `sub_4A1670(this)` and return 0.
pub fn sub_4a17d0_run(this: i32, mut run: impl FnMut(i32)) -> i32 {
    run(this);
    0
}

/// `sub_4C2CA0`: forward `(this, 1024)` to `sub_547C8C` and return its
/// result.
pub fn sub_4c2ca0_reserve(this: i32, mut reserve: impl FnMut(i32, i32) -> i32) -> i32 {
    reserve(this, 1024)
}

/// `sub_4C7060`: return `off_5BA2BC[sub_4C7040()]`.
pub fn sub_4c7060_select_name<'a>(
    table: &'a [&'a str],
    mut index: impl FnMut() -> usize,
) -> Option<&'a str> {
    table.get(index()).copied()
}

/// `sub_4CE860`: return `sub_52F4F0()`.
pub fn sub_4ce860_query(mut query: impl FnMut() -> i32) -> i32 {
    query()
}

/// `sub_4DE380`: first call `sub_4DE2C0(0)`; when `dword_7C4BEC == 1` return
/// `sub_4DDF90(1, dword_7C3E10, dword_7C3E14, dword_7C3DE8)`, otherwise the
/// first result.
pub fn sub_4de380_select(
    dword_7c4bec: i32,
    mut fallback: impl FnMut(i32) -> i32,
    mut dual: impl FnMut(i32, i32, i32, i32) -> i32,
    globals: [i32; 3],
) -> i32 {
    let result = fallback(0);
    if dword_7c4bec == 1 {
        dual(1, globals[0], globals[1], globals[2])
    } else {
        result
    }
}

/// `sub_4DE4F0`: call `sub_4DE3C0(0, a1)`; in two-player mode (`dword_7C4BEC
/// == 1`) also call `sub_4DE3C0(1, a1)` and return that value.
pub fn sub_4de4f0_apply(a1: i32, dword_7c4bec: i32, mut apply: impl FnMut(i32, i32) -> i32) -> i32 {
    let result = apply(0, a1);
    if dword_7c4bec == 1 {
        apply(1, a1)
    } else {
        result
    }
}

/// `sub_4DE980`: return `sub_4DDF90(0, dword_5BC894, dword_81A888,
/// dword_81A88C)`.
pub fn sub_4de980_join(mut join: impl FnMut(i32, i32, i32, i32) -> i32, globals: [i32; 3]) -> i32 {
    join(0, globals[0], globals[1], globals[2])
}

/// `sub_4E6B50`: call `sub_547C8C(this, 11520)` and clear `dword_81DD0C`.
pub fn sub_4e6b50_reset(
    this: i32,
    mut reserve: impl FnMut(i32, i32) -> i32,
    dword_81dd0c: &mut i32,
) -> i32 {
    let result = reserve(this, 11520);
    *dword_81dd0c = 0;
    result
}

/// `sub_4E8CE0` result fields for `dword_821528`..`dword_821538`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4e8ce0Outcome {
    pub dword_821528: i32,
    pub dword_82152c: i32,
    pub dword_821530: i32,
    pub dword_821534: i32,
    pub dword_821538: i32,
}

/// `sub_4E8CE0`: store `a1`, store `(a1 >= 0)` as an i32, store
/// `sub_556150(a1)` and clear the next two globals; return the converted
/// value.
pub fn sub_4e8ce0_set_speed(
    a1: i32,
    mut convert: impl FnMut(i32) -> i32,
) -> (Sub4e8ce0Outcome, i32) {
    let converted = convert(a1);
    (
        Sub4e8ce0Outcome {
            dword_821528: a1,
            dword_82152c: i32::from(a1 >= 0),
            dword_821530: converted,
            dword_821534: 0,
            dword_821538: 0,
        },
        converted,
    )
}

/// `sub_4EB1B0`: call `sub_4EB320(dword_5BCFB0, a1 + 1, a2 - 1)`.
pub fn sub_4eb1b0_parse(
    dword_5bcfb0: i32,
    a1: i32,
    a2: i32,
    mut parse: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    parse(dword_5bcfb0, a1.wrapping_add(1), a2.wrapping_sub(1))
}

/// `sub_4EB1E0`: same three forwarded values as `sub_4EB1B0`:
/// `(dword_5BCFB0, a1 + 1, a2 - 1)` to `sub_4EB320`.
pub fn sub_4eb1e0_parse(
    dword_5bcfb0: i32,
    a1: i32,
    a2: i32,
    mut parse: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    parse(dword_5bcfb0, a1.wrapping_add(1), a2.wrapping_sub(1))
}

/// `sub_4EDBF0`: `v5 = sub_4EDBA0()`; dispatch to the custom hook when
/// present (`dword_823C8C`) with `(a1, a2, v5, 0, 0)`, otherwise to
/// `dword_9E8008` with the same five arguments.
pub fn sub_4edbf0_dispatch(
    a1: i32,
    a2: i32,
    use_custom_hook: bool,
    mut before: impl FnMut() -> i32,
    mut custom: impl FnMut(i32, i32, i32, i32, i32) -> i32,
    mut default: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let v5 = before();
    if use_custom_hook {
        custom(a1, a2, v5, 0, 0)
    } else {
        default(a1, a2, v5, 0, 0)
    }
}

/// `sub_4EFE50`: a null pointer returns itself; otherwise call
/// `sub_545B30(a2)` once, plus a second call when `*(u32*)(result + 4)` is
/// nonzero, and return the last call's value.
pub fn sub_4efe50_release(
    result: Option<i32>,
    a2: i32,
    field4_nonzero: impl FnOnce(i32) -> bool,
    mut release: impl FnMut(i32) -> i32,
) -> i32 {
    let Some(value) = result else {
        return 0;
    };
    if field4_nonzero(value) {
        release(a2);
    }
    release(a2)
}

/// `sub_4F7000`: forward `(a1, 32)` to `sub_4F6EF0`.
pub fn sub_4f7000_scale(a1: i32, mut scale: impl FnMut(i32, i32) -> i32) -> i32 {
    scale(a1, 32)
}

/// `sub_4F7020`: forward `(a1, 64)` to `sub_4F6EF0`.
pub fn sub_4f7020_scale(a1: i32, mut scale: impl FnMut(i32, i32) -> i32) -> i32 {
    scale(a1, 64)
}

/// `sub_4F7A60`: call `sub_5669F0(this, 0)`; on a nonzero result call
/// `sub_453D30()`, replace the result with `SetErrorMode(2)`, then set
/// `dword_5C39A0 = 1` and return the result.
pub fn sub_4f7a60_enable(
    this: i32,
    mut check: impl FnMut(i32, i32) -> u32,
    mut on_success: impl FnMut(),
    mut set_error_mode: impl FnMut(u32) -> u32,
    dword_5c39a0: &mut i32,
) -> u32 {
    let mut result = check(this, 0);
    if result != 0 {
        on_success();
        result = set_error_mode(2);
    }
    *dword_5c39a0 = 1;
    result
}

/// Module-reference arrays manipulated by `sub_4FAE70` (`dword_826090`,
/// `dword_8260A8`) plus the shared PBA handle/refcount at
/// `dword_8260A4`/`dword_8260BC`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRefState {
    pub refs: [i32; 6],
    pub handles: [i32; 6],
    pub shared_refs: i32,
    pub shared_handle: i32,
}

/// `sub_4FAE70`: decrement `dword_826090[a1]`.  Zero before or after
/// decrement returns 0.  When the count reaches zero and the handle is
/// nonzero, call `FreeLibrary`, forget it via `sub_4F8610(a1, -1)`; for
/// `a1 == 4`, also decrement `dword_8260A4`, and if it was 1 and
/// `dword_8260BC` is nonzero release the shared handle and forget slot 5.
pub fn sub_4fae70_release_module(
    state: &mut ModuleRefState,
    a1: usize,
    mut free_library: impl FnMut(i32),
    mut forget: impl FnMut(i32, i64),
) -> i32 {
    if a1 >= state.refs.len() || state.refs[a1] == 0 {
        return 0;
    }
    state.refs[a1] -= 1;
    if state.refs[a1] != 0 {
        return 0;
    }
    if state.handles[a1] != 0 {
        free_library(state.handles[a1]);
        forget(a1 as i32, -1);
        if a1 == 4 {
            let previous = state.shared_refs;
            if state.shared_refs != 0 {
                state.shared_refs -= 1;
                if previous == 1 && state.shared_handle != 0 {
                    free_library(state.shared_handle);
                    forget(5, -1);
                }
            }
        }
    }
    1
}

/// `sub_4FC5B0`: forward `(this, 0x5BD250)` to `sub_548660` and return its
/// result.
pub fn sub_4fc5b0_copy(this: i32, mut copy: impl FnMut(i32, i32) -> i32) -> i32 {
    copy(this, 0x5b_d250)
}

/// `sub_4E9DB0`: ensure the three globals `dword_821570`,
/// `lpCriticalSection` and `dword_826584` are created with `sub_555490()`
/// when null, then return `sub_547C8C(this, 480)`.
pub fn sub_4e9db0_init_locks(
    this: i32,
    globals: &mut [i64; 3],
    mut create: impl FnMut() -> i64,
    mut reserve: impl FnMut(i32, i32) -> i32,
) -> i32 {
    for slot in globals.iter_mut() {
        if *slot == 0 {
            *slot = create();
        }
    }
    reserve(this, 480)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_setting_and_dpi_helpers_pin_pairfinal_constants() {
        let mut chosen = Vec::new();
        for bits in [0.0f32, 0.59, 0.6, 0.99, 1.0, 100.0].map(f32::to_bits) {
            let mut out = Vec::new();
            sub_49dd00_update_speed_setting(bits, true, |_| {}, |_| {}, |v| out.push(v));
            assert_eq!(out.len(), 1);
            chosen.push(out[0]);
        }
        assert_eq!(
            chosen,
            vec![
                0x4010_0000,
                0x4010_0000,
                0x402c_cccd,
                0x402c_cccd,
                0x4090_0000,
                0x4090_0000
            ]
        );
        // dbl_597945 is 0.6 (0x3FE3333333333333); the f32 0.6 is larger.
        assert!(f64::from(0.6f32) > 0.6f64);
        let mut slow_a = Vec::new();
        let mut slow_b = Vec::new();
        sub_49dd00_update_speed_setting(
            0x3f80_0000,
            false,
            |v| slow_a.push(v),
            |v| slow_b.push(v),
            |_| panic!(),
        );
        assert_eq!(slow_a, vec![1.0f32]);
        assert_eq!(slow_b, vec![0x3f80_0000]);

        let mut stored = 0x1234u32;
        let mut calls = 0;
        assert_eq!(
            sub_49dba0_force_dpi_16(&mut stored, 0, || calls += 1),
            0x1234
        );
        assert_eq!(stored, 0x1234);
        assert_eq!(calls, 1);
        assert_eq!(
            sub_49dc90_force_dpi_16(&mut stored, 1, || calls += 1),
            0x1234
        );
        assert_eq!(calls, 1);
        // `sub_49DBA0` sets 16 temporarily and restores the saved value.
        assert_eq!(stored, 0x1234);
    }

    #[test]
    fn car_label_helpers_read_offset_488_and_stop_at_nul() {
        let mut object = vec![0u8; 512];
        object[488..492].copy_from_slice(&2u32.to_le_bytes());
        let mut table = vec![0u32; 64];
        table[28 * 2 + 5] = 0x1234;
        let out = sub_4a4f40_copy_label(Some(&object), &table, |value| {
            assert_eq!(value, 0x1234);
            b"Escape\0junk".to_vec()
        });
        assert_eq!(out, b"Escape");
        let out = sub_4a4fb0_copy_label_selector_zero(Some(&object), &table, |value, flag| {
            assert_eq!(value, 0x1234);
            assert!(!flag);
            b"zero\0tail".to_vec()
        });
        assert_eq!(out, b"zero");
        let out = sub_4a5020_copy_label_selector_one(Some(&object), &table, |value, flag| {
            assert_eq!(value, 0x1234);
            assert!(flag);
            b"one\0tail".to_vec()
        });
        assert_eq!(out, b"one");
        assert!(sub_4a4f40_copy_label(None, &table, |_| panic!()).is_empty());
        assert!(sub_4a4fb0_copy_label_selector_zero(None, &table, |_, _| panic!()).is_empty());
        assert!(sub_4a5020_copy_label_selector_one(None, &table, |_, _| panic!()).is_empty());
    }

    #[test]
    fn registry_insert_copies_name_id_payload_and_rejects_capacity_or_duplicate() {
        let mut state = RetailNameRegistry::default();
        let mut a2 = vec![0u8; 40];
        a2[..7].copy_from_slice(b"Player\0");
        a2[32..36].copy_from_slice(&[0xaa, 0xbb, 0xcc, 0xdd]);
        let a1: Vec<u8> = (0..24u8).collect();
        let mut duplicate_calls = 0;
        let rc = sub_4f2a20_register(&mut state, &a1, &a2, |name| {
            duplicate_calls += 1;
            assert_eq!(name, &a1[..]);
            false
        });
        assert_eq!(rc, 1);
        assert_eq!(duplicate_calls, 0);
        assert_eq!(state.names[0], b"Player\0");
        assert_eq!(state.ids[0], [0xaa, 0xbb, 0xcc, 0xdd]);
        assert_eq!(state.payloads[0], a1[..20]);
        assert_eq!(state.registrations, 1);

        state.count_hi = 2;
        let mut probes = 0;
        let rc = sub_4f2a20_register(&mut state, &a1, &a2, |_| {
            probes += 1;
            probes == 2
        });
        assert_eq!(rc, 1);
        assert_eq!(probes, 2);
        assert_eq!(state.names.len(), 1);
        assert_eq!(state.count_hi, 2);

        state.count_hi = 20;
        assert_eq!(sub_4f2a20_register(&mut state, &a1, &a2, |_| false), 0);
        assert_eq!(state.names.len(), 1);
    }

    #[test]
    fn strided_row_copy_and_row_products_follow_the_decompiled_loop() {
        let mut copied = Vec::new();
        let ret = sub_4ceac0_copy_rows(0, 100, 7, 0, 0, 0, 5, 2, 0, 2, |a, b| copied.push((a, b)));
        assert_eq!(copied, vec![(7, 100), (7, 108)]);
        assert_eq!(ret, 8);
        let mut none = Vec::new();
        assert_eq!(
            sub_4ceac0_copy_rows(0, 100, 7, 0, 0, 0, 5, 2, 0, 0, |a, b| none.push((a, b))),
            0
        );
        assert!(none.is_empty());

        let mut bytes = vec![0u8; 128];
        bytes[8..12].copy_from_slice(&2i32.to_le_bytes());
        bytes[20..24].copy_from_slice(&32u32.to_le_bytes());
        bytes[28..32].copy_from_slice(&48u32.to_le_bytes());
        bytes[36..38].copy_from_slice(&2u16.to_le_bytes());
        bytes[38..40].copy_from_slice(&5u16.to_le_bytes());
        bytes[52..54].copy_from_slice(&0xfffdu16.to_le_bytes());
        bytes[54..56].copy_from_slice(&4u16.to_le_bytes());
        let mut products = Vec::new();
        let count = sub_4f1480_emit_products(&bytes, |x, y| products.push((x, y)));
        assert_eq!(count, 2);
        assert_eq!(products, vec![(2, 10), (-3, -12)]);
    }

    #[test]
    fn quad_scaling_uses_the_two_pe_f32_constants() {
        let mut a1 = [3.0f32, 4.0];
        let mut a2 = [-2.0f32, 5.0];
        let mut a3 = [0.5f32, -1.0];
        let mut a4 = [10.0f32, 20.0];
        let returned = sub_4e7ad0_scale_quads(&mut a1, &mut a2, &mut a3, &mut a4, 1000, 480);
        assert_eq!(returned, a3);
        assert_eq!(a1[0].to_bits(), 0x4096_0000); // 3.0 * 1.5625 = 4.6875
        assert_eq!(a1[1].to_bits(), 4.0f32.to_bits());
        assert_eq!(a3[0].to_bits(), 0.78125f32.to_bits());
        assert_eq!(a3[1].to_bits(), (-1.0f32).to_bits());
        assert_eq!(a4[0].to_bits(), 15.625f32.to_bits());
        assert_eq!(a4[1].to_bits(), 20.0f32.to_bits());
        assert_eq!(f32::from_bits(0x3acc_cccd), 0.0015625000232830644);
        assert_eq!(f32::from_bits(0x3b08_8889), 0.0020833334419876337);
        let mut u1 = [1.0f32, 1.0];
        let mut u2 = [1.0f32, 1.0];
        let mut u3 = [1.0f32, 1.0];
        let mut u4 = [1.0f32, 1.0];
        let _ = sub_4e7ad0_scale_quads(&mut u1, &mut u2, &mut u3, &mut u4, 1, 1);
        assert_eq!(u1[0].to_bits(), 0x3acc_cccd);
        assert_eq!(u1[1].to_bits(), 0x3b08_8889);
    }

    #[test]
    fn queue_drain_and_magic_filter_match_the_decompiled_loops() {
        let next_values = [7, 8, 9, 0];
        let mut index = 0;
        let mut released = Vec::new();
        let result = sub_4e8e20_drain(
            || {
                let value = next_values[index];
                index += 1;
                value
            },
            || released.push(0),
        );
        assert_eq!(result, 0);
        assert_eq!(released.len(), 3);

        let magic = 0x6d44_414d;
        assert_eq!(magic, 1_833_189_709);
        let items = [0x1111u32, magic];
        let mut index = 0;
        let mut discarded = 0;
        let (found, count) = sub_4e8e50_take_magic(
            || {
                if index < items.len() {
                    let word = items[index];
                    index += 1;
                    Some(word)
                } else {
                    None
                }
            },
            || discarded += 1,
            || false,
        );
        assert_eq!(found, Some(magic));
        assert_eq!(count, 1);
        assert_eq!(discarded, 1);
        for word in [1_698_971_981u32, 1_799_635_277, 0x6544_414d, 0x6b44_414d] {
            let (found, count) = sub_4e8e50_take_magic(|| Some(word), || {}, || false);
            assert_eq!((found, count), (Some(word), 1));
        }
        let (found, count) = sub_4e8e50_take_magic(|| None, || panic!(), || true);
        assert_eq!((found, count), (None, 0));
    }

    #[test]
    fn player_readiness_requires_mode_count_and_nonzero_slots() {
        let mut present = vec![0u8; 256];
        present[60 * 2] = 1;
        present[60 * 3] = 1;
        let mut slots = [2, 3].into_iter();
        assert_eq!(
            sub_4ea890_players_ready(1, 3 << 16, || slots.next().unwrap_or(-1), &present),
            1
        );
        let mut slots = [2, -1].into_iter();
        assert_eq!(
            sub_4ea890_players_ready(1, 3 << 16, || slots.next().unwrap_or(-1), &present),
            0
        );
        let mut slots = [2, 3].into_iter();
        assert_eq!(
            sub_4ea890_players_ready(0, 3 << 16, || slots.next().unwrap_or(-1), &present),
            0
        );
        let mut slots = [2, 3].into_iter();
        assert_eq!(
            sub_4ea890_players_ready(1, 1 << 16, || slots.next().unwrap_or(-1), &present),
            0
        );
        present[60 * 3] = 0;
        let mut slots = [2, 3].into_iter();
        assert_eq!(
            sub_4ea890_players_ready(1, 3 << 16, || slots.next().unwrap_or(-1), &present),
            0
        );
    }

    #[test]
    fn quality_halving_uses_the_pairfinal_131072_budget() {
        assert_eq!(0x20000, 131_072);
        let entries = [(1, 0), (2, 0)];
        let estimate = |first: i32, quality: i32| first * quality;
        assert_eq!(
            sub_4ef440_halve_quality(&entries, 64, 131_072, estimate),
            64
        );
        assert_eq!(
            sub_4ef440_halve_quality(&entries, 128, 131_072, estimate),
            64
        );
        assert_eq!(
            sub_4ef440_halve_quality(&entries, 512, 131_072, estimate),
            64
        );
        assert_eq!(sub_4ef440_halve_quality(&entries, 8, 100, estimate), 2);
        assert_eq!(sub_4ef440_halve_quality(&entries, 0, 0, estimate), 0);

        let mut steps = 0;
        let mut finishes = 0;
        let _ = sub_4f2160_activate(
            || steps += 1,
            || {
                finishes += 1;
                77
            },
        );
        assert_eq!((steps, finishes), (1, 1));
        assert_eq!(sub_4f2160_activate(|| {}, || 77), (1, 77));
    }

    #[test]
    fn polling_helper_uses_request_160_code_6_and_3000ms_timeout() {
        let mut prepared = 0;
        let mut ticks = [100u32, 1000, 2000].into_iter();
        let mut calls = 0;
        let result = sub_4f32c0_poll(
            0x20,
            || ticks.next().unwrap_or(0),
            |handle| {
                assert_eq!(handle, 0x20);
                prepared += 1;
            },
            |handle, request| {
                assert_eq!(handle, 0x20);
                assert_eq!(request[0], 160);
                calls += 1;
                if calls == 1 {
                    3
                } else {
                    6
                }
            },
        );
        assert_eq!(prepared, 1);
        assert_eq!(calls, 2);
        let result = result.expect("code 6 with 1900 elapsed ticks finishes");
        assert_eq!(result.polls, 2);
        assert_eq!(result.last_code, 6);
        assert_eq!(result.last_elapsed, 1900);

        let mut ticks = [0xffff_f000u32, 0x10].into_iter();
        let wrapped = sub_4f32c0_poll(1, || ticks.next().unwrap_or(0), |_| {}, |_, _| 6)
            .expect("wrap resets the start tick");
        assert_eq!(wrapped.polls, 1);
        assert_eq!(wrapped.last_elapsed, 0x10);

        let mut ticks = [0u32, 5000, 100].into_iter();
        let slow = sub_4f32c0_poll(1, || ticks.next().unwrap_or(0), |_| {}, |_, _| 6)
            .expect("second poll has elapsed 100");
        assert_eq!(slow.polls, 2);
        assert_eq!(slow.last_elapsed, 100);
        assert!(sub_4f32c0_poll(0, || 0, |_| panic!(), |_, _| panic!()).is_none());
    }

    #[test]
    fn transform_copy_selects_record_fields_and_tail_flags() {
        let mut record = vec![0u32; 21];
        for (i, slot) in record.iter_mut().enumerate() {
            *slot = 0x1000_0000 + i as u32;
        }
        let record_bytes: Vec<u8> = record.iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut preludes = 0;
        let mut copies = Vec::new();
        let mut resolved_args = Vec::new();
        let tails = sub_4f4130_apply(
            true,
            false,
            true,
            true,
            3,
            &record_bytes,
            |index| {
                resolved_args.push(index);
                123
            },
            || preludes += 1,
            |copy| copies.push(copy),
        );
        assert_eq!(tails, Some((1, 1)));
        assert_eq!(preludes, 1);
        assert_eq!(resolved_args, vec![3]);
        let copy = copies[0];
        let expected_basis_offsets = [36, 40, 44, 12, 16, 20, 24, 28, 32];
        for (out, offset) in copy.basis.iter().zip(expected_basis_offsets) {
            assert_eq!(out.to_bits(), record[offset / 4]);
        }
        assert_eq!(copy.position, [record[0], record[1], record[2]]);
        assert_eq!(copy.resolved, 123);

        let mut called = false;
        assert_eq!(
            sub_4f4130_apply(
                false,
                true,
                true,
                true,
                0,
                &record_bytes,
                |_| 0,
                || called = true,
                |_| panic!(),
            ),
            None
        );
        assert!(!called);
        let mut copied = false;
        let tails = sub_4f4130_apply(
            true,
            false,
            true,
            false,
            0,
            &record_bytes,
            |_| 0,
            || {},
            |_| copied = true,
        );
        assert_eq!(tails, Some((1, 1)));
        assert!(!copied);
    }

    #[test]
    fn inertia_setup_pins_diagonal_inverses_and_scale_fallback() {
        let (out, ret) = sub_4f4a20_init_inertia(
            7,
            0,
            1.0,
            2.0,
            3.0,
            0,
            11,
            22,
            |_, size| {
                assert_eq!(size, 476);
                0
            },
            || 0.5,
            |fields| {
                assert_eq!(fields.field_312, 0);
                99
            },
        );
        assert_eq!(ret, 99);
        assert_eq!(out.target, 7);
        assert_eq!(out.field_160, 0);
        assert_eq!(out.field_48, 11);
        assert_eq!(out.field_40, 22);
        assert_eq!(out.field_32.to_bits(), 1000.0f32.to_bits());
        assert_eq!(out.field_32.to_bits(), 0x447a_0000);
        assert_eq!(out.field_44, 1_065_017_672);
        assert_eq!(f32::from_bits(out.field_44), 0.9800000190734863);
        assert_eq!(out.field_156.to_bits(), 0.5f32.to_bits());
        assert_eq!(out.field_100.to_bits(), 0x4587_6aa7);
        assert_eq!(out.field_104.to_bits(), 0x4550_5550);
        assert_eq!(out.field_108.to_bits(), 0x44d0_5550);
        assert_eq!(out.inv_100.to_bits(), 0x3971_faab);
        assert_eq!(out.inv_104.to_bits(), 0x399d_4956);
        assert_eq!(out.inv_108.to_bits(), 0x3a1d_4956);

        let (out, _) = sub_4f4a20_init_inertia(
            1,
            0x8000_0000,
            1.0,
            2.0,
            3.0,
            2,
            0,
            0,
            |_, _| 0,
            || 0.0,
            |_| 0,
        );
        assert_eq!(out.field_32.to_bits(), 1000.0f32.to_bits());
        assert_eq!(out.field_100.to_bits(), 0x4554_8000);
        assert_eq!(out.field_104.to_bits(), 0x44fa_0000);
        assert_eq!(out.field_108.to_bits(), 0x44e1_0000);
        assert_eq!(out.inv_100.to_bits(), 0x399a_33cd);
        assert_eq!(out.inv_104.to_bits(), 0x3a03_126f);
        assert_eq!(out.inv_108.to_bits(), 0x3a11_a2b4);
    }

    #[test]
    fn speed_curve_interpolates_clamps_and_attenuates() {
        let mut table = [0f32; 21];
        for (i, value) in table.iter_mut().enumerate() {
            *value = 10.0 * i as f32;
        }
        assert_eq!(
            sub_4fdac0_speed_curve(250, &table, 0, 0.0).to_bits(),
            0x40a0_0000
        );
        assert_eq!(
            sub_4fdac0_speed_curve(500, &table, 0, 0.0).to_bits(),
            0x4120_0000
        );
        assert_eq!(
            sub_4fdac0_speed_curve(1000, &table, 0, 0.0).to_bits(),
            0x41a0_0000
        );
        assert_eq!(
            sub_4fdac0_speed_curve(10_000, &table, 1, 1.0).to_bits(),
            0x4348_0000
        );
        assert_eq!(sub_4fdac0_speed_curve(-1, &table, 1, 0.0).to_bits(), 0);
        assert_eq!(
            sub_4fdac0_speed_curve(500, &table, 2, 1.0).to_bits(),
            0x40f0_0000
        );
        assert_eq!(
            sub_4fdac0_speed_curve(500, &table, 3, 1.0).to_bits(),
            0x4120_0000
        );
        let square: Vec<f32> = (0..21).map(|i| (i * i) as f32).collect();
        // 750 * 0.0020000000949949026 rounds to 1.5000001192092896f32,
        // so the square-table interpolation is 2.500000476837158 (0x40200002),
        // not the exact 2.5.
        assert_eq!(
            sub_4fdac0_speed_curve(750, &square, 1, 0.0).to_bits(),
            0x4020_0002
        );
        assert_eq!(f32::from_bits(0x3b03_126f), 0.0020000000949949026);
        assert_eq!(f32::from_bits(0x3e80_0000), 0.25);
    }

    #[test]
    fn shop_refresh_gate_skips_only_modes_three_and_four_with_bit_zero() {
        let mut calls_a = 0;
        let mut calls_b = 0;
        let out = sub_4ff350_refresh(1, 3, || panic!(), || panic!());
        assert!(out.is_none());
        let out = sub_4ff350_refresh(1, 4, || panic!(), || panic!());
        assert!(out.is_none());
        let out = sub_4ff350_refresh(
            0,
            3,
            || {
                calls_a += 1;
                1.5
            },
            || {
                calls_b += 1;
                2.5
            },
        );
        let out = out.expect("flags bit clear is never skipped");
        assert_eq!((calls_a, calls_b), (1, 1));
        assert_eq!(out.distance_a.to_bits(), 1.5f32.to_bits());
        assert_eq!(out.distance_b.to_bits(), 2.5f32.to_bits());
        assert_eq!(out.cleared, [0; 4]);
        assert_eq!(SUB_4FF350_SKIPPED_MODES, [3, 4]);
        let out = sub_4ff350_refresh(1, 5, || 1.25, || 2.25).expect("mode 5 is not skipped");
        assert_eq!(out.distance_a.to_bits(), 1.25f32.to_bits());
        assert_eq!(out.distance_b.to_bits(), 2.25f32.to_bits());
    }

    #[test]
    fn wrapper_forwarding_calls_and_return_values_match_the_decompiled_bodies() {
        let mut refresh_calls = 0;
        assert_eq!(sub_486060_refresh(|| refresh_calls += 1), 0);
        assert_eq!(refresh_calls, 1);

        let mut first_events = Vec::new();
        let mut second_events = Vec::new();
        assert_eq!(
            sub_487610_reset(0x1234, |v| first_events.push(v), |v| second_events.push(v)),
            0
        );
        assert_eq!(first_events, vec![0x1234]);
        assert_eq!(second_events, vec![0x1234]);

        first_events.clear();
        second_events.clear();
        assert_eq!(
            sub_487670_reset(0x5678, |v| first_events.push(v), |v| second_events.push(v)),
            0
        );
        assert_eq!(first_events, vec![0x5678]);
        assert_eq!(second_events, vec![0x5678]);

        let mut reserve_args = None;
        assert_eq!(
            sub_487810_rebuild(
                0x99,
                |this, size| {
                    assert_eq!((this, size), (0x99, 42));
                    reserve_args = Some(size);
                },
                || 100
            ),
            (0, 100)
        );
        assert_eq!(reserve_args, Some(42));

        assert_eq!(sub_48b0c0_forward(1, 2, |a, b| a + b), 3);
        let mut install = Vec::new();
        assert_eq!(sub_48f8d0_setup(5, |a, b| install.push((a, b))), 2);
        assert_eq!(install, vec![(5, 0x7c4b30)]);
        install.clear();
        assert_eq!(sub_48f900_setup(6, |a, b| install.push((a, b))), 2);
        assert_eq!(install, vec![(6, 0x7c4b84)]);

        assert_eq!(sub_49df90_dispatch(1, 10, |v| v + 5), 15);
        assert_eq!(sub_49df90_dispatch(0, 10, |_| panic!()), 10);

        let mut steps = 0;
        assert_eq!(
            sub_49ea00_dispatch(0x2a, |key| {
                assert_eq!(key, 0x2a);
                steps += 1;
                if steps < 3 {
                    1
                } else {
                    0
                }
            }),
            0
        );
        assert_eq!(steps, 3);

        let mut applied = None;
        let outcome = sub_4a13c0_reset(0x55, |this| applied = Some(this));
        assert_eq!(applied, Some(0x55));
        assert_eq!(
            outcome,
            Sub4a13c0Outcome {
                dword_7c4bec: 0,
                dword_7c4d40: 0,
                word_82650c: 1,
                dword_826518: 0,
                returned: 2
            }
        );
        assert_eq!(sub_4a14d0_probe(|| 1), 9);
        assert_eq!(sub_4a14d0_probe(|| 0), 0);
        let mut ran = None;
        assert_eq!(sub_4a17d0_run(0x77, |v| ran = Some(v)), 0);
        assert_eq!(ran, Some(0x77));
        assert_eq!(
            sub_4c2ca0_reserve(0x12, |a, b| {
                assert_eq!((a, b), (0x12, 1024));
                77
            }),
            77
        );
        assert_eq!(
            sub_4c7060_select_name(&["zero", "one", "two"], || 1),
            Some("one")
        );
        assert_eq!(sub_4ce860_query(|| -9), -9);
        assert_eq!(
            sub_4a1ee0_forward_fields(
                &{
                    let mut b = vec![0u8; 112];
                    b[12..14].copy_from_slice(&3u16.to_le_bytes());
                    b[14..16].copy_from_slice(&7u16.to_le_bytes());
                    b[102..106].copy_from_slice(&0xfffe_0009u32.to_le_bytes());
                    b
                },
                |a, b, c| {
                    assert_eq!((a, b, c), (3, 7, -2));
                }
            ),
            0
        );
    }

    #[test]
    fn two_player_selectors_and_forwarded_services_keep_argument_order() {
        let mut calls = Vec::new();
        let result = sub_4de380_select(
            0,
            |arg| {
                calls.push(("fallback", arg));
                10
            },
            |_, _, _, _| panic!(),
            [1, 2, 3],
        );
        assert_eq!(result, 10);
        assert_eq!(calls, vec![("fallback", 0)]);
        let result = sub_4de380_select(
            1,
            |_| 10,
            |a, b, c, d| {
                calls.push(("dual", a));
                a + b + c + d
            },
            [1, 2, 3],
        );
        assert_eq!(result, 7);

        let mut calls = Vec::new();
        let r = sub_4de4f0_apply(5, 0, |idx, arg| {
            calls.push((idx, arg));
            idx * 10
        });
        assert_eq!(r, 0);
        assert_eq!(calls, vec![(0, 5)]);
        calls.clear();
        let r = sub_4de4f0_apply(5, 1, |idx, arg| {
            calls.push((idx, arg));
            idx * 10
        });
        assert_eq!(r, 10);
        assert_eq!(calls, vec![(0, 5), (1, 5)]);

        assert_eq!(
            sub_4de980_join(
                |kind, a, b, c| {
                    assert_eq!(kind, 0);
                    a + b + c
                },
                [10, 20, 30]
            ),
            60
        );
        let mut cleared = 77;
        assert_eq!(
            sub_4e6b50_reset(
                9,
                |this, size| {
                    assert_eq!((this, size), (9, 11520));
                    55
                },
                &mut cleared
            ),
            55
        );
        assert_eq!(cleared, 0);

        let (outcome, converted) = sub_4e8ce0_set_speed(-1, |v| v + 100);
        assert_eq!(converted, 99);
        assert_eq!(outcome.dword_821528, -1);
        assert_eq!(outcome.dword_82152c, 0);
        assert_eq!(outcome.dword_821530, 99);
        assert_eq!((outcome.dword_821534, outcome.dword_821538), (0, 0));
        let (outcome, _) = sub_4e8ce0_set_speed(7, |v| v);
        assert_eq!(outcome.dword_82152c, 1);

        let mut parse_args = Vec::new();
        let r = sub_4eb1b0_parse(1, 0x20001, 4, |global, start, len| {
            parse_args.push((global, start, len));
            len
        });
        assert_eq!(r, 3);
        assert_eq!(parse_args, vec![(1, 0x20002, 3)]);
        let r = sub_4eb1e0_parse(1, 0x30010, 8, |global, start, len| {
            parse_args.push((global, start, len));
            len
        });
        assert_eq!(r, 7);
        assert_eq!(parse_args[1], (1, 0x30011, 7));
    }

    #[test]
    fn hook_dispatch_and_misc_services_pin_the_remaining_branches() {
        let mut before_calls = 0;
        let mut custom_args = None;
        let custom = sub_4edbf0_dispatch(
            11,
            22,
            true,
            || {
                before_calls += 1;
                33
            },
            |a, b, c, d, e| {
                custom_args = Some((a, b, c, d, e));
                44
            },
            |_, _, _, _, _| panic!(),
        );
        assert_eq!(custom, 44);
        assert_eq!(before_calls, 1);
        assert_eq!(custom_args, Some((11, 22, 33, 0, 0)));
        let default = sub_4edbf0_dispatch(
            1,
            2,
            false,
            || 3,
            |_, _, _, _, _| panic!(),
            |a, b, c, d, e| a + b + c + d + e,
        );
        assert_eq!(default, 6);

        let mut releases = Vec::new();
        assert_eq!(sub_4efe50_release(None, 9, |_| panic!(), |_| panic!()), 0);
        let r = sub_4efe50_release(
            Some(5),
            9,
            |value| {
                assert_eq!(value, 5);
                false
            },
            |arg| {
                releases.push(arg);
                88
            },
        );
        assert_eq!(r, 88);
        assert_eq!(releases, vec![9]);
        releases.clear();
        let r = sub_4efe50_release(
            Some(5),
            9,
            |_| true,
            |arg| {
                releases.push(arg);
                releases.len() as i32
            },
        );
        assert_eq!(r, 2);
        assert_eq!(releases, vec![9, 9]);

        assert_eq!(
            sub_4f7000_scale(0x44, |a, b| {
                assert_eq!((a, b), (0x44, 32));
                1
            }),
            1
        );
        assert_eq!(
            sub_4f7020_scale(0x44, |a, b| {
                assert_eq!((a, b), (0x44, 64));
                2
            }),
            2
        );

        let mut flag = 0;
        let mut success = 0;
        let result = sub_4f7a60_enable(
            0xabc,
            |this, arg| {
                assert_eq!((this, arg), (0xabc, 0));
                5
            },
            || success += 1,
            |mode| {
                assert_eq!(mode, 2);
                0x8001
            },
            &mut flag,
        );
        assert_eq!(result, 0x8001);
        assert_eq!(success, 1);
        assert_eq!(flag, 1);
        let mut flag = 9;
        let result = sub_4f7a60_enable(0, |_, _| 0, || panic!(), |_| panic!(), &mut flag);
        assert_eq!(result, 0);
        assert_eq!(flag, 1);

        let mut state = ModuleRefState {
            refs: [0; 6],
            handles: [0; 6],
            shared_refs: 0,
            shared_handle: 0,
        };
        state.refs[2] = 2;
        state.handles[2] = 0x100;
        let mut released = Vec::new();
        let mut forgotten = Vec::new();
        assert_eq!(
            sub_4fae70_release_module(
                &mut state,
                2,
                |h| released.push(h),
                |i, h| forgotten.push((i, h))
            ),
            0
        );
        assert_eq!(state.refs[2], 1);
        assert!(released.is_empty());
        assert_eq!(
            sub_4fae70_release_module(
                &mut state,
                2,
                |h| released.push(h),
                |i, h| forgotten.push((i, h))
            ),
            1
        );
        assert_eq!(state.refs[2], 0);
        assert_eq!(released, vec![0x100]);
        assert_eq!(forgotten, vec![(2, -1)]);
        assert_eq!(
            sub_4fae70_release_module(&mut state, 2, |_| panic!(), |_, _| panic!()),
            0
        );

        state.refs[4] = 1;
        state.handles[4] = 0x400;
        state.shared_refs = 1;
        state.shared_handle = 0x500;
        released.clear();
        forgotten.clear();
        assert_eq!(
            sub_4fae70_release_module(
                &mut state,
                4,
                |h| released.push(h),
                |i, h| forgotten.push((i, h))
            ),
            1
        );
        assert_eq!(released, vec![0x400, 0x500]);
        assert_eq!(forgotten, vec![(4, -1), (5, -1)]);
        assert_eq!((state.shared_refs, state.shared_handle), (0, 0x500));

        let mut copy_args = None;
        assert_eq!(
            sub_4fc5b0_copy(0x31, |a, b| {
                copy_args = Some((a, b));
                12
            }),
            12
        );
        assert_eq!(copy_args, Some((0x31, 0x5bd250)));

        let mut locks = [0i64; 3];
        let mut created = 0;
        let mut reserved = None;
        let ret = sub_4e9db0_init_locks(
            0x21,
            &mut locks,
            || {
                created += 1;
                0x1000 + created
            },
            |this, size| {
                reserved = Some((this, size));
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(created, 3);
        assert_eq!(locks, [0x1001, 0x1002, 0x1003]);
        assert_eq!(reserved, Some((0x21, 480)));
        let mut second = 0;
        let _ = sub_4e9db0_init_locks(
            1,
            &mut locks,
            || {
                second += 1;
                0
            },
            |_, _| 0,
        );
        assert_eq!(second, 0);
    }
}
