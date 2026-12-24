//! Complete retail models for 25 partial ledger rows at or above `0x004D0000`.
//!
//! Each model below was re-derived from the full x86 instruction stream of
//! the retail function (the generated C listing sometimes drops live register
//! values or folds an x87 branch into an uninitialised local).  The models
//! keep the exact field offsets, constants, call order and both return paths,
//! and every function has a fresh test in this file.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x004FF350 - gated two-dot refresh and four cleared counters
// ---------------------------------------------------------------------------

/// Persistent fields written by `sub_4FF350`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4ff350Fields {
    /// f32 at `a1 + 0x434` (first `sub_5470C0` result).
    pub dot_a: f32,
    /// f32 at `a1 + 0x43C` (second `sub_5470C0` result).
    pub dot_b: f32,
    /// dword at `a1 + 0x4E4`.
    pub field_4e4: u32,
    /// dword at `a1 + 0x500`.
    pub field_500: u32,
    /// dword at `a1 + 0x510`.
    pub field_510: u32,
    /// dword at `a1 + 0x514`.
    pub field_514: u32,
}

/// `sub_4FF350` skips its whole body when `byte[a1+0x1F8] & 1` is set and
/// `dword[a1+0x2AC]` is either 3 or 4.
pub fn sub_4ff350_skips(flag_1f8: u8, mode_2ac: u32) -> bool {
    flag_1f8 & 1 != 0 && (mode_2ac == 3 || mode_2ac == 4)
}

/// `sub_4FF350`: unless skipped (flags bit0 with mode 3/4), call
/// `sub_5470C0(a1+0x14, a1+0x148)` and store the result at `+0x434`, call
/// `sub_5470C0(a1+0x14, a1+0x160)` and store it at `+0x43C`, then clear the
/// four dwords at `+0x4E4`, `+0x500`, `+0x510`, `+0x514`.  Returns `true`
/// when the body ran.  The x87 block at `0x4FF3CD..0x4FF462` is unreachable
/// in the retail image: `cmp bh, [eax+0x453]` at `0x4FF402` compares the byte
/// just loaded from exactly that address, so the following `jz 0x4FF468` is
/// always taken.
pub fn sub_4ff350_upgrade(
    flag_1f8: u8,
    mode_2ac: u32,
    fields: &mut Sub4ff350Fields,
    mut dot_148: impl FnMut() -> f32,
    mut dot_160: impl FnMut() -> f32,
) -> bool {
    if sub_4ff350_skips(flag_1f8, mode_2ac) {
        return false;
    }
    fields.dot_a = dot_148();
    fields.dot_b = dot_160();
    fields.field_4e4 = 0;
    fields.field_500 = 0;
    fields.field_510 = 0;
    fields.field_514 = 0;
    true
}

// ---------------------------------------------------------------------------
// 0x005056C0 - state string refresh with two independent change gates
// ---------------------------------------------------------------------------

/// Retail state for `sub_5056C0`: the cached pair `(id, v1)` and the cached
/// mode value, plus the 1024-byte formatted buffer at `0x8288D0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5056c0State {
    pub last_id: u32,      // dword_5BE94C
    pub last_v1: u32,      // dword_5BE950
    pub last_mode: u32,    // dword_5BE954
    pub formatted: String, // unk_8288D0
}

/// `sub_5056C0`: formats `"%s, %s"` with the two caller strings into
/// `0x8288D0`, then refreshes the first group when `(id, v1)` changed and the
/// second group when `mode` changed.  Call order (all are callbacks into
/// table handlers): `sub_4764E0(id, v1)`, `sub_505C00([5BEB54+0x54])`,
/// `sub_505D70([5BEB50+0x1C])`; then `sub_505970([5BEB58+0x1C])`,
/// `sub_505A60([5BEB58])`, `sub_505820([5BEB5C])`, `sub_505C00` again.  Always
/// returns 0 (the retail epilogue executes `xor eax, eax`).
pub fn sub_5056c0_upgrade(
    state: &mut Sub5056c0State,
    name_7c4b30: &str,
    other_68bfa0: &str,
    id_7c4ce0: u32,
    v1_476460: u32,
    mode_7c4cdc: u32,
    ptr_5beb54_54: u32,
    ptr_5beb50_1c: u32,
    ptr_5beb58_1c: u32,
    ptr_5beb58_0: u32,
    ptr_5beb5c_0: u32,
    mut record: impl FnMut(&'static str, u32, u32),
) -> i32 {
    state.formatted = format!("{name_7c4b30}, {other_68bfa0}");
    if state.last_id != id_7c4ce0 || state.last_v1 != v1_476460 {
        state.last_id = id_7c4ce0;
        state.last_v1 = v1_476460;
        record("4764e0", id_7c4ce0, v1_476460);
        record("505c00", ptr_5beb54_54, 0);
        record("505d70", ptr_5beb50_1c, 0);
    }
    if state.last_mode != mode_7c4cdc {
        state.last_mode = mode_7c4cdc;
        record("505970", ptr_5beb58_1c, 0);
        record("505a60", ptr_5beb58_0, 0);
        record("505820", ptr_5beb5c_0, 0);
        record("505c00", ptr_5beb54_54, 0);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004E6EB0 - 240 effect slots jittered by the retail generator
// ---------------------------------------------------------------------------

/// One of the 240 48-byte slots based at `0x81B00C`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4e6eb0Slot {
    pub count: i32,    // +0
    pub scale: f32,    // +8
    pub offset_x: f32, // +0x10
    pub offset_y: f32, // +0x18
}

/// `sub_4E6EB0`: for each of the 240 slots with a non-zero count, draw two
/// values from `sub_5474D8` (arguments ecx=3, edx=0), take the remainder
/// modulo 3 and subtract 1, then add `[-1,1] * scale` to the x and y offsets
/// (`+0x10`, `+0x18`), decrement the count and release the owner pointer
/// `dword_81DD0C` when it points at this slot and the count reached zero.
pub fn sub_4e6eb0_upgrade(
    slots: &mut [Sub4e6eb0Slot; 240],
    owner: &mut Option<usize>,
    mut random: impl FnMut() -> u64,
) {
    for i in 0..240 {
        if slots[i].count == 0 {
            continue;
        }
        let r1 = (random() % 3) as i32 - 1;
        let r2 = (random() % 3) as i32 - 1;
        let scale = slots[i].scale as f64;
        slots[i].offset_x = (r1 as f64 * scale + slots[i].offset_x as f64) as f32;
        slots[i].offset_y = (r2 as f64 * scale + slots[i].offset_y as f64) as f32;
        slots[i].count = slots[i].count.wrapping_sub(1);
        if *owner == Some(i) && slots[i].count == 0 {
            *owner = None;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004F7040 - kind 2/6 approach plus three dot calls and a blend
// ---------------------------------------------------------------------------

/// `sub_4F7040`: when `dword[a1+0x800]` is 2 or 6, move the three floats at
/// `a1+0x58` toward those at `a1+0x7BC` by `0.015625` (`dbl_59A595` =
/// 0.015625), then call `sub_5470C0` for the pairs
/// `(a1+0x78C, a1+0x34)`, `(a1+0x798, a1+0x40)`, `(a1+0x7A4, a1+0x4C)`
/// (results discarded), call `sub_5073F0(a1+0x34, a1+0x78C, 0.06,
/// a1+0x34)` (`0x3D75C28F`), then `sub_5076B0(a1+0x34, 10)` and return its
/// value.  Every other kind is delegated to `sub_4F7020(a1)`.
pub fn sub_4f7040_upgrade(
    base: u32,
    kind_800: u32,
    current: &mut [f32; 3],
    target: [f32; 3],
    mut fallback: impl FnMut(u32) -> i32,
    mut dot: impl FnMut(u32, u32) -> f32,
    mut blend: impl FnMut(u32, u32, f32, u32),
    mut update: impl FnMut(u32, u32) -> i32,
) -> i32 {
    if kind_800 != 2 && kind_800 != 6 {
        return fallback(base);
    }
    let delta = [
        target[0] - current[0],
        target[1] - current[1],
        target[2] - current[2],
    ];
    for i in 0..3 {
        current[i] = (delta[i] as f64 * 0.015625 + current[i] as f64) as f32;
    }
    let _ = dot(base + 0x78C, base + 0x34);
    let _ = dot(base + 0x798, base + 0x40);
    let _ = dot(base + 0x7A4, base + 0x4C);
    blend(
        base + 0x34,
        base + 0x78C,
        f32::from_bits(0x3D75C28F),
        base + 0x34,
    );
    update(base + 0x34, 0x0A)
}

// ---------------------------------------------------------------------------
// 0x004F1630 - contact-host setup and the bounded retry loop
// ---------------------------------------------------------------------------

/// Globals read and written by `sub_4F1630`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4f1630Globals {
    pub word_82650c: u16,
    pub hi_826566: u16,
    pub lo_82656a: u16,
    pub dword_82651c: Option<u32>,
    pub ticks_9e6d54: u32,
    pub word_82650e: u16,
    pub dword_826514: u32,
    pub dword_82657c: u32,
}

/// `sub_4F1630`: `sub_4FB790(1, 0, ecx)` leaves edx at `0x70` (the last
/// loop `i << 4`, i=7) because `sub_4FB840` does not touch edx; the following
/// stores therefore write `word_82650C = 0x70`, `HIWORD(dword_826566) = 0x70`
/// and `LOWORD(dword_82656A) = 0xFFFE`.  If `sub_4F15A0` returns 0 the
/// function returns 0.  Otherwise it posts `"Contacting game host."` through
/// `sub_517920(eax=1, edx=text)`, and loops: when `dword_826514 != 0` it
/// copies `dword_82657C` into `dword_82651C` and returns 1; otherwise it
/// calls the callback in `a1` (return != 0 or `word_82650E != 0` -> return
/// 0); after more than `0x80` ticks since the baseline it calls
/// `sub_4FC340(eax=0)` and resets the baseline to `dword_9E6D54`.
pub fn sub_4f1630_upgrade(
    globals: &mut Sub4f1630Globals,
    init_ok: bool,
    mut poll: impl FnMut(&mut Sub4f1630Globals) -> i32,
    mut on_contact: impl FnMut(u32, &str),
    mut on_refresh: impl FnMut(u32),
) -> i32 {
    globals.word_82650c = 0x70;
    globals.hi_826566 = 0x70;
    globals.lo_82656a = 0xFFFE;
    if !init_ok {
        return 0;
    }
    on_contact(1, "Contacting game host.");
    let mut baseline = globals.ticks_9e6d54;
    loop {
        if globals.dword_826514 != 0 {
            globals.dword_82651c = Some(globals.dword_82657c);
            return 1;
        }
        if poll(globals) != 0 || globals.word_82650e != 0 {
            return 0;
        }
        if (globals.ticks_9e6d54 as i32) > (baseline.wrapping_add(0x80) as i32) {
            on_refresh(0);
            baseline = globals.ticks_9e6d54;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005347D0 - four-byte name table lookup with a runtime registration path
// ---------------------------------------------------------------------------

/// `sub_5347D0`: with a non-null key, scan `(int16)i < dword_8ADA80` and
/// compare four bytes (`strncmp_(table+20*i+0x10, key, 4)`) against the key;
/// a hit returns `i`.  Otherwise call `sub_54CFA0(eax=dword_729290, edx=key)`
/// (the incoming ecx is *not* used - the C listing's `a2` is the global);
/// a zero answer returns -1.  Then `sub_535060(eax=handle, edx=0)` yields the
/// index; when its low word is non-zero the four key bytes are copied to
/// `table + 20*(int16)index + 0x10`.  `v8` (not its low word) is returned.
pub fn sub_5347d0_upgrade(
    key: Option<&[u8; 4]>,
    table: &mut [[u8; 4]],
    entry_count: i32,
    global_729290: u32,
    mut lookup: impl FnMut(u32, &[u8; 4]) -> i32,
    mut resolve: impl FnMut(i32) -> i32,
) -> i32 {
    let Some(key) = key else {
        return -1;
    };
    let mut i: i32 = 0;
    while (i as i16 as i32) < entry_count {
        if i >= i16::MAX as i32 {
            break;
        }
        let idx = i as usize;
        if idx < table.len() && &table[idx] == key {
            return i;
        }
        i += 1;
    }
    let v = lookup(global_729290, key);
    if v == 0 {
        return -1;
    }
    let v8 = resolve(v);
    if (v8 as i16) != 0 {
        let idx = (v8 as i16) as i32;
        if idx >= 0 && (idx as usize) < table.len() {
            table[idx as usize] = *key;
        }
    }
    v8
}

// ---------------------------------------------------------------------------
// 0x005197D0 - HUD timing bars (struct 0x853A10 read, then fields 4..7 written)
// ---------------------------------------------------------------------------

/// `sub_5197D0`: only when `dword_853B5C <= 128`,
/// `dword_7C3D5C != 0` and `dword_7C4BEC != 1`.  `sub_519FA0` copies
/// `[0x853A10..0x853A1C]` to locals (edx=&v18, ecx=&v10, ebx=&v14,
/// stack=&vC), so `v10 = word[2]` and `vC = word[3]`.
/// `v8 = trunc((8*v10)/16)`, then `v8 = trunc(v8*timer/128)`, then
/// `v4 = trunc((vC - v8)/2)`.  `sub_519FF0(0x853A10, edx=v18, ecx=v10,
/// ebx=v4, stack=v8)` writes fields 4..7 = `[v18, v4, v10, v8]`, followed by
/// `sub_519550()` whose eax is returned.  On a closed gate eax is untouched
/// (the caller-provided value), modelled as `None`.
pub fn sub_5197d0_upgrade(
    timer_853b5c: i32,
    gate_7c3d5c: bool,
    mode_7c4bec: u32,
    state: &mut [u32; 8],
    mut finish: impl FnMut() -> i32,
) -> Option<i32> {
    if timer_853b5c > 0x80 || !gate_7c3d5c || mode_7c4bec == 1 {
        return None;
    }
    let v10 = state[2] as i32;
    let vc = state[3] as i32;
    let first = ((v10 as i64) * 8 / 16) as i32;
    let v8 = ((first as i64) * (timer_853b5c as i64) / 128) as i32;
    let v4 = ((vc as i64 - v8 as i64) / 2) as i32;
    state[4] = state[0];
    state[5] = v4 as u32;
    state[6] = v10 as u32;
    state[7] = v8 as u32;
    Some(finish())
}

// ---------------------------------------------------------------------------
// 0x0054B4F4 - one-shot counter gate and the two identically shaped branches
// ---------------------------------------------------------------------------

/// Events dispatched by `sub_54B4F4` (all addresses are the retail constants
/// or stack-local tokens; the final two events carry the callback's result).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub54b4f4Event {
    PrepareA { n: u32, table: u32, scale: u32 },
    PrepareB { n: u32, table: u32, scale: u32 },
    Table { table: u32, bytes: u32 },
    Update { n: u32, scale: u32 },
    FinishA { n: u32, scale: u32 },
    Describe,
    Emit,
    Final { n: u32, a2: u32 },
}

/// `sub_54B4F4`: increment `dword_9E7F90` (wrapping) and return `result`
/// unchanged once it is >= 500.  Otherwise compute `v4 = 2*result`; branch on
/// `byte_9F0353`: non-zero -> `sub_54B360(n, 0x9E7790, 0x9E7390)`,
/// `dword_9F0354(0x9E7790, 2n)`, `sub_567F40(n, 0x9E7390)`,
/// `sub_54B3A4(n, 0x9E7390)` (eax return).  Zero -> `sub_568110(n,
/// 0x9E7790, 0x9E7390)`, the same `dword_9F0354` and `sub_567F40` calls,
/// `sub_568140(&buf64, &five_words, &cb)`, `cb(&buf64, 127, 127)`, then
/// `five_words[0](&buf64, n, 0x9E7390, a2)` (eax return).
pub fn sub_54b4f4_upgrade(
    n: u32,
    a2: u32,
    counter_9e7f90: &mut i32,
    byte_9f0353: u8,
    mut dispatch: impl FnMut(Sub54b4f4Event) -> i32,
) -> i32 {
    *counter_9e7f90 = (*counter_9e7f90).wrapping_add(1);
    if *counter_9e7f90 >= 500 {
        return n as i32;
    }
    const TABLE: u32 = 0x9E7790;
    const SCALE: u32 = 0x9E7390;
    if byte_9f0353 != 0 {
        dispatch(Sub54b4f4Event::PrepareA {
            n,
            table: TABLE,
            scale: SCALE,
        });
        dispatch(Sub54b4f4Event::Table {
            table: TABLE,
            bytes: n.wrapping_mul(2),
        });
        dispatch(Sub54b4f4Event::Update { n, scale: SCALE });
        dispatch(Sub54b4f4Event::FinishA { n, scale: SCALE })
    } else {
        dispatch(Sub54b4f4Event::PrepareB {
            n,
            table: TABLE,
            scale: SCALE,
        });
        dispatch(Sub54b4f4Event::Table {
            table: TABLE,
            bytes: n.wrapping_mul(2),
        });
        dispatch(Sub54b4f4Event::Update { n, scale: SCALE });
        dispatch(Sub54b4f4Event::Describe);
        dispatch(Sub54b4f4Event::Emit);
        dispatch(Sub54b4f4Event::Final { n, a2 })
    }
}

// ---------------------------------------------------------------------------
// 0x00509AB0 - copy nine dwords and rebuild an orthonormal basis
// ---------------------------------------------------------------------------

/// `sub_509AB0`: copy nine dwords from `src[13..22]` (`a1+0x34`) to
/// `dst[0..9]`, set `dst[3] = 0`, `dst[4] = 1.0f` (0x3F800000) and
/// `dst[5] = 0`.  Branch on the signed dword comparisons: if
/// `src[17] >= 0x3F000000` (branch A); else if `src[14] <= 0x3F000000`
/// (branch B); else branch C.  The `sub_547030` calls take
/// `(eax, edx, ebx)` = (first vector, second vector, cross destination) and
/// each `sub_4E9C80(eax)` normalises its vector in place:
/// A: cross(src+0x34, dst+0xC, dst+0x18), norm(dst+0x18),
///    cross(dst+0xC, dst+0x18, dst), norm(dst+0xC).
/// B: cross(src+0x4C, dst+0xC, dst), norm(dst),
///    cross(dst, dst+0xC, dst+0x18), norm(dst+0x18).
/// C: cross(dst+0xC, src+0x4C, dst), norm(dst),
///    cross(dst, dst+0xC, dst+0x18), norm(dst+0x18).
pub fn sub_509ab0_upgrade(
    src: &[i32; 22],
    dst: &mut [i32; 10],
    base_src: u32,
    base_dst: u32,
    mut cross: impl FnMut(u32, u32, u32),
    mut normalize: impl FnMut(u32),
) {
    dst[..9].copy_from_slice(&src[13..22]);
    dst[3] = 0;
    dst[4] = 0x3F80_0000;
    dst[5] = 0;
    if src[17] >= 0x3F00_0000 {
        cross(base_src + 0x34, base_dst + 0x0C, base_dst + 0x18);
        normalize(base_dst + 0x18);
        cross(base_dst + 0x0C, base_dst + 0x18, base_dst);
        normalize(base_dst + 0x0C);
    } else if src[14] <= 0x3F00_0000 {
        cross(base_src + 0x4C, base_dst + 0x0C, base_dst);
        normalize(base_dst);
        cross(base_dst, base_dst + 0x0C, base_dst + 0x18);
        normalize(base_dst + 0x18);
    } else {
        cross(base_dst + 0x0C, base_src + 0x4C, base_dst);
        normalize(base_dst);
        cross(base_dst, base_dst + 0x0C, base_dst + 0x18);
        normalize(base_dst + 0x18);
    }
}

// ---------------------------------------------------------------------------
// 0x005651A8 - align three tables, clear 32 slots, and emit the init table
// ---------------------------------------------------------------------------

/// Globals written by `sub_5651A8`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5651a8State {
    pub base_9f55a0: u32,
    pub base_9f55a4: u32,
    pub base_9f55a8: u32,
    pub dword_9f0414: u32,
    /// Byte indices written to zero starting at `0x9F47C8`.
    pub cleared_indices: Vec<u32>,
}

/// `sub_5651A8`: call `sub_57C240`, `sub_57C320`, `sub_57C480`, `sub_57C560`;
/// store the three bases, round each up to a multiple of 8 (signed `idiv`
/// remainder loop), call `sub_565014`, store `a2` to `dword_9F0414`, call
/// `sub_565298`, clear `byte_9F47C8[0xDE4 * k]` for k = 1..=32 (the
/// first index is 0xDE4, not 0), call `dword_9F0354(base0, 0x200)`, and if
/// `dword_9F0358` is non-null call it.  Always returns 0.
pub fn sub_5651a8_upgrade(
    a1: u32,
    a2: u32,
    bases: [u32; 3],
    hook_present: bool,
    state: &mut Sub5651a8State,
    mut record: impl FnMut(&'static str, [u32; 2]),
) -> i32 {
    record("57C240", [a1, a2]);
    record("57C320", [a1, a2]);
    record("57C480", [a1, a2]);
    record("57C560", [a1, a2]);
    state.base_9f55a0 = (bases[0] + 7) & !7;
    state.base_9f55a4 = (bases[1] + 7) & !7;
    state.base_9f55a8 = (bases[2] + 7) & !7;
    record("565014", [0, 0]);
    state.dword_9f0414 = a2;
    record("565298", [0, 0]);
    state.cleared_indices.clear();
    let mut index = 0u32;
    loop {
        index = index.wrapping_add(0x0DE4);
        state.cleared_indices.push(index);
        if index == 0x1BC80 {
            break;
        }
    }
    record("table", [state.base_9f55a0, 0x200]);
    if hook_present {
        record("hook", [0, 0]);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0055E170 - capped slot limit callback under a critical section
// ---------------------------------------------------------------------------

/// One 104-byte slot from the `dword_9EDAF0` table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub55e170Slot {
    pub in_use: u32,    // +0
    pub delay_ptr: u32, // +0x54
    pub cs: u32,        // +0x58
    pub limit: i32,     // +0x64
}

/// `sub_55E170`: only for `0 <= index <= 31`.  Slot = `dword_9EDAF0 + 104*index`
/// (`(5*index)*4 + index = 13*index`, then `<< 3`).  If `in_use == 0` it calls
/// `sub_55CEF0(index)` first.  Under `EnterCriticalSection(slot+0x58)`: if
/// `new_limit <= slot.limit`, save the old limit, store the new one, call
/// `callback(eax=new_limit, edx=a3, ecx=old_limit, ebx=&slot)` (return value
/// kept), restore the old limit, then call `delay_(slot+0x54)`.  Then
/// `LeaveCriticalSection`.  Returns the callback result or 0.
pub fn sub_55e170_upgrade(
    slots: &mut [Sub55e170Slot; 32],
    index: i32,
    a3: i32,
    new_limit: i32,
    mut init_slot: impl FnMut(&mut Sub55e170Slot, usize),
    mut enter_cs: impl FnMut(&mut Sub55e170Slot, usize),
    mut leave_cs: impl FnMut(&mut Sub55e170Slot, usize),
    mut invoke: impl FnMut(i32, i32, i32, &mut Sub55e170Slot, usize) -> i32,
    mut delay: impl FnMut(&mut Sub55e170Slot, usize),
) -> i32 {
    if !(0..=31).contains(&index) {
        return 0;
    }
    let idx = index as usize;
    let slot = &mut slots[idx];
    if slot.in_use == 0 {
        init_slot(slot, idx);
    }
    enter_cs(slot, idx);
    let mut result = 0;
    let old_limit = slot.limit;
    if new_limit <= old_limit {
        slot.limit = new_limit;
        result = invoke(new_limit, a3, old_limit, slot, idx);
        slot.limit = old_limit;
        delay(slot, idx);
    }
    leave_cs(slot, idx);
    result
}

// ---------------------------------------------------------------------------
// 0x00571670 - pool object release path and final vtable dispatch
// ---------------------------------------------------------------------------

/// Fields of the tracked object used by `sub_571670`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub571670State {
    pub field_10: u32,
    pub field_1c: u32,
    pub field_a8: u32,
    pub field_b0: u32,
    pub field_a4: u32,
    pub field_c: u32,
    pub global_5c7640: u32,
}

/// Callback events emitted by `sub_571670`; `Release` and `Method18` values
/// are used as return values, the others are logged/observed side effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub571670Event {
    Release,
    Check,
    OnBusy,
    OnIdle,
    Method20(u32),
    Lock,
    Unlock,
    Register(u32),
    Method18(u32),
}

/// `sub_571670`: with `field_10 == 0` return 1.  If `field_1c` or `field_a8`
/// is non-zero call `sub_5571D0` and keep its eax as the fallback return.
/// Clear `field_a4`.  While `field_b0 != 0`: call `sub_5467E0(eax=0)`; a
/// non-zero answer calls `sub_54A790`, zero calls `sub_546790`; loop until
/// `field_b0 == 0`.  Call vtable method `[field_c + 0x20]` with eax=`field_10`,
/// save the global counter, clear `field_10`, decrement `dword_5C7640`, and
/// if it was not 1 return the fallback.  When it was 1: enter
/// `dword_5C3A24`, `sub_556320(0x571590)`, leave, then return
/// `[field_c + 0x18]()`.
pub fn sub_571670_upgrade(
    state: &mut Sub571670State,
    mut dispatch: impl FnMut(&mut Sub571670State, Sub571670Event) -> i32,
) -> i32 {
    let mut fallback = 1;
    if state.field_10 == 0 {
        return 1;
    }
    if state.field_1c != 0 || state.field_a8 != 0 {
        fallback = dispatch(state, Sub571670Event::Release);
    }
    state.field_a4 = 0;
    if state.field_b0 != 0 {
        loop {
            if dispatch(state, Sub571670Event::Check) != 0 {
                dispatch(state, Sub571670Event::OnBusy);
            } else {
                dispatch(state, Sub571670Event::OnIdle);
            }
            if state.field_b0 == 0 {
                break;
            }
        }
    }
    let field_10 = state.field_10;
    dispatch(state, Sub571670Event::Method20(field_10));
    let old_counter = state.global_5c7640;
    state.field_10 = 0;
    state.global_5c7640 = old_counter.wrapping_sub(1);
    if old_counter != 1 {
        return fallback;
    }
    dispatch(state, Sub571670Event::Lock);
    dispatch(state, Sub571670Event::Register(0x571590));
    dispatch(state, Sub571670Event::Unlock);
    let field_c = state.field_c;
    dispatch(state, Sub571670Event::Method18(field_c))
}

// ---------------------------------------------------------------------------
// 0x005175A0 - bounded send path and the sticky bit15 error flag
// ---------------------------------------------------------------------------

/// Payload forms of the 7-argument `dword_825E24` send call: either the
/// four-byte global at `0x8535E8` (code 0x87) or the 16 bytes copied from
/// `a1 + 0x38` (code 0x86).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub5175a0Payload {
    Global(u32),
    Copy([u32; 4]),
}

/// `sub_5175A0`: if `sub_517490()` returns 0 return 0.  A length above 250
/// sets `word_82650E = 1` and returns 0.  With `a1 == 0` the send uses code
/// 0x87 and the address `0x8535E8`; otherwise it copies 16 bytes from
/// `a1+0x38` and uses code 0x86.  Both call `dword_825E24(0x8535EC, 1,
/// code, ptr, 1, a2, a3)` (cdecl argument order).  A negative sign-extended
/// low word of the result sets `word_82650E = 1`; the raw result is returned.
pub fn sub_5175a0_upgrade(
    a1: Option<&[u32; 4]>,
    a2: u32,
    a3: i32,
    dword_8535ec: u32,
    dword_8535e8: u32,
    word_82650e: &mut u16,
    mut is_ready: impl FnMut() -> i32,
    mut send: impl FnMut(u32, u32, u32, Sub5175a0Payload, u32, u32, u32) -> i32,
) -> i32 {
    if is_ready() == 0 {
        return 0;
    }
    if a3 > 250 {
        *word_82650e = 1;
        return 0;
    }
    let (code, payload) = match a1 {
        Some(buf) => (0x86, Sub5175a0Payload::Copy(*buf)),
        None => (0x87, Sub5175a0Payload::Global(dword_8535e8)),
    };
    let result = send(dword_8535ec, 1, code, payload, 1, a2, a3 as u32);
    if (result as i16) < 0 {
        *word_82650e = 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00557B10 - IPv6 socket setup, three options and the connect wrapper
// ---------------------------------------------------------------------------

/// Events emitted by `sub_557B10`; socket/connect results are taken from the
/// returned value of the dispatch closure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub557b10Event {
    Socket {
        af: i32,
        kind: i32,
        protocol: i32,
    },
    SetSockOpt {
        socket: i32,
        level: i32,
        optname: i32,
        value: i32,
    },
    Connect {
        eax: u32,
        edx: u32,
        ecx: u32,
        socket: i32,
        namelen: u32,
        family: u16,
        port_be: u16,
    },
    CloseSocket(i32),
}

/// `sub_557B10`: `socket(6, 2, 1000)`; on -1 return 0.  Set options
/// `(0xFFFF, 0x20, 1)`, `(0xFFFF, 0x400F, 0)`, `(1000, 0x400F, 0)`, zero
/// the 14-byte sockaddr, set family 6 and `htons(port)`, and call
/// `sub_56FEE0(eax=input_edx, edx=input_ebx, ecx=1, ebx=socket,
/// namelen=14, name=&sockaddr)`.  A non-zero result is returned without
/// closing; zero closes the socket and returns 0.
pub fn sub_557b10_upgrade(
    port: u32,
    arg_edx: u32,
    arg_ebx: u32,
    mut dispatch: impl FnMut(Sub557b10Event) -> i32,
) -> i32 {
    let socket = dispatch(Sub557b10Event::Socket {
        af: 6,
        kind: 2,
        protocol: 1000,
    });
    if socket == -1 {
        return 0;
    }
    dispatch(Sub557b10Event::SetSockOpt {
        socket,
        level: 0xFFFF,
        optname: 0x20,
        value: 1,
    });
    dispatch(Sub557b10Event::SetSockOpt {
        socket,
        level: 0xFFFF,
        optname: 0x400F,
        value: 0,
    });
    dispatch(Sub557b10Event::SetSockOpt {
        socket,
        level: 1000,
        optname: 0x400F,
        value: 0,
    });
    let port = (port & 0xFFFF) as u16;
    let result = dispatch(Sub557b10Event::Connect {
        eax: arg_edx,
        edx: arg_ebx,
        ecx: 1,
        socket,
        namelen: 14,
        family: 6,
        port_be: port.swap_bytes(),
    });
    if result != 0 {
        return result;
    }
    dispatch(Sub557b10Event::CloseSocket(socket));
    0
}

// ---------------------------------------------------------------------------
// 0x00559750 - TCP backend probe and registry-table publication
// ---------------------------------------------------------------------------

/// Mutable globals involved in the `sub_559750` success path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub559750Env {
    pub dword_5c3a24: u32,
    pub dword_5c58f4: u32,
    pub dword_5c5784: u32,
    pub off_5c5890: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub559750Event {
    InitSub555490(u32),
    GetSystemMetrics(i32),
    WsaStartup(u32),
    Socket { af: i32, kind: i32, protocol: i32 },
    Probe(u32),
    CloseSocket(i32),
    WsaCleanup,
}

/// `sub_559750`: if `dword_5C3A24 == 0` call `sub_555490` and store its eax.
/// Then only if `dword_5C58F4 == 0`, `(GetSystemMetrics(63) & 1) != 0` and
/// `WSAStartup(0x101)` succeeds: `socket(2, 1, 0)`; on a valid socket call
/// `sub_5723A0(eax=0xA11E40)`, and when that is non-zero publish
/// `dword_9EC31C[idx] = 0x5C5890`, `dword_9EC2FC[idx] = 0x5C5844`,
/// `dword_5C58F4 = 1`, increment `dword_5C5784`, and if `a1 != 0` store it in
/// `off_5C5890`.  Always close a valid socket and call `WSACleanup` after
/// WSAStartup succeeded.  Returns `0x5C5894` when `dword_5C58F4 != 0`,
/// otherwise 0.
pub fn sub_559750_upgrade(
    a1: u32,
    a2: u32,
    env: &mut Sub559750Env,
    mut dispatch: impl FnMut(Sub559750Event) -> i32,
) -> u32 {
    if env.dword_5c3a24 == 0 {
        env.dword_5c3a24 = dispatch(Sub559750Event::InitSub555490(a2)) as u32;
    }
    if env.dword_5c58f4 == 0
        && (dispatch(Sub559750Event::GetSystemMetrics(63)) & 1) != 0
        && dispatch(Sub559750Event::WsaStartup(0x101)) == 0
    {
        let socket = dispatch(Sub559750Event::Socket {
            af: 2,
            kind: 1,
            protocol: 0,
        });
        if socket != -1 {
            if dispatch(Sub559750Event::Probe(0xA11E40)) != 0 {
                let index = env.dword_5c5784;
                // dword_9EC31C[index] = 0x5C5890; dword_9EC2FC[index] = 0x5C5844.
                env.dword_5c58f4 = 1;
                env.dword_5c5784 = index.wrapping_add(1);
                if a1 != 0 {
                    env.off_5c5890 = a1;
                }
            }
            dispatch(Sub559750Event::CloseSocket(socket));
        }
        dispatch(Sub559750Event::WsaCleanup);
    }
    if env.dword_5c58f4 != 0 {
        0x5C5894
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005450DE - tracked 64-bit token slot and rdtsc stamp
// ---------------------------------------------------------------------------

/// Result of `sub_5450DE`: the eax return, the required cell written at
/// `[hi-4]`, the allocated slot pointer and the three dwords written into
/// that slot (`[lo-4, rdtsc_hi, rdtsc_lo]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5450deOutcome {
    pub ret: u32,
    pub depth: u32,
    pub qword_9e690c: [u32; 2],
    pub slot_ptr: u32,
    pub header: Option<[u32; 3]>,
}

/// `sub_5450DE`: when `dword_5C38B4 == 0` return `lo` unchanged.  Otherwise
/// store `(lo, hi)` into `qword_9E690C`, call `sub_54505A()` into `var_C`,
/// write `var_C` to `[hi-4]`, and if it is zero return 0.  With a non-zero
/// slot increment `dword_5C38B8`, write `lo-4` at `[slot]`, call `rdtsc()`,
/// write the high dword at `[slot+4]` and the low dword at `[slot+8]`, and
/// return the low dword (`eax` at the epilogue).
pub fn sub_5450de_upgrade(
    lo: u32,
    hi: u32,
    enabled: bool,
    qword: &mut [u32; 2],
    depth: &mut u32,
    hi_minus4_cell: &mut u32,
    mut alloc: impl FnMut() -> u32,
    mut rdtsc: impl FnMut() -> u64,
) -> Sub5450deOutcome {
    let mut outcome = Sub5450deOutcome::default();
    if !enabled {
        outcome.ret = lo;
        outcome.depth = *depth;
        outcome.qword_9e690c = *qword;
        return outcome;
    }
    qword[0] = lo;
    qword[1] = hi;
    let slot = alloc();
    *hi_minus4_cell = slot;
    outcome.slot_ptr = slot;
    if slot != 0 {
        *depth = depth.wrapping_add(1);
        let stamp = rdtsc();
        let high = (stamp >> 32) as u32;
        let low = stamp as u32;
        outcome.header = Some([lo.wrapping_sub(4), high, low]);
        outcome.ret = low;
    }
    outcome.depth = *depth;
    outcome.qword_9e690c = *qword;
    outcome
}

// ---------------------------------------------------------------------------
// 0x005223F0 - per-object spawn positions and countdown reset
// ---------------------------------------------------------------------------

/// Fields of an effect object touched by `sub_5223F0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub5223f0Object {
    pub field_f0: i32,
    pub field_f8: i32,
    pub byte4: u8,
}

/// `sub_5223F0`: for i in `0..dword_86FA88`, call `sub_4F48D0(object)`, build
/// `v1 = [trunc(f64(entry_i32) * f64(entry_f32) + 2.0), 0.0,
/// f32(2.0 * i)]` where entry fields are the i32 at `0x64F1A4 + 84*(d0-10) +
/// 0x48` and f32 at `+0x3C`, then call `sub_4F4590(eax=object,
/// edx=dword_65A9D0-10, ecx=dword_7C4CF0, ebx=&v1)`.  Finally copy
/// `object[0xF8]` to `object[0xF0]` and clear `byte[object+4]`.  Returns the
/// final i (the object count).
pub fn sub_5223f0_upgrade(
    objects: &mut [Sub5223f0Object],
    entry_i32: i32,
    entry_f32: f32,
    index_65a9d0_minus_10: i32,
    dword_7c4cf0: u32,
    mut prepare: impl FnMut(usize),
    mut emit: impl FnMut(usize, i32, u32, [f32; 3]),
) -> usize {
    for (i, object) in objects.iter_mut().enumerate() {
        prepare(i);
        let x = (entry_i32 as f64 * entry_f32 as f64 + 2.0) as f32;
        let z = (2.0 * i as f64) as f32;
        emit(i, index_65a9d0_minus_10, dword_7c4cf0, [x, 0.0, z]);
        object.field_f0 = object.field_f8;
        object.byte4 = 0;
    }
    objects.len()
}

// ---------------------------------------------------------------------------
// 0x00539090 - per-step basis dispatch with the two retail turn helpers
// ---------------------------------------------------------------------------

/// `flt_5C3A30` in pairfinal is `0.0f` (bits 0).
pub const SUB_539090_FLT_5C3A30: f32 = 0.0;

/// `sub_539090`: `count = [[a1+4]+4]`.  Compute `cos = sub_5471E0(angle)` and
/// `sin = sub_5471C0(angle)` (the retail turn wrappers, stored as f32), build
/// `v4 = [cos, 0, sin]` and `v5 = [sin, 0, cos]`, and return the cos bits if
/// `count == 0`.  Otherwise loop: `--count`; stop when it becomes -1; call
/// `sub_5277D0(eax=[a1+4], edx=a2, 1.0f, v4, v5, &flt_5C3A30)`; a zero return
/// stops the loop with that zero, a non-zero return repeats.
pub fn sub_539090_upgrade(
    handle: u32,
    a2: u32,
    count: i32,
    angle: f32,
    mut invoke: impl FnMut(u32, u32, f32, [f32; 3], [f32; 3], f32) -> i32,
) -> i32 {
    let cos = nfs4_engine::retail_math::retail_cos_turns(angle) as f32;
    let sin = nfs4_engine::retail_math::retail_sin_turns(angle) as f32;
    let v4 = [cos, 0.0, sin];
    let v5 = [sin, 0.0, cos];
    let mut result = cos.to_bits() as i32;
    let mut remaining = count;
    loop {
        remaining = remaining.wrapping_sub(1);
        if remaining == -1 {
            break;
        }
        let r = invoke(handle, a2, 1.0, v4, v5, SUB_539090_FLT_5C3A30);
        result = r;
        if r == 0 {
            break;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00513E80 - mode 1 account/name copy and mode 3 flag
// ---------------------------------------------------------------------------

/// The two destination buffers `0x7C3C1C` (32 bytes) and `0x7C3C3C` (8 bytes).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub513e80Bufs {
    pub name: [u8; 32],
    pub key: [u8; 8],
}

fn copy_c_string(dst: &mut [u8], src: &str) {
    dst.fill(0);
    let bytes = src.as_bytes();
    let n = bytes.len().min(dst.len());
    dst[..n].copy_from_slice(&bytes[..n]);
}

/// `sub_513E80`: always clears `*out`.  Mode 3 sets `*out = 1` and returns 0.
/// Mode 1 requires both `sub_469030(0)` and `sub_469030(1)` to be non-empty:
/// copy the first to `0x7C3C1C` with count 0x20, the second to `0x7C3C3C`
/// with count 8, call `sub_513C90(0x7C3C3C, &out)` (result kept), if
/// `sub_469050(0) == 0` zero the 8 bytes at `0x7C3C3C`, then call
/// `sub_4C1EA0` and return the saved result.  An empty account string or any
/// other mode returns 0 without touching the buffers.
pub fn sub_513e80_upgrade(
    mode: u32,
    out: &mut u8,
    s0: &str,
    s1: &str,
    has_account: bool,
    bufs: &mut Sub513e80Bufs,
    mut classify: impl FnMut(&[u8; 8], &mut u8) -> i32,
    mut finish: impl FnMut(),
) -> i32 {
    *out = 0;
    if mode == 3 {
        *out = 1;
        return 0;
    }
    if mode != 1 {
        return 0;
    }
    if s0.is_empty() || s1.is_empty() {
        return 0;
    }
    copy_c_string(&mut bufs.name, s0);
    copy_c_string(&mut bufs.key, s1);
    let result = classify(&bufs.key, out);
    if !has_account {
        bufs.key.fill(0);
    }
    finish();
    result
}

// ---------------------------------------------------------------------------
// 0x0051DB80 - queue send plan (mode1 ticket loop, local ticket, local path)
// ---------------------------------------------------------------------------

/// Events emitted by `sub_51DB80`.  `QueueA`'s returned value is sign-extended
/// from AX before `ApplyA` (the retail `cwde` at 0x51DC22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51db80Event {
    Prepare(i32),
    Lock,
    QueueA { eax: u32, edx: u32 },
    ApplyA { eax: i32 },
    Unlock,
    QueueB { eax: i32, edx: u32 },
    QueueLoop { eax: i32, edx: u32 },
}

/// `sub_51DB80`: with `dword_855464 == 0` return `a1` unchanged.  When
/// `word_82650C == 0` and `dword_82651C == 1`, iterate
/// `i = dword_7C4D48 - 1 ..= 0` calling `sub_5211F0(eax=i,
/// edx=a2+1+4*i)` and return `a3`.  Otherwise call
/// `sub_5217F0(eax=signext8(byte[a2+1]))`; if mode is 1: lock
/// `dword_855450`, `sub_4FBB50(eax=a1, edx=a2+2)`, `cwde`,
/// `sub_5213D0(eax)`, unlock; otherwise `sub_5211F0(eax =
/// (dword_7C4D24 == 0) as u32, edx=a2+2)`.  Returns `a3` on every open path.
pub fn sub_51db80_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a2_byte1: i8,
    dword_855464: u32,
    word_82650c: u16,
    dword_82651c: u32,
    dword_7c4d48: i32,
    dword_7c4d24: u32,
    mut dispatch: impl FnMut(Sub51db80Event) -> i32,
) -> i32 {
    if dword_855464 == 0 {
        return a1 as i32;
    }
    if word_82650c == 0 && dword_82651c == 1 {
        let mut i = dword_7c4d48.wrapping_sub(1);
        while i >= 0 {
            dispatch(Sub51db80Event::QueueLoop {
                eax: i,
                edx: a2.wrapping_add(1).wrapping_add((i as u32).wrapping_mul(4)),
            });
            i = i.wrapping_sub(1);
        }
        return a3 as i32;
    }
    dispatch(Sub51db80Event::Prepare(a2_byte1 as i32));
    if dword_82651c == 1 {
        dispatch(Sub51db80Event::Lock);
        let r = dispatch(Sub51db80Event::QueueA {
            eax: a1,
            edx: a2.wrapping_add(2),
        });
        dispatch(Sub51db80Event::ApplyA {
            eax: (r as i16) as i32,
        });
        dispatch(Sub51db80Event::Unlock);
    } else {
        dispatch(Sub51db80Event::QueueB {
            eax: if dword_7c4d24 == 0 { 1 } else { 0 },
            edx: a2.wrapping_add(2),
        });
    }
    a3 as i32
}

// ---------------------------------------------------------------------------
// 0x00557C60 - convert up to ten parsed values and store a big-endian word
// ---------------------------------------------------------------------------

/// Result of `sub_557C60`: the return code, the 20-byte destination buffer and
/// the big-endian half-word written at offset 10 on the ten-value success path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub557c60Outcome {
    pub ret: i32,
    pub bytes: [u8; 20],
    pub word_at_10: Option<u16>,
}

/// `sub_557C60`: zero 20 destination bytes; if `*a1 != 0`, call
/// `sub_5704E0(cur, &next, 0)` (the auto-radix `strtol` wrapper) up to ten
/// times.  When the parser advanced the pointer, require `0 <= value <= 255`
/// and store the low byte at `dest[i]` (i increments every iteration even
/// without a store); then set `cur = next + 1` and continue while
/// `cur < 10` and `*cur != 0`.  On ten iterations store
/// `bswap32(a3) >> 16` at `dest+10` and return 1; otherwise return 0.
pub fn sub_557c60_upgrade(
    a1: &[u8],
    a3: u32,
    mut parse: impl FnMut(&[u8], usize) -> (i32, usize),
) -> Sub557c60Outcome {
    let mut outcome = Sub557c60Outcome {
        ret: 0,
        bytes: [0; 20],
        word_at_10: None,
    };
    let mut count: usize = 0;
    if *a1.first().unwrap_or(&0) != 0 {
        let mut index: usize = 0;
        let mut pos: usize = 0;
        loop {
            let (value, next) = parse(a1, pos);
            if pos != next {
                if !(0..=255).contains(&value) {
                    return outcome;
                }
                outcome.bytes[index] = value as u8;
            }
            index += 1;
            count += 1;
            pos = next.wrapping_add(1);
            if count >= 10 {
                break;
            }
            if *a1.get(pos).unwrap_or(&0) == 0 {
                break;
            }
        }
    }
    if count < 10 {
        return outcome;
    }
    let word = (a3.swap_bytes() >> 16) as u16;
    outcome.word_at_10 = Some(word);
    outcome.bytes[10] = (word & 0xFF) as u8;
    outcome.bytes[11] = (word >> 8) as u8;
    outcome.ret = 1;
    outcome
}

// ---------------------------------------------------------------------------
// 0x00542520 - weather.fsh load, DRP/SPL lookup and handle cleanup
// ---------------------------------------------------------------------------

/// `sub_542520`: build `"{prefix}weather.fsh"` where prefix is the
/// `sub_4FC9D0(3)` string, then `handle = sub_548540(path)`.  Let
/// `n = dword_8B1BA8`.  If `n != 0` format `"DRP{n}"` and call
/// `sub_5334F0(eax=handle, ecx=0x8B1C3C, ebx=0x20, edx=name, 0)` (discard its
/// result), then format `"SPL{n}"` and call the same routine with
/// `ecx=0x8B1C30`; that second value is the result.  If the handle is
/// non-zero call `sub_545B30(handle)` and return 0; otherwise return the
/// result (0 when `n == 0`).
pub fn sub_542520_upgrade(
    prefix_from_4fc9d0: &str,
    dword_8b1ba8: u32,
    mut load_weather: impl FnMut(&str) -> u32,
    mut load_named: impl FnMut(u32, &str, u32, u32, u32) -> i32,
    mut free_handle: impl FnMut(u32),
) -> i32 {
    let path = format!("{prefix_from_4fc9d0}weather.fsh");
    let handle = load_weather(&path);
    let mut result = 0i32;
    if dword_8b1ba8 != 0 {
        let drp = format!("DRP{}", dword_8b1ba8);
        let _ = load_named(handle, &drp, 0x8B1C3C, 0x20, 0);
        let spl = format!("SPL{}", dword_8b1ba8);
        result = load_named(handle, &spl, 0x8B1C30, 0x20, 0);
    }
    if handle != 0 {
        free_handle(handle);
        return 0;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00563830 - indexed file read with the registered fast path
// ---------------------------------------------------------------------------

/// `sub_563830`: invalid indices (`index < 0 || index > dword_5C6C88`) set
/// errno 4 and return -1.  Otherwise call `off_5C5F50`; if the fast path is
/// enabled (`dword_5C5FC4 != 0`) and `dword_5C5F9C(index) != 0`, call
/// `dword_5C5FC4()`, then `off_5C5F54(eax=index)` and return the first
/// result.  Otherwise `ReadFile(handle=dword_5C6CE0[index], buffer=edx,
/// count=ebx, &bytes_read, NULL)`; success calls `off_5C5F54(eax=index)` and
/// returns the number of bytes read, failure calls it and returns
/// `__set_errno_nt_()`.  The incoming edx buffer pointer is preserved into
/// the ReadFile call.
pub fn sub_563830_upgrade(
    index: i32,
    max_index: u32,
    handles: &[u32],
    buffer: u32,
    count: u32,
    fast_enabled: bool,
    mut lock: impl FnMut(),
    mut fast_check: impl FnMut(u32) -> i32,
    mut fast_read: impl FnMut() -> i32,
    mut read_file: impl FnMut(u32, u32, u32, u32) -> Option<u32>,
    mut unlock: impl FnMut(u32),
    mut set_errno: impl FnMut(i32),
    mut set_errno_nt: impl FnMut() -> i32,
) -> i32 {
    if index < 0 || (index as u32) > max_index {
        set_errno(4);
        return -1;
    }
    lock();
    let idx = index as usize;
    let handle = handles.get(idx).copied().unwrap_or(0);
    if fast_enabled && fast_check(index as u32) != 0 {
        let result = fast_read();
        unlock(index as u32);
        return result;
    }
    match read_file(handle, buffer, count, index as u32) {
        Some(bytes_read) => {
            unlock(index as u32);
            bytes_read as i32
        }
        None => {
            unlock(index as u32);
            set_errno_nt()
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005224E0 - zero duplicate +488 handles, release +768 handles, clear count
// ---------------------------------------------------------------------------

/// Fields of the `dword_86FA60[i]` objects touched by `sub_5224E0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5224e0Object {
    pub field_1e8: u32,
    pub field_300: u32,
}

/// `sub_5224E0`: for i < dword_86FA88 read `v5 = object[i].field_1E8`
/// (`+488`); when non-zero call `sub_545B30(eax=v5)` and zero the same value
/// in every later object j > i.  Then for k < count: when
/// `object[k].field_300` (`+768`) is non-zero call `sub_4EFE50(value)`, zero
/// it.  Finally set `dword_86FA88 = 0` and return the final k (= the original
/// count).
pub fn sub_5224e0_upgrade(
    objects: &mut [Sub5224e0Object],
    count: &mut u32,
    mut free_1e8: impl FnMut(u32),
    mut release_300: impl FnMut(u32),
) -> usize {
    let n = *count as usize;
    let limit = n.min(objects.len());
    for i in 0..limit {
        let value = objects[i].field_1e8;
        if value != 0 {
            free_1e8(value);
            for object in &mut objects[i + 1..limit] {
                if object.field_1e8 == value {
                    object.field_1e8 = 0;
                }
            }
        }
    }
    for object in &mut objects[..limit] {
        if object.field_300 != 0 {
            release_300(object.field_300);
            object.field_300 = 0;
        }
    }
    *count = 0;
    n
}

// ---------------------------------------------------------------------------
// 0x00567E60 - tag switch over 16-byte records with sign-extended bytes
// ---------------------------------------------------------------------------

/// The 16-byte record at `byte_9E6DC0 + 16*a1` as read/written by `sub_567E60`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub567e60Entry {
    pub kind: u8,    // +5 (switch byte)
    pub byte6: u8,   // +6 (always cleared)
    pub byte8: u8,   // +8
    pub byte9: u8,   // +9
    pub word_a: u16, // +0x0A
}

/// `sub_567E60`: store `a2 as u16` at `entry+0x0A`, load byte `entry+5` as
/// the switching tag and clear `entry+6`.  Tag 3 calls
/// `dword_9E6DA8(a1, a2, a3)` (cdecl) and returns directly.  Tag 1 calls
/// `sub_57C7F0(eax=a2, edx=sign8(table), ecx=&v14, ebx=&v18, sign8(entry+8),
/// sign8(entry+9))`, copies low byte of v18 to entry+8 and v14 to entry+9.
/// Tags 0 and 2 call `sub_57C980(eax=a2, edx=sign8(table), ecx=&v14,
/// ebx=&v18)`.  Those three then call `sub_565774(a1, edx=v18, ebx=v14)` and
/// return its eax.  Any other tag jumps to the same final call with the
/// residual stack words (modelled by `fallback = (v14, v18)`).
pub fn sub_567e60_upgrade(
    entry: &mut Sub567e60Entry,
    a1: u32,
    a2: u32,
    a3: u32,
    table_byte: i8,
    fallback: (u8, u8),
    mut on_direct: impl FnMut(u32, u32, u32) -> i32,
    mut on_compute02: impl FnMut(u32, i8) -> (u8, u8),
    mut on_compute1: impl FnMut(u32, i8, i8, i8) -> (u8, u8),
    mut on_finalize: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    let tag = entry.kind;
    entry.word_a = a2 as u16;
    entry.byte6 = 0;
    match tag {
        3 => on_direct(a1, a2, a3),
        1 => {
            let (v14, v18) = on_compute1(a2, table_byte, entry.byte8 as i8, entry.byte9 as i8);
            entry.byte8 = v18;
            entry.byte9 = v14;
            on_finalize(a1, v18 as u32, v14 as u32)
        }
        0 | 2 => {
            let (v14, v18) = on_compute02(a2, table_byte);
            on_finalize(a1, v18 as u32, v14 as u32)
        }
        _ => on_finalize(a1, fallback.1 as u32, fallback.0 as u32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn retail_align_upgrade29_sub_4ff350_gate_dot_and_clear() {
        let mut fields = Sub4ff350Fields {
            dot_a: 1.5,
            dot_b: 2.5,
            field_4e4: 9,
            field_500: 8,
            field_510: 7,
            field_514: 6,
        };
        let calls = Cell::new(0u32);
        assert!(sub_4ff350_upgrade(
            0,
            2,
            &mut fields,
            || {
                calls.set(calls.get() + 1);
                4.0
            },
            || {
                calls.set(calls.get() + 1);
                5.0
            }
        ));
        assert_eq!(calls.get(), 2);
        assert_eq!(fields.dot_a, 4.0);
        assert_eq!(fields.dot_b, 5.0);
        assert_eq!(
            (
                fields.field_4e4,
                fields.field_500,
                fields.field_510,
                fields.field_514
            ),
            (0, 0, 0, 0)
        );

        for mode in [3u32, 4] {
            let calls = Cell::new(0u32);
            let mut untouched = fields;
            untouched.field_4e4 = 11;
            assert!(!sub_4ff350_upgrade(
                1,
                mode,
                &mut untouched,
                || {
                    calls.set(calls.get() + 1);
                    0.0
                },
                || {
                    calls.set(calls.get() + 1);
                    0.0
                }
            ));
            assert_eq!(calls.get(), 0);
            assert_eq!(untouched.field_4e4, 11);
            assert_eq!(untouched.dot_a, 4.0);
        }

        // Flag bit0 with any other mode still refreshes.
        fields.field_4e4 = 3;
        assert!(sub_4ff350_upgrade(1, 2, &mut fields, || 1.0, || 2.0));
        assert_eq!(fields.field_4e4, 0);
        // flag clear with mode 3 also refreshes.
        assert!(sub_4ff350_upgrade(0, 3, &mut fields, || 1.0, || 2.0));
    }

    #[test]
    fn retail_align_upgrade29_sub_5056c0_change_gates_and_format() {
        let mut state = Sub5056c0State::default();
        let mut log: Vec<(&'static str, u32, u32)> = Vec::new();
        let ret = sub_5056c0_upgrade(
            &mut state,
            "Alice",
            "Cup",
            7,
            42,
            3,
            0xA1,
            0xA2,
            0xA3,
            0xA4,
            0xA5,
            |label, a, b| log.push((label, a, b)),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.formatted, "Alice, Cup");
        assert_eq!(state.last_id, 7);
        assert_eq!(state.last_v1, 42);
        assert_eq!(state.last_mode, 3);
        assert_eq!(
            log,
            vec![
                ("4764e0", 7, 42),
                ("505c00", 0xA1, 0),
                ("505d70", 0xA2, 0),
                ("505970", 0xA3, 0),
                ("505a60", 0xA4, 0),
                ("505820", 0xA5, 0),
                ("505c00", 0xA1, 0),
            ]
        );

        log.clear();
        assert_eq!(
            sub_5056c0_upgrade(
                &mut state,
                "Bob",
                "Mug",
                7,
                42,
                3,
                0xA1,
                0xA2,
                0xA3,
                0xA4,
                0xA5,
                |label, a, b| log.push((label, a, b)),
            ),
            0
        );
        assert_eq!(state.formatted, "Bob, Mug");
        assert!(log.is_empty());

        // Only the (id, v1) pair changes: three calls, no second group.
        assert_eq!(
            sub_5056c0_upgrade(
                &mut state,
                "Bob",
                "Mug",
                8,
                42,
                3,
                0xA1,
                0xA2,
                0xA3,
                0xA4,
                0xA5,
                |label, a, b| log.push((label, a, b)),
            ),
            0
        );
        assert_eq!(
            log,
            vec![("4764e0", 8, 42), ("505c00", 0xA1, 0), ("505d70", 0xA2, 0)]
        );
        assert_eq!(state.last_id, 8);

        // Only the mode changes: four calls, the first group is skipped.
        log.clear();
        assert_eq!(
            sub_5056c0_upgrade(
                &mut state,
                "Bob",
                "Mug",
                8,
                42,
                4,
                0xA1,
                0xA2,
                0xA3,
                0xA4,
                0xA5,
                |label, a, b| log.push((label, a, b)),
            ),
            0
        );
        assert_eq!(
            log,
            vec![
                ("505970", 0xA3, 0),
                ("505a60", 0xA4, 0),
                ("505820", 0xA5, 0),
                ("505c00", 0xA1, 0),
            ]
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_4e6eb0_slots_random_and_owner() {
        let mut slots = [Sub4e6eb0Slot::default(); 240];
        slots[0] = Sub4e6eb0Slot {
            count: 2,
            scale: 0.5,
            offset_x: 1.0,
            offset_y: -1.0,
        };
        slots[5] = Sub4e6eb0Slot {
            count: 1,
            scale: 2.0,
            offset_x: 0.0,
            offset_y: 0.0,
        };
        let draws = [0u64, 2, 1, 2];
        let mut iter = draws.into_iter();
        let mut owner = Some(5usize);
        sub_4e6eb0_upgrade(&mut slots, &mut owner, || iter.next().unwrap());
        assert_eq!(slots[0].offset_x, 0.5);
        assert_eq!(slots[0].offset_y, -0.5);
        assert_eq!(slots[0].count, 1);
        assert_eq!(slots[5].offset_x, 0.0);
        assert_eq!(slots[5].offset_y, 2.0);
        assert_eq!(slots[5].count, 0);
        assert_eq!(owner, None);
        assert_eq!(slots[1], Sub4e6eb0Slot::default());

        // Owner survives while the slot still has a count, then clears.
        let mut owner = Some(0usize);
        let mut iter = [0u64, 0].into_iter();
        sub_4e6eb0_upgrade(&mut slots, &mut owner, || iter.next().unwrap());
        assert_eq!(slots[0].count, 0);
        assert_eq!(owner, None);
        // No active slots means no random draws.
        sub_4e6eb0_upgrade(&mut slots, &mut owner, || panic!("no draw"));
    }

    #[test]
    fn retail_align_upgrade29_sub_4f7040_kinds_delta_dots_and_blend() {
        let mut current = [0.0f32, 0.0, 0.0];
        let target = [1.0f32, 2.0, 4.0];
        let mut dots = Vec::new();
        let mut blends = Vec::new();
        let mut update = (0u32, 0u32);
        let ret = sub_4f7040_upgrade(
            0x1000,
            2,
            &mut current,
            target,
            |_| panic!("fallback"),
            |eax, edx| {
                dots.push((eax, edx));
                7.0
            },
            |eax, edx, amount, a4| blends.push((eax, edx, amount, a4)),
            |eax, edx| {
                update = (eax, edx);
                55
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(current, [0.015625, 0.03125, 0.0625]);
        assert_eq!(
            dots,
            vec![(0x178C, 0x1034), (0x1798, 0x1040), (0x17A4, 0x104C)]
        );
        assert_eq!(blends.len(), 1);
        assert_eq!(blends[0].0, 0x1034);
        assert_eq!(blends[0].1, 0x178C);
        assert_eq!(blends[0].2, f32::from_bits(0x3D75C28F));
        assert_eq!(blends[0].3, 0x1034);
        assert_eq!(update, (0x1034, 0x0A));

        // Kind 6 uses the same path, kind 5 delegates and leaves the pose.
        let mut current = [3.0f32, 0.0, 0.0];
        assert_eq!(
            sub_4f7040_upgrade(
                0x10,
                6,
                &mut current,
                [3.0, 0.0, 0.0],
                |_| panic!(),
                |_, _| 0.0,
                |_, _, _, _| {},
                |_, _| 9
            ),
            9
        );
        assert_eq!(current, [3.0, 0.0, 0.0]);
        let mut current = [3.0f32, 0.0, 0.0];
        assert_eq!(
            sub_4f7040_upgrade(
                0x10,
                5,
                &mut current,
                [0.0, 0.0, 0.0],
                |base| {
                    assert_eq!(base, 0x10);
                    77
                },
                |_, _| panic!(),
                |_, _, _, _| panic!(),
                |_, _| panic!()
            ),
            77
        );
        assert_eq!(current, [3.0, 0.0, 0.0]);
    }

    #[test]
    fn retail_align_upgrade29_sub_4f1630_regs_loop_timeout() {
        let mut globals = Sub4f1630Globals::default();
        let mut contact = Vec::new();
        let mut refresh = Vec::new();
        assert_eq!(
            sub_4f1630_upgrade(
                &mut globals,
                false,
                |_| panic!("no poll"),
                |a, s| contact.push((a, s.to_string())),
                |a| refresh.push(a),
            ),
            0
        );
        assert_eq!(globals.word_82650c, 0x70);
        assert_eq!(globals.hi_826566, 0x70);
        assert_eq!(globals.lo_82656a, 0xFFFE);
        assert!(contact.is_empty());

        let mut globals = Sub4f1630Globals {
            dword_82657c: 0x77,
            ..Default::default()
        };
        let mut contact = Vec::new();
        let mut refresh = Vec::new();
        let ret = sub_4f1630_upgrade(
            &mut globals,
            true,
            |g| {
                g.ticks_9e6d54 += 1;
                if g.ticks_9e6d54 == 3 {
                    g.dword_826514 = 1;
                }
                0
            },
            |a, s| contact.push((a, s.to_string())),
            |a| refresh.push(a),
        );
        assert_eq!(ret, 1);
        assert_eq!(globals.dword_82651c, Some(0x77));
        assert_eq!(globals.ticks_9e6d54, 3);
        assert_eq!(contact, vec![(1, "Contacting game host.".to_string())]);
        assert!(refresh.is_empty());

        // Poll error and callback failure both abort with 0.
        let mut globals = Sub4f1630Globals::default();
        assert_eq!(
            sub_4f1630_upgrade(
                &mut globals,
                true,
                |g| {
                    g.word_82650e = 1;
                    0
                },
                |_, _| {},
                |_| panic!(),
            ),
            0
        );
        let mut globals = Sub4f1630Globals::default();
        assert_eq!(
            sub_4f1630_upgrade(&mut globals, true, |_| 3, |_, _| {}, |_| panic!(),),
            0
        );

        // Advancing more than 0x80 ticks refreshes the baseline each time.
        let mut globals = Sub4f1630Globals::default();
        let mut refresh = Vec::new();
        assert_eq!(
            sub_4f1630_upgrade(
                &mut globals,
                true,
                |g| {
                    g.ticks_9e6d54 += 0x81;
                    if g.ticks_9e6d54 >= 0x183 {
                        g.dword_826514 = 1;
                    }
                    0
                },
                |_, _| {},
                |a| refresh.push(a),
            ),
            1
        );
        assert_eq!(refresh, vec![0, 0, 0]);
    }

    #[test]
    fn retail_align_upgrade29_sub_5347d0_scan_lookup_and_copy() {
        let mut table = [[0u8; 4]; 4];
        table[0] = *b"AAAA";
        table[1] = *b"BBBB";
        table[2] = *b"CCCC";
        let mut lookups = 0;
        assert_eq!(
            sub_5347d0_upgrade(
                Some(b"BBBB"),
                &mut table,
                4,
                0x1234,
                |global, key| {
                    lookups += 1;
                    assert_eq!(global, 0x1234);
                    assert_eq!(key, b"BBBB");
                    0
                },
                |_| panic!()
            ),
            1
        );
        assert_eq!(lookups, 0);
        assert_eq!(
            sub_5347d0_upgrade(None, &mut table, 4, 0x1234, |_, _| panic!(), |_| panic!()),
            -1
        );
        assert_eq!(
            sub_5347d0_upgrade(Some(b"DDDD"), &mut table, 1, 0x1234, |_, _| 0, |_| panic!()),
            -1
        );
        assert_eq!(
            sub_5347d0_upgrade(
                Some(b"DDDD"),
                &mut table,
                4,
                0x1234,
                |_, _| 99,
                |v| {
                    assert_eq!(v, 99);
                    3
                }
            ),
            3
        );
        assert_eq!(table[3], *b"DDDD");
        // A low word of zero skips the copy but the full value is returned.
        assert_eq!(
            sub_5347d0_upgrade(Some(b"EEEE"), &mut table, 4, 0x1234, |_, _| 0x10000, |v| v),
            0x10000
        );
        assert_eq!(table[0], *b"AAAA");
    }

    #[test]
    fn retail_align_upgrade29_sub_5197d0_gates_math_and_field_writes() {
        let mut state = [0x11u32, 0x22, 0x100, 0x300, 0, 0, 0, 0];
        let mut finished = 0;
        let ret = sub_5197d0_upgrade(10, true, 0, &mut state, || {
            finished += 1;
            0x1234
        });
        assert_eq!(ret, Some(0x1234));
        assert_eq!(finished, 1);
        assert_eq!(state[4], 0x11);
        assert_eq!(state[5], (0x300 - 10) / 2);
        assert_eq!(state[6], 0x100);
        assert_eq!(state[7], 10);

        for (timer, gate, mode) in [(129, true, 0u32), (128, false, 0), (128, true, 1u32)] {
            let mut state = [1u32, 2, 3, 4, 5, 6, 7, 8];
            assert_eq!(
                sub_5197d0_upgrade(timer, gate, mode, &mut state, || panic!()),
                None
            );
            assert_eq!(state, [1, 2, 3, 4, 5, 6, 7, 8]);
        }

        // Signed truncation: (-8)/16 = 0, (-24)/16 = -1 and (-3)/2 = -1.
        let mut state = [0u32, 0, (-3i32) as u32, (-3i32) as u32, 0, 0, 0, 0];
        assert_eq!(sub_5197d0_upgrade(128, true, 0, &mut state, || 1), Some(1));
        assert_eq!(state[7], (-1i32) as u32);
        assert_eq!(state[5], (-1i32) as u32);
        assert_eq!(state[6], (-3i32) as u32);

        let mut state = [0u32, 0, (-3i32) as u32, 0x300, 0, 0, 0, 0];
        assert_eq!(sub_5197d0_upgrade(10, true, 0, &mut state, || 1), Some(1));
        assert_eq!(state[6], (-3i32) as u32);
        assert_eq!(state[7], 0);
        assert_eq!(state[5], 0x180);
    }

    #[test]
    fn retail_align_upgrade29_sub_54b4f4_counter_and_two_branches() {
        let mut events = Vec::new();
        let mut counter = 0;
        let ret = sub_54b4f4_upgrade(21, 0x77, &mut counter, 1, |event| {
            events.push(event);
            match event {
                Sub54b4f4Event::FinishA { .. } => 0x99,
                Sub54b4f4Event::Final { .. } => 0x55,
                _ => 0,
            }
        });
        assert_eq!(counter, 1);
        assert_eq!(ret, 0x99);
        assert_eq!(
            events,
            vec![
                Sub54b4f4Event::PrepareA {
                    n: 21,
                    table: 0x9E7790,
                    scale: 0x9E7390
                },
                Sub54b4f4Event::Table {
                    table: 0x9E7790,
                    bytes: 42
                },
                Sub54b4f4Event::Update {
                    n: 21,
                    scale: 0x9E7390
                },
                Sub54b4f4Event::FinishA {
                    n: 21,
                    scale: 0x9E7390
                },
            ]
        );

        events.clear();
        let mut counter = 7;
        let ret = sub_54b4f4_upgrade(21, 0x77, &mut counter, 0, |event| {
            events.push(event);
            match event {
                Sub54b4f4Event::Final { .. } => 0x55,
                _ => 0,
            }
        });
        assert_eq!(ret, 0x55);
        assert_eq!(counter, 8);
        assert_eq!(
            events,
            vec![
                Sub54b4f4Event::PrepareB {
                    n: 21,
                    table: 0x9E7790,
                    scale: 0x9E7390
                },
                Sub54b4f4Event::Table {
                    table: 0x9E7790,
                    bytes: 42
                },
                Sub54b4f4Event::Update {
                    n: 21,
                    scale: 0x9E7390
                },
                Sub54b4f4Event::Describe,
                Sub54b4f4Event::Emit,
                Sub54b4f4Event::Final { n: 21, a2: 0x77 },
            ]
        );

        // The 500th call returns the argument without any callback.
        let mut counter = 499;
        assert_eq!(
            sub_54b4f4_upgrade(21, 0x77, &mut counter, 1, |_| panic!("gated")),
            21
        );
        assert_eq!(counter, 500);
        assert_eq!(
            sub_54b4f4_upgrade(21, 0x77, &mut counter, 1, |_| panic!("gated")),
            21
        );
        assert_eq!(counter, 501);
    }

    #[test]
    fn retail_align_upgrade29_sub_509ab0_copy_and_three_branches() {
        let mut src = [0i32; 22];
        src[13] = 0x101;
        src[14] = 0x3F000000;
        src[17] = 0x3F000000;
        src[21] = 0x109;
        let mut dst = [0i32; 10];
        let calls = RefCell::new(Vec::<String>::new());
        sub_509ab0_upgrade(
            &src,
            &mut dst,
            0x1000,
            0x2000,
            |a, b, c| calls.borrow_mut().push(format!("cross {a:X} {b:X} {c:X}")),
            |a| calls.borrow_mut().push(format!("norm {a:X}")),
        );
        assert_eq!(dst[0], 0x101);
        assert_eq!(dst[3], 0);
        assert_eq!(dst[4], 0x3F800000);
        assert_eq!(dst[5], 0);
        assert_eq!(dst[8], 0x109);
        assert_eq!(
            *calls.borrow(),
            vec![
                "cross 1034 200C 2018",
                "norm 2018",
                "cross 200C 2018 2000",
                "norm 200C",
            ]
        );

        src[17] = 0;
        src[14] = 0x3F000000;
        let mut dst = [0i32; 10];
        calls.borrow_mut().clear();
        sub_509ab0_upgrade(
            &src,
            &mut dst,
            0x1000,
            0x2000,
            |a, b, c| calls.borrow_mut().push(format!("cross {a:X} {b:X} {c:X}")),
            |a| calls.borrow_mut().push(format!("norm {a:X}")),
        );
        assert_eq!(
            *calls.borrow(),
            vec![
                "cross 104C 200C 2000",
                "norm 2000",
                "cross 2000 200C 2018",
                "norm 2018",
            ]
        );

        src[14] = 0x3F000001;
        let mut dst = [0i32; 10];
        calls.borrow_mut().clear();
        sub_509ab0_upgrade(
            &src,
            &mut dst,
            0x1000,
            0x2000,
            |a, b, c| calls.borrow_mut().push(format!("cross {a:X} {b:X} {c:X}")),
            |a| calls.borrow_mut().push(format!("norm {a:X}")),
        );
        assert_eq!(
            *calls.borrow(),
            vec![
                "cross 200C 104C 2000",
                "norm 2000",
                "cross 2000 200C 2018",
                "norm 2018",
            ]
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_5651a8_align_clear_and_table() {
        let mut state = Sub5651a8State::default();
        let mut log: Vec<(&'static str, [u32; 2])> = Vec::new();
        let ret = sub_5651a8_upgrade(
            0x11,
            0x22,
            [0x9F0421, 0x9F0C2A, 0x9F4D93],
            true,
            &mut state,
            |label, args| log.push((label, args)),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.base_9f55a0, 0x9F0428);
        assert_eq!(state.base_9f55a4, 0x9F0C30);
        assert_eq!(state.base_9f55a8, 0x9F4D98);
        assert_eq!(state.dword_9f0414, 0x22);
        assert_eq!(state.cleared_indices.len(), 32);
        assert_eq!(state.cleared_indices[0], 0x0DE4);
        assert_eq!(state.cleared_indices[31], 0x1BC80);
        for (i, &index) in state.cleared_indices.iter().enumerate() {
            assert_eq!(index, 0x0DE4 * (i as u32 + 1));
        }
        assert_eq!(
            log,
            vec![
                ("57C240", [0x11, 0x22]),
                ("57C320", [0x11, 0x22]),
                ("57C480", [0x11, 0x22]),
                ("57C560", [0x11, 0x22]),
                ("565014", [0, 0]),
                ("565298", [0, 0]),
                ("table", [0x9F0428, 0x200]),
                ("hook", [0, 0]),
            ]
        );

        // The retail constants are already multiples of eight.
        let mut state = Sub5651a8State::default();
        let mut log = Vec::new();
        sub_5651a8_upgrade(
            0,
            0,
            [0x9F0420, 0x9F0C28, 0x9F4D90],
            false,
            &mut state,
            |label, args| log.push((label, args)),
        );
        assert_eq!(state.base_9f55a0, 0x9F0420);
        assert_eq!(state.base_9f55a4, 0x9F0C28);
        assert_eq!(state.base_9f55a8, 0x9F4D90);
        assert!(!log.iter().any(|(label, _)| *label == "hook"));
    }

    #[test]
    fn retail_align_upgrade29_sub_55e170_slot_cap_and_callbacks() {
        let mut slots = [Sub55e170Slot::default(); 32];
        slots[5] = Sub55e170Slot {
            in_use: 1,
            delay_ptr: 0xD0,
            cs: 0xC5,
            limit: 10,
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_55e170_upgrade(
            &mut slots,
            5,
            0x22,
            7,
            |_, _| panic!("init"),
            |slot, idx| log.borrow_mut().push(format!("enter {idx} {}", slot.cs)),
            |slot, idx| {
                assert_eq!(slot.limit, 10);
                log.borrow_mut().push(format!("leave {idx} {}", slot.limit))
            },
            |new_limit, a3, old_limit, slot, idx| {
                assert_eq!((new_limit, a3, old_limit, idx), (7, 0x22, 10, 5));
                assert_eq!(slot.limit, 7);
                log.borrow_mut().push("invoke".to_string());
                0x1234
            },
            |slot, idx| {
                assert_eq!(slot.limit, 10);
                assert_eq!(slot.delay_ptr, 0xD0);
                log.borrow_mut().push(format!("delay {idx}"));
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(slots[5].limit, 10);
        assert_eq!(
            *log.borrow(),
            vec!["enter 5 197", "invoke", "delay 5", "leave 5 10"]
        );

        log.borrow_mut().clear();
        assert_eq!(
            sub_55e170_upgrade(
                &mut slots,
                5,
                0x22,
                11,
                |_, _| panic!(),
                |_, idx| log.borrow_mut().push(format!("enter {idx}")),
                |_, idx| log.borrow_mut().push(format!("leave {idx}")),
                |_, _, _, _, _| panic!("over limit"),
                |_, _| panic!("over limit"),
            ),
            0
        );
        assert_eq!(*log.borrow(), vec!["enter 5", "leave 5"]);
        assert_eq!(slots[5].limit, 10);

        assert_eq!(
            sub_55e170_upgrade(
                &mut slots,
                -1,
                0,
                0,
                |_, _| panic!(),
                |_, _| panic!(),
                |_, _| panic!(),
                |_, _, _, _, _| panic!(),
                |_, _| panic!(),
            ),
            0
        );
        assert_eq!(
            sub_55e170_upgrade(
                &mut slots,
                32,
                0,
                0,
                |_, _| panic!(),
                |_, _| panic!(),
                |_, _| panic!(),
                |_, _, _, _, _| panic!(),
                |_, _| panic!(),
            ),
            0
        );
        // An unused slot runs its initializer first.
        log.borrow_mut().clear();
        assert_eq!(
            sub_55e170_upgrade(
                &mut slots,
                2,
                0,
                0,
                |slot, idx| {
                    slot.in_use = 1;
                    slot.limit = 4;
                    log.borrow_mut().push(format!("init {idx}"));
                },
                |_, _| log.borrow_mut().push("enter 2".to_string()),
                |_, _| log.borrow_mut().push("leave 2".to_string()),
                |new_limit, _, old_limit, _, _| {
                    assert_eq!((new_limit, old_limit), (0, 4));
                    0x99
                },
                |_, _| log.borrow_mut().push("delay 2".to_string()),
            ),
            0x99
        );
        assert_eq!(
            *log.borrow(),
            vec!["init 2", "enter 2", "delay 2", "leave 2"]
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_571670_refcount_and_dispatch() {
        let mut state = Sub571670State {
            field_10: 0,
            global_5c7640: 1,
            ..Default::default()
        };
        assert_eq!(
            sub_571670_upgrade(&mut state, |_, _| panic!("no dispatch")),
            1
        );

        let mut state = Sub571670State {
            field_10: 9,
            field_1c: 0,
            field_a8: 0,
            field_b0: 2,
            field_a4: 5,
            field_c: 0xC0,
            global_5c7640: 2,
        };
        let mut events = Vec::new();
        let ret = sub_571670_upgrade(&mut state, |s, event| {
            events.push(event);
            match event {
                Sub571670Event::Check => {
                    s.field_b0 -= 1;
                    1
                }
                Sub571670Event::Method18(_) => panic!("counter was not 1"),
                _ => 0,
            }
        });
        assert_eq!(ret, 1);
        assert_eq!(state.field_10, 0);
        assert_eq!(state.field_a4, 0);
        assert_eq!(state.global_5c7640, 1);
        assert_eq!(
            events,
            vec![
                Sub571670Event::Check,
                Sub571670Event::OnBusy,
                Sub571670Event::Check,
                Sub571670Event::OnBusy,
                Sub571670Event::Method20(9),
            ]
        );

        let mut state = Sub571670State {
            field_10: 9,
            field_1c: 1,
            field_a8: 0,
            field_b0: 0,
            field_a4: 5,
            field_c: 0xC0,
            global_5c7640: 1,
        };
        events.clear();
        let ret = sub_571670_upgrade(&mut state, |_, event| {
            events.push(event);
            match event {
                Sub571670Event::Release => 7,
                Sub571670Event::Method18(0xC0) => 0x66,
                _ => 0,
            }
        });
        assert_eq!(ret, 0x66);
        assert_eq!(state.global_5c7640, 0);
        assert_eq!(state.field_10, 0);
        assert_eq!(
            events,
            vec![
                Sub571670Event::Release,
                Sub571670Event::Method20(9),
                Sub571670Event::Lock,
                Sub571670Event::Register(0x571590),
                Sub571670Event::Unlock,
                Sub571670Event::Method18(0xC0),
            ]
        );

        // Check == 0 calls the idle handler.
        let mut state = Sub571670State {
            field_10: 1,
            field_b0: 1,
            field_c: 0xC0,
            global_5c7640: 2,
            ..Default::default()
        };
        events.clear();
        assert_eq!(
            sub_571670_upgrade(&mut state, |s, event| {
                events.push(event);
                match event {
                    Sub571670Event::Check => {
                        s.field_b0 = 0;
                        0
                    }
                    _ => 0,
                }
            }),
            1
        );
        assert_eq!(
            events,
            vec![
                Sub571670Event::Check,
                Sub571670Event::OnIdle,
                Sub571670Event::Method20(1),
            ]
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_5175a0_payload_length_and_sign_bit() {
        let mut word = 0u16;
        let mut calls = Vec::new();
        let ret = sub_5175a0_upgrade(
            None,
            0x11,
            2,
            0x33,
            0x44,
            &mut word,
            || 1,
            |a, b, c, payload, d, e, f| {
                calls.push((a, b, c, payload, d, e, f));
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(word, 0);
        assert_eq!(
            calls,
            vec![(0x33, 1, 0x87, Sub5175a0Payload::Global(0x44), 1, 0x11, 2)]
        );

        let payload = [1u32, 2, 3, 4];
        calls.clear();
        assert_eq!(
            sub_5175a0_upgrade(
                Some(&payload),
                0x11,
                250,
                0x33,
                0x44,
                &mut word,
                || 1,
                |a, b, c, payload, d, e, f| {
                    calls.push((a, b, c, payload, d, e, f));
                    0x8000
                },
            ),
            0x8000
        );
        assert_eq!(word, 1);
        assert_eq!(
            calls,
            vec![(0x33, 1, 0x86, Sub5175a0Payload::Copy(payload), 1, 0x11, 250)]
        );

        let mut word = 0u16;
        assert_eq!(
            sub_5175a0_upgrade(
                Some(&payload),
                0,
                251,
                0,
                0,
                &mut word,
                || 1,
                |_, _, _, _, _, _, _| panic!("length gated"),
            ),
            0
        );
        assert_eq!(word, 1);
        let mut word = 0u16;
        assert_eq!(
            sub_5175a0_upgrade(
                None,
                0,
                0,
                0,
                0,
                &mut word,
                || 0,
                |_, _, _, _, _, _, _| panic!("not ready"),
            ),
            0
        );
        assert_eq!(word, 0);
    }

    #[test]
    fn retail_align_upgrade29_sub_557b10_socket_options_and_connect() {
        let mut log = Vec::new();
        let ret = sub_557b10_upgrade(0x1234, 0xAA, 0xBB, |event| {
            log.push(event);
            match event {
                Sub557b10Event::Socket { .. } => 0x55,
                Sub557b10Event::Connect { .. } => 0,
                _ => 0,
            }
        });
        assert_eq!(ret, 0);
        assert_eq!(
            log,
            vec![
                Sub557b10Event::Socket {
                    af: 6,
                    kind: 2,
                    protocol: 1000
                },
                Sub557b10Event::SetSockOpt {
                    socket: 0x55,
                    level: 0xFFFF,
                    optname: 0x20,
                    value: 1
                },
                Sub557b10Event::SetSockOpt {
                    socket: 0x55,
                    level: 0xFFFF,
                    optname: 0x400F,
                    value: 0
                },
                Sub557b10Event::SetSockOpt {
                    socket: 0x55,
                    level: 1000,
                    optname: 0x400F,
                    value: 0
                },
                Sub557b10Event::Connect {
                    eax: 0xAA,
                    edx: 0xBB,
                    ecx: 1,
                    socket: 0x55,
                    namelen: 14,
                    family: 6,
                    port_be: 0x3412
                },
                Sub557b10Event::CloseSocket(0x55),
            ]
        );

        let mut log = Vec::new();
        assert_eq!(
            sub_557b10_upgrade(0x1234, 1, 2, |event| {
                log.push(event);
                match event {
                    Sub557b10Event::Socket { .. } => 0x55,
                    Sub557b10Event::Connect { .. } => 0x77,
                    _ => 0,
                }
            }),
            0x77
        );
        assert!(log
            .iter()
            .all(|e| !matches!(e, Sub557b10Event::CloseSocket(_))));

        let mut log = Vec::new();
        assert_eq!(
            sub_557b10_upgrade(1, 0, 0, |event| {
                log.push(event);
                -1
            }),
            0
        );
        assert_eq!(
            log,
            vec![Sub557b10Event::Socket {
                af: 6,
                kind: 2,
                protocol: 1000
            }]
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_559750_registration_and_return() {
        let mut env = Sub559750Env::default();
        let mut log = Vec::new();
        let ret = sub_559750_upgrade(0xCAFE, 7, &mut env, |event| {
            log.push(event);
            match event {
                Sub559750Event::InitSub555490(7) => 0x77,
                Sub559750Event::GetSystemMetrics(63) => 1,
                Sub559750Event::WsaStartup(0x101) => 0,
                Sub559750Event::Socket { .. } => 0x12,
                Sub559750Event::Probe(0xA11E40) => 1,
                Sub559750Event::CloseSocket(0x12) => 0,
                Sub559750Event::WsaCleanup => 0,
                _ => panic!("unexpected {event:?}"),
            }
        });
        assert_eq!(ret, 0x5C5894);
        assert_eq!(env.dword_5c3a24, 0x77);
        assert_eq!(env.dword_5c58f4, 1);
        assert_eq!(env.dword_5c5784, 1);
        assert_eq!(env.off_5c5890, 0xCAFE);
        assert_eq!(
            log,
            vec![
                Sub559750Event::InitSub555490(7),
                Sub559750Event::GetSystemMetrics(63),
                Sub559750Event::WsaStartup(0x101),
                Sub559750Event::Socket {
                    af: 2,
                    kind: 1,
                    protocol: 0
                },
                Sub559750Event::Probe(0xA11E40),
                Sub559750Event::CloseSocket(0x12),
                Sub559750Event::WsaCleanup,
            ]
        );

        // Already initialised: no calls at all.
        let mut env = Sub559750Env {
            dword_5c3a24: 0x99,
            dword_5c58f4: 1,
            dword_5c5784: 4,
            off_5c5890: 0x10,
        };
        assert_eq!(
            sub_559750_upgrade(0xCAFE, 7, &mut env, |_| panic!("no calls")),
            0x5C5894
        );
        assert_eq!(env.dword_5c5784, 4);

        // Metrics gate closed: stays uninitialised.
        let mut env = Sub559750Env {
            dword_5c3a24: 0x99,
            ..Default::default()
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_559750_upgrade(1, 0, &mut env, |event| {
                log.push(event);
                match event {
                    Sub559750Event::GetSystemMetrics(63) => 0,
                    _ => panic!(),
                }
            }),
            0
        );
        assert_eq!(log, vec![Sub559750Event::GetSystemMetrics(63)]);
        assert_eq!(env.dword_5c58f4, 0);

        // Successful socket without a probe result: close + cleanup, no publish.
        let mut env = Sub559750Env {
            dword_5c3a24: 0x99,
            dword_5c5784: 4,
            off_5c5890: 0x10,
            ..Default::default()
        };
        let mut log = Vec::new();
        assert_eq!(
            sub_559750_upgrade(0xCAFE, 0, &mut env, |event| {
                log.push(event);
                match event {
                    Sub559750Event::GetSystemMetrics(63) => 1,
                    Sub559750Event::WsaStartup(0x101) => 0,
                    Sub559750Event::Socket { .. } => 0x12,
                    Sub559750Event::Probe(0xA11E40) => 0,
                    Sub559750Event::CloseSocket(0x12) => 0,
                    Sub559750Event::WsaCleanup => 0,
                    _ => panic!(),
                }
            }),
            0
        );
        assert_eq!(env.dword_5c58f4, 0);
        assert_eq!(env.dword_5c5784, 4);
        assert_eq!(env.off_5c5890, 0x10);
        assert!(log.contains(&Sub559750Event::CloseSocket(0x12)));
        assert!(log.contains(&Sub559750Event::WsaCleanup));
    }

    #[test]
    fn retail_align_upgrade29_sub_5450de_gate_alloc_and_rdtsc() {
        let mut qword = [1u32, 2];
        let mut depth = 5;
        let mut cell = 9;
        let outcome = sub_5450de_upgrade(
            0x1234,
            0x5678,
            false,
            &mut qword,
            &mut depth,
            &mut cell,
            || panic!("alloc gated"),
            || panic!("rdtsc gated"),
        );
        assert_eq!(outcome.ret, 0x1234);
        assert_eq!(outcome.depth, 5);
        assert_eq!(outcome.qword_9e690c, [1, 2]);
        assert_eq!(qword, [1, 2]);
        assert_eq!(cell, 9);
        assert!(outcome.header.is_none());

        let mut qword = [0u32; 2];
        let mut depth = 5;
        let mut cell = 9;
        let outcome = sub_5450de_upgrade(
            0x1234,
            0x5678,
            true,
            &mut qword,
            &mut depth,
            &mut cell,
            || 0,
            || panic!("rdtsc only for a slot"),
        );
        assert_eq!(outcome.ret, 0);
        assert_eq!(outcome.depth, 5);
        assert_eq!(outcome.slot_ptr, 0);
        assert_eq!(outcome.qword_9e690c, [0x1234, 0x5678]);
        assert_eq!(qword, [0x1234, 0x5678]);
        assert_eq!(cell, 0);
        assert!(outcome.header.is_none());

        let mut qword = [0u32; 2];
        let mut depth = 5;
        let mut cell = 9;
        let outcome = sub_5450de_upgrade(
            0x1234,
            0x5678,
            true,
            &mut qword,
            &mut depth,
            &mut cell,
            || 0x8000,
            || 0x1122_3344_5566_7788,
        );
        assert_eq!(outcome.ret, 0x5566_7788);
        assert_eq!(outcome.depth, 6);
        assert_eq!(outcome.slot_ptr, 0x8000);
        assert_eq!(cell, 0x8000);
        assert_eq!(outcome.header, Some([0x1230, 0x1122_3344, 0x5566_7788]));
        assert_eq!(qword, [0x1234, 0x5678]);
        assert_eq!(depth, 6);
    }

    #[test]
    fn retail_align_upgrade29_sub_5223f0_positions_and_fields() {
        let mut objects = [
            Sub5223f0Object {
                field_f0: 0,
                field_f8: 0xAA,
                byte4: 1,
            },
            Sub5223f0Object {
                field_f0: 0,
                field_f8: 0xBB,
                byte4: 2,
            },
        ];
        let mut prepared = Vec::new();
        let mut emitted = Vec::new();
        let ret = sub_5223f0_upgrade(
            &mut objects,
            3,
            0.5,
            5,
            0x99,
            |i| prepared.push(i),
            |i, index, base, vector| {
                emitted.push((i, index, base, vector));
            },
        );
        assert_eq!(ret, 2);
        assert_eq!(prepared, vec![0, 1]);
        assert_eq!(
            emitted,
            vec![(0, 5, 0x99, [3.5, 0.0, 0.0]), (1, 5, 0x99, [3.5, 0.0, 2.0]),]
        );
        assert_eq!(objects[0].field_f0, 0xAA);
        assert_eq!(objects[1].field_f0, 0xBB);
        assert_eq!(objects[0].byte4, 0);
        assert_eq!(objects[1].byte4, 0);

        assert_eq!(
            sub_5223f0_upgrade(&mut [], 0, 0.0, 0, 0, |_| panic!(), |_, _, _, _| panic!(),),
            0
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_539090_turns_and_loop_result() {
        let angle = 0.125f32;
        let cos = nfs4_engine::retail_math::retail_cos_turns(angle) as f32;
        let sin = nfs4_engine::retail_math::retail_sin_turns(angle) as f32;
        let mut count = 0;
        let r = sub_539090_upgrade(0x10, 0x20, 0, angle, |_, _, _, _, _, _| {
            count += 1;
            1
        });
        assert_eq!(r, cos.to_bits() as i32);
        assert_eq!(count, 0);

        let mut calls = Vec::new();
        let r = sub_539090_upgrade(0x10, 0x20, 2, angle, |h, a2, f, v4, v5, extra| {
            calls.push((h, a2, f, v4, v5, extra));
            if calls.len() == 1 {
                7
            } else {
                0
            }
        });
        assert_eq!(r, 0);
        assert_eq!(calls.len(), 2);
        assert_eq!(
            calls[0],
            (0x10, 0x20, 1.0, [cos, 0.0, sin], [sin, 0.0, cos], 0.0)
        );
        assert_eq!(calls[1], calls[0]);

        assert_eq!(
            sub_539090_upgrade(0x10, 0x20, 1, angle, |_, _, _, _, _, _| 9),
            9
        );
        let mut count = 0;
        assert_eq!(
            sub_539090_upgrade(0x10, 0x20, 3, angle, |_, _, _, _, _, _| {
                count += 1;
                if count == 3 {
                    8
                } else {
                    9
                }
            }),
            8
        );
    }

    #[test]
    fn retail_align_upgrade29_sub_513e80_modes_and_buffers() {
        let mut bufs = Sub513e80Bufs {
            name: [0xEE; 32],
            key: [0xEE; 8],
        };
        let mut out = 7;
        assert_eq!(
            sub_513e80_upgrade(
                0,
                &mut out,
                "alice",
                "bob",
                false,
                &mut bufs,
                |_, _| panic!(),
                || panic!(),
            ),
            0
        );
        assert_eq!(out, 0);
        let mut out = 0;
        assert_eq!(
            sub_513e80_upgrade(
                3,
                &mut out,
                "",
                "",
                false,
                &mut bufs,
                |_, _| panic!(),
                || panic!(),
            ),
            0
        );
        assert_eq!(out, 1);

        let mut out = 0;
        let mut classified = 0;
        let mut finished = 0;
        let ret = sub_513e80_upgrade(
            1,
            &mut out,
            "alice",
            "bob",
            false,
            &mut bufs,
            |key, out| {
                classified += 1;
                assert_eq!(&key[..4], b"bob\0");
                *out = 3;
                0x42
            },
            || finished += 1,
        );
        assert_eq!(ret, 0x42);
        assert_eq!(out, 3);
        assert_eq!(classified, 1);
        assert_eq!(finished, 1);
        assert_eq!(&bufs.name[..6], b"alice\0");
        assert_eq!(bufs.name[6], 0);
        assert_eq!(bufs.key, [0u8; 8]);

        // With an account the key buffer is kept.
        let mut out = 0;
        let mut key_seen = [0u8; 8];
        let ret = sub_513e80_upgrade(
            1,
            &mut out,
            "alice",
            "ABCDEFGHIJ",
            true,
            &mut bufs,
            |key, _| {
                key_seen = *key;
                5
            },
            || {},
        );
        assert_eq!(ret, 5);
        assert_eq!(key_seen, *b"ABCDEFGH");
        assert_eq!(bufs.key, *b"ABCDEFGH");

        // Empty name stops before the classify/finish calls.
        let mut out = 7;
        let ret = sub_513e80_upgrade(
            1,
            &mut out,
            "",
            "bob",
            false,
            &mut bufs,
            |_, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn retail_align_upgrade29_sub_51db80_send_plan_variants() {
        let mut events = Vec::new();
        let ret = sub_51db80_upgrade(0x10, 0x100, 0x55, -5, 0, 0, 1, 3, 0, |event| {
            events.push(event);
            0
        });
        assert_eq!(ret, 0x10);
        assert!(events.is_empty());

        assert_eq!(
            sub_51db80_upgrade(0x10, 0x100, 0x55, 0, 1, 0, 1, 3, 0, |event| {
                events.push(event);
                0
            },),
            0x55
        );
        assert_eq!(
            events,
            vec![
                Sub51db80Event::QueueLoop { eax: 2, edx: 0x109 },
                Sub51db80Event::QueueLoop { eax: 1, edx: 0x105 },
                Sub51db80Event::QueueLoop { eax: 0, edx: 0x101 },
            ]
        );

        events.clear();
        assert_eq!(
            sub_51db80_upgrade(0x10, 0x100, 0x55, -5, 1, 1, 1, 3, 0, |event| {
                events.push(event);
                match event {
                    Sub51db80Event::QueueA { .. } => 0x10002,
                    _ => 0,
                }
            },),
            0x55
        );
        assert_eq!(
            events,
            vec![
                Sub51db80Event::Prepare(-5),
                Sub51db80Event::Lock,
                Sub51db80Event::QueueA {
                    eax: 0x10,
                    edx: 0x102
                },
                Sub51db80Event::ApplyA { eax: 2 },
                Sub51db80Event::Unlock,
            ]
        );

        events.clear();
        assert_eq!(
            sub_51db80_upgrade(0x10, 0x100, 0x55, 7, 1, 0, 0, 0, 0, |event| {
                events.push(event);
                0
            },),
            0x55
        );
        assert_eq!(
            events,
            vec![
                Sub51db80Event::Prepare(7),
                Sub51db80Event::QueueB { eax: 1, edx: 0x102 },
            ]
        );
        events.clear();
        assert_eq!(
            sub_51db80_upgrade(0x10, 0x100, 0x55, 0, 1, 1, 0, 0, 9, |event| {
                events.push(event);
                0
            },),
            0x55
        );
        assert_eq!(
            events.last(),
            Some(&Sub51db80Event::QueueB { eax: 0, edx: 0x102 })
        );
    }

    fn parse_decimal(input: &[u8], pos: usize) -> (i32, usize) {
        let mut p = pos;
        let mut sign = 1i32;
        if input.get(p) == Some(&b'-') {
            sign = -1;
            p += 1;
        }
        let start = p;
        while matches!(input.get(p), Some(b'0'..=b'9')) {
            p += 1;
        }
        if start == p {
            return (0, pos);
        }
        let text = std::str::from_utf8(&input[start..p]).unwrap();
        (text.parse::<i32>().unwrap() * sign, p)
    }

    #[test]
    fn retail_align_upgrade29_sub_557c60_parse_loop_and_word() {
        let ten = b"1,2,3,4,5,6,7,8,9,10\0";
        let out = sub_557c60_upgrade(ten, 0x1234_5678, parse_decimal);
        assert_eq!(out.ret, 1);
        assert_eq!(&out.bytes[..10], &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(out.word_at_10, Some(0x7856));
        assert_eq!(&out.bytes[10..12], &[0x56, 0x78]);

        let nine = b"1,2,3,4,5,6,7,8,9\0";
        let out = sub_557c60_upgrade(nine, 0x1234_5678, parse_decimal);
        assert_eq!(out.ret, 0);
        assert_eq!(out.word_at_10, None);

        let too_big = b"1,2,3,4,5,6,7,8,9,300\0";
        let out = sub_557c60_upgrade(too_big, 0x1234_5678, parse_decimal);
        assert_eq!(out.ret, 0);
        assert_eq!(out.word_at_10, None);

        let negative = b"1,2,3,4,5,6,7,8,9,-1\0";
        let out = sub_557c60_upgrade(negative, 0x1234_5678, parse_decimal);
        assert_eq!(out.ret, 0);
        assert_eq!(out.word_at_10, None);

        let out = sub_557c60_upgrade(b"\0", 0x1234_5678, parse_decimal);
        assert_eq!(out.ret, 0);

        // The iteration counter advances even when the parser does not move;
        // after ten iterations the word is written and the bytes stay zero.
        let stalled = b"xxxxxxxxxx\0";
        let out = sub_557c60_upgrade(stalled, 0x1234_5678, |_, pos| (0, pos));
        assert_eq!(out.ret, 1);
        assert_eq!(&out.bytes[..10], &[0u8; 10]);
        assert_eq!(out.word_at_10, Some(0x7856));
    }

    #[test]
    fn retail_align_upgrade29_sub_542520_weather_names_and_free() {
        let mut paths = Vec::new();
        let mut named = Vec::new();
        let mut freed = Vec::new();
        let ret = sub_542520_upgrade(
            "TR",
            3,
            |path| {
                paths.push(path.to_string());
                0
            },
            |handle, name, dest, len, zero| {
                named.push((handle, name.to_string(), dest, len, zero));
                if name.starts_with("DRP") {
                    0x101
                } else {
                    0x102
                }
            },
            |handle| freed.push(handle),
        );
        assert_eq!(ret, 0x102);
        assert_eq!(paths, vec!["TRweather.fsh"]);
        assert_eq!(
            named,
            vec![
                (0, "DRP3".to_string(), 0x8B1C3C, 0x20, 0),
                (0, "SPL3".to_string(), 0x8B1C30, 0x20, 0),
            ]
        );
        assert!(freed.is_empty());

        // A non-zero handle is freed and makes the function return 0.
        named.clear();
        let ret = sub_542520_upgrade(
            "UK",
            2,
            |path| {
                assert_eq!(path, "UKweather.fsh");
                0x11
            },
            |handle, name, _, _, _| {
                assert_eq!(handle, 0x11);
                named.push((handle, name.to_string(), 0, 0, 0));
                0x102
            },
            |handle| freed.push(handle),
        );
        assert_eq!(ret, 0);
        assert_eq!(freed, vec![0x11]);
        assert_eq!(
            named,
            vec![
                (0x11, "DRP2".to_string(), 0, 0, 0),
                (0x11, "SPL2".to_string(), 0, 0, 0),
            ]
        );

        // No id: neither lookup runs; a zero handle returns 0.
        named.clear();
        freed.clear();
        assert_eq!(
            sub_542520_upgrade(
                "TR",
                0,
                |_| 0,
                |_, _, _, _, _| panic!("no id"),
                |_| freed.push(1),
            ),
            0
        );
        assert!(named.is_empty());
        assert!(freed.is_empty());
    }

    #[test]
    fn retail_align_upgrade29_sub_563830_index_fastpath_and_readfile() {
        let mut errnos = Vec::new();
        let mut locked = 0;
        let ret = sub_563830_upgrade(
            -1,
            5,
            &[10, 20, 30],
            0x900,
            0x100,
            true,
            || locked += 1,
            |_| panic!(),
            || panic!(),
            |_, _, _, _| panic!(),
            |_| panic!(),
            |e| errnos.push(e),
            || panic!(),
        );
        assert_eq!(ret, -1);
        assert_eq!(errnos, vec![4]);
        assert_eq!(locked, 0);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_563830_upgrade(
            2,
            5,
            &[10, 20, 30],
            0x900,
            0x100,
            true,
            || log.borrow_mut().push("lock".to_string()),
            |index| {
                assert_eq!(index, 2);
                1
            },
            || {
                log.borrow_mut().push("fast".to_string());
                0x77
            },
            |_, _, _, _| panic!("fast path taken"),
            |index| log.borrow_mut().push(format!("unlock {index}")),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 0x77);
        assert_eq!(*log.borrow(), vec!["lock", "fast", "unlock 2"]);

        log.borrow_mut().clear();
        let mut read_args = None;
        let ret = sub_563830_upgrade(
            2,
            5,
            &[10, 20, 30],
            0x900,
            0x100,
            true,
            || log.borrow_mut().push("lock".to_string()),
            |_| 0,
            || panic!("fast read skipped"),
            |handle, buffer, count, index| {
                read_args = Some((handle, buffer, count, index));
                Some(0x55)
            },
            |index| log.borrow_mut().push(format!("unlock {index}")),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 0x55);
        assert_eq!(read_args, Some((30, 0x900, 0x100, 2)));
        assert_eq!(*log.borrow(), vec!["lock", "unlock 2"]);

        let mut errnos = Vec::new();
        let ret = sub_563830_upgrade(
            5,
            5,
            &[0, 0, 0, 0, 0, 44],
            0,
            0,
            false,
            || {},
            |_| panic!("fast disabled"),
            || panic!(),
            |handle, _, _, _| {
                assert_eq!(handle, 44);
                None
            },
            |_| {},
            |_| {},
            || {
                errnos.push(1);
                -2
            },
        );
        assert_eq!(ret, -2);
        assert_eq!(errnos, vec![1]);
        assert_eq!(
            sub_563830_upgrade(
                6,
                5,
                &[],
                0,
                0,
                false,
                || panic!(),
                |_| panic!(),
                || panic!(),
                |_, _, _, _| panic!(),
                |_| panic!(),
                |e| errnos.push(e),
                || panic!(),
            ),
            -1
        );
        assert_eq!(errnos, vec![1, 4]);
    }

    #[test]
    fn retail_align_upgrade29_sub_5224e0_dedup_and_release() {
        let mut objects = [
            Sub5224e0Object {
                field_1e8: 5,
                field_300: 9,
            },
            Sub5224e0Object {
                field_1e8: 5,
                field_300: 0,
            },
            Sub5224e0Object {
                field_1e8: 0,
                field_300: 7,
            },
        ];
        let mut count = 3u32;
        let mut frees = Vec::new();
        let mut releases = Vec::new();
        let ret = sub_5224e0_upgrade(
            &mut objects,
            &mut count,
            |v| frees.push(v),
            |v| releases.push(v),
        );
        assert_eq!(ret, 3);
        assert_eq!(count, 0);
        assert_eq!(frees, vec![5]);
        assert_eq!(releases, vec![9, 7]);
        assert_eq!(objects[0].field_1e8, 5);
        assert_eq!(objects[1].field_1e8, 0);
        assert_eq!(objects[0].field_300, 0);
        assert_eq!(objects[2].field_300, 0);

        let mut count = 0u32;
        assert_eq!(
            sub_5224e0_upgrade(&mut objects, &mut count, |_| panic!(), |_| panic!()),
            0
        );
        assert_eq!(count, 0);
    }

    #[test]
    fn retail_align_upgrade29_sub_567e60_tags_and_sign_bytes() {
        let mut entry = Sub567e60Entry {
            kind: 3,
            byte6: 0xEE,
            byte8: 0x11,
            byte9: 0x22,
            word_a: 0,
        };
        let ret = sub_567e60_upgrade(
            &mut entry,
            1,
            0x1234,
            3,
            -2,
            (0x12, 0x34),
            |a1, a2, a3| {
                assert_eq!((a1, a2, a3), (1, 0x1234, 3));
                0x11
            },
            |_, _| panic!(),
            |_, _, _, _| panic!(),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 0x11);
        assert_eq!(entry.word_a, 0x1234);
        assert_eq!(entry.byte6, 0);

        let mut entry = Sub567e60Entry {
            kind: 0,
            byte6: 0xEE,
            byte8: 0x11,
            byte9: 0x22,
            word_a: 0,
        };
        let mut finalized = None;
        let ret = sub_567e60_upgrade(
            &mut entry,
            1,
            0x1234,
            3,
            -3,
            (0, 0),
            |_, _, _| panic!(),
            |a2, table| {
                assert_eq!((a2, table), (0x1234, -3));
                (0xAA, 0xBB)
            },
            |_, _, _, _| panic!(),
            |a1, edx, ebx| {
                finalized = Some((a1, edx, ebx));
                0x22
            },
        );
        assert_eq!(ret, 0x22);
        assert_eq!(finalized, Some((1, 0xBB, 0xAA)));
        assert_eq!(entry.byte6, 0);

        let mut entry = Sub567e60Entry {
            kind: 2,
            byte6: 0xEE,
            byte8: 0x11,
            byte9: 0x22,
            word_a: 0,
        };
        assert_eq!(
            sub_567e60_upgrade(
                &mut entry,
                1,
                0x1234,
                3,
                -3,
                (0, 0),
                |_, _, _| panic!(),
                |_, _| (1, 2),
                |_, _, _, _| panic!(),
                |_, _, _| 0x22,
            ),
            0x22
        );

        let mut entry = Sub567e60Entry {
            kind: 1,
            byte6: 0xEE,
            byte8: 0x11,
            byte9: 0x22,
            word_a: 0,
        };
        finalized = None;
        let ret = sub_567e60_upgrade(
            &mut entry,
            1,
            0x1234,
            3,
            -3,
            (0, 0),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |a2, table, byte8, byte9| {
                assert_eq!((a2, table, byte8, byte9), (0x1234, -3, 0x11, 0x22));
                (0xCC, 0xDD)
            },
            |a1, edx, ebx| {
                finalized = Some((a1, edx, ebx));
                0x33
            },
        );
        assert_eq!(ret, 0x33);
        assert_eq!(entry.byte8, 0xDD);
        assert_eq!(entry.byte9, 0xCC);
        assert_eq!(finalized, Some((1, 0xDD, 0xCC)));

        let mut entry = Sub567e60Entry {
            kind: 7,
            byte6: 0xEE,
            byte8: 0x11,
            byte9: 0x22,
            word_a: 0,
        };
        finalized = None;
        let ret = sub_567e60_upgrade(
            &mut entry,
            1,
            0x1234,
            3,
            -3,
            (0x12, 0x34),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _| panic!(),
            |a1, edx, ebx| {
                finalized = Some((a1, edx, ebx));
                0x44
            },
        );
        assert_eq!(ret, 0x44);
        assert_eq!(finalized, Some((1, 0x34, 0x12)));
        assert_eq!(entry.byte6, 0);
    }
}
