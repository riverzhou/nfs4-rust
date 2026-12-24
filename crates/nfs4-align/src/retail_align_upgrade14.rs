//! Retail alignment upgrade 14: complete contracts for 25 partial ledger rows
//! at addresses below 0x004D0000.
//!
//! The earlier partial models either reduced a function to its high-level
//! effect or accepted a decompiler "undefined" value as an explicit argument.
//! The disassembly for each address below resolves those values: entry and
//! callee registers, real return values, stack argument order and the exact
//! callee contract.  The callback types describe what the original callee
//! sees on entry and what the caller reads back from it.

use crate::retail_align_upgrade13::{RetailBridgeCall, RetailBridgeRegs};

/// Shared description of a call with five stack arguments, top of stack first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade14Call5 {
    pub target_slot: u32,
    pub regs: RetailBridgeRegs,
    pub stack: [u32; 5],
}

fn sign_extend_low16(value: u32) -> u32 {
    (value as u16 as i16) as i32 as u32
}

fn signed_high_word(value: u32) -> i32 {
    (value as i32) >> 16
}

// ---------------------------------------------------------------------------
// 0x00477520 / 0x0047ED60: call then xor eax,eax
// ---------------------------------------------------------------------------

/// `sub_477520`: the callee at 0x005060D0 receives the six entry registers
/// unchanged and no stack arguments.  Its EAX is discarded; the tail
/// `xor eax,eax` before the epilogue makes the return value 0.  The
/// surrounding local increment is dead (the loaded register is never used).
pub fn sub_477520_upgrade(input: RetailBridgeRegs, call: impl FnOnce(RetailBridgeCall)) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0050_60D0,
        regs: input,
        stack: [0; 3],
    });
    0
}

/// `sub_47ED60`: same shape as `sub_477520`; the callee is 0x0049EA20.
pub fn sub_47ed60_upgrade(input: RetailBridgeRegs, call: impl FnOnce(RetailBridgeCall)) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0049_EA20,
        regs: input,
        stack: [0; 3],
    });
    0
}

// ---------------------------------------------------------------------------
// 0x004690D0: stdcall five-argument indirect dispatch
// ---------------------------------------------------------------------------

/// `sub_4690D0`: pushes `a5,a4,a3,a2,a1` (so `[esp]=a1` at callee entry),
/// calls the pointer stored at 0x009E8008 and returns its EAX through
/// `mov [ebp-4],eax; mov eax,[ebp-4]`.  The five stack arguments are removed
/// by the callee (the wrapper ends in `ret 0x14`).  Before the call EAX has
/// been assigned `a1` by the last `mov eax,[ebp+8]`; the other registers keep
/// their entry values.
pub fn sub_4690d0_upgrade(
    input: RetailBridgeRegs,
    args: [u32; 5],
    call: impl FnOnce(Upgrade14Call5) -> i32,
) -> i32 {
    call(Upgrade14Call5 {
        target_slot: 0x009E_8008,
        regs: RetailBridgeRegs {
            eax: args[0],
            ..input
        },
        stack: args,
    })
}

// ---------------------------------------------------------------------------
// 0x004BCBB0: the ECX left by the refresh call is the layout call's v1
// ---------------------------------------------------------------------------

/// `sub_4BCBB0`: calls 0x004B8FC0 with EAX=a1 and the entry registers, then
/// reloads EAX=a1 and calls 0x004B8DE0.  No instruction writes ECX between
/// the two calls, so the second callee's ECX is whatever the first callee
/// left in ECX (the decompiler's undefined `v1`) and EDX is likewise the
/// first callee's EDX.  The second call's EAX is returned.
pub fn sub_4bcbb0_upgrade(
    input: RetailBridgeRegs,
    a1: u32,
    refresh_4b8fc0: impl FnOnce(RetailBridgeCall) -> RetailBridgeRegs,
    layout_4b8de0: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    let after = refresh_4b8fc0(RetailBridgeCall {
        target_slot: 0x004B_8FC0,
        regs: RetailBridgeRegs { eax: a1, ..input },
        stack: [0; 3],
    });
    layout_4b8de0(RetailBridgeCall {
        target_slot: 0x004B_8DE0,
        regs: RetailBridgeRegs { eax: a1, ..after },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00453550: table-selected argument and 64-bit result
// ---------------------------------------------------------------------------

/// Address of the unaligned dword load in `sub_453550`.
pub const SUB_453550_TABLE_BASE: u32 = 0x005B_0796;

/// `sub_453550`: `sub_4534F0(a1)` returns an index in EAX; the wrapper loads
/// the dword at `0x5B0796 + 2*index`, applies `sar eax,0x10`, and passes that
/// sign-extended value to `sub_530080`.  The 64-bit result is returned in
/// `EDX:EAX` untouched.  The decompiler's `v1` is not a parameter at all.
pub fn sub_453550_upgrade(
    input: RetailBridgeRegs,
    a1: u32,
    prepare: impl FnOnce(RetailBridgeCall) -> RetailBridgeRegs,
    lookup: impl FnOnce(u32) -> u32,
    next: impl FnOnce(RetailBridgeCall) -> i64,
) -> i64 {
    let prepared = prepare(RetailBridgeCall {
        target_slot: 0x0045_34F0,
        regs: RetailBridgeRegs { eax: a1, ..input },
        stack: [0; 3],
    });
    let dword = lookup(prepared.eax);
    let argument = signed_high_word(dword) as u32;
    next(RetailBridgeCall {
        target_slot: 0x0053_0080,
        regs: RetailBridgeRegs {
            eax: argument,
            ..prepared
        },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00479820 / 0x0047F3C0: listener flag + sign-extended EBX argument
// ---------------------------------------------------------------------------

/// `sub_479820`: the 16-bit `a3` is read from the low word of EBX.  On
/// `a3 == 13` the dword at 0x0068C3F4 is set to 1.  The callee 0x004ACA70
/// then receives EAX=a1, EDX=a2, EBX = sign-extended 16-bit a3, and the
/// entry ECX/ESI/EDI.
pub fn sub_479820_upgrade(
    input: RetailBridgeRegs,
    flag_68c3f4: &mut u32,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    if (input.ebx as u16) == 13 {
        *flag_68c3f4 = 1;
    }
    call(RetailBridgeCall {
        target_slot: 0x004A_CA70,
        regs: RetailBridgeRegs {
            ebx: sign_extend_low16(input.ebx),
            ..input
        },
        stack: [0; 3],
    })
}

/// `sub_47F3C0`: identical argument dispatch, but the `a3 == 13` branch
/// clears 0x00726BB4 through `xor edx,edx; mov [0x726BB4],edx` before EDX is
/// reloaded with a2 for the call.
pub fn sub_47f3c0_upgrade(
    input: RetailBridgeRegs,
    flag_726bb4: &mut u32,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    if (input.ebx as u16) == 13 {
        *flag_726bb4 = 0;
    }
    call(RetailBridgeCall {
        target_slot: 0x004A_CA70,
        regs: RetailBridgeRegs {
            ebx: sign_extend_low16(input.ebx),
            ..input
        },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x004A7700: layout record update and EDX argument to sub_4A7A60
// ---------------------------------------------------------------------------

/// Fields of the layout record touched by `sub_4A7700`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Upgrade14LayoutRecord {
    pub dword_100: u32,
    pub dword_104: u32,
    pub word_122: u16,
}

/// `sub_4A7700`: copies dword +100 to +104 and writes word +122 = 1, then
/// calls 0x004A7A60.  The disassembly shows EDX still holds the copied value
/// `[a1+100]` when the call is made (the decompiler printed `a1` twice);
/// 0x004A7A60 does not write EDX before its own call to `sub_4A6B20`, so that
/// value remains live in EDX across the entry of both callees.
pub fn sub_4a7700_upgrade(
    input: RetailBridgeRegs,
    record: &mut Upgrade14LayoutRecord,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    record.dword_104 = record.dword_100;
    record.word_122 = 1;
    let copied = record.dword_100;
    call(RetailBridgeCall {
        target_slot: 0x004A_7A60,
        regs: RetailBridgeRegs {
            edx: copied,
            ..input
        },
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00431AB0: conditional expression is the identity on EAX
// ---------------------------------------------------------------------------

/// `sub_431AB0`: calls 0x00431820 with the entry registers unchanged (there
/// is no argument setup) and returns its EAX.  The `v2 != 0 ? v2 : 0`
/// expression is the identity, including negative results.
pub fn sub_431ab0_upgrade(
    input: RetailBridgeRegs,
    call: impl FnOnce(RetailBridgeCall) -> i32,
) -> i32 {
    call(RetailBridgeCall {
        target_slot: 0x0043_1820,
        regs: input,
        stack: [0; 3],
    })
}

// ---------------------------------------------------------------------------
// 0x00463BB0: state 5 -> 6 transition with the state object in EAX
// ---------------------------------------------------------------------------

/// `sub_463BB0`: only when the low 16 bits of EBX are non-zero and the state
/// at `object+0x58` equals 5 does it call 0x00505FF0 (with EAX reloaded from
/// 0x00682108, the state object pointer) and then store 6.  The function
/// always returns 0.
pub fn sub_463bb0_upgrade(
    input: RetailBridgeRegs,
    state_object: u32,
    state_word: &mut u32,
    call: impl FnOnce(RetailBridgeCall),
) -> i32 {
    if (input.ebx as u16) != 0 && *state_word == 5 {
        call(RetailBridgeCall {
            target_slot: 0x0050_5FF0,
            regs: RetailBridgeRegs {
                eax: state_object,
                ..input
            },
            stack: [0; 3],
        });
        *state_word = 6;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0049D550: the cleared gate is EDX preserved as zero by sub_545B30
// ---------------------------------------------------------------------------

/// `sub_49D550`: clears 0x0072B584/0x0072B580.  When the gate at 0x0072B448
/// is non-zero it calls 0x00545B30 with EAX=EBX=old gate, EDX=0 (from
/// `xor edx,edx`), ECX/ESI/EDI as entry.  `sub_545B30` pushes and pops EDX
/// and ECX on all exits, so the callee returns EDX=0 and the wrapper writes
/// that 0 back to the gate.  The function always returns 0.
pub fn sub_49d550_upgrade(
    input: RetailBridgeRegs,
    gate_72b448: &mut u32,
    word_72b584: &mut u32,
    word_72b580: &mut u32,
    close_545b30: impl FnOnce(RetailBridgeCall) -> RetailBridgeRegs,
) -> i32 {
    *word_72b584 = 0;
    *word_72b580 = 0;
    if *gate_72b448 != 0 {
        let old_gate = *gate_72b448;
        let after = close_545b30(RetailBridgeCall {
            target_slot: 0x0054_5B30,
            regs: RetailBridgeRegs {
                eax: old_gate,
                edx: 0,
                ebx: old_gate,
                ..input
            },
            stack: [0; 3],
        });
        *gate_72b448 = after.edx;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004C00B0 / 0x004C00F0 / 0x004C0130: two shifted-word display calls
// ---------------------------------------------------------------------------

fn indexed_shifted_word_dispatch(
    input: RetailBridgeRegs,
    index: i32,
    dword_at_cd4_plus_2: u32,
    dword_at_cd0_plus_2: u32,
    mut reset: impl FnMut(RetailBridgeCall),
    mut apply: impl FnMut(RetailBridgeCall) -> i32,
) -> i32 {
    if index == -1 {
        return input.eax as i32;
    }
    reset(RetailBridgeCall {
        target_slot: 0x004C_0410,
        regs: input,
        stack: [0; 3],
    });
    let first = signed_high_word(dword_at_cd4_plus_2) as u32;
    apply(RetailBridgeCall {
        target_slot: 0x0046_E9D0,
        regs: RetailBridgeRegs {
            eax: first,
            ..input
        },
        stack: [0; 3],
    });
    let second = signed_high_word(dword_at_cd0_plus_2) as u32;
    apply(RetailBridgeCall {
        target_slot: 0x0046_E9D0,
        regs: RetailBridgeRegs {
            eax: second,
            ..input
        },
        stack: [0; 3],
    })
}

/// `sub_4C00B0` (`0x004C00B0`): with index != -1 it calls 0x004C0410 and then
/// 0x0046E9D0 twice.  The arguments are the arithmetic high words of the
/// dwords at `0x741CD6 + 8*index` and `0x741CD2 + 8*index`; the result is the
/// second call's EAX.  For index == -1 the epilogue returns the entry EAX
/// untouched (there is no instruction that changes EAX on that path).
pub fn sub_4c00b0_upgrade(
    input: RetailBridgeRegs,
    index: i32,
    dword_at_cd4_plus_2: u32,
    dword_at_cd0_plus_2: u32,
    reset: impl FnMut(RetailBridgeCall),
    apply: impl FnMut(RetailBridgeCall) -> i32,
) -> i32 {
    indexed_shifted_word_dispatch(
        input,
        index,
        dword_at_cd4_plus_2,
        dword_at_cd0_plus_2,
        reset,
        apply,
    )
}

/// `sub_4C00F0` (`0x004C00F0`): byte-for-byte the same body as `sub_4C00B0`.
pub fn sub_4c00f0_upgrade(
    input: RetailBridgeRegs,
    index: i32,
    dword_at_cd4_plus_2: u32,
    dword_at_cd0_plus_2: u32,
    reset: impl FnMut(RetailBridgeCall),
    apply: impl FnMut(RetailBridgeCall) -> i32,
) -> i32 {
    indexed_shifted_word_dispatch(
        input,
        index,
        dword_at_cd4_plus_2,
        dword_at_cd0_plus_2,
        reset,
        apply,
    )
}

/// `sub_4C0130` (`0x004C0130`): byte-for-byte the same body as `sub_4C00B0`.
pub fn sub_4c0130_upgrade(
    input: RetailBridgeRegs,
    index: i32,
    dword_at_cd4_plus_2: u32,
    dword_at_cd0_plus_2: u32,
    reset: impl FnMut(RetailBridgeCall),
    apply: impl FnMut(RetailBridgeCall) -> i32,
) -> i32 {
    indexed_shifted_word_dispatch(
        input,
        index,
        dword_at_cd4_plus_2,
        dword_at_cd0_plus_2,
        reset,
        apply,
    )
}

// ---------------------------------------------------------------------------
// 0x004BFDC0: two display helpers and the eight-argument second call
// ---------------------------------------------------------------------------

/// Stack/register contract of the `sub_46EB20` call made by `sub_4BFDC0`.
/// `arg7` is the address of the local `v1` initialised to -1.
pub struct Upgrade14Call46eb20<'a> {
    pub regs: RetailBridgeRegs,
    pub arg5: u32,
    pub arg6: u32,
    pub arg7: &'a mut i32,
    pub arg8: u32,
}

/// `sub_4BFDC0` (`0x004BFDC0`): for index != -1, `sub_46EAF0` receives the
/// arithmetic high word in EAX, ECX=index, EDX=0xFFFFFFFF; the following
/// `sub_46EB20` receives EAX=same high word, EDX=ECX=EBX=0 and four stack
/// words `[0,0,&v1,0]`, where the local `v1` starts at -1.  For index == -1
/// the function jumps to the epilogue without touching EAX, so it returns
/// the entry EAX (the old model's None).
pub fn sub_4bfdc0_upgrade(
    input: RetailBridgeRegs,
    index: i32,
    dword_at_cd4_plus_2: u32,
    first: impl FnOnce(RetailBridgeCall),
    second: impl FnOnce(Upgrade14Call46eb20<'_>) -> i32,
) -> i32 {
    if index == -1 {
        return input.eax as i32;
    }
    let shifted = signed_high_word(dword_at_cd4_plus_2) as u32;
    first(RetailBridgeCall {
        target_slot: 0x0046_EAF0,
        regs: RetailBridgeRegs {
            eax: shifted,
            ecx: index as u32,
            edx: 0xFFFF_FFFF,
            ..input
        },
        stack: [0; 3],
    });
    let mut v1 = -1i32;
    second(Upgrade14Call46eb20 {
        regs: RetailBridgeRegs {
            eax: shifted,
            ecx: 0,
            edx: 0,
            ebx: 0,
            esi: input.esi,
            edi: input.edi,
        },
        arg5: 0,
        arg6: 0,
        arg7: &mut v1,
        arg8: 0,
    })
}

// ---------------------------------------------------------------------------
// 0x004C6620: 265512-byte clear followed by 1577-dword snapshot copy
// ---------------------------------------------------------------------------

/// Destination address of the `rep movsd` in `sub_4C6620`.
pub const SUB_4C6620_DEST_ADDRESS: u32 = 0x0074_21B0;
/// Byte count passed to the zeroing helper 0x00547C8C in EDX (0x40D28).
pub const SUB_4C6620_CLEAR_BYTES: usize = 0x0004_0D28;
/// Dword count left in ECX for the following `rep movsd` (0x629).
pub const SUB_4C6620_COPY_WORDS: usize = 0x0000_0629;

/// `sub_4C6620`: when 0x007C4BE4 is zero, `sub_547C8C` is called with
/// EAX=0x7421B0, EDX=0x40D28, EBX=0 and ECX=0x629; it clears 265512 bytes and
/// returns EAX=0x7421B0+0x40D28.  The caller's ECX=0x629, ESI=0x7C3C04 and
/// EDI=0x7421B0 are not modified by that helper, so `rep movsd` copies exactly
/// 1577 dwords from 0x7C3C04 into the beginning of the cleared buffer.  EAX
/// (0x00782ED8) is returned.  When the gate is non-zero EAX is the entry EAX.
pub fn sub_4c6620_upgrade(entry_eax: u32, gate_7c4be4: u32, dest: &mut [u8], src: &[u8]) -> u32 {
    if gate_7c4be4 != 0 {
        return entry_eax;
    }
    assert!(dest.len() >= SUB_4C6620_CLEAR_BYTES);
    assert!(src.len() >= SUB_4C6620_COPY_WORDS * 4);
    dest[..SUB_4C6620_CLEAR_BYTES].fill(0);
    let copy_bytes = SUB_4C6620_COPY_WORDS * 4;
    dest[..copy_bytes].copy_from_slice(&src[..copy_bytes]);
    SUB_4C6620_DEST_ADDRESS.wrapping_add(SUB_4C6620_CLEAR_BYTES as u32)
}

// ---------------------------------------------------------------------------
// 0x0042E510: the loop start is EDX after 0x54AFF0 (zero, not undefined)
// ---------------------------------------------------------------------------

/// `sub_42E510`: first calls 0x0054A5F0 with EAX=0, then 0x00420470, then
/// `xor edx,edx; call 0x0054AFF0`.  0x0054AFF0 starts with `push edx` and
/// ends with `pop edx`, so EDX is still zero when it is stored as the loop
/// variable.  The loop therefore calls 0x0054A5F0 with EAX=0..119 (120 calls
/// after the initial EAX=0 call).  If byte 0x005CF094 is non-zero it calls
/// 0x0042E750, and finally returns EAX from 0x00429D70.
pub fn sub_42e510_upgrade(
    input: RetailBridgeRegs,
    flag_5cf094: bool,
    mut tick_54a5f0: impl FnMut(u32),
    mut middle_420470: impl FnMut(),
    alt_54aff0: impl FnOnce(RetailBridgeRegs) -> RetailBridgeRegs,
    mut extra_42e750: impl FnMut(),
    finish_429d70: impl FnOnce() -> i32,
) -> i32 {
    tick_54a5f0(0);
    middle_420470();
    // `xor edx,edx` before the call; 0x54AFF0 preserves EDX (push/pop edx).
    let alt_result = alt_54aff0(RetailBridgeRegs { edx: 0, ..input });
    let mut index = alt_result.edx as i32;
    while index < 120 {
        tick_54a5f0(index as u32);
        index += 1;
    }
    if flag_5cf094 {
        extra_42e750();
    }
    finish_429d70()
}

// ---------------------------------------------------------------------------
// 0x0047A020: 20-byte packet with six untouched stack bytes
// ---------------------------------------------------------------------------

/// `sub_47A020`: builds a 20-byte stack packet.  Byte 0 is 0x0C, byte 1 is
/// `byte_7C4D24`, the three dwords at offsets 4/8/12 are 0x7C4B54/58/5C.
/// The bytes at offsets 2, 3 and 16..19 are never written (uninitialised
/// stack slots) and are therefore modelled as caller-provided reserved bytes.
/// The call to 0x004FB400 sees EAX=0 (service), EDX=&packet, ECX=entry ECX,
/// EBX=0x14 (20 bytes); its EAX is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade14Packet20 {
    pub service: u32,
    pub ecx: u32,
    pub length: u32,
    pub payload: [u8; 20],
}

pub fn sub_47a020_upgrade(
    input: RetailBridgeRegs,
    reserved: [u8; 6],
    flag_7c4d24: u8,
    values_7c4b54: [u32; 3],
    send: impl FnOnce(Upgrade14Packet20) -> i32,
) -> i32 {
    let mut payload = [0u8; 20];
    payload[0] = 12;
    payload[1] = flag_7c4d24;
    payload[2..4].copy_from_slice(&reserved[..2]);
    for (index, value) in values_7c4b54.iter().enumerate() {
        let offset = 4 + 4 * index;
        payload[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    payload[16..20].copy_from_slice(&reserved[2..]);
    send(Upgrade14Packet20 {
        service: 0,
        ecx: input.ecx,
        length: 0x14,
        payload,
    })
}

// ---------------------------------------------------------------------------
// 0x00430410: both release branches clear their gate to zero
// ---------------------------------------------------------------------------

/// `sub_430410`: for a non-zero first gate (0x005CF3A8) it calls 0x004EFE50
/// with EAX=EDX=gate, ECX=0 and then writes the callee's ECX to the gate.
/// 0x004EFE50 never writes ECX and only calls 0x00545B30 (which preserves
/// ECX), so that value is 0 and EAX=1.  For a non-zero second gate
/// (0x005CF3AC) it calls 0x00545B30 with EAX=EBX=gate, ESI=0, clears the
/// gate and leaves EAX=1.  Otherwise the entry EAX is returned.
pub fn sub_430410_upgrade(
    input: RetailBridgeRegs,
    first_5cf3a8: &mut u32,
    second_5cf3ac: &mut u32,
    mut release_first_4efe50: impl FnMut(RetailBridgeCall) -> RetailBridgeRegs,
    mut release_second_545b30: impl FnMut(RetailBridgeCall) -> RetailBridgeRegs,
) -> i32 {
    let mut result = input.eax as i32;
    let mut regs = input;
    if *first_5cf3a8 != 0 {
        let value = *first_5cf3a8;
        let after = release_first_4efe50(RetailBridgeCall {
            target_slot: 0x004E_FE50,
            regs: RetailBridgeRegs {
                eax: value,
                edx: value,
                ecx: 0,
                ..input
            },
            stack: [0; 3],
        });
        *first_5cf3a8 = after.ecx;
        result = after.eax as i32;
        regs = after;
    } else {
        regs.edx = 0;
    }
    if *second_5cf3ac != 0 {
        let value = *second_5cf3ac;
        let after = release_second_545b30(RetailBridgeCall {
            target_slot: 0x0054_5B30,
            regs: RetailBridgeRegs {
                eax: value,
                ebx: value,
                esi: 0,
                ..regs
            },
            stack: [0; 3],
        });
        *second_5cf3ac = 0;
        result = after.eax as i32;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0048DF60: seven menu-node lookups with explicit title code 0x4D5
// ---------------------------------------------------------------------------

/// String-address arguments passed to `sub_47EE80` by `sub_48DF60` in order.
pub const SUB_48DF60_PRESET_BUTTON: u32 = 0x0059_6C70;
pub const SUB_48DF60_MENU_TITLE: u32 = 0x0059_6C7D;
pub const SUB_48DF60_MIRROR_BUTTON: u32 = 0x0059_6C87;
pub const SUB_48DF60_OPPONENT_LIST: u32 = 0x0059_6C94;
pub const SUB_48DF60_COP_RADAR_LIST: u32 = 0x0059_6CA7;
pub const SUB_48DF60_SPLITTIME_BUTTON: u32 = 0x0059_6CBA;
pub const SUB_48DF60_DAMAGE_LIST: u32 = 0x0059_6CCA;
/// Immediate passed in EAX to `sub_530080` when the menu-title node exists.
pub const SUB_48DF60_TITLE_CODE: u32 = 0x0000_04D5;

/// Menu node fields touched by `sub_48DF60`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Upgrade14UiNode {
    pub flags_8: u8,
    pub field_58: u32,
}

/// `sub_48DF60`: looks up seven nodes through `sub_47EE80(a2, label)` in the
/// order presetButton, (menuTitle when a1 != 2), mirrorButton,
/// opponentListButton, copRadarListButton, splittimeButton, damageListButton.
/// On a present menuTitle node the code calls `sub_530080(0x4D5)` (EAX is the
/// literal; the decompiler's `v2` was undefined) and stores the result at
/// node+0x58.  The other masks are &=0x7F, &=0x7F, &=0x7E,
/// (|=0x80, &=0xFE), &=0xFE and &=0xFE.  The last lookup's pointer (or null)
/// is returned by the function.
pub fn sub_48df60_upgrade(
    a1: u32,
    a2: u32,
    nodes: &mut [Upgrade14UiNode],
    mut lookup_47ee80: impl FnMut(u32, u32) -> Option<usize>,
    call_530080: impl FnOnce(u32) -> u32,
) -> Option<usize> {
    let mut last = lookup_47ee80(a2, SUB_48DF60_PRESET_BUTTON);
    if let Some(index) = last {
        nodes[index].flags_8 &= 0x7F;
    }
    if a1 != 2 {
        if let Some(index) = lookup_47ee80(a2, SUB_48DF60_MENU_TITLE) {
            nodes[index].field_58 = call_530080(SUB_48DF60_TITLE_CODE);
        }
    }
    if let Some(index) = lookup_47ee80(a2, SUB_48DF60_MIRROR_BUTTON) {
        nodes[index].flags_8 &= 0x7F;
    }
    if let Some(index) = lookup_47ee80(a2, SUB_48DF60_OPPONENT_LIST) {
        nodes[index].flags_8 &= 0x7E;
    }
    if let Some(index) = lookup_47ee80(a2, SUB_48DF60_COP_RADAR_LIST) {
        nodes[index].flags_8 |= 0x80;
        nodes[index].flags_8 &= 0xFE;
    }
    if let Some(index) = lookup_47ee80(a2, SUB_48DF60_SPLITTIME_BUTTON) {
        nodes[index].flags_8 &= 0xFE;
    }
    last = lookup_47ee80(a2, SUB_48DF60_DAMAGE_LIST);
    if let Some(index) = last {
        nodes[index].flags_8 &= 0xFE;
    }
    last
}

// ---------------------------------------------------------------------------
// 0x00492F30: menu reset and the ECX result stored at 0x008ADA84
// ---------------------------------------------------------------------------

/// Globals written by `sub_492F30`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade14MenuReset {
    pub dword_729430: u32,
    pub dword_7293a0: [u32; 20],
    pub dword_729398: u32,
    pub dword_72939c: u32,
    pub dword_8ada84: u32,
}

/// `sub_492F30`: clears 0x00729430, the 20-dword table at 0x007293A0, stores
/// 5 at 0x00729398 and 0x0068C870 at 0x0072939C.  It then calls 0x004920F0
/// with EAX=EDX=0x0068C870, ECX=1 (EDI is 0 from the clearing loop), stores
/// the callee's ECX at 0x008ADA84 (the old "v1" undefined value) and returns
/// the callee's EAX.
pub fn sub_492f30_upgrade(
    input: RetailBridgeRegs,
    state: &mut Upgrade14MenuReset,
    call_4920f0: impl FnOnce(RetailBridgeCall) -> (i32, u32),
) -> i32 {
    state.dword_729430 = 0;
    state.dword_7293a0 = [0; 20];
    state.dword_729398 = 5;
    state.dword_72939c = 0x0068_C870;
    let (eax, ecx) = call_4920f0(RetailBridgeCall {
        target_slot: 0x0049_20F0,
        regs: RetailBridgeRegs {
            eax: 0x0068_C870,
            edx: 0x0068_C870,
            ecx: 1,
            edi: 0,
            ..input
        },
        stack: [0; 3],
    });
    state.dword_8ada84 = ecx;
    eax
}

// ---------------------------------------------------------------------------
// 0x00441C40 / 0x00441CA0: path formatting plus three post-format calls
// ---------------------------------------------------------------------------

/// Format strings read from 0x00592B16 and 0x00592B27.
pub const SUB_441C40_FORMAT: &str = "c:\\%02d\\%04d.tga";
pub const SUB_441CA0_FORMAT: &str = "c:\\T%02d\\%04d.tga";

fn screenshot_path(tag: &str, folder: i32, value: i32) -> String {
    format!("c:\\{tag}{folder:02}\\{value:04}.tga")
}

/// `sub_441C40`: formats `c:\%02d\%04d.tga` into the 300-byte stack buffer
/// with (a1, counter+a2), increments the global counter, then calls
/// 0x0054CA10 (EAX is the character count returned by sprintf, ECX is the
/// new counter), 0x0054CDF0 (EAX=&buffer) and 0x0054CA30, returning the last
/// call's EAX.  The entry ECX is saved on the stack and restored only in the
/// epilogue.
pub fn sub_441c40_upgrade(
    folder: i32,
    offset: i32,
    counter_661984: &mut i32,
    call_54ca10: impl FnOnce(u32, u32),
    call_54cdf0: impl FnOnce(&str),
    call_54ca30: impl FnOnce() -> i32,
) -> i32 {
    let value = counter_661984.wrapping_add(offset);
    let text = screenshot_path("", folder, value);
    *counter_661984 = counter_661984.wrapping_add(1);
    call_54ca10(text.len() as u32, *counter_661984 as u32);
    call_54cdf0(&text);
    call_54ca30()
}

/// `sub_441CA0`: same pipeline with format `c:\T%02d\%04d.tga`.
pub fn sub_441ca0_upgrade(
    folder: i32,
    offset: i32,
    counter_661984: &mut i32,
    call_54ca10: impl FnOnce(u32, u32),
    call_54cdf0: impl FnOnce(&str),
    call_54ca30: impl FnOnce() -> i32,
) -> i32 {
    let value = counter_661984.wrapping_add(offset);
    let text = screenshot_path("T", folder, value);
    *counter_661984 = counter_661984.wrapping_add(1);
    call_54ca10(text.len() as u32, *counter_661984 as u32);
    call_54cdf0(&text);
    call_54ca30()
}

// ---------------------------------------------------------------------------
// 0x004B70E0: low-word request id + two-stage descriptor construction
// ---------------------------------------------------------------------------

/// First call of `sub_4B70E0`: 0x004510F0 receives EAX=0, EBX=0, ESI/EDI as
/// entry, EDX=&v4 (the low 16 bits of record dword +236) and ECX=&v2.
/// `buffer` starts at `&v2` and its last dword (index 42) is `a1`, which is
/// the same address as `v3[40]`.
pub struct Upgrade14RequestPrefix<'a> {
    pub eax: u32,
    pub ebx: u32,
    pub esi: u32,
    pub edi: u32,
    pub v4: &'a mut u32,
    pub buffer: &'a mut [u32; 43],
}

/// `sub_4B70E0`: stores the low 16 bits of the dword at `record+236` in v4,
/// sets `v3[40]=a1`, then calls 0x004510F0 with EAX=0, EBX=0, EDX=&v4,
/// ECX=&v2.  On return it loads EAX=&v3 (`&v2` plus 8 bytes) and returns
/// 0x00473450's EAX.  The old partial model stopped at the low-word
/// extraction and did not model either call.
pub fn sub_4b70e0_upgrade(
    input: RetailBridgeRegs,
    record_dword_236: u32,
    a1: u32,
    first_4510f0: impl FnOnce(Upgrade14RequestPrefix<'_>) -> RetailBridgeRegs,
    second_473450: impl FnOnce(RetailBridgeRegs, &[u32; 41]) -> i32,
) -> i32 {
    let mut v4 = record_dword_236 & 0xFFFF;
    let mut buffer = [0u32; 43];
    buffer[42] = a1;
    let after = first_4510f0(Upgrade14RequestPrefix {
        eax: 0,
        ebx: 0,
        esi: input.esi,
        edi: input.edi,
        v4: &mut v4,
        buffer: &mut buffer,
    });
    let mut v3 = [0u32; 41];
    v3.copy_from_slice(&buffer[2..]);
    second_473450(after, &v3)
}

// ---------------------------------------------------------------------------
// 0x004C03B0: v0 is ECX on return from sub_4C0290; gate returns entry EAX
// ---------------------------------------------------------------------------

/// Registers written back by `sub_4C03B0` when its two gates pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Upgrade14State4c03b0 {
    pub dword_741cc8: i32,
    pub dword_741ccc: i32,
    pub dword_741cd0: i32,
    pub dword_741d68: u32,
}

/// Result of the `sub_4C0290` call: EAX is stored at 0x741CC8 and ECX (the
/// decompiler's undefined `v0`) is stored at both 0x741CCC and 0x741CD0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade14EaxEcx {
    pub eax: i32,
    pub ecx: i32,
}

/// `sub_4C03B0`: only when index != -1 and 0x007C4BE4 == 0.  Otherwise the
/// epilogue leaves EAX untouched (entry EAX).  On the active path:
/// `dword_741CC8 = sub_4C0290()`, then ECX returned by that call becomes both
/// `dword_741CCC` and `dword_741CD0`; `dword_741D68 = 1`;
/// `sub_519300(EAX=[0x853B94], EDX=0x4C1570, ECX=10, EBX=EAX_from_4C0290)`;
/// finally 0x004C0410 is called and its EAX is returned.
pub fn sub_4c03b0_upgrade(
    input: RetailBridgeRegs,
    index: i32,
    gate_7c4be4: u32,
    list_ptr_853b94: u32,
    state: &mut Upgrade14State4c03b0,
    call_4c0290: impl FnOnce(RetailBridgeCall) -> Upgrade14EaxEcx,
    call_519300: impl FnOnce(RetailBridgeCall) -> i32,
    call_4c0410: impl FnOnce() -> i32,
) -> i32 {
    if index == -1 || gate_7c4be4 != 0 {
        return input.eax as i32;
    }
    let pair = call_4c0290(RetailBridgeCall {
        target_slot: 0x004C_0290,
        regs: RetailBridgeRegs { ecx: 0, ..input },
        stack: [0; 3],
    });
    state.dword_741cc8 = pair.eax;
    state.dword_741ccc = pair.ecx;
    state.dword_741cd0 = pair.ecx;
    state.dword_741d68 = 1;
    call_519300(RetailBridgeCall {
        target_slot: 0x0051_9300,
        regs: RetailBridgeRegs {
            eax: list_ptr_853b94,
            edx: 0x004C_1570,
            ecx: 10,
            ebx: pair.eax as u32,
            esi: list_ptr_853b94,
            edi: input.edi,
        },
        stack: [0; 3],
    });
    call_4c0410()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn regs(eax: u32, ecx: u32, edx: u32, ebx: u32, esi: u32, edi: u32) -> RetailBridgeRegs {
        RetailBridgeRegs {
            eax,
            ecx,
            edx,
            ebx,
            esi,
            edi,
        }
    }

    #[test]
    fn upgrade14_zero_return_tails_call_with_entry_registers() {
        let input = regs(0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666);
        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_477520_upgrade(input, |call| *seen.borrow_mut() = vec![call]),
            0
        );
        assert_eq!(
            *seen.borrow(),
            vec![RetailBridgeCall {
                target_slot: 0x0050_60D0,
                regs: input,
                stack: [0; 3],
            }]
        );
        let seen = RefCell::new(None);
        assert_eq!(
            sub_47ed60_upgrade(input, |call| *seen.borrow_mut() = Some(call)),
            0
        );
        assert_eq!(
            *seen.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0049_EA20,
                regs: input,
                stack: [0; 3],
            })
        );
    }

    #[test]
    fn upgrade14_4690d0_stdcall_five_arg_order_and_ret_14() {
        let input = regs(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD, 0xEEEE, 0xFFFF);
        let args = [0x11, 0x22, 0x33, 0x44, 0x55];
        let seen = RefCell::new(None);
        let result = sub_4690d0_upgrade(input, args, |call| {
            *seen.borrow_mut() = Some(call);
            61
        });
        assert_eq!(result, 61);
        assert_eq!(
            *seen.borrow(),
            Some(Upgrade14Call5 {
                target_slot: 0x009E_8008,
                regs: regs(0x11, 0xBBBB, 0xCCCC, 0xDDDD, 0xEEEE, 0xFFFF),
                stack: [0x11, 0x22, 0x33, 0x44, 0x55],
            })
        );
    }

    #[test]
    fn upgrade14_4bcbb0_threads_ecx_from_refresh_into_layout() {
        let input = regs(0x1, 0x2, 0x3, 0x4, 0x5, 0x6);
        let first = RefCell::new(None);
        let second = RefCell::new(None);
        let result = sub_4bcbb0_upgrade(
            input,
            0x99,
            |call| {
                *first.borrow_mut() = Some(call);
                regs(0xDEAD, 0xCAFE, 0x1234, 0x4444, 0x5555, 0x6666)
            },
            |call| {
                *second.borrow_mut() = Some(call);
                -7
            },
        );
        assert_eq!(result, -7);
        assert_eq!(
            *first.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x004B_8FC0,
                regs: regs(0x99, 0x2, 0x3, 0x4, 0x5, 0x6),
                stack: [0; 3],
            })
        );
        assert_eq!(
            *second.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x004B_8DE0,
                regs: regs(0x99, 0xCAFE, 0x1234, 0x4444, 0x5555, 0x6666),
                stack: [0; 3],
            })
        );
    }

    #[test]
    fn upgrade14_453550_lookup_table_word_and_64bit_result() {
        let input = regs(0x10, 0x20, 0x30, 0x40, 0x50, 0x60);
        let prepared = RefCell::new(None);
        let lookup_index = Cell::new(0);
        let next_call = RefCell::new(None);
        let handle = sub_453550_upgrade(
            input,
            0x55,
            |call| {
                *prepared.borrow_mut() = Some(call);
                regs(2, 0xC, 0xD, 0xE, 0xF, 0x10)
            },
            |index| {
                lookup_index.set(index);
                0x8001_2345
            },
            |call| {
                *next_call.borrow_mut() = Some(call);
                0x0001_0000_0000_1234
            },
        );
        assert_eq!(handle, 0x0001_0000_0000_1234);
        assert_eq!(lookup_index.get(), 2);
        assert_eq!(
            *prepared.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0045_34F0,
                regs: regs(0x55, 0x20, 0x30, 0x40, 0x50, 0x60),
                stack: [0; 3],
            })
        );
        assert_eq!(
            *next_call.borrow(),
            Some(RetailBridgeCall {
                target_slot: 0x0053_0080,
                regs: regs(0xFFFF_8001, 0xC, 0xD, 0xE, 0xF, 0x10),
                stack: [0; 3],
            })
        );
        assert_eq!(SUB_453550_TABLE_BASE, 0x005B_0796);
        assert_eq!(signed_high_word(0x8001_2345), -32767);

        // The four dwords read from 0x5B0796 + 2*i in the retail image have
        // high words 322, 339, 334 and 0.  Feed the same dword bytes through
        // the wrapper with the real prepare/next register contract.
        let table = [0x0142_0000u32, 0x0153_0142, 0x014E_0153, 0x0000_014E];
        for (index, expected) in [322i32, 339, 334, 0].into_iter().enumerate() {
            let got = Cell::new(0);
            let from_table = sub_453550_upgrade(
                input,
                0x55,
                |_| regs(index as u32, 0, 0, 0, 0, 0),
                |i| table[i as usize],
                |call| {
                    got.set(call.regs.eax as i32);
                    0
                },
            );
            assert_eq!(from_table, 0);
            assert_eq!(got.get(), expected);
        }
    }

    #[test]
    fn upgrade14_listener_pair_sets_flag_and_sign_extends_a3() {
        let input = regs(0xA1, 0xEC, 0xA2, 0x1234_000C, 0x51, 0x61);
        let mut flag = 5u32;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_479820_upgrade(input, &mut flag, |call| {
                *seen.borrow_mut() = Some(call);
                42
            }),
            42
        );
        assert_eq!(flag, 5);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x004A_CA70,
                regs: regs(0xA1, 0xEC, 0xA2, 12, 0x51, 0x61),
                stack: [0; 3],
            }
        );

        let mut flag = 5u32;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_479820_upgrade(
                regs(0xA1, 0xEC, 0xA2, 0x1234_000D, 0x51, 0x61),
                &mut flag,
                |call| {
                    *seen.borrow_mut() = Some(call);
                    43
                }
            ),
            43
        );
        assert_eq!(flag, 1);
        assert_eq!(seen.borrow().as_ref().unwrap().regs.ebx, 13);

        let mut flag = 5u32;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_47f3c0_upgrade(
                regs(0xA1, 0xEC, 0xA2, 0x1234_000D, 0x51, 0x61),
                &mut flag,
                |call| {
                    *seen.borrow_mut() = Some(call);
                    44
                }
            ),
            44
        );
        assert_eq!(flag, 0);
        assert_eq!(seen.borrow().as_ref().unwrap().regs.ebx, 13);

        let mut flag = 5u32;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_47f3c0_upgrade(
                regs(0xA1, 0xEC, 0xA2, 0x8001, 0x51, 0x61),
                &mut flag,
                |call| {
                    *seen.borrow_mut() = Some(call);
                    0
                }
            ),
            0
        );
        assert_eq!(flag, 5);
        assert_eq!(seen.borrow().as_ref().unwrap().regs.ebx, 0xFFFF_8001);
    }

    #[test]
    fn upgrade14_4a7700_copies_field_and_passes_old_value_in_edx() {
        let input = regs(0x1000, 0x2, 0xDEAD, 0x4, 0x5, 0x6);
        let mut record = Upgrade14LayoutRecord {
            dword_100: 0xABC,
            dword_104: 0,
            word_122: 0,
        };
        let seen = RefCell::new(None);
        let result = sub_4a7700_upgrade(input, &mut record, |call| {
            *seen.borrow_mut() = Some(call);
            0
        });
        assert_eq!(result, 0);
        assert_eq!(record.dword_104, 0xABC);
        assert_eq!(record.word_122, 1);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x004A_7A60,
                regs: regs(0x1000, 0x2, 0xABC, 0x4, 0x5, 0x6),
                stack: [0; 3],
            }
        );
    }

    #[test]
    fn upgrade14_431ab0_returns_callee_eax_for_all_results() {
        let input = regs(0x100, 0x200, 0x300, 0x400, 0x500, 0x600);
        for value in [-7i32, 0, 0x1234] {
            let seen = RefCell::new(None);
            let got = sub_431ab0_upgrade(input, |call| {
                *seen.borrow_mut() = Some(call);
                value
            });
            assert_eq!(got, value);
            assert_eq!(
                seen.borrow().unwrap(),
                RetailBridgeCall {
                    target_slot: 0x0043_1820,
                    regs: input,
                    stack: [0; 3],
                }
            );
        }
    }

    #[test]
    fn upgrade14_463bb0_transition_passes_state_object_in_eax() {
        let input = regs(0x1000, 0x22, 0x33, 0x8000_0001, 0x55, 0x66);
        let mut state = 4u32;
        let called = Cell::new(0);
        assert_eq!(
            sub_463bb0_upgrade(input, 0x7777, &mut state, |_| {
                called.set(called.get() + 1)
            }),
            0
        );
        assert_eq!((state, called.get()), (4, 0));
        state = 5;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_463bb0_upgrade(input, 0x7777, &mut state, |call| {
                *seen.borrow_mut() = Some(call);
            }),
            0
        );
        assert_eq!(state, 6);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0050_5FF0,
                regs: regs(0x7777, 0x22, 0x33, 0x8000_0001, 0x55, 0x66),
                stack: [0; 3],
            }
        );
        let mut state = 5u32;
        assert_eq!(
            sub_463bb0_upgrade(
                regs(0, 0, 0, 0x0001_0000, 0, 0),
                0x7777,
                &mut state,
                |_| panic!("zero low word must not call")
            ),
            0
        );
        assert_eq!(state, 5);
    }

    #[test]
    fn upgrade14_49d550_clears_gate_because_545b30_preserves_edx() {
        let input = regs(0x7777, 0x33, 0x44, 0x55, 0x66, 0x77);
        let mut gate = 9u32;
        let mut word_a = 8u32;
        let mut word_b = 7u32;
        let seen = RefCell::new(None);
        assert_eq!(
            sub_49d550_upgrade(input, &mut gate, &mut word_a, &mut word_b, |call| {
                *seen.borrow_mut() = Some(call);
                RetailBridgeRegs {
                    eax: 1,
                    edx: 0,
                    ..input
                }
            }),
            0
        );
        assert_eq!(gate, 0);
        assert_eq!((word_a, word_b), (0, 0));
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0054_5B30,
                regs: regs(9, 0x33, 0, 9, 0x66, 0x77),
                stack: [0; 3],
            }
        );
        let mut gate = 0u32;
        let mut word_a = 8u32;
        let mut word_b = 7u32;
        assert_eq!(
            sub_49d550_upgrade(input, &mut gate, &mut word_a, &mut word_b, |_| {
                panic!("zero gate must not call")
            }),
            0
        );
        assert_eq!((gate, word_a, word_b), (0, 0, 0));
    }

    #[test]
    fn upgrade14_4c00b0_family_returns_entry_eax_on_minus_one_and_applies_hiwords() {
        let input = regs(0x1357_2468, 0x22, 0x33, 0x44, 0x55, 0x66);
        macro_rules! check {
            ($func:ident) => {{
                assert_eq!(
                    $func(
                        input,
                        -1,
                        0xDEAD_BEEF,
                        0xCAFE_BABE,
                        |_| panic!("gate closed must not reset"),
                        |_| panic!("gate closed must not apply")
                    ),
                    0x1357_2468
                );
                let reset_calls = Cell::new(0u32);
                let applied = RefCell::new(Vec::new());
                let result = $func(
                    input,
                    0,
                    0x8001_0000,
                    0x0002_0000,
                    |call| {
                        reset_calls.set(reset_calls.get() + 1);
                        assert_eq!(call.target_slot, 0x004C_0410);
                        assert_eq!(call.regs, input);
                        assert_eq!(call.stack, [0; 3]);
                    },
                    |call| {
                        assert_eq!(call.target_slot, 0x0046_E9D0);
                        assert_eq!(call.stack, [0; 3]);
                        assert_eq!(call.regs.ecx, input.ecx);
                        assert_eq!(call.regs.edx, input.edx);
                        assert_eq!(call.regs.ebx, input.ebx);
                        assert_eq!(call.regs.esi, input.esi);
                        assert_eq!(call.regs.edi, input.edi);
                        let argument = call.regs.eax as i32;
                        applied.borrow_mut().push(argument);
                        50 + applied.borrow().len() as i32
                    },
                );
                assert_eq!(result, 52);
                assert_eq!(reset_calls.get(), 1);
                assert_eq!(*applied.borrow(), vec![-32767, 2]);
            }};
        }
        check!(sub_4c00b0_upgrade);
        check!(sub_4c00f0_upgrade);
        check!(sub_4c0130_upgrade);
    }

    #[test]
    fn upgrade14_4bfdc0_minus_one_returns_entry_eax_and_builds_46eb20_contract() {
        let input = regs(0x1357_2468, 0x11, 0x22, 0x33, 0x44, 0x55);
        assert_eq!(
            sub_4bfdc0_upgrade(
                input,
                -1,
                0xDEAD_BEEF,
                |_| panic!("gate closed must not call first"),
                |_| panic!("gate closed must not call second")
            ),
            0x1357_2468
        );
        let first = RefCell::new(None);
        let second_seen = RefCell::new(None);
        let result = sub_4bfdc0_upgrade(
            input,
            2,
            0x8001_2345,
            |call| *first.borrow_mut() = Some(call),
            |call| {
                assert_eq!(call.regs, regs(0xFFFF_8001, 0, 0, 0, 0x44, 0x55));
                assert_eq!((call.arg5, call.arg6, call.arg8), (0, 0, 0));
                assert_eq!(*call.arg7, -1);
                *call.arg7 = 0x1234;
                *second_seen.borrow_mut() = Some((call.arg5, call.arg6, call.arg8));
                99
            },
        );
        assert_eq!(result, 99);
        assert_eq!(
            first.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0046_EAF0,
                regs: regs(0xFFFF_8001, 2, 0xFFFF_FFFF, 0x33, 0x44, 0x55),
                stack: [0; 3],
            }
        );
        assert_eq!(second_seen.borrow().unwrap(), (0, 0, 0));
    }

    #[test]
    fn upgrade14_4c6620_zeroes_265512_and_copies_1577_dwords() {
        let mut dest = vec![0xAAu8; SUB_4C6620_CLEAR_BYTES];
        let src: Vec<u8> = (0..SUB_4C6620_COPY_WORDS * 4)
            .map(|index| (index % 251) as u8)
            .collect();
        let result = sub_4c6620_upgrade(0x1357, 0, &mut dest, &src);
        assert_eq!(result, 0x0078_2ED8);
        assert_eq!(&dest[..SUB_4C6620_COPY_WORDS * 4], src.as_slice());
        assert!(dest[SUB_4C6620_COPY_WORDS * 4..].iter().all(|&b| b == 0));
        let before = dest.clone();
        assert_eq!(sub_4c6620_upgrade(0x1357, 1, &mut dest, &src), 0x1357);
        assert_eq!(dest, before);
        assert_eq!(SUB_4C6620_DEST_ADDRESS, 0x0074_21B0);
        assert_eq!(
            SUB_4C6620_DEST_ADDRESS + SUB_4C6620_CLEAR_BYTES as u32,
            0x0078_2ED8
        );
    }

    #[test]
    fn upgrade14_42e510_loop_starts_at_zero_after_54aff0_preserves_edx() {
        let input = regs(0x1111, 0x2222, 0xDEAD, 0x4444, 0x5555, 0x6666);
        let ticks = RefCell::new(Vec::new());
        let middle_calls = Cell::new(0u32);
        let alt_calls = Cell::new(0u32);
        let extra_calls = Cell::new(0u32);
        let seen_alt = RefCell::new(None);
        let result = sub_42e510_upgrade(
            input,
            true,
            |i| ticks.borrow_mut().push(i),
            || middle_calls.set(middle_calls.get() + 1),
            |call_regs| {
                alt_calls.set(alt_calls.get() + 1);
                *seen_alt.borrow_mut() = Some(call_regs);
                call_regs
            },
            || extra_calls.set(extra_calls.get() + 1),
            || 77,
        );
        assert_eq!(result, 77);
        assert_eq!(seen_alt.borrow().unwrap().edx, 0);
        assert_eq!(middle_calls.get(), 1);
        assert_eq!(alt_calls.get(), 1);
        assert_eq!(extra_calls.get(), 1);
        let ticks = ticks.borrow();
        assert_eq!(ticks.len(), 121);
        assert_eq!(ticks[0], 0);
        assert_eq!(ticks[1], 0);
        assert_eq!(ticks[2], 1);
        assert_eq!(ticks[120], 119);

        let ticks = RefCell::new(Vec::new());
        let extra_calls = Cell::new(0u32);
        let result = sub_42e510_upgrade(
            input,
            false,
            |i| ticks.borrow_mut().push(i),
            || {},
            |call_regs| RetailBridgeRegs {
                edx: 118,
                ..call_regs
            },
            || extra_calls.set(extra_calls.get() + 1),
            || 88,
        );
        assert_eq!(result, 88);
        assert_eq!(extra_calls.get(), 0);
        assert_eq!(*ticks.borrow(), vec![0, 118, 119]);
    }

    #[test]
    fn upgrade14_47a020_twenty_byte_packet_leaves_six_reserved_bytes() {
        let input = regs(0xAAAA, 0xCC, 0xDD, 0xEE, 0x55, 0x66);
        let reserved = [0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7];
        let values = [0x1122_3344, 0x5566_7788, 0x99AA_BBCC];
        let seen = RefCell::new(None);
        let result = sub_47a020_upgrade(input, reserved, 0x7E, values, |message| {
            *seen.borrow_mut() = Some(message);
            33
        });
        assert_eq!(result, 33);
        let message = seen.borrow().unwrap();
        assert_eq!(message.service, 0);
        assert_eq!(message.ecx, 0xCC);
        assert_eq!(message.length, 0x14);
        let mut expected = [0u8; 20];
        expected[0] = 12;
        expected[1] = 0x7E;
        expected[2..4].copy_from_slice(&reserved[..2]);
        expected[4..8].copy_from_slice(&values[0].to_le_bytes());
        expected[8..12].copy_from_slice(&values[1].to_le_bytes());
        expected[12..16].copy_from_slice(&values[2].to_le_bytes());
        expected[16..20].copy_from_slice(&reserved[2..]);
        assert_eq!(message.payload, expected);
        assert_eq!(&expected[2..4], &[0xA2, 0xA3]);
        assert_eq!(&expected[16..20], &[0xA4, 0xA5, 0xA6, 0xA7]);
    }

    #[test]
    fn upgrade14_430410_clears_both_gates_and_returns_one_on_release() {
        let input = regs(0x1357, 0xEC, 0xED, 0xEB, 0xE5, 0xE6);
        let mut first = 0u32;
        let mut second = 0u32;
        assert_eq!(
            sub_430410_upgrade(
                input,
                &mut first,
                &mut second,
                |_| panic!("empty first must not call"),
                |_| panic!("empty second must not call")
            ),
            0x1357
        );

        let mut first = 0x55u32;
        let mut second = 0u32;
        let seen = RefCell::new(None);
        let result = sub_430410_upgrade(
            input,
            &mut first,
            &mut second,
            |call| {
                *seen.borrow_mut() = Some(call);
                regs(1, 0, 0x55, 0xEB, 0xE5, 0xE6)
            },
            |_| panic!("empty second must not call"),
        );
        assert_eq!(result, 1);
        assert_eq!(first, 0);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x004E_FE50,
                regs: regs(0x55, 0, 0x55, 0xEB, 0xE5, 0xE6),
                stack: [0; 3],
            }
        );

        let mut first = 0u32;
        let mut second = 0x66u32;
        let seen = RefCell::new(None);
        let result = sub_430410_upgrade(
            input,
            &mut first,
            &mut second,
            |_| panic!("empty first must not call"),
            |call| {
                *seen.borrow_mut() = Some(call);
                regs(1, 0xEC, 0, 0xEB, 0, 0xE6)
            },
        );
        assert_eq!(result, 1);
        assert_eq!(second, 0);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0054_5B30,
                regs: regs(0x66, 0xEC, 0, 0x66, 0, 0xE6),
                stack: [0; 3],
            }
        );

        let mut first = 3u32;
        let mut second = 4u32;
        let seen_first = RefCell::new(None);
        let seen_second = RefCell::new(None);
        let result = sub_430410_upgrade(
            input,
            &mut first,
            &mut second,
            |call| {
                *seen_first.borrow_mut() = Some(call);
                regs(1, 0, 3, 0xEB, 0xE5, 0xE6)
            },
            |call| {
                *seen_second.borrow_mut() = Some(call);
                regs(1, 0, 3, 0xEB, 0, 0xE6)
            },
        );
        assert_eq!(result, 1);
        assert_eq!((first, second), (0, 0));
        assert_eq!(seen_first.borrow().unwrap().regs.eax, 3);
        assert_eq!(
            seen_second.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0054_5B30,
                regs: regs(4, 0, 3, 4, 0, 0xE6),
                stack: [0; 3],
            }
        );

        // The replacement written to the first gate is the ECX returned by
        // 0x4EFE50, not a caller-chosen constant.
        let mut first = 7u32;
        let mut second = 0u32;
        sub_430410_upgrade(
            input,
            &mut first,
            &mut second,
            |_| regs(1, 0x99, 7, 0xEB, 0xE5, 0xE6),
            |_| panic!("empty second must not call"),
        );
        assert_eq!(first, 0x99);
    }

    #[test]
    fn upgrade14_48df60_uses_constant_4d5_and_seven_lookup_masks() {
        let labels = [
            SUB_48DF60_PRESET_BUTTON,
            SUB_48DF60_MENU_TITLE,
            SUB_48DF60_MIRROR_BUTTON,
            SUB_48DF60_OPPONENT_LIST,
            SUB_48DF60_COP_RADAR_LIST,
            SUB_48DF60_SPLITTIME_BUTTON,
            SUB_48DF60_DAMAGE_LIST,
        ];
        let mut nodes = [Upgrade14UiNode {
            flags_8: 0xFF,
            field_58: 0,
        }; 7];
        let lookups = RefCell::new(Vec::new());
        let code = Cell::new(0u32);
        let result = sub_48df60_upgrade(
            1,
            0xA2,
            &mut nodes,
            |a2, label| {
                assert_eq!(a2, 0xA2);
                lookups.borrow_mut().push(label);
                labels.iter().position(|&entry| entry == label)
            },
            |argument| {
                code.set(argument);
                0x4242
            },
        );
        assert_eq!(result, Some(6));
        assert_eq!(code.get(), 0x4D5);
        assert_eq!(*lookups.borrow(), labels);
        assert_eq!(nodes[0].flags_8, 0x7F);
        assert_eq!(nodes[1].flags_8, 0xFF);
        assert_eq!(nodes[1].field_58, 0x4242);
        assert_eq!(nodes[2].flags_8, 0x7F);
        assert_eq!(nodes[3].flags_8, 0x7E);
        assert_eq!(nodes[4].flags_8, 0xFE);
        assert_eq!(nodes[5].flags_8, 0xFE);
        assert_eq!(nodes[6].flags_8, 0xFE);

        let mut nodes = [Upgrade14UiNode {
            flags_8: 0xFF,
            field_58: 0,
        }; 7];
        let lookups = RefCell::new(Vec::new());
        let result = sub_48df60_upgrade(
            2,
            0xA2,
            &mut nodes,
            |_, label| {
                lookups.borrow_mut().push(label);
                labels.iter().position(|&entry| entry == label)
            },
            |_| panic!("a1==2 must not call 0x530080"),
        );
        assert_eq!(result, Some(6));
        assert_eq!(
            *lookups.borrow(),
            vec![
                SUB_48DF60_PRESET_BUTTON,
                SUB_48DF60_MIRROR_BUTTON,
                SUB_48DF60_OPPONENT_LIST,
                SUB_48DF60_COP_RADAR_LIST,
                SUB_48DF60_SPLITTIME_BUTTON,
                SUB_48DF60_DAMAGE_LIST
            ]
        );
        assert_eq!(nodes[1].field_58, 0);
        assert_eq!(nodes[1].flags_8, 0xFF);

        let mut nodes = [Upgrade14UiNode {
            flags_8: 0xFF,
            field_58: 0,
        }; 7];
        let result = sub_48df60_upgrade(1, 0xA2, &mut nodes, |_, _| None, |_| 1);
        assert_eq!(result, None);
    }

    #[test]
    fn upgrade14_492f30_clears_twenty_entries_and_writes_returned_ecx() {
        let input = regs(0x1111, 0x22, 0x33, 0x44, 0x55, 0xABCD);
        let mut state = Upgrade14MenuReset {
            dword_729430: 0xFFFF_FFFF,
            dword_7293a0: [0xFFFF_FFFF; 20],
            dword_729398: 99,
            dword_72939c: 1,
            dword_8ada84: 2,
        };
        let seen = RefCell::new(None);
        let result = sub_492f30_upgrade(input, &mut state, |call| {
            *seen.borrow_mut() = Some(call);
            (77, 5)
        });
        assert_eq!(result, 77);
        assert_eq!(state.dword_729430, 0);
        assert_eq!(state.dword_7293a0, [0; 20]);
        assert_eq!(state.dword_729398, 5);
        assert_eq!(state.dword_72939c, 0x0068_C870);
        assert_eq!(state.dword_8ada84, 5);
        assert_eq!(
            seen.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0049_20F0,
                regs: regs(0x0068_C870, 1, 0x0068_C870, 0x44, 0x55, 0),
                stack: [0; 3],
            }
        );
    }

    #[test]
    fn upgrade14_441c40_and_441ca0_run_the_full_three_call_post_format_pipeline() {
        let mut counter = 7i32;
        let calls = RefCell::new(Vec::new());
        let ca10_args = Cell::new((0u32, 0u32));
        let result = sub_441c40_upgrade(
            1,
            2,
            &mut counter,
            |eax, ecx| {
                ca10_args.set((eax, ecx));
                calls.borrow_mut().push("ca10");
            },
            |text| {
                assert_eq!(text, "c:\\01\\0009.tga");
                calls.borrow_mut().push("cdf0");
            },
            || {
                calls.borrow_mut().push("ca30");
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(counter, 8);
        assert_eq!(ca10_args.get(), ("c:\\01\\0009.tga".len() as u32, 8));
        assert_eq!(*calls.borrow(), vec!["ca10", "cdf0", "ca30"]);
        assert_eq!(SUB_441C40_FORMAT, "c:\\%02d\\%04d.tga");

        let mut counter = 123i32;
        let calls = RefCell::new(Vec::new());
        let ca10_args = Cell::new((0u32, 0u32));
        let result = sub_441ca0_upgrade(
            3,
            0,
            &mut counter,
            |eax, ecx| {
                ca10_args.set((eax, ecx));
                calls.borrow_mut().push("ca10");
            },
            |text| {
                assert_eq!(text, "c:\\T03\\0123.tga");
                calls.borrow_mut().push("cdf0");
            },
            || {
                calls.borrow_mut().push("ca30");
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!(counter, 124);
        assert_eq!(ca10_args.get(), ("c:\\T03\\0123.tga".len() as u32, 124));
        assert_eq!(*calls.borrow(), vec!["ca10", "cdf0", "ca30"]);
        assert_eq!(SUB_441CA0_FORMAT, "c:\\T%02d\\%04d.tga");
    }

    #[test]
    fn upgrade14_4b70e0_low16_request_and_two_stage_buffer_handoff() {
        let input = regs(0x1111, 0x2222, 0x3333, 0x4444, 0x51, 0x52);
        let first_seen = RefCell::new(None);
        let second_seen = RefCell::new(None);
        let result = sub_4b70e0_upgrade(
            input,
            0x1234_ABCD,
            0xCAFE_BABE,
            |call| {
                assert_eq!((call.eax, call.ebx), (0, 0));
                assert_eq!((call.esi, call.edi), (0x51, 0x52));
                assert_eq!(*call.v4, 0xABCD);
                assert_eq!(call.buffer[42], 0xCAFE_BABE);
                call.buffer[0] = 11;
                call.buffer[1] = 22;
                call.buffer[2] = 33;
                call.buffer[40] = 44;
                *call.v4 = 0x99;
                *first_seen.borrow_mut() = Some((*call.v4, call.buffer[2]));
                regs(0x9999, 0x7777, 0x8888, 0x6666, 0x55, 0x66)
            },
            |after, v3| {
                assert_eq!(after, regs(0x9999, 0x7777, 0x8888, 0x6666, 0x55, 0x66));
                assert_eq!(v3[0], 33);
                assert_eq!(v3[40], 0xCAFE_BABE);
                assert_eq!(v3[40], 0xCAFE_BABE);
                *second_seen.borrow_mut() = Some((v3[0], v3[40]));
                0x5A
            },
        );
        assert_eq!(result, 0x5A);
        assert_eq!(*first_seen.borrow(), Some((0x99, 33)));
        assert_eq!(*second_seen.borrow(), Some((33, 0xCAFE_BABE)));
    }

    #[test]
    fn upgrade14_4c03b0_takes_ecx_after_4c0290_and_gate_returns_entry_eax() {
        let input = regs(0x1357_2468, 0x22, 0x33, 0x44, 0x55, 0x66);
        let mut state = Upgrade14State4c03b0::default();
        assert_eq!(
            sub_4c03b0_upgrade(
                input,
                -1,
                0,
                0x9999,
                &mut state,
                |_| panic!("closed index must not call 4C0290"),
                |_| panic!("closed index must not call 519300"),
                || panic!("closed index must not call 4C0410")
            ),
            0x1357_2468
        );
        assert_eq!(state, Upgrade14State4c03b0::default());
        assert_eq!(
            sub_4c03b0_upgrade(
                input,
                0,
                1,
                0x9999,
                &mut state,
                |_| panic!("mode gate must not call 4C0290"),
                |_| panic!("mode gate must not call 519300"),
                || panic!("mode gate must not call 4C0410")
            ),
            0x1357_2468
        );
        assert_eq!(state, Upgrade14State4c03b0::default());

        let seen_290 = RefCell::new(None);
        let seen_300 = RefCell::new(None);
        let result = sub_4c03b0_upgrade(
            input,
            3,
            0,
            0x0053_B94,
            &mut state,
            |call| {
                *seen_290.borrow_mut() = Some(call);
                Upgrade14EaxEcx {
                    eax: 0x1234,
                    ecx: 0x5678,
                }
            },
            |call| {
                *seen_300.borrow_mut() = Some(call);
                0
            },
            || 77,
        );
        assert_eq!(result, 77);
        assert_eq!(
            state,
            Upgrade14State4c03b0 {
                dword_741cc8: 0x1234,
                dword_741ccc: 0x5678,
                dword_741cd0: 0x5678,
                dword_741d68: 1,
            }
        );
        assert_eq!(
            seen_290.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x004C_0290,
                regs: regs(0x1357_2468, 0, 0x33, 0x44, 0x55, 0x66),
                stack: [0; 3],
            }
        );
        assert_eq!(
            seen_300.borrow().unwrap(),
            RetailBridgeCall {
                target_slot: 0x0051_9300,
                regs: regs(0x0053_B94, 10, 0x004C_1570, 0x1234, 0x0053_B94, 0x66),
                stack: [0; 3],
            }
        );
    }
}
