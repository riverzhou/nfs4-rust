//! Round 61: full retail models for the remaining complex group-B partial
//! rows. `sub_42D2E0` is re-derived from the complete disassembly at
//! `0x0042D2E0..0x0042DBBC` and `re/decompiled/all/0042D2E0_sub_42D2E0.c`.
//!
//! The model keeps the original register calling convention explicit: every
//! callee receives the same `eax/edx/ecx/ebx` values and pushed stack
//! arguments as the retail code, and the two callees whose `ecx` remains live
//! (`sub_42A340`, `funcs_42D34A`) return that register to the caller.

#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// 0x0042D2E0 — full indoor audio gain/mix state machine
// ---------------------------------------------------------------------------

/// All memory read by `sub_42D2E0` before its first side effect.
///
/// Offsets are relative to `a1` unless the field name carries the absolute
/// retail global address. Floats keep their exact `f32` representation.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub42d2e0Input {
    pub a1: u32,
    /// `eax, edx, ecx, ebx` arguments of the `__userpurge` entry.
    pub a2: i32,
    pub a3: i32,
    pub a4: i32,
    /// Four stack arguments at `[ebp+arg_0] .. [ebp+arg_C]`.
    pub a5: i32,
    pub a6: i32,
    pub a7: i32,
    pub a8: i32,
    pub field_1ec: i32,
    pub pos: [f32; 3],
    pub field_f8: i32,
    pub field_43c: f32,
    pub field_1d8: i32,
    pub field_80: f32,
    pub field_19c: f32,
    pub field_dc_bits: u32,
    pub field_1a4: u16,
    pub field_a0c: i32,
    pub field_140: u16,
    pub field_1e8: i32,
    pub field_450: u8,
    pub mix_acc_5cf040: i32,
    pub field_474_174: i32,
    pub field_474_178: i32,
    pub field_4e0: i32,
    pub field_57c: f32,
    pub enabled_5aebf4: u32,
    pub selector_7c4ce4: i32,
    pub dword_7c4bec: i32,
    pub dword_7c4be4: i32,
    pub dword_7c3d04: i32,
    pub dword_7c4cd4: i32,
    pub dword_5cefe0: i32,
    pub dword_5cefe4: i32,
    pub dword_5cefd4: i32,
    pub dword_5cefd0: i32,
    pub dword_5aec04: u32,
    pub engine_kind_7c4d84: i32,
    pub handle_5cf0b0: u32,
    pub handle_5cf25c: u32,
    pub handle_5cf254: u32,
}

/// Globals written after the gate has passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub42d2e0Output {
    pub result: i32,
    pub dword_5cefd4: i32,
    pub dword_5cefd0: i32,
    pub mix_acc_5cf040: i32,
    pub byte_5cf094: bool,
}

/// Register/stack view of every external call made by `sub_42D2E0`.
///
/// The callbacks are deliberately an explicit host boundary: their bodies are
/// outside this function, but the target function's use of their results and
/// of the post-call `ecx` register is fully represented.
pub trait Sub42d2e0Host {
    /// `sub_42A340(eax=a1, edx=a8, ecx=a3, ebx=a4)`; returns `ecx` on return.
    fn call_42a340(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32) -> i32;
    /// `sub_422310(eax=a1, edx=a6, ecx=live_ecx, ebx=a8)`.
    fn call_422310(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32);
    /// `funcs_42D34A[selector](eax=a1, edx=a6, ecx=selector, ebx=a8)`.
    /// Returns the post-call `ecx` consumed by `sub_421B80`.
    fn call_42d34a(&mut self, index: i32, eax: u32, edx: i32, ecx: i32, ebx: i32) -> i32;
    /// `sub_421B80` is `__thiscall`, so its `this` is the live `ecx`.
    fn call_421b80(&mut self, this: u32);
    /// `sub_439AB0(eax=&pos, edx=field_f8, ebx=a1+0xF8)`.
    fn call_439ab0(&mut self, pos: [f32; 3], edx: i32, ebx: u32) -> i32;
    /// `sub_42E5A0(eax=a1)` returns `al`.
    fn call_42e5a0(&mut self, eax: u32) -> u8;
    /// `sub_42E680(eax=zero_extended_al)`.
    fn call_42e680(&mut self, eax: i32);
    /// `sub_42E1F0(eax, edx, ecx, ebx, push_1_arg)`.
    fn call_42e1f0(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32, stack0: i32);
    /// `sub_43DED0(eax=a8)`.
    fn call_43ded0(&mut self, al: i32) -> i32;
    /// `sub_5474D8(ecx, edx)` returns a 64-bit value in `edx:eax`.
    fn call_5474d8(&mut self, ecx: i32, edx: i32) -> u64;
    /// `sub_42F190(eax, edx, ecx, ebx, stack0..3)`.
    fn call_42f190(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack: [i32; 4]);
    /// `sub_54ADF0(eax=handle, edx=value)`.
    fn call_54adf0(&mut self, eax: u32, edx: i32);
    /// `sub_54B19C(eax=handle, edx=value)`.
    fn call_54b19c(&mut self, eax: u32, edx: i32);
    /// `sub_54B1D0(eax=handle, edx=value)` returns the function result.
    fn call_54b1d0(&mut self, eax: u32, edx: i32) -> i32;
}

fn clamp_pair(v: i32, lo: i32, hi: i32) -> i32 {
    if v > hi {
        hi
    } else if v < lo {
        lo
    } else {
        v
    }
}

/// `sub_42D2E0` @ 0x0042D2E0.
///
/// Returns `[a1+0x1EC]` without any side effect when `5AEBF4 == 0`. Otherwise
/// the callback/global pipeline runs in exact disassembly order: the
/// selector callback, the `421B80` gate, the 5625/10000 quality scale, the
/// state switch (`2,7,10,11,12,13`), the two `5CEFD4` wraparound triggers,
/// the selector-3/6 `5CEFD0` toggle, the two `43DED0` passes, the
/// `5CF040[a1+0x1E8]` asymmetric smoother, the two fixed-point scalings, the
/// random `42E1F0(18)` branch and finally `42F190` plus the two/three handle
/// calls. The return value is always the `sub_54B1D0` result on this path.
pub fn sub_42d2e0_upgrade(input: &Sub42d2e0Input, host: &mut dyn Sub42d2e0Host) -> Sub42d2e0Output {
    let mut out = Sub42d2e0Output {
        result: input.field_1ec,
        dword_5cefd4: input.dword_5cefd4,
        dword_5cefd0: input.dword_5cefd0,
        mix_acc_5cf040: input.mix_acc_5cf040,
        byte_5cf094: false,
    };

    // 0042D2F4..0042D30C: these reads happen before the 5AEBF4 gate.
    let scale_source = if input.a8 != 0 {
        input.dword_5cefe4
    } else {
        input.dword_5cefe0
    };

    if input.enabled_5aebf4 == 0 {
        return out;
    }

    // 0042D322..0042D369
    let post_a340_ecx = host.call_42a340(input.a1, input.a8, input.a3, input.a4);
    host.call_422310(input.a1, input.a6, post_a340_ecx, input.a8);
    let post_selector_ecx = host.call_42d34a(
        input.selector_7c4ce4,
        input.a1,
        input.a6,
        input.selector_7c4ce4,
        input.a8,
    );
    if (input.dword_7c4bec == 1 && input.a8 == 0) || input.dword_7c4bec != 1 {
        host.call_421b80(post_selector_ecx as u32);
    }

    // 0042D36E..0042D432: scale and absolute speed/distance term.
    let scale = if input.dword_7c4be4 != 0 { 10000 } else { 5625 };
    // `fld f32; call __CHP; fistp` rounds the float with the x87 rounding
    // mode; ties-to-even is the default retail mode.
    let rounded_43c = input.field_43c.round_ties_even() as i32;
    let abs_round = rounded_43c.wrapping_abs();
    let mut v30 = 2i32.wrapping_mul(abs_round);
    let modulo = 8i32.wrapping_sub(v30.wrapping_div(16)).max(3);
    let mut v44 = 11i32.wrapping_mul(v30) >> 3;
    let mut gain = if input.a2 < scale {
        (127i32.wrapping_mul(scale.wrapping_sub(input.a2))) / scale
    } else {
        0
    };
    if input.a2 < scale {
        v44 = ((scale - input.a2).wrapping_mul(v44)) / scale;
    } else {
        v44 = 0;
    }
    v44 = v44.min(127);

    // 0042D447..0042D4C6: ratio and the three floats handed to sub_439AB0.
    let product = input.a4.wrapping_mul(input.a3);
    let mut v35 = (product as i64 / 65536) as i32;
    v35 = clamp_pair(v35, 0, 100);

    let matcher_ret = host.call_439ab0(input.pos, input.field_f8, input.a1.wrapping_add(0xF8));

    // 0042D4C9..0042D4E9
    let pair_return = host.call_42e5a0(input.a1);
    if input.dword_7c4bec != 1 {
        host.call_42e680(i32::from(pair_return));
        out.byte_5cf094 = true;
    }

    let mut trigger_gain_10 = 0x40i32;
    if matcher_ret != 0 {
        v30 = v30.wrapping_add(0x1E);
        trigger_gain_10 = 0x5Ei32;
    }

    // 0042D501..0042D52C: the branch gain pair used by sub_42E1F0.
    let branch_gain = if input.dword_7c4bec == 1 {
        if input.a8 != 0 {
            0xC000i32
        } else {
            0x3FFFi32
        }
    } else {
        0
    };
    let branch_flag = input.dword_7c4bec == 1;

    // 0042D52C..0042D61B: state switch and the first wrap trigger.
    let state = input.field_1d8;
    let scaled_state_gain = (50i32.wrapping_mul(input.dword_7c3d04).wrapping_mul(v44)) >> 14;
    match state {
        2 | 10 | 11 | 13 => {
            v30 = v30.wrapping_add(v30 >> 2);
            trigger_gain_10 = 0x18;
        }
        12 => {
            v30 = v30.wrapping_add(v30 >> 2);
            trigger_gain_10 = 0x18;
            out.dword_5cefd4 = (out.dword_5cefd4.wrapping_add(1)) % modulo;
            if out.dword_5cefd4 == 0
                && (input.field_dc_bits as i32) < 0x3E4C_CCCD
                && input.selector_7c4ce4 != 18
            {
                let voice = if state == 7 || state == 12 { 40 } else { 64 };
                host.call_42e1f0(
                    input.handle_5cf0b0,
                    0x1C,
                    scaled_state_gain,
                    if branch_flag { branch_gain } else { 0 },
                    voice,
                );
            }
        }
        7 => {
            out.dword_5cefd4 = (out.dword_5cefd4.wrapping_add(1)) % modulo;
            if out.dword_5cefd4 == 0
                && (input.field_dc_bits as i32) < 0x3E4C_CCCD
                && input.selector_7c4ce4 != 18
            {
                let voice = if state == 7 || state == 12 { 40 } else { 64 };
                host.call_42e1f0(
                    input.handle_5cf0b0,
                    0x1C,
                    scaled_state_gain,
                    if branch_flag { branch_gain } else { 0 },
                    voice,
                );
            }
        }
        _ => {}
    }

    // 0042D61B..0042D6DA: second, independent wrap trigger.
    if input.field_a0c != 0
        && input.field_1a4 == 0
        && f64::from(input.field_80) > 0.9
        && f64::from(input.field_19c) > 5.0
    {
        out.dword_5cefd4 = (out.dword_5cefd4.wrapping_add(1)) % modulo;
        if out.dword_5cefd4 == 0 && (input.field_dc_bits as i32) < 0x3E4C_CCCD {
            host.call_42e1f0(
                input.handle_5cf0b0,
                0x1D,
                scaled_state_gain,
                if branch_flag { branch_gain } else { 0 },
                0x40,
            );
        }
    }

    // 0042D6DA..0042D75B: selector 3/6 road-node window toggles 5CEFD0.
    let selector_in_window = (input.selector_7c4ce4 == 3 && (577..=592).contains(&input.field_f8))
        || (input.selector_7c4ce4 == 6 && (587..=601).contains(&input.field_f8));
    if selector_in_window {
        if input.field_140 != 0 {
            out.dword_5cefd0 = if input.dword_5cefd0 != 0 { 0 } else { 30 };
        } else {
            out.dword_5cefd0 = 0;
        }
    } else {
        out.dword_5cefd0 = 0;
    }

    // 0042D75B..0042D7F7
    v30 = v30.wrapping_add(out.dword_5cefd0);
    trigger_gain_10 = out.dword_5cefd0.wrapping_add(0x40);
    if v30 > 0x7F {
        v30 = 0x7F;
    }
    let mut var_64 = input.a2;
    let mut var_4c;
    // Short-circuit dispatch at 0042D77C..0042D7A8: the first call branches
    // only on result 1; result 2 does not stop the second query, which
    // branches only on result 2. Only the "neither hit" path scales v30.
    let first_ded0 = host.call_43ded0(input.a8);
    let special = if first_ded0 == 1 {
        true
    } else {
        host.call_43ded0(input.a8) == 2
    };
    if special {
        var_4c = 0x7F - scale_source;
        var_64 = 0;
    } else {
        if var_64 > 0 && var_64 <= 0x31 {
            var_4c = ((0x31i32.wrapping_sub(var_64)).wrapping_mul(scale_source >> 1)) / 0x31;
        } else {
            var_4c = 0;
        }
        v30 = (v30.wrapping_mul(6)) / 10;
    }
    if var_4c.wrapping_add(scale_source) > 0x7F {
        var_4c = 0x7F - scale_source;
    }

    // 0042D812..0042D8E4: asymmetric smoother on dword_5CF040.
    let dyn_value = i32::from(input.field_450);
    let old = input.mix_acc_5cf040;
    let smoothed = if dyn_value >= old {
        old.wrapping_add((dyn_value - old) / 2)
    } else {
        old.wrapping_add((dyn_value - old) / 8)
    };
    out.mix_acc_5cf040 = smoothed;
    let mut proximity = smoothed.min(0xFF);
    let mut gain_127 = 127i32;
    let mut v34 = gain;
    v34 = ((v35.wrapping_add(40)).wrapping_mul(v34)) >> 7;
    v34 = clamp_pair(v34, 0, 127);
    gain_127 = (gain_127.wrapping_mul(v34)) >> 7;
    v30 = (v30.wrapping_mul(v34)) >> 7;

    // 0042D8EE..0042D9F0: 112-byte stride table and distance ratio.
    let kind: i32 = if input.engine_kind_7c4d84 == 1 {
        0x82
    } else {
        0x73
    };
    let denom = 150i32.wrapping_mul(input.field_474_178);
    let numerator = kind.wrapping_mul(
        input
            .field_4e0
            .wrapping_sub(input.field_474_174 >> 1)
            .wrapping_shl(9),
    );
    let mut distance: i32 = 0;
    if denom != 0 {
        let q = numerator / denom;
        distance = if q >= 0x1FF {
            0x1FF
        } else if q < 0 {
            0
        } else {
            q
        };
    }
    let v14 = proximity >> 1;

    // 0042D9F3..0042DA9E: random branch gated by selector 7C4CD4 and field57C.
    if (input.dword_7c4cd4 == 0 || input.dword_7c4cd4 == 2) && f64::from(input.field_57c) > 0.5 {
        let r1 = host.call_5474d8(100, 0);
        let rem1 = (r1 % 100) as u32;
        if rem1 > 0x5A {
            distance = distance.saturating_sub(40).max(0);
            let r2 = host.call_5474d8(100, 0);
            let rem2 = (r2 % 100) as u32;
            if rem2 > 0x5F {
                let r3 = host.call_5474d8(100, rem2 as i32);
                let stack0 = (r3 as u32 & 0x7F) as i32;
                let voice_gain = ((scale_source.wrapping_add(var_4c))
                    .wrapping_mul(input.dword_7c3d04)
                    .wrapping_mul(gain_127))
                    >> 14;
                host.call_42e1f0(input.handle_5cf0b0, 0x12, voice_gain, 0, stack0);
            }
        }
    }

    // 0042DA9E..0042DAE4: the four stack arguments are pushed right-to-left,
    // so stack[0..4] is [a3, arg_0, arg_8, arg_C].
    let f190_eax = ((scale_source.wrapping_add(var_4c))
        .wrapping_mul(input.dword_7c3d04)
        .wrapping_mul(gain_127))
        >> 14;
    host.call_42f190(
        f190_eax,
        distance,
        var_64,
        v14,
        [input.a3, input.a5, input.a7, input.a8],
    );

    // 0042DAE4..0042DB2D
    let mut var_54 = if input.dword_7c4be4 == 2 || input.dword_7c4be4 == 3 {
        input.a5
    } else {
        0
    };
    if input.dword_7c4bec == 1 {
        var_54 = if input.dword_5aec04 != 0 {
            if input.a8 != 0 {
                0xC000
            } else {
                0x3FFF
            }
        } else {
            0
        };
    }

    // 0042DB2D..0042DBB6: handle selection and final three-call sequence.
    let (handle, audio_gain) = if input.dword_7c4bec == 1 && input.a8 != 0 {
        (
            input.handle_5cf25c,
            ((input.dword_5cefe4.wrapping_add(0x19))
                .wrapping_mul(input.dword_7c3d04)
                .wrapping_mul(v30))
                >> 14,
        )
    } else {
        (
            input.handle_5cf254,
            ((input.dword_5cefe0.wrapping_add(0x19))
                .wrapping_mul(input.dword_7c3d04)
                .wrapping_mul(v30))
                >> 14,
        )
    };
    host.call_54adf0(handle, audio_gain);
    host.call_54b19c(handle, trigger_gain_10);
    out.result = host.call_54b1d0(handle, var_54);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Call {
        A340 {
            eax: u32,
            edx: i32,
            ecx: i32,
            ebx: i32,
        },
        C422310 {
            eax: u32,
            edx: i32,
            ecx: i32,
            ebx: i32,
        },
        D34A {
            index: i32,
            eax: u32,
            edx: i32,
            ecx: i32,
            ebx: i32,
        },
        C421B80 {
            this: u32,
        },
        C439AB0 {
            pos: [f32; 3],
            edx: i32,
            ebx: u32,
        },
        C42E5A0 {
            eax: u32,
        },
        C42E680 {
            eax: i32,
        },
        C42E1F0 {
            eax: u32,
            edx: i32,
            ecx: i32,
            ebx: i32,
            stack0: i32,
        },
        C43DED0 {
            al: i32,
        },
        C5474D8 {
            ecx: i32,
            edx: i32,
        },
        C42F190 {
            eax: i32,
            edx: i32,
            ecx: i32,
            ebx: i32,
            stack: [i32; 4],
        },
        C54ADF0 {
            eax: u32,
            edx: i32,
        },
        C54B19C {
            eax: u32,
            edx: i32,
        },
        C54B1D0 {
            eax: u32,
            edx: i32,
        },
    }

    struct Mock {
        calls: Vec<Call>,
        post_a340_ecx: i32,
        post_selector_ecx: i32,
        matcher_ret: i32,
        pair_return: u8,
        ded0: Vec<i32>,
        ded0_calls: usize,
        randoms: Vec<u64>,
        random_calls: usize,
        final_ret: i32,
    }

    impl Mock {
        fn new() -> Self {
            Self {
                calls: Vec::new(),
                post_a340_ecx: 0x1111,
                post_selector_ecx: 0x2222,
                matcher_ret: 0,
                pair_return: 0,
                ded0: vec![0],
                ded0_calls: 0,
                randoms: vec![],
                random_calls: 0,
                final_ret: 0x1234,
            }
        }
    }

    impl Sub42d2e0Host for Mock {
        fn call_42a340(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32) -> i32 {
            self.calls.push(Call::A340 { eax, edx, ecx, ebx });
            self.post_a340_ecx
        }
        fn call_422310(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32) {
            self.calls.push(Call::C422310 { eax, edx, ecx, ebx });
        }
        fn call_42d34a(&mut self, index: i32, eax: u32, edx: i32, ecx: i32, ebx: i32) -> i32 {
            self.calls.push(Call::D34A {
                index,
                eax,
                edx,
                ecx,
                ebx,
            });
            self.post_selector_ecx
        }
        fn call_421b80(&mut self, this: u32) {
            self.calls.push(Call::C421B80 { this });
        }
        fn call_439ab0(&mut self, pos: [f32; 3], edx: i32, ebx: u32) -> i32 {
            self.calls.push(Call::C439AB0 { pos, edx, ebx });
            self.matcher_ret
        }
        fn call_42e5a0(&mut self, eax: u32) -> u8 {
            self.calls.push(Call::C42E5A0 { eax });
            self.pair_return
        }
        fn call_42e680(&mut self, eax: i32) {
            self.calls.push(Call::C42E680 { eax });
        }
        fn call_42e1f0(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32, stack0: i32) {
            self.calls.push(Call::C42E1F0 {
                eax,
                edx,
                ecx,
                ebx,
                stack0,
            });
        }
        fn call_43ded0(&mut self, al: i32) -> i32 {
            self.calls.push(Call::C43DED0 { al });
            let i = self.ded0_calls.min(self.ded0.len() - 1);
            self.ded0_calls += 1;
            self.ded0[i]
        }
        fn call_5474d8(&mut self, ecx: i32, edx: i32) -> u64 {
            self.calls.push(Call::C5474D8 { ecx, edx });
            let i = self.random_calls.min(self.randoms.len() - 1);
            self.random_calls += 1;
            self.randoms[i]
        }
        fn call_42f190(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack: [i32; 4]) {
            self.calls.push(Call::C42F190 {
                eax,
                edx,
                ecx,
                ebx,
                stack,
            });
        }
        fn call_54adf0(&mut self, eax: u32, edx: i32) {
            self.calls.push(Call::C54ADF0 { eax, edx });
        }
        fn call_54b19c(&mut self, eax: u32, edx: i32) {
            self.calls.push(Call::C54B19C { eax, edx });
        }
        fn call_54b1d0(&mut self, eax: u32, edx: i32) -> i32 {
            self.calls.push(Call::C54B1D0 { eax, edx });
            self.final_ret
        }
    }

    fn base_input() -> Sub42d2e0Input {
        Sub42d2e0Input {
            a1: 0x1000,
            a2: 1000,
            a3: 0x10000,
            a4: 50,
            a5: 11,
            a6: 22,
            a7: 33,
            a8: 0,
            field_1ec: 777,
            pos: [1.0, 2.0, 3.0],
            field_f8: 123,
            field_43c: 8.0,
            field_1d8: 0,
            field_80: 0.0,
            field_19c: 0.0,
            field_dc_bits: 0x3E4C_CCCC,
            field_1a4: 1,
            field_a0c: 0,
            field_140: 0,
            field_1e8: 1,
            field_450: 120,
            mix_acc_5cf040: 100,
            field_474_174: 0,
            field_474_178: 100,
            field_4e0: 800,
            field_57c: 0.0,
            enabled_5aebf4: 1,
            selector_7c4ce4: 0,
            dword_7c4bec: 0,
            dword_7c4be4: 0,
            dword_7c3d04: 200,
            dword_7c4cd4: 0,
            dword_5cefe0: 1000,
            dword_5cefe4: 2000,
            dword_5cefd4: 0,
            dword_5cefd0: 0,
            dword_5aec04: 1,
            engine_kind_7c4d84: 0,
            handle_5cf0b0: 0xAAAA,
            handle_5cf25c: 0xBBBB,
            handle_5cf254: 0xCCCC,
        }
    }

    #[test]
    fn sub_42d2e0_upgrade_disabled_returns_field_without_calls() {
        let mut input = base_input();
        input.enabled_5aebf4 = 0;
        input.field_1ec = -0x1234;
        let mut host = Mock::new();
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert_eq!(out.result, -0x1234);
        assert!(host.calls.is_empty());
        assert_eq!(out.dword_5cefd4, input.dword_5cefd4);
        assert_eq!(out.dword_5cefd0, input.dword_5cefd0);
        assert_eq!(out.mix_acc_5cf040, input.mix_acc_5cf040);
        assert!(!out.byte_5cf094);
    }

    #[test]
    fn sub_42d2e0_upgrade_register_passthrough_and_base_mix() {
        let input = base_input();
        let mut host = Mock::new();
        host.final_ret = 0x1234;
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert_eq!(out.result, 0x1234);

        // Exact register snapshots for the first three calls, including the
        // live `ecx` returned by sub_42A340 and funcs_42D34A.
        assert_eq!(
            &host.calls[0..4],
            &[
                Call::A340 {
                    eax: 0x1000,
                    edx: 0,
                    ecx: 0x10000,
                    ebx: 50
                },
                Call::C422310 {
                    eax: 0x1000,
                    edx: 22,
                    ecx: 0x1111,
                    ebx: 0
                },
                Call::D34A {
                    index: 0,
                    eax: 0x1000,
                    edx: 22,
                    ecx: 0,
                    ebx: 0
                },
                Call::C421B80 { this: 0x2222 },
            ]
        );
        assert_eq!(
            host.calls[4],
            Call::C439AB0 {
                pos: [1.0, 2.0, 3.0],
                edx: 123,
                ebx: 0x10F8
            }
        );
        assert_eq!(host.calls[5], Call::C42E5A0 { eax: 0x1000 });
        assert_eq!(host.calls[6], Call::C42E680 { eax: 0 });
        assert!(out.byte_5cf094);

        // base values: gain 127*(5625-1000)/5625=104, ratio 50,
        // v44=18, v34=(50+40)*104>>7=73, gain127=72, v30=(16*6/10)*73>>7=5.
        // 43DED0=0 -> var4c=127-1000=-873 and 42F190 eax=111.
        assert_eq!(out.mix_acc_5cf040, 110);
        assert_eq!(host.calls[7], Call::C43DED0 { al: 0 });
        assert_eq!(host.calls[8], Call::C43DED0 { al: 0 });
        assert_eq!(
            host.calls[9],
            Call::C42F190 {
                eax: 111,
                edx: 511,
                ecx: 1000,
                ebx: 55,
                stack: [0x10000, 11, 33, 0],
            }
        );
        assert_eq!(
            host.calls[10],
            Call::C54ADF0 {
                eax: 0xCCCC,
                edx: 62
            }
        );
        assert_eq!(
            host.calls[11],
            Call::C54B19C {
                eax: 0xCCCC,
                edx: 0x40
            }
        );
        assert_eq!(
            host.calls[12],
            Call::C54B1D0 {
                eax: 0xCCCC,
                edx: 0
            }
        );
        assert_eq!(host.calls.len(), 13);
        assert_eq!(host.ded0_calls, 2); // 0 -> second query -> 0
    }

    #[test]
    fn sub_42d2e0_upgrade_state_switch_and_wraparound_triggers() {
        // State 7: v30=16 -> 20, modulo 7; counter 6 wraps to 0, voice 40.
        let mut input = base_input();
        input.field_1d8 = 7;
        input.dword_5cefd4 = 6;
        input.dword_7c4bec = 1;
        let mut host = Mock::new();
        host.ded0 = vec![0];
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert_eq!(out.dword_5cefd4, 0);
        let trigger = host
            .calls
            .iter()
            .find(|c| matches!(c, Call::C42E1F0 { edx: 0x1C, .. }))
            .expect("state 7 wraparound call");
        assert_eq!(
            trigger,
            &Call::C42E1F0 {
                eax: 0xAAAA,
                edx: 0x1C,
                ecx: 10,
                ebx: 0x3FFF,
                stack0: 40,
            }
        );
        assert!(!host.calls.iter().any(|c| matches!(c, Call::C42E680 { .. })));
        assert_eq!(out.mix_acc_5cf040, 110);

        // State 12 also adds the quarter and wraps, selector 18 suppresses it.
        let mut input12 = base_input();
        input12.field_1d8 = 12;
        input12.dword_5cefd4 = 6;
        input12.selector_7c4ce4 = 18;
        let mut host12 = Mock::new();
        let out12 = sub_42d2e0_upgrade(&input12, &mut host12);
        assert_eq!(out12.dword_5cefd4, 0);
        assert!(!host12
            .calls
            .iter()
            .any(|c| matches!(c, Call::C42E1F0 { .. })));

        // State 2 adds the quarter but never touches the wraparound counter.
        let mut input2 = base_input();
        input2.field_1d8 = 2;
        input2.dword_5cefd4 = 6;
        let mut host2 = Mock::new();
        let out2 = sub_42d2e0_upgrade(&input2, &mut host2);
        assert_eq!(out2.dword_5cefd4, 6);
        assert!(!host2
            .calls
            .iter()
            .any(|c| matches!(c, Call::C42E1F0 { .. })));

        // State 7 at a different modulo slot: 0 -> 1, no call.
        let mut input7 = base_input();
        input7.field_1d8 = 7;
        let mut host7 = Mock::new();
        let out7 = sub_42d2e0_upgrade(&input7, &mut host7);
        assert_eq!(out7.dword_5cefd4, 1);
        assert!(!host7
            .calls
            .iter()
            .any(|c| matches!(c, Call::C42E1F0 { .. })));

        // The independent tuple trigger requires all four conditions.
        let mut input_t = base_input();
        input_t.field_a0c = 1;
        input_t.field_1a4 = 0;
        input_t.field_80 = 0.9 + f32::EPSILON; // just above the f64 0.9
        input_t.field_19c = f32::from_bits(0x40A0_0001);
        input_t.dword_5cefd4 = 6;
        input_t.field_1d8 = 0;
        let mut host_t = Mock::new();
        let out_t = sub_42d2e0_upgrade(&input_t, &mut host_t);
        assert_eq!(out_t.dword_5cefd4, 0);
        assert_eq!(
            host_t
                .calls
                .iter()
                .filter(|c| matches!(c, Call::C42E1F0 { edx: 0x1D, .. }))
                .count(),
            1
        );
        let tcall = host_t
            .calls
            .iter()
            .find(|c| matches!(c, Call::C42E1F0 { edx: 0x1D, .. }))
            .unwrap();
        assert_eq!(
            tcall,
            &Call::C42E1F0 {
                eax: 0xAAAA,
                edx: 0x1D,
                ecx: 10,
                ebx: 0,
                stack0: 0x40,
            }
        );
        // Equality with the double thresholds and a nonzero word disable it.
        let cases: [fn(&mut Sub42d2e0Input); 4] = [
            |i| {
                i.field_a0c = 1;
                i.field_1a4 = 0;
                i.field_80 = 0.9;
                i.field_19c = 5.1;
                i.dword_5cefd4 = 6;
            },
            |i| {
                i.field_a0c = 1;
                i.field_1a4 = 1;
                i.field_80 = 0.91;
                i.field_19c = 5.1;
                i.dword_5cefd4 = 6;
            },
            |i| {
                i.field_a0c = 1;
                i.field_1a4 = 0;
                i.field_80 = 0.91;
                i.field_19c = 5.0;
                i.dword_5cefd4 = 6;
            },
            |i| {
                i.field_a0c = 1;
                i.field_1a4 = 0;
                i.field_80 = 0.91;
                i.field_19c = 5.1;
                i.dword_5cefd4 = 6;
                i.field_dc_bits = 0x3E4C_CCCD;
            },
        ];
        for setup in cases {
            let mut i = base_input();
            setup(&mut i);
            let mut h = Mock::new();
            let _ = sub_42d2e0_upgrade(&i, &mut h);
            assert!(!h
                .calls
                .iter()
                .any(|c| matches!(c, Call::C42E1F0 { edx: 0x1D, .. })));
        }
    }

    #[test]
    fn sub_42d2e0_upgrade_selector_window_toggle_and_smoothing() {
        // selector 3, node 577, word 140!=0, 5CEFD0 0 -> 30 -> final edx 0x5E.
        let mut input = base_input();
        input.selector_7c4ce4 = 3;
        input.field_f8 = 577;
        input.field_140 = 1;
        let mut host = Mock::new();
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert_eq!(out.dword_5cefd0, 30);
        let last2 = &host.calls[host.calls.len() - 2..];
        assert_eq!(
            last2[0],
            Call::C54B19C {
                eax: 0xCCCC,
                edx: 0x5E
            }
        );
        // 30 was added to v30 before the 43DED0 scaling: (16+30)*6/10=27,
        // v34=73, v30=27*73>>7=15.
        assert_eq!(
            host.calls[host.calls.len() - 3],
            Call::C54ADF0 {
                eax: 0xCCCC,
                edx: 187
            }
        );
        assert_eq!(out.mix_acc_5cf040, 110);

        // second call with 5CEFD0=30 toggles it off.
        let mut input_on = input.clone();
        input_on.dword_5cefd0 = 30;
        let mut h2 = Mock::new();
        let out2 = sub_42d2e0_upgrade(&input_on, &mut h2);
        assert_eq!(out2.dword_5cefd0, 0);

        // selector 6 window 587..601; 586 and 602 are outside and reset.
        for (sel, node, inside) in [
            (6, 587, true),
            (6, 601, true),
            (6, 586, false),
            (6, 602, false),
            (3, 592, true),
            (3, 593, false),
        ] {
            let mut i = base_input();
            i.selector_7c4ce4 = sel;
            i.field_f8 = node;
            i.field_140 = 1;
            let mut h = Mock::new();
            let o = sub_42d2e0_upgrade(&i, &mut h);
            assert_eq!(o.dword_5cefd0 != 0, inside);
        }
        // window matched but the word is zero -> force 0.
        let mut iw = input.clone();
        iw.field_140 = 0;
        iw.dword_5cefd0 = 30;
        let mut hw = Mock::new();
        assert_eq!(sub_42d2e0_upgrade(&iw, &mut hw).dword_5cefd0, 0);

        // smoothing branch dl < old: 100 + (50-100)/8 = 94.
        let mut is = base_input();
        is.field_450 = 50;
        is.mix_acc_5cf040 = 100;
        let mut hs = Mock::new();
        let os = sub_42d2e0_upgrade(&is, &mut hs);
        assert_eq!(os.mix_acc_5cf040, 94);
        // dl == old leaves the accumulator unchanged.
        let mut ie = base_input();
        ie.field_450 = 100;
        ie.mix_acc_5cf040 = 100;
        let mut he = Mock::new();
        assert_eq!(sub_42d2e0_upgrade(&ie, &mut he).mix_acc_5cf040, 100);
    }

    #[test]
    fn sub_42d2e0_upgrade_ded0_second_pass_and_random_voice() {
        // 43DED0 sequence [0,2] reaches the 1/2 branch on the second call.
        let mut input = base_input();
        let mut host = Mock::new();
        host.ded0 = vec![0, 2];
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert_eq!(host.ded0_calls, 2);
        let f190 = host
            .calls
            .iter()
            .find_map(|c| match c {
                Call::C42F190 {
                    eax,
                    edx,
                    ecx,
                    ebx,
                    stack,
                } => Some((*eax, *edx, *ecx, *ebx, *stack)),
                _ => None,
            })
            .unwrap();
        // var64 cleared, var4c=127-1000, v30 stays 16 (no 6/10 scaling),
        // gain127=(127*(63*104>>7)>>7)=72, f190 eax=(1000-873)*200*72>>14=111
        assert_eq!(f190.2, 0);
        assert_eq!(f190.0, 111);
        // v30=16*73>>7=9, final gain=(1000+25)*200*9>>14=112.
        let adf = host
            .calls
            .iter()
            .find_map(|c| match c {
                Call::C54ADF0 { eax, edx } => Some((*eax, *edx)),
                _ => None,
            })
            .unwrap();
        assert_eq!(adf, (0xCCCC, 112));
        // First call returning 1 does not issue the second query.
        let mut h1 = Mock::new();
        h1.ded0 = vec![1];
        let i1 = base_input();
        let _ = sub_42d2e0_upgrade(&i1, &mut h1);
        assert_eq!(h1.ded0_calls, 1);
        // 43DED0 first call returning 2 does NOT take the branch: the second
        // query still runs and only its result 2 counts. Equally, a second
        // result 1 is not special.
        for (seq, want_calls, want_special) in [
            (vec![2, 0], 2usize, false),
            (vec![0, 1], 2usize, false),
            (vec![2, 2], 2usize, true),
        ] {
            let mut hh = Mock::new();
            hh.ded0 = seq;
            let ii = base_input();
            let _ = sub_42d2e0_upgrade(&ii, &mut hh);
            assert_eq!(hh.ded0_calls, want_calls);
            let f190 = hh
                .calls
                .iter()
                .find_map(|c| match c {
                    Call::C42F190 { ecx, .. } => Some(*ecx),
                    _ => None,
                })
                .unwrap();
            assert_eq!(f190 == 0, want_special);
        }

        // Random branch: field57C > 0.5, 7C4CD4 in {0,2}; rem1 91>0x5A,
        // rem2 96>0x5F, third call gets edx=96 and pushes (0x85 & 0x7F)=5.
        let mut ir = base_input();
        ir.field_57c = 0.6;
        ir.dword_7c4cd4 = 2;
        let mut hr = Mock::new();
        hr.randoms = vec![91, 96, 0x85];
        let or = sub_42d2e0_upgrade(&ir, &mut hr);
        let random_calls: Vec<&Call> = hr
            .calls
            .iter()
            .filter(|c| matches!(c, Call::C5474D8 { .. }))
            .collect();
        assert_eq!(random_calls.len(), 3);
        assert_eq!(*random_calls[0], Call::C5474D8 { ecx: 100, edx: 0 });
        assert_eq!(*random_calls[1], Call::C5474D8 { ecx: 100, edx: 0 });
        assert_eq!(*random_calls[2], Call::C5474D8 { ecx: 100, edx: 96 });
        // distance 511 -> 471; var4c=-873, gain127=72, voice eax=111.
        let rcall = hr
            .calls
            .iter()
            .find(|c| matches!(c, Call::C42E1F0 { edx: 0x12, .. }))
            .unwrap();
        assert_eq!(
            rcall,
            &Call::C42E1F0 {
                eax: 0xAAAA,
                edx: 0x12,
                ecx: 111,
                ebx: 0,
                stack0: 5,
            }
        );
        let f190r = hr
            .calls
            .iter()
            .find_map(|c| match c {
                Call::C42F190 { edx, .. } => Some(*edx),
                _ => None,
            })
            .unwrap();
        assert_eq!(f190r, 471);
        assert_eq!(or.result, 0x1234);

        // Rem1 <= 0x5A skips everything; rem2 == 0x5F is not > 0x5F.
        for (r1, r2) in [(90, 100), (91, 95)] {
            let mut i2 = base_input();
            i2.field_57c = 0.6;
            let mut h2 = Mock::new();
            h2.randoms = vec![r1, r2, 0x85];
            let _ = sub_42d2e0_upgrade(&i2, &mut h2);
            assert!(!h2
                .calls
                .iter()
                .any(|c| matches!(c, Call::C42E1F0 { edx: 0x12, .. })));
            let ncalls = h2
                .calls
                .iter()
                .filter(|c| matches!(c, Call::C5474D8 { .. }))
                .count();
            assert_eq!(ncalls, if r1 > 90 { 2 } else { 1 });
        }
        // 7C4CD4 outside {0,2} or field57C == 0.5 does not draw randoms.
        for (cd4, f57) in [(1, 0.6), (2, 0.5), (3, 0.9)] {
            let mut i3 = base_input();
            i3.field_57c = f57;
            i3.dword_7c4cd4 = cd4;
            let mut h3 = Mock::new();
            let _ = sub_42d2e0_upgrade(&i3, &mut h3);
            assert!(!h3.calls.iter().any(|c| matches!(c, Call::C5474D8 { .. })));
        }
    }

    #[test]
    fn sub_42d2e0_upgrade_final_handle_and_quality_branches() {
        // 7C4BEC==1 and a8!=0: uses 5CEFE4 start value and 5CF25C handle,
        // 5C403 rate override 0xC000, and a5 suppressed by 5AEC04==0.
        let mut input = base_input();
        input.dword_7c4bec = 1;
        input.a8 = 5;
        input.dword_7c4be4 = 2;
        input.a5 = 777;
        let mut host = Mock::new();
        let out = sub_42d2e0_upgrade(&input, &mut host);
        assert!(!host.calls.iter().any(|c| matches!(c, Call::C421B80 { .. })));
        assert!(!host.calls.iter().any(|c| matches!(c, Call::C42E680 { .. })));
        let f190 = host
            .calls
            .iter()
            .find_map(|c| match c {
                Call::C42F190 {
                    eax,
                    edx,
                    ecx,
                    ebx,
                    stack,
                } => Some((*eax, *edx, *ecx, *ebx, *stack)),
                _ => None,
            })
            .unwrap();
        // quality2 scale=10000 -> gain 114, v44=19 -> v34=80, gain127=79.
        // var4c=127-2000=-1873; (2000-1873)*200*79>>14=122.
        assert_eq!(f190.0, 122);
        assert_eq!(f190.1, 511);
        // 43DED0=0 branch keeps a2 in ecx.
        assert_eq!(f190.2, 1000);
        assert_eq!(f190.3, 55);
        assert_eq!(f190.4, [0x10000, 777, 33, 5]);
        assert_eq!(
            &host.calls[host.calls.len() - 3..],
            &[
                Call::C54ADF0 {
                    eax: 0xBBBB,
                    edx: 123
                },
                Call::C54B19C {
                    eax: 0xBBBB,
                    edx: 0x40
                },
                Call::C54B1D0 {
                    eax: 0xBBBB,
                    edx: 0xC000
                },
            ]
        );
        assert_eq!(host.calls.len(), 11);
        assert_eq!(out.result, 0x1234);

        // 5AEC04==0 zeroes var54 even with a8!=0.
        let mut i0 = input.clone();
        i0.dword_5aec04 = 0;
        let mut h0 = Mock::new();
        let _ = sub_42d2e0_upgrade(&i0, &mut h0);
        assert_eq!(
            h0.calls[h0.calls.len() - 1],
            Call::C54B1D0 {
                eax: 0xBBBB,
                edx: 0
            }
        );

        // quality 2/3 without the 7C4BEC==1 override keeps a5.
        let mut iq = base_input();
        iq.dword_7c4be4 = 3;
        let mut hq = Mock::new();
        let _ = sub_42d2e0_upgrade(&iq, &mut hq);
        assert_eq!(
            hq.calls[hq.calls.len() - 1],
            Call::C54B1D0 {
                eax: 0xCCCC,
                edx: 11
            }
        );

        // 7C4BEC==1, a8==0: gate calls 421B80, initial scale uses 5CEFE0,
        // final handle is 5CF254, 5C403 override is 0x3FFF regardless of quality.
        let mut iz = base_input();
        iz.dword_7c4bec = 1;
        iz.a8 = 0;
        iz.dword_7c4be4 = 0;
        let mut hz = Mock::new();
        let _ = sub_42d2e0_upgrade(&iz, &mut hz);
        assert!(hz
            .calls
            .iter()
            .any(|c| matches!(c, Call::C421B80 { this: 0x2222 })));
        assert_eq!(
            &hz.calls[hz.calls.len() - 3..],
            &[
                Call::C54ADF0 {
                    eax: 0xCCCC,
                    edx: 62
                },
                Call::C54B19C {
                    eax: 0xCCCC,
                    edx: 0x40
                },
                Call::C54B1D0 {
                    eax: 0xCCCC,
                    edx: 0x3FFF
                },
            ][..]
        );
    }
}
