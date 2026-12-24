//! Retail 4.50 alignment batch 224.
//!
//! Candidates were selected from `docs/data/function_inventory.json` entries
//! with `status == "untouched"`, `is_lib == false`, `is_thunk == false` and
//! `decompiled_ok == true`.  After a global scan of
//! `docs/FUNCTION_ALIGNMENT.md` and `crates/**/*.rs`, only 22 clean names were
//! left inside the requested `0x00401000..0x00480000` window.  The batch
//! therefore extends into the adjacent `0x004a0000..0x004e5000` window (11
//! functions) and the adjacent `0x00500000..0x00510000` window (9 small
//! functions; the actual EA span is `0x00404CC0..0x00509AB0`).
//!
//! Each helper restates one Hex-Rays function or one clearly delimited,
//! deterministic branch of it, with the decompiled constants, bit masks and
//! arithmetic order pinned by assertions.  Constants named `RET_*` were read
//! from `build/rdc/pairfinal.full.bin` (through its `ranges.json`) at the
//! virtual address quoted in the name; no image or visual metric is used.
//! External callees are represented by explicit inputs or closures so the
//! tests need neither game data nor a GPU.  Functions whose remaining
//! draw/OS/global state machine is not reconstructed stay `partial` in the
//! ledger; only the complete pure ports are `verified`.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00401000..0x00480000 window (the 22 names left unused there)
// ---------------------------------------------------------------------------

/// `dbl_591898` and `dbl_5918A0` from the pairfinal dump.
const RET_591898: f64 = -67.0545;
const RET_5918A0: f64 = 0.045774224105044226;

/// `sub_404CC0` (`0x00404CC0`), default-state branch: the pitch field
/// `a1+1712` is `(*(float *)(*(DWORD *)(a1+1140)+384) + dbl_591898) *
/// dbl_5918A0`.  The rest of `sub_404CC0` is a large event state machine on
/// `a1+1724` that calls many unrouted `sub_40xxxx` helpers.
pub fn sub_404cc0_pitch(raw: f32) -> f32 {
    ((raw as f64 + RET_591898) * RET_5918A0) as f32
}

/// `sub_404CC0` (`0x00404CC0`), switch cases 1..11 on `a1+1724` reduced to
/// the transitions decided by the decompiled booleans.  Returns
/// `(next_state, stored_state, clear_flag_0x20)`.
pub fn sub_404cc0_transition(
    state: u32,
    stored_state: u32,
    ev_403e80: bool,
    ev_404360: bool,
    ev_4041e0: bool,
    ev_402400: bool,
    ev_402a70: bool,
    near_41e6b0: bool,
    timer_expired: bool,
) -> (u32, u32, bool) {
    match state {
        2 => {
            if ev_403e80 {
                (6, stored_state, false)
            } else {
                (2, stored_state, ev_404360)
            }
        }
        3 => {
            if ev_403e80 {
                (6, stored_state, false)
            } else if near_41e6b0 {
                (stored_state, stored_state, false)
            } else {
                (3, stored_state, false)
            }
        }
        4 => {
            if ev_4041e0 {
                (5, stored_state, false)
            } else if ev_403e80 {
                (6, stored_state, false)
            } else {
                (4, stored_state, false)
            }
        }
        5 => {
            if ev_403e80 {
                (6, stored_state, false)
            } else if !ev_4041e0 {
                (4, stored_state, false)
            } else {
                (5, stored_state, false)
            }
        }
        6 => {
            if ev_402400 {
                (8, stored_state, false)
            } else if ev_402a70 {
                (1, stored_state, false)
            } else {
                (6, stored_state, false)
            }
        }
        7 => (7, stored_state, false),
        8 => (if timer_expired { 1 } else { 8 }, stored_state, false),
        9 => {
            if ev_403e80 {
                (6, stored_state, false)
            } else {
                (9, stored_state, false)
            }
        }
        10 => {
            if ev_403e80 {
                (6, stored_state, false)
            } else {
                (10, stored_state, false)
            }
        }
        11 => {
            if timer_expired {
                (5, stored_state, false)
            } else {
                (11, stored_state, false)
            }
        }
        _ => (1, 1, false),
    }
}

/// `flt_591660` = 0.0015, `dword_5CCA54` = 38.0, `dword_5CCA58` = 4.0 from
/// the pairfinal dump.
const RET_591660: f32 = 0.0015;
const RET_5CCA54: f32 = 38.0;
const RET_5CCA58: f32 = 4.0;

/// `sub_40E610` (`0x0040E610`): `var_18 = 1.0 + *(a1+0x43C) * 0.0015`, and
/// the two camera offsets `38.0 * var_18` / `4.0 * var_18`, both scaled by
/// `*(a1+0x81C)` when that field is below 1.0.
pub fn sub_40e610_gain(pitch_rate: f32) -> f32 {
    1.0 + pitch_rate * RET_591660
}

pub fn sub_40e610_offsets(pitch_rate: f32, field_81c: f32) -> (f32, f32) {
    let gain = sub_40e610_gain(pitch_rate);
    let mut x = RET_5CCA54 * gain;
    let mut y = RET_5CCA58 * gain;
    if field_81c < 1.0 {
        x *= field_81c;
        y *= field_81c;
    }
    (x, y)
}

/// `sub_40EE90` (`0x0040EE90`): fixed-point step
/// `dword_689DBC = dword_5B2C48 * dword_5B2C44`,
/// `dword_5B2C44 = low16(product)` and the frame table index
/// `(14 * ((product & 0xFFFF00) >> 8)) >> 16`.
pub fn sub_40ee90_fixed_point(multiplier: u32, accumulator: u32) -> (u32, u32, u32) {
    let product = multiplier.wrapping_mul(accumulator);
    let next_accumulator = product & 0xFFFF;
    let table_index = 14u32.wrapping_mul((product & 0x00FF_FF00) >> 8) >> 16;
    (product, next_accumulator, table_index)
}

/// `sub_40F570` (`0x0040F570`): `dword_7C4D10` selects the `(var_44,
/// var_34)` pair multiplier: 0 -> (0.8, 1.5), 1 -> (0.9, 1.25),
/// 2 -> (0.95, 1.1); any other value leaves both unchanged.
/// Doubles at `0x591748..0x591770` read from the pairfinal dump.
pub fn sub_40f570_scale(mode: i32, a: f32, b: f32) -> (f32, f32) {
    let (ka, kb): (f64, f64) = match mode {
        0 => (0.8, 1.5),
        1 => (0.9, 1.25),
        2 => (0.95, 1.1),
        _ => (1.0, 1.0),
    };
    ((a as f64 * ka) as f32, (b as f64 * kb) as f32)
}

/// `dbl_5918A8` = 20.11635, `dbl_5918B0` = 0.8, `dbl_5918B8` = 3.0.
const RET_5918A8: f64 = 20.11635;
const RET_5918B0: f64 = 0.8;
const RET_5918B8: f64 = 3.0;

/// `sub_4123A0` (`0x004123A0`): default-state field `a1+1712` uses the same
/// `(raw + dbl_591898) * dbl_5918A0` expression as `sub_404CC0`.
pub fn sub_4123a0_pitch(raw: f32) -> f32 {
    sub_404cc0_pitch(raw)
}

/// `sub_4123A0` case 5: on `word[a1+420]==0`, `float[a1+128] > 0.8` and
/// `(float[a1+2084] < 3.0 || now > race.deadline)` increment the per-car
/// counter at `dword_5CC590[6*counter]` capped at 5, then enter state 6.
pub fn sub_4123a0_penalty_gate(
    word_420: u16,
    speed: f32,
    depth: f32,
    now: i32,
    deadline: i32,
) -> bool {
    word_420 == 0 && (speed as f64) > RET_5918B0 && ((depth as f64) < RET_5918B8 || now > deadline)
}

pub fn sub_4123a0_bump_penalty(counter: i32) -> i32 {
    if counter + 1 <= 5 {
        counter + 1
    } else {
        5
    }
}

/// `sub_4123A0` case 2: guard `float[a1+2084] <= dbl_5918A8 && sub_41E6B0()`
/// toggles flag bit 1 of `byte[a1+1449]`, sets bit 0x10 and restarts from the
/// stored state.
pub fn sub_4123a0_low_depth_guard(depth: f32, sub_41e6b0_nonzero: bool) -> bool {
    (depth as f64) <= RET_5918A8 && sub_41e6b0_nonzero
}

/// `sub_416590` (`0x00416590`): the two door-tone rolls.  `sub_5474D8`
/// yields a 64-bit value; the high-roll test is `(value % modulus) > 0x32`
/// and the secondary test `(value % 100) <= 0x32` selects tone 6 instead of
/// the mode tone (mode 0/2 -> 8, mode 1 -> 7).
pub fn sub_416590_roll_high(roll: u64, modulus: u32) -> bool {
    modulus != 0 && roll % u64::from(modulus) > 0x32
}

pub fn sub_416590_mode_tone(mode: i32) -> i32 {
    if mode == 1 {
        7
    } else {
        8
    }
}

pub fn sub_416590_pick_tone(mode_tone: i32, high: bool, secondary_roll: u64) -> i32 {
    if high {
        if secondary_roll % 100 <= 0x32 {
            6
        } else {
            mode_tone
        }
    } else {
        mode_tone
    }
}

/// `sub_422310` (`0x00422310`): `v84` is `dword_8B1BA0[v83]` capped at 100;
/// the fade-out branch calls `sub_54ADF0(0, (55 * dword_7C3D00 * v84 / 100)
/// >> 7)`.  `v83` is `a4` when `dword_7C4BEC == 1`, otherwise 0.
pub fn sub_422310_capped(count: i32) -> i32 {
    if count > 100 {
        100
    } else {
        count
    }
}

pub fn sub_422310_fade_gain(master_gain: i32, capped: i32) -> i32 {
    let num = 55i64 * i64::from(master_gain) * i64::from(capped);
    let quotient = (num / 100) as i32;
    quotient >> 7
}

/// `sub_427E10` (`0x00427E10`): the pitch scalar of a sound record.
/// `v33 = (i16)word * (i16)word`, `v30 = 127 * (v33 - field12) / v33`.
/// Signed x86 division truncates toward zero.
pub fn sub_427e10_pitch(word: i16, field12: i32) -> i32 {
    let squared = i32::from(word) * i32::from(word);
    if squared == 0 {
        0
    } else {
        127 * (squared - field12) / squared
    }
}

/// `sub_427E10`: when the computed pitch is non-zero the call receives the
/// computed transform pointer, otherwise a null pointer.
pub fn sub_427e10_pitch_pointer(nonzero: bool) -> Option<u8> {
    if nonzero {
        Some(1)
    } else {
        None
    }
}

/// `sub_42AA20` (`0x0042AA20`): bank-name selection.  The outer branch is
/// `dword_7C4BEC != 1 || a2 == 1`; the selected bank has a fixed fallback
/// name when the file is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailBankName {
    Careng,
    Ocareng,
    Scareng,
    Engine,
    Genocar,
    Sengine,
}

pub fn sub_42aa20_bank_name(
    dword_5aebf4: i32,
    dword_7c4bec: i32,
    a2: i32,
) -> Option<RetailBankName> {
    if dword_5aebf4 == 0 {
        return None;
    }
    if dword_7c4bec != 1 || a2 == 1 {
        if a2 != 0 {
            Some(RetailBankName::Ocareng)
        } else {
            Some(RetailBankName::Careng)
        }
    } else {
        Some(RetailBankName::Scareng)
    }
}

pub fn sub_42aa20_bank_fallback(name: RetailBankName) -> RetailBankName {
    match name {
        RetailBankName::Careng => RetailBankName::Engine,
        RetailBankName::Ocareng => RetailBankName::Genocar,
        RetailBankName::Scareng => RetailBankName::Sengine,
        other => other,
    }
}

/// Eleven voice gains at `0x5BCEFC..0x5BCF24` and the twelfth at `0x5BCF28`
/// (pairfinal dump): 0.25, 0.25, 0.5, 1, 20, 1, 35, 1, 1, 2, 19 and 10.
pub const RET_VOICE_GAINS: [f32; 12] = [
    0.25, 0.25, 0.5, 1.0, 20.0, 1.0, 35.0, 1.0, 1.0, 2.0, 19.0, 10.0,
];

/// The `dbl_59243D + 8*index` scale table read from the pairfinal dump.
pub const RET_VOICE_SCALES: [f64; 9] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9];

/// `sub_42AD90` (`0x0042AD90`): after each `sub_4F7340()` the voice level
/// is the sum of the first eleven gains (accumulated in double) plus the
/// twelfth gain times a per-call scale.  `sub_42AD90` uses scales
/// `0.1..0.9` at `0x59243D..0x59247D`.
pub fn sub_42ad90_voice_gain(gains: [f32; 12], scale: f64) -> f32 {
    let mut sum = 0.0f64;
    for gain in gains.iter().take(11) {
        sum += f64::from(*gain);
    }
    sum += f64::from(gains[11]) * scale;
    sum as f32
}

pub fn sub_42ad90_scale(slot: usize) -> Option<f64> {
    RET_VOICE_SCALES.get(slot).copied()
}

/// `sub_42B920` (`0x0042B920`): same voice-level sum, with the 12th-gain
/// scales at `0x5924FD` (0.1) and `0x592505` (0.2) for the car branches.
pub fn sub_42b920_voice_gain(gains: [f32; 12], scale: f64) -> f32 {
    sub_42ad90_voice_gain(gains, scale)
}

/// Inner step of `sub_430450` (`0x00430450`): the 3x3 transform applied to each
/// vertex inside the full G12 pursuit-block emitter.  `out[c] = v[0]*m[c] +
/// v[1]*m[3+c] + v[2]*m[6+c]` (the decompiled x87 order accumulates the three
/// products per output component).  Round 649 completes the whole body in
/// [`sub_430450_emit`]; this helper is kept as the standalone transform slice.
pub fn sub_430450_transform(v: [f32; 3], m: [f32; 9]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        out[c] = v[0] * m[c] + v[1] * m[3 + c] + v[2] * m[6 + c];
    }
    out
}

/// Round 647 dump scan for `sub_430450`: planar speed bits (`*(f32*)(racer +
/// 0x19C)`) for the 8 racers of each dump (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause).  The function's entry
/// gate is `planar_speed > 2.0` (`0x00430476 fcomp dbl_5927AC`, 2.0), so
/// racers 1..7 of pairfinal / inputlive / inputlive2 pass the gate while the
/// other four dumps are all zero (dialog has no racers at all).
pub const R647_430450_PLANAR_SPEED_BITS: [[u32; 8]; 7] = [
    [
        0x3E2091F7, 0x40B58E53, 0x4096C122, 0x409D75C8, 0x40ADEEC2, 0x4084C857, 0x408C2E95,
        0x40692A51,
    ],
    [0; 8],
    [0; 8],
    [
        0x3E1D15E7, 0x41B03AC5, 0x41A043F6, 0x4197056B, 0x41999695, 0x41881398, 0x418E7FBD,
        0x418E2557,
    ],
    [
        0x3E1D154D, 0x41B11131, 0x4193A7DA, 0x41997211, 0x419D32A9, 0x41944226, 0x41AA6DE3,
        0x418DF0EA,
    ],
    [0; 8],
    [0; 8],
];
/// Round 647: caller gate `dword_661A7C` in all seven dumps is zero, so
/// `sub_4496D0` never reaches the `sub_430450(a1)` call.
pub const R647_430450_CALL_GATE: [u32; 7] = [0; 7];
/// Round 647: the `4 x 132` dword work-block table at `0x5CBD4C` has zero
/// non-zero dwords in each of the seven dumps.
pub const R647_430450_BLOCK_NONZERO: [u32; 7] = [0; 7];
/// Round 647 Unicorn on dump code + dump memory (`LEmu.call(0x430450, EAX =
/// racer)`): with `planar_speed > 2.0` the four-slot loop runs over the
/// all-zero block table and the `__int16` AX return is 3; with
/// `planar_speed <= 2.0` the return is the `fnstsw` status word 0x0100.
pub const R647_430450_ORACLE_AX_LOOP: u16 = 3;
pub const R647_430450_ORACLE_AX_CLOSED: u16 = 0x0100;

// ---------------------------------------------------------------------------
// Round 649: complete model of sub_430450 (0x00430450, 865 B)
// ---------------------------------------------------------------------------

/// Byte stride of the four 132-dword work blocks at `0x5CBD4C`
/// (`dword_5CBD4C[132 * i]`; 132 dwords = 528 B = 0x210).
pub const R649_430450_BLOCK_BYTES: usize = 132 * 4;
/// Byte offset of the first of the three 39-dword entries in a block
/// (`&dword_5CBD4C[132*i + 11]` = block + 0x2C).
pub const R649_430450_ENTRY_BASE: usize = 0x2C;
/// Byte stride of the three entries (`39` dwords = 0x9C).
pub const R649_430450_ENTRY_BYTES: usize = 39 * 4;
/// `dbl_5927AC` = 2.0: the planar-speed gate (`fcomp dbl_5927AC`) and the
/// clamp of `planar_speed * 0.02`.
pub const R649_430450_SPEED_GATE: f64 = 2.0;
/// `flt_5927B4` = 4.0: scales the racer's basis row zero (`+0x34..+0x3C`).
pub const R649_430450_ROW0_SCALE: f64 = 4.0;
/// `flt_5927B8` = -1.0: applied to the scaled row zero when `out[0] < 0`.
pub const R649_430450_ROW0_NEGATE: f64 = -1.0;
/// `dbl_5927BC` = 0.02: the planar-speed factor before the 2.0 clamp.
pub const R649_430450_HEIGHT_FACTOR: f64 = 0.02;
/// `dbl_5927C4` = 10.0: multiplier of the clamped factor added to `out[1]`.
pub const R649_430450_HEIGHT_SCALE: f64 = 10.0;
/// `flt_5AA0F4` = 2^-16 (bits `0x37800000`): `sub_54B9B0` scales the u16
/// returned by `sub_5474D8` into a turn value.
pub const R649_430450_RANDOM_UNIT: f64 = 1.0 / 65536.0;
/// `0x41700000` = 15.0f32 written to racer+0x1AC in the re-init branch.
pub const R649_430450_REINIT_MARKER_BITS: u32 = 0x4170_0000;
/// Immediate `0x60009` written to racer+0x1C8 in the re-init branch.
pub const R649_430450_REINIT_FLAG: u32 = 0x60009;

/// Racer fields read/written by the full `sub_430450` body.  Field names keep
/// the retail offsets where the structure meaning is not established.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R649430450Racer {
    /// `+0x08..+0x10`: position (also copied to `+0x1BC..+0x1C4`).
    pub position: [f32; 3],
    /// `+0x14..+0x1C`: velocity vector added to the emitted position.
    pub velocity: [f32; 3],
    /// `+0x34..+0x58`: 3x3 basis, row-major (right, up, forward).
    pub basis: [f32; 9],
    /// `+0x90..+0x98`: cull half extents for out[0], out[1], out[2].
    pub extents: [f32; 3],
    /// `+0x19C`: planar speed used by the entry gate and the height term.
    pub planar_speed: f32,
    /// `+0x1A8`: cleared in the re-init branch.
    pub field_1a8: u32,
    /// `+0x1AC`: tested as `& 0x7FFFFFFF`; set to 15.0f32 when zero.
    pub field_1ac: u32,
    /// `+0x1B0..+0x1B8`: cleared in the re-init branch (dump `5C3A30` = 0).
    pub field_1b0: [f32; 3],
    /// `+0x1BC..+0x1C4`: set to `position` in the re-init branch.
    pub field_1bc: [f32; 3],
    /// `+0x1C8`: set to `0x60009` in the re-init branch.
    pub field_1c8: u32,
}

/// One of the three 39-dword entries of a work block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R649430450Entry {
    /// `v69[0]` (`entry+0x00`): only zero entries are filled.
    pub state: u32,
    /// `entry+0x08..+0x2C`: 3x3 matrix rotated in place by the 3 turn values.
    pub basis: [f32; 9],
    /// `entry+0x2C..+0x38`: anchor subtracted from the racer position.
    pub anchor: [f32; 3],
    /// `entry+0x38..+0x44`: emitted position (out[1] gets the height term).
    pub out: [f32; 3],
}

/// One 132-dword work block of `dword_5CBD4C`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R649430450Block {
    /// `dword_5CBD4C[132*i]`: zero blocks are skipped.
    pub state: u32,
    /// The three 39-dword entries at `block + 0x2C + 0x9C*j`.
    pub entries: [R649430450Entry; 3],
}

/// Complete model of `sub_430450` (`0x00430450`, 865 B, EAX = racer).
///
/// Returns the AX value of the function: `0x0100` when the planar-speed gate
/// is closed (`!(planar_speed > 2.0)`, the `fnstsw` status word), otherwise 3
/// (the last loop index `i` moved to AX at `0x43048c`).
///
/// `next_random_u16` stands for the return value of `sub_5474D8`; the three
/// draws per accepted entry are converted by `sub_54B9B0` to
/// `u16 * 2^-16` turns and passed to the X / Y / Z inverse rotation helpers
/// `sub_547270` / `sub_547340` / `sub_547410` in that order.  The arithmetic
/// that the retail x87 code keeps in 80-bit registers is evaluated in f64 and
/// stored back as f32 at exactly the points where the original uses `fstp
/// dword` (`out[c]`, each placed component, and out[1] after the height add).
#[allow(clippy::needless_range_loop)]
pub fn sub_430450_emit(
    racer: &mut R649430450Racer,
    blocks: &mut [R649430450Block; 4],
    mut next_random_u16: impl FnMut() -> u16,
) -> u16 {
    if racer.planar_speed.is_nan() || racer.planar_speed <= R649_430450_SPEED_GATE as f32 {
        return 0x0100;
    }
    for block in blocks.iter_mut() {
        if block.state == 0 {
            continue;
        }
        for entry in block.entries.iter_mut() {
            if entry.state != 0 {
                continue;
            }
            let mut delta = [0.0_f64; 3];
            for k in 0..3 {
                delta[k] = f64::from(racer.position[k]) - f64::from(entry.anchor[k]);
            }
            let mut transformed = [0.0_f32; 3];
            for c in 0..3 {
                let v = delta[0] * f64::from(racer.basis[c])
                    + delta[1] * f64::from(racer.basis[3 + c])
                    + delta[2] * f64::from(racer.basis[6 + c]);
                transformed[c] = v as f32;
            }
            if !(transformed[0].abs() < racer.extents[0]
                && transformed[1].abs() < racer.extents[1]
                && transformed[2].abs() < racer.extents[2])
            {
                continue;
            }
            let mut row0 = [
                f64::from(racer.basis[0]) * R649_430450_ROW0_SCALE,
                f64::from(racer.basis[1]) * R649_430450_ROW0_SCALE,
                f64::from(racer.basis[2]) * R649_430450_ROW0_SCALE,
            ];
            if transformed[0] < 0.0 {
                for v in row0.iter_mut() {
                    *v *= R649_430450_ROW0_NEGATE;
                }
            }
            let mut placed = [0.0_f32; 3];
            for k in 0..3 {
                placed[k] = (row0[k] + f64::from(racer.velocity[k])) as f32;
            }
            let height = f64::from(racer.planar_speed) * R649_430450_HEIGHT_FACTOR;
            let height = if height <= 2.0 { height } else { 2.0 };
            placed[1] = (f64::from(placed[1]) + height * R649_430450_HEIGHT_SCALE) as f32;
            entry.out = placed;
            entry.state = 1;

            let turns_x = (f64::from(next_random_u16()) * R649_430450_RANDOM_UNIT) as f32;
            let turns_y = (f64::from(next_random_u16()) * R649_430450_RANDOM_UNIT) as f32;
            let turns_z = (f64::from(next_random_u16()) * R649_430450_RANDOM_UNIT) as f32;
            entry.basis = crate::retail_align_batch184::sub_547270_left_rotate_x_inverse(
                entry.basis,
                turns_x,
            );
            entry.basis =
                crate::retail_align_batch161::retail_left_mul_y_inverse(entry.basis, turns_y);
            entry.basis =
                crate::retail_align_batch161::retail_left_mul_z_inverse(entry.basis, turns_z);

            if racer.field_1ac & 0x7FFF_FFFF == 0 {
                racer.field_1ac = R649_430450_REINIT_MARKER_BITS;
                racer.field_1b0 = [0.0; 3];
                racer.field_1c8 = R649_430450_REINIT_FLAG;
                racer.field_1a8 = 0;
                racer.field_1bc = racer.position;
            }
        }
    }
    3
}

// ---- Round 649 observed-state oracle constants (7/7 dump code, pairfinal
// racer 1 scratch state written into Unicorn's private memory copy only) ----

/// Round 649: natural call `sub_430450(racer)` on every dumped racer with the
/// untouched (all-zero) `0x5CBD4C` arena.  `0xFFFF` marks dialog's absent
/// racers (dword_661A60 == 0).  For the 21 racers whose planar_speed > 2.0
/// (pairfinal / inputlive / inputlive2 racers 1..7) the empty four-block loop
/// returns 3; the other 27 racers return the fnstsw status 0x0100.
pub const R649_430450_ORACLE_NATURAL_RET: [[u16; 8]; 7] = [
    [
        0x0100, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003,
    ],
    [
        0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100,
    ],
    [
        0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100,
    ],
    [
        0x0100, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003,
    ],
    [
        0x0100, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003, 0x0003,
    ],
    [
        0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF,
    ],
    [
        0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100, 0x0100,
    ],
];
/// Round 649 oracle: the 12 `sub_5474D8` u16 returns consumed by the four
/// accepted entries of the rich injected scenario.
pub const R649_430450_ORACLE_RICH_SEQ: [u16; 12] = [
    0x4000, 0x1234, 0x8000, 0x2000, 0x1800, 0x9000, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666,
];
/// Round 649 oracle: the three `sub_5474D8` returns of the clamp scenario.
pub const R649_430450_ORACLE_CLAMP_SEQ: [u16; 3] = [0x0000, 0x8000, 0xC000];
/// Round 649 oracle: block states of the rich injected 0x5CBD4C image.
pub const R649_430450_ORACLE_BLOCK_STATES: [u32; 4] = [1, 0, 1, 1];
/// Round 649 oracle: initial entry states of the rich injected image.
pub const R649_430450_ORACLE_ENTRY_STATES: [[u32; 3]; 4] =
    [[0, 1, 0], [1, 1, 1], [0, 0, 0], [0, 1, 0]];
/// Round 649 oracle: anchor f32 bits for the 12 entries (entry-major).  Entries
/// 6/7/8 deliberately push one transformed component past its cull extent.
pub const R649_430450_ORACLE_ANCHOR_BITS: [[u32; 3]; 12] = [
    [0xC28DF1DA, 0x40CA6F5E, 0x424F348E],
    [0x00000000, 0x00000000, 0x00000000],
    [0xC28E5840, 0x40CA6F5E, 0x424F348E],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0xC285142D, 0x40A96FEB, 0x422BCA50],
    [0xC28E2507, 0xC066D58B, 0x4253D501],
    [0xC278A2CF, 0x40DB3815, 0x42613798],
    [0xC28E250D, 0x40CA6F5E, 0x424F348E],
    [0x00000000, 0x00000000, 0x00000000],
    [0xC28E5840, 0x40CA6F5E, 0x424F348E],
];
/// Round 649 oracle: flat entry indices (i*3+j) accepted by the rich scenario.
pub const R649_430450_ORACLE_RICH_PASS: [usize; 4] = [0, 2, 9, 11];
/// Round 649 oracle: final `out` bits of the four accepted entries.
pub const R649_430450_ORACLE_RICH_OUT: [[u32; 3]; 4] = [
    [0x40547CFC, 0x3EE112DB, 0xC0D4A1B4],
    [0x40DE47DC, 0x3EE1174B, 0x3EF87340],
    [0x40547CFC, 0x3EE112DB, 0xC0D4A1B4],
    [0x40DE47DC, 0x3EE1174B, 0x3EF87340],
];
/// Round 649 oracle: final entry basis bits of the four accepted entries.
/// These come out of the real dump code (fsin/fcos + the 3 inverse rotations).
pub const R649_430450_ORACLE_RICH_MATRIX: [[u32; 9]; 4] = [
    [
        0xBF66DF6A, 0xBEDD3683, 0x34C1A0F3, 0xB48F99F7, 0xB494696A, 0xBF800000, 0x3EDD3683,
        0xBF66DF6A, 0x340F99F7,
    ],
    [
        0xBF44A74F, 0xBF222FC8, 0x3DBD1FE6, 0x3EA2E9B9, 0xBF00C10A, 0xBF4DB9E2, 0x3F0E39D9,
        0xBF168317, 0x3F168319,
    ],
    [
        0x3E53C038, 0x3F765540, 0x3E3544D2, 0xBF22EA34, 0xBBA88238, 0x3F45776D, 0x3F3E3E2D,
        0xBE8B588B, 0x3F1C7D9D,
    ],
    [
        0x3ECF174C, 0xBF421A60, 0x3F02E9DB, 0x3E9678FF, 0xBED7EECF, 0xBF5B9672, 0x3F5DB4E5,
        0x3EFE9589, 0x3D56028E,
    ],
];
/// Round 649 oracle: final entry states after the rich scenario.
pub const R649_430450_ORACLE_RICH_ENTRY_STATE: [u32; 12] = [1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1];
/// Round 649 oracle: racer dwords at `+0x1A8, +0x1AC, +0x1B0, +0x1B4,
/// +0x1B8, +0x1BC, +0x1C0, +0x1C4, +0x1C8` after either accepted scenario.
/// The first accepted entry runs the re-init branch: marker 0->15.0f32,
/// flag -> 0x60009, +0x1BC.. gets the racer's position.
pub const R649_430450_ORACLE_RICH_RACER: [u32; 9] = [
    0x00000000, 0x41700000, 0x00000000, 0x00000000, 0x00000000, 0xC28E250D, 0x40CA6F5E, 0x424F348E,
    0x00060009,
];
/// Round 649 oracle: clamp scenario (planar_speed = 200.0f32, bits
/// `0x43480000`) -> `min(200*0.02, 2.0)*10 = 20.0` added to out[1].
pub const R649_430450_ORACLE_CLAMP_OUT: [u32; 3] = [0x40547CFC, 0x419A7061, 0xC0D4A1B4];
/// Round 649 oracle: entry basis after the clamp scenario's three turns
/// (0.0, 0.5, 0.75).
pub const R649_430450_ORACLE_CLAMP_MATRIX: [u32; 9] = [
    0x34EED87C, 0xBF800000, 0x2A148F7F, 0xBF800000, 0xB4EED87C, 0xB49F3AFE, 0x349F3AFE, 0x00000000,
    0xBF800000,
];
/// Round 649 oracle: pairfinal racer 1 (`0x0066286C`) input bits.
pub const R649_430450_RACER_POSITION_BITS: [u32; 3] = [0xC28E250D, 0x40CA6F5E, 0x424F348E];
pub const R649_430450_RACER_VELOCITY_BITS: [u32; 3] = [0x40A4432D, 0xBF31F2C8, 0xC0451A80];
pub const R649_430450_RACER_BASIS_BITS: [u32; 9] = [
    0xBEE812BD, 0xB68DC000, 0xBF6428E8, 0x3DD32C5F, 0x3F7E4400, 0xBD56D08A, 0x3F62A467, 0xBDECE000,
    0xBEE68778,
];
pub const R649_430450_RACER_EXTENT_BITS: [u32; 3] = [0x3F733332, 0x3F0CCCCD, 0x4016004B];
pub const R649_430450_RACER_SPEED_BITS: u32 = 0x40B58E53;
pub const R649_430450_ORACLE_CLAMP_SPEED_BITS: u32 = 0x43480000;

// ---- Round 649 rescan of the G11 Hot Pursuit caller gate of sub_4D8050 ------

/// Round 649: `*(u32*)(0x828FE8 + 4)` = `dword_828FEC`, the `v8` index used by
/// `sub_4CF750`'s `810ABC[80*v8 + 10*i]` test.  `sub_510E30` passes
/// `&dword_828FE8` to `sub_4CF3C0`; all seven dumps have v8 == 0.
pub const R649_4D8050_VIEW_INDEX_828FEC: [u32; 7] = [0; 7];
/// Round 649: `dword_828FDC`, the `sub_4CF3C0` early-return gate.  Only pause
/// has it nonzero, where 4CF3C0 returns before 4CF750.
pub const R649_4D8050_CALLER_GATE_828FDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
/// Round 649: `dword_661A64`, the iteration count of the `810A7C[i]` loop.
pub const R649_4D8050_HP_COUNT_661A64: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
/// Round 649: `dword_7C4BF4 == 3` is the first caller gate; 0 in all seven.
pub const R649_4D8050_RACE_KIND_7C4BF4: [u32; 7] = [0; 7];
/// Round 649: non-zero words in `dword_810A7C[0..8]` (the nonzero held-slot
/// test).  Zero in all seven dumps.
pub const R649_4D8050_A7C_NONZERO: [u32; 7] = [0; 7];
/// Round 649: non-zero words in the v8 == 0 row `810ABC[10*i]`, i=0..7.
pub const R649_4D8050_ROW0_ABC_NONZERO: [u32; 7] = [0; 7];
/// Round 649: non-zero words in the v8 == 0 row `810AE0[10*i]`, i=0..7.
pub const R649_4D8050_ROW0_AE0_NONZERO: [u32; 7] = [0; 7];
/// Round 649: words equal to 7 over the whole 8x8 `810ABC` / `810AE0` grids
/// (the caller's `== 7` hold test; zero in both grids of all seven dumps).
pub const R649_4D8050_GRID_EQ7: [u32; 7] = [0; 7];

/// `sub_432FE0` (`0x00432FE0`): `v110 = max((int)v93[33], 931135616)` where
/// 931135616 is the float bit pattern of 1/65536, then `1.0 / (float)v110`
/// is used as the per-record scale.
pub fn sub_432fe0_view_depth(value: i32) -> (i32, f32) {
    let limited = if value <= 931_135_616 {
        931_135_616
    } else {
        value
    };
    (limited, 1.0f32 / f32::from_bits(limited as u32))
}

/// `sub_433EA0` (`0x00433EA0`): before walking `v43` records the function
/// requires `dword_828FD8 + 192*v43 - dword_828FD0 <= dword_828FD4`.
pub fn sub_433ea0_buffer_fits(count: i32, base: i32, cursor: i32, limit: i32) -> bool {
    base.wrapping_add(192i32.wrapping_mul(count))
        .wrapping_sub(cursor)
        <= limit
}

/// `sub_436A20` (`0x00436A20`): record kind 5 culling.  With `a6 == 1` the
/// record is culled when the squared distance of its point (`v103` against
/// `v91+8/+12/+16`) exceeds `flt_5928BD` (810000.0 = 900^2).  Otherwise it
/// is culled when `sub_438DE0(...) == 0` or `a6 == 0`.
pub fn sub_436a20_type5_culled(a6: i32, distance_squared: f32, visible_check: bool) -> bool {
    if a6 == 1 {
        distance_squared > 810_000.0
    } else {
        !visible_check || a6 == 0
    }
}

/// `sub_446AE0` (`0x00446AE0`): final clamps.  `flt_593065` =
/// 0.1111111119389534, `flt_593075` = -0.1111111119389534,
/// `flt_593079` = 0.05000000074505806, `flt_59307D` = -0.05000000074505806.
const RET_593065: f32 = 0.1111111119389534;
const RET_593079: f32 = 0.05000000074505806;

pub fn sub_446ae0_clamp_pan(value: f32) -> f32 {
    if value >= -RET_593065 {
        if value > RET_593065 {
            RET_593065
        } else {
            value
        }
    } else {
        -RET_593065
    }
}

pub fn sub_446ae0_clamp_pitch(value: f32) -> f32 {
    if value >= -RET_593079 {
        if value > RET_593079 {
            RET_593079
        } else {
            value
        }
    } else {
        -RET_593079
    }
}

/// `sub_446AE0`: the two-step idle decay for `flt_676100`/`flt_6760FC`:
/// subtract `delta * dbl_59306D` when positive, then add it when negative.
/// `dbl_59306D` = 0.005 from the pairfinal dump.
pub fn sub_446ae0_decay(value: f32, delta_us: f32) -> f32 {
    let step = f64::from(delta_us) * 0.005;
    let mut v = f64::from(value);
    if v > 0.0 {
        v -= step;
    }
    if v < 0.0 {
        v += step;
    }
    v as f32
}

/// `sub_4584F0` (`0x004584F0`): the clipping-plane groups encoded by `a3`.
/// Bit 0x10 uses vertex axis 2, bit 0x4 axis 1, bit 0x8 axis 1, bit 0x1
/// axis 0 and bit 0x2 axis 0.  Each group needs at least three vertices.
pub fn sub_4584f0_clip_axes(mask: u32) -> Vec<(u32, u8)> {
    const ORDER: [(u32, u8); 5] = [(0x10, 2), (0x4, 1), (0x8, 1), (0x1, 0), (0x2, 0)];
    ORDER
        .iter()
        .filter(|(bit, _)| mask & bit != 0)
        .copied()
        .collect()
}

/// `sub_46BFD0` (`0x0046BFD0`): per-node flag classification.  `common` is
/// the decompiled `(u8)(a & b & c) != 0` test on byte offset +20; `or_bit4`
/// is `(a|b|c) & 0x10`; `or_bit0` is `(a|b|c) & 1`.
pub fn sub_46bfd0_classify(a: u8, b: u8, c: u8) -> (bool, u8, bool) {
    let common = ((a & b) & c) != 0;
    let or_bit4 = (a | b | c) & 0x10;
    let or_bit0 = (a | b | c) & 1 != 0;
    (common, or_bit4, or_bit0)
}

/// `sub_46BFD0`: the do/while loop continues while the next node's word at
/// +4 equals 3 (a null next node reads as word 6).
pub fn sub_46bfd0_continues(next_word: Option<u16>) -> bool {
    next_word.unwrap_or(6) == 3
}

/// `sub_473D20` (`0x00473D20`): when flag bit 0x40 is clear, the 4 x 5 byte
/// table at `&v54[2*j+451]` is made monotonic: for every row and k in 1..4,
/// `row[k+1] = max(row[k+1], row[k])`.  The load gate is
/// `byte[v54+902] == 10` and
/// `(dword_825D6C == 0 || dword[v54+199] == 16)`.
pub fn sub_473d20_prefix_max(table: &mut [[u8; 5]; 4]) {
    for row in table.iter_mut() {
        for k in 1..4 {
            if row[k + 1] < row[k] {
                row[k + 1] = row[k];
            }
        }
    }
}

pub fn sub_473d20_load_gate(byte_902: u8, dword_825d6c: i32, dword_199: i32) -> bool {
    byte_902 == 10 && (dword_825d6c == 0 || dword_199 == 16)
}

/// `sub_473D20`: the four optional status bits OR-ed into `byte[v54+889]`
/// by `sub_473CD0` (4), `sub_473B80 != 0` (0x10), `sub_473C20` (8) and
/// `sub_473C80` (0x20).
pub fn sub_473d20_status_bits(f1: bool, f2: bool, f3: bool, f4: bool) -> u8 {
    let mut bits = 0u8;
    if f1 {
        bits |= 4;
    }
    if f2 {
        bits |= 0x10;
    }
    if f3 {
        bits |= 8;
    }
    if f4 {
        bits |= 0x20;
    }
    bits
}

/// `sub_4747E0` (`0x004747E0`): the `0x10/0x20/0x40` blocks clear
/// `word_5B309A[i]` when the low bit (1) is set and category matches, and
/// clear `word_5B2EA4[i]` when the next bit (2) is set, category matches and
/// `sub_472EA0(i) == 0`.
pub fn sub_4747e0_category_bit(category: i32) -> i32 {
    match category {
        0 => 0x10,
        1 => 0x20,
        2 => 0x40,
        _ => 0,
    }
}

pub fn sub_4747e0_clears(
    flags: i32,
    category: i32,
    item_category: i32,
    sub_472ea0_zero: bool,
) -> (bool, bool) {
    let bit = sub_4747e0_category_bit(category);
    if bit == 0 || item_category != category {
        return (false, false);
    }
    (
        flags & bit != 0 && flags & 1 != 0,
        flags & bit != 0 && flags & 2 != 0 && sub_472ea0_zero,
    )
}

/// `sub_477950` (`0x00477950`): item colour.  `a5 != 0` selects -1;
/// otherwise `dword_729284 != 0` selects -13305387 (0xFF34F9D5) and the
/// zero case selects -16777208 (0xFF000008).
pub fn sub_477950_item_color(a5: i32, dword_729284_zero: bool) -> i32 {
    if a5 != 0 {
        -1
    } else if dword_729284_zero {
        -16_777_208
    } else {
        -13_305_387
    }
}

/// `sub_478780` (`0x00478780`): the 19-entry menu record-id table.
pub const RET_478780_IDS: [i32; 19] = [
    594, 593, 595, 273, 597, 598, 599, 600, 602, 601, 604, 990, 603, 79, 80, 1846, 1844, 1845, 81,
];

pub fn sub_478780_menu_id(index: usize) -> Option<i32> {
    RET_478780_IDS.get(index).copied()
}

/// `sub_478780`: when the two-player menu is active (`dword_7C4BEC == 1`)
/// and `x + 273 < dword_821B30`, the selected record id is incremented by 19.
pub fn sub_478780_selected_index(two_player: bool, x: i32, limit: i32, selected: i32) -> i32 {
    if two_player && x + 273 < limit {
        selected + 19
    } else {
        selected
    }
}

// ---------------------------------------------------------------------------
// 0x004A0000..0x004E5000 adjacent window (11 functions)
// ---------------------------------------------------------------------------

/// `sub_4AB8C0` (`0x004AB8C0`): early returns.  The function returns 0 when
/// `dword_825D84 != 0 && dword_661980 != 0`, and when record type 19 is
/// active while `sub_4AA050()` is false or `sub_480190() != 0`.
pub fn sub_4ab8c0_early_reject(
    dword_825d84: i32,
    dword_661980: i32,
    record_type: u16,
    sub_4aa050: bool,
    sub_480190_nonzero: bool,
) -> bool {
    if dword_825d84 != 0 && dword_661980 != 0 {
        return true;
    }
    record_type == 19 && (!sub_4aa050 || sub_480190_nonzero)
}

/// `sub_4ADC30` (`0x004ADC30`): the palette constants and the `v38` alpha.
/// The 35-palette is selected for
/// `dword_7C4BEC == 0 && dword_7C4BF4 == 3 && (TRACKS || RECTRK)`; otherwise
/// the palette is 15.  When `sub_4AA050()` is false, `v38 =
/// sub_4AA380(field>>16)`, otherwise 255.
pub fn sub_4adc30_palette(is_tracks_rectrk: bool) -> i32 {
    if is_tracks_rectrk {
        35
    } else {
        15
    }
}

pub fn sub_4adc30_alpha(sub_4aa050: bool, seat: i32) -> i32 {
    if sub_4aa050 {
        255
    } else {
        seat
    }
}

/// `sub_4B0080` (`0x004B0080`): same 35/15 palette rule (`v63`), and the
/// text row `v72` is 140 when flag bit 0x10 of `byte[v60+11]` is set,
/// otherwise 226.
pub fn sub_4b0080_metrics(is_tracks_rectrk: bool, flag_0x10: bool) -> (i32, i32) {
    (
        if is_tracks_rectrk { 35 } else { 15 },
        if flag_0x10 { 140 } else { 226 },
    )
}

/// `sub_4B5330` (`0x004B5330`): the HUD bar width `v53` is
/// `(155 * dword[v54+212]) >> 8` (the `__CFSHL__` expression is the
/// decompiler's arithmetic right shift).
pub fn sub_4b5330_bar_width(value: i32) -> i32 {
    value.wrapping_mul(155) >> 8
}

/// `sub_4BD440` (`0x004BD440`): the slide animation.  State 2 raises the
/// position by 20 per frame up to 680 and switches to state 3; state 1
/// lowers it by 20 down to `base` and switches to state 0.
pub fn sub_4bd440_anim_step(state: u16, position: u16, base: u16) -> (u16, u16) {
    let mut s = state;
    let mut p = position;
    if s == 2 {
        p = p.wrapping_add(20);
        if p >= 680 {
            s = 3;
            p = 680;
        }
    }
    if s == 1 {
        p = p.wrapping_sub(20);
        if p <= base {
            s = 0;
            p = base;
        }
    }
    (s, p)
}

/// `sub_4BD440`: `switch (word[v55+82])` argument selection.  Kind 0/2 ->
/// (1, 0); kind 1 -> (8, 0); kind 3 depends on `dword_7C4BF4` and
/// `dword_82651C` exactly as in the decompiled `v2/v3` assignments.
pub fn sub_4bd440_key_event(kind: u16, dword_7c4bf4: i32, dword_82651c: i32) -> (i32, i32) {
    match kind {
        0 | 2 => (1, 0),
        1 => (8, 0),
        3 => {
            if dword_7c4bf4 == 3 {
                (1, 6)
            } else if dword_82651c != 2 || dword_7c4bf4 != 0 {
                (1, 2)
            } else {
                (0, 1)
            }
        }
        _ => (0, 0),
    }
}

/// `sub_4D6080` (`0x004D6080`): the gauge percentage is
/// `(int)(value * flt_599A8B)` with `flt_599A8B` = 100.0, capped at 100;
/// then the bar colour is chosen by `< 33`, `< 67` and `>= 67`.
pub fn sub_4d6080_percent(value: f32) -> i32 {
    let v = (value * 100.0) as i32;
    if v >= 100 {
        100
    } else {
        v
    }
}

pub fn sub_4d6080_bar_color(percent: i32) -> i32 {
    if percent < 67 {
        if percent >= 33 {
            -5_024_256
        } else {
            -9_936_268
        }
    } else {
        -5_046_272
    }
}

/// Inner step of `sub_4D8050` (`0x004D8050`): clip flags of one projected point.
/// Round 651 adds the full-body model of this 6972 B G11 Hot Pursuit quad/HUD
/// emitter below (`sub_4d8050_full_body_run`), driven by the 7-dump Unicorn
/// observed-state oracle (`docs/data/round651_b0_probe.json`).
///
/// Round 650: the disassembly (`0x4D8223..0x4D8290`) shows that all three
/// tests are **signed integer comparisons on the raw float bit patterns**, not
/// floating-point compares:
/// * `w`: `mov eax,[esi+0xc]; mov ecx,[0x680F94]; test eax,0x80000000;
///   jne -> 16; cmp eax,ecx; jge -> 16` (i.e. `wbits < 0 || wbits >= limit`);
/// * `y`: sign bit or `ybits < dword_680F80` -> 8, else `ybits > dword_680F84`
///   -> 4;
/// * `x`: sign bit or `xbits < dword_680F78` -> 1, else `xbits > dword_680F7C`
///   -> 2.
///
/// The pairfinal limits are `0x680F78..0x680F94` = (0, 3840, 120, 2040, 1.0).
/// The old float-compare form was wrong for `w = -0.0` (sign bit set but
/// `-0.0 < 0.0` is false) and for a positive NaN (`NaN >= 1.0` is false but
/// its bit pattern is `>= 0x3F800000`): both must return 16.
pub fn sub_4d8050_clip_flags(
    x: f32,
    y: f32,
    w: f32,
    depth_limit_bits: i32,
    min_x_bits: i32,
    max_x_bits: i32,
    min_y_bits: i32,
    max_y_bits: i32,
) -> u32 {
    let wbits = w.to_bits() as i32;
    if wbits < 0 || wbits >= depth_limit_bits {
        return 16;
    }
    let mut flags = 0u32;
    let ybits = y.to_bits() as i32;
    if ybits < 0 || ybits < min_y_bits {
        flags |= 8;
    } else if ybits > max_y_bits {
        flags |= 4;
    }
    let xbits = x.to_bits() as i32;
    if xbits < 0 || xbits < min_x_bits {
        flags |= 1;
    } else if xbits > max_x_bits {
        flags |= 2;
    }
    flags
}

/// `sub_4D9CF0` (`0x004D9CF0`): the two float bit patterns `v110`, `v103`
/// are each replaced by 0.5 when their signed bit value is `< 1056964608`
/// (the bit pattern of 0.5).
pub fn sub_4d9cf0_half_floor(bits: i32) -> f32 {
    if bits < 1_056_964_608 {
        0.5
    } else {
        f32::from_bits(bits as u32)
    }
}

/// `sub_4DC790` (`0x004DC790`): heading accumulation.  After the two 12
/// sample sums, a value `>= 148` at `a1+2568` adds 0.5 and wraps at 1.0
/// (`flt_599C77` = 0.5, `flt_599C7B` = -1.0); a non-zero `dword_7C4CF0`
/// does the same.  The angle is then `v * flt_599C7F` (2*pi) and the
/// function stores `cos`/`sin`.
pub fn sub_4dc790_angle(mut v: f32, field_2568_ge_148: bool, flag_7c4cf0: bool) -> (f32, f32) {
    if field_2568_ge_148 {
        v += 0.5;
        if v >= 1.0 {
            v += -1.0;
        }
    }
    if flag_7c4cf0 {
        v += 0.5;
        if v >= 1.0 {
            v += -1.0;
        }
    }
    let angle = v * 6.283_185_5_f32;
    (angle.cos(), angle.sin())
}

/// `sub_4E3610` (`0x004E3610`): the fade sample count is clamped to 3..12:
/// `v = (int)((1 - t) * flt_59A003)` with `flt_59A003` = 12.0.
pub fn sub_4e3610_sample_count(x: f32) -> i32 {
    let v = (x * 12.0) as i32;
    if v > 12 || v >= 3 {
        if v <= 12 {
            v
        } else {
            12
        }
    } else {
        3
    }
}

/// `sub_4E3610`: the fade factor `v66 = raw * flt_59A007` (5.0) is clamped
/// to `[flt_59A00B, 1.0]` where `flt_59A00B` = 0.05000000074505806.
pub fn sub_4e3610_fade(raw: f32) -> f32 {
    let t = raw * 5.0;
    if t > 1.0 || t >= 0.050_000_001 {
        if t <= 1.0 {
            t
        } else {
            1.0
        }
    } else {
        0.050_000_001
    }
}

/// `sub_4E41B0` (`0x004E41B0`): integer-coordinate clip flags.  Depth is
/// clipped to 16 when `dword_680F94 <= 1065352960`; otherwise x/y use the
/// same `< 0 || < min` / `> max` rules as `sub_4D8050`.
pub fn sub_4e41b0_clip_flags(
    x: f32,
    y: f32,
    depth_limit_bits: i32,
    min_x_bits: i32,
    max_x_bits: i32,
    min_y_bits: i32,
    max_y_bits: i32,
) -> u32 {
    if depth_limit_bits <= 1_065_352_960 {
        return 16;
    }
    let mut flags = 0u32;
    if y < 0.0 || y < f32::from_bits(min_y_bits as u32) {
        flags |= 8;
    } else if y > f32::from_bits(max_y_bits as u32) {
        flags |= 4;
    }
    if x < 0.0 || x < f32::from_bits(min_x_bits as u32) {
        flags |= 1;
    } else if x > f32::from_bits(max_x_bits as u32) {
        flags |= 2;
    }
    flags
}

// ---------------------------------------------------------------------------
// Round 651: sub_4D8050 full-body model from the dump-code oracle
// ---------------------------------------------------------------------------

/// Round 651: 7/7 dump bytes of `0x004D8050` (6972 B, same sha256/FNV64 in
/// pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause).
pub const R651_4D8050_CODE_LEN: usize = 6972;
pub const R651_4D8050_CODE_SHA256: &str =
    "4c0db36541c30e8b3cd888056864e0a2889724510012017af8d006c326206413";
pub const R651_4D8050_CODE_FNV64: u64 = 0x8fcf_a501_aa40_d9c3;
/// Round 651: the dump constants of the `sub_4D8050` projection/alpha
/// arithmetic (identical in all seven dumps): `0x599B2B`=300.0,
/// `0x599B33`=255.0, `0x599B3B`=f64(1/300), `0x599B4B`=0.5,
/// `0x599B1F`=0.0015625f32, `0x599B1B`=22.0f32, `0x599B23`=20.0f32,
/// `0x599B43`=2.0f32.
pub const R651_4D8050_C300: f64 = 300.0;
pub const R651_4D8050_C255: f64 = 255.0;
pub const R651_4D8050_INV300: f64 = f64::from_bits(0x3f6b_4e81_b4e8_1b4e);
pub const R651_4D8050_C05: f32 = 0.5;
pub const R651_4D8050_C160_BITS: u32 = 0x3acc_cccd;
/// `0x4D81CE`: `test edx,0x7FFFFFFF; jne` on the projected z -> the literal
/// `0x37800080` (1.5259021893143654e-05f32) replaces both +0.0 and -0.0.
pub const R651_4D8050_Z_REPLACEMENT_BITS: u32 = 0x3780_0080;
/// Round 651: the 7 dumps x 8 anchor scenarios behind the oracle test.
pub const R651_4D8050_ORACLE_DUMPS: usize = 7;
pub const R651_4D8050_ORACLE_SCENARIOS: usize = 8;
pub const R651_4D8050_ORACLE_RUNS: usize = 56;
/// Scenarios producing 10 / 6 / 0 `sub_454E60` calls.
pub const R651_4D8050_ORACLE_QUADS_10: usize = 37;
pub const R651_4D8050_ORACLE_QUADS_6: usize = 12;
pub const R651_4D8050_ORACLE_QUADS_0: usize = 7;
/// Number of `R6514D8050Event::Quad` events over all 56 oracle runs
/// (37*10 + 12*6).
pub const R651_4D8050_ORACLE_QUAD_EVENTS: usize = 442;
/// Clip-flag byte values observed on oracle vertices.
pub const R651_4D8050_ORACLE_FLAGS: [u32; 8] = [0, 2, 4, 5, 8, 9, 10, 16];

/// Round 651: the dump state `sub_4D8050` reads (aside from the injected
/// widget-table entry).  `view_bits` is `0x828FE8 + 0x38` = `v68[14..27]`:
/// translation (x,y,z) then the 3x3 matrix in the binary's stored order.
/// `limit_bits` are the raw dwords used by the signed-bit clip tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R6514D8050View {
    pub view_bits: [u32; 13],
    /// `0x5B0950`, `0x5B0954`, `0x680F98`, `0x680F9C` (kx, ky, xoff, yoff).
    pub proj_bits: [u32; 4],
    /// `0x680F78..0x680F94` (clip: indices 0,1,2,3,7).
    pub limit_bits: [u32; 8],
    /// `a3` = `0x853A08`, the current clip width (3840 or 640 in the dumps).
    pub clip_width: i32,
    /// `sub_43C660(v8) + 8` = local racer position (`v56`).
    pub target_bits: [u32; 3],
    /// dwords `0x5BC00C`, `0x5BC02C`, `0x5BC04C`, `0x5BC06C` before the call
    /// (the first six quads carry them; dump value 0x8F00FF00 in all 7).
    pub carry_colors: [u32; 4],
    /// `(0x853B5C & 0x10) != 0`: with `v69 >= 200` the extra 4 quads are
    /// skipped (`0x4D9176 cmp [ebp-0x1c],200; jl; test byte [0x853B5C],0x10`).
    pub color_gate: bool,
}

/// Round 651: events of `sub_4D8050` recorded at its three call boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum R6514D8050Event {
    /// `sub_469170(eax, edx)` — THRASH state cache (always `(1, 0)` here).
    State(u32, u32),
    /// `sub_51A360(eax = clip record pointer)` — 0x853A10 first, 0x853A90 last.
    Clip(u32),
    /// `sub_454E60` call with the four 32-byte vertex records in memory order
    /// (x, y, z, w, color, clip-flags byte, 0, 0).  The call passes EAX /
    /// EDX / EBX / ECX = 0x5BBFFC / 0x5BC01C / 0x5BC03C / 0x5BC05C.
    Quad([[u32; 8]; 4]),
}

/// Round 651: full-body model of `sub_4D8050` (`0x004D8050`), bit-for-bit
/// against the 7-dump dump-code oracle in `docs/data/round651_b0_probe.json`.
///
/// The model covers the entire 6972 B body: distance/alpha arithmetic, the
/// single projection, six "ring" quads made from `v72`/`v73` (a3 * 22/20 *
/// 0.0015625), the conditional color and the four "edge" quads from `v70`/
/// `v71` = (300-d)/300*v73 or +a3*2*0.0015625, plus per-vertex clip flags.
/// It assumes the retail x87 control word 0x027F (53-bit PC, round-nearest)
/// established in Round 413/414; 0x546C28 (`__CHP`) truncates for FRNDINT.
/// The first six quads keep the pre-existing color dwords; the four extra
/// quads get `0xFF000000 | (v69<<16) | ((255-v69)<<8) | (255-v69)`.
pub fn sub_4d8050_full_body_run(
    view: &R6514D8050View,
    anchor_bits: [u32; 3],
) -> Vec<R6514D8050Event> {
    let mut m = [0.0f64; 13];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = f32::from_bits(view.view_bits[i]) as f64;
    }
    let kx = f32::from_bits(view.proj_bits[0]) as f64;
    let ky = f32::from_bits(view.proj_bits[1]) as f64;
    let ox = f32::from_bits(view.proj_bits[2]) as f64;
    let oy = f32::from_bits(view.proj_bits[3]) as f64;
    let anchor = [
        f32::from_bits(anchor_bits[0]),
        f32::from_bits(anchor_bits[1]),
        f32::from_bits(anchor_bits[2]),
    ];
    let target = [
        f32::from_bits(view.target_bits[0]),
        f32::from_bits(view.target_bits[1]),
        f32::from_bits(view.target_bits[2]),
    ];
    // 0x4D80E0/0x4D80E6: sub_4E9830(&v64[2], &v56) (verified in Round 594).
    let d = crate::retail_dump_align594_d::r594_4e9830(anchor, target);
    // 0x4D8139 fld/fcompp/fnstsw/sahf/ja: `d > 300.0` returns immediately
    // (no 469170, no 51A360, no 454E60); unordered does not jump.
    if d > R651_4D8050_C300 as f32 {
        return Vec::new();
    }
    let c160 = f32::from_bits(R651_4D8050_C160_BITS) as f64;
    let a3 = view.clip_width as f64;
    let v72 = (a3 * 22.0 * c160) as f32;
    let v73 = (a3 * 20.0 * c160) as f32;
    // 0x4D8109 __CHP: with the CW it installs (rounding mode 11 = truncate),
    // FRNDINT floors the non-negative (300-d)*255*(1/300).
    let v69 =
        ((R651_4D8050_C300 - d as f64) * R651_4D8050_C255 * R651_4D8050_INV300).floor() as i32;
    let v70 = ((R651_4D8050_C300 - d as f64) * R651_4D8050_INV300 * v73 as f64) as f32;
    let v71 = (a3 * 2.0 * c160 + v70 as f64) as f32;

    let a0 = anchor[0] as f64;
    let a1 = anchor[1] as f64;
    let a2 = anchor[2] as f64;
    // x87 order (0x4D8153..0x4D819C): (p0+p3)+p6, (p1+p4)+p7, (p2+p5)+p8,
    // each stored as f32; the translation is added afterwards (f32).
    let v57 = ((a0 * m[3] + a1 * m[6]) + a2 * m[9]) as f32;
    let v58 = ((a0 * m[4] + a1 * m[7]) + a2 * m[10]) as f32;
    let v59 = ((a0 * m[5] + a1 * m[8]) + a2 * m[11]) as f32;
    let x = (m[0] + v57 as f64) as f32;
    let y = (m[1] + v58 as f64) as f32;
    let mut z = (m[2] + v59 as f64) as f32;
    if z.to_bits() & 0x7fff_ffff == 0 {
        z = f32::from_bits(R651_4D8050_Z_REPLACEMENT_BITS);
    }
    // 0x4D81D5 fld1; fdiv; fstp f32 — then kx*inv*x + 1920 (0x4D81EC..).
    let inv = (1.0f64 / z as f64) as f32;
    let cx = (kx * inv as f64 * x as f64 + ox) as f32;
    let cy = (ky * inv as f64 * y as f64 + oy) as f32;

    let depth = view.limit_bits[7] as i32;
    let min_x = view.limit_bits[0] as i32;
    let max_x = view.limit_bits[1] as i32;
    let min_y = view.limit_bits[2] as i32;
    let max_y = view.limit_bits[3] as i32;
    let vertex = |xx: f32, yy: f32, color: u32| -> [u32; 8] {
        [
            xx.to_bits(),
            yy.to_bits(),
            z.to_bits(),
            inv.to_bits(),
            color,
            sub_4d8050_clip_flags(xx, yy, inv, depth, min_x, max_x, min_y, max_y),
            0,
            0,
        ]
    };

    let mut events = Vec::new();
    events.push(R6514D8050Event::State(1, 0));
    events.push(R6514D8050Event::Clip(0x853A_10));
    let hx = v72;
    let hy = v73;
    let l = R651_4D8050_C05;
    let base: [[(f32, f32); 4]; 6] = [
        [
            (cx - hx, cy - hy),
            (cx - hx * l, cy - hy),
            (cx - l * hx, cy - hx),
            (cx - hx, cy - hx),
        ],
        [
            (cx + l * hx, cy - hy),
            (cx + hx, cy - hy),
            (cx + hx, cy - hx),
            (cx + l * hx, cy - hx),
        ],
        [
            (cx + hy, cy - hy),
            (cx + hx, cy - hy),
            (cx + hx, cy + hy),
            (cx + hy, cy + hy),
        ],
        [
            (cx - l * hx, cy + hy),
            (cx - l * hx, cy + hx),
            (cx - hx, cy + hx),
            (cx - hx, cy + hy),
        ],
        [
            (cx + hx, cy + hy),
            (cx + hx, cy + hx),
            (cx + l * hx, cy + hx),
            (cx + l * hx, cy + hy),
        ],
        [
            (cx - hy, cy + hy),
            (cx - hx, cy + hy),
            (cx - hx, cy - hy),
            (cx - hy, cy - hy),
        ],
    ];
    for pts in base.iter() {
        let mut verts = [[0u32; 8]; 4];
        for vi in 0..4 {
            verts[vi] = vertex(pts[vi].0, pts[vi].1, view.carry_colors[vi]);
        }
        events.push(R6514D8050Event::Quad(verts));
    }
    // 0x4D9176: `if (v69 < 200 || (853B5C & 0x10) == 0)` draws four more
    // quads, after writing the computed color to the four color dwords.
    if !(v69 >= 200 && view.color_gate) {
        let rem = (255 - v69) as u32;
        let color = 0xff00_0000u32 | ((v69 as u32) << 16) | (rem << 8) | rem;
        let extra: [[(f32, f32); 4]; 4] = [
            [
                (cx - v70, cy - v70),
                (cx + v70, cy - v70),
                (cx + v70, cy - v71),
                (cx - v70, cy - v71),
            ],
            [
                (cx + v70, cy - v70),
                (cx + v71, cy - v70),
                (cx + v71, cy + v70),
                (cx + v70, cy + v70),
            ],
            [
                (cx + v70, cy + v70),
                (cx + v70, cy + v71),
                (cx - v70, cy + v71),
                (cx - v70, cy + v70),
            ],
            [
                (cx - v70, cy + v70),
                (cx - v71, cy + v70),
                (cx - v71, cy - v70),
                (cx - v70, cy - v70),
            ],
        ];
        for pts in extra.iter() {
            let mut verts = [[0u32; 8]; 4];
            for vi in 0..4 {
                verts[vi] = vertex(pts[vi].0, pts[vi].1, color);
            }
            events.push(R6514D8050Event::Quad(verts));
        }
    }
    events.push(R6514D8050Event::Clip(0x853A_90));
    events
}

// ---------------------------------------------------------------------------
// 0x00500000..0x00510000 adjacent window (9 small functions)
// ---------------------------------------------------------------------------

fn parse_decimal_prefix(token: &str) -> Option<i32> {
    let bytes = token.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut value: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value * 10 + i64::from(bytes[i] - b'0');
        i += 1;
    }
    if i == start {
        return None;
    }
    let signed = if negative { -value } else { value };
    Some(signed as i32)
}

/// `sub_502F40` (`0x00502F40`): tokenises a comma/space/tab/CR/LF separated
/// integer list (the dumped delimiter string at `0x59BE68` is `", \t\n\r"`),
/// parses each token with `%d` semantics and stores the low 1/2/4 bytes
/// according to `stride`.  Returns `true` on a parse failure or when fewer
/// than `count` fields were available.
pub fn sub_502f40_parse_int_fields(
    input: &str,
    out: &mut [u8],
    stride: usize,
    count: usize,
) -> bool {
    if stride == 0 {
        return count != 0;
    }
    let mut remaining = count;
    let mut offset = 0usize;
    for token in input
        .split(|c: char| c == ',' || c == ' ' || c == '\t' || c == '\n' || c == '\r')
        .filter(|token| !token.is_empty())
    {
        if remaining == 0 {
            break;
        }
        let Some(value) = parse_decimal_prefix(token) else {
            return true;
        };
        if offset + stride <= out.len() {
            match stride {
                1 => out[offset] = value as u8,
                2 => out[offset..offset + 2].copy_from_slice(&(value as u16).to_le_bytes()),
                4 => out[offset..offset + 4].copy_from_slice(&(value as u32).to_le_bytes()),
                _ => {}
            }
        }
        offset += stride;
        remaining -= 1;
    }
    remaining != 0
}

/// `sub_503160` (`0x00503160`): scans `text` (copied from `unk_828628`) for
/// `"(%d)"` of each 20-byte table record's high word at `+2`; the first hit
/// returns its index and stores it in `*a2`.
pub fn sub_503160_find_paren_index(text: &str, values: &[i32]) -> Option<usize> {
    for (index, value) in values.iter().enumerate() {
        let needle = format!("({value})");
        if text.contains(&needle) {
            return Some(index);
        }
    }
    None
}

/// `sub_5032B0` (`0x005032B0`): the `a2 != 0` branch copies 1124 bytes of
/// the template at `unk_5BE344` and returns 1124.
pub fn sub_5032b0_copy_fixed(dst: &mut [u8], template: &[u8; 1124]) -> usize {
    let n = dst.len().min(1124);
    dst[..n].copy_from_slice(&template[..n]);
    1124
}

/// `sub_5032B0`: the per-record branch copies `size` bytes from
/// `unk_5BE344 + offset` to `dst + offset`, and when `word_5BD418 == 1`
/// copies the same range from `unk_5BDEE0` over it.
pub fn sub_5032b0_record_copy(
    dst: &mut [u8],
    offset: usize,
    size: usize,
    primary: &[u8],
    secondary: Option<&[u8]>,
    overwrite_secondary: bool,
) -> usize {
    if let (Some(d), Some(s)) = (
        dst.get_mut(offset..offset + size),
        primary.get(offset..offset + size),
    ) {
        d.copy_from_slice(s);
    }
    if overwrite_secondary {
        if let Some(second) = secondary {
            if let (Some(d), Some(s)) = (
                dst.get_mut(offset..offset + size),
                second.get(offset..offset + size),
            ) {
                d.copy_from_slice(s);
            }
        }
    }
    size
}

/// `sub_504530` (`0x00504530`): locates `#` in the caption with the
/// decompiled two-byte-at-a-time scan, then writes the decimal error code
/// with `sprintf(v2 + 1, "%d", code)` (so anything after `#` is replaced).
pub fn sub_504530_append_code(caption: &str, code: i32) -> Option<String> {
    let pos = caption.find('#')?;
    Some(format!("{}{}", &caption[..=pos], code))
}

/// `sub_5045C0` (`0x005045C0`): only reports the transition when the word at
/// `*(dword_9E801C()+112)` is below `0x200000`; the function itself returns
/// that word.
pub fn sub_5045c0_should_report(value: i32) -> bool {
    value < 0x20_0000
}

/// `sub_505610` (`0x00505610`): walks the non-null table at `off_5BEB50`,
/// temporarily selects each entry different from the saved one and calls
/// `sub_4EBB60`, then restores the saved entry.  Returns the events and the
/// restored entry.  Also `word_5BE930 = sub_4AA4C0(130) - 181`.
pub fn sub_505610_reset(current: i32, table: &[i32]) -> (i32, Vec<i32>) {
    let saved = current;
    let mut events = Vec::new();
    for &entry in table {
        if saved != entry {
            events.push(entry);
        }
    }
    (saved, events)
}

pub fn sub_505610_word(version: i32) -> i32 {
    version - 181
}

/// `sub_5056C0` (`0x005056C0`): refresh decisions.  `(first, second)` is
/// true when the (city, state) pair changed and when the third scalar
/// changed; a refresh calls the four `sub_505xxx` helpers only on a change.
pub fn sub_5056c0_needs_refresh(
    last_a: i32,
    last_b: i32,
    current_a: i32,
    current_b: i32,
    last_c: i32,
    current_c: i32,
) -> (bool, bool) {
    (
        last_a != current_a || last_b != current_b,
        last_c != current_c,
    )
}

/// `sub_5061F0` (`0x005061F0`): the second colour/hint gate is
/// `word[a1+104] == 0 || **(WORD**)(a1+124) != 0 || dword_8288C0 != 0`.
pub fn sub_5061f0_hide_gate(word_104: u16, first_word_124: u16, dword_8288c0: i32) -> bool {
    word_104 == 0 || first_word_124 != 0 || dword_8288c0 != 0
}

/// `sub_509AB0` (`0x00509AB0`): gimbal branch selection.  `a1[17] >= 0.5`
/// takes branch 1; otherwise `a1[14] <= 0.5` takes branch 0; otherwise 2.
/// Both comparisons are the raw signed bit patterns against 1056964608.
pub fn sub_509ab0_gimbal_case(field_17_bits: i32, field_14_bits: i32) -> u8 {
    if field_17_bits >= 1_056_964_608 {
        1
    } else if field_14_bits <= 1_056_964_608 {
        0
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_404cc0_and_4123a0_pitch_matches_dumped_constants() {
        let expected = 0xc044_7085u32;
        assert_eq!(sub_404cc0_pitch(0.0).to_bits(), expected);
        assert_eq!(sub_4123a0_pitch(0.0).to_bits(), expected);
        assert!(sub_404cc0_pitch(100.0) > sub_404cc0_pitch(0.0));
        assert!(sub_4123a0_low_depth_guard(20.0, true));
        assert!(!sub_4123a0_low_depth_guard(20.2, true));
        assert!(!sub_4123a0_low_depth_guard(20.0, false));
    }

    #[test]
    fn sub_404cc0_state_reducer_keeps_decompiled_transitions() {
        assert_eq!(
            sub_404cc0_transition(2, 5, false, false, false, false, false, false, false),
            (2, 5, false)
        );
        assert_eq!(
            sub_404cc0_transition(2, 5, true, false, false, false, false, false, false).0,
            6
        );
        assert!(sub_404cc0_transition(2, 5, false, true, false, false, false, false, false).2);
        assert_eq!(
            sub_404cc0_transition(3, 4, false, false, false, false, false, true, false).0,
            4
        );
        assert_eq!(
            sub_404cc0_transition(4, 4, false, false, true, false, false, false, false).0,
            5
        );
        assert_eq!(
            sub_404cc0_transition(5, 4, false, false, false, false, false, false, false).0,
            4
        );
        assert_eq!(
            sub_404cc0_transition(6, 1, false, false, false, true, false, false, false).0,
            8
        );
        assert_eq!(
            sub_404cc0_transition(6, 1, false, false, false, false, true, false, false).0,
            1
        );
        assert_eq!(
            sub_404cc0_transition(8, 1, false, false, false, false, false, false, true).0,
            1
        );
        assert_eq!(
            sub_404cc0_transition(11, 1, false, false, false, false, false, false, true).0,
            5
        );
        assert_eq!(
            sub_404cc0_transition(0, 0, true, true, true, true, true, true, true),
            (1, 1, false)
        );
    }

    #[test]
    fn sub_40e610_gain_and_offsets_match_dumped_floats() {
        assert_eq!(sub_40e610_gain(100.0).to_bits(), 0x3f93_3333);
        let (x, y) = sub_40e610_offsets(100.0, 1.0);
        assert_eq!(x.to_bits(), 0x422e_cccd);
        assert_eq!(y.to_bits(), 0x4093_3333);
        let (x2, y2) = sub_40e610_offsets(100.0, 0.5);
        assert!((x2 - 21.85).abs() < 1e-5);
        assert!((y2 - 2.3).abs() < 1e-5);
        assert_eq!(sub_40e610_offsets(0.0, 1.0), (38.0, 4.0));
    }

    #[test]
    fn sub_40ee90_fixed_point_uses_middle_sixteen_bits() {
        assert_eq!(sub_40ee90_fixed_point(1000, 1000), (1_000_000, 16_960, 0));
        let (product, next, index) = sub_40ee90_fixed_point(0x00FF_FFFF, 1);
        assert_eq!(product, 0x00FF_FFFF);
        assert_eq!(next, 0xFFFF);
        assert_eq!(index, (14 * 0xFFFF) >> 16);
        assert_eq!(sub_40ee90_fixed_point(0, 123456), (0, 0, 0));
    }

    #[test]
    fn sub_40f570_modes_match_dumped_doubles() {
        assert_eq!(sub_40f570_scale(0, 10.0, 10.0), (8.0, 15.0));
        assert_eq!(sub_40f570_scale(1, 10.0, 10.0), (9.0, 12.5));
        assert_eq!(sub_40f570_scale(2, 10.0, 10.0), (9.5, 11.0));
        assert_eq!(sub_40f570_scale(7, 10.0, 10.0), (10.0, 10.0));
    }

    #[test]
    fn sub_4123a0_penalty_gate_and_cap_match_constants() {
        assert!(sub_4123a0_penalty_gate(0, 0.81, 3.0, 10, 5));
        assert!(!sub_4123a0_penalty_gate(1, 0.81, 3.0, 10, 5));
        assert!(!sub_4123a0_penalty_gate(0, 0.79, 3.0, 10, 5));
        assert!(sub_4123a0_penalty_gate(0, 1.0, 2.99, 10, 5));
        assert!(!sub_4123a0_penalty_gate(0, 1.0, 3.0, 3, 5));
        assert!(sub_4123a0_penalty_gate(0, 1.0, 3.0, 6, 5));
        assert_eq!(sub_4123a0_bump_penalty(0), 1);
        assert_eq!(sub_4123a0_bump_penalty(4), 5);
        assert_eq!(sub_4123a0_bump_penalty(5), 5);
        assert_eq!(sub_4123a0_bump_penalty(99), 5);
    }

    #[test]
    fn sub_416590_rolls_and_tone_selection() {
        assert!(!sub_416590_roll_high(50, 100));
        assert!(sub_416590_roll_high(51, 100));
        assert!(!sub_416590_roll_high(100, 100));
        assert!(!sub_416590_roll_high(123, 0));
        assert_eq!(sub_416590_mode_tone(0), 8);
        assert_eq!(sub_416590_mode_tone(1), 7);
        assert_eq!(sub_416590_mode_tone(2), 8);
        assert_eq!(sub_416590_pick_tone(8, true, 50), 6);
        assert_eq!(sub_416590_pick_tone(8, true, 51), 8);
        assert_eq!(sub_416590_pick_tone(7, false, 0), 7);
    }

    #[test]
    fn sub_422310_cap_and_fade_formula() {
        assert_eq!(sub_422310_capped(0), 0);
        assert_eq!(sub_422310_capped(99), 99);
        assert_eq!(sub_422310_capped(100), 100);
        assert_eq!(sub_422310_capped(101), 100);
        assert_eq!(sub_422310_capped(5000), 100);
        assert_eq!(sub_422310_fade_gain(1000, 100), 429);
        assert_eq!(sub_422310_fade_gain(1000, 0), 0);
        assert_eq!(sub_422310_fade_gain(0, 100), 0);
    }

    #[test]
    fn sub_427e10_pitch_scalar() {
        assert_eq!(sub_427e10_pitch(100, 0), 127);
        assert_eq!(sub_427e10_pitch(100, 10_000), 0);
        assert_eq!(sub_427e10_pitch(50, 100), 121);
        assert_eq!(sub_427e10_pitch(0, 5), 0);
        assert_eq!(sub_427e10_pitch_pointer(true), Some(1));
        assert_eq!(sub_427e10_pitch_pointer(false), None);
    }

    #[test]
    fn sub_42aa20_bank_selection_and_fallbacks() {
        assert_eq!(sub_42aa20_bank_name(0, 0, 0), None);
        assert_eq!(sub_42aa20_bank_name(1, 0, 0), Some(RetailBankName::Careng));
        assert_eq!(sub_42aa20_bank_name(1, 0, 2), Some(RetailBankName::Ocareng));
        assert_eq!(sub_42aa20_bank_name(1, 1, 1), Some(RetailBankName::Ocareng));
        assert_eq!(sub_42aa20_bank_name(1, 1, 2), Some(RetailBankName::Scareng));
        assert_eq!(
            sub_42aa20_bank_fallback(RetailBankName::Careng),
            RetailBankName::Engine
        );
        assert_eq!(
            sub_42aa20_bank_fallback(RetailBankName::Ocareng),
            RetailBankName::Genocar
        );
        assert_eq!(
            sub_42aa20_bank_fallback(RetailBankName::Scareng),
            RetailBankName::Sengine
        );
    }

    #[test]
    fn sub_42ad90_and_42b920_voice_gains_match_dumped_table() {
        assert_eq!(
            sub_42ad90_voice_gain(RET_VOICE_GAINS, 0.1).to_bits(),
            0x42a4_0000
        );
        assert_eq!(sub_42b920_voice_gain(RET_VOICE_GAINS, 0.1), 82.0);
        assert_eq!(sub_42b920_voice_gain(RET_VOICE_GAINS, 0.2), 83.0);
        assert_eq!(sub_42ad90_voice_gain(RET_VOICE_GAINS, 0.9), 90.0);
        assert_eq!(sub_42ad90_scale(0), Some(0.1));
        assert_eq!(sub_42ad90_scale(8), Some(0.9));
        assert_eq!(sub_42ad90_scale(9), None);
    }

    #[test]
    fn sub_430450_row_vector_transform() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_430450_transform([2.0, -3.0, 4.0], identity),
            [2.0, -3.0, 4.0]
        );
        let scale = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0];
        assert_eq!(
            sub_430450_transform([1.0, 2.0, 3.0], scale),
            [2.0, 6.0, 12.0]
        );
        let mix = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(
            sub_430450_transform([1.0, 1.0, 1.0], mix),
            [12.0, 15.0, 18.0]
        );
    }

    #[test]
    fn r647_430450_dump_planar_speed_gate_and_oracle_ax() {
        let mut open = [0usize; 7];
        for (di, row) in R647_430450_PLANAR_SPEED_BITS.iter().enumerate() {
            for &bits in row {
                if f32::from_bits(bits) > 2.0 {
                    open[di] += 1;
                }
            }
        }
        assert_eq!(open, [7, 0, 0, 7, 7, 0, 0]);
        assert_eq!(R647_430450_CALL_GATE, [0; 7]);
        assert_eq!(R647_430450_BLOCK_NONZERO, [0; 7]);
        assert_eq!(R647_430450_ORACLE_AX_LOOP, 3);
        assert_eq!(R647_430450_ORACLE_AX_CLOSED, 0x0100);
    }

    #[test]
    fn sub_432fe0_depth_clamp_and_reciprocal() {
        let (bits, scale) = sub_432fe0_view_depth(0);
        assert_eq!(bits, 931_135_616);
        assert_eq!(scale, 65_535.0);
        let (bits, scale) = sub_432fe0_view_depth(1_065_353_216);
        assert_eq!(bits, 1_065_353_216);
        assert_eq!(scale, 1.0);
        let (bits, scale) = sub_432fe0_view_depth(931_135_617);
        assert_eq!(bits, 931_135_617);
        assert!(scale < 65_535.0);
    }

    #[test]
    fn sub_433ea0_buffer_boundary() {
        assert!(sub_433ea0_buffer_fits(0, 100, 100, 0));
        assert!(sub_433ea0_buffer_fits(1, 1000, 100, 1092));
        assert!(!sub_433ea0_buffer_fits(1, 1000, 100, 1091));
        assert!(!sub_433ea0_buffer_fits(2, 1000, 100, 1092));
        assert!(sub_433ea0_buffer_fits(2, 1000, 100, 1284));
    }

    #[test]
    fn sub_436a20_type5_distance_cull() {
        assert!(!sub_436a20_type5_culled(1, 810_000.0, false));
        assert!(sub_436a20_type5_culled(1, 810_000.0625, false));
        assert!(!sub_436a20_type5_culled(1, 0.0, false));
        assert!(sub_436a20_type5_culled(0, 0.0, true));
        assert!(sub_436a20_type5_culled(2, 0.0, false));
        assert!(!sub_436a20_type5_culled(2, 0.0, true));
    }

    #[test]
    fn sub_446ae0_clamps_and_decay_use_dumped_constants() {
        assert_eq!(sub_446ae0_clamp_pan(0.2), 0.1111111119389534);
        assert_eq!(sub_446ae0_clamp_pan(-0.2), -0.1111111119389534);
        assert_eq!(sub_446ae0_clamp_pan(0.05), 0.05);
        assert_eq!(sub_446ae0_clamp_pitch(0.2), 0.05000000074505806);
        assert_eq!(sub_446ae0_clamp_pitch(-0.2), -0.05000000074505806);
        assert_eq!(sub_446ae0_clamp_pitch(0.02), 0.02);
        assert!((sub_446ae0_decay(0.2, 10.0) - 0.15).abs() < 1e-6);
        assert_eq!(sub_446ae0_decay(0.02, 10.0), 0.02);
        assert!((sub_446ae0_decay(-0.2, 10.0) - (-0.15)).abs() < 1e-6);
    }

    #[test]
    fn sub_4584f0_clip_mask_axis_table() {
        assert_eq!(sub_4584f0_clip_axes(0x10), vec![(0x10, 2)]);
        assert_eq!(sub_4584f0_clip_axes(0x0), Vec::new());
        assert_eq!(
            sub_4584f0_clip_axes(0xD),
            vec![(0x4, 1), (0x8, 1), (0x1, 0)]
        );
        assert_eq!(
            sub_4584f0_clip_axes(0x13),
            vec![(0x10, 2), (0x1, 0), (0x2, 0)]
        );
    }

    #[test]
    fn sub_46bfd0_flag_classification_and_loop() {
        assert_eq!(sub_46bfd0_classify(0x10, 0x00, 0x00), (false, 0x10, false));
        assert_eq!(sub_46bfd0_classify(0x11, 0x01, 0x01), (true, 0x10, true));
        assert_eq!(sub_46bfd0_classify(0x01, 0x00, 0x00), (false, 0, true));
        assert_eq!(sub_46bfd0_classify(0x21, 0x00, 0x00), (false, 0, true));
        assert!(sub_46bfd0_continues(Some(3)));
        assert!(!sub_46bfd0_continues(Some(2)));
        assert!(!sub_46bfd0_continues(None));
    }

    #[test]
    fn sub_473d20_prefix_max_and_gates() {
        let mut table = [
            [3u8, 1, 2, 0, 2],
            [5, 4, 4, 1, 9],
            [0, 2, 1, 3, 2],
            [9, 1, 8, 7, 6],
        ];
        sub_473d20_prefix_max(&mut table);
        assert_eq!(table[0], [3, 1, 2, 2, 2]);
        assert_eq!(table[1], [5, 4, 4, 4, 9]);
        assert_eq!(table[2], [0, 2, 2, 3, 3]);
        assert_eq!(table[3], [9, 1, 8, 8, 8]);
        assert!(sub_473d20_load_gate(10, 0, 0));
        assert!(sub_473d20_load_gate(10, 1, 16));
        assert!(!sub_473d20_load_gate(9, 0, 16));
        assert!(!sub_473d20_load_gate(10, 1, 15));
        assert_eq!(sub_473d20_status_bits(true, false, true, false), 0x0c);
        assert_eq!(sub_473d20_status_bits(true, true, true, true), 0x3c);
    }

    #[test]
    fn sub_4747e0_category_clears() {
        assert_eq!(sub_4747e0_category_bit(0), 0x10);
        assert_eq!(sub_4747e0_category_bit(1), 0x20);
        assert_eq!(sub_4747e0_category_bit(2), 0x40);
        assert_eq!(sub_4747e0_category_bit(3), 0);
        assert_eq!(sub_4747e0_clears(0x11, 0, 0, false), (true, false));
        assert_eq!(sub_4747e0_clears(0x12, 0, 0, true), (false, true));
        assert_eq!(sub_4747e0_clears(0x12, 0, 0, false), (false, false));
        assert_eq!(sub_4747e0_clears(0x22, 1, 1, true), (false, true));
        assert_eq!(sub_4747e0_clears(0x40, 2, 2, true), (false, false));
        assert_eq!(sub_4747e0_clears(0x42, 2, 2, true), (false, true));
    }

    #[test]
    fn sub_477950_item_colors() {
        assert_eq!(sub_477950_item_color(1, true), -1);
        assert_eq!(sub_477950_item_color(1, false), -1);
        assert_eq!(sub_477950_item_color(0, true), -16_777_208);
        assert_eq!(sub_477950_item_color(0, false), -13_305_387);
        assert_eq!(-13_305_387i32 as u32, 0xFF34_F9D5);
        assert_eq!(-16_777_208i32 as u32, 0xFF00_0008);
    }

    #[test]
    fn sub_478780_menu_ids_and_selection_adjust() {
        assert_eq!(sub_478780_menu_id(0), Some(594));
        assert_eq!(sub_478780_menu_id(1), Some(593));
        assert_eq!(sub_478780_menu_id(2), Some(595));
        assert_eq!(sub_478780_menu_id(3), Some(273));
        assert_eq!(sub_478780_menu_id(11), Some(990));
        assert_eq!(sub_478780_menu_id(15), Some(1846));
        assert_eq!(sub_478780_menu_id(18), Some(81));
        assert_eq!(sub_478780_menu_id(19), None);
        assert_eq!(sub_478780_selected_index(true, 100, 1000, 3), 22);
        assert_eq!(sub_478780_selected_index(true, 727, 1000, 3), 3);
        assert_eq!(sub_478780_selected_index(false, 100, 1000, 3), 3);
    }

    #[test]
    fn sub_4ab8c0_early_reject_gates() {
        assert!(sub_4ab8c0_early_reject(1, 1, 1, true, false));
        assert!(!sub_4ab8c0_early_reject(1, 0, 1, true, false));
        assert!(!sub_4ab8c0_early_reject(0, 1, 1, true, false));
        assert!(sub_4ab8c0_early_reject(0, 0, 19, false, false));
        assert!(sub_4ab8c0_early_reject(0, 0, 19, true, true));
        assert!(!sub_4ab8c0_early_reject(0, 0, 19, true, false));
        assert!(!sub_4ab8c0_early_reject(0, 0, 3, false, true));
    }

    #[test]
    fn sub_4adc30_and_4b0080_layout_constants() {
        assert_eq!(sub_4adc30_palette(true), 35);
        assert_eq!(sub_4adc30_palette(false), 15);
        assert_eq!(sub_4adc30_alpha(false, 77), 77);
        assert_eq!(sub_4adc30_alpha(false, 255), 255);
        assert_eq!(sub_4adc30_alpha(true, 77), 255);
        assert_eq!(sub_4b0080_metrics(true, true), (35, 140));
        assert_eq!(sub_4b0080_metrics(false, false), (15, 226));
        assert_eq!(sub_4b0080_metrics(true, false), (35, 226));
    }

    #[test]
    fn sub_4b5330_bar_width_shift() {
        assert_eq!(sub_4b5330_bar_width(0), 0);
        assert_eq!(sub_4b5330_bar_width(1), 0);
        assert_eq!(sub_4b5330_bar_width(2), 1);
        assert_eq!(sub_4b5330_bar_width(100), 60);
        assert_eq!(sub_4b5330_bar_width(255), 154);
        assert_eq!(sub_4b5330_bar_width(-1), -1);
        assert_eq!(sub_4b5330_bar_width(-100), -61);
    }

    #[test]
    fn sub_4bd440_animation_and_key_events() {
        assert_eq!(sub_4bd440_anim_step(2, 600, 100), (2, 620));
        assert_eq!(sub_4bd440_anim_step(2, 670, 100), (3, 680));
        assert_eq!(sub_4bd440_anim_step(2, 679, 100), (3, 680));
        assert_eq!(sub_4bd440_anim_step(1, 150, 100), (1, 130));
        assert_eq!(sub_4bd440_anim_step(1, 110, 100), (0, 100));
        assert_eq!(sub_4bd440_anim_step(0, 250, 100), (0, 250));
        assert_eq!(sub_4bd440_anim_step(3, 680, 100), (3, 680));
        assert_eq!(sub_4bd440_key_event(0, 0, 0), (1, 0));
        assert_eq!(sub_4bd440_key_event(2, 0, 0), (1, 0));
        assert_eq!(sub_4bd440_key_event(1, 0, 0), (8, 0));
        assert_eq!(sub_4bd440_key_event(3, 3, 0), (1, 6));
        assert_eq!(sub_4bd440_key_event(3, 0, 0), (1, 2));
        assert_eq!(sub_4bd440_key_event(3, 0, 2), (0, 1));
        assert_eq!(sub_4bd440_key_event(3, 1, 2), (1, 2));
        assert_eq!(sub_4bd440_key_event(9, 0, 0), (0, 0));
    }

    #[test]
    fn sub_4d6080_percent_and_colors() {
        assert_eq!(sub_4d6080_percent(0.0), 0);
        assert_eq!(sub_4d6080_percent(0.5), 50);
        assert_eq!(sub_4d6080_percent(0.999), 99);
        assert_eq!(sub_4d6080_percent(1.0), 100);
        assert_eq!(sub_4d6080_percent(1.5), 100);
        assert_eq!(sub_4d6080_percent(-0.1), -10);
        assert_eq!(sub_4d6080_bar_color(0), -9_936_268);
        assert_eq!(sub_4d6080_bar_color(32), -9_936_268);
        assert_eq!(sub_4d6080_bar_color(33), -5_024_256);
        assert_eq!(sub_4d6080_bar_color(66), -5_024_256);
        assert_eq!(sub_4d6080_bar_color(67), -5_046_272);
        assert_eq!(sub_4d6080_bar_color(100), -5_046_272);
    }

    #[test]
    fn sub_4d8050_clip_flags_use_pairfinal_limits() {
        // pairfinal dword_680F78..dword_680F94 bit patterns.
        let (min_x, max_x, min_y, max_y, depth) = (
            0,
            1_164_967_936,
            1_123_024_896,
            1_157_562_368,
            1_065_353_216,
        );
        assert_eq!(
            sub_4d8050_clip_flags(1920.0, 1020.0, 0.5, depth, min_x, max_x, min_y, max_y),
            0
        );
        assert_eq!(
            sub_4d8050_clip_flags(1920.0, 1020.0, 1.0, depth, min_x, max_x, min_y, max_y),
            16
        );
        assert_eq!(
            sub_4d8050_clip_flags(-1.0, 1020.0, 0.5, depth, min_x, max_x, min_y, max_y),
            1
        );
        assert_eq!(
            sub_4d8050_clip_flags(4000.0, 1020.0, 0.5, depth, min_x, max_x, min_y, max_y),
            2
        );
        assert_eq!(
            sub_4d8050_clip_flags(1920.0, -1.0, 0.5, depth, min_x, max_x, min_y, max_y),
            8
        );
        assert_eq!(
            sub_4d8050_clip_flags(1920.0, 3000.0, 0.5, depth, min_x, max_x, min_y, max_y),
            4
        );
        assert_eq!(
            sub_4d8050_clip_flags(-1.0, -1.0, 0.5, depth, min_x, max_x, min_y, max_y),
            9
        );
    }

    /// Round 650: the `sub_4D8050` clip tests are signed-bit comparisons
    /// (`0x4D822C test eax,0x80000000; jne` / `0x4D8233 cmp eax,ecx; jge`).
    /// A float compare would accept `-0.0` and a positive NaN as in-range
    /// depth; the retail code returns 16 for both.  The x/y branches also
    /// start from the sign bit, so `-0.0` is out on both axes.
    #[test]
    fn r650_a2_4d8050_clip_uses_signed_bits_for_depth_and_axes() {
        let (min_x, max_x, min_y, max_y, depth) = (
            0,
            1_164_967_936,
            1_123_024_896,
            1_157_562_368,
            1_065_353_216,
        );
        let clip = |x: f32, y: f32, w: f32| {
            sub_4d8050_clip_flags(x, y, w, depth, min_x, max_x, min_y, max_y)
        };
        // w = -0.0 (0x80000000) and positive/negative NaN set the sign test
        // or exceed the 1.0 bit pattern: all return 16 before any x/y test.
        assert_eq!(clip(1920.0, 1020.0, -0.0), 16);
        assert_eq!(clip(1920.0, 1020.0, f32::NAN), 16);
        assert_eq!(clip(1920.0, 1020.0, f32::from_bits(0xFFC0_0000)), 16);
        // Just below the 1.0 limit still projects; exponent 0x3F7FFFFF is the
        // largest finite bit pattern under 0x3F800000.
        assert_eq!(clip(1920.0, 1020.0, f32::from_bits(0x3F7F_FFFF)), 0);
        // Sign-bit axis tests: -0.0 has bit pattern 0x80000000 (< min / <0).
        assert_eq!(clip(-0.0, 1020.0, 0.5), 1);
        assert_eq!(clip(1920.0, -0.0, 0.5), 8);
        assert_eq!(clip(-0.0, -0.0, 0.5), 9);
        // A positive NaN bit pattern is > the 3840 / 2040 maxima -> 2 | 4.
        assert_eq!(clip(f32::NAN, f32::NAN, 0.5), 6);
    }

    #[test]
    fn sub_4d9cf0_half_floor_bits() {
        assert_eq!(sub_4d9cf0_half_floor(0), 0.5);
        assert_eq!(sub_4d9cf0_half_floor(0x3EFF_FFFF), 0.5);
        assert_eq!(sub_4d9cf0_half_floor(0x3F00_0000), 0.5);
        assert_eq!(sub_4d9cf0_half_floor(0x3F80_0000), 1.0);
        assert_eq!(sub_4d9cf0_half_floor(0xBF80_0000u32 as i32), 0.5);
        assert_eq!(sub_4d9cf0_half_floor(0x4040_0000), 3.0);
    }

    #[test]
    fn sub_4dc790_heading_wraps_and_angles() {
        let (c, s) = sub_4dc790_angle(0.25, false, false);
        assert!(c.abs() < 1e-6);
        assert!((s - 1.0).abs() < 1e-6);
        let (c, s) = sub_4dc790_angle(0.5, false, true);
        assert!((c - 1.0).abs() < 1e-6);
        assert!(s.abs() < 1e-6);
        let (c, s) = sub_4dc790_angle(0.75, true, false);
        assert!(c.abs() < 1e-6);
        assert!((s - 1.0).abs() < 1e-6);
        let (c, s) = sub_4dc790_angle(0.75, true, true);
        assert!(c.abs() < 1e-6);
        assert!((s + 1.0).abs() < 1e-6);
        let (c, s) = sub_4dc790_angle(0.0, false, false);
        assert!((c - 1.0).abs() < 1e-6);
        assert!(s.abs() < 1e-6);
    }

    #[test]
    fn sub_4e3610_sample_count_and_fade() {
        assert_eq!(sub_4e3610_sample_count(0.0), 3);
        assert_eq!(sub_4e3610_sample_count(0.1), 3);
        assert_eq!(sub_4e3610_sample_count(0.3), 3);
        assert_eq!(sub_4e3610_sample_count(0.5), 6);
        assert_eq!(sub_4e3610_sample_count(1.0), 12);
        assert_eq!(sub_4e3610_sample_count(2.0), 12);
        assert_eq!(sub_4e3610_fade(0.0), 0.050_000_001);
        assert_eq!(sub_4e3610_fade(0.01), 0.05);
        assert_eq!(sub_4e3610_fade(0.1), 0.5);
        assert_eq!(sub_4e3610_fade(0.5), 1.0);
        assert_eq!(sub_4e3610_fade(10.0), 1.0);
    }

    #[test]
    fn sub_4e41b0_integer_clip_flags() {
        let (min_x, max_x, min_y, max_y, depth) = (
            0,
            1_164_967_936,
            1_123_024_896,
            1_157_562_368,
            1_065_353_216,
        );
        assert_eq!(
            sub_4e41b0_clip_flags(1920.0, 1020.0, depth, min_x, max_x, min_y, max_y),
            0
        );
        assert_eq!(
            sub_4e41b0_clip_flags(1920.0, 1020.0, 1_065_352_960, min_x, max_x, min_y, max_y),
            16
        );
        assert_eq!(
            sub_4e41b0_clip_flags(-1.0, 1020.0, depth, min_x, max_x, min_y, max_y),
            1
        );
        assert_eq!(
            sub_4e41b0_clip_flags(4000.0, 1020.0, depth, min_x, max_x, min_y, max_y),
            2
        );
        assert_eq!(
            sub_4e41b0_clip_flags(1920.0, -1.0, depth, min_x, max_x, min_y, max_y),
            8
        );
        assert_eq!(
            sub_4e41b0_clip_flags(1920.0, 3000.0, depth, min_x, max_x, min_y, max_y),
            4
        );
        assert_eq!(
            sub_4e41b0_clip_flags(-1.0, -1.0, depth, min_x, max_x, min_y, max_y),
            9
        );
    }

    #[test]
    fn sub_502f40_integer_field_parser() {
        let mut out = [0u8; 8];
        let fail = sub_502f40_parse_int_fields("12, -34 56\t78", &mut out, 2, 4);
        assert!(!fail);
        assert_eq!(
            [
                i16::from_le_bytes([out[0], out[1]]),
                i16::from_le_bytes([out[2], out[3]]),
                i16::from_le_bytes([out[4], out[5]]),
                i16::from_le_bytes([out[6], out[7]])
            ],
            [12, -34, 56, 78]
        );
        let mut bytes = [0u8; 4];
        assert!(!sub_502f40_parse_int_fields(
            "300,-2,0x7f",
            &mut bytes,
            1,
            2
        ));
        assert_eq!(bytes[0], 44);
        assert_eq!(bytes[1], 254);
        let mut untouched = [7u8; 4];
        assert!(sub_502f40_parse_int_fields("abc", &mut untouched, 4, 1));
        assert_eq!(untouched, [7, 7, 7, 7]);
        let mut words = [0u8; 4];
        assert!(sub_502f40_parse_int_fields("9", &mut words, 2, 2));
        assert_eq!(u16::from_le_bytes([words[0], words[1]]), 9);
        assert_eq!(&words[2..], &[0, 0]);
        let mut dwords = [0u8; 4];
        assert!(!sub_502f40_parse_int_fields("123456789", &mut dwords, 4, 1));
        assert_eq!(i32::from_le_bytes(dwords), 123_456_789);
    }

    #[test]
    fn sub_503160_finds_formatted_parenthesised_value() {
        let values = [7, 42, 9];
        assert_eq!(
            sub_503160_find_paren_index("foo(7) bar(42)", &values),
            Some(0)
        );
        assert_eq!(sub_503160_find_paren_index("bar(42)", &values), Some(1));
        assert_eq!(sub_503160_find_paren_index("foo(43)", &values), None);
        assert_eq!(sub_503160_find_paren_index("", &values), None);
        assert_eq!(sub_503160_find_paren_index("(42)", &[]), None);
    }

    #[test]
    fn sub_5032b0_copy_branches() {
        let template = [0x5Au8; 1124];
        let mut dst = [0u8; 1124];
        assert_eq!(sub_5032b0_copy_fixed(&mut dst, &template), 1124);
        assert!(dst.iter().all(|&b| b == 0x5A));

        let primary = [1u8; 32];
        let secondary = [2u8; 32];
        let mut out = [0u8; 32];
        assert_eq!(
            sub_5032b0_record_copy(&mut out, 4, 8, &primary, Some(&secondary), false),
            8
        );
        assert_eq!(&out[4..12], &[1u8; 8]);
        assert_eq!(
            sub_5032b0_record_copy(&mut out, 4, 8, &primary, Some(&secondary), true),
            8
        );
        assert_eq!(&out[4..12], &[2u8; 8]);
        assert_eq!(
            sub_5032b0_record_copy(&mut out, 30, 8, &primary, None, false),
            8
        );
        assert_eq!(out[30], 0);
    }

    #[test]
    fn sub_504530_appends_error_code_after_hash() {
        assert_eq!(
            sub_504530_append_code("Error #old", 42).as_deref(),
            Some("Error #42")
        );
        assert_eq!(sub_504530_append_code("#", 7).as_deref(), Some("#7"));
        assert_eq!(
            sub_504530_append_code("Error #x trailing", -5).as_deref(),
            Some("Error #-5")
        );
        assert_eq!(sub_504530_append_code("no marker", 1), None);
    }

    #[test]
    fn sub_5045c0_report_gate() {
        assert!(sub_5045c0_should_report(0));
        assert!(sub_5045c0_should_report(0x1F_FFFF));
        assert!(!sub_5045c0_should_report(0x20_0000));
        assert!(!sub_5045c0_should_report(0x20_0001));
        assert!(sub_5045c0_should_report(-1));
    }

    #[test]
    fn sub_505610_table_events_and_word() {
        let (restored, events) = sub_505610_reset(2, &[1, 2, 3, 4]);
        assert_eq!(restored, 2);
        assert_eq!(events, vec![1, 3, 4]);
        let (restored, events) = sub_505610_reset(5, &[5, 5]);
        assert_eq!(restored, 5);
        assert!(events.is_empty());
        assert_eq!(sub_505610_word(181), 0);
        assert_eq!(sub_505610_word(200), 19);
        assert_eq!(sub_505610_word(0), -181);
    }

    #[test]
    fn sub_5056c0_refresh_decision() {
        assert_eq!(sub_5056c0_needs_refresh(1, 2, 1, 2, 3, 3), (false, false));
        assert_eq!(sub_5056c0_needs_refresh(1, 2, 1, 9, 3, 3), (true, false));
        assert_eq!(sub_5056c0_needs_refresh(1, 2, 8, 2, 3, 3), (true, false));
        assert_eq!(sub_5056c0_needs_refresh(1, 2, 1, 2, 3, 4), (false, true));
        assert_eq!(sub_5056c0_needs_refresh(1, 2, 3, 4, 5, 6), (true, true));
    }

    #[test]
    fn sub_5061f0_hide_gate_matches_decompiled_condition() {
        assert!(sub_5061f0_hide_gate(0, 0, 0));
        assert!(sub_5061f0_hide_gate(1, 1, 0));
        assert!(sub_5061f0_hide_gate(1, 0, 1));
        assert!(!sub_5061f0_hide_gate(1, 0, 0));
        assert!(!sub_5061f0_hide_gate(65535, 0, 0));
    }

    #[test]
    fn sub_509ab0_gimbal_branch_and_bits() {
        assert_eq!(sub_509ab0_gimbal_case(0x3F40_0000, 0), 1);
        assert_eq!(sub_509ab0_gimbal_case(0x3F00_0000, 0), 1);
        assert_eq!(sub_509ab0_gimbal_case(0, 0), 0);
        assert_eq!(sub_509ab0_gimbal_case(0, 0x3F00_0000), 0);
        assert_eq!(sub_509ab0_gimbal_case(0x3EFF_FFFF, 0x3F00_0001), 2);
        assert_eq!(sub_509ab0_gimbal_case(0x3EFF_FFFF, 0x3F00_0000), 0);
    }

    fn r649_bits3(bits: [u32; 3]) -> [f32; 3] {
        [
            f32::from_bits(bits[0]),
            f32::from_bits(bits[1]),
            f32::from_bits(bits[2]),
        ]
    }

    fn r649_bits9(bits: [u32; 9]) -> [f32; 9] {
        let mut out = [0.0f32; 9];
        for i in 0..9 {
            out[i] = f32::from_bits(bits[i]);
        }
        out
    }

    fn r649_identity9() -> [f32; 9] {
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
    }

    fn r649_zero_entry() -> R649430450Entry {
        R649430450Entry {
            state: 0,
            basis: [0.0; 9],
            anchor: [0.0; 3],
            out: [0.0; 3],
        }
    }

    fn r649_zero_blocks() -> [R649430450Block; 4] {
        [R649430450Block {
            state: 0,
            entries: [r649_zero_entry(); 3],
        }; 4]
    }

    fn r649_oracle_racer() -> R649430450Racer {
        R649430450Racer {
            position: r649_bits3(R649_430450_RACER_POSITION_BITS),
            velocity: r649_bits3(R649_430450_RACER_VELOCITY_BITS),
            basis: r649_bits9(R649_430450_RACER_BASIS_BITS),
            extents: r649_bits3(R649_430450_RACER_EXTENT_BITS),
            planar_speed: f32::from_bits(R649_430450_RACER_SPEED_BITS),
            field_1a8: 0,
            field_1ac: 0,
            field_1b0: [0.0; 3],
            field_1bc: [0.0; 3],
            field_1c8: 0,
        }
    }

    fn r649_rich_blocks() -> [R649430450Block; 4] {
        let mut blocks = r649_zero_blocks();
        for i in 0..4 {
            blocks[i].state = R649_430450_ORACLE_BLOCK_STATES[i];
            for j in 0..3 {
                let idx = 3 * i + j;
                let entry = &mut blocks[i].entries[j];
                entry.state = R649_430450_ORACLE_ENTRY_STATES[i][j];
                entry.anchor = r649_bits3(R649_430450_ORACLE_ANCHOR_BITS[idx]);
                // The oracle image wrote identity bases to blocks 0, 2 and 3
                // and left block 1 (never scanned) zero.
                if i != 1 {
                    entry.basis = r649_identity9();
                }
            }
        }
        blocks
    }

    fn r649_racer_words(racer: &R649430450Racer) -> [u32; 9] {
        [
            racer.field_1a8,
            racer.field_1ac,
            racer.field_1b0[0].to_bits(),
            racer.field_1b0[1].to_bits(),
            racer.field_1b0[2].to_bits(),
            racer.field_1bc[0].to_bits(),
            racer.field_1bc[1].to_bits(),
            racer.field_1bc[2].to_bits(),
            racer.field_1c8,
        ]
    }

    #[test]
    fn r649_a2_430450_full_body_oracle_and_natural_gate() {
        // Natural 7-dump family: the arena is zero, so only the speed gate and
        // the empty loop are reachable. The oracle's per-racer returns match.
        for di in 0..7 {
            for j in 0..8 {
                let want = R649_430450_ORACLE_NATURAL_RET[di][j];
                if want == 0xFFFF {
                    assert_eq!(R647_430450_PLANAR_SPEED_BITS[di][j], 0);
                    continue;
                }
                let mut racer = r649_oracle_racer();
                racer.planar_speed = f32::from_bits(R647_430450_PLANAR_SPEED_BITS[di][j]);
                let mut blocks = r649_zero_blocks();
                let got = sub_430450_emit(&mut racer, &mut blocks, || {
                    panic!("RNG consumed with the empty arena")
                });
                assert_eq!(got, want, "natural dump {di} racer {j}");
            }
        }

        // Injected branch-only state, executed by the dump's own 0x00430450
        // in Unicorn on pairfinal racer 1: four accepted entries out of 12,
        // with culled, occupied and zero-state-block entries left alone.
        let mut racer = r649_oracle_racer();
        let mut blocks = r649_rich_blocks();
        let mut drawn = 0usize;
        let ret = sub_430450_emit(&mut racer, &mut blocks, || {
            let v = R649_430450_ORACLE_RICH_SEQ[drawn];
            drawn += 1;
            v
        });
        assert_eq!(ret, 3);
        assert_eq!(drawn, 12);
        for i in 0..4 {
            for j in 0..3 {
                let idx = 3 * i + j;
                assert_eq!(
                    blocks[i].entries[j].state, R649_430450_ORACLE_RICH_ENTRY_STATE[idx],
                    "rich state[{idx}]"
                );
            }
        }
        for (p, &idx) in R649_430450_ORACLE_RICH_PASS.iter().enumerate() {
            let entry = &blocks[idx / 3].entries[idx % 3];
            assert_eq!(
                entry.out.map(f32::to_bits),
                R649_430450_ORACLE_RICH_OUT[p],
                "rich out[{idx}]"
            );
            assert_eq!(
                entry.basis.map(f32::to_bits),
                R649_430450_ORACLE_RICH_MATRIX[p],
                "rich basis[{idx}]"
            );
        }
        for i in 0..4 {
            for j in 0..3 {
                let idx = 3 * i + j;
                if R649_430450_ORACLE_RICH_PASS.contains(&idx) {
                    continue;
                }
                let entry = &blocks[i].entries[j];
                assert_eq!(entry.state, R649_430450_ORACLE_ENTRY_STATES[i][j]);
                assert_eq!(entry.out, [0.0f32; 3]);
                let want_basis = if i == 1 {
                    [0.0f32; 9]
                } else {
                    r649_identity9()
                };
                assert_eq!(entry.basis, want_basis);
            }
        }
        assert_eq!(r649_racer_words(&racer), R649_430450_ORACLE_RICH_RACER);

        // Clamp branch: planar_speed = 200.0 -> min(200*0.02, 2.0)*10 = 20.0.
        // Entries 1 and 2 stay state 0 (their zero anchor is culled), so the
        // call consumes exactly three u16 draws.
        let mut racer = r649_oracle_racer();
        racer.planar_speed = f32::from_bits(R649_430450_ORACLE_CLAMP_SPEED_BITS);
        let mut blocks = r649_zero_blocks();
        blocks[0].state = 1;
        blocks[0].entries[0].basis = r649_identity9();
        blocks[0].entries[0].anchor = r649_bits3(R649_430450_ORACLE_ANCHOR_BITS[0]);
        let mut drawn = 0usize;
        let ret = sub_430450_emit(&mut racer, &mut blocks, || {
            let v = R649_430450_ORACLE_CLAMP_SEQ[drawn];
            drawn += 1;
            v
        });
        assert_eq!(ret, 3);
        assert_eq!(drawn, 3);
        let entry = &blocks[0].entries[0];
        assert_eq!(entry.state, 1);
        assert_eq!(entry.out.map(f32::to_bits), R649_430450_ORACLE_CLAMP_OUT);
        assert_eq!(
            entry.basis.map(f32::to_bits),
            R649_430450_ORACLE_CLAMP_MATRIX
        );
        assert_eq!(blocks[0].entries[1].state, 0);
        assert_eq!(blocks[0].entries[2].state, 0);
        assert_eq!(r649_racer_words(&racer), R649_430450_ORACLE_RICH_RACER);
    }

    #[test]
    fn r649_a2_4d8050_caller_gate_row_zero_stays_closed() {
        // 510E30 passes &828FE8 to 4CF3C0; 4CF750 indexes 810A7C/810ABC by
        // v8 = *(828FE8+4) = 828FEC, which is 0 in all seven dumps.
        assert_eq!(R649_4D8050_VIEW_INDEX_828FEC, [0; 7]);
        assert_eq!(R649_4D8050_CALLER_GATE_828FDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R649_4D8050_HP_COUNT_661A64, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R649_4D8050_RACE_KIND_7C4BF4, [0; 7]);
        assert_eq!(R649_4D8050_A7C_NONZERO, [0; 7]);
        assert_eq!(R649_4D8050_ROW0_ABC_NONZERO, [0; 7]);
        assert_eq!(R649_4D8050_ROW0_AE0_NONZERO, [0; 7]);
        assert_eq!(R649_4D8050_GRID_EQ7, [0; 7]);
    }

    fn r651_u32s<const N: usize>(v: &serde_json::Value) -> [u32; N] {
        let a = v.as_array().expect("array");
        assert_eq!(a.len(), N);
        let mut out = [0u32; N];
        for (i, x) in a.iter().enumerate() {
            out[i] = x.as_u64().expect("u64") as u32;
        }
        out
    }

    /// Round 651: full-body dump-code observed-state oracle for `sub_4D8050`.
    ///
    /// `docs/data/round651_b0_probe.json` is produced by
    /// `build/recon/round651/oracle_4d8050_round651.py`: for each of the seven
    /// dumps the dump's own 0x004D8050 bytes run on that dump's own memory
    /// (Unicorn, FPCW=0x027F = the retail 53-bit control word established in
    /// Round 413/414).  Only the missing live widget-table entry
    /// `810AE0[10*a2]` is injected (a scratch 5-float record whose [2..4] are
    /// the anchor); three call boundaries are stubbed to record arguments:
    /// 0x454E60 (verified quad emitter) snapshots the 8 x 32-byte vertex
    /// records, 0x51A360 records EAX (clip record), 0x469170 records EAX/EDX.
    /// 0x43C660, 0x4E9830, 0x547600 and 0x546C28 run from dump bytes.
    ///
    /// 56 scenarios = 7 dumps x {near, mid, far200, far250, far400, same, up,
    /// idx3}: 37 give 10 quads, 12 give 6 (v69>=200 with 853B5C&0x10), 7 give
    /// none (distance > 300 early return).  Every vertex dword and every
    /// recorded call is asserted bit-exact against the oracle.
    #[test]
    fn r651_b0_4d8050_full_body_dump_code_oracle() {
        let probe: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/data/round651_b0_probe.json"))
                .expect("probe json");
        let dumps = probe["dumps"].as_array().unwrap();
        assert_eq!(dumps.len(), R651_4D8050_ORACLE_DUMPS);
        let mut runs = 0usize;
        let mut quads_10 = 0usize;
        let mut quads_6 = 0usize;
        let mut quads_0 = 0usize;
        let mut quad_events = 0usize;
        let mut flags = std::collections::BTreeSet::new();
        for dn in dumps {
            let name = dn.as_str().unwrap();
            let v = &probe["views"][name];
            let input = R6514D8050View {
                view_bits: r651_u32s::<13>(&v["m"]),
                proj_bits: r651_u32s::<4>(&v["proj"]),
                limit_bits: r651_u32s::<8>(&v["lim"]),
                clip_width: v["a3"].as_i64().unwrap() as i32,
                target_bits: r651_u32s::<3>(&v["player"]),
                carry_colors: r651_u32s::<4>(&v["color"]),
                color_gate: v["col_gate"].as_bool().unwrap(),
            };
            let rows = probe["results"][name].as_object().unwrap();
            assert_eq!(rows.len(), R651_4D8050_ORACLE_SCENARIOS);
            for (sname, row) in rows {
                let anchor = r651_u32s::<3>(&row["anchor_bits"]);
                let got = sub_4d8050_full_body_run(&input, anchor);
                let st = row["state"].as_array().unwrap();
                let qs = row["quads"].as_array().unwrap();
                let mut expected: Vec<R6514D8050Event> = Vec::new();
                if !st.is_empty() {
                    assert_eq!(st.len(), 3);
                    assert_eq!(st[0][0].as_str().unwrap(), "state");
                    expected.push(R6514D8050Event::State(
                        st[0][1].as_u64().unwrap() as u32,
                        st[0][2].as_u64().unwrap() as u32,
                    ));
                    assert_eq!(st[1][0].as_str().unwrap(), "clip");
                    expected.push(R6514D8050Event::Clip(st[1][1].as_u64().unwrap() as u32));
                    for q in qs {
                        let flat: Vec<u32> = q
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|x| x.as_u64().unwrap() as u32)
                            .collect();
                        assert_eq!(flat.len(), 32);
                        let mut verts = [[0u32; 8]; 4];
                        for vi in 0..4 {
                            for k in 0..8 {
                                verts[vi][k] = flat[vi * 8 + k];
                            }
                        }
                        expected.push(R6514D8050Event::Quad(verts));
                    }
                    assert_eq!(st[2][0].as_str().unwrap(), "clip");
                    expected.push(R6514D8050Event::Clip(st[2][1].as_u64().unwrap() as u32));
                } else {
                    assert!(qs.is_empty());
                }
                assert_eq!(got, expected, "{name}/{sname}");
                runs += 1;
                match qs.len() {
                    10 => quads_10 += 1,
                    6 => quads_6 += 1,
                    0 => quads_0 += 1,
                    other => panic!("unexpected quad count {other} at {name}/{sname}"),
                }
                for e in &got {
                    if let R6514D8050Event::Quad(verts) = e {
                        quad_events += 1;
                        for vv in verts {
                            flags.insert(vv[5]);
                        }
                    }
                }
            }
        }
        assert_eq!(runs, R651_4D8050_ORACLE_RUNS);
        assert_eq!(quads_10, R651_4D8050_ORACLE_QUADS_10);
        assert_eq!(quads_6, R651_4D8050_ORACLE_QUADS_6);
        assert_eq!(quads_0, R651_4D8050_ORACLE_QUADS_0);
        assert_eq!(quad_events, R651_4D8050_ORACLE_QUAD_EVENTS);
        let flags_seen: Vec<u32> = flags.into_iter().collect();
        assert_eq!(flags_seen, R651_4D8050_ORACLE_FLAGS);
    }
}
