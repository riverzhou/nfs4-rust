//! Round 60: full retail model for the remaining complex partial row
//! `sub_40EE90` (0x0040EE90, 1759 bytes).
//!
//! The function is re-derived from the complete IDA disassembly
//! (`0040EE90..0040F56F`, 522 instructions) rather than from the earlier leaf
//! formula model. Every memory read, stack local, x87 store width, comparison
//! polarity, callback order and final state write is represented below.
//! Calls into the rest of the vehicle simulation enter as [`Sub40ee90Host`],
//! so the tests observe their arguments and returned ST(0) values.

#![allow(dead_code, clippy::too_many_arguments, clippy::float_cmp)]

// ---------------------------------------------------------------------------
// 0x0040EE90 - slip / steering filter with x87 clamps and callback branches
// ---------------------------------------------------------------------------

/// Host callbacks invoked by `sub_40EE90`. Register/stack calling conventions
/// from the retail body are written on each method.
pub trait Sub40ee90Host {
    /// `0x00547250(double)`: called as `(field_434, field_43C)` (right-to-left
    /// pushes at `0x40EED7`/`0x40EEE0`); the returned ST(0) double is stored
    /// with `fstp dword [ebp-0x10]` at `0x40EEEB`, so this model takes f32.
    fn angle_547250(&mut self, field_434: f32, field_43c: f32) -> f32;

    /// `0x0040D650(ST0)`: receives `a1` in EAX at `0x40EEF1`; result stored with
    /// `fstp dword [ebp-0x1C]` at `0x40EEF6`.
    fn grip_40d650(&mut self, state: &Sub40ee90State) -> f32;

    /// `0x0040D910(ST0)`: receives `a1` in EAX at `0x40F111`; result stored with
    /// `fstp dword [ebp-0x50]` at `0x40F116`.
    fn slip_40d910(&mut self, state: &Sub40ee90State) -> f32;

    /// `0x0040D550(ST0)`: receives `a1` in EAX and its float argument on the
    /// stack at `0x40F1BB..0x40F1C7`; result is sign-flipped with `fchs` before
    /// the `fstp dword [ebp-0x50]` at `0x40F1CE`.
    fn scrub_40d550(&mut self, state: &Sub40ee90State, argument: f32) -> f32;

    /// `0x0040A140(EAX)`: receives `a1` in EAX at `0x40F3D6`; int returned in EAX.
    fn assist_40a140(&mut self, state: &Sub40ee90State) -> i32;

    /// `0x0044F170`: varargs sink. The body pushes
    /// `(12, 1, 60, field_2A4 + 11, "slip %0.2f", double(var_60))`.
    fn log_44f170(&mut self, a1: i32, a2: i32, a3: i32, a4: i32, format: &'static str, value: f64);
}

/// All engine globals read or written by `sub_40EE90`.
///
/// The eight coefficient dwords (`flt_5CCB30`, `dword_5CCAE0..5CCAF8`) are
/// runtime-initialised by `sub_40CD20`; in the IDA `.bss` they are `0xFFFFFFFF`
/// before that initialiser runs. They are explicit inputs here. The second
/// group is state mutated by this function and checked by later callers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub40ee90Globals {
    pub dword_7c4cf0: i32,
    pub flt_5ccb30: f32,
    pub dword_5ccae0: f32,
    pub dword_5ccae4: f32,
    pub dword_5ccaf8: f32,
    pub dword_5ccad4: f32,
    pub dword_5ccaf4: f32,
    pub dword_5ccaec: f32,
    pub dword_5ccae8: f32,
    pub dword_5ccadc: f32,
    pub dword_5ccad8: f32,
    pub dword_7c4cd4: u32,
    pub dword_7c4d10: u32,
    pub dword_853b5c: u32,
    pub lcg_5b2c48: u32,
    pub lcg_5b2c44: u32,
    // Writes performed by sub_40EE90.
    pub dword_689dbc: u32,
    pub flt_5ccb38: f32,
    pub flt_5ccb3c: f32,
    pub dword_5ccb40: u32,
    pub flt_5ccb44: f32,
}

impl Sub40ee90Globals {
    /// Neutral fixture with all clamps effectively disabled, except the
    /// always-written globals which start at zero.
    pub const fn neutral() -> Self {
        Self {
            dword_7c4cf0: 0,
            flt_5ccb30: 0.0,
            dword_5ccae0: 1.0,
            dword_5ccae4: 100.0,
            dword_5ccaf8: 0.0,
            dword_5ccad4: 100.0,
            dword_5ccaf4: 0.0,
            dword_5ccaec: 0.0,
            dword_5ccae8: 100.0,
            dword_5ccadc: 0.0,
            dword_5ccad8: 100.0,
            dword_7c4cd4: 1,
            dword_7c4d10: 3,
            dword_853b5c: 0,
            lcg_5b2c48: 1,
            lcg_5b2c44: 1,
            dword_689dbc: 0,
            flt_5ccb38: 0.0,
            flt_5ccb3c: 9.0,
            dword_5ccb40: 9,
            flt_5ccb44: 9.0,
        }
    }
}

/// The `a1` race-car / tyre block (`__usercall`, `a1` in EAX), flattened to
/// the exact fields touched by `sub_40EE90`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub40ee90State {
    /// Stand-in for the `a1` pointer returned in EAX (`mov eax,[ebp-0x58]`).
    pub token: u32,
    /// byte `[a1+0x5A9]`, bit 1 enters the dead sign-direction store.
    pub flags_5a9: u8,
    /// byte `[a1+0x1F8]`, bit 3 gates the assist callback and the D910 block.
    pub flags_1f8: u8,
    /// dword `[a1+0xF4]`, signed compare `< 20`.
    pub field_f4: i32,
    /// float `[a1+0x19C]`, steering reference.
    pub field_19c: f32,
    /// dword `[a1+0x1E8]`, compared with the LCG table index.
    pub field_1e8: i32,
    /// dword `[a1+0x2A4]`, logging identifier (`+11` pushed).
    pub field_2a4: i32,
    pub field_2dc: f32,
    pub field_2e0: f32,
    pub field_2e4: f32,
    pub field_428: f32,
    pub field_42c: f32,
    pub field_430: f32,
    pub field_434: f32,
    pub field_43c: f32,
    pub field_444: f32,
    pub field_510: f32,
    pub field_514: f32,
    pub field_558: f32,
    pub field_55c: f32,
    pub field_568: f32,
    pub field_56c: f32,
    pub field_570: f32,
    pub field_574: f32,
    pub field_804: f32,
    /// dword `[a1+0x824]` compared as signed raw bits with 0x410F0CB3.
    pub field_824: i32,
    /// float `[[a1+0x474]+0x1FC]`.
    pub rig_1fc: f32,
    /// float `[[a1+0x474]+0x2A4]`.
    pub rig_2a4: f32,
}

impl Sub40ee90State {
    pub fn fixture() -> Self {
        Self {
            token: 0xA1A1_0001,
            flags_5a9: 0,
            flags_1f8: 0,
            field_f4: 0,
            field_19c: 1.0,
            field_1e8: 0,
            field_2a4: 0,
            field_2dc: 1.0,
            field_2e0: 1.0,
            field_2e4: 1.0,
            field_428: 1.0,
            field_42c: 1.0,
            field_430: 1.0,
            field_434: 4.0,
            field_43c: 0.0,
            field_444: 0.0,
            field_510: 1.0,
            field_514: 1.0,
            field_558: 0.0,
            field_55c: 0.0,
            field_568: 0.0,
            field_56c: 0.0,
            field_570: 0.0,
            field_574: 0.0,
            field_804: 0.0,
            field_824: 0,
            rig_1fc: 0.0,
            rig_2a4: 0.0,
        }
    }
}

/// One observed external call, including the value produced by the callee.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub40ee90Call {
    Angle547250 {
        field_434: f32,
        field_43c: f32,
        result: f32,
    },
    Grip40d650 {
        result: f32,
    },
    Slip40d910 {
        result: f32,
    },
    Scrub40d550 {
        argument: f32,
        result: f32,
    },
    Assist40a140 {
        result: i32,
    },
    Log44f170 {
        a1: i32,
        a2: i32,
        a3: i32,
        a4: i32,
        format: &'static str,
        value: f64,
    },
}

/// Observable locals and rewritten state from one call.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub40ee90Outcome {
    /// EAX at `retn` (`0x40F56E`): the original `a1` pointer.
    pub eax: u32,
    pub calls: Vec<Sub40ee90Call>,
    pub var_10_angle: f32,
    pub var_1c_grip: f32,
    pub var_8: f32,
    pub var_3c: f32,
    pub var_2c: f32,
    pub var_30: f32,
    pub var_50: f32,
    pub var_c: f32,
    pub var_20: f32,
    /// `var_5c`: LCG hit.
    pub lcg_hit: bool,
    /// Dead local `[ebp-0x14]`: written at `0x40EED1`, never read.
    pub dead_direction: i32,
    /// `None` when the `var_20` block was entered but the raw-bit gate kept
    /// `[a1+0x510]` at zero; otherwise the exact `fstp dword` write.
    pub field_510_write: Option<f32>,
    /// Similar to above for `[a1+0x514]` (final forced 10.0 when LCG hit).
    pub field_514_write: Option<f32>,
    /// `Some(allow)` when `40A140` was actually called.
    pub assist_allow: Option<bool>,
}

/// x87 `FCOM(a, b)` sets CF when `a < b` or either operand is NaN.
#[inline]
fn x87_below_or_unordered(a: f32, b: f32) -> bool {
    !(a >= b)
}

/// x87 `FCOM(a, b)` sets ZF when either unordered or ordered-equal.
#[inline]
fn x87_equal_or_unordered(a: f32, b: f32) -> bool {
    !(a < b) && !(a > b)
}

/// The retail eight-instruction min/max clamp pair. The first compare jumps
/// on `jbe` (ordered `<=` *or* unordered), the second on `jnb` (ordered `>=`).
/// Consequently NaN passes the first min as NaN and is then replaced by
/// `-limit` by the second clamp.
#[inline]
fn clamp_x87_pair(value: f32, limit: f32) -> f32 {
    let upper = if x87_below_or_unordered(value, limit) || x87_equal_or_unordered(value, limit) {
        value
    } else {
        limit
    };
    if upper >= -limit {
        upper
    } else {
        -limit
    }
}

/// Full `sub_40EE90`. `globals` and `state` are updated in place; the returned
/// structure records every callback, intermediate x87 local and final write.
pub fn sub_40ee90_upgrade(
    state: &mut Sub40ee90State,
    globals: &mut Sub40ee90Globals,
    host: &mut dyn Sub40ee90Host,
) -> Sub40ee90Outcome {
    let mut calls = Vec::new();
    // [ebp-0x18] = 0x3F800000; the body only loads it, never rewrites it.
    let var_18 = 1.0f32;

    let flag = i32::from((state.flags_5a9 & 2) != 0);
    let dead_direction = if (flag ^ globals.dword_7c4cf0) == 0 {
        1
    } else {
        -1
    };

    let angle = host.angle_547250(state.field_434, state.field_43c);
    calls.push(Sub40ee90Call::Angle547250 {
        field_434: state.field_434,
        field_43c: state.field_43c,
        result: angle,
    });
    let var_10 = angle;

    let grip = host.grip_40d650(state);
    calls.push(Sub40ee90Call::Grip40d650 { result: grip });
    let var_1c = grip;

    // fld var_18 / fld1 / fsubrp -> (1-var_18)*0.05 held in ST; then
    // 1 - ST is stored once with fstp dword [5CCB38].
    let tmp = (1.0f64 - f64::from(var_18)) * 0.05f64;
    globals.flt_5ccb38 = (1.0f64 - tmp) as f32;

    let mut var_8 = (-f64::from(globals.flt_5ccb30) * f64::from(globals.dword_5ccae0)) as f32;
    var_8 = clamp_x87_pair(var_8, globals.dword_5ccae4);

    let mut var_3c = (f64::from(var_8) * 10.0f64) as f32;
    let var_24 = ((f64::from(state.field_19c) * f64::from(globals.dword_5ccaf8)).abs()) as f32;
    var_8 = clamp_x87_pair(var_8, var_24);

    var_3c = clamp_x87_pair(var_3c, globals.dword_5ccad4);
    var_3c = clamp_x87_pair(var_3c, state.field_19c);
    let var_28 = ((f64::from(state.field_19c) * f64::from(globals.dword_5ccaf4)).abs()) as f32;
    var_3c = clamp_x87_pair(var_3c, var_28);

    let var_38 = (f64::from(state.field_444) - f64::from(var_8)) as f32;
    let mut var_30 = (-f64::from(var_38) * f64::from(globals.dword_5ccaec)) as f32;
    var_30 = (f64::from(var_30) * 0.5f64) as f32;
    var_30 = clamp_x87_pair(var_30, globals.dword_5ccae8);

    let var_34 = (f64::from(state.field_434) - f64::from(var_3c)) as f32;
    let mut var_2c = (-f64::from(var_34) * f64::from(globals.dword_5ccadc)) as f32;
    var_2c = clamp_x87_pair(var_2c, globals.dword_5ccad8);

    let var_40 = (f64::from(state.field_804.abs()) - f64::from(state.field_43c)) as f32;

    let mut var_50;
    let mut var_5c = false;
    // fld var_40 / fld1 / fcompp compares 1.0 with var_40; jnb jumps to the
    // 40D550 path exactly when 1.0 >= var_40 (ordered). NaN takes 40D910.
    if 1.0f32 >= var_40 {
        let scrub = host.scrub_40d550(state, var_40);
        calls.push(Sub40ee90Call::Scrub40d550 {
            argument: var_40,
            result: scrub,
        });
        var_50 = -scrub;
    } else {
        let slip = host.slip_40d910(state);
        calls.push(Sub40ee90Call::Slip40d910 { result: slip });
        var_50 = slip;
        if (state.flags_1f8 & 8) != 0 && state.field_f4 < 20 {
            // fcomp sets ZF=1 for ordered-equal and for unordered; jnz skips.
            if x87_equal_or_unordered(var_50, state.rig_2a4) {
                let product = globals.lcg_5b2c48.wrapping_mul(globals.lcg_5b2c44);
                globals.dword_689dbc = product;
                globals.lcg_5b2c44 = product & 0xFFFF;
                let index = (14u32.wrapping_mul((product & 0x00FF_FF00) >> 8)) >> 16;
                if index == state.field_1e8 as u32 {
                    var_2c = (f64::from(var_2c) + 0.5f64) as f32;
                    var_30 = (f64::from(var_30) + f64::from(var_2c) * 0.5f64) as f32;
                    var_5c = true;
                }
            }
        }
    }

    let var_c = (f64::from(var_10.abs())
        * 4.0f64
        * f64::from(-state.field_434)
        * f64::from(var_1c)
        * f64::from(state.rig_1fc)) as f32;
    var_2c = (f64::from(var_2c) + f64::from(var_c)) as f32;

    // Signed raw-dword compare at 0x40F20A, not a float compare.
    if state.field_824 > 0x410F_0CB3i32 {
        let mut var_60 = (f64::from(var_10.abs())
            * 4.0f64
            * f64::from(-state.field_43c)
            * f64::from(var_1c)
            * f64::from(state.rig_1fc)
            * 0.25f64) as f32;
        if globals.dword_7c4cd4 == 0 || globals.dword_7c4cd4 == 2 {
            let sum = (f64::from(state.field_558)
                + f64::from(state.field_55c)
                + f64::from(state.field_568)
                + f64::from(state.field_56c))
                * 0.25f64;
            let var_54_first = sum as f32;
            let var_54 = (f64::from(var_54_first) * f64::from(0.25f32)) as f32;
            var_60 = ((1.0f64 + f64::from(var_54)) * f64::from(var_60)) as f32;
        }
        var_50 = (f64::from(var_50) + f64::from(var_60)) as f32;
        let log_a4 = state.field_2a4.wrapping_add(11);
        let log_value = f64::from(var_60);
        host.log_44f170(12, 1, 60, log_a4, "slip %0.2f", log_value);
        calls.push(Sub40ee90Call::Log44f170 {
            a1: 12,
            a2: 1,
            a3: 60,
            a4: log_a4,
            format: "slip %0.2f",
            value: log_value,
        });
    }

    // fld [434] / fmul 0.0125 / fsubr [var_30] / fstp dword [var_30].
    var_30 = (f64::from(var_30) - f64::from(state.field_434) * 0.0125f64) as f32;

    state.field_510 = 0.0f32;
    state.field_514 = 0.0f32;
    var_50 = (f64::from(var_50) * f64::from(var_18)) as f32;
    var_2c = (f64::from(var_2c) * f64::from(var_18)) as f32;
    // fld var_18 / fld 0.5 / fcom / jnb picks 0.5 only when 0.5 >= var_18.
    let var_18_capped = if 0.5f32 >= var_18 { 0.5 } else { var_18 };
    var_30 = (f64::from(var_30) * f64::from(var_18_capped)) as f32;

    let var_4 = state.field_434.abs();
    let var_20 = (f64::from(var_c.abs()) + f64::from(var_4) + f64::from(-3.0f32)) as f32;

    let mut field_510_write = None;
    let mut field_514_write = None;
    let mut assist_allow = None;

    // fld var_20 / fldz / fcompp; jnb skips when 0.0 >= var_20 (NaN enters).
    if !(0.0f32 >= var_20) {
        // Raw signed bit compare with 0x40000000 (2.0f32), not float >.
        if (var_20.to_bits() as i32) > 0x4000_0000i32 {
            let value = (f64::from(var_20) * f64::from(0.25f32)) as f32;
            state.field_510 = value;
            field_510_write = Some(value);
        }
        let value = (f64::from(var_20) * f64::from(0.5f32)) as f32;
        state.field_514 = value;
        field_514_write = Some(value);

        // fld var_1C / fld1 / fcompp; jbe skips when 1.0 <= var_1C.
        if 1.0f32 > var_1c {
            let k = (globals.dword_853b5c >> 2) & 7;
            // fild k / fmul 0.25; fld var_1C / fcompp; jnb skips.
            if !(f64::from(var_1c) >= f64::from(k) * 0.25f64) {
                if (state.flags_1f8 & 8) != 0 {
                    let level = host.assist_40a140(state);
                    calls.push(Sub40ee90Call::Assist40a140 { result: level });
                    let unsigned = level as u32;
                    let allow = if unsigned == 0 {
                        true
                    } else if unsigned == 1 {
                        (globals.dword_853b5c & 0x20) != 0
                    } else {
                        (globals.dword_853b5c & 0x60) == 0
                    };
                    assist_allow = Some(allow);

                    if allow {
                        let mut var_4c = 1.0f32;
                        if globals.dword_7c4cd4 == 0 || globals.dword_7c4cd4 == 2 {
                            let sum = (f64::from(state.field_568)
                                + f64::from(state.field_56c)
                                + f64::from(state.field_570)
                                + f64::from(state.field_574))
                                * 0.25f64;
                            let var_48 = sum as f32;
                            var_4c = (1.0f64 - f64::from(var_48) * 0.5f64) as f32;
                        }
                        match globals.dword_7c4d10 {
                            0 => {
                                var_2c = (f64::from(var_4c) * 0.8f64 * f64::from(var_2c)) as f32;
                                var_30 = ((2.0f64 - f64::from(var_4c)) * 1.5f64 * f64::from(var_30))
                                    as f32;
                            }
                            1 => {
                                var_2c = (f64::from(var_4c) * 0.9f64 * f64::from(var_2c)) as f32;
                                var_30 =
                                    ((2.0f64 - f64::from(var_4c)) * 1.25f64 * f64::from(var_30))
                                        as f32;
                            }
                            2 => {
                                var_2c = (f64::from(var_4c) * 0.95f64 * f64::from(var_2c)) as f32;
                                var_30 = ((2.0f64 - f64::from(var_4c)) * 1.1f64 * f64::from(var_30))
                                    as f32;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    if var_5c {
        state.field_514 = 10.0f32;
        field_514_write = Some(10.0);
    }

    state.field_428 = var_2c;
    state.field_42c = 0.0f32;
    state.field_430 = var_50;
    globals.flt_5ccb3c = 0.0f32;
    globals.dword_5ccb40 = 0;
    globals.flt_5ccb44 = 0.0f32;
    state.field_2dc = 0.0f32;
    state.field_2e0 = var_30;
    state.field_2e4 = 0.0f32;

    Sub40ee90Outcome {
        eax: state.token,
        calls,
        var_10_angle: var_10,
        var_1c_grip: var_1c,
        var_8,
        var_3c,
        var_2c,
        var_30,
        var_50,
        var_c,
        var_20,
        lcg_hit: var_5c,
        dead_direction,
        field_510_write,
        field_514_write,
        assist_allow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHost {
        angle: f32,
        grip: f32,
        slip: f32,
        scrub: f32,
        assist: i32,
        logging: Vec<(i32, i32, i32, i32, &'static str, f64)>,
    }

    impl TestHost {
        fn new() -> Self {
            Self {
                angle: 0.0,
                grip: 2.0,
                slip: 0.0,
                scrub: 0.0,
                assist: 0,
                logging: Vec::new(),
            }
        }
    }

    impl Sub40ee90Host for TestHost {
        fn angle_547250(&mut self, _field_434: f32, _field_43c: f32) -> f32 {
            self.angle
        }
        fn grip_40d650(&mut self, _state: &Sub40ee90State) -> f32 {
            self.grip
        }
        fn slip_40d910(&mut self, _state: &Sub40ee90State) -> f32 {
            self.slip
        }
        fn scrub_40d550(&mut self, _state: &Sub40ee90State, _argument: f32) -> f32 {
            self.scrub
        }
        fn assist_40a140(&mut self, _state: &Sub40ee90State) -> i32 {
            self.assist
        }
        fn log_44f170(
            &mut self,
            a1: i32,
            a2: i32,
            a3: i32,
            a4: i32,
            format: &'static str,
            value: f64,
        ) {
            self.logging.push((a1, a2, a3, a4, format, value));
        }
    }

    fn run() -> (Sub40ee90State, Sub40ee90Globals, TestHost, Sub40ee90Outcome) {
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        let outcome = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        (state, globals, host, outcome)
    }

    #[test]
    fn sub_40ee90_upgrade_else_branch_calls_and_all_writes() {
        let (state, globals, _host, out) = run();
        assert_eq!(out.eax, 0xA1A1_0001);
        assert_eq!(
            out.calls,
            vec![
                Sub40ee90Call::Angle547250 {
                    field_434: 4.0,
                    field_43c: 0.0,
                    result: 0.0,
                },
                Sub40ee90Call::Grip40d650 { result: 2.0 },
                Sub40ee90Call::Scrub40d550 {
                    argument: 0.0,
                    result: 0.0,
                },
            ]
        );
        assert_eq!(state.field_428.to_bits(), (-0.0f32).to_bits());
        assert_eq!(state.field_42c.to_bits(), 0);
        assert_eq!(state.field_430.to_bits(), (-0.0f32).to_bits());
        assert_eq!(state.field_2dc.to_bits(), 0);
        assert_eq!(state.field_2e4.to_bits(), 0);
        assert_eq!(state.field_2e0.to_bits(), (-0.05f32).to_bits());
        assert_eq!(state.field_510.to_bits(), 0);
        assert_eq!(state.field_514, 0.5);
        assert_eq!(out.field_510_write, None);
        assert_eq!(out.field_514_write, Some(0.5));
        assert_eq!(globals.flt_5ccb38.to_bits(), 1.0f32.to_bits());
        assert_eq!(globals.flt_5ccb3c.to_bits(), 0);
        assert_eq!(globals.dword_5ccb40, 0);
        assert_eq!(globals.flt_5ccb44.to_bits(), 0);
        assert_eq!(globals.dword_689dbc, 0);
        assert!(!out.lcg_hit);
        assert_eq!(out.var_20, 1.0);
        assert_eq!(out.var_c.to_bits(), (-0.0f32).to_bits());
        assert_eq!(out.dead_direction, 1);
    }

    #[test]
    fn sub_40ee90_upgrade_x87_symmetric_clamps_and_rounding() {
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        // Exercising every clamp with non-trivial values.
        globals.flt_5ccb30 = -0.75; // var_8 initial = 0.75
        globals.dword_5ccae0 = 3.0; // product 2.25
        globals.dword_5ccae4 = 2.0; // upper clamp -> 2.0
        globals.dword_5ccaf8 = 0.5; // var_24 = 0.5
        globals.dword_5ccad4 = 10.0;
        globals.dword_5ccaf4 = 0.25; // var_28 = 0.25
        globals.dword_5ccaec = 2.0;
        globals.dword_5ccae8 = 20.0;
        globals.dword_5ccadc = 1.5;
        globals.dword_5ccad8 = 25.0;
        state.field_19c = 1.0;
        state.field_434 = 2.0;
        state.field_444 = 1.0;
        host.grip = 1.0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);

        // var_8 = clamp(2.25, 2.0) then clamp(2.0, 0.5) = 0.5.
        assert_eq!(out.var_8, 0.5);
        // var_3c = 0.5*10 = 5; clamp to 10 stays 5; clamp to 1 -> 1;
        // clamp to 0.25 -> 0.25.
        assert_eq!(out.var_3c, 0.25);
        // var_38 = 1 - 0.5 = 0.5; var_30 = -0.5*2*0.5 = -0.5.
        // var_34 = 2 - 0.25 = 1.75; var_2c = -1.75*1.5 = -2.625.
        assert_eq!(out.var_2c.to_bits(), (-2.625f32).to_bits());
        // final subtraction of field_434*0.0125 = 0.025.
        assert_eq!(out.var_30.to_bits(), (-0.525f32).to_bits());
        assert_eq!(state.field_2e0.to_bits(), (-0.525f32).to_bits());
        // var_20 = 0 + |2| - 3 = -1: the conditional block is skipped.
        assert_eq!(out.var_20, -1.0);
        assert_eq!(out.field_514_write, None);
    }

    #[test]
    fn sub_40ee90_upgrade_d910_lcg_hit_and_miss() {
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        // var_40 = |field_804| - field_43c > 1 uses 40D910.
        state.field_43c = 0.0;
        state.field_804 = 4.0;
        state.field_444 = 0.0;
        state.flags_1f8 = 8;
        state.field_f4 = 19;
        host.slip = 1.5;
        state.rig_2a4 = 1.5;
        globals.lcg_5b2c48 = 1;
        globals.lcg_5b2c44 = 1;
        state.field_1e8 = 0;
        // Values chosen so field_510/514 are both later overwritten by hit.
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert!(out.lcg_hit);
        assert_eq!(globals.dword_689dbc, 1);
        assert_eq!(globals.lcg_5b2c44, 1);
        assert_eq!(
            out.calls,
            vec![
                Sub40ee90Call::Angle547250 {
                    field_434: 4.0,
                    field_43c: 0.0,
                    result: 0.0,
                },
                Sub40ee90Call::Grip40d650 { result: 2.0 },
                Sub40ee90Call::Slip40d910 { result: 1.5 },
            ]
        );
        assert_eq!(state.field_514, 10.0);
        assert_eq!(out.field_514_write, Some(10.0));
        assert_eq!(state.field_428, 0.5);
        assert_eq!(
            state.field_2e0.to_bits(),
            (0.5f32 * 0.5f32 - 0.05f32).to_bits()
        );

        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        state.field_804 = 4.0;
        state.flags_1f8 = 8;
        state.field_f4 = 19;
        host.slip = 1.5;
        state.rig_2a4 = 1.5;
        state.field_1e8 = 1; // does not match index 0
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert!(!out.lcg_hit);
        assert_eq!(globals.dword_689dbc, 1);
        assert_eq!(state.field_514, 0.5);
        assert_eq!(state.field_428.to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn sub_40ee90_upgrade_logging_paths_and_vararg_value() {
        // 0x410F0CB3 (8.9406f) gates the log; it is a signed raw compare.
        for past_threshold in [false, true] {
            for mode_uses_sum in [false, true] {
                let mut state = Sub40ee90State::fixture();
                let mut globals = Sub40ee90Globals::neutral();
                let mut host = TestHost::new();
                state.field_804 = if past_threshold { 9.0 } else { 8.0 };
                state.field_434 = 4.0;
                state.field_43c = 0.0;
                state.field_2a4 = 123;
                state.rig_1fc = 0.5;
                state.field_558 = 1.0;
                state.field_55c = 2.0;
                state.field_568 = 3.0;
                state.field_56c = 4.0;
                state.field_824 = 0x410F_0CB3 + if past_threshold { 1 } else { 0 };
                globals.dword_7c4cd4 = if mode_uses_sum { 2 } else { 1 };
                host.grip = 2.0;
                let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);

                let log_count = out
                    .calls
                    .iter()
                    .filter(|c| matches!(c, Sub40ee90Call::Log44f170 { .. }))
                    .count();
                if past_threshold {
                    assert_eq!(log_count, 1);
                    assert_eq!(host.logging.len(), 1);
                    let (a1, a2, a3, a4, fmt, value) = host.logging[0];
                    assert_eq!((a1, a2, a3, a4, fmt), (12, 1, 60, 134, "slip %0.2f"));
                    // var_60 = |0|*4*(-0)*2*0.5*0.25 = 0 here; pick a nonzero
                    // angle below in the separate value assertion.
                    assert_eq!(value, 0.0f64);
                } else {
                    assert_eq!(log_count, 0);
                    assert!(host.logging.is_empty());
                }
            }
        }

        // Non-zero var_60: log value is exact widening of the f32 var_60.
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        state.field_824 = 0x410F_0CB4;
        state.field_43c = 0.5;
        state.field_434 = 4.0;
        state.field_804 = 12.0; // keep var_40 > 1 path
        state.rig_1fc = 0.75;
        state.field_558 = 4.0;
        state.field_55c = 4.0;
        state.field_568 = 4.0;
        state.field_56c = 4.0;
        globals.dword_7c4cd4 = 0;
        host.angle = 2.0;
        host.grip = 3.0;
        host.slip = 0.0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        let (_, _, _, _, _, value) = host.logging[0];
        let base_var_60 = (2.0f64 * 4.0 * -0.5 * f64::from(3.0f32) * 0.75 * 0.25) as f32;
        let expected_var_60 = (2.0f64 * f64::from(base_var_60)) as f32;
        assert_eq!(value.to_bits(), f64::from(expected_var_60).to_bits());
        assert_eq!(out.field_514_write, Some(36.5));
        assert_eq!(state.field_510, 18.25);
        assert_eq!(state.field_514, 36.5);
    }

    #[test]
    fn sub_40ee90_upgrade_positive_distance_threshold_raw_bits() {
        // var_20 = |var_C| + |field_434| - 3. With var_C = 0 and
        // field_434 = 5.5 -> 2.5: raw bits 0x40200000 > 0x40000000.
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        state.field_434 = 5.5;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.var_20, 2.5);
        assert_eq!(out.field_510_write, Some(0.625));
        assert_eq!(state.field_510, 0.625);
        assert_eq!(state.field_514, 1.25);
        assert_eq!(out.field_514_write, Some(1.25));

        // Exactly 2.0 has bits == 0x40000000, so `jle` leaves 510 zero while
        // 514 is still 2.0*0.5.
        let mut state = Sub40ee90State::fixture();
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        state.field_434 = 5.0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.var_20, 2.0);
        assert_eq!(out.field_510_write, None);
        assert_eq!(state.field_510.to_bits(), 0);
        assert_eq!(out.field_514_write, Some(1.0));
    }

    #[test]
    fn sub_40ee90_upgrade_assist_gate_returns_and_scaling_modes() {
        // Setup: var_20=1>0, grip=0.5<1, k=3 (0.75 > 0.5), flags bit 3.
        let base = || {
            let mut state = Sub40ee90State::fixture();
            state.flags_1f8 = 8;
            state.field_434 = 4.0;
            state.field_43c = 0.0;
            state.field_804 = 0.0;
            state.field_444 = 0.0;
            let mut globals = Sub40ee90Globals::neutral();
            globals.dword_853b5c = 12; // k = (12>>2)&7 = 3
            globals.dword_7c4cd4 = 1; // keep var_4c = 1.0
            let mut host = TestHost::new();
            host.grip = 0.5;
            host.assist = 0;
            (state, globals, host)
        };

        // allow level 0 -> call; scaling mode 0.
        let (mut state, mut globals, mut host) = base();
        globals.dword_7c4d10 = 0;
        // ccadc=1 gives var_2c = -(4-0)= -4 before scaling.
        globals.dword_5ccadc = 1.0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.assist_allow, Some(true));
        assert_eq!(out.var_2c.to_bits(), (-4.0f32 * 0.8f32).to_bits());
        // var_30 before scaling = -0.05; (2-1)*1.5 = 1.5.
        assert_eq!(out.var_30.to_bits(), (-0.05f32 * 1.5f32).to_bits());
        assert_eq!(state.field_428.to_bits(), (-4.0f32 * 0.8f32).to_bits());
        assert!(out
            .calls
            .iter()
            .any(|c| matches!(c, Sub40ee90Call::Assist40a140 { result: 0 })));

        // Scaling mode 1 and 2 use 0.9/1.25 and 0.95/1.1.
        for (mode, m2, m30) in [(1u32, 0.9f64, 1.25f64), (2, 0.95, 1.1), (3, 1.0, 1.0)] {
            let (mut state, mut globals, mut host) = base();
            globals.dword_7c4d10 = mode;
            globals.dword_5ccadc = 1.0;
            let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
            assert_eq!(
                out.var_2c.to_bits(),
                ((f64::from(-4.0f32) * m2) as f32).to_bits()
            );
            assert_eq!(
                out.var_30.to_bits(),
                ((f64::from(-0.05f32) * m30) as f32).to_bits()
            );
        }

        // Non-zero assist level: 1 needs 0x20, >=2 needs neither 0x20 nor 0x40.
        for (level, bits, allow) in [
            (1i32, 0u32, false),
            (1, 0x20, true),
            (2, 0x20, false),
            (2, 0x40, false),
            (2, 0x0c, true),
            (-1, 0x0c, true),
            (-1, 0x20, false),
        ] {
            let (mut state, mut globals, mut host) = base();
            globals.dword_853b5c = 12 | bits; // still k = 3 since bits<0x80
            globals.dword_5ccadc = 1.0;
            globals.dword_7c4d10 = 0;
            host.assist = level;
            let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
            assert_eq!(out.assist_allow, Some(allow));
            if allow {
                assert_eq!(out.var_2c.to_bits(), (-4.0f32 * 0.8f32).to_bits());
            } else {
                assert_eq!(out.var_2c.to_bits(), (-4.0f32).to_bits());
            }
        }
    }

    #[test]
    fn sub_40ee90_upgrade_assist_call_gate_requires_flags_and_k_window() {
        // flags bit 3 clear: 40A140 is never called or recorded.
        let mut state = Sub40ee90State::fixture();
        state.flags_1f8 = 0;
        state.field_434 = 4.0;
        let mut globals = Sub40ee90Globals::neutral();
        globals.dword_853b5c = 12;
        let mut host = TestHost::new();
        host.grip = 0.5;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.assist_allow, None);
        assert!(!out
            .calls
            .iter()
            .any(|c| matches!(c, Sub40ee90Call::Assist40a140 { .. })));

        // flags set but k*0.25 <= var_1C: no call.
        for bits in [0u32, 4, 8] {
            let mut state = Sub40ee90State::fixture();
            state.flags_1f8 = 8;
            state.field_434 = 4.0;
            let mut globals = Sub40ee90Globals::neutral();
            globals.dword_853b5c = bits;
            let mut host = TestHost::new();
            host.grip = 0.5;
            let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
            assert_eq!(out.assist_allow, None);
        }
        // flags set, grip >= 1: no call.
        let mut state = Sub40ee90State::fixture();
        state.flags_1f8 = 8;
        state.field_434 = 4.0;
        let mut globals = Sub40ee90Globals::neutral();
        globals.dword_853b5c = 12;
        let mut host = TestHost::new();
        host.grip = 1.0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.assist_allow, None);
    }

    #[test]
    fn sub_40ee90_upgrade_nan_and_dead_sign_semantics() {
        // The min clamp keeps NaN (jbe on unordered), then the max clamp
        // replaces it with -limit. limit = 100 -> var_8 = -100.
        assert_eq!(clamp_x87_pair(f32::NAN, 100.0), -100.0);
        assert_eq!(clamp_x87_pair(1.0, 100.0), 1.0);
        assert_eq!(clamp_x87_pair(200.0, 100.0), 100.0);
        assert_eq!(clamp_x87_pair(-200.0, 100.0), -100.0);

        // var_40 NaN takes the 40D910 branch (`jnb` false on unordered).
        let mut state = Sub40ee90State::fixture();
        state.field_43c = f32::NAN;
        state.field_434 = f32::NAN;
        state.field_804 = 4.0;
        let mut globals = Sub40ee90Globals::neutral();
        let mut host = TestHost::new();
        host.slip = 7.0;
        state.rig_2a4 = f32::NAN; // ZF=1 on unordered: LCG block still entered
        state.flags_1f8 = 0; // skip LCG so only the call-path is asserted
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert!(matches!(
            out.calls[2],
            Sub40ee90Call::Slip40d910 { result: 7.0 }
        ));
        assert!(out.var_20.is_nan()); // enters the conditional block
                                      // NaN var_20: to_bits is positive quiet NaN > 0x40000000, so 510 is
                                      // written with a NaN; 514 too.
        assert!(state.field_510.is_nan());
        assert!(state.field_514.is_nan());

        // Dead sign-direction local depends on (flags_5a9 & 2) xor 7C4CF0.
        let mut state = Sub40ee90State::fixture();
        state.flags_5a9 = 2;
        let mut globals = Sub40ee90Globals::neutral();
        globals.dword_7c4cf0 = 0;
        let mut host = TestHost::new();
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.dead_direction, -1);
        state.flags_5a9 = 0;
        globals.dword_7c4cf0 = 0;
        let out = sub_40ee90_upgrade(&mut state, &mut globals, &mut host);
        assert_eq!(out.dead_direction, 1);
    }
}
