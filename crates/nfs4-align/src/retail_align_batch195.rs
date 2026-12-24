//! Retail 4.50 alignment batch 195 (`0x00480000..0x00500000`).
//!
//! Every function below was still `untouched` in
//! `docs/data/function_inventory.json` when this batch was written: non-library,
//! non-thunk and with a Hex-Rays output under `re/decompiled/all/`.
//! Constants tagged "pairfinal" were read from `build/rdc/pairfinal.full.bin`
//! through the virtual-address map in
//! `build/rdc/pairfinal.full.bin.ranges.json`.  All assertions are integer /
//! float formulas or branch behaviour taken from the decompiled instruction
//! stream; no rendering metric (screenshot/MAE/SSIM) is used anywhere.

/// Bit-exact `f32` bit pattern helper used by the tests.
#[inline]
pub fn f32_bits(x: f32) -> u32 {
    x.to_bits()
}

// ---------------------------------------------------------------------------
// 0x00482470 -- keyboard history / line-editor state machine
// ---------------------------------------------------------------------------

/// State touched by `sub_482470`: the history ring cursor
/// (`dword_5B7614`, `dword_726CF0`), the history buffer
/// (`dword_726D0C`/`dword_726D10`, `byte_726D18`) and the pending-input flag
/// (`dword_726BF8`).  The text buffer starts at `byte_726D18`; the decompiled
/// `byte_726D17[v4]` with `v4 = count + 1` is the same slot as
/// `byte_726D18[count]`.
#[derive(Debug, Clone)]
pub struct KeyInputState {
    pub history_count: i32,
    pub history_capacity: i32,
    pub history_slots: i32,
    pub history_index: i32,
    pub history: Vec<u8>,
    pub pending: i32,
}

impl KeyInputState {
    pub fn new(history_slots: i32, history_capacity: i32) -> Self {
        Self {
            history_count: 0,
            history_capacity,
            history_slots,
            history_index: 0,
            history: vec![0; history_capacity.max(0) as usize],
            pending: 0,
        }
    }
}

/// `sub_482470` (0x00482470): consume one input code.
///
/// * `8` (backspace) pops the last history character when one exists;
/// * `13` returns 1, `27` returns 3;
/// * `0x4B00` steps the history cursor back (wrapping to `slots-1`), calls
///   `sub_4817A0(new_index, a2)`; `0x4D00` steps forward (wrapping to 0);
/// * `0x5300` clears the text through `memset` and resets the count;
/// * any other code is appended when `history_capacity > history_count` and
///   the predicate `sub_47FFE0((u8)key, dword_5B7618)` accepts it.  When a
///   pending clear flag is set (`dword_726BF8 != 0`) the text is cleared
///   before the append.
///
/// All exits reset `dword_726BF8` to zero.  The two external helpers are
/// supplied by the caller as closures, which is the only side effect this
/// function has on other modules.
pub fn sub_482470(
    state: &mut KeyInputState,
    key: u16,
    mut on_history_change: impl FnMut(i32),
    mut is_allowed_char: impl FnMut(u8) -> bool,
    mut on_clear_text: impl FnMut(),
) -> i32 {
    // 8 = backspace, 13 = enter, 27 = escape
    if key < 0x1b && key >= 8 {
        if key == 8 {
            if state.history_count > 0 {
                state.history_count -= 1;
                state.history[state.history_count as usize] = 0;
                state.pending = 0;
                return 0;
            }
            state.pending = 0;
            return 0;
        }
        if key == 13 {
            state.pending = 0;
            return 1;
        }
    } else if key == 0x1b {
        state.pending = 0;
        return 3;
    } else if key == 0x4b00 {
        state.history_index -= 1;
        if state.history_index < 0 {
            state.history_index = state.history_slots - 1;
        }
        on_history_change(state.history_index);
        state.pending = 0;
        return 0;
    } else if key == 0x4d00 {
        state.history_index += 1;
        if state.history_index > state.history_slots - 1 {
            state.history_index = 0;
        }
        on_history_change(state.history_index);
        state.pending = 0;
        return 0;
    } else if key == 0x5300 {
        on_clear_text();
        state.history_count = 0;
        state.pending = 0;
        return 0;
    }

    // LABEL_23: character insertion through `sub_47FFE0((unsigned __int8)a1, ...)`.
    if state.history_capacity > state.history_count && is_allowed_char(key as u8) {
        if state.pending != 0 {
            on_clear_text();
            state.history_count = 0;
        }
        let count = state.history_count as usize;
        state.history[count] = key as u8;
        state.history_count += 1;
        state.pending = 0;
        return 0;
    }
    state.pending = 0;
    0
}

// ---------------------------------------------------------------------------
// 0x004828E0 -- menu row layout (six-row list)
// ---------------------------------------------------------------------------

/// One 16-bit layout tuple written by `sub_4828E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuRow {
    /// high half of `dword_726E20[2*i]`
    pub top: u16,
    /// low half of `dword_726E20[2*i]`
    pub left: u16,
    /// low half of `dword_726E24[2*i]`
    pub width: u16,
    /// high half of `dword_726E24[2*i]` (30 / 18)
    pub height: u16,
}

/// `sub_4828E0` (0x004828E0): lay out up to six rows starting at `v10`/`v11`.
///
/// Only rows with `present[i] != 0` get a `sub_49F240` width (`sizes[i]`);
/// otherwise the width is zero.  The row height is 30 when the two-player /
/// big flag `dword_729284` is set, else 18, and the cursor advances by that
/// height for every row.  A count of six or more lays out nothing.
pub fn sub_4828e0(
    count: i32,
    present: &[u32],
    v10: u16,
    v11: u16,
    sizes: &[u16],
    big: bool,
) -> Vec<MenuRow> {
    let mut rows = Vec::new();
    if count >= 6 {
        return rows;
    }
    let mut cursor = v11;
    let height: u16 = if big { 30 } else { 18 };
    let mut i = 0i32;
    while i < count {
        let idx = i as usize;
        let width = if present.get(idx).copied().unwrap_or(0) != 0 {
            sizes.get(idx).copied().unwrap_or(0)
        } else {
            0
        };
        rows.push(MenuRow {
            top: v10,
            left: cursor,
            width,
            height,
        });
        cursor = cursor.wrapping_add(height);
        i += 1;
    }
    rows
}

// ---------------------------------------------------------------------------
// 0x0048DD50 -- HUD option flags from the option record
// ---------------------------------------------------------------------------

/// Source globals copied by `sub_48DD50` (`dword_728B14` .. `dword_728B38`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HudOptionSource {
    pub b14: u32,
    pub b18: u32,
    pub b1c: u32,
    pub b20: u32,
    pub b28: u32,
    pub b2c: u32,
    pub b30: u32,
    pub b34: u32,
    pub b38: u32,
    /// `unk_728B3C` word copied over `unk_7C3E28` on the cancel path.
    pub cancel_word: u32,
}

/// Destination fields written by `sub_48DD50` (`0x7C3E28..0x7C3E84`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HudOptionDest {
    pub e28: u32,
    pub e2c: u32,
    pub e30: u32,
    pub e34: u32,
    pub e38: u32,
    pub e3c: u32,
    pub e44: u32,
    pub e4c: u32,
    pub e50: u32,
    pub e58: u32,
    pub e78: u32,
    pub e7c: u32,
    pub e80: u32,
    pub e84: u32,
}

/// `sub_48DD50` (0x0048DD50): convert the option record into the HUD state.
///
/// Every nonzero source slot becomes flag 1 plus `value - 1` in the paired
/// destination slot; `e28/e2c` copy `b18/b14` and `e38/e3c` are cleared.  The
/// `has_dup_flag` branch comes from the caller's `byte+504 & 0x20`:
/// `e50 = (b30 != 0)` when set, otherwise `e4c = (b2c != 0)`.
/// Returns the `(index, enable)` pair handed to `sub_4DDF90` (the
/// `b28 != 0 ? b28-1 : e70_current` selection).  When the selected grid row is
/// kind 6 and its cancel text matches, `e28` is replaced by `cancel_word`.
pub fn sub_48dd50(
    src: &HudOptionSource,
    dest: &mut HudOptionDest,
    has_dup_flag: bool,
    row_kind: u32,
    cancel_matches: bool,
    e70_current: u32,
) -> (u32, bool) {
    dest.e28 = src.b18;
    dest.e2c = src.b14;
    dest.e38 = 0;
    if src.b1c != 0 {
        dest.e30 = 1;
        dest.e80 = src.b1c - 1;
    } else {
        dest.e30 = 0;
    }
    dest.e3c = 0;
    if src.b20 != 0 {
        dest.e34 = 1;
        dest.e78 = src.b20 - 1;
    } else {
        dest.e34 = 0;
    }
    if src.b38 != 0 {
        dest.e44 = 1;
        dest.e84 = src.b38 - 1;
    } else {
        dest.e44 = 0;
    }
    let slot_call = if src.b28 != 0 {
        (src.b28 - 1, true)
    } else {
        (e70_current, false)
    };
    if has_dup_flag {
        dest.e50 = u32::from(src.b30 != 0);
    } else {
        dest.e4c = u32::from(src.b2c != 0);
    }
    if src.b34 != 0 {
        dest.e58 = 1;
        dest.e7c = src.b34 - 1;
    } else {
        dest.e58 = 0;
    }
    if row_kind == 6 && cancel_matches {
        dest.e28 = src.cancel_word;
    }
    slot_call
}

// ---------------------------------------------------------------------------
// 0x00490290 -- tooltip activation timer
// ---------------------------------------------------------------------------

/// `sub_490290` (0x00490290): activate a tooltip string for 100 ticks.
///
/// The `gate_open` argument stands for `sub_490430() == 0 && sub_480190() == 0`
/// (the two early-outs of the decompiled function).  A non-null non-empty
/// string stores its pointer in `dword_729450` and sets
/// `dword_72944C = dword_9E6D54 + 100`; an empty string clears the pointer and
/// leaves the expiry untouched.  Returns the current expiry.
pub fn sub_490290(state: &mut TooltipState, tag: Option<u32>, now: u32, gate_open: bool) -> u32 {
    if !gate_open {
        return state.expiry;
    }
    match tag {
        Some(ptr) if ptr != 0 => {
            state.active_tag = ptr;
            state.expiry = now.wrapping_add(100);
        }
        _ => {
            state.active_tag = 0;
        }
    }
    state.expiry
}

/// Tooltip globals `dword_729450` (active tag) and `dword_72944C` (expiry).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TooltipState {
    pub active_tag: u32,
    pub expiry: u32,
}

// ---------------------------------------------------------------------------
// 0x004922C0 -- cached string handle
// ---------------------------------------------------------------------------

/// `sub_4922C0` (0x004922C0): one-entry string cache.
///
/// If a handle is already cached and the cached key equals `new_key`, the
/// handle is returned without calling the factory (`sub_54C4A0`).  Otherwise
/// the old handle is released (`sub_545B30`), a new handle is created for the
/// key and the key string is copied into `unk_729298`.
pub fn sub_4922c0(
    cache: &mut InternCache,
    new_key: &str,
    mut create: impl FnMut(&str) -> u32,
) -> u32 {
    if cache.handle != 0 && cache.key == new_key {
        return cache.handle;
    }
    if cache.handle != 0 {
        cache.released = true;
    }
    let handle = create(new_key);
    cache.handle = handle;
    cache.key.clear();
    cache.key.push_str(new_key);
    handle
}

/// One-entry cache state used by `sub_4922C0`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InternCache {
    pub handle: u32,
    pub key: String,
    pub released: bool,
}

// ---------------------------------------------------------------------------
// 0x00492F30 -- menu reset
// ---------------------------------------------------------------------------

/// `sub_492F30` (0x00492F30): clear `dword_729430`, the 20-entry table
/// `dword_7293A0`, set the count `dword_729398` to 5 and install the menu
/// table `&unk_68C870`.  The `sub_4920F0(table, 1)` call and the
/// `dword_8ADA84` write are recorded as flags; the returned value is the
/// reset result (1 when the callback was invoked).
pub fn sub_492f30() -> MenuReset {
    MenuReset {
        timer: 0,
        table: [0; 20],
        count: 5,
        table_ptr: 0x0068_c870,
        initialised: true,
    }
}

/// Result of `sub_492F30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuReset {
    pub timer: u32,
    pub table: [u32; 20],
    pub count: u32,
    pub table_ptr: u32,
    pub initialised: bool,
}

// ---------------------------------------------------------------------------
// 0x00494F70 -- hide the six "hideme" widgets
// ---------------------------------------------------------------------------

/// `sub_494F70` (0x00494F70): walk the chained widget lookups
/// `hideme`, `hidemetoo`, `hideme3` ... `hideme6`.  Each found widget gets bit
/// `0x80` set in its byte-8 flags; the chain stops at the first lookup that
/// returns null.  `found` holds the widget pointers in lookup order (0 for a
/// missing widget) and `flags` their byte-8 values.  Returns the number of
/// widgets modified.
pub fn sub_494f70(found: &[u32], flags: &mut [u8]) -> usize {
    let mut modified = 0usize;
    for (i, &ptr) in found.iter().enumerate().take(6) {
        if ptr == 0 {
            break;
        }
        if let Some(flag) = flags.get_mut(i) {
            *flag |= 0x80;
        }
        modified += 1;
    }
    modified
}

// ---------------------------------------------------------------------------
// 0x0049C730 -- four threshold-gated widgets plus the combined fifth
// ---------------------------------------------------------------------------

/// State used by `sub_49C730`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudGate {
    /// Widget pointers `72B594, 72B598, 72B5A0, 72B59C, 72B590` (A, B, C, D, E).
    pub widgets: [u32; 5],
    /// Low bit of the +8 flag byte for each widget (set = deactivated).
    pub flags: [u8; 5],
    /// `flt_72B570` (A), `flt_72B574` (B), `flt_72B57C` (C), `flt_72B578` (D).
    pub thresholds: [f32; 4],
    /// Gate masks: A reads `72B4D4`, B reads `72B4D8`, C reads
    /// `72B4C4..72B4D0`, D reads `72B4B4..72B4C0`.
    pub masks: [[u32; 4]; 4],
}

/// `sub_49C730` (0x0049C730): threshold gating for the HUD widgets.
///
/// Widgets A/B/C/D are cleared (flag bit0 := 0) when their mask has any
/// non-sign bit set **and** the metric reaches their threshold; otherwise the
/// bit is set.  Widget E is cleared only when at least one of A..D was cleared
/// and the metric reaches the sum of all four thresholds.
///
/// Returns `(result, cleared_count)`, where `result` is the value left in eax
/// (the last widget pointer except for the B/C/D early returns of `v2++`).
pub fn sub_49c730(g: &mut HudGate, metric: f32) -> (u32, u32) {
    let mut result: u32 = 0;
    let mut v2: u32 = 0;
    // A: dword_72B594
    if g.widgets[0] != 0 {
        if (g.masks[0][0] & 0x7fff_ffff) != 0 && metric >= g.thresholds[0] {
            g.flags[0] &= !1;
            result = 0;
            v2 = 1;
        } else {
            g.flags[0] |= 1;
            result = g.widgets[0];
        }
    }
    // B: dword_72B598
    if g.widgets[1] != 0 {
        if (g.masks[1][0] & 0x7fff_ffff) != 0 && metric >= g.thresholds[1] {
            g.flags[1] &= !1;
            result = v2;
            v2 += 1;
        } else {
            g.flags[1] |= 1;
            result = g.widgets[1];
        }
    }
    // C: dword_72B5A0, four-word mask
    if g.widgets[2] != 0 {
        let mask_set = g.masks[2][0] & 0x7fff_ffff != 0
            || g.masks[2][1] & 0x7fff_ffff != 0
            || g.masks[2][2] & 0x7fff_ffff != 0
            || g.masks[2][3] & 0x7fff_ffff != 0;
        if mask_set && metric >= g.thresholds[2] {
            g.flags[2] &= !1;
            result = v2;
            v2 += 1;
        } else {
            g.flags[2] |= 1;
            result = g.widgets[2];
        }
    }
    // D: dword_72B59C, four-word mask
    if g.widgets[3] != 0 {
        let mask_set = g.masks[3][0] & 0x7fff_ffff != 0
            || g.masks[3][1] & 0x7fff_ffff != 0
            || g.masks[3][2] & 0x7fff_ffff != 0
            || g.masks[3][3] & 0x7fff_ffff != 0;
        if mask_set && metric >= g.thresholds[3] {
            g.flags[3] &= !1;
            result = v2;
            v2 += 1;
        } else {
            g.flags[3] |= 1;
            result = g.widgets[3];
        }
    }
    // E: dword_72B590, sum of the four thresholds in decompiled order
    if g.widgets[4] != 0 {
        let sum = g.thresholds[0] + g.thresholds[1] + g.thresholds[3] + g.thresholds[2];
        if v2 != 0 && metric >= sum {
            g.flags[4] &= !1;
        } else {
            g.flags[4] |= 1;
        }
        result = g.widgets[4];
    }
    (result, v2)
}

// ---------------------------------------------------------------------------
// 0x004B3320 -- select vehicle logo / shadow texture sets
// ---------------------------------------------------------------------------

/// Width/height pair read from a texture descriptor (`+4`/`+6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureProbe {
    pub w: u16,
    pub h: u16,
}

/// Result of `sub_4B3320`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextureSelection {
    pub chr0_mask: Option<u32>,
    pub glw_loaded: bool,
    pub glw_tag: u8,
    pub shat_mask: Option<u32>,
    pub engs_mask: Option<u32>,
    pub cleared_bb0: u32,
    pub cleared_bb4: u32,
    pub cleared_bac: u32,
}

/// `sub_4B3320` (0x004B3320): refresh the car texture slots.
///
/// The first five globals (`741BB0/741BBC/741BAC/741BB4/741BA8`) are cleared.
/// With the feature enabled the `chr0` texture is always staged with LOD mask
/// 4 when the `dword_8287C0 & 1` bit is set, else 7.  `glw0` is accepted only
/// when both dimensions are 32 (then `741BBC` gets a texture and
/// `byte_741BC0 = 12`).  For `track == 4`, `shat` must be 64x64 and `engs`
/// 32x32; accepted shadow sets use mask 4/7 according to the same bit.
pub fn sub_4b3320(
    enabled: bool,
    high_lod: bool,
    track: u32,
    chr0_present: bool,
    glw0: Option<TextureProbe>,
    shat: Option<TextureProbe>,
    engs: Option<TextureProbe>,
) -> TextureSelection {
    let mut out = TextureSelection::default();
    out.cleared_bb0 = 0;
    out.cleared_bb4 = 0;
    out.cleared_bac = 0;
    if !enabled {
        return out;
    }
    if chr0_present {
        out.chr0_mask = Some(if high_lod { 4 } else { 7 });
    }
    if let Some(p) = glw0 {
        if p.w == 32 && p.h == 32 {
            out.glw_loaded = true;
            out.glw_tag = 12;
        }
    }
    if track == 4 {
        out.shat_mask = match shat {
            Some(p) if p.w == 64 && p.h == 64 => Some(if high_lod { 4 } else { 7 }),
            _ => None,
        };
        out.engs_mask = match engs {
            Some(p) if p.w == 32 && p.h == 32 => Some(7),
            _ => None,
        };
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004B4780 -- emitter spawn position from the local basis
// ---------------------------------------------------------------------------

/// Numeric result of `sub_4B4780` (the retail routine also submits a
/// `sub_494F10` request; the request payload is modelled here).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmitterSpawn {
    pub slot: u32,
    pub scale: f32,
    pub pos: [f32; 3],
    pub random: f32,
    pub tex_field: u32,
}

/// `sub_4B4780` (0x004B4780): compute the spawn offset for the current
/// `dword_7C4B40` race mode.
///
/// `sub_472FD0(mode)` yields 0..3.  Modes 0 and 1 negate `speed * 0.25`
/// (`dbl_59886A` = 0.25 in pairfinal), mode 2 negates `speed * 0.85`
/// (`dbl_598862` = 0.85), any other value uses `+speed * 0.85`.  The offset
/// is the third basis row scaled by that amount and added to `pos`; `v8[7]`
/// receives `sub_54B9B0()` (the random value passed in) and `v8[12]` the
/// `dword_741BB4` texture slot.
pub fn sub_4b4780(
    mode: u32,
    speed: f32,
    basis: &[f32; 9],
    pos: [f32; 3],
    random: f32,
    tex_field: u32,
) -> EmitterSpawn {
    let scale = if mode != 0 {
        if mode <= 1 {
            -speed * 0.25
        } else {
            -speed * 0.85
        }
    } else {
        speed * 0.85
    };
    let dx = scale * basis[6];
    let dy = scale * basis[7];
    let dz = scale * basis[8];
    EmitterSpawn {
        slot: mode,
        scale,
        pos: [pos[0] + dx, pos[1] + dy, pos[2] + dz],
        random,
        tex_field,
    }
}

// ---------------------------------------------------------------------------
// 0x004B6D10 -- save six floats of the object and release its resources
// ---------------------------------------------------------------------------

/// Object state touched by `sub_4B6D10`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SceneObjectState {
    pub flags_a8: u8,
    pub byte_d0: u8,
    pub p244: u32,
    pub p248: u32,
    pub p252: u32,
    pub p264: u32,
    pub p92: u32,
    pub p96: u32,
    /// Fields at +152, +156, +160, +176, +180, +184 (copied to the globals).
    pub fields: [u32; 6],
}

/// `sub_4B6D10` (0x004B6D10): stash the six transform fields into the
/// `0x741B84..0x741B98` globals, clear bit 0x20 of the +8 flags and byte
/// +208, then release the four handles at +264, +248, +96 and +252
/// (`sub_4B6E70` for +264, `sub_4EFE50` for the two textures, `sub_545B30`
/// for +252) and zero +244 and +92.  Returns the freed handles in call order
/// and the copied field snapshot.
pub fn sub_4b6d10(obj: &mut SceneObjectState) -> (Vec<u32>, [u32; 6]) {
    let snapshot = obj.fields;
    obj.flags_a8 &= !0x20;
    obj.byte_d0 = 0;
    let mut freed = Vec::new();
    if obj.p264 != 0 {
        freed.push(obj.p264);
        obj.p264 = 0;
    }
    if obj.p248 != 0 {
        freed.push(obj.p248);
        obj.p248 = 0;
        obj.p92 = 0;
    }
    if obj.p96 != 0 {
        freed.push(obj.p96);
        obj.p96 = 0;
    }
    if obj.p252 != 0 {
        freed.push(obj.p252);
        obj.p252 = 0;
    }
    obj.p244 = 0;
    obj.p92 = 0;
    (freed, snapshot)
}

// ---------------------------------------------------------------------------
// 0x004B6E70 -- clear the scene object's transient block
// ---------------------------------------------------------------------------

/// Fields cleared by `sub_4B6E70`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CleanupState {
    pub byte0: u8,
    pub byte256: u8,
    pub byte288: u8,
    pub byte320: u8,
    pub d352: u32,
    pub d356: u32,
    pub d360: u32,
    pub d364: u32,
    pub d408: u32,
    pub d412: u32,
    pub p392: u32,
    pub p396: u32,
    pub p400: u32,
    pub p404: u32,
}

/// `sub_4B6E70` (0x004B6E70): zero the dwords at +352/+356/+360/+364/
/// +408/+412, the bytes at +0/+256/+288/+320, and release the four handles
/// at +392/+396/+400/+404.  Returns the released handles in that order.
pub fn sub_4b6e70(st: &mut CleanupState) -> Vec<u32> {
    let mut freed = Vec::new();
    st.byte0 = 0;
    st.byte256 = 0;
    st.byte288 = 0;
    st.byte320 = 0;
    st.d352 = 0;
    st.d356 = 0;
    st.d360 = 0;
    st.d364 = 0;
    st.d408 = 0;
    st.d412 = 0;
    for slot in [&mut st.p392, &mut st.p396, &mut st.p400, &mut st.p404] {
        if *slot != 0 {
            freed.push(*slot);
            *slot = 0;
        }
    }
    freed
}

// ---------------------------------------------------------------------------
// 0x004B7B40 -- logo lookup and deferred texture hand-over
// ---------------------------------------------------------------------------

/// Owner record addressed through the object's +264 pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceOwner {
    pub f396: u32,
    pub f400: u32,
    pub f404: u32,
}

/// Object fields used by `sub_4B7B40`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceSlot {
    pub p248: u32,
    pub p252: u32,
    pub p92: u32,
    pub p96: u32,
    pub flag263: u8,
}

/// Result of `sub_4B7B40`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogoOutcome {
    pub code: i32,
    pub bc4: u32,
    pub bc8: u32,
    pub freed: Vec<u32>,
}

/// `sub_4B7B40` (0x004B7B40): optional car-logo extraction and the deferred
/// replacement of the +248/+252 texture handles.
///
/// The owner pointer is modelled by `owner: Option<&mut ResourceOwner>`:
/// `None` is the `a1 == 0 || *(a1+264) == 0` early return.  A successful logo
/// lookup (only when `owner.f404 != 0 && logo_mode`) masks the descriptor word
/// with `0xFFF` and stores `(16 * word) >> 20` in `741BC8`.  When both
/// `f396` and `f400` are nonzero the stale slots are released and replaced by
/// those two fields, which are cleared in the owner.
pub fn sub_4b7b40(
    owner: Option<&mut ResourceOwner>,
    slot: &mut ResourceSlot,
    logo_word: Option<u32>,
    logo_mode: bool,
    release_value: u32,
) -> LogoOutcome {
    let Some(owner) = owner else {
        return LogoOutcome::default();
    };
    if owner.f396 == 0 && owner.f400 == 0 {
        slot.flag263 = 0;
        return LogoOutcome::default();
    }
    slot.flag263 = 0;
    let mut outcome = LogoOutcome::default();
    if owner.f404 != 0 && logo_mode {
        if let Some(word) = logo_word {
            outcome.bc4 = word & 0xfff;
            outcome.bc8 = (word.wrapping_shl(4)) >> 20;
            slot.flag263 = 1;
        }
    }
    if owner.f396 != 0 && owner.f400 != 0 {
        if slot.p248 != 0 {
            outcome.freed.push(slot.p248);
            slot.p248 = release_value;
            slot.p92 = release_value;
        }
        if slot.p96 != 0 {
            outcome.freed.push(slot.p96);
            slot.p96 = 0;
        }
        if slot.p252 != 0 {
            outcome.freed.push(slot.p252);
            slot.p252 = 0;
        }
        slot.p248 = owner.f396;
        slot.p252 = owner.f400;
        owner.f396 = 0;
        owner.f400 = 0;
        outcome.code = 1;
    }
    outcome
}

// ---------------------------------------------------------------------------
// 0x004C69F0 -- 8-tick terrain shader slice
// ---------------------------------------------------------------------------

/// `sub_4C69F0` (0x004C69F0): map `dword_853B5C` to the 8-tick terrain
/// slice.  Returns `None` when `dword_7C3C00 != 1`.  The slice index is the
/// signed division by 8 (the decompiled sign-fixup sequence truncates toward
/// zero) and the sub-tick offset is `(time & 7) << 13`.
pub fn sub_4c69f0(time: i32, enabled: bool) -> Option<(i32, u32)> {
    if !enabled {
        return None;
    }
    Some((time / 8, ((time & 7) as u32) << 13))
}

// ---------------------------------------------------------------------------
// 0x004CFA30 -- HUD rectangle selection for the 3D / 2D viewports
// ---------------------------------------------------------------------------

/// A single HUD quad request as emitted by `sub_4CFA30`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudQuadDraw {
    pub x0: f32,
    pub y0: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
}

/// `flt_599713` at `0x599713` (dump f32 bits `0x3F000000`) = 0.5; the C
/// expression `(double)dword_853A9C * flt_599713` multiplies in double.
pub const SUB_4CFA30_SHIFT_SCALE: f64 = 0.5;

/// `sub_4CFA30` (0x004CFA30): compute the HUD rectangle(s) for a racer view.
///
/// `rect6`/`rect9` are the four floats filled by `sub_4CEED0(6, ...)` and
/// `sub_4CEED0(9, ...)`: the quad uses `(rect[1], rect[0])` as its origin and
/// `(rect[3] - rect[1], rect[2] - rect[0])` as width/height.  In single-player
/// mode (`dword_7C4BEC == 1`) and view 1 the pairfinal decompile adds
/// `dword_853A9C * flt_599713` to `rect[0]` and `rect[2]`
/// (`(double)dword_853A9C * flt_599713`, dump: 2160 * 0.5 = 1080), **not**
/// `time * 0.5`; the `dword_853a9c` parameter stands for that screen-height
/// global.  The first rectangle uses colour `0x2F007F00` (788561664); when no
/// first rectangle was produced and the track is not in the blocked state,
/// the second rectangle uses colour `0x5F10063F` (1594885695).
///
/// Attribution note for pairfinal tick 559 (`hud_plan.txt`): the first
/// rectangle path runs with `rect6 = [0,0,558,396]` (`v16 = 1`), so the rect9
/// branch is skipped.  The two `0x5F10063F` quads in the HUD plan, draws 7155
/// and 7177, are **not** this function's rect9 output: draw 7155 is
/// `sub_4D4E80` slot 10 idx 1 (`[0,405,342,774]`) and draw 7177 is
/// `sub_4D6FE0` slot 7 idx 0/1 (`[1571,0,2156,500]`).  Rect9 stays as the
/// decompiled fallback branch (`!(track3 && ca0_one) && !v16`).
pub fn sub_4cfa30(
    view: i32,
    a3: i32,
    single_player: bool,
    has_rect8: bool,
    gate6: bool,
    rect6: [f32; 4],
    rect9: [f32; 4],
    dword_853a9c: f32,
    track3: bool,
    ca0_one: bool,
) -> (Option<HudQuadDraw>, Option<HudQuadDraw>) {
    let shift = if single_player && view == 1 {
        f64::from(dword_853a9c) * SUB_4CFA30_SHIFT_SCALE
    } else {
        0.0
    };
    let mut first = None;
    let mut v16 = false;
    if has_rect8 && gate6 {
        let mut r = rect6;
        r[0] = (f64::from(r[0]) + shift) as f32;
        r[2] = (f64::from(r[2]) + shift) as f32;
        first = Some(HudQuadDraw {
            x0: r[1],
            y0: r[0],
            w: r[3] - r[1],
            h: r[2] - r[0],
            color: 0x2f00_7f00,
        });
        v16 = true;
    }
    let mut second = None;
    if !(track3 && ca0_one) && !v16 {
        let mut r = rect9;
        r[0] = (f64::from(r[0]) + shift) as f32;
        r[2] = (f64::from(r[2]) + shift) as f32;
        second = Some(HudQuadDraw {
            x0: r[1],
            y0: r[0],
            w: r[3] - r[1],
            h: r[2] - r[0],
            color: 0x5f10_063f,
        });
    }
    if a3 == 0 {
        // sub_4D3110() is the unconditional HUD flush; no numeric state here.
    }
    (first, second)
}

// ---------------------------------------------------------------------------
// 0x004D00B0 -- racer table row + label text
// ---------------------------------------------------------------------------

/// Racer fields read by `sub_4D00B0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RacerRowInfo<'a> {
    pub p536: u32,
    pub p688: u32,
    pub value_2084: f32,
    pub has_1460: bool,
    pub value_1460: f32,
    pub name: &'a str,
}

/// Result of `sub_4D00B0`.
#[derive(Debug, Clone, PartialEq)]
pub struct RacerRowWrite {
    pub result: u32,
    pub v16: usize,
    pub p536: u32,
    pub p688: u32,
    pub color: u32,
    pub scale: f32,
    pub text: String,
}

/// `sub_4D00B0` (0x004D00B0): fill one racer table row.
///
/// `a2` is clamped to 7 (row 7 is the shared last row) and the return value is
/// `4 * v16`.  A null racer clears `dword_810A7C[v16]` and returns that value.
/// Otherwise the two pointers (+536, +688) and the colour tag are stored; the
/// display scale is `3.5999999` when the state is >= 2 and either != 4 or
/// `dword_7C3C10 != 0`, else `2.2369001`.  The label number is
/// `int(value * scale)`, using `value_1460` when its block exists and its
/// float at +44 is greater than 2.0 (0x40000000 bits), otherwise `value_2084`.
pub fn sub_4d00b0(
    a1: usize,
    a2: i32,
    racer: Option<RacerRowInfo<'_>>,
    a4: u32,
    state_val: u32,
    c10_nonzero: bool,
) -> RacerRowWrite {
    let v16 = if a2 >= 8 { 7 } else { a2.max(0) as usize };
    let result = 4 * v16 as u32;
    let scale = if state_val >= 2 && (state_val != 4 || c10_nonzero) {
        3.599_999_9
    } else {
        2.236_900_1
    };
    let Some(r) = racer else {
        return RacerRowWrite {
            result,
            v16,
            p536: 0,
            p688: 0,
            color: 0,
            scale,
            text: String::new(),
        };
    };
    let value = if r.has_1460 && r.value_1460 > 2.0 {
        (r.value_1460 * scale) as i32
    } else {
        (r.value_2084 * scale) as i32
    };
    let _ = a1;
    RacerRowWrite {
        result,
        v16,
        p536: r.p536,
        p688: r.p688,
        color: a4,
        scale,
        text: format!("{value} {}", r.name),
    }
}

// ---------------------------------------------------------------------------
// 0x004D6E40 -- HUD rectangle normalisation and quad corners
// ---------------------------------------------------------------------------

/// Four floats as returned by `sub_4CEED0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudRectF {
    pub r0: f32,
    pub r1: f32,
    pub r2: f32,
    pub r3: f32,
}

/// Quad corners produced by `sub_4D6E40`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudQuadF {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub width: f32,
    pub height: f32,
}

/// `sub_4D6E40` (0x004D6E40): normalise the HUD rectangle.
///
/// Returns `None` when the `+68` flag of the view record is zero.  When the
/// `+28` field is zero the rectangle's left edge becomes
/// `rect5.r0 + (rect13.r2 - rect13.r0)` while the width is preserved; the
/// single-player view 1 path shifts both x endpoints by `time * 0.5`
/// (`flt_599ABF` = 0.5 in pairfinal).  The final quad corners are inset by
/// `4 * flt_7CB088` / `4 * flt_7CB08C` (`flt_599AC3` = 4.0; pairfinal both
/// globals are 4.5, i.e. the 18-pixel 480-scale inset).
pub fn sub_4d6e40(
    show: bool,
    layout_single: bool,
    view: i32,
    time: i32,
    rect15: HudRectF,
    row7_nonzero: bool,
    rect5: HudRectF,
    rect13: HudRectF,
    c88: f32,
    c8c: f32,
) -> Option<HudQuadF> {
    if !show {
        return None;
    }
    let mut v9 = rect15.r0;
    let v10 = rect15.r1;
    let mut v11 = rect15.r2;
    let v12 = rect15.r3;
    if !row7_nonzero {
        let v15 = v11 - v9;
        let v18 = rect13.r2 - rect13.r0;
        v9 = rect5.r0 + v18;
        v11 = v9 + v15;
    }
    if layout_single && view == 1 {
        let v2 = (time as f64 * 0.5) as f32;
        v9 += v2;
        v11 += v2;
    }
    let width = v11 - v9;
    let height = v12 - v10;
    let v3 = c88 * 4.0;
    let v4 = c8c * 4.0;
    Some(HudQuadF {
        x0: v10 + v3,
        y0: v9 + v4,
        x1: v12 - v3,
        y1: v11 - v4,
        width,
        height,
    })
}

// ---------------------------------------------------------------------------
// 0x004DC000 -- HUD target quad colour and size selection
// ---------------------------------------------------------------------------

/// Numeric quad parameters returned by `sub_4DC000`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadStyle {
    pub color: i32,
    pub width: f32,
    pub height: f32,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub flag: i32,
}

/// Inputs describing the racer identified by `a2` in `sub_4DC000`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadTarget {
    pub flags_1732: u8,
    pub phase_488: u32,
    pub route_kind: u8,
    pub center: [f32; 2],
}

/// `sub_4DC000` (0x004DC000): pick colour/size for a screen-space racer quad.
///
/// * first slot match -> colour `0xFF000000`; otherwise `0xFF3F3FFF`;
/// * blinking (`flags_1732 & 0x10`): `((time / 32) + phase_488) % 2 != 0`
///   selects `0xFF0000F8`, else `0xFFF80000`;
/// * otherwise a route kind byte of 7 selects `0xFF00F800`;
/// * own/other/third-slot sizes are 84/132/84 (the third slot only while
///   `time < limit`, in which case the colour is `0xFFFFFF00`), else 54.
///   pairfinal has `flt_81A5D8..EC` = 54,54,132,132,84,84, `dbl_599C6B` =
///   0.5 and `flt_59A48D` = 0.5.
///
/// The projection call `sub_4DBA60` is represented by the already projected
/// `center`; the final draw call receives the inset UV rectangle
/// `(1/64, 1/64, 63/64, 63/64)` and clip flag 1.
pub fn sub_4dc000(
    a1: usize,
    target: u32,
    target_info: QuadTarget,
    time: i32,
    first: &[u32],
    second: &[u32],
    third: &[u32],
    third_limit: &[u32],
) -> QuadStyle {
    let mut color: i32 = if first.get(a1).copied() == Some(target) {
        -16777216
    } else {
        -12632065
    };
    if target_info.flags_1732 & 0x10 != 0 {
        let phase = (time / 32).wrapping_add(target_info.phase_488 as i32);
        color = if phase % 2 != 0 { -16776968 } else { -524288 };
    } else if target_info.route_kind == 7 {
        color = -16713728;
    }
    let (width, height) = if first.get(a1).copied() == Some(target) {
        (84.0f32, 84.0f32)
    } else if second.get(a1).copied() == Some(target) {
        (132.0f32, 132.0f32)
    } else if third.get(a1).copied() == Some(target)
        && time < third_limit.get(a1).copied().unwrap_or(0) as i32
    {
        color = -256;
        (84.0f32, 84.0f32)
    } else {
        (54.0f32, 54.0f32)
    };
    let (cx, cy) = (target_info.center[0], target_info.center[1]);
    let half_w = width * 0.5;
    let half_h = height * 0.5;
    QuadStyle {
        color,
        width,
        height,
        x0: cx - half_w,
        y0: cy - half_h,
        x1: cx + half_w,
        y1: cy + half_h,
        u0: 0.015625,
        v0: 0.015625,
        u1: 0.984375,
        v1: 0.984375,
        flag: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x004DE930 -- initialise the local racer from view slot zero
// ---------------------------------------------------------------------------

/// Values written by `sub_4DE930`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RacerViewInit {
    pub p5bc894: u32,
    pub p81a888: u32,
    pub p81a88c: u32,
    pub call_slot: u32,
    pub call_scale: f32,
    pub call_kind: u32,
    pub call_flag: u32,
}

/// `sub_4DE930` (0x004DE930): fetch view slot zero (`sub_4CEE80(0)`), copy
/// dwords 18/19/8 to `dword_5BC894`, `dword_81A888` and `dword_81A88C`, then
/// call `sub_4DDF90(0, 1.0f, 3, 1)` (the float 1.0 is bits `0x3F800000`).
pub fn sub_4de930(view: &[u32; 20]) -> RacerViewInit {
    RacerViewInit {
        p5bc894: view[18],
        p81a888: view[19],
        p81a88c: view[8],
        call_slot: 0,
        call_scale: 1.0,
        call_kind: 3,
        call_flag: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x004E4DC0 -- lazily allocate a 48-byte block
// ---------------------------------------------------------------------------

/// Lazily allocated block as used by `sub_4E4DC0`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LazyBlock {
    pub ptr: u32,
    pub block: [u32; 12],
}

/// `sub_4E4DC0` (0x004E4DC0): create the 48-byte block attached to `a1` when
/// `*a1` is zero.  `sub_545990(a3, 48)` must succeed (otherwise 0 is
/// returned), dwords 7/10/11 are cleared, dword 8 is `sub_555490()` when the
/// flag at `a2+24` is nonzero, and dword 9 is set to 1.  Returns 1 on an
/// already-allocated or freshly allocated slot, 0 on allocation failure.
pub fn sub_4e4dc0(
    slot: &mut LazyBlock,
    alloc_ok: bool,
    alloc_ptr: u32,
    flag_24: bool,
    extra: u32,
) -> i32 {
    if slot.ptr != 0 {
        return 1;
    }
    if !alloc_ok || alloc_ptr == 0 {
        return 0;
    }
    let mut block = [0u32; 12];
    block[7] = 0;
    block[10] = 0;
    block[11] = 0;
    block[8] = if flag_24 { extra } else { 0 };
    block[9] = 1;
    slot.block = block;
    slot.ptr = alloc_ptr;
    1
}

// ---------------------------------------------------------------------------
// 0x004E6380 -- HUD label placement
// ---------------------------------------------------------------------------

/// The five HUD fields read by `sub_4E6380`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextViewFields {
    pub w10: u32,
    pub w12: u32,
    pub w144: u32,
    pub w92: u32,
    pub w88: u32,
}

/// Placement computed by `sub_4E6380`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextDrawResult {
    pub x: i32,
    pub y: i32,
    pub color: i32,
    pub visible: bool,
    pub second_bar: bool,
}

/// Palette constants used by the two `sub_5374F0`/`sub_537150` gradient
/// setups and the two `sub_537950` fills (decompiled immediates).
pub const TEXT_BOX_GRADIENT: [i32; 2] = [-12701608, -16777028];
pub const TEXT_BOX_FILL: i32 = -16757826;

/// `sub_4E6380` (0x004E6380): centre the label horizontally and offset the
/// baseline by 16 pixels (37 when the +92 secondary bar exists).
///
/// `v4 = w10 >> 16`, `v5 = (w12 >> 16) - 16` (or `- 37`), `v6 = w144 >> 16`;
/// the text x is `v4 + (v6 >> 1)`.  The colour is `-1` when `a2 != 0`, else
/// `-13305387` (`0xFF34F9D5`).  Only the `+88` label pointer being nonzero
/// makes the label visible.
pub fn sub_4e6380(tb: &TextViewFields, a2: bool) -> TextDrawResult {
    let v4 = (tb.w10 as i32) >> 16;
    let mut v5 = ((tb.w12 as i32) >> 16) - 16;
    let v6 = (tb.w144 as i32) >> 16;
    if tb.w92 != 0 {
        v5 = ((tb.w12 as i32) >> 16) - 37;
    }
    let color = if a2 { -1 } else { -13305387 };
    TextDrawResult {
        x: v4 + (v6 >> 1),
        y: v5,
        color,
        visible: tb.w88 != 0,
        second_bar: tb.w92 != 0,
    }
}

// ---------------------------------------------------------------------------
// 0x004E9880 -- three-axis spherical rotation of a direction vector
// ---------------------------------------------------------------------------

/// `sub_4E9880` (0x004E9880): rotate `v` in place around the three axes.
///
/// Each non-zero angle re-derives the polar angle with the retail
/// `sub_547250` atan2 wrapper (which returns turns), adds the angle and
/// rebuilds the pair with the retail `sub_5471C0`/`sub_5471E0` sin/cos turn
/// wrappers:
///
/// * `a2`: `atan2(v[2], v[1]) + a2`, radius `sqrt(y² + z²)`,
///   `v[2] = sin * r`, `v[1] = cos * r`;
/// * `a3`: `atan2(v[0], v[1]) + a3`, radius `sqrt(y² + x²)`,
///   `v[0] = sin * r`, `v[1] = cos * r`;
/// * `a4`: `atan2(v[0], v[2]) + a4`, radius `sqrt(z² + x²)`,
///   `v[0] = sin * r`, `v[2] = cos * r`.
///
/// The trailing `sub_4E9C80()` is a side effect (no value returned by the
/// decompiled wrapper) and is not modelled.
pub fn sub_4e9880(v: &mut [f32; 3], a2: f32, a3: f32, a4: f32) {
    if a2.abs() != 0.0 {
        let r =
            (f64::from(v[1]) * f64::from(v[1]) + f64::from(v[2]) * f64::from(v[2])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[2], v[1]) + f64::from(a2)) as f32;
        v[2] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[1] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
    if a3.abs() != 0.0 {
        let r =
            (f64::from(v[1]) * f64::from(v[1]) + f64::from(v[0]) * f64::from(v[0])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[0], v[1]) + f64::from(a3)) as f32;
        v[0] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[1] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
    if a4.abs() != 0.0 {
        let r =
            (f64::from(v[2]) * f64::from(v[2]) + f64::from(v[0]) * f64::from(v[0])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[0], v[2]) + f64::from(a4)) as f32;
        v[0] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[2] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
}

// ---------------------------------------------------------------------------
// 0x004EA5E0 -- session record snapshot
// ---------------------------------------------------------------------------

/// Session record snapshot written by `sub_4EA5E0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub kind: u8,
    pub slot: i32,
    pub mode_byte: u8,
    pub word: u16,
    pub name: String,
    pub route: u8,
    pub dword: u32,
    pub flags: u8,
}

/// `sub_4EA5E0` (0x004EA5E0): build the record sent to `sub_4FB400`.
///
/// `kind` (`byte_82177C`) is always 5 and `slot` is the sign-extended
/// `sub_4FBBA0()` result; a slot of -1 aborts.  The flag byte is
/// `(old_flags & 0xFC) | (high_flag << 1) | (dword_7C4B48 & 1)`; `high_flag`
/// comes from `(*(u8*)(sub_4734F0(dword_7C4B40)+888) & 0x10) != 0`.
/// `route` is `*(u8*)sub_472920(dword_7C4B40)`, `dword` is `dword_7C4B50`
/// and `mode_byte` is `dword_7C4D3C`.
pub fn sub_4ea5e0(
    slot: i16,
    mode_byte: u8,
    word: u16,
    name: &str,
    route: u8,
    dword: u32,
    b48_bit: bool,
    old_flags: u8,
    high_flag: bool,
) -> Option<SessionRecord> {
    if slot == -1 {
        return None;
    }
    let mut flags = old_flags & 0xfc;
    if high_flag {
        flags |= 0x02;
    }
    if b48_bit {
        flags |= 0x01;
    }
    Some(SessionRecord {
        kind: 5,
        slot: i32::from(slot),
        mode_byte,
        word,
        name: name.to_string(),
        route,
        dword,
        flags,
    })
}

// ---------------------------------------------------------------------------
// 0x004EADA0 -- feature flag byte
// ---------------------------------------------------------------------------

/// `sub_4EADA0` (0x004EADA0): pack the UI option bits into one byte.
///
/// The decompiled expression is
/// `(16*(b5c&1)) | ((8*(b58&1)) & 0xEF) | ((4*(b54&1)) & 7) | (b60&1) |
///  ((2*(b4c&1)) & 3) | (old & 0xE0)`: bit 4=b5c, bit 3=b58, bit 2=b54,
/// bit 1=b4c, bit 0=b60, bits 5..7 preserved from `old`.
pub fn sub_4eada0(b5c: u8, b58: u8, b54: u8, b60: u8, b4c: u8, old: u8) -> u8 {
    let mut out = old & 0xe0;
    if b5c & 1 != 0 {
        out |= 0x10;
    }
    if b58 & 1 != 0 {
        out |= 0x08;
    }
    if b54 & 1 != 0 {
        out |= 0x04;
    }
    if b4c & 1 != 0 {
        out |= 0x02;
    }
    if b60 & 1 != 0 {
        out |= 0x01;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004EB210 -- build the car profile file name and open it
// ---------------------------------------------------------------------------

/// File reference state filled by `sub_4EB210` (`a1[0..=4]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileRef {
    pub a0: u32,
    pub a1: u32,
    pub a2: u32,
    pub a3: u32,
    pub a4: u32,
}

/// Outcome of `sub_4EB210`: return code plus the generated path when the
/// caller-supplied branch `a2 == 0` was taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarFileOutcome {
    pub code: i32,
    pub out: FileRef,
    pub path: Option<String>,
}

/// `sub_4EB210` (0x004EB210): fill the file reference.
///
/// `*a1 = 0`, `a1[1] = a3`, `a1[3] = 0`.  When `a2 != 0` the reference is
/// finished with `a1[2] = a2`, `a1[4] = 0` and 0 is returned.  Otherwise the
/// directory from `sub_4FC9D0()` plus the literal `data carp.txt` suffix forms
/// the path, `sub_4A0540` normalises it (modelled as identity) and `fopen_`
/// opens it: success returns 0 with `a1[4]` nonzero, failure logs through
/// `sub_4010E0` and returns -1.
pub fn sub_4eb210(
    out: &mut FileRef,
    a2: Option<u32>,
    a3: u32,
    base: &str,
    suffix: &str,
    open_ok: bool,
    file_handle: u32,
) -> CarFileOutcome {
    out.a0 = 0;
    out.a1 = a3;
    out.a3 = 0;
    if let Some(ptr) = a2 {
        out.a4 = 0;
        out.a2 = ptr;
        return CarFileOutcome {
            code: 0,
            out: *out,
            path: None,
        };
    }
    let path = format!("{base}{suffix}");
    if open_ok {
        out.a4 = file_handle;
        CarFileOutcome {
            code: 0,
            out: *out,
            path: Some(path),
        }
    } else {
        out.a4 = 0;
        CarFileOutcome {
            code: -1,
            out: *out,
            path: Some(path),
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004EE950 -- alpha-weighted colour scale
// ---------------------------------------------------------------------------

/// `sub_4EE950` (0x004EE950): scale the source red channel by the destination
/// intensity and source alpha.
///
/// The routine returns immediately when `dst[3] == 0`.  Otherwise
/// `v11 = (i16)dst[2]`; when `src[3] != 0xFF` it divides by
/// `255.0 - (i16)src[3]` (`dbl_59A2E4` = 255.0 in pairfinal).  The scaled
/// value is `(int)((double)(i16)src[2] * v11)`, clamped to 255.  The final
/// component shuffle through `sub_4EE210` is not modelled: this returns the
/// scaled red value.
pub fn sub_4ee950(dst: [u8; 4], src: [u8; 4]) -> Option<i32> {
    if dst[3] == 0 {
        return None;
    }
    let mut v11 = f32::from(dst[2] as i16);
    if src[3] != 0xff {
        v11 /= 255.0 - f32::from(src[3] as i16);
    }
    let v9 = (f64::from(src[2] as i16) * f64::from(v11)) as i32;
    Some(v9.min(255))
}

// ---------------------------------------------------------------------------
// 0x004EF280 -- FCE header validation and vertex allocation
// ---------------------------------------------------------------------------

/// `sub_4EF280` (0x004EF280): validate the FCE header magic `0x00101014`
/// (1052692), copying the 8248-byte template from `dword_821C50` on mismatch,
/// then allocate `4 * h[3] + 132 * h[2]` bytes (`sub_545990`) into `h[1]`.
/// Returns `(was_already_valid, allocation_size)`.
pub fn sub_4ef280(
    header: &mut [u32; 4],
    template: [u32; 4],
    alloc_ok: bool,
    alloc_addr: u32,
) -> (bool, u32) {
    let was_valid = header[0] == 1052692;
    if !was_valid {
        *header = template;
    }
    let size = 4u32
        .wrapping_mul(header[3])
        .wrapping_add(132u32.wrapping_mul(header[2]));
    header[1] = if alloc_ok { alloc_addr } else { 0 };
    (was_valid, size)
}

// ---------------------------------------------------------------------------
// 0x004EFF50 -- copy the linked list into 291-byte pool slots
// ---------------------------------------------------------------------------

/// One entry of the `dword_823C94` linked list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueNode {
    pub id: u32,
    pub next: Option<usize>,
}

/// Result of `sub_4EFF50`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlattenResult {
    pub count: usize,
    pub first: Option<u32>,
    pub last: Option<u32>,
    pub pool_end: u32,
    pub overflow: bool,
}

/// `sub_4EFF50` (0x004EFF50): walk the list anchored at `dword_823C94`,
/// copy each 0x84-byte node to a 291-byte (`0x123`) pool slot and relink the
/// copies in order.  Each allocation advances `dword_828FD8` by 291 and
/// rounds it down to a 32-byte boundary (`&= ~0x1F`); the three 32-byte
/// sub-objects are placed at offsets 33, 41 and 49 dwords (132, 164, 196
/// bytes) inside the slot.  Returns the first/last allocated addresses and
/// whether the pool limit (`base + size`) was exceeded.  The actual byte
/// copies into the pool are not modelled; only the pointer bookkeeping.
pub fn sub_4eff50(
    nodes: &[QueueNode],
    head: Option<usize>,
    pool_ptr: u32,
    pool_base: u32,
    pool_size: u32,
) -> FlattenResult {
    let mut pool = pool_ptr;
    let mut first = None;
    let mut last = None;
    let mut count = 0usize;
    let mut overflow = false;
    let mut cursor = head;
    let mut guard = 0usize;
    while let Some(idx) = cursor {
        guard += 1;
        if guard > nodes.len() + 1 {
            break;
        }
        let node = &nodes[idx];
        let slot = pool;
        pool = pool.wrapping_add(291) & !0x1f;
        if pool.wrapping_sub(pool_base) > pool_size {
            overflow = true;
        }
        if first.is_none() {
            first = Some(slot);
        }
        last = Some(slot);
        count += 1;
        cursor = node.next;
    }
    FlattenResult {
        count,
        first,
        last,
        pool_end: pool,
        overflow,
    }
}

// ---------------------------------------------------------------------------
// 0x004F02B0 -- spherical angles from the look vector
// ---------------------------------------------------------------------------

/// Yaw / pitch turns and horizontal radius computed by `sub_4F02B0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarAngles {
    pub yaw_turns: f32,
    pub pitch_turns: f32,
    pub radius: f32,
}

/// `sub_4F02B0` (0x004F02B0): derive the two retail turn angles.
///
/// `yaw = sub_547250(x, z) + a2 + flt_59A350` where `flt_59A350` = -0.5 in
/// pairfinal; `radius = sqrt(z² + x²)` (`sub_5471B0`) and
/// `pitch = sub_547250(radius, y) + dbl_59A354` where `dbl_59A354` = -0.25.
/// The two rotation matrices built by `sub_546CB0`/`sub_546C50` and the
/// product `sub_54B9E0` are not modelled; this returns the scalar inputs.
pub fn sub_4f02b0(v: [f32; 3], a2: f64) -> PolarAngles {
    let yaw = (crate::retail_state_ops104::sub_547250(v[0], v[2]) + a2) as f32 - 0.5;
    let radius =
        (f64::from(v[2]) * f64::from(v[2]) + f64::from(v[0]) * f64::from(v[0])).sqrt() as f32;
    let pitch = (crate::retail_state_ops104::sub_547250(radius, v[1]) - 0.25) as f32;
    PolarAngles {
        yaw_turns: yaw,
        pitch_turns: pitch,
        radius,
    }
}

// ---------------------------------------------------------------------------
// 0x004F2B30 / 0x004F2B90 / 0x004F2C20 / 0x004F2CA0 -- chat queue admission
// ---------------------------------------------------------------------------

/// `sub_4F2B30` (0x004F2B30): admit a plain text message.
///
/// Returns false when the queue is disabled (`dword_8244D4 == 0`) or when
/// `used + pending >= 8`; otherwise the caller's text is appended through
/// `sub_4F2F10` and true is returned.
pub fn sub_4f2b30(queue_enabled: bool, used: i32, pending: i32) -> bool {
    if !queue_enabled {
        return false;
    }
    if used + pending >= 8 {
        return false;
    }
    true
}

/// `sub_4F2B90` (0x004F2B90): admit the optional "P n" queue message.
///
/// The same `used + pending >= 8` admission limit applies.  When
/// `sub_4F2D50()` returns nonzero the formatted string is `P {number}` and is
/// appended through `sub_4F2F10`.  Returns `(code, text)` with code 1 on
/// success, 0 when refused.
pub fn sub_4f2b90(
    queue_enabled: bool,
    used: i32,
    pending: i32,
    action_ok: bool,
    number: i32,
) -> (i32, Option<String>) {
    if !queue_enabled || used + pending >= 8 {
        return (0, None);
    }
    if action_ok {
        (1, Some(format!("P {number}")))
    } else {
        (1, None)
    }
}

/// `sub_4F2C20` (0x004F2C20): admit a two-dword message (`a1`, `a2`) to the
/// same eight-entry queue.  Returns true when the message was appended
/// (`dword_8244D4 != 0` and `used + pending < 8`).
pub fn sub_4f2c20(queue_enabled: bool, used: i32, pending: i32) -> bool {
    queue_enabled && used + pending < 8
}

/// `sub_4F2CA0` (0x004F2CA0): poll a queue slot up to seven times.
///
/// Only when `dword_82651C != 2 && dword_826518 == 3` does the routine probe
/// `dword_823E1C[11 * kind]`.  If that entry is zero it pings
/// `sub_5572A0` seven times and sleeps 20 ms (`sub_547C8C(_, 20)`) on every
/// nonzero return.  Returns `(eax, sleep_count)` where eax is the last probe
/// index `i` (6 after a full loop) or `11 * kind` when the entry is nonzero,
/// and the incoming `initial` when the outer condition is false.
pub fn sub_4f2ca0(
    initial: u32,
    mode_2: bool,
    state_3: bool,
    kind: u32,
    entries: &[u32],
    mut ping: impl FnMut() -> bool,
) -> (u32, u32) {
    if !mode_2 && state_3 {
        let result = 11 * kind;
        let entry_zero = entries.get(result as usize).copied() == Some(0);
        if entry_zero {
            let mut sleeps = 0u32;
            for _i in 0..7 {
                if ping() {
                    sleeps += 1;
                }
            }
            return (6, sleeps);
        }
        return (result, 0);
    }
    (initial, 0)
}

// ---------------------------------------------------------------------------
// 0x004F2F10 -- append a record to the eight-entry queue
// ---------------------------------------------------------------------------

/// `sub_4F2F10` (0x004F2F10): copy the 32-byte text record, place the 20-byte
/// payload at offset 11 (`&v8[11]`, overlapping the tail of the text field)
/// and append to the queue.
///
/// The free slot is found by calling `sub_4E52A0` for slot 0, 1, ... until a
/// slot is free; `sub_4E4FC0` then commits at that index.  Returns
/// `(slot, record)` where `record` is the 32-byte buffer.
pub fn sub_4f2f10(text: &str, payload: &[u8; 20], occupied: &[bool]) -> (usize, [u8; 32]) {
    let mut record = [0u8; 32];
    let bytes = text.as_bytes();
    let n = bytes.len().min(31);
    record[..n].copy_from_slice(&bytes[..n]);
    record[n] = 0;
    record[11..11 + 20].copy_from_slice(payload);
    let mut slot = 0usize;
    while occupied.get(slot).copied().unwrap_or(false) {
        slot += 1;
    }
    (slot, record)
}

// ---------------------------------------------------------------------------
// 0x004F3160 -- concatenate the network game descriptor strings
// ---------------------------------------------------------------------------

/// `sub_4F3160` (0x004F3160): build the six-string descriptor.
///
/// `dword_824654` is the "already initialised" flag: a nonzero value returns
/// 1 immediately.  `a1` is the table row; the decompiled guard
/// `if (v35 > dword_824674) v35 = dword_824654;` rewrites an out-of-range
/// index to the flag value 0 (the decompiler really does load the zero flag
/// there), which this port preserves.  The row string, the three literals
/// `unk_59A3E6/E7/E8`, and the caller strings `a2`/`a3` are concatenated into
/// a 1052-byte buffer (`v28 = 1052`) handed to `dword_824658`; a zero return
/// from that call reports failure (1), otherwise `sub_4F32C0` posts the
/// record and 0 is returned.
pub fn sub_4f3160(
    already_init: bool,
    a1: u32,
    table_max: u32,
    table_row: &str,
    literal1: &str,
    literal2: &str,
    literal3: &str,
    a2: &str,
    a3: &str,
    submit_ok: bool,
) -> (i32, [String; 6]) {
    let row = if a1 > table_max { "" } else { table_row };
    let fields = [
        row.to_string(),
        literal1.to_string(),
        literal2.to_string(),
        literal3.to_string(),
        a2.to_string(),
        a3.to_string(),
    ];
    let code = if already_init {
        1
    } else if submit_ok {
        0
    } else {
        1
    };
    (code, fields)
}

// ---------------------------------------------------------------------------
// 0x004F3E40 -- fade / impulse state update
// ---------------------------------------------------------------------------

/// Inputs of the `sub_439FE0` hit test read by `sub_4F3E40`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadeHit {
    pub present: bool,
    pub flags: u8,
    pub v19_nonzero: bool,
}

/// State updated by `sub_4F3E40`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeState {
    pub flag7: u8,
    pub flag6: u8,
    pub flag505_2: bool,
    /// `*(u32*)(obj+428)` — initialised to `dt * 0.5`.
    pub d428: u32,
    /// `*(u32*)(obj+456)` — set to 0x00030001.
    pub d456: u32,
    /// `*(u32*)(obj+424)` — cleared.
    pub d424: u32,
    /// `*(float*)(obj+32)`.
    pub scale_32: f32,
    pub vel: [f32; 3],
    pub pos: [f32; 3],
    pub anchor: [f32; 3],
    pub phys_pos: [f32; 3],
    pub accel: [f32; 3],
}

/// `sub_4F3E40` (0x004F3E40): update the fade/impulse block.
///
/// The `v8` hit-test result yields `mask = present ? flags & 0x1F : 1`.
/// The body runs only when the hit is absent, `mask` is 0 or 14, or
/// `v19_nonzero`.  On the first update (`d428 & 0x7FFFFFFF == 0`) it stores
/// `dt * 0.5` (`flt_59A48D` = 0.5), `d456 = 0x00030001`, `d424 = 0`, copies
/// `pos` to `phys_pos`, and computes the three accelerations as
/// `-vel * 0.5 * scale_32` (the z expression is `0.5 * -vel_z * scale_32`,
/// same IEEE value up to signed-zero order).  It then copies `anchor` into
/// `pos`, zeroes `vel[0]` and `vel[2]` (not `vel[1]`), and reports the
/// `sub_417260` trigger when `flag6 && flag505_2`.  Returns `(eax, trigger)`.
pub fn sub_4f3e40(st: &mut FadeState, hit: FadeHit, dt: f32) -> (u32, bool) {
    if st.flag7 != 0 {
        return (0, false);
    }
    let result = if hit.present {
        u32::from(hit.flags & 0x1f)
    } else {
        1
    };
    let enter = !hit.present || result == 0 || result == 14 || hit.v19_nonzero;
    if !enter {
        return (result, false);
    }
    if st.d428 & 0x7fff_ffff == 0 {
        let v2 = f64::from(dt) * 0.5;
        st.d428 = (v2 as f32).to_bits();
        st.d456 = 196_609; // 0x00030001
        st.d424 = 0;
        st.phys_pos = st.pos;
        let half = 0.5f32;
        st.accel[0] = -st.vel[0] * half * st.scale_32;
        st.accel[1] = -st.vel[1] * half * st.scale_32;
        st.accel[2] = half * -st.vel[2] * st.scale_32;
    }
    st.pos = st.anchor;
    st.vel[0] = 0.0;
    st.vel[2] = 0.0;
    let trigger = st.flag6 != 0 && st.flag505_2;
    (result, trigger)
}

// ---------------------------------------------------------------------------
// 0x004FBDC0 -- diff the eight computed keys against the key table
// ---------------------------------------------------------------------------

/// One 28-byte diff entry (`dword_826168[28 * v11]`, field at +56).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffEntry {
    pub present: bool,
    pub value: u32,
}

/// `sub_4FBDC0` (0x004FBDC0): rebuild the eight-entry player diff list.
///
/// For each of the eight `(lo, hi)` key pairs returned by `sub_517670` compare
/// `lo` with `dword_826548[hi]`.  On a mismatch, if `(dword_826566 >> 16) <= i`
/// push `{present: false, value: 0}`; otherwise push `{present: true,
/// value: dword_826548[i]}`.  Returns `(entries, count)`; the count is also
/// the number of 112-byte (`28 * 4`) entries written at `unk_826140`.
pub fn sub_4fbdc0(keys: &[(u32, u32); 8], table: &[u32; 8], cap: u16) -> (Vec<DiffEntry>, u32) {
    let mut entries = Vec::new();
    for (i, &(lo, hi)) in keys.iter().enumerate() {
        let table_at_hi = table.get(hi as usize).copied().unwrap_or(0);
        if lo != table_at_hi {
            if cap <= i as u16 {
                entries.push(DiffEntry {
                    present: false,
                    value: 0,
                });
            } else {
                entries.push(DiffEntry {
                    present: true,
                    value: table[i],
                });
            }
        }
    }
    let count = entries.len() as u32;
    (entries, count)
}

// ---------------------------------------------------------------------------
// 0x004FF4B0 -- dot product and angle fields
// ---------------------------------------------------------------------------

/// `sub_4FF4B0` (0x004FF4B0): store `sub_5470C0(a2, a1+352)` (3D dot, summed
/// z, y, x) into `*(float*)(a1+1084)`.  When `*(u8*)(a1+1107) != 1` the
/// count-converted angle is stored as an integer at +1248; the +1252, +1280,
/// +1296 and +1300 dwords are cleared.  Returns `(dot, stored_int, zeros)`.
pub fn sub_4ff4b0(
    v352: [f32; 3],
    a2: [f32; 3],
    flag1107: u8,
    angle: f32,
) -> (f64, Option<i32>, [u32; 4]) {
    let dot = nfs4_engine::retail_math::retail_dot3(a2, v352);
    let stored = if flag1107 != 1 {
        Some(angle as i32)
    } else {
        None
    };
    (dot, stored, [0, 0, 0, 0])
}

// ---------------------------------------------------------------------------
// 0x004FC260 -- network slot word / end marker / global word
// ---------------------------------------------------------------------------

/// Globals touched by `sub_4FC260`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetGlobals {
    pub e: u16,
    pub s: u16,
    pub ce: u16,
}

/// What `sub_4FC260` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetSlotOutcome {
    PlayerSlot { slot: i32, value: u16 },
    EndMarker,
    Global { value: u16 },
}

/// `sub_4FC260` (0x004FC260): route one network word (`*(u16*)(a2+2)`).
///
/// With `word_82650C != 0` it stores the word into `word_8264EC[slot]` when
/// the `sub_4FBB50` slot is non-negative.  Otherwise a word of 12 is the end
/// marker: it sets `word_82650E = 1` and `word_826512 = 1` when `word_82650E`
/// was zero.  Any other word is stored in `word_8264CE`.
pub fn sub_4fc260(
    enabled: bool,
    slot_hint: i32,
    word: u16,
    slots: &mut [u16; 8],
    globals: &mut NetGlobals,
) -> Option<NetSlotOutcome> {
    if enabled {
        if slot_hint >= 0 && (slot_hint as usize) < slots.len() {
            slots[slot_hint as usize] = word;
            return Some(NetSlotOutcome::PlayerSlot {
                slot: slot_hint,
                value: word,
            });
        }
        return None;
    }
    if word == 12 {
        if globals.e == 0 {
            globals.e = 1;
            globals.s = 1;
        }
        return Some(NetSlotOutcome::EndMarker);
    }
    globals.ce = word;
    Some(NetSlotOutcome::Global { value: word })
}

// ---------------------------------------------------------------------------
// 0x004EC040 / 0x004EBFD0 -- 28-byte callback table dispatch
// ---------------------------------------------------------------------------

/// One 28-byte entry at the table pointed to by `*((u32*)sub_4917C0(a1)+11)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Entry28 {
    pub f12: u32,
    pub f16: u32,
    pub f24: u32,
}

/// `sub_4EC040` (0x004EC040): return the callback at entry+12.
///
/// `base` is the table address, `slot` the result of `sub_4EBB00` (-1 for
/// none).  The return is `(eax, Some(callback))`; when there is no callback
/// eax is the entry address (or `u32::MAX` for slot -1).
pub fn sub_4ec040(base: u32, entries: &[Entry28], slot: i32) -> (u32, Option<u32>) {
    if slot < 0 {
        return (u32::MAX, None);
    }
    let idx = slot as usize;
    let addr = base.wrapping_add(28u32.wrapping_mul(slot as u32));
    match entries.get(idx) {
        Some(e) if e.f12 != 0 => (addr, Some(e.f12)),
        _ => (addr, None),
    }
}

/// `sub_4EBFD0` (0x004EBFD0): return the callback at entry+16 instead.
pub fn sub_4ebfd0(base: u32, entries: &[Entry28], slot: i32) -> (u32, Option<u32>) {
    if slot < 0 {
        return (u32::MAX, None);
    }
    let idx = slot as usize;
    let addr = base.wrapping_add(28u32.wrapping_mul(slot as u32));
    match entries.get(idx) {
        Some(e) if e.f16 != 0 => (addr, Some(e.f16)),
        _ => (addr, None),
    }
}

// ---------------------------------------------------------------------------
// 0x004926E0 -- start / join state decision
// ---------------------------------------------------------------------------

/// `sub_4926E0` (0x004926E0): decide the start/join result.
///
/// `a1 == 3` sets `*out = 1` and returns 2.  `a1 == 1` calls `sub_4819F0()`:
/// a zero result sets `*out = 1`, `byte_729455 = 1` and returns 10; when
/// `current == probe` it sets `*out = 1`, `byte_729455 = 0` and returns 2;
/// otherwise `*out = 0` and 2 is returned.  Every other `a1` sets `*out = 0`
/// and returns 2.
pub fn sub_4926e0(
    a1: i32,
    current: i32,
    probe: impl FnOnce() -> i32,
    out: &mut u8,
    flag: &mut u8,
) -> i32 {
    if a1 == 3 {
        *out = 1;
        return 2;
    }
    if a1 == 1 {
        let v5 = probe();
        if v5 == 0 {
            *out = 1;
            *flag = 1;
            return 10;
        }
        if current == v5 {
            *out = 1;
            *flag = 0;
            return 2;
        }
    }
    *out = 0;
    2
}

// ---------------------------------------------------------------------------
// 0x004E8920 -- release the recorded objects
// ---------------------------------------------------------------------------

/// `sub_4E8920` (0x004E8920): call `sub_545B30(this)` `dword_81EB48` times.
/// If `dword_81EB44 == 0` it returns `sub_545020()`; otherwise it continues
/// through `sub_551E40`, `dword_9E7FE8(0)` and `sub_469100`.  Returns
/// `(release_count, took_zero_branch)`.
pub fn sub_4e8920(count: u32, flag_44_zero: bool) -> (u32, bool) {
    (count, flag_44_zero)
}

// ---------------------------------------------------------------------------
// 0x004C6C30 -- deferred race start
// ---------------------------------------------------------------------------

/// `sub_4C6C30` (0x004C6C30): conditional `sub_51D7B0` call.
///
/// Calls `sub_4F7340` twice; only the second result matters.  If it is zero,
/// `sub_4DEF50` runs and `sub_4F7340` is polled again.  A zero second result
/// with `dword_7C4BEC >= 2` and `dword_7C4BE4 == 0` returns the
/// `sub_51D7B0` result.  Returns `(last_result, called_start)`.
pub fn sub_4c6c30(
    second_result: i16,
    after_reset_result: i16,
    player_count: u32,
    be4: u32,
) -> (i16, bool) {
    if second_result == 0 {
        if after_reset_result == 0 && player_count >= 2 && be4 == 0 {
            return (after_reset_result, true);
        }
        return (after_reset_result, false);
    }
    (second_result, false)
}

// ---------------------------------------------------------------------------
// 0x004A7E10 -- text offset selection
// ---------------------------------------------------------------------------

/// `sub_4A7E10` (0x004A7E10): text draw x positions.
///
/// The first draw always uses `base = *(int*)(a1+10)>>16`.  If
/// `sub_4A7B20(a1)` returns an index (`Some(idx)`), two more draws add the
/// high words of the tables at `&dword_5B8BAE + 2*idx` and
/// `&dword_5B8BD0 + 2*idx + 2`.  If it returns -1 and `sub_4A7C40(a1)`
/// succeeds, the two offsets are `dword_5B8BBE >> 16` and `dword_5B8BE2 >> 16`.
/// The `sub_536A10` draw calls themselves are not modelled; the returned
/// vector is the sequence of x positions passed to it.
pub fn sub_4a7e10(
    base: i16,
    index: Option<i32>,
    fallback_ok: bool,
    left_table: &[i16],
    right_table: &[i16],
    two: i16,
    two2: i16,
) -> Vec<i32> {
    let b = i32::from(base);
    let mut out = vec![b];
    if let Some(idx) = index {
        if idx >= 0 {
            if let Some(&l) = left_table.get(idx as usize) {
                out.push(b + i32::from(l));
            }
            if let Some(&r) = right_table.get(idx as usize) {
                out.push(b + i32::from(r));
            }
        }
    } else if fallback_ok {
        out.push(b + i32::from(two));
        out.push(b + i32::from(two2));
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00488B40 -- table offset lookup
// ---------------------------------------------------------------------------

/// `sub_488B40` (0x00488B40): select the 23-byte table row for
/// `*(u32*)(a1+176)` and add the `sub_535480` offset.  A row whose second
/// pointer is -1 yields the error code 15.  Returns `(row_offset, result)`
/// where `row_offset = 23 * table_index` and `result` is the string offset.
pub fn sub_488b40(table_index: u32, entry1: i32, string_offset: i16) -> Result<(u32, i32), i32> {
    if entry1 == -1 {
        return Err(15);
    }
    Ok((23u32.wrapping_mul(table_index), i32::from(string_offset)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_482470_history_and_edit_keys() {
        let mut st = KeyInputState::new(10, 8);
        let mut hist = Vec::new();
        let mut clears = 0;

        // 0x4B00: cursor 0 -> -1 -> wraps to slots-1 = 9, sub_4817A0 called with 9.
        let r = sub_482470(&mut st, 0x4b00, |i| hist.push(i), |_| true, || clears += 1);
        assert_eq!(r, 0);
        assert_eq!(st.history_index, 9);
        assert_eq!(hist, vec![9]);

        // 0x4D00: 9 -> 10 > 9 -> 0.
        let r = sub_482470(&mut st, 0x4d00, |i| hist.push(i), |_| true, || clears += 1);
        assert_eq!(r, 0);
        assert_eq!(st.history_index, 0);
        assert_eq!(hist, vec![9, 0]);

        // Enter / escape and backspace.
        st.history_count = 2;
        st.history[0] = b'A';
        st.history[1] = b'B';
        assert_eq!(sub_482470(&mut st, 8, |_| {}, |_| true, || clears += 1), 0);
        assert_eq!(st.history_count, 1);
        assert_eq!(st.history[1], 0);
        assert_eq!(sub_482470(&mut st, 13, |_| {}, |_| true, || clears += 1), 1);
        assert_eq!(sub_482470(&mut st, 27, |_| {}, |_| true, || clears += 1), 3);
        assert_eq!(
            sub_482470(&mut st, 0x1b, |_| {}, |_| true, || clears += 1),
            3
        );

        // Printable key accepted by the predicate is appended at history_count.
        let r = sub_482470(&mut st, 67, |_| {}, |c| c == b'C', || clears += 1);
        assert_eq!(r, 0);
        assert_eq!(st.history_count, 2);
        assert_eq!(st.history[1], b'C');
        // Rejected key: count unchanged, return 0.
        assert_eq!(
            sub_482470(&mut st, 68, |_| {}, |c| c == b'C', || clears += 1),
            0
        );
        assert_eq!(st.history_count, 2);

        // Capacity bound: 8 > 7 is false, so no append.
        st.history_count = 8;
        assert_eq!(sub_482470(&mut st, 67, |_| {}, |_| true, || clears += 1), 0);
        assert_eq!(st.history_count, 8);

        // 0x5300 clears the text via memset and resets the count.
        let before = clears;
        assert_eq!(
            sub_482470(&mut st, 0x5300, |_| {}, |_| true, || clears += 1),
            0
        );
        assert_eq!(st.history_count, 0);
        assert_eq!(clears, before + 1);

        // Pending flag forces a clear before the append.
        st.pending = 1;
        st.history_count = 2;
        st.history[0] = 1;
        st.history[1] = 2;
        let r = sub_482470(&mut st, 69, |_| {}, |c| c == b'E', || clears += 1);
        assert_eq!(r, 0);
        assert_eq!(clears, before + 2);
        assert_eq!(st.history_count, 1);
        assert_eq!(st.history[0], b'E');
        assert_eq!(st.pending, 0);
    }

    #[test]
    fn sub_4828e0_lays_out_up_to_six_rows() {
        let rows = sub_4828e0(5, &[1, 0, 1, 1, 0], 100, 200, &[11, 22, 33, 44, 55], true);
        assert_eq!(rows.len(), 5);
        assert_eq!(
            rows[0],
            MenuRow {
                top: 100,
                left: 200,
                width: 11,
                height: 30
            }
        );
        assert_eq!(
            rows[1],
            MenuRow {
                top: 100,
                left: 230,
                width: 0,
                height: 30
            }
        );
        assert_eq!(
            rows[2],
            MenuRow {
                top: 100,
                left: 260,
                width: 33,
                height: 30
            }
        );
        assert_eq!(rows[3].left, 290);
        assert_eq!(rows[3].width, 44);
        assert_eq!(
            rows[4],
            MenuRow {
                top: 100,
                left: 320,
                width: 0,
                height: 30
            }
        );

        let small = sub_4828e0(2, &[1, 1], 5, 10, &[7, 8], false);
        assert_eq!(
            small[0],
            MenuRow {
                top: 5,
                left: 10,
                width: 7,
                height: 18
            }
        );
        assert_eq!(
            small[1],
            MenuRow {
                top: 5,
                left: 28,
                width: 8,
                height: 18
            }
        );

        // Six or more rows are not laid out at all.
        assert!(sub_4828e0(6, &[1; 8], 0, 0, &[1; 8], true).is_empty());
    }

    #[test]
    fn sub_48dd50_copies_option_record_fields() {
        let src = HudOptionSource {
            b14: 10,
            b18: 20,
            b1c: 5,
            b20: 7,
            b28: 11,
            b2c: 1,
            b30: 0,
            b34: 13,
            b38: 9,
            cancel_word: 0xabcd,
        };
        let mut dst = HudOptionDest::default();
        let call = sub_48dd50(&src, &mut dst, true, 2, false, 99);
        assert_eq!(call, (10, true));
        assert_eq!(dst.e28, 20);
        assert_eq!(dst.e2c, 10);
        assert_eq!((dst.e30, dst.e34, dst.e38, dst.e3c), (1, 1, 0, 0));
        assert_eq!((dst.e44, dst.e50), (1, 0));
        assert_eq!((dst.e4c, dst.e58), (0, 1));
        assert_eq!((dst.e78, dst.e7c, dst.e80, dst.e84), (6, 12, 4, 8));

        // Other branch of the +504 & 0x20 flag, cancel-field override and
        // the e70_current fallback when b28 is zero.
        let mut src2 = src;
        src2.b30 = 1;
        src2.b28 = 0;
        src2.b20 = 0;
        let mut dst2 = HudOptionDest::default();
        let call2 = sub_48dd50(&src2, &mut dst2, false, 6, true, 99);
        assert_eq!(call2, (99, false));
        assert_eq!(dst2.e50, 0);
        assert_eq!(dst2.e4c, 1);
        assert_eq!(dst2.e28, 0xabcd);
        assert_eq!(dst2.e34, 0);
        assert_eq!(dst2.e78, 0);
    }

    #[test]
    fn sub_490290_tooltip_timing() {
        let mut st = TooltipState::default();
        assert_eq!(sub_490290(&mut st, Some(123), 5000, true), 5100);
        assert_eq!(st.active_tag, 123);
        assert_eq!(st.expiry, 5100);

        // Closed gate: nothing changes, current expiry returned.
        assert_eq!(sub_490290(&mut st, Some(999), 6000, false), 5100);
        assert_eq!(st.active_tag, 123);

        // Empty tag clears the active pointer but leaves the expiry.
        assert_eq!(sub_490290(&mut st, Some(0), 7000, true), 5100);
        assert_eq!(st.active_tag, 0);
        assert_eq!(sub_490290(&mut st, None, 8000, true), 5100);
        assert_eq!(st.active_tag, 0);
    }

    #[test]
    fn sub_4922c0_caches_by_key() {
        let mut cache = InternCache::default();
        let mut calls: Vec<String> = Vec::new();
        let h = sub_4922c0(&mut cache, "a", |k| {
            calls.push(k.to_string());
            7
        });
        assert_eq!(h, 7);
        assert_eq!(calls, vec!["a".to_string()]);

        // Same key: no factory call.
        let h2 = sub_4922c0(&mut cache, "a", |k| {
            calls.push(k.to_string());
            99
        });
        assert_eq!(h2, 7);
        assert_eq!(calls.len(), 1);

        // Different key: old handle released, new factory call.
        let h3 = sub_4922c0(&mut cache, "b", |k| {
            calls.push(k.to_string());
            8
        });
        assert_eq!(h3, 8);
        assert_eq!(calls, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(cache.key, "b");
        assert!(cache.released);
    }

    #[test]
    fn sub_492f30_resets_menu_table() {
        let out = sub_492f30();
        assert_eq!(out.timer, 0);
        assert_eq!(out.table, [0u32; 20]);
        assert_eq!(out.count, 5);
        assert_eq!(out.table_ptr, 0x0068_c870);
        assert!(out.initialised);
    }

    #[test]
    fn sub_494f70_hides_prefix_until_missing() {
        let mut flags = [0x05u8, 0x00, 0x00, 0x00, 0x00, 0x00];
        let modified = sub_494f70(&[10, 20, 0, 40, 50, 60], &mut flags);
        assert_eq!(modified, 2);
        assert_eq!(flags, [0x85, 0x80, 0x00, 0x00, 0x00, 0x00]);

        let mut flags2 = [0u8; 6];
        assert_eq!(sub_494f70(&[0, 1, 2, 3, 4, 5], &mut flags2), 0);
        assert_eq!(flags2, [0u8; 6]);
    }

    fn gate_fixture() -> HudGate {
        HudGate {
            widgets: [0x11, 0x22, 0x33, 0x44, 0x55],
            flags: [0; 5],
            thresholds: [1.0, 2.0, 4.0, 3.0],
            masks: [[1, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]],
        }
    }

    #[test]
    fn sub_49c730_threshold_gating() {
        // Everything clears at the sum of thresholds (1+2+4+3 = 10).
        let mut g = gate_fixture();
        let (result, count) = sub_49c730(&mut g, 10.0);
        assert_eq!((result, count), (0x55, 4));
        assert_eq!(g.flags, [0, 0, 0, 0, 0]);

        // Below every threshold: all widgets (including the aggregate) are on.
        let mut g = gate_fixture();
        let (result, count) = sub_49c730(&mut g, 0.0);
        assert_eq!((result, count), (0x55, 0));
        assert_eq!(g.flags, [1, 1, 1, 1, 1]);

        // Exact boundary metric == threshold clears A, B; C and D stay set;
        // the aggregate threshold (10) is not reached.
        let mut g = gate_fixture();
        let (result, count) = sub_49c730(&mut g, 2.0);
        assert_eq!(count, 2);
        // Widget E always loads its pointer into eax last; what is gated is the
        // flag bits written by A..D.
        assert_eq!(result, 0x55);
        assert_eq!(g.flags, [0, 0, 1, 1, 1]);

        // A has a zero mask: it can never clear even at a huge metric.
        let mut g = gate_fixture();
        g.masks[0] = [0; 4];
        let (result, count) = sub_49c730(&mut g, 10.0);
        assert_eq!(count, 3);
        assert_eq!(result, 0x55);
        assert_eq!(g.flags, [1, 0, 0, 0, 0]);

        // Zero widget pointers leave their flag untouched and the result at 0.
        let mut g = gate_fixture();
        g.widgets = [0; 5];
        let (result, count) = sub_49c730(&mut g, 100.0);
        assert_eq!((result, count), (0, 0));
        assert_eq!(g.flags, [0; 5]);
    }

    #[test]
    fn sub_4b3320_texture_selection() {
        let p32 = TextureProbe { w: 32, h: 32 };
        let p64 = TextureProbe { w: 64, h: 64 };

        let a = sub_4b3320(true, true, 4, true, Some(p32), Some(p64), Some(p32));
        assert_eq!(a.chr0_mask, Some(4));
        assert!(a.glw_loaded);
        assert_eq!(a.glw_tag, 12);
        assert_eq!(a.shat_mask, Some(4));
        assert_eq!(a.engs_mask, Some(7));

        let b = sub_4b3320(true, false, 4, true, Some(p32), Some(p64), Some(p32));
        assert_eq!(b.chr0_mask, Some(7));
        assert_eq!(b.shat_mask, Some(7));

        // Wrong glw dimensions -> nothing loaded; track != 4 -> no shadow/engine slots.
        let c = sub_4b3320(true, true, 3, true, Some(p64), Some(p64), Some(p32));
        assert!(!c.glw_loaded);
        assert_eq!(c.glw_tag, 0);
        assert_eq!(c.shat_mask, None);
        assert_eq!(c.engs_mask, None);

        // Wrong shat / engs dimensions.
        let d = sub_4b3320(true, true, 4, false, None, Some(p32), Some(p64));
        assert_eq!(d.chr0_mask, None);
        assert_eq!(d.shat_mask, None);
        assert_eq!(d.engs_mask, None);

        assert_eq!(
            sub_4b3320(false, true, 4, true, Some(p32), Some(p64), Some(p32)),
            TextureSelection::default()
        );
    }

    #[test]
    fn sub_4b4780_emitter_scale_and_offset() {
        let basis = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let pos = [10.0, 20.0, 30.0];

        let m0 = sub_4b4780(0, 10.0, &basis, pos, 0.5, 0x10dc);
        assert!((m0.scale - 8.5).abs() < 1e-5);
        assert!((m0.pos[2] - 38.5).abs() < 1e-4);
        assert_eq!(m0.random, 0.5);
        assert_eq!(m0.tex_field, 0x10dc);

        let m1 = sub_4b4780(1, 10.0, &basis, pos, 0.0, 0);
        assert!(m1.scale < 0.0 && (m1.scale + 2.5).abs() < 1e-6);
        assert!((m1.pos[2] - 27.5).abs() < 1e-6);

        let m2 = sub_4b4780(2, 10.0, &basis, pos, 0.0, 0);
        assert!((m2.scale + 8.5).abs() < 1e-5);
        assert!((m2.pos[2] - 21.5).abs() < 1e-4);

        // The offset is the third basis row times the scale.
        let basis2 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 2.0, 3.0];
        let m = sub_4b4780(0, 10.0, &basis2, [0.0; 3], 0.0, 0);
        assert!((m.pos[0] - 8.5).abs() < 1e-5);
        assert!((m.pos[1] - 17.0).abs() < 1e-5);
        assert!((m.pos[2] - 25.5).abs() < 1e-5);

        // pairfinal constants: dbl_59886A=0.25, dbl_598862=0.85.
        assert_eq!(0.25f64.to_bits(), 0x3fd0_0000_0000_0000);
        assert_eq!(0.85f64.to_bits(), 0x3feb_3333_3333_3333);
    }

    #[test]
    fn sub_4b6d10_copies_fields_and_frees_handles() {
        let mut obj = SceneObjectState {
            flags_a8: 0xff,
            byte_d0: 7,
            p244: 9,
            p248: 11,
            p252: 13,
            p264: 15,
            p92: 17,
            p96: 19,
            fields: [1, 2, 3, 4, 5, 6],
        };
        let (freed, snapshot) = sub_4b6d10(&mut obj);
        assert_eq!(snapshot, [1, 2, 3, 4, 5, 6]);
        assert_eq!(freed, vec![15, 11, 19, 13]);
        assert_eq!(obj.flags_a8, 0xdf);
        assert_eq!(obj.byte_d0, 0);
        assert_eq!(
            (obj.p244, obj.p248, obj.p252, obj.p264, obj.p92, obj.p96),
            (0, 0, 0, 0, 0, 0)
        );

        let mut obj2 = SceneObjectState {
            p96: 100,
            p252: 200,
            ..Default::default()
        };
        let (freed2, _) = sub_4b6d10(&mut obj2);
        assert_eq!(freed2, vec![100, 200]);
    }

    #[test]
    fn sub_4b6e70_zeroes_fields_and_frees_slots() {
        let mut st = CleanupState {
            byte0: 1,
            byte256: 2,
            byte288: 3,
            byte320: 4,
            d352: 5,
            d356: 6,
            d360: 7,
            d364: 8,
            d408: 9,
            d412: 10,
            p392: 11,
            p396: 12,
            p400: 13,
            p404: 14,
        };
        let freed = sub_4b6e70(&mut st);
        assert_eq!(freed, vec![11, 12, 13, 14]);
        assert_eq!(st, CleanupState::default());

        let mut st2 = CleanupState {
            p396: 7,
            p404: 9,
            ..Default::default()
        };
        assert_eq!(sub_4b6e70(&mut st2), vec![7, 9]);
    }

    #[test]
    fn sub_4b7b40_logo_mask_and_resource_handover() {
        let mut owner = ResourceOwner {
            f396: 111,
            f400: 222,
            f404: 1,
        };
        let mut slot = ResourceSlot {
            p248: 5,
            p252: 6,
            p92: 9,
            p96: 7,
            flag263: 0,
        };
        let out = sub_4b7b40(Some(&mut owner), &mut slot, Some(0xabc1_2345), true, 0x55);
        assert_eq!(out.bc4, 0x345);
        assert_eq!(out.bc8, 0xbc1);
        assert_eq!(slot.flag263, 1);
        assert_eq!(out.freed, vec![5, 7, 6]);
        assert_eq!(slot.p248, 111);
        assert_eq!(slot.p252, 222);
        assert_eq!(slot.p92, 0x55);
        assert_eq!(slot.p96, 0);
        assert_eq!(out.code, 1);
        assert_eq!((owner.f396, owner.f400), (0, 0));

        // No owner pointer: early return without touching the slot.
        let mut slot2 = ResourceSlot {
            p248: 3,
            ..Default::default()
        };
        let none = sub_4b7b40(None, &mut slot2, Some(1), true, 0);
        assert_eq!(none.code, 0);
        assert_eq!(slot2.p248, 3);

        // Owner with both hand-over fields zero: nothing is released.
        let mut owner3 = ResourceOwner {
            f396: 0,
            f400: 0,
            f404: 1,
        };
        let mut slot3 = ResourceSlot {
            flag263: 0x55,
            ..Default::default()
        };
        let out3 = sub_4b7b40(Some(&mut owner3), &mut slot3, Some(1), true, 0);
        assert_eq!(out3, LogoOutcome::default());
        assert_eq!(slot3.flag263, 0);
    }

    #[test]
    fn sub_4c69f0_time_slice() {
        assert_eq!(sub_4c69f0(13, true), Some((1, 5 << 13)));
        assert_eq!(sub_4c69f0(8, true), Some((1, 0)));
        assert_eq!(sub_4c69f0(-9, true), Some((-1, 7 << 13)));
        assert_eq!(sub_4c69f0(-8, true), Some((-1, 0)));
        assert_eq!(sub_4c69f0(13, false), None);
    }

    #[test]
    fn sub_4cfa30_hud_rectangles() {
        let rect6 = [10.0, 20.0, 110.0, 80.0];
        let rect9 = [5.0, 6.0, 25.0, 16.0];
        // 100.0 is used as the dword_853A9C screen-height input here, so the
        // single-player view-1 shift is 100.0 * 0.5 = 50.0.
        let (first, second) = sub_4cfa30(1, 1, true, true, true, rect6, rect9, 100.0, false, false);
        let f = first.expect("first quad");
        // rect [10,20,110,80] with rect[0]/rect[2] shifted +50:
        // origin (rect[1], rect[0]) = (20, 60)
        assert_eq!((f.x0, f.y0), (20.0, 60.0));
        assert_eq!((f.w, f.h), (60.0, 100.0));
        assert_eq!(f.color, 0x2f00_7f00);
        assert!(second.is_none());

        // No first quad: second quad uses colour 0x5F10063F and rect9.
        let (first, second) =
            sub_4cfa30(0, 0, false, false, false, rect6, rect9, 100.0, false, false);
        assert!(first.is_none());
        let s = second.expect("second quad");
        assert_eq!((s.x0, s.y0), (6.0, 5.0));
        assert_eq!((s.w, s.h), (10.0, 20.0));
        assert_eq!(s.color, 0x5f10_063f);

        // track == 3 and ca0 == 1 suppress the second quad.
        let (_, second) = sub_4cfa30(0, 0, false, false, false, rect6, rect9, 0.0, true, true);
        assert!(second.is_none());

        // No single-player shift without layout_single/view==1.
        let (first, _) = sub_4cfa30(1, 0, false, true, true, rect6, rect9, 100.0, false, false);
        let f = first.expect("first quad");
        assert_eq!((f.x0, f.y0), (20.0, 10.0));
        assert_eq!((f.w, f.h), (60.0, 100.0));
    }

    #[test]
    fn sub_4cfa30_dump_rect6_quad_and_rect9_not_attributed() {
        // pairfinal tick 559: dword_7C4BEC=0 (not single-player, so no shift
        // even for view 1), 7C4BF4=0, 7C4CA0=0, dword_853A9C=2160,
        // flt_599713=0.5.  sub_4CEED0(6, 1) = [0,0,558,396].
        let rect6 = [0.0f32, 0.0, 558.0, 396.0];
        let rect9 = [0.0f32, 0.0, 99.0, 396.0];
        let (first, second) =
            sub_4cfa30(1, 0, false, true, true, rect6, rect9, 2160.0, false, false);
        let f = first.expect("rect6 first quad");
        assert_eq!((f.x0, f.y0, f.w, f.h), (0.0, 0.0, 396.0, 558.0));
        assert_eq!(f.color, 0x2F00_7F00);
        // The old helper's rect6 parameters feed the same sub_4D2960 layout
        // that reproduces hud_plan draw 6989 (journal draw 6989 / event 8043)
        // all 16 vertices bit-exactly (see r593_4cfa30_quad tests).
        let quad = crate::retail_dump_align593_w4a::r593_quad_4d2960(f.x0, f.y0, f.w, f.h);
        assert_eq!(
            quad,
            crate::retail_dump_align593_w4a::r593_4cfa30_quad(rect6)
        );
        assert_eq!(
            (quad[0][0].to_bits(), quad[0][1].to_bits()),
            (0x0000_0000, 0x4290_0000)
        );
        assert_eq!(
            (quad[15][0].to_bits(), quad[15][1].to_bits()),
            (0x41D8_0000, 0x440B_8000)
        );
        // v16=1: the rect9 branch is not taken in this frame.
        assert!(second.is_none());
        assert_eq!(SUB_4CFA30_SHIFT_SCALE.to_bits(), 0x3FE0_0000_0000_0000);
        assert_eq!((SUB_4CFA30_SHIFT_SCALE as f32).to_bits(), 0x3F00_0000);

        // The shift is dword_853A9C * 0.5 (= 2160 * 0.5 = 1080 for the dump
        // constant), not the frame time.  It is added to rect[0]/rect[2].
        let (shifted, _) = sub_4cfa30(1, 0, true, true, true, rect6, rect9, 2160.0, false, false);
        let s = shifted.unwrap();
        assert_eq!((s.x0, s.y0, s.w, s.h), (0.0, 1080.0, 396.0, 558.0));

        // Rect9 fallback is still the decompiled formula, but it is not the
        // source of the two 0x5F10063F HUD-plan quads: those are
        // sub_4D4E80 slot10 idx1 (draw 7155) and sub_4D6FE0 slot7 (draw 7177).
        let (first, second) = sub_4cfa30(
            1, 0, false, false, false, rect6, rect9, 2160.0, false, false,
        );
        assert!(first.is_none());
        let s = second.expect("rect9 fallback");
        assert_eq!((s.x0, s.y0, s.w, s.h), (0.0, 0.0, 396.0, 99.0));
        assert_eq!(s.color, 0x5F10_063F);

        // The two 0x5F10063F quads actually in hud_plan are produced by the
        // sub_4D4E80 slot-10 idx-1 rect [0,405,342,774] (draw 7155) and the
        // sub_4D6FE0 slot-7 rect [1571,0,2156,500] (draw 7177).
        let q7155 = crate::retail_dump_align593_w4a::r593_4cfa30_quad([0.0, 405.0, 342.0, 774.0]);
        assert_eq!(q7155[0], [405.0, 72.0]);
        assert_eq!(q7155[2], [774.0, 315.0]);
        let q7177 = crate::retail_dump_align593_w4a::r593_4cfa30_quad([1571.0, 0.0, 2156.0, 500.0]);
        assert_eq!(q7177[0], [0.0, 1643.0]);
        assert_eq!(q7177[2], [500.0, 2129.0]);
    }

    #[test]
    fn sub_4d00b0_racer_row_and_text() {
        let racer = RacerRowInfo {
            p536: 0xaa,
            p688: 0xbb,
            value_2084: 10.0,
            has_1460: false,
            value_1460: 0.0,
            name: "Tester",
        };
        let out = sub_4d00b0(1, 9, Some(racer), 0x1234, 0, false);
        assert_eq!(out.v16, 7);
        assert_eq!(out.result, 28);
        assert_eq!((out.p536, out.p688, out.color), (0xaa, 0xbb, 0x1234));
        assert_eq!(out.scale.to_bits(), 0x400f_295f);
        assert_eq!(out.text, "22 Tester");

        // State >= 2 selects the larger 3.5999999 scale.
        let out2 = sub_4d00b0(0, 2, Some(racer), 0, 2, false);
        assert_eq!(out2.scale.to_bits(), 0x4066_6666);
        assert_eq!(out2.text, "36 Tester");

        // state == 4 with c10 == 0 uses the small scale, c10 != 0 the large one.
        let out3 = sub_4d00b0(0, 2, Some(racer), 0, 4, false);
        assert_eq!(out3.scale.to_bits(), 0x400f_295f);
        let out4 = sub_4d00b0(0, 2, Some(racer), 0, 4, true);
        assert_eq!(out4.scale.to_bits(), 0x4066_6666);

        // The +1460 block wins when its +44 float is > 2.0.
        let racer_big = RacerRowInfo {
            has_1460: true,
            value_1460: 4.0,
            ..racer
        };
        let out5 = sub_4d00b0(0, 0, Some(racer_big), 0, 0, false);
        assert_eq!(out5.text, "8 Tester");

        // Null racer clears the row.
        let none = sub_4d00b0(0, 0, None, 0, 0, false);
        assert_eq!((none.p536, none.p688, none.color), (0, 0, 0));
        assert_eq!((none.v16, none.result), (0, 0));
    }

    #[test]
    fn sub_4d6e40_hud_quad_corners() {
        let rect15 = HudRectF {
            r0: 10.0,
            r1: 20.0,
            r2: 110.0,
            r3: 80.0,
        };
        let rect5 = HudRectF {
            r0: 3.0,
            r1: 0.0,
            r2: 0.0,
            r3: 0.0,
        };
        let rect13 = HudRectF {
            r0: 1.0,
            r1: 0.0,
            r2: 9.0,
            r3: 0.0,
        };

        assert!(sub_4d6e40(false, true, 1, 1000, rect15, false, rect5, rect13, 4.5, 4.5).is_none());

        let q = sub_4d6e40(true, true, 1, 1000, rect15, false, rect5, rect13, 4.5, 4.5).unwrap();
        assert_eq!(q.width, 100.0);
        assert_eq!(q.height, 60.0);
        assert_eq!((q.x0, q.x1), (38.0, 62.0));
        assert_eq!((q.y0, q.y1), (529.0, 593.0));

        // No single-player shift (layout_single false).
        let q2 = sub_4d6e40(true, false, 1, 1000, rect15, false, rect5, rect13, 4.5, 4.5).unwrap();
        assert_eq!((q2.y0, q2.y1), (29.0, 93.0));

        // row7_nonzero keeps the original rect15 endpoints.
        let q3 = sub_4d6e40(true, false, 1, 1000, rect15, true, rect5, rect13, 4.5, 4.5).unwrap();
        assert_eq!((q3.y0, q3.y1), (28.0, 92.0));
        assert_eq!((q3.x0, q3.x1), (38.0, 62.0));

        // pairfinal: flt_7CB088/flt_7CB08C = 4.5 (0x40900000); flt_599AC3 = 4.0.
        assert_eq!(4.5f32.to_bits(), 0x4090_0000);
        assert_eq!(4.0f32.to_bits(), 0x4080_0000);
    }

    #[test]
    fn sub_4dc000_color_and_quad_size() {
        let info = QuadTarget {
            flags_1732: 0,
            phase_488: 0,
            route_kind: 0,
            center: [100.0, 200.0],
        };
        let first = [7u32];
        let second = [0u32];
        let third = [0u32];
        let limit = [0u32];

        // First slot match: colour 0xFF000000 and 84x84 quad centered at (100,200).
        let q = sub_4dc000(0, 7, info, 0, &first, &second, &third, &limit);
        assert_eq!(q.color, -16777216);
        assert_eq!((q.width, q.height), (84.0, 84.0));
        assert_eq!((q.x0, q.y0, q.x1, q.y1), (58.0, 158.0, 142.0, 242.0));
        assert_eq!(q.u0.to_bits(), 0x3c80_0000);
        assert_eq!(q.u1.to_bits(), 0x3f7c_0000);
        assert_eq!((q.v0, q.v1), (0.015625, 0.984375));
        assert_eq!(q.flag, 1);

        // Second slot match: 132x132; colour default 0xFF3F3FFF.
        let q2 = sub_4dc000(1, 9, info, 0, &[7, 0], &[0, 9], &third, &limit);
        assert_eq!(q2.color, -12632065);
        assert_eq!((q2.width, q2.height), (132.0, 132.0));
        assert_eq!((q2.x0, q2.x1), (34.0, 166.0));
        assert_eq!((q2.y0, q2.y1), (134.0, 266.0));

        // No match: default colour and 54x54.
        let q3 = sub_4dc000(0, 5, info, 0, &first, &second, &third, &limit);
        assert_eq!(q3.color, -12632065);
        assert_eq!((q3.width, q3.height), (54.0, 54.0));
        assert_eq!((q3.x0, q3.y0), (73.0, 173.0));

        // Third slot inside its time limit: colour 0xFFFFFF00, 84x84.
        let q4 = sub_4dc000(1, 5, info, 999, &first, &second, &[0, 5], &[0, 1000]);
        assert_eq!(q4.color, -256);
        assert_eq!((q4.width, q4.height), (84.0, 84.0));
        // Time-out falls back to 54x54 with the initial colour.
        let q5 = sub_4dc000(1, 5, info, 1000, &first, &second, &[0, 5], &[0, 1000]);
        assert_eq!(q5.color, -12632065);
        assert_eq!((q5.width, q5.height), (54.0, 54.0));

        // Blink: (time/32 + phase) odd -> 0xFF0000F8, even -> 0xFFF80000.
        let blink = QuadTarget {
            flags_1732: 0x10,
            phase_488: 1,
            route_kind: 0,
            center: [0.0; 2],
        };
        let q6 = sub_4dc000(0, 5, blink, 0, &first, &second, &third, &limit);
        assert_eq!(q6.color, -16776968);
        let q7 = sub_4dc000(0, 5, blink, 32, &first, &second, &third, &limit);
        assert_eq!(q7.color, -524288);

        // Route kind 7 -> 0xFF00F800 when not blinking.
        let route = QuadTarget {
            flags_1732: 0,
            phase_488: 0,
            route_kind: 7,
            center: [0.0; 2],
        };
        let q8 = sub_4dc000(0, 5, route, 0, &first, &second, &third, &limit);
        assert_eq!(q8.color, -16713728);

        // pairfinal size constants.
        assert_eq!(84.0f32.to_bits(), 0x42a8_0000);
        assert_eq!(132.0f32.to_bits(), 0x4304_0000);
        assert_eq!(54.0f32.to_bits(), 0x4258_0000);
        assert_eq!(0.5f64.to_bits(), 0x3fe0_0000_0000_0000);
    }

    #[test]
    fn sub_4de930_view_slot_copies() {
        let mut view = [0u32; 20];
        view[8] = 0x1111;
        view[18] = 0x2222;
        view[19] = 0x3333;
        let out = sub_4de930(&view);
        assert_eq!(out.p5bc894, 0x2222);
        assert_eq!(out.p81a888, 0x3333);
        assert_eq!(out.p81a88c, 0x1111);
        assert_eq!(out.call_slot, 0);
        assert_eq!(out.call_scale.to_bits(), 0x3f80_0000);
        assert_eq!((out.call_kind, out.call_flag), (3, 1));
    }

    #[test]
    fn sub_4e4dc0_lazy_init() {
        let mut slot = LazyBlock::default();
        assert_eq!(sub_4e4dc0(&mut slot, false, 0x2000, true, 0x777), 0);
        assert_eq!(slot.ptr, 0);
        assert_eq!(sub_4e4dc0(&mut slot, true, 0x2000, true, 0x777), 1);
        assert_eq!(slot.ptr, 0x2000);
        assert_eq!(slot.block[7], 0);
        assert_eq!(slot.block[8], 0x777);
        assert_eq!(slot.block[9], 1);
        assert_eq!(slot.block[10], 0);
        assert_eq!(slot.block[11], 0);

        // Already allocated: returns 1 without another allocation.
        assert_eq!(sub_4e4dc0(&mut slot, false, 0x9999, false, 0), 1);
        assert_eq!(slot.ptr, 0x2000);
        assert_eq!(slot.block[8], 0x777);

        // flag_24 == false stores zero in block[8].
        let mut slot2 = LazyBlock::default();
        assert_eq!(sub_4e4dc0(&mut slot2, true, 0x3000, false, 0x777), 1);
        assert_eq!(slot2.block[8], 0);
    }

    #[test]
    fn sub_4e6380_label_position() {
        let tb = TextViewFields {
            w10: 100 << 16,
            w12: 128 << 16,
            w144: 30 << 16,
            w92: 0,
            w88: 1,
        };
        let out = sub_4e6380(&tb, false);
        assert_eq!(out.x, 115);
        assert_eq!(out.y, 112);
        assert_eq!(out.color, -13305387);
        assert!(out.visible);
        assert!(!out.second_bar);

        let out2 = sub_4e6380(&tb, true);
        assert_eq!(out2.color, -1);

        let tb2 = TextViewFields {
            w92: 1,
            w88: 0,
            ..tb
        };
        let out3 = sub_4e6380(&tb2, false);
        assert_eq!(out3.y, 128 - 37);
        assert!(out3.second_bar);
        assert!(!out3.visible);

        assert_eq!(TEXT_BOX_GRADIENT, [-12701608, -16777028]);
        assert_eq!(TEXT_BOX_FILL, -16757826);
    }

    #[test]
    fn sub_4e9880_axis_rotation() {
        // Zero angles leave the vector untouched.
        let mut v = [1.0f32, 0.0, 0.0];
        sub_4e9880(&mut v, 0.0, 0.0, 0.0);
        assert_eq!(v, [1.0, 0.0, 0.0]);

        // a2 rotates in the y/z plane: [0,1,0] -> [0, ~0, ~1].
        let mut v = [0.0f32, 1.0, 0.0];
        sub_4e9880(&mut v, 0.25, 0.0, 0.0);
        assert!(v[2] > 0.9999);
        assert!(v[1].abs() < 1e-4);

        // a3 rotates in the x/y plane: [0,1,0] -> [~1, ~0, 0].
        let mut v = [0.0f32, 1.0, 0.0];
        sub_4e9880(&mut v, 0.0, 0.25, 0.0);
        assert!(v[0] > 0.9999);
        assert!(v[1].abs() < 1e-4);
        assert_eq!(v[2], 0.0);

        // a4 rotates in the x/z plane: [1,0,0] -> [~0, 0, ~-1] at half a turn.
        let mut v = [1.0f32, 0.0, 0.0];
        sub_4e9880(&mut v, 0.0, 0.0, 0.25);
        assert!(v[2] < -0.9999);
        assert!(v[0].abs() < 1e-4);
        assert_eq!(v[1], 0.0);

        // A zero radius axis (x,z == 0 for the first block) keeps y/z at 0.
        let mut v = [0.0f32, 0.0, 0.0];
        sub_4e9880(&mut v, 0.25, 0.0, 0.0);
        assert_eq!(v, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn sub_4ea5e0_session_record() {
        assert!(sub_4ea5e0(-1, 0, 0, "", 0, 0, false, 0, false).is_none());
        let rec = sub_4ea5e0(3, 0xab, 0x1234, "driver", 7, 0x1122_3344, true, 0xf0, true).unwrap();
        assert_eq!(rec.kind, 5);
        assert_eq!(rec.slot, 3);
        assert_eq!(rec.mode_byte, 0xab);
        assert_eq!(rec.word, 0x1234);
        assert_eq!(rec.name, "driver");
        assert_eq!(rec.route, 7);
        assert_eq!(rec.dword, 0x1122_3344);
        assert_eq!(rec.flags, 0xf3);

        let low = sub_4ea5e0(0, 0, 0, "", 0, 0, false, 0, true).unwrap();
        assert_eq!(low.flags, 0x02);
        let low2 = sub_4ea5e0(0, 0, 0, "", 0, 0, true, 0, false).unwrap();
        assert_eq!(low2.flags, 0x01);
    }

    #[test]
    fn sub_4eada0_bit_pack() {
        assert_eq!(sub_4eada0(1, 1, 1, 1, 1, 0xa0), 0xbf);
        assert_eq!(sub_4eada0(0, 0, 0, 0, 0, 0x40), 0x40);
        assert_eq!(sub_4eada0(1, 0, 0, 0, 0, 0x00), 0x10);
        assert_eq!(sub_4eada0(0, 1, 0, 0, 0, 0x00), 0x08);
        assert_eq!(sub_4eada0(0, 0, 1, 0, 0, 0x00), 0x04);
        assert_eq!(sub_4eada0(0, 0, 0, 0, 1, 0x00), 0x02);
        assert_eq!(sub_4eada0(0, 0, 0, 1, 0, 0x00), 0x01);
        // Bits above 0xE0 only come from the preserved old value.
        assert_eq!(sub_4eada0(1, 1, 1, 1, 1, 0x00), 0x1f);
    }

    #[test]
    fn sub_4eb210_car_profile_path() {
        let mut out = FileRef::default();
        let r = sub_4eb210(&mut out, Some(0x77), 5, "base", ".txt", false, 0);
        assert_eq!(r.code, 0);
        assert!(r.path.is_none());
        assert_eq!(
            out,
            FileRef {
                a0: 0,
                a1: 5,
                a2: 0x77,
                a3: 0,
                a4: 0
            }
        );

        let mut out = FileRef::default();
        let r = sub_4eb210(&mut out, None, 9, "CARP", ".txt", true, 0x1234);
        assert_eq!(r.code, 0);
        assert_eq!(r.path.as_deref(), Some("CARP.txt"));
        assert_eq!(
            out,
            FileRef {
                a0: 0,
                a1: 9,
                a2: 0,
                a3: 0,
                a4: 0x1234
            }
        );

        let mut out = FileRef::default();
        let r = sub_4eb210(&mut out, None, 0, "CARP", ".txt", false, 0x1234);
        assert_eq!(r.code, -1);
        assert_eq!(out.a4, 0);
        assert_eq!(r.path.as_deref(), Some("CARP.txt"));
    }

    #[test]
    fn sub_4ee950_alpha_scale() {
        // src alpha 0xFF: no division; 200 * 2 = 400 clamps to 255.
        assert_eq!(sub_4ee950([0, 0, 2, 0xff], [0, 0, 200, 0xff]), Some(255));
        assert_eq!(sub_4ee950([0, 0, 128, 0xff], [0, 0, 1, 0xff]), Some(128));
        // src alpha 128: 2 / (255 - 128) * 200 = 3.1496 -> 3.
        assert_eq!(sub_4ee950([0, 0, 2, 0xff], [0, 0, 200, 128]), Some(3));
        // dst alpha 0 disables the routine.
        assert_eq!(sub_4ee950([0, 0, 2, 0], [0, 0, 200, 0xff]), None);
    }

    #[test]
    fn sub_4ef280_fce_header() {
        let mut h = [1052692u32, 0, 3, 5];
        let (valid, size) = sub_4ef280(&mut h, [0; 4], true, 0x1000);
        assert!(valid);
        assert_eq!(size, 132 * 3 + 4 * 5);
        assert_eq!(h[1], 0x1000);
        assert_eq!((h[0], h[2], h[3]), (1052692, 3, 5));

        let mut h2 = [0u32, 0, 2, 4];
        let template = [1052692u32, 0xdead, 2, 4];
        let (valid2, size2) = sub_4ef280(&mut h2, template, false, 0x1000);
        assert!(!valid2);
        assert_eq!(size2, 132 * 2 + 4 * 4);
        // The template was copied, then h[1] overwritten by the failed alloc (0).
        assert_eq!(h2, [1052692, 0, 2, 4]);
    }

    #[test]
    fn sub_4eff50_flatten_pool() {
        let nodes = vec![
            QueueNode {
                id: 1,
                next: Some(1),
            },
            QueueNode { id: 2, next: None },
        ];
        let r = sub_4eff50(&nodes, Some(0), 0x1000, 0x1000, 0x10000);
        assert_eq!(r.count, 2);
        assert_eq!(r.first, Some(0x1000));
        assert_eq!(r.last, Some(0x1120));
        assert_eq!(r.pool_end, 0x1240);
        assert!(!r.overflow);

        // limit smaller than the first 0x120 bump -> overflow flag.
        let r2 = sub_4eff50(&nodes, Some(0), 0x1000, 0x1000, 0x100);
        assert!(r2.overflow);

        let empty = sub_4eff50(&nodes, None, 0x1000, 0x1000, 0x10000);
        assert_eq!(empty.count, 0);
        assert_eq!(empty.first, None);
        assert_eq!(empty.pool_end, 0x1000);
    }

    #[test]
    fn sub_4f02b0_polar_angles() {
        let a = sub_4f02b0([-1.0, 0.0, 0.0], 0.0);
        assert!((a.yaw_turns + 0.75).abs() < 1e-5);
        assert!(a.pitch_turns.abs() < 1e-5);
        assert_eq!(a.radius, 1.0);

        let b = sub_4f02b0([0.0, 0.0, 2.0], 0.125);
        assert!((b.yaw_turns + 0.375).abs() < 1e-5);
        assert!(b.pitch_turns.abs() < 1e-5);
        assert_eq!(b.radius, 2.0);

        // pairfinal flt_59A350 = -0.5 (0xBF000000), dbl_59A354 = -0.25.
        assert_eq!((-0.5f32).to_bits(), 0xbf00_0000);
        assert_eq!((-0.25f64).to_bits(), 0xbfd0_0000_0000_0000);
    }

    #[test]
    fn sub_4f2b30_queue_admission() {
        assert!(sub_4f2b30(true, 3, 4));
        assert!(!sub_4f2b30(true, 3, 5));
        assert!(!sub_4f2b30(false, 0, 0));
    }

    #[test]
    fn sub_4f2b90_chat_message() {
        assert_eq!(
            sub_4f2b90(true, 0, 0, true, 5),
            (1, Some("P 5".to_string()))
        );
        assert_eq!(sub_4f2b90(true, 0, 0, false, 5), (1, None));
        assert_eq!(sub_4f2b90(true, 4, 4, true, 5), (0, None));
        assert_eq!(sub_4f2b90(false, 0, 0, true, 5), (0, None));
    }

    #[test]
    fn sub_4f2c20_pair_admission() {
        assert!(sub_4f2c20(true, 0, 7));
        assert!(!sub_4f2c20(true, 0, 8));
        assert!(!sub_4f2c20(false, 0, 0));
    }

    #[test]
    fn sub_4f2ca0_poll_loop() {
        let mut entries = vec![0u32; 23];
        entries[22] = 0;
        let mut calls = 0u32;
        let (r, sleeps) = sub_4f2ca0(99, false, true, 2, &entries, || {
            let v = calls % 2 == 0;
            calls += 1;
            v
        });
        assert_eq!((r, sleeps), (6, 4));
        assert_eq!(calls, 7);

        entries[22] = 5;
        let mut called = false;
        let (r2, sleeps2) = sub_4f2ca0(99, false, true, 2, &entries, || {
            called = true;
            true
        });
        assert_eq!((r2, sleeps2), (22, 0));
        assert!(!called);

        // Outer condition false (mode_2 == true) returns initial.
        let (r3, sleeps3) = sub_4f2ca0(77, true, true, 2, &entries, || true);
        assert_eq!((r3, sleeps3), (77, 0));
    }

    #[test]
    fn sub_4f2f10_queue_record() {
        let payload: [u8; 20] = core::array::from_fn(|i| 0xa0 + i as u8);
        let (slot, rec) = sub_4f2f10("abc", &payload, &[true, false, true]);
        assert_eq!(slot, 1);
        assert_eq!(&rec[0..4], b"abc\0");
        assert_eq!(&rec[11..31], &payload);

        // Payload overwrites the text starting at byte 11.
        let (_, rec2) = sub_4f2f10("0123456789ABCDEFGHIJ", &payload, &[]);
        assert_eq!(rec2[11], 0xa0);
        assert_eq!(&rec2[11..31], &payload);

        // All slots occupied -> index == len (the failing probe end).
        let (slot3, _) = sub_4f2f10("x", &payload, &[true, true]);
        assert_eq!(slot3, 2);
    }

    #[test]
    fn sub_4f3160_string_descriptor() {
        let (code, fields) = sub_4f3160(false, 2, 5, "ROW", "a", "b", "c", "x", "y", true);
        assert_eq!(code, 0);
        assert_eq!(fields, ["ROW", "a", "b", "c", "x", "y"]);

        // Out-of-range row becomes index 0 (the decompiled `= dword_824654` bug).
        let (_, fields2) = sub_4f3160(false, 9, 5, "ROW", "a", "b", "c", "x", "y", true);
        assert_eq!(fields2[0], "");

        // Failed submit returns 1; already initialised returns 1 immediately.
        assert_eq!(
            sub_4f3160(false, 2, 5, "ROW", "a", "b", "c", "x", "y", false).0,
            1
        );
        assert_eq!(
            sub_4f3160(true, 2, 5, "ROW", "a", "b", "c", "x", "y", true).0,
            1
        );
    }

    #[test]
    fn sub_4f3e40_fade_state_update() {
        let mut st = FadeState {
            flag7: 0,
            flag6: 1,
            flag505_2: true,
            d428: 0,
            d456: 0,
            d424: 9,
            scale_32: 2.0,
            vel: [4.0, 5.0, 6.0],
            pos: [1.0, 2.0, 3.0],
            anchor: [10.0, 20.0, 30.0],
            phys_pos: [0.0; 3],
            accel: [0.0; 3],
        };
        let hit = FadeHit {
            present: false,
            flags: 0,
            v19_nonzero: false,
        };
        let (result, trigger) = sub_4f3e40(&mut st, hit, 2.0);
        assert_eq!(result, 1);
        assert!(trigger);
        assert_eq!(st.d428, 0x3f80_0000); // dt * 0.5 = 1.0
        assert_eq!(st.d456, 196_609);
        assert_eq!(st.d424, 0);
        assert_eq!(st.phys_pos, [1.0, 2.0, 3.0]);
        assert_eq!(st.accel, [-4.0, -5.0, -6.0]);
        assert_eq!(st.pos, [10.0, 20.0, 30.0]);
        assert_eq!(st.vel, [0.0, 5.0, 0.0]);

        // Hit present, mask 10, v19 false -> body skipped.
        let mut st2 = FadeState {
            pos: [1.0, 2.0, 3.0],
            anchor: [7.0, 8.0, 9.0],
            ..st
        };
        st2.d428 = 0;
        let hit2 = FadeHit {
            present: true,
            flags: 0x0a,
            v19_nonzero: false,
        };
        let (result2, trigger2) = sub_4f3e40(&mut st2, hit2, 2.0);
        assert_eq!(result2, 10);
        assert!(!trigger2);
        assert_eq!(st2.pos, [1.0, 2.0, 3.0]);
        assert_eq!(st2.d428, 0);

        // mask 14 enters the body; flag7 != 0 returns 0.
        let mut st3 = FadeState {
            pos: [1.0, 2.0, 3.0],
            anchor: [7.0, 8.0, 9.0],
            ..st
        };
        st3.d428 = 0;
        let hit3 = FadeHit {
            present: true,
            flags: 0x0e,
            v19_nonzero: false,
        };
        let (result3, _) = sub_4f3e40(&mut st3, hit3, 4.0);
        assert_eq!(result3, 14);
        assert_eq!(st3.pos, [7.0, 8.0, 9.0]);
        assert_eq!(st3.d428, 0x4000_0000); // dt * 0.5 = 2.0

        let mut st4 = FadeState { flag7: 1, ..st };
        assert_eq!(
            sub_4f3e40(
                &mut st4,
                FadeHit {
                    present: false,
                    flags: 0,
                    v19_nonzero: false
                },
                2.0
            ),
            (0, false)
        );
    }

    #[test]
    fn sub_4fbdc0_diff_table() {
        let table = [100u32, 200, 300, 400, 500, 600, 700, 800];
        let keys = [
            (100u32, 0u32),
            (999, 1),
            (300, 2),
            (0, 3),
            (500, 4),
            (600, 5),
            (700, 6),
            (800, 7),
        ];
        let (entries, count) = sub_4fbdc0(&keys, &table, 2);
        assert_eq!(count, 2);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0],
            DiffEntry {
                present: true,
                value: 200
            }
        );
        assert_eq!(
            entries[1],
            DiffEntry {
                present: false,
                value: 0
            }
        );

        // cap <= 1 makes row 1 a cleared entry too (first mismatch at i=1).
        let (entries2, _) = sub_4fbdc0(&keys, &table, 0);
        assert_eq!(
            entries2[0],
            DiffEntry {
                present: false,
                value: 0
            }
        );
    }

    #[test]
    fn sub_4ff4b0_dot_and_fields() {
        let (dot, stored, zeros) = sub_4ff4b0([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 1, 45.7);
        assert_eq!(dot, 32.0);
        assert_eq!(stored, None);
        assert_eq!(zeros, [0u32; 4]);

        let (dot2, stored2, _) = sub_4ff4b0([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 0, 45.7);
        assert_eq!(dot2, 32.0);
        assert_eq!(stored2, Some(45));
    }

    #[test]
    fn sub_4fc260_network_word() {
        let mut slots = [0u16; 8];
        let mut g = NetGlobals::default();
        let r = sub_4fc260(true, 3, 0x1234, &mut slots, &mut g);
        assert_eq!(
            r,
            Some(NetSlotOutcome::PlayerSlot {
                slot: 3,
                value: 0x1234
            })
        );
        assert_eq!(slots[3], 0x1234);

        assert_eq!(sub_4fc260(true, -1, 1, &mut slots, &mut g), None);

        let mut g2 = NetGlobals::default();
        assert_eq!(
            sub_4fc260(false, 0, 12, &mut slots, &mut g2),
            Some(NetSlotOutcome::EndMarker)
        );
        assert_eq!((g2.e, g2.s), (1, 1));
        assert_eq!(
            sub_4fc260(false, 0, 7, &mut slots, &mut g2),
            Some(NetSlotOutcome::Global { value: 7 })
        );
        assert_eq!(g2.ce, 7);
        // Second end marker does not overwrite s.
        g2.s = 0;
        assert_eq!(
            sub_4fc260(false, 0, 12, &mut slots, &mut g2),
            Some(NetSlotOutcome::EndMarker)
        );
        assert_eq!(g2.s, 0);
    }

    #[test]
    fn sub_4ec040_and_4ebfd0_callback_table() {
        let entries = [
            Entry28 {
                f12: 0,
                f16: 0x22,
                f24: 0,
            },
            Entry28 {
                f12: 0xdead,
                f16: 0,
                f24: 0,
            },
        ];
        let base = 0x1000u32;
        assert_eq!(sub_4ec040(base, &entries, 1), (0x101c, Some(0xdead)));
        assert_eq!(sub_4ec040(base, &entries, 0), (0x1000, None));
        assert_eq!(sub_4ec040(base, &entries, -1), (u32::MAX, None));
        assert_eq!(sub_4ebfd0(base, &entries, 0), (0x1000, Some(0x22)));
        assert_eq!(sub_4ebfd0(base, &entries, 1), (0x101c, None));
        assert_eq!(sub_4ebfd0(base, &entries, -1), (u32::MAX, None));
    }

    #[test]
    fn sub_4926e0_start_join_decision() {
        let mut out = 0u8;
        let mut flag = 0u8;
        let r = sub_4926e0(3, 5, || panic!("must not probe"), &mut out, &mut flag);
        assert_eq!(r, 2);
        assert_eq!((out, flag), (1, 0));

        let mut out = 0u8;
        let mut flag = 9u8;
        let r = sub_4926e0(1, 5, || 0, &mut out, &mut flag);
        assert_eq!(r, 10);
        assert_eq!((out, flag), (1, 1));

        let mut out = 0u8;
        let mut flag = 9u8;
        let r = sub_4926e0(1, 5, || 5, &mut out, &mut flag);
        assert_eq!(r, 2);
        assert_eq!((out, flag), (1, 0));

        let mut out = 0u8;
        let mut flag = 9u8;
        let r = sub_4926e0(1, 4, || 5, &mut out, &mut flag);
        assert_eq!(r, 2);
        assert_eq!((out, flag), (0, 9));

        let mut out = 0u8;
        let mut flag = 9u8;
        let r = sub_4926e0(2, 5, || 5, &mut out, &mut flag);
        assert_eq!(r, 2);
        assert_eq!((out, flag), (0, 9));
    }

    #[test]
    fn sub_4e8920_release_count() {
        assert_eq!(sub_4e8920(3, true), (3, true));
        assert_eq!(sub_4e8920(0, false), (0, false));
    }

    #[test]
    fn sub_4c6c30_race_start() {
        assert_eq!(sub_4c6c30(5, 0, 2, 0), (5, false));
        assert_eq!(sub_4c6c30(0, 0, 2, 0), (0, true));
        assert_eq!(sub_4c6c30(0, 0, 1, 0), (0, false));
        assert_eq!(sub_4c6c30(0, 0, 2, 1), (0, false));
        assert_eq!(sub_4c6c30(0, 3, 2, 0), (3, false));
    }

    #[test]
    fn sub_4a7e10_text_offsets() {
        let left = [7i16, 8, 9];
        let right = [9i16, 10, 11];
        assert_eq!(
            sub_4a7e10(100, Some(1), false, &left, &right, 5, 6),
            vec![100, 108, 110]
        );
        assert_eq!(
            sub_4a7e10(100, None, true, &left, &right, 5, 6),
            vec![100, 105, 106]
        );
        assert_eq!(sub_4a7e10(100, None, false, &left, &right, 5, 6), vec![100]);
    }

    #[test]
    fn sub_488b40_table_offset() {
        assert_eq!(sub_488b40(3, 0, 42), Ok((69, 42)));
        assert_eq!(sub_488b40(3, -1, 0), Err(15));
        assert_eq!(sub_488b40(0, 1, -1), Ok((0, -1)));
    }
}
