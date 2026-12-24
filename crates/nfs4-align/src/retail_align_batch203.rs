//! Retail 4.50 alignment batch 203 (`0x00414710..0x0047D2F0`).
//!
//! Every item restates a Hex-Rays body from `re/decompiled/all/*.c` for an
//! inventory entry that was `untouched`, non-library, non-thunk and
//! `decompiled_ok`.  Calls are modelled as a deterministic [`RetailCall`]
//! trace instead of running retail code.  [`UNINIT`] marks an operand
//! Hex-Rays leaves undefined and [`STACK`] a local buffer address.  A pointer
//! to a stack buffer or struct member is represented by its base plus the
//! constant byte offset, so the constants can be asserted numerically.

#![allow(dead_code)]

/// Operand that Hex-Rays leaves undefined (uninitialised register/local).
pub const UNINIT: i32 = i32::MIN;
/// Marker for a pointer to a local stack buffer whose address is not a
/// retail constant.
pub const STACK: i32 = i32::MIN + 1;

/// One external call made by a modelled body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetailCall {
    pub target: u32,
    pub args: Vec<i32>,
}

fn call(target: u32, args: &[i32]) -> RetailCall {
    RetailCall {
        target,
        args: args.to_vec(),
    }
}

/// `sub_414710` (0x00414710): if `sub_4132E0(1)` is zero, reset
/// `sub_413EF0(0)`, play random sound 118 against `*(a1+488)` and finish
/// `sub_413330(0,0,opaque,0)`.  Returns the probe result either way.
pub fn sub_414710(probe_1: i32, a1_field_488: i32) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0041_32E0, &[1])];
    if probe_1 == 0 {
        out.push(call(0x0041_3EF0, &[0]));
        out.push(call(0x0041_3A80, &[0, 0, 0, 118, a1_field_488]));
        out.push(call(0x0041_3330, &[0, 0, UNINIT, 0]));
    }
    (probe_1, out)
}

/// `sub_414F00` (0x00414F00): `dword_87EE74 + 3 < 14` gate; the first audio
/// entry is cleared for `a1`, sound 46 is chosen only when the racer at
/// `*(a1+1456)` has flag bit0 and state 684 == 4, otherwise sound 45.
pub fn sub_414f00(
    a1: i32,
    level: i32,
    entry_exists: i32,
    racer_504: i32,
    racer_684: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 3;
    if result < 14 {
        out.push(call(0x0041_3E80, &[a1]));
        if entry_exists != 0 {
            out.push(call(0x0041_3DA0, &[a1, 0]));
        }
        let code = if racer_504 & 1 != 0 && racer_684 == 4 {
            46
        } else {
            45
        };
        out.push(call(0x0041_3550, &[0, 1, a1, code]));
        out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
        out.push(call(0x0041_3DA0, &[a1, 1]));
        out.push(call(0x0041_3330, &[0, 0, UNINIT, a1]));
    }
    (result, out)
}

/// `sub_414FA0` (0x00414FA0): `dword_87EE74 + 4 < 14` gate.  Plays 43, takes
/// the sensor value from `sub_41D060` (passed through a stack cell), then
/// either closes entry 1 or, while the second gate `< 14` still holds, sets
/// mode 2, calls `sub_413F20(a1)` and plays 44.
pub fn sub_414fa0(a1: i32, level: i32, level_after: i32, sensor: i32) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 4;
    if result < 14 {
        out.push(call(0x0041_3E80, &[a1]));
        out.push(call(0x0041_3550, &[0, 1, a1, 43]));
        out.push(call(0x0041_D060, &[]));
        out.push(call(0x0041_3F90, &[1, sensor, a1]));
        out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
        if level_after + 4 >= 14 {
            out.push(call(0x0041_3DA0, &[a1, 1]));
        } else {
            out.push(call(0x0041_3EF0, &[2]));
            out.push(call(0x0041_3F20, &[a1]));
            out.push(call(0x0041_3550, &[0, 0, a1, 44]));
            out.push(call(0x0041_3F90, &[0, sensor, a1]));
            out.push(call(0x0041_3330, &[0, 0, UNINIT, a1]));
        }
    }
    (result, out)
}

/// `sub_415070` (0x00415070): `dword_87EE74 + 2 < 14` gate.  Clears the
/// two-byte slot `word_5CCE00[2 * *(a1+1736)]` to -1, plays 37 against
/// `*(a2+488)` and copies the four-byte row at `dword_5CD09C + 4*id`
/// (word at +0, byte at +2, byte at +3) into the sound payload.
pub fn sub_415070(
    a1: i32,
    level: i32,
    slot: &mut i16,
    a1_field_1736: i32,
    a1_field_248: i32,
    row: (i16, u8, u8),
    a2_field_488: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 2;
    if result < 14 {
        *slot = -1;
        let packed = i32::from_le_bytes([row.0 as u8, (row.0 as u16 >> 8) as u8, row.1, row.2]);
        let _ = (a1_field_1736, a1_field_248);
        out.push(call(0x0041_3E80, &[a1]));
        out.push(call(0x0041_3A80, &[0, 1, a1, 37, a2_field_488]));
        out.push(call(0x0041_3F90, &[1, packed, a1]));
        out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
        out.push(call(0x0041_3DA0, &[a1, 1]));
        out.push(call(0x0041_3330, &[0, 0, UNINIT, a1]));
    }
    (result, out)
}

/// `sub_4151F0` (0x004151F0): first `sub_4132E0(1)` must be zero, then the
/// `level + 4 < 14` gate.  Plays 47 whenever the gate is open, closes entry 1
/// and returns the `sub_413DA0(a1,1)` value.
pub fn sub_4151f0(
    a1: i32,
    probe_1: i32,
    level: i32,
    entry_exists: i32,
    sensor: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0041_32E0, &[1])];
    if probe_1 != 0 {
        return (probe_1, out);
    }
    let result = level + 4;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a1, 47]));
    out.push(call(0x0041_D060, &[]));
    out.push(call(0x0041_3F90, &[1, sensor, a1]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    out.push(call(0x0041_3DA0, &[a1, 1]));
    (tail, out)
}

/// `sub_4153D0` (0x004153D0): `dword_5CCE24 == 1` selects sound 7, zero
/// selects 8 (other modes leave the register undefined); `sub_4132E0(0)`
/// can exit early.  Inside the `< 14` gate sound 5 is followed by 6/7/8
/// depending on a 0x32 random threshold, then 77, a sensor sound payload,
/// 101 and an optional 82, all finishing with `sub_413330(0,2,_,0)`.
pub fn sub_4153d0(
    a1: i32,
    mode_5cce24: i32,
    probe_0: i32,
    level: i32,
    roll1_le_0x32: bool,
    roll2_gt_0x32: bool,
    sensor: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let v9 = match mode_5cce24 {
        0 => 8,
        1 => 7,
        _ => UNINIT,
    };
    out.push(call(0x0041_32E0, &[0]));
    if probe_0 != 0 {
        return (probe_0, out);
    }
    if level + 4 < 14 {
        out.push(call(0x0041_3550, &[0, 0, 0, 5]));
        out.push(call(0x0041_74D8, &[UNINIT, 0]));
        let code = if roll1_le_0x32 { 6 } else { v9 };
        out.push(call(0x0041_3550, &[0, 0, 0, code]));
        out.push(call(0x0041_3550, &[0, 0, 0, 77]));
        out.push(call(0x0041_D060, &[]));
        out.push(call(0x0041_3F90, &[0, sensor, 0]));
        out.push(call(0x0041_3420, &[101]));
        out.push(call(0x0041_74D8, &[UNINIT, 0]));
        if roll2_gt_0x32 {
            out.push(call(0x0041_3420, &[82]));
        }
        out.push(call(0x0041_3330, &[0, 2, UNINIT, 0]));
    }
    (a1, out)
}

/// `sub_4154E0` (0x004154E0): enters when `a1 != 0`, the first random roll
/// is `<= 0x32`, or `sub_4132E0(0)` returns zero.  Plays 59, then in the
/// `level + 2 < 14` branch plays 58 for `a1 != 0` or 69 for `a1 == 0`;
/// otherwise ends with `sub_413DA0(a2,1)`.
pub fn sub_4154e0(
    a1: i32,
    a2: i32,
    level: i32,
    roll_le_0x32: bool,
    probe_0: i32,
    entry_exists: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let enter = if a1 != 0 {
        true
    } else {
        out.push(call(0x0041_74D8, &[100, 0]));
        if roll_le_0x32 {
            true
        } else {
            out.push(call(0x0041_32E0, &[0]));
            probe_0 == 0
        }
    };
    if !enter {
        return (probe_0, out);
    }
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a2]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a2, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a2, 59]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a2]));
    if level + 2 < 14 {
        let code = if a1 != 0 { 58 } else { 69 };
        out.push(call(0x0041_3F20, &[a2]));
        out.push(call(0x0041_3550, &[0, 0, a2, code]));
        out.push(call(0x0041_3330, &[0, 0, UNINIT, a2]));
        return (tail, out);
    }
    out.push(call(0x0041_3DA0, &[a2, 1]));
    (tail, out)
}

/// `sub_4155F0` (0x004155F0): same short-circuit entry test as
/// `sub_4154E0`; plays 54, and plays 50 after `sub_413F20(a2)` only when
/// both `a1 != 0` and `level + 2 < 14`.
pub fn sub_4155f0(
    a1: i32,
    a2: i32,
    level: i32,
    roll_le_0x32: bool,
    probe_0: i32,
    entry_exists: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let enter = if a1 != 0 {
        true
    } else {
        out.push(call(0x0041_74D8, &[100, 0]));
        if roll_le_0x32 {
            true
        } else {
            out.push(call(0x0041_32E0, &[0]));
            probe_0 == 0
        }
    };
    if !enter {
        return (probe_0, out);
    }
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a2]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a2, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a2, 54]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a2]));
    if a1 != 0 && level + 2 < 14 {
        out.push(call(0x0041_3F20, &[a2]));
        out.push(call(0x0041_3550, &[0, 0, a2, 50]));
        out.push(call(0x0041_3330, &[0, 0, UNINIT, a2]));
    } else {
        out.push(call(0x0041_3DA0, &[a2, 1]));
    }
    (tail, out)
}

/// `sub_4156D0` (0x004156D0): `level + 4 < 14` gate; clears the slot at
/// `word_5CCE00 + 2*field_1736`, selects `a2 == 0 -> 56`, `1 -> 55`,
/// otherwise 57 and the matching second sound `52/51/53` when the second
/// gate `level_after + 3 < 14` still holds.
pub fn sub_4156d0(
    a1: i32,
    a2: i32,
    level: i32,
    level_after: i32,
    entry_exists: i32,
    slot: &mut i16,
    sensor: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 4;
    if result >= 14 {
        return (result, out);
    }
    *slot = -1;
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    let code1 = match a2 {
        0 => 56,
        1 => 55,
        _ => 57,
    };
    out.push(call(0x0041_3550, &[0, 1, a1, code1]));
    out.push(call(0x0041_D060, &[]));
    out.push(call(0x0041_3F90, &[1, sensor, a1]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    if level_after + 3 >= 14 {
        out.push(call(0x0041_3DA0, &[a1, 1]));
        return (tail, out);
    }
    out.push(call(0x0041_3EF0, &[0]));
    let code2 = match a2 {
        0 => 52,
        1 => 51,
        _ => 53,
    };
    out.push(call(0x0041_3550, &[0, 0, a1, code2]));
    out.push(call(0x0041_3330, &[0, 0, UNINIT, a1]));
    (tail, out)
}

/// `sub_4157E0` (0x004157E0): `level + 4 < 14` gate; clears the slot, plays
/// 61, sends the sensor payload, then when `level_after + 3 < 14` emits 60
/// and re-sends the sensor payload only when the random roll exceeds 0x32.
pub fn sub_4157e0(
    a1: i32,
    level: i32,
    level_after: i32,
    entry_exists: i32,
    slot: &mut i16,
    sensor: i32,
    roll_gt_0x32: bool,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 4;
    if result >= 14 {
        return (result, out);
    }
    *slot = -1;
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a1, 61]));
    out.push(call(0x0041_D060, &[]));
    out.push(call(0x0041_3F90, &[1, sensor, a1]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    if level_after + 3 >= 14 {
        out.push(call(0x0041_3DA0, &[a1, 1]));
        return (tail, out);
    }
    out.push(call(0x0041_3EF0, &[0]));
    out.push(call(0x0041_3550, &[0, 0, a1, 60]));
    out.push(call(0x0041_74D8, &[100, 0]));
    if roll_gt_0x32 {
        out.push(call(0x0041_3F90, &[0, sensor, a1]));
    }
    out.push(call(0x0041_3330, &[0, 0, UNINIT, a1]));
    (tail, out)
}

/// `sub_4158D0` (0x004158D0): `level + 4 < 14` gate; plays 49 always, and
/// on a random roll `> 0x32` additionally plays 48, sends the sensor
/// payload and finishes with `sub_413330(0,1,_,a1)`.
pub fn sub_4158d0(
    a1: i32,
    level: i32,
    entry_exists: i32,
    roll_gt_0x32: bool,
    sensor: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 4;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a1, 49]));
    out.push(call(0x0041_74D8, &[100, 0]));
    if roll_gt_0x32 {
        out.push(call(0x0041_3550, &[0, 1, a1, 48]));
        out.push(call(0x0041_D060, &[]));
        out.push(call(0x0041_3F90, &[1, sensor, a1]));
        out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
        return (tail, out);
    }
    (result, out)
}

/// `sub_415B30` (0x00415B30): `level + 3 < 14` gate; plays 62, sends the
/// `sub_41D060` sensor payload and finishes with `sub_413330(0,1,_,a1)`.
pub fn sub_415b30(
    a1: i32,
    level: i32,
    entry_exists: i32,
    sensor: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a1, 62]));
    out.push(call(0x0041_D060, &[]));
    out.push(call(0x0041_3F90, &[1, sensor, a1]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    (tail, out)
}

/// `sub_415BB0` (0x00415BB0): `level + 3 < 14` gate; plays 63 and finishes
/// with `sub_413330(0,1,_,a1)`.
pub fn sub_415bb0(a1: i32, level: i32, entry_exists: i32, tail: i32) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_3550, &[0, 1, a1, 63]));
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    (tail, out)
}

/// `sub_415C10` (0x00415C10): `level + 3 < 14` gate.  When
/// `sub_4132E0(1)` is nonzero or the short-circuited random roll exceeds
/// 0x32, plays 64; otherwise plays random sound 137 against
/// `*(*(a1+1456)+488)`.
pub fn sub_415c10(
    a1: i32,
    level: i32,
    entry_exists: i32,
    probe_1: i32,
    roll_gt_0x32: bool,
    a1_field_488: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    out.push(call(0x0041_3E80, &[a1]));
    if entry_exists != 0 {
        out.push(call(0x0041_3DA0, &[a1, 0]));
    }
    out.push(call(0x0041_32E0, &[1]));
    let take_64 = if probe_1 != 0 {
        true
    } else {
        out.push(call(0x0041_74D8, &[100, 0]));
        roll_gt_0x32
    };
    if take_64 {
        out.push(call(0x0041_3550, &[0, 1, a1, 64]));
    } else {
        out.push(call(0x0041_3A80, &[0, 1, a1, 137, a1_field_488]));
    }
    out.push(call(0x0041_3330, &[0, 1, UNINIT, a1]));
    (tail, out)
}

/// `sub_415CD0` (0x00415CD0): mode `dword_5CCE24 == 0 -> 79`,
/// `1 -> 78` (other values leave the code undefined); inside
/// `level < 14` emits that sound code, `sub_413330(0,2,_,0)` and sound 80,
/// with `sub_413550(0,0,0,14)` when `sub_4132E0(0)` returned zero.
pub fn sub_415cd0(a1: i32, mode_5cce24: i32, level: i32, probe_0: i32) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let code = match mode_5cce24 {
        0 => 79,
        1 => 78,
        _ => UNINIT,
    };
    if level < 14 {
        out.push(call(0x0041_3420, &[code]));
        out.push(call(0x0041_32E0, &[0]));
        if probe_0 == 0 {
            out.push(call(0x0041_3550, &[0, 0, 0, 14]));
        }
        out.push(call(0x0041_3420, &[80]));
        out.push(call(0x0041_3330, &[0, 2, UNINIT, 0]));
    }
    (a1, out)
}

/// `sub_415D60` (0x00415D60): first gate `level + 1 < 14` emits sound 81
/// and `sub_413330(0,2,_,0)`; second gate `level_after + 2 < 14` calls
/// `sub_4132E0(0)` and, when it returns zero, resets (`sub_413EF0(0)`),
/// plays 76 and returns the `sub_413330(0,0,_,0)` value.
pub fn sub_415d60(level: i32, level_after: i32, probe_0: i32, tail: i32) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    if level + 1 < 14 {
        out.push(call(0x0041_3420, &[81]));
        out.push(call(0x0041_3330, &[0, 2, UNINIT, 0]));
    }
    let mut result = level_after + 2;
    if level_after + 2 < 14 {
        out.push(call(0x0041_32E0, &[0]));
        result = probe_0;
        if probe_0 == 0 {
            out.push(call(0x0041_3EF0, &[0]));
            out.push(call(0x0041_3550, &[0, 0, 0, 76]));
            out.push(call(0x0041_3330, &[0, 0, UNINIT, 0]));
            return (tail, out);
        }
    }
    (result, out)
}

/// `sub_415E70` (0x00415E70): `level + 3 < 14` gate; mode 0 -> 79, 1 -> 78
/// (other modes undefined), optional 88 or a 134/136 random sound against
/// `*(*(a1+668)+488)`, a 16-bit sensor value normalised down by 16 when it
/// lies in `16..32`, payload 2, then the `level_after + 2 >= 14 ||
/// sub_4132E0(0)` tail.
pub fn sub_415e70(
    _a1: i32,
    a2: i32,
    mode_5cce24: i32,
    level: i32,
    level_after: i32,
    probe_1: i32,
    roll_gt_0x32: bool,
    probe_0: i32,
    roll2_le_0x32: bool,
    a1_field_668_488: i32,
    sensor: i32,
    tail: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let result = level + 3;
    if result >= 14 {
        return (result, out);
    }
    let mode_code = match mode_5cce24 {
        0 => 79,
        1 => 78,
        _ => UNINIT,
    };
    out.push(call(0x0041_3420, &[mode_code]));
    out.push(call(0x0041_32E0, &[1]));
    let mut play_88 = probe_1 != 0;
    if !play_88 {
        out.push(call(0x0041_74D8, &[100, 0]));
        play_88 = roll_gt_0x32;
    }
    if play_88 {
        out.push(call(0x0041_3420, &[88]));
    } else {
        out.push(call(0x0041_74D8, &[UNINIT, 0]));
        let code = if roll2_le_0x32 { 134 } else { 136 };
        out.push(call(0x0041_3A80, &[0, 2, 0, code, a1_field_668_488]));
    }
    out.push(call(0x0041_D060, &[]));
    let lo = sensor as i16;
    let adjusted = if lo > 15 && lo < 32 {
        (sensor & !0xFFFF) | (sensor.wrapping_sub(16) & 0xFFFF)
    } else {
        sensor
    };
    out.push(call(0x0041_3F90, &[2, adjusted, a2]));
    out.push(call(0x0041_3330, &[0, 2, UNINIT, 0]));
    let mut tail_cond = level_after + 2 >= 14;
    if !tail_cond {
        out.push(call(0x0041_32E0, &[0]));
        tail_cond = probe_0 != 0;
    }
    if tail_cond {
        out.push(call(0x0041_3DA0, &[0, 1]));
    } else {
        out.push(call(0x0041_3EF0, &[0]));
        out.push(call(0x0041_3550, &[0, 0, 0, 75]));
        out.push(call(0x0041_3F90, &[0, adjusted, 0]));
    }
    out.push(call(0x0041_3330, &[0, 0, UNINIT, 0]));
    (tail, out)
}

#[cfg(test)]
mod tests_audio {
    use super::*;

    fn targets(calls: &[RetailCall]) -> Vec<u32> {
        calls.iter().map(|c| c.target).collect()
    }

    #[test]
    fn sub_414710_probe_gates_reset_play_and_finish() {
        let (ret, calls) = sub_414710(0, 0x1234_5678);
        assert_eq!(ret, 0);
        assert_eq!(
            targets(&calls),
            vec![0x4132E0, 0x413EF0, 0x413A80, 0x413330]
        );
        assert_eq!(calls[0].args, vec![1]);
        assert_eq!(calls[2].args, vec![0, 0, 0, 118, 0x1234_5678]);
        assert_eq!(calls[3].args, vec![0, 0, UNINIT, 0]);
        let (ret, calls) = sub_414710(7, 9);
        assert_eq!(ret, 7);
        assert_eq!(targets(&calls), vec![0x4132E0]);
    }

    #[test]
    fn sub_414f00_threshold_and_racer_state_select_sound_46_or_45() {
        let (ret, calls) = sub_414f00(0x100, 10, 1, 0x101, 4);
        assert_eq!(ret, 13);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413DA0, 0x413550, 0x413330, 0x413DA0, 0x413330]
        );
        assert_eq!(calls[2].args, vec![0, 1, 0x100, 46]);
        let (_, calls) = sub_414f00(0x100, 10, 0, 0x100, 4);
        assert_eq!(calls[1].args, vec![0, 1, 0x100, 45]);
        let (ret, calls) = sub_414f00(0x100, 11, 1, 0x101, 4);
        assert_eq!(ret, 14);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_414fa0_sensor_payload_and_second_gate() {
        let (ret, calls) = sub_414fa0(5, 9, 9, 0x77);
        assert_eq!(ret, 13);
        assert_eq!(
            targets(&calls),
            vec![
                0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413EF0, 0x413F20, 0x413550,
                0x413F90, 0x413330
            ]
        );
        assert_eq!(calls[3].args, vec![1, 0x77, 5]);
        assert_eq!(calls[7].args, vec![0, 0, 5, 44]);
        assert_eq!(calls[8].args, vec![0, 0x77, 5]);
        let (_, calls) = sub_414fa0(5, 9, 10, 0x77);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413DA0]
        );
        let (ret, calls) = sub_414fa0(5, 10, 10, 1);
        assert_eq!(ret, 14);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_415070_clears_slot_and_packs_four_byte_row() {
        let mut slot = 0x1234i16;
        let (ret, calls) = sub_415070(0x20, 11, &mut slot, 3, 7, (0x1234, 0xAB, 0xCD), 0x55);
        assert_eq!(ret, 13);
        assert_eq!(slot, -1);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413A80, 0x413F90, 0x413330, 0x413DA0, 0x413330]
        );
        assert_eq!(calls[1].args, vec![0, 1, 0x20, 37, 0x55]);
        assert_eq!(calls[2].args, vec![1, 0xCDAB_1234u32 as i32, 0x20]);
        let mut slot = 9i16;
        let (ret, calls) = sub_415070(1, 12, &mut slot, 0, 0, (1, 2, 3), 4);
        assert_eq!(ret, 14);
        assert_eq!(slot, 9);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_4151f0_probe_and_level_gate() {
        let (ret, calls) = sub_4151f0(0x30, 0, 9, 0, 0x99, 0x1234);
        assert_eq!(ret, 0x1234);
        assert_eq!(
            targets(&calls),
            vec![0x4132E0, 0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413DA0]
        );
        assert_eq!(calls[2].args, vec![0, 1, 0x30, 47]);
        assert_eq!(calls[4].args, vec![1, 0x99, 0x30]);
        let (ret, calls) = sub_4151f0(0x30, 3, 9, 0, 0, 0);
        assert_eq!((ret, targets(&calls)), (3, vec![0x4132E0]));
        let (ret, calls) = sub_4151f0(0x30, 0, 10, 0, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![0x4132E0]));
    }

    #[test]
    fn sub_4153d0_mode_rolls_and_audio_sequence() {
        let (ret, calls) = sub_4153d0(0x40, 1, 0, 9, false, true, 0x12);
        assert_eq!(ret, 0x40);
        assert_eq!(
            targets(&calls),
            vec![
                0x4132E0, 0x413550, 0x4174D8, 0x413550, 0x413550, 0x41D060, 0x413F90, 0x413420,
                0x4174D8, 0x413420, 0x413330
            ]
        );
        assert_eq!(calls[1].args, vec![0, 0, 0, 5]);
        assert_eq!(calls[2].args, vec![UNINIT, 0]);
        assert_eq!(calls[3].args, vec![0, 0, 0, 7]);
        assert_eq!(calls[4].args, vec![0, 0, 0, 77]);
        assert_eq!(calls[6].args, vec![0, 0x12, 0]);
        assert_eq!(calls[7].args, vec![101]);
        assert_eq!(calls[9].args, vec![82]);
        let (_, calls) = sub_4153d0(0, 0, 0, 9, true, false, 0);
        assert_eq!(calls[3].args, vec![0, 0, 0, 6]);
        assert_eq!(calls[7].args, vec![101]);
        assert!(!targets(&calls).contains(&0x413420_u32.wrapping_add(1)));
        let (_, calls) = sub_4153d0(0, 2, 0, 9, false, false, 0);
        assert_eq!(calls[3].args, vec![0, 0, 0, UNINIT]);
        let (ret, calls) = sub_4153d0(0, 0, 5, 9, false, false, 0);
        assert_eq!((ret, targets(&calls)), (5, vec![0x4132E0]));
    }

    #[test]
    fn sub_4154e0_short_circuit_and_58_69_selection() {
        let (ret, calls) = sub_4154e0(1, 0x50, 9, false, 9, 0, 0x777);
        assert_eq!(ret, 0x777);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413550, 0x413330, 0x413F20, 0x413550, 0x413330]
        );
        assert_eq!(calls[0].args, vec![0x50]);
        assert_eq!(calls[4].args, vec![0, 0, 0x50, 58]);
        let (_, calls) = sub_4154e0(0, 0x50, 9, false, 0, 0, 0);
        assert_eq!(
            targets(&calls),
            vec![0x4174D8, 0x4132E0, 0x413E80, 0x413550, 0x413330, 0x413F20, 0x413550, 0x413330]
        );
        assert_eq!(calls[6].args, vec![0, 0, 0x50, 69]);
        let (ret, calls) = sub_4154e0(0, 0x50, 9, false, 4, 0, 0);
        assert_eq!((ret, targets(&calls)), (4, vec![0x4174D8, 0x4132E0]));
        let (ret, calls) = sub_4154e0(0, 0x50, 9, true, 4, 0, 0x777);
        assert_eq!(ret, 0x777);
        assert_eq!(
            targets(&calls),
            vec![0x4174D8, 0x413E80, 0x413550, 0x413330, 0x413F20, 0x413550, 0x413330]
        );
    }

    #[test]
    fn sub_4155f0_requires_both_conditions_for_sound_50() {
        let (ret, calls) = sub_4155f0(1, 0x60, 9, false, 0, 1, 0x88);
        assert_eq!(ret, 0x88);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413DA0, 0x413550, 0x413330, 0x413F20, 0x413550, 0x413330]
        );
        assert_eq!(calls[5].args, vec![0, 0, 0x60, 50]);
        let (_, calls) = sub_4155f0(0, 0x60, 10, true, 0, 0, 0);
        assert_eq!(
            targets(&calls),
            vec![0x4174D8, 0x413E80, 0x413550, 0x413330, 0x413DA0]
        );
        let (ret, calls) = sub_4155f0(0, 0x60, 9, false, 2, 0, 0);
        assert_eq!((ret, targets(&calls)), (2, vec![0x4174D8, 0x4132E0]));
    }

    #[test]
    fn sub_4156d0_selects_the_three_sound_pairs() {
        let mut slot = 3i16;
        let (ret, calls) = sub_4156d0(0x10, 1, 8, 10, 0, &mut slot, 0x42, 0x99);
        assert_eq!(ret, 0x99);
        assert_eq!(slot, -1);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413EF0, 0x413550, 0x413330]
        );
        assert_eq!(calls[1].args, vec![0, 1, 0x10, 55]);
        assert_eq!(calls[6].args, vec![0, 0, 0x10, 51]);
        let mut slot = 0i16;
        let (_, calls) = sub_4156d0(1, 0, 8, 10, 1, &mut slot, 0, 0);
        assert_eq!(calls[1].args, vec![1, 0]);
        assert_eq!(calls[2].args, vec![0, 1, 1, 56]);
        assert_eq!(calls[7].args, vec![0, 0, 1, 52]);
        let (_, calls) = sub_4156d0(1, 9, 8, 10, 0, &mut slot, 0, 0);
        assert_eq!(calls[1].args, vec![0, 1, 1, 57]);
        assert_eq!(calls[6].args, vec![0, 0, 1, 53]);
        let (ret, calls) = sub_4156d0(1, 0, 8, 11, 0, &mut slot, 0, 0x222);
        assert_eq!(ret, 0x222);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413DA0]
        );
    }

    #[test]
    fn sub_4157e0_second_gate_and_optional_payload_resend() {
        let mut slot = 7i16;
        let (ret, calls) = sub_4157e0(0x70, 8, 10, 0, &mut slot, 0x31, true, 0xABC);
        assert_eq!(ret, 0xABC);
        assert_eq!(slot, -1);
        assert_eq!(
            targets(&calls),
            vec![
                0x413E80, 0x413550, 0x41D060, 0x413F90, 0x413330, 0x413EF0, 0x413550, 0x4174D8,
                0x413F90, 0x413330
            ]
        );
        assert_eq!(calls[1].args, vec![0, 1, 0x70, 61]);
        assert_eq!(calls[6].args, vec![0, 0, 0x70, 60]);
        assert_eq!(calls[8].args, vec![0, 0x31, 0x70]);
        let mut slot = 7i16;
        let (_, calls) = sub_4157e0(0x70, 8, 10, 0, &mut slot, 0x31, false, 0);
        assert_eq!(targets(&calls).last().copied(), Some(0x413330));
        assert_eq!(targets(&calls).len(), 9);
        let mut slot = 0i16;
        let (ret, _) = sub_4157e0(1, 8, 11, 0, &mut slot, 0, false, 11);
        assert_eq!(ret, 11);
        let (ret, calls) = sub_4157e0(1, 10, 10, 0, &mut slot, 0, false, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
    }

    #[test]
    fn sub_4158d0_roll_only_adds_sound_48_on_high_roll() {
        let (ret, calls) = sub_4158d0(0x80, 8, 1, true, 0x9, 0x55);
        assert_eq!(ret, 0x55);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413DA0, 0x413550, 0x4174D8, 0x413550, 0x41D060, 0x413F90, 0x413330]
        );
        assert_eq!(calls[4].args, vec![0, 1, 0x80, 48]);
        let (ret, calls) = sub_4158d0(0x80, 8, 0, false, 0, 0);
        assert_eq!(ret, 12);
        assert_eq!(targets(&calls), vec![0x413E80, 0x413550, 0x4174D8]);
        let (ret, calls) = sub_4158d0(0x80, 10, 0, true, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
    }

    #[test]
    fn sub_415b30_and_415bb0_constant_sounds_and_gate() {
        let (ret, calls) = sub_415b30(2, 8, 1, 0x44, 0x33);
        assert_eq!(ret, 0x33);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x413DA0, 0x413550, 0x41D060, 0x413F90, 0x413330]
        );
        assert_eq!(calls[2].args, vec![0, 1, 2, 62]);
        assert_eq!(calls[4].args, vec![1, 0x44, 2]);
        let (ret, calls) = sub_415b30(2, 11, 1, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
        let (ret, calls) = sub_415bb0(3, 8, 0, 0x66);
        assert_eq!(ret, 0x66);
        assert_eq!(targets(&calls), vec![0x413E80, 0x413550, 0x413330]);
        assert_eq!(calls[1].args, vec![0, 1, 3, 63]);
        let (ret, calls) = sub_415bb0(3, 11, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
    }

    #[test]
    fn sub_415c10_sound_64_or_random_sound_137() {
        let (ret, calls) = sub_415c10(0x90, 8, 0, 0, false, 0x77, 0x11);
        assert_eq!(ret, 0x11);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x4132E0, 0x4174D8, 0x413A80, 0x413330]
        );
        assert_eq!(calls[3].args, vec![0, 1, 0x90, 137, 0x77]);
        let (_, calls) = sub_415c10(0x90, 8, 0, 0, true, 0x77, 0);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x4132E0, 0x4174D8, 0x413550, 0x413330]
        );
        assert_eq!(calls[3].args, vec![0, 1, 0x90, 64]);
        let (_, calls) = sub_415c10(0x90, 8, 0, 2, false, 0x77, 0);
        assert_eq!(
            targets(&calls),
            vec![0x413E80, 0x4132E0, 0x413550, 0x413330]
        );
        let (ret, calls) = sub_415c10(0x90, 11, 0, 0, false, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
    }

    #[test]
    fn sub_415cd0_mode_sound_and_zero_probe_fallback() {
        let (ret, calls) = sub_415cd0(0x12, 0, 8, 0);
        assert_eq!(ret, 0x12);
        assert_eq!(
            targets(&calls),
            vec![0x413420, 0x4132E0, 0x413550, 0x413420, 0x413330]
        );
        assert_eq!(calls[0].args, vec![79]);
        assert_eq!(calls[2].args, vec![0, 0, 0, 14]);
        let (_, calls) = sub_415cd0(0, 1, 8, 5);
        assert_eq!(calls[0].args, vec![78]);
        assert_eq!(
            targets(&calls),
            vec![0x413420, 0x4132E0, 0x413420, 0x413330]
        );
        let (_, calls) = sub_415cd0(0, 2, 8, 0);
        assert_eq!(calls[0].args, vec![UNINIT]);
        let (_, calls) = sub_415cd0(0, 0, 14, 0);
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_415d60_two_level_gates_and_finish_sound() {
        let (ret, calls) = sub_415d60(8, 9, 0, 0x44);
        assert_eq!(ret, 0x44);
        assert_eq!(
            targets(&calls),
            vec![0x413420, 0x413330, 0x4132E0, 0x413EF0, 0x413550, 0x413330]
        );
        assert_eq!(calls[0].args, vec![81]);
        assert_eq!(calls[4].args, vec![0, 0, 0, 76]);
        let (ret, calls) = sub_415d60(8, 9, 3, 0);
        assert_eq!(
            (ret, targets(&calls)),
            (3, vec![0x413420, 0x413330, 0x4132E0])
        );
        let (ret, calls) = sub_415d60(12, 12, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![0x413420, 0x413330]));
    }

    #[test]
    fn sub_415e70_mode_random_sensor_normalisation_and_tail() {
        let (ret, calls) = sub_415e70(0x100, 0x200, 1, 8, 9, 0, true, 0, false, 0x777, 20, 0x55);
        assert_eq!(ret, 0x55);
        assert_eq!(
            targets(&calls),
            vec![
                0x413420, 0x4132E0, 0x4174D8, 0x413420, 0x41D060, 0x413F90, 0x413330, 0x4132E0,
                0x413EF0, 0x413550, 0x413F90, 0x413330
            ]
        );
        assert_eq!(calls[0].args, vec![78]);
        assert_eq!(calls[3].args, vec![88]);
        assert!(calls[4].args.is_empty());
        assert_eq!(calls[5].args, vec![2, 4, 0x200]);
        assert_eq!(calls[9].args, vec![0, 0, 0, 75]);
        let (_, calls) = sub_415e70(0x100, 0x200, 0, 8, 8, 0, false, 1, true, 0x777, 0x100, 0);
        assert_eq!(calls[0].args, vec![79]);
        let as_80: Vec<&RetailCall> = calls.iter().filter(|c| c.target == 0x413A80).collect();
        assert_eq!(as_80[0].args, vec![0, 2, 0, 134, 0x777]);
        assert_eq!(calls[6].args, vec![2, 0x100, 0x200]);
        assert!(targets(&calls).contains(&0x413DA0));
        let (_, calls) = sub_415e70(0x100, 0x200, 0, 8, 8, 0, false, 0, false, 0, 0x100, 0);
        let as_80: Vec<&RetailCall> = calls.iter().filter(|c| c.target == 0x413A80).collect();
        assert_eq!(as_80[0].args, vec![0, 2, 0, 136, 0]);
        let (ret, calls) = sub_415e70(0, 0, 0, 11, 0, 0, false, 0, false, 0, 0, 0);
        assert_eq!((ret, targets(&calls)), (14, vec![]));
    }
}

/// Pseudo targets for imported libc entry points whose IAT address is not
/// part of the decompiled body.  They are trace labels, not retail addresses.
pub const IMPORT_FCLOSE: u32 = 0xFFFF_FF01;
pub const IMPORT_FOPEN: u32 = 0xFFFF_FF02;
pub const IMPORT_FREAD: u32 = 0xFFFF_FF03;
pub const IMPORT_FWRITE: u32 = 0xFFFF_FF04;
pub const IMPORT_FSEEK: u32 = 0xFFFF_FF05;
pub const IMPORT_SPRINTF: u32 = 0xFFFF_FF06;
pub const IMPORT_MEMSET: u32 = 0xFFFF_FF07;
pub const IMPORT_STRRCHR: u32 = 0xFFFF_FF08;

fn div_i32(num: i32, den: i32) -> i32 {
    match num.checked_div(den) {
        Some(v) => v,
        None => 0,
    }
}

/// `sub_41FE10` (0x0041FE10): when `dword_7C3CE4 != 1`, `a1 != 0` and
/// `dword_7C3CF4 <= 0`, adopt `a1` as the new `dword_5ADCE8` and return it.
/// Values 16, 32, 64 and 128 also reset through `sub_420500` and
/// `sub_4200A0`; other values only store the state and return it.
pub fn sub_41fe10(
    a1: i32,
    dword_7c3ce4: i32,
    dword_7c3cf4: i32,
    state_5adce8: &mut i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    if dword_7c3ce4 != 1 && a1 != 0 && dword_7c3cf4 <= 0 {
        if a1 != *state_5adce8 {
            if matches!(a1, 16 | 32 | 64 | 128) {
                out.push(call(0x0042_0500, &[]));
                out.push(call(0x0042_00A0, &[]));
            }
            *state_5adce8 = a1;
        }
        return (a1, out);
    }
    (dword_7c3cf4, out)
}

/// `sub_41FF30` (0x0041FF30): audio state machine keyed on
/// `dword_5CEA70`: 3 calls `sub_420C30`; otherwise when
/// `dword_5AEBF8 != 0` it calls `sub_54A560(this, &dword_5CEA80)` and, if the
/// resulting value is below 2, `sub_54A4C0(0,0)` and
/// `sub_41F4C0(0,dword_7C3CF0,opaque)`.
pub fn sub_41ff30(
    this: i32,
    state_5cea70: i32,
    flag_5aebf8: i32,
    value_5cea80_after: i32,
    dword_7c3cf0: i32,
) -> Vec<RetailCall> {
    let mut out = Vec::new();
    if state_5cea70 != 0 {
        if state_5cea70 == 3 {
            out.push(call(0x0042_0C30, &[]));
        } else if flag_5aebf8 != 0 {
            out.push(call(0x0054_A560, &[this, 0x005C_EA80]));
            if value_5cea80_after < 2 {
                out.push(call(0x0054_A4C0, &[0, 0]));
                out.push(call(0x0041_F4C0, &[0, dword_7c3cf0, UNINIT]));
            }
        }
    }
    out
}

fn body_420500(
    this: i32,
    state_5cea70: &mut i32,
    flag_5cea5c: i32,
    drain_count: u32,
) -> Vec<RetailCall> {
    let mut out = Vec::new();
    if *state_5cea70 == 3 {
        out.push(call(0x0042_0B90, &[]));
        return out;
    }
    if flag_5cea5c != 0 {
        out.push(call(0x0042_1720, &[]));
    }
    *state_5cea70 = 0;
    out.push(call(0x0054_99C0, &[this, 1000]));
    for _ in 0..drain_count {
        out.push(call(0x0054_A650, &[]));
        out.push(call(0x0054_A790, &[]));
    }
    out.push(call(0x0054_A650, &[]));
    out.push(call(0x0054_A4C8, &[]));
    out.push(call(0x0042_05E0, &[]));
    out.push(call(0x0041_FD40, &[UNINIT]));
    out
}

/// `sub_420500` (0x00420500): state 3 dispatches to `sub_420B90`; otherwise
/// optional `sub_421720`, `dword_5CEA70 = 0`, `sub_5499C0(this,1000)`, a
/// drain loop (`sub_54A650 > 0 -> sub_54A790`) and three trailing calls.
pub fn sub_420500(
    this: i32,
    state_5cea70: &mut i32,
    flag_5cea5c: i32,
    drain_count: u32,
) -> Vec<RetailCall> {
    body_420500(this, state_5cea70, flag_5cea5c, drain_count)
}

/// `sub_420570` (0x00420570): byte-identical decompiled body to
/// `sub_420500` (the only difference is the entry address).
pub fn sub_420570(
    this: i32,
    state_5cea70: &mut i32,
    flag_5cea5c: i32,
    drain_count: u32,
) -> Vec<RetailCall> {
    body_420500(this, state_5cea70, flag_5cea5c, drain_count)
}

/// `sub_4217F0` (0x004217F0): calls `sub_54ADF0(this,0)` when
/// `byte_5CECC8 != 0`, and again (returning its value) when
/// `dword_7C4BEC == 1 && byte_5CECC9 != 0`.  With neither call made the C
/// return variable is undefined, modelled as `None`.
pub fn sub_4217f0(
    this: i32,
    byte_5cecc8: i32,
    dword_7c4bec: i32,
    byte_5cecc9: i32,
    first_result: i32,
    second_result: i32,
) -> (Option<i32>, Vec<RetailCall>) {
    let mut out = Vec::new();
    let mut result = None;
    if byte_5cecc8 != 0 {
        out.push(call(0x0054_ADF0, &[this, 0]));
        result = Some(first_result);
    }
    if dword_7c4bec == 1 && byte_5cecc9 != 0 {
        out.push(call(0x0054_ADF0, &[this, 0]));
        return (Some(second_result), out);
    }
    (result, out)
}

/// `sub_421D80` (0x00421D80): piecewise-linear speed/volume lookup.
///
/// Each segment is the seven-dword record `[s0, s1, s2, s3, _, gain, peak]`
/// (`v11` advances by 7 dwords; a first dword `<= -1` terminates the table).
/// The result `v4` is `peak` on the central plateau `s1..s2`, and the
/// left/right linear ramps use truncating 32-bit division.  With
/// `dword_7C4BEC == 1` the result is the fixed `0x3FFF` or `0xC000`
/// (`49152`), selected by `a4`.  Otherwise the signed gain and plateau
/// boundaries select a 16-bit value added to `a3`; the sum is stored as an
/// unsigned 16-bit quantity.  Finally `v13` is passed to `sub_42CE90`.
pub fn sub_421d80(
    pos: i32,
    segments: &[[i32; 7]],
    a3: i16,
    flip_7c4cf4: i32,
    mode_7c4bec_is_one: bool,
    a4_nonzero: bool,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    let mut found = None;
    for seg in segments {
        if seg[0] <= -1 {
            return (0, out);
        }
        if pos >= seg[0] && pos <= seg[3] {
            found = Some(seg);
            break;
        }
    }
    let Some(seg) = found else {
        return (0, out);
    };
    let pos_ge1 = pos >= seg[1];
    let pos_le2 = pos <= seg[2];
    let v4 = if pos_ge1 {
        if pos_le2 {
            seg[6]
        } else {
            div_i32(
                seg[3].wrapping_sub(pos).wrapping_mul(seg[6]),
                seg[3].wrapping_sub(seg[2]),
            )
        }
    } else {
        div_i32(
            pos.wrapping_sub(seg[0]).wrapping_mul(seg[6]),
            seg[1].wrapping_sub(seg[0]),
        )
    };
    let v16 = if flip_7c4cf4 != 0 {
        seg[5].wrapping_neg()
    } else {
        seg[5]
    };
    let v13: u16;
    if mode_7c4bec_is_one {
        v13 = if a4_nonzero { 49152 } else { 0x3FFF };
    } else {
        let mut v6: i16 = (((v4 as u16 as i16) as i32).wrapping_shl(8)).wrapping_sub(16128) as i16;
        if v16 >= 0 {
            if v16 <= 0 {
                v13 = 0;
            } else {
                let v15: i16;
                if pos_ge1 {
                    if pos_le2 {
                        v15 = 0x3FFF;
                    } else {
                        v15 = if v4 >= 63 {
                            (0x8000i32 - v6 as i32) as i16
                        } else {
                            0x8000u16 as i16
                        };
                    }
                } else {
                    if v4 < 63 {
                        v6 = 0;
                    }
                    v15 = v6;
                }
                v13 = (a3 as u16).wrapping_add(v15 as u16);
            }
        } else if pos_ge1 {
            if pos_le2 {
                v13 = (a3 as u16).wrapping_add((-16384i16) as u16);
            } else {
                let v8: i16 = if v4 >= 63 {
                    ((((v4 as u16 as i16) as i32).wrapping_shl(8)).wrapping_add(16640)) as i16
                } else {
                    0x8000u16 as i16
                };
                v13 = (a3 as u16).wrapping_add(v8 as u16);
            }
        } else {
            let v14: i16 = if v4 >= 63 { v6.wrapping_neg() } else { 0 };
            v13 = (a3 as u16).wrapping_add(v14 as u16);
        }
    }
    out.push(call(0x0042_CE90, &[v13 as i32]));
    (1, out)
}

/// `sub_42E360` (0x0042E360): resets/registers audio state.  Sets
/// `dword_5CEFDC = 1`, calls `sub_42E790`, evaluates `sub_42E8A0` twice and
/// calls `sub_42ED40` once per nonzero result, then `sub_4217F0`,
/// `sub_42F190(0,0,0,0)`, `sub_54ADF0(opaque,0)`, and a second
/// `sub_42F190(0,0,0,1)`/`sub_54ADF0` pair when `dword_7C4BEC == 1`.
/// `byte_5AEBF1 != 0` selects `sub_41F4C0(0,0,dword_7C4BEC)`, and the
/// result is the return value of `sub_54A5F0`.
pub fn sub_42e360(
    dword_5cefdc: &mut i32,
    probe_1: i32,
    probe_2: i32,
    dword_7c4bec: i32,
    byte_5aebf1: i32,
    tail_54a5f0: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    *dword_5cefdc = 1;
    out.push(call(0x0042_E790, &[]));
    out.push(call(0x0042_E8A0, &[]));
    if probe_1 != 0 {
        out.push(call(0x0042_ED40, &[]));
    }
    out.push(call(0x0042_E8A0, &[]));
    if probe_2 != 0 {
        out.push(call(0x0042_ED40, &[]));
    }
    out.push(call(0x0042_17F0, &[UNINIT]));
    out.push(call(0x0042_F190, &[0, 0, 0, 0]));
    out.push(call(0x0054_ADF0, &[UNINIT, 0]));
    if dword_7c4bec == 1 {
        out.push(call(0x0042_F190, &[0, 0, 0, 1]));
        out.push(call(0x0054_ADF0, &[UNINIT, 0]));
    }
    if byte_5aebf1 != 0 {
        out.push(call(0x0041_F4C0, &[0, 0, dword_7c4bec]));
    }
    out.push(call(0x0054_A5F0, &[]));
    (tail_54a5f0, out)
}

/// `sub_450800` (0x00450800): `sub_4500D0(this)` then closes each nonzero
/// handle in the seven-dword global `dword_679650..dword_679668`.  Handles
/// at indices 0, 3 and 6 are overwritten with the undefined `v1/v2/v3`
/// values in the decompiled body (modelled as `UNINIT`); the other four are
/// cleared to zero.  Returns 1.
pub fn sub_450800(this: i32, handles: &mut [i32; 7]) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0045_00D0, &[this])];
    for (i, handle) in handles.iter_mut().enumerate() {
        if *handle != 0 {
            out.push(call(IMPORT_FCLOSE, &[*handle]));
            *handle = match i {
                0 | 3 | 6 => UNINIT,
                _ => 0,
            };
        }
    }
    (1, out)
}

/// `sub_451AD0` (0x00451AD0): asks `sub_453090(a1)`; results `0..=2`
/// (unsigned comparison) return the string produced by `sub_530080(opaque)`,
/// everything else returns the constant fallback `aHuh` (modelled as
/// `None`, since the literal bytes are not in the decompiled body).
pub fn sub_451ad0(kind: u32, resolved_value: i32) -> (Option<i32>, Vec<RetailCall>) {
    let mut out = vec![call(0x0045_3090, &[kind as i32])];
    if kind <= 2 {
        out.push(call(0x0053_0080, &[UNINIT]));
        (Some(resolved_value), out)
    } else {
        (None, out)
    }
}

#[cfg(test)]
mod tests_state_a {
    use super::*;

    fn targets(calls: &[RetailCall]) -> Vec<u32> {
        calls.iter().map(|c| c.target).collect()
    }

    #[test]
    fn sub_41fe10_sets_state_and_resets_only_power_of_two_values() {
        let mut state = 0;
        let (ret, calls) = sub_41fe10(16, 0, 0, &mut state);
        assert_eq!((ret, state), (16, 16));
        assert_eq!(targets(&calls), vec![0x420500, 0x4200A0]);
        for a1 in [17, 31, 33, 63, 65, 100, 127, 129] {
            let mut state = 0;
            let (ret, calls) = sub_41fe10(a1, 0, 0, &mut state);
            assert_eq!((ret, state), (a1, a1));
            assert!(calls.is_empty(), "unexpected reset for {a1}");
        }
        for a1 in [16, 32, 64, 128] {
            let mut state = 0;
            let (ret, calls) = sub_41fe10(a1, 0, 0, &mut state);
            assert_eq!((ret, state), (a1, a1));
            assert_eq!(targets(&calls), vec![0x420500, 0x4200A0]);
        }
        let mut state = 16;
        let (ret, calls) = sub_41fe10(16, 0, 0, &mut state);
        assert_eq!((ret, state), (16, 16));
        assert!(calls.is_empty());
        let mut state = 5;
        assert_eq!(sub_41fe10(0, 0, 0, &mut state), (0, vec![]));
        assert_eq!(state, 5);
        assert_eq!(sub_41fe10(16, 1, 0, &mut state), (0, vec![]));
        assert_eq!(sub_41fe10(16, 0, 3, &mut state), (3, vec![]));
        assert_eq!(state, 5);
    }

    #[test]
    fn sub_41ff30_state_machine_emits_known_branches() {
        assert!(sub_41ff30(1, 0, 1, 0, 0x77).is_empty());
        assert_eq!(targets(&sub_41ff30(1, 3, 0, 0, 0)), vec![0x420C30]);
        assert!(sub_41ff30(1, 5, 0, 0, 0x77).is_empty());
        let calls = sub_41ff30(0x1234, 5, 1, 2, 0x99);
        assert_eq!(targets(&calls), vec![0x54A560]);
        assert_eq!(calls[0].args, vec![0x1234, 0x5CEA80]);
        let calls = sub_41ff30(0x1234, 5, 1, 1, 0x99);
        assert_eq!(targets(&calls), vec![0x54A560, 0x54A4C0, 0x41F4C0]);
        assert_eq!(calls[1].args, vec![0, 0]);
        assert_eq!(calls[2].args, vec![0, 0x99, UNINIT]);
    }

    #[test]
    fn sub_420500_and_420570_share_the_drain_loop_and_state3_dispatch() {
        let mut state = 3;
        let calls = sub_420500(7, &mut state, 1, 5);
        assert_eq!(targets(&calls), vec![0x420B90]);
        assert_eq!(state, 3);
        let mut state = 5;
        let calls = sub_420570(0xAB, &mut state, 1, 2);
        assert_eq!(state, 0);
        assert_eq!(
            targets(&calls),
            vec![
                0x421720, 0x5499C0, 0x54A650, 0x54A790, 0x54A650, 0x54A790, 0x54A650, 0x54A4C8,
                0x4205E0, 0x41FD40
            ]
        );
        assert_eq!(calls[1].args, vec![0xAB, 1000]);
        assert_eq!(calls[9].args, vec![UNINIT]);
        let mut state = 5;
        let calls = sub_420500(1, &mut state, 0, 0);
        assert_eq!(
            targets(&calls),
            vec![0x5499C0, 0x54A650, 0x54A4C8, 0x4205E0, 0x41FD40]
        );
        assert_eq!(state, 0);
    }

    #[test]
    fn sub_4217f0_optional_and_second_dispatch() {
        let (ret, calls) = sub_4217f0(1, 0, 0, 0, 0x11, 0x22);
        assert_eq!((ret, targets(&calls)), (None, vec![]));
        let (ret, calls) = sub_4217f0(1, 1, 0, 0, 0x11, 0x22);
        assert_eq!(ret, Some(0x11));
        assert_eq!(targets(&calls), vec![0x54ADF0]);
        let (ret, calls) = sub_4217f0(1, 0, 1, 1, 0x11, 0x22);
        assert_eq!(ret, Some(0x22));
        assert_eq!(targets(&calls), vec![0x54ADF0]);
        let (ret, calls) = sub_4217f0(1, 1, 1, 1, 0x11, 0x22);
        assert_eq!(ret, Some(0x22));
        assert_eq!(targets(&calls), vec![0x54ADF0, 0x54ADF0]);
        assert_eq!(calls[0].args, vec![1, 0]);
    }

    #[test]
    fn sub_421d80_plateau_ramps_sign_and_fixed_mode() {
        let seg = [[0, 10, 20, 30, 0, 100, 60]];
        let run = |pos: i32, flip: i32, mode: bool, a4: bool, a3: i16| {
            sub_421d80(pos, &seg, a3, flip, mode, a4)
        };
        let (ret, calls) = run(10, 0, false, false, 0);
        assert_eq!(ret, 1);
        assert_eq!(targets(&calls), vec![0x42CE90]);
        assert_eq!(calls[0].args, vec![0x3FFF]);
        assert_eq!(run(5, 0, false, false, 0).1[0].args, vec![0]);
        assert_eq!(run(25, 0, false, false, 0).1[0].args, vec![0x8000]);
        assert_eq!(run(25, 1, false, false, 0).1[0].args, vec![0x8000]);
        assert_eq!(run(15, 1, false, false, 0).1[0].args, vec![49152]);
        assert_eq!(run(5, 1, false, false, 0).1[0].args, vec![0]);
        assert_eq!(run(30, 0, false, false, 0).1[0].args, vec![0x8000]);
        assert_eq!(run(10, 0, true, false, 0).1[0].args, vec![0x3FFF]);
        assert_eq!(run(10, 0, true, true, 0).1[0].args, vec![49152]);
        assert_eq!(run(10, 0, false, false, 0x7FFF).1[0].args, vec![0xBFFE]);
        assert_eq!(
            run(10, 0, false, false, 0),
            (1, vec![call(0x42CE90, &[0x3FFF])])
        );
    }

    #[test]
    fn sub_421d80_large_slope_uses_full_thirtytwo_bit_ramp() {
        let seg = [[0, 10, 20, 30, 0, 100, 100]];
        let (_, calls) = sub_421d80(9, &seg, 0, 0, false, false);
        assert_eq!(calls[0].args, vec![6912]);
        let (_, calls) = sub_421d80(9, &seg, 0, 1, false, false);
        assert_eq!(calls[0].args, vec![(-6912i32 as u16) as i32]);
        let (_, calls) = sub_421d80(9, &seg, 0, 1, false, false);
        assert_ne!(calls[0].args, vec![0]);
    }

    #[test]
    fn sub_421d80_terminates_on_minus_one_and_ignores_missing_segments() {
        let segs = [[0, 10, 20, 30, 0, 100, 60], [-1, 0, 0, 0, 0, 0, 0]];
        assert_eq!(sub_421d80(40, &segs, 0, 0, false, false), (0, vec![]));
        assert_eq!(sub_421d80(5, &segs[1..], 0, 0, false, false), (0, vec![]));
        assert_eq!(sub_421d80(5, &[], 0, 0, false, false), (0, vec![]));
    }

    #[test]
    fn sub_42e360_audio_state_reset_sequence_and_mode_branches() {
        let mut efd = 0;
        let (ret, calls) = sub_42e360(&mut efd, 1, 0, 0, 0, 0x55);
        assert_eq!((ret, efd), (0x55, 1));
        assert_eq!(
            targets(&calls),
            vec![0x42E790, 0x42E8A0, 0x42ED40, 0x42E8A0, 0x4217F0, 0x42F190, 0x54ADF0, 0x54A5F0]
        );
        assert_eq!(calls[5].args, vec![0, 0, 0, 0]);
        let mut efd = 0;
        let (ret, calls) = sub_42e360(&mut efd, 0, 2, 1, 1, 0x66);
        assert_eq!((ret, efd), (0x66, 1));
        assert_eq!(
            targets(&calls),
            vec![
                0x42E790, 0x42E8A0, 0x42E8A0, 0x42ED40, 0x4217F0, 0x42F190, 0x54ADF0, 0x42F190,
                0x54ADF0, 0x41F4C0, 0x54A5F0
            ]
        );
        assert_eq!(calls[7].args, vec![0, 0, 0, 1]);
        assert_eq!(calls[9].args, vec![0, 0, 1]);
    }

    #[test]
    fn sub_450800_closes_seven_slots_and_clears_or_poisons_them() {
        let mut handles = [1, 2, 0, 4, 5, 6, 7];
        let (ret, calls) = sub_450800(0x22, &mut handles);
        assert_eq!(ret, 1);
        assert_eq!(calls[0].args, vec![0x22]);
        assert_eq!(
            targets(&calls),
            vec![
                0x4500D0,
                IMPORT_FCLOSE,
                IMPORT_FCLOSE,
                IMPORT_FCLOSE,
                IMPORT_FCLOSE,
                IMPORT_FCLOSE,
                IMPORT_FCLOSE
            ]
        );
        assert_eq!(calls[1].args, vec![1]);
        assert_eq!(calls[6].args, vec![7]);
        assert_eq!(handles, [UNINIT, 0, 0, UNINIT, 0, 0, UNINIT]);
        let mut zeros = [0i32; 7];
        let (ret, calls) = sub_450800(5, &mut zeros);
        assert_eq!(ret, 1);
        assert_eq!(targets(&calls), vec![0x4500D0]);
        assert_eq!(zeros, [0i32; 7]);
    }

    #[test]
    fn sub_451ad0_unsigned_kind_bound_selects_resolved_or_fallback() {
        for kind in [0u32, 1, 2] {
            let (ret, calls) = sub_451ad0(kind, 0xCAFE);
            assert_eq!(ret, Some(0xCAFE));
            assert_eq!(targets(&calls), vec![0x453090, 0x530080]);
            assert_eq!(calls[0].args, vec![kind as i32]);
        }
        for kind in [3u32, 0x8000_0000, 0xFFFF_FFFF] {
            let (ret, calls) = sub_451ad0(kind, 0xCAFE);
            assert_eq!(ret, None);
            assert_eq!(targets(&calls), vec![0x453090]);
        }
    }
}

/// Symbolic operand for a string literal whose pointer is not a retail
/// constant in the decompiled body.
pub const STR_LITERAL: i32 = i32::MIN + 2;

/// `"%d.tmp"` formatting used by `sub_453270` and `sub_453430`
/// (`sprintf_(v10, "%d.tmp", id)`).
pub fn tmp_file_name(id: i32) -> String {
    format!("{id}.tmp")
}

/// `sub_453270` (0x00453270): builds `<prefix><a1>.tmp` through
/// `sub_450120(0, buf)`/`sprintf_`, opens it `"wb"`; when the open succeeds
/// it calls `sub_453170(handle, a3)`, closes the handle and returns that
/// BOOL normalised to `bool`.
pub fn sub_453270(
    a1: i32,
    _a2: i32,
    a3: i32,
    fopen_ok: bool,
    write_result: i32,
) -> (bool, Vec<RetailCall>) {
    let mut out = vec![call(0x0045_0120, &[0, STACK])];
    out.push(call(IMPORT_SPRINTF, &[STACK, STR_LITERAL, a1]));
    out.push(call(IMPORT_FOPEN, &[STACK, STR_LITERAL]));
    if !fopen_ok {
        return (false, out);
    }
    out.push(call(0x0045_3170, &[STACK, a3]));
    out.push(call(IMPORT_FCLOSE, &[STACK]));
    (write_result != 0, out)
}

/// `sub_453430` (0x00453430): clears `*a4` and `*a2`, builds the same
/// `<a1>.tmp` name, opens it `"rb"`, and when the open succeeds calls
/// `sub_453310(handle, a5)`, closes it, returning true iff that call returned
/// nonzero.
pub fn sub_453430(
    a1: i32,
    a2_out: &mut i32,
    _a3: i32,
    a4_out: &mut i32,
    a5: i32,
    fopen_ok: bool,
    read_result: i32,
) -> (bool, Vec<RetailCall>) {
    let mut out = Vec::new();
    *a4_out = 0;
    *a2_out = 0;
    out.push(call(0x0045_0120, &[0, STACK]));
    out.push(call(IMPORT_SPRINTF, &[STACK, STR_LITERAL, a1]));
    out.push(call(IMPORT_FOPEN, &[STACK, STR_LITERAL]));
    if !fopen_ok {
        return (false, out);
    }
    out.push(call(0x0045_3310, &[STACK, a5]));
    out.push(call(IMPORT_FCLOSE, &[STACK]));
    (read_result != 0, out)
}

/// `sub_4535A0` (0x004535A0): resolves the buffer through
/// `off_5B076C[a1]` or `sub_450220(a1)`, then repeatedly rewinds (`fseek`)
/// and reads 12 bytes (`fread`).  Modes 5 and 6 stop after a failed read;
/// otherwise `sub_453800(a1)` retries until it returns zero.  On a
/// successful read it publishes `dword_67966C`/`dword_679674` and returns 1.
pub fn sub_4535a0(
    a1: i32,
    table_entry: i32,
    allocated: i32,
    a3: i32,
    fread_returns: &[i32],
    retry_returns: &[i32],
    dword_67966c: i32,
    dword_679674: i32,
) -> (i32, Option<(i32, i32)>, Vec<RetailCall>) {
    let mut out = Vec::new();
    let v4 = if table_entry != 0 {
        table_entry
    } else {
        out.push(call(0x0045_0220, &[a1]));
        allocated
    };
    if v4 == 0 {
        return (0, None, out);
    }
    let mut fi = 0usize;
    let mut ri = 0usize;
    loop {
        out.push(call(IMPORT_FSEEK, &[a3, 0]));
        let fr = fread_returns.get(fi).copied().unwrap_or(0);
        fi += 1;
        out.push(call(IMPORT_FREAD, &[v4, 12]));
        if fr == 1 {
            break;
        }
        if a1 == 5 || a1 == 6 {
            return (0, None, out);
        }
        let r = retry_returns.get(ri).copied().unwrap_or(0);
        ri += 1;
        out.push(call(0x0045_3800, &[a1]));
        if r == 0 {
            return (r, None, out);
        }
    }
    (1, Some((dword_67966c, dword_679674)), out)
}

/// `sub_453660` (0x00453660): writes a record after resolving the buffer
/// (`off_5B076C[a1]` or `sub_450220(a1)`), requiring `sub_453790() != 0`
/// and `fwrite(buffer, dword_5B0734[a1]) == 1`.
pub fn sub_453660(
    a1: i32,
    a2: i32,
    a3: i32,
    table_entry: i32,
    allocated: i32,
    ready_453790: i32,
    write_result: i32,
    size_5b0734: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0045_0000, &[a1, a2, a3])];
    let v3 = if table_entry != 0 {
        table_entry
    } else {
        out.push(call(0x0045_0220, &[a1]));
        allocated
    };
    if v3 == 0 {
        return (0, out);
    }
    out.push(call(0x0045_3790, &[]));
    if ready_453790 == 0 {
        return (0, out);
    }
    out.push(call(IMPORT_FWRITE, &[v3, size_5b0734]));
    if write_result != 1 {
        return (0, out);
    }
    (write_result, out)
}

/// `sub_4536F0` (0x004536F0): asks `sub_44FEE0(a1,a2,a3)` first (nonzero ->
/// return 1), otherwise resolves the buffer like `sub_453660`, requires
/// `sub_453790() != 0`, and reads `fread(buffer, dword_5B0734[a1]) == 1`.
pub fn sub_4536f0(
    a1: i32,
    a2: i32,
    a3: i32,
    pre_result: i32,
    table_entry: i32,
    allocated: i32,
    ready_453790: i32,
    read_result: i32,
    size_5b0734: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0044_FEE0, &[a1, a2, a3])];
    if pre_result != 0 {
        return (1, out);
    }
    let v4 = if table_entry != 0 {
        table_entry
    } else {
        out.push(call(0x0045_0220, &[a1]));
        allocated
    };
    if v4 == 0 {
        return (0, out);
    }
    out.push(call(0x0045_3790, &[]));
    if ready_453790 == 0 {
        return (0, out);
    }
    out.push(call(IMPORT_FREAD, &[v4, size_5b0734]));
    if read_result != 1 {
        return (0, out);
    }
    (read_result, out)
}

/// `sub_459E60` (0x00459E60): clears `dword_6813BC`; when `dword_6813B8`
/// is zero it sets it to one, calls `sub_54D570()` and copies the same
/// second return word into `dword_6813AC/B0/B4` and `dword_81A9B8`.
/// Otherwise the C return variable is undefined, modelled as `None`.
pub fn sub_459e60(
    flag_6813b8: &mut i32,
    dword_6813bc: &mut i32,
    returned: i32,
    returned_second: i32,
) -> (Option<i32>, Option<[i32; 4]>, Vec<RetailCall>) {
    let mut out = Vec::new();
    *dword_6813bc = 0;
    if *flag_6813b8 == 0 {
        *flag_6813b8 = 1;
        out.push(call(0x0054_D570, &[]));
        return (
            Some(returned),
            Some([
                returned_second,
                returned_second,
                returned_second,
                returned_second,
            ]),
            out,
        );
    }
    (None, None, out)
}

/// `sub_462890` (0x00462890): when `sub_462830(a1)` is nonzero it fills a
/// local descriptor through `sub_451060(&dword_7C4B80,&dword_7C4CE0,&buf,0)`,
/// stores the resulting `v3` low word at `*(dword_5B21E4+118)` and its full
/// dword at `dword_68AB04`; always calls `sub_462630(a1)` and returns 0.
pub fn sub_462890(
    a1: i32,
    probe_462830: i32,
    value_v3: i32,
    word_at_5b21e4_118: &mut u16,
    dword_68ab04: &mut i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0046_2830, &[a1])];
    if probe_462830 != 0 {
        out.push(call(0x0045_1060, &[0x007C_4B80, 0x007C_4CE0, STACK, 0]));
        *word_at_5b21e4_118 = value_v3 as u16;
        *dword_68ab04 = value_v3;
    }
    out.push(call(0x0046_2630, &[a1]));
    (0, out)
}

/// `sub_465A80` (0x00465A80): looks up the "MainEffects" panel with
/// `sub_47EE80`, `sprintf_`s into `*(v2+88)`, then calls `sub_452880`,
/// `sub_526660` and `sub_463CC0`, returning 0.
pub fn sub_465a80(this: i32, panel_v2: i32) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x0047_EE80, &[this, STR_LITERAL])];
    out.push(call(IMPORT_SPRINTF, &[panel_v2 + 88, STR_LITERAL]));
    out.push(call(0x0045_2880, &[]));
    out.push(call(0x0052_6660, &[]));
    out.push(call(0x0046_3CC0, &[]));
    (0, out)
}

/// `sub_46BB20` (0x0046BB20): pushes 20 dwords of `a1` into four objects.
/// For each `i`: `object[i][4] = a1[16+i]`; when `a1[6] != 0` also
/// `object[i][6] = a1[8+2i]`, `object[i][7] = a1[9+2i]`.  A global flag
/// `dword_5B2B94` triggers `dword_9E800C(104,0)` and clearing; a changed
/// `a1[6]` triggers `dword_9E800C(1, a1[6])`.  Ends with
/// `sub_454E60(a1[2],a1[3],a1[5],a1[4])` and returns `a1[0]`.
pub fn sub_46bb20(
    a1: &[i32; 20],
    objects: &mut [[i32; 8]; 4],
    dword_5b2b94: &mut i32,
    dword_5b2b90: &mut i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = Vec::new();
    if *dword_5b2b94 != 0 {
        *dword_5b2b94 = 0;
        out.push(call(0x009E_800C, &[104, 0]));
    }
    for i in 0..4 {
        objects[i][4] = a1[16 + i];
    }
    if a1[6] != 0 {
        for i in 0..4 {
            objects[i][6] = a1[8 + 2 * i];
            objects[i][7] = a1[9 + 2 * i];
        }
        if *dword_5b2b90 != a1[6] {
            *dword_5b2b90 = a1[6];
            out.push(call(0x009E_800C, &[1, a1[6]]));
        }
    } else if *dword_5b2b90 != 0 {
        let v2 = a1[6];
        *dword_5b2b90 = 0;
        out.push(call(0x009E_800C, &[1, v2]));
    }
    out.push(call(0x0045_4E60, &[a1[2], a1[3], a1[5], a1[4]]));
    (a1[0], out)
}

/// `sub_4798D0` (0x004798D0): stores three `sub_530080` results in
/// `dword_68C320/324/328`, registers `sub_481A00(0,0,0,sub_479860)` and
/// returns 2.
pub fn sub_4798d0(this: i32, values: [i32; 3]) -> (i32, [i32; 3], Vec<RetailCall>) {
    let out = vec![
        call(0x0053_0080, &[this]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0048_1A00, &[0, 0, 0, 0x0047_9860]),
    ];
    (2, values, out)
}

/// `sub_479AA0` (0x00479AA0): reads `sub_4E0330()`; if
/// `dword_68C3F4 == 0 && sub_477590() != 0` it calls `sub_477880()` when
/// `dword_729284 == 0`, otherwise it calls `sub_548660(opaque, v2)`.
pub fn sub_479aa0(
    v2_4e0330: i32,
    dword_68c3f4: i32,
    probe_477590: i32,
    dword_729284: i32,
) -> (i32, Vec<RetailCall>) {
    let mut out = vec![call(0x004E_0330, &[])];
    if dword_68c3f4 == 0 && probe_477590 != 0 {
        if dword_729284 == 0 {
            out.push(call(0x0047_7880, &[]));
        }
    } else {
        out.push(call(0x0054_8660, &[UNINIT, v2_4e0330]));
    }
    (0, out)
}

/// `sub_47B850` (0x0047B850): two-word state machine.  A zero `+174` word
/// calls `sub_47B5B0(a1)` and refreshes `+172`; when `+172 != 0` and the
/// next `sub_4EC810()` returns 13, `+174` copies `+172`.  When `+174 != 0`
/// a second `sub_4EC810() == 13` calls `sub_47B400(a1)` returning its
/// 16-bit result, otherwise it calls `sub_47B5B0(a1)` again, clears `+174`
/// and returns `a1` truncated to 16 bits.
pub fn sub_47b850(
    a1: i32,
    word_172: &mut u16,
    word_174: &mut u16,
    b5b0_return: u16,
    ec810_returns: &[i32],
    b400_return: u16,
) -> (u16, Vec<RetailCall>) {
    let mut out = Vec::new();
    let mut ec_i = 0usize;
    if *word_174 == 0 {
        out.push(call(0x0047_B5B0, &[a1]));
        *word_172 = b5b0_return;
    }
    if *word_172 != 0 {
        let m = ec810_returns.get(ec_i).copied().unwrap_or(0);
        ec_i += 1;
        out.push(call(0x004E_C810, &[]));
        if m == 13 {
            *word_174 = *word_172;
        }
    }
    let result = a1 as u16;
    if *word_174 != 0 {
        let m = ec810_returns.get(ec_i).copied().unwrap_or(0);
        out.push(call(0x004E_C810, &[]));
        if m == 13 {
            out.push(call(0x0047_B400, &[a1]));
            return (b400_return, out);
        }
        out.push(call(0x0047_B5B0, &[a1]));
        *word_174 = 0;
        return (result, out);
    }
    (result, out)
}

/// `sub_47D010` (0x0047D010): when `dword_7C3C18 != 0`, calls
/// `sub_4F1E40` and, if nonzero, `sub_47C6B0(opaque)` (no state writes);
/// otherwise performs four `sub_530080` calls (first argument `this`),
/// stores the four results in `dword_68C5D8..E4` and registers
/// `sub_481A00(hi,hi,1,sub_47C980)`, returning 0.
pub fn sub_47d010(
    this: i32,
    dword_7c3c18: i32,
    probe_4f1e40: i32,
    call_values: [i32; 4],
    hi_v5: i32,
) -> (i32, Option<[i32; 4]>, Vec<RetailCall>) {
    let mut out = Vec::new();
    if dword_7c3c18 != 0 {
        out.push(call(0x004F_1E40, &[]));
        if probe_4f1e40 != 0 {
            out.push(call(0x0047_C6B0, &[UNINIT]));
        }
        return (0, None, out);
    }
    out.push(call(0x0053_0080, &[this]));
    out.push(call(0x0053_0080, &[UNINIT]));
    out.push(call(0x0053_0080, &[UNINIT]));
    out.push(call(0x0053_0080, &[UNINIT]));
    out.push(call(0x0048_1A00, &[hi_v5, hi_v5, 1, 0x0047_C980]));
    (0, Some(call_values), out)
}

/// `sub_47D0C0` (0x0047D0C0): four calls
/// (`sub_530080(this)`, `sub_530080(opaque)`, `sub_47C7E0(opaque)`,
/// `sub_530080(opaque)`) write `dword_68C5E8/EC/F0/F4`, then
/// `sub_481A00(hi,hi,1,sub_47CB90)`; returns 0.
pub fn sub_47d0c0(this: i32, values: [i32; 4], hi_v4: i32) -> (i32, [i32; 4], Vec<RetailCall>) {
    let out = vec![
        call(0x0053_0080, &[this]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0047_C7E0, &[UNINIT]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0048_1A00, &[hi_v4, hi_v4, 1, 0x0047_CB90]),
    ];
    (0, values, out)
}

/// `sub_47D140` (0x0047D140): wrap `dword_7C3C4C` to zero when it is
/// `>= dword_68C63C`, store `sub_530080(this)` in `dword_68C5F8`, then for
/// `dword_68C63C <= 1` write three `sub_530080` results to
/// `dword_68C624/628/62C` (leaving `630` unchanged), otherwise write
/// `sub_47C720(opaque)` and three `sub_530080` results to `624/628/62C/630`.
pub fn sub_47d140(
    dword_7c3c4c: &mut i32,
    dword_68c63c: i32,
    this: i32,
    value_5f8: i32,
    branch_values: [i32; 4],
    old_630: i32,
) -> (i32, i32, [i32; 4], Vec<RetailCall>) {
    let mut out = Vec::new();
    if *dword_7c3c4c >= dword_68c63c {
        *dword_7c3c4c = 0;
    }
    out.push(call(0x0053_0080, &[this]));
    let globals;
    if dword_68c63c <= 1 {
        out.push(call(0x0053_0080, &[UNINIT]));
        out.push(call(0x0053_0080, &[UNINIT]));
        out.push(call(0x0053_0080, &[UNINIT]));
        globals = [
            branch_values[0],
            branch_values[1],
            branch_values[2],
            old_630,
        ];
    } else {
        out.push(call(0x0047_C720, &[UNINIT]));
        out.push(call(0x0053_0080, &[UNINIT]));
        out.push(call(0x0053_0080, &[UNINIT]));
        out.push(call(0x0053_0080, &[UNINIT]));
        globals = branch_values;
    }
    out.push(call(0x0048_1A00, &[0, 0, 1, 0x0047_CD70]));
    (0, value_5f8, globals, out)
}

/// `sub_47D240` (0x0047D240): `dword_68C600 = 530080(this)`,
/// `dword_68C60C = 530080(opaque)`, `dword_68C610 = 530080(opaque)` (its
/// high dword repeated to `sub_4820F0(hi,&byte_7C4B30,10,1,sub_47C810,1)`),
/// returning 0.
pub fn sub_47d240(this: i32, values: [i32; 3], hi_v3: i32) -> (i32, [i32; 3], Vec<RetailCall>) {
    let out = vec![
        call(0x0053_0080, &[this]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0048_20F0, &[hi_v3, 0x007C_4B30, 10, 1, 0x0047_C810, 1]),
    ];
    (0, values, out)
}

/// `sub_47D2F0` (0x0047D2F0): stores three `sub_530080` results in
/// `dword_68C614/618/61C`, registers `sub_481A00(0,0,0,sub_47CEB0)` and
/// returns 0.
pub fn sub_47d2f0(this: i32, values: [i32; 3]) -> (i32, [i32; 3], Vec<RetailCall>) {
    let out = vec![
        call(0x0053_0080, &[this]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0048_1A00, &[0, 0, 0, 0x0047_CEB0]),
    ];
    (0, values, out)
}

/// `sub_478FB0` (0x00478FB0): stores `a1` in `dword_68C44C`, three
/// `sub_530080` results (first argument `a2`) in `dword_68C308/30C/310`,
/// then returns `sub_481A00(0,1,0,sub_478EC0)`.
pub fn sub_478fb0(
    a1: i32,
    a2: i32,
    values: [i32; 3],
    tail_481a00: i32,
) -> (i32, i32, [i32; 3], Vec<RetailCall>) {
    let out = vec![
        call(0x0053_0080, &[a2]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0053_0080, &[UNINIT]),
        call(0x0048_1A00, &[0, 1, 0, 0x0047_8EC0]),
    ];
    (tail_481a00, a1, values, out)
}

#[cfg(test)]
mod tests_state_b {
    use super::*;

    fn targets(calls: &[RetailCall]) -> Vec<u32> {
        calls.iter().map(|c| c.target).collect()
    }

    #[test]
    fn sub_453270_formats_tmp_name_and_writes_when_open_succeeds() {
        assert_eq!(tmp_file_name(7), "7.tmp");
        assert_eq!(tmp_file_name(-3), "-3.tmp");
        assert_eq!(tmp_file_name(0), "0.tmp");
        let (ret, calls) = sub_453270(7, 0, 0xAA, false, 0);
        assert!(!ret);
        assert_eq!(
            targets(&calls),
            vec![0x450120, IMPORT_SPRINTF, IMPORT_FOPEN]
        );
        assert_eq!(calls[0].args, vec![0, STACK]);
        assert_eq!(calls[1].args, vec![STACK, STR_LITERAL, 7]);
        assert_eq!(calls[2].args, vec![STACK, STR_LITERAL]);
        let (ret, calls) = sub_453270(7, 0, 0xAA, true, 1);
        assert!(ret);
        assert_eq!(
            targets(&calls),
            vec![
                0x450120,
                IMPORT_SPRINTF,
                IMPORT_FOPEN,
                0x453170,
                IMPORT_FCLOSE
            ]
        );
        assert_eq!(calls[3].args, vec![STACK, 0xAA]);
        assert_eq!(calls[4].args, vec![STACK]);
        assert!(!sub_453270(7, 0, 0xAA, true, 0).0);
    }

    #[test]
    fn sub_453430_zeros_two_outputs_and_reads_tmp_file() {
        let mut a2 = 0x11;
        let mut a4 = 0x22;
        let (ret, calls) = sub_453430(9, &mut a2, 0, &mut a4, 0xBB, false, 0);
        assert!(!ret);
        assert_eq!((a2, a4), (0, 0));
        assert_eq!(
            targets(&calls),
            vec![0x450120, IMPORT_SPRINTF, IMPORT_FOPEN]
        );
        assert_eq!(calls[1].args, vec![STACK, STR_LITERAL, 9]);
        let mut a2 = 0x11;
        let mut a4 = 0x22;
        let (ret, calls) = sub_453430(9, &mut a2, 0, &mut a4, 0xBB, true, 1);
        assert!(ret);
        assert_eq!(
            targets(&calls),
            vec![
                0x450120,
                IMPORT_SPRINTF,
                IMPORT_FOPEN,
                0x453310,
                IMPORT_FCLOSE
            ]
        );
        assert_eq!(calls[3].args, vec![STACK, 0xBB]);
        let mut a2 = 0;
        let mut a4 = 0;
        assert!(!sub_453430(9, &mut a2, 0, &mut a4, 0xBB, true, 0).0);
    }

    #[test]
    fn sub_4535a0_retries_reads_and_publishes_header_values() {
        let (ret, vals, calls) = sub_4535a0(1, 0x2000, 0, 0x55, &[0, 1], &[1], 0xAA, 0xBB);
        assert_eq!((ret, vals), (1, Some((0xAA, 0xBB))));
        assert_eq!(
            targets(&calls),
            vec![
                IMPORT_FSEEK,
                IMPORT_FREAD,
                0x453800,
                IMPORT_FSEEK,
                IMPORT_FREAD
            ]
        );
        assert_eq!(calls[0].args, vec![0x55, 0]);
        assert_eq!(calls[1].args, vec![0x2000, 12]);
        assert_eq!(calls[2].args, vec![1]);
        let (ret, vals, calls) = sub_4535a0(1, 0, 0x3000, 0x66, &[1], &[], 5, 6);
        assert_eq!((ret, vals), (1, Some((5, 6))));
        assert_eq!(targets(&calls), vec![0x450220, IMPORT_FSEEK, IMPORT_FREAD]);
        assert_eq!(calls[2].args, vec![0x3000, 12]);
        let (ret, _, calls) = sub_4535a0(1, 0, 0, 0, &[1], &[], 0, 0);
        assert_eq!(ret, 0);
        assert_eq!(targets(&calls), vec![0x450220]);
        let (ret, _, calls) = sub_4535a0(5, 0x2000, 0, 0, &[0], &[1], 0, 0);
        assert_eq!(ret, 0);
        assert_eq!(targets(&calls), vec![IMPORT_FSEEK, IMPORT_FREAD]);
        let (ret, _, calls) = sub_4535a0(7, 0x2000, 0, 0, &[0], &[0], 0, 0);
        assert_eq!(ret, 0);
        assert_eq!(targets(&calls), vec![IMPORT_FSEEK, IMPORT_FREAD, 0x453800]);
    }

    #[test]
    fn sub_453660_writes_only_after_ready_and_buffer_resolution() {
        let (ret, calls) = sub_453660(1, 2, 3, 0x4000, 0, 1, 1, 64);
        assert_eq!(ret, 1);
        assert_eq!(targets(&calls), vec![0x450000, 0x453790, IMPORT_FWRITE]);
        assert_eq!(calls[0].args, vec![1, 2, 3]);
        assert_eq!(calls[2].args, vec![0x4000, 64]);
        let (ret, calls) = sub_453660(1, 2, 3, 0, 0x5000, 1, 1, 64);
        assert_eq!(ret, 1);
        assert_eq!(
            targets(&calls),
            vec![0x450000, 0x450220, 0x453790, IMPORT_FWRITE]
        );
        assert_eq!(calls[3].args, vec![0x5000, 64]);
        let (ret, calls) = sub_453660(1, 2, 3, 0, 0, 1, 1, 64);
        assert_eq!((ret, targets(&calls)), (0, vec![0x450000, 0x450220]));
        let (ret, calls) = sub_453660(1, 2, 3, 0x4000, 0, 0, 1, 64);
        assert_eq!((ret, targets(&calls)), (0, vec![0x450000, 0x453790]));
        let (ret, calls) = sub_453660(1, 2, 3, 0x4000, 0, 1, 0, 64);
        assert_eq!(
            (ret, targets(&calls)),
            (0, vec![0x450000, 0x453790, IMPORT_FWRITE])
        );
    }

    #[test]
    fn sub_4536f0_pre_registration_and_read_paths() {
        let (ret, calls) = sub_4536f0(1, 2, 3, 2, 0, 0, 0, 0, 0);
        assert_eq!(ret, 1);
        assert_eq!(targets(&calls), vec![0x44FEE0]);
        assert_eq!(calls[0].args, vec![1, 2, 3]);
        let (ret, calls) = sub_4536f0(1, 2, 3, 0, 0x6000, 0, 1, 1, 32);
        assert_eq!(ret, 1);
        assert_eq!(targets(&calls), vec![0x44FEE0, 0x453790, IMPORT_FREAD]);
        assert_eq!(calls[2].args, vec![0x6000, 32]);
        let (ret, calls) = sub_4536f0(1, 2, 3, 0, 0, 0x7000, 1, 1, 32);
        assert_eq!(ret, 1);
        assert_eq!(
            targets(&calls),
            vec![0x44FEE0, 0x450220, 0x453790, IMPORT_FREAD]
        );
        assert_eq!(calls[3].args, vec![0x7000, 32]);
        let (ret, calls) = sub_4536f0(1, 2, 3, 0, 0, 0, 1, 1, 32);
        assert_eq!((ret, targets(&calls)), (0, vec![0x44FEE0, 0x450220]));
        let (ret, calls) = sub_4536f0(1, 2, 3, 0, 0x6000, 0, 0, 1, 32);
        assert_eq!((ret, targets(&calls)), (0, vec![0x44FEE0, 0x453790]));
        let (ret, calls) = sub_4536f0(1, 2, 3, 0, 0x6000, 0, 1, 0, 32);
        assert_eq!(
            (ret, targets(&calls)),
            (0, vec![0x44FEE0, 0x453790, IMPORT_FREAD])
        );
    }

    #[test]
    fn sub_459e60_first_run_copies_the_same_dword_to_four_globals() {
        let mut flag = 0;
        let mut cleared = 9;
        let (ret, vals, calls) = sub_459e60(&mut flag, &mut cleared, 0x1234, 0xAB);
        assert_eq!((ret, flag, cleared), (Some(0x1234), 1, 0));
        assert_eq!(vals, Some([0xAB; 4]));
        assert_eq!(targets(&calls), vec![0x54D570]);
        let mut flag = 5;
        let mut cleared = 9;
        let (ret, vals, calls) = sub_459e60(&mut flag, &mut cleared, 0x1234, 0xAB);
        assert_eq!((ret, vals, flag, cleared), (None, None, 5, 0));
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_462890_writes_word_and_dword_only_when_probe_is_nonzero() {
        let mut word = 0u16;
        let mut dword = 0i32;
        let (ret, calls) = sub_462890(0x10, 1, 0x1234_5678, &mut word, &mut dword);
        assert_eq!(ret, 0);
        assert_eq!((word, dword), (0x5678, 0x1234_5678));
        assert_eq!(targets(&calls), vec![0x462830, 0x451060, 0x462630]);
        assert_eq!(calls[1].args, vec![0x7C4B80, 0x7C4CE0, STACK, 0]);
        assert_eq!(calls[2].args, vec![0x10]);
        let mut word = 0xABCDu16;
        let mut dword = 7;
        let (ret, calls) = sub_462890(0x10, 0, 0x1234_5678, &mut word, &mut dword);
        assert_eq!(ret, 0);
        assert_eq!((word, dword), (0xABCD, 7));
        assert_eq!(targets(&calls), vec![0x462830, 0x462630]);
    }

    #[test]
    fn sub_465a80_sprintf_targets_panel_plus_88_then_runs_three_callbacks() {
        let (ret, calls) = sub_465a80(0x10, 0x1000);
        assert_eq!(ret, 0);
        assert_eq!(
            targets(&calls),
            vec![0x47EE80, IMPORT_SPRINTF, 0x452880, 0x526660, 0x463CC0]
        );
        assert_eq!(calls[0].args, vec![0x10, STR_LITERAL]);
        assert_eq!(calls[1].args[0], 0x1058);
        assert_eq!(calls[1].args[1], STR_LITERAL);
    }

    #[test]
    fn sub_46bb20_copies_four_objects_tracks_mode_and_calls_454e60() {
        let mut a1 = [0i32; 20];
        for (i, v) in a1.iter_mut().enumerate() {
            *v = 0x10 + i as i32;
        }
        let mut objects = [[0i32; 8]; 4];
        let mut b94 = 1;
        let mut b90 = 0;
        let (ret, calls) = sub_46bb20(&a1, &mut objects, &mut b94, &mut b90);
        assert_eq!((ret, b94, b90), (0x10, 0, 0x16));
        assert_eq!(targets(&calls), vec![0x9E800C, 0x9E800C, 0x454E60]);
        assert_eq!(calls[0].args, vec![104, 0]);
        assert_eq!(calls[1].args, vec![1, 0x16]);
        assert_eq!(calls[2].args, vec![0x12, 0x13, 0x15, 0x14]);
        for i in 0..4 {
            assert_eq!(objects[i][4], 0x20 + i as i32);
        }
        assert_eq!(objects[0][6], 0x18);
        assert_eq!(objects[0][7], 0x19);
        assert_eq!(objects[3][6], 0x1E);
        assert_eq!(objects[3][7], 0x1F);
        let (_, calls) = sub_46bb20(&a1, &mut objects, &mut b94, &mut b90);
        assert_eq!(targets(&calls), vec![0x454E60]);
        assert_eq!(calls[0].args, vec![0x12, 0x13, 0x15, 0x14]);
        let mut a1_zero = a1;
        a1_zero[6] = 0;
        let mut objects = [[0x77i32; 8]; 4];
        let mut b94 = 0;
        let mut b90 = 9;
        let (_, calls) = sub_46bb20(&a1_zero, &mut objects, &mut b94, &mut b90);
        assert_eq!((b90, b94), (0, 0));
        assert_eq!(targets(&calls), vec![0x9E800C, 0x454E60]);
        assert_eq!(calls[0].args, vec![1, 0]);
        for i in 0..4 {
            assert_eq!(objects[i][6], 0x77);
            assert_eq!(objects[i][7], 0x77);
        }
        let mut b94 = 0;
        let mut b90 = 0;
        let (_, calls) = sub_46bb20(&a1_zero, &mut objects, &mut b94, &mut b90);
        assert_eq!(targets(&calls), vec![0x454E60]);
    }

    #[test]
    fn sub_4798d0_stores_three_values_registers_callback_and_returns_two() {
        let (ret, vals, calls) = sub_4798d0(0x10, [0x11, 0x22, 0x33]);
        assert_eq!((ret, vals), (2, [0x11, 0x22, 0x33]));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x481A00]
        );
        assert_eq!(calls[0].args, vec![0x10]);
        assert_eq!(calls[1].args, vec![UNINIT]);
        assert_eq!(calls[2].args, vec![UNINIT]);
        assert_eq!(calls[3].args, vec![0, 0, 0, 0x479860]);
    }

    #[test]
    fn sub_479aa0_probe_gate_vs_548660_fallback() {
        let (ret, calls) = sub_479aa0(0x10, 0, 1, 0);
        assert_eq!(ret, 0);
        assert_eq!(targets(&calls), vec![0x4E0330, 0x477880]);
        let (_, calls) = sub_479aa0(0x10, 0, 1, 1);
        assert_eq!(targets(&calls), vec![0x4E0330]);
        for (f3f4, probe) in [(1, 1), (0, 0), (1, 0)] {
            let (_, calls) = sub_479aa0(0x10, f3f4, probe, 0);
            assert_eq!(targets(&calls), vec![0x4E0330, 0x548660]);
            assert_eq!(calls[1].args, vec![UNINIT, 0x10]);
        }
    }

    #[test]
    fn sub_47b850_word_state_machine_all_four_branches() {
        let mut w172 = 5;
        let mut w174 = 0;
        let (ret, calls) = sub_47b850(0x12345, &mut w172, &mut w174, 7, &[13, 13], 0xBEEF);
        assert_eq!(ret, 0xBEEF);
        assert_eq!((w172, w174), (7, 7));
        assert_eq!(
            targets(&calls),
            vec![0x47B5B0, 0x4EC810, 0x4EC810, 0x47B400]
        );
        let mut w172 = 0;
        let mut w174 = 0;
        let (r, calls) = sub_47b850(0x12345, &mut w172, &mut w174, 0, &[13], 0);
        assert_eq!((r, w172, w174), (0x2345, 0, 0));
        assert_eq!(targets(&calls), vec![0x47B5B0]);
        let mut w172 = 0;
        let mut w174 = 3;
        let (r, calls) = sub_47b850(0x12345, &mut w172, &mut w174, 0, &[], 0);
        assert_eq!((r, w172, w174), (0x2345, 0, 0));
        assert_eq!(targets(&calls), vec![0x4EC810, 0x47B5B0]);
        let mut w172 = 4;
        let mut w174 = 3;
        let (r, calls) = sub_47b850(0x12345, &mut w172, &mut w174, 0, &[12, 12], 0);
        assert_eq!((r, w172, w174), (0x2345, 4, 0));
        assert_eq!(targets(&calls), vec![0x4EC810, 0x4EC810, 0x47B5B0]);
        let mut w172 = 4;
        let mut w174 = 3;
        let (r, calls) = sub_47b850(0x12345, &mut w172, &mut w174, 0, &[13, 13], 0x77);
        assert_eq!((r, w172, w174), (0x77, 4, 4));
        assert_eq!(targets(&calls), vec![0x4EC810, 0x4EC810, 0x47B400]);
    }

    #[test]
    fn sub_47d010_and_47d0c0_register_callbacks_and_store_four_results() {
        let (ret, globals, calls) = sub_47d010(0x12, 1, 0, [0; 4], 0);
        assert_eq!((ret, globals), (0, None));
        assert_eq!(targets(&calls), vec![0x4F1E40]);
        let (_, _, calls) = sub_47d010(0x12, 1, 1, [0; 4], 0);
        assert_eq!(targets(&calls), vec![0x4F1E40, 0x47C6B0]);
        assert_eq!(calls[1].args, vec![UNINIT]);
        let (ret, globals, calls) = sub_47d010(0x12, 0, 0, [0x11, 0x22, 0x33, 0x44], 0x99);
        assert_eq!((ret, globals), (0, Some([0x11, 0x22, 0x33, 0x44])));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x530080, 0x481A00]
        );
        assert_eq!(calls[0].args, vec![0x12]);
        assert_eq!(calls[1].args, vec![UNINIT]);
        assert_eq!(calls[4].args, vec![0x99, 0x99, 1, 0x47C980]);
        let (ret, vals, calls) = sub_47d0c0(0x12, [1, 2, 3, 4], 0x55);
        assert_eq!((ret, vals), (0, [1, 2, 3, 4]));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x47C7E0, 0x530080, 0x481A00]
        );
        assert_eq!(calls[4].args, vec![0x55, 0x55, 1, 0x47CB90]);
    }

    #[test]
    fn sub_47d140_wrap_and_two_branch_layouts() {
        let mut c4c = 9;
        let (ret, v5f8, globals, calls) = sub_47d140(&mut c4c, 5, 0x12, 0x66, [1, 2, 3, 4], 7);
        assert_eq!((ret, v5f8, c4c), (0, 0x66, 0));
        assert_eq!(globals, [1, 2, 3, 4]);
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x47C720, 0x530080, 0x530080, 0x530080, 0x481A00]
        );
        assert_eq!(calls[5].args, vec![0, 0, 1, 0x47CD70]);
        let mut c4c = 2;
        let (ret, _, globals, calls) = sub_47d140(&mut c4c, 1, 0x12, 0x66, [1, 2, 3, 4], 7);
        assert_eq!(ret, 0);
        assert_eq!(c4c, 0);
        assert_eq!(globals, [1, 2, 3, 7]);
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x530080, 0x481A00]
        );
        let mut c4c = 1;
        let (_, _, globals, calls) = sub_47d140(&mut c4c, 2, 0, 0, [9, 8, 7, 6], 5);
        assert_eq!(c4c, 1);
        assert_eq!(globals, [9, 8, 7, 6]);
        assert!(targets(&calls).contains(&0x47C720));
    }

    #[test]
    fn sub_47d240_and_47d2f0_register_their_callbacks_with_exact_constants() {
        let (ret, vals, calls) = sub_47d240(0x12, [1, 2, 3], 0x55);
        assert_eq!((ret, vals), (0, [1, 2, 3]));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x4820F0]
        );
        assert_eq!(calls[3].args, vec![0x55, 0x7C4B30, 10, 1, 0x47C810, 1]);
        let (ret, vals, calls) = sub_47d2f0(0x12, [1, 2, 3]);
        assert_eq!((ret, vals), (0, [1, 2, 3]));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x481A00]
        );
        assert_eq!(calls[3].args, vec![0, 0, 0, 0x47CEB0]);
        assert_eq!(calls[0].args, vec![0x12]);
    }

    #[test]
    fn sub_478fb0_stores_a1_and_three_results_then_returns_registration_tail() {
        let (tail, a1, vals, calls) = sub_478fb0(0xAA, 0xBB, [1, 2, 3], 0x77);
        assert_eq!((tail, a1, vals), (0x77, 0xAA, [1, 2, 3]));
        assert_eq!(
            targets(&calls),
            vec![0x530080, 0x530080, 0x530080, 0x481A00]
        );
        assert_eq!(calls[0].args, vec![0xBB]);
        assert_eq!(calls[1].args, vec![UNINIT]);
        assert_eq!(calls[2].args, vec![UNINIT]);
        assert_eq!(calls[3].args, vec![0, 1, 0, 0x478EC0]);
    }
}
