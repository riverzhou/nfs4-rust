//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade6.md`.
//!
//! Each item replaces an existing `partial` row in
//! `docs/FUNCTION_ALIGNMENT.md`.  The bodies were re-read from the Hex-Rays
//! output in `re/decompiled/all/*.c` and every register-only argument,
//! implicit return value and side effect was re-checked against the
//! instruction stream of `re/ida/bin/nfs4.exe` (image base `0x400000`).
//! The tests pin the newly recovered branch, register, return-value or
//! callback contracts instead of restating the old partial assertions.

#![allow(dead_code)]

/// `sub_545B30` ends every reachable path with `mov eax, ebp` after an
/// unconditional `mov ebp, 1` at `0x00545B38`; callers therefore observe 1.
const SUB_545B30_RESULT: i32 = 1;

// ---------------------------------------------------------------------------
// 0x005211A0 - gate, two globals, critical-section helper and 51CC90
// ---------------------------------------------------------------------------

/// Complete port of `sub_5211A0` (`0x005211A0`).
///
/// The decompiled `return result;` on the gate-failure path is the entry EAX
/// (`cmp`/`jg` do not write EAX).  On success both globals are set to 1,
/// `sub_523B00` runs (it pushes/pops ECX at `0x00523B01` and `0x00523B5A`,
/// restoring the entry ECX), and `sub_51CC90` is invoked as `__thiscall`
/// with that preserved ECX; its EAX becomes the result (it does not read
/// its `this` pointer, see `0x0051CC90`).
pub fn sub_5211a0(
    dword_82581c: i32,
    dword_7c4be4: i32,
    eax_in: i32,
    ecx_in: i32,
    dword_5bf26c: &mut i32,
    dword_5bf270: &mut i32,
    mut call_523b00: impl FnMut(i32),
    mut call_51cc90: impl FnMut(i32) -> i32,
) -> i32 {
    if dword_82581c == 0 && dword_7c4be4 <= 1 {
        *dword_5bf26c = 1;
        *dword_5bf270 = 1;
        call_523b00(ecx_in);
        call_51cc90(ecx_in)
    } else {
        eax_in
    }
}

// ---------------------------------------------------------------------------
// 0x005115F0 - two 4F7340 calls, constant-zero global and 510A00 tail
// ---------------------------------------------------------------------------

/// Complete port of `sub_5115F0` (`0x005115F0`).
///
/// The instruction at `0x005115F9` is `xor edx, edx` before the first
/// `sub_4F7340`.  `sub_4F7340` never writes EDX itself (`0x004F7340`), its
/// `sub_54CE50` helper is a one-instruction table load (`0x0054CE50`), and
/// its only other helper `sub_4E74B0` saves EDX at `0x004E74B2` and restores
/// it at `0x004E75CA`.  Therefore `dword_828FDC` is always written as 0.
/// The function then calls `sub_4F7340` again and returns `sub_510A00()`.
pub fn sub_5115f0(
    dword_828fdc: &mut i32,
    mut call_534020: impl FnMut(),
    mut call_4f7340: impl FnMut() -> i32,
    mut call_510a00: impl FnMut() -> i32,
) -> i32 {
    call_534020();
    let _ = call_4f7340();
    *dword_828fdc = 0;
    let _ = call_4f7340();
    call_510a00()
}

// ---------------------------------------------------------------------------
// 0x00556810 - bit-table index, helper call and table-derived shift result
// ---------------------------------------------------------------------------

/// Complete port of `sub_556810` (`0x00556810`).
///
/// `eax = dword_9EC2EC >> 26` indexes the dword table at `dword_9EADE8`
/// (`mov edx, ds:dword_9EADE8[eax*4]` at `0x00556819`), `sub_5567B0` receives
/// EAX = `value & 0xFF`, and after the call returns EDX unchanged (it pushes
/// and pops EDX at `0x005567B1` / `0x005567D7`).  The return value is
/// `(value as i32) >> 22`; the old split model took this shift operand as a
/// caller argument instead of deriving it from the table.
pub fn sub_556810(
    bit_state_9ec2ec: &mut u32,
    table_9eade8: &[u32; 64],
    mut call_5567b0: impl FnMut(u32, &mut u32),
) -> i32 {
    let index = (*bit_state_9ec2ec >> 26) as usize;
    let value = table_9eade8[index];
    call_5567b0(value & 0xFF, bit_state_9ec2ec);
    (value as i32) >> 22
}

// ---------------------------------------------------------------------------
// 0x00510C50 - pair written through ESI, two sub-calls, out pointer return
// ---------------------------------------------------------------------------

/// Complete port of `sub_510C50` (`0x00510C50`).
///
/// Entry EAX is `this`, entry ESI is the caller's two-dword output pointer
/// (`mov edx, esi` at `0x00510C58`).  `sub_523810` gets EAX=this and
/// ESI=&var_C, writes the pair, which is copied to &var_14; `sub_5234E0`
/// then receives EAX=this and ECX unchanged (it reads `a2@ecx`, `0x005234E0`).
/// Its ignored EAX result does not disturb the pair, which is finally copied
/// to the saved ESI pointer.  EAX returns that pointer (`mov eax, edx` at
/// `0x00510C87`).  The old model was a no-op pair passthrough.
pub fn sub_510c50(
    this: u32,
    ecx_in: u32,
    out_pair: &mut [u32; 2],
    mut call_523810: impl FnMut(u32, usize) -> [u32; 2],
    mut call_5234e0: impl FnMut(u32, u32) -> i32,
) -> usize {
    let out_ptr = out_pair.as_mut_ptr() as usize;
    let pair = call_523810(this, out_ptr);
    let _ = call_5234e0(this, ecx_in);
    *out_pair = pair;
    out_ptr
}

// ---------------------------------------------------------------------------
// 0x005240A0 - 0xB0 byte move from the table row, optional 0xB2 send
// ---------------------------------------------------------------------------

/// Complete port of `sub_5240A0` (`0x005240A0`).
///
/// The entry EAX (`a1` in Hex-Rays) is dead: the first call loads EAX from
/// the saved EDX (`0x005240CD`), adds 2 to it, sets EBX=0xB0, and takes
/// EDX = `dword_661A88[byte[1]] + 0x21C` (`0x005240C0/0x005240C7`).  That is
/// the real `(EAX,EDX,EBX)` triple of the `sub_548660` memory move.  When
/// `word_82650C != 0`, `sub_4FB400` receives EAX=0, EDX=a2, EBX=0xB2 and the
/// entry ECX (preserved by `sub_548660`'s `push ecx` / `pop ecx`); its EAX
/// is the function result, otherwise the first call's EAX is.
pub fn sub_5240a0(
    record: &[u8; 4],
    word_82650c: u16,
    ecx_in: u32,
    table_661a88: &[u32; 256],
    mut call_548660: impl FnMut(usize, u32, u32) -> i32,
    mut call_4fb400: impl FnMut(i32, usize, u32, u32) -> i32,
) -> i32 {
    let record_ptr = record.as_ptr() as usize;
    let source = table_661a88[record[1] as usize].wrapping_add(0x21C);
    let mut eax = call_548660(record_ptr + 2, source, 0xB0);
    if word_82650c != 0 {
        eax = call_4fb400(0, record_ptr, ecx_in, 0xB2);
    }
    eax
}

// ---------------------------------------------------------------------------
// 0x0056DAB0 - release, clear slot/mirror/flag, EAX fallthrough
// ---------------------------------------------------------------------------

/// State written by `sub_56DAB0` (`0x0056DAB0`): `dword_5C712C`,
/// `dword_5C7130` and `dword_5C7134`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub56dab0State {
    pub slot_5c712c: i32,
    pub mirror_5c7130: i32,
    pub flag_5c7134: i32,
}

/// Complete port of `sub_56DAB0` (`0x0056DAB0`).
///
/// With a zero slot the function only clears `dword_5C7134` and returns the
/// entry EAX unchanged (`0x0056DABC..0x0056DAC6`).  With a live slot it
/// calls `sub_545B30` (EAX=slot, ECX=0), which returns 1 on every path
/// (`0x00545B38`, `0x00545BB4`, `0x00545BCD`); ECX was zeroed and `sub_545B30`
/// restores it, so both `dword_5C712C` and `dword_5C7130` become 0, the flag
/// becomes 0 and the function returns 1.  The old model returned the
/// closure's arbitrary value and dropped the entry-EAX path.
pub fn sub_56dab0(
    state: &mut Sub56dab0State,
    eax_in: i32,
    mut call_545b30: impl FnMut(i32),
) -> i32 {
    if state.slot_5c712c != 0 {
        call_545b30(state.slot_5c712c);
        state.slot_5c712c = 0;
        state.mirror_5c7130 = 0;
        state.flag_5c7134 = 0;
        SUB_545B30_RESULT
    } else {
        state.flag_5c7134 = 0;
        eax_in
    }
}

// ---------------------------------------------------------------------------
// 0x0056F8C0 - this+0x34 allocation and 56DE80 initialization
// ---------------------------------------------------------------------------

/// Memory touched by `sub_56F8C0`: the owner's field at +0x34 and the
/// 32-byte `"LAYER"` block filled by `sub_56DE80`.  The block layout is the
/// seven dwords written there: 0, 2, 0, 0, the null callback pointer
/// (`nullsub_7`, `0x0056DDA0`), 0, and the `sub_555490` return value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56f8c0State {
    pub field_34: u32,
    pub layer: [u32; 8],
}

/// Complete port of `sub_56F8C0` (`0x0056F8C0`).
///
/// Entry EAX/ECX is the owner (`mov ecx, eax` at `0x0056F8C4`).  The
/// allocator receives EAX=`"LAYER"`, EDX=0x20 and EBX=`dword_5C3998`; its
/// result is written to `[owner+0x34]`.  Null returns 0 without calling
/// `sub_56DE80`; otherwise the block is initialized by `sub_56DE80` (EAX=block,
/// EDX=0, EBX=0) and the function returns 1.  `sub_56DE80` sets
/// `[0]=0,[4]=2,[8]=0,[12]=0,[16]=nullsub_7,[20]=0,[24]=sub_555490(block)`.
/// The old model only zeroed eight dwords and dropped owner storage.
pub fn sub_56f8c0(
    state: &mut Sub56f8c0State,
    flags_5c3998: u32,
    mut alloc_545990: impl FnMut(&'static str, u32, u32) -> u32,
    mut call_555490: impl FnMut(u32) -> u32,
) -> u32 {
    let block = alloc_545990("LAYER", 0x20, flags_5c3998);
    state.field_34 = block;
    if block == 0 {
        return 0;
    }
    let section = call_555490(block);
    state.layer = [0, 2, 0, 0, 0x0056_DDA0, 0, section, 0];
    1
}

// ---------------------------------------------------------------------------
// 0x00573D50 - enabled branch calls 574090 and 580600, stores post-call ECX
// ---------------------------------------------------------------------------

/// Complete port of `sub_573D50` (`0x00573D50`).
///
/// Disabled: returns the entry EAX untouched (`cmp`/`jnz`/`retn`).  Enabled:
/// `sub_574090` receives the `__thiscall` this in ECX; `sub_580600` is then
/// called with EAX=1 and ECX=0 (`0x00573D62/0x00573D67`), not the literal 0
/// shown by the decompiler.  `sub_580600` returns 0 on every path
/// (`0x00580600` Hex-Rays: `return 0;`) and preserves ECX=0, so both
/// `dword_5C3908` and `dword_5C39BC` are written with the returned ECX (0),
/// and the result is the returned EAX (0).  The model takes the post-call
/// `(EAX,ECX)` pair so a test can pin the exact register contract.
pub fn sub_573d50(
    enabled: bool,
    eax_in: i32,
    this: u32,
    state_5c3908_5c39bc: &mut [i32; 2],
    mut call_574090: impl FnMut(u32),
    mut call_580600: impl FnMut(i32, i32) -> (i32, i32),
) -> i32 {
    if !enabled {
        return eax_in;
    }
    call_574090(this);
    let (eax, ecx) = call_580600(1, 0);
    state_5c3908_5c39bc[0] = ecx;
    state_5c3908_5c39bc[1] = ecx;
    eax
}

// ---------------------------------------------------------------------------
// 0x00560D48 - startup init slots with full register arguments
// ---------------------------------------------------------------------------

/// Complete port of `sub_560D48` (`0x00560D48`).
///
/// Entry EAX (kept in ESI) and EDX (kept in EDI) are live arguments.  The
/// sequence is: `GetModuleHandleA(0)`; `sub_560B18(EAX=0,EDX=edx_in,EBX=module)`;
/// `off_5C5F4C(EAX=<previous>,EDX=&unk_5C61BC)`; the stack-limit init with
/// that EAX; `__NewExceptionHandler_(EAX=eax_in)`; `__InitRtns(EAX=0x21)`;
/// `off_5C5F8C(EAX=<previous>)`; `__InitRtns(EAX=0xFF)` whose EAX is
/// returned.  The old model recorded only four generic log entries and lost
/// every register argument.
pub fn sub_560d48(
    eax_in: i32,
    edx_in: i32,
    mut get_module_handle: impl FnMut(i32) -> u32,
    mut call_560b18: impl FnMut(i32, i32, u32) -> i32,
    mut off_5c5f4c: impl FnMut(i32, i32) -> i32,
    mut init_stack_limits: impl FnMut(i32) -> i32,
    mut new_exception_handler: impl FnMut(i32) -> i32,
    mut init_rtns_first: impl FnMut(i32) -> i32,
    mut off_5c5f8c: impl FnMut(i32) -> i32,
    mut init_rtns_last: impl FnMut(i32) -> i32,
) -> i32 {
    let module = get_module_handle(0);
    let mut eax = call_560b18(0, edx_in, module);
    eax = off_5c5f4c(eax, 0x005C_61BC);
    eax = init_stack_limits(eax);
    eax = new_exception_handler(eax_in);
    eax = init_rtns_first(0x21);
    eax = off_5c5f8c(eax);
    init_rtns_last(0xFF)
}

// ---------------------------------------------------------------------------
// 0x00497AC0 - three IDs and the complete 481A00 registration bundle
// ---------------------------------------------------------------------------

/// Registers and stack words of the `sub_481A00` call in `sub_497AC0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub497ac0Registers {
    pub eax: i32,
    pub edx_ptr: usize,
    pub ecx_ptr: usize,
    pub ebx: i32,
    pub stack: [i32; 4],
}

/// Globals written by `sub_497AC0` before the registration call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub497ac0Globals {
    pub dword_72ae0c: i32,
    pub dword_72ae04: i32,
    pub dword_72ae08: i32,
}

/// Complete port of `sub_497AC0` (`0x00497AC0`).
///
/// `sub_530080` is called with EAX=this, then with the literals 0x32E and
/// 0x2FD; their EAX results go to `dword_72AE0C`, `dword_72AE04` and
/// `dword_72AE08`.  The registrar gets EAX=1, EDX=&dword_72AE0C,
/// ECX=&dword_72AE04, EBX=2 and stack `[0,1,0,&sub_497A60]` (push order at
/// `0x00497AF2..0x00497B0A`).  Its EAX is returned.  The old model only
/// returned five literals and never called the three IDs or the registrar.
pub fn sub_497ac0(
    this: i32,
    globals: &mut Sub497ac0Globals,
    mut call_530080: impl FnMut(i32) -> i32,
    mut call_481a00: impl FnMut(Sub497ac0Registers) -> i32,
) -> i32 {
    globals.dword_72ae0c = call_530080(this);
    globals.dword_72ae04 = call_530080(0x32E);
    globals.dword_72ae08 = call_530080(0x2FD);
    let regs = Sub497ac0Registers {
        eax: 1,
        edx_ptr: &mut globals.dword_72ae0c as *mut i32 as usize,
        ecx_ptr: &mut globals.dword_72ae04 as *mut i32 as usize,
        ebx: 2,
        stack: [0, 1, 0, 0x0049_7A60],
    };
    call_481a00(regs)
}

// ---------------------------------------------------------------------------
// 0x00460FC0 - build two paths, allocate/copy/load and 4EF920 load
// ---------------------------------------------------------------------------

/// Register and stack arguments of the `sub_4EF920` call at the end of
/// `sub_460FC0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub460fc0Load {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack: [i32; 3],
}

/// Complete port of `sub_460FC0` (`0x00460FC0`).
///
/// Entry EAX=a1, EDX=a2.  Both `sub_54C0B0` calls pass EAX=a2, EDX to the
/// name string (`"hel.fce"` at `0x00460FD8`, `"hel00.tga"` at `0x00461021`),
/// ECX=&offset, EBX=0 and &length on the stack; the path pointer is
/// `a2+offset`.  The first length drives `sub_545990(EAX=0x593B14,EDX=len,
/// EBX=0)` and the `sub_548660(EAX=path,EDX=handle,EBX=len)` move, followed
/// by `sub_4EF280(EAX=handle)`.  The second offset feeds `sub_4EF920` with
/// EAX=handle, EDX=path2, ECX=0, EBX=a1 and stack `[0,1,0]`; the handle is
/// returned.  The old model only logged seven bare closure names.
pub fn sub_460fc0(
    a1: u32,
    a2: u32,
    mut build_path: impl FnMut(&'static str, u32) -> (u32, u32),
    mut alloc_545990: impl FnMut(u32, u32, u32) -> u32,
    mut move_548660: impl FnMut(u32, u32, u32),
    mut call_4ef280: impl FnMut(u32),
    mut call_4ef920: impl FnMut(Sub460fc0Load),
) -> u32 {
    let (offset1, length1) = build_path("hel.fce", a2);
    let path1 = a2.wrapping_add(offset1);
    let handle = alloc_545990(0x0059_3B14, length1, 0);
    move_548660(path1, handle, length1);
    call_4ef280(handle);
    let (offset2, _length2) = build_path("hel00.tga", a2);
    let path2 = a2.wrapping_add(offset2);
    call_4ef920(Sub460fc0Load {
        eax: handle,
        edx: path2,
        ecx: 0,
        ebx: a1,
        stack: [0, 1, 0],
    });
    handle
}

// ---------------------------------------------------------------------------
// 0x005261D0 - teardown with 54A8AC(EAX=87F34C) and real EAX returns
// ---------------------------------------------------------------------------

/// Globals used by `sub_5261D0` (`0x005261D0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5261d0State {
    pub dword_87f340: u32,
    pub dword_87f34c: i32,
    pub dword_87f354: u32,
}

/// Complete port of `sub_5261D0` (`0x005261D0`).
///
/// Gate `dword_87F340 == 0` returns the entry EAX unchanged.  Otherwise
/// `sub_526130()` runs, `sub_54A8AC` receives EAX=`dword_87F34C` (not zero
/// arguments), and its EAX is kept.  When `dword_87F354 != 0`,
/// `sub_545B30(EAX=dword_87F354)` replaces that result with its constant 1
/// (`0x00545B38`); both globals are then cleared and the surviving EAX is
/// returned.  The old model returned a bool and called the closures without
/// these arguments.
pub fn sub_5261d0(
    state: &mut Sub5261d0State,
    eax_in: i32,
    mut call_526130: impl FnMut(),
    mut call_54a8ac: impl FnMut(i32) -> i32,
    mut call_545b30: impl FnMut(u32),
) -> i32 {
    if state.dword_87f340 == 0 {
        return eax_in;
    }
    call_526130();
    let result = call_54a8ac(state.dword_87f34c);
    let old_354 = state.dword_87f354;
    state.dword_87f354 = 0;
    state.dword_87f340 = 0;
    if old_354 != 0 {
        call_545b30(old_354);
        SUB_545B30_RESULT
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x00472720 - one index used for resolve and the raw table lookup
// ---------------------------------------------------------------------------

/// Complete port of `sub_472720` (`0x00472720`).
///
/// Only one index exists: entry EAX=a1.  `sub_4734F0(a1)` returns a handle,
/// which yields `handle + 0x110` when non-zero.  Otherwise `a1` itself is
/// shifted left twice and used as the raw index: signed `a1 <= 0x1F3` reads
/// `dword_5B2D80[a1]`, `a1 > 0x257` returns 0, and the remaining signed range
/// reads `dword_5B26B4[a1]` (again the raw index; no subtraction of 500).
/// The old model invented a separate `fallback_index` argument and lost the
/// single-index coupling.
pub fn sub_472720(
    a1: i32,
    mut resolve_4734f0: impl FnMut(i32) -> i32,
    mut table_5b2d80: impl FnMut(i32) -> i32,
    mut table_5b26b4: impl FnMut(i32) -> i32,
) -> i32 {
    let handle = resolve_4734f0(a1);
    if handle != 0 {
        return handle.wrapping_add(0x110);
    }
    if a1 <= 0x1F3 {
        return table_5b2d80(a1);
    }
    if a1 > 0x257 {
        return 0;
    }
    table_5b26b4(a1)
}

// ---------------------------------------------------------------------------
// 0x004E04D0 - four table/size branches after 4E1340
// ---------------------------------------------------------------------------

/// Complete port of `sub_4E04D0` (`0x004E04D0`).
///
/// `sub_4E1340` receives EAX=a1, EDX=a4 and ECX=a3 (`0x004E04DF..0x004E04E5`);
/// unlike the old model its EDX is a4, not a3.  The following `sub_548660`
/// call is not identical in every arm: after EAX=table and EDX=a2, EBX is
/// 0x4C with table `0x7C4724` for a1 != 1; for a1 == 1 the unsigned compare
/// on a4 selects table `0x7C4770` with EBX=0x4C when a4 == 0, table
/// `0x7C47BC` with EBX=0x4C when a4 == 1, and table `0x7C4770` with EBX=0x98
/// for a4 >= 2 (negative a4 is also >= 2 as unsigned).  Its EAX is returned.
pub fn sub_4e04d0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut call_4e1340: impl FnMut(i32, i32, i32),
    mut call_548660: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    call_4e1340(a1, a4, a3);
    let (table, size) = if a1 != 1 {
        (0x007C_4724, 0x4C)
    } else if a4 == 0 {
        (0x007C_4770, 0x4C)
    } else if a4 == 1 {
        (0x007C_47BC, 0x4C)
    } else {
        (0x007C_4770, 0x98)
    };
    call_548660(table, a2, size)
}

// ---------------------------------------------------------------------------
// 0x00551E40 - release fields 13/11/12, marker write, constant tail result
// ---------------------------------------------------------------------------

/// Complete port of `sub_551E40` (`0x00551E40`).
///
/// `a1[13]` is passed as EDX together with EAX=`&dword_9ED650` to
/// `sub_551040`; `a1[11]` and `a1[12]` are each placed in EAX before their
/// `sub_56AEF0` calls, in that order.  Then `*a1 = 0x57494E6B` and
/// `sub_545B30(EAX=a1)` ends the function.  Because `sub_545B30` returns 1
/// on every path, the real function result is 1.  The old model passed no
/// values to its release closures and returned the closure result.
pub fn sub_551e40(
    this: u32,
    words: &mut [u32; 14],
    mut call_551040: impl FnMut(u32, u32),
    mut call_56aef0: impl FnMut(u32),
    mut call_545b30: impl FnMut(u32),
) -> i32 {
    if words[13] != 0 {
        call_551040(0x009E_D650, words[13]);
    }
    if words[11] != 0 {
        call_56aef0(words[11]);
    }
    if words[12] != 0 {
        call_56aef0(words[12]);
    }
    words[0] = 0x5749_4E6B;
    call_545b30(this);
    SUB_545B30_RESULT
}

// ---------------------------------------------------------------------------
// 0x0052F4F0 - save/set/restore dword_5C3998 and release both slots
// ---------------------------------------------------------------------------

/// Complete port of `sub_52F4F0` (`0x0052F4F0`).
///
/// The old `dword_5C3998` is saved in a stack local, replaced by 16 for the
/// duration of the two releases, restored and returned.  A non-zero
/// `dword_89A33C` is released through `sub_5524E0` with EAX=that slot then
/// cleared; a non-zero `dword_89A340` goes through `sub_545B30` with EAX=
/// that slot (the decompiler's `sub_545B30(v0)` kept the first slot, but
/// `0x0052F531` loads EAX from ESI = `dword_89A340`).  Release results are
/// discarded; the return value is the saved old `dword_5C3998`.  The old
/// model returned nothing and never handled the saved global.
pub fn sub_52f4f0(
    dword_5c3998: &mut i32,
    slots_89a33c_89a340: &mut [i32; 2],
    mut call_5524e0: impl FnMut(i32, i32),
    mut call_545b30: impl FnMut(i32, i32),
) -> i32 {
    let saved = *dword_5c3998;
    *dword_5c3998 = 16;
    if slots_89a33c_89a340[0] != 0 {
        call_5524e0(slots_89a33c_89a340[0], *dword_5c3998);
        slots_89a33c_89a340[0] = 0;
    }
    if slots_89a33c_89a340[1] != 0 {
        call_545b30(slots_89a33c_89a340[1], *dword_5c3998);
        slots_89a33c_89a340[1] = 0;
    }
    *dword_5c3998 = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x005104D0 - zero 64 bytes, then three a1 branches with full registers
// ---------------------------------------------------------------------------

/// Complete port of `sub_5104D0` (`0x005104D0`).
///
/// A 64-byte stack buffer is zeroed by `memset_(EAX=&buf,EDX=0,EBX=0x40)`.
/// The dword at `a2+0x44` is the common EDX for every `sub_514AC0` call and
/// EBX is always `&buf`.  a1 == 0 first calls `sub_510570(EAX=a2,EDX=&buf)`
/// then `sub_514AC0(EAX=0, EDX=field44, EBX=&buf)`.  a1 == -36 calls
/// `sub_514AC0(EAX=0,...)`, stores field44 in `dword_85356C` and calls
/// `sub_517360(EAX=0x1B, EDX=&dword_85356C, EBX=0)`, returning its EAX.
/// Any other a1 calls `sub_514AC0(EAX=a1, ...)`.  The old model lost the
/// buffer size, both register arguments and the 517360 return value.
pub fn sub_5104d0(
    a1: i32,
    a2: &[u8; 72],
    stored_85356c: &mut i32,
    buf: &mut [u8; 64],
    mut call_510570: impl FnMut(usize, usize),
    mut call_514ac0: impl FnMut(i32, i32, usize) -> i32,
    mut call_517360: impl FnMut(i32, &mut i32, i32) -> i32,
) -> i32 {
    buf.fill(0);
    let field44 = i32::from_le_bytes([a2[0x44], a2[0x45], a2[0x46], a2[0x47]]);
    let buf_ptr = buf.as_mut_ptr() as usize;
    if a1 == 0 {
        call_510570(a2.as_ptr() as usize, buf_ptr);
        call_514ac0(0, field44, buf_ptr)
    } else if a1 == -36 {
        let _ = call_514ac0(0, field44, buf_ptr);
        *stored_85356c = field44;
        call_517360(0x1B, stored_85356c, 0)
    } else {
        call_514ac0(a1, field44, buf_ptr)
    }
}

// ---------------------------------------------------------------------------
// 0x00460F40 - car.fce load and copy of handle+0x1F38 from a1->+0x44C
// ---------------------------------------------------------------------------

/// Result of `sub_460F40`: EAX is the allocated handle and the handle's
/// `+0x1F38` dword receives `*(*(a1+0x44C)+0x1F38)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub460f40Result {
    pub handle: u32,
    pub field_1f38: i32,
}

/// Complete port of `sub_460F40` (`0x00460F40`).
///
/// Entry EAX=a1, EDX=a2.  `sub_54C0B0` gets EAX=a2, EDX=`"car.fce"`,
/// ECX=&offset, EBX=0, &length on the stack; `sub_545990` gets EAX=0x593B0B,
/// EDX=length, EBX=0; `sub_548660` gets EAX=a2+offset, EDX=handle,
/// EBX=length, then `sub_4EF280(EAX=handle)`.  Finally
/// `eax=[a1+0x44C]`, `edx=[eax+0x1F38]` is stored at `[handle+0x1F38]`, and
/// handle is returned.  The old model treated the source as a caller
/// parameter and never recovered the two pointer loads.
pub fn sub_460f40(
    a1: u32,
    a2: u32,
    mut build_path: impl FnMut(&'static str, u32) -> (u32, u32),
    mut alloc_545990: impl FnMut(u32, u32, u32) -> u32,
    mut move_548660: impl FnMut(u32, u32, u32),
    mut call_4ef280: impl FnMut(u32),
    mut read_field_1f38: impl FnMut(u32) -> i32,
) -> Sub460f40Result {
    let (offset, length) = build_path("car.fce", a2);
    let path = a2.wrapping_add(offset);
    let handle = alloc_545990(0x0059_3B0B, length, 0);
    move_548660(path, handle, length);
    call_4ef280(handle);
    let field_1f38 = read_field_1f38(a1);
    Sub460f40Result { handle, field_1f38 }
}

// ---------------------------------------------------------------------------
// 0x005099C0 - four generated triples, 54BB90 and four 4E9A50 results
// ---------------------------------------------------------------------------

/// Complete port of `sub_5099C0` (`0x005099C0`).
///
/// It copies the triple at `a1+0x90` and negates its components to build the
/// twelve floats passed in EDX to `sub_54BB90`: `(-x,-y,z)`, `(x,-y,z)`,
/// `(x,-y,-z)`, `(-x,-y,-z)`.  That call receives EAX=4, ECX=a1+8,
/// EDX=&vec12, EBX=a1+0x34 and a2 as its stack argument.  The loop i=0..4
/// calls `sub_4E9A50` with EAX=a1+0xA4, EDX=a1+0xC8, EBX=a2+12*i,
/// ECX=a1+8 and stores the f32 result at `a2+12*i+4`; the last loop index
/// (3) is returned.  The old model never built the vectors and lost every
/// derived register argument.
pub fn sub_5099c0(
    a1: u32,
    a2: u32,
    origin: [f32; 3],
    entries: &mut [[f32; 3]; 4],
    mut call_54bb90: impl FnMut(u32, u32, &[f32; 12], u32, u32) -> i32,
    mut eval_4e9a50: impl FnMut(u32, u32, u32, u32) -> f32,
) -> u32 {
    let [x, y, z] = origin;
    let vec12 = [-x, -y, z, x, -y, z, x, -y, -z, -x, -y, -z];
    let _ = call_54bb90(4, a1.wrapping_add(8), &vec12, a1.wrapping_add(0x34), a2);
    for i in 0..4 {
        let value = eval_4e9a50(
            a1.wrapping_add(0xA4),
            a1.wrapping_add(0xC8),
            a2.wrapping_add(12 * i as u32),
            a1.wrapping_add(8),
        );
        entries[i][1] = value;
    }
    3
}

// ---------------------------------------------------------------------------
// 0x00517220 - noreturn loop with reloaded state and threaded EAX
// ---------------------------------------------------------------------------

/// Bounded harness of `sub_517220` (`0x00517220`), which never returns in
/// retail (`jmp short loc_51722D` at `0x0051723C` closes the infinite loop).
///
/// It stores `sub_5469B0()` in `dword_8535BC`.  At the loop head
/// (`0x0051722D`) EAX is reloaded from that dword before `sub_546A20`;
/// `sub_517400` receives the EAX returned by `sub_546A20` (no reload between
/// them).  This model runs `max_iterations` rounds and returns `None` to
/// represent the never-returning retail loop; callbacks receive the reload
/// value and can write the state so the next head reload is observable.
pub fn sub_517220(
    state_8535bc: &mut i32,
    max_iterations: usize,
    mut init_5469b0: impl FnMut() -> i32,
    mut tick_546a20: impl FnMut(i32, &mut i32) -> i32,
    mut frame_517400: impl FnMut(i32, &mut i32) -> i32,
) -> Option<i32> {
    *state_8535bc = init_5469b0();
    for _ in 0..max_iterations {
        let eax = *state_8535bc;
        let eax = tick_546a20(eax, state_8535bc);
        let _ = frame_517400(eax, state_8535bc);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Multiple closures in these tests share one event list without each
    /// taking a simultaneous mutable borrow.
    struct SharedLog<T>(RefCell<Vec<T>>);

    impl<T> SharedLog<T> {
        fn new() -> Self {
            SharedLog(RefCell::new(Vec::new()))
        }
        fn push(&self, value: T) {
            self.0.borrow_mut().push(value);
        }
        fn len(&self) -> usize {
            self.0.borrow().len()
        }
        fn snapshot(&self) -> Vec<T>
        where
            T: Clone,
        {
            self.0.borrow().clone()
        }
    }

    #[test]
    fn upgrade6_sub_5211a0_gate_false_returns_entry_eax_and_ecx_passes_through() {
        let mut g1 = 9;
        let mut g2 = 8;
        let events: SharedLog<(&'static str, i32)> = SharedLog::new();
        let result = sub_5211a0(
            0,
            1,
            0x1111,
            0x7777,
            &mut g1,
            &mut g2,
            |ecx| events.push(("523b00", ecx)),
            |ecx| {
                events.push(("51cc90", ecx));
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!((g1, g2), (1, 1));
        assert_eq!(
            events.snapshot(),
            vec![("523b00", 0x7777), ("51cc90", 0x7777)]
        );

        let mut untouched = 0x55;
        let mut other = 0x66;
        let mut called = false;
        let returned = sub_5211a0(
            0,
            2,
            0x1234_5678,
            0x7777,
            &mut untouched,
            &mut other,
            |_| called = true,
            |_| unreachable!(),
        );
        assert_eq!(returned, 0x1234_5678);
        assert!(!called);
        assert_eq!((untouched, other), (0x55, 0x66));

        let mut gate_one_called = false;
        assert_eq!(
            sub_5211a0(
                1,
                0,
                -5,
                0x12,
                &mut untouched,
                &mut other,
                |_| gate_one_called = true,
                |_| unreachable!()
            ),
            -5
        );
        assert!(!gate_one_called);
    }

    #[test]
    fn upgrade6_sub_5115f0_zeroes_828fdc_between_calls() {
        let mut global_828fdc = 0xABCD;
        let events = SharedLog::new();
        let result = sub_5115f0(
            &mut global_828fdc,
            || events.push("534020"),
            || {
                events.push("4f7340");
                0x55
            },
            || {
                events.push("510a00");
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(global_828fdc, 0);
        assert_eq!(
            events.snapshot(),
            vec!["534020", "4f7340", "4f7340", "510a00"]
        );

        // The global is assigned zero even if the second 4F7340 returns a value.
        let mut second = 0x1234;
        let mut calls = 0;
        let result = sub_5115f0(
            &mut second,
            || {},
            || {
                calls += 1;
                if calls == 1 {
                    0x11
                } else {
                    0x22
                }
            },
            || 0x33,
        );
        assert_eq!(result, 0x33);
        assert_eq!(second, 0);
        assert_eq!(calls, 2);
    }

    #[test]
    fn upgrade6_sub_556810_returns_table_dword_shifted_and_feeds_low_byte() {
        let mut table = [0u32; 64];
        table[1] = 0xFC00_007A;
        table[63] = 0x8000_0000;
        let mut state = 0x0400_0000u32; // index 1
        let mut seen = Vec::new();
        let result = sub_556810(&mut state, &table, |low, state| {
            seen.push(low);
            *state = 0x2000_0000; // next index becomes 8
        });
        assert_eq!(seen, vec![0x7A]);
        assert_eq!(result, -16); // 0xFC000000 as i32 >> 22

        let mut state = 0xFC00_0000u32; // index 63
        let mut seen = Vec::new();
        let result = sub_556810(&mut state, &table, |low, state| {
            seen.push(low);
            *state = 0;
        });
        assert_eq!(seen, vec![0]);
        assert_eq!(result, -512); // i32::MIN >> 22
        assert_eq!(state, 0);
    }

    #[test]
    fn upgrade6_sub_510c50_two_calls_copy_pair_and_return_out_pointer() {
        let mut out = [0u32; 2];
        let expected_ptr = out.as_mut_ptr() as usize;
        let events = SharedLog::new();
        let returned = sub_510c50(
            0x1234,
            0x99,
            &mut out,
            |this, out_ptr| {
                events.push(("523810", this, out_ptr));
                [0xAA, 0xBB]
            },
            |this, ecx| {
                events.push(("5234e0", this, ecx as usize));
                0
            },
        );
        assert_eq!(returned, expected_ptr);
        assert_eq!(out, [0xAA, 0xBB]);
        assert_eq!(
            events.snapshot(),
            vec![("523810", 0x1234, expected_ptr), ("5234e0", 0x1234, 0x99)]
        );
    }

    #[test]
    fn upgrade6_sub_5240a0_memmove_register_triple_and_optional_send() {
        let record = [0u8, 0x41, 0, 0];
        let record_ptr = record.as_ptr() as usize;
        let mut table = [0u32; 256];
        table[0x41] = 0x1000;
        let events: SharedLog<String> = SharedLog::new();
        let result = sub_5240a0(
            &record,
            0,
            0xCAFE,
            &table,
            |eax, edx, ebx| {
                events.push(format!("548660 {eax} {edx} {ebx}"));
                0x55
            },
            |_, _, _, _| unreachable!(),
        );
        assert_eq!(result, 0x55);
        assert_eq!(
            events.snapshot(),
            vec![format!(
                "548660 {} {} {}",
                record_ptr + 2,
                0x1000 + 0x21C,
                0xB0
            )]
        );

        let events: SharedLog<String> = SharedLog::new();
        let result = sub_5240a0(
            &record,
            1,
            0xCAFE,
            &table,
            |eax, edx, ebx| {
                events.push(format!("548660 {eax} {edx} {ebx}"));
                0x55
            },
            |eax, edx, ecx, ebx| {
                events.push(format!("4fb400 {eax} {edx} {ecx} {ebx}"));
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(events.len(), 2);
        let snapshot = events.snapshot();
        assert_eq!(
            snapshot[0],
            format!("548660 {} {} {}", record_ptr + 2, 0x1000 + 0x21C, 0xB0)
        );
        assert_eq!(
            snapshot[1],
            format!("4fb400 0 {record_ptr} {} {}", 0xCAFEu32, 0xB2u32)
        );
    }

    #[test]
    fn upgrade6_sub_56dab0_release_result_is_one_and_entry_eax_passes_through() {
        let mut state = Sub56dab0State {
            slot_5c712c: 0x99,
            mirror_5c7130: 0xABCD,
            flag_5c7134: 1,
        };
        let mut released = Vec::new();
        let result = sub_56dab0(&mut state, 0x5555, |v| released.push(v));
        assert_eq!(released, vec![0x99]);
        assert_eq!(result, 1); // 545B30 constant return, not a chosen value
        assert_eq!(state, Sub56dab0State::default());

        let mut state = Sub56dab0State {
            slot_5c712c: 0,
            mirror_5c7130: 0xBEEF,
            flag_5c7134: 1,
        };
        let result = sub_56dab0(&mut state, 0x1234, |_| unreachable!());
        assert_eq!(result, 0x1234);
        assert_eq!(state.slot_5c712c, 0);
        assert_eq!(state.mirror_5c7130, 0xBEEF);
        assert_eq!(state.flag_5c7134, 0);
    }

    #[test]
    fn upgrade6_sub_56f8c0_stores_field34_and_inits_layer_words() {
        let mut state = Sub56f8c0State {
            field_34: 0,
            layer: [0xFFFF; 8],
        };
        let result = sub_56f8c0(
            &mut state,
            0x5C3998,
            |name, size, flags| {
                assert_eq!((name, size, flags), ("LAYER", 0x20, 0x5C3998));
                0x2000
            },
            |block| {
                assert_eq!(block, 0x2000);
                0x7777
            },
        );
        assert_eq!(result, 1);
        assert_eq!(state.field_34, 0x2000);
        assert_eq!(state.layer, [0, 2, 0, 0, 0x0056_DDA0, 0, 0x7777, 0]);

        let mut state = Sub56f8c0State {
            field_34: 0xAAAA,
            layer: [0xFFFF; 8],
        };
        let result = sub_56f8c0(&mut state, 0, |_, _, _| 0, |_| unreachable!());
        assert_eq!(result, 0);
        assert_eq!(state.field_34, 0);
        assert_eq!(state.layer, [0xFFFF; 8]);
    }

    #[test]
    fn upgrade6_sub_573d50_enabled_calls_store_post_call_ecx_and_return_eax() {
        let mut state = [0xAAAA, 0xBBBB];
        let events: SharedLog<(&'static str, i32, i32)> = SharedLog::new();
        let result = sub_573d50(
            true,
            0x1234,
            0x7777,
            &mut state,
            |this| events.push(("574090", this as i32, 0)),
            |eax, ecx| {
                events.push(("580600", eax, ecx));
                (0, 0)
            },
        );
        assert_eq!(result, 0);
        assert_eq!(state, [0, 0]);
        assert_eq!(
            events.snapshot(),
            vec![("574090", 0x7777, 0), ("580600", 1, 0)]
        );

        // The store uses the post-call ECX and the result is the post-call EAX.
        let mut state = [9, 9];
        let result = sub_573d50(true, 0, 0x7777, &mut state, |_| {}, |_, _| (5, 7));
        assert_eq!(result, 5);
        assert_eq!(state, [7, 7]);

        let mut state = [0xAAAA, 0xBBBB];
        let mut called = false;
        let result = sub_573d50(
            false,
            -7,
            0x7777,
            &mut state,
            |_| called = true,
            |_, _| (0, 0),
        );
        assert_eq!(result, -7);
        assert!(!called);
        assert_eq!(state, [0xAAAA, 0xBBBB]);
    }

    #[test]
    fn upgrade6_sub_560d48_register_chain_through_init_slots() {
        let events: SharedLog<(&'static str, i64, i64, i64)> = SharedLog::new();
        let result = sub_560d48(
            0x1111,
            0x2222,
            |lp| {
                events.push(("GetModuleHandleA", lp as i64, 0, 0));
                0x400000
            },
            |eax, edx, ebx| {
                events.push(("560b18", eax as i64, edx as i64, ebx as i64));
                0x30
            },
            |eax, edx| {
                events.push(("5c5f4c", eax as i64, edx as i64, 0));
                0x31
            },
            |eax| {
                events.push(("stack_limits", eax as i64, 0, 0));
                0x32
            },
            |eax| {
                events.push(("new_exception", eax as i64, 0, 0));
                0x33
            },
            |eax| {
                events.push(("init_rtns_first", eax as i64, 0, 0));
                0x34
            },
            |eax| {
                events.push(("5c5f8c", eax as i64, 0, 0));
                0x35
            },
            |eax| {
                events.push(("init_rtns_last", eax as i64, 0, 0));
                0x36
            },
        );
        assert_eq!(result, 0x36);
        assert_eq!(
            events.snapshot(),
            vec![
                ("GetModuleHandleA", 0, 0, 0),
                ("560b18", 0, 0x2222, 0x400000),
                ("5c5f4c", 0x30, 0x005C61BC, 0),
                ("stack_limits", 0x31, 0, 0),
                ("new_exception", 0x1111, 0, 0),
                ("init_rtns_first", 0x21, 0, 0),
                ("5c5f8c", 0x34, 0, 0),
                ("init_rtns_last", 0xFF, 0, 0),
            ]
        );
    }

    #[test]
    fn upgrade6_sub_497ac0_three_ids_and_full_registration_bundle() {
        let mut globals = Sub497ac0Globals::default();
        let ptr0 = &mut globals.dword_72ae0c as *mut i32 as usize;
        let ptr1 = &mut globals.dword_72ae04 as *mut i32 as usize;
        let mut ids = Vec::new();
        let mut registrations = Vec::new();
        let result = sub_497ac0(
            0x1234,
            &mut globals,
            |arg| {
                ids.push(arg);
                match arg {
                    0x1234 => 10,
                    0x32E => 20,
                    0x2FD => 30,
                    _ => unreachable!(),
                }
            },
            |regs| {
                registrations.push(regs);
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(ids, vec![0x1234, 0x32E, 0x2FD]);
        assert_eq!(
            globals,
            Sub497ac0Globals {
                dword_72ae0c: 10,
                dword_72ae04: 20,
                dword_72ae08: 30
            }
        );
        assert_eq!(registrations.len(), 1);
        let regs = registrations[0];
        assert_eq!(regs.eax, 1);
        assert_eq!(regs.edx_ptr, ptr0);
        assert_eq!(regs.ecx_ptr, ptr1);
        assert_eq!(regs.ebx, 2);
        assert_eq!(regs.stack, [0, 1, 0, 0x0049_7A60]);
    }

    #[test]
    fn upgrade6_sub_460fc0_path_alloc_copy_and_full_load_arguments() {
        let events: SharedLog<String> = SharedLog::new();
        let a1 = 0xAAAA_u32;
        let a2 = 0x10000_u32;
        let handle = sub_460fc0(
            a1,
            a2,
            |name, base| {
                events.push(format!("path {name} {base}"));
                match name {
                    "hel.fce" => (5, 7),
                    "hel00.tga" => (9, 8),
                    _ => unreachable!(),
                }
            },
            |eax, edx, ebx| {
                events.push(format!("545990 {eax:x} {edx} {ebx}"));
                0x2000
            },
            |eax, edx, ebx| {
                events.push(format!("548660 {eax:x} {edx:x} {ebx}"));
            },
            |eax| events.push(format!("4ef280 {eax:x}")),
            |load| {
                events.push(format!(
                    "4ef920 {:x} {:x} {:x} {:x} {:?}",
                    load.eax, load.edx, load.ecx, load.ebx, load.stack
                ));
            },
        );
        assert_eq!(handle, 0x2000);
        assert_eq!(
            events.snapshot(),
            vec![
                format!("path hel.fce {a2}"),
                "545990 593b14 7 0".to_string(),
                format!("548660 {:x} 2000 7", a2 + 5),
                "4ef280 2000".to_string(),
                format!("path hel00.tga {a2}"),
                format!("4ef920 2000 {:x} 0 {:x} [0, 1, 0]", a2 + 9, a1),
            ]
        );

        // Typed assertion of the recovered 4EF920 register bundle.
        let mut got = None;
        let _ = sub_460fc0(
            a1,
            a2,
            |_, _| (5, 7),
            |_, _, _| 0x2000,
            |_, _, _| {},
            |_| {},
            |load| {
                got = Some(load);
            },
        );
        let load = got.unwrap();
        assert_eq!(load.eax, 0x2000);
        assert_eq!(load.edx, a2 + 5);
        assert_eq!(load.ecx, 0);
        assert_eq!(load.ebx, a1);
        assert_eq!(load.stack, [0, 1, 0]);
    }

    #[test]
    fn upgrade6_sub_5261d0_uses_87f34c_as_argument_and_release_result() {
        let mut state = Sub5261d0State {
            dword_87f340: 1,
            dword_87f34c: 0x5555,
            dword_87f354: 0,
        };
        let events = SharedLog::new();
        let result = sub_5261d0(
            &mut state,
            0xABCD,
            || events.push("526130"),
            |arg| {
                events.push("54a8ac");
                assert_eq!(arg, 0x5555);
                0x1234
            },
            |arg| {
                events.push("545b30");
                assert_eq!(arg, 0x9999);
            },
        );
        assert_eq!(result, 0x1234);
        assert_eq!(events.snapshot(), vec!["526130", "54a8ac"]);
        assert_eq!(
            state,
            Sub5261d0State {
                dword_87f340: 0,
                dword_87f34c: 0x5555,
                dword_87f354: 0
            }
        );

        let mut state = Sub5261d0State {
            dword_87f340: 1,
            dword_87f34c: 0x5555,
            dword_87f354: 0x9999,
        };
        let events = SharedLog::new();
        let result = sub_5261d0(
            &mut state,
            0xABCD,
            || events.push("526130"),
            |_| 0x1234,
            |arg| {
                events.push("545b30");
                assert_eq!(arg, 0x9999);
            },
        );
        assert_eq!(result, 1);
        assert_eq!(events.snapshot(), vec!["526130", "545b30"]);
        assert_eq!(state.dword_87f340, 0);
        assert_eq!(state.dword_87f354, 0);

        let mut state = Sub5261d0State::default();
        let result = sub_5261d0(
            &mut state,
            -77,
            || unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(result, -77);
    }

    #[test]
    fn upgrade6_sub_472720_single_index_feeds_resolve_and_raw_table_lookup() {
        let mut calls = Vec::new();
        let result = sub_472720(
            0x100,
            |idx| {
                calls.push(("resolve", idx));
                0x100
            },
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(result, 0x210);
        assert_eq!(calls, vec![("resolve", 0x100)]);

        for (index, expected_table) in [(0i32, 0), (499, 0), (500, 1), (599, 1)] {
            let mut calls = Vec::new();
            let table = if expected_table == 0 {
                sub_472720(
                    index,
                    |_| 0,
                    |idx| {
                        calls.push(("a", idx));
                        1000 + idx
                    },
                    |_| unreachable!(),
                )
            } else {
                sub_472720(
                    index,
                    |_| 0,
                    |_| unreachable!(),
                    |idx| {
                        calls.push(("b", idx));
                        2000 + idx
                    },
                )
            };
            assert_eq!(
                calls,
                vec![(if expected_table == 0 { "a" } else { "b" }, index)]
            );
            assert_eq!(
                table,
                if expected_table == 0 {
                    1000 + index
                } else {
                    2000 + index
                }
            );
        }

        let result = sub_472720(600, |_| 0, |_| unreachable!(), |_| unreachable!());
        assert_eq!(result, 0);
        // The signed comparison sends negative indices to the first table too.
        let result = sub_472720(
            -1,
            |_| 0,
            |idx| {
                assert_eq!(idx, -1);
                -9
            },
            |_| unreachable!(),
        );
        assert_eq!(result, -9);
    }

    #[test]
    fn upgrade6_sub_4e04d0_all_four_table_and_size_branches() {
        // (a1, a4, expected_eax, expected_ebx)
        let cases = [
            (0, 0, 0x007C_4724, 0x4C),
            (1, 0, 0x007C_4770, 0x4C),
            (1, 1, 0x007C_47BC, 0x4C),
            (1, 2, 0x007C_4770, 0x98),
            (1, -1, 0x007C_4770, 0x98),
        ];
        for (a1, a4, table, size) in cases {
            let events = SharedLog::new();
            let result = sub_4e04d0(
                a1,
                0x1234,
                0x7777,
                a4,
                |eax, edx, ecx| events.push(("4e1340", eax, edx, ecx)),
                |eax, edx, ebx| {
                    events.push(("548660", eax, edx, ebx));
                    0x99
                },
            );
            assert_eq!(result, 0x99);
            assert_eq!(events.snapshot()[0], ("4e1340", a1, a4, 0x7777));
            assert_eq!(events.snapshot()[1], ("548660", table, 0x1234, size));
            assert_eq!(events.len(), 2);
        }
    }

    #[test]
    fn upgrade6_sub_551e40_release_arguments_marker_and_constant_final_result() {
        let mut words = [0u32; 14];
        words[11] = 0x1111;
        words[12] = 0x2222;
        words[13] = 0x3333;
        let events: SharedLog<(&'static str, u32, u32)> = SharedLog::new();
        let result = sub_551e40(
            0x9999,
            &mut words,
            |eax, edx| events.push(("551040", eax, edx)),
            |eax| events.push(("56aef0", eax, 0)),
            |eax| events.push(("545b30", eax, 0)),
        );
        assert_eq!(result, 1);
        assert_eq!(words[0], 0x5749_4E6B);
        assert_eq!(
            events.snapshot(),
            vec![
                ("551040", 0x009E_D650, 0x3333),
                ("56aef0", 0x1111, 0),
                ("56aef0", 0x2222, 0),
                ("545b30", 0x9999, 0),
            ]
        );

        let mut words = [0u32; 14];
        words[13] = 7;
        let events: SharedLog<(&'static str, u32, u32)> = SharedLog::new();
        let result = sub_551e40(
            0x9999,
            &mut words,
            |eax, edx| events.push(("551040", eax, edx)),
            |eax| events.push(("56aef0", eax, 0)),
            |eax| events.push(("545b30", eax, 0)),
        );
        assert_eq!(result, 1);
        assert_eq!(
            events.snapshot(),
            vec![("551040", 0x009E_D650, 7), ("545b30", 0x9999, 0)]
        );
    }

    #[test]
    fn upgrade6_sub_52f4f0_saves_restores_level_and_passes_correct_slots() {
        let mut level = 0x1234;
        let mut slots = [0x55, 0x66];
        let events: SharedLog<(&'static str, i32, i32)> = SharedLog::new();
        let result = sub_52f4f0(
            &mut level,
            &mut slots,
            |eax, current| {
                events.push(("5524e0", eax, current));
            },
            |eax, current| {
                events.push(("545b30", eax, current));
            },
        );
        assert_eq!(result, 0x1234);
        assert_eq!(level, 0x1234);
        assert_eq!(slots, [0, 0]);
        assert_eq!(
            events.snapshot(),
            vec![("5524e0", 0x55, 16), ("545b30", 0x66, 16)]
        );

        let mut level = 0x4321;
        let mut slots = [0, 0x66];
        let events: SharedLog<(i32, i32)> = SharedLog::new();
        let result = sub_52f4f0(
            &mut level,
            &mut slots,
            |_, _| unreachable!(),
            |eax, current| {
                events.push((eax, current));
            },
        );
        assert_eq!(result, 0x4321);
        assert_eq!(level, 0x4321);
        assert_eq!(slots, [0, 0]);
        assert_eq!(events.snapshot(), vec![(0x66, 16)]);

        let mut level = -5;
        let mut slots = [0, 0];
        let result = sub_52f4f0(
            &mut level,
            &mut slots,
            |_, _| unreachable!(),
            |_, _| unreachable!(),
        );
        assert_eq!(result, -5);
        assert_eq!(level, -5);
    }

    #[test]
    fn upgrade6_sub_5104d0_memset_64_and_all_branch_arguments() {
        let mut record = [0u8; 72];
        record[0x44..0x48].copy_from_slice(&0x01020304u32.to_le_bytes());
        let record_ptr = record.as_ptr() as usize;

        // a1 == 0: 510570(EAX=a2,EDX=&buf) then 514AC0(EAX=0,EDX=field44,EBX=&buf)
        let mut buf = [0xAAu8; 64];
        let mut stored = 0;
        let events = SharedLog::new();
        let result = sub_5104d0(
            0,
            &record,
            &mut stored,
            &mut buf,
            |eax, edx| events.push(("510570", eax, edx)),
            |eax, edx, ebx| {
                events.push(("514ac0", eax as usize, ebx));
                assert_eq!(edx, 0x01020304);
                0x55
            },
            |_, _, _| unreachable!(),
        );
        assert_eq!(result, 0x55);
        assert_eq!(buf, [0u8; 64]);
        assert_eq!(
            events.snapshot()[0],
            ("510570", record_ptr, buf.as_ptr() as usize)
        );
        assert_eq!(events.snapshot()[1], ("514ac0", 0, buf.as_ptr() as usize));

        // a1 == -36: 514AC0 then store and 517360(EAX=0x1B,EDX=&stored,EBX=0)
        let mut buf = [0xAAu8; 64];
        let mut stored = 0;
        let events = SharedLog::new();
        let result = sub_5104d0(
            -36,
            &record,
            &mut stored,
            &mut buf,
            |_, _| unreachable!(),
            |eax, edx, ebx| {
                events.push(("514ac0", eax as usize, ebx));
                assert_eq!((eax, edx), (0, 0x01020304));
                0x55
            },
            |eax, slot, ebx| {
                events.push(("517360", eax as usize, ebx as usize));
                assert_eq!(*slot, 0x01020304);
                *slot = 0x7777;
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!(stored, 0x7777);
        assert_eq!(events.len(), 2);

        // Other a1: 514AC0(EAX=a1,EDX=field44,EBX=&buf)
        let mut buf = [0xAAu8; 64];
        let buf_ptr = buf.as_ptr() as usize;
        let mut stored = 0;
        let result = sub_5104d0(
            9,
            &record,
            &mut stored,
            &mut buf,
            |_, _| unreachable!(),
            |eax, edx, ebx| {
                assert_eq!((eax, edx), (9, 0x01020304));
                assert_eq!(ebx, buf_ptr);
                0x66
            },
            |_, _, _| unreachable!(),
        );
        assert_eq!(result, 0x66);
        assert_eq!(buf, [0u8; 64]);
    }

    #[test]
    fn upgrade6_sub_460f40_copies_field_1f38_and_full_constructor_sequence() {
        let events: SharedLog<String> = SharedLog::new();
        let result = sub_460f40(
            0xAAAA,
            0x10000,
            |name, base| {
                events.push(format!("path {name} {base}"));
                (5, 7)
            },
            |eax, edx, ebx| {
                events.push(format!("545990 {eax:x} {edx} {ebx}"));
                0x2000
            },
            |eax, edx, ebx| events.push(format!("548660 {eax:x} {edx:x} {ebx}")),
            |eax| events.push(format!("4ef280 {eax:x}")),
            |a1| {
                events.push(format!("read_source {a1:x}"));
                0x12345678
            },
        );
        assert_eq!(result.handle, 0x2000);
        assert_eq!(result.field_1f38, 0x12345678);
        assert_eq!(
            events.snapshot(),
            vec![
                "path car.fce 65536".to_string(),
                "545990 593b0b 7 0".to_string(),
                "548660 10005 2000 7".to_string(),
                "4ef280 2000".to_string(),
                "read_source aaaa".to_string(),
            ]
        );
    }

    #[test]
    fn upgrade6_sub_5099c0_builds_four_vectors_and_threads_all_registers() {
        let mut entries = [
            [1.0f32, 0.0, 2.0],
            [3.0, 0.0, 4.0],
            [5.0, 0.0, 6.0],
            [7.0, 0.0, 8.0],
        ];
        let a1 = 0x5000u32;
        let a2 = 0x8000u32;
        let mut seen_vectors: Option<[f32; 12]> = None;
        let mut prepare_regs = None;
        let mut eval_args = Vec::new();
        let result = sub_5099c0(
            a1,
            a2,
            [2.0, 3.0, 4.0],
            &mut entries,
            |eax, ecx, vectors, ebx, stack| {
                assert_eq!(eax, 4);
                assert_eq!(ecx, a1 + 8);
                assert_eq!(ebx, a1 + 0x34);
                assert_eq!(stack, a2);
                seen_vectors = Some(*vectors);
                prepare_regs = Some((eax, ecx, ebx, stack));
                0
            },
            |eax, edx, ebx, ecx| {
                eval_args.push((eax, edx, ebx, ecx));
                let index = ((ebx - a2) / 12) as f32;
                index + 0.5
            },
        );
        assert_eq!(result, 3);
        assert_eq!(
            seen_vectors,
            Some([-2.0, -3.0, 4.0, 2.0, -3.0, 4.0, 2.0, -3.0, -4.0, -2.0, -3.0, -4.0])
        );
        assert!(prepare_regs.is_some());
        assert_eq!(
            eval_args,
            vec![
                (a1 + 0xA4, a1 + 0xC8, a2, a1 + 8),
                (a1 + 0xA4, a1 + 0xC8, a2 + 12, a1 + 8),
                (a1 + 0xA4, a1 + 0xC8, a2 + 24, a1 + 8),
                (a1 + 0xA4, a1 + 0xC8, a2 + 36, a1 + 8),
            ]
        );
        assert_eq!(entries[0], [1.0, 0.5, 2.0]);
        assert_eq!(entries[1], [3.0, 1.5, 4.0]);
        assert_eq!(entries[2], [5.0, 2.5, 6.0]);
        assert_eq!(entries[3], [7.0, 3.5, 8.0]);
    }

    #[test]
    fn upgrade6_sub_517220_reloads_state_between_ticks_and_threads_eax() {
        let mut state = 0;
        let events: SharedLog<(&'static str, i32)> = SharedLog::new();
        let result = sub_517220(
            &mut state,
            3,
            || {
                events.push(("5469b0", 0));
                0x1234
            },
            |eax, state| {
                events.push(("546a20", eax));
                if events.len() <= 5 {
                    *state = 0x5555;
                }
                0x2222
            },
            |eax, _| {
                events.push(("517400", eax));
                0x3333
            },
        );
        assert_eq!(result, None);
        assert_eq!(state, 0x5555);
        // tick receives the reloaded state at each head; frame receives the
        // tick's returned EAX (not the state slot).
        let snapshot = events.snapshot();
        assert_eq!(
            &snapshot[0..3],
            [("5469b0", 0), ("546a20", 0x1234), ("517400", 0x2222)]
        );
        assert_eq!(events.snapshot()[3], ("546a20", 0x5555));
        assert_eq!(events.snapshot()[4], ("517400", 0x2222));
        assert_eq!(events.len(), 1 + 3 * 2);
    }
}
