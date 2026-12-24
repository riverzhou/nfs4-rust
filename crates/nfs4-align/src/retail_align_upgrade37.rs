//! Complete retail models for 28 partial ledger rows in `0x00430000..0x00470000`.
//!
//! Each model follows the decompiled listing and the x86 disassembly of its
//! function: argument order, field offsets, branch conditions, callback
//! arguments, state transitions and the real return value are all preserved.
//! Every function has a fresh test below.

#![allow(dead_code, clippy::too_many_arguments)]

use crate::retail_align_batch188::{sub_430cd0_mark, sub_4497d0_angle, sub_4497d0_strength};
use crate::retail_align_batch224::{
    sub_430450_transform, sub_432fe0_view_depth, sub_433ea0_buffer_fits, sub_436a20_type5_culled,
    sub_4584f0_clip_axes, sub_46bfd0_classify,
};
use crate::retail_align_batch251::{sub_449960_apply, sub_449960_prepare};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-4 * b.abs().max(1.0)
}

// ===========================================================================
// Pure functions re-derived in full (the previously partial rows only pinned
// pieces of them; the wrappers below expose the whole return value).
// ===========================================================================

/// `sub_432FE0` (`0x00432FE0`): clamp the depth bits to `0x37800080`, then
/// return the clamped bits and `1.0 / f32::from_bits(clamped)`.
pub fn sub_432fe0_upgrade(value: i32) -> (i32, f32) {
    sub_432fe0_view_depth(value)
}

/// `sub_433EA0` (`0x00433EA0`): `base + 192 * count - cursor <= limit`.
pub fn sub_433ea0_upgrade(count: i32, base: i32, cursor: i32, limit: i32) -> bool {
    sub_433ea0_buffer_fits(count, base, cursor, limit)
}

/// `sub_436A20` (`0x00436A20`): type-5 cull: `a6 == 1` uses the squared
/// distance against `810000.0`; otherwise `!visible || a6 == 0`.
pub fn sub_436a20_upgrade(a6: i32, distance_squared: f32, visible: bool) -> bool {
    sub_436a20_type5_culled(a6, distance_squared, visible)
}

/// `sub_4584F0` (`0x004584F0`): clip-mask bits to ordered (axis, shift)
/// steps: `0x10 -> 2`, `0x4/0x8 -> 1`, `0x1/0x2 -> 0`.
pub fn sub_4584f0_upgrade(mask: u32) -> Vec<(u32, u8)> {
    sub_4584f0_clip_axes(mask)
}

/// `sub_46BFD0` (`0x0046BFD0`): common-bit classification of the three low
/// bytes plus the `0x10` OR fallback and the bit-0 test.
pub fn sub_46bfd0_upgrade(a: u8, b: u8, c: u8) -> (bool, u8, bool) {
    sub_46bfd0_classify(a, b, c)
}

/// `sub_430450` (`0x00430450`): row-vector transform
/// `out[c] = v[0]*m[c] + v[1]*m[3+c] + v[2]*m[6+c]`.
pub fn sub_430450_upgrade(v: [f32; 3], m: [f32; 9]) -> [f32; 3] {
    sub_430450_transform(v, m)
}

// ===========================================================================
// 0x0046EF20 - input-backend dispatch gate
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub46ef20Call {
    InitialProbe,
    Probe(i32),
    Invoke { handle: u32, probe_value: i32 },
}

pub fn sub_46ef20_upgrade(
    table: &[u32; 16],
    fswap: u32,
    handle_689444: u32,
    a1: i32,
    a2: i32,
    probe: &mut dyn FnMut(i32) -> i32,
    invoke: &mut dyn FnMut(u32, i32) -> i32,
    log: &mut dyn FnMut(Sub46ef20Call),
) -> i32 {
    log(Sub46ef20Call::InitialProbe);
    if probe(-1) == 0 {
        return 0;
    }
    if a1 >= 16 {
        match a1 {
            16 => {
                for i in 0..16 {
                    if table[i] != 0 {
                        log(Sub46ef20Call::Probe(a2));
                        let p = probe(a2);
                        log(Sub46ef20Call::Invoke {
                            handle: table[i],
                            probe_value: p,
                        });
                        if invoke(table[i], p) != 0 {
                            return 0;
                        }
                    }
                }
            }
            17 => {
                if fswap != 0 {
                    log(Sub46ef20Call::Probe(a2));
                    let p = probe(a2);
                    log(Sub46ef20Call::Invoke {
                        handle: fswap,
                        probe_value: p,
                    });
                    if invoke(fswap, p) != 0 {
                        return 0;
                    }
                }
            }
            18 => {
                if handle_689444 != 0 {
                    log(Sub46ef20Call::Probe(a2));
                    let p = probe(a2);
                    log(Sub46ef20Call::Invoke {
                        handle: handle_689444,
                        probe_value: p,
                    });
                    if invoke(handle_689444, p) != 0 {
                        return 0;
                    }
                }
            }
            _ => {}
        }
        return 1;
    }
    let handle = table[a1 as usize];
    if handle != 0 {
        log(Sub46ef20Call::Probe(a2));
        let p = probe(a2);
        log(Sub46ef20Call::Invoke {
            handle,
            probe_value: p,
        });
        if invoke(handle, p) != 0 {
            return 0;
        }
    }
    1
}

// ===========================================================================
// 0x0046F290 - device registration
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46f290Slot {
    pub class: i32,
    pub handle: u32,
}

pub fn sub_46f290_upgrade(
    next_slot: &mut i32,
    slots: &mut Vec<Sub46f290Slot>,
    high_byte_of_word36: u8,
    create: &mut dyn FnMut() -> Option<u32>,
    set_callbacks: &mut dyn FnMut(u32) -> bool,
    register_gate: &mut dyn FnMut(i32, i32) -> bool,
    release: &mut dyn FnMut(u32),
) -> i32 {
    let slot = *next_slot as usize;
    if slots.len() <= slot {
        slots.resize(slot + 1, Sub46f290Slot::default());
    }
    let class = match high_byte_of_word36 {
        4 => 4,
        6 => 2,
        _ => 1,
    };
    slots[slot].class = class;
    slots[slot].handle = 0;
    let Some(handle) = create() else {
        return 1;
    };
    slots[slot].handle = handle;
    if !set_callbacks(handle) {
        release(handle);
        return 1;
    }
    if register_gate(*next_slot, 9) {
        release(handle);
        *next_slot += 1;
        return 1;
    }
    0
}

// ===========================================================================
// 0x00430CD0 - three-slot distance-60 trigger
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub430cd0Entry {
    pub slot_tick: i32,
    pub pos: [f32; 3],
    pub distance: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub430cd0Slot {
    pub active: bool,
    pub entries: [Sub430cd0Entry; 3],
}

pub fn sub_430cd0_upgrade(
    tick: i32,
    slots: &mut [Sub430cd0Slot],
    mode_one: bool,
    trig: &mut dyn FnMut() -> ([f32; 3], [f32; 3]),
    emit: &mut dyn FnMut(u32, u32, &[f32; 3]),
) -> i32 {
    let _trig = trig();
    let mut marked = false;
    let mut result = 0;
    for (i, slot) in slots.iter_mut().take(4).enumerate() {
        result = i as i32;
        if !slot.active {
            continue;
        }
        for (j, entry) in slot.entries.iter().enumerate() {
            if tick + 60 > entry.slot_tick {
                continue;
            }
            if sub_430cd0_mark(marked, true, entry.distance, mode_one) {
                marked = true;
            }
            if marked {
                emit(i as u32, j as u32, &entry.pos);
            }
        }
    }
    result
}

// ===========================================================================
// 0x00445090 - save-slot load gate and file flow
// ===========================================================================

pub trait Sub445090Host {
    fn sub_4442a0(&mut self);
    fn player_name(&mut self) -> String;
    fn sub_444fd0(&mut self) -> bool;
    fn sub_4f7340(&mut self, path: &str);
    fn sub_4fcad0(&mut self);
    fn sub_508d70(&mut self) -> bool;
    fn sub_4448d0(&mut self, a3: i32);
    fn sub_444880(&mut self);
    fn sub_4194f0(&mut self);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub445090State {
    pub limit: i32,
    pub mode: i32,
    pub field126: u32,
    pub saved_285: u32,
}

pub fn sub_445090_upgrade(
    state: &mut Sub445090State,
    host: &mut dyn Sub445090Host,
    a2: i32,
    a3: i32,
    player_record_name_present: bool,
) -> i32 {
    if a3 >= state.limit {
        return 0;
    }
    host.sub_4442a0();
    state.saved_285 = a2 as u32;
    let base = host.player_name();
    let stage = if state.mode == 4 && player_record_name_present {
        format!("{}p{}", base, a3)
    } else {
        format!("{}p", base)
    };
    let path = format!("{}.txt", stage);
    if host.sub_444fd0() {
        return -1;
    }
    host.sub_4f7340(&path);
    if state.field126 & 0x40 == 0 {
        host.sub_4fcad0();
    }
    host.sub_4f7340(&path);
    if host.sub_508d70() {
        return -1;
    }
    host.sub_4f7340(&path);
    host.sub_4448d0(a3);
    host.sub_444880();
    host.sub_4f7340(&path);
    host.sub_4194f0();
    0
}

// ===========================================================================
// 0x0044BB90 - steering assist counters and per-wheel dispatch
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub44bb90Call {
    Object,
    Action(i32),
    Clear2556(i32),
    Suppress(i32),
    Update { slot: i32, speed: f32 },
    Finish,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub44bb90State {
    pub flag_1449: u8,
    pub word_420: u16,
    pub speed_128: f32,
    pub pending_2572: u32,
    pub count_2576: i32,
    pub bytes_2508: [u8; 4],
    pub bytes_2560: [u8; 4],
    pub values_2492: [f32; 4],
}

pub fn sub_44bb90_upgrade(
    state: &mut Sub44bb90State,
    threshold: f64,
    finish_value: i32,
    emit: &mut dyn FnMut(Sub44bb90Call),
) -> i32 {
    if state.flag_1449 & 1 != 0 {
        state.count_2576 += 1;
    } else {
        state.pending_2572 = 0;
        state.count_2576 = 0;
    }
    if state.word_420 == 0
        && f64::from(state.speed_128) > threshold
        && state.pending_2572 != 0
        && state.count_2576 < 3
    {
        if state.count_2576 == 1 {
            emit(Sub44bb90Call::Object);
        }
        for bit in 0..4 {
            if state.pending_2572 & (1 << bit) != 0 {
                emit(Sub44bb90Call::Action(bit));
            }
        }
    }
    for i in 0..4 {
        state.bytes_2560[i] = 0;
        emit(Sub44bb90Call::Clear2556(i as i32));
        if state.word_420 != 0 || f64::from(state.speed_128) < threshold {
            emit(Sub44bb90Call::Suppress(i as i32));
            state.bytes_2508[i] = 0;
            state.values_2492[i] = 0.0;
        } else {
            emit(Sub44bb90Call::Update {
                slot: i as i32,
                speed: state.speed_128,
            });
            state.values_2492[i] = state.speed_128;
        }
    }
    emit(Sub44bb90Call::Finish);
    finish_value
}

// ===========================================================================
// 0x00450D70 - find or reserve a table entry
// ===========================================================================

pub fn sub_450d70_upgrade(
    a1: i32,
    table_kind: i32,
    a2: [i32; 2],
    first_key_check: bool,
    entry: &mut dyn FnMut(i32) -> Option<[i32; 2]>,
    on_reset: &mut dyn FnMut(),
    on_empty: &mut dyn FnMut(i32),
    commit: &mut dyn FnMut() -> i32,
) -> i32 {
    if table_kind > 1 && a2[1] < 1 {
        return 0;
    }
    if a1 == 1 && first_key_check {
        on_reset();
    }
    let mut first_empty: Option<i32> = None;
    let mut i = 1i32;
    loop {
        let Some(e) = entry(i) else {
            if first_empty.is_none() {
                on_empty(i);
            }
            let _ = commit();
            return 1;
        };
        if e[0] != 0 {
            let v8 = a2[0] == e[0];
            let v9 = table_kind <= 1 || a2[1] == e[1];
            if v8 && v9 {
                return if commit() == 0 { 0 } else { 1 };
            }
        } else if first_empty.is_none() {
            first_empty = Some(i);
        }
        i += 1;
    }
}

// ===========================================================================
// 0x0045FFA0 - results panel geometry and colour list
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub45ffa0Call {
    SetRect { a: i32, b: i32, c: i32, d: i32 },
    Fill([i32; 4]),
    Prepare,
    SetScale(f32),
    TextRect(i32, i32),
    Text,
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub45ffa0State {
    pub word_82650e: u16,
    pub dword_826518: u32,
    pub flag_6817ec: i32,
    pub word_681714: u16,
}

pub fn sub_45ffa0_upgrade(
    state: &mut Sub45ffa0State,
    probe_135_281: &mut dyn FnMut() -> bool,
    hidden_480190: &mut dyn FnMut() -> bool,
    emit: &mut dyn FnMut(Sub45ffa0Call),
) -> i32 {
    if state.word_82650e != 0 || state.dword_826518 == 0 {
        return 0;
    }
    emit(Sub45ffa0Call::SetRect {
        a: 281,
        b: 416,
        c: 151,
        d: 490,
    });
    emit(Sub45ffa0Call::Fill([0x7F00_0008; 4]));
    for k in 0..14 {
        let color = if k % 2 == 0 { -16777152 } else { -16777208 };
        emit(Sub45ffa0Call::Fill([color; 4]));
    }
    if !probe_135_281() || hidden_480190() {
        state.flag_6817ec = 0;
    } else {
        if state.word_82650e == 0 && state.dword_826518 != 0 {
            state.flag_6817ec = 1;
        } else {
            state.flag_6817ec = 0;
            state.word_681714 = 0;
        }
        for _ in 0..4 {
            emit(Sub45ffa0Call::Fill([-1; 4]));
        }
    }
    emit(Sub45ffa0Call::Prepare);
    emit(Sub45ffa0Call::SetScale(0.60000002));
    emit(Sub45ffa0Call::TextRect(151, 279));
    emit(Sub45ffa0Call::Text);
    emit(Sub45ffa0Call::Finish);
    0
}

// ===========================================================================
// 0x004509D0 - build the car-selection menu rows
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4509d0Row {
    pub tag: i32,
    pub word: u16,
    pub color: i32,
    pub fill_word: u16,
    pub sort_slot: i32,
    pub extra: i32,
    pub name: String,
}

pub fn sub_4509d0_upgrade(
    rows: &mut Vec<Sub4509d0Row>,
    count: i32,
    fill_word: u16,
    mode: i32,
    s4510f0: &mut dyn FnMut(Option<i32>) -> i32,
    qsort: &mut dyn FnMut(&mut Vec<Sub4509d0Row>),
    s473450: &mut dyn FnMut() -> i32,
    s472590: &mut dyn FnMut() -> String,
    s477220: &mut dyn FnMut(),
) -> i32 {
    rows.clear();
    for i in 0..count {
        let _ = s4510f0(None);
        rows.push(Sub4509d0Row {
            tag: i + 2582,
            word: 1,
            color: -15041429,
            fill_word,
            sort_slot: i,
            extra: 0,
            name: String::new(),
        });
    }
    qsort(rows);
    let mut result = count;
    for i in 0..rows.len() {
        let key = i32::from(rows[i].fill_word);
        result = s4510f0(Some(key));
        rows[i].extra = s473450();
        rows[i].name = s472590();
    }
    if mode == 4 {
        result = s4510f0(Some(-1));
        if result == 0 {
            s477220();
            return 0;
        }
    }
    result
}

// ===========================================================================
// 0x0046D4A0 - mouse device initialisation tail
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46d4a0State {
    pub initialized: bool,
    pub fswap: u32,
    pub event: u32,
    pub buffer: u32,
    pub swapped: bool,
    pub dword_689518: i32,
    pub dword_68951c: i32,
}

pub fn sub_46d4a0_upgrade(
    state: &mut Sub46d4a0State,
    init: &mut dyn FnMut() -> bool,
    swap_mouse: &mut dyn FnMut(bool) -> bool,
    create_device: &mut dyn FnMut() -> Option<u32>,
    set_buffer: &mut dyn FnMut(u32) -> bool,
    probe_input: &mut dyn FnMut() -> bool,
    create_event: &mut dyn FnMut() -> u32,
    set_event: &mut dyn FnMut(u32, u32) -> bool,
    set_desc: &mut dyn FnMut(u32, [i32; 5]) -> bool,
    alloc32: &mut dyn FnMut() -> u32,
    set_callback: &mut dyn FnMut(u32),
    release: &mut dyn FnMut(),
    send_mouse: &mut dyn FnMut(i32, i32),
) -> i32 {
    if !state.initialized {
        if !init() {
            return 0;
        }
        state.initialized = true;
    }
    if state.fswap == 0 {
        state.swapped = swap_mouse(true);
        if !state.swapped {
            swap_mouse(false);
        }
        let Some(handle) = create_device() else {
            return 0;
        };
        state.fswap = handle;
        if !set_buffer(handle) {
            return 0;
        }
        if !probe_input() {
            return 0;
        }
        let ev = create_event();
        state.event = ev;
        if ev == 0 {
            return 0;
        }
        if !set_event(handle, ev) {
            return 0;
        }
        if !set_desc(handle, [20, 16, 0, 0, 32]) {
            return 0;
        }
        state.buffer = alloc32();
        set_callback(32);
    }
    if state.fswap != 0 {
        release();
    }
    state.dword_689518 = 0;
    state.dword_68951c = 0;
    send_mouse(480, 0);
    1
}

// ===========================================================================
// 0x00462970 - car-selection list sum
// ===========================================================================

pub trait Sub462970Host {
    fn sub_488fb0(&mut self);
    fn sub_489410(&mut self);
    fn sub_4891c0(&mut self, a: i32, b: i32);
    fn sub_4892c0(&mut self, value: f32);
    fn sub_489360(&mut self, i: i32, v9: i32);
    fn sub_451ad0(&mut self) -> i32;
    fn sub_451a10(&mut self) -> i32;
    fn sub_473450(&mut self);
    fn sub_472590(&mut self) -> u32;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub462970State {
    pub kind: i32,
    pub entries: [f32; 8],
    pub sum_593c4e: u32,
    pub node_a_80: bool,
    pub node_b_80: bool,
    pub dword_5b236c_88: i32,
    pub dword_5b22a8_88: u32,
}

pub fn sub_462970_upgrade(state: &mut Sub462970State, host: &mut dyn Sub462970Host) -> i32 {
    host.sub_488fb0();
    host.sub_488fb0();
    if state.kind != 2 {
        host.sub_489410();
        host.sub_4891c0(510, 0);
        host.sub_489410();
        host.sub_4891c0(238, 1);
        host.sub_4892c0(state.entries[2]);
    }
    state.dword_5b236c_88 = host.sub_451ad0();
    let v10 = host.sub_451a10();
    state.dword_5b22a8_88 = 0x0059_3C4E;
    state.node_a_80 = true;
    state.node_b_80 = true;
    if state.kind == 2 {
        state.node_a_80 = false;
        state.node_b_80 = false;
    } else {
        let mut sum = 0.0f32;
        let mut i = 0usize;
        while i < 8 && state.entries[i + 8 - 8] != 0.0 && state.entries[i].abs() != 0.0 {
            host.sub_489410();
            if i != 0 || v10 == 0 {
                host.sub_489360(i as i32, 0);
                host.sub_4892c0(state.entries[i]);
                sum += state.entries[i];
            } else {
                host.sub_473450();
                let p = host.sub_472590();
                state.sum_593c4e = p;
            }
            i += 1;
        }
        if state.kind != 2 {
            host.sub_4892c0(sum);
        }
    }
    0
}

// ===========================================================================
// 0x0046F020 - device release dispatch
// ===========================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub46f020State {
    pub active: bool,
    pub fswap: u32,
    pub handle18: u32,
    pub handles: [u32; 16],
}

pub fn sub_46f020_upgrade(
    state: &Sub46f020State,
    a1: i32,
    release: &mut dyn FnMut(u32),
    tail: &mut dyn FnMut() -> i32,
    recurse: &mut dyn FnMut() -> i32,
) -> i32 {
    if !state.active {
        return 0;
    }
    if a1 == 19 {
        let a = recurse();
        let b = recurse();
        let c = recurse();
        return c + (b + a);
    }
    if a1 == 16 {
        let mut v3 = 0;
        for i in 0..16 {
            if state.handles[i] != 0 {
                release(state.handles[i]);
                if tail() != 0 {
                    v3 += 1;
                }
            }
        }
        return v3;
    }
    if a1 == 17 {
        if state.fswap != 0 {
            release(state.fswap);
            return tail();
        }
        return 0;
    }
    if a1 == 18 {
        if state.handle18 != 0 {
            release(state.handle18);
            return tail();
        }
        return 0;
    }
    if a1 > 19 {
        return 0;
    }
    if a1 >= 0 && a1 < 16 && state.handles[a1 as usize] != 0 {
        release(state.handles[a1 as usize]);
        return tail();
    }
    0
}

// ===========================================================================
// 0x0046F430 - device percentage get/set
// ===========================================================================

pub fn sub_46f430_upgrade(
    id: i32,
    channel: i32,
    second_branch: bool,
    percent: i32,
    has_device: bool,
    legacy_value: i32,
    on_get: &mut dyn FnMut(i32, i32) -> i32,
    on_set: &mut dyn FnMut([i32; 4], i32) -> i32,
) -> i32 {
    if id >= 16 || id < 0 || channel > 8 || !has_device {
        return -1;
    }
    let mut record = [20, 16, 0, 0];
    if channel != 8 {
        record[2] = legacy_value;
        record[3] = 1;
    }
    let code = if second_branch { 6 } else { 5 };
    if second_branch {
        return if on_get(id, code) >= 0 { 0 } else { -1 };
    }
    let clamped = if percent < 0 {
        0
    } else if percent > 100 {
        100
    } else {
        percent
    };
    record[3] = 100 * clamped;
    if on_set(record, code) >= 0 {
        100 * clamped / 100
    } else {
        -1
    }
}

// ===========================================================================
// 0x00442AB0 - car menu row marking
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub442ab0Car {
    pub flags: u8,
    pub color: i32,
    pub field88: i32,
}

pub fn sub_442ab0_upgrade(
    mode: i32,
    total: i32,
    excluded: i32,
    stop_before: &mut dyn FnMut(i32) -> bool,
    field88_of: &mut dyn FnMut(i32) -> i32,
    cars: &mut [Sub442ab0Car],
) -> i32 {
    let n = cars.len().min(12);
    if mode < 5 && mode != 0 {
        let mut j = 0i32;
        let mut i = 0usize;
        while i < n {
            while j < total {
                if stop_before(j) {
                    break;
                }
                j += 1;
            }
            if j >= total {
                break;
            }
            cars[i].color = if j == excluded { -13305387 } else { -15041429 };
            cars[i].field88 = field88_of(j);
            j += 1;
            cars[i].flags &= 0x7E;
            i += 1;
        }
        for car in cars.iter_mut().take(n).skip(i) {
            car.flags |= 0x80;
        }
    } else {
        for car in cars.iter_mut().take(n) {
            car.flags |= 0x80;
        }
    }
    12
}

// ===========================================================================
// 0x00462270 - basis transform and velocity integration
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Sub462270State {
    pub pos_20: [f32; 3],
    pub basis_52: [f32; 9],
    pub vel_88: [f32; 3],
    pub local_728: [f32; 3],
    pub local_764: [f32; 3],
    pub fields_740: [f32; 3],
    pub fields_776: [f32; 3],
    pub out_788: [f32; 3],
    pub out_800: [f32; 2],
    pub v808: f32,
    pub v812: f32,
}

pub fn sub_462270_upgrade(
    state: &mut Sub462270State,
    transpose_basis: &[f32; 9],
    yaw_from_z: &mut dyn FnMut(f32) -> f32,
    derive_xy: &mut dyn FnMut(f32, &mut [f32; 2]),
    similarity: &mut dyn FnMut(&Sub462270State) -> f32,
    physics: &mut dyn FnMut(&mut Sub462270State),
    pre_finish: &mut dyn FnMut(&mut Sub462270State),
    finish: &mut dyn FnMut(&Sub462270State) -> i32,
) -> i32 {
    state.fields_776 = [0.0; 3];
    state.fields_740 = [0.0; 3];
    let t = *transpose_basis;
    let p = state.pos_20;
    state.out_788 = [
        p[0] * t[0] + p[1] * t[3] + p[2] * t[6],
        p[0] * t[1] + p[1] * t[4] + p[2] * t[7],
        p[0] * t[2] + p[1] * t[5] + p[2] * t[8],
    ];
    state.v808 = yaw_from_z(state.out_788[2]);
    let mut xy = [0.0f32; 2];
    derive_xy(state.v808, &mut xy);
    state.out_800 = xy;
    let sim = similarity(state);
    state.v812 = 1.0 - sim;
    physics(state);
    pre_finish(state);
    let f = state.fields_776;
    let b = state.basis_52;
    state.local_764 = [
        f[0] * b[0] + f[1] * b[3] + f[2] * b[6],
        f[0] * b[1] + f[1] * b[4] + f[2] * b[7],
        f[0] * b[2] + f[1] * b[5] + f[2] * b[8],
    ];
    let g = state.fields_740;
    state.local_728 = [
        g[0] * b[0] + g[1] * b[3] + g[2] * b[6],
        g[0] * b[1] + g[1] * b[4] + g[2] * b[7],
        g[0] * b[2] + g[1] * b[5] + g[2] * b[8],
    ];
    let k = f32::from_bits(0x3D00_0000); // flt_593C25 = 0.03125
    for i in 0..3 {
        state.pos_20[i] += state.local_764[i] * k;
        state.vel_88[i] += state.local_728[i] * k;
    }
    finish(state)
}

// ===========================================================================
// 0x00447390 - draw-list call sequence
// ===========================================================================

pub fn sub_447390_upgrade(
    dword_7c3d38: bool,
    dword_741ba8: u32,
    dword_8287c0: u32,
    dword_8287c8: u32,
    a12: bool,
    field276_allowed: &mut dyn FnMut() -> bool,
    available: &mut dyn FnMut() -> bool,
    call: &mut dyn FnMut(bool, i32, u32),
    finish: &mut dyn FnMut(i32) -> u64,
) -> u64 {
    let v19: i32 = if dword_7c3d38 { dword_741ba8 as i32 } else { 0 };
    if a12 || (dword_8287c0 & 1) == 0 {
        for _ in 0..2 {
            if available() {
                call(false, 0, 0);
            }
        }
        for _ in 0..2 {
            if available() {
                call(true, 0, 0);
            }
        }
    }
    for _ in 0..2 {
        if available() && field276_allowed() {
            call(true, 0, v19 as u32);
        }
    }
    for _ in 0..2 {
        if available() {
            call(false, 0, v19 as u32);
        }
    }
    if dword_8287c8 != 0 {
        for _ in 0..2 {
            if available() {
                call(true, 0, 0);
            }
        }
    }
    for _ in 0..4 {
        if available() {
            call(true, 0, 0);
        }
    }
    if available() {
        call(true, 0, v19 as u32);
    }
    if !a12 && available() {
        call(true, 0, v19 as u32);
    }
    finish(v19)
}

// ===========================================================================
// 0x00462030 - angular target, drag and speed update
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Sub462030State {
    pub flag_816: i32,
    pub state_704: i32,
    pub angle_24: f32,
    pub accum_780: f32,
    pub cos_arg_812: f32,
    pub speed_220_bits: i32,
    pub index_716: i32,
    pub index_712: i32,
    pub yaw_748: f32,
    pub pitch_740: f32,
    pub value_800: f32,
    pub value_804: f32,
    pub value_788: f32,
    pub value_796: f32,
    pub value_776: f32,
    pub value_784: f32,
    pub value_20: f32,
    pub value_28: f32,
}

pub fn sub_462030_upgrade(
    state: &mut Sub462030State,
    yaw_scale_5b2154: f64,
    before_high: &mut dyn FnMut(&mut Sub462030State),
) {
    if state.flag_816 != 0 {
        let mut v10 = match state.state_704 {
            -2 => 8.0 - state.angle_24,
            -1 => 3.0 - state.angle_24,
            0 => -state.angle_24,
            1 => -2.0 - state.angle_24,
            2 => -7.0 - state.angle_24,
            _ => 0.0,
        };
        let hi = f32::from_bits(0x40E0_0000); // 7.0
        let lo = f32::from_bits(0x40F9_999A); // 7.8
        if f64::from(v10) <= f64::from(hi) {
            if -lo > v10 {
                v10 = -lo;
            }
        } else {
            v10 = hi;
        }
        let v11 = v10 + f32::from_bits(0x411C_F5C3); // 9.81
        let v1 = state.accum_780 + v11;
        state.accum_780 = v1;
        let _ = state.cos_arg_812;
        let v14 = v1;
        if f64::from(v14) > f64::from_bits(0x3FE3_3333_3333_3333) {
            state.accum_780 = ((1.0 - f64::from(v14)) / f64::from(v14) * f64::from(v11)
                + f64::from(state.accum_780)) as f32;
        }
    }
    if state.speed_220_bits >= 0x3F19_999A {
        before_high(state);
        before_high(state);
        state.yaw_748 =
            (yaw_scale_5b2154 * f64::from(state.index_716) + f64::from(state.yaw_748)) as f32;
        state.pitch_740 =
            (yaw_scale_5b2154 * f64::from(state.index_712) + f64::from(state.pitch_740)) as f32;
        state.pitch_740 = (f64::from(state.pitch_740)
            - f64::from(f32::from_bits(0x3F33_3333)) * f64::from(state.value_800))
            as f32;
        state.yaw_748 = (f64::from(state.yaw_748)
            - f64::from(f32::from_bits(0x3F33_3333)) * f64::from(state.value_804))
            as f32;
        let v12 = f32::from_bits(0x3D23_D70A) * state.value_788;
        state.value_776 =
            (f64::from(state.value_776) - f64::from(state.value_788.abs()) * f64::from(v12)) as f32;
        let v13 = f32::from_bits(0x3A83_126F) * state.value_796;
        state.value_784 =
            (f64::from(state.value_784) - f64::from(state.value_796.abs()) * f64::from(v13)) as f32;
    } else {
        state.value_20 *= 0.89999998;
        state.value_28 *= 0.89999998;
    }
}

// ===========================================================================
// 0x00440300 - camera slot placement and selection
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Sub440300State {
    pub field84: f32,
    pub id_336: i32,
    pub pos_20: [f32; 3],
    pub parent_pos: [f32; 3],
    pub basis_44: [f32; 9],
    pub dword_7c4bec: i32,
    pub dword_7c4d4c: i32,
    pub dword_7c4d28: i32,
    pub dword_853b14: i32,
}

pub fn sub_440300_upgrade(
    state: &mut Sub440300State,
    query_220: &mut dyn FnMut(i32, &mut [f32; 3], &mut [f32; 9]),
    alive_41f360: &mut dyn FnMut(i32) -> bool,
    release_41eb40: &mut dyn FnMut(i32),
    pick_41f170: &mut dyn FnMut(&mut [f32; 3], &mut [f32; 9]),
    racers: &[Sub440300Racer],
    open_camera: &mut dyn FnMut(i32) -> i32,
    first_activate: &mut dyn FnMut() -> i32,
) -> i32 {
    state.field84 = 1.2f32;
    if state.id_336 != -1 {
        let mut v9 = [0.0f32; 3];
        let mut v6 = [0.0f32; 9];
        query_220(state.id_336, &mut v9, &mut v6);
        if alive_41f360(state.id_336) {
            return finish_place(state, v9, v6);
        }
        release_41eb40(state.id_336);
        state.id_336 = -1;
        if state.dword_7c4bec > 1 {
            let mut last = 0;
            for (i, r) in racers.iter().enumerate() {
                last = i as i32;
                let cond = ((r.flag_504 & 4 == 0 || state.dword_7c4bec <= 1 || !r.word_8264fc)
                    && r.field_684 == 0
                    && (r.flag_504 as i8) >= 0
                    && (r.flag_504 & 1) != 0);
                if cond {
                    state.dword_7c4d28 = i as i32;
                    let result = open_camera(i as i32);
                    if state.dword_853b14 == 0 {
                        let _ = first_activate();
                        state.dword_853b14 = 1;
                    }
                    return result;
                }
            }
            return last;
        }
    }
    let mut v12 = [0.0f32; 3];
    let mut v7 = [0.0f32; 9];
    pick_41f170(&mut v12, &mut v7);
    let k = f32::from_bits(0x3780_0000);
    let v9 = [v12[0] * k, v12[1] * k, v12[2] * k];
    let mut v6 = [0.0f32; 9];
    for i in 0..9 {
        v6[i] = v7[i] * k;
    }
    finish_place(state, v9, v6)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub440300Racer {
    pub flag_504: u8,
    pub field_684: i32,
    pub word_8264fc: bool,
}

fn finish_place(state: &mut Sub440300State, v9: [f32; 3], v6: [f32; 9]) -> i32 {
    for i in 0..3 {
        state.pos_20[i] = state.parent_pos[i] + v9[i];
    }
    state.basis_44 = v6;
    0
}

// ===========================================================================
// 0x0044E150 - per-racer speed, route and side flag update
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct Sub44e150Racer {
    pub active: bool,
    pub field_248: i32,
    pub word_320: u16,
    pub field_352: f32,
    pub field_360: f32,
    pub field_488: i32,
    pub field_508: i32,
    pub field_520: i32,
    pub field_532: f32,
    pub field_1364: i32,
    pub field_1476: i32,
    pub field_2072: f32,
    pub field_2080: f32,
    pub field_2084: f32,
    pub normal_248: [f32; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub44e150State {
    pub racers: Vec<Sub44e150Racer>,
    pub dword_7c4cf0: i32,
    pub dword_7c4d24: i32,
    pub dword_8290a8: i32,
}

pub fn sub_44e150_upgrade(
    state: &mut Sub44e150State,
    a1: i32,
    accel: &mut dyn FnMut(&Sub44e150Racer) -> f32,
    speed: &mut dyn FnMut() -> f64,
    route: &mut dyn FnMut(i32, f32) -> i32,
    touch_352_360: &mut dyn FnMut(f32, f32),
    lateral: &mut dyn FnMut(&Sub44e150Racer) -> f32,
    step: &mut dyn FnMut(&mut Sub44e150Racer),
    after_step: &mut dyn FnMut(&mut Sub44e150Racer),
    finish: &mut dyn FnMut(),
) -> i32 {
    for i in 0..state.racers.len() {
        let mut r = state.racers[i].clone();
        if !r.active {
            continue;
        }
        r.field_532 = accel(&r);
        let v2 = speed();
        r.field_2072 = v2 as f32;
        r.field_1476 = route(r.field_248, r.field_2072);
        touch_352_360(r.field_352, r.field_360);
        r.field_520 = (v2 * 1024.0) as i32;
        r.field_2080 = lateral(&r);
        r.field_2084 = r.field_2080.abs();
        let n = r.normal_248;
        let dot = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
        r.field_1364 = i32::from(dot <= 0.0) ^ state.dword_7c4cf0;
        if r.word_320 != 0 {
            let old = r.field_508;
            step(&mut r);
            if old != r.field_508 && state.dword_7c4d24 == r.field_488 {
                state.dword_8290a8 = r.field_508;
            }
            after_step(&mut r);
        }
        state.racers[i] = r;
    }
    finish();
    a1
}

// ===========================================================================
// 0x00466530 - missing-step mission cost gate
// ===========================================================================

pub trait Sub466530Host {
    fn sub_4510f0(&mut self) -> i32;
    fn sub_49c5f0(&mut self) -> [f32; 4];
    fn slot_count(&mut self) -> i32;
    fn sub_475e20(&mut self) -> i32;
    fn sub_476bf0(&mut self) -> i32;
    fn sub_49f820(&mut self, value: f32);
    fn text_ptr(&mut self, which: i32) -> u32;
    fn fill_text(&mut self, ptr: u32);
    fn sub_481e40(&mut self, value: i32);
    fn sub_481a00(&mut self);
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub466530State {
    pub dword_682520: i32,
    pub dword_6824c0: u32,
    pub dword_6824c4: u32,
    pub dword_6824c8: u32,
    pub dword_6824cc: u32,
    pub text_ready: bool,
    pub v13_2: i32,
    pub required: i32,
}

pub fn sub_466530_upgrade(
    state: &mut Sub466530State,
    host: &mut dyn Sub466530Host,
    a1: i32,
) -> i32 {
    let values = host.sub_49c5f0();
    let _slot_info = host.sub_4510f0();
    let sum = values[0] + values[1] + values[2] + values[3];
    if sum <= 0.0 {
        let mut required = 0i32;
        let slots = host.slot_count();
        for i in 1..=state.dword_682520 + 1 {
            if slots < i {
                required += host.sub_475e20();
            }
        }
        state.required = required;
        if host.sub_476bf0() < required {
            state.dword_6824c0 = host.text_ptr(0);
            state.dword_6824c4 = 0;
            host.sub_481e40(0);
            return 2;
        }
        host.sub_49f820(required as f32);
        let p = host.text_ptr(1);
        host.fill_text(p);
        state.dword_6824c0 = host.text_ptr(2);
        state.dword_6824c4 = p;
        state.dword_6824c8 = host.text_ptr(3);
        state.dword_6824cc = host.text_ptr(4);
        host.sub_481a00();
        state.v13_2 = a1 + 1;
        state.text_ready = true;
    } else {
        state.dword_6824c0 = host.text_ptr(0);
        state.dword_6824c4 = 0;
        host.sub_481e40(0);
    }
    2
}

// ===========================================================================
// 0x00449960 - four-slot axis replacement
// ===========================================================================

pub fn sub_449960_upgrade(
    axis: [f32; 3],
    anchor: [f32; 3],
    offset_delta: [f32; 3],
    old_y: [f32; 4],
    transform: &mut dyn FnMut(usize, [f32; 3]) -> [f32; 3],
) -> ([f32; 3], [[f32; 3]; 4], [f32; 4]) {
    let prepared = sub_449960_prepare(axis, anchor, offset_delta);
    let (placed, delta) = sub_449960_apply(old_y, |i| transform(i, prepared.offsets).to_owned());
    (prepared.offsets, placed, delta)
}

// ===========================================================================
// 0x0045D740 - billboard candidates and projected draw
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub45d740Record {
    pub pos: [f32; 3],
    pub field_24: [f32; 3],
    pub field_48: u32,
    pub field_56: u32,
    pub scale_60: f32,
    pub field_64: u32,
    pub field_68: [f32; 3],
    pub field_92: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub45d740Call {
    Draw {
        id: u32,
        field_56: u32,
        scale_60: f32,
        field_64: u32,
        tint_bits: u32,
    },
    Project,
}

pub fn sub_45d740_upgrade(
    state: &mut Sub45d740State,
    distance: &mut dyn FnMut(&[f32; 3]) -> f32,
    emit: &mut dyn FnMut(Sub45d740Call),
) -> i32 {
    let mut result = 0;
    for i in 0..state.records.len().min(state.count.max(0) as usize) {
        result = i as i32;
        let rec = state.records[i];
        if rec.field_92 == 0 || rec.field_48 == 0 {
            continue;
        }
        let v18 = [
            rec.pos[0] + rec.field_24[0] * rec.scale_60,
            rec.pos[1] + rec.field_24[1] * rec.scale_60,
            rec.pos[2] + rec.field_24[2] * rec.scale_60,
        ];
        let len = (v18[0] * v18[0] + v18[1] * v18[1] + v18[2] * v18[2]).sqrt();
        let v26 = len + state.margin_156;
        let measured = distance(&v18);
        if measured < v26 {
            emit(Sub45d740Call::Draw {
                id: state.id_32,
                field_56: rec.field_56,
                scale_60: rec.scale_60,
                field_64: rec.field_64,
                tint_bits: 1063172178,
            });
            emit(Sub45d740Call::Project);
            state.post_106 = 0.0;
        }
    }
    result
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub45d740State {
    pub count: i32,
    pub records: Vec<Sub45d740Record>,
    pub id_32: u32,
    pub margin_156: f32,
    pub post_106: f32,
}

// ===========================================================================
// 0x004497D0 - angle blend and strength floor/ceiling
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4497d0Input {
    pub short_index: bool,
    pub v18: f32,
    pub field_653: f32,
    pub field_651: f32,
    pub field_314: f32,
    pub field_313: f32,
    pub v20: f32,
    pub floor: f32,
}

pub fn sub_4497d0_upgrade(input: &Sub4497d0Input) -> (f32, f32) {
    let angle = sub_4497d0_angle(input.v18, input.field_653, input.field_651);
    let strength = sub_4497d0_strength(
        input.short_index,
        input.field_314,
        input.field_313,
        input.v20,
        input.v18,
        input.floor,
    );
    (angle, strength)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_432fe0_full_depth_return() {
        assert_eq!(sub_432fe0_upgrade(0), (931135616, 65535.0));
        assert_eq!(sub_432fe0_upgrade(1_065_353_216), (1_065_353_216, 1.0));
        assert_eq!(
            sub_432fe0_upgrade(931_135_617),
            (931_135_617, 1.0 / f32::from_bits(931_135_617))
        );
    }

    #[test]
    fn sub_433ea0_full_buffer_boundary() {
        assert!(sub_433ea0_upgrade(1, 1000, 100, 1092));
        assert!(!sub_433ea0_upgrade(1, 1000, 100, 1091));
        assert!(sub_433ea0_upgrade(2, 1000, 100, 1284));
        assert!(sub_433ea0_upgrade(0, 100, 100, 0));
    }

    #[test]
    fn sub_436a20_full_type5_cull() {
        assert!(!sub_436a20_upgrade(1, 810_000.0, false));
        assert!(sub_436a20_upgrade(1, 810_000.0625, false));
        assert!(sub_436a20_upgrade(0, 0.0, true));
        assert!(sub_436a20_upgrade(2, 0.0, false));
        assert!(!sub_436a20_upgrade(2, 0.0, true));
    }

    #[test]
    fn sub_4584f0_full_clip_axis_order() {
        assert_eq!(sub_4584f0_upgrade(0xD), vec![(4, 1), (8, 1), (1, 0)]);
        assert_eq!(sub_4584f0_upgrade(0x13), vec![(0x10, 2), (1, 0), (2, 0)]);
        assert!(sub_4584f0_upgrade(0).is_empty());
    }

    #[test]
    fn sub_46bfd0_full_classification() {
        assert_eq!(sub_46bfd0_upgrade(0x10, 0, 0), (false, 0x10, false));
        assert_eq!(sub_46bfd0_upgrade(0x11, 1, 1), (true, 0x10, true));
        assert_eq!(sub_46bfd0_upgrade(1, 0, 0), (false, 0, true));
    }

    #[test]
    fn sub_430450_full_vector_transform() {
        assert_eq!(
            sub_430450_upgrade(
                [1.0, 2.0, 3.0],
                [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0]
            ),
            [2.0, 6.0, 12.0]
        );
        assert_eq!(
            sub_430450_upgrade(
                [1.0, 1.0, 1.0],
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
            ),
            [12.0, 15.0, 18.0]
        );
    }

    #[test]
    fn sub_46ef20_full_dispatch_and_faults() {
        let mut table = [0u32; 16];
        table[3] = 77;
        let probe_calls = RefCell::new(Vec::new());
        let invokes = RefCell::new(Vec::new());
        let log = RefCell::new(Vec::new());
        let mut probe = |a: i32| {
            probe_calls.borrow_mut().push(a);
            if a == -1 {
                1
            } else {
                9
            }
        };
        let mut invoke = |h: u32, p: i32| {
            invokes.borrow_mut().push((h, p));
            0
        };
        let mut push_log = |c: Sub46ef20Call| log.borrow_mut().push(c);
        let r = sub_46ef20_upgrade(&table, 5, 6, 3, 4, &mut probe, &mut invoke, &mut push_log);
        assert_eq!(r, 1);
        assert_eq!(*invokes.borrow(), vec![(77, 9)]);
        assert_eq!(*probe_calls.borrow(), vec![-1, 4]);
        assert_eq!(log.borrow().len(), 3);
        invokes.borrow_mut().clear();
        let mut probe = |a: i32| if a == -1 { 1 } else { 9 };
        let mut invoke = |_h: u32, _p: i32| 1;
        assert_eq!(
            sub_46ef20_upgrade(&table, 5, 6, 3, 4, &mut probe, &mut invoke, &mut |_| {}),
            0
        );
        let mut probe = |_a: i32| 0;
        let mut invoke = |_h: u32, _p: i32| 0;
        assert_eq!(
            sub_46ef20_upgrade(&table, 5, 6, 3, 4, &mut probe, &mut invoke, &mut |_| {}),
            0
        );
        let mut probe = |_a: i32| 1;
        let mut invoke = |h: u32, p: i32| {
            invokes.borrow_mut().push((h, p));
            0
        };
        let mut full = [0u32; 16];
        for i in 0..16 {
            full[i] = 100 + i as u32;
        }
        invokes.borrow_mut().clear();
        assert_eq!(
            sub_46ef20_upgrade(&full, 5, 6, 17, 4, &mut probe, &mut invoke, &mut |_| {}),
            1
        );
        assert_eq!(*invokes.borrow(), vec![(5, 1)]);
        invokes.borrow_mut().clear();
        assert_eq!(
            sub_46ef20_upgrade(&full, 5, 6, 18, 4, &mut probe, &mut invoke, &mut |_| {}),
            1
        );
        assert_eq!(*invokes.borrow(), vec![(6, 1)]);
        invokes.borrow_mut().clear();
        assert_eq!(
            sub_46ef20_upgrade(&full, 5, 6, 16, 4, &mut probe, &mut invoke, &mut |_| {}),
            1
        );
        assert_eq!(invokes.borrow().len(), 16);
    }

    #[test]
    fn sub_46f290_full_registration_classes() {
        for (hi, class) in [(4u8, 4i32), (6, 2), (9, 1), (0xFF, 1)] {
            let mut next = 0;
            let mut slots = Vec::new();
            let mut create = || Some(0x100);
            let mut cbs = |_h: u32| true;
            let mut gate = |_s: i32, _c: i32| false;
            let mut release = |_h: u32| panic!("no release");
            assert_eq!(
                sub_46f290_upgrade(
                    &mut next,
                    &mut slots,
                    hi,
                    &mut create,
                    &mut cbs,
                    &mut gate,
                    &mut release
                ),
                0
            );
            assert_eq!(slots[0].class, class);
            assert_eq!(next, 0);
        }
        let mut next = 0;
        let mut slots = Vec::new();
        let mut create = || None;
        let mut cbs = |_h: u32| true;
        let mut gate = |_s: i32, _c: i32| false;
        let mut release = |_h: u32| panic!("no handle");
        assert_eq!(
            sub_46f290_upgrade(
                &mut next,
                &mut slots,
                4,
                &mut create,
                &mut cbs,
                &mut gate,
                &mut release
            ),
            1
        );
        let mut create = || Some(7);
        let mut cbs = |_h: u32| false;
        let released = RefCell::new(Vec::new());
        let mut release = |h: u32| released.borrow_mut().push(h);
        assert_eq!(
            sub_46f290_upgrade(
                &mut next,
                &mut slots,
                4,
                &mut create,
                &mut cbs,
                &mut gate,
                &mut release
            ),
            1
        );
        assert_eq!(*released.borrow(), vec![7]);
        let mut cbs = |_h: u32| true;
        let mut gate = |s: i32, c: i32| {
            assert_eq!((s, c), (0, 9));
            true
        };
        assert_eq!(
            sub_46f290_upgrade(
                &mut next,
                &mut slots,
                6,
                &mut create,
                &mut cbs,
                &mut gate,
                &mut release
            ),
            1
        );
        assert_eq!(next, 1);
        assert_eq!(*released.borrow(), vec![7, 7]);
    }

    #[test]
    fn sub_430cd0_full_slot_loop_and_emit() {
        let mut slots = [Sub430cd0Slot::default(); 4];
        slots[0].active = true;
        slots[0].entries[0] = Sub430cd0Entry {
            slot_tick: 160,
            pos: [1.0, 2.0, 3.0],
            distance: 59.0,
        };
        slots[0].entries[1] = Sub430cd0Entry {
            slot_tick: 200,
            pos: [4.0, 5.0, 6.0],
            distance: 70.0,
        };
        slots[1].active = true;
        slots[1].entries[2] = Sub430cd0Entry {
            slot_tick: 300,
            pos: [7.0, 8.0, 9.0],
            distance: 59.0,
        };
        let mut trig = || ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let emits = RefCell::new(Vec::new());
        let mut emit = |s: u32, j: u32, p: &[f32; 3]| emits.borrow_mut().push((s, j, *p));
        let r = sub_430cd0_upgrade(100, &mut slots, false, &mut trig, &mut emit);
        assert_eq!(r, 3);
        assert_eq!(
            *emits.borrow(),
            vec![
                (0, 0, [1.0, 2.0, 3.0]),
                (0, 1, [4.0, 5.0, 6.0]),
                (1, 2, [7.0, 8.0, 9.0])
            ]
        );
        emits.borrow_mut().clear();
        let r = sub_430cd0_upgrade(101, &mut slots, false, &mut trig, &mut emit);
        assert_eq!(r, 3);
        assert_eq!(*emits.borrow(), vec![(1, 2, [7.0, 8.0, 9.0])]);
        let mut trig = || ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let mut emit = |s: u32, j: u32, p: &[f32; 3]| emits.borrow_mut().push((s, j, *p));
        let r = sub_430cd0_upgrade(101, &mut slots, true, &mut trig, &mut emit);
        assert_eq!(r, 3);
        assert_eq!(emits.borrow().len(), 2);
    }

    #[derive(Default)]
    struct Host445090 {
        calls: Vec<String>,
        name: String,
        fail_open: bool,
        fail_508d70: bool,
    }
    impl Sub445090Host for Host445090 {
        fn sub_4442a0(&mut self) {
            self.calls.push("4442A0".into());
        }
        fn player_name(&mut self) -> String {
            self.calls.push("472780".into());
            self.name.clone()
        }
        fn sub_444fd0(&mut self) -> bool {
            self.calls.push("444FD0".into());
            self.fail_open
        }
        fn sub_4f7340(&mut self, path: &str) {
            self.calls.push(format!("4F7340 {}", path));
        }
        fn sub_4fcad0(&mut self) {
            self.calls.push("4FCAD0".into());
        }
        fn sub_508d70(&mut self) -> bool {
            self.calls.push("508D70".into());
            self.fail_508d70
        }
        fn sub_4448d0(&mut self, a3: i32) {
            self.calls.push(format!("4448D0 {}", a3));
        }
        fn sub_444880(&mut self) {
            self.calls.push("444880".into());
        }
        fn sub_4194f0(&mut self) {
            self.calls.push("4194F0".into());
        }
    }

    #[test]
    fn sub_445090_full_save_flow_and_paths() {
        let mut host = Host445090 {
            name: "slot".into(),
            ..Default::default()
        };
        let mut state = Sub445090State {
            limit: 8,
            mode: 4,
            field126: 0,
            saved_285: 0,
        };
        assert_eq!(sub_445090_upgrade(&mut state, &mut host, 11, 8, true), 0);
        assert!(host.calls.is_empty());
        assert_eq!(sub_445090_upgrade(&mut state, &mut host, 11, 2, true), 0);
        assert_eq!(state.saved_285, 11);
        assert!(host.calls.contains(&"4F7340 slotp2.txt".to_string()));
        assert_eq!(
            host.calls
                .iter()
                .filter(|c| c.starts_with("4F7340"))
                .count(),
            4
        );
        assert!(host.calls.contains(&"4FCAD0".to_string()));
        assert!(host.calls.contains(&"4448D0 2".to_string()));
        assert_eq!(host.calls.last().unwrap(), "4194F0");
        host.calls.clear();
        let mut state2 = Sub445090State {
            limit: 8,
            mode: 0,
            field126: 0x40,
            saved_285: 0,
        };
        assert_eq!(sub_445090_upgrade(&mut state2, &mut host, 1, 0, false), 0);
        assert!(host.calls.contains(&"4F7340 slotp.txt".to_string()));
        assert!(!host.calls.contains(&"4FCAD0".to_string()));
        host.calls.clear();
        host.fail_open = true;
        assert_eq!(sub_445090_upgrade(&mut state2, &mut host, 1, 0, false), -1);
        host.fail_open = false;
        host.fail_508d70 = true;
        assert_eq!(sub_445090_upgrade(&mut state2, &mut host, 1, 0, false), -1);
    }

    #[test]
    fn sub_44bb90_full_counters_and_callbacks() {
        let mut state = Sub44bb90State {
            flag_1449: 1,
            word_420: 0,
            speed_128: 0.75,
            pending_2572: 3,
            count_2576: 0,
            ..Default::default()
        };
        let mut calls = Vec::new();
        let r = sub_44bb90_upgrade(&mut state, 0.5, 42, &mut |c| calls.push(c));
        assert_eq!(r, 42);
        assert_eq!(state.count_2576, 1);
        assert_eq!(calls[0], Sub44bb90Call::Object);
        assert_eq!(calls[1], Sub44bb90Call::Action(0));
        assert_eq!(calls[2], Sub44bb90Call::Action(1));
        assert!(calls.contains(&Sub44bb90Call::Update {
            slot: 3,
            speed: 0.75
        }));
        assert_eq!(calls.last(), Some(&Sub44bb90Call::Finish));
        assert_eq!(state.values_2492, [0.75; 4]);
        let mut calls = Vec::new();
        state.pending_2572 = 0;
        state.word_420 = 1;
        let _ = sub_44bb90_upgrade(&mut state, 0.5, 0, &mut |c| calls.push(c));
        assert_eq!(state.count_2576, 2);
        assert!(calls.contains(&Sub44bb90Call::Suppress(0)));
        assert_eq!(state.values_2492, [0.0; 4]);
        let mut calls = Vec::new();
        state.flag_1449 = 0;
        let _ = sub_44bb90_upgrade(&mut state, 0.5, 0, &mut |c| calls.push(c));
        assert_eq!(state.pending_2572, 0);
        assert_eq!(state.count_2576, 0);
    }

    #[test]
    fn sub_450d70_full_lookup_and_reserve() {
        let table = [[0, 0], [0, 0], [7, 8], [9, 9]];
        let resets = RefCell::new(0);
        let empties = RefCell::new(Vec::new());
        let commits = RefCell::new(0);
        let mut entry = |i: i32| if i < 4 { Some(table[i as usize]) } else { None };
        let mut reset = || *resets.borrow_mut() += 1;
        let mut empty = |i: i32| empties.borrow_mut().push(i);
        let mut commit = || {
            *commits.borrow_mut() += 1;
            1
        };
        let r = sub_450d70_upgrade(
            1,
            2,
            [7, 8],
            true,
            &mut entry,
            &mut reset,
            &mut empty,
            &mut commit,
        );
        assert_eq!(r, 1);
        assert_eq!((*resets.borrow(), *commits.borrow()), (1, 1));
        assert!(empties.borrow().is_empty());
        *commits.borrow_mut() = 0;
        let r = sub_450d70_upgrade(
            0,
            2,
            [7, 8],
            false,
            &mut entry,
            &mut reset,
            &mut empty,
            &mut commit,
        );
        assert_eq!(r, 1);
        assert_eq!(*commits.borrow(), 1);
        empties.borrow_mut().clear();
        let mut entry = |i: i32| if i < 4 { Some([0, 0]) } else { None };
        let r = sub_450d70_upgrade(
            0,
            0,
            [7, 8],
            false,
            &mut entry,
            &mut reset,
            &mut empty,
            &mut commit,
        );
        assert_eq!(r, 1);
        assert!(empties.borrow().is_empty());
        let mut entry = |_i: i32| -> Option<[i32; 2]> { None };
        let r = sub_450d70_upgrade(
            0,
            0,
            [7, 8],
            false,
            &mut entry,
            &mut reset,
            &mut empty,
            &mut commit,
        );
        assert_eq!(r, 1);
        assert_eq!(*empties.borrow(), vec![1]);
        let mut entry = |_i: i32| -> Option<[i32; 2]> { panic!("second key empty must return 0") };
        assert_eq!(
            sub_450d70_upgrade(
                0,
                2,
                [7, 0],
                false,
                &mut entry,
                &mut reset,
                &mut empty,
                &mut commit
            ),
            0
        );
    }

    #[test]
    fn sub_45ffa0_full_panel_sequence() {
        let mut state = Sub45ffa0State {
            word_82650e: 0,
            dword_826518: 1,
            flag_6817ec: 99,
            word_681714: 5,
        };
        let mut calls = Vec::new();
        let mut probe = || true;
        let mut hidden = || false;
        assert_eq!(
            sub_45ffa0_upgrade(&mut state, &mut probe, &mut hidden, &mut |c| calls.push(c)),
            0
        );
        assert_eq!(state.flag_6817ec, 1);
        assert_eq!(
            calls[0],
            Sub45ffa0Call::SetRect {
                a: 281,
                b: 416,
                c: 151,
                d: 490
            }
        );
        assert_eq!(calls[1], Sub45ffa0Call::Fill([0x7F000008; 4]));
        assert_eq!(calls[2], Sub45ffa0Call::Fill([-16777152; 4]));
        assert_eq!(calls[3], Sub45ffa0Call::Fill([-16777208; 4]));
        assert_eq!(
            calls
                .iter()
                .filter(|c| matches!(c, Sub45ffa0Call::Fill(v) if *v == [-1; 4]))
                .count(),
            4
        );
        assert_eq!(calls[calls.len() - 4], Sub45ffa0Call::SetScale(0.60000002));
        assert_eq!(*calls.last().unwrap(), Sub45ffa0Call::Finish);
        let mut calls = Vec::new();
        let mut probe = || false;
        let mut hidden = || false;
        assert_eq!(
            sub_45ffa0_upgrade(&mut state, &mut probe, &mut hidden, &mut |c| calls.push(c)),
            0
        );
        assert_eq!(state.flag_6817ec, 0);
        assert!(!calls
            .iter()
            .any(|c| matches!(c, Sub45ffa0Call::Fill(v) if *v == [-1; 4])));
        let mut state2 = Sub45ffa0State {
            word_82650e: 1,
            dword_826518: 1,
            flag_6817ec: 7,
            word_681714: 5,
        };
        let mut calls = Vec::new();
        assert_eq!(
            sub_45ffa0_upgrade(&mut state2, &mut probe, &mut hidden, &mut |c| calls.push(c)),
            0
        );
        assert!(calls.is_empty());
        assert_eq!(state2.flag_6817ec, 7);
    }

    #[test]
    fn sub_4509d0_full_row_build_and_mode4_tail() {
        let mut rows = Vec::new();
        let calls = RefCell::new(Vec::new());
        let mut s4510f0 = |a: Option<i32>| {
            calls.borrow_mut().push(a);
            match a {
                None => 0,
                Some(0) => 7,
                Some(1) => 8,
                Some(-1) => 0,
                _ => 9,
            }
        };
        let mut qsort = |rows: &mut Vec<Sub4509d0Row>| rows.reverse();
        let mut s473450 = || 55;
        let mut s472590 = || "name".to_string();
        let mut s477220 = || calls.borrow_mut().push(Some(777));
        let r = sub_4509d0_upgrade(
            &mut rows,
            2,
            1,
            0,
            &mut s4510f0,
            &mut qsort,
            &mut s473450,
            &mut s472590,
            &mut s477220,
        );
        assert_eq!(r, 8);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].tag, 2583);
        assert_eq!(rows[0].extra, 55);
        assert_eq!(rows[0].name, "name");
        assert_eq!(rows[0].color, -15041429);
        assert_eq!(calls.borrow()[0], None);
        calls.borrow_mut().clear();
        let mut s4510f0 = |a: Option<i32>| {
            calls.borrow_mut().push(a);
            match a {
                None => 0,
                Some(-1) => 0,
                _ => 3,
            }
        };
        let r = sub_4509d0_upgrade(
            &mut rows,
            1,
            2,
            4,
            &mut s4510f0,
            &mut qsort,
            &mut s473450,
            &mut s472590,
            &mut s477220,
        );
        assert_eq!(r, 0);
        assert_eq!(calls.borrow().last(), Some(&Some(777)));
    }

    struct Host46d4a0 {
        calls: Vec<String>,
        stage: u8,
    }
    #[test]
    fn sub_46d4a0_full_device_init_tail() {
        let mut state = Sub46d4a0State::default();
        let calls = RefCell::new(Vec::new());
        let mut init = || {
            calls.borrow_mut().push("46D2F0".to_string());
            true
        };
        let mut swap = |v: bool| {
            calls.borrow_mut().push(format!("SwapMouseButton {v}"));
            v
        };
        let mut create = || {
            calls.borrow_mut().push("CreateDevice".to_string());
            Some(0x55)
        };
        let mut set_buffer = |h: u32| {
            calls.borrow_mut().push(format!("SetBuffer {h}"));
            true
        };
        let mut probe = || {
            calls.borrow_mut().push("46EF20".to_string());
            true
        };
        let mut event = || {
            calls.borrow_mut().push("CreateEvent".to_string());
            0x77
        };
        let mut set_event = |h: u32, e: u32| {
            calls.borrow_mut().push(format!("SetEvent {h} {e}"));
            true
        };
        let mut desc = |h: u32, d: [i32; 5]| {
            calls.borrow_mut().push(format!("SetDesc {:?}", d));
            assert_eq!(h, 0x55);
            d == [20, 16, 0, 0, 32]
        };
        let mut alloc = || {
            calls.borrow_mut().push("Alloc32".to_string());
            0x99
        };
        let mut set_cb = |v: u32| calls.borrow_mut().push(format!("Callback {v}"));
        let mut release = || calls.borrow_mut().push("46F020".to_string());
        let mut mouse = |x: i32, y: i32| calls.borrow_mut().push(format!("Mouse {x} {y}"));
        let r = sub_46d4a0_upgrade(
            &mut state,
            &mut init,
            &mut swap,
            &mut create,
            &mut set_buffer,
            &mut probe,
            &mut event,
            &mut set_event,
            &mut desc,
            &mut alloc,
            &mut set_cb,
            &mut release,
            &mut mouse,
        );
        assert_eq!(r, 1);
        assert_eq!(state.fswap, 0x55);
        assert_eq!(state.event, 0x77);
        assert_eq!(state.buffer, 0x99);
        assert_eq!(state.dword_689518, 0);
        assert_eq!(calls.borrow().last().unwrap(), "Mouse 480 0");
        let idx = calls.borrow().iter().position(|c| c == "46F020").unwrap();
        assert!(idx + 1 < calls.borrow().len());
        assert!(calls.borrow().contains(&"Callback 32".to_string()));
        let mut release = || calls.borrow_mut().push("46F020-again".to_string());
        let r = sub_46d4a0_upgrade(
            &mut state,
            &mut init,
            &mut swap,
            &mut create,
            &mut set_buffer,
            &mut probe,
            &mut event,
            &mut set_event,
            &mut desc,
            &mut alloc,
            &mut set_cb,
            &mut release,
            &mut mouse,
        );
        assert_eq!(r, 1);
        assert_eq!(calls.borrow().last().unwrap(), "Mouse 480 0");
        assert!(calls.borrow().contains(&"46F020-again".to_string()));
    }

    #[derive(Default)]
    struct Host462970 {
        calls: Vec<String>,
        entries: [f32; 8],
        kind: i32,
        v10: i32,
    }
    impl Sub462970Host for Host462970 {
        fn sub_488fb0(&mut self) {
            self.calls.push("488FB0".into());
        }
        fn sub_489410(&mut self) {
            self.calls.push("489410".into());
        }
        fn sub_4891c0(&mut self, a: i32, b: i32) {
            self.calls.push(format!("4891C0 {a} {b}"));
        }
        fn sub_4892c0(&mut self, value: f32) {
            self.calls.push(format!("4892C0 {value}"));
        }
        fn sub_489360(&mut self, i: i32, _v9: i32) {
            self.calls.push(format!("489360 {i}"));
        }
        fn sub_451ad0(&mut self) -> i32 {
            31
        }
        fn sub_451a10(&mut self) -> i32 {
            self.v10
        }
        fn sub_473450(&mut self) {
            self.calls.push("473450".into());
        }
        fn sub_472590(&mut self) -> u32 {
            0x1234
        }
    }
    #[test]
    fn sub_462970_full_loop_and_sum() {
        let mut host = Host462970 {
            entries: [2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            kind: 0,
            v10: 0,
            ..Default::default()
        };
        let mut state = Sub462970State {
            kind: 0,
            entries: host.entries,
            sum_593c4e: 0,
            node_a_80: false,
            node_b_80: false,
            dword_5b236c_88: 0,
            dword_5b22a8_88: 0,
        };
        assert_eq!(sub_462970_upgrade(&mut state, &mut host), 0);
        assert_eq!(state.dword_5b236c_88, 31);
        assert_eq!(state.dword_5b22a8_88, 0x593C4E);
        assert_eq!(state.node_a_80, true);
        assert!(host.calls.contains(&"4892C0 2".to_string()));
        assert!(host.calls.contains(&"4892C0 3".to_string()));
        assert!(host.calls.contains(&"4892C0 5".to_string()));
        assert_eq!(
            host.calls
                .iter()
                .filter(|c| c.starts_with("489360"))
                .count(),
            2
        );
        host.calls.clear();
        host.v10 = 1;
        host.entries = [0.0; 8];
        let mut state = Sub462970State {
            kind: 0,
            entries: host.entries,
            ..state.clone()
        };
        assert_eq!(sub_462970_upgrade(&mut state, &mut host), 0);
        assert!(host.calls.contains(&"4892C0 0".to_string()));
        host.calls.clear();
        host.kind = 2;
        let mut state2 = Sub462970State {
            kind: 2,
            entries: [1.0; 8],
            sum_593c4e: 0,
            node_a_80: true,
            node_b_80: true,
            dword_5b236c_88: 0,
            dword_5b22a8_88: 0,
        };
        assert_eq!(sub_462970_upgrade(&mut state2, &mut host), 0);
        assert_eq!(state2.node_a_80, false);
        assert_eq!(state2.node_b_80, false);
        assert!(!host.calls.iter().any(|c| c.starts_with("489360")));
    }

    #[test]
    fn sub_46f020_full_release_dispatch() {
        let mut handles = [0u32; 16];
        handles[0] = 7;
        handles[2] = 9;
        let state = Sub46f020State {
            active: true,
            fswap: 5,
            handle18: 6,
            handles,
        };
        let mut released = Vec::new();
        let mut tail = || 1;
        let mut recurse = || 1;
        let r = sub_46f020_upgrade(
            &state,
            16,
            &mut |h| released.push(h),
            &mut tail,
            &mut recurse,
        );
        assert_eq!(r, 2);
        assert_eq!(released, vec![7, 9]);
        released.clear();
        assert_eq!(
            sub_46f020_upgrade(
                &state,
                17,
                &mut |h| released.push(h),
                &mut tail,
                &mut recurse
            ),
            1
        );
        assert_eq!(released, vec![5]);
        released.clear();
        assert_eq!(
            sub_46f020_upgrade(
                &state,
                18,
                &mut |h| released.push(h),
                &mut tail,
                &mut recurse
            ),
            1
        );
        assert_eq!(released, vec![6]);
        released.clear();
        assert_eq!(
            sub_46f020_upgrade(
                &state,
                20,
                &mut |h| released.push(h),
                &mut tail,
                &mut recurse
            ),
            0
        );
        let mut seq = 0;
        let mut recurse = || {
            seq += 1;
            seq
        };
        assert_eq!(
            sub_46f020_upgrade(&state, 19, &mut |_| {}, &mut tail, &mut recurse),
            6
        );
        let state2 = Sub46f020State {
            active: false,
            ..state.clone()
        };
        assert_eq!(
            sub_46f020_upgrade(&state2, 16, &mut |_| {}, &mut tail, &mut recurse),
            0
        );
        released.clear();
        assert_eq!(
            sub_46f020_upgrade(
                &state,
                0,
                &mut |h| released.push(h),
                &mut tail,
                &mut recurse
            ),
            1
        );
        assert_eq!(released, vec![7]);
    }

    #[test]
    fn sub_46f430_full_get_set_records() {
        let got = RefCell::new(Vec::new());
        let setargs = RefCell::new(Vec::new());
        let mut on_get = |id: i32, code: i32| {
            got.borrow_mut().push((id, code));
            0
        };
        let mut on_set = |rec: [i32; 4], code: i32| {
            setargs.borrow_mut().push((rec, code));
            0
        };
        assert_eq!(
            sub_46f430_upgrade(3, 3, true, 55, true, 77, &mut on_get, &mut on_set),
            0
        );
        assert_eq!(*got.borrow(), vec![(3, 6)]);
        assert!(setargs.borrow().is_empty());
        assert_eq!(
            sub_46f430_upgrade(3, 3, false, 150, true, 77, &mut on_get, &mut on_set),
            100
        );
        assert_eq!(*setargs.borrow(), vec![([20, 16, 77, 10000], 5)]);
        setargs.borrow_mut().clear();
        assert_eq!(
            sub_46f430_upgrade(3, 8, false, 55, true, 77, &mut on_get, &mut on_set),
            55
        );
        assert_eq!(*setargs.borrow(), vec![([20, 16, 0, 5500], 5)]);
        assert_eq!(
            sub_46f430_upgrade(16, 3, false, 1, true, 0, &mut on_get, &mut on_set),
            -1
        );
        assert_eq!(
            sub_46f430_upgrade(3, 9, false, 1, true, 0, &mut on_get, &mut on_set),
            -1
        );
        assert_eq!(
            sub_46f430_upgrade(3, 3, false, 1, false, 0, &mut on_get, &mut on_set),
            -1
        );
    }

    #[test]
    fn sub_442ab0_full_car_marking() {
        let mut cars = vec![
            Sub442ab0Car {
                flags: 0xFF,
                color: 0,
                field88: 0
            };
            12
        ];
        let mut stop = |_j: i32| true;
        let mut field = |j: i32| j * 10;
        let r = sub_442ab0_upgrade(1, 3, 1, &mut stop, &mut field, &mut cars);
        assert_eq!(r, 12);
        assert_eq!(cars[0].color, -15041429);
        assert_eq!(cars[1].color, -13305387);
        assert_eq!(cars[2].color, -15041429);
        assert_eq!(cars[0].field88, 0);
        assert_eq!(cars[2].field88, 20);
        assert_eq!(cars[0].flags, 0x7E);
        assert_eq!(cars[3].flags, 0xFF);
        let mut flags = [0u8; 12];
        let mut cars = vec![
            Sub442ab0Car {
                flags: 0,
                color: 0,
                field88: 0
            };
            12
        ];
        let r = sub_442ab0_upgrade(6, 3, 1, &mut stop, &mut field, &mut cars);
        assert_eq!(r, 12);
        for c in &cars {
            flags[0] |= c.flags;
        }
        assert_eq!(flags[0], 0x80);
    }

    #[test]
    fn sub_462270_full_basis_and_integration() {
        let mut state = Sub462270State {
            pos_20: [1.0, 2.0, 3.0],
            basis_52: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            vel_88: [4.0, 5.0, 6.0],
            local_728: [0.0; 3],
            local_764: [0.0; 3],
            fields_740: [0.0; 3],
            fields_776: [0.0; 3],
            out_788: [0.0; 3],
            out_800: [0.0; 2],
            v808: 0.0,
            v812: 0.0,
        };
        let idle = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut yaw = |z: f32| z;
        let mut xy = |_v: f32, out: &mut [f32; 2]| {
            out[0] = 0.5;
            out[1] = 0.25;
        };
        let mut sim = |_s: &Sub462270State| 0.5;
        let mut physics = |s: &mut Sub462270State| {
            s.fields_776 = [1.0, 2.0, 3.0];
            s.fields_740 = [0.0, 1.0, 0.0];
        };
        let mut pre = |_s: &mut Sub462270State| {};
        let mut finish = |_s: &Sub462270State| 9;
        assert_eq!(
            sub_462270_upgrade(
                &mut state,
                &idle,
                &mut yaw,
                &mut xy,
                &mut sim,
                &mut physics,
                &mut pre,
                &mut finish
            ),
            9
        );
        assert_eq!(state.out_788, [1.0, 2.0, 3.0]);
        assert_eq!(state.out_800, [0.5, 0.25]);
        assert!(close(state.v812, 0.5));
        assert_eq!(state.v808, 3.0);
        assert_eq!(state.local_764, [1.0, 2.0, 3.0]);
        assert_eq!(state.local_728, [0.0, 1.0, 0.0]);
        assert!(close(state.pos_20[0], 1.03125));
        assert!(close(state.pos_20[1], 2.0625));
        assert!(close(state.pos_20[2], 3.09375));
        assert!(close(state.vel_88[1], 5.03125));
    }

    #[test]
    fn sub_447390_full_call_sequence() {
        let calls = RefCell::new(Vec::new());
        let mut allowed = || true;
        let mut available = || true;
        let mut call = |a3: bool, which: i32, arg: u32| calls.borrow_mut().push((a3, which, arg));
        let mut finish = |v19: i32| v19 as u64;
        let r = sub_447390_upgrade(
            true,
            77,
            1,
            1,
            true,
            &mut allowed,
            &mut available,
            &mut call,
            &mut finish,
        );
        assert_eq!(r, 77);
        assert_eq!(calls.borrow().len(), 15);
        assert_eq!(calls.borrow()[0], (false, 0, 0));
        assert_eq!(calls.borrow()[3], (true, 0, 0));
        assert_eq!(calls.borrow()[4], (true, 0, 77));
        assert_eq!(calls.borrow()[5], (true, 0, 77));
        assert_eq!(calls.borrow()[6], (false, 0, 77));
        assert_eq!(calls.borrow()[7], (false, 0, 77));
        assert_eq!(calls.borrow()[8], (true, 0, 0));
        assert_eq!(calls.borrow()[14], (true, 0, 77));
        calls.borrow_mut().clear();
        let r = sub_447390_upgrade(
            false,
            77,
            1,
            0,
            false,
            &mut allowed,
            &mut available,
            &mut call,
            &mut finish,
        );
        // a12=false closes the initial conditional block, dword_8287C0 bit0=1.
        assert_eq!(calls.borrow().len(), 10);
        assert_eq!(calls.borrow()[0], (true, 0, 0));
        assert_eq!(r, 0);
        calls.borrow_mut().clear();
        let mut available = || false;
        let r = sub_447390_upgrade(
            true,
            77,
            1,
            1,
            true,
            &mut allowed,
            &mut available,
            &mut call,
            &mut finish,
        );
        assert_eq!(r, 77);
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn sub_462030_full_angle_and_drag_update() {
        let mut state = Sub462030State {
            flag_816: 1,
            state_704: -2,
            angle_24: 2.0,
            accum_780: 0.0,
            cos_arg_812: 0.0,
            speed_220_bits: 0x3F19_999A,
            index_716: 0,
            index_712: 0,
            yaw_748: 0.0,
            pitch_740: 0.0,
            value_800: 0.0,
            value_804: 0.0,
            value_788: 0.0,
            value_796: 0.0,
            value_776: 0.0,
            value_784: 0.0,
            value_20: 10.0,
            value_28: 10.0,
        };
        let high_calls = RefCell::new(0);
        let mut before = |_s: &mut Sub462030State| *high_calls.borrow_mut() += 1;
        sub_462030_upgrade(&mut state, 0.0, &mut before);
        assert_eq!(*high_calls.borrow(), 2);
        assert!(close(state.accum_780, 1.0));
        assert!(close(state.value_20, 10.0));
        let mut state = Sub462030State {
            flag_816: 0,
            state_704: 0,
            angle_24: 0.0,
            accum_780: 0.0,
            cos_arg_812: 0.0,
            speed_220_bits: 0,
            index_716: 0,
            index_712: 0,
            yaw_748: 0.0,
            pitch_740: 0.0,
            value_800: 0.0,
            value_804: 0.0,
            value_788: 1.0,
            value_796: 2.0,
            value_776: 4.0,
            value_784: 5.0,
            value_20: 10.0,
            value_28: 20.0,
        };
        let mut before = |_s: &mut Sub462030State| {};
        sub_462030_upgrade(&mut state, 0.0, &mut before);
        assert!(close(state.value_20, 9.0));
        assert!(close(state.value_28, 18.0));
        assert!(close(state.value_776, 4.0));
        assert!(close(state.value_784, 5.0));
        let mut state = Sub462030State {
            flag_816: 1,
            state_704: 2,
            angle_24: 0.0,
            accum_780: 0.0,
            cos_arg_812: 0.0,
            speed_220_bits: 0x3F19_999A,
            index_716: 10,
            index_712: 5,
            yaw_748: 0.0,
            pitch_740: 0.0,
            value_800: 1.0,
            value_804: 2.0,
            value_788: 1.0,
            value_796: 2.0,
            value_776: 4.0,
            value_784: 5.0,
            value_20: 0.0,
            value_28: 0.0,
        };
        sub_462030_upgrade(&mut state, 0.5, &mut before);
        assert!(close(state.yaw_748, 10.0 * 0.5 - 0.7 * 2.0));
        assert!(close(state.pitch_740, 5.0 * 0.5 - 0.7));
        assert!(close(state.accum_780, 1.0));
        assert!(close(state.value_776, 3.96));
        assert!(close(state.value_784, 4.996));
    }

    #[test]
    fn sub_440300_full_slot_placement_and_selection() {
        let mut state = Sub440300State {
            field84: 0.0,
            id_336: -1,
            pos_20: [99.0; 3],
            parent_pos: [10.0, 20.0, 30.0],
            basis_44: [0.0; 9],
            dword_7c4bec: 0,
            dword_7c4d4c: 0,
            dword_7c4d28: -1,
            dword_853b14: 0,
        };
        let mut query = |_id: i32, _p: &mut [f32; 3], _b: &mut [f32; 9]| panic!("no query on -1");
        let mut alive = |_id: i32| false;
        let mut release = |_id: i32| {};
        let mut pick = |p: &mut [f32; 3], b: &mut [f32; 9]| {
            p[0] = 65536.0;
            p[1] = 0.0;
            p[2] = -65536.0;
            for i in 0..9 {
                b[i] = (i + 1) as f32;
            }
        };
        let mut open = |_i: i32| 0;
        let mut first = || 0;
        assert_eq!(
            sub_440300_upgrade(
                &mut state,
                &mut query,
                &mut alive,
                &mut release,
                &mut pick,
                &[],
                &mut open,
                &mut first
            ),
            0
        );
        assert!(close(state.field84, 1.2));
        assert_eq!(state.pos_20, [11.0, 20.0, 29.0]);
        let mut basis = [0.0; 9];
        let k = f32::from_bits(0x3780_0000);
        for i in 0..9 {
            basis[i] = (i + 1) as f32 * k;
        }
        assert_eq!(state.basis_44, basis);
        let mut state = Sub440300State {
            id_336: 4,
            ..state.clone()
        };
        let mut query = |id: i32, p: &mut [f32; 3], b: &mut [f32; 9]| {
            assert_eq!(id, 4);
            p[0] = 1.0;
            *b = [2.0; 9];
        };
        let mut alive = |id: i32| {
            assert_eq!(id, 4);
            true
        };
        let mut pick = |_p: &mut [f32; 3], _b: &mut [f32; 9]| panic!("alive takes precedence");
        assert_eq!(
            sub_440300_upgrade(
                &mut state,
                &mut query,
                &mut alive,
                &mut release,
                &mut pick,
                &[],
                &mut open,
                &mut first
            ),
            0
        );
        assert_eq!(state.pos_20, [11.0, 20.0, 30.0]);
        assert_eq!(state.basis_44, [2.0; 9]);
        let mut state = Sub440300State {
            id_336: 4,
            dword_7c4bec: 2,
            dword_7c4d4c: 2,
            dword_7c4d28: -1,
            dword_853b14: 0,
            ..state.clone()
        };
        let mut alive = |_id: i32| false;
        let mut released = Vec::new();
        let mut release = |id: i32| released.push(id);
        let racers = [
            Sub440300Racer {
                flag_504: 0,
                field_684: 0,
                word_8264fc: false,
            },
            Sub440300Racer {
                flag_504: 1,
                field_684: 0,
                word_8264fc: false,
            },
        ];
        let mut opened = Vec::new();
        let mut open = |i: i32| {
            opened.push(i);
            123
        };
        let mut first_called = 0;
        let mut first = || {
            first_called += 1;
            0
        };
        let mut pick = |_p: &mut [f32; 3], _b: &mut [f32; 9]| panic!("racer mode must not pick");
        assert_eq!(
            sub_440300_upgrade(
                &mut state,
                &mut query,
                &mut alive,
                &mut release,
                &mut pick,
                &racers,
                &mut open,
                &mut first
            ),
            123
        );
        assert_eq!(released, vec![4]);
        assert_eq!(opened, vec![1]);
        assert_eq!(state.dword_7c4d28, 1);
        assert_eq!(first_called, 1);
    }

    #[test]
    fn sub_44e150_full_racer_update_loop() {
        let mut state = Sub44e150State::default();
        state.racers.push(Sub44e150Racer {
            active: true,
            field_248: 3,
            word_320: 1,
            field_352: 1.0,
            field_360: 2.0,
            field_488: 7,
            field_508: 10,
            field_520: 0,
            field_532: 0.0,
            field_1364: 0,
            field_1476: 0,
            field_2072: 0.0,
            field_2080: 0.0,
            field_2084: 0.0,
            normal_248: [0.0, 0.0, 1.0],
        });
        state.racers.push(Sub44e150Racer {
            active: false,
            ..state.racers[0].clone()
        });
        state.dword_7c4cf0 = 0;
        state.dword_7c4d24 = 7;
        let mut accel = |_r: &Sub44e150Racer| 2.5;
        let mut speed = || 1.5;
        let mut route = |n: i32, v: f32| {
            assert_eq!(n, 3);
            assert_eq!(v, 1.5);
            99
        };
        let touched = RefCell::new(Vec::new());
        let mut touch = |a: f32, b: f32| touched.borrow_mut().push((a, b));
        let mut lateral = |_r: &Sub44e150Racer| -0.25;
        let mut step = |r: &mut Sub44e150Racer| r.field_508 = 11;
        let mut after = |_r: &mut Sub44e150Racer| {};
        let mut finish = || touched.borrow_mut().push((0.0, 0.0));
        let r = sub_44e150_upgrade(
            &mut state,
            5,
            &mut accel,
            &mut speed,
            &mut route,
            &mut touch,
            &mut lateral,
            &mut step,
            &mut after,
            &mut finish,
        );
        assert_eq!(r, 5);
        let racer = &state.racers[0];
        assert_eq!(racer.field_532, 2.5);
        assert_eq!(racer.field_1476, 99);
        assert_eq!(racer.field_520, 1536);
        assert!(close(racer.field_2080, -0.25));
        assert!(close(racer.field_2084, 0.25));
        assert_eq!(racer.field_1364, 0);
        assert_eq!(state.dword_8290a8, 11);
        assert_eq!(*touched.borrow(), vec![(1.0, 2.0), (0.0, 0.0)]);
        state.dword_7c4cf0 = 1;
        let mut accel = |_r: &Sub44e150Racer| 1.0;
        let mut speed = || 2.0;
        let mut route = |_n: i32, _v: f32| 0;
        let mut touch = |_a: f32, _b: f32| {};
        let mut lateral = |_r: &Sub44e150Racer| 0.0;
        let mut step = |_r: &mut Sub44e150Racer| {};
        let mut after = |_r: &mut Sub44e150Racer| {};
        let mut finish = || {};
        let _ = sub_44e150_upgrade(
            &mut state,
            5,
            &mut accel,
            &mut speed,
            &mut route,
            &mut touch,
            &mut lateral,
            &mut step,
            &mut after,
            &mut finish,
        );
        assert_eq!(state.racers[0].field_1364, 1);
    }

    #[derive(Default)]
    struct Host466530 {
        values: [f32; 4],
        slots: i32,
        dv: i32,
        budget: i32,
        calls: Vec<String>,
    }
    impl Sub466530Host for Host466530 {
        fn sub_4510f0(&mut self) -> i32 {
            self.calls.push("4510F0".into());
            1
        }
        fn sub_49c5f0(&mut self) -> [f32; 4] {
            self.calls.push("49C5F0".into());
            self.values
        }
        fn slot_count(&mut self) -> i32 {
            self.slots
        }
        fn sub_475e20(&mut self) -> i32 {
            self.calls.push("475E20".into());
            self.dv
        }
        fn sub_476bf0(&mut self) -> i32 {
            self.calls.push("476BF0".into());
            self.budget
        }
        fn sub_49f820(&mut self, value: f32) {
            self.calls.push(format!("49F820 {value}"));
        }
        fn text_ptr(&mut self, which: i32) -> u32 {
            self.calls.push(format!("text {which}"));
            100 + which as u32
        }
        fn fill_text(&mut self, ptr: u32) {
            self.calls.push(format!("sprintf {ptr}"));
        }
        fn sub_481e40(&mut self, value: i32) {
            self.calls.push(format!("481E40 {value}"));
        }
        fn sub_481a00(&mut self) {
            self.calls.push("481A00".into());
        }
    }

    #[test]
    fn sub_466530_full_missing_cost_gate() {
        let mut host = Host466530 {
            values: [0.0; 4],
            slots: 1,
            dv: 14,
            budget: 10,
            ..Default::default()
        };
        let mut state = Sub466530State {
            dword_682520: 2,
            ..Default::default()
        };
        assert_eq!(sub_466530_upgrade(&mut state, &mut host, 4), 2);
        assert_eq!(state.required, 28);
        assert_eq!(
            host.calls.iter().filter(|c| c.as_str() == "475E20").count(),
            2
        );
        assert!(host.calls.contains(&"481E40 0".to_string()));
        assert!(!host.calls.contains(&"481A00".to_string()));
        let mut host = Host466530 {
            values: [0.0; 4],
            slots: 1,
            dv: 14,
            budget: 100,
            ..Default::default()
        };
        let mut state = Sub466530State {
            dword_682520: 2,
            ..Default::default()
        };
        assert_eq!(sub_466530_upgrade(&mut state, &mut host, 4), 2);
        assert_eq!(state.required, 28);
        assert_eq!(state.v13_2, 5);
        assert_eq!(state.dword_6824c4, 101);
        assert!(host.calls.contains(&"49F820 28".to_string()));
        assert!(host.calls.contains(&"481A00".to_string()));
        assert_eq!(state.dword_6824c8, 103);
        assert_eq!(state.dword_6824cc, 104);
        let mut host = Host466530 {
            values: [1.0, 1.0, 1.0, 1.0],
            ..Default::default()
        };
        let mut state = Sub466530State {
            dword_682520: 2,
            ..Default::default()
        };
        assert_eq!(sub_466530_upgrade(&mut state, &mut host, 4), 2);
        assert!(host.calls.contains(&"481E40 0".to_string()));
        assert!(!host.calls.iter().any(|c| c.starts_with("49F820")));
        assert_eq!(state.v13_2, 0);
    }

    #[test]
    fn sub_449960_full_axis_prepare_and_apply() {
        let (offsets, placed, delta) = sub_449960_upgrade(
            [4.0, 2.0, 8.0],
            [1.0, 2.0, 3.0],
            [48.0, 96.0, 144.0],
            [10.0, 20.0, 30.0, 40.0],
            &mut |i: usize, _off: [f32; 3]| [i as f32, i as f32 * 2.0 + 1.0, i as f32 * 3.0],
        );
        assert_eq!(offsets, [2.0, 4.0, 6.0]);
        assert_eq!(placed[0], [0.0, 1.0, 0.0]);
        assert_eq!(placed[3], [3.0, 7.0, 9.0]);
        assert_eq!(delta, [-9.0, -17.0, -25.0, -33.0]);
        let prepared = sub_449960_prepare([4.0, 2.0, 8.0], [1.0, 2.0, 3.0], [48.0, 96.0, 144.0]);
        for (got, want) in prepared.terms.iter().zip([
            -3.0, -2.0, 3.6, 3.0, -2.0, 3.6, 3.0, -2.0, -4.0, -3.0, -2.0, -4.0,
        ]) {
            assert!(close(*got, want), "term {got} != {want}");
        }
    }

    #[test]
    fn sub_45d740_full_billboard_scan() {
        let rec = Sub45d740Record {
            pos: [10.0, 0.0, 0.0],
            field_24: [1.0, 0.0, 0.0],
            field_48: 1,
            field_56: 111,
            scale_60: 2.0,
            field_64: 222,
            field_68: [0.0; 3],
            field_92: 1,
        };
        let mut state = Sub45d740State {
            count: 2,
            records: vec![rec, Sub45d740Record { field_92: 0, ..rec }],
            id_32: 44,
            margin_156: 0.0,
            post_106: 7.0,
        };
        let mut distance = |_v: &[f32; 3]| 4.0;
        let mut calls = Vec::new();
        let r = sub_45d740_upgrade(&mut state, &mut distance, &mut |c| calls.push(c));
        assert_eq!(r, 1);
        assert_eq!(
            calls[0],
            Sub45d740Call::Draw {
                id: 44,
                field_56: 111,
                scale_60: 2.0,
                field_64: 222,
                tint_bits: 1063172178
            }
        );
        assert_eq!(calls[1], Sub45d740Call::Project);
        assert_eq!(state.post_106, 0.0);
        calls.clear();
        let mut state = Sub45d740State {
            count: 1,
            records: vec![rec],
            id_32: 1,
            margin_156: 0.0,
            post_106: 7.0,
        };
        let mut distance = |_v: &[f32; 3]| 13.0;
        let _ = sub_45d740_upgrade(&mut state, &mut distance, &mut |c| calls.push(c));
        assert!(calls.is_empty());
        assert_eq!(state.post_106, 7.0);
        let mut state = Sub45d740State {
            count: 1,
            records: vec![rec],
            id_32: 1,
            margin_156: 2.0,
            post_106: 7.0,
        };
        let mut distance = |_v: &[f32; 3]| 13.0;
        let _ = sub_45d740_upgrade(&mut state, &mut distance, &mut |c| calls.push(c));
        assert_eq!(calls.len(), 2);
    }

    #[test]
    fn sub_4497d0_full_angle_and_strength() {
        let input = Sub4497d0Input {
            short_index: true,
            v18: 0.5,
            field_653: 1.0,
            field_651: 2.0,
            field_314: 1.0,
            field_313: 9.0,
            v20: 10.0,
            floor: 0.0,
        };
        let (angle, strength) = sub_4497d0_upgrade(&input);
        assert!(close(angle, 1.2));
        assert!(close(strength, 0.478125));
        let mut floor = input;
        floor.floor = 0.7;
        let (_, strength) = sub_4497d0_upgrade(&floor);
        assert!(close(strength, 0.7));
        let mut cap = input;
        cap.v20 = 1000.0;
        let (_, strength) = sub_4497d0_upgrade(&cap);
        assert_eq!(strength, 1.0);
        let other = Sub4497d0Input {
            short_index: false,
            field_313: 0.0,
            v20: 10.0,
            ..cap
        };
        let (_, strength) = sub_4497d0_upgrade(&other);
        assert!(close(strength, 0.2 + 0.0 + 10.0 * 0.015625 * 0.5));
    }
}
