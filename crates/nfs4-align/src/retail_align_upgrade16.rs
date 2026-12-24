//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade16.md`.
//!
//! Every row covered here lives below `0x004D0000`.  The models were derived
//! from the Hex-Rays output in `re/decompiled/all/*.c` *and* the instruction
//! stream of `re/ida/bin/nfs4.exe.i64` (image base `0x400000`).  The old
//! partial entries usually stopped at the C-visible arithmetic; these models
//! add the register-only arguments, post-call register flow, real return
//! values, conditional callbacks, external-call argument order, stack
//! arguments and state transitions that the C output omitted or got wrong.

#![allow(dead_code)]

use std::collections::BTreeMap;

/// Snapshot of the four integer argument registers used by the retail code.
/// `eax` is the first `__usercall` argument, followed by `edx`, `ecx`, `ebx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Upgrade16Regs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

impl Upgrade16Regs {
    pub const fn new(eax: u32, edx: u32, ecx: u32, ebx: u32) -> Self {
        Self { eax, edx, ecx, ebx }
    }
}

// Direct call targets named in the decompiled/assembly evidence.
pub const SUB_4038A0: u32 = 0x0040_38A0;
pub const SUB_4038C0: u32 = 0x0040_38C0;
pub const SUB_407AA0: u32 = 0x0040_7AA0;
pub const SUB_407C60: u32 = 0x0040_7C60;
pub const SUB_407CD0: u32 = 0x0040_7CD0;
pub const SUB_4185C0: u32 = 0x0041_85C0;
pub const SUB_4189F0: u32 = 0x0041_89F0;
pub const SUB_41D850: u32 = 0x0041_D850;
pub const SUB_41F4C0: u32 = 0x0041_F4C0;
pub const SUB_43A620: u32 = 0x0043_A620;
pub const SUB_43A650: u32 = 0x0043_A650;
pub const SUB_43ECA0: u32 = 0x0043_ECA0;
pub const SUB_442290: u32 = 0x0044_2290;
pub const SUB_45B4C0: u32 = 0x0045_B4C0;
pub const SUB_45C960: u32 = 0x0045_C960;
pub const SUB_46F430: u32 = 0x0046_F430;
pub const SUB_473030: u32 = 0x0047_3030;
pub const SUB_473410: u32 = 0x0047_3410;
pub const SUB_4734F0: u32 = 0x0047_34F0;
pub const SUB_4757B0: u32 = 0x0047_57B0;
pub const SUB_47A3F0: u32 = 0x0047_A3F0;
pub const SUB_47EE80: u32 = 0x0047_EE80;
pub const SUB_481A00: u32 = 0x0048_1A00;
pub const SUB_488760: u32 = 0x0048_8760;
pub const SUB_4A6B20: u32 = 0x004A_6B20;
pub const SUB_4C1A50: u32 = 0x004C_1A50;
pub const SUB_4C62F0: u32 = 0x004C_62F0;
pub const SUB_4FC9D0: u32 = 0x004F_C9D0;
pub const SUB_530080: u32 = 0x0053_0080;
pub const SUB_5413D0: u32 = 0x0054_13D0;
pub const SUB_545B30: u32 = 0x0054_5B30;
pub const SUB_5469D0: u32 = 0x0054_69D0;
pub const SUB_54AE20: u32 = 0x0054_AE20;

/// Static buffer passed to OutputDebugStringA in unrelated helpers, kept out
/// of this module.  The allocation sites below are the `lea eax, unk_...`
/// constants seen immediately before `sub_545990` in the assembly.
pub const SUB_453310_ALLOC_SITE: u32 = 0x0059_3547;
pub const SUB_488760_ALLOC_SITE: u32 = 0x0059_6643;
pub const SUB_47EF50_AUDIOB_ADDR: u32 = 0x0059_5150;
pub const SUB_47EF50_LOAD_ADDR: u32 = 0x0059_5157;
pub const SUB_4C6660_FORMAT_ADDR: u32 = 0x0059_8DFD;
pub const SUB_4C6660_FORMAT: &str = "%sghost.gst";

// ---------------------------------------------------------------------------
// 0x40CCC0 / 0x40CC60 -- state-504 callback dispatchers
// ---------------------------------------------------------------------------

/// `sub_40CCC0` (`flags_504 & 0x10` first, then `& 0x20`).
///
/// Disassembly 0x0040CCC0..0x0040CCFF reloads `eax = a1` before either call;
/// ECX/EDX/EBX are never touched, so both callees receive the caller's live
/// ECX/EDX/EBX with EAX=a1.  `sub_4185C0` receives `(eax=a1, ecx=caller ecx)`,
/// not "no arguments" as the old partial model claimed.  No branch returns
/// anything but the callee EAX or literal zero.
pub fn sub_40ccc0_upgrade(
    incoming: Upgrade16Regs,
    flags_504: u8,
    call: impl FnOnce(u32, Upgrade16Regs) -> u32,
) -> u32 {
    if flags_504 & 0x10 != 0 {
        return call(SUB_4185C0, incoming);
    }
    if flags_504 & 0x20 != 0 {
        return call(SUB_4038C0, incoming);
    }
    0
}

/// `sub_40CC60`: clear bit 2 of `flags_1448`, set `byte_4 = 1`, decrement
/// `dword_5CCA3C` (u32 wrap), then run up to two callbacks.  Disassembly
/// reloads EAX=a1 before each test/call and returns the second callback's EAX
/// when it runs, otherwise a1.  Between callbacks ECX/EDX/EBX are the first
/// callback's outputs (not reloaded), which the reg-returning closure preserves.
pub fn sub_40cc60_upgrade(
    incoming: Upgrade16Regs,
    flags_1448: &mut u8,
    byte_4: &mut u8,
    dword_5cca3c: &mut u32,
    flags_504: u8,
    mut call: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
) -> u32 {
    *flags_1448 &= !4;
    *byte_4 = 1;
    *dword_5cca3c = dword_5cca3c.wrapping_sub(1);
    let a1 = incoming.eax;
    let mut live = incoming;
    if flags_504 & 0x10 != 0 {
        live = call(
            SUB_4189F0,
            Upgrade16Regs {
                eax: a1,
                ..incoming
            },
        );
    }
    live.eax = a1;
    if flags_504 & 0x20 != 0 {
        return call(SUB_4038A0, live).eax;
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x453310 -- chunked file reader with allocation
// ---------------------------------------------------------------------------

/// Destination of one `fread_` call in `sub_453310`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashBuf {
    /// The two-byte stack tag checked against 0x50 and 0x28.
    Tag,
    /// The 0x50-byte header buffer passed in ECX.
    Header(u32),
    /// The 0x28-byte buffer passed as the sole stack argument.
    Trailer(u32),
    /// The local four-byte payload size.
    Size,
    /// The newly allocated payload buffer.
    Body(u32),
}

/// Fully described `fread_` invocation.  Assembly passes `eax=buffer`,
/// `edx=element_size`, `ebx=count`, `ecx=file handle`, and expects count 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashRead {
    pub buf: FlashBuf,
    pub element_size: u32,
    pub count: u32,
    pub file: u32,
}

/// Allocator invocation (`sub_545990`): EAX=site, EDX=size, EBX=0x10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alloc16 {
    pub site: u32,
    pub size: u32,
    pub kind: u32,
}

/// Outputs of `sub_453310`: success flag plus the two pointer stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashResult {
    pub ok: bool,
    pub out_buf: u32,
    pub out_size: u32,
}

/// `sub_453310` in full.  The C headline said "always returns 0"; assembly
/// 0x00453310..0x00453427 proves it returns 1 on success and 0 on failure.
///
/// Register arguments at entry: `eax=file`, `ecx=header80_ptr`,
/// `edx=out_buffer_ptr`, `ebx=out_size_ptr`, plus the one stack argument
/// `trailer40_ptr` consumed by `retn 4`.  Protocol:
/// 1. read tag (2 bytes) into the stack local and require 0x50;
/// 2. read 0x50 bytes into the ECX buffer;
/// 3. read another 2-byte tag and require 0x28;
/// 4. read 0x28 bytes into the stack-argument buffer;
/// 5. read a 4-byte payload size;
/// 6. when non-zero, allocate `(site 0x593547, size, kind 0x10)` and read the
///    payload into it; on read failure free it and return 0;
/// 7. on success write size to the EBX pointer and buffer to the EDX pointer,
///    and return 1.
pub fn sub_453310_upgrade(
    incoming: Upgrade16Regs,
    trailer40_ptr: u32,
    mut read: impl FnMut(FlashRead) -> Option<u32>,
    alloc: impl FnOnce(Alloc16) -> Option<u32>,
    free: impl FnOnce(u32),
) -> FlashResult {
    let file = incoming.eax;
    let fail = FlashResult {
        ok: false,
        out_buf: 0,
        out_size: 0,
    };

    let Some(tag1) = read(FlashRead {
        buf: FlashBuf::Tag,
        element_size: 2,
        count: 1,
        file,
    }) else {
        return fail;
    };
    if tag1 as u16 != 0x50 {
        return fail;
    }
    if read(FlashRead {
        buf: FlashBuf::Header(incoming.ecx),
        element_size: 0x50,
        count: 1,
        file,
    })
    .is_none()
    {
        return fail;
    }
    let Some(tag2) = read(FlashRead {
        buf: FlashBuf::Tag,
        element_size: 2,
        count: 1,
        file,
    }) else {
        return fail;
    };
    if tag2 as u16 != 0x28 {
        return fail;
    }
    if read(FlashRead {
        buf: FlashBuf::Trailer(trailer40_ptr),
        element_size: 0x28,
        count: 1,
        file,
    })
    .is_none()
    {
        return fail;
    }
    let Some(size) = read(FlashRead {
        buf: FlashBuf::Size,
        element_size: 4,
        count: 1,
        file,
    }) else {
        return fail;
    };

    let mut out_buf = 0u32;
    if size != 0 {
        let Some(ptr) = alloc(Alloc16 {
            site: SUB_453310_ALLOC_SITE,
            size,
            kind: 0x10,
        }) else {
            return fail;
        };
        if read(FlashRead {
            buf: FlashBuf::Body(ptr),
            element_size: size,
            count: 1,
            file,
        })
        .is_none()
        {
            free(ptr);
            return fail;
        }
        out_buf = ptr;
    }
    FlashResult {
        ok: true,
        out_buf,
        out_size: size,
    }
}

// ---------------------------------------------------------------------------
// 0x464180 -- event-9 reset with two callbacks
// ---------------------------------------------------------------------------

/// `sub_464180`: when EDX=9 and `field_92 != 0`, clear `field_276`, call
/// `sub_442290` with `(eax=a1, edx=0)` and then `sub_5413D0` with
/// `(eax=a1, edx=a2)`.  ECX/EBX after the first call are the first callee's
/// outputs (the assembly does not reload them).  Always returns 1.
pub fn sub_464180_upgrade(
    incoming: Upgrade16Regs,
    field_92: u32,
    field_276: &mut u32,
    mut call: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
) -> u32 {
    if incoming.edx == 9 && field_92 != 0 {
        *field_276 = 0;
        let first = call(
            SUB_442290,
            Upgrade16Regs {
                eax: incoming.eax,
                edx: 0,
                ecx: incoming.ecx,
                ebx: incoming.ebx,
            },
        );
        let second = Upgrade16Regs {
            eax: incoming.eax,
            edx: incoming.edx,
            ecx: first.ecx,
            ebx: first.ebx,
        };
        call(SUB_5413D0, second);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x47A5A0 -- flag bits, four-dword copy, tail call
// ---------------------------------------------------------------------------

/// `sub_47A5A0`: set bit 7 and clear bit 5 at byte +8, copy dwords
/// +112/+116/+120/+124 to +96/+100/+104/+108, then tail-call `sub_47A3F0`.
/// Assembly leaves EDX equal to the last source dword (old `[a1+124]`),
/// ECX/EBX unchanged and EAX=a1 at the call; the callee EAX is returned.
pub fn sub_47a5a0_upgrade(
    incoming: Upgrade16Regs,
    flags_8: &mut u8,
    dst_96_108: &mut [u32; 4],
    src_112_124: [u32; 4],
    call: impl FnOnce(Upgrade16Regs) -> u32,
) -> u32 {
    *flags_8 |= 0x80;
    *flags_8 &= !0x20;
    *dst_96_108 = src_112_124;
    call(Upgrade16Regs {
        eax: incoming.eax,
        edx: src_112_124[3],
        ecx: incoming.ecx,
        ebx: incoming.ebx,
    })
}

// ---------------------------------------------------------------------------
// 0x43A6F0 -- mode dispatch that also stores a global
// ---------------------------------------------------------------------------

/// `sub_43A6F0`: store a1 into `dword_65A9EC`; EDX=0 calls `sub_43A620`
/// with `(eax=a1, ecx=a3)`, EDX=2 calls `sub_43A650(eax=a1)`, any other EDX
/// returns EDX itself without calling.  ECX/EBX are passed through unchanged.
pub fn sub_43a6f0_upgrade(
    incoming: Upgrade16Regs,
    global_65a9ec: &mut u32,
    call: impl FnOnce(u32, Upgrade16Regs) -> u32,
) -> u32 {
    *global_65a9ec = incoming.eax;
    match incoming.edx {
        0 => call(SUB_43A620, incoming),
        2 => call(SUB_43A650, incoming),
        other => other,
    }
}

// ---------------------------------------------------------------------------
// 0x438720 -- conditional release and clear
// ---------------------------------------------------------------------------

/// `sub_438720`: EAX points at a dword; when it is non-zero, call
/// `sub_545B30(eax=value, ecx=a2)` (a2 is the caller's ECX, passed through)
/// then store zero.  Returns the pointer in both paths.  The released value,
/// not the slot address, is the first argument to `sub_545B30`.
pub fn sub_438720_upgrade(
    incoming: Upgrade16Regs,
    slot: &mut u32,
    call: impl FnOnce(Upgrade16Regs),
) -> (u32, bool) {
    if *slot != 0 {
        call(Upgrade16Regs {
            eax: *slot,
            edx: incoming.edx,
            ecx: incoming.ecx,
            ebx: incoming.ebx,
        });
        *slot = 0;
        (incoming.eax, true)
    } else {
        (incoming.eax, false)
    }
}

// ---------------------------------------------------------------------------
// 0x4185C0 -- ready-clock countdown gate
// ---------------------------------------------------------------------------

/// `sub_4185C0`: ready gate `dword_853B64 + 1408 <= dword_853B5C`, positive
/// counter at +1500, pre-decrement to zero, then call the helper.
///
/// Disassembly proves the helper is `mov eax, dword_5CCF40; retn` (only EAX
/// changes), so after the call EDX still holds
/// `dword_661A78 - dword_5CCA3C`.  `cmp edx, eax; jge false` therefore means
/// this returns true exactly when the signed difference is *less than*
/// `dword_5CCF40`; there is no 64-bit helper return.
pub fn sub_4185c0_upgrade(
    incoming: Upgrade16Regs,
    remaining: &mut i32,
    dword_853b64: i32,
    dword_853b5c: i32,
    dword_661a78: i32,
    dword_5cca3c: i32,
    probe: impl FnOnce(Upgrade16Regs) -> u32,
) -> bool {
    if dword_853b64.wrapping_add(1408) > dword_853b5c {
        return false;
    }
    if *remaining <= 0 {
        return false;
    }
    *remaining = remaining.wrapping_sub(1);
    if *remaining != 0 {
        return false;
    }
    let diff = dword_661a78.wrapping_sub(dword_5cca3c);
    let result = probe(Upgrade16Regs {
        eax: incoming.eax,
        edx: diff as u32,
        ecx: incoming.ecx,
        ebx: incoming.ebx,
    }) as i32;
    diff < result
}

// ---------------------------------------------------------------------------
// 0x45D610 -- up to 33 probes then one resolver call
// ---------------------------------------------------------------------------

/// `sub_45D610`: probe counter starts at 32 and loops while the callback EAX
/// is non-zero, giving at most 33 calls.  EAX/EDX are reloaded from the
/// arguments before every probe; ECX/EBX are the previous callback's outputs.
/// If any probe returned non-zero, a final `sub_45B4C0` call gets
/// `eax=a1, edx=a2, ebx=&flt_681460(0x681460)` and the live ECX.
pub fn sub_45d610_upgrade(
    incoming: Upgrade16Regs,
    mut probe: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    finish: impl FnOnce(Upgrade16Regs),
) {
    let mut live = incoming;
    let mut any = false;
    for _ in 0..33 {
        live.eax = incoming.eax;
        live.edx = incoming.edx;
        live = probe(live);
        if live.eax == 0 {
            break;
        }
        any = true;
    }
    if any {
        finish(Upgrade16Regs {
            eax: incoming.eax,
            edx: incoming.edx,
            ecx: live.ecx,
            ebx: 0x0068_1460,
        });
    }
}

// ---------------------------------------------------------------------------
// 0x42E7E0 -- toggling byte with EDX/ECX callback arguments
// ---------------------------------------------------------------------------

/// `sub_42E7E0`: toggle `byte_5AEBF1`.  If it was non-zero call
/// `sub_41F4C0(eax=0, edx=0, ecx=this)` and store 0; otherwise call with
/// `edx=dword_7C3CFC` and store 1.  EBX is untouched, EAX is always zero at
/// the call, and the callback EAX is returned.
pub fn sub_42e7e0_upgrade(
    incoming: Upgrade16Regs,
    byte_5aebf1: &mut u8,
    dword_7c3cfc: u32,
    call: impl FnOnce(Upgrade16Regs) -> u32,
) -> u32 {
    let (edx, next) = if *byte_5aebf1 != 0 {
        (0, 0)
    } else {
        (dword_7c3cfc, 1)
    };
    *byte_5aebf1 = next;
    call(Upgrade16Regs {
        eax: 0,
        edx,
        ecx: incoming.ecx,
        ebx: incoming.ebx,
    })
}

// ---------------------------------------------------------------------------
// 0x46E0D0 -- axis store with fixed-point scaled table index
// ---------------------------------------------------------------------------

/// Result of the `sub_46E0D0` store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct E0Store16 {
    pub value: i32,
    pub index: u32,
    pub addr: u32,
}

/// `sub_46E0D0`: call `sub_46F430` with registers
/// `(eax=a1, edx=a2, ecx=a3, ebx=1)` and stack word 0.  When a3 is zero the
/// result is written at `dword_689574[34*a1+2*a2]`; otherwise the written
/// value is `100 - result` at `dword_689578[34*a1+2*a2]`.  Byte offset is
/// `136*a1 + 8*a2`, matching `4*(34*a1+2*a2)`; returns the written value.
pub fn sub_46e0d0_upgrade(
    incoming: Upgrade16Regs,
    call: impl FnOnce(Upgrade16Regs, u32) -> i32,
) -> E0Store16 {
    let measured = call(
        Upgrade16Regs {
            eax: incoming.eax,
            edx: incoming.edx,
            ecx: incoming.ebx,
            ebx: 1,
        },
        0,
    );
    let byte_offset = incoming
        .eax
        .wrapping_shl(4)
        .wrapping_add(incoming.eax)
        .wrapping_shl(3)
        .wrapping_add(incoming.edx.wrapping_shl(3));
    let base = if incoming.ebx != 0 {
        0x0068_9578u32
    } else {
        0x0068_9574u32
    };
    let value = if incoming.ebx != 0 {
        100i32.wrapping_sub(measured)
    } else {
        measured
    };
    E0Store16 {
        value,
        index: byte_offset >> 2,
        addr: base.wrapping_add(byte_offset),
    }
}

// ---------------------------------------------------------------------------
// 0x473120 / 0x4731F0 / 0x473360 -- record writes plus two callbacks
// ---------------------------------------------------------------------------

/// One halfword write performed before the callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotWrite16 {
    pub addr: u32,
    pub value: u16,
}

/// One four-byte row write performed before the callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteQuad16 {
    pub addr: u32,
    pub bytes: [u8; 4],
}

fn write_halfword_slot(
    incoming: Upgrade16Regs,
    lookup: &mut impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
    validate: &mut impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    commit: &mut impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    offset: u32,
) -> (i32, Option<SlotWrite16>) {
    let after_lookup = lookup(SUB_4734F0, incoming);
    let base = after_lookup.eax;
    let a2 = incoming.edx;
    if a2 > 1 {
        return (-1, None);
    }
    let addr = base.wrapping_add(offset).wrapping_add(a2.wrapping_mul(2));
    let store = SlotWrite16 {
        addr,
        value: incoming.ebx as u16,
    };
    let before_validate = Upgrade16Regs {
        eax: incoming.eax,
        edx: addr,
        ecx: after_lookup.ecx,
        ebx: after_lookup.ebx,
    };
    let after_validate = validate(before_validate);
    let code = after_validate.eax;
    let _ = commit(after_validate);
    (if code != 0 { -1 } else { 0 }, Some(store))
}

/// `sub_473120`: call `sub_4734F0` with all entry registers; for index 0/1
/// write the low 16 bits of EBX at `base + 804 + 2*index`.  Then
/// `sub_4757B0(eax=a1, edx=address, ecx/ebx=lookup outputs)` always followed
/// by `sub_4C1A50` with its result registers.  Return -1 on a failed
/// `sub_4757B0` (even though the notification still runs), else 0.
pub fn sub_473120_upgrade(
    incoming: Upgrade16Regs,
    mut lookup: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
    mut validate: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    mut commit: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
) -> (i32, Option<SlotWrite16>) {
    write_halfword_slot(incoming, &mut lookup, &mut validate, &mut commit, 804)
}

/// `sub_4731F0`: the +808 twin of `sub_473120`; same complete callback flow.
pub fn sub_4731f0_upgrade(
    incoming: Upgrade16Regs,
    mut lookup: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
    mut validate: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    mut commit: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
) -> (i32, Option<SlotWrite16>) {
    write_halfword_slot(incoming, &mut lookup, &mut validate, &mut commit, 808)
}

/// `sub_473360`: signed index gate `0 <= a2 <= 1`, write four bytes
/// `[BL, CL, stack_arg5, stack_arg6]` at `base + 880 + 4*index`.
/// `sub_4757B0` receives `(eax=a1, edx=base+4*index)` and, unlike the
/// halfword twins, on its non-zero result the function returns -1 *without*
/// calling `sub_4C1A50`; only the zero path calls the notification and returns 0.
pub fn sub_473360_upgrade(
    incoming: Upgrade16Regs,
    stack_a5: u8,
    stack_a6: u8,
    mut lookup: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
    mut validate: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
    mut commit: impl FnMut(Upgrade16Regs) -> Upgrade16Regs,
) -> (i32, Option<ByteQuad16>) {
    let after_lookup = lookup(SUB_4734F0, incoming);
    let base = after_lookup.eax;
    let index = incoming.edx;
    if (index as i32) < 0 || index > 1 {
        return (-1, None);
    }
    let addr = base.wrapping_add(880).wrapping_add(index.wrapping_mul(4));
    let store = ByteQuad16 {
        addr,
        bytes: [incoming.ebx as u8, incoming.ecx as u8, stack_a5, stack_a6],
    };
    let before_validate = Upgrade16Regs {
        eax: incoming.eax,
        edx: base.wrapping_add(index.wrapping_mul(4)),
        ecx: after_lookup.ecx,
        ebx: after_lookup.ebx,
    };
    let after_validate = validate(before_validate);
    if after_validate.eax != 0 {
        return (-1, Some(store));
    }
    let _ = commit(after_validate);
    (0, Some(store))
}

// ---------------------------------------------------------------------------
// 0x488760 / 0x4887E0 -- 28-byte list nodes
// ---------------------------------------------------------------------------

/// Model of the singly linked list at `a1 + 220`: `head` and per-node next
/// pointer stored at node offset 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct U16List {
    pub head: Option<u32>,
    pub next: BTreeMap<u32, Option<u32>>,
}

/// The `memset_` call that zeroes a new node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U16Memset {
    pub addr: u32,
    pub value: u8,
    pub len: u32,
}

/// `sub_488760` allocation/append outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct U16AppendOutcome {
    pub returned: u32,
    pub node: Option<u32>,
    pub memset: Option<U16Memset>,
}

fn append_zeroed_28(
    list: &mut U16List,
    alloc: &mut impl FnMut(Alloc16) -> Option<u32>,
) -> U16AppendOutcome {
    let Some(ptr) = alloc(Alloc16 {
        site: SUB_488760_ALLOC_SITE,
        size: 28,
        kind: 0x10,
    }) else {
        return U16AppendOutcome {
            returned: 0,
            node: None,
            memset: None,
        };
    };
    list.next.insert(ptr, None);
    match list.head {
        None => list.head = Some(ptr),
        Some(mut current) => {
            while let Some(Some(next)) = list.next.get(&current).copied() {
                current = next;
            }
            list.next.insert(current, Some(ptr));
        }
    }
    U16AppendOutcome {
        returned: 1,
        node: Some(ptr),
        memset: Some(U16Memset {
            addr: ptr,
            value: 0,
            len: 28,
        }),
    }
}

/// `sub_488760`: allocate 28 bytes with `(site 0x596643, size 28, kind 0x10)`;
/// if null return 0; otherwise `memset(ptr, 0, 28)` and append to the list at
/// +220 (head or tail), then return 1.  The allocator size/kind and fill size
/// are pinned by the assembly, not by the deceptive C memset emission.
pub fn sub_488760_upgrade(
    _a1: u32,
    _a2: u32,
    list: &mut U16List,
    mut alloc: impl FnMut(Alloc16) -> Option<u32>,
) -> U16AppendOutcome {
    append_zeroed_28(list, &mut alloc)
}

/// `sub_4887E0` outcome including every offset-16=15 write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct U16EnsureOutcome {
    pub returned: u32,
    pub appends: Vec<U16AppendOutcome>,
    pub writes_15: Vec<(u32, u32)>,
}

/// `sub_4887E0`: if the list head is null, append via `sub_488760` and set
/// head's offset +16 to 15.  Then if head->next is null, append again and set
/// the new node's offset +16 to 15.  Returns 0 in every path (also on
/// allocation failure).  Existing head with a non-null next makes no call and
/// performs no write; an existing head with null next only marks the new node.
pub fn sub_4887e0_upgrade(
    _a1: u32,
    _a2: u32,
    list: &mut U16List,
    mut alloc: impl FnMut(Alloc16) -> Option<u32>,
) -> U16EnsureOutcome {
    let mut out = U16EnsureOutcome {
        returned: 0,
        appends: Vec::new(),
        writes_15: Vec::new(),
    };
    let mut head = list.head;
    if head.is_none() {
        let appended = append_zeroed_28(list, &mut alloc);
        let ok = appended.returned != 0;
        out.appends.push(appended);
        if !ok {
            return out;
        }
        head = list.head;
        if let Some(node) = head {
            out.writes_15.push((node, 15));
        }
    }
    let Some(head_node) = head else {
        return out;
    };
    if list.next.get(&head_node).copied().flatten().is_none() {
        let appended = append_zeroed_28(list, &mut alloc);
        let ok = appended.returned != 0;
        out.appends.push(appended);
        if !ok {
            return out;
        }
        if let Some(next_node) = list.next.get(&head_node).copied().flatten() {
            out.writes_15.push((next_node, 15));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x4A7A60 -- HUD layout and optional hook
// ---------------------------------------------------------------------------

/// Fields of the `_WORD *a1` object touched by `sub_4A7A60` (indices are
/// word indices; byte offsets are twice the index).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutFields16 {
    pub word_6: u16,
    pub word_7: u16,
    pub word_19: u16,
    pub word_20: u16,
    pub word_21: u16,
    pub word_22: u16,
    pub word_54: u16,
    pub word_61: u16,
}

/// `sub_4A7A60`: if word 61 is non-zero first call `sub_4A6B20(a1, a2)` with
/// entry registers, which may modify the object; the fields are read *after*
/// that call.  Active branch: word22=16*word54+5, word20=word6-word21,
/// word19=word7+17.  Inactive branch: word20=word6-10, word19=word7,
/// word22=27, word21=30.  Returns 0.  All `_WORD` arithmetic is 16-bit wrap.
pub fn sub_4a7a60_upgrade(
    incoming: Upgrade16Regs,
    fields: &mut LayoutFields16,
    call: impl FnOnce(u32, Upgrade16Regs, &mut LayoutFields16) -> u32,
) -> u32 {
    if fields.word_61 != 0 {
        call(SUB_4A6B20, incoming, fields);
        fields.word_22 = fields.word_54.wrapping_mul(16).wrapping_add(5);
        fields.word_20 = fields.word_6.wrapping_sub(fields.word_21);
        fields.word_19 = fields.word_7.wrapping_add(17);
    } else {
        fields.word_20 = fields.word_6.wrapping_sub(10);
        fields.word_19 = fields.word_7;
        fields.word_22 = 27;
        fields.word_21 = 30;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x4C6660 -- ghost.gst path and delivery
// ---------------------------------------------------------------------------

/// `sub_4C6660`: only when `dword_7C4BE4 == 0 && dword_7C4BE8 != 0`:
/// call `sub_4FC9D0` with EAX=1 to obtain the root string, format
/// `"%sghost.gst"` (format literal at 0x598DFD) into a 256-byte stack buffer,
/// then pass that buffer pointer to `sub_4C62F0`.  Void on the false path.
pub fn sub_4c6660_upgrade(
    dword_7c4be4: u32,
    dword_7c4be8: u32,
    get_prefix: impl FnOnce(u32) -> String,
    deliver: impl FnOnce(&str),
) -> Option<String> {
    if dword_7c4be4 == 0 && dword_7c4be8 != 0 {
        let root = get_prefix(1);
        let path = format!("{}{}", root, "ghost.gst");
        deliver(&path);
        Some(path)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x408380 -- cleanup and respawn loops
// ---------------------------------------------------------------------------

/// `sub_408380`: for each entity pointer call `sub_407CD0(ptr)` then
/// `sub_407C60(ptr)`; the first call gets EDX=0 (xor before the loop), later
/// calls keep the previous callee's EDX/ECX/EBX and only reload EAX.
/// Afterwards call `sub_407AA0(0, 1, 50, 0, 1, 0)` `dword_681DD8` times
/// (signed: 0 or negative means none) with stack args `[1, 0]` and
/// EAX=0, EDX=1, ECX=0x32, EBX=0.  Returns the positive count (j at break).
pub fn sub_408380_upgrade(
    incoming: Upgrade16Regs,
    entity_ptrs: &[u32],
    respawn_rows: i32,
    mut call: impl FnMut(u32, Upgrade16Regs, [u32; 2]) -> Upgrade16Regs,
) -> u32 {
    let mut live = Upgrade16Regs {
        eax: incoming.eax,
        edx: 0,
        ecx: incoming.ecx,
        ebx: incoming.ebx,
    };
    for &ptr in entity_ptrs {
        live.eax = ptr;
        live = call(SUB_407CD0, live, [0, 0]);
        live.eax = ptr;
        live = call(SUB_407C60, live, [0, 0]);
    }
    let limit = respawn_rows.max(0) as u32;
    for _ in 0..limit {
        let _ = call(
            SUB_407AA0,
            Upgrade16Regs {
                eax: 0,
                edx: 1,
                ecx: 0x32,
                ebx: 0,
            },
            [1, 0],
        );
    }
    limit
}

// ---------------------------------------------------------------------------
// 0x43ED10 -- limit field update and tail call
// ---------------------------------------------------------------------------

/// `sub_43ED10`: when the racer global pointer is non-null, copy racer+668 to
/// result+8 when non-zero, else copy result+4.  Select 10.0f (bits 0x41200000)
/// when `dword_7C4CF8 != 0`, otherwise 8.0f (0x41000000), then call
/// `sub_43ECA0(eax=result, edx=racer+636, ecx=racer+668 value, stack=f32)`.
/// Returns the callback EAX.  A null racer returns the result pointer untouched.
pub fn sub_43ed10_upgrade(
    incoming: Upgrade16Regs,
    racer: Option<(u32, u32)>,
    result_field_4: u32,
    result_field_8: &mut u32,
    dword_7c4cf8: u32,
    call: impl FnOnce(Upgrade16Regs, f32) -> u32,
) -> u32 {
    let Some((racer_ptr, racer_668)) = racer else {
        return incoming.eax;
    };
    *result_field_8 = if racer_668 != 0 {
        racer_668
    } else {
        result_field_4
    };
    let scale = if dword_7c4cf8 != 0 { 10.0_f32 } else { 8.0_f32 };
    call(
        Upgrade16Regs {
            eax: incoming.eax,
            edx: racer_ptr.wrapping_add(636),
            ecx: racer_668,
            ebx: incoming.ebx,
        },
        scale,
    )
}

// ---------------------------------------------------------------------------
// 0x47EF50 -- two named menu lookups and flag bits
// ---------------------------------------------------------------------------

/// `sub_47EF50`: call `sub_47EE80(a1, "AudioB"@0x595150)` and, when the
/// lookup is non-null and `dword_7C3C18 != 0`, OR bit 0 into the node's
/// flag byte at +8.  Then call `sub_47EE80(a1, "LOAD"@0x595157)` and, when
/// non-null and `dword_7C4BEC > 1` (signed), OR 0x81.  Returns 0.
pub fn sub_47ef50_upgrade(
    a1: u32,
    dword_7c3c18: u32,
    dword_7c4bec: i32,
    node_flags: &mut [u8],
    mut lookup: impl FnMut(u32, u32) -> Option<usize>,
) -> u32 {
    if let Some(index) = lookup(a1, SUB_47EF50_AUDIOB_ADDR) {
        if dword_7c3c18 != 0 {
            node_flags[index] |= 1;
        }
    }
    if let Some(index) = lookup(a1, SUB_47EF50_LOAD_ADDR) {
        if dword_7c4bec > 1 {
            node_flags[index] |= 0x81;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x459E10 -- parity-gated frame counters and render callback
// ---------------------------------------------------------------------------

/// The four globals stepped by `sub_459E10`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameCounters16 {
    pub dword_6813ac: u32,
    pub dword_6813bc: u32,
    pub dword_6813b0: u32,
    pub dword_6813b4: u32,
}

/// `sub_459E10`: increment 6813AC and return-old/increment 6813BC first.
/// Only when 6813AC is even does 6813B0 increment; only when that is even too
/// does 6813B4 increment and `sub_5469D0` run.  The callback gets
/// `eax=0x8287A4, edx=dword_6813C0, ecx=this pointer (entry ECX), ebx=entry EBX`
/// and its EAX is returned; all other paths return old dword_6813BC.
pub fn sub_459e10_upgrade(
    incoming: Upgrade16Regs,
    counters: &mut FrameCounters16,
    dword_6813c0: u32,
    call: impl FnOnce(Upgrade16Regs) -> u32,
) -> u32 {
    counters.dword_6813ac = counters.dword_6813ac.wrapping_add(1);
    let old_bc = counters.dword_6813bc;
    counters.dword_6813bc = counters.dword_6813bc.wrapping_add(1);
    if counters.dword_6813ac & 1 == 0 {
        counters.dword_6813b0 = counters.dword_6813b0.wrapping_add(1);
        if counters.dword_6813b0 & 1 == 0 {
            counters.dword_6813b4 = counters.dword_6813b4.wrapping_add(1);
            return call(Upgrade16Regs {
                eax: 0x0082_87A4,
                edx: dword_6813c0,
                ecx: incoming.ecx,
                ebx: incoming.ebx,
            });
        }
    }
    old_bc
}

// ---------------------------------------------------------------------------
// 0x42CDF0 -- selector release with two-word slot clearing
// ---------------------------------------------------------------------------

/// `sub_42CDF0`: when active, `selector != -1`, and the primary slot is not
/// -1, call `sub_54AE20` with `(eax=primary, edx=5, ecx=entry ECX, ebx=-1)`,
/// then clear both slot words to -1 and decrement `dword_5CF090`.  Returns the
/// original selector in both paths (assembly reloads EAX from the saved input).
pub fn sub_42cdf0_upgrade(
    incoming: Upgrade16Regs,
    active_5aebf4: u32,
    primary_slot: &mut i32,
    secondary_slot: &mut i32,
    count_5cf090: &mut u32,
    release: impl FnOnce(Upgrade16Regs),
) -> i32 {
    let selector = incoming.eax as i32;
    if active_5aebf4 != 0 && selector != -1 && *primary_slot != -1 {
        release(Upgrade16Regs {
            eax: *primary_slot as u32,
            edx: 5,
            ecx: incoming.ecx,
            ebx: 0xFFFF_FFFF,
        });
        *primary_slot = -1;
        *secondary_slot = -1;
        *count_5cf090 = count_5cf090.wrapping_sub(1);
    }
    selector
}

// ---------------------------------------------------------------------------
// 0x410290 -- bit-zero normalisation with nested object state
// ---------------------------------------------------------------------------

/// `sub_410290`: clear then set bit 0 at byte +1450 (so it always ends set).
/// Call `sub_473410(eax=[[a1+536]+16])`, pass its registers straight to
/// `sub_473030(eax=first EAX)`; a zero result ORs bit 0 again (already set).
/// Then reload `[a1+536]`: if its +16 field is 42 also OR bit 0 and return a1;
/// otherwise return that pointer.  The C-visible flag branches are therefore
/// redundant, while the return selection and callback EAX chain are real.
pub fn sub_410290_upgrade(
    incoming: Upgrade16Regs,
    flags_1450: &mut u8,
    pointer_536: u32,
    field16_of_536: u32,
    mut call: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
) -> u32 {
    *flags_1450 &= !1;
    *flags_1450 |= 1;
    let first = call(
        SUB_473410,
        Upgrade16Regs {
            eax: field16_of_536,
            ..incoming
        },
    );
    let second = call(SUB_473030, first);
    if second.eax == 0 {
        *flags_1450 |= 1;
    }
    if field16_of_536 == 42 {
        *flags_1450 |= 1;
        incoming.eax
    } else {
        pointer_536
    }
}

// ---------------------------------------------------------------------------
// 0x443D40 -- three constant map lookups then UI registration
// ---------------------------------------------------------------------------

/// `sub_443D40`: only when BX (low 16 bits of EBX) is 13, EAX!=0 and EDX!=0:
/// call `sub_530080` three times with EAX=0x40C, 0x2FB, 0x2FC, store the three
/// results in `dword_661A4C/50/54`, then call `sub_481A00` with
/// `eax=1, edx=0x661A4C, ecx=0x661A50, ebx=2` and stack words
/// `[0, 1, 0, 0x443A90]`.  Returns 2 on that path, 0 otherwise.  Disassembly
/// proves the three lookup IDs are immediates, not a3 or caller registers.
pub fn sub_443d40_upgrade(
    incoming: Upgrade16Regs,
    mut premap: impl FnMut(u32, Upgrade16Regs) -> Upgrade16Regs,
    register: impl FnOnce(Upgrade16Regs, [u32; 4]),
) -> (u32, [u32; 3]) {
    if (incoming.ebx as u16) == 13 && incoming.eax != 0 && incoming.edx != 0 {
        let mut live = Upgrade16Regs {
            eax: 0x40C,
            edx: 0,
            ecx: incoming.ecx,
            ebx: incoming.ebx,
        };
        let mut values = [0u32; 3];
        for (index, id) in [0x40Cu32, 0x2FB, 0x2FC].into_iter().enumerate() {
            live.eax = id;
            let result = premap(id, live);
            values[index] = result.eax;
            live = result;
        }
        register(
            Upgrade16Regs {
                eax: 1,
                edx: 0x0066_1A4C,
                ecx: 0x0066_1A50,
                ebx: 2,
            },
            [0, 1, 0, 0x0044_3A90],
        );
        (2, values)
    } else {
        (0, [0; 3])
    }
}

// Make the named format address part of the public evidence surface even
// though the formatted path is built with Rust's format machinery.
pub const SUB_4C6660_FORMAT_ADDR_CHECK: u32 = SUB_4C6660_FORMAT_ADDR;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn regs(eax: u32, edx: u32, ecx: u32, ebx: u32) -> Upgrade16Regs {
        Upgrade16Regs::new(eax, edx, ecx, ebx)
    }

    #[test]
    fn upgrade16_40ccc0_and_40cc60_dispatch_full_registers_and_callbacks() {
        // sub_40CCC0: both calls receive EAX=a1 plus the caller's live ECX/EDX/EBX.
        let entry = regs(0x1000, 0x11, 0x22, 0x33);
        let got = Cell::new(None);
        let ret = sub_40ccc0_upgrade(entry, 0xB0, |target, r| {
            got.set(Some((target, r)));
            0x5555
        });
        assert_eq!(ret, 0x5555);
        assert_eq!(got.get(), Some((SUB_4185C0, entry)));

        let got = Cell::new(None);
        let ret = sub_40ccc0_upgrade(entry, 0x20, |target, r| {
            got.set(Some((target, r)));
            0x6666
        });
        assert_eq!(ret, 0x6666);
        assert_eq!(got.get(), Some((SUB_4038C0, entry)));

        // Bit 4 wins over bit 5 and only the first callback runs.
        let mut calls = 0;
        let ret = sub_40ccc0_upgrade(entry, 0x30, |target, _| {
            calls += 1;
            assert_eq!(target, SUB_4185C0);
            7
        });
        assert_eq!((ret, calls), (7, 1));
        assert_eq!(sub_40ccc0_upgrade(entry, 0xCF, |_, _| 9), 0);

        // sub_40CC60: state mutations are exact, the first callback's ECX/EDX/EBX
        // flow into the second callback, and EAX is reloaded to a1 before each.
        let mut flags_1448 = 0xFFu8;
        let mut byte_4 = 0u8;
        let mut counter = 5u32;
        let mut seen = Vec::new();
        let ret = sub_40cc60_upgrade(
            entry,
            &mut flags_1448,
            &mut byte_4,
            &mut counter,
            0x30,
            |target, r| {
                seen.push((target, r));
                if target == SUB_4189F0 {
                    regs(0x1111, 0x2222, 0x3333, 0x4444)
                } else {
                    regs(0x5555, 0x6666, 0x7777, 0x8888)
                }
            },
        );
        assert_eq!(flags_1448, 0xFB);
        assert_eq!(byte_4, 1);
        assert_eq!(counter, 4);
        assert_eq!(ret, 0x5555);
        assert_eq!(
            seen,
            vec![
                (SUB_4189F0, regs(0x1000, 0x11, 0x22, 0x33)),
                (SUB_4038A0, regs(0x1000, 0x2222, 0x3333, 0x4444)),
            ]
        );

        // Only bit 4: the first callback runs, then EAX is reloaded to a1.
        let mut flags_1448 = 0u8;
        let mut byte_4 = 0u8;
        let mut counter = 0u32;
        let ret = sub_40cc60_upgrade(
            entry,
            &mut flags_1448,
            &mut byte_4,
            &mut counter,
            0x10,
            |_, _| regs(0xAAAA, 0, 0, 0),
        );
        assert_eq!((ret, flags_1448, byte_4, counter), (0x1000, 0, 1, u32::MAX));

        // No bits: no callback; returns a1.
        assert_eq!(
            sub_40cc60_upgrade(
                entry,
                &mut flags_1448,
                &mut byte_4,
                &mut counter,
                0,
                |_, _| panic!("no callback expected")
            ),
            0x1000
        );
    }

    #[test]
    fn upgrade16_453310_reads_both_chunks_allocates_body_and_returns_one() {
        let entry = regs(0x1111, 0x3333, 0x2222, 0x4444);
        let mut reads = Vec::new();
        let mut answers = [Some(0x50), Some(0), Some(0x28), Some(0), Some(12), Some(0)].into_iter();
        let mut alloc_seen = None;
        let mut freed = None;
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |read| {
                reads.push(read);
                answers.next().unwrap()
            },
            |alloc| {
                alloc_seen = Some(alloc);
                Some(0x7000)
            },
            |ptr| freed = Some(ptr),
        );
        assert_eq!(
            result,
            FlashResult {
                ok: true,
                out_buf: 0x7000,
                out_size: 12
            }
        );
        assert_eq!(
            alloc_seen,
            Some(Alloc16 {
                site: SUB_453310_ALLOC_SITE,
                size: 12,
                kind: 0x10
            })
        );
        assert_eq!(freed, None);
        assert_eq!(
            reads,
            vec![
                FlashRead {
                    buf: FlashBuf::Tag,
                    element_size: 2,
                    count: 1,
                    file: 0x1111
                },
                FlashRead {
                    buf: FlashBuf::Header(0x2222),
                    element_size: 0x50,
                    count: 1,
                    file: 0x1111
                },
                FlashRead {
                    buf: FlashBuf::Tag,
                    element_size: 2,
                    count: 1,
                    file: 0x1111
                },
                FlashRead {
                    buf: FlashBuf::Trailer(0x5555),
                    element_size: 0x28,
                    count: 1,
                    file: 0x1111
                },
                FlashRead {
                    buf: FlashBuf::Size,
                    element_size: 4,
                    count: 1,
                    file: 0x1111
                },
                FlashRead {
                    buf: FlashBuf::Body(0x7000),
                    element_size: 12,
                    count: 1,
                    file: 0x1111
                },
            ]
        );
    }

    #[test]
    fn upgrade16_453310_failures_tags_zero_size_and_free_paths() {
        let entry = regs(0x1111, 0x3333, 0x2222, 0x4444);

        // First tag mismatch: only one read and zero result.
        let mut reads = 0;
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |_| {
                reads += 1;
                Some(0x4F)
            },
            |_| panic!("no alloc"),
            |_| panic!("no free"),
        );
        assert_eq!(result.ok, false);
        assert_eq!((result.out_buf, result.out_size), (0, 0));
        assert_eq!(reads, 1);

        // Second tag mismatch happens after tag1, header80 and the second tag.
        let mut answers = [Some(0x50), Some(0), Some(0x29)].into_iter();
        let mut reads = 0;
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |_| {
                reads += 1;
                answers.next().unwrap()
            },
            |_| panic!("no alloc"),
            |_| panic!("no free"),
        );
        assert_eq!(result.ok, false);
        assert_eq!(reads, 3);

        // Zero payload size succeeds without allocation or body read.
        let mut answers = [Some(0x50), Some(0), Some(0x28), Some(0), Some(0)].into_iter();
        let mut reads = 0;
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |_| {
                reads += 1;
                answers.next().unwrap()
            },
            |_| panic!("no alloc for zero size"),
            |_| panic!("no free for zero size"),
        );
        assert_eq!(
            result,
            FlashResult {
                ok: true,
                out_buf: 0,
                out_size: 0
            }
        );
        assert_eq!(reads, 5);

        // Allocation failure stops before the body read and leaves zero outputs.
        let mut answers = [Some(0x50), Some(0), Some(0x28), Some(0), Some(9)].into_iter();
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |_| answers.next().unwrap(),
            |_| None,
            |_| panic!("nothing to free"),
        );
        assert_eq!(result.ok, false);

        // Body read failure frees the allocated pointer and reports failure.
        let mut answers = [Some(0x50), Some(0), Some(0x28), Some(0), Some(9), None].into_iter();
        let mut freed = None;
        let result = sub_453310_upgrade(
            entry,
            0x5555,
            |_| answers.next().unwrap(),
            |_| Some(0x7000),
            |ptr| freed = Some(ptr),
        );
        assert_eq!(
            result,
            FlashResult {
                ok: false,
                out_buf: 0,
                out_size: 0
            }
        );
        assert_eq!(freed, Some(0x7000));
    }

    #[test]
    fn upgrade16_464180_event_nine_callbacks_keep_entry_and_first_output_registers() {
        let entry = regs(0x1000, 9, 0x22, 0x33);
        let mut field_276 = 0xAAAA_5555;
        let mut seen = Vec::new();
        let ret = sub_464180_upgrade(entry, 0x10, &mut field_276, |target, r| {
            seen.push((target, r));
            if target == SUB_442290 {
                regs(0x9999, 0x8888, 0xCAFE, 0xBEEF)
            } else {
                regs(0x7777, 0x6666, 0x55, 0x66)
            }
        });
        assert_eq!(ret, 1);
        assert_eq!(field_276, 0);
        assert_eq!(
            seen,
            vec![
                (SUB_442290, regs(0x1000, 0, 0x22, 0x33)),
                (SUB_5413D0, regs(0x1000, 9, 0xCAFE, 0xBEEF)),
            ]
        );

        // Wrong event or null field: neither callback, field untouched, still 1.
        let mut field_276 = 77;
        let mut called = false;
        let ret = sub_464180_upgrade(regs(0x1000, 8, 1, 2), 1, &mut field_276, |_, _| {
            called = true;
            entry
        });
        assert_eq!((ret, field_276, called), (1, 77, false));
        assert_eq!(
            sub_464180_upgrade(regs(0x1000, 9, 1, 2), 0, &mut field_276, |_, _| {
                panic!("null field must skip callbacks")
            }),
            1
        );
        assert_eq!(field_276, 77);
    }

    #[test]
    fn upgrade16_47a5a0_flag_bits_copy_and_edx_tail_argument() {
        let entry = regs(0x1000, 0xDEAD, 0xCAFE, 0xBEEF);
        let mut flags = 0xFFu8;
        let mut dst = [0u32; 4];
        let src = [0x11u32, 0x22, 0x33, 0x44];
        let got = Cell::new(None);
        let ret = sub_47a5a0_upgrade(entry, &mut flags, &mut dst, src, |r| {
            got.set(Some(r));
            0x7777
        });
        assert_eq!(ret, 0x7777);
        assert_eq!(flags, 0xDF); // bit 7 set, bit 5 cleared, other bits survive
        assert_eq!(dst, src);
        // EDX is the last source dword loaded before the tail call.
        assert_eq!(got.get(), Some(regs(0x1000, 0x44, 0xCAFE, 0xBEEF)));
    }

    #[test]
    fn upgrade16_43a6f0_and_438720_dispatch_release_arguments_and_returns() {
        let entry = regs(0xAA, 0, 0xCC, 0xDD);
        let mut global = 0;
        let got = Cell::new(None);
        let ret = sub_43a6f0_upgrade(entry, &mut global, |target, r| {
            got.set(Some((target, r)));
            0x1234
        });
        assert_eq!((ret, global), (0x1234, 0xAA));
        assert_eq!(got.get(), Some((SUB_43A620, entry)));

        let mut global = 0;
        let got = Cell::new(None);
        let ret = sub_43a6f0_upgrade(regs(0xAA, 2, 0xCC, 0xDD), &mut global, |target, r| {
            got.set(Some((target, r)));
            0x5678
        });
        assert_eq!((ret, global), (0x5678, 0xAA));
        assert_eq!(got.get(), Some((SUB_43A650, regs(0xAA, 2, 0xCC, 0xDD))));

        for mode in [1u32, 3, 0xFFFF_FFFF] {
            let mut global = 0;
            let ret = sub_43a6f0_upgrade(regs(0xAA, mode, 0xCC, 0xDD), &mut global, |_, _| {
                panic!("no dispatch")
            });
            assert_eq!((ret, global), (mode, 0xAA));
        }

        // sub_438720: releases the slot value via EAX, ECX passes through.
        let entry = regs(0x1000, 0xDEAD, 0xA2, 0xBEEF);
        let mut slot = 0x7777u32;
        let got = Cell::new(None);
        let (ret, released) = sub_438720_upgrade(entry, &mut slot, |r| got.set(Some(r)));
        assert_eq!((ret, released, slot), (0x1000, true, 0));
        assert_eq!(got.get(), Some(regs(0x7777, 0xDEAD, 0xA2, 0xBEEF)));

        let mut slot = 0u32;
        let (ret, released) =
            sub_438720_upgrade(entry, &mut slot, |_| panic!("zero slot must not release"));
        assert_eq!((ret, released, slot), (0x1000, false, 0));
    }

    #[test]
    fn upgrade16_4185c0_clock_gate_uses_edx_difference_and_scalar_helper_result() {
        let entry = regs(0x1000, 0xDEAD, 0x22, 0x33);
        let mut remaining = 2;
        // deadline = 100 + 1408 = 1508 > 1507 fails before touching the counter.
        let mut called = false;
        assert!(!sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1507,
            1000,
            900,
            |_| {
                called = true;
                999
            }
        ));
        assert_eq!((remaining, called), (2, false));

        // First eligible tick decrements 2 -> 1 and returns false without probe.
        assert!(!sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1508,
            1000,
            900,
            |_| panic!("probe only at zero")
        ));
        assert_eq!(remaining, 1);

        // Second tick decrements 1 -> 0; EDX=diff=100, ECX/EBX pass through.
        let got = Cell::new(None);
        let result = sub_4185c0_upgrade(entry, &mut remaining, 100, 1508, 1000, 900, |r| {
            got.set(Some(r));
            101
        });
        assert!(result);
        assert_eq!(remaining, 0);
        assert_eq!(got.get(), Some(regs(0x1000, 100, 0x22, 0x33)));

        // Equal (100 vs 100) is not `diff < result`; smaller also fails.
        let mut remaining = 1;
        assert!(!sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1508,
            1000,
            900,
            |_| 100
        ));
        let mut remaining = 1;
        assert!(!sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1508,
            1000,
            900,
            |_| 99
        ));

        // Signed comparison: -5 < -4 is true even though unsigned would invert it.
        let mut remaining = 1;
        assert!(sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1508,
            0,
            5,
            |r| {
                assert_eq!(r.edx, 0xFFFF_FFFB);
                (-4i32) as u32
            }
        ));

        // Non-positive counter is not decremented and never probes.
        let mut remaining = 0;
        assert!(!sub_4185c0_upgrade(
            entry,
            &mut remaining,
            100,
            1508,
            1000,
            900,
            |_| { panic!("probe must not run") }
        ));
        assert_eq!(remaining, 0);
    }

    #[test]
    fn upgrade16_45d610_tries_at_most_33_probes_and_resolves_with_ebx_constant() {
        let entry = regs(0x1000, 0x2000, 0x3000, 0x4000);
        let mut probes = Vec::new();
        let got_finish = Cell::new(None);
        sub_45d610_upgrade(
            entry,
            |r| {
                probes.push(r);
                if probes.len() == 1 {
                    regs(1, 0x99, 0xCAFE, 0xBEEF)
                } else {
                    regs(0, 0x88, 0xC0DE, 0xF00D)
                }
            },
            |r| {
                got_finish.set(Some(r));
            },
        );
        assert_eq!(probes.len(), 2);
        assert_eq!(probes[0], entry);
        // EAX/EDX reload; ECX/EBX come from the previous probe output.
        assert_eq!(probes[1], regs(0x1000, 0x2000, 0xCAFE, 0xBEEF));
        assert_eq!(
            got_finish.get(),
            Some(regs(0x1000, 0x2000, 0xC0DE, 0x681460))
        );

        // First probe zero: no finish call.
        let mut finish_called = false;
        sub_45d610_upgrade(entry, |_| regs(0, 0, 0, 0), |_| finish_called = true);
        assert!(!finish_called);

        // All non-zero: exactly 33 probes, then one finish.
        let mut count = 0u32;
        let mut finish_count = 0u32;
        sub_45d610_upgrade(
            entry,
            |r| {
                count += 1;
                assert_eq!((r.eax, r.edx), (0x1000, 0x2000));
                regs(1, 0, 0x3000, 0x4000)
            },
            |_| finish_count += 1,
        );
        assert_eq!((count, finish_count), (33, 1));
    }

    #[test]
    fn upgrade16_42e7e0_maps_toggle_to_edx_zero_and_runs_41f4c0_with_this() {
        let entry = regs(0xDEAD, 0xBEEF, 0x1234, 0x5678);
        let mut flag = 0u8;
        let got = Cell::new(None);
        let ret = sub_42e7e0_upgrade(entry, &mut flag, 0xABCD, |r| {
            got.set(Some(r));
            0x77
        });
        assert_eq!((ret, flag), (0x77, 1));
        assert_eq!(got.get(), Some(regs(0, 0xABCD, 0x1234, 0x5678)));

        let got = Cell::new(None);
        let ret = sub_42e7e0_upgrade(entry, &mut flag, 0xABCD, |r| {
            got.set(Some(r));
            0x88
        });
        assert_eq!((ret, flag), (0x88, 0));
        assert_eq!(got.get(), Some(regs(0, 0, 0x1234, 0x5678)));
    }

    #[test]
    fn upgrade16_46e0d0_calls_46f430_with_five_arguments_and_writes_scaled_tables() {
        let incoming = regs(1, 2, 0xFFFF, 0);
        let got = Cell::new(None);
        let out = sub_46e0d0_upgrade(incoming, |r, stack0| {
            got.set(Some((r, stack0)));
            25
        });
        assert_eq!(got.get(), Some((regs(1, 2, 0, 1), 0)));
        assert_eq!(out.value, 25);
        assert_eq!(out.index, 34 + 4);
        assert_eq!(out.addr, 0x0068_9574 + (34 + 4) * 4);

        let incoming = regs(1, 2, 0xFFFF, 1);
        let out = sub_46e0d0_upgrade(incoming, |r, stack0| {
            assert_eq!((r, stack0), (regs(1, 2, 1, 1), 0));
            130
        });
        assert_eq!(out.value, 100 - 130);
        assert_eq!(out.index, 38);
        assert_eq!(out.addr, 0x0068_9578 + 38 * 4);

        // Index arithmetic follows the three shifts/adds in 32-bit lanes.
        let out = sub_46e0d0_upgrade(regs(0x1000_0001, 0x8000_0000, 0, 0), |_, _| 5);
        let a1 = 0x1000_0001u32;
        let a2 = 0x8000_0000u32;
        let offset = a1
            .wrapping_shl(4)
            .wrapping_add(a1)
            .wrapping_shl(3)
            .wrapping_add(a2.wrapping_shl(3));
        assert_eq!(out.addr, 0x0068_9574u32.wrapping_add(offset));
        assert_eq!(out.index, offset >> 2);
    }

    #[test]
    fn upgrade16_473120_and_4731f0_full_callback_chain_and_offsets() {
        fn run_slot(
            is_1f0: bool,
            incoming: Upgrade16Regs,
            validate_code: u32,
        ) -> (i32, Option<SlotWrite16>, Vec<(u32, Upgrade16Regs)>) {
            let calls = std::cell::RefCell::new(Vec::new());
            let mut lookup_cb = |target, r| {
                calls.borrow_mut().push((target, r));
                regs(0x2000, 0xD1, 0xC1, 0xB1)
            };
            let mut validate_cb = |r: Upgrade16Regs| {
                calls.borrow_mut().push((SUB_4757B0, r));
                regs(validate_code, 0xD2, 0xC2, 0xB2)
            };
            let mut commit_cb = |r: Upgrade16Regs| {
                calls.borrow_mut().push((SUB_4C1A50, r));
                r
            };
            let out = if is_1f0 {
                sub_4731f0_upgrade(incoming, &mut lookup_cb, &mut validate_cb, &mut commit_cb)
            } else {
                sub_473120_upgrade(incoming, &mut lookup_cb, &mut validate_cb, &mut commit_cb)
            };
            (out.0, out.1, calls.into_inner())
        }

        for (offset, is_1f0) in [(804u32, false), (808u32, true)] {
            let incoming = regs(0x1000, 1, 0xAAAA, 0xBBBB);
            let (ret, store, calls) = run_slot(is_1f0, incoming, 0);
            assert_eq!(ret, 0);
            assert_eq!(
                store,
                Some(SlotWrite16 {
                    addr: 0x2000 + offset + 2,
                    value: 0xBBBB
                })
            );
            assert_eq!(calls.len(), 3);
            assert_eq!(calls[0], (SUB_4734F0, incoming));
            assert_eq!(
                calls[1],
                (SUB_4757B0, regs(0x1000, 0x2000 + offset + 2, 0xC1, 0xB1))
            );
            assert_eq!(calls[2], (SUB_4C1A50, regs(0, 0xD2, 0xC2, 0xB2)));

            // Failed validate: notification still runs, return becomes -1.
            let (ret, store, calls) = run_slot(is_1f0, incoming, 7);
            assert_eq!(ret, -1);
            assert!(store.is_some());
            assert_eq!(calls.len(), 3);
            assert_eq!(calls[2], (SUB_4C1A50, regs(7, 0xD2, 0xC2, 0xB2)));
        }

        // Invalid index: only the lookup call runs, no store.
        let mut only = Vec::new();
        let out = sub_473120_upgrade(
            regs(0x1000, 2, 0xAAAA, 0xBBBB),
            |target, r| {
                only.push((target, r));
                regs(0x2000, 0, 0, 0)
            },
            |_| panic!("invalid index must not validate"),
            |_| panic!("invalid index must not commit"),
        );
        assert_eq!(out, (-1, None));
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].0, SUB_4734F0);
    }

    #[test]
    fn upgrade16_473360_order_stack_bytes_signed_index_and_commit_gate() {
        let incoming = regs(0x1000, 1, 0x1111_2233, 0x4444_5522);
        let calls = std::cell::RefCell::new(Vec::new());
        let committed = Cell::new(false);
        let (ret, store) = sub_473360_upgrade(
            incoming,
            0x77,
            0x88,
            |target, r| {
                calls.borrow_mut().push((target, r));
                regs(0x2000, 0xD1, 0xC1, 0xB1)
            },
            |r| {
                calls.borrow_mut().push((SUB_4757B0, r));
                regs(0, 0xD2, 0xC2, 0xB2)
            },
            |r| {
                calls.borrow_mut().push((SUB_4C1A50, r));
                committed.set(true);
                r
            },
        );
        let calls = calls.into_inner();
        assert_eq!(ret, 0);
        assert!(committed.get());
        assert_eq!(
            store,
            Some(ByteQuad16 {
                addr: 0x2000 + 880 + 4,
                bytes: [0x22, 0x33, 0x77, 0x88]
            })
        );
        assert_eq!(
            calls,
            vec![
                (SUB_4734F0, incoming),
                (SUB_4757B0, regs(0x1000, 0x2004, 0xC1, 0xB1)),
                (SUB_4C1A50, regs(0, 0xD2, 0xC2, 0xB2)),
            ]
        );

        // Validate non-zero: return -1, store remains, commit is skipped.
        let mut commit_called = false;
        let (ret, store) = sub_473360_upgrade(
            regs(0x1000, 0, 0xAAAA_BB01, 0xCCCC_DD02),
            0x33,
            0x44,
            |_, _| regs(0x2000, 0, 0, 0),
            |_| regs(1, 0, 0, 0),
            |_| {
                commit_called = true;
                regs(0, 0, 0, 0)
            },
        );
        assert_eq!(ret, -1);
        assert!(!commit_called);
        assert_eq!(
            store,
            Some(ByteQuad16 {
                addr: 0x2000 + 880,
                bytes: [0x02, 0x01, 0x33, 0x44]
            })
        );

        // Negative and >1 indices fail after only the lookup.
        for index in [2u32, 0xFFFF_FFFF] {
            let mut lookup_calls = 0;
            let (ret, store) = sub_473360_upgrade(
                regs(0x1000, index, 0, 0),
                0,
                0,
                |_, _| {
                    lookup_calls += 1;
                    regs(0x2000, 0, 0, 0)
                },
                |_| panic!("invalid index must not validate"),
                |_| panic!("invalid index must not commit"),
            );
            assert_eq!((ret, store, lookup_calls), (-1, None, 1));
        }
    }

    #[test]
    fn upgrade16_488760_zeroes_28_bytes_and_appends_to_head_or_tail() {
        let mut list = U16List::default();
        let mut seen = Vec::new();
        let out = sub_488760_upgrade(0x1000, 0x55, &mut list, |alloc| {
            seen.push(alloc);
            None
        });
        assert_eq!(
            out,
            U16AppendOutcome {
                returned: 0,
                node: None,
                memset: None
            }
        );
        assert_eq!(list, U16List::default());
        assert_eq!(
            seen,
            vec![Alloc16 {
                site: SUB_488760_ALLOC_SITE,
                size: 28,
                kind: 0x10
            }]
        );

        let mut seen = Vec::new();
        let out = sub_488760_upgrade(0x1000, 0x55, &mut list, |alloc| {
            seen.push(alloc);
            Some(0x100)
        });
        assert_eq!(
            out,
            U16AppendOutcome {
                returned: 1,
                node: Some(0x100),
                memset: Some(U16Memset {
                    addr: 0x100,
                    value: 0,
                    len: 28
                })
            }
        );
        assert_eq!(list.head, Some(0x100));
        assert_eq!(list.next.get(&0x100), Some(&None));

        let out = sub_488760_upgrade(0x1000, 0x55, &mut list, |_| Some(0x200));
        assert_eq!(out.returned, 1);
        assert_eq!(list.head, Some(0x100));
        assert_eq!(list.next.get(&0x100), Some(&Some(0x200)));
        assert_eq!(list.next.get(&0x200), Some(&None));
        assert_eq!(list.next.len(), 2);
    }

    #[test]
    fn upgrade16_4887e0_creates_missing_head_and_next_then_skips_complete_lists() {
        fn alloc_from(
            values: &std::cell::RefCell<Vec<Option<u32>>>,
        ) -> impl FnMut(Alloc16) -> Option<u32> + '_ {
            move |_| {
                let mut v = values.borrow_mut();
                if v.is_empty() {
                    None
                } else {
                    v.remove(0)
                }
            }
        }

        // Empty list: allocate 0x100 as head and 0x200 as next; both get +16=15.
        let mut list = U16List::default();
        let queue = std::cell::RefCell::new(vec![Some(0x100), Some(0x200)]);
        let out = sub_4887e0_upgrade(0, 0, &mut list, alloc_from(&queue));
        assert_eq!(out.returned, 0);
        assert_eq!(out.appends.len(), 2);
        assert_eq!(out.writes_15, vec![(0x100, 15), (0x200, 15)]);
        assert_eq!(list.head, Some(0x100));
        assert_eq!(list.next.get(&0x100), Some(&Some(0x200)));
        assert_eq!(list.next.get(&0x200), Some(&None));
        assert!(queue.borrow().is_empty());

        // Head allocation failure: no head, no mark, return zero.
        let mut list = U16List::default();
        let queue = std::cell::RefCell::new(vec![None]);
        let out = sub_4887e0_upgrade(0, 0, &mut list, alloc_from(&queue));
        assert_eq!(out.returned, 0);
        assert_eq!(out.appends.len(), 1);
        assert!(out.writes_15.is_empty());
        assert_eq!(list.head, None);

        // Head succeeds, second allocation fails: head stays marked, next null.
        let mut list = U16List::default();
        let queue = std::cell::RefCell::new(vec![Some(0x100), None]);
        let out = sub_4887e0_upgrade(0, 0, &mut list, alloc_from(&queue));
        assert_eq!(out.appends.len(), 2);
        assert_eq!(out.writes_15, vec![(0x100, 15)]);
        assert_eq!(list.head, Some(0x100));
        assert_eq!(list.next.get(&0x100), Some(&None));

        // Existing head with next: no allocation, no mark.
        let mut list = U16List::default();
        list.head = Some(0x300);
        list.next.insert(0x300, Some(0x400));
        list.next.insert(0x400, None);
        let mut called = false;
        let out = sub_4887e0_upgrade(0, 0, &mut list, |_| {
            called = true;
            Some(0x999)
        });
        assert!(!called);
        assert!(out.appends.is_empty());
        assert!(out.writes_15.is_empty());
        assert_eq!(list.next.get(&0x300), Some(&Some(0x400)));

        // Existing head with null next: only the new node is marked.
        let mut list = U16List::default();
        list.head = Some(0x300);
        list.next.insert(0x300, None);
        let queue = std::cell::RefCell::new(vec![Some(0x500)]);
        let out = sub_4887e0_upgrade(0, 0, &mut list, alloc_from(&queue));
        assert_eq!(out.appends.len(), 1);
        assert_eq!(out.writes_15, vec![(0x500, 15)]);
        assert_eq!(list.next.get(&0x300), Some(&Some(0x500)));
    }

    #[test]
    fn upgrade16_4a7a60_calls_hook_before_reading_active_fields() {
        let entry = regs(0x1000, 0xDEAD, 0xCAFE, 0xBEEF);
        let mut fields = LayoutFields16 {
            word_6: 100,
            word_7: 50,
            word_21: 20,
            word_54: 5,
            word_61: 1,
            ..LayoutFields16::default()
        };
        let got = Cell::new(None);
        let ret = sub_4a7a60_upgrade(entry, &mut fields, |target, r, f| {
            got.set(Some((target, r)));
            // The hook mutates object fields; the layout reads must see these.
            f.word_21 = 30;
            f.word_54 = 7;
            f.word_6 = 200;
            f.word_7 = 60;
            0x7777
        });
        assert_eq!(ret, 0);
        assert_eq!(got.get(), Some((SUB_4A6B20, entry)));
        assert_eq!(fields.word_22, 16 * 7 + 5);
        assert_eq!(fields.word_20, 200 - 30);
        assert_eq!(fields.word_19, 60 + 17);
        assert_eq!(fields.word_21, 30);

        let mut fields = LayoutFields16 {
            word_6: 100,
            word_7: 50,
            word_21: 20,
            word_54: 5,
            word_61: 0,
            ..LayoutFields16::default()
        };
        let ret = sub_4a7a60_upgrade(entry, &mut fields, |_, _, _| {
            panic!("inactive layout must not call hook")
        });
        assert_eq!(ret, 0);
        assert_eq!(
            (
                fields.word_20,
                fields.word_19,
                fields.word_22,
                fields.word_21
            ),
            (90, 50, 27, 30)
        );
        assert_eq!(fields.word_20, fields.word_6.wrapping_sub(10));
    }

    #[test]
    fn upgrade16_4c6660_formats_literal_and_only_delivers_under_gate() {
        assert_eq!(SUB_4C6660_FORMAT, "%sghost.gst");
        assert_eq!(SUB_4C6660_FORMAT_ADDR, 0x0059_8DFD);
        let got_prefix = Cell::new(None);
        let delivered = std::cell::RefCell::new(String::new());
        let out = sub_4c6660_upgrade(
            0,
            1,
            |eax| {
                got_prefix.set(Some(eax));
                "C:/NFS4/".to_string()
            },
            |path| *delivered.borrow_mut() = path.to_string(),
        );
        assert_eq!(got_prefix.get(), Some(1));
        assert_eq!(out.as_deref(), Some("C:/NFS4/ghost.gst"));
        assert_eq!(&*delivered.borrow(), "C:/NFS4/ghost.gst");
        assert_eq!(SUB_4FC9D0, 0x004F_C9D0);
        assert_eq!(SUB_4C62F0, 0x004C_62F0);

        for (be4, be8) in [(1u32, 1u32), (0, 0)] {
            let called = Cell::new(false);
            let out = sub_4c6660_upgrade(
                be4,
                be8,
                |_| {
                    called.set(true);
                    String::new()
                },
                |_| called.set(true),
            );
            assert_eq!(out, None);
            assert!(!called.get());
        }
    }

    #[test]
    fn upgrade16_408380_cleanup_and_respawn_callbacks_and_return_count() {
        fn run(
            incoming: Upgrade16Regs,
            entity_ptrs: &[u32],
            respawn_rows: i32,
        ) -> (u32, Vec<(u32, Upgrade16Regs, [u32; 2])>) {
            let mut calls = Vec::new();
            let out = sub_408380_upgrade(incoming, entity_ptrs, respawn_rows, |target, r, s| {
                calls.push((target, r, s));
                match (target, r.eax) {
                    (_, 0x1000) => regs(0xAAAA, 0x1111, 0x2222, 0x3333),
                    (_, 0x2000) => regs(0xBBBB, 0x4444, 0x5555, 0x6666),
                    (SUB_407AA0, _) => regs(0xCCCC, 0x7777, 0x8888, 0x9999),
                    _ => regs(0xDDDD, 0xEE, 0xFF, 0x100),
                }
            });
            (out, calls)
        }

        let entry = regs(9, 8, 7, 6);
        let (out, calls) = run(entry, &[0x1000, 0x2000], 2);
        assert_eq!(out, 2);
        assert_eq!(calls.len(), 6);
        // First cleanup call: EDX was zeroed before the loop, ECX/EBX are entry.
        assert_eq!(calls[0], (SUB_407CD0, regs(0x1000, 0, 7, 6), [0, 0]));
        // Second call: EAX reloaded to the same ptr, other regs from first output.
        assert_eq!(
            calls[1],
            (SUB_407C60, regs(0x1000, 0x1111, 0x2222, 0x3333), [0, 0])
        );
        // Second entity: only EAX reloads to 0x2000, others from previous output.
        assert_eq!(
            calls[2],
            (SUB_407CD0, regs(0x2000, 0x1111, 0x2222, 0x3333), [0, 0])
        );
        assert_eq!(
            calls[3],
            (SUB_407C60, regs(0x2000, 0x4444, 0x5555, 0x6666), [0, 0])
        );
        // Respawn calls rebuild all four regs and pass stack [1, 0].
        assert_eq!(calls[4], (SUB_407AA0, regs(0, 1, 0x32, 0), [1, 0]));
        assert_eq!(calls[5], (SUB_407AA0, regs(0, 1, 0x32, 0), [1, 0]));

        let (out, calls) = run(entry, &[0x1000], 0);
        assert_eq!(out, 0);
        assert_eq!(calls.len(), 2);

        let (out, calls) = run(entry, &[0x1000], -3);
        assert_eq!(out, 0);
        assert_eq!(calls.len(), 2);
    }

    #[test]
    fn upgrade16_43ed10_and_47ef50_update_fields_and_flag_nodes_with_real_callbacks() {
        let entry = regs(0x5000, 0x11, 0x22, 0x33);
        let mut field8 = 0xEEEEu32;
        let mut called = false;
        let ret = sub_43ed10_upgrade(entry, None, 0xAAAA, &mut field8, 0, |_, _| {
            called = true;
            1
        });
        assert_eq!((ret, field8, called), (0x5000, 0xEEEE, false));

        let got = Cell::new(None);
        let ret = sub_43ed10_upgrade(
            entry,
            Some((0x6000, 0)),
            0xAAAA,
            &mut field8,
            0,
            |r, scale| {
                got.set(Some((r, scale.to_bits())));
                0x7777
            },
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(field8, 0xAAAA);
        assert_eq!(
            got.get(),
            Some((regs(0x5000, 0x6000 + 636, 0, 0x33), 0x4100_0000))
        );

        let got = Cell::new(None);
        let ret = sub_43ed10_upgrade(
            entry,
            Some((0x6000, 0x1234)),
            0xAAAA,
            &mut field8,
            1,
            |r, scale| {
                got.set(Some((r, scale.to_bits())));
                0x8888
            },
        );
        assert_eq!(ret, 0x8888);
        assert_eq!(field8, 0x1234);
        assert_eq!(
            got.get(),
            Some((regs(0x5000, 0x6000 + 636, 0x1234, 0x33), 0x4120_0000))
        );

        // sub_47EF50: two lookups with exact literal addresses and OR masks.
        let mut flags = [0u8, 0, 0x80];
        let mut lookups = Vec::new();
        let ret = sub_47ef50_upgrade(0x1000, 1, 2, &mut flags, |a1, address| {
            lookups.push((a1, address));
            if address == SUB_47EF50_AUDIOB_ADDR {
                Some(0)
            } else {
                Some(2)
            }
        });
        assert_eq!(ret, 0);
        assert_eq!(lookups, vec![(0x1000, 0x0059_5150), (0x1000, 0x0059_5157),]);
        assert_eq!(flags, [1, 0, 0x81]);
        assert_eq!(SUB_47EF50_AUDIOB_ADDR, 0x0059_5150);
        assert_eq!(SUB_47EF50_LOAD_ADDR, 0x0059_5157);

        // Gate false: both lookups run, no flag byte changes.
        let mut flags = [0u8, 0];
        let ret = sub_47ef50_upgrade(0x1000, 0, 1, &mut flags, |_, address| {
            Some(if address == SUB_47EF50_AUDIOB_ADDR {
                0
            } else {
                1
            })
        });
        assert_eq!((ret, flags), (0, [0, 0]));

        // Null lookup results: no write and still returns zero.
        let mut flags = [0x55u8];
        let ret = sub_47ef50_upgrade(0x1000, 1, 99, &mut flags, |_, _| None);
        assert_eq!((ret, flags), (0, [0x55]));
    }

    #[test]
    fn upgrade16_459e10_returns_old_bc_and_invokes_render_only_on_double_even_parity() {
        let entry = regs(0xDEAD, 0xBEEF, 0x7777, 0x8888);
        let mut counters = FrameCounters16::default();
        let mut render_calls = Vec::new();
        for step in 0..4 {
            let render = |target_regs: Upgrade16Regs| {
                render_calls.push(target_regs);
                0xABCD
            };
            let ret = sub_459e10_upgrade(entry, &mut counters, 0x9999, render);
            let expected = match step {
                0 => 0,
                1 => 1,
                2 => 2,
                _ => 0xABCD,
            };
            assert_eq!(ret, expected, "step {step}");
        }
        assert_eq!(
            counters,
            FrameCounters16 {
                dword_6813ac: 4,
                dword_6813bc: 4,
                dword_6813b0: 2,
                dword_6813b4: 1,
            }
        );
        assert_eq!(
            render_calls,
            vec![regs(0x0082_87A4, 0x9999, 0x7777, 0x8888)]
        );

        // Odd AC skips even the B0 increment.
        let mut counters = FrameCounters16 {
            dword_6813ac: 0,
            dword_6813bc: 9,
            dword_6813b0: 0,
            dword_6813b4: 0,
        };
        let ret = sub_459e10_upgrade(regs(0, 0, 0, 0), &mut counters, 0, |_| {
            panic!("odd AC must not render")
        });
        assert_eq!(ret, 9);
        assert_eq!(counters.dword_6813bc, 10);
        assert_eq!(counters.dword_6813b0, 0);
    }

    #[test]
    fn upgrade16_42cdf0_calls_release_then_clears_both_slots_and_returns_selector() {
        let entry = regs(3, 0xDEAD, 0xCAFE, 0xBEEF);
        let mut primary = 0x55u32 as i32;
        let mut secondary = 0x66i32;
        let mut count = 4u32;
        let got = Cell::new(None);
        let ret = sub_42cdf0_upgrade(entry, 1, &mut primary, &mut secondary, &mut count, |r| {
            got.set(Some(r));
        });
        assert_eq!(ret, 3);
        assert_eq!(got.get(), Some(regs(0x55, 5, 0xCAFE, 0xFFFF_FFFF)));
        assert_eq!((primary, secondary, count), (-1, -1, 3));

        for (active, selector, primary) in [(0u32, 1i32, 0x55i32), (1, -1, 0x55), (1, 4, -1)] {
            let mut primary = primary;
            let mut secondary = 0x66i32;
            let mut count = 4u32;
            let ret = sub_42cdf0_upgrade(
                regs(selector as u32, 0, 0, 0),
                active,
                &mut primary,
                &mut secondary,
                &mut count,
                |_| panic!("gate must skip release"),
            );
            assert_eq!(ret, selector);
            assert_eq!(secondary, 0x66);
            assert_eq!(count, 4);
        }
    }

    #[test]
    fn upgrade16_410290_flag_is_always_set_and_callback_eax_flows_into_second_call() {
        let entry = regs(0x1000, 0x11, 0x22, 0x33);
        let mut flags = 0xA4u8;
        let mut calls = Vec::new();
        let ret = sub_410290_upgrade(entry, &mut flags, 0x6000, 42, |target, r| {
            calls.push((target, r));
            if target == SUB_473410 {
                regs(7, 0xAA, 0xBB, 0xCC)
            } else {
                regs(0, 0xDD, 0xEE, 0xFF)
            }
        });
        assert_eq!(ret, 0x1000);
        assert_eq!(flags, 0xA5);
        assert_eq!(
            calls,
            vec![
                (SUB_473410, regs(42, 0x11, 0x22, 0x33)),
                (SUB_473030, regs(7, 0xAA, 0xBB, 0xCC)),
            ]
        );

        // State != 42 returns the pointer loaded from [a1+536], not a1.
        let mut flags = 0xFEu8;
        let mut calls = Vec::new();
        let ret = sub_410290_upgrade(entry, &mut flags, 0x6000, 41, |target, r| {
            calls.push((target, r));
            if target == SUB_473410 {
                regs(9, 0x10, 0x20, 0x30)
            } else {
                regs(0, 0x40, 0x50, 0x60)
            }
        });
        assert_eq!(ret, 0x6000);
        assert_eq!(flags, 0xFF);
        assert_eq!(calls[0], (SUB_473410, regs(41, 0x11, 0x22, 0x33)));
        assert_eq!(calls[1], (SUB_473030, regs(9, 0x10, 0x20, 0x30)));

        // Second callback non-zero leaves bit 0 set from the unconditional step.
        let mut flags = 0u8;
        let ret = sub_410290_upgrade(entry, &mut flags, 0x6000, 0, |target, r| {
            if target == SUB_473410 {
                r
            } else {
                regs(5, 0, 0, 0)
            }
        });
        assert_eq!((ret, flags), (0x6000, 1));
    }

    #[test]
    fn upgrade16_443d40_uses_constant_lookup_ids_and_fixed_registration_arguments() {
        let entry = regs(0x1000, 0x2000, 0x3333, 0x4444_000D);
        let mut premap_calls = Vec::new();
        let registered = Cell::new(None);
        let (ret, values) = sub_443d40_upgrade(
            entry,
            |id, r| {
                premap_calls.push((id, r));
                match id {
                    0x40C => regs(0xAAAA, 0x11, 0x12, 0x13),
                    0x2FB => regs(0xBBBB, 0x21, 0x22, 0x23),
                    0x2FC => regs(0xCCCC, 0x31, 0x32, 0x33),
                    _ => panic!("unexpected lookup id"),
                }
            },
            |r, stack| registered.set(Some((r, stack))),
        );
        assert_eq!(ret, 2);
        assert_eq!(values, [0xAAAA, 0xBBBB, 0xCCCC]);
        assert_eq!(
            premap_calls,
            vec![
                (0x40C, regs(0x40C, 0, 0x3333, 0x4444_000D)),
                (0x2FB, regs(0x2FB, 0x11, 0x12, 0x13)),
                (0x2FC, regs(0x2FC, 0x21, 0x22, 0x23)),
            ]
        );
        assert_eq!(
            registered.get(),
            Some((regs(1, 0x0066_1A4C, 0x0066_1A50, 2), [0, 1, 0, 0x0044_3A90]))
        );

        for (eax, edx, ebx) in [
            (0u32, 0x2000u32, 0x4444_000Du32),
            (0x1000, 0, 0x4444_000D),
            (0x1000, 0x2000, 0x4444_000C),
        ] {
            let (ret, values) = sub_443d40_upgrade(
                regs(eax, edx, 0, ebx),
                |_, _| panic!("gate rejection must not premap"),
                |_, _| panic!("gate rejection must not register"),
            );
            assert_eq!((ret, values), (0, [0, 0, 0]));
        }
    }
}
