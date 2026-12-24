//! Round 57: complete retail models for partial ledger rows in
//! `0x0044BD80..=0x004C5A30`, re-derived from the full disassembly in
//! `re/decompiled/all/` and `build/recon/_up57_dis/`.
//!
//! The earlier batch217/batch260 helpers only restated individual formulas.
//! The two models here carry the complete control flow, state mutation order,
//! call trace and the exact x87 constants of `sub_44BD80` and `sub_4BB410`.

#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop)]

use nfs4_engine::retail_math::retail_sin_turns;

// ---------------------------------------------------------------------------
// 0x0044BD80 -- steering/velocity profile state update
// ---------------------------------------------------------------------------

const F_9P81: f32 = f32::from_bits(0xC11C_F5C3); // flt_593295 = -9.8100004
const DAMP_STEP: f32 = f32::from_bits(0x3C2A_AAAB); // flt_5932AD = 1/96
const SIN_SCALE: f32 = f32::from_bits(0x3DAA_AAAB); // flt_5932BD = 1/12
const D_0P75: f64 = f64::from_bits(0x3FE8_0000_0000_0000); // dbl_59329D
const D_4P5: f64 = f64::from_bits(0x4012_0000_0000_0000); // dbl_5932B5
const D_0P125: f64 = f64::from_bits(0x3FC0_0000_0000_0000); // dbl_5932C5
const D_0P025: f64 = f64::from_bits(0x3F99_9999_9999_999A); // dbl_5932CD
const D_0P5: f64 = f64::from_bits(0x3FE0_0000_0000_0000); // dbl_5932D5
const D_0P07: f64 = f64::from_bits(0x3FB1_EB85_1EB8_51EC); // dbl_5932DD
const D_0P05: f64 = f64::from_bits(0x3FA9_9999_9999_999A); // dbl_5932E5

/// Object fields of `sub_44BD80`; names keep the original byte offset when no
/// documented game term exists.  Fields are `f32` at `+974`, `+978`, `+97c`,
/// `+980`, `+984`, counters at `+920`/`+928`, and the six lookup inputs
/// `+90`, `+98`, `+558..564`, `+57c`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub44bd80State {
    /// `dword_[a1+0x90C]`: master enable.
    pub active: bool,
    /// `word_[[a1+0x1A4]] != 0`: skips the main damper section.
    pub zero_lateral: bool,
    /// `flt [a1+0x428]`, `[a1+0x42C]`, `[a1+0x430]`.
    pub q_428: f32,
    pub q_42c: f32,
    pub q_430: f32,
    /// `flt [a1+0x38]` and `flt [a1+0x50]` multiplied by `flt_593295`.
    pub s_38: f32,
    pub s_50: f32,
    /// `flt [a1+0x974]`, `[a1+0x978]`, `[a1+0x97C]`, `[a1+0x980]`, `[a1+0x984]`.
    pub pos_974: f32,
    pub pos_978: f32,
    pub rate_97c: f32,
    pub rate_980: f32,
    pub acc_984: f32,
    /// `flt [a1+0x924]` with `i32 [a1+0x928]`.
    pub gain_924: f32,
    pub count_928: i32,
    /// `flt [a1+0x91C]` with `i32 [a1+0x920]`.
    pub gain_91c: f32,
    pub count_920: i32,
    /// `1.0 / flt [a1+0x90]` and `1.0 / flt [a1+0x98]`.
    pub denom_90: f32,
    pub denom_98: f32,
    /// `flt [a1+0x558]`, `[a1+0x55C]`, `[a1+0x560]`, `[a1+0x564]`, `[a1+0x57C]`.
    pub k_558: f32,
    pub k_55c: f32,
    pub k_560: f32,
    pub k_564: f32,
    pub k_57c: f32,
    /// `flt [[[a1+0x474]+0x24C]]` (also compared as an i32 bit pattern).
    pub ptr_24c: f32,
    /// `flt [[[a1+0x218]+0x4C]]`, used only by the special timer branch.
    pub ptr_4c: f32,
    /// `byte [a1+0x1F8]`.
    pub flag_1f8: u8,
}

/// Globals read by `sub_44BD80`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub44bd80Globals {
    /// `dword_67613C` loaded as a 32-bit float.
    pub d67613c: f32,
    /// `dword_676140` loaded as a 32-bit float.
    pub d676140: f32,
    /// `dword_7C4CD4`, compared as unsigned with 1.
    pub mode_7c4cd4: u32,
    /// `dword_7C4BEC` (signed `> 1` test).
    pub d7c4bec: i32,
    /// `dword_7C4BF4` (`== 1` / `== 2` tests).
    pub d7c4bf4: i32,
    /// Return values of the two `sub_54B9B0` calls in call order.
    pub timer_returns: [f64; 2],
}

/// Observable calls made by `sub_44BD80`.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub44bd80Event {
    /// `sub_5471C0(turns)`.
    Sin { turns: f32 },
    /// `sub_4493F0(a1)` after clamping the damper outputs.
    ApplySteering,
    /// `sub_54B9B0()`; the return value is in `timer_returns[index]`.
    TimerCall { index: usize },
}

fn clamp_symmetric(value: f32, limit: f32) -> f32 {
    // The x87 sequence keeps NaN and only replaces values strictly outside.
    if value < -limit {
        -limit
    } else if value > limit {
        limit
    } else {
        value
    }
}

/// Complete `sub_44BD80` state update (0x0044BD80..0x0044C41B).
///
/// The routine zeroes `+974/+978/+984`, then when `+90C != 0` updates the two
/// damper rates from the `+428..430` triple and `flt_593295`, clamps them to
/// `±(dword_67613C|140 * ptr_24c)`, applies the two integer-trigonometric gain
/// contributions, and finally the `dword_7C4CD4 <= 1` pedal coupling, the
/// timer return coupling (`0.07`/`0.05`, either plain or through `ptr_4c`) and
/// the `+920/+928` counter decay (`-1` when the 0.5 threshold or count <= 1,
/// else `-2`).  Every branch is the one in the annotated disassembly.
pub fn sub_44bd80_upgrade(
    state: &mut Sub44bd80State,
    globals: &Sub44bd80Globals,
    events: &mut Vec<Sub44bd80Event>,
) {
    state.pos_974 = 0.0;
    state.pos_978 = 0.0;
    state.acc_984 = 0.0;
    if !state.active {
        return;
    }

    if state.zero_lateral {
        state.rate_97c = 0.0;
        state.rate_980 = 0.0;
    } else {
        let v14 = globals.d67613c * state.ptr_24c;
        let v4 = globals.d676140 * state.ptr_24c;
        let a28 = state.q_428 - F_9P81 * state.s_38;
        let a20 = state.q_430 - F_9P81 * state.s_50;

        state.rate_97c *= D_0P75 as f32;
        if a20 < -1.5f32 {
            state.rate_97c -= a20 * v14 * DAMP_STEP;
        }
        state.rate_97c = clamp_symmetric(state.rate_97c, v14);

        state.rate_980 *= D_0P75 as f32;
        if a28.abs() > D_4P5 as f32 {
            state.rate_980 += a28 * v4 * DAMP_STEP;
        }
        state.rate_980 = clamp_symmetric(state.rate_980, v4);
        state.pos_978 = state.rate_980;

        if state.count_928 != 0 {
            let turns = (state.count_928 as f32) * SIN_SCALE;
            events.push(Sub44bd80Event::Sin { turns });
            let sum = retail_sin_turns(turns)
                * f64::from(state.gain_924)
                * f64::from(state.count_928)
                * f64::from(SIN_SCALE);
            state.pos_978 = (f64::from(state.pos_978) + sum) as f32;
        }
        state.pos_974 = state.rate_97c;

        if state.count_920 != 0 {
            let turns = (state.count_920 as f32) * SIN_SCALE;
            events.push(Sub44bd80Event::Sin { turns });
            let sum = retail_sin_turns(turns)
                * f64::from(state.gain_91c)
                * f64::from(state.count_920)
                * f64::from(SIN_SCALE);
            state.pos_974 = (f64::from(state.pos_974) + sum) as f32;
        }
        state.pos_974 = clamp_symmetric(state.pos_974, v4);
        state.pos_978 = clamp_symmetric(state.pos_978, v4);
        events.push(Sub44bd80Event::ApplySteering);
    }

    if globals.mode_7c4cd4 <= 1 {
        let inv90 = 1.0f32 / state.denom_90;
        let inv98 = 1.0f32 / state.denom_98;
        let half = D_0P5 as f32;
        let hi = globals.d676140;
        let lo = globals.d67613c;

        if state.k_558 <= state.k_55c {
            state.pos_978 += state.k_558 * hi * half * inv90;
        } else {
            state.pos_978 -= state.k_55c * hi * half * inv90;
        }
        if state.k_564 <= state.k_560 {
            state.pos_978 += state.k_564 * hi * half * inv90;
        } else {
            state.pos_978 -= state.k_560 * hi * half * inv90;
        }
        if state.k_558 <= state.k_564 {
            state.pos_974 += state.k_558 * lo * inv98;
        } else {
            state.pos_974 -= state.k_564 * lo * inv98;
        }
        if state.k_55c <= state.k_560 {
            state.pos_974 += state.k_55c * lo * inv98;
        } else {
            state.pos_974 -= state.k_560 * lo * inv98;
        }

        let sum = state.k_558 + state.k_55c + state.k_560 + state.k_564;
        state.acc_984 *= (D_0P125 as f32) * sum + 1.0f32;
        state.acc_984 += state.k_57c * (D_0P025 as f32);
    }

    let special = (state.flag_1f8 & 4) != 0
        && globals.d7c4bec <= 1
        && globals.d7c4bf4 != 1
        && globals.d7c4bf4 != 2;
    let gain = if special {
        f64::from(state.ptr_4c)
    } else {
        1.0
    };

    events.push(Sub44bd80Event::TimerCall { index: 0 });
    let e1 = (globals.timer_returns[0] * f64::from(state.acc_984)
        - D_0P5 * f64::from(state.acc_984))
        * D_0P07;
    state.pos_974 = (f64::from(state.pos_974) + e1 * gain) as f32;

    events.push(Sub44bd80Event::TimerCall { index: 1 });
    let e2 = (globals.timer_returns[1] * f64::from(state.acc_984)
        - D_0P5 * f64::from(state.acc_984))
        * D_0P05;
    state.pos_978 = (f64::from(state.pos_978) + e2 * gain) as f32;

    if state.count_920 > 0 {
        if state.ptr_24c.to_bits() as i32 >= 0x3F00_0000 {
            state.count_920 -= 1;
        } else if state.count_920 <= 1 {
            state.count_920 -= 1;
        } else {
            state.count_920 -= 2;
        }
    }
    if state.count_928 > 0 {
        if state.ptr_24c.to_bits() as i32 >= 0x3F00_0000 {
            state.count_928 -= 1;
        } else if state.count_928 <= 1 {
            state.count_928 -= 1;
        } else {
            state.count_928 -= 2;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004BB410 -- bar panel segments and percentage labels
// ---------------------------------------------------------------------------

/// Resolved entry of the `off_5B9680 + 7*group + row` table: the original
/// dereferences a 19-int row record.  `ints[2..10]` are the eight quad payload
/// words; `ints[11..19]` are the alternate (hit) payload.  `ints[1]` carries
/// the base x/y offset in its low/high 16-bit halves, `ints[10]` the alternate
/// offset and `ints[0]` the remaining table fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4bb410Row {
    pub ints: [i32; 19],
}

impl Default for Sub4bb410Row {
    fn default() -> Self {
        Self { ints: [0; 19] }
    }
}

impl Sub4bb410Row {
    fn quad_tex_a(&self) -> [i32; 8] {
        let mut out = [0i32; 8];
        out.copy_from_slice(&self.ints[2..10]);
        out
    }

    fn quad_tex_b(&self) -> [i32; 8] {
        let mut out = [0i32; 8];
        out.copy_from_slice(&self.ints[11..19]);
        out
    }

    fn offset_x(&self, int_index: usize) -> i32 {
        (self.ints[int_index] & 0xFFFF) as i16 as i32
    }

    fn offset_y(&self, int_index: usize) -> i32 {
        self.ints[int_index] >> 16
    }
}

/// Raw object bytes used by `sub_4BB410`: the function reads split 32-bit
/// fields at byte offsets `+8`, `+36`, `+38`, `+40`, `+42`, `+92`, `+112`,
/// `+116` and `+138..+188` (`+8*row` for rows up to 6).  `text` is the pointer
/// at `+124` (resolved to its C string).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4bb410State {
    pub raw: [u8; 256],
    pub text: Option<String>,
}

impl Default for Sub4bb410State {
    fn default() -> Self {
        Self {
            raw: [0u8; 256],
            text: None,
        }
    }
}

/// Scalars and global table lookups read by `sub_4BB410`.  `row_count` is the
/// high 16 bits of the resolved `off_5B945C` entry for `group = hi16(+92)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4bb410Env {
    pub dword_825d6c: bool,
    pub a2: bool,
    pub dword_7cb094: i32,
    pub clip_x: i32,
    pub clip_y: i32,
    pub row_count: i32,
}

/// Calls emitted by `sub_4BB410`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4bb410Event {
    /// `sub_538970(x0, y0, x1, y1, tex[0..8], color, -1)`.
    Quad {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        tex: [i32; 8],
        color: i32,
        mode: i32,
    },
    /// `sub_538CD0(x0, y0, x1, y1, color, color, color, color)`.
    FillRect {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: i32,
    },
    /// Explicit `sub_49F4B0(0)` before the centered name.
    SetSelector(i32),
    /// `sub_49F990(text, x, y_selector, y, align, color)`.
    DrawText {
        text: String,
        x: i32,
        y: i32,
        selector: i32,
        align: i32,
        color: i32,
    },
}

fn raw_i32(raw: &[u8; 256], off: usize) -> i32 {
    let mut b = [0u8; 4];
    b.copy_from_slice(&raw[off..off + 4]);
    i32::from_le_bytes(b)
}

fn raw_hi16(raw: &[u8; 256], off: usize) -> i32 {
    raw_i32(raw, off) >> 16
}

fn raw_f32(raw: &[u8; 256], off: usize) -> f32 {
    f32::from_bits(raw_i32(raw, off) as u32)
}

/// Writes a little-endian 32-bit value at a byte offset in a raw state.
pub fn sub_4bb410_put_i32(raw: &mut [u8; 256], off: usize, value: i32) {
    raw[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

/// Writes an `f32` bit pattern at a byte offset in a raw state.
pub fn sub_4bb410_put_f32(raw: &mut [u8; 256], off: usize, value: f32) {
    sub_4bb410_put_i32(raw, off, value.to_bits() as i32);
}

/// Writes the 16-bit value read by `*(int *)(raw + off) >> 16`, i.e. the
/// little-endian word at `off + 2`.  The original stores four adjacent row
/// rectangle dimensions this way, so each write must touch only those bytes.
pub fn sub_4bb410_put_hi16(raw: &mut [u8; 256], off: usize, value: i32) {
    raw[off + 2..off + 4].copy_from_slice(&(value as i16).to_le_bytes());
}

/// `sub_4B9060`: row rectangle `hi16(+140/+142) x hi16(+138/+144)` contains the
/// clip point at `dword_821B30/dword_821B34` with strict inequalities.
pub fn sub_4b9060_hit(raw: &[u8; 256], row: i32, clip_x: i32, clip_y: i32) -> bool {
    let base = 138 + (row as usize) * 8;
    let x0 = raw_hi16(raw, base + 2);
    let w = raw_hi16(raw, base + 4);
    let y0 = raw_hi16(raw, base);
    let h = raw_hi16(raw, base + 6);
    x0 < clip_x && x0 + w > clip_x && y0 < clip_y && y0 + h > clip_y
}

/// `sub_4B92C0`: round `value` to the nearest multiple of `step` (half up),
/// then clamp the result to the bit-pattern interval `[0.0, 1.0]`.
pub fn sub_4b92c0_quantize(step: f32, value: f32) -> f32 {
    let mut a1 = step;
    if a1.to_bits() as i32 > 0x3F80_0000 {
        a1 = 1.0;
    } else if value < 0.0 {
        a1 = 0.0;
    }
    let mut v5;
    if a1.to_bits() & 0x7FFF_FFFF != 0 {
        let q = value / a1;
        let fl = q.floor();
        let frac = (q - fl).abs();
        if frac.to_bits() & 0x7FFF_FFFF != 0 {
            let rounded = if (frac.to_bits() as i32) < 0x3F00_0000 {
                fl
            } else {
                fl + 1.0
            };
            v5 = rounded * a1;
        } else {
            v5 = value;
        }
    } else {
        v5 = value;
    }
    if v5.to_bits() as i32 > 0x3F80_0000 {
        v5 = 1.0;
    } else if v5 < 0.0 {
        v5 = 0.0;
    }
    v5
}

/// Complete `sub_4BB410` (0x004BB410..0x004BBC36).
///
/// It handles the global flag byte, the two-half quad and the five-segment
/// bracket for row 0, the offset quads for rows 2..6 (alternate record when
/// `sub_4B9060` hits the clip point), the centered row name, and the always
/// drawn `(percent%, percent%)` label at the right edge of the box.
pub fn sub_4bb410_upgrade(
    state: &mut Sub4bb410State,
    env: &Sub4bb410Env,
    rows: &[Sub4bb410Row],
    events: &mut Vec<Sub4bb410Event>,
) {
    if env.dword_825d6c && (state.raw[36] & 1) == 0 {
        state.raw[8] |= 1;
    }
    let color = if env.a2 { -1 } else { -13_305_387 };

    let mut i = 0;
    while i < env.row_count {
        let row = rows.get(i as usize).copied().unwrap_or_default();
        let alt = sub_4b9060_hit(&state.raw, i, env.clip_x, env.clip_y);
        match i {
            0 => {
                let x = raw_hi16(&state.raw, 10);
                let y = raw_hi16(&state.raw, 12);
                let w = raw_hi16(&state.raw, 142);
                let h = raw_hi16(&state.raw, 144);
                let tex = row.quad_tex_a();
                events.push(Sub4bb410Event::Quad {
                    x0: x + w / 2,
                    y0: y + h,
                    x1: x,
                    y1: y + h,
                    tex,
                    color: env.dword_7cb094,
                    mode: -1,
                });
                events.push(Sub4bb410Event::Quad {
                    x0: x + w / 2,
                    y0: y + h,
                    x1: x + w,
                    y1: y + h,
                    tex,
                    color: env.dword_7cb094,
                    mode: -1,
                });

                let x_left = raw_hi16(&state.raw, 140) + 16;
                let x_a = raw_hi16(&state.raw, 164) + raw_hi16(&state.raw, 166) - 3;
                let y2 = raw_hi16(&state.raw, 138) + raw_hi16(&state.raw, 144) - 4;
                let c_a = -1_735_393_264i32;
                let c_b = -1_743_230_462i32;
                events.push(Sub4bb410Event::FillRect {
                    x0: x_a,
                    y0: y2,
                    x1: x_left,
                    y1: y2,
                    color: c_a,
                });
                let x_b = raw_hi16(&state.raw, 180) + raw_hi16(&state.raw, 182) - 3;
                events.push(Sub4bb410Event::FillRect {
                    x0: x_b,
                    y0: y2,
                    x1: x_a,
                    y1: y2,
                    color: c_b,
                });
                let x_c = raw_hi16(&state.raw, 188) + 3;
                events.push(Sub4bb410Event::FillRect {
                    x0: x_c,
                    y0: y2,
                    x1: x_b,
                    y1: y2,
                    color: c_a,
                });
                let x_d = raw_hi16(&state.raw, 172) + 3;
                events.push(Sub4bb410Event::FillRect {
                    x0: x_d,
                    y0: y2,
                    x1: x_c,
                    y1: y2,
                    color: c_b,
                });
                let x_e = raw_hi16(&state.raw, 140) + raw_hi16(&state.raw, 142) - 16;
                events.push(Sub4bb410Event::FillRect {
                    x0: x_e,
                    y0: y2,
                    x1: x_d,
                    y1: y2,
                    color: c_a,
                });
            }
            2..=6 => {
                let base = 138 + (i as usize) * 8;
                let x_base = raw_hi16(&state.raw, base + 2);
                let y_base = raw_hi16(&state.raw, 12);
                let w = raw_hi16(&state.raw, base + 4);
                let h = raw_hi16(&state.raw, base + 6);
                let (int_index, tex) = if i >= 3 && alt {
                    (10usize, row.quad_tex_b())
                } else {
                    (1usize, row.quad_tex_a())
                };
                let x = row.offset_x(int_index) + x_base;
                let y = row.offset_y(int_index) + y_base;
                events.push(Sub4bb410Event::Quad {
                    x0: x + w,
                    y0: y + h,
                    x1: x,
                    y1: y + h,
                    tex,
                    color: env.dword_7cb094,
                    mode: -1,
                });
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(text) = state.text.clone() {
        let x = raw_hi16(&state.raw, 38);
        let y = raw_hi16(&state.raw, 36);
        let w = raw_hi16(&state.raw, 40);
        let h = raw_hi16(&state.raw, 42);
        let _ = w;
        let center_y = y + h / 2 - 7;
        events.push(Sub4bb410Event::SetSelector(0));
        events.push(Sub4bb410Event::DrawText {
            text,
            x: x - 10,
            y: center_y,
            selector: 0,
            align: 1,
            color,
        });
    }

    let p1 = sub_4b92c0_quantize(0.01, raw_f32(&state.raw, 112)) * 100.0;
    let p1 = if p1 >= 0.0 { p1 + 0.005 } else { p1 - 0.005 };
    let p2 = sub_4b92c0_quantize(0.01, raw_f32(&state.raw, 116)) * 100.0;
    let p2 = if p2 >= 0.0 { p2 + 0.005 } else { p2 - 0.005 };
    let p1 = p1 as i32;
    let p2 = p2 as i32;
    let text = format!("({p2:02}%, {p1:02}%)");
    events.push(Sub4bb410Event::DrawText {
        text,
        x: raw_hi16(&state.raw, 40) + raw_hi16(&state.raw, 38) + 10,
        y: raw_hi16(&state.raw, 36),
        selector: 0,
        align: 0,
        color,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_44bd80_zero_gate_and_zero_lateral_path() {
        let mut state = Sub44bd80State {
            active: false,
            pos_974: 9.0,
            pos_978: 8.0,
            acc_984: 7.0,
            rate_97c: 3.0,
            rate_980: 4.0,
            ..Default::default()
        };
        let globals = Sub44bd80Globals::default();
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert_eq!(state.pos_974, 0.0);
        assert_eq!(state.pos_978, 0.0);
        assert_eq!(state.acc_984, 0.0);
        assert_eq!(state.rate_97c, 3.0);
        assert!(events.is_empty());

        let mut state = Sub44bd80State {
            active: true,
            zero_lateral: true,
            rate_97c: 3.0,
            rate_980: 4.0,
            ..Default::default()
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert_eq!(state.rate_97c, 0.0);
        assert_eq!(state.rate_980, 0.0);
        // The timer pair always runs for an active object, even with the
        // damper branch skipped; acc_984 stays zero so the positions stay 0.
        assert_eq!(events.len(), 2);
        assert_eq!(events[0], Sub44bd80Event::TimerCall { index: 0 });
        assert_eq!(events[1], Sub44bd80Event::TimerCall { index: 1 });
    }

    #[test]
    fn sub_44bd80_main_damping_clamp_and_counter_decay() {
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.5,
            rate_97c: 0.4,
            rate_980: 0.4,
            denom_90: 1.0,
            denom_98: 1.0,
            ..Default::default()
        };
        let globals = Sub44bd80Globals {
            d67613c: 1.0,
            d676140: 1.0,
            mode_7c4cd4: 2,
            d7c4bec: 0,
            d7c4bf4: 0,
            timer_returns: [0.0, 0.0],
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert!((state.rate_97c - 0.3).abs() < 1e-6);
        assert!((state.rate_980 - 0.3).abs() < 1e-6);
        assert!((state.pos_974 - 0.3).abs() < 1e-6);
        assert!((state.pos_978 - 0.3).abs() < 1e-6);
        assert_eq!(
            events,
            vec![
                Sub44bd80Event::ApplySteering,
                Sub44bd80Event::TimerCall { index: 0 },
                Sub44bd80Event::TimerCall { index: 1 }
            ]
        );
        // Clamp branch and the >= 0.5 single-step branch.
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.5,
            rate_97c: 10.0,
            rate_980: -10.0,
            denom_90: 1.0,
            denom_98: 1.0,
            count_920: 5,
            count_928: 1,
            ..Default::default()
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert_eq!(state.rate_97c, 0.5);
        assert_eq!(state.rate_980, -0.5);
        assert_eq!(state.pos_974, 0.5);
        assert_eq!(state.pos_978, -0.5);
        assert_eq!(state.count_920, 4);
        assert_eq!(state.count_928, 0);

        // ptr_24c bits are < 0.5, so counts > 1 lose two per call.
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.25,
            count_920: 5,
            count_928: 3,
            denom_90: 1.0,
            denom_98: 1.0,
            ..Default::default()
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert_eq!(state.count_920, 3);
        assert_eq!(state.count_928, 1);
    }

    #[test]
    fn sub_44bd80_pedal_coupling_timers_and_special_gain() {
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.5,
            rate_97c: 0.4,
            rate_980: 0.4,
            denom_90: 1.0,
            denom_98: 1.0,
            k_558: 4.0,
            k_55c: 2.0,
            k_560: 1.0,
            k_564: 0.5,
            k_57c: 40.0,
            ptr_4c: 2.0,
            ..Default::default()
        };
        let globals = Sub44bd80Globals {
            d67613c: 1.0,
            d676140: 1.0,
            mode_7c4cd4: 0,
            d7c4bec: 0,
            d7c4bf4: 0,
            timer_returns: [2.0, 3.0],
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        // 0.3 - 1.0 + 0.25 = -0.45 and 0.3 - 0.5 - 1.0 = -1.2 before the
        // timer terms.  acc_984: 0 -> 40*0.025 = 1.0.
        assert!((state.pos_978 - (-0.325)).abs() < 1e-4);
        assert!((state.pos_974 - (-1.095)).abs() < 1e-4);
        assert!((state.acc_984 - 1.0).abs() < 1e-5);
        assert_eq!(
            events,
            vec![
                Sub44bd80Event::ApplySteering,
                Sub44bd80Event::TimerCall { index: 0 },
                Sub44bd80Event::TimerCall { index: 1 }
            ]
        );

        // Special branch: flag bit 2, mode <= 1, 7C4BF4 not 1/2, timer effect
        // multiplied by [[a1+218]+4C] = 2.0.
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.5,
            rate_97c: 0.4,
            rate_980: 0.4,
            denom_90: 1.0,
            denom_98: 1.0,
            k_558: 4.0,
            k_55c: 2.0,
            k_560: 1.0,
            k_564: 0.5,
            k_57c: 40.0,
            ptr_4c: 2.0,
            flag_1f8: 4,
            ..Default::default()
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert!((state.pos_974 - (-0.99)).abs() < 1e-4);
        assert!((state.pos_978 - (-0.2)).abs() < 1e-4);

        // The same flag with dword_7C4BEC > 1 takes the plain timer branch.
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 0.5,
            rate_97c: 0.4,
            rate_980: 0.4,
            denom_90: 1.0,
            denom_98: 1.0,
            k_558: 4.0,
            k_55c: 2.0,
            k_560: 1.0,
            k_564: 0.5,
            k_57c: 40.0,
            ptr_4c: 2.0,
            flag_1f8: 4,
            ..Default::default()
        };
        let mut globals2 = globals.clone();
        globals2.d7c4bec = 2;
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals2, &mut events);
        assert!((state.pos_974 - (-1.095)).abs() < 1e-4);
        assert!((state.pos_978 - (-0.325)).abs() < 1e-4);
    }

    #[test]
    fn sub_44bd80_trig_terms_use_twelfth_turn_and_gain() {
        let mut state = Sub44bd80State {
            active: true,
            ptr_24c: 10.0,
            count_928: 3,
            gain_924: 2.0,
            count_920: 6,
            gain_91c: 4.0,
            denom_90: 1.0,
            denom_98: 1.0,
            ..Default::default()
        };
        let globals = Sub44bd80Globals {
            d67613c: 1.0,
            d676140: 1.0,
            mode_7c4cd4: 2,
            d7c4bec: 0,
            d7c4bf4: 0,
            timer_returns: [0.0, 0.0],
        };
        let mut events = Vec::new();
        sub_44bd80_upgrade(&mut state, &globals, &mut events);
        assert_eq!(
            events[0],
            Sub44bd80Event::Sin {
                turns: 3.0 * SIN_SCALE
            }
        );
        assert_eq!(
            events[1],
            Sub44bd80Event::Sin {
                turns: 6.0 * SIN_SCALE
            }
        );
        let p978 = retail_sin_turns(3.0 * SIN_SCALE) * 2.0 * 3.0 * f64::from(SIN_SCALE);
        let p974 = retail_sin_turns(6.0 * SIN_SCALE) * 4.0 * 6.0 * f64::from(SIN_SCALE);
        assert!((f64::from(state.pos_978) - p978).abs() < 1e-6);
        assert!((f64::from(state.pos_974) - p974).abs() < 1e-6);
    }

    fn text_env(rows: i32) -> Sub4bb410Env {
        Sub4bb410Env {
            dword_825d6c: false,
            a2: false,
            dword_7cb094: 0x1122_3344,
            clip_x: 0,
            clip_y: 0,
            row_count: rows,
        }
    }

    #[test]
    fn sub_4bb410_row0_quads_and_border_segments() {
        let mut state = Sub4bb410State::default();
        sub_4bb410_put_hi16(&mut state.raw, 10, 100);
        sub_4bb410_put_hi16(&mut state.raw, 12, 50);
        sub_4bb410_put_hi16(&mut state.raw, 142, 80);
        sub_4bb410_put_hi16(&mut state.raw, 144, 20);
        sub_4bb410_put_hi16(&mut state.raw, 140, 100);
        sub_4bb410_put_hi16(&mut state.raw, 138, 50);
        sub_4bb410_put_hi16(&mut state.raw, 164, 10);
        sub_4bb410_put_hi16(&mut state.raw, 166, 20);
        sub_4bb410_put_hi16(&mut state.raw, 180, 30);
        sub_4bb410_put_hi16(&mut state.raw, 182, 40);
        sub_4bb410_put_hi16(&mut state.raw, 188, 50);
        sub_4bb410_put_hi16(&mut state.raw, 172, 60);
        sub_4bb410_put_hi16(&mut state.raw, 38, 100);
        sub_4bb410_put_hi16(&mut state.raw, 36, 50);
        sub_4bb410_put_hi16(&mut state.raw, 40, 80);
        sub_4bb410_put_hi16(&mut state.raw, 42, 20);
        sub_4bb410_put_f32(&mut state.raw, 112, 0.1234);
        sub_4bb410_put_f32(&mut state.raw, 116, 0.9876);
        let mut row = Sub4bb410Row::default();
        for (n, v) in row.ints.iter_mut().enumerate() {
            *v = 1000 + n as i32;
        }
        let mut events = Vec::new();
        sub_4bb410_upgrade(&mut state, &text_env(1), &[row], &mut events);

        let tex = row.quad_tex_a();
        assert_eq!(
            events[0],
            Sub4bb410Event::Quad {
                x0: 140,
                y0: 70,
                x1: 100,
                y1: 70,
                tex,
                color: 0x1122_3344,
                mode: -1
            }
        );
        assert_eq!(
            events[1],
            Sub4bb410Event::Quad {
                x0: 140,
                y0: 70,
                x1: 180,
                y1: 70,
                tex,
                color: 0x1122_3344,
                mode: -1
            }
        );
        let ca = -1_735_393_264i32;
        let cb = -1_743_230_462i32;
        let rects: Vec<_> = events[2..7].to_vec();
        assert_eq!(
            rects[0],
            Sub4bb410Event::FillRect {
                x0: 27,
                y0: 66,
                x1: 116,
                y1: 66,
                color: ca
            }
        );
        assert_eq!(
            rects[1],
            Sub4bb410Event::FillRect {
                x0: 67,
                y0: 66,
                x1: 27,
                y1: 66,
                color: cb
            }
        );
        assert_eq!(
            rects[2],
            Sub4bb410Event::FillRect {
                x0: 53,
                y0: 66,
                x1: 67,
                y1: 66,
                color: ca
            }
        );
        assert_eq!(
            rects[3],
            Sub4bb410Event::FillRect {
                x0: 63,
                y0: 66,
                x1: 53,
                y1: 66,
                color: cb
            }
        );
        assert_eq!(
            rects[4],
            Sub4bb410Event::FillRect {
                x0: 164,
                y0: 66,
                x1: 63,
                y1: 66,
                color: ca
            }
        );
        // Only the always-drawn percentage label remains, with the rounded
        // values 12% and 99% in the original argument order (116 first).
        assert_eq!(events.len(), 8);
        assert_eq!(
            events[7],
            Sub4bb410Event::DrawText {
                text: "(99%, 12%)".to_string(),
                x: 190,
                y: 50,
                selector: 0,
                align: 0,
                color: -13_305_387
            }
        );
    }

    #[test]
    fn sub_4bb410_rows_hit_alternate_record_and_global_flag() {
        let mut state = Sub4bb410State::default();
        sub_4bb410_put_hi16(&mut state.raw, 12, 50);
        let mut rows = vec![Sub4bb410Row::default(); 7];
        for (i, row) in rows.iter_mut().enumerate() {
            let base = 138 + i * 8;
            sub_4bb410_put_hi16(&mut state.raw, base, 0);
            sub_4bb410_put_hi16(&mut state.raw, base + 2, 10 * i as i32);
            sub_4bb410_put_hi16(&mut state.raw, base + 4, 20);
            sub_4bb410_put_hi16(&mut state.raw, base + 6, 10);
            row.ints[1] = (7 << 16) | 5;
            row.ints[10] = (13 << 16) | 11;
            row.ints[2] = 100 + i as i32;
            row.ints[11] = 200 + i as i32;
        }
        // Row 3 rectangle is x=30..50, y=0..10; the clip point is inside it.
        sub_4bb410_put_hi16(&mut state.raw, 138 + 3 * 8, 0);
        sub_4bb410_put_hi16(&mut state.raw, 140 + 3 * 8, 30);
        sub_4bb410_put_hi16(&mut state.raw, 142 + 3 * 8, 20);
        sub_4bb410_put_hi16(&mut state.raw, 144 + 3 * 8, 10);
        state.raw[36] = 0; // bit0 clear -> global flag sets raw[8] bit0
        let env = Sub4bb410Env {
            dword_825d6c: true,
            a2: true,
            dword_7cb094: 0x5566_7788,
            clip_x: 35,
            clip_y: 5,
            row_count: 7,
        };
        let mut events = Vec::new();
        sub_4bb410_upgrade(&mut state, &env, &rows, &mut events);
        assert_eq!(state.raw[8] & 1, 1);
        let quads: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, Sub4bb410Event::Quad { .. }))
            .collect();
        // i=0 contributes 2, i=2..6 contribute one each = 7.
        assert_eq!(quads.len(), 7);
        // i=2 uses the normal record: base x 20, offset (5,7), y base 50.
        match quads[2] {
            Sub4bb410Event::Quad {
                x0,
                y0,
                x1,
                y1,
                tex,
                color,
                mode,
            } => {
                assert_eq!((*x0, *y0, *x1, *y1), (45, 67, 25, 67));
                assert_eq!(tex[0], 102);
                assert_eq!((*color, *mode), (0x5566_7788, -1));
            }
            _ => unreachable!(),
        }
        // i=3 is the hit row, so alternate offset (11,13) and alternate tex.
        match quads[3] {
            Sub4bb410Event::Quad {
                x0,
                y0,
                x1,
                y1,
                tex,
                ..
            } => {
                assert_eq!((*x0, *y0, *x1, *y1), (61, 73, 41, 73));
                assert_eq!(tex[0], 203);
            }
            _ => unreachable!(),
        }
        // i=4 misses again and goes back to the normal record.
        match quads[4] {
            Sub4bb410Event::Quad { tex, .. } => assert_eq!(tex[0], 104),
            _ => unreachable!(),
        }
        // a2 != 0 makes the free text color -1; the format label is always
        // present and uses the rounded field values (0 and 0 here).
        assert!(events.iter().any(|e| matches!(
            e,
            Sub4bb410Event::DrawText { text, color: -1, .. } if text == "(00%, 00%)"
        )));
    }

    #[test]
    fn sub_4bb410_centered_name_and_percent_rounding() {
        let mut state = Sub4bb410State::default();
        state.text = Some("BRK".to_string());
        sub_4bb410_put_hi16(&mut state.raw, 38, 100);
        sub_4bb410_put_hi16(&mut state.raw, 36, 50);
        sub_4bb410_put_hi16(&mut state.raw, 40, 80);
        sub_4bb410_put_hi16(&mut state.raw, 42, 20);
        sub_4bb410_put_hi16(&mut state.raw, 92, 2);
        sub_4bb410_put_f32(&mut state.raw, 112, 0.1234);
        sub_4bb410_put_f32(&mut state.raw, 116, 0.9876);
        let mut events = Vec::new();
        sub_4bb410_upgrade(&mut state, &text_env(0), &[], &mut events);
        assert_eq!(
            events,
            vec![
                Sub4bb410Event::SetSelector(0),
                Sub4bb410Event::DrawText {
                    text: "BRK".to_string(),
                    x: 90,
                    y: 53,
                    selector: 0,
                    align: 1,
                    color: -13_305_387
                },
                Sub4bb410Event::DrawText {
                    text: "(99%, 12%)".to_string(),
                    x: 190,
                    y: 50,
                    selector: 0,
                    align: 0,
                    color: -13_305_387
                }
            ]
        );
        assert!((sub_4b92c0_quantize(0.01, 0.1234) - 0.12).abs() < 1e-6);
        assert!((sub_4b92c0_quantize(0.01, 0.9876) - 0.99).abs() < 1e-6);
        assert!((sub_4b92c0_quantize(0.01, 0.125) - 0.13).abs() < 1e-6);
        assert_eq!(sub_4b92c0_quantize(0.01, -0.5), 0.0);
        assert_eq!(sub_4b92c0_quantize(0.01, 1.5), 1.0);
    }
}
