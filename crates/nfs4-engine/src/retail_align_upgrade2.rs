//! Complete register- and control-flow models for partial ledger rows
//! upgraded in `build/recon/ledger_upgrades/p2-upgrade2.md`.
//!
//! Each model below completes an existing partial row from
//! `docs/FUNCTION_ALIGNMENT.md`.  The evidence comes from the Hex-Rays body in
//! `re/decompiled/all/*.c` and, for the register arguments that Hex-Rays
//! dropped (`v1 // ecx`, `v2 // edx`, ...), from the exact instruction stream
//! of `re/ida/bin/nfs4.exe` (image base `0x400000`).  The useful questions
//! for those dropped registers were: which register is written before the
//! call, and does the callee restore it on the way out?  The answers are
//! recorded next to each model and pinned by the tests further down.

// ---------------------------------------------------------------------------
// 0x0044F500
// ---------------------------------------------------------------------------

/// One `sub_4E4F10` call made by `sub_44F500` (`0x0044F500`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub44f500Call {
    pub eax: u32,
    pub ecx: i32,
    pub edx: i32,
}

/// Observable result of `sub_44F500`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub44f500Result {
    pub return_eax: i32,
    pub dword_676168: i32,
    pub dword_67616c: i32,
}

/// Complete port of `sub_44F500` (`0x0044F500`).
///
/// `0044F505: mov eax,0x676158` / `0044F50A: mov ecx,1` / `0044F50F: call
/// 4e4f10`, then `0044F514: mov eax,0x67615c` / `0044F519: xor edx,edx` /
/// `0044F51B: call 4e4f10`.  `sub_4E4F10` pushes `ecx` and `edx`
/// (`004E4F10`, `004E4F11`) and restores both (`004E4FAE`, `004E4FAF`), so
/// the second call receives `ecx = 1` again and returns with `edx = 0`,
/// `ecx = 1`.  The two stores at `0044F520` / `0044F526` therefore write the
/// constant pair `(0, 1)`, independent of the callee's return value.  The
/// returned value is the second call's EAX.
pub fn sub_44f500_upgrade(
    edx_in: i32,
    mut call: impl FnMut(Sub44f500Call) -> i32,
) -> Sub44f500Result {
    let _discarded = call(Sub44f500Call {
        eax: 0x0067_6158,
        ecx: 1,
        edx: edx_in,
    });
    let return_eax = call(Sub44f500Call {
        eax: 0x0067_615c,
        ecx: 1,
        edx: 0,
    });
    Sub44f500Result {
        return_eax,
        dword_676168: 0,
        dword_67616c: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x0047DB80
// ---------------------------------------------------------------------------

/// Register and stack arguments of each `sub_49F990` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub47db80Call {
    pub eax: i32,
    pub edx: i32,
    pub ebx: i32,
    pub ecx: i32,
    /// Top of the two pushed dwords at the `call` instruction.
    pub stack_top_ecx: i32,
    /// The dword pushed first (second from the top at the `call`).
    pub stack_second: u32,
}

/// Complete port of `sub_47DB80` (`0x0047DB80`).
///
/// Hex-Rays declared `a1@ecx, a2@esi` and lost the other incoming
/// registers.  The prologue at `0047DB92..0047DBA6` calls
/// `sub_49F990(eax=orig eax, edx=orig edx, ebx=orig ebx, ecx=0, stack=[orig
/// ecx, 0xFF000000])`; the second call at `0047DBAB..0047DBC0` uses
/// `edx=orig edx+1`, `ebx=orig ebx+1`, `ecx=0`, `stack=[orig ecx,
/// [ebp+8]]`.  The return at `0047DBC5: mov eax,esi` is ESI, so the result is
/// the caller's ESI value and not one of the colour arguments.  `ret 4`
/// removes the single stack parameter.
#[allow(clippy::too_many_arguments)]
pub fn sub_47db80_upgrade(
    eax_in: i32,
    edx_in: i32,
    ebx_in: i32,
    ecx_in: i32,
    stack_arg: i32,
    esi_in: i32,
    mut draw: impl FnMut(Sub47db80Call),
) -> i32 {
    draw(Sub47db80Call {
        eax: eax_in,
        edx: edx_in,
        ebx: ebx_in,
        ecx: 0,
        stack_top_ecx: ecx_in,
        stack_second: 0xff00_0000,
    });
    draw(Sub47db80Call {
        eax: eax_in,
        edx: edx_in.wrapping_add(1),
        ebx: ebx_in.wrapping_add(1),
        ecx: 0,
        stack_top_ecx: ecx_in,
        stack_second: stack_arg as u32,
    });
    esi_in
}

// ---------------------------------------------------------------------------
// 0x00488AF0
// ---------------------------------------------------------------------------

/// Complete port of `sub_488AF0` (`0x00488AF0`).
///
/// `00488AFD: test byte ptr [eax+0xb],4` / `00488B01: jne` / `00488B03:
/// mov eax,1`: a clear bit returns true immediately.  Otherwise
/// `00488B10: mov edx,[eax+0x5e]` / `00488B13: sar edx,0x10` /
/// `00488B19: call 487c50` (`00487C50` writes only EAX) / `00488B1E: cmp
/// eax,edx` / `jle`: the strict signed comparison is `count > (field_5e >>
/// 16)`.  The old helper took EDX as an unconstrained input.
pub fn sub_488af0_upgrade(
    a1: i32,
    flags_byte_at_11: u8,
    field_5e: i32,
    mut call_487c50: impl FnMut(i32) -> i32,
) -> bool {
    if flags_byte_at_11 & 4 == 0 {
        return true;
    }
    let threshold = field_5e >> 16;
    call_487c50(a1) > threshold
}

// ---------------------------------------------------------------------------
// 0x004893D0
// ---------------------------------------------------------------------------

/// Complete port of `sub_4893D0` (`0x004893D0`).
///
/// `004893DF: call 487c50` / `004893E4: dec eax` / `004893E5: cmp eax,
/// [ebp-8]` / `004893E8: jge` is the signed guard `count - 1 >= index`.
/// `004893F0..004893F6: mov edx,[ebp-8]; mov eax,[ebp-0xc]; call 488450`
/// passes `(eax=a1, edx=a2)` and stores EAX in `v6`.  `004893FE..00489404`
/// calls `sub_4889F0(eax=a1, edx=v6)`; Hex-Rays' third argument `v3` is
/// simply ECX as left by `sub_488450`, which the closure returns next to
/// EAX.  The result is `sub_4889F0`'s EAX.
pub fn sub_4893d0_upgrade(
    a1: i32,
    a2: i32,
    mut count_487c50: impl FnMut(i32) -> i32,
    mut lookup_488450: impl FnMut(i32, i32) -> (i32, i32),
    mut apply_4889f0: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let count = count_487c50(a1);
    if count.wrapping_sub(1) < a2 {
        return 0;
    }
    let (v6, ecx_after_488450) = lookup_488450(a1, a2);
    apply_4889f0(a1, v6, ecx_after_488450)
}

// ---------------------------------------------------------------------------
// 0x004950D0
// ---------------------------------------------------------------------------

/// Register bundle passed to each `sub_530080` conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4950d0ConvertCall {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
}

/// Register and stack bundle passed to `sub_481A00`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4950d0Register {
    pub eax: i32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: i32,
    /// C declaration order of the four stack arguments.
    pub stack: [i32; 4],
}

/// The four dwords written by `sub_4950D0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4950d0Globals {
    pub dword_5b81b4: i32,
    pub dword_729ce0: i32,
    pub dword_729ce4: i32,
    pub dword_729ce8: i32,
}

/// Complete port of `sub_4950D0` (`0x004950D0`).
///
/// The decompiler showed two "lost" conversion arguments, but
/// `004950F3: mov eax,0x2fb` and `00495102: mov eax,0x2fc` are literals:
/// the three calls are `sub_530080(eax=a1)`, `sub_530080(eax=0x2FB)`,
/// `sub_530080(eax=0x2FC)`.  `00530080` saves and restores ECX and EDX
/// (`00530080`, `00530081`, `005300D2`, `005300D3`), so all three receive
/// `edx=a2, ecx=a1, ebx=ebx_in`.  Their EAX results go to `0x729CE0`,
/// `0x729CE4`, `0x729CE8` (`004950EE`, `004950FD`, `00495126`).
/// The registrar bundle at `0049510C..00495130` is `eax=1`,
/// `edx=0x729CE0`, `ecx=0x729CE4`, `ebx=2`, stack `[0, 1, 0,
/// 0x495040]`; its EAX is the return value.
pub fn sub_4950d0_upgrade(
    a1: i32,
    a2: i32,
    ebx_in: i32,
    globals: &mut Sub4950d0Globals,
    mut convert_530080: impl FnMut(Sub4950d0ConvertCall) -> i32,
    mut start_481a00: impl FnMut(Sub4950d0Register) -> i32,
) -> i32 {
    globals.dword_5b81b4 = a2;
    let convert = |eax: i32| Sub4950d0ConvertCall {
        eax,
        edx: a2,
        ecx: a1,
        ebx: ebx_in,
    };
    globals.dword_729ce0 = convert_530080(convert(a1));
    globals.dword_729ce4 = convert_530080(convert(0x2fb));
    globals.dword_729ce8 = convert_530080(convert(0x2fc));
    start_481a00(Sub4950d0Register {
        eax: 1,
        edx: 0x0072_9ce0,
        ecx: 0x0072_9ce4,
        ebx: 2,
        stack: [0, 1, 0, 0x0049_5040],
    })
}

// ---------------------------------------------------------------------------
// 0x004972A0
// ---------------------------------------------------------------------------

/// Complete port of `sub_4972A0` (`0x004972A0`).
///
/// `004972B3: xor edx,edx` / `004972B5: call 4964f0`, then
/// `004972BA: mov dword_72adf4,edx` stores the callee's EDX result, and
/// `004972C0: mov eax,[ebp-0xc]` returns the original `a1`.  The following
/// `inc dword ptr [ebp-4]` bumps only a stack copy, not EAX.  The closure
/// returns `(eax, edx)` of `sub_4964F0`; its EAX half is discarded.
pub fn sub_4972a0_upgrade(
    a1: i32,
    dword_72adf4: &mut i32,
    mut call_4964f0: impl FnMut(i32, i32) -> (i32, i32),
) -> i32 {
    let (_discarded_eax, edx_out) = call_4964f0(a1, 0);
    *dword_72adf4 = edx_out;
    a1
}

// ---------------------------------------------------------------------------
// 0x00505F10
// ---------------------------------------------------------------------------

/// Base of the `sub_4917C0` lookup table (`0x68C870` in the retail image).
pub const SUB_505F10_TABLE_BASE: u32 = 0x0068_c870;
/// Stride of one `sub_4917C0` entry: `7 * 7` from the assembly (48).
pub const SUB_505F10_STRIDE: i32 = 48;

/// Complete port of `sub_505F10` (`0x00505F10`).
///
/// `00505F1D: mov edx,[eax+0x74]` / `00505F20: sar edx,0x10` sets the
/// second argument of the final call.  `00505F26: call 4917C0` resolves the
/// first: `004917C0` saves and restores EDX, and computes EAX as
/// `0x68C870 + 48 * ((dword [a1+2]) >> 16)` (`004917CD..004917DF`).  The
/// tail `00505F2B: call 505530` therefore receives the resolved pointer in
/// EAX and the arithmetic-shifted `field_74` in EDX; its EAX is returned.
/// The old helper took EDX as an arbitrary caller input.
pub fn sub_505f10_upgrade(
    field_2: i32,
    field_74: i32,
    mut call_505530: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let entry = field_2 >> 16;
    let scaled = entry.wrapping_mul(SUB_505F10_STRIDE) as u32;
    let resolved = SUB_505F10_TABLE_BASE.wrapping_add(scaled) as i32;
    call_505530(resolved, field_74 >> 16)
}

// ---------------------------------------------------------------------------
// 0x005223C0
// ---------------------------------------------------------------------------

/// Complete port of `sub_5223C0` (`0x005223C0`).
///
/// `005223C5: mov edx,[0x867504]` / `test edx,edx` / `je 5223de` returns
/// the incoming EAX unchanged (not `None`) when the gate is zero.  Otherwise
/// `005223CF: mov eax,edx` / `005223D1: xor ecx,ecx` / `call 545b30` passes
/// the old gate value in both EAX and EDX and `ecx=0`; afterwards
/// `005223D8: mov [0x867504],ecx` stores the callee's ECX result and the
/// callee's EAX is returned.  `sub_545B30` restores ECX from its saved
/// stack copy, but the closure-result model keeps the register explicit.
pub fn sub_5223c0_upgrade(
    flag_867504: &mut i32,
    eax_in: i32,
    mut call_545b30: impl FnMut(i32, i32, i32) -> (i32, i32),
) -> i32 {
    let old_flag = *flag_867504;
    if old_flag == 0 {
        return eax_in;
    }
    let (result, ecx_out) = call_545b30(old_flag, old_flag, 0);
    *flag_867504 = ecx_out;
    result
}

// ---------------------------------------------------------------------------
// 0x00525180
// ---------------------------------------------------------------------------

/// Register bundle passed to `sub_54B010` by `sub_525180`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub525180Call {
    pub eax: i32,
    pub ecx: i32,
    pub edx: i32,
    pub ebx: i32,
}

/// Complete port of `sub_525180` (`0x00525180`).
///
/// `00525184: cmp dword ptr [0x87ee68],0` / `je 52519f` returns incoming
/// EAX when disabled.  When enabled, `0052518D: mov eax,[0x87ee64]` supplies
/// the payload (the decompiler printed the literal `0`), `00525192: xor
/// ecx,ecx` clears ECX, and `00525194: call 54b010` sees the incoming EDX
/// and EBX unchanged.  `00525199: mov [0x87ee68],ecx` stores the returned
/// ECX; the returned EAX is returned to the caller.
pub fn sub_525180_upgrade(
    flag_87ee68: &mut i32,
    payload_87ee64: i32,
    eax_in: i32,
    edx_in: i32,
    ebx_in: i32,
    mut call_54b010: impl FnMut(Sub525180Call) -> (i32, i32),
) -> i32 {
    if *flag_87ee68 == 0 {
        return eax_in;
    }
    let (result, ecx_out) = call_54b010(Sub525180Call {
        eax: payload_87ee64,
        ecx: 0,
        edx: edx_in,
        ebx: ebx_in,
    });
    *flag_87ee68 = ecx_out;
    result
}

// ---------------------------------------------------------------------------
// 0x00526130
// ---------------------------------------------------------------------------

/// Registers visible at a `sub_526130` tail call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub526130Call {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
}

/// Complete port of `sub_526130` (`0x00526130`).
///
/// `00526134: cmp dword ptr [0x87f338],0` / `je 52615c` leaves EAX (and
/// the other registers) untouched, so the disabled path returns `eax_in`
/// rather than "undefined".  When enabled, `0052613D: mov dword ptr
/// [0x87f348],1` sets the flag before `00526147: call 526020`; that call
/// receives the unchanged incoming `eax`, `edx`, `ecx`.  Then
/// `0052614C: mov eax,0x64` / `00526151: mov edx,[0x7c3cf0]` /
/// `00526157: call 41f4c0` forwards the callee's ECX output as the hidden
/// third argument (the decompiler's `v0`) and returns EAX.
pub fn sub_526130_upgrade(
    enabled: bool,
    eax_in: i32,
    edx_in: i32,
    ecx_in: i32,
    flag_87f348: &mut i32,
    dword_7c3cf0: i32,
    mut call_526020: impl FnMut(Sub526130Call) -> (i32, i32),
    mut call_41f4c0: impl FnMut(Sub526130Call) -> i32,
) -> i32 {
    if !enabled {
        return eax_in;
    }
    *flag_87f348 = 1;
    let (_discarded_eax, ecx_after_526020) = call_526020(Sub526130Call {
        eax: eax_in,
        edx: edx_in,
        ecx: ecx_in,
    });
    call_41f4c0(Sub526130Call {
        eax: 100,
        edx: dword_7c3cf0,
        ecx: ecx_after_526020,
    })
}

// ---------------------------------------------------------------------------
// 0x0053C340
// ---------------------------------------------------------------------------

/// Register bundle of the `sub_4E4F10` store and the `sub_517360` dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53c340Call {
    pub eax: u32,
    pub ecx: i32,
    pub edx: i32,
    pub ebx: u32,
}

/// Complete port of `sub_53C340` (`0x0053C340`).
///
/// `0053C345..0053C34F` first calls `sub_4E4F10` with `eax=0x8AF1B0`,
/// `ebx=0x53C490`, the incoming `this` in ECX and the incoming EDX.
/// `sub_4E4F10` pushes ECX at `004E4F10` and pops it at `004E4FAF` (it also
/// pushes/pops EDX), and never writes EBX itself; consequently the
/// decompiler's lost `v1` is just `this`.  The tail `0053C354..0053C35B`
/// clears EDX and calls `sub_517360(eax=28, edx=0, ecx=this, ebx=0x53C490)`
/// and returns its EAX.  The old helper accepted `v1` separately instead of
/// reusing `this`.
pub fn sub_53c340_upgrade(
    this: i32,
    edx_in: i32,
    mut store_4e4f10: impl FnMut(Sub53c340Call),
    mut dispatch_517360: impl FnMut(Sub53c340Call) -> i32,
) -> i32 {
    store_4e4f10(Sub53c340Call {
        eax: 0x008a_f1b0,
        ecx: this,
        edx: edx_in,
        ebx: 0x0053_c490,
    });
    dispatch_517360(Sub53c340Call {
        eax: 28,
        ecx: this,
        edx: 0,
        ebx: 0x0053_c490,
    })
}

// ---------------------------------------------------------------------------
// 0x0053CA20
// ---------------------------------------------------------------------------

/// Call bundle of both `sub_4E52A0` invocations in `sub_53CA20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub53ca20Call {
    pub eax: u32,
    pub edx: i32,
    pub ecx: i32,
}

/// Complete port of `sub_53CA20` (`0x0053CA20`).
///
/// `0053CA2A..0053CA32` calls `sub_4E52A0(eax=0x8AF2D0, edx=a1, ecx=a2)`;
/// `0053CA37..0053CA3F` repeats it with `eax=0x8AF090, edx=a1` and the same
/// `ecx`.  `sub_4E52A0` pushes the incoming ECX at `004E52A1` and pops it at
/// `004E5349`, so the decompiler's `v2` is actually `a2`, not a separate
/// argument.  The second call's EAX is returned.
pub fn sub_53ca20_upgrade(
    a1: i32,
    a2: i32,
    mut dispatch_4e52a0: impl FnMut(Sub53ca20Call) -> i32,
) -> i32 {
    let _first = dispatch_4e52a0(Sub53ca20Call {
        eax: 0x008a_f2d0,
        edx: a1,
        ecx: a2,
    });
    dispatch_4e52a0(Sub53ca20Call {
        eax: 0x008a_f090,
        edx: a1,
        ecx: a2,
    })
}

// ---------------------------------------------------------------------------
// 0x00549C80
// ---------------------------------------------------------------------------

/// Complete port of `sub_549C80` (`0x00549C80`).
///
/// `00549C83: mov ecx,eax` saves `a1` in ECX and `00549C85: call 549c60`
/// runs with `eax=a1` and the incoming EDX (`sub_549C60` uses both, and its
/// `pop ecx` at `00549C7E` restores ECX to `a1`).  Therefore
/// `00549C91: lea eax,[ecx+1]` is always `a1 + 1`; `00549C8A: mov ebx,1`
/// and `00549C94: mov edx,ebx` supply the other two allocator arguments.
/// The result is `v1 + sub_52D420(a1+1, 1, 1)` (`00549C9B: add eax,esi`).
/// The old helper sourced the slot from a caller-chosen value instead.
pub fn sub_549c80_upgrade(
    a1: i32,
    edx_in: i32,
    mut lookup_549c60: impl FnMut(i32, i32) -> i32,
    mut alloc_52d420: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let v1 = lookup_549c60(a1, edx_in);
    let allocated = alloc_52d420(a1.wrapping_add(1), 1, 1);
    v1.wrapping_add(allocated)
}

// ---------------------------------------------------------------------------
// 0x00549EB0
// ---------------------------------------------------------------------------

/// Register bundle passed to `sub_52E200`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549eb0Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

/// Snapshot of the ECX object returned by `sub_52E200`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549eb0Target {
    /// Dword at ECX+0.
    pub base: u32,
    /// Signed byte at ECX+0x17.
    pub index_byte: i8,
}

/// Single dword store produced by `sub_549EB0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub549eb0Write {
    pub address: u32,
    pub value: u32,
}

/// Complete port of `sub_549EB0` (`0x00549EB0`).
///
/// `00549EB2: mov ecx,eax` saves `a1`; `00549EB7: mov eax,[eax+4]` and
/// `00549EBA: call 52e200` pass `eax=[a1+4], edx=a2, ecx=a1, ebx=a2+8`.
/// The target object is the callee's ECX result (`00549EBF..00549ED4`
/// read `[ecx+0x17]` and `[ecx]`), not `a1` directly as the old helper
/// assumed.  The byte is sign-extended and multiplied by 44
/// (`00549EC3..00549ECF`); the dword from `[a2+8]` (kept in EBX) is stored
/// at `base + 44 * index_byte + 0x24` (`00549EDA`), then EAX=1.
pub fn sub_549eb0_upgrade(
    a1: u32,
    field4: u32,
    a2_addr: u32,
    a2_words: &mut [u32; 3],
    mut call_52e200: impl FnMut(Sub549eb0Call, &mut [u32; 3]) -> Sub549eb0Target,
    mut write: impl FnMut(Sub549eb0Write),
) -> i32 {
    let target = call_52e200(
        Sub549eb0Call {
            eax: field4,
            edx: a2_addr,
            ecx: a1,
            ebx: a2_addr.wrapping_add(8),
        },
        a2_words,
    );
    let scaled = (target.index_byte as i32).wrapping_mul(44) as u32;
    write(Sub549eb0Write {
        address: target.base.wrapping_add(scaled).wrapping_add(0x24),
        value: a2_words[2],
    });
    1
}

// ---------------------------------------------------------------------------
// 0x00552050
// ---------------------------------------------------------------------------

/// Registers observed after `sub_5521C0` returns to `sub_552050`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub552050Compare {
    pub eax_nonzero: bool,
    pub edx_out: i32,
    pub ecx_out: i32,
}

/// Complete port of `sub_552050` (`0x00552050`).
///
/// `00552053: xor ebx,ebx` / `00552055: mov eax,ebx` makes the tick call
/// `sub_54A790` receive EAX=0 on every pass, and the loop re-enters at
/// `00552055`.  After `0055205C: call 552010`, `00552061..00552065` load
/// EAX=EDX=ECX=sample and call `sub_5521C0`.  If its EAX is zero
/// (`0055206C` fall-through) the function immediately returns ECX; if it is
/// nonzero, `00552076: test edx,edx` loops only when EDX is zero, otherwise
/// returns ECX via `0055207A..0055207C`.  There is no separate wait call and
/// a zero compare returns ECX rather than a sentinel; `round_limit` is only
/// a harness bound for the retail infinite loop (returns `None` when hit).
pub fn sub_552050_upgrade(
    mut tick_54a790: impl FnMut(i32),
    mut sample_552010: impl FnMut() -> i32,
    mut compare_5521c0: impl FnMut(i32, i32) -> Sub552050Compare,
    round_limit: u32,
) -> Option<i32> {
    for _ in 0..round_limit {
        tick_54a790(0);
        let v = sample_552010();
        let cmp = compare_5521c0(v, v);
        if !cmp.eax_nonzero || cmp.edx_out != 0 {
            return Some(cmp.ecx_out);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 0x005521E0
// ---------------------------------------------------------------------------

/// Complete port of `sub_5521E0` (`0x005521E0`).
///
/// `005521E1: mov edx,eax` copies the incoming EAX (`a1`) into EDX, then
/// `005521E3: call 552130` / `005521E8: add edx,eax` fixes the baseline at
/// `a1 + first_sample`.  The second sample is subtracted from that same
/// baseline (`005521EF: sub eax,edx`).  While negative, the loop
/// `005521F7..00552207` calls `54A790` with EAX=0, samples again and still
/// subtracts the unchanged EDX.  The old helper dropped `a1` and used a
/// moving baseline.
pub fn sub_5521e0_upgrade(
    a1: i32,
    mut clock_552130: impl FnMut() -> i32,
    mut wait_54a790: impl FnMut(i32),
) -> i32 {
    let first = clock_552130();
    let baseline = a1.wrapping_add(first);
    let mut result = clock_552130().wrapping_sub(baseline);
    while result < 0 {
        wait_54a790(0);
        result = clock_552130().wrapping_sub(baseline);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x005543F0 / 0x00554440
// ---------------------------------------------------------------------------

/// Registers of the `sub_56E3A0` probe in `sub_5543F0` / `sub_554440`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub554ProbeCall {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: i32,
}

/// Registers of the `sub_56DF30` consume call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub554ConsumeCall {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: i32,
}

/// Object returned by the probe; the real consumer reads `+0x20` and
/// `+0x18` from it, so the old caller-supplied block argument was wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub554Block {
    pub ptr: u32,
    pub word20: u32,
    pub word18: u32,
}

fn sub_554_probe(global_base: u32, entry_eax: i32) -> Sub554ProbeCall {
    let slot = global_base.wrapping_add(0x38);
    Sub554ProbeCall {
        eax: slot,
        ecx: slot,
        edx: 0x0055_3c20,
        ebx: entry_eax,
    }
}

fn sub_554_consume(global_base: u32, entry_eax: i32, block: Sub554Block) -> Sub554ConsumeCall {
    Sub554ConsumeCall {
        eax: global_base.wrapping_add(0x1c),
        ecx: block.ptr,
        edx: block.ptr,
        ebx: entry_eax,
    }
}

/// Complete port of `sub_5543F0` (`0x005543F0`).
///
/// `005543F3: mov ecx,[0x9e9510]` / `005543FE: add ecx,0x38` /
/// `005543F9: mov edx,0x553c20` / `00554401: mov ebx,eax` /
/// `00554403: mov eax,ecx` / `00554405: call 56e3a0`.  The closure gets
/// that full bundle and returns the probe's EAX pointer (null means 0 is
/// returned at `00554410`).  For a non-null pointer P, the consume call is
/// `eax=[0x9e9510]+0x1c, edx=ecx=P, ebx=entry_eax` (`00554416..00554420`);
/// `sub_56DF30` restores ECX (`0056DF31`, `0056DF6B`), so the following
/// `00554425: cmp dword ptr [ecx+0x20],0` reads the probe object P.  When
/// nonzero it returns `[P+0x18]` (`0055442B`), otherwise 0.
pub fn sub_5543f0_upgrade(
    global_base: u32,
    entry_eax: i32,
    mut probe_56e3a0: impl FnMut(Sub554ProbeCall) -> Option<Sub554Block>,
    mut consume_56df30: impl FnMut(Sub554ConsumeCall),
) -> i32 {
    let probe_call = sub_554_probe(global_base, entry_eax);
    let Some(block) = probe_56e3a0(probe_call) else {
        return 0;
    };
    consume_56df30(sub_554_consume(global_base, entry_eax, block));
    if block.word20 != 0 {
        block.word18 as i32
    } else {
        0
    }
}

/// Complete port of `sub_554440` (`0x00554440`).
///
/// Same probe and consume bundles as [`sub_5543f0_upgrade`]: the probe
/// passes `eax=ecx=[0x9e9510]+0x38, edx=0x553c20, ebx=entry_eax`
/// (`00554443..00554455`) and the consume passes
/// `eax=[0x9e9510]+0x1c, edx=ecx=P, ebx=entry_eax` (`00554464..0055446E`).
/// A null probe returns its zero EAX at `00554460`; for P the tail returns 1
/// when `[P+0x20]` is nonzero (`00554479`) and -1 otherwise (`00554482`).
pub fn sub_554440_upgrade(
    global_base: u32,
    entry_eax: i32,
    mut probe_56e3a0: impl FnMut(Sub554ProbeCall) -> Option<Sub554Block>,
    mut consume_56df30: impl FnMut(Sub554ConsumeCall),
) -> i32 {
    let probe_call = sub_554_probe(global_base, entry_eax);
    let Some(block) = probe_56e3a0(probe_call) else {
        return 0;
    };
    consume_56df30(sub_554_consume(global_base, entry_eax, block));
    if block.word20 != 0 {
        1
    } else {
        -1
    }
}

// ---------------------------------------------------------------------------
// 0x005574C0
// ---------------------------------------------------------------------------

/// One constructor / registration call made by `sub_5574C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5574c0Call {
    pub eax: u32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
}

/// Register pair returned by the registration call (`sub_559898`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5574c0Registration {
    pub eax: i32,
    pub ecx: u32,
}

/// Complete port of `sub_5574C0` (`0x005574C0`).
///
/// A nonzero gate returns incoming EAX directly (`005574C1..005574CC`).
/// Otherwise the two `sub_56DE80` calls have
/// `eax=0x9EC374/0x9EC358, edx=0, ebx=0, ecx=this` (`005574CF..005574E4`;
/// `0056DE80` restores ECX).  `005574E9..005574F3` calls `sub_559898` with
/// `eax=0x557320, ecx=1`; this jumps to `sub_559830`, which returns EAX=0
/// (`0055984A: xor eax,eax`) and leaves ECX=1.  `005574F8: mov
/// [0x5c5794],ecx` publishes that ECX and the function returns the
/// registration's EAX.  The old helper returned a caller-supplied number
/// and `None`, neither of which is the retail result.
pub fn sub_5574c0_upgrade(
    dword_5c5794: &mut u32,
    this_ecx: i32,
    eax_in: i32,
    mut ctor_56de80: impl FnMut(Sub5574c0Call),
    mut register_559898: impl FnMut(Sub5574c0Call) -> Sub5574c0Registration,
) -> i32 {
    if *dword_5c5794 != 0 {
        return eax_in;
    }
    ctor_56de80(Sub5574c0Call {
        eax: 0x009e_c374,
        edx: 0,
        ecx: this_ecx,
        ebx: 0,
    });
    ctor_56de80(Sub5574c0Call {
        eax: 0x009e_c358,
        edx: 0,
        ecx: this_ecx,
        ebx: 0,
    });
    let reg = register_559898(Sub5574c0Call {
        eax: 0x0055_7320,
        edx: 0,
        ecx: 1,
        ebx: 0,
    });
    *dword_5c5794 = reg.ecx;
    reg.eax
}

// ---------------------------------------------------------------------------
// 0x0055C790
// ---------------------------------------------------------------------------

/// Register bundle of the two callees in `sub_55C790`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55c790Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: i32,
    pub ebx: i32,
}

/// Complete port of `sub_55C790` (`0x0055C790`).
///
/// `0055C792: mov esi,eax` (a1), `0055C794: mov ecx,edx` (a2),
/// `0055C796: mov eax,ebx` (a3), `0055C798: lea edx,[esi*4]` /
/// `0055C7A1: add edx,0xA1133C` / `0055C79F: mov ebx,ecx` before the
/// `0055C7A7: call 568e5d`.  So the first bundle is `eax=a3`,
/// `edx=4*a1+0xA1133C`, `ecx=a2`, `ebx=a2`; its EAX is unused and
/// `568E5D` restores ECX.  The tail `0055C7AC..0055C7B5` sets
/// `eax=0x9ED650`, `edx=a1`, and loads `ebx=ecx=a2` again before
/// `call 55c610`; its EAX is returned.  The old helper dropped a3 and the
/// table-index arithmetic.
pub fn sub_55c790_upgrade(
    a1: i32,
    a2: i32,
    a3: u32,
    mut call_568e5d: impl FnMut(Sub55c790Call) -> i32,
    mut call_55c610: impl FnMut(Sub55c790Call) -> i32,
) -> i32 {
    let scaled = (a1 as u32).wrapping_mul(4);
    let _discarded = call_568e5d(Sub55c790Call {
        eax: a3,
        edx: scaled.wrapping_add(0x00a1_133c),
        ecx: a2,
        ebx: a2,
    });
    call_55c610(Sub55c790Call {
        eax: 0x009e_d650,
        edx: a1 as u32,
        ecx: a2,
        ebx: a2,
    })
}

// ---------------------------------------------------------------------------
// 0x0055F4C0
// ---------------------------------------------------------------------------

/// Register bundle of `sub_575B80` in `sub_55F4C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub55f4c0Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: i32,
}

/// Complete port of `sub_55F4C0` (`0x0055F4C0`).
///
/// `0055F4C1: mov edx,eax` (a1) / `0055F4C3: mov eax,[eax+0x3c]` /
/// `0055F4C6: call 575b80` passes `eax=[a1+0x3c], edx=a1, ecx=a2`.
/// `sub_575B80` pushes and restores EDX (`00575B82`, `00575C13`), so the
/// following `0055F4CB: mov dword ptr [edx+0x38],0` clears `[a1+0x38]`, not
/// an independent block.  `0055F4D2: mov eax,1` is the literal return.
/// The word indices below are byte offset / 4 (`0x3c` = 15, `0x38` = 14).
pub fn sub_55f4c0_upgrade(
    a1_addr: u32,
    words: &mut [u32; 16],
    a2: i32,
    mut call_575b80: impl FnMut(Sub55f4c0Call, &mut [u32; 16]),
) -> i32 {
    let bundle = Sub55f4c0Call {
        eax: words[15],
        edx: a1_addr,
        ecx: a2,
    };
    call_575b80(bundle, words);
    words[14] = 0;
    1
}

// ---------------------------------------------------------------------------
// 0x005602C0 / 0x005602F0
// ---------------------------------------------------------------------------

/// Registers seen by `sub_55DC50` in the two lookup/format wrappers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5602Release {
    pub eax: u32,
    pub edx: u32,
    pub ecx: i32,
}

/// Complete port of `sub_5602C0` (`0x005602C0`).
///
/// `005602C2: xor ebx,ebx` / `005602C4: call 55deb0` performs the lookup
/// (`eax=name`); a zero EAX returns the zeroed ECX (`005602C9`,
/// `005602D1..005602D3`).  Otherwise `005602D6: call 55dc50` runs with
/// `eax=edx=handle, ecx=0`.  `sub_55DC50` pushes EDX at `0055DC51` and pops
/// it at `0055DCFE`, so after it `005602DB: mov eax,edx` reloads the
/// handle; `005602DD: call 55db00` formats with EAX=DL=low byte of handle
/// and the untouched ESI (`a2`).  The old helper passed an independent `dl`
/// input.  `sub_55DB00`'s EAX is returned (`005602E2..005602E6`).
pub fn sub_5602c0_upgrade(
    name: &str,
    a2: i32,
    mut lookup_55deb0: impl FnMut(&str) -> Option<u32>,
    mut release_55dc50: impl FnMut(Sub5602Release),
    mut format_55db00: impl FnMut(u8, i32) -> i32,
) -> i32 {
    let Some(handle) = lookup_55deb0(name) else {
        return 0;
    };
    release_55dc50(Sub5602Release {
        eax: handle,
        edx: handle,
        ecx: 0,
    });
    format_55db00(handle as u8, a2)
}

/// Complete port of `sub_5602F0` (`0x005602F0`).
///
/// Same flow and register evidence as [`sub_5602c0_upgrade`], but the
/// lookup is `sub_55DEE0` (`005602F4: call 55dee0`; its body at
/// `0055DEE0` uses lookup kind 7) instead of `sub_55DEB0`
/// (`0055DEB0`, kind 6).  The release chain is byte-for-byte the same:
/// `005602F9: xor ecx,ecx` / `005602FB: mov edx,eax` /
/// `00560306: call 55dc50` / `0056030B: mov eax,edx` /
/// `0056030D: call 55db00`.
pub fn sub_5602f0_upgrade(
    name: &str,
    a2: i32,
    mut lookup_55dee0: impl FnMut(&str) -> Option<u32>,
    mut release_55dc50: impl FnMut(Sub5602Release),
    mut format_55db00: impl FnMut(u8, i32) -> i32,
) -> i32 {
    let Some(handle) = lookup_55dee0(name) else {
        return 0;
    };
    release_55dc50(Sub5602Release {
        eax: handle,
        edx: handle,
        ecx: 0,
    });
    format_55db00(handle as u8, a2)
}

// ---------------------------------------------------------------------------
// 0x00561904
// ---------------------------------------------------------------------------

/// Incoming register state of the `off_5C7A84` thunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub561904Registers {
    pub eax: i32,
    pub ecx: i32,
    pub edx: i32,
    pub ebx: i32,
    pub esi: i32,
    pub edi: i32,
}

/// Complete port of `sub_561904` (`0x00561904`).
///
/// The whole body is `00561904: call dword ptr [0x5c7a84]` /
/// `0056190a: ret`.  The target is read from the slot at call time (not
/// baked in) and every incoming register is forwarded untouched; the
/// callee's EAX is returned directly.  The old helper merely invoked a
/// zero-argument closure and did not model the slot or the register
/// passthrough.
pub fn sub_561904_upgrade(
    slot_5c7a84: &mut u32,
    regs: Sub561904Registers,
    mut call_indirect: impl FnMut(u32, Sub561904Registers) -> i32,
) -> i32 {
    call_indirect(*slot_5c7a84, regs)
}

// ---------------------------------------------------------------------------
// 0x0057FD40
// ---------------------------------------------------------------------------

/// Register bundle passed to `sub_5732E4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub57fd40Call {
    pub eax: i32,
    pub edx: i32,
    pub ebx: i32,
    pub ecx: i32,
}

/// Pointer returned by `off_5C5F4C` together with the dword it points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub57fd40Slot {
    pub ptr: u32,
    pub word4: u32,
}

/// Complete port of `sub_57FD40` (`0x0057FD40`).
///
/// The prologue `0057FD41..0057FD4C` turns incoming `eax=a1, edx=a2,
/// ebx=ebx_in` into `ecx=ebx_in, ebx=a2, edx=a1, eax=1` before
/// `call 5732e4`.  Its EAX result is moved to EDX (`0057FD51`), then
/// `0057FD53: call dword ptr [0x5c5f4c]` returns a slot pointer which is
/// dereferenced by `0057FD59: cmp dword ptr [eax+4],0`.  A nonzero dword
/// returns -1 (`0057FD5F..0057FD65`).  A zero dword calls
/// `off_5C3A28` (`0057FD66`), then `0057FD6C: push edx` passes the
/// `sub_5732E4` result as the `ExitProcess` argument
/// (`0057FD6D: call dword ptr cs:[0x58f4f8]`).  If the process exit ever
/// returned, `0057FD74: xor eax,eax` would yield 0.  The old helper compared
/// the pointer itself with zero and called the exit closure without the
/// exit code.
pub fn sub_57fd40_upgrade(
    a1: i32,
    a2: i32,
    ebx_in: i32,
    mut call_5732e4: impl FnMut(Sub57fd40Call) -> i32,
    mut get_slot_5c5f4c: impl FnMut() -> Sub57fd40Slot,
    mut call_5c3a28: impl FnMut(),
    mut exit_process: impl FnMut(i32),
) -> i32 {
    let result = call_5732e4(Sub57fd40Call {
        eax: 1,
        edx: a1,
        ebx: a2,
        ecx: ebx_in,
    });
    let slot = get_slot_5c5f4c();
    if slot.word4 != 0 {
        return -1;
    }
    call_5c3a28();
    exit_process(result);
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade2_sub_44f500_second_call_reuses_ecx_and_zeroes_pair() {
        let mut seen = Vec::new();
        let result = sub_44f500_upgrade(0x5a, |call| {
            seen.push(call);
            match call.eax {
                0x0067_6158 => 0x1111,
                0x0067_615c => 0x2222,
                other => panic!("unexpected target {other:#x}"),
            }
        });
        assert_eq!(
            seen,
            [
                Sub44f500Call {
                    eax: 0x0067_6158,
                    ecx: 1,
                    edx: 0x5a,
                },
                Sub44f500Call {
                    eax: 0x0067_615c,
                    ecx: 1,
                    edx: 0,
                },
            ]
        );
        assert_eq!(result.return_eax, 0x2222);
        assert_eq!((result.dword_676168, result.dword_67616c), (0, 1));
        let negative = sub_44f500_upgrade(-7, |call| call.edx);
        assert_eq!(negative.dword_676168, 0);
        assert_eq!(negative.dword_67616c, 1);
        assert_eq!(negative.return_eax, 0);
    }

    #[test]
    fn upgrade2_sub_47db80_two_call_bundles_and_esi_return() {
        let mut calls = Vec::new();
        let returned = sub_47db80_upgrade(0x10, 0x20, 0x30, 0x40, 0x50, 0x60, |c| calls.push(c));
        assert_eq!(returned, 0x60);
        assert_eq!(calls.len(), 2);
        assert_eq!(
            calls[0],
            Sub47db80Call {
                eax: 0x10,
                edx: 0x20,
                ebx: 0x30,
                ecx: 0,
                stack_top_ecx: 0x40,
                stack_second: 0xff00_0000,
            }
        );
        assert_eq!(
            calls[1],
            Sub47db80Call {
                eax: 0x10,
                edx: 0x21,
                ebx: 0x31,
                ecx: 0,
                stack_top_ecx: 0x40,
                stack_second: 0x50,
            }
        );
        let wrapped = sub_47db80_upgrade(1, i32::MAX, -2, -3, -4, 99, |_| {});
        assert_eq!(wrapped, 99);
        let mut wrap_seen = Vec::new();
        sub_47db80_upgrade(1, i32::MAX, -2, -3, -4, 99, |c| wrap_seen.push(c));
        assert_eq!(wrap_seen[1].edx, i32::MIN);
        assert_eq!(wrap_seen[1].ebx, -1);
    }

    #[test]
    fn upgrade2_sub_488af0_threshold_comes_from_field_5e_shifted() {
        let mut called = 0;
        assert!(sub_488af0_upgrade(0x1234, 0xfb, 0, |_| {
            called += 1;
            0
        }));
        assert_eq!(called, 0);
        let mut thresholds = Vec::new();
        for count in [4, 5, 6] {
            let mut calls = Vec::new();
            let result = sub_488af0_upgrade(0x88, 0x04, 5 << 16, |a1| {
                calls.push(a1);
                count
            });
            thresholds.push(result);
            assert_eq!(calls, [0x88]);
        }
        assert_eq!(thresholds, [false, false, true]);
        assert!(sub_488af0_upgrade(0, 0xff, -5 << 16, |_| -4));
        assert!(!sub_488af0_upgrade(0, 0xff, -5 << 16, |_| -5));
    }

    #[test]
    fn upgrade2_sub_4893d0_gate_and_hidden_ecx_forwarded_to_apply() {
        let log: RefCell<Vec<&'static str>> = RefCell::new(Vec::new());
        let apply_args = RefCell::new(Vec::new());
        let result = sub_4893d0_upgrade(
            0x1234,
            4,
            |_| {
                log.borrow_mut().push("count");
                5
            },
            |a1, a2| {
                log.borrow_mut().push("lookup");
                assert_eq!((a1, a2), (0x1234, 4));
                (0x99, 0x77)
            },
            |a1, v6, ecx| {
                log.borrow_mut().push("apply");
                apply_args.borrow_mut().push((a1, v6, ecx));
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(*log.borrow(), ["count", "lookup", "apply"]);
        assert_eq!(*apply_args.borrow(), [(0x1234, 0x99, 0x77)]);

        let rejected = Cell::new(0);
        let result = sub_4893d0_upgrade(
            1,
            5,
            |_| 5,
            |_, _| {
                rejected.set(rejected.get() + 1);
                (0, 0)
            },
            |_, _, _| {
                rejected.set(rejected.get() + 1);
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(rejected.get(), 0);
        assert_eq!(
            sub_4893d0_upgrade(1, -1, |_| 0, |_, _| (1, 2), |_, _, _| 3),
            3
        );
    }

    #[test]
    fn upgrade2_sub_4950d0_literal_ids_and_full_registration_bundle() {
        let mut globals = Sub4950d0Globals {
            dword_5b81b4: 0xdead,
            dword_729ce0: 0,
            dword_729ce4: 0,
            dword_729ce8: 0,
        };
        let mut converted = Vec::new();
        let mut returned = Vec::new();
        let result = sub_4950d0_upgrade(
            0x11,
            0x22,
            0x5a,
            &mut globals,
            |call| {
                converted.push(call);
                match call.eax {
                    0x11 => 0x66,
                    0x2fb => 0x77,
                    0x2fc => 0x88,
                    other => panic!("unexpected id {other:#x}"),
                }
            },
            |regs| {
                returned.push(regs);
                0x999
            },
        );
        assert_eq!(result, 0x999);
        assert_eq!(
            converted,
            [
                Sub4950d0ConvertCall {
                    eax: 0x11,
                    edx: 0x22,
                    ecx: 0x11,
                    ebx: 0x5a,
                },
                Sub4950d0ConvertCall {
                    eax: 0x2fb,
                    edx: 0x22,
                    ecx: 0x11,
                    ebx: 0x5a,
                },
                Sub4950d0ConvertCall {
                    eax: 0x2fc,
                    edx: 0x22,
                    ecx: 0x11,
                    ebx: 0x5a,
                },
            ]
        );
        assert_eq!(
            globals,
            Sub4950d0Globals {
                dword_5b81b4: 0x22,
                dword_729ce0: 0x66,
                dword_729ce4: 0x77,
                dword_729ce8: 0x88,
            }
        );
        assert_eq!(returned.len(), 1);
        assert_eq!(
            returned[0],
            Sub4950d0Register {
                eax: 1,
                edx: 0x0072_9ce0,
                ecx: 0x0072_9ce4,
                ebx: 2,
                stack: [0, 1, 0, 0x0049_5040],
            }
        );
    }

    #[test]
    fn upgrade2_sub_4972a0_calls_with_zero_edx_stores_edx_returns_a1() {
        for a1 in [-17, 0, 0x1234_5678] {
            let mut seen = Vec::new();
            let mut global = 0;
            let returned = sub_4972a0_upgrade(a1, &mut global, |x, y| {
                seen.push((x, y));
                (0x1111, 0x2222)
            });
            assert_eq!(seen, [(a1, 0)]);
            assert_eq!(global, 0x2222);
            assert_eq!(returned, a1);
        }
    }

    #[test]
    fn upgrade2_sub_505f10_derives_edx_and_table_entry_from_a1() {
        let mut seen = Vec::new();
        let result = sub_505f10_upgrade((3 << 16) | 0xffff, 0x0012_3456, |eax, edx| {
            seen.push((eax, edx));
            0x7777
        });
        assert_eq!(result, 0x7777);
        assert_eq!(
            seen,
            [(SUB_505F10_TABLE_BASE.wrapping_add(144) as i32, 0x12)]
        );
        let mut negative = Vec::new();
        sub_505f10_upgrade(-2 << 16, -2 << 16, |eax, edx| {
            negative.push((eax, edx));
            0
        });
        assert_eq!(
            negative,
            [(SUB_505F10_TABLE_BASE.wrapping_sub(96) as i32, -2)]
        );
        assert_eq!(SUB_505F10_STRIDE, 44 + 4);
    }

    #[test]
    fn upgrade2_sub_5223c0_gate_zero_returns_eax_and_call_uses_gate_as_arg() {
        let mut flag = 0;
        let mut calls = 0;
        let result = sub_5223c0_upgrade(&mut flag, 0x5566, |_, _, _| {
            calls += 1;
            (0, 0)
        });
        assert_eq!(result, 0x5566);
        assert_eq!(flag, 0);
        assert_eq!(calls, 0);

        let mut flag = 0x1234;
        let mut args = Vec::new();
        let result = sub_5223c0_upgrade(&mut flag, 0x5566, |eax, edx, ecx| {
            args.push((eax, edx, ecx));
            (0x77, 0x88)
        });
        assert_eq!(args, [(0x1234, 0x1234, 0)]);
        assert_eq!(flag, 0x88);
        assert_eq!(result, 0x77);
    }

    #[test]
    fn upgrade2_sub_525180_payload_edx_ecx_and_gate_false_eax() {
        let mut flag = 0;
        let mut calls = 0;
        let result = sub_525180_upgrade(&mut flag, 0x1234, 0x55, 9, 8, |_| {
            calls += 1;
            (0, 0)
        });
        assert_eq!(result, 0x55);
        assert_eq!(calls, 0);

        let mut flag = 0x1234;
        let mut args = Vec::new();
        let result = sub_525180_upgrade(&mut flag, 0xcafe, 0x55, 9, 8, |call| {
            args.push(call);
            (0x77, 0x88)
        });
        assert_eq!(
            args,
            [Sub525180Call {
                eax: 0xcafe,
                ecx: 0,
                edx: 9,
                ebx: 8,
            }]
        );
        assert_eq!(flag, 0x88);
        assert_eq!(result, 0x77);
    }

    #[test]
    fn upgrade2_sub_526130_sets_flag_and_forwards_all_three_registers() {
        let mut flag = 7;
        let touched = Cell::new(0);
        let result = sub_526130_upgrade(
            false,
            0x55,
            6,
            7,
            &mut flag,
            0xabcd,
            |_| {
                touched.set(touched.get() + 1);
                (0, 0)
            },
            |_| {
                touched.set(touched.get() + 1);
                0
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(flag, 7);
        assert_eq!(touched.get(), 0);

        let mut flag = 0;
        let mut before = Vec::new();
        let mut tail = Vec::new();
        let result = sub_526130_upgrade(
            true,
            5,
            6,
            7,
            &mut flag,
            0xabcd,
            |call| {
                before.push(call);
                (0x1111, 0x9999)
            },
            |call| {
                tail.push(call);
                0x33
            },
        );
        assert_eq!(flag, 1);
        assert_eq!(
            before,
            [Sub526130Call {
                eax: 5,
                edx: 6,
                ecx: 7,
            }]
        );
        assert_eq!(
            tail,
            [Sub526130Call {
                eax: 100,
                edx: 0xabcd,
                ecx: 0x9999,
            }]
        );
        assert_eq!(result, 0x33);
    }

    #[test]
    fn upgrade2_sub_53c340_this_is_reused_by_dispatch_not_a_separate_v1() {
        let mut store = Vec::new();
        let mut dispatch = Vec::new();
        let result = sub_53c340_upgrade(
            0x1234,
            0x5678,
            |call| store.push(call),
            |call| {
                dispatch.push(call);
                0x99
            },
        );
        assert_eq!(
            store,
            [Sub53c340Call {
                eax: 0x008a_f1b0,
                ecx: 0x1234,
                edx: 0x5678,
                ebx: 0x0053_c490,
            }]
        );
        assert_eq!(
            dispatch,
            [Sub53c340Call {
                eax: 28,
                ecx: 0x1234,
                edx: 0,
                ebx: 0x0053_c490,
            }]
        );
        assert_eq!(result, 0x99);
    }

    #[test]
    fn upgrade2_sub_53ca20_both_calls_receive_same_a2_in_ecx() {
        let mut calls = Vec::new();
        let mut returns = [0x1111, 0x2222].into_iter();
        let result = sub_53ca20_upgrade(11, 22, |call| {
            calls.push(call);
            returns.next().unwrap_or(0)
        });
        assert_eq!(
            calls,
            [
                Sub53ca20Call {
                    eax: 0x008a_f2d0,
                    edx: 11,
                    ecx: 22,
                },
                Sub53ca20Call {
                    eax: 0x008a_f090,
                    edx: 11,
                    ecx: 22,
                },
            ]
        );
        assert_eq!(result, 0x2222);
    }

    #[test]
    fn upgrade2_sub_549c80_alloc_index_is_a1_plus_one_and_forward_edx() {
        let mut lookup = Vec::new();
        let mut alloc = Vec::new();
        let result = sub_549c80_upgrade(
            0x40,
            0x7a,
            |a1, edx| {
                lookup.push((a1, edx));
                0x1000
            },
            |a, b, c| {
                alloc.push((a, b, c));
                7
            },
        );
        assert_eq!(lookup, [(0x40, 0x7a)]);
        assert_eq!(alloc, [(0x41, 1, 1)]);
        assert_eq!(result, 0x1007);
        let wrapped = sub_549c80_upgrade(
            i32::MAX,
            0,
            |_, _| 10,
            |a, b, c| {
                assert_eq!((a, b, c), (i32::MIN, 1, 1));
                20
            },
        );
        assert_eq!(wrapped, 30);
    }

    #[test]
    fn upgrade2_sub_549eb0_uses_ecx_result_from_52e200_and_signed_index() {
        let mut words = [0xaa, 0xbb, 0x1234_5678];
        let mut call_seen = Vec::new();
        let mut writes = Vec::new();
        let returned = sub_549eb0_upgrade(
            0x4000,
            0x9000,
            0xa000,
            &mut words,
            |call, a2| {
                call_seen.push(call);
                assert_eq!(a2, &[0xaa, 0xbb, 0x1234_5678]);
                Sub549eb0Target {
                    base: 0x1000,
                    index_byte: -3,
                }
            },
            |w| writes.push(w),
        );
        assert_eq!(returned, 1);
        assert_eq!(
            call_seen,
            [Sub549eb0Call {
                eax: 0x9000,
                edx: 0xa000,
                ecx: 0x4000,
                ebx: 0xa008,
            }]
        );
        assert_eq!(
            writes,
            [Sub549eb0Write {
                address: 0x0fa0,
                value: 0x1234_5678,
            }]
        );
        let mut positive = Vec::new();
        let mut words = [0, 0, 0xbeef];
        sub_549eb0_upgrade(
            1,
            2,
            3,
            &mut words,
            |_, _| Sub549eb0Target {
                base: 0x2000,
                index_byte: 127,
            },
            |w| positive.push(w),
        );
        assert_eq!(positive[0].address, 0x2000 + 44 * 127 + 0x24);
        assert_eq!(positive[0].value, 0xbeef);
    }

    #[test]
    fn upgrade2_sub_552050_loop_is_edx_zero_and_return_is_ecx() {
        let mut ticks = Vec::new();
        let mut samples = [0, 7].into_iter();
        let mut compares = [0, 1].into_iter();
        let result = sub_552050_upgrade(
            |eax| ticks.push(eax),
            || samples.next().unwrap_or(99),
            |a, b| {
                assert_eq!(a, b);
                let which = compares.next().unwrap_or(0);
                if which == 0 {
                    Sub552050Compare {
                        eax_nonzero: true,
                        edx_out: 0,
                        ecx_out: 0,
                    }
                } else {
                    Sub552050Compare {
                        eax_nonzero: true,
                        edx_out: 7,
                        ecx_out: 7,
                    }
                }
            },
            10,
        );
        assert_eq!(ticks, [0, 0]);
        assert_eq!(result, Some(7));

        let mut ticks = Vec::new();
        let result = sub_552050_upgrade(
            |eax| ticks.push(eax),
            || 3,
            |_, _| Sub552050Compare {
                eax_nonzero: false,
                edx_out: 3,
                ecx_out: 0x55,
            },
            10,
        );
        assert_eq!(ticks, [0]);
        assert_eq!(result, Some(0x55));

        let mut calls = 0;
        let result = sub_552050_upgrade(
            |_| {},
            || 1,
            |_, _| {
                calls += 1;
                Sub552050Compare {
                    eax_nonzero: true,
                    edx_out: 0,
                    ecx_out: 0x12,
                }
            },
            3,
        );
        assert_eq!(calls, 3);
        assert_eq!(result, None);
    }

    #[test]
    fn upgrade2_sub_5521e0_baseline_keeps_a1_plus_first_sample() {
        let mut clock = [10, 5, 3, 20].into_iter();
        let mut waits = Vec::new();
        let result = sub_5521e0_upgrade(7, || clock.next().unwrap_or(0), |eax| waits.push(eax));
        assert_eq!(waits, [0, 0]);
        assert_eq!(result, 3);
        let mut clock = [10, 5, 3, 20].into_iter();
        assert_eq!(
            sub_5521e0_upgrade(0, || clock.next().unwrap_or(0), |_| {}),
            10
        );
        let mut clock = [5, 10].into_iter();
        assert_eq!(
            sub_5521e0_upgrade(0, || clock.next().unwrap_or(0), |_| {}),
            5
        );
        let mut clock = [5, 5, 10].into_iter();
        let mut waits = 0;
        assert_eq!(
            sub_5521e0_upgrade(1, || clock.next().unwrap_or(0), |_| waits += 1),
            4
        );
        assert_eq!(waits, 1);
    }

    #[test]
    fn upgrade2_sub_5543f0_and_sub_554440_probe_bundles_and_block_returns() {
        let global_base = 0x1000;
        let block = Sub554Block {
            ptr: 0x9000,
            word20: 1,
            word18: 0x1234,
        };
        let expected_probe = Sub554ProbeCall {
            eax: 0x1038,
            ecx: 0x1038,
            edx: 0x0055_3c20,
            ebx: 0x77,
        };
        let expected_consume = Sub554ConsumeCall {
            eax: 0x101c,
            ecx: 0x9000,
            edx: 0x9000,
            ebx: 0x77,
        };
        let mut probe_seen = Vec::new();
        let mut consume_seen = Vec::new();
        let result = sub_5543f0_upgrade(
            global_base,
            0x77,
            |probe| {
                probe_seen.push(probe);
                Some(block)
            },
            |consume| consume_seen.push(consume),
        );
        assert_eq!(probe_seen, [expected_probe]);
        assert_eq!(consume_seen, [expected_consume]);
        assert_eq!(result, 0x1234);

        let mut probe_seen = Vec::new();
        let mut consume_seen = Vec::new();
        let result = sub_554440_upgrade(
            global_base,
            0x77,
            |probe| {
                probe_seen.push(probe);
                Some(block)
            },
            |consume| consume_seen.push(consume),
        );
        assert_eq!(probe_seen, [expected_probe]);
        assert_eq!(consume_seen, [expected_consume]);
        assert_eq!(result, 1);

        let idle = Sub554Block {
            ptr: 0x9000,
            word20: 0,
            word18: 0x1234,
        };
        assert_eq!(
            sub_5543f0_upgrade(global_base, 0x77, |_| Some(idle), |_| {}),
            0
        );
        assert_eq!(
            sub_554440_upgrade(global_base, 0x77, |_| Some(idle), |_| {}),
            -1
        );
        let mut consumed = 0;
        assert_eq!(
            sub_5543f0_upgrade(global_base, 0x77, |_| None, |_| consumed += 1),
            0
        );
        assert_eq!(
            sub_554440_upgrade(global_base, 0x77, |_| None, |_| consumed += 1),
            0
        );
        assert_eq!(consumed, 0);
    }

    #[test]
    fn upgrade2_sub_5574c0_registration_pair_is_the_stored_value() {
        let mut flag = 0u32;
        let mut ctors = Vec::new();
        let mut register = Vec::new();
        let result = sub_5574c0_upgrade(
            &mut flag,
            0x77,
            0x1234,
            |call| ctors.push(call),
            |call| {
                register.push(call);
                Sub5574c0Registration { eax: 0, ecx: 1 }
            },
        );
        assert_eq!(result, 0);
        assert_eq!(flag, 1);
        assert_eq!(
            ctors,
            [
                Sub5574c0Call {
                    eax: 0x009e_c374,
                    edx: 0,
                    ecx: 0x77,
                    ebx: 0,
                },
                Sub5574c0Call {
                    eax: 0x009e_c358,
                    edx: 0,
                    ecx: 0x77,
                    ebx: 0,
                },
            ]
        );
        assert_eq!(
            register,
            [Sub5574c0Call {
                eax: 0x0055_7320,
                edx: 0,
                ecx: 1,
                ebx: 0,
            }]
        );

        let result = sub_5574c0_upgrade(
            &mut flag,
            0x77,
            0x5566,
            |_| panic!("second call must not construct"),
            |_| panic!("second call must not register"),
        );
        assert_eq!(result, 0x5566);
        assert_eq!(flag, 1);

        let mut flag = 0;
        let result = sub_5574c0_upgrade(
            &mut flag,
            0,
            0,
            |_| {},
            |_| Sub5574c0Registration {
                eax: 0x12,
                ecx: 0x9,
            },
        );
        assert_eq!(result, 0x12);
        assert_eq!(flag, 0x9);
    }

    #[test]
    fn upgrade2_sub_55c790_two_call_bundles_with_table_offset() {
        let mut first = Vec::new();
        let mut second = Vec::new();
        let result = sub_55c790_upgrade(
            0x21,
            0x33,
            0x44,
            |call| {
                first.push(call);
                0x999
            },
            |call| {
                second.push(call);
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(
            first,
            [Sub55c790Call {
                eax: 0x44,
                edx: 0x00a1_13c0,
                ecx: 0x33,
                ebx: 0x33,
            }]
        );
        assert_eq!(
            second,
            [Sub55c790Call {
                eax: 0x009e_d650,
                edx: 0x21,
                ecx: 0x33,
                ebx: 0x33,
            }]
        );
    }

    #[test]
    fn upgrade2_sub_55f4c0_call_uses_field_3c_and_clears_a1_38() {
        let mut words = [0xaaaa; 16];
        words[15] = 0x99;
        let mut call_seen = Vec::new();
        let result = sub_55f4c0_upgrade(0x8000, &mut words, 0x1234, |call, mem| {
            call_seen.push(call);
            mem[14] = 0x5555;
        });
        assert_eq!(result, 1);
        assert_eq!(
            call_seen,
            [Sub55f4c0Call {
                eax: 0x99,
                edx: 0x8000,
                ecx: 0x1234,
            }]
        );
        assert_eq!(words[14], 0);
        assert_eq!(words[15], 0x99);
    }

    #[test]
    fn upgrade2_sub_5602c0_and_sub_5602f0_format_low_byte_of_handle() {
        let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let result = sub_5602c0_upgrade(
            "slot-one",
            9,
            |name| {
                events.borrow_mut().push(format!("lookup:{name}"));
                Some(0x1234)
            },
            |release| {
                events.borrow_mut().push(format!(
                    "release:{:x}:{:x}:{}",
                    release.eax, release.edx, release.ecx
                ));
            },
            |dl, a2| {
                events.borrow_mut().push(format!("format:{dl:x}:{a2}"));
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(
            *events.borrow(),
            ["lookup:slot-one", "release:1234:1234:0", "format:34:9"]
        );
        assert_eq!(
            sub_5602c0_upgrade(
                "missing",
                9,
                |_| None,
                |_| panic!("no release on miss"),
                |_, _| panic!("no format on miss"),
            ),
            0
        );

        let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let result = sub_5602f0_upgrade(
            "slot-two",
            0x21,
            |name| {
                events.borrow_mut().push(format!("lookup:{name}"));
                Some(0xabcd)
            },
            |release| {
                events.borrow_mut().push(format!(
                    "release:{:x}:{:x}:{}",
                    release.eax, release.edx, release.ecx
                ));
            },
            |dl, a2| {
                events.borrow_mut().push(format!("format:{dl:x}:{a2}"));
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!(
            *events.borrow(),
            ["lookup:slot-two", "release:abcd:abcd:0", "format:cd:33"]
        );
        let touched = Cell::new(0);
        assert_eq!(
            sub_5602f0_upgrade(
                "missing",
                0,
                |_| None,
                |_| touched.set(touched.get() + 1),
                |_, _| {
                    touched.set(touched.get() + 1);
                    0
                },
            ),
            0
        );
        assert_eq!(touched.get(), 0);
    }

    #[test]
    fn upgrade2_sub_561904_slot_and_registers_are_forwarded_verbatim() {
        let mut slot = 0x5000_1000u32;
        let regs = Sub561904Registers {
            eax: 1,
            ecx: 2,
            edx: 3,
            ebx: 4,
            esi: 5,
            edi: 6,
        };
        let mut seen = Vec::new();
        let result = sub_561904_upgrade(&mut slot, regs, |target, passed| {
            seen.push((target, passed));
            -5
        });
        assert_eq!(result, -5);
        assert_eq!(seen, [(0x5000_1000, regs)]);
        slot = 0x7000_0000;
        let mut other_target = 0;
        sub_561904_upgrade(&mut slot, regs, |target, _| {
            other_target = target;
            0
        });
        assert_eq!(other_target, 0x7000_0000);
    }

    #[test]
    fn upgrade2_sub_57fd40_slot_word4_dispatch_and_exit_code() {
        let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let result = sub_57fd40_upgrade(
            0x11,
            0x22,
            0x33,
            |call| {
                calls.borrow_mut().push(format!(
                    "5732e4:{:x}:{:x}:{:x}:{:x}",
                    call.eax, call.edx, call.ebx, call.ecx
                ));
                0x4444
            },
            || Sub57fd40Slot {
                ptr: 0xaaaa,
                word4: 1,
            },
            || calls.borrow_mut().push("cleanup".to_string()),
            |_| calls.borrow_mut().push("exit".to_string()),
        );
        assert_eq!(result, -1);
        assert_eq!(*calls.borrow(), ["5732e4:1:11:22:33"]);

        let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let exit_code = Cell::new(-1);
        let result = sub_57fd40_upgrade(
            0x11,
            0x22,
            0x33,
            |call| {
                calls.borrow_mut().push(format!(
                    "5732e4:{:x}:{:x}:{:x}:{:x}",
                    call.eax, call.edx, call.ebx, call.ecx
                ));
                0x4444
            },
            || Sub57fd40Slot { ptr: 0, word4: 0 },
            || calls.borrow_mut().push("cleanup".to_string()),
            |code| {
                calls.borrow_mut().push("exit".to_string());
                exit_code.set(code);
            },
        );
        assert_eq!(result, 0);
        assert_eq!(exit_code.get(), 0x4444);
        assert_eq!(*calls.borrow(), ["5732e4:1:11:22:33", "cleanup", "exit"]);
    }
}
