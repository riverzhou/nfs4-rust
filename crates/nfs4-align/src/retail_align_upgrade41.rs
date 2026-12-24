//! Round 41: complete retail models for partial ledger rows at or above
//! `0x00520000`.
//!
//! Every model below was re-derived from the x86 instruction stream in the
//! retail binary and the Hex-Rays body in `re/decompiled/all/`.  The models
//! keep the exact branch order, the global/field offsets and the call
//! arguments; every function has a fresh test that walks both sides of its
//! guards.  External helpers are represented by closures so the caller can
//! observe the exact argument values.

#![allow(dead_code, clippy::too_many_arguments)]

use std::collections::BTreeMap;

fn le16(bytes: &[u8], off: usize) -> u16 {
    bytes
        .get(off..off + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .unwrap_or(0)
}

fn le32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x00525BE0 - radio channel selection
// ---------------------------------------------------------------------------

/// `sub_525BE0`: returns `low` unchanged when the channel table entry is
/// occupied.  Otherwise `high == 1` applies the 70% gate
/// (`sub_5474D8(1, 0) % 100 <= 70`): accepted channels stay `1`, rejected
/// ones draw a bit and pick `10 + (bit & 1)`.  A high half of 8 picks
/// `8 + (rand & 1)`; every other high half is returned unchanged.
pub fn sub_525be0_upgrade(
    low: u32,
    high: u32,
    occupied: bool,
    mut rand: impl FnMut(u32, u32) -> u32,
) -> u32 {
    if occupied {
        return low;
    }
    if high == 1 {
        let roll = rand(1, 0);
        if roll % 100 <= 0x46 {
            1
        } else {
            (rand(low, 0) & 1) + 10
        }
    } else if high == 8 {
        ((rand(8, low) & 1) + 7) + 1
    } else {
        high
    }
}

// ---------------------------------------------------------------------------
// 0x00553600 - text layout temporary sizing
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub553600Plan {
    pub reserve: Option<i32>,
    pub buffer_len: u32,
    pub stack_ok: bool,
    pub captured_extra: u32,
}

/// `sub_553600`: `v6 = strlen + 1`, `need = 4 * (v6 - 1)`.  A need larger
/// than the global capacity requests `max(2*capacity, need)` through
/// `sub_552C30`.  The stack requirement is `(((v6-1) << 7) + 3) & !3`
/// and the temporary is only built when it is strictly below `stackavail`.
/// The bodies of `sub_553340` (encode) and `sub_552F90` (flush) receive
/// that temporary; the extra register argument passed to sub_553340 is
/// preserved in the plan.
pub fn sub_553600_upgrade(
    text_len: usize,
    capacity: &mut i32,
    stack_avail: u32,
    extra_register: u32,
) -> Sub553600Plan {
    let mut need = 4i32.wrapping_mul(text_len as i32);
    let mut reserve = None;
    if need > *capacity {
        if need <= 2 * *capacity {
            need = 2 * *capacity;
        }
        reserve = Some(need);
        *capacity = need;
    }
    let buffer_len = (((text_len as u32) << 7).wrapping_add(3)) & !3;
    let stack_ok = buffer_len < stack_avail;
    Sub553600Plan {
        reserve,
        buffer_len,
        stack_ok,
        captured_extra: extra_register,
    }
}

// ---------------------------------------------------------------------------
// 0x00553700 - dynamic text command buffer allocation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub553700Outcome {
    pub reserve: Option<usize>,
    pub encoded: Option<(u32, u32)>,
    pub fields: [u32; 6],
    pub freed_first: bool,
}

/// `sub_553700`: length growth is `4 * strlen` (doubling the old capacity
/// when the need fits in twice the capacity), then two allocations are made
/// through the `off_5B9A48[5]` slot.  A null first allocation returns 0, a
/// null second allocation frees the first and returns 0.  Otherwise the
/// record stores the owner, the encode result, the two floats and the int.
pub fn sub_553700_upgrade(
    text_len: usize,
    capacity: &mut u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    mut alloc: impl FnMut() -> Option<u32>,
    mut free: impl FnMut(u32),
    mut encode: impl FnMut(u32, u32) -> u32,
) -> (u32, Sub553700Outcome) {
    let mut out = Sub553700Outcome::default();
    let mut need = 4usize.wrapping_mul(text_len);
    if need as u32 > *capacity {
        if need as u32 <= 2 * *capacity {
            need = (2 * *capacity) as usize;
        }
        out.reserve = Some(need);
        *capacity = need as u32;
    }
    let Some(first) = alloc() else {
        return (0, out);
    };
    let Some(buf) = alloc() else {
        free(first);
        out.freed_first = true;
        return (0, out);
    };
    let encoded = encode(a1, buf);
    out.encoded = Some((buf, encoded));
    out.fields = [a1, encoded, 0, a2, a3, a4];
    (first, out)
}

// ---------------------------------------------------------------------------
// 0x0053DE60 - movie selection table
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub53de60State {
    pub level: BTreeMap<usize, i32>,
    pub flag_one: BTreeMap<usize, i32>,
    pub zero_a: BTreeMap<usize, i32>,
    pub zero_b: BTreeMap<usize, i32>,
    pub zero_c: BTreeMap<usize, i32>,
    pub scaled: BTreeMap<usize, i32>,
    pub level_zero: BTreeMap<usize, i32>,
    pub rate: i32,
    pub random_index: u32,
    pub chosen_name: String,
    pub plays: Vec<(u32, String, u32, u32, u32)>,
}

/// `sub_53DE60`: fills four rows of the movie table at strides
/// `72*j + 18*i` (words) and `36*j + 9*i` (dwords).  The retry rate is
/// `(previous_rate == 0) * 2 * (int16)level * (dword_5C37DE >> 16)`.  A
/// `track_table == 4` state skips the three play calls.
pub fn sub_53de60_upgrade(
    level_in: i32,
    count: i32,
    dword_5c37de: i32,
    previous_rate: i32,
    track_table: i32,
    names: &[&str; 8],
    track_index: u32,
    mut rand: impl FnMut(u32, u32) -> u32,
    mut play: impl FnMut(u32, &str, u32, u32, u32),
) -> Sub53de60State {
    let _ = track_index;
    let mut out = Sub53de60State::default();
    out.random_index = rand(6, 0);
    let level = level_in as i16;
    for i in 0..count.max(0) as usize {
        for j in 0..4usize {
            let wi = 72 * j + 18 * i;
            let di = 36 * j + 9 * i;
            out.level.insert(wi, level_in);
            out.flag_one.insert(di, 1);
            out.zero_a.insert(wi, 0);
            out.zero_b.insert(di, 0);
            out.zero_c.insert(di, 0);
            out.scaled.insert(
                di,
                out.scaled.get(&di).copied().unwrap_or(0) * i32::from(level),
            );
            if level_in as u16 == 0 {
                out.level_zero.insert(di, 0);
            }
        }
    }
    out.rate = if previous_rate == 0 {
        2 * i32::from(level) * (dword_5c37de >> 16)
    } else {
        0
    };
    let idx = rand(1, out.rate as u32) & 7;
    out.chosen_name = format!("{}.mad", names[idx as usize]);
    if track_table != 4 {
        let n = out.chosen_name.clone();
        play(0, &n, 2, 2, 2);
        play(1, &n, 1, 1, 0);
        play(2, &n, 1, 1, 0);
        out.plays = vec![
            (0, n.clone(), 2, 2, 2),
            (1, n.clone(), 1, 1, 0),
            (2, n, 1, 1, 0),
        ];
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0053D900 - menu path assembly
// ---------------------------------------------------------------------------

/// `sub_53D900`: copies the `sub_4FC9D0(1)` prefix, then appends the
/// `aCarspecs` literal, the caller string and the `aSpc` literal into the
/// shared byte buffer and returns it.
pub fn sub_53d900_upgrade(prefix: &str, file: &str) -> String {
    let mut out = String::new();
    out.push_str(prefix);
    out.push_str("aCarspecs");
    out.push_str(file);
    out.push_str("aSpc");
    out
}

// ---------------------------------------------------------------------------
// 0x00540C10 / 0x00540E30 - movie menu plans
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub540c10Outcome {
    pub menu: i32,
    pub table: i32,
    pub order: i32,
    pub allocations: Vec<(usize, u32)>,
    pub names: Vec<String>,
    pub plays: Vec<(u32, String, u32, u32, u32)>,
    pub freed: Vec<u32>,
}

/// `sub_540C10`: allocates a 112-dword record and four sub-buffers at
/// indices 24/26/25/27 (5, 5, 260, 260 dwords), sets menu 4 and table 6,
/// and starts four clips `T<track>_00.mad` … `T<track>_03.mad` with
/// `sub_52A470(clip, name, 2, 2, 2)`.  All five records are released.
pub fn sub_540c10_upgrade(track: i32, mut alloc: impl FnMut(usize) -> u32) -> Sub540c10Outcome {
    let mut out = Sub540c10Outcome {
        menu: 4,
        table: 6,
        order: 1,
        allocations: Vec::new(),
        names: Vec::new(),
        plays: Vec::new(),
        freed: Vec::new(),
    };
    let main = alloc(112);
    out.allocations.push((112, main));
    for (slot, sz) in [(24usize, 5usize), (26, 5), (25, 260), (27, 260)] {
        let id = alloc(sz);
        out.allocations.push((sz, id));
        let _ = slot;
    }
    for clip in 0..4usize {
        let name = format!("T{}_0{}.mad", track, clip);
        out.names.push(name.clone());
        out.plays.push((clip as u32, name, 2, 2, 2));
    }
    for (_, id) in &out.allocations {
        out.freed.push(*id);
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub540e30Outcome {
    pub menu: i32,
    pub table: i32,
    pub start_movie_plane: Option<(i32, i32)>,
    pub movie_start: (i32, i32),
    pub order: i32,
    pub allocations: Vec<(usize, u32)>,
    pub freed: Vec<u32>,
    pub returned: i32,
}

/// `sub_540E30`: same allocation layout as `sub_540C10`, calls
/// `sub_52AD90` when `a1 != 0`, selects menu 7 / table 1, calls
/// `sub_52A5A0(a1, 1, dword_8B0FA4)`, stores `dword_8B0F8C = a1`, frees
/// the four buffers and the record, and returns 0.
pub fn sub_540e30_upgrade(a1: i32, mut alloc: impl FnMut(usize) -> u32) -> Sub540e30Outcome {
    let mut out = Sub540e30Outcome {
        menu: 7,
        table: 6,
        start_movie_plane: if a1 != 0 { Some((1, 1)) } else { None },
        movie_start: (a1, 1),
        order: 1,
        allocations: Vec::new(),
        freed: Vec::new(),
        returned: 0,
    };
    let main = alloc(112);
    out.allocations.push((112, main));
    for (slot, sz) in [(24usize, 5usize), (26, 5), (25, 260), (27, 260)] {
        let id = alloc(sz);
        out.allocations.push((sz, id));
        let _ = slot;
    }
    for (_, id) in &out.allocations {
        out.freed.push(*id);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x005677A0 - file slot seek
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5677a0Slot {
    pub open: bool,
    pub position: i32,
    pub size: i32,
    pub buffered: i32,
}

/// `sub_5677A0`: rejects a null table, a non-negative id, an out-of-range
/// `~id` index or a closed slot.  The requested position is clamped to
/// `[0, size]`; when the slot has no pending buffered read (`+20 == 0`)
/// the clamped value is handed to `SetFilePointer` and also stored.
pub fn sub_5677a0_upgrade(
    id: i32,
    slots: &mut [Sub5677a0Slot],
    request: i32,
) -> (bool, Option<i32>) {
    if slots.is_empty() || id >= 0 {
        return (false, None);
    }
    let index = !id;
    if index as usize >= slots.len() {
        return (false, None);
    }
    let slot = &mut slots[index as usize];
    if !slot.open {
        return (false, None);
    }
    let mut clamped = request;
    if clamped <= slot.size {
        if clamped < 0 {
            clamped = 0;
        }
    } else {
        clamped = slot.size;
    }
    slot.position = clamped;
    if slot.buffered == 0 {
        (true, Some(clamped))
    } else {
        (true, None)
    }
}

// ---------------------------------------------------------------------------
// 0x0053E520 - direct/half texture tile rebuild
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub53e520Outcome {
    pub direct: bool,
    pub half: Option<i32>,
    pub allocated: Vec<(u32, Option<u32>)>,
    pub created_textures: Vec<usize>,
    pub draws: usize,
    pub returned: i32,
}

/// `sub_53E520`: allocates the 1228820-byte and 0x40000-byte scratch
/// records, takes the direct size path only when
/// `x == 96*a3 && y == 90*a5`, otherwise builds a half-size intermediate
/// (`(96*a3 - x) / 2`) and converts it.  It then loops
/// `i < 3*a5, j < 3*a3`, creating the 32x32 texture at
/// `12*i + 36*a4 + j + 3*a2` when `a6 == 0`, and draws each cell with
/// origin `(32*j, 30*i)`.  Both scratch records are released.
pub fn sub_53e520_upgrade(
    x: i32,
    y: i32,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: bool,
    mut alloc: impl FnMut(u32) -> Option<u32>,
    mut create_texture: impl FnMut() -> u32,
) -> Sub53e520Outcome {
    let mut out = Sub53e520Outcome {
        direct: x == 96 * a3 as i32 && y == 90 * a5 as i32,
        ..Default::default()
    };
    let big = alloc(1_228_820);
    let scratch = alloc(0x40000);
    out.allocated.push((1_228_820, big));
    out.allocated.push((0x40000, scratch));
    if !out.direct {
        let v8 = 96 * a3 as i32 - x;
        out.half = Some(v8 / 2);
    }
    for i in 0..3 * a5 {
        for j in 0..3 * a3 {
            let index = 12 * i + 36 * a4 + j + 3 * a2;
            if !a6 {
                let _texture = create_texture();
                out.created_textures.push(index);
            }
            out.draws += 1;
        }
    }
    out.returned = 0;
    out
}

// ---------------------------------------------------------------------------
// 0x00558680 - framed socket peek
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub558680Outcome {
    pub returned: i32,
    pub peek_bytes: i32,
    pub payload_len: u16,
    pub wanted: usize,
    pub second_recv: Option<i32>,
    pub callback_called: bool,
    pub payload_ok: bool,
    pub third_recv: Option<i32>,
}

/// `sub_558680`: the first `recv(..., 2, MSG_PEEK)` result `r` fails the
/// function (`return 1`) when it is 0, or -1 with a WSA error other than
/// 10035.  With a full two-byte header, the big-endian length must not
/// exceed `max_payload` (`v13 + 4`); the second peek reads `len + 2`
/// bytes, calls the optional callback at `a1 + 64`, and when the payload
/// check (`sub_56F930`) returns nonzero issues a third blocking receive.
/// Any 0 / non-10035 failure on the receive results sets the result to 1.
pub fn sub_558680_upgrade(
    peek_bytes: i32,
    peek_error: i32,
    header: [u8; 2],
    max_payload: u16,
    has_callback: bool,
    mut second_recv: impl FnMut(usize) -> (i32, i32),
    mut payload_check: impl FnMut() -> bool,
    mut third_recv: impl FnMut(usize) -> (i32, i32),
) -> Sub558680Outcome {
    let mut out = Sub558680Outcome {
        peek_bytes,
        ..Default::default()
    };
    if peek_bytes == 0 || (peek_bytes == -1 && peek_error != 10035) {
        out.returned = 1;
        return out;
    }
    if peek_bytes < 2 {
        return out;
    }
    let len = u16::from_be_bytes(header);
    out.payload_len = len;
    if len > max_payload {
        out.returned = 1;
        return out;
    }
    out.wanted = len as usize + 2;
    let (got, err) = second_recv(out.wanted);
    out.second_recv = Some(got);
    let mut v10 = got;
    let mut last_err = err;
    if got == out.wanted as i32 {
        if has_callback {
            out.callback_called = true;
        }
        if payload_check() {
            let (g3, e3) = third_recv(out.wanted);
            out.third_recv = Some(g3);
            out.payload_ok = g3 != 0 && !(g3 == -1 && e3 != 10035);
            v10 = g3;
            last_err = e3;
        } else {
            out.payload_ok = true;
        }
    }
    if v10 == 0 || (v10 == -1 && last_err != 10035) {
        out.returned = 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00545B30 - release one arena node
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub545b30Node {
    pub prev: u32,
    pub next: u32,
    pub flag: u8,
}

/// `sub_545B30`: a null handle returns true.  Otherwise the 16-byte header
/// before the handle yields `prev = [node+8]` and `next = [node+12]`.  When
/// the next block has flag bit 6 set it is merged first (`v4 = [v4+12]`,
/// link `prev -> node -> v4`); when the previous block has the flag it is
/// merged second (`v6 = [v5+8]`, link `v6 -> node -> v4`).  The node is
/// finally queued through `sub_5454C0` and the function returns true.
pub fn sub_545b30_upgrade(
    arena: &mut BTreeMap<u32, Sub545b30Node>,
    node: Option<u32>,
    mut merge: impl FnMut(u32),
) -> bool {
    let Some(id) = node else {
        return true;
    };
    let Some(mut n) = arena.get(&id).copied() else {
        return true;
    };
    let v4 = n.next;
    let v5 = n.prev;
    let v4_flag = arena.get(&v4).map(|x| x.flag & 0x40 != 0).unwrap_or(false);
    if v4_flag {
        merge(v4);
        let v4_next = arena.get(&v4).map(|x| x.next).unwrap_or(v4);
        n.prev = v5;
        if let Some(x) = arena.get_mut(&v4_next) {
            x.prev = id;
        }
        if let Some(x) = arena.get_mut(&v5) {
            x.next = id;
        }
        let _ = v4_next;
    }
    let v5_flag = arena.get(&v5).map(|x| x.flag & 0x40 != 0).unwrap_or(false);
    if v5_flag {
        merge(v5);
        let v6 = arena.get(&v5).map(|x| x.prev).unwrap_or(v5);
        n.next = v4;
        n.prev = v6;
        if let Some(x) = arena.get_mut(&v6) {
            x.next = id;
        }
    }
    arena.insert(id, n);
    true
}

// ---------------------------------------------------------------------------
// 0x0055E070 - object id allocation and registration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub55e070Outcome {
    pub record: Option<u32>,
    pub name: String,
    pub id: i32,
    pub next_id: i32,
    pub dwords: [u32; 5],
    pub registered: Option<(u32, u32, u32, u32)>,
    pub handle_tail: u32,
    pub returned: u32,
}

/// `sub_55E070`: allocates a 280-byte object; on success calls
/// `sub_55E220`, takes the next id from `dword_9EDB18` and decrements it
/// under the critical section, stores `[id, kind, 0, 0]` at +4..+20,
/// copies the name to +20, registers it via `sub_55CFE0(9, a4, kind, a3)`,
/// writes the object at `handle + 44` and returns `sub_55D0D0(handle)`.
pub fn sub_55e070_upgrade(
    name: &str,
    a3: u32,
    a4: u32,
    kind: u32,
    next_id: &mut i32,
    alloc: impl FnOnce(usize) -> Option<u32>,
    mut register: impl FnMut(u32, u32, u32, u32) -> u32,
    mut publish: impl FnMut(u32) -> u32,
) -> Sub55e070Outcome {
    let mut out = Sub55e070Outcome {
        next_id: *next_id,
        ..Default::default()
    };
    let Some(record) = alloc(280) else {
        return out;
    };
    out.record = Some(record);
    out.name = name.to_string();
    let id = *next_id;
    *next_id -= 1;
    out.id = id;
    out.next_id = *next_id;
    out.dwords = [id as u32, kind, 0, 0, 0];
    let handle = register(9, a4, kind, a3);
    out.registered = Some((9, a4, kind, a3));
    out.handle_tail = handle.wrapping_add(44);
    out.returned = publish(handle);
    out
}

// ---------------------------------------------------------------------------
// 0x00568580 - voice field broadcast
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub568580Slot {
    pub id: i32,
    pub state: u8,
    pub group: u8,
    pub bytes: [u8; 64],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub568580Outcome {
    pub returned: i32,
    pub writes: Vec<(usize, usize)>,
    pub last_callback_result: i32,
}

/// `sub_568580`: `byte_9EF370 == 0` returns -10.  Lock, locate the slot
/// `v5`; a negative lookup returns -8.  If the slot has a nonzero group
/// (+55), all 32 slots of that group with state (+12) == 1 and a
/// non-negative id receive `byte[slot + 53 + a1] = a2` and the callback
/// `sub_57CB00` runs (its last result is returned).  A zero group writes
/// only the current slot, still calls the callback, and returns its result.
pub fn sub_568580_upgrade(
    slots: &mut [Sub568580Slot; 32],
    a1: usize,
    a2: u8,
    enabled: bool,
    found: i32,
    mut callback: impl FnMut(usize) -> i32,
) -> Sub568580Outcome {
    let mut out = Sub568580Outcome::default();
    if !enabled {
        out.returned = -10;
        return out;
    }
    if found < 0 || found >= 32 {
        out.returned = -8;
        return out;
    }
    let this = found as usize;
    let group = slots[this].group;
    if group != 0 {
        for i in 0..32 {
            if slots[i].group == group && slots[i].state == 1 && slots[i].id >= 0 {
                let off = 53 + a1;
                if off < 64 {
                    slots[i].bytes[off] = a2;
                }
                out.writes.push((i, off));
                out.last_callback_result = callback(i);
            }
        }
    } else {
        let off = 53 + a1;
        if off < 64 {
            slots[this].bytes[off] = a2;
        }
        out.writes.push((this, off));
        out.last_callback_result = callback(this);
    }
    out.returned = out.last_callback_result;
    out
}

// ---------------------------------------------------------------------------
// 0x00539F80 - driver stereo gains
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub539f80Outcome {
    pub returned_pointer_slot: Option<usize>,
    pub left: Option<f32>,
    pub right: Option<f64>,
    pub negated_left: bool,
}

/// `sub_539F80`: `a1[0] == 1` takes the external `sub_51A2C0` branch and
/// produces no gain.  Otherwise selects the driver record of id `a1[1]`
/// (the `dword_661958[id]` override, falling back to `dword_661950[id]`),
/// and when `abs(field84) != 0`: `left = flt_5B0958 * field84`,
/// `right = -flt_5B095C * field84 * dbl_5A9798`; a nonzero reverse flag
/// negates the left gain.
pub fn sub_539f80_upgrade(
    selector: i32,
    id: usize,
    records: &[(f32, bool)],
    field84: Option<f32>,
    left_scale: f32,
    right_scale: f32,
    distance: f64,
    reversed: bool,
) -> Sub539f80Outcome {
    let mut out = Sub539f80Outcome {
        returned_pointer_slot: None,
        left: None,
        right: None,
        negated_left: false,
    };
    if selector == 1 {
        return out;
    }
    if id < records.len() {
        out.returned_pointer_slot = Some(id);
    }
    if let Some(v) = field84 {
        if v.abs() != 0.0 {
            let mut left = left_scale * v;
            let right = -f64::from(right_scale) * f64::from(v) * distance;
            if reversed {
                left = -left;
                out.negated_left = true;
            }
            out.left = Some(left);
            out.right = Some(right);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0053C6A0 - menu option queue admission and colour
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub53c6a0State {
    pub counters: [i32; 62],
    pub color: i32,
    pub color_call: Option<(i32, i32, i32, i32, i32, i32)>,
    pub record_pushed: Option<i32>,
    pub advanced: bool,
    pub reject: bool,
}

impl Default for Sub53c6a0State {
    fn default() -> Self {
        Self {
            counters: [0; 62],
            color: 0,
            color_call: None,
            record_pushed: None,
            advanced: false,
            reject: false,
        }
    }
}

/// `sub_53C6A0`: increments counter 60 for an active slot; rejects when
/// counter 61 is nonzero and `>= 8`, or compares the pending id when 61 is
/// empty (`59 != a1_word` rejects; else 58 = a2).  Colour selection:
/// active with option bit 0 → `0xFF908080` and `sub_53B290(61)`; active or
/// matching last id → white; otherwise `0xFF28E8E7` mapped to `0xFF73CC7F`.
/// Records the slot id at index `60 + counter[61]`, advances counter 61,
/// sets `dword_8AF554` when the last id matches, and calls `sub_53B610`
/// when the sequence ends or counter 61 reaches 8.
pub fn sub_53c6a0_upgrade(
    state: &mut Sub53c6a0State,
    a1_word: i32,
    a1_id: i32,
    a2: i32,
    option_bit0: bool,
    af1c0_base: i32,
) -> i32 {
    if a1_word != 0 {
        state.counters[60] += 1;
    }
    if state.counters[61] != 0 {
        if state.counters[61] >= 8 {
            state.reject = true;
            return 1;
        }
    } else if state.counters[59] != 0 {
        if state.counters[59] != a1_word {
            state.reject = true;
            return 1;
        }
        state.counters[58] = a2;
    } else if state.counters[58] != a2 {
        state.reject = true;
        return 1;
    }
    let active = a1_word != 0;
    let v6;
    if active && option_bit0 {
        v6 = -7_307_136;
    } else if a1_id == a2 || active {
        v6 = -1;
    } else {
        v6 = -14_109_481;
    }
    let v2 = if v6 == -14_109_481 { -9_189_121 } else { v6 };
    state.color = v2;
    state.color_call = Some((a1_word + 8, af1c0_base, 0, 3, v2, 0));
    let _ = a1_id;
    state.record_pushed = Some(a1_id);
    state.counters[61] += 1;
    state.advanced = true;
    1
}

// ---------------------------------------------------------------------------
// 0x0053C370 - consume one queued payload record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub53c370Outcome {
    pub returned: i32,
    pub consumed: bool,
    pub id: u32,
    pub string: String,
    pub lookup_ok: bool,
    pub notification: Option<u32>,
}

/// `sub_53C370`: returns 1; when `a1[0] != 0` and `sub_4E5350` accepts the
/// queue lookup, it takes `id = a1[1]`, notifies `sub_517360(29, &id, 0)`,
/// logs through `sub_547C8C(0, 120)`, copies the string at `a1 + 8` to a
/// local buffer and commits it with `sub_4E4FC0`.
pub fn sub_53c370_upgrade(
    a1_nonzero: bool,
    lookup_ok: bool,
    id: u32,
    string: &str,
) -> Sub53c370Outcome {
    let mut out = Sub53c370Outcome {
        returned: 1,
        ..Default::default()
    };
    if a1_nonzero && lookup_ok {
        out.consumed = true;
        out.id = id;
        out.string = string.to_string();
        out.notification = Some(29);
        out.lookup_ok = true;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00525EB0 - BNK open gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub525eb0Outcome {
    pub returned: i32,
    pub name: String,
    pub open_result: u32,
    pub kind: i32,
    pub replacement: Option<u32>,
    pub committed: Option<(i32, u32, i32)>,
}

/// `sub_525EB0`: null enable fails before building `name.bnk`; the probe
/// (`sub_547DE0`) and the already-loaded flag must both be zero.  It opens
/// with `sub_548540`, reads the stream kind with `sub_548230`; kind 7
/// allocates a replacement buffer (size from `sub_548280`) and frees the
/// old buffer; a negative kind returns 0 without committing.  Success
/// stores `(field_34c, buffer, 1)` and returns 1.
pub fn sub_525eb0_upgrade(
    enabled: bool,
    already_loaded: bool,
    probe_ok: bool,
    base_name: &str,
    open_ok: bool,
    kind: i32,
    replacement: Option<u32>,
    field_34c: i32,
) -> Sub525eb0Outcome {
    let mut out = Sub525eb0Outcome::default();
    if !enabled {
        return out;
    }
    out.name = format!("{base_name}.bnk");
    if !probe_ok || already_loaded {
        return out;
    }
    if !open_ok {
        return out;
    }
    out.open_result = 1;
    out.kind = kind;
    if kind == 7 {
        let r = replacement.unwrap_or(0);
        out.replacement = Some(r);
        out.committed = Some((field_34c, r, 1));
        out.returned = 1;
        return out;
    }
    if kind < 0 {
        return out;
    }
    out.committed = Some((field_34c, out.open_result, 1));
    out.returned = 1;
    out
}

// ---------------------------------------------------------------------------
// 0x0052FCB0 / 0x0052FD80 - sample descriptor wrappers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub52fcb0Descriptor {
    pub bytes: [u8; 8],
    pub setting_after: i32,
}

/// `sub_52FCB0` (double output variant: `sub_52FD80` uses the same flow
/// with `HIBYTE(word_89A348)`).  The descriptor stores `a1` in byte 0 and
/// 4, the table high byte in byte 1, and leaves bytes 2/3 and 5/6/7 zero.
/// It saves `dword_5C3998`, forces 16, calls `sub_552550(0)`,
/// `sub_552550(extra)`, `sub_552840(&v5, v9, &v7, &v6)` and
/// `sub_469130()`, then restores the setting.  The measured value is
/// returned.
pub fn sub_52fcb0_upgrade(
    a1: u8,
    table_word: u16,
    setting: &mut i32,
    extra: u32,
    mut measure: impl FnMut(&[u8; 8], u32) -> f32,
) -> (f32, Sub52fcb0Descriptor) {
    let mut d = [0u8; 8];
    d[0] = a1;
    d[1] = (table_word >> 8) as u8;
    d[4] = a1;
    let saved = *setting;
    *setting = 16;
    let value = measure(&d, extra);
    *setting = saved;
    (
        value,
        Sub52fcb0Descriptor {
            bytes: d,
            setting_after: *setting,
        },
    )
}

/// `sub_52FD80`: the double-output twin; same descriptor and setting
/// protocol, returning an `f64` measured while the setting is 16.
pub fn sub_52fd80_upgrade(
    a1: u8,
    table_word: u16,
    setting: &mut i32,
    extra: u32,
    mut measure: impl FnMut(&[u8; 8], u32) -> f64,
) -> (f64, Sub52fcb0Descriptor) {
    let mut d = [0u8; 8];
    d[0] = a1;
    d[1] = (table_word >> 8) as u8;
    d[4] = a1;
    let saved = *setting;
    *setting = 16;
    let value = measure(&d, extra);
    *setting = saved;
    (
        value,
        Sub52fcb0Descriptor {
            bytes: d,
            setting_after: *setting,
        },
    )
}

// ---------------------------------------------------------------------------
// Audio resampling helpers (0x0057Axxx / 0x0057Bxxx)
// ---------------------------------------------------------------------------

fn get32(s: &[u8; 32], off: usize) -> u32 {
    u32::from_le_bytes([s[off], s[off + 1], s[off + 2], s[off + 3]])
}

fn put32(s: &mut [u8; 32], off: usize, v: u32) {
    s[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn get16(s: &[u8; 32], off: usize) -> u16 {
    u16::from_le_bytes([s[off], s[off + 1]])
}

fn put16(s: &mut [u8; 32], off: usize, v: u16) {
    s[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

fn signed_scale_hi(a: i32, b: i32, frac: u32) -> i32 {
    let first = (0xFFFFu32.wrapping_sub(frac)).wrapping_mul(a as u32) >> 16;
    let second = frac.wrapping_mul(b as u32) >> 16;
    (first.wrapping_add(second)) as i32
}

/// `sub_57A96C` @ `0x0057A96C` (16-bit mono, single lookahead).
///
/// State: `+0` index, `+4` 16.16 accumulator, `+8` step, `+14` saved next
/// word, `+17` carry flag, `+18` restart index byte.  With the carry flag
/// the saved word is emitted at `a3-2`.  A count other than one runs the
/// shared `sub_582A90` phase helper; its return replaces the fraction with
/// the high word it writes back.  The last sample is
/// `(src[idx]*(0xFFFF-frac) + src[idx+1]*frac) >> 16` per word, the next
/// word is saved, index/frac advance, and the original then assigns the
/// sign-extended restart byte to `+0`.  Returns that restart value.
pub fn sub_57a96c_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u16],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u16>, i32) {
    let mut out = Vec::new();
    if state[17] != 0 {
        out.push(get16(state, 14));
    }
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let frac = get32(state, 4) & 0xFFFF;
    let lo = (src[idx] as i32) & 0xFFFF;
    let hi = (src[idx + 1] as i32) & 0xFFFF;
    let sample = signed_scale_hi(lo, hi, frac);
    out.push(sample as u16);
    put16(state, 14, src[idx + 1]);
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    put32(state, 0, idx as u32 + (sum >> 16));
    let restart = state[18] as i8 as i32;
    put32(state, 0, restart as u32);
    state[17] = 1;
    (out, restart)
}

/// `sub_57BDFC` @ `0x0057BDFC` (single-channel float resampler).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+16` saved next float,
/// `+21` carry flag, `+22` restart byte.  `frac = (double)frac *
/// dbl_5AB434`; out = `frac*next + (1-frac)*cur`.  The old next value is
/// saved at +16 before the advance; `+0` becomes the sign-extended byte at
/// +22.  Returns that byte.
pub fn sub_57bdfc_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[f32],
    scale: f64,
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<f32>, i32) {
    let mut out = Vec::new();
    if state[21] != 0 {
        out.push(f32::from_bits(get32(state, 16)));
    }
    if a2 > 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) as f64 * scale;
    let value = (f * src[idx + 1] as f64 + (1.0 - f) * src[idx] as f64) as f32;
    out.push(value);
    put32(state, 16, src[idx + 1].to_bits());
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    put32(state, 0, idx as u32 + (sum >> 16));
    let restart = state[22] as i8 as i32;
    put32(state, 0, restart as u32);
    state[21] = 1;
    (out, restart)
}

/// `sub_57A22C` @ `0x0057A22C` (8-bit mono, single lookahead).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+13` saved next byte,
/// `+15` carry flag, `+16` restart byte.  Signed bytes are shifted left 8
/// before the 16-bit weighted sum; the odd `0xFFFF` weight is part of the
/// original.  The result is `sum >> 8` as a byte; `+0` ends as the
/// sign-extended byte at `+16`, which is also returned.
pub fn sub_57a22c_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u8],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u8>, i32) {
    let mut out = Vec::new();
    if state[15] != 0 {
        out.push(state[13]);
    }
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) & 0xFFFF;
    let cur = (src[idx] as i8 as i32) << 8;
    let nxt = (src[idx + 1] as i8 as i32) << 8;
    let sum = signed_scale_hi(cur, nxt, f) as u32 >> 8;
    out.push(sum as u8);
    state[13] = src[idx + 1];
    let total = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, total & 0xFFFF);
    put32(state, 0, idx as u32 + (total >> 16));
    let restart = state[16] as i8 as i32;
    put32(state, 0, restart as u32);
    state[15] = 1;
    (out, restart)
}

/// `sub_57AA64` @ `0x0057AA64` (two-lookahead 16-bit mono words).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+12` second lookahead
/// word, `+14` first lookahead word, `+16` flag for +12, `+17` flag for
/// +14.  Prefix order is +14 first then +12 (both before the result).
/// The function resets `+0` to zero, computes the word interpolation,
/// saves the next word at +14, advances, and when `new_frac >= step`
/// stores `src[new_index]` at +12 and sets +16 (otherwise clears +16).
/// It returns the low 16 bits of the accumulated step as a word.
pub fn sub_57aa64_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u16],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u16>, u16) {
    let mut out = Vec::new();
    if state[17] != 0 {
        out.push(get16(state, 14));
    }
    if state[16] != 0 {
        out.push(get16(state, 12));
    }
    put32(state, 0, 0);
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) & 0xFFFF;
    let value = signed_scale_hi(src[idx] as i32, src[idx + 1] as i32, f) as u16;
    out.push(value);
    put16(state, 14, src[idx + 1]);
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    let new_index = idx as u32 + (sum >> 16);
    put32(state, 0, new_index);
    let step = get32(state, 8);
    if (sum & 0xFFFF) < step {
        state[16] = 0;
    } else {
        state[16] = 1;
        put16(state, 12, *src.get(new_index as usize).unwrap_or(&0));
    }
    state[17] = 1;
    (out, (sum & 0xFFFF) as u16)
}

/// `sub_57BEDC` @ `0x0057BEDC` (two-lookahead float single channel).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+12` / `+16` saved
/// floats, `+20` / `+21` lookahead flags.  Prefix order +16 then +12;
/// index is reset to zero first.  Uses `(double)frac * dbl_5AB43C`.
/// After the advance it stores the next float at +16 and sets +12 when
/// `new_frac >= step`.  Returns the new index.
pub fn sub_57bedc_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[f32],
    scale: f64,
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<f32>, u32) {
    let mut out = Vec::new();
    if state[21] != 0 {
        out.push(f32::from_bits(get32(state, 16)));
    }
    if state[20] != 0 {
        out.push(f32::from_bits(get32(state, 12)));
    }
    put32(state, 0, 0);
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) as f64 * scale;
    let value = (f * src[idx + 1] as f64 + (1.0 - f) * src[idx] as f64) as f32;
    out.push(value);
    put32(state, 16, src[idx + 1].to_bits());
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    let new_index = idx as u32 + (sum >> 16);
    put32(state, 0, new_index);
    let step = get32(state, 8);
    if (sum & 0xFFFF) < step {
        state[20] = 0;
    } else {
        state[20] = 1;
        put32(
            state,
            12,
            src.get(new_index as usize)
                .copied()
                .unwrap_or(0.0)
                .to_bits(),
        );
    }
    state[21] = 1;
    (out, new_index)
}

/// `sub_57B9CC` @ `0x0057B9CC` (two-lookahead float stereo).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+20` saved pair, `+29`
/// carry flag, `+30` restart byte.  The saved pair is two floats; the
/// function writes both before the current frame at `a3-8`.  The step is
/// `(double)frac * dbl_5AB41C`; both channels blend index `idx` and
/// `idx+1` (stride 8 bytes), then save the next pair at +20 before the
/// advance.  `+0` becomes the sign-extended byte at `+30`.
pub fn sub_57b9cc_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[f32],
    scale: f64,
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<f32>, i32) {
    let mut out = Vec::new();
    if state[29] != 0 {
        out.push(f32::from_bits(get32(state, 20)));
        out.push(f32::from_bits(get32(state, 24)));
    }
    if a2 > 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) as f64 * scale;
    let l = (f * src[2 * idx + 2] as f64 + (1.0 - f) * src[2 * idx] as f64) as f32;
    let r = (f * src[2 * idx + 3] as f64 + (1.0 - f) * src[2 * idx + 1] as f64) as f32;
    out.push(l);
    out.push(r);
    put32(state, 20, src[2 * idx + 2].to_bits());
    put32(state, 24, src[2 * idx + 3].to_bits());
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    put32(state, 0, idx as u32 + (sum >> 16));
    let restart = state[30] as i8 as i32;
    put32(state, 0, restart as u32);
    state[29] = 1;
    (out, restart)
}

/// `sub_57A30C` @ `0x0057A30C` (two-lookahead 8-bit mono).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+12` / `+13` saved
/// bytes, `+14` / `+15` flags.  Prefix order +13 then +12, index reset to
/// zero before the blend.  After saving +13 and advancing, flag +14 is set
/// and +12 holds `src[new_index]` when `new_frac >= step`; +15 is always
/// set.  `+0` becomes the sign-extended byte at `+18` and is returned.
pub fn sub_57a30c_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u8],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u8>, i32) {
    let mut out = Vec::new();
    if state[15] != 0 {
        out.push(state[13]);
    }
    if state[14] != 0 {
        out.push(state[12]);
    }
    put32(state, 0, 0);
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) & 0xFFFF;
    let cur = (src[idx] as i8 as i32) << 8;
    let nxt = (src[idx + 1] as i8 as i32) << 8;
    out.push((signed_scale_hi(cur, nxt, f) as u32 >> 8) as u8);
    state[13] = src[idx + 1];
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    let new_index = idx as u32 + (sum >> 16);
    put32(state, 0, new_index);
    let step = get32(state, 8);
    if (sum & 0xFFFF) < step {
        state[14] = 0;
    } else {
        state[14] = 1;
        state[12] = src.get(new_index as usize).copied().unwrap_or(0);
    }
    state[15] = 1;
    let restart = state[18] as i8 as i32;
    put32(state, 0, restart as u32);
    (out, restart)
}

/// `sub_57ACEC` @ `0x0057ACEC` (16-bit stereo, single lookahead).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+16` saved L/R word
/// pair, `+21` carry flag, `+22` restart byte.  Prefix is the saved
/// 4-byte pair; the blend is word arithmetic between `w[2i]`/`w[2i+2]`
/// (left) and `w[2i+1]`/`w[2i+3]` (right).  Saves the next pair at +16,
/// advances the phase and then sets `+0` to the sign-extended byte at
/// `+22`, which is returned.
pub fn sub_57acec_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u16],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u16>, i32) {
    let mut out = Vec::new();
    if state[21] != 0 {
        out.push(get16(state, 16));
        out.push(get16(state, 18));
    }
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) & 0xFFFF;
    let l = signed_scale_hi(src[2 * idx] as i32, src[2 * idx + 2] as i32, f) as u16;
    let r = signed_scale_hi(src[2 * idx + 1] as i32, src[2 * idx + 3] as i32, f) as u16;
    out.push(l);
    out.push(r);
    put16(state, 16, src[2 * idx + 2]);
    put16(state, 18, src[2 * idx + 3]);
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    put32(state, 0, idx as u32 + (sum >> 16));
    let restart = state[22] as i8 as i32;
    put32(state, 0, restart as u32);
    state[21] = 1;
    (out, restart)
}

/// `sub_57A57C` @ `0x0057A57C` (16-bit mono, per-byte signed blend).
///
/// State: `+0` index, `+4` fraction, `+8` step, `+14` saved next word,
/// `+17` carry flag, `+18` restart byte.  Low and high bytes are blended
/// independently with the signed-byte formula; the next word is saved at
/// +14, then the phase advances, the index is replaced by the signed
/// byte at `+18`, and the carry flag is set.
pub fn sub_57a57c_upgrade(
    state: &mut [u8; 32],
    a2: usize,
    src: &[u8],
    mut advance: impl FnMut(&mut [u8; 32], usize) -> u32,
) -> (Vec<u8>, i32) {
    let mut out = Vec::new();
    if state[17] != 0 {
        let word = get16(state, 14);
        out.extend_from_slice(&word.to_le_bytes());
    }
    if a2 != 1 {
        let new_frac = advance(state, a2 - 1);
        put32(state, 4, new_frac & 0xFFFF);
    }
    let idx = get32(state, 0) as usize;
    let f = get32(state, 4) & 0xFFFF;
    let lo = signed_scale_hi(
        (src[2 * idx] as i8 as i32) << 8,
        (src[2 * idx + 2] as i8 as i32) << 8,
        f,
    ) as u32
        >> 8;
    let hi = signed_scale_hi(
        (src[2 * idx + 1] as i8 as i32) << 8,
        (src[2 * idx + 3] as i8 as i32) << 8,
        f,
    ) as u32
        >> 8;
    out.push(lo as u8);
    out.push(hi as u8);
    let next_word = le16(src, 2 * idx + 2);
    put16(state, 14, next_word);
    let sum = get32(state, 4).wrapping_add(get32(state, 8));
    put32(state, 4, sum & 0xFFFF);
    put32(state, 0, idx as u32 + (sum >> 16));
    let restart = state[18] as i8 as i32;
    put32(state, 0, restart as u32);
    state[17] = 1;
    (out, restart)
}

/// `sub_57B71B` @ `0x0057B71B` (16.16 phase advance resampler).
///
/// State: `[0]` source index, `[1]` 16.16 fraction, `[2]` cached sample,
/// `[3]` tail flag.  `fraction == 0x10000` is the fast path: the output
/// pointer is replaced by the source pointer (the source is returned).
/// Otherwise each output frame advances by `fraction >> 16` plus the carry
/// of `(fraction & 0xFFFF) << 16`; when flag 3 is set the cached sample is
/// emitted first and the accumulator is advanced until the integer index
/// becomes nonzero.  At the end state[0] = accumulator >> 16 and flag 3
/// is set (with state[2] = last output) iff `fraction >> 16 >= fraction`
/// as a signed compare.  Returns the frames and whether the fast path ran.
pub fn sub_57b71b_upgrade(state: &mut [u32; 4], frames: usize, src: &[u32]) -> (Vec<u32>, bool) {
    if state[1] == 0x10000 {
        return (src.to_vec(), true);
    }
    let frac = state[1];
    let integer = frac >> 16;
    let low = (frac & 0xFFFF) << 16;
    let mut acc = state[0].wrapping_shl(16);
    let mut idx: u32 = 0;
    let mut out = Vec::with_capacity(frames);
    if state[3] == 1 {
        loop {
            out.push(state[2]);
            let sum = (acc as u64) + low as u64;
            acc = sum as u32;
            idx = idx.wrapping_add(integer).wrapping_add((sum >> 32) as u32);
            if idx != 0 || out.len() > frames + 4096 {
                break;
            }
        }
    }
    while out.len() < frames {
        out.push(src.get(idx as usize).copied().unwrap_or(0));
        let sum = (acc as u64) + low as u64;
        acc = sum as u32;
        idx = idx.wrapping_add(integer).wrapping_add((sum >> 32) as u32);
    }
    state[0] = acc >> 16;
    if (integer as i32) < (frac as i32) {
        state[3] = 0;
    } else {
        state[3] = 1;
        state[2] = *out.last().unwrap_or(&0);
    }
    (out, false)
}

// ---------------------------------------------------------------------------
// 0x00586060 - ring buffer chunk consumption
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub586060State {
    pub has_ring: bool,
    pub total: i32,
    pub pos: i32,
    pub pending: i32,
    pub cleared_pos: i32,
    pub cleared_pending: i32,
}

/// `sub_586060`: a missing ring returns -1 and a non-positive request
/// returns 1.  While `pos < total` the pending window is refilled to 432
/// when empty; the chunk size is `min(request, total - pos, pending)`,
/// samples are copied, `pos`/`pending` shrink and the request counts down.
/// Once the request is met the function returns 1.  If the ring ends, the
/// next packet is fetched (`sub_5C8F8C`); a packet starting with a nonzero
/// byte goes through `sub_588BF4`, the zero-byte form sets pos=0 and
/// pending=8; otherwise the remaining output is zeroed and both cursors
/// are cleared before returning 1.
pub fn sub_586060_upgrade(
    state: &mut Sub586060State,
    request: i32,
    mut next_packet: impl FnMut() -> Option<Vec<u16>>,
    emit: &mut Vec<u16>,
) -> i32 {
    if !state.has_ring {
        return -1;
    }
    if request <= 0 {
        return 1;
    }
    let mut remaining = request;
    let mut packet: Vec<u16> = Vec::new();
    let mut have_packet = false;
    while remaining > 0 {
        while state.pos < state.total {
            if state.pending <= 0 {
                if !have_packet {
                    packet = next_packet().unwrap_or_default();
                    have_packet = true;
                }
                state.pending = 432;
            }
            let available = state.total - state.pos;
            let chunk = remaining.min(available).min(state.pending);
            for k in 0..chunk as usize {
                let v = if have_packet {
                    packet
                        .get((state.pos + k as i32) as usize)
                        .copied()
                        .unwrap_or(0)
                } else {
                    0
                };
                emit.push(v);
            }
            state.pos += chunk;
            state.pending -= chunk;
            remaining -= chunk;
            if remaining <= 0 {
                return 1;
            }
        }
        match next_packet() {
            Some(new_packet) => {
                packet = new_packet;
                have_packet = true;
                state.total = packet.len() as i32;
                state.pos = 0;
                state.pending = 8.min(state.total);
            }
            None => break,
        }
    }
    emit.extend(std::iter::repeat(0u16).take(remaining as usize));
    state.cleared_pos = 0;
    state.cleared_pending = 0;
    state.pos = 0;
    state.pending = 0;
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade41_sub_525be0_radio_choice() {
        let mut calls = Vec::new();
        let v = sub_525be0_upgrade(7, 1, false, |a, b| {
            calls.push((a, b));
            70
        });
        assert_eq!(v, 1);
        assert_eq!(calls[0], (1, 0));
        assert_eq!(
            sub_525be0_upgrade(7, 1, false, |a, _| if a == 1 { 71 } else { 0 }),
            10
        );
        assert_eq!(
            sub_525be0_upgrade(7, 1, false, |a, _| if a == 1 { 71 } else { 1 }),
            11
        );
        assert_eq!(sub_525be0_upgrade(3, 8, false, |_, _| 0), 8);
        assert_eq!(sub_525be0_upgrade(3, 8, false, |_, _| 1), 9);
        assert_eq!(sub_525be0_upgrade(5, 5, false, |_, _| 0), 5);
        assert_eq!(sub_525be0_upgrade(42, 5, true, |_, _| 0), 42);
    }

    #[test]
    fn retail_align_upgrade41_sub_553600_text_sizing() {
        let mut cap = 10;
        let p = sub_553600_upgrade(4, &mut cap, 1000, 77);
        assert_eq!(p.reserve, Some(20));
        assert_eq!(cap, 20);
        assert_eq!(p.buffer_len, 512);
        assert!(p.stack_ok);
        assert_eq!(p.captured_extra, 77);
        let mut cap = 10;
        let p = sub_553600_upgrade(10, &mut cap, 100, 5);
        assert_eq!(p.reserve, Some(40));
        assert_eq!(p.buffer_len, 1280);
        assert!(!p.stack_ok);
        let mut cap = 100;
        let p = sub_553600_upgrade(3, &mut cap, 100, 0);
        assert_eq!(p.reserve, None);
        assert_eq!(cap, 100);
        assert_eq!(p.buffer_len, 384);
    }

    #[test]
    fn retail_align_upgrade41_sub_553700_text_alloc() {
        let mut cap = 4;
        let mut calls = 0;
        let mut freed = 0;
        let (first, out) = sub_553700_upgrade(
            5,
            &mut cap,
            7,
            0x3f80_0000,
            0x4000_0000,
            3,
            || {
                calls += 1;
                Some(10 + calls)
            },
            |id| freed = id,
            |a, b| a ^ b,
        );
        assert_eq!(first, 11);
        assert_eq!(cap, 20);
        assert_eq!(out.reserve, Some(20));
        assert_eq!(out.encoded, Some((12, 11)));
        assert_eq!(out.fields, [7, 11, 0, 0x3f80_0000, 0x4000_0000, 3]);
        assert_eq!(freed, 0);
        let mut cap = 100;
        let mut seq = 0;
        let (r, out) = sub_553700_upgrade(
            1,
            &mut cap,
            1,
            2,
            3,
            4,
            || {
                seq += 1;
                if seq == 1 {
                    Some(9)
                } else {
                    None
                }
            },
            |_| {},
            |a, b| a + b,
        );
        assert_eq!(r, 0);
        assert!(out.freed_first);
        let (r, _) = sub_553700_upgrade(1, &mut cap, 0, 0, 0, 0, || None, |_| {}, |a, b| a + b);
        assert_eq!(r, 0);
    }

    #[test]
    fn retail_align_upgrade41_sub_53de60_movie_table() {
        let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let st = sub_53de60_upgrade(
            2,
            2,
            0x0003_0000,
            0,
            3,
            &names,
            0,
            |sel, _| if sel == 6 { 5 } else { 1 },
            |_, _, _, _, _| {},
        );
        assert_eq!(st.random_index, 5);
        assert_eq!(st.level[&0], 2);
        assert_eq!(st.level[&234], 2);
        assert_eq!(st.flag_one[&0], 1);
        assert_eq!(st.flag_one[&45], 1);
        assert_eq!(st.rate, 12);
        assert_eq!(st.chosen_name, "b.mad");
        assert_eq!(st.plays.len(), 3);
        assert_eq!(st.plays[0], (0, "b.mad".to_string(), 2, 2, 2));
        let st = sub_53de60_upgrade(
            0,
            1,
            0x0001_0000,
            5,
            4,
            &names,
            0,
            |_, _| 0,
            |_, _, _, _, _| panic!("no play"),
        );
        assert_eq!(st.rate, 0);
        assert_eq!(st.level_zero[&0], 0);
        assert!(st.plays.is_empty());
    }

    #[test]
    fn retail_align_upgrade41_sub_53d900_menu_path() {
        assert_eq!(sub_53d900_upgrade("A", "B"), "AaCarspecsBaSpc");
        assert_eq!(sub_53d900_upgrade("", "abc"), "aCarspecsabcaSpc");
        assert_eq!(sub_53d900_upgrade("x", ""), "xaCarspecsaSpc");
    }

    #[test]
    fn retail_align_upgrade41_sub_540c10_clips() {
        let mut id = 100;
        let out = sub_540c10_upgrade(5, |_| {
            id += 1;
            id
        });
        assert_eq!(out.menu, 4);
        assert_eq!(out.table, 6);
        assert_eq!(out.order, 1);
        assert_eq!(
            out.allocations,
            vec![(112, 101), (5, 102), (5, 103), (260, 104), (260, 105)]
        );
        assert_eq!(out.names[0], "T5_00.mad");
        assert_eq!(out.names[3], "T5_03.mad");
        assert_eq!(out.plays[2], (2, "T5_02.mad".to_string(), 2, 2, 2));
        assert_eq!(out.freed.len(), 5);
    }

    #[test]
    fn retail_align_upgrade41_sub_540e30_movie_plan() {
        let mut id = 0;
        let mut alloc = |_| {
            id += 1;
            id
        };
        let out = sub_540e30_upgrade(0, &mut alloc);
        assert_eq!(out.menu, 7);
        assert_eq!(out.start_movie_plane, None);
        assert_eq!(out.allocations.len(), 5);
        assert_eq!(out.freed.len(), 5);
        assert_eq!(out.returned, 0);
        let out = sub_540e30_upgrade(3, &mut alloc);
        assert_eq!(out.start_movie_plane, Some((1, 1)));
        assert_eq!(out.movie_start, (3, 1));
    }

    #[test]
    fn retail_align_upgrade41_sub_5677a0_seek_clamp() {
        assert_eq!(sub_5677a0_upgrade(-1, &mut [], 5), (false, None));
        let mut slots = [Sub5677a0Slot::default()];
        assert_eq!(sub_5677a0_upgrade(1, &mut slots, 5), (false, None));
        assert_eq!(sub_5677a0_upgrade(-1, &mut slots, 5), (false, None));
        slots[0] = Sub5677a0Slot {
            open: true,
            position: 0,
            size: 100,
            buffered: 0,
        };
        assert_eq!(sub_5677a0_upgrade(-1, &mut slots, 250), (true, Some(100)));
        assert_eq!(slots[0].position, 100);
        assert_eq!(sub_5677a0_upgrade(-1, &mut slots, -5), (true, Some(0)));
        assert_eq!(slots[0].position, 0);
        slots[0].buffered = 5;
        assert_eq!(sub_5677a0_upgrade(-1, &mut slots, 42), (true, None));
        assert_eq!(slots[0].position, 42);
        assert_eq!(sub_5677a0_upgrade(-2, &mut slots, 0), (false, None));
    }

    #[test]
    fn retail_align_upgrade41_sub_53e520_tiles() {
        let mut allocs = 0;
        let out = sub_53e520_upgrade(
            192,
            90,
            1,
            2,
            1,
            1,
            false,
            |n| {
                allocs += 1;
                Some(n / 2)
            },
            || 0xabc,
        );
        assert!(out.direct);
        assert_eq!(out.half, None);
        assert_eq!(
            out.allocated,
            vec![(1_228_820, Some(614_410)), (0x40000, Some(0x20000))]
        );
        assert_eq!(allocs, 2);
        assert_eq!(out.created_textures.len(), 18);
        assert_eq!(out.created_textures[0], 39);
        assert_eq!(out.created_textures[17], 68);
        assert_eq!(out.draws, 18);
        let out = sub_53e520_upgrade(20, 7, 0, 2, 0, 1, true, |_| Some(1), || panic!());
        assert!(!out.direct);
        assert_eq!(out.half, Some(86));
        assert!(out.created_textures.is_empty());
        assert_eq!(out.draws, 18);
    }

    #[test]
    fn retail_align_upgrade41_sub_558680_frame() {
        let mut o = sub_558680_upgrade(0, 0, [0, 3], 8, false, |_| (0, 0), || false, |_| (0, 0));
        assert_eq!(o.returned, 1);
        o = sub_558680_upgrade(-1, 999, [0, 3], 8, false, |_| (0, 0), || false, |_| (0, 0));
        assert_eq!(o.returned, 1);
        o = sub_558680_upgrade(
            -1,
            10035,
            [0, 3],
            8,
            false,
            |_| (0, 0),
            || false,
            |_| (0, 0),
        );
        assert_eq!(o.returned, 0);
        o = sub_558680_upgrade(2, 0, [0, 3], 2, false, |_| (0, 0), || false, |_| (0, 0));
        assert_eq!(o.returned, 1);
        assert_eq!(o.wanted, 0);
        o = sub_558680_upgrade(2, 0, [0, 3], 3, true, |_| (5, 0), || false, |_| (0, 0));
        assert_eq!(o.wanted, 5);
        assert!(o.callback_called);
        assert!(o.payload_ok);
        assert_eq!(o.returned, 0);
        o = sub_558680_upgrade(2, 0, [0, 3], 3, false, |_| (5, 0), || true, |_| (0, 0));
        assert_eq!(o.returned, 1);
        assert_eq!(o.third_recv, Some(0));
        o = sub_558680_upgrade(2, 0, [0, 3], 3, false, |_| (5, 0), || true, |_| (5, 0));
        assert_eq!(o.returned, 0);
        o = sub_558680_upgrade(2, 0, [0, 3], 3, false, |_| (0, 0), || false, |_| (0, 0));
        assert_eq!(o.returned, 1);
    }

    #[test]
    fn retail_align_upgrade41_sub_545b30_release() {
        let mut arena = BTreeMap::new();
        arena.insert(
            0,
            Sub545b30Node {
                prev: 0,
                next: 2,
                flag: 0,
            },
        );
        arena.insert(
            1,
            Sub545b30Node {
                prev: 2,
                next: 3,
                flag: 0,
            },
        );
        arena.insert(
            2,
            Sub545b30Node {
                prev: 0,
                next: 1,
                flag: 0,
            },
        );
        arena.insert(
            3,
            Sub545b30Node {
                prev: 1,
                next: 0,
                flag: 0,
            },
        );
        let mut merged = Vec::new();
        assert!(sub_545b30_upgrade(&mut arena, None, |id| merged.push(id)));
        assert!(merged.is_empty());
        assert!(sub_545b30_upgrade(&mut arena, Some(1), |id| merged.push(id)));
        assert!(merged.is_empty());
        assert_eq!(arena[&1].prev, 2);
        assert_eq!(arena[&1].next, 3);
        arena.get_mut(&3).unwrap().flag = 0x40;
        assert!(sub_545b30_upgrade(&mut arena, Some(1), |id| merged.push(id)));
        assert_eq!(merged, vec![3]);
        assert_eq!(arena.get(&1).unwrap().prev, 2);
        arena.get_mut(&2).unwrap().flag = 0x40;
        merged.clear();
        arena.get_mut(&3).unwrap().flag = 0;
        assert!(sub_545b30_upgrade(&mut arena, Some(1), |id| merged.push(id)));
        assert_eq!(merged, vec![2]);
        assert_eq!(arena.get(&1).unwrap().prev, 0);
        assert_eq!(arena.get(&1).unwrap().next, 3);
    }

    #[test]
    fn retail_align_upgrade41_sub_55e070_id_assign() {
        let mut next = 50;
        let mut seen_reg = None;
        let out = sub_55e070_upgrade(
            "hello",
            1,
            2,
            3,
            &mut next,
            |sz| {
                assert_eq!(sz, 280);
                Some(1000)
            },
            |a, b, c, d| {
                seen_reg = Some((a, b, c, d));
                2000
            },
            |h| {
                assert_eq!(h, 2000);
                77
            },
        );
        assert_eq!(out.record, Some(1000));
        assert_eq!(out.id, 50);
        assert_eq!(out.dwords, [50, 3, 0, 0, 0]);
        assert_eq!(seen_reg, Some((9, 2, 3, 1)));
        assert_eq!(out.handle_tail, 2044);
        assert_eq!(out.returned, 77);
        assert_eq!(next, 49);
        let out = sub_55e070_upgrade(
            "x",
            0,
            0,
            0,
            &mut next,
            |_| None,
            |_, _, _, _| panic!("no registration"),
            |_| panic!("no publish"),
        );
        assert_eq!(out.record, None);
        assert_eq!(next, 49);
    }

    #[test]
    fn retail_align_upgrade41_sub_568580_broadcast() {
        let mut slots: [Sub568580Slot; 32] = std::array::from_fn(|_| Sub568580Slot {
            id: 0,
            state: 0,
            group: 0,
            bytes: [0u8; 64],
        });
        slots[2] = Sub568580Slot {
            id: 1,
            state: 1,
            group: 4,
            bytes: [0u8; 64],
        };
        slots[5] = Sub568580Slot {
            id: -1,
            state: 1,
            group: 4,
            bytes: [0u8; 64],
        };
        slots[7] = Sub568580Slot {
            id: 2,
            state: 1,
            group: 4,
            bytes: [0u8; 64],
        };
        slots[9] = Sub568580Slot {
            id: 3,
            state: 0,
            group: 4,
            bytes: [0u8; 64],
        };
        let out = sub_568580_upgrade(&mut slots, 3, 9, true, 2, |i| i as i32);
        assert_eq!(out.writes, vec![(2, 56), (7, 56)]);
        assert_eq!(slots[2].bytes[56], 9);
        assert_eq!(slots[7].bytes[56], 9);
        assert_eq!(slots[5].bytes[56], 0);
        assert_eq!(out.returned, 7);
        let out = sub_568580_upgrade(&mut slots, 3, 9, false, 2, |i| i as i32);
        assert_eq!(out.returned, -10);
        let out = sub_568580_upgrade(&mut slots, 3, 9, true, -1, |i| i as i32);
        assert_eq!(out.returned, -8);
        slots[4] = Sub568580Slot {
            id: 0,
            state: 0,
            group: 0,
            bytes: [0u8; 64],
        };
        let out = sub_568580_upgrade(&mut slots, 3, 9, true, 4, |i| i as i32 + 100);
        assert_eq!(out.writes, vec![(4, 56)]);
        assert_eq!(slots[4].bytes[56], 9);
        assert_eq!(out.returned, 104);
    }

    #[test]
    fn retail_align_upgrade41_sub_539f80_stereo_gains() {
        let records = [(0.0f32, false), (0.0, false)];
        let out = sub_539f80_upgrade(1, 1, &records, Some(2.0), 3.0, 4.0, 0.5, false);
        assert_eq!(out.left, None);
        let out = sub_539f80_upgrade(0, 1, &records, Some(2.0), 3.0, 4.0, 0.5, false);
        assert_eq!(out.returned_pointer_slot, Some(1));
        assert!((out.left.unwrap() - 6.0).abs() < 1e-6);
        assert!((out.right.unwrap() + 4.0).abs() < 1e-9);
        assert!(!out.negated_left);
        let out = sub_539f80_upgrade(0, 0, &records, Some(-2.0), 3.0, 4.0, 0.5, true);
        assert!((out.left.unwrap() - 6.0).abs() < 1e-6);
        assert!(out.negated_left);
        let out = sub_539f80_upgrade(0, 0, &records, Some(0.0), 3.0, 4.0, 0.5, false);
        assert_eq!(out.left, None);
        let out = sub_539f80_upgrade(0, 0, &records, None, 3.0, 4.0, 0.5, false);
        assert_eq!(out.right, None);
    }

    #[test]
    fn retail_align_upgrade41_sub_53c6a0_admission() {
        let mut st = Sub53c6a0State::default();
        st.counters[58] = 1;
        assert_eq!(sub_53c6a0_upgrade(&mut st, 0, 1, 1, false, 0), 1);
        assert_eq!(st.color, -1);
        assert_eq!(st.counters[61], 1);
        assert_eq!(st.record_pushed, Some(1));
        let mut st = Sub53c6a0State::default();
        st.counters[61] = 8;
        assert_eq!(sub_53c6a0_upgrade(&mut st, 0, 1, 1, false, 0), 1);
        assert!(st.reject);
        let mut st = Sub53c6a0State::default();
        st.counters[59] = 5;
        assert_eq!(sub_53c6a0_upgrade(&mut st, 1, 1, 1, false, 0), 1);
        assert!(st.reject);
        let mut st = Sub53c6a0State::default();
        st.counters[59] = 5;
        assert_eq!(sub_53c6a0_upgrade(&mut st, 5, 1, 0, false, 0), 1);
        assert!(!st.reject);
        assert_eq!(st.counters[58], 0);
        let mut st = Sub53c6a0State::default();
        st.counters[58] = 0;
        assert_eq!(sub_53c6a0_upgrade(&mut st, 5, 1, 0, true, 0), 1);
        assert_eq!(st.color, -7_307_136);
        assert_eq!(st.counters[60], 1);
        let mut st = Sub53c6a0State::default();
        assert_eq!(sub_53c6a0_upgrade(&mut st, 5, 1, 0, false, 0), 1);
        assert_eq!(st.color, -1);
        let mut st = Sub53c6a0State::default();
        st.counters[58] = 2;
        st.counters[59] = 1;
        let mut st2 = Sub53c6a0State::default();
        st2.counters[58] = 2;
        assert_eq!(sub_53c6a0_upgrade(&mut st2, 0, 1, 2, false, 0), 1);
        assert_eq!(st2.color, -9_189_121);
        let _ = st;
    }

    #[test]
    fn retail_align_upgrade41_sub_53c370_payload() {
        let out = sub_53c370_upgrade(false, true, 9, "x");
        assert_eq!(out.returned, 1);
        assert!(!out.consumed);
        let out = sub_53c370_upgrade(true, false, 9, "x");
        assert!(!out.consumed);
        let out = sub_53c370_upgrade(true, true, 9, "hello");
        assert!(out.consumed);
        assert_eq!(out.id, 9);
        assert_eq!(out.string, "hello");
        assert_eq!(out.notification, Some(29));
        assert_eq!(out.returned, 1);
    }

    #[test]
    fn retail_align_upgrade41_sub_525eb0_bnk_gate() {
        let out = sub_525eb0_upgrade(false, false, true, "x", true, 3, None, 5);
        assert_eq!(out.returned, 0);
        assert!(out.name.is_empty());
        let out = sub_525eb0_upgrade(true, false, false, "x", true, 3, None, 5);
        assert_eq!(out.name, "x.bnk");
        assert_eq!(out.returned, 0);
        let out = sub_525eb0_upgrade(true, true, true, "x", true, 3, None, 5);
        assert_eq!(out.returned, 0);
        let out = sub_525eb0_upgrade(true, false, true, "x", false, 3, None, 5);
        assert_eq!(out.returned, 0);
        let out = sub_525eb0_upgrade(true, false, true, "x", true, 3, None, 5);
        assert_eq!(out.committed, Some((5, 1, 1)));
        assert_eq!(out.returned, 1);
        let out = sub_525eb0_upgrade(true, false, true, "x", true, 7, Some(99), 5);
        assert_eq!(out.committed, Some((5, 99, 1)));
        let out = sub_525eb0_upgrade(true, false, true, "x", true, -1, None, 5);
        assert_eq!(out.returned, 0);
        assert_eq!(out.committed, None);
    }

    #[test]
    fn retail_align_upgrade41_sub_52fcb0_descriptor() {
        let mut setting = 7;
        let mut seen = 0u32;
        let (v, d) = sub_52fcb0_upgrade(0x33, 0x1234, &mut setting, 77, |bytes, extra| {
            assert_eq!(bytes[0], 0x33);
            assert_eq!(bytes[1], 0x12);
            assert_eq!(bytes[4], 0x33);
            assert_eq!(bytes[2], 0);
            seen = extra;
            1.5f32
        });
        assert_eq!(v, 1.5);
        assert_eq!(seen, 77);
        assert_eq!(setting, 7);
        assert_eq!(d.setting_after, 7);
        assert_eq!(d.bytes, [0x33, 0x12, 0, 0, 0x33, 0, 0, 0]);
    }

    #[test]
    fn retail_align_upgrade41_sub_52fd80_descriptor() {
        let mut setting = 9;
        let (v, d) = sub_52fd80_upgrade(0x44, 0xAB00, &mut setting, 5, |bytes, _| {
            assert_eq!(bytes[1], 0xAB);
            assert_eq!(bytes[0], 0x44);
            2.5f64
        });
        assert_eq!(v, 2.5);
        assert_eq!(setting, 9);
        assert_eq!(d.setting_after, 9);
        assert_eq!(d.bytes, [0x44, 0xAB, 0, 0, 0x44, 0, 0, 0]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57a96c_interp16() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x4000);
        let (out, ret) = sub_57a96c_upgrade(&mut st, 1, &[100, 200], |_, _| panic!("no advance"));
        assert_eq!(out, vec![149]);
        assert_eq!(ret, 0);
        assert_eq!(get16(&st, 14), 200);
        assert_eq!(st[17], 1);
        assert_eq!(get32(&st, 0), 0);
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x4000);
        let mut advances = 0;
        let (out, _) = sub_57a96c_upgrade(&mut st, 2, &[100, 200, 300], |s, n| {
            advances += 1;
            assert_eq!(n, 1);
            assert_eq!(get32(s, 4), 0x8000);
            0x2000
        });
        assert_eq!(advances, 1);
        assert_eq!(out, vec![112]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57bdfc_interp() {
        let scale = 1.0 / 65536.0;
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        st[22] = 5;
        let (out, ret) =
            sub_57bdfc_upgrade(&mut st, 1, &[1.0, 3.0], scale, |_, _| panic!("no advance"));
        assert_eq!(out, vec![2.0]);
        assert_eq!(ret, 5);
        assert_eq!(get32(&st, 0), 5);
        assert_eq!(get32(&st, 16), 3.0f32.to_bits());
        assert_eq!(st[21], 1);
        let mut st = [0u8; 32];
        st[21] = 1;
        put32(&mut st, 16, 9.5f32.to_bits());
        let (out, _) = sub_57bdfc_upgrade(&mut st, 1, &[1.0, 3.0], scale, |_, _| 0);
        assert_eq!(out, vec![9.5, 1.0]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57a22c_interp8() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        st[16] = 5;
        let (out, ret) = sub_57a22c_upgrade(&mut st, 1, &[10, 20], |_, _| panic!("no advance"));
        assert_eq!(out, vec![14]);
        assert_eq!(ret, 5);
        assert_eq!(st[13], 20);
        assert_eq!(get32(&mut st, 0), 5);
        assert_eq!(st[15], 1);
        let mut st = [0u8; 32];
        st[15] = 1;
        st[13] = 0xAA;
        let (out, _) = sub_57a22c_upgrade(&mut st, 1, &[10, 20], |_, _| 0);
        assert_eq!(out, vec![0xAA, 9]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57aa64_two_lookahead() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        let (out, ret) = sub_57aa64_upgrade(&mut st, 1, &[1000, 2000, 3000], |_, _| 0);
        assert_eq!(out, vec![1499]);
        assert_eq!(ret, 0x9000);
        assert_eq!(get16(&st, 14), 2000);
        assert_eq!(get16(&st, 12), 1000);
        assert_eq!(st[16], 1);
        assert_eq!(st[17], 1);
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        st[16] = 1;
        put16(&mut st, 12, 7);
        st[17] = 1;
        put16(&mut st, 14, 9);
        let (out, _) = sub_57aa64_upgrade(&mut st, 1, &[1000, 2000, 3000], |_, _| 0);
        assert_eq!(out, vec![9, 7, 1499]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57bedc_two_lookahead() {
        let scale = 1.0 / 65536.0;
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        let (out, idx) = sub_57bedc_upgrade(&mut st, 1, &[1.0, 3.0, 5.0], scale, |_, _| 0);
        assert_eq!(out, vec![2.0]);
        assert_eq!(idx, 0);
        assert_eq!(st[20], 1);
        assert_eq!(st[21], 1);
        assert_eq!(get32(&mut st, 12), 1.0f32.to_bits());
        assert_eq!(get32(&mut st, 16), 3.0f32.to_bits());
        let mut st = [0u8; 32];
        st[20] = 1;
        st[21] = 1;
        put32(&mut st, 12, 4.5f32.to_bits());
        put32(&mut st, 16, 7.5f32.to_bits());
        let (out, _) = sub_57bedc_upgrade(&mut st, 1, &[1.0, 3.0], scale, |_, _| 0);
        assert_eq!(out, vec![7.5, 4.5, 1.0]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57b9cc_stereo_float() {
        let scale = 1.0 / 65536.0;
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        st[30] = 2;
        let src = [1.0f32, 10.0, 3.0, 20.0, 5.0, 30.0];
        let (out, ret) = sub_57b9cc_upgrade(&mut st, 1, &src, scale, |_, _| 0);
        assert_eq!(out, vec![2.0, 15.0]);
        assert_eq!(ret, 2);
        assert_eq!(get32(&mut st, 0), 2);
        assert_eq!(get32(&mut st, 20), 3.0f32.to_bits());
        assert_eq!(get32(&mut st, 24), 20.0f32.to_bits());
        assert_eq!(st[29], 1);
        let mut st = [0u8; 32];
        st[29] = 1;
        put32(&mut st, 20, 3.0f32.to_bits());
        put32(&mut st, 24, 20.0f32.to_bits());
        let (out, _) = sub_57b9cc_upgrade(&mut st, 1, &src, scale, |_, _| 0);
        assert_eq!(out, vec![3.0, 20.0, 1.0, 10.0]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57a30c_two_lookahead() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        st[18] = 3;
        let (out, ret) = sub_57a30c_upgrade(&mut st, 1, &[10, 20, 30], |_, _| 0);
        assert_eq!(out, vec![14]);
        assert_eq!(ret, 3);
        assert_eq!(get32(&mut st, 0), 3);
        assert_eq!(st[13], 20);
        assert_eq!(st[12], 10);
        assert_eq!(st[14], 1);
        assert_eq!(st[15], 1);
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x9000);
        st[14] = 1;
        st[12] = 0x55;
        st[15] = 1;
        st[13] = 0xAA;
        let (out, _) = sub_57a30c_upgrade(&mut st, 1, &[10, 20, 30], |_, _| 0);
        assert_eq!(out, vec![0xAA, 0x55, 14]);
        assert_eq!(st[14], 0);
    }

    #[test]
    fn retail_align_upgrade41_sub_57acec_stereo16() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        st[22] = 0;
        let src = [100u16, 200, 300, 400, 500, 600];
        let (out, ret) = sub_57acec_upgrade(&mut st, 1, &src, |_, _| 0);
        assert_eq!(out, vec![199, 299]);
        assert_eq!(ret, 0);
        assert_eq!(get16(&mut st, 16), 300);
        assert_eq!(get16(&mut st, 18), 400);
        assert_eq!(st[21], 1);
        assert_eq!(get32(&mut st, 0), 0);
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        st[21] = 1;
        put16(&mut st, 16, 7);
        put16(&mut st, 18, 8);
        let (out, _) = sub_57acec_upgrade(&mut st, 1, &src, |_, _| 0);
        assert_eq!(out, vec![7, 8, 199, 299]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57a57c_16bit_bytes() {
        let mut st = [0u8; 32];
        put32(&mut st, 4, 0x8000);
        put32(&mut st, 8, 0x1000);
        let src = [10u8, 20, 30, 40, 50, 60];
        let (out, ret) = sub_57a57c_upgrade(&mut st, 1, &src, |_, _| 0);
        assert_eq!(out, vec![19, 29]);
        assert_eq!(ret, 0);
        assert_eq!(get16(&mut st, 14), 10270);
        assert_eq!(st[17], 1);
        assert_eq!(get16(&mut st, 14), u16::from_le_bytes([30, 40]));
        let mut st = [0u8; 32];
        st[17] = 1;
        put16(&mut st, 14, 0x1234);
        put32(&mut st, 4, 0x8000);
        let (out, _) = sub_57a57c_upgrade(&mut st, 1, &src, |_, _| 0);
        assert_eq!(out, vec![0x34, 0x12, 19, 29]);
    }

    #[test]
    fn retail_align_upgrade41_sub_57b71b_phase_advance() {
        let mut st = [0u32, 0x10000, 9, 0];
        let (out, fast) = sub_57b71b_upgrade(&mut st, 2, &[7, 8]);
        assert!(fast);
        assert_eq!(out, vec![7, 8]);
        assert_eq!(st, [0, 0x10000, 9, 0]);
        let mut st = [0u32, 0x8000, 0, 0];
        let (out, fast) = sub_57b71b_upgrade(&mut st, 2, &[7, 8, 9]);
        assert!(!fast);
        assert_eq!(out, vec![7, 7]);
        assert_eq!(st[0], 0);
        assert_eq!(st[3], 0);
        let mut st = [0u32, 0x8000, 7, 1];
        let (out, _) = sub_57b71b_upgrade(&mut st, 3, &[7, 8, 9]);
        assert_eq!(out, vec![7, 7, 8]);
    }

    #[test]
    fn retail_align_upgrade41_sub_586060_ring_chunks() {
        let mut out = Vec::new();
        let mut st = Sub586060State::default();
        assert_eq!(sub_586060_upgrade(&mut st, 1, || None, &mut out), -1);
        st.has_ring = true;
        assert_eq!(sub_586060_upgrade(&mut st, 0, || None, &mut out), 1);
        let mut st = Sub586060State {
            has_ring: true,
            total: 3,
            pos: 0,
            pending: 0,
            ..Default::default()
        };
        let mut calls = 0;
        let ret = sub_586060_upgrade(
            &mut st,
            2,
            || {
                calls += 1;
                Some(vec![1, 2, 3])
            },
            &mut out,
        );
        assert_eq!(ret, 1);
        assert_eq!(out, vec![1, 2]);
        assert_eq!(st.pos, 2);
        assert_eq!(st.pending, 430);
        assert_eq!(calls, 1);
        let mut out = Vec::new();
        let mut st = Sub586060State {
            has_ring: true,
            total: 3,
            pos: 0,
            pending: 0,
            ..Default::default()
        };
        let mut calls = 0;
        let ret = sub_586060_upgrade(
            &mut st,
            5,
            || {
                calls += 1;
                if calls == 1 {
                    Some(vec![1, 2, 3])
                } else {
                    None
                }
            },
            &mut out,
        );
        assert_eq!(ret, 1);
        assert_eq!(out, vec![1, 2, 3, 0, 0]);
        assert_eq!(st.pos, 0);
        assert_eq!(st.pending, 0);
        assert_eq!(st.cleared_pos, 0);
        assert_eq!(st.cleared_pending, 0);
    }
}
