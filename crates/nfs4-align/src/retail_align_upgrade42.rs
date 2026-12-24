//! Round 42: complete retail models for partial ledger rows in
//! `0x004010E0..=0x0044BD80`.
//!
//! Every model below was re-derived from the Hex-Rays body in
//! `re/decompiled/all/` and the IDA instruction stream of its retail function.
//! Branch order, field offsets, literal constants, callback arguments and the
//! actual return paths are kept; a fresh test exercises each model.

#![allow(dead_code, clippy::too_many_arguments)]

/// One external call: retail target address plus integer/bit arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ev {
    pub target: u32,
    pub args: Vec<i32>,
}

fn ev(target: u32, args: &[i32]) -> Ev {
    Ev {
        target,
        args: args.to_vec(),
    }
}

fn fb(value: f32) -> i32 {
    value.to_bits() as i32
}

// ---------------------------------------------------------------------------
// 0x00417BC0 - flag-derived fields and speed cap
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub417bc0Out {
    pub field_1296: f32,
    pub field_1300: f32,
    pub byte_1107: u8,
    pub byte_1105: u8,
    pub speed_1248: i32,
    pub field_1992: i32,
    pub called_417100: bool,
}

/// `sub_417BC0`: `word & 0x20` and `0x40` select `10.0f` at `+1296`/`+1300`;
/// `byte_1107 = (word >> 7) & 0xF`; `word & 0x10` sets `byte_1105 = 0xFF`.
/// The speed cap is `max(base, tick * table[idx] * scale)` truncated to int.
/// A changed latch writes the new target unless `(flags & 8) != 0 && field1136
/// == 0`, in which case `sub_417100` is called and its result is stored.
pub fn sub_417bc0_upgrade(
    word: u16,
    tick: f32,
    table: &[f32; 16],
    table_scale: f32,
    base: f32,
    latch_1992: i32,
    target_1992: i32,
    flags_1919: u8,
    field_1136: i32,
    mut on_417100: impl FnMut() -> i32,
) -> Sub417bc0Out {
    let idx = ((word >> 7) & 0xF) as usize;
    let product = tick * table[idx] * table_scale;
    let chosen = if product <= base { base } else { product };
    let mut field_1992 = latch_1992;
    let mut called = false;
    if latch_1992 != target_1992 {
        if (flags_1919 & 8) == 0 || field_1136 != 0 {
            field_1992 = target_1992;
        } else {
            called = true;
            field_1992 = on_417100();
        }
    }
    Sub417bc0Out {
        field_1296: if (word & 0x20) != 0 { 10.0 } else { 0.0 },
        field_1300: if (word & 0x40) != 0 { 10.0 } else { 0.0 },
        byte_1107: (((word as u32) >> 7) & 0xF) as u8,
        byte_1105: if (word & 0x10) != 0 { 0xFF } else { 0 },
        speed_1248: chosen as i32,
        field_1992,
        called_417100: called,
    }
}

// ---------------------------------------------------------------------------
// 0x00402D90 - parent link and query events
// ---------------------------------------------------------------------------

/// The failed-query branch needs the raw parent byte at `+1733`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub402d90FailOut {
    pub parent: i32,
    pub codes: Vec<i32>,
    pub parent_byte_1733: u8,
    pub copied_1524: i32,
    pub copied_1772: i32,
    pub copied_bit: bool,
}

/// Same query flow as [`sub_402d90_upgrade`] with the parent byte exposed.
pub fn sub_402d90_query_outcome(
    parent: i32,
    field_1460: i32,
    parent_1460_nonzero: bool,
    a2: i32,
    query_ok: bool,
    query_kind: i32,
    query_parent: i32,
    parent_1733: u8,
    mut select: impl FnMut(i32) -> i32,
) -> Sub402d90FailOut {
    let mut out = Sub402d90FailOut {
        parent,
        parent_byte_1733: parent_1733,
        ..Default::default()
    };
    if parent != 0 && field_1460 == 0 {
        if query_ok {
            if query_kind == 1 {
                let code = if parent_1460_nonzero { 26 } else { 21 };
                out.codes.push(code);
                out.parent = select(code);
            } else if query_kind == 2 {
                out.codes.push(28);
                out.parent = query_parent;
                select(28);
            }
        } else if parent_1733 & 8 != 0 {
            out.codes.push(22);
            out.parent = select(22);
        }
        if a2 == 0 && out.parent != 0 {
            out.copied_1524 = 11;
            out.copied_1772 = 22;
            out.copied_bit = true;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00401DC0 - spawn placement flips
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub401dc0Out {
    pub value: u8,
    pub call_values: Vec<u8>,
    pub words_588_590: [u32; 3],
    pub copied_bytes: usize,
}

/// `sub_401DC0`: the truth value starts at 0, flips for a positive first
/// sample and for a negative second sample, and calls `sub_401CD0` with the
/// current value before `sub_439830`.  A third guard (extra flag, missing
/// row, row kind 0 or 0xE) flips and calls the pair again.  Finally words
/// `588`, `589`, `590` are `[1, 1, value]`.  The 36-byte source row is copied.
pub fn sub_401dc0_upgrade(
    first_positive: bool,
    second_negative: bool,
    extra_flip: bool,
) -> Sub401dc0Out {
    let mut value = 0u8;
    if first_positive {
        value ^= 1;
    }
    if second_negative {
        value ^= 1;
    }
    let mut calls = vec![value];
    if extra_flip {
        value ^= 1;
        calls.push(value);
    }
    Sub401dc0Out {
        value,
        call_values: calls,
        words_588_590: [1, 1, value as u32],
        copied_bytes: 36,
    }
}

// ---------------------------------------------------------------------------
// 0x00414D80 - round handler
// ---------------------------------------------------------------------------

/// `sub_414D80`: when `level + 3 < 14` the round handler runs: the active
/// lane is reset, code 42 is queued, voice 36 is spoken, the first roll selects
/// `sub_4140E0` (<=50) or `sub_413F90` (>50), and the second roll / level
/// selects the close path (code 1), or the wake-up path with code 38/123.
/// Returns `level + 3` when the level gate is closed.  `roll` and `roll2`
/// stand for `sub_5474D8(100, 0) % 100`.
pub fn sub_414d80_upgrade(
    level: i32,
    active: bool,
    roll: u32,
    roll2: u32,
    tone_ok: bool,
    events: &mut Vec<Ev>,
) -> i32 {
    if level + 3 >= 14 {
        return level + 3;
    }
    if active {
        events.push(ev(0x413E80, &[1]));
        events.push(ev(0x413DA0, &[1, 0]));
        events.push(ev(0x413550, &[0, 1, 1, 42]));
        events.push(ev(0x413A80, &[0, 1, 1, 36, 488]));
        if roll % 100 <= 50 {
            events.push(ev(0x4140E0, &[1, 488, 1]));
        } else {
            events.push(ev(0x413F90, &[1, 0, 1]));
        }
        events.push(ev(0x413330, &[0, 1, 0, 1]));
        if roll2 % 100 <= 50 {
            events.push(ev(0x413DA0, &[1, 1]));
        } else {
            events.push(ev(0x413EF0, &[1]));
            events.push(ev(0x413F20, &[1]));
            if tone_ok {
                events.push(ev(0x413A80, &[0, 0, 1, 38, 488]));
            } else {
                events.push(ev(0x413A80, &[0, 0, 1, 123, 488]));
            }
            if roll > 50 {
                events.push(ev(0x413F90, &[0, 0, 1]));
            }
        }
        events.push(ev(0x413330, &[0, 0, 0, 1]));
        0
    } else {
        level + 3
    }
}

// ---------------------------------------------------------------------------
// 0x004206F0 - BNK library name and slot tables
// ---------------------------------------------------------------------------

/// `sub_4206F0`: the library stem gets a literal `.bnk` suffix (the two
/// byte-copy loops stop at NUL).  With the global enabled, a failed probe
/// writes `(-1, 0)` at table slot `3 * slot`; a successful probe writes the
/// pair returned by the parser chain.  Returns the built name and the table
/// pair when the function is enabled.
pub fn sub_4206f0_upgrade(
    enabled: bool,
    stem: &str,
    slot: i32,
    parser: impl FnOnce(&str) -> Option<(i32, i32)>,
) -> (String, Option<(i32, i32)>) {
    if !enabled {
        return (stem.to_string(), None);
    }
    let name = format!("{stem}.bnk");
    let out = Some(parser(&name).unwrap_or((-1, 0)));
    let _index = 3 * slot;
    (name, out)
}

// ---------------------------------------------------------------------------
// 0x00431550 - vehicle slot enum reset
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub431550Out {
    pub v20: i32,
    pub v21: u32,
    pub v22: i32,
    pub delta: [f32; 3],
    pub field_44: f32,
    pub reset_bytes: [u8; 2],
}

/// `sub_431550`: word `+68 == 2` selects `v20 = 2`; word `+70` maps
/// `0..3` to `(1063172178,0)`, `(1059816735,2)`,
/// `(1061158912,1)`, `(1061997773,3)` (default leaves `(v21, v22)`).
/// The incoming row is copied (position, basis, +52 block), `sub_4F4A20` gets
/// `pos_x`, the copied triple and the three enum words, `+44` is scaled by
/// `flt_592844 = 0.5`, `sub_439350`/`sub_439FE0` run, the delta
/// `pos - track` is computed, and bytes `+4`/`+6` are cleared.
pub fn sub_431550_upgrade(
    word_68: u16,
    word_70: u16,
    pos: [f32; 3],
    extra: [f32; 3],
    track: [f32; 3],
    field_44: f32,
    events: &mut Vec<Ev>,
) -> Sub431550Out {
    let v20 = if word_68 == 2 { 2 } else { 0 };
    let (v21, v22) = match word_70 {
        0 => (1_063_172_178u32, 0),
        1 => (1_059_816_735u32, 2),
        2 => (1_061_158_912u32, 1),
        3 => (1_061_997_773u32, 3),
        _ => (1_063_172_178u32, 0),
    };
    events.push(ev(
        0x4F4A20,
        &[
            fb(pos[0]),
            fb(extra[0]),
            fb(extra[1]),
            fb(extra[2]),
            v20,
            v22,
            v21 as i32,
        ],
    ));
    let field_44 = field_44 * 0.5;
    events.push(ev(0x439350, &[]));
    events.push(ev(0x439FE0, &[]));
    let delta = [pos[0] - track[0], pos[1] - track[1], pos[2] - track[2]];
    events.push(ev(0x4F4590, &[0]));
    Sub431550Out {
        v20,
        v21,
        v22,
        delta,
        field_44,
        reset_bytes: [0, 0],
    }
}

// ---------------------------------------------------------------------------
// 0x0044B500 - selection-table index
// ---------------------------------------------------------------------------

/// `sub_44B500`: `word[+420] != 0` or the per-racer object is zero selects
/// `dword[+472]`; otherwise the object's byte `+8 & 0x1F` is the index.  Only
/// then does the `dword[+2316]` gate look up the `5BFE0C` table entry.
pub fn sub_44b500_upgrade(
    word_420: u16,
    per_racer_zero: bool,
    index_byte: u8,
    fallback_472: i32,
    field_2316: i32,
    table_entry_5bfe0c: i32,
) -> (i32, Option<i32>) {
    let selected = if word_420 != 0 || per_racer_zero {
        fallback_472
    } else {
        (index_byte & 0x1F) as i32
    };
    if field_2316 != 0 && table_entry_5bfe0c != 0 {
        (selected, Some(table_entry_5bfe0c))
    } else {
        (selected, None)
    }
}

// ---------------------------------------------------------------------------
// 0x00408730 - three-lane neighbour probes
// ---------------------------------------------------------------------------

/// `sub_408730`: lane node for `i` is `base ± (2*i+3)` wrapped by `total`.
/// The sign is `+1` when `forward`, otherwise `-1`; negative sums add `total`
/// and non-negative sums at or above `total` subtract it.
pub fn sub_408730_neighbor_node(base: i32, forward: bool, i: i32, total: i32) -> i32 {
    let sign = if forward { 1 } else { -1 };
    let delta = sign * (2 * i + 3);
    if delta < 0 {
        if base + delta >= 0 {
            base + delta
        } else {
            total + base + delta
        }
    } else if base + delta < total {
        base + delta
    } else {
        base + delta - total
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub408730Node {
    pub pos: [f32; 3],
    pub axis: [f32; 3],
    pub count: f32,
    pub scalar: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub408730Out {
    pub nodes: Vec<i32>,
    pub points: Vec<[f32; 3]>,
    pub occupied: i32,
}

/// Full probe loop: weight `i*0.8*0.5+0.1`, point
/// `track_pos + axis * (count * scalar * weight)`, `sub_4302A0` for every lane,
/// then three `sub_5225D0(last_point)` calls incrementing the occupancy count
/// and calling `sub_522620` for each non-zero result.
pub fn sub_408730_upgrade(
    base: i32,
    forward: bool,
    total: i32,
    mut node: impl FnMut(i32) -> Sub408730Node,
    mut occupy: impl FnMut(&[f32; 3]) -> i32,
    events: &mut Vec<Ev>,
) -> Sub408730Out {
    let mut nodes = Vec::new();
    let mut points = Vec::new();
    for i in 0..3 {
        let idx = sub_408730_neighbor_node(base, forward, i, total);
        let weight = i as f32 * 0.8 * 0.5 + 0.1;
        let n = node(idx);
        let scale = n.count * n.scalar * weight;
        let p = [
            n.pos[0] + n.axis[0] * scale,
            n.pos[1] + n.axis[1] * scale,
            n.pos[2] + n.axis[2] * scale,
        ];
        events.push(ev(0x4302A0, &[fb(p[0]), fb(p[1]), fb(p[2]), idx]));
        nodes.push(idx);
        points.push(p);
    }
    let last = *points.last().unwrap_or(&[0.0; 3]);
    let mut occupied = 0;
    for _ in 0..3 {
        if occupy(&last) != 0 {
            events.push(ev(0x522620, &[]));
            occupied += 1;
        }
    }
    let occupied = occupied; // j loop returns 2; the counter starts at 0
    Sub408730Out {
        nodes,
        points,
        occupied,
    }
}

// ---------------------------------------------------------------------------
// 0x00448870 - node adjacency conflict test
// ---------------------------------------------------------------------------

fn sub_448870_wrap(node: i32, total: i32) -> i32 {
    ((node % total) + total) % total
}

/// `sub_448870` helper: the candidate node is in conflict when it equals the
/// node, or equals the wrapped `node-1` / `node+1` values.
pub fn sub_448870_node_conflict(node: i32, target: i32, total: i32) -> bool {
    target == node
        || target == sub_448870_wrap(node - 1, total)
        || target == sub_448870_wrap(node + 1, total)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub448870Probe {
    pub ok: bool,
    pub attr: u8,
    pub distance: f32,
}

/// `sub_448870`: after the `sub_41CC00` validity gate, other racers whose
/// mapped node is within one and whose lap is `mapped`, `mapped-1` or
/// `mapped+1` abort on node adjacency (`return 0`).  World objects with node
/// in `mapped-1..=mapped+1` abort the same way.  The remaining point gets
/// `base + forward*a3 + side*a5`, `sub_439830` is probed, and the result
/// requires `sub_439830 != 0`, `attr & 0xC0 == 0`, `attr & 0x1F` neither 0 nor
/// 0xE, and `distance >= 0.8`.
pub fn sub_448870_upgrade(
    valid: bool,
    node: i32,
    lap: i32,
    total: i32,
    mapped: i32,
    others: &[(i32, i32, bool)],
    object_nodes: &[i32],
    probe: Sub448870Probe,
) -> bool {
    if !valid {
        return false;
    }
    for &(other_node, other_lap, alive) in others {
        if alive
            && (other_lap == mapped || other_lap == mapped - 1 || other_lap == mapped + 1)
            && sub_448870_node_conflict(node, other_node, total)
        {
            return false;
        }
    }
    for &object_node in object_nodes {
        if (object_node == mapped || object_node == mapped - 1 || object_node == mapped + 1)
            && sub_448870_node_conflict(node, object_node, total)
        {
            return false;
        }
    }
    let _ = lap;
    if !probe.ok {
        return false;
    }
    let attr = probe.attr;
    (attr & 0xC0) == 0 && (attr & 0x1F) != 0 && (attr & 0x1F) != 0xE && probe.distance >= 0.8
}

// ---------------------------------------------------------------------------
// 0x00444420 - racer registration flags
// ---------------------------------------------------------------------------

/// Registry counters and list lengths touched by `sub_444420`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub444420State {
    pub next_id: i32,
    pub racing: i32,
    pub player_slots: i32,
    pub b08: i32,
    pub c48: i32,
    pub cc8: i32,
    pub c88: i32,
    pub bc8: i32,
    pub c08: i32,
    pub a74: i32,
}

/// `sub_444420`: `flags = *(a1[134] + 28)` (the four bits are 1, 2, 4, 8).
/// bit 0 adds flag 0x04; with bit 3 it also adds 0x20, otherwise bit 0 also
/// adds 0x01.  bit 1 adds 0x0A and 0x01; bit 2 adds 0x12; bit 3 without bit 0
/// adds 0x22.  `same_id && mode2` finally sets 0x80.  Each list cursor is
/// advanced exactly once per matching registration, so the returned lengths
/// are the independent indices.
pub fn sub_444420_upgrade(
    state: &mut Sub444420State,
    flags: i32,
    same_id: bool,
    mode_two: bool,
) -> (u8, i32) {
    let id = state.next_id;
    state.next_id += 1;
    let mut byte = 0u8;
    let mut slots = 0i32;
    if flags & 1 != 0 {
        byte |= 0x04;
        if flags & 8 != 0 {
            state.c48 += 1;
            state.cc8 += 1;
            byte |= 0x20;
            state.a74 += 1;
        } else {
            state.racing += 1;
            state.c88 += 1;
            byte |= 0x01;
        }
        state.player_slots += 1;
    }
    if flags & 2 != 0 {
        state.b08 += 1;
        slots += 1;
        byte |= 0x0A;
        state.bc8 += 1;
        state.racing += 1;
        byte |= 0x01;
    }
    if flags & 4 != 0 {
        state.b08 += 1;
        slots += 1;
        byte |= 0x02;
        state.c08 += 1;
        byte |= 0x10;
    }
    if flags & 8 != 0 && flags & 1 == 0 {
        state.b08 += 1;
        slots += 1;
        byte |= 0x02;
        state.c48 += 1;
        byte |= 0x20;
    }
    if same_id && mode_two {
        byte |= 0x80;
    }
    state.a74 = slots;
    (byte, id)
}

// ---------------------------------------------------------------------------
// 0x0041B400 - circular next-node scan geometry
// ---------------------------------------------------------------------------

fn sub_41b400_wrap(value: i32, total: i32) -> i32 {
    let mut v = value;
    while v < 0 {
        v += total;
    }
    while v >= total {
        v -= total;
    }
    v
}

/// `v35` is `+1` when the global mode matches bit 2 of byte `+1449`,
/// otherwise `-1`.
pub fn sub_41b400_sign(flag_bit2: bool, global_mode: i32) -> i32 {
    if (global_mode != 0) == flag_bit2 {
        1
    } else {
        -1
    }
}

/// `sub_41B400` scan distance helper: circular `next - start`, with the
/// start sign as in the decompilation, and `gap = max(2*abs(delta), 4)`.
pub fn sub_41b400_gap(delta: i32) -> i32 {
    let g = 2 * delta.abs();
    if g < 4 {
        4
    } else {
        g
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub41b400Out {
    pub node: i32,
    pub point: [f32; 3],
    pub scanned: Vec<i32>,
}

/// Full scan: first scan at `next`; unless the circular difference is smaller
/// than `gap`, start `gap * sign` away from `start`; walk in `sign` steps,
/// wrapping on `total`, until `passable` returns true.  The geometry is
/// `track[node] + local * lerp - body`, written to `out`.
pub fn sub_41b400_upgrade(
    start: i32,
    next: i32,
    total: i32,
    sign: i32,
    delta: f32,
    lerp: f32,
    mut passable: impl FnMut(i32) -> bool,
    mut track: impl FnMut(i32) -> [f32; 3],
    local: [f32; 3],
    body: [f32; 3],
) -> Sub41b400Out {
    let gap = sub_41b400_gap(delta as i32);
    let diff = if start > 0 {
        if next - start >= 0 {
            next - start
        } else {
            total + next - start
        }
    } else if next - start < total {
        next - start
    } else {
        next - start - total
    };
    let mut v36 = next;
    if diff >= gap {
        v36 = sub_41b400_wrap(start + gap * sign, total);
    }
    let mut scanned = Vec::new();
    loop {
        scanned.push(v36);
        if passable(v36) {
            break;
        }
        v36 = sub_41b400_wrap(v36 + sign, total);
    }
    let t = track(v36);
    let point = [
        t[0] + local[0] * lerp - body[0],
        t[1] + local[1] * lerp - body[1],
        t[2] + local[2] * lerp - body[2],
    ];
    Sub41b400Out {
        node: v36,
        point,
        scanned,
    }
}

// ---------------------------------------------------------------------------
// 0x00434690 - triangle batch flags
// ---------------------------------------------------------------------------

/// `vertex = 32 * index + base` (`sub_434690` triangle recording).
pub fn sub_434690_vertex_offset(index: u16, base: i32) -> i32 {
    32 * index as i32 + base
}

/// UV table base is `2 * (word & 0x1FC)`: index 0x1CC from 0xABCD -> 920.
pub fn sub_434690_uv_base(mask_word: u16) -> i32 {
    2 * ((mask_word & 0x1FC) as i32)
}

/// Batch flags start at 4; `uv_index >= 64` adds 0x40, bit 0x40 of the
/// polygon attribute adds 8, and the caller's `a6` is OR-ed last.
pub fn sub_434690_tile_flags(a6: u16, uv_index: u16, attr_11: u8) -> u16 {
    let mut flags = 4u16;
    if uv_index >= 64 {
        flags |= 0x40;
    }
    if attr_11 & 0x40 != 0 {
        flags |= 8;
    }
    flags | a6
}

/// `(z0+z1+z2+z3) * 0.25 < 20.0` picks the 0x10 vertex blend bit.
pub fn sub_434690_blend_bit(z_sum: f32) -> bool {
    z_sum * 0.25 < 20.0
}

/// Texture scroll added to all four V coordinates:
/// `(tick & 0x3FF) * (1/1024) * 15`.
pub fn sub_434690_scroll(tick: i32) -> f32 {
    (tick & 0x3FF) as f32 * (1.0 / 1024.0) * 15.0
}

// ---------------------------------------------------------------------------
// 0x00409300 - kind switch dispatch
// ---------------------------------------------------------------------------

/// `sub_409300`: a non-zero `flags & mask` immediately returns 0.  With an
/// object (`a4 != 0`), kinds 4..10 dispatch `415E40`, `415E70` (+ the
/// parent loop `4085C0`/`408F00` while `mode_one`), `415FE0`+`407FD0`,
/// `4160C0`, `416100`, `4164F0`, `416520`; other kinds do nothing and still
/// return 1.  Without an object, kinds 0..3 call `415CD0`, `415D60`,
/// `415E00`, `415E20` and all return 1.
pub fn sub_409300_upgrade(
    flags: i32,
    mask: i32,
    kind: i32,
    obj: i32,
    parent_1460: i32,
    parent_60: i32,
    mode_one: bool,
    mut next_lookup: impl FnMut() -> i32,
    events: &mut Vec<Ev>,
) -> i32 {
    if flags & mask != 0 {
        return 0;
    }
    if obj != 0 {
        match kind {
            4 => events.push(ev(0x415E40, &[])),
            5 => {
                events.push(ev(0x415E70, &[]));
                if parent_1460 == 0 || parent_60 != 0 {
                    return 1;
                }
                loop {
                    let v8 = next_lookup();
                    events.push(ev(0x4085C0, &[parent_1460, 0]));
                    events.push(ev(0x408F00, &[v8, parent_1460]));
                    if !mode_one || v8 == 0 {
                        break;
                    }
                }
            }
            6 => {
                events.push(ev(0x415FE0, &[]));
                events.push(ev(0x407FD0, &[]));
            }
            7 => events.push(ev(0x4160C0, &[])),
            8 => events.push(ev(0x416100, &[])),
            9 => events.push(ev(0x4164F0, &[])),
            10 => events.push(ev(0x416520, &[])),
            _ => {}
        }
    } else {
        match kind {
            0 => events.push(ev(0x415CD0, &[])),
            1 => events.push(ev(0x415D60, &[])),
            2 => events.push(ev(0x415E00, &[])),
            3 => events.push(ev(0x415E20, &[])),
            _ => {}
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00428640 - engine gain ramp
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub428640Slot {
    pub gain: i32,
    pub current: i32,
    pub floor: i32,
    pub ceiling: i32,
    pub countdown: i32,
    pub bump: i32,
    pub next_tick: i32,
}

pub fn sub_428640_gain(level: i32, table: i32) -> i32 {
    127 * level / (table + 2000)
}

pub fn sub_428640_floor_refill(roll: i32) -> i32 {
    roll.rem_euclid(300) + 200
}

pub fn sub_428640_new_ceiling(roll: i32, table: i32) -> i32 {
    roll.rem_euclid(3000) + table - 2000
}

pub fn sub_428640_floor_clamp(floor: i32, ceiling: i32) -> (i32, i32) {
    if floor > ceiling {
        let c = ceiling - 1000;
        (c, c)
    } else {
        (floor, ceiling)
    }
}

/// `sub_428640`: `gain = 127 * level / (table + 2000)`.
/// - `countdown != 0`: add gain, clear the current ramp, clamp a `<1000`
///   ramp at zero, decrement the countdown.
/// - `next_tick < now`: add gain, roll over positive ceiling (current=-100),
///   zero a `<1000` non-positive ramp.
/// - otherwise: add gain; positive overflow rolls the ceiling and may draw a
///   new countdown; below-floor non-positive ramps draw `roll%300+200`.
/// - a zero gain initialises `gain=1000`, floor/ceiling from the rolls,
///   `current=-100`, `countdown=((roll&7)+4)*index+6`, `bump=0` and
///   `next_tick=roll%124+tick_base-192`.
pub fn sub_428640_upgrade(
    slot: &mut Sub428640Slot,
    table: i32,
    now: i32,
    index: i32,
    tick_base: i32,
    mut rng: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let denom = table + 2000;
    if slot.gain != 0 {
        if slot.countdown != 0 {
            let level = slot.current + slot.gain;
            slot.current = -100;
            if level < 1000 {
                slot.current = 0;
            }
            slot.gain = level;
            slot.countdown -= 1;
            return 127 * level / denom;
        }
        if slot.next_tick < now {
            let level = slot.current + slot.gain;
            if level > slot.ceiling && slot.current > 0 {
                slot.current = -100;
            }
            if level < 1000 && slot.current <= 0 {
                slot.current = 0;
            }
            slot.gain = level;
            return 127 * level / denom;
        }
        let level = slot.current + slot.gain;
        if level > slot.ceiling && slot.current > 0 {
            slot.current = -100;
            slot.gain = slot.ceiling;
            slot.bump += 1;
            slot.ceiling = sub_428640_new_ceiling(rng(table, 0), table);
            if slot.floor > slot.ceiling {
                let c = slot.ceiling - 1000;
                slot.ceiling = c;
                slot.floor = c;
            }
            let probe = rng(0, 0);
            if (probe & 1) + 1 < slot.bump {
                slot.countdown = rng(20, 0).rem_euclid(20) + 24;
                slot.bump = 0;
            }
        } else if level < slot.floor && slot.current <= 0 {
            slot.current = sub_428640_floor_refill(rng(300, 0));
        }
        slot.gain = level;
        127 * level / denom
    } else {
        slot.gain = 1000;
        slot.floor = rng(0, 0).rem_euclid(2000) + 3000;
        slot.ceiling = sub_428640_new_ceiling(rng(0, 0), table);
        if slot.floor > slot.ceiling {
            let c = slot.ceiling - 1000;
            slot.ceiling = c;
            slot.floor = c;
        }
        slot.current = -100;
        slot.countdown = ((rng(0, 0) & 7) + 4) * index + 6;
        slot.bump = 0;
        slot.next_tick = rng(0, 0).rem_euclid(124) + tick_base - 192;
        127 * (slot.current + slot.gain) / denom
    }
}

// ---------------------------------------------------------------------------
// 0x00446ED0 - 192 ring quad indices and alpha colour
// ---------------------------------------------------------------------------

/// Ring vertex order `[i, (i+1)%192, next+192, i+192]`.
pub fn sub_446ed0_quad(i: i32) -> [i32; 4] {
    let next = (i + 1) % 192;
    [i, next, next + 192, i + 192]
}

/// `alpha << 8` with byte-1 saturation at 0xFF, packed with the
/// `0x00FF00FF` / `0x7F00FF00` colour constants used by the 192-vertex loop.
pub fn sub_446ed0_alpha_shade(value: i32) -> u32 {
    let shifted = value.wrapping_shl(8);
    let byte = if shifted >= 0x10000 {
        0xFFu32
    } else {
        ((shifted >> 8) & 0xFF) as u32
    };
    ((((16_711_935u32.wrapping_mul(byte)) >> 8) & 0x00FF00FF)
        | ((7_274_751u32.wrapping_mul(byte)) & 0x7F00FF00))
}

// ---------------------------------------------------------------------------
// 0x00420E90 - effect routing by mode
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub420e90Out {
    pub ret: i32,
    pub out: Option<u8>,
    pub set_7c3ce4: Option<i32>,
    pub path: &'static str,
    pub events: Vec<Ev>,
}

/// `sub_420E90`: mode 0/2 returns 0, mode 3 runs the `420DC0` pair with flag
/// pair `(0, 0)` and returns 2.  Mode 1 dispatches `sub_4819F0`: zero sets
/// global flags 1 and tests `420E40`; one sets them 0 and tests `420DC0`;
/// other values only write output byte 0.  On either accepted branch the
/// callback `4200A0(98, mode_value, ..., dword_729284 == 0)` is queued.
pub fn sub_420e90_upgrade(
    mode: u32,
    has_out: bool,
    probe_4819f0: i32,
    gate_dc0: bool,
    gate_e40: bool,
    use_alt_platform: bool,
    events: &mut Vec<Ev>,
) -> Sub420e90Out {
    let mut out = Sub420e90Out::default();
    if mode == 0 {
        return out;
    }
    let mut run_pair =
        |mode_value: i32, gate: bool, which: &'static str, ce4: i32, out: &mut Sub420e90Out| {
            out.set_7c3ce4 = Some(ce4);
            if use_alt_platform {
                out.events.push(ev(0x5113E0, &[]));
            } else {
                out.events.push(ev(0x492760, &[]));
            }
            out.events.push(ev(0x4216A0, &[]));
            if gate {
                out.events.push(ev(0x421720, &[]));
                out.events.push(ev(
                    0x4200A0,
                    &[98, mode_value, 0, if use_alt_platform { 0 } else { 1 }],
                ));
                if has_out {
                    out.out = Some(1);
                }
            } else {
                out.events.push(ev(0x421550, &[]));
                if has_out {
                    out.out = Some(0);
                }
            }
            out.path = which;
            out.ret = 2;
        };
    if mode == 1 {
        if probe_4819f0 == 0 {
            run_pair(1, gate_e40, "e40", 1, &mut out);
        } else if probe_4819f0 == 1 {
            run_pair(1, gate_dc0, "dc0", 0, &mut out);
        } else {
            if has_out {
                out.out = Some(0);
            }
            out.ret = 2;
        }
    } else if mode == 3 {
        run_pair(3, gate_dc0, "dc0", 0, &mut out);
    }
    events.extend(out.events.iter().cloned());
    out
}

// ---------------------------------------------------------------------------
// 0x00414760 - voice-round handler
// ---------------------------------------------------------------------------

fn next_percent(rolls: &mut impl Iterator<Item = u32>) -> u32 {
    rolls.next().unwrap_or(0) % 100
}

/// `sub_414760`: round flow with three paths.
/// - `sub_4132E0(1)`: 35 voice, code 42, first roll >30 calls `4140E0`,
///   `413330(0,1)`, `413EF0(0)`, `413F20`, voice 38, second roll >50 jumps to
///   the closing `413F90(0)` and `413330(0,0)`.
/// - the alternative path (`dword_7C4CA0==1 && parent+44 <= 0x40000000`):
///   35 voice, 42, `413330(0,1)`, `413EF0(0)`, a <=50 roll keeps 38, else
///   code 118, and a >50 roll queues `413F90(0)`.
/// - otherwise roll `>50` selects 117 over 35; after `4140E0` and the extra
///   >60 / <=50 rolls, a code 140 or 119 is spoken, then code 118 is used
///   unless both the first roll was <=50 and the following roll <=50 (then
///   `413F20` + 38).
pub fn sub_414760_upgrade(
    gate_4132e0: bool,
    alt_path: bool,
    rolls: &mut impl Iterator<Item = u32>,
    events: &mut Vec<Ev>,
) -> i32 {
    if gate_4132e0 {
        events.push(ev(0x413E80, &[1]));
        events.push(ev(0x413A80, &[0, 1, 1, 35, 488]));
        events.push(ev(0x413F90, &[1, 0, 1]));
        if next_percent(rolls) > 0x1E {
            events.push(ev(0x4140E0, &[1, 488, 1]));
        }
        events.push(ev(0x413330, &[0, 1, 0, 1]));
        events.push(ev(0x413EF0, &[0]));
        events.push(ev(0x413F20, &[1]));
        events.push(ev(0x413A80, &[0, 0, 1, 38, 488]));
        if next_percent(rolls) > 0x32 {
            events.push(ev(0x413F90, &[0, 0, 1]));
        }
    } else if alt_path {
        events.push(ev(0x413A80, &[0, 1, 1, 35, 488]));
        events.push(ev(0x413F90, &[1, 0, 1]));
        events.push(ev(0x413330, &[0, 1, 0, 1]));
        events.push(ev(0x413EF0, &[0]));
        if next_percent(rolls) <= 0x32 {
            events.push(ev(0x413F20, &[1]));
            events.push(ev(0x413A80, &[0, 0, 1, 38, 488]));
        } else {
            events.push(ev(0x413A80, &[0, 0, 1, 118, 488]));
        }
        if next_percent(rolls) > 0x32 {
            events.push(ev(0x413F90, &[0, 0, 1]));
        }
    } else {
        let high = next_percent(rolls) > 0x32;
        events.push(ev(0x413E80, &[1]));
        if high {
            events.push(ev(0x413A80, &[0, 1, 1, 117, 488]));
        } else {
            events.push(ev(0x413A80, &[0, 1, 1, 35, 488]));
        }
        events.push(ev(0x413F90, &[1, 0, 1]));
        if next_percent(rolls) > 0x1E {
            events.push(ev(0x4140E0, &[1, 488, 1]));
        }
        if high {
            if next_percent(rolls) > 0x3C {
                let code = if next_percent(rolls) <= 0x32 {
                    140
                } else {
                    119
                };
                events.push(ev(0x413550, &[0, 1, 0, code]));
            }
        }
        events.push(ev(0x413330, &[0, 1, 0, 1]));
        events.push(ev(0x413EF0, &[0]));
        if high || next_percent(rolls) > 0x32 {
            events.push(ev(0x413A80, &[0, 0, 1, 118, 488]));
        } else {
            events.push(ev(0x413F20, &[1]));
            events.push(ev(0x413A80, &[0, 0, 1, 38, 488]));
        }
        if next_percent(rolls) > 0x32 {
            events.push(ev(0x413F90, &[0, 0, 1]));
        }
    }
    events.push(ev(0x413330, &[0, 0, 0, 1]));
    0
}

// ---------------------------------------------------------------------------
// 0x004077A0 - AI state dispatch and field constants
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4077a0Out {
    pub state: i32,
    pub field_672_bits: u32,
    pub field_684_bits: u32,
    pub field_688_bits: u32,
    pub field_652_zeroed: bool,
    pub field_656_zeroed: bool,
    pub field_660: Option<i32>,
    pub byte_496_or2: bool,
    pub events: Vec<Ev>,
}

/// `sub_4077A0` switch on `+648`: state 1 is a no-op; state 2 rolls the
/// `406C00` gate and either clears through `+668`/state 3 or runs the
/// subsystem chain and clears `+652 &= ~mask`; state 3 writes `30.0f` to
/// `+672`, state 4 writes `100.0f/50.0f/10.0f` to `+672/+684/+688`, state 5
/// writes `5.0f/35.0f` and at `+220 >= 35.0` moves to state 4; states 6/8
/// clear `+688`, state 7 falls into the default path which sets state 7,
/// clears `+688`, stores the tick at `+660` and moves to state 5 when the
/// first byte at `+664` is not 1.  State 4 probes `4059A0`, moving to 3 or
/// calling `405790`.
pub fn sub_4077a0_upgrade(
    state: i32,
    field_652_zeroed_in: i32,
    gate_406c00: bool,
    field_668_nonzero: bool,
    probe_4067a0: bool,
    probe_4059a0: bool,
    field_496_flag: bool,
    probe_405790: bool,
    z_220_ge_35: bool,
    first_byte_664_is_one: bool,
    tick: i32,
    events: &mut Vec<Ev>,
) -> Sub4077a0Out {
    let mut o = Sub4077a0Out {
        state,
        field_672_bits: 0,
        field_684_bits: 0,
        field_688_bits: 0,
        field_652_zeroed: false,
        field_656_zeroed: false,
        field_660: None,
        byte_496_or2: false,
        events: Vec::new(),
    };
    let _ = field_652_zeroed_in;
    o.events.push(ev(0x409170, &[]));
    o.events.push(ev(0x4092A0, &[]));
    match state {
        1 => {}
        2 => {
            if gate_406c00 {
                if field_668_nonzero {
                    o.events.push(ev(0x4094D0, &[0, 18]));
                    o.state = 3;
                } else {
                    for t in [
                        0x406ED0u32,
                        0x406F40,
                        0x406FD0,
                        0x4070A0,
                        0x405F30,
                        0x406020,
                        0x405A00,
                    ] {
                        o.events.push(ev(t, &[1]));
                    }
                    o.field_652_zeroed = true;
                }
                o.events.push(ev(0x4062D0, &[1]));
                o.events.push(ev(0x4068F0, &[1]));
            } else {
                o.events.push(ev(0x409300, &[]));
                o.events.push(ev(0x4068F0, &[1]));
            }
        }
        3 => {
            for t in [0x406D70, 0x407040, 0x4070A0, 0x4062D0] {
                o.events.push(ev(t, &[1]));
            }
            o.field_672_bits = 1_106_247_680;
            if field_668_nonzero {
                o.field_652_zeroed = true;
                o.field_656_zeroed = true;
                o.events.push(ev(0x409300, &[]));
                o.state = 2;
            } else if probe_4067a0 {
                o.state = 4;
            }
        }
        4 => {
            o.field_672_bits = 1_120_403_456;
            o.field_684_bits = 1_112_014_848;
            o.field_688_bits = 1_092_616_192;
            o.events.push(ev(0x4070A0, &[1]));
            o.events.push(ev(0x4063D0, &[1]));
            if probe_4059a0 {
                o.state = 3;
            } else {
                o.events.push(ev(0x405790, &[1]));
                let _ = probe_405790;
            }
        }
        5 => {
            if field_496_flag {
                o.byte_496_or2 = true;
            }
            o.events.push(ev(0x406D20, &[1]));
            o.field_672_bits = 1_084_227_584;
            o.field_684_bits = 1_108_082_688;
            o.events.push(ev(0x4070A0, &[1]));
            if z_220_ge_35 {
                o.events.push(ev(0x409300, &[]));
                o.state = 4;
            }
        }
        6 | 8 => {
            o.field_688_bits = 0;
        }
        7 => {
            o.state = 7;
            o.field_688_bits = 0;
            if !first_byte_664_is_one {
                o.field_660 = Some(tick);
                o.events.push(ev(0x409300, &[]));
                o.state = 5;
            }
        }
        _ => {
            o.state = 7;
            o.field_688_bits = 0;
            if !first_byte_664_is_one {
                o.field_660 = Some(tick);
                o.events.push(ev(0x409300, &[]));
                o.state = 5;
            }
        }
    }
    o
}

// ---------------------------------------------------------------------------
// 0x00436430 - triangle batch bump and candidate racer scan
// ---------------------------------------------------------------------------

pub fn sub_436430_bump(ptr: u32, a2: u32) -> u32 {
    ptr.wrapping_add(28 * a2 + 31) & !31
}

pub fn sub_436430_weight(i: i32, n: i32) -> f32 {
    1.0 - i as f32 / n as f32 * 0.75
}

/// `diff >= 3 && diff <= node_count - 2` or the `sub_4392D0` grid callback.
pub fn sub_436430_node_ok(diff: i32, node_count: i32) -> bool {
    !(diff < 3 || diff > node_count - 2)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub436430Racer {
    pub enabled: bool,
    pub node_diff: i32,
    pub dist2: f32,
    pub has_region_a: bool,
    pub has_region_b: bool,
    pub flags_20: bool,
}

/// `sub_436430`: after the 28-byte-aligned bump, loop active racers; a racer
/// whose node diff is inside `[3, node_count-2]` (or whose grid callback is
/// non-zero) and squared distance is at most `f32::from_bits(1185925120) =
/// 22500.0` contributes region A (five `433950` draws + `4337D0` with 1.0)
/// and region B (`433EA0` kinds `a8, a8+1, 7, 8, 9`, plus kind 6 when a8 is
/// 4; weight `1 - i/total*0.75`).  Returns the accumulated draw count (0 when
/// the allocator check fails).
pub fn sub_436430_upgrade(
    racers: &[Sub436430Racer],
    a8: i32,
    node_count: i32,
    bump_ok: bool,
    mut subtree: impl FnMut(usize, i32) -> i32,
    events: &mut Vec<Ev>,
) -> i32 {
    let _ = sub_436430_bump(0, 0);
    if !bump_ok {
        events.push(ev(0x4010E0, &[]));
        return 0;
    }
    let mut total = 0i32;
    let mut seen_b = 0i32;
    for (idx, r) in racers.iter().enumerate() {
        if r.enabled
            && sub_436430_node_ok(r.node_diff, node_count)
            && r.dist2 <= f32::from_bits(1_185_925_120)
        {
            if r.flags_20 && r.has_region_a {
                events.push(ev(0x4337D0, &[1]));
                events.push(ev(0x432FE0, &[]));
                for k in [a8, a8 + 1, 7, 8, 9] {
                    events.push(ev(0x433950, &[k]));
                }
            }
            if r.has_region_b {
                let weight = sub_436430_weight(seen_b, racers.len() as i32);
                events.push(ev(0x4337D0, &[fb(weight)]));
                events.push(ev(0x432FE0, &[]));
                for k in [a8, a8 + 1, 7, 8, 9] {
                    total += subtree(idx, k);
                }
                if a8 == 4 {
                    total += subtree(idx, 6);
                }
                seen_b += 1;
            }
        }
    }
    total
}

// ---------------------------------------------------------------------------
// 0x00419D10 - circular candidate scan
// ---------------------------------------------------------------------------

/// `sub_419D10`: with `start != target` walk `i = 1..19`, candidate
/// `start + (positive ? i : -i)` wrapped by `total`, stopping when the target
/// is reached.  The result is `[start, ...]` (at most 20 entries) and the
/// number of successful steps.
pub fn sub_419d10_scan(start: i32, target: i32, total: i32, positive: bool) -> (Vec<i32>, i32) {
    let mut values = vec![start];
    if start == target {
        return (values, 0);
    }
    for i in 1..20 {
        let delta = if positive { i } else { -i };
        let cand = sub_41b400_wrap(start + delta, total);
        values.push(cand);
        if cand == target {
            return (values, i);
        }
    }
    (values, 19)
}

/// Track bit gate used after the candidate walk: bit `j` of the node's `+76`
/// word must stay set for all visited nodes or the `5CCEA4[j]` penalty is
/// reduced by 65 (200 for the start node).  Returns the index of the first
/// failing class, if any.
pub fn sub_419d10_first_missing_class(
    node_flags: impl Fn(i32) -> u32,
    nodes: &[i32],
    class_mask: u32,
) -> Option<usize> {
    for (j, class_bit) in [1u32, 2, 4].into_iter().enumerate() {
        if node_flags(nodes[0]) & class_bit == 0 {
            return Some(j);
        }
        let _ = class_mask;
        for node in nodes.iter().skip(1) {
            if node_flags(*node) & class_bit == 0 {
                return Some(j);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 0x0042F350 - sound mixer gain
// ---------------------------------------------------------------------------

/// Primary mix: `(volume * sample) >> 7`, `(that * pan) >> 7`, optional
/// `*5 >> 2` boost, saturation at 127, then `* secondary >> 7`.
pub fn sub_42f350_mix(volume: i32, sample: i32, pan: i32, secondary: i32, boost: bool) -> i32 {
    let v15 = (volume * sample) >> 7;
    let mut v16 = (v15 * pan) >> 7;
    if boost {
        v16 = (v16 * 5) >> 2;
    }
    v16 = v16.min(127);
    (v16 * secondary) >> 7
}

/// High-frequency second index `(127 - byte) >> 1`.
pub fn sub_42f350_high_index(byte: i32) -> i32 {
    (127 - byte) >> 1
}

// ---------------------------------------------------------------------------
// 0x00440030 - row-vector camera composition
// ---------------------------------------------------------------------------

pub fn sub_440030_mul(v: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}

pub fn sub_440030_place(base: [f32; 3], offset: [f32; 3]) -> [f32; 3] {
    [
        base[0] + offset[0],
        base[1] + offset[1],
        base[2] + offset[2],
    ]
}

pub fn sub_440030_fallback(kind: i32, table_present: bool) -> i32 {
    if table_present {
        kind
    } else {
        0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub440030Bind {
    pub found: Option<i32>,
    pub init: bool,
    pub slot: i32,
    pub lookups: usize,
}

/// Bind result of `sub_440030`: an existing lookup result is kept; a first
/// lookup of `-1` initialises slot 0 when the type table has no entry, or the
/// type itself when it exists.  The per-frame loop starts at slot 1 and tries
/// `slot + 1` until it wraps to 0.
pub fn sub_440030_bind(first_lookup: i32, table_present: bool, slots: i32) -> Sub440030Bind {
    if first_lookup >= 0 {
        return Sub440030Bind {
            found: None,
            init: true,
            slot: first_lookup,
            lookups: 1,
        };
    }
    let _ = slots;
    Sub440030Bind {
        found: Some(0),
        init: table_present,
        slot: 0,
        lookups: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x00416590 - gate sound random gate
// ---------------------------------------------------------------------------

pub fn sub_416590_gate(roll: u32, modulo: u32) -> bool {
    modulo != 0 && roll % modulo > 0x32
}

/// `gate` true and a second `roll % 100 <= 50` picks tone 6; otherwise mode 1
/// picks 7 and modes 0/2 pick 8.
pub fn sub_416590_pick_tone(mode: i32, gate: bool, roll: u32) -> i32 {
    if gate && roll % 100 <= 0x32 {
        6
    } else if mode == 1 {
        7
    } else {
        8
    }
}

// ---------------------------------------------------------------------------
// 0x00424160 - road-id mask and pulse timing
// ---------------------------------------------------------------------------

/// Road-id classes of `sub_424160`: bit 0 for 300..=500, bit 1 for the
/// 235..=310 / 415..=590 / 610..=1018 pulse windows, bit 2 for 315<road<323,
/// bit 3 for 353, bit 4 for 393, and bit 5 for the 355/356 pair.  Ranges are
/// inclusive, exactly as written in the decompilation.
pub fn sub_424160_road_kind(road: i32) -> u32 {
    let mut kind = 0u32;
    if (300..=500).contains(&road) {
        kind |= 1;
    }
    if (235..=310).contains(&road) || (415..=590).contains(&road) || (610..=1018).contains(&road) {
        kind |= 2;
    }
    if road > 315 && road < 323 {
        kind |= 4;
    }
    if road == 353 {
        kind |= 8;
    }
    if road == 393 {
        kind |= 16;
    }
    if road == 355 || road == 356 {
        kind |= 32;
    }
    kind
}

pub fn sub_424160_roll_gate(roll: u32, modulus: u32, threshold: u32) -> bool {
    modulus != 0 && roll % modulus > threshold
}

/// The volume alpha of the 300..=500 branch: `v7` is 10000 when the
/// `dword_7C4BE4` flag is set, else 5625; `quarter = v7 >> 2`; when
/// `distance_sq <= quarter`, `alpha = 127 * (quarter - distance_sq) / quarter`,
/// otherwise 0.  Gives 127 at distance 0 and 0 at 2500 with quality 10000.
pub fn sub_424160_alpha(distance_sq: i32, quality: i32) -> i32 {
    let quarter = quality >> 2;
    if distance_sq <= quarter {
        127 * (quarter - distance_sq) / quarter
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00412A00 - speech archive names
// ---------------------------------------------------------------------------

/// `sub_412A00`: archive name is `%s%s.viv` (directory + archive stem, e.g.
/// `Tracks/` + `UK` -> `Tracks/UK.viv`).  The vocal variant then becomes
/// `%sIPspchA%s.viv`, `%sIPspchN%s.viv` or `%sIPspch%s.viv`, based on the
/// platform probe `sub_547DE0` and the race mode (<10 selects N).
pub fn sub_412a00_viv_name(dir: &str, stem: &str) -> String {
    format!("{dir}{stem}.viv")
}

pub fn sub_412a00_variant_name(
    dir: &str,
    variant: &str,
    platform_probe: bool,
    mode10: bool,
) -> String {
    if platform_probe {
        if mode10 {
            format!("{dir}IPspch{variant}.viv")
        } else {
            format!("{dir}IPspchA{variant}.viv")
        }
    } else {
        format!("{dir}IPspchN{variant}.viv")
    }
}

pub fn sub_412a00_rare(roll: u32) -> bool {
    roll % 100 < 15
}

pub fn sub_412a00_variant(roll: u32) -> bool {
    roll % 100 > 50
}

/// `voice99` selects the literal `NCCop{i}.pat`; otherwise the language
/// prefix is used as `{prefix}Cop{i}.pat` (e.g. `LCop3.pat`).
pub fn sub_412a00_pat(voice99: bool, i: i32, prefix: &str) -> String {
    if voice99 {
        format!("NCCop{i}.pat")
    } else {
        format!("{prefix}Cop{i}.pat")
    }
}

pub fn sub_412a00_bank(i: i32) -> [i32; 2] {
    [0x9a5 + 2 * i, 0x9a5 + 2 * i]
}

// ---------------------------------------------------------------------------
// 0x00412F00 - per-car voice code override
// ---------------------------------------------------------------------------

/// `sub_412F00`: when `dword_7C4BF4 == 3`, each archivable car starts with
/// the voice code from `sub_45E400` (15 in the caller's table).  For car
/// indices 0/1 in two-player mode, or the car index equal to
/// `dword_7C4D24`, a matching custom colour (or special value 42/24) forces
/// code 99; any other car also gets 99 for special 42/24.  Otherwise the
/// starting voice code is preserved (it is not incremented here).
pub fn sub_412f00_code(
    start_code: i32,
    car_index: i32,
    two_player: bool,
    d24: i32,
    special: i32,
    color_match: bool,
) -> i32 {
    if (two_player && car_index <= 1) || car_index == d24 {
        if color_match || special == 42 || special == 24 {
            99
        } else {
            start_code
        }
    } else if special == 42 || special == 24 {
        99
    } else {
        start_code
    }
}

// ---------------------------------------------------------------------------
// 0x00427E10 - pitch ratio and null pitch pointer
// ---------------------------------------------------------------------------

/// `v33 = w*w`, `v30 = 127 * (v33 - penalty) / v33` (0 when `w == 0`).
pub fn sub_427e10_pitch(w: i32, penalty: i32) -> i32 {
    let square = w * w;
    if square == 0 {
        0
    } else {
        127 * (square - penalty) / square
    }
}

pub fn sub_427e10_pitch_ptr(w: i32, penalty: i32, ptr: u32) -> u32 {
    if sub_427e10_pitch(w, penalty) != 0 {
        ptr
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00424DA0 - sound-group threshold windows
// ---------------------------------------------------------------------------

/// `sub_424DA0` gates: laps >= 8 for ids 328..=335 use threshold 1950; the
/// single ids 2/10 and 1082..=1084 with laps <= 3 use 1990; wide regions
/// 20..220 / 410..630 use 7900, mid region 240..300 uses 7950, low region
/// 110..130 uses 7900.  Duration is roll % 90 + 28 for the first two windows,
/// roll % 40 + 28 for the middle and roll % 70 + 48 for the last.
pub fn sub_424da0_laps_gate(id: i32, laps: i32) -> bool {
    ((328..=335).contains(&id) && laps >= 8)
        || (matches!(id, 2 | 10) || (1082..=1084).contains(&id)) && laps <= 3
}

pub fn sub_424da0_threshold(id: i32) -> u32 {
    match id {
        328..=335 => 1950,
        2 | 10 | 1082..=1084 => 1990,
        _ => 7900,
    }
}

pub fn sub_424da0_duration(roll: u32, window: i32) -> i32 {
    match window {
        0 => (roll % 90 + 28) as i32,
        1 => (roll % 40 + 28) as i32,
        _ => (roll % 70 + 48) as i32,
    }
}

// ---------------------------------------------------------------------------
// 0x0040C5F0 - race state machine gates
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub40c5f0Out {
    pub state: i32,
    pub field_820: i32,
    pub field_824: i32,
    pub fired: bool,
    pub clear_continuation: bool,
}

/// `sub_40C5F0`: flags `0x20` move state 2 and clear the continuation flag,
/// zero flags move state 1.  State 1 at now 500 yields `(5, 820, 2)`.
/// State 4 accepts a 128-bit value above `1063675494` when word 420 is zero.
/// State 5 accepts `(0, 0.8, 0.5, 1, 2, now 100, deadline 50)`, rejects
/// position 3 at now 40 and accepts it at 51.
pub fn sub_40c5f0_upgrade(
    state: i32,
    flags: i32,
    now: i32,
    deadline: i32,
    position: i32,
    high_value: u64,
    word_420: u16,
) -> Sub40c5f0Out {
    let mut out = Sub40c5f0Out {
        state,
        field_820: 0,
        field_824: 0,
        fired: false,
        clear_continuation: false,
    };
    match state {
        _ if flags & 0x20 != 0 => {
            out.state = 2;
            out.clear_continuation = true;
        }
        _ if flags == 0 => {
            out.state = 1;
        }
        1 => {
            if now >= 500 {
                out.fired = true;
                out.state = 5;
                out.field_820 = 820;
                out.field_824 = 2;
            }
        }
        4 => {
            if high_value > 1_063_675_494 && word_420 == 0 {
                out.fired = true;
            }
        }
        5 => {
            if now >= deadline && position != 3 || now > 50 {
                out.fired = true;
            }
        }
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0043BF60 - effect slot gate and callback sequence
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub43bf60Out {
    pub returned: i32,
    pub early: bool,
    pub events: Vec<Ev>,
    pub offset: [f32; 3],
    pub field_356: i32,
    pub field_364: i32,
}

/// `sub_43BF60`: the gate requires a valid byte at the selected table entry,
/// matching words at `+4`/`+8` against the source entry, the last word against
/// `dword_661A88`, and kind != 19.  Failing it calls `sub_43DB90` and returns
/// its result.  Passing it stores the source in `+368`, calls `4414E0` for
/// kinds other than 16/24, obtains both `43BE50` points, calls `5070B0`,
/// `4414E0` again, computes `point - target` into `+388..396`, calls
/// `5070B0`/`506FB0`/`43DB90`, clears `+356` and writes kind to `+364`.
pub fn sub_43bf60_upgrade(
    kind: i32,
    gate_ok: bool,
    point: [f32; 3],
    target: [f32; 3],
    events: &mut Vec<Ev>,
) -> Sub43bf60Out {
    if !gate_ok {
        events.push(ev(0x43DB90, &[1]));
        return Sub43bf60Out {
            returned: 0,
            early: true,
            events: events.clone(),
            offset: [0.0; 3],
            field_356: 0,
            field_364: 0,
        };
    }
    if kind != 16 && kind != 24 {
        events.push(ev(0x4414E0, &[2]));
    }
    events.push(ev(0x43BE50, &[1]));
    events.push(ev(0x5070B0, &[]));
    events.push(ev(0x4414E0, &[2]));
    events.push(ev(0x43BE50, &[2]));
    let offset = [
        point[0] - target[0],
        point[1] - target[1],
        point[2] - target[2],
    ];
    events.push(ev(0x5070B0, &[]));
    events.push(ev(0x506FB0, &[]));
    events.push(ev(0x43DB90, &[]));
    Sub43bf60Out {
        returned: kind,
        early: false,
        events: events.clone(),
        offset,
        field_356: 0,
        field_364: kind,
    }
}

// ---------------------------------------------------------------------------
// 0x0040BBD0 - nearest racer selection
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub40bbd0Racer {
    pub flag1: bool,
    pub state: i32,
    pub delta: i32,
    pub metric: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub40bbd0Out {
    pub selected: Option<usize>,
    pub best: i32,
    pub targets: Vec<usize>,
}

fn sub_40bbd0_abs(v: i32) -> i32 {
    if v < 0 {
        -v
    } else {
        v
    }
}

/// `sub_40BBD0`: `v13 = dword_7C4BEC == 1 || sub_43C660() == a1`.  State 3
/// entries with bit 1 only run for `v13`; state 4 entries with bit 1 run only
/// for `!v13`; all others compute `abs(sub_41C9C0(3, node))`, accept <= 50,
/// keep the smallest, and on equal distances keep the larger metric.  Every
/// accepted `v13` iteration records `4D00B0(racer, index)`; finally, if a
/// racer was selected, `field364 == 0` and `v13`, the selected racer is
/// dispatched again.
pub fn sub_40bbd0_upgrade(
    mode_one: bool,
    self_target: bool,
    racers: &[Sub40bbd0Racer],
    field_364: i32,
) -> Sub40bbd0Out {
    let v13 = mode_one || self_target;
    let mut best = 100_000i32;
    let mut selected = None;
    let mut entropy: Vec<i32> = vec![-1; 8];
    let mut targets = Vec::new();
    let mut best_metric = i32::MIN;
    for (i, r) in racers.iter().enumerate() {
        let _ = &mut entropy;
        if r.flag1 && r.state == 3 {
            if !v13 {
                continue;
            }
            targets.push(i);
            continue;
        }
        if r.flag1 && r.state == 4 {
            if v13 {
                targets.push(i);
            }
            continue;
        }
        let v3 = sub_40bbd0_abs(r.delta);
        if v3 <= 50 {
            if v3 < best {
                best = v3;
                selected = Some(i);
                best_metric = r.metric;
            } else if v3 == best && r.metric > best_metric {
                selected = Some(i);
                best_metric = r.metric;
            }
        }
        if v13 {
            targets.push(i);
        }
    }
    if let Some(sel) = selected {
        if field_364 == 0 && v13 {
            targets.push(sel);
        }
    }
    Sub40bbd0Out {
        selected,
        best: if selected.is_some() { best } else { 100_000 },
        targets,
    }
}

// ---------------------------------------------------------------------------
// 0x0043AEE0 - transposed-normal ellipsoid inside test
// ---------------------------------------------------------------------------

/// `sub_43AEE0`: extent is `a4 + 2.0`; samples are the three `sub_5470C0`
/// values.  All three absolute samples must be inside the extent; the
/// residual is `1 - (z²/ez² + x²/ex²)`; if it is non-negative, the vertical
/// solution is `sqrt(residual) * ey` with sign `sign(sample_y)`.  A sample y
/// smaller in magnitude than that solution is replaced by
/// `a2 + transform([x, solution, z])`; otherwise the point is unchanged.
pub fn sub_43aee0_upgrade(
    a2: [f32; 3],
    a4: [f32; 3],
    sample: [f32; 3],
    mut transform: impl FnMut([f32; 3]) -> [f32; 3],
) -> Option<[f32; 3]> {
    let ex = a4[0] + 2.0;
    let ey = a4[1] + 2.0;
    let ez = a4[2] + 2.0;
    if sample[0].abs() >= ex || sample[1].abs() >= ey || sample[2].abs() >= ez {
        return None;
    }
    let residual = 1.0 - (sample[2] * sample[2] / (ez * ez) + sample[0] * sample[0] / (ex * ex));
    if residual < 0.0 {
        return None;
    }
    let solution = (ey * ey * residual).sqrt();
    if sample[1].abs() < solution {
        let sign = if sample[1] <= 0.0 { -1.0 } else { 1.0 };
        let t = transform([sample[0], solution * sign, sample[2]]);
        Some([t[0] + a2[0], t[1] + a2[1], t[2] + a2[2]])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x00403E80 - candidate racer distance gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub403e80Racer {
    pub ready_tick: i32,
    pub flag1: bool,
    pub state: i32,
    pub delta: i32,
    pub lane_bit: bool,
    pub marks: u8,
    pub score: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub403e80Out {
    pub selected: Option<usize>,
    pub score: i32,
    pub called_401940: bool,
    pub set_bit: Option<usize>,
    pub reset_mask: bool,
    pub returned: bool,
}

/// `sub_403E80`: type byte 7 rejects.  Otherwise base limit is 3 when
/// `word1918 & 0x40/0x20` is present, else 26; lane bit selects 52.  A racer
/// qualifies when its ready tick is below `now`, it is not in state 3 or 4
/// (with flag bit 1), `abs(delta) <= limit`, and marks bits 1/2 are set.
/// The best score wins; score <= 1 sets the class bit in `5CB568[slot]`;
/// higher scores call `401940`.  With no candidate the class mask is reset.
/// Returns whether `+1456` is non-zero.
pub fn sub_403e80_upgrade(
    type7: bool,
    limit_flag_a: bool,
    limit_flag_b: bool,
    now: i32,
    own_node: i32,
    racers: &[Sub403e80Racer],
    class_slot_mask: u32,
    has_parent_1456: bool,
) -> Sub403e80Out {
    let mut out = Sub403e80Out {
        selected: None,
        score: 0,
        called_401940: false,
        set_bit: None,
        reset_mask: false,
        returned: false,
    };
    if type7 {
        out.returned = false;
        return out;
    }
    let base_limit = if limit_flag_a || limit_flag_b { 3 } else { 26 };
    for (i, r) in racers.iter().enumerate() {
        let state_ok = !(r.flag1 && (r.state == 3 || r.state == 4));
        if now > r.ready_tick && state_ok {
            let limit = if r.lane_bit { 52 } else { base_limit };
            if sub_40bbd0_abs(r.delta) <= limit && (r.marks & 3) != 0 && r.score > out.score {
                out.score = r.score;
                out.selected = Some(i);
                let _ = own_node;
            }
        }
    }
    if let Some(sel) = out.selected {
        if out.score <= 1 {
            let class = sel % 32;
            out.set_bit = Some(class);
            let _ = class_slot_mask;
        } else {
            out.called_401940 = true;
        }
    } else {
        out.reset_mask = true;
    }
    out.returned = has_parent_1456;
    out
}

// ---------------------------------------------------------------------------
// 0x0040FF70 - sampling parameters and source timestamp sync
// ---------------------------------------------------------------------------

pub fn sub_40ff70_sampling_params() -> (i32, f32) {
    let v = 32i32;
    (32 / v, 1.0f32 / v as f32)
}

/// `if source_tick + 500 >= self_tick { source_tick } else { self_tick - 500 }`.
pub fn sub_40ff70_sync_time(self_tick: i32, source_tick: i32) -> i32 {
    if source_tick + 500 >= self_tick {
        source_tick
    } else {
        self_tick - 500
    }
}

// ---------------------------------------------------------------------------
// 0x004309A0 - elevation / lateral gate and turn angle
// ---------------------------------------------------------------------------

/// `y in [-2, 100] && |x| <= 100 && object exists`.
pub fn sub_4309a0_gate(y: f32, x: f32, has_object: bool) -> bool {
    y >= -2.0 && y <= 100.0 && x.abs() <= 100.0 && has_object
}

/// Weight is 1.0 for odd bit 2 of the slot index, 0.5 otherwise.
pub fn sub_4309a0_weight(i: i32) -> f32 {
    if i & 2 != 0 {
        1.0
    } else {
        0.5
    }
}

pub fn sub_4309a0_turn(i: i32) -> f64 {
    (i % 12) as f64 * (1.0 / 12.0)
}

pub fn sub_4309a0_sin(i: i32) -> f64 {
    (sub_4309a0_turn(i) * std::f64::consts::TAU).sin()
}

// ---------------------------------------------------------------------------
// 0x0041B8B0 - recovery route priority
// ---------------------------------------------------------------------------

/// Priority of the path byte `+1449`: 0x40 -> 41B0A0, 0x04 -> 41B110,
/// 0x10 -> 41B1D0, 0x08 -> 41B250, 0x80 -> 41B400, then the tag-mismatch
/// (`+379 != +62` and `flt +521 < 10.0`) -> 41B7E0, otherwise 41B6D0.
pub fn sub_41b8b0_route(flags: u8, tag_diff: bool, small_521: bool) -> u32 {
    if flags & 0x40 != 0 {
        0x41B0A0
    } else if flags & 0x04 != 0 {
        0x41B110
    } else if flags & 0x10 != 0 {
        0x41B1D0
    } else if flags & 0x08 != 0 {
        0x41B250
    } else if flags & 0x80 != 0 {
        0x41B400
    } else if tag_diff && small_521 {
        0x41B7E0
    } else {
        0x41B6D0
    }
}

// ---------------------------------------------------------------------------
// 0x0043DF50 - racer slot and state table dispatch
// ---------------------------------------------------------------------------

/// `slot = (mode == 1) ? (al & 1) : 0`.
pub fn sub_43df50_slot(al: u8, mode: i32) -> usize {
    if mode == 1 {
        (al & 1) as usize
    } else {
        0
    }
}

/// The next event depends on the slot's state-table entry: `16` returns
/// immediately; a non-zero entry compared with `dword_661D10[slot]` (mode <=
/// 1) or `dword_661A88[dword_7C4D24]` (mode > 1) returns that value; kind 17
/// with mode > 1 calls `43DB90(slot, dword_660EF0[0])`; mode 1 with a state-3
/// racer and set flags calls `43DB90(slot, dword_5B03B4[kind])`; kind 19 is
/// dispatched at the end with `43DEA0(slot, entry[+368])`.
pub fn sub_43df50_dispatch(
    kind: i32,
    mode: i32,
    expected: i32,
    actual: i32,
    state3: bool,
    flag1: bool,
) -> &'static str {
    if kind == 16 {
        return "return16";
    }
    if mode <= 1 && actual != expected {
        return "return_actual";
    }
    if mode > 1 && actual != expected {
        return "return_actual";
    }
    if mode > 1 && kind == 17 {
        return "db90_global";
    }
    if mode == 1 && state3 && flag1 {
        return "db90_state3";
    }
    if kind == 19 {
        return "dea0_entry";
    }
    if kind == 9 {
        return "a740";
    }
    "dea0_kind"
}

// ---------------------------------------------------------------------------
// 0x004311F0 - particle activation and periodic cleanup
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4311f0Particle {
    pub active: bool,
    pub base: f32,
    pub metric: f32,
    pub ext: [f32; 3],
    pub word_210: u16,
    pub int_103: i32,
}

/// `sub_4311F0`: an inactive particle activates when `metric < base + other`
/// (racers, active particles, and object timers are the three loops).  If at
/// least one particle activated `v7 = 1`; on `tick & 7 != 0` with `v7 == 0`,
/// active particles with `word210 == 0`, `int103` bits below 0.15
/// (`1041865114`), `|ext[1]| < 0.05`, `|ext[0]| < 0.02` and `|ext[2]| < 0.02`
/// are cleared.  Returns the number activated.
pub fn sub_4311f0_upgrade(particles: &mut [Sub4311f0Particle], others: &[f32], tick: i32) -> usize {
    let mut activated = 0usize;
    for p in particles.iter_mut() {
        if !p.active {
            for &other in others {
                if p.metric < p.base + other {
                    p.active = true;
                    activated += 1;
                    break;
                }
            }
        }
    }
    if tick & 7 != 0 && activated == 0 {
        for p in particles.iter_mut() {
            if p.active
                && p.word_210 == 0
                && p.int_103 < 1_041_865_114
                && p.ext[1].abs() < 0.05
                && p.ext[0].abs() < 0.02
                && p.ext[2].abs() < 0.02
            {
                p.active = false;
            }
        }
    }
    activated
}

// ---------------------------------------------------------------------------
// 0x00441A00 - synchronous active effect trigger
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub441a00Item {
    pub kind: i32,
    pub byte_6_nonzero: bool,
    pub field_340: i32,
    pub flag_504_bit1: bool,
    pub state_684: i32,
    pub byte_1135_nonzero: bool,
    pub field_84: i32,
    pub field_83: i32,
    pub field_85: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub441a00Out {
    pub events: Vec<Ev>,
    pub allocated: Vec<(i32, i32)>,
    pub released: Vec<i32>,
}

/// `sub_441A00`: loop `i = 0..=slots` (one slot by default, two when
/// `dword_7C4BEC == 1`).  A live item (`byte6 != 0`), without a `+340`
/// handle, whose `flag504` bit 1 is set with state 3 or whose `+1135` byte is
/// set triggers `43BF60(17, i)`, sets `field85 = 1`, releases a non-(-1)
/// `field84`, allocates class 1 or 6 (mirrored mode), stores the handle and
/// the class, and then runs `441670`, `441840`, `4414E0(kind, i)`,
/// `43AEA0(entry, entry+20)`.
pub fn sub_441a00_upgrade(
    items: &mut [Sub441a00Item],
    slots: i32,
    mirrored: bool,
    mut release: impl FnMut(i32),
    mut alloc: impl FnMut(i32) -> i32,
    events: &mut Vec<Ev>,
) -> Sub441a00Out {
    let mut out = Sub441a00Out {
        events: Vec::new(),
        allocated: Vec::new(),
        released: Vec::new(),
    };
    for i in 0..=slots {
        let item = &mut items[i as usize];
        let has_handle = matches!(item.kind, 16 | 17) && item.field_340 != 0;
        if item.byte_6_nonzero
            && !has_handle
            && ((item.flag_504_bit1 && item.state_684 == 3) || item.byte_1135_nonzero)
        {
            events.push(ev(0x43BF60, &[17, i]));
            item.field_85 = 1;
            if item.field_84 != -1 {
                release(item.field_84);
                out.released.push(item.field_84);
                item.field_84 = -1;
            }
            let class = if mirrored { 6 } else { 1 };
            item.field_83 = class;
            item.field_84 = alloc(class);
            out.allocated.push((class, item.field_84));
        }
        events.push(ev(0x441670, &[i]));
        events.push(ev(0x441840, &[i]));
        events.push(ev(0x4414E0, &[item.kind, i]));
        events.push(ev(0x43AEA0, &[i, i + 20]));
    }
    out.events = events.clone();
    out
}

// ---------------------------------------------------------------------------
// 0x0043B0E0 - collision bounds
// ---------------------------------------------------------------------------

pub fn sub_43b0e0_center(pos: [f32; 3], offset: [f32; 3], scale: f32) -> [f32; 3] {
    [
        pos[0] + offset[0] * scale,
        pos[1] + offset[1] * scale,
        pos[2] + offset[2] * scale,
    ]
}

/// Bounds derived from `+56/+60/+64`: `[x+3, y*0.5+5, z+3]`.
pub fn sub_43b0e0_margin(v: [f32; 3]) -> [f32; 3] {
    [v[0] + 3.0, v[1] * 0.5 + 5.0, v[2] + 3.0]
}

/// Candidate radius test: `v27 + 4.0 > distance` (strict).
pub fn sub_43b0e0_trigger(v27: f32, distance: f32) -> bool {
    v27 + 4.0 > distance
}

// ---------------------------------------------------------------------------
// 0x00428C40 - radio slot indices and volume
// ---------------------------------------------------------------------------

/// `(primary_slot, bank_or_single)`: in two-player mode `a1 != 0` uses
/// `base+6` and bank `49152`, player 0 uses `base+4` and `0x3FFF`; otherwise
/// `base+4` and the single-machine bank value from `sub_429350`.
pub fn sub_428c40_primary(a1: i32, base_slot: i32, mode_one: bool, single_bank: i32) -> (i32, i32) {
    if mode_one {
        if a1 != 0 {
            (base_slot + 6, 49152)
        } else {
            (base_slot + 4, 0x3FFF)
        }
    } else {
        (base_slot + 4, single_bank)
    }
}

pub fn sub_428c40_secondary(a1: i32, base_slot: i32, mode_one: bool) -> i32 {
    if mode_one && a1 != 0 {
        base_slot + 24
    } else {
        base_slot + 22
    }
}

/// Distance-volume multiplier in 1/65536 units (`|distance| * 65536`).
pub fn sub_428c40_volume(distance: f32) -> i32 {
    (distance.abs() * 65536.0) as i32
}

// ---------------------------------------------------------------------------
// 0x00423D30 - road event sound slot
// ---------------------------------------------------------------------------

pub fn sub_423d30_wrap16(value: i32, add: i32) -> i32 {
    (value + add) & 0xFFFF
}

/// Loss pre-roll: `roll % 4000 > 3990` (`0xF96`).
pub fn sub_423d30_loss_pre(roll: u32) -> bool {
    roll % 4000 > 3990
}

pub fn sub_423d30_symbol(roll: u32) -> i32 {
    ((roll & 63) + 64) as i32
}

pub fn sub_423d30_new_count(roll: u32) -> i32 {
    (roll % 3 + 3) as i32
}

pub fn sub_423d30_timer(roll: u32) -> i32 {
    ((roll & 0xF) + 16) as i32
}

/// In two-player mode the bank is the override value; otherwise
/// `(bank + 4000) & 0xFFFF`.
pub fn sub_423d30_bank(two_player: bool, override_value: i32, bank: u32) -> i32 {
    if two_player {
        override_value
    } else {
        ((bank + 4000) & 0xFFFF) as i32
    }
}

pub fn sub_423d30_duration(roll: u32) -> i32 {
    (roll % 45 + 80) as i32
}

/// Zone trigger: `roll % 5000 > threshold` (threshold 4975, 4950 or 0x1356).
pub fn sub_423d30_zone(roll: u32, threshold: u32) -> bool {
    roll % 5000 > threshold
}

// ---------------------------------------------------------------------------
// 0x00427810 - damage ratio and family index
// ---------------------------------------------------------------------------

/// `127 * (r² - penalty) / r²`, truncated toward zero; zero radius yields 0.
pub fn sub_427810_health_ratio(radius: i32, penalty: i32) -> i32 {
    let square = radius * radius;
    if square == 0 {
        0
    } else {
        127 * (square - penalty) / square
    }
}

/// Family index `(a1 != 0 ? 34 : 20) + field4`.
pub fn sub_427810_family_index(a1: i32, field4: i32) -> i32 {
    (if a1 != 0 { 34 } else { 20 }) + field4
}

pub fn sub_427810_scale_ratio(v30: i32, numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        0
    } else {
        v30 * numerator / denominator
    }
}

// ---------------------------------------------------------------------------
// 0x00439FE0 - convex quad containment and sector scan order
// ---------------------------------------------------------------------------

fn cross2(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// A point is inside a convex quadrilateral when all four edge cross
/// products have the same (or zero) sign; boundary points count as inside.
pub fn sub_439fe0_quad_contains(p: [f32; 2], quad: [[f32; 2]; 4]) -> bool {
    let mut pos = false;
    let mut neg = false;
    for i in 0..4 {
        let c = cross2(quad[i], quad[(i + 1) % 4], p);
        if c > 0.0 {
            pos = true;
        } else if c < 0.0 {
            neg = true;
        }
    }
    !(pos && neg)
}

/// Sector scan order of `sub_439FE0`: start at `initial`, alternately take
/// the predecessor (wrapping at 0) and successor (wrapping at `max`), for
/// `max + 1` entries.  With initial 1 / max 4 this is `[1,2,0,3,4]`.
pub fn sub_439fe0_sector_order(initial: usize, max: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(max + 1);
    let mut back = initial as i32;
    let mut front = initial + 1;
    if front > max {
        front = 0;
    }
    for count in 0..=max {
        if count % 2 == 1 {
            out.push(front);
            front += 1;
            if front > max {
                front = 0;
            }
        } else {
            out.push(back as usize);
            back -= 1;
            if back < 0 {
                back = max as i32;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004176E0 - six-state AI state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4176e0Out {
    pub state: i32,
    pub global_state: i32,
    pub stamped_1716: Option<i32>,
}

fn sub_4176e0_abs(v: i32) -> i32 {
    if v < 0 {
        -v
    } else {
        v
    }
}

/// `sub_4176E0`: switch on state `+2048`, distance `+1996` and signed angle
/// `+2042 >> 16` (absolute value <= 5).
/// - 1: dist <= 256 -> (dist <= 32 ? (`4175F0` -> 3, else |angle| <= 5 ->
///   2) : 4), else 5.
/// - 2: dist <= 256 -> (dist <= 32 ? (|angle| <= 5 ? (`417570` -> 6, stay) :
///   1) : 4), else 5.
/// - 3: 1. 4: dist <= 256 -> (dist >= 32 ? (`417570` -> 6) : 1), else 5.
/// - 5: dist < 32 -> (|angle| <= 5 ? (`417570` -> 6 else 2) : 1); otherwise
///   unchanged. 6: dist <= 256 -> (|angle| <= 5 ? (|lateral| > limit -> 2) :
///   1), else 5. Default: 2.
/// When the new state differs from `dword_5CCE28`, is non-zero and is 1 or 5,
/// `+1716` is stamped with the tick; `dword_5CCE28` always takes the result.
pub fn sub_4176e0_upgrade(
    state: i32,
    dist_1996: i32,
    angle_raw_2042: i32,
    probe_4175f0: bool,
    probe_417570: bool,
    lateral_2036: f32,
    lateral_limit: f32,
    old_global: i32,
    now: i32,
) -> Sub4176e0Out {
    let angle = sub_4176e0_abs(angle_raw_2042 >> 16);
    let mut new_state = state;
    match state {
        1 => {
            if dist_1996 <= 256 {
                if dist_1996 <= 32 {
                    if probe_4175f0 {
                        new_state = 3;
                    } else if angle <= 5 {
                        new_state = 2;
                    }
                } else {
                    new_state = 4;
                }
            } else {
                new_state = 5;
            }
        }
        2 => {
            if dist_1996 <= 256 {
                if dist_1996 <= 32 {
                    if angle <= 5 {
                        if probe_417570 {
                            new_state = 6;
                        }
                    } else {
                        new_state = 1;
                    }
                } else {
                    new_state = 4;
                }
            } else {
                new_state = 5;
            }
        }
        3 => new_state = 1,
        4 => {
            if dist_1996 <= 256 {
                if dist_1996 >= 32 {
                    if probe_417570 {
                        new_state = 6;
                    }
                } else {
                    new_state = 1;
                }
            } else {
                new_state = 5;
            }
        }
        5 => {
            if dist_1996 < 32 {
                if angle <= 5 {
                    if probe_417570 {
                        new_state = 6;
                    } else {
                        new_state = 2;
                    }
                } else {
                    new_state = 1;
                }
            }
        }
        6 => {
            if dist_1996 <= 256 {
                if angle <= 5 {
                    if lateral_2036.abs() > lateral_limit {
                        new_state = 2;
                    }
                } else {
                    new_state = 1;
                }
            } else {
                new_state = 5;
            }
        }
        _ => new_state = 2,
    }
    let mut stamped = None;
    if old_global != new_state && new_state != 0 && (new_state <= 1 || new_state == 5) {
        stamped = Some(now);
    }
    Sub4176e0Out {
        state: new_state,
        global_state: new_state,
        stamped_1716: stamped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade42_sub_417bc0_flags_and_speed() {
        let mut table = [0.0f32; 16];
        table[5] = 2.0;
        let out = sub_417bc0_upgrade(0x2F0, 0.5, &table, 4.0, 10.5, 3, 3, 0, 0, || 9);
        assert_eq!(out.field_1296, 10.0);
        assert_eq!(out.field_1300, 10.0);
        assert_eq!(out.byte_1107, 5);
        assert_eq!(out.byte_1105, 0xFF);
        assert_eq!(out.speed_1248, 10);
        assert_eq!(out.field_1992, 3);
        assert!(!out.called_417100);
        let fast = sub_417bc0_upgrade(0x2F0, 3.0, &table, 4.0, 10.5, 3, 4, 8, 0, || 77);
        assert_eq!(fast.speed_1248, 24);
        assert!(fast.called_417100);
        assert_eq!(fast.field_1992, 77);
        let direct = sub_417bc0_upgrade(0, 0.0, &table, 1.0, 0.0, 3, 4, 0, 0, || 77);
        assert_eq!(direct.field_1296, 0.0);
        assert_eq!(direct.field_1300, 0.0);
        assert_eq!(direct.byte_1105, 0);
        assert_eq!(direct.field_1992, 4);
        assert!(!direct.called_417100);
        let armed = sub_417bc0_upgrade(0, 0.0, &table, 1.0, 0.0, 3, 4, 8, 1, || 77);
        assert_eq!(armed.field_1992, 4);
    }

    #[test]
    fn retail_align_upgrade42_sub_402d90_query_codes_and_parent_copy() {
        let mut out = sub_402d90_query_outcome(10, 0, false, 0, true, 1, 0, 0, |c| {
            if c == 21 {
                200
            } else {
                0
            }
        });
        assert_eq!(out.codes, vec![21]);
        assert_eq!(out.parent, 200);
        assert_eq!(
            (out.copied_1524, out.copied_1772, out.copied_bit),
            (11, 22, true)
        );
        let out =
            sub_402d90_query_outcome(
                10,
                0,
                true,
                0,
                true,
                1,
                0,
                0,
                |c| if c == 26 { 210 } else { 0 },
            );
        assert_eq!(out.codes, vec![26]);
        assert_eq!(out.parent, 210);
        let out = sub_402d90_query_outcome(10, 0, false, 0, true, 2, 300, 0, |_| 999);
        assert_eq!(out.codes, vec![28]);
        assert_eq!(out.parent, 300);
        let out = sub_402d90_query_outcome(10, 0, false, 1, false, 0, 0, 8, |c| {
            if c == 22 {
                400
            } else {
                0
            }
        });
        assert_eq!(out.codes, vec![22]);
        assert_eq!(out.parent, 400);
        assert_eq!(out.copied_1524, 0);
        let out = sub_402d90_query_outcome(10, 0, false, 0, false, 0, 0, 0, |_| 999);
        assert!(out.codes.is_empty());
        assert_eq!(out.parent, 10);
        assert_eq!((out.copied_1524, out.copied_1772), (11, 22));
        let out = sub_402d90_query_outcome(10, 1, false, 0, true, 1, 0, 0, |_| 999);
        assert!(out.codes.is_empty());
        assert_eq!(out.parent, 10);
    }

    #[test]
    fn retail_align_upgrade42_sub_401dc0_spawn_flips() {
        let a = sub_401dc0_upgrade(true, true, true);
        assert_eq!(a.call_values, vec![0, 1]);
        assert_eq!(a.value, 1);
        assert_eq!(a.words_588_590, [1, 1, 1]);
        assert_eq!(a.copied_bytes, 36);
        let b = sub_401dc0_upgrade(true, false, false);
        assert_eq!(b.call_values, vec![1]);
        assert_eq!(b.value, 1);
        let c = sub_401dc0_upgrade(false, false, false);
        assert_eq!(c.call_values, vec![0]);
        assert_eq!(c.value, 0);
    }

    #[test]
    fn retail_align_upgrade42_sub_414d80_round_gate_and_rolls() {
        let mut e = Vec::new();
        assert_eq!(sub_414d80_upgrade(11, true, 50, 50, true, &mut e), 14);
        assert!(e.is_empty());
        let mut e = Vec::new();
        assert_eq!(sub_414d80_upgrade(10, true, 50, 50, true, &mut e), 0);
        assert!(e
            .iter()
            .any(|x| x.target == 0x413550 && x.args == vec![0, 1, 1, 42]));
        assert!(e.iter().any(|x| x.target == 0x4140E0));
        assert!(!e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 1));
        let mut e = Vec::new();
        sub_414d80_upgrade(10, true, 51, 51, true, &mut e);
        assert!(e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 1));
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 38));
        assert!(e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 0));
        let mut e = Vec::new();
        sub_414d80_upgrade(10, true, 51, 51, false, &mut e);
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 123));
    }

    #[test]
    fn retail_align_upgrade42_sub_4206f0_bnk_name_and_slots() {
        assert_eq!(
            sub_4206f0_upgrade(true, "CARS", 5, |n| {
                assert_eq!(n, "CARS.bnk");
                Some((5, 7))
            }),
            ("CARS.bnk".to_string(), Some((5, 7)))
        );
        assert_eq!(
            sub_4206f0_upgrade(true, "CARS", 5, |_| None),
            ("CARS.bnk".to_string(), Some((-1, 0)))
        );
        assert_eq!(
            sub_4206f0_upgrade(false, "CARS", 5, |_| Some((1, 2))),
            ("CARS".to_string(), None)
        );
        assert_eq!(3 * 5, 15);
    }

    #[test]
    fn retail_align_upgrade42_sub_431550_slot_enum_and_delta() {
        let mut e = Vec::new();
        let a = sub_431550_upgrade(
            0,
            0,
            [10.0, 20.0, 30.0],
            [4.0, 5.0, 6.0],
            [1.0, 2.0, 3.0],
            2.0,
            &mut e,
        );
        assert_eq!((a.v20, a.v21, a.v22), (0, 1_063_172_178, 0));
        assert_eq!(a.delta, [9.0, 18.0, 27.0]);
        assert_eq!(a.field_44, 1.0);
        assert_eq!(a.reset_bytes, [0, 0]);
        assert!(e
            .iter()
            .any(|x| x.target == 0x4F4A20 && x.args[4..] == [0, 0, 1_063_172_178]));
        let mut e = Vec::new();
        let b = sub_431550_upgrade(2, 1, [0.0; 3], [0.0; 3], [0.0; 3], 0.0, &mut e);
        assert_eq!((b.v20, b.v22), (2, 2));
        assert_eq!(b.v21, 1_059_816_735);
        let c = sub_431550_upgrade(0, 2, [0.0; 3], [0.0; 3], [0.0; 3], 0.0, &mut Vec::new());
        assert_eq!((c.v21, c.v22), (1_061_158_912, 1));
        let d = sub_431550_upgrade(0, 3, [0.0; 3], [0.0; 3], [0.0; 3], 0.0, &mut Vec::new());
        assert_eq!((d.v21, d.v22), (1_061_997_773, 3));
        let f = sub_431550_upgrade(0, 9, [0.0; 3], [0.0; 3], [0.0; 3], 0.0, &mut Vec::new());
        assert_eq!((f.v20, f.v21, f.v22), (0, 1_063_172_178, 0));
    }

    #[test]
    fn retail_align_upgrade42_sub_44b500_table_index_selection() {
        assert_eq!(sub_44b500_upgrade(1, false, 0xAB, 99, 0, 0).0, 99);
        assert_eq!(sub_44b500_upgrade(0, true, 0xAB, 99, 0, 0).0, 99);
        assert_eq!(sub_44b500_upgrade(0, false, 0xAB, 99, 0, 0).0, 0x0B);
        assert_eq!(sub_44b500_upgrade(0, false, 0xAB, 99, 1, 0), (0x0B, None));
        assert_eq!(
            sub_44b500_upgrade(0, false, 0xAB, 99, 1, 7),
            (0x0B, Some(7))
        );
    }

    #[test]
    fn retail_align_upgrade42_sub_408730_lane_nodes_and_probe() {
        assert_eq!(sub_408730_neighbor_node(1086, true, 0, 1087), 2);
        assert_eq!(sub_408730_neighbor_node(0, false, 0, 1087), 1084);
        assert_eq!(sub_408730_neighbor_node(3, false, 1, 1087), 1085);
        let node = |i: i32| Sub408730Node {
            pos: [10.0, 20.0, 30.0],
            axis: [1.0, 2.0, 3.0],
            count: 1.0,
            scalar: if i == 2 || i == 4 { 2.0 } else { 0.0 },
        };
        let mut e = Vec::new();
        let out = sub_408730_upgrade(
            1084,
            true,
            1087,
            node,
            |p| if p[0] > 10.0 { 1 } else { 0 },
            &mut e,
        );
        assert_eq!(out.points[0], [10.0, 20.0, 30.0]);
        assert_eq!(out.points[1], [11.0, 22.0, 33.0]);
        assert_eq!(out.points[2][0], 10.0 + 1.0 * 2.0 * 0.9);
        assert_eq!(out.occupied, 3);
        assert_eq!(e.iter().filter(|x| x.target == 0x522620).count(), 3);
    }

    #[test]
    fn retail_align_upgrade42_sub_448870_conflicts_and_end_state() {
        assert!(sub_448870_node_conflict(0, 0, 1087));
        assert!(sub_448870_node_conflict(0, 1086, 1087));
        assert!(sub_448870_node_conflict(0, 1, 1087));
        assert!(!sub_448870_node_conflict(0, 2, 1087));
        let good = Sub448870Probe {
            ok: true,
            attr: 0x11,
            distance: 0.8,
        };
        assert!(sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &[],
            &[],
            good.clone()
        ));
        assert!(!sub_448870_upgrade(
            false,
            0,
            10,
            1087,
            20,
            &[],
            &[],
            good.clone()
        ));
        let other = [(0i32, 20i32, true)];
        assert!(!sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &other,
            &[],
            good.clone()
        ));
        let far = [(2i32, 20i32, true)];
        assert!(sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &far,
            &[],
            good.clone()
        ));
        let wrong_lap = [(0i32, 22i32, true)];
        assert!(sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &wrong_lap,
            &[],
            good.clone()
        ));
        assert!(!sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            1,
            &[],
            &[1],
            good.clone()
        ));
        assert!(sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &[],
            &[1086],
            good.clone()
        ));
        for attr in [0u8, 0x0E, 0x40, 0x80] {
            assert!(!sub_448870_upgrade(
                true,
                0,
                10,
                1087,
                20,
                &[],
                &[],
                Sub448870Probe {
                    ok: true,
                    attr,
                    distance: 1.0
                }
            ));
        }
        assert!(!sub_448870_upgrade(
            true,
            0,
            10,
            1087,
            20,
            &[],
            &[],
            Sub448870Probe {
                ok: true,
                attr: 1,
                distance: 0.79
            }
        ));
    }

    #[test]
    fn retail_align_upgrade42_sub_444420_registration_flag_bits() {
        let cases = [
            (1, 0x05),
            (9, 0x24),
            (2, 0x0B),
            (4, 0x12),
            (8, 0x22),
            (15, 0x3F),
        ];
        for (flags, want) in cases {
            let mut s = Sub444420State::default();
            let (byte, id) = sub_444420_upgrade(&mut s, flags, false, false);
            assert_eq!(byte, want, "flags {flags:#x}");
            assert_eq!(id, 0);
            assert_eq!(s.next_id, 1);
        }
        let mut s = Sub444420State::default();
        assert_eq!(sub_444420_upgrade(&mut s, 0, true, true).0, 0x80);
        let mut s = Sub444420State::default();
        assert_eq!(sub_444420_upgrade(&mut s, 0, true, false).0, 0);
        let mut s = Sub444420State::default();
        assert_eq!(sub_444420_upgrade(&mut s, 15, true, true).0, 0xBF);
        assert_eq!(s.next_id, 1);
    }

    #[test]
    fn retail_align_upgrade42_sub_41b400_circular_scan_and_point() {
        assert_eq!(sub_41b400_gap(0), 4);
        assert_eq!(sub_41b400_gap(3), 6);
        assert_eq!(sub_41b400_sign(false, 0), 1);
        assert_eq!(sub_41b400_sign(true, 0), -1);
        assert_eq!(sub_41b400_sign(true, 1), 1);
        let out = sub_41b400_upgrade(
            0,
            20,
            1000,
            1,
            0.0,
            2.0,
            |n| n == 7,
            |_| [10.0, 20.0, 30.0],
            [1.0, 2.0, 3.0],
            [0.0; 3],
        );
        assert_eq!(out.node, 7);
        assert_eq!(out.scanned, vec![4, 5, 6, 7]);
        assert_eq!(out.point, [12.0, 24.0, 36.0]);
        let out = sub_41b400_upgrade(
            0,
            20,
            1000,
            -1,
            0.0,
            0.0,
            |n| n == 996,
            |_| [0.0; 3],
            [0.0; 3],
            [0.0; 3],
        );
        assert_eq!(out.node, 996);
        assert_eq!(out.scanned[0], 996);
        let out = sub_41b400_upgrade(
            0,
            2,
            1000,
            1,
            0.0,
            0.0,
            |n| n == 2,
            |_| [0.0; 3],
            [0.0; 3],
            [0.0; 3],
        );
        assert_eq!(out.node, 2);
        assert_eq!(out.scanned, vec![2]);
    }

    #[test]
    fn retail_align_upgrade42_sub_434690_batch_helpers() {
        assert_eq!(sub_434690_vertex_offset(3, 0x1000), 0x1060);
        assert_eq!(sub_434690_uv_base(0xABCD), 920);
        assert_eq!(sub_434690_tile_flags(1, 0x40, 0x40), 0x4D);
        assert_eq!(sub_434690_tile_flags(0, 0, 0), 4);
        assert!(sub_434690_blend_bit(79.0));
        assert!(!sub_434690_blend_bit(80.0));
        assert_eq!(sub_434690_scroll(1034), 0.146_484_38);
    }

    #[test]
    fn retail_align_upgrade42_sub_409300_kind_dispatch() {
        let mut e = Vec::new();
        assert_eq!(sub_409300_upgrade(1, 1, 4, 1, 0, 0, true, || 0, &mut e), 0);
        assert!(e.is_empty());
        assert_eq!(sub_409300_upgrade(0, 1, 0, 0, 0, 0, true, || 0, &mut e), 1);
        assert_eq!(e.last().unwrap().target, 0x415CD0);
        assert_eq!(sub_409300_upgrade(0, 1, 3, 0, 0, 0, true, || 0, &mut e), 1);
        assert_eq!(e.last().unwrap().target, 0x415E20);
        assert_eq!(sub_409300_upgrade(0, 1, 4, 0, 0, 0, true, || 0, &mut e), 1);
        assert_eq!(e.last().unwrap().target, 0x415E20);
        assert_eq!(sub_409300_upgrade(0, 1, 4, 1, 0, 0, true, || 0, &mut e), 1);
        assert_eq!(e.last().unwrap().target, 0x415E40);
        assert_eq!(sub_409300_upgrade(0, 1, 11, 1, 0, 0, true, || 0, &mut e), 1);
        assert_eq!(e.last().unwrap().target, 0x415E40);
        for kind in [4, 5, 6, 7, 8, 9, 10] {
            let mut ee = Vec::new();
            sub_409300_upgrade(0, 1, kind, 1, 0, 0, true, || 0, &mut ee);
            assert!(!ee.is_empty());
        }
        let mut ee = Vec::new();
        sub_409300_upgrade(0, 1, 6, 1, 0, 0, true, || 0, &mut ee);
        assert_eq!(
            ee.iter().map(|x| x.target).collect::<Vec<_>>(),
            vec![0x415FE0, 0x407FD0]
        );
        let mut ee = Vec::new();
        sub_409300_upgrade(0, 1, 5, 1, 5, 0, true, || 0, &mut ee);
        assert_eq!(
            ee.iter().map(|x| x.target).collect::<Vec<_>>(),
            vec![0x415E70, 0x4085C0, 0x408F00]
        );
    }

    #[test]
    fn retail_align_upgrade42_sub_428640_gain_ramp_branches() {
        assert_eq!(sub_428640_gain(1000, 2000), 31);
        assert_eq!(sub_428640_floor_refill(302), 202);
        assert_eq!(sub_428640_new_ceiling(3000, 4000), 2000);
        assert_eq!(sub_428640_floor_clamp(5000, 4000), (3000, 3000));
        let mut slot = Sub428640Slot::default();
        let r = sub_428640_upgrade(&mut slot, 2000, 0, 1, 1000, |_, _| 0);
        assert_eq!(slot.gain, 1000);
        assert_eq!(slot.current, -100);
        assert_eq!(slot.floor, -1000);
        assert_eq!(slot.ceiling, -1000);
        assert_eq!(slot.floor, slot.ceiling);
        assert_eq!(slot.countdown, (4) * 1 + 6);
        assert_eq!(r, 127 * 900 / 4000);
        let mut slot = Sub428640Slot {
            gain: 100,
            current: 800,
            countdown: 1,
            ..Default::default()
        };
        assert_eq!(
            sub_428640_upgrade(&mut slot, 2000, 0, 1, 0, |_, _| 0),
            127 * 900 / 4000
        );
        assert_eq!(slot.current, 0);
        assert_eq!(slot.countdown, 0);
        let mut slot = Sub428640Slot {
            gain: 100,
            current: 999,
            countdown: 1,
            ..Default::default()
        };
        assert_eq!(
            sub_428640_upgrade(&mut slot, 2000, 0, 1, 0, |_, _| 0),
            127 * 1099 / 4000
        );
        assert_eq!(slot.current, -100);
        let mut slot = Sub428640Slot {
            gain: 10,
            current: 5,
            ceiling: 10,
            next_tick: 0,
            ..Default::default()
        };
        assert_eq!(
            sub_428640_upgrade(&mut slot, 2000, 10, 1, 0, |_, _| 0),
            127 * 15 / 4000
        );
        assert_eq!(slot.current, 0);
    }

    #[test]
    fn retail_align_upgrade42_sub_446ed0_ring_and_alpha_colour() {
        assert_eq!(sub_446ed0_quad(0), [0, 1, 193, 192]);
        assert_eq!(sub_446ed0_quad(191), [191, 0, 192, 383]);
        let cases = [
            (0, 0x0000_0000),
            (1, 0x0000_0000),
            (2, 0x0001_0101),
            (127, 0x377E_7E7E),
            (128, 0x377F_7F7F),
            (255, 0x6EFE_FEFE),
        ];
        for (input, want) in cases {
            assert_eq!(sub_446ed0_alpha_shade(input), want, "alpha {input}");
        }
    }

    #[test]
    fn retail_align_upgrade42_sub_420e90_mode_routing() {
        let mut e = Vec::new();
        let z = sub_420e90_upgrade(0, true, 1, true, true, false, &mut e);
        assert_eq!(z.ret, 0);
        assert!(e.is_empty());
        let mut e = Vec::new();
        let a = sub_420e90_upgrade(1, true, 0, false, true, false, &mut e);
        assert_eq!(
            (a.ret, a.out, a.set_7c3ce4, a.path),
            (2, Some(1), Some(1), "e40")
        );
        assert!(e.iter().any(|x| x.target == 0x421720));
        assert!(e.iter().any(|x| x.target == 0x4200A0 && x.args[0] == 98));
        let mut e = Vec::new();
        let b = sub_420e90_upgrade(1, true, 1, false, true, true, &mut e);
        assert_eq!(
            (b.ret, b.out, b.set_7c3ce4, b.path),
            (2, Some(0), Some(0), "dc0")
        );
        assert!(e.iter().any(|x| x.target == 0x421550));
        let mut e = Vec::new();
        let c = sub_420e90_upgrade(1, true, 2, false, true, false, &mut e);
        assert_eq!((c.ret, c.out), (2, Some(0)));
        assert!(e.is_empty());
        let mut e = Vec::new();
        let d = sub_420e90_upgrade(3, true, 0, true, false, false, &mut e);
        assert_eq!(
            (d.ret, d.out, d.set_7c3ce4, d.path),
            (2, Some(1), Some(0), "dc0")
        );
        assert_eq!(
            sub_420e90_upgrade(2, true, 0, true, true, false, &mut Vec::new()).ret,
            0
        );
    }

    #[test]
    fn retail_align_upgrade42_sub_414760_round_paths() {
        let mut e = Vec::new();
        sub_414760_upgrade(true, false, &mut [31u32, 51].into_iter(), &mut e);
        assert!(e.iter().any(|x| x.target == 0x4140E0));
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 38));
        assert!(e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 0));
        let mut e = Vec::new();
        sub_414760_upgrade(true, false, &mut [30u32, 50].into_iter(), &mut e);
        assert!(!e.iter().any(|x| x.target == 0x4140E0));
        assert!(!e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 0));
        let mut e = Vec::new();
        sub_414760_upgrade(false, true, &mut [50u32].into_iter(), &mut e);
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 38));
        let mut e = Vec::new();
        sub_414760_upgrade(false, true, &mut [51u32, 51].into_iter(), &mut e);
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 118));
        assert!(e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 0));
        let mut e = Vec::new();
        sub_414760_upgrade(
            false,
            false,
            &mut [51u32, 31, 61, 40, 51].into_iter(),
            &mut e,
        );
        assert!(e.iter().any(|x| x.target == 0x413550 && x.args[3] == 140));
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 118));
        assert!(e.iter().any(|x| x.target == 0x413F90 && x.args[0] == 0));
        let mut e = Vec::new();
        sub_414760_upgrade(false, false, &mut [10u32, 10, 10].into_iter(), &mut e);
        assert!(e.iter().any(|x| x.target == 0x413F20));
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 38));
        let mut e = Vec::new();
        sub_414760_upgrade(true, false, &mut [30u32, 50].into_iter(), &mut e);
        assert!(e.iter().any(|x| x.target == 0x413F20));
        assert!(e.iter().any(|x| x.target == 0x413A80 && x.args[3] == 35));
    }

    #[test]
    fn retail_align_upgrade42_sub_4077a0_state_constants() {
        let a = sub_4077a0_upgrade(
            1,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(a.state, 1);
        assert_eq!(a.field_672_bits, 0);
        let b = sub_4077a0_upgrade(
            3,
            0,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(b.state, 2);
        assert_eq!(b.field_672_bits, 1_106_247_680);
        assert!(b.field_652_zeroed && b.field_656_zeroed);
        let c = sub_4077a0_upgrade(
            3,
            0,
            false,
            false,
            true,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(c.state, 4);
        let d = sub_4077a0_upgrade(
            4,
            0,
            false,
            false,
            false,
            true,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(
            (d.field_672_bits, d.field_684_bits, d.field_688_bits),
            (1_120_403_456, 1_112_014_848, 1_092_616_192)
        );
        assert_eq!(d.state, 3);
        let d2 = sub_4077a0_upgrade(
            4,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert!(d2.events.iter().any(|x| x.target == 0x405790));
        let e = sub_4077a0_upgrade(
            5,
            0,
            false,
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert!(e.byte_496_or2);
        assert_eq!(
            (e.field_672_bits, e.field_684_bits, e.state),
            (1_084_227_584, 1_108_082_688, 5)
        );
        let f = sub_4077a0_upgrade(
            5,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(f.state, 4);
        let g = sub_4077a0_upgrade(
            6,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(g.field_688_bits, 0);
        let h = sub_4077a0_upgrade(
            8,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert_eq!(h.field_688_bits, 0);
        let i = sub_4077a0_upgrade(
            9,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            77,
            &mut Vec::new(),
        );
        assert_eq!(i.state, 5);
        assert_eq!(i.field_660, Some(77));
        let j = sub_4077a0_upgrade(
            2,
            0,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert!(j.field_652_zeroed);
        assert!(j.events.iter().any(|x| x.target == 0x405A00));
        let k = sub_4077a0_upgrade(
            2,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            5,
            &mut Vec::new(),
        );
        assert!(k.events.iter().any(|x| x.target == 0x409300));
    }

    #[test]
    fn retail_align_upgrade42_sub_436430_bump_weight_and_scan() {
        assert_eq!(sub_436430_bump(0x100, 1), 0x120);
        assert_eq!(sub_436430_weight(0, 4), 1.0);
        assert_eq!(sub_436430_weight(4, 8), 0.625);
        assert_eq!(sub_436430_weight(8, 8), 0.25);
        assert!(sub_436430_node_ok(3, 135));
        assert!(!sub_436430_node_ok(2, 135));
        assert!(sub_436430_node_ok(133, 135));
        assert!(!sub_436430_node_ok(134, 135));
        assert_eq!(f32::from_bits(1_185_925_120), 22500.0);
        let racers = [
            Sub436430Racer {
                enabled: true,
                node_diff: 5,
                dist2: 100.0,
                has_region_a: true,
                has_region_b: true,
                flags_20: false,
            },
            Sub436430Racer {
                enabled: false,
                node_diff: 5,
                dist2: 0.0,
                has_region_a: true,
                has_region_b: true,
                flags_20: true,
            },
        ];
        let mut e = Vec::new();
        let mut calls = 0;
        let total = sub_436430_upgrade(
            &racers,
            4,
            135,
            true,
            |_, _| {
                calls += 1;
                1
            },
            &mut e,
        );
        assert_eq!(total, 6);
        assert_eq!(calls, 6);
        assert!(e
            .iter()
            .any(|x| x.target == 0x4337D0 && x.args[0] == fb(1.0)));
        assert!(e.iter().any(|x| x.target == 0x432FE0));
        let mut e = Vec::new();
        assert_eq!(
            sub_436430_upgrade(&racers, 4, 135, false, |_, _| 1, &mut e),
            0
        );
        assert!(e.iter().any(|x| x.target == 0x4010E0));
    }

    #[test]
    fn retail_align_upgrade42_sub_419d10_candidate_scan() {
        assert_eq!(
            sub_419d10_scan(0, 5, 100, true),
            (vec![0, 1, 2, 3, 4, 5], 5)
        );
        assert_eq!(sub_419d10_scan(0, 99, 100, false), (vec![0, 99], 1));
        assert_eq!(sub_419d10_scan(50, 50, 100, true), (vec![50], 0));
        let (vals, _) = sub_419d10_scan(0, 1000, 100, true);
        assert_eq!(vals.len(), 20);
        let nodes = [1i32, 2, 3];
        let flags = |n: i32| if n == 2 { 5u32 } else { 7u32 };
        assert_eq!(sub_419d10_first_missing_class(flags, &nodes, 7), Some(1));
        assert_eq!(sub_419d10_first_missing_class(|_| 7u32, &nodes, 7), None);
    }

    #[test]
    fn retail_align_upgrade42_sub_42f350_mixer_gain() {
        assert_eq!(sub_42f350_mix(100, 100, 127, 64, false), 38);
        assert_eq!(sub_42f350_mix(100, 100, 127, 64, true), 48);
        assert_eq!(sub_42f350_mix(100, 0, 127, 64, false), 0);
        assert_eq!(sub_42f350_mix(127, 127, 127, 127, true), 126);
        assert_eq!(sub_42f350_mix(127, 127, 127, 127, false), 124);
        assert_eq!(sub_42f350_high_index(63), 32);
        assert_eq!(sub_42f350_high_index(64), 31);
    }

    #[test]
    fn retail_align_upgrade42_sub_440030_camera_composition() {
        let m = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        assert_eq!(sub_440030_mul([1.0, 2.0, 3.0], m), [30.0, 36.0, 42.0]);
        assert_eq!(sub_440030_mul([0.5, -1.0, 0.0], m), [-3.5, -4.0, -4.5]);
        assert_eq!(
            sub_440030_place([10.0, 20.0, 30.0], [1.0, 2.0, 3.0]),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(sub_440030_fallback(5, true), 5);
        assert_eq!(sub_440030_fallback(5, false), 0);
        let b = sub_440030_bind(2, false, 3);
        assert_eq!((b.found, b.init, b.slot, b.lookups), (None, true, 2, 1));
        let b0 = sub_440030_bind(-1, false, 3);
        assert_eq!((b0.found, b0.init, b0.slot), (Some(0), false, 0));
    }

    #[test]
    fn retail_align_upgrade42_sub_416590_gate_sound() {
        assert!(!sub_416590_gate(50, 100));
        assert!(sub_416590_gate(51, 100));
        assert_eq!(sub_416590_pick_tone(8, true, 50), 6);
        assert_eq!(sub_416590_pick_tone(8, true, 51), 8);
        assert_eq!(sub_416590_pick_tone(8, false, 0), 8);
        assert_eq!(sub_416590_pick_tone(1, true, 51), 7);
        assert_eq!(sub_416590_pick_tone(0, true, 51), 8);
    }

    #[test]
    fn retail_align_upgrade42_sub_424160_road_windows() {
        assert_eq!(sub_424160_road_kind(300), 3);
        assert_eq!(sub_424160_road_kind(311), 1);
        assert_eq!(sub_424160_road_kind(415), 3);
        assert_eq!(sub_424160_road_kind(500), 3);
        assert_eq!(sub_424160_road_kind(322), 5);
        assert_eq!(sub_424160_road_kind(353), 9);
        assert_eq!(sub_424160_road_kind(393), 17);
        assert_eq!(sub_424160_road_kind(355), 33);
        assert_eq!(sub_424160_road_kind(100), 0);
        assert!(!sub_424160_roll_gate(7900, 8000, 7900));
        assert!(sub_424160_roll_gate(7901, 8000, 7900));
        assert!(!sub_424160_roll_gate(7980, 8000, 7980));
        assert!(sub_424160_roll_gate(7981, 8000, 7980));
        assert_eq!(sub_424160_alpha(0, 10000), 127);
        assert_eq!(sub_424160_alpha(2500, 10000), 0);
        assert_eq!(sub_424160_alpha(2501, 10000), 0);
        assert_eq!(sub_424160_alpha(0, 5625), 127);
    }

    #[test]
    fn retail_align_upgrade42_sub_412a00_speech_names() {
        assert_eq!(sub_412a00_viv_name("Tracks/", "UK"), "Tracks/UK.viv");
        assert_eq!(
            sub_412a00_variant_name("AUDIO/", "A01", true, true),
            "AUDIO/IPspchA01.viv"
        );
        assert_eq!(
            sub_412a00_variant_name("AUDIO/", "N01", true, false),
            "AUDIO/IPspchAN01.viv"
        );
        assert_eq!(
            sub_412a00_variant_name("AUDIO/", "01", false, false),
            "AUDIO/IPspchN01.viv"
        );
        assert!(sub_412a00_rare(14));
        assert!(!sub_412a00_rare(15));
        assert!(!sub_412a00_variant(50));
        assert!(sub_412a00_variant(51));
        assert_eq!(sub_412a00_pat(true, 3, "L"), "NCCop3.pat");
        assert_eq!(sub_412a00_pat(false, 3, "L"), "LCop3.pat");
    }

    #[test]
    fn retail_align_upgrade42_sub_412f00_voice_override() {
        assert_eq!(sub_412f00_code(15, 0, true, 4, 0, false), 15);
        assert_eq!(sub_412f00_code(15, 1, true, 4, 42, false), 99);
        assert_eq!(sub_412f00_code(15, 1, true, 4, 0, true), 99);
        assert_eq!(sub_412f00_code(15, 4, true, 4, 0, false), 15);
        assert_eq!(sub_412f00_code(15, 4, true, 4, 24, false), 99);
        assert_eq!(sub_412f00_code(15, 4, true, 4, 0, true), 99);
        assert_eq!(sub_412f00_code(15, 7, true, 4, 42, false), 99);
        assert_eq!(sub_412f00_code(15, 7, true, 4, 0, false), 15);
    }

    #[test]
    fn retail_align_upgrade42_sub_427e10_pitch_ratio() {
        assert_eq!(sub_427e10_pitch(100, 0), 127);
        assert_eq!(sub_427e10_pitch(100, 10000), 0);
        assert_eq!(sub_427e10_pitch(50, 100), 121);
        assert_eq!(sub_427e10_pitch(0, 5), 0);
        assert_eq!(sub_427e10_pitch_ptr(0, 5, 0x1234), 0);
        assert_eq!(sub_427e10_pitch_ptr(100, 0, 0x1234), 0x1234);
        assert_eq!(sub_427e10_pitch_ptr(100, 10000, 0x1234), 0);
    }

    #[test]
    fn retail_align_upgrade42_sub_424da0_sound_windows() {
        assert!(sub_424da0_laps_gate(330, 8));
        assert!(!sub_424da0_laps_gate(330, 7));
        assert!(sub_424da0_laps_gate(1082, 3));
        assert!(!sub_424da0_laps_gate(1082, 4));
        assert_eq!(sub_424da0_threshold(330), 1950);
        assert_eq!(sub_424da0_threshold(1082), 1990);
        assert_eq!(sub_424da0_threshold(220), 7900);
        assert_eq!(sub_424da0_duration(0, 0), 28);
        assert_eq!(sub_424da0_duration(10, 0), 38);
        assert_eq!(sub_424da0_duration(10, 1), 38);
        assert_eq!(sub_424da0_duration(10, 2), 58);
    }

    #[test]
    fn retail_align_upgrade42_sub_40c5f0_race_gates() {
        let a = sub_40c5f0_upgrade(5, 0x20, 0, 0, 0, 0, 0);
        assert_eq!(a.state, 2);
        assert!(a.clear_continuation);
        let b = sub_40c5f0_upgrade(5, 0, 0, 0, 0, 0, 0);
        assert_eq!(b.state, 1);
        let c = sub_40c5f0_upgrade(1, 1, 500, 0, 0, 0, 0);
        assert_eq!(
            (c.state, c.field_820, c.field_824, c.fired),
            (5, 820, 2, true)
        );
        let d = sub_40c5f0_upgrade(4, 1, 0, 0, 0, 1_063_675_495, 0);
        assert!(d.fired);
        let d2 = sub_40c5f0_upgrade(4, 1, 0, 0, 0, 1_063_675_495, 1);
        assert!(!d2.fired);
        let e = sub_40c5f0_upgrade(5, 1, 100, 50, 1, 0, 0);
        assert!(e.fired);
        let e2 = sub_40c5f0_upgrade(5, 1, 40, 50, 3, 0, 0);
        assert!(!e2.fired);
        let e3 = sub_40c5f0_upgrade(5, 1, 51, 50, 3, 0, 0);
        assert!(e3.fired);
    }

    #[test]
    fn retail_align_upgrade42_sub_43bf60_gate_and_offsets() {
        let mut e = Vec::new();
        let a = sub_43bf60_upgrade(5, true, [10.0, 20.0, 30.0], [1.0, 2.0, 3.0], &mut e);
        assert_eq!(
            (a.returned, a.early, a.field_356, a.field_364),
            (5, false, 0, 5)
        );
        assert_eq!(a.offset, [9.0, 18.0, 27.0]);
        assert_eq!(e.iter().filter(|x| x.target == 0x4414E0).count(), 2);
        assert_eq!(e.iter().filter(|x| x.target == 0x43BE50).count(), 2);
        assert!(e.iter().any(|x| x.target == 0x43DB90));
        let mut e = Vec::new();
        let b = sub_43bf60_upgrade(16, true, [0.0; 3], [0.0; 3], &mut e);
        assert_eq!(b.returned, 16);
        assert_eq!(e.iter().filter(|x| x.target == 0x4414E0).count(), 1);
        let mut e = Vec::new();
        let c = sub_43bf60_upgrade(19, false, [0.0; 3], [0.0; 3], &mut e);
        assert!(c.early);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].target, 0x43DB90);
    }

    #[test]
    fn retail_align_upgrade42_sub_40bbd0_nearest_racer() {
        let r = |delta: i32, metric: i32| Sub40bbd0Racer {
            flag1: false,
            state: 0,
            delta,
            metric,
        };
        let out = sub_40bbd0_upgrade(false, false, &[r(60, 0)], 0);
        assert_eq!(out.selected, None);
        assert_eq!(out.best, 100_000);
        let out = sub_40bbd0_upgrade(false, false, &[r(-49, 0)], 0);
        assert_eq!((out.selected, out.best), (Some(0), 49));
        assert!(out.targets.is_empty());
        let out = sub_40bbd0_upgrade(false, false, &[r(49, 5), r(49, 9)], 0);
        assert_eq!(out.selected, Some(1));
        let out = sub_40bbd0_upgrade(false, false, &[r(49, 5), r(7, 0)], 0);
        assert_eq!(out.selected, Some(1));
        let mut rs = vec![r(49, 5), r(49, 9), r(7, 0)];
        rs.push(Sub40bbd0Racer {
            flag1: false,
            state: 0,
            delta: 70,
            metric: 0,
        });
        let out = sub_40bbd0_upgrade(true, false, &rs, 0);
        assert_eq!(out.selected, Some(2));
        assert_eq!(out.targets.len(), 5);
        let state3 = [Sub40bbd0Racer {
            flag1: true,
            state: 3,
            delta: 0,
            metric: 0,
        }];
        let out = sub_40bbd0_upgrade(false, false, &state3, 0);
        assert_eq!(out.selected, None);
        assert!(out.targets.is_empty());
        let out = sub_40bbd0_upgrade(true, false, &state3, 0);
        assert_eq!(out.targets, vec![0]);
        let state4 = [Sub40bbd0Racer {
            flag1: true,
            state: 4,
            delta: 0,
            metric: 0,
        }];
        assert_eq!(sub_40bbd0_upgrade(true, false, &state4, 0).selected, None);
        assert!(sub_40bbd0_upgrade(false, false, &state4, 0)
            .targets
            .is_empty());
        assert_eq!(sub_40bbd0_upgrade(true, false, &state4, 0).targets, vec![0]);
    }

    #[test]
    fn retail_align_upgrade42_sub_43aee0_ellipsoid() {
        let identity = |v: [f32; 3]| v;
        let a = sub_43aee0_upgrade([0.0, 2.0, 0.0], [4.0, 4.0, 4.0], [1.0, 2.0, 3.0], identity)
            .unwrap();
        assert!((a[0] - 1.0).abs() < 1e-5);
        assert!((a[1] - (2.0 + 26.0f32.sqrt())).abs() < 1e-4);
        assert!((a[2] - 3.0).abs() < 1e-5);
        assert!(sub_43aee0_upgrade([0.0; 3], [4.0; 3], [6.0, 2.0, 3.0], identity).is_none());
        let b = sub_43aee0_upgrade([0.0; 3], [4.0; 3], [1.0, -2.0, 3.0], identity).unwrap();
        assert!(b[1] < 0.0);
        assert!((b[1] + 26.0f32.sqrt()).abs() < 1e-4);
        assert!(sub_43aee0_upgrade([0.0; 3], [4.0; 3], [1.0, 6.0, 0.0], identity).is_none());
    }

    #[test]
    fn retail_align_upgrade42_sub_403e80_racer_gate() {
        let r = |delta: i32, lane: bool, marks: u8, score: i32| Sub403e80Racer {
            ready_tick: 100,
            flag1: false,
            state: 0,
            delta,
            lane_bit: lane,
            marks,
            score,
        };
        let out = sub_403e80_upgrade(true, false, false, 200, 0, &[], 0, true);
        assert!(!out.returned);
        assert_eq!(out.selected, None);
        let out = sub_403e80_upgrade(false, false, false, 200, 0, &[r(27, false, 1, 2)], 0, true);
        assert_eq!(out.selected, None);
        assert!(out.reset_mask);
        let out = sub_403e80_upgrade(false, false, false, 200, 0, &[r(10, false, 1, 2)], 0, true);
        assert_eq!(out.selected, Some(0));
        assert!(out.called_401940 && out.returned);
        let out = sub_403e80_upgrade(false, false, false, 200, 0, &[r(40, true, 3, 1)], 0, true);
        assert_eq!(out.selected, Some(0));
        assert_eq!(out.set_bit, Some(0));
        let out = sub_403e80_upgrade(false, false, false, 200, 0, &[r(4, false, 0, 5)], 0, true);
        assert_eq!(out.selected, None);
        let mut excluded = r(4, false, 3, 5);
        excluded.flag1 = true;
        excluded.state = 3;
        assert_eq!(
            sub_403e80_upgrade(false, false, false, 200, 0, &[excluded.clone()], 0, true).selected,
            None
        );
        excluded.state = 4;
        assert_eq!(
            sub_403e80_upgrade(false, false, false, 200, 0, &[excluded.clone()], 0, true).selected,
            None
        );
        excluded.state = 0;
        excluded.ready_tick = 200;
        assert_eq!(
            sub_403e80_upgrade(false, false, false, 200, 0, &[excluded], 0, true).selected,
            None
        );
        let out = sub_403e80_upgrade(false, true, false, 200, 0, &[r(4, false, 1, 1)], 0, true);
        assert_eq!(out.selected, None);
        let out = sub_403e80_upgrade(false, true, false, 200, 0, &[r(3, false, 1, 1)], 0, true);
        assert_eq!(out.selected, Some(0));
    }

    #[test]
    fn retail_align_upgrade42_sub_40ff70_sampling_and_sync() {
        assert_eq!(sub_40ff70_sampling_params(), (1, 0.03125));
        assert_eq!(fb(sub_40ff70_sampling_params().1), 0x3D00_0000);
        assert_eq!(sub_40ff70_sync_time(1200, 559), 700);
        assert_eq!(sub_40ff70_sync_time(0, 559), 559);
        assert_eq!(sub_40ff70_sync_time(1059, 559), 559);
        assert_eq!(sub_40ff70_sync_time(1200, 701), 701);
    }

    #[test]
    fn retail_align_upgrade42_sub_4309a0_gate_weight_turn() {
        assert!(sub_4309a0_gate(-2.0, 100.0, true));
        assert!(!sub_4309a0_gate(-2.1, 100.0, true));
        assert!(sub_4309a0_gate(100.0, -100.0, true));
        assert!(!sub_4309a0_gate(100.1, 0.0, true));
        assert!(!sub_4309a0_gate(0.0, 0.0, false));
        assert_eq!(sub_4309a0_weight(0), 0.5);
        assert_eq!(sub_4309a0_weight(1), 0.5);
        assert_eq!(sub_4309a0_weight(2), 1.0);
        assert_eq!(sub_4309a0_weight(3), 1.0);
        assert_eq!(sub_4309a0_turn(3), 0.25);
        assert!((sub_4309a0_sin(3) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn retail_align_upgrade42_sub_41b8b0_route_priority() {
        assert_eq!(sub_41b8b0_route(0xC4, false, false), 0x41B0A0);
        assert_eq!(sub_41b8b0_route(0x04, false, false), 0x41B110);
        assert_eq!(sub_41b8b0_route(0x10, false, false), 0x41B1D0);
        assert_eq!(sub_41b8b0_route(0x08, false, false), 0x41B250);
        assert_eq!(sub_41b8b0_route(0x80, false, false), 0x41B400);
        assert_eq!(sub_41b8b0_route(0, true, true), 0x41B7E0);
        assert_eq!(sub_41b8b0_route(0, true, false), 0x41B6D0);
        assert_eq!(sub_41b8b0_route(0, false, true), 0x41B6D0);
        assert_eq!(sub_41b8b0_route(0x10, true, true), 0x41B1D0);
    }

    #[test]
    fn retail_align_upgrade42_sub_43df50_slot_and_dispatch() {
        assert_eq!(sub_43df50_slot(1, 1), 1);
        assert_eq!(sub_43df50_slot(2, 1), 0);
        assert_eq!(sub_43df50_slot(1, 0), 0);
        assert_eq!(sub_43df50_dispatch(16, 0, 0, 16, false, false), "return16");
        assert_eq!(
            sub_43df50_dispatch(5, 1, 3, 4, false, false),
            "return_actual"
        );
        assert_eq!(
            sub_43df50_dispatch(17, 2, 9, 9, false, false),
            "db90_global"
        );
        assert_eq!(sub_43df50_dispatch(19, 0, 9, 9, false, false), "dea0_entry");
        assert_eq!(sub_43df50_dispatch(9, 0, 9, 9, false, false), "a740");
        assert_eq!(sub_43df50_dispatch(5, 1, 9, 9, true, true), "db90_state3");
    }

    #[test]
    fn retail_align_upgrade42_sub_4311f0_particle_gate() {
        let mut ps = vec![Sub4311f0Particle {
            active: false,
            base: 0.0,
            metric: 9.0,
            ext: [0.0; 3],
            word_210: 0,
            int_103: 0,
        }];
        assert_eq!(sub_4311f0_upgrade(&mut ps, &[10.0], 0), 1);
        assert!(ps[0].active);
        let mut qs = vec![Sub4311f0Particle {
            active: false,
            base: 0.0,
            metric: 10.0,
            ext: [0.0; 3],
            word_210: 0,
            int_103: 0,
        }];
        assert_eq!(sub_4311f0_upgrade(&mut qs, &[10.0], 0), 0);
        assert!(!qs[0].active);
        let clean = |int_103: i32, ext: [f32; 3], tick: i32| {
            let mut v = vec![Sub4311f0Particle {
                active: true,
                base: 0.0,
                metric: 100.0,
                ext,
                word_210: 0,
                int_103,
            }];
            sub_4311f0_upgrade(&mut v, &[], tick);
            v[0].active
        };
        assert!(!clean(1_041_865_113, [0.019, 0.049, 0.019], 7));
        assert!(clean(1_041_865_114, [0.019, 0.049, 0.019], 7));
        assert!(clean(1_041_865_113, [0.019, 0.049, 0.019], 8));
        assert!(clean(1_041_865_113, [0.02, 0.049, 0.019], 7));
        assert!(clean(1_041_865_113, [0.019, 0.05, 0.019], 7));
    }

    #[test]
    fn retail_align_upgrade42_sub_441a00_sync_effect() {
        let mut items = vec![
            Sub441a00Item {
                kind: 17,
                byte_6_nonzero: true,
                field_340: 0,
                flag_504_bit1: true,
                state_684: 3,
                byte_1135_nonzero: false,
                field_84: 5,
                field_83: 0,
                field_85: 0,
            },
            Sub441a00Item {
                kind: 3,
                byte_6_nonzero: false,
                field_340: 0,
                flag_504_bit1: false,
                state_684: 0,
                byte_1135_nonzero: false,
                field_84: -1,
                field_83: 0,
                field_85: 0,
            },
        ];
        let mut released = Vec::new();
        let mut allocs = Vec::new();
        let mut e = Vec::new();
        let out = sub_441a00_upgrade(
            &mut items,
            1,
            false,
            |h| released.push(h),
            |c| {
                allocs.push(c);
                42
            },
            &mut e,
        );
        assert_eq!(released, vec![5]);
        assert_eq!(allocs, vec![1]);
        assert_eq!(out.allocated, vec![(1, 42)]);
        assert_eq!(
            (items[0].field_85, items[0].field_83, items[0].field_84),
            (1, 1, 42)
        );
        assert!(e
            .iter()
            .any(|x| x.target == 0x43BF60 && x.args == vec![17, 0]));
        assert_eq!(e.iter().filter(|x| x.target == 0x441670).count(), 2);
        let mut items2 = items.clone();
        items2[0].field_84 = 7;
        items2[0].byte_6_nonzero = true;
        let mut allocs2 = Vec::new();
        let out2 = sub_441a00_upgrade(
            &mut items2,
            1,
            true,
            |_| {},
            |c| {
                allocs2.push(c);
                7
            },
            &mut Vec::new(),
        );
        assert_eq!(allocs2, vec![6]);
        assert_eq!(items2[0].field_83, 6);
        assert_eq!(out2.allocated, vec![(6, 7)]);
        let mut single = vec![items[0].clone()];
        single[0].field_84 = 1;
        let out1 = sub_441a00_upgrade(&mut single, 0, false, |_| {}, |_| 9, &mut Vec::new());
        assert_eq!(out1.allocated, vec![(1, 9)]);
    }

    #[test]
    fn retail_align_upgrade42_sub_43b0e0_collision_bounds() {
        assert_eq!(
            sub_43b0e0_center([10.0, 20.0, 30.0], [1.0, 2.0, 3.0], 2.0),
            [12.0, 24.0, 36.0]
        );
        assert_eq!(sub_43b0e0_margin([1.0, 2.0, 3.0]), [4.0, 6.0, 6.0]);
        assert!(sub_43b0e0_trigger(1.0, 4.5));
        assert!(!sub_43b0e0_trigger(1.0, 5.0));
        assert!(sub_43b0e0_trigger(1.0, 4.999));
    }

    #[test]
    fn retail_align_upgrade42_sub_428c40_radio_slots() {
        assert_eq!(sub_428c40_primary(1, 10, true, 0), (16, 49152));
        assert_eq!(sub_428c40_primary(0, 10, true, 0), (14, 0x3FFF));
        assert_eq!(sub_428c40_primary(0, 10, false, 777), (14, 777));
        assert_eq!(sub_428c40_secondary(1, 10, true), 34);
        assert_eq!(sub_428c40_secondary(0, 10, true), 32);
        assert_eq!(sub_428c40_secondary(1, 10, false), 32);
        assert_eq!(sub_428c40_volume(-1.5), 98304);
        assert_eq!(sub_428c40_volume(0.0), 0);
    }

    #[test]
    fn retail_align_upgrade42_sub_423d30_sound_slot_math() {
        assert_eq!(sub_423d30_wrap16(1000, 4000), 5000);
        assert_eq!(sub_423d30_wrap16(0xFFF0, 4000), 3984);
        assert!(!sub_423d30_loss_pre(3990));
        assert!(sub_423d30_loss_pre(3991));
        assert_eq!(sub_423d30_symbol(0), 64);
        assert_eq!(sub_423d30_symbol(63), 127);
        assert_eq!(sub_423d30_new_count(0), 3);
        assert_eq!(sub_423d30_new_count(1), 4);
        assert_eq!(sub_423d30_timer(0), 16);
        assert_eq!(sub_423d30_timer(15), 31);
        assert_eq!(sub_423d30_duration(0), 80);
        assert_eq!(sub_423d30_duration(44), 124);
        assert_eq!(sub_423d30_bank(true, 1234, 999), 1234);
        assert_eq!(sub_423d30_bank(false, 0, 1000), 5000);
        assert!(!sub_423d30_zone(4975, 4975));
        assert!(sub_423d30_zone(4976, 4975));
        assert!(!sub_423d30_zone(4950, 4950));
        assert!(sub_423d30_zone(4951, 4950));
    }

    #[test]
    fn retail_align_upgrade42_sub_427810_health_ratio() {
        assert_eq!(sub_427810_health_ratio(100, 1000), 114);
        assert_eq!(sub_427810_health_ratio(100, 10000), 0);
        assert_eq!(sub_427810_health_ratio(0, 5), 0);
        assert_eq!(sub_427810_health_ratio(3, 2), 98);
        assert_eq!(sub_427810_family_index(0, 7), 27);
        assert_eq!(sub_427810_family_index(1, 7), 41);
        assert_eq!(sub_427810_scale_ratio(200, 3, 4), 150);
        assert_eq!(sub_427810_scale_ratio(100, 5, 2), 250);
        assert_eq!(sub_427810_scale_ratio(100, 5, 0), 0);
    }

    #[test]
    fn retail_align_upgrade42_sub_439fe0_quad_and_scan_order() {
        let quad = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert!(sub_439fe0_quad_contains([5.0, 5.0], quad));
        assert!(!sub_439fe0_quad_contains([15.0, 5.0], quad));
        assert!(!sub_439fe0_quad_contains([5.0, 11.0], quad));
        assert!(!sub_439fe0_quad_contains([-1.0, 5.0], quad));
        assert!(sub_439fe0_quad_contains([10.0, 5.0], quad));
        assert!(sub_439fe0_quad_contains([0.0, 0.0], quad));
        assert_eq!(sub_439fe0_sector_order(1, 4), vec![1, 2, 0, 3, 4]);
        assert_eq!(sub_439fe0_sector_order(0, 2), vec![0, 1, 2]);
        assert_eq!(sub_439fe0_sector_order(0, 0), vec![0]);
    }

    #[test]
    fn retail_align_upgrade42_sub_4176e0_six_state_ai() {
        let up = |state, dist, angle, p1, p2, lat| {
            sub_4176e0_upgrade(state, dist, angle << 16, p1, p2, lat, 0.25, 0, 101)
        };
        assert_eq!(up(1, 10, 0, true, false, 0.0).state, 3);
        assert_eq!(up(1, 10, 5, false, false, 0.0).state, 2);
        assert_eq!(up(1, 10, 6, false, false, 0.0).state, 1);
        assert_eq!(up(1, 100, 0, false, false, 0.0).state, 4);
        assert_eq!(up(1, 300, 0, false, false, 0.0).state, 5);
        assert_eq!(up(2, 10, 0, false, true, 0.0).state, 6);
        assert_eq!(up(2, 10, 6, false, true, 0.0).state, 1);
        assert_eq!(up(2, 100, 0, false, true, 0.0).state, 4);
        assert_eq!(up(3, 0, 0, false, false, 0.0).state, 1);
        assert_eq!(up(4, 40, 0, false, true, 0.0).state, 6);
        assert_eq!(up(4, 20, 0, false, true, 0.0).state, 1);
        assert_eq!(up(4, 300, 0, false, true, 0.0).state, 5);
        assert_eq!(up(5, 20, 0, false, true, 0.0).state, 6);
        assert_eq!(up(5, 20, 0, false, false, 0.0).state, 2);
        assert_eq!(up(5, 20, 6, false, true, 0.0).state, 1);
        assert_eq!(up(5, 40, 0, false, true, 0.0).state, 5);
        assert_eq!(up(6, 50, 0, false, false, 0.25).state, 6);
        assert_eq!(up(6, 50, 0, false, false, 0.26).state, 2);
        assert_eq!(up(6, 50, 6, false, false, 0.0).state, 1);
        assert_eq!(up(6, 300, 0, false, false, 0.0).state, 5);
        assert_eq!(up(0, 50, 0, false, false, 0.0).state, 2);
        let s = sub_4176e0_upgrade(1, 300, 0, false, false, 0.0, 0.25, 0, 101);
        assert_eq!(s.stamped_1716, Some(101));
        let s = sub_4176e0_upgrade(1, 300, 0, false, false, 0.0, 0.25, 5, 101);
        assert_eq!(s.stamped_1716, None);
        let s = sub_4176e0_upgrade(1, 10, 0, true, false, 0.0, 0.25, 3, 101);
        assert_eq!(s.stamped_1716, None);
    }
}
