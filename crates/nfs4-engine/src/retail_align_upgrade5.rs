//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade5.md`.
//!
//! Every item below replaces an existing `partial` row in
//! `docs/FUNCTION_ALIGNMENT.md`.  The evidence comes from the Hex-Rays body in
//! `re/decompiled/all/*.c` and, where the decompiler dropped register
//! arguments, return values, constants or flags, from the instruction stream
//! in `re/ida/bin/nfs4.exe` (image base `0x400000`).  The tests pin the newly
//! recovered branches, register contracts, real return values, closure
//! arguments and the exact retail constants.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Clip classification helpers: 0x00537530 / 0x00536D50
// ---------------------------------------------------------------------------

/// Screen/window thresholds read from `dword_680F78..dword_680F94` in the
/// retail image.  They are runtime values, so they are supplied explicitly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Upgrade5ClipWindow {
    pub x_lo: f32,
    pub x_hi: f32,
    pub y_lo: f32,
    pub y_hi: f32,
    pub w_limit: f32,
}

/// One 16-byte clip record: `x` at `+0`, `y` at `+4`, the classifier-unused
/// coefficient at `+8`, the homogeneous `w` at `+0xC` and the per-point key
/// stored at `+0x10` when the caller supplies one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Upgrade5ClipPoint {
    pub x: f32,
    pub y: f32,
    pub field8: f32,
    pub w: f32,
    pub key: i32,
}

/// Common classifier tail.  The decompiled code tests the raw float bits with
/// `SLODWORD`; for non-negative values that is the ordinary float order and
/// negative values are rejected unconditionally.
fn upgrade5_classify(x: f32, y: f32, w: f32, win: Upgrade5ClipWindow) -> u8 {
    if w < 0.0 || w >= win.w_limit {
        return 16;
    }
    let mut flags = 0u8;
    if y < 0.0 || y < win.y_lo {
        flags = 8;
    } else if y > win.y_hi {
        flags = 4;
    }
    if x < 0.0 || x < win.x_lo {
        flags |= 1;
    } else if x > win.x_hi {
        flags |= 2;
    }
    flags
}

/// Complete port of `sub_537530` (`0x00537530`).
///
/// The six coordinates are signed integers, not floats: the unscaled path
/// widens them with `fild` and the scaled path (`dword_729284 != 0`) first
/// runs `sub_49DDA0` on the three x values and `sub_49DDF0` on the three y
/// values (`0x53758B..0x5375C5`).  The weights come from the two dwords
/// `0x5C2EB4/0x5C2EB8`; the literal constants at `0x537551..0x537585` are
/// `0x37800080` (x coefficient) and `0x3F7FFF00` (w) for the scaled path and
/// the swapped pair for the unscaled path (`0x5375CF..0x537607`).  After
/// writing the three keys (`a7,a8,a9`), calling `sub_469170(1, 0)` and
/// classifying all three records, the function calls
/// `sub_454CD0(&p0,&p1,&p2)` and returns its 16-bit result (`0x5377FE`).
#[allow(clippy::too_many_arguments)]
pub fn sub_537530_upgrade(
    scaled_mode: bool,
    coords: [(i32, i32); 3],
    keys: [i32; 3],
    window: Upgrade5ClipWindow,
    mut rescale_x: impl FnMut(i32) -> i32,
    mut rescale_y: impl FnMut(i32) -> i32,
    mut on_469170: impl FnMut(i32, i32),
    mut submit_454cd0: impl FnMut(&[Upgrade5ClipPoint; 3]) -> i32,
) -> (i16, [Upgrade5ClipPoint; 3], [u8; 3]) {
    let (field8, w) = if scaled_mode {
        (f32::from_bits(0x3780_0080), f32::from_bits(0x3F7F_FF00))
    } else {
        (f32::from_bits(0x3F7F_FF00), f32::from_bits(0x3780_0000))
    };
    let mut xs = [coords[0].0, coords[1].0, coords[2].0];
    let mut ys = [coords[0].1, coords[1].1, coords[2].1];
    if scaled_mode {
        for x in &mut xs {
            *x = rescale_x(*x);
        }
        for y in &mut ys {
            *y = rescale_y(*y);
        }
    }
    let points = [
        Upgrade5ClipPoint {
            x: xs[0] as f32,
            y: ys[0] as f32,
            field8,
            w,
            key: keys[0],
        },
        Upgrade5ClipPoint {
            x: xs[1] as f32,
            y: ys[1] as f32,
            field8,
            w,
            key: keys[1],
        },
        Upgrade5ClipPoint {
            x: xs[2] as f32,
            y: ys[2] as f32,
            field8,
            w,
            key: keys[2],
        },
    ];
    on_469170(1, 0);
    let flags = [
        upgrade5_classify(points[0].x, points[0].y, points[0].w, window),
        upgrade5_classify(points[1].x, points[1].y, points[1].w, window),
        upgrade5_classify(points[2].x, points[2].y, points[2].w, window),
    ];
    let submitted = submit_454cd0(&points);
    (submitted as i16, points, flags)
}

/// Per-point fields written by `sub_536D50` in addition to the clip record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub536D50State {
    pub points: [Upgrade5ClipPoint; 4],
    pub field24: [f32; 4],
    pub field28: [f32; 4],
    pub flags: [u8; 4],
}

/// Complete port of `sub_536D50` (`0x00536D50`).
///
/// The four points are 32-byte records at `0x5C2EBC + 32*i`.  `a6` writes the
/// `+24` float pattern `[1,0,0,1]`; `a7` writes the `+28` pattern
/// `[1,1,0,0]`; all four `+16` keys receive `a9`.  `a8` selects the x/y
/// pairing: when true the two spans start at `a2+a3` / `a4+a5`, otherwise at
/// `a2` / `a4`.  After `sub_469170(1, a1)` the function classifies the four
/// records, calls `sub_454E60` in the order `p0,p1,p3,p2` (`0x536D50`
/// `sub_454E60` call site), then writes the `+24` reset pattern
/// `[0,1,1,0]` and the `+28` reset pattern `[0,0,1,1]`; it always returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_536d50_upgrade(
    state: &mut Sub536D50State,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: bool,
    a7: bool,
    a8: bool,
    a9: i32,
    g_5c2eb4: f32,
    g_5c2eb8: f32,
    window: Upgrade5ClipWindow,
    mut on_469170: impl FnMut(i32, i32),
    mut on_454e60: impl FnMut(&[Upgrade5ClipPoint; 4]) -> i32,
) -> i32 {
    for point in &mut state.points {
        point.field8 = g_5c2eb4;
        point.w = g_5c2eb8;
        point.key = a9;
    }
    if a6 {
        state.field24 = [1.0, 0.0, 0.0, 1.0];
    }
    if a7 {
        state.field28 = [1.0, 1.0, 0.0, 0.0];
    }
    let sum_x = (a2 as f64 + a3 as f64) as f32;
    let sum_y = (a4 as f64 + a5 as f64) as f32;
    let base_x = a2 as f32;
    let base_y = a4 as f32;
    let coords = if a8 {
        [
            [sum_x, base_y],
            [sum_x, sum_y],
            [base_x, sum_y],
            [base_x, base_y],
        ]
    } else {
        [
            [base_x, base_y],
            [sum_x, base_y],
            [sum_x, sum_y],
            [base_x, sum_y],
        ]
    };
    for (point, xy) in state.points.iter_mut().zip(coords) {
        point.x = xy[0];
        point.y = xy[1];
    }
    on_469170(1, a1);
    for i in 0..4 {
        let p = state.points[i];
        state.flags[i] = upgrade5_classify(p.x, p.y, p.w, window);
    }
    let submitted = [
        state.points[0],
        state.points[1],
        state.points[3],
        state.points[2],
    ];
    let _ = on_454e60(&submitted);
    state.field24 = [0.0, 1.0, 1.0, 0.0];
    state.field28 = [0.0, 0.0, 1.0, 1.0];
    0
}

// ---------------------------------------------------------------------------
// 0x00452DA0: ranking statistics accumulator
// ---------------------------------------------------------------------------

/// Resolved `sub_451150` record for `sub_452DA0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub452Da0Record {
    pub mode: i32,
    pub row_count: i32,
    pub max_col: i32,
}

/// Signed 16-bit score table reached from `0x5B87F6 + 2*cell`; the asm
/// `mov edx,[edx*2+0x5B87F6]; sar edx,16` reads the *second* i16 word, so a
/// cell is scored with `score_table[cell + 1]` sign-extended to 32 bits.
pub const SUB_452DA0_SCORE_TABLE: [i16; 64] = [
    0, 30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0, 12, 0,
    9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3, 0, 2, 0, 10, 0,
    8, 0, 6, 0, 5,
];

/// Complete port of `sub_452DA0` (`0x00452DA0`).
///
/// `load_table` is `sub_451120(&record_table, 0, v9) != 0`; a zero result
/// returns 0 before anything else.  `index >= record_count (v9[12])` returns
/// 0.  `resolve(index)` is `sub_451150(&v9[index+13], 0, v7)` returning the
/// `mode=v7[1]`, `row_count=v7[3]`, `max_col=v7[4]` fields; `out_index`
/// receives `v7[4]`.  The first cell sentinel check is also an early 0.
/// When `a5 == -1` the outer row count is `row_count`, otherwise `a5 + 1`
/// (there is no extra bounds check against `row_count`).  Every cell is
/// accumulated into `out[k].0` and `out[k].1` is set to `k`; mode 2 counts
/// zeroes and every other mode adds the signed table word above.
#[allow(clippy::too_many_arguments)]
pub fn sub_452da0_upgrade(
    mut load_table: impl FnMut() -> bool,
    record_count: usize,
    index: usize,
    mut resolve: impl FnMut(usize) -> Option<Sub452Da0Record>,
    index_present: bool,
    cells: &[[i32; 8]],
    a5: i32,
    score_table: &[i16],
    out_index: &mut i32,
) -> Option<[(i32, i32); 8]> {
    if !load_table() {
        return None;
    }
    if index >= record_count {
        return None;
    }
    let record = resolve(index)?;
    if !index_present {
        return None;
    }
    *out_index = record.max_col;
    let rows = if a5 == -1 {
        record.row_count
    } else {
        a5.wrapping_add(1)
    };
    if record.max_col < -1 || record.max_col > 7 {
        return None;
    }
    let mut out = [(0i32, 0i32); 8];
    let mut j = 0i32;
    while j < rows {
        let Some(row) = cells.get(j as usize) else {
            break;
        };
        if row[0] == -1 {
            break;
        }
        let mut k = 0usize;
        while k <= record.max_col as usize {
            let cell = row[k];
            if cell == -1 {
                break;
            }
            let add = if record.mode == 2 {
                i32::from(cell == 0)
            } else {
                if cell < 0 {
                    return None;
                }
                let slot = cell as usize + 1;
                *score_table.get(slot)? as i32
            };
            out[k].0 = out[k].0.wrapping_add(add);
            out[k].1 = k as i32;
            k += 1;
        }
        j += 1;
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 0x005133E0: race event bucket scan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5133e0Entry {
    pub field420: u16,
    pub field2348: u32,
    pub field492: u8,
    pub forced: i32,
    pub field504: u8,
    pub field684: i32,
}

/// Complete port of `sub_5133E0` (`0x005133E0`).
///
/// The returned value is `dword_853B5C` (`tick`) when `dword_8290A0`
/// (`already`) is non-zero: the decompiled prologue sets `result=tick`
/// before testing the flag.  Otherwise it is `elapsed/120` (with negative
/// elapsed clamped to zero), even when the bucket index is `>= 299` and the
/// per-racer scan is skipped.  Each entry walks `v5` down from 12 (no case
/// 12) through 11,10,9,8,7,6 and stops at the first match; case 10 also clears
/// the forced value and the unconditional case 8 wins over 7 and 6.  Only the
/// 16 columns of the active bucket are updated.
pub fn sub_5133e0_upgrade(
    tick: i32,
    base: i32,
    already: bool,
    entries: &mut [Sub5133e0Entry],
    buckets: &mut [[i32; 16]; 299],
    mut check_430: impl FnMut(u8) -> bool,
) -> i32 {
    if already {
        return tick;
    }
    let elapsed = if tick - base >= 0 { tick - base } else { 0 };
    let bucket = elapsed / 120;
    if bucket >= 299 {
        return bucket;
    }
    for (i, entry) in entries.iter_mut().take(16).enumerate() {
        let mut code = 0i32;
        let mut step = 13i32;
        while {
            step -= 1;
            step != 0
        } && code == 0
        {
            match step {
                6 => {
                    if entry.field420 > 0x20 {
                        code = 6;
                    }
                }
                7 => {
                    if entry.field2348 != 0 {
                        code = 7;
                    }
                }
                8 => code = 8,
                9 => {
                    if check_430(entry.field492 & 1) {
                        code = 9;
                    }
                }
                10 => {
                    if entry.forced != 0 {
                        code = entry.forced;
                        entry.forced = 0;
                    }
                }
                11 => {
                    if entry.field504 & 1 != 0 && entry.field684 == 3 {
                        code = 11;
                    }
                }
                _ => {}
            }
        }
        if code > buckets[bucket as usize][i] {
            buckets[bucket as usize][i] = code;
        }
    }
    bucket
}

// ---------------------------------------------------------------------------
// 0x004518E0 / 0x00451930: case-insensitive name-list scans
// ---------------------------------------------------------------------------

/// Complete port of `sub_4518E0` (`0x004518E0`).
///
/// `sub_4515A0(&cursor, a2, a3)` supplies the first name and
/// `sub_451750(&cursor, a2, current)` advances it.  The cursor contract is
/// modelled by separate `first` and `next` closures, so an empty list and the
/// exact number of advances are observable.  Success is 1 as an `int`, not a
/// Rust boolean.
pub fn sub_4518e0_upgrade(
    target: &str,
    first: impl FnOnce() -> Option<String>,
    mut next: impl FnMut() -> Option<String>,
) -> i32 {
    let mut current = first();
    while let Some(name) = current {
        if name.eq_ignore_ascii_case(target) {
            return 1;
        }
        current = next();
    }
    0
}

/// Complete port of `sub_451930` (`0x00451930`).
///
/// Same cursor contract as `sub_4518E0`; on a name hit it calls
/// `sub_4522A0()` and accepts only when that callback returns 0.  Because the
/// C condition uses `&&`, the accept callback is never called for a
/// non-matching name, and a non-zero accept result continues the scan.
pub fn sub_451930_upgrade(
    target: &str,
    first: impl FnOnce() -> Option<String>,
    mut next: impl FnMut() -> Option<String>,
    mut accept_4522a0: impl FnMut() -> i32,
) -> i32 {
    let mut current = first();
    while let Some(name) = current {
        if name.eq_ignore_ascii_case(target) && accept_4522a0() == 0 {
            return 1;
        }
        current = next();
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00443CD0: versioned reload and change notification
// ---------------------------------------------------------------------------

/// Complete port of `sub_443CD0` (`0x00443CD0`).
///
/// `version_slot` stands for `*(dword_661A0C)`.  `load` models
/// `sub_4B10B0(a3, a2, a1)` (ECX=a1, EDX=a2, EAX=a3), may rewrite the slot
/// and returns the function result.  When the old and new slot values differ,
/// `accepts_old(a2)` models `sub_443720`; only a non-zero result releases the
/// old value through `sub_442EF0`, after which the new slot value is passed
/// to `sub_442E50` and `a2` to `sub_4438E0`.  The load result is always
/// returned unchanged.
pub fn sub_443cd0_upgrade(
    version_slot: &mut i32,
    a1: i32,
    a2: i32,
    a3: i32,
    mut load: impl FnMut(&mut i32, i32, i32, i32) -> i32,
    mut accepts_old: impl FnMut(i32) -> bool,
    mut release_old: impl FnMut(i32),
    mut publish_new: impl FnMut(i32),
    mut notify_change: impl FnMut(i32),
) -> i32 {
    let before = *version_slot;
    let result = load(version_slot, a1, a2, a3);
    let after = *version_slot;
    if before != after {
        if accepts_old(a2) {
            release_old(before);
        }
        publish_new(after);
        notify_change(a2);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004323F0 / 0x00432560: track-frame scale loops
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4323Row {
    pub field22: i32,
    pub field29: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4323Call {
    Singleton,
    Object { index: usize, slot: usize },
    Pair { index: usize, eax: i32, edx: i32 },
}

/// Complete port of `sub_4323F0` (`0x004323F0`).
///
/// Disassembly `0x4323F7..0x43246C` shows: `sub_4323A0(&dword_64F194)` once;
/// loop variable starts at 0; the bound is `i <= dword_655B9C`; the row base
/// is `dword_5E05B4 + 1512*i`; three calls use `base+0x564`, `base+0x56C`
/// and `base+0x574` (dword offsets 345/347/349); `sub_432230` receives
/// `EAX=base[0x58]` (`field22`) and `EDX=base[0x74]` (`field29`).  The return
/// is the first loop index past the bound (0 for a negative count).
pub fn sub_4323f0_upgrade(
    count: i32,
    rows: &[Sub4323Row],
    mut on_call: impl FnMut(Sub4323Call),
) -> i32 {
    on_call(Sub4323Call::Singleton);
    let mut i = 0i32;
    loop {
        let result = i;
        if i > count {
            return result;
        }
        for slot in 0..3 {
            on_call(Sub4323Call::Object {
                index: i as usize,
                slot,
            });
        }
        let row = rows.get(i as usize).copied().unwrap_or(Sub4323Row {
            field22: 0,
            field29: 0,
        });
        on_call(Sub4323Call::Pair {
            index: i as usize,
            eax: row.field22,
            edx: row.field29,
        });
        i = i.wrapping_add(1);
    }
}

/// Complete port of `sub_432560` (`0x00432560`).
///
/// Mirrors `sub_4323F0` with `sub_432510` for the singleton and the three
/// object offsets, and `sub_432480` for the `(field22, field29)` pair.  The
/// loop starts at zero and returns the first index greater than the global
/// count (`0` when the count is negative).
pub fn sub_432560_upgrade(
    count: i32,
    rows: &[Sub4323Row],
    mut on_call: impl FnMut(Sub4323Call),
) -> i32 {
    on_call(Sub4323Call::Singleton);
    let mut i = 0i32;
    loop {
        let result = i;
        if i > count {
            return result;
        }
        for slot in 0..3 {
            on_call(Sub4323Call::Object {
                index: i as usize,
                slot,
            });
        }
        let row = rows.get(i as usize).copied().unwrap_or(Sub4323Row {
            field22: 0,
            field29: 0,
        });
        on_call(Sub4323Call::Pair {
            index: i as usize,
            eax: row.field22,
            edx: row.field29,
        });
        i = i.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x004414E0: effect dispatch and its 24-case handler table
// ---------------------------------------------------------------------------

/// Handler targets of `sub_4414E0`'s `switch (a1)` for indices 0..=24; zero
/// means the default arm (no handler call).  Values come from the duplicate
/// switch arms in `re/decompiled/all/004414E0_sub_4414E0.c`.
pub const SUB_4414E0_HANDLERS: [u32; 25] = [
    0,
    0x0043_E3B0,
    0x0043_E5D0,
    0x0043_EE70,
    0x0043_E7D0,
    0x0043_EE70,
    0x0043_E7D0,
    0x0043_F2C0,
    0x0043_FB50,
    0x0044_0B50,
    0x0044_0550,
    0x0044_06C0,
    0x0044_0770,
    0x0044_06C0,
    0x0044_08D0,
    0,
    0x0044_0030,
    0x0044_0300,
    0x0043_FD10,
    0x0044_10C0,
    0x0044_10A0,
    0x0043_EBC0,
    0,
    0x0043_F4A0,
    0x0043_F630,
];

/// Complete port of `sub_4414E0` (`0x004414E0`).
///
/// `object` is the slot `dword_660DF0[2*a1+a2]`.  A null slot returns 0;
/// otherwise the state cell at `+312` is cleared (`dword_660EC8[a2]` for
/// `a1==8`, else `dword_660E30[a2]`).  If the object's `+4` pointer is null
/// or its byte `+6` is non-zero, the function runs `sub_4411E0(object,a2)`
/// and the `a1` switch (including the two x87 arguments `st1`/`st0` consumed
/// by cases 8/14/16).  A non-null `+56` field then tail-calls
/// `sub_441250(object)` and returns that value; otherwise the object pointer
/// is returned.  If `+4` exists and `+4->bytes[6] == 0`, the alternative
/// `sub_4413C0(a1,a2)` path returns directly.
#[allow(clippy::too_many_arguments)]
pub fn sub_4414e0_upgrade(
    a1: u32,
    a2: usize,
    object: Option<i32>,
    state312: &mut i32,
    field4_present: bool,
    field4_byte6: u8,
    field56_present: bool,
    st1: f64,
    st0: f64,
    mut on_4411e0: impl FnMut(i32, usize),
    mut on_handler: impl FnMut(u32, u32, i32, f64, f64),
    mut on_441250: impl FnMut(i32) -> i32,
    mut on_4413c0: impl FnMut(u32, usize) -> i32,
) -> i32 {
    let Some(obj) = object else {
        return 0;
    };
    *state312 = 0;
    if field4_present && field4_byte6 == 0 {
        return on_4413c0(a1, a2);
    }
    on_4411e0(obj, a2);
    let handler = SUB_4414E0_HANDLERS.get(a1 as usize).copied().unwrap_or(0);
    if handler != 0 {
        on_handler(handler, a1, obj, st1, st0);
    }
    if field56_present {
        on_441250(obj)
    } else {
        obj
    }
}

// ---------------------------------------------------------------------------
// 0x0047F730: controller slot selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub47f730Controller {
    pub present: bool,
    pub byte8: u8,
    pub byte89: u8,
    pub callback: u32,
    pub word92: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub47f730State {
    pub controllers: [Sub47f730Controller; 8],
    /// `v7[16]`, the bit mask at `dword_7C3E88[34*a2 + 16]`.
    pub mask: u32,
    /// The two integer fields at `dword_7C3E88[34*a2 + 18 + 2*i]`.
    pub values: [[i32; 2]; 8],
}

/// Complete port of `sub_47F730` (`0x0047F730`).
///
/// Disassembly `0x47F730..0x47F8E3` resolves the earlier partial model's
/// unknowns: `sub_4BC840(controller, edx)` is called with `edx=0x47F560`
/// before and after the three state writes and with `edx=0` between them;
/// `sub_4BC770` gets the *integer* values `v9[1]*0.01` for axis 0 and
/// `v9[0]*0.01` for axis 1 (FILD, not float load); a selected controller
/// writes callback `0x47F6A0`, clears bit 7 of byte `+8` and receives the
/// running ordinal in word `+92`; an unselected controller writes callback
/// `0x4BC880` and sets bit 7.  `byte89=1` is written only when
/// `dword_729284 == 0`.  The initial zero `a1` skips all work.
#[allow(clippy::too_many_arguments)]
pub fn sub_47f730_upgrade(
    state: &mut Sub47f730State,
    initial_result: i32,
    a2: i32,
    dword_729284: i32,
    mut on_4bc840: impl FnMut(usize, u32) -> i32,
    mut on_4bc770: impl FnMut(usize, i32, f64),
) -> i32 {
    let mut result = initial_result;
    if result == 0 {
        return result;
    }
    let mut ordinal = 0u16;
    for i in 0..8usize {
        result = i as i32;
        if !state.controllers[i].present {
            continue;
        }
        if dword_729284 == 0 {
            state.controllers[i].byte89 = 1;
        }
        if state.mask & (1u32 << i) != 0 {
            result = on_4bc840(i, 0x0047_F560);
            state.controllers[i].callback = 0x0047_F6A0;
            state.controllers[i].byte8 &= !0x80;
            state.controllers[i].word92 = ordinal;
            ordinal = ordinal.wrapping_add(1);
            let _ = on_4bc840(i, 0);
            on_4bc770(i, 0, state.values[i][1] as f64 * 0.01);
            on_4bc770(i, 1, state.values[i][0] as f64 * 0.01);
            result = on_4bc840(i, 0x0047_F560);
        } else {
            result = on_4bc840(i, 0);
            state.controllers[i].callback = 0x004B_C880;
            state.controllers[i].byte8 |= 0x80;
        }
        let _ = a2;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00487E40: eight-slot resource id resolution
// ---------------------------------------------------------------------------

/// Complete port of `sub_487E40` (`0x00487E40`).
///
/// `table_index` is `*(u32*)(a1 + 176)` and selects one of the 23-dword
/// table rows.  For each of the eight slots, a non-null lookup calls
/// `sub_534620()` and stores the low 16 bits in the corresponding id slot;
/// a null lookup stores `-1`.  The final `sub_488CB0()` result is returned
/// unchanged, which the earlier partial model omitted.
pub fn sub_487e40_upgrade(
    table_index: i32,
    present: [bool; 8],
    mut resolve_534620: impl FnMut(usize) -> i32,
    mut tail_488cb0: impl FnMut(i32) -> i32,
) -> (i32, [i16; 8]) {
    let mut ids = [-1i16; 8];
    for (slot, &is_present) in present.iter().enumerate() {
        if is_present {
            ids[slot] = resolve_534620(slot) as i16;
        }
    }
    (tail_488cb0(table_index), ids)
}

// ---------------------------------------------------------------------------
// 0x00525800: voice selection and allocator call
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub525800Slot {
    pub used: i32,
    pub voice: i32,
    pub allocation: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub525800Table {
    pub slots: Vec<Sub525800Slot>,
    pub last_pick: i32,
}

/// Complete port of `sub_525800` (`0x00525800`).
///
/// Entry disassembly fixes the register assignment the decompiler partly
/// lost: `EAX` is the voice id stored at `dword_87F314[2*slot]`, `ECX` is the
/// density input (`5625 - a2`), `EBX` is the parameter input
/// (`(a3<<6)` truncated toward zero by 65536, clamped to 127), `EDX` is passed
/// through to `sub_42E290` in `EBX`, and the stack argument is the slot
/// index.  Draws are `u64 % 10` with the same value redrawn while equal to
/// `dword_5BF2AC`.  The two reset callbacks receive the *dword contents* of
/// `0x87EE44` and `0x87EE48` in EAX with EDX=0, only when the respective
/// flag is non-zero and the slot is 0.  The allocator call is
/// `sub_42E290(bank, pick, density, edx_arg, parameter_v14)`; after storing
/// its result the function returns the pick.  An already-used slot returns
/// the slot index in EAX (`0x52581E..0x525922`).
#[allow(clippy::too_many_arguments)]
pub fn sub_525800_upgrade(
    table: &mut Sub525800Table,
    slot: usize,
    voice_a1: i32,
    density_input_a2: i32,
    parameter_input_a3: i32,
    edx_arg: i32,
    reset_guard_a: bool,
    reset_guard_b: bool,
    reset_value_a: i32,
    reset_value_b: i32,
    bank_5cf0f8: i32,
    mut draw: impl FnMut() -> u64,
    mut reset_54adf0: impl FnMut(i32, i32),
    mut alloc_42e290: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    if table.slots[slot].used != 0 {
        return slot as i32;
    }
    let pick = loop {
        let candidate = (draw() % 10) as i32;
        if candidate != table.last_pick {
            break candidate;
        }
    };
    table.slots[slot].used = 1;
    table.slots[slot].voice = voice_a1;
    let density = 127i32
        .wrapping_mul(5625i32.wrapping_sub(density_input_a2))
        .wrapping_div(5625);
    let shifted = parameter_input_a3.wrapping_shl(6);
    let mut parameter = if shifted < 0 {
        shifted.wrapping_add(65535) >> 16
    } else {
        shifted >> 16
    };
    if parameter > 127 {
        parameter = 127;
    }
    if reset_guard_a && slot == 0 {
        reset_54adf0(reset_value_a, 0);
    }
    if reset_guard_b && slot == 0 {
        reset_54adf0(reset_value_b, 0);
    }
    table.slots[slot].allocation = alloc_42e290(bank_5cf0f8, pick, density, edx_arg, parameter);
    table.last_pick = pick;
    pick
}

// ---------------------------------------------------------------------------
// 0x00519890: split-screen viewport layout
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub519890Op {
    F60(i32),
    FF0(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub519890Result {
    pub ops: Vec<Sub519890Op>,
    pub dword_8539cc: i32,
    pub rect_w: i32,
    pub rect_h: i32,
    pub tail: i32,
}

/// Complete port of `sub_519890` (`0x00519890`).
///
/// `layout_519740(dword_5BEF98, ...)` returns the live `(v11, v12)` pair;
/// v9/v10 are written by that callee but never read.  If `dword_7C3D5C == 0`
/// or `dword_7C4BEC == 1`, the simple branch runs `F60(v12),FF0(v12)`;
/// otherwise `v13=(8*v11)/16` and it runs `FF0(v13),F60(v12)`.  After
/// `dword_8539CC = dword_7C3D54 + 2` four `(F60(v12),FF0(v12/2))` pairs are
/// emitted.  `sub_4CEF10(4, dword_7C3D6C)` returns a 4-float rect; its
/// integer x0/x2 become the final `FF0(x2-x0+1)` and the last three calls are
/// `F60(v12/4),FF0(width),F60(480),FF0(480)`; the returned value is
/// `sub_519550()`.
#[allow(clippy::too_many_arguments)]
pub fn sub_519890_upgrade(
    dword_7c3d5c: i32,
    dword_7c4bec: i32,
    mut layout_519740: impl FnMut() -> (i32, i32),
    dword_7c3d54: i32,
    dword_7c3d6c: i32,
    mut rect_4cef10: impl FnMut(i32, i32) -> [f32; 4],
    mut tail_519550: impl FnMut() -> i32,
) -> Sub519890Result {
    let (v11, v12) = layout_519740();
    let mut ops = Vec::new();
    if dword_7c3d5c == 0 || dword_7c4bec == 1 {
        ops.push(Sub519890Op::F60(v12));
        ops.push(Sub519890Op::FF0(v12));
    } else {
        let v13 = v11.wrapping_mul(8) / 16;
        ops.push(Sub519890Op::FF0(v13));
        ops.push(Sub519890Op::F60(v12));
    }
    let dword_8539cc = dword_7c3d54 + 2;
    for _ in 0..4 {
        ops.push(Sub519890Op::F60(v12));
        ops.push(Sub519890Op::FF0(v12 / 2));
    }
    let rect = rect_4cef10(4, dword_7c3d6c);
    let x0 = rect[0] as i32;
    let x2 = rect[2] as i32;
    let rect_w = x2 - x0 + 1;
    ops.push(Sub519890Op::F60((v12 / 4) as i32));
    ops.push(Sub519890Op::FF0(rect_w));
    ops.push(Sub519890Op::F60(480));
    ops.push(Sub519890Op::FF0(480));
    let tail = tail_519550();
    Sub519890Result {
        ops,
        dword_8539cc,
        rect_w,
        rect_h: 480,
        tail,
    }
}

// ---------------------------------------------------------------------------
// 0x004CA730: ground-point rows and yaw
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4ca730Input {
    /// The 3x3 matrix at `a1[5..14]` (row major).
    pub matrix: [[f32; 3]; 3],
    /// Selector vector at `unk_5BA2E4..5BA2EC`; retail data is `[0,0,1]`.
    pub selector: [f32; 3],
    /// Base vector at `unk_5BA2D8..5BA2E0`; retail data is `[0,1,0]`.
    pub base: [f32; 3],
    pub a2: f32,
    pub a3: f32,
    pub out_init: [f32; 9],
    pub unk_7c54a8: [f32; 3],
    pub flt_7c8518: f32,
    pub flt_5995a7: f32,
    pub flt_5995ab: f32,
    pub flt_7c857c: f32,
}

/// Complete port of `sub_4CA730` (`0x004CA730`).
///
/// The first three outputs are the selector dot each matrix column; the
/// middle y entry is immediately zeroed (`a4[1]=0.0`).  After the
/// `sub_547090`/`sub_547250` callbacks and `*a5 = v6 + 0.5 + flt_7C857C`,
/// `sub_4E99D0` runs and `sub_547070` receives the six-float difference of
/// `unk_7C54A8..B0` and the base vector from the current outputs.  Then the
/// outputs are scaled by `flt_7C8518`, rows 3..5 become `base*a3`, rows
/// 6..8 are the caller's scissor/row buffer scaled by
/// `flt_7C8518*flt_5995A7*flt_5995AB`, both 3-float rows add the first row,
/// and `a2` is added to entries 1, 4 and 7.  Return value is 1.
#[allow(clippy::too_many_arguments)]
pub fn sub_4ca730_upgrade(
    input: &Sub4ca730Input,
    mut on_547090: impl FnMut([f32; 9]),
    mut on_547250: impl FnMut(f32, f32),
    mut on_4e99d0: impl FnMut(&[f32; 9]),
    mut on_547070: impl FnMut([f32; 6]),
) -> (i32, [f32; 9], f32) {
    let dot_col = |col: usize| {
        input.selector[0] * input.matrix[0][col]
            + input.selector[1] * input.matrix[1][col]
            + input.selector[2] * input.matrix[2][col]
    };
    let v5 = dot_col(1);
    let v6 = dot_col(2);
    let mut out = input.out_init;
    out[0] = dot_col(0);
    out[1] = v5;
    out[2] = v6;
    out[1] = 0.0;
    on_547090(out);
    on_547250(out[0], out[2]);
    let yaw_out = v6 + 0.5 + input.flt_7c857c;
    on_4e99d0(&out);
    let diff = [
        input.unk_7c54a8[0] - out[0],
        input.unk_7c54a8[1] - out[1],
        input.unk_7c54a8[2] - out[2],
        input.base[0] - out[0],
        input.base[1] - out[1],
        input.base[2] - out[2],
    ];
    on_547070(diff);
    let v27 = input.flt_7c8518 * input.flt_5995a7 * input.flt_5995ab;
    for value in &mut out[0..3] {
        *value *= input.flt_7c8518;
    }
    for i in 0..3 {
        out[3 + i] = input.base[i] * input.a3;
        out[6 + i] *= v27;
    }
    for i in 0..3 {
        out[3 + i] += out[i];
        out[6 + i] += out[i];
    }
    out[1] += input.a2;
    out[4] += input.a2;
    out[7] += input.a2;
    (1, out, yaw_out)
}

// ---------------------------------------------------------------------------
// 0x00445C30: per-racer draw tuple gather
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub445c30Racer {
    pub flag504: u8,
    pub field1408: i32,
    pub field1420: i32,
    pub field1424: i32,
    pub field1428: i32,
    pub field1432: i32,
    pub field1436: i32,
    pub field1440: i32,
    pub field1444: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub445c30Value {
    Field1408(i32),
    Fixed448520,
    Field1420(i32),
    Field1424(i32),
    Field1428(i32),
    Field1432(i32),
    Field1440(i32),
    Field1444(i32),
    Fixed4c1570,
    Field1436(i32),
    PerRacer(usize),
}

/// Complete port of `sub_445C30` (`0x00445C30`).
///
/// `live_this` is the unchanged `ECX` passed by `__thiscall` to every
/// `sub_5193E0(this, value)` call; `gate_4c14e0` is evaluated once per racer
/// after `+1444` and before `+1436`.  `on_445350` receives `(racer_index)` for
/// the tail call `sub_445350(racer_ptr, i)`.  The return is the loop index at
/// `i >= dword_661A60`, i.e. the number of racers (as an `int`).
pub fn sub_445c30_upgrade(
    racers: &[Sub445c30Racer],
    live_this: i32,
    mut gate_4c14e0: impl FnMut() -> bool,
    mut on_5193e0: impl FnMut(i32, Sub445c30Value),
    mut on_445350: impl FnMut(usize),
) -> i32 {
    for (i, r) in racers.iter().enumerate() {
        on_5193e0(live_this, Sub445c30Value::Field1408(r.field1408));
        on_5193e0(live_this, Sub445c30Value::Fixed448520);
        if r.flag504 & 1 != 0 {
            on_5193e0(live_this, Sub445c30Value::Field1420(r.field1420));
        }
        on_5193e0(live_this, Sub445c30Value::Field1424(r.field1424));
        on_5193e0(live_this, Sub445c30Value::Field1428(r.field1428));
        on_5193e0(live_this, Sub445c30Value::Field1432(r.field1432));
        on_5193e0(live_this, Sub445c30Value::Field1440(r.field1440));
        on_5193e0(live_this, Sub445c30Value::Field1444(r.field1444));
        if gate_4c14e0() {
            on_5193e0(live_this, Sub445c30Value::Fixed4c1570);
        }
        on_5193e0(live_this, Sub445c30Value::Field1436(r.field1436));
        on_5193e0(live_this, Sub445c30Value::PerRacer(i));
        on_445350(i);
    }
    racers.len() as i32
}

// ---------------------------------------------------------------------------
// 0x0044D7E0: wheel smoke and flame trail
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub44d7e0Emit {
    Small { pos: [f32; 3] },
    Large { pos: [f32; 3] },
    Flame { pos: [f32; 3], field1404: f32 },
}

fn sub_44d7e0_position(emitter: [f32; 3], basis: &[f32; 9], pos: [f32; 3]) -> [f32; 3] {
    [
        pos[0] + emitter[0] * basis[0] + emitter[1] * basis[3] + emitter[2] * basis[6],
        pos[1] + emitter[0] * basis[1] + emitter[1] * basis[4] + emitter[2] * basis[7],
        pos[2] + emitter[0] * basis[2] + emitter[1] * basis[5] + emitter[2] * basis[8],
    ]
}

/// Complete port of `sub_44D7E0` (`0x0044D7E0`).
///
/// The outer guard is `*(a1+2316) != 0` (`active`).  A positive counter is
/// pre-incremented.  Non-zero counter gates the smoke path: when
/// `table20 <= 0x31` it calls `sub_473450()` and arms the emission only if
/// `sub_472B90() == 0`; the counter `<= 64` selects `sub_527E80` (Small),
/// larger selects `sub_528090` (Large).  The flame path is independent:
/// `dword_7C4CD4 <= 1 && field1404 > 0.5`; the 0.5 threshold is the f64
/// constant at `0x59339D`.  Finally, `counter != 0 && word420 == 0 &&
/// speed_bits >= 0x3F000000 && |field88| < 0.2 && |field96| < 0.2` resets
/// the counter (`0x5933A5` is the f64 0.2).  The function returns no value.
#[allow(clippy::too_many_arguments)]
pub fn sub_44d7e0_upgrade(
    active: bool,
    counter: &mut i32,
    table20: i32,
    mut on_473450: impl FnMut(),
    mut probe_472b90: impl FnMut() -> i32,
    emitter: [f32; 3],
    basis: &[f32; 9],
    pos: [f32; 3],
    dword_7c4cd4: u32,
    field1404: f32,
    word420: u16,
    speed: f32,
    field88: f32,
    field96: f32,
    mut emit: impl FnMut(Sub44d7e0Emit),
) {
    if !active {
        return;
    }
    if *counter > 0 {
        *counter = counter.wrapping_add(1);
    }
    if *counter != 0 {
        let mut should_emit = true;
        if table20 <= 0x31 {
            on_473450();
            should_emit = probe_472b90() == 0;
        }
        if should_emit {
            let p = sub_44d7e0_position(emitter, basis, pos);
            if *counter <= 64 {
                emit(Sub44d7e0Emit::Small { pos: p });
            } else {
                emit(Sub44d7e0Emit::Large { pos: p });
            }
        }
    }
    if dword_7c4cd4 <= 1 && field1404 > 0.5 {
        let p = sub_44d7e0_position(emitter, basis, pos);
        emit(Sub44d7e0Emit::Flame { pos: p, field1404 });
    }
    if *counter != 0
        && word420 == 0
        && (speed.to_bits() as i32) >= 0x3F00_0000
        && (field88 as f64).abs() < 0.2
        && (field96 as f64).abs() < 0.2
    {
        *counter = 0;
    }
}

// ---------------------------------------------------------------------------
// 0x004F4590: track setup row copy, basis normalization and correction
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4f4590Row {
    pub pos: [f32; 3],
    pub basis: [f32; 9],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f4590State {
    pub rows: [[f32; 3]; 3],
    pub pos: [f32; 3],
    pub copied_pos: [f32; 3],
    pub orientation: [f32; 3],
    pub field54: f32,
    pub field55: f32,
    pub field61: i32,
    pub field104: f32,
    pub field117: i32,
    pub field118: i32,
    pub unknown_f8: [u8; 12],
}

/// Complete port of `sub_4F4590` (`0x004F4590`).
///
/// Disassembly `0x4F45BF..0x4F470B` fixes the previously missing row order:
/// `v15[41..43]` is row `+36..+44` (`basis[6..9]`), `v15[44..46]` is
/// `+12..+20` (`basis[0..3]`) and `v15[47..49]` is `+24..+32`
/// (`basis[3..6]`).  Each of these three vectors is passed to `sub_4E9C80`;
/// `sub_546FE0` then transposes the triplet into a stack buffer and the three
/// `sub_5470C0` dots use `a4` (the `EBX` pointer) against its three rows.
/// `a4[0]` is stored to `a1[104]`, `pos = row.pos + dots`, the helpers
/// `sub_4F4310/sub_4F3D60/sub_4F43F0/v15/sub_4F44C0/v15` run in that exact
/// order (the last two receive `a3`), orientation becomes `(0,1,0)`,
/// `field54=row.pos.y`, `sub_4F3FC0` supplies `v7` which is stored to
/// `field55`, subtracted from `pos.y`, then cleared.  The return is
/// `field117 & 0x1F` after copying `field117` to `field118`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4f4590_upgrade(
    state: &mut Sub4f4590State,
    row: &Sub4f4590Row,
    a2: i32,
    a3: i32,
    a4: [f32; 3],
    field78: i32,
    object_byte8: u8,
    mut on_439350: impl FnMut(i32, &mut [u8; 12]),
    mut on_4e9c80: impl FnMut(usize, &mut [f32; 3]),
    mut on_helper: impl FnMut(u32, i32),
    mut on_4f3fc0: impl FnMut(&Sub4f4590State) -> f32,
) -> i32 {
    let mut f8 = [0u8; 12];
    on_439350(a2, &mut f8);
    state.unknown_f8 = f8;
    state.field61 = a2;
    let b = &row.basis;
    state.rows = [[b[6], b[7], b[8]], [b[0], b[1], b[2]], [b[3], b[4], b[5]]];
    for i in 0..3 {
        on_4e9c80(i, &mut state.rows[i]);
    }
    let mut transposed = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            transposed[i][j] = state.rows[j][i];
        }
    }
    state.field104 = a4[0];
    let dot_row =
        |k: usize| a4[0] * transposed[k][0] + a4[1] * transposed[k][1] + a4[2] * transposed[k][2];
    let v11 = dot_row(0);
    let v12 = dot_row(1);
    let v13 = dot_row(2);
    state.pos = [row.pos[0] + v11, row.pos[1] + v12, row.pos[2] + v13];
    state.copied_pos = state.pos;
    on_helper(0x004F_4310, 0);
    on_helper(0x004F_3D60, 0);
    on_helper(0x004F_43F0, a3);
    on_helper(0x004F_44C0, a3);
    state.orientation = [0.0, 1.0, 0.0];
    state.field54 = row.pos[1];
    let v7 = on_4f3fc0(state);
    state.field55 = v7;
    state.pos[1] -= v7;
    state.field55 = 0.0;
    let v8 = if field78 != 0 { object_byte8 as i32 } else { 1 };
    state.field117 = v8;
    let result = v8 & 0x1F;
    state.field118 = result;
    result
}

// ---------------------------------------------------------------------------
// 0x0044E380: name-tag transform and 'S' hook gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub44e380Input<'a> {
    pub flags504: u8,
    pub field1772: i32,
    pub dword_7c4cf8: bool,
    pub pos: [f32; 3],
    pub basis: [f32; 9],
    pub field2668: f32,
    pub field2672: f32,
    /// Bytes at `a1 + 2676 + i`; zero means not disabled.
    pub per_racer_disabled: &'a [bool],
    /// Type byte at `*(a1+2584) + i*64 + 2600`.
    pub per_racer_types: &'a [u8],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub44e380State {
    pub tag_pos: [f32; 3],
    pub tag_basis: [f32; 9],
    pub scales: [f32; 3],
    pub extra: [f32; 2],
    pub field1900: i32,
    pub field1904: i32,
    pub local: [f32; 3],
    pub hook: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub44e380Outcome {
    Skipped(i32),
    Done {
        state: Sub44e380State,
        return_value: i32,
    },
}

/// Complete port of `sub_44E380` (`0x0044E380`).
///
/// The 36-byte basis copied from `a1+52` is first transformed by
/// `sub_547340(v14, a1+1776)` and then transposed by `sub_546FE0` into
/// `a1+1812`.  The three local components use the negated tag position
/// against rows of the *transposed* matrix: `local[j] = neg · row_j(basis)`
/// (the earlier partial version multiplied columns).  Scale constants are
/// `1080033280/1097859072/1106247680` = 3.5/15/30, extra is `(field2668,
/// field2672)`, 1900=0 and 1904=1.  The 'S' hook scan requires the per-racer
/// disabled byte to be zero and the type byte to equal 83; it sets the hook
/// pointer and returns the racer count, whereas no 'S' clears pointer 1892
/// and returns the object pointer unchanged.
pub fn sub_44e380_upgrade(
    input: &Sub44e380Input<'_>,
    object_id: i32,
    v14: f32,
    mut on_547340: impl FnMut(f32, &mut [f32; 9]),
) -> Sub44e380Outcome {
    if input.flags504 & 0x20 == 0 || input.field1772 == 0 || !input.dword_7c4cf8 {
        return Sub44e380Outcome::Skipped(object_id);
    }
    let tag_pos = [
        input.pos[0] + input.basis[3],
        input.pos[1] + input.basis[4],
        input.pos[2] + input.basis[5],
    ];
    let mut tag_basis = input.basis;
    on_547340(v14, &mut tag_basis);
    let mut transposed = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            transposed[r * 3 + c] = tag_basis[c * 3 + r];
        }
    }
    let neg = [-tag_pos[0], -tag_pos[1], -tag_pos[2]];
    let local = [
        neg[0] * transposed[0] + neg[1] * transposed[3] + neg[2] * transposed[6],
        neg[0] * transposed[1] + neg[1] * transposed[4] + neg[2] * transposed[7],
        neg[0] * transposed[2] + neg[1] * transposed[5] + neg[2] * transposed[8],
    ];
    let n = input
        .per_racer_types
        .len()
        .min(input.per_racer_disabled.len());
    let hook = (0..n).any(|i| !input.per_racer_disabled[i] && input.per_racer_types[i] == b'S');
    let state = Sub44e380State {
        tag_pos,
        tag_basis,
        scales: [3.5, 15.0, 30.0],
        extra: [input.field2668, input.field2672],
        field1900: 0,
        field1904: 1,
        local,
        hook,
    };
    let return_value = if hook {
        input.per_racer_types.len() as i32
    } else {
        object_id
    };
    Sub44e380Outcome::Done {
        state,
        return_value,
    }
}

// ---------------------------------------------------------------------------
// 0x004481B0: grid circle table initialization
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4481b0Table {
    Off5b0528,
    Off5b0538,
    Off5b0590,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4481b0Circle {
    pub sin_x: f32,
    pub cos_z: f32,
    pub plane: i32,
    pub sin_x_hi: f32,
    pub cos_z_hi: f32,
    pub ext_x: f32,
    pub ext_y: f32,
    pub ext_z: f32,
    pub w: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4481b0Result {
    pub a1: i32,
    pub flt_6760c8: f32,
    pub dword_6760cc: i32,
    pub flt_6760c4: f32,
    pub callback_447980: u32,
    pub selected_table: Sub4481b0Table,
    pub dword_6760f8: i32,
    pub dword_6760f4: i32,
    pub weight_calls: Vec<(i32, i32)>,
    pub cleared_table: [[i32; 2]; 24],
    pub circles: Vec<Sub4481b0Circle>,
    pub return_value: i32,
}

/// Complete port of `sub_4481B0` (`0x004481B0`).
///
/// Constants from the image: `flt_5B0518=0.25`, `flt_5B0508=1.5`,
/// `flt_593105=0x3BAAAAAB` (1/192), `flt_593109=3.5`, `flt_59310D=3.0`,
/// `flt_593111=0.125`.  Six `sub_54CF60` draws feed `sub_534AD0`: five with
/// weight 7 and the last with weight 3 when `dword_8287C0 & 1` else 7.  The
/// 24-entry table becomes `(-13684865, 0)`.  The 192 circles call
/// `sin_turns,cos_turns,sin_turns,cos_turns` per step (the decompiler names
/// `sub_5471C0=sin`, `sub_5471E0=cos`), with low scales 3.5 and high 3.0,
/// extent `(i % 8) * 0.125` in x and y, 0 in z and w=1.  The final `i` before
/// the post-increment is returned, i.e. 191.
#[allow(clippy::too_many_arguments)]
pub fn sub_4481b0_upgrade(
    a1: i32,
    a2: u32,
    dword_9e6d54: i32,
    dword_8287c0: u32,
    mut draw_54cf60: impl FnMut() -> i32,
    mut weight_534ad0: impl FnMut(i32, i32),
    mut select_table: impl FnMut(Sub4481b0Table),
    mut sin_turns: impl FnMut(f32) -> f32,
    mut cos_turns: impl FnMut(f32) -> f32,
) -> Sub4481b0Result {
    let selected_table = if a2 == 0 {
        Sub4481b0Table::Off5b0528
    } else if a2 <= 1 {
        Sub4481b0Table::Off5b0538
    } else if a2 == 2 {
        Sub4481b0Table::Off5b0590
    } else {
        Sub4481b0Table::Off5b0528
    };
    select_table(selected_table);
    let mut weight_calls = Vec::with_capacity(6);
    for _ in 0..5 {
        let value = draw_54cf60();
        weight_calls.push((7, value));
        weight_534ad0(7, value);
    }
    let value = draw_54cf60();
    let last_weight = if dword_8287c0 & 1 != 0 { 3 } else { 7 };
    weight_calls.push((last_weight, value));
    weight_534ad0(last_weight, value);
    let cleared_table = [[-13684865, 0]; 24];
    let mut circles = Vec::with_capacity(192);
    let mut angle = 0.0f32;
    let mut return_value = 0i32;
    for i in 0..192usize {
        let s = sin_turns(angle);
        let c = cos_turns(angle);
        let s_hi = sin_turns(angle);
        let c_hi = cos_turns(angle);
        let ext = (i % 8) as f32 * 0.125;
        circles.push(Sub4481b0Circle {
            sin_x: -s * 3.5,
            cos_z: c * 3.5,
            plane: 0,
            sin_x_hi: -s_hi * 3.0,
            cos_z_hi: c_hi * 3.0,
            ext_x: ext,
            ext_y: ext,
            ext_z: 0.0,
            w: 1.0,
        });
        return_value = i as i32;
        angle += f32::from_bits(0x3BAA_AAAB);
    }
    Sub4481b0Result {
        a1,
        flt_6760c8: 0.25,
        dword_6760cc: 0,
        flt_6760c4: 1.5,
        callback_447980: 0x0044_7980,
        selected_table,
        dword_6760f8: 0,
        dword_6760f4: dword_9e6d54,
        weight_calls,
        cleared_table,
        circles,
        return_value,
    }
}

// ---------------------------------------------------------------------------
// 0x0043E5D0: wheel pose composition
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub43e5d0Input {
    pub parent_pos: [f32; 3],
    pub basis: [f32; 9],
    pub z_offset: f32,
    pub steer: f32,
    pub scale240: f32,
    pub pitch_scale: f32,
    pub mode: i32,
}

/// Complete port of `sub_43E5D0` (`0x0043E5D0`).
///
/// Disassembly `0x43E635..0x43E75A` supplies the real constants:
/// `dbl_592A7A=0.85`, `flt_592A82=-1.0`, `flt_592A86=0.5`, plus
/// `v2=min(z*0.85, z-1.0)`.  Mode 1 negates `v2`, mode 3 uses
/// `steer*0.5`, mode 2 uses `-steer*0.5`, and the basis transform writes the
/// computed position at `a1+20`.  `sub_43A8A0` (mode 1), `sub_43A960`
/// (mode 3) and `sub_43A930` (mode 2) receive `EAX=&obj4->basis (a1+0x34)`
/// and `EDX=&a1+0x2C`; the default copies the source basis.  The optional
/// `f64` is the helper's x87 return (None for the copy path).
pub fn sub_43e5d0_upgrade(
    input: &Sub43e5d0Input,
    mut basis_for_mode: impl FnMut(i32, [f32; 9]) -> ([f32; 9], f64),
) -> ([f32; 3], [f32; 9], Option<f64>) {
    let v8 = input.scale240 * input.pitch_scale;
    let v9 = (input.z_offset as f64 * 0.85) as f32;
    let v1 = input.z_offset + (-1.0f32);
    let v2 = if v9 > v1 { v1 } else { v9 };
    let v10 = if input.mode == 1 { -v2 } else { v2 };
    let v7 = match input.mode {
        3 => input.steer * 0.5,
        2 => (-input.steer) * 0.5,
        _ => 0.0,
    };
    let b = &input.basis;
    let v11 = v7 * b[0] + v8 * b[3] + v10 * b[6];
    let v12 = v7 * b[1] + v8 * b[4] + v10 * b[7];
    let v13 = v7 * b[2] + v8 * b[5] + v10 * b[8];
    let pos = [
        input.parent_pos[0] + v11,
        input.parent_pos[1] + v12,
        input.parent_pos[2] + v13,
    ];
    match input.mode {
        1 | 2 | 3 => {
            let (basis, ret) = basis_for_mode(input.mode, input.basis);
            (pos, basis, Some(ret))
        }
        _ => (pos, input.basis, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::f64::consts::TAU;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1.0e-4 * b.abs().max(1.0), "{a} != {b}");
    }

    fn test_window() -> Upgrade5ClipWindow {
        Upgrade5ClipWindow {
            x_lo: -1.0,
            x_hi: 1.0,
            y_lo: -1.0,
            y_hi: 1.0,
            w_limit: 1.0,
        }
    }

    #[test]
    fn sub_537530_upgrade_scaled_and_unscaled_paths() {
        let mut x_calls = Vec::new();
        let mut y_calls = Vec::new();
        let mut hooks = Vec::new();
        let (ret, points, flags) = sub_537530_upgrade(
            true,
            [(0, 0), (-5, 0), (0, 150)],
            [7, 8, 9],
            test_window(),
            |x| {
                x_calls.push(x);
                x
            },
            |y| {
                y_calls.push(y);
                y
            },
            |a, b| hooks.push((a, b)),
            |submitted| {
                assert_eq!(submitted[0].key, 7);
                assert_eq!(submitted[1].key, 8);
                assert_eq!(submitted[2].key, 9);
                assert_eq!(submitted[0].field8.to_bits(), 0x3780_0080);
                assert_eq!(submitted[0].w.to_bits(), 0x3F7F_FF00);
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(flags, [0, 1, 4]);
        assert_eq!(x_calls, vec![0, -5, 0]);
        assert_eq!(y_calls, vec![0, 0, 150]);
        assert_eq!(hooks, vec![(1, 0)]);
        assert_eq!(points[1].x, -5.0);
        assert_eq!(points[2].y, 150.0);

        let (ret, points, flags) = sub_537530_upgrade(
            false,
            [(10, 20), (30, 40), (50, 60)],
            [1, 2, 3],
            test_window(),
            |_| panic!("unscaled path must not call sub_49DDA0"),
            |_| panic!("unscaled path must not call sub_49DDF0"),
            |a, b| assert_eq!((a, b), (1, 0)),
            |submitted| {
                assert_eq!(submitted[0].field8.to_bits(), 0x3F7F_FF00);
                assert_eq!(submitted[0].w.to_bits(), 0x3780_0000);
                -2
            },
        );
        assert_eq!(ret, -2);
        // The unscaled weight pair is (0.99998474, 1/65536), so these
        // already-integer points pass the w test and clip on x/y instead.
        assert_eq!(flags, [6, 6, 6]);
        assert_eq!(points[0].x, 10.0);
        assert_eq!(points[0].y, 20.0);
        assert_eq!(points[2].x, 50.0);

        let win = Upgrade5ClipWindow {
            w_limit: 1.0,
            ..test_window()
        };
        assert_eq!(upgrade5_classify(0.0, 0.0, 1.0, win), 16);
        assert_eq!(upgrade5_classify(0.0, 0.0, 0.999_984_74, win), 0);
        // The signed-bit test flags every negative coordinate; the x_lo
        // threshold only widens the positive-side comparison range.
        assert_eq!(upgrade5_classify(-1.0, 0.0, 0.5, win), 1);
        assert_eq!(upgrade5_classify(0.0, 0.0, 0.5, win), 0);
        assert_eq!(upgrade5_classify(1.0, 0.0, 0.5, win), 0);
        assert_eq!(upgrade5_classify(1.01, 0.0, 0.5, win), 2);
    }

    #[test]
    fn sub_536d50_upgrade_patterns_and_submit_order() {
        let mut state = Sub536D50State::default();
        let mut submit = Vec::new();
        let mut hooks = Vec::new();
        let ret = sub_536d50_upgrade(
            &mut state,
            3,
            0,
            2,
            0,
            2,
            true,
            true,
            false,
            77,
            0.999_984_74,
            0.5,
            test_window(),
            |a, b| hooks.push((a, b)),
            |points| {
                submit = points.to_vec();
                9
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(hooks, vec![(1, 3)]);
        assert_eq!(state.points[0].x, 0.0);
        assert_eq!(state.points[1].x, 2.0);
        assert_eq!(state.points[2].y, 2.0);
        assert_eq!(state.points[3].x, 0.0);
        assert_eq!(state.flags, [0, 2, 6, 4]);
        assert_eq!(state.points[0].key, 77);
        assert_eq!(state.points[0].field8, 0.999_984_74);
        assert_eq!(state.points[0].w, 0.5);
        assert_eq!(
            submit.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
            vec![(0.0, 0.0), (2.0, 0.0), (0.0, 2.0), (2.0, 2.0)]
        );
        // The +24/+28 fields are reset after the submit callback.
        assert_eq!(state.field24, [0.0, 1.0, 1.0, 0.0]);
        assert_eq!(state.field28, [0.0, 0.0, 1.0, 1.0]);

        let ret = sub_536d50_upgrade(
            &mut state,
            1,
            0,
            2,
            0,
            2,
            false,
            false,
            true,
            88,
            0.999_984_74,
            0.5,
            test_window(),
            |a, b| assert_eq!((a, b), (1, 1)),
            |points| {
                assert_eq!((points[0].x, points[0].y), (2.0, 0.0));
                assert_eq!((points[1].x, points[1].y), (2.0, 2.0));
                assert_eq!((points[2].x, points[2].y), (0.0, 0.0));
                assert_eq!((points[3].x, points[3].y), (0.0, 2.0));
                123
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(state.flags, [2, 6, 4, 0]);
        assert_eq!(state.points[3].key, 88);
        // a6/a7 were false, so the previous values survive until the final reset.
        assert_eq!(state.field24, [0.0, 1.0, 1.0, 0.0]);
        assert_eq!(state.field28, [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn sub_452da0_upgrade_full_rows_table_score_and_a5() {
        let mut load_calls = 0;
        let mut resolved_index = None;
        let mut out_index = -7;
        let mut cells = [[0i32; 8]; 3];
        cells[0] = [0, 3, -1, 0, 0, 0, 0, 0];
        cells[1] = [1, 0, -1, 0, 0, 0, 0, 0];
        cells[2] = [-1; 8];
        let out = sub_452da0_upgrade(
            || {
                load_calls += 1;
                true
            },
            4,
            1,
            |idx| {
                resolved_index = Some(idx);
                Some(Sub452Da0Record {
                    mode: 2,
                    row_count: 3,
                    max_col: 2,
                })
            },
            true,
            &cells,
            -1,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .unwrap();
        assert_eq!(load_calls, 1);
        assert_eq!(resolved_index, Some(1));
        assert_eq!(out_index, 2);
        assert_eq!(out[0], (1, 0));
        assert_eq!(out[1], (1, 1));
        assert_eq!(out[2], (0, 0));
        assert_eq!(out[3], (0, 0));

        // a5 is a row offset, not another bound against row_count: a5=4
        // still visits rows only until the -1 sentinel.
        let mut out_index = -7;
        let out = sub_452da0_upgrade(
            || true,
            4,
            0,
            |_| {
                Some(Sub452Da0Record {
                    mode: 2,
                    row_count: 3,
                    max_col: 2,
                })
            },
            true,
            &cells,
            4,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .unwrap();
        assert_eq!(out[0], (1, 0));
        assert_eq!(out[1], (1, 1));
        assert_eq!(out[2], (0, 0));
        assert_eq!(out_index, 2);

        // mode != 2 adds sign-extended score_table[cell + 1].
        let mut score_cells = [[-1i32; 8]; 1];
        score_cells[0] = [8, 0, 3, -1, 0, 0, 0, 0];
        let out = sub_452da0_upgrade(
            || true,
            1,
            0,
            |_| {
                Some(Sub452Da0Record {
                    mode: 1,
                    row_count: 1,
                    max_col: 2,
                })
            },
            true,
            &score_cells,
            0,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .unwrap();
        assert_eq!(out[0], (10, 0));
        assert_eq!(out[1], (30, 1));
        assert_eq!(out[2], (16, 2));
        let custom = [0i16, -3];
        let mut one = [[-1i32; 8]; 1];
        one[0][0] = 0;
        let out = sub_452da0_upgrade(
            || true,
            1,
            0,
            |_| {
                Some(Sub452Da0Record {
                    mode: 1,
                    row_count: 1,
                    max_col: 0,
                })
            },
            true,
            &one,
            0,
            &custom,
            &mut out_index,
        )
        .unwrap();
        assert_eq!(out[0], (-3, 0));

        // Early exits: failed table load, out-of-range index, failed record
        // resolution and the first-cell -1 guard.
        let mut resolve_calls = 0;
        assert!(sub_452da0_upgrade(
            || false,
            4,
            0,
            |_| {
                resolve_calls += 1;
                None
            },
            true,
            &cells,
            -1,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .is_none());
        assert_eq!(resolve_calls, 0);
        assert!(sub_452da0_upgrade(
            || true,
            4,
            4,
            |_| {
                resolve_calls += 1;
                None
            },
            true,
            &cells,
            -1,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .is_none());
        assert_eq!(resolve_calls, 0);
        assert!(sub_452da0_upgrade(
            || true,
            4,
            0,
            |_| None,
            true,
            &cells,
            -1,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .is_none());
        assert!(sub_452da0_upgrade(
            || true,
            4,
            0,
            |_| {
                Some(Sub452Da0Record {
                    mode: 2,
                    row_count: 3,
                    max_col: 2,
                })
            },
            false,
            &cells,
            -1,
            &SUB_452DA0_SCORE_TABLE,
            &mut out_index,
        )
        .is_none());
    }

    #[test]
    fn sub_5133e0_upgrade_already_tick_and_precedence() {
        let mut entries = [
            Sub5133e0Entry {
                field420: 0x21,
                field2348: 5,
                field492: 1,
                forced: 12,
                field504: 1,
                field684: 3,
            },
            Sub5133e0Entry {
                forced: 15,
                ..Default::default()
            },
            Sub5133e0Entry {
                field492: 1,
                ..Default::default()
            },
            Sub5133e0Entry {
                field504: 1,
                field684: 3,
                ..Default::default()
            },
            Sub5133e0Entry {
                field420: 0x21,
                ..Default::default()
            },
            Sub5133e0Entry {
                field2348: 1,
                ..Default::default()
            },
            Sub5133e0Entry::default(),
        ];
        let mut buckets = [[0i32; 16]; 299];
        buckets[2][0] = 20;
        let mut checks = 0;
        let ret = sub_5133e0_upgrade(240, 0, false, &mut entries, &mut buckets, |bit| {
            checks += 1;
            bit == 1
        });
        assert_eq!(ret, 2);
        assert_eq!(buckets[2][0], 20);
        assert_eq!(buckets[2][1], 15);
        assert_eq!(entries[1].forced, 0);
        assert_eq!(buckets[2][2], 9);
        assert_eq!(buckets[2][3], 11);
        // Step 8 fires before 7 and 6, so both lower conditions yield code 8.
        assert_eq!(buckets[2][4], 8);
        assert_eq!(buckets[2][5], 8);
        assert_eq!(buckets[2][6], 8);
        assert_eq!(checks, 4);

        let mut frozen = [[0i32; 16]; 299];
        let before: Vec<_> = entries.to_vec();
        assert_eq!(
            sub_5133e0_upgrade(240, 0, true, &mut entries, &mut frozen, |_| panic!()),
            240
        );
        assert_eq!(entries.to_vec(), before);
        assert_eq!(frozen[2][0], 0);

        // Negative elapsed clamps to bucket 0; an out-of-range bucket is
        // returned and the entry scan is skipped.
        let mut single = [Sub5133e0Entry {
            forced: 9,
            ..Default::default()
        }];
        let mut zero = [[0i32; 16]; 299];
        assert_eq!(
            sub_5133e0_upgrade(10, 20, false, &mut single, &mut zero, |_| false),
            0
        );
        assert_eq!(zero[0][0], 9);
        assert_eq!(single[0].forced, 0);
        let mut high = [Sub5133e0Entry {
            forced: 11,
            ..Default::default()
        }];
        assert_eq!(
            sub_5133e0_upgrade(40_000, 0, false, &mut high, &mut zero, |_| false),
            333
        );
        assert_eq!(high[0].forced, 11);
    }

    #[test]
    fn sub_4518e0_upgrade_separate_first_and_next_cursor() {
        let mut next_calls = 0;
        let ret = sub_4518e0_upgrade(
            "beta",
            || Some("Alpha".to_string()),
            || {
                next_calls += 1;
                (next_calls == 1).then(|| "BETA".to_string())
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(next_calls, 1);

        let mut next_calls = 0;
        let ret = sub_4518e0_upgrade(
            "gamma",
            || Some("Alpha".to_string()),
            || {
                next_calls += 1;
                (next_calls == 1).then(|| "beta".to_string())
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(next_calls, 2);

        let mut next_calls = 0;
        assert_eq!(
            sub_4518e0_upgrade(
                "anything",
                || None,
                || {
                    next_calls += 1;
                    None
                }
            ),
            0
        );
        assert_eq!(next_calls, 0);
    }

    #[test]
    fn sub_451930_upgrade_accept_only_after_name_hit() {
        let mut next_calls = 0;
        let mut accepts = 0;
        let ret = sub_451930_upgrade(
            "beta",
            || Some("Alpha".to_string()),
            || {
                next_calls += 1;
                (next_calls == 1).then(|| "BETA".to_string())
            },
            || {
                accepts += 1;
                0
            },
        );
        assert_eq!(ret, 1);
        assert_eq!((next_calls, accepts), (1, 1));

        let mut next_calls = 0;
        let mut accepts = 0;
        let ret = sub_451930_upgrade(
            "beta",
            || Some("BETA".to_string()),
            || {
                next_calls += 1;
                None
            },
            || {
                accepts += 1;
                7
            },
        );
        assert_eq!(ret, 0);
        assert_eq!((next_calls, accepts), (1, 1));

        let mut next_calls = 0;
        assert_eq!(
            sub_451930_upgrade(
                "gamma",
                || Some("Alpha".to_string()),
                || {
                    next_calls += 1;
                    (next_calls == 1).then(|| "BETA".to_string())
                },
                || panic!("accept must be short-circuited for a mismatching name"),
            ),
            0
        );
        assert_eq!(next_calls, 2);
    }

    #[test]
    fn sub_443cd0_upgrade_load_arguments_and_change_order() {
        let mut version = 1;
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_443cd0_upgrade(
            &mut version,
            5,
            7,
            9,
            |slot, a1, a2, a3| {
                events
                    .borrow_mut()
                    .push(format!("load {slot} {a1} {a2} {a3}"));
                *slot = 2;
                99
            },
            |a2| {
                events.borrow_mut().push(format!("accept {a2}"));
                true
            },
            |old| events.borrow_mut().push(format!("release {old}")),
            |new| events.borrow_mut().push(format!("publish {new}")),
            |a2| events.borrow_mut().push(format!("change {a2}")),
        );
        assert_eq!(ret, 99);
        assert_eq!(version, 2);
        assert_eq!(
            *events.borrow(),
            vec![
                "load 1 5 7 9",
                "accept 7",
                "release 1",
                "publish 2",
                "change 7"
            ]
        );

        let mut version = 4;
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_443cd0_upgrade(
            &mut version,
            1,
            2,
            3,
            |_, _, _, _| 5,
            |_| panic!("unchanged version must not call accept"),
            |_| panic!("unchanged version must not release"),
            |_| panic!("unchanged version must not publish"),
            |_| panic!("unchanged version must not notify"),
        );
        assert_eq!(ret, 5);
        assert!(events.borrow().is_empty());

        let mut version = 10;
        let events = RefCell::new(Vec::<String>::new());
        let _ = sub_443cd0_upgrade(
            &mut version,
            1,
            4,
            3,
            |slot, _, _, _| {
                *slot = 11;
                1
            },
            |_| false,
            |_| panic!("accept=false must not release"),
            |new| events.borrow_mut().push(format!("publish {new}")),
            |a2| events.borrow_mut().push(format!("change {a2}")),
        );
        assert_eq!(*events.borrow(), vec!["publish 11", "change 4"]);
    }

    #[test]
    fn sub_4323f0_upgrade_three_offsets_and_pair_payload() {
        let rows = [
            Sub4323Row {
                field22: 5,
                field29: 6,
            },
            Sub4323Row {
                field22: 7,
                field29: 8,
            },
            Sub4323Row {
                field22: 9,
                field29: 10,
            },
        ];
        let mut calls = Vec::new();
        let ret = sub_4323f0_upgrade(2, &rows, |c| calls.push(c));
        assert_eq!(ret, 3);
        let mut expected = vec![Sub4323Call::Singleton];
        for (index, row) in rows.iter().enumerate() {
            for slot in 0..3 {
                expected.push(Sub4323Call::Object { index, slot });
            }
            expected.push(Sub4323Call::Pair {
                index,
                eax: row.field22,
                edx: row.field29,
            });
        }
        assert_eq!(calls, expected);

        let mut calls = Vec::new();
        assert_eq!(sub_4323f0_upgrade(-1, &[], |c| calls.push(c)), 0);
        assert_eq!(calls, vec![Sub4323Call::Singleton]);
    }

    #[test]
    fn sub_432560_upgrade_three_offsets_and_pair_payload() {
        let rows = [Sub4323Row {
            field22: 17,
            field29: 18,
        }];
        let mut calls = Vec::new();
        let ret = sub_432560_upgrade(0, &rows, |c| calls.push(c));
        assert_eq!(ret, 1);
        assert_eq!(
            calls,
            vec![
                Sub4323Call::Singleton,
                Sub4323Call::Object { index: 0, slot: 0 },
                Sub4323Call::Object { index: 0, slot: 1 },
                Sub4323Call::Object { index: 0, slot: 2 },
                Sub4323Call::Pair {
                    index: 0,
                    eax: 17,
                    edx: 18
                }
            ]
        );
        let mut calls = Vec::new();
        assert_eq!(sub_432560_upgrade(-5, &[], |c| calls.push(c)), 0);
        assert_eq!(calls, vec![Sub4323Call::Singleton]);
    }

    #[test]
    fn sub_4414e0_upgrade_dispatch_table_and_alt_object_path() {
        let mut state = 99;
        let event = RefCell::new(Vec::new());
        let ret = sub_4414e0_upgrade(
            1,
            2,
            Some(0x100),
            &mut state,
            false,
            0,
            false,
            1.5,
            2.5,
            |obj, a2| event.borrow_mut().push(format!("init {obj} {a2}")),
            |handler, a1, obj, st1, st0| {
                event
                    .borrow_mut()
                    .push(format!("handler {handler:x} {a1} {obj} {st1} {st0}"))
            },
            |_| panic!("no +56 field"),
            |_, _| panic!("not the alternative path"),
        );
        assert_eq!(ret, 0x100);
        assert_eq!(state, 0);
        assert_eq!(
            *event.borrow(),
            vec!["init 256 2", "handler 43e3b0 1 256 1.5 2.5"]
        );

        let mut state = 99;
        let event = RefCell::new(Vec::new());
        let ret = sub_4414e0_upgrade(
            8,
            1,
            Some(0x200),
            &mut state,
            false,
            0,
            true,
            3.25,
            4.5,
            |_, _| {},
            |handler, _, _, _, _| event.borrow_mut().push(format!("{handler:x}")),
            |obj| {
                event.borrow_mut().push(format!("audio {obj}"));
                0x55
            },
            |_, _| panic!(),
        );
        assert_eq!(ret, 0x55);
        assert_eq!(state, 0);
        assert_eq!(*event.borrow(), vec!["43fb50", "audio 512"]);

        let mut state = 7;
        let mut alt_args = None;
        let ret = sub_4414e0_upgrade(
            2,
            3,
            Some(0x300),
            &mut state,
            true,
            0,
            false,
            0.0,
            0.0,
            |_, _| panic!("alt path must not call sub_4411E0"),
            |_, _, _, _, _| panic!("alt path must not call a handler"),
            |_| panic!("alt path must not call sub_441250"),
            |a1, a2| {
                alt_args = Some((a1, a2));
                0xABC
            },
        );
        assert_eq!(ret, 0xABC);
        assert_eq!(alt_args, Some((2, 3)));
        assert_eq!(state, 0);

        // field4_present with byte6 != 0 takes the normal path.
        let mut state = 1;
        let mut init_calls = 0;
        let ret = sub_4414e0_upgrade(
            2,
            0,
            Some(0x400),
            &mut state,
            true,
            1,
            false,
            0.0,
            0.0,
            |_, _| init_calls += 1,
            |_, _, _, _, _| {},
            |_| panic!(),
            |_, _| panic!(),
        );
        assert_eq!(ret, 0x400);
        assert_eq!(init_calls, 1);

        let mut state = 99;
        let ret = sub_4414e0_upgrade(
            1,
            0,
            None,
            &mut state,
            false,
            0,
            false,
            0.0,
            0.0,
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_, _| panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(state, 99);

        for a1 in 0..=24u32 {
            let mut state = 99;
            let mut seen = Vec::new();
            let _ = sub_4414e0_upgrade(
                a1,
                0,
                Some(0x500),
                &mut state,
                false,
                0,
                false,
                0.0,
                0.0,
                |_, _| {},
                |handler, _, _, _, _| seen.push(handler),
                |_| 0x600,
                |_, _| 0,
            );
            assert_eq!(seen, {
                let expected = SUB_4414E0_HANDLERS[a1 as usize];
                if expected == 0 {
                    vec![]
                } else {
                    vec![expected]
                }
            });
        }
        let _ = SUB_4414E0_HANDLERS;
    }

    #[test]
    fn sub_47f730_upgrade_mask_ordinals_and_callback_writes() {
        let mut state = Sub47f730State::default();
        for (i, ctrl) in state.controllers.iter_mut().enumerate() {
            ctrl.present = matches!(i, 0 | 1 | 2 | 4);
            ctrl.byte8 = 0xC0;
            ctrl.byte89 = 0x11;
        }
        state.mask = 0b0101;
        state.values[0] = [100, 250];
        state.values[2] = [5, 5];
        let events = RefCell::new(Vec::<String>::new());
        let ret = sub_47f730_upgrade(
            &mut state,
            1,
            3,
            0,
            |i, edx| {
                events.borrow_mut().push(format!("840 {i} {edx:x}"));
                0x1000 + (i as i32) * 0x10 + (edx & 0xF) as i32
            },
            |i, axis, value| {
                events.borrow_mut().push(format!("770 {i} {axis} {value}"));
            },
        );
        assert!(ret != 0);
        let c = &state.controllers;
        assert_eq!(c[0].callback, 0x47F6A0);
        assert_eq!(c[0].byte8, 0x40);
        assert_eq!(c[0].word92, 0);
        assert_eq!(c[0].byte89, 1);
        assert_eq!(c[1].callback, 0x4BC880);
        assert_eq!(c[1].byte8, 0xC0);
        assert_eq!(c[1].byte89, 1);
        assert_eq!(c[2].callback, 0x47F6A0);
        assert_eq!(c[2].word92, 1);
        assert_eq!(c[4].callback, 0x4BC880);
        assert_eq!(c[3].callback, 0);
        assert_eq!(c[3].byte89, 0x11);
        let events = events.borrow();
        assert_eq!(
            *events,
            vec![
                "840 0 47f560",
                "840 0 0",
                "770 0 0 2.5",
                "770 0 1 1",
                "840 0 47f560",
                "840 1 0",
                "840 2 47f560",
                "840 2 0",
                "770 2 0 0.05",
                "770 2 1 0.05",
                "840 2 47f560",
                "840 4 0"
            ]
        );

        let mut fresh = Sub47f730State::default();
        fresh.controllers[0].present = true;
        fresh.controllers[0].byte89 = 0x11;
        fresh.mask = 1;
        let ret = sub_47f730_upgrade(
            &mut fresh,
            0,
            0,
            0,
            |_, _| panic!("a1==0 must skip every callback"),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(fresh.controllers[0].byte89, 0x11);

        let mut multi = Sub47f730State::default();
        multi.controllers[0].present = true;
        multi.controllers[0].byte89 = 0x11;
        multi.mask = 1;
        let _ = sub_47f730_upgrade(&mut multi, 1, 0, 1, |_, _| 0, |_, _, _| {});
        assert_eq!(multi.controllers[0].byte89, 0x11);
        assert_eq!(multi.controllers[0].callback, 0x47F6A0);
    }

    #[test]
    fn sub_487e40_upgrade_resolves_slots_and_returns_tail() {
        let values = [0x1234, -3, 70000, 255, -1, 32767, 0, 99];
        let present = [true, false, true, true, false, false, true, true];
        let mut resolved = Vec::new();
        let (ret, ids) = sub_487e40_upgrade(
            17,
            present,
            |slot| {
                resolved.push(slot);
                values[slot]
            },
            |table_index| {
                assert_eq!(table_index, 17);
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(resolved, vec![0, 2, 3, 6, 7]);
        assert_eq!(ids, [0x1234, -1, 70000u32 as i16, 255, -1, -1, 0, 99]);
        assert_eq!(ids[2], 4464);

        let (ret, ids) = sub_487e40_upgrade(
            0,
            [false; 8],
            |_| panic!("absent slots must not resolve"),
            |_| -7,
        );
        assert_eq!(ret, -7);
        assert_eq!(ids, [-1; 8]);
    }

    #[test]
    fn sub_525800_upgrade_register_mapping_resets_and_allocator() {
        let mut table = Sub525800Table {
            slots: vec![Sub525800Slot::default(); 3],
            last_pick: 7,
        };
        let reset_calls = RefCell::new(Vec::new());
        let mut alloc_args = None;
        let mut draws = [7u64, 7, 5].into_iter();
        let picked = sub_525800_upgrade(
            &mut table,
            0,
            11,
            625,
            51200,
            0x77,
            true,
            true,
            0xAA,
            0xBB,
            0x5CF0F8,
            || draws.next().unwrap(),
            |value, edx| reset_calls.borrow_mut().push((value, edx)),
            |bank, pick, density, edx_arg, parameter| {
                alloc_args = Some((bank, pick, density, edx_arg, parameter));
                424
            },
        );
        assert_eq!(picked, 5);
        assert_eq!(*reset_calls.borrow(), vec![(0xAA, 0), (0xBB, 0)]);
        assert_eq!(alloc_args, Some((0x5CF0F8, 5, 112, 0x77, 50)));
        assert_eq!(
            table.slots[0],
            Sub525800Slot {
                used: 1,
                voice: 11,
                allocation: 424
            }
        );
        assert_eq!(table.last_pick, 5);

        // An already-used slot returns the slot index without any callback.
        let again = sub_525800_upgrade(
            &mut table,
            0,
            22,
            0,
            0,
            0,
            true,
            true,
            0,
            0,
            0,
            || panic!("used slot must not draw"),
            |_, _| panic!("used slot must not reset"),
            |_, _, _, _, _| panic!("used slot must not allocate"),
        );
        assert_eq!(again, 0);
        assert_eq!(table.slots[0].voice, 11);

        // Slot != 0 suppresses both reset calls; -1 parameter truncates to 0.
        let mut alloc_args = None;
        let picked = sub_525800_upgrade(
            &mut table,
            1,
            12,
            0,
            -1,
            0x55,
            true,
            true,
            0xAA,
            0xBB,
            0,
            || 4,
            |_, _| panic!("slot 1 must not reset"),
            |bank, pick, density, edx_arg, parameter| {
                alloc_args = Some((bank, pick, density, edx_arg, parameter));
                1
            },
        );
        assert_eq!(picked, 4);
        assert_eq!(alloc_args, Some((0, 4, 127, 0x55, 0)));
        assert_eq!(table.slots[1].voice, 12);

        let mut table = Sub525800Table {
            slots: vec![Sub525800Slot::default(); 3],
            last_pick: 0,
        };
        let mut alloc_args = None;
        let picked = sub_525800_upgrade(
            &mut table,
            2,
            13,
            0,
            0x01FF_FFFF,
            0,
            false,
            false,
            0,
            0,
            0,
            || 1,
            |_, _| {},
            |bank, pick, density, edx_arg, parameter| {
                alloc_args = Some((bank, pick, density, edx_arg, parameter));
                7
            },
        );
        assert_eq!(picked, 1);
        assert_eq!(alloc_args, Some((0, 1, 127, 0, 127)));
    }

    #[test]
    fn sub_519890_upgrade_layout_rect_callback_and_tail_return() {
        let mut layout_calls = 0;
        let mut rect_args = None;
        let res = sub_519890_upgrade(
            0,
            0,
            || {
                layout_calls += 1;
                (640, 480)
            },
            100,
            9,
            |a, b| {
                rect_args = Some((a, b));
                [10.9, 20.2, 110.7, 40.5]
            },
            || 0x77,
        );
        assert_eq!(layout_calls, 1);
        assert_eq!(rect_args, Some((4, 9)));
        assert_eq!(res.dword_8539cc, 102);
        assert_eq!((res.rect_w, res.rect_h), (101, 480));
        assert_eq!(res.tail, 0x77);
        let mut expected = vec![Sub519890Op::F60(480), Sub519890Op::FF0(480)];
        for _ in 0..4 {
            expected.push(Sub519890Op::F60(480));
            expected.push(Sub519890Op::FF0(240));
        }
        expected.extend([
            Sub519890Op::F60(120),
            Sub519890Op::FF0(101),
            Sub519890Op::F60(480),
            Sub519890Op::FF0(480),
        ]);
        assert_eq!(res.ops, expected);

        let res = sub_519890_upgrade(
            1,
            1,
            || {
                layout_calls += 1;
                (641, 480)
            },
            7,
            0,
            |_, _| [0.0; 4],
            || -3,
        );
        assert_eq!(layout_calls, 2);
        assert_eq!(res.ops[0], Sub519890Op::F60(480));
        assert_eq!(res.ops[1], Sub519890Op::FF0(480));
        assert_eq!(res.tail, -3);

        let res = sub_519890_upgrade(1, 0, || (641, 480), 7, 0, |_, _| [0.0; 4], || 0);
        // The second parameter of layout is v12=480; v11=641 makes v13=320.
        assert_eq!(res.ops[0], Sub519890Op::FF0(320));
        assert_eq!(res.ops[1], Sub519890Op::F60(480));
        assert_eq!(res.rect_w, 1);
    }

    #[test]
    fn sub_4ca730_upgrade_full_rows_and_helper_arguments() {
        let input = Sub4ca730Input {
            matrix: [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]],
            selector: [0.0, 0.0, 1.0],
            base: [0.0, 1.0, 0.0],
            a2: 0.25,
            a3: 0.5,
            out_init: [9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 0.5, 0.75, 1.0],
            unk_7c54a8: [10.0, 20.0, 30.0],
            flt_7c8518: 2.0,
            flt_5995a7: 1.0,
            flt_5995ab: 1.0,
            flt_7c857c: 0.25,
        };
        let order = RefCell::new(Vec::<String>::new());
        let mut after_090 = None;
        let mut pair = None;
        let mut after_4e = None;
        let mut diff_seen = None;
        let (ret, out, yaw) = sub_4ca730_upgrade(
            &input,
            |state| {
                order.borrow_mut().push("090".into());
                after_090 = Some(state);
            },
            |x, z| {
                order.borrow_mut().push("250".into());
                pair = Some((x, z));
            },
            |state| {
                order.borrow_mut().push("4e".into());
                after_4e = Some(*state);
            },
            |diff| {
                order.borrow_mut().push("070".into());
                diff_seen = Some(diff);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(*order.borrow(), vec!["090", "250", "4e", "070"]);
        let _ = after_4e;
        let a090 = after_090.unwrap();
        assert_eq!(a090[0], 0.0);
        assert_eq!(a090[1], 0.0); // immediately zeroed after the three column dots
        assert_eq!(a090[2], 2.0);
        assert_eq!(pair, Some((0.0, 2.0)));
        assert_eq!(diff_seen.unwrap(), [10.0, 20.0, 28.0, 0.0, 1.0, -2.0]);
        assert_eq!(out, [0.0, 0.25, 4.0, 0.0, 0.75, 4.0, 1.0, 1.75, 6.0]);
        assert_eq!(yaw, 2.75);
    }

    #[test]
    fn sub_445c30_upgrade_preserves_this_and_calls_gate_per_racer() {
        let racers = [
            Sub445c30Racer {
                flag504: 1,
                field1408: 1,
                field1420: 20,
                field1424: 24,
                field1428: 28,
                field1432: 32,
                field1436: 36,
                field1440: 40,
                field1444: 44,
            },
            Sub445c30Racer {
                flag504: 0,
                field1408: 101,
                field1420: 120,
                field1424: 124,
                field1428: 128,
                field1432: 132,
                field1436: 136,
                field1440: 140,
                field1444: 144,
            },
        ];
        let events = RefCell::new(Vec::new());
        let tails = RefCell::new(Vec::new());
        let mut gates = [true, false].into_iter();
        let ret = sub_445c30_upgrade(
            &racers,
            0x1234,
            || gates.next().unwrap(),
            |this, value| events.borrow_mut().push((this, value)),
            |i| tails.borrow_mut().push(i),
        );
        assert_eq!(ret, 2);
        assert_eq!(*tails.borrow(), vec![0, 1]);
        let expected = vec![
            (0x1234, Sub445c30Value::Field1408(1)),
            (0x1234, Sub445c30Value::Fixed448520),
            (0x1234, Sub445c30Value::Field1420(20)),
            (0x1234, Sub445c30Value::Field1424(24)),
            (0x1234, Sub445c30Value::Field1428(28)),
            (0x1234, Sub445c30Value::Field1432(32)),
            (0x1234, Sub445c30Value::Field1440(40)),
            (0x1234, Sub445c30Value::Field1444(44)),
            (0x1234, Sub445c30Value::Fixed4c1570),
            (0x1234, Sub445c30Value::Field1436(36)),
            (0x1234, Sub445c30Value::PerRacer(0)),
            (0x1234, Sub445c30Value::Field1408(101)),
            (0x1234, Sub445c30Value::Fixed448520),
            (0x1234, Sub445c30Value::Field1424(124)),
            (0x1234, Sub445c30Value::Field1428(128)),
            (0x1234, Sub445c30Value::Field1432(132)),
            (0x1234, Sub445c30Value::Field1440(140)),
            (0x1234, Sub445c30Value::Field1444(144)),
            (0x1234, Sub445c30Value::Field1436(136)),
            (0x1234, Sub445c30Value::PerRacer(1)),
        ];
        assert_eq!(*events.borrow(), expected);
        assert!(events.borrow().iter().all(|(this, _)| *this == 0x1234));
    }

    #[test]
    fn sub_44d7e0_upgrade_exact_thresholds_and_emission_order() {
        let basis = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let emitter = [1.0, 2.0, 3.0];
        let pos = [4.0, 5.0, 6.0];
        let p = [5.0, 7.0, 9.0];

        let mut counter = 10;
        let mut emits = Vec::new();
        let mut touched = 0;
        let mut probed = 0;
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            60,
            || touched += 1,
            || {
                probed += 1;
                1
            },
            emitter,
            &basis,
            pos,
            1,
            7.5,
            0,
            0.8,
            0.1,
            0.1,
            |e| emits.push(e),
        );
        assert_eq!(counter, 0);
        assert_eq!((touched, probed), (0, 0));
        assert_eq!(
            emits,
            vec![
                Sub44d7e0Emit::Small { pos: p },
                Sub44d7e0Emit::Flame {
                    pos: p,
                    field1404: 7.5
                }
            ]
        );

        // table20 <= 49 calls both hooks; a non-zero probe suppresses smoke.
        let mut counter = 64;
        let mut emits = Vec::new();
        let mut touched = 0;
        let mut probed = 0;
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            49,
            || touched += 1,
            || {
                probed += 1;
                5
            },
            emitter,
            &basis,
            pos,
            2,
            0.5,
            0,
            0.5,
            0.1,
            0.1,
            |e| emits.push(e),
        );
        assert_eq!((touched, probed), (1, 1));
        assert_eq!(emits, vec![]);
        assert_eq!(counter, 0);

        // Counter 65 selects Large; threshold equality (0.2) keeps the counter.
        let mut counter = 65;
        let mut emits = Vec::new();
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            50,
            || panic!("table20 > 49 must not call sub_473450"),
            || panic!("table20 > 49 must not probe"),
            emitter,
            &basis,
            pos,
            2,
            0.5,
            1,
            0.5,
            0.2,
            0.1,
            |e| emits.push(e),
        );
        assert_eq!(counter, 66);
        assert_eq!(emits, vec![Sub44d7e0Emit::Large { pos: p }]);

        // A flame below the strict >0.5 threshold and dword_7C4CD4 > 1 do not emit.
        let mut counter = 0;
        let mut emits = Vec::new();
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            60,
            || {},
            || 0,
            emitter,
            &basis,
            pos,
            2,
            0.5,
            0,
            0.1,
            0.1,
            0.1,
            |e| emits.push(e),
        );
        assert_eq!(emits, vec![]);
        let mut counter = 0;
        let mut emits = Vec::new();
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            60,
            || {},
            || 0,
            emitter,
            &basis,
            pos,
            1,
            0.6,
            1,
            0.1,
            0.1,
            0.1,
            |e| emits.push(e),
        );
        assert_eq!(
            emits,
            vec![Sub44d7e0Emit::Flame {
                pos: p,
                field1404: 0.6
            }]
        );
        assert_eq!(counter, 0);
        // speed threshold: 0.5 with 0.1999 clears, but exactly 0.2 does not.
        let mut counter = 1;
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            60,
            || {},
            || 0,
            emitter,
            &basis,
            pos,
            2,
            0.0,
            0,
            0.5,
            0.2,
            0.1,
            |_| {},
        );
        assert_eq!(counter, 2);
        let mut counter = 1;
        sub_44d7e0_upgrade(
            true,
            &mut counter,
            60,
            || {},
            || 0,
            emitter,
            &basis,
            pos,
            2,
            0.0,
            0,
            0.5,
            0.1999,
            0.1999,
            |_| {},
        );
        assert_eq!(counter, 0);
        let mut counter = 10;
        let mut emits = Vec::new();
        sub_44d7e0_upgrade(
            false,
            &mut counter,
            0,
            || panic!("inactive"),
            || panic!("inactive"),
            emitter,
            &basis,
            pos,
            0,
            99.0,
            0,
            0.0,
            0.0,
            0.0,
            |e| emits.push(e),
        );
        assert_eq!(counter, 10);
        assert_eq!(emits, vec![]);
    }

    #[test]
    fn sub_4f4590_upgrade_row_transpose_helpers_and_state_word() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let row = Sub4f4590Row {
            pos: [10.0, 20.0, 30.0],
            basis: identity,
        };
        let mut state = Sub4f4590State {
            rows: [[0.0; 3]; 3],
            pos: [0.0; 3],
            copied_pos: [0.0; 3],
            orientation: [0.0; 3],
            field54: 0.0,
            field55: 0.0,
            field61: 0,
            field104: 0.0,
            field117: 0,
            field118: 0,
            unknown_f8: [0u8; 12],
        };
        let helpers = RefCell::new(Vec::new());
        let rows_seen = RefCell::new(Vec::new());
        let ret = sub_4f4590_upgrade(
            &mut state,
            &row,
            5,
            7,
            [1.0, 2.0, 3.0],
            1,
            0xAB,
            |a2, f8| {
                assert_eq!(a2, 5);
                f8[0] = 0x99;
            },
            |i, vec| {
                rows_seen.borrow_mut().push((i, *vec));
            },
            |addr, a3| helpers.borrow_mut().push((addr, a3)),
            |s| {
                assert_eq!(s.field54, 20.0);
                assert_eq!(s.pos, [12.0, 23.0, 31.0]);
                assert_eq!(s.field104, 1.0);
                2.5
            },
        );
        assert_eq!(ret, 0xAB & 0x1F);
        assert_eq!(state.field117, 0xAB);
        assert_eq!(state.field118, 0xAB & 0x1F);
        assert_eq!(state.pos, [12.0, 20.5, 31.0]);
        assert_eq!(state.copied_pos, [12.0, 23.0, 31.0]);
        assert_eq!(state.field54, 20.0);
        assert_eq!(state.field55, 0.0);
        assert_eq!(state.field61, 5);
        assert_eq!(state.unknown_f8[0], 0x99);
        assert_eq!(state.orientation, [0.0, 1.0, 0.0]);
        assert_eq!(
            *rows_seen.borrow(),
            vec![
                (0, [0.0, 0.0, 1.0]),
                (1, [1.0, 0.0, 0.0]),
                (2, [0.0, 1.0, 0.0]),
            ]
        );
        assert_eq!(
            *helpers.borrow(),
            vec![
                (0x004F_4310, 0),
                (0x004F_3D60, 0),
                (0x004F_43F0, 7),
                (0x004F_44C0, 7),
            ]
        );

        let ret = sub_4f4590_upgrade(
            &mut state,
            &row,
            1,
            2,
            [0.0; 3],
            0,
            0xCC,
            |_, _| {},
            |_, _| {},
            |_, _| {},
            |_| 0.0,
        );
        assert_eq!(ret, 1);
        assert_eq!(state.field117, 1);
        assert_eq!(state.field118, 1);
    }

    #[test]
    fn sub_44e380_upgrade_rows_not_columns_and_s_hook_scan() {
        let basis = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let input = Sub44e380Input {
            flags504: 0x20,
            field1772: 1,
            dword_7c4cf8: true,
            pos: [10.0, 20.0, 30.0],
            basis,
            field2668: 0.25,
            field2672: 0.5,
            per_racer_disabled: &[false, true, false],
            per_racer_types: &[b'X', b'S', b'S'],
        };
        let mut seen = Vec::new();
        let outcome = sub_44e380_upgrade(&input, 0xAAA, 12.5, |v14, tb| {
            seen.push(v14);
            assert_eq!(*tb, basis);
        });
        assert_eq!(seen, vec![12.5]);
        match outcome {
            Sub44e380Outcome::Done {
                state,
                return_value,
            } => {
                assert_eq!(state.tag_pos, [14.0, 25.0, 36.0]);
                assert_eq!(state.tag_basis, basis);
                assert_eq!(state.scales, [3.5, 15.0, 30.0]);
                assert_eq!(state.extra, [0.25, 0.5]);
                assert_eq!((state.field1900, state.field1904), (0, 1));
                assert_eq!(state.local, [-172.0, -397.0, -622.0]);
                assert!(state.hook);
                assert_eq!(return_value, 3);
            }
            other => panic!("unexpected {other:?}"),
        }

        // The callback's output basis is transformed; local uses its rows.
        let diag = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let input2 = Sub44e380Input {
            flags504: 0x20,
            field1772: 1,
            dword_7c4cf8: true,
            pos: [1.0, 2.0, 3.0],
            basis: diag,
            field2668: 0.0,
            field2672: 0.0,
            per_racer_disabled: &[false],
            per_racer_types: &[b'X'],
        };
        let outcome = sub_44e380_upgrade(&input2, 0xAAA, 1.0, |_, tb| {
            *tb = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        });
        match outcome {
            Sub44e380Outcome::Done {
                state,
                return_value,
            } => {
                assert_eq!(state.tag_pos, [1.0, 3.0, 3.0]);
                assert_eq!(state.local, [-2.0, -6.0, -6.0]);
                assert!(!state.hook);
                assert_eq!(return_value, 0xAAA);
            }
            other => panic!("unexpected {other:?}"),
        }

        let skipped = sub_44e380_upgrade(
            &Sub44e380Input {
                flags504: 0,
                ..input2.clone()
            },
            0xBBB,
            0.0,
            |_, _| panic!("guard failure must not call sub_547340"),
        );
        assert_eq!(skipped, Sub44e380Outcome::Skipped(0xBBB));
        let skipped = sub_44e380_upgrade(
            &Sub44e380Input {
                dword_7c4cf8: false,
                ..input2.clone()
            },
            0xCCC,
            0.0,
            |_, _| panic!(),
        );
        assert_eq!(skipped, Sub44e380Outcome::Skipped(0xCCC));
    }

    #[test]
    fn sub_4481b0_upgrade_full_weights_clears_and_circles() {
        let draws = RefCell::new(vec![10, 20, 30, 40, 50, 60].into_iter());
        let weights = RefCell::new(Vec::new());
        let tables = RefCell::new(Vec::new());
        let mut sin_calls = 0;
        let mut cos_calls = 0;
        let sin_tau = TAU as f32;
        let result = sub_4481b0_upgrade(
            0x1000,
            2,
            0x1234,
            0,
            || draws.borrow_mut().next().unwrap(),
            |w, v| weights.borrow_mut().push((w, v)),
            |t| tables.borrow_mut().push(t),
            |angle| {
                sin_calls += 1;
                (angle * sin_tau).sin()
            },
            |angle| {
                cos_calls += 1;
                (angle * sin_tau).cos()
            },
        );
        assert_eq!(result.a1, 0x1000);
        assert_eq!(result.flt_6760c8, 0.25);
        assert_eq!(result.dword_6760cc, 0);
        assert_eq!(result.flt_6760c4, 1.5);
        assert_eq!(result.callback_447980, 0x0044_7980);
        assert_eq!(result.selected_table, Sub4481b0Table::Off5b0590);
        assert_eq!(*tables.borrow(), vec![Sub4481b0Table::Off5b0590]);
        assert_eq!(result.dword_6760f8, 0);
        assert_eq!(result.dword_6760f4, 0x1234);
        assert_eq!(
            *weights.borrow(),
            vec![(7, 10), (7, 20), (7, 30), (7, 40), (7, 50), (7, 60)]
        );
        assert!(result
            .cleared_table
            .iter()
            .all(|entry| *entry == [-13684865, 0]));
        assert_eq!(result.circles.len(), 192);
        assert_eq!(result.return_value, 191);
        assert_eq!((sin_calls, cos_calls), (384, 384));
        let c0 = result.circles[0];
        assert_eq!(c0.sin_x, 0.0);
        close(c0.cos_z, 3.5);
        assert_eq!(c0.sin_x_hi, 0.0);
        close(c0.cos_z_hi, 3.0);
        assert_eq!(
            (c0.plane, c0.ext_x, c0.ext_y, c0.ext_z, c0.w),
            (0, 0.0, 0.0, 0.0, 1.0)
        );
        let s = f32::from_bits(0x3BAA_AAAB);
        let c1 = result.circles[1];
        close(c1.sin_x, -(s * TAU as f32).sin() * 3.5);
        close(c1.cos_z, (s * TAU as f32).cos() * 3.5);
        close(c1.ext_x, 0.125);
        close(c1.ext_y, 0.125);
        assert_eq!(result.circles[191].ext_x, 0.875);
        assert_eq!(result.circles[191].ext_y, 0.875);

        let draws = RefCell::new(vec![1, 2, 3, 4, 5, 6].into_iter());
        let weights = RefCell::new(Vec::new());
        let tables = RefCell::new(Vec::new());
        let result = sub_4481b0_upgrade(
            0,
            1,
            0,
            1,
            || draws.borrow_mut().next().unwrap(),
            |w, v| weights.borrow_mut().push((w, v)),
            |t| tables.borrow_mut().push(t),
            |a| a,
            |a| a,
        );
        assert_eq!(result.selected_table, Sub4481b0Table::Off5b0538);
        assert_eq!(weights.borrow().last().copied(), Some((3, 6)));
        assert_eq!(result.return_value, 191);
        let tables_more = [0, 1, 3];
        for a2 in tables_more {
            let _ = sub_4481b0_upgrade(
                0,
                a2,
                0,
                0,
                || 0,
                |_, _| {},
                |t| tables.borrow_mut().push(t),
                |a| a,
                |a| a,
            );
        }
        let seen = tables.borrow();
        assert_eq!(seen[1], Sub4481b0Table::Off5b0528);
        assert_eq!(seen[2], Sub4481b0Table::Off5b0538);
        assert_eq!(seen[3], Sub4481b0Table::Off5b0528);
    }

    #[test]
    fn sub_43e5d0_upgrade_real_constants_and_basis_callback() {
        let input = Sub43e5d0Input {
            parent_pos: [1.0, 2.0, 3.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            z_offset: 4.0,
            steer: 10.0,
            scale240: 0.5,
            pitch_scale: 2.0,
            mode: 0,
        };
        let called = RefCell::new(false);
        let (pos, basis, ret) = sub_43e5d0_upgrade(&input, |_, _| {
            *called.borrow_mut() = true;
            ([9.0; 9], 7.5)
        });
        assert!(!*called.borrow());
        assert_eq!(pos, [1.0, 3.0, 6.0]);
        assert_eq!(basis, input.basis);
        assert_eq!(ret, None);

        let seen = RefCell::new(Vec::new());
        let (pos, basis, ret) =
            sub_43e5d0_upgrade(&Sub43e5d0Input { mode: 1, ..input }, |mode, b| {
                assert_eq!(b, input.basis);
                seen.borrow_mut().push(mode);
                ([9.0; 9], 7.5)
            });
        assert_eq!(*seen.borrow(), vec![1]);
        assert_eq!(pos, [1.0, 3.0, 0.0]);
        assert_eq!(basis, [9.0; 9]);
        assert_eq!(ret, Some(7.5));

        let (pos, _, ret) = sub_43e5d0_upgrade(&Sub43e5d0Input { mode: 3, ..input }, |mode, _| {
            assert_eq!(mode, 3);
            ([0.0; 9], 1.0)
        });
        assert_eq!(pos, [6.0, 3.0, 6.0]);
        assert_eq!(ret, Some(1.0));

        let (pos, _, ret) = sub_43e5d0_upgrade(&Sub43e5d0Input { mode: 2, ..input }, |mode, _| {
            assert_eq!(mode, 2);
            ([0.0; 9], 2.0)
        });
        assert_eq!(pos, [-4.0, 3.0, 6.0]);
        assert_eq!(ret, Some(2.0));
    }
}
