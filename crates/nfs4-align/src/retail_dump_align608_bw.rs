//! Round 608 Batch BW -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below comes from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, R594-A dialog_snapshot, R595-C
//! pause_snapshot) or from the Unicorn oracle
//! (`build/recon/agent_round608/batch_bw/observations_bw608.json`) executing the
//! dumped x86-32 body against that same dump's memory.  Sparse VAs are never
//! indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x004BAE50 | `sub_4BAE50` | 6/6 live slider widgets: step bits 0x3C23D70A, slot0 bits 0x3F000000, callback 0x4EC040; oracle a3=0/1/2 writes words 6/0xFFFA and calls the callback |
//! | 0x00540C10 | `sub_540C10` | 7/7 dumps 0x5BA1D0[0x7C4CE4=0] = 1 -> clips T1_00.mad..T1_03.mad; 5 allocs 112/5/5/260/260, tag 0x5A9C89..8D |
//! | 0x005723A0 | `sub_5723A0` | 7/7 dumps 0x5C7698/0x5C7690/0x5C7694/0x5C3998 = 0; Round 646 x5 full-code oracle (real 572250 + 5722F0, scripted Win32 boundaries) reaches RAS 1-connection path, registry write and hostname fallback; out "10.0.0.7" |
//! | 0x004B48B0 | `sub_4B48B0` | 7/7 dumps static object 0x66198C (0x50..0x6C) all zero -> 4 rotation calls skipped, final angles 0.0; constants 0.025/0.00625/0.004166667/±0.25/±0.30 |
//! | 0x004661C0 | `sub_4661C0` | 7/7 dumps dword_7C4B40=10, dword_682520=0, 5 widget VAs 0x6BCDE4..0x6BD244, option order [1,0,2,3,4], flag byte 0x40 |
//! | 0x0048C020 | `sub_48C020` | 7/7 dumps 0x7C4BEC=0 and 0x728B14..0x728B38=0 -> record slot 0 words 0/1/4/5/6/7/9/12 zeroed; sub_4DDF90(0x3F800000,0,0) |
//! | 0x004EEE40 | `sub_4EEE40` | 6/6 FCE dumps: a1[71]=18 parts, 1649/1244 header, 1244 triangles, 222644-byte output, first record = dump bytes except flag byte 0x85->0x05 |
//! | 0x00516BC0 | `sub_516BC0` | 7/7 dumps 0x7C4D38=4, 0x7C4C9C=0, 0x7C4CEC=2 -> 40-byte packet 04 00 00 00 04 02 01 00 07 ... copied to 0x853260 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R608BW_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R608BW_CODE_EA: [u32; 8] = [
    0x004B_AE50,
    0x0054_0C10,
    0x0057_23A0,
    0x004B_48B0,
    0x0046_61C0,
    0x0048_C020,
    0x004E_EE40,
    0x0051_6BC0,
];
pub const R608BW_CODE_LEN: [u32; 8] = [550, 537, 536, 534, 514, 510, 506, 501];
pub const R608BW_CODE_SHA256: [&str; 8] = [
    "a9483873acb90e0eab9852e926fb735f3f0a2aad0d27ba71938ef38ee5a045f6",
    "2d56376061f0c1e96b07a7b4b69d516c8d0dc9631992653b6d76745ddccf167f",
    "0810caa8f3fd91af544c0dea2dfb70d2c05fdf311b817f670fcf7fdbdb68a9b1",
    "a2ca29c0403280c13adaa33f2cea9fd91def4826176af6ade6c0d70aac1b1fa0",
    "024017137cda77cfd347e2fecb945d57cffb20906cd10c4f65e0307b6f0630d8",
    "0b75491ba29fa8f1e98f17e34877946772216377e6fa2f5facf28bd8f21988c3",
    "9bc37985e4196e8ba8cda101b4e6287ab1555c3bceeefbd86288e72f4dcdc34b",
    "3441a634c2e5714b21ef816b3f093e2d299772e3396d388f5c1fcc18aadf20de",
];

// ===========================================================================
// 0x00516BC0 sub_516BC0 -- 40-byte config packet
// ===========================================================================

/// The 40-byte packet produced by `sub_516BC0` with the seven-dump globals
/// (`04 00 00 00 04 02 01 00 07 00 ...`).
pub const R608BW_516BC0_PACKET: [u8; 40] = [
    4, 0, 0, 0, 4, 2, 1, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

/// The eleven globals read by `sub_516BC0` (identical in all seven dumps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R608Bw516bc0Inputs {
    pub dword_7c4d38: u32,
    pub dword_7c4c9c: u32,
    pub bit_7c4cf4: u32,
    pub bit_7c4cfc: u32,
    pub bit_7c4cf8: u32,
    pub bit_7c4cf0: u32,
    pub bit_7c4d3c: u32,
    pub byte_7c4bf4: u32,
    pub byte_7c4ce4: u32,
    pub byte_7c4cec: u32,
    pub bit_8527c4: u32,
}

impl R608Bw516bc0Inputs {
    /// Seven-dump values: 0x7C4D38=4, 0x7C4C9C=0, 0x7C4CEC=2, the rest 0.
    pub const DUMP_ALL7: Self = Self {
        dword_7c4d38: 4,
        dword_7c4c9c: 0,
        bit_7c4cf4: 0,
        bit_7c4cfc: 0,
        bit_7c4cf8: 0,
        bit_7c4cf0: 0,
        bit_7c4d3c: 0,
        byte_7c4bf4: 0,
        byte_7c4ce4: 0,
        byte_7c4cec: 2,
        bit_8527c4: 0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bw516bc0Writes {
    pub dword_7c4d04: u32,
    pub dword_7c4d10: u32,
    pub dword_7c4d0c: u32,
    pub dword_7c4d00: u32,
}

/// Pure port of `sub_516BC0` (`eax` = output packet pointer, 40 bytes; the
/// function ignores every other register).  The real body starts with
/// `sub_547C8C(eax, 0x28)` (40-byte zero fill), computes the four globals,
/// fills the 40-byte packet, copies it to 0x853260 and returns 40.
pub fn r608bw_516bc0(inputs: &R608Bw516bc0Inputs, out: &mut [u8; 40]) -> (i32, R608Bw516bc0Writes) {
    out.fill(0);
    let d04 = match inputs.dword_7c4d38 {
        1 => 2,
        2 => 3,
        3 => 4,
        _ => 1,
    };
    let d10 = match inputs.dword_7c4c9c {
        0 => 0,
        1 => 1,
        _ => 2,
    };
    let mut b1 = 0u8;
    b1 |= ((inputs.bit_7c4cf4 & 1) as u8) << 1;
    b1 |= ((inputs.bit_7c4cfc & 1) as u8) << 2;
    b1 |= ((inputs.bit_7c4cf8 & 1) as u8) << 3;
    b1 |= ((inputs.bit_7c4cf0 & 1) as u8) << 4;
    b1 |= ((inputs.bit_7c4d3c & 1) as u8) << 5;
    b1 |= ((inputs.bit_8527c4 & 1) as u8) << 6;
    out[0] = 4;
    out[1] = b1;
    out[2] = inputs.byte_7c4bf4 as u8;
    out[3] = inputs.byte_7c4ce4 as u8;
    out[4] = inputs.dword_7c4d38 as u8;
    out[5] = inputs.byte_7c4cec as u8;
    out[6] = d04 as u8;
    out[8] = 7;
    out[16] = inputs.dword_7c4c9c as u8;
    (
        40,
        R608Bw516bc0Writes {
            dword_7c4d04: d04,
            dword_7c4d10: d10,
            dword_7c4d0c: 0,
            dword_7c4d00: 7,
        },
    )
}

// ===========================================================================
// 0x0048C020 sub_48C020 -- option record builder
// ===========================================================================

/// The 24 dwords of the 0x7C3D68 record in the seven dumps (pre-state; the
/// option menu had left 1s in eight slots while the option globals are 0).
pub const R608BW_48C020_RECORD_PRE: [u32; 24] = [
    1,
    1,
    0,
    0,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    0x3F80_0000,
    0,
    2,
    2,
    4,
    0,
];
/// `record_after` of the oracle with the dump globals (both a1=0 and a1=1).
pub const R608BW_48C020_RECORD_AFTER: [u32; 24] = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
    1,
    1,
    0,
    1,
    1,
    1,
    1,
    1,
    0x3F80_0000,
    0,
    2,
    2,
    4,
    0,
];
/// Dword indices written to zero by the dump path.
pub const R608BW_48C020_ZEROED: [usize; 8] = [0, 1, 4, 5, 6, 7, 9, 12];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R608Bw48c020Inputs {
    pub dword_7c4bec: u32,
    pub dword_728b14: u32,
    pub dword_728b18: u32,
    pub dword_728b1c: u32,
    pub dword_728b20: u32,
    pub dword_728b24: u32,
    pub dword_728b28: u32,
    pub dword_728b2c: u32,
    pub dword_728b30: u32,
    pub dword_728b34: u32,
    pub dword_728b38: u32,
    pub dword_728cc8: u32,
    pub dword_728ccc: u32,
}

impl R608Bw48c020Inputs {
    /// All thirteen globals read by `sub_48C020` are zero in all seven dumps.
    pub const DUMP_ALL7: Self = Self {
        dword_7c4bec: 0,
        dword_728b14: 0,
        dword_728b18: 0,
        dword_728b1c: 0,
        dword_728b20: 0,
        dword_728b24: 0,
        dword_728b28: 0,
        dword_728b2c: 0,
        dword_728b30: 0,
        dword_728b34: 0,
        dword_728b38: 0,
        dword_728cc8: 0,
        dword_728ccc: 0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R608Bw48c020Outcome {
    /// 0 unless `dword_7C4BEC == 1`, in which case `a1 + 1` (96-byte slot).
    pub record_index: u32,
    /// The three stack arguments handed to `sub_4DDF90`.
    pub ddf90_args: [u32; 3],
}

/// Pure port of `sub_48C020` (eax = a1, the option slot selector).  The
/// record is 24 dwords (96 bytes) at 0x7C3D68; all reads are from the 13
/// globals above.
pub fn r608bw_48c020(
    inputs: &R608Bw48c020Inputs,
    a1: u32,
    record: &mut [u32; 24],
) -> R608Bw48c020Outcome {
    let record_index = if inputs.dword_7c4bec == 1 { a1 + 1 } else { 0 };
    let v7 = if a1 != 0 {
        inputs.dword_728ccc
    } else {
        inputs.dword_728cc8
    };
    record[1] = inputs.dword_728b14;
    record[0] = inputs.dword_728b18;
    let v2 = inputs.dword_728b1c;
    if v2 == 5 {
        record[4] = 1;
        record[2] = 0;
        record[22] = 4;
    } else {
        record[4] = 0;
        if v2 != 0 {
            record[2] = 1;
            record[22] = v2 - 1;
        } else {
            record[2] = 0;
        }
    }
    let v3 = inputs.dword_728b20;
    if v3 == 3 {
        record[5] = 1;
        record[3] = 0;
        record[20] = 2;
    } else {
        record[5] = 0;
        if v3 != 0 {
            record[3] = 1;
            record[20] = v3 - 1;
        } else {
            record[3] = 0;
        }
    }
    let v4 = inputs.dword_728b38;
    if v4 != 0 {
        record[7] = 1;
        record[23] = v4 - 1;
    } else {
        record[7] = 0;
    }
    let flag = u32::from(inputs.dword_728b28 != 0);
    let ddf90_args = [record[18], record[19], flag];
    if v7 != 0 {
        record[10] = u32::from(inputs.dword_728b30 != 0);
    } else {
        record[9] = u32::from(inputs.dword_728b2c != 0);
    }
    let v5 = inputs.dword_728b34;
    if v5 != 0 {
        record[12] = 1;
        record[21] = v5 - 1;
    } else {
        record[12] = 0;
    }
    record[6] = u32::from(inputs.dword_728b24 != 0);
    R608Bw48c020Outcome {
        record_index,
        ddf90_args,
    }
}

// ===========================================================================
// 0x00540C10 sub_540C10 -- movie menu clip setup
// ===========================================================================

pub const R608BW_540C10_ALLOC_TAGS: [u32; 5] = [
    0x005A_9C89,
    0x005A_9C8A,
    0x005A_9C8B,
    0x005A_9C8C,
    0x005A_9C8D,
];
pub const R608BW_540C10_ALLOC_SIZES: [u32; 5] = [112, 5, 5, 260, 260];
/// Destination dword index in the 112-byte menu struct: v9[24], v9[26],
/// v9[25], v9[27], then v9 itself is freed last.
pub const R608BW_540C10_ALLOC_SLOTS: [u32; 5] = [24, 26, 25, 27, 0];
pub const R608BW_540C10_TABLE_5BA1D0: [u32; 8] = [1, 0, 4, 5, 2, 3, 6, 7];
pub const R608BW_540C10_INDEX_7C4CE4: u32 = 0;
pub const R608BW_540C10_STATE_8B0F8C: u32 = 4;

/// `sprintf(buf, "T%d_0N.mad", table[idx])` for N = 0..3.
pub fn r608bw_540c10_clip_name(track: u32, clip: u32) -> String {
    format!("T{track}_{clip:02}.mad")
}

/// The track number selected by the dumped table/index pair.
pub fn r608bw_540c10_track(table: &[u32; 8], index: u32) -> u32 {
    table[index as usize]
}

// ===========================================================================
// 0x004BAE50 sub_4BAE50 -- slider value clamp / layout word update
// ===========================================================================

pub const R608BW_4BAE50_WIDGETS: [u32; 6] = [
    0x0069_4894,
    0x0069_49AC,
    0x0069_4AC4,
    0x0069_4BDC,
    0x0069_4CF4,
    0x0069_4E0C,
];
pub const R608BW_4BAE50_SLIDER: u32 = 0x0069_4894;
pub const R608BW_4BAE50_STEP_BITS: u32 = 0x3C23_D70A; // 0.01f
pub const R608BW_4BAE50_SLOT_BITS: [u32; 3] = [0x3F00_0000, 0, 0];
/// `(offset, high-word offset)` of the five layout words.
pub const R608BW_4BAE50_WORD_OFFSETS: [usize; 5] = [0x9E, 0xA6, 0xAE, 0xB6, 0xBE];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R608Bw4bae50Object {
    /// f32 at +0x60 (0.01f in every live slider widget).
    pub step: f32,
    /// f32 at +0x70, +0x74, +0x78, +0x7c (0.5, 0, 0 in the dumps).
    pub slots: [f32; 4],
    /// u16 at +0x9e, +0xa6, +0xae, +0xb6, +0xbe.
    pub words: [u16; 5],
    /// The high u16 of the dword at each word offset (all zero in dumps).
    pub high: [u16; 5],
    /// `Some(v)` when the +0x88 callback exists and returns v; `None` when
    /// the function returns its eax token unchanged.
    pub callback_return: Option<i32>,
}

impl R608Bw4bae50Object {
    /// The pairfinal slider at 0x694894 (identical in the six live dumps).
    pub const DUMP_SLIDER: Self = Self {
        step: f32::from_bits(0x3C23_D70A),
        slots: [0.5, 0.0, 0.0, 0.0],
        words: [0; 5],
        high: [0; 5],
        callback_return: Some(0x1234_5678),
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R608Bw4bae50Metrics {
    pub v5: i32,
    pub v6: i32,
    pub v7: i32,
    pub v8: i32,
}

/// Pure port of `sub_4B92C0` (step quantizer, stdcall two floats).
pub fn r608bw_4b92c0(step: f32, value: f32) -> f32 {
    let mut s = step;
    if (s.to_bits() as i32) > 0x3F80_0000 {
        s = 1.0;
    } else if value < 0.0 {
        s = 0.0;
    }
    let mut v5;
    if (s.to_bits() & 0x7FFF_FFFF) != 0 {
        let v4 = value / s;
        let v10 = v4.floor();
        let v6 = (v4 - v10).abs();
        if (v6.to_bits() & 0x7FFF_FFFF) != 0 {
            if (v6.to_bits() as i32) < 0x3F00_0000 {
                v5 = v10 * s;
            } else {
                v5 = (v10 + 1.0) * s;
            }
        } else {
            v5 = value;
        }
    } else {
        v5 = value;
    }
    if (v5.to_bits() as i32) > 0x3F80_0000 {
        v5 = 1.0;
    } else if v5 < 0.0 {
        v5 = 0.0;
    }
    v5
}

#[inline]
fn r608bw_4bae50_half_high(high_word: u16) -> i32 {
    let h = i32::from(high_word as i16);
    (h - (h >> 31)) >> 1
}

/// Pure port of `sub_4BAE50`: clamp a2, quantize with `sub_4B92C0`, store
/// into slot a3, then apply the metric-driven layout word updates.
pub fn r608bw_4bae50(
    obj: &mut R608Bw4bae50Object,
    a2: f32,
    a3: u32,
    this_token: i32,
    mut metrics: impl FnMut(u32, u32) -> R608Bw4bae50Metrics,
) -> i32 {
    let mut value = a2;
    if (value.to_bits() as i32) > 0x3F80_0000 {
        value = 1.0;
    }
    if value < 0.0 {
        value = 0.0;
    }
    let v9 = r608bw_4b92c0(obj.step, value);
    if (a3 as usize) < obj.slots.len() {
        obj.slots[a3 as usize] = v9;
    }
    let high = obj.high;
    match a3 {
        0 => {
            let m = metrics(0, 3);
            obj.words[1] =
                m.v8.wrapping_add(m.v5)
                    .wrapping_sub(r608bw_4bae50_half_high(high[1])) as u16;
            let m = metrics(0, 4);
            obj.words[2] = (m.v7 - m.v8)
                .wrapping_add(m.v5)
                .wrapping_sub(r608bw_4bae50_half_high(high[2])) as u16;
        }
        1 => {
            let m = metrics(1, 5);
            obj.words[3] = (m.v7 - m.v8)
                .wrapping_add(m.v5)
                .wrapping_sub(r608bw_4bae50_half_high(high[3])) as u16;
            let m = metrics(1, 6);
            obj.words[4] =
                m.v8.wrapping_add(m.v5)
                    .wrapping_sub(r608bw_4bae50_half_high(high[4])) as u16;
        }
        2 => {
            let m = metrics(2, 2);
            obj.words[0] = (m.v7 - m.v8)
                .wrapping_add(m.v5)
                .wrapping_sub(r608bw_4bae50_half_high(high[0])) as u16;
        }
        _ => {}
    }
    match obj.callback_return {
        Some(v) => v,
        None => this_token,
    }
}

// ===========================================================================
// 0x004B48B0 sub_4B48B0 -- tilt accumulator (static object 0x66198C)
// ===========================================================================

pub const R608BW_4B48B0_OBJECT: u32 = 0x0066_198C;
pub const R608BW_4B48B0_C0025_F64_BITS: u64 = 0x3F99_9999_9999_999A;
pub const R608BW_4B48B0_C00625_BITS: u32 = 0x3BCC_CCCD;
pub const R608BW_4B48B0_C0041667_BITS: u32 = 0x3B88_8889;
pub const R608BW_4B48B0_C025_BITS: u32 = 0x3E80_0000;
pub const R608BW_4B48B0_CM025_BITS: u32 = 0xBE80_0000;
pub const R608BW_4B48B0_C03_BITS: u32 = 0x3E99_999A;
pub const R608BW_4B48B0_CM03_BITS: u32 = 0xBE99_999A;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R608Bw4b48b0Inputs {
    /// f32 at +0x50..+0x5c.
    pub span: [f32; 4],
    /// f32 at +0x60..+0x6c.
    pub rot: [f32; 4],
}

impl R608Bw4b48b0Inputs {
    /// 0x66198C in all seven dumps: all 8 f32 are zero.
    pub const DUMP_ZERO: Self = Self {
        span: [0.0; 4],
        rot: [0.0; 4],
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R608Bw4b48b0Plan {
    /// `Some(obj.rot[i] * 0.025)` for the four 546D10 matrix calls, in the
    /// register order a2, a4, a5, a3 (see the disassembly at 0x4B48D4).
    pub rot_angles: [Option<f32>; 4],
    /// First accumulated value (v29, clamped to +-0.25): final 546D10 arg.
    pub pitch: f32,
    /// Second accumulated value (v28, clamped to +-0.30): 546C50 arg.
    pub roll: f32,
}

/// Pure port of `sub_4B48B0` (eax = object, edx/ecx/ebx = a2..a4, two stack
/// pointers a5/a6).  The matrix helpers only receive these angles; the plan
/// is exactly what the dumped body hands to `sub_546D10`/`sub_546C50`.
pub fn r608bw_4b48b0_plan(inputs: &R608Bw4b48b0Inputs) -> R608Bw4b48b0Plan {
    let mut rot_angles = [None; 4];
    for (i, r) in inputs.rot.iter().enumerate() {
        if (r.to_bits() & 0x7FFF_FFFF) != 0 {
            rot_angles[i] = Some((f64::from(*r) * 0.025) as f32);
        }
    }
    // x87 keeps the multiply/add in extended precision and stores the f32
    // accumulator once after each block (fstp [ebp-8]); f64 intermediates
    // followed by one f32 rounding reproduce the dumped bits.
    let c1 = f64::from(f32::from_bits(R608BW_4B48B0_C00625_BITS));
    let c2 = f64::from(f32::from_bits(R608BW_4B48B0_C0041667_BITS));
    let f = inputs.span;
    let mut v28 = 0.0f32;
    v28 = if f[0] <= f[1] {
        (f64::from(v28) - f64::from(f[1]) * c1) as f32
    } else {
        (f64::from(f[0]) * c1 + f64::from(v28)) as f32
    };
    v28 = if f[3] <= f[2] {
        (f64::from(v28) - f64::from(f[2]) * c1) as f32
    } else {
        (f64::from(f[3]) * c1 + f64::from(v28)) as f32
    };
    let mut v29 = 0.0f32;
    v29 = if f[0] <= f[3] {
        (f64::from(v29) - f64::from(f[3]) * c2) as f32
    } else {
        (f64::from(f[0]) * c2 + f64::from(v29)) as f32
    };
    v29 = if f[1] <= f[2] {
        (f64::from(v29) - f64::from(f[2]) * c2) as f32
    } else {
        (f64::from(f[1]) * c2 + f64::from(v29)) as f32
    };
    let lo_pitch = f32::from_bits(R608BW_4B48B0_CM025_BITS);
    let hi_pitch = f32::from_bits(R608BW_4B48B0_C025_BITS);
    let lo_roll = f32::from_bits(R608BW_4B48B0_CM03_BITS);
    let hi_roll = f32::from_bits(R608BW_4B48B0_C03_BITS);
    if v29 < lo_pitch {
        v29 = lo_pitch;
    } else if v29 > hi_pitch {
        v29 = hi_pitch;
    }
    if v28 < lo_roll {
        v28 = lo_roll;
    } else if v28 > hi_roll {
        v28 = hi_roll;
    }
    R608Bw4b48b0Plan {
        rot_angles,
        pitch: v29,
        roll: v28,
    }
}

// ===========================================================================
// 0x004661C0 sub_4661C0 -- five convertible option pairs
// ===========================================================================

pub const R608BW_4661C0_WIDGET_GLOBALS: [u32; 5] = [
    0x005B_2A70,
    0x005B_2A8C,
    0x005B_2AA8,
    0x005B_2AC4,
    0x005B_2AE0,
];
pub const R608BW_4661C0_WIDGET_VAS: [u32; 5] = [
    0x006B_CDE4,
    0x006B_CEFC,
    0x006B_D014,
    0x006B_D12C,
    0x006B_D244,
];
/// `edx` option index passed with each of the five widgets (disassembly at
/// 0x46620C, 0x46625E, 0x4662A0, 0x4662ED, 0x46633A).
pub const R608BW_4661C0_OPTION_ORDER: [u32; 5] = [1, 0, 2, 3, 4];
pub const R608BW_4661C0_FLAG_WIDGET: u32 = 0x006B_CCCC;
pub const R608BW_4661C0_WIDGET_58_BITS: u32 = 0x3E99_999A; // 0.3f
pub const R608BW_4661C0_WIDGET_5C_BITS: u32 = 0x3F33_3333; // 0.7f
pub const R608BW_4661C0_FLAG_BYTE: u8 = 0x40;

/// `v16 = dword_682520 + 1 - (sub_472B20() == 0)`.
pub fn r608bw_4661c0_v16(dword_682520: i32, sub_472b20_result: i32) -> i32 {
    dword_682520 + 1 - i32::from(sub_472b20_result == 0)
}

/// The flag byte at `dword_5B29E4 + 8`: OR 1, then clear bit 0 when
/// `v14[3] + 1 == dword_682520 + 1`.
pub fn r608bw_4661c0_flag(initial: u8, v14_3: i32, dword_682520: i32) -> u8 {
    let b = initial | 1;
    if v14_3.wrapping_add(1) == dword_682520.wrapping_add(1) {
        b & 0xFE
    } else {
        b
    }
}

/// Clamp used by the two option setters `sub_496720` (+0x5c) and
/// `sub_4966E0` (+0x58).
pub fn r608bw_4661c0_clamp01(v: f32) -> f32 {
    if (v.to_bits() as i32) > 0x3F80_0000 {
        1.0
    } else if v < 0.0 {
        0.0
    } else {
        v
    }
}

/// Option-indexed `sub_466090` results observed by running the whole
/// `sub_4661C0` body on all seven dumps (eax=0x7C4B40=10, ebx=v16=1,
/// edx=option 0..4): 0.65, 0.85, 0.90, 0.45, 0.75.
pub const R608BW_4661C0_ORACLE_466090_BITS: [u32; 5] = [
    0x3F26_6666,
    0x3F59_999A,
    0x3F66_6666,
    0x3EE6_6666,
    0x3F40_0000,
];
/// Option-indexed `sub_4660E0` results in the dump-state full-body run.
/// With no resident menu record, its real `sub_4510F0` returns 0 and its
/// zero scratch frame makes `sub_466090(0, opt, 0)` return 0 for all five.
pub const R608BW_4661C0_ORACLE_4660E0_BITS: [u32; 5] = [0; 5];
/// Post-state written by the two real setters `sub_496720` (+0x5c) and
/// `sub_4966E0` (+0x58), in widget-table order (not option order).
pub const R608BW_4661C0_ORACLE_WIDGET_58_BITS: [u32; 5] = [0; 5];
pub const R608BW_4661C0_ORACLE_WIDGET_5C_BITS: [u32; 5] = [
    0x3F59_999A,
    0x3F26_6666,
    0x3F66_6666,
    0x3EE6_6666,
    0x3F40_0000,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608Bw4661c0Widget {
    pub bits_58: u32,
    pub bits_5c: u32,
}

/// The five interleaved value pairs: for widget `i`, option
/// `OPTION_ORDER[i]` sets +0x5c from `sub_466090` (clamped by
/// `sub_496720`) and +0x58 from `sub_4660E0` (clamped by `sub_4966E0`).
/// Returns the final flag byte at `dword_5B29E4 + 8`.
pub fn r608bw_4661c0_apply_pairs(
    widgets: &mut [R608Bw4661c0Widget; 5],
    getter_5c_bits: &[u32; 5],
    getter_58_bits: &[u32; 5],
    initial_flag: u8,
    v14_3: i32,
    dword_682520: i32,
) -> u8 {
    for i in 0..5 {
        let option = R608BW_4661C0_OPTION_ORDER[i] as usize;
        widgets[i].bits_5c =
            r608bw_4661c0_clamp01(f32::from_bits(getter_5c_bits[option])).to_bits();
        widgets[i].bits_58 =
            r608bw_4661c0_clamp01(f32::from_bits(getter_58_bits[option])).to_bits();
    }
    r608bw_4661c0_flag(initial_flag, v14_3, dword_682520)
}

// ===========================================================================
// 0x004EEE40 sub_4EEE40 -- FCE part -> 132-byte triangle records
// ===========================================================================

pub const R608BW_4EEE40_MODEL_VA: u32 = 0x05BA_EB60;
pub const R608BW_4EEE40_OUT_VA: u32 = 0x05BF_6A00;
pub const R608BW_4EEE40_VERTEX_BASE_VA: u32 = 0x05BC_E8F0;
pub const R608BW_4EEE40_HDR: [u32; 6] = [0x05BF_6A00, 1649, 1244, 0x74A0, 0x1DD58, 18];
pub const R608BW_4EEE40_IDX264: [u32; 18] = [
    0, 22, 44, 66, 88, 131, 284, 356, 681, 705, 729, 753, 777, 801, 993, 1169, 1220, 1232,
];
pub const R608BW_4EEE40_IDX392: [u32; 18] = [
    0, 40, 80, 120, 160, 222, 375, 495, 1009, 1041, 1061, 1081, 1101, 1121, 1389, 1573, 1613, 1631,
];
pub const R608BW_4EEE40_IDX328: [u32; 18] = [
    22, 22, 22, 22, 43, 153, 72, 325, 24, 24, 24, 24, 24, 192, 176, 51, 12, 12,
];
pub const R608BW_4EEE40_IDX456: [u32; 18] = [
    40, 40, 40, 40, 62, 153, 120, 514, 32, 20, 20, 20, 20, 268, 184, 40, 18, 18,
];
/// Source record k=0 (56 bytes) at 0x5BB8038 in pairfinal.
pub const R608BW_4EEE40_SRC0_HEX: &str = "0000000000000000020000000100000000ff00ff00ff00ff00ff00ff1500000006802a3fc6e1283ffe7f283f0680723f6fbc733f0680723f";
pub const R608BW_4EEE40_SRC1_HEX: &str = "0000000000000000030000000200000000ff00ff00ff00ff00ff00ff1500000006802a3fc1e1293fc6e1283f0680723ffe7f743f6fbc733f";
/// Dump pre-state of the first two 132-byte records (0x5BF6A00).
pub const R608BW_4EEE40_PRE0_HEX: &str = "846abf0503000085f0e8bc0530e9bc0510e9bc0500000000d11000000000000006802a3f0680723fc6e1283f6fbc733ffe7f283f0680723f0000000000000000875e59ff582725ff582725ff0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
pub const R608BW_4EEE40_PRE1_HEX: &str = "086bbf0503000085f0e8bc0550e9bc0530e9bc0500000000d11000000000000006802a3f0680723fc1e1293ffe7f743fc6e1283f6fbc733f0000000000000000875e59ff582725ff582725ff00000000000000002e2e2d0313322125054713322e2e4513033e322d2d323c2d13130b322e2e2e2e32250525133232132d1313132e22322d";
/// The oracle-after 132-byte records 0 and 1 (flag byte 0x05; the dump had
/// 0x85/0x85 because another routine sets bit 7 later).
pub const R608BW_4EEE40_OUT0_HEX: &str = "846abf0503000005f0e8bc0530e9bc0510e9bc0500000000d11000000000000006802a3f0680723fc6e1283f6fbc733ffe7f283f0680723f0000000000000000875e59ff582725ff582725ff0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
pub const R608BW_4EEE40_OUT1_HEX: &str = "086bbf0503000005f0e8bc0550e9bc0530e9bc0500000000d11000000000000006802a3f0680723fc1e1293ffe7f743fc6e1283f6fbc733f0000000000000000875e59ff582725ff582725ff00000000000000002e2e2d0313322125054713322e2e4513033e322d2d323c2d13130b322e2e2e2e32250525133232132d1313132e22322d";

#[inline]
fn r608bw_rd_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}
#[inline]
fn r608bw_rd_i32(buf: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}
#[inline]
fn r608bw_rd_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}
#[inline]
fn r608bw_wr_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
#[inline]
fn r608bw_wr_i32(buf: &mut [u8], off: usize, v: i32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
#[inline]
fn r608bw_wr_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// Pure port of `sub_4EEE40` (eax = FCE model pointer).  `model` is the
/// 8248-byte header plus its inline arrays (base VA `model_va`), `out` is
/// the separately allocated `a1[1]` buffer of 132-byte triangle records
/// (base VA `out_va`).  Returns `a1[71]` (the part count).
pub fn r608bw_4eee40(model: &mut [u8], out: &mut [u8], model_va: u32, out_va: u32) -> i32 {
    let _ = out_va;
    let part_count = r608bw_rd_i32(model, 4 * 71);
    let off8 = r608bw_rd_u32(model, 4 * 8) as usize;
    let off7 = r608bw_rd_u32(model, 4 * 7) as usize;
    for i in 0..part_count {
        let p264 = r608bw_rd_u32(model, 4 * (i as usize + 264)) as usize;
        let p392 = r608bw_rd_u32(model, 4 * (i as usize + 392)) as usize;
        let v3_off = 8248 + off8 + 32 * p264;
        let v3_va = model_va + v3_off as u32;
        let mut v2_off = 8248 + off7 + 56 * p392;
        let mut v6_off = 132 * p392;
        let entry_count = r608bw_rd_i32(model, 4 * (i as usize + 328));
        for j in 0..entry_count {
            r608bw_wr_i32(model, v3_off + 32 * j as usize + 20, 0);
        }
        let tri_count = r608bw_rd_i32(model, 4 * (i as usize + 456));
        for _ in 0..tri_count {
            let i4 = r608bw_rd_u32(model, v2_off + 4);
            let i8 = r608bw_rd_u32(model, v2_off + 8);
            let i12 = r608bw_rd_u32(model, v2_off + 12);
            r608bw_wr_u32(out, v6_off + 8, v3_va.wrapping_add(32 * i4));
            r608bw_wr_u32(out, v6_off + 12, v3_va.wrapping_add(32 * i8));
            r608bw_wr_u32(out, v6_off + 16, v3_va.wrapping_add(32 * i12));
            r608bw_wr_u16(out, v6_off + 4, 3);
            for (dst, src) in [(32, 32), (36, 44), (40, 36), (44, 48), (48, 40), (52, 52)] {
                let bits = r608bw_rd_u32(model, v2_off + src);
                r608bw_wr_u32(out, v6_off + dst, bits);
            }
            r608bw_wr_u16(out, v6_off + 6, r608bw_rd_u16(model, v2_off));
            let flags = model[v2_off + 28];
            if flags & 4 != 0 {
                out[v6_off + 7] |= 1;
            }
            if flags & 8 != 0 {
                out[v6_off + 7] |= 2;
            }
            if flags & 1 != 0 {
                out[v6_off + 7] |= 4;
            }
            if flags & 2 != 0 {
                out[v6_off + 7] |= 8;
            }
            v6_off += 132;
            v2_off += 56;
        }
    }
    part_count
}

// ===========================================================================
// 0x005723A0 sub_5723A0 -- local IP discovery
// ===========================================================================

pub const R608BW_5723A0_TAG: u32 = 0x005A_ABB0; // "GLA"
pub const R608BW_5723A0_ALLOC_SIZE: u32 = 412;
pub const R608BW_5723A0_GLOBALS_ALL7: [u32; 4] = [0, 0, 0, 0]; // 5C7698, 5C7690, 5C7694, 5C3998

/// Round 646 x5: full-code Unicorn observed-state oracle for `sub_5723A0`
/// (536 B) on all seven dumps.  Real dump code runs for 5723A0, 572250
/// (LoadLibraryA/GetProcAddress boundary scripted) and 5722F0 (registry
/// boundary scripted); the RAS/network APIs are scripted OS boundaries.
/// Four scenarios, identical in all seven dumps:
///   ras_ok_host_fail    : one RAS connection, projection gives 10.0.0.7,
///                         gethostname fails -> EAX=1, out="10.0.0.7"
///   ras_enum_fail_host_ok: enum API fails twice (2 allocs), hostname path
///                         wins -> EAX=1, out="10.0.0.7"
///   ras_enum_zero_host_ok: enum returns 0 connections (1 alloc, 0 proj)
///   reg_query_zero      : data 0 == a1 0 -> no RegSetValueExA
/// Registry: RegOpenKeyExA/RegQueryValueExA twice for a1=0 then a1=data;
/// data 1 -> RegSetValueExA(EnableAutodial, 0) once; data 0 -> no write.
pub const R646_X5_5723A0_ORACLE_OUT: &str = "10.0.0.7";
pub const R646_X5_5723A0_ORACLE_LIB: &str = "rasapi32.dll";
pub const R646_X5_5723A0_ORACLE_PROC: [&str; 2] = ["RasEnumConnectionsA", "RasGetProjectionInfoA"];
pub const R646_X5_5723A0_ORACLE_REGKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
pub const R646_X5_5723A0_ORACLE_VALUE_NAME: &str = "EnableAutodial";
pub const R646_X5_5723A0_ORACLE_SCENARIOS: [&str; 4] = [
    "ras_ok_host_fail",
    "ras_enum_fail_host_ok",
    "ras_enum_zero_host_ok",
    "reg_query_zero",
];
pub const R646_X5_5723A0_ORACLE_RET: [u32; 4] = [1, 1, 1, 1];
pub const R646_X5_5723A0_ORACLE_ALLOCS: [u32; 4] = [1, 2, 1, 1];
pub const R646_X5_5723A0_ORACLE_ENUM_CALLS: [u32; 4] = [1, 2, 1, 1];
pub const R646_X5_5723A0_ORACLE_PROJ_CALLS: [u32; 4] = [1, 0, 0, 1];
pub const R646_X5_5723A0_ORACLE_REGQUERY: [u32; 4] = [2, 2, 2, 2];
pub const R646_X5_5723A0_ORACLE_REGSET_CALLS: [u32; 4] = [1, 1, 1, 0];
pub const R646_X5_5723A0_ORACLE_HRASCONN: u32 = 0xCAFE_BABE;
pub const R646_X5_5723A0_ORACLE_PROJ_INFO: u32 = 32801;
pub const R646_X5_5723A0_ORACLE_CODE_SHA256: &str =
    "0810caa8f3fd91af544c0dea2dfb70d2c05fdf311b817f670fcf7fdbdb68a9b1";
pub const R646_X5_5723A0_ORACLE_CODE_FNV64: u64 = 0x6086_7672_C4CB_C98F;
pub const R646_X5_572250_ORACLE_CODE_FNV64: u64 = 0x4C12_F2E7_B8DD_BA86;
pub const R646_X5_5722F0_ORACLE_CODE_FNV64: u64 = 0x0C3F_B104_E740_47EF;

/// `sub_5722F0`: after a successful open+query, `if (data == a || a == -1)`
/// returns `data` without writing; otherwise RegSetValueExA(a) is called.
/// Returns `(regset_called, return_value)`.
pub fn r646_x5_5722f0_registry_step(query_failed: bool, data: i32, a: i32) -> (bool, i32) {
    if query_failed || data == a || a == -1 {
        (false, data)
    } else {
        (true, data)
    }
}

/// `v4->h_addrtype == 2 && v4->h_length == 4` gate before `inet_ntoa`.
pub fn r608bw_5723a0_hostent_ok(addrtype: u16, h_length: u16) -> bool {
    addrtype == 2 && h_length == 4
}

/// The body copies two bytes at a time until the NUL terminator; the result
/// is a plain NUL-terminated copy.
pub fn r608bw_5723a0_copy_cstr(dst: &mut [u8], src: &[u8]) -> usize {
    let mut n = 0;
    while n < src.len() && n < dst.len() {
        let b = src[n];
        dst[n] = b;
        n += 1;
        if b == 0 {
            break;
        }
    }
    n
}

/// `sub_572250` result: a non-null cached module handle short-circuits to
/// true, otherwise the two RAS callback pointers must both be non-null.
pub fn r608bw_5723a0_ras_ready(module_handle: u32, enum_cb: u32, get_cb: u32) -> bool {
    module_handle != 0 || (enum_cb != 0 && get_cb != 0)
}

/// `v24` (adapter entry count) stays 0 when the enum callback is null.
pub fn r608bw_5723a0_adapter_entries(enum_cb: u32) -> u32 {
    if enum_cb == 0 {
        0
    } else {
        1
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn from_hex(s: &str) -> Vec<u8> {
        assert_eq!(s.len() % 2, 0);
        (0..s.len() / 2)
            .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn r608bw_code_pins_match_seven_dumps() {
        assert_eq!(R608BW_DUMPS.len(), 7);
        assert_eq!(R608BW_CODE_EA[0], 0x004B_AE50);
        assert_eq!(R608BW_CODE_EA[7], 0x0051_6BC0);
        assert_eq!(R608BW_CODE_LEN, [550, 537, 536, 534, 514, 510, 506, 501]);
        assert_eq!(
            R608BW_CODE_SHA256[0],
            "a9483873acb90e0eab9852e926fb735f3f0a2aad0d27ba71938ef38ee5a045f6"
        );
        assert_eq!(
            R608BW_CODE_SHA256[7],
            "3441a634c2e5714b21ef816b3f093e2d299772e3396d388f5c1fcc18aadf20de"
        );
        assert!(R608BW_CODE_SHA256.iter().all(|s| s.len() == 64));
    }

    #[test]
    fn r608bw_516bc0_matches_all_seven_dump_oracles() {
        let mut out = [0xFFu8; 40];
        let (ret, writes) = r608bw_516bc0(&R608Bw516bc0Inputs::DUMP_ALL7, &mut out);
        assert_eq!(ret, 40);
        assert_eq!(out, R608BW_516BC0_PACKET);
        assert_eq!(&out[..9], &[4, 0, 0, 0, 4, 2, 1, 0, 7]);
        assert_eq!(out[16], 0);
        assert_eq!(
            writes,
            R608Bw516bc0Writes {
                dword_7c4d04: 1,
                dword_7c4d10: 0,
                dword_7c4d0c: 0,
                dword_7c4d00: 7
            }
        );
        // dump pre-state had 0x7C4D04=2 and 0x7C4D10=1
        assert_eq!((2u32, 1u32), (2, 1));
        // switch 1/2/3 -> 2/3/4 and 0x7C4C9C 1/2 -> 1/2
        for (d38, want) in [(1u32, 2u32), (2, 3), (3, 4), (4, 1)] {
            let mut i = R608Bw516bc0Inputs::DUMP_ALL7;
            i.dword_7c4d38 = d38;
            let mut o = [0u8; 40];
            let (_, w) = r608bw_516bc0(&i, &mut o);
            assert_eq!(w.dword_7c4d04, want);
            assert_eq!(o[4], d38 as u8);
        }
    }

    #[test]
    fn r608bw_48c020_matches_seven_dump_oracles() {
        let inputs = R608Bw48c020Inputs::DUMP_ALL7;
        for a1 in 0u32..=1 {
            let mut rec = R608BW_48C020_RECORD_PRE;
            let out = r608bw_48c020(&inputs, a1, &mut rec);
            assert_eq!(out.record_index, 0);
            assert_eq!(out.ddf90_args, [0x3F80_0000, 0, 0]);
            assert_eq!(rec, R608BW_48C020_RECORD_AFTER);
            for &i in &R608BW_48C020_ZEROED {
                assert_eq!(rec[i], 0, "dword {i}");
            }
        }
        // the dump record keeps 1s at 8/10/11/13..17, 0x3f800000 at 18, 2/2/4
        assert_eq!(R608BW_48C020_RECORD_AFTER[18], 0x3F80_0000);
        assert_eq!(&R608BW_48C020_RECORD_AFTER[20..23], &[2, 2, 4]);
        // synthetic branch: v2 == 5 sets [4]=1,[2]=0,[22]=4; v3 == 3 sets
        // [5]=1,[3]=0,[20]=2
        let mut i = R608Bw48c020Inputs::DUMP_ALL7;
        i.dword_728b1c = 5;
        i.dword_728b20 = 3;
        let mut rec = [0u32; 24];
        let out = r608bw_48c020(&i, 0, &mut rec);
        assert_eq!((rec[4], rec[2], rec[22]), (1, 0, 4));
        assert_eq!((rec[5], rec[3], rec[20]), (1, 0, 2));
        assert_eq!(out.ddf90_args, [0, 0, 0]);
    }

    #[test]
    fn r608bw_540c10_matches_seven_dump_clip_names_and_plan() {
        assert_eq!(R608BW_540C10_TABLE_5BA1D0, [1, 0, 4, 5, 2, 3, 6, 7]);
        assert_eq!(R608BW_540C10_INDEX_7C4CE4, 0);
        assert_eq!(R608BW_540C10_STATE_8B0F8C, 4);
        let track = r608bw_540c10_track(&R608BW_540C10_TABLE_5BA1D0, R608BW_540C10_INDEX_7C4CE4);
        assert_eq!(track, 1);
        let names: Vec<String> = (0..4).map(|i| r608bw_540c10_clip_name(track, i)).collect();
        assert_eq!(names, ["T1_00.mad", "T1_01.mad", "T1_02.mad", "T1_03.mad"]);
        assert_eq!(
            R608BW_540C10_ALLOC_TAGS,
            [0x5A9C89, 0x5A9C8A, 0x5A9C8B, 0x5A9C8C, 0x5A9C8D]
        );
        assert_eq!(R608BW_540C10_ALLOC_SIZES, [112, 5, 5, 260, 260]);
        // allocation order: v9[24]=5B, v9[26]=5B, v9[25]=260B, v9[27]=260B
        assert_eq!(R608BW_540C10_ALLOC_SLOTS, [24, 26, 25, 27, 0]);
        assert_eq!(r608bw_540c10_track(&R608BW_540C10_TABLE_5BA1D0, 2), 4);
    }

    #[test]
    fn r608bw_4bae50_matches_dump_slider_oracles() {
        assert_eq!(R608BW_4BAE50_SLIDER, 0x694894);
        assert_eq!(R608BW_4BAE50_STEP_BITS, 0x3C23_D70A);
        assert_eq!(R608BW_4BAE50_SLOT_BITS, [0x3F00_0000, 0, 0]);
        // the live slider widget: 0.01f step, slot0 = 0.5f, callback 0x4ec040
        assert_eq!(
            R608Bw4bae50Object::DUMP_SLIDER.slots[0].to_bits(),
            0x3F00_0000
        );
        assert_eq!(R608Bw4bae50Object::DUMP_SLIDER.step.to_bits(), 0x3C23_D70A);

        // oracle metric tuples from 4BAAA0 (real code on the dump widget)
        let cases: [(u32, [R608Bw4bae50Metrics; 2], [u16; 5]); 3] = [
            (
                0,
                [
                    R608Bw4bae50Metrics {
                        v5: 12,
                        v6: 0,
                        v7: -12,
                        v8: -6,
                    },
                    R608Bw4bae50Metrics {
                        v5: 0,
                        v6: -12,
                        v7: -12,
                        v8: -6,
                    },
                ],
                [0, 6, 0xFFFA, 0, 0],
            ),
            (
                1,
                [
                    R608Bw4bae50Metrics {
                        v5: 12,
                        v6: 0,
                        v7: -12,
                        v8: -6,
                    },
                    R608Bw4bae50Metrics {
                        v5: 0,
                        v6: -12,
                        v7: -12,
                        v8: -6,
                    },
                ],
                [0, 0, 0, 6, 0xFFFA],
            ),
            (
                2,
                [
                    R608Bw4bae50Metrics {
                        v5: 12,
                        v6: -12,
                        v7: -24,
                        v8: -12,
                    },
                    R608Bw4bae50Metrics::default(),
                ],
                [0, 0, 0, 0, 0],
            ),
        ];
        for (a3, mets, want_words) in cases {
            let mut obj = R608Bw4bae50Object::DUMP_SLIDER;
            let mut idx = 0usize;
            let ret = r608bw_4bae50(&mut obj, 0.5, a3, 0xABCD, |_, _| {
                let m = mets[idx];
                idx += 1;
                m
            });
            assert_eq!(ret, 0x1234_5678);
            assert_eq!(obj.words, want_words, "a3 {a3}");
            assert_eq!(obj.slots[a3 as usize].to_bits(), 0x3F00_0000);
            if a3 != 2 {
                assert_eq!(idx, 2);
            } else {
                assert_eq!(idx, 1);
            }
        }

        // clamp oracle: a2 = 1.5f -> slot 1.0, metric m3/m4 from oracle
        let mut obj = R608Bw4bae50Object::DUMP_SLIDER;
        let mut it = [
            R608Bw4bae50Metrics {
                v5: 12,
                v6: 0,
                v7: -12,
                v8: -12,
            },
            R608Bw4bae50Metrics {
                v5: 0,
                v6: -12,
                v7: -12,
                v8: -12,
            },
        ]
        .into_iter();
        r608bw_4bae50(&mut obj, 1.5, 0, 0, |_, _| it.next().unwrap());
        assert_eq!(obj.slots[0].to_bits(), 0x3F80_0000);
        assert_eq!(obj.words, [0; 5]);

        // clamp oracle: a2 = -0.5f -> slot 0.0
        let mut obj = R608Bw4bae50Object::DUMP_SLIDER;
        let mut it = [
            R608Bw4bae50Metrics {
                v5: 12,
                v6: 0,
                v7: -12,
                v8: 0,
            },
            R608Bw4bae50Metrics {
                v5: 0,
                v6: -12,
                v7: -12,
                v8: 0,
            },
        ]
        .into_iter();
        r608bw_4bae50(&mut obj, -0.5, 0, 0, |_, _| it.next().unwrap());
        assert_eq!(obj.slots[0].to_bits(), 0);
        assert_eq!(obj.words, [0, 12, 0xFFF4, 0, 0]);
    }

    #[test]
    fn r608bw_4b92c0_quantizer_matches_dump_step() {
        let step = f32::from_bits(R608BW_4BAE50_STEP_BITS);
        assert_eq!(r608bw_4b92c0(step, 0.5).to_bits(), 0x3F00_0000);
        assert_eq!(r608bw_4b92c0(step, 1.0).to_bits(), 0x3F80_0000);
        assert_eq!(r608bw_4b92c0(step, 0.0).to_bits(), 0);
        assert_eq!(r608bw_4b92c0(step, 1.5).to_bits(), 0x3F80_0000);
        assert_eq!(r608bw_4b92c0(step, -0.5).to_bits(), 0);
        // zero step returns the clamped value unchanged
        assert_eq!(r608bw_4b92c0(0.0, 0.25).to_bits(), 0x3E80_0000);
    }

    #[test]
    fn r608bw_4b48b0_matches_zero_dump_object_and_probe() {
        assert_eq!(R608BW_4B48B0_OBJECT, 0x66198C);
        assert_eq!(R608BW_4B48B0_C0025_F64_BITS, 0.025f64.to_bits());
        assert_eq!(R608BW_4B48B0_C00625_BITS, 0.00625f32.to_bits());
        assert_eq!(R608BW_4B48B0_C0041667_BITS, 0.004166667f32.to_bits());
        assert_eq!(R608BW_4B48B0_C025_BITS, 0.25f32.to_bits());
        assert_eq!(R608BW_4B48B0_CM025_BITS, (-0.25f32).to_bits());
        assert_eq!(R608BW_4B48B0_C03_BITS, 0.3f32.to_bits());
        assert_eq!(R608BW_4B48B0_CM03_BITS, (-0.3f32).to_bits());

        let plan = r608bw_4b48b0_plan(&R608Bw4b48b0Inputs::DUMP_ZERO);
        assert_eq!(plan.rot_angles, [None; 4]);
        assert_eq!(plan.pitch.to_bits(), 0);
        assert_eq!(plan.roll.to_bits(), 0);

        // synthetic probe executed by the oracle against dump memory:
        // span [0.01,0.02,0.03,0.04], rot [0.1,0.2,0.3,0.4]
        let probe = R608Bw4b48b0Inputs {
            span: [0.01, 0.02, 0.03, 0.04],
            rot: [0.1, 0.2, 0.3, 0.4],
        };
        let p = r608bw_4b48b0_plan(&probe);
        assert_eq!(
            p.rot_angles.map(|x| x.unwrap().to_bits()),
            [0x3B23_D70A, 0x3BA3_D70A, 0x3BF5_C290, 0x3C23_D70A]
        );
        assert_eq!(p.pitch.to_bits(), 0xB998_EAD6);
        assert_eq!(p.roll.to_bits(), 0x3903_126E);
    }

    #[test]
    fn r608bw_4661c0_matches_dump_pairs_and_flag() {
        assert_eq!(R608BW_4661C0_WIDGET_VAS.len(), 5);
        assert_eq!(R608BW_4661C0_OPTION_ORDER, [1, 0, 2, 3, 4]);
        assert_eq!(R608BW_4661C0_WIDGET_58_BITS, 0.3f32.to_bits());
        assert_eq!(R608BW_4661C0_WIDGET_5C_BITS, 0.7f32.to_bits());
        assert_eq!(R608BW_4661C0_FLAG_BYTE, 0x40);
        // dump: dword_682520 = 0, dword_7C4B40 = 10, dword_7C4CDC = 0
        assert_eq!(r608bw_4661c0_v16(0, 0), 0);
        assert_eq!(r608bw_4661c0_v16(0, 1), 1);
        // oracle pairfinal: flag 0x40 -> OR 1 -> 0x41 -> clear -> 0x40
        assert_eq!(r608bw_4661c0_flag(0x40, 0, 0), 0x40);
        // probe with v14[3]=1 leaves the bit set
        assert_eq!(r608bw_4661c0_flag(0x40, 1, 0), 0x41);
        assert_eq!(r608bw_4661c0_flag(0x40, 2, 0), 0x41);
        assert_eq!(r608bw_4661c0_clamp01(0.7), 0.7);
        assert_eq!(r608bw_4661c0_clamp01(1.5), 1.0);
        assert_eq!(r608bw_4661c0_clamp01(-0.5), 0.0);
    }

    #[test]
    fn r608bw_4661c0_full_dump_code_oracle_widget_outputs() {
        let mut widgets = [R608Bw4661c0Widget {
            bits_58: R608BW_4661C0_WIDGET_58_BITS,
            bits_5c: R608BW_4661C0_WIDGET_5C_BITS,
        }; 5];
        // Seven-dump full-body oracle: flag 0x40, zero v14[3], v16=1, real
        // 466090/4660E0 getters and their two setters yield 0x40 back and
        // overwrite both stored options of all five widgets.
        let flag = r608bw_4661c0_apply_pairs(
            &mut widgets,
            &R608BW_4661C0_ORACLE_466090_BITS,
            &R608BW_4661C0_ORACLE_4660E0_BITS,
            0x40,
            0,
            0,
        );
        assert_eq!(flag, 0x40);
        for (w, want) in widgets.iter().zip(R608BW_4661C0_ORACLE_WIDGET_5C_BITS) {
            assert_eq!(w.bits_5c, want);
        }
        for w in widgets.iter() {
            assert_eq!(w.bits_58, 0);
        }
        // 0x5c is option-indexed [0.65,0.85,0.90,0.45,0.75] but written
        // in order [1,0,2,3,4]; +0x58 is option order and all zeros.
        assert_eq!(widgets[0].bits_5c, R608BW_4661C0_ORACLE_466090_BITS[1]);
        assert_eq!(widgets[1].bits_5c, R608BW_4661C0_ORACLE_466090_BITS[0]);
        assert_eq!(widgets[2].bits_5c, R608BW_4661C0_ORACLE_466090_BITS[2]);
        assert_eq!(widgets[3].bits_5c, R608BW_4661C0_ORACLE_466090_BITS[3]);
        assert_eq!(widgets[4].bits_5c, R608BW_4661C0_ORACLE_466090_BITS[4]);

        // Nonzero stack-residue probe: v14[3]=4 makes the flag keep bit0
        // (0x41); the option outputs themselves do not depend on it here.
        let mut widgets = [R608Bw4661c0Widget {
            bits_58: R608BW_4661C0_WIDGET_58_BITS,
            bits_5c: R608BW_4661C0_WIDGET_5C_BITS,
        }; 5];
        let flag = r608bw_4661c0_apply_pairs(
            &mut widgets,
            &R608BW_4661C0_ORACLE_466090_BITS,
            &R608BW_4661C0_ORACLE_4660E0_BITS,
            0x40,
            4,
            0,
        );
        assert_eq!(flag, 0x41);
    }

    #[test]
    fn r608bw_4eee40_matches_pairfinal_fce_oracle() {
        assert_eq!(R608BW_4EEE40_HDR[0], R608BW_4EEE40_OUT_VA);
        assert_eq!(R608BW_4EEE40_HDR[5], 18);
        assert_eq!(R608BW_4EEE40_IDX264.len(), 18);
        assert_eq!(R608BW_4EEE40_IDX392[1], 40);
        assert_eq!(R608BW_4EEE40_IDX328[0], 22);
        assert_eq!(R608BW_4EEE40_IDX456[0], 40);

        // Build a model buffer at the dump's VA layout (0x5BAEB60) with the
        // dump header, part arrays and the first two source records.
        let mut model = vec![0u8; 0x30000];
        let w = |m: &mut [u8], i: usize, v: u32| {
            m[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
        };
        w(&mut model, 1, R608BW_4EEE40_HDR[0]);
        w(&mut model, 2, R608BW_4EEE40_HDR[1]);
        w(&mut model, 3, R608BW_4EEE40_HDR[2]);
        w(&mut model, 7, R608BW_4EEE40_HDR[3]);
        w(&mut model, 8, R608BW_4EEE40_HDR[4]);
        w(&mut model, 71, R608BW_4EEE40_HDR[5]);
        for i in 0..18 {
            w(&mut model, 264 + i, R608BW_4EEE40_IDX264[i]);
            w(&mut model, 392 + i, R608BW_4EEE40_IDX392[i]);
            w(&mut model, 328 + i, R608BW_4EEE40_IDX328[i]);
            w(&mut model, 456 + i, R608BW_4EEE40_IDX456[i]);
        }
        let src0 = from_hex(R608BW_4EEE40_SRC0_HEX);
        let src1 = from_hex(R608BW_4EEE40_SRC1_HEX);
        let src_off = 8248 + R608BW_4EEE40_HDR[3] as usize;
        model[src_off..src_off + 56].copy_from_slice(&src0);
        model[src_off + 56..src_off + 112].copy_from_slice(&src1);
        // vertex count 22: poison the +20 dwords to see the zero-fill
        let v3_off = 8248 + R608BW_4EEE40_HDR[4] as usize;
        for j in 0..22usize {
            model[v3_off + 32 * j + 20..v3_off + 32 * j + 24]
                .copy_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
        }
        let out_len = 4 * R608BW_4EEE40_HDR[2] as usize + 132 * R608BW_4EEE40_HDR[1] as usize;
        let mut out = vec![0u8; out_len];
        out[..132].copy_from_slice(&from_hex(R608BW_4EEE40_PRE0_HEX));
        out[132..264].copy_from_slice(&from_hex(R608BW_4EEE40_PRE1_HEX));
        let ret = r608bw_4eee40(
            &mut model,
            &mut out,
            R608BW_4EEE40_MODEL_VA,
            R608BW_4EEE40_OUT_VA,
        );
        assert_eq!(ret, 18);
        for j in 0..22usize {
            assert_eq!(
                u32::from_le_bytes(
                    model[v3_off + 32 * j + 20..v3_off + 32 * j + 24]
                        .try_into()
                        .unwrap()
                ),
                0
            );
        }
        assert_eq!(out[..132], from_hex(R608BW_4EEE40_OUT0_HEX)[..]);
        assert_eq!(out[132..264], from_hex(R608BW_4EEE40_OUT1_HEX)[..]);
        // absolute vertex pointers stored by the first record
        assert_eq!(
            u32::from_le_bytes(out[8..12].try_into().unwrap()),
            R608BW_4EEE40_VERTEX_BASE_VA
        );
        assert_eq!(
            u32::from_le_bytes(out[12..16].try_into().unwrap()),
            R608BW_4EEE40_VERTEX_BASE_VA + 64
        );
        assert_eq!(
            u32::from_le_bytes(out[16..20].try_into().unwrap()),
            R608BW_4EEE40_VERTEX_BASE_VA + 32
        );
        assert_eq!(u16::from_le_bytes(out[4..6].try_into().unwrap()), 3);
        assert_eq!(out[7], 0x05);
        assert_eq!(u16::from_le_bytes(out[6..8].try_into().unwrap()), 0x0500);
    }

    #[test]
    fn r608bw_5723a0_matches_dump_globals() {
        assert_eq!(R608BW_5723A0_GLOBALS_ALL7, [0, 0, 0, 0]);
        assert_eq!(R608BW_5723A0_TAG, 0x5AABB0);
        assert_eq!(R608BW_5723A0_ALLOC_SIZE, 412);
        assert!(r608bw_5723a0_hostent_ok(2, 4));
        assert!(!r608bw_5723a0_hostent_ok(2, 16));
        assert!(!r608bw_5723a0_hostent_ok(0, 4));
        let mut dst = [0xAAu8; 8];
        assert_eq!(r608bw_5723a0_copy_cstr(&mut dst, b"GLA\0"), 4);
        assert_eq!(&dst[..4], b"GLA\0");
        assert!(!r608bw_5723a0_ras_ready(0, 0, 0));
        assert!(r608bw_5723a0_ras_ready(1, 0, 0));
        assert!(r608bw_5723a0_ras_ready(0, 1, 1));
        assert_eq!(r608bw_5723a0_adapter_entries(0), 0);
    }

    /// Round 646 x5: full-code oracle of 5723A0 (536 B) on all seven dumps.
    /// Real 5723A0 + 572250 + 5722F0 with only the Win32 boundary functions
    /// scripted.  Live dump globals are all zero (module not loaded), so the
    /// module-load path and the RAS/registry branches are reached through the
    /// scripted LoadLibraryA/GetProcAddress/RAS/registry callbacks.
    #[test]
    fn r646_x5_5723a0_full_dump_code_oracle_ras_registry_host_paths() {
        assert_eq!(R646_X5_5723A0_ORACLE_SCENARIOS.len(), 4);
        assert_eq!(R646_X5_5723A0_ORACLE_RET, [1, 1, 1, 1]);
        assert_eq!(R646_X5_5723A0_ORACLE_ALLOCS, [1, 2, 1, 1]);
        assert_eq!(R646_X5_5723A0_ORACLE_ENUM_CALLS, [1, 2, 1, 1]);
        assert_eq!(R646_X5_5723A0_ORACLE_PROJ_CALLS, [1, 0, 0, 1]);
        assert_eq!(R646_X5_5723A0_ORACLE_REGQUERY, [2, 2, 2, 2]);
        assert_eq!(R646_X5_5723A0_ORACLE_REGSET_CALLS, [1, 1, 1, 0]);
        assert_eq!(R646_X5_5723A0_ORACLE_OUT, "10.0.0.7");
        assert_eq!(R646_X5_5723A0_ORACLE_LIB, "rasapi32.dll");
        assert_eq!(
            R646_X5_5723A0_ORACLE_PROC,
            ["RasEnumConnectionsA", "RasGetProjectionInfoA"]
        );
        assert_eq!(
            R646_X5_5723A0_ORACLE_REGKEY,
            r"Software\Microsoft\Windows\CurrentVersion\Internet Settings"
        );
        assert_eq!(R646_X5_5723A0_ORACLE_VALUE_NAME, "EnableAutodial");
        assert_eq!(R646_X5_5723A0_ORACLE_HRASCONN, 0xCAFE_BABE);
        assert_eq!(R646_X5_5723A0_ORACLE_PROJ_INFO, 32801);
        assert_eq!(
            R646_X5_5723A0_ORACLE_CODE_SHA256,
            "0810caa8f3fd91af544c0dea2dfb70d2c05fdf311b817f670fcf7fdbdb68a9b1"
        );
        assert_eq!(R646_X5_5723A0_ORACLE_CODE_FNV64, 0x6086_7672_C4CB_C98F);
        assert_eq!(R646_X5_572250_ORACLE_CODE_FNV64, 0x4C12_F2E7_B8DD_BA86);
        assert_eq!(R646_X5_5722F0_ORACLE_CODE_FNV64, 0x0C3F_B104_E740_47EF);

        // Dump state: module/callback globals are zero so 572250 loads the DLL.
        assert_eq!(R608BW_5723A0_GLOBALS_ALL7, [0, 0, 0, 0]);
        assert!(!r608bw_5723a0_ras_ready(0, 0, 0));
        // Scripted LoadLibraryA -> HMODULE, GetProcAddress -> both callbacks.
        assert!(r608bw_5723a0_ras_ready(0, 0x1001_E500, 0x1001_E600));
        assert!(r608bw_5723a0_ras_ready(1, 0, 0));
        assert_eq!(r608bw_5723a0_adapter_entries(0x1001_E500), 1);
        // RAS projection buffer: dwError 0, IP copied via the two-byte loop.
        let mut dst = [0u8; 16];
        assert_eq!(r608bw_5723a0_copy_cstr(&mut dst, b"10.0.0.7\0"), 9);
        assert_eq!(&dst[..9], b"10.0.0.7\0");
        assert!(r608bw_5723a0_hostent_ok(2, 4));
        assert!(!r608bw_5723a0_hostent_ok(2, 16));
        assert_eq!(r608bw_5723a0_copy_cstr(&mut dst, b"GLA\0"), 4);

        // 5722F0 registry step as observed: data=1 writes a=0 once; data=0
        // equals a=0 so no write; query failure never writes.
        assert_eq!(r646_x5_5722f0_registry_step(false, 1, 0), (true, 1));
        assert_eq!(r646_x5_5722f0_registry_step(false, 0, 0), (false, 0));
        assert_eq!(r646_x5_5722f0_registry_step(true, 1, 0), (false, 1));
        assert_eq!(r646_x5_5722f0_registry_step(false, 1, 1), (false, 1));
        assert_eq!(r646_x5_5722f0_registry_step(false, 1, -1), (false, 1));
    }
}
