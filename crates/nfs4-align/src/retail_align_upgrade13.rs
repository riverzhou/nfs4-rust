//! Retail alignment upgrade 13: complete contracts for 25 partial ledger rows
//! at addresses >= 0x004D0000.
//!
//! The earlier partial models mostly kept the high-level argument list and
//! dropped registers, stack slots or the return value of a branch.  Each model
//! below is derived from the Hex-Rays body in `re/decompiled/all/` and, where
//! the decompiler lost a register or stack argument, from the instruction
//! stream at the named address.  The callbacks describe the callee contract:
//! entry registers, stack arguments, the reaction to the result and the value
//! that remains in EAX on return.

/// General-purpose registers as seen by a wrapped callee on entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailBridgeRegs {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: u32,
    pub esi: u32,
    pub edi: u32,
}

/// One indirect call: the address of the slot that is invoked (or the direct
/// target), the six registers and up to three stack arguments in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailBridgeCall {
    pub target_slot: u32,
    pub regs: RetailBridgeRegs,
    pub stack: [u32; 3],
}

// ---------------------------------------------------------------------------
// 0x00557160, 0x00557170, 0x00557190: vtable slots through [this + 8]
// ---------------------------------------------------------------------------

/// `sub_557160`: `push esi; mov esi,[eax+8]; call [esi+0x10]; pop esi; retn`.
/// The callee sees EAX=entry EAX, ESI=vtable and the entry ECX/EDX/EBX/EDI;
/// it receives no stack arguments and its EAX is returned unchanged.
pub fn sub_557160_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 3],
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let vtable = fields[2];
    let regs = RetailBridgeRegs {
        esi: vtable,
        ..input
    };
    call(RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x10),
        regs,
        stack: [0; 3],
    })
}

/// `sub_557170`: `push ecx; mov ecx,[eax+8]; call [ecx+0x14]; pop ecx; retn`.
/// The entry ECX (the `a2` declared by the decompiler) is pushed as the one
/// stack argument; ECX is then replaced by the vtable for the call.
pub fn sub_557170_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 3],
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let vtable = fields[2];
    let regs = RetailBridgeRegs {
        ecx: vtable,
        ..input
    };
    call(RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x14),
        regs,
        stack: [input.ecx, 0, 0],
    })
}

/// `sub_557190`: same `[eax+8]` vtable lookup as `sub_557160`, slot +0x1c.
pub fn sub_557190_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 3],
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let vtable = fields[2];
    let regs = RetailBridgeRegs {
        esi: vtable,
        ..input
    };
    call(RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x1c),
        regs,
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00551070, 0x00551110: vtable slots through [this]
// ---------------------------------------------------------------------------

/// `sub_551070`: `push ecx; push edx; push eax; mov edx,[eax]; call
/// [edx+0x60]; pop edx; pop ecx; retn`.  The pushed EAX is the single stack
/// argument (the `this` pointer); EDX holds the vtable at the call.
pub fn sub_551070_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 1],
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let vtable = fields[0];
    let regs = RetailBridgeRegs {
        edx: vtable,
        ..input
    };
    call(RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x60),
        regs,
        stack: [input.eax, 0, 0],
    })
}

/// `sub_551110`: calls slot +0x34 with stack arguments `(this, 2)` and returns
/// the low 16 bits.  `jz loc_551115` jumps back to the `push 2` instruction
/// whenever that low word equals `0x021C`, so results with that low word retry
/// the same virtual call.
pub fn sub_551110_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 1],
    mut call: impl FnMut(RetailBridgeCall) -> u32,
) -> u16 {
    let vtable = fields[0];
    let regs = RetailBridgeRegs {
        eax: vtable,
        ebx: input.eax,
        ..input
    };
    let call_info = RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x34),
        regs,
        stack: [input.eax, 2, 0],
    };
    loop {
        let result = call(call_info);
        let low = result & 0xffff;
        if low != 0x021c {
            return low as u16;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00566AA0, 0x005704E0, 0x0056F8B0, 0x0054C0B0: register-only bridges
// ---------------------------------------------------------------------------

/// `sub_566AA0`: saves ESI/EDI/ECX, tail-calls `sub_566A8C` and restores them.
/// No register is changed before the call and the return value is void, so all
/// six registers enter `sub_566A8C` exactly as they entered this wrapper.
pub fn sub_566aa0_upgrade(input: RetailBridgeRegs, call: impl FnOnce(RetailBridgeCall)) {
    call(RetailBridgeCall {
        target_slot: 0x0056_6A8C,
        regs: input,
        stack: [0; 3],
    });
}

/// `sub_5704E0`: `push ecx; mov ecx,1; call sub_570380; pop ecx; retn`.
/// EAX, EDX and EBX pass through; ECX is fixed to 1.
pub fn sub_5704e0_upgrade(
    input: RetailBridgeRegs,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0057_0380,
        regs: RetailBridgeRegs { ecx: 1, ..input },
        stack: [0; 3],
    })
}

/// `sub_56F8B0`: `push ecx; mov ecx,ebx; mov ebx,edx; xor edx,edx; call
/// sub_56F7C0; retn`.  The pushed entry ECX becomes the stack argument (the
/// callee ends with `retn 4`); ECX receives the entry EBX, EBX the entry EDX
/// and EDX becomes zero.
pub fn sub_56f8b0_upgrade(
    input: RetailBridgeRegs,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0056_F7C0,
        regs: RetailBridgeRegs {
            ecx: input.ebx,
            edx: 0,
            ebx: input.edx,
            ..input
        },
        stack: [input.ecx, 0, 0],
    })
}

/// `sub_54C0B0`: all four register arguments pass through; the single stack
/// argument is reloaded with `[esp+4+arg_0]` and pushed again for
/// `sub_54BE60`, followed by `retn 4`.
pub fn sub_54c0b0_upgrade(
    input: RetailBridgeRegs,
    stack_arg: u32,
    call: impl FnOnce(RetailBridgeCall) -> u32,
) -> u32 {
    call(RetailBridgeCall {
        target_slot: 0x0054_BE60,
        regs: input,
        stack: [stack_arg, 0, 0],
    })
}

/// Literal at `0x005AAED8`, four bytes plus terminator.
pub const SUB_574E70_FORMAT: [u8; 5] = *b"ATA\r\0";
pub const SUB_574E70_FORMAT_PTR: u32 = 0x005A_AED8;

/// `sub_574E70`: `mov ebx,0x5AAED8; mov edx,4; call sub_575F00`.
/// The callee takes EAX/EDX/ECX/EBX registers; the wrapper passes EAX and ECX
/// through and replaces EDX by 4 and EBX by the `ATA\r` literal pointer.
pub fn sub_574e70_upgrade(
    input: RetailBridgeRegs,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0057_5F00,
        regs: RetailBridgeRegs {
            edx: 4,
            ebx: SUB_574E70_FORMAT_PTR,
            ..input
        },
        stack: [0; 3],
    })
}

/// `sub_55F340`: `mov ecx,eax; ...; mov ecx,[ecx+0x3C]; ...; call
/// sub_575E40`.  The EAX input is the object pointer; field +0x3C is loaded
/// into both EAX and ECX, while EDX<-entry EBX and EBX<-entry EDX.
pub fn sub_55f340_upgrade(
    input: RetailBridgeRegs,
    fields: &[u32; 16],
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let field = fields[15];
    call(RetailBridgeCall {
        target_slot: 0x0057_5E40,
        regs: RetailBridgeRegs {
            eax: field,
            ecx: field,
            edx: input.ebx,
            ebx: input.edx,
            ..input
        },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00557990, 0x00550820, 0x005508F0: object/COM query bridges
// ---------------------------------------------------------------------------

/// `sub_557990`: `mov eax,[eax+0x50]; mov edx,[eax+0xC]; mov eax,[eax+0x10];
/// call [edx+0x4C]; ...; imul eax,(u16)word_5C57C0`.  `inner_object` is the
/// value loaded from `[a1+0x50]`; `inner_fields[3]`/`[4]` are its +0xC vtable
/// and +0x10 object pointer.
pub fn sub_557990_upgrade(
    input: RetailBridgeRegs,
    _inner_object: u32,
    inner_fields: &[u32; 5],
    word_5c57c0: u16,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let vtable = inner_fields[3];
    let object = inner_fields[4];
    let value = call(RetailBridgeCall {
        target_slot: vtable.wrapping_add(0x4c),
        regs: RetailBridgeRegs {
            eax: object,
            edx: vtable,
            ..input
        },
        stack: [0; 3],
    });
    value.wrapping_mul(i32::from(word_5c57c0))
}

/// Address of the default object holder used when EAX is null.
pub const SUB_5508F0_DEFAULT_HOLDER: u32 = 0x009E_D650;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComQueryCall {
    pub holder: u32,
    pub target_slot: u32,
    pub object: u32,
    pub vtable: u32,
}

/// `sub_5508F0`: entry EAX is a nullable holder whose first dword is the
/// object; entry ECX (`a2`) is overwritten by the vtable load and never stored.
/// The vtable slot +0x44 is called with `(object, &out)` and its status word is
/// ignored; the first dword written to `out` is returned.
pub fn sub_5508f0_upgrade(
    input: RetailBridgeRegs,
    object: u32,
    vtable: u32,
    mut query: impl FnMut(ComQueryCall, &mut u32) -> u32,
) -> i32 {
    let holder = if input.eax == 0 {
        SUB_5508F0_DEFAULT_HOLDER
    } else {
        input.eax
    };
    let call = ComQueryCall {
        holder,
        target_slot: vtable.wrapping_add(0x44),
        object,
        vtable,
    };
    let mut out = 0u32;
    let _status = query(call, &mut out);
    out as i32
}

/// `sub_550820`: same holder/vtable shape as `sub_5508F0` but slot +0x40.
/// After the call `test ax,0xffff` decides: a non-zero low word returns -1,
/// otherwise the dword written to `out` is returned.
pub fn sub_550820_upgrade(
    input: RetailBridgeRegs,
    object: u32,
    vtable: u32,
    mut query: impl FnMut(ComQueryCall, &mut u32) -> u32,
) -> i32 {
    let holder = if input.eax == 0 {
        SUB_5508F0_DEFAULT_HOLDER
    } else {
        input.eax
    };
    let call = ComQueryCall {
        holder,
        target_slot: vtable.wrapping_add(0x40),
        object,
        vtable,
    };
    let mut out = 0u32;
    let status = query(call, &mut out);
    if status & 0xffff != 0 {
        -1
    } else {
        out as i32
    }
}

// ---------------------------------------------------------------------------
// 0x00556E70, 0x005524E0, 0x0054CA30: remaining register bridges
// ---------------------------------------------------------------------------

/// `sub_556E70`: the prologue shuffles registers before `sub_54A150`:
/// `mov esi,eax; mov eax,edx; mov edx,ebx; mov ebx,ecx; mov ecx,[esp+...
/// stack1]`, then pushes `1`, the saved a1 and stack2.  Consequently the callee
/// sees EAX=EDX, EDX=EBX, ECX=stack1, EBX=ECX, ESI=stack2 and stack
/// `[stack2, a1, 1]`.
pub fn sub_556e70_upgrade(
    input: RetailBridgeRegs,
    stack1: u32,
    stack2: u32,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0054_A150,
        regs: RetailBridgeRegs {
            eax: input.edx,
            ecx: stack1,
            edx: input.ebx,
            ebx: input.ecx,
            esi: stack2,
            edi: input.edi,
        },
        stack: [stack2, input.eax, 1],
    })
}

/// `sub_5524E0`: `mov edx,eax; call sub_552B90` (EAX=a1, ECX=a2, EDX=a1), then
/// `mov ecx, off_5B9A48; mov eax,edx; call [ecx+0x18]`.  `table` is the dword
/// stored in `off_5B9A48`; the second call gets EAX=EDX=a1 and ECX=table.
pub fn sub_5524e0_upgrade(
    input: RetailBridgeRegs,
    table: u32,
    mut prepare: impl FnMut(RetailBridgeCall),
    invoke: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    prepare(RetailBridgeCall {
        target_slot: 0x0055_2B90,
        regs: RetailBridgeRegs {
            edx: input.eax,
            ..input
        },
        stack: [0; 3],
    });
    invoke(RetailBridgeCall {
        target_slot: table.wrapping_add(0x18),
        regs: RetailBridgeRegs {
            eax: input.eax,
            ecx: table,
            edx: input.eax,
            ..input
        },
        stack: [0; 3],
    })
}

/// `sub_54CA30`: the 16 bytes before `sub_54CA40` are `xor eax,eax; lea
/// eax,[eax+0]; lea edx,[edx+0]; mov eax,eax` followed by fall-through into
/// `sub_54CA40` (IDA confirms a code xref from 0x54CA3E).  Hence EAX is zero,
/// ECX and EDX stay as the caller supplied them (ECX is the fastcall `a1`).
pub fn sub_54ca30_upgrade(
    input: RetailBridgeRegs,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0054_CA40,
        regs: RetailBridgeRegs { eax: 0, ..input },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x0052FE50, 0x004ECA90, 0x0053AFD0, 0x0055EFB0: undefined-looking returns
// ---------------------------------------------------------------------------

/// `sub_52FE50`: `mov edx,gate; test edx,edx; jz ...; mov eax,edx; call
/// sub_545B30; ...; xor ecx,ecx; mov gate,ecx; retn`.  A zero gate leaves EAX
/// untouched, so the function returns its entry EAX.  A non-zero gate passes
/// the old gate value in EAX and EDX and the entry ECX to `sub_545B30`, then
/// clears the gate.  The callee preserves ECX because it pushes/pops ECX.
pub fn sub_52fe50_upgrade(
    gate: &mut u32,
    input: RetailBridgeRegs,
    close: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let old = *gate;
    let result = if old != 0 {
        close(RetailBridgeCall {
            target_slot: 0x0054_5B30,
            regs: RetailBridgeRegs {
                eax: old,
                edx: old,
                ..input
            },
            stack: [0; 3],
        })
    } else {
        input.eax as i32
    };
    *gate = 0;
    result
}

/// `sub_4ECA90`: a zero gate returns the entry EAX; a non-zero gate zeroes ECX,
/// calls `sub_545B30` with EAX=EDX=old gate and stores the preserved ECX (zero)
/// back into the gate.  `sub_545B30` starts with `push ecx` and ends with
/// `pop ecx`, so the store clears the gate.
pub fn sub_4eca90_upgrade(
    gate: &mut i32,
    input: RetailBridgeRegs,
    close: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let old = *gate;
    if old == 0 {
        return input.eax as i32;
    }
    let result = close(RetailBridgeCall {
        target_slot: 0x0054_5B30,
        regs: RetailBridgeRegs {
            eax: old as u32,
            ecx: 0,
            edx: old as u32,
            ..input
        },
        stack: [0; 3],
    });
    *gate = 0;
    result
}

/// `sub_53AFD0`: `mov [ebp-4],eax; cmp gate,0; jnz epilogue`.  The non-zero
/// gate returns the entry EAX (the value saved at `[ebp-4]` is reloaded only
/// on the zero path).  On the zero path `sub_53B0C0` receives EAX=entry EAX
/// and `sub_53B040` receives the value returned by `sub_53B0C0`.
pub fn sub_53afd0_upgrade(
    gate: u32,
    eax_in: i32,
    init: impl FnOnce(i32) -> i32,
    tail: impl FnOnce(i32) -> i32,
) -> i32 {
    if gate != 0 {
        return eax_in;
    }
    let after_init = init(eax_in);
    tail(after_init)
}

/// Literal installed at `dword_5C799C`: `"Hangup - lineDrop processed\n"`.
pub const SUB_55EFB0_MESSAGE_PTR: u32 = 0x005A_A998;

/// `sub_55EFB0`: a zero handle reaches `pop edx; retn` with EAX unchanged, so
/// it returns the entry EAX.  A non-zero handle calls the stdcall
/// `sub_58A50E(handle, 0, 0)` with EBX pointing at the message literal, then
/// stores that pointer into `dword_5C799C`; the call result remains in EAX.
pub fn sub_55efb0_upgrade(
    handle: u32,
    eax_in: i32,
    message_slot: &mut u32,
    terminate: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    if handle == 0 {
        return eax_in;
    }
    let result = terminate(handle, 0, 0, SUB_55EFB0_MESSAGE_PTR);
    *message_slot = SUB_55EFB0_MESSAGE_PTR;
    result
}

// ---------------------------------------------------------------------------
// 0x00513B00, 0x004D1B70: register gates and closure arguments
// ---------------------------------------------------------------------------

/// `sub_513B00`: `mov [ebp-4],eax; xor eax,eax; call sub_517470`.  The probe
/// therefore receives EAX=0, not the saved a1; ECX/EDX/EBX/ESI/EDI pass through.
/// On a non-zero answer `sub_517360` is called with EAX=2, EDX=0, EBX=0 and the
/// unchanged ECX.  The wrapper always returns 3.
pub fn sub_513b00_upgrade(
    input: RetailBridgeRegs,
    mut probe: impl FnMut(RetailBridgeCall) -> i32,
    mut disconnect: impl FnMut(RetailBridgeCall),
) -> i32 {
    let probe_call = RetailBridgeCall {
        target_slot: 0x0051_7470,
        regs: RetailBridgeRegs { eax: 0, ..input },
        stack: [0; 3],
    };
    if probe(probe_call) != 0 {
        disconnect(RetailBridgeCall {
            target_slot: 0x0051_7360,
            regs: RetailBridgeRegs {
                eax: 2,
                ecx: input.ecx,
                edx: 0,
                ebx: 0,
                esi: input.esi,
                edi: input.edi,
            },
            stack: [0; 3],
        });
    }
    3
}

/// `sub_4D1B70`: selector 1 returns 0 before any call.  Otherwise
/// `sub_43C610` receives EAX=0, EDX=index, its answer is compared with
/// `table[index]`, and `sub_43DED0` receives EAX=probe^expected, ECX=expected,
/// EDX=index.  Its answer must be 1, `global_828fdc` must be 0 and
/// `global_7cbacc` must be non-zero; the answer 1 is returned.
pub fn sub_4d1b70_upgrade(
    selector: u32,
    index: u32,
    table: &[i32],
    global_828fdc: u32,
    global_7cbacc: u32,
    mut probe: impl FnMut(RetailBridgeCall) -> i32,
    mut accept: impl FnMut(RetailBridgeCall) -> i32,
) -> i32 {
    if selector == 1 {
        return 0;
    }
    let expected = table[index as usize];
    let first = probe(RetailBridgeCall {
        target_slot: 0x0043_C610,
        regs: RetailBridgeRegs {
            eax: 0,
            edx: index,
            ..RetailBridgeRegs::default()
        },
        stack: [0; 3],
    });
    if first != expected {
        return 0;
    }
    let second = accept(RetailBridgeCall {
        target_slot: 0x0043_DED0,
        regs: RetailBridgeRegs {
            eax: (first ^ expected) as u32,
            ecx: expected as u32,
            edx: index,
            ..RetailBridgeRegs::default()
        },
        stack: [0; 3],
    });
    if second != 1 || global_828fdc != 0 || global_7cbacc == 0 {
        return 0;
    }
    second
}

// ---------------------------------------------------------------------------
// 0x004FC340, 0x004FC5E0: outbound slot messages sent through sub_4FB400
// ---------------------------------------------------------------------------

/// Register contract of `sub_4FB400`: EAX is the service object, ECX the
/// passthrough register, EBX the payload length and EDX points at the payload
/// in the caller's stack frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutboundSlotMessage {
    pub service: u32,
    pub ecx: u32,
    pub length: u32,
    pub payload: [u8; 8],
}

/// `sub_4FC340`: builds `[tag=2, a1]` as two little-endian dwords on the stack,
/// sets EBX=8, EDX=&payload, EAX=0x826140 and calls `sub_4FB400` with ECX=a2.
pub fn sub_4fc340_upgrade(a1: u32, a2: u32, send: impl FnOnce(OutboundSlotMessage)) {
    let mut payload = [0u8; 8];
    payload[..4].copy_from_slice(&2u32.to_le_bytes());
    payload[4..].copy_from_slice(&a1.to_le_bytes());
    send(OutboundSlotMessage {
        service: 0x0082_6140,
        ecx: a2,
        length: 8,
        payload,
    });
}

/// `sub_4FC5E0`: only when `word_82650C == 0` it builds `[tag=3, tick]`,
/// sets EBX=8, EDX=&payload and EAX=0 and calls `sub_4FB400` with entry ECX
/// preserved.  Returns whether the send path ran.
pub fn sub_4fc5e0_upgrade(
    word_82650c: u16,
    tick: u32,
    ecx_in: u32,
    send: impl FnOnce(OutboundSlotMessage),
) -> bool {
    if word_82650c != 0 {
        return false;
    }
    let mut payload = [0u8; 8];
    payload[..4].copy_from_slice(&3u32.to_le_bytes());
    payload[4..].copy_from_slice(&tick.to_le_bytes());
    send(OutboundSlotMessage {
        service: 0,
        ecx: ecx_in,
        length: 8,
        payload,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn upgrade13_vtable_bridge_register_and_stack_contracts() {
        let input = RetailBridgeRegs {
            eax: 0x2000,
            ecx: 0x22,
            edx: 0x33,
            ebx: 0x44,
            esi: 0x55,
            edi: 0x66,
        };
        let fields = [0u32, 0, 0x4000];

        let seen = RefCell::new(None);
        assert_eq!(
            sub_557160_upgrade(input, &fields, |call| {
                *seen.borrow_mut() = Some(call);
                0x77
            }),
            0x77
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x4010,
                regs: RetailBridgeRegs {
                    esi: 0x4000,
                    ..input
                },
                stack: [0; 3],
            })
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_557170_upgrade(input, &fields, |call| {
                *seen.borrow_mut() = Some(call);
                0x0b
            }),
            0x0b
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x4014,
                regs: RetailBridgeRegs {
                    ecx: 0x4000,
                    ..input
                },
                stack: [0x22, 0, 0],
            })
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_557190_upgrade(input, &fields, |call| {
                *seen.borrow_mut() = Some(call);
                -4
            }),
            -4
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x401c,
                regs: RetailBridgeRegs {
                    esi: 0x4000,
                    ..input
                },
                stack: [0; 3],
            })
        );
    }

    #[test]
    fn upgrade13_vtable_plus_sixty_and_retrying_vcall52() {
        let input = RetailBridgeRegs {
            eax: 0x100,
            ecx: 0x20,
            edx: 0x30,
            ebx: 0x40,
            esi: 0x50,
            edi: 0x60,
        };
        let fields = [0x5100u32];
        let seen = RefCell::new(None);
        assert_eq!(
            sub_551070_upgrade(input, &fields, |call| {
                *seen.borrow_mut() = Some(call);
                77
            }),
            77
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x5160,
                regs: RetailBridgeRegs {
                    edx: 0x5100,
                    ..input
                },
                stack: [0x100, 0, 0],
            })
        );

        let fields = [0x6100u32];
        let calls = RefCell::new(Vec::new());
        let results = [0x1234_021c_u32, 0xabcd_1234];
        let result = sub_551110_upgrade(input, &fields, |call| {
            let mut calls = calls.borrow_mut();
            calls.push(call);
            results[calls.len() - 1]
        });
        assert_eq!(result, 0x1234);
        {
            let calls = calls.borrow();
            assert_eq!(calls.len(), 2);
            for call in calls.iter() {
                assert_eq!(call.target_slot, 0x6134);
                assert_eq!(
                    call.regs,
                    RetailBridgeRegs {
                        eax: 0x6100,
                        ebx: 0x100,
                        ..input
                    }
                );
                assert_eq!(call.stack, [0x100, 2, 0]);
            }
        }

        assert_eq!(sub_551110_upgrade(input, &fields, |_| 0x0001_0000), 0);
        let results = [0x0000_021c_u32, 0x0000_021d];
        let index = RefCell::new(0usize);
        assert_eq!(
            sub_551110_upgrade(input, &fields, |_| {
                let mut index = index.borrow_mut();
                let value = results[*index];
                *index += 1;
                value
            }),
            0x021d
        );
    }

    #[test]
    fn upgrade13_register_only_thunks_preserve_or_reshape_inputs() {
        let input = RetailBridgeRegs {
            eax: 0x11,
            ecx: 0x22,
            edx: 0x33,
            ebx: 0x44,
            esi: 0x55,
            edi: 0x66,
        };

        let seen = RefCell::new(None);
        sub_566aa0_upgrade(input, |call| *seen.borrow_mut() = Some(call));
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0056_6A8C,
                regs: input,
                stack: [0; 3],
            })
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_5704e0_upgrade(input, |call| {
                *seen.borrow_mut() = Some(call);
                22
            }),
            22
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0057_0380,
                regs: RetailBridgeRegs { ecx: 1, ..input },
                stack: [0; 3],
            })
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_56f8b0_upgrade(input, |call| {
                *seen.borrow_mut() = Some(call);
                25
            }),
            25
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0056_F7C0,
                regs: RetailBridgeRegs {
                    ecx: input.ebx,
                    edx: 0,
                    ebx: input.edx,
                    ..input
                },
                stack: [input.ecx, 0, 0],
            })
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_574e70_upgrade(input, |call| {
                *seen.borrow_mut() = Some(call);
                23
            }),
            23
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0057_5F00,
                regs: RetailBridgeRegs {
                    edx: 4,
                    ebx: SUB_574E70_FORMAT_PTR,
                    ..input
                },
                stack: [0; 3],
            })
        );
        assert_eq!(SUB_574E70_FORMAT_PTR, 0x005A_AED8);
        assert_eq!(SUB_574E70_FORMAT, *b"ATA\r\0");

        let seen = RefCell::new(None);
        assert_eq!(
            sub_54ca30_upgrade(input, |call| {
                *seen.borrow_mut() = Some(call);
                26
            }),
            26
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0054_CA40,
                regs: RetailBridgeRegs { eax: 0, ..input },
                stack: [0; 3],
            })
        );
    }

    #[test]
    fn upgrade13_stack_arguments_and_field_derived_registers() {
        let input = RetailBridgeRegs {
            eax: 0x1000,
            ecx: 0x20,
            edx: 0x30,
            ebx: 0x40,
            esi: 0x50,
            edi: 0x60,
        };

        let seen = RefCell::new(None);
        assert_eq!(
            sub_54c0b0_upgrade(input, 0xbeef, |call| {
                *seen.borrow_mut() = Some(call);
                0x15
            }),
            0x15
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0054_BE60,
                regs: input,
                stack: [0xbeef, 0, 0],
            })
        );

        let mut fields = [0u32; 16];
        fields[15] = 0xdead_0001;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_55f340_upgrade(input, &fields, |call| {
                *seen.borrow_mut() = Some(call);
                24
            }),
            24
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0057_5E40,
                regs: RetailBridgeRegs {
                    eax: 0xdead_0001,
                    ecx: 0xdead_0001,
                    edx: input.ebx,
                    ebx: input.edx,
                    ..input
                },
                stack: [0; 3],
            })
        );

        let mut inner = [0u32; 5];
        inner[3] = 0x9100;
        inner[4] = 0x9200;
        let seen = RefCell::new(None);
        let result = sub_557990_upgrade(input, 0x9000, &inner, 5, |call| {
            *seen.borrow_mut() = Some(call);
            9
        });
        assert_eq!(result, 45);
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x914c,
                regs: RetailBridgeRegs {
                    eax: 0x9200,
                    edx: 0x9100,
                    ..input
                },
                stack: [0; 3],
            })
        );
        assert_eq!(
            sub_557990_upgrade(input, 0x9000, &inner, 0xffff, |_| 2),
            131_070
        );
    }

    #[test]
    fn upgrade13_com_query_slot_contract_and_status_word() {
        let input = RetailBridgeRegs {
            eax: 0,
            ecx: 0xcafe,
            ..RetailBridgeRegs::default()
        };
        let seen = RefCell::new(None);
        let result = sub_5508f0_upgrade(input, 0x4000, 0x5000, |call, out| {
            *seen.borrow_mut() = Some(call);
            *out = 0x1111;
            0x7777
        });
        assert_eq!(result, 0x1111);
        assert_eq!(
            *seen.borrow(),
            Some(ComQueryCall {
                holder: SUB_5508F0_DEFAULT_HOLDER,
                target_slot: 0x5044,
                object: 0x4000,
                vtable: 0x5000,
            })
        );
        assert_eq!(SUB_5508F0_DEFAULT_HOLDER, 0x009E_D650);

        let seen = RefCell::new(None);
        let result = sub_5508f0_upgrade(
            RetailBridgeRegs {
                eax: 0x7000,
                ..RetailBridgeRegs::default()
            },
            0x4000,
            0x5000,
            |call, out| {
                *seen.borrow_mut() = Some(call);
                *out = 0x3333;
                0
            },
        );
        assert_eq!(result, 0x3333);
        assert_eq!(seen.borrow().map(|call| call.holder), Some(0x7000));

        let seen = RefCell::new(None);
        let result = sub_550820_upgrade(
            RetailBridgeRegs {
                eax: 0x7000,
                ..RetailBridgeRegs::default()
            },
            0x4000,
            0x5000,
            |call, out| {
                *seen.borrow_mut() = Some(call);
                *out = 0x2222;
                1
            },
        );
        assert_eq!(result, -1);
        assert_eq!(
            *seen.borrow(),
            Some(ComQueryCall {
                holder: 0x7000,
                target_slot: 0x5040,
                object: 0x4000,
                vtable: 0x5000,
            })
        );

        let result = sub_550820_upgrade(
            RetailBridgeRegs {
                eax: 0x7000,
                ..RetailBridgeRegs::default()
            },
            0x4000,
            0x5000,
            |_, out| {
                *out = 0x2222;
                0x0001_0000
            },
        );
        assert_eq!(result, 0x2222);
    }

    #[test]
    fn upgrade13_556e70_and_5524e0_register_permutations() {
        let input = RetailBridgeRegs {
            eax: 10,
            ecx: 40,
            edx: 20,
            ebx: 30,
            esi: 50,
            edi: 60,
        };
        let seen = RefCell::new(None);
        let result = sub_556e70_upgrade(input, 70, 80, |call| {
            *seen.borrow_mut() = Some(call);
            33
        });
        assert_eq!(result, 33);
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0054_A150,
                regs: RetailBridgeRegs {
                    eax: 20,
                    ecx: 70,
                    edx: 30,
                    ebx: 40,
                    esi: 80,
                    edi: 60,
                },
                stack: [80, 10, 1],
            })
        );

        let log = RefCell::new(Vec::new());
        let result = sub_5524e0_upgrade(
            input,
            0x005B_9A00,
            |call| log.borrow_mut().push(call),
            |call| {
                log.borrow_mut().push(call);
                27
            },
        );
        assert_eq!(result, 27);
        let log = log.borrow();
        assert_eq!(log.len(), 2);
        assert_eq!(
            log[0],
            RetailBridgeCall {
                target_slot: 0x0055_2B90,
                regs: RetailBridgeRegs { edx: 10, ..input },
                stack: [0; 3],
            }
        );
        assert_eq!(
            log[1],
            RetailBridgeCall {
                target_slot: 0x005B_9A18,
                regs: RetailBridgeRegs {
                    eax: 10,
                    ecx: 0x005B_9A00,
                    edx: 10,
                    ..input
                },
                stack: [0; 3],
            }
        );
    }

    #[test]
    fn upgrade13_gate_closers_use_old_gate_and_zero_gate_returns_entry_eax() {
        let input = RetailBridgeRegs {
            eax: 0x1357,
            ecx: 0x77,
            edx: 0x88,
            ebx: 0x99,
            esi: 0xaa,
            edi: 0xbb,
        };

        let called = RefCell::new(false);
        let mut gate = 0u32;
        let result = sub_52fe50_upgrade(&mut gate, input, |_| {
            *called.borrow_mut() = true;
            0
        });
        assert_eq!(result, 0x1357);
        assert!(!*called.borrow());
        assert_eq!(gate, 0);

        let seen = RefCell::new(None);
        let mut gate = 9u32;
        let result = sub_52fe50_upgrade(&mut gate, input, |call| {
            *seen.borrow_mut() = Some(call);
            0x4444
        });
        assert_eq!(result, 0x4444);
        assert_eq!(gate, 0);
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0054_5B30,
                regs: RetailBridgeRegs {
                    eax: 9,
                    edx: 9,
                    ..input
                },
                stack: [0; 3],
            })
        );

        let called = RefCell::new(false);
        let mut gate = 0i32;
        let result = sub_4eca90_upgrade(&mut gate, input, |_| {
            *called.borrow_mut() = true;
            0
        });
        assert_eq!(result, 0x1357);
        assert!(!*called.borrow());
        assert_eq!(gate, 0);

        let seen = RefCell::new(None);
        let mut gate = 3i32;
        let result = sub_4eca90_upgrade(&mut gate, input, |call| {
            *seen.borrow_mut() = Some(call);
            0x2525
        });
        assert_eq!(result, 0x2525);
        assert_eq!(gate, 0);
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0054_5B30,
                regs: RetailBridgeRegs {
                    eax: 3,
                    ecx: 0,
                    edx: 3,
                    ..input
                },
                stack: [0; 3],
            })
        );
    }

    #[test]
    fn upgrade13_53afd0_returns_entry_eax_when_gate_nonzero_and_forwards_init_eax() {
        let called = RefCell::new(false);
        let result = sub_53afd0_upgrade(
            1,
            0x7777,
            |_| {
                *called.borrow_mut() = true;
                0
            },
            |_| {
                *called.borrow_mut() = true;
                0
            },
        );
        assert_eq!(result, 0x7777);
        assert!(!*called.borrow());

        let init_seen = RefCell::new(None);
        let tail_seen = RefCell::new(None);
        let result = sub_53afd0_upgrade(
            0,
            0x1234,
            |eax| {
                *init_seen.borrow_mut() = Some(eax);
                -7
            },
            |eax| {
                *tail_seen.borrow_mut() = Some(eax);
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!(*init_seen.borrow(), Some(0x1234));
        assert_eq!(*tail_seen.borrow(), Some(-7));
    }

    #[test]
    fn upgrade13_55efb0_zero_handle_returns_entry_eax_and_installs_message_pointer() {
        let called = RefCell::new(false);
        let mut message = 0x5555u32;
        let result = sub_55efb0_upgrade(0, 0x1234, &mut message, |_, _, _, _| {
            *called.borrow_mut() = true;
            0
        });
        assert_eq!(result, 0x1234);
        assert_eq!(message, 0x5555);
        assert!(!*called.borrow());

        let seen = RefCell::new(None);
        let mut message = 0u32;
        let result = sub_55efb0_upgrade(7, 0x1234, &mut message, |a, b, c, ebx| {
            *seen.borrow_mut() = Some((a, b, c, ebx));
            0x8899
        });
        assert_eq!(result, 0x8899);
        assert_eq!(message, SUB_55EFB0_MESSAGE_PTR);
        assert_eq!(SUB_55EFB0_MESSAGE_PTR, 0x005A_A998);
        assert_eq!(*seen.borrow(), Some((7, 0, 0, SUB_55EFB0_MESSAGE_PTR)));
    }

    #[test]
    fn upgrade13_513b00_probe_receives_zero_and_disconnect_gets_rebuilt_registers() {
        let input = RetailBridgeRegs {
            eax: 9,
            ecx: 0x77,
            edx: 0x88,
            ebx: 0x99,
            esi: 0xaa,
            edi: 0xbb,
        };
        let probe_seen = RefCell::new(None);
        let disconnect_seen = RefCell::new(None);
        let result = sub_513b00_upgrade(
            input,
            |call| {
                *probe_seen.borrow_mut() = Some(call);
                1
            },
            |call| *disconnect_seen.borrow_mut() = Some(call),
        );
        assert_eq!(result, 3);
        assert_eq!(
            *probe_seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0051_7470,
                regs: RetailBridgeRegs { eax: 0, ..input },
                stack: [0; 3],
            })
        );
        assert_eq!(
            *disconnect_seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0051_7360,
                regs: RetailBridgeRegs {
                    eax: 2,
                    ecx: 0x77,
                    edx: 0,
                    ebx: 0,
                    esi: 0xaa,
                    edi: 0xbb,
                },
                stack: [0; 3],
            })
        );

        let disconnect_called = RefCell::new(false);
        let result = sub_513b00_upgrade(input, |_| 0, |_| *disconnect_called.borrow_mut() = true);
        assert_eq!(result, 3);
        assert!(!*disconnect_called.borrow());
    }

    #[test]
    fn upgrade13_4d1b70_two_closure_registers_and_gate_order() {
        let table = [5i32, 20, 30];
        let seen1 = RefCell::new(None);
        let seen2 = RefCell::new(None);
        let result = sub_4d1b70_upgrade(
            0,
            1,
            &table,
            0,
            1,
            |call| {
                *seen1.borrow_mut() = Some(call);
                20
            },
            |call| {
                *seen2.borrow_mut() = Some(call);
                1
            },
        );
        assert_eq!(result, 1);
        assert_eq!(
            *seen1.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0043_C610,
                regs: RetailBridgeRegs {
                    eax: 0,
                    edx: 1,
                    ..RetailBridgeRegs::default()
                },
                stack: [0; 3],
            })
        );
        assert_eq!(
            *seen2.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0043_DED0,
                regs: RetailBridgeRegs {
                    eax: 0,
                    ecx: 20,
                    edx: 1,
                    ..RetailBridgeRegs::default()
                },
                stack: [0; 3],
            })
        );

        let calls = RefCell::new(0usize);
        let result = sub_4d1b70_upgrade(
            1,
            1,
            &table,
            0,
            1,
            |_| {
                *calls.borrow_mut() += 1;
                0
            },
            |_| {
                *calls.borrow_mut() += 1;
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(*calls.borrow(), 0);

        let accept_calls = RefCell::new(0usize);
        let result = sub_4d1b70_upgrade(
            0,
            1,
            &table,
            0,
            1,
            |_| 19,
            |_| {
                *accept_calls.borrow_mut() += 1;
                1
            },
        );
        assert_eq!(result, 0);
        assert_eq!(*accept_calls.borrow(), 0);

        let result = sub_4d1b70_upgrade(0, 1, &table, 0, 1, |_| 20, |_| 2);
        assert_eq!(result, 0);
        let result = sub_4d1b70_upgrade(0, 1, &table, 1, 1, |_| 20, |_| 1);
        assert_eq!(result, 0);
        let result = sub_4d1b70_upgrade(0, 1, &table, 0, 0, |_| 20, |_| 1);
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade13_outbound_slot_messages_send_register_and_payload_contract() {
        let seen = RefCell::new(None);
        sub_4fc340_upgrade(0xdead_beef, 0xcafe_babe, |message| {
            *seen.borrow_mut() = Some(message);
        });
        assert_eq!(
            *seen.borrow(),
            Some(OutboundSlotMessage {
                service: 0x0082_6140,
                ecx: 0xcafe_babe,
                length: 8,
                payload: [2, 0, 0, 0, 0xef, 0xbe, 0xad, 0xde],
            })
        );

        let seen = RefCell::new(None);
        sub_4fc340_upgrade(0, 0, |message| *seen.borrow_mut() = Some(message));
        assert_eq!(
            seen.borrow().map(|message| message.payload),
            Some([2, 0, 0, 0, 0, 0, 0, 0])
        );

        let seen = RefCell::new(None);
        assert!(sub_4fc5e0_upgrade(0, 0xcafe_babe, 0x99, |message| {
            *seen.borrow_mut() = Some(message);
        }));
        assert_eq!(
            *seen.borrow(),
            Some(OutboundSlotMessage {
                service: 0,
                ecx: 0x99,
                length: 8,
                payload: [3, 0, 0, 0, 0xbe, 0xba, 0xfe, 0xca],
            })
        );

        let called = RefCell::new(false);
        assert!(!sub_4fc5e0_upgrade(1, 0xcafe_babe, 0x99, |_| {
            *called.borrow_mut() = true;
        }));
        assert!(!*called.borrow());
    }
}
