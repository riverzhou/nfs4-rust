//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade12.md`.
//!
//! Every item replaces an existing `partial` row whose retail address is below
//! `0x4D0000`.  The models were re-derived from `re/decompiled/all/*.c` and
//! from the instruction stream in `re/ida/bin/nfs4.exe` (image base
//! `0x400000`).  The earlier partial rows stopped at the arithmetic of the
//! wrappers; these models pin the register-only arguments, the stack
//! argument, the real return values, the exact callee addresses and the
//! state transitions the decompiled C left implicit.

#![allow(dead_code)]

/// Snapshot of the four integer registers used as arguments by the retail
/// wrappers below.  The order mirrors the `__usercall` conventions:
/// `eax` is the first argument, then `edx`, `ecx` and `ebx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailRegs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

// ---------------------------------------------------------------------------
// 0x00451030..0x00451150 -- single-key and dual-key table query wrappers
// ---------------------------------------------------------------------------

/// Shared tail of the single-key `sub_450EC0` wrappers.
///
/// Disassembly at `0x00451030` (and its `0x00451120`/`0x00451150` twins):
/// the third wrapper argument is pushed as the stack argument, the second
/// wrapper argument (`a2`) stays in ECX, the first (`a1`) moves to EDX,
/// EBX is zeroed and EAX receives the opcode.
fn sub_4510_single_query(
    opcode: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    let regs = RetailRegs {
        eax: opcode,
        edx: a1,
        ecx: a2,
        ebx: 0,
    };
    call(regs, a3)
}

/// Shared tail of the dual-key `sub_450EC0` wrappers.
///
/// Disassembly at `0x00451060`: entry arguments are `a1@EAX`, `a2@EDX`,
/// `a3@EBX`, `a4@ECX`.  The wrapper pushes `a4` as the stack argument,
/// moves `a3` to ECX, `a2` to EBX and `a1` to EDX, then loads the opcode
/// into EAX and calls `sub_450EC0`.
fn sub_4510_double_query(
    opcode: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    let regs = RetailRegs {
        eax: opcode,
        edx: a1,
        ecx: a3,
        ebx: a2,
    };
    call(regs, a4)
}

/// `sub_451030`: `sub_450EC0(EAX=0, EDX=a1, ECX=a2, EBX=0, stack=a3)`.
pub fn sub_451030_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_single_query(0, a1, a2, a3, call)
}

/// `sub_451060`: `sub_450EC0(EAX=3, EDX=a1, ECX=a3, EBX=a2, stack=a4)`.
pub fn sub_451060_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_double_query(3, a1, a2, a3, a4, call)
}

/// `sub_451090`: `sub_450EC0(EAX=4, EDX=a1, ECX=a3, EBX=a2, stack=a4)`.
pub fn sub_451090_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_double_query(4, a1, a2, a3, a4, call)
}

/// `sub_4510C0`: `sub_450EC0(EAX=2, EDX=a1, ECX=a3, EBX=a2, stack=a4)`.
pub fn sub_4510c0_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_double_query(2, a1, a2, a3, a4, call)
}

/// `sub_4510F0`: `sub_450EC0(EAX=1, EDX=a1, ECX=a3, EBX=a2, stack=a4)`.
pub fn sub_4510f0_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_double_query(1, a1, a2, a3, a4, call)
}

/// `sub_451120`: `sub_450EC0(EAX=5, EDX=a1, ECX=a2, EBX=0, stack=a3)`.
pub fn sub_451120_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_single_query(5, a1, a2, a3, call)
}

/// `sub_451150`: `sub_450EC0(EAX=6, EDX=a1, ECX=a2, EBX=0, stack=a3)`.
pub fn sub_451150_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    sub_4510_single_query(6, a1, a2, a3, call)
}

// ---------------------------------------------------------------------------
// 0x004512A0..0x00451360 -- object-query opcode wrappers
// ---------------------------------------------------------------------------

/// Shared body of the five `sub_450D70` wrappers.
///
/// Disassembly `0x004512A0`: the incoming EAX argument is saved and then
/// reloaded into EDX, EAX becomes the opcode and ECX (`a2`) is left intact.
/// Therefore `sub_450D70(EAX=opcode, EDX=a1, ECX=a2)` and the callee EAX is
/// returned unchanged.
fn sub_4512_object_query(
    opcode: u32,
    a1: u32,
    a2: u32,
    call: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    call(opcode, a1, a2)
}

/// `sub_4512A0`: `sub_450D70(EAX=0, EDX=a1, ECX=a2)`.
pub fn sub_4512a0_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    sub_4512_object_query(0, a1, a2, call)
}

/// `sub_4512E0`: `sub_450D70(EAX=4, EDX=a1, ECX=a2)`.
pub fn sub_4512e0_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    sub_4512_object_query(4, a1, a2, call)
}

/// `sub_451300`: `sub_450D70(EAX=2, EDX=a1, ECX=a2)`.
pub fn sub_451300_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    sub_4512_object_query(2, a1, a2, call)
}

/// `sub_451340`: `sub_450D70(EAX=5, EDX=a1, ECX=a2)`.
pub fn sub_451340_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    sub_4512_object_query(5, a1, a2, call)
}

/// `sub_451360`: `sub_450D70(EAX=6, EDX=a1, ECX=a2)`.
pub fn sub_451360_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    sub_4512_object_query(6, a1, a2, call)
}

// ---------------------------------------------------------------------------
// 0x00452560 -- four-register forwarding wrapper
// ---------------------------------------------------------------------------

/// `sub_452560`: the prologue stores `a1@EAX`, `a2@EDX`, `a3@ECX`, `a4@EBX`;
/// the tail reloads them in the same register roles and calls `sub_452480`.
/// The callee EAX is returned unchanged.
pub fn sub_452560_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs) -> i32,
) -> i32 {
    call(RetailRegs {
        eax: a1,
        edx: a2,
        ecx: a3,
        ebx: a4,
    })
}

// ---------------------------------------------------------------------------
// 0x00452280 -- flag bit plus the opcode-0 object query
// ---------------------------------------------------------------------------

/// `sub_452280`: `or byte ptr [a1+0x18], 1`, then tail-call `sub_4512A0`
/// with `EAX=a1`, `ECX=a2` (which turns into `sub_450D70(0, a1, a2)`).
/// Returns the callee EAX.
pub fn sub_452280_upgrade(
    flag_byte: &mut u8,
    a1: u32,
    a2: u32,
    dispatch: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    *flag_byte |= 1;
    dispatch(a1, a2)
}

// ---------------------------------------------------------------------------
// 0x00472560 / 0x00466090 -- float-returning argument reshuffles
// ---------------------------------------------------------------------------

/// `sub_472560`: `sub_4724C0(EAX=a1, EDX=0, EBX=a2)`; the double result is
/// stored to a dword slot and reloaded with `fld dword`, so the returned
/// double is the exact `f32`-rounded value widened back to `f64`.
pub fn sub_472560_upgrade(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> f64) -> f64 {
    let raw = call(a1, 0, a2);
    f64::from(raw as f32)
}

/// `sub_466090`: entry arguments are `a1@EAX`, `a2@EDX`, `a3@ECX`, `a4@EBX`.
/// The body calls `sub_4724C0(EAX=a1, EDX=a4, EBX=a2)` with ECX untouched
/// and converts the result through a dword load (`f32`) and reload (`f64`).
pub fn sub_466090_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    call: impl FnOnce(RetailRegs) -> f64,
) -> f64 {
    let raw = call(RetailRegs {
        eax: a1,
        edx: a4,
        ecx: a3,
        ebx: a2,
    });
    f64::from(raw as f32)
}

// ---------------------------------------------------------------------------
// 0x00416550 -- two transitions reusing the same ECX argument
// ---------------------------------------------------------------------------

/// `sub_416550`: calls `sub_413330` twice.  Both calls zero EAX, EDX and
/// EBX (the second uses EDX=2); ECX is never reloaded, so both calls carry
/// `a2` in ECX, not an undefined leftover.  Returns `a1`.
pub fn sub_416550_upgrade(a1: u32, a2: u32, mut transition: impl FnMut(RetailRegs) -> i32) -> u32 {
    let second = RetailRegs {
        eax: 0,
        edx: 2,
        ecx: a2,
        ebx: 0,
    };
    let first = RetailRegs {
        eax: 0,
        edx: 0,
        ecx: a2,
        ebx: 0,
    };
    let _ = transition(first);
    let _ = transition(second);
    a1
}

// ---------------------------------------------------------------------------
// 0x004B34E0 -- release a gate handle and zero the gate
// ---------------------------------------------------------------------------

/// `sub_4B34E0`: when `dword_741BCC != 0`, load the gate into EAX, set
/// ECX=0 and call `sub_545B30`; then store ECX (zero) back into the gate
/// and return `a1`.  The previous partial model treated the stored value as
/// an undefined `v1`.
pub fn sub_4b34e0_upgrade(a1: u32, gate: &mut u32, mut release: impl FnMut(u32, u32)) -> u32 {
    if *gate != 0 {
        let handle = *gate;
        release(handle, 0);
        *gate = 0;
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x0046E160 -- mirror axis value and forward the hidden registers
// ---------------------------------------------------------------------------

/// `sub_46E160`: the entry registers are saved in the order
/// `a1@EAX`, `a2@EDX`, `a3@EBX`, `a4@ECX`; when EBX == 1 the value
/// `100 - ECX` (32-bit subtraction) replaces ECX.  The tail call to
/// `sub_46F430` receives `EAX=a1`, `EDX=a2`, `ECX=ebx` (original EBX),
/// `EBX=0` and the computed value on the stack.
pub fn sub_46e160_upgrade(
    eax: u32,
    edx: u32,
    ecx: u32,
    ebx: u32,
    call: impl FnOnce(RetailRegs, u32) -> i32,
) -> i32 {
    let value = if ebx == 1 {
        100u32.wrapping_sub(ecx)
    } else {
        ecx
    };
    let regs = RetailRegs {
        eax,
        edx,
        ecx: ebx,
        ebx: 0,
    };
    call(regs, value)
}

// ---------------------------------------------------------------------------
// 0x0046CEA0 -- forced-alpha ARGB into the state-3 render entry
// ---------------------------------------------------------------------------

/// `sub_46CEA0`: builds `(byte2 << 16) | (byte1 << 8) | byte0 | 0xFF000000`
/// from `dword_7C8B64`, loads EAX=3 and calls `sub_469170`
/// (`EAX=3`, `EDX=argb`), returning its EAX.
pub fn sub_46cea0_upgrade(word: u32, mut set_state: impl FnMut(u32, u32) -> i32) -> i32 {
    let argb = (word & 0x00FF_FFFF) | 0xFF00_0000;
    set_state(3, argb)
}

// ---------------------------------------------------------------------------
// 0x004B7640 -- clear 16 bytes, run the setup, store the backend handle
// ---------------------------------------------------------------------------

/// Byte offset of the 16-byte scratch state from the object base.
pub const SUB_4B7640_STATE_OFFSET: u32 = 0x174;
/// Number of bytes cleared at `base + 0x174`.
pub const SUB_4B7640_STATE_BYTES: u32 = 0x10;
/// Offset of the 32-bit backend handle stored by the function.
pub const SUB_4B7640_HANDLE_OFFSET: u32 = 0x160;

/// `sub_4B7640`: `memset_(EAX=base+0x174, EDX=0, EBX=0x10)`, then
/// `sub_554150(EAX=base)`, then `sub_5542E0(EAX=0, EDX=base+0x174,
/// EBX=0x10)`; the result is stored at `base+0x160` and returned as
/// `result != 0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4b7640_upgrade(
    base: u32,
    handle_160: &mut u32,
    state: &mut [u8; 16],
    mut clear: impl FnMut(u32, u32, u32),
    mut setup: impl FnMut(u32),
    mut backend: impl FnMut(u32, u32, u32) -> u32,
) -> bool {
    let state_ptr = base.wrapping_add(SUB_4B7640_STATE_OFFSET);
    clear(state_ptr, 0, SUB_4B7640_STATE_BYTES);
    state.fill(0);
    setup(base);
    let handle = backend(0, state_ptr, SUB_4B7640_STATE_BYTES);
    *handle_160 = handle;
    handle != 0
}

// ---------------------------------------------------------------------------
// 0x00489910 -- select an entry, write word 6, then re-sort
// ---------------------------------------------------------------------------

/// `sub_489910`: writes `a2` to `[a1+0x8C]`; when signed `a2 > -1` it calls
/// `sub_4884E0(EAX=a1, EDX=a2)` for the entry and stores `a3` at entry
/// word 6 (`+0x18`).  Finally `sub_489B80(EAX=a1)` is called and its EAX
/// is returned.
pub fn sub_489910_upgrade(
    a1: u32,
    a2: i32,
    a3: i32,
    slot_140: &mut i32,
    entries: &mut [[i32; 7]],
    mut select: impl FnMut(u32, i32) -> Option<usize>,
    mut finish: impl FnMut(u32) -> i32,
) -> i32 {
    *slot_140 = a2;
    if a2 > -1 {
        if let Some(index) = select(a1, a2) {
            entries[index][6] = a3;
        }
    }
    finish(a1)
}

// ---------------------------------------------------------------------------
// 0x00463530 / 0x004663D0 -- same body, unconditional true return
// ---------------------------------------------------------------------------

fn sub_463530_common(
    a1: u32,
    a2: i32,
    field_92: u32,
    field_276: &mut u32,
    on_reset: impl FnOnce(u32, u32),
) -> i32 {
    if a2 == 9 && field_92 != 0 {
        *field_276 = 0;
        on_reset(a1, 0);
    }
    1
}

/// `sub_463530`: on `EDX == 9 && [a1+0x5C] != 0` clears `[a1+0x114]` and
/// calls `sub_442290(EAX=a1, EDX=0)`.  Every path ends in `mov eax,1`, so
/// the return value is always 1.
pub fn sub_463530_upgrade(
    a1: u32,
    a2: i32,
    field_92: u32,
    field_276: &mut u32,
    on_reset: impl FnOnce(u32, u32),
) -> i32 {
    sub_463530_common(a1, a2, field_92, field_276, on_reset)
}

/// `sub_4663D0`: instruction-for-instruction twin of `sub_463530`; always
/// returns 1 and clears `[a1+0x114]` under the same gate.
pub fn sub_4663d0_upgrade(
    a1: u32,
    a2: i32,
    field_92: u32,
    field_276: &mut u32,
    on_reset: impl FnOnce(u32, u32),
) -> i32 {
    sub_463530_common(a1, a2, field_92, field_276, on_reset)
}

// ---------------------------------------------------------------------------
// 0x0041AFD0 -- two global clears, setup, step, finish
// ---------------------------------------------------------------------------

/// Address and size of the first global cleared by `sub_41AFD0`.
pub const SUB_41AFD0_CLEAR_A: u32 = 0x005C_CE74;
pub const SUB_41AFD0_CLEAR_A_BYTES: u32 = 0xB4;
/// Address and size of the second global cleared by `sub_41AFD0`.
pub const SUB_41AFD0_CLEAR_B: u32 = 0x005C_CE2C;
pub const SUB_41AFD0_CLEAR_B_BYTES: u32 = 0x48;

/// `sub_41AFD0`: `memset_(EAX=0x5CCE74, EDX=0, EBX=0xB4)`, then
/// `memset_(EAX=0x5CCE2C, EDX=0, EBX=0x48)`, then with `EAX=a1` calls
/// `sub_41D0D0`, `sub_4198E0` and `sub_4199F0`, returning the last EAX.
/// `memset_` (`0x546C10`) saves and restores ECX with `push ecx`/`pop ecx`,
/// and `sub_41CCE0`, `sub_41D0D0`, `sub_4198E0` contain no ECX access, so
/// the entry `a2` in ECX reaches `sub_4199F0` unchanged.
pub fn sub_41afd0_upgrade(
    a1: u32,
    a2: u32,
    mut clear: impl FnMut(u32, u32, u32),
    mut setup: impl FnMut(u32),
    mut step: impl FnMut(u32),
    mut finish: impl FnMut(u32, u32) -> i32,
) -> i32 {
    clear(SUB_41AFD0_CLEAR_A, 0, SUB_41AFD0_CLEAR_A_BYTES);
    clear(SUB_41AFD0_CLEAR_B, 0, SUB_41AFD0_CLEAR_B_BYTES);
    setup(a1);
    step(a1);
    finish(a1, a2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade12_query_wrappers_pin_all_registers_and_stack() {
        macro_rules! check_single {
            ($f:ident, $opcode:expr) => {{
                let mut seen = None;
                let ret = $f(0x1111, 0x2222, 0x3333, |regs, stack| {
                    seen = Some((regs, stack));
                    0x99
                });
                assert_eq!(ret, 0x99);
                assert_eq!(
                    seen,
                    Some((
                        RetailRegs {
                            eax: $opcode,
                            edx: 0x1111,
                            ecx: 0x2222,
                            ebx: 0,
                        },
                        0x3333,
                    ))
                );
            }};
        }
        macro_rules! check_double {
            ($f:ident, $opcode:expr) => {{
                let mut seen = None;
                let ret = $f(0x1111, 0x2222, 0x3333, 0x4444, |regs, stack| {
                    seen = Some((regs, stack));
                    0x99
                });
                assert_eq!(ret, 0x99);
                assert_eq!(
                    seen,
                    Some((
                        RetailRegs {
                            eax: $opcode,
                            edx: 0x1111,
                            ecx: 0x3333,
                            ebx: 0x2222,
                        },
                        0x4444,
                    ))
                );
            }};
        }
        // Single-key wrappers: EBX is cleared, the third argument is on the
        // stack and ECX carries the second argument.
        check_single!(sub_451030_upgrade, 0);
        check_single!(sub_451120_upgrade, 5);
        check_single!(sub_451150_upgrade, 6);
        // Dual-key wrappers: a3 goes to ECX, a2 to EBX and a4 to the stack.
        check_double!(sub_451060_upgrade, 3);
        check_double!(sub_451090_upgrade, 4);
        check_double!(sub_4510c0_upgrade, 2);
        check_double!(sub_4510f0_upgrade, 1);
    }

    #[test]
    fn upgrade12_object_wrappers_forward_opcode_eax_edx_ecx() {
        macro_rules! check_object {
            ($f:ident, $opcode:expr) => {{
                let mut seen = None;
                let ret = $f(0x1111, 0x2222, |opcode, edx, ecx| {
                    seen = Some((opcode, edx, ecx));
                    0x42
                });
                assert_eq!(ret, 0x42);
                assert_eq!(seen, Some(($opcode, 0x1111, 0x2222)));
            }};
        }
        check_object!(sub_4512a0_upgrade, 0);
        check_object!(sub_4512e0_upgrade, 4);
        check_object!(sub_451300_upgrade, 2);
        check_object!(sub_451340_upgrade, 5);
        check_object!(sub_451360_upgrade, 6);
    }

    #[test]
    fn upgrade12_sub_452560_forwards_all_four_registers() {
        let ret = sub_452560_upgrade(0x11, 0x22, 0x33, 0x44, |regs| {
            assert_eq!(
                regs,
                RetailRegs {
                    eax: 0x11,
                    edx: 0x22,
                    ecx: 0x33,
                    ebx: 0x44,
                }
            );
            0x7B
        });
        assert_eq!(ret, 0x7B);
        // Negative return values are not collapsed.
        assert_eq!(sub_452560_upgrade(1, 2, 3, 4, |_| -1), -1);
    }

    #[test]
    fn upgrade12_sub_452280_sets_bit0_then_dispatches() {
        let mut byte = 0x80;
        let mut seen = None;
        let ret = sub_452280_upgrade(&mut byte, 0x1111, 0x2222, |eax, ecx| {
            seen = Some((eax, ecx));
            0x55
        });
        assert_eq!(byte, 0x81);
        assert_eq!(ret, 0x55);
        assert_eq!(seen, Some((0x1111, 0x2222)));

        let mut byte = 0xFE;
        let mut seen = None;
        let ret = sub_452280_upgrade(&mut byte, 7, 9, |eax, ecx| {
            seen = Some((eax, ecx));
            -1
        });
        assert_eq!(byte, 0xFF);
        assert_eq!(ret, -1);
        assert_eq!(seen, Some((7, 9)));

        // Setting an already-set bit must not touch the other bits.
        let mut byte = 0xA5;
        assert_eq!(sub_452280_upgrade(&mut byte, 0, 0, |_, _| 0), 0);
        assert_eq!(byte, 0xA5);
    }

    #[test]
    fn upgrade12_sub_472560_zeroes_edx_and_rounds_via_f32() {
        let ret = sub_472560_upgrade(0x11, 0x22, |eax, edx, ebx| {
            assert_eq!((eax, edx, ebx), (0x11, 0, 0x22));
            1.0 / 3.0
        });
        assert_eq!(ret.to_bits(), f64::from(1.0f32 / 3.0).to_bits());
        assert_eq!(sub_472560_upgrade(0, 0, |_, _, _| -2.5), -2.5);
        // 1 + 2^-24 is exactly half an f32 ulp above 1.0; the dword store
        // rounds it back to 1.0, proving the f32 round-trip.
        let raw = 1.0_f64 + 2.0_f64.powi(-24);
        assert_ne!(raw, 1.0);
        assert_eq!(sub_472560_upgrade(1, 2, |_, _, _| raw), 1.0);
    }

    #[test]
    fn upgrade12_sub_466090_swaps_to_eax_a1_edx_a4_ebx_a2() {
        let ret = sub_466090_upgrade(0x11, 0x22, 0x33, 0x44, |regs| {
            assert_eq!(
                regs,
                RetailRegs {
                    eax: 0x11,
                    edx: 0x44,
                    ecx: 0x33,
                    ebx: 0x22,
                }
            );
            2.5
        });
        assert_eq!(ret, 2.5);
        let raw = 1.0_f64 + 2.0_f64.powi(-24);
        assert_eq!(sub_466090_upgrade(0, 0, 0, 0, |_| raw), 1.0);
        assert_eq!(sub_466090_upgrade(0, 0, 0, 0, |_| -2.5), -2.5);
    }

    #[test]
    fn upgrade12_sub_416550_reuses_ecx_a2_for_both_transitions() {
        let mut seen = Vec::new();
        let ret = sub_416550_upgrade(0x1234, 0x56, |regs| {
            seen.push(regs);
            0x77
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(
            seen,
            vec![
                RetailRegs {
                    eax: 0,
                    edx: 0,
                    ecx: 0x56,
                    ebx: 0,
                },
                RetailRegs {
                    eax: 0,
                    edx: 2,
                    ecx: 0x56,
                    ebx: 0,
                },
            ]
        );
    }

    #[test]
    fn upgrade12_sub_4b34e0_releases_gate_in_eax_and_zeroes_it() {
        let mut gate = 5u32;
        let mut calls = Vec::new();
        let ret = sub_4b34e0_upgrade(0x1234, &mut gate, |handle, ecx| calls.push((handle, ecx)));
        assert_eq!(ret, 0x1234);
        assert_eq!(gate, 0);
        assert_eq!(calls, vec![(5, 0)]);

        let mut gate = 0u32;
        let mut calls = Vec::new();
        let ret = sub_4b34e0_upgrade(0x55, &mut gate, |handle, ecx| calls.push((handle, ecx)));
        assert_eq!(ret, 0x55);
        assert_eq!(gate, 0);
        assert!(calls.is_empty());
    }

    #[test]
    fn upgrade12_sub_46e160_mirrors_ecx_and_builds_46f430_regs() {
        let mut seen = None;
        let ret = sub_46e160_upgrade(0x11, 0x22, 25, 1, |regs, stack| {
            seen = Some((regs, stack));
            0x77
        });
        assert_eq!(ret, 0x77);
        assert_eq!(
            seen,
            Some((
                RetailRegs {
                    eax: 0x11,
                    edx: 0x22,
                    ecx: 1,
                    ebx: 0,
                },
                75,
            ))
        );

        let mut seen = None;
        let ret = sub_46e160_upgrade(1, 2, 42, 0, |regs, stack| {
            seen = Some((regs, stack));
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(
            seen,
            Some((
                RetailRegs {
                    eax: 1,
                    edx: 2,
                    ecx: 0,
                    ebx: 0,
                },
                42,
            ))
        );

        // 100 - 100 = 0; 32-bit wrap for values above 100.
        let mut seen = None;
        sub_46e160_upgrade(0, 0, 100, 1, |_, stack| {
            seen = Some(stack);
            0
        });
        assert_eq!(seen, Some(0));
        let mut seen = None;
        sub_46e160_upgrade(0, 0, 0xFFFF_FFFF, 1, |_, stack| {
            seen = Some(stack);
            0
        });
        assert_eq!(seen, Some(101));
    }

    #[test]
    fn upgrade12_sub_46cea0_passes_state3_and_forced_alpha_argb() {
        let mut seen = None;
        let ret = sub_46cea0_upgrade(0xFFA0_A0C8, |eax, edx| {
            seen = Some((eax, edx));
            0x77
        });
        assert_eq!(ret, 0x77);
        assert_eq!(seen, Some((3, 0xFFA0_A0C8)));

        let mut seen = None;
        let ret = sub_46cea0_upgrade(0x1234_5678, |eax, edx| {
            seen = Some((eax, edx));
            -1
        });
        assert_eq!(ret, -1);
        assert_eq!(seen, Some((3, 0xFF34_5678)));

        let mut seen = None;
        assert_eq!(
            sub_46cea0_upgrade(0, |eax, edx| {
                seen = Some((eax, edx));
                0
            }),
            0
        );
        assert_eq!(seen, Some((3, 0xFF00_0000)));
    }

    #[test]
    fn upgrade12_sub_4b7640_memset16_then_setup_then_backend() {
        let base = 0x1_0000u32;
        let state_ptr = base + SUB_4B7640_STATE_OFFSET;
        let events = std::cell::RefCell::new(Vec::<(u8, u32, u32, u32)>::new());
        let mut state = [0xFFu8; 16];
        let mut handle = 0u32;
        let ret = sub_4b7640_upgrade(
            base,
            &mut handle,
            &mut state,
            |dst, value, size| {
                events.borrow_mut().push((0, dst, value, size));
            },
            |arg| {
                events.borrow_mut().push((1, arg, 0, 0));
            },
            |eax, edx, ebx| {
                events.borrow_mut().push((2, eax, edx, ebx));
                0x55
            },
        );
        assert!(ret);
        assert_eq!(handle, 0x55);
        assert_eq!(state, [0u8; 16]);
        assert_eq!(
            events.into_inner(),
            vec![
                (0, state_ptr, 0, 0x10),
                (1, base, 0, 0),
                (2, 0, state_ptr, 0x10),
            ]
        );

        let events = std::cell::RefCell::new(Vec::<(u8, u32, u32, u32)>::new());
        let mut state = [0xAAu8; 16];
        let mut handle = 0xDEAD_BEEF;
        let ret = sub_4b7640_upgrade(
            base,
            &mut handle,
            &mut state,
            |dst, value, size| {
                events.borrow_mut().push((0, dst, value, size));
            },
            |arg| {
                events.borrow_mut().push((1, arg, 0, 0));
            },
            |eax, edx, ebx| {
                events.borrow_mut().push((2, eax, edx, ebx));
                0
            },
        );
        assert!(!ret);
        assert_eq!(handle, 0);
        assert_eq!(state, [0u8; 16]);
        assert_eq!(
            events.into_inner(),
            vec![
                (0, state_ptr, 0, 0x10),
                (1, base, 0, 0),
                (2, 0, state_ptr, 0x10),
            ]
        );
    }

    #[test]
    fn upgrade12_sub_489910_selects_entry_and_returns_finish() {
        let mut slot = 0i32;
        let mut entries = [[0i32; 7]; 2];
        entries[0][6] = 5;
        let mut selects = Vec::new();
        let mut finishes = Vec::new();
        let ret = sub_489910_upgrade(
            0x1000,
            1,
            0x33,
            &mut slot,
            &mut entries,
            |a1, a2| {
                selects.push((a1, a2));
                Some(0)
            },
            |a1| {
                finishes.push(a1);
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(slot, 1);
        assert_eq!(entries[0][6], 0x33);
        assert_eq!(selects, vec![(0x1000, 1)]);
        assert_eq!(finishes, vec![0x1000]);

        // Negative a2 skips the entry lookup and the word write.
        for a2 in [-1, -2] {
            let mut slot = 7;
            let mut entries = [[9i32; 7]];
            let mut finishes = Vec::new();
            let ret = sub_489910_upgrade(
                0x2000,
                a2,
                0x44,
                &mut slot,
                &mut entries,
                |_, _| panic!("negative a2 must not select an entry"),
                |a1| {
                    finishes.push(a1);
                    -3
                },
            );
            assert_eq!(ret, -3);
            assert_eq!(slot, a2);
            assert_eq!(entries[0][6], 9);
            assert_eq!(finishes, vec![0x2000]);
        }
    }

    #[test]
    fn upgrade12_sub_463530_and_sub_4663d0_always_return_one() {
        let mut field = 77u32;
        let mut calls = Vec::new();
        let ret = sub_463530_upgrade(0x1000, 9, 1, &mut field, |eax, edx| {
            calls.push((eax, edx));
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 0);
        assert_eq!(calls, vec![(0x1000, 0)]);

        // Both gates failing still return 1 (the decompiled `mov eax,1`).
        let mut field = 77u32;
        let ret = sub_463530_upgrade(0x1000, 8, 1, &mut field, |_, _| {
            panic!("a2 != 9 must not call sub_442290");
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 77);
        let ret = sub_463530_upgrade(0x1000, 9, 0, &mut field, |_, _| {
            panic!("field_92 == 0 must not call sub_442290");
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 77);

        let mut field = 77u32;
        let mut calls = Vec::new();
        let ret = sub_4663d0_upgrade(0x2000, 9, 1, &mut field, |eax, edx| {
            calls.push((eax, edx));
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 0);
        assert_eq!(calls, vec![(0x2000, 0)]);

        let mut field = 77u32;
        let ret = sub_4663d0_upgrade(0x2000, 1, 1, &mut field, |_, _| {
            panic!("a2 != 9 must not call sub_442290");
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 77);
        let ret = sub_4663d0_upgrade(0x2000, 9, 0, &mut field, |_, _| {
            panic!("field_92 == 0 must not call sub_442290");
        });
        assert_eq!(ret, 1);
        assert_eq!(field, 77);
    }

    #[test]
    fn upgrade12_sub_41afd0_clears_two_globals_and_preserves_ecx() {
        let events = std::cell::RefCell::new(Vec::<(u8, u32, u32, u32)>::new());
        let ret = sub_41afd0_upgrade(
            0x1000,
            0x2000,
            |dst, value, size| {
                events.borrow_mut().push((0, dst, value, size));
            },
            |a| {
                events.borrow_mut().push((1, a, 0, 0));
            },
            |a| {
                events.borrow_mut().push((2, a, 0, 0));
            },
            |eax, ecx| {
                events.borrow_mut().push((3, eax, ecx, 0));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            events.into_inner(),
            vec![
                (0, 0x005C_CE74, 0, 0xB4),
                (0, 0x005C_CE2C, 0, 0x48),
                (1, 0x1000, 0, 0),
                (2, 0x1000, 0, 0),
                (3, 0x1000, 0x2000, 0),
            ]
        );
        assert_eq!(SUB_41AFD0_CLEAR_A, 0x005C_CE74);
        assert_eq!(SUB_41AFD0_CLEAR_A_BYTES, 0xB4);
        assert_eq!(SUB_41AFD0_CLEAR_B, 0x005C_CE2C);
        assert_eq!(SUB_41AFD0_CLEAR_B_BYTES, 0x48);
    }
}
