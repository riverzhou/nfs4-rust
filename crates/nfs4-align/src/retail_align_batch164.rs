//! Batch 164: deterministic retail 4.50 ports from address range
//! `0x401000..0x450000`.
//!
//! Every function names the decompiled routine it mirrors in
//! `re/decompiled/all/`. Numeric assertions use constants and table values read
//! from the pairfinal memory snapshot (module image at `0x400000`), never visual
//! metrics.

/// Result of `sub_4070A0` (0x4070A0): it flags the object and classifies the
/// ratio `lateral / limit` into the six retail buckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GradeResult164 {
    pub flag_816: u32,
    pub grade_704: i32,
}

/// `sub_4070A0`: the four double thresholds at `0x5911DF..0x5911F7` are
/// `1.6, 1.1, 0.95, 0.85`; `v2 * threshold >= v1` selects the grade.
pub fn sub_4070a0(lateral: f32, limit: f32) -> GradeResult164 {
    let v2 = lateral as f64;
    let v1 = limit as f64;
    let grade = if v2 * 1.6 >= v1 {
        if v2 * 1.1 >= v1 {
            if v2 * 0.95 >= v1 {
                if v2 * 0.85 >= v1 {
                    -2
                } else {
                    -1
                }
            } else {
                0
            }
        } else {
            1
        }
    } else {
        2
    };
    GradeResult164 {
        flag_816: 1,
        grade_704: grade,
    }
}

/// One 24-byte AI slot of `sub_40A2F0` (0x40A2F0). The five tables used by the
/// decompiled code are the fields of one record at `0x5CC58C + 24 * slot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AiSlot164 {
    pub field_58c: u32,
    pub field_590: u32,
    pub field_594: i32,
    pub field_598: i32,
    pub field_59c: i32,
    pub head_5a0: u32,
}

/// `sub_40A2F0`: clears the slot event head and, unless the AI is blocked,
/// initialises the timing fields from the 32-byte category table at
/// `0x5ABC90`. A disabled countdown (`dword_7C4D10 == 2`) decrements the
/// stored counter.
pub fn sub_40a2f0(
    slots: &mut [AiSlot164],
    slot: usize,
    blocked_504_bit4: bool,
    category_value: i32,
    mode_7c4d10: i32,
) -> Option<i32> {
    let s = slots.get_mut(slot)?;
    s.head_5a0 = 0;
    if blocked_504_bit4 {
        return None;
    }
    s.field_58c = 1_064_346_583;
    s.field_590 = 0;
    s.field_594 = 15;
    s.field_598 = 60;
    let (v2, v3, mut v1) = match category_value {
        0 => (110, 64, 5),
        1 => (100, 96, 4),
        3 => (20, 128, 1),
        4 => (15, 128, 1),
        5 => (10, 192, 1),
        _ => (60, 96, 3),
    };
    s.field_594 = v2;
    s.field_598 = v3;
    if mode_7c4d10 == 2 {
        v1 -= 1;
    }
    s.field_59c = v1;
    Some(v1)
}

/// Node of the singly linked event list used by `sub_40AD80` (0x40AD80).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventNode164 {
    pub due_tick: u32,
    pub kind: u32,
    pub next: Option<usize>,
}

/// Slot heads plus node pool and free-list head of `sub_40AD80`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventQueue164 {
    pub heads: Vec<Option<usize>>,
    pub nodes: Vec<EventNode164>,
    pub free_head: Option<usize>,
}

/// `sub_40AD80`: scans the selected slot list for the first node whose
/// `due_tick <= now`, applies its indicator action (1 sets the byte, 2 clears
/// it), unlinks it, and pushes it on the free list. Returns the removed node.
pub fn sub_40ad80(
    queue: &mut EventQueue164,
    slot: usize,
    now: u32,
    indicator_1110: &mut u8,
) -> Option<usize> {
    let mut prev: Option<usize> = None;
    let mut cur = *queue.heads.get(slot)?;
    while let Some(index) = cur {
        let node = *queue.nodes.get(index)?;
        let next = node.next;
        if now >= node.due_tick {
            if node.kind != 0 {
                if node.kind <= 1 {
                    *indicator_1110 = 1;
                } else if node.kind == 2 {
                    *indicator_1110 = 0;
                }
            }
            match prev {
                None => queue.heads[slot] = next,
                Some(previous) => {
                    if let Some(entry) = queue.nodes.get_mut(previous) {
                        entry.next = next;
                    }
                }
            }
            if let Some(entry) = queue.nodes.get_mut(index) {
                entry.next = queue.free_head;
            }
            queue.free_head = Some(index);
            return Some(index);
        }
        prev = Some(index);
        cur = next;
    }
    None
}

/// A racer entry for the ranking update `sub_40B240`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankingEntry164 {
    pub metric_244: i32,
    pub flags_504: u8,
}

/// Globals `dword_5CCA14` (leader pointer), `dword_661A74` (old competitor
/// count), and `dword_5CCA18` (ranking state) of `sub_40B240`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RankingGlobals164 {
    pub leader: Option<usize>,
    pub other_count: u32,
    pub state_5cca18: u32,
}

/// `sub_40B240`: when `slot_index == count - 1`, recomputes the leader metric
/// (a `flags_504 & 0x20` racer has its metric pinned to 1), compares the
/// leader against the previous competitors, and stores the 0/1/2 ranking state.
pub fn sub_40b240(
    count: u32,
    slot_index: u32,
    entries: &mut [RankingEntry164],
    other_metrics: &[i32],
    globals: &mut RankingGlobals164,
) {
    let v2 = globals.other_count;
    if count.wrapping_sub(1) == slot_index {
        let mut v7 = 0i32;
        let mut leader: Option<usize> = None;
        for (i, entry) in entries.iter_mut().enumerate().take(count as usize) {
            if entry.flags_504 & 0x20 != 0 {
                entry.metric_244 = 1;
            } else if entry.metric_244 >= v7 {
                leader = Some(i);
                v7 = entry.metric_244;
            }
        }
        let mut state = 0u32;
        if leader.is_some() && v2 != 0 {
            let mut ahead = 0u32;
            for &metric in other_metrics.iter().take(v2 as usize) {
                if v7 < metric {
                    state = 1;
                    ahead += 1;
                }
            }
            if v2 == ahead {
                state = 2;
            }
        }
        globals.state_5cca18 = state;
        globals.leader = leader;
    }
    globals.other_count = v2;
}

/// Three fields of the camera hold descriptor in `sub_40CF60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CameraHold164 {
    pub state_2100: u32,
    pub timestamp_2096: u32,
    pub flags_1448: u8,
}

/// `sub_40CF60`: a four-branch hold timer. Mode 0 arms the hold with
/// `now + a3`; mode 1 clears it; mode 2 expires it unless the stored deadline
/// is still in the future while bit `0x40` is set.
pub fn sub_40cf60(s: &mut CameraHold164, a2: u32, a3: i32, now: u32) {
    if a2 != 0 {
        if a2 <= 1 {
            s.state_2100 = 0;
            s.flags_1448 &= !0x40;
        } else if s.state_2100 == 1 {
            s.state_2100 = 0;
            if s.flags_1448 & 0x40 != 0 && now < s.timestamp_2096 {
                s.state_2100 = 1;
            }
        } else {
            s.state_2100 = 1;
            if a3 != 0 {
                s.timestamp_2096 = now.wrapping_add(a3 as u32);
                s.flags_1448 |= 0x40;
            } else {
                s.flags_1448 &= !0x40;
            }
        }
    } else {
        s.state_2100 = 1;
        if a3 != 0 {
            s.timestamp_2096 = now.wrapping_add(a3 as u32);
            s.flags_1448 |= 0x40;
        } else {
            s.flags_1448 &= !0x40;
        }
    }
}

/// Track-edge description from the 84-byte records at `dword_64F1A4`
/// (`0x5C3702C` in pairfinal). Offsets match the decompiled record fields.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackBounds164 {
    pub f48: f32,
    pub f52: f32,
    pub f56: f32,
    pub f60: f32,
    pub int68: i32,
    pub int72: i32,
}

/// Result of the camera/lane check in `sub_4105A0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaneCheck164 {
    pub field_2052: f32,
    pub flip_2055: bool,
}

/// `sub_4105A0`: clamps the two lateral edges `field2072 -/+ field144`, scaled
/// by `0x5917B0 == 65536.0`, against `[-int68 * f56, int72 * f60]`; the
/// in-window result is `11.0f` (`0x41300000`, decimal 1093664768), otherwise zero. Nodes above 20
/// are rejected in normal mode.
pub fn sub_4105a0(
    node: i32,
    field_2072: f32,
    field_144: f32,
    flag_7c4cf0: u32,
    time_65a9d0: i32,
    table: &[TrackBounds164],
) -> LaneCheck164 {
    let e = table[node as usize];
    let v1 = if flag_7c4cf0 != 0 {
        time_65a9d0 - 20 > node
    } else {
        node > 20
    };
    let v5 = field_2072 - field_144;
    let v3 = field_2072 + field_144;
    let left = -(((e.int68 as f64) * (e.f56 as f64)) as f32);
    let right = ((e.int72 as f64) * (e.f60 as f64)) as f32;
    let s5 = (v5 * 65536.0_f32) as i32;
    let s3 = (v3 * 65536.0_f32) as i32;
    let invalid = (s5 as f64) < left as f64
        || (s5 as f64) > right as f64
        || (s3 as f64) < left as f64
        || (s3 as f64) > right as f64
        || v1;
    LaneCheck164 {
        field_2052: if invalid {
            0.0
        } else {
            f32::from_bits(1_093_664_768)
        },
        flip_2055: flag_7c4cf0 != 0,
    }
}

/// Fixed-point beat state of `sub_410BE0` (0x410BE0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BeatState164 {
    pub accumulator_5b2c44: u32,
    pub step_5b2c48: u32,
    pub score_689dbc: u32,
}

/// `sub_410BE0`: only when `dword_7C4BF4 == 3 && dword_7C4CA0 == 1` it
/// multiplies `step * accumulator`, keeps the low 16 bits, and maps the
/// `(100 * ((product & 0xFFFF00) >> 8)) >> 16` percent to 0/1/2/3.
pub fn sub_410be0(state: &mut BeatState164, mode_7c4bf4: i32, flag_7c4ca0: u32) -> u32 {
    if mode_7c4bf4 == 3 && flag_7c4ca0 == 1 {
        let product = state.step_5b2c48.wrapping_mul(state.accumulator_5b2c44);
        let v1 = (product & 0x00ff_ff00) >> 8;
        state.accumulator_5b2c44 = product & 0xffff;
        let pct = (100u32.wrapping_mul(v1)) >> 16;
        if pct >= 10 {
            if pct < 50 {
                return flag_7c4ca0;
            }
            if pct < 90 {
                return 2;
            }
            return 3;
        }
    }
    0
}

/// `sub_411F30`: true when the category value exceeds 2, the racer is armed,
/// not in camera mode, and its id matches one of the first three slots whose
/// stored count is below 6.
pub fn sub_411f30(
    category_value: i32,
    field_1680: i32,
    state_2100: u32,
    id_1456: u32,
    flag_7c4d14: u32,
    slots: &[(u32, u32)],
) -> bool {
    if category_value > 2 && field_1680 > 0 && state_2100 == 0 && id_1456 != 0 && flag_7c4d14 == 0 {
        for &(slot_id, count) in slots.iter().take(3) {
            if slot_id == id_1456 && count < 6 {
                return true;
            }
        }
    }
    false
}

/// One rival entry used by `sub_4188E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VehicleAssignment164 {
    pub flags_1448: u8,
    pub racer_tag_1660: u32,
}

/// `sub_4188E0`: counts non-flagged vehicles per racer, then returns the
/// racer with the smallest count (first on ties), or the default candidate.
pub fn sub_4188e0(
    racers: &[u32],
    vehicles: &[VehicleAssignment164],
    default_candidate: u32,
) -> u32 {
    let n = racers.len();
    let mut counts = vec![0i32; n];
    for i in 0..n {
        for vehicle in vehicles {
            if vehicle.flags_1448 & 4 == 0 && vehicle.racer_tag_1660 == racers[i] {
                counts[i] += 1;
            }
        }
    }
    let mut v4 = 10_000i32;
    let mut selected = default_candidate;
    for i in 0..n {
        if counts[i] < v4 {
            v4 = counts[i];
            selected = racers[i];
        }
    }
    selected
}

/// `sub_4198E0`: updates the three per-side counters. The first branch is
/// selected by the bit-2 flag and `dword_5ACEB0`; counter updates depend on
/// unsigned `(rank - 1) < 7`, `rank < 7`, and `rank + 1 >= 7`. Returns the
/// un-clamped `rank + 1`, or `None` when the retail routine returns its
/// object pointer instead (`dword_5CCF34 != 0`).
pub fn sub_4198e0(
    byte_1449: u8,
    rank_1476: i32,
    flag_5ccf34: i32,
    flag_7c4cf0: i32,
    aceb0: i32,
    counters: &mut [i32; 3],
) -> Option<i32> {
    if flag_5ccf34 != 0 {
        return None;
    }
    let bit2 = byte_1449 & 2 != 0;
    let first = (flag_7c4cf0 != i32::from(!bit2) && aceb0 == 1)
        || (flag_7c4cf0 != i32::from(bit2) && aceb0 == -1);
    let in_first_range = (rank_1476 as u32).wrapping_sub(1) < 7;
    if first {
        if in_first_range {
            counters[0] -= 3;
        } else {
            counters[0] += 1;
        }
        if rank_1476 < 7 {
            counters[1] -= 3;
        } else {
            counters[1] += 1;
        }
        let result = rank_1476 + 1;
        if result >= 7 {
            counters[2] += 1;
        }
        Some(result)
    } else {
        if in_first_range {
            counters[0] += 1;
        }
        if rank_1476 >= 7 {
            counters[1] -= 3;
        } else {
            counters[1] += 1;
        }
        let result = rank_1476 + 1;
        if result >= 7 {
            counters[2] -= 3;
        } else {
            counters[2] += 1;
        }
        Some(result)
    }
}

/// The three 15-entry counter columns read by `sub_41AB90`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PositionCounters164 {
    pub c0: [i32; 15],
    pub c1: [i32; 15],
    pub c2: [i32; 15],
}

/// `sub_41AB90`: sums each 15-entry column; if column 0 wins it uses
/// `position - 1`, if column 2 wins `position + 1`, and clamps the stored
/// result to `0..=13`. Returns `(returned_before_clamp, stored)`.
pub fn sub_41ab90(position_1476: i32, c: &PositionCounters164) -> (i32, i32) {
    let v2: i32 = c.c0.iter().sum();
    let v3: i32 = c.c1.iter().sum();
    let v4: i32 = c.c2.iter().sum();
    let mut pos = position_1476;
    let v5 = if v2 > v3 {
        pos = position_1476 - 1;
        v2
    } else {
        v3
    };
    if v4 > v5 {
        pos = position_1476 + 1;
    }
    let before_clamp = pos;
    let clamped = pos.clamp(0, 13);
    (before_clamp, clamped)
}

/// Mutable state for `sub_41AD10` (0x41AD10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackOffsetState164 {
    pub field_144: f32,
    pub field_2056: f32,
    pub field_248: i32,
    pub flags_1449: u8,
    pub dword_5cce6c: i32,
}

/// `sub_41AD10`: computes the lane-dependent track offset for the target
/// position `5CCE68` using the track record, clamps it by `f48/f52`, and adds
/// the banked-lane term `(+/-)dword_5CCE6C * field_144` when present.
pub fn sub_41ad10(s: &mut TrackOffsetState164, target_5cce68: i32, table: &[TrackBounds164]) {
    let e = table[s.field_248 as usize];
    let exact = 6 - e.int68 == target_5cce68 || e.int72 + 7 == target_5cce68;
    let mut value = if exact {
        let base = if target_5cce68 >= 7 {
            (((target_5cce68 - 7) as f64) * (e.f60 as f64)) as f32
        } else {
            (((1 - (7 - target_5cce68)) as f64) * (e.f56 as f64)) as f32
        };
        if target_5cce68 >= 7 {
            base + s.field_144
        } else {
            base - s.field_144
        }
    } else if target_5cce68 >= 7 {
        let base = (((target_5cce68 - 7) as f64) * (e.f60 as f64)) as f32;
        base + e.f60 * 0.5
    } else {
        let base = (((1 - (7 - target_5cce68)) as f64) * (e.f56 as f64)) as f32;
        base - e.f56 * 0.5
    };
    if e.f52 - s.field_144 < value {
        value = e.f52 - s.field_144;
    }
    if s.field_144 - e.f48 > value {
        value = s.field_144 - e.f48;
    }
    if s.dword_5cce6c != 0 {
        let multiplier = if s.flags_1449 & 2 != 0 {
            -(s.dword_5cce6c as f64)
        } else {
            s.dword_5cce6c as f64
        };
        value = (multiplier * (s.field_144 as f64) + value as f64) as f32;
    }
    s.field_2056 = value;
}

/// `sub_41B7E0`: returns `table_point + vec * scale - anchor`, matching the
/// three x87 multiply/add steps in the decompiled routine.
pub fn sub_41b7e0(anchor: [f32; 3], scale: f32, vec: [f32; 3], table_point: [f32; 3]) -> [f32; 3] {
    [
        table_point[0] + vec[0] * scale - anchor[0],
        table_point[1] + vec[1] * scale - anchor[1],
        table_point[2] + vec[2] * scale - anchor[2],
    ]
}

/// Two outputs of the mode table in `sub_41C6A0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreeRideParams164 {
    pub count: i32,
    pub value: f32,
    pub tail: [i32; 2],
}

/// `sub_41C6A0`: maps `dword_7C4CE4` to `(count, float bits)`; the two tail
/// words are always zero. Pairfinal has mode 0, producing count 6 and -25.0.
pub fn sub_41c6a0(mode_7c4ce4: i32) -> FreeRideParams164 {
    let (count, bits): (i32, i32) = match mode_7c4ce4 {
        0 => (6, -1_043_857_408),
        1 => (374, 1_112_014_848),
        2 => (1, 1_128_792_064),
        3 => (826, 1_119_092_736),
        4 => (170, 1_103_626_240),
        5 => (110, 1_128_792_064),
        6 => (7, 1_117_782_016),
        10 => (562, -1_018_691_584),
        11 | 15 => (105, -1_018_691_584),
        12 => (674, 1_116_471_296),
        13 => (1_357, -1_042_284_544),
        14 => (1_038, 1_120_403_456),
        16 => (126, 1_106_247_680),
        17 => (1_595, 1_120_403_456),
        18 => (734, -1_038_090_240),
        _ => (30, 1_117_782_016),
    };
    FreeRideParams164 {
        count,
        value: f32::from_bits(bits as u32),
        tail: [0, 0],
    }
}

/// `sub_41D290`: maps `dword_7C4CE4` to `(v1, v2)`; the two counters at
/// `0x7C4CFC/0x7C4CF8` add 200/400 to `v2`. Pairfinal mode 0 gives (7, 50).
pub fn sub_41d290(mode_7c4ce4: i32, flag_7c4cfc: bool, flag_7c4cf8: bool) -> (i32, i32) {
    let (v1, mut v2) = match mode_7c4ce4 {
        0 => (7, 50),
        1 | 4 | 14 => (7, 40),
        2 | 3 => (7, 80),
        5 => (7, 30),
        6 => (7, 120),
        7 | 8 | 9 => (0, 100),
        11 | 15 => (6, 120),
        12 => (9, 80),
        13 => (5, 100),
        16 | 17 => (5, 80),
        18 => (12, 20),
        _ => (8, 40),
    };
    if flag_7c4cfc {
        v2 += 200;
    }
    if flag_7c4cf8 {
        v2 += 400;
    }
    (v1, v2)
}

/// `sub_41DF60`: eligibility test for the current position and its two
/// neighbours against the `[6 - int68, int72 + 7]` window; positions >= 14 are
/// always true and the `flags_505 & 2` exclusion wins first.
pub fn sub_41df60(pos: i32, int68: i32, int72: i32, flags_505: u8) -> bool {
    if flags_505 & 2 != 0 {
        return false;
    }
    if pos >= 14 {
        return true;
    }
    let left = 6 - int68;
    let right = int72 + 7;
    if left <= pos && pos <= right {
        return false;
    }
    let v2 = pos.wrapping_sub(1);
    if v2 >= left && v2 <= right && (v2 as u32) < 14 {
        return false;
    }
    let v3 = pos.wrapping_add(1);
    v3 < left || v3 > right || (v3 as u32) >= 14
}

/// `sub_41E0D0`: pure track-height query at position `a1`, lateral offset
/// `a3`, using the same endpoints and clamps as `sub_41AD10`.
pub fn sub_41e0d0(pos: i32, table_entry: &TrackBounds164, lateral: f32) -> f32 {
    let e = table_entry;
    let mut value = if 6 - e.int68 == pos || e.int72 + 7 == pos {
        if pos >= 7 {
            ((((pos - 7) as f64) * (e.f60 as f64)) as f32) + lateral
        } else {
            ((((1 - (7 - pos)) as f64) * (e.f56 as f64)) as f32) - lateral
        }
    } else if pos >= 7 {
        let base = (((pos - 7) as f64) * (e.f60 as f64)) as f32;
        base + e.f60 * 0.5
    } else {
        let base = (((1 - (7 - pos)) as f64) * (e.f56 as f64)) as f32;
        base - e.f56 * 0.5
    };
    if e.f52 - lateral < value {
        value = e.f52 - lateral;
    }
    if lateral - e.f48 > value {
        return lateral - e.f48;
    }
    value
}

/// `sub_41F3C0`: tests bit 17 (`0x20000`) of the value returned by
/// `sub_54909C`.
pub fn sub_41f3c0(input_flags: u32) -> bool {
    input_flags & 0x20000 != 0
}

/// `sub_41F3A0`: leaves mode 2 only when bit `0x20000` is clear; otherwise
/// returns the mode unchanged.
pub fn sub_41f3a0(mode_7c3d0c: i32, input_flags: u32) -> i32 {
    if mode_7c3d0c == 2 && !sub_41f3c0(input_flags) {
        0
    } else {
        mode_7c3d0c
    }
}

/// `sub_421B80`: countdown `dword_5AE5CC`. A positive value decrements; zero
/// invokes the callback and becomes -1; negative values stay unchanged.
/// Returns `(new_value, callback_invoked)`.
pub fn sub_421b80(count_5ae5cc: i32) -> (i32, bool) {
    if count_5ae5cc > 0 {
        (count_5ae5cc - 1, false)
    } else if count_5ae5cc == 0 {
        (-1, true)
    } else {
        (count_5ae5cc, false)
    }
}

/// Mutable 24-byte channel slot written by `sub_42F190` (0x42F190).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioChannel164 {
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i16,
    pub field_0e: i16,
    pub field_10: i16,
    pub field_12: u8,
    pub field_16: i16,
}

/// `sub_42F190`: updates one global audio-channel slot (`dword_5CF390[a8]`).
/// It applies the mode-1 pan sign, `a5 >> 4` tone, `min(a4 + a4/32, 127)` with
/// the `<4 -> 0` floor, the `a3` attenuation/pan branch, and the 127 clamp.
pub fn sub_42f190(
    slot: Option<&mut AudioChannel164>,
    mode_7c4bec: i32,
    a1: i32,
    a2: i16,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i16,
    a7: i32,
    a8: i32,
) -> i32 {
    let Some(s) = slot else {
        return a8;
    };
    let v9: i16 = if mode_7c4bec == 1 {
        if a8 != 0 {
            -16384
        } else {
            0x3fff
        }
    } else {
        a6
    };
    s.field_16 = a2;
    s.field_0c = (a5 >> 4) as i16;
    let candidate = if a4 + (a4 >> 5) <= 127 {
        a4 + (a4 >> 5)
    } else {
        127
    };
    s.field_08 = if candidate < 4 { 0 } else { candidate };
    if a3 != 0 {
        let shift = if a7 >= 0 { 10 } else { 11 };
        s.field_12 = ((a7 >> shift) + 44) as u8;
        s.field_0e = v9;
        let raw = 0x3fff - (a3 << 9);
        s.field_10 = if raw >= 0 {
            let low = ((a3 as u32) << 9) & 0xffff;
            (0x3fff - low as i32) as i16
        } else {
            0
        };
    } else {
        s.field_12 = 30;
        s.field_0e = if mode_7c4bec == 1 { v9 } else { 0 };
        s.field_10 = 0x3fff;
    }
    if s.field_12 >= 0x7f {
        s.field_12 = 127;
    }
    s.field_04 = a1;
    a1
}

/// One 548-byte particle record's fields touched by `sub_430F90`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Particle164 {
    pub active: u8,
    pub kind_160: i32,
    pub field_24: f32,
    pub field_88: f32,
    pub field_424: f32,
    pub field_428: f32,
    pub field_456: f32,
}

/// `sub_430F90`: for active type-2 particles with `field_428 > 5.0`, advances
/// `field_24` by `field_428 * 0.1` and `field_88` by `+/- field_428 * 0.05`
/// (sign follows the sign of `field_88`); then clears fields 424/428/456.
pub fn sub_430f90(particles: &mut [Particle164]) {
    for p in particles {
        if p.active != 0 {
            if p.kind_160 == 2 {
                let v1 = p.field_428;
                if v1 > 5.0 {
                    p.field_24 = (v1 as f64 * 0.1 + p.field_24 as f64) as f32;
                    p.field_88 = if p.field_88 >= 0.0 {
                        (v1 as f64 * 0.05 + p.field_88 as f64) as f32
                    } else {
                        (p.field_88 as f64 - v1 as f64 * 0.05) as f32
                    };
                }
            }
            p.field_428 = 0.0;
            p.field_424 = 0.0;
            p.field_456 = 0.0;
        }
    }
}

/// One 52-byte allocation record of `sub_4325F0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BufferItem164 {
    pub size_24: u32,
    pub count_32: u32,
    pub count_44: u32,
    pub field_28: u32,
    pub field_36: u32,
    pub field_40: u32,
    pub field_48: u32,
}

/// `sub_4325F0`: lays out `count` 52-byte records after the global cursor
/// `dword_64F1AC`: optional size block, then `12 * count32`, `4 * count32`,
/// and `13 * count44` bytes. Returns the last record index.
pub fn sub_4325f0(count: u32, items: &mut [BufferItem164], cursor: &mut u32) -> Option<u32> {
    if count == 0 {
        return None;
    }
    let mut current = *cursor;
    let mut result = None;
    for (i, item) in items.iter_mut().enumerate().take(count as usize) {
        if item.size_24 != 0 {
            item.field_28 = current;
            current = current.wrapping_add(item.size_24);
        } else {
            item.field_28 = 0;
        }
        item.field_36 = current;
        let v3 = current.wrapping_add(12u32.wrapping_mul(item.count_32));
        item.field_40 = v3;
        let v5 = v3.wrapping_add(4u32.wrapping_mul(item.count_32));
        item.field_48 = v5;
        current = v5.wrapping_add(13u32.wrapping_mul(item.count_44));
        result = Some(i as u32);
    }
    *cursor = current;
    result
}

/// One emitter configuration record at `dword_655A54` (20 32-bit words).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EmitterConfig164 {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: f32,
    pub field_2c: f32,
    pub field_30: f32,
    pub field_34: i32,
    pub field_38: i32,
    pub field_3c: f32,
    pub field_40: f32,
    pub field_44: i32,
    pub field_48: i32,
}

/// `sub_438C30`: fills the emitter record at `dword_655A50` from one of three
/// raw parameter cases, scales the five raw values by `flt_59292D == 1/65536`
/// (`0x59292D`), then increments and returns the old index.
pub fn sub_438c30(
    counter_655a50: &mut i32,
    configs: &mut [EmitterConfig164],
    a1: i32,
    a2: i32,
) -> i32 {
    let index = *counter_655a50 as usize;
    let c = &mut configs[index];
    c.field_14 = -1;
    c.field_18 = -1;
    c.field_44 = 0;
    c.field_08 = 1;
    c.field_04 = 0;
    c.field_00 = a2;
    match a1 {
        0 => {
            c.field_1c = -327_680;
            c.field_20 = 32_768_000;
            c.field_24 = 32_768_000;
            c.field_34 = 0x6e0000;
            c.field_38 = 0x960000;
            c.field_44 = 2000;
            c.field_48 = 42;
        }
        1 | 2 => {
            c.field_1c = -327_680;
            c.field_20 = 26_214_400;
            c.field_24 = 28_835_840;
            c.field_34 = 3_932_160;
            c.field_38 = 0x5c0000;
            c.field_44 = 700;
            c.field_48 = 24;
        }
        3 => {
            c.field_1c = -327_680;
            c.field_20 = 0x960000;
            c.field_24 = 0x640000;
            c.field_34 = 2_621_440;
            c.field_38 = 0x500000;
            c.field_44 = 250;
            c.field_48 = 6;
        }
        _ => {}
    }
    let scale = 1.52587890625e-05_f32;
    c.field_28 = (c.field_1c as f64 * scale as f64) as f32;
    c.field_2c = (c.field_20 as f64 * scale as f64) as f32;
    c.field_30 = (c.field_24 as f64 * scale as f64) as f32;
    c.field_40 = (c.field_38 as f64 * scale as f64) as f32;
    c.field_3c = (scale as f64 * c.field_34 as f64) as f32;
    let old = *counter_655a50;
    *counter_655a50 = old.wrapping_add(1);
    old
}

/// `sub_4393E0`: ORs the two base flag words then tests a point against four
/// track edges (bits 1/4 use threshold 0.0, bits 2/8 use `flt_592935 == 1.5`)
/// when the two group words at +64 differ.
pub fn sub_4393e0(
    point: [f32; 3],
    quad: [[f32; 3]; 4],
    base_flags: u32,
    group_a: i32,
    group_b: i32,
) -> u32 {
    let mut flags = base_flags;
    if group_a != group_b {
        let cross = |a: [f32; 3], b: [f32; 3]| -> f32 {
            (point[2] - a[2]) * (b[0] - a[0]) - (b[2] - a[2]) * (point[0] - a[0])
        };
        if cross(quad[0], quad[1]) <= 0.0 {
            flags |= 1;
        }
        if cross(quad[1], quad[2]) <= 1.5 {
            flags |= 2;
        }
        if cross(quad[2], quad[3]) <= 0.0 {
            flags |= 4;
        }
        if cross(quad[3], quad[0]) <= 1.5 {
            flags |= 8;
        }
    }
    flags
}

/// Header fields used by the object-table lookup in `sub_43ACF0`/`sub_43C380`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectHeader164 {
    pub address: u32,
    pub kind: i32,
    pub selector_368: i32,
}

/// `sub_43ACF0`: looks up primary (`dword_661958`) then secondary
/// (`dword_661950`) object headers. For kind 19 it returns the address from
/// `dword_660DF0[2 * selector + index]`, otherwise the object address; the
/// result is always returned as `pointer + 120`.
pub fn sub_43acf0(
    primary: Option<&ObjectHeader164>,
    secondary: Option<&ObjectHeader164>,
    table_660df0: &[u32],
    index: usize,
) -> u32 {
    let v3 = if let Some(p) = primary {
        p.kind
    } else if let Some(s) = secondary {
        s.kind
    } else {
        0
    };
    let base = if v3 == 19 {
        let object = primary.or(secondary);
        let selector = object.map_or(0, |o| o.selector_368);
        let slot = (2 * selector.max(0) as usize).saturating_add(index);
        table_660df0.get(slot).copied().unwrap_or(0)
    } else if let Some(p) = primary {
        p.address
    } else {
        secondary.map_or(0, |s| s.address)
    };
    base.wrapping_add(120)
}

/// Object shape needed by `sub_43C380` (including the first three words after
/// `+20` copied into the 96-byte HUD template).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudObject164 {
    pub address: u32,
    pub kind: i32,
    pub selector_368: i32,
    pub fields_5_7: [i32; 3],
}

/// `sub_43C380`: copies the selected 96-byte template, resolves the object
/// (primary/secondary, or a `dword_660DF0[2 * selector + v4]` lookup for kind
/// 19), then overwrites the template's first three words with fields 5..7.
/// Returns the resolved object address.
pub fn sub_43c380(
    mode_7c4bec: i32,
    selector_al: u8,
    templates: &[[i32; 24]; 2],
    primary: Option<&HudObject164>,
    secondary: Option<&HudObject164>,
    selector_source: Option<&HudObject164>,
    table_660df0: &[u32],
    resolved: &[HudObject164],
) -> ([i32; 24], u32) {
    let v4 = if mode_7c4bec == 1 {
        (selector_al & 1) as usize
    } else {
        0
    };
    let mut output = templates[v4];
    let kind = if let Some(p) = primary {
        p.kind
    } else if let Some(s) = secondary {
        s.kind
    } else {
        0
    };
    let resolved_object: Option<HudObject164> = if kind == 19 {
        let selector = selector_source.map_or(0, |o| o.selector_368);
        let slot = (2 * selector.max(0) as usize).saturating_add(v4);
        let address = table_660df0.get(slot).copied().unwrap_or(0);
        resolved.iter().find(|o| o.address == address).copied()
    } else if let Some(p) = primary {
        Some(*p)
    } else {
        secondary.copied()
    };
    let address = resolved_object.map_or(0, |o| o.address);
    if let Some(object) = resolved_object {
        output[0] = object.fields_5_7[0];
        output[1] = object.fields_5_7[1];
        output[2] = object.fields_5_7[2];
    }
    (output, address)
}

/// `sub_43C770`: when the two gate globals are on, iterates one or two display
/// slots (`dword_7C4BEC == 1` selects two) and assigns pool addresses
/// `0x65A9F0 + 800 * dword_5B03B4[kind] + 400 * i` for primary kinds >= 25.
/// Returns `(any_assigned, slots)`.
pub fn sub_43c770(
    gate_7c4d60: bool,
    flags_7c4d30: u32,
    mode_7c4bec: i32,
    primary_kinds: &[Option<i32>; 2],
    table_5b03b4: &[u32],
) -> (bool, [Option<u32>; 2]) {
    let mut slots = [None; 2];
    let mut assigned = false;
    if gate_7c4d60 && flags_7c4d30 & 0x20 != 0 {
        let count = if mode_7c4bec == 1 { 2 } else { 1 };
        for i in 0..count {
            let kind = primary_kinds[i].unwrap_or(0);
            if kind >= 25 {
                if let Some(&index) = table_5b03b4.get(kind as usize) {
                    slots[i] = Some(
                        0x65a9f0u32
                            .wrapping_add(800 * index)
                            .wrapping_add(400 * i as u32),
                    );
                    assigned = true;
                }
            }
        }
    }
    (assigned, slots)
}

/// Source object fields copied by `sub_43C870` cases 25 and 31.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DriverVisualSource164 {
    pub address: u32,
    pub position: [f32; 3],
    pub basis: [f32; 9],
}

/// Visual fields of the racer/driver object written by `sub_43C870`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DriverVisuals164 {
    pub field_4: u32,
    pub field_8: u32,
    pub field_20: f32,
    pub field_24: f32,
    pub field_28: f32,
    pub field_44: [f32; 9],
    pub field_80: i32,
    pub field_228: i32,
    pub field_236: f32,
    pub field_240: f32,
    pub field_244: f32,
    pub field_252: f32,
    pub field_256: f32,
    pub field_260: f32,
    pub field_264: f32,
    pub field_268: f32,
    pub field_272: f32,
    pub field_276: i32,
    pub field_280: i32,
    pub field_284: i32,
    pub field_292: f32,
    pub field_312: i32,
    pub field_316: f32,
    pub field_320: i32,
    pub field_324: i32,
    pub field_344: f32,
    pub field_348: f32,
}

/// `sub_43C870`: applies the driver-visual event block for event ids 25..31
/// when `dword_7C4D60` is enabled. The float assignments use the raw bit
/// patterns from the decompiled switch (e.g. 1086324736 == 6.0f).
pub fn sub_43c870(
    event: u32,
    enabled_7c4d60: bool,
    source: Option<&DriverVisualSource164>,
    out: &mut DriverVisuals164,
) -> bool {
    if !enabled_7c4d60 {
        return false;
    }
    match event {
        25 => {
            let Some(s) = source else {
                return false;
            };
            out.field_228 = 1;
            out.field_236 = s.position[0];
            out.field_240 = s.position[1];
            out.field_244 = s.position[2];
            true
        }
        27 => {
            out.field_292 = f32::from_bits(1_086_324_736);
            out.field_320 = 1;
            out.field_312 = 0;
            out.field_316 = f32::from_bits(1_045_220_557);
            out.field_324 = 1;
            true
        }
        28 => {
            out.field_344 = f32::from_bits(1_069_547_520);
            out.field_348 = f32::from_bits(1_000_593_162);
            out.field_320 = 1;
            out.field_324 = 1;
            out.field_80 = 0;
            out.field_228 = 1;
            true
        }
        29 => {
            out.field_236 = f32::from_bits(1_065_353_216);
            out.field_240 = f32::from_bits(1_082_130_432);
            out.field_244 = f32::from_bits(-1_063_256_064i32 as u32);
            out.field_252 = f32::from_bits(1_048_576_000);
            out.field_256 = f32::from_bits(1_045_220_557);
            out.field_80 = 0;
            out.field_228 = 1;
            true
        }
        30 => {
            out.field_260 = f32::from_bits(1_083_808_154);
            out.field_264 = f32::from_bits(1_070_386_381);
            out.field_268 = f32::from_bits(1_083_808_154);
            out.field_272 = f32::from_bits(981_668_463);
            out.field_276 = -1;
            out.field_280 = 0;
            out.field_284 = 0;
            out.field_80 = 0;
            out.field_228 = 1;
            true
        }
        31 => {
            let Some(s) = source else {
                return false;
            };
            out.field_228 = 1;
            out.field_4 = s.address;
            out.field_8 = s.address;
            out.field_20 = s.position[0];
            out.field_24 = s.position[1];
            out.field_28 = s.position[2];
            out.field_44 = s.basis;
            true
        }
        _ => {
            out.field_236 = 0.0;
            out.field_240 = 0.5;
            out.field_244 = 2.5;
            out.field_80 = 0;
            true
        }
    }
}

/// `sub_43EBC0`: picks the position source (`dword_511?` flag selects the
/// `+2580` pointer), then computes `cos(now * 1/2048 * 2pi) * 5 + x`,
/// `sin(...) * 2 + y`, `sin(...) * 8 + z`. Returns the new position.
pub fn sub_43ebc0(
    now_853b5c: u32,
    primary_position: [f32; 3],
    flagged_504_20: bool,
    flagged_position: [f32; 3],
) -> [f32; 3] {
    let selected = if flagged_504_20 {
        flagged_position
    } else {
        primary_position
    };
    let angle = (now_853b5c as f64) * 0.00048828125_f64 * 6.2831854820251465_f64;
    let c = angle.cos() as f32;
    let s = angle.sin() as f32;
    [
        c * 5.0 + selected[0],
        s * 2.0 + selected[1],
        s * 8.0 + selected[2],
    ]
}

/// `sub_43ED80`: applies the direction-dependent local-axis permutation
/// (1 negates z; 2 uses `-z` as x and clears z; 3 moves z to x and clears z)
/// then transforms the local offset by the 3x3 basis at +52 and adds the
/// translation at +8.
pub fn sub_43ed80(
    local: [f32; 3],
    direction: i32,
    basis: &[f32; 9],
    translation: [f32; 3],
) -> [f32; 3] {
    let v6 = local[1];
    let mut v5 = local[0];
    let mut v7 = local[2];
    match direction {
        1 => v7 = -v7,
        3 => {
            v5 = local[2];
            v7 = 0.0;
        }
        2 => {
            v5 = -v7;
            v7 = 0.0;
        }
        _ => {}
    }
    let x = v5 * basis[0] + v6 * basis[3] + v7 * basis[6];
    let y = v5 * basis[1] + v6 * basis[4] + v7 * basis[7];
    let z = v5 * basis[2] + v6 * basis[5] + v7 * basis[8];
    [translation[0] + x, translation[1] + y, translation[2] + z]
}

/// Spin state advanced by `sub_43F4A0` (0x43F4A0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpinState164 {
    pub last_tick_288: u32,
    pub counter_280: i32,
    pub phase_284: f32,
    pub amp_cos_260: f32,
    pub base_y_264: f32,
    pub amp_z_268: f32,
    pub position: [f32; 3],
}

/// `sub_43F4A0`: when at least two ticks elapsed, updates the phase from the
/// two globals (`661970`/`661974`), rotates the offset by
/// `2pi * phase` (`flt_592ABE`), and writes `position + basis * offset`.
pub fn sub_43f4a0(
    now_9e6d54: u32,
    global_661970: i32,
    global_661974: i32,
    basis: &[f32; 9],
    state: &mut SpinState164,
) -> bool {
    let delta = now_9e6d54.wrapping_sub(state.last_tick_288);
    if (delta as i32) < 2 {
        return false;
    }
    state.last_tick_288 = now_9e6d54;
    if global_661970 == 0 || global_661974 != 0 {
        state.counter_280 = 0;
        if global_661970 != 0 {
            state.phase_284 = (global_661974 as f64 * 0.0001 + state.phase_284 as f64) as f32;
        } else if global_661974 == -1 {
            state.phase_284 = (state.phase_284 as f64 - 0.001) as f32;
        } else {
            state.phase_284 = (state.phase_284 as f64 + 0.001) as f32;
        }
    }
    let angle = state.phase_284 as f64 * 6.2831854820251465_f64;
    let c = angle.cos() as f32;
    let s = angle.sin() as f32;
    let v8 = state.amp_cos_260 * c;
    let v9 = state.base_y_264 + s;
    let v10 = state.amp_z_268 * s;
    let x = v8 * basis[0] + v9 * basis[3] + v10 * basis[6];
    let y = v8 * basis[1] + v9 * basis[4] + v10 * basis[7];
    let z = v8 * basis[2] + v9 * basis[5] + v10 * basis[8];
    state.position = [
        state.position[0] + x,
        state.position[1] + y,
        state.position[2] + z,
    ];
    true
}

/// Result of `sub_4429F0`; `numeric` is `None` where the retail routine
/// returns its pointer argument instead of the numeric sum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleOutcome164 {
    pub lhs_flags: u8,
    pub rhs_flags: u8,
    pub numeric: Option<i32>,
}

/// `sub_4429F0`: clears bit 0 of the first flag byte and bits 0/7 of the
/// second, maps `dword_7C4BEC` to a base count, and sets the extra flags when
/// the sum equals 8 or the mode is 1/2/4 (or variant 3).
pub fn sub_4429f0(
    mode_7c4bf4: i32,
    variant_7c4bec: i32,
    dword_7c4d00: i32,
    high_826566: i32,
    mut lhs_flags: u8,
    mut rhs_flags: u8,
) -> RuleOutcome164 {
    lhs_flags &= !1;
    rhs_flags &= 0x7e;
    if mode_7c4bf4 != 3 {
        let mut v6 = 1i32;
        match variant_7c4bec {
            0 => v6 = 1,
            1 | 2 | 3 => v6 = 2,
            4 => v6 = high_826566,
            _ => {}
        }
        let result = v6 + dword_7c4d00;
        let v5 = result == 8 || mode_7c4bf4 == 2 || mode_7c4bf4 == 1 || mode_7c4bf4 == 4;
        if v5 || variant_7c4bec == 3 {
            lhs_flags |= 1;
            rhs_flags |= 0x81;
            return RuleOutcome164 {
                lhs_flags,
                rhs_flags,
                numeric: None,
            };
        }
        return RuleOutcome164 {
            lhs_flags,
            rhs_flags,
            numeric: Some(result),
        };
    }
    RuleOutcome164 {
        lhs_flags,
        rhs_flags,
        numeric: None,
    }
}

/// `sub_4442A0`: clears the 44-word block at offsets 135..=178 except the two
/// untouched offsets 141 (index 6) and 172 (index 37), and writes the
/// timestamp `dword_853B64` at offset 140 (index 5).
pub fn sub_4442a0(words: &mut [u32; 44], timestamp_853b64: u32) {
    let keep_141 = words[6];
    let keep_172 = words[37];
    words.fill(0);
    words[5] = timestamp_853b64;
    words[6] = keep_141;
    words[37] = keep_172;
}

/// `sub_444700`: builds the 8-entry starting grid node list
/// `v7 = 3 * (i - v6) - 1` (with `v6 = dword_7C4D54 + dword_7C4D4C - 1`),
/// wraps negative nodes through `dword_65A9D0`, and computes the lateral
/// offset `-0.5 - f56 * 0.5` (even) or `0.5 + f60 * 0.5` (odd).
pub fn sub_444700(
    racer_count_65a9d0: i32,
    span_7c4d54: i32,
    rows_7c4d4c: i32,
    invert_7c4cf0: bool,
    left_speed: &[f32],
    right_speed: &[f32],
) -> (Vec<i32>, Vec<f32>) {
    let v6 = span_7c4d54 + rows_7c4d4c - 1;
    let mut nodes = Vec::new();
    let mut offsets = Vec::new();
    for i in 0..=v6 {
        let v7 = if span_7c4d54 + rows_7c4d4c == 2 {
            -1
        } else {
            3 * (i - v6) - 1
        };
        let v8 = if invert_7c4cf0 {
            -v7
        } else if v7 < 0 {
            racer_count_65a9d0 + v7
        } else if racer_count_65a9d0 > v7 {
            v7
        } else {
            v7 - racer_count_65a9d0
        };
        nodes.push(v8);
        let v2 = v8 as usize;
        let offset = if i & 1 != 0 {
            (0.5_f64 + right_speed[v2] as f64 * 0.5_f64) as f32
        } else {
            (-0.5_f64 - left_speed[v2] as f64 * 0.5_f64) as f32
        };
        offsets.push(offset);
    }
    (nodes, offsets)
}

/// Callback slot table and flags written by `sub_4451C0` (0x4451C0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RacerDispatch164 {
    pub slots: [u32; 10],
    pub byte_504: u8,
    pub byte_505: u8,
    pub field_488: u32,
}

impl Default for RacerDispatch164 {
    fn default() -> Self {
        Self {
            slots: [0; 10],
            byte_504: 0,
            byte_505: 0,
            field_488: 0,
        }
    }
}

/// `sub_4451C0`: writes the ten default function pointers at offset
/// `1408..1444`; sets the AI-path slots when `byte_504 & 2` (0x4123A0, plus
/// 0x419300/0x404CC0 for bits 0x10/0x20), and applies the road-leader override
/// block when `dword_7C4D40 != 0` and the racer is in the special window.
pub fn sub_4451c0(
    d: &mut RacerDispatch164,
    mode_7c4bec: i32,
    dword_7c4d24: u32,
    dword_7c4d40: u32,
    dword_7c4d48: u32,
    dword_7c4d54: u32,
    word_82650c: u32,
) {
    d.slots = [
        0x4f4310, 0x512d00, 0x460a90, 0x52b400, 0x502370, 0x4f64e0, 0x4f6850, 0x4f7020, 0x45e2b0,
        0x44ddd0,
    ];
    if d.byte_504 & 2 != 0 {
        d.slots[1] = 0;
        d.slots[2] = 0x4123a0;
        if d.byte_504 & 0x10 != 0 {
            d.slots[2] = 0x419300;
        }
        if d.byte_504 & 0x20 != 0 {
            d.slots[2] = 0x404cc0;
        }
    }
    if dword_7c4d40 != 0
        && mode_7c4bec > 1
        && dword_7c4d24 != d.field_488
        && dword_7c4d54.wrapping_add(dword_7c4d48) > d.field_488
        && (word_82650c == 0 || dword_7c4d48 > d.field_488)
    {
        d.byte_505 |= 2;
        d.slots[2] = 0x418020;
        d.slots[4] = 0x40ff70;
        d.slots[6] = 0x4f68b0;
        d.slots[7] = 0x4f7040;
    }
}

/// Shared state of the five 24-column grid-pattern routines at 0x445F10..0x4463E0.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GridState164 {
    pub counts_676054: [i32; 24],
    pub colors_675ff4: [i32; 24],
    pub index_671188: i32,
    pub index_671190: i32,
    pub wrap_671194: i32,
    pub index_671198: i32,
    pub wrap_67119c: i32,
    pub index_6711a4: i32,
    pub wrap_6711a8: i32,
    pub index_6711ac: i32,
    pub wrap_6711b0: i32,
}

fn grid_active_color(mode_7c4bf4: i32) -> i32 {
    if mode_7c4bf4 == 3 {
        -65536
    } else {
        -6_316_033
    }
}

const GRID_DARK_COLOR: i32 = -13_684_865;

/// `sub_445F10`: clears the 24 column counts and paints symmetric columns
/// `11 - index` and `12 + index` with the active color; advances the 12-cycle.
pub fn sub_445f10(state: &mut GridState164, reset: i32, mode_7c4bf4: i32) -> i32 {
    let v1 = state.index_671188;
    if reset != 0 {
        state.index_671188 = 0;
        return 1;
    }
    state.counts_676054.fill(0);
    let color = grid_active_color(mode_7c4bf4);
    let left = 11 - v1 as usize;
    let right = 12 + v1 as usize;
    state.colors_675ff4[left] = color;
    state.colors_675ff4[right] = color;
    let next = (v1 + 1) % 12;
    state.index_671188 = next;
    next
}

/// `sub_446040`: fills all 24 columns with `count = 3 - (index >> 2)` and the
/// matching color, advances a 16-cycle index and a 4-cycle wrap.
pub fn sub_446040(state: &mut GridState164, reset: i32, mode_7c4bf4: i32) -> i32 {
    let v1 = state.index_671190;
    let mut v2 = state.wrap_671194;
    if reset != 0 {
        state.wrap_671194 = 0;
        state.index_671190 = 0;
        return 1;
    }
    let count = 3 - (v1 >> 2);
    let color = if count != 0 {
        grid_active_color(mode_7c4bf4)
    } else {
        GRID_DARK_COLOR
    };
    state.counts_676054.fill(count);
    state.colors_675ff4.fill(color);
    let v4 = (v1 + 1) % 16;
    if v4 == 0 {
        v2 = (v2 + 1) % 4;
    }
    let v3 = v2 | v4;
    state.wrap_671194 = v2;
    state.index_671190 = v4;
    v3
}

/// `sub_446120`: same 16/4 cycle as `sub_446040` but counts are `index >> 2`.
pub fn sub_446120(state: &mut GridState164, reset: i32, mode_7c4bf4: i32) -> i32 {
    let v1 = state.index_671198;
    let mut v2 = state.wrap_67119c;
    if reset != 0 {
        state.wrap_67119c = 0;
        state.index_671198 = 0;
        return 1;
    }
    let count = v1 >> 2;
    let color = if count != 0 {
        grid_active_color(mode_7c4bf4)
    } else {
        GRID_DARK_COLOR
    };
    state.counts_676054.fill(count);
    state.colors_675ff4.fill(color);
    let v4 = (v1 + 1) % 16;
    if v4 == 0 {
        v2 = (v2 + 1) % 4;
    }
    let v3 = v2 | v4;
    state.wrap_67119c = v2;
    state.index_671198 = v4;
    v3
}

/// `sub_4462F0`: clears all counts and lights the two columns where
/// `(i + 12) % 24 == index` or `24 - index - 1`; advances a 24-cycle and a
/// 3-cycle wrap.
pub fn sub_4462f0(state: &mut GridState164, reset: i32, mode_7c4bf4: i32) -> i32 {
    let v1 = state.index_6711a4;
    let mut v2 = state.wrap_6711a8;
    if reset != 0 {
        state.wrap_6711a8 = 0;
        state.index_6711a4 = 0;
        return 1;
    }
    let color = grid_active_color(mode_7c4bf4);
    for i in 0..24usize {
        state.counts_676054[i] = 0;
        let shifted = (i + 12) % 24;
        state.colors_675ff4[i] = if shifted == v1 as usize || shifted == (24 - v1 - 1) as usize {
            color
        } else {
            GRID_DARK_COLOR
        };
    }
    let v4 = (v1 + 1) % 24;
    if v4 == 0 {
        v2 = (v2 + 1) % 3;
    }
    let v3 = v2 | v4;
    state.wrap_6711a8 = v2;
    state.index_6711a4 = v4;
    v3
}

/// `sub_4463E0`: clears all counts and lights columns `index` and
/// `(index + 12) % 24`; advances a 24-cycle and a 3-cycle wrap.
pub fn sub_4463e0(state: &mut GridState164, reset: i32, mode_7c4bf4: i32) -> i32 {
    let v1 = state.index_6711ac;
    let mut v2 = state.wrap_6711b0;
    if reset != 0 {
        state.wrap_6711b0 = 0;
        state.index_6711ac = 0;
        return 1;
    }
    let color = grid_active_color(mode_7c4bf4);
    for i in 0..24usize {
        state.counts_676054[i] = 0;
        state.colors_675ff4[i] = if v1 as usize == i || (v1 + 12) as usize % 24 == i {
            color
        } else {
            GRID_DARK_COLOR
        };
    }
    let v4 = (v1 + 1) % 24;
    if v4 == 0 {
        v2 = (v2 + 1) % 3;
    }
    let v3 = v2 | v4;
    state.wrap_6711b0 = v2;
    state.index_6711ac = v4;
    v3
}

/// One 24-byte mobile-event record appended by `sub_448540`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EventRecord164 {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: i32,
    pub field_14: u32,
}

/// The eight-record store at `result + 2112` plus its count at `result + 2108`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventBucket164 {
    pub records: [EventRecord164; 8],
    pub count_2108: u32,
}

/// `sub_448540`: appends one record while the count is below 8, clamping the
/// float `a6` to `[0, 10]` and storing `round_ties_even(a6 * 65536.0)` at
/// offset +16. Returns whether a record was added.
pub fn sub_448540(
    bucket: &mut EventBucket164,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: f32,
    a7: u32,
) -> bool {
    if bucket.count_2108 >= 8 {
        return false;
    }
    let clamped = if a6 < 0.0 {
        0.0
    } else if a6 > 10.0 {
        10.0
    } else {
        a6
    };
    let scaled = (clamped * 65536.0_f32).round_ties_even() as i32;
    let index = bucket.count_2108 as usize;
    bucket.records[index] = EventRecord164 {
        field_00: a2,
        field_04: a4,
        field_08: a3,
        field_0c: a5,
        field_10: scaled,
        field_14: a7,
    };
    bucket.count_2108 += 1;
    true
}

/// Draft state of `sub_44DEF0` (0x44DEF0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DraftState164 {
    pub prev_60: i32,
    pub target_62: i32,
    pub counter_128: i32,
    pub counter_127: i32,
}

/// `sub_44DEF0`: with `v6 = total / 3` and `v7 = 2 * v6`, detects the two
/// threshold crossings when `target != prev`, optionally negates the direction
/// (`dword_7C4CF0`), and updates the two counters. Returns `Some` where the
/// retail routine returns a numeric field (the target or old value), and
/// `None` where it returns the state pointer after updating a counter.
pub fn sub_44def0(
    state: &mut DraftState164,
    total_65a9d0: u32,
    invert_7c4cf0: bool,
) -> Option<i32> {
    let v4 = state.target_62;
    let v5 = state.prev_60;
    let v6 = (total_65a9d0 / 3) as i32;
    let v7 = 2 * v6;
    if v4 != v5 {
        state.prev_60 = v4;
        let mut action: Option<i32> = None;
        if v4 >= v6 || v5 <= v7 {
            if v4 <= v7 {
                return Some(v4);
            }
            if v5 >= v6 {
                return Some(v5);
            }
            action = Some(-1);
        } else {
            action = Some(1);
        }
        if let Some(mut v8) = action {
            if invert_7c4cf0 {
                v8 = -v8;
            }
            if v8 <= 0 {
                state.counter_128 += 1;
            } else if state.counter_128 != 0 {
                state.counter_128 -= 1;
            } else {
                state.counter_127 += 1;
            }
        }
        return None;
    }
    Some(v4)
}

/// One racer entry for the two stable insertion sorts of `sub_44EE00`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortRacer164 {
    pub id: u32,
    pub key_248: i32,
    pub key_244: i32,
}

fn insertion_sort_by_key(order: &mut [u32], racers: &[SortRacer164], primary_key: bool) {
    for i in 1..order.len() {
        let id = order[i];
        let key = racers.iter().find(|r| r.id == id).map_or(0, |r| {
            if primary_key {
                r.key_248
            } else {
                r.key_244
            }
        });
        let mut j = i;
        while j > 0 {
            let prev_id = order[j - 1];
            let prev_key = racers.iter().find(|r| r.id == prev_id).map_or(0, |r| {
                if primary_key {
                    r.key_248
                } else {
                    r.key_244
                }
            });
            if key < prev_key {
                order[j] = prev_id;
                j -= 1;
            } else {
                break;
            }
        }
        order[j] = id;
    }
}

/// `sub_44EE00`: stable insertion-sorts the main racer list by field +248,
/// reverses it when `dword_7C4CF0 != 0`, writes the resulting index into each
/// racer's field +500, then stable-sorts the second list by field +244.
pub fn sub_44ee00(
    main_order: &mut [u32],
    secondary_order: &mut [u32],
    racers: &[SortRacer164],
    reverse_7c4cf0: bool,
    field_500: &mut [i32],
) {
    insertion_sort_by_key(main_order, racers, true);
    if reverse_7c4cf0 {
        main_order.reverse();
    }
    for (i, id) in main_order.iter().enumerate() {
        if let Some(index) = racers.iter().position(|r| r.id == *id) {
            if let Some(rank) = field_500.get_mut(index) {
                *rank = i as i32;
            }
        }
    }
    insertion_sort_by_key(secondary_order, racers, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node0_bounds() -> TrackBounds164 {
        TrackBounds164 {
            f48: f32::from_bits(0x419d_c33f),
            f52: f32::from_bits(0x419d_c33f),
            f56: 4.5,
            f60: 4.5,
            int68: 1,
            int72: 1,
        }
    }

    #[test]
    fn grade_thresholds_match_retail_constants() {
        for (limit, expected) in [(1.7, 2), (1.2, 1), (1.0, 0), (0.9, -1), (0.8, -2)] {
            let r = sub_4070a0(1.0, limit);
            assert_eq!(r.grade_704, expected);
            assert_eq!(r.flag_816, 1);
        }
        // pairfinal constants at 0x5911DF..0x5911F7: 1.6, 1.1, 0.95, 0.85.
        assert_eq!(sub_4070a0(2.0, 1.6).grade_704, -2);
        assert_eq!(sub_4070a0(2.0, 2.25).grade_704, 1);
    }

    #[test]
    fn ai_slot_presets_match_pairfinal_slot1() {
        let mut slots = [AiSlot164::default(); 2];
        let mut blocked = AiSlot164::default();
        blocked.field_58c = 7;
        slots[0] = blocked;
        assert_eq!(sub_40a2f0(&mut slots, 0, true, 2, 1), None);
        assert_eq!(slots[0].head_5a0, 0);
        assert_eq!(slots[0].field_58c, 7);
        assert_eq!(sub_40a2f0(&mut slots, 1, false, 2, 1), Some(3));
        // pairfinal record at 0x5CC5A4: 0x3F70A3D7, 0, 60, 96, 3, 0.
        assert_eq!(slots[1].field_58c, 0x3f70_a3d7);
        assert_eq!(slots[1].field_590, 0);
        assert_eq!(slots[1].field_594, 60);
        assert_eq!(slots[1].field_598, 96);
        assert_eq!(slots[1].field_59c, 3);
        assert_eq!(slots[1].head_5a0, 0);
        assert_eq!(sub_40a2f0(&mut slots, 1, false, 2, 2), Some(2));
    }

    #[test]
    fn event_queue_consumes_due_nodes_and_recycles() {
        let mut queue = EventQueue164 {
            heads: vec![Some(0), None],
            nodes: vec![
                EventNode164 {
                    due_tick: 559,
                    kind: 1,
                    next: Some(1),
                },
                EventNode164 {
                    due_tick: 600,
                    kind: 2,
                    next: None,
                },
            ],
            free_head: None,
        };
        let mut indicator = 0u8;
        // pairfinal dword_853B5C == 0x22F == 559.
        assert_eq!(sub_40ad80(&mut queue, 0, 559, &mut indicator), Some(0));
        assert_eq!(indicator, 1);
        assert_eq!(queue.heads[0], Some(1));
        assert_eq!(queue.free_head, Some(0));
        assert_eq!(queue.nodes[0].next, None);
        assert_eq!(sub_40ad80(&mut queue, 0, 559, &mut indicator), None);
        assert_eq!(indicator, 1);
        assert_eq!(sub_40ad80(&mut queue, 0, 600, &mut indicator), Some(1));
        assert_eq!(indicator, 0);
        assert_eq!(queue.heads[0], None);
        assert_eq!(queue.nodes[1].next, Some(0));
        assert_eq!(queue.free_head, Some(1));
    }

    #[test]
    fn ranking_leader_and_state_match_pairfinal_inputs() {
        let mut globals = RankingGlobals164 {
            leader: Some(0),
            other_count: 7,
            state_5cca18: 0,
        };
        let mut entries = [RankingEntry164 {
            metric_244: 0,
            flags_504: 0,
        }];
        sub_40b240(1, 1, &mut entries, &[1, 2, 3, 4, 5, 6, 7], &mut globals);
        assert_eq!(globals.leader, Some(0));
        assert_eq!(globals.other_count, 7);
        assert_eq!(globals.state_5cca18, 0);

        globals.other_count = 2;
        let mut entries = [
            RankingEntry164 {
                metric_244: 5,
                flags_504: 0x20,
            },
            RankingEntry164 {
                metric_244: 5,
                flags_504: 0,
            },
        ];
        sub_40b240(2, 1, &mut entries, &[7, 8], &mut globals);
        assert_eq!(entries[0].metric_244, 1);
        assert_eq!(globals.leader, Some(1));
        assert_eq!(globals.state_5cca18, 2);

        let mut entries = [
            RankingEntry164 {
                metric_244: 5,
                flags_504: 0,
            },
            RankingEntry164 {
                metric_244: 4,
                flags_504: 0,
            },
        ];
        sub_40b240(2, 1, &mut entries, &[7, 1], &mut globals);
        assert_eq!(globals.leader, Some(0));
        assert_eq!(globals.state_5cca18, 1);
    }

    #[test]
    fn camera_hold_uses_pairfinal_tick_559() {
        let mut s = CameraHold164::default();
        sub_40cf60(&mut s, 0, 100, 559);
        assert_eq!(s.state_2100, 1);
        assert_eq!(s.timestamp_2096, 659);
        assert_eq!(s.flags_1448 & 0x40, 0x40);
        sub_40cf60(&mut s, 2, 0, 600);
        assert_eq!(s.state_2100, 1);
        sub_40cf60(&mut s, 2, 0, 659);
        assert_eq!(s.state_2100, 0);
        sub_40cf60(&mut s, 0, 0, 700);
        assert_eq!(s.state_2100, 1);
        assert_eq!(s.flags_1448 & 0x40, 0);
        sub_40cf60(&mut s, 1, 0, 700);
        assert_eq!(s.state_2100, 0);
        assert_eq!(s.flags_1448 & 0x40, 0);
    }

    #[test]
    fn lane_check_uses_pairfinal_node0_bounds() {
        let mut table = vec![node0_bounds(); 22];
        table[0] = node0_bounds();
        // pairfinal node 0: int68=1, int72=1, f56=f60=4.5; bound +/- 4.5.
        // The bounds are compared after multiplying by 65536: +/-4.5 world
        // units become +/-4.5 scaled, so feed the small track-space values.
        let valid = sub_4105a0(0, 3.0e-5, 2.0e-5, 0, 1087, &table);
        assert_eq!(valid.field_2052, 11.0);
        assert!(!valid.flip_2055);
        let invalid = sub_4105a0(0, 10.0, 1.0, 0, 1087, &table);
        assert_eq!(invalid.field_2052, 0.0);
        let blocked_node = sub_4105a0(21, 1.0, 2.0, 0, 1087, &table);
        assert_eq!(blocked_node.field_2052, 0.0);
        let flipped = sub_4105a0(0, 3.0e-5, 2.0e-5, 1, 20, &table);
        assert_eq!(flipped.field_2052, 11.0);
        assert!(flipped.flip_2055);
    }

    #[test]
    fn beat_progress_matches_pairfinal_fixed_point_steps() {
        let mut state = BeatState164 {
            accumulator_5b2c44: 0xb597,
            step_5b2c48: 0x04df_7493,
            score_689dbc: 0xace2_b597,
        };
        assert_eq!(sub_410be0(&mut state, 0, 0), 0);
        assert_eq!(state.accumulator_5b2c44, 0xb597);
        assert_eq!(sub_410be0(&mut state, 3, 1), 1);
        assert_eq!(state.accumulator_5b2c44, 0xb1b5);
        assert_eq!(state.score_689dbc, 0xace2_b597);
        assert_eq!(sub_410be0(&mut state, 3, 1), 2);
        assert_eq!(state.accumulator_5b2c44, 0x0eef);
        assert_eq!(sub_410be0(&mut state, 3, 1), 3);
        assert_eq!(state.accumulator_5b2c44, 0xdf3d);
    }

    #[test]
    fn overtaking_flag_uses_pairfinal_slot_table() {
        let slots = [(0x665e90, 3), (0x666964, 6), (0, 10)];
        // pairfinal 0x5CCE38 = [3, 6, 10], 0x5CCE2C = [0x665E90, 0x666964, 0].
        assert!(sub_411f30(5, 1, 0, 0x665e90, 0, &slots));
        assert!(!sub_411f30(5, 1, 0, 0x666964, 0, &slots));
        assert!(!sub_411f30(2, 1, 0, 0x665e90, 0, &slots));
        assert!(!sub_411f30(5, 0, 0, 0x665e90, 0, &slots));
        assert!(!sub_411f30(5, 1, 0, 0x665e90, 1, &slots));
    }

    #[test]
    fn assignment_counts_select_least_populated_racer() {
        let vehicles = [
            VehicleAssignment164 {
                flags_1448: 0,
                racer_tag_1660: 10,
            },
            VehicleAssignment164 {
                flags_1448: 0,
                racer_tag_1660: 10,
            },
            VehicleAssignment164 {
                flags_1448: 0,
                racer_tag_1660: 20,
            },
            VehicleAssignment164 {
                flags_1448: 4,
                racer_tag_1660: 20,
            },
        ];
        assert_eq!(sub_4188e0(&[10, 20], &vehicles, 999), 20);
        assert_eq!(sub_4188e0(&[0x661d98], &[], 0x661d98), 0x661d98);
        assert_eq!(sub_4188e0(&[], &vehicles, 77), 77);
    }

    #[test]
    fn position_counters_use_pairfinal_accumulators() {
        let mut counters = [1, -3, -3];
        let result = sub_4198e0(2, 0, 0, 0, -1, &mut counters);
        assert_eq!(result, Some(1));
        assert_eq!(counters, [2, -6, -3]);

        let mut counters = [1, -3, -3];
        let result = sub_4198e0(0, 7, 0, 0, -1, &mut counters);
        assert_eq!(result, Some(8));
        assert_eq!(counters, [2, -6, -6]);

        let mut counters = [1, -3, -3];
        assert_eq!(sub_4198e0(0, 7, 1, 0, -1, &mut counters), None);
        assert_eq!(counters, [1, -3, -3]);
    }

    #[test]
    fn position_from_sums_matches_pairfinal_counters() {
        let counters = PositionCounters164 {
            c0: [1, 0, 0, 0, 0, 0, 0, 0, -8, 0, 0, -6, 0, 0, 0],
            c1: [-3, 0, 0, 0, 0, 0, 0, 0, -7, 0, 0, -6, 0, 0, 0],
            c2: [-3, 0, 0, -30, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0],
        };
        let sums = (
            counters.c0.iter().sum::<i32>(),
            counters.c1.iter().sum::<i32>(),
            counters.c2.iter().sum::<i32>(),
        );
        assert_eq!(sums, (-13, -16, -28));
        assert_eq!(sub_41ab90(7, &counters), (6, 6));
        assert_eq!(sub_41ab90(0, &counters), (-1, 0));
    }

    #[test]
    fn track_offset_uses_pairfinal_node0_geometry() {
        let table = [node0_bounds()];
        let mut state = TrackOffsetState164 {
            field_144: 1.0,
            field_2056: 0.0,
            field_248: 0,
            flags_1449: 0,
            dword_5cce6c: 0,
        };
        sub_41ad10(&mut state, 6, &table);
        assert!((state.field_2056 + 2.25).abs() < 1e-5);
        sub_41ad10(&mut state, 5, &table);
        assert!((state.field_2056 + 5.5).abs() < 1e-5);
        sub_41ad10(&mut state, 8, &table);
        assert!((state.field_2056 - 5.5).abs() < 1e-5);
        state.dword_5cce6c = 2;
        state.flags_1449 = 2;
        sub_41ad10(&mut state, 6, &table);
        assert!((state.field_2056 + 4.25).abs() < 1e-5);
    }

    #[test]
    fn anchored_position_subtracts_pairfinal_node0_vector() {
        let point = [
            f32::from_bits(0xbf66_e200),
            f32::from_bits(0xbd4b_d000),
            f32::from_bits(0x3ff3_c880),
        ];
        let out = sub_41b7e0([2.0, 3.0, 4.0], 2.0, [1.0, 2.0, 3.0], point);
        assert!((out[0] - point[0]).abs() < 1e-6);
        assert!((out[1] - (point[1] + 1.0)).abs() < 1e-6);
        assert!((out[2] - (point[2] + 2.0)).abs() < 1e-6);
        assert_eq!(
            sub_41b7e0([1.0, 2.0, 3.0], 0.5, [2.0, 4.0, 6.0], [10.0, 20.0, 30.0]),
            [10.0, 20.0, 30.0]
        );
    }

    #[test]
    fn free_ride_parameter_table_uses_pairfinal_mode0() {
        let mode0 = sub_41c6a0(0);
        assert_eq!(mode0.count, 6);
        assert_eq!(mode0.value, -25.0);
        assert_eq!(mode0.tail, [0, 0]);
        assert_eq!(sub_41c6a0(1).count, 374);
        assert_eq!(sub_41c6a0(1).value, 50.0);
        assert_eq!(sub_41c6a0(10).value, -200.0);
        assert_eq!(sub_41c6a0(99).count, 30);
        assert_eq!(sub_41c6a0(99).value, 80.0);
    }

    #[test]
    fn impact_parameter_table_matches_pairfinal_mode0() {
        assert_eq!(sub_41d290(0, false, false), (7, 50));
        assert_eq!(sub_41d290(0, true, false), (7, 250));
        assert_eq!(sub_41d290(0, true, true), (7, 650));
        assert_eq!(sub_41d290(18, false, false), (12, 20));
        assert_eq!(sub_41d290(99, false, false), (8, 40));
        // pairfinal 0x5CCF40 == 7, 0x5CCF44 == 50.
        assert_eq!(sub_41d290(0, false, false), (7, 50));
    }

    #[test]
    fn df60_deadline_window_uses_pairfinal_node0() {
        assert!(!sub_41df60(6, 1, 1, 0));
        assert!(!sub_41df60(4, 1, 1, 0));
        assert!(sub_41df60(3, 1, 1, 0));
        assert!(!sub_41df60(9, 1, 1, 0));
        assert!(sub_41df60(10, 1, 1, 0));
        assert!(sub_41df60(14, 1, 1, 0));
        assert!(!sub_41df60(14, 1, 1, 2));
    }

    #[test]
    fn track_height_query_matches_pairfinal_node0() {
        let e = node0_bounds();
        assert!((sub_41e0d0(6, &e, 1.0) + 2.25).abs() < 1e-5);
        assert!((sub_41e0d0(5, &e, 1.0) + 5.5).abs() < 1e-5);
        assert!((sub_41e0d0(8, &e, 1.0) - 5.5).abs() < 1e-5);
        assert!((sub_41e0d0(6, &e, 19.0) + 0.72).abs() < 1e-3);
    }

    #[test]
    fn watchdog_resets_mode2_when_flag_is_clear() {
        assert_eq!(sub_41f3a0(2, 0), 0);
        assert_eq!(sub_41f3a0(2, 0x20000), 2);
        assert_eq!(sub_41f3a0(1, 0), 1);
        assert_eq!(sub_41f3a0(0, 0), 0);
    }

    #[test]
    fn watchdog_flag_test_is_0x20000() {
        assert!(!sub_41f3c0(0));
        assert!(sub_41f3c0(0x20000));
        assert!(sub_41f3c0(0x20001));
        assert!(!sub_41f3c0(0x1ffff));
    }

    #[test]
    fn countdown_consumes_zero_tick_and_reports_callback() {
        assert_eq!(sub_421b80(-1), (-1, false));
        assert_eq!(sub_421b80(0), (-1, true));
        assert_eq!(sub_421b80(1), (0, false));
        assert_eq!(sub_421b80(5), (4, false));
    }

    #[test]
    fn audio_channel_matches_pairfinal_channel0_after_update() {
        assert_eq!(sub_42f190(None, 0, 10, 20, 0, 0, 0, 0, 0, 3), 3);
        let mut channel = AudioChannel164::default();
        let result = sub_42f190(Some(&mut channel), 0, 41, 31, 0, 0, 65536, 0, 0, 0);
        assert_eq!(result, 41);
        // pairfinal channel slot 0 at 0x5C2CFC8: 41, 0, 4096, 0, 16383, 30, 31.
        assert_eq!(
            channel,
            AudioChannel164 {
                field_04: 41,
                field_08: 0,
                field_0c: 4096,
                field_0e: 0,
                field_10: 16383,
                field_12: 30,
                field_16: 31,
            }
        );
        let mut channel = AudioChannel164::default();
        sub_42f190(Some(&mut channel), 0, 1, 2, 20, 40, 65536, 100, 1024, 0);
        assert_eq!(channel.field_08, 41);
        assert_eq!(channel.field_0c, 4096);
        assert_eq!(channel.field_0e, 100);
        assert_eq!(channel.field_10, 6143);
        assert_eq!(channel.field_12, 45);
        let mut channel = AudioChannel164::default();
        sub_42f190(Some(&mut channel), 1, 1, 2, 0, 0, 0, 123, 0, 1);
        assert_eq!(channel.field_0e, -16384);
        assert_eq!(channel.field_10, 16383);
        assert_eq!(channel.field_12, 30);
        assert_eq!(channel.field_16, 2);
    }

    #[test]
    fn particle_update_matches_retail_friction_constants() {
        let mut particles = [
            Particle164 {
                active: 1,
                kind_160: 2,
                field_24: 10.0,
                field_88: 20.0,
                field_424: 7.0,
                field_428: 10.0,
                field_456: 8.0,
            },
            Particle164 {
                active: 0,
                kind_160: 2,
                field_24: 10.0,
                field_88: 20.0,
                field_424: 7.0,
                field_428: 10.0,
                field_456: 8.0,
            },
            Particle164 {
                active: 1,
                kind_160: 1,
                field_24: 10.0,
                field_88: 20.0,
                field_424: 7.0,
                field_428: 10.0,
                field_456: 8.0,
            },
        ];
        sub_430f90(&mut particles);
        assert!((particles[0].field_24 - 11.0).abs() < 1e-5);
        assert!((particles[0].field_88 - 20.5).abs() < 1e-5);
        assert_eq!(particles[0].field_424, 0.0);
        assert_eq!(particles[0].field_428, 0.0);
        assert_eq!(particles[0].field_456, 0.0);
        assert_eq!(particles[1].field_24, 10.0);
        assert_eq!(particles[1].field_428, 10.0);
        assert_eq!(particles[2].field_24, 10.0);
        assert_eq!(particles[2].field_428, 0.0);
    }

    #[test]
    fn buffer_layout_uses_pairfinal_cursor() {
        let mut items = [
            BufferItem164 {
                size_24: 100,
                count_32: 5,
                count_44: 7,
                ..Default::default()
            },
            BufferItem164 {
                size_24: 0,
                count_32: 2,
                count_44: 3,
                ..Default::default()
            },
        ];
        let mut cursor = 0x05db_13f5u32;
        assert_eq!(sub_4325f0(2, &mut items, &mut cursor), Some(1));
        assert_eq!(items[0].field_28, 0x05db_13f5);
        assert_eq!(items[0].field_36, 0x05db_1459);
        assert_eq!(items[0].field_40, 0x05db_1495);
        assert_eq!(items[0].field_48, 0x05db_14a9);
        assert_eq!(items[1].field_28, 0);
        assert_eq!(items[1].field_36, 0x05db_1504);
        assert_eq!(items[1].field_40, 0x05db_151c);
        assert_eq!(items[1].field_48, 0x05db_1524);
        assert_eq!(cursor, 0x05db_154b);
        assert_eq!(sub_4325f0(0, &mut items, &mut cursor), None);
        assert_eq!(cursor, 0x05db_154b);
    }

    #[test]
    fn emitter_config_scales_case3_like_retail_constants() {
        let mut configs = [EmitterConfig164::default(); 2];
        let mut counter = 1;
        assert_eq!(sub_438c30(&mut counter, &mut configs, 3, 16), 1);
        assert_eq!(counter, 2);
        let c = configs[1];
        assert_eq!(c.field_00, 16);
        assert_eq!(c.field_04, 0);
        assert_eq!(c.field_08, 1);
        assert_eq!(c.field_14, -1);
        assert_eq!(c.field_18, -1);
        assert_eq!(c.field_1c, -327_680);
        assert_eq!(c.field_20, 0x960000);
        assert_eq!(c.field_24, 0x640000);
        assert_eq!(c.field_34, 2_621_440);
        assert_eq!(c.field_38, 0x500000);
        assert_eq!(c.field_28, -5.0);
        assert_eq!(c.field_2c, 150.0);
        assert_eq!(c.field_30, 100.0);
        assert_eq!(c.field_3c, 40.0);
        assert_eq!(c.field_40, 80.0);
        assert_eq!(c.field_44, 250);
        assert_eq!(c.field_48, 6);

        counter = 0;
        assert_eq!(sub_438c30(&mut counter, &mut configs, 0, 7), 0);
        let c = configs[0];
        assert_eq!(c.field_2c, 500.0);
        assert_eq!(c.field_30, 500.0);
        assert_eq!(c.field_3c, 110.0);
        assert_eq!(c.field_40, 150.0);
        assert_eq!(c.field_44, 2000);
        assert_eq!(c.field_48, 42);
    }

    #[test]
    fn quad_flags_match_pairfinal_split_constant() {
        let quad = [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 10.0],
            [0.0, 0.0, 10.0],
        ];
        assert_eq!(sub_4393e0([5.0, 0.0, 5.0], quad, 0x10, 1, 2), 0x10);
        assert_eq!(sub_4393e0([5.0, 0.0, -5.0], quad, 0x10, 1, 2), 0x11);
        assert_eq!(sub_4393e0([20.0, 0.0, 5.0], quad, 0x10, 1, 2), 0x12);
        assert_eq!(sub_4393e0([5.0, 0.0, -5.0], quad, 0x10, 1, 1), 0x10);
    }

    #[test]
    fn object_lookup_returns_secondary_pointer_plus_120() {
        let secondary = ObjectHeader164 {
            address: 0x65b030,
            kind: 2,
            selector_368: 0,
        };
        assert_eq!(sub_43acf0(None, Some(&secondary), &[], 0), 0x65b0a8);
        assert_eq!(sub_43acf0(None, None, &[], 0), 120);
        let primary = ObjectHeader164 {
            address: 0x1111,
            kind: 19,
            selector_368: 1,
        };
        let table = [0x900000, 0x900004, 0x900008, 0x90000c];
        assert_eq!(sub_43acf0(Some(&primary), None, &table, 1), 0x900084);
        let normal = ObjectHeader164 {
            address: 0x600000,
            kind: 5,
            selector_368: 0,
        };
        assert_eq!(
            sub_43acf0(Some(&normal), Some(&secondary), &[], 0),
            0x600078
        );
    }

    #[test]
    fn hud_template_copy_returns_pairfinal_secondary_object() {
        let template0: [i32; 24] = [
            -1_029_734_721,
            1_091_178_096,
            1_115_710_673,
            -1_089_072_265,
            885_522_432,
            -1_085_317_612,
            1_037_123_584,
            1_065_218_560,
            -1_114_148_864,
            1_062_057_984,
            -1_107_218_432,
            -1_089_150_464,
            1_084_753_139,
            1_082_834_541,
            1_120_732_189,
            -1_089_072_265,
            1_037_123_584,
            1_062_057_984,
            885_522_432,
            1_065_218_560,
            -1_107_218_432,
            -1_085_317_612,
            -1_114_148_864,
            -1_089_150_464,
        ];
        let templates = [template0, [0; 24]];
        let secondary = HudObject164 {
            address: 0x65b030,
            kind: 2,
            selector_368: 0,
            fields_5_7: [-1_029_734_721, 1_091_178_096, 1_115_710_673],
        };
        let (words, address) = sub_43c380(0, 0, &templates, None, Some(&secondary), None, &[], &[]);
        assert_eq!(words, template0);
        assert_eq!(address, 0x65b030);

        let synthetic = HudObject164 {
            address: 0x655555,
            kind: 2,
            selector_368: 0,
            fields_5_7: [7, 8, 9],
        };
        let (words, address) = sub_43c380(0, 0, &templates, None, Some(&synthetic), None, &[], &[]);
        assert_eq!(&words[..3], &[7, 8, 9]);
        assert_eq!(&words[3..], &template0[3..]);
        assert_eq!(address, 0x655555);

        let kind19 = HudObject164 {
            address: 0x700000,
            kind: 19,
            selector_368: 2,
            fields_5_7: [0, 0, 0],
        };
        let selector_source = HudObject164 {
            address: 0x710000,
            kind: 0,
            selector_368: 1,
            fields_5_7: [0, 0, 0],
        };
        let resolved = HudObject164 {
            address: 0x712345,
            kind: 3,
            selector_368: 0,
            fields_5_7: [1, 2, 3],
        };
        let lookup = [0, 0, 0x712345];
        let (words, address) = sub_43c380(
            0,
            0,
            &templates,
            Some(&kind19),
            None,
            Some(&selector_source),
            &lookup,
            &[resolved],
        );
        assert_eq!(&words[..3], &[1, 2, 3]);
        assert_eq!(address, 0x712345);
    }

    #[test]
    fn display_pool_selection_uses_retail_table() {
        let (assigned, slots) = sub_43c770(false, 0, 0, &[None, None], &[1, 2, 3]);
        assert!(!assigned);
        assert_eq!(slots, [None, None]);
        let mut table = vec![0u32; 27];
        table[25] = 10;
        table[26] = 20;
        let (assigned, slots) = sub_43c770(true, 0x20, 1, &[Some(25), Some(26)], &table);
        assert!(assigned);
        assert_eq!(
            slots,
            [Some(0x65a9f0 + 800 * 10), Some(0x65a9f0 + 800 * 20 + 400)]
        );
        assert_eq!(slots[0], Some(0x65c930));
        assert_eq!(slots[1], Some(0x65ea00));
        let (assigned, slots) = sub_43c770(true, 0x20, 0, &[Some(24), Some(26)], &table);
        assert!(!assigned);
        assert_eq!(slots, [None, None]);
    }

    #[test]
    fn driver_visual_events_match_retail_float_bits() {
        let mut out = DriverVisuals164::default();
        assert!(!sub_43c870(27, false, None, &mut out));
        assert_eq!(out, DriverVisuals164::default());
        assert!(sub_43c870(27, true, None, &mut out));
        assert_eq!(out.field_292, 6.0);
        assert_eq!(out.field_316, f32::from_bits(1_045_220_557));
        assert_eq!(out.field_320, 1);
        assert_eq!(out.field_312, 0);
        assert_eq!(out.field_324, 1);
        assert!(sub_43c870(28, true, None, &mut out));
        assert_eq!(out.field_344, 1.5);
        assert_eq!(out.field_348, f32::from_bits(1_000_593_162));
        assert_eq!(out.field_228, 1);
        assert!(sub_43c870(29, true, None, &mut out));
        assert_eq!(out.field_236, 1.0);
        assert_eq!(out.field_240, 4.0);
        assert_eq!(out.field_244, -5.0);
        assert_eq!(out.field_252, 0.25);
        assert_eq!(out.field_256, f32::from_bits(1_045_220_557));
        assert!(sub_43c870(30, true, None, &mut out));
        assert_eq!(out.field_260, f32::from_bits(1_083_808_154));
        assert_eq!(out.field_264, f32::from_bits(1_070_386_381));
        assert_eq!(out.field_268, f32::from_bits(1_083_808_154));
        assert_eq!(out.field_272, f32::from_bits(981_668_463));
        assert_eq!(out.field_276, -1);
        assert_eq!(out.field_280, 0);
        assert_eq!(out.field_284, 0);
        let source = DriverVisualSource164 {
            address: 0x661d98,
            position: [2.0, 3.0, 4.0],
            basis: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
        };
        assert!(sub_43c870(25, true, Some(&source), &mut out));
        assert_eq!(out.field_236, 2.0);
        assert_eq!(out.field_240, 3.0);
        assert_eq!(out.field_244, 4.0);
        assert!(sub_43c870(31, true, Some(&source), &mut out));
        assert_eq!(out.field_4, 0x661d98);
        assert_eq!(out.field_8, 0x661d98);
        assert_eq!(out.field_20, 2.0);
        assert_eq!(out.field_24, 3.0);
        assert_eq!(out.field_28, 4.0);
        assert_eq!(out.field_44, source.basis);
        assert!(sub_43c870(26, true, None, &mut out));
        assert_eq!(out.field_236, 0.0);
        assert_eq!(out.field_240, 0.5);
        assert_eq!(out.field_244, 2.5);
        assert_eq!(out.field_80, 0);
    }

    #[test]
    fn orbit_position_uses_pairfinal_tick_559() {
        assert_eq!(
            sub_43ebc0(0, [5.0, 2.0, 8.0], false, [10.0, 20.0, 30.0]),
            [10.0, 2.0, 8.0]
        );
        assert_eq!(
            sub_43ebc0(0, [5.0, 2.0, 8.0], true, [10.0, 20.0, 30.0]),
            [15.0, 20.0, 30.0]
        );
        let out = sub_43ebc0(559, [5.0, 2.0, 8.0], false, [0.0; 3]);
        assert!((out[0] - 4.2815246).abs() < 1e-4);
        assert!((out[1] - 3.9792440).abs() < 1e-4);
        assert!((out[2] - 15.9169760).abs() < 1e-4);
    }

    #[test]
    fn direction_transform_matches_retail_axis_switch() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let t = [10.0, 20.0, 30.0];
        assert_eq!(
            sub_43ed80([1.0, 2.0, 3.0], 0, &identity, t),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(
            sub_43ed80([1.0, 2.0, 3.0], 1, &identity, t),
            [11.0, 22.0, 27.0]
        );
        assert_eq!(
            sub_43ed80([1.0, 2.0, 3.0], 2, &identity, t),
            [7.0, 22.0, 30.0]
        );
        assert_eq!(
            sub_43ed80([1.0, 2.0, 3.0], 3, &identity, t),
            [13.0, 22.0, 30.0]
        );
    }

    #[test]
    fn spin_update_uses_pairfinal_tick_4066() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut state = SpinState164 {
            last_tick_288: 4064,
            counter_280: 0,
            phase_284: 0.0,
            amp_cos_260: 4.8,
            base_y_264: 1.6,
            amp_z_268: 4.8,
            position: [1.0, 2.0, 3.0],
        };
        assert!(sub_43f4a0(4066, 0, 0, &identity, &mut state));
        assert_eq!(state.last_tick_288, 4066);
        assert!((state.phase_284 - 0.001).abs() < 1e-7);
        assert!((state.position[0] - 5.7999053).abs() < 1e-4);
        assert!((state.position[1] - 3.6062831).abs() < 1e-4);
        assert!((state.position[2] - 3.0301591).abs() < 1e-4);
        let saved = state;
        assert!(!sub_43f4a0(4066, 0, 0, &identity, &mut state));
        assert_eq!(state, saved);
        let mut state2 = SpinState164 {
            last_tick_288: 4064,
            counter_280: 0,
            phase_284: 0.0,
            amp_cos_260: 4.8,
            base_y_264: 1.6,
            amp_z_268: 4.8,
            position: [1.0, 2.0, 3.0],
        };
        assert!(sub_43f4a0(4066, 0, -1, &identity, &mut state2));
        assert!((state2.phase_284 + 0.001).abs() < 1e-7);
    }

    #[test]
    fn rule_flags_match_pairfinal_mode0_inputs() {
        let r = sub_4429f0(0, 0, 7, 1, 0xaa, 0xaa);
        assert_eq!(r.lhs_flags, 0xab);
        assert_eq!(r.rhs_flags, 0xab);
        assert_eq!(r.numeric, None);
        let r = sub_4429f0(0, 1, 7, 1, 0xfe, 0x80);
        assert_eq!(r.lhs_flags, 0xfe);
        assert_eq!(r.rhs_flags, 0);
        assert_eq!(r.numeric, Some(9));
        let r = sub_4429f0(3, 0, 7, 1, 0xff, 0xff);
        assert_eq!(r.lhs_flags, 0xfe);
        assert_eq!(r.rhs_flags, 0x7e);
        assert_eq!(r.numeric, None);
        let r = sub_4429f0(0, 4, 7, 3, 0, 0);
        assert_eq!(r.numeric, Some(10));
    }

    #[test]
    fn reset_block_preserves_141_and_172_and_sets_512() {
        let mut words = [0xdead_beefu32; 44];
        sub_4442a0(&mut words, 0x200);
        assert_eq!(words[5], 0x200);
        assert_eq!(words[6], 0xdead_beef);
        assert_eq!(words[37], 0xdead_beef);
        for (i, word) in words.iter().enumerate() {
            if i != 5 && i != 6 && i != 37 {
                assert_eq!(*word, 0, "index {i}");
            }
        }
    }

    #[test]
    fn grid_nodes_match_pairfinal_road_node_sequence() {
        let mut left_speed = vec![4.0f32; 1087];
        let mut right_speed = vec![4.0f32; 1087];
        left_speed[1086] = 4.5;
        right_speed[1086] = 4.5;
        let (nodes, offsets) = sub_444700(1087, 7, 1, false, &left_speed, &right_speed);
        assert_eq!(nodes, [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]);
        assert_eq!(offsets, [-2.5, 2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.75]);
        let left_speed = vec![4.0f32; 64];
        let right_speed = vec![4.0f32; 64];
        let (nodes, offsets) = sub_444700(10, 7, 1, true, &left_speed, &right_speed);
        assert_eq!(nodes, [22, 19, 16, 13, 10, 7, 4, 1]);
        assert_eq!(offsets, [-2.5, 2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.5]);
    }

    #[test]
    fn dispatch_table_matches_pairfinal_callback_slots() {
        let mut d = RacerDispatch164::default();
        sub_4451c0(&mut d, 0, 0, 0, 1, 7, 1);
        assert_eq!(
            d.slots,
            [
                0x4f4310, 0x512d00, 0x460a90, 0x52b400, 0x502370, 0x4f64e0, 0x4f6850, 0x4f7020,
                0x45e2b0, 0x44ddd0,
            ]
        );
        // pairfinal player: input_update_function = 0x512D00, driving = 0x460A90.
        assert_eq!(d.slots[1], 0x512d00);
        assert_eq!(d.slots[2], 0x460a90);
        let mut ai = RacerDispatch164::default();
        ai.byte_504 = 2;
        sub_4451c0(&mut ai, 0, 0, 0, 1, 7, 1);
        assert_eq!(ai.slots[1], 0);
        assert_eq!(ai.slots[2], 0x4123a0);
        let mut ai16 = RacerDispatch164::default();
        ai16.byte_504 = 0x12;
        sub_4451c0(&mut ai16, 0, 0, 0, 1, 7, 1);
        assert_eq!(ai16.slots[2], 0x419300);
        let mut ai32 = RacerDispatch164::default();
        ai32.byte_504 = 0x22;
        sub_4451c0(&mut ai32, 0, 0, 0, 1, 7, 1);
        assert_eq!(ai32.slots[2], 0x404cc0);
        let mut leader = RacerDispatch164 {
            byte_504: 0,
            field_488: 1,
            ..Default::default()
        };
        sub_4451c0(&mut leader, 2, 0, 1, 1, 7, 0);
        assert_eq!(leader.byte_505 & 2, 2);
        assert_eq!(leader.slots[2], 0x418020);
        assert_eq!(leader.slots[4], 0x40ff70);
        assert_eq!(leader.slots[6], 0x4f68b0);
        assert_eq!(leader.slots[7], 0x4f7040);
        let mut no_leader = RacerDispatch164 {
            field_488: 1,
            ..Default::default()
        };
        sub_4451c0(&mut no_leader, 2, 0, 1, 1, 7, 1);
        assert_eq!(no_leader.byte_505, 0);
        assert_eq!(no_leader.slots[2], 0x460a90);
    }

    #[test]
    fn flashing_ring_sets_symmetric_columns() {
        let mut state = GridState164::default();
        state.counts_676054[0] = 99;
        assert_eq!(sub_445f10(&mut state, 0, 0), 1);
        assert_eq!(state.index_671188, 1);
        assert_eq!(state.counts_676054, [0; 24]);
        assert_eq!(state.colors_675ff4[11], -6_316_033);
        assert_eq!(state.colors_675ff4[12], -6_316_033);
        assert_eq!(state.colors_675ff4[10], 0);
        state.counts_676054[3] = 5;
        assert_eq!(sub_445f10(&mut state, 1, 0), 1);
        assert_eq!(state.index_671188, 0);
        assert_eq!(state.counts_676054[3], 5);
        let mut state = GridState164::default();
        assert_eq!(sub_445f10(&mut state, 0, 3), 1);
        assert_eq!(state.colors_675ff4[11], -65536);
        assert_eq!(state.colors_675ff4[12], -65536);
    }

    #[test]
    fn column_count_cycle_uses_16_4_modulus() {
        let mut state = GridState164::default();
        assert_eq!(sub_446040(&mut state, 0, 0), 1);
        assert_eq!(state.counts_676054, [3; 24]);
        assert_eq!(state.colors_675ff4, [-6_316_033; 24]);
        assert_eq!(state.index_671190, 1);
        assert_eq!(state.wrap_671194, 0);
        let mut state = GridState164 {
            index_671190: 15,
            ..Default::default()
        };
        assert_eq!(sub_446040(&mut state, 0, 0), 1);
        assert_eq!(state.counts_676054, [0; 24]);
        assert_eq!(state.colors_675ff4, [-13_684_865; 24]);
        assert_eq!(state.index_671190, 0);
        assert_eq!(state.wrap_671194, 1);
    }

    #[test]
    fn column_index_cycle_uses_shifted_pattern() {
        let mut state = GridState164::default();
        assert_eq!(sub_446120(&mut state, 0, 0), 1);
        assert_eq!(state.counts_676054, [0; 24]);
        assert_eq!(state.colors_675ff4, [-13_684_865; 24]);
        assert_eq!(state.index_671198, 1);
        let mut state = GridState164 {
            index_671198: 12,
            ..Default::default()
        };
        assert_eq!(sub_446120(&mut state, 0, 0), 13);
        assert_eq!(state.counts_676054, [3; 24]);
        assert_eq!(state.colors_675ff4, [-6_316_033; 24]);
        assert_eq!(state.index_671198, 13);
    }

    #[test]
    fn diagonal_cycle_sets_two_cells() {
        let mut state = GridState164::default();
        assert_eq!(sub_4462f0(&mut state, 0, 0), 1);
        assert_eq!(state.counts_676054, [0; 24]);
        for (i, &color) in state.colors_675ff4.iter().enumerate() {
            let expected = if i == 11 || i == 12 {
                -6_316_033
            } else {
                -13_684_865
            };
            assert_eq!(color, expected, "index {i}");
        }
        assert_eq!(state.index_6711a4, 1);
        let mut state = GridState164 {
            index_6711a4: 6,
            ..Default::default()
        };
        assert_eq!(sub_4462f0(&mut state, 0, 0), 7);
        assert_eq!(state.colors_675ff4[5], -6_316_033);
        assert_eq!(state.colors_675ff4[18], -6_316_033);
        assert_eq!(state.colors_675ff4[11], -13_684_865);
        assert_eq!(state.colors_675ff4[12], -13_684_865);
    }

    #[test]
    fn double_column_cycle_sets_two_cells() {
        let mut state = GridState164::default();
        assert_eq!(sub_4463e0(&mut state, 0, 0), 1);
        assert_eq!(state.counts_676054, [0; 24]);
        for (i, &color) in state.colors_675ff4.iter().enumerate() {
            let expected = if i == 0 || i == 12 {
                -6_316_033
            } else {
                -13_684_865
            };
            assert_eq!(color, expected, "index {i}");
        }
        let mut state = GridState164 {
            index_6711ac: 6,
            ..Default::default()
        };
        assert_eq!(sub_4463e0(&mut state, 0, 0), 7);
        assert_eq!(state.colors_675ff4[6], -6_316_033);
        assert_eq!(state.colors_675ff4[18], -6_316_033);
        assert_eq!(state.colors_675ff4[0], -13_684_865);
        assert_eq!(state.colors_675ff4[12], -13_684_865);
    }

    #[test]
    fn event_record_clamps_and_fixed_point_uses_65536() {
        let mut bucket = EventBucket164::default();
        assert!(sub_448540(
            &mut bucket,
            0x1111_1111,
            0x3333_3333,
            0x2222_2222,
            0x4444_4444,
            0.3,
            0x5555_5555
        ));
        assert_eq!(bucket.count_2108, 1);
        let r = bucket.records[0];
        assert_eq!(r.field_00, 0x1111_1111);
        assert_eq!(r.field_04, 0x2222_2222);
        assert_eq!(r.field_08, 0x3333_3333);
        assert_eq!(r.field_0c, 0x4444_4444);
        assert_eq!(r.field_10, 19661);
        assert_eq!(r.field_14, 0x5555_5555);
        assert!(sub_448540(&mut bucket, 1, 2, 3, 4, 15.0, 5));
        assert_eq!(bucket.records[1].field_10, 655360);
        assert!(sub_448540(&mut bucket, 1, 2, 3, 4, -4.0, 5));
        assert_eq!(bucket.records[2].field_10, 0);
        while bucket.count_2108 < 8 {
            assert!(sub_448540(&mut bucket, 0, 0, 0, 0, 1.0, 0));
        }
        assert!(!sub_448540(&mut bucket, 0, 0, 0, 0, 1.0, 0));
        assert_eq!(bucket.count_2108, 8);
        assert_eq!(bucket.records[7].field_10, 65536);
    }

    #[test]
    fn draft_thresholds_use_pairfinal_1087_total() {
        let mut state = DraftState164 {
            prev_60: 800,
            target_62: 300,
            counter_128: 2,
            counter_127: 5,
        };
        assert_eq!(sub_44def0(&mut state, 1087, false), None);
        assert_eq!(state.prev_60, 300);
        assert_eq!(state.counter_128, 1);
        assert_eq!(state.counter_127, 5);
        let mut state = DraftState164 {
            prev_60: 300,
            target_62: 800,
            counter_128: 0,
            counter_127: 0,
        };
        assert_eq!(sub_44def0(&mut state, 1087, false), None);
        assert_eq!(state.counter_128, 1);
        assert_eq!(state.counter_127, 0);
        let mut state = DraftState164 {
            prev_60: 300,
            target_62: 800,
            counter_128: 0,
            counter_127: 0,
        };
        assert_eq!(sub_44def0(&mut state, 1087, true), None);
        assert_eq!(state.counter_128, 0);
        assert_eq!(state.counter_127, 1);
        let mut state = DraftState164 {
            prev_60: 800,
            target_62: 724,
            counter_128: 4,
            counter_127: 4,
        };
        assert_eq!(sub_44def0(&mut state, 1087, false), Some(724));
        assert_eq!(state.prev_60, 724);
        assert_eq!(state.counter_128, 4);
        assert_eq!(state.counter_127, 4);
    }

    #[test]
    fn stable_sort_matches_pairfinal_racer_order() {
        let ids = [
            0x661d98u32,
            0x66286c,
            0x663340,
            0x663e14,
            0x6648e8,
            0x6653bc,
            0x665e90,
            0x666964,
        ];
        let keys_248 = [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
        let racers: Vec<SortRacer164> = ids
            .iter()
            .enumerate()
            .map(|(i, &id)| SortRacer164 {
                id,
                key_248: keys_248[i],
                key_244: 0,
            })
            .collect();
        let mut main = ids.to_vec();
        let mut secondary = ids.to_vec();
        let mut field_500 = [99i32; 8];
        sub_44ee00(&mut main, &mut secondary, &racers, false, &mut field_500);
        assert_eq!(main, ids);
        assert_eq!(secondary, ids);
        assert_eq!(field_500, [0, 1, 2, 3, 4, 5, 6, 7]);
        // pairfinal field +500 is exactly this 0..7 sequence.

        let mut main = ids.to_vec();
        let mut secondary = ids.to_vec();
        let mut field_500 = [99i32; 8];
        sub_44ee00(&mut main, &mut secondary, &racers, true, &mut field_500);
        assert_eq!(
            main,
            [
                0x666964u32,
                0x665e90,
                0x6653bc,
                0x6648e8,
                0x663e14,
                0x663340,
                0x66286c,
                0x661d98
            ]
        );
        assert_eq!(secondary, ids);
        assert_eq!(field_500, [7, 6, 5, 4, 3, 2, 1, 0]);
    }
}
