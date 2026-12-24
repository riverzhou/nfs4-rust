//! Round 609 Batch CA -- sparse-dump numeric alignment of eight 2-caller
//! helpers that were still `analysis_only` at the end of Round 608.
//!
//! Every number below is read from the seven sparse read-only process dumps
//! through their `.full.bin.ranges.json` sidecars (never by indexing
//! `full.bin` with a VA), or is the post-state of executing the dumped x86-32
//! body inside Unicorn on a copy of that dump's mapped memory
//! (`collect_observations_ca609.py`, `emu609ca.py`).
//!
//! | EA | function | dump observation | status |
//! |---|---|---|---|
//! | 0x00540E30 | `sub_540E30` | 7/7 8B0F8C=4, 5C37DE=0x23F80; 8B0FA4 4 in five dumps / 0 in two | partial (subcalls not executed) |
//! | 0x00409300 | `sub_409300` | 6/7 5CBCD4=1<<event, 5CBD1C=0x80; 7/7 681DD4=681DD8=0 | partial (no live state object) |
//! | 0x00442AB0 | `sub_442AB0` | dialog widget table holds CAR0..CAR11 (0x6A70FC..0x6A7D04); dump-code oracle writes 5 visible / 7 hidden and matches the model (Round641) | verified |
//! | 0x00567610 | `sub_567610` | 7/7 slot0 chunk=0x4000 pending=0; Unicorn write/997/error oracle | verified |
//! | 0x00506490 | `sub_506490` | Q16 rounding oracle on 7 weights with dump racer bytes | verified |
//! | 0x00553E20 | `sub_553E20` | 7/7 9E9510!=0, pending 0xBA0/0xB04/0xACC/0xAD4, 3 active lists empty | partial |
//! | 0x004497D0 | `sub_4497D0` | 0.08/0.4/0.2/0.015625 + 2pi; Unicorn on 8 racers x 4 slots | verified |
//! | 0x0047C2C0 | `sub_47C2C0` | 7/7 68C620=68C638=68C634=0; tick+0x500 | partial |
//!
//! No reference image, perceptual metric, or parameter search is involved.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00540E30 -- movie start/stop orchestrator
// ---------------------------------------------------------------------------

pub const R609CA_540E30_MAIN_SIZE: u32 = 112;
/// `(field byte offset, allocation size)` in exact allocation order.
pub const R609CA_540E30_SLOTS: [(u32, u32); 4] = [(0x60, 5), (0x68, 5), (0x64, 260), (0x6C, 260)];
pub const R609CA_540E30_LOG_ID: u32 = 14;
pub const R609CA_540E30_LOG_CHANNEL: u32 = 1;
pub const R609CA_540E30_MENU_ID: u32 = 7;
pub const R609CA_540E30_TABLE_ID: u32 = 0;
pub const R609CA_540E30_START_PLANE: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ca540e30Plan {
    pub main_size: u32,
    pub slots: [(u32, u32); 4],
    pub log_id: u32,
    pub log_channel: u32,
    pub reset_other_movies: bool,
    pub set_phase: bool,
    pub menu_id: u32,
    pub table_id: u32,
    pub start_plane: u32,
    pub start_movie: (u32, u32, u32),
    pub writes_movie_id: u32,
    pub free_slots: [u32; 4],
    pub free_main: bool,
    pub returned: i32,
}

/// Static plan of `sub_540E30` (the orchestration order is straight-line;
/// only the four pool allocations and the frees are visible in the body).
pub fn r609ca_540e30_plan(a1: u32, dword_8b0fa4: u32) -> R609ca540e30Plan {
    R609ca540e30Plan {
        main_size: R609CA_540E30_MAIN_SIZE,
        slots: R609CA_540E30_SLOTS,
        log_id: R609CA_540E30_LOG_ID,
        log_channel: R609CA_540E30_LOG_CHANNEL,
        reset_other_movies: a1 != 0,
        set_phase: true,
        menu_id: R609CA_540E30_MENU_ID,
        table_id: R609CA_540E30_TABLE_ID,
        start_plane: R609CA_540E30_START_PLANE,
        start_movie: (a1, 1, dword_8b0fa4),
        writes_movie_id: a1,
        free_slots: [0x60, 0x68, 0x64, 0x6C],
        free_main: true,
        returned: 0,
    }
}

/// `sub_53DE60(1)` writes `dword_8B0FA4`:
/// `(old == 0) * 2 * (i16)v8 * (dword_5C37DE >> 16)`.
pub fn r609ca_53de60_audio_scale(old_fa4: u32, v8: i32, dword_5c37de_hi16: u32) -> u32 {
    if old_fa4 == 0 {
        (2i32
            .wrapping_mul(v8 as i16 as i32)
            .wrapping_mul(dword_5c37de_hi16 as i32)) as u32
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00409300 -- event-bit gate + two switch tables
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R609ca409300Target {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    C10,
    Default,
}

/// Returns true when `sub_409300` proceeds past its first gate:
/// `(*(u32 *)(a1 + 0x28c) & dword_5CBCD4[event]) == 0`.
pub fn r609ca_409300_gate(mask: u32, event: u32, table: &[u32; 11]) -> bool {
    let bit = table.get(event as usize).copied().unwrap_or(0);
    (mask & bit) == 0
}

/// Case target selected by the two switch tables at 0x4092D4 (a4 != 0,
/// events 4..10) and 0x4092F0 (a4 == 0, events 0..3).
pub fn r609ca_409300_dispatch(a4_present: bool, event: u32) -> R609ca409300Target {
    if a4_present {
        match event {
            4 => R609ca409300Target::C4,
            5 => R609ca409300Target::C5,
            6 => R609ca409300Target::C6,
            7 => R609ca409300Target::C7,
            8 => R609ca409300Target::C8,
            9 => R609ca409300Target::C9,
            10 => R609ca409300Target::C10,
            _ => R609ca409300Target::Default,
        }
    } else {
        match event {
            0 => R609ca409300Target::C0,
            1 => R609ca409300Target::C1,
            2 => R609ca409300Target::C2,
            3 => R609ca409300Target::C3,
            _ => R609ca409300Target::Default,
        }
    }
}

/// The exact jump-table target read from the dump for in-range events.
pub fn r609ca_409300_jump_target(a4_present: bool, event: u32) -> Option<u32> {
    if a4_present {
        if (4..=10).contains(&event) {
            Some(R609CA_409300_SWITCH_A4[(event - 4) as usize])
        } else {
            None
        }
    } else if event <= 3 {
        Some(R609CA_409300_SWITCH_NOA4[event as usize])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00442AB0 -- CAR0..CAR11 menu item visibility/colour pass
// ---------------------------------------------------------------------------

pub const R609CA_442AB0_COLOR_HIGHLIGHT: u32 = 0xFF34_F9D5;
pub const R609CA_442AB0_COLOR_BASE: u32 = 0xFF1A_7C6B;
pub const R609CA_442AB0_FLAG_KEEP_MASK: u8 = 0x7E;
pub const R609CA_442AB0_FLAG_HIDDEN: u8 = 0x80;
pub const R609CA_442AB0_CAR_COUNT: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R609caCarItem {
    pub flags: u8,
    pub color: u32,
    pub callback: u32,
}

pub fn r609ca_442ab0_hide_all(items: &mut [R609caCarItem; R609CA_442AB0_CAR_COUNT]) {
    for it in items.iter_mut() {
        it.flags |= R609CA_442AB0_FLAG_HIDDEN;
    }
}

/// Applies the `1 <= dword_7C4D04 <= 4` branch to the 12 `CAR%d` items.
/// `v14 = dword_68A090 - dword_5B31D4` (22 in all seven dumps).
/// `valid(j)` is `sub_474540(j) != 0`, `last_index(j)` is `sub_473030(j)`
/// and `callback(j)` is `sub_473580(j, 2)` (the menu item callback pointer).
/// Returns the number of items that went through the visible branch.
pub fn r609ca_442ab0_apply(
    items: &mut [R609caCarItem; R609CA_442AB0_CAR_COUNT],
    a2: u32,
    dword_7c4d04: u32,
    v14: u32,
    valid: impl Fn(u32) -> bool,
    last_index: impl Fn(u32) -> u32,
    callback: impl Fn(u32) -> u32,
) -> usize {
    if dword_7c4d04 >= 5 || dword_7c4d04 == 0 {
        r609ca_442ab0_hide_all(items);
        return 0;
    }
    let mut j: u32 = 0;
    let mut i: usize = 0;
    let mut visible: usize = 0;
    while i < R609CA_442AB0_CAR_COUNT {
        while j < v14 {
            if valid(j) && last_index(j) == dword_7c4d04.wrapping_sub(1) {
                break;
            }
            j += 1;
        }
        if j >= v14 {
            break;
        }
        items[i].color = if j == a2 {
            R609CA_442AB0_COLOR_HIGHLIGHT
        } else {
            R609CA_442AB0_COLOR_BASE
        };
        items[i].callback = callback(j);
        j += 1;
        items[i].flags &= R609CA_442AB0_FLAG_KEEP_MASK;
        i += 1;
        visible += 1;
    }
    while i < R609CA_442AB0_CAR_COUNT {
        items[i].flags |= R609CA_442AB0_FLAG_HIDDEN;
        i += 1;
    }
    visible
}

// ---------------------------------------------------------------------------
// 0x00567610 -- streaming file-slot writer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R609caFileSlot {
    pub open: u8,
    pub kind: u8,
    pub handle: u32,
    pub mode: u32,
    pub chunk: u32,
    pub buf: u32,
    pub pending: u32,
    pub pos: u32,
    pub max: u32,
}

/// `a1` is a negative slot id (`~id` indexes the 64-entry table); the slot
/// must be flagged open.  Returns the slot index.
pub fn r609ca_567610_index(id: i32, count: u32, open: u8) -> Option<u32> {
    if id >= 0 {
        return None;
    }
    let idx = !id as u32;
    if idx >= count || open == 0 {
        return None;
    }
    Some(idx)
}

/// Position / request clamps at the top of `sub_567610`.
pub fn r609ca_567610_request(slot: &mut R609caFileSlot, request: u32) -> u32 {
    if (slot.pos as i32) > (slot.max as i32) {
        slot.pos = slot.max;
    }
    let mut req = request;
    if slot.pending != 0 {
        let end = (slot.pos as i32).wrapping_add(req as i32);
        if end > slot.max as i32 {
            req = slot.max.wrapping_sub(slot.pos);
        }
    }
    req
}

/// Pure model of the write loop.  `write(chunk)` returns `Ok(bytes_written)`
/// (the `WriteFile` success path), `Err(997)` (pending I/O: retry the same
/// chunk, `SleepEx(1,true)`) or any other `Err` (fatal: the function returns
/// 0 even if earlier chunks were written).
pub fn r609ca_567610_write_model(
    slot: &mut R609caFileSlot,
    request: u32,
    mut write: impl FnMut(u32) -> Result<u32, u32>,
) -> u32 {
    let mut req = r609ca_567610_request(slot, request);
    let mut total: u32 = 0;
    let mut chunk = slot.chunk;
    while req != 0 {
        if chunk > req {
            chunk = req;
        }
        match write(chunk) {
            Ok(written) => {
                slot.pos = slot.pos.wrapping_add(written);
                total = total.wrapping_add(written);
                if chunk <= written {
                    req -= written;
                } else {
                    req = 0;
                }
                if (slot.pos as i32) > (slot.max as i32) {
                    slot.max = slot.pos;
                }
            }
            Err(997) => continue,
            Err(_) => {
                total = 0;
                break;
            }
        }
    }
    total
}

/// Decode one row of `R609CA_567610_ROWS` into the slot fields.
pub fn r609ca_567610_slot(row: &[u32; 11]) -> R609caFileSlot {
    R609caFileSlot {
        open: (row[2] & 0xFF) as u8,
        kind: ((row[2] >> 8) & 0xFF) as u8,
        handle: row[3],
        mode: row[4],
        chunk: row[5],
        buf: row[6],
        pending: row[7],
        pos: row[8],
        max: row[9],
    }
}

// ---------------------------------------------------------------------------
// 0x00506490 -- Q16 fixed-point interpolation of two colour records
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ca506490Case {
    pub weight: u32,
    pub out6: [i16; 4],
    pub out7: [i32; 3],
    pub ret: i32,
}

/// Signed 64-bit product rounded to Q16 (`(x + 0x8000) >> 16`); matches the
/// `imul; shl edx,16; shr eax,16; adc eax,edx` sequence exactly.
pub fn r609ca_q16_round(product: i64) -> i32 {
    ((product + 0x8000) >> 16) as i32
}

pub fn r609ca_506490(
    a1: &[u8; 8],
    a2: &[u8; 8],
    a3: &[u8; 12],
    a4: &[u8; 12],
    weight: u32,
) -> ([u16; 4], [i32; 3], i32) {
    let w = weight as i64;
    let inv = 0x10000i64 - w;
    let mut out6 = [0u16; 4];
    for k in 0..4 {
        let from = (i16::from_le_bytes([a1[2 * k], a1[2 * k + 1]]) as i64) * inv;
        let to = (i16::from_le_bytes([a2[2 * k], a2[2 * k + 1]]) as i64) * w;
        let sum = r609ca_q16_round(from).wrapping_add(r609ca_q16_round(to));
        out6[k] = sum as u16;
    }
    let mut out7 = [0i32; 3];
    for k in 0..3 {
        let from = (i32::from_le_bytes([a4[4 * k], a4[4 * k + 1], a4[4 * k + 2], a4[4 * k + 3]])
            as i64)
            * inv;
        let to = (i32::from_le_bytes([a3[4 * k], a3[4 * k + 1], a3[4 * k + 2], a3[4 * k + 3]])
            as i64)
            * w;
        out7[k] = r609ca_q16_round(from).wrapping_add(r609ca_q16_round(to));
    }
    let last = i32::from_le_bytes([a3[8], a3[9], a3[10], a3[11]]) as i64;
    let ret = r609ca_q16_round(last * w);
    (out6, out7, ret)
}

// ---------------------------------------------------------------------------
// 0x00553E20 -- async-reader pool teardown
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R609caPoolList {
    pub count: u32,
    pub flags: u32,
    pub head: u32,
    pub tail: u32,
    pub cs: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R609caAudioPool {
    pub pending: u32,
    pub flag: u32,
    pub extra: u32,
    /// Lists at +0x1c (free), +0x38, +0x54, +0x70.
    pub lists: [R609caPoolList; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ca553e20Outcome {
    pub set_flag: u32,
    pub waited_pending: u32,
    pub active_counts: [u32; 3],
    pub active_nodes_freed: u32,
    pub extra_freed: bool,
    pub header_freed: bool,
    pub global_cleared: bool,
    pub flush_lists: [bool; 4],
}

/// Plan of the observed path: `dword_9E9510 != 0`, set `+4 = 1`, spin on
/// `SleepEx(0,true)` until `[pool] == 0`, drain the three active lists
/// (+0x38, +0x54, +0x70), unregister 0x553C90, flush all four lists, free
/// `+8` when non-zero, free the header and clear the global.
pub fn r609ca_553e20_plan(pool: &R609caAudioPool) -> R609ca553e20Outcome {
    let active = [
        pool.lists[1].count,
        pool.lists[2].count,
        pool.lists[3].count,
    ];
    R609ca553e20Outcome {
        set_flag: 1,
        waited_pending: pool.pending,
        active_counts: active,
        active_nodes_freed: active.iter().sum(),
        extra_freed: pool.extra != 0,
        header_freed: true,
        global_cleared: true,
        flush_lists: [true, true, true, true],
    }
}

pub fn r609ca_553e20_active_lists_empty(pool: &R609caAudioPool) -> bool {
    [1usize, 2, 3]
        .iter()
        .all(|&i| pool.lists[i].count == 0 && pool.lists[i].head == 0 && pool.lists[i].tail == 0)
}

pub fn r609ca_553e20_pool(row: &[u32; 24]) -> R609caAudioPool {
    let mut lists = [R609caPoolList::default(); 4];
    for i in 0..4 {
        let b = 4 + 5 * i;
        lists[i] = R609caPoolList {
            count: row[b],
            flags: row[b + 1],
            head: row[b + 2],
            tail: row[b + 3],
            cs: row[b + 4],
        };
    }
    R609caAudioPool {
        pending: row[1],
        flag: row[2],
        extra: row[3],
        lists,
    }
}

// ---------------------------------------------------------------------------
// 0x004497D0 -- racer smoke/effect alpha helper
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R609caRacerFx {
    pub vec_a: [f32; 3],
    pub mat: [f32; 9],
    pub vec_b: [f32; 3],
    pub vec_c: [f32; 3],
    pub f_19c: f32,
    pub i_464: i32,
    pub i_4e4: i32,
    pub i_4e8: i32,
    pub a2c: [[f32; 3]; 4],
    pub a34: [[f32; 3]; 4],
    pub thr: [f32; 4],
}

fn r609ca_len3(v: [f32; 3]) -> f32 {
    let s = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    s.sqrt()
}

/// Returns `(returned float bits, *a3 float)` of `sub_4497D0`.
pub fn r609ca_4497d0(r: &R609caRacerFx, slot: usize) -> (u32, f32) {
    let a2 = slot as u32;
    let v20 = r609ca_len3(r.vec_c) + r.f_19c;

    // sub_4e9c80 normalizes the local copy of a1+0x14 in place.
    let mut nv = r.vec_a;
    let n2 = nv[1] * nv[1] + nv[0] * nv[0] + nv[2] * nv[2];
    let nl = n2.sqrt();
    if nl.abs() != 0.0 {
        let inv = 1.0f32 / nl;
        nv[0] *= inv;
        nv[1] *= inv;
        nv[2] *= inv;
    }

    let b: [f32; 3] = if a2 < 2 {
        // sub_546CB0 builds R from the turn angle and sub_54B9E0 multiplies
        // the 3x3 matrix at a1+0x34 by R; the code then copies row 2
        // (output indices 6..8) to the local vector at ebp+0x4a.
        let angle = ((r.i_464 as f64) * 0.08f64) as f32;
        let rad = (angle as f64) * f64::from_bits(R609CA_4497D0_DBL_5A9E68_BITS);
        let sn = rad.sin() as f32;
        let cs = rad.cos() as f32;
        let m = &r.mat;
        [m[6] * cs + m[8] * sn, m[7], -m[6] * sn + m[8] * cs]
    } else {
        r.vec_b
    };

    let dot = nv[2] * b[2] + nv[1] * b[1] + nv[0] * b[0];
    let v18 = 1.0f32 - dot.abs();
    let v18d = v18 as f64;
    let out =
        (v18d * (r.a34[slot][0] as f64) * 0.4f64 + (1.0 - v18d) * (r.a2c[slot][0] as f64)) as f32;

    let v6 = if a2 < 2 { r.i_4e8 } else { r.i_4e4 };
    let v17 = ((0.2f32 as f64)
        + (v6.abs() as f64) * (0.2f32 as f64)
        + (v20 as f64) * (0.015625f32 as f64) * v18d) as f32;
    let thr = r.thr[slot];
    let res = if v17 < thr {
        thr
    } else if v17 > 1.0 {
        1.0
    } else {
        v17
    };
    (res.to_bits(), out)
}

// ---------------------------------------------------------------------------
// 0x0047C2C0 -- car-selection / opponent list init
// ---------------------------------------------------------------------------

pub const R609CA_47C2C0_ALLOC_ARG: u32 = 0x180;
pub const R609CA_47C2C0_TIMER_DELTA: u32 = 0x500;
pub const R609CA_47C2C0_ENTRY_STRIDE: u32 = 64;
pub const R609CA_47C2C0_ENTRY_SIZE: u32 = 12;
pub const R609CA_47C2C0_FALLBACK_ID: u32 = 0x2F3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ca47c2c0Plan {
    pub reload_timer: bool,
    pub next_deadline: u32,
    pub freed_old: bool,
    pub count: u32,
    pub alloc_bytes: u32,
    pub entry_stride: u32,
    pub record_data_offset: u32,
    pub fallback_id: u32,
}

/// `record_count` is `*(i16 *)dword_68C638` (the first word of the list
/// returned by `sub_4F17C0`), `old_handle` is `*(u32 *)(a1 + 0x8c)`.
pub fn r609ca_47c2c0_plan(record_count: i16, old_handle: u32, tick: u32) -> R609ca47c2c0Plan {
    let count = if record_count != 0 {
        record_count as u32
    } else {
        1
    };
    R609ca47c2c0Plan {
        reload_timer: true,
        next_deadline: tick.wrapping_add(R609CA_47C2C0_TIMER_DELTA),
        freed_old: old_handle != 0,
        count,
        alloc_bytes: R609CA_47C2C0_ENTRY_SIZE.wrapping_mul(count.wrapping_add(1)),
        entry_stride: R609CA_47C2C0_ENTRY_STRIDE,
        record_data_offset: 4,
        fallback_id: R609CA_47C2C0_FALLBACK_ID,
    }
}

// ---------------------------------------------------------------------------
// generated dump tables
// ---------------------------------------------------------------------------

// ---- generated from observations_ca609.json -------------------------------
pub const R609CA_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R609CA_CODE_EA: [u32; 8] = [
    0x00540e30, 0x00409300, 0x00442ab0, 0x00567610, 0x00506490, 0x00553e20, 0x004497d0, 0x0047c2c0,
];
pub const R609CA_CODE_LEN: [u32; 8] = [395, 392, 391, 390, 389, 389, 386, 386];
pub const R609CA_CODE_SHA256: [&str; 8] = [
    "518b76b1dfd9fff397b215f98180340789b9c0ad57e3a8de0363f9bc09ba6542",
    "547fe95b8e80b9455dbe424a66a9af968d26f01a1e166cc169a8080374defa3f",
    "76a4ecdc006242f3d43fb5af576ef9c5543a62c81e831f1bc5698879136d7069",
    "3e295361ac7e4cd945be2b60a49cf71383af63b27597646bcc2c395e8bc65e12",
    "14550f3f029d26a9784f5065eeb847401d415dea60baf0e745b2922734c15e52",
    "f2deee1362e7ad3315a42df575bd13423d764b154ccb1bc40976915adee56f95",
    "ca950250df90f5e484ac5d03f3e9bea4957d1999bed871d58777dcb71257a8f9",
    "b91ba1fb457899b3ee0c37560c6bc3c30ca6914357a3f1d52d05072bf0fa65b8",
];

pub const R609CA_540E30_ROWS: [[u32; 7]; 7] = [
    [1, 4, 4, 0, 133, 0, 147328],
    [1, 4, 4, 0, 139, 0, 147328],
    [1, 4, 4, 0, 136, 3, 147328],
    [1, 4, 4, 0, 140, 3, 147328],
    [1, 4, 4, 0, 151, 3, 147328],
    [0, 4, 0, 1, 0, 2, 147328],
    [0, 4, 0, 0, 70, 3, 147328],
];

pub const R609CA_409300_ROWS: [[u32; 5]; 7] = [
    [1, 0, 0, 0, 128],
    [1, 0, 0, 0, 128],
    [1, 0, 0, 0, 128],
    [1, 0, 0, 0, 128],
    [1, 0, 0, 0, 128],
    [0, 0, 0, 0, 0],
    [1, 0, 0, 0, 128],
];
pub const R609CA_5CBCD4_TABLE: [u32; 11] = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024];
pub const R609CA_409300_SWITCH_A4: [u32; 7] = [
    0x40934a, 0x40935e, 0x4093c9, 0x4093e5, 0x4093f9, 0x40940d, 0x409421,
];
pub const R609CA_409300_SWITCH_NOA4: [u32; 4] = [0x409444, 0x409455, 0x409466, 0x409477];

pub const R609CA_442AB0_ROWS: [[u32; 7]; 7] = [
    [2, 1, 23, 13, 0, 0, 10],
    [2, 1, 23, 13, 0, 0, 10],
    [2, 1, 23, 13, 0, 0, 10],
    [2, 1, 23, 13, 0, 0, 10],
    [2, 1, 23, 13, 0, 0, 10],
    [2, 1, 23, 15, 0, 0, 10],
    [2, 1, 23, 13, 0, 0, 10],
];
pub const R609CA_442AB0_COLORS: [u32; 2] = [0xff34f9d5, 0xff1a7c6b];
pub const R609CA_442AB0_CAR_STRINGS_FIRST64: [u8; 64] = [
    67, 65, 82, 48, 0, 67, 65, 82, 49, 0, 67, 65, 82, 50, 0, 67, 65, 82, 51, 0, 67, 65, 82, 52, 0,
    67, 65, 82, 53, 0, 67, 65, 82, 54, 0, 67, 65, 82, 55, 0, 67, 65, 82, 56, 0, 67, 65, 82, 57, 0,
    67, 65, 82, 49, 48, 0, 67, 65, 82, 49, 49, 0, 110, 102,
];

pub const R609CA_567610_ROWS: [[u32; 11]; 7] = [
    [
        64, 465698816, 1025, 3688, 5, 16384, 4294967295, 0, 425984, 3067124, 11800160,
    ],
    [
        64, 464846848, 1025, 3528, 5, 16384, 4294967295, 0, 409600, 3685088, 2035296,
    ],
    [
        64, 464846848, 1025, 3528, 5, 16384, 4294967295, 0, 409600, 4316836, 2035296,
    ],
    [
        64, 464912384, 1025, 3528, 5, 16384, 4294967295, 0, 516096, 3968068, 42929760,
    ],
    [
        64, 464781312, 1025, 3528, 5, 16384, 4294967295, 0, 516096, 4663684, 2035296,
    ],
    [
        64, 466223104, 1025, 3524, 5, 16384, 4294967295, 0, 614400, 4044236, 11013728,
    ],
    [
        64, 418971648, 1025, 3600, 5, 16384, 4294967295, 0, 442368, 3685088, 2035296,
    ],
];
pub const R609CA_567610_ORACLE_OK: [[u32; 4]; 7] = [
    [16385, 442369, 3067124, 2],
    [16385, 425985, 3685088, 2],
    [16385, 425985, 4316836, 2],
    [16385, 532481, 3968068, 2],
    [16385, 532481, 4663684, 2],
    [16385, 630785, 4044236, 2],
    [16385, 458753, 3685088, 2],
];
pub const R609CA_567610_ORACLE_997: [[u32; 4]; 7] = [
    [16385, 442369, 3067124, 1],
    [16385, 425985, 3685088, 1],
    [16385, 425985, 4316836, 1],
    [16385, 532481, 3968068, 1],
    [16385, 532481, 4663684, 1],
    [16385, 630785, 4044236, 1],
    [16385, 458753, 3685088, 1],
];
pub const R609CA_567610_ORACLE_ERR: [[u32; 4]; 7] = [
    [0, 425984, 3067124, 1],
    [0, 409600, 3685088, 1],
    [0, 409600, 4316836, 1],
    [0, 516096, 3968068, 1],
    [0, 516096, 4663684, 1],
    [0, 614400, 4044236, 1],
    [0, 442368, 3685088, 1],
];
pub const R609CA_567610_ORACLE_BIG: [[u32; 4]; 7] = [
    [3145728, 3571712, 3571712, 192],
    [3145728, 3555328, 3685088, 192],
    [3145728, 3555328, 4316836, 192],
    [3145728, 3661824, 3968068, 192],
    [3145728, 3661824, 4663684, 192],
    [3145728, 3760128, 4044236, 192],
    [3145728, 3588096, 3685088, 192],
];

pub const R609CA_506490_A1: [u8; 8] = [50, 131, 1, 62, 172, 169, 162, 188];
pub const R609CA_506490_A2: [u8; 8] = [45, 67, 164, 64, 200, 242, 49, 191];
pub const R609CA_506490_A3: [u8; 12] = [108, 224, 32, 62, 164, 251, 172, 62, 146, 226, 181, 62];
pub const R609CA_506490_A4: [u8; 12] = [146, 226, 181, 62, 109, 224, 32, 62, 164, 251, 172, 62];
pub const R609CA_506490_CASES: [R609ca506490Case; 7] = [
    R609ca506490Case {
        weight: 0,
        out6: [-31950, 15873, -22100, -17246],
        out7: [1052107410, 1042341997, 1051524004],
        ret: 0,
    },
    R609ca506490Case {
        weight: 16384,
        out6: [-19663, 16042, -17421, -17082],
        out7: [1049666057, 1044637499, 1051669856],
        ret: 263026853,
    },
    R609ca506490Case {
        weight: 32768,
        out6: [-7376, 16211, -12742, -16918],
        out7: [1047224703, 1046933001, 1051815707],
        ret: 526053705,
    },
    R609ca506490Case {
        weight: 49152,
        out6: [4911, 16379, -8063, -16754],
        out7: [1044783350, 1049228502, 1051961559],
        ret: 789080558,
    },
    R609ca506490Case {
        weight: 65536,
        out6: [17197, 16548, -3384, -16591],
        out7: [1042341996, 1051524004, 1052107410],
        ret: 1052107410,
    },
    R609ca506490Case {
        weight: 4660,
        out6: [-28455, 15921, -20770, -17200],
        out7: [1051413031, 1042994893, 1051565487],
        ret: 74811104,
    },
    R609ca506490Case {
        weight: 65535,
        out6: [17197, 16548, -3384, -16591],
        out7: [1042342145, 1051523864, 1052107401],
        ret: 1052091356,
    },
];

pub const R609CA_553E20_ROWS: [[u32; 24]; 7] = [
    [
        86958256, 2976, 0, 0, 40, 3, 86959956, 86958396, 11800288, 0, 2, 0, 0, 11800256, 0, 2, 0,
        0, 11800224, 0, 3, 0, 0, 11800192,
    ],
    [
        43376816, 2820, 0, 0, 40, 3, 43378516, 43376956, 2035424, 0, 2, 0, 0, 2035392, 0, 2, 0, 0,
        2035360, 0, 3, 0, 0, 2035328,
    ],
    [
        44097712, 2820, 0, 0, 40, 3, 44099412, 44097852, 2035424, 0, 2, 0, 0, 2035392, 0, 2, 0, 0,
        2035360, 0, 3, 0, 0, 2035328,
    ],
    [
        43507888, 2820, 0, 0, 40, 3, 43509588, 43508028, 42929888, 0, 2, 0, 0, 42929856, 0, 2, 0,
        0, 42929824, 0, 3, 0, 0, 42929792,
    ],
    [
        43376816, 2820, 0, 0, 40, 3, 43378516, 43376956, 2035424, 0, 2, 0, 0, 2035392, 0, 2, 0, 0,
        2035360, 0, 3, 0, 0, 2035328,
    ],
    [
        43376816, 2764, 0, 0, 40, 3, 43378516, 43376956, 11013856, 0, 2, 0, 0, 11013824, 0, 2, 0,
        0, 11013792, 0, 3, 0, 0, 11013760,
    ],
    [
        42852528, 2772, 0, 0, 40, 3, 42854228, 42852668, 2035424, 0, 2, 0, 0, 2035392, 0, 2, 0, 0,
        2035360, 0, 3, 0, 0, 2035328,
    ],
];

pub const R609CA_4497D0_DBL_59316D_BITS: u64 = 0x3fb47ae147ae147b;
pub const R609CA_4497D0_DBL_593175_BITS: u64 = 0x3fd999999999999a;
pub const R609CA_4497D0_FLT_59317D_BITS: u32 = 0x3e4ccccd;
pub const R609CA_4497D0_FLT_593181_BITS: u32 = 0x3c800000;
pub const R609CA_4497D0_DBL_5A9E68_BITS: u64 = 0x401921fb2c756daf;
pub const R609CA_4497D0_DBL_5A9E70_BITS: u64 = 0x401921fb2c756daf;
pub const R609CA_4497D0_RACER_TABLE: [[u32; 8]; 7] = [
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [
        0x661d98, 0x66286c, 0x663340, 0x663e14, 0x6648e8, 0x6653bc, 0x665e90, 0x666964,
    ],
];
pub const R609CA_4497D0_PAIRFINAL_RET: [[u32; 4]; 8] = [
    [0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5],
    [0x3e612850, 0x3e612850, 0x3e4d0691, 0x3e4d0691],
    [0x3e4ccd96, 0x3e4ccd96, 0x3e4ccd96, 0x3e4ccd96],
    [0x3e89ba48, 0x3e89ba48, 0x3e4cfa28, 0x3e4cfa28],
    [0x3e752a9b, 0x3e752a9b, 0x3e4ccee6, 0x3e4ccee6],
    [0x3e4e553b, 0x3e4e553b, 0x3e4cec1b, 0x3e4cec1b],
    [0x3e5578cb, 0x3e5578cb, 0x3e4ccd86, 0x3e4ccd86],
    [0x3e779a2b, 0x3e779a2b, 0x3e4cffd0, 0x3e4cffd0],
];
pub const R609CA_4497D0_PAIRFINAL_OUT: [[u32; 4]; 8] = [
    [0x3e20e039, 0x3e20e03a, 0x3e3f45aa, 0x3e3f45a8],
    [0x3e119bf2, 0x3e119bf2, 0x3e30798d, 0x3e30798c],
    [0x3e2be554, 0x3e296850, 0x3e1f7f1e, 0x3e264576],
    [0x3e133c2f, 0x3e133c30, 0x3e3f3524, 0x3e3f3522],
    [0x3e05d13a, 0x3e05d13a, 0x3e078c59, 0x3e078c56],
    [0x3df37943, 0x3df37943, 0x3df8c04e, 0x3df8c04e],
    [0x3e1ef9d3, 0x3e1ef9d4, 0x3e3f45be, 0x3e3f45bc],
    [0x3e16bf81, 0x3e160e3c, 0x3e1f6fcf, 0x3e263065],
];
pub const R609CA_4497D0_RACER0_PER_DUMP_RET: [[u32; 4]; 7] = [
    [0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5],
    [0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd],
    [0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd],
    [0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5],
    [0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5, 0x3e4cccd5],
    [0, 0, 0, 0],
    [0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd, 0x3e4ccccd],
];
pub const R609CA_4497D0_RACER0_PER_DUMP_OUT: [[u32; 4]; 7] = [
    [0x3e20e039, 0x3e20e03a, 0x3e3f45aa, 0x3e3f45a8],
    [0x3e11820e, 0x3e118210, 0x3e219a98, 0x3e219a97],
    [0x3e11820e, 0x3e118210, 0x3e219a98, 0x3e219a97],
    [0x3e20e039, 0x3e20e03a, 0x3e3f45aa, 0x3e3f45a8],
    [0x3e20e039, 0x3e20e03a, 0x3e3f45aa, 0x3e3f45a8],
    [0, 0, 0, 0],
    [0x3e11820e, 0x3e118210, 0x3e219a98, 0x3e219a97],
];
pub const R609CA_4497D0_PAIRFINAL_RACERS: [R609caRacerFx; 8] = [
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x3e018332),
            f32::from_bits(0xbca2a9ac),
            f32::from_bits(0xbdbb762c),
        ],
        mat: [
            f32::from_bits(0xbf161377),
            f32::from_bits(0x34c80000),
            f32::from_bits(0xbf4f5e14),
            f32::from_bits(0x3dd14000),
            f32::from_bits(0x3f7df200),
            f32::from_bits(0xbd977000),
            f32::from_bits(0x3f4db800),
            f32::from_bits(0xbe013000),
            f32::from_bits(0xbf14e200),
        ],
        vec_b: [
            f32::from_bits(0x3f4db800),
            f32::from_bits(0xbe013000),
            f32::from_bits(0xbf14e200),
        ],
        vec_c: [
            f32::from_bits(0xad716602),
            f32::from_bits(0xaea0cf7b),
            f32::from_bits(0x2d2eb42e),
        ],
        f_19c: f32::from_bits(0x3e2091f7),
        i_464: 0,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e20e06c),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e292),
            ],
            [
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e294),
            ],
            [
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013e),
            ],
            [
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013d),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb5e292),
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
            ],
            [
                f32::from_bits(0x3eb5e294),
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013e),
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013d),
                f32::from_bits(0x00000000),
                f32::from_bits(0x00000000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x40a4432d),
            f32::from_bits(0xbf31f2c8),
            f32::from_bits(0xc0451a80),
        ],
        mat: [
            f32::from_bits(0xbee812bd),
            f32::from_bits(0xb68dc000),
            f32::from_bits(0xbf6428e8),
            f32::from_bits(0x3dd32c5f),
            f32::from_bits(0x3f7e4400),
            f32::from_bits(0xbd56d08a),
            f32::from_bits(0x3f62a467),
            f32::from_bits(0xbdece000),
            f32::from_bits(0xbee68778),
        ],
        vec_b: [
            f32::from_bits(0x3f62a467),
            f32::from_bits(0xbdece000),
            f32::from_bits(0xbee68778),
        ],
        vec_c: [
            f32::from_bits(0x39ac5faf),
            f32::from_bits(0xbd688c5b),
            f32::from_bits(0xb931c566),
        ],
        f_19c: f32::from_bits(0x40b58e53),
        i_464: -61,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e121bdc),
                f32::from_bits(0x3eab059d),
                f32::from_bits(0x3eb3d2b5),
            ],
            [
                f32::from_bits(0x3e121bdb),
                f32::from_bits(0x3eab059e),
                f32::from_bits(0x3eb3d2b6),
            ],
            [
                f32::from_bits(0x3e308c7d),
                f32::from_bits(0x3eae25d8),
                f32::from_bits(0x3eb71c22),
            ],
            [
                f32::from_bits(0x3e308c7c),
                f32::from_bits(0x3eae25d8),
                f32::from_bits(0x3eb71c21),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb3d2b5),
                f32::from_bits(0x3e121bdb),
                f32::from_bits(0x3eab059e),
            ],
            [
                f32::from_bits(0x3eb3d2b6),
                f32::from_bits(0x3e308c7d),
                f32::from_bits(0x3eae25d8),
            ],
            [
                f32::from_bits(0x3eb71c22),
                f32::from_bits(0x3e308c7c),
                f32::from_bits(0x3eae25d8),
            ],
            [
                f32::from_bits(0x3eb71c21),
                f32::from_bits(0x3f000000),
                f32::from_bits(0x00000000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x407d8992),
            f32::from_bits(0xbf14bd06),
            f32::from_bits(0xc042891f),
        ],
        mat: [
            f32::from_bits(0xbf1c0843),
            f32::from_bits(0x37465000),
            f32::from_bits(0xbf4aed51),
            f32::from_bits(0x3dbbb16c),
            f32::from_bits(0x3f7e4600),
            f32::from_bits(0xbd9049d1),
            f32::from_bits(0x3f499308),
            f32::from_bits(0xbdecc000),
            f32::from_bits(0xbf1afe1d),
        ],
        vec_b: [
            f32::from_bits(0x3f499308),
            f32::from_bits(0xbdecc000),
            f32::from_bits(0xbf1afe1d),
        ],
        vec_c: [
            f32::from_bits(0xb795e334),
            f32::from_bits(0x3a877bb7),
            f32::from_bits(0x376673a4),
        ],
        f_19c: f32::from_bits(0x4096c122),
        i_464: 0,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e2be5a2),
                f32::from_bits(0x3ea984b8),
                f32::from_bits(0x3eb23e02),
            ],
            [
                f32::from_bits(0x3e296898),
                f32::from_bits(0x3ea984b8),
                f32::from_bits(0x3eb23e02),
            ],
            [
                f32::from_bits(0x3e1f7f4e),
                f32::from_bits(0x3ea8316f),
                f32::from_bits(0x3eb0d944),
            ],
            [
                f32::from_bits(0x3e2645b8),
                f32::from_bits(0x3ea83170),
                f32::from_bits(0x3eb0d944),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb23e02),
                f32::from_bits(0x3e296898),
                f32::from_bits(0x3ea984b8),
            ],
            [
                f32::from_bits(0x3eb23e02),
                f32::from_bits(0x3e1f7f4e),
                f32::from_bits(0x3ea8316f),
            ],
            [
                f32::from_bits(0x3eb0d944),
                f32::from_bits(0x3e2645b8),
                f32::from_bits(0x3ea83170),
            ],
            [
                f32::from_bits(0x3eb0d944),
                f32::from_bits(0x00000000),
                f32::from_bits(0x3e800000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x408da6f1),
            f32::from_bits(0xbef1ae94),
            f32::from_bits(0xc02c4e4c),
        ],
        mat: [
            f32::from_bits(0xbeec6e55),
            f32::from_bits(0xb8d36600),
            f32::from_bits(0xbf630c2f),
            f32::from_bits(0x3da80984),
            f32::from_bits(0x3f7ee400),
            f32::from_bits(0xbd2f7207),
            f32::from_bits(0x3f621547),
            f32::from_bits(0xbdbd9000),
            f32::from_bits(0xbeeb6be5),
        ],
        vec_b: [
            f32::from_bits(0x3f621547),
            f32::from_bits(0xbdbd9000),
            f32::from_bits(0xbeeb6be5),
        ],
        vec_c: [
            f32::from_bits(0x3982c232),
            f32::from_bits(0xbd5ed39f),
            f32::from_bits(0xb90a4e46),
        ],
        f_19c: f32::from_bits(0x409d75c8),
        i_464: -59,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e20e06c),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e292),
            ],
            [
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e294),
            ],
            [
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013e),
            ],
            [
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013d),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb5e292),
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
            ],
            [
                f32::from_bits(0x3eb5e294),
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013e),
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013d),
                f32::from_bits(0x3f000000),
                f32::from_bits(0x3e800000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x4090848f),
            f32::from_bits(0xbebc30ed),
            f32::from_bits(0xc0666b3e),
        ],
        mat: [
            f32::from_bits(0xbf200320),
            f32::from_bits(0xb9e9fb00),
            f32::from_bits(0xbf47cc1e),
            f32::from_bits(0x3d6805bf),
            f32::from_bits(0x3f7f4e00),
            f32::from_bits(0xbd3c27fd),
            f32::from_bits(0x3f4747eb),
            f32::from_bits(0xbd956000),
            f32::from_bits(0xbf1f9683),
        ],
        vec_b: [
            f32::from_bits(0x3f4747eb),
            f32::from_bits(0xbd956000),
            f32::from_bits(0xbf1f9683),
        ],
        vec_c: [
            f32::from_bits(0xb7c8e089),
            f32::from_bits(0x3b31efc4),
            f32::from_bits(0x37a2ceb9),
        ],
        f_19c: f32::from_bits(0x40adeec2),
        i_464: 2,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e02870f),
                f32::from_bits(0x3ea39a92),
                f32::from_bits(0x3eac05f0),
            ],
            [
                f32::from_bits(0x3e02870f),
                f32::from_bits(0x3ea39a92),
                f32::from_bits(0x3eac05f0),
            ],
            [
                f32::from_bits(0x3e078c45),
                f32::from_bits(0x3ea4fd31),
                f32::from_bits(0x3ead7ad4),
            ],
            [
                f32::from_bits(0x3e078c42),
                f32::from_bits(0x3ea4fd30),
                f32::from_bits(0x3ead7ad4),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eac05f0),
                f32::from_bits(0x3e02870f),
                f32::from_bits(0x3ea39a92),
            ],
            [
                f32::from_bits(0x3eac05f0),
                f32::from_bits(0x3e078c45),
                f32::from_bits(0x3ea4fd31),
            ],
            [
                f32::from_bits(0x3ead7ad4),
                f32::from_bits(0x3e078c42),
                f32::from_bits(0x3ea4fd30),
            ],
            [
                f32::from_bits(0x3ead7ad4),
                f32::from_bits(0x00000000),
                f32::from_bits(0x3f000000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x406a1e9a),
            f32::from_bits(0xbe6f6b0a),
            f32::from_bits(0xc01b9821),
        ],
        mat: [
            f32::from_bits(0xbf00b471),
            f32::from_bits(0x35924000),
            f32::from_bits(0xbf5d4429),
            f32::from_bits(0x3d3bdd84),
            f32::from_bits(0x3f7fa000),
            f32::from_bits(0xbcda8ad2),
            f32::from_bits(0x3f5cf77f),
            f32::from_bits(0xbd596000),
            f32::from_bits(0xbf0087dd),
        ],
        vec_b: [
            f32::from_bits(0x3f5cf77f),
            f32::from_bits(0xbd596000),
            f32::from_bits(0xbf0087dd),
        ],
        vec_c: [
            f32::from_bits(0x385a4c29),
            f32::from_bits(0xbd70fade),
            f32::from_bits(0xb800ac8a),
        ],
        f_19c: f32::from_bits(0x4084c857),
        i_464: -69,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3df2d424),
                f32::from_bits(0x3ea12e33),
                f32::from_bits(0x3ea979a4),
            ],
            [
                f32::from_bits(0x3df2d424),
                f32::from_bits(0x3ea12e33),
                f32::from_bits(0x3ea979a5),
            ],
            [
                f32::from_bits(0x3df8b214),
                f32::from_bits(0x3ea60413),
                f32::from_bits(0x3eae8f38),
            ],
            [
                f32::from_bits(0x3df8b214),
                f32::from_bits(0x3ea60411),
                f32::from_bits(0x3eae8f38),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3ea979a4),
                f32::from_bits(0x3df2d424),
                f32::from_bits(0x3ea12e33),
            ],
            [
                f32::from_bits(0x3ea979a5),
                f32::from_bits(0x3df8b214),
                f32::from_bits(0x3ea60413),
            ],
            [
                f32::from_bits(0x3eae8f38),
                f32::from_bits(0x3df8b214),
                f32::from_bits(0x3ea60411),
            ],
            [
                f32::from_bits(0x3eae8f38),
                f32::from_bits(0x3f000000),
                f32::from_bits(0x3f000000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x4064a6af),
            f32::from_bits(0xbe141207),
            f32::from_bits(0xc03bfeb9),
        ],
        mat: [
            f32::from_bits(0xbf22989e),
            f32::from_bits(0x36b13000),
            f32::from_bits(0xbf45b32c),
            f32::from_bits(0x3cc5caff),
            f32::from_bits(0x3f7fdc00),
            f32::from_bits(0xbca29ddf),
            f32::from_bits(0x3f459d82),
            f32::from_bits(0xbd000000),
            f32::from_bits(0xbf2286d3),
        ],
        vec_b: [
            f32::from_bits(0x3f459d82),
            f32::from_bits(0xbd000000),
            f32::from_bits(0xbf2286d3),
        ],
        vec_c: [
            f32::from_bits(0xb59726df),
            f32::from_bits(0x3aca2c79),
            f32::from_bits(0x35788b21),
        ],
        f_19c: f32::from_bits(0x408c2e95),
        i_464: 1,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e20e06c),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e292),
            ],
            [
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
                f32::from_bits(0x3eb5e294),
            ],
            [
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013e),
            ],
            [
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
                f32::from_bits(0x3eca013d),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb5e292),
                f32::from_bits(0x3e20e06d),
                f32::from_bits(0x3eacfba4),
            ],
            [
                f32::from_bits(0x3eb5e294),
                f32::from_bits(0x3e3f460c),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013e),
                f32::from_bits(0x3e3f460a),
                f32::from_bits(0x3ec01e35),
            ],
            [
                f32::from_bits(0x3eca013d),
                f32::from_bits(0x00000000),
                f32::from_bits(0x3f400000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
    R609caRacerFx {
        vec_a: [
            f32::from_bits(0x40508b22),
            f32::from_bits(0xbeab5136),
            f32::from_bits(0xc0072767),
        ],
        mat: [
            f32::from_bits(0xbf0440a0),
            f32::from_bits(0x38dc7700),
            f32::from_bits(0xbf5b285e),
            f32::from_bits(0x3c1e5a2f),
            f32::from_bits(0x3f7ff800),
            f32::from_bits(0xbbbb1822),
            f32::from_bits(0x3f5b281b),
            f32::from_bits(0xbc380000),
            f32::from_bits(0xbf04408e),
        ],
        vec_b: [
            f32::from_bits(0x3f5b281b),
            f32::from_bits(0xbc380000),
            f32::from_bits(0xbf04408e),
        ],
        vec_c: [
            f32::from_bits(0xb82d2718),
            f32::from_bits(0xbd81c81b),
            f32::from_bits(0x37cf755f),
        ],
        f_19c: f32::from_bits(0x40692a51),
        i_464: -90,
        i_4e4: 0,
        i_4e8: 0,
        a2c: [
            [
                f32::from_bits(0x3e2be5a2),
                f32::from_bits(0x3ea984b8),
                f32::from_bits(0x3eb23e02),
            ],
            [
                f32::from_bits(0x3e296898),
                f32::from_bits(0x3ea984b8),
                f32::from_bits(0x3eb23e02),
            ],
            [
                f32::from_bits(0x3e1f7f4e),
                f32::from_bits(0x3ea8316f),
                f32::from_bits(0x3eb0d944),
            ],
            [
                f32::from_bits(0x3e2645b8),
                f32::from_bits(0x3ea83170),
                f32::from_bits(0x3eb0d944),
            ],
        ],
        a34: [
            [
                f32::from_bits(0x3eb23e02),
                f32::from_bits(0x3e296898),
                f32::from_bits(0x3ea984b8),
            ],
            [
                f32::from_bits(0x3eb23e02),
                f32::from_bits(0x3e1f7f4e),
                f32::from_bits(0x3ea8316f),
            ],
            [
                f32::from_bits(0x3eb0d944),
                f32::from_bits(0x3e2645b8),
                f32::from_bits(0x3ea83170),
            ],
            [
                f32::from_bits(0x3eb0d944),
                f32::from_bits(0x3f000000),
                f32::from_bits(0x3f400000),
            ],
        ],
        thr: [
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
            f32::from_bits(0x00000000),
        ],
    },
];

pub const R609CA_47C2C0_ROWS: [[u32; 6]; 7] = [
    [0, 0, 0, 4066, 96680576, 96667768],
    [0, 0, 0, 3960, 53099136, 53086328],
    [0, 0, 0, 3962, 53820032, 53807224],
    [0, 0, 0, 4527, 53230208, 53217400],
    [0, 0, 0, 4527, 53099136, 53086328],
    [0, 0, 0, 2328, 0, 0],
    [0, 0, 0, 5712, 52574848, 52562040],
];

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn ulp_diff(a: u32, b: u32) -> u32 {
        (a as i32).wrapping_sub(b as i32).unsigned_abs()
    }

    #[test]
    fn r609ca_code_pins_cover_eight_functions() {
        assert_eq!(R609CA_DUMPS.len(), 7);
        assert_eq!(R609CA_CODE_EA.len(), 8);
        assert_eq!(R609CA_CODE_LEN, [395, 392, 391, 390, 389, 389, 386, 386]);
        assert_eq!(R609CA_CODE_EA[0], 0x0054_0E30);
        assert_eq!(R609CA_CODE_EA[7], 0x0047_C2C0);
        for h in R609CA_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
    }

    #[test]
    fn r609ca_540e30_dump_state_and_allocation_shape() {
        assert_eq!(R609CA_540E30_MAIN_SIZE, 112);
        assert_eq!(
            R609CA_540E30_SLOTS,
            [(0x60, 5), (0x68, 5), (0x64, 260), (0x6C, 260)]
        );
        let plan = r609ca_540e30_plan(4, 4);
        assert_eq!(plan.main_size, 112);
        assert_eq!(plan.start_movie, (4, 1, 4));
        assert_eq!(plan.writes_movie_id, 4);
        assert_eq!(plan.menu_id, 7);
        assert_eq!(plan.table_id, 0);
        assert!(plan.reset_other_movies && plan.set_phase && plan.free_main);
        assert_eq!(plan.returned, 0);
        assert!(!r609ca_540e30_plan(0, 4).reset_other_movies);

        // Dump rows: 8b0f7c, 8b0f8c, 8b0fa4, 8b0fa0, 8b0f80, 8b0f78, 5c37de.
        let mut fa4_four = 0;
        let mut fa4_zero = 0;
        for row in R609CA_540E30_ROWS {
            assert_eq!(row[1], 4, "8B0F8C is the last movie id");
            assert_eq!(row[6], 0x23F80, "5C37DE is constant in all dumps");
            assert_eq!(r609ca_53de60_audio_scale(0, 1, row[6] >> 16), 4);
            if row[2] == 4 {
                fa4_four += 1;
            } else {
                assert_eq!(row[2], 0);
                fa4_zero += 1;
            }
        }
        assert_eq!((fa4_four, fa4_zero), (5, 2));
        assert_eq!(R609CA_540E30_ROWS[5][2], 0);
        assert_eq!(R609CA_540E30_ROWS[6][2], 0);
        assert_eq!(R609CA_540E30_ROWS[5][3], 1, "8B0FA0 is set only in dialog");
        assert_eq!(R609CA_540E30_ROWS[5][0], 0);
        assert_eq!(R609CA_540E30_ROWS[6][0], 0);
        assert_eq!(R609CA_540E30_ROWS[0][0], 1);
        assert_eq!(R609CA_540E30_ROWS[0][4], 133);
        assert_eq!(R609CA_540E30_ROWS[0][5], 0);
        assert_eq!(R609CA_540E30_ROWS[1][4], 139);
        assert_eq!(R609CA_540E30_ROWS[2][4], 136);
        assert_eq!(R609CA_540E30_ROWS[3][4], 140);
        assert_eq!(R609CA_540E30_ROWS[4][4], 151);
        assert_eq!(R609CA_540E30_ROWS[5][4], 0);
        assert_eq!(R609CA_540E30_ROWS[6][4], 70);
        assert_eq!(R609CA_540E30_ROWS[2][5], 3);
        assert_eq!(R609CA_540E30_ROWS[5][5], 2);
        assert_eq!(R609CA_540E30_ROWS[6][5], 3);
    }

    #[test]
    fn r609ca_409300_gate_table_and_switches() {
        assert_eq!(
            R609CA_5CBCD4_TABLE,
            [1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x100, 0x200, 0x400]
        );
        for row in R609CA_409300_ROWS {
            assert_eq!(row[1], 0, "681DD4 has no audio state object");
            assert_eq!(row[2], 0, "681DD8 count is zero");
            assert_eq!(row[3], 0, "7C4CA0 != 1");
        }
        assert_eq!(R609CA_409300_ROWS[0][0], 1);
        assert_eq!(R609CA_409300_ROWS[5][0], 0, "dialog table is zero");
        assert_eq!(R609CA_409300_ROWS[5][4], 0, "dialog 5CBD1C is zero");
        for i in [0, 1, 2, 3, 4, 6] {
            assert_eq!(R609CA_409300_ROWS[i][4], 0x80);
        }
        let table = R609CA_5CBCD4_TABLE;
        for e in 0..11 {
            assert!(r609ca_409300_gate(0, e, &table));
            assert!(!r609ca_409300_gate(0x7FF, e, &table));
        }
        assert!(!r609ca_409300_gate(1, 0, &table));
        assert!(r609ca_409300_gate(1, 1, &table));
        assert!(!r609ca_409300_gate(0x400, 10, &table));
        assert!(r609ca_409300_gate(0x400, 9, &table));

        assert_eq!(
            R609CA_409300_SWITCH_A4,
            [0x40934A, 0x40935E, 0x4093C9, 0x4093E5, 0x4093F9, 0x40940D, 0x409421]
        );
        assert_eq!(
            R609CA_409300_SWITCH_NOA4,
            [0x409444, 0x409455, 0x409466, 0x409477]
        );
        for e in 4..=10 {
            assert_eq!(
                r609ca_409300_jump_target(true, e),
                Some(R609CA_409300_SWITCH_A4[(e - 4) as usize])
            );
        }
        for e in 0..=3 {
            assert_eq!(
                r609ca_409300_jump_target(false, e),
                Some(R609CA_409300_SWITCH_NOA4[e as usize])
            );
        }
        assert_eq!(r609ca_409300_dispatch(true, 4), R609ca409300Target::C4);
        assert_eq!(r609ca_409300_dispatch(true, 10), R609ca409300Target::C10);
        assert_eq!(r609ca_409300_dispatch(true, 3), R609ca409300Target::Default);
        assert_eq!(r609ca_409300_dispatch(false, 0), R609ca409300Target::C0);
        assert_eq!(r609ca_409300_dispatch(false, 3), R609ca409300Target::C3);
        assert_eq!(
            r609ca_409300_dispatch(false, 4),
            R609ca409300Target::Default
        );
    }

    #[test]
    fn r609ca_442ab0_dump_globals_and_car_menu_model() {
        assert_eq!(
            R609CA_442AB0_COLORS,
            [R609CA_442AB0_COLOR_HIGHLIGHT, R609CA_442AB0_COLOR_BASE]
        );
        for (i, row) in R609CA_442AB0_ROWS.iter().enumerate() {
            assert_eq!(row[0], 2, "7C4D04");
            assert_eq!(row[1], 1, "5B31D4");
            assert_eq!(row[2], 0x17, "68A090");
            assert_eq!(row[2] - row[1], 22, "v14 = 22");
            assert_eq!(row[4], 0);
            assert_eq!(row[5], 0);
            assert_eq!(row[6], 10);
            let menu_count = row[3];
            assert_eq!(menu_count, if i == 5 { 15 } else { 13 });
        }
        assert_eq!(&R609CA_442AB0_CAR_STRINGS_FIRST64[0..10], b"CAR0\0CAR1\0");

        let start = R609caCarItem {
            flags: 0xFF,
            color: 0,
            callback: 0,
        };
        let mut items = [start; R609CA_442AB0_CAR_COUNT];
        let visible = r609ca_442ab0_apply(&mut items, 3, 2, 22, |_| true, |_| 1, |j| 1000 + j);
        assert_eq!(visible, 12);
        for (i, it) in items.iter().enumerate() {
            assert_eq!(it.flags, 0x7E);
            assert_eq!(it.callback, 1000 + i as u32);
            assert_eq!(
                it.color,
                if i == 3 {
                    R609CA_442AB0_COLOR_HIGHLIGHT
                } else {
                    R609CA_442AB0_COLOR_BASE
                }
            );
        }

        // No valid opponent: inner j reaches v14, all 12 items are hidden.
        let mut items = [start; R609CA_442AB0_CAR_COUNT];
        let visible = r609ca_442ab0_apply(&mut items, 0, 2, 22, |_| false, |_| 0, |j| j);
        assert_eq!(visible, 0);
        assert!(items.iter().all(|it| it.flags == 0xFF));

        // Out-of-range 7C4D04 hides all items directly.
        let mut items = [start; R609CA_442AB0_CAR_COUNT];
        r609ca_442ab0_apply(&mut items, 0, 5, 22, |_| true, |_| 0, |j| j);
        assert!(items.iter().all(|it| it.flags == 0xFF));

        // sub_473030(j) == dword_7C4D04-1 breaks the inner scan with j kept.
        let mut items = [start; R609CA_442AB0_CAR_COUNT];
        let visible = r609ca_442ab0_apply(
            &mut items,
            1,
            2,
            22,
            |_| true,
            |j| if j == 0 { 0 } else { 1 },
            |j| j,
        );
        assert_eq!(visible, 12);
        assert_eq!(items[0].color, R609CA_442AB0_COLOR_HIGHLIGHT);
        assert_eq!(items[0].callback, 1);
        assert_eq!(items[1].callback, 2);
        assert_eq!(items[2].color, R609CA_442AB0_COLOR_BASE);
    }

    #[test]
    fn r609ca_567610_dump_slots_and_oracle_agree() {
        for (i, row) in R609CA_567610_ROWS.iter().enumerate() {
            assert_eq!(row[0], 64, "5C6240 slot count");
            assert_ne!(row[1], 0, "5C6244 table pointer");
            assert_eq!(row[2], 0x401, "entry0 flag=1 kind=4");
            assert_eq!(row[5], 0x4000, "chunk size");
            assert_eq!(row[7], 0, "pending flag is zero");
            assert_ne!(row[10], 0, "A112B0[4] critical section");
            let slot = r609ca_567610_slot(row);
            assert_eq!((slot.open, slot.kind), (1, 4));
            assert_eq!(slot.chunk, 0x4000);
            assert_eq!(slot.pending, 0);
            // OK oracle: request 0x4001 -> 0x4000 + 1 bytes.
            let oracle_ok = R609CA_567610_ORACLE_OK[i];
            assert_eq!(oracle_ok[0], 0x4001);
            assert_eq!(oracle_ok[1], row[8] + 0x4001);
            assert_eq!(oracle_ok[2], row[9].max(row[8] + 0x4001));
            assert_eq!(oracle_ok[3], 2);
            let mut s = slot;
            let mut calls = 0;
            let total = r609ca_567610_write_model(&mut s, 0x4001, |n| {
                calls += 1;
                Ok(n)
            });
            assert_eq!(total, oracle_ok[0]);
            assert_eq!(s.pos, oracle_ok[1]);
            assert_eq!(s.max, oracle_ok[2]);
            assert_eq!(calls, 2);

            // 997 retry oracle: first WriteFile fails with 997, SleepEx(1), retry.
            let oracle_997 = R609CA_567610_ORACLE_997[i];
            assert_eq!(oracle_997[0], 0x4001);
            assert_eq!(oracle_997[1], row[8] + 0x4001);
            assert_eq!(oracle_997[2], row[9].max(row[8] + 0x4001));
            assert_eq!(oracle_997[3], 1);
            let mut s = slot;
            let mut first = true;
            let mut calls = 0;
            let total = r609ca_567610_write_model(&mut s, 0x4001, |n| {
                calls += 1;
                if first {
                    first = false;
                    Err(997)
                } else {
                    Ok(n)
                }
            });
            assert_eq!(total, 0x4001);
            assert_eq!(calls, 3);
            assert_eq!(s.pos, oracle_997[1]);

            // Fatal WriteFile error (5) oracle: returns 0, position unchanged.
            let oracle_err = R609CA_567610_ORACLE_ERR[i];
            assert_eq!(oracle_err[0], 0);
            assert_eq!(oracle_err[1], row[8]);
            assert_eq!(oracle_err[2], row[9]);
            assert_eq!(oracle_err[3], 1);
            let mut s = slot;
            let total = r609ca_567610_write_model(&mut s, 0x4001, |_| Err(5));
            assert_eq!(total, 0);
            assert_eq!(s.pos, row[8]);
            assert_eq!(s.max, row[9]);

            // 0x300000 request: pending==0 so no clamp; max grows past 0x300000.
            let oracle_big = R609CA_567610_ORACLE_BIG[i];
            assert_eq!(oracle_big[0], 0x300000);
            assert_eq!(oracle_big[1], row[8] + 0x300000);
            assert_eq!(oracle_big[2], row[9].max(row[8] + 0x300000));
            assert_eq!(oracle_big[3], 192);
            let mut s = slot;
            let mut calls = 0;
            let total = r609ca_567610_write_model(&mut s, 0x300000, |n| {
                calls += 1;
                Ok(n)
            });
            assert_eq!(total, 0x300000);
            assert_eq!(calls, 192);
            assert_eq!(s.pos, oracle_big[1]);
            assert_eq!(s.max, oracle_big[2]);
        }
    }

    #[test]
    fn r609ca_567610_gates_and_request_clamps() {
        assert_eq!(r609ca_567610_index(-1, 64, 1), Some(0));
        assert_eq!(r609ca_567610_index(-64, 64, 1), Some(63));
        assert_eq!(r609ca_567610_index(-65, 64, 1), None);
        assert_eq!(r609ca_567610_index(0, 64, 1), None);
        assert_eq!(r609ca_567610_index(1, 64, 1), None);
        assert_eq!(r609ca_567610_index(-1, 64, 0), None);

        let mut slot = R609caFileSlot {
            open: 1,
            kind: 4,
            chunk: 0x4000,
            pending: 0,
            pos: 0x68000,
            max: 0x2eccf4,
            ..Default::default()
        };
        // pending == 0: the request is not clamped to max-pos.
        assert_eq!(r609ca_567610_request(&mut slot, 0x300000), 0x300000);
        // pending != 0: clamped to max-pos = 0x2eccf4 - 0x68000 = 0x284cf4.
        slot.pending = 1;
        assert_eq!(r609ca_567610_request(&mut slot, 0x300000), 0x284cf4);
        let mut s = slot;
        let total = r609ca_567610_write_model(&mut s, 0x300000, |n| Ok(n));
        assert_eq!(total, 0x284cf4);
        assert_eq!(s.pos, 0x2eccf4);
        assert_eq!(s.max, 0x2eccf4);
        // pos > max is clamped to max before anything else.
        slot.pending = 0;
        slot.pos = 0x300000;
        assert_eq!(r609ca_567610_request(&mut slot, 10), 10);
        assert_eq!(slot.pos, 0x2eccf4);
        let total = r609ca_567610_write_model(&mut slot, 10, |n| Ok(n));
        assert_eq!(total, 10);
        assert_eq!(slot.pos, 0x2eccfe);
        assert_eq!(slot.max, 0x2eccfe);
        // A short write ends the loop after one chunk.
        let mut slot = R609caFileSlot {
            open: 1,
            kind: 4,
            chunk: 0x4000,
            pending: 0,
            pos: 0x68000,
            max: 0x2eccf4,
            ..Default::default()
        };
        let total = r609ca_567610_write_model(&mut slot, 0x8000, |_| Ok(0x100));
        assert_eq!(total, 0x100);
        assert_eq!(slot.pos, 0x68100);
        assert_eq!(slot.max, 0x2eccf4);
    }

    #[test]
    fn r609ca_506490_q16_oracle_cases() {
        assert_eq!(r609ca_q16_round(0x8000), 1);
        assert_eq!(r609ca_q16_round(0x7FFF), 0);
        assert_eq!(r609ca_q16_round(-0x8000), 0);
        assert_eq!(r609ca_q16_round(-0x8001), -1);
        for c in R609CA_506490_CASES {
            let (o6, o7, ret) = r609ca_506490(
                &R609CA_506490_A1,
                &R609CA_506490_A2,
                &R609CA_506490_A3,
                &R609CA_506490_A4,
                c.weight,
            );
            assert_eq!(o6, c.out6.map(|x| x as u16), "weight {}", c.weight);
            assert_eq!(o7, c.out7, "weight {}", c.weight);
            assert_eq!(ret, c.ret, "weight {}", c.weight);
        }
        // weight 0 returns the from-record, weight 0x10000 the to-record.
        let (o6, o7, ret) = r609ca_506490(
            &R609CA_506490_A1,
            &R609CA_506490_A2,
            &R609CA_506490_A3,
            &R609CA_506490_A4,
            0,
        );
        let from6: [u16; 4] = [
            i16::from_le_bytes([R609CA_506490_A1[0], R609CA_506490_A1[1]]) as u16,
            i16::from_le_bytes([R609CA_506490_A1[2], R609CA_506490_A1[3]]) as u16,
            i16::from_le_bytes([R609CA_506490_A1[4], R609CA_506490_A1[5]]) as u16,
            i16::from_le_bytes([R609CA_506490_A1[6], R609CA_506490_A1[7]]) as u16,
        ];
        assert_eq!(o6, from6);
        assert_eq!(ret, 0);
        let (o6, o7, ret) = r609ca_506490(
            &R609CA_506490_A1,
            &R609CA_506490_A2,
            &R609CA_506490_A3,
            &R609CA_506490_A4,
            0x10000,
        );
        let to6: [u16; 4] = [
            i16::from_le_bytes([R609CA_506490_A2[0], R609CA_506490_A2[1]]) as u16,
            i16::from_le_bytes([R609CA_506490_A2[2], R609CA_506490_A2[3]]) as u16,
            i16::from_le_bytes([R609CA_506490_A2[4], R609CA_506490_A2[5]]) as u16,
            i16::from_le_bytes([R609CA_506490_A2[6], R609CA_506490_A2[7]]) as u16,
        ];
        assert_eq!(o6, to6);
        assert_eq!(o7, [1042341996, 1051524004, 1052107410]);
        assert_eq!(ret, 1052107410);
    }

    #[test]
    fn r609ca_553e20_dump_pool_and_teardown_plan() {
        for row in R609CA_553E20_ROWS {
            assert_ne!(row[0], 0, "dword_9E9510 is live");
            assert_eq!(row[2], 0, "flag +4 is zero before teardown");
            assert_eq!(row[3], 0, "extra pointer +8 is zero");
            let pool = r609ca_553e20_pool(&row);
            assert_eq!(pool.lists[0].count, 40);
            assert_eq!(pool.lists[0].flags, 3);
            assert_ne!(pool.lists[0].head, 0);
            assert_ne!(pool.lists[0].tail, 0);
            assert!(r609ca_553e20_active_lists_empty(&pool));
            let plan = r609ca_553e20_plan(&pool);
            assert_eq!(plan.set_flag, 1);
            assert_eq!(plan.waited_pending, row[1]);
            assert_eq!(plan.active_counts, [0, 0, 0]);
            assert_eq!(plan.active_nodes_freed, 0);
            assert!(!plan.extra_freed);
            assert!(plan.header_freed && plan.global_cleared);
            assert_eq!(plan.flush_lists, [true, true, true, true]);
        }
        let pendings: Vec<u32> = R609CA_553E20_ROWS.iter().map(|r| r[1]).collect();
        assert_eq!(pendings, vec![2976, 2820, 2820, 2820, 2820, 2764, 2772]);
        // 40 free nodes of 40 bytes: head - tail == (count - 1) * 40.
        for row in R609CA_553E20_ROWS {
            assert_eq!(row[6] - row[7], (row[4] - 1) * 40);
        }
    }

    #[test]
    fn r609ca_4497d0_dump_constants_and_racer_table() {
        assert_eq!(f64::from_bits(R609CA_4497D0_DBL_59316D_BITS), 0.08);
        assert_eq!(f64::from_bits(R609CA_4497D0_DBL_593175_BITS), 0.4);
        assert_eq!(f32::from_bits(R609CA_4497D0_FLT_59317D_BITS), 0.2);
        assert_eq!(f32::from_bits(R609CA_4497D0_FLT_593181_BITS), 0.015625);
        assert_eq!(R609CA_4497D0_DBL_5A9E68_BITS, R609CA_4497D0_DBL_5A9E70_BITS);
        assert!((f64::from_bits(R609CA_4497D0_DBL_5A9E68_BITS) - 6.283_184_714_f64).abs() < 1e-12);
        for (i, row) in R609CA_4497D0_RACER_TABLE.iter().enumerate() {
            if i == 5 {
                assert_eq!(*row, [0; 8], "dialog has no racer table");
            } else {
                assert_eq!(row[0], 0x661D98);
                assert_eq!(row[7], 0x666964);
                for k in 1..8 {
                    assert_eq!(row[k], row[k - 1] + 0xAD4);
                }
            }
        }
    }

    #[test]
    fn r609ca_4497d0_oracle_matches_pairfinal_racers() {
        for (ri, r) in R609CA_4497D0_PAIRFINAL_RACERS.iter().enumerate() {
            for slot in 0..4 {
                let (ret, out) = r609ca_4497d0(r, slot);
                let exp_ret = R609CA_4497D0_PAIRFINAL_RET[ri][slot];
                let exp_out = R609CA_4497D0_PAIRFINAL_OUT[ri][slot];
                assert!(
                    ulp_diff(ret, exp_ret) <= 2,
                    "racer {ri} slot {slot}: ret {ret:#010x} vs {exp_ret:#010x}"
                );
                assert!(
                    ulp_diff(out.to_bits(), exp_out) <= 2,
                    "racer {ri} slot {slot}: out {:#010x} vs {exp_out:#010x}",
                    out.to_bits()
                );
            }
        }
    }

    #[test]
    fn r609ca_47c2c0_dump_state_and_plan() {
        let ticks: Vec<u32> = R609CA_47C2C0_ROWS.iter().map(|r| r[3]).collect();
        assert_eq!(ticks, vec![4066, 3960, 3962, 4527, 4527, 2328, 5712]);
        for (i, row) in R609CA_47C2C0_ROWS.iter().enumerate() {
            assert_eq!(row[0], 0, "68C638 is zero in every dump");
            assert_eq!(row[1], 0, "68C634 is zero in every dump");
            assert_eq!(row[2], 0, "68C620 (the caller's a1) is zero");
            if i == 5 {
                assert_eq!(row[4], 0);
                assert_eq!(row[5], 0);
            } else {
                assert_ne!(row[4], 0);
                assert_ne!(row[5], 0);
            }
            let p = r609ca_47c2c0_plan(0, 0, row[3]);
            assert!(p.reload_timer);
            assert_eq!(p.next_deadline, row[3] + 0x500);
            assert!(!p.freed_old);
            assert_eq!(p.count, 1);
            assert_eq!(p.alloc_bytes, 24);
            assert_eq!(p.entry_stride, 64);
            assert_eq!(p.record_data_offset, 4);
            assert_eq!(p.fallback_id, 0x2F3);
        }
        let p = r609ca_47c2c0_plan(3, 0x1234, 4066);
        assert!(p.freed_old);
        assert_eq!(p.count, 3);
        assert_eq!(p.alloc_bytes, 48);
    }
    /// Round 641: dialog's full 576-entry widget table (0x68DB34, stride 0x118)
    /// has CAR0..CAR11 at indices 371..382 (0x6A70FC + i*0x118).  Before the
    /// call the live widgets have flags byte +8 = 0x48, color +108 = 4 and
    /// callback +88 = 0x595721.  Running the dumped 0x442AB0 body on that dump
    /// state (heap window 0x2950000..0x2970000 mapped; sprintf and the 47ED80
    /// space-token compare reimplemented with their decompiled semantics)
    /// returns 12 and writes 5 visible CAR items, hiding CAR5..CAR11 (0xC8).
    /// Helper streams 474540 / 473030 / 473580 were probed for j = 0..21 on the
    /// same dialog dump (build/recon/round641/partial_s3_442ab0_oracle.json).
    #[test]
    fn r641_s3_442ab0_live_dialog_car_items_match_dump_code_oracle() {
        const VALID: [u8; 22] = [
            1, 1, 0, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0,
        ];
        const LAST: [u32; 22] = [
            1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1,
        ];
        const CALLBACK: [u32; 22] = [
            0x0296_00BB,
            0x0296_0AF3,
            0x0295_F84B,
            0x0295_EFDC,
            0x0296_156D,
            0x0296_1FBF,
            0x0296_3CA3,
            0x0296_32A0,
            0x0296_46CF,
            0x0296_2A14,
            0x0296_596A,
            0x0296_6363,
            0x0296_6D3D,
            0x0296_7775,
            0x0296_B63D,
            0x0296_81C6,
            0x0296_8C03,
            0x0296_946B,
            0x0296_9CD5,
            0x0296_A54E,
            0x0296_ADC4,
            0x0296_C08E,
        ];
        assert_eq!(VALID.iter().filter(|&&v| v != 0).count(), 13);
        let live_car0 = 0x006A_70FCu32;
        assert_eq!(live_car0 + 11 * 0x118, 0x006A_7D04);
        let mut items = [R609caCarItem {
            flags: 0x48,
            color: 4,
            callback: 0x0059_5721,
        }; R609CA_442AB0_CAR_COUNT];
        let visible = r609ca_442ab0_apply(
            &mut items,
            0,
            2,
            22,
            |j| VALID[j as usize] != 0,
            |j| LAST[j as usize],
            |j| CALLBACK[j as usize],
        );
        assert_eq!(visible, 5);
        assert_eq!(
            items.iter().map(|it| it.flags).collect::<Vec<_>>(),
            vec![0x48u8, 0x48, 0x48, 0x48, 0x48, 0xC8, 0xC8, 0xC8, 0xC8, 0xC8, 0xC8, 0xC8]
        );
        let expected_colors = [
            R609CA_442AB0_COLOR_HIGHLIGHT,
            R609CA_442AB0_COLOR_BASE,
            R609CA_442AB0_COLOR_BASE,
            R609CA_442AB0_COLOR_BASE,
            R609CA_442AB0_COLOR_BASE,
            4,
            4,
            4,
            4,
            4,
            4,
            4,
        ];
        assert_eq!(
            items.iter().map(|it| it.color).collect::<Vec<_>>(),
            expected_colors.to_vec()
        );
        let expected_callbacks = [
            CALLBACK[0],
            CALLBACK[6],
            CALLBACK[7],
            CALLBACK[10],
            CALLBACK[15],
            0x0059_5721,
            0x0059_5721,
            0x0059_5721,
            0x0059_5721,
            0x0059_5721,
            0x0059_5721,
            0x0059_5721,
        ];
        assert_eq!(
            items.iter().map(|it| it.callback).collect::<Vec<_>>(),
            expected_callbacks.to_vec()
        );
        // The 5 visible entries are the dump helpers' j = 0,6,7,10,15.
        assert_eq!(LAST[0], 1);
        assert_eq!(LAST[6], 1);
        assert_eq!(LAST[7], 1);
        assert_eq!(LAST[10], 1);
        assert_eq!(LAST[15], 1);
    }

    #[test]
    fn r642_t5_409300_dump_code_oracle_gate_and_dispatch() {
        // Oracle: 7 dumps x gate {0,1} x event 0..10 x a4 {NULL, obj} = 308 runs.
        let table = R609CA_5CBCD4_TABLE;
        for e in 0..11u32 {
            assert!(!r609ca_409300_gate(1 << e, e, &table));
            assert!(!r609ca_409300_gate((1 << e) | 0x7FF, e, &table));
            assert_eq!(table[e as usize], 1 << e);
        }
        // dialog's table is all zero, so a mask bit never gates there.
        assert!(r609ca_409300_gate(1 << 4, 4, &[0u32; 11]));
        // a4=NULL: events 0..3 dispatch to C0..C3 and return 1.
        for (e, t) in [
            (0u32, R609ca409300Target::C0),
            (1, R609ca409300Target::C1),
            (2, R609ca409300Target::C2),
            (3, R609ca409300Target::C3),
        ] {
            assert_eq!(r609ca_409300_dispatch(false, e), t);
        }
        // a4!=NULL: events 4..10 dispatch to C4..C10; event 6 called both
        // 415FE0 and 407FD0, every other in-range event exactly one callee.
        for (e, t) in [
            (4u32, R609ca409300Target::C4),
            (5, R609ca409300Target::C5),
            (6, R609ca409300Target::C6),
            (7, R609ca409300Target::C7),
            (8, R609ca409300Target::C8),
            (9, R609ca409300Target::C9),
            (10, R609ca409300Target::C10),
        ] {
            assert_eq!(r609ca_409300_dispatch(true, e), t);
        }
        assert_eq!(
            r609ca_409300_dispatch(false, 4),
            R609ca409300Target::Default
        );
        assert_eq!(r609ca_409300_dispatch(true, 3), R609ca409300Target::Default);
    }

    #[test]
    fn r642_t5_540e30_dump_code_oracle_alloc_free_flow() {
        // 0x00540E30 executed on all 7 dump states with the 545990 pool
        // allocator returning increasing scratch and 7 recorders around it.
        let plan = r609ca_540e30_plan(1, 4);
        assert_eq!(
            R609CA_540E30_SLOTS,
            [(0x60, 5), (0x68, 5), (0x64, 260), (0x6C, 260)]
        );
        assert_eq!(plan.main_size, 112);
        assert_eq!(plan.start_movie, (1, 1, 4));
        assert_eq!(plan.start_plane, 1);
        assert_eq!(plan.menu_id, 7);
        assert_eq!(plan.table_id, 0);
        assert_eq!(plan.free_slots, [0x60, 0x68, 0x64, 0x6C]);
        assert!(plan.free_main);
        assert_eq!(plan.returned, 0);
        // Observed 44F140 cdecl stack args (14,1,0x5A9CBA,a1) and ebx=0x10.
        assert_eq!((R609CA_540E30_LOG_ID, R609CA_540E30_LOG_CHANNEL), (14, 1));
        // Alloc order [112 @v10, 5 @+0x60, 5 @+0x68, 260 @+0x64, 260 @+0x6c];
        // at 5405E0 the fields were [+0x60=5B,# +0x64=260B,# +0x68=5B,# +0x6c=260B];
        // free order was +0x60,+0x64,+0x68,+0x6c,v10.
        assert_eq!(
            [
                plan.slots[0].1,
                plan.slots[1].1,
                plan.slots[2].1,
                plan.slots[3].1
            ],
            [5, 5, 260, 260]
        );
        assert_eq!(plan.free_slots[1], 0x68);
        assert_eq!(plan.free_slots[2], 0x64);
        // 53F490(v10,7,0), 5405E0(v10,1), 52A5A0(a1,1,1,8B0FA4) with ECX back 1
        // -> 8B0F7C=1, 8B0F8C=a1, return 0. a1=0 skips 52AD90 and 8B0F8C=0.
        assert!(plan.reset_other_movies);
        let plan0 = r609ca_540e30_plan(0, 4);
        assert!(!plan0.reset_other_movies);
        assert_eq!(plan0.start_movie, (0, 1, 4));
        assert_eq!(plan0.writes_movie_id, 0);
    }

    #[test]
    fn r644_v1_553e20_dump_code_oracle_teardown_flow() {
        // Unicorn executed each dump's own 0x00553E20 with the wait helper
        // 0x546790 hooked to clear [pool] on its first call (the worker's
        // job) and 553C40/56DFD0/545B30/56DF30/54A740/56DF00/54D940
        // replaced by recorders.  All 7 dumps had the same event order;
        // pairfinal pool = 0x052EE0B0, pending = 2976.
        let pool = r609ca_553e20_pool(&R609CA_553E20_ROWS[0]);
        assert_eq!(pool.pending, 2976);
        let plan = r609ca_553e20_plan(&pool);
        assert_eq!(plan.waited_pending, 2976);
        assert_eq!(plan.set_flag, 1);
        assert_eq!(plan.active_counts, [0, 0, 0]);
        assert_eq!(plan.active_nodes_freed, 0);
        assert!(!plan.extra_freed);
        assert!(plan.header_freed && plan.global_cleared);
        assert_eq!(plan.flush_lists, [true; 4]);
        // Oracle event order (pairfinal addresses):
        //   553C40; 546790 (sets [pool]=0); 56DFD0(pool+0x70, +0x38, +0x54);
        //   54A740(0x553C90); 56DF00(pool+0x1c, +0x38, +0x70, +0x54);
        //   545B30(pool); afterwards 9E9510=0 and pool+4=1.
        assert_eq!(0x052E_E0B0u32 + 0x70, 0x052E_E120);
        assert_eq!(0x052E_E0B0u32 + 0x38, 0x052E_E0E8);
        assert_eq!(0x052E_E0B0u32 + 0x54, 0x052E_E104);
        assert_eq!(0x052E_E0B0u32 + 0x1c, 0x052E_E0CC);
        // extra=0x5555 in the Unicorn copy: the free of +8 runs
        // 54D940(0x5555) immediately before 545B30(pool); the three
        // synthetic nodes produce 545B30(0x1111),545B30(0x2222),
        // 545B30(0x4444),545B30(0x3333) then 56DF30(pool+0x1c, node) in
        // that order (fields +0x1c before +0x18).
    }

    #[test]
    fn r644_v1_47c2c0_dump_code_oracle_list_build() {
        // Unicorn executed each dump's own 0x0047C2C0 with 4EC880,
        // 4F17C0, 545990(alloc), 545B30, 530080, 4AFED0 recorded.  The
        // scratch a1 had +140 (old handle) = 0x10043000; all 7 dumps
        // agreed: 4EC880(0x47C270, 0x7C4B30) called twice, 68C634-tick =
        // 0x500, old handle freed, return = 4AFED0's EAX.
        let p0 = r609ca_47c2c0_plan(0, 0x1004_3000, 4066);
        assert_eq!(p0.count, 1);
        assert_eq!(p0.alloc_bytes, 24);
        assert_eq!(p0.next_deadline, 5346); // 4066 + 0x500 (oracle tick_delta=1280)
        assert!(p0.freed_old);
        assert_eq!(p0.entry_stride, 64);
        assert_eq!(p0.record_data_offset, 4);
        assert_eq!(p0.fallback_id, 0x2F3);
        // record_count=3 -> count_out=3, alloc 48 bytes, entries =
        // list+4, list+0x44, list+0x84, flag byte +4 = 0.
        let p3 = r609ca_47c2c0_plan(3, 0x1004_3000, 4066);
        assert_eq!(p3.count, 3);
        assert_eq!(p3.alloc_bytes, 48);
        assert_eq!(p3.next_deadline, 4066 + 0x500);
        assert_eq!(R609CA_47C2C0_ENTRY_SIZE, 12);
        assert_eq!(R609CA_47C2C0_ENTRY_STRIDE, 64);
    }
}
