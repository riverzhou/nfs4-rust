//! Complete retail models for 25 partial ledger rows at or above `0x004D0000`.
//!
//! Each model was re-derived from the x86 instruction stream of its retail
//! function and from the decompiled C listing.  The models preserve the full
//! branch tree, field offsets, literal constants, call order and callback
//! arguments of the original; each function has a fresh test below.

#![allow(dead_code, clippy::too_many_arguments)]

use std::collections::VecDeque;

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    bytes
        .get(off..off + 2)
        .and_then(|s| s.try_into().ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0)
}

fn read_u32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x004F7160 - registry "play" probe
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4f7160Outcome {
    pub result: i32,
    pub enabled: bool,
    pub dword_825930: u32,
}

const SUB_4F7160_PLAY: &[u8] = b"play";

fn sub_4f7160_is_play(data: &[u8]) -> bool {
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    &data[..end] == SUB_4F7160_PLAY
}

/// `sub_4F7160`: probe the key value, compare it with `"play"`, write the
/// single-byte value back when equal and always flush/close an opened key.
/// `dword_5BD14C` starts at 1 and is cleared on every failure (including the
/// first open); a failed open returns before query/flush/close.
pub fn sub_4f7160_upgrade(
    mut init_probe: impl FnMut() -> u32,
    mut open_key: impl FnMut() -> i32,
    mut query_value: impl FnMut() -> (i32, [u8; 8]),
    mut set_play_value: impl FnMut(),
    mut flush_key: impl FnMut(),
    mut close_key: impl FnMut() -> i32,
) -> Sub4f7160Outcome {
    let dword_825930 = init_probe();
    let mut enabled = true;
    let open = open_key();
    if open != 0 {
        enabled = false;
        return Sub4f7160Outcome {
            result: open,
            enabled,
            dword_825930,
        };
    }
    let (query_status, data) = query_value();
    if query_status != 0 {
        enabled = false;
    } else if sub_4f7160_is_play(&data) {
        set_play_value();
    } else {
        enabled = false;
    }
    flush_key();
    let result = close_key();
    Sub4f7160Outcome {
        result,
        enabled,
        dword_825930,
    }
}

// ---------------------------------------------------------------------------
// 0x004FADB0 - library reference/load with recursive index 4 -> 5
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4fadb0Table {
    pub refcount: [u32; 6],
    pub handle: [Option<u32>; 6],
    pub name: Option<Vec<u8>>,
}

impl Default for Sub4fadb0Table {
    fn default() -> Self {
        Self {
            refcount: [0; 6],
            handle: [None; 6],
            name: None,
        }
    }
}

fn sub_4fadb0_exec(
    table: &mut Sub4fadb0Table,
    index: usize,
    names: &[Vec<u8>; 6],
    install_check: &mut dyn FnMut(usize) -> bool,
    load: &mut dyn FnMut(&[u8], usize) -> Option<u32>,
) -> i32 {
    if index >= 6 {
        return 0;
    }
    if index == 4 && sub_4fadb0_exec(table, 5, names, install_check, load) == 0 {
        return 0;
    }
    if table.refcount[index] != 0 {
        table.refcount[index] = table.refcount[index].wrapping_add(1);
        return 1;
    }
    if !install_check(index) {
        table.name = Some(names[index].clone());
    }
    let name = table.name.clone().unwrap_or_default();
    let handle = load(&name, index);
    table.handle[index] = handle;
    if handle.is_some() {
        table.refcount[index] = table.refcount[index].wrapping_add(1);
        1
    } else {
        0
    }
}

/// `sub_4FADB0`: index 4 first requires index 5 to load; an already referenced
/// entry only increments its counter; otherwise the install predicate decides
/// whether the table name is copied before calling the loader.  A null loaded
/// handle is stored and returns 0 without incrementing the reference count.
pub fn sub_4fadb0_upgrade(
    table: &mut Sub4fadb0Table,
    index: usize,
    names: &[Vec<u8>; 6],
    mut install_check: impl FnMut(usize) -> bool,
    mut load: impl FnMut(&[u8], usize) -> Option<u32>,
) -> i32 {
    sub_4fadb0_exec(table, index, names, &mut install_check, &mut load)
}

// ---------------------------------------------------------------------------
// 0x004F25A0 - server list registration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4f25a0Entry {
    pub kind: u32,
    pub name: String,
    pub byte14: u8,
    pub config: [u8; 16],
    pub field1c: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4f25a0Table {
    pub count: u32,
    pub entries: Vec<Sub4f25a0Entry>,
}

fn sub_4f25a0_push(table: &mut Sub4f25a0Table, entry: Sub4f25a0Entry) {
    let index = table.count as usize;
    if index < table.entries.len() {
        table.entries[index] = entry;
    } else {
        table.entries.push(entry);
    }
    table.count = table.count.wrapping_add(1);
}

/// `sub_4F25A0`: initialize the list and probe the transport enumerator; when
/// `dword_823E04` is set append the kind-2 TCP entry; the EA NPS probe either
/// appends kind 3 (returning `11 * old_index`) or resets the count to zero.
pub fn sub_4f25a0_upgrade(
    table: &mut Sub4f25a0Table,
    a1: u32,
    a2: u32,
    flag_823e04: u32,
    config: [u8; 16],
    mut init: impl FnMut(),
    mut enumerate: impl FnMut(u32, u32) -> bool,
    mut probe_ea_nps: impl FnMut() -> bool,
) -> u32 {
    init();
    table.count = 0;
    if !enumerate(a1, a2) {
        return 0;
    }
    if flag_823e04 != 0 {
        sub_4f25a0_push(
            table,
            Sub4f25a0Entry {
                kind: 2,
                name: "TCP".to_string(),
                byte14: 0,
                config,
                field1c: 0,
            },
        );
    }
    if probe_ea_nps() {
        let old = table.count;
        sub_4f25a0_push(
            table,
            Sub4f25a0Entry {
                kind: 3,
                name: "EA NPS".to_string(),
                byte14: 0,
                config,
                field1c: 0,
            },
        );
        old.wrapping_mul(11)
    } else {
        table.count = 0;
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0051A120 - clipped HUD rectangle and projection submission
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51a120Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub51a120Outcome {
    pub rect: Sub51a120Rect,
    pub result: i32,
}

pub const SUB_51A120_ONE_BITS: u32 = 0x3f80_0000;
pub const SUB_51A120_SECOND_ARG_BITS: u32 = 990_074_285;

/// `sub_51A120`: clamp the origin into `[0,width-1]x[0,height-1]`, clamp the
/// requested size to the remaining extents, publish the rectangle and submit
/// the same four edges plus `1.0f32` and `0x3b0355ad` to `sub_453e60`.
pub fn sub_51a120_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    width: i32,
    height: i32,
    mut set_rect: impl FnMut(i32, i32, i32, i32),
    mut submit: impl FnMut([f32; 4], f32, u32) -> i32,
) -> Sub51a120Outcome {
    let x = a1.max(0).min(width.wrapping_sub(1));
    let y = a2.max(0).min(height.wrapping_sub(1));
    let w = a4.min(width.wrapping_sub(x));
    let h = a3.min(height.wrapping_sub(y));
    set_rect(x, y, x.wrapping_add(w), y.wrapping_add(h));
    let rect = Sub51a120Rect {
        x,
        y,
        width: w,
        height: h,
    };
    let args = [
        x as f32,
        y as f32,
        x.wrapping_add(w) as f32,
        y.wrapping_add(h) as f32,
    ];
    let result = submit(
        args,
        f32::from_bits(SUB_51A120_ONE_BITS),
        SUB_51A120_SECOND_ARG_BITS,
    );
    Sub51a120Outcome { rect, result }
}

// ---------------------------------------------------------------------------
// 0x00534AD0 - texture descriptor buffer, parse, create and upload
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub534ad0Buffer {
    pub token: u32,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub534ad0Outcome {
    pub returned_flags: u32,
    pub mode: u32,
}

/// `sub_534AD0`: first byte 0x7e records mode 1, 0x78 forces the allocation
/// flags to zero, everything else keeps the caller flags (the computed mode
/// value is dead after 0x534b0a).  Allocate `4*a4*a4+20` bytes, parse, create
/// the texture from the two overlapping high words at `+2` and `+4`, upload
/// from `+0x10` when a handle exists, always release the buffer and return the
/// parse-updated flags.
pub fn sub_534ad0_upgrade(
    out_handle: &mut u32,
    source: &[u8],
    a3_flags: u32,
    a4: u32,
    mut allocate: impl FnMut(u32, u32, u32) -> Sub534ad0Buffer,
    mut parse: impl FnMut(&mut [u8], &[u8], u32, &mut u32, &mut u32),
    mut create_texture: impl FnMut(i32, i32, u32, u32, u32) -> u32,
    mut upload: impl FnMut(u32, &[u8], u32),
    mut release: impl FnMut(u32),
) -> Sub534ad0Outcome {
    let first = source.first().copied().unwrap_or(0);
    let mode = u32::from(first == 0x7e);
    let alloc_flags = if first == 0x78 { 0 } else { a3_flags };
    let size = 4u32.wrapping_mul(a4).wrapping_mul(a4).wrapping_add(0x14);
    let mut buffer = allocate(0x005a_9673, size, alloc_flags);
    let mut v11 = 0u32;
    let mut flags = a3_flags;
    parse(&mut buffer.bytes, source, a4, &mut flags, &mut v11);
    let width = i32::from_le_bytes([
        buffer.bytes[2],
        buffer.bytes[3],
        buffer.bytes[4],
        buffer.bytes[5],
    ]) >> 16;
    let height = i32::from_le_bytes([
        buffer.bytes[4],
        buffer.bytes[5],
        buffer.bytes[6],
        buffer.bytes[7],
    ]) >> 16;
    let handle = create_texture(width, height, flags, 0, 0);
    *out_handle = handle;
    if handle != 0 {
        upload(handle, &buffer.bytes[0x10..], 0);
    }
    release(buffer.token);
    Sub534ad0Outcome {
        returned_flags: flags,
        mode,
    }
}

// ---------------------------------------------------------------------------
// 0x005382E0 - nine-by-ten cell table loader
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5382e0Cell {
    pub raw06: i32,
    pub raw08: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5382e0Tables {
    pub coords_a: [i32; 180],
    pub coords_b: [i32; 180],
}

impl Default for Sub5382e0Tables {
    fn default() -> Self {
        Self {
            coords_a: [0; 180],
            coords_b: [0; 180],
        }
    }
}

pub fn sub_5382e0_cell_name(row: u32, col: u32) -> String {
    format!("c{:02}{}", row, col)
}

/// `sub_5382E0`: for rows 0..8 and columns 0..9 build `c%02d%d`, look it up,
/// write the signed high halves of `+6` and `+8` to the two interleaved
/// arrays at `20*row+2*col`, and call `sub_534AD0` on slot `10*row+col`.
/// Absent cells leave both arrays untouched.  The final return comes from
/// `sub_551E40`.
pub fn sub_5382e0_upgrade(
    mut start: impl FnMut(u32) -> u32,
    mut lookup: impl FnMut(&str) -> Option<Sub5382e0Cell>,
    mut build_cell: impl FnMut(usize, Sub5382e0Cell),
    mut finish: impl FnMut() -> u32,
) -> (Sub5382e0Tables, u32) {
    let _ = start(0);
    let mut tables = Sub5382e0Tables::default();
    for row in 0..9u32 {
        for col in 0..10u32 {
            let name = sub_5382e0_cell_name(row, col);
            if let Some(cell) = lookup(&name) {
                let index = (20 * row + 2 * col) as usize;
                tables.coords_a[index] = cell.raw06 >> 16;
                tables.coords_b[index] = cell.raw08 >> 16;
                build_cell((10 * row + col) as usize, cell);
            }
        }
    }
    let result = finish();
    (tables, result)
}

// ---------------------------------------------------------------------------
// 0x0053AD70 - handshake scheduling tree
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub53ad70State {
    pub guard: i32,
    pub first_gate: [i32; 6],
    pub second_gate: [i32; 6],
    pub last_result: i32,
    pub cleared: i32,
    pub flag_72b5b8: i32,
    pub table: Vec<i32>,
    pub selector_index: usize,
}

impl Default for Sub53ad70State {
    fn default() -> Self {
        Self {
            guard: 0,
            first_gate: [0; 6],
            second_gate: [0; 6],
            last_result: 0,
            cleared: 0,
            flag_72b5b8: 0,
            table: vec![0; 144],
            selector_index: 0,
        }
    }
}

/// `sub_53AD70`: with a zero guard, code 13 optionally runs the first-gate
/// action, the six-word second gate is checked twice, the produced value is
/// stored (with `-1` clearing `dword_8AF54C`), code 13 optionally runs its
/// second action, then the selector's `72*i` table word is added and the
/// finish callback is returned.  A nonzero guard returns the input unchanged.
pub fn sub_53ad70_upgrade(
    state: &mut Sub53ad70State,
    input: u32,
    mut check: impl FnMut(&[i32; 6]) -> bool,
    mut run_first_action: impl FnMut(),
    mut produce: impl FnMut() -> i32,
    mut run_code13_action: impl FnMut(),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    if state.guard != 0 {
        return input as i32;
    }
    if input as u16 == 13 && check(&state.first_gate) {
        run_first_action();
    }
    if check(&state.second_gate) {
        if check(&state.second_gate) {
            let value = produce();
            state.last_result = value;
            if value == -1 {
                state.cleared = 0;
                return -1;
            }
            if input as u16 == 13 && state.flag_72b5b8 != 0 {
                run_code13_action();
            }
            let delta = state
                .table
                .get(72usize.wrapping_mul(state.selector_index))
                .copied()
                .unwrap_or(0);
            state.last_result = value.wrapping_add(delta);
            return finish();
        }
        state.last_result = -1;
        return 0;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00546680 - thread creation record wrapper
// ---------------------------------------------------------------------------

/// `sub_546680`: under the critical section, optionally initialize the thread
/// manager, build the five-word start parameter (`[handle, a6, 0, a1, a2]`),
/// create a suspended thread with stack size `a4`, write the five record
/// words `[handle,a4,a3,0,thread_id]`, resume it, then sleep-pump while
/// `Parameter[0]` is nonzero and return the record handle.
pub fn sub_546680_upgrade(
    a1: u32,
    a2: u32,
    a3: i32,
    a4: u32,
    a6_ptr: u32,
    a6: &mut [u32; 5],
    need_init: bool,
    mut enter_lock: impl FnMut(),
    mut init_guard: impl FnMut(),
    mut create_thread: impl FnMut(u32, [u32; 5]) -> Option<(u32, u32)>,
    mut after_create: impl FnMut(u32),
    mut resume_thread: impl FnMut(u32),
    mut sleep_ex: impl FnMut(&mut [u32; 5]),
    mut leave_lock: impl FnMut(),
) -> i32 {
    enter_lock();
    if need_init {
        init_guard();
    }
    let mut parameter = [0u32; 5];
    parameter[1] = a6_ptr;
    parameter[2] = 0;
    parameter[3] = a1;
    parameter[4] = a2;
    let Some((handle, thread_id)) = create_thread(a4, parameter) else {
        leave_lock();
        return 0;
    };
    parameter[0] = handle;
    a6[3] = 0;
    a6[0] = handle;
    a6[1] = a4;
    a6[2] = a3 as u32;
    a6[4] = thread_id;
    after_create(handle);
    resume_thread(handle);
    while parameter[0] != 0 {
        sleep_ex(&mut parameter);
    }
    let result = a6[0] as i32;
    leave_lock();
    result
}

// ---------------------------------------------------------------------------
// 0x00549DC4 - record prefix compare and lazy payload build
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub549dc4Record {
    pub base: u32,
    pub owner: u32,
    pub field_0c: u32,
    pub cached: u32,
    pub state: u8,
    pub bucket_index: i8,
    pub prefix_a: [u8; 4],
    pub prefix_b: [u8; 12],
    pub input_a: [u8; 4],
    pub input_b: [u8; 12],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549dc4Outcome {
    pub result: i32,
    pub entry_offset: u32,
    pub slot10: u32,
    pub slot18: u32,
    pub built: bool,
}

pub fn sub_549dc4_entry_offset(base: u32, bucket_index: i8) -> u32 {
    let signed = bucket_index as i32 as u32;
    base.wrapping_add(44u32.wrapping_mul(signed))
}

/// `sub_549DC4`: compute `entry = base + 44*signed(byte+0x17)`, store the
/// converter result at `entry+0x18`, call the owner callback with `(owner,a2)`,
/// store the lookup result at `entry+0x10`; on a four/ twelve-byte prefix
/// change a nonzero first word enters state 2, otherwise both inputs are
/// copied; a state other than 1 lazily calls `sub_565EC4(field_0c,&prefix_a,
/// &prefix_b,&payload[0x3c])`, stores its result at `+8` and sets state 1.
/// The function itself returns 0 on every path.
pub fn sub_549dc4_upgrade(
    record: &mut Sub549dc4Record,
    context: u32,
    mut convert: impl FnMut(u32, &[u8; 4], &[u8; 12]) -> u32,
    mut notify_owner: impl FnMut(u32, u32),
    mut lookup: impl FnMut(&[u8; 4], u32) -> u32,
    mut build: impl FnMut(u32, &[u8; 4], &[u8; 12]) -> u32,
) -> Sub549dc4Outcome {
    let entry_offset = sub_549dc4_entry_offset(record.base, record.bucket_index);
    let slot18 = convert(context.wrapping_add(8), &record.input_a, &record.input_b);
    notify_owner(record.owner, context);
    let slot10 = lookup(&record.input_a, entry_offset);
    let changed = record.prefix_a != record.input_a || record.prefix_b != record.input_b;
    let mut built = false;
    if changed {
        if u16::from_le_bytes([record.prefix_a[0], record.prefix_a[1]]) != 0 {
            record.state = 2;
            return Sub549dc4Outcome {
                result: 0,
                entry_offset,
                slot10,
                slot18,
                built,
            };
        }
        record.prefix_a = record.input_a;
        record.prefix_b = record.input_b;
    }
    if record.state != 1 {
        record.cached = build(record.field_0c, &record.prefix_a, &record.prefix_b);
        record.state = 1;
        built = true;
    }
    Sub549dc4Outcome {
        result: 0,
        entry_offset,
        slot10,
        slot18,
        built,
    }
}

// ---------------------------------------------------------------------------
// 0x0054AB80 - directory enumeration helper
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub54ab80State {
    pub handle: Option<u32>,
    pub buffer: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub54ab80FindData {
    pub file_name: String,
}

/// `sub_54AB80`: while the find handle exists, request the next entry; a false
/// return closes the handle and sets it to -1/null.  For each entry the
/// directory prefix and filename are concatenated into the shared buffer,
/// NUL terminated, and attributes are queried; a present entry with the
/// directory bit clear is returned.
pub fn sub_54ab80_upgrade(
    state: &mut Sub54ab80State,
    dir_prefix: &[u8],
    mut find_next: impl FnMut(u32) -> Option<Sub54ab80FindData>,
    mut find_close: impl FnMut(u32),
    mut get_attributes: impl FnMut(&[u8]) -> u32,
) -> Option<Vec<u8>> {
    let Some(mut handle) = state.handle else {
        return None;
    };
    loop {
        let Some(entry) = find_next(handle) else {
            find_close(handle);
            state.handle = None;
            return None;
        };
        let mut candidate = dir_prefix.to_vec();
        candidate.extend_from_slice(entry.file_name.as_bytes());
        state.buffer = candidate.clone();
        let attrs = get_attributes(&candidate);
        if attrs != u32::MAX && attrs & 0x10 == 0 {
            return Some(candidate);
        }
        handle = state.handle?;
    }
}

// ---------------------------------------------------------------------------
// 0x0054E920 - top-level window creation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub54e920State {
    pub fullscreen: bool,
    pub has_position: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub54e920Window {
    pub ex_style: u32,
    pub style: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// `sub_54E920`: fullscreen clears the saved origin, uses extended style 8
/// and `base|0x80000000`, and sizes from `GetSystemMetrics(0/1)`.  Windowed
/// selects `(0x40000, base|0xCF0000)` when bit `0x20` is set, otherwise
/// `(262400, base|0x800000|0xCA0000)`; origins default to -8192, then
/// `AdjustWindowRect` updates the saved origin and outer extents.  On a
/// created window `SetCursor(0)` runs, fullscreen hides the cursor and
/// `dword_5C3ACC` is cleared.
pub fn sub_54e920_upgrade(
    state: &mut Sub54e920State,
    style_base: u32,
    window_flags: u32,
    mut metrics: impl FnMut(i32) -> i32,
    mut adjust: impl FnMut([i32; 4], u32) -> [i32; 4],
    mut create: impl FnMut(&Sub54e920Window) -> u32,
    mut set_cursor: impl FnMut(u32),
    mut show_cursor: impl FnMut(bool),
    dword_5c3acc: &mut u32,
) -> u32 {
    let (ex_style, style, x, y, width, height) = if state.fullscreen {
        state.x = 0;
        state.y = 0;
        let width = metrics(0);
        let height = metrics(1);
        (8, style_base | 0x8000_0000, 0, 0, width, height)
    } else {
        let (ex_style, style) = if window_flags & 0x20 != 0 {
            (0x40000, style_base | 0x00cf_0000)
        } else {
            (262_400, style_base | 0x0080_0000 | 0x00ca_0000)
        };
        let left = if state.has_position { state.x } else { -8192 };
        let top = if state.has_position { state.y } else { -8192 };
        let rect = adjust(
            [
                left,
                top,
                left.wrapping_add(state.width),
                top.wrapping_add(state.height),
            ],
            style,
        );
        state.x = rect[0];
        state.y = rect[1];
        (
            ex_style,
            style,
            rect[0],
            rect[1],
            rect[2].wrapping_sub(rect[0]),
            rect[3].wrapping_sub(rect[1]),
        )
    };
    let window = Sub54e920Window {
        ex_style,
        style,
        x,
        y,
        width,
        height,
    };
    let hwnd = create(&window);
    if hwnd != 0 {
        set_cursor(0);
        if state.fullscreen {
            show_cursor(false);
        }
        *dword_5c3acc = 0;
    }
    hwnd
}

// ---------------------------------------------------------------------------
// 0x00553B30 - envelope load, first/second allocation and release
// ---------------------------------------------------------------------------

/// `sub_553B30`: acquire the envelope; when `sub_56DD30` fails return the
/// envelope unchanged, otherwise size it, allocate flags `a2^0x10`, copy the
/// envelope into the first block, release the original, allocate a second
/// block with flags `a2`, attach both on success and finally release the first
/// block (or the envelope when no first block existed).  The second allocation
/// is returned; failures yield null.
pub fn sub_553b30_upgrade(
    a1: u32,
    a2: u32,
    mut acquire: impl FnMut(u32, u32) -> Option<u32>,
    mut validate: impl FnMut(u32) -> bool,
    mut size_of: impl FnMut(u32) -> u32,
    mut allocate: impl FnMut(u32, u32, u32) -> Option<u32>,
    mut copy_block: impl FnMut(u32, u32, u32),
    mut release: impl FnMut(u32),
    mut attach: impl FnMut(u32, u32),
) -> Option<u32> {
    let envelope = acquire(a1, a2)?;
    if !validate(envelope) {
        return Some(envelope);
    }
    let size = size_of(envelope);
    let first = allocate(a1, size, a2 ^ 0x10);
    let mut retained = envelope;
    let mut result = None;
    if let Some(first) = first {
        copy_block(envelope, first, size);
        release(envelope);
        retained = first;
        if let Some(second) = allocate(a1, size, a2) {
            attach(first, second);
            result = Some(second);
        }
    }
    release(retained);
    result
}

// ---------------------------------------------------------------------------
// 0x00553D10 - async reader initialization
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub553d10Outcome {
    pub base: u32,
    pub head: u32,
    pub spins: u32,
}

/// `sub_553D10`: tear down any existing reader, allocate
/// `40*(2*streams)+140` bytes with name tag `0x5aa250`, store the back-pointer
/// at `+0x14`, initialize four list heads at `+0x1c/0x38/0x54/0x70`, pair each
/// of `2*streams` entries (`base+0x1c` with `base+0x8c+40*i`), register the
/// two callbacks `(0x553c90,4,3,-1)` and `(0x5544a0,0,1)`, then spin calling
/// `sub_546790(head)` until the head at `base+0` becomes nonzero.
pub fn sub_553d10_upgrade(
    streams: u32,
    flags: u32,
    global_ptr: &mut u32,
    mut teardown: impl FnMut(u32),
    mut allocate: impl FnMut(u32, u32, u32) -> u32,
    mut after_alloc: impl FnMut(u32, u32),
    mut init_list: impl FnMut(u32),
    mut init_entry: impl FnMut(u32, u32),
    mut register_first: impl FnMut(u32, u32, u32, i32),
    mut register_second: impl FnMut(u32, u32, u32),
    mut spin: impl FnMut(u32, &mut u32),
) -> Sub553d10Outcome {
    if *global_ptr != 0 {
        teardown(*global_ptr);
    }
    let count = streams.wrapping_mul(2);
    let size = 40u32.wrapping_mul(count).wrapping_add(140);
    let base = allocate(0x005a_a250, size, flags);
    *global_ptr = base;
    after_alloc(base, size);
    for off in [0x1c, 0x38, 0x54, 0x70] {
        init_list(base.wrapping_add(off));
    }
    for index in 0..count {
        let entry = base
            .wrapping_add(0x8c)
            .wrapping_add(40u32.wrapping_mul(index));
        init_entry(base.wrapping_add(0x1c), entry);
    }
    register_first(0x0055_3c90, 4, 3, -1);
    register_second(0x0055_44a0, 0, 1);
    let mut head = 0u32;
    let mut spins = 0u32;
    while head == 0 {
        spin(base, &mut head);
        spins = spins.wrapping_add(1);
        if spins > 1_000_000 {
            break;
        }
    }
    Sub553d10Outcome { base, head, spins }
}

// ---------------------------------------------------------------------------
// 0x00555300 - timed allocation wrapper
// ---------------------------------------------------------------------------

/// `sub_555300`: measure into `v10`, probe `(a1,a2)` unconditionally, return 0
/// when `v10` is zero; otherwise call `564690(v10/450 + 400, v10 % 450)`,
/// release `a2`, store `v10` at `dword_5C399C`, reserve `v10`, and return `a2`.
pub fn sub_555300_upgrade(
    a1: u32,
    a2: u32,
    mut measure: impl FnMut() -> u32,
    mut probe: impl FnMut(u32, u32),
    mut notify_wrap: impl FnMut(u32, u32),
    mut release_block: impl FnMut(u32),
    mut reserve_block: impl FnMut(u32),
    global_5c399c: &mut u32,
) -> u32 {
    let v10 = measure();
    probe(a1, a2);
    if v10 == 0 {
        return 0;
    }
    let quotient = (v10 as i32).wrapping_div(450);
    let remainder = (v10 as i32).wrapping_rem(450);
    notify_wrap(quotient.wrapping_add(400) as u32, remainder as u32);
    release_block(a2);
    *global_5c399c = v10;
    reserve_block(v10);
    a2
}

// ---------------------------------------------------------------------------
// 0x005569C0 - fixed-point volume table setup
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5569c0State {
    pub initialized: u32,
    pub mode_arg: u32,
    pub precision: u32,
    pub header_word: u32,
    pub data_ptr: u32,
    pub slots: [u32; 65],
}

impl Default for Sub5569c0State {
    fn default() -> Self {
        Self {
            initialized: 0,
            mode_arg: 0,
            precision: 0,
            header_word: 0,
            data_ptr: 0,
            slots: [0; 65],
        }
    }
}

fn sub_5569c0_rounded_product(product: i64) -> u32 {
    (product.wrapping_add(0x8000) >> 16) as u32
}

/// `sub_5569C0`: optional table initialization, store `(word0<<16)|word2` in
/// `dword_9EC2EC`, `a1+4` pointer, precision 32 and `a2`; slot 1 is the
/// rounded `(tab1[0]<<15)*tab2[0]>>16` product and slots `i+1` for `i=1..63`
/// are the rounded `(tab1[i]*a3<<12)*tab2[i]>>16` products.  Returns slot 64.
pub fn sub_5569c0_upgrade(
    state: &mut Sub5569c0State,
    a1_words: [u16; 2],
    a1_ptr: u32,
    a2: u32,
    a3: u32,
    tab1: &[u32; 64],
    tab2: &[u32; 64],
    mut init_tables: impl FnMut(),
) -> u32 {
    if state.initialized == 0 {
        init_tables();
    }
    state.mode_arg = a2;
    state.precision = 32;
    state.header_word = ((a1_words[0] as u32) << 16) | a1_words[1] as u32;
    state.data_ptr = a1_ptr.wrapping_add(4);
    let first_product =
        (tab1[0].wrapping_shl(15) as i32 as i64).wrapping_mul(tab2[0] as i32 as i64);
    let first = sub_5569c0_rounded_product(first_product);
    state.slots[1] = first;
    let mut last = first;
    for index in 1..64usize {
        let scaled = tab1[index].wrapping_mul(a3).wrapping_shl(12) as i32;
        let product = (tab2[index] as i32 as i64).wrapping_mul(scaled as i64);
        let value = sub_5569c0_rounded_product(product);
        state.slots[index + 1] = value;
        last = value;
    }
    last
}

// ---------------------------------------------------------------------------
// 0x00557D80 - WSA startup and provider table registration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub557d80State {
    pub alloc_handle_field: u32,
    pub initialized: u32,
    pub count: u32,
    pub slots_a: Vec<u32>,
    pub slots_b: Vec<u32>,
    pub c4_value: u32,
}

impl Default for Sub557d80State {
    fn default() -> Self {
        Self {
            alloc_handle_field: 0,
            initialized: 0,
            count: 0,
            slots_a: Vec::new(),
            slots_b: Vec::new(),
            c4_value: 0,
        }
    }
}

pub const SUB_557D80_HANDLE_FIELD: u32 = 0x005c_57c4;
pub const SUB_557D80_TABLE_FIELD: u32 = 0x005c_7644;
pub const SUB_557D80_RESULT: u32 = 0x005c_57c8;

/// `sub_557D80`: lazily create the handle field, and only when not already
/// initialized and `WSAStartup(0x101)` succeeds, probe the provider; on a
/// nonzero probe set initialized, call the post hook, append the two table
/// field tags at slot `count`, increment the count and optionally set the
/// global at `0x5C57C4` from `a1`; always `WSACleanup` inside that block and
/// return `0x5C57C8` iff initialized is nonzero.
pub fn sub_557d80_upgrade(
    state: &mut Sub557d80State,
    a1: u32,
    a2: u32,
    mut alloc_handle: impl FnMut(u32) -> u32,
    mut wsa_startup: impl FnMut(u32) -> bool,
    mut provider_probe: impl FnMut(u32) -> bool,
    mut after_init: impl FnMut(),
    mut wsa_cleanup: impl FnMut(),
) -> u32 {
    if state.alloc_handle_field == 0 {
        state.alloc_handle_field = alloc_handle(a2);
    }
    if state.initialized == 0 && wsa_startup(0x101) {
        if provider_probe(0) {
            state.initialized = 1;
            after_init();
            let index = state.count as usize;
            if index < state.slots_a.len() {
                state.slots_a[index] = SUB_557D80_HANDLE_FIELD;
                state.slots_b[index] = SUB_557D80_TABLE_FIELD;
            } else {
                state.slots_a.push(SUB_557D80_HANDLE_FIELD);
                state.slots_b.push(SUB_557D80_TABLE_FIELD);
            }
            state.count = state.count.wrapping_add(1);
            if a1 != 0 {
                state.c4_value = a1;
            }
        }
        wsa_cleanup();
    }
    if state.initialized != 0 {
        SUB_557D80_RESULT
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005580A0 - UDP/stream socket setup
// ---------------------------------------------------------------------------

pub const SUB_5580A0_FAMILY: u16 = 6;
pub const SUB_5580A0_PORT: u16 = 0x0452;
pub const SUB_5580A0_ADDR_LENGTH: i32 = 14;

/// `sub_5580A0`: `socket(6,2,1000)`; failure returns -1 without any option
/// call.  Otherwise sets options `(0xFFFF,32)`, `(0xFFFF,16399)`,
/// `(1000,16399)` to 1, calls the post hook, writes family 6 and big-endian
/// port `0x0452` at `+12`, requires bind success, `getsockname` success and
/// an unchanged length of 14; every later failure closes the socket.
pub fn sub_5580a0_upgrade(
    addr: &mut [u8; 16],
    mut socket: impl FnMut(i32, i32, i32) -> i32,
    mut setsockopt: impl FnMut(i32, i32, i32, i32, u32) -> i32,
    mut after_options: impl FnMut(),
    mut bind: impl FnMut(i32, &[u8; 16], i32) -> bool,
    mut getsockname: impl FnMut(i32, &mut [u8; 16], &mut i32) -> bool,
    mut close: impl FnMut(i32),
) -> i32 {
    let handle = socket(6, 2, 1000);
    if handle == -1 {
        return -1;
    }
    let _ = setsockopt(handle, 0xffff, 32, 1, 4);
    let _ = setsockopt(handle, 0xffff, 16399, 1, 4);
    let _ = setsockopt(handle, 1000, 16399, 1, 4);
    after_options();
    addr[0..2].copy_from_slice(&SUB_5580A0_FAMILY.to_le_bytes());
    addr[12..14].copy_from_slice(&SUB_5580A0_PORT.to_be_bytes());
    if bind(handle, addr, SUB_5580A0_ADDR_LENGTH) {
        let mut length = SUB_5580A0_ADDR_LENGTH;
        if getsockname(handle, addr, &mut length) && length == SUB_5580A0_ADDR_LENGTH {
            return handle;
        }
    }
    close(handle);
    -1
}

// ---------------------------------------------------------------------------
// 0x0055EBE0 - modem comm-properties probe
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55ebe0CommProp {
    pub w_packet_length: u16,
    pub dw_prov_spec1: u32,
}

impl Default for Sub55ebe0CommProp {
    fn default() -> Self {
        Self {
            w_packet_length: 0,
            dw_prov_spec1: 0,
        }
    }
}

pub const SUB_55EBE0_BUFFER_BYTES: usize = 8000;
pub const SUB_55EBE0_PACKET_LENGTH: u16 = 0x1000;
pub const SUB_55EBE0_PROV_SPEC1: u32 = 0xe73c_f52e;
pub const SUB_55EBE0_PROV_CHAR_OFFSET: u32 = 0x3c;

/// `sub_55EBE0`: zero an 8000-byte buffer, store `8000` at its head, call
/// `sub_58B42E(device,0,0,1,buffer,"CommData modem")` and fail on nonzero.
/// Load `offset=buf[0x14]` and `handle=buf[offset]`, set
/// `wPacketLength=4096` and `dwProvSpec1=0xE73CF52E`, query properties, always
/// close the handle, fail if the query failed, otherwise store the *address*
/// `prop_base+0x3c` (not the field value) at `dword_9EEB58` and return 1.
pub fn sub_55ebe0_upgrade(
    device: u32,
    prop_base: u32,
    dword_9eeb58: &mut u32,
    mut open_query: impl FnMut(u32, u32, &mut [u8; SUB_55EBE0_BUFFER_BYTES]) -> bool,
    mut get_properties: impl FnMut(u32, &mut Sub55ebe0CommProp) -> bool,
    mut close_handle: impl FnMut(u32),
) -> i32 {
    let mut buffer = [0u8; SUB_55EBE0_BUFFER_BYTES];
    buffer[0..4].copy_from_slice(&(SUB_55EBE0_BUFFER_BYTES as u32).to_le_bytes());
    if !open_query(device, SUB_55EBE0_BUFFER_BYTES as u32, &mut buffer) {
        return 0;
    }
    let offset = read_u32(&buffer, 0x14) as usize;
    let handle = read_u32(&buffer, offset);
    let mut properties = Sub55ebe0CommProp {
        w_packet_length: SUB_55EBE0_PACKET_LENGTH,
        dw_prov_spec1: SUB_55EBE0_PROV_SPEC1,
    };
    let ok = get_properties(handle, &mut properties);
    close_handle(handle);
    if !ok {
        return 0;
    }
    *dword_9eeb58 = prop_base.wrapping_add(SUB_55EBE0_PROV_CHAR_OFFSET);
    1
}

// ---------------------------------------------------------------------------
// 0x0055EFE0 - attach, wait loop and shutdown
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub55efe0State {
    pub object: u32,
    pub status: u32,
    pub primary_status: u32,
    pub exit_flag: u32,
    pub ctx_handle: u32,
}

/// `sub_55EFE0`: call `sub_55E8F0(*(obj+64),this)`.  On failure write status
/// -2147483646, clear the object and return 0.  On success store the result of
/// `sub_55E7F0(ctx==0)` in the status; when that is zero set status 2,
/// compute `exit_flag = ctx==0 || aux_ok`, clear the primary status, delay,
/// pump messages until exit_flag becomes zero (`GetMessage` true runs
/// translate/dispatch, false calls `sub_546790(1)`), then run the cleanup and
/// return `sub_55E6C0`.
pub fn sub_55efe0_upgrade(
    state: &mut Sub55efe0State,
    this_value: u32,
    mut attach: impl FnMut(u32, u32) -> bool,
    mut get_status: impl FnMut(bool) -> u32,
    mut aux_ok: impl FnMut(u32) -> bool,
    mut delay: impl FnMut(),
    mut pump_message: impl FnMut(&mut Sub55efe0State) -> bool,
    mut translate_dispatch: impl FnMut(&mut Sub55efe0State),
    mut wait_sleep: impl FnMut(&mut Sub55efe0State, u32),
    mut cleanup: impl FnMut(),
    mut shutdown: impl FnMut() -> i32,
) -> i32 {
    if attach(state.object, this_value) {
        let ctx_missing = state.ctx_handle == 0;
        state.status = get_status(ctx_missing);
        if state.status == 0 {
            state.status = 2;
            let exit = ctx_missing || aux_ok(state.ctx_handle);
            state.exit_flag = u32::from(exit);
            state.primary_status = 0;
            delay();
            while state.exit_flag != 0 {
                if pump_message(state) {
                    translate_dispatch(state);
                } else {
                    wait_sleep(state, 1);
                }
            }
            cleanup();
        }
        shutdown()
    } else {
        state.status = (-2_147_483_646i32) as u32;
        state.object = 0;
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0056F830 - stack buffer setup and forwarded encode call
// ---------------------------------------------------------------------------

/// `sub_56F830`: `v15=sub_56E170(a3)`, total = `align4(12*(a2+v15))`; use an
/// alloca buffer when total is below the available stack, otherwise null;
/// zero/fill `12*a2` bytes with `a4`; return `sub_56F760(a1,v15-1,buffer,
/// a2,a3)`.
pub fn sub_56f830_upgrade(
    a1: u32,
    a2: i32,
    a3: i32,
    a4: u32,
    mut encoded_count: impl FnMut(i32) -> i32,
    stack_avail: impl FnOnce() -> u32,
    mut alloca_stack: impl FnMut(u32) -> u32,
    mut fill: impl FnMut(u32, u32, u32),
    mut encode: impl FnMut(u32, i32, u32, i32, i32) -> i32,
) -> i32 {
    let v15 = encoded_count(a3);
    let total = 12u32
        .wrapping_mul((a2.wrapping_add(v15)) as u32)
        .wrapping_add(3)
        & !3u32;
    let buffer = if total < stack_avail() {
        alloca_stack(total)
    } else {
        0
    };
    let zero_bytes = 12u32.wrapping_mul(a2 as u32);
    fill(buffer, a4, zero_bytes);
    encode(a1, v15.wrapping_sub(1), buffer, a2, a3)
}

// ---------------------------------------------------------------------------
// 0x0056FCD0 - primary/secondary queue drain
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub56fcd0State {
    pub primary: VecDeque<u32>,
    pub secondary: VecDeque<u32>,
    pub flag28: bool,
    pub busy29: bool,
    pub callback_present: bool,
    pub callback_ctx: u32,
}

/// `sub_56FCD0`: save `byte+0x28`, set `byte+0x29=1`.  Only when the saved
/// flag is nonzero, loop: pop primary or, when empty, pop secondary; if
/// `sub_56FBB0(a1,item)` accepts, push the item to secondary, invoke the
/// optional callback with `(ctx=[a1+4], item)` and stop when `byte+0x28` is
/// zero; otherwise push it back to primary.  `byte+0x29` is always cleared on
/// exit.
pub fn sub_56fcd0_upgrade(
    state: &mut Sub56fcd0State,
    mut accept: impl FnMut(&mut Sub56fcd0State, u32) -> bool,
    mut callback: impl FnMut(&mut Sub56fcd0State, u32, u32),
) {
    let old = state.flag28;
    state.busy29 = true;
    if old {
        loop {
            let item = state
                .primary
                .pop_front()
                .or_else(|| state.secondary.pop_front())
                .unwrap_or(0);
            if accept(state, item) {
                state.secondary.push_back(item);
                if state.callback_present {
                    let ctx = state.callback_ctx;
                    callback(state, ctx, item);
                }
                if !state.flag28 {
                    break;
                }
            } else {
                state.primary.push_back(item);
                if !state.flag28 {
                    break;
                }
            }
        }
    }
    state.busy29 = false;
}

// ---------------------------------------------------------------------------
// 0x0057E8B0 - block decode traversal
// ---------------------------------------------------------------------------

/// `sub_57E8B0`: rows = big-endian dword at `+2` shifted right 8; cols =
/// big-endian dword at `+6` shifted right 16.  When `a3 != 0` and rows > 0,
/// repeat outer steps of `8*cols` while the counter is below rows; each outer
/// step calls `sub_57E560(out, 2*cols, in)` `ceil(cols/4)` times, advancing
/// out and in by 8 per call, then advances out by `6*cols` more.  Returns rows.
pub fn sub_57e8b0_upgrade(
    header: &[u8],
    out_base: u32,
    input_base: u32,
    enabled: bool,
    mut decode_four: impl FnMut(u32, u32, u32),
) -> u32 {
    let rows = read_u32(header, 2).swap_bytes() >> 8;
    let cols = read_u32(header, 6).swap_bytes() >> 16;
    if !enabled || rows == 0 || cols == 0 {
        return rows;
    }
    let rows_i = rows as i32;
    let cols_i = cols as i32;
    let outer_step = 8i32.wrapping_mul(cols_i);
    let extra_out = 6i32.wrapping_mul(cols_i) as u32;
    let mut outer = 0i32;
    let mut out = out_base;
    let mut input = input_base.wrapping_add(8);
    while outer < rows_i {
        let mut i = 0i32;
        while i < cols_i {
            decode_four(out, 2i32.wrapping_mul(cols_i) as u32, input);
            i = i.wrapping_add(4);
            out = out.wrapping_add(8);
            input = input.wrapping_add(8);
        }
        out = out.wrapping_add(extra_out);
        outer = outer.wrapping_add(outer_step);
    }
    rows
}

// ---------------------------------------------------------------------------
// 0x005808F0 - 40-byte three-key record lookup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5808f0Record {
    pub key0: u32,
    pub key1: u32,
    pub raw2: u32,
    pub field4: u32,
    pub limit_zero: u32,
    pub limit_nonzero: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5808f0Table {
    pub count: i32,
    pub records: Vec<Sub5808f0Record>,
}

/// `sub_5808F0`: obtain the table with `dword_9E801C(0)`; a count below 1
/// returns 0.  Scan 1-based: keys 0/1 must equal `a1/a2`,
/// `((raw2+1)&0xFFFFFFFE)` must equal `a4`, word 4 must be nonzero, and `a3`
/// must be strictly below word 6 (when `a5!=0`) or word 5 (when `a5==0`).
/// Return the matching 1-based index or 0.
pub fn sub_5808f0_upgrade(
    mut acquire: impl FnMut(u32) -> Sub5808f0Table,
    a1: u32,
    a2: u32,
    a3: i32,
    a4: u32,
    a5: bool,
) -> i32 {
    let table = acquire(0);
    if table.count < 1 {
        return 0;
    }
    for index in 1..=table.count {
        let Some(record) = table.records.get((index - 1) as usize) else {
            return 0;
        };
        if record.key0 != a1 || record.key1 != a2 {
            continue;
        }
        if record.raw2.wrapping_add(1) & 0xffff_fffe != a4 {
            continue;
        }
        if record.field4 == 0 {
            continue;
        }
        let limit = if a5 {
            record.limit_nonzero
        } else {
            record.limit_zero
        };
        if a3 < limit as i32 {
            return index;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00582970 - 8-bit MMX mixing kernel
// ---------------------------------------------------------------------------

fn sub_mmx_paddw_32(accumulator: u32, step: u32) -> u32 {
    let lo = (accumulator as u16).wrapping_add(step as u16) as u32;
    let hi = ((accumulator >> 16) as u16).wrapping_add((step >> 16) as u16) as u32;
    lo | (hi << 16)
}

/// `sub_582970`: do-while loop executes `max(a2,1)` times.  Each iteration
/// unpacks the low four bytes of the mm0 state with the four source bytes,
/// multiplies the first two word pairs by the two shifted weight words from
/// the complemented accumulator (`mm1`), shifts the resulting low dword
/// logically right by 23, stores its low byte, keeps the shifted 64-bit result
/// as the next mm0 state, adds the weight step in wrapping 16-bit lanes and
/// advances the 64-bit `(index:low)` accumulator by `(a7:a8)`.  On exit the
/// low/high halves are stored back to `a6`/`a5`.
pub fn sub_582970_upgrade(
    mut mm0: u64,
    count: i32,
    src: &[u8],
    src_offset: usize,
    dst: &mut [u8],
    a5_high: &mut u32,
    a6_low: &mut u32,
    a7_step_high: u32,
    a8_step_low: u32,
) -> usize {
    let mut mm1 = ((*a6_low >> 16) | *a6_low) ^ 0xffff;
    let step_source = a8_step_low.wrapping_sub(1);
    let weight_step = (step_source | (step_source >> 16)) ^ 0xffff;
    let mut accumulator = ((*a5_high as u64) << 32) | (*a6_low as u64);
    let step = ((a7_step_high as u64) << 32) | a8_step_low as u64;
    let iterations = count.max(1) as usize;
    for index in 0..iterations {
        let source_index = ((accumulator >> 32) as u32 as usize).wrapping_add(src_offset);
        let source = [
            src.get(source_index).copied().unwrap_or(0),
            src.get(source_index.wrapping_add(1)).copied().unwrap_or(0),
        ];
        let state_bytes = mm0.to_le_bytes();
        let weight0 = ((mm1 & 0xffff) >> 1) as i32;
        let weight1 = ((mm1 >> 16) >> 1) as i32;
        let low_product = (state_bytes[0] as i32) * weight0 + (source[0] as i32) * weight1;
        mm0 = (low_product as u32 as u64) >> 23;
        dst[index] = mm0 as u8;
        mm1 = sub_mmx_paddw_32(mm1, weight_step);
        accumulator = accumulator.wrapping_add(step);
    }
    *a6_low = accumulator as u32;
    *a5_high = (accumulator >> 32) as u32;
    iterations
}

// ---------------------------------------------------------------------------
// 0x00582A90 - 16-bit MMX mixing kernel
// ---------------------------------------------------------------------------

/// `sub_582A90`: do-while loop executes `max(count,1)` times.  Each iteration
/// reads two signed 16-bit samples from `src+2*index`, multiplies them by the
/// two weight words (`mm1>>1`, low dword), shifts the 32-bit sum logically
/// right by 15 and stores its low 16 bits.  `mm1` is incremented in wrapping
/// 16-bit lanes by the complemented `(a7-1)` vector and the 64-bit
/// `(index:low)` accumulator is advanced by `(a6:a7)`.
pub fn sub_582a90_upgrade(
    count: i32,
    src: &[u8],
    dst: &mut [u16],
    a4_high: &mut u32,
    a5_low: &mut u32,
    a6_step_high: u32,
    a7_step_low: u32,
) -> usize {
    let accumulator_low = *a5_low;
    let mut mm1 = ((accumulator_low >> 16) | accumulator_low) ^ 0xffff;
    let step_source = a7_step_low.wrapping_sub(1);
    let weight_step = (step_source | (step_source >> 16)) ^ 0xffff;
    let mut accumulator = ((*a4_high as u64) << 32) | accumulator_low as u64;
    let step = ((a6_step_high as u64) << 32) | a7_step_low as u64;
    let iterations = count.max(1) as usize;
    for index in 0..iterations {
        let sample_index = ((accumulator >> 32) as u32 as usize).wrapping_mul(2);
        let sample0 = read_u16(src, sample_index) as i16 as i32;
        let sample1 = read_u16(src, sample_index.wrapping_add(2)) as i16 as i32;
        let weight0 = ((mm1 & 0xffff) >> 1) as i16 as i32;
        let weight1 = ((mm1 >> 16) >> 1) as i16 as i32;
        let sum = sample0
            .wrapping_mul(weight0)
            .wrapping_add(sample1.wrapping_mul(weight1));
        dst[index] = ((sum as u32) >> 15) as u16;
        mm1 = sub_mmx_paddw_32(mm1, weight_step);
        accumulator = accumulator.wrapping_add(step);
    }
    *a5_low = accumulator as u32;
    *a4_high = (accumulator >> 32) as u32;
    iterations
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade33_sub_4f7160_registry_play_probe() {
        let log = RefCell::new(Vec::<&str>::new());
        let out = sub_4f7160_upgrade(
            || 17,
            || {
                log.borrow_mut().push("open");
                0
            },
            || {
                log.borrow_mut().push("query");
                (0, *b"play\0\0\0\0")
            },
            || log.borrow_mut().push("set"),
            || log.borrow_mut().push("flush"),
            || {
                log.borrow_mut().push("close");
                0
            },
        );
        assert_eq!(out.result, 0);
        assert!(out.enabled);
        assert_eq!(out.dword_825930, 17);
        assert_eq!(log.into_inner(), ["open", "query", "set", "flush", "close"]);

        let mut log = Vec::new();
        let out = sub_4f7160_upgrade(
            || 3,
            || {
                log.push("open");
                5
            },
            || panic!("query must not run after open failure"),
            || panic!("must not write on failure"),
            || panic!("must not flush after open failure"),
            || panic!("must not close after open failure"),
        );
        assert_eq!(out.result, 5);
        assert!(!out.enabled);
        assert_eq!(log, ["open"]);

        let out = sub_4f7160_upgrade(
            || 0,
            || 0,
            || (0, *b"stop\0\0\0\0"),
            || panic!("must not set a non-play value"),
            || {},
            || 9,
        );
        assert_eq!(out.result, 9);
        assert!(!out.enabled);

        let out = sub_4f7160_upgrade(
            || 0,
            || 0,
            || (87, *b"play\0\0\0\0"),
            || panic!("query failure must win"),
            || {},
            || 2,
        );
        assert_eq!(out.result, 2);
        assert!(!out.enabled);
    }

    #[test]
    fn retail_align_upgrade33_sub_4fadb0_refcount_and_recursive_index_four() {
        let names = [
            b"n0".to_vec(),
            b"n1".to_vec(),
            b"n2".to_vec(),
            b"n3".to_vec(),
            b"n4".to_vec(),
            b"n5".to_vec(),
        ];
        let mut table = Sub4fadb0Table::default();
        table.refcount[5] = 2;
        let mut load_calls = Vec::new();
        assert_eq!(
            sub_4fadb0_upgrade(
                &mut table,
                5,
                &names,
                |_| panic!("referenced entry does not reinstall"),
                |name, index| {
                    load_calls.push((name.to_vec(), index));
                    Some(99)
                }
            ),
            1
        );
        assert_eq!(table.refcount[5], 3);
        assert!(load_calls.is_empty());

        let mut table = Sub4fadb0Table::default();
        let mut seen = Vec::new();
        assert_eq!(
            sub_4fadb0_upgrade(
                &mut table,
                0,
                &names,
                |_| false,
                |name, index| {
                    seen.push((name.to_vec(), index));
                    Some(42)
                }
            ),
            1
        );
        assert_eq!(seen, vec![(b"n0".to_vec(), 0)]);
        assert_eq!(table.name, Some(b"n0".to_vec()));
        assert_eq!(table.handle[0], Some(42));
        assert_eq!(table.refcount[0], 1);

        let mut table = Sub4fadb0Table::default();
        assert_eq!(
            sub_4fadb0_upgrade(
                &mut table,
                4,
                &names,
                |index| index != 4,
                |_, index| if index == 5 { Some(55) } else { None }
            ),
            0
        );
        assert_eq!(table.refcount[5], 1);
        assert_eq!(table.refcount[4], 0);
        assert_eq!(table.handle[5], Some(55));
        assert_eq!(table.handle[4], None);

        let mut table = Sub4fadb0Table::default();
        assert_eq!(
            sub_4fadb0_upgrade(
                &mut table,
                4,
                &names,
                |index| index == 4,
                |_, index| if index == 5 { Some(5) } else { Some(4) }
            ),
            1
        );
        assert_eq!(table.name, Some(b"n5".to_vec()));
        assert_eq!(table.refcount[5], 1);
        assert_eq!(table.refcount[4], 1);
        assert_eq!(table.handle[4], Some(4));

        let mut table = Sub4fadb0Table::default();
        assert_eq!(
            sub_4fadb0_upgrade(&mut table, 2, &names, |_| false, |_, _| None),
            0
        );
        assert_eq!(table.refcount[2], 0);
        assert_eq!(table.handle[2], None);
    }

    #[test]
    fn retail_align_upgrade33_sub_4f25a0_server_list_branches() {
        let config = [0x5a; 16];
        let mut table = Sub4f25a0Table::default();
        let mut probe_called = false;
        let ret = sub_4f25a0_upgrade(
            &mut table,
            11,
            22,
            0,
            config,
            || {},
            |a, b| {
                assert_eq!((a, b), (11, 22));
                false
            },
            || {
                probe_called = true;
                true
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(table.count, 0);
        assert!(!probe_called);

        let mut table = Sub4f25a0Table::default();
        let ret = sub_4f25a0_upgrade(&mut table, 1, 2, 0, config, || {}, |_, _| true, || true);
        assert_eq!(ret, 0);
        assert_eq!(table.count, 1);
        assert_eq!(table.entries[0].kind, 3);
        assert_eq!(table.entries[0].name, "EA NPS");
        assert_eq!(table.entries[0].byte14, 0);
        assert_eq!(table.entries[0].field1c, 0);

        let mut table = Sub4f25a0Table::default();
        let ret = sub_4f25a0_upgrade(&mut table, 1, 2, 1, config, || {}, |_, _| true, || false);
        assert_eq!(ret, 0);
        assert_eq!(table.count, 0);
        assert_eq!(table.entries[0].kind, 2);
        assert_eq!(table.entries[0].name, "TCP");

        let mut table = Sub4f25a0Table::default();
        let mut init_calls = 0;
        let ret = sub_4f25a0_upgrade(
            &mut table,
            1,
            2,
            1,
            config,
            || init_calls += 1,
            |_, _| true,
            || true,
        );
        assert_eq!(init_calls, 1);
        assert_eq!(ret, 11);
        assert_eq!(table.count, 2);
        assert_eq!(table.entries[0].kind, 2);
        assert_eq!(table.entries[1].kind, 3);
        assert_eq!(table.entries[1].config, config);
    }

    #[test]
    fn retail_align_upgrade33_sub_51a120_clip_and_submit() {
        let mut published = None;
        let mut submitted = None;
        let out = sub_51a120_upgrade(
            -5,
            10,
            100,
            90,
            640,
            480,
            |x, y, r, b| published = Some((x, y, r, b)),
            |args, one, bits| {
                submitted = Some((args, one, bits));
                123
            },
        );
        assert_eq!(published, Some((0, 10, 90, 110)));
        assert_eq!(
            out.rect,
            Sub51a120Rect {
                x: 0,
                y: 10,
                width: 90,
                height: 100
            }
        );
        assert_eq!(submitted.unwrap().0, [0.0, 10.0, 90.0, 110.0]);
        assert_eq!(submitted.unwrap().1, 1.0);
        assert_eq!(submitted.unwrap().2, SUB_51A120_SECOND_ARG_BITS);
        assert_eq!(out.result, 123);

        let out = sub_51a120_upgrade(630, 470, 100, 100, 640, 480, |_, _, _, _| {}, |_, _, _| 1);
        assert_eq!(
            out.rect,
            Sub51a120Rect {
                x: 630,
                y: 470,
                width: 10,
                height: 10
            }
        );

        let out = sub_51a120_upgrade(1000, 1000, 5, 7, 640, 480, |_, _, _, _| {}, |_, _, _| 1);
        assert_eq!(
            out.rect,
            Sub51a120Rect {
                x: 639,
                y: 479,
                width: 1,
                height: 1
            }
        );
    }

    #[test]
    fn retail_align_upgrade33_sub_534ad0_texture_descriptor_branches() {
        let mut out_handle = 0u32;
        let mut alloc_args = None;
        let mut released = None;
        let mut uploaded = None;
        let mut create_args = None;
        let out = sub_534ad0_upgrade(
            &mut out_handle,
            &[0x7e, 1, 2, 3],
            7,
            2,
            |name, size, flags| {
                alloc_args = Some((name, size, flags));
                Sub534ad0Buffer {
                    token: 0x99,
                    bytes: vec![0u8; size as usize],
                }
            },
            |buffer, _, a4, flags, _v11| {
                assert_eq!(a4, 2);
                assert_eq!(*flags, 7);
                buffer[4..6].copy_from_slice(&320u16.to_le_bytes());
                buffer[6..8].copy_from_slice(&200u16.to_le_bytes());
                buffer[0x10] = 0xaa;
                *flags = 33;
            },
            |width, height, flags, x, y| {
                create_args = Some((width, height, flags, x, y));
                0x55
            },
            |handle, data, arg| {
                uploaded = Some((handle, data[0], arg));
            },
            |token| released = Some(token),
        );
        assert_eq!(out.mode, 1);
        assert_eq!(out.returned_flags, 33);
        assert_eq!(alloc_args, Some((0x005a_9673, 4 * 2 * 2 + 20, 7)));
        assert_eq!(create_args, Some((320, 200, 33, 0, 0)));
        assert_eq!(out_handle, 0x55);
        assert_eq!(uploaded, Some((0x55, 0xaa, 0)));
        assert_eq!(released, Some(0x99));

        let mut out_handle = 0u32;
        let out = sub_534ad0_upgrade(
            &mut out_handle,
            &[0x78],
            7,
            1,
            |_, size, flags| {
                assert_eq!(size, 24);
                assert_eq!(flags, 0);
                Sub534ad0Buffer {
                    token: 4,
                    bytes: vec![0u8; size as usize],
                }
            },
            |_, _, _, _, _| {},
            |_, _, _, _, _| 0,
            |_, _, _| panic!("no upload with a null handle"),
            |token| assert_eq!(token, 4),
        );
        assert_eq!(out.mode, 0);
        assert_eq!(out.returned_flags, 7);
        assert_eq!(out_handle, 0);

        let out = sub_534ad0_upgrade(
            &mut 0,
            &[1],
            7,
            1,
            |_, size, flags| {
                assert_eq!(size, 24);
                assert_eq!(flags, 7);
                Sub534ad0Buffer {
                    token: 1,
                    bytes: vec![0u8; size as usize],
                }
            },
            |_, _, _, _, _| {},
            |_, _, _, _, _| 0,
            |_, _, _| {},
            |_| {},
        );
        assert_eq!(out.mode, 0);
    }

    #[test]
    fn retail_align_upgrade33_sub_5382e0_cell_table() {
        let mut names = Vec::new();
        let mut built = Vec::new();
        let (tables, result) = sub_5382e0_upgrade(
            |arg| {
                assert_eq!(arg, 0);
                1
            },
            |name| {
                names.push(name.to_string());
                match name {
                    "c000" => Some(Sub5382e0Cell {
                        raw06: 0x1234_5678,
                        raw08: 0x0001_0002,
                    }),
                    "c011" => Some(Sub5382e0Cell {
                        raw06: 0x0005_0000,
                        raw08: 0x0002_0000,
                    }),
                    "c089" => Some(Sub5382e0Cell {
                        raw06: -0x0001_0000,
                        raw08: 0x0003_0000,
                    }),
                    _ => None,
                }
            },
            |slot, cell| built.push((slot, cell)),
            || 77,
        );
        assert_eq!(names.len(), 90);
        assert_eq!(names[0], "c000");
        assert_eq!(names[1], "c001");
        assert_eq!(names[10], "c010");
        assert_eq!(names[11], "c011");
        assert_eq!(names[89], "c089");
        assert_eq!(tables.coords_a[0], 0x1234);
        assert_eq!(tables.coords_b[0], 1);
        assert_eq!(tables.coords_a[20 + 2], 5);
        assert_eq!(tables.coords_b[20 + 2], 2);
        assert_eq!(tables.coords_a[160 + 18], -1);
        assert_eq!(tables.coords_b[160 + 18], 3);
        assert_eq!(tables.coords_a[1], 0);
        assert_eq!(built.len(), 3);
        assert_eq!(built[1].0, 11);
        assert_eq!(built[2].0, 89);
        assert_eq!(result, 77);
    }

    #[test]
    fn retail_align_upgrade33_sub_53ad70_handshake_tree() {
        let mut state = Sub53ad70State::default();
        state.guard = 5;
        let ret = sub_53ad70_upgrade(
            &mut state,
            13,
            |_| panic!("guarded"),
            || {},
            || panic!("guarded"),
            || {},
            || panic!("guarded"),
        );
        assert_eq!(ret, 13);

        let mut state = Sub53ad70State::default();
        state.second_gate = [1, 2, 3, 4, 5, 6];
        state.first_gate = [9, 9, 9, 9, 9, 9];
        let mut first_calls = 0;
        let ret = sub_53ad70_upgrade(
            &mut state,
            7,
            |gate| {
                if gate[0] == 9 {
                    panic!("code is not 13")
                } else {
                    false
                }
            },
            || first_calls += 1,
            || panic!("not reached"),
            || {},
            || panic!("not reached"),
        );
        assert_eq!(ret, 0);
        assert_eq!(first_calls, 0);

        let mut state = Sub53ad70State::default();
        state.first_gate = [1; 6];
        state.second_gate = [2; 6];
        state.flag_72b5b8 = 1;
        state.selector_index = 1;
        state.table[72] = 7;
        let log = RefCell::new(Vec::<&str>::new());
        let ret = sub_53ad70_upgrade(
            &mut state,
            13,
            |gate| gate[0] == 1 || gate[0] == 2,
            || log.borrow_mut().push("first"),
            || {
                log.borrow_mut().push("produce");
                5
            },
            || log.borrow_mut().push("code13"),
            || {
                log.borrow_mut().push("finish");
                41
            },
        );
        assert_eq!(ret, 41);
        assert_eq!(state.last_result, 12);
        assert_eq!(log.into_inner(), ["first", "produce", "code13", "finish"]);

        let mut state = Sub53ad70State::default();
        state.second_gate = [2; 6];
        let mut checks = 0;
        let ret = sub_53ad70_upgrade(
            &mut state,
            0,
            |_| {
                checks += 1;
                checks == 1
            },
            || {},
            || panic!("second check failed"),
            || {},
            || panic!("not reached"),
        );
        assert_eq!(ret, 0);
        assert_eq!(checks, 2);
        assert_eq!(state.last_result, -1);

        let mut state = Sub53ad70State::default();
        state.second_gate = [2; 6];
        state.cleared = 99;
        let ret = sub_53ad70_upgrade(
            &mut state,
            0,
            |_| true,
            || {},
            || -1,
            || {},
            || panic!("no finish for -1"),
        );
        assert_eq!(ret, -1);
        assert_eq!(state.cleared, 0);
        assert_eq!(state.last_result, -1);
    }

    #[test]
    fn retail_align_upgrade33_sub_546680_thread_record() {
        let lock_log = RefCell::new(Vec::<&str>::new());
        let mut created = Vec::new();
        let mut a6 = [9u32; 5];
        let mut init_calls = 0;
        let ret = sub_546680_upgrade(
            0x1111,
            0x2222,
            0x33,
            0x4000,
            0xdead_beef,
            &mut a6,
            true,
            || lock_log.borrow_mut().push("enter"),
            || init_calls += 1,
            |stack, params| {
                created.push((stack, params));
                Some((0x700, 0x800))
            },
            |handle| {
                lock_log
                    .borrow_mut()
                    .push(if handle == 0x700 { "after" } else { "bad" })
            },
            |handle| {
                lock_log
                    .borrow_mut()
                    .push(if handle == 0x700 { "resume" } else { "bad" })
            },
            |params| {
                lock_log.borrow_mut().push("sleep");
                params[0] = 0;
            },
            || lock_log.borrow_mut().push("leave"),
        );
        assert_eq!(ret, 0x700);
        assert_eq!(init_calls, 1);
        assert_eq!(a6, [0x700, 0x4000, 0x33, 0, 0x800]);
        assert_eq!(created, vec![(0x4000, [0, 0xdead_beef, 0, 0x1111, 0x2222])]);
        assert_eq!(
            lock_log.into_inner(),
            ["enter", "after", "resume", "sleep", "leave"]
        );

        let mut a6 = [9u32; 5];
        let log = RefCell::new(Vec::<&str>::new());
        let ret = sub_546680_upgrade(
            1,
            2,
            3,
            0x1000,
            0x10,
            &mut a6,
            false,
            || log.borrow_mut().push("enter"),
            || panic!("no init needed"),
            |_, _| None,
            |_| panic!("not created"),
            |_| panic!("not created"),
            |_| panic!("not created"),
            || log.borrow_mut().push("leave"),
        );
        assert_eq!(ret, 0);
        assert_eq!(a6, [9; 5]);
        assert_eq!(log.into_inner(), ["enter", "leave"]);
    }

    #[test]
    fn retail_align_upgrade33_sub_549dc4_prefix_state_machine() {
        let mut record = Sub549dc4Record {
            base: 0x1000,
            owner: 0x50,
            field_0c: 0x60,
            cached: 0,
            state: 1,
            bucket_index: 2,
            prefix_a: [0, 0, 0, 0],
            prefix_b: [0; 12],
            input_a: [0, 0, 0, 0],
            input_b: [0; 12],
        };
        let mut owner_calls = Vec::new();
        let out = sub_549dc4_upgrade(
            &mut record,
            0x2000,
            |ctx, a, b| {
                assert_eq!(ctx, 0x2008);
                assert_eq!(a.len(), 4);
                assert_eq!(b.len(), 12);
                0x1111
            },
            |owner, ctx| owner_calls.push((owner, ctx)),
            |input, entry| {
                assert_eq!(entry, 0x1000 + 88);
                assert_eq!(*input, [0, 0, 0, 0]);
                0x2222
            },
            |_, _, _| panic!("state 1 and equal prefixes must not build"),
        );
        assert_eq!(out.result, 0);
        assert_eq!(out.entry_offset, 0x1058);
        assert_eq!(out.slot18, 0x1111);
        assert_eq!(out.slot10, 0x2222);
        assert!(!out.built);
        assert_eq!(owner_calls, [(0x50, 0x2000)]);

        let mut record = Sub549dc4Record {
            base: 0x1000,
            owner: 1,
            field_0c: 2,
            cached: 0,
            state: 0,
            bucket_index: -1,
            prefix_a: [1, 0, 0, 0],
            prefix_b: [0; 12],
            input_a: [1, 0, 0, 0],
            input_b: [7; 12],
        };
        let out = sub_549dc4_upgrade(
            &mut record,
            0,
            |_, _, _| 0,
            |_, _| {},
            |_, _| 0,
            |_, _, _| panic!("nonzero prefix first word must enter state 2"),
        );
        assert_eq!(out.result, 0);
        assert_eq!(record.state, 2);
        assert_eq!(out.entry_offset, 0x1000u32.wrapping_sub(44));
        assert!(!out.built);

        let mut record = Sub549dc4Record {
            base: 0x1000,
            owner: 1,
            field_0c: 0x77,
            cached: 0,
            state: 0,
            bucket_index: 0,
            prefix_a: [0, 0, 0, 0],
            prefix_b: [0; 12],
            input_a: [3, 4, 5, 6],
            input_b: [8; 12],
        };
        let mut built_args = None;
        let out = sub_549dc4_upgrade(
            &mut record,
            0,
            |_, _, _| 0,
            |_, _| {},
            |_, _| 0,
            |field, a, b| {
                built_args = Some((field, *a, *b));
                0x9999
            },
        );
        assert_eq!(out.result, 0);
        assert!(out.built);
        assert_eq!(record.state, 1);
        assert_eq!(record.cached, 0x9999);
        assert_eq!(record.prefix_a, [3, 4, 5, 6]);
        assert_eq!(record.prefix_b, [8; 12]);
        assert_eq!(built_args, Some((0x77, [3, 4, 5, 6], [8; 12])));
    }

    #[test]
    fn retail_align_upgrade33_sub_54ab80_enumeration() {
        let mut state = Sub54ab80State::default();
        assert_eq!(
            sub_54ab80_upgrade(
                &mut state,
                b"dir/",
                |_| panic!("no handle"),
                |_| panic!("no handle"),
                |_| panic!("no handle")
            ),
            None
        );

        let mut state = Sub54ab80State {
            handle: Some(9),
            buffer: Vec::new(),
        };
        let mut next_calls = 0;
        let mut closed = None;
        let mut attrs_seen = Vec::new();
        let got = sub_54ab80_upgrade(
            &mut state,
            b"C:/data/",
            |handle| {
                assert_eq!(handle, 9);
                next_calls += 1;
                if next_calls == 1 {
                    Some(Sub54ab80FindData {
                        file_name: "file.bin".into(),
                    })
                } else {
                    None
                }
            },
            |handle| closed = Some(handle),
            |path| {
                attrs_seen.push(path.to_vec());
                0x10
            },
        );
        assert_eq!(got, None);
        assert_eq!(closed, Some(9));
        assert_eq!(state.handle, None);
        assert_eq!(next_calls, 2);
        assert_eq!(attrs_seen, vec![b"C:/data/file.bin".to_vec()]);

        let mut state = Sub54ab80State {
            handle: Some(7),
            buffer: Vec::new(),
        };
        let mut names = vec!["sub".to_string(), "good.txt".to_string()].into_iter();
        let mut attrs = vec![0x10u32, 0x20u32].into_iter();
        let got = sub_54ab80_upgrade(
            &mut state,
            b"C:/",
            |_| {
                Some(Sub54ab80FindData {
                    file_name: names.next().unwrap(),
                })
            },
            |_| panic!("must not close before finding a file"),
            |_| attrs.next().unwrap(),
        );
        assert_eq!(got, Some(b"C:/good.txt".to_vec()));
        assert_eq!(state.buffer, b"C:/good.txt");
        assert_eq!(state.handle, Some(7));
    }

    #[test]
    fn retail_align_upgrade33_sub_54e920_window_creation_branches() {
        let mut state = Sub54e920State {
            fullscreen: true,
            has_position: true,
            x: 10,
            y: 20,
            width: 500,
            height: 400,
        };
        let mut seen = None;
        let mut set_cursor = None;
        let mut show_cursor = None;
        let mut acc = 7u32;
        let hwnd = sub_54e920_upgrade(
            &mut state,
            0x100,
            0,
            |which| if which == 0 { 1920 } else { 1080 },
            |_, _| panic!("fullscreen does not adjust a rect"),
            |window| {
                seen = Some(*window);
                0x1234
            },
            |cursor| set_cursor = Some(cursor),
            |show| show_cursor = Some(show),
            &mut acc,
        );
        assert_eq!(hwnd, 0x1234);
        assert_eq!(set_cursor, Some(0));
        assert_eq!(show_cursor, Some(false));
        assert_eq!(acc, 0);
        assert_eq!(state.x, 0);
        assert_eq!(state.y, 0);
        assert_eq!(
            seen.unwrap(),
            Sub54e920Window {
                ex_style: 8,
                style: 0x100 | 0x8000_0000,
                x: 0,
                y: 0,
                width: 1920,
                height: 1080
            }
        );

        let mut state = Sub54e920State {
            fullscreen: false,
            has_position: true,
            x: 10,
            y: 20,
            width: 800,
            height: 600,
        };
        let mut adjust_args = None;
        let mut seen = None;
        let mut acc = 9u32;
        let hwnd = sub_54e920_upgrade(
            &mut state,
            0x200,
            0x20,
            |_| panic!("no metrics in windowed"),
            |rect, style| {
                adjust_args = Some((rect, style));
                [0, 0, 900, 700]
            },
            |window| {
                seen = Some(*window);
                0x55
            },
            |_| {},
            |_| panic!("windowed must not hide the cursor"),
            &mut acc,
        );
        assert_eq!(hwnd, 0x55);
        assert_eq!(acc, 0);
        assert_eq!(adjust_args, Some(([10, 20, 810, 620], 0x200 | 0x00cf_0000)));
        assert_eq!(state.x, 0);
        assert_eq!(state.y, 0);
        let window = seen.unwrap();
        assert_eq!(window.ex_style, 0x40000);
        assert_eq!(window.style, 0x200 | 0x00cf_0000);
        assert_eq!((window.width, window.height), (900, 700));

        let mut state = Sub54e920State {
            fullscreen: false,
            has_position: false,
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        };
        let mut rect_seen = None;
        let hwnd = sub_54e920_upgrade(
            &mut state,
            0x300,
            0,
            |_| panic!("no metrics"),
            |rect, _| {
                rect_seen = Some(rect);
                rect
            },
            |_| 0,
            |_| panic!("failed window must not set cursor"),
            |_| panic!("failed window must not hide cursor"),
            &mut 5,
        );
        assert_eq!(hwnd, 0);
        assert_eq!(rect_seen, Some([-8192, -8192, -7392, -7592]));
        assert_eq!(state.x, -8192);
        assert_eq!(state.y, -8192);
    }

    #[test]
    fn retail_align_upgrade33_sub_553b30_load_sequence() {
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_553b30_upgrade(
            0x10,
            0x20,
            |a1, a2| {
                log.borrow_mut().push(format!("acquire {a1} {a2}"));
                Some(0x100)
            },
            |env| {
                log.borrow_mut().push(format!("validate {env}"));
                true
            },
            |_| 64,
            |a1, size, flags| {
                log.borrow_mut().push(format!("alloc {a1} {size} {flags}"));
                Some(if flags == 0x30 { 0x200 } else { 0x300 })
            },
            |src, dst, size| log.borrow_mut().push(format!("copy {src} {dst} {size}")),
            |ptr| log.borrow_mut().push(format!("release {ptr}")),
            |a, b| log.borrow_mut().push(format!("attach {a} {b}")),
        );
        let log = log.into_inner();
        assert_eq!(result, Some(0x300));
        assert_eq!(
            log,
            [
                "acquire 16 32",
                "validate 256",
                "alloc 16 64 48",
                "copy 256 512 64",
                "release 256",
                "alloc 16 64 32",
                "attach 512 768",
                "release 512"
            ]
        );

        let log: Vec<String> = Vec::new();
        let result = sub_553b30_upgrade(
            1,
            2,
            |_, _| Some(5),
            |_| false,
            |_| panic!("must not size"),
            |_, _, _| panic!("must not allocate"),
            |_, _, _| panic!("must not copy"),
            |_| panic!("must not release"),
            |_, _| panic!("must not attach"),
        );
        assert_eq!(result, Some(5));
        assert!(log.is_empty());

        let mut log = Vec::new();
        let result = sub_553b30_upgrade(
            1,
            2,
            |_, _| Some(5),
            |_| true,
            |_| 16,
            |_, _, _| None,
            |_, _, _| panic!("no copy without first block"),
            |ptr| log.push(ptr),
            |_, _| panic!("no attach"),
        );
        assert_eq!(result, None);
        assert_eq!(log, [5]);

        let mut log = Vec::new();
        let result = sub_553b30_upgrade(
            1,
            2,
            |_, _| Some(5),
            |_| true,
            |_| 16,
            |_, _, flags| {
                if flags == 2 {
                    None
                } else {
                    Some(6)
                }
            },
            |_, _, _| {},
            |ptr| log.push(ptr),
            |_, _| panic!("no attach when second allocation fails"),
        );
        assert_eq!(result, None);
        assert_eq!(log, [5, 6]);

        assert_eq!(
            sub_553b30_upgrade(
                1,
                2,
                |_, _| None,
                |_| panic!(),
                |_| panic!(),
                |_, _, _| panic!(),
                |_, _, _| panic!(),
                |_| panic!(),
                |_, _| panic!()
            ),
            None
        );
    }

    #[test]
    fn retail_align_upgrade33_sub_553d10_async_reader_initialization() {
        let mut global = 0x1111u32;
        let log = RefCell::new(Vec::<String>::new());
        let mut head_writes = 0;
        let result = sub_553d10_upgrade(
            3,
            0x20,
            &mut global,
            |old| log.borrow_mut().push(format!("teardown {old}")),
            |name, size, flags| {
                log.borrow_mut()
                    .push(format!("alloc {name:x} {size} {flags}"));
                0x10000
            },
            |base, size| log.borrow_mut().push(format!("after {base:x} {size}")),
            |addr| log.borrow_mut().push(format!("list {addr:x}")),
            |head, entry| log.borrow_mut().push(format!("entry {head:x} {entry:x}")),
            |proc, a, b, c| log.borrow_mut().push(format!("reg1 {proc:x} {a} {b} {c}")),
            |proc, a, b| log.borrow_mut().push(format!("reg2 {proc:x} {a} {b}")),
            |base, head| {
                log.borrow_mut().push(format!("spin {base:x} {head}"));
                head_writes += 1;
                if head_writes == 2 {
                    *head = 1;
                }
            },
        );
        let log = log.into_inner();
        assert_eq!(result.base, 0x10000);
        assert_eq!(result.head, 1);
        assert_eq!(result.spins, 2);
        assert_eq!(
            log[..7],
            [
                "teardown 4369",
                "alloc 5aa250 380 32",
                "after 10000 380",
                "list 1001c",
                "list 10038",
                "list 10054",
                "list 10070"
            ]
        );
        assert_eq!(log[7], "entry 1001c 1008c");
        assert_eq!(log[12], "entry 1001c 10154");
        assert_eq!(log[13], "reg1 553c90 4 3 -1");
        assert_eq!(log[14], "reg2 5544a0 0 1");
        assert_eq!(log[15], "spin 10000 0");
        assert_eq!(log[16], "spin 10000 0");

        let mut global = 0u32;
        let result = sub_553d10_upgrade(
            0,
            0,
            &mut global,
            |_| panic!("no old reader"),
            |_, size, _| {
                assert_eq!(size, 140);
                0x2000
            },
            |_, _| {},
            |_| {},
            |_, _| {},
            |_, _, _, _| {},
            |_, _, _| {},
            |_, head| *head = 1,
        );
        assert_eq!(result.spins, 1);
        assert_eq!(global, 0x2000);
    }

    #[test]
    fn retail_align_upgrade33_sub_555300_timed_wrapper() {
        let log = RefCell::new(Vec::<&'static str>::new());
        let mut global = 5u32;
        let ret = sub_555300_upgrade(
            0x10,
            0x200,
            || {
                log.borrow_mut().push("measure");
                901
            },
            |a, b| {
                log.borrow_mut().push(if (a, b) == (0x10, 0x200) {
                    "probe"
                } else {
                    "bad"
                })
            },
            |q, r| {
                log.borrow_mut()
                    .push(if (q, r) == (402, 1) { "notify" } else { "bad" })
            },
            |a2| {
                log.borrow_mut()
                    .push(if a2 == 0x200 { "release" } else { "bad" })
            },
            |len| {
                log.borrow_mut()
                    .push(if len == 901 { "reserve" } else { "bad" })
            },
            &mut global,
        );
        assert_eq!(ret, 0x200);
        assert_eq!(global, 901);
        assert_eq!(
            *log.borrow(),
            ["measure", "probe", "notify", "release", "reserve"]
        );

        let log = RefCell::new(Vec::<&'static str>::new());
        let mut global = 5u32;
        let ret = sub_555300_upgrade(
            1,
            2,
            || {
                log.borrow_mut().push("measure");
                0
            },
            |_, _| log.borrow_mut().push("probe"),
            |_, _| panic!("must not notify when zero"),
            |_| panic!("must not release when zero"),
            |_| panic!("must not reserve when zero"),
            &mut global,
        );
        assert_eq!(ret, 0);
        assert_eq!(global, 5);
        assert_eq!(*log.borrow(), ["measure", "probe"]);

        let mut global = 0;
        let ret = sub_555300_upgrade(
            1,
            2,
            || 450,
            |_, _| {},
            |_, _| {},
            |_| {},
            |_| {},
            &mut global,
        );
        assert_eq!(ret, 2);
        assert_eq!(global, 450);
    }

    #[test]
    fn retail_align_upgrade33_sub_5569c0_volume_table() {
        let tab1 = [1u32; 64];
        let tab2 = [1u32; 64];
        let mut state = Sub5569c0State::default();
        let mut init_calls = 0;
        let last = sub_5569c0_upgrade(
            &mut state,
            [0x1234, 0x5678],
            0x4000,
            0x77,
            24,
            &tab1,
            &tab2,
            || init_calls += 1,
        );
        assert_eq!(init_calls, 1);
        assert_eq!(state.mode_arg, 0x77);
        assert_eq!(state.precision, 32);
        assert_eq!(state.header_word, 0x1234_5678);
        assert_eq!(state.data_ptr, 0x4004);
        assert_eq!(state.slots[1], 1);
        assert_eq!(state.slots[2], 2);
        assert_eq!(state.slots[64], 2);
        assert_eq!(last, 2);

        let mut state = Sub5569c0State::default();
        state.initialized = 1;
        let last = sub_5569c0_upgrade(&mut state, [0, 0], 0, 0, 7, &tab1, &tab2, || {
            panic!("already initialized")
        });
        assert_eq!(last, 0);
        assert_eq!(state.slots[64], 0);

        let last = sub_5569c0_upgrade(&mut state, [0, 0], 0, 0, 8, &tab1, &tab2, || {
            panic!("already initialized")
        });
        assert_eq!(last, 1);
        assert_eq!(state.slots[2], 1);
        assert_eq!(state.slots[1], 1);
    }

    #[test]
    fn retail_align_upgrade33_sub_557d80_wsa_registration() {
        let mut state = Sub557d80State::default();
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_557d80_upgrade(
            &mut state,
            0x1234,
            0x22,
            |a2| {
                log.borrow_mut().push(format!("alloc {a2}"));
                0x100
            },
            |version| {
                log.borrow_mut().push(format!("wsa {version:x}"));
                true
            },
            |zero| {
                log.borrow_mut().push(format!("probe {zero}"));
                true
            },
            || log.borrow_mut().push("after".to_string()),
            || log.borrow_mut().push("cleanup".to_string()),
        );
        let log = log.into_inner();
        assert_eq!(ret, SUB_557D80_RESULT);
        assert_eq!(state.alloc_handle_field, 0x100);
        assert_eq!(state.initialized, 1);
        assert_eq!(state.count, 1);
        assert_eq!(state.slots_a, [SUB_557D80_HANDLE_FIELD]);
        assert_eq!(state.slots_b, [SUB_557D80_TABLE_FIELD]);
        assert_eq!(state.c4_value, 0x1234);
        assert_eq!(
            log.iter().map(String::as_str).collect::<Vec<_>>(),
            ["alloc 34", "wsa 101", "probe 0", "after", "cleanup"]
        );

        let mut state = Sub557d80State::default();
        let mut log = Vec::new();
        let ret = sub_557d80_upgrade(
            &mut state,
            0,
            0x22,
            |_| 0x100,
            |_| true,
            |_| false,
            || panic!("probe failed"),
            || log.push("cleanup"),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.initialized, 0);
        assert_eq!(log, ["cleanup"]);

        let mut state = Sub557d80State::default();
        let ret = sub_557d80_upgrade(
            &mut state,
            0,
            0x22,
            |_| 0x100,
            |_| false,
            |_| panic!("startup failed"),
            || panic!("startup failed"),
            || panic!("no cleanup after failed startup"),
        );
        assert_eq!(ret, 0);

        let mut state = Sub557d80State::default();
        state.initialized = 1;
        state.alloc_handle_field = 5;
        let ret = sub_557d80_upgrade(
            &mut state,
            0,
            0,
            |_| panic!("already allocated"),
            |_| panic!("already initialized"),
            |_| panic!("already initialized"),
            || panic!("already initialized"),
            || panic!("already initialized"),
        );
        assert_eq!(ret, SUB_557D80_RESULT);
    }

    #[test]
    fn retail_align_upgrade33_sub_5580a0_socket_setup() {
        let mut addr = [0u8; 16];
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_5580a0_upgrade(
            &mut addr,
            |family, kind, protocol| {
                log.borrow_mut()
                    .push(format!("socket {family} {kind} {protocol}"));
                0x1000
            },
            |handle, level, option, value, length| {
                log.borrow_mut()
                    .push(format!("opt {handle} {level} {option} {value} {length}"));
                0
            },
            || log.borrow_mut().push("after".to_string()),
            |handle, _, length| {
                log.borrow_mut().push(format!("bind {handle} {length}"));
                true
            },
            |handle, out, length| {
                log.borrow_mut().push(format!("name {handle} {length}"));
                out[14] = 0xcc;
                true
            },
            |_| panic!("success must not close"),
        );
        let log = log.into_inner();
        assert_eq!(ret, 0x1000);
        assert_eq!(addr[0..2], [6, 0]);
        assert_eq!(addr[12..14], [0x04, 0x52]);
        assert_eq!(addr[14], 0xcc);
        assert_eq!(log.len(), 7);
        assert_eq!(log[0], "socket 6 2 1000");
        assert_eq!(log[1], "opt 4096 65535 32 1 4");
        assert_eq!(log[2], "opt 4096 65535 16399 1 4");
        assert_eq!(log[3], "opt 4096 1000 16399 1 4");
        assert_eq!(log[4], "after");
        assert_eq!(log[5], "bind 4096 14");
        assert_eq!(log[6], "name 4096 14");

        let mut addr = [0u8; 16];
        let ret = sub_5580a0_upgrade(
            &mut addr,
            |_, _, _| -1,
            |_, _, _, _, _| panic!("no options when socket fails"),
            || panic!("no hook when socket fails"),
            |_, _, _| panic!("no bind when socket fails"),
            |_, _, _| panic!("no namelen when socket fails"),
            |_| panic!("no close when socket fails"),
        );
        assert_eq!(ret, -1);

        let mut addr = [0u8; 16];
        let mut closed = None;
        let ret = sub_5580a0_upgrade(
            &mut addr,
            |_, _, _| 7,
            |_, _, _, _, _| 0,
            || {},
            |_, _, _| false,
            |_, _, _| panic!("bind failed"),
            |handle| closed = Some(handle),
        );
        assert_eq!(ret, -1);
        assert_eq!(closed, Some(7));

        let mut addr = [0u8; 16];
        let mut closed = None;
        let ret = sub_5580a0_upgrade(
            &mut addr,
            |_, _, _| 8,
            |_, _, _, _, _| 0,
            || {},
            |_, _, _| true,
            |_, out, length| {
                *length = 15;
                out[14] = 0;
                true
            },
            |handle| closed = Some(handle),
        );
        assert_eq!(ret, -1);
        assert_eq!(closed, Some(8));
    }

    #[test]
    fn retail_align_upgrade33_sub_55ebe0_modem_probe() {
        let mut dword = 0u32;
        let mut prop_seen = None;
        let mut closed = None;
        let ret = sub_55ebe0_upgrade(
            0x2222,
            0x9edb40,
            &mut dword,
            |device, size, buffer| {
                assert_eq!(device, 0x2222);
                assert_eq!(size, 8000);
                assert_eq!(read_u32(buffer, 0), 8000);
                buffer[0x14..0x18].copy_from_slice(&100u32.to_le_bytes());
                buffer[100..104].copy_from_slice(&0x777u32.to_le_bytes());
                true
            },
            |handle, prop| {
                assert_eq!(handle, 0x777);
                prop_seen = Some(*prop);
                true
            },
            |handle| closed = Some(handle),
        );
        assert_eq!(ret, 1);
        assert_eq!(closed, Some(0x777));
        assert_eq!(dword, 0x9edb40 + 0x3c);
        assert_eq!(
            prop_seen,
            Some(Sub55ebe0CommProp {
                w_packet_length: 0x1000,
                dw_prov_spec1: 0xe73c_f52e
            })
        );

        let mut dword = 0u32;
        let mut closed = None;
        let ret = sub_55ebe0_upgrade(
            1,
            0x9edb40,
            &mut dword,
            |_, _, _| true,
            |_, _| false,
            |handle| closed = Some(handle),
        );
        assert_eq!(ret, 0);
        assert_eq!(closed, Some(8000));
        assert_eq!(dword, 0);

        let mut dword = 9u32;
        let ret = sub_55ebe0_upgrade(
            1,
            0,
            &mut dword,
            |_, _, buffer| {
                assert_eq!(read_u32(buffer, 0), 8000);
                assert!(buffer[4..].iter().all(|&b| b == 0));
                false
            },
            |_, _| panic!("no properties after open failure"),
            |_| panic!("no close after open failure"),
        );
        assert_eq!(ret, 0);
        assert_eq!(dword, 9);
    }

    #[test]
    fn retail_align_upgrade33_sub_55efe0_attach_wait_shutdown() {
        let mut state = Sub55efe0State {
            object: 0x100,
            ..Default::default()
        };
        let ret = sub_55efe0_upgrade(
            &mut state,
            0x200,
            |_, _| false,
            |_| panic!("status not fetched"),
            |_| panic!("aux not called"),
            || panic!("no delay"),
            |_| panic!("no pump"),
            |_| panic!("no dispatch"),
            |_, _| panic!("no sleep"),
            || panic!("no cleanup"),
            || panic!("no shutdown"),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.status, (-2_147_483_646i32) as u32);
        assert_eq!(state.object, 0);

        let mut state = Sub55efe0State {
            object: 0x100,
            ..Default::default()
        };
        let ret = sub_55efe0_upgrade(
            &mut state,
            0x200,
            |obj, this_val| {
                assert_eq!((obj, this_val), (0x100, 0x200));
                true
            },
            |missing| {
                assert!(missing);
                9
            },
            |_| panic!("not reached"),
            || panic!("not reached"),
            |_| panic!("not reached"),
            |_| panic!("not reached"),
            |_, _| panic!("not reached"),
            || panic!("not reached"),
            || 42,
        );
        assert_eq!(ret, 42);
        assert_eq!(state.status, 9);

        let mut state = Sub55efe0State {
            object: 0x100,
            ctx_handle: 0,
            ..Default::default()
        };
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_55efe0_upgrade(
            &mut state,
            0,
            |_, _| true,
            |_| 0,
            |_| panic!("ctx absent"),
            || log.borrow_mut().push("delay"),
            |state| {
                log.borrow_mut().push("pump");
                state.exit_flag -= 1;
                true
            },
            |_| log.borrow_mut().push("translate"),
            |_, _| panic!("messages succeed here"),
            || log.borrow_mut().push("cleanup"),
            || 7,
        );
        assert_eq!(ret, 7);
        assert_eq!(state.status, 2);
        assert_eq!(state.primary_status, 0);
        assert_eq!(*log.borrow(), ["delay", "pump", "translate", "cleanup"]);

        let mut state = Sub55efe0State {
            object: 0x100,
            ctx_handle: 7,
            ..Default::default()
        };
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_55efe0_upgrade(
            &mut state,
            0,
            |_, _| true,
            |_| 0,
            |ctx| {
                assert_eq!(ctx, 7);
                false
            },
            || log.borrow_mut().push("delay"),
            |_| panic!("no pump when exit flag is zero"),
            |_| panic!("no dispatch"),
            |_, _| panic!("no sleep"),
            || log.borrow_mut().push("cleanup"),
            || 8,
        );
        assert_eq!(ret, 8);
        assert_eq!(state.exit_flag, 0);
        assert_eq!(*log.borrow(), ["delay", "cleanup"]);

        let mut state = Sub55efe0State {
            object: 0x100,
            ctx_handle: 7,
            ..Default::default()
        };
        let mut waits = 0;
        let ret = sub_55efe0_upgrade(
            &mut state,
            0,
            |_, _| true,
            |_| 0,
            |_| true,
            || {},
            |_| false,
            |_| panic!("GetMessage false"),
            |state, arg| {
                assert_eq!(arg, 1);
                waits += 1;
                state.exit_flag = 0;
            },
            || {},
            || 9,
        );
        assert_eq!(ret, 9);
        assert_eq!(waits, 1);
    }

    #[test]
    fn retail_align_upgrade33_sub_56f830_stack_encode() {
        let mut seen = None;
        let mut alloc_calls = Vec::new();
        let ret = sub_56f830_upgrade(
            0x10,
            5,
            3,
            0xaa,
            |a3| {
                assert_eq!(a3, 3);
                2
            },
            || 1000,
            |size| {
                alloc_calls.push(size);
                0x500
            },
            |buffer, value, bytes| {
                seen = Some((buffer, value, bytes));
            },
            |a1, count, buffer, a2, a3| {
                assert_eq!((a1, count, buffer, a2, a3), (0x10, 1, 0x500, 5, 3));
                99
            },
        );
        assert_eq!(ret, 99);
        assert_eq!(alloc_calls, [84]);
        assert_eq!(seen, Some((0x500, 0xaa, 60)));

        let mut seen = None;
        let ret = sub_56f830_upgrade(
            1,
            5,
            3,
            0xbb,
            |_| 2,
            || 84,
            |_| panic!("size equal to available must not alloca"),
            |buffer, value, bytes| seen = Some((buffer, value, bytes)),
            |_, count, buffer, _, _| {
                assert_eq!(count, 1);
                assert_eq!((buffer, count), (0, 1));
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(seen, Some((0, 0xbb, 60)));
    }

    #[test]
    fn retail_align_upgrade33_sub_56fcd0_drain_queues() {
        let mut state = Sub56fcd0State {
            primary: VecDeque::from([1, 2]),
            secondary: VecDeque::from([9]),
            flag28: false,
            busy29: false,
            callback_present: true,
            callback_ctx: 0x55,
        };
        sub_56fcd0_upgrade(
            &mut state,
            |_, _| panic!("flag false"),
            |_, _, _| panic!("flag false"),
        );
        assert!(!state.busy29);
        assert_eq!(state.primary, [1, 2]);
        assert_eq!(state.secondary, [9]);

        let mut state = Sub56fcd0State {
            primary: VecDeque::from([1, 2]),
            secondary: VecDeque::from([9]),
            flag28: true,
            busy29: false,
            callback_present: true,
            callback_ctx: 0x55,
        };
        let log = RefCell::new(Vec::<String>::new());
        sub_56fcd0_upgrade(
            &mut state,
            |state, item| {
                log.borrow_mut().push(format!("accept {item}"));
                if item == 1 {
                    true
                } else {
                    state.flag28 = false;
                    false
                }
            },
            |_, ctx, item| log.borrow_mut().push(format!("cb {ctx} {item}")),
        );
        assert!(!state.busy29);
        assert_eq!(state.primary, [2]);
        assert_eq!(state.secondary, [9, 1]);
        assert_eq!(
            log.borrow().iter().map(String::as_str).collect::<Vec<_>>(),
            ["accept 1", "cb 85 1", "accept 2"]
        );

        let mut state = Sub56fcd0State {
            primary: VecDeque::new(),
            secondary: VecDeque::from([5]),
            flag28: true,
            busy29: false,
            callback_present: false,
            callback_ctx: 1,
        };
        let mut calls = 0;
        sub_56fcd0_upgrade(
            &mut state,
            |state, item| {
                assert_eq!(item, 5);
                calls += 1;
                state.flag28 = false;
                true
            },
            |_, _, _| panic!("callback absent"),
        );
        assert_eq!(calls, 1);
        assert_eq!(state.secondary, [5]);
        assert!(!state.busy29);
    }

    #[test]
    fn retail_align_upgrade33_sub_57e8b0_block_traversal() {
        let mut header = [0u8; 16];
        header[2..6].copy_from_slice(&(100u32 << 8).to_be_bytes());
        header[6..10].copy_from_slice(&(1u32 << 16).to_be_bytes());
        let mut calls = Vec::new();
        let rows = sub_57e8b0_upgrade(&header, 0x1000, 0x2000, true, |out, stride, input| {
            calls.push((out, stride, input))
        });
        assert_eq!(rows, 100);
        assert_eq!(calls.len(), 13);
        assert_eq!(calls[0], (0x1000, 2, 0x2008));
        assert_eq!(calls[1], (0x100e, 2, 0x2010));
        assert_eq!(calls[12], (0x1000 + 14 * 12, 2, 0x2008 + 8 * 12));

        let mut calls = 0;
        let rows = sub_57e8b0_upgrade(&header, 0, 0, false, |_, _, _| calls += 1);
        assert_eq!(rows, 100);
        assert_eq!(calls, 0);

        header[6..10].copy_from_slice(&(5u32 << 16).to_be_bytes());
        header[2..6].copy_from_slice(&(16u32 << 8).to_be_bytes());
        let mut calls = Vec::new();
        let rows = sub_57e8b0_upgrade(&header, 100, 200, true, |out, stride, input| {
            calls.push((out, stride, input))
        });
        assert_eq!(rows, 16);
        assert_eq!(calls, vec![(100, 10, 208), (108, 10, 216)]);
    }

    #[test]
    fn retail_align_upgrade33_sub_5808f0_three_key_lookup() {
        let records = vec![
            Sub5808f0Record {
                key0: 1,
                key1: 2,
                raw2: 6,
                field4: 1,
                limit_zero: 10,
                limit_nonzero: 20,
            },
            Sub5808f0Record {
                key0: 1,
                key1: 2,
                raw2: 5,
                field4: 1,
                limit_zero: 100,
                limit_nonzero: 200,
            },
        ];
        let mut acquire_seen = None;
        let ret = sub_5808f0_upgrade(
            |arg| {
                acquire_seen = Some(arg);
                Sub5808f0Table {
                    count: 2,
                    records: records.clone(),
                }
            },
            1,
            2,
            99,
            6,
            false,
        );
        assert_eq!(acquire_seen, Some(0));
        assert_eq!(ret, 2);
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 2,
                    records: records.clone()
                },
                1,
                2,
                99,
                7,
                false
            ),
            0
        );
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 2,
                    records: records.clone()
                },
                1,
                2,
                100,
                6,
                false
            ),
            0
        );
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 2,
                    records: records.clone()
                },
                1,
                2,
                150,
                6,
                true
            ),
            2
        );
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 2,
                    records: records.clone()
                },
                1,
                2,
                150,
                6,
                false
            ),
            0
        );
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 0,
                    records: records.clone()
                },
                1,
                2,
                0,
                6,
                false
            ),
            0
        );
        let zero_field = Sub5808f0Record {
            key0: 1,
            key1: 2,
            raw2: 5,
            field4: 0,
            limit_zero: 100,
            limit_nonzero: 200,
        };
        assert_eq!(
            sub_5808f0_upgrade(
                |_| Sub5808f0Table {
                    count: 1,
                    records: vec![zero_field]
                },
                1,
                2,
                0,
                6,
                false
            ),
            0
        );
    }

    #[test]
    fn retail_align_upgrade33_sub_582970_eight_bit_mmx_lanes() {
        let src: Vec<u8> = (1..=20).collect();
        let mut dst = [0u8; 4];
        let mut high = 0u32;
        let mut low = 0u32;
        let iterations = sub_582970_upgrade(0, 0, &src, 0, &mut dst, &mut high, &mut low, 0, 1);
        assert_eq!(iterations, 1, "do-while executes once for count zero");
        assert_eq!(low, 1);
        assert_eq!(high, 0);

        let mut high = 0u32;
        let mut low = 0xffff_ffffu32;
        let mut dst = [0u8; 4];
        let iterations =
            sub_582970_upgrade(0x1234, 2, &src, 0, &mut dst, &mut high, &mut low, 0, 1);
        assert_eq!(iterations, 2);
        assert_eq!(high, 1);
        assert_eq!(low, 1);

        let mut high = 0u32;
        let mut low = 0u32;
        let mut dst = [0u8; 4];
        let iterations = sub_582970_upgrade(0, 3, &src, 0, &mut dst, &mut high, &mut low, 0, 0);
        assert_eq!(iterations, 3);
        assert_eq!(high, 0);
        assert_eq!(low, 0);
    }

    #[test]
    fn retail_align_upgrade33_sub_582a90_sixteen_bit_mmx_lanes() {
        let src = [2u8, 0, 3, 0, 0xfe, 0xff, 4, 0];
        let mut dst = [0u16; 4];
        let mut high = 0u32;
        let mut low = 0x8000_0000u32;
        let iterations = sub_582a90_upgrade(2, &src, &mut dst, &mut high, &mut low, 0, 0);
        assert_eq!(iterations, 2);
        assert_eq!(dst[0], 2);
        assert_eq!(dst[1], 2);
        assert_eq!(low, 0x8000_0000);
        assert_eq!(high, 0);

        let mut high = 0u32;
        let mut low = 0u32;
        let mut dst = [0u16; 3];
        let iterations = sub_582a90_upgrade(3, &src, &mut dst, &mut high, &mut low, 0, 1);
        assert_eq!(iterations, 3);
        assert_eq!(dst[0], 1);
        assert_eq!(dst[1], 1);
        assert_eq!(dst[2], 1);
        assert_eq!(low, 3);
        assert_eq!(high, 0);

        let mut high = 0u32;
        let mut low = 0xffff_fffeu32;
        let mut dst = [0u16; 1];
        let iterations = sub_582a90_upgrade(0, &src, &mut dst, &mut high, &mut low, 0, 4);
        assert_eq!(iterations, 1);
        assert_eq!(low, 2);
        assert_eq!(high, 1);
    }
}
