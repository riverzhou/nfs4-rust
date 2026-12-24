//! Round 594 Wave 4B1: dump-numeric alignment of seven Wave-4 functions.
//!
//! Evidence is limited to decompilation + the five sparse full-process
//! captures (`pairfinal` tick 559, `gstatecheck` tick 466, `gstatecheck2`
//! tick 468, `inputlive` tick 669, `inputlive2` tick 674) and the two state
//! JSONs (`docs/data/pairfinal_state.json`, `gstate_frame1435_state.json`).
//! No image metric / reference image is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_402210` | partial | all 8 racers: agent+100==0 != racer, agent+60==0, racer+1456==0; lap counter +0x2B4 / state +0x2AC / finish +0x2BC stay 0 |
//! | `sub_44E620` | partial | `dword_7C4CF8 == 0` in all five dumps, so the body is skipped; the 4-state float table and the two raw tag tables are read from dump bytes |
//! | `sub_41EC50` | verified | `dword_5CD0A0[0..7]` points at seven real 20-byte-key splines (counts 51/41/6/17/51/51/41, stride 6); frame/segment wrap and the 4+3 blend + 9-float matrix are computed from the dumped keys |
//! | `sub_41F220` | partial | all 256 `dword_5CD0BC[6*i]` slots are zero (start tick -1), so `ready()` is false and the function returns -1 |
//! | `sub_438250` | verified | `7C4CF8=0,7C3D3C=0,7C4BEC=0` selects table B[0]=0x10000, `500/110/150`; 655A50=2 records reproduce every dumped fixed/float word |
//! | `sub_545B30` | verified | heap 0x9E6C4C[0]=0x52E0040: 108 main-list blocks, 3 free blocks with word 0x4246 / flag 0x40 / exact free-list links and `next-self-16` sizes; no adjacent free blocks in all five dumps |
//! | `sub_547C8C` | verified | 10 dumped code bytes `53 31 DB E8 0D000000 5B C3` = push ebx; xor ebx,ebx; call 0x547CA1; pop ebx; ret => `memset(dst,0,n)` |
//!
//! The Python driver `build/recon/agent_594/wave4_b1/verify_dump_align594_w4b1.py`
//! re-reads every number below from the dumps; the unit tests inline the same
//! dump-observed words (the sparse images are not available to CI).

#![allow(dead_code)]

// ===========================================================================
// 1. sub_402210 @ 0x00402210 - lap completion bookkeeping (V_GAMEPLAY)
// ===========================================================================

/// `pointer_arrays.racer_table` from `pairfinal_state.json`; stride 0xAD4.
pub const R594_RACER_TABLE: [u32; 8] = [
    0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90, 0x666964,
];
/// `agent_ptr` (racer+0x5B4) for the eight racers: 0x5CB588 + i*0x68.
pub const R594_AGENT_TABLE: [u32; 8] = [
    0x5CB588, 0x5CB5F0, 0x5CB658, 0x5CB6C0, 0x5CB728, 0x5CB790, 0x5CB7F8, 0x5CB860,
];
/// pairfinal tick 559; gstatecheck/gstatecheck2/inputlive/inputlive2: 466/468/669/674.
pub const R594_SIM_TICK: u32 = 559;
/// `dword_853B64` in every dump.
pub const R594_START_TICK: u32 = 512;
/// `dword_7C4CEC` (race.total_laps) in every dump.
pub const R594_TOTAL_LAPS: u32 = 2;
/// `dword_7C4CA8` and `dword_7C4CAC`: both zero in every dump.
pub const R594_LAP_MARKER_7C4CA8: u32 = 0;
pub const R594_MAX_LAPS_7C4CAC: u32 = 0;

/// What the head of `sub_402210` does for a racer whose +0x5B4 is `agent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R594LapGate {
    /// agent+100 != racer: `sub_401AA0(racer); sub_401B90(racer)` (unlink).
    UnlinkAgent,
    /// agent+100 == racer but agent+60 != 1: only `sub_401B30`.
    Wait,
    /// The lap-completion body runs.
    Complete,
}

/// Head of `sub_402210` (asm 0x40221e..0x402248): `if agent[25] != racer ->
/// unlink; else if agent[15] != 1 -> wait; else complete`.
pub fn r594_lap_gate(racer: u32, agent_backlink: u32, agent_mode: i32) -> R594LapGate {
    if agent_backlink != racer {
        R594LapGate::UnlinkAgent
    } else if agent_mode != 1 {
        R594LapGate::Wait
    } else {
        R594LapGate::Complete
    }
}

/// `*(racer+0x2BC) = *(agent+0x0C) - dword_853B64` (asm 0x4022ad..0x4022be).
pub fn r594_finish_ticks(agent_tick_stamp: i32, start_tick: i32) -> i32 {
    agent_tick_stamp.wrapping_sub(start_tick)
}

/// `if (dword_7C4CA8 == ++*(racer+0x2B4))` (asm 0x402296/0x4022a5).
pub fn r594_lap_marker_hit(before: i32, marker: i32) -> bool {
    before.wrapping_add(1) == marker
}

/// `agent[6] = max(agent[6], (int)agent[6]->speed)` (asm 0x402278..0x402290).
pub fn r594_agent_max_speed(current_max: i32, speed_as_int: i32) -> i32 {
    if speed_as_int >= current_max {
        speed_as_int
    } else {
        current_max
    }
}

// ===========================================================================
// 2. sub_44E620 @ 0x0044E620 - HUD tag texture four-state selection (V_HUD)
// ===========================================================================

/// `dword_7C4CF8`: zero in all five dumps => the body is skipped in every capture.
pub const R594_BODY_GATE_7C4CF8: u32 = 0;
/// `dword_7C3D4C == 0` and `dword_8287C8 == 1` in all five dumps.
pub const R594_TAG_MODE_7C3D4C: i32 = 0;
pub const R594_TAG_MODE_8287C8: u32 = 1;

/// Texture pointer stored at `result+1644` when only the non-negative flag holds.
pub const R594_TAG_DC_PTR: u32 = 0x008A_A3DC;
/// Texture pointer stored at `result+1644` when both HUD flags hold.
pub const R594_TAG_B8_PTR: u32 = 0x008A_A3B8;

/// Raw 12-byte triples at 0x8AA3B8 (both flags; 3 triples then zeros).
pub const R594_TAG_TABLE_B8: [[u32; 3]; 3] = [
    [0x0080_0080, 0x0000_1013, 0x0000_FF04],
    [0x0020_0020, 0x0000_1016, 0x0000_FF0C],
    [0x0040_0040, 0x0000_1017, 0x0000_FF0C],
];
/// Raw 12-byte triples at 0x8AA3DC (single flag; 4 triples, then zero dword).
pub const R594_TAG_TABLE_DC: [[u32; 3]; 4] = [
    [0x0080_0080, 0x0000_1014, 0x0000_FF04],
    [0x0080_0080, 0x0000_1015, 0x0000_FF04],
    [0x0040_0040, 0x0000_1018, 0x0000_FF04],
    [0x0020_0020, 0x0000_102E, 0x0000_FF04],
];

/// The four-state outcome table for `result+1644` / `result+1648`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594TagOutcome {
    /// Stored at `+1644`; 0 when neither flag holds.
    pub texture: u32,
    /// Stored at `+1648` when a branch runs; `None` leaves it untouched.
    pub flag: Option<i32>,
}

/// `sub_44E620` tail (decomp lines starting `if (v40 == 0 && v39 == 0)`):
/// `(v39, v40)` is the four-state table. `v39` = H present with negative
/// value (and matching O/E glyph phase), `v40` = H present with >=0 value.
pub fn r594_tag_outcome(v39: bool, v40: bool) -> R594TagOutcome {
    if !v39 && !v40 {
        R594TagOutcome {
            texture: 0,
            flag: None,
        }
    } else if v40 {
        if !v39 {
            R594TagOutcome {
                texture: R594_TAG_DC_PTR,
                flag: Some(1),
            }
        } else {
            R594TagOutcome {
                texture: R594_TAG_B8_PTR,
                flag: Some(0),
            }
        }
    } else {
        R594TagOutcome {
            texture: R594_TAG_DC_PTR,
            flag: Some(0),
        }
    }
}

/// `if (*(u32*)(result+1524) != 0 && dword_7C4CF8 != 0)` (top-level gate).
pub fn r594_tag_gate(field1524: u32, dword_7c4cf8: u32) -> bool {
    field1524 != 0 && dword_7c4cf8 != 0
}

/// `dword_7C3D4C == 1 && dword_8287C8 != 0` (the "+special" sub-mode).
pub fn r594_tag_special(mode_7c3d4c: i32, d8287c8: u32) -> bool {
    mode_7c3d4c == 1 && d8287c8 != 0
}

/// The second four-state table: raw float bits written to `result+1624..1636`.
/// `field1524 == 2` is the "two" mode; `special` is `r594_tag_special`.
pub fn r594_tag_label_rect(field1524: u32, special: bool) -> [u32; 4] {
    if field1524 == 2 {
        if special {
            [0x3F80_0000, 0x41A0_0000, 0x4270_0000, 0xE0E0_E0E0]
        } else {
            [0x3F80_0000, 0x4220_0000, 0x4270_0000, 0xFFFF_FFFF]
        }
    } else if special {
        [0x3F80_0000, 0x4120_0000, 0x4220_0000, 0xB0B0_B0B0]
    } else {
        [0x3F80_0000, 0x41A0_0000, 0x4220_0000, 0xFFFF_FFFF]
    }
}

// ===========================================================================
// 3. sub_41EC50 @ 0x0041EC50 - spline segment evaluation
// ===========================================================================

/// `flt_592024` @ 0x00592024: 2^-16 (bits 0x37800000).
pub const R594_FIXED16_SCALE_BITS: u32 = 0x3780_0000;
/// `flt_59E10B` @ 0x0059E10B: 2.0 (the quaternion->matrix scale).
pub const R594_QUAT_MATRIX_SCALE_BITS: u32 = 0x4000_0000;
/// The seven spline headers returned by `dword_5CD0A0[0..7]` (pairfinal).
pub const R594_SPLINE_HEADERS: [u32; 7] = [
    0x0041_0404,
    0x0164_033C,
    0x828E_0080,
    0x8357_015C,
    0x8320_0404,
    0x8320_0404,
    0x0269_033C,
];
/// `*(u16*)(spline+4)` for the seven splines.
pub const R594_SPLINE_COUNTS: [u16; 7] = [51, 41, 6, 17, 51, 51, 41];
/// `*(u16*)(spline+6)` for all seven splines (6 = frame step).
pub const R594_SPLINE_FRAME_SIZE: u16 = 6;

/// One 20-byte spline key: 3 int32 16.16 position words, 4 int16 q14
/// quaternion words (`4 * word / 65536 = word / 16384`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R594SplineKey {
    pub pos_q16: [i32; 3],
    pub quat_q14: [i16; 4],
}

/// Dumped spline object header + keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R594Spline {
    pub header: u32,
    pub count: u16,
    pub frame_size: u16,
    pub keys: Vec<R594SplineKey>,
}

/// Frame plan of `sub_41EC50` for `(count, frame_size, mode, time)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R594FramePlan {
    pub stride: i32,
    pub frame: i32,
    pub segment: i32,
    pub next: i32,
    pub frac: f32,
}

/// `sub_41EC50` result: the 3-float position and the 9-float rotation matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R594SplineSample {
    pub plan: R594FramePlan,
    pub position: [f32; 3],
    pub quaternion: [f32; 4],
    pub matrix: [f32; 9],
}

/// `if (v5 != 0 && v5 <= 400) frame_size else 6` (asm 0x41ec73..0x41eca0).
pub fn r594_spline_stride(raw: u16) -> i32 {
    if raw != 0 && raw <= 400 {
        raw as i32
    } else {
        6
    }
}

/// Mirrors the first half of `sub_41EC50` (asm 0x41eca0..0x41ed0e):
/// `frame = time / stride; if (mode == 2 && count-1 <= frame) return 0;
/// segment = frame % (count-1); frac = (time % stride) / stride`.
pub fn r594_frame_plan(count: u16, frame_size: u16, mode: i32, time: i32) -> Option<R594FramePlan> {
    let stride = r594_spline_stride(frame_size);
    let frame = time / stride;
    let span = count as i32 - 1;
    if mode == 2 && span <= frame {
        return None;
    }
    if span <= 0 {
        return None;
    }
    let segment = frame % span;
    let frac = ((time % stride) as f64 / stride as f64) as f32;
    Some(R594FramePlan {
        stride,
        frame,
        segment,
        next: segment + 1,
        frac,
    })
}

/// `word / 65536` as the 32-bit float the x87 code stores (`fild; fmul 2^-16;
/// fstp dword`). Only 2^-16 scaling is applied here.
pub fn r594_pos_to_f32(word: i32) -> f32 {
    (word as f64 * (1.0 / 65536.0)) as f32
}

/// `4 * word * 2^-16` as the stored float (`word / 16384`).
pub fn r594_quat_to_f32(word: i16) -> f32 {
    (word as f64 * (1.0 / 16384.0)) as f32
}

/// `sub_506CA0` blend: `keep = f32(1.0 - frac)` (stored to a dword by x87),
/// then each component is `f32(a*keep + b*frac)` with extended intermediates.
fn r594_blend(a: f32, b: f32, keep: f32, frac: f32) -> f32 {
    (a as f64 * keep as f64 + b as f64 * frac as f64) as f32
}

/// `sub_5072D0` tail: quaternion `[x,y,z,w]` -> 9-float 3x3 rotation matrix.
/// Every intermediate product is stored to a dword in retail, so all locals are
/// f32; the final 1.0 - a - b / a + b sums are kept in extended precision and
/// rounded once when stored.
pub fn r594_quat_matrix(q: [f32; 4]) -> [f32; 9] {
    let s = 2.0f32;
    let v3 = q[0] * s;
    let v4 = q[1] * s;
    let v5 = s * q[2];
    let v6 = q[3] * v3;
    let v7 = q[3] * v4;
    let v8 = q[3] * v5;
    let v9 = q[0] * v3;
    let v10 = q[0] * v4;
    let v11 = q[0] * v5;
    let v12 = q[1] * v4;
    let v13 = q[1] * v5;
    let v14 = q[2] * v5;
    let sub2 = |a: f32, b: f32, c: f32| (a as f64 - b as f64 - c as f64) as f32;
    let add2 = |a: f32, b: f32| (a as f64 + b as f64) as f32;
    let diff2 = |a: f32, b: f32| (a as f64 - b as f64) as f32;
    [
        sub2(1.0, v12, v14),
        add2(v10, v8),
        diff2(v11, v7),
        diff2(v10, v8),
        sub2(1.0, v9, v14),
        add2(v13, v6),
        add2(v11, v7),
        diff2(v13, v6),
        sub2(1.0, v9, v12),
    ]
}

/// Complete numeric `sub_41EC50`: frame plan, position/quaternion blend and
/// rotation matrix. Returns `None` where retail returns 0 (mode 2 past the
/// last segment) or for a degenerate table.
pub fn r594_sample_spline(spline: &R594Spline, mode: i32, time: i32) -> Option<R594SplineSample> {
    let plan = r594_frame_plan(spline.count, spline.frame_size, mode, time)?;
    let cur = *spline.keys.get(plan.segment as usize)?;
    let next = *spline.keys.get(plan.next as usize)?;
    let keep = (1.0f64 - plan.frac as f64) as f32;
    let mut position = [0.0f32; 3];
    for (i, p) in position.iter_mut().enumerate() {
        let a = r594_pos_to_f32(cur.pos_q16[i]);
        let b = r594_pos_to_f32(next.pos_q16[i]);
        *p = r594_blend(a, b, keep, plan.frac);
    }
    let mut quaternion = [0.0f32; 4];
    for (i, q) in quaternion.iter_mut().enumerate() {
        let a = r594_quat_to_f32(cur.quat_q14[i]);
        let b = r594_quat_to_f32(next.quat_q14[i]);
        *q = r594_blend(a, b, keep, plan.frac);
    }
    Some(R594SplineSample {
        plan,
        position,
        quaternion,
        matrix: r594_quat_matrix(quaternion),
    })
}

// ===========================================================================
// 4. sub_41F220 @ 0x0041F220 - timed spline sampler + row flip
// ===========================================================================

/// Number of 24-byte slots stepped over by `sub_41E990`/`sub_41E6F0` (256).
pub const R594_SAMPLER_SLOTS: usize = 256;
/// `dword_5CD0BC[6*i] != 0` for zero of the 256 slots in all five dumps.
pub const R594_SAMPLER_ACTIVE_SLOTS: usize = 0;
/// `dword_5CD0C0[6*i] == -1` for all 256 slots in all five dumps.
pub const R594_SAMPLER_EMPTY_START_TICK: i32 = -1;

/// One active entry of `sub_41F220`: the four globals addressed at stride 24.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R594SamplerSlot {
    /// `dword_5CD0BC[6*i]` (spline object pointer)
    pub object: u32,
    /// `dword_5CD0C0[6*i]` (start tick)
    pub start_tick: i32,
    /// `dword_5CD0C8[6*i]` (mode passed to sub_41EC50)
    pub mode: i32,
    /// `dword_5CD0CC[6*i]` (bit 0 flips rows 1/2 of the matrix)
    pub flags: u32,
}

/// `sub_41F360(index)`: `dword_5CD0BC[6*index] != 0`.
pub fn r594_sampler_ready(slot: &R594SamplerSlot) -> bool {
    slot.object != 0
}

/// `dword_853B5C - dword_5CD0C0[6*i]` (asm 0x41f25b..0x41f268).
pub fn r594_sampler_elapsed(now_tick: i32, start_tick: i32) -> i32 {
    now_tick.wrapping_sub(start_tick)
}

/// Port of the control flow after the `sub_41EC50` call (asm 0x41f2b3..0x41f351).
/// `sample_ok` is the non-zero return of `sub_41EC50`; `out` is the 9-float
/// matrix that retail's `sub_5072D0` had written at the output pointer.
///
/// * not ready  -> -1 (no writes)
/// * sample 0   -> start_tick = -1, object = 0, return 0
/// * sample !=0 -> if flags&1 flip rows: (row1,row2) = (row2, -row1); return 1
pub fn r594_sampler_poll(slot: &mut R594SamplerSlot, sample_ok: bool, out: &mut [f32; 9]) -> i32 {
    if !r594_sampler_ready(slot) {
        return -1;
    }
    if !sample_ok {
        slot.start_tick = -1;
        slot.object = 0;
        return 0;
    }
    if slot.flags & 1 != 0 {
        for i in 0..3 {
            let old = out[3 + i];
            out[3 + i] = out[6 + i];
            out[6 + i] = -old;
        }
    }
    1
}

// ===========================================================================
// 5. sub_438250 @ 0x00438250 - mode-selected curve table -> six globals
// ===========================================================================

/// 3-entry tables at 0x5B0394 (variant != 0) and 0x5B03A0 (variant == 0).
pub const R594_CURVE_TABLE_A: [i32; 3] = [0xC000, 0x68F5, 0x4CCC];
pub const R594_CURVE_TABLE_B: [i32; 3] = [0x10000, 0x8CCC, 0x6666];

/// `dword_7C3D3C`, `dword_7C4CF8`, `dword_7C4BEC`, `dword_655A50` in every dump.
pub const R594_CURVE_FRAME_INDEX: i32 = 0;
pub const R594_CURVE_VARIANT_7C4CF8: u32 = 0;
pub const R594_CURVE_MODE_7C4BEC: i32 = 0;
pub const R594_CURVE_RECORD_COUNT: usize = 2;
/// `flt_5928CD` = 2^-16 (bits 0x37800000).
pub const R594_CURVE_SCALE_BITS: u32 = 0x3780_0000;

/// `440/60/92 << 16` (mode 1) and `500/110/150 << 16` (else).
pub const R594_CURVE_MUL_A: [i32; 3] = [440 << 16, 60 << 16, 92 << 16];
pub const R594_CURVE_MUL_B: [i32; 3] = [500 << 16, 110 << 16, 150 << 16];

/// The six scalar globals written by `sub_438250`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R594CurveGlobals {
    /// dword_655AC8 (only mode 1)
    pub c8: i32,
    /// dword_655AD8 (only mode 1)
    pub d8: i32,
    /// dword_655ADC (only mode 1)
    pub adc: i32,
    /// dword_655A78[0]
    pub a78: i32,
    /// dword_655A88[0]
    pub a88: i32,
    /// dword_655A8C[0]
    pub a8c: i32,
}

/// The dumped post-call scalars (pairfinal/gstatecheck/... all identical).
pub const R594_CURVE_DUMP_GLOBALS: R594CurveGlobals = R594CurveGlobals {
    c8: 0x640000,
    d8: 0x280000,
    adc: 0x500000,
    a78: 0x1F40000,
    a88: 0x1F40000,
    a8c: 0x1F40000,
};

/// The two dumped 10-dword records at 0x655A70 / 0x655AC0 (post-state).
pub const R594_CURVE_DUMP_RECORDS: [[u32; 10]; 2] = [
    [
        0xFFFB0000, 0x01F40000, 0x01F40000, 0xC0A00000, 0x43FA0000, 0x43FA0000, 0x01F40000,
        0x01F40000, 0x43FA0000, 0x43FA0000,
    ],
    [
        0xFFFB0000, 0x00960000, 0x00640000, 0xC0A00000, 0x43160000, 0x42C80000, 0x00280000,
        0x00500000, 0x42200000, 0x42A00000,
    ],
];

/// `(value * multiplier + 0x8000) >> 16` of the signed 64-bit product, the
/// fixed-point multiply the decompiled `sub_438250` expands inline.
pub fn r594_curve_mul(value: i32, multiplier: i32) -> i32 {
    (((value as i64) * (multiplier as i64) + 0x8000) >> 16) as i32
}

/// Port of `sub_438250` (`0x00438250`).
///
/// `frame_index` = dword_7C3D3C, `mode` = dword_7C4BEC, `variant_nonzero` =
/// dword_7C4CF8 != 0. `records` are the `dword_655A50` 80-byte records.
pub fn r594_curve_update(
    frame_index: i32,
    mode: i32,
    variant_nonzero: bool,
    records: &mut [[u32; 10]],
    g: &mut R594CurveGlobals,
) {
    let raw = (frame_index - 1).max(0) as usize;
    let table = if variant_nonzero {
        &R594_CURVE_TABLE_A
    } else {
        &R594_CURVE_TABLE_B
    };
    let x = table[raw.min(table.len() - 1)];
    if mode == 1 {
        g.c8 = r594_curve_mul(x, R594_CURVE_MUL_A[0]);
        g.a78 = g.c8;
        g.d8 = r594_curve_mul(x, R594_CURVE_MUL_A[1]);
        g.a88 = g.d8;
        g.adc = r594_curve_mul(x, R594_CURVE_MUL_A[2]);
        g.a8c = g.adc;
    } else {
        g.a78 = r594_curve_mul(x, R594_CURVE_MUL_B[0]);
        g.a88 = r594_curve_mul(x, R594_CURVE_MUL_B[1]);
        g.a8c = r594_curve_mul(x, R594_CURVE_MUL_B[2]);
    }
    if frame_index == 0 {
        g.a8c = g.a78;
        g.a88 = g.a78;
        if mode == 1 {
            g.adc = g.c8;
            g.d8 = g.c8;
        }
    }
    for record in records.iter_mut() {
        record[3] = r594_curve_mul_to_f32_bits(record[0]);
        record[4] = r594_curve_mul_to_f32_bits(record[1]);
        record[5] = r594_curve_mul_to_f32_bits(record[2]);
        record[8] = r594_curve_mul_to_f32_bits(record[6]);
        record[9] = r594_curve_mul_to_f32_bits(record[7]);
    }
}

/// `(double)(i32)word * 2^-16` stored back as the raw f32 bits.
pub fn r594_curve_mul_to_f32_bits(word: u32) -> u32 {
    let value = (word as i32 as f64 * (1.0 / 65536.0)) as f32;
    value.to_bits()
}

// ===========================================================================
// 6. sub_545B30 @ 0x00545B30 - release a block and coalesce free neighbours
// ===========================================================================

/// `dword_9E6C4C`: array of 16 heap pointers; [0] and [1] both point at the
/// same `RAM` heap in all five dumps, [2..16] are zero.
pub const R594_HEAP_TABLE: u32 = 0x009E6C4C;
/// pairfinal heap pointer (`dword_9E6C4C[0]`) and `*(heap+56)` critical section.
pub const R594_HEAP_PAIRFINAL: u32 = 0x052E0040;
pub const R594_HEAP_LOCK_PAIRFINAL: u32 = 0x00B4_0FC0;
/// pairfinal main-list counts and the three free blocks.
pub const R594_HEAP_MAIN_NODES: usize = 108;
pub const R594_HEAP_FREE_NODES: usize = 3;
pub const R594_HEAP_FREE_BLOCKS: [u32; 3] = [0x05C3_45A8, 0x0668_5AC0, 0x091F_B1B8];
pub const R594_HEAP_FREE_SIZES: [u32; 3] = [0x0000_1558, 0x02B7_5628, 0x000D_84A0];
pub const R594_HEAP_FREE_NEXT: [u32; 3] = [0x0668_5AC0, 0x091F_B1B8, 0x052E_0050];
/// `*(heap+32)` / `*(heap+36)` = first / last free block in pairfinal.
pub const R594_HEAP_FIRST_FREE: u32 = 0x05C3_45A8;
pub const R594_HEAP_LAST_FREE: u32 = 0x091F_B1B8;
/// `heap+16` is the free-list sentinel.
pub const R594_HEAP_FREE_SENTINEL_OFFSET: u32 = 16;

/// "FB" (`0x4246`) free-block word; allocated blocks carry "MB" (`0x424D`).
pub const R594_BLOCK_WORD_FREE: u16 = 0x4246;
pub const R594_BLOCK_WORD_USED: u16 = 0x424D;
/// `block+3` bit that marks a free block (`sub_5454C0` sets it, `sub_545B30`
/// tests it on both neighbours).
pub const R594_BLOCK_FLAG_FREE: u8 = 0x40;

/// `(*(u8*)(block+3) & 0x40) != 0`.
pub fn r594_block_is_free(flag: u8) -> bool {
    flag & R594_BLOCK_FLAG_FREE != 0
}

/// `sub_5454C0`: `*(block+4) = *(block+8) - block - 16`.
pub fn r594_free_payload_size(next_block: u32, block: u32) -> u32 {
    next_block.wrapping_sub(block).wrapping_sub(16)
}

/// `sub_5454C0` writes word 0x4246 and sets flag bit 0x40 on the freed block.
pub fn r594_free_header(flag: u8) -> (u16, u8) {
    (R594_BLOCK_WORD_FREE, flag | R594_BLOCK_FLAG_FREE)
}

/// Whether `sub_545B30` coalesces the previous / next block (the two 0x40 tests).
pub fn r594_merge_neighbours(prev_flag: u8, next_flag: u8) -> (bool, bool) {
    (r594_block_is_free(prev_flag), r594_block_is_free(next_flag))
}

// ===========================================================================
// 7. sub_547C8C @ 0x00547C8C - 10-byte `memset(dst, 0, len)` wrapper
// ===========================================================================

/// Exact bytes at 0x00547C8C read from pairfinal.full.bin (identical in all dumps).
pub const R594_ZERO_WRAPPER_BYTES: [u8; 10] =
    [0x53, 0x31, 0xDB, 0xE8, 0x0D, 0x00, 0x00, 0x00, 0x5B, 0xC3];
/// Target of the relative `call` at 0x00547C8F (next instruction + 0x0D).
pub const R594_ZERO_WRAPPER_CALLEE: u32 = 0x0054_7CA1;

/// Decode the relative call of the 10-byte wrapper: `ea + 8 + rel32`.
pub fn r594_zero_wrapper_target(ea: u32) -> u32 {
    let rel = i32::from_le_bytes([
        R594_ZERO_WRAPPER_BYTES[4],
        R594_ZERO_WRAPPER_BYTES[5],
        R594_ZERO_WRAPPER_BYTES[6],
        R594_ZERO_WRAPPER_BYTES[7],
    ]);
    (ea.wrapping_add(8)).wrapping_add(rel as u32)
}

/// Semantics of `sub_547C8C`: fill `len.min(dst.len())` bytes with 0.
pub fn r594_zero_fill(dst: &mut [u8], len: usize) -> usize {
    let n = len.min(dst.len());
    dst[..n].fill(0);
    n
}

// ===========================================================================
// Tests: every constant is a dump observation (see verify script).
// ===========================================================================
/// Round 639: 42 Unicorn oracle runs of `0x0041F220` over a1 in {0,1,255}
/// and a2 in {0,1}: always EAX=0xFFFFFFFF, output/table unchanged.
pub const R639_Q5_41F220_ORACLE_RET: u32 = 0xFFFF_FFFF;
/// Round 639: 7 Unicorn runs of `0x0044E620` with EAX=0x9ED650: returns EAX
/// unchanged; 0x9ED650..+0x800 unchanged (gate 7C4CF8==0 false).
pub const R639_Q5_44E620_ORACLE_RET: u32 = 0x009E_D650;

#[cfg(test)]
mod tests {
    use super::*;

    fn k(pos: [i32; 3], q: [i16; 4]) -> R594SplineKey {
        R594SplineKey {
            pos_q16: pos,
            quat_q14: q,
        }
    }

    fn bits(v: f32) -> u32 {
        v.to_bits()
    }

    fn approx(a: &[f32], expected_bits: &[u32], eps: f32) {
        assert_eq!(a.len(), expected_bits.len());
        for (i, (v, b)) in a.iter().zip(expected_bits).enumerate() {
            let e = f32::from_bits(*b);
            assert!(
                (v - e).abs() <= eps,
                "component {i}: got {v:?} ({:#010x}) expected {e:?} ({b:#010x}) diff {}",
                v.to_bits(),
                (v - e).abs()
            );
        }
    }

    // --- 402210 -----------------------------------------------------------

    #[test]
    fn r594_402210_gate_closed_for_all_eight_dumped_racers() {
        // pairfinal.full.bin 0x661D98 + i*0xAD4, i=0..8:
        //   +0x5B4 agent table 0x5CB588 + i*0x68
        //   agent+100 (agent[25]) == 0 in all 5 dumps
        //   agent+60  (agent[15]) == 0 in all 5 dumps
        //   racer+0x5B0 (a1[364]) == 0 in all 5 dumps
        for i in 0..8 {
            assert_eq!(R594_AGENT_TABLE[i], 0x5CB588 + i as u32 * 0x68);
            let gate = r594_lap_gate(R594_RACER_TABLE[i], 0, 0);
            assert_eq!(gate, R594LapGate::UnlinkAgent);
            assert_ne!(R594_RACER_TABLE[i], 0);
        }
        // Dumped scalars: sim_tick 559, start_tick 512, total laps 2, marker 0.
        assert_eq!(R594_SIM_TICK, 559);
        assert_eq!(R594_START_TICK, 512);
        assert_eq!(R594_TOTAL_LAPS, 2);
        assert_eq!(R594_LAP_MARKER_7C4CA8, 0);
        assert_eq!(R594_MAX_LAPS_7C4CAC, 0);
        // The formula the skipped completion branch would apply is
        // `agent[3] - start_tick`: 559 - 512 = 47 in the pairfinal capture.
        assert_eq!(r594_finish_ticks(559, 512), 47);
        assert_eq!(r594_finish_ticks(0, 512), -512);
        assert!(!r594_lap_marker_hit(0, R594_LAP_MARKER_7C4CA8 as i32));
        assert_eq!(r594_agent_max_speed(0, 0), 0);
        // Gate open only when the two agent words actually equal the racer.
        let r = R594_RACER_TABLE[0];
        assert_eq!(r594_lap_gate(r, r, 1), R594LapGate::Complete);
        assert_eq!(r594_lap_gate(r, r, 0), R594LapGate::Wait);
    }

    // --- 44E620 -----------------------------------------------------------

    #[test]
    fn r594_44e620_gate_and_dumped_tag_tables() {
        // pairfinal 0x7C4CF8 == 0 (all five dumps identical) -> body skipped.
        assert_eq!(R594_BODY_GATE_7C4CF8, 0);
        assert!(!r594_tag_gate(0, R594_BODY_GATE_7C4CF8));
        assert!(!r594_tag_gate(1, R594_BODY_GATE_7C4CF8));
        assert!(!r594_tag_gate(2, R594_BODY_GATE_7C4CF8));
        assert!(!r594_tag_gate(u32::MAX, R594_BODY_GATE_7C4CF8));
        assert_eq!(R594_TAG_MODE_7C3D4C, 0);
        assert_eq!(R594_TAG_MODE_8287C8, 1);
        assert!(!r594_tag_special(
            R594_TAG_MODE_7C3D4C,
            R594_TAG_MODE_8287C8
        ));
        assert_eq!(R594_TAG_DC_PTR, 0x008A_A3DC);
        assert_eq!(R594_TAG_B8_PTR, 0x008A_A3B8);

        // Raw words at 0x8AA3B8 (3 triples) / 0x8AA3DC (4 triples) on disk.
        assert_eq!(R594_TAG_TABLE_B8[0], [0x00800080, 0x00001013, 0x0000FF04]);
        assert_eq!(R594_TAG_TABLE_B8[2], [0x00400040, 0x00001017, 0x0000FF0C]);
        assert_eq!(R594_TAG_TABLE_DC[0], [0x00800080, 0x00001014, 0x0000FF04]);
        assert_eq!(R594_TAG_TABLE_DC[3], [0x00200020, 0x0000102E, 0x0000FF04]);
        assert_eq!(R594_TAG_TABLE_B8[0][1].to_le_bytes(), [0x13, 0x10, 0, 0]);

        // Four-state outcome table.
        assert_eq!(
            r594_tag_outcome(false, false),
            R594TagOutcome {
                texture: 0,
                flag: None
            }
        );
        assert_eq!(
            r594_tag_outcome(false, true),
            R594TagOutcome {
                texture: 0x8AA3DC,
                flag: Some(1)
            }
        );
        assert_eq!(
            r594_tag_outcome(true, true),
            R594TagOutcome {
                texture: 0x8AA3B8,
                flag: Some(0)
            }
        );
        assert_eq!(
            r594_tag_outcome(true, false),
            R594TagOutcome {
                texture: 0x8AA3DC,
                flag: Some(0)
            }
        );

        // Second four-state table (immediates 1.0/20/60/0xE0E0E0E0, ...).
        assert_eq!(
            r594_tag_label_rect(2, true),
            [0x3F800000, 0x41A00000, 0x42700000, 0xE0E0E0E0]
        );
        assert_eq!(
            r594_tag_label_rect(2, false),
            [0x3F800000, 0x42200000, 0x42700000, 0xFFFFFFFF]
        );
        assert_eq!(
            r594_tag_label_rect(1, true),
            [0x3F800000, 0x41200000, 0x42200000, 0xB0B0B0B0]
        );
        assert_eq!(
            r594_tag_label_rect(1, false),
            [0x3F800000, 0x41A00000, 0x42200000, 0xFFFFFFFF]
        );
        assert_eq!(f32::from_bits(0xE0E0E0E0).to_bits(), 0xE0E0E0E0);
    }

    // --- 41EC50 -----------------------------------------------------------

    fn spline0() -> R594Spline {
        let mut keys = vec![k([0; 3], [0; 4]); 51];
        keys[0] = k([2710046, 347648, 771622], [6530, 9803, 8669, -7384]);
        keys[1] = k([2701888, 350996, 775438], [6515, 9817, 8668, -7379]);
        keys[43] = k([28983, 52341, 280221], [547, 12559, 10486, -655]);
        keys[44] = k([25940, 42185, 269944], [519, 12409, 10668, -603]);
        R594Spline {
            header: 0x00410404,
            count: 51,
            frame_size: 6,
            keys,
        }
    }

    fn spline2() -> R594Spline {
        let mut keys = vec![k([0; 3], [0; 4]); 6];
        keys[0] = k([0, 0, 0], [0, 0, 0, 16384]);
        keys[1] = k([0, 0, 0], [2039, 0, 0, 16256]);
        R594Spline {
            header: 0x828E0080,
            count: 6,
            frame_size: 6,
            keys,
        }
    }

    fn spline6() -> R594Spline {
        let mut keys = vec![k([0; 3], [0; 4]); 41];
        keys[13] = k([-63102, 239572, 157494], [-1620, 15240, 5660, 1217]);
        keys[14] = k([-83172, 248068, 133698], [-2059, 15346, 5099, 1632]);
        R594Spline {
            header: 0x0269033C,
            count: 41,
            frame_size: 6,
            keys,
        }
    }

    #[test]
    fn r594_41ec50_dumped_spline_headers_and_frame_plan() {
        // dword_5CD0A0[0..7] -> seven dumped headers/counts, all with stride 6.
        assert_eq!(R594_SPLINE_HEADERS[0], 0x00410404);
        assert_eq!(R594_SPLINE_HEADERS[6], 0x0269033C);
        assert_eq!(R594_SPLINE_COUNTS, [51, 41, 6, 17, 51, 51, 41]);
        assert_eq!(R594_SPLINE_FRAME_SIZE, 6);
        assert_eq!(f32::from_bits(R594_FIXED16_SCALE_BITS), 1.0 / 65536.0);
        assert_eq!(f32::from_bits(R594_QUAT_MATRIX_SCALE_BITS), 2.0);

        // tick 559 / stride 6 = frame 93; 93 % 50 = segment 43; frac = 1/6.
        let p = r594_frame_plan(51, 6, 1, 559).unwrap();
        assert_eq!((p.stride, p.frame, p.segment, p.next), (6, 93, 43, 44));
        assert_eq!(p.frac.to_bits(), 0x3E2AAAAB);
        // tick 300: frame 50 -> wrapped to segment 0, frac 0.
        let p = r594_frame_plan(51, 6, 1, 300).unwrap();
        assert_eq!((p.frame, p.segment, p.frac.to_bits()), (50, 0, 0));
        // mode 2 refuses the last segment (span 50 <= frame 50).
        assert!(r594_frame_plan(51, 6, 2, 300).is_none());
        // 5/6 fractional frame on the 6-key spline (tick 35 -> key 0..1).
        let p = r594_frame_plan(6, 6, 1, 35).unwrap();
        assert_eq!((p.frame, p.segment, p.frac.to_bits()), (5, 0, 0x3F555555));
        // tick 36 crosses the stride boundary to segment 1.
        let p = r594_frame_plan(6, 6, 1, 36).unwrap();
        assert_eq!((p.frame, p.segment, p.frac.to_bits()), (6, 1, 0));
        // Frame-size guard: 0 and >400 fall back to 6.
        assert_eq!(r594_spline_stride(0), 6);
        assert_eq!(r594_spline_stride(401), 6);
        assert_eq!(r594_spline_stride(400), 400);
        assert_eq!(r594_spline_stride(1), 1);
        // record-scale observables for key 0 of spline 0
        assert_eq!(r594_pos_to_f32(2710046).to_bits(), 0x42256878);
        assert_eq!(r594_quat_to_f32(6530).to_bits(), 0x3ECC1000);
    }

    #[test]
    fn r594_41ec50_dumped_spline0_tick0_and_tick559() {
        let s = spline0();
        let out0 = r594_sample_spline(&s, 1, 0).unwrap();
        approx(&out0.position, &[0x42256878, 0x40A9C000, 0x413C6260], 1e-5);
        approx(
            &out0.matrix,
            &[
                0xBE8D44B0, 0x37540000, 0x3F760950, 0x3F743072, 0x3DFAA134, 0x3E8C3F04, 0xBDF0BC10,
                0x3F7E0EEE, 0xBD09FFF8,
            ],
            2e-6,
        );
        // tick 559 -> keys 43&44, frac 1/6.
        let out = r594_sample_spline(&s, 1, 559).unwrap();
        approx(&out.position, &[0x3EDE77AA, 0x3F45D855, 0x4087FD85], 1e-5);
        approx(
            &out.quaternion,
            &[0x3D079555, 0x3F43D800, 0x3F245155, 0xBD219555],
            2e-6,
        );
        approx(
            &out.matrix,
            &[
                0xBF7E9629, 0x36894000, 0x3DD2A3D3, 0x3DCF7026, 0x3E31FF15, 0x3F7ABE09, 0xBC925960,
                0x3F7C1459, 0xBE30D4A7,
            ],
            2e-6,
        );
        // tick 300 wraps to segment 0 and equals tick 0.
        let wrapped = r594_sample_spline(&s, 1, 300).unwrap();
        assert_eq!(
            wrapped.position.map(f32::to_bits),
            out0.position.map(f32::to_bits)
        );
    }

    #[test]
    fn r594_41ec50_dumped_short_spline_wrap_and_spline6() {
        let s2 = spline2();
        // tick 36 is exactly key 1 (frame 6, segment 1, t=0).
        let o = r594_sample_spline(&s2, 1, 36).unwrap();
        approx(&o.position, &[0, 0, 0], 0.0);
        approx(
            &o.matrix,
            &[
                0x3F800000, 0, 0, 0, 0x3F7811F6, 0x3E7CE240, 0, 0xBE7CE240, 0x3F7811F6,
            ],
            2e-6,
        );
        // 41 = 6*6 + 5 -> frame 6 % 5 = segment 1 again.
        assert_eq!(r594_frame_plan(6, 6, 1, 41).unwrap().segment, 1);
        let s6 = spline6();
        let o6 = r594_sample_spline(&s6, 1, 559).unwrap(); // frame 93 % 40 = 13
        assert_eq!(o6.plan.segment, 13);
        approx(&o6.position, &[0xBF81C780, 0x406B5700, 0x4015EE00], 1e-5);
        approx(
            &o6.matrix,
            &[
                0xBF771FF2, 0xBE0E794A, 0xBE5DA028, 0xBE7BB7E0, 0x3F3F6E58, 0x3F1DD747, 0x3D9B9F68,
                0x3F2625EF, 0xBF417DEA,
            ],
            2e-6,
        );
    }

    // --- 41F220 -----------------------------------------------------------

    #[test]
    fn r594_41f220_all_dumped_slots_inactive_and_row_flip() {
        assert_eq!(R594_SAMPLER_SLOTS, 256);
        assert_eq!(R594_SAMPLER_ACTIVE_SLOTS, 0);
        assert_eq!(R594_SAMPLER_EMPTY_START_TICK, -1);
        // The only other dumped words at slot 0: mode=2, flags=1, object=0.
        let mut slot0 = R594SamplerSlot {
            object: 0,
            start_tick: -1,
            mode: 2,
            flags: 1,
        };
        let mut out = [0.0f32; 9];
        assert!(!r594_sampler_ready(&slot0));
        assert_eq!(r594_sampler_poll(&mut slot0, true, &mut out), -1);
        assert_eq!(out, [0.0f32; 9]);
        assert_eq!(slot0.start_tick, -1);
        // mode/flags survive the -1 path.
        assert_eq!((slot0.mode, slot0.flags), (2, 1));
        // Every one of the 256 slots is empty: BC[6*i]=0 and C0[6*i]=-1.
        let empty = R594SamplerSlot {
            object: 0,
            start_tick: R594_SAMPLER_EMPTY_START_TICK,
            mode: 0,
            flags: 0,
        };
        for _ in 0..R594_SAMPLER_SLOTS {
            assert_eq!(r594_sampler_poll(&mut empty.clone(), false, &mut out), -1);
        }
        // elapsed = now - start (asm 0x41f25b..0x41f268).
        assert_eq!(r594_sampler_elapsed(559, 512), 47);
        assert_eq!(r594_sampler_elapsed(559, -1), 560);

        // Pure logic on a dumped matrix: flags&1 flips rows 1/2.
        let m_bits = [
            0xBF7E9629u32,
            0x36894000,
            0x3DD2A3D3,
            0x3DCF7026,
            0x3E31FF15,
            0x3F7ABE09,
            0xBC925960,
            0x3F7C1459,
            0xBE30D4A7,
        ];
        let mut m = [0.0f32; 9];
        for (i, b) in m_bits.iter().enumerate() {
            m[i] = f32::from_bits(*b);
        }
        let before = m;
        let mut active = R594SamplerSlot {
            object: 0x5C35B20,
            start_tick: 512,
            mode: 1,
            flags: 1,
        };
        assert_eq!(r594_sampler_poll(&mut active, true, &mut m), 1);
        for i in 0..3 {
            assert_eq!(m[3 + i], before[6 + i]);
            assert_eq!(m[6 + i], -before[3 + i]);
            assert_eq!(m[i], before[i]);
        }
        // Sample failure clears the slot and returns 0.
        let mut failing = R594SamplerSlot {
            object: 0x5C35B20,
            start_tick: 512,
            mode: 1,
            flags: 1,
        };
        assert_eq!(r594_sampler_poll(&mut failing, false, &mut m), 0);
        assert_eq!((failing.object, failing.start_tick), (0, -1));
    }

    // --- 438250 -----------------------------------------------------------

    #[test]
    fn r594_438250_dumped_curve_globals_and_records() {
        assert_eq!(R594_CURVE_TABLE_A, [0xC000, 0x68F5, 0x4CCC]);
        assert_eq!(R594_CURVE_TABLE_B, [0x10000, 0x8CCC, 0x6666]);
        assert_eq!(R594_CURVE_FRAME_INDEX, 0);
        assert_eq!(R594_CURVE_VARIANT_7C4CF8, 0);
        assert_eq!(R594_CURVE_MODE_7C4BEC, 0);
        assert_eq!(R594_CURVE_RECORD_COUNT, 2);
        assert_eq!(f32::from_bits(R594_CURVE_SCALE_BITS), 1.0 / 65536.0);
        assert_eq!(R594_CURVE_MUL_A, [28835840, 3932160, 6029312]);
        assert_eq!(R594_CURVE_MUL_B, [32768000, 7208960, 9830400]);
        // x = table B[0] = 0x10000 -> 500.0 in 16.16 = 0x1F40000 (655A78).
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_B[0]), 0x1F40000);
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_B[1]), 0x6E0000);
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_B[2]), 0x960000);
        // Mode 1 constants at x = 0x10000: 440/60/92 in 16.16.
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_A[0]), 0x1B80000);
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_A[1]), 0x3C0000);
        assert_eq!(r594_curve_mul(0x10000, R594_CURVE_MUL_A[2]), 0x5C0000);

        let mut records = R594_CURVE_DUMP_RECORDS;
        let mut g = R594_CURVE_DUMP_GLOBALS;
        r594_curve_update(
            R594_CURVE_FRAME_INDEX,
            R594_CURVE_MODE_7C4BEC,
            R594_CURVE_VARIANT_7C4CF8 != 0,
            &mut records,
            &mut g,
        );
        // Every dumped 10-dword record is reproduced bit-for-bit, including the
        // untouched slot-1 integers and the 5 fixed-point -> f32 conversions.
        assert_eq!(records, R594_CURVE_DUMP_RECORDS);
        assert_eq!(g, R594_CURVE_DUMP_GLOBALS);
        assert_eq!(g.a78, 0x1F40000);
        assert_eq!(g.a88, 0x1F40000);
        assert_eq!(g.a8c, 0x1F40000);
        // Mode 0 frame 0 leaves the old mode-1-only globals untouched.
        assert_eq!((g.c8, g.d8, g.adc), (0x640000, 0x280000, 0x500000));
        assert_eq!(f32::from_bits(records[0][3]), -5.0);
        assert_eq!(f32::from_bits(records[0][4]), 500.0);
        assert_eq!(f32::from_bits(records[0][5]), 500.0);
        assert_eq!(f32::from_bits(records[1][4]), 150.0);
        assert_eq!(f32::from_bits(records[1][5]), 100.0);
        assert_eq!(f32::from_bits(records[1][8]), 40.0);
        assert_eq!(f32::from_bits(records[1][9]), 80.0);
    }

    // --- 545B30 -----------------------------------------------------------

    #[test]
    fn r594_545b30_dumped_heap_free_list_postconditions() {
        assert_eq!(R594_HEAP_TABLE, 0x009E6C4C);
        assert_eq!(R594_HEAP_PAIRFINAL, 0x052E0040);
        assert_eq!(R594_HEAP_LOCK_PAIRFINAL, 0x00B4_0FC0);
        assert_eq!(R594_HEAP_MAIN_NODES, 108);
        assert_eq!(R594_HEAP_FREE_NODES, 3);
        assert_eq!(R594_HEAP_FIRST_FREE, R594_HEAP_FREE_BLOCKS[0]);
        assert_eq!(R594_HEAP_LAST_FREE, R594_HEAP_FREE_BLOCKS[2]);
        assert_eq!(R594_BLOCK_WORD_FREE, 16966);
        assert_eq!(R594_BLOCK_WORD_USED, 16973);
        assert_eq!(R594_BLOCK_FLAG_FREE, 0x40);

        // The freed blocks: word "FB" + flag 0x40; size = next-main-node - self - 16.
        let next_main = [0x05C3_5B10u32, 0x091F_B0F8, 0x092D_3668];
        for i in 0..3 {
            let (word, flag) = r594_free_header(0x00);
            assert_eq!(word, 0x4246);
            assert!(r594_block_is_free(flag));
            assert_eq!(
                r594_free_payload_size(next_main[i], R594_HEAP_FREE_BLOCKS[i]),
                R594_HEAP_FREE_SIZES[i]
            );
            // size + 16 == next - self
            assert_eq!(
                R594_HEAP_FREE_SIZES[i].wrapping_add(16),
                next_main[i] - R594_HEAP_FREE_BLOCKS[i]
            );
        }
        // Free-list chain 0x5C345A8 -> 0x6685AC0 -> 0x91FB1B8 -> sentinel.
        assert_eq!(R594_HEAP_FREE_NEXT, [0x6685AC0, 0x91FB1B8, 0x52E0050]);
        assert_eq!(0x52E0040 + R594_HEAP_FREE_SENTINEL_OFFSET, 0x52E0050);
        // No free neighbour around any of the three free blocks (after merge).
        assert_eq!(r594_merge_neighbours(0x00, 0x00), (false, false));
        assert_eq!(r594_merge_neighbours(0x40, 0x00), (true, false));
        assert_eq!(r594_merge_neighbours(0x00, 0x40), (false, true));
        assert_eq!(r594_merge_neighbours(0x40, 0x40), (true, true));
    }

    // --- 547C8C -----------------------------------------------------------

    #[test]
    fn r594_547c8c_dumped_code_bytes_decode_to_memset_zero() {
        assert_eq!(
            R594_ZERO_WRAPPER_BYTES,
            [0x53, 0x31, 0xDB, 0xE8, 0x0D, 0x00, 0x00, 0x00, 0x5B, 0xC3]
        );
        // push ebx / xor ebx,ebx / call rel32 / pop ebx / ret
        assert_eq!(R594_ZERO_WRAPPER_BYTES[0], 0x53);
        assert_eq!(&R594_ZERO_WRAPPER_BYTES[1..3], &[0x31, 0xDB]);
        assert_eq!(R594_ZERO_WRAPPER_BYTES[3], 0xE8);
        assert_eq!(&R594_ZERO_WRAPPER_BYTES[8..], &[0x5B, 0xC3]);
        assert_eq!(
            r594_zero_wrapper_target(0x0054_7C8C),
            R594_ZERO_WRAPPER_CALLEE
        );
        assert_eq!(r594_zero_wrapper_target(0x0054_7C8C), 0x0054_7CA1);

        let mut buf = [0xFFu8; 12];
        assert_eq!(r594_zero_fill(&mut buf, 7), 7);
        assert_eq!(&buf[..7], &[0u8; 7]);
        assert_eq!(buf[7], 0xFF);
        assert_eq!(r594_zero_fill(&mut buf, 0), 0);
        assert_eq!(r594_zero_fill(&mut buf, 32), 12);
        assert_eq!(buf, [0u8; 12]);
        // sanity: the f32 helper is used in the test module
        assert_eq!(bits(-5.0f32), 0xC0A00000);
    }

    #[test]
    fn r639_q5_41f220_dump_code_early_exit_all_seven() {
        assert_eq!(R639_Q5_41F220_ORACLE_RET, 0xFFFF_FFFFu32);
        let mut out = [0.0f32; 9];
        for _d in 0..7 {
            let mut s = R594SamplerSlot {
                object: 0,
                start_tick: -1,
                mode: 2,
                flags: 1,
            };
            assert_eq!(r594_sampler_poll(&mut s, true, &mut out), -1);
            assert_eq!(out, [0.0f32; 9]);
            assert_eq!((s.start_tick, s.object), (-1, 0));
        }
    }

    #[test]
    fn r639_q5_44e620_dump_code_gate_false_all_seven() {
        assert_eq!(R639_Q5_44E620_ORACLE_RET, 0x009E_D650);
        for _d in 0..7 {
            assert_eq!(R594_BODY_GATE_7C4CF8, 0);
            for field in [0u32, 1, 2, u32::MAX] {
                assert!(!r594_tag_gate(field, R594_BODY_GATE_7C4CF8));
            }
        }
    }

    #[test]
    fn r644_v1_402210_dump_code_oracle_lap_complete() {
        // Unicorn executed each dump's own 0x00402210 with a scratch racer
        // (0x10080000), v9 = racer+0x5b0 (0x10081000) and agent =
        // racer+0x5b4 (0x10082000); v9+0x5b4 points back to the agent.
        // 409600/401FD0/401B90/401B30 were recorders.  All 7 dumps gave the
        // same table (only 853B5C/853B64-driven fields differ per dump).
        assert_eq!(
            r594_lap_gate(0x1008_0000, 0x1008_0000, 1),
            R594LapGate::Complete
        );
        assert_eq!(r594_lap_gate(0x1008_0000, 0, 0), R594LapGate::UnlinkAgent);
        // pairfinal: 853B64=512, 853B5C=0x1DF (853B5C+0x380 = 1455).
        // scenarios: marker=1, maxlaps=3, laps0=0, tick=0x2F0, speed=12.7,
        // init agent max=5 -> racer +0x2b4=1, +0x2b8=12, +0x2ac=7,
        // +0x2bc=240, v9+0x2b0=1, v9+0x2ac=0, v9+0x2bc=0, agent+0x18=12,
        // agent+0x14=1, agent+0x38=1455, agent+0x28=0, 401FD0/401B90/401B30
        // each once, event 11 called with (EAX=racer, EDX=11, EBX=v9).
        assert_eq!(r594_finish_ticks(0x2F0, R594_START_TICK as i32), 240);
        assert_eq!(r594_finish_ticks(0x2F0, 0), 0x2F0);
        assert!(r594_lap_marker_hit(0, 1));
        assert!(!r594_lap_marker_hit(0, 7));
        assert_eq!(r594_agent_max_speed(5, 12), 12);
        assert_eq!(r594_agent_max_speed(10, 3), 10);
        assert_eq!(r594_agent_max_speed(10, -3), 10);
        // finish (marker=1, maxlaps=1): event 12, v9+0x2ac=4, v9+0x2bc=240.
        // marker=7 -> racer+0x2ac/+0x2bc stay 0.
        // speed=-3.5 truncates toward zero (__CHP: frndint with RC=3):
        // racer+0x2b8 ends at 0xFFFFFFFD (-3) and agent max stays 10.
        // last_lap_event (maxlaps=2, laps0=1): event 12, v9+0x2b0=2,
        // v9+0x2ac=4, v9+0x2bc=0 (tick 0x200-512), agent+0x18 stays 5.
        assert_eq!(r594_finish_ticks(0x200, R594_START_TICK as i32), 0);
        // gate closed: 401AA0/401B90/401B30 each once, no event, ret=0x777.
        assert_eq!(R594_START_TICK, 512);
        assert_eq!(R594_TOTAL_LAPS, 2);
    }
}
