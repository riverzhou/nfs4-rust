//! Round 66: complete retail model of `sub_422310` (`0x00422310..0x0042362B`,
//! 4892 bytes, 1135 instructions), re-derived from the full IDA instruction
//! stream and `re/decompiled/all/00422310_sub_422310.c`.
//!
//! The routine is a __usercall with `a1@eax`, `a2@dx`, `a3@ecx` and `a4@ebx`.
//! The third register input is dead: ECX is overwritten before any read on
//! every path. That is modelled explicitly as `a3_ecx` so callers can prove
//! it has no effect. The 16-bit `a2` is saved as the whole EDX register and
//! later forwarded unchanged as EBX to `sub_421D80`.
//!
//! The decompiler's argument lists for several callees are wrong for this
//! function because the callees use `__usercall` registers that Hex-Rays did
//! not propagate. The instruction stream is authoritative:
//!
//! * `sub_439AB0(eax=&[a1[2],a1[3],a1[4]], edx=[a1+0xF8], ebx=a1+0xF8)`
//! * `sub_42E1F0(eax=dword_5CF0C8, edx=4, ecx=gain, ebx=0xC000/0x3FFF/0,
//!   stack0=0x40)`
//! * `sub_54ADF0(eax=handle, edx=value)`
//! * `sub_54AE20(eax=handle, edx=time, ebx=fade)`
//! * `sub_42CDF0(eax=v24)`
//! * `sub_42CE90(eax=v24, edx=event, ecx=counter, ebx=counter, stack0=value)`
//! * `sub_421D80(eax=v24, edx=a1, ecx=off_5AE580[selector], ebx=EDX,
//!   stack0=a4)`
//! * `sub_5474D8()` returns the low 32-bit EAX value used for the two draws.
//!
//! The model keeps every global slot mutated by the routine (`*_8B1BA0`,
//! `byte_5CECC0`, `byte_5CECC8`, `byte_5CECD0`, `dword_5CECA0`,
//! `dword_5CECD8`, `dword_5CECF8`, `dword_5CED18`, `dword_5CED1C`) in explicit
//! state. The eight callees are host callbacks so their side effects stay out
//! of this function's body, while all arguments, invocation order and result
//! propagation are observable and asserted by the tests below.

#![allow(dead_code, clippy::too_many_arguments)]

/// First instruction of `sub_422310`.
pub const SUB_422310_START: u32 = 0x0042_2310;
/// Last instruction of `sub_422310` (`retn`).
pub const SUB_422310_LAST: u32 = 0x0042_362B;
/// Number of instructions in the retail body.
pub const SUB_422310_INSTRUCTION_COUNT: usize = 1135;

/// Mutable retail globals read and written by `sub_422310`.
///
/// Every array has the eight slots reserved by the retail layout. Index
/// `[a1+0x1E8]` is the voice/racer slot used throughout the state machine;
/// `dword_8B1BA0` and the `5CECC8`/`5CECA0` pair are indexed by the v83
/// channel slot (0 in normal mode, `a4` in the two-player mode).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub422310State {
    pub dword_8b1ba0: [i32; 8],
    pub byte_5cecc8: [u8; 8],
    pub dword_5ceca0: [u32; 8],
    pub byte_5cecc0: [u8; 8],
    pub byte_5cecd0: [u8; 8],
    pub dword_5cecd8: [i32; 8],
    pub dword_5cecf8: [i32; 8],
    pub dword_5ced18: i32,
    pub dword_5ced1c: i32,
}

impl Default for Sub422310State {
    fn default() -> Self {
        Self {
            dword_8b1ba0: [0; 8],
            byte_5cecc8: [0; 8],
            dword_5ceca0: [0; 8],
            byte_5cecc0: [0; 8],
            byte_5cecd0: [0; 8],
            dword_5cecd8: [0; 8],
            dword_5cecf8: [0; 8],
            dword_5ced18: 0,
            dword_5ced1c: 0,
        }
    }
}

/// Read-only inputs and register arguments of one `sub_422310` invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub422310Input {
    /// `a1` (EAX), the object containing the fields at +0xF8 and +0x1E8.
    pub a1_eax: u32,
    /// Full EDX register. The signature declares the low 16 bits as `a2@dx`,
    /// but the body stores and forwards all 32 bits.
    pub a2_edx: u32,
    /// ECX input. Never read by the body; kept to make that fact testable.
    pub a3_ecx: i32,
    /// `a4` (EBX); also selects the channel and the high voice id in mode 1.
    pub a4_ebx: i32,
    pub a1_field_8: i32,
    pub a1_field_c: i32,
    pub a1_field_10: i32,
    /// `[a1+0xF8]`, the event/song timeline position used by every window.
    pub a1_field_f8: i32,
    /// `[a1+0x1E8]`, the voice/racer slot indexing the eight-slot arrays.
    pub a1_field_1e8: i32,
    pub dword_7c4bec: i32,
    pub dword_7c4ce4: i32,
    pub dword_7c3d00: i32,
    pub byte_5aebf2: u8,
    pub dword_5cf0c8: u32,
    /// `dword_5CF1F4` indexed as ordinary dwords. Only `[2*v24]` is read:
    /// 52 for v24=0x1A and 72 for v24=0x24 (IDA's `[v24*8]` is byte scaling).
    pub dword_5cf1f4: [u32; 73],
    /// `off_5AE580`, the per-selector event table pointers passed to
    /// `sub_421D80`. The selector domain used by this routine is 0..=18.
    pub off_5ae580: [u32; 19],
}

impl Default for Sub422310Input {
    fn default() -> Self {
        Self {
            a1_eax: 0,
            a2_edx: 0,
            a3_ecx: 0,
            a4_ebx: 0,
            a1_field_8: 0,
            a1_field_c: 0,
            a1_field_10: 0,
            a1_field_f8: 0,
            a1_field_1e8: 0,
            dword_7c4bec: 0,
            dword_7c4ce4: 0,
            dword_7c3d00: 0,
            byte_5aebf2: 0,
            dword_5cf0c8: 0,
            dword_5cf1f4: [0; 73],
            off_5ae580: [0; 19],
        }
    }
}

/// Result of the invocation: final mutable state plus the real EAX return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub422310Output {
    pub result: i32,
    pub state: Sub422310State,
}

/// External callees of `sub_422310`, with their exact register and stack
/// arguments. Every method returns the callee's EAX value.
pub trait Sub422310Host {
    /// `sub_439AB0`: returns the match result tested twice in the body.
    fn call_439ab0(&mut self, xyz_bits: [i32; 3], edx_f8: i32, ebx_addr: u32) -> i32;
    /// `sub_42E1F0`: returns the newly created voice handle.
    fn call_42e1f0(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32, stack0: i32) -> u32;
    /// `sub_54ADF0`: set the voice gain (`edx`) on `eax`.
    fn call_54adf0(&mut self, eax: u32, edx: i32) -> i32;
    /// `sub_54AE20`: stop/fade the voice `eax` using `edx` and `ebx`.
    fn call_54ae20(&mut self, eax: u32, edx: i32, ebx: i32) -> i32;
    /// `sub_42CDF0`: release the song/event slot id in EAX.
    fn call_42cdf0(&mut self, eax: i32) -> i32;
    /// `sub_5474D8`: advance the deterministic counter and return EAX.
    fn call_5474d8(&mut self) -> u32;
    /// `sub_42CE90`: send an event, returning the function's pass-through EAX.
    fn call_42ce90(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack0: i32) -> i32;
    /// `sub_421D80`: advance/select the event; non-zero sets `byte_5CECD0`.
    fn call_421d80(&mut self, eax: i32, edx: u32, ecx: u32, ebx: u32, stack0: i32) -> i32;
}

/// Event code passed to `sub_42CE90` for a selector.
///
/// The default is 8 and is reachable when `byte_5CECC0` was set by an earlier
/// selector and the current selector has no trigger window.
pub fn sub_422310_selector_event(selector: i32) -> i32 {
    match selector {
        13 | 17 => 6,
        14 => 3,
        1 | 6 | 4 | 0 | 7 | 8 | 9 => 10,
        _ => 8,
    }
}

/// `true` for one of the inclusive selector/timeline windows, `false` for an
/// unhandled selector. The caller must distinguish `None` (no window block)
/// from `Some(false)` (handled selector outside its windows).
pub fn sub_422310_selector_window(selector: i32, tick: i32) -> Option<bool> {
    let inside = |lo: i32, hi: i32| tick >= lo && tick <= hi;
    match selector {
        18 => Some(inside(620, 928)),
        13 => Some(inside(652, 945)),
        17 => Some(inside(650, 970)),
        14 => Some(inside(710, 740) || inside(844, 858) || inside(946, 984)),
        1 => Some(inside(650, 755)),
        6 => Some(
            inside(120, 145)
                || inside(455, 500)
                || inside(570, 615)
                || inside(670, 705)
                || inside(810, 920),
        ),
        4 => Some(inside(330, 465) || inside(645, 700)),
        0 => Some(inside(160, 340)),
        7 => Some(inside(40, 260) || inside(315, 450) || inside(515, 790)),
        8 => Some(inside(80, 365) || inside(425, 560) || inside(615, 745) || inside(795, 835)),
        9 => Some(inside(45, 355) || inside(395, 590) || inside(620, 730) || inside(770, 870)),
        _ => None,
    }
}

fn sub_422310_gain(dword_7c3d00: i32, raw_volume: i32) -> i32 {
    let capped = if raw_volume > 100 { 100 } else { raw_volume };
    (55i32.wrapping_mul(dword_7c3d00).wrapping_mul(capped) / 100) >> 7
}

/// Starts a new voice event inside one of the trigger blocks.
fn sub_422310_start_event(
    state: &mut Sub422310State,
    host: &mut dyn Sub422310Host,
    idx: usize,
    v24: i32,
    v81: bool,
    v80: i32,
    event: i32,
    mask_nine_bits: bool,
) {
    // 422580, 4226B6, 4227EC, 422959, 422A6A, 422BF8, 422D25, 422E34,
    // 422F7E, 4230EA, 423256: release an existing slot first.
    if state.byte_5cecd0[idx] != 0 {
        host.call_42cdf0(v24);
        state.byte_5cecd0[idx] = 0;
    }

    state.dword_5ced18 = 0;
    state.dword_5cecd8[idx] = 1;

    // The first draw is always masked with 0x7F. The second draw is masked
    // with 0x1FF for selector 17 and is an unsigned remainder by 0xFFFF for
    // every other selector (EDX is zeroed before the div in the original).
    let first = host.call_5474d8();
    state.dword_5cecf8[idx] = (first & 0x7F) as i32;
    let second = host.call_5474d8();
    state.dword_5ced1c = if mask_nine_bits {
        (second & 0x1FF) as i32
    } else {
        (second % 0xFFFF) as i32
    };

    let value = if v81 { v80 } else { state.dword_5ced18 };
    let counter = state.dword_5cecd8[idx];
    host.call_42ce90(v24, event, counter, counter, value);
    state.byte_5cecc0[idx] = 1;
}

/// `sub_422310` @ 0x00422310, complete control-flow model.
pub fn sub_422310_upgrade(
    input: &Sub422310Input,
    initial_state: &Sub422310State,
    host: &mut dyn Sub422310Host,
) -> Sub422310Output {
    let mut state = initial_state.clone();

    let idx = input.a1_field_1e8;
    assert!(
        (0..8).contains(&idx),
        "a1[122] is one of the eight retail voice slots"
    );
    let idx = idx as usize;
    let selector = input.dword_7c4ce4;
    let mode = input.dword_7c4bec;

    // 422322..422357: copy a1[2..4] to the stack, then call sub_439AB0 with
    // that pointer, [a1+0xF8] as EDX and a1+0xF8 as EBX. The return gates
    // both the mute below and the stop branch at the bottom.
    let match_ret = host.call_439ab0(
        [input.a1_field_8, input.a1_field_c, input.a1_field_10],
        input.a1_field_f8,
        input.a1_eax.wrapping_add(0xF8),
    );

    // 42235A..422370: v83 is a4 only in the two-player mode, otherwise 0.
    let v83 = if mode == 1 { input.a4_ebx } else { 0 };
    assert!(
        (0..8).contains(&v83),
        "channel slot must fit the 8-slot table"
    );
    let v83 = v83 as usize;

    // 422370..4224C6: the four-way volume/handle state machine.
    let raw_volume = state.dword_8b1ba0[v83];
    if raw_volume != 0 && state.byte_5cecc8[v83] == 0 {
        // 42238D..42242A: create the voice handle.
        let v1c = if mode == 1 {
            if v83 != 0 {
                0xC000
            } else {
                0x3FFF
            }
        } else {
            0
        };
        let gain = sub_422310_gain(input.dword_7c3d00, raw_volume);
        let created = host.call_42e1f0(input.dword_5cf0c8, 4, gain, v1c, 0x40);
        state.dword_5ceca0[v83] = created;
        state.byte_5cecc8[v83] = 1;
    } else if raw_volume == 0 && state.byte_5cecc8[v83] != 0 {
        // 42242F..42246C: silence the existing voice.
        host.call_54ae20(state.dword_5ceca0[v83], 5, -1);
        state.byte_5cecc8[v83] = 0;
    } else if raw_volume != 0 && state.byte_5cecc8[v83] != 0 {
        // 42246E..4224C6: update the gain of the existing voice.
        let gain = sub_422310_gain(input.dword_7c3d00, raw_volume);
        host.call_54adf0(state.dword_5ceca0[v83], gain);
    }

    // 4224C8..4224E7: mute when the matcher hit or the global mute is off.
    if match_ret != 0 || input.byte_5aebf2 == 0 {
        host.call_54adf0(state.dword_5ceca0[v83], 0);
    }

    // 4224E8..42252C: mode-derived event parameters. v28 is only read when
    // the mode-1 gate v81 is true, so normal mode uses v24=0x1A, v81=false.
    let (v81, v80, v24) = if mode == 1 {
        let high = input.a4_ebx != 0;
        (
            true,
            if high { 0xC000 } else { 0x3FFF },
            if high { 0x24 } else { 0x1A },
        )
    } else {
        (false, 0, 0x1A)
    };

    // 42252D..423310: the eleven selector-specific trigger-window blocks.
    // For a handled selector an in-window tick with byte_5CECC0==0 starts the
    // event; an out-of-window tick with byte_5CECC0!=0 only clears the flag
    // (it does not call sub_42CDF0). Unhandled selectors do neither.
    if let Some(in_window) = sub_422310_selector_window(selector, input.a1_field_f8) {
        if in_window {
            if state.byte_5cecc0[idx] == 0 {
                let event = sub_422310_selector_event(selector);
                sub_422310_start_event(&mut state, host, idx, v24, v81, v80, event, selector == 17);
            }
        } else if state.byte_5cecc0[idx] != 0 {
            state.byte_5cecc0[idx] = 0;
        }
    }

    // 423310..42362B: final active/inactive state machine.
    if state.byte_5cecc0[idx] != 0 {
        let event = sub_422310_selector_event(selector);

        if match_ret != 0 {
            // 4233AF..4233E7: stop the slot in the dword_5CF1F4 table and
            // clear both local counter slots. byte_5CECC0 is left set.
            let handle = input.dword_5cf1f4[2 * v24 as usize];
            host.call_54ae20(handle, 0x32, 0);
            state.dword_5cecd8[idx] = 0;
            state.dword_5cecf8[idx] = 0;
            return Sub422310Output {
                result: idx as i32,
                state,
            };
        }

        let current = state.dword_5cecd8[idx];
        let target = state.dword_5cecf8[idx];
        if current != target {
            // 423409..4234C9: approach both the playback counter and target.
            if state.dword_5ced18 == state.dword_5ced1c {
                state.dword_5ced1c = (host.call_5474d8() & 0x1FF) as i32;
            } else {
                if state.dword_5ced18 >= state.dword_5ced1c {
                    state.dword_5ced18 -= 1;
                } else {
                    state.dword_5ced18 += 1;
                }
                if state.dword_5ced18 < 0 {
                    state.dword_5ced18 = 0;
                } else if state.dword_5ced18 > 511 {
                    state.dword_5ced18 = 511;
                }
            }

            if current >= target {
                state.dword_5cecd8[idx] = current - 1;
            } else {
                state.dword_5cecd8[idx] = current + 1;
            }
            let value = if v81 {
                v80
            } else {
                state.dword_5ced18.wrapping_shl(7)
            };
            let counter = state.dword_5cecd8[idx];
            let result = host.call_42ce90(v24, event, counter, counter, value);
            return Sub422310Output { result, state };
        }

        // 4234CA..4234EA: already at the target, draw a new 7-bit target and
        // return a1[122] without calling sub_42CE90.
        state.dword_5cecf8[idx] = (host.call_5474d8() & 0x7F) as i32;
        return Sub422310Output {
            result: idx as i32,
            state,
        };
    }

    // byte_5CECC0 == 0.
    if state.dword_5cecd8[idx] != 0 {
        // 4234EB..4235C0: one-step fade out with a non-shifted value.
        let event = sub_422310_selector_event(selector);
        state.dword_5cecd8[idx] -= 1;
        let value = if v81 { v80 } else { state.dword_5ced18 };
        let counter = state.dword_5cecd8[idx];
        let result = host.call_42ce90(v24, event, counter, counter, value);
        return Sub422310Output { result, state };
    }

    // 4235C1..423625: start/advance the selector event through sub_421D80.
    assert!(
        (0..19).contains(&selector),
        "selector indexes the 19-entry off_5AE580 table"
    );
    let table_entry = input.off_5ae580[selector as usize];
    let advanced = host.call_421d80(v24, input.a1_eax, table_entry, input.a2_edx, input.a4_ebx);
    if advanced != 0 {
        state.byte_5cecd0[idx] = 1;
        return Sub422310Output {
            result: idx as i32,
            state,
        };
    }
    if state.byte_5cecd0[idx] != 0 {
        host.call_42cdf0(v24);
        state.byte_5cecd0[idx] = 0;
    }
    Sub422310Output {
        result: idx as i32,
        state,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Call {
        Match {
            xyz: [i32; 3],
            edx_f8: i32,
            ebx_addr: u32,
        },
        Create {
            eax: u32,
            edx: i32,
            ecx: i32,
            ebx: i32,
            stack0: i32,
        },
        Gain {
            eax: u32,
            edx: i32,
        },
        StopVoice {
            eax: u32,
            edx: i32,
            ebx: i32,
        },
        Release {
            eax: i32,
        },
        Rng,
        SendEvent {
            eax: i32,
            edx: i32,
            ecx: i32,
            ebx: i32,
            stack0: i32,
        },
        Advance {
            eax: i32,
            edx: u32,
            ecx: u32,
            ebx: u32,
            stack0: i32,
        },
    }

    struct TestHost {
        calls: Vec<Call>,
        match_return: i32,
        created_handle: u32,
        rng_values: VecDeque<u32>,
        ce90_return: i32,
        advance_return: i32,
    }

    impl TestHost {
        fn new() -> Self {
            Self {
                calls: Vec::new(),
                match_return: 0,
                created_handle: 0,
                rng_values: VecDeque::new(),
                ce90_return: 0,
                advance_return: 0,
            }
        }

        fn rng(&mut self, values: &[u32]) {
            self.rng_values = values.iter().copied().collect();
        }
    }

    impl Sub422310Host for TestHost {
        fn call_439ab0(&mut self, xyz_bits: [i32; 3], edx_f8: i32, ebx_addr: u32) -> i32 {
            self.calls.push(Call::Match {
                xyz: xyz_bits,
                edx_f8,
                ebx_addr,
            });
            self.match_return
        }

        fn call_42e1f0(&mut self, eax: u32, edx: i32, ecx: i32, ebx: i32, stack0: i32) -> u32 {
            self.calls.push(Call::Create {
                eax,
                edx,
                ecx,
                ebx,
                stack0,
            });
            self.created_handle
        }

        fn call_54adf0(&mut self, eax: u32, edx: i32) -> i32 {
            self.calls.push(Call::Gain { eax, edx });
            0
        }

        fn call_54ae20(&mut self, eax: u32, edx: i32, ebx: i32) -> i32 {
            self.calls.push(Call::StopVoice { eax, edx, ebx });
            0
        }

        fn call_42cdf0(&mut self, eax: i32) -> i32 {
            self.calls.push(Call::Release { eax });
            0
        }

        fn call_5474d8(&mut self) -> u32 {
            self.calls.push(Call::Rng);
            self.rng_values
                .pop_front()
                .expect("test must provide enough RNG draws")
        }

        fn call_42ce90(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack0: i32) -> i32 {
            self.calls.push(Call::SendEvent {
                eax,
                edx,
                ecx,
                ebx,
                stack0,
            });
            self.ce90_return
        }

        fn call_421d80(&mut self, eax: i32, edx: u32, ecx: u32, ebx: u32, stack0: i32) -> i32 {
            self.calls.push(Call::Advance {
                eax,
                edx,
                ecx,
                ebx,
                stack0,
            });
            self.advance_return
        }
    }

    const A1: u32 = 0x0040_1234;
    const F8_VALUE: i32 = 0;
    const XYZ: [i32; 3] = [0x1111_1111, 0x2222_2222, 0x3333_3333];
    const GLOBAL_5CF0C8: u32 = 0x00C0_FFEE;

    fn base(selector: i32, tick: i32, idx: i32) -> (Sub422310Input, Sub422310State, TestHost) {
        let mut input = Sub422310Input::default();
        input.a1_eax = A1;
        input.a1_field_8 = XYZ[0];
        input.a1_field_c = XYZ[1];
        input.a1_field_10 = XYZ[2];
        input.a1_field_f8 = tick;
        input.a1_field_1e8 = idx;
        input.dword_7c4ce4 = selector;
        input.dword_7c3d00 = 1000;
        input.byte_5aebf2 = 1;
        input.dword_5cf0c8 = GLOBAL_5CF0C8;
        for i in 0..19 {
            input.off_5ae580[i] = 0x5AE5_8000 + i as u32;
        }
        for i in 0..73 {
            input.dword_5cf1f4[i] = 0x5CF1_F400 + i as u32;
        }
        (input, Sub422310State::default(), TestHost::new())
    }

    fn match_call(tick: i32) -> Call {
        Call::Match {
            xyz: XYZ,
            edx_f8: tick,
            ebx_addr: A1.wrapping_add(0xF8),
        }
    }

    fn send_event(eax: i32, edx: i32, counter: i32, value: i32) -> Call {
        Call::SendEvent {
            eax,
            edx,
            ecx: counter,
            ebx: counter,
            stack0: value,
        }
    }

    fn advance(selector: i32, eax: i32, ebx: u32, stack0: i32) -> Call {
        Call::Advance {
            eax,
            edx: A1,
            ecx: 0x5AE5_8000 + selector as u32,
            ebx,
            stack0,
        }
    }

    #[test]
    fn sub_422310_upgrade_volume_branch_creation_gain_stop_and_noop() {
        // Creation: non-cabinet mode always uses channel 0 even when a4 != 0.
        let (mut input, mut state, mut host) = base(2, F8_VALUE, 2);
        input.a4_ebx = 7;
        state.dword_8b1ba0[0] = 50;
        host.created_handle = 0x1234_5678;
        host.ce90_return = 0x0BAD_F00D;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                Call::Create {
                    eax: GLOBAL_5CF0C8,
                    edx: 4,
                    ecx: 214,
                    ebx: 0,
                    stack0: 0x40,
                },
                advance(2, 0x1A, 0, 7),
            ]
        );
        assert_eq!(out.state.byte_5cecc8[0], 1);
        assert_eq!(out.state.dword_5ceca0[0], 0x1234_5678);
        assert_eq!(out.state.dword_8b1ba0[0], 50);
        assert_eq!(out.result, 2);

        // Gain update: the channel volume is capped at 100 before the scale.
        host = TestHost::new();
        state = Sub422310State::default();
        state.dword_8b1ba0[0] = 120;
        state.byte_5cecc8[0] = 1;
        state.dword_5ceca0[0] = 0x2222_3333;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                Call::Gain {
                    eax: 0x2222_3333,
                    edx: 429,
                },
                advance(2, 0x1A, 0, 7),
            ]
        );
        assert_eq!(out.state.dword_5ceca0[0], 0x2222_3333);
        assert_eq!(out.state.byte_5cecc8[0], 1);

        // Signed truncation and arithmetic shift: -27500 >> 7 == -215.
        input.dword_7c3d00 = -1000;
        host = TestHost::new();
        state = Sub422310State::default();
        state.dword_8b1ba0[0] = 50;
        state.byte_5cecc8[0] = 1;
        state.dword_5ceca0[0] = 0x4444_5555;
        let _ = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls[1],
            Call::Gain {
                eax: 0x4444_5555,
                edx: -215,
            }
        );
        input.dword_7c3d00 = 1000;

        // Stop: volume zero with an existing handle.
        host = TestHost::new();
        state = Sub422310State::default();
        state.dword_5ceca0[0] = 0x4444_5555;
        state.byte_5cecc8[0] = 1;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                Call::StopVoice {
                    eax: 0x4444_5555,
                    edx: 5,
                    ebx: -1,
                },
                advance(2, 0x1A, 0, 7),
            ]
        );
        assert_eq!(out.state.byte_5cecc8[0], 0);

        // No-op: volume zero without a handle touches no voice at all.
        host = TestHost::new();
        state = Sub422310State::default();
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(F8_VALUE), advance(2, 0x1A, 0, 7)]
        );
        assert_eq!(out.state, state);
    }

    #[test]
    fn sub_422310_upgrade_mode1_creation_args_slot_and_mute() {
        let (mut input, mut state, mut host) = base(2, F8_VALUE, 1);
        input.dword_7c4bec = 1;
        input.a4_ebx = 1;
        input.a2_edx = 0xDEAD_BEEF;
        input.byte_5aebf2 = 1;
        input.a3_ecx = 0x7777_7777;
        state.dword_8b1ba0[1] = 50;
        state.byte_5cecc8[0] = 1;
        state.dword_5ceca0[0] = 0x1111_1111;
        host.match_return = 1;
        host.created_handle = 0xABCD_0123;

        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                Call::Create {
                    eax: GLOBAL_5CF0C8,
                    edx: 4,
                    ecx: 214,
                    ebx: 0xC000,
                    stack0: 0x40,
                },
                Call::Gain {
                    eax: 0xABCD_0123,
                    edx: 0,
                },
                advance(2, 0x24, 0xDEAD_BEEF, 1),
            ]
        );
        assert_eq!(out.state.byte_5cecc8[1], 1);
        assert_eq!(out.state.dword_5ceca0[1], 0xABCD_0123);
        assert_eq!(out.state.byte_5cecc8[0], 1);
        assert_eq!(out.state.dword_5ceca0[0], 0x1111_1111);
        assert_eq!(out.result, 1);
    }

    #[test]
    fn sub_422310_upgrade_mode1_a4_zero_uses_low_slot_and_3fff() {
        let (mut input, mut state, mut host) = base(2, F8_VALUE, 0);
        input.dword_7c4bec = 1;
        input.a4_ebx = 0;
        state.dword_8b1ba0[0] = 50;
        host.created_handle = 0x0A0B_0C0D;

        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                Call::Create {
                    eax: GLOBAL_5CF0C8,
                    edx: 4,
                    ecx: 214,
                    ebx: 0x3FFF,
                    stack0: 0x40,
                },
                advance(2, 0x1A, 0, 0),
            ]
        );
        assert_eq!(out.state.dword_5ceca0[0], 0x0A0B_0C0D);
        assert_eq!(out.state.byte_5cecc8[0], 1);
        assert_eq!(out.result, 0);
    }

    #[test]
    fn sub_422310_upgrade_all_trigger_windows() {
        // selector, event, inclusive windows from the eleven blocks.
        let windows: &[(i32, i32, &[(i32, i32)])] = &[
            (18, 8, &[(620, 928)]),
            (13, 6, &[(652, 945)]),
            (17, 6, &[(650, 970)]),
            (14, 3, &[(710, 740), (844, 858), (946, 984)]),
            (1, 10, &[(650, 755)]),
            (
                6,
                10,
                &[(120, 145), (455, 500), (570, 615), (670, 705), (810, 920)],
            ),
            (4, 10, &[(330, 465), (645, 700)]),
            (0, 10, &[(160, 340)]),
            (7, 10, &[(40, 260), (315, 450), (515, 790)]),
            (8, 10, &[(80, 365), (425, 560), (615, 745), (795, 835)]),
            (9, 10, &[(45, 355), (395, 590), (620, 730), (770, 870)]),
        ];

        for &(selector, event, ranges) in windows {
            for &(lo, hi) in ranges {
                for tick in [lo, hi] {
                    let (input, mut state, mut host) = base(selector, tick, 3);
                    host.rng(&[2, 0x1_0004]);
                    host.ce90_return = 0x1020_3040;
                    let out = sub_422310_upgrade(&input, &state, &mut host);
                    let expected_ced1c = if selector == 17 { 4 } else { 5 };
                    assert_eq!(
                        host.calls,
                        vec![
                            match_call(tick),
                            Call::Rng,
                            Call::Rng,
                            send_event(0x1A, event, 1, 0),
                            send_event(0x1A, event, 2, 128),
                        ],
                        "selector {selector} window {lo}..{hi} tick {tick}"
                    );
                    state.byte_5cecc0[3] = 1;
                    state.dword_5cecd8[3] = 2;
                    state.dword_5cecf8[3] = 2;
                    state.dword_5ced18 = 1;
                    state.dword_5ced1c = expected_ced1c;
                    assert_eq!(out.state, state);
                    assert_eq!(out.result, 0x1020_3040);
                }

                for tick in [lo - 1, hi + 1] {
                    let (input, mut state, mut host) = base(selector, tick, 3);
                    state.byte_5cecc0[3] = 1;
                    let out = sub_422310_upgrade(&input, &state, &mut host);
                    assert_eq!(
                        host.calls,
                        vec![match_call(tick), advance(selector, 0x1A, 0, 0)],
                        "outside selector {selector} window {lo}..{hi} tick {tick}"
                    );
                    assert_eq!(out.state.byte_5cecc0[3], 0);
                    assert_eq!(out.result, 3);
                }
            }
        }
    }

    #[test]
    fn sub_422310_upgrade_trigger_boundaries_do_not_call_release() {
        // Outside a handled window the flag is cleared directly, without
        // sub_42CDF0 even when byte_5CECD0 is pending.
        let (input, mut state, mut host) = base(6, 146, 1);
        state.byte_5cecc0[1] = 1;
        state.byte_5cecd0[1] = 1;
        state.dword_5cecd8[1] = 3;
        state.dword_5ced18 = 9;
        host.ce90_return = 0x1111_2222;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(146), send_event(0x1A, 10, 2, 9),]
        );
        assert_eq!(out.state.byte_5cecc0[1], 0);
        assert_eq!(out.state.byte_5cecd0[1], 1);
        assert_eq!(out.state.dword_5cecd8[1], 2);
        assert_eq!(out.result, 0x1111_2222);
    }

    #[test]
    fn sub_422310_upgrade_trigger_releases_pending_and_third_rng() {
        // r1 & 0x7F == 1 makes the post-trigger target equal to CECD8, so the
        // bottom equal branch consumes a third draw and returns the index.
        let (input, mut state, mut host) = base(18, 620, 5);
        state.byte_5cecd0[5] = 1;
        state.dword_8b1ba0[0] = 0;
        host.rng(&[1, 5, 0x7F]);
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(620),
                Call::Release { eax: 0x1A },
                Call::Rng,
                Call::Rng,
                send_event(0x1A, 8, 1, 0),
                Call::Rng,
            ]
        );
        assert_eq!(out.state.byte_5cecd0[5], 0);
        assert_eq!(out.state.byte_5cecc0[5], 1);
        assert_eq!(out.state.dword_5cecd8[5], 1);
        assert_eq!(out.state.dword_5cecf8[5], 0x7F);
        assert_eq!(out.state.dword_5ced18, 0);
        assert_eq!(out.state.dword_5ced1c, 5);
        assert_eq!(out.result, 5);
    }

    #[test]
    fn sub_422310_upgrade_trigger_then_match_stops_slot_voice() {
        let (mut input, mut state, mut host) = base(18, 928, 0);
        input.dword_7c4bec = 1;
        input.a4_ebx = 1;
        input.dword_5cf1f4[72] = 0xDEAD_BEEF;
        input.dword_5cf1f4[52] = 0x1111_2222;
        state.dword_5ceca0[1] = 0x2222_3333;
        state.byte_5cecc8[1] = 0;
        host.match_return = 1;
        host.rng(&[50, 7]);

        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(928),
                Call::Gain {
                    eax: 0x2222_3333,
                    edx: 0,
                },
                Call::Rng,
                Call::Rng,
                send_event(0x24, 8, 1, 0xC000),
                Call::StopVoice {
                    eax: 0xDEAD_BEEF,
                    edx: 0x32,
                    ebx: 0,
                },
            ]
        );
        assert_eq!(out.state.byte_5cecc0[0], 1);
        assert_eq!(out.state.byte_5cecd0[0], 0);
        assert_eq!(out.state.dword_5cecd8[0], 0);
        assert_eq!(out.state.dword_5cecf8[0], 0);
        assert_eq!(out.state.dword_5ced18, 0);
        assert_eq!(out.state.dword_5ced1c, 7);
        assert_eq!(out.result, 0);
    }

    #[test]
    fn sub_422310_upgrade_active_match_stop_uses_correct_5cf1f4_slot() {
        for (a4, expected_handle) in [(1, 0xDEAD_BEEF), (0, 0x1111_2222)] {
            let (mut input, mut state, mut host) = base(2, F8_VALUE, 6);
            input.dword_7c4bec = 1;
            input.a4_ebx = a4;
            input.dword_5cf1f4[72] = 0xDEAD_BEEF;
            input.dword_5cf1f4[52] = 0x1111_2222;
            input.dword_5cf1f4[0] = 0x3333_4444;
            host.match_return = 1;
            state.byte_5cecc0[6] = 1;
            state.dword_5cecd8[6] = 7;
            state.dword_5cecf8[6] = 9;
            state.dword_5ced18 = 17;
            state.dword_5ced1c = 34;
            state.byte_5cecd0[6] = 1;

            let out = sub_422310_upgrade(&input, &state, &mut host);
            assert_eq!(
                host.calls,
                vec![
                    match_call(F8_VALUE),
                    Call::Gain { eax: 0, edx: 0 },
                    Call::StopVoice {
                        eax: expected_handle,
                        edx: 0x32,
                        ebx: 0,
                    },
                ]
            );
            assert_eq!(out.state.byte_5cecc0[6], 1);
            assert_eq!(out.state.byte_5cecd0[6], 1);
            assert_eq!(out.state.dword_5cecd8[6], 0);
            assert_eq!(out.state.dword_5cecf8[6], 0);
            assert_eq!(out.state.dword_5ced18, 17);
            assert_eq!(out.state.dword_5ced1c, 34);
            assert_eq!(out.result, 6);
        }
    }

    #[test]
    fn sub_422310_upgrade_smoothing_equal_counter_draws_creates_new_limit() {
        for (current, target, expected_current) in [(10, 20, 11), (30, 20, 29)] {
            let (input, mut state, mut host) = base(2, F8_VALUE, 3);
            state.byte_5cecc0[3] = 1;
            state.dword_5cecd8[3] = current;
            state.dword_5cecf8[3] = target;
            state.dword_5ced18 = 7;
            state.dword_5ced1c = 7;
            host.rng(&[0x01AB_CDEF]);
            host.ce90_return = 0x55AA_1234;

            let out = sub_422310_upgrade(&input, &state, &mut host);
            assert_eq!(
                host.calls,
                vec![
                    match_call(F8_VALUE),
                    Call::Rng,
                    send_event(0x1A, 8, expected_current, 896),
                ]
            );
            assert_eq!(out.state.dword_5ced1c, (0x01AB_CDEF & 0x1FF) as i32);
            assert_eq!(out.state.dword_5ced18, 7);
            assert_eq!(out.state.dword_5cecd8[3], expected_current);
            assert_eq!(out.state.dword_5cecf8[3], target);
            assert_eq!(out.result, 0x55AA_1234);
        }
    }

    #[test]
    fn sub_422310_upgrade_smoothing_unequal_counter_steps_and_clamps() {
        // (ced18, ced1c, current, target, expected_ced18, expected_current, value)
        let cases = [
            (7, 9, 10, 20, 8, 11, 1024),
            (8, 7, 5, 100, 7, 6, 896),
            (600, 9, 3, 1, 511, 2, 65408),
            (-3, 0, 1, 5, 0, 2, 0),
        ];
        for &(ced18, ced1c, current, target, expected_ced18, expected_current, value) in &cases {
            let (input, mut state, mut host) = base(2, F8_VALUE, 4);
            state.byte_5cecc0[4] = 1;
            state.dword_5cecd8[4] = current;
            state.dword_5cecf8[4] = target;
            state.dword_5ced18 = ced18;
            state.dword_5ced1c = ced1c;
            host.ce90_return = -77;

            let out = sub_422310_upgrade(&input, &state, &mut host);
            assert_eq!(
                host.calls,
                vec![
                    match_call(F8_VALUE),
                    send_event(0x1A, 8, expected_current, value),
                ]
            );
            assert_eq!(out.state.dword_5ced18, expected_ced18);
            assert_eq!(out.state.dword_5ced1c, ced1c);
            assert_eq!(out.state.dword_5cecd8[4], expected_current);
            assert_eq!(out.state.dword_5cecf8[4], target);
            assert_eq!(out.result, -77);
        }

        // The equal-counter branch does not clamp CED18 before the shift.
        let (input, mut state, mut host) = base(2, F8_VALUE, 4);
        state.byte_5cecc0[4] = 1;
        state.dword_5cecd8[4] = 10;
        state.dword_5cecf8[4] = 20;
        state.dword_5ced18 = 600;
        state.dword_5ced1c = 600;
        host.rng(&[3]);
        let _ = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(host.calls[2], send_event(0x1A, 8, 11, 600 << 7));
    }

    #[test]
    fn sub_422310_upgrade_active_target_equal_draws_new_target() {
        let (input, mut state, mut host) = base(2, F8_VALUE, 3);
        state.byte_5cecc0[3] = 1;
        state.dword_5cecd8[3] = 33;
        state.dword_5cecf8[3] = 33;
        state.dword_5ced18 = 1;
        state.dword_5ced1c = 2;
        let rng_value = 0xABCD_EF12u32;
        host.rng(&[rng_value]);
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(host.calls, vec![match_call(F8_VALUE), Call::Rng]);
        assert_eq!(out.state.dword_5cecf8[3], (rng_value & 0x7F) as i32);
        assert_eq!(out.state.dword_5cecd8[3], 33);
        assert_eq!(out.state.dword_5ced18, 1);
        assert_eq!(out.state.dword_5ced1c, 2);
        assert_eq!(out.state.byte_5cecc0[3], 1);
        assert_eq!(out.result, 3);
    }

    #[test]
    fn sub_422310_upgrade_active_v81_uses_v80_not_shifted_counter() {
        let (mut input, mut state, mut host) = base(2, F8_VALUE, 4);
        input.dword_7c4bec = 1;
        input.a4_ebx = 1;
        state.byte_5cecc0[4] = 1;
        state.dword_5cecd8[4] = 10;
        state.dword_5cecf8[4] = 20;
        state.dword_5ced18 = 7;
        state.dword_5ced1c = 9;
        host.ce90_return = 0x0F0F_0F0F;

        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(F8_VALUE), send_event(0x24, 8, 11, 0xC000),]
        );
        assert_eq!(out.state.dword_5ced18, 8);
        assert_eq!(out.state.dword_5cecd8[4], 11);
        assert_eq!(out.result, 0x0F0F_0F0F);
    }

    #[test]
    fn sub_422310_upgrade_inactive_decrements_with_all_event_codes() {
        let cases = [
            (13, 6),
            (17, 6),
            (14, 3),
            (1, 10),
            (6, 10),
            (4, 10),
            (0, 10),
            (7, 10),
            (8, 10),
            (9, 10),
            (2, 8),
            (3, 8),
            (5, 8),
            (10, 8),
            (11, 8),
            (12, 8),
            (15, 8),
            (16, 8),
            (18, 8),
        ];
        for &(selector, event) in &cases {
            let (input, mut state, mut host) = base(selector, -1, 5);
            state.dword_5cecd8[5] = 4;
            state.dword_5ced18 = 9;
            host.ce90_return = 0x1000 + selector;
            let out = sub_422310_upgrade(&input, &state, &mut host);
            assert_eq!(
                host.calls,
                vec![match_call(-1), send_event(0x1A, event, 3, 9)],
                "selector {selector}"
            );
            assert_eq!(out.state.dword_5cecd8[5], 3);
            assert_eq!(out.state.byte_5cecc0[5], 0);
            assert_eq!(out.result, 0x1000 + selector);
        }

        let (mut input, mut state, mut host) = base(13, -1, 5);
        input.dword_7c4bec = 1;
        input.a4_ebx = 1;
        state.dword_5cecd8[5] = 4;
        state.dword_5ced18 = 9;
        host.ce90_return = 0x2222_3333;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(-1), send_event(0x24, 6, 3, 0xC000)]
        );
        assert_eq!(out.state.dword_5cecd8[5], 3);
        assert_eq!(out.result, 0x2222_3333);
    }

    #[test]
    fn sub_422310_upgrade_inactive_advance_sets_clears_and_keeps_pending() {
        // Non-zero advance sets byte_5CECD0 and returns the index.
        let (mut input, mut state, mut host) = base(5, F8_VALUE, 2);
        input.dword_7c4bec = 1;
        input.a4_ebx = 1;
        input.a2_edx = 0xDEAD_BEEF;
        input.a3_ecx = 0x1357_9BDF;
        host.advance_return = 1;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(F8_VALUE), advance(5, 0x24, 0xDEAD_BEEF, 1)]
        );
        assert_eq!(out.state.byte_5cecd0[2], 1);
        assert_eq!(out.result, 2);

        // Zero advance with a pending flag releases it through sub_42CDF0.
        host = TestHost::new();
        state.byte_5cecd0[2] = 1;
        host.advance_return = 0;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![
                match_call(F8_VALUE),
                advance(5, 0x24, 0xDEAD_BEEF, 1),
                Call::Release { eax: 0x24 },
            ]
        );
        assert_eq!(out.state.byte_5cecd0[2], 0);
        assert_eq!(out.result, 2);

        // Zero advance with no pending flag is a pure no-op.
        host = TestHost::new();
        state.byte_5cecd0[2] = 0;
        host.advance_return = 0;
        let out = sub_422310_upgrade(&input, &state, &mut host);
        assert_eq!(
            host.calls,
            vec![match_call(F8_VALUE), advance(5, 0x24, 0xDEAD_BEEF, 1)]
        );
        assert_eq!(out.state.byte_5cecd0[2], 0);
    }

    #[test]
    fn sub_422310_upgrade_match_gate_mutes_once_regardless_of_mode() {
        for (match_return, mute_flag, expect_mute) in
            [(0, 1, false), (0, 0, true), (1, 1, true), (1, 0, true)]
        {
            let (mut input, state, mut host) = base(2, F8_VALUE, 3);
            input.byte_5aebf2 = mute_flag;
            host.match_return = match_return;
            let mut state = state;
            state.byte_5cecc0[3] = 0;
            state.dword_5cecd8[3] = 5;
            host.ce90_return = 0x4444_5555;

            let out = sub_422310_upgrade(&input, &state, &mut host);
            let mut expected = vec![match_call(F8_VALUE)];
            if expect_mute {
                expected.push(Call::Gain { eax: 0, edx: 0 });
            }
            expected.push(send_event(0x1A, 8, 4, 0));
            assert_eq!(
                host.calls, expected,
                "match {match_return} mute {mute_flag}"
            );
            assert_eq!(out.result, 0x4444_5555);
            assert_eq!(out.state.dword_5cecd8[3], 4);
        }
    }

    #[test]
    fn sub_422310_upgrade_already_active_windows_do_not_retrigger() {
        for (selector, tick) in [(18, 700), (2, 700), (3, 0), (5, 700), (10, 0), (16, 999)] {
            let (input, mut state, mut host) = base(selector, tick, 1);
            state.byte_5cecc0[1] = 1;
            state.dword_5cecd8[1] = 5;
            state.dword_5cecf8[1] = 7;
            state.dword_5ced18 = 1;
            state.dword_5ced1c = 2;
            host.ce90_return = 0x7777_8888;

            let out = sub_422310_upgrade(&input, &state, &mut host);
            assert_eq!(
                host.calls,
                vec![match_call(tick), send_event(0x1A, 8, 6, 256)],
                "selector {selector} tick {tick}"
            );
            assert_eq!(out.state.byte_5cecc0[1], 1);
            assert_eq!(out.state.dword_5ced18, 2);
            assert_eq!(out.state.dword_5cecd8[1], 6);
            assert_eq!(out.result, 0x7777_8888);
        }
    }

    #[test]
    fn sub_422310_upgrade_ignored_ecx_and_full_edx_forwarding() {
        let (mut input, state, mut host) = base(5, F8_VALUE, 2);
        input.a2_edx = 0xFEDC_BA98;
        input.a3_ecx = 0x1111_1111;
        host.advance_return = 1;
        let out1 = sub_422310_upgrade(&input, &state, &mut host);
        let calls1 = host.calls.clone();

        let mut input2 = input.clone();
        input2.a3_ecx = -1;
        let mut host2 = TestHost::new();
        host2.advance_return = 1;
        let out2 = sub_422310_upgrade(&input2, &state, &mut host2);
        assert_eq!(host2.calls, calls1);
        assert_eq!(out2, out1);
        assert_eq!(
            calls1[1],
            Call::Advance {
                eax: 0x1A,
                edx: A1,
                ecx: 0x5AE5_8005,
                ebx: 0xFEDC_BA98,
                stack0: 0,
            }
        );
    }
}
