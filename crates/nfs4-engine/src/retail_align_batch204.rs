//! Retail 4.50 alignment batch 204 (`0x00480000..0x00500000`).
//!
//! Every function below was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json` and its name was
//! absent from `docs/FUNCTION_ALIGNMENT.md` and every other Rust source when
//! this batch was written.  Each item is a deterministic model of the
//! Hex-Rays body in `re/decompiled/all/`; external routines are injected as
//! closures so argument order, constants, handler slots and branch/return
//! values can be checked from the decompiled body and, where Hex-Rays lost a
//! register argument, from the IDA disassembly at the same address.
//!
//! No screenshot, MAE or SSIM signal is used here.  Tests are integer,
//! bit-level, string-template or exact binary-fraction assertions.

#![allow(dead_code)]

use std::cell::RefCell;

/// A relocatable UI widget: the flags byte at `+8` and the handler slots at
/// dword byte offsets (`+72` is slot 18, `+132` slot 33, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiWidget {
    pub flags: u8,
    pub handler: [i32; 40],
}

impl UiWidget {
    pub fn new(flags: u8) -> Self {
        Self {
            flags,
            handler: [0; 40],
        }
    }
}

/// Minimal replay header used by `sub_484E10`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayInfo {
    /// `*(dword *)(replay + 4080)`: 0..4 selects a fixed track screen id.
    pub kind: i32,
    /// `*(dword *)(replay + 4320)`, bounded by `0x12`.
    pub field_4320: u32,
    /// `*(dword *)(replay + 4328)`, printed as `%d %s`.
    pub score: i32,
    /// Entry selected through `112 * *(dword + 4384) + 4468`.
    pub track_id: i32,
}

/// `sub_484E10` (0x00484E10): make sure `path` is non-empty (default
/// `<base>replay.rp4`), require an existing file, then open it and map the
/// dword at `+4080`: 0..3 -> 780..783 and 4 -> 481, everything else -1.
/// Only when the dword at `+4320` is at most 18 and both screen callbacks are
/// ready is the replay track pushed to the UI.  The file is always closed on
/// the success path; the close result is returned.
pub fn sub_484e10(
    path: &mut String,
    base: &str,
    exists: impl FnOnce(&str) -> bool,
    open: impl FnOnce(&str) -> Option<ReplayInfo>,
    screens_ready: impl FnOnce() -> bool,
    mut publish: impl FnMut(i32, &ReplayInfo),
    close: impl FnOnce() -> i32,
) -> i32 {
    if path.is_empty() {
        *path = format!("{base}replay.rp4");
    }
    if !exists(path) {
        return 0;
    }
    let Some(info) = open(path) else { return 0 };
    let track = replay_track_for_kind(info.kind);
    if info.field_4320 <= 0x12 && track > 0 && screens_ready() {
        publish(track, &info);
    }
    close()
}

fn replay_track_for_kind(kind: i32) -> i32 {
    match kind {
        0 => 780,
        1 => 781,
        2 => 782,
        3 => 783,
        4 => 481,
        _ => -1,
    }
}

/// The two `sprintf` templates shared by the ghost/replay save helpers:
/// the primary file is `<base><kind>` and the metadata path is
/// `<base>Saves\<slot>.<ext>`.  The original always starts from a base
/// returned by `sub_4FC9D0` (which includes the trailing separator).
fn save_paths(base: &str, slot: &str, kind_file: &str, ext: &str) -> (String, String) {
    (
        format!("{base}{kind_file}"),
        format!("{base}Saves\\{slot}.{ext}"),
    )
}

/// `sub_485640` (0x00485640): ghost save helper.  The assembly formats
/// `%sghost.gst` (0x596221), checks/open that primary path (`sub_547DE0`,
/// `sub_548540`), then formats `%sSaves\\%s.%s` with the `gst` tag for the
/// serializer (`sub_551720`).  Returns 1 after `sub_545B30`, 0 when the file
/// does not exist or cannot be opened, and returns the existence-check value
/// when it is zero.
pub fn sub_485640(
    base: &str,
    slot: &str,
    exists: impl FnOnce(&str) -> bool,
    open: impl FnOnce(&str) -> Option<i32>,
    prepare: impl FnOnce(i32),
    mut serialize: impl FnMut(i32, &str) -> i32,
    close: impl FnOnce(i32) -> i32,
) -> i32 {
    let (primary, save) = save_paths(base, slot, "ghost.gst", "gst");
    if !exists(&primary) {
        return 0;
    }
    let Some(handle) = open(&primary) else {
        return 0;
    };
    prepare(handle);
    serialize(handle, &save);
    close(handle);
    1
}

/// `sub_4858B0` (0x004858B0): replay `.rp4` save helper.  Same path and
/// open/close sequence as `sub_485640`, with `%sreplay.rp4` / `Saves\\%s.rp4`,
/// plus the unconditional `sub_485970()` call after a successful close.
pub fn sub_4858b0(
    base: &str,
    slot: &str,
    exists: impl FnOnce(&str) -> bool,
    open: impl FnOnce(&str) -> Option<i32>,
    prepare: impl FnOnce(i32),
    mut serialize: impl FnMut(i32, &str) -> i32,
    close: impl FnOnce(i32) -> i32,
    after: impl FnOnce(),
) -> i32 {
    let (primary, save) = save_paths(base, slot, "replay.rp4", "rp4");
    if !exists(&primary) {
        return 0;
    }
    let Some(handle) = open(&primary) else {
        return 0;
    };
    prepare(handle);
    serialize(handle, &save);
    close(handle);
    after();
    1
}

/// `sub_485970` (0x00485970): replay `.vcr` save helper; `%sreplay.vcr` is
/// the primary path and `Saves\\%s.vcr` the metadata path.
pub fn sub_485970(
    base: &str,
    slot: &str,
    exists: impl FnOnce(&str) -> bool,
    open: impl FnOnce(&str) -> Option<i32>,
    prepare: impl FnOnce(i32),
    mut serialize: impl FnMut(i32, &str) -> i32,
    close: impl FnOnce(i32) -> i32,
) -> i32 {
    let (primary, save) = save_paths(base, slot, "replay.vcr", "vcr");
    if !exists(&primary) {
        return 0;
    }
    let Some(handle) = open(&primary) else {
        return 0;
    };
    prepare(handle);
    serialize(handle, &save);
    close(handle);
    1
}

/// `sub_485B20` (0x00485B20): the IDA disassembly fixes the two resource ids
/// at `0x24C` and `0x3EA`; `sub_481E40` receives (2, high-dword of the second
/// handle, the first handle state, 1024, 0).  The decompiled `__int16` return
/// is the callee's value.
pub fn sub_485b20(
    mut lookup: impl FnMut(i32, Option<i32>) -> u64,
    mut register: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let h1 = lookup(0x24c, None) as u32;
    let h2 = lookup(0x3ea, Some(h1 as i32));
    register(2, (h2 >> 32) as i32, h1 as i32, 1024, 0)
}

/// `sub_497C90` (0x00497C90): IDA disassembly fixes ids `0x3F0` and `0x3F1`,
/// calls `sub_481E40(2, high-dword, first-handle, 1024, 0)` and returns 2
/// regardless of that call's result.
pub fn sub_497c90(
    mut lookup: impl FnMut(i32, Option<i32>) -> u64,
    mut register: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let h1 = lookup(0x3f0, None) as u32;
    let h2 = lookup(0x3f1, Some(h1 as i32));
    register(2, (h2 >> 32) as i32, h1 as i32, 1024, 0);
    2
}

/// `sub_485F20` (0x00485F20): `sub_489520()` returns a selected index; must
/// be non-negative and `sub_488FF0(byte_7273B0, index)` must return 1.  IDA
/// disassembly shows the three lookups use ids 0x377, 0x2FB and 0x2FC (with
/// the generated name buffer as second argument); `sub_481A00` is then
/// called as `(2, &state0, &state1, 2, 0, 1, 0, sub_485EC0)`.  Always returns
/// 2.
pub fn sub_485f20(
    mut selected_index: impl FnMut() -> i32,
    mut build_name: impl FnMut(i32, &mut String) -> i32,
    mut lookup: impl FnMut(i32, &str) -> i32,
    mut register: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let index = selected_index();
    if index >= 0 {
        let mut name = String::new();
        if build_name(index, &mut name) == 1 {
            let h0 = lookup(0x377, &name);
            let h1 = lookup(0x2fb, &name);
            let h2 = lookup(0x2fc, &name);
            let _ = h2;
            register(2, h0, h1, 2, 0, 1, 0, 0x0048_5ec0);
        }
    }
    2
}

/// `sub_495970` (0x00495970): IDA disassembly shows the first lookup id is
/// 0x41 when `dword_661A84 != 0` and 0x42 otherwise; the other two are
/// 0x3D4 and 0x325.  `sub_481A00(1, &state0, &state1, 2, 0, 1, 0,
/// sub_4958D0)` is returned.
pub fn sub_495970(
    flag_661a84: bool,
    mut lookup: impl FnMut(i32) -> i32,
    mut register: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let id0 = if flag_661a84 { 0x41 } else { 0x42 };
    let h0 = lookup(id0);
    let h1 = lookup(0x3d4);
    let h2 = lookup(0x325);
    let _ = h2;
    register(1, h0, h1, 2, 0, 1, 0, 0x0049_58d0)
}

/// `sub_4862C0` (0x004862C0): when the new mode differs from the previous
/// mode, dispatch `sub_485AD0/485AF0/485AA0/485A70` for mode 0..3.  The
/// description box gets bit 0x80 cleared when `byte_726EF0[0] != 0` and set
/// otherwise.  The delete button clears bit 1 first and re-sets it when the
/// list is empty, or when the old mode is zero and either the lookup failed
/// or the selected name compares equal; the load button clears bit 1 only
/// for a non-empty list.
pub fn sub_4862c0(
    new_mode: i32,
    old_mode: i32,
    description_nonempty: bool,
    mut run_mode: impl FnMut(i32),
    widgets: &mut [UiWidget],
    desc_widget: Option<usize>,
    delete_widget: Option<usize>,
    load_widget: Option<usize>,
    list_nonempty: bool,
    delete_lookup_ok: bool,
    delete_strcmp_equal: bool,
) -> i32 {
    if new_mode != old_mode && (0..=3).contains(&new_mode) {
        run_mode(new_mode);
    }
    if let Some(i) = desc_widget {
        if description_nonempty {
            widgets[i].flags &= !0x80;
        } else {
            widgets[i].flags |= 0x80;
        }
    }
    if let Some(i) = delete_widget {
        widgets[i].flags &= !1;
        if !list_nonempty || (old_mode == 0 && (!delete_lookup_ok || delete_strcmp_equal)) {
            widgets[i].flags |= 1;
        }
    }
    if let Some(i) = load_widget {
        if list_nonempty {
            widgets[i].flags &= !1;
        } else {
            widgets[i].flags |= 1;
        }
    }
    0
}

/// State written by `sub_4863F0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileMenuState {
    pub file_list: Option<usize>,
    pub delete_button: Option<usize>,
    pub load_button: Option<usize>,
    pub mode_a: i32,
    pub mode_b: i32,
}

/// `sub_4863F0` (0x004863F0): wire the save-file browser.  Writes the
/// handler slots (`+32` = 0x486060 for the file list, `+28` = 0x485FD0 for
/// the description box, `+33` = 0x485F20 for Delete and `+33` = 0x485B80 for
/// Load), resets both mode globals and calls `sub_486500`, `sub_485AD0` and
/// `sub_4860C0`.
pub fn sub_4863f0(
    widgets: &mut [UiWidget],
    mut lookup: impl FnMut(&str) -> Option<usize>,
    state: &mut FileMenuState,
    mut clear: impl FnMut(i32),
    mut init_list: impl FnMut(),
    mut init_description: impl FnMut(),
) -> i32 {
    clear(1200);
    if let Some(i) = lookup("FILE_LIST") {
        state.file_list = Some(i);
        widgets[i].handler[32] = 0x0048_6060;
    }
    if let Some(i) = lookup("DESCRIPTION_BOX") {
        widgets[i].handler[28] = 0x0048_5fd0;
    }
    let del = lookup("DELETE_FILE");
    state.delete_button = del;
    if let Some(i) = del {
        widgets[i].handler[33] = 0x0048_5f20;
    }
    let load = lookup("LOAD_NOW");
    state.load_button = load;
    if let Some(i) = load {
        widgets[i].handler[33] = 0x0048_5b80;
    }
    init_list();
    state.mode_a = 0;
    state.mode_b = 0;
    init_description();
    0
}

/// `sub_4881B0` (0x004881B0): choose column 3/7 (or 1/5 when `a2 != 0`) of
/// row `a1 + 176` in the 23-dword table at `off_5B7A18`.  Both chosen values
/// must differ from -1; then measure the text (`sub_535480(a3, &v9)`), run
/// `sub_488C00` (a2 != 0) or `sub_488C40`, and submit 0 plus the string at
/// row 18 offset `sub_488BB0()`.  If the row is rejected, return the second
/// chosen value.
pub fn sub_4881b0(
    table: &[[i32; 23]],
    row_index: usize,
    a2: i32,
    a3: i32,
    mut measure: impl FnMut(i32) -> i16,
    mut choose_alt: impl FnMut(bool),
    mut offset: impl FnMut() -> i32,
    mut submit: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let row = &table[row_index];
    let (v7, v8) = if a2 != 0 {
        (row[1], row[5])
    } else {
        (row[3], row[7])
    };
    if v7 != -1 && v8 != -1 {
        let _ = measure(a3);
        choose_alt(a2 != 0);
        let v6 = row[18].wrapping_add(offset());
        return submit(0, v6);
    }
    v8
}

/// Minimal HUD menu entry used by `sub_48BF10` (`+0` kind, `+24` name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudEntry<'a> {
    pub kind: i32,
    pub name: &'a str,
}

/// Three 96-byte HUD buffers written by `sub_48BF10`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudBuffers {
    pub cup_a: [u8; 96],
    pub cup_b: [u8; 96],
    pub other: [u8; 96],
}

impl Default for HudBuffers {
    fn default() -> Self {
        Self {
            cup_a: [0; 96],
            cup_b: [0; 96],
            other: [0; 96],
        }
    }
}

/// `sub_48BF10` (0x0048BF10): `sprintf(MainEffects[+88], "MINH")`; the entry
/// at `70*(x+y)` dwords must have kind 6 and its name must match
/// `CANCEL_HUD_OPTION`.  For `dword_7C4BEC == 1` copy 96 bytes into both
/// `0x7C3DC8` and `0x7C3E28`, otherwise only into `0x7C3D68`.  When the test
/// fails, call `sub_48C020` instead.
pub fn sub_48bf10(
    cup_mode: bool,
    grid_sum: usize,
    entries: &[HudEntry<'_>],
    matches_cancel_hud: impl FnOnce(&str) -> bool,
    src_primary: &[u8; 96],
    src_cup: &[u8; 96],
    buffers: &mut HudBuffers,
    mut set_label: impl FnMut(&str),
    mut fallback: impl FnMut(),
) -> i32 {
    set_label("MINH");
    let ok = entries
        .get(grid_sum)
        .is_some_and(|e| e.kind == 6 && matches_cancel_hud(e.name));
    if ok {
        if cup_mode {
            buffers.cup_a = *src_primary;
            buffers.cup_b = *src_cup;
        } else {
            buffers.other = *src_primary;
        }
    } else {
        fallback();
    }
    0
}

/// `sub_491100` (0x00491100): walk the 70-dword table at `dword_68DB34`
/// starting at `*(word *)(dword_72939C + 24)`; `+0` is the non-zero key.
/// For each entry call `sub_4AA090(&entry)`; only non-null results whose
/// `sub_492490()` is non-zero proceed to `sub_47F060`.  When the latter is
/// non-zero, `sub_504B50` returns zero and `dword_7C3CE4 == 1`, set bit 0 of
/// the dword at `+8`.  The return is `35 * i` at the terminator.
pub fn sub_491100(
    entries: &mut [[i32; 70]],
    start_index: i32,
    mut a090: impl FnMut(usize) -> Option<i32>,
    mut a490: impl FnMut() -> i32,
    mut a47f: impl FnMut(i32) -> i32,
    mut a504: impl FnMut(i32) -> i32,
    flag_7c3ce4: i32,
) -> i32 {
    let mut i = start_index;
    loop {
        let result = 35 * i;
        if entries[i as usize][0] == 0 {
            return result;
        }
        let idx = i as usize;
        if a090(idx).is_some() && a490() != 0 {
            if let Some(v3) = a090(idx) {
                let v2 = a47f(v3);
                if v2 != 0 && a504(v2) == 0 && flag_7c3ce4 == 1 {
                    entries[idx][2] |= 1;
                }
            }
        }
        i += 1;
    }
}

/// `sub_496120` (0x00496120): set the 0.6 fade timer (`sub_49DD00` with
/// `0.6f`), enable `dword_729D34`, run `sub_4E0330`/`sub_548660`, then
/// expose the force-feedback and dead-zone widgets: if bit 3 of
/// `dword_7C3E88[0]` is clear set flags bit 0 on the first, and if that
/// global is zero set flags bit 0 on the second.  The Cancel widget's slot
/// 18 becomes `sub_4960E0`.  Returns 0.
pub fn sub_496120(
    a1: i32,
    config: i32,
    mut fade: impl FnMut(f32),
    mut enable: impl FnMut(bool),
    mut step: impl FnMut(),
    mut helper: impl FnMut(f32),
    widgets: &mut [UiWidget],
    force_feedback: usize,
    dead_zone: usize,
    cancel: usize,
) -> i32 {
    fade(0.600_000_02_f32);
    enable(true);
    step();
    helper(0.600_000_02_f32);
    let _ = a1;
    if config & 8 == 0 {
        widgets[force_feedback].flags |= 1;
    }
    if config == 0 {
        widgets[dead_zone].flags |= 1;
    }
    widgets[cancel].handler[18] = 0x0049_60e0;
    0
}

/// `sub_4961C0` (0x004961C0): when `dword_729D34 != 0 && sub_477590() != 0`
/// run `sub_4C0290`, otherwise run `sub_548660`; then call `sub_4DE9B0`.
/// Always returns 0.
pub fn sub_4961c0(
    enabled: bool,
    get_value: impl FnOnce() -> i32,
    query: impl FnOnce() -> i32,
    primary: impl FnOnce(),
    fallback: impl FnOnce(i32),
    cleanup: impl FnOnce(),
) -> i32 {
    let v = get_value();
    if enabled && query() != 0 {
        primary();
    } else {
        fallback(v);
    }
    cleanup();
    0
}

/// `sub_49C440` (0x0049C440): five identical preview pairs.  Destination
/// slots are `0x5B83B4`, `0x5B83D0`, `0x5B83EC`, `0x5B8408`, `0x5B8424` and
/// the ids are 1, 0, 2, 3, 4 (the decompiler leaves the second id of each
/// pair in a register that is the same value).  For each pair
/// `sub_466090(dword_7C4B40, id)` -> `sub_496720(dst, value)`, then
/// `sub_4660E0(dword_7C4CDC, id)` -> `sub_4966E0(dst, value)`.
pub fn sub_49c440(
    initialize: impl FnOnce(),
    mut first: impl FnMut(i32) -> i32,
    mut set_first: impl FnMut(usize, i32),
    mut second: impl FnMut(i32) -> i32,
    mut set_second: impl FnMut(usize, i32),
) -> i32 {
    initialize();
    let ids = [1, 0, 2, 3, 4];
    let mut last = 0;
    for (slot, id) in ids.into_iter().enumerate() {
        let a = first(id);
        set_first(slot, a);
        let b = second(id);
        set_second(slot, b);
        last = b;
    }
    last
}

/// State written by `sub_4A30A0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompareCounts {
    pub f858: i32,
    pub f85c: i32,
    pub f860: i32,
    pub f864: i32,
}

/// `sub_4A30A0` (0x004A30A0): build `%scompare.qfs` (format at 0x597D15)
/// from the resource base, open it with `sub_4922C0`, then four times call
/// `sub_54CF60()` and `sub_535060()`, truncating each result to `int16` and
/// storing it into `dword_72B858..72B864`.  Returns the last truncated
/// value.
pub fn sub_4a30a0(
    base: &str,
    open: impl FnOnce(&str) -> i32,
    mut select: impl FnMut(i32),
    mut read: impl FnMut(i32) -> i32,
    state: &mut CompareCounts,
) -> i32 {
    let path = format!("{base}compare.qfs");
    let handle = open(&path);
    let f858 = read_i16_with(handle, &mut select, &mut read);
    let f85c = read_i16_with(handle, &mut select, &mut read);
    let f860 = read_i16_with(handle, &mut select, &mut read);
    let f864 = read_i16_with(handle, &mut select, &mut read);
    state.f858 = f858;
    state.f85c = f85c;
    state.f860 = f860;
    state.f864 = f864;
    f864
}

fn read_i16_with(
    handle: i32,
    select: &mut impl FnMut(i32),
    read: &mut impl FnMut(i32) -> i32,
) -> i32 {
    select(handle);
    let raw = read(handle);
    (raw as i16) as i32
}

/// State written by `sub_4A26E0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareState {
    pub screen_state: i32,
    pub best: i32,
    pub chosen: i32,
    pub unused_a: i32,
    pub unused_b: i32,
    pub qfs_handle: i32,
    pub f85c: i32,
    pub f868: i32,
    pub f86c: i32,
    pub f870: i32,
    pub f874: i32,
}

/// `sub_4A26E0` (0x004A26E0): when the screen state is not 9, refresh
/// `best` if `selected_best != 0`, then choose `best` when mode < 5 and
/// `mode - 5` otherwise.  Clear the two state dwords, run `sub_4A2A20`,
/// build `%scompare.qfs`, open it, read one `int16` through `sub_535060`
/// after `sub_54CF60`, then four more `sub_534620` `int16`s.
pub fn sub_4a26e0(
    base: &str,
    state: &mut CompareState,
    selected_best: i32,
    mut setup: impl FnMut(),
    open: impl FnOnce(&str) -> i32,
    mut select: impl FnMut(i32),
    mut read_535060: impl FnMut(i32) -> i32,
    mut read_534620: impl FnMut(i32) -> i32,
) -> i32 {
    if state.screen_state != 9 {
        if selected_best != 0 {
            state.best = selected_best;
        }
        state.chosen = if state.screen_state < 5 {
            state.best
        } else {
            state.screen_state - 5
        };
    }
    state.unused_a = 0;
    state.unused_b = 0;
    setup();
    let path = format!("{base}compare.qfs");
    state.qfs_handle = open(&path);
    select(state.qfs_handle);
    state.f85c = (read_535060(state.qfs_handle) as i16) as i32;
    state.f868 = (read_534620(state.qfs_handle) as i16) as i32;
    state.f86c = (read_534620(state.qfs_handle) as i16) as i32;
    state.f870 = (read_534620(state.qfs_handle) as i16) as i32;
    state.f874 = (read_534620(state.qfs_handle) as i16) as i32;
    0
}

/// State written by `sub_4A6A50`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QfsInitState {
    pub counter_a: i32,
    pub counter_b: i32,
    pub counter_c: i32,
    pub selected_mode: i32,
    pub enabled: i32,
    pub word_45a: i16,
    pub qfs_handle: i32,
    pub word_458: i16,
}

/// `sub_4A6A50` (0x004A6A50): clear three counters, remember
/// `dword_7C4CE4`, set the enable dword at `0x74147C`, read a word
/// (`0x534620`), then build `%s%s.qfs` from the suffix table
/// `off_5B89B4[mode]` and open it, read `sub_4A6950` into the high word of
/// `dword_741456` and call `sub_4A62C0`.  Returns 0.
pub fn sub_4a6a50(
    base: &str,
    mode: i32,
    suffixes: &[&str],
    state: &mut QfsInitState,
    mut read_word: impl FnMut() -> i16,
    open: impl FnOnce(&str) -> i32,
    mut after: impl FnMut(),
) -> i32 {
    state.counter_a = 0;
    state.counter_b = 0;
    state.counter_c = 0;
    state.selected_mode = mode;
    state.enabled = 1;
    state.word_45a = read_word();
    let suffix = suffixes[mode as usize];
    let path = format!("{base}{suffix}.qfs");
    state.qfs_handle = open(&path);
    state.word_458 = read_word();
    after();
    let _ = &state.qfs_handle;
    0
}

/// `sub_4BFCC0` (0x004BFCC0): disabled when `dword_741CC4 == -1`.  Otherwise
/// call `sub_54C3D0` with the 136-byte config entry and the literal
/// `"Microsoft"`; its non-zero result selects 3, zero selects 1.  The state
/// block is `[0, value]` and `sub_46EB20` receives `(entry >> 16, value,
/// 0xFFFFFF, 0, 0, &v1, &state, 0)`.
pub fn sub_4bfcc0(
    index: i32,
    entry: i32,
    probe: impl FnOnce() -> bool,
    mut apply: impl FnMut(i32, i32, i32, &[i32; 2]),
) {
    if index == -1 {
        return;
    }
    let value = if probe() { 3 } else { 1 };
    let state = [0, value];
    apply(entry >> 16, value, 0x00ff_ffff, &state);
}

/// `sub_4BFD60` (0x004BFD60): with `dword_741CC4 != -1`, call
/// `sub_4BFE20(a1)`, then compare the config entry with `"Microsoft"` via
/// `sub_54C3D0`.  A zero comparison returns `sub_46E960(entry >> 16)`;
/// otherwise (or when disabled) the probe result / input is returned.
pub fn sub_4bfd60(
    a1: i32,
    index: i32,
    entry: i32,
    mut prepare: impl FnMut(i32),
    probe: impl FnOnce() -> i32,
    fallback: impl FnOnce(i32) -> i32,
) -> i32 {
    if index == -1 {
        return a1;
    }
    prepare(a1);
    let result = probe();
    if result == 0 {
        fallback(entry >> 16)
    } else {
        result
    }
}

/// Eleven-bar animation state used by `sub_4AA150`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphBarsState {
    pub last_tick: i32,
    pub levels: [i32; 11],
    pub display: [i32; 11],
    pub other: [i32; 11],
}

/// `sub_4AA150` (0x004AA150): if the early-out predicate is false, compute
/// `5 * (tick - last_tick)`, clamp it to [2, 40] and store the new tick.  In
/// mode A each of the 11 bars with level > 90 subtracts that step from the
/// display and is raised to the 90 floor, then `sub_4AA4C0` refreshes the
/// auxiliary word.  Mode B does the same with the per-bar floor
/// `30 * j + 130`; when no bar changed it calls `sub_4A9FF0`.  Returns 1
/// when any bar changed.
pub fn sub_4aa150(
    state: &mut GraphBarsState,
    tick: i32,
    early_exit: bool,
    mode_a: bool,
    mode_b: bool,
    mut refresh: impl FnMut() -> i32,
    mut no_change_a: impl FnMut(),
    mut no_change_b: impl FnMut(),
) -> i32 {
    if early_exit {
        return 0;
    }
    let mut step = 5 * (tick - state.last_tick);
    if step < 2 {
        step = 2;
    }
    if step > 40 {
        step = 40;
    }
    state.last_tick = tick;
    let mut changed = 0;
    if mode_a {
        for i in 0..11 {
            if state.levels[i] > 90 {
                state.display[i] -= step;
                if state.levels[i] < 90 {
                    state.display[i] = 90;
                }
                state.other[i] = refresh();
                changed = 1;
            }
        }
        if changed == 0 {
            no_change_a();
            return 0;
        }
    } else if mode_b {
        for j in 0..11 {
            if state.levels[j] > 30 * j as i32 + 130 {
                let old_level = state.levels[j];
                let old_other = state.other[j];
                state.display[j] -= step;
                if state.levels[j] < 30 * j as i32 + 130 {
                    state.display[j] = 30 * j as i32 + 130;
                }
                state.other[j] = refresh();
                if state.levels[j] != old_level || state.other[j] != old_other {
                    changed = 1;
                }
            }
        }
        if changed == 0 {
            no_change_b();
        }
    }
    changed
}

/// `sub_4D47F0` (0x004D47F0): draw a segmented horizontal/vertical bar.  The
/// step is `(a5 - a4) / (a1 + 2)`.  `sub_52FA80()` gives the first offset;
/// then one call is made before the loop, `a1` calls inside the loop, and one
/// final call.  The colours are 0xFFC0C0C0 for the selected entry
/// (`a2 == -1` initially, `v17 == a2`, `a2 == 0` finally), 0xFF808080
/// otherwise; the special `a3 - 1 == v17` entry uses 0x9FFA0000 when bit
/// 0x10 of `dword_853B5C` is set and 0x9FFAFA00 otherwise.  `draw` receives
/// (color, y) and its last result is returned.
pub fn sub_4d47f0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: f32,
    a5: f32,
    flags_853b5c: u32,
    mut measure_first: impl FnMut() -> f32,
    mut draw: impl FnMut(u32, f32) -> i32,
) -> i32 {
    let step = (a5 - a4) / (a1 + 2) as f32;
    let mut color = if a2 == -1 {
        -4144960i32 as u32
    } else {
        -8355712i32 as u32
    };
    let mut y = a5 - measure_first();
    let _ = draw(color, y);
    y -= step;
    let mut remaining = a1 + 1;
    loop {
        remaining -= 1;
        if remaining == 0 {
            break;
        }
        if remaining == a2 {
            color = -4144960i32 as u32;
        } else if a3 - 1 == remaining {
            color = if flags_853b5c & 0x10 != 0 {
                -1611005952i32 as u32
            } else {
                -1610941952i32 as u32
            };
        } else {
            color = -8355712i32 as u32;
        }
        let _ = draw(color, y);
        y -= step;
    }
    color = if a2 != 0 {
        -8355712i32 as u32
    } else {
        -4144960i32 as u32
    };
    draw(color, y)
}

/// The 32-entry light-class table at `0x5C0820` in the retail executable.
pub const LIGHT_CLASS_TABLE: [f32; 32] = [
    1.0, 1.0, 0.75, 0.8, 0.98, 0.8, 0.75, 0.95, 0.75, 0.75, 0.98, 0.95, 0.95, 0.8, 1.0, 0.75, 0.98,
    0.98, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8, 1.0, 0.87, 0.75, 1.0, 0.87, 0.75, 0.75, 0.6525,
];

/// State consumed and written by `sub_4FF6B0`.
#[derive(Clone, Debug, PartialEq)]
pub struct LightState {
    /// Float at `+180` (the bit-wise clamped factor limit).
    pub limit: f32,
    /// `*(float *)(*(dword *)(a1 + 1140) + 516)`.
    pub intensity: f32,
    /// `*(dword *)(*(dword *)(a1 + 1140) + 596)`.
    pub source_flag_596: i32,
    /// Float at `+1400`.
    pub fade: f32,
    /// Float at `+1084`.
    pub night: f32,
    /// Dword at `+224`.
    pub mode_224: i32,
    /// Dword at `+1244`.
    pub field_1244: i32,
    /// Float at `+1356`.
    pub field_1356: f32,
    /// Word at `+420`.
    pub receiver_flag_420: u16,
    /// Whether the pointer at `+808 + 80*i` (then `+812`) is non-null.
    pub receiver_present: [bool; 4],
    /// Class byte at `object + 8` for each of the four receivers.
    pub receiver_class: [u8; 4],
    /// Fallback class index at `+472`.
    pub fallback_class: i32,
    /// Four output factors at `+1320..+1332`.
    pub factors: [f32; 4],
    /// Four brightness outputs at `+1304..+1316`.
    pub out: [f32; 4],
    /// Last written value for `+2416` (only in the > 0.15 branch).
    pub write_2416: Option<u32>,
}

impl LightState {
    pub fn new(limit: f32, intensity: f32, fade: f32, night: f32) -> Self {
        Self {
            limit,
            intensity,
            source_flag_596: 0,
            fade,
            night,
            mode_224: 0,
            field_1244: 0,
            field_1356: 0.0,
            receiver_flag_420: 0,
            receiver_present: [false; 4],
            receiver_class: [0; 4],
            fallback_class: 0,
            factors: [0.0; 4],
            out: [0.0; 4],
            write_2416: None,
        }
    }
}

/// `sub_4FF6B0` (0x004FF6B0): recompute the per-wheel light factors.  The
/// limit at `+180` is compared by its signed bit pattern with 1.0
/// (`0x3F800000`) and 0.75 (`0x3F400000`): values above 1.0 become 1.0,
/// values below 0.75 become 0.75, and the [0.75, 1.0] interval is preserved.
/// Each of the four factors picks class `receiver class & 0x1F` when
/// `*(word *)(a1 + 420) == 0` and the receiver exists, else the fallback
/// class.  Looking up `LIGHT_CLASS_TABLE`, `field_1244 != 0` maps the class
/// through `(v + 1) * 0.5`, then an additive term driven by mode 224 and a
/// multiplicative term are applied; the `0x7C4CD0` / `0x7C4D30 & 1` flags
/// scale by 1.41.  The final block writes the brightness outputs from the
/// night factor, clamping around `fabs(night) <= 10` and using the 1.75 /
/// 1.5 tail multipliers (with `+2416 = 0.25f` only when `+1356 > 0.15f` and
/// source +596 == 1).  The retail constants read from the executable are
/// 0.5, 0.25, 0.8, 0.9, 1.41, 10.0, 1.75 and 1.5.
pub fn sub_4ff6b0(state: &mut LightState, dim_7c4cd0: bool, dim_7c4d30_bit0: bool) {
    let mut limit = state.limit;
    let bits = limit.to_bits() as i32;
    if bits <= 0x3f80_0000 {
        if bits < 0x3f40_0000 {
            limit = 0.75;
        }
    } else {
        limit = 1.0;
    }
    state.factors = [limit; 4];
    for i in 0..4 {
        let class = if state.receiver_flag_420 == 0 && state.receiver_present[i] {
            state.receiver_class[i] & 0x1f
        } else {
            state.fallback_class as u8
        };
        let mut v9 = LIGHT_CLASS_TABLE[class as usize & 0x1f] as f64;
        if state.field_1244 != 0 {
            v9 = (v9 + 1.0) * 0.5;
        }
        let v10 = v9 * limit as f64;
        let v2 = if state.mode_224 == 2 {
            v10 * 0.25 * 0.8
        } else if state.mode_224 == 1 {
            v10 * 0.25 * 0.9
        } else {
            v10 * 0.25
        };
        let mut f = (v2 + state.factors[i] as f64) as f32;
        f = (f as f64 * v9) as f32;
        if dim_7c4cd0 || dim_7c4d30_bit0 {
            f = (f as f64 * 1.41) as f32;
        }
        state.factors[i] = f;
    }
    let v8 = ((1.0 - state.fade as f64 * 0.5) * state.intensity as f64) as f32;
    if state.night.abs() <= 10.0 {
        let v6 = if dim_7c4cd0 {
            (v8 as f64 * 1.41 + 1.0) as f32
        } else {
            (v8 as f64 + 1.0) as f32
        };
        state.out = [v6; 4];
    } else {
        let v8 = if dim_7c4cd0 {
            (v8 as f64 * 1.41) as f32
        } else {
            v8
        };
        state.out[0] = (state.night as f64 * v8 as f64 + 1.0) as f32;
        state.out[1] = state.out[0];
        let (v3, v4) = if state.field_1356 > 0.15 && state.source_flag_596 == 1 {
            state.write_2416 = Some(0.25f32.to_bits());
            (state.night as f64 * v8 as f64, 1.75)
        } else {
            (state.night as f64 * v8 as f64, 1.5)
        };
        state.out[3] = (v3 * v4 + 1.0) as f32;
        state.out[2] = (v4 * (state.night as f64 * v8 as f64) + 1.0) as f32;
    }
}

/// Dynamic two-wheel state consumed by `sub_4F68B0` (floats are at the byte
/// offsets named in the comments).
#[derive(Clone, Debug, PartialEq)]
pub struct WheelDynState {
    /// Dword at `+2048` (must be 2 or 6).
    pub mode_2048: i32,
    /// Byte at `+1919`; bit 3 forces the fallback path.
    pub flags_1919: u8,
    /// Dword at `+1912` (timestamp).
    pub tick_1912: i32,
    /// Three floats at `+8`, `+12`, `+16`.
    pub pos: [f32; 3],
    /// Three floats at `+20`, `+24`, `+28` (updated velocity).
    pub vel: [f32; 3],
    /// Three floats at `+1968`, `+1972`, `+1976` (target velocity).
    pub target: [f32; 3],
    /// Three floats at `+1920`, `+1924`, `+1928`.
    pub base: [f32; 3],
    /// Three floats at `+720`, `+724`, `+728`.
    pub accel: [f32; 3],
    /// Dword at `+460`.
    pub field_460: i32,
    /// The float-bits value written to `dword_5BD060` (1098907648 = 16.0f).
    pub global_5bd060: u32,
}

/// `sub_4F68B0` (0x004F68B0): two-wheel suspension/velocity integration.
/// Unless mode is 2 or 6 with bit 3 of `+1919` clear, it calls
/// `sub_4F6850(result)`.  The main path interpolates `base + target *
/// (tick - tick_1912) * 0.015625`, computes the error from `pos`, scales it
/// by 0.33 (x and z) and 16 (y), clamps the three accelerations to ±10, ±3
/// and ±10, applies the 1.25 threshold copies, the 0.125 y-threshold copy,
/// the >10 horizontal-magnitude `+460 += 2` event, the integrator's
/// -0.0613125 bias, the 250.0 magnitude hold/clamp (250.0f bits
/// 1132068864), the ±245 position clamp and the final 0.015625 position
/// integration.  All constants were read from the executable at
/// `0x59A56D`, `0x59A575`, `0x59A579`, `0x59A57D`, `0x59A581`, `0x59A585`
/// and `0x5BD064`.
pub fn sub_4f68b0(
    state: &mut WheelDynState,
    tick: i32,
    mut fallback: impl FnMut(&mut WheelDynState),
) {
    const DT: f64 = 0.015625;
    const XZ_ERR_SCALE: f32 = 0.33;
    const Y_ERR_SCALE: f32 = 16.0;
    const Y_THRESHOLD: f32 = 0.125;
    const HORIZONTAL_EVENT: f32 = 10.0;
    const BIAS: f32 = -0.0613125;
    const COPY_THRESHOLD: f32 = 1.25;
    if (state.mode_2048 != 2 && state.mode_2048 != 6) || (state.flags_1919 & 8) != 0 {
        fallback(state);
        return;
    }
    let v13 = (tick - state.tick_1912) as f64 * DT;
    let v10 = (state.target[0] as f64 * v13 + state.base[0] as f64) as f32;
    let v11 = (state.target[1] as f64 * v13 + state.base[1] as f64) as f32;
    let v12 = (state.target[2] as f64 * v13 + state.base[2] as f64) as f32;
    let v5 = v10 - state.pos[0];
    let v6 = v11 - state.pos[1];
    let v7 = v12 - state.pos[2];
    let mut ax = v5 * XZ_ERR_SCALE;
    let mut ay = v6 * Y_ERR_SCALE;
    let mut az = v7 * XZ_ERR_SCALE;
    ax = ax.clamp(-10.0, 10.0);
    az = az.clamp(-10.0, 10.0);
    ay = ay.clamp(-3.0, 3.0);
    state.accel = [ax, ay, az];
    state.global_5bd060 = 1_098_907_648;
    if v5.abs() < COPY_THRESHOLD {
        state.vel[0] = state.target[0];
    }
    if v7.abs() < COPY_THRESHOLD {
        state.vel[2] = state.target[2];
    }
    let v15 = (v7 * v7 + v5 * v5).sqrt();
    if v15.abs() < COPY_THRESHOLD && v6.abs() < Y_THRESHOLD {
        state.vel[1] = state.target[1];
    }
    if v15.abs() > HORIZONTAL_EVENT && state.field_460 == 0 {
        state.field_460 += 2;
    }
    state.vel[1] = (ay as f64 * DT + state.vel[1] as f64) as f32;
    state.vel[1] += BIAS;
    if (state.vel[1] >= 0.0) != (v6 >= 0.0) {
        state.vel[1] = v6;
    }
    let mut v8 = state.vel[0] + ax;
    let mut v9 = state.vel[2] + az;
    let v14 = (v9 * v9 + v8 * v8).sqrt();
    if v14 >= 250.0f32 {
        let v28 = (state.vel[0] + ax).abs();
        if state.vel[0].abs() > v28 {
            state.vel[0] = ax + state.vel[0];
        }
        let v29 = (state.vel[2] + az).abs();
        if state.vel[2].abs() > v29 {
            state.vel[2] = az + state.vel[2];
        }
    } else {
        state.vel[0] = v8;
        state.vel[2] = v9;
    }
    state.vel[0] = state.vel[0].clamp(-245.0, 245.0);
    state.vel[1] = state.vel[1].clamp(-245.0, 245.0);
    state.vel[2] = state.vel[2].clamp(-245.0, 245.0);
    v8 = state.vel[0];
    v9 = state.vel[2];
    let _ = (v8, v9);
    state.pos[0] = (state.vel[0] as f64 * DT + state.pos[0] as f64) as f32;
    state.pos[1] = (state.vel[1] as f64 * DT + state.pos[1] as f64) as f32;
    state.pos[2] = (state.vel[2] as f64 * DT + state.pos[2] as f64) as f32;
    let _ = v13;
}

/// `sub_4DE520` (0x004DE520): build up to 62 border vertices for panel `a1`.
/// The rectangle is `[x1, y1, x2, y2]` from `dword_81154C`; `border_x` is
/// added to x1/subtracted from x2 and `border_y` likewise for y.  The
/// horizontal spacing is `dx * 0.125` (doubled below 640 width) scaled by
/// width * 0.0015625 and truncated to integer pixels; the vertical spacing
/// is `dy * 0.1` (doubled below 640) scaled by height * 0.002083333... and
/// truncated.  Lines start at half a step and stop at `y2`/`x2` or 62
/// vertices.  Every vertex is `[x, y, 0.000015259022, 0.99998474,
/// -1.7055657e38, 0, 0, 0]`.  Before `sub_9E7FAC(vertex_count / 2,
/// vertices, &unk_5BC794)` the flag call `sub_469170(1, 0)` runs.
pub fn sub_4de520(
    rect: [f32; 4],
    screen_w: i32,
    screen_h: i32,
    border_x: f32,
    border_y: f32,
    mut before_submit: impl FnMut(i32, i32),
    submit: impl FnOnce(i32, &[[f32; 8]], i32) -> i32,
) -> i32 {
    let v14 = rect[0] + border_x;
    let v13 = rect[1] + border_y;
    let v6 = rect[2] - border_x;
    let v7 = rect[3] - border_y;
    let dy = v7 - v13;
    let dx = v6 - v14;
    let mut v17 = dy * 0.125_f32;
    let mut v5 = dx * 0.1_f32;
    if screen_w < 640 {
        v17 *= 2.0;
        v5 *= 2.0;
    }
    let step_x = (screen_w as f64 * (v17 as f64 * 0.0015625_f64)) as i32 as f32;
    let step_y = (screen_h as f64 * (v5 as f64 * 0.002083_333_333_333_333_3_f64)) as i32 as f32;
    let mut verts: Vec<[f32; 8]> = Vec::new();
    let mut i: f32 = step_x * 0.5 + v13;
    loop {
        let v15 = i;
        if v15 >= v7 || verts.len() >= 62 {
            break;
        }
        let base = [
            v15,
            0.0,
            0.000_015_259_022,
            0.999_984_74,
            -1.705_565_7e38,
            0.0,
            0.0,
            0.0,
        ];
        let mut a = base;
        a[1] = v14;
        let mut b = base;
        b[1] = v6;
        verts.push(a);
        verts.push(b);
        i = v15 + step_x;
    }
    let mut j: f32 = step_y * 0.5 + v14;
    loop {
        let v12 = j;
        if v12 >= v6 || verts.len() >= 62 {
            break;
        }
        let base = [
            0.0,
            v12,
            0.000_015_259_022,
            0.999_984_74,
            -1.705_565_7e38,
            0.0,
            0.0,
            0.0,
        ];
        let mut a = base;
        a[0] = v13;
        let mut b = base;
        b[0] = v7;
        verts.push(a);
        verts.push(b);
        j = v12 + step_y;
    }
    before_submit(1, 0);
    submit((verts.len() / 2) as i32, &verts, 0x005b_c794)
}

/// Compressed playback queue shared by `sub_4EC520` / `sub_4EC0B0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaybackQueue {
    pub id: i32,
    pub threshold: i32,
    pub capacity: i32,
    /// Four indices per quad (at `+32772` in the original block).
    pub entries: Vec<[i32; 4]>,
    /// Eight dwords per vertex (the original block starting at `+4`).
    pub vertices: Vec<[i32; 8]>,
}

/// `sub_4EC520` (0x004EC520): for a non-empty queue call
/// `sub_469170(1, id)`, `sub_534040()`, then sort the quads with
/// `sub_455C30(count >> 2, &queue[4], &queue[32772])`.  Every entry whose
/// first index is <= `threshold` is kept; otherwise it is removed and the
/// count shrinks by four.  Finally threshold becomes 4095.  Returns the
/// queue.
pub fn sub_4ec520(
    queue: &mut PlaybackQueue,
    mut begin_draw: impl FnMut(i32, i32),
    mut sort: impl FnMut(&mut Vec<[i32; 4]>),
) {
    if queue.entries.is_empty() {
        return;
    }
    begin_draw(1, queue.id);
    sort(&mut queue.entries);
    queue.entries.retain(|e| e[0] <= queue.threshold);
    queue.threshold = 4095;
}

/// `sub_4EC0B0` (0x004EC0B0): same queue compaction, but first calls
/// `sub_454E60` for every removed quad with
/// `(vertices[e0], vertices[e1], vertices[e3], vertices[e2])`.  After the
/// threshold is set to 4095, if `threshold < capacity` the function returns
/// `sub_4EC200()`; otherwise the queue pointer.  The model returns whether
/// the `sub_4EC200` tail was taken.
pub fn sub_4ec0b0(
    queue: &mut PlaybackQueue,
    mut begin_draw: impl FnMut(i32, i32),
    mut draw_quad: impl FnMut(&[i32; 8], &[i32; 8], &[i32; 8], &[i32; 8]),
    mut tail: impl FnMut() -> i32,
) -> bool {
    begin_draw(1, queue.id);
    let mut kept: Vec<[i32; 4]> = Vec::with_capacity(queue.entries.len());
    for e in &queue.entries {
        if e[0] <= queue.threshold {
            kept.push(*e);
        } else {
            let v0 = &queue.vertices[e[0] as usize];
            let v1 = &queue.vertices[e[1] as usize];
            let v3 = &queue.vertices[e[3] as usize];
            let v2 = &queue.vertices[e[2] as usize];
            draw_quad(v0, v1, v3, v2);
        }
    }
    queue.entries = kept;
    queue.threshold = 4095;
    if queue.threshold < queue.capacity {
        tail();
        true
    } else {
        false
    }
}

/// Registry key used by `sub_4FAAF0` / `sub_4FAC70` (ASCII at 0x199E03).
pub const NETWORK_DEVELOP_KEY: &str = "SOFTWARE\\Electronic Arts\\Network Play System\\DLL";
/// Registry value checked by `sub_4FAAF0` (ASCII at 0x199E03 + len).
pub const NETWORK_DEVELOP_VALUE: &str = "DEVELOP_MODE";
/// The five strings `sub_4FAAF0` accepts as "developer mode on".
pub const NETWORK_DEVELOP_ON: [&str; 5] = ["ON", "1", "on", "yes", "YES"];

/// `sub_4FAAF0` (0x004FAAF0): open
/// `HKLM\SOFTWARE\Electronic Arts\Network Play System\DLL`, query
/// `DEVELOP_MODE`, and close the key on both exit paths.  Returns 1 iff the
/// query succeeded and the value equals "ON", "1", "on", "yes" or "YES";
/// any open or query failure returns 0.
pub fn sub_4faaf0(
    open: impl FnOnce(&str) -> Option<i32>,
    mut query: impl FnMut(i32, &str) -> Option<String>,
    mut close: impl FnMut(i32),
) -> i32 {
    let Some(handle) = open(NETWORK_DEVELOP_KEY) else {
        return 0;
    };
    let value = query(handle, NETWORK_DEVELOP_VALUE);
    close(handle);
    if let Some(value) = value {
        if NETWORK_DEVELOP_ON.contains(&value.as_str()) {
            return 1;
        }
    }
    0
}

/// `sub_4FAC70` (0x004FAC70): open the network developer key and look up
/// `value_names[index]`.  If `sub_4FAAF0()` returned 1, first try the same
/// name with `_DEVELOP` appended; a value of 1 from that query returns 1
/// after closing.  Otherwise query the plain name, close and return that
/// query's value.  (The suffix literal is at 0x199E51; the lookup table is
/// `off_5BD1B0`.)
pub fn sub_4fac70<const N: usize>(
    index: usize,
    value_names: &[&str; N],
    mut open: impl FnMut(&str) -> Option<i32>,
    dev_mode_enabled: impl FnOnce() -> bool,
    mut query: impl FnMut(i32, &str) -> i32,
    mut close: impl FnMut(i32),
) -> i32 {
    let Some(handle) = open(NETWORK_DEVELOP_KEY) else {
        return 0;
    };
    let base = value_names[index];
    if dev_mode_enabled() {
        let develop = format!("{base}_DEVELOP");
        if query(handle, &develop) == 1 {
            close(handle);
            return 1;
        }
    }
    let value = query(handle, base);
    close(handle);
    value
}

/// The three return values of `sub_4C2870`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuSelector {
    Ptr68,
    Ptr7c,
    Ptr90,
}

/// `sub_4C2870` (0x004C2870): choose one of three server/menu selector
/// strings.  `dword_676170 != 0` returns `off_5B9C90` only when
/// `dword_676188 != -1`, otherwise `off_5B9C7C`.  The latter is also
/// returned when the positive fast path succeeds.  Otherwise scan A
/// (`sub_451060`): any entry whose `v1[2] != -1` releases `v1[1]` and
/// returns `off_5B9C7C`.  Then scan B (`sub_451090`): when `sub_452C20`
/// yields -1 release `v3` and return `off_5B9C7C`.  Falling through yields
/// `off_5B9C68`.
pub fn sub_4c2870(
    dword_676170: i32,
    dword_676188: i32,
    has_priority_entry: bool,
    mut scan_a: impl FnMut(i32) -> Option<(i32, i32)>,
    mut scan_b: impl FnMut(i32) -> Option<(i32, i32)>,
    mut release: impl FnMut(i32),
) -> MenuSelector {
    if dword_676170 != 0 {
        return if dword_676188 == -1 {
            MenuSelector::Ptr7c
        } else {
            MenuSelector::Ptr90
        };
    }
    if has_priority_entry {
        return MenuSelector::Ptr7c;
    }
    let mut i = 0;
    while let Some((v1, v2)) = scan_a(i) {
        if v2 != -1 {
            release(v1);
            return MenuSelector::Ptr7c;
        }
        i += 1;
    }
    let mut i = 0;
    while let Some((v3, v6)) = scan_b(i) {
        if v6 == -1 {
            release(v3);
            return MenuSelector::Ptr7c;
        }
        i += 1;
    }
    MenuSelector::Ptr68
}

/// `sub_4CF3C0` (0x004CF3C0): the mode-2/main-menu screen dispatcher.
/// Returns false when `dword_828FDC != 0` or neither entry condition holds.
/// Otherwise `sub_4CF490()` is probed; when it succeeds, the profile flag
/// from `sub_43C660(entry_kind) + 504` selects `sub_4CF750` (bit 0x20) or
/// `sub_4CF560`, then `sub_52F810` and `sub_4D7D40` run.
pub fn sub_4cf3c0(
    dword_828fdc: i32,
    entry_kind: i32,
    class_first_table: Option<i32>,
    class_second_table: Option<i32>,
    time_before: bool,
    mode_7c4be4: i32,
    mut probe: impl FnMut() -> bool,
    mut profile_flags: impl FnMut(i32) -> u8,
    mut on_alt: impl FnMut(),
    mut on_normal: impl FnMut(),
    mut after: impl FnMut(),
    mut dispatch: impl FnMut(),
) -> bool {
    if dword_828fdc != 0 {
        return false;
    }
    let class = class_first_table.unwrap_or_else(|| class_second_table.unwrap_or(0));
    let cond = (class != 16 && time_before) || (entry_kind != 1 && mode_7c4be4 == 2);
    if !cond || !probe() {
        return false;
    }
    let flags = profile_flags(entry_kind);
    if flags & 0x20 != 0 {
        on_alt();
    } else {
        on_normal();
    }
    after();
    dispatch();
    true
}

/// Layout values produced by `sub_4E6720`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnListLayout {
    /// x of the first alternating row line (`left_x + 5`).
    pub row_x0: i32,
    /// The alternating line colors, one per row in `[0, top_y - 10)`.
    pub row_colors: Vec<i32>,
    /// `text_x - 3 + sum(widths[0..j])` for j in `1..count`.
    pub text_x: Vec<i32>,
    /// `text_x + 4 + sum(widths[0..count])`.
    pub total_text_x: i32,
    /// Last loop value in EAX, i.e. `count`.
    pub result: i32,
}

/// `sub_4E6720` (0x004E6720): layout of the scrollable list columns.
/// Starts with the four-equal-color fill `-16777210`, the three separator
/// colors `-16757826`, `-16777210`, `-16777210`, then for `v9 < top_y - 10`
/// emits alternating row colors: `v12 % 4 >= 2` uses `-16773338`, otherwise
/// `-16641238`, starting with `v12 = 1`.  Separately it sums the per-column
/// widths at `a1 + 132`: `v3 = text_x + 4 + sum(widths)`, and for every
/// `j = 1..count` `v4 = text_x - 3 + sum(widths[0..j])`.
pub fn sub_4e6720(
    left_x: i32,
    top_y: i32,
    text_x: i32,
    count: i32,
    widths: &[u8],
) -> ColumnListLayout {
    let mut layout = ColumnListLayout::default();
    let mut v6 = left_x + 5;
    let v8 = top_y - 10;
    let mut v9 = 0;
    let mut v12 = 1;
    while v9 < v8 {
        layout
            .row_colors
            .push(if v12 % 4 >= 2 { -16773338 } else { -16641238 });
        layout.row_x0 = v6;
        v9 += 1;
        v6 += 1;
        v12 += 1;
    }
    let mut v3 = text_x + 4;
    for w in widths.iter().take(count.max(0) as usize) {
        v3 += *w as i32;
    }
    layout.total_text_x = v3;
    for j in 1..count {
        let mut v4 = text_x - 3;
        for w in widths.iter().take(j as usize) {
            v4 += *w as i32;
        }
        layout.text_x.push(v4);
    }
    layout.result = count;
    layout
}

/// `sub_48ACD0` (0x0048ACD0): navigation key handler for the save/replay
/// list controller.  Key values below 0x0D are ignored.  `0x4800` invokes
/// `sub_48AA60(a1, a2, 0)` and `20480` invokes `sub_48A910(a1, a2, 0)`,
/// both returning 2; other values above 0x0D return 0.  For key 0x0D,
/// `sub_48ABA0(a1, mouse_x - pane_x, mouse_y - pane_y) != 0` returns 2;
/// otherwise `!sub_48AC90(...) && *(char *)(a1+10) >= 0` calls
/// `sub_48B0E0(0)`.  A row index past `sub_487C50` returns 2.  The selection
/// action `sub_48AB00` result: 0 -> return 2; <=1 -> `sub_48AA60(..., 1)`;
/// 3 -> `sub_48A910(..., 1)`; every path returns 2 after key 0x0D.
pub fn sub_48acd0(
    count: i32,
    key: u16,
    pane_x: i32,
    pane_y: i32,
    mouse_x: i32,
    mouse_y: i32,
    hit_ok: bool,
    scroll_ok: bool,
    signed_flag10: bool,
    row_index: i32,
    wheel_mode: i32,
    mut select: impl FnMut(i32),
    mut activate: impl FnMut(i32),
    mut reset_cursor: impl FnMut(),
) -> i32 {
    let _ = (mouse_x - pane_x, mouse_y - pane_y);
    if count == 0 || key < 0x0d {
        return 0;
    }
    if key > 0x0d {
        if key == 0x4800 {
            select(0);
            return 2;
        }
        if key == 20480 {
            activate(0);
            return 2;
        }
        return 0;
    }
    if hit_ok {
        return 2;
    }
    if !scroll_ok && signed_flag10 {
        reset_cursor();
    }
    if row_index >= count {
        return 2;
    }
    if wheel_mode == 0 {
        return 2;
    }
    if wheel_mode <= 1 {
        select(1);
    } else if wheel_mode == 3 {
        activate(1);
    }
    2
}

/// `sub_4B2E10` (0x004B2E10): key handler for the car-selection list.
/// Keys below 0x0D return 0.  `0x4800` -> `sub_4B2CE0(..., 0)` and 20480 ->
/// `sub_4B2C50(..., 0)`, both return 2; other keys above 0x0D return 0.
/// For key 0x0D: a one-entry list or failed `sub_4B2DE0` hit test calls
/// `sub_4B30D0(0)` and returns 2; `count >= max` returns 2 without action;
/// selection results 1 and 3 call `sub_4B2CE0(..., 1)` / `sub_4B2C50(...,
/// 1)` respectively while 0 and every other value just return 2.
pub fn sub_4b2e10(
    count: i32,
    max: i32,
    key: u16,
    hit_ok: bool,
    selected: i32,
    mut scroll: impl FnMut(i32),
    mut wheel: impl FnMut(i32),
    mut kick: impl FnMut(i32),
) -> i32 {
    if key < 0x0d {
        return 0;
    }
    if key > 0x0d {
        if key == 0x4800 {
            scroll(0);
            return 2;
        }
        if key == 20480 {
            wheel(0);
            return 2;
        }
        return 0;
    }
    if count == 1 || !hit_ok {
        kick(0);
        return 2;
    }
    if count >= max {
        return 2;
    }
    if selected == 1 {
        scroll(1);
    } else if selected == 3 {
        wheel(1);
    }
    2
}

/// Linked-list node shared by the two list drawing helpers `sub_489DC0` and
/// `sub_489F40` (dword indices `1` text, `2` flags, `3` flags, `4` width,
/// `6` extra flag).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowNode {
    pub next: Option<usize>,
    pub text: Option<String>,
    pub flag2: u8,
    pub flag3: u8,
    pub width4: i32,
    pub extra6: i32,
}

/// `sub_489DC0` (0x00489DC0): walk the linked list beginning at `start`.
/// `v27 = 255`; for every node `v22 = v19`, `v23 = v20 + 1`; when bit 0x10
/// of `ctx+11` is clear and `ctx+140 == v21`, `v18[6] != 0` adds 5 and
/// `sub_5374F0(-65536, -65536)` runs.  For a node with text, the measured
/// size `(int16)sub_49F240(0, a7)` vertically centers the row when
/// `width/2 + v22 - measured/2 <= v19 + 5`, shifting `v22` to `v19 + 6`;
/// then color becomes `a5 | (255 << 24)` and the draw mode is 2.  `v19`
/// advances by `width + 1`; the function returns the last enumerated index.
pub fn sub_489dc0(
    flags_11: u8,
    selected_index: i32,
    nodes: &[RowNode],
    start: Option<usize>,
    start_x: i32,
    start_y: i32,
    color: i32,
    font: i32,
    mut backdrop: impl FnMut(i32, i32),
    mut measure: impl FnMut(i32) -> i32,
    mut draw: impl FnMut(i32, i32, i32, i32),
) -> Option<i32> {
    let mut current = start;
    let mut y = start_y;
    let mut index = 0i32;
    let mut result = None;
    while let Some(i) = current {
        let node = &nodes[i];
        let mut v22 = y;
        let mut v23 = start_x + 1;
        if flags_11 & 0x10 == 0 && selected_index == index {
            if node.extra6 != 0 {
                v23 += 5;
            }
            backdrop(-65536, -65536);
        }
        if node.text.is_some() {
            let measured = (measure(font) as i16) as i32;
            if node.width4 / 2 + v22 - measured / 2 <= y + 5 {
                v22 = y + 6;
            }
            draw(2, color | (0xFF << 24), v23, v22);
        }
        y += node.width4 + 1;
        result = Some(index);
        index += 1;
        current = node.next;
    }
    result
}

/// `sub_489F40` (0x00489F40): the parallel-list variant of the row drawer.
/// `v20 = *(a1+4)` and `v17 = a2` walk two linked lists simultaneously,
/// `v23` counts nodes, and `v21` accumulates `v17[4] + 1`.  Text at
/// `v20[1]` selects `a7` by default, `a8` when `a5 != 0 || a6 == v23`, and
/// `-1` (or `color | 0xFF000000`) when `v20[2] & 2` is set and
/// `dword_9E6D54 & 8` is clear.  `v17[3]` bit 0 -> mode 0, bit 2 -> mode
/// 2, else mode 1.  Returns the last enumerated index.
pub fn sub_489f40(
    a_nodes: &[RowNode],
    start_a: Option<usize>,
    b_nodes: &[RowNode],
    start_b: Option<usize>,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    tick_9e6d54: u32,
    mut prepare: impl FnMut(i32),
    mut draw: impl FnMut(i32, i32),
) -> Option<i32> {
    let mut ia = start_a;
    let mut ib = start_b;
    let mut index = 0i32;
    let mut v21 = 0i32;
    let mut result = None;
    while let Some(i) = ia {
        let a = &a_nodes[i];
        if a.text.is_some() {
            let mut color = a7;
            if a5 != 0 || a6 == index {
                color = a8;
            }
            if a.flag2 & 2 != 0 && tick_9e6d54 & 8 == 0 {
                color = -1;
            } else {
                color |= 0xFF << 24;
            }
            prepare(v21);
            let mode = match ib {
                Some(j) => {
                    let b = &b_nodes[j];
                    if b.flag3 & 1 != 0 {
                        0
                    } else if b.flag3 & 4 != 0 {
                        2
                    } else {
                        1
                    }
                }
                None => 1,
            };
            draw(mode, color);
        }
        if let Some(j) = ib {
            v21 += b_nodes[j].width4 + 1;
            ib = b_nodes[j].next;
        }
        ia = a.next;
        result = Some(index);
        index += 1;
    }
    result
}

/// `sub_4DF910` (0x004DF910): load one named four-slot replay/record file.
/// The path is `sprintf("%s%s", base, a1)` (0x599D34).  After opening it
/// (`sub_548540`) the function loops `i = 0..4`, formats `"%04d"` (0x599D39)
/// and calls `sub_5334F0` with the handle, slot table entry
/// `0x81ACC0 + 12*i`, the formatted name, 0x100 and 3; the close result
/// from `sub_545B30` is returned.
pub fn sub_4df910(
    base: &str,
    a1: &str,
    open: impl FnOnce(&str) -> i32,
    mut install: impl FnMut(i32, i32, &str, i32, i32, i32) -> i32,
    close: impl FnOnce(i32) -> i32,
) -> i32 {
    let path = format!("{base}{a1}");
    let handle = open(&path);
    for i in 0..4 {
        let name = format!("{i:04}");
        let _ = install(handle, i, &name, 0x0081_acc0 + 12 * i, 0x100, 3);
    }
    close(handle)
}

fn c_strcmp(a: &str, b: &str) -> i32 {
    let mut ai = a.as_bytes().iter();
    let mut bi = b.as_bytes().iter();
    loop {
        let ca = ai.next().copied().unwrap_or(0);
        let cb = bi.next().copied().unwrap_or(0);
        if ca != cb || ca == 0 {
            return ca as i32 - cb as i32;
        }
    }
}

/// `sub_4FC9D8` (0x004FC9D8): after the language setup calls, compare the
/// current language string with the six table entries at `0x5BD160` using
/// `sub_54A970` (strcmp).  The first equal entry is stored in
/// `dword_8287B8` and 0 is returned; if none equal, the index becomes 0 and
/// the last non-zero comparison result is returned.
pub fn sub_4fc9d8(current: &str, candidates: &[&str; 6], state: &mut i32) -> i32 {
    let mut last = 0;
    for (i, candidate) in candidates.iter().enumerate() {
        last = c_strcmp(current, candidate);
        if last == 0 {
            *state = i as i32;
            return 0;
        }
    }
    *state = 0;
    last
}

/// `sub_4CA6D0` (0x004CA6D0): allocate a 16-byte packet (`sub_510B60(&p,
/// 16)`).  On success set word at +4 to 5, dword at +0 to 0, dword at +8
/// to 4 and dword at +12 to `dword_8287C8`; then `sub_510C00()` produces a
/// pair of dwords which is returned.  `allocate` receives the size 16.
pub fn sub_4ca6d0(
    cookie: u32,
    mut allocate: impl FnMut(usize) -> Option<[u8; 16]>,
    finish: impl FnOnce() -> (u32, u32),
) -> ([u8; 16], [u32; 2]) {
    let mut packet = [0u8; 16];
    if let Some(p) = allocate(16) {
        packet = p;
        packet[0..4].fill(0);
        packet[4..6].copy_from_slice(&5u16.to_le_bytes());
        packet[8..12].copy_from_slice(&4u32.to_le_bytes());
        packet[12..16].copy_from_slice(&cookie.to_le_bytes());
    }
    let (a, b) = finish();
    (packet, [a, b])
}

/// Network provider entry built by `sub_4F2890` (arrays at 0x823E08,
/// 0x823E16, 0x823E18 and 0x823E1C strided by 44 / 11).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NetEntry {
    pub name: String,
    pub field_3e16: u8,
    pub address: [u8; 16],
    pub field_3e18: i32,
    pub field_3e1c: i32,
}

/// `sub_4F2890` (0x004F2890): if fewer than seven network entries exist,
/// probe DirectPlay.  The first `strstr` returning null marks the entry
/// (`dword_823E18 = 1`) and skips the name copy (`strncpy(a2, a2)`);
/// otherwise a non-zero second probe selects "DirectPlay IPX", and a zero
/// second probe with non-zero third probe selects "DirectPlay TCP".  The
/// common tail clears the byte at 0x823E16, copies `*a1` into the 16-byte
/// address slot at +24, sets `dword_823E1C = 1`, increments the count and
/// returns 1.  Returns 0 when the count is already 7.
pub fn sub_4f2890(
    entries: &mut [NetEntry],
    count: &mut i32,
    probes: [bool; 3],
    address: [u8; 16],
    mut copy_name: impl FnMut(&mut String, &str),
) -> i32 {
    let idx = *count as usize;
    if *count >= 7 || idx >= entries.len() {
        return 0;
    }
    if !probes[0] {
        entries[idx].field_3e18 = 1;
    } else if probes[1] {
        copy_name(&mut entries[idx].name, "DirectPlay IPX");
    } else if probes[2] {
        copy_name(&mut entries[idx].name, "DirectPlay TCP");
    }
    entries[idx].field_3e16 = 0;
    entries[idx].address = address;
    entries[idx].field_3e1c = 1;
    *count += 1;
    1
}

/// A racer row used by `sub_4A3FC0` (row index from `+536 -> +104`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StandingsSlot {
    pub row: usize,
    pub flags_504: u8,
    pub word_34: i32,
    pub word_2: i32,
    pub mode_684: i32,
}

/// `sub_4A3FC0` (0x004A3FC0): reset the first racer when more than one is
/// present (`word_34 = 0`, `mode_684 = 2`), clear 32 units, then for
/// `v7 = 0..=8` fetch racer `sub_4A5850(0, v7)` and include it when it is
/// non-null and either byte `+504` bit 3 is clear or `word_34 != 0`.  Each
/// included racer gets the next rank (0, 1, ...) in `word_2`; the global
/// counter (`*(word *)byte_7C4BF8`) is incremented and the last loop value
/// 8 is returned.  The two `sub_4A5700` calls are `(2, 1)` and `(0, 1)`.
pub fn sub_4a3fc0(
    slots: &mut [StandingsSlot],
    total: i32,
    mut begin: impl FnMut(i32, i32),
    mut get: impl FnMut(i32, i32) -> Option<usize>,
    mut clear: impl FnMut(i32),
    mut increment: impl FnMut(),
) -> i32 {
    begin(2, 1);
    if let Some(i) = get(0, 0) {
        if total > 1 {
            slots[i].word_34 = 0;
            slots[i].mode_684 = 2;
        }
    }
    clear(32);
    begin(0, 1);
    let mut next_rank = 0;
    for v7 in 0..=8 {
        if let Some(i) = get(0, v7) {
            let slot = &mut slots[i];
            if slot.flags_504 & 8 == 0 || slot.word_34 != 0 {
                slot.word_2 = next_rank;
                next_rank += 1;
            }
        }
    }
    increment();
    8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_484e10_maps_replay_kind_and_bounds_the_high_score() {
        assert_eq!(
            (0..5).map(replay_track_for_kind).collect::<Vec<_>>(),
            vec![780, 781, 782, 783, 481]
        );
        assert_eq!(replay_track_for_kind(-1), -1);
        assert_eq!(replay_track_for_kind(5), -1);

        let info = ReplayInfo {
            kind: 4,
            field_4320: 0x12,
            score: 123,
            track_id: 0x51,
        };
        let mut path = String::new();
        let published = RefCell::new(Vec::new());
        let r = sub_484e10(
            &mut path,
            "R:\\",
            |p| p == "R:\\replay.rp4",
            |p| {
                assert_eq!(p, "R:\\replay.rp4");
                Some(info.clone())
            },
            || true,
            |track, i| published.borrow_mut().push((track, i.score, i.track_id)),
            || 0,
        );
        assert_eq!((r, path.as_str()), (0, "R:\\replay.rp4"));
        assert_eq!(&*published.borrow(), &[(481, 123, 0x51)]);

        // 0x13 is one past the guard; the header maps but is not published.
        let mut path = "X".to_string();
        let published = RefCell::new(Vec::new());
        let _ = sub_484e10(
            &mut path,
            "R:\\",
            |_| true,
            |_| {
                Some(ReplayInfo {
                    kind: 0,
                    field_4320: 0x13,
                    ..info.clone()
                })
            },
            || true,
            |t, _| published.borrow_mut().push(t),
            || 0,
        );
        assert!(published.borrow().is_empty());

        // An unknown kind leaves the track id at -1, so the screen is skipped.
        let published = CellLite::new(0);
        let mut path = "x".to_string();
        let _ = sub_484e10(
            &mut path,
            "R:\\",
            |_| true,
            |_| {
                Some(ReplayInfo {
                    kind: 9,
                    ..info.clone()
                })
            },
            || {
                published.set(published.get() + 1);
                true
            },
            |_, _| unpublished(),
            || 0,
        );
        assert_eq!(published.get(), 0);
    }

    fn unpublished() {
        panic!("no publish for invalid kind");
    }

    #[derive(Default)]
    struct CellLite(std::cell::Cell<i32>);
    impl CellLite {
        fn new(v: i32) -> Self {
            Self(std::cell::Cell::new(v))
        }
        fn get(&self) -> i32 {
            self.0.get()
        }
        fn set(&self, v: i32) {
            self.0.set(v);
        }
    }

    #[test]
    fn sub_485640_4858b0_485970_build_the_three_save_templates() {
        for (which, kind, ext) in [
            (0, "ghost.gst", "gst"),
            (1, "replay.rp4", "rp4"),
            (2, "replay.vcr", "vcr"),
        ] {
            let log = RefCell::new(Vec::new());
            let after_called = std::cell::Cell::new(0u8);
            let r = match which {
                0 => sub_485640(
                    "R:\\",
                    "SLOT",
                    |p| {
                        log.borrow_mut().push(format!("exists:{p}"));
                        true
                    },
                    |p| {
                        log.borrow_mut().push(format!("open:{p}"));
                        Some(0x44)
                    },
                    |h| log.borrow_mut().push(format!("prepare:{h}")),
                    |h, p| {
                        log.borrow_mut().push(format!("write:{h}:{p}"));
                        h
                    },
                    |h| {
                        log.borrow_mut().push(format!("close:{h}"));
                        0
                    },
                ),
                1 => sub_4858b0(
                    "R:\\",
                    "SLOT",
                    |p| {
                        log.borrow_mut().push(format!("exists:{p}"));
                        true
                    },
                    |p| {
                        log.borrow_mut().push(format!("open:{p}"));
                        Some(0x44)
                    },
                    |h| log.borrow_mut().push(format!("prepare:{h}")),
                    |h, p| {
                        log.borrow_mut().push(format!("write:{h}:{p}"));
                        h
                    },
                    |h| {
                        log.borrow_mut().push(format!("close:{h}"));
                        0
                    },
                    || after_called.set(after_called.get() + 1),
                ),
                _ => sub_485970(
                    "R:\\",
                    "SLOT",
                    |p| {
                        log.borrow_mut().push(format!("exists:{p}"));
                        true
                    },
                    |p| {
                        log.borrow_mut().push(format!("open:{p}"));
                        Some(0x44)
                    },
                    |h| log.borrow_mut().push(format!("prepare:{h}")),
                    |h, p| {
                        log.borrow_mut().push(format!("write:{h}:{p}"));
                        h
                    },
                    |h| {
                        log.borrow_mut().push(format!("close:{h}"));
                        0
                    },
                ),
            };
            assert_eq!(r, 1);
            let primary = format!("R:\\{kind}");
            let save = format!("R:\\Saves\\SLOT.{ext}");
            assert_eq!(
                &*log.borrow(),
                &[
                    format!("exists:{primary}"),
                    format!("open:{primary}"),
                    "prepare:68".to_string(),
                    format!("write:68:{save}"),
                    "close:68".to_string(),
                ]
            );
            assert_eq!(after_called.get(), u8::from(which == 1));
        }

        // Missing file: return 0 without opening.  Failed open: return 0 even
        // though existence passed.
        assert_eq!(
            sub_485640(
                "b/",
                "s",
                |_| false,
                |_| -> Option<i32> { None },
                |_| {},
                |_, _| 0,
                |_| 0
            ),
            0
        );
        assert_eq!(
            sub_485970("b/", "s", |_| true, |_| None, |_| {}, |_, _| 0, |_| 0),
            0
        );
        assert_eq!(
            sub_4858b0(
                "b/",
                "s",
                |_| true,
                |_| None,
                |_| {},
                |_, _| 0,
                |_| 0,
                || panic!("must not run after a failed open")
            ),
            0
        );
    }

    #[test]
    fn sub_485b20_and_sub_497c90_use_the_ida_resource_ids_and_handles() {
        let ids = RefCell::new(Vec::new());
        let reg = RefCell::new(Vec::new());
        let r = sub_485b20(
            |id, prev| {
                ids.borrow_mut().push((id, prev));
                if id == 0x24c {
                    0x11
                } else {
                    0x0000_0007_1234_5678
                }
            },
            |a, b, c, d, e| {
                reg.borrow_mut().push((a, b, c, d, e));
                0x55
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(&*ids.borrow(), &[(0x24c, None), (0x3ea, Some(0x11))]);
        assert_eq!(&*reg.borrow(), &[(2, 7, 0x11, 1024, 0)]);

        let ids = RefCell::new(Vec::new());
        let reg = RefCell::new(Vec::new());
        let r = sub_497c90(
            |id, prev| {
                ids.borrow_mut().push((id, prev));
                if id == 0x3f0 {
                    0x22
                } else {
                    0x0000_0003_0000_0000
                }
            },
            |a, b, c, d, e| {
                reg.borrow_mut().push((a, b, c, d, e));
                0x77
            },
        );
        assert_eq!(r, 2);
        assert_eq!(&*ids.borrow(), &[(0x3f0, None), (0x3f1, Some(0x22))]);
        assert_eq!(&*reg.borrow(), &[(2, 3, 0x22, 1024, 0)]);
    }

    #[test]
    fn sub_485f20_and_sub_495970_query_the_expected_ids_and_register_tables() {
        let lookups = RefCell::new(Vec::new());
        let reg = RefCell::new(Vec::new());
        let r = sub_485f20(
            || 4,
            |index, out| {
                assert_eq!(index, 4);
                out.push_str("SLOT_A");
                1
            },
            |id, name| {
                lookups.borrow_mut().push((id, name.to_string()));
                id
            },
            |a, b, c, d, e, f, g, h| {
                reg.borrow_mut().push((a, b, c, d, e, f, g, h));
                3
            },
        );
        assert_eq!(r, 2);
        assert_eq!(
            &*lookups.borrow(),
            &[
                (0x377, "SLOT_A".to_string()),
                (0x2fb, "SLOT_A".to_string()),
                (0x2fc, "SLOT_A".to_string())
            ]
        );
        assert_eq!(&*reg.borrow(), &[(2, 0x377, 0x2fb, 2, 0, 1, 0, 0x485ec0)]);

        for (flag, first_id) in [(true, 0x41), (false, 0x42)] {
            let ids = RefCell::new(Vec::new());
            let reg = RefCell::new(Vec::new());
            let r = sub_495970(
                flag,
                |id| {
                    ids.borrow_mut().push(id);
                    id * 2
                },
                |a, b, c, d, e, f, g, h| {
                    reg.borrow_mut().push((a, b, c, d, e, f, g, h));
                    0x99
                },
            );
            assert_eq!(r, 0x99);
            assert_eq!(&*ids.borrow(), &[first_id, 0x3d4, 0x325]);
            assert_eq!(
                &*reg.borrow(),
                &[(1, first_id * 2, 0x3d4 * 2, 2, 0, 1, 0, 0x4958d0)]
            );
        }

        // A missing selection or failed name lookup skips registration.
        let mut registered = false;
        assert_eq!(
            sub_485f20(
                || -1,
                |_, _| panic!("negative index"),
                |_, _| panic!("must not lookup"),
                |_, _, _, _, _, _, _, _| {
                    registered = true;
                    0
                }
            ),
            2
        );
        assert!(!registered);
    }

    #[test]
    fn sub_4862c0_dispatches_modes_and_updates_widget_bits() {
        let mut widgets = vec![UiWidget::new(0x80), UiWidget::new(0), UiWidget::new(0)];
        let modes = RefCell::new(Vec::new());
        let r = sub_4862c0(
            2,
            0,
            true,
            |m| modes.borrow_mut().push(m),
            &mut widgets,
            Some(0),
            Some(1),
            Some(2),
            false,
            false,
            false,
        );
        assert_eq!(r, 0);
        assert_eq!(&*modes.borrow(), &[2]);
        assert_eq!(widgets[0].flags & 0x80, 0);

        // Empty list: description hidden, both buttons get bit 0.
        let mut widgets = vec![UiWidget::new(0), UiWidget::new(0), UiWidget::new(0)];
        let _ = sub_4862c0(
            0,
            0,
            false,
            |_| panic!("same mode"),
            &mut widgets,
            Some(0),
            Some(1),
            Some(2),
            false,
            true,
            true,
        );
        assert_eq!(widgets[0].flags & 0x80, 0x80);
        assert_eq!(widgets[1].flags & 1, 1);
        assert_eq!(widgets[2].flags & 1, 1);

        // Non-empty list and old mode 0: delete is enable when lookup fails or
        // the lookup succeeds and strcmp returns zero; load is always clear.
        for (lookup_ok, strcmp_ok, expected) in
            [(false, true, 1), (true, false, 0), (true, true, 1)]
        {
            let mut widgets = vec![UiWidget::new(0), UiWidget::new(1), UiWidget::new(1)];
            let _ = sub_4862c0(
                0,
                0,
                true,
                |_| {},
                &mut widgets,
                Some(0),
                Some(1),
                Some(2),
                true,
                lookup_ok,
                strcmp_ok,
            );
            assert_eq!(widgets[1].flags & 1, expected);
            assert_eq!(widgets[2].flags & 1, 0);
        }

        // With a non-zero old mode the delete button stays disabled even if
        // the string test would otherwise succeed.
        let mut widgets = vec![UiWidget::new(0); 3];
        let _ = sub_4862c0(
            1,
            3,
            true,
            |_| {},
            &mut widgets,
            None,
            Some(1),
            Some(2),
            true,
            true,
            true,
        );
        assert_eq!(widgets[1].flags & 1, 0);
        assert_eq!(widgets[2].flags & 1, 0);
    }

    #[test]
    fn sub_4863f0_wires_the_file_browser_handlers() {
        let mut widgets = vec![UiWidget::new(0); 5];
        let mut state = FileMenuState::default();
        let names = RefCell::new(Vec::new());
        let calls = RefCell::new(Vec::new());
        let r = sub_4863f0(
            &mut widgets,
            |name| {
                names.borrow_mut().push(name.to_string());
                match name {
                    "FILE_LIST" => Some(0),
                    "DESCRIPTION_BOX" => Some(1),
                    "DELETE_FILE" => Some(2),
                    "LOAD_NOW" => Some(3),
                    _ => None,
                }
            },
            &mut state,
            |v| calls.borrow_mut().push(format!("clear:{v}")),
            || calls.borrow_mut().push("init_list".to_string()),
            || calls.borrow_mut().push("init_desc".to_string()),
        );
        assert_eq!(r, 0);
        assert_eq!(
            &*names.borrow(),
            &["FILE_LIST", "DESCRIPTION_BOX", "DELETE_FILE", "LOAD_NOW"]
        );
        assert_eq!(widgets[0].handler[32], 0x486060);
        assert_eq!(widgets[1].handler[28], 0x485fd0);
        assert_eq!(widgets[2].handler[33], 0x485f20);
        assert_eq!(widgets[3].handler[33], 0x485b80);
        assert_eq!(widgets[4].handler, [0; 40]);
        assert_eq!(
            state,
            FileMenuState {
                file_list: Some(0),
                delete_button: Some(2),
                load_button: Some(3),
                mode_a: 0,
                mode_b: 0
            }
        );
        assert_eq!(&*calls.borrow(), &["clear:1200", "init_list", "init_desc"]);
    }

    #[test]
    fn sub_4881b0_selects_table_columns_and_validates_both_sentinels() {
        let mut row = [0i32; 23];
        row[1] = 11;
        row[3] = 33;
        row[5] = 55;
        row[7] = 77;
        row[18] = 100;
        let table = [row];
        let log = RefCell::new(Vec::new());
        let r = sub_4881b0(
            &table,
            0,
            0,
            0x123,
            |v| {
                log.borrow_mut().push(format!("measure:{v}"));
                9
            },
            |alt| log.borrow_mut().push(format!("alt:{alt}")),
            || {
                log.borrow_mut().push("offset".to_string());
                5
            },
            |a, b| {
                log.borrow_mut().push(format!("submit:{a}:{b}"));
                0xAA
            },
        );
        assert_eq!(r, 0xAA);
        assert_eq!(
            &*log.borrow(),
            &["measure:291", "alt:false", "offset", "submit:0:105"]
        );

        let log = RefCell::new(Vec::new());
        let _ = sub_4881b0(
            &table,
            0,
            1,
            0,
            |_| 0,
            |alt| log.borrow_mut().push(format!("alt:{alt}")),
            || 7,
            |_, b| {
                log.borrow_mut().push(format!("submit:{b}"));
                0
            },
        );
        assert_eq!(&*log.borrow(), &["alt:true", "submit:107"]);

        // A -1 in either selected column returns the second value and makes
        // no measurement or submit call.
        let mut bad = row;
        bad[7] = -1;
        let table = [bad];
        let r = sub_4881b0(
            &table,
            0,
            0,
            0,
            |_| panic!("rejected row measured"),
            |_| panic!("rejected row switched"),
            || panic!("rejected row offset"),
            |_, _| panic!("rejected row submitted"),
        );
        assert_eq!(r, -1);
    }

    #[test]
    fn sub_48bf10_copies_cup_or_normal_hud_buffers() {
        let entries = [
            HudEntry {
                kind: 5,
                name: "OTHER",
            },
            HudEntry {
                kind: 6,
                name: "CANCEL_HUD_OPTION",
            },
        ];
        let src_a = [0xA5u8; 96];
        let src_b = [0x5Au8; 96];
        let mut buffers = HudBuffers::default();
        let label = RefCell::new(String::new());
        let fallback = RefCell::new(0);
        let r = sub_48bf10(
            true,
            1,
            &entries,
            |name| name == "CANCEL_HUD_OPTION",
            &src_a,
            &src_b,
            &mut buffers,
            |s| label.borrow_mut().push_str(s),
            || *fallback.borrow_mut() += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(&*label.borrow(), "MINH");
        assert_eq!(*fallback.borrow(), 0);
        assert_eq!(buffers.cup_a, src_a);
        assert_eq!(buffers.cup_b, src_b);
        assert_eq!(buffers.other, [0; 96]);

        let mut buffers = HudBuffers::default();
        let fallback = RefCell::new(0);
        let _ = sub_48bf10(
            false,
            0,
            &entries,
            |_| panic!("kind 5 must not reach the string compare"),
            &src_a,
            &src_b,
            &mut buffers,
            |_| {},
            || *fallback.borrow_mut() += 1,
        );
        assert_eq!(*fallback.borrow(), 1);
        assert_eq!(buffers.other, [0; 96]);

        let mut buffers = HudBuffers::default();
        let _ = sub_48bf10(
            false,
            1,
            &entries,
            |name| name == "CANCEL_HUD_OPTION",
            &src_a,
            &src_b,
            &mut buffers,
            |_| {},
            || panic!("matching entry must copy"),
        );
        assert_eq!(buffers.other, src_a);
        assert_eq!(buffers.cup_a, [0; 96]);
    }

    #[test]
    fn sub_491100_walks_until_zero_key_and_sets_the_eligibility_bit() {
        let mut entries = [[0i32; 70]; 5];
        entries[2][0] = 11;
        entries[2][2] = 0x100;
        entries[3][0] = 12;
        entries[3][2] = 0x200;
        // entry 4 is the terminator (key 0).
        let log = RefCell::new(Vec::new());
        let r = sub_491100(
            &mut entries,
            2,
            |i| {
                log.borrow_mut().push(format!("a090:{i}"));
                Some(i as i32 + 100)
            },
            || {
                log.borrow_mut().push("a490".to_string());
                1
            },
            |v| {
                log.borrow_mut().push(format!("a47f:{v}"));
                v + 1
            },
            |v| {
                log.borrow_mut().push(format!("a504:{v}"));
                if v == 103 {
                    0
                } else {
                    3
                }
            },
            1,
        );
        assert_eq!(r, 140);
        assert_eq!(entries[2][2], 0x101);
        assert_eq!(entries[3][2], 0x200);
        assert_eq!(
            &*log.borrow(),
            &[
                "a090:2", "a490", "a090:2", "a47f:102", "a504:103", "a090:3", "a490", "a090:3",
                "a47f:103", "a504:104"
            ]
        );
    }

    #[test]
    fn sub_496120_and_sub_4961c0_drive_menu_flags_and_the_audio_branch() {
        let mut widgets = vec![UiWidget::new(0); 3];
        let calls = RefCell::new(Vec::new());
        let r = sub_496120(
            0,
            0x10,
            |f| calls.borrow_mut().push(format!("fade:{:08x}", f.to_bits())),
            |en| calls.borrow_mut().push(format!("enable:{en}")),
            || calls.borrow_mut().push("step".to_string()),
            |f| {
                calls
                    .borrow_mut()
                    .push(format!("helper:{:08x}", f.to_bits()))
            },
            &mut widgets,
            0,
            1,
            2,
        );
        assert_eq!(r, 0);
        assert_eq!(widgets[0].flags & 1, 1);
        assert_eq!(widgets[1].flags & 1, 0);
        assert_eq!(widgets[2].handler[18], 0x4960e0);
        assert_eq!(
            &*calls.borrow(),
            &["fade:3f19999a", "enable:true", "step", "helper:3f19999a"]
        );

        let mut widgets = vec![UiWidget::new(0); 3];
        let _ = sub_496120(0, 0, |_| {}, |_| {}, || {}, |_| {}, &mut widgets, 0, 1, 2);
        assert_eq!(widgets[0].flags, 1);
        assert_eq!(widgets[1].flags, 1);

        let log = RefCell::new(Vec::new());
        let r = sub_4961c0(
            true,
            || 0x44,
            || 1,
            || log.borrow_mut().push("primary".to_string()),
            |_| log.borrow_mut().push("fallback".to_string()),
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(r, 0);
        assert_eq!(&*log.borrow(), &["primary", "cleanup"]);

        let log = RefCell::new(Vec::new());
        let r = sub_4961c0(
            true,
            || 0x44,
            || 0,
            || log.borrow_mut().push("primary".to_string()),
            |v| log.borrow_mut().push(format!("fallback:{v}")),
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(r, 0);
        assert_eq!(&*log.borrow(), &["fallback:68", "cleanup"]);
    }

    #[test]
    fn sub_49c440_pairs_five_preview_ids_with_their_destinations() {
        let log = RefCell::new(Vec::new());
        let r = sub_49c440(
            || log.borrow_mut().push("init".to_string()),
            |id| {
                log.borrow_mut().push(format!("first:{id}"));
                id + 10
            },
            |slot, v| log.borrow_mut().push(format!("set_first:{slot}:{v}")),
            |id| {
                log.borrow_mut().push(format!("second:{id}"));
                id + 20
            },
            |slot, v| log.borrow_mut().push(format!("set_second:{slot}:{v}")),
        );
        assert_eq!(r, 24);
        assert_eq!(
            &*log.borrow(),
            &[
                "init",
                "first:1",
                "set_first:0:11",
                "second:1",
                "set_second:0:21",
                "first:0",
                "set_first:1:10",
                "second:0",
                "set_second:1:20",
                "first:2",
                "set_first:2:12",
                "second:2",
                "set_second:2:22",
                "first:3",
                "set_first:3:13",
                "second:3",
                "set_second:3:23",
                "first:4",
                "set_first:4:14",
                "second:4",
                "set_second:4:24",
            ]
        );
    }

    #[test]
    fn sub_4a30a0_reads_four_signed_16_bit_counts_from_compare_qfs() {
        let mut state = CompareCounts::default();
        let calls = RefCell::new(Vec::new());
        let readings = [100, 0x10000 + 7, -3, 0x20000 + 40];
        let mut feed = readings.into_iter();
        let r = sub_4a30a0(
            "R:\\",
            |p| {
                calls.borrow_mut().push(format!("open:{p}"));
                0x77
            },
            |h| calls.borrow_mut().push(format!("select:{h}")),
            |h| {
                calls.borrow_mut().push(format!("read:{h}"));
                feed.next().expect("four reads")
            },
            &mut state,
        );
        assert_eq!(r, 40);
        assert_eq!(
            state,
            CompareCounts {
                f858: 100,
                f85c: 7,
                f860: -3,
                f864: 40
            }
        );
        assert_eq!(
            &*calls.borrow(),
            &[
                "open:R:\\compare.qfs",
                "select:119",
                "read:119",
                "select:119",
                "read:119",
                "select:119",
                "read:119",
                "select:119",
                "read:119",
            ]
        );
    }

    #[test]
    fn sub_4a26e0_and_sub_4a6a50_choose_the_compare_screen_and_qfs_suffix() {
        let mut state = CompareState {
            screen_state: 7,
            best: 3,
            ..Default::default()
        };
        let readings = RefCell::new(vec![-2, 11, 12, 13, 14].into_iter());
        let calls = RefCell::new(Vec::new());
        let r = sub_4a26e0(
            "R:\\",
            &mut state,
            50,
            || calls.borrow_mut().push("setup".to_string()),
            |p| {
                calls.borrow_mut().push(format!("open:{p}"));
                9
            },
            |h| calls.borrow_mut().push(format!("select:{h}")),
            |_h| readings.borrow_mut().next().unwrap(),
            |_h| readings.borrow_mut().next().unwrap(),
        );
        assert_eq!(r, 0);
        assert_eq!(state.best, 50);
        assert_eq!(state.chosen, 2);
        assert_eq!((state.unused_a, state.unused_b), (0, 0));
        assert_eq!(state.qfs_handle, 9);
        assert_eq!(
            (state.f85c, state.f868, state.f86c, state.f870, state.f874),
            (-2, 11, 12, 13, 14)
        );
        assert_eq!(
            &*calls.borrow(),
            &["setup", "open:R:\\compare.qfs", "select:9"]
        );

        // State 9 skips the best selection but still opens and reads.
        let mut state = CompareState {
            screen_state: 9,
            best: 3,
            chosen: 77,
            ..Default::default()
        };
        let readings = RefCell::new(vec![5, 6, 7, 8, 9].into_iter());
        let _ = sub_4a26e0(
            "R:\\",
            &mut state,
            50,
            || {},
            |_| 1,
            |_| {},
            |_| readings.borrow_mut().next().unwrap(),
            |_| readings.borrow_mut().next().unwrap(),
        );
        assert_eq!((state.best, state.chosen), (3, 77));

        let mut q = QfsInitState::default();
        let words = RefCell::new(vec![0x1234, 0x2345].into_iter());
        let r = sub_4a6a50(
            "R:\\",
            0,
            &["hot", "mus", "tal", "sk", "car"],
            &mut q,
            || words.borrow_mut().next().unwrap() as i16,
            |p| {
                assert_eq!(p, "R:\\hot.qfs");
                0x88
            },
            || {},
        );
        assert_eq!(r, 0);
        assert_eq!((q.counter_a, q.counter_b, q.counter_c), (0, 0, 0));
        assert_eq!(q.selected_mode, 0);
        assert_eq!(q.enabled, 1);
        assert_eq!(
            (q.word_45a, q.word_458, q.qfs_handle),
            (0x1234, 0x2345, 0x88)
        );

        let mut q = QfsInitState::default();
        let words = RefCell::new(vec![1, 2].into_iter());
        let _ = sub_4a6a50(
            "R:\\",
            3,
            &["hot", "mus", "tal", "sk", "car"],
            &mut q,
            || words.borrow_mut().next().unwrap() as i16,
            |p| {
                assert_eq!(p, "R:\\sk.qfs");
                0x99
            },
            || {},
        );
        assert_eq!(q.selected_mode, 3);
        assert_eq!(q.qfs_handle, 0x99);
    }

    fn assert_close(a: f32, b: f32) {
        assert!(
            (a - b).abs() <= 1e-5 * a.abs().max(b.abs()).max(1.0),
            "{a} != {b}"
        );
    }

    #[test]
    fn sub_4bfcc0_and_sub_4bfd60_call_the_config_probe_with_three_or_one() {
        let calls = RefCell::new(Vec::new());
        sub_4bfcc0(
            2,
            0x1234_5678,
            || true,
            |a, b, c, s| {
                calls.borrow_mut().push((a, b, c, *s));
            },
        );
        assert_eq!(&*calls.borrow(), &[(0x1234, 3, 0x00ff_ffff, [0, 3])]);

        let calls = RefCell::new(Vec::new());
        sub_4bfcc0(
            1,
            0x0012_0000,
            || false,
            |a, b, c, s| {
                calls.borrow_mut().push((a, b, c, *s));
            },
        );
        assert_eq!(&*calls.borrow(), &[(0x12, 1, 0x00ff_ffff, [0, 1])]);

        sub_4bfcc0(
            -1,
            0,
            || panic!("disabled"),
            |_, _, _, _| panic!("disabled"),
        );

        let prepared = RefCell::new(Vec::new());
        let fallback = RefCell::new(Vec::new());
        let r = sub_4bfd60(
            7,
            1,
            0x0012_3456,
            |v| prepared.borrow_mut().push(v),
            || 0,
            |v| {
                fallback.borrow_mut().push(v);
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(&*prepared.borrow(), &[7]);
        assert_eq!(&*fallback.borrow(), &[0x12]);

        let r = sub_4bfd60(
            7,
            -1,
            0,
            |_| panic!("disabled"),
            || 5,
            |_| panic!("disabled"),
        );
        assert_eq!(r, 7);
        let r = sub_4bfd60(7, 1, 0, |_| {}, || 5, |_| panic!("nonzero"));
        assert_eq!(r, 5);
    }

    #[test]
    fn sub_4aa150_clamps_the_step_and_updates_the_graph_bars() {
        let mut state = GraphBarsState {
            last_tick: 100,
            ..Default::default()
        };
        state.levels[3] = 200;
        state.display[3] = 200;
        let refreshed = RefCell::new(0);
        let r = sub_4aa150(
            &mut state,
            130,
            false,
            true,
            false,
            || {
                *refreshed.borrow_mut() += 1;
                7
            },
            || panic!("changed"),
            || panic!("not mode b"),
        );
        assert_eq!(r, 1);
        assert_eq!(state.last_tick, 130);
        assert_eq!(state.display[3], 160); // step 5*30 = 150 clamps to 40
        assert_eq!(state.other[3], 7);
        assert_eq!(*refreshed.borrow(), 1);
        assert_eq!(state.display[0], 0);

        let mut state = GraphBarsState {
            last_tick: 100,
            ..Default::default()
        };
        state.levels[2] = 100;
        state.display[2] = 200;
        let _ = sub_4aa150(
            &mut state,
            100,
            false,
            true,
            false,
            || 1,
            || panic!("changed"),
            || panic!("not mode b"),
        );
        assert_eq!(state.display[2], 198); // step 0 clamps to lower bound 2

        let mut state = GraphBarsState {
            last_tick: 10,
            ..Default::default()
        };
        state.levels[0] = 200;
        state.display[0] = 150;
        state.other[0] = 5;
        let r = sub_4aa150(
            &mut state,
            11,
            false,
            false,
            true,
            || 9,
            || panic!("not mode a"),
            || panic!("changed"),
        );
        assert_eq!(r, 1);
        assert_eq!(state.display[0], 145);
        assert_eq!(state.other[0], 9);

        let mut state = GraphBarsState {
            last_tick: 100,
            ..Default::default()
        };
        let no_change = RefCell::new(0);
        let r = sub_4aa150(
            &mut state,
            101,
            false,
            true,
            false,
            || 0,
            || *no_change.borrow_mut() += 1,
            || panic!("not mode b"),
        );
        assert_eq!(r, 0);
        assert_eq!(*no_change.borrow(), 1);
        assert_eq!(
            sub_4aa150(&mut state, 102, true, true, true, || 0, || {}, || {}),
            0
        );
    }

    #[test]
    fn sub_4d47f0_walks_the_slider_steps_and_colors() {
        let draws = RefCell::new(Vec::new());
        let r = sub_4d47f0(
            3,
            1,
            2,
            0.0,
            1.0,
            0x10,
            || 0.0,
            |c, y| {
                draws.borrow_mut().push((c, y));
                0x1234
            },
        );
        assert_eq!(r, 0x1234);
        let draws = draws.into_inner();
        assert_eq!(draws.len(), 5);
        assert_eq!(
            draws.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
            vec![0xff808080, 0xff808080, 0xff808080, 0xffc0c0c0, 0xff808080]
        );
        for (i, (_, y)) in draws.iter().enumerate() {
            assert_close(*y, 1.0 - 0.2 * i as f32);
        }

        // a2 == -1 selects the special a3-1 == v17 color path, with the
        // 0x10 flag switching between 0x9FFA0000 and 0x9FFAFA00.
        for (flag, special) in [(0x10u32, 0x9ffa_0000u32), (0, 0x9ffa_fa00u32)] {
            let draws = RefCell::new(Vec::new());
            let _ = sub_4d47f0(
                1,
                -1,
                2,
                0.0,
                1.0,
                flag,
                || 0.0,
                |c, y| {
                    draws.borrow_mut().push((c, y));
                    0
                },
            );
            let draws = draws.into_inner();
            assert_eq!(draws.len(), 3);
            assert_eq!(draws[0].0, 0xffc0c0c0);
            assert_eq!(draws[1].0, special);
            assert_eq!(draws[2].0, 0xff808080);
        }
    }

    #[test]
    fn sub_4ff6b0_clamps_the_light_limit_bitwise_and_updates_factors() {
        for (limit, expected_factor) in [
            (2.0f32, 1.25f32),
            (1.0, 1.25),
            (0.8, 1.0),
            (0.75, 0.9375),
            (0.5, 0.9375),
            (-1.0, 0.9375),
        ] {
            let mut s = LightState::new(limit, 0.0, 0.0, 0.0);
            sub_4ff6b0(&mut s, false, false);
            for f in s.factors {
                assert_close(f, expected_factor);
            }
            assert_eq!(s.out, [1.0; 4]);
        }

        let mut s = LightState::new(1.0, 0.0, 0.0, 0.0);
        s.mode_224 = 2;
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.factors[0], 1.2);

        let mut s = LightState::new(1.0, 0.0, 0.0, 0.0);
        s.receiver_present[0] = true;
        s.receiver_class[0] = 2; // table[2] = 0.75
        s.fallback_class = 0;
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.factors[0], 0.890625);
        assert_close(s.factors[1], 1.25);

        let mut s = LightState::new(1.0, 0.0, 0.0, 0.0);
        s.receiver_present[0] = true;
        s.receiver_class[0] = 2;
        s.receiver_flag_420 = 1; // forces the fallback class
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.factors[0], 1.25);

        let mut s = LightState::new(1.0, 0.0, 0.0, 0.0);
        s.field_1244 = 1;
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.factors[0], 1.25); // (1+1)*0.5 = 1.0

        let mut s = LightState::new(1.0, 0.0, 0.0, 0.0);
        sub_4ff6b0(&mut s, true, false);
        assert_close(s.factors[0], 1.7625); // 1.25 * 1.41
        assert_close(s.out[0], 1.0); // intensity 0

        let mut s = LightState::new(1.0, 2.0, 0.0, 8.0);
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.out[0], 3.0); // the |night| <= 10 branch is (v8 + 1)
        assert_eq!(s.out[0], s.out[1]);
        assert_eq!(s.out[2], s.out[3]);
        assert_close(s.out[2], 3.0);
        assert_eq!(s.write_2416, None);

        let mut s = LightState::new(1.0, 2.0, 0.0, 20.0);
        s.field_1356 = 0.2;
        s.source_flag_596 = 1;
        sub_4ff6b0(&mut s, false, false);
        assert_close(s.out[0], 41.0);
        assert_close(s.out[2], 71.0);
        assert_eq!(s.write_2416, Some(0.25f32.to_bits()));

        let mut s = LightState::new(1.0, 2.0, 0.0, 8.0);
        sub_4ff6b0(&mut s, true, false);
        assert_close(s.out[0], 2.0 * 1.41 + 1.0);
    }

    #[test]
    fn sub_4f68b0_integrates_or_falls_back_and_applies_the_radius_event() {
        let mut fallback_seen = 0;
        let mut s = WheelDynState {
            mode_2048: 0,
            flags_1919: 0,
            tick_1912: 0,
            pos: [0.0; 3],
            vel: [0.0; 3],
            target: [0.0; 3],
            base: [0.0; 3],
            accel: [0.0; 3],
            field_460: 0,
            global_5bd060: 0,
        };
        sub_4f68b0(&mut s, 0, |_| fallback_seen += 1);
        assert_eq!(fallback_seen, 1);

        s.mode_2048 = 2;
        sub_4f68b0(&mut s, 0, |_| fallback_seen += 1);
        assert_eq!(fallback_seen, 1);
        assert_eq!(s.accel, [0.0; 3]);
        assert_eq!(s.vel, [0.0; 3]);
        assert_eq!(s.pos, [0.0; 3]);

        s.flags_1919 = 8;
        sub_4f68b0(&mut s, 0, |_| fallback_seen += 1);
        assert_eq!(fallback_seen, 2);
        s.flags_1919 = 0;

        s.base = [10.0, 0.0, 0.0];
        sub_4f68b0(&mut s, 0, |_| panic!("main path"));
        assert_close(s.accel[0], 3.3);
        assert_close(s.vel[0], 3.3);
        assert_eq!(s.field_460, 0); // sqrt(10^2) is not > 10
        assert_eq!(s.global_5bd060, 1_098_907_648); // 0x41800000 = 16.0f
        assert_close(s.pos[0], 3.3 * 0.015625);

        s.base = [20.0, 0.0, 0.0];
        s.pos = [0.0; 3];
        s.vel = [0.0; 3];
        s.field_460 = 0;
        let tick = s.tick_1912;
        let _ = tick;
        sub_4f68b0(&mut s, 0, |_| panic!("main path"));
        assert_eq!(s.field_460, 2);
        assert_close(s.accel[0], 6.6);

        // A huge target hits the 250.0 magnitude hold branch: old velocity is
        // kept (abs(old) <= abs(old + accel)) rather than replaced.
        s.base = [1000.0, 0.0, 0.0];
        s.pos = [0.0; 3];
        s.vel = [300.0, 0.0, 0.0];
        s.field_460 = 0;
        sub_4f68b0(&mut s, 0, |_| panic!("main path"));
        assert_eq!(s.vel[0], 245.0);
        assert_close(s.pos[0], 245.0 * 0.015625);

        let mut s = WheelDynState {
            mode_2048: 6,
            flags_1919: 0,
            tick_1912: 0,
            pos: [0.0; 3],
            vel: [0.0; 3],
            target: [0.0; 3],
            base: [0.0, 1.0, 0.0],
            accel: [0.0; 3],
            field_460: 0,
            global_5bd060: 0,
        };
        sub_4f68b0(&mut s, 0, |_| panic!("main path"));
        assert_close(s.vel[1], 1.0);
        assert_close(s.pos[1], 0.015625);
    }

    #[test]
    fn sub_4de520_builds_border_quads_and_caps_at_sixty_two_vertices() {
        let events = RefCell::new(Vec::new());
        let submitted = RefCell::new(Vec::new());
        let r = sub_4de520(
            [0.0, 0.0, 100.0, 50.0],
            640,
            480,
            0.0,
            0.0,
            |a, b| events.borrow_mut().push((a, b)),
            |n, verts, tag| {
                *submitted.borrow_mut() = verts.to_vec();
                assert_eq!(n, verts.len() as i32 / 2);
                assert_eq!(tag, 0x005b_c794);
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(&*events.borrow(), &[(1, 0)]);
        let verts = submitted.into_inner();
        assert_eq!(verts.len(), 36);
        assert!(verts[..16]
            .chunks_exact(2)
            .all(|p| { (p[0][0] - p[1][0]).abs() < 1e-6 && (p[0][1] - p[1][1]).abs() == 100.0 }));
        assert_eq!(
            verts[..16]
                .chunks_exact(2)
                .map(|p| p[0][0])
                .collect::<Vec<_>>(),
            vec![3.0, 9.0, 15.0, 21.0, 27.0, 33.0, 39.0, 45.0]
        );
        assert_eq!(verts[0][2], 0.000_015_259_022);
        assert_eq!(verts[0][3], 0.999_984_74);
        assert_eq!(verts[0][4], -1.705_565_7e38);
        assert_eq!(&verts[0][5..], &[0.0, 0.0, 0.0]);
        let vertical = &verts[16..];
        assert_eq!(vertical.len(), 20);
        assert!(vertical
            .chunks_exact(2)
            .all(|p| { (p[0][1] - p[1][1]).abs() < 1e-6 && (p[0][0] == 0.0 && p[1][0] == 50.0) }));
        assert_eq!(
            vertical
                .chunks_exact(2)
                .map(|p| p[0][1])
                .collect::<Vec<_>>(),
            (0..10).map(|k| 5.0 + 10.0 * k as f32).collect::<Vec<_>>()
        );

        // A tall panel stops at 62 vertices (31 scan lines) before the
        // vertical scan begins.
        let submitted = RefCell::new(Vec::new());
        let _ = sub_4de520(
            [0.0, 0.0, 100.0, 1000.0],
            640,
            1,
            0.0,
            0.0,
            |_, _| {},
            |n, verts, _| {
                submitted.borrow_mut().push((n, verts.len()));
                0
            },
        );
        assert_eq!(&*submitted.borrow(), &[(31, 62)]);
    }

    #[test]
    fn sub_4ec520_and_sub_4ec0b0_compact_the_playback_queue() {
        let mut q = PlaybackQueue {
            id: 0x12,
            threshold: 15,
            capacity: 4096,
            entries: vec![[20, 1, 2, 3], [10, 4, 5, 6], [30, 7, 8, 9]],
            vertices: vec![],
        };
        let log = RefCell::new(Vec::new());
        sub_4ec520(
            &mut q,
            |a, b| log.borrow_mut().push(format!("begin:{a}:{b}")),
            |entries| {
                log.borrow_mut().push(format!("sort:{}", entries.len()));
                entries.sort_by_key(|e| e[0]);
            },
        );
        assert_eq!(q.threshold, 4095);
        assert_eq!(q.entries, vec![[10, 4, 5, 6]]);
        assert_eq!(&*log.borrow(), &["begin:1:18", "sort:3"]);

        // Empty queue is untouched and makes no calls.
        let mut empty = PlaybackQueue::default();
        sub_4ec520(&mut empty, |_, _| panic!("empty"), |_| panic!("empty"));
        assert_eq!(empty.threshold, 0);

        let mut q = PlaybackQueue {
            id: 0x13,
            threshold: 15,
            capacity: 4096,
            entries: vec![[10, 1, 2, 3], [20, 4, 5, 6], [30, 7, 8, 9]],
            vertices: (0..40).map(|i| [i; 8]).collect(),
        };
        let quads = RefCell::new(Vec::new());
        let tail = RefCell::new(0);
        let handled = sub_4ec0b0(
            &mut q,
            |_, _| {},
            |v0, v1, v3, v2| {
                quads.borrow_mut().push((v0[0], v1[0], v3[0], v2[0]));
            },
            || {
                *tail.borrow_mut() += 1;
                0x55
            },
        );
        assert!(handled);
        assert_eq!(*tail.borrow(), 1);
        assert_eq!(&*quads.borrow(), &[(20, 4, 6, 5), (30, 7, 9, 8)]);
        assert_eq!(q.entries, vec![[10, 1, 2, 3]]);
        assert_eq!(q.threshold, 4095);

        let mut q = PlaybackQueue {
            id: 0,
            threshold: 15,
            capacity: 4095,
            entries: vec![],
            vertices: vec![],
        };
        let handled = sub_4ec0b0(
            &mut q,
            |_, _| {},
            |_, _, _, _| {},
            || panic!("threshold == capacity"),
        );
        assert!(!handled);
    }

    #[test]
    fn sub_4faaf0_and_sub_4fac70_query_the_network_developer_key() {
        for value in ["ON", "1", "on", "yes", "YES"] {
            let closed = RefCell::new(0);
            let r = sub_4faaf0(
                |key| {
                    assert_eq!(key, NETWORK_DEVELOP_KEY);
                    Some(0x10)
                },
                |h, name| {
                    assert_eq!((h, name), (0x10, "DEVELOP_MODE"));
                    Some(value.to_string())
                },
                |h| {
                    assert_eq!(h, 0x10);
                    *closed.borrow_mut() += 1;
                },
            );
            assert_eq!(r, 1);
            assert_eq!(*closed.borrow(), 1);
        }
        for value in [None, Some("off".to_string()), Some("TRUE".to_string())] {
            let closed = RefCell::new(0);
            let r = sub_4faaf0(
                |_| Some(3),
                |_, _| value.clone(),
                |_| *closed.borrow_mut() += 1,
            );
            assert_eq!(r, 0);
            assert_eq!(*closed.borrow(), 1);
        }
        assert_eq!(sub_4faaf0(|_| None, |_, _| panic!("not opened"), |_| {}), 0);

        let log = RefCell::new(Vec::new());
        let r = sub_4fac70(
            1,
            &["ALPHA", "BETA"],
            |key| {
                assert_eq!(key, NETWORK_DEVELOP_KEY);
                Some(0x20)
            },
            || false,
            |h, name| {
                log.borrow_mut().push(format!("query:{h}:{name}"));
                if name == "BETA" {
                    7
                } else {
                    0
                }
            },
            |h| log.borrow_mut().push(format!("close:{h}")),
        );
        assert_eq!(r, 7);
        assert_eq!(&*log.borrow(), &["query:32:BETA", "close:32"]);

        let log = RefCell::new(Vec::new());
        let r = sub_4fac70(
            0,
            &["ALPHA", "BETA"],
            |_| Some(0x20),
            || true,
            |_, name| {
                log.borrow_mut().push(format!("query:{name}"));
                if name == "ALPHA_DEVELOP" {
                    1
                } else {
                    0
                }
            },
            |h| log.borrow_mut().push(format!("close:{h}")),
        );
        assert_eq!(r, 1);
        assert_eq!(&*log.borrow(), &["query:ALPHA_DEVELOP", "close:32"]);

        let log = RefCell::new(Vec::new());
        let r = sub_4fac70(
            0,
            &["ALPHA", "BETA"],
            |_| Some(0x20),
            || true,
            |_, name| {
                log.borrow_mut().push(format!("query:{name}"));
                0
            },
            |h| log.borrow_mut().push(format!("close:{h}")),
        );
        assert_eq!(r, 0);
        assert_eq!(
            &*log.borrow(),
            &["query:ALPHA_DEVELOP", "query:ALPHA", "close:32"]
        );
    }

    #[test]
    fn sub_4c2870_uses_the_three_selector_tables_and_scans_in_order() {
        assert_eq!(
            sub_4c2870(1, -1, false, |_| None, |_| None, |_| {}),
            MenuSelector::Ptr7c
        );
        assert_eq!(
            sub_4c2870(1, 0, false, |_| None, |_| None, |_| {}),
            MenuSelector::Ptr90
        );
        assert_eq!(
            sub_4c2870(0, 0, true, |_| panic!("fast path"), |_| None, |_| {}),
            MenuSelector::Ptr7c
        );

        let released = RefCell::new(Vec::new());
        let r = sub_4c2870(
            0,
            0,
            false,
            |i| {
                if i == 0 {
                    Some((10, -1))
                } else {
                    Some((11, 2))
                }
            },
            |_| panic!("scan A returns first"),
            |v| released.borrow_mut().push(v),
        );
        assert_eq!(r, MenuSelector::Ptr7c);
        assert_eq!(&*released.borrow(), &[11]);

        let released = RefCell::new(Vec::new());
        let r = sub_4c2870(
            0,
            0,
            false,
            |i| if i < 2 { Some((10 + i, -1)) } else { None },
            |i| {
                if i == 0 {
                    Some((20, 5))
                } else {
                    Some((21, -1))
                }
            },
            |v| released.borrow_mut().push(v),
        );
        assert_eq!(r, MenuSelector::Ptr7c);
        assert_eq!(&*released.borrow(), &[21]);

        assert_eq!(
            sub_4c2870(0, 0, false, |_| None, |_| None, |_| {}),
            MenuSelector::Ptr68
        );
    }

    #[test]
    fn sub_4cf3c0_runs_the_profile_dispatch_only_when_the_entry_condition_holds() {
        let log = RefCell::new(Vec::new());
        let r = sub_4cf3c0(
            0,
            5,
            Some(3),
            None,
            true,
            1,
            || true,
            |kind| {
                assert_eq!(kind, 5);
                0x20
            },
            || log.borrow_mut().push("alt".to_string()),
            || log.borrow_mut().push("normal".to_string()),
            || log.borrow_mut().push("after".to_string()),
            || log.borrow_mut().push("dispatch".to_string()),
        );
        assert!(r);
        assert_eq!(&*log.borrow(), &["alt", "after", "dispatch"]);

        let log = RefCell::new(Vec::new());
        let r = sub_4cf3c0(
            0,
            1,
            Some(16),
            None,
            true,
            0,
            || panic!("condition false"),
            |_| 0x20,
            || log.borrow_mut().push("alt"),
            || log.borrow_mut().push("normal"),
            || log.borrow_mut().push("after"),
            || log.borrow_mut().push("dispatch"),
        );
        assert!(!r);
        assert!(log.borrow().is_empty());

        let r = sub_4cf3c0(
            0,
            2,
            None,
            Some(16),
            false,
            2,
            || false,
            |_| 0,
            || panic!("probe failed"),
            || panic!("probe failed"),
            || panic!("probe failed"),
            || panic!("probe failed"),
        );
        assert!(!r);
        assert!(!sub_4cf3c0(
            1,
            2,
            Some(3),
            None,
            true,
            2,
            || panic!("disabled"),
            |_| 0,
            || {},
            || {},
            || {},
            || {},
        ));

        let log = RefCell::new(Vec::new());
        let r = sub_4cf3c0(
            0,
            2,
            None,
            Some(3),
            true,
            2,
            || true,
            |_| 0,
            || panic!("no bit 0x20"),
            || log.borrow_mut().push("normal"),
            || log.borrow_mut().push("after"),
            || log.borrow_mut().push("dispatch"),
        );
        assert!(r);
        assert_eq!(&*log.borrow(), &["normal", "after", "dispatch"]);
    }

    #[test]
    fn sub_4e6720_computes_row_colors_and_accumulated_column_offsets() {
        let layout = sub_4e6720(10, 20, 5, 3, &[2, 4, 6, 8]);
        let a = -16641238;
        let b = -16773338;
        assert_eq!(layout.row_colors, vec![a, b, b, a, a, b, b, a, a, b]);
        assert_eq!(layout.row_x0, 24);
        assert_eq!(layout.text_x, vec![4, 8]);
        assert_eq!(layout.total_text_x, 21);
        assert_eq!(layout.result, 3);

        let layout = sub_4e6720(0, 5, 7, 1, &[9, 9]);
        assert!(layout.row_colors.is_empty());
        assert!(layout.text_x.is_empty());
        assert_eq!(layout.total_text_x, 7 + 4 + 9);
        assert_eq!(layout.result, 1);
    }

    #[test]
    fn sub_48acd0_and_sub_4b2e10_classify_navigation_keys() {
        let log = RefCell::new(Vec::new());
        let model = |key: u16, hit: bool, scroll: bool, row: i32, wheel: i32| {
            log.borrow_mut().clear();
            let r = sub_48acd0(
                5,
                key,
                100,
                200,
                101,
                202,
                hit,
                scroll,
                true,
                row,
                wheel,
                |flag| log.borrow_mut().push(format!("select:{flag}")),
                |flag| log.borrow_mut().push(format!("activate:{flag}")),
                || log.borrow_mut().push("reset".to_string()),
            );
            (r, log.borrow().clone())
        };
        assert_eq!(model(0x0c, false, true, 0, 0), (0, vec![]));
        assert_eq!(
            model(0x4800, false, true, 0, 0),
            (2, vec!["select:0".into()])
        );
        assert_eq!(
            model(20480, false, true, 0, 0),
            (2, vec!["activate:0".into()])
        );
        assert_eq!(model(0x0d, true, true, 0, 0), (2, vec![]));
        assert_eq!(model(0x0d, false, false, 0, 0), (2, vec!["reset".into()]));
        assert_eq!(model(0x0d, false, false, 5, 3), (2, vec!["reset".into()]));
        assert_eq!(
            model(0x0d, false, false, 0, 1),
            (2, vec!["reset".into(), "select:1".into()])
        );
        assert_eq!(
            model(0x0d, false, false, 0, 3),
            (2, vec!["reset".into(), "activate:1".into()])
        );

        let calls = RefCell::new(Vec::new());
        let model = |key: u16, count: i32, max: i32, hit: bool, selected: i32| {
            calls.borrow_mut().clear();
            let r = sub_4b2e10(
                count,
                max,
                key,
                hit,
                selected,
                |v| calls.borrow_mut().push(format!("scroll:{v}")),
                |v| calls.borrow_mut().push(format!("wheel:{v}")),
                |v| calls.borrow_mut().push(format!("kick:{v}")),
            );
            (r, calls.borrow().clone())
        };
        assert_eq!(model(1, 2, 9, true, 1), (0, vec![]));
        assert_eq!(model(0x4800, 2, 9, true, 1), (2, vec!["scroll:0".into()]));
        assert_eq!(model(20480, 2, 9, true, 1), (2, vec!["wheel:0".into()]));
        assert_eq!(model(0x0d, 1, 9, true, 1), (2, vec!["kick:0".into()]));
        assert_eq!(model(0x0d, 2, 9, false, 1), (2, vec!["kick:0".into()]));
        assert_eq!(model(0x0d, 9, 9, true, 1), (2, vec![]));
        assert_eq!(model(0x0d, 2, 9, true, 1), (2, vec!["scroll:1".into()]));
        assert_eq!(model(0x0d, 2, 9, true, 3), (2, vec!["wheel:1".into()]));
        assert_eq!(model(0x0d, 2, 9, true, 0), (2, vec![]));
    }

    #[test]
    fn sub_489dc0_and_sub_489f40_walk_the_two_row_lists() {
        let nodes = vec![
            RowNode {
                next: Some(1),
                text: None,
                width4: 10,
                ..Default::default()
            },
            RowNode {
                next: Some(2),
                text: Some("A".to_string()),
                width4: 30,
                extra6: 1,
                ..Default::default()
            },
            RowNode {
                next: None,
                text: None,
                width4: 10,
                ..Default::default()
            },
        ];
        let backdrops = RefCell::new(Vec::new());
        let draws = RefCell::new(Vec::new());
        let r = sub_489dc0(
            0,
            1,
            &nodes,
            Some(0),
            10,
            100,
            0x11,
            3,
            |a, b| backdrops.borrow_mut().push((a, b)),
            |font| {
                assert_eq!(font, 3);
                20
            },
            |mode, color, x, y| {
                draws.borrow_mut().push((mode, color, x, y));
            },
        );
        assert_eq!(r, Some(2));
        assert_eq!(&*backdrops.borrow(), &[(-65536, -65536)]);
        assert_eq!(&*draws.borrow(), &[(2, 0xff000011u32 as i32, 16, 117)]);

        let a_nodes = vec![
            RowNode {
                next: Some(1),
                text: Some("a".into()),
                ..Default::default()
            },
            RowNode {
                next: Some(2),
                text: Some("b".into()),
                flag2: 2,
                ..Default::default()
            },
            RowNode {
                next: None,
                text: Some("c".into()),
                ..Default::default()
            },
        ];
        let b_nodes = vec![
            RowNode {
                next: Some(1),
                width4: 5,
                flag3: 0,
                ..Default::default()
            },
            RowNode {
                next: Some(2),
                width4: 7,
                flag3: 4,
                ..Default::default()
            },
            RowNode {
                next: None,
                width4: 9,
                flag3: 1,
                ..Default::default()
            },
        ];
        let prepares = RefCell::new(Vec::new());
        let draws = RefCell::new(Vec::new());
        let r = sub_489f40(
            &a_nodes,
            Some(0),
            &b_nodes,
            Some(0),
            0,
            0,
            0x11,
            0x22,
            0,
            |v| prepares.borrow_mut().push(v),
            |m, c| draws.borrow_mut().push((m, c)),
        );
        assert_eq!(r, Some(2));
        assert_eq!(&*prepares.borrow(), &[0, 6, 14]);
        assert_eq!(
            &*draws.borrow(),
            &[
                (1, 0xff00_0022u32 as i32),
                (2, -1),
                (0, 0xff00_0011u32 as i32)
            ]
        );
    }

    #[test]
    fn sub_4df910_and_sub_4fc9d8_load_four_slots_and_pick_the_language() {
        let installs = RefCell::new(Vec::new());
        let r = sub_4df910(
            "DATA\\",
            "replay.bin",
            |p| {
                assert_eq!(p, "DATA\\replay.bin");
                0x40
            },
            |handle, i, name, table, ebx, arg| {
                installs
                    .borrow_mut()
                    .push((handle, i, name.to_string(), table, ebx, arg));
                i
            },
            |h| {
                assert_eq!(h, 0x40);
                0x66
            },
        );
        assert_eq!(r, 0x66);
        let installs = installs.into_inner();
        assert_eq!(installs.len(), 4);
        for (i, got) in installs.iter().enumerate() {
            assert_eq!(got.0, 0x40);
            assert_eq!(got.1, i as i32);
            assert_eq!(got.2, format!("{i:04}"));
            assert_eq!(got.3, 0x81acc0 + 12 * i as i32);
            assert_eq!((got.4, got.5), (0x100, 3));
        }

        let names = [
            "English",
            "Deutsch",
            "Francais",
            "Italiano",
            "Espanol",
            "Portugues",
        ];
        let mut state = 99;
        assert_eq!(sub_4fc9d8("Francais", &names, &mut state), 0);
        assert_eq!(state, 2);
        assert_eq!(sub_4fc9d8("Deutsch", &names, &mut state), 0);
        assert_eq!(state, 1);
        assert_eq!(sub_4fc9d8("Italiano", &names, &mut state), 0);
        assert_eq!(state, 3);
        let r = sub_4fc9d8("ZZZ", &names, &mut state);
        assert_ne!(r, 0);
        assert_eq!(state, 0);
    }

    #[test]
    fn sub_4ca6d0_fills_the_sixteen_byte_packet_and_returns_the_finish_pair() {
        let sizes = RefCell::new(Vec::new());
        let (packet, pair) = sub_4ca6d0(
            0x1122_3344,
            |n| {
                sizes.borrow_mut().push(n);
                Some([0xAA; 16])
            },
            || (0x5566_7788, 0x99AA_BBCC),
        );
        assert_eq!(&*sizes.borrow(), &[16]);
        assert_eq!(&packet[0..4], &[0, 0, 0, 0]);
        assert_eq!(&packet[4..6], &5u16.to_le_bytes());
        assert_eq!(&packet[6..8], &[0xAA, 0xAA]);
        assert_eq!(&packet[8..12], &4u32.to_le_bytes());
        assert_eq!(&packet[12..16], &0x1122_3344u32.to_le_bytes());
        assert_eq!(pair, [0x5566_7788, 0x99AA_BBCC]);

        let (packet, pair) = sub_4ca6d0(0, |_| None, || (1, 2));
        assert_eq!(packet, [0; 16]);
        assert_eq!(pair, [1, 2]);
    }

    #[test]
    fn sub_4f2890_selects_directplay_names_and_respects_the_seven_entry_limit() {
        let mut entries = vec![NetEntry::default(); 7];
        let mut count = 0;
        let address = [7u8; 16];
        let copied = RefCell::new(Vec::new());
        let mut copy = |dst: &mut String, name: &str| {
            copied.borrow_mut().push(name.to_string());
            dst.push_str(name);
        };
        assert_eq!(
            sub_4f2890(
                &mut entries,
                &mut count,
                [false, true, true],
                address,
                &mut copy
            ),
            1
        );
        assert_eq!(count, 1);
        assert_eq!(entries[0].name, "");
        assert_eq!(entries[0].field_3e18, 1);
        assert_eq!(entries[0].address, address);
        assert_eq!(entries[0].field_3e1c, 1);
        assert_eq!(entries[0].field_3e16, 0);

        assert_eq!(
            sub_4f2890(
                &mut entries,
                &mut count,
                [true, true, false],
                address,
                &mut copy
            ),
            1
        );
        assert_eq!(entries[1].name, "DirectPlay IPX");
        assert_eq!(
            sub_4f2890(
                &mut entries,
                &mut count,
                [true, false, true],
                address,
                &mut copy
            ),
            1
        );
        assert_eq!(entries[2].name, "DirectPlay TCP");
        assert_eq!(
            sub_4f2890(
                &mut entries,
                &mut count,
                [true, false, false],
                address,
                &mut copy
            ),
            1
        );
        assert_eq!(entries[3].name, "");
        assert_eq!(&*copied.borrow(), &["DirectPlay IPX", "DirectPlay TCP"]);
        while count < 7 {
            assert_eq!(
                sub_4f2890(&mut entries, &mut count, [false; 3], address, &mut copy),
                1
            );
        }
        assert_eq!(
            sub_4f2890(&mut entries, &mut count, [false; 3], address, &mut copy),
            0
        );
        assert_eq!(count, 7);
    }

    #[test]
    fn sub_4a3fc0_assigns_ranks_to_the_qualifying_racers() {
        let mut slots: Vec<StandingsSlot> = (0..9)
            .map(|row| StandingsSlot {
                row,
                flags_504: 0,
                word_34: 0,
                word_2: -1,
                mode_684: 0,
            })
            .collect();
        slots[3].flags_504 = 8; // excluded unless word_34 is non-zero
        slots[4].flags_504 = 8;
        slots[4].word_34 = 1; // included
        let log = RefCell::new(Vec::new());
        let r = sub_4a3fc0(
            &mut slots,
            9,
            |a, b| log.borrow_mut().push(format!("begin:{a}:{b}")),
            |mode, index| {
                assert_eq!(mode, 0);
                Some(index as usize)
            },
            |n| log.borrow_mut().push(format!("clear:{n}")),
            || log.borrow_mut().push("increment".into()),
        );
        assert_eq!(r, 8);
        assert_eq!(slots[0].word_34, 0);
        assert_eq!(slots[0].mode_684, 2);
        let ranks: Vec<i32> = slots.iter().map(|s| s.word_2).collect();
        assert_eq!(ranks, vec![0, 1, 2, -1, 3, 4, 5, 6, 7]);
        assert_eq!(
            &*log.borrow(),
            &["begin:2:1", "clear:32", "begin:0:1", "increment"]
        );

        // A single racer does not get the first-place reset.
        let mut slots = vec![StandingsSlot {
            row: 0,
            flags_504: 0,
            word_34: 9,
            word_2: -1,
            mode_684: 0,
        }];
        let _ = sub_4a3fc0(
            &mut slots,
            1,
            |_, _| {},
            |_, i| if i == 0 { Some(0) } else { None },
            |_| {},
            || {},
        );
        assert_eq!((slots[0].word_34, slots[0].mode_684), (9, 0));
        assert_eq!(slots[0].word_2, 0);
    }
}
