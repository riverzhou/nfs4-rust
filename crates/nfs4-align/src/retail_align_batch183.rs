//! Alignment batch 183: retail 4.50 code in `0x00480000..0x00500000`.
//!
//! Every function restates one `re/decompiled/all/*.c` body as safe Rust.
//! Numeric constants were checked against `build/rdc/pairfinal.full.bin`
//! (module base `0x400000`); the exact bits and literals are pinned by the
//! tests below.  Functions whose only purpose is to forward calls keep the
//! call order/argument order of the original by taking closures.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x004ECCF0: scale both float slot arrays by flt_59A25C
// ---------------------------------------------------------------------------

/// `flt_59A25C` is `0xBF800000` (-1.0f) in the pairfinal dump.
/// The first loop has `*(a1+284)` entries at `a1+288` (12-byte stride) and
/// calls `sub_4ECDA0(-1.0, 1.0, 1.0)` per entry; the second loop has
/// `*(a1+88)` entries at `a1+92` (same stride).  Returns the last index of
/// the second loop, i.e. its entry count.
pub const SUB_4ECCF0_SCALE: f32 = -1.0;

pub fn sub_4eccf0_scale_slots(
    first: &mut [[f32; 3]],
    second: &mut [[f32; 3]],
    mut on_first_slot: impl FnMut(f32, f32, f32),
) -> usize {
    for slot in first.iter_mut() {
        on_first_slot(-1.0, 1.0, 1.0);
        for value in slot.iter_mut() {
            *value *= SUB_4ECCF0_SCALE;
        }
    }
    for slot in second.iter_mut() {
        for value in slot.iter_mut() {
            *value *= SUB_4ECCF0_SCALE;
        }
    }
    second.len()
}

// ---------------------------------------------------------------------------
// 0x004F0860: turn float intensities into packed ARGB vertex colours
// ---------------------------------------------------------------------------

/// Pairfinal constants: `flt_59A360` = `0x47800000` (65536.0),
/// `dword_5BCFF0/4/8` = 202/199/136, `dword_5BCFE4/E8/EC` = 255,
/// `dword_823CA0/A4/A8` = 40/42/91, `dword_5BD00C` = `0xFF000000` and
/// `dword_5BD004` = `0xFF353877` (the non-positive fallback colour).
pub const SUB_4F0860_INTENSITY_GAIN: f32 = 65536.0;
pub const SUB_4F0860_R_GAIN: u32 = 202;
pub const SUB_4F0860_G_GAIN: u32 = 199;
pub const SUB_4F0860_B_GAIN: u32 = 136;
pub const SUB_4F0860_R_BIAS: u32 = 40;
pub const SUB_4F0860_G_BIAS: u32 = 42;
pub const SUB_4F0860_B_BIAS: u32 = 91;
pub const SUB_4F0860_FALLBACK: u32 = 0xFF35_3877;
pub const SUB_4F0860_ALPHA: u32 = 0xFF00_0000;

pub fn sub_4f0860_colorize_intensities(intensities: &[f32]) -> Vec<u32> {
    intensities
        .iter()
        .map(|&intensity| {
            if intensity <= 0.0 {
                return SUB_4F0860_FALLBACK;
            }
            let scaled = (intensity * SUB_4F0860_INTENSITY_GAIN) as i32 as u32;
            let r = (((scaled.wrapping_mul(SUB_4F0860_R_GAIN)) >> 16) + SUB_4F0860_R_BIAS).min(255);
            let g = (((scaled.wrapping_mul(SUB_4F0860_G_GAIN)) >> 16) + SUB_4F0860_G_BIAS).min(255);
            let b = (((scaled.wrapping_mul(SUB_4F0860_B_GAIN)) >> 16) + SUB_4F0860_B_BIAS).min(255);
            SUB_4F0860_ALPHA | (r << 16) | (g << 8) | b
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 0x004D0D20: build the six-vertex glow strips
// ---------------------------------------------------------------------------

/// Pairfinal constants: `flt_7CB088` = `0x40900000` (4.5),
/// `flt_7CB08C` = 4.5, `flt_5997B3` = `0x42400000` (48.0),
/// `flt_5997B7` = `0x3F000000` (0.5).
pub const SUB_4D0D20_X_SCALE: f32 = 4.5;
pub const SUB_4D0D20_Y_SCALE: f32 = 4.5;
pub const SUB_4D0D20_SEGMENT: f32 = 48.0;
pub const SUB_4D0D20_HALF: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailGlowBatch {
    pub ids: [i32; 6],
    pub xs: [f32; 6],
    pub ys: [f32; 6],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailGlowBatchPair {
    pub first: RetailGlowBatch,
    pub second: RetailGlowBatch,
}

fn glow_batch_for(a1: i32, v7: f32, v8: f32, v5: f32, v6: f32) -> RetailGlowBatch {
    RetailGlowBatch {
        ids: [a1; 6],
        xs: [v7, v7 + v5, v7, v7 + v5, v7 + v5 + v5, v7 + v5 + v5],
        ys: [v8, v8, v8 + v6, v8 + v6, v8, v8 + v6],
    }
}

/// Draws two strips of six vertices, both placed at `(a2, a3) * 4.5` and
/// spanning `4.5 * 48 * 0.5` in x and `4.5 * 48` in y.  When bit 0 of
/// `flags` is set, the state frame is toggled with `(0x2BF, 1)` between the
/// two draw calls and `(0x2BF, 0)` after the second one.
pub fn sub_4d0d20_build_glow_batches(
    a1: i32,
    a2: f32,
    a3: f32,
    flags: i32,
    mut draw: impl FnMut(&RetailGlowBatch),
    mut toggle: impl FnMut(i32, i32),
) -> RetailGlowBatchPair {
    let v7 = a2 * SUB_4D0D20_X_SCALE;
    let v8 = a3 * SUB_4D0D20_Y_SCALE;
    let v5 = SUB_4D0D20_X_SCALE * SUB_4D0D20_SEGMENT * SUB_4D0D20_HALF;
    let v6 = SUB_4D0D20_Y_SCALE * SUB_4D0D20_SEGMENT;
    let first = glow_batch_for(a1, v7, v8, v5, v6);
    draw(&first);
    if flags & 1 != 0 {
        toggle(0x2BF, 1);
    }
    let second = glow_batch_for(a1, v7, v8, v5, v6);
    draw(&second);
    if flags & 1 != 0 {
        toggle(0x2BF, 0);
    }
    RetailGlowBatchPair { first, second }
}

// ---------------------------------------------------------------------------
// 0x004D0C10: build a four-vertex glow quad
// ---------------------------------------------------------------------------

/// Pairfinal constants: `flt_7CB088`/`flt_7CB08C` = 4.5, `a3`/`a4` are
/// scaled base coordinates, `a2` is the quad extent.  The decompiled body
/// issues state `(0x68, 1)`, state `(1, dword_8AA3C8)`, an optional colour
/// call, one 4-vertex draw, and state `(0x68, 0)`.
pub fn sub_4d0c10_build_glow_quad(
    a1: i32,
    a2: f32,
    a3: f32,
    a4: f32,
    flags: i32,
    blend_state: i32,
    mut set_state: impl FnMut(u32, u32),
    mut set_color: impl FnMut(i32),
    mut draw: impl FnMut([[f32; 2]; 4]),
) -> [[f32; 2]; 4] {
    let v7 = SUB_4D0D20_X_SCALE * a2;
    let v8 = SUB_4D0D20_Y_SCALE * a2;
    let v9 = a3 * SUB_4D0D20_X_SCALE;
    let v10 = a4 * SUB_4D0D20_Y_SCALE;
    let corners = [
        [v9, v10],
        [v9 + v7, v10],
        [v9, v10 + v8],
        [v9 + v7, v10 + v8],
    ];
    set_state(0x68, 1);
    set_state(1, blend_state as u32);
    if flags & 1 != 0 {
        set_color(a1);
    }
    draw(corners);
    set_state(0x68, 0);
    corners
}

// ---------------------------------------------------------------------------
// 0x004A1410: enter the mode and publish five global flag fields
// ---------------------------------------------------------------------------

/// Decompiled assignments: `dword_7C4BEC=1`, `dword_7C4D40=0`,
/// `word_82650C=1`, `dword_826518=0`, a call to `sub_4A10C0(nullptr)`, then
/// return 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailModeFlags {
    pub dword_7c4bec: i32,
    pub dword_7c4d40: i32,
    pub word_82650c: u16,
    pub dword_826518: i32,
}

pub fn sub_4a1410_enter_mode(state: &mut RetailModeFlags, reset: impl FnOnce()) -> i32 {
    state.dword_7c4bec = 1;
    state.dword_7c4d40 = 0;
    state.word_82650c = 1;
    state.dword_826518 = 0;
    reset();
    2
}

// ---------------------------------------------------------------------------
// 0x00487050: assign six menu entries and remember the current mode
// ---------------------------------------------------------------------------

/// The six global entries get the word offsets 0, 2, 3, 4, 6 and 7.
/// When `a1` is non-zero and `dword_729284 != 0`, the fade helper is called
/// with 0.6f; when `a1 != 0` the settings helper receives `a2` plus the
/// 64-byte global block `unk_7274C4` and `dword_7274D8 = dword_7C3ECC`.
pub fn sub_487050_assign_menu_slots(
    a1: i32,
    dword_729284: i32,
    a2: i32,
    dword_7c3ecc: i32,
    slots: &mut [u16; 6],
    mut fade: impl FnMut(f32),
    mut store: impl FnMut(i32, &'static str),
) -> Option<i32> {
    if a1 == 0 {
        return None;
    }
    if dword_729284 != 0 {
        fade(0.6);
    }
    *slots = [0, 2, 3, 4, 6, 7];
    store(a2, "unk_7274C4");
    Some(dword_7c3ecc)
}

// ---------------------------------------------------------------------------
// 0x0049D850 / 0x0049D9F0: paired slot cleanup with the 16-ms state guard
// ---------------------------------------------------------------------------

/// Saves `dword_5C3998`, forces it to 16 for the duration, clears each of
/// the two pairs `dword_5B8490[4*i]` / `dword_5B8488[4*i]` (calling the
/// matching release helper first) and restores the saved value, returning it.
pub fn sub_49d850_cleanup_slots(
    a1: i32,
    handles_a: &mut [i32; 2],
    handles_b: &mut [i32; 2],
    state: &mut i32,
    mut release_a: impl FnMut(),
    mut release_b: impl FnMut(i32),
) -> i32 {
    let saved = *state;
    *state = 16;
    let mut arg = a1;
    for i in 0..2 {
        if handles_a[i] != 0 {
            release_a();
            arg = 0;
            handles_a[i] = 0;
        }
        if handles_b[i] != 0 {
            release_b(arg);
            handles_b[i] = 0;
        }
    }
    *state = saved;
    saved
}

/// Forces `dword_5C3998 = 16`, verifies that both pairs are non-zero, runs
/// the two per-pair probes, and on the first missing handle breaks out and
/// calls the rebuild helper.  The saved value is restored and returned.
pub fn sub_49d9f0_pair_check(
    handles_a: &[i32; 2],
    handles_b: &[i32; 2],
    state: &mut i32,
    mut probe_a: impl FnMut(),
    mut probe_b: impl FnMut(),
    mut rebuild: impl FnMut(),
) -> i32 {
    let saved = *state;
    *state = 16;
    let mut missing = false;
    for i in 0..2 {
        if handles_a[i] == 0 || handles_b[i] == 0 {
            missing = true;
            break;
        }
        probe_a();
        probe_b();
    }
    if missing {
        rebuild();
    }
    *state = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x004CA640: allocate a 16-byte descriptor and fill four words
// ---------------------------------------------------------------------------

/// The decompiled body calls `sub_510B00()`, then acquires 16 bytes with
/// `sub_510B60`.  On success it writes `+4 = 5` (u16), `+0 = 0`, `+8 = 4`,
/// `+12 = 0` and returns the buffer pointer.
pub fn sub_4ca640_build_descriptor(
    mut begin: impl FnMut(),
    mut acquire: impl FnMut(usize) -> bool,
) -> Option<[u32; 4]> {
    begin();
    if !acquire(16) {
        return None;
    }
    Some([0, 5, 4, 0])
}

// ---------------------------------------------------------------------------
// 0x004CD670: reset the track dimmer state and request two buffers
// ---------------------------------------------------------------------------

/// Calls `sub_4E6B50()`, zeros `dword_7C85C0`, `dword_7C85A4` and
/// `dword_7C85A8`, then calls `sub_547C8C` with sizes 1320 and 144.  The
/// second call's value is returned.
pub fn sub_4cd670_reset_path(
    state: &mut [i32; 3],
    prepare: impl FnOnce(),
    mut request: impl FnMut(i32) -> i32,
) -> i32 {
    prepare();
    *state = [0; 3];
    request(1320);
    request(144)
}

// ---------------------------------------------------------------------------
// 0x004CD6D0: dim the 3x3 cell neighbourhood around the track grid centre
// ---------------------------------------------------------------------------

/// Pairfinal constants: `dbl_599633` = 0.5, `byte_7C85CC` = 0 (the dim
/// strength snapshot), `dword_7C8580` = 1, `dword_7C85C4` = 0 and
/// `dword_7C85C8` = 0 (width/height before a track load).  Cells are
/// 416 bytes apart in x and 32 bytes in y, with their colour at +16.
pub const SUB_4CD6D0_FALLOFF: f64 = 0.5;
pub const SUB_4CD6D0_MAX_INDEX: i32 = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetailDimGrid {
    pub width: i32,
    pub height: i32,
    pub center_level: u8,
    pub mode: i32,
    pub cells: [[u32; 13]; 13],
}

impl RetailDimGrid {
    pub fn new(width: i32, height: i32, center_level: u8, mode: i32) -> Self {
        Self {
            width,
            height,
            center_level,
            mode,
            cells: [[0; 13]; 13],
        }
    }
}

/// Walks `x = width-1..=width+1`, `y = height-1..=height+1` and keeps only
/// unsigned indices <= 12.  The new level is
/// `(int)(center_level * (1.0 - |dx| * 0.5))`; it replaces the low byte of
/// the cell colour only when strictly greater.  Mode 2 preserves the old
/// top byte, every other mode writes `level * 0x01010101`.
pub fn sub_4cd6d0_dim_ring(grid: &mut RetailDimGrid) -> i32 {
    let width = grid.width;
    let height = grid.height;
    let mut x = width - 1;
    let mut i = -1i32;
    loop {
        if width + 2 <= x {
            break;
        }
        let mut y = height - 1;
        while height + 2 > y {
            if (x as u32) <= SUB_4CD6D0_MAX_INDEX as u32
                && (y as u32) <= SUB_4CD6D0_MAX_INDEX as u32
            {
                let cell = &mut grid.cells[x as usize][y as usize];
                let old_level = (*cell & 0xFF) as u8;
                let magnitude = if i <= 0 { -i } else { i };
                let factor = 1.0f64 - magnitude as f64 * SUB_4CD6D0_FALLOFF;
                let new_level = (grid.center_level as f64 * factor) as i32;
                if new_level > old_level as i32 {
                    let level = new_level as u32;
                    if grid.mode == 2 {
                        *cell = (*cell & 0xFF00_0000) | level.wrapping_mul(0x0001_0101);
                    } else {
                        *cell = level.wrapping_mul(0x0101_0101);
                    }
                }
            }
            y += 1;
        }
        x += 1;
        i += 1;
    }
    width + 2
}

// ---------------------------------------------------------------------------
// 0x004A1820 / 0x004A1880 / 0x004A18E0 / 0x004A1950: track path suffixes
// ---------------------------------------------------------------------------

/// Dump strings (from pairfinal memory, via IDA names):
/// `aShSQfs` at 0x597B1D = `\SH%s.qfs`, `aHSQfs` at 0x597B27 = `\H%s.qfs`,
/// `aSlS02dQfs` at 0x597B30 = `\SL%s%02d.qfs`, `aInSFsh` at 0x597B3E =
/// `\IN_%s.fsh`.  Each function first calls `sub_472620` and returns its
/// non-zero status unchanged, otherwise appends the format and returns 0.
pub fn sub_4a1820_sh_qfs(
    base: Result<String, i32>,
    track: impl FnOnce() -> String,
) -> Result<String, i32> {
    let mut path = base?;
    path.push_str(&format!("\\SH{}.qfs", track()));
    Ok(path)
}

pub fn sub_4a1880_h_qfs(
    base: Result<String, i32>,
    track: impl FnOnce() -> String,
) -> Result<String, i32> {
    let mut path = base?;
    path.push_str(&format!("\\H{}.qfs", track()));
    Ok(path)
}

pub fn sub_4a18e0_sl_qfs(
    base: Result<String, i32>,
    track: impl FnOnce() -> String,
    layer: i32,
) -> Result<String, i32> {
    let mut path = base?;
    path.push_str(&format!("\\SL{}{:02}.qfs", track(), layer));
    Ok(path)
}

pub fn sub_4a1950_in_fsh(
    base: Result<String, i32>,
    track: impl FnOnce() -> String,
) -> Result<String, i32> {
    let mut path = base?;
    path.push_str(&format!("\\IN_{}.fsh", track()));
    Ok(path)
}

// ---------------------------------------------------------------------------
// 0x004C6660 / 0x004EC8E0: ghost and mouse file names
// ---------------------------------------------------------------------------

/// Dump string `ghost.gst` at 0x596223; the decompiled format is
/// `"%sghost.gst"` and is used only when `dword_7C4BE4 == 0` and
/// `dword_7C4BE8 != 0`.
pub fn sub_4c6660_ghost_gst_path(be4: i32, be8: i32, root: &str) -> Option<String> {
    if be4 == 0 && be8 != 0 {
        Some(format!("{}ghost.gst", root))
    } else {
        None
    }
}

/// Dump string `mouse.fsh` at 0x59A24A; the format is `"%smouse.fsh"`.
/// The path is only built (and the handle loaded) while `dword_821C4C == 0`.
pub fn sub_4ec8e0_mouse_fsh_path(handle: i32, root: &str) -> Option<String> {
    if handle == 0 {
        Some(format!("{}mouse.fsh", root))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x004853E0 / 0x004857C0: load `.kot` / `.trn` save files by name
// ---------------------------------------------------------------------------

/// Dump format `%sSaves\%s.kot` at 0x5961F0.  The function formats the
/// path, allocates 6308 bytes, loads it, and returns 1 only when the load
/// helper succeeds (otherwise 0).
pub fn sub_4853e0_load_kot(
    root: &str,
    name: &str,
    allocate: bool,
    load: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = format!("{}Saves\\{}.kot", root, name);
    let ok = allocate && load(&path);
    (path, ok)
}

/// Dump format `%sSaves\%s.trn` at 0x59623F; same 6308-byte allocation
/// and return convention as `sub_4853E0`.
pub fn sub_4857c0_load_trn(
    root: &str,
    name: &str,
    allocate: bool,
    load: impl FnOnce(&str) -> bool,
) -> (String, bool) {
    let path = format!("{}Saves\\{}.trn", root, name);
    let ok = allocate && load(&path);
    (path, ok)
}

// ---------------------------------------------------------------------------
// 0x0049A490: records.dat cleanup path
// ---------------------------------------------------------------------------

/// Dump string `records.dat` at 0x5977B6; format `"%srecords.dat"`.
/// Runs only when `sub_49A5D0() != 0 && dword_72B3E4 != 0`.
pub fn sub_49a490_records_path(
    check: i32,
    flag: i32,
    root: &str,
    finish: i32,
) -> (i32, Option<String>) {
    if check != 0 && flag != 0 {
        (finish, Some(format!("{}records.dat", root)))
    } else {
        (check, None)
    }
}

// ---------------------------------------------------------------------------
// 0x004BFC30 / 0x004B2DE0 / 0x0049FCE0 / 0x004BFCA0 / 0x004BFCB0 /
// 0x004CD6B0: small call-shape wrappers
// ---------------------------------------------------------------------------

/// Decompiled: `sub_4BFB30(a2); return sub_4BFB00(a1);` — the second
/// parameter is consumed first, then the first one.
pub fn sub_4bfc30_process(
    a1: i32,
    a2: i32,
    mut first: impl FnMut(i32),
    mut second: impl FnMut(i32) -> i32,
) -> i32 {
    first(a2);
    second(a1)
}

/// Decompiled: `return sub_4B2D60(a1, a2, a3) != 0;`.
pub fn sub_4b2de0_nonzero(
    a1: i32,
    a2: i32,
    a3: i32,
    probe: impl FnOnce(i32, i32, i32) -> i32,
) -> bool {
    probe(a1, a2, a3) != 0
}

/// Decompiled: `return sub_51B750();`.
pub fn sub_49fce0_forward(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

/// Decompiled: `return sub_552BD0();`.
pub fn sub_4bfca0_forward(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

/// Decompiled: `return sub_552C90();`.
pub fn sub_4bfcb0_forward(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

/// Decompiled: `return sub_4CD670();`.
pub fn sub_4cd6b0_forward(probe: impl FnOnce() -> i32) -> i32 {
    probe()
}

// ---------------------------------------------------------------------------
// 0x00493D90: run the teardown path when the visited flag is clear
// ---------------------------------------------------------------------------

/// Decompiled: if `flags & 1 == 0`, call `*(ptr+12)` when non-null and then
/// `sub_491E60(ptr)`; return the original argument.  The helpers are
/// injected here as closures.
pub fn sub_493d90_maybe_cleanup(
    flags: u8,
    has_callback: bool,
    mut callback: impl FnMut(),
    mut cleanup: impl FnMut(),
) -> bool {
    if flags & 1 != 0 {
        return false;
    }
    if has_callback {
        callback();
    }
    cleanup();
    true
}

// ---------------------------------------------------------------------------
// 0x004A20E0 / 0x004963B0 / 0x00495FF0 / 0x004A3180: menu entry updates
// ---------------------------------------------------------------------------

/// Decompiled: `sub_47EE80(a1, "SHOWCASE_3DCAR"); return 0;`.
/// Dump string at 0x597BA3.
pub fn sub_4a20e0_lookup_showcase(mut lookup: impl FnMut(&str)) -> i32 {
    lookup("SHOWCASE_3DCAR");
    0
}

/// Decompiled: looks up `"PROJ_TEX"`, clears bit 0 of byte +8 when both
/// `dword_8287CC` and `dword_7C3D48` are non-zero, otherwise sets bit 0.
/// Dump string `PROJ_TEX` at 0x59759C.
pub fn sub_4963b0_update_proj_tex(flag_a: i32, flag_b: i32, flags: &mut u8) -> &'static str {
    if flag_a != 0 && flag_b != 0 {
        *flags &= !1;
    } else {
        *flags |= 1;
    }
    "PROJ_TEX"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailReplayEntry {
    pub word14: u16,
    pub flags: u8,
    /// Stored pointer at +33 dwords; the decompiled code assigns `sub_495840`.
    pub callback: Option<u32>,
}

pub const SUB_495FF0_CALLBACK: u32 = 0x0049_5840;

/// Decompiled: looks up `"SAVE_REPLAY"`, writes word 260 at offset +14 when
/// the mode is not 1, then either enables the entry (when the probe is
/// non-zero: clears bit 0 and installs `sub_495840`) or disables it (sets
/// bit 0).  Dump string at 0x597457 / 0x597500.
pub fn sub_495ff0_update_replay_entry(
    entry: &mut RetailReplayEntry,
    mode: i32,
    available: bool,
) -> i32 {
    if mode != 1 {
        entry.word14 = 260;
    }
    if available {
        entry.flags &= !1;
        entry.callback = Some(SUB_495FF0_CALLBACK);
    } else {
        entry.flags |= 1;
    }
    0
}

/// Decompiled: looks up `"ZoomSlider"` (dump 0x597D37), calls
/// `sub_4BC840(a1)`, calls `sub_4BC770(0.0, 0)` and returns 0.
pub fn sub_4a3180_reset_zoom_slider(
    mut lookup: impl FnMut(&str),
    mut reset: impl FnMut(f32, i32),
) -> i32 {
    lookup("ZoomSlider");
    reset(0.0, 0);
    0
}

// ---------------------------------------------------------------------------
// 0x00491BE0: per-timer tick update and callback dispatch
// ---------------------------------------------------------------------------

/// Records stride by 70 dwords; `+0` is the kind (0 terminates the list),
/// `+8` is the flag byte, `+48` is the timer in 1/64 seconds,
/// `+52` is the optional callback, and `+32` / `+34` are the two mode
/// words whose non-zero value ORs `0x81` into the flag byte depending on
/// `dword_729288 == 0`.  Returns `35 * i` for the terminator index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetailTimerRecord {
    pub kind: u32,
    pub flags: u8,
    pub time: u32,
    pub has_callback: bool,
    pub word16: u16,
    pub word17: u16,
}

pub fn sub_491be0_update_timers(
    records: &mut [RetailTimerRecord],
    start: usize,
    a1: i32,
    a2: i32,
    tick: u32,
    mode_zero: bool,
    mut callback: impl FnMut(i32, i32, usize),
) -> i32 {
    let mut i = start;
    loop {
        let is_terminator = records.get(i).map_or(true, |record| record.kind == 0);
        if is_terminator {
            return 35 * i as i32;
        }
        let record = &mut records[i];
        record.time = tick.wrapping_shl(6) / 0x3E8;
        if record.has_callback {
            callback(a1, a2, i);
            if record.word16 != 0 && mode_zero {
                record.flags |= 0x81;
            }
            if record.word17 != 0 && !mode_zero {
                record.flags |= 0x81;
            }
        }
        i += 1;
    }
}

/// Lookup from the `dword_68DB34` table with the 70-dword stride used by
/// `sub_491E60`: entries are invoked when `dword_68DB74[70*i] != 0` and the
/// loop stops at `dword_68DB34[70*i] == 0`.
pub fn sub_491e60_dispatch_table(
    records: &[RetailTimerRecord],
    start: usize,
    mut callback: impl FnMut(usize),
) -> i32 {
    let mut i = start;
    loop {
        let is_terminator = records.get(i).map_or(true, |record| record.kind == 0);
        if is_terminator {
            return 35 * i as i32;
        }
        if records[i].has_callback {
            callback(i);
        }
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x00481FF0 / 0x004B7640 style registration helper
// ---------------------------------------------------------------------------

/// Decompiled: `dword_726BC4 = sub_530080(this); return sub_481E40(1,
/// &dword_726BC4, 1, 550, 0);`.  The literals `1, 1, 550, 0` are pinned.
pub fn sub_481ff0_register(
    mut make: impl FnMut() -> i32,
    mut register: impl FnMut(i32, i32, i32, i32, i32) -> i16,
) -> (i32, i16) {
    let value = make();
    let result = register(1, value, 1, 550, 0);
    (value, result)
}

// ---------------------------------------------------------------------------
// 0x00485EC0 / 0x0049ADF0 / 0x00495140: three similar mode probes
// ---------------------------------------------------------------------------

/// Decompiled: probes `sub_4819F0()` unconditionally, clears `*a2`, and
/// sets `*a2` when `a1 == 3`, or when `a1 == 1` and the probe is 0 (after
/// calling `sub_485DF0`) or 1.  Returns 0 in all cases.
pub fn sub_485ec0_mode_switch(
    a1: i32,
    probe: impl FnOnce() -> i32,
    on_zero: impl FnOnce(),
) -> (i32, bool) {
    let value = probe();
    if a1 == 3 {
        return (0, true);
    }
    if a1 != 1 {
        return (0, false);
    }
    if value != 0 {
        if value != 1 {
            return (0, false);
        }
    } else {
        on_zero();
    }
    (0, true)
}

/// Decompiled: returns `(2, true)` for `a1 == 1` (after calling the init
/// helper when `sub_4819F0() == 0`) and for `a1 == 3`; every other value
/// returns `(0, false)` and clears `*a2`.
pub fn sub_49adf0_activate(
    a1: i32,
    probe: impl FnOnce() -> i32,
    init: impl FnOnce(),
) -> (i32, bool) {
    if a1 == 0 {
        return (0, false);
    }
    if a1 <= 1 {
        if probe() == 0 {
            init();
        }
        return (2, true);
    }
    if a1 == 3 {
        return (2, true);
    }
    (0, false)
}

/// Decompiled: `a1 == 0` returns `(0, false)`; `a1 == 1` probes
/// `sub_4819F0()`: a negative value gives `(2, false)`, otherwise an unused
/// slot (`dword_729D58[v] == 0`) returns `(dword_729D38[v], true)` while an
/// occupied slot calls the release helper and returns `(2, false)`;
/// `a1 == 3` returns `(2, true)`.
pub fn sub_495140_slot_activate(
    a1: u32,
    probe: impl FnOnce() -> i32,
    flags: &[u8],
    values: &[i32],
    mut release: impl FnMut(i32),
) -> (i32, bool) {
    if a1 == 0 {
        return (0, false);
    }
    if a1 <= 1 {
        let index = probe();
        if index < 0 {
            return (2, false);
        }
        let index = index as usize;
        if flags.get(index).copied().unwrap_or(1) == 0 {
            return (values.get(index).copied().unwrap_or(0), true);
        }
        release(values.get(index).copied().unwrap_or(0));
        return (2, false);
    }
    if a1 != 3 {
        return (0, false);
    }
    (2, true)
}

// ---------------------------------------------------------------------------
// 0x00489360: choose between the numbered track name and an empty name
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailTrackChoice {
    Named(&'static str),
    Numbered(i32),
}

/// Dump bytes at 0x596648 are `"-\0-\0..."`; `&asc_596648[1]` is therefore
/// the empty string.  Negative `a3` chooses `sub_489130(..., "", ..., 0)`.
/// Otherwise the numbered path uses `a3 + 571`, except `a3 == 0` with
/// `sub_4C7040() == 2`, which uses 570.
pub fn sub_489360_select_track(a3: i32, mode_probe: impl FnOnce() -> i32) -> RetailTrackChoice {
    if a3 < 0 {
        return RetailTrackChoice::Named("");
    }
    if a3 != 0 || mode_probe() != 2 {
        RetailTrackChoice::Numbered(a3 + 571)
    } else {
        RetailTrackChoice::Numbered(570)
    }
}

// ---------------------------------------------------------------------------
// 0x004E0550: try 14 handlers in order
// ---------------------------------------------------------------------------

/// Decompiled: `for (i = 0; i < 14; ++i)` probes `strstr_` and on the
/// first match calls the i-th handler from `off_5BC9A8` and returns 1;
/// returns 0 when none match.
pub fn sub_4e0550_dispatch_handlers(
    mut probe: impl FnMut(usize) -> bool,
    mut run: impl FnMut(usize),
) -> i32 {
    for i in 0..14 {
        if probe(i) {
            run(i);
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004A1380: clear the mode, then branch on dword_7C3CE4
// ---------------------------------------------------------------------------

/// Decompiled: `dword_7C4BEC = 0; if (dword_7C3CE4 != 1) return
/// sub_4A0E30(nullptr, this); sub_421440(); return 0;`.
pub fn sub_4a1380_reset_mode(
    mode: i32,
    state: &mut i32,
    leave: impl FnOnce() -> i32,
    alt: impl FnOnce(),
) -> i32 {
    *state = 0;
    if mode != 1 {
        leave()
    } else {
        alt();
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004F72D0 / 0x004F72F0 / 0x004F7320 / 0x004CA690 / 0x0049D520:
// sequence helpers
// ---------------------------------------------------------------------------

/// Decompiled: `sub_504898(); sub_511710(); return sub_4F7160();`.
pub fn sub_4f72d0_call_chain(
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    last: impl FnOnce() -> i32,
) -> i32 {
    first();
    second();
    last()
}

/// Decompiled: `sub_4F7240(); if (dword_5CEA5C != 0) sub_421720();
/// sub_511720(); return sub_504B00();`.
pub fn sub_4f72f0_sequence(
    flag: i32,
    mut step: impl FnMut(i32),
    finish: impl FnOnce() -> i32,
) -> i32 {
    step(0);
    if flag != 0 {
        step(1);
    }
    step(2);
    finish()
}

/// Decompiled: `sub_5129B0(); sub_51BA30(); sub_438BA0(); return
/// sub_43CBA0();`.
pub fn sub_4f7320_sequence(mut step: impl FnMut(i32), finish: impl FnOnce() -> i32) -> i32 {
    step(0);
    step(1);
    step(2);
    finish()
}

/// Decompiled: `sub_510C00(); sub_510C90(); return sub_510B00();`.
pub fn sub_4ca690_shutdown(
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    last: impl FnOnce() -> i32,
) -> i32 {
    first();
    second();
    last()
}

/// Decompiled: `sub_49CD70(1, a2); sub_49D3A0(a1); return 0;`.
pub fn sub_49d520_activate(
    a1: i32,
    a2: i32,
    mut load: impl FnMut(i32, i32),
    mut bind: impl FnMut(i32),
) -> i32 {
    load(1, a2);
    bind(a1);
    0
}

// ---------------------------------------------------------------------------
// 0x00487110: clear the timer state, probe the clock, call selector 7
// ---------------------------------------------------------------------------

/// Decompiled: `dword_7274E0 = 0; dword_7274E8 = dword_9E6D54;
/// v1 = sub_54CF60(); return sub_534AD0(7, v1);`.
pub fn sub_487110_reset_timer(
    time: i32,
    mut probe: impl FnMut() -> i32,
    mut call: impl FnMut(i32, i32) -> i32,
) -> (i32, i32, i32) {
    let state0 = 0;
    let state1 = time;
    let value = probe();
    let result = call(7, value);
    (state0, state1, result)
}

// ---------------------------------------------------------------------------
// 0x004B7080 / 0x004B70B0: select dword_7C4B40 or dword_7C4B94
// ---------------------------------------------------------------------------

/// Decompiled: `v2 = a1 != 0 ? dword_7C4B94 : dword_7C4B40;
/// return sub_4727E0(v2, a2);` (returns a char).
pub fn sub_4b7080_select_query(
    a1: i32,
    zero_state: i32,
    nonzero_state: i32,
    a2: i32,
    query: impl FnOnce(i32, i32) -> i8,
) -> i8 {
    let state = if a1 != 0 { nonzero_state } else { zero_state };
    query(state, a2)
}

/// Decompiled: same selection, then `return sub_472780(v1);` (a string).
pub fn sub_4b70b0_select_lookup(
    a1: i32,
    zero_state: i32,
    nonzero_state: i32,
    lookup: impl FnOnce(i32) -> &'static str,
) -> &'static str {
    let state = if a1 != 0 { nonzero_state } else { zero_state };
    lookup(state)
}

// ---------------------------------------------------------------------------
// 0x004A17F0: branch on the sub_472D40 probe
// ---------------------------------------------------------------------------

/// Decompiled: `if (sub_472D40(a1) != 0) return sub_4725F0(a1);
/// else return sub_472720(a1);`.
pub fn sub_4a17f0_branch(
    probe: impl FnOnce() -> i32,
    when_nonzero: impl FnOnce() -> i32,
    when_zero: impl FnOnce() -> i32,
) -> i32 {
    if probe() != 0 {
        when_nonzero()
    } else {
        when_zero()
    }
}

// ---------------------------------------------------------------------------
// 0x004C6360: reorder arguments for sub_5069C0
// ---------------------------------------------------------------------------

/// Decompiled: `return sub_5069C0(a3, a1 + 10, a1, a2);`.
pub fn sub_4c6360_reorder(
    a1: i32,
    a2: i32,
    a3: i32,
    call: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    call(a3, a1 + 10, a1, a2)
}

// ---------------------------------------------------------------------------
// 0x004E0980 / 0x004E0D30: fill per-device binding words
// ---------------------------------------------------------------------------

/// Decompiled base table is filled by `sub_4E04D0(a1, &v5, a3, a2 != 0)`;
/// both functions then overwrite selected words with
/// `(device << 28) + literal` and the first two with
/// `address + 0x10000000 * device`.  `sub_4E0450(a1, ..., device != 0)` is
/// represented by the `submit` closure receiving that boolean.
pub fn sub_4e0980_fill_binding_table(
    device: i32,
    mut table: [u32; 19],
    submit: impl FnOnce(bool) -> i32,
) -> ([u32; 19], i32) {
    let base = (device as u32) << 28;
    let device_bits = 0x1000_0000u32.wrapping_mul(device as u32);
    table[0] = 0x0080_FF01u32.wrapping_add(device_bits);
    table[1] = 0x007F_0001u32.wrapping_add(device_bits);
    table[2] = base.wrapping_add(2);
    table[3] = base.wrapping_add(258);
    table[4] = base.wrapping_add(2306);
    table[5] = base.wrapping_add(42_008_321);
    table[6] = base.wrapping_add(41_877_505);
    table[7] = base.wrapping_add(2562);
    table[8] = base.wrapping_add(770);
    table[10] = base.wrapping_add(1282);
    table[11] = base.wrapping_add(1026);
    table[12] = base.wrapping_add(2050);
    table[13] = base.wrapping_add(92_209_153);
    table[14] = base.wrapping_add(92_339_969);
    let result = submit(device != 0);
    (table, result)
}

/// Second binding layout from `sub_4E0D30` (same base table and first two
/// words, different literal set for the remaining overwritten indices).
pub fn sub_4e0d30_fill_binding_table(
    device: i32,
    mut table: [u32; 19],
    submit: impl FnOnce(bool) -> i32,
) -> ([u32; 19], i32) {
    let base = (device as u32) << 28;
    let device_bits = 0x1000_0000u32.wrapping_mul(device as u32);
    table[0] = 0x0080_FF01u32.wrapping_add(device_bits);
    table[1] = 0x007F_0001u32.wrapping_add(device_bits);
    table[2] = base.wrapping_add(25_100_289);
    table[3] = base.wrapping_add(2);
    table[4] = base.wrapping_add(25_231_105);
    table[5] = base.wrapping_add(1538);
    table[6] = base.wrapping_add(1794);
    table[7] = base.wrapping_add(1026);
    table[8] = base.wrapping_add(258);
    table[9] = base.wrapping_add(770);
    table[10] = base.wrapping_add(514);
    table[12] = base.wrapping_add(1282);
    table[13] = base.wrapping_add(2050);
    table[14] = base.wrapping_add(2306);
    let result = submit(device != 0);
    (table, result)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0x004ECCF0
    #[test]
    fn sub_4eccf0_scales_both_slot_arrays_by_minus_one() {
        assert_eq!(SUB_4ECCF0_SCALE.to_bits(), 0xBF80_0000);
        let mut first = [[1.0f32, -2.5, 0.0], [3.0, 4.0, -5.0]];
        let mut second = [[7.0f32, 8.0, 9.0]];
        let mut slots = Vec::new();
        let count = sub_4eccf0_scale_slots(&mut first, &mut second, |a, b, c| {
            slots.push([a, b, c]);
        });
        assert_eq!(count, 1);
        assert_eq!(slots, vec![[-1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]]);
        assert_eq!(first, [[-1.0, 2.5, 0.0], [-3.0, -4.0, 5.0]]);
        assert_eq!(second, [[-7.0, -8.0, -9.0]]);
    }

    // 0x004F0860
    #[test]
    fn sub_4f0860_colors_match_dump_constants() {
        assert_eq!(SUB_4F0860_INTENSITY_GAIN.to_bits(), 0x4780_0000);
        assert_eq!(SUB_4F0860_FALLBACK, 0xFF35_3877);
        assert_eq!(SUB_4F0860_ALPHA, 0xFF00_0000);
        let colors = sub_4f0860_colorize_intensities(&[1.0, 0.5, 0.25, 0.0, -1.0, 10.0]);
        assert_eq!(colors[0], 0xFFF2_F1E3);
        assert_eq!(colors[1], 0xFF8D_8D9F);
        assert_eq!(colors[2], 0xFF5A_5B7D);
        assert_eq!(colors[3], SUB_4F0860_FALLBACK);
        assert_eq!(colors[4], SUB_4F0860_FALLBACK);
        assert_eq!(colors[5], 0xFFFF_FFFF);
        // 0.5 * 65536 = 32768 -> 101/99/68 plus the 40/42/91 biases.
        let scaled = (0.5f32 * SUB_4F0860_INTENSITY_GAIN) as u32;
        assert_eq!((scaled * SUB_4F0860_R_GAIN >> 16) + SUB_4F0860_R_BIAS, 141);
        assert_eq!((scaled * SUB_4F0860_G_GAIN >> 16) + SUB_4F0860_G_BIAS, 141);
        assert_eq!((scaled * SUB_4F0860_B_GAIN >> 16) + SUB_4F0860_B_BIAS, 159);
    }

    // 0x004D0D20
    #[test]
    fn sub_4d0d20_strip_coordinates_match_dump_constants() {
        assert_eq!(SUB_4D0D20_X_SCALE.to_bits(), 0x4090_0000);
        assert_eq!(SUB_4D0D20_Y_SCALE.to_bits(), 0x4090_0000);
        assert_eq!(SUB_4D0D20_SEGMENT.to_bits(), 0x4240_0000);
        assert_eq!(SUB_4D0D20_HALF.to_bits(), 0x3F00_0000);
        let mut draws = 0usize;
        let mut toggles = Vec::new();
        let pair = sub_4d0d20_build_glow_batches(
            7,
            2.0,
            3.0,
            1,
            |_| draws += 1,
            |a, b| toggles.push((a, b)),
        );
        assert_eq!(draws, 2);
        assert_eq!(toggles, vec![(0x2BF, 1), (0x2BF, 0)]);
        assert_eq!(pair.first.ids, [7; 6]);
        assert_eq!(pair.second.ids, [7; 6]);
        let xs = [9.0f32, 117.0, 9.0, 117.0, 225.0, 225.0];
        let ys = [13.5f32, 13.5, 229.5, 229.5, 13.5, 229.5];
        assert_eq!(pair.first.xs, xs);
        assert_eq!(pair.first.ys, ys);
        assert_eq!(pair.second.xs, xs);
        assert_eq!(pair.second.ys, ys);
        // flags bit 0 clear: no state toggles.
        let mut toggles = Vec::new();
        sub_4d0d20_build_glow_batches(1, 0.0, 0.0, 0, |_| {}, |a, b| toggles.push((a, b)));
        assert!(toggles.is_empty());
    }

    // 0x004D0C10
    #[test]
    fn sub_4d0c10_quad_corners_and_state_sequence_match_constants() {
        let log = std::cell::RefCell::new(Vec::new());
        let corners = sub_4d0c10_build_glow_quad(
            0x1122_3344,
            2.0,
            3.0,
            4.0,
            1,
            0x55AA,
            |a, b| log.borrow_mut().push(format!("state {a} {b}")),
            |c| log.borrow_mut().push(format!("color {c}")),
            |_| log.borrow_mut().push("draw".to_string()),
        );
        assert_eq!(
            corners,
            [[13.5, 18.0], [22.5, 18.0], [13.5, 27.0], [22.5, 27.0]]
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "state 104 1",
                "state 1 21930",
                "color 287454020",
                "draw",
                "state 104 0"
            ]
        );
        let log = std::cell::RefCell::new(Vec::new());
        sub_4d0c10_build_glow_quad(
            5,
            0.0,
            0.0,
            0.0,
            0,
            0,
            |a, b| log.borrow_mut().push((a, b)),
            |_| panic!("colour must not be emitted when bit 0 is clear"),
            |_| {},
        );
        assert_eq!(*log.borrow(), vec![(0x68, 1), (1, 0), (0x68, 0)]);
    }

    // 0x004A1410
    #[test]
    fn sub_4a1410_mode_flags_match_decompiled_constants() {
        let mut state = RetailModeFlags {
            dword_7c4bec: 99,
            dword_7c4d40: 99,
            word_82650c: 99,
            dword_826518: 99,
        };
        let mut resets = 0;
        let result = sub_4a1410_enter_mode(&mut state, || resets += 1);
        assert_eq!(result, 2);
        assert_eq!(resets, 1);
        assert_eq!(
            state,
            RetailModeFlags {
                dword_7c4bec: 1,
                dword_7c4d40: 0,
                word_82650c: 1,
                dword_826518: 0
            }
        );
    }

    // 0x00487050
    #[test]
    fn sub_487050_menu_slots_match_decompiled_constants() {
        let mut slots = [99u16; 6];
        let mut fades = Vec::new();
        let mut stores = Vec::new();
        let result = sub_487050_assign_menu_slots(
            1,
            1,
            77,
            0x1234,
            &mut slots,
            |value| fades.push(value),
            |a2, block| stores.push((a2, block)),
        );
        assert_eq!(result, Some(0x1234));
        assert_eq!(slots, [0, 2, 3, 4, 6, 7]);
        assert_eq!(fades.len(), 1);
        assert_eq!(fades[0].to_bits(), 0x3F19_999A);
        assert_eq!(stores, vec![(77, "unk_7274C4")]);
        // a1 != 0 but the fade flag clear -> no fade call, still assigns.
        let mut slots = [1u16; 6];
        let mut fades = Vec::new();
        let result =
            sub_487050_assign_menu_slots(2, 0, 5, 9, &mut slots, |v| fades.push(v), |_, _| {});
        assert_eq!(result, Some(9));
        assert!(fades.is_empty());
        assert_eq!(slots, [0, 2, 3, 4, 6, 7]);
        // a1 == 0 -> untouched, returns 0 (None).
        let mut slots = [9u16; 6];
        let result = sub_487050_assign_menu_slots(0, 1, 5, 9, &mut slots, |_| {}, |_, _| {});
        assert_eq!(result, None);
        assert_eq!(slots, [9; 6]);
    }

    // 0x0049D850
    #[test]
    fn sub_49d850_slot_cleanup_restores_time_state() {
        let mut state = 0x1234;
        let mut a = [5, 0];
        let mut b = [0, 7];
        let mut released_a = 0;
        let mut released_b_args = Vec::new();
        let result = sub_49d850_cleanup_slots(
            42,
            &mut a,
            &mut b,
            &mut state,
            || released_a += 1,
            |v| released_b_args.push(v),
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state, 0x1234);
        assert_eq!(a, [0, 0]);
        assert_eq!(b, [0, 0]);
        assert_eq!(released_a, 1);
        // release_a resets `a1` to 0 before release_b sees it.
        assert_eq!(released_b_args, vec![0]);
        // nothing set -> no calls, state still restored.
        let mut state = 7;
        let mut a = [0, 0];
        let mut b = [0, 0];
        let calls = std::cell::Cell::new(0);
        let result = sub_49d850_cleanup_slots(
            3,
            &mut a,
            &mut b,
            &mut state,
            || calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
        );
        assert_eq!(result, 7);
        assert_eq!(state, 7);
        assert_eq!(calls.get(), 0);
    }

    // 0x0049D9F0
    #[test]
    fn sub_49d9f0_pair_check_restores_time_state() {
        let mut state = 55;
        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_49d9f0_pair_check(
            &[1, 2],
            &[3, 4],
            &mut state,
            || calls.borrow_mut().push("a"),
            || calls.borrow_mut().push("b"),
            || calls.borrow_mut().push("rebuild"),
        );
        assert_eq!(result, 55);
        assert_eq!(state, 55);
        assert_eq!(*calls.borrow(), vec!["a", "b", "a", "b"]);
        // missing second pair: first pair runs, then break + rebuild once.
        let mut state = 55;
        let calls = std::cell::RefCell::new(Vec::new());
        let result = sub_49d9f0_pair_check(
            &[1, 0],
            &[3, 4],
            &mut state,
            || calls.borrow_mut().push("a"),
            || calls.borrow_mut().push("b"),
            || calls.borrow_mut().push("rebuild"),
        );
        assert_eq!(result, 55);
        assert_eq!(state, 55);
        assert_eq!(*calls.borrow(), vec!["a", "b", "rebuild"]);
    }

    // 0x004CA640
    #[test]
    fn sub_4ca640_descriptor_words_match_decompiled_constants() {
        let events = std::cell::RefCell::new(Vec::new());
        let words = sub_4ca640_build_descriptor(
            || events.borrow_mut().push("begin"),
            |size| {
                events
                    .borrow_mut()
                    .push(if size == 16 { "alloc16" } else { "bad" });
                true
            },
        );
        assert_eq!(words, Some([0, 5, 4, 0]));
        assert_eq!(*events.borrow(), vec!["begin", "alloc16"]);
        let events = std::cell::RefCell::new(Vec::new());
        let words = sub_4ca640_build_descriptor(
            || events.borrow_mut().push("begin"),
            |_| {
                events.borrow_mut().push("fail");
                false
            },
        );
        assert_eq!(words, None);
        assert_eq!(*events.borrow(), vec!["begin", "fail"]);
    }

    // 0x004CD670
    #[test]
    fn sub_4cd670_reset_path_zeroes_state_and_requests_sizes() {
        let mut state = [11, 22, 33];
        let events = std::cell::RefCell::new(Vec::new());
        let returned = sub_4cd670_reset_path(
            &mut state,
            || events.borrow_mut().push("prepare".to_string()),
            |size| {
                events.borrow_mut().push(format!("request {size}"));
                size as i32 + 1
            },
        );
        assert_eq!(state, [0, 0, 0]);
        assert_eq!(
            *events.borrow(),
            vec!["prepare", "request 1320", "request 144"]
        );
        assert_eq!(returned, 145);
    }

    // 0x004CD6D0
    #[test]
    fn sub_4cd6d0_dim_ring_uses_half_falloff_and_mode() {
        assert_eq!(SUB_4CD6D0_FALLOFF.to_bits(), 0.5f64.to_bits());
        let mut grid = RetailDimGrid::new(5, 5, 255, 1);
        assert_eq!(sub_4cd6d0_dim_ring(&mut grid), 7);
        assert_eq!(grid.cells[5][5], 0xFFFF_FFFF);
        for x in 4..=6 {
            for y in 4..=6 {
                if x == 5 {
                    assert_eq!(grid.cells[x][y], 0xFFFF_FFFF, "cell {x},{y}");
                } else {
                    assert_eq!(grid.cells[x][y], 0x7F7F_7F7F, "cell {x},{y}");
                }
            }
        }
        assert_eq!(grid.cells[3][5], 0);
        assert_eq!(grid.cells[7][5], 0);
        // Second call with the same centre level: no cell is strictly lower.
        assert_eq!(sub_4cd6d0_dim_ring(&mut grid), 7);
        assert_eq!(grid.cells[5][5], 0xFFFF_FFFF);
        // Mode 2 keeps the old top byte.
        let mut grid = RetailDimGrid::new(0, 0, 200, 2);
        grid.cells[0][0] = 0xAB00_0000;
        assert_eq!(sub_4cd6d0_dim_ring(&mut grid), 2);
        assert_eq!(grid.cells[0][0], 0xABC8_C8C8);
        // Out-of-range widths still return width + 2 and touch nothing.
        let mut grid = RetailDimGrid::new(-3, -3, 255, 1);
        assert_eq!(sub_4cd6d0_dim_ring(&mut grid), -1);
        assert!(grid.cells.iter().flatten().all(|&cell| cell == 0));
    }

    // 0x004A1820 / 0x004A1880 / 0x004A18E0 / 0x004A1950
    #[test]
    fn track_path_suffixes_match_dump_strings() {
        assert_eq!(
            sub_4a1820_sh_qfs(Ok("DATA\\TRACKS".to_string()), || "UK".to_string()),
            Ok("DATA\\TRACKS\\SHUK.qfs".to_string())
        );
        assert_eq!(
            sub_4a1880_h_qfs(Ok("DATA".to_string()), || "UK".to_string()),
            Ok("DATA\\HUK.qfs".to_string())
        );
        assert_eq!(
            sub_4a18e0_sl_qfs(Ok("DATA".to_string()), || "UK".to_string(), 3),
            Ok("DATA\\SLUK03.qfs".to_string())
        );
        assert_eq!(
            sub_4a18e0_sl_qfs(Ok("D".to_string()), || "X".to_string(), 12),
            Ok("D\\SLX12.qfs".to_string())
        );
        assert_eq!(
            sub_4a1950_in_fsh(Ok("DATA".to_string()), || "UK".to_string()),
            Ok("DATA\\IN_UK.fsh".to_string())
        );
        // Non-zero status from sub_472620 is returned unchanged and the
        // track lookup closure is not invoked.
        let mut called = false;
        let got = sub_4a1820_sh_qfs(Err(7), || {
            called = true;
            "UK".to_string()
        });
        assert_eq!(got, Err(7));
        assert!(!called);
        let got = sub_4a1880_h_qfs(Err(9), || "UK".to_string());
        assert_eq!(got, Err(9));
        let got = sub_4a18e0_sl_qfs(Err(9), || "UK".to_string(), 1);
        assert_eq!(got, Err(9));
        let got = sub_4a1950_in_fsh(Err(9), || "UK".to_string());
        assert_eq!(got, Err(9));
    }

    // 0x004C6660 / 0x004EC8E0
    #[test]
    fn ghost_and_mouse_path_guards_match_decompiled_formats() {
        assert_eq!(
            sub_4c6660_ghost_gst_path(0, 1, "SAVES\\"),
            Some("SAVES\\ghost.gst".to_string())
        );
        assert_eq!(sub_4c6660_ghost_gst_path(1, 1, "SAVES\\"), None);
        assert_eq!(sub_4c6660_ghost_gst_path(0, 0, "SAVES\\"), None);
        assert_eq!(
            sub_4ec8e0_mouse_fsh_path(0, "DATA\\"),
            Some("DATA\\mouse.fsh".to_string())
        );
        assert_eq!(sub_4ec8e0_mouse_fsh_path(5, "DATA\\"), None);
    }

    // 0x004853E0 / 0x004857C0
    #[test]
    fn save_load_paths_match_format_literals_and_success_flag() {
        let mut seen = Vec::new();
        let (path, ok) = sub_4853e0_load_kot("E:\\NFS4\\", "career", true, |p| {
            seen.push(p.to_string());
            true
        });
        assert_eq!(path, "E:\\NFS4\\Saves\\career.kot");
        assert_eq!(seen, vec![path.clone()]);
        assert!(ok);
        let (path, ok) = sub_4853e0_load_kot("E:\\NFS4\\", "career", true, |_| false);
        assert_eq!(path, "E:\\NFS4\\Saves\\career.kot");
        assert!(!ok);
        let mut load_calls = 0;
        let (_, ok) = sub_4853e0_load_kot("X", "n", false, |_| {
            load_calls += 1;
            true
        });
        assert!(!ok);
        assert_eq!(load_calls, 0);
        let (path, ok) = sub_4857c0_load_trn("P", "ghost", true, |_| true);
        assert_eq!(path, "PSaves\\ghost.trn");
        assert!(ok);
        let (path, ok) = sub_4857c0_load_trn("P", "ghost", true, |_| false);
        assert_eq!(path, "PSaves\\ghost.trn");
        assert!(!ok);
        assert_eq!(
            sub_4853e0_load_kot("R", "", false, |_| true).0,
            "RSaves\\.kot"
        );
        assert_eq!(
            sub_4857c0_load_trn("R", "", false, |_| true).0,
            "RSaves\\.trn"
        );
    }

    // 0x0049A490
    #[test]
    fn sub_49a490_records_path_guard_matches_dump_string() {
        assert_eq!(sub_49a490_records_path(0, 0, "D\\", 5), (0, None));
        assert_eq!(sub_49a490_records_path(1, 0, "D\\", 5), (1, None));
        let (result, path) = sub_49a490_records_path(1, 1, "D\\", 42);
        assert_eq!(result, 42);
        assert_eq!(path.as_deref(), Some("D\\records.dat"));
    }

    // 0x004BFC30 / 0x004B2DE0 / 0x0049FCE0 / 0x004BFCA0 / 0x004BFCB0 / 0x004CD6B0
    #[test]
    fn small_wrappers_preserve_argument_and_call_order() {
        let log = std::cell::RefCell::new(Vec::new());
        let got = sub_4bfc30_process(
            100,
            7,
            |v| log.borrow_mut().push(format!("first {v}")),
            |v| {
                log.borrow_mut().push(format!("second {v}"));
                55
            },
        );
        assert_eq!(got, 55);
        assert_eq!(*log.borrow(), vec!["first 7", "second 100"]);
        assert!(!sub_4b2de0_nonzero(1, 2, 3, |a, b, c| {
            assert_eq!((a, b, c), (1, 2, 3));
            0
        }));
        assert!(sub_4b2de0_nonzero(1, 2, 3, |_, _, _| -9));
        assert_eq!(sub_49fce0_forward(|| 0x1234_5678), 0x1234_5678);
        assert_eq!(sub_4bfca0_forward(|| -5), -5);
        assert_eq!(sub_4bfcb0_forward(|| 6), 6);
        assert_eq!(sub_4cd6b0_forward(|| 77), 77);
    }

    // 0x00493D90
    #[test]
    fn sub_493d90_flag_controls_callback_and_cleanup() {
        let log = std::cell::RefCell::new(Vec::new());
        assert!(sub_493d90_maybe_cleanup(
            0xFE,
            true,
            || log.borrow_mut().push("callback"),
            || log.borrow_mut().push("cleanup")
        ));
        assert_eq!(*log.borrow(), vec!["callback", "cleanup"]);
        let log = std::cell::RefCell::new(Vec::new());
        assert!(sub_493d90_maybe_cleanup(
            0xFE,
            false,
            || panic!("no callback pointer"),
            || log.borrow_mut().push("cleanup")
        ));
        assert_eq!(*log.borrow(), vec!["cleanup"]);
        let log = std::cell::RefCell::new(Vec::new());
        assert!(!sub_493d90_maybe_cleanup(
            0xFF,
            true,
            || log.borrow_mut().push("callback"),
            || log.borrow_mut().push("cleanup")
        ));
        assert!(log.borrow().is_empty());
    }

    // 0x004A20E0 / 0x004963B0 / 0x00495FF0 / 0x004A3180
    #[test]
    fn menu_entry_updates_use_expected_names_and_bit0() {
        let mut names: Vec<String> = Vec::new();
        assert_eq!(
            sub_4a20e0_lookup_showcase(|name| names.push(name.to_string())),
            0
        );
        assert_eq!(names, vec!["SHOWCASE_3DCAR"]);
        let mut flags = 0xFFu8;
        assert_eq!(sub_4963b0_update_proj_tex(1, 1, &mut flags), "PROJ_TEX");
        assert_eq!(flags, 0xFE);
        assert_eq!(sub_4963b0_update_proj_tex(1, 0, &mut flags), "PROJ_TEX");
        assert_eq!(flags, 0xFF);
        assert_eq!(sub_4963b0_update_proj_tex(0, 1, &mut flags), "PROJ_TEX");
        assert_eq!(flags, 0xFF);
        assert_eq!(sub_4963b0_update_proj_tex(0, 0, &mut flags), "PROJ_TEX");
        assert_eq!(flags, 0xFF);

        let mut entry = RetailReplayEntry {
            word14: 9,
            flags: 0xFE,
            callback: None,
        };
        assert_eq!(sub_495ff0_update_replay_entry(&mut entry, 0, true), 0);
        assert_eq!(entry.word14, 260);
        assert_eq!(entry.flags, 0xFE);
        assert_eq!(entry.callback, Some(0x0049_5840));
        let mut entry = RetailReplayEntry {
            word14: 9,
            flags: 0xFF,
            callback: Some(1),
        };
        assert_eq!(sub_495ff0_update_replay_entry(&mut entry, 1, false), 0);
        assert_eq!(entry.word14, 9);
        assert_eq!(entry.flags, 0xFF);
        assert_eq!(sub_495ff0_update_replay_entry(&mut entry, 1, true), 0);
        assert_eq!(entry.flags, 0xFE);
        assert_eq!(entry.callback, Some(0x0049_5840));

        let mut names: Vec<String> = Vec::new();
        let mut resets = Vec::new();
        assert_eq!(
            sub_4a3180_reset_zoom_slider(
                |name| names.push(name.to_string()),
                |a, b| resets.push((a, b))
            ),
            0
        );
        assert_eq!(names, vec!["ZoomSlider"]);
        assert_eq!(resets, vec![(0.0, 0)]);
    }

    // 0x00491BE0 / 0x00491E60
    #[test]
    fn timer_dispatch_updates_time_and_mode_flags() {
        let mut records = vec![
            RetailTimerRecord {
                kind: 5,
                flags: 0,
                time: 0,
                has_callback: true,
                word16: 1,
                word17: 0,
            },
            RetailTimerRecord {
                kind: 0,
                flags: 0,
                time: 0,
                has_callback: false,
                word16: 0,
                word17: 0,
            },
        ];
        let mut calls = Vec::new();
        let result = sub_491be0_update_timers(&mut records, 0, 11, 22, 10_000, true, |a, b, i| {
            calls.push((a, b, i))
        });
        assert_eq!(result, 35);
        assert_eq!(calls, vec![(11, 22, 0)]);
        assert_eq!(records[0].time, 640);
        assert_eq!(records[0].flags, 0x81);
        assert_eq!(records[1].time, 0);
        // Mode 1 selects word17 instead of word16; time is still refreshed.
        let mut records = vec![
            RetailTimerRecord {
                kind: 9,
                flags: 0,
                time: 0,
                has_callback: true,
                word16: 1,
                word17: 2,
            },
            RetailTimerRecord {
                kind: 0,
                flags: 0,
                time: 0,
                has_callback: false,
                word16: 0,
                word17: 0,
            },
        ];
        let result = sub_491be0_update_timers(&mut records, 0, 0, 0, 1000, false, |_, _, _| {});
        assert_eq!(result, 35);
        assert_eq!(records[0].time, 64);
        assert_eq!(records[0].flags, 0x81);
        // A record without a callback keeps its flags but still gets time.
        let mut records = vec![
            RetailTimerRecord {
                kind: 3,
                flags: 0x02,
                time: 0,
                has_callback: false,
                word16: 1,
                word17: 1,
            },
            RetailTimerRecord {
                kind: 0,
                flags: 0,
                time: 0,
                has_callback: false,
                word16: 0,
                word17: 0,
            },
        ];
        let result = sub_491be0_update_timers(&mut records, 0, 0, 0, 1, true, |_, _, _| {
            panic!("no callback")
        });
        assert_eq!(result, 35);
        assert_eq!(records[0].time, 0);
        assert_eq!(records[0].flags, 0x02);
        // Start index directly at the terminator returns 35 * start.
        assert_eq!(
            sub_491be0_update_timers(&mut records, 1, 0, 0, 0, true, |_, _, _| {}),
            35
        );
        // sub_491E60 has the same stride and terminator convention.
        let mut called = Vec::new();
        let result = sub_491e60_dispatch_table(&records, 0, |i| called.push(i));
        assert_eq!(result, 35);
        assert!(called.is_empty());
    }

    // 0x00481FF0
    #[test]
    fn sub_481ff0_register_passes_literal_argument_tuple() {
        let mut args = Vec::new();
        let (value, result) = sub_481ff0_register(
            || 0x77,
            |a, b, c, d, e| {
                args.push((a, b, c, d, e));
                0x1234
            },
        );
        assert_eq!(value, 0x77);
        assert_eq!(result, 0x1234);
        assert_eq!(args, vec![(1, 0x77, 1, 550, 0)]);
    }

    // 0x00485EC0 / 0x0049ADF0 / 0x00495140
    #[test]
    fn mode_probe_helpers_match_decompiled_truth_tables() {
        // 4A1 == 3 always sets the flag and still probes first.
        let mut probed = 0;
        let (ret, flag) = sub_485ec0_mode_switch(
            3,
            || {
                probed += 1;
                7
            },
            || panic!("no zero helper"),
        );
        assert_eq!((ret, flag), (0, true));
        assert_eq!(probed, 1);
        // a1 == 1, probe == 0 -> zero helper + flag.
        let mut zero = 0;
        assert_eq!(sub_485ec0_mode_switch(1, || 0, || zero += 1), (0, true));
        assert_eq!(zero, 1);
        // a1 == 1, probe == 1 -> flag without helper.
        assert_eq!(
            sub_485ec0_mode_switch(1, || 1, || panic!("unexpected")),
            (0, true)
        );
        // a1 == 1, probe == 2 -> cleared.
        assert_eq!(
            sub_485ec0_mode_switch(1, || 2, || panic!("unexpected")),
            (0, false)
        );
        // a1 == 2 -> cleared, probe still called.
        let mut probed = 0;
        assert_eq!(
            sub_485ec0_mode_switch(
                2,
                || {
                    probed += 1;
                    1
                },
                || {}
            ),
            (0, false)
        );
        assert_eq!(probed, 1);

        // sub_49ADF0
        assert_eq!(
            sub_49adf0_activate(0, || panic!("no probe"), || {}),
            (0, false)
        );
        let mut inited = 0;
        assert_eq!(sub_49adf0_activate(1, || 0, || inited += 1), (2, true));
        assert_eq!(inited, 1);
        assert_eq!(
            sub_49adf0_activate(1, || 5, || panic!("not zero")),
            (2, true)
        );
        assert_eq!(
            sub_49adf0_activate(3, || panic!("no probe"), || {}),
            (2, true)
        );
        assert_eq!(
            sub_49adf0_activate(2, || panic!("no probe"), || {}),
            (0, false)
        );

        // sub_495140
        let flags = [0u8, 1, 0];
        let values = [10i32, 20, 30];
        assert_eq!(
            sub_495140_slot_activate(0, || panic!("no probe"), &flags, &values, |_| {}),
            (0, false)
        );
        assert_eq!(
            sub_495140_slot_activate(1, || -1, &flags, &values, |_| panic!("no release")),
            (2, false)
        );
        assert_eq!(
            sub_495140_slot_activate(1, || 0, &flags, &values, |_| panic!("no release")),
            (10, true)
        );
        let mut released = Vec::new();
        assert_eq!(
            sub_495140_slot_activate(1, || 1, &flags, &values, |v| released.push(v)),
            (2, false)
        );
        assert_eq!(released, vec![20]);
        assert_eq!(
            sub_495140_slot_activate(3, || panic!("no probe"), &flags, &values, |_| {}),
            (2, true)
        );
        assert_eq!(
            sub_495140_slot_activate(4, || panic!("no probe"), &flags, &values, |_| {}),
            (0, false)
        );
    }

    // 0x00489360
    #[test]
    fn track_selector_uses_empty_name_and_570_571_constants() {
        assert_eq!(
            sub_489360_select_track(-1, || panic!("negative has no probe")),
            RetailTrackChoice::Named("")
        );
        assert_eq!(
            sub_489360_select_track(0, || 2),
            RetailTrackChoice::Numbered(570)
        );
        assert_eq!(
            sub_489360_select_track(0, || 1),
            RetailTrackChoice::Numbered(571)
        );
        assert_eq!(
            sub_489360_select_track(5, || panic!("non-zero has no probe")),
            RetailTrackChoice::Numbered(576)
        );
        assert_eq!(
            sub_489360_select_track(-3, || panic!("negative has no probe")),
            RetailTrackChoice::Named("")
        );
    }

    // 0x004E0550
    #[test]
    fn sub_4e0550_scans_fourteen_handlers_and_stops_at_first_hit() {
        let mut probes = Vec::new();
        let mut runs = Vec::new();
        let ret = sub_4e0550_dispatch_handlers(
            |i| {
                probes.push(i);
                false
            },
            |i| runs.push(i),
        );
        assert_eq!(ret, 0);
        assert_eq!(probes, (0..14).collect::<Vec<_>>());
        assert!(runs.is_empty());
        let mut probes = Vec::new();
        let mut runs = Vec::new();
        let ret = sub_4e0550_dispatch_handlers(
            |i| {
                probes.push(i);
                i == 5
            },
            |i| runs.push(i),
        );
        assert_eq!(ret, 1);
        assert_eq!(probes, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(runs, vec![5]);
        let mut runs = Vec::new();
        assert_eq!(
            sub_4e0550_dispatch_handlers(|i| i == 13, |i| runs.push(i)),
            1
        );
        assert_eq!(runs, vec![13]);
    }

    // 0x004A1380
    #[test]
    fn sub_4a1380_clears_state_and_branches_on_mode() {
        let mut state = 9;
        let ret = sub_4a1380_reset_mode(0, &mut state, || 123, || panic!("alt"));
        assert_eq!(state, 0);
        assert_eq!(ret, 123);
        let mut state = 9;
        let mut alt = 0;
        let ret = sub_4a1380_reset_mode(1, &mut state, || panic!("leave"), || alt += 1);
        assert_eq!(state, 0);
        assert_eq!(ret, 0);
        assert_eq!(alt, 1);
    }

    // 0x004F72D0 / 0x004F72F0 / 0x004F7320 / 0x004CA690 / 0x0049D520
    #[test]
    fn sequence_helpers_run_in_decompiled_order() {
        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_4f72d0_call_chain(
            || log.borrow_mut().push("a"),
            || log.borrow_mut().push("b"),
            || {
                log.borrow_mut().push("c");
                9
            },
        );
        assert_eq!(*log.borrow(), vec!["a", "b", "c"]);
        assert_eq!(ret, 9);

        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_4f72f0_sequence(
            1,
            |i| log.borrow_mut().push(i),
            || {
                log.borrow_mut().push(9);
                7
            },
        );
        assert_eq!(*log.borrow(), vec![0, 1, 2, 9]);
        assert_eq!(ret, 7);
        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_4f72f0_sequence(
            0,
            |i| log.borrow_mut().push(i),
            || {
                log.borrow_mut().push(9);
                7
            },
        );
        assert_eq!(*log.borrow(), vec![0, 2, 9]);
        assert_eq!(ret, 7);

        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_4f7320_sequence(
            |i| log.borrow_mut().push(i),
            || {
                log.borrow_mut().push(9);
                8
            },
        );
        assert_eq!(*log.borrow(), vec![0, 1, 2, 9]);
        assert_eq!(ret, 8);

        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_4ca690_shutdown(
            || log.borrow_mut().push("a"),
            || log.borrow_mut().push("b"),
            || {
                log.borrow_mut().push("c");
                3
            },
        );
        assert_eq!(*log.borrow(), vec!["a", "b", "c"]);
        assert_eq!(ret, 3);

        let log = std::cell::RefCell::new(Vec::new());
        let ret = sub_49d520_activate(
            100,
            7,
            |a, b| log.borrow_mut().push(format!("load {a} {b}")),
            |a| log.borrow_mut().push(format!("bind {a}")),
        );
        assert_eq!(*log.borrow(), vec!["load 1 7", "bind 100"]);
        assert_eq!(ret, 0);
    }

    // 0x00487110
    #[test]
    fn sub_487110_resets_timer_and_calls_selector_seven() {
        let mut probes = 0;
        let mut calls = Vec::new();
        let (state0, state1, ret) = sub_487110_reset_timer(
            0x1234,
            || {
                probes += 1;
                99
            },
            |selector, value| {
                calls.push((selector, value));
                0x77
            },
        );
        assert_eq!((state0, state1, ret), (0, 0x1234, 0x77));
        assert_eq!(probes, 1);
        assert_eq!(calls, vec![(7, 99)]);
    }

    // 0x004B7080 / 0x004B70B0
    #[test]
    fn state_selectors_pick_7c4b40_or_7c4b94() {
        let mut seen = Vec::new();
        let ret = sub_4b7080_select_query(0, 0x40, 0x94, 12, |state, a2| {
            seen.push((state, a2));
            7
        });
        assert_eq!(ret, 7);
        assert_eq!(seen, vec![(0x40, 12)]);
        let ret = sub_4b7080_select_query(1, 0x40, 0x94, 12, |state, a2| {
            seen.push((state, a2));
            -3
        });
        assert_eq!(ret, -3);
        assert_eq!(seen, vec![(0x40, 12), (0x94, 12)]);
        let mut looked = Vec::new();
        let name = sub_4b70b0_select_lookup(0, 0x40, 0x94, |state| {
            looked.push(state);
            "zero"
        });
        assert_eq!(name, "zero");
        let name = sub_4b70b0_select_lookup(-1, 0x40, 0x94, |state| {
            looked.push(state);
            "nonzero"
        });
        assert_eq!(name, "nonzero");
        assert_eq!(looked, vec![0x40, 0x94]);
    }

    // 0x004A17F0 / 0x004C6360
    #[test]
    fn branch_and_reorder_helpers_forward_expected_arguments() {
        assert_eq!(sub_4a17f0_branch(|| 1, || 11, || panic!("unused")), 11);
        assert_eq!(sub_4a17f0_branch(|| 0, || panic!("unused"), || 22), 22);
        let mut args = Vec::new();
        let ret = sub_4c6360_reorder(100, 7, 9, |b, c, d, e| {
            args.push((b, c, d, e));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(args, vec![(9, 110, 100, 7)]);
    }

    // 0x004E0980 / 0x004E0D30
    #[test]
    fn binding_tables_use_device_shift_and_literal_words() {
        let base = [0xAAAA_AAAAu32; 19];
        let mut seen = Vec::new();
        let (table, ret) = sub_4e0980_fill_binding_table(0, base, |flag| {
            seen.push(flag);
            3
        });
        assert_eq!(ret, 3);
        assert_eq!(seen, vec![false]);
        assert_eq!(table[0], 0x0080_FF01);
        assert_eq!(table[1], 0x007F_0001);
        assert_eq!(table[2], 2);
        assert_eq!(table[3], 258);
        assert_eq!(table[4], 2306);
        assert_eq!(table[5], 42_008_321);
        assert_eq!(table[6], 41_877_505);
        assert_eq!(table[7], 2562);
        assert_eq!(table[8], 770);
        assert_eq!(table[9], 0xAAAA_AAAA);
        assert_eq!(table[10], 1282);
        assert_eq!(table[11], 1026);
        assert_eq!(table[12], 2050);
        assert_eq!(table[13], 92_209_153);
        assert_eq!(table[14], 92_339_969);
        assert!(table[15..].iter().all(|&w| w == 0xAAAA_AAAA));
        // Device 1 shifts the per-device words by << 28 / 0x10000000.
        let (table, ret) = sub_4e0980_fill_binding_table(1, base, |flag| {
            seen.push(flag);
            4
        });
        assert_eq!(ret, 4);
        assert_eq!(seen, vec![false, true]);
        assert_eq!(table[0], 0x1080_FF01);
        assert_eq!(table[1], 0x107F_0001);
        assert_eq!(table[2], 0x1000_0002);
        assert_eq!(table[5], 0x1280_FF01);
        assert_eq!(table[13], 0x157F_0001);
        assert_eq!(table[14], 0x1580_FF01);
        let (table, _) = sub_4e0d30_fill_binding_table(0, base, |flag| {
            seen.push(flag);
            0
        });
        assert_eq!(table[0], 0x0080_FF01);
        assert_eq!(table[1], 0x007F_0001);
        assert_eq!(table[2], 25_100_289);
        assert_eq!(table[3], 2);
        assert_eq!(table[4], 25_231_105);
        assert_eq!(table[5], 1538);
        assert_eq!(table[6], 1794);
        assert_eq!(table[7], 1026);
        assert_eq!(table[8], 258);
        assert_eq!(table[9], 770);
        assert_eq!(table[10], 514);
        assert_eq!(table[11], 0xAAAA_AAAA);
        assert_eq!(table[12], 1282);
        assert_eq!(table[13], 2050);
        assert_eq!(table[14], 2306);
        assert!(table[15..].iter().all(|&w| w == 0xAAAA_AAAA));
        let (table, _) = sub_4e0d30_fill_binding_table(2, base, |_| 0);
        assert_eq!(table[2], 0x2000_0000 + 25_100_289);
        assert_eq!(table[3], 0x2000_0002);
    }
}
