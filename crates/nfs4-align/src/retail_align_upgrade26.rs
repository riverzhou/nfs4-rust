//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Each model follows the Hex-Rays listing in `re/decompiled/all/*.c` and the
//! retail x86 call sites/constants in `nfs4.exe`. External globals and helper
//! routines are injected as closures so tests can pin down call order,
//! arguments and the return value of every branch.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0042E4A0 - one frame of the 128-step update loop
// ---------------------------------------------------------------------------

/// `sub_42E4A0`: refresh once, run the stage hook, call `54AFF0`, then run
/// `54A5F0(i)` for `i = 0..128` (the shared refresh is called with eax=i).
/// `5CF094` adds a `42E750` call, and state `5CEA70 == 3` finally dispatches
/// `41F4C0(100, dword_7C3CF0)`. Without those branches the returned value is
/// the last `i`, 127.
pub fn sub_42e4a0_upgrade(
    flag_5cf094: bool,
    state_5cea70: i32,
    value_7c3cf0: i32,
    mut refresh: impl FnMut(u32),
    mut stage_hook: impl FnMut(),
    mut after_loop: impl FnMut() -> i32,
    mut extra_hook: impl FnMut() -> i32,
    mut dispatch: impl FnMut(i32, i32) -> i32,
) -> i32 {
    refresh(0);
    stage_hook();
    let mut result = after_loop();
    for i in 0..128u32 {
        result = i as i32;
        refresh(i);
    }
    if flag_5cf094 {
        result = extra_hook();
    }
    if state_5cea70 == 3 {
        result = dispatch(100, value_7c3cf0);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0049A5F0 - close the records.dat handle when it is present
// ---------------------------------------------------------------------------

/// `sub_49A5F0`: only acts when `dword_72B3E4` is non-zero. Builds
/// `format!("{}records.dat", sub_4FC9D0(1))`, probes it through `547DE0`,
/// calls `chmod(path, 0x180)` when the probe succeeds, then `551720` with the
/// path/handle, frees the handle and clears the global.
pub fn sub_49a5f0_upgrade(
    global_72b3e4: &mut u32,
    base_path: &str,
    mut probe: impl FnMut(&str) -> i32,
    mut chmod: impl FnMut(&str, u32),
    mut replace: impl FnMut(&str, u32, u32),
    mut free: impl FnMut(u32),
) -> Option<String> {
    if *global_72b3e4 == 0 {
        return None;
    }
    let path = format!("{base_path}records.dat");
    let handle = *global_72b3e4;
    if probe(&path) != 0 {
        chmod(&path, 0x180);
    }
    replace(&path, handle, 0x007268C);
    free(handle);
    *global_72b3e4 = 0;
    Some(path)
}

// ---------------------------------------------------------------------------
// 0x00489460 - drain the list, bump the counter, spawn twice and finish
// ---------------------------------------------------------------------------

/// `sub_489460`: `488490(this, i)` returns list nodes until NULL and
/// `4888E0(node)` releases each one. Then `488850(this)`, increment
/// `*(this+0x88)`, read `487C70(this)` twice and call `4897B0(this, n-1,
/// 0x1E)` then `4898D0(this, n-1, 1)`, followed by `488CB0(this)`; returns 1.
pub fn sub_489460_upgrade(
    this: u32,
    counter_plus_88: &mut u32,
    mut find: impl FnMut(u32, u32) -> Option<u32>,
    mut release: impl FnMut(u32),
    mut finish_a: impl FnMut(u32),
    mut count: impl FnMut(u32) -> u32,
    mut spawn_a: impl FnMut(u32, u32, u32),
    mut spawn_b: impl FnMut(u32, u32, u32),
    mut finish_b: impl FnMut(u32),
) -> i32 {
    let mut i = 0u32;
    while let Some(ptr) = find(this, i) {
        release(ptr);
        i += 1;
    }
    finish_a(this);
    *counter_plus_88 += 1;
    let first = count(this);
    spawn_a(this, first.wrapping_sub(1), 0x1e);
    let second = count(this);
    spawn_b(this, second.wrapping_sub(1), 1);
    finish_b(this);
    1
}

// ---------------------------------------------------------------------------
// 0x00404120 - road proximity gate
// ---------------------------------------------------------------------------

/// `sub_404120`: requires `v5 = *(*(racer+0x774)+0xc)` non-null,
/// `*(v5+0x10) != 0`, and the 84-byte road record at index
/// `*(racer+0xF8)` to satisfy `road+0x44 + road+0x48 <= 3`. The first helper
/// receives float 30.0 (bits `0x41F00000`), the record-index field
/// (`*(v5+0x10)`) in eax, zero and 400. Its result becomes edx for the second
/// helper `41C9C0(road_index, result)`, which yields the final decision
/// `0 < value < 104`.
pub fn sub_404120_upgrade(
    v5: u32,
    v5_plus_16: u32,
    road_index: u32,
    road_44: i32,
    road_48: i32,
    mut first_query: impl FnMut(u32, u32, u32, u32) -> i32,
    mut second_query: impl FnMut(u32, i32) -> i32,
) -> bool {
    if v5 == 0 || v5_plus_16 == 0 {
        return false;
    }
    if road_44 + road_48 > 3 {
        return false;
    }
    let first = first_query(0x41F0_0000, v5_plus_16, 0, 400);
    let second = second_query(road_index, first);
    second > 0 && second < 104
}

// ---------------------------------------------------------------------------
// 0x004C1EA0 - snapshot config.dat when the guards allow it
// ---------------------------------------------------------------------------

/// `sub_4C1EA0`: guards `825D6C == 0`, `7C4BE4 == 0`, `49E800(0x18A4, this)`
/// and `82581C == 0`. On success allocate 0x18A4 bytes (tag `0x598C6D`), copy
/// the live `0x7C3C04` block, zero the dword at +0xFE0, save
/// `format!("{}config.dat", sub_4FC9D0(1))` through `551720`, then free.
pub fn sub_4c1ea0_upgrade(
    this: u32,
    guard_825d6c: u32,
    guard_7c4be4: u32,
    guard_82581c: u32,
    snapshot: &[u8; 6308],
    base_path: &str,
    mut probe: impl FnMut(u32, u32) -> bool,
    mut allocate: impl FnMut(u32, u32) -> Option<u32>,
    mut save: impl FnMut(&str, u32, &[u8; 6308]),
    mut free: impl FnMut(u32),
) -> Option<String> {
    if guard_825d6c != 0 || guard_7c4be4 != 0 || guard_82581c != 0 {
        return None;
    }
    if !probe(0x18a4, this) {
        return None;
    }
    let handle = allocate(0x598c6d, 0x18a4)?;
    let mut buffer = *snapshot;
    buffer[0xfe0..0xfe4].copy_from_slice(&[0, 0, 0, 0]);
    let path = format!("{base_path}config.dat");
    save(&path, handle, &buffer);
    free(handle);
    Some(path)
}

// ---------------------------------------------------------------------------
// 0x004A06D0 - build the four registry strings and open the dialog
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S4a06d0Outcome {
    pub g72b640: u32,
    pub g72b644: u32,
    pub g72b64c: u32,
    pub g72b650: u32,
    pub dialog: [i32; 10],
}

/// `sub_4A06D0`: reads the registry values through the 64-bit `530080`.
/// With `a2 != 0` the order is `a2`, `0x1EA` (its high dword becomes the
/// dialog mode), `0x32E`, `0x2FD`; without `a2` the order is `0x1EA`,
/// `0x32E`, `0x2FD` and the mode is 1. The dialog call receives
/// `(mode, &72B640, &72B64C, 2, 0, &72B700, 10, 1, a1, -1)` and the function
/// returns 0.
pub fn sub_4a06d0_upgrade(a1: i32, a2: u32, mut read64: impl FnMut(u32) -> u64) -> S4a06d0Outcome {
    let mut g72b640 = 0u32;
    let mut g72b644 = 0u32;
    let mode;
    if a2 != 0 {
        g72b640 = read64(a2) as u32;
        let second = read64(0x1ea);
        g72b644 = second as u32;
        mode = (second >> 32) as u32;
    } else {
        g72b640 = read64(0x1ea) as u32;
        mode = 1;
    }
    let g72b64c = read64(0x32e) as u32;
    let g72b650 = read64(0x2fd) as u32;
    let dialog = [
        mode as i32,
        0x72b640,
        0x72b64c,
        2,
        0,
        0x72b700,
        10,
        1,
        a1,
        -1,
    ];
    S4a06d0Outcome {
        g72b640,
        g72b644,
        g72b64c,
        g72b650,
        dialog,
    }
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// 0x004410C0 - timed effect with a reset past 1.0
// ---------------------------------------------------------------------------

/// `sub_4410C0`: needs `result[0x16C]` and `result[0x170]` non-zero. If the
/// f32 at +0x164 is <= 1.0 (signed bit comparison against `0x3F800000`, i.e.
/// the `jle` after an integer `cmp`), refresh with `4414E0(eax=+0x170 value,
/// edx=result[0xc])` and add the f32 at +0x168 to +0x164; otherwise unload
/// with `43DB90(eax=result[0xc], edx=+0x170 value)`, refresh, and set +0x164
/// to 0. The result pointer is returned in all cases.
pub fn sub_4410c0_upgrade(
    result: u32,
    ptr_field_0c: u32,
    enabled_16c: u32,
    enabled_170: u32,
    time_164: &mut u32,
    step_168: u32,
    mut refresh: impl FnMut(u32, u32),
    mut unload: impl FnMut(u32, u32),
) -> u32 {
    if enabled_16c == 0 || enabled_170 == 0 {
        return result;
    }
    if (*time_164 as i32) <= 0x3f80_0000 {
        refresh(enabled_170, ptr_field_0c);
        let next = f32::from_bits(*time_164) + f32::from_bits(step_168);
        *time_164 = next.to_bits();
    } else {
        unload(ptr_field_0c, enabled_170);
        refresh(enabled_170, ptr_field_0c);
        *time_164 = 0;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004C3A20 - initialise a race slot record
// ---------------------------------------------------------------------------

/// Dwords copied from `0x005BA268` into `obj+0x3C` (7 dwords / 28 bytes).
pub const SUB_4C3A20_CONST_7: [u32; 7] = [
    0x3f80_0000,
    0,
    0x3f80_0000,
    0x3f80_0000,
    0x3f80_0000,
    0x3f80_0000,
    0x3f80_0000,
];
/// Dwords copied from `0x005C3A30` into `obj+0x58` (3 dwords / 12 bytes).
pub const SUB_4C3A20_CONST_3: [u32; 3] = [0, 0, 0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S4c3a20 {
    pub name: [u8; 11],
    pub field_14: u32,
    pub field_18: u32,
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
    pub field_38: u32,
    pub const_7: [u32; 7],
    pub field_58: [u32; 3],
    pub field_64: u32,
    pub field_68: u32,
    pub field_6c: u32,
}

impl Default for S4c3a20 {
    fn default() -> Self {
        Self {
            name: [0; 11],
            field_14: 0,
            field_18: 0,
            field_1c: 0,
            field_20: 0,
            field_24: 0,
            field_38: 0,
            const_7: [0; 7],
            field_58: [0; 3],
            field_64: 0,
            field_68: 0,
            field_6c: 0,
        }
    }
}

/// `sub_4C3A20`: fills the record in this exact order:
/// +0x14 = `4C2FF0(a2)`, +0x20 = 1, +0x64 = 0, +0x1C = 2, +0x18 = 0,
/// +0x6C = `4C3080(a2)`, +0x68 = a2, `strncpy(obj, 40A4C0(obj), 11)`,
/// +0x24 = `4C61F0(a2) & 1` (cleared when `472BE0(+0x14) == 0` or
/// `dword_7C4CFC != 0`), then `4C2D70(obj, 40A4E0(obj), 7)`, the seven dwords
/// from 0x5BA268 at +0x3C, three zero dwords at +0x58 from 0x5C3A30 and
/// +0x38 = 0. Returns obj.
pub fn sub_4c3a20_upgrade(
    obj_id: u32,
    obj: &mut S4c3a20,
    a2: u32,
    mut f_2ff0: impl FnMut(u32) -> u32,
    mut f_3080: impl FnMut(u32) -> u32,
    mut get_name: impl FnMut(u32) -> Vec<u8>,
    mut f_61f0: impl FnMut(u32) -> u32,
    mut valid_14: impl FnMut(u32) -> bool,
    flag_7c4cfc: bool,
    mut f_a4e0: impl FnMut(u32) -> u32,
    mut f_2d70: impl FnMut(u32, u32, i32),
) -> u32 {
    obj.field_14 = f_2ff0(a2);
    obj.field_20 = 1;
    obj.field_64 = 0;
    obj.field_1c = 2;
    obj.field_18 = 0;
    obj.field_6c = f_3080(a2);
    obj.field_68 = a2;
    let name = get_name(obj_id);
    obj.name.fill(0);
    let mut copied = 0usize;
    for &byte in name.iter().take(11) {
        if byte == 0 {
            break;
        }
        obj.name[copied] = byte;
        copied += 1;
    }
    obj.field_24 = f_61f0(a2) & 1;
    if !valid_14(obj.field_14) || flag_7c4cfc {
        obj.field_24 = 0;
    }
    let v3 = f_a4e0(obj_id);
    f_2d70(obj_id, v3, 7);
    obj.const_7 = SUB_4C3A20_CONST_7;
    obj.field_58 = SUB_4C3A20_CONST_3;
    obj.field_38 = 0;
    obj_id
}
// ---------------------------------------------------------------------------
// 0x004B79A0 - logo asset load
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S4b79a0 {
    pub data_188: Option<u32>,
    pub words: [u32; 4],
    pub field_120: u32,
    pub allocated_190: u32,
    pub created_16c: u32,
}

/// `sub_4B79A0`: returns 0 when the pointer at +0x188 is NULL. Otherwise
/// byte-swaps dwords 0, 0xC and 8 of that block, calls
/// `510890(block, obj+0x120, &v6, &v5)`; both outputs must be non-zero.
/// Allocates (`eax=0x5989C2`, size=v6, `ebx=0x10`) into +0x190, calls
/// `554150(obj)`, then `5542E0(eax=v5, edx=handle, ebx=v6)` into +0x16C and
/// returns 1 only when that result is non-zero.
pub fn sub_4b79a0_upgrade(
    obj_id: u32,
    obj: &mut S4b79a0,
    mut parse: impl FnMut(&mut [u32; 4], u32) -> (u32, u32),
    mut allocate: impl FnMut(u32, u32) -> Option<u32>,
    mut begin_load: impl FnMut(u32),
    mut create: impl FnMut(u32, u32, u32) -> u32,
) -> bool {
    let Some(_) = obj.data_188 else {
        return false;
    };
    obj.words[0] = obj.words[0].swap_bytes();
    obj.words[3] = obj.words[3].swap_bytes();
    obj.words[2] = obj.words[2].swap_bytes();
    let (v5, v6) = parse(&mut obj.words, obj.field_120);
    if v5 == 0 || v6 == 0 {
        return false;
    }
    let Some(handle) = allocate(0x5989c2, v6) else {
        return false;
    };
    obj.allocated_190 = handle;
    begin_load(obj_id);
    let created = create(v5, handle, v6);
    obj.created_16c = created;
    created != 0
}

// ---------------------------------------------------------------------------
// 0x00452170 - build an event record in the 0xA8-byte output
// ---------------------------------------------------------------------------

/// `sub_452170`: zeroes `0xA8` bytes at `a4` with `memset(a4, 0, 0xA8)`,
/// calls `4536F0(eax=1, edx=0, ebx=&frame)`; if it returns 0 returns false.
/// It then copies `frame[1]` into `a4[1]` and increments `frame[1]`, calls
/// `453660(eax=1, edx=0, ebx=&frame)` (false on 0), copies `a1[0]` to `a4[0]`,
/// stores `a2` at `a4[2]`, and returns `451320(a4) != 0`.
pub fn sub_452170_upgrade(
    a1_word: u32,
    a2: u32,
    a4: &mut [u32; 42],
    frame: &mut [u32],
    mut call_4536f0: impl FnMut(&mut [u32]) -> i32,
    mut call_453660: impl FnMut(&mut [u32]) -> i32,
    mut call_451320: impl FnMut(&[u32; 42]) -> i32,
) -> bool {
    a4.fill(0);
    if call_4536f0(frame) == 0 {
        return false;
    }
    let frame_one = frame.get(1).copied().unwrap_or(0);
    a4[1] = frame_one;
    if let Some(slot) = frame.get_mut(1) {
        *slot = slot.wrapping_add(1);
    }
    if call_453660(frame) == 0 {
        return false;
    }
    a4[0] = a1_word;
    a4[2] = a2;
    call_451320(a4) != 0
}

// ---------------------------------------------------------------------------
// 0x004B76A0 - inline logo block, 16-byte header and allocation
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S4b76a0 {
    pub enabled_160: bool,
    pub inline_174: [u32; 4],
    pub allocated_188: u32,
    pub created_164: u32,
}

/// `sub_4B76A0`: requires the dword at +0x160 non-zero. Byte-swaps the three
/// dwords at +0x174, +0x180 and +0x17C in that order, allocates
/// `inline[3] + 0x20` bytes with `eax=0x5989C0, ebx=0x10` into +0x188,
/// calls `554150(obj)`, then `5542E0(eax=0, edx=handle, ebx=size)` into
/// +0x164 and returns true only when that result is non-zero.
pub fn sub_4b76a0_upgrade(
    obj_id: u32,
    obj: &mut S4b76a0,
    mut allocate: impl FnMut(u32, u32) -> Option<u32>,
    mut begin_load: impl FnMut(u32),
    mut create: impl FnMut(u32, u32, u32) -> u32,
) -> bool {
    if !obj.enabled_160 {
        return false;
    }
    obj.inline_174[0] = obj.inline_174[0].swap_bytes();
    obj.inline_174[3] = obj.inline_174[3].swap_bytes();
    obj.inline_174[2] = obj.inline_174[2].swap_bytes();
    let size = obj.inline_174[3].wrapping_add(0x20);
    let Some(handle) = allocate(0x5989c0, size) else {
        return false;
    };
    obj.allocated_188 = handle;
    begin_load(obj_id);
    let created = create(0, handle, size);
    obj.created_164 = created;
    created != 0
}

// ---------------------------------------------------------------------------
// 0x004B7810 - second logo asset with stored size
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S4b7810 {
    pub data_188: Option<u32>,
    pub words: [u32; 4],
    pub field_100: u32,
    pub allocated_18c: u32,
    pub stored_184: u32,
    pub created_168: u32,
}

/// `sub_4B7810`: requires the pointer at +0x188 non-zero; byte-swaps dwords
/// 0, 0xC, 8; parses with `510890(block, obj+0x100, &v6, &v5)` and needs both
/// outputs non-zero. Allocates (`eax=0x5989C1`, size=v6, `ebx=0x10`) into
/// +0x18C, stores v6 at +0x184, calls `554150(obj)`, then
/// `5542E0(eax=v5, edx=handle, ebx=v6)` into +0x168 and returns whether that
/// result is non-zero.
pub fn sub_4b7810_upgrade(
    obj_id: u32,
    obj: &mut S4b7810,
    mut parse: impl FnMut(&mut [u32; 4], u32) -> (u32, u32),
    mut allocate: impl FnMut(u32, u32) -> Option<u32>,
    mut begin_load: impl FnMut(u32),
    mut create: impl FnMut(u32, u32, u32) -> u32,
) -> bool {
    let Some(_) = obj.data_188 else {
        return false;
    };
    obj.words[0] = obj.words[0].swap_bytes();
    obj.words[3] = obj.words[3].swap_bytes();
    obj.words[2] = obj.words[2].swap_bytes();
    let (v5, v6) = parse(&mut obj.words, obj.field_100);
    if v5 == 0 || v6 == 0 {
        return false;
    }
    let Some(handle) = allocate(0x5989c1, v6) else {
        return false;
    };
    obj.allocated_18c = handle;
    obj.stored_184 = v6;
    begin_load(obj_id);
    let created = create(v5, handle, v6);
    obj.created_168 = created;
    created != 0
}
// ---------------------------------------------------------------------------
// 0x0049F990 - centred retail text placement
// ---------------------------------------------------------------------------

/// `sub_49F990`: selectors 18 and 36 become 0 before `49F4B0(selector)`.
/// Empty/NULL text and a zero high-byte alpha (`a6 & 0xFF000000 == 0`) skip
/// every call. For `a5` 1 or 4, subtract the signed 16-bit width returned by
/// `49F240(text, selector)`; for 2 or 5 subtract that signed width divided by
/// two (truncating toward zero). Then call `49DB30(a6)` and return
/// `49E6D0(text, a2_after_subtraction, a4)`.
pub fn sub_49f990_upgrade(
    text: &[u8],
    mut a2: i32,
    mut a3: i32,
    a4: i32,
    a5: i32,
    a6: u32,
    mut select_text: impl FnMut(i32),
    mut measure: impl FnMut(&[u8], i32) -> i16,
    mut set_alpha: impl FnMut(u32),
    mut place: impl FnMut(&[u8], i32, i32) -> i32,
) -> (Option<i32>, i32) {
    if a3 == 18 || a3 == 36 {
        a3 = 0;
    }
    if text.is_empty() || text[0] == 0 || (a6 & 0xff00_0000) == 0 {
        return (None, a2);
    }
    select_text(a3);
    if a5 == 1 || a5 == 4 {
        let width = i32::from(measure(text, a3));
        a2 -= width;
    } else if a5 == 2 || a5 == 5 {
        let width = i32::from(measure(text, a3)) / 2;
        a2 -= width;
    }
    set_alpha(a6);
    let placed = place(text, a2, a4);
    (Some(placed), a2)
}

// ---------------------------------------------------------------------------
// 0x004A2010 - menu focus state and node visibility
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S4a2010State {
    pub g72b834: u32,
    pub g72b83c: u32,
    pub g72b830: u32,
    pub g72b82c: u32,
    pub g72b838: u32,
    pub g826518: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct S4a2010Node {
    pub flags: u8,
}

/// `sub_4A2010`: mirrors 72B834 into 72B83C (sets 72B838=1), mirrors 72B830
/// into 72B82C when different, and calls `4A19B0(this)` when either mirror
/// changed or the pending flag was set (clearing 72B838 first). It then looks
/// up "interior" (0x597BCB) and "slides" (0x597BD4) via `47EE80(this, name)`,
/// sets bit 0 on each, and clears bit 0 again when `472AA0(72B82C) != 0 &&
/// 826518 == 0` (interior) or `472B40(72B82C) != 0` (slides). Returns 0.
pub fn sub_4a2010_upgrade(
    this: u32,
    state: &mut S4a2010State,
    nodes: &mut [S4a2010Node; 2],
    mut lookup: impl FnMut(u32, &'static str) -> usize,
    mut reset_scene: impl FnMut(u32),
    mut interior_check: impl FnMut(u32) -> bool,
    mut slides_check: impl FnMut(u32) -> bool,
) -> i32 {
    if state.g72b834 != state.g72b83c {
        state.g72b83c = state.g72b834;
        state.g72b838 = 1;
    }
    let mut dirty = false;
    if state.g72b830 != state.g72b82c {
        state.g72b82c = state.g72b830;
        dirty = true;
    } else if state.g72b838 != 0 {
        dirty = true;
    }
    if dirty {
        state.g72b838 = 0;
        reset_scene(this);
    }
    let interior = lookup(this, "interior");
    nodes[interior].flags |= 1;
    if interior_check(state.g72b82c) && state.g826518 == 0 {
        nodes[interior].flags &= !1;
    }
    let slides = lookup(this, "slides");
    nodes[slides].flags |= 1;
    if slides_check(state.g72b82c) {
        nodes[slides].flags &= !1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00441FA0 - attraction/screenshot phase state machine
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq)]
pub struct S441fa0State {
    pub enabled_825d84: u32,
    pub state_661980: u32,
    pub flag_5b04e0: u32,
    pub f_661978_bits: u32,
    pub count_661988: i32,
    pub d_661984: u32,
    pub d_66197c: u32,
    pub key_5c3b08: u8,
    pub key_5c3ae9: u8,
    pub level_7c4ce4: u32,
}

/// `sub_441FA0`: disabled returns 0. State 0 with both key bytes set enters
/// state 1, sets 5B04E0=1, zeroes 661978/661988/661984/66197C, builds
/// `c:\T%02x` from 7C4CE4 and returns `54CE60(path)`. State 1 becomes 2 and
/// returns 1. State 2 becomes 1, returns `441CA0(7C4CE4, 100)`, adds the
/// constant 0.03125 (`0x592B52`) to 661978, increments 661988 and clears the
/// state to 0 once the count is > 31. Any other state is returned unchanged.
pub fn sub_441fa0_upgrade(
    st: &mut S441fa0State,
    mut phase_hook: impl FnMut(u32, i32) -> i32,
    mut load_track: impl FnMut(&str) -> i32,
) -> i32 {
    if st.enabled_825d84 == 0 {
        return 0;
    }
    match st.state_661980 {
        0 => {
            if st.key_5c3b08 == 0 || st.key_5c3ae9 == 0 {
                return 0;
            }
            st.state_661980 = 1;
            st.flag_5b04e0 = 1;
            st.f_661978_bits = 0;
            st.count_661988 = 0;
            st.d_661984 = 0;
            st.d_66197c = 0;
            let path = format!("c:\\T{:02x}", st.level_7c4ce4);
            load_track(&path)
        }
        1 => {
            st.state_661980 = 2;
            1
        }
        2 => {
            st.state_661980 = 1;
            let result = phase_hook(st.level_7c4ce4, 100);
            let next = f32::from_bits(st.f_661978_bits) + 0.03125;
            st.f_661978_bits = next.to_bits();
            st.count_661988 += 1;
            if st.count_661988 > 31 {
                st.state_661980 = 0;
            }
            result
        }
        other => other as i32,
    }
}

// ---------------------------------------------------------------------------
// 0x0045E2B0 - per-racer step and flag dispatch
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S45e2b0 {
    pub field_1cc: i32,
    pub byte_4: u8,
    pub byte_6: u8,
    pub field_800: u32,
    pub field_1e8: u32,
    pub byte_1d4: u8,
}

/// `sub_45E2B0`: decrement +0x1CC when positive. If byte +4 is zero return
/// the object pointer without any callback. Else `v2 = (*+0x1CC == 0)`; when
/// byte +6 is set and `82651C == 2`, `v2` is cleared when +0x800 is 1 or 4
/// and when `8527C4 != 0 && 7C4D24 != *(this+0x1E8)`. Then, in order:
/// `45E1B0(this)` if v2, `45D740(this)`, `45D8C0(this)` if (+0x1D4 & 0x40)
/// and v2, `45CF20(this)` if +0x1D4 & 0x80, and finally `4F3E40(this)` whose
/// return value is returned.
pub fn sub_45e2b0_upgrade(
    st: &mut S45e2b0,
    obj_id: u32,
    g_82651c: u32,
    g_8527c4: u32,
    g_7c4d24: u32,
    mut call_45e1b0: impl FnMut(u32) -> i32,
    mut call_45d740: impl FnMut(u32) -> i32,
    mut call_45d8c0: impl FnMut(u32) -> i32,
    mut call_45cf20: impl FnMut(u32) -> i32,
    mut call_4f3e40: impl FnMut(u32) -> i32,
) -> i32 {
    if st.field_1cc > 0 {
        st.field_1cc -= 1;
    }
    if st.byte_4 == 0 {
        return obj_id as i32;
    }
    let mut v2 = true;
    if st.field_1cc != 0 {
        v2 = false;
    }
    if st.byte_6 != 0 && g_82651c == 2 {
        if st.field_800 == 1 || st.field_800 == 4 {
            v2 = false;
        }
        if g_8527c4 != 0 && g_7c4d24 != st.field_1e8 {
            v2 = false;
        }
    }
    if v2 {
        call_45e1b0(obj_id);
    }
    call_45d740(obj_id);
    if (st.byte_1d4 & 0x40) != 0 && v2 {
        call_45d8c0(obj_id);
    }
    if (st.byte_1d4 & 0x80) != 0 {
        call_45cf20(obj_id);
    }
    call_4f3e40(obj_id)
}
// ---------------------------------------------------------------------------
// 0x004B6E70 - clean the logo state and release four slots
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S4b6e70 {
    pub dwords_160: [u32; 4],
    pub bytes: [u8; 4],
    pub dwords_198: [u32; 2],
    pub inline_174: [u8; 16],
    pub ptrs_188: [u32; 4],
    pub untouched: u32,
}

impl Default for S4b6e70 {
    fn default() -> Self {
        Self {
            dwords_160: [0; 4],
            bytes: [0; 4],
            dwords_198: [0; 2],
            inline_174: [0; 16],
            ptrs_188: [0; 4],
            untouched: 0,
        }
    }
}

/// `sub_4B6E70`: calls `554150(0x59896A)` first, then zeroes dwords
/// +0x160..+0x16C, bytes +0,+0x100,+0x120,+0x140, dwords +0x198/+0x19C and
/// memset(obj+0x174, 0, 16). Next it disposes +0x188, +0x18C, +0x190 and
/// +0x194 through `545B30(ptr)` in that order and clears each non-zero slot.
/// It returns obj.
pub fn sub_4b6e70_upgrade(
    obj_id: u32,
    obj: &mut S4b6e70,
    mut release_tag: impl FnMut(u32),
    mut free: impl FnMut(u32),
) -> u32 {
    release_tag(0x59896a);
    obj.dwords_160 = [0; 4];
    obj.bytes = [0; 4];
    obj.dwords_198 = [0; 2];
    obj.inline_174 = [0; 16];
    for slot in &mut obj.ptrs_188 {
        if *slot != 0 {
            free(*slot);
            *slot = 0;
        }
    }
    obj_id
}

// ---------------------------------------------------------------------------
// 0x0049D8F0 - load the two UI fonts for 640x480
// ---------------------------------------------------------------------------

pub const SUB_49D8F0_FILES: [&str; 2] = ["arial10b.ffn", "galext18.ffn"];

/// `sub_49D8F0`: saves `dword_5C3998`, sets it to 16, calls `49D850(this)`,
/// then for i in 0..2 builds `format!("{}{}", 4FC9D0(9), file[i])` using the
/// two 16-byte-strided table entries at 0x5B8484 (`arial10b.ffn`,
/// `galext18.ffn`), loads through `548540(path, 0x10)` into entry i, and for
/// a non-zero handle calls `5522A0(handle)` into the second table,
/// `552550(handle2, 6, 1)` and `552AA0(handle2, 0, 0, 640.0, 480.0)`. Restores
/// the global and returns the old value.
pub fn sub_49d8f0_upgrade(
    this: u32,
    global_5c3998: &mut u32,
    entries_5b8488: &mut [u32; 2],
    handles_5b8490: &mut [u32; 2],
    mut base_path: impl FnMut(u32) -> String,
    mut prepare: impl FnMut(u32),
    mut load_file: impl FnMut(&str) -> u32,
    mut image_create: impl FnMut(u32) -> u32,
    mut image_set: impl FnMut(u32, i32, i32),
    mut image_rect: impl FnMut(u32, f32, f32, f32, f32),
) -> u32 {
    let old = *global_5c3998;
    *global_5c3998 = 16;
    prepare(this);
    for i in 0..2 {
        let base = base_path(9);
        let path = format!("{}{}", base, SUB_49D8F0_FILES[i]);
        let handle = load_file(&path);
        entries_5b8488[i] = handle;
        if handle != 0 {
            let image = image_create(handle);
            handles_5b8490[i] = image;
            image_set(image, 6, 1);
            image_rect(image, 0.0, 0.0, 640.0, 480.0);
        }
    }
    *global_5c3998 = old;
    old
}

// ---------------------------------------------------------------------------
// 0x004438E0 - install seven car-physics handlers
// ---------------------------------------------------------------------------

/// The `(name, handler)` pairs bound by `sub_4438E0` in retail order.
pub const SUB_4438E0_HANDLERS: [(&str, u32); 7] = [
    ("CE_ENGINETUNE", 0x0044_2F80),
    ("CE_BRAKEBAL", 0x0044_3010),
    ("CE_STEERINGSPD", 0x0044_30A0),
    ("CE_BGRRATS", 0x0044_3130),
    ("CE_SUSPENSION", 0x0044_31C0),
    ("CE_AERODYN", 0x0044_3250),
    ("CE_TIRES", 0x0044_32E0),
];

/// `sub_4438E0`: for each of the seven physics keys in table order, calls
/// `47EE80(this, key)`; a non-zero node is registered with
/// `4BC840(node, handler)` using the handler constants above. After the seven
/// lookups it always calls `443370(this)` then `4435C0(this)` and returns 0.
pub fn sub_4438e0_upgrade(
    this: u32,
    mut lookup: impl FnMut(u32, &'static str) -> Option<u32>,
    mut bind: impl FnMut(u32, u32),
    mut finish_a: impl FnMut(u32),
    mut finish_b: impl FnMut(u32),
) -> i32 {
    for (name, handler) in SUB_4438E0_HANDLERS {
        if let Some(node) = lookup(this, name) {
            bind(node, handler);
        }
    }
    finish_a(this);
    finish_b(this);
    0
}

// ---------------------------------------------------------------------------
// 0x004979C0 - selector-dependent pause resume path
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S4979c0State {
    pub dword_7c4bec: i32,
    pub dword_826518: u32,
    pub word_82650e: u16,
    pub word_82650c: u16,
    pub dword_82651c: u32,
    pub dword_7c4d40: u32,
}

/// `sub_4979C0`: the gate requires `dword_7C4BEC > 1`, `dword_826518 != 0` and
/// `word_82650E == 0`; otherwise returns eax unchanged (the caller's `this`).
/// With `word_82650C != 0` it calls `4FBF90(0x3C, 0x21, 0)` and, when
/// `dword_82651C == 2`, returns `517360(0x17, 0, 0)` instead. Without 50C:
/// `82651C == 2` sets 82650E=1 and returns `517360(0x17, 0, 0)`; the other
/// branch saves `dword_7C4D40`, calls `4FBAE0(old)`, restores the global and
/// returns the saved value.
pub fn sub_4979c0_upgrade(
    this: u32,
    state: &mut S4979c0State,
    mut call_4fbf90: impl FnMut(u32, u32, u32) -> u32,
    mut call_517360: impl FnMut(u32, u32, u32) -> u32,
    mut call_4fbae0: impl FnMut(u32) -> u32,
) -> u32 {
    if state.dword_7c4bec <= 1 || state.dword_826518 == 0 || state.word_82650e != 0 {
        return this;
    }
    if state.word_82650c != 0 {
        let result = call_4fbf90(0x3c, 0x21, 0);
        if state.dword_82651c == 2 {
            return call_517360(0x17, 0, 0);
        }
        return result;
    }
    if state.dword_82651c == 2 {
        state.word_82650e = 1;
        return call_517360(0x17, 0, 0);
    }
    let saved = state.dword_7c4d40;
    call_4fbae0(saved);
    state.dword_7c4d40 = saved;
    saved
}
// ---------------------------------------------------------------------------
// 0x0047A2D0 - change the active player profile when requested
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S47a2d0 {
    pub flags_08: u8,
    pub field_80: u32,
}

/// `sub_47A2D0`: returns 1 unless bit 0x20 at +8 is set; bit 0x80 or 1 also
/// returns 1. It then calls `492430(this, "Cr_show")` and `54A970()`. When
/// the comparison succeeds the slot is `dword_68BFD4[0]`; otherwise it is
/// `dword_7C4B40` when +0x80 is zero and `dword_7C4B94` when non-zero.
/// A slot is rejected (returns 0 after setting +8 bit 0x80 and clearing
/// 0x20) when `472EA0(slot) != 0`, `473090(slot) == 0`, or
/// `4730C0(slot) < 0`. Otherwise, if `473180(slot, +0x80) != v5`,
/// `4731F0(slot, +0x80, v5)` runs and `44F0F0("player changing cars, color
/// index reset\n")` is called; the function returns 1.
pub fn sub_47a2d0_upgrade(
    this: u32,
    state: &mut S47a2d0,
    dword_68bfd4: u32,
    dword_7c4b40: u32,
    dword_7c4b94: u32,
    mut key_compare: impl FnMut(u32, &'static str),
    mut equal: impl FnMut() -> bool,
    mut rejected_472ea0: impl FnMut(u32) -> bool,
    mut slot_count_473090: impl FnMut(u32) -> i32,
    mut slot_current_4730c0: impl FnMut(u32) -> i32,
    mut slot_read_473180: impl FnMut(u32, u32) -> i32,
    mut slot_write_4731f0: impl FnMut(u32, u32, i32),
    mut announce: impl FnMut(&'static str),
) -> i32 {
    if (state.flags_08 & 0x20) == 0 {
        return 1;
    }
    if (state.flags_08 & 0x80) != 0 {
        return 1;
    }
    if (state.flags_08 & 1) != 0 {
        return 1;
    }
    key_compare(this, "Cr_show");
    let slot = if equal() {
        dword_68bfd4
    } else if state.field_80 == 0 {
        dword_7c4b40
    } else {
        dword_7c4b94
    };
    if rejected_472ea0(slot) {
        state.flags_08 |= 0x80;
        state.flags_08 &= !0x20;
        return 0;
    }
    if slot_count_473090(slot) == 0 {
        state.flags_08 |= 0x80;
        state.flags_08 &= !0x20;
        return 0;
    }
    let current = slot_current_4730c0(slot);
    if current < 0 {
        state.flags_08 |= 0x80;
        state.flags_08 &= !0x20;
        return 0;
    }
    if slot_read_473180(slot, state.field_80) != current {
        slot_write_4731f0(slot, state.field_80, current);
        announce("player changing cars, color index reset\n");
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0047C720 - build "<profile>: <slot string>"
// ---------------------------------------------------------------------------

/// `sub_47C720`: reads the profile string with `530080(0x21D)` into
/// `byte_68C590`, appends the literal ": " from 0x59489A, then appends at most
/// `29 - strlen(buffer)` characters of the 30-byte block at
/// `0x68C640 + 30*dword_7C3C4C` (the region pointer is never NULL). Finally
/// clears `byte_68C5AD` and returns the buffer pointer. The model returns the
/// new buffer bytes and the sentinel value (always 0).
pub fn sub_47c720_upgrade(
    read_string: &mut impl FnMut(u32) -> String,
    index_7c3c4c: usize,
    blocks: &[String],
) -> (Vec<u8>, u8) {
    let source = read_string(0x21d);
    let mut buffer: Vec<u8> = source.bytes().take_while(|&b| b != 0).collect();
    buffer.extend_from_slice(b": ");
    if let Some(block) = blocks.get(index_7c3c4c) {
        let room = 29usize.saturating_sub(buffer.len());
        let extra: Vec<u8> = block.bytes().take_while(|&b| b != 0).take(room).collect();
        buffer.extend_from_slice(&extra);
    }
    (buffer, 0)
}

// ---------------------------------------------------------------------------
// 0x004C2670 - open title_<letter>.qfs
// ---------------------------------------------------------------------------

/// The 8 bytes copied from `0x005B9C60` ("EGFSIWU\0").
pub const SUB_4C2670_TITLE_LETTERS: [u8; 8] = *b"EGFSIWU\0";
/// The `54CF60` back-buffer name, from `0x00598C98`.
pub const SUB_4C2670_BACK: &str = "back";

/// `sub_4C2670`: calls `5388D0`, then reads byte `table[dword_8287B8]` from
/// the 8-byte table copied from 0x5B9C60. When `505340() != 0` and that byte
/// is zero it becomes 6 ('U'). Builds `format!("{}title_{}.qfs",
/// sub_4FC9D0(0xB), letter)` and opens via `54C4A0(path, 0x10)`. A zero
/// handle returns 0. Otherwise `54CF60(handle, "back")` feeds `535060`, whose
/// sign-extended low word is stored in `dword_741D7C`; then `538150()`,
/// `536A10(value)`, `538170()`, `545B30(handle)` run in that order and the
/// last call's result is returned.
pub fn sub_4c2670_upgrade(
    glyph_index_8287b8: u32,
    mut load_glyph_table: impl FnMut(),
    mut fallback_check_505340: impl FnMut() -> bool,
    mut base_path: impl FnMut(u32) -> String,
    mut open_file: impl FnMut(&str, u32) -> u32,
    mut get_stream: impl FnMut(u32, &str) -> u32,
    mut read_dimension: impl FnMut(u32) -> i32,
    mut begin_a: impl FnMut(),
    mut apply: impl FnMut(i32),
    mut begin_b: impl FnMut(),
    mut free: impl FnMut(u32) -> i32,
) -> i32 {
    load_glyph_table();
    let mut letter = SUB_4C2670_TITLE_LETTERS[glyph_index_8287b8 as usize];
    if fallback_check_505340() && letter == 0 {
        letter = 6;
    }
    let path = format!("{}title_{}.qfs", base_path(0xb), letter as char);
    let handle = open_file(&path, 0x10);
    if handle == 0 {
        return 0;
    }
    let stream = get_stream(handle, SUB_4C2670_BACK);
    let dimension = read_dimension(stream);
    begin_a();
    apply(dimension);
    begin_b();
    free(handle)
}

// ---------------------------------------------------------------------------
// 0x00485270 - format the three current-save summary strings
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S485270Context {
    /// dword at context+0x10E0.
    pub category: i32,
    /// dword at context+0x1120.
    pub active_index: u32,
    /// dword at context+0x10E8.
    pub field_10e8: i32,
    /// One dword per 112-byte entry at context+0x1174.
    pub entries: Vec<u32>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct S485270Output {
    pub name: Option<String>,
    pub counter: Option<String>,
    pub entry: Option<String>,
    pub freed: Option<u32>,
    pub probe: bool,
}

/// `sub_485270`: when `547DE0(this) != 0`, calls `548640(this, 0x10)` for a
/// handle and `4C6760(handle)` for the context, and always frees a non-zero
/// handle. It formats only when `0 <= category < 19`, `4C6D80(context)` and
/// `4C6E30(context)` are non-zero: `530080(category + 0x12D)` goes to
/// `byte_726EF0` ("%s"); the dword at +0x10E8 and `530080(0x20D)` are
/// formatted with "%d %s" into `unk_726F68`; and `472590(entry)` with entry
/// selected as `context + 0x1174 + 112 * *(context+0x1120)` goes to
/// `unk_726FE0` ("%s").
pub fn sub_485270_upgrade(
    this: u32,
    ctx: &S485270Context,
    mut probe_547de0: impl FnMut(u32) -> bool,
    mut get_handle_548640: impl FnMut(u32, u32) -> u32,
    mut get_context_4c6760: impl FnMut(u32) -> u32,
    mut context_check_a: impl FnMut(u32) -> bool,
    mut context_check_b: impl FnMut(u32) -> bool,
    mut read_string_530080: impl FnMut(u32) -> String,
    mut format_entry_472590: impl FnMut(u32) -> String,
    mut free: impl FnMut(u32),
) -> S485270Output {
    let mut out = S485270Output::default();
    if !probe_547de0(this) {
        return out;
    }
    out.probe = true;
    let handle = get_handle_548640(this, 0x10);
    let context_id = get_context_4c6760(handle);
    if handle == 0 {
        return out;
    }
    let category = ctx.category;
    if category >= 0 && category < 19 && context_check_a(context_id) && context_check_b(context_id)
    {
        let entry = ctx
            .entries
            .get(ctx.active_index as usize)
            .copied()
            .unwrap_or(0);
        out.name = Some(read_string_530080(category as u32 + 0x12d));
        let counter = read_string_530080(0x20d);
        out.counter = Some(format!("{} {}", ctx.field_10e8, counter));
        out.entry = Some(format_entry_472590(entry));
    }
    free(handle);
    out.freed = Some(handle);
    out
}

// ---------------------------------------------------------------------------
// 0x00466D50 - build the launcher command line tail
// ---------------------------------------------------------------------------

/// The format string at `0x00594020`.
pub const SUB_466D50_FORMAT: &str = " -PID=%u -PKG=\"%s\" -ONEXIT=\"%snfshs.exe /PatchRestart\"";

/// `sub_466D50`: copies `4FC9D0(0)` into a 256-byte buffer, truncates its
/// final byte, and calls the `826084` callback with the separate 256-byte
/// buffer at `0x686068` (size 0x100). It then reads `4FC9D0(0)` again and
/// computes the PID with `54DA40(eax=buf, edx=base)`. Finally sprintf writes
/// ` -PID=%u -PKG="%s" -ONEXIT="%snfshs.exe /PatchRestart"` into
/// `0x686168` with `(pid, truncated base, base)`. Returns the formatted
/// command line tail and the 256-byte callback buffer.
pub fn sub_466d50_upgrade(
    mut base_path: impl FnMut(u32) -> String,
    mut module_filename: impl FnMut(&mut Vec<u8>, u32),
    mut pid_of: impl FnMut(&str, &str) -> u32,
) -> (String, Vec<u8>) {
    let base_first = base_path(0);
    let mut stripped: Vec<u8> = base_first.into_bytes();
    stripped.pop();
    let mut module_buffer = vec![0u8; 256];
    module_filename(&mut module_buffer, 0x100);
    let base_second = base_path(0);
    let stripped_text = String::from_utf8_lossy(&stripped).into_owned();
    let pid = pid_of(&stripped_text, &base_second);
    let result = format!(
        " -PID={} -PKG=\"{}\" -ONEXIT=\"{}nfshs.exe /PatchRestart\"",
        pid, stripped_text, base_second
    );
    (result, module_buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn record(log: &Rc<RefCell<Vec<String>>>, text: impl Into<String>) {
        log.borrow_mut().push(text.into());
    }

    #[test]
    fn upgrade26_sub_42e4a0_refresh_sequence_and_optional_dispatch() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();
        let mut refresh = move |i: u32| record(&l, format!("refresh{i}"));
        let mut stage = move || record(&l2, "stage");
        let mut after = move || {
            record(&l3, "after");
            55
        };
        let mut extra = || 99;
        let mut dispatch = |a: i32, b: i32| {
            record(&l4, format!("dispatch {a} {b}"));
            1234
        };
        let result = sub_42e4a0_upgrade(
            false,
            0,
            0,
            &mut refresh,
            &mut stage,
            &mut after,
            &mut extra,
            &mut dispatch,
        );
        assert_eq!(result, 127);
        let got = log.borrow();
        let mut expected = vec![
            "refresh0".to_string(),
            "stage".to_string(),
            "after".to_string(),
        ];
        for i in 0..128 {
            expected.push(format!("refresh{i}"));
        }
        assert_eq!(*got, expected);
        drop(got);

        let mut noop_refresh = |_| {};
        let mut noop_stage = || {};
        let mut after2 = || 7;
        let mut extra2 = || 88;
        let mut dispatch2 = |a: i32, b: i32| {
            record(&log, format!("dispatch {a} {b}"));
            1234
        };
        let r2 = sub_42e4a0_upgrade(
            true,
            3,
            0x77,
            &mut noop_refresh,
            &mut noop_stage,
            &mut after2,
            &mut extra2,
            &mut dispatch2,
        );
        assert_eq!(r2, 1234);
        assert_eq!(
            log.borrow().last().map(String::as_str),
            Some("dispatch 100 119")
        );
    }

    #[test]
    fn upgrade26_sub_49a5f0_builds_records_path_and_replaces_handle() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();
        let mut global = 0x1234u32;
        let result = sub_49a5f0_upgrade(
            &mut global,
            "D:/NFS4/",
            |p| {
                record(&l1, format!("probe {p}"));
                1
            },
            |p, mode| record(&l2, format!("chmod {p} {mode}")),
            |p, handle, extra| record(&l3, format!("replace {p} {handle} {extra}")),
            |h| record(&l4, format!("free {h}")),
        );
        assert_eq!(result.as_deref(), Some("D:/NFS4/records.dat"));
        assert_eq!(global, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "probe D:/NFS4/records.dat",
                "chmod D:/NFS4/records.dat 384",
                "replace D:/NFS4/records.dat 4660 468620",
                "free 4660"
            ]
        );

        let mut zero = 0;
        assert!(
            sub_49a5f0_upgrade(&mut zero, "x", |_| 0, |_, _| {}, |_, _, _| {}, |_| {}).is_none()
        );
        let mut global2 = 5;
        let path = sub_49a5f0_upgrade(&mut global2, "", |_| 0, |_, _| {}, |_, _, _| {}, |_| {});
        assert_eq!(path.as_deref(), Some("records.dat"));
        assert_eq!(global2, 0);
    }

    #[test]
    fn upgrade26_sub_489460_drain_counter_and_spawn_arguments() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();
        let l5 = log.clone();
        let l6 = log.clone();
        let mut calls = 0;
        let mut counter = 41u32;
        let result = sub_489460_upgrade(
            0xCAFE,
            &mut counter,
            |this, i| {
                record(&l1, format!("find {this} {i}"));
                if i < 2 {
                    Some(0x100 + i)
                } else {
                    None
                }
            },
            |p| record(&l2, format!("release {p}")),
            |this| record(&l3, format!("finish_a {this}")),
            |this| {
                record(&l4, format!("count {this}"));
                calls += 1;
                if calls == 1 {
                    5
                } else {
                    3
                }
            },
            |this, n, tag| record(&l5, format!("spawn_a {this} {n} {tag}")),
            |this, n, tag| record(&l6, format!("spawn_b {this} {n} {tag}")),
            |this| record(&log, format!("finish_b {this}")),
        );
        assert_eq!(result, 1);
        assert_eq!(counter, 42);
        assert_eq!(
            *log.borrow(),
            vec![
                "find 51966 0",
                "release 256",
                "find 51966 1",
                "release 257",
                "find 51966 2",
                "finish_a 51966",
                "count 51966",
                "spawn_a 51966 4 30",
                "count 51966",
                "spawn_b 51966 2 1",
                "finish_b 51966"
            ]
        );
    }

    #[test]
    fn upgrade26_sub_404120_road_gate_and_queries() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let mut first = |bits, field, zero, limit| {
            record(&l1, format!("first {bits:x} {field} {zero} {limit}"));
            0x55i32
        };
        let mut second = |road, first_result| {
            record(&l2, format!("second {road} {first_result}"));
            first_result as i32 - 0x50
        };
        assert!(!sub_404120_upgrade(0, 1, 2, 1, 1, &mut first, &mut second));
        assert!(!sub_404120_upgrade(1, 0, 2, 1, 1, &mut first, &mut second));
        assert!(!sub_404120_upgrade(1, 1, 2, 4, 0, &mut first, &mut second));
        assert!(log.borrow().is_empty());
        assert!(sub_404120_upgrade(1, 1, 2, 1, 1, &mut first, &mut second));
        assert!(sub_404120_upgrade(
            1,
            1,
            0x66,
            3,
            0,
            &mut first,
            &mut second
        ));
        assert_eq!(
            *log.borrow(),
            vec![
                "first 41f00000 1 0 400",
                "second 2 85",
                "first 41f00000 1 0 400",
                "second 102 85"
            ]
        );
        assert!(!sub_404120_upgrade(
            1,
            1,
            0x66,
            3,
            0,
            |_, _, _, _| 0,
            |_, _| 104
        ));
        assert!(!sub_404120_upgrade(
            1,
            1,
            0x66,
            3,
            0,
            |_, _, _, _| 0,
            |_, _| 0
        ));
    }

    #[test]
    fn upgrade26_sub_4c1ea0_snapshot_zero_and_save() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();
        let mut snapshot = [0x5Au8; 6308];
        snapshot[0] = 0x11;
        snapshot[0xfe0] = 0xAA;
        snapshot[6307] = 0x99;
        let saved = Rc::new(RefCell::new(None));
        let saved2 = saved.clone();
        let path = sub_4c1ea0_upgrade(
            0x22,
            0,
            0,
            0,
            &snapshot,
            "C:/NFS4/",
            |size, this| {
                record(&l1, format!("probe {size} {this}"));
                true
            },
            |tag, size| {
                record(&l2, format!("alloc {tag} {size}"));
                Some(0xABC)
            },
            |p, handle, buf| {
                record(&l3, format!("save {p} {handle} {} {}", buf[0], buf[6307]));
                *saved2.borrow_mut() = Some(buf.clone());
            },
            |h| record(&l4, format!("free {h}")),
        );
        assert_eq!(path.as_deref(), Some("C:/NFS4/config.dat"));
        assert_eq!(&snapshot[0xfe0..0xfe4], &[0xAA, 0x5A, 0x5A, 0x5A]);
        assert_eq!(
            *log.borrow(),
            vec![
                "probe 6308 34",
                "alloc 5868653 6308",
                "save C:/NFS4/config.dat 2748 17 153",
                "free 2748"
            ]
        );
        let saved = saved.borrow();
        let saved = saved.as_ref().unwrap();
        assert_eq!(saved[0], 0x11);
        assert_eq!(&saved[0xfe0..0xfe4], &[0, 0, 0, 0]);
        assert_eq!(saved[6307], 0x99);
        assert!(sub_4c1ea0_upgrade(
            0,
            1,
            0,
            0,
            &snapshot,
            "",
            |_, _| true,
            |_, _| Some(1),
            |_, _, _| {},
            |_| {}
        )
        .is_none());
        assert!(sub_4c1ea0_upgrade(
            0,
            0,
            0,
            0,
            &snapshot,
            "",
            |_, _| false,
            |_, _| Some(1),
            |_, _, _| {},
            |_| {}
        )
        .is_none());
        assert!(sub_4c1ea0_upgrade(
            0,
            0,
            0,
            0,
            &snapshot,
            "",
            |_, _| true,
            |_, _| None,
            |_, _, _| {},
            |_| {}
        )
        .is_none());
    }

    #[test]
    fn upgrade26_sub_4a06d0_reads_registry_order_and_dialog_arguments() {
        let mut reads = Vec::new();
        let outcome = sub_4a06d0_upgrade(7, 0x111, |id| {
            reads.push(id);
            match id {
                0x111 => 0xAAA,
                0x1ea => (3u64 << 32) | 0x222,
                0x32e => 0x333,
                0x2fd => 0x444,
                _ => 0,
            }
        });
        assert_eq!(reads, vec![0x111, 0x1ea, 0x32e, 0x2fd]);
        assert_eq!(outcome.g72b640, 0xAAA);
        assert_eq!(outcome.g72b644, 0x222);
        assert_eq!(outcome.g72b64c, 0x333);
        assert_eq!(outcome.g72b650, 0x444);
        assert_eq!(
            outcome.dialog,
            [3, 0x72b640, 0x72b64c, 2, 0, 0x72b700, 10, 1, 7, -1]
        );

        reads.clear();
        let outcome = sub_4a06d0_upgrade(9, 0, |id| {
            reads.push(id);
            match id {
                0x1ea => (5u64 << 32) | 0xBBB,
                0x32e => 0xCCC,
                0x2fd => 0xDDD,
                _ => 0,
            }
        });
        assert_eq!(reads, vec![0x1ea, 0x32e, 0x2fd]);
        assert_eq!(outcome.g72b640, 0xBBB);
        assert_eq!(outcome.g72b644, 0);
        assert_eq!(outcome.g72b64c, 0xCCC);
        assert_eq!(outcome.g72b650, 0xDDD);
        assert_eq!(outcome.dialog[0], 1);
        assert_eq!(outcome.dialog[8], 9);
    }

    #[test]
    fn upgrade26_sub_4410c0_accumulates_resets_and_respects_one_boundary() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let mut time = 0u32;
        let result = sub_4410c0_upgrade(
            0xAAAA,
            0x55,
            1,
            0x77,
            &mut time,
            0x3e80_0000,
            |enabled, ptr| record(&l1, format!("refresh {enabled} {ptr}")),
            |ptr, enabled| record(&l2, format!("unload {ptr} {enabled}")),
        );
        assert_eq!(result, 0xAAAA);
        assert_eq!(time, 0x3e80_0000);
        assert_eq!(*log.borrow(), vec!["refresh 119 85"]);

        time = 0x3fc0_0000;
        log.borrow_mut().clear();
        let _ = sub_4410c0_upgrade(
            1,
            0x55,
            1,
            0x77,
            &mut time,
            0x3e80_0000,
            |enabled, ptr| record(&l1, format!("refresh {enabled} {ptr}")),
            |ptr, enabled| record(&l2, format!("unload {ptr} {enabled}")),
        );
        assert_eq!(time, 0);
        assert_eq!(*log.borrow(), vec!["unload 85 119", "refresh 119 85"]);

        time = 0x3f80_0000;
        log.borrow_mut().clear();
        let _ = sub_4410c0_upgrade(
            1,
            0x55,
            1,
            0x77,
            &mut time,
            0x3e80_0000,
            |enabled, ptr| record(&l1, format!("refresh {enabled} {ptr}")),
            |ptr, enabled| record(&l2, format!("unload {ptr} {enabled}")),
        );
        assert_eq!(time, 0x3fa0_0000);
        assert_eq!(*log.borrow(), vec!["refresh 119 85"]);

        let mut untouched = 0x3fc0_0000;
        log.borrow_mut().clear();
        let _ = sub_4410c0_upgrade(2, 0x55, 0, 0x77, &mut untouched, 0, |_, _| {}, |_, _| {});
        assert_eq!(untouched, 0x3fc0_0000);
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn upgrade26_sub_4c3a20_initialises_fields_name_and_constants() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let mut obj = S4c3a20::default();
        let ret = sub_4c3a20_upgrade(
            0x4C3A20,
            &mut obj,
            0x123,
            |a2| {
                log.borrow_mut().push(format!("2ff0 {a2}"));
                0x15
            },
            |a2| {
                log.borrow_mut().push(format!("3080 {a2}"));
                0x6C
            },
            |_| {
                record(&l1, "name");
                b"0123456789ABCDEF\0".to_vec()
            },
            |a2| {
                log.borrow_mut().push(format!("61f0 {a2}"));
                3
            },
            |v| {
                record(&l2, format!("valid {v}"));
                true
            },
            false,
            |id| {
                log.borrow_mut().push(format!("a4e0 {id}"));
                0x99
            },
            |id, v3, count| record(&l3, format!("2d70 {id} {v3} {count}")),
        );
        assert_eq!(ret, 0x4C3A20);
        assert_eq!(&obj.name, b"0123456789A");
        assert_eq!(obj.field_14, 0x15);
        assert_eq!(obj.field_18, 0);
        assert_eq!(obj.field_1c, 2);
        assert_eq!(obj.field_20, 1);
        assert_eq!(obj.field_24, 1);
        assert_eq!(obj.field_38, 0);
        assert_eq!(obj.field_64, 0);
        assert_eq!(obj.field_68, 0x123);
        assert_eq!(obj.field_6c, 0x6C);
        assert_eq!(obj.const_7, SUB_4C3A20_CONST_7);
        assert_eq!(obj.field_58, [0, 0, 0]);
        assert_eq!(
            *log.borrow(),
            vec![
                "2ff0 291",
                "3080 291",
                "name",
                "61f0 291",
                "valid 21",
                "a4e0 4995616",
                "2d70 4995616 153 7"
            ]
        );

        let mut other = S4c3a20::default();
        let _ = sub_4c3a20_upgrade(
            1,
            &mut other,
            2,
            |_| 1,
            |_| 2,
            |_| b"x\0".to_vec(),
            |_| 1,
            |_| false,
            false,
            |_| 3,
            |_, _, _| {},
        );
        assert_eq!(other.field_24, 0);
        let mut third = S4c3a20::default();
        let _ = sub_4c3a20_upgrade(
            1,
            &mut third,
            2,
            |_| 1,
            |_| 2,
            |_| b"x\0".to_vec(),
            |_| 1,
            |_| true,
            true,
            |_| 3,
            |_, _, _| {},
        );
        assert_eq!(third.field_24, 0);
    }

    #[test]
    fn upgrade26_sub_4b79a0_swaps_order_parse_and_loads() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let mut obj = S4b79a0 {
            data_188: Some(0x800),
            words: [0x1122_3344, 0x0102_0304, 0x5566_7788, 0x99AA_BBCC],
            field_120: 0x44,
            ..Default::default()
        };
        let ok = sub_4b79a0_upgrade(
            0x4B79A0,
            &mut obj,
            |words, field| {
                record(
                    &l1,
                    format!(
                        "parse {:08x} {:08x} {:08x} {:08x} {field}",
                        words[0], words[1], words[2], words[3]
                    ),
                );
                (0x21, 0x22)
            },
            |tag, size| {
                record(&l2, format!("alloc {tag:x} {size}"));
                Some(0x88)
            },
            |id| record(&l3, format!("begin {id}")),
            |a, handle, size| {
                record(&l3, format!("create {a} {handle} {size}"));
                0x99
            },
        );
        assert!(ok);
        assert_eq!(
            obj.words,
            [0x4433_2211, 0x0102_0304, 0x8877_6655, 0xCCBB_AA99]
        );
        assert_eq!(obj.allocated_190, 0x88);
        assert_eq!(obj.created_16c, 0x99);
        assert_eq!(
            *log.borrow(),
            vec![
                "parse 44332211 01020304 88776655 ccbbaa99 68",
                "alloc 5989c2 34",
                "begin 4946336",
                "create 33 136 34"
            ]
        );
        let mut none = S4b79a0::default();
        assert!(!sub_4b79a0_upgrade(
            1,
            &mut none,
            |_, _| (1, 1),
            |_, _| Some(1),
            |_| {},
            |_, _, _| 1
        ));
        let mut zero = S4b79a0 {
            data_188: Some(1),
            ..Default::default()
        };
        assert!(!sub_4b79a0_upgrade(
            1,
            &mut zero,
            |_, _| (0, 1),
            |_, _| Some(1),
            |_| {},
            |_, _, _| 1
        ));
        let mut noalloc = S4b79a0 {
            data_188: Some(1),
            ..Default::default()
        };
        assert!(!sub_4b79a0_upgrade(
            1,
            &mut noalloc,
            |_, _| (1, 1),
            |_, _| None,
            |_| {},
            |_, _, _| 1
        ));
    }

    #[test]
    fn upgrade26_sub_452170_zero_initialises_and_preserves_failure_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let mut a4 = [0xFFFF_FFFFu32; 42];
        let mut frame = [0u32, 7, 0, 0];
        let ok = sub_452170_upgrade(
            0xABCD,
            0x33,
            &mut a4,
            &mut frame,
            |frame| {
                record(&l1, format!("stage1 {}", frame[1]));
                1
            },
            |frame| {
                record(&l2, format!("stage2 {}", frame[1]));
                1
            },
            |out| {
                record(&l3, format!("submit {} {}", out[0], out[1]));
                1
            },
        );
        assert!(ok);
        assert_eq!(a4.len(), 42);
        assert_eq!(a4[0], 0xABCD);
        assert_eq!(a4[1], 7);
        assert_eq!(a4[2], 0x33);
        assert!(a4[3..].iter().all(|&v| v == 0));
        assert_eq!(frame[1], 8);
        assert_eq!(
            *log.borrow(),
            vec!["stage1 7", "stage2 8", "submit 43981 7"]
        );

        let mut a4b = [0xEEu32; 42];
        let mut frame_b = [0u32, 2];
        let mut first = |_: &mut [u32]| 0;
        let mut second = |_: &mut [u32]| 1;
        let mut submit = |_: &[u32; 42]| 1;
        assert!(!sub_452170_upgrade(
            1,
            2,
            &mut a4b,
            &mut frame_b,
            &mut first,
            &mut second,
            &mut submit
        ));
        assert!(a4b.iter().all(|&v| v == 0));
        assert_eq!(frame_b[1], 2);
        let mut a4c = [0xEEu32; 42];
        let mut frame_c = [0u32, 2];
        let mut first_ok = |_: &mut [u32]| 1;
        let mut second_fail = |_: &mut [u32]| 0;
        let mut submit_c = |_: &[u32; 42]| 1;
        assert!(!sub_452170_upgrade(
            1,
            2,
            &mut a4c,
            &mut frame_c,
            &mut first_ok,
            &mut second_fail,
            &mut submit_c
        ));
        assert_eq!(a4c[0], 0);
        assert_eq!(a4c[1], 2);
        assert_eq!(a4c[2], 0);
        assert_eq!(frame_c[1], 3);
    }

    #[test]
    fn upgrade26_sub_4b76a0_swaps_inline_words_and_allocates_plus_32() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let mut obj = S4b76a0 {
            enabled_160: true,
            inline_174: [0x1122_3344, 0x0102_0304, 0x5566_7788, 0x99AA_BBCC],
            ..Default::default()
        };
        let ok = sub_4b76a0_upgrade(
            0x4B76A0,
            &mut obj,
            |tag, size| {
                record(&l1, format!("alloc {tag:x} {size}"));
                Some(0x77)
            },
            |id| record(&l1, format!("begin {id}")),
            |a, handle, size| {
                record(&l1, format!("create {a} {handle} {size}"));
                0x88
            },
        );
        assert!(ok);
        assert_eq!(
            obj.inline_174,
            [0x4433_2211, 0x0102_0304, 0x8877_6655, 0xCCBB_AA99]
        );
        assert_eq!(obj.allocated_188, 0x77);
        assert_eq!(obj.created_164, 0x88);
        assert_eq!(
            *log.borrow(),
            vec![
                "alloc 5989c0 3434851001",
                "begin 4945568",
                "create 0 119 3434851001"
            ]
        );
        let mut off = S4b76a0::default();
        assert!(!sub_4b76a0_upgrade(
            1,
            &mut off,
            |_, _| Some(1),
            |_| {},
            |_, _, _| 1
        ));
        assert_eq!(off.inline_174, [0; 4]);
        let mut noalloc = S4b76a0 {
            enabled_160: true,
            inline_174: [0, 0, 0, 5],
            ..Default::default()
        };
        assert!(!sub_4b76a0_upgrade(
            1,
            &mut noalloc,
            |_, _| None,
            |_| {},
            |_, _, _| 1
        ));
        assert_eq!(noalloc.inline_174[3], 0x0500_0000);
    }

    #[test]
    fn upgrade26_sub_4b7810_parses_swapped_words_and_stores_size() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let mut obj = S4b7810 {
            data_188: Some(0x900),
            words: [0x1122_3344, 0x0102_0304, 0x5566_7788, 0x99AA_BBCC],
            field_100: 0x44,
            ..Default::default()
        };
        let ok = sub_4b7810_upgrade(
            0x4B7810,
            &mut obj,
            |words, field| {
                record(
                    &l1,
                    format!(
                        "parse {:08x} {:08x} {:08x} {:08x} {field}",
                        words[0], words[1], words[2], words[3]
                    ),
                );
                (0x31, 0x32)
            },
            |tag, size| {
                record(&l1, format!("alloc {tag:x} {size}"));
                Some(0x66)
            },
            |id| record(&l1, format!("begin {id}")),
            |a, handle, size| {
                record(&l1, format!("create {a} {handle} {size}"));
                0x77
            },
        );
        assert!(ok);
        assert_eq!(
            obj.words,
            [0x4433_2211, 0x0102_0304, 0x8877_6655, 0xCCBB_AA99]
        );
        assert_eq!(obj.allocated_18c, 0x66);
        assert_eq!(obj.stored_184, 0x32);
        assert_eq!(obj.created_168, 0x77);
        assert_eq!(
            *log.borrow(),
            vec![
                "parse 44332211 01020304 88776655 ccbbaa99 68",
                "alloc 5989c1 50",
                "begin 4945936",
                "create 49 102 50"
            ]
        );
        let mut none = S4b7810::default();
        assert!(!sub_4b7810_upgrade(
            1,
            &mut none,
            |_, _| (1, 1),
            |_, _| Some(1),
            |_| {},
            |_, _, _| 1
        ));
        let mut zero = S4b7810 {
            data_188: Some(1),
            ..Default::default()
        };
        assert!(!sub_4b7810_upgrade(
            1,
            &mut zero,
            |_, _| (1, 0),
            |_, _| Some(1),
            |_| {},
            |_, _, _| 1
        ));
    }

    #[test]
    fn upgrade26_sub_49f990_centres_by_half_or_full_measured_width() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let run =
            |text: &[u8], a2: i32, a3: i32, a5: i32, a6: u32, log: &Rc<RefCell<Vec<String>>>| {
                let l1 = log.clone();
                let l2 = log.clone();
                let l3 = log.clone();
                let l4 = log.clone();
                sub_49f990_upgrade(
                    text,
                    a2,
                    a3,
                    7,
                    a5,
                    a6,
                    |s| record(&l1, format!("select {s}")),
                    |_, s| {
                        record(&l2, format!("measure {s}"));
                        21
                    },
                    |c| record(&l3, format!("alpha {c:x}")),
                    |_, x, b| {
                        record(&l4, format!("place {x} {b}"));
                        77
                    },
                )
            };
        let (r, a2) = run(b"text", 100, 18, 1, 0xFF00_0000, &log);
        assert_eq!(r, Some(77));
        assert_eq!(a2, 79);
        assert_eq!(
            *log.borrow(),
            vec!["select 0", "measure 0", "alpha ff000000", "place 79 7"]
        );
        log.borrow_mut().clear();
        let (_, a2) = run(b"text", 100, 36, 5, 0x0100_0000, &log);
        assert_eq!(a2, 90);
        assert_eq!(
            *log.borrow(),
            vec!["select 0", "measure 0", "alpha 1000000", "place 90 7"]
        );
        log.borrow_mut().clear();
        let (_, a2) = run(b"text", 100, 4, 3, 0xFF00_0000, &log);
        assert_eq!(a2, 100);
        assert_eq!(log.borrow().len(), 3);
        log.borrow_mut().clear();
        let (r, a2) = run(b"", 5, 18, 1, 0xFFFF_FFFF, &log);
        assert_eq!((r, a2), (None, 5));
        let (r, a2) = run(b"\0x", 5, 18, 1, 0xFFFF_FFFF, &log);
        assert_eq!((r, a2), (None, 5));
        let (r, a2) = run(b"x", 5, 18, 1, 0x00FF_FFFF, &log);
        assert_eq!((r, a2), (None, 5));
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn upgrade26_sub_4a2010_reset_and_two_visibility_gates() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let mut state = S4a2010State {
            g72b834: 5,
            g72b83c: 4,
            g72b830: 9,
            g72b82c: 8,
            g72b838: 1,
            g826518: 0,
        };
        let mut nodes = [S4a2010Node::default(), S4a2010Node::default()];
        let mut lookup = |this, name| {
            record(&l1, format!("lookup {this} {name}"));
            if name == "interior" {
                0
            } else {
                1
            }
        };
        let mut reset = |this| record(&l2, format!("reset {this}"));
        let r = sub_4a2010_upgrade(
            0x55,
            &mut state,
            &mut nodes,
            &mut lookup,
            &mut reset,
            |_| true,
            |_| false,
        );
        assert_eq!(r, 0);
        assert_eq!(state.g72b83c, 5);
        assert_eq!(state.g72b82c, 9);
        assert_eq!(state.g72b838, 0);
        assert_eq!(nodes[0].flags, 0);
        assert_eq!(nodes[1].flags, 1);
        assert_eq!(
            *log.borrow(),
            vec!["reset 85", "lookup 85 interior", "lookup 85 slides"]
        );

        log.borrow_mut().clear();
        let _ = sub_4a2010_upgrade(
            1,
            &mut state,
            &mut nodes,
            &mut lookup,
            &mut reset,
            |_| true,
            |_| true,
        );
        assert_eq!(nodes[0].flags, 0);
        assert_eq!(nodes[1].flags, 0);
        assert_eq!(*log.borrow(), vec!["lookup 1 interior", "lookup 1 slides"]);

        state.g72b838 = 1;
        state.g826518 = 1;
        state.g72b830 = state.g72b82c;
        log.borrow_mut().clear();
        let _ = sub_4a2010_upgrade(
            2,
            &mut state,
            &mut nodes,
            &mut lookup,
            &mut reset,
            |_| true,
            |_| false,
        );
        assert_eq!(state.g72b838, 0);
        assert_eq!(nodes[0].flags, 1);
        assert_eq!(
            *log.borrow(),
            vec!["reset 2", "lookup 2 interior", "lookup 2 slides"]
        );

        let _ = nodes[1].flags;
        let _ = &l3;
    }

    #[test]
    fn upgrade26_sub_441fa0_state_machine_and_count_limit() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let mut st = S441fa0State::default();
        assert_eq!(sub_441fa0_upgrade(&mut st, |_, _| 0, |_| 0), 0);
        st.enabled_825d84 = 1;
        st.level_7c4ce4 = 5;
        assert_eq!(sub_441fa0_upgrade(&mut st, |_, _| 0, |_| 0), 0);
        assert_eq!(st.state_661980, 0);
        st.key_5c3b08 = 1;
        st.key_5c3ae9 = 1;
        let ret = sub_441fa0_upgrade(
            &mut st,
            |level, arg| {
                record(&l1, format!("phase {level} {arg}"));
                321
            },
            |p| {
                record(&l2, format!("load {p}"));
                44
            },
        );
        assert_eq!(ret, 44);
        assert_eq!(st.state_661980, 1);
        assert_eq!(st.flag_5b04e0, 1);
        assert_eq!(st.level_7c4ce4, 5);
        assert_eq!(*log.borrow(), vec!["load c:\\T05"]);
        assert_eq!(sub_441fa0_upgrade(&mut st, |_, _| 0, |_| 0), 1);
        assert_eq!(st.state_661980, 2);
        let ret = sub_441fa0_upgrade(
            &mut st,
            |_, _| {
                record(&l1, "phase");
                321
            },
            |_| 0,
        );
        assert_eq!(ret, 321);
        assert_eq!(st.state_661980, 1);
        assert_eq!(st.f_661978_bits, 0x3d00_0000);
        assert_eq!(st.count_661988, 1);
        st.state_661980 = 2;
        st.count_661988 = 31;
        let _ = sub_441fa0_upgrade(&mut st, |_, _| 9, |_| 0);
        assert_eq!(st.state_661980, 0);
        assert_eq!(st.count_661988, 32);
    }

    #[test]
    fn upgrade26_sub_45e2b0_vetoes_and_flag_dispatch_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mk = || {
            let log = log.clone();
            let closure = move |name: &str, id: u32| {
                record(&log, format!("{name} {id}"));
                name.len() as i32
            };
            closure
        };
        let mut c1 = mk();
        let mut c2 = mk();
        let mut c3 = mk();
        let mut c4 = mk();
        let mut c5 = mk();
        let mut st = S45e2b0 {
            field_1cc: 1,
            byte_4: 1,
            byte_6: 1,
            field_800: 1,
            field_1e8: 0x44,
            byte_1d4: 0xC0,
        };
        let r = sub_45e2b0_upgrade(
            &mut st,
            50,
            2,
            1,
            0x55,
            |id| c1("45e1b0", id),
            |id| c2("45d740", id),
            |id| c3("45d8c0", id),
            |id| c4("45cf20", id),
            |id| c5("4f3e40", id),
        );
        assert_eq!(r, 6);
        assert_eq!(st.field_1cc, 0);
        assert_eq!(*log.borrow(), vec!["45d740 50", "45cf20 50", "4f3e40 50"]);

        log.borrow_mut().clear();
        let mut st2 = S45e2b0 {
            byte_4: 1,
            field_1cc: 0,
            byte_1d4: 0xC0,
            field_800: 9,
            ..Default::default()
        };
        let _ = sub_45e2b0_upgrade(
            &mut st2,
            2,
            2,
            0,
            0,
            |id| c1("45e1b0", id),
            |id| c2("45d740", id),
            |id| c3("45d8c0", id),
            |id| c4("45cf20", id),
            |id| c5("4f3e40", id),
        );
        assert_eq!(
            *log.borrow(),
            vec!["45e1b0 2", "45d740 2", "45d8c0 2", "45cf20 2", "4f3e40 2"]
        );

        log.borrow_mut().clear();
        let mut off = S45e2b0 {
            byte_4: 0,
            ..Default::default()
        };
        let r = sub_45e2b0_upgrade(&mut off, 0x77, 2, 0, 0, |_| 1, |_| 2, |_| 3, |_| 4, |_| 5);
        assert_eq!(r, 0x77);
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn upgrade26_sub_4b6e70_zeroes_and_frees_only_present_slots() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let mut obj = S4b6e70 {
            dwords_160: [1, 2, 3, 4],
            bytes: [1, 2, 3, 4],
            dwords_198: [5, 6],
            inline_174: [9; 16],
            ptrs_188: [0x100, 0, 0x300, 0x400],
            untouched: 0xDEAD_BEEF,
        };
        let ret = sub_4b6e70_upgrade(
            0x4B6E70,
            &mut obj,
            |tag| record(&l1, format!("release_tag {tag:x}")),
            |ptr| record(&l2, format!("free {ptr:x}")),
        );
        assert_eq!(ret, 0x4B6E70);
        assert_eq!(obj.dwords_160, [0; 4]);
        assert_eq!(obj.bytes, [0; 4]);
        assert_eq!(obj.dwords_198, [0; 2]);
        assert_eq!(obj.inline_174, [0; 16]);
        assert_eq!(obj.ptrs_188, [0; 4]);
        assert_eq!(obj.untouched, 0xDEAD_BEEF);
        assert_eq!(
            *log.borrow(),
            vec!["release_tag 59896a", "free 100", "free 300", "free 400"]
        );
    }

    #[test]
    fn upgrade26_sub_49d8f0_two_fonts_and_rect_arguments() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let mut global = 0x77u32;
        let mut entries = [0u32; 2];
        let mut handles = [0u32; 2];
        let ret = sub_49d8f0_upgrade(
            0x49D8F0,
            &mut global,
            &mut entries,
            &mut handles,
            |mode| {
                record(&l, format!("base {mode}"));
                "DATA/".to_string()
            },
            |this| record(&l, format!("prepare {this}")),
            |path| {
                record(&l, format!("load {path}"));
                if path.ends_with("arial10b.ffn") {
                    0x10
                } else {
                    0
                }
            },
            |h| {
                record(&l, format!("image {h}"));
                0x90
            },
            |img, a, b| record(&l, format!("set {img} {a} {b}")),
            |img, a, b, c, d| {
                log.borrow_mut().push(format!("rect {img} {a} {b} {c} {d}"));
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(global, 0x77);
        assert_eq!(entries, [0x10, 0]);
        assert_eq!(handles, [0x90, 0]);
        assert_eq!(
            *log.borrow(),
            vec![
                "prepare 4839664",
                "base 9",
                "load DATA/arial10b.ffn",
                "image 16",
                "set 144 6 1",
                "rect 144 0 0 640 480",
                "base 9",
                "load DATA/galext18.ffn"
            ]
        );
    }

    #[test]
    fn upgrade26_sub_4438e0_binds_seven_keys_to_handlers_then_finishes() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let mut looked = Vec::new();
        let mut bind = |node, handler| record(&l, format!("bind {node:x} {handler:x}"));
        let ret = sub_4438e0_upgrade(
            0x1000,
            |this, key| {
                looked.push((this, key.to_string()));
                match key {
                    "CE_ENGINETUNE" => Some(0x200),
                    "CE_SUSPENSION" => Some(0x300),
                    _ => None,
                }
            },
            &mut bind,
            |this| record(&l, format!("finish_a {this}")),
            |this| record(&l, format!("finish_b {this}")),
        );
        assert_eq!(ret, 0);
        assert_eq!(looked.len(), 7);
        assert_eq!(looked[0], (0x1000, "CE_ENGINETUNE".to_string()));
        assert_eq!(looked[6], (0x1000, "CE_TIRES".to_string()));
        assert_eq!(
            *log.borrow(),
            vec![
                "bind 200 442f80",
                "bind 300 4431c0",
                "finish_a 4096",
                "finish_b 4096"
            ]
        );
    }

    #[test]
    fn upgrade26_sub_4979c0_gates_and_four_return_branches() {
        let mk = || S4979c0State {
            dword_7c4bec: 2,
            dword_826518: 1,
            word_82650e: 0,
            word_82650c: 0,
            dword_82651c: 0,
            dword_7c4d40: 0x444,
        };
        let mut s = mk();
        s.word_82650e = 1;
        assert_eq!(
            sub_4979c0_upgrade(0x10, &mut s, |_, _, _| 0, |_, _, _| 0, |_| 0),
            0x10
        );
        s = mk();
        s.dword_7c4bec = 1;
        assert_eq!(
            sub_4979c0_upgrade(0x11, &mut s, |_, _, _| 0, |_, _, _| 0, |_| 0),
            0x11
        );
        s = mk();
        s.dword_826518 = 0;
        assert_eq!(
            sub_4979c0_upgrade(0x12, &mut s, |_, _, _| 0, |_, _, _| 0, |_| 0),
            0x12
        );

        s = mk();
        s.word_82650c = 1;
        let calls = Rc::new(RefCell::new(Vec::new()));
        let c1 = calls.clone();
        let c2 = calls.clone();
        let ret = sub_4979c0_upgrade(
            0x13,
            &mut s,
            move |a, b, c| {
                record(&c1, format!("{a:x} {b} {c}"));
                9
            },
            move |a, b, c| {
                record(&c2, format!("{a:x} {b} {c}"));
                11
            },
            |_| 0,
        );
        assert_eq!(ret, 9);
        assert_eq!(*calls.borrow(), vec!["3c 33 0"]);

        s = mk();
        s.word_82650c = 1;
        s.dword_82651c = 2;
        calls.borrow_mut().clear();
        let c3 = calls.clone();
        let c4 = calls.clone();
        let ret = sub_4979c0_upgrade(
            0,
            &mut s,
            move |_, _, _| {
                record(&c3, "first");
                9
            },
            move |a, b, c| {
                record(&c4, format!("resume {a:x} {b} {c}"));
                11
            },
            |_| 0,
        );
        assert_eq!(ret, 11);
        assert_eq!(*calls.borrow(), vec!["first", "resume 17 0 0"]);

        s = mk();
        s.dword_82651c = 2;
        calls.borrow_mut().clear();
        let c5 = calls.clone();
        let ret = sub_4979c0_upgrade(
            0,
            &mut s,
            |_, _, _| 9,
            move |a, b, c| {
                record(&c5, format!("resume {a:x} {b} {c}"));
                12
            },
            |_| 0,
        );
        assert_eq!(ret, 12);
        assert_eq!(s.word_82650e, 1);
        assert_eq!(*calls.borrow(), vec!["resume 17 0 0"]);

        s = mk();
        s.dword_7c4d40 = 0x99;
        calls.borrow_mut().clear();
        let c6 = calls.clone();
        let ret = sub_4979c0_upgrade(
            0,
            &mut s,
            |_, _, _| 9,
            |_, _, _| 12,
            move |old| {
                record(&c6, format!("fbae0 {old}"));
                7
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(s.dword_7c4d40, 0x99);
        assert_eq!(*calls.borrow(), vec!["fbae0 153"]);
    }

    #[test]
    fn upgrade26_sub_47a2d0_profile_selection_and_reset_paths() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut st = S47a2d0 {
            flags_08: 0x20,
            field_80: 0,
        };
        let mut key = |this, text| record(&log, format!("key {this} {text}"));
        let mut eq = || true;
        let mut ran = 0;
        let mut cur = |slot| {
            ran += 1;
            record(&log, format!("current {slot}"));
            2
        };
        let mut read = |slot, player| {
            record(&log, format!("read {slot} {player}"));
            1
        };
        let mut write =
            |slot, player, value| record(&log, format!("write {slot} {player} {value}"));
        let mut note = |text| record(&log, format!("note {text}"));
        let ret = sub_47a2d0_upgrade(
            7,
            &mut st,
            0x500,
            0x600,
            0x700,
            &mut key,
            &mut eq,
            |slot| {
                record(&log, format!("reject {slot}"));
                false
            },
            |slot| {
                record(&log, format!("count {slot}"));
                3
            },
            &mut cur,
            &mut read,
            &mut write,
            &mut note,
        );
        assert_eq!(ret, 1);
        assert_eq!(st.flags_08, 0x20);
        assert_eq!(ran, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                "key 7 Cr_show",
                "reject 1280",
                "count 1280",
                "current 1280",
                "read 1280 0",
                "write 1280 0 2",
                "note player changing cars, color index reset\n"
            ]
        );

        log.borrow_mut().clear();
        let mut fail = S47a2d0 {
            flags_08: 0x20,
            field_80: 0,
        };
        let ret = sub_47a2d0_upgrade(
            8,
            &mut fail,
            0x500,
            0x222,
            0x333,
            |_, _| {},
            || false,
            |_| true,
            |_| 3,
            |_| 0,
            |_, _| 0,
            |_, _, _| {},
            |_| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(fail.flags_08, 0x80);

        let mut second = S47a2d0 {
            flags_08: 0x20,
            field_80: 1,
        };
        let mut count_slot = None;
        let ret = sub_47a2d0_upgrade(
            9,
            &mut second,
            0x500,
            0x222,
            0x333,
            |_, _| {},
            || false,
            |_| false,
            |slot| {
                count_slot = Some(slot);
                3
            },
            |_| 4,
            |_, _| 4,
            |_, _, _| {},
            |_| {},
        );
        assert_eq!(ret, 1);
        assert_eq!(count_slot, Some(0x333));
        assert_eq!(second.flags_08, 0x20);
        for flags in [0u8, 0x01, 0x80, 0xA1] {
            second.flags_08 = flags;
            assert_eq!(
                sub_47a2d0_upgrade(
                    0,
                    &mut second,
                    0,
                    0,
                    0,
                    |_, _| {},
                    || true,
                    |_| true,
                    |_| 0,
                    |_| 0,
                    |_, _| 0,
                    |_, _, _| {},
                    |_| {}
                ),
                1
            );
        }
    }

    #[test]
    fn upgrade26_sub_47c720_appends_colon_and_bounds_extra_text() {
        let mut seen = Vec::new();
        let blocks = vec![
            "first".to_string(),
            "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string(),
        ];
        let (buf, sentinel) = sub_47c720_upgrade(
            &mut |id| {
                seen.push(id);
                "RIVER\0tail".to_string()
            },
            1,
            &blocks,
        );
        assert_eq!(seen, vec![0x21d]);
        assert_eq!(buf, b"RIVER: 0123456789ABCDEFGHIJKL".to_vec());
        assert_eq!(sentinel, 0);
        let (short, _) = sub_47c720_upgrade(&mut |_| "ab".to_string(), 0, &blocks);
        assert_eq!(short, b"ab: first".to_vec());
        let (empty, _) = sub_47c720_upgrade(&mut |_| String::new(), 9, &blocks);
        assert_eq!(empty, b": ".to_vec());
        let _ = SUB_4C2670_TITLE_LETTERS;
    }

    #[test]
    fn upgrade26_sub_4c2670_title_letter_fallback_and_open_sequence() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let ret = sub_4c2670_upgrade(
            0,
            || record(&l, "load_table"),
            || true,
            |mode| {
                record(&l, format!("base {mode}"));
                "T/".to_string()
            },
            |path, flags| {
                record(&l, format!("open {path:?} {flags}"));
                0x55
            },
            |handle, name| {
                record(&l, format!("stream {handle} {name}"));
                0x66
            },
            |stream| {
                record(&l, format!("dim {stream}"));
                -5
            },
            || record(&l, "begin_a"),
            |dim| record(&l, format!("apply {dim}")),
            || record(&l, "begin_b"),
            |handle| {
                record(&l, format!("free {handle}"));
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(
            *log.borrow(),
            vec![
                "load_table",
                "base 11",
                "open \"T/title_E.qfs\" 16",
                "stream 85 back",
                "dim 102",
                "begin_a",
                "apply -5",
                "begin_b",
                "free 85"
            ]
        );

        log.borrow_mut().clear();
        let got = sub_4c2670_upgrade(
            7,
            || {},
            || true,
            |_| "T/".to_string(),
            |path, _| {
                record(&log, format!("open {path:?}"));
                if path.contains('\u{6}') {
                    1
                } else {
                    0
                }
            },
            |_, _| 0,
            |_| 0,
            || {},
            |_| {},
            || {},
            |_| 3,
        );
        assert_eq!(got, 3);
        assert_eq!(*log.borrow(), vec!["open \"T/title_\\u{6}.qfs\""]);

        log.borrow_mut().clear();
        let got = sub_4c2670_upgrade(
            7,
            || {},
            || false,
            |_| "T/".to_string(),
            |path, _| {
                record(&log, format!("open {path:?}"));
                0
            },
            |_, _| 0,
            |_| 0,
            || {},
            |_| {},
            || {},
            |_| 3,
        );
        assert_eq!(got, 0);
        assert_eq!(*log.borrow(), vec!["open \"T/title_\\0.qfs\""]);
    }

    #[test]
    fn upgrade26_sub_485270_summary_outputs_and_handle_disposal() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let ctx = S485270Context {
            category: 5,
            active_index: 2,
            field_10e8: 42,
            entries: vec![10, 20, 30],
        };
        let out = sub_485270_upgrade(
            0x1000,
            &ctx,
            |this| {
                record(&l, format!("probe {this}"));
                true
            },
            |this, stride| {
                record(&l, format!("handle {this} {stride}"));
                0x88
            },
            |handle| {
                record(&l, format!("ctx {handle}"));
                0x99
            },
            |ctx| {
                record(&l, format!("check_a {ctx}"));
                true
            },
            |ctx| {
                record(&l, format!("check_b {ctx}"));
                true
            },
            |id| match id {
                0x132 => "NAME".to_string(),
                0x20d => "COUNT".to_string(),
                _ => format!("other {id}"),
            },
            |entry| {
                record(&l, format!("format {entry}"));
                format!("ENTRY{entry}")
            },
            |handle| record(&l, format!("free {handle}")),
        );
        assert_eq!(out.name.as_deref(), Some("NAME"));
        assert_eq!(out.counter.as_deref(), Some("42 COUNT"));
        assert_eq!(out.entry.as_deref(), Some("ENTRY30"));
        assert_eq!(out.freed, Some(0x88));
        assert_eq!(
            *log.borrow(),
            vec![
                "probe 4096",
                "handle 4096 16",
                "ctx 136",
                "check_a 153",
                "check_b 153",
                "format 30",
                "free 136"
            ]
        );

        log.borrow_mut().clear();
        let bad = S485270Context {
            category: 19,
            ..ctx.clone()
        };
        let out = sub_485270_upgrade(
            1,
            &bad,
            |_| true,
            |_, _| 0x77,
            |_| 1,
            |_| true,
            |_| true,
            |id| {
                record(&log, format!("read {id}"));
                String::new()
            },
            |e| format!("{e}"),
            |h| record(&log, format!("free {h}")),
        );
        assert_eq!(out.name, None);
        assert_eq!(out.freed, Some(0x77));
        assert_eq!(*log.borrow(), vec!["free 119"]);

        log.borrow_mut().clear();
        let out = sub_485270_upgrade(
            1,
            &ctx,
            |_| false,
            |_, _| 0,
            |_| 1,
            |_| true,
            |_| true,
            |_| String::new(),
            |_| String::new(),
            |_| {},
        );
        assert!(!out.probe);
        assert_eq!(out.freed, None);
        assert!(log.borrow().is_empty());

        log.borrow_mut().clear();
        let out = sub_485270_upgrade(
            1,
            &ctx,
            |_| true,
            |_, _| 0x55,
            |_| 0x66,
            |_| false,
            |_| true,
            |_| {
                record(&log, "unexpected read");
                String::new()
            },
            |_| String::new(),
            |h| record(&log, format!("free {h}")),
        );
        assert_eq!(out.name, None);
        assert_eq!(out.freed, Some(0x55));
        assert_eq!(*log.borrow(), vec!["free 85"]);
    }

    #[test]
    fn upgrade26_sub_466d50_builds_launcher_tail_and_module_buffer() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let mut base_calls = 0;
        let (result, module_buf) = sub_466d50_upgrade(
            |mode| {
                base_calls += 1;
                record(&log, format!("base {mode}"));
                "C:/NFS4/game.exe".to_string()
            },
            |buf, size| {
                record(&l, format!("module {} {size}", buf.len()));
                assert_eq!(buf.len(), 256);
                let text = b"game.exe";
                buf[..text.len()].copy_from_slice(text);
            },
            |stripped, base| {
                record(&log, format!("pid {stripped} {base}"));
                0x1234
            },
        );
        assert_eq!(base_calls, 2);
        assert_eq!(
            result,
            " -PID=4660 -PKG=\"C:/NFS4/game.ex\" -ONEXIT=\"C:/NFS4/game.exenfshs.exe /PatchRestart\""
        );
        assert_eq!(module_buf.len(), 256);
        assert_eq!(&module_buf[..8], b"game.exe");
        assert_eq!(
            *log.borrow(),
            vec![
                "base 0",
                "module 256 256",
                "base 0",
                "pid C:/NFS4/game.ex C:/NFS4/game.exe"
            ]
        );
    }
}
