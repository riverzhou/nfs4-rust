//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade10.md`.
//!
//! Every item replaces an existing `partial` row of
//! `docs/FUNCTION_ALIGNMENT.md` whose address is below `0x004D0000`.  The
//! bodies were re-read from `re/decompiled/all/*.c` and from the instruction
//! stream of `re/ida/bin/nfs4.exe` (image base `0x400000`).
//!
//! These are register-level wrappers.  The earlier partial models usually
//! passed only the C-level arguments and dropped the incoming `EAX/ECX/EDX/
//! EBX/ESI/EDI` values, the values pushed on the stack, callee register
//! preservation and some wrong calling conventions.  The closures below take
//! a mutable [`Sub10Regs`] snapshot so every call contract can be pinned
//! instruction for instruction.

#![allow(dead_code)]

/// The six general-purpose 32-bit registers live across a retail call.
///
/// `esp`/`ebp` only form the frame of these tiny wrappers and carry no
/// caller-visible argument here; the stack arguments of the two stdcall
/// callees are passed as separate closure parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub10Regs {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: u32,
    pub esi: u32,
    pub edi: u32,
}

impl Sub10Regs {
    /// Build a register snapshot in architectural order.
    pub const fn new(eax: u32, ecx: u32, edx: u32, ebx: u32, esi: u32, edi: u32) -> Self {
        Self {
            eax,
            ecx,
            edx,
            ebx,
            esi,
            edi,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004010A0 -- zero-EDX tail forward to sub_401060
// ---------------------------------------------------------------------------

/// Complete `sub_4010A0` (`0x004010A0`).
///
/// `push edx; ... xor edx, edx; call sub_401060; ... pop edx; retn`.
/// The callee therefore sees the incoming `EAX`, `ECX`, `EBX`, `ESI` and
/// `EDI` unchanged, but `EDX` is zero (not the incoming value).  The callee's
/// `EAX` result is the return value and the saved incoming `EDX` is restored
/// before `retn`.
pub fn sub_4010a0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let saved_edx = regs.edx;
    regs.edx = 0;
    let result = callee(regs);
    regs.edx = saved_edx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x004038A0 -- tail forward to sub_403430
// ---------------------------------------------------------------------------

/// Complete `sub_4038A0` (`0x004038A0`).
///
/// The wrapper only saves/reloads `EAX` around `call sub_403430`; it modifies
/// no register, so the callee receives the complete incoming register file
/// (`EAX = a1`) and its `EAX` result is returned unchanged.
pub fn sub_4038a0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x0040A2C0 -- tail forward to sub_40A1A0
// ---------------------------------------------------------------------------

/// Complete `sub_40A2C0` (`0x0040A2C0`).
///
/// `push ebp; mov ebp, esp; call sub_40A1A0; pop ebp; retn`.  There is no
/// argument setup at all: every incoming general register reaches the callee
/// unchanged and the callee's `EAX` result is returned.
pub fn sub_40a2c0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x0040CD10 -- tail forward to sub_40CD20
// ---------------------------------------------------------------------------

/// Complete `sub_40CD10` (`0x0040CD10`).
///
/// `push ebp; mov ebp, esp; call sub_40CD20; pop ebp; retn`: no register is
/// written before the call, so all six general registers are forwarded and
/// the callee result is the return value.
pub fn sub_40cd10_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x004160C0 -- sub_415FE0(a1, a2) then return a2
// ---------------------------------------------------------------------------

/// Complete `sub_4160C0` (`0x004160C0`).
///
/// The wrapper stores incoming `EAX`/`EDX`, loads them back into
/// `EAX`/`EDX` respectively for `call sub_415FE0`, and keeps the other
/// registers untouched.  After the call it ignores the callee result and
/// returns the saved `EDX` (`a2`) in `EAX`; the dead stack increment/store
/// instructions at `0x4160D7..0x4160EE` only touch locals.
pub fn sub_4160c0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> u32 {
    let a1 = regs.eax;
    let a2 = regs.edx;
    regs.eax = a1;
    regs.edx = a2;
    let _ignored = callee(regs);
    regs.eax = a2;
    a2
}

// ---------------------------------------------------------------------------
// 0x0041FDD0 -- sub_41FD40(a2) then return a1
// ---------------------------------------------------------------------------

/// Complete `sub_41FDD0` (`0x0041FDD0`).
///
/// `mov [ebp+var_8], eax; call sub_41FD40; mov eax, [ebp+var_8]`.  No
/// register is loaded before the call, so the callee receives the complete
/// incoming register file; `ECX` is the `__thiscall` `this` (`a2`) while the
/// wrapper's `a1` is in `EAX`.  The wrapper always returns the saved `a1`,
/// ignoring whatever the callee leaves in `EAX`.
pub fn sub_41fdd0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs)) -> u32 {
    let a1 = regs.eax;
    callee(regs);
    regs.eax = a1;
    a1
}

// ---------------------------------------------------------------------------
// 0x00432780 -- sub_548660(total, a1, a3, a2), total += a2, return a2
// ---------------------------------------------------------------------------

/// Complete `sub_432780` (`0x00432780`).
///
/// The disassembly builds the four register arguments of `sub_548660` as
/// `EAX = dword_64F1AC` (the old total), `EDX = a1` (incoming `EAX`),
/// `ECX = a3` (incoming `ECX`) and `EBX = a2` (incoming `EDX`).  The callee
/// runs before the accumulator is updated.  Afterwards the wrapper adds `a2`
/// to `dword_64F1AC`, restores the caller's `EBX` (it was saved with
/// `push ebx`), and returns `a2`; the callee return value is discarded.
pub fn sub_432780_upgrade(
    regs: &mut Sub10Regs,
    total: &mut i32,
    callee: impl FnOnce(&mut Sub10Regs) -> i32,
) -> i32 {
    let a1 = regs.eax;
    let a2 = regs.edx as i32;
    let a3 = regs.ecx;
    let saved_ebx = regs.ebx;
    regs.eax = *total as u32;
    regs.edx = a1;
    regs.ecx = a3;
    regs.ebx = a2 as u32;
    let _ignored = callee(regs);
    *total = (*total).wrapping_add(a2);
    regs.ebx = saved_ebx;
    regs.eax = a2 as u32;
    a2
}

// ---------------------------------------------------------------------------
// 0x00448520 -- indirect call through *(a1 + 0x588)
// ---------------------------------------------------------------------------

/// Complete `sub_448520` (`0x00448520`).
///
/// `mov [ebp+var_4], eax; mov eax, [ebp+var_4]; mov edx, [ebp+var_4];
/// call dword ptr [edx+588h]`.  The indirect target is the dword stored at
/// `a1 + 0x588`; it receives `EAX = EDX = a1` plus the incoming `ECX`, `EBX`,
/// `ESI` and `EDI`.  `EDX` was pushed at entry and is restored after the
/// call, while the callback result is returned in `EAX`.
pub fn sub_448520_upgrade(
    regs: &mut Sub10Regs,
    callback_at_588: impl FnOnce(&mut Sub10Regs) -> i32,
) -> i32 {
    let a1 = regs.eax;
    let saved_edx = regs.edx;
    regs.eax = a1;
    regs.edx = a1;
    let result = callback_at_588(regs);
    regs.edx = saved_edx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x0044F0E0 -- tail forward to sub_445C30
// ---------------------------------------------------------------------------

/// Complete `sub_44F0E0` (`0x0044F0E0`).
///
/// The wrapper is a bare `call sub_445C30`.  `sub_445C30` is `__thiscall`,
/// so its `this` arrives in `ECX`; the wrapper does not rewrite `ECX` (or any
/// other register), and forwards the callee result unchanged.
pub fn sub_44f0e0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x004512C0 -- sub_450D70(3, a1, a2)
// ---------------------------------------------------------------------------

/// Complete `sub_4512C0` (`0x004512C0`).
///
/// `push edx; mov [ebp+var_4], eax; mov edx, [ebp+var_4]; mov eax, 3;
/// call sub_450D70; ... pop edx; retn`.  `sub_450D70` receives opcode 3 in
/// `EAX`, `a1` (incoming `EAX`) in `EDX`, `a2` (incoming `ECX`) in `ECX`, and
/// the incoming `EBX/ESI/EDI`; the caller's `EDX` is restored after the call.
pub fn sub_4512c0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let a1 = regs.eax;
    let saved_edx = regs.edx;
    regs.eax = 3;
    regs.edx = a1;
    let result = callee(regs);
    regs.edx = saved_edx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x00451320 -- sub_450D70(1, a1, a2)
// ---------------------------------------------------------------------------

/// Complete `sub_451320` (`0x00451320`).
///
/// Same instruction sequence as `sub_4512C0` with `mov eax, 1` at
/// `0x45132D`; the callee therefore receives opcode 1 in `EAX`, `a1` in
/// `EDX`, `a2` in `ECX` and the remaining incoming registers.
pub fn sub_451320_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let a1 = regs.eax;
    let saved_edx = regs.edx;
    regs.eax = 1;
    regs.edx = a1;
    let result = callee(regs);
    regs.edx = saved_edx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x00453580 -- signed lookup then sub_530080, 64-bit result
// ---------------------------------------------------------------------------

/// Complete `sub_453580` (`0x00453580`).
///
/// The machine bytes at `0x45358C` are `8b 04 45 86 07 5b 00`, i.e.
/// `mov eax, dword ptr [eax*2 + 0x5B0786]` followed by `sar eax, 16h`.
/// This is exactly a sign-extended read of the half-word table at
/// `0x5B0788 + 2*index`.  The six IDA half-words are `514, 515, 516, 517,
/// 518, 519, 520, 0, 322, 339, 334, 0`.  `lookup_words[index]` is passed in
/// `EAX` to `sub_530080`; `ECX` (the callee's `a2`), `EDX`, `EBX`, `ESI` and
/// `EDI` keep their incoming values.  The callee's `EDX:EAX` pair is returned
/// as the wrapper's 64-bit result.
pub fn sub_453580_upgrade(
    regs: &mut Sub10Regs,
    lookup_words: &[i16],
    callee: impl FnOnce(&mut Sub10Regs) -> i64,
) -> i64 {
    let index = regs.eax as usize;
    regs.eax = i32::from(lookup_words[index]) as u32;
    let result = callee(regs);
    regs.eax = result as u32;
    regs.edx = (result >> 32) as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x0045FC90 -- sub_536A10(global>>16, a1-3, a2+1)
// ---------------------------------------------------------------------------

/// Complete `sub_45FC90` (`0x0045FC90`).
///
/// The real argument convention is `a1` in `EAX` and `a2` in `EDX` (the C
/// header's `ecx` annotation is wrong; `ECX` is merely forwarded untouched).
/// `mov eax, ds:dword_68175C; sar eax, 16h` supplies the first register;
/// `EDX = a1 - 3`; `EBX = a2 + 1`; then `call sub_536A10`.  `EBX` was saved
/// with `push ebx` and is restored after the call; the callee result is
/// returned.
pub fn sub_45fc90_upgrade(
    regs: &mut Sub10Regs,
    dword_68175c: u32,
    callee: impl FnOnce(&mut Sub10Regs) -> i32,
) -> i32 {
    let a1 = regs.eax;
    let a2 = regs.edx;
    let saved_ebx = regs.ebx;
    regs.eax = ((dword_68175c as i32) >> 16) as u32;
    regs.edx = a1.wrapping_sub(3);
    regs.ebx = a2.wrapping_add(1);
    let result = callee(regs);
    regs.ebx = saved_ebx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x0045FCC0 -- two stdcall sub_537950 calls with five register arguments
// ---------------------------------------------------------------------------

/// Complete `sub_45FCC0` (`0x0045FCC0`).
///
/// Two `sub_537950` calls (callee ends in `retn 4`, so the stack argument is
/// callee-cleaned) are made with:
/// 1. `EAX = dword_681720 + 0x113`, `EDX = 0x18A`, `ECX = 0x0F`,
///    `EBX = 0x153`, stack argument `0xFF004B5A`;
/// 2. `EAX = dword_681720 + 0x114`, `EDX = 0x18B`, `ECX = 0x0D`,
///    `EBX = 0x151`, stack argument `0xFFFFFFFF`.
///
/// `ESI`/`EDI` are never touched.  The first result is discarded, the second
/// is returned.  The wrapper saved `EBX`, `ECX` and `EDX` at entry and
/// restores all three after the second call.
pub fn sub_45fcc0_upgrade(
    regs: &mut Sub10Regs,
    dword_681720: u32,
    mut callee: impl FnMut(&mut Sub10Regs, u32) -> i32,
) -> i32 {
    let saved_ecx = regs.ecx;
    let saved_edx = regs.edx;
    let saved_ebx = regs.ebx;
    regs.eax = dword_681720.wrapping_add(0x113);
    regs.edx = 0x18A;
    regs.ecx = 0x0F;
    regs.ebx = 0x153;
    let _first = callee(regs, 0xFF00_4B5A);
    regs.eax = dword_681720.wrapping_add(0x114);
    regs.edx = 0x18B;
    regs.ecx = 0x0D;
    regs.ebx = 0x151;
    let second = callee(regs, 0xFFFF_FFFF);
    regs.ecx = saved_ecx;
    regs.edx = saved_edx;
    regs.ebx = saved_ebx;
    regs.eax = second as u32;
    second
}

// ---------------------------------------------------------------------------
// 0x00464450 -- sub_476B20(); sub_464200(a1); return 0
// ---------------------------------------------------------------------------

/// Complete `sub_464450` (`0x00464450`).
///
/// Incoming `EAX` (`a1`) is saved to a local before `call sub_476B20`, so
/// the first callee already receives `EAX = a1` (not zero).  After that call
/// the wrapper reloads `EAX = a1` and calls `sub_464200`; `ECX`/`EDX` are not
/// reloaded, so those two registers are whatever the first callee left.
/// `xor eax, eax` before `retn` makes the return value always zero.
pub fn sub_464450_upgrade(
    regs: &mut Sub10Regs,
    mut before: impl FnMut(&mut Sub10Regs),
    mut after: impl FnMut(&mut Sub10Regs),
) -> i32 {
    let a1 = regs.eax;
    before(regs);
    regs.eax = a1;
    after(regs);
    regs.eax = 0;
    0
}

// ---------------------------------------------------------------------------
// 0x0046CF60 -- two indirect stdcall callbacks (0, 2), restoring ECX/EDX
// ---------------------------------------------------------------------------

/// Complete `sub_46CF60` (`0x0046CF60`).
///
/// `push ecx; push edx; ... push 0; call ds:dword_9E7FE8; push 2;
/// call ds:dword_9E7FDC; pop edx; pop ecx; retn`.  The first indirect callee
/// sees the incoming `EAX/ECX/EDX/EBX/ESI/EDI` plus stack argument 0.  The
/// second sees the first callee's `EAX` result (nothing reloads `EAX`), the
/// `ECX`/`EDX` left by the first callee, and stack argument 2.  Only the
/// return value of the second call is returned and the saved incoming
/// `ECX`/`EDX` are popped back at the end.
pub fn sub_46cf60_upgrade(
    regs: &mut Sub10Regs,
    mut first: impl FnMut(&mut Sub10Regs, u32) -> i32,
    mut second: impl FnMut(&mut Sub10Regs, u32) -> i32,
) -> i32 {
    let saved_ecx = regs.ecx;
    let saved_edx = regs.edx;
    let first_result = first(regs, 0);
    regs.eax = first_result as u32;
    let second_result = second(regs, 2);
    regs.ecx = saved_ecx;
    regs.edx = saved_edx;
    regs.eax = second_result as u32;
    second_result
}

// ---------------------------------------------------------------------------
// 0x0046C7F0 -- sub_469170(record+8, record+12), return record[0]
// ---------------------------------------------------------------------------

/// The three dwords read by `sub_46C7F0` from its record pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46c7f0Record {
    /// Returned after the call (`record + 0`).
    pub field_0: u32,
    /// First callee register, loaded into `EAX` (`record + 8`).
    pub field_8: u32,
    /// Second callee register, loaded into `EDX` (`record + 0x0C`).
    pub field_12: u32,
}

/// Complete `sub_46C7F0` (`0x0046C7F0`).
///
/// `push edx` saves the caller's `EDX`; then
/// `mov edx, [eax+0Ch]; mov eax, [eax+8]; call sub_469170` sets `EAX` and
/// `EDX` from the record while `ECX/EBX/ESI/EDI` keep their incoming values.
/// The callee result is ignored; `mov eax, [record];` returns `field_0` and
/// the final `pop edx` restores the entry `EDX`.
pub fn sub_46c7f0_upgrade(
    regs: &mut Sub10Regs,
    record: &Sub46c7f0Record,
    callee: impl FnOnce(&mut Sub10Regs) -> u32,
) -> u32 {
    let saved_edx = regs.edx;
    regs.eax = record.field_8;
    regs.edx = record.field_12;
    let _ignored = callee(regs);
    regs.eax = record.field_0;
    regs.edx = saved_edx;
    record.field_0
}

// ---------------------------------------------------------------------------
// 0x0046FB70 -- sub_46FBA0(dword_5B2C4C), return a1
// ---------------------------------------------------------------------------

/// Complete `sub_46FB70` (`0x0046FB70`).
///
/// Saves incoming `EAX` (`a1`), loads `EAX = dword_5B2C4C` for
/// `call sub_46FBA0`, then reloads `EAX = a1` and returns it.  The other five
/// incoming registers reach the callee unchanged; the callee's `EAX` result
/// is discarded.
pub fn sub_46fb70_upgrade(
    regs: &mut Sub10Regs,
    dword_5b2c4c: u32,
    callee: impl FnOnce(&mut Sub10Regs) -> u32,
) -> u32 {
    let a1 = regs.eax;
    regs.eax = dword_5b2c4c;
    let _ignored = callee(regs);
    regs.eax = a1;
    a1
}

// ---------------------------------------------------------------------------
// 0x0046FBF0 -- sub_46FC20(dword_5B2C84), return a1
// ---------------------------------------------------------------------------

/// Complete `sub_46FBF0` (`0x0046FBF0`).
///
/// Identical shape to `sub_46FB70`, but loads `EAX = dword_5B2C84` and calls
/// `sub_46FC20` at `0x0046FBFE`.  It returns the saved incoming `EAX`.
pub fn sub_46fbf0_upgrade(
    regs: &mut Sub10Regs,
    dword_5b2c84: u32,
    callee: impl FnOnce(&mut Sub10Regs) -> u32,
) -> u32 {
    let a1 = regs.eax;
    regs.eax = dword_5b2c84;
    let _ignored = callee(regs);
    regs.eax = a1;
    a1
}

// ---------------------------------------------------------------------------
// 0x0046FC70 -- sub_46FCA0(dword_5B2CBC), return a1
// ---------------------------------------------------------------------------

/// Complete `sub_46FC70` (`0x0046FC70`).
///
/// Loads `EAX = dword_5B2CBC` for `call sub_46FCA0` at `0x0046FC7E`, then
/// reloads and returns the saved incoming `EAX`.  All other incoming
/// registers are passed through to the callee.
pub fn sub_46fc70_upgrade(
    regs: &mut Sub10Regs,
    dword_5b2cbc: u32,
    callee: impl FnOnce(&mut Sub10Regs) -> u32,
) -> u32 {
    let a1 = regs.eax;
    regs.eax = dword_5b2cbc;
    let _ignored = callee(regs);
    regs.eax = a1;
    a1
}

// ---------------------------------------------------------------------------
// 0x0046FD90 -- sub_46FAC0() then return 0
// ---------------------------------------------------------------------------

/// Complete `sub_46FD90` (`0x0046FD90`).
///
/// Saves `EAX` in a local but never reloads it; `call sub_46FAC0` therefore
/// receives the full incoming register file (including `EAX = a1`).
/// `xor eax, eax` after the call makes the return value always zero.
pub fn sub_46fd90_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let _ignored = callee(regs);
    regs.eax = 0;
    0
}

// ---------------------------------------------------------------------------
// 0x004731D0 -- sub_473580(a1, a2 + 0x1F)
// ---------------------------------------------------------------------------

/// Complete `sub_4731D0` (`0x004731D0`).
///
/// `mov [ebp+var_8], eax; mov [ebp+var_4], edx; mov edx, [ebp+var_4];
/// add edx, 1Fh; mov eax, [ebp+var_8]; call sub_473580`.  Both arguments are
/// forwarded unchanged except that `EDX` becomes `a2 + 0x1F`; `ECX`, `EBX`,
/// `ESI` and `EDI` are untouched.  The callee result is returned.
pub fn sub_4731d0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let a1 = regs.eax;
    let a2 = regs.edx;
    regs.eax = a1;
    regs.edx = a2.wrapping_add(0x1F);
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x004739E0 -- tail forward to sub_452030
// ---------------------------------------------------------------------------

/// Complete `sub_4739E0` (`0x004739E0`).
///
/// Saves/reloads `EAX` and executes `call sub_452030`; every incoming
/// register is passed through unchanged and the callee's `EAX` result is
/// returned.
pub fn sub_4739e0_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let result = callee(regs);
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x00475E70 -- sub_475E20(a1, 0), restoring EDX
// ---------------------------------------------------------------------------

/// Complete `sub_475E70` (`0x00475E70`).
///
/// `push edx; mov [ebp+var_4], eax; mov eax, [ebp+var_4]; xor edx, edx;
/// call sub_475E20; ... pop edx; retn`.  The callee gets `EAX = a1`,
/// `EDX = 0` (the incoming `EDX` is overwritten), and the incoming
/// `ECX/EBX/ESI/EDI`; the saved `EDX` is restored after the call and the
/// callee result is returned.
pub fn sub_475e70_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> i32) -> i32 {
    let saved_edx = regs.edx;
    regs.edx = 0;
    let result = callee(regs);
    regs.edx = saved_edx;
    regs.eax = result as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x00472530 -- sub_4724C0(a1, a2, 4) returning the x87 ST0 value
// ---------------------------------------------------------------------------

/// Complete `sub_472530` (`0x00472530`).
///
/// Saves incoming `EAX`/`EDX`, loads `EBX = 4` (`mov ebx, 4` at `0x472543`)
/// and calls `sub_4724C0` with `EAX = a1`, `EDX = a2`, `EBX = 4`; `ECX`,
/// `ESI` and `EDI` are untouched.  `sub_4724C0` returns its result in x87
/// `ST0`; the wrapper executes `fstp dword ptr [ebp+var_4]` followed by
/// `fld dword ptr [ebp+var_4]`, so the returned `ST0` value is the f32
/// rounding of the callee's `ST0` (not an `EAX` integer cast).  `EBX` is
/// restored after the call.
pub fn sub_472530_upgrade(regs: &mut Sub10Regs, callee: impl FnOnce(&mut Sub10Regs) -> f32) -> f32 {
    let saved_ebx = regs.ebx;
    let a1 = regs.eax;
    let a2 = regs.edx;
    regs.eax = a1;
    regs.edx = a2;
    regs.ebx = 4;
    let result = callee(regs);
    regs.ebx = saved_ebx;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canary() -> Sub10Regs {
        Sub10Regs::new(
            0x1111_1111,
            0x2222_2222,
            0x3333_3333,
            0x4444_4444,
            0x5555_5555,
            0x6666_6666,
        )
    }

    #[test]
    fn upgrade10_sub_4010a0_forces_zero_edx_and_restores_it() {
        let mut regs = canary();
        let mut seen = None;
        let out = sub_4010a0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            0x1234_5678
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0x1111_1111);
        assert_eq!(seen.ecx, 0x2222_2222);
        assert_eq!(seen.edx, 0);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0x1234_5678);
        assert_eq!(regs.eax, 0x1234_5678);
        assert_eq!(regs.edx, 0x3333_3333);
    }

    #[test]
    fn upgrade10_sub_4038a0_forwards_whole_register_file() {
        let mut regs = canary();
        let mut seen = None;
        let out = sub_4038a0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            0x0A0B_0C0D
        });
        assert_eq!(seen.unwrap(), canary());
        assert_eq!(out, 0x0A0B_0C0D);
        assert_eq!(regs.eax, 0x0A0B_0C0D);
    }

    #[test]
    fn upgrade10_sub_40a2c0_forwards_whole_register_file() {
        let mut regs = canary();
        let mut seen = None;
        let out = sub_40a2c0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            -9i32
        });
        assert_eq!(seen.unwrap(), canary());
        assert_eq!(out, -9);
        assert_eq!(regs.eax, (-9i32) as u32);
    }

    #[test]
    fn upgrade10_sub_40cd10_forwards_whole_register_file() {
        let mut regs = canary();
        let mut seen = None;
        let out = sub_40cd10_upgrade(&mut regs, |r| {
            seen = Some(*r);
            0x00C0_FFEEu32 as i32
        });
        assert_eq!(seen.unwrap(), canary());
        assert_eq!(out as u32, 0x00C0_FFEE);
    }

    #[test]
    fn upgrade10_sub_4160c0_returns_a2_after_full_register_call() {
        let mut regs = canary();
        regs.eax = 0x55;
        regs.edx = 0x66;
        let before = regs;
        let mut seen = None;
        let out = sub_4160c0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            r.ecx = 0xDEAD;
            r.edx = 0xBEEF;
            0x7777
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0x55);
        assert_eq!(seen.edx, 0x66);
        assert_eq!(seen.ecx, before.ecx);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0x66);
        assert_eq!(regs.eax, 0x66);
        // The wrapper does not reload ECX/EDX after the callee.
        assert_eq!(regs.ecx, 0xDEAD);
        assert_eq!(regs.edx, 0xBEEF);
    }

    #[test]
    fn upgrade10_sub_41fdd0_calls_41fd40_with_unchanged_registers() {
        let mut regs = canary();
        regs.eax = 0x1234_5678;
        regs.ecx = 0xABCD;
        let before = regs;
        let mut seen = None;
        let out = sub_41fdd0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            r.edx = 0x9999;
        });
        assert_eq!(seen.unwrap(), before);
        assert_eq!(out, 0x1234_5678);
        assert_eq!(regs.eax, 0x1234_5678);
        assert_eq!(regs.edx, 0x9999);
    }

    #[test]
    fn upgrade10_sub_432780_permutes_four_registers_before_accumulating() {
        let mut regs = Sub10Regs::new(
            0x0000_1111,
            0x0000_2222,
            0x0000_3333,
            0x0000_4444,
            0x0000_5555,
            0x0000_6666,
        );
        let mut total = -1i32;
        let mut seen = None;
        let out = sub_432780_upgrade(&mut regs, &mut total, |r| {
            seen = Some(*r);
            0x0BAD_F00D
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xFFFF_FFFF);
        assert_eq!(seen.edx, 0x0000_1111);
        assert_eq!(seen.ecx, 0x0000_2222);
        assert_eq!(seen.ebx, 0x0000_3333);
        assert_eq!(seen.esi, 0x0000_5555);
        assert_eq!(seen.edi, 0x0000_6666);
        assert_eq!(out, 0x0000_3333);
        assert_eq!(total, 0x0000_3332);
        assert_eq!(regs.ebx, 0x0000_4444);
        assert_eq!(regs.eax, 0x0000_3333);
    }

    #[test]
    fn upgrade10_sub_448520_uses_a1_in_eax_edx_and_restores_edx() {
        let mut regs = Sub10Regs::new(0xABCD, 0x1234, 0x9999, 0x5555, 0x6666, 0x7777);
        let orig_edx = regs.edx;
        let mut seen = None;
        let out = sub_448520_upgrade(&mut regs, |r| {
            seen = Some(*r);
            -5
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xABCD);
        assert_eq!(seen.edx, 0xABCD);
        assert_eq!(seen.ecx, 0x1234);
        assert_eq!(seen.ebx, 0x5555);
        assert_eq!(seen.esi, 0x6666);
        assert_eq!(seen.edi, 0x7777);
        assert_eq!(out, -5);
        assert_eq!(regs.edx, orig_edx);
        assert_eq!(regs.eax, (-5i32) as u32);
    }

    #[test]
    fn upgrade10_sub_44f0e0_passes_ecx_this_unchanged() {
        let mut regs = canary();
        regs.ecx = 0x9999;
        let before = regs;
        let mut seen = None;
        let out = sub_44f0e0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            16
        });
        assert_eq!(seen.unwrap(), before);
        assert_eq!(seen.unwrap().ecx, 0x9999);
        assert_eq!(out, 16);
    }

    #[test]
    fn upgrade10_sub_4512c0_loads_opcode_3_and_a1_into_edx() {
        let mut regs = Sub10Regs::new(0xCAFE, 0x77, 0x9999, 0xBBBB, 0xCCCC, 0xDDDD);
        let orig_edx = regs.edx;
        let mut seen = None;
        let out = sub_4512c0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            0x1234
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 3);
        assert_eq!(seen.edx, 0xCAFE);
        assert_eq!(seen.ecx, 0x77);
        assert_eq!(seen.ebx, 0xBBBB);
        assert_eq!(seen.esi, 0xCCCC);
        assert_eq!(seen.edi, 0xDDDD);
        assert_eq!(out, 0x1234);
        assert_eq!(regs.edx, orig_edx);
    }

    #[test]
    fn upgrade10_sub_451320_loads_opcode_1_and_a1_into_edx() {
        let mut regs = Sub10Regs::new(0xBEEF, 0x78, 0x9999, 0xAAAA, 0xBBBB, 0xCCCC);
        let orig_edx = regs.edx;
        let mut seen = None;
        let out = sub_451320_upgrade(&mut regs, |r| {
            seen = Some(*r);
            -77
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 1);
        assert_eq!(seen.edx, 0xBEEF);
        assert_eq!(seen.ecx, 0x78);
        assert_eq!(seen.ebx, 0xAAAA);
        assert_eq!(seen.esi, 0xBBBB);
        assert_eq!(seen.edi, 0xCCCC);
        assert_eq!(out, -77);
        assert_eq!(regs.edx, orig_edx);
    }

    #[test]
    fn upgrade10_sub_453580_reads_signed_halfwords_and_returns_i64() {
        let words: [i16; 12] = [514, 515, 516, 517, 518, 519, 520, 0, 322, 339, 334, 0];
        let mut regs = Sub10Regs::new(9, 0x77, 0x8888, 0x4444, 0x5555, 0x6666);
        let mut seen = None;
        let out = sub_453580_upgrade(&mut regs, &words, |r| {
            seen = Some(*r);
            0x0000_0001_0000_0002i64
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 339);
        assert_eq!(seen.ecx, 0x77);
        assert_eq!(seen.edx, 0x8888);
        assert_eq!(seen.ebx, 0x4444);
        assert_eq!(seen.esi, 0x5555);
        assert_eq!(seen.edi, 0x6666);
        assert_eq!(out, 0x0000_0001_0000_0002);
        assert_eq!(regs.eax, 2);
        assert_eq!(regs.edx, 1);

        let mut index_results = Vec::new();
        for index in 0..words.len() as u32 {
            let mut probe = Sub10Regs::new(index, 0, 0, 0, 0, 0);
            sub_453580_upgrade(&mut probe, &words, |r| {
                index_results.push(r.eax);
                0
            });
        }
        assert_eq!(
            index_results,
            [514, 515, 516, 517, 518, 519, 520, 0, 322, 339, 334, 0]
        );

        let mut negative = Sub10Regs::new(0, 0, 0, 0, 0, 0);
        let mut negative_eax = None;
        sub_453580_upgrade(&mut negative, &[-2i16], |r| {
            negative_eax = Some(r.eax);
            0
        });
        assert_eq!(negative_eax, Some(0xFFFF_FFFE));
    }

    #[test]
    fn upgrade10_sub_45fc90_uses_global_high_word_and_ebx_a2_plus_one() {
        let mut regs = Sub10Regs::new(0x10, 0x77, 0x20, 0x4444, 0x5555, 0x6666);
        let mut seen = None;
        let out = sub_45fc90_upgrade(&mut regs, 0x1234_5678, |r| {
            seen = Some(*r);
            0x3333
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0x1234);
        assert_eq!(seen.edx, 0x0D);
        assert_eq!(seen.ebx, 0x21);
        assert_eq!(seen.ecx, 0x77);
        assert_eq!(seen.esi, 0x5555);
        assert_eq!(seen.edi, 0x6666);
        assert_eq!(out, 0x3333);
        assert_eq!(regs.ebx, 0x4444);

        let mut negative = Sub10Regs::new(3, 0, 0, 0, 0, 0);
        let mut negative_eax = None;
        sub_45fc90_upgrade(&mut negative, 0xFFFF_FFFF, |r| {
            negative_eax = Some(r.eax);
            0
        });
        assert_eq!(negative_eax, Some(0xFFFF_FFFF));
    }

    #[test]
    fn upgrade10_sub_45fcc0_pins_both_five_parameter_calls() {
        let mut regs = Sub10Regs::new(0xAAAA, 0xC1, 0xD2, 0xB3, 0x5555, 0x6666);
        let mut calls = Vec::new();
        let out = sub_45fcc0_upgrade(&mut regs, 0x0010_0000, |r, stack| {
            calls.push((*r, stack));
            100 + calls.len() as i32
        });
        assert_eq!(calls.len(), 2);
        let (first, first_stack) = calls[0];
        assert_eq!(first.eax, 0x0010_0113);
        assert_eq!(first.edx, 0x18A);
        assert_eq!(first.ecx, 0x0F);
        assert_eq!(first.ebx, 0x153);
        assert_eq!(first.esi, 0x5555);
        assert_eq!(first.edi, 0x6666);
        assert_eq!(first_stack, 0xFF00_4B5A);
        let (second, second_stack) = calls[1];
        assert_eq!(second.eax, 0x0010_0114);
        assert_eq!(second.edx, 0x18B);
        assert_eq!(second.ecx, 0x0D);
        assert_eq!(second.ebx, 0x151);
        assert_eq!(second.esi, 0x5555);
        assert_eq!(second.edi, 0x6666);
        assert_eq!(second_stack, 0xFFFF_FFFF);
        assert_eq!(out, 102);
        assert_eq!(regs.eax, 102);
        assert_eq!(regs.ecx, 0xC1);
        assert_eq!(regs.edx, 0xD2);
        assert_eq!(regs.ebx, 0xB3);
    }

    #[test]
    fn upgrade10_sub_464450_reloads_eax_a1_for_the_second_callee() {
        let mut regs = canary();
        regs.eax = 0x900;
        let mut before_seen = None;
        let mut after_seen = None;
        let out = sub_464450_upgrade(
            &mut regs,
            |r| {
                before_seen = Some(*r);
                r.eax = 0xBAD;
                r.edx = 0xCAFE;
            },
            |r| {
                after_seen = Some(*r);
                r.eax = 0x7777;
            },
        );
        let before_seen = before_seen.unwrap();
        assert_eq!(before_seen.eax, 0x900);
        assert_eq!(before_seen.ecx, 0x2222_2222);
        assert_eq!(before_seen.edx, 0x3333_3333);
        assert_eq!(before_seen.ebx, 0x4444_4444);
        let after_seen = after_seen.unwrap();
        assert_eq!(after_seen.eax, 0x900);
        assert_eq!(after_seen.edx, 0xCAFE);
        assert_eq!(after_seen.ecx, 0x2222_2222);
        assert_eq!(out, 0);
        assert_eq!(regs.eax, 0);
    }

    #[test]
    fn upgrade10_sub_46cf60_runs_two_stdcall_callbacks_and_restores_ecx_edx() {
        let mut regs = Sub10Regs::new(0xA1, 0xC1, 0xD1, 0xE1, 0x5151, 0x6161);
        let log = std::cell::RefCell::new(Vec::new());
        let out = sub_46cf60_upgrade(
            &mut regs,
            |r, arg| {
                log.borrow_mut().push((*r, arg));
                r.ecx = 0xCAFE;
                r.edx = 0xBEEF;
                0x1111_0001
            },
            |r, arg| {
                log.borrow_mut().push((*r, arg));
                0x2222_0002
            },
        );
        let log = log.into_inner();
        assert_eq!(log.len(), 2);
        assert_eq!(log[0].1, 0);
        assert_eq!(
            log[0].0,
            Sub10Regs::new(0xA1, 0xC1, 0xD1, 0xE1, 0x5151, 0x6161)
        );
        assert_eq!(log[1].1, 2);
        assert_eq!(log[1].0.eax, 0x1111_0001);
        assert_eq!(log[1].0.ecx, 0xCAFE);
        assert_eq!(log[1].0.edx, 0xBEEF);
        assert_eq!(out, 0x2222_0002);
        assert_eq!(regs.eax, 0x2222_0002);
        assert_eq!(regs.ecx, 0xC1);
        assert_eq!(regs.edx, 0xD1);
    }

    #[test]
    fn upgrade10_sub_46c7f0_loads_record_offsets_0c_08_and_returns_dword_0() {
        let record = Sub46c7f0Record {
            field_0: 0xCAFE_BABE,
            field_8: 0xA5A5_0001,
            field_12: 0x5A5A_0002,
        };
        let mut regs = canary();
        let mut seen = None;
        let out = sub_46c7f0_upgrade(&mut regs, &record, |r| {
            seen = Some(*r);
            0xDEAD_BEEF
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xA5A5_0001);
        assert_eq!(seen.edx, 0x5A5A_0002);
        assert_eq!(seen.ecx, 0x2222_2222);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0xCAFE_BABE);
        assert_eq!(regs.eax, 0xCAFE_BABE);
        assert_eq!(regs.edx, 0x3333_3333);
    }

    #[test]
    fn upgrade10_sub_46fb70_loads_global_5b2c4c_and_returns_a1() {
        let mut regs = canary();
        regs.eax = 0x1234_5678;
        let mut seen = None;
        let out = sub_46fb70_upgrade(&mut regs, 0xDEAD_1001, |r| {
            seen = Some(*r);
            r.edx = 0x7777;
            0xBAD0_0001
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xDEAD_1001);
        assert_eq!(seen.ecx, 0x2222_2222);
        assert_eq!(seen.edx, 0x3333_3333);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0x1234_5678);
        assert_eq!(regs.eax, 0x1234_5678);
        assert_eq!(regs.edx, 0x7777);
    }

    #[test]
    fn upgrade10_sub_46fbf0_loads_global_5b2c84_and_returns_a1() {
        let mut regs = canary();
        regs.eax = 0x8765_4321;
        let mut seen = None;
        let out = sub_46fbf0_upgrade(&mut regs, 0xDEAD_1002, |r| {
            seen = Some(*r);
            r.ecx = 0x8888;
            0xBAD0_0002
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xDEAD_1002);
        assert_eq!(seen.ecx, 0x2222_2222);
        assert_eq!(seen.edx, 0x3333_3333);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0x8765_4321);
        assert_eq!(regs.eax, 0x8765_4321);
        assert_eq!(regs.ecx, 0x8888);
    }

    #[test]
    fn upgrade10_sub_46fc70_loads_global_5b2cbc_and_returns_a1() {
        let mut regs = canary();
        regs.eax = 0x0F1E_2D3C;
        let mut seen = None;
        let out = sub_46fc70_upgrade(&mut regs, 0xDEAD_1003, |r| {
            seen = Some(*r);
            r.esi = 0x3333_4444;
            0xBAD0_0003
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 0xDEAD_1003);
        assert_eq!(seen.ecx, 0x2222_2222);
        assert_eq!(seen.edx, 0x3333_3333);
        assert_eq!(seen.ebx, 0x4444_4444);
        assert_eq!(seen.esi, 0x5555_5555);
        assert_eq!(seen.edi, 0x6666_6666);
        assert_eq!(out, 0x0F1E_2D3C);
        assert_eq!(regs.eax, 0x0F1E_2D3C);
        assert_eq!(regs.esi, 0x3333_4444);
    }

    #[test]
    fn upgrade10_sub_46fd90_calls_46fac0_with_incoming_registers_and_returns_zero() {
        let mut regs = Sub10Regs::new(0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6);
        let mut seen = None;
        let out = sub_46fd90_upgrade(&mut regs, |r| {
            seen = Some(*r);
            r.ecx = 0x9999;
            0x5555
        });
        assert_eq!(
            seen.unwrap(),
            Sub10Regs::new(0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6)
        );
        assert_eq!(out, 0);
        assert_eq!(regs.eax, 0);
        assert_eq!(regs.ecx, 0x9999);
    }

    #[test]
    fn upgrade10_sub_4731d0_adds_31_in_edx_and_forwards_all_registers() {
        let mut regs = Sub10Regs::new(10, 0xCC, 20, 0xBB, 0xAA, 0x99);
        let mut seen = None;
        let out = sub_4731d0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            1234
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 10);
        assert_eq!(seen.edx, 51);
        assert_eq!(seen.ecx, 0xCC);
        assert_eq!(seen.ebx, 0xBB);
        assert_eq!(seen.esi, 0xAA);
        assert_eq!(seen.edi, 0x99);
        assert_eq!(out, 1234);
        assert_eq!(regs.eax, 1234);

        let mut wrap = Sub10Regs::new(0, 0, 0xFFFF_FFFF, 0, 0, 0);
        let mut wrap_seen = None;
        sub_4731d0_upgrade(&mut wrap, |r| {
            wrap_seen = Some(r.edx);
            0
        });
        assert_eq!(wrap_seen, Some(0x1E));
    }

    #[test]
    fn upgrade10_sub_4739e0_forwards_eax_a1_and_other_registers() {
        let mut regs = canary();
        regs.eax = 0xCAFE;
        let before = regs;
        let mut seen = None;
        let out = sub_4739e0_upgrade(&mut regs, |r| {
            seen = Some(*r);
            19
        });
        assert_eq!(seen.unwrap(), before);
        assert_eq!(out, 19);
        assert_eq!(regs.eax, 19);
    }

    #[test]
    fn upgrade10_sub_475e70_zeroes_edx_and_restores_it() {
        let mut regs = Sub10Regs::new(5, 0x22, 0x77, 0x44, 0x55, 0x66);
        let mut seen = None;
        let out = sub_475e70_upgrade(&mut regs, |r| {
            seen = Some(*r);
            r.edx = 0xBEEF;
            0x1234
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 5);
        assert_eq!(seen.edx, 0);
        assert_eq!(seen.ecx, 0x22);
        assert_eq!(seen.ebx, 0x44);
        assert_eq!(seen.esi, 0x55);
        assert_eq!(seen.edi, 0x66);
        assert_eq!(out, 0x1234);
        assert_eq!(regs.edx, 0x77);
        assert_eq!(regs.eax, 0x1234);
    }

    #[test]
    fn upgrade10_sub_472530_sets_ebx_4_and_passes_f32_st0_value() {
        let mut regs = Sub10Regs::new(1, 0x22, 2, 0x44, 0x55, 0x66);
        let mut seen = None;
        let out = sub_472530_upgrade(&mut regs, |r| {
            seen = Some(*r);
            r.ebx = 0xBEEF;
            1.25_f32
        });
        let seen = seen.unwrap();
        assert_eq!(seen.eax, 1);
        assert_eq!(seen.edx, 2);
        assert_eq!(seen.ebx, 4);
        assert_eq!(seen.ecx, 0x22);
        assert_eq!(seen.esi, 0x55);
        assert_eq!(seen.edi, 0x66);
        assert_eq!(out.to_bits(), 1.25_f32.to_bits());
        assert_eq!(regs.ebx, 0x44);

        let mut negative_regs = Sub10Regs::new(7, 0x11, 8, 0x33, 0x55, 0x66);
        let negative = sub_472530_upgrade(&mut negative_regs, |r| {
            assert_eq!(r.ebx, 4);
            -0.75_f32
        });
        assert_eq!(negative.to_bits(), (-0.75_f32).to_bits());
        assert_eq!(negative_regs.ebx, 0x33);
    }
}
