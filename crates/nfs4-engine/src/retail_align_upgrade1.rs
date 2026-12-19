//! Additional retail ports for partial ledger rows upgraded in `p2-upgrade1.md`.
//!
//! Every model here is a completion of an existing partial row.  The
//! evidence comes from the Hex-Rays bodies in `re/decompiled/all/*.c` and,
//! where the decompiler dropped a register argument, from the instruction
//! stream at the named address.  The tests pin constants, register inputs,
//! call order, pointer identities and return registers that the earlier
//! partial helpers did not model.

// ---------------------------------------------------------------------------
// 0x00431820, retail_align_batch250 partial row
// ---------------------------------------------------------------------------

/// Allocator register triple used by `sub_431820`.
///
/// `00431828: mov ebx,0x10`, `0043182d: mov edx,0x30`,
/// `00431832: mov eax,0x59284d` before the call at `00431837`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub431820AllocArgs {
    pub tag_ptr: u32,
    pub size: u32,
    pub extra: u32,
}

pub const SUB_431820_ALLOC_ARGS: Sub431820AllocArgs = Sub431820AllocArgs {
    tag_ptr: 0x0059_284D,
    size: 0x30,
    extra: 0x10,
};

/// Complete register contract of `sub_431820` (`0x00431820`).
///
/// The allocator is followed unconditionally by `sub_546c10(handle, 0, 0x30)`
/// (the decompiler's `memset_`); the original handle is returned even when
/// it is null.
pub fn sub_431820_alloc_upgrade<A, Z>(mut alloc: A, mut zero: Z) -> i32
where
    A: FnMut(Sub431820AllocArgs) -> i32,
    Z: FnMut(i32, i32, i32),
{
    let handle = alloc(SUB_431820_ALLOC_ARGS);
    zero(handle, 0, 0x30);
    handle
}

// ---------------------------------------------------------------------------
// 0x00431860, retail_align_batch250 partial row
// ---------------------------------------------------------------------------

/// Release sites of `sub_431860`; the final call receives the state pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub431860Release {
    Field36(u32),
    StateObject,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub431860CompleteState {
    pub byte0: u8,
    pub field32: u32,
    pub field36: u32,
}

/// Complete port of `sub_431860` (`0x00431860`).
///
/// `00431897: mov eax,[ebp-4]` immediately precedes the last `sub_545b30`
/// call, so the final release target is the state object, not zero.  The
/// return register is that last release's result.
pub fn sub_431860_reset_upgrade<R>(state: &mut Sub431860CompleteState, mut release: R) -> i32
where
    R: FnMut(Sub431860Release) -> i32,
{
    state.byte0 = 0;
    state.field32 = 0;
    if state.field36 != 0 {
        let target = state.field36;
        let _ = release(Sub431860Release::Field36(target));
        state.field36 = 0;
    }
    release(Sub431860Release::StateObject)
}

// ---------------------------------------------------------------------------
// 0x0043B940, retail_align_batch250 partial row
// ---------------------------------------------------------------------------

/// `dbl_592A35` at file RVA `0x192a35` is the little-endian double `1.5`.
pub const SUB_43B940_BIAS: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub43B940Input {
    pub field184: u32,
    pub piece_byte8: u8,
    pub vec140: [i32; 3],
    pub vec144: [i32; 3],
    pub vec148: [i32; 3],
    pub vec152: [i32; 3],
}

/// Complete observable port of `sub_43B940` (`0x0043B940`).
///
/// The 12 values passed to `sub_4E9B50` are copied from the four triple
/// vectors at object offsets `+140/+144/+148/+152` (assembly
/// `0043b9ad..0043b9e1`).  The returned value is the `a2` pointer identity;
/// the updated float lives at `a2[1]`.
pub fn sub_43b940_update_upgrade<I, V>(
    input: &Sub43B940Input,
    a2: &mut [f32; 2],
    a2_ptr: usize,
    mut call_4e9b50: I,
    mut value_4e9a50: V,
) -> usize
where
    I: FnMut([i32; 12]),
    V: FnMut() -> f32,
{
    let piece = if input.field184 != 0 {
        input.piece_byte8
    } else {
        1
    };
    if input.field184 != 0 && (piece & 0x1F) != 0 && (piece & 0x1F) != 0x0E {
        let mut args = [0i32; 12];
        args[0..3].copy_from_slice(&input.vec140);
        args[3..6].copy_from_slice(&input.vec144);
        args[6..9].copy_from_slice(&input.vec148);
        args[9..12].copy_from_slice(&input.vec152);
        call_4e9b50(args);
    }
    let v7 = (f64::from(value_4e9a50()) + SUB_43B940_BIAS) as f32;
    if f64::from(a2[1]) <= f64::from(v7) {
        a2[1] = v7;
    }
    a2_ptr
}

// ---------------------------------------------------------------------------
// 0x00453D30, retail_align_batch250 partial row
// ---------------------------------------------------------------------------

/// Complete return-register port of `sub_453D30` (`0x00453D30`).
///
/// `00453d56: mov eax,0x190`; `00453d5b: mov al,byte ptr [eax]` replaces only
/// AL, so EAX (and the return value) is `0x100 | byte_at_0x190`.  The
/// subsequent `inc byte ptr [ebp-4]` only bumps the copied local.
pub fn sub_453d30_setup_upgrade<S, E>(mut setup: S, mut set_error_mode: E, byte_at_0x190: u8) -> u32
where
    S: FnMut(),
    E: FnMut(u32),
{
    setup();
    set_error_mode(2);
    0x100 | u32::from(byte_at_0x190)
}

// ---------------------------------------------------------------------------
// 0x00551D10, retail_align_batch250 partial row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub551d10C0d0Result {
    pub eax: i32,
    pub ecx: i32,
    pub buffer0: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub551d10B140Args {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub buffer0: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub551d10CompleteState {
    pub palette: [i32; 256],
    pub callback_5c4448: u32,
    pub word_5c448c: u8,
    pub state_5c4450: u32,
    pub out_9e9500: u32,
}

pub const SUB_551D10_CALLBACK_56C7D0: u32 = 0x0056_C7D0;
pub const SUB_551D10_ARG_5C4430: u32 = 0x005C_4430;

/// Complete port of `sub_551D10` (`0x00551D10`).
///
/// The assembly also passes EDX (`a2`) into the function and keeps it in EDI
/// (`00551d1c: mov edi,edx`).  In the code-8 branch the callback address is
/// installed in `dword_5C4448`; it is not invoked here.
pub fn sub_551d10_flush_upgrade<F, G>(
    a1: u32,
    a2: u32,
    state: &mut Sub551d10CompleteState,
    type_table: &[u8; 128],
    mut on_56c0d0: F,
    mut on_56b140: G,
) -> i32
where
    F: FnMut(u32, u32) -> Sub551d10C0d0Result,
    G: FnMut(Sub551d10B140Args),
{
    let code = type_table[(a1 & 0x7F) as usize];
    let slot = if code == 4 { 0usize } else { 255usize };
    let saved = state.palette[slot];
    state.callback_5c4448 = 0;
    state.palette[slot] = 0;
    let mut buffer0 = 0;
    if code == 8 && state.word_5c448c == 16 {
        let result = on_56c0d0(a1, 123);
        state.out_9e9500 = result.eax as u32;
        state.state_5c4450 = result.ecx as u32;
        state.callback_5c4448 = SUB_551D10_CALLBACK_56C7D0;
        buffer0 = result.buffer0;
    }
    on_56b140(Sub551d10B140Args {
        eax: a1,
        edx: a2,
        ecx: SUB_551D10_ARG_5C4430,
        buffer0,
    });
    state.state_5c4450 = 0;
    state.palette[slot] = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x0052C340, retail_align_batch247 partial row
// ---------------------------------------------------------------------------

/// Complete port of `sub_52C340` (`0x0052C340`).
///
/// `0052c35b..0052c36d` loads the address of the same 256-byte local buffer
/// into EBX, EDX and EAX, so the three arguments of `sub_49AC80` are one
/// identical pointer, not an arbitrary repeated integer.
pub fn sub_52c340_step_upgrade<F, S>(a1: u32, stack_buffer: u32, mut first: F, mut second: S) -> i32
where
    F: FnMut(u32, u32),
    S: FnMut(u32, u32, u32) -> i32,
{
    first(a1, 0);
    second(stack_buffer, stack_buffer, stack_buffer)
}

// ---------------------------------------------------------------------------
// 0x00505FF0 and 0x00505400, retail_align_batch247 partial rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub505ff0CompleteState {
    pub dword_8288b4: i32,
    pub dword_8288e50: i32,
    pub dword_8288b8: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub505ff0Globals {
    pub dword_5cf098: i32,
    pub dword_7c3d00: i32,
}

/// Complete port of `sub_505FF0` (`0x00505FF0`).
///
/// The render pass receives the same `this` in ECX; the final call is
/// `sub_42E1F0(dword_5CF098[0], 17, dword_7C3D00, 64)` (`00506015..00506031`).
pub fn sub_505ff0_reset_upgrade<M, R, F>(
    this: u32,
    state: &mut Sub505ff0CompleteState,
    globals: Sub505ff0Globals,
    mut render: M,
    mut release: R,
    mut finalize: F,
) -> i32
where
    M: FnMut(u32),
    R: FnMut(i32),
    F: FnMut(i32, i32, i32, i32) -> i32,
{
    state.dword_8288b4 = 0;
    render(this);
    if state.dword_8288e50 != 0 {
        release(state.dword_8288e50);
    }
    state.dword_8288e50 = 0;
    let result = finalize(globals.dword_5cf098, 17, globals.dword_7c3d00, 64);
    state.dword_8288b8 = 0;
    result
}

pub const SUB_505400_DEST: u32 = 0x0068_BFA0;
pub const SUB_505400_EMPTY_FORMAT: u32 = 0x0059_E04E;

/// Complete port of `sub_505400` (`0x00505400`).
///
/// `sub_451890` receives the value loaded from `0x7C4B80` in EAX, the
/// ten-float output buffer in EDX and `this` in ECX.  The found path formats
/// `buffer[5] - dword_8288B4`; both paths return the formatter's result.
pub fn sub_505400_delta_upgrade<F, E, V>(
    this: u32,
    table_7c4b80: u32,
    base_8288b4: i32,
    mut find: F,
    mut format_empty: E,
    mut format_value: V,
) -> i32
where
    F: FnMut(u32, u32) -> Option<[f32; 10]>,
    E: FnMut(u32, u32) -> i32,
    V: FnMut(u32, f32) -> i32,
{
    match find(table_7c4b80, this) {
        None => format_empty(SUB_505400_DEST, SUB_505400_EMPTY_FORMAT),
        Some(buffer) => {
            let delta = (f64::from(buffer[5]) - f64::from(base_8288b4)) as f32;
            format_value(SUB_505400_DEST, delta)
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00557120 and 0x005571D0, retail_align_batch247 / 249 partial rows
// ---------------------------------------------------------------------------

pub const SUB_557_PROBE_RECORD: u32 = 0x009E_C33C;

/// Complete port of `sub_557120` (`0x00557120`).
///
/// The probe record is the fixed `0x9EC33C` pointer, with `a1` in both ECX
/// and EDX; the virtual call loads the vtable from `[a1+8]` and dispatches
/// slot `+0x0C` with `a1` in both EAX and EDX.  Cleanup gets `0x9EC33C`.
pub fn sub_557120_step_upgrade<P, D, C>(
    a1: u32,
    vtable: u32,
    mut probe: P,
    mut dispatch: D,
    mut cleanup: C,
) -> i32
where
    P: FnMut(u32, u32, u32) -> i32,
    D: FnMut(u32, u32, u32, u32) -> i32,
    C: FnMut(u32),
{
    if probe(SUB_557_PROBE_RECORD, a1, a1) == -1 {
        return 0;
    }
    let result = dispatch(a1, a1, vtable, 0x0C);
    cleanup(SUB_557_PROBE_RECORD);
    result
}

/// Complete port of `sub_5571D0` (`0x005571D0`).
///
/// Same probe contract as `sub_557120`; the virtual call is slot `+0x2C` and
/// a `-1` probe returns 1.
pub fn sub_5571d0_probe_upgrade<P, D>(a1: u32, vtable: u32, mut probe: P, mut dispatch: D) -> i32
where
    P: FnMut(u32, u32, u32) -> i32,
    D: FnMut(u32, u32, u32, u32) -> i32,
{
    if probe(SUB_557_PROBE_RECORD, a1, a1) == -1 {
        return 1;
    }
    dispatch(a1, a1, vtable, 0x2C)
}

// ---------------------------------------------------------------------------
// 0x00526630, retail_align_batch249 partial row
// ---------------------------------------------------------------------------

pub const SUB_526630_OBJECT_SLOT: u32 = 0x0087_F334;

/// Complete port of `sub_526630` (`0x00526630`).
///
/// The assembly sets `eax = [0x87F334]`, `edx = 0`, `ebx = -1` before
/// calling `sub_54AE20`; the returned EAX is forwarded unchanged.
pub fn sub_526630_dispatch_upgrade<C>(object: u32, mut call: C) -> i32
where
    C: FnMut(u32, u32, i32) -> i32,
{
    call(object, 0, -1)
}

// ---------------------------------------------------------------------------
// 0x005669F0, retail_align_batch243 partial row
// ---------------------------------------------------------------------------

/// Complete port of `sub_5669F0` (`0x005669F0`).
///
/// The string helper preserves EDX, and the null-result jump
/// (`005669f9: je 00566a02`) leaves that register untouched before
/// `GetPrivateProfileIntA` pushes it as the default.  The earlier partial
/// model replaced this live registered default with zero.
pub fn sub_5669f0_ini_upgrade(
    env_text: Option<&str>,
    fallback_edx: u32,
    ini_value: Option<u32>,
) -> u32 {
    let default = match env_text {
        Some(text) => crate::retail_align_batch243::sub_5669f0_atoi_prefix(text) as u32,
        None => fallback_edx,
    };
    ini_value.unwrap_or(default)
}

// ---------------------------------------------------------------------------
// 0x00541800, retail_align_batch246 partial row
// ---------------------------------------------------------------------------

/// Complete port of `sub_541800` (`0x00541800`).
///
/// The two helpers are invoked in order with `(1,1)` and `(1)`; their results
/// are discarded and the original EAX input is returned.
pub fn sub_541800_passthrough_upgrade<A, B>(a1: i32, mut first: A, mut second: B) -> i32
where
    A: FnMut(i32, i32),
    B: FnMut(i32),
{
    first(1, 1);
    second(1);
    a1
}

// ---------------------------------------------------------------------------
// 0x0054B5F0, retail_align_batch246 partial row
// ---------------------------------------------------------------------------

/// Complete port of `sub_54B5F0` (`0x0054B5F0`).
///
/// Besides the three row writes, the body calls `sub_568558(index, a3)` and
/// `sub_54B630(index, a3 != 0 ? hidden_edx : 0)`.  EDX is saved into EBP at
/// `0054b5f5` and is a real hidden input of this userpurge function.
pub fn sub_54b5f0_set_row_upgrade<C1, C2>(
    a1: usize,
    a2: i32,
    a3: i32,
    a4: i32,
    hidden_edx: i32,
    row: &mut [i32; 4],
    mut call_568558: C1,
    mut call_54b630: C2,
) -> i32
where
    C1: FnMut(usize, i32),
    C2: FnMut(usize, i32) -> i32,
{
    row[0] = a3;
    row[2] = a2;
    row[3] = a4;
    call_568558(a1, a3);
    let second = if a3 == 0 { 0 } else { hidden_edx };
    call_54b630(a1, second)
}

// ---------------------------------------------------------------------------
// 0x0051CC90, retail_align_batch249 partial row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub51cc90Globals {
    pub dword_855450: u32,
    pub dword_855464: u32,
    pub word_82650e: u16,
    pub dword_853b38: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51cc90Call {
    Sub4fbf90 { code: i32, arg: i32 },
    Sub555510 { object: u32, edx: i32 },
    Sub557510 { prior_eax: i32, edx: i32 },
}

/// Complete port of `sub_51CC90` (`0x0051CC90`).
///
/// The body clears `dword_855464` before `sub_555510([0x855450], 0)` and
/// returns whichever of the last two calls ran.  The earlier partial helper
/// omitted the global clear and both register arguments.
pub fn sub_51cc90_run_upgrade<C>(globals: &mut Sub51cc90Globals, mut call: C) -> i32
where
    C: FnMut(Sub51cc90Call) -> i32,
{
    let _ = call(Sub51cc90Call::Sub4fbf90 { code: 60, arg: 7 });
    globals.dword_855464 = 0;
    let object = globals.dword_855450;
    let result = call(Sub51cc90Call::Sub555510 { object, edx: 0 });
    if globals.word_82650e != 0 || globals.dword_853b38 == 1 {
        call(Sub51cc90Call::Sub557510 {
            prior_eax: result,
            edx: 0,
        })
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x0047C6B0, retail_align_batch251 partial row
// ---------------------------------------------------------------------------

pub const SUB_47C6B0_IDS: [u32; 4] = [0x221, 0x214, 0x32E, 0x2FD];
pub const SUB_47C6B0_STACK: [i32; 6] = [0, 0x007C_3C6E, 0x1D, 1, 0x00_47C_870, -1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub47c6b0RegisterArgs {
    pub eax: i32,
    pub ebx: i32,
    pub edx_values: [i32; 2],
    pub ecx_values: [i32; 2],
    pub stack: [i32; 6],
}

/// Complete port of `sub_47C6B0` (`0x0047C6B0`).
///
/// The four `sub_530080` calls use ids `0x221/0x214/0x32E/0x2FD` and fill
/// `dword_68C57C..dword_68C588`.  `sub_4820F0` then receives EAX=EBX=2,
/// EDX pointing at the first pair, ECX at the second pair, and six stack
/// arguments.
pub fn sub_47c6b0_setup_upgrade<Q, R>(mut query: Q, mut register: R) -> ([i32; 4], i32)
where
    Q: FnMut(u32) -> i32,
    R: FnMut(Sub47c6b0RegisterArgs) -> i32,
{
    let mut values = [0i32; 4];
    for (index, id) in SUB_47C6B0_IDS.iter().enumerate() {
        values[index] = query(*id);
    }
    let args = Sub47c6b0RegisterArgs {
        eax: 2,
        ebx: 2,
        edx_values: [values[0], values[1]],
        ecx_values: [values[2], values[3]],
        stack: SUB_47C6B0_STACK,
    };
    let result = register(args);
    (values, result)
}

// ---------------------------------------------------------------------------
// 0x00417AE0 and 0x00417B50, retail_align_batch251 partial rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub417SetupTarget {
    Sub41afd0,
    Sub416e00,
    Sub416b30,
    Sub411fe0,
    Sub411e20,
    Sub411b30,
    Sub41b020,
    Sub411890,
    Sub412150,
    Sub41bb10,
}

pub const SUB_417AE0_SEQUENCE: [Sub417SetupTarget; 9] = [
    Sub417SetupTarget::Sub41afd0,
    Sub417SetupTarget::Sub416e00,
    Sub417SetupTarget::Sub411fe0,
    Sub417SetupTarget::Sub411e20,
    Sub417SetupTarget::Sub411b30,
    Sub417SetupTarget::Sub41b020,
    Sub417SetupTarget::Sub411890,
    Sub417SetupTarget::Sub412150,
    Sub417SetupTarget::Sub41bb10,
];

pub const SUB_417B50_SEQUENCE: [Sub417SetupTarget; 9] = [
    Sub417SetupTarget::Sub41afd0,
    Sub417SetupTarget::Sub416b30,
    Sub417SetupTarget::Sub411fe0,
    Sub417SetupTarget::Sub411e20,
    Sub417SetupTarget::Sub411b30,
    Sub417SetupTarget::Sub41b020,
    Sub417SetupTarget::Sub411890,
    Sub417SetupTarget::Sub412150,
    Sub417SetupTarget::Sub41bb10,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub417SetupObject {
    pub field688: u32,
}

fn sub_417_setup_upgrade<C>(
    this: u32,
    object: &mut Sub417SetupObject,
    sequence: &[Sub417SetupTarget; 9],
    mut call: C,
) -> i32
where
    C: FnMut(u32, Sub417SetupTarget) -> i32,
{
    object.field688 = 1;
    let mut last = 0;
    for target in sequence {
        last = call(this, *target);
    }
    last
}

/// Complete target-address port of `sub_417AE0` (`0x00417AE0`).
pub fn sub_417ae0_run_upgrade<C>(this: u32, object: &mut Sub417SetupObject, call: C) -> i32
where
    C: FnMut(u32, Sub417SetupTarget) -> i32,
{
    sub_417_setup_upgrade(this, object, &SUB_417AE0_SEQUENCE, call)
}

/// Complete target-address port of `sub_417B50` (`0x00417B50`).
pub fn sub_417b50_run_upgrade<C>(this: u32, object: &mut Sub417SetupObject, call: C) -> i32
where
    C: FnMut(u32, Sub417SetupTarget) -> i32,
{
    sub_417_setup_upgrade(this, object, &SUB_417B50_SEQUENCE, call)
}

// ---------------------------------------------------------------------------
// 0x00523B00, retail_align_batch249 partial row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub523b00State {
    pub critical_section: u32,
    pub dword_82651c: i32,
    pub dword_85356c: i32,
}

/// Complete port of `sub_523B00` (`0x00523B00`).
///
/// The saved critical-section pointer is passed to EnterCriticalSection,
/// LeaveCriticalSection and `sub_555510`; the global `dword_87E3B4` is
/// cleared between enter and leave.  In the mode-2 branch
/// `dword_85356C` is zeroed and its address goes to `sub_517360(0x22, ...)`.
pub fn sub_523b00_run_upgrade<E, L, P, Q>(
    state: &mut Sub523b00State,
    mut enter_critical: E,
    mut leave_critical: L,
    mut call_555510: P,
    mut call_517360: Q,
) -> i32
where
    E: FnMut(u32),
    L: FnMut(u32),
    P: FnMut(u32) -> i32,
    Q: FnMut(i32, i32, &mut i32, i32) -> i32,
{
    let saved = state.critical_section;
    enter_critical(saved);
    state.critical_section = 0;
    leave_critical(saved);
    let result = call_555510(saved);
    if state.dword_82651c == 2 {
        state.dword_85356c = 0;
        let slot_before = state.dword_85356c;
        return call_517360(0x22, slot_before, &mut state.dword_85356c, 0);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00526660, retail_align_batch249 partial row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub526660CompleteState {
    pub dword_5cf0a4: u32,
    pub dword_5cf0ac: u32,
    pub dword_87f340: u32,
    pub dword_5cf0b0: u32,
    pub dword_5cf0b8: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub526660Call {
    Sub54a8ac(u32),
    Sub545b30(u32),
}

/// Complete port of `sub_526660` (`0x00526660`).
///
/// The first branch resets through `dword_5CF0A4`, releases the object in
/// `dword_5CF0AC`, and clears that field.  The second branch does the same
/// through `dword_5CF0B0` and `dword_5CF0B8`; the flagged value is not fed
/// back into the state.  Finally `dword_87F340` is cleared and zero returned.
pub fn sub_526660_reset_upgrade<C>(state: &mut Sub526660CompleteState, mut call: C) -> i32
where
    C: FnMut(Sub526660Call) -> i32,
{
    if state.dword_5cf0ac != 0 {
        let _ = call(Sub526660Call::Sub54a8ac(state.dword_5cf0a4));
        let _ = call(Sub526660Call::Sub545b30(state.dword_5cf0ac));
        state.dword_5cf0ac = 0;
    }
    if state.dword_87f340 != 0 && state.dword_5cf0b8 != 0 {
        let _ = call(Sub526660Call::Sub54a8ac(state.dword_5cf0b0));
        let _ = call(Sub526660Call::Sub545b30(state.dword_5cf0b8));
        state.dword_5cf0b8 = 0;
    }
    state.dword_87f340 = 0;
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade1_sub_431820_register_triple_and_unconditional_zero() {
        let calls = RefCell::new(Vec::new());
        let handle = sub_431820_alloc_upgrade(
            |args| {
                calls.borrow_mut().push(format!(
                    "alloc:{:#x}:{:#x}:{:#x}",
                    args.tag_ptr, args.size, args.extra
                ));
                99
            },
            |handle, value, size| {
                calls
                    .borrow_mut()
                    .push(format!("zero:{handle}:{value}:{size}"));
            },
        );
        assert_eq!(handle, 99);
        assert_eq!(
            *calls.borrow(),
            vec![
                "alloc:0x59284d:0x30:0x10".to_string(),
                "zero:99:0:48".to_string()
            ]
        );
        let zeroed_null = Cell::new(false);
        let null = sub_431820_alloc_upgrade(
            |args| {
                assert_eq!(args, SUB_431820_ALLOC_ARGS);
                0
            },
            |handle, value, size| {
                assert_eq!((handle, value, size), (0, 0, 48));
                zeroed_null.set(true);
            },
        );
        assert_eq!(null, 0);
        assert!(zeroed_null.get());
    }

    #[test]
    fn upgrade1_sub_431860_release_targets_include_state_pointer() {
        let mut state = Sub431860CompleteState {
            byte0: 7,
            field32: 9,
            field36: 5,
        };
        let seen = RefCell::new(Vec::new());
        let result = sub_431860_reset_upgrade(&mut state, |target| {
            seen.borrow_mut().push(target);
            match target {
                Sub431860Release::Field36(_) => 111,
                Sub431860Release::StateObject => 222,
            }
        });
        assert_eq!(result, 222);
        assert_eq!(state, Sub431860CompleteState::default());
        assert_eq!(
            *seen.borrow(),
            vec![Sub431860Release::Field36(5), Sub431860Release::StateObject]
        );
        let mut empty = Sub431860CompleteState::default();
        let seen2 = RefCell::new(Vec::new());
        let result2 = sub_431860_reset_upgrade(&mut empty, |target| {
            seen2.borrow_mut().push(target);
            303
        });
        assert_eq!(result2, 303);
        assert_eq!(*seen2.borrow(), vec![Sub431860Release::StateObject]);
    }

    #[test]
    fn upgrade1_sub_43b940_bias_arguments_and_pointer_return() {
        let input = Sub43B940Input {
            field184: 1,
            piece_byte8: 2,
            vec140: [1, 2, 3],
            vec144: [4, 5, 6],
            vec148: [7, 8, 9],
            vec152: [10, 11, 12],
        };
        let seen = RefCell::new(Vec::new());
        let mut a2 = [0.0f32, 1.0];
        let returned = sub_43b940_update_upgrade(
            &input,
            &mut a2,
            0xABCD,
            |args| seen.borrow_mut().push(args),
            || 2.25,
        );
        assert_eq!(returned, 0xABCD);
        assert_eq!(a2[1], 3.75);
        assert_eq!(
            *seen.borrow(),
            vec![[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]]
        );

        let mut unchanged = [0.0f32, 5.0];
        let no_call = Cell::new(true);
        let returned2 = sub_43b940_update_upgrade(
            &Sub43B940Input {
                piece_byte8: 0x0E,
                ..input
            },
            &mut unchanged,
            7,
            |_| no_call.set(false),
            || 1.0,
        );
        assert_eq!(returned2, 7);
        assert_eq!(unchanged[1], 5.0);
        assert!(no_call.get());

        let mut from_default = [0.0f32, 0.0];
        let returned3 = sub_43b940_update_upgrade(
            &Sub43B940Input {
                field184: 0,
                piece_byte8: 0x0E,
                ..input
            },
            &mut from_default,
            8,
            |_| panic!("field184=0 skips sub_4E9B50"),
            || 1.0,
        );
        assert_eq!(returned3, 8);
        assert_eq!(from_default[1], 2.5);
    }

    #[test]
    fn upgrade1_sub_453d30_return_keeps_eax_high_bits() {
        let log = RefCell::new(Vec::new());
        let result = sub_453d30_setup_upgrade(
            || log.borrow_mut().push("setup"),
            |mode| {
                log.borrow_mut().push("mode");
                assert_eq!(mode, 2);
            },
            9,
        );
        assert_eq!(result, 0x109);
        assert_eq!(*log.borrow(), vec!["setup", "mode"]);
        assert_eq!(sub_453d30_setup_upgrade(|| {}, |_| {}, 0xFF), 0x1FF);
        assert_eq!(sub_453d30_setup_upgrade(|| {}, |_| {}, 0), 0x100);
    }

    #[test]
    fn upgrade1_sub_551d10_installs_callback_and_forwards_edx() {
        let mut table = [0u8; 128];
        table[5] = 4;
        table[6] = 8;
        let mut state = Sub551d10CompleteState {
            palette: [7; 256],
            callback_5c4448: 0xDEAD,
            word_5c448c: 16,
            state_5c4450: 0x1234,
            out_9e9500: 0x55,
        };
        state.palette[0] = 99;
        state.palette[255] = 55;
        let seen = RefCell::new(Vec::new());
        let result = sub_551d10_flush_upgrade(
            5,
            0x77,
            &mut state,
            &table,
            |_, _| panic!("code 4 must not invoke sub_56C0D0"),
            |args| seen.borrow_mut().push(args),
        );
        assert_eq!(result, 99);
        assert_eq!(state.palette[0], 99);
        assert_eq!(state.callback_5c4448, 0);
        assert_eq!(state.state_5c4450, 0);
        assert_eq!(state.out_9e9500, 0x55);
        assert_eq!(
            *seen.borrow(),
            vec![Sub551d10B140Args {
                eax: 5,
                edx: 0x77,
                ecx: SUB_551D10_ARG_5C4430,
                buffer0: 0,
            }]
        );

        let seen2 = RefCell::new(Vec::new());
        let result2 = sub_551d10_flush_upgrade(
            6,
            0x88,
            &mut state,
            &table,
            |a1, code| {
                assert_eq!((a1, code), (6, 123));
                Sub551d10C0d0Result {
                    eax: 7,
                    ecx: 0xCAFE_BABEu32 as i32,
                    buffer0: 0x11,
                }
            },
            |args| seen2.borrow_mut().push(args),
        );
        assert_eq!(result2, 55);
        assert_eq!(state.palette[255], 55);
        assert_eq!(state.out_9e9500, 7);
        assert_eq!(state.state_5c4450, 0);
        assert_eq!(state.callback_5c4448, SUB_551D10_CALLBACK_56C7D0);
        assert_eq!(
            *seen2.borrow(),
            vec![Sub551d10B140Args {
                eax: 6,
                edx: 0x88,
                ecx: SUB_551D10_ARG_5C4430,
                buffer0: 0x11,
            }]
        );

        state.word_5c448c = 8;
        state.palette[255] = 66;
        let seen3 = RefCell::new(Vec::new());
        let result3 = sub_551d10_flush_upgrade(
            6,
            0x99,
            &mut state,
            &table,
            |_, _| panic!("format byte must be 16 for the fallback hook"),
            |args| seen3.borrow_mut().push(args),
        );
        assert_eq!(result3, 66);
        assert_eq!(state.callback_5c4448, 0);
        assert_eq!(seen3.borrow()[0].buffer0, 0);
        assert_eq!(seen3.borrow()[0].edx, 0x99);
    }

    #[test]
    fn upgrade1_sub_52c340_second_call_reuses_one_buffer_pointer() {
        let log = RefCell::new(Vec::new());
        let result = sub_52c340_step_upgrade(
            0x1234,
            0xBEEF_0000,
            |a1, zero| log.borrow_mut().push(format!("first:{a1:#x}:{zero}")),
            |a, b, c| {
                assert_eq!((a, b, c), (0xBEEF_0000, 0xBEEF_0000, 0xBEEF_0000));
                log.borrow_mut()
                    .push(format!("second:{a:#x}:{b:#x}:{c:#x}"));
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(
            *log.borrow(),
            vec![
                "first:0x1234:0".to_string(),
                "second:0xbeef0000:0xbeef0000:0xbeef0000".to_string()
            ]
        );
    }

    #[test]
    fn upgrade1_sub_505ff0_and_sub_505400_complete_register_contracts() {
        let mut state = Sub505ff0CompleteState {
            dword_8288b4: 4,
            dword_8288e50: 77,
            dword_8288b8: 9,
        };
        let log = RefCell::new(Vec::new());
        let result = sub_505ff0_reset_upgrade(
            0x1357,
            &mut state,
            Sub505ff0Globals {
                dword_5cf098: 0x2468,
                dword_7c3d00: 0x9753,
            },
            |this| log.borrow_mut().push(format!("render:{this:#x}")),
            |v| log.borrow_mut().push(format!("release:{v}")),
            |a, b, c, d| {
                log.borrow_mut()
                    .push(format!("final:{a:#x}:{b}:{c:#x}:{d}"));
                33
            },
        );
        assert_eq!(result, 33);
        assert_eq!(
            *log.borrow(),
            vec![
                "render:0x1357".to_string(),
                "release:77".to_string(),
                "final:0x2468:17:0x9753:64".to_string()
            ]
        );
        assert_eq!(state, Sub505ff0CompleteState::default());

        let empty_result = sub_505400_delta_upgrade(
            0xABC,
            0xCDCD,
            10,
            |table, this| {
                assert_eq!((table, this), (0xCDCD, 0xABC));
                None
            },
            |dest, format| {
                assert_eq!((dest, format), (SUB_505400_DEST, SUB_505400_EMPTY_FORMAT));
                12
            },
            |_, _| panic!("empty result must not format a value"),
        );
        assert_eq!(empty_result, 12);
        let value_result = sub_505400_delta_upgrade(
            0xABC,
            0xCDCD,
            10,
            |_, _| {
                let mut buffer = [0.0f32; 10];
                buffer[5] = 12.25;
                Some(buffer)
            },
            |_, _| panic!("found result must not format the empty string"),
            |dest, delta| {
                assert_eq!(dest, SUB_505400_DEST);
                assert_eq!(delta, 2.25);
                0x55
            },
        );
        assert_eq!(value_result, 0x55);
    }

    #[test]
    fn upgrade1_sub_557120_and_sub_5571d0_probe_and_slots() {
        let log = RefCell::new(Vec::new());
        let result = sub_557120_step_upgrade(
            0x1234,
            0x5678,
            |record, a, b| {
                log.borrow_mut()
                    .push(format!("probe:{record:#x}:{a:#x}:{b:#x}"));
                5
            },
            |a, b, vtable, slot| {
                log.borrow_mut()
                    .push(format!("dispatch:{a:#x}:{b:#x}:{vtable:#x}:{slot:#x}"));
                8
            },
            |record| log.borrow_mut().push(format!("cleanup:{record:#x}")),
        );
        assert_eq!(result, 8);
        assert_eq!(
            *log.borrow(),
            vec![
                "probe:0x9ec33c:0x1234:0x1234".to_string(),
                "dispatch:0x1234:0x1234:0x5678:0xc".to_string(),
                "cleanup:0x9ec33c".to_string()
            ]
        );
        let missed = sub_557120_step_upgrade(
            1,
            2,
            |_, _, _| -1,
            |_, _, _, _| panic!("-1 probe must not dispatch"),
            |_| panic!("-1 probe must not clean up"),
        );
        assert_eq!(missed, 0);

        let log2 = RefCell::new(Vec::new());
        let result2 = sub_5571d0_probe_upgrade(
            0x42,
            0x99,
            |record, a, b| {
                log2.borrow_mut().push(format!("probe:{record:#x}:{a}:{b}"));
                0
            },
            |a, b, vtable, slot| {
                log2.borrow_mut()
                    .push(format!("dispatch:{a}:{b}:{vtable:#x}:{slot:#x}"));
                19
            },
        );
        assert_eq!(result2, 19);
        assert_eq!(
            *log2.borrow(),
            vec![
                "probe:0x9ec33c:66:66".to_string(),
                "dispatch:66:66:0x99:0x2c".to_string()
            ]
        );
        assert_eq!(
            sub_5571d0_probe_upgrade(
                1,
                2,
                |_, _, _| -1,
                |_, _, _, _| panic!("-1 probe must return 1")
            ),
            1
        );
    }

    #[test]
    fn upgrade1_sub_526630_and_sub_541800_register_contracts() {
        let seen = RefCell::new(Vec::new());
        let result = sub_526630_dispatch_upgrade(0x1234_5678, |object, edx, ebx| {
            seen.borrow_mut().push((object, edx, ebx));
            0x55
        });
        assert_eq!(result, 0x55);
        assert_eq!(*seen.borrow(), vec![(0x1234_5678, 0, -1)]);

        let log = RefCell::new(Vec::new());
        let result2 = sub_541800_passthrough_upgrade(
            0x1234_5678,
            |a, b| log.borrow_mut().push(format!("first:{a}:{b}")),
            |a| log.borrow_mut().push(format!("second:{a}")),
        );
        assert_eq!(result2, 0x1234_5678);
        assert_eq!(
            *log.borrow(),
            vec!["first:1:1".to_string(), "second:1".to_string()]
        );
        assert_eq!(sub_541800_passthrough_upgrade(-7, |_, _| {}, |_| {}), -7);
    }

    #[test]
    fn upgrade1_sub_5669f0_uses_live_edx_default() {
        assert_eq!(sub_5669f0_ini_upgrade(None, 0x1234_5678, None), 0x1234_5678);
        assert_eq!(
            sub_5669f0_ini_upgrade(Some("  -42xyz"), 7, None),
            (-42i32) as u32
        );
        assert_eq!(sub_5669f0_ini_upgrade(Some("42"), 7, Some(9)), 9);
        assert_eq!(sub_5669f0_ini_upgrade(Some("abc"), 7, None), 0);
    }

    #[test]
    fn upgrade1_sub_54b5f0_row_writes_and_hidden_edx_gate() {
        let mut row = [10, 20, 30, 40];
        let log = RefCell::new(Vec::new());
        let result = sub_54b5f0_set_row_upgrade(
            3,
            0xA2,
            0xA3,
            0xA4,
            0x1111,
            &mut row,
            |index, a3| log.borrow_mut().push(format!("558:{index}:{a3}")),
            |index, edx| {
                log.borrow_mut().push(format!("630:{index}:{edx:#x}"));
                88
            },
        );
        assert_eq!(result, 88);
        assert_eq!(row, [0xA3, 20, 0xA2, 0xA4]);
        assert_eq!(
            *log.borrow(),
            vec!["558:3:163".to_string(), "630:3:0x1111".to_string()]
        );

        let mut row2 = [0; 4];
        let second_arg = Cell::new(0);
        let result2 = sub_54b5f0_set_row_upgrade(
            0,
            1,
            0,
            2,
            0x2222,
            &mut row2,
            |_, _| {},
            |_, edx| {
                second_arg.set(edx);
                0
            },
        );
        assert_eq!(result2, 0);
        assert_eq!(second_arg.get(), 0);
        assert_eq!(row2, [0, 0, 1, 2]);
    }

    #[test]
    fn upgrade1_sub_51cc90_clears_global_and_forwards_register_arguments() {
        let mut globals = Sub51cc90Globals {
            dword_855450: 0x5555,
            dword_855464: 0x99,
            word_82650e: 0,
            dword_853b38: 0,
        };
        let log = RefCell::new(Vec::new());
        let result = sub_51cc90_run_upgrade(&mut globals, |call| {
            log.borrow_mut().push(call);
            match call {
                Sub51cc90Call::Sub4fbf90 { .. } => 4,
                Sub51cc90Call::Sub555510 { .. } => 21,
                Sub51cc90Call::Sub557510 { .. } => 33,
            }
        });
        assert_eq!(result, 21);
        assert_eq!(globals.dword_855464, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                Sub51cc90Call::Sub4fbf90 { code: 60, arg: 7 },
                Sub51cc90Call::Sub555510 {
                    object: 0x5555,
                    edx: 0
                }
            ]
        );

        let mut globals2 = Sub51cc90Globals {
            word_82650e: 1,
            ..globals
        };
        let log2 = RefCell::new(Vec::new());
        let result2 = sub_51cc90_run_upgrade(&mut globals2, |call| {
            log2.borrow_mut().push(call);
            match call {
                Sub51cc90Call::Sub4fbf90 { .. } => 4,
                Sub51cc90Call::Sub555510 { .. } => 21,
                Sub51cc90Call::Sub557510 { .. } => 33,
            }
        });
        assert_eq!(result2, 33);
        assert_eq!(
            *log2.borrow(),
            vec![
                Sub51cc90Call::Sub4fbf90 { code: 60, arg: 7 },
                Sub51cc90Call::Sub555510 {
                    object: 0x5555,
                    edx: 0
                },
                Sub51cc90Call::Sub557510 {
                    prior_eax: 21,
                    edx: 0
                }
            ]
        );
        let mut globals3 = Sub51cc90Globals {
            word_82650e: 0,
            dword_853b38: 1,
            ..globals
        };
        let result3 = sub_51cc90_run_upgrade(&mut globals3, |call| match call {
            Sub51cc90Call::Sub557510 { .. } => 44,
            _ => 5,
        });
        assert_eq!(result3, 44);
    }

    #[test]
    fn upgrade1_sub_47c6b0_query_ids_and_registration_arguments() {
        let ids = RefCell::new(Vec::new());
        let seen = RefCell::new(None);
        let (values, result) = sub_47c6b0_setup_upgrade(
            |id| {
                ids.borrow_mut().push(id);
                match id {
                    0x221 => 1,
                    0x214 => 12,
                    0x32E => 23,
                    0x2FD => 34,
                    _ => panic!("unexpected query id"),
                }
            },
            |args| {
                *seen.borrow_mut() = Some(args);
                42
            },
        );
        assert_eq!(*ids.borrow(), vec![0x221, 0x214, 0x32E, 0x2FD]);
        assert_eq!(values, [1, 12, 23, 34]);
        assert_eq!(result, 42);
        assert_eq!(
            seen.borrow().unwrap(),
            Sub47c6b0RegisterArgs {
                eax: 2,
                ebx: 2,
                edx_values: [1, 12],
                ecx_values: [23, 34],
                stack: [0, 0x007C_3C6E, 0x1D, 1, 0x00_47C_870, -1],
            }
        );
    }

    #[test]
    fn upgrade1_sub_417ae0_and_sub_417b50_exact_target_addresses() {
        let log = RefCell::new(Vec::new());
        let mut object = Sub417SetupObject::default();
        let result = sub_417ae0_run_upgrade(0xABCD, &mut object, |this, target| {
            log.borrow_mut().push((this, target));
            if target == Sub417SetupTarget::Sub41bb10 {
                90
            } else {
                1
            }
        });
        assert_eq!(result, 90);
        assert_eq!(object.field688, 1);
        assert_eq!(log.borrow().len(), 9);
        assert!(log.borrow().iter().all(|(this, _)| *this == 0xABCD));
        let targets: Vec<_> = log.borrow().iter().map(|(_, target)| *target).collect();
        assert_eq!(targets, SUB_417AE0_SEQUENCE);

        let log2 = RefCell::new(Vec::new());
        let mut object2 = Sub417SetupObject::default();
        let result2 = sub_417b50_run_upgrade(0x1234, &mut object2, |this, target| {
            log2.borrow_mut().push((this, target));
            if target == Sub417SetupTarget::Sub41bb10 {
                8
            } else {
                2
            }
        });
        assert_eq!(result2, 8);
        assert_eq!(object2.field688, 1);
        let targets2: Vec<_> = log2.borrow().iter().map(|(_, target)| *target).collect();
        assert_eq!(targets2, SUB_417B50_SEQUENCE);
        assert_eq!(targets2[1], Sub417SetupTarget::Sub416b30);
    }

    #[test]
    fn upgrade1_sub_523b00_critical_section_and_mode_two_slot() {
        let mut state = Sub523b00State {
            critical_section: 0x4444,
            dword_82651c: 2,
            dword_85356c: 77,
        };
        let log = RefCell::new(Vec::new());
        let result = sub_523b00_run_upgrade(
            &mut state,
            |section| log.borrow_mut().push(format!("enter:{section:#x}")),
            |section| log.borrow_mut().push(format!("leave:{section:#x}")),
            |section| {
                log.borrow_mut().push(format!("555510:{section:#x}"));
                11
            },
            |code, slot_before, slot, ebx| {
                assert_eq!((code, slot_before, ebx), (0x22, 0, 0));
                assert_eq!(*slot, 0);
                log.borrow_mut()
                    .push(format!("517360:{code:#x}:{slot_before}:{ebx}"));
                *slot = 99;
                33
            },
        );
        assert_eq!(result, 33);
        assert_eq!(state.critical_section, 0);
        assert_eq!(state.dword_85356c, 99);
        assert_eq!(
            *log.borrow(),
            vec![
                "enter:0x4444".to_string(),
                "leave:0x4444".to_string(),
                "555510:0x4444".to_string(),
                "517360:0x22:0:0".to_string()
            ]
        );

        let mut state2 = Sub523b00State {
            critical_section: 0x5555,
            dword_82651c: 1,
            dword_85356c: 77,
        };
        let log2 = RefCell::new(Vec::new());
        let result2 = sub_523b00_run_upgrade(
            &mut state2,
            |section| log2.borrow_mut().push(format!("enter:{section:#x}")),
            |section| log2.borrow_mut().push(format!("leave:{section:#x}")),
            |section| {
                log2.borrow_mut().push(format!("555510:{section:#x}"));
                12
            },
            |_, _, _, _| panic!("mode 1 must not send message 0x22"),
        );
        assert_eq!(result2, 12);
        assert_eq!(state2.dword_85356c, 77);
        assert_eq!(state2.critical_section, 0);
        assert_eq!(log2.borrow().len(), 3);
    }

    #[test]
    fn upgrade1_sub_526660_resets_through_split_globals_and_releases_objects() {
        let mut state = Sub526660CompleteState {
            dword_5cf0a4: 0x2002,
            dword_5cf0ac: 0x1001,
            dword_87f340: 1,
            dword_5cf0b0: 0x4004,
            dword_5cf0b8: 0x3003,
        };
        let log = RefCell::new(Vec::new());
        let result = sub_526660_reset_upgrade(&mut state, |call| {
            log.borrow_mut().push(call);
            111
        });
        assert_eq!(result, 0);
        assert_eq!(state.dword_5cf0ac, 0);
        assert_eq!(state.dword_5cf0b8, 0);
        assert_eq!(state.dword_87f340, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                Sub526660Call::Sub54a8ac(0x2002),
                Sub526660Call::Sub545b30(0x1001),
                Sub526660Call::Sub54a8ac(0x4004),
                Sub526660Call::Sub545b30(0x3003)
            ]
        );

        let mut only_flag = Sub526660CompleteState {
            dword_87f340: 1,
            dword_5cf0b8: 0,
            ..Sub526660CompleteState::default()
        };
        let calls = RefCell::new(0);
        assert_eq!(
            sub_526660_reset_upgrade(&mut only_flag, |_| {
                *calls.borrow_mut() += 1;
                1
            }),
            0
        );
        assert_eq!(*calls.borrow(), 0);
        assert_eq!(only_flag.dword_87f340, 0);

        let mut ac_only = Sub526660CompleteState {
            dword_5cf0a4: 0xAAAA,
            dword_5cf0ac: 0xBBBB,
            dword_87f340: 0,
            dword_5cf0b0: 0xCCCC,
            dword_5cf0b8: 0xDDDD,
        };
        let log3 = RefCell::new(Vec::new());
        sub_526660_reset_upgrade(&mut ac_only, |call| {
            log3.borrow_mut().push(call);
            1
        });
        assert_eq!(
            *log3.borrow(),
            vec![
                Sub526660Call::Sub54a8ac(0xAAAA),
                Sub526660Call::Sub545b30(0xBBBB)
            ]
        );
        assert_eq!(ac_only.dword_5cf0ac, 0);
        assert_eq!(ac_only.dword_5cf0b8, 0xDDDD);
    }
}
