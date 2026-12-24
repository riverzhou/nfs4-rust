//! Retail 4.50 alignment batch 201 (`0x00480000..0x00500000`).
//!
//! Every entry was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json` and its name did
//! not occur in `docs/FUNCTION_ALIGNMENT.md` or any other Rust source in the
//! repository when this batch was written.  The bodies are deterministic Rust
//! models of the Hex-Rays output in `re/decompiled/all/`; external routines
//! are injected as closures so the table indices, bit masks, loop bounds and
//! return-value selection can be asserted without starting the original game.
//!
//! No screenshot, MAE or SSIM signal is used anywhere: every test is an
//! integer, bit-level or exact binary-fraction assertion taken from the
//! decompiled body (and, where Hex-Rays elided a register argument, from the
//! IDA disassembly at the same address).

fn copy_cstr_pairs(src: &[u8], dst: &mut [u8]) -> usize {
    let mut i = 0usize;
    while i < src.len() {
        if i >= dst.len() {
            return i;
        }
        let first = src[i];
        dst[i] = first;
        if first == 0 {
            return i + 1;
        }
        if i + 1 >= src.len() || i + 1 >= dst.len() {
            return i + 1;
        }
        let second = src[i + 1];
        dst[i + 1] = second;
        i += 2;
        if second == 0 {
            return i;
        }
    }
    i
}

/// Index-selection globals shared by `sub_481D80`, `sub_482630` and
/// `sub_482CF0` (`dword_5B7614` and `dword_5B761C`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionState48 {
    pub dword_5b7614: i32,
    pub dword_5b761c: i32,
}

fn update_48xxx_selection(
    state: &mut SelectionState48,
    limit: i32,
    value: i32,
    on_error: &mut impl FnMut(i32, i32),
) {
    if value < 0 || value >= limit {
        state.dword_5b7614 = -1;
    } else {
        if state.dword_5b7614 != value {
            on_error(0x24, 0x7f);
        }
        state.dword_5b7614 = value;
    }
}

/// `sub_481D80` (0x00481D80): `dword_5B761C = -1`, read `sub_481880()`, and
/// store it in `dword_5B7614` only when it is in `[0, limit)`.  A changed
/// valid value is reported through `sub_42E0F0(36, 127)`; invalid values set
/// `-1` without the report.  Then run the three display helpers and return 0.
pub fn sub_481d80(
    state: &mut SelectionState48,
    limit: i32,
    query: impl FnOnce() -> i32,
    mut on_error: impl FnMut(i32, i32),
    mut after: impl FnMut(i32),
) -> i32 {
    state.dword_5b761c = -1;
    let value = query();
    update_48xxx_selection(state, limit, value, &mut on_error);
    after(state.dword_5b7614);
    0
}

/// `sub_482630` (0x00482630): the same index selection as `sub_481D80`, with
/// `sub_481450` and `sub_481530` additionally run between the common display
/// helpers.
pub fn sub_482630(
    state: &mut SelectionState48,
    limit: i32,
    query: impl FnOnce() -> i32,
    mut on_error: impl FnMut(i32, i32),
    mut extra: impl FnMut(),
    mut after: impl FnMut(i32),
) -> i32 {
    state.dword_5b761c = -1;
    let value = query();
    update_48xxx_selection(state, limit, value, &mut on_error);
    extra();
    after(state.dword_5b7614);
    0
}

/// `sub_482CF0` (0x00482CF0): first try `sub_481880()` against
/// `dword_726CF0`; if valid it owns `dword_5B7614` and clears `dword_5B761C`.
/// Otherwise try `sub_482770()` against `dword_726E50`, which owns
/// `dword_5B761C` and clears `dword_5B7614`.  Both invalid clear both fields.
/// A changed owner index reports `sub_42E0F0(36, 127)`.  Returns 0.
pub fn sub_482cf0(
    state: &mut SelectionState48,
    limit_a: i32,
    limit_b: i32,
    query_a: impl FnOnce() -> i32,
    query_b: impl FnOnce() -> i32,
    mut on_error: impl FnMut(i32, i32),
    mut extra: impl FnMut(),
    mut after: impl FnMut(i32),
) -> i32 {
    let a = query_a();
    let b = query_b();
    if a < 0 || a >= limit_a {
        if b < 0 || b >= limit_b {
            state.dword_5b7614 = -1;
            state.dword_5b761c = -1;
        } else {
            if state.dword_5b761c != b {
                on_error(0x24, 0x7f);
            }
            state.dword_5b761c = b;
            state.dword_5b7614 = -1;
        }
    } else {
        if state.dword_5b7614 != a {
            on_error(0x24, 0x7f);
        }
        state.dword_5b7614 = a;
        state.dword_5b761c = -1;
    }
    extra();
    after(state.dword_5b7614);
    0
}

/// `sub_484A70` (0x00484A70): when `dword_729284 != 0` or the progress byte
/// at `dword_726C9C` is at least 255, dispatch on mode 1..7.  Mode 6 calls
/// `dword_726C00()` and returns 2 immediately.  Modes 1..5 and 7 produce a
/// non-zero failure value: report `sub_42E0F0(37, 127, a2)`, optionally call
/// `dword_726C18` (whose answer becomes the result, initialised to 0), call
/// `sub_484B80` when its cleanup flag stays non-zero, and turn a result of 2
/// into 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_484a70(
    a1: u16,
    a2: i32,
    gate: bool,
    mode: i32,
    mut invoke: impl FnMut(i32, u16, i32) -> i32,
    on_error: impl FnOnce(i32, i32, i32),
    mut failure_cb: impl FnMut(i32) -> (i32, bool),
    has_failure_cb: bool,
    mut cleanup: impl FnMut(),
    mut mode6: impl FnMut(),
) -> i32 {
    if !gate {
        return 0;
    }
    if mode == 6 {
        mode6();
        return 2;
    }
    let v5 = match mode {
        1..=5 | 7 => invoke(mode, a1, a2),
        _ => 0,
    };
    let mut v4 = 0;
    if v5 != 0 {
        on_error(0x25, 0x7f, a2);
        let mut do_cleanup = true;
        if has_failure_cb {
            let (answer, flag) = failure_cb(v5);
            v4 = answer;
            do_cleanup = flag;
        }
        if do_cleanup {
            cleanup();
        }
        if v4 == 2 {
            v4 = 0;
        }
    }
    v4
}

/// `sub_4866B0` (0x004866B0): always probes `sub_4819F0()` first and clears
/// `*out`.  `a1 == 3` resets through `sub_486910`.  Otherwise only `a1 == 1`
/// continues: probe 1 also resets, probe values above 1 return 0, and probe 0
/// calls `dword_7274B8()`.  A non-zero answer selects resource 0x24D, zero
/// selects 0x24E; the result is stored in `dword_726ECC` and registered via
/// `sub_481E40(2, ..., 0x100, 0)`.  Always returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_4866b0(
    a1: i32,
    out: &mut u8,
    probe: impl FnOnce() -> i32,
    reset_value: i32,
    mut on_reset: impl FnMut(i32),
    second_probe: impl FnOnce() -> i32,
    mut lookup: impl FnMut(i32) -> i32,
    mut register: impl FnMut(i32, i32, i32) -> i32,
    dword_726ecc: &mut i32,
) -> i32 {
    let first = probe();
    *out = 0;
    if a1 == 3 {
        on_reset(reset_value);
        *out = 0;
        return 0;
    }
    if a1 != 1 {
        return 0;
    }
    if first != 0 {
        if first == 1 {
            on_reset(reset_value);
            *out = 0;
        }
        return 0;
    }
    let id = if second_probe() != 0 { 0x24d } else { 0x24e };
    *dword_726ecc = lookup(id);
    register(2, 0x100, 0);
    *out = 0;
    0
}

/// `sub_487BC0` (0x00487BC0): when `dword_8287D4 == 0` set bit 0 of byte +8
/// of "GRAPH_FOG" and bits 0+7 of "GRAPH_FOG_CASCADE"; then call
/// `sub_487B60`, copy the fixed 19-dword (`rep movsd`) global block and
/// return 0.
pub fn sub_487bc0(
    gate: i32,
    fog: &mut [u8; 12],
    cascade: &mut [u8; 12],
    mut touch: impl FnMut(),
    dst: &mut [u32; 19],
    src: &[u32; 19],
) -> i32 {
    if gate == 0 {
        fog[8] |= 1;
        cascade[8] |= 0x81;
    }
    touch();
    *dst = *src;
    0
}

/// `sub_488960` (0x00488960): allocate a 12-byte object through
/// `sub_545990(a3, 12)` into `*out`; when non-null zero its 12 bytes and
/// append `sub_487C70(a1)` child nodes with `sub_4888E0`.  On allocation or
/// append failure free the object (`sub_487D30`) and return 0; success 1.
pub fn sub_488960(
    out: &mut u32,
    a3: i32,
    mut count: impl FnMut() -> i32,
    mut alloc: impl FnMut(i32) -> Option<u32>,
    mut append: impl FnMut(u32) -> bool,
    mut free: impl FnMut(u32),
) -> i32 {
    *out = alloc(a3).unwrap_or(0);
    if *out == 0 {
        return 0;
    }
    let mut i = 0i32;
    while i < count() {
        if !append(*out) {
            if *out != 0 {
                free(*out);
            }
            return 0;
        }
        i += 1;
    }
    1
}

/// `sub_489200` (0x00489200): `strlen(a3) + 1` is the allocation size; copy
/// the source string with the decompiled two-byte loop, then register the
/// copy through `sub_489130(a1, a2, copy, a4, 1)` (represented by `register`,
/// whose final `1` is asserted by the caller's closure).
pub fn sub_489200(
    src: &[u8],
    dst: &mut [u8],
    mut alloc: impl FnMut(usize) -> bool,
    a4: i32,
    mut register: impl FnMut(&[u8], i32) -> i32,
) -> i32 {
    let size = src
        .iter()
        .position(|&byte| byte == 0)
        .map_or(src.len(), |index| index + 1);
    if !alloc(size) {
        return 0;
    }
    let copied = copy_cstr_pairs(src, dst);
    register(&dst[..copied], a4)
}

/// `sub_48CFA0` (0x0048CFA0): `dword_728B10 == 1` calls `sub_48C020(0)`,
/// copies the fixed 40 bytes `dword_728B14 -> unk_728BFC` and calls
/// `sub_48B890(1, dword_728CD0, 0)`; every other value calls
/// `sub_48C020(1)`, copies the same 40 bytes and calls
/// `sub_48B890(0, dword_728CD0, 0)`.  Returns `a1`.
pub fn sub_48cfa0(
    gate: i32,
    a1: i32,
    value: i32,
    mut fill: impl FnMut(i32),
    dst: &mut [u8; 40],
    src: &[u8; 40],
    mut dispatch: impl FnMut(i32, i32, i32),
) -> i32 {
    let flag;
    if gate == 1 {
        fill(0);
        flag = 1;
    } else {
        fill(1);
        flag = 0;
    }
    *dst = *src;
    dispatch(flag, value, 0);
    a1
}

/// Global image written by `sub_48E3E0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State48E3E0 {
    pub dword_728ce0: i32,
    pub dword_728ce4: i32,
    pub dword_728cd4: i32,
    pub dword_728cd8: i32,
    pub dword_728cdc: i32,
}

/// `sub_48E3E0` (0x0048E3E0): zero the four state globals, optionally use
/// the "B00" object (resource 0x144 stored at +0x5C), call
/// `sub_526160(dword_7C3C10, dword_7C4CE4)`, then set callback
/// 0x48E350 at the "B00" object's +0x84 and callback 0x48E300 at the
/// "LOCATION_TRACKS_LIST" object's +0x58.  Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_48e3e0(
    state: &mut State48E3E0,
    b00: Option<(&mut i32, &mut i32)>,
    location: Option<&mut i32>,
    mut lookup_144: impl FnMut(i32) -> i32,
    pair_a: i32,
    pair_b: i32,
    pair: impl FnOnce(i32, i32),
) -> i32 {
    state.dword_728ce0 = 0;
    state.dword_728cd8 = 0;
    state.dword_728cdc = 0;
    state.dword_728cd4 = 0;
    let _ = state.dword_728ce4;
    if let Some((field5c, field84)) = b00 {
        *field5c = lookup_144(0x144);
        pair(pair_a, pair_b);
        *field84 = 0x0048_e350;
    } else {
        pair(pair_a, pair_b);
    }
    if let Some(location) = location {
        *location = 0x0048_e300;
    }
    0
}

/// Global field +0x1C of the object at `dword_5B8078` / `dword_5B8120`, used
/// by `sub_48F930` and `sub_48FE10`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiModeState48 {
    pub field28: i32,
}

/// `sub_48F930` (0x0048F930): set the +0x1C option-car field to 0, or to
/// `opcars_ptr` when mode is 1 or 2; invoke `sub_48FA30` with the
/// "ASSISTS_BUTTON" and "ASSISTS" lookups; for mode 3, store the result of
/// `sub_530080(table_word(selector))` into the +0x14 field of both
/// "PURSUIT_MODE_SELECTORb" and "...c".  Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_48f930(
    mode: i32,
    opcars_ptr: i32,
    state: &mut UiModeState48,
    assist_button: Option<i32>,
    assist: Option<i32>,
    selector_b: Option<&mut i32>,
    selector_c: Option<&mut i32>,
    selector_index: i32,
    mut table_word: impl FnMut(i32) -> i32,
    mut lookup: impl FnMut(i32) -> i32,
    on_assists: impl FnOnce(Option<i32>, Option<i32>),
) -> i32 {
    state.field28 = if mode == 1 || mode == 2 {
        opcars_ptr
    } else {
        0
    };
    on_assists(assist_button, assist);
    if mode == 3 {
        let value = table_word(selector_index);
        let resource = lookup(value);
        if let Some(slot) = selector_b {
            *slot = resource;
        }
        if let Some(slot) = selector_c {
            *slot = lookup(value);
        }
    }
    0
}

/// `sub_48FE10` (0x0048FE10): same option-car field rule as `sub_48F930`
/// (mode 1 or 2 sets `opcars_ptr`), then invoke `sub_48FA30` with the
/// "ASSISTS_BUTTON"/"ASSISTS" lookups and return 0.
pub fn sub_48fe10(
    mode: i32,
    opcars_ptr: i32,
    state: &mut UiModeState48,
    assist_button: Option<i32>,
    assist: Option<i32>,
    on_assists: impl FnOnce(Option<i32>, Option<i32>),
) -> i32 {
    state.field28 = if mode == 1 || mode == 2 {
        opcars_ptr
    } else {
        0
    };
    on_assists(assist_button, assist);
    0
}

/// `sub_492760` (0x00492760): `sub_538150()`, `sub_491390(table)`, then if
/// `sub_480190()` is non-zero `sub_484CB0()`, and finally return
/// `sub_538170()`.  External calls are injected as ordered stages.
pub fn sub_492760(table: i32, mut stage: impl FnMut(usize, i32) -> i32) -> i32 {
    stage(0, table);
    stage(1, table);
    if stage(2, table) != 0 {
        stage(3, table);
    }
    stage(4, table)
}

/// State written by `sub_4933C0` (`dword_729430`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4933C0 {
    pub dword_729430: i32,
}

/// `sub_4933C0` (0x004933C0): run `sub_51E5F0`, `sub_491390(table)`,
/// `sub_45F990(0)`; when `sub_480190()` is non-zero replace the result with
/// `sub_484CB0()`.  Then run `sub_52F810`, `sub_46CFD0`,
/// `sub_491AA0(table)` and store the result in `dword_729430` (returned).
pub fn sub_4933c0(
    table: i32,
    state: &mut State4933C0,
    mut stage: impl FnMut(usize, i32) -> i32,
) -> i32 {
    stage(0, table);
    let mut result = stage(1, table);
    stage(2, table);
    if stage(3, table) != 0 {
        result = stage(4, table);
    }
    stage(5, table);
    stage(6, table);
    stage(7, table);
    state.dword_729430 = result;
    result
}

/// `sub_496400` (0x00496400): entry = 70-dword table entry at
/// `(field22 >> 16) + (field24 >> 16)`.  When entry[0] == 6 and
/// `sub_47ED80(entry[6], "PSGRAPH_CANCEL")` is non-zero, copy the fixed
/// `0xF1C` bytes `unk_729E78 -> dword_7C3C10`; when
/// `dword_729FC4 != dword_7C3D5C` afterwards call `sub_519890(a1)`.  Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_496400(
    field22: i32,
    field24: i32,
    table: &[[i32; 70]],
    mut name_matches: impl FnMut(i32) -> bool,
    dword_729fc4: i32,
    dword_7c3d5c: i32,
    a1: i32,
    dst: &mut [u8],
    src: &[u8],
    mut on_diff: impl FnMut(i32),
) -> i32 {
    let index = (field22 >> 16).wrapping_add(field24 >> 16);
    if index < 0 {
        return 0;
    }
    let Some(entry) = table.get(index as usize) else {
        return 0;
    };
    if entry[0] != 6 || !name_matches(entry[6]) {
        return 0;
    }
    let diff = dword_729fc4 != dword_7c3d5c;
    let copy_len = dst.len().min(src.len()).min(0xf1c);
    dst[..copy_len].copy_from_slice(&src[..copy_len]);
    if diff {
        on_diff(a1);
    }
    0
}

/// `sub_497CF0` (0x00497CF0): save the 66-byte `byte_7C4BF8` and 98-byte
/// `byte_7C4C3A` arrays before `sub_512770()`.  Non-zero returns 7 and calls
/// `sub_512690()`; zero returns 2 and calls `sub_481FF0(0x24C)`.  Both
/// arrays are restored from the saved copies before returning.
pub fn sub_497cf0(
    gate: impl FnOnce() -> i32,
    mut on_true: impl FnMut(&mut [u8; 66], &mut [u8; 98]),
    mut on_false: impl FnMut(i32, &mut [u8; 66], &mut [u8; 98]),
    a: &mut [u8; 66],
    b: &mut [u8; 98],
) -> i32 {
    let saved_a = *a;
    let saved_b = *b;
    let result = if gate() != 0 {
        on_true(a, b);
        7
    } else {
        on_false(0x24c, a, b);
        2
    };
    *a = saved_a;
    *b = saved_b;
    result
}

/// State written by `sub_49AE70`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State49AE70 {
    pub dword_72b3d8: i32,
    pub dword_72b3dc: i32,
    pub dword_72b3e0: i32,
}

pub const SUB_49AE70_CALLBACK: i32 = 0x0049_adf0;

/// `sub_49AE70` (0x0049AE70): look up resources 0x2FB, 0x2FC and 0x378 into
/// `dword_72B3D8`, `dword_72B3DC`, `dword_72B3E0`; then register with
/// `sub_481A00(1, &dword_72B3E0, &dword_72B3D8, 2, 0, 1, 0, 0x49ADF0)`.
/// Returns 2.
pub fn sub_49ae70(
    state: &mut State49AE70,
    mut lookup: impl FnMut(i32) -> i32,
    mut register: impl FnMut(&State49AE70, [i32; 4]) -> i32,
) -> i32 {
    state.dword_72b3d8 = lookup(0x2fb);
    state.dword_72b3dc = lookup(0x2fc);
    state.dword_72b3e0 = lookup(0x378);
    register(state, [1, 2, 0, SUB_49AE70_CALLBACK]);
    2
}

/// State written by `sub_49BD90` (`dword_72B40C`, `dword_72B410`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State49BD90 {
    pub dword_72b40c: i32,
    pub dword_72b410: i32,
}

/// `sub_49BD90` (0x0049BD90): store the current track (`dword_7C4CE4`) and
/// truncated int16 sample, obtain the count via `sub_49AA10(a,b)`, call
/// `sub_49A940(1)`, then ask callback `a1+116` for the base index.  Walk
/// entries 0..count: a null entry ends the loop returning its index; the
/// first entry whose byte at +800 has bit 0 set and whose index is at least
/// the base returns `index - base + 1` (also stored at `a1+232`).
#[allow(clippy::too_many_arguments)]
pub fn sub_49bd90(
    a1: i32,
    mode_value: i32,
    sample_index: i32,
    state: &mut State49BD90,
    sample: impl FnOnce(i32) -> i16,
    lookup_count: impl FnOnce(i32, i32) -> i32,
    mut setup: impl FnMut(i32),
    mut base: impl FnMut(i32) -> i32,
    entries: &[Option<u8>],
) -> i32 {
    state.dword_72b40c = mode_value;
    state.dword_72b410 = sample(sample_index) as i32;
    let count = lookup_count(state.dword_72b40c, state.dword_72b410);
    setup(1);
    let base = base(a1);
    let mut i = 0;
    while i < count {
        let Some(entry) = entries.get(i as usize) else {
            return i;
        };
        let Some(flags) = entry else {
            return i;
        };
        if flags & 1 != 0 && i >= base {
            return i - base + 1;
        }
        i += 1;
    }
    i
}

/// `sub_49C330` (0x0049C330): sample `sub_52C680(sample_index)` for
/// `sub_49A680(mode, sample)`, then process the mode entry from
/// `sub_4A4C50(0, dword_7C4D24)` when its +684 field is not 4: obtain bits
/// via `sub_49C010(entry)` and dispatch `sub_497DF0(0|2|1, 0)` for bits
/// 0/2/1.  When `dword_7C4BEC == 1` repeat with key 1 and round argument 1.
#[allow(clippy::too_many_arguments)]
pub fn sub_49c330(
    mode: i32,
    sample_index: i32,
    first_key: i32,
    mode_one: bool,
    mut sample: impl FnMut(i32) -> i16,
    mut setup: impl FnMut(i32, i16),
    mut lookup: impl FnMut(i32, i32) -> Option<(i32, i32)>,
    mut bits: impl FnMut(i32) -> u8,
    mut dispatch: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let sampled = sample(sample_index);
    setup(mode, sampled);
    let mut result = 0i32;
    if let Some((entry, field684)) = lookup(0, first_key) {
        result = entry;
        if field684 != 4 {
            let v4 = bits(entry) as i32;
            if v4 & 1 != 0 {
                dispatch(0, 0);
            }
            if v4 & 4 != 0 {
                dispatch(2, 0);
            }
            result = v4;
            if v4 & 2 != 0 {
                result = dispatch(1, 0);
            }
        }
    }
    if mode_one {
        result = 0;
        if let Some((entry, field684)) = lookup(0, 1) {
            result = entry;
            if field684 != 4 {
                let v5 = bits(entry) as i32;
                if v5 & 1 != 0 {
                    dispatch(0, 1);
                }
                if v5 & 4 != 0 {
                    dispatch(2, 1);
                }
                result = v5;
                if v5 & 2 != 0 {
                    return dispatch(1, 1);
                }
            }
        }
    }
    result
}

/// `sub_49CD30` (0x0049CD30): call `sub_49C900`, `sub_49CA60`, `sub_49CB30`
/// and `sub_49CC30` on the same object, then return 2.
pub fn sub_49cd30(this: i32, mut step: impl FnMut(usize, i32)) -> i32 {
    step(0, this);
    step(1, this);
    step(2, this);
    step(3, this);
    2
}

/// Four-dword event record filled by `sub_4510F0` in `sub_49FDC0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event49FDC0 {
    pub dwords: [i32; 4],
}

/// `sub_49FDC0` (0x0049FDC0): `sub_4510F0(0, &dword_7C4CDC, &event, 0)`
/// initialises the event, dword 3 becomes `a1`, `sub_451320(event, 0x7F)`
/// consumes it and `sub_42E0F0(21, ...)` is returned.
pub fn sub_49fdc0(
    a1: i32,
    init: impl FnOnce() -> Event49FDC0,
    apply: impl FnOnce(&mut Event49FDC0, i32),
    finalize: impl FnOnce(i32) -> i32,
) -> i32 {
    let mut event = init();
    event.dwords[3] = a1;
    apply(&mut event, 0x7f);
    finalize(21)
}

/// `sub_4A0920` (0x004A0920): always probe `sub_4819F0()` and clear `*out`;
/// `a1 == 3` runs `sub_4A1670()` and returns 2.  Other values except 1 return
/// 0.  For 1: only probe 0 runs `sub_484600`, `sub_4518E0(handle)` and, on a
/// non-zero answer, `sub_451510(handle)`.  Then `sub_4A1670()` runs and 2 is
/// returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a0920(
    a1: i32,
    out: &mut u8,
    probe: impl FnOnce() -> i32,
    prepare: impl FnOnce() -> i32,
    mut test: impl FnMut(i32) -> i32,
    mut accept: impl FnMut(i32),
    finish: impl FnOnce(),
) -> i32 {
    let p = probe();
    *out = 0;
    if a1 == 3 {
        finish();
        return 2;
    }
    if a1 != 1 {
        return 0;
    }
    if p == 0 {
        let handle = prepare();
        if test(handle) != 0 {
            accept(handle);
        }
    }
    finish();
    2
}

/// State written by `sub_4A12B0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4A12B0 {
    pub dword_72b6d0: i32,
    pub dword_72b6d4: i32,
    pub dword_72b6dc: i32,
    pub dword_72b6e0: i32,
}

/// `sub_4A12B0` (0x004A12B0): if `sub_4F2F80()` or `sub_4F3070()` is
/// non-zero use resources 0x3E2, 0x3E3, 0x2FB, 0x2FC into
/// `dword_72B6D0/D4/DC/E0` and register count 2 with callback 0x4A11D0.
/// When both are zero use 0x3E4 -> D0 and 0x32E -> DC, register count 1 with
/// callback 0x4A1180.  Returns 0.
pub fn sub_4a12b0(
    state: &mut State4A12B0,
    probe_a: impl FnOnce() -> i32,
    probe_b: impl FnOnce() -> i32,
    mut lookup: impl FnMut(i32) -> i32,
    mut register: impl FnMut(&State4A12B0, i32, i32) -> i32,
) -> i32 {
    if probe_a() != 0 || probe_b() != 0 {
        state.dword_72b6d0 = lookup(0x3e2);
        state.dword_72b6d4 = lookup(0x3e3);
        state.dword_72b6dc = lookup(0x2fb);
        state.dword_72b6e0 = lookup(0x2fc);
        register(state, 2, 0x004a_11d0);
    } else {
        state.dword_72b6d0 = lookup(0x3e4);
        state.dword_72b6dc = lookup(0x32e);
        register(state, 1, 0x004a_1180);
    }
    0
}

/// Word-addressed object handled by `sub_4A75F0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout4A75F0 {
    pub words: [i16; 65],
}

impl Default for Layout4A75F0 {
    fn default() -> Self {
        Self { words: [0; 65] }
    }
}

/// `sub_4A75F0` (0x004A75F0): sample buttons in the fixed order "but4"
/// (word +124), "but5" (+126), "32bi" (+120), "dda3" (+128), clear word +122,
/// zero the five dwords +100..+116, call `sub_4A6BC0(a1)` and return
/// `sub_4A6B20(a1)`.
pub fn sub_4a75f0(
    a1: i32,
    obj: &mut Layout4A75F0,
    mut sample: impl FnMut(&str) -> i32,
    prepare: impl FnOnce(i32),
    tail: impl FnOnce(i32) -> i32,
) -> i32 {
    obj.words[62] = sample("but4") as i16;
    obj.words[63] = sample("but5") as i16;
    obj.words[61] = 0;
    obj.words[60] = sample("32bi") as i16;
    obj.words[64] = sample("dda3") as i16;
    for word in &mut obj.words[50..60] {
        *word = 0;
    }
    prepare(a1);
    tail(a1)
}

/// `sub_4A80C0` (0x004A80C0): 9 rounds, each reading three samples from
/// `sub_534620()` and sign-extending them from int16.  Sample one fills
/// `dword_741480[i]`, sample two fills `dword_7414A4[i]`, and sample three
/// overwrites the single `dword_7414C8` (the decompiled loop has no index on
/// that last global).  Returns `a1`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State4A80C0 {
    pub first: [i32; 9],
    pub second: [i32; 9],
    pub scalar: i32,
}

pub fn sub_4a80c0(a1: i32, mut sample: impl FnMut() -> i32, state: &mut State4A80C0) -> i32 {
    for i in 0..9 {
        state.first[i] = (sample() as i16) as i32;
        state.second[i] = (sample() as i16) as i32;
        state.scalar = (sample() as i16) as i32;
    }
    a1
}

/// Object used by `sub_4BC940`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Object4BC940 {
    pub byte_59: u8,
    pub word_5e: i16,
    pub dword_5a: i32,
    pub word_0c: i16,
    pub word_0e: i16,
}

/// `sub_4BC940` (0x004BC940): when no special mode, `byte_59 != 0` and
/// `word_5e != 2`, read index `dword_5a >> 16`; when (word_0c, word_0e)
/// differs from the pair in the table (`word_5B9258`, `word_5B926E`), write
/// both words and rebuild: `word_5e == 2` runs the two-path branch, otherwise
/// the single-path branch.  Returns 0.
pub fn sub_4bc940(
    gate: i32,
    obj: &mut Object4BC940,
    table: &[(i16, i16)],
    mut on_two: impl FnMut(&mut Object4BC940),
    mut on_other: impl FnMut(&mut Object4BC940),
) -> i32 {
    if gate != 0 || obj.byte_59 == 0 || obj.word_5e == 2 {
        return 0;
    }
    let index = obj.dword_5a >> 16;
    if index < 0 {
        return 0;
    }
    let Some(&(word_0c, word_0e)) = table.get(index as usize) else {
        return 0;
    };
    if obj.word_0e == word_0e && obj.word_0c == word_0c {
        return 0;
    }
    obj.word_0c = word_0c;
    obj.word_0e = word_0e;
    if obj.word_5e == 2 {
        on_two(obj);
    } else {
        on_other(obj);
    }
    0
}

/// Word-addressed object handled by `sub_4BE220`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout4BE220 {
    pub words: [i16; 86],
}

impl Default for Layout4BE220 {
    fn default() -> Self {
        Self { words: [0; 86] }
    }
}

/// `sub_4BE220` (0x004BE220): fill words +148/+150/+156/+152/+154/+158/+160
/// from `sub_534620` for "uda1", "dda1", "dda3", "uda2", "dda2", "bdn1",
/// "bup1"; when word +168 is zero copy word +12 into it and clear +166; clear
/// +164 and +162; call `sub_4A5700(0,1,0)`.  Walk `dword_741404` entries via
/// `sub_4A5850(0, i, 0, 0)`; when entry[122] matches `dword_7C4D24` (or is 1
/// in mode 1) and `(dword +96 >> 16) <= i`, store
/// `i - word(+98) + 1` into word +162 and return `a1`.  A null entry returns
/// 0; exhausting the count returns the count.
#[allow(clippy::too_many_arguments)]
pub fn sub_4be220(
    a1: i32,
    obj: &mut Layout4BE220,
    mode_one: bool,
    dword_7c4d24: i32,
    count: i32,
    mut sample: impl FnMut(&str) -> i32,
    setup: impl FnOnce(),
    mut lookup: impl FnMut(i32) -> Option<i32>,
) -> i32 {
    let targets = [74usize, 75, 78, 76, 77, 79, 80];
    let names = ["uda1", "dda1", "dda3", "uda2", "dda2", "bdn1", "bup1"];
    for (target, name) in targets.iter().zip(names.iter()) {
        obj.words[*target] = sample(name) as i16;
    }
    if obj.words[84] == 0 {
        obj.words[84] = obj.words[6];
        obj.words[83] = 0;
    }
    obj.words[82] = 0;
    obj.words[81] = 0;
    setup();
    let mut i = 0i32;
    while i < count {
        let Some(value) = lookup(i) else {
            return 0;
        };
        if (value == dword_7c4d24 || (mode_one && value == 1)) && (obj.words[49] as i32) <= i {
            obj.words[81] = (i - obj.words[49] as i32 + 1) as i16;
            return a1;
        }
        i += 1;
    }
    i
}

/// State written by `sub_4C0170`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4C0170 {
    pub dword_741cc8: i32,
    pub dword_741ccc: i32,
    pub dword_741cd0_0: i32,
    pub dword_741d68: i32,
}

/// `sub_4C0170` table base and stride (bytes): entry `i` is at
/// `0x7C3E88 + 136 * i`, and the name string starts at +4.
pub const SUB_4C0170_TABLE: usize = 0x007c_3e88;
pub const SUB_4C0170_STRIDE: usize = 136;

/// `sub_4C0170` (0x004C0170): no-op when `entry_index == -1`.  Otherwise
/// set `dword_741CC8 = sub_4C0290()`, `dword_741D68 = 1`,
/// `dword_741CCC = 0`, `dword_741CD0[0] = 0`, call `sub_4C0410`, test the
/// table name at `0x7C3E88 + 136*index + 4` for "Microsoft": if present call
/// `sub_46E3D0(0x10)`, else call `sub_46E9D0` with the high words of the two
/// per-index dword entries.
#[allow(clippy::too_many_arguments)]
pub fn sub_4c0170(
    entry_index: i32,
    table: &[u8],
    state: &mut State4C0170,
    value_of: impl FnOnce() -> i32,
    fill: impl FnOnce(),
    is_microsoft: impl FnOnce(&[u8]) -> bool,
    mut on_microsoft: impl FnMut(i32),
    mut on_other: impl FnMut(i32, i32),
    dword_741cd4_hi: i32,
    dword_741cd0_hi: i32,
) {
    if entry_index == -1 {
        return;
    }
    state.dword_741cc8 = value_of();
    state.dword_741d68 = 1;
    state.dword_741ccc = 0;
    state.dword_741cd0_0 = 0;
    fill();
    if entry_index < 0 {
        return;
    }
    let offset = SUB_4C0170_TABLE
        .wrapping_add(SUB_4C0170_STRIDE.wrapping_mul(entry_index as usize))
        .wrapping_add(4);
    let is_ms = table
        .get(offset..)
        .map(|tail| is_microsoft(tail))
        .unwrap_or(false);
    if is_ms {
        on_microsoft(0x10);
    } else {
        on_other(dword_741cd4_hi, dword_741cd0_hi);
    }
}

/// `sub_4C0630` (0x004C0630): when `sub_4C14E0(a1) == 0` return 0.  Take the
/// integer part of `sub_4C18C0()`, return 0 when it is zero.  Compute
/// `v14 = 900 - 2*z` clamped from below at 200 using the decompiled unsigned
/// test, and `v38 = min(16*z + 7000, 10000)`; `v10 = 45` when `a3 > 0`
/// otherwise 315.  `a2 == 0` halves both v38 and v14 (v14 by logical shift);
/// `a2 == 2` halves v38 only.  Call `sub_4C1760(&v10, &v14, &v38)`.
pub fn sub_4c0630(
    a2: i32,
    a3: i32,
    a1: i32,
    mut gate: impl FnMut(i32) -> i32,
    mut zoom: impl FnMut() -> f32,
    mut apply: impl FnMut(i32, i32, i32),
    out: &mut [i32; 3],
) -> i32 {
    if gate(a1) == 0 {
        return 0;
    }
    let z = zoom() as i32;
    if z == 0 {
        return 0;
    }
    let mut v14 = 0x384i32.wrapping_sub(z.wrapping_mul(2));
    if (v14 as u32) < 0xc8 {
        v14 = 0xc8;
    }
    let mut v38 = z.wrapping_shl(4).wrapping_add(0x1b58);
    if v38 > 0x2710 {
        v38 = 0x2710;
    }
    let v10 = if a3 > 0 { 0x2d } else { 0x13b };
    if a2 == 0 {
        v38 >>= 1;
        v14 = ((v14 as u32) >> 1) as i32;
    }
    if a2 == 2 {
        v38 >>= 1;
    }
    apply(v10, v14, v38);
    out[0] = v10;
    out[1] = v14;
    out[2] = v38;
    0
}

/// State written by `sub_4C2820`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4C2820 {
    pub dword_5c3930: i32,
    pub dword_5c3934: i32,
}

/// `sub_4C2820` (0x004C2820): call `sub_49D850`, `sub_420470`, `sub_4206B0`
/// and `sub_4ECA90`; copy `dword_741D74/D78` into `dword_5C3930/34`; call
/// `sub_4C1A50`, `sub_4C1EA0`, `sub_534470`, `sub_534570`; return the last
/// call's value.  `step(index, &state)` is invoked at every call site (the
/// state is already updated for stages 4..8).
pub fn sub_4c2820(
    state: &mut State4C2820,
    new_3930: i32,
    new_3934: i32,
    mut step: impl FnMut(usize, &State4C2820) -> i32,
) -> i32 {
    for stage in 0..4 {
        step(stage, state);
    }
    state.dword_5c3930 = new_3930;
    state.dword_5c3934 = new_3934;
    let mut result = 0;
    for stage in 4..8 {
        result = step(stage, state);
    }
    result
}

/// State written by `sub_4C6250`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4C6250 {
    pub dword_7c4b28: i32,
    pub dword_7c3c14: i32,
}

/// `sub_4C6250` (0x004C6250): call `sub_4FBF90(0x3C, 0x0D)`, then
/// `sub_474640`, `sub_4C2CA0`, `sub_54753E(dword_7C4BF0)`, `time()`,
/// `srand()`, dispatch on mode 0..4 to one of five routines, then store the
/// result of `sub_52C340()` into both `dword_7C4B28` and `dword_7C3C14` and
/// return `sub_4C6F40()`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4c6250(
    mode: i32,
    dword_7c4bf0: i32,
    dword_7c4ce4: i32,
    state: &mut State4C6250,
    mut prepare: impl FnMut(i32, i32),
    mut stage: impl FnMut(usize, i32),
    mut dispatch: impl FnMut(i32),
    mut timestamp: impl FnMut(i32) -> i32,
    mut finalize: impl FnMut(i32) -> i32,
) -> i32 {
    prepare(0x3c, 0x0d);
    stage(0, 0);
    stage(1, 0);
    stage(2, dword_7c4bf0);
    stage(3, 0);
    stage(4, 0);
    if (0..=4).contains(&mode) {
        dispatch(mode);
    }
    let value = timestamp(dword_7c4ce4);
    state.dword_7c4b28 = value;
    state.dword_7c3c14 = value;
    finalize(0x007c_3c04)
}

/// State used by `sub_4C6780`: `dword_7C3C00` flag, the 1577-dword block at
/// `dword_7C3C04` and the 967-dword block at `dword_7C3C10`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State4C6780 {
    pub dword_7c3c00: i32,
    pub dword_7c3c04: Vec<u32>,
    pub dword_7c3c10: Vec<u32>,
}

/// `sub_4C6780` (0x004C6780): save 967 dwords from `dword_7C3C10`; require
/// `sub_547DE0(a1) != 0` and `sub_5552E0(a1) <= 0x40D28`; zero 0x40D28 bytes
/// at `unk_782ED8`, load it with `sub_555300(a1, buffer)`, parse via
/// `sub_4C6E30(buffer)`.  On success copy 1577 dwords from the buffer to
/// `dword_7C3C04`, restore the 967-dword block, set `dword_7C3C00 = 1` and
/// return 1; every failure returns 0.
pub fn sub_4c6780(
    a1: i32,
    state: &mut State4C6780,
    gate: impl FnOnce(i32) -> i32,
    size: impl FnOnce(i32) -> u32,
    mut zero: impl FnMut(usize),
    mut fill: impl FnMut(i32, &mut State4C6780),
    parse: impl FnOnce(&State4C6780) -> i32,
    source: &[u32],
) -> i32 {
    let saved = state.dword_7c3c10.clone();
    if gate(a1) == 0 {
        return 0;
    }
    if size(a1) > 0x0004_0d28 {
        return 0;
    }
    zero(0x40d28);
    fill(a1, state);
    if parse(state) == 0 {
        return 0;
    }
    if state.dword_7c3c04.len() != 1577 || source.len() != 1577 || saved.len() != 967 {
        return 0;
    }
    state.dword_7c3c04.copy_from_slice(source);
    state.dword_7c3c10 = saved;
    state.dword_7c3c00 = 1;
    1
}

/// State written by `sub_4E7860`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4E7860 {
    pub dword_81dd14: i32,
}

/// `sub_4E7860` (0x004E7860): set `dword_81DD14 = 1`, run the setup that
/// allocates the two screen buffers (with the byte at 0x5C448C feeding the
/// alpha choice), then iterate outer = start..20 and inner = 0..15: sample
/// `sub_5558D0(outer*32, inner*32)` and address the slot at
/// `unk_81DD1C + 180*outer + 12*inner` for `sub_5334F0`.  Return the final
/// teardown result.
pub fn sub_4e7860(
    a1: i32,
    byte_5c448c: u8,
    start: i32,
    state: &mut State4E7860,
    mut setup: impl FnMut(i32, &mut State4E7860, u8),
    mut sample: impl FnMut(i32, i32),
    mut cell: impl FnMut(usize) -> i32,
    mut teardown: impl FnMut() -> i32,
) -> i32 {
    state.dword_81dd14 = 1;
    setup(a1, state, byte_5c448c);
    for outer in start..20 {
        for inner in 0..15 {
            sample(outer, inner);
            let index = 180 * outer as usize + 12 * inner as usize;
            let _ = cell(index);
        }
    }
    teardown()
}

/// State written by `sub_4E9E00`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4E9E00 {
    pub dword_821570: i32,
    pub lp_critical_section: i32,
    pub dword_826584: i32,
}

/// `sub_4E9E00` (0x004E9E00): release the three globals in order
/// (`dword_821570`, `lpCriticalSection`, `dword_826584`) through
/// `sub_555510`, clearing each after the release, then return
/// `sub_547C8C(0x82177C, 0x3C)`.
pub fn sub_4e9e00(
    state: &mut State4E9E00,
    mut release: impl FnMut(i32),
    tail: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    release(state.dword_821570);
    state.dword_821570 = 0;
    release(state.lp_critical_section);
    state.lp_critical_section = 0;
    release(state.dword_826584);
    state.dword_826584 = 0;
    tail(0x0082_177c, 0x3c)
}

/// `sub_4EAE90` (0x004EAE90): when `word_82650E == 0`, copy the 28-byte slot
/// at `unk_8217B8 + 28 * slot` into `a2` (returning the copy result), and
/// when `word_82650C != 0` and `dword_82651C != 2` additionally send
/// `sub_4FB400(0, a2, 28)`.  Otherwise return `a2`.
pub fn sub_4eae90(
    a2: i32,
    slot: i32,
    word_82650e: i32,
    word_82650c: i32,
    dword_82651c: i32,
    mut copy: impl FnMut(i32, i32, i32) -> i32,
    mut send: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    if word_82650e != 0 {
        return a2;
    }
    let result = copy(a2, slot, 0x1c);
    if word_82650c != 0 && dword_82651c != 2 {
        return send(0, a2, 0x1c);
    }
    result
}

/// State written by `sub_4EAF70`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State4EAF70 {
    pub word_82650e: i32,
    pub word_82650c: i32,
    pub dword_82651c: i32,
    pub word_8264ca: i32,
}

/// `sub_4EAF70` (0x004EAF70): when `word_82650E == 0`, enter the critical
/// section.  If the high word is non-negative and `sub_4FBBA0()` equals
/// `field4`, just leave.  Otherwise copy the 60-byte record to
/// `unk_82159C + 60 * field4`, set `word_8264CA = 1`, leave, and when
/// `word_82650C != 0 && dword_82651C != 2` send `(0, payload, 0x3C)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4eaf70(
    field4: i32,
    payload: &[u8; 60],
    state: &mut State4EAF70,
    high_word_nonnegative: bool,
    mut probe: impl FnMut() -> i16,
    mut enter: impl FnMut(),
    mut leave: impl FnMut(),
    mut copy: impl FnMut(i32, &[u8; 60]),
    mut send: impl FnMut(i32, &[u8; 60], usize) -> i32,
) -> i32 {
    if state.word_82650e != 0 {
        return 0;
    }
    enter();
    if high_word_nonnegative && probe() == field4 as i16 {
        leave();
        return 0;
    }
    copy(field4, payload);
    state.word_8264ca = 1;
    leave();
    if state.word_82650c != 0 && state.dword_82651c != 2 {
        return send(0, payload, 0x3c);
    }
    0
}

/// Offsets added to the `v8`-indexed base pointer for the three table
/// pointers selected by `sub_4EEA10`.
pub const SUB_4EEA10_OFFSETS: [usize; 3] = [2148, 2212, 2276];

/// `sub_4EEA10` (0x004EEA10): when `a4` is present, call
/// `sub_4EF310(a3, a4)` once, then for i in 0..256 select table 3/2/1/0 by
/// the byte at `a2 + 4*i + 3`: `<0x40 -> 3`, `<0x80 -> 2`, `<0xC4 -> 1`,
/// `!=0xFF -> 0`; call `sub_4EE950(entry, table, i)` for every selected
/// entry.  Returns the loop index 256.  Without `a4` nothing is dispatched.
pub fn sub_4eea10(
    a2: &[u8],
    a3: i32,
    a4: Option<&[u8; 16]>,
    mut select: impl FnMut(i32, &[u8; 16]) -> usize,
    mut handler: impl FnMut(usize, usize, usize),
) -> usize {
    let Some(a4) = a4 else {
        return 0;
    };
    let region = select(a3, a4);
    for i in 0..256 {
        let tier = a2.get(4 * i + 3).copied().unwrap_or(0xff);
        let table = if tier < 0x40 {
            3
        } else if tier < 0x80 {
            2
        } else if tier < 0xc4 {
            1
        } else if tier != 0xff {
            0
        } else {
            continue;
        };
        handler(i, table, region);
    }
    256
}

/// `sub_4F2F80` (0x004F2F80): if `sub_4F3000() != 0` return 1.  If
/// `sub_4F33A0() == 0` return 0.  Otherwise call the RAS enumeration with
/// initial size 412 and count 0; when either output is non-zero call
/// `sub_4F3490()` and return 1, else return 0.
pub fn sub_4f2f80(
    wsa: impl FnOnce() -> i32,
    load_ras: impl FnOnce() -> i32,
    mut enumerate: impl FnMut(i32, i32) -> (i32, i32),
    mut cleanup: impl FnMut(),
) -> i32 {
    if wsa() != 0 {
        return 1;
    }
    if load_ras() == 0 {
        return 0;
    }
    let (size, count) = enumerate(412, 0);
    if size != 0 || count != 0 {
        cleanup();
        1
    } else {
        0
    }
}

/// State written by `sub_4F33A0`: loaded RAS module handle and the six
/// procedure slots (`RasDialA`, `RasEnumConnectionsA`, `RasEnumEntriesA`,
/// `RasGetConnectStatusA`, `RasHangUpA`, `RasGetProjectionInfoA`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State4F33A0 {
    pub h_lib_module: i32,
    pub slots: [i32; 6],
}

/// `sub_4F33A0` (0x004F33A0): `sub_4F3350()` non-zero returns 1.  Load
/// RASAPI32: a null handle returns 0.  Otherwise resolve the six exports
/// with `GetProcAddress`, call `sub_4F3350()` again; non-zero returns 1,
/// zero calls `sub_4F3490()` and returns 0.
pub fn sub_4f33a0(
    state: &mut State4F33A0,
    mut loaded: impl FnMut(usize) -> bool,
    load_library: impl FnOnce() -> i32,
    mut get_proc: impl FnMut(i32, usize) -> i32,
    mut cleanup: impl FnMut(),
) -> i32 {
    if loaded(0) {
        return 1;
    }
    let handle = load_library();
    state.h_lib_module = handle;
    if handle == 0 {
        return 0;
    }
    for (slot, value) in state.slots.iter_mut().enumerate() {
        *value = get_proc(handle, slot);
    }
    if loaded(1) {
        return 1;
    }
    cleanup();
    0
}

/// `sub_4FBAB0` (0x004FBAB0): call `sub_54A790()`, then `sub_4FB960()`.
/// When that result is non-zero, busy-wait while `byte_5C3AD1 != 0`; return
/// the `sub_4FB960()` result either way.
pub fn sub_4fbab0(
    flag: &mut u8,
    pre: impl FnOnce(),
    try_init: impl FnOnce() -> i32,
    mut on_busy: impl FnMut(&mut u8),
) -> i32 {
    pre();
    let result = try_init();
    if result != 0 {
        while *flag != 0 {
            on_busy(flag);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_481d80_selects_valid_index_and_reports_only_changes() {
        let mut state = SelectionState48 {
            dword_5b7614: 3,
            dword_5b761c: 5,
        };
        let errors = RefCell::new(Vec::new());
        let after = RefCell::new(Vec::new());
        assert_eq!(
            sub_481d80(
                &mut state,
                10,
                || 3,
                |a, b| errors.borrow_mut().push((a, b)),
                |v| after.borrow_mut().push(v),
            ),
            0
        );
        assert_eq!(
            state,
            SelectionState48 {
                dword_5b7614: 3,
                dword_5b761c: -1,
            }
        );
        assert!(errors.borrow().is_empty());
        assert_eq!(*after.borrow(), vec![3]);

        // Same valid value does not report again.
        sub_481d80(
            &mut state,
            10,
            || 3,
            |a, b| errors.borrow_mut().push((a, b)),
            |v| after.borrow_mut().push(v),
        );
        assert!(errors.borrow().is_empty());

        // Changed valid value reports (36, 127).
        sub_481d80(
            &mut state,
            10,
            || 7,
            |a, b| errors.borrow_mut().push((a, b)),
            |v| after.borrow_mut().push(v),
        );
        assert_eq!(*errors.borrow(), vec![(0x24, 0x7f)]);
        assert_eq!(state.dword_5b7614, 7);

        // Invalid values store -1 without reporting.
        sub_481d80(
            &mut state,
            10,
            || 10,
            |_, _| panic!("invalid index must not report"),
            |v| after.borrow_mut().push(v),
        );
        assert_eq!(state.dword_5b7614, -1);
        assert_eq!(state.dword_5b761c, -1);
        assert_eq!(*after.borrow(), vec![3, 3, 7, -1]);
    }

    #[test]
    fn sub_482630_runs_extra_phase_after_the_same_selection() {
        let mut state = SelectionState48 {
            dword_5b7614: 2,
            dword_5b761c: 0,
        };
        let events = RefCell::new(Vec::new());
        sub_482630(
            &mut state,
            4,
            || 2,
            |a, b| events.borrow_mut().push(("error", a, b)),
            || events.borrow_mut().push(("extra", 0, 0)),
            |v| events.borrow_mut().push(("after", v, 0)),
        );
        assert_eq!(state.dword_5b7614, 2);
        assert_eq!(*events.borrow(), vec![("extra", 0, 0), ("after", 2, 0)]);

        let events = RefCell::new(Vec::new());
        sub_482630(
            &mut state,
            4,
            || -1,
            |_, _| panic!(),
            || events.borrow_mut().push(("extra", 0, 0)),
            |v| events.borrow_mut().push(("after", v, 0)),
        );
        assert_eq!(state.dword_5b7614, -1);
        assert_eq!(*events.borrow(), vec![("extra", 0, 0), ("after", -1, 0)]);
    }

    #[test]
    fn sub_482cf0_has_two_independent_bounded_indices() {
        let mut state = SelectionState48 {
            dword_5b7614: 5,
            dword_5b761c: 6,
        };
        let errors = RefCell::new(Vec::new());
        sub_482cf0(
            &mut state,
            3,
            10,
            || 2,
            || 9,
            |a, b| errors.borrow_mut().push((a, b)),
            || {},
            |_| {},
        );
        assert_eq!(state.dword_5b7614, 2);
        assert_eq!(state.dword_5b761c, -1);
        assert_eq!(*errors.borrow(), vec![(0x24, 0x7f)]);

        let errors = RefCell::new(Vec::new());
        sub_482cf0(
            &mut state,
            3,
            10,
            || 99,
            || 4,
            |a, b| errors.borrow_mut().push((a, b)),
            || {},
            |_| {},
        );
        assert_eq!(state.dword_5b7614, -1);
        assert_eq!(state.dword_5b761c, 4);
        assert_eq!(*errors.borrow(), vec![(0x24, 0x7f)]);

        let errors = RefCell::new(Vec::new());
        sub_482cf0(
            &mut state,
            3,
            10,
            || -1,
            || 10,
            |a, b| errors.borrow_mut().push((a, b)),
            || {},
            |_| {},
        );
        assert_eq!(state.dword_5b7614, -1);
        assert_eq!(state.dword_5b761c, -1);
        assert!(errors.borrow().is_empty());
    }

    #[test]
    fn sub_484a70_dispatches_modes_and_maps_failure_cleanup() {
        let seen = RefCell::new(Vec::new());
        let result = sub_484a70(
            0x1234,
            0x55,
            false,
            1,
            |mode, a1, a2| {
                seen.borrow_mut().push((mode, a1, a2));
                9
            },
            |_, _, _| panic!(),
            |_| panic!(),
            false,
            || panic!(),
            || panic!(),
        );
        assert_eq!(result, 0);
        assert!(seen.borrow().is_empty());

        let errors = RefCell::new(Vec::new());
        let cleanups = RefCell::new(0);
        let result = sub_484a70(
            0x1234,
            0x55,
            true,
            3,
            |mode, a1, a2| {
                seen.borrow_mut().push((mode, a1, a2));
                9
            },
            |a, b, c| errors.borrow_mut().push((a, b, c)),
            |_| panic!(),
            false,
            || *cleanups.borrow_mut() += 1,
            || panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(*seen.borrow(), vec![(3, 0x1234, 0x55)]);
        assert_eq!(*errors.borrow(), vec![(0x25, 0x7f, 0x55)]);
        assert_eq!(*cleanups.borrow(), 1);

        let cleanups = RefCell::new(0);
        let result = sub_484a70(
            1,
            2,
            true,
            4,
            |_, _, _| 9,
            |_, _, _| {},
            |v| {
                assert_eq!(v, 9);
                (2, true)
            },
            true,
            || *cleanups.borrow_mut() += 1,
            || panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(*cleanups.borrow(), 1);

        let cleanups = RefCell::new(0);
        let result = sub_484a70(
            1,
            2,
            true,
            4,
            |_, _, _| 9,
            |_, _, _| {},
            |_| (5, false),
            true,
            || *cleanups.borrow_mut() += 1,
            || panic!(),
        );
        assert_eq!(result, 5);
        assert_eq!(*cleanups.borrow(), 0);

        let mode6 = RefCell::new(0);
        let result = sub_484a70(
            1,
            2,
            true,
            6,
            |_, _, _| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            false,
            || panic!(),
            || *mode6.borrow_mut() += 1,
        );
        assert_eq!(result, 2);
        assert_eq!(*mode6.borrow(), 1);
    }

    #[test]
    fn sub_4866b0_probe_branches_and_resource_ids() {
        let out = RefCell::new(9u8);
        let resets = RefCell::new(Vec::new());
        let ids = RefCell::new(Vec::new());
        let registers = RefCell::new(Vec::new());
        let mut stored = 0;
        let result = sub_4866b0(
            1,
            &mut out.borrow_mut(),
            || 0,
            0x77,
            |v| resets.borrow_mut().push(v),
            || 1,
            |id| {
                ids.borrow_mut().push(id);
                0x66
            },
            |a, b, c| {
                registers.borrow_mut().push((a, b, c));
                0
            },
            &mut stored,
        );
        assert_eq!(result, 0);
        assert_eq!(*out.borrow(), 0);
        assert_eq!(*ids.borrow(), vec![0x24d]);
        assert_eq!(*registers.borrow(), vec![(2, 0x100, 0)]);
        assert_eq!(stored, 0x66);
        assert!(resets.borrow().is_empty());

        let mut stored = 0;
        let result = sub_4866b0(
            1,
            &mut out.borrow_mut(),
            || 0,
            0x77,
            |v| resets.borrow_mut().push(v),
            || 0,
            |id| {
                ids.borrow_mut().push(id);
                0x88
            },
            |_, _, _| 0,
            &mut stored,
        );
        assert_eq!(result, 0);
        assert_eq!(*ids.borrow(), vec![0x24d, 0x24e]);
        assert_eq!(stored, 0x88);

        let result = sub_4866b0(
            3,
            &mut out.borrow_mut(),
            || 5,
            0x77,
            |v| resets.borrow_mut().push(v),
            || panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            &mut stored,
        );
        assert_eq!(result, 0);
        assert_eq!(*resets.borrow(), vec![0x77]);

        let result = sub_4866b0(
            1,
            &mut out.borrow_mut(),
            || 1,
            0x77,
            |v| resets.borrow_mut().push(v),
            || panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            &mut stored,
        );
        assert_eq!(result, 0);
        assert_eq!(*resets.borrow(), vec![0x77, 0x77]);

        let result = sub_4866b0(
            2,
            &mut out.borrow_mut(),
            || 9,
            0x77,
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            &mut stored,
        );
        assert_eq!(result, 0);
        assert_eq!(*out.borrow(), 0);
    }

    #[test]
    fn sub_487bc0_flags_and_copies_nineteen_dwords() {
        let mut fog = [0x80u8; 12];
        let mut cascade = [0u8; 12];
        let touch = RefCell::new(0);
        let src: [u32; 19] = std::array::from_fn(|i| 0x100 + i as u32);
        let mut dst = [0u32; 19];
        assert_eq!(
            sub_487bc0(
                0,
                &mut fog,
                &mut cascade,
                || *touch.borrow_mut() += 1,
                &mut dst,
                &src,
            ),
            0
        );
        assert_eq!(fog[8], 0x81);
        assert_eq!(cascade[8], 0x81);
        assert_eq!(*touch.borrow(), 1);
        assert_eq!(dst, src);

        let mut fog = [0u8; 12];
        let mut cascade = [0u8; 12];
        let mut dst = [0u32; 19];
        sub_487bc0(2, &mut fog, &mut cascade, || {}, &mut dst, &src);
        assert_eq!(fog[8], 0);
        assert_eq!(cascade[8], 0);
        assert_eq!(dst, src);
    }

    #[test]
    fn sub_488960_allocates_appends_count_children_and_cleans_up() {
        let mut out = 0;
        let appends = RefCell::new(Vec::new());
        let result = sub_488960(
            &mut out,
            0x33,
            || 2,
            |a3| {
                assert_eq!(a3, 0x33);
                Some(0x1000)
            },
            |root| {
                appends.borrow_mut().push(root);
                true
            },
            |_| panic!(),
        );
        assert_eq!(result, 1);
        assert_eq!(out, 0x1000);
        assert_eq!(*appends.borrow(), vec![0x1000, 0x1000]);

        let mut out = 0;
        let freed = RefCell::new(Vec::new());
        let result = sub_488960(
            &mut out,
            0x33,
            || 2,
            |_| Some(0x2000),
            |_| false,
            |root| freed.borrow_mut().push(root),
        );
        assert_eq!(result, 0);
        assert_eq!(*freed.borrow(), vec![0x2000]);

        let mut out = 7;
        let result = sub_488960(
            &mut out,
            0x33,
            || panic!("count must not be read when allocation fails"),
            |_| None,
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn sub_489200_allocates_strlen_plus_one_and_registers_the_copy() {
        let mut dst = [0xeeu8; 16];
        let mut sizes = vec![];
        let seen = RefCell::new(Vec::new());
        let result = sub_489200(
            b"AB\0tail",
            &mut dst,
            |size| {
                sizes.push(size);
                true
            },
            7,
            |copy, a4| {
                seen.borrow_mut().push((copy.to_vec(), a4));
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(sizes, vec![3]);
        assert_eq!(&dst[..4], &[b'A', b'B', 0, 0xee]);
        assert_eq!(*seen.borrow(), vec![(vec![b'A', b'B', 0], 7)]);

        let mut dst2 = [0u8; 8];
        assert_eq!(
            sub_489200(
                b"ABC\0",
                &mut dst2,
                |size| {
                    assert_eq!(size, 4);
                    false
                },
                7,
                |_, _| panic!("register must not run when allocation fails"),
            ),
            0
        );
    }

    #[test]
    fn sub_48cfa0_chooses_fill_and_dispatch_flag_with_fixed_40_byte_copy() {
        let src: [u8; 40] = std::array::from_fn(|i| i as u8);
        let mut dst = [0u8; 40];
        let events = RefCell::new(Vec::new());
        let result = sub_48cfa0(
            1,
            0x55,
            0x77,
            |flag| events.borrow_mut().push(("fill", flag, 0)),
            &mut dst,
            &src,
            |flag, value, third| {
                events.borrow_mut().push(("dispatch", flag, value));
                assert_eq!(third, 0);
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(dst, src);
        assert_eq!(
            *events.borrow(),
            vec![("fill", 0, 0), ("dispatch", 1, 0x77)]
        );

        let mut dst = [0u8; 40];
        let events = RefCell::new(Vec::new());
        let result = sub_48cfa0(
            0,
            0x56,
            0x78,
            |flag| events.borrow_mut().push(("fill", flag, 0)),
            &mut dst,
            &src,
            |flag, value, _| events.borrow_mut().push(("dispatch", flag, value)),
        );
        assert_eq!(result, 0x56);
        assert_eq!(dst, src);
        assert_eq!(
            *events.borrow(),
            vec![("fill", 1, 0), ("dispatch", 0, 0x78)]
        );
    }

    #[test]
    fn sub_48e3e0_clears_state_and_installs_callbacks_conditionally() {
        let mut state = State48E3E0 {
            dword_728ce0: 1,
            dword_728ce4: 2,
            dword_728cd4: 3,
            dword_728cd8: 4,
            dword_728cdc: 5,
        };
        let mut field5c = 0;
        let mut field84 = 0;
        let mut location = 0;
        let lookups = RefCell::new(Vec::new());
        let pairs = RefCell::new(Vec::new());
        let result = sub_48e3e0(
            &mut state,
            Some((&mut field5c, &mut field84)),
            Some(&mut location),
            |id| {
                lookups.borrow_mut().push(id);
                0x1234
            },
            0x66,
            0x77,
            |a, b| pairs.borrow_mut().push((a, b)),
        );
        assert_eq!(result, 0);
        assert_eq!(
            (
                state.dword_728ce0,
                state.dword_728cd4,
                state.dword_728cd8,
                state.dword_728cdc
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(*lookups.borrow(), vec![0x144]);
        assert_eq!(field5c, 0x1234);
        assert_eq!(field84, 0x0048_e350);
        assert_eq!(location, 0x0048_e300);
        assert_eq!(*pairs.borrow(), vec![(0x66, 0x77)]);

        // Missing B00 still runs the pair call and leaves the callback slots.
        let mut state = State48E3E0::default();
        let mut location = 0x99;
        let pairs = RefCell::new(Vec::new());
        sub_48e3e0(
            &mut state,
            None,
            Some(&mut location),
            |_| panic!(),
            1,
            2,
            |a, b| pairs.borrow_mut().push((a, b)),
        );
        assert_eq!(*pairs.borrow(), vec![(1, 2)]);
        assert_eq!(location, 0x0048_e300);
    }

    #[test]
    fn sub_48f930_and_sub_48fe10_drive_option_car_modes_and_callbacks() {
        let mut state = UiModeState48::default();
        let mut b = 0;
        let mut c = 0;
        let assists = RefCell::new(Vec::new());
        let result = sub_48f930(
            1,
            0x5000,
            &mut state,
            Some(0x10),
            Some(0x20),
            None,
            None,
            0x33,
            |_| panic!(),
            |_| panic!(),
            |a, b| assists.borrow_mut().push((a, b)),
        );
        assert_eq!(result, 0);
        assert_eq!(state.field28, 0x5000);
        assert_eq!(*assists.borrow(), vec![(Some(0x10), Some(0x20))]);
        assert_eq!((b, c), (0, 0));

        let mut state = UiModeState48::default();
        let calls = RefCell::new(Vec::new());
        sub_48f930(
            3,
            0x5000,
            &mut state,
            None,
            None,
            Some(&mut b),
            Some(&mut c),
            7,
            |idx| {
                calls.borrow_mut().push(("table", idx));
                0x4321
            },
            |value| {
                calls.borrow_mut().push(("lookup", value));
                0x7777
            },
            |_, _| {},
        );
        assert_eq!(state.field28, 0);
        assert_eq!(b, 0x7777);
        assert_eq!(c, 0x7777);
        assert_eq!(
            calls.borrow()[..3],
            [("table", 7), ("lookup", 0x4321), ("lookup", 0x4321)]
        );

        let mut state = UiModeState48::default();
        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_48fe10(2, 0x6000, &mut state, Some(1), Some(2), |a, b| seen
                .borrow_mut()
                .push((a, b)),),
            0
        );
        assert_eq!(state.field28, 0x6000);
        assert_eq!(*seen.borrow(), vec![(Some(1), Some(2))]);

        let mut state = UiModeState48::default();
        sub_48fe10(0, 0x6000, &mut state, None, None, |_, _| {});
        assert_eq!(state.field28, 0);
    }

    #[test]
    fn sub_492760_orders_five_stages_and_gates_the_third() {
        let stages = RefCell::new(Vec::new());
        let result = sub_492760(0x99, |stage, table| {
            stages.borrow_mut().push((stage, table));
            if stage == 4 {
                0x55
            } else if stage == 2 {
                0
            } else {
                0
            }
        });
        assert_eq!(result, 0x55);
        assert_eq!(
            *stages.borrow(),
            vec![(0, 0x99), (1, 0x99), (2, 0x99), (4, 0x99)]
        );

        let stages = RefCell::new(Vec::new());
        sub_492760(0x99, |stage, table| {
            stages.borrow_mut().push((stage, table));
            if stage == 2 {
                1
            } else {
                0
            }
        });
        assert_eq!(
            *stages.borrow(),
            vec![(0, 0x99), (1, 0x99), (2, 0x99), (3, 0x99), (4, 0x99)]
        );
    }

    #[test]
    fn sub_4933c0_replaces_result_only_when_gate_is_set_and_stores_it() {
        let mut state = State4933C0::default();
        let stages = RefCell::new(Vec::new());
        let result = sub_4933c0(0x77, &mut state, |stage, table| {
            stages.borrow_mut().push((stage, table));
            match stage {
                1 => 0x11,
                3 => 0,
                _ => 0,
            }
        });
        assert_eq!(result, 0x11);
        assert_eq!(state.dword_729430, 0x11);
        assert_eq!(
            *stages.borrow(),
            vec![
                (0, 0x77),
                (1, 0x77),
                (2, 0x77),
                (3, 0x77),
                (5, 0x77),
                (6, 0x77),
                (7, 0x77)
            ]
        );

        let mut state = State4933C0::default();
        let result = sub_4933c0(0x77, &mut state, |stage, _| {
            if stage == 3 {
                1
            } else if stage == 4 {
                0x22
            } else {
                0
            }
        });
        assert_eq!(result, 0x22);
        assert_eq!(state.dword_729430, 0x22);
    }

    #[test]
    fn sub_496400_uses_the_70_dword_stride_and_restores_on_diff() {
        let mut table = vec![[0i32; 70]; 4];
        table[2][0] = 6;
        table[2][6] = 0xabc;
        let src: Vec<u8> = (0..0xf1c).map(|i| (i & 0xff) as u8).collect();
        let mut dst = vec![0u8; 0xf1c];
        let seen = RefCell::new(Vec::new());
        let result = sub_496400(
            (1 << 16) + 7,
            (1 << 16) + 1,
            &table,
            |value| {
                seen.borrow_mut().push(value);
                value == 0xabc
            },
            5,
            6,
            0x1234,
            &mut dst,
            &src,
            |a1| {
                assert_eq!(a1, 0x1234);
            },
        );
        assert_eq!(result, 0);
        assert_eq!(*seen.borrow(), vec![0xabc]);
        assert_eq!(dst, src);

        let mut dst = vec![0xeeu8; 0xf1c];
        let result = sub_496400(
            (1 << 16) + 7,
            (1 << 16) + 1,
            &table,
            |_| false,
            5,
            6,
            0,
            &mut dst,
            &src,
            |_| panic!(),
        );
        assert_eq!(result, 0);
        assert!(dst.iter().all(|&b| b == 0xee));
    }

    #[test]
    fn sub_497cf0_saves_and_restores_both_arrays_and_returns_7_or_2() {
        let mut a = [0xaau8; 66];
        let mut b = [0xbbu8; 98];
        let result = sub_497cf0(
            || 1,
            |a, b| {
                a[0] = 1;
                b[0] = 2;
            },
            |_, _, _| panic!(),
            &mut a,
            &mut b,
        );
        assert_eq!(result, 7);
        assert_eq!(a, [0xaau8; 66]);
        assert_eq!(b, [0xbbu8; 98]);

        let mut a = [0xaau8; 66];
        let mut b = [0xbbu8; 98];
        let error = RefCell::new(Vec::new());
        let result = sub_497cf0(
            || 0,
            |_, _| panic!(),
            |code, a, b| {
                error.borrow_mut().push(code);
                a[0] = 3;
                b[0] = 4;
            },
            &mut a,
            &mut b,
        );
        assert_eq!(result, 2);
        assert_eq!(*error.borrow(), vec![0x24c]);
        assert_eq!(a, [0xaau8; 66]);
        assert_eq!(b, [0xbbu8; 98]);
    }

    #[test]
    fn sub_49ae70_looks_up_three_ids_and_registers_count_two() {
        let mut state = State49AE70::default();
        let ids = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        let result = sub_49ae70(
            &mut state,
            |id| {
                ids.borrow_mut().push(id);
                0x100 + id
            },
            |s, args| {
                registered.borrow_mut().push((*s, args));
                0
            },
        );
        assert_eq!(result, 2);
        assert_eq!(*ids.borrow(), vec![0x2fb, 0x2fc, 0x378]);
        assert_eq!(state.dword_72b3d8, 0x3fb);
        assert_eq!(state.dword_72b3dc, 0x3fc);
        assert_eq!(state.dword_72b3e0, 0x478);
        assert_eq!(registered.borrow()[0].1, [1, 2, 0, 0x0049_adf0]);
    }

    #[test]
    fn sub_49bd90_finds_the_first_hidden_entry_after_the_base() {
        let mut state = State49BD90::default();
        let seen = RefCell::new(Vec::new());
        let result = sub_49bd90(
            0x100,
            0x77,
            0x88,
            &mut state,
            |idx| {
                assert_eq!(idx, 0x88);
                -5
            },
            |a, b| {
                seen.borrow_mut().push(("count", a, b));
                4
            },
            |a| seen.borrow_mut().push(("setup", a, 0)),
            |a1| {
                assert_eq!(a1, 0x100);
                1
            },
            &[Some(0), Some(1), Some(1), Some(0)],
        );
        assert_eq!(result, 1);
        assert_eq!(state.dword_72b40c, 0x77);
        assert_eq!(state.dword_72b410, -5);
        assert_eq!(*seen.borrow(), vec![("count", 0x77, -5), ("setup", 1, 0)]);

        let mut state = State49BD90::default();
        let result = sub_49bd90(
            0x100,
            0,
            0,
            &mut state,
            |_| 3,
            |_, _| 5,
            |_| {},
            |_| 0,
            &[Some(0), Some(0), None],
        );
        assert_eq!(result, 2);

        let result = sub_49bd90(
            0x100,
            0,
            0,
            &mut state,
            |_| 3,
            |_, _| 3,
            |_| {},
            |_| 0,
            &[Some(0), Some(0), Some(0)],
        );
        assert_eq!(result, 3);
    }

    #[test]
    fn sub_49c330_dispatches_bits_in_order_for_both_rounds() {
        let calls = RefCell::new(Vec::new());
        let result = sub_49c330(
            0x77,
            0x88,
            0x33,
            true,
            |idx| {
                assert_eq!(idx, 0x88);
                3
            },
            |mode, sampled| {
                assert_eq!(mode, 0x77);
                assert_eq!(sampled, 3);
            },
            |round, key| {
                calls.borrow_mut().push(("lookup", key, round));
                if key == 0x33 {
                    Some((0x10, 3))
                } else {
                    Some((0x20, 3))
                }
            },
            |entry| if entry == 0x10 { 0b101 } else { 0b111 },
            |which, round| {
                calls.borrow_mut().push(("dispatch", which, round));
                if which == 1 && round == 1 {
                    0x55
                } else {
                    0x66
                }
            },
        );
        assert_eq!(result, 0x55);
        let log = calls.borrow();
        assert!(log.contains(&("lookup", 0x33, 0)));
        assert!(log.contains(&("dispatch", 0, 0)));
        assert!(log.contains(&("dispatch", 2, 0)));
        assert!(log.contains(&("lookup", 1, 0)));
        assert!(log.contains(&("dispatch", 0, 1)));
        assert!(log.contains(&("dispatch", 2, 1)));
        assert!(log.contains(&("dispatch", 1, 1)));

        // Without the second-round flag only round 0 runs its bits.
        let calls = RefCell::new(Vec::new());
        let result = sub_49c330(
            0,
            0,
            0,
            false,
            |_| 0,
            |_, _| {},
            |_, _| Some((0x10, 3)),
            |_| 0b111,
            |which, round| {
                calls.borrow_mut().push((which, round));
                0x40 + which
            },
        );
        assert_eq!(*calls.borrow(), vec![(0, 0), (2, 0), (1, 0)]);
        assert_eq!(result, 0x41);
    }

    #[test]
    fn sub_49cd30_calls_four_steps_and_returns_two() {
        let seen = RefCell::new(Vec::new());
        let result = sub_49cd30(0x55, |stage, this| {
            assert_eq!(this, 0x55);
            seen.borrow_mut().push(stage);
        });
        assert_eq!(result, 2);
        assert_eq!(*seen.borrow(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn sub_49fdc0_sets_event_dword_three_and_applies_127_then_finalizes_21() {
        let applied = RefCell::new(Vec::new());
        let result = sub_49fdc0(
            0x99,
            || Event49FDC0 {
                dwords: [1, 2, 3, 4],
            },
            |event, value| {
                applied.borrow_mut().push((event.dwords, value));
                event.dwords[0] = 7;
            },
            |code| {
                assert_eq!(code, 0x15);
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(*applied.borrow(), vec![([1, 2, 3, 0x99], 0x7f)]);
    }

    #[test]
    fn sub_4a0920_handles_probe_and_gated_prepare_test_accept() {
        let mut out = 9;
        let events = RefCell::new(Vec::new());
        let result = sub_4a0920(
            1,
            &mut out,
            || 0,
            || 0x10,
            |handle| {
                assert_eq!(handle, 0x10);
                1
            },
            |handle| events.borrow_mut().push(("accept", handle)),
            || events.borrow_mut().push(("finish", 0)),
        );
        assert_eq!(result, 2);
        assert_eq!(out, 0);
        assert_eq!(*events.borrow(), vec![("accept", 0x10), ("finish", 0)]);

        let mut out = 9;
        let events = RefCell::new(Vec::new());
        let result = sub_4a0920(
            1,
            &mut out,
            || 0,
            || 0x10,
            |_| 0,
            |_| panic!(),
            || events.borrow_mut().push(("finish", 0)),
        );
        assert_eq!(result, 2);
        assert_eq!(*events.borrow(), vec![("finish", 0)]);

        let mut out = 9;
        let events = RefCell::new(Vec::new());
        let result = sub_4a0920(
            1,
            &mut out,
            || 1,
            || 0x10,
            |_| panic!(),
            |_| panic!(),
            || events.borrow_mut().push(("finish", 0)),
        );
        assert_eq!(result, 2);
        assert_eq!(*events.borrow(), vec![("finish", 0)]);

        let mut out = 9;
        let result = sub_4a0920(
            3,
            &mut out,
            || 0,
            || 0x10,
            |_| panic!(),
            |_| panic!(),
            || {},
        );
        assert_eq!(result, 2);

        let mut out = 9;
        let events = RefCell::new(Vec::new());
        let result = sub_4a0920(
            2,
            &mut out,
            || 0,
            || 0x10,
            |_| panic!(),
            |_| panic!(),
            || events.borrow_mut().push(("finish", 0)),
        );
        assert_eq!(result, 0);
        assert_eq!(out, 0);
        assert!(events.borrow().is_empty());
    }

    #[test]
    fn sub_4a12b0_uses_four_lookups_only_when_either_probe_is_nonzero() {
        let mut state = State4A12B0::default();
        let ids = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        let result = sub_4a12b0(
            &mut state,
            || 0,
            || 1,
            |id| {
                ids.borrow_mut().push(id);
                ids.borrow().len() as i32
            },
            |s, count, callback| {
                registered.borrow_mut().push((*s, count, callback));
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(*ids.borrow(), vec![0x3e2, 0x3e3, 0x2fb, 0x2fc]);
        assert_eq!(state.dword_72b6d0, 1);
        assert_eq!(state.dword_72b6d4, 2);
        assert_eq!(state.dword_72b6dc, 3);
        assert_eq!(state.dword_72b6e0, 4);
        assert_eq!(registered.borrow()[0].1, 2);
        assert_eq!(registered.borrow()[0].2, 0x004a_11d0);

        let mut state = State4A12B0::default();
        let ids = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        let second_probe = RefCell::new(false);
        let result = sub_4a12b0(
            &mut state,
            || 1,
            || {
                second_probe.replace(true);
                0
            },
            |id| {
                ids.borrow_mut().push(id);
                id
            },
            |s, count, callback| {
                registered.borrow_mut().push((*s, count, callback));
                0
            },
        );
        assert_eq!(result, 0);
        assert!(!second_probe.into_inner());
        assert_eq!(*ids.borrow(), vec![0x3e2, 0x3e3, 0x2fb, 0x2fc]);
        assert_eq!(registered.borrow()[0].1, 2);

        let mut state = State4A12B0::default();
        let ids = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        sub_4a12b0(
            &mut state,
            || 0,
            || 0,
            |id| {
                ids.borrow_mut().push(id);
                id
            },
            |s, count, callback| {
                registered.borrow_mut().push((*s, count, callback));
                0
            },
        );
        assert_eq!(*ids.borrow(), vec![0x3e4, 0x32e]);
        assert_eq!(state.dword_72b6d0, 0x3e4);
        assert_eq!(state.dword_72b6dc, 0x32e);
        assert_eq!(registered.borrow()[0].1, 1);
        assert_eq!(registered.borrow()[0].2, 0x004a_1180);
    }

    #[test]
    fn sub_4a75f0_samples_named_words_zeros_five_dwords_and_tails() {
        let mut obj = Layout4A75F0::default();
        let names = RefCell::new(Vec::new());
        let events = RefCell::new(Vec::new());
        let result = sub_4a75f0(
            0x55,
            &mut obj,
            |name| {
                names.borrow_mut().push(name.to_string());
                match name {
                    "but4" => -2,
                    "but5" => 0x1234,
                    "32bi" => 7,
                    "dda3" => 0x18000,
                    _ => panic!("unexpected name"),
                }
            },
            |a1| events.borrow_mut().push(("prepare", a1)),
            |a1| {
                events.borrow_mut().push(("tail", a1));
                0x66
            },
        );
        assert_eq!(result, 0x66);
        assert_eq!(*names.borrow(), vec!["but4", "but5", "32bi", "dda3"]);
        assert_eq!(obj.words[62], -2);
        assert_eq!(obj.words[63], 0x1234);
        assert_eq!(obj.words[60], 7);
        assert_eq!(obj.words[64], 0x8000u16 as i16);
        assert_eq!(obj.words[61], 0);
        assert!(obj.words[50..60].iter().all(|&w| w == 0));
        assert_eq!(*events.borrow(), vec![("prepare", 0x55), ("tail", 0x55)]);
    }

    #[test]
    fn sub_4a80c0_sign_extends_each_sample_and_overwrites_scalar_each_round() {
        let mut state = State4A80C0::default();
        let counter = RefCell::new(0);
        let result = sub_4a80c0(
            0x77,
            || {
                let mut c = counter.borrow_mut();
                *c += 1;
                *c
            },
            &mut state,
        );
        assert_eq!(result, 0x77);
        assert_eq!(counter.into_inner(), 27);
        assert_eq!(state.first, [1, 4, 7, 10, 13, 16, 19, 22, 25]);
        assert_eq!(state.second, [2, 5, 8, 11, 14, 17, 20, 23, 26]);
        assert_eq!(state.scalar, 27);
    }

    #[test]
    fn sub_4bc940_updates_the_index_pair_and_chooses_the_rebuild_branch() {
        let table = [(0i16, 0i16), (1, 2), (0x12, 0x34)];
        let mut obj = Object4BC940 {
            byte_59: 1,
            word_5e: 3,
            dword_5a: 2 << 16,
            word_0c: 0,
            word_0e: 0,
        };
        let calls = RefCell::new(Vec::new());
        let result = sub_4bc940(
            0,
            &mut obj,
            &table,
            |_| calls.borrow_mut().push("two"),
            |_| calls.borrow_mut().push("other"),
        );
        assert_eq!(result, 0);
        assert_eq!(obj.word_0c, 0x12);
        assert_eq!(obj.word_0e, 0x34);
        assert_eq!(*calls.borrow(), vec!["other"]);

        // Same pair now: no write, no callback.
        let result = sub_4bc940(0, &mut obj, &table, |_| panic!(), |_| panic!());
        assert_eq!(result, 0);

        let mut obj = Object4BC940 {
            byte_59: 0,
            word_5e: 2,
            dword_5a: 2 << 16,
            word_0c: 0,
            word_0e: 0,
        };
        let result = sub_4bc940(0, &mut obj, &table, |_| panic!(), |_| panic!());
        assert_eq!(result, 0);
        assert_eq!(obj.word_0c, 0);

        let mut obj = Object4BC940 {
            byte_59: 1,
            word_5e: 2,
            dword_5a: 2 << 16,
            word_0c: 0,
            word_0e: 0,
        };
        let calls = RefCell::new(Vec::new());
        sub_4bc940(
            0,
            &mut obj,
            &table,
            |_| calls.borrow_mut().push("two"),
            |_| calls.borrow_mut().push("other"),
        );
        assert!(calls.borrow().is_empty());
        assert_eq!(obj.word_0c, 0);
    }

    #[test]
    fn sub_4be220_fills_seven_named_words_and_finds_matching_entry() {
        let mut obj = Layout4BE220::default();
        obj.words[49] = 2;
        let names = RefCell::new(Vec::new());
        let result = sub_4be220(
            0x55,
            &mut obj,
            true,
            99,
            5,
            |name| {
                names.borrow_mut().push(name.to_string());
                match name {
                    "uda1" => 1,
                    "dda1" => 2,
                    "dda3" => 3,
                    "uda2" => 4,
                    "dda2" => 5,
                    "bdn1" => 6,
                    "bup1" => 7,
                    _ => panic!(),
                }
            },
            || {},
            |i| if i == 3 { Some(1) } else { Some(0) },
        );
        assert_eq!(result, 0x55);
        assert_eq!(
            *names.borrow(),
            vec!["uda1", "dda1", "dda3", "uda2", "dda2", "bdn1", "bup1"]
        );
        assert_eq!(obj.words[74], 1);
        assert_eq!(obj.words[75], 2);
        assert_eq!(obj.words[78], 3);
        assert_eq!(obj.words[76], 4);
        assert_eq!(obj.words[77], 5);
        assert_eq!(obj.words[79], 6);
        assert_eq!(obj.words[80], 7);
        assert_eq!(obj.words[84], 0);
        assert_eq!(obj.words[82], 0);
        assert_eq!(obj.words[83], 0);
        assert_eq!(obj.words[81], 2); // i=3 - word[49]=2 + 1

        let mut obj = Layout4BE220::default();
        obj.words[84] = 0;
        obj.words[6] = 0x1234;
        let result = sub_4be220(0x55, &mut obj, false, 0, 3, |_| 0, || {}, |_| None);
        assert_eq!(result, 0);
        assert_eq!(obj.words[84], 0x1234);

        let mut obj = Layout4BE220::default();
        let result = sub_4be220(0x55, &mut obj, false, 99, 2, |_| 0, || {}, |_| Some(0));
        assert_eq!(result, 2);
    }

    #[test]
    fn sub_4c0170_gates_on_minus_one_and_tests_microsoft_at_stride_136() {
        let index = 2usize;
        let end = SUB_4C0170_TABLE + SUB_4C0170_STRIDE * (index + 1) + 16;
        let mut table = vec![0u8; end];
        let name = b"Microsoft\0";
        let name_offset = SUB_4C0170_TABLE + SUB_4C0170_STRIDE * index + 4;
        table[name_offset..name_offset + name.len()].copy_from_slice(name);
        let mut state = State4C0170::default();
        let events = RefCell::new(Vec::new());
        sub_4c0170(
            index as i32,
            &table,
            &mut state,
            || 0x1234,
            || events.borrow_mut().push(("fill", 0)),
            |tail| tail.starts_with(b"Microsoft\0"),
            |value| events.borrow_mut().push(("microsoft", value)),
            |_, _| panic!(),
            0x11,
            0x22,
        );
        assert_eq!(state.dword_741cc8, 0x1234);
        assert_eq!(state.dword_741d68, 1);
        assert_eq!(state.dword_741ccc, 0);
        assert_eq!(state.dword_741cd0_0, 0);
        assert_eq!(*events.borrow(), vec![("fill", 0), ("microsoft", 0x10)]);

        let mut state = State4C0170::default();
        sub_4c0170(
            -1,
            &table,
            &mut state,
            || panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            0,
            0,
        );
        assert_eq!(state, State4C0170::default());

        let mut table2 = vec![0u8; end];
        let name_offset = SUB_4C0170_TABLE + SUB_4C0170_STRIDE * index + 4;
        table2[name_offset..name_offset + 6].copy_from_slice(b"Other\0");
        let mut state = State4C0170::default();
        let events = RefCell::new(Vec::new());
        sub_4c0170(
            index as i32,
            &table2,
            &mut state,
            || 1,
            || {},
            |tail| tail.starts_with(b"Microsoft\0"),
            |_| panic!(),
            |a, b| events.borrow_mut().push(("other", a, b)),
            0x11,
            0x22,
        );
        assert_eq!(*events.borrow(), vec![("other", 0x11, 0x22)]);
    }

    #[test]
    fn sub_4c0630_clamps_scales_and_halves_the_rectangle() {
        let mut out = [0i32; 3];
        let applied = RefCell::new(Vec::new());
        let result = sub_4c0630(
            1,
            1,
            0x55,
            |a1| {
                assert_eq!(a1, 0x55);
                1
            },
            || 100.0,
            |a, b, c| applied.borrow_mut().push((a, b, c)),
            &mut out,
        );
        assert_eq!(result, 0);
        assert_eq!(*applied.borrow(), vec![(0x2d, 700, 8600)]);
        assert_eq!(out, [0x2d, 700, 8600]);

        let mut out = [0i32; 3];
        let applied = RefCell::new(Vec::new());
        sub_4c0630(
            0,
            0,
            0x55,
            |_| 1,
            || 200.0,
            |a, b, c| applied.borrow_mut().push((a, b, c)),
            &mut out,
        );
        assert_eq!(*applied.borrow(), vec![(0x13b, 250, 5000)]);
        assert_eq!(out, [0x13b, 250, 5000]);

        let mut out = [0i32; 3];
        let applied = RefCell::new(Vec::new());
        sub_4c0630(
            2,
            0,
            0,
            |_| 1,
            || 600.0,
            |a, b, c| applied.borrow_mut().push((a, b, c)),
            &mut out,
        );
        // 900 - 2*600 is negative and the decompiled unsigned compare with
        // 200 keeps it; 16*600 + 7000 is clamped to 10000, then halved.
        assert_eq!(*applied.borrow(), vec![(0x13b, -300, 5000)]);

        let mut out = [0i32; 3];
        let result = sub_4c0630(1, 1, 0, |_| 0, || panic!(), |_, _, _| panic!(), &mut out);
        assert_eq!(result, 0);
        let result = sub_4c0630(1, 1, 0, |_| 1, || 0.0, |_, _, _| panic!(), &mut out);
        assert_eq!(result, 0);
    }

    #[test]
    fn sub_4c2820_runs_eight_steps_and_updates_state_before_stage_four() {
        let mut state = State4C2820::default();
        let seen = RefCell::new(Vec::new());
        let result = sub_4c2820(&mut state, 11, 22, |stage, s| {
            seen.borrow_mut()
                .push((stage, s.dword_5c3930, s.dword_5c3934));
            100 + stage as i32
        });
        assert_eq!(result, 107);
        assert_eq!(state.dword_5c3930, 11);
        assert_eq!(state.dword_5c3934, 22);
        let log = seen.borrow();
        assert_eq!(log.len(), 8);
        assert_eq!(log[0], (0, 0, 0));
        assert_eq!(log[3], (3, 0, 0));
        assert_eq!(log[4], (4, 11, 22));
        assert_eq!(log[7], (7, 11, 22));
    }

    #[test]
    fn sub_4c6250_runs_prelude_dispatches_mode_and_stores_timestamp() {
        let mut state = State4C6250::default();
        let prepared = RefCell::new(Vec::new());
        let stages = RefCell::new(Vec::new());
        let dispatched = RefCell::new(Vec::new());
        let result = sub_4c6250(
            2,
            0x55,
            0x66,
            &mut state,
            |a, b| prepared.borrow_mut().push((a, b)),
            |stage, value| stages.borrow_mut().push((stage, value)),
            |mode| dispatched.borrow_mut().push(mode),
            |value| {
                assert_eq!(value, 0x66);
                0x1234
            },
            |ptr| {
                assert_eq!(ptr, 0x007c_3c04);
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(*prepared.borrow(), vec![(0x3c, 0x0d)]);
        assert_eq!(
            *stages.borrow(),
            vec![(0, 0), (1, 0), (2, 0x55), (3, 0), (4, 0)]
        );
        assert_eq!(*dispatched.borrow(), vec![2]);
        assert_eq!(state.dword_7c4b28, 0x1234);
        assert_eq!(state.dword_7c3c14, 0x1234);

        let mut state = State4C6250::default();
        let dispatched = RefCell::new(Vec::new());
        sub_4c6250(
            9,
            0,
            0,
            &mut state,
            |_, _| {},
            |_, _| {},
            |mode| dispatched.borrow_mut().push(mode),
            |_| 1,
            |_| 0,
        );
        assert!(dispatched.borrow().is_empty());
    }

    #[test]
    fn sub_4c6780_checks_gate_and_size_and_restores_saved_block() {
        let source: Vec<u32> = (0..1577).map(|i| 0x5000 + i as u32).collect();
        let mut state = State4C6780 {
            dword_7c3c00: 0,
            dword_7c3c04: vec![0; 1577],
            dword_7c3c10: vec![0xaa; 967],
        };
        let zeroed = RefCell::new(Vec::new());
        let result = sub_4c6780(
            0x77,
            &mut state,
            |a1| {
                assert_eq!(a1, 0x77);
                1
            },
            |_| 0x40d28,
            |size| zeroed.borrow_mut().push(size),
            |a1, state| {
                assert_eq!(a1, 0x77);
                state.dword_7c3c10[0] = 0xdead;
            },
            |state| {
                assert_eq!(state.dword_7c3c10[0], 0xdead);
                1
            },
            &source,
        );
        assert_eq!(result, 1);
        assert_eq!(*zeroed.borrow(), vec![0x40d28]);
        assert_eq!(state.dword_7c3c00, 1);
        assert_eq!(state.dword_7c3c04, source);
        assert!(state.dword_7c3c10.iter().all(|&v| v == 0xaa));

        let mut state = State4C6780 {
            dword_7c3c00: 0,
            dword_7c3c04: vec![0; 1577],
            dword_7c3c10: vec![0xbb; 967],
        };
        assert_eq!(
            sub_4c6780(
                0x77,
                &mut state,
                |_| 0,
                |_| 0,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &source
            ),
            0
        );
        assert_eq!(state.dword_7c3c00, 0);
        assert!(state.dword_7c3c10.iter().all(|&v| v == 0xbb));

        let mut state = State4C6780 {
            dword_7c3c00: 0,
            dword_7c3c04: vec![0; 1577],
            dword_7c3c10: vec![0xcc; 967],
        };
        assert_eq!(
            sub_4c6780(
                0x77,
                &mut state,
                |_| 1,
                |_| 0x40d29,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &source
            ),
            0
        );
        assert_eq!(state.dword_7c3c00, 0);
        assert!(state.dword_7c3c10.iter().all(|&v| v == 0xcc));

        let mut state = State4C6780 {
            dword_7c3c00: 0,
            dword_7c3c04: vec![0; 1577],
            dword_7c3c10: vec![0xdd; 967],
        };
        assert_eq!(
            sub_4c6780(
                0x77,
                &mut state,
                |_| 1,
                |_| 0,
                |_| {},
                |_, _| {},
                |_| 0,
                &source
            ),
            0
        );
        assert_eq!(state.dword_7c3c00, 0);
    }

    #[test]
    fn sub_4e7860_walks_twenty_by_fifteen_with_180i_plus_12j_stride() {
        let mut state = State4E7860::default();
        let setup = RefCell::new(Vec::new());
        let samples = RefCell::new(Vec::new());
        let cells = RefCell::new(Vec::new());
        let result = sub_4e7860(
            0x77,
            0x08,
            0,
            &mut state,
            |a1, state, byte| {
                assert_eq!(state.dword_81dd14, 1);
                setup.borrow_mut().push((a1, byte));
            },
            |outer, inner| samples.borrow_mut().push((outer, inner)),
            |index| {
                cells.borrow_mut().push(index);
                0
            },
            || 0x55,
        );
        assert_eq!(result, 0x55);
        assert_eq!(state.dword_81dd14, 1);
        assert_eq!(*setup.borrow(), vec![(0x77, 0x08)]);
        assert_eq!(samples.borrow().len(), 300);
        assert_eq!(samples.borrow()[0], (0, 0));
        assert_eq!(samples.borrow()[299], (19, 14));
        let cells = cells.borrow();
        assert_eq!(cells.len(), 300);
        assert_eq!(cells[0], 0);
        assert_eq!(cells[1], 12);
        assert_eq!(cells[15], 180);
        assert_eq!(cells[299], 180 * 19 + 12 * 14);
        assert_eq!(cells[299], 3588);
    }

    #[test]
    fn sub_4e9e00_releases_three_globals_and_tails_fixed_arguments() {
        let mut state = State4E9E00 {
            dword_821570: 0x11,
            lp_critical_section: 0x22,
            dword_826584: 0x33,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_4e9e00(
            &mut state,
            |v| events.borrow_mut().push(("release", v)),
            |ptr, len| {
                assert_eq!((ptr, len), (0x0082_177c, 0x3c));
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(
            *events.borrow(),
            vec![("release", 0x11), ("release", 0x22), ("release", 0x33)]
        );
        assert_eq!(
            (
                state.dword_821570,
                state.lp_critical_section,
                state.dword_826584
            ),
            (0, 0, 0)
        );
    }

    #[test]
    fn sub_4eae90_copies_twenty_eight_bytes_and_gates_send() {
        let copy_calls = RefCell::new(Vec::new());
        let send_calls = RefCell::new(Vec::new());
        let mut copy = |i32_v: i32, slot: i32, len: i32| {
            copy_calls.borrow_mut().push((i32_v, slot, len));
            0x55
        };
        let mut send = |a: i32, b: i32, c: i32| {
            send_calls.borrow_mut().push((a, b, c));
            0x66
        };
        assert_eq!(sub_4eae90(0x77, 4, 1, 0, 0, &mut copy, &mut send), 0x77);
        assert!(copy_calls.borrow().is_empty());

        let result = sub_4eae90(0x77, 4, 0, 0, 0, &mut copy, &mut send);
        assert_eq!(result, 0x55);
        assert_eq!(*copy_calls.borrow(), vec![(0x77, 4, 0x1c)]);
        assert!(send_calls.borrow().is_empty());

        let result = sub_4eae90(0x77, 4, 0, 1, 0, &mut copy, &mut send);
        assert_eq!(result, 0x66);
        assert_eq!(*send_calls.borrow(), vec![(0, 0x77, 0x1c)]);

        let result = sub_4eae90(0x77, 4, 0, 1, 2, &mut copy, &mut send);
        assert_eq!(result, 0x55);
        assert_eq!(send_calls.borrow().len(), 1);
    }

    #[test]
    fn sub_4eaf70_locks_compares_and_copies_sixty_bytes() {
        let mut state = State4EAF70::default();
        let payload = [0x5au8; 60];
        let events = RefCell::new(Vec::new());
        let result = sub_4eaf70(
            7,
            &payload,
            &mut state,
            true,
            || 7,
            || events.borrow_mut().push("enter"),
            || events.borrow_mut().push("leave"),
            |_, _| panic!(),
            |_, _, _| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(*events.borrow(), vec!["enter", "leave"]);
        assert_eq!(state.word_8264ca, 0);

        let events = RefCell::new(Vec::new());
        let result = sub_4eaf70(
            7,
            &payload,
            &mut state,
            true,
            || 8,
            || events.borrow_mut().push("enter"),
            || events.borrow_mut().push("leave"),
            |field4, data| {
                assert_eq!(field4, 7);
                assert_eq!(data, &payload);
                events.borrow_mut().push("copy");
            },
            |_, _, _| {
                events.borrow_mut().push("send");
                0x55
            },
        );
        assert_eq!(result, 0);
        assert_eq!(state.word_8264ca, 1);
        assert_eq!(*events.borrow(), vec!["enter", "copy", "leave"]);
        assert_eq!(state.word_82650c, 0);

        // Enable the send gate.
        state.word_82650c = 1;
        state.word_8264ca = 0;
        let events = RefCell::new(Vec::new());
        let result = sub_4eaf70(
            7,
            &payload,
            &mut state,
            true,
            || 8,
            || events.borrow_mut().push("enter"),
            || events.borrow_mut().push("leave"),
            |_, _| events.borrow_mut().push("copy"),
            |a, b, c| {
                assert_eq!((a, c), (0, 0x3c));
                assert_eq!(b, &payload);
                events.borrow_mut().push("send");
                0x66
            },
        );
        assert_eq!(result, 0x66);
        assert_eq!(*events.borrow(), vec!["enter", "copy", "leave", "send"]);

        let mut state2 = State4EAF70 {
            word_82650e: 1,
            ..State4EAF70::default()
        };
        assert_eq!(
            sub_4eaf70(
                7,
                &payload,
                &mut state2,
                true,
                || 8,
                || panic!(),
                || panic!(),
                |_, _| panic!(),
                |_, _, _| panic!(),
            ),
            0
        );
    }

    #[test]
    fn sub_4eea10_dispatches_the_four_tiers_by_the_third_entry_byte() {
        let mut a2 = vec![0xffu8; 256 * 4];
        let tiers = [0x3f, 0x40, 0x7f, 0x80, 0xc3, 0xc4, 0xfe, 0xff];
        for (i, tier) in tiers.iter().enumerate() {
            a2[4 * i + 3] = *tier;
        }
        let a4 = [0u8; 16];
        let selected = RefCell::new(Vec::new());
        let handled = RefCell::new(Vec::new());
        let result = sub_4eea10(
            &a2,
            0x77,
            Some(&a4),
            |a3, table| {
                selected.borrow_mut().push((a3, table.to_vec()));
                5
            },
            |i, table, region| handled.borrow_mut().push((i, table, region)),
        );
        assert_eq!(result, 256);
        assert_eq!(selected.borrow().len(), 1);
        assert_eq!(selected.borrow()[0].0, 0x77);
        assert_eq!(
            *handled.borrow(),
            vec![
                (0, 3, 5),
                (1, 2, 5),
                (2, 2, 5),
                (3, 1, 5),
                (4, 1, 5),
                (5, 0, 5),
                (6, 0, 5),
            ]
        );
        assert_eq!(SUB_4EEA10_OFFSETS, [2148, 2212, 2276]);

        let handled2 = RefCell::new(Vec::new());
        assert_eq!(
            sub_4eea10(
                &a2,
                0x77,
                None,
                |_, _| panic!(),
                |i, table, region| handled2.borrow_mut().push((i, table, region)),
            ),
            0
        );
        assert!(handled2.borrow().is_empty());
    }

    #[test]
    fn sub_4f2f80_chains_wsa_ras_load_and_nonzero_enumeration_results() {
        assert_eq!(
            sub_4f2f80(|| 1, || panic!(), |_, _| panic!(), || panic!(),),
            1
        );
        assert_eq!(sub_4f2f80(|| 0, || 0, |_, _| panic!(), || panic!(),), 0);
        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_4f2f80(
                || 0,
                || 1,
                |size, count| {
                    seen.borrow_mut().push((size, count));
                    (0, 0)
                },
                || panic!(),
            ),
            0
        );
        assert_eq!(*seen.borrow(), vec![(412, 0)]);

        let cleanup = RefCell::new(0);
        assert_eq!(
            sub_4f2f80(|| 0, || 1, |_, _| (5, 0), || *cleanup.borrow_mut() += 1,),
            1
        );
        assert_eq!(*cleanup.borrow(), 1);

        let cleanup = RefCell::new(0);
        assert_eq!(
            sub_4f2f80(|| 0, || 1, |_, _| (0, 5), || *cleanup.borrow_mut() += 1,),
            1
        );
        assert_eq!(*cleanup.borrow(), 1);
    }

    #[test]
    fn sub_4f33a0_loads_six_exports_and_runs_the_probe_twice() {
        let mut state = State4F33A0::default();
        let probes = RefCell::new(Vec::new());
        let result = sub_4f33a0(
            &mut state,
            |i| {
                probes.borrow_mut().push(i);
                true
            },
            || panic!(),
            |_, _| panic!(),
            || panic!(),
        );
        assert_eq!(result, 1);
        assert_eq!(*probes.borrow(), vec![0]);

        let mut state = State4F33A0::default();
        let result = sub_4f33a0(&mut state, |_| false, || 0, |_, _| panic!(), || panic!());
        assert_eq!(result, 0);
        assert_eq!(state.h_lib_module, 0);

        let mut state = State4F33A0::default();
        let slots = RefCell::new(Vec::new());
        let cleanup = RefCell::new(0);
        let result = sub_4f33a0(
            &mut state,
            |i| i == 0 && false,
            || 0x100,
            |module, slot| {
                assert_eq!(module, 0x100);
                slots.borrow_mut().push(slot);
                0x2000 + slot as i32
            },
            || *cleanup.borrow_mut() += 1,
        );
        assert_eq!(result, 0);
        assert_eq!(*slots.borrow(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(state.h_lib_module, 0x100);
        assert_eq!(
            state.slots,
            [0x2000, 0x2001, 0x2002, 0x2003, 0x2004, 0x2005]
        );
        assert_eq!(*cleanup.borrow(), 1);

        let mut state = State4F33A0::default();
        let result = sub_4f33a0(
            &mut state,
            |i| i == 1,
            || 0x100,
            |_, slot| slot as i32,
            || panic!(),
        );
        assert_eq!(result, 1);
        assert_eq!(state.slots, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn sub_4fbab0_returns_init_value_and_waits_only_when_nonzero() {
        let mut flag = 2u8;
        let pre = RefCell::new(0);
        let busy = RefCell::new(0);
        let result = sub_4fbab0(&mut flag, || *pre.borrow_mut() += 1, || 0, |_| panic!());
        assert_eq!(result, 0);
        assert_eq!(*pre.borrow(), 1);
        assert_eq!(*busy.borrow(), 0);
        assert_eq!(flag, 2);

        let mut flag = 2u8;
        let busy = RefCell::new(0);
        let result = sub_4fbab0(
            &mut flag,
            || {},
            || 7,
            |f| {
                *busy.borrow_mut() += 1;
                *f -= 1;
            },
        );
        assert_eq!(result, 7);
        assert_eq!(*busy.borrow(), 2);
        assert_eq!(flag, 0);
    }
}
