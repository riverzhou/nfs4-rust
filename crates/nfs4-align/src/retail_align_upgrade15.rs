//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade15.md`.
//!
//! Only rows whose retail address is at least `0x004D0000` are covered here.
//! Each model was re-derived from the Hex-Rays output in
//! `re/decompiled/all/*.c` together with the instruction stream of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The earlier partial rows
//! stopped at the arithmetic visible in the C output; these models also pin
//! the register-only arguments, stack arguments, the real `EAX` return value,
//! external callback targets, object offsets and state transitions.

#![allow(dead_code)]

/// Snapshot of the four integer registers used as arguments by the small
/// wrappers below.  The order mirrors the `__usercall` conventions:
/// `eax` is the first argument, then `edx`, `ecx` and `ebx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upgrade15Regs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

// ---------------------------------------------------------------------------
// 0x004F85C0 / 0x004F85E0 -- OutputDebugStringA wrappers
// ---------------------------------------------------------------------------

/// Static buffer passed by `sub_4F85C0` (`push 0x59A9E3` at 0x004F85C5).
/// Bytes read from the retail image: 75 bytes including the CR/LF pair.
pub const SUB_4F85C0_TEXT_ADDR: u32 = 0x0059_A9E3;
pub const SUB_4F85C0_TEXT: &str =
    "You have called a function that does not exist within the DLL you loaded.\r\n";
/// IAT slot used by `call dword ptr cs:[0x58F5E8]` (OutputDebugStringA).
pub const SUB_4F85C0_IAT: u32 = 0x0058_F5E8;

/// Static buffer passed by `sub_4F85E0` (`push 0x59AA2F` at 0x004F85E5).
/// Bytes read from the retail image: 66 bytes including the CR/LF pair.
pub const SUB_4F85E0_TEXT_ADDR: u32 = 0x0059_AA2F;
pub const SUB_4F85E0_TEXT: &str =
    "You have called a function that in a DLL that has been unloaded.\r\n";

/// `sub_4F85C0`: `OutputDebugStringA(&OutputString)`.
///
/// Disassembly 0x004F85C0..0x004F85D4: `push ecx; push edx; push 0x59A9E3;
/// call dword ptr cs:[0x58F5E8]; pop edx; pop ecx; ret`.  The wrapper has no
/// arguments of its own; the single stack argument is the static buffer
/// address 0x59A9E3.  ECX and EDX are saved and restored, so the caller sees
/// them unchanged.  The function is `void`.
pub fn sub_4f85c0_upgrade(edx: u32, ecx: u32, output_debug: impl FnOnce(u32)) -> (u32, u32) {
    output_debug(SUB_4F85C0_TEXT_ADDR);
    (edx, ecx)
}

/// `sub_4F85E0`: `OutputDebugStringA(&"You have called ... unloaded.\r\n")`.
///
/// Disassembly 0x004F85E0..0x004F85F4 is the same sequence with the buffer
/// at 0x59AA2F.  The buffer is 66 bytes including the CR/LF terminator.
pub fn sub_4f85e0_upgrade(output_debug: impl FnOnce(u32)) {
    output_debug(SUB_4F85E0_TEXT_ADDR);
}

// ---------------------------------------------------------------------------
// 0x005187C0 / 0x005187E0 / 0x00518830 / 0x00518B10 -- query forwarders
// ---------------------------------------------------------------------------

/// `sub_5187C0`: `return sub_50FE20((int *)(a1 + 4), a2)`.
///
/// Disassembly 0x005187C0..0x005187D7: EAX is stored, `add eax,4` forms the
/// first argument, ECX (a2) is never rewritten, and the callee return value
/// stays in EAX.  EDX/EBX/ESI/EDI are untouched.  The first callee argument
/// is a pointer, not the dword stored at a1+4.
pub fn sub_5187c0_upgrade(
    a1: u32,
    a2_ecx: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(Upgrade15Regs) -> i32,
) -> i32 {
    call(Upgrade15Regs {
        eax: a1.wrapping_add(4),
        edx,
        ecx: a2_ecx,
        ebx,
    })
}

/// `sub_5187E0`: `return sub_50FF10(*(u32 *)(a1 + 4))`.
///
/// Disassembly 0x005187E0..0x005187F7: `mov eax,[a1+4]` is the only argument
/// moved; ECX/EDX/EBX are unchanged and the callee result is returned as is.
pub fn sub_5187e0_upgrade(
    a1: u32,
    read_u32: impl FnOnce(u32) -> u32,
    edx: u32,
    ecx: u32,
    ebx: u32,
    call: impl FnOnce(Upgrade15Regs) -> i32,
) -> i32 {
    let eax = read_u32(a1.wrapping_add(4));
    call(Upgrade15Regs { eax, edx, ecx, ebx })
}

/// `sub_518830`: `return sub_510400(*(u32 *)(a1 + 4), a2)`.
///
/// Disassembly 0x00518830..0x00518847: `mov eax,[a1+4]` feeds EAX while ECX
/// still carries a2 into `sub_510400`.  EDX/EBX are not rewritten.
pub fn sub_518830_upgrade(
    a1: u32,
    a2_ecx: u32,
    read_u32: impl FnOnce(u32) -> u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(Upgrade15Regs) -> i32,
) -> i32 {
    let eax = read_u32(a1.wrapping_add(4));
    call(Upgrade15Regs {
        eax,
        edx,
        ecx: a2_ecx,
        ebx,
    })
}

/// Global function pointer called by `sub_518B10` (`call dword ptr [0x82608C]`).
pub const SUB_518B10_FN_PTR: u32 = 0x0082_608C;

/// `sub_518B10`: `return dword_82608C(a1)`.
///
/// Disassembly 0x00518B10..0x00518B26: `push ecx; push edx`, then the call
/// through the absolute pointer 0x82608C.  EAX still holds a1 and ECX/EDX
/// still hold their entry values for the callee; after the call the wrapper
/// returns the callee EAX and restores EDX/ECX.  There are no stack arguments.
pub fn sub_518b10_upgrade(regs: Upgrade15Regs, call: impl FnOnce(Upgrade15Regs) -> i32) -> i32 {
    call(regs)
}

// ---------------------------------------------------------------------------
// 0x0052A1C0 / 0x0052A200 -- racer timestamp pair
// ---------------------------------------------------------------------------

/// The two dwords written by `sub_52A1C0` at offsets +208 (0xD0) and +212
/// (0xD4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimestampSlot {
    pub at_208: u32,
    pub at_212: u32,
}

/// `sub_52A1C0`: `*(u32 *)(a1 + 208) = sub_556150(); *(u32 *)(a1 + 212) = 0; return a2`.
///
/// Disassembly 0x0052A1C0..0x0052A1F6: the current value of EDX is spilled at
/// [ebp-8] before the clock call, the writes use offsets 0xD0/0xD4, and the
/// saved EDX is loaded into EAX at 0x0052A1E7 and returned.  Therefore the
/// return value is the EDX argument, not the timestamp and not zero; the
/// increment of the stack temporary at 0x0052A1F0 does not affect the return.
pub fn sub_52a1c0_upgrade(now: u32, a2: u32, slot: &mut TimestampSlot) -> u32 {
    slot.at_208 = now;
    slot.at_212 = 0;
    a2
}

/// `sub_52A200`: `return sub_556150() - *(u32 *)(a1 + 208)`.
///
/// Disassembly 0x0052A200..0x0052A22C: the clock call happens first, then
/// `mov ecx,[edx+0xD0]; sub ecx,eax` and the 32-bit difference is returned.
pub fn sub_52a200_upgrade(
    a1: u32,
    now: impl FnOnce() -> u32,
    read_u32: impl FnOnce(u32) -> u32,
) -> u32 {
    let current = now();
    let saved = read_u32(a1.wrapping_add(208));
    current.wrapping_sub(saved)
}

// ---------------------------------------------------------------------------
// 0x00589810 -- thunk to the global 0x5C61F3
// ---------------------------------------------------------------------------

pub const SUB_589810_FN_PTR: u32 = 0x005C_61F3;

/// `sub_589810`: `return off_5C61F3(this)`.
///
/// The whole body is `call dword ptr [0x5C61F3]; ret`.  No register is
/// rewritten and no stack cache is set up, so EAX/EDX/ECX/EBX arrive at the
/// callee exactly as they arrived at the thunk; ECX is the `this` argument.
pub fn sub_589810_upgrade(regs: Upgrade15Regs, call: impl FnOnce(Upgrade15Regs) -> i32) -> i32 {
    call(regs)
}

// ---------------------------------------------------------------------------
// 0x00511710 -- boot step preserving the live ECX
// ---------------------------------------------------------------------------

/// `sub_511710`: `sub_46CF40(); return sub_510A10(v0)` with `v0` = live ECX.
///
/// Disassembly 0x00511710..0x0051171E: `call 0x46CF40; call 0x510A10; ret`.
/// There is no ECX setup, spill or reload between the two calls, so the
/// second callee's `this` is whatever ECX is left after the first call.  The
/// decompiled `v0 // ecx` is that live register, not a local variable.  The C
/// return type is `__int16`, so callers observe the low 16 bits of EAX.
pub fn sub_511710_upgrade(
    ecx: u32,
    first: impl FnOnce(u32) -> u32,
    second: impl FnOnce(u32) -> i16,
) -> i16 {
    let live_ecx = first(ecx);
    second(live_ecx)
}

// ---------------------------------------------------------------------------
// 0x0052C3C0 -- bounded lookup loop
// ---------------------------------------------------------------------------

/// Exact register/stack argument tuple for `sub_4A5A30` in `sub_52C3C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookupArgs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack5: u32,
    pub stack6: u32,
}

/// `sub_52C3C0`: count `i` while `i < dword_741404[0]` and
/// `sub_4A5A30(0, i, 0, 0, 32, 2) != NULL`.
///
/// Disassembly 0x0052C3C0..0x0052C404: the limit comparison is signed
/// (`jge`), EAX=0, EDX=i, ECX=0, EBX=0, the first stack argument (`push 0x20`)
/// is 32 and the second (`push 2`) is 2.  The loop returns the first `i` for
/// which the lookup returns zero, or the limit when all lookups hit.
pub fn sub_52c3c0_upgrade(limit: i32, mut lookup: impl FnMut(LookupArgs) -> bool) -> i32 {
    let mut i: i32 = 0;
    while i < limit {
        let args = LookupArgs {
            eax: 0,
            edx: i as u32,
            ecx: 0,
            ebx: 0,
            stack5: 32,
            stack6: 2,
        };
        if !lookup(args) {
            break;
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x005360A0 -- audio state route
// ---------------------------------------------------------------------------

pub const SUB_5360A0_BEC: u32 = 0x005C_2EBC;
pub const SUB_5360A0_EDC: u32 = 0x005C_2EDC;
pub const SUB_5360A0_F1C: u32 = 0x005C_2F1C;
pub const SUB_5360A0_EFC: u32 = 0x005C_2EFC;
pub const SUB_5360A0_SECOND_FN_PTR: u32 = 0x009E_7FEC;

/// `sub_5360A0`: route through `dword_8287C0 & 1`.
///
/// Disassembly 0x005360A0..0x00536106:
/// * bit 0 clear: load EAX=BEC, EDX=EDC, ECX=F1C, EBX=EFC and call
///   `sub_454E60`; its EAX is returned directly.
/// * bit 0 set: call `sub_469170(0x2BF, 2)`, then call the pointer at
///   `0x9E7FEC` with four cdecl stack arguments pushed in the order F1C, EFC,
///   EDC, BEC (therefore read in order BEC, EDC, EFC, F1C), then call
///   `sub_469170(0x2BF, 0)` and return that last EAX.
///
/// The C declaration is `__int16`: the low word is the observable return,
/// while the body itself passes the full EAX of the last call through.
pub fn sub_5360a0_upgrade(
    flags_8287c0: u32,
    mut call_469170: impl FnMut(u32, u32) -> i32,
    mut call_454e60: impl FnMut(Upgrade15Regs) -> i32,
    mut call_9e7fec: impl FnMut([u32; 4]) -> i32,
) -> i32 {
    if flags_8287c0 & 1 == 0 {
        call_454e60(Upgrade15Regs {
            eax: SUB_5360A0_BEC,
            edx: SUB_5360A0_EDC,
            ecx: SUB_5360A0_F1C,
            ebx: SUB_5360A0_EFC,
        })
    } else {
        call_469170(0x2BF, 2);
        call_9e7fec([
            SUB_5360A0_BEC,
            SUB_5360A0_EDC,
            SUB_5360A0_EFC,
            SUB_5360A0_F1C,
        ]);
        call_469170(0x2BF, 0)
    }
}

// ---------------------------------------------------------------------------
// 0x004F22B0 / 0x004F2320 -- pause/resume gates
// ---------------------------------------------------------------------------

/// Globals read by the pause (`sub_4F22B0`) and resume (`sub_4F2320`) gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PauseGate {
    pub word_82650c: u16,
    pub word_82650e: u16,
    pub dword_8244d4: u32,
    pub dword_826518: u32,
    pub dword_82651c: u32,
    pub dword_823e00: u32,
}

pub const SUB_4F22B0_TABLE_BASE: u32 = 0x0082_3E1C;
pub const SUB_4F22B0_NOTIFY_OBJECT: u32 = 0x0082_3D48;
pub const SUB_4F22B0_TABLE_STRIDE_BYTES: u32 = 44;

/// Shared body of `sub_4F22B0` (pause) and `sub_4F2320` (resume).
///
/// Disassembly shows the identical gate:
/// `word_82650C != 0 && word_82650E == 0 && dword_8244D4 == want &&
/// dword_826518 == 3`.  Only when `dword_82651C != 2` does it call
/// `sub_4F2830(dword_823E00)` and inspect `dword_823E1C[11 * index]`
/// (address `0x823E1C + 44 * index`).  A nonzero entry invokes the notify
/// helper with EAX=0x823D48; the helper's return value is ignored and the
/// flag is written unconditionally inside the gate.  `sub_4F22B0` calls
/// `sub_5571C0` leaving EDX = index; `sub_4F2320` calls `sub_5571B0` after
/// explicitly `xor edx,edx`.
fn pause_resume_gate(
    gate: &mut PauseGate,
    want_paused: u32,
    lookup_index: impl FnOnce(u32) -> i32,
    table_entry: impl FnOnce(u32) -> u32,
    notify: impl FnOnce(u32, u32),
) -> bool {
    if gate.word_82650c == 0
        || gate.word_82650e != 0
        || gate.dword_8244d4 != want_paused
        || gate.dword_826518 != 3
    {
        return false;
    }
    if gate.dword_82651c != 2 {
        let index = lookup_index(gate.dword_823e00);
        let byte_offset = (index.wrapping_mul(11)).wrapping_mul(4) as u32;
        let entry_addr = SUB_4F22B0_TABLE_BASE.wrapping_add(byte_offset);
        if table_entry(entry_addr) != 0 {
            let notify_edx = if want_paused == 0 { index as u32 } else { 0 };
            notify(SUB_4F22B0_NOTIFY_OBJECT, notify_edx);
        }
    }
    gate.dword_8244d4 = if want_paused == 0 { 1 } else { 0 };
    true
}

/// `sub_4F22B0`: pause gate (`dword_8244D4 == 0`, then set to 1).
pub fn sub_4f22b0_upgrade(
    gate: &mut PauseGate,
    lookup_index: impl FnOnce(u32) -> i32,
    table_entry: impl FnOnce(u32) -> u32,
    notify: impl FnOnce(u32, u32),
) -> bool {
    pause_resume_gate(gate, 0, lookup_index, table_entry, notify)
}

/// `sub_4F2320`: resume gate (`dword_8244D4 != 0`, then clear to 0).
pub fn sub_4f2320_upgrade(
    gate: &mut PauseGate,
    lookup_index: impl FnOnce(u32) -> i32,
    table_entry: impl FnOnce(u32) -> u32,
    notify: impl FnOnce(u32, u32),
) -> bool {
    pause_resume_gate(gate, 1, lookup_index, table_entry, notify)
}

// ---------------------------------------------------------------------------
// 0x00566980 -- directory check with create fallback
// ---------------------------------------------------------------------------

/// `sub_566980`: `r = sub_566940(a1); if (r == 0) return sub_566970(a1); return r`.
///
/// Disassembly 0x00566980..0x00566994 saves a1 in EBX before the first call
/// (EBX is the non-volatile register the callee must preserve) and reloads
/// EBX into EAX for the fallback.  A nonzero first result is returned
/// unchanged (not normalised to 1); the fallback receives the same a1.
pub fn sub_566980_upgrade(
    a1: u32,
    exists: impl FnOnce(u32) -> i32,
    create: impl FnOnce(u32) -> i32,
) -> i32 {
    let result = exists(a1);
    if result != 0 {
        result
    } else {
        create(a1)
    }
}

// ---------------------------------------------------------------------------
// 0x0052DB10 / 0x0052E340 / 0x0052E3E0 / 0x0052E420 / 0x0052E380
// -- validated stream field getters
// ---------------------------------------------------------------------------

/// Magic checked by `sub_52C700` at `*(*(u32 *)a1)` (`"STRM"` little endian).
pub const STREAM_MAGIC: u32 = 0x4D52_5453;

/// Out-parameters of `sub_52C700`: EBX=&v3 receives the original a1 (context),
/// EDX=&v2 receives `*(u32 *)a1` (block).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamPointers {
    pub block: u32,
    pub context: u32,
}

pub const SUB_52DB10_ERROR_ADDR: u32 = 0x0059_F47C;
pub const SUB_52DB10_ERROR_TEXT: &str = "STREAM_tapnum - invalid stream handle\n";
pub const SUB_52E340_ERROR_ADDR: u32 = 0x0059_F62C;
pub const SUB_52E340_ERROR_TEXT: &str = "STREAM_state - invalid stream handle\n";
pub const SUB_52E3E0_ERROR_ADDR: u32 = 0x0059_F680;
pub const SUB_52E3E0_ERROR_TEXT: &str = "STREAM_buffersize - invalid stream handle\n";
pub const SUB_52E420_ERROR_ADDR: u32 = 0x0059_F6AB;
pub const SUB_52E420_ERROR_TEXT: &str = "STREAM_bufferusage - invalid stream handle\n";
pub const SUB_52E380_ERROR_ADDR: u32 = 0x0059_F652;
pub const SUB_52E380_ERROR_TEXT: &str = "STREAM_isendofstream - invalid stream handle\n";

/// `sub_52C700` replayed exactly: null fails, `*(u32 *)a1` must be non-null
/// and begin with the magic 0x4D525453; the two out-parameters are the block
/// pointer and the original context pointer.
fn stream_validate(a1: u32, read_u32: &impl Fn(u32) -> u32) -> Option<StreamPointers> {
    if a1 == 0 {
        return None;
    }
    let block = read_u32(a1);
    if read_u32(block) != STREAM_MAGIC {
        return None;
    }
    Some(StreamPointers { block, context: a1 })
}

/// `sub_52DB10`: validated `return *(u32 *)(context + 4)`.
///
/// Disassembly 0x0052DB10..0x0052DB49: EDX=&v2, EBX=&v3 are passed to
/// `sub_52C700`; on success EAX is loaded from `[v3+4]` (the original a1),
/// on failure it pushes 0x59F47C to `sub_4010E0` and returns 0.
pub fn sub_52db10_upgrade(a1: u32, read_u32: impl Fn(u32) -> u32, report: impl FnOnce(u32)) -> u32 {
    match stream_validate(a1, &read_u32) {
        Some(pointers) => read_u32(pointers.context.wrapping_add(4)),
        None => {
            report(SUB_52DB10_ERROR_ADDR);
            0
        }
    }
}

/// `sub_52E340`: validated `return *(u32 *)(block + 40)`.
pub fn sub_52e340_upgrade(a1: u32, read_u32: impl Fn(u32) -> u32, report: impl FnOnce(u32)) -> u32 {
    match stream_validate(a1, &read_u32) {
        Some(pointers) => read_u32(pointers.block.wrapping_add(40)),
        None => {
            report(SUB_52E340_ERROR_ADDR);
            0
        }
    }
}

/// `sub_52E3E0`: validated `return *(u32 *)(block + 36) - *(u32 *)(block + 32)`.
pub fn sub_52e3e0_upgrade(a1: u32, read_u32: impl Fn(u32) -> u32, report: impl FnOnce(u32)) -> u32 {
    match stream_validate(a1, &read_u32) {
        Some(pointers) => read_u32(pointers.block.wrapping_add(36))
            .wrapping_sub(read_u32(pointers.block.wrapping_add(32))),
        None => {
            report(SUB_52E3E0_ERROR_ADDR);
            0
        }
    }
}

/// `sub_52E420`: validated `return *(u32 *)(block + 60)`.
pub fn sub_52e420_upgrade(a1: u32, read_u32: impl Fn(u32) -> u32, report: impl FnOnce(u32)) -> u32 {
    match stream_validate(a1, &read_u32) {
        Some(pointers) => read_u32(pointers.block.wrapping_add(60)),
        None => {
            report(SUB_52E420_ERROR_ADDR);
            0
        }
    }
}

/// `sub_52E380`: validated `block+40 == 0 && context+8 == 0`.
///
/// Disassembly 0x0052E380..0x0052E3D4: the invalid-handle path pushes
/// 0x59F652 to `sub_4010E0` and falls through to `xor eax,eax`.  On a valid
/// handle a nonzero `block+40` jumps to the same `false`, otherwise EAX is
/// `context+8 == 0` (1 when zero).
pub fn sub_52e380_upgrade(
    a1: u32,
    read_u32: impl Fn(u32) -> u32,
    report: impl FnOnce(u32),
) -> bool {
    match stream_validate(a1, &read_u32) {
        Some(pointers) => {
            if read_u32(pointers.block.wrapping_add(40)) != 0 {
                false
            } else {
                read_u32(pointers.context.wrapping_add(8)) == 0
            }
        }
        None => {
            report(SUB_52E380_ERROR_ADDR);
            false
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00542AB0 -- gated signed scale
// ---------------------------------------------------------------------------

pub const SUB_542AB0_GATE_ADDR: u32 = 0x0085_3B5C;
pub const SUB_542AB0_STORE_ADDR: u32 = 0x008B_1BE4;

/// `sub_542AB0`: gate on `dword_853B5C & 1`, sample, then store the signed
/// truncating result.
///
/// Disassembly 0x00542AB0..0x00542AED: when bit 0 of dword_853B5C is set the
/// wrapper loads the whole dword into EAX, shifts it left twice and calls
/// `sub_54CE80` with that value (4 * dword_853B5C, wrapping) — the old
/// partial row did not model this argument.  It then computes
/// `200 * result` with 32-bit wrapping and applies the sign-fixup sequence
/// that is C signed division by 65536 truncated toward zero, storing EAX at
/// 0x8B1BE4.  With bit 0 clear neither the call nor the store happens.
pub fn sub_542ab0_upgrade(flags_853b5c: u32, sample: impl FnOnce(u32) -> i32) -> Option<i32> {
    if flags_853b5c & 1 == 0 {
        return None;
    }
    let value = sample(flags_853b5c.wrapping_mul(4));
    let product = value.wrapping_mul(200);
    let scaled = (i64::from(product) / 65536) as i32;
    Some(scaled)
}

// ---------------------------------------------------------------------------
// 0x004FB840 -- install the three stream callbacks
// ---------------------------------------------------------------------------

/// `sub_4FB840`: for non-null a1 write dword offsets 0x18/0x1C/0x24 with
/// 0x4FB960/0x4FB8E0/0x4FB880 and offset 0x20 with 0; return a1 regardless.
///
/// Disassembly 0x004FB840..0x004FB87A shows the store order 0x18, 0x1C, 0x24,
/// 0x20 (C's `result[6], [7], [9], [8]`), the null skip and that EAX holds
/// the input pointer when the function returns (zero in the null case).
pub fn sub_4fb840_upgrade(a1: u32, mut write_u32: impl FnMut(u32, u32)) -> u32 {
    if a1 != 0 {
        write_u32(a1.wrapping_add(0x18), 0x004F_B960);
        write_u32(a1.wrapping_add(0x1C), 0x004F_B8E0);
        write_u32(a1.wrapping_add(0x24), 0x004F_B880);
        write_u32(a1.wrapping_add(0x20), 0);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x004E8920 -- release array then branch on dword_81EB44
// ---------------------------------------------------------------------------

pub const SUB_4E8920_COUNT_ADDR: u32 = 0x0081_EB48;
pub const SUB_4E8920_FLAG_ADDR: u32 = 0x0081_EB44;
pub const SUB_4E8920_TABLE_ADDR: u32 = 0x0081_EB60;
pub const SUB_4E8920_MODE_GLOBAL_ADDR: u32 = 0x0082_1524;

/// `sub_4E8920`: release `dword_81EB60[i*8]` for i in 0..dword_81EB48, then
/// branch on `dword_81EB44`.
///
/// Disassembly 0x004E8920..0x004E897A: the loop loads EAX from
/// `0x81EB60 + i*8` before calling `sub_545B30` (the decompiled `this` is a
/// stale register name: ECX is never reloaded for the call).  When
/// dword_81EB44 is zero it returns `sub_545020();` otherwise it loads
/// `dword_821524` into EAX, calls `sub_551E40`, pushes 0 for the indirect
/// call through 0x9E7FE8, then returns `sub_469100()`'s value.
pub fn sub_4e8920_upgrade(
    count: i32,
    flag_81eb44: u32,
    read_u32: impl Fn(u32) -> u32,
    mut release: impl FnMut(u32),
    mut call_545020: impl FnMut() -> i32,
    mut call_551e40: impl FnMut(u32),
    mut call_9e7fe8: impl FnMut(u32),
    mut call_469100: impl FnMut() -> i32,
) -> i32 {
    let mut i: i32 = 0;
    while i < count {
        let slot = SUB_4E8920_TABLE_ADDR.wrapping_add((i as u32).wrapping_mul(8));
        release(read_u32(slot));
        i += 1;
    }
    if flag_81eb44 == 0 {
        return call_545020();
    }
    let mode_value = read_u32(SUB_4E8920_MODE_GLOBAL_ADDR);
    call_551e40(mode_value);
    call_9e7fe8(0);
    call_469100()
}

// ---------------------------------------------------------------------------
// 0x0052AD90 -- clear ten records with stride 232 bytes
// ---------------------------------------------------------------------------

pub const SUB_52AD90_BASE: u32 = 0x0089_81C4;
/// `dword_8981C4[58 * i]` with a dword index: the byte stride is 58 * 4 = 232.
pub const SUB_52AD90_STRIDE_BYTES: u32 = 58 * 4;

/// `sub_52AD90`: for i in 0..10, if `dword_8981C4[58*i] != 0` call
/// `sub_52ACF0(&dword_8981C4[58*i])`; the function's result is always 9.
///
/// Disassembly 0x0052AD90..0x0052ADE5 computes the address with the
/// `(8*i - i) * 4 + i` chain (58*i dwords) before shifting left by 3, then
/// adds 0x8981C4.  The old partial row's "58 字节" comment was wrong: the
/// observed stride is 232 bytes.
pub fn sub_52ad90_upgrade(read_u32: impl Fn(u32) -> u32, mut update: impl FnMut(u32)) -> i32 {
    let mut result = 0i32;
    for i in 0..10u32 {
        let address = SUB_52AD90_BASE.wrapping_add(i.wrapping_mul(SUB_52AD90_STRIDE_BYTES));
        if read_u32(address) != 0 {
            update(address);
        }
        result = i as i32;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00510A10 -- timer field update with exact EAX/word return
// ---------------------------------------------------------------------------

/// Observed result of `sub_510A10`: EAX at `ret` plus the written globals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerStep {
    /// dword written at 0x828FD0 (return of `sub_503F00`).
    pub d0: u32,
    /// dword written at 0x828FD4 (`new_d4 - 100`, wrapping).
    pub d4: u32,
    /// dword written at 0x828FD8: `(d0 + 31) & 0xFFFFFFE0`.
    pub d8: u32,
    /// Low word of the returned EAX as declared by the C `__int16` type.
    pub ax: u16,
    /// Full EAX left behind by the instruction stream at `ret`.
    pub eax_after: u32,
}

/// `sub_510A10`: `d0 = sub_503F00(&d4, this); ...` and the field update.
///
/// Disassembly 0x00510A10..0x00510A4B:
/// * call `sub_503F00` with EAX=0x828FD4 and ECX=this; the callee updates
///   dword_828FD4 and returns d0 in EAX;
/// * t = d0 + 31 (wrapping) is stored at 0x828FD8, then AH is loaded from
///   that byte, masked with 0xE0 and written back, giving
///   d8 = t & 0xFFFFFFE0;
/// * dword_828FD4 = new_d4 - 100 (wrapping);
/// * EAX at `ret` = (t & 0xFFFF0000) | ((t & 0xE0) << 8) | (t & 0xFF), so the
///   `__int16` return word is `((t & 0xE0) << 8) | (t & 0xFF)`.
///
/// The partial row only tested `(d0, d8, d4)` and omitted this return value.
pub fn sub_510a10_upgrade(
    this: u32,
    old_d4: u32,
    sample: impl FnOnce(u32, u32) -> (u32, u32),
) -> TimerStep {
    let (d0, new_d4) = sample(this, old_d4);
    let t = d0.wrapping_add(31);
    let d8 = t & 0xFFFF_FFE0;
    let d4 = new_d4.wrapping_sub(100);
    let ax = (((t & 0xE0) << 8) | (t & 0xFF)) as u16;
    let eax_after = (t & 0xFFFF_0000) | ((t & 0xE0) << 8) | (t & 0xFF);
    TimerStep {
        d0,
        d4,
        d8,
        ax,
        eax_after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade15_debug_string_wrappers_pin_global_buffers_and_preserved_registers() {
        let seen = RefCell::new(Vec::<u32>::new());
        let (edx, ecx) = sub_4f85c0_upgrade(0x1111_2222, 0x3333_4444, |ptr| {
            seen.borrow_mut().push(ptr);
        });
        assert_eq!(seen.into_inner(), vec![SUB_4F85C0_TEXT_ADDR]);
        assert_eq!(edx, 0x1111_2222);
        assert_eq!(ecx, 0x3333_4444);
        assert_eq!(SUB_4F85C0_TEXT.as_bytes().len(), 75);
        assert_eq!(
            SUB_4F85C0_TEXT,
            "You have called a function that does not exist within the DLL you loaded.\r\n"
        );
        assert_eq!(SUB_4F85C0_IAT, 0x0058_F5E8);

        let seen = RefCell::new(Vec::<u32>::new());
        sub_4f85e0_upgrade(|ptr| seen.borrow_mut().push(ptr));
        assert_eq!(seen.into_inner(), vec![SUB_4F85E0_TEXT_ADDR]);
        assert_eq!(SUB_4F85E0_TEXT.as_bytes().len(), 66);
        assert_eq!(
            SUB_4F85E0_TEXT,
            "You have called a function that in a DLL that has been unloaded.\r\n"
        );
        assert_eq!(SUB_4F85E0_TEXT_ADDR, 0x0059_AA2F);
    }

    #[test]
    fn upgrade15_query_forwarders_pin_the_plus4_slot_and_ecx_argument() {
        let ret = sub_5187c0_upgrade(0x1000, 8, 0xDEAD, 0xBEEF, |regs| {
            assert_eq!(
                regs,
                Upgrade15Regs {
                    eax: 0x1004,
                    edx: 0xDEAD,
                    ecx: 8,
                    ebx: 0xBEEF,
                }
            );
            11
        });
        assert_eq!(ret, 11);
        // a1+4 wraps for a low address as a normal 32-bit pointer addition.
        let ret = sub_5187c0_upgrade(0xFFFF_FFFC, 9, 0, 0, |regs| {
            assert_eq!(regs.eax, 0);
            assert_eq!(regs.ecx, 9);
            12
        });
        assert_eq!(ret, 12);

        let read_seen = Cell::new(0u32);
        let ret = sub_5187e0_upgrade(
            0x2000,
            |addr| {
                read_seen.set(addr);
                0xABC
            },
            0x1111,
            0x2222,
            0x3333,
            |regs| {
                assert_eq!(
                    regs,
                    Upgrade15Regs {
                        eax: 0xABC,
                        edx: 0x1111,
                        ecx: 0x2222,
                        ebx: 0x3333,
                    }
                );
                13
            },
        );
        assert_eq!(read_seen.get(), 0x2004);
        assert_eq!(ret, 13);

        let read_seen = Cell::new(0u32);
        let ret = sub_518830_upgrade(
            0x3000,
            0x7777,
            |addr| {
                read_seen.set(addr);
                0xDEF
            },
            0x4444,
            0x5555,
            |regs| {
                assert_eq!(
                    regs,
                    Upgrade15Regs {
                        eax: 0xDEF,
                        edx: 0x4444,
                        ecx: 0x7777,
                        ebx: 0x5555,
                    }
                );
                14
            },
        );
        assert_eq!(read_seen.get(), 0x3004);
        assert_eq!(ret, 14);
    }

    #[test]
    fn upgrade15_sub_518b10_and_589810_are_pure_indirect_dispatches() {
        let regs = Upgrade15Regs {
            eax: 0xFFFF_FFFB,
            edx: 0x1234_5678,
            ecx: 0x9ABC_DEF0,
            ebx: 0x0BAD_F00D,
        };
        let seen = Cell::new(None);
        let ret = sub_518b10_upgrade(regs, |call_regs| {
            seen.set(Some(call_regs));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(seen.get(), Some(regs));
        assert_eq!(SUB_518B10_FN_PTR, 0x0082_608C);

        let ret = sub_589810_upgrade(regs, |call_regs| {
            assert_eq!(call_regs, regs);
            -0x77
        });
        assert_eq!(ret, -0x77);
        assert_eq!(SUB_589810_FN_PTR, 0x005C_61F3);
    }

    #[test]
    fn upgrade15_sub_52a200_subtracts_saved_timestamp_with_wrap() {
        let order = RefCell::new(Vec::<u8>::new());
        let ret = sub_52a200_upgrade(
            0x0000_1000,
            || {
                order.borrow_mut().push(1);
                160
            },
            |addr| {
                order.borrow_mut().push(2);
                assert_eq!(addr, 0x0000_1000 + 208);
                100
            },
        );
        assert_eq!(ret, 60);
        assert_eq!(order.into_inner(), vec![1, 2]);

        // Corrects the old partial note: 10 - 20 is -10 = 0xFFFF_FFF6, not F7.
        let ret = sub_52a200_upgrade(
            0x2000,
            || 10,
            |addr| {
                assert_eq!(addr, 0x2000 + 208);
                20
            },
        );
        assert_eq!(ret, 0xFFFF_FFF6);
        assert_eq!(ret, 10u32.wrapping_sub(20));
    }

    #[test]
    fn upgrade15_sub_52a1c0_writes_208_212_and_returns_edx() {
        let mut slot = TimestampSlot {
            at_208: 9,
            at_212: 9,
        };
        let ret = sub_52a1c0_upgrade(123, 0xDEAD_BEEF, &mut slot);
        assert_eq!(
            slot,
            TimestampSlot {
                at_208: 123,
                at_212: 0,
            }
        );
        assert_eq!(ret, 0xDEAD_BEEF);

        let mut slot = TimestampSlot {
            at_208: 0xAAAA_AAAA,
            at_212: 0xBBBB_BBBB,
        };
        let ret = sub_52a1c0_upgrade(0, 0, &mut slot);
        assert_eq!(
            slot,
            TimestampSlot {
                at_208: 0,
                at_212: 0,
            }
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade15_sub_511710_passes_live_ecx_after_first_call() {
        let order = RefCell::new(Vec::<u32>::new());
        let ret = sub_511710_upgrade(
            0x1234,
            |ecx| {
                order.borrow_mut().push(ecx);
                0x5678
            },
            |live_ecx| {
                order.borrow_mut().push(live_ecx);
                33
            },
        );
        assert_eq!(ret, 33);
        assert_eq!(order.into_inner(), vec![0x1234, 0x5678]);

        // Whatever ECX survives the first call reaches the second call.
        let ret = sub_511710_upgrade(
            1,
            |_| 0xFFFF_FFFF,
            |live_ecx| {
                assert_eq!(live_ecx, 0xFFFF_FFFF);
                -7
            },
        );
        assert_eq!(ret, -7);
    }

    #[test]
    fn upgrade15_sub_52c3c0_loop_uses_six_argument_lookup_and_signed_limit() {
        let seen = RefCell::new(Vec::<LookupArgs>::new());
        let ret = sub_52c3c0_upgrade(10, |args| {
            seen.borrow_mut().push(args);
            args.edx < 3
        });
        assert_eq!(ret, 3);
        let seen = seen.into_inner();
        assert_eq!(seen.len(), 4);
        for (i, args) in seen.iter().enumerate() {
            assert_eq!(
                *args,
                LookupArgs {
                    eax: 0,
                    edx: i as u32,
                    ecx: 0,
                    ebx: 0,
                    stack5: 32,
                    stack6: 2,
                }
            );
        }

        let seen = RefCell::new(Vec::<u32>::new());
        let ret = sub_52c3c0_upgrade(100, |args| {
            seen.borrow_mut().push(args.edx);
            args.edx == 0
        });
        assert_eq!(ret, 1);
        assert_eq!(seen.into_inner(), vec![0, 1]);

        let calls = Cell::new(0u32);
        assert_eq!(
            sub_52c3c0_upgrade(0, |_| {
                calls.set(calls.get() + 1);
                true
            }),
            0
        );
        assert_eq!(
            sub_52c3c0_upgrade(-5, |_| {
                calls.set(calls.get() + 1);
                true
            }),
            0
        );
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn upgrade15_sub_5360a0_routes_register_and_stack_orders() {
        #[derive(Debug, PartialEq, Eq)]
        enum Event {
            Transition(u32, u32),
            Direct(Upgrade15Regs),
            Stack([u32; 4]),
        }

        // bit 0 clear (pairfinal 0x8287C0 = 8): one register-call, no state
        // transitions and no stack call.
        let events = RefCell::new(Vec::<Event>::new());
        let ret = sub_5360a0_upgrade(
            8,
            |eax, edx| {
                events.borrow_mut().push(Event::Transition(eax, edx));
                0
            },
            |regs| {
                events.borrow_mut().push(Event::Direct(regs));
                0x0001_2345
            },
            |args| {
                events.borrow_mut().push(Event::Stack(args));
                0
            },
        );
        assert_eq!(ret, 0x0001_2345);
        assert_eq!(
            events.into_inner(),
            vec![Event::Direct(Upgrade15Regs {
                eax: 0x005C_2EBC,
                edx: 0x005C_2EDC,
                ecx: 0x005C_2F1C,
                ebx: 0x005C_2EFC,
            })]
        );

        // bit 0 set: 469170(0x2BF,2), then the four cdecl stack cells in the
        // order BEC,EDC,EFC,F1C, then 469170(0x2BF,0) whose EAX is returned.
        let events = RefCell::new(Vec::<Event>::new());
        let ret = sub_5360a0_upgrade(
            9,
            |eax, edx| {
                events.borrow_mut().push(Event::Transition(eax, edx));
                if edx == 2 {
                    111
                } else {
                    0x55
                }
            },
            |_| panic!("register route must not run when bit 0 is set"),
            |args| {
                events.borrow_mut().push(Event::Stack(args));
                777
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(
            events.into_inner(),
            vec![
                Event::Transition(0x2BF, 2),
                Event::Stack([0x005C_2EBC, 0x005C_2EDC, 0x005C_2EFC, 0x005C_2F1C]),
                Event::Transition(0x2BF, 0),
            ]
        );
    }

    fn base_gate(d4: u32) -> PauseGate {
        PauseGate {
            word_82650c: 1,
            word_82650e: 0,
            dword_8244d4: d4,
            dword_826518: 3,
            dword_82651c: 0,
            dword_823e00: 0x77,
        }
    }

    #[test]
    fn upgrade15_pause_resume_gates_share_table_index_and_notify_contract() {
        // Pause success: lookup receives dword_823E00, table address is the
        // 44-byte-stride slot, notify gets EAX=0x823D48 and EDX=index.
        let mut gate = base_gate(0);
        let notify = Cell::new(None);
        let changed = sub_4f22b0_upgrade(
            &mut gate,
            |input| {
                assert_eq!(input, 0x77);
                5
            },
            |addr| {
                assert_eq!(addr, 0x0082_3E1C + 44 * 5);
                7
            },
            |eax, edx| notify.set(Some((eax, edx))),
        );
        assert!(changed);
        assert_eq!(gate.dword_8244d4, 1);
        assert_eq!(notify.get(), Some((0x0082_3D48, 5)));

        // Mode 2 suppresses the lookup/table/notify but still sets the flag.
        let mut gate = base_gate(0);
        gate.dword_82651c = 2;
        let changed = sub_4f22b0_upgrade(
            &mut gate,
            |_| panic!("lookup must not run in mode 2"),
            |_| panic!("table must not be read in mode 2"),
            |_, _| panic!("notify must not run in mode 2"),
        );
        assert!(changed);
        assert_eq!(gate.dword_8244d4, 1);

        // Zero table entry: flag set, notify skipped.
        let mut gate = base_gate(0);
        let changed = sub_4f22b0_upgrade(
            &mut gate,
            |_| 3,
            |addr| {
                assert_eq!(addr, 0x0082_3E1C + 132);
                0
            },
            |_, _| panic!("zero entry must not notify"),
        );
        assert!(changed);
        assert_eq!(gate.dword_8244d4, 1);

        // Every gate bit independently blocks the pause.
        for broken in 0..4 {
            let mut gate = base_gate(0);
            match broken {
                0 => gate.word_82650c = 0,
                1 => gate.word_82650e = 1,
                2 => gate.dword_826518 = 2,
                _ => gate.dword_8244d4 = 1,
            }
            let changed = sub_4f22b0_upgrade(
                &mut gate,
                |_| panic!("blocked gate must not look up"),
                |_| panic!("blocked gate must not read the table"),
                |_, _| panic!("blocked gate must not notify"),
            );
            assert!(!changed);
            assert_eq!(gate.dword_8244d4, if broken == 3 { 1 } else { 0 });
        }

        // Resume: notify gets EDX=0 because of the explicit xor edx,edx.
        let mut gate = base_gate(1);
        let notify = Cell::new(None);
        let changed = sub_4f2320_upgrade(
            &mut gate,
            |input| {
                assert_eq!(input, 0x77);
                5
            },
            |addr| {
                assert_eq!(addr, 0x0082_3E1C + 44 * 5);
                7
            },
            |eax, edx| notify.set(Some((eax, edx))),
        );
        assert!(changed);
        assert_eq!(gate.dword_8244d4, 0);
        assert_eq!(notify.get(), Some((0x0082_3D48, 0)));

        let mut gate = base_gate(1);
        gate.dword_82651c = 2;
        let changed = sub_4f2320_upgrade(
            &mut gate,
            |_| panic!("lookup must not run in mode 2"),
            |_| panic!("table must not be read in mode 2"),
            |_, _| panic!("notify must not run in mode 2"),
        );
        assert!(changed);
        assert_eq!(gate.dword_8244d4, 0);

        for broken in 0..4 {
            let mut gate = base_gate(1);
            match broken {
                0 => gate.word_82650c = 0,
                1 => gate.word_82650e = 1,
                2 => gate.dword_826518 = 4,
                _ => gate.dword_8244d4 = 0,
            }
            let changed = sub_4f2320_upgrade(
                &mut gate,
                |_| panic!("blocked gate must not look up"),
                |_| panic!("blocked gate must not read the table"),
                |_, _| panic!("blocked gate must not notify"),
            );
            assert!(!changed);
            assert_eq!(gate.dword_8244d4, if broken == 3 { 0 } else { 1 });
        }
    }

    #[test]
    fn upgrade15_sub_566980_preserves_first_result_and_reuses_argument() {
        let order = RefCell::new(Vec::<u32>::new());
        let ret = sub_566980_upgrade(
            0x1234,
            |a1| {
                order.borrow_mut().push(a1);
                7
            },
            |_| panic!("create must not run when the first result is nonzero"),
        );
        assert_eq!(ret, 7);

        let order = RefCell::new(Vec::<u32>::new());
        let ret = sub_566980_upgrade(
            0x4321,
            |a1| {
                order.borrow_mut().push(a1);
                0
            },
            |a1| {
                order.borrow_mut().push(a1);
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(order.into_inner(), vec![0x4321, 0x4321]);

        // A negative nonzero first result is passed through untouched.
        let ret = sub_566980_upgrade(0x99, |_| -1, |_| panic!("must not create"));
        assert_eq!(ret, -1);
        let ret = sub_566980_upgrade(0x99, |_| 0, |_| 0);
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade15_stream_getters_validate_magic_then_read_exact_fields() {
        fn read(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => STREAM_MAGIC,
                0x1004 => 0x1111_1111,
                0x1008 => 0,
                0x2020 => 100,
                0x2024 => 140,
                0x2028 => 0x2222_2222,
                0x203C => 0xCCCC_CCCC,
                _ => panic!("unexpected read at {addr:#x}"),
            }
        }
        assert_eq!(STREAM_MAGIC, 0x4D52_5453);
        assert_eq!(sub_52db10_upgrade(0x1000, read, |_| panic!()), 0x1111_1111);
        assert_eq!(sub_52e340_upgrade(0x1000, read, |_| panic!()), 0x2222_2222);
        assert_eq!(sub_52e3e0_upgrade(0x1000, read, |_| panic!()), 40);
        assert_eq!(sub_52e420_upgrade(0x1000, read, |_| panic!()), 0xCCCC_CCCC);

        // The difference is a 32-bit subtraction with wrap.
        fn wrap_read(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => STREAM_MAGIC,
                0x2024 => 0,
                0x2020 => 5,
                _ => panic!("unexpected read at {addr:#x}"),
            }
        }
        assert_eq!(
            sub_52e3e0_upgrade(0x1000, wrap_read, |_| panic!()),
            0u32.wrapping_sub(5)
        );

        // Null handle: no memory read, report the exact string address.
        let reported = Cell::new(0u32);
        assert_eq!(
            sub_52db10_upgrade(
                0,
                |_| panic!("null handle must not be dereferenced"),
                |addr| reported.set(addr)
            ),
            0
        );
        assert_eq!(reported.get(), SUB_52DB10_ERROR_ADDR);

        // Bad magic: report each getter's own string and return 0.
        fn bad_magic(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => 0xDEAD_BEEF,
                _ => panic!("magic failure must stop validation at two reads"),
            }
        }
        let cases: [(u32, u32, &str); 4] = [
            (SUB_52DB10_ERROR_ADDR, 0x59F47C, SUB_52DB10_ERROR_TEXT),
            (SUB_52E340_ERROR_ADDR, 0x59F62C, SUB_52E340_ERROR_TEXT),
            (SUB_52E3E0_ERROR_ADDR, 0x59F680, SUB_52E3E0_ERROR_TEXT),
            (SUB_52E420_ERROR_ADDR, 0x59F6AB, SUB_52E420_ERROR_TEXT),
        ];
        for (index, (const_addr, literal_addr, literal_text)) in cases.iter().enumerate() {
            assert_eq!(const_addr, literal_addr);
            let reported = Cell::new(0u32);
            let ret = match index {
                0 => sub_52db10_upgrade(0x1000, bad_magic, |addr| reported.set(addr)),
                1 => sub_52e340_upgrade(0x1000, bad_magic, |addr| reported.set(addr)),
                2 => sub_52e3e0_upgrade(0x1000, bad_magic, |addr| reported.set(addr)),
                _ => sub_52e420_upgrade(0x1000, bad_magic, |addr| reported.set(addr)),
            };
            assert_eq!(ret, 0);
            assert_eq!(reported.get(), *const_addr);
            assert!(literal_text.ends_with("invalid stream handle\n"));
        }
        assert_eq!(
            SUB_52DB10_ERROR_TEXT,
            "STREAM_tapnum - invalid stream handle\n"
        );
        assert_eq!(
            SUB_52E340_ERROR_TEXT,
            "STREAM_state - invalid stream handle\n"
        );
        assert_eq!(
            SUB_52E3E0_ERROR_TEXT,
            "STREAM_buffersize - invalid stream handle\n"
        );
        assert_eq!(
            SUB_52E420_ERROR_TEXT,
            "STREAM_bufferusage - invalid stream handle\n"
        );
    }

    #[test]
    fn upgrade15_sub_52e380_checks_block40_and_context8_after_validation() {
        fn read_zero(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => STREAM_MAGIC,
                0x2028 => 0,
                0x1008 => 0,
                _ => panic!("unexpected read at {addr:#x}"),
            }
        }
        assert!(sub_52e380_upgrade(0x1000, read_zero, |_| panic!()));

        // block+40 != 0: false and context+8 is not read.
        fn read_full_block(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => STREAM_MAGIC,
                0x2028 => 1,
                _ => panic!("unexpected read at {addr:#x}"),
            }
        }
        assert!(!sub_52e380_upgrade(0x1000, read_full_block, |_| panic!()));

        // context+8 != 0: false.
        fn read_context_used(addr: u32) -> u32 {
            match addr {
                0x1000 => 0x2000,
                0x2000 => STREAM_MAGIC,
                0x2028 => 0,
                0x1008 => 1,
                _ => panic!("unexpected read at {addr:#x}"),
            }
        }
        assert!(!sub_52e380_upgrade(0x1000, read_context_used, |_| panic!()));

        // Invalid handle reports 0x59F652 and returns false.
        let reported = Cell::new(0u32);
        let ret = sub_52e380_upgrade(
            0,
            |_| panic!("null handle must not be dereferenced"),
            |addr| reported.set(addr),
        );
        assert!(!ret);
        assert_eq!(reported.get(), SUB_52E380_ERROR_ADDR);
        assert_eq!(SUB_52E380_ERROR_ADDR, 0x59F652);
        assert_eq!(
            SUB_52E380_ERROR_TEXT,
            "STREAM_isendofstream - invalid stream handle\n"
        );
    }

    #[test]
    fn upgrade15_sub_542ab0_gate_passes_shifted_flags_and_truncates() {
        assert_eq!(sub_542ab0_upgrade(0, |_| panic!("gate closed")), None);
        assert_eq!(sub_542ab0_upgrade(2, |_| panic!("gate closed")), None);

        let seen = Cell::new(0u32);
        let got = sub_542ab0_upgrade(1, |arg| {
            seen.set(arg);
            1000
        });
        assert_eq!(got, Some(3));
        assert_eq!(seen.get(), 4);

        // pairfinal dword_853B5C = 0x22F: EAX argument is 0x22F << 2 = 0x8BC.
        let got = sub_542ab0_upgrade(0x22F, |arg| {
            assert_eq!(arg, 0x22F << 2);
            1000
        });
        assert_eq!(got, Some(3));

        // Truncation toward zero on both sides of zero.
        let cases = [
            (1, 327, 0),
            (1, 328, 1),
            (1, -328, -1),
            (1, -1000, -3),
            (1, 0, 0),
            (1, -1, 0),
            (1, 0x4000_0000, 0),
            (1, 0x1234_5678, 14563),
            (1, 0x075B_CD15, -16455),
        ];
        for (flags, value, expected) in cases {
            assert_eq!(
                sub_542ab0_upgrade(flags, |_| value),
                Some(expected),
                "flags={flags:#x} value={value}"
            );
        }
    }

    #[test]
    fn upgrade15_sub_4fb840_writes_four_slots_in_order_and_returns_argument() {
        let writes = RefCell::new(Vec::<(u32, u32)>::new());
        let ret = sub_4fb840_upgrade(0x1000, |addr, value| {
            writes.borrow_mut().push((addr, value));
        });
        assert_eq!(ret, 0x1000);
        assert_eq!(
            writes.into_inner(),
            vec![
                (0x1018, 0x004F_B960),
                (0x101C, 0x004F_B8E0),
                (0x1024, 0x004F_B880),
                (0x1020, 0),
            ]
        );

        let ret = sub_4fb840_upgrade(0, |_, _| panic!("null object must not be written"));
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade15_sub_4e8920_releases_table_pointers_then_branches_on_flag() {
        let reads = RefCell::new(Vec::<u32>::new());
        let releases = RefCell::new(Vec::<u32>::new());
        fn table_read(reads: &RefCell<Vec<u32>>) -> impl Fn(u32) -> u32 + '_ {
            move |addr| {
                reads.borrow_mut().push(addr);
                match addr {
                    0x0081_EB60 => 0x11,
                    0x0081_EB68 => 0x22,
                    0x0081_EB70 => 0x33,
                    _ => panic!("unexpected read at {addr:#x}"),
                }
            }
        }
        let ret = sub_4e8920_upgrade(
            3,
            0,
            table_read(&reads),
            |value| releases.borrow_mut().push(value),
            || 77,
            |_| panic!("flag zero must not call 551E40"),
            |_| panic!("flag zero must not call 9E7FE8"),
            || panic!("flag zero must not call 469100"),
        );
        assert_eq!(ret, 77);
        assert_eq!(
            reads.into_inner(),
            vec![0x0081_EB60, 0x0081_EB68, 0x0081_EB70]
        );
        assert_eq!(releases.into_inner(), vec![0x11, 0x22, 0x33]);

        // Flag nonzero: 551E40(dword_821524), indirect 9E7FE8(0), then
        // return 469100().  The 545020 early exit is not called.
        let reads = RefCell::new(Vec::<u32>::new());
        let releases = RefCell::new(Vec::<u32>::new());
        let mode_args = RefCell::new(Vec::<u32>::new());
        let indirect_args = RefCell::new(Vec::<u32>::new());
        fn flag_read(reads: &RefCell<Vec<u32>>) -> impl Fn(u32) -> u32 + '_ {
            move |addr| {
                reads.borrow_mut().push(addr);
                match addr {
                    0x0081_EB60 => 0xAA,
                    0x0081_EB68 => 0xBB,
                    0x0082_1524 => 0x9999,
                    _ => panic!("unexpected read at {addr:#x}"),
                }
            }
        }
        let ret = sub_4e8920_upgrade(
            2,
            1,
            flag_read(&reads),
            |value| releases.borrow_mut().push(value),
            || panic!("flag nonzero must not call 545020"),
            |value| mode_args.borrow_mut().push(value),
            |value| indirect_args.borrow_mut().push(value),
            || 99,
        );
        assert_eq!(ret, 99);
        assert_eq!(
            reads.into_inner(),
            vec![0x0081_EB60, 0x0081_EB68, 0x0082_1524]
        );
        assert_eq!(releases.into_inner(), vec![0xAA, 0xBB]);
        assert_eq!(mode_args.into_inner(), vec![0x9999]);
        assert_eq!(indirect_args.into_inner(), vec![0]);
        assert_eq!(SUB_4E8920_COUNT_ADDR, 0x0081_EB48);
        assert_eq!(SUB_4E8920_FLAG_ADDR, 0x0081_EB44);
        assert_eq!(SUB_4E8920_TABLE_ADDR, 0x0081_EB60);
        assert_eq!(SUB_4E8920_MODE_GLOBAL_ADDR, 0x0082_1524);

        // A negative count runs no iterations but still takes the tail branch.
        let reads = RefCell::new(Vec::<u32>::new());
        let called = Cell::new(false);
        let ret = sub_4e8920_upgrade(
            -3,
            1,
            |addr| {
                reads.borrow_mut().push(addr);
                0
            },
            |_| panic!("negative count must not release"),
            || panic!("flag nonzero must not call 545020"),
            |_| {},
            |_| {},
            || {
                called.set(true);
                5
            },
        );
        assert_eq!(ret, 5);
        assert!(called.get());
        assert_eq!(reads.into_inner(), vec![0x0082_1524]);
    }

    #[test]
    fn upgrade15_sub_52ad90_uses_232_byte_stride_and_returns_nine() {
        assert_eq!(SUB_52AD90_STRIDE_BYTES, 232);
        let nonzero = [0usize, 2, 9];
        let reads = RefCell::new(Vec::<u32>::new());
        let updates = RefCell::new(Vec::<u32>::new());
        let ret = sub_52ad90_upgrade(
            |addr| {
                reads.borrow_mut().push(addr);
                let index = ((addr - SUB_52AD90_BASE) / SUB_52AD90_STRIDE_BYTES) as usize;
                u32::from(nonzero.contains(&index))
            },
            |addr| updates.borrow_mut().push(addr),
        );
        assert_eq!(ret, 9);
        let expected_reads: Vec<u32> = (0..10u32).map(|i| SUB_52AD90_BASE + i * 232).collect();
        assert_eq!(reads.into_inner(), expected_reads);
        assert_eq!(
            updates.into_inner(),
            vec![
                SUB_52AD90_BASE,
                SUB_52AD90_BASE + 2 * 232,
                SUB_52AD90_BASE + 9 * 232,
            ]
        );

        // All-zero table: no update callbacks, still returns the last index 9.
        let ret = sub_52ad90_upgrade(
            |_| 0,
            |_| panic!("a zero record must not be passed to sub_52ACF0"),
        );
        assert_eq!(ret, 9);
    }

    #[test]
    fn upgrade15_sub_510a10_returns_ax_and_writes_rounded_d8() {
        let seen = Cell::new(None);
        let step = sub_510a10_upgrade(0xABCD, 1000, |this, old_d4| {
            seen.set(Some((this, old_d4)));
            (0x1234_0005, 1000)
        });
        assert_eq!(seen.get(), Some((0xABCD, 1000)));
        assert_eq!(
            step,
            TimerStep {
                d0: 0x1234_0005,
                d4: 900,
                d8: 0x1234_0020,
                ax: 0x2024,
                eax_after: 0x1234_2024,
            }
        );

        let step = sub_510a10_upgrade(0, 0, |_, _| (0xFFFF_FFFF, 0));
        assert_eq!(
            step,
            TimerStep {
                d0: 0xFFFF_FFFF,
                d4: 0xFFFF_FF9C,
                d8: 0,
                ax: 0x001E,
                eax_after: 0x0000_001E,
            }
        );

        // AH is replaced by low(t) & 0xE0; the upper EAX word is preserved.
        let step = sub_510a10_upgrade(7, 50, |this, old_d4| {
            assert_eq!((this, old_d4), (7, 50));
            (0x1234_FFC5, 50)
        });
        assert_eq!(
            step,
            TimerStep {
                d0: 0x1234_FFC5,
                d4: 0xFFFF_FFCE,
                d8: 0x1234_FFE0,
                ax: 0xE0E4,
                eax_after: 0x1234_E0E4,
            }
        );
    }
}
