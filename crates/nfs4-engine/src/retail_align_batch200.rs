//! Retail 4.50 alignment batch 200 (`0x00401000..0x00480000`).
//!
//! Every entry below corresponds to a Hex-Rays output in `re/decompiled/all/`
//! for a function that was still `untouched` in
//! `docs/data/function_inventory.json` when this batch was written (non-library,
//! non-thunk, `decompiled_ok`, no ledger row and no identifier in `crates/` or
//! in another batch snippet).
//!
//! External callees are represented by closures, so every test pins down the
//! argument order, state writes and return-value selection with integer, bit or
//! float assertions derived from the decompiled formulas. Float constants that
//! are not visible in the C text were read from the original image at their
//! retail virtual address (`0x5928A5` = 0.25, `0x5928AD` = 20.0,
//! `0x5928B5` = 0.00390625). No screenshot, MAE or SSIM signal is involved.

// ---------------------------------------------------------------------------
// Constants recovered from the retail image (image base 0x400000)
// ---------------------------------------------------------------------------

/// `dbl_5928A5` (bits `000000000000d03f`): y-score scale used by `sub_434C20`.
const RET_5928A5: f64 = 0.25;
/// `dbl_5928AD` (bits `0000000000003440`): y-score threshold.
const RET_5928AD: f64 = 20.0;
/// `flt_5928B5` (bits `0000803b`): clock-to-UV scale (1/256).
const RET_5928B5: f32 = 0.003_906_25;
/// `*(u16 *)event` sentinel used by `sub_413F90` for a consumed slot.
const EVENT_CONSUMED: u16 = 0xFFFF;
/// Menu flag byte layout used by the `sub_46xxxx` menu helpers.
const MENU_FLAG_VISIBLE: u8 = 0x80;
const MENU_FLAG_ENABLED: u8 = 0x01;

// ---------------------------------------------------------------------------
// Tiny wrappers / ordered call fragments
// ---------------------------------------------------------------------------

/// `sub_4168C0` (0x004168C0): `return _wcpp_1_unwind_leave__14();`
pub fn sub_4168c0(unwind_leave: impl FnOnce() -> i32) -> i32 {
    unwind_leave()
}

/// `sub_44FED0` (0x0044FED0): `return sub_4500D0();`
pub fn sub_44fed0(tail: impl FnOnce() -> i32) -> i32 {
    tail()
}

/// `sub_460D20` (0x00460D20): `_wcpp_1_unwind_leave__2(); return sub_460CA0();`
pub fn sub_460d20(unwind_leave: impl FnOnce(), tail: impl FnOnce() -> i32) -> i32 {
    unwind_leave();
    tail()
}

/// `sub_472980` (0x00472980): stores `a1` in a stack slot and calls
/// `sub_472940(&v2)`; the callee observes the same value through the pointer.
pub fn sub_472980(a1: i32, dispatch: impl FnOnce(&i32) -> i32) -> i32 {
    let local = a1;
    dispatch(&local)
}

/// `sub_473490` (0x00473490): `return memset_(this, 0);`
pub fn sub_473490(this: i32, memset_: impl FnOnce(i32, i32) -> i32) -> i32 {
    memset_(this, 0)
}

/// `sub_453950` (0x00453950): `unknown_libname_1(); return a1();`
pub fn sub_453950(prelude: impl FnOnce(), callback: impl FnOnce() -> i32) -> i32 {
    prelude();
    callback()
}

/// `sub_472940` (0x00472940): calls `sub_473450(a1)`, then returns 1 if either
/// `sub_472CC0()` or `sub_472D40()` is nonzero, otherwise returns the latter
/// (zero).
pub fn sub_472940(
    a1: i32,
    mut prepare: impl FnMut(i32),
    mut probe: impl FnMut() -> i32,
    mut tail: impl FnMut() -> i32,
) -> i32 {
    prepare(a1);
    if probe() != 0 {
        return 1;
    }
    let result = tail();
    if result != 0 {
        return 1;
    }
    result
}

/// One observable step of `sub_47C270`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step47C270 {
    Sub538150,
    Sub492550(i32),
    Sub491390,
    Sub4EC810,
    Sub5384D0,
    Sub538170,
}

/// `sub_47C270` (0x0047C270): six unconditional calls in decompiled order,
/// return 0.
pub fn sub_47c270(a1: i32, mut step: impl FnMut(Step47C270)) -> i32 {
    step(Step47C270::Sub538150);
    step(Step47C270::Sub492550(a1));
    step(Step47C270::Sub491390);
    step(Step47C270::Sub4EC810);
    step(Step47C270::Sub5384D0);
    step(Step47C270::Sub538170);
    0
}

/// `sub_432F00` (0x00432F00): `sub_4F7340(…); sub_4327B0(); sub_4F7340();
/// sub_4CA100(); sub_4323F0(); sub_4F7340();` then if `dword_8287C0 & 1` is
/// set also `sub_432560()`, then `sub_432BC0(); sub_432E40();` and finally
/// returns the result of the last `sub_4F7340()`.
#[allow(clippy::too_many_arguments)]
pub fn sub_432f00(
    gate_bit0: bool,
    mut call_4f7340: impl FnMut() -> i32,
    mut call_4327b0: impl FnMut(),
    mut call_4ca100: impl FnMut(),
    mut call_4323f0: impl FnMut(),
    mut call_432560: impl FnMut(),
    mut call_432bc0: impl FnMut(),
    mut call_432e40: impl FnMut(),
) -> i32 {
    call_4f7340();
    call_4327b0();
    call_4f7340();
    call_4ca100();
    call_4323f0();
    call_4f7340();
    if gate_bit0 {
        call_432560();
    }
    call_432bc0();
    call_432e40();
    call_4f7340()
}

/// `sub_465AD0` (0x00465AD0): looks up one menu row and sets its visible and
/// enabled bits (`|= 0x81`), then walks the rows `1..dword_5B06B0` through
/// `sub_452C20(dword_7C4B80, i)`. If every row is `<= 2`, or
/// `dword_7C4808` was already set, the found row loses bits 0 and 7
/// (`&= 0x7E`) and `dword_7C4808` becomes 1. Always returns 0.
pub fn sub_465ad0(
    this: i32,
    find: impl FnOnce(i32) -> Option<usize>,
    row_flags: &mut [u8],
    count: i32,
    existing: &mut i32,
    mut row_mode: impl FnMut(i32, i32) -> u32,
) -> i32 {
    let Some(index) = find(this) else {
        return 0;
    };
    row_flags[index] |= MENU_FLAG_VISIBLE | MENU_FLAG_ENABLED;
    let mut all_short = 1;
    for i in 1..count {
        if row_mode(0x7C4B80, i) > 2 {
            all_short = 0;
            break;
        }
    }
    if *existing != 0 || all_short != 0 {
        row_flags[index] &= !(MENU_FLAG_VISIBLE | MENU_FLAG_ENABLED);
        *existing = 1;
    }
    0
}

/// `sub_467D80` (0x00467D80): one `sub_537820(v, v, v, v)` call with
/// `*(a1 + 92)`, then four with `*(a1 + 96)`. The last call's result is the
/// return value.
pub fn sub_467d80(v92: i32, v96: i32, mut quad: impl FnMut([i32; 4]) -> i32) -> i32 {
    quad([v92; 4]);
    let mut result = 0;
    for _ in 0..4 {
        result = quad([v96; 4]);
    }
    result
}

/// One menu row as touched by the `sub_4643A0` / `sub_466730` helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuRow {
    pub flags: u8,
    pub callback: i32,
}

/// `sub_4643A0` (0x004643A0): clears bit 7 on the first row and sets it on the
/// second; when `(dword_8287C0 & 1)` is set the bits are swapped. The looked-up
/// object gets callback `0x00464180`, followed by `sub_442290(v6)`,
/// `sub_4481B0(v6, 0)` and `sub_464200(a1)`. Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_4643a0(
    a1: i32,
    a2: i32,
    first: &mut u8,
    second: &mut u8,
    two_player: bool,
    find: impl FnOnce(i32) -> Option<usize>,
    rows: &mut [MenuRow],
    mut on_attach: impl FnMut(usize),
    mut on_select: impl FnMut(usize, i32),
    mut on_finish: impl FnMut(i32),
) -> i32 {
    *first &= !MENU_FLAG_VISIBLE;
    *second |= MENU_FLAG_VISIBLE;
    if two_player {
        *first |= MENU_FLAG_VISIBLE;
        *second &= !MENU_FLAG_VISIBLE;
    }
    if let Some(index) = find(a2) {
        rows[index].callback = 0x0046_4180;
        on_attach(index);
        on_select(index, 0);
        on_finish(a1);
    }
    0
}

/// `sub_466730` (0x00466730): same row bit swap as `sub_4643A0`, the looked-up
/// row gets callback `0x004663D0`, then `sub_442290(v4)`, `sub_4481B0(v4, 0)`,
/// `sub_465FC0(0)` and `sub_465F20()`. Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_466730(
    this: i32,
    first: &mut u8,
    second: &mut u8,
    two_player: bool,
    find: impl FnOnce(i32) -> Option<usize>,
    rows: &mut [MenuRow],
    mut on_attach: impl FnMut(usize),
    mut on_select: impl FnMut(usize, i32),
    mut on_sub: impl FnMut(i32),
    mut on_finish: impl FnMut(),
) -> i32 {
    *first &= !MENU_FLAG_VISIBLE;
    *second |= MENU_FLAG_VISIBLE;
    if two_player {
        *first |= MENU_FLAG_VISIBLE;
        *second &= !MENU_FLAG_VISIBLE;
    }
    if let Some(index) = find(this) {
        rows[index].callback = 0x0046_63D0;
        on_attach(index);
        on_select(index, 0);
        on_sub(0);
        on_finish();
    }
    0
}

/// `sub_479950` (0x00479950): finds a menu row; if `sub_477590()` is nonzero
/// clears its bit 0, otherwise sets it. Returns 0.
pub fn sub_479950(
    this: i32,
    find: impl FnOnce(i32) -> Option<usize>,
    flags: &mut [u8],
    mut predicate: impl FnMut() -> i32,
) -> i32 {
    if let Some(index) = find(this) {
        if predicate() != 0 {
            flags[index] &= !MENU_FLAG_ENABLED;
        } else {
            flags[index] |= MENU_FLAG_ENABLED;
        }
    }
    0
}

/// The mutable part of the UI object reset by `sub_44DA70`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResetBlock44da70 {
    /// Bytes at `+2508` (cleared for slots 0..4).
    pub slot_flags: [u8; 4],
    /// Bytes at `+2560` (cleared for slots 0..4).
    pub secondary_flags: [u8; 4],
    /// Bytes at `+2564..+2566` (pending restore selectors).
    pub pending: [u8; 3],
    /// Dwords at `+2412..+2436` (seven counters).
    pub counters_a: [i32; 7],
    /// Dwords at `+2332/+2336/+2340/+2344`.
    pub counters_b: [i32; 4],
}

/// `sub_44DA70` (0x0044DA70): for slots 0..4 calls `sub_539950(a2, i)` and
/// clears the two slot flag bytes; the three pending selectors invoke
/// `sub_448540` with `(3,6,8,1,0.0,0)`, `(5,6,10,1,0.0,0)` and
/// `(5,5,10,1,0.0,0)` and are cleared; eleven counters are zeroed. Returns `a1`.
pub fn sub_44da70(
    a1: i32,
    slot: &mut ResetBlock44da70,
    mut on_slot: impl FnMut(i32, usize),
    mut restore: impl FnMut(i32, usize, i32, i32, i32, f32, i32),
) -> i32 {
    for i in 0..4 {
        on_slot(a1, i);
        slot.slot_flags[i] = 0;
        slot.secondary_flags[i] = 0;
    }
    if slot.pending[0] != 0 {
        restore(a1, 3, 6, 8, 1, 0.0, 0);
        slot.pending[0] = 0;
    }
    if slot.pending[1] != 0 {
        restore(a1, 5, 6, 10, 1, 0.0, 0);
        slot.pending[1] = 0;
    }
    if slot.pending[2] != 0 {
        restore(a1, 5, 5, 10, 1, 0.0, 0);
        slot.pending[2] = 0;
    }
    slot.counters_a = [0; 7];
    slot.counters_b = [0; 4];
    a1
}

/// The 4-byte event record inspected by `sub_413F90`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event413f90 {
    pub code: u16,
    pub kind: u8,
}

impl Event413f90 {
    pub fn new(code: u16, kind: u8) -> Self {
        Self { code, kind }
    }
}

/// Tables and scalars used by `sub_413F90`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tables413f90 {
    /// `word_5CCE00[]`, indexed with `2 * slot`.
    pub history_code: Vec<u16>,
    /// `byte_5CCE02[]`, indexed with `4 * slot`.
    pub history_kind: Vec<u8>,
    /// `dword_7C4CE4`, threshold for the `a1 == 2` branch.
    pub dword_7c4ce4: i32,
    /// `dword_5ACEB4`, selects the 138/139 vs 16/15 code pair.
    pub dword_5aceb4: i32,
    /// `word_5CCE20` / `byte_5CCE22`, updated by the `a1 == 2` branch.
    pub word_5cce20: u16,
    pub byte_5cce22: u8,
}

impl Tables413f90 {
    pub fn with_capacity(slots: usize) -> Self {
        Self {
            history_code: vec![0; slots * 2],
            history_kind: vec![0; slots * 4],
            ..Self::default()
        }
    }
}

/// Return shape of `sub_413F90`: either the untouched `a2` pointer or the
/// `sub_413550` handler result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome413f90 {
    RetainedEvent,
    Handler(i32),
}

/// `sub_413F90` (0x00413F90): event code dispatcher.
///
/// * `code == 0xFFFF` or `(a1 == 2 && dword_7C4CE4 >= 10)` → returns `a2`.
/// * `a1 == 1` with a slot: a duplicate of the stored `(word, byte)` sets
///   `code = 0xFFFF`; otherwise the stored pair is overwritten.
/// * `a1 == 2`: records `word_5CCE20` / `byte_5CCE22`.
/// * selects handler arg 16 or 15 for kinds 2/6, 138/139 for kinds
///   3/4/5/7/8/9 depending on `dword_5ACEB4 != 1 || sub_4132E0(1) != 0`;
///   all other kinds call `sub_413550(1, a1, a3, code & 0xFF)` directly.
/// * non-default kinds call `sub_413550(0, a1, a3, selected)` and then
///   `sub_413550(1, a1, a3, code & 0xFF)`, returning the latter result.
#[allow(clippy::too_many_arguments)]
pub fn sub_413f90(
    a1: u32,
    event: &mut Event413f90,
    a3_slot: Option<usize>,
    tables: &mut Tables413f90,
    mut probe: impl FnMut(i32) -> i32,
    mut emit: impl FnMut(i32, u32, Option<usize>, i32) -> i32,
) -> Outcome413f90 {
    if event.code == EVENT_CONSUMED || (a1 == 2 && tables.dword_7c4ce4 >= 10) {
        return Outcome413f90::RetainedEvent;
    }
    if a1 == 1 {
        if let Some(slot) = a3_slot {
            let word_index = 2 * slot;
            let byte_index = 4 * slot;
            let stored_code = tables
                .history_code
                .get(word_index)
                .copied()
                .unwrap_or(EVENT_CONSUMED);
            let stored_kind = tables.history_kind.get(byte_index).copied().unwrap_or(0);
            if event.code == stored_code && event.kind == stored_kind {
                event.code = EVENT_CONSUMED;
                return Outcome413f90::RetainedEvent;
            }
            tables.history_code[word_index] = event.code;
            tables.history_kind[byte_index] = event.kind;
        }
    } else if a1 == 2 {
        tables.word_5cce20 = event.code;
        tables.byte_5cce22 = event.kind;
    }
    let (normal, fallback) = if tables.dword_5aceb4 != 1 || probe(1) != 0 {
        (16, 15)
    } else {
        (138, 139)
    };
    let selected = match event.kind {
        2 | 6 => normal,
        3 | 4 | 5 | 7 | 8 | 9 => fallback,
        _ => {
            return Outcome413f90::Handler(emit(1, a1, a3_slot, (event.code & 0xFF) as i32));
        }
    };
    emit(0, a1, a3_slot, selected);
    Outcome413f90::Handler(emit(1, a1, a3_slot, (event.code & 0xFF) as i32))
}

/// `sub_438DE0` (0x00438DE0): scans the current slot id list for `a2`,
/// rejects when `sub_435280(...)` is nonzero, and then returns whether the
/// squared XZ distance to the node centre is within the node radius.
///
/// The node centre is read from float indices 30 (`x`) and 32 (`z`) and the
/// comparison is `(radius * radius) >= (float)(dx*dx + dz*dz)`; the squares
/// are computed in `f64` before the result is rounded to `f32`.
pub fn sub_438de0(
    a1: &[f32],
    a2: i32,
    slot_words: &[i16],
    max_index: i32,
    check_node: impl FnOnce() -> i32,
    node_center_x: f32,
    node_center_z: f32,
    radius: f32,
) -> bool {
    let mut i: i32 = 0;
    while i <= max_index {
        let word = slot_words.get(i as usize).copied().unwrap_or(0) as i32;
        if word == a2 {
            break;
        }
        if a2 == -1 || max_index == i {
            return false;
        }
        i += 1;
    }
    if check_node() != 0 {
        return false;
    }
    let dx = (a1[4] - node_center_z) as f64;
    let dz = (a1[2] - node_center_x) as f64;
    let distance_squared = (dx * dx + dz * dz) as f32;
    let radius_squared = radius * radius;
    f64::from(radius_squared) >= f64::from(distance_squared)
}

/// Vertex record (stride 32) read and written by `sub_434C20`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vertex434c20 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Unused dword at `+12`.
    pub pad12: u32,
    /// Colour dword at `+16`; overwritten with `0x7F7F7F7F` on fogged quad
    /// textures.
    pub color: u32,
    /// Flags byte at `+20` (bit 4 is tested by the cull predicate).
    pub flags: u8,
    pub pad: [u8; 11],
}

/// Parsed view of the packed 13-byte triangle record at `a2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tri434c20 {
    /// Four vertex indices (`a2[0..4]`).
    pub idx: [u16; 4],
    /// `a2[4]`: base texture index.
    pub tex: u16,
    /// `a2[5]`: low 9 bits select the 8-float UV block (`& 0x1FC`), bit 0x20
    /// toggles the scrolling branch, bit 0x40 copies flag bit 3.
    pub tex_flags: u16,
    /// `a2[6]`: animation count (`& 7`) for the non-scrolling branch.
    pub anim: u16,
    /// Byte at `+11` (high bit makes the triangle pass the cull predicate).
    pub flags11: u8,
    /// Byte at `+12` (frame step `>> 3`).
    pub scroll12: u8,
}

/// Texture metadata record (12-byte stride at `unk_64F9D0`); only `+8` is
/// inspected by `sub_434C20`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tex434c20 {
    pub meta: u8,
}

/// Emitted 64-byte draw record of `sub_434C20`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Out434c20 {
    /// `+8..+20`: vertex indices in the order `v21, v22, v9, v23`.
    pub vertices: [usize; 4],
    /// `+24`: resolved texture index.
    pub texture: usize,
    /// `+28`: average vertex y (`sum_y * 0.25`).
    pub tex_scale: f32,
    /// `+32..+60`: UVs read from `off_5B036C[2 * v11 + k]`.
    pub uv: [f32; 8],
    /// `+4`: zero word.
    pub pad4: u16,
    /// `+6`: flags word.
    pub flags: u16,
}

/// `sub_434C20` (0x00434C20): culls and expands 13-byte triangle records into
/// 64-byte draw records, returning the number of emitted records.
///
/// Cull predicate (skips the record and leaves it out of `out`):
/// 1. `v23.flags & (v9.flags & v21.flags & v22.flags) != 0`, or
/// 2. `(i8)tri.flags11 >= 0 && ((v23.flags | (v21.flags | v9.flags | v22.flags)) & 0x10) == 0`
///    and both cross-product comparisons disagree with `dword_686370`
///    (`g_686370 != (lhs < rhs)`). The first uses vertex pairs (21,22,9,23),
///    the second (21,9,23,21) with the signs shown below.
///
/// Emission: UV block index `v11 = tri.tex_flags & 0x1FC`; flags start as 4,
/// `v11 >= 64` adds 0x40, `tri.flags11 & 0x40` adds 8, gated low-y triangles
/// add 0x10, the scroll branch adds 0x40, and a fogged quad texture (`meta &
/// 0x40`) stores `tex_scale = sum_y * 0.25` and for `meta & 2` sets all four
/// vertex colours to `0x7F7F7F7F` and adds 0x81. Unscrolled animation uses
/// `tri.scroll12 >> 3` and `tri.anim & 7` to offset the texture index by
/// `(clock / step) % count`; with `tex_flags & 0x20` the same frame count
/// instead advances the four V coordinates by `(clock as u8) * (1/256) * step`.
#[allow(clippy::too_many_arguments)]
pub fn sub_434c20(
    count: usize,
    tris: &[Tri434c20],
    vertices: &mut [Vertex434c20],
    out: &mut [Out434c20],
    textures: &[Tex434c20],
    uv_table: &[f32],
    g_gate_bit0: bool,
    g_7c3d58: i32,
    g_686370: i32,
    g_853b5c: i32,
) -> usize {
    let y_gate = g_gate_bit0 && g_7c3d58 != 0;
    let mut emitted = 0usize;
    for tri in tris.iter().take(count) {
        let v21 = tri.idx[1] as usize;
        let v22 = tri.idx[0] as usize;
        let v9 = tri.idx[3] as usize;
        let v23 = tri.idx[2] as usize;
        let f21 = vertices[v21].flags;
        let f22 = vertices[v22].flags;
        let f9 = vertices[v9].flags;
        let f23 = vertices[v23].flags;
        let cull_by_flags = (f23 & (f9 & f21 & f22)) != 0;
        let (x21, y21) = (vertices[v21].x, vertices[v21].y);
        let (x22, y22) = (vertices[v22].x, vertices[v22].y);
        let (x9, y9) = (vertices[v9].x, vertices[v9].y);
        let (x23, y23) = (vertices[v23].x, vertices[v23].y);
        let cross_a = (y21 - y22) * (x9 - x22);
        let cross_b = (y9 - y22) * (x21 - x22);
        let cross_c = (y21 - y9) * (x23 - x9);
        let cross_d = (y23 - y9) * (x21 - x9);
        let cull_by_geometry = (tri.flags11 as i8) >= 0
            && ((f23 | (f21 | f9 | f22)) & 0x10) == 0
            && g_686370 != i32::from(cross_a < cross_b)
            && g_686370 != i32::from(cross_c < cross_d);
        if cull_by_flags || cull_by_geometry {
            continue;
        }

        let v11 = (tri.tex_flags & 0x1FC) as usize;
        let mut record = Out434c20 {
            vertices: [v21, v22, v9, v23],
            texture: tri.tex as usize,
            tex_scale: 0.0,
            uv: [0.0; 8],
            pad4: 0,
            flags: 4,
        };
        let uv_base = 2 * v11;
        for (k, uv) in record.uv.iter_mut().enumerate() {
            *uv = uv_table.get(uv_base + k).copied().unwrap_or(0.0);
        }
        if v11 >= 64 {
            record.flags |= 0x40;
        }
        if (tri.flags11 & 0x40) != 0 {
            record.flags |= 8;
        }
        let sum_y = f64::from(vertices[v21].y)
            + f64::from(vertices[v22].y)
            + f64::from(vertices[v9].y)
            + f64::from(vertices[v23].y);
        if y_gate && sum_y * RET_5928A5 < RET_5928AD {
            record.flags |= 0x10;
        }
        if tri.scroll12 != 0 {
            let step = (i32::from(tri.scroll12) >> 3) as f32;
            if (tri.flags11 & 0x20) != 0 {
                let v13 = f32::from(g_853b5c as u8) * RET_5928B5;
                let v14 = v13 * step;
                for index in [1usize, 3, 5, 7] {
                    record.uv[index] += v14;
                }
                record.flags |= 0x40;
            } else {
                let divisor = i32::from(tri.scroll12) >> 3;
                let slots = i32::from(tri.anim & 7);
                let offset = if divisor != 0 && slots != 0 {
                    (g_853b5c / divisor) % slots
                } else {
                    0
                };
                record.texture = (i32::from(tri.tex) + offset) as usize;
            }
        }
        let meta = textures.get(record.texture).map_or(0, |tex| tex.meta);
        if (meta & 0x40) != 0 {
            record.tex_scale = (sum_y * RET_5928A5) as f32;
            if (meta & 2) != 0 {
                for index in [v21, v22, v9, v23] {
                    vertices[index].color = 0x7F7F_7F7F;
                }
                record.flags |= 0x81;
            }
        }
        if let Some(slot) = out.get_mut(emitted) {
            *slot = record;
        }
        emitted += 1;
    }
    emitted
}

/// `sub_47FB20` (0x0047FB20): when `dword_726BB4 == 0`, prepares each of
/// `dword_7C471C` device rows (`sub_548660`), then for every bit `j` in the
/// row mask calls `sub_46E160(primary[16*i + 2*j], 1)` and
/// `sub_46E160(secondary[16*i + 2*j], 0)`. Returns 0.
pub fn sub_47fb20(
    gate: i32,
    masks: &[u32],
    primary: &[i32],
    secondary: &[i32],
    mut prepare: impl FnMut(usize),
    mut apply: impl FnMut(i32, i32),
) -> i32 {
    if gate == 0 {
        for (i, mask) in masks.iter().enumerate() {
            prepare(i);
            for j in 0..8usize {
                if (mask & (1u32 << j)) != 0 {
                    apply(primary[16 * i + 2 * j], 1);
                    apply(secondary[16 * i + 2 * j], 0);
                }
            }
        }
    }
    0
}

/// A 52-byte stride record (only the pointer at `+28` is touched by
/// `sub_432E40`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block52 {
    pub source: i32,
}

/// `sub_432E40` (0x00432E40): for each of `dword_5E05B0` blocks copies 0x48
/// bytes from the pointer at `+28` into the parallel `unk_5CF58C + 548*i`
/// buffer through `convert` (`sub_431550` first), and repoints `+28` to
/// `&unk_5CF3B0 + 548*i`.
pub fn sub_432e40(
    base: &mut [Block52],
    destination: &mut [[u8; 72]],
    mut convert: impl FnMut(usize, i32) -> [u8; 72],
) -> i32 {
    for (i, block) in base.iter_mut().enumerate() {
        let copied = convert(i, block.source);
        destination[i] = copied;
        block.source = 0x5CF3B0 + 548 * i as i32;
    }
    base.len() as i32
}

/// `sub_431950` (0x00431950): unlinks the first node behind bucket `v3`: if
/// `sub_4318B0(a2)` is zero and `next[v3]` exists, replaces `next[v3]` with
/// that node's successor, repairs the successor's predecessor pointer, frees
/// the node and returns 1. Otherwise returns 0.
pub fn sub_431950(
    mut is_protected: impl FnMut() -> bool,
    mut bucket: impl FnMut() -> usize,
    next: &mut [Option<usize>],
    prev: &mut [Option<usize>],
    mut free_node: impl FnMut(usize),
) -> i32 {
    if is_protected() {
        return 0;
    }
    let bucket = bucket();
    let Some(head) = next[bucket] else {
        return 0;
    };
    next[bucket] = next[head];
    if let Some(successor) = next[bucket] {
        prev[successor] = Some(bucket);
    }
    free_node(head);
    1
}

/// `sub_431BD0` (0x00431BD0): allocates `a4` bytes (`sub_545990`), copies the
/// data, links a node through `sub_431A10(a2, a4, *(a1+8), block)` and, on
/// success, stores the new node at `*(a1+8)` and returns 1.
pub fn sub_431bd0(
    a2: i32,
    data: &[u8],
    head: &mut Option<u32>,
    mut alloc: impl FnMut(usize) -> Option<u32>,
    mut link: impl FnMut(i32, usize, Option<u32>, u32) -> Option<u32>,
) -> i32 {
    let Some(block) = alloc(data.len()) else {
        return 0;
    };
    let Some(node) = link(a2, data.len(), *head, block) else {
        return 0;
    };
    *head = Some(node);
    1
}

/// `sub_4667E0` (0x004667E0): fills a request buffer with `a1` at word 42,
/// installs it through `sub_4510F0(nullptr, &dword_7C4CDC, v2, 0)`, calls
/// `sub_476B20()`, clears bit 0 of the flag byte of three global rows, and
/// returns 0.
pub fn sub_4667e0(
    a1: i32,
    flags: &mut [u8; 3],
    mut setup: impl FnMut(i32) -> i32,
    mut run: impl FnMut(),
) -> i32 {
    setup(a1);
    run();
    for flag in flags.iter_mut() {
        *flag &= !MENU_FLAG_ENABLED;
    }
    0
}

/// `sub_4758C0` (0x004758C0): writes `a2` into a stack word, calls
/// `sub_475870(&word)` and returns `fwrite_(a1, 4)`.
pub fn sub_4758c0(
    a1: i32,
    a2: i32,
    serialize: impl FnOnce(&i32),
    write: impl FnOnce(i32, usize) -> i32,
) -> i32 {
    let local = a2;
    serialize(&local);
    write(a1, 4)
}

/// `sub_4653E0` (0x004653E0): if `a2 != 0` calls `sub_530080(a1)`, then always
/// `sub_49F990(0, -10830081)` and returns `sub_49F990(0, -13305387)`.
pub fn sub_4653e0(
    a1: i32,
    a2: bool,
    mut on_enabled: impl FnMut(i32),
    mut set_state: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if a2 {
        on_enabled(a1);
    }
    set_state(0, -10_830_081);
    set_state(0, -13_305_387)
}

/// `sub_461260` (0x00461260): `dword_681DD8` times registers the same five
/// timer callbacks: `(6, 0x4F4130)`, `(21, 0x4077A0)`, `(30, 0x462270)`,
/// `(30, 0x4F7000)`, `(30, 0x4F6850)`. Returns the loop counter.
pub fn sub_461260(count: i32, mut register: impl FnMut(i32, i32)) -> i32 {
    let mut i = 0;
    while i < count {
        register(6, 0x004F_4130);
        register(21, 0x0040_77A0);
        register(30, 0x0046_2270);
        register(30, 0x004F_7000);
        register(30, 0x004F_6850);
        i += 1;
    }
    i
}

/// `sub_45FD10` (0x0045FD10): draws a horizontal pattern.
///
/// Always calls `sub_537950` with `-16757826`, `-16777210` twice (the third
/// value is the returned one when the low bit of `dword_8287C0` is set).
/// When that bit is clear, the loop runs `max(0, a1 - 10)` times:
/// `sub_537F30(color, color)` with `color = -16641238` while `i % 4 < 2`
/// (`i` starting at 1) and `-16773338` otherwise. When the loop runs at all
/// the returned value is the iteration count.
pub fn sub_45fd10(
    a1: i32,
    a2: i32,
    gate_bit0: bool,
    mut paint: impl FnMut(i32, i32),
    mut set_color: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let _ = a2;
    let v3 = a2 + 1;
    let v6 = a1 - 2;
    set_color(0, -16_757_826);
    set_color(0, -16_777_210);
    let v7 = v6 - 4;
    let v4 = v3 + 2;
    let mut result = set_color(0, -16_777_210);
    if !gate_bit0 {
        let _ = v4;
        let v8 = v7 - 4;
        let mut count = 0;
        let mut i = 1;
        loop {
            result = count;
            if count >= v8 {
                break;
            }
            let color = if i % 4 >= 2 { -16_773_338 } else { -16_641_238 };
            paint(color, color);
            count += 1;
            i += 1;
        }
    }
    result
}

/// Mode-specific fields reset by `sub_418020`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State418020 {
    pub field1296: i32,
    pub field1300: i32,
    pub flags1448: u16,
    pub field1516: i32,
    pub field1912: i32,
    pub mode2048: i32,
}

impl State418020 {
    pub fn new() -> Self {
        Self {
            field1296: -1,
            field1300: -1,
            flags1448: 0xFFFF,
            field1516: -1,
            field1912: 1,
            mode2048: 2,
        }
    }
}

impl Default for State418020 {
    fn default() -> Self {
        Self::new()
    }
}

/// `sub_418020` (0x00418020): zeroes `+1296`, `+1300`, the `a2` buffer and
/// `+1516`, masks `*(u16 *)(a1 + 1448) &= 0xDF7F`, calls `sub_5241C0()`.
/// If `dword_853B58 != 0` and `*(a1 + 1912) != 0`, calls `sub_4176E0(a1)` and
/// dispatches on `*(a1 + 2048)`: 2 → `sub_417BC0`, 3 → `sub_417D60`,
/// 4 → `sub_417B50`, 5 → `sub_417AE0`, 6 → `sub_417DC0`, anything else →
/// `sub_417A10`. Returns the init result, the handler result, or `a1`.
pub fn sub_418020(
    a1: i32,
    state: &mut State418020,
    zeroed_buffer: &mut u8,
    gate_853b58: bool,
    mut init: impl FnMut() -> i32,
    mut on_enter: impl FnMut(i32),
    mut dispatch: impl FnMut(i32) -> i32,
) -> i32 {
    state.field1296 = 0;
    state.field1300 = 0;
    *zeroed_buffer = 0;
    state.flags1448 &= 0xDF7F;
    state.field1516 = 0;
    let mut result = init();
    if gate_853b58 {
        result = a1;
        if state.field1912 != 0 {
            on_enter(a1);
            let key = match state.mode2048 {
                2..=6 => state.mode2048,
                _ => 0,
            };
            result = dispatch(key);
        }
    }
    result
}

/// `sub_44F750` (0x0044F750): when `result != 0` copies that string into `a2`,
/// calls `sub_44FC80(13, 3)` and sets `dword_67616C = 1`; otherwise returns the
/// original (zero) result untouched.
pub fn sub_44f750(
    source: Option<&str>,
    out: &mut [u8],
    mut probe: impl FnMut(i32, i32) -> i32,
    flag_67616c: &mut i32,
) -> i32 {
    let Some(text) = source else {
        return 0;
    };
    let bytes = text.as_bytes();
    let copy_len = bytes.len().min(out.len().saturating_sub(1));
    out[..copy_len].copy_from_slice(&bytes[..copy_len]);
    if let Some(slot) = out.get_mut(copy_len) {
        *slot = 0;
    }
    let result = probe(13, 3);
    *flag_67616c = 1;
    result
}

/// `sub_4290B0` (0x004290B0): requires `*a2 != 0` and `*(v6 + 816) != 0`;
/// calls `sub_427520(v6 + 8, v6 + 20, off_5AE5E0)`. On a nonnegative result
/// selects 49152 / 0x3FFF when `dword_7C4BEC == 1` (depending on `a1 != 0`),
/// otherwise `sub_429350()`, calls `sub_42DDD0(a2[2], v3)`, stores
/// `a2[3]` into `byte_5CEF98` and returns `a2[3]`.
pub fn sub_4290b0(
    a1: i32,
    target: &mut [i32; 4],
    probe_gate: i32,
    flag_7c4bec: i32,
    mut probe: impl FnMut(i32) -> i32,
    mut fallback: impl FnMut() -> i32,
    mut apply: impl FnMut(i32, i32),
) -> i32 {
    let object = target[0];
    if object == 0 || probe_gate == 0 {
        return object;
    }
    let probed = probe(object);
    if probed < 0 {
        return probed;
    }
    let v3 = if flag_7c4bec == 1 {
        if a1 != 0 {
            49_152
        } else {
            0x3FFF
        }
    } else {
        fallback()
    };
    apply(target[2], v3);
    target[3]
}

/// Input state read by `sub_467EE0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input467ee0 {
    pub field38: i32,
    pub word_108: u16,
    pub word_110: u16,
    pub word_112: u16,
}

/// `sub_467EE0` (0x00467EE0): `v5 = *(a1 + 38) >> 16`; `a2 != 0` triggers
/// `sub_536110(-1, v5)` when word 110 is set, `a2 == 0` does so when word 108
/// is set. Word 112 additionally gates the `sub_4AB620` / `sub_4AB5B0` /
/// `sub_536110(v7, v5 - 4)` block when `sub_4AA050(-1) != 0` and
/// `(dword_8287C0 & 1) == 0`. Ends with `sub_49F990(3, -1)` for `a2 != 0` or
/// `sub_49F990(3, -13305387)` otherwise.
#[allow(clippy::too_many_arguments)]
pub fn sub_467ee0(
    input: &Input467ee0,
    a2: i32,
    gate_8287c0_bit0: bool,
    mut send: impl FnMut(i32, i32),
    mut check_allowed: impl FnMut(i32) -> i32,
    mut current: impl FnMut() -> i32,
    mut commit: impl FnMut(),
    mut tail: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let v5 = input.field38 >> 16;
    let v2 = -1;
    if a2 != 0 {
        if input.word_110 != 0 {
            send(-1, v5);
        }
    } else if input.word_108 != 0 {
        send(-1, v5);
    }
    if input.word_112 != 0 && a2 != 0 && check_allowed(v2) != 0 && !gate_8287c0_bit0 {
        let v7 = current();
        commit();
        send(v7, v5 - 4);
    }
    if a2 != 0 {
        tail(3, -1)
    } else {
        tail(3, -13_305_387)
    }
}

/// `sub_476CB0` (0x00476CB0): formats `base` into `out`, then appends
/// `" - <label>"` for kinds 0, 1, 3 and 4; other kinds only leave the base in
/// `out` and return the kind. `label(kind, field28)` encapsulates the type
/// switch's lookup calls (`sub_530080`, `sub_473450`+`sub_473580`, `sub_452080`).
pub fn sub_476cb0(
    out: &mut String,
    kind: i32,
    field28: i32,
    base: &str,
    mut label: impl FnMut(i32, i32) -> Option<String>,
) -> i32 {
    out.clear();
    out.push_str(base);
    if !matches!(kind, 0 | 1 | 3 | 4) {
        return kind;
    }
    if let Some(text) = label(kind, field28) {
        out.push_str(" - ");
        out.push_str(&text);
    }
    out.len() as i32
}

/// `sub_4530B0` (0x004530B0): returns the first slot index `i` with
/// `*(u32 *)((index << 9) + a1 + (i << 6) + 12) == -1`, where `index` is the
/// dword at `+8`. Returns -1 when `index == -1`, `sub_451120` fails,
/// `index >= v3[12]`, `sub_451150` fails or no slot matches.
pub fn sub_4530b0(
    index: i32,
    struct_count: i32,
    header_codes: &[i32],
    mut open_table: impl FnMut() -> bool,
    mut open_subtable: impl FnMut(i32) -> Option<i32>,
    mut slot_value: impl FnMut(usize) -> i32,
) -> i32 {
    if index == -1 {
        return -1;
    }
    if !open_table() {
        return -1;
    }
    if index >= struct_count {
        return -1;
    }
    let code = header_codes.get(index as usize).copied().unwrap_or(0);
    let Some(inner_count) = open_subtable(code) else {
        return -1;
    };
    for i in 0..inner_count.max(0) as usize {
        if slot_value(i) == -1 {
            return i as i32;
        }
    }
    -1
}

/// `sub_452980` (0x00452980): classification lookup.
///
/// Returns -1 when `sub_451090` fails or `v5[a3 + 2] == -1`. Otherwise calls
/// `sub_451120`, `sub_451150` (through `load_class`), then:
/// * if `sub_453090(class) != 0`: 0 when the entry is 0, else 3;
/// * else: the entry itself when it is <= 2, else 3.
pub fn sub_452980(
    a3: i32,
    mut table_ok: impl FnMut() -> bool,
    mut entry_at: impl FnMut(i32) -> i32,
    mut subtable_ok: impl FnMut() -> bool,
    mut load_class: impl FnMut(i32) -> (i32, bool),
) -> i32 {
    if !table_ok() {
        return -1;
    }
    let entry = entry_at(a3);
    if entry == -1 {
        return -1;
    }
    let _ = subtable_ok();
    let (_class_value, class_nonzero) = load_class(a3);
    if class_nonzero {
        if entry == 0 {
            return 0;
        }
    } else if entry <= 2 {
        return entry;
    }
    3
}

/// `sub_442EF0` (0x00442EF0): if `sub_4734F0()` is nonzero resolves
/// `v3 = sub_472920(a1)`; when `v3 != 0` and `dword_661A0C` is one of the two
/// special menus, `sub_53D630()` supplies a destination; if that is non-null
/// copies 28 bytes from `&dword_661A14` and returns 28. Otherwise returns the
/// last computed result (menu value when v3 != 0, 0 when the allocation
/// fails, or 0 when the gate is closed).
#[allow(clippy::too_many_arguments)]
pub fn sub_442ef0(
    a1: i32,
    mut gate: impl FnMut() -> i32,
    mut resolve: impl FnMut(i32) -> i32,
    menu_id: i32,
    is_menu_a: bool,
    is_menu_b: bool,
    mut allocate_target: impl FnMut() -> Option<usize>,
    targets: &mut [[u8; 28]],
    source: &[u8; 28],
) -> i32 {
    let mut v3 = 0;
    let mut result = gate();
    if result != 0 {
        result = resolve(a1);
        v3 = result;
    }
    if v3 != 0 {
        result = menu_id;
        if is_menu_a || is_menu_b {
            match allocate_target() {
                Some(index) => {
                    targets[index] = *source;
                    return 28;
                }
                None => result = 0,
            }
        }
    }
    result
}

/// `sub_439B00` (0x00439B00): advances the nearest-lap node by ±2 around
/// `dword_65A9D0`. The sign is negative when
/// `(dword_7C4CF0 == 0 && dot < 0) || (dword_7C4CF0 != 0 && dot > 0)` else
/// positive; wraps at both ends. Returns `sub_4399D0(pos, node)` or, when that
/// is false and `v12 != 0`, `sub_439AB0(pos, node, v12)`.
pub fn sub_439b00(
    road_node: i32,
    lap_length: i32,
    forward_sign: i32,
    dot_value: f64,
    mut near_node: impl FnMut(i32) -> bool,
    alt_count: i32,
    mut alt_lookup: impl FnMut(i32, i32) -> bool,
) -> bool {
    let reverse = (forward_sign == 0 && dot_value < 0.0) || (forward_sign != 0 && dot_value > 0.0);
    let step = if reverse { -2 } else { 2 };
    let mut node = road_node + step;
    if step < 0 {
        if node < 0 {
            node += lap_length;
        }
    } else if node >= lap_length {
        node -= lap_length;
    }
    let found = near_node(node);
    if !found && alt_count != 0 {
        return alt_lookup(node, alt_count);
    }
    found
}

/// `sub_443B40` (0x00443B40): confirmation handler. When `a3 == 13` and
/// `sub_443720(a1, a2)` is nonzero calls `sub_442EF0(*(int *)dword_661A0C)`;
/// when `dword_661A0C` is either special menu, calls `sub_53DC60()` and, if
/// nonzero, `sub_443A00()`. Always ends with `sub_4ACA70(a2, a1)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_443b40(
    a1: i32,
    a2: i32,
    a3: i32,
    menu_id: i32,
    mut confirm: impl FnMut(i32, i32) -> bool,
    mut on_confirm: impl FnMut(i32),
    menu_is_special: bool,
    mut check_menu: impl FnMut() -> i32,
    mut open_menu: impl FnMut(),
    mut fallback: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if a3 == 13 {
        if confirm(a1, a2) {
            on_confirm(menu_id);
        }
        let v5 = if menu_is_special { check_menu() } else { 0 };
        if v5 != 0 {
            open_menu();
        }
    }
    fallback(a2, a1)
}

/// `sub_443C10` (0x00443C10): confirmation handler variant. When `a3 == 13`
/// confirms through `sub_443720(a1, a2)` → `sub_442EF0(*(int *)dword_661A0C)`,
/// then rewrites `a2 = dword_661A0C`. Either special menu checks
/// `sub_53DC60()`; on nonzero calls `sub_53DCD0()`. Always ends with
/// `sub_4ACA70(a2, a1)` (with the rewritten `a2`).
#[allow(clippy::too_many_arguments)]
pub fn sub_443c10(
    a1: i32,
    a2: i32,
    a3: i32,
    menu_id: i32,
    menu_is_a: bool,
    menu_is_b: bool,
    mut confirm: impl FnMut(i32, i32) -> bool,
    mut on_confirm: impl FnMut(i32),
    mut check_menu: impl FnMut() -> i32,
    mut close_menu: impl FnMut(),
    mut fallback: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let mut tail_a2 = a2;
    if a3 == 13 {
        if confirm(a1, a2) {
            on_confirm(menu_id);
        }
        tail_a2 = menu_id;
        if (menu_is_a || menu_is_b) && check_menu() != 0 {
            close_menu();
        }
    }
    fallback(tail_a2, a1)
}

/// Node fields merged by `sub_460CA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node460ca0 {
    pub field60: i32,
    pub field62: i32,
}

/// `sub_460CA0` (0x00460CA0): for each of `dword_681DD8` nodes calls
/// `sub_4F48D0()`, obtains `v4 = sub_41C6A0(...)`, calls
/// `sub_4F4590(dword_7C4CF0, v4)`, copies `field62` to `field60`, then calls
/// `sub_4056E0(node)`. Returns the number of nodes.
pub fn sub_460ca0(
    nodes: &mut [Node460ca0],
    flip: i32,
    mut tick: impl FnMut(usize),
    mut prepare: impl FnMut(usize) -> i32,
    mut apply: impl FnMut(i32, i32),
    mut notify: impl FnMut(usize),
) -> i32 {
    for (i, node) in nodes.iter_mut().enumerate() {
        tick(i);
        let v4 = prepare(i);
        apply(flip, v4);
        node.field60 = node.field62;
        notify(i);
    }
    nodes.len() as i32
}

/// `sub_435180` (0x00435180): when `probe[0] == 0`, calls `sub_4338F0()`, then
/// scans 300 16-bit slot words: each non-`0xFFFF`, non-`-1` id whose node is
/// present (`dword_5E0B6C[378 * id] != 0`) ORs in `sub_437D00()`. If the OR
/// stays 0 returns `sub_42CDF0(32)` when `probe[1] != 0` else
/// `sub_42CDF0(18)`; otherwise returns 300. With `probe[0] != 0` returns it.
pub fn sub_435180(
    probe: &mut [i32; 2],
    mut start: impl FnMut(),
    slot_words: &[u16],
    mut node_present: impl FnMut(i16) -> bool,
    mut dirty_or: impl FnMut() -> i32,
    mut finish: impl FnMut(i32) -> i32,
) -> i32 {
    if probe[0] != 0 {
        return probe[0];
    }
    start();
    let mut v5 = 0i32;
    for i in 0..300usize {
        let word = slot_words.get(i).copied().unwrap_or(0xFFFF);
        if word != 0xFFFF {
            let v4 = word as i16;
            if v4 != -1 && node_present(v4) {
                v5 |= dirty_or();
            }
        }
    }
    if v5 == 0 {
        let code = if probe[1] != 0 { 32 } else { 18 };
        return finish(code);
    }
    300
}

/// `sub_472400` (0x00472400): when `dword_68A224 != 0`, builds four two-word
/// arguments (`sub_472360`, `sub_472250`, then merges them through
/// `sub_4721B0`; `sub_4722D0` merged; `sub_472200(list)` merged) and writes the
/// merged head back to `dword_68A224`. When the list head is zero only
/// `sub_473490()` runs and its result is returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_472400(
    list_head: i32,
    mut clear: impl FnMut() -> i32,
    mut make_a: impl FnMut() -> [i32; 2],
    mut make_b: impl FnMut() -> [i32; 2],
    mut merge: impl FnMut(&mut [i32; 2], [i32; 2]),
    mut make_c: impl FnMut() -> [i32; 2],
    mut make_from_list: impl FnMut(i32) -> [i32; 2],
    head_out: &mut i32,
) -> i32 {
    let result = clear();
    if list_head == 0 {
        return result;
    }
    let mut merged = make_a();
    let second = make_b();
    merge(&mut merged, second);
    let third = make_c();
    merge(&mut merged, third);
    let fourth = make_from_list(list_head);
    merge(&mut merged, fourth);
    *head_out = merged[0];
    merged[0]
}

/// `sub_478DE0` (0x00478DE0): packs a pending key.
///
/// When `dword_72B5AC` (`key`) is not in `{-1, 2..=11, 59..=68, 74, 78}`,
/// `a1 >= 32` and `(IsTable[(u8)(a1 + 1)] & 0x20) == 0`, computes
/// `(sub_478DB0(a1) << 24) + (key << 8) + 4`. A nonzero low byte of
/// `dword_68C448` replaces the value and clears that global. If the low byte
/// of the final value is nonzero, emits `sub_42E0F0(37, 127, key)` and
/// `sub_479B80()`. Returns the packed dword.
pub fn sub_478de0(
    a1: i32,
    key: i32,
    is_table: &[u8],
    mut map: impl FnMut(i32) -> i32,
    pending: &mut i32,
    mut accept: impl FnMut(i32, i32, i32),
    mut finish: impl FnMut(),
) -> i32 {
    let key_blocked = matches!(key, -1 | 2..=11 | 59..=68 | 74 | 78);
    let mut v4 = 0i32;
    if !key_blocked {
        let index = ((a1 + 1) & 0xFF) as usize;
        let table_byte = is_table.get(index).copied().unwrap_or(0);
        if a1 >= 32 && (table_byte & 0x20) == 0 {
            v4 = (map(a1) << 24).wrapping_add(key << 8).wrapping_add(4);
        }
    }
    if (*pending as u8) != 0 {
        v4 = *pending;
        *pending = 0;
    }
    if (v4 as u8) != 0 {
        accept(37, 127, key);
        finish();
    }
    v4
}

/// Timers reset by `sub_44ADA0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timers44ada0 {
    /// Bytes at `+2508`.
    pub active: [u8; 4],
    /// Bytes at `+2560`.
    pub secondary_active: [u8; 4],
    /// Dwords at `+808 + 80 * slot`.
    pub has_timer: [i32; 4],
    /// Dwords at `+748 + 80 * slot`.
    pub timer_id: [i32; 4],
}

/// `sub_44ADA0` (0x0044ADA0): for `slot = a2`, when `active[slot]` is set,
/// prepares `v5 = 0.18000001f32` through `sub_4497D0(a1, slot, &v5)`; if
/// `has_timer[slot] != 0` calls `sub_539A70(1, a3, v5, 1, timer_id[slot])`;
/// clears `active[slot]` and `secondary_active[slot]`. Returns whether the slot
/// was active.
#[allow(clippy::too_many_arguments)]
pub fn sub_44ada0(
    a1: i32,
    slot: usize,
    timers: &mut Timers44ada0,
    a3: f32,
    mut prepare: impl FnMut(i32, usize, &mut f32),
    mut emit: impl FnMut(i32, f32, f32, i32, i32),
) -> bool {
    if timers.active[slot] == 0 {
        return false;
    }
    let mut v5 = 0.180_000_01f32;
    prepare(a1, slot, &mut v5);
    if timers.has_timer[slot] != 0 {
        emit(1, a3, v5, 1, timers.timer_id[slot]);
    }
    timers.active[slot] = 0;
    timers.secondary_active[slot] = 0;
    true
}

/// `sub_466E10` (0x00466E10): reads a mode through `sub_548660(a2,
/// &dword_684A28)`, calls `sub_466E90(a1)`, then dispatches mode 0/1 to
/// `sub_467020()` and mode 2 to `sub_468680()`; stores `dword_9E6D54` into
/// `dword_686060` and `dword_68605C`, zeroes `dword_686064`, returns
/// `sub_482070()`. Modes above 2 call neither handler.
#[allow(clippy::too_many_arguments)]
pub fn sub_466e10(
    a1: i32,
    a2: i32,
    mut probe: impl FnMut(i32, i32, &mut i32),
    mut reset: impl FnMut(i32),
    mut mode_0_or_1: impl FnMut(),
    mut mode_2: impl FnMut(),
    tick: i32,
    outputs: &mut [i32; 3],
    mut tail: impl FnMut() -> i32,
) -> i32 {
    let mut state = 0i32;
    probe(a1, a2, &mut state);
    reset(a1);
    match state {
        0 => {}
        1 => mode_0_or_1(),
        2 => mode_2(),
        _ => {}
    }
    outputs[0] = tick;
    outputs[1] = tick;
    outputs[2] = 0;
    tail()
}

/// Named calls ordered by `sub_465FC0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase465fc0 {
    Sub477320,
    Sub4510F0,
    Sub465DD0,
    Sub4661C0,
    Sub472B20,
    Sub5057A0,
}

/// `sub_465FC0` (0x00465FC0): calls `sub_477320()`, installs the request
/// through `sub_4510F0(nullptr, &dword_7C4CDC, v2, 0)` (with `v2[42] = a1`),
/// calls `sub_465DD0()`, `sub_4661C0()`, then when `sub_472B20() != 0 &&
/// v2[3] != 3` clears bits 0 and 7 of five menu flag bytes (`&= 0x7E`),
/// otherwise sets them (`|= 0x81`). Finally calls `sub_5057A0()` and returns
/// 0.
pub fn sub_465fc0(
    a1: i32,
    v2_3: i32,
    flags: &mut [u8; 5],
    mut phase: impl FnMut(Phase465fc0, i32) -> i32,
) -> i32 {
    phase(Phase465fc0::Sub477320, 0);
    phase(Phase465fc0::Sub4510F0, a1);
    phase(Phase465fc0::Sub465DD0, 0);
    phase(Phase465fc0::Sub4661C0, 0);
    let enabled = phase(Phase465fc0::Sub472B20, v2_3) != 0 && v2_3 != 3;
    if enabled {
        for flag in flags.iter_mut() {
            *flag &= 0x7E;
        }
    } else {
        for flag in flags.iter_mut() {
            *flag |= 0x81;
        }
    }
    phase(Phase465fc0::Sub5057A0, 0);
    0
}

/// The six global indices written by `sub_477880`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BindIndices477880 {
    pub g_7c4ba8: i32,
    pub g_7c4bac: i32,
    pub g_7c4bb0: i32,
    pub g_7c4b54: i32,
    pub g_7c4b58: i32,
    pub g_7c4b5c: i32,
}

/// `sub_477880` (0x00477880): `v1 = sub_4E0330()`. In two-player mode
/// (`dword_7C4BEC == 1`) `dword_7C4BA8/BAC/BB0 = sub_477830(v1[20/21/22])`;
/// always `dword_7C4B54/58/5C = sub_477830(v1[1/2/3])`. Returns the last value.
pub fn sub_477880(
    source: &[u32; 23],
    two_player: bool,
    out: &mut BindIndices477880,
    mut convert: impl FnMut(u32) -> i32,
) -> i32 {
    if two_player {
        out.g_7c4ba8 = convert(source[20]);
        out.g_7c4bac = convert(source[21]);
        out.g_7c4bb0 = convert(source[22]);
    }
    out.g_7c4b54 = convert(source[1]);
    out.g_7c4b58 = convert(source[2]);
    let result = convert(source[3]);
    out.g_7c4b5c = result;
    result
}

/// `sub_443A00` (0x00443A00): for either special menu calls
/// `sub_53DB90(0, 0)`; if that is zero returns 14; otherwise calls
/// `sub_53DCD0()` and returns 0. For other menus returns 14 without calling.
pub fn sub_443a00(
    menu_is_special: bool,
    mut check: impl FnMut(i32, i32) -> i32,
    mut close: impl FnMut(),
) -> i32 {
    if !menu_is_special {
        return 14;
    }
    if check(0, 0) == 0 {
        return 14;
    }
    close();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    // 1 -------------------------------------------------------------------
    #[test]
    fn sub_4168c0_tail_forwards_result() {
        let mut calls = 0;
        let r = sub_4168c0(|| {
            calls += 1;
            0x77
        });
        assert_eq!(r, 0x77);
        assert_eq!(calls, 1);
    }

    // 2 -------------------------------------------------------------------
    #[test]
    fn sub_44fed0_tail_forwards_result() {
        let mut calls = 0;
        let r = sub_44fed0(|| {
            calls += 1;
            -9
        });
        assert_eq!(r, -9);
        assert_eq!(calls, 1);
    }

    // 3 -------------------------------------------------------------------
    #[test]
    fn sub_460d20_runs_unwind_before_tail() {
        let log = RefCell::new(Vec::new());
        let r = sub_460d20(
            || log.borrow_mut().push("unwind"),
            || {
                log.borrow_mut().push("tail");
                0x51
            },
        );
        assert_eq!(r, 0x51);
        assert_eq!(*log.borrow(), vec!["unwind", "tail"]);
    }

    // 4 -------------------------------------------------------------------
    #[test]
    fn sub_472980_forwards_stack_copy() {
        let seen = Cell::new(0);
        let r = sub_472980(0x1234, |p| {
            seen.set(*p);
            *p + 1
        });
        assert_eq!(r, 0x1235);
        assert_eq!(seen.get(), 0x1234);
    }

    // 5 -------------------------------------------------------------------
    #[test]
    fn sub_473490_zeroes_this_through_memset() {
        let got = Cell::new((0, 0));
        let r = sub_473490(0x1000, |p, v| {
            got.set((p, v));
            0x1000
        });
        assert_eq!(r, 0x1000);
        assert_eq!(got.get(), (0x1000, 0));
    }

    // 6 -------------------------------------------------------------------
    #[test]
    fn sub_453950_runs_prelude_then_callback() {
        let log = RefCell::new(Vec::new());
        let r = sub_453950(
            || log.borrow_mut().push("prelude"),
            || {
                log.borrow_mut().push("callback");
                0x22
            },
        );
        assert_eq!(r, 0x22);
        assert_eq!(*log.borrow(), vec!["prelude", "callback"]);
    }

    // 7 -------------------------------------------------------------------
    #[test]
    fn sub_472940_returns_one_on_probe_or_tail_hit() {
        let prepared = Cell::new(0);
        let tail_calls = Cell::new(0);
        let r = sub_472940(
            0x10,
            |a| prepared.set(a),
            || 1,
            || {
                tail_calls.set(tail_calls.get() + 1);
                0
            },
        );
        assert_eq!(r, 1);
        assert_eq!(prepared.get(), 0x10);
        assert_eq!(tail_calls.get(), 0);

        let r = sub_472940(0x10, |_| {}, || 0, || 0);
        assert_eq!(r, 0);

        let r = sub_472940(0x10, |_| {}, || 0, || 9);
        assert_eq!(r, 1);
    }

    // 8 -------------------------------------------------------------------
    #[test]
    fn sub_47c270_runs_six_steps_in_order() {
        let log = RefCell::new(Vec::new());
        let r = sub_47c270(0x33, |s| log.borrow_mut().push(s));
        assert_eq!(r, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                Step47C270::Sub538150,
                Step47C270::Sub492550(0x33),
                Step47C270::Sub491390,
                Step47C270::Sub4EC810,
                Step47C270::Sub5384D0,
                Step47C270::Sub538170,
            ]
        );
    }

    // 9 -------------------------------------------------------------------
    #[test]
    fn sub_432f00_orders_calls_and_returns_last_tail() {
        let log = RefCell::new(Vec::new());
        let mut r = sub_432f00(
            true,
            || {
                log.borrow_mut().push("4f7340");
                0x50
            },
            || log.borrow_mut().push("4327b0"),
            || log.borrow_mut().push("4ca100"),
            || log.borrow_mut().push("4323f0"),
            || log.borrow_mut().push("432560"),
            || log.borrow_mut().push("432bc0"),
            || log.borrow_mut().push("432e40"),
        );
        assert_eq!(r, 0x50);
        assert_eq!(
            *log.borrow(),
            vec![
                "4f7340", "4327b0", "4f7340", "4ca100", "4323f0", "4f7340", "432560", "432bc0",
                "432e40", "4f7340",
            ]
        );
        log.borrow_mut().clear();
        r = sub_432f00(
            false,
            || {
                log.borrow_mut().push("4f7340");
                0x51
            },
            || log.borrow_mut().push("4327b0"),
            || log.borrow_mut().push("4ca100"),
            || log.borrow_mut().push("4323f0"),
            || log.borrow_mut().push("432560"),
            || log.borrow_mut().push("432bc0"),
            || log.borrow_mut().push("432e40"),
        );
        assert_eq!(r, 0x51);
        assert!(!log.borrow().contains(&"432560"));
        assert_eq!(log.borrow().len(), 9);
    }

    // 10 ------------------------------------------------------------------
    #[test]
    fn sub_465ad0_sets_or_clears_found_row_bits() {
        let log = RefCell::new(Vec::new());
        let mut flags = vec![0u8; 2];
        let mut existing = 0;
        let r = sub_465ad0(
            0x1234,
            |this| {
                assert_eq!(this, 0x1234);
                Some(1)
            },
            &mut flags,
            4,
            &mut existing,
            |base, i| {
                log.borrow_mut().push((base, i));
                if i == 2 {
                    5
                } else {
                    0
                }
            },
        );
        assert_eq!(r, 0);
        assert_eq!(flags[1], 0x81);
        assert_eq!(existing, 0);
        assert_eq!(*log.borrow(), vec![(0x7C4B80, 1), (0x7C4B80, 2)]);

        // All modes <= 2: the found row is masked with & 0x7E and the flag is set.
        let mut flags = vec![0u8; 2];
        let mut existing = 0;
        let r = sub_465ad0(0x1234, |_| Some(1), &mut flags, 4, &mut existing, |_, _| 2);
        assert_eq!(r, 0);
        assert_eq!(flags[1], 0);
        assert_eq!(existing, 1);

        // Pre-existing flag also forces the clear even when a row is > 2.
        let mut flags = vec![0x80u8];
        let mut existing = 5;
        let r = sub_465ad0(0, |_| Some(0), &mut flags, 2, &mut existing, |_, _| 7);
        assert_eq!(r, 0);
        assert_eq!(flags[0], 0);
        assert_eq!(existing, 1);

        // Missing row: no mode scan and no writes.
        let mut flags = vec![0x40u8];
        let mut existing = 0;
        let r = sub_465ad0(
            0,
            |_| None,
            &mut flags,
            4,
            &mut existing,
            |_, _| panic!("row scan must not run"),
        );
        assert_eq!(r, 0);
        assert_eq!(flags[0], 0x40);
        assert_eq!(existing, 0);
    }

    // 11 ------------------------------------------------------------------
    #[test]
    fn sub_467d80_emits_one_92_quad_then_four_96_quads() {
        let log = RefCell::new(Vec::new());
        let r = sub_467d80(0x11, 0x22, |quad| {
            log.borrow_mut().push(quad);
            0x99
        });
        assert_eq!(r, 0x99);
        let log = log.borrow();
        assert_eq!(log.len(), 5);
        assert_eq!(log[0], [0x11; 4]);
        for quad in &log[1..] {
            assert_eq!(*quad, [0x22; 4]);
        }
    }

    // 12 ------------------------------------------------------------------
    #[test]
    fn sub_4643a0_swaps_row_bits_and_attaches_callback() {
        let log = RefCell::new(Vec::new());
        let mut first = 0xFFu8;
        let mut second = 0x00u8;
        let mut rows = vec![MenuRow::default(); 2];
        let r = sub_4643a0(
            0xA1,
            0xA2,
            &mut first,
            &mut second,
            false,
            |a2| {
                assert_eq!(a2, 0xA2);
                Some(1)
            },
            &mut rows,
            |i| log.borrow_mut().push((0, i as i32)),
            |i, v| log.borrow_mut().push((1, i as i32 + v)),
            |a1| log.borrow_mut().push((2, a1)),
        );
        assert_eq!(r, 0);
        assert_eq!(first, 0x7F);
        assert_eq!(second, 0x80);
        assert_eq!(rows[1].callback, 0x0046_4180);
        assert_eq!(*log.borrow(), vec![(0, 1), (1, 1), (2, 0xA1)]);

        let mut first = 0x00u8;
        let mut second = 0x80u8;
        let mut rows = vec![MenuRow::default()];
        let r = sub_4643a0(
            0,
            0,
            &mut first,
            &mut second,
            true,
            |_| None,
            &mut rows,
            |_| panic!("no attach"),
            |_, _| panic!("no select"),
            |_| panic!("no finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(first, 0x80);
        assert_eq!(second, 0x00);
        assert_eq!(rows[0].callback, 0);

        let mut first = 0x80u8;
        let mut second = 0x00u8;
        let mut rows = vec![MenuRow::default()];
        let r = sub_4643a0(
            0,
            0,
            &mut first,
            &mut second,
            false,
            |_| None,
            &mut rows,
            |_| panic!("no attach"),
            |_, _| panic!("no select"),
            |_| panic!("no finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(first, 0x00);
        assert_eq!(second, 0x80);
        assert_eq!(rows[0].callback, 0);
    }

    // 13 ------------------------------------------------------------------
    #[test]
    fn sub_466730_swaps_row_bits_and_attaches_second_callback() {
        let log = RefCell::new(Vec::new());
        let mut first = 0x80u8;
        let mut second = 0x00u8;
        let mut rows = vec![MenuRow::default(); 2];
        let r = sub_466730(
            0xB1,
            &mut first,
            &mut second,
            false,
            |this| {
                assert_eq!(this, 0xB1);
                Some(0)
            },
            &mut rows,
            |i| log.borrow_mut().push((0, i as i32)),
            |i, v| log.borrow_mut().push((1, i as i32 + v)),
            |v| log.borrow_mut().push((2, v)),
            || log.borrow_mut().push((3, -1)),
        );
        assert_eq!(r, 0);
        assert_eq!(first, 0x00);
        assert_eq!(second, 0x80);
        assert_eq!(rows[0].callback, 0x0046_63D0);
        assert_eq!(*log.borrow(), vec![(0, 0), (1, 0), (2, 0), (3, -1)]);

        let mut first = 0x00u8;
        let mut second = 0x00u8;
        let mut rows = vec![MenuRow::default()];
        let r = sub_466730(
            0,
            &mut first,
            &mut second,
            true,
            |_| None,
            &mut rows,
            |_| panic!("no attach"),
            |_, _| panic!("no select"),
            |_| panic!("no sub"),
            || panic!("no finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(first, 0x80);
        assert_eq!(second, 0x00);
        assert_eq!(rows[0].callback, 0);
    }

    // 14 ------------------------------------------------------------------
    #[test]
    fn sub_479950_sets_or_clears_enabled_bit() {
        let mut flags = vec![0x00u8, 0x01u8];
        let r = sub_479950(0, |_| Some(0), &mut flags, || 0);
        assert_eq!(r, 0);
        assert_eq!(flags[0], 0x01);

        let r = sub_479950(0, |_| Some(1), &mut flags, || 5);
        assert_eq!(r, 0);
        assert_eq!(flags[1], 0x00);

        flags[1] = 0x7F;
        let predicate_called = Cell::new(0);
        let r = sub_479950(
            0,
            |_| None,
            &mut flags,
            || {
                predicate_called.set(1);
                1
            },
        );
        assert_eq!(r, 0);
        assert_eq!(flags[1], 0x7F);
        assert_eq!(predicate_called.get(), 0);
    }

    // 15 ------------------------------------------------------------------
    #[test]
    fn sub_44da70_clears_slots_and_restores_pending_entries() {
        let mut slot = ResetBlock44da70 {
            slot_flags: [1; 4],
            secondary_flags: [1; 4],
            pending: [1, 0, 1],
            counters_a: [9; 7],
            counters_b: [9; 4],
        };
        let slots = RefCell::new(Vec::new());
        let restores = RefCell::new(Vec::new());
        let r = sub_44da70(
            0x2000,
            &mut slot,
            |a1, i| {
                assert_eq!(a1, 0x2000);
                slots.borrow_mut().push(i);
            },
            |a1, sel, a, b, c, f, g| {
                restores.borrow_mut().push((a1, sel, a, b, c, f, g));
            },
        );
        assert_eq!(r, 0x2000);
        assert_eq!(*slots.borrow(), vec![0, 1, 2, 3]);
        assert_eq!(
            *restores.borrow(),
            vec![(0x2000, 3, 6, 8, 1, 0.0, 0), (0x2000, 5, 5, 10, 1, 0.0, 0),]
        );
        assert_eq!(slot.slot_flags, [0; 4]);
        assert_eq!(slot.secondary_flags, [0; 4]);
        assert_eq!(slot.pending, [0; 3]);
        assert_eq!(slot.counters_a, [0; 7]);
        assert_eq!(slot.counters_b, [0; 4]);
    }

    // 16 ------------------------------------------------------------------
    #[test]
    fn sub_413f90_dispatches_history_and_kind_codes() {
        // a1 == 2 with dword_7C4CE4 >= 10 returns the event untouched.
        let mut tables = Tables413f90::with_capacity(8);
        tables.dword_7c4ce4 = 10;
        let mut event = Event413f90::new(0x1234, 2);
        let log = RefCell::new(Vec::new());
        let out = sub_413f90(
            2,
            &mut event,
            None,
            &mut tables,
            |_| panic!("probe must not run"),
            |flag, a1, slot, code| {
                log.borrow_mut().push((flag, a1, slot, code));
                0x55
            },
        );
        assert_eq!(out, Outcome413f90::RetainedEvent);
        assert_eq!(event.code, 0x1234);
        assert!(log.borrow().is_empty());

        // a1 == 2 below the threshold records word/byte and emits 16/15 codes.
        tables.dword_7c4ce4 = 9;
        tables.dword_5aceb4 = 1;
        let probe_called = Cell::new(0);
        let out = sub_413f90(
            2,
            &mut event,
            None,
            &mut tables,
            |arg| {
                probe_called.set(arg);
                1
            },
            |flag, a1, slot, code| {
                log.borrow_mut().push((flag, a1, slot, code));
                if flag == 1 {
                    0x66
                } else {
                    0x77
                }
            },
        );
        assert_eq!(out, Outcome413f90::Handler(0x66));
        assert_eq!(tables.word_5cce20, 0x1234);
        assert_eq!(tables.byte_5cce22, 2);
        assert_eq!(probe_called.get(), 1);
        assert_eq!(*log.borrow(), vec![(0, 2, None, 16), (1, 2, None, 0x34)]);
        assert_eq!(event.code, 0x1234);

        // a1 == 1 duplicate consumes the event (`code = 0xFFFF`) without emits.
        let mut tables = Tables413f90::with_capacity(8);
        tables.history_code[2] = 0x1234;
        tables.history_kind[4] = 2;
        let mut event = Event413f90::new(0x1234, 2);
        let log = RefCell::new(Vec::new());
        let out = sub_413f90(
            1,
            &mut event,
            Some(1),
            &mut tables,
            |_| panic!("no probe"),
            |flag, a1, slot, code| {
                log.borrow_mut().push((flag, a1, slot, code));
                0
            },
        );
        assert_eq!(out, Outcome413f90::RetainedEvent);
        assert_eq!(event.code, 0xFFFF);
        assert!(log.borrow().is_empty());

        // a1 == 1 new event stores the pair; dword_5ACEB4 != 1 with probe 0
        // selects 138/139, kind 3 picks 139 and the low code byte is 0x22.
        let mut tables = Tables413f90::with_capacity(8);
        tables.dword_5aceb4 = 1;
        let mut event = Event413f90::new(0x2222, 3);
        let log = RefCell::new(Vec::new());
        let out = sub_413f90(
            1,
            &mut event,
            Some(2),
            &mut tables,
            |arg| {
                assert_eq!(arg, 1);
                0
            },
            |flag, a1, slot, code| {
                log.borrow_mut().push((flag, a1, slot, code));
                if flag == 1 {
                    0x44
                } else {
                    0x55
                }
            },
        );
        assert_eq!(out, Outcome413f90::Handler(0x44));
        assert_eq!(tables.history_code[4], 0x2222);
        assert_eq!(tables.history_kind[8], 3);
        assert_eq!(
            *log.borrow(),
            vec![(0, 1, Some(2), 139), (1, 1, Some(2), 0x22)]
        );

        // Unknown kind: only the second emit, with the low code byte.
        let mut tables = Tables413f90::with_capacity(8);
        tables.dword_5aceb4 = 1;
        let mut event = Event413f90::new(0xAB34, 0x0A);
        let log = RefCell::new(Vec::new());
        let out = sub_413f90(
            3,
            &mut event,
            None,
            &mut tables,
            |_| 1,
            |flag, a1, slot, code| {
                log.borrow_mut().push((flag, a1, slot, code));
                0x88
            },
        );
        assert_eq!(out, Outcome413f90::Handler(0x88));
        assert_eq!(*log.borrow(), vec![(1, 3, None, 0x34)]);

        // 0xFFFF is consumed up front.
        let mut tables = Tables413f90::with_capacity(8);
        let mut event = Event413f90::new(0xFFFF, 2);
        let out = sub_413f90(
            2,
            &mut event,
            None,
            &mut tables,
            |_| panic!("no probe"),
            |_, _, _, _| panic!("no emit"),
        );
        assert_eq!(out, Outcome413f90::RetainedEvent);
    }

    // 17 ------------------------------------------------------------------
    #[test]
    fn sub_438de0_checks_slot_table_then_squared_distance() {
        let mut a1 = [0.0f32; 40];
        a1[2] = 10.0;
        a1[4] = 0.0;
        let slots = [1i16, 5, 9];
        assert!(sub_438de0(&a1, 5, &slots, 2, || 0, 0.0, 0.0, 10.0));
        // Distance just over the radius fails.
        a1[2] = 10.001;
        assert!(!sub_438de0(&a1, 5, &slots, 2, || 0, 0.0, 0.0, 10.0));
        // The check callback vetoes the node.
        a1[2] = 10.0;
        assert!(!sub_438de0(&a1, 5, &slots, 2, || 1, 0.0, 0.0, 10.0));
        // a2 == -1 is rejected at the first mismatch.
        assert!(!sub_438de0(&a1, -1, &slots, 2, || 0, 0.0, 0.0, 10.0));
        // Not found: at i == max_index the loop returns false.
        assert!(!sub_438de0(
            &a1,
            7,
            &slots,
            2,
            || panic!("must not check"),
            0.0,
            0.0,
            10.0
        ));
        // Non-axis centre: dx=3, dz=4, radius 5 is exactly on the boundary.
        a1[2] = 13.0;
        a1[4] = 8.0;
        assert!(sub_438de0(&a1, 5, &slots, 2, || 0, 10.0, 4.0, 5.0));
        a1[4] = 8.001;
        assert!(!sub_438de0(&a1, 5, &slots, 2, || 0, 10.0, 4.0, 5.0));
    }

    // 18 ------------------------------------------------------------------
    #[test]
    fn sub_434c20_culls_and_expands_triangle_records() {
        let make_vertices = || {
            vec![
                Vertex434c20 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    ..Vertex434c20::default()
                },
                Vertex434c20 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                    ..Vertex434c20::default()
                },
                Vertex434c20 {
                    x: 4.0,
                    y: 5.0,
                    z: 0.0,
                    ..Vertex434c20::default()
                },
                Vertex434c20 {
                    x: 7.0,
                    y: 8.0,
                    z: 0.0,
                    ..Vertex434c20::default()
                },
            ]
        };
        let tri = Tri434c20 {
            idx: [0, 1, 2, 3],
            tex: 1,
            tex_flags: 0,
            anim: 0,
            flags11: 0,
            scroll12: 0,
        };
        let uv: Vec<f32> = (0..1024).map(|i| i as f32).collect();
        let textures = vec![Tex434c20 { meta: 0 }; 8];

        // Baseline: emits with vertices [v21, v22, v9, v23] = [1, 0, 3, 2].
        let mut vertices = make_vertices();
        let mut out = vec![Out434c20::default(); 4];
        let emitted = sub_434c20(
            1,
            &[tri],
            &mut vertices,
            &mut out,
            &textures,
            &uv,
            false,
            0,
            0,
            0,
        );
        assert_eq!(emitted, 1);
        assert_eq!(out[0].vertices, [1, 0, 3, 2]);
        assert_eq!(out[0].texture, 1);
        assert_eq!(out[0].flags, 4);
        assert_eq!(out[0].pad4, 0);
        assert_eq!(out[0].uv, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert_eq!(out[0].tex_scale, 0.0);
        assert_eq!(out[1], Out434c20::default());

        // Same triangle with dword_686370 == 1 culls it (both comparisons are false).
        let mut out = vec![Out434c20::default(); 1];
        let emitted = sub_434c20(
            1,
            &[tri],
            &mut vertices,
            &mut out,
            &textures,
            &uv,
            false,
            0,
            1,
            0,
        );
        assert_eq!(emitted, 0);
        assert_eq!(out[0], Out434c20::default());

        // All four vertices flagged at bit 0 cull by the AND test.
        let mut flagged = make_vertices();
        for v in flagged.iter_mut() {
            v.flags = 1;
        }
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                1,
                &[tri],
                &mut flagged,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                0
            ),
            0
        );

        // Geometry predicate: v22=(0,0), v21=(1,0), v9=(0,1), v23=(1,1):
        // cross_a < cross_b is true and cross_c < cross_d is true.
        let mut geom = vec![
            Vertex434c20 {
                x: 0.0,
                y: 0.0,
                ..Vertex434c20::default()
            },
            Vertex434c20 {
                x: 1.0,
                y: 0.0,
                ..Vertex434c20::default()
            },
            Vertex434c20 {
                x: 0.0,
                y: 1.0,
                ..Vertex434c20::default()
            },
            Vertex434c20 {
                x: 1.0,
                y: 1.0,
                ..Vertex434c20::default()
            },
        ];
        let geom_tri = Tri434c20 {
            idx: [0, 1, 3, 2],
            ..tri
        };
        let mut out = vec![Out434c20::default(); 1];
        // dword_686370 == 0 disagrees with (true) on both comparisons -> culled.
        assert_eq!(
            sub_434c20(
                1,
                &[geom_tri],
                &mut geom,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                0
            ),
            0
        );
        // dword_686370 == 1 agrees with both true comparisons -> emitted.
        assert_eq!(
            sub_434c20(
                1,
                &[geom_tri],
                &mut geom,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                1,
                0
            ),
            1
        );

        // y gate: sum_y = 8, * 0.25 = 2 < 20 adds bit 0x10 only when gated.
        let mut low_y = make_vertices();
        for v in low_y.iter_mut() {
            v.y = 2.0;
        }
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                1,
                &[tri],
                &mut low_y,
                &mut out,
                &textures,
                &uv,
                true,
                1,
                0,
                0
            ),
            1
        );
        assert_eq!(out[0].flags, 4 | 0x10);
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                1,
                &[tri],
                &mut low_y,
                &mut out,
                &textures,
                &uv,
                true,
                0,
                0,
                0
            ),
            1
        );
        assert_eq!(out[0].flags, 4);
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                1,
                &[tri],
                &mut low_y,
                &mut out,
                &textures,
                &uv,
                false,
                1,
                0,
                0
            ),
            1
        );
        assert_eq!(out[0].flags, 4);

        // UV block index >= 64 sets 0x40; flags11 bit 0x40 sets 8.
        let mut vertices = make_vertices();
        let mut out = vec![Out434c20::default(); 1];
        let uv_tri = Tri434c20 {
            tex_flags: 0x80,
            flags11: 0x40,
            ..tri
        };
        assert_eq!(
            sub_434c20(
                1,
                &[uv_tri],
                &mut vertices,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                0
            ),
            1
        );
        assert_eq!(out[0].flags, 4 | 0x40 | 8);
        assert_eq!(out[0].uv[0], 256.0);
        assert_eq!(out[0].uv[7], 263.0);

        // Scrolling branch: v11=0x20 -> uv base 64, step 8>>3 = 1,
        // clock 64 -> v13 = 0.25, every V (odd uv index) advances by 0.25.
        let mut vertices = make_vertices();
        let mut out = vec![Out434c20::default(); 1];
        let scroll_tri = Tri434c20 {
            tex_flags: 0x20,
            flags11: 0x20,
            scroll12: 8,
            ..tri
        };
        assert_eq!(
            sub_434c20(
                1,
                &[scroll_tri],
                &mut vertices,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                64
            ),
            1
        );
        assert_eq!(out[0].flags, 4 | 0x40);
        assert_eq!(
            out[0].uv,
            [64.0, 65.25, 66.0, 67.25, 68.0, 69.25, 70.0, 71.25]
        );

        // Animation branch: (clock 10 / step 2) % 4 = 1 -> texture 2 + 1 = 3.
        let mut vertices = make_vertices();
        let mut out = vec![Out434c20::default(); 1];
        let anim_tri = Tri434c20 {
            tex: 2,
            anim: 4,
            scroll12: 16,
            ..tri
        };
        assert_eq!(
            sub_434c20(
                1,
                &[anim_tri],
                &mut vertices,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                10
            ),
            1
        );
        assert_eq!(out[0].texture, 3);
        assert_eq!(out[0].flags, 4);

        // Fogged quad texture (meta 0x42): tex_scale = sum_y * 0.25 = 3.75,
        // colours become 0x7F7F7F7F and flags |= 0x81.
        let mut vertices = make_vertices();
        let mut fogged = textures.clone();
        fogged[1].meta = 0x42;
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                1,
                &[tri],
                &mut vertices,
                &mut out,
                &fogged,
                &uv,
                false,
                0,
                0,
                0
            ),
            1
        );
        assert_eq!(out[0].tex_scale, 3.75);
        assert_eq!(out[0].flags, 4 | 0x81);
        for index in [1usize, 0, 3, 2] {
            assert_eq!(vertices[index].color, 0x7F7F_7F7F);
        }

        // count == 0 emits nothing.
        let mut out = vec![Out434c20::default(); 1];
        assert_eq!(
            sub_434c20(
                0,
                &[tri],
                &mut vertices,
                &mut out,
                &textures,
                &uv,
                false,
                0,
                0,
                0
            ),
            0
        );
    }

    // 19 ------------------------------------------------------------------
    #[test]
    fn sub_47fb20_expands_masks_into_paired_apply_calls() {
        let log = RefCell::new(Vec::new());
        let primary: Vec<i32> = (0..32).collect();
        let secondary: Vec<i32> = (100..132).collect();
        let r = sub_47fb20(
            0,
            &[0b0000_0101, 0],
            &primary,
            &secondary,
            |i| log.borrow_mut().push((0, i as i32)),
            |id, flag| log.borrow_mut().push((1, id * 10 + flag)),
        );
        assert_eq!(r, 0);
        let log = log.borrow();
        assert_eq!(log[0], (0, 0));
        assert_eq!(log[1], (1, 1));
        assert_eq!(log[2], (1, 1000));
        assert_eq!(log[3], (1, 41));
        assert_eq!(log[4], (1, 1040));
        assert_eq!(log[5], (0, 1));
        assert_eq!(log.len(), 6);

        let log = RefCell::new(Vec::new());
        let r = sub_47fb20(
            7,
            &[0xFF],
            &primary,
            &secondary,
            |_| log.borrow_mut().push((0, 0)),
            |_, _| log.borrow_mut().push((1, 0)),
        );
        assert_eq!(r, 0);
        assert!(log.borrow().is_empty());
    }

    // 20 ------------------------------------------------------------------
    #[test]
    fn sub_432e40_copies_blocks_and_repoints_field28() {
        let mut base = [Block52 { source: 0x1111 }, Block52 { source: 0x2222 }];
        let mut destination = [[0u8; 72]; 2];
        let log = RefCell::new(Vec::new());
        let r = sub_432e40(&mut base, &mut destination, |i, source| {
            log.borrow_mut().push((i, source));
            let mut bytes = [0u8; 72];
            bytes[0] = i as u8;
            bytes[71] = source as u8;
            bytes
        });
        assert_eq!(r, 2);
        assert_eq!(*log.borrow(), vec![(0, 0x1111), (1, 0x2222)]);
        assert_eq!(base[0].source, 0x5CF3B0);
        assert_eq!(base[1].source, 0x5CF3B0 + 548);
        assert_eq!(destination[0][0], 0);
        assert_eq!(destination[0][71], 0x11);
        assert_eq!(destination[1][0], 1);
        assert_eq!(destination[1][71], 0x22);
        assert_eq!(sub_432e40(&mut [], &mut [], |_, _| panic!("empty")), 0);
    }

    // 21 ------------------------------------------------------------------
    #[test]
    fn sub_431950_unlinks_head_and_repairs_predecessor() {
        let mut next = [Some(1usize), Some(2), None, Some(3)];
        let mut prev = [None, Some(0), Some(1), Some(0)];
        let freed = RefCell::new(Vec::new());
        let r = sub_431950(
            || false,
            || 0,
            &mut next,
            &mut prev,
            |node| freed.borrow_mut().push(node),
        );
        assert_eq!(r, 1);
        assert_eq!(next[0], Some(2));
        assert_eq!(prev[2], Some(0));
        assert_eq!(*freed.borrow(), vec![1]);

        let mut next = [Some(1usize), Some(2), None];
        let mut prev = [None, Some(0), Some(1)];
        let freed = RefCell::new(Vec::new());
        let r = sub_431950(
            || true,
            || 0,
            &mut next,
            &mut prev,
            |node| freed.borrow_mut().push(node),
        );
        assert_eq!(r, 0);
        assert_eq!(next[0], Some(1));
        assert!(freed.borrow().is_empty());

        let mut next = [None, Some(2)];
        let mut prev = [None, None];
        let freed = RefCell::new(Vec::new());
        let r = sub_431950(
            || false,
            || 0,
            &mut next,
            &mut prev,
            |node| freed.borrow_mut().push(node),
        );
        assert_eq!(r, 0);
        assert!(freed.borrow().is_empty());

        // Removing the only node leaves the bucket empty.
        let mut next = [Some(1usize), None];
        let mut prev = [None, Some(0)];
        let freed = RefCell::new(Vec::new());
        let r = sub_431950(
            || false,
            || 0,
            &mut next,
            &mut prev,
            |node| freed.borrow_mut().push(node),
        );
        assert_eq!(r, 1);
        assert_eq!(next[0], None);
        assert_eq!(*freed.borrow(), vec![1]);
    }

    // 22 ------------------------------------------------------------------
    #[test]
    fn sub_431bd0_allocates_copies_and_links_new_head() {
        let mut head = None::<u32>;
        let alloc_log = RefCell::new(Vec::new());
        let link_log = RefCell::new(Vec::new());
        let r = sub_431bd0(
            0x77,
            b"abcd",
            &mut head,
            |size| {
                alloc_log.borrow_mut().push(size);
                Some(0x2000)
            },
            |a2, len, old_head, block| {
                link_log.borrow_mut().push((a2, len, old_head, block));
                Some(0x3000)
            },
        );
        assert_eq!(r, 1);
        assert_eq!(head, Some(0x3000));
        assert_eq!(*alloc_log.borrow(), vec![4]);
        assert_eq!(*link_log.borrow(), vec![(0x77, 4, None, 0x2000)]);

        // Allocation failure keeps the old head and never links.
        let mut head = Some(0x99);
        let link_called = Cell::new(0);
        let r = sub_431bd0(
            0,
            b"abcd",
            &mut head,
            |_| None,
            |_, _, _, _| {
                link_called.set(1);
                Some(1)
            },
        );
        assert_eq!(r, 0);
        assert_eq!(head, Some(0x99));
        assert_eq!(link_called.get(), 0);

        // Link failure also keeps the old head.
        let mut head = Some(0x99);
        let r = sub_431bd0(0, b"abcd", &mut head, |_| Some(0x2000), |_, _, _, _| None);
        assert_eq!(r, 0);
        assert_eq!(head, Some(0x99));
    }

    // 23 ------------------------------------------------------------------
    #[test]
    fn sub_4667e0_installs_request_and_clears_three_bits() {
        let log = RefCell::new(Vec::new());
        let mut flags = [0xFFu8, 0x80, 0x01];
        let r = sub_4667e0(
            0x33,
            &mut flags,
            |a| {
                log.borrow_mut().push((0, a));
                a + 1
            },
            || log.borrow_mut().push((1, 0)),
        );
        assert_eq!(r, 0);
        assert_eq!(flags, [0xFE, 0x80, 0x00]);
        assert_eq!(*log.borrow(), vec![(0, 0x33), (1, 0)]);
    }

    // 24 ------------------------------------------------------------------
    #[test]
    fn sub_4758c0_serializes_stack_word_then_writes_four() {
        let seen = Cell::new(0);
        let log = RefCell::new(Vec::new());
        let r = sub_4758c0(
            0xABC,
            0x1234_5678,
            |p| {
                seen.set(*p);
                log.borrow_mut().push("serialize");
            },
            |a, count| {
                assert_eq!(a, 0xABC);
                assert_eq!(count, 4);
                log.borrow_mut().push("write");
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(seen.get(), 0x1234_5678);
        assert_eq!(*log.borrow(), vec!["serialize", "write"]);
    }

    // 25 ------------------------------------------------------------------
    #[test]
    fn sub_4653e0_gates_enabled_and_always_sets_two_constants() {
        let log = RefCell::new(Vec::new());
        let r = sub_4653e0(
            0x99,
            false,
            |a| log.borrow_mut().push((0, a)),
            |a, b| {
                log.borrow_mut().push((a + 1, b));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(*log.borrow(), vec![(1, -10_830_081), (1, -13_305_387)]);

        let enabled = Cell::new(0);
        let log = RefCell::new(Vec::new());
        let r = sub_4653e0(
            0x99,
            true,
            |a| enabled.set(a),
            |a, b| {
                log.borrow_mut().push((a, b));
                0x55
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(enabled.get(), 0x99);
        assert_eq!(*log.borrow(), vec![(0, -10_830_081), (0, -13_305_387)]);
    }

    // 26 ------------------------------------------------------------------
    #[test]
    fn sub_461260_registers_five_callbacks_per_iteration() {
        let log = RefCell::new(Vec::new());
        let r = sub_461260(2, |kind, handler| {
            log.borrow_mut().push((kind, handler));
        });
        assert_eq!(r, 2);
        let log = log.borrow();
        assert_eq!(log.len(), 10);
        let one = [
            (6, 0x004F_4130),
            (21, 0x0040_77A0),
            (30, 0x0046_2270),
            (30, 0x004F_7000),
            (30, 0x004F_6850),
        ];
        assert_eq!(&log[..5], &one);
        assert_eq!(&log[5..], &one);
        assert_eq!(sub_461260(0, |_, _| panic!("no registration")), 0);
    }

    // 27 ------------------------------------------------------------------
    #[test]
    fn sub_45fd10_paints_pattern_and_returns_iteration_count() {
        let paints = RefCell::new(Vec::new());
        let colors = RefCell::new(Vec::new());
        let r = sub_45fd10(
            17,
            0,
            false,
            |a, b| paints.borrow_mut().push((a, b)),
            |a, b| {
                colors.borrow_mut().push((a, b));
                0
            },
        );
        assert_eq!(r, 7);
        assert_eq!(
            *colors.borrow(),
            vec![(0, -16_757_826), (0, -16_777_210), (0, -16_777_210),]
        );
        let a = -16_641_238;
        let b = -16_773_338;
        assert_eq!(
            *paints.borrow(),
            vec![(a, a), (b, b), (b, b), (a, a), (a, a), (b, b), (b, b)]
        );

        // Gate set: no paint calls, result is the third set_color return.
        let returned = RefCell::new(Vec::new());
        let r = sub_45fd10(
            1,
            0,
            true,
            |_, _| panic!("no paint when gate is set"),
            |a, b| {
                returned.borrow_mut().push((a, b));
                if returned.borrow().len() == 3 {
                    0x99
                } else {
                    0x11
                }
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(returned.borrow().len(), 3);

        // a1 - 10 <= 0: loop runs zero times and result is 0.
        let paints = RefCell::new(Vec::new());
        let r = sub_45fd10(
            5,
            0,
            false,
            |a, b| paints.borrow_mut().push((a, b)),
            |_, _| 0,
        );
        assert_eq!(r, 0);
        assert!(paints.borrow().is_empty());
    }

    // 28 ------------------------------------------------------------------
    #[test]
    fn sub_418020_resets_state_and_dispatches_mode() {
        let mut state = State418020::new();
        let mut zeroed = 0xFFu8;
        let log = RefCell::new(Vec::new());
        let r = sub_418020(
            0x1234,
            &mut state,
            &mut zeroed,
            false,
            || 0x55,
            |a| log.borrow_mut().push(("enter", a)),
            |m| {
                log.borrow_mut().push(("dispatch", m));
                0x77
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(zeroed, 0);
        assert_eq!(state.field1296, 0);
        assert_eq!(state.field1300, 0);
        assert_eq!(state.field1516, 0);
        assert_eq!(state.flags1448, 0xDF7F);
        assert!(log.borrow().is_empty());

        // Gate open but field1912 == 0: returns a1, no enter/dispatch.
        let mut state = State418020::new();
        state.field1912 = 0;
        let log = RefCell::new(Vec::new());
        let r = sub_418020(
            0x1234,
            &mut state,
            &mut zeroed,
            true,
            || 0x55,
            |a| log.borrow_mut().push(("enter", a)),
            |_| panic!("no dispatch"),
        );
        assert_eq!(r, 0x1234);
        assert!(log.borrow().is_empty());

        // Mode 5 routes to key 5 and returns the handler result.
        let mut state = State418020::new();
        state.mode2048 = 5;
        let log = RefCell::new(Vec::new());
        let r = sub_418020(
            0x1234,
            &mut state,
            &mut zeroed,
            true,
            || 0x55,
            |a| log.borrow_mut().push(("enter", a)),
            |m| {
                log.borrow_mut().push(("dispatch", m));
                0x88
            },
        );
        assert_eq!(r, 0x88);
        assert_eq!(*log.borrow(), vec![("enter", 0x1234), ("dispatch", 5)]);

        // Modes 2..6 map to themselves; any other value maps to 0 (default).
        for (mode, expected_key) in [(2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 0), (1, 0)] {
            let mut state = State418020::new();
            state.mode2048 = mode;
            let seen = Cell::new(-1);
            let r = sub_418020(
                0x1234,
                &mut state,
                &mut zeroed,
                true,
                || 0,
                |_| {},
                |m| {
                    seen.set(m);
                    0x66
                },
            );
            assert_eq!(r, 0x66);
            assert_eq!(seen.get(), expected_key, "mode {mode}");
        }
    }

    // 29 ------------------------------------------------------------------
    #[test]
    fn sub_44f750_copies_nonzero_source_then_sets_flag_and_calls_probe() {
        let mut out = [0xAAu8; 132];
        let probe = RefCell::new(Vec::new());
        let mut flag = 0;
        let r = sub_44f750(
            Some("main"),
            &mut out,
            |a, b| {
                probe.borrow_mut().push((a, b));
                0x77
            },
            &mut flag,
        );
        assert_eq!(r, 0x77);
        assert_eq!(&out[..5], b"main\0");
        assert_eq!(out[5], 0xAA);
        assert_eq!(flag, 1);
        assert_eq!(*probe.borrow(), vec![(13, 3)]);

        let mut out = [0xAAu8; 132];
        let mut flag = 0;
        let r = sub_44f750(
            None,
            &mut out,
            |_, _| panic!("probe must not run"),
            &mut flag,
        );
        assert_eq!(r, 0);
        assert_eq!(out[0], 0xAA);
        assert_eq!(flag, 0);
    }

    // 30 ------------------------------------------------------------------
    #[test]
    fn sub_4290b0_selects_scale_and_marks_target_byte() {
        let mut target = [0i32, 0, 0, 0];
        let r = sub_4290b0(
            0,
            &mut target,
            1,
            1,
            |_| panic!("object is null"),
            || panic!("no fallback"),
            |_, _| panic!("no apply"),
        );
        assert_eq!(r, 0);

        // probe_gate == 0 returns the object pointer without probing.
        let mut target = [0x100, 0, 0x200, 3];
        let r = sub_4290b0(
            0,
            &mut target,
            0,
            1,
            |_| panic!("gate is closed"),
            || panic!("no fallback"),
            |_, _| panic!("no apply"),
        );
        assert_eq!(r, 0x100);
        assert_eq!(target[3], 3);

        // dword_7C4BEC == 1 and a1 != 0 -> 49152.
        let apply_log = RefCell::new(Vec::new());
        let r = sub_4290b0(
            1,
            &mut target,
            1,
            1,
            |o| {
                assert_eq!(o, 0x100);
                0
            },
            || panic!("no fallback"),
            |a, b| apply_log.borrow_mut().push((a, b)),
        );
        assert_eq!(r, 3);
        assert_eq!(*apply_log.borrow(), vec![(0x200, 49_152)]);
        assert_eq!(target[3], 3);

        // dword_7C4BEC == 1 and a1 == 0 -> 0x3FFF.
        let apply_log = RefCell::new(Vec::new());
        let r = sub_4290b0(
            0,
            &mut target,
            1,
            1,
            |_| 0,
            || panic!("no fallback"),
            |a, b| apply_log.borrow_mut().push((a, b)),
        );
        assert_eq!(r, 3);
        assert_eq!(*apply_log.borrow(), vec![(0x200, 0x3FFF)]);

        // dword_7C4BEC != 1 -> sub_429350 fallback result.
        let apply_log = RefCell::new(Vec::new());
        let r = sub_4290b0(
            0,
            &mut target,
            1,
            0,
            |_| 0,
            || 777,
            |a, b| apply_log.borrow_mut().push((a, b)),
        );
        assert_eq!(r, 3);
        assert_eq!(*apply_log.borrow(), vec![(0x200, 777)]);

        // Negative probe returns immediately without applying.
        let apply_log = RefCell::new(Vec::new());
        let r = sub_4290b0(
            0,
            &mut target,
            1,
            1,
            |_| -5,
            || panic!("no fallback"),
            |a, b| apply_log.borrow_mut().push((a, b)),
        );
        assert_eq!(r, -5);
        assert!(apply_log.borrow().is_empty());
    }

    // 31 ------------------------------------------------------------------
    #[test]
    fn sub_467ee0_branches_sends_tail_and_shifted_field() {
        let input = Input467ee0 {
            field38: 0x0005_0000,
            word_108: 1,
            word_110: 1,
            word_112: 1,
        };
        let sends = RefCell::new(Vec::new());
        let commits = Cell::new(0);
        let tail = RefCell::new(None);
        let r = sub_467ee0(
            &input,
            1,
            false,
            |a, b| sends.borrow_mut().push((a, b)),
            |arg| {
                assert_eq!(arg, -1);
                1
            },
            || 0x55,
            || commits.set(commits.get() + 1),
            |a, b| {
                tail.replace(Some((a, b)));
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(*sends.borrow(), vec![(-1, 5), (0x55, 1)]);
        assert_eq!(commits.get(), 1);
        assert_eq!(*tail.borrow(), Some((3, -1)));

        // a2 == 0 uses word_108 for the first send, skips the 112 block, and
        // ends with the other tail constant.
        let sends = RefCell::new(Vec::new());
        let r = sub_467ee0(
            &input,
            0,
            false,
            |a, b| sends.borrow_mut().push((a, b)),
            |_| panic!("no allowance check"),
            || panic!("no current"),
            || panic!("no commit"),
            |a, b| {
                assert_eq!((a, b), (3, -13_305_387));
                0x44
            },
        );
        assert_eq!(r, 0x44);
        assert_eq!(*sends.borrow(), vec![(-1, 5)]);

        // word_108 == 0 and a2 == 0 -> no send at all.
        let mut input_zero = input;
        input_zero.word_108 = 0;
        let sends = RefCell::new(Vec::new());
        let r = sub_467ee0(
            &input_zero,
            0,
            false,
            |a, b| sends.borrow_mut().push((a, b)),
            |_| panic!("no allowance check"),
            || panic!("no current"),
            || panic!("no commit"),
            |_, _| 0x44,
        );
        assert_eq!(r, 0x44);
        assert!(sends.borrow().is_empty());

        // The 112 block is also gated by (dword_8287C0 & 1) == 0 and by the
        // allowance callback; when blocked only the 110 send and tail happen.
        let sends = RefCell::new(Vec::new());
        let r = sub_467ee0(
            &input,
            1,
            true,
            |a, b| sends.borrow_mut().push((a, b)),
            |_| 1,
            || panic!("gate bit blocks current lookup"),
            || panic!("no commit"),
            |_, _| 0x44,
        );
        assert_eq!(r, 0x44);
        assert_eq!(*sends.borrow(), vec![(-1, 5)]);

        let sends = RefCell::new(Vec::new());
        let r = sub_467ee0(
            &input,
            1,
            false,
            |a, b| sends.borrow_mut().push((a, b)),
            |_| 0,
            || panic!("no current when disallowed"),
            || panic!("no commit"),
            |_, _| 0x44,
        );
        assert_eq!(r, 0x44);
        assert_eq!(*sends.borrow(), vec![(-1, 5)]);

        // Negative field38 arithmetic shift: -65536 >> 16 = -1, then v5 - 4 = -5.
        let neg = Input467ee0 {
            field38: -0x1_0000,
            word_108: 0,
            word_110: 0,
            word_112: 1,
        };
        let sends = RefCell::new(Vec::new());
        let r = sub_467ee0(
            &neg,
            1,
            false,
            |a, b| sends.borrow_mut().push((a, b)),
            |_| 1,
            || 0x66,
            || {},
            |_, _| 0x44,
        );
        assert_eq!(r, 0x44);
        assert_eq!(*sends.borrow(), vec![(0x66, -5)]);
    }

    // 32 ------------------------------------------------------------------
    #[test]
    fn sub_476cb0_appends_label_only_for_known_kinds() {
        let mut out = String::new();
        let log = RefCell::new(Vec::new());
        let r = sub_476cb0(&mut out, 3, 0x42, "car", |kind, field| {
            log.borrow_mut().push((kind, field));
            Some("F30".to_string())
        });
        assert_eq!(out, "car - F30");
        assert_eq!(r, out.len() as i32);
        assert_eq!(*log.borrow(), vec![(3, 0x42)]);

        out.clear();
        let r = sub_476cb0(&mut out, 2, 0, "car", |_, _| panic!("kind 2 is default"));
        assert_eq!(out, "car");
        assert_eq!(r, 2);

        for kind in [0, 1, 4] {
            out.clear();
            let r = sub_476cb0(&mut out, kind, 9, "base", |k, field| {
                assert_eq!((k, field), (kind, 9));
                Some(format!("L{k}"))
            });
            assert_eq!(out, format!("base - L{kind}"));
            assert_eq!(r, out.len() as i32);
        }

        out.clear();
        let r = sub_476cb0(&mut out, 1, 0, "base", |_, _| None);
        assert_eq!(out, "base");
        assert_eq!(r, 4);
    }

    // 33 ------------------------------------------------------------------
    #[test]
    fn sub_4530b0_scans_inner_slots_for_minus_one() {
        let r = sub_4530b0(
            -1,
            4,
            &[0; 8],
            || panic!("no open"),
            |_| panic!("no subtable"),
            |_| panic!("no slot"),
        );
        assert_eq!(r, -1);

        let codes = [0xA, 0xB, 0xC, 0xD];
        let seen_code = Cell::new(0);
        let r = sub_4530b0(
            2,
            4,
            &codes,
            || true,
            |code| {
                seen_code.set(code);
                Some(3)
            },
            |i| [-3, -1, -9][i],
        );
        assert_eq!(r, 1);
        assert_eq!(seen_code.get(), 0xC);

        let r = sub_4530b0(
            2,
            4,
            &codes,
            || false,
            |_| panic!("table open failed"),
            |_| panic!("no slot"),
        );
        assert_eq!(r, -1);

        let sub_called = Cell::new(0);
        let r = sub_4530b0(
            4,
            4,
            &codes,
            || true,
            |_| {
                sub_called.set(1);
                Some(1)
            },
            |_| panic!("no slot"),
        );
        assert_eq!(r, -1);
        assert_eq!(sub_called.get(), 0);

        let r = sub_4530b0(1, 4, &codes, || true, |_| None, |_| panic!("no slot"));
        assert_eq!(r, -1);

        let r = sub_4530b0(1, 4, &codes, || true, |_| Some(3), |_| 5);
        assert_eq!(r, -1);

        let r = sub_4530b0(1, 4, &codes, || true, |_| Some(0), |_| panic!("no slot"));
        assert_eq!(r, -1);

        let r = sub_4530b0(1, 4, &codes, || true, |_| Some(2), |_| -7);
        assert_eq!(r, -1);
    }

    // 34 ------------------------------------------------------------------
    #[test]
    fn sub_452980_classifies_entry_with_class_lookup() {
        let r = sub_452980(
            0,
            || false,
            |_| panic!("no entry"),
            || panic!("no subtable"),
            |_| panic!("no class"),
        );
        assert_eq!(r, -1);

        let r = sub_452980(
            0,
            || true,
            |_| -1,
            || panic!("no subtable"),
            |_| panic!("no class"),
        );
        assert_eq!(r, -1);

        let sub_called = Cell::new(0);
        let r = sub_452980(
            2,
            || true,
            |a3| {
                assert_eq!(a3, 2);
                0
            },
            || {
                sub_called.set(1);
                true
            },
            |_| (0, true),
        );
        assert_eq!(r, 0);
        assert_eq!(sub_called.get(), 1);

        assert_eq!(sub_452980(2, || true, |_| 5, || true, |_| (0, true)), 3);
        assert_eq!(sub_452980(2, || true, |_| 1, || true, |_| (0, true)), 3);
        assert_eq!(sub_452980(2, || true, |_| 2, || true, |_| (0, false)), 2);
        assert_eq!(sub_452980(2, || true, |_| 3, || true, |_| (0, false)), 3);
        assert_eq!(sub_452980(2, || true, |_| 0, || true, |_| (0, false)), 0);
    }

    // 35 ------------------------------------------------------------------
    #[test]
    fn sub_442ef0_copies_28_bytes_only_for_special_menu_and_resolution() {
        let source = [0x55u8; 28];
        let mut targets = [[0xAAu8; 28]; 2];
        // Closed gate: nothing else runs and result stays 0.
        let r = sub_442ef0(
            0x99,
            || 0,
            |_| panic!("no resolve"),
            0x7C4B40,
            true,
            false,
            || panic!("no allocation"),
            &mut targets,
            &source,
        );
        assert_eq!(r, 0);
        assert_eq!(targets[0][0], 0xAA);

        // Gate open, resolve returns 0: returns 0, no allocation for non-special.
        let r = sub_442ef0(
            0x99,
            || 1,
            |a1| {
                assert_eq!(a1, 0x99);
                0
            },
            0x7C4B40,
            false,
            false,
            || panic!("no allocation"),
            &mut targets,
            &source,
        );
        assert_eq!(r, 0);

        // Gate open, resolve != 0, special menu A: allocate + copy + return 28.
        let r = sub_442ef0(
            0x99,
            || 1,
            |_| 0x77,
            0x7C4B40,
            true,
            false,
            || Some(1),
            &mut targets,
            &source,
        );
        assert_eq!(r, 28);
        assert_eq!(targets[1], source);

        // Special menu B also reaches the allocation; None returns 0.
        let mut targets = [[0xAAu8; 28]; 1];
        let r = sub_442ef0(
            0,
            || 1,
            |_| 0x77,
            0x7C4B44,
            false,
            true,
            || None,
            &mut targets,
            &source,
        );
        assert_eq!(r, 0);
        assert_eq!(targets[0][0], 0xAA);

        // Resolved but non-special menu: returns the menu dword.
        let r = sub_442ef0(
            0,
            || 1,
            |_| 0x77,
            0x7C4B50,
            false,
            false,
            || panic!("no allocation"),
            &mut targets,
            &source,
        );
        assert_eq!(r, 0x7C4B50);
    }

    // 36 ------------------------------------------------------------------
    #[test]
    fn sub_439b00_steps_two_nodes_with_wrap_and_alt_lookup() {
        let seen = RefCell::new(Vec::new());
        let r = sub_439b00(
            10,
            100,
            0,
            1.0,
            |node| {
                seen.borrow_mut().push(node);
                true
            },
            0,
            |_, _| panic!("no alt"),
        );
        assert!(r);
        assert_eq!(*seen.borrow(), vec![12]);

        // dword_7C4CF0 == 0 and dot < 0 -> backward step.
        let seen = RefCell::new(Vec::new());
        let r = sub_439b00(
            10,
            100,
            0,
            -1.0,
            |node| {
                seen.borrow_mut().push(node);
                true
            },
            0,
            |_, _| panic!("no alt"),
        );
        assert!(r);
        assert_eq!(*seen.borrow(), vec![8]);

        // Backward wrap below zero adds lap length.
        let seen = RefCell::new(Vec::new());
        let r = sub_439b00(
            1,
            100,
            1,
            1.0,
            |node| {
                seen.borrow_mut().push(node);
                true
            },
            0,
            |_, _| panic!("no alt"),
        );
        assert!(r);
        assert_eq!(*seen.borrow(), vec![99]);

        // Forward wrap at the top subtracts lap length.
        let seen = RefCell::new(Vec::new());
        let r = sub_439b00(
            99,
            100,
            1,
            -1.0,
            |node| {
                seen.borrow_mut().push(node);
                true
            },
            0,
            |_, _| panic!("no alt"),
        );
        assert!(r);
        assert_eq!(*seen.borrow(), vec![1]);

        // Near lookup false and v12 == 0 -> false, no alt call.
        let r = sub_439b00(
            10,
            100,
            0,
            1.0,
            |_| false,
            0,
            |_, _| panic!("no alt for zero count"),
        );
        assert!(!r);

        // Near lookup false and v12 != 0 -> alt lookup receives (node, count).
        let alt = RefCell::new(Vec::new());
        let r = sub_439b00(
            10,
            100,
            0,
            1.0,
            |_| false,
            7,
            |node, count| {
                alt.borrow_mut().push((node, count));
                true
            },
        );
        assert!(r);
        assert_eq!(*alt.borrow(), vec![(12, 7)]);
    }

    // 37 ------------------------------------------------------------------
    #[test]
    fn sub_443b40_confirm_branch_and_special_menu_followups() {
        let confirms = RefCell::new(Vec::new());
        let hooks = RefCell::new(Vec::new());
        let r = sub_443b40(
            0x11,
            0x22,
            13,
            0x7C4B40,
            |a, b| {
                confirms.borrow_mut().push((a, b));
                true
            },
            |m| hooks.borrow_mut().push(("confirm", m)),
            true,
            || {
                hooks.borrow_mut().push(("check", 0));
                1
            },
            || hooks.borrow_mut().push(("open", 0)),
            |a, b| {
                assert_eq!((a, b), (0x22, 0x11));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(*confirms.borrow(), vec![(0x11, 0x22)]);
        assert_eq!(
            *hooks.borrow(),
            vec![("confirm", 0x7C4B40), ("check", 0), ("open", 0)]
        );

        // a3 != 13: only fallback runs (with swapped argument order).
        let r = sub_443b40(
            0x11,
            0x22,
            12,
            0x7C4B40,
            |_, _| panic!("no confirm"),
            |_| panic!("no confirm hook"),
            true,
            || panic!("no menu check"),
            || panic!("no open"),
            |a, b| {
                assert_eq!((a, b), (0x22, 0x11));
                0x33
            },
        );
        assert_eq!(r, 0x33);

        // confirm false, non-special menu: check_menu not called, open not called.
        let check_called = Cell::new(0);
        let r = sub_443b40(
            0,
            0,
            13,
            0,
            |_, _| false,
            |_| panic!("no confirm hook"),
            false,
            || {
                check_called.set(1);
                1
            },
            || panic!("no open"),
            |_, _| 0,
        );
        assert_eq!(r, 0);
        assert_eq!(check_called.get(), 0);

        // special menu with check_menu zero: no open call.
        let r = sub_443b40(
            0,
            0,
            13,
            0,
            |_, _| false,
            |_| panic!("no confirm hook"),
            true,
            || 0,
            || panic!("no open for zero check"),
            |_, _| 5,
        );
        assert_eq!(r, 5);
    }

    // 38 ------------------------------------------------------------------
    #[test]
    fn sub_443c10_rewrites_second_argument_for_tail() {
        let confirms = RefCell::new(Vec::new());
        let hooks = RefCell::new(Vec::new());
        let r = sub_443c10(
            0x11,
            0x22,
            13,
            0x7C4B40,
            true,
            false,
            |a, b| {
                confirms.borrow_mut().push((a, b));
                true
            },
            |m| hooks.borrow_mut().push(("confirm", m)),
            || {
                hooks.borrow_mut().push(("check", 0));
                1
            },
            || hooks.borrow_mut().push(("close", 0)),
            |a, b| {
                assert_eq!((a, b), (0x7C4B40, 0x11));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(*confirms.borrow(), vec![(0x11, 0x22)]);
        assert_eq!(
            *hooks.borrow(),
            vec![("confirm", 0x7C4B40), ("check", 0), ("close", 0)]
        );

        // a3 != 13: the original a2 is forwarded untouched and no menu check runs.
        let r = sub_443c10(
            0x11,
            0x22,
            12,
            0x7C4B40,
            true,
            false,
            |_, _| panic!("no confirm"),
            |_| panic!("no confirm hook"),
            || panic!("no check"),
            || panic!("no close"),
            |a, b| {
                assert_eq!((a, b), (0x22, 0x11));
                0x44
            },
        );
        assert_eq!(r, 0x44);

        // Special B with check 0: check called, no close, still rewritten a2.
        let checked = Cell::new(0);
        let r = sub_443c10(
            0x11,
            0x22,
            13,
            0x7C4B94,
            false,
            true,
            |_, _| false,
            |_| panic!("no confirm hook"),
            || {
                checked.set(checked.get() + 1);
                0
            },
            || panic!("no close for zero check"),
            |a, b| {
                assert_eq!((a, b), (0x7C4B94, 0x11));
                9
            },
        );
        assert_eq!(r, 9);
        assert_eq!(checked.get(), 1);

        // Neither menu: check callback is not consulted.
        let r = sub_443c10(
            0,
            0,
            13,
            0x7C4B50,
            false,
            false,
            |_, _| false,
            |_| panic!("no confirm hook"),
            || panic!("no check for other menu"),
            || panic!("no close"),
            |a, b| {
                assert_eq!((a, b), (0x7C4B50, 0));
                0
            },
        );
        assert_eq!(r, 0);
    }

    // 39 ------------------------------------------------------------------
    #[test]
    fn sub_460ca0_merges_node_fields_and_reports_count() {
        let log = RefCell::new(Vec::new());
        let mut nodes = [
            Node460ca0 {
                field60: 1,
                field62: 0xAA,
            },
            Node460ca0 {
                field60: 2,
                field62: 0xBB,
            },
        ];
        let r = sub_460ca0(
            &mut nodes,
            0x55,
            |i| log.borrow_mut().push((0, i as i32)),
            |i| {
                log.borrow_mut().push((1, i as i32));
                0x100 + i as i32
            },
            |flip, v| log.borrow_mut().push((2, flip * 1000 + v)),
            |i| log.borrow_mut().push((3, i as i32)),
        );
        assert_eq!(r, 2);
        assert_eq!(nodes[0].field60, 0xAA);
        assert_eq!(nodes[1].field60, 0xBB);
        assert_eq!(
            *log.borrow(),
            vec![
                (0, 0),
                (1, 0),
                (2, 0x55 * 1000 + 0x100),
                (3, 0),
                (0, 1),
                (1, 1),
                (2, 0x55 * 1000 + 0x101),
                (3, 1),
            ]
        );
        assert_eq!(
            sub_460ca0(
                &mut [],
                0,
                |_| panic!("empty"),
                |_| panic!("empty"),
                |_, _| panic!("empty"),
                |_| panic!("empty")
            ),
            0
        );
    }

    // 40 ------------------------------------------------------------------
    #[test]
    fn sub_435180_scans_slots_and_selects_finish_code() {
        let mut probe = [0i32, 0];
        let mut words = [0xFFFFu16; 300];
        words[0] = 5;
        words[1] = 0xFFFF;
        words[2] = 0xFFFF; // -1 sentinel: skipped by v4 != -1
        words[3] = 9;
        let present = RefCell::new(Vec::new());
        let start_calls = Cell::new(0);
        let r = sub_435180(
            &mut probe,
            || start_calls.set(start_calls.get() + 1),
            &words,
            |id| {
                present.borrow_mut().push(id);
                id == 5
            },
            || 0,
            |code| {
                assert_eq!(code, 18);
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(start_calls.get(), 1);
        assert_eq!(*present.borrow(), vec![5, 9]);

        // Dirty OR result != 0 returns 300 and skips finish.
        let mut probe = [0i32, 1];
        let r = sub_435180(
            &mut probe,
            || {},
            &words,
            |id| id == 5,
            || 3,
            |_| panic!("no finish when dirty"),
        );
        assert_eq!(r, 300);

        // probe[1] != 0 selects finish code 32.
        let mut probe = [0i32, 1];
        let r = sub_435180(
            &mut probe,
            || {},
            &[0xFFFFu16; 300],
            |_| false,
            || panic!("no dirty queries"),
            |code| {
                assert_eq!(code, 32);
                0x88
            },
        );
        assert_eq!(r, 0x88);

        // Open probe returns immediately and does not call start/finish.
        let mut probe = [7i32, 0];
        let r = sub_435180(
            &mut probe,
            || panic!("no start"),
            &[],
            |_| panic!("no present"),
            || panic!("no dirty"),
            |_| panic!("no finish"),
        );
        assert_eq!(r, 7);
    }

    // 41 ------------------------------------------------------------------
    #[test]
    fn sub_472400_merges_four_generated_pairs_into_head() {
        let log = RefCell::new(Vec::new());
        let mut head_out = 0;
        let r = sub_472400(
            0x100,
            || {
                log.borrow_mut().push((0, 0));
                0x11
            },
            || {
                log.borrow_mut().push((1, 0));
                [1, 0]
            },
            || {
                log.borrow_mut().push((2, 0));
                [2, 0]
            },
            |merged, other| {
                log.borrow_mut().push((3, merged[0]));
                merged[0] += other[0];
                merged[1] += other[1];
            },
            || {
                log.borrow_mut().push((4, 0));
                [4, 0]
            },
            |list| {
                log.borrow_mut().push((5, list));
                [8, 0]
            },
            &mut head_out,
        );
        assert_eq!(r, 15);
        assert_eq!(head_out, 15);
        assert_eq!(
            *log.borrow(),
            vec![
                (0, 0),
                (1, 0),
                (2, 0),
                (3, 1),
                (4, 0),
                (3, 3),
                (5, 0x100),
                (3, 7),
            ]
        );

        // Empty list: only the clear call (sub_473490) runs.
        let log = RefCell::new(Vec::new());
        let mut head_out = 0xDEAD;
        let r = sub_472400(
            0,
            || {
                log.borrow_mut().push((0, 0));
                0x11
            },
            || panic!("no a"),
            || panic!("no b"),
            |_, _| panic!("no merge"),
            || panic!("no c"),
            |_| panic!("no from list"),
            &mut head_out,
        );
        assert_eq!(r, 0x11);
        assert_eq!(head_out, 0xDEAD);
        assert_eq!(*log.borrow(), vec![(0, 0)]);
    }

    // 42 ------------------------------------------------------------------
    #[test]
    fn sub_478de0_packs_key_and_honours_blocked_and_pending_values() {
        let table = vec![0u8; 512];
        let mut pending = 0;
        let log = RefCell::new(Vec::new());
        let r = sub_478de0(
            40,
            20,
            &table,
            |a1| {
                assert_eq!(a1, 40);
                7
            },
            &mut pending,
            |a, b, c| log.borrow_mut().push((a, b, c)),
            || log.borrow_mut().push((99, 0, 0)),
        );
        assert_eq!(r, 0x0700_1404);
        assert_eq!(pending, 0);
        assert_eq!(*log.borrow(), vec![(37, 127, 20), (99, 0, 0)]);

        // Blocked keys never call map and return 0.
        for key in [-1, 2, 11, 59, 68, 74, 78] {
            let mut pending = 0;
            let r = sub_478de0(
                40,
                key,
                &table,
                |_| panic!("blocked key must not map"),
                &mut pending,
                |_, _, _| panic!("no accept"),
                || panic!("no finish"),
            );
            assert_eq!(r, 0, "blocked key {key}");
        }

        // IsTable byte with bit 0x20 blocks the pack.
        let mut table_blocked = vec![0u8; 512];
        table_blocked[41] = 0x20;
        let r = sub_478de0(
            40,
            20,
            &table_blocked,
            |_| panic!("blocked table must not map"),
            &mut pending,
            |_, _, _| panic!("no accept"),
            || panic!("no finish"),
        );
        assert_eq!(r, 0);

        // a1 < 32 also blocks.
        let r = sub_478de0(
            31,
            20,
            &table,
            |_| panic!("small a1 must not map"),
            &mut pending,
            |_, _, _| panic!("no accept"),
            || panic!("no finish"),
        );
        assert_eq!(r, 0);

        // Low-byte index wraps modulo 256: a1 = 0x1FE -> index 0xFF.
        let mut table_edge = vec![0u8; 512];
        table_edge[0xFF] = 0;
        let mut pending = 0;
        let r = sub_478de0(
            0x1FE,
            20,
            &table_edge,
            |a1| {
                assert_eq!(a1, 0x1FE);
                3
            },
            &mut pending,
            |a, b, c| assert_eq!((a, b, c), (37, 127, 20)),
            || {},
        );
        assert_eq!(r, 0x0300_1404);

        // Pending low byte nonzero overrides the packed value and clears it.
        let mut pending = 0x1234_5604;
        let accepted = Cell::new(0);
        let r = sub_478de0(
            40,
            20,
            &table,
            |_| 7,
            &mut pending,
            |a, b, c| {
                assert_eq!((a, b, c), (37, 127, 20));
                accepted.set(accepted.get() + 1);
            },
            || {},
        );
        assert_eq!(r, 0x1234_5604);
        assert_eq!(pending, 0);
        assert_eq!(accepted.get(), 1);

        // Pending low byte zero is ignored: with a blocked key the packed
        // value stays zero, the pending dword is not cleared and nothing fires.
        let mut pending = 0x1234_5600;
        let r = sub_478de0(
            40,
            74,
            &table,
            |_| panic!("blocked key must not map"),
            &mut pending,
            |_, _, _| panic!("low byte zero must not accept"),
            || panic!("low byte zero must not finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(pending, 0x1234_5600);
    }

    // 43 ------------------------------------------------------------------
    #[test]
    fn sub_44ada0_expires_timer_slot_and_clears_both_flags() {
        assert_eq!(0.180_000_01f32.to_bits(), 0x3e3851ec);
        let mut timers = Timers44ada0 {
            active: [0, 0, 1, 0],
            secondary_active: [0, 0, 1, 0],
            has_timer: [0, 0, 1, 0],
            timer_id: [0, 0, 0x777, 0],
        };
        let prepares = RefCell::new(Vec::new());
        let emits = RefCell::new(Vec::new());
        let r = sub_44ada0(
            0x1000,
            2,
            &mut timers,
            2.5,
            |a1, slot, v5| {
                assert_eq!((a1, slot), (0x1000, 2));
                assert_eq!(v5.to_bits(), 0x3e3851ec);
                prepares.borrow_mut().push(1);
                *v5 = 0.25;
            },
            |a, b, c, d, e| {
                emits.borrow_mut().push((a, b.to_bits(), c.to_bits(), d, e));
            },
        );
        assert!(r);
        assert_eq!(prepares.borrow().len(), 1);
        assert_eq!(
            *emits.borrow(),
            vec![(1, 2.5f32.to_bits(), 0.25f32.to_bits(), 1, 0x777)]
        );
        assert_eq!(timers.active[2], 0);
        assert_eq!(timers.secondary_active[2], 0);

        // has_timer == 0: prepare runs but no emit.
        let mut timers = Timers44ada0 {
            active: [0, 1, 0, 0],
            secondary_active: [0, 1, 0, 0],
            has_timer: [0, 0, 0, 0],
            timer_id: [0; 4],
        };
        let emitted = Cell::new(0);
        let r = sub_44ada0(
            0x1000,
            1,
            &mut timers,
            1.0,
            |_, _, v5| *v5 = 0.5,
            |_, _, _, _, _| emitted.set(1),
        );
        assert!(r);
        assert_eq!(emitted.get(), 0);
        assert_eq!(timers.active[1], 0);

        // Inactive slot: no prepare/emit, returns false.
        let mut timers = Timers44ada0 {
            active: [0; 4],
            secondary_active: [0; 4],
            has_timer: [0; 4],
            timer_id: [0; 4],
        };
        let r = sub_44ada0(
            0,
            3,
            &mut timers,
            0.0,
            |_, _, _| panic!("no prepare"),
            |_, _, _, _, _| panic!("no emit"),
        );
        assert!(!r);
    }

    // 44 ------------------------------------------------------------------
    #[test]
    fn sub_466e10_dispatches_mode_and_writes_clock_fields() {
        let log = RefCell::new(Vec::new());
        let mut outputs = [-1i32; 3];
        let r = sub_466e10(
            0x11,
            0x22,
            |a1, a2, state| {
                assert_eq!((a1, a2), (0x11, 0x22));
                *state = 2;
                log.borrow_mut().push("probe");
            },
            |a| {
                assert_eq!(a, 0x11);
                log.borrow_mut().push("reset");
            },
            || log.borrow_mut().push("mode01"),
            || log.borrow_mut().push("mode2"),
            0x5555,
            &mut outputs,
            || {
                log.borrow_mut().push("tail");
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(outputs, [0x5555, 0x5555, 0]);
        assert_eq!(*log.borrow(), vec!["probe", "reset", "mode2", "tail"]);

        for (state, expected) in [
            (0i32, vec!["probe", "reset", "tail"]),
            (1, vec!["probe", "reset", "mode01", "tail"]),
            (3, vec!["probe", "reset", "tail"]),
            (9, vec!["probe", "reset", "tail"]),
        ] {
            let log = RefCell::new(Vec::new());
            let mut outputs = [0i32; 3];
            let r = sub_466e10(
                0x11,
                0x22,
                |_, _, out| {
                    *out = state;
                    log.borrow_mut().push("probe");
                },
                |_| log.borrow_mut().push("reset"),
                || log.borrow_mut().push("mode01"),
                || log.borrow_mut().push("mode2"),
                0x7777,
                &mut outputs,
                || {
                    log.borrow_mut().push("tail");
                    0x99
                },
            );
            assert_eq!(r, 0x99);
            assert_eq!(outputs, [0x7777, 0x7777, 0]);
            assert_eq!(*log.borrow(), expected, "state {state}");
        }
    }

    // 45 ------------------------------------------------------------------
    #[test]
    fn sub_465fc0_phase_order_and_flag_mask_branch() {
        let log = RefCell::new(Vec::new());
        let mut flags = [0x81u8; 5];
        let r = sub_465fc0(0x33, 2, &mut flags, |phase, arg| {
            log.borrow_mut().push((phase, arg));
            if phase == Phase465fc0::Sub472B20 {
                1
            } else {
                0
            }
        });
        assert_eq!(r, 0);
        assert_eq!(flags, [0; 5]);
        assert_eq!(
            *log.borrow(),
            vec![
                (Phase465fc0::Sub477320, 0),
                (Phase465fc0::Sub4510F0, 0x33),
                (Phase465fc0::Sub465DD0, 0),
                (Phase465fc0::Sub4661C0, 0),
                (Phase465fc0::Sub472B20, 2),
                (Phase465fc0::Sub5057A0, 0),
            ]
        );

        // v2[3] == 3 blocks the mask even when sub_472B20 returns 1.
        let mut flags = [0u8; 5];
        let r = sub_465fc0(0, 3, &mut flags, |phase, _| {
            if phase == Phase465fc0::Sub472B20 {
                1
            } else {
                0
            }
        });
        assert_eq!(r, 0);
        assert_eq!(flags, [0x81; 5]);

        // sub_472B20 == 0 also leaves the bits set.
        let mut flags = [0u8; 5];
        let r = sub_465fc0(0, 2, &mut flags, |_, _| 0);
        assert_eq!(r, 0);
        assert_eq!(flags, [0x81; 5]);
    }

    // 46 ------------------------------------------------------------------
    #[test]
    fn sub_477880_converts_two_player_coordinates_in_order() {
        let source: [u32; 23] = std::array::from_fn(|i| i as u32);
        let mut out = BindIndices477880::default();
        let log = RefCell::new(Vec::new());
        let r = sub_477880(&source, true, &mut out, |v| {
            log.borrow_mut().push(v);
            (v * 10) as i32
        });
        assert_eq!(r, 30);
        assert_eq!(out.g_7c4ba8, 200);
        assert_eq!(out.g_7c4bac, 210);
        assert_eq!(out.g_7c4bb0, 220);
        assert_eq!(out.g_7c4b54, 10);
        assert_eq!(out.g_7c4b58, 20);
        assert_eq!(out.g_7c4b5c, 30);
        assert_eq!(*log.borrow(), vec![20, 21, 22, 1, 2, 3]);

        let mut out = BindIndices477880::default();
        let log = RefCell::new(Vec::new());
        let r = sub_477880(&source, false, &mut out, |v| {
            log.borrow_mut().push(v);
            (v * 10) as i32
        });
        assert_eq!(r, 30);
        assert_eq!(out.g_7c4ba8, 0);
        assert_eq!(out.g_7c4bac, 0);
        assert_eq!(out.g_7c4bb0, 0);
        assert_eq!(out.g_7c4b54, 10);
        assert_eq!(out.g_7c4b58, 20);
        assert_eq!(out.g_7c4b5c, 30);
        assert_eq!(*log.borrow(), vec![1, 2, 3]);
    }

    // 47 ------------------------------------------------------------------
    #[test]
    fn sub_443a00_returns_fourteen_unless_special_menu_check_passes() {
        let checked = Cell::new(0);
        let r = sub_443a00(
            false,
            |_, _| {
                checked.set(1);
                1
            },
            || panic!("no close for other menu"),
        );
        assert_eq!(r, 14);
        assert_eq!(checked.get(), 0);

        let r = sub_443a00(
            true,
            |a, b| {
                assert_eq!((a, b), (0, 0));
                0
            },
            || panic!("no close when check fails"),
        );
        assert_eq!(r, 14);

        let closes = Cell::new(0);
        let r = sub_443a00(true, |_, _| 5, || closes.set(closes.get() + 1));
        assert_eq!(r, 0);
        assert_eq!(closes.get(), 1);
    }
}
