//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade17.md`.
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
pub struct Upgrade17Regs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

// ---------------------------------------------------------------------------
// 0x004F3490 -- unload the driver module and zero the module descriptor
// ---------------------------------------------------------------------------

/// `hLibModule` lives at 0x00824650.  The 36-byte block zeroed by
/// `sub_547C8C(&hLibModule, 36)` starts at this address.
pub const SUB_4F3490_MODULE_ADDR: u32 = 0x0082_4650;
pub const SUB_4F3490_ZERO_BYTES: u32 = 36;

/// `sub_4F3490`: if the module handle is present, `FreeLibrary` it and then
/// call `sub_547C8C(&hLibModule, 36)`.
///
/// Disassembly 0x004F3490..0x004F34B9: `mov edx,[hLibModule]; test edx,edx;
/// jz epilogue; push edx; call [FreeLibrary]; mov edx,24h;
/// mov eax,offset hLibModule; call sub_547C8C`.  `sub_547C8C` sets `EBX=0`
/// and continues into the byte fill loop at 0x00547CA1, so it is a zero-fill
/// of 36 bytes (not a deallocator).  Without a module handle the incoming
/// `EAX` passes through unchanged; otherwise the `EAX` returned by the fill
/// helper is the function result.
pub fn sub_4f3490_upgrade(
    entry_eax: u32,
    module_region: &mut [u8; 36],
    free_library: impl FnOnce(u32),
    zero_memory: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    let handle = u32::from_le_bytes([
        module_region[0],
        module_region[1],
        module_region[2],
        module_region[3],
    ]);
    if handle == 0 {
        return entry_eax;
    }
    free_library(handle);
    let result = zero_memory(SUB_4F3490_MODULE_ADDR, SUB_4F3490_ZERO_BYTES);
    module_region.fill(0);
    result
}

// ---------------------------------------------------------------------------
// 0x004E0550 -- joystick name scan and handler dispatch
// ---------------------------------------------------------------------------

/// The 14 strings read through `off_5BC9A4[i*8]` and the 14 function pointers
/// read through `off_5BC9A8[i*8]` (entry stride 8, string then handler).
pub const SUB_4E0550_NAMES: [&str; 14] = [
    "Microsoft SideWinder game pad",
    "Microsoft SideWinder Freestyle Pro",
    "Microsoft SideWinder Force Feedback Wheel",
    "Microsoft SideWinder 3D Pro",
    "Microsoft SideWinder Precision Pro",
    "Gravis GrIP",
    "Gravis Xterminator",
    "Logitech WingMan Extreme Digital",
    "Logitech WingMan Force",
    "Logitech ThunderPad",
    "CH F-16 Combat Stick",
    "CH Steering Wheel",
    "ThrustMaster Sprint Racing Wheel",
    "Saitek Cyborg 3D Digital Stick",
];
pub const SUB_4E0550_HANDLER_ADDRS: [u32; 14] = [
    0x004E_05D0,
    0x004E_06C0,
    0x004E_0F40,
    0x004E_0E40,
    0x004E_0790,
    0x004E_0890,
    0x004E_0980,
    0x004E_0A90,
    0x004E_0B90,
    0x004E_0C90,
    0x004E_0D30,
    0x004E_1130,
    0x004E_1030,
    0x004E_1250,
];
/// `eax` for `strstr_` = `dword_7C3E88 + 4 + 136 * a2`.
pub const SUB_4E0550_DEVICE_BASE: u32 = 0x007C_3E8C;
pub const SUB_4E0550_DEVICE_STRIDE: u32 = 136;

/// `sub_4E0550`: for `i = 0..13` call `strstr_` with `EAX =
/// dword_7C3E88 + 4 + 136*a2` and `EDX = off_5BC9A4[i*8]`.  On the first
/// match call `off_5BC9A8[i*8]` with `EAX=a1`, `EDX=a2`, `ECX=i` and the
/// incoming `EBX`, then return 1.  With no match return 0.
pub fn sub_4e0550_upgrade(
    a1: u32,
    a2: u32,
    ebx: u32,
    mut strstr_match: impl FnMut(u32, usize) -> bool,
    mut invoke: impl FnMut(usize, Upgrade17Regs),
) -> u32 {
    for i in 0..SUB_4E0550_NAMES.len() {
        let haystack =
            SUB_4E0550_DEVICE_BASE.wrapping_add(SUB_4E0550_DEVICE_STRIDE.wrapping_mul(a2));
        if strstr_match(haystack, i) {
            invoke(
                i,
                Upgrade17Regs {
                    eax: a1,
                    edx: a2,
                    ecx: i as u32,
                    ebx,
                },
            );
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004D1910 -- teardown the replay buffer
// ---------------------------------------------------------------------------

/// `dword_7CBACC` is the start of the 0x40020-byte buffer cleared after
/// `sub_4EFE50(dword_7CBAD0)`.
pub const SUB_4D1910_BLOCK_ADDR: u32 = 0x007C_BACC;
pub const SUB_4D1910_BLOCK_SIZE: u32 = 0x0004_0020;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4d1910State {
    pub dword_7cbad0: u32,
    pub dword_7cbacc: u32,
}

/// `sub_4D1910`: when both `dword_7CBAD0` and `dword_7CBACC` are non-zero,
/// call `sub_4EFE50(eax=dword_7CBAD0)`, then zero 0x40020 bytes starting at
/// 0x007CBACC through `sub_547C8C`, and clear `dword_7CBAD0`.  When either
/// gate is zero the incoming `EAX` is returned untouched.
pub fn sub_4d1910_upgrade(
    state: &mut Sub4d1910State,
    entry_eax: u32,
    mut teardown: impl FnMut(u32),
    mut zero_memory: impl FnMut(u32, u32) -> u32,
) -> u32 {
    let d0 = state.dword_7cbad0;
    if d0 == 0 || state.dword_7cbacc == 0 {
        return entry_eax;
    }
    teardown(d0);
    let result = zero_memory(SUB_4D1910_BLOCK_ADDR, SUB_4D1910_BLOCK_SIZE);
    state.dword_7cbad0 = 0;
    state.dword_7cbacc = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x004F16D0 -- arm the session reset helper
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4f16d0State {
    pub dword_8244d8: u32,
    pub word_82650c: u16,
    pub hiword_826566: u16,
    pub loword_82656a: u16,
}

/// The immediate `EDX=0x0FFFFFFF` passed into `sub_4FB790`.
pub const SUB_4F16D0_MASK_ARG: u32 = 0x0FFF_FFFF;
/// At the `retn` of `sub_4FB790` (0x004FB836) `EDX` holds the last loop
/// index scaled by 16: iteration i=7 leaves `EDX = 7 << 4 = 0x70`.
pub const SUB_4FB790_RETURN_EDX: u32 = 0x0000_0070;

/// `sub_4F16D0`: `EAX=1, EDX=0x0FFFFFFF, ECX=a2` into `sub_4FB790`; the
/// returned `EDX` (0x70) is stored to `dword_8244D8`; `word_82650C=1`,
/// high word of `dword_826566` = 1 and low word of `dword_82656A` = 0;
/// finally `sub_4F15A0()` is reduced to boolean `EAX != 0`.  The incoming
/// `EAX` is saved in a stack slot but never read.
pub fn sub_4f16d0_upgrade(
    entry_eax: u32,
    a2_ecx: u32,
    state: &mut Sub4f16d0State,
    mut call_4fb790: impl FnMut(u32, u32, u32),
    mut reset: impl FnMut() -> u32,
) -> u32 {
    let _ = entry_eax;
    call_4fb790(1, SUB_4F16D0_MASK_ARG, a2_ecx);
    state.dword_8244d8 = SUB_4FB790_RETURN_EDX;
    state.word_82650c = 1;
    state.hiword_826566 = 1;
    state.loword_82656a = 0;
    if reset() != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004F3640 -- three dot products against the axis at +0xB0
// ---------------------------------------------------------------------------

pub const SUB_4F3640_SELF_OFFSETS: [u32; 3] = [0x34, 0x40, 0x4C];
pub const SUB_4F3640_AXIS_OFFSET: u32 = 0xB0;
pub const SUB_4F3640_OUT_OFFSETS: [u32; 3] = [0x7C, 0x80, 0x84];

fn read_f32_le(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn write_f32_le(bytes: &mut [u8], off: usize, value: f32) {
    bytes[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

fn read_vec3_le(bytes: &[u8], off: usize) -> [f32; 3] {
    [
        read_f32_le(bytes, off),
        read_f32_le(bytes, off + 4),
        read_f32_le(bytes, off + 8),
    ]
}

/// `sub_4F3640`: `sub_5470C0` is called with `EAX = a1+0x34 / 0x40 / 0x4C`
/// and `EDX = a1+0xB0`, storing the three double results as f32 at
/// `a1+0x7C / 0x80 / 0x84`; `EAX` returns `a1`.
pub fn sub_4f3640_upgrade(a1: u32, bytes: &mut [u8]) -> u32 {
    let axis = read_vec3_le(bytes, SUB_4F3640_AXIS_OFFSET as usize);
    for i in 0..3 {
        let vector = read_vec3_le(bytes, SUB_4F3640_SELF_OFFSETS[i] as usize);
        let dot = nfs4_engine::retail_math::retail_dot3(vector, axis) as f32;
        write_f32_le(bytes, SUB_4F3640_OUT_OFFSETS[i] as usize, dot);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x004EC690 -- release a sized block and clear its length
// ---------------------------------------------------------------------------

/// `sub_4EC690`: when `*a1 != 0`, call `sub_469170(EAX=1, EDX=0)`, then call
/// `dword_9E7FAC(EAX = (int)*a1 / 2, stack args a1+4 and a1+0x8004)`, zero
/// `*a1` and return the callback's `EAX`.  The shift sequence at
/// 0x004EC6C9..0x004EC6CE is a signed division by two truncated toward zero.
pub fn sub_4ec690_upgrade(
    a1: u32,
    length: &mut i32,
    mut sync: impl FnMut(u32, u32),
    mut free_range: impl FnMut(u32, u32, u32) -> u32,
) -> u32 {
    if *length == 0 {
        return a1;
    }
    sync(1, 0);
    let half = (*length / 2) as u32;
    let result = free_range(half, a1.wrapping_add(4), a1.wrapping_add(0x8004));
    *length = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x004EF280 -- FCE header magic, template copy, size and allocation
// ---------------------------------------------------------------------------

pub const SUB_4EF280_MAGIC: u32 = 0x0010_1014;
pub const SUB_4EF280_TEMPLATE_ADDR: u32 = 0x0082_1C50;
pub const SUB_4EF280_TEMPLATE_BYTES: usize = 8248;
pub const SUB_4EF280_TEMPLATE_WORDS: usize = 2062;
pub const SUB_4EF280_NAME_PTR: u32 = 0x0059_A2EC;

/// `sub_4EF280`: a header whose first dword is not 0x101014 triggers
/// `sub_4EF040()` and a 8248-byte copy from 0x821C50 into the header.  Then
/// `sub_4EF080(EAX=a1)`, size = `132*h[2] + 4*h[3]` (32-bit wrap), and
/// `sub_545990(EAX=0x59A2EC, EDX=size, EBX=0)`; the result is stored at h[1]
/// and `sub_4EEE40(EAX=a1)` runs before `EAX=a1` is returned.
pub fn sub_4ef280_upgrade(
    a1: u32,
    header: &mut [u32],
    template: &[u32],
    mut on_4ef040: impl FnMut(),
    mut on_4ef080: impl FnMut(u32),
    mut alloc: impl FnMut(u32, u32, u32) -> u32,
    mut on_4eee40: impl FnMut(u32),
) -> u32 {
    if header[0] != SUB_4EF280_MAGIC {
        on_4ef040();
        header[..SUB_4EF280_TEMPLATE_WORDS].copy_from_slice(&template[..SUB_4EF280_TEMPLATE_WORDS]);
    }
    on_4ef080(a1);
    let size = header[2]
        .wrapping_mul(132)
        .wrapping_add(header[3].wrapping_mul(4));
    header[1] = alloc(SUB_4EF280_NAME_PTR, size, 0);
    on_4eee40(a1);
    a1
}

// ---------------------------------------------------------------------------
// 0x004EFEA0 -- mode-dependent position helper and qword snapshot write-back
// ---------------------------------------------------------------------------

/// `sub_4EFEA0`: when `dword_8287C8 != 0`, call
/// `sub_46C970(EAX=a1, stack args *a2, a2[1])`; otherwise call the cdecl
/// helper `sub_522FF0(*a2, a2[1], a3)` with the float on the stack.  After
/// either call copy the 8-byte `qword_829058` to `*a2` (`movsd` twice) and
/// return the helper's `EAX`.
pub fn sub_4efea0_upgrade(
    a1: u32,
    a2: &mut [u32; 2],
    a3: f32,
    mode_8287c8_nonzero: bool,
    replacement_qword: u64,
    branch_46c970: impl FnOnce(u32, u32, u32) -> u32,
    branch_522ff0: impl FnOnce(u32, u32, f32) -> u32,
) -> u32 {
    let result = if mode_8287c8_nonzero {
        branch_46c970(a1, a2[0], a2[1])
    } else {
        branch_522ff0(a2[0], a2[1], a3)
    };
    a2[0] = replacement_qword as u32;
    a2[1] = (replacement_qword >> 32) as u32;
    result
}

// ---------------------------------------------------------------------------
// 0x004F1EF0 -- guarded 20-byte backend record copy
// ---------------------------------------------------------------------------

pub const SUB_4F1EF0_STATE_ADDR: u32 = 0x0082_3D48;
pub const SUB_4F1EF0_RECORD_ADDR: u32 = 0x0082_3D6C;
/// `[0x823D48 + 0x10]` is loaded into `EAX` right before the backend
/// callback executes inside `sub_5572B0`.
pub const SUB_4F1EF0_BACKEND_DATA_SLOT: u32 = 0x0082_3D58;
pub const SUB_4F1EF0_FAIL_CODE: u32 = 0x2F9;

/// `sub_4F1EF0`: only when `dword_823E00 == 2` and `a1 != 0`, ask the
/// backend (`sub_5572B0` with `EAX=0x823D48, EDX=a1, ECX=0x823D6C,
/// EBX=0x406`).  The nested callback receives `EAX = *(0x823D48+0x10)`.
/// Non-zero result copies 20 bytes from 0x823D6C to `a2` and returns 1.
/// The zero-result path calls `sub_481FF0(EAX=0x2F9)` and returns 0.
pub fn sub_4f1ef0_upgrade(
    state_823e00: u32,
    a1: u32,
    backend_data_eax: u32,
    backend_callback_present: bool,
    record: &[u8; 20],
    dst: &mut [u8; 20],
    mut backend_lookup: impl FnMut(Upgrade17Regs) -> u32,
    mut report_failure: impl FnMut(u32),
) -> bool {
    if state_823e00 != 2 || a1 == 0 {
        return false;
    }
    let found = if backend_callback_present {
        backend_lookup(Upgrade17Regs {
            eax: backend_data_eax,
            edx: a1,
            ecx: SUB_4F1EF0_RECORD_ADDR,
            ebx: 0x406,
        })
    } else {
        0
    };
    if found != 0 {
        dst.copy_from_slice(record);
        true
    } else {
        report_failure(SUB_4F1EF0_FAIL_CODE);
        false
    }
}

// ---------------------------------------------------------------------------
// 0x00529F00 -- three-stage update when dword_7C3D44 is not 2
// ---------------------------------------------------------------------------

/// `sub_529F00`: `dword_7C3D44 == 2` returns `a1`.  Otherwise
/// `sub_529E60(EAX = *(u32*)(a1+4))`, then `sub_529580(EAX=a1, EDX=a1+0x44,
/// ESI=&out)`, then `sub_523340(EAX=out, stack arg flt_86FA98)` whose `EAX`
/// is returned.
pub fn sub_529f00_upgrade(
    a1: u32,
    state_7c3d44: u32,
    child_handle: u32,
    scale: f32,
    mut step_529e60: impl FnMut(u32),
    mut produce: impl FnMut(u32, u32, &mut u32),
    mut apply_523340: impl FnMut(u32, f32) -> u32,
) -> u32 {
    if state_7c3d44 == 2 {
        return a1;
    }
    step_529e60(child_handle);
    let mut out = 0u32;
    produce(a1, a1.wrapping_add(0x44), &mut out);
    apply_523340(out, scale)
}

// ---------------------------------------------------------------------------
// 0x005194F0 -- 16-byte entry callback loop
// ---------------------------------------------------------------------------

/// `sub_5194F0`: iterate `i < *(i32*)(a1+4)`; an entry whose dword at
/// `a1+16*i+0xC` is non-zero calls it as a function with `EDX = a1+16*i` and
/// `EAX = *(u32*)(a1+16*i+0x10)` (one dword past the entry).  Returns the
/// loop counter at the exit (`count` when it runs to completion).
pub fn sub_5194f0_upgrade(
    a1: u32,
    words: &[u32],
    ecx: u32,
    ebx: u32,
    mut dispatch: impl FnMut(Upgrade17Regs),
) -> u32 {
    let count = words[1] as i32;
    let mut i = 0i32;
    while i < count {
        let index = (i as usize) * 4;
        if words[index + 3] != 0 {
            dispatch(Upgrade17Regs {
                eax: words[index + 4],
                edx: a1.wrapping_add((i as u32).wrapping_mul(16)),
                ecx,
                ebx,
            });
        }
        i += 1;
    }
    i as u32
}

// ---------------------------------------------------------------------------
// 0x0054909C -- install hook, read hWnd, query with bit 16 marker
// ---------------------------------------------------------------------------

pub const SUB_54909C_DEFAULT_HOOK: u32 = 0x0054_B760;

/// `sub_54909C`: if `dword_9EF384 == 0` store 0x54B760.  `sub_548E2C()`
/// (no arguments) returning a negative value returns -1.  Otherwise
/// `sub_54F8C0()` returns the global `hWnd` (0x54F8C0 is exactly
/// `mov eax,ds:hWnd; retn`), that value is pushed to the dword_9E6D78 hook,
/// and a positive result gets bit 16 set.
pub fn sub_54909c_upgrade(
    installed_9ef384: &mut u32,
    probe_548e2c: impl FnOnce() -> i32,
    hwnd: u32,
    lookup_9e6d78: impl FnOnce(u32) -> i32,
) -> i32 {
    if *installed_9ef384 == 0 {
        *installed_9ef384 = SUB_54909C_DEFAULT_HOOK;
    }
    if probe_548e2c() < 0 {
        return -1;
    }
    let value = lookup_9e6d78(hwnd);
    if value > 0 {
        value | 0x0001_0000
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x0057E970 -- recursive name expansion
// ---------------------------------------------------------------------------

/// `sub_57E970`: while `mark[symbol] != 0`, recursively expand
/// `first[symbol]`, then replace `symbol` with `second[symbol]` (both tables
/// use the original symbol byte).  When `mark[symbol] == 0`, append the byte
/// to the output cursor at `dword_A1E310` and return the symbol.  The
/// immediate (non-recursive) path returns the incoming `EAX` unmasked;
/// recursive calls only ever receive values masked by `and eax,0xff`.
pub fn sub_57e970_upgrade(
    symbol: u32,
    mark_table: &[u8; 256],
    first_table: &[u8; 256],
    second_table: &[u8; 256],
    output: &mut Vec<u8>,
) -> u32 {
    fn expand(
        symbol: u32,
        mark: &[u8; 256],
        first: &[u8; 256],
        second: &[u8; 256],
        output: &mut Vec<u8>,
        top: bool,
    ) -> u32 {
        let mut current = symbol;
        let mut first_iteration = true;
        loop {
            let index = (current & 0xff) as usize;
            if mark[index] == 0 {
                output.push(index as u8);
                return if top && first_iteration {
                    symbol
                } else {
                    index as u32
                };
            }
            expand(first[index] as u32, mark, first, second, output, false);
            current = second[index] as u32;
            first_iteration = false;
        }
    }
    expand(symbol, mark_table, first_table, second_table, output, true)
}

// ---------------------------------------------------------------------------
// 0x00518750 -- timer release callback and per-object callback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub518750State {
    pub dword_8535ec: i32,
    pub dword_853694: u32,
    pub dword_853638: u32,
}

/// `sub_518750`: if `dword_8535EC > 0`, call the dword_825E0C callback with
/// the timer value pushed as its stack argument and set the timer to -20.
/// Clear 0x853694 and 0x853638.  If `[a1+0x54]` is non-null call it with
/// `EAX = saved` (timer callback result, or 0), `EDX = 0`, `ECX = a1` and
/// return that callback's `EAX`; otherwise return `saved`.
pub fn sub_518750_upgrade(
    a1: u32,
    state: &mut Sub518750State,
    release_825e0c: impl FnOnce(u32) -> u32,
    object_callback: Option<impl FnOnce(u32, u32, u32) -> u32>,
) -> u32 {
    let mut saved = 0u32;
    if state.dword_8535ec > 0 {
        saved = release_825e0c(state.dword_8535ec as u32);
        state.dword_8535ec = -20;
    }
    state.dword_853694 = 0;
    state.dword_853638 = 0;
    match object_callback {
        Some(callback) => callback(saved, 0, a1),
        None => saved,
    }
}

// ---------------------------------------------------------------------------
// 0x004F15A0 -- state reset with word table and three follow-up calls
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sub4f15a0State {
    pub dword_826518: u32,
    pub dword_82651c: u32,
    pub dword_7c4d40: u32,
    pub dword_7c4bec: u32,
    pub dword_823e00: u32,
    pub byte_826544: u8,
    /// Words at 0x82656A + 2*index.  Index 0 is untouched by this function;
    /// index 1 becomes 0 and indices 2..8 become 0xFFFF.
    pub words_82656a: [u16; 9],
    pub dword_8244d4: u32,
}

/// `sub_4F15A0`: writes 0x826518=3, 0x82651C=2, 0x7C4D40=1, 0x7C4BEC=4,
/// 0x823E00=0, byte 0x826544=1, word 0x82656C=0 and words
/// 0x82656E..0x82657A=0xFFFF; then calls `sub_4F2E40()`, sets
/// `dword_8244D4=1`, calls `sub_4FB9C0()` and returns `sub_516AD0()`'s EAX.
pub fn sub_4f15a0_upgrade(
    state: &mut Sub4f15a0State,
    mut call_4f2e40: impl FnMut(),
    mut call_4fb9c0: impl FnMut(),
    mut call_516ad0: impl FnMut() -> u32,
) -> u32 {
    state.dword_826518 = 3;
    state.dword_82651c = 2;
    state.dword_7c4d40 = 1;
    state.dword_7c4bec = 4;
    state.dword_823e00 = 0;
    state.byte_826544 = 1;
    state.words_82656a[1] = 0;
    for word in state.words_82656a.iter_mut().skip(2) {
        *word = 0xFFFF;
    }
    call_4f2e40();
    state.dword_8244d4 = 1;
    call_4fb9c0();
    call_516ad0()
}

// ---------------------------------------------------------------------------
// 0x00573D80 -- critical section acquisition and window show
// ---------------------------------------------------------------------------

/// `sub_573D80`: `sub_5467E0(EAX=0) != 0` calls `sub_573D50` and returns 0.
/// Otherwise a null `dword_5C3A24` returns 0; a non-null one is entered with
/// `EnterCriticalSection`, `ShowWindow(hWnd, 6)` runs when hWnd is non-null,
/// and the critical-section pointer is returned.
pub fn sub_573d80_upgrade(
    probe_5467e0: u32,
    crit_5c3a24: u32,
    hwnd: u32,
    mut on_573d50: impl FnMut(u32),
    mut enter_critical_section: impl FnMut(u32),
    mut show_window: impl FnMut(u32, i32),
) -> u32 {
    if probe_5467e0 != 0 {
        on_573d50(probe_5467e0);
        return 0;
    }
    if crit_5c3a24 == 0 {
        return 0;
    }
    enter_critical_section(crit_5c3a24);
    if hwnd != 0 {
        show_window(hwnd, 6);
    }
    crit_5c3a24
}

// ---------------------------------------------------------------------------
// 0x004EC8E0 -- mouse.fsh path, load, render hook and release
// ---------------------------------------------------------------------------

pub const SUB_4EC8E0_PREFIX_INDEX: u32 = 0xB;
pub const SUB_4EC8E0_PATH_FORMAT: &str = "%smouse.fsh";
pub const SUB_4EC8E0_LOAD_EDX: u32 = 0x10;
pub const SUB_4EC8E0_PATH_ADDR: u32 = 0x0082_1B40;

/// `sub_4EC8E0`: with a zero `dword_821C4C`, `sub_4FC9D0(EAX=0xB)` supplies
/// a string pointer, `sprintf_(&unk_821B40, "%smouse.fsh", prefix)` builds
/// the path, and `sub_548540(EAX=&unk_821B40, EDX=0x10)` supplies the new
/// handle.  Always then `sub_5382E0(EAX=handle)`,
/// `sub_545B30(EAX=handle, ECX=0)`, clear 0x821C4C, 0x8ADBF4 and 0x8ADBF8,
/// and return the last call's EAX.
pub fn sub_4ec8e0_upgrade(
    handle_821c4c: &mut u32,
    path_buffer: &mut String,
    mut prefix_lookup: impl FnMut(u32) -> String,
    mut load_548540: impl FnMut(&str, u32) -> u32,
    mut on_5382e0: impl FnMut(u32),
    mut release_545b30: impl FnMut(u32, u32) -> u32,
    dword_8adbf4: &mut u32,
    dword_8adbf8: &mut u32,
) -> u32 {
    if *handle_821c4c == 0 {
        let prefix = prefix_lookup(SUB_4EC8E0_PREFIX_INDEX);
        *path_buffer = format!("{prefix}mouse.fsh");
        *handle_821c4c = load_548540(path_buffer.as_str(), SUB_4EC8E0_LOAD_EDX);
    }
    on_5382e0(*handle_821c4c);
    let result = release_545b30(*handle_821c4c, 0);
    *handle_821c4c = 0;
    *dword_8adbf4 = 0;
    *dword_8adbf8 = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x004F3000 -- Winsock availability probe
// ---------------------------------------------------------------------------

/// `sub_4F3000`: `GetSystemMetrics(63)` with low bit set returns 1.
/// Otherwise `WSAStartup(0x101, &WSAData)`; only success proceeds to
/// `socket(2, 1, 0)`.  A socket other than -1 is closed, WSACleanup runs and
/// the result is 1; a -1 socket runs WSACleanup and returns 0.  A failed
/// WSAStartup returns 0 without WSACleanup.
pub fn sub_4f3000_upgrade(
    mut get_system_metrics: impl FnMut(u32) -> i32,
    mut wsa_startup: impl FnMut(u32) -> i32,
    mut socket: impl FnMut(u32, u32, u32) -> i32,
    mut close_socket: impl FnMut(i32),
    mut wsa_cleanup: impl FnMut(),
) -> u32 {
    if (get_system_metrics(63) & 1) != 0 {
        return 1;
    }
    if wsa_startup(0x101) != 0 {
        return 0;
    }
    let s = socket(2, 1, 0);
    if s != -1 {
        close_socket(s);
        wsa_cleanup();
        1
    } else {
        wsa_cleanup();
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005388D0 -- reset the 150-record device table
// ---------------------------------------------------------------------------

pub const SUB_5388D0_TABLE_ADDR: u32 = 0x008A_CED2;
pub const SUB_5388D0_BYTE_TABLE_ADDR: u32 = 0x008A_CED8;
pub const SUB_5388D0_STRIDE: u32 = 20;
pub const SUB_5388D0_HIWORD_OFFSET: u32 = 2;
pub const SUB_5388D0_COUNT: usize = 150;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5388d0State {
    pub hiwords: [u16; 150],
    pub bytes: [u8; 150],
    pub dword_8ada80: u32,
    pub dword_8acec4: u32,
}

impl Default for Sub5388d0State {
    fn default() -> Self {
        Self {
            hiwords: [0; 150],
            bytes: [0; 150],
            dword_8ada80: 0,
            dword_8acec4: 0,
        }
    }
}

/// `sub_5388D0`: `sub_4694D0()`, `sub_534470()`, `sub_49D9F0(EDX=0)`, then
/// for i=0..149 writes word 0xFFFF at `0x8ACED2 + 20*i + 2`, sets
/// `dword_8ADA80=1` and `dword_8ACEC4=0`, and for j=0..149 clears byte
/// `0x8ACED8 + 20*j`.  Ends with `sub_469170(EAX=2, EDX=0)` whose EAX is
/// the function result.
pub fn sub_5388d0_upgrade(
    state: &mut Sub5388d0State,
    mut on_4694d0: impl FnMut(),
    mut on_534470: impl FnMut(),
    mut on_49d9f0: impl FnMut(u32),
    mut on_469170: impl FnMut(u32, u32) -> u32,
) -> u32 {
    on_4694d0();
    on_534470();
    on_49d9f0(0);
    for word in state.hiwords.iter_mut() {
        *word = 0xFFFF;
    }
    state.dword_8ada80 = 1;
    state.dword_8acec4 = 0;
    for byte in state.bytes.iter_mut() {
        *byte = 0;
    }
    on_469170(2, 0)
}

// ---------------------------------------------------------------------------
// 0x0055A9A0 -- THRASH_DRIVERNAME lookup and override application
// ---------------------------------------------------------------------------

pub const SUB_55A9A0_ENV_NAME: &str = "THRASH_DRIVERNAME";

/// `sub_55A9A0`: a leading `!` selects `a1+1` and skips `getenv_`.  Otherwise
/// `getenv_` is called with `EAX = &"THRASH_DRIVERNAME"` (NOT with the
/// incoming EDX); a non-null result replaces EDX, a null result leaves the
/// incoming EDX fallback in place.  If `dword_5C3D1C == 0` set it to 1;
/// if `dword_5C3D18 != 0` call `sub_55A960()`; finally
/// `sub_55A580(EAX = chosen pointer)` gives the return value.
pub fn sub_55a9a0_upgrade(
    raw: &str,
    register_fallback: Option<&str>,
    env_lookup: impl FnOnce(&str) -> Option<String>,
    dword_5c3d1c: &mut u32,
    dword_5c3d18: &mut u32,
    mut reset_hook_55a960: impl FnMut(),
    apply_55a580: impl FnOnce(Option<&str>) -> u32,
) -> u32 {
    let env_value: Option<String>;
    let chosen = if raw.starts_with('!') {
        env_value = None;
        Some(&raw[1..])
    } else {
        env_value = env_lookup(SUB_55A9A0_ENV_NAME);
        env_value.as_deref().or(register_fallback)
    };
    if *dword_5c3d1c == 0 {
        *dword_5c3d1c = 1;
    }
    if *dword_5c3d18 != 0 {
        reset_hook_55a960();
    }
    apply_55a580(chosen)
}

// ---------------------------------------------------------------------------
// 0x00564590 -- timer callback / signal branch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub564590State {
    pub dword_5c6210: u32,
    pub dword_5c6208: u32,
    pub has_callback_9f0348: bool,
    pub crit_5c3a24: u32,
}

/// `sub_564590` (void): `sub_5467E0(EAX=0)` decides whether the critical
/// section is taken (non-zero result means no enter/leave).  If
/// `dword_5C6210 == 0`, `sub_5469B0()` creates the event handle.  A non-null
/// `dword_9F0348` callback path clears `dword_5C6208`, calls the callback
/// with `EAX = incoming EAX` (saved in EBX at entry), and leaves the critical
/// section; the alternate path sets `dword_5C6208=1` and calls
/// `sub_5469D0(EAX=0, EDX=dword_5C6210)` (which is `SetEvent(EDX)`).
pub fn sub_564590_upgrade(
    arg_eax: u32,
    state: &mut Sub564590State,
    mut thread_probe: impl FnMut(u32) -> u32,
    mut create_event: impl FnMut() -> u32,
    mut enter_cs: impl FnMut(u32),
    mut leave_cs: impl FnMut(u32),
    mut callback: impl FnMut(u32) -> u32,
    mut set_event: impl FnMut(u32) -> u32,
) {
    let use_cs = thread_probe(0) == 0;
    if state.dword_5c6210 == 0 {
        state.dword_5c6210 = create_event();
    }
    if state.has_callback_9f0348 {
        if use_cs {
            enter_cs(state.crit_5c3a24);
        }
        state.dword_5c6208 = 0;
        let _ = callback(arg_eax);
        if use_cs {
            leave_cs(state.crit_5c3a24);
        }
    } else {
        state.dword_5c6208 = 1;
        let _ = set_event(state.dword_5c6210);
    }
}

// ---------------------------------------------------------------------------
// 0x00538170 -- catch-up loop and pending message 46
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub538170State {
    pub dword_8aa5bc: u32,
    pub dword_7274f4: u32,
}

/// `sub_538170`: call dword_9E7FF0 then dword_9E7FE0, read
/// `dword_9E6D54`, and while `dword_8AA5BC + 2 > current` (signed compare)
/// re-read current and call `sub_526460()`.  Store the final current in
/// `dword_8AA5BC`; if `dword_7274F4 & 0x7FFFFFFF != 0`, call
/// `dword_9E800C(0x2E, dword_7274F4)` and clear the pending dword.  The return
/// is the last call's EAX, otherwise the stored current.
pub fn sub_538170_upgrade(
    state: &mut Sub538170State,
    mut poll_9e7ff0: impl FnMut(),
    mut poll_9e7fe0: impl FnMut(),
    mut now_9e6d54: impl FnMut() -> u32,
    mut catch_up_526460: impl FnMut(),
    mut send_9e800c: impl FnMut(u32, u32) -> u32,
) -> u32 {
    poll_9e7ff0();
    poll_9e7fe0();
    let mut current = now_9e6d54();
    while (state.dword_8aa5bc.wrapping_add(2) as i32) > (current as i32) {
        current = now_9e6d54();
        catch_up_526460();
    }
    state.dword_8aa5bc = current;
    if state.dword_7274f4 & 0x7fff_ffff != 0 {
        let pending = state.dword_7274f4;
        let result = send_9e800c(0x2E, pending);
        state.dword_7274f4 = 0;
        result
    } else {
        current
    }
}

// ---------------------------------------------------------------------------
// 0x0054A5F0 -- 32-record scan under the driver lock
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub54a5f0Record {
    pub value: i32,
    pub kind: u8,
    pub high_byte: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub54a5f0State {
    pub enabled: bool,
    pub byte_9ef371: u8,
}

/// `sub_54A5F0`: a zero `byte_9EF370` returns -10.  Otherwise
/// `sub_54B904()`, store the low byte of `a1` into `byte_9EF371`, and for
/// 32 records (stride 100 bytes at 0x9EF3B8) where byte +12 == 1 and the
/// signed dword at +0 is >= 0, call `sub_566670(EAX=i)` then
/// `sub_566710(EAX=i, EDX=(*(i32*)(record+0x2A)) >> 24)`.  Ends with
/// `sub_54B91C()` and returns 0.
pub fn sub_54a5f0_upgrade(
    a1: u32,
    state: &mut Sub54a5f0State,
    records: &[Sub54a5f0Record; 32],
    mut lock_54b904: impl FnMut(),
    mut unlock_54b91c: impl FnMut(),
    mut call_566670: impl FnMut(u32),
    mut call_566710: impl FnMut(u32, u32),
) -> i32 {
    if !state.enabled {
        return -10;
    }
    lock_54b904();
    state.byte_9ef371 = a1 as u8;
    for (i, record) in records.iter().enumerate() {
        if record.kind == 1 && record.value >= 0 {
            call_566670(i as u32);
            let edx = (record.high_byte as i8 as i32) as u32;
            call_566710(i as u32, edx);
        }
    }
    unlock_54b91c();
    0
}

// ---------------------------------------------------------------------------
// 0x004F2790 -- save/restore dword_5C3998 and initialise transport state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4f2790State {
    pub dword_5c3998: u32,
    pub dword_824440: u32,
    pub dword_823dfc: u32,
    pub dword_82651c: u32,
    pub dword_823e04: u32,
}

/// `sub_4F2790`: save `dword_5C3998`, set it to 16, create the
/// `dword_824440` critical section via `sub_555490()` when null.  When
/// `dword_823DFC == 0`: `dword_82651C=1`, `sub_557D80(EAX="IPX")`,
/// `sub_559750(EAX="TCP gather")`; on a non-zero result set
/// `dword_823E04=EDX` (EDX survives both callees as 1), then
/// `sub_4F25A0(EAX=0x2580, EDX=100, EBX=8)`.  Restore and return the saved
/// `dword_5C3998`.
pub fn sub_4f2790_upgrade(
    state: &mut Sub4f2790State,
    mut create_crit_555490: impl FnMut() -> u32,
    mut call_557d80: impl FnMut(&str),
    mut call_559750: impl FnMut(&str) -> u32,
    mut call_4f25a0: impl FnMut(u32, u32, u32),
) -> u32 {
    let saved = state.dword_5c3998;
    state.dword_5c3998 = 0x10;
    if state.dword_824440 == 0 {
        state.dword_824440 = create_crit_555490();
    }
    if state.dword_823dfc == 0 {
        state.dword_82651c = 1;
        call_557d80("IPX");
        if call_559750("TCP gather") != 0 {
            state.dword_823e04 = 1;
        }
        call_4f25a0(0x2580, 100, 8);
    }
    state.dword_5c3998 = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x005646C0 -- polling loop while the event handle and flag are both zero
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub5646c0State {
    pub dword_5c6210: u32,
    pub dword_5c6208: u32,
}

/// `sub_5646C0`: `probe = sub_5467E0(EAX=0)`.  If non-zero, loop while
/// `dword_5C6210 != 0 && dword_5C6208 == 0`: capture EBX=`dword_5C6208`,
/// call `sub_546790(EAX=1)`, then `sub_54A790(EAX=EBX)`; the last poll EAX
/// (or the probe EAX when no iteration happened) is returned.  If the probe
/// is zero and `dword_5C6210 != 0`, return `sub_546A20(EAX=dword_5C6210)`;
/// otherwise return 0.
pub fn sub_5646c0_upgrade(
    state: &mut Sub5646c0State,
    mut probe_5467e0: impl FnMut(u32) -> u32,
    mut sleep_546790: impl FnMut(u32),
    mut poll_54a790: impl FnMut(u32, &mut Sub5646c0State) -> u32,
    mut release_546a20: impl FnMut(u32) -> u32,
) -> u32 {
    let probe = probe_5467e0(0);
    if probe != 0 {
        let mut eax = probe;
        while state.dword_5c6210 != 0 && state.dword_5c6208 == 0 {
            let arg = state.dword_5c6208;
            sleep_546790(1);
            eax = poll_54a790(arg, state);
        }
        return eax;
    }
    if state.dword_5c6210 != 0 {
        return release_546a20(state.dword_5c6210);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade17_sub_4f3490_zeros_module_region_after_free_library() {
        let mut region = [0u8; 36];
        region[..4].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        region[35] = 0xA5;
        let seen = RefCell::new(Vec::<u32>::new());
        let ret = sub_4f3490_upgrade(
            0xDEAD_BEEF,
            &mut region,
            |handle| seen.borrow_mut().push(handle),
            |addr, size| {
                assert_eq!(addr, SUB_4F3490_MODULE_ADDR);
                assert_eq!(size, 36);
                seen.borrow_mut().push(0x1111_0000);
                0x5555_AAAA
            },
        );
        assert_eq!(seen.into_inner(), vec![0x1234_5678, 0x1111_0000]);
        assert_eq!(ret, 0x5555_AAAA);
        assert!(region.iter().all(|&b| b == 0));

        let mut empty = [0u8; 36];
        empty[35] = 0x5A;
        let ret = sub_4f3490_upgrade(
            0xDEAD_BEEF,
            &mut empty,
            |_| panic!("FreeLibrary must not run without a handle"),
            |_, _| panic!("zero fill must not run without a handle"),
        );
        assert_eq!(ret, 0xDEAD_BEEF);
        assert_eq!(empty[35], 0x5A);
    }

    #[test]
    fn upgrade17_sub_4e0550_scans_fourteen_names_and_passes_all_registers() {
        assert_eq!(SUB_4E0550_NAMES.len(), 14);
        assert_eq!(SUB_4E0550_NAMES[0], "Microsoft SideWinder game pad");
        assert_eq!(SUB_4E0550_NAMES[5], "Gravis GrIP");
        assert_eq!(SUB_4E0550_NAMES[13], "Saitek Cyborg 3D Digital Stick");
        assert_eq!(SUB_4E0550_HANDLER_ADDRS[5], 0x004E_0890);
        assert_eq!(SUB_4E0550_HANDLER_ADDRS[13], 0x004E_1250);

        let calls = RefCell::new(Vec::<u32>::new());
        let invoked = RefCell::new(Vec::<(usize, Upgrade17Regs)>::new());
        let ret = sub_4e0550_upgrade(
            0x1111_0000,
            2,
            0xBEEF,
            |haystack, index| {
                assert_eq!(
                    haystack,
                    SUB_4E0550_DEVICE_BASE + SUB_4E0550_DEVICE_STRIDE * 2
                );
                calls.borrow_mut().push(index as u32);
                index == 5
            },
            |index, regs| invoked.borrow_mut().push((index, regs)),
        );
        assert_eq!(ret, 1);
        assert_eq!(*calls.borrow(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(
            invoked.into_inner(),
            vec![(
                5,
                Upgrade17Regs {
                    eax: 0x1111_0000,
                    edx: 2,
                    ecx: 5,
                    ebx: 0xBEEF,
                }
            )]
        );

        let ret = sub_4e0550_upgrade(
            0x1111_0000,
            0,
            0,
            |_, _| false,
            |_, _| panic!("no handler on a miss"),
        );
        assert_eq!(ret, 0);
        let ret = sub_4e0550_upgrade(
            0x1111_0000,
            0,
            0,
            |_, _| true,
            |index, _| assert_eq!(index, 0),
        );
        assert_eq!(ret, 1);
    }

    #[test]
    fn upgrade17_sub_4d1910_teardown_zeros_262176_byte_block_and_clears_flag() {
        let mut state = Sub4d1910State {
            dword_7cbad0: 0x1234,
            dword_7cbacc: 0x5678,
        };
        let seen = RefCell::new(Vec::<u32>::new());
        let ret = sub_4d1910_upgrade(
            &mut state,
            0xABCD,
            |v| {
                assert_eq!(v, 0x1234);
                seen.borrow_mut().push(0xE50);
            },
            |addr, size| {
                assert_eq!(addr, SUB_4D1910_BLOCK_ADDR);
                assert_eq!(size, 262176);
                seen.borrow_mut().push(0xC8C);
                0x7777
            },
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(*seen.borrow(), vec![0xE50, 0xC8C]);
        assert_eq!(state.dword_7cbad0, 0);
        assert_eq!(state.dword_7cbacc, 0);

        for (d0, dacc) in [(0u32, 1u32), (1, 0), (0, 0)] {
            let mut state = Sub4d1910State {
                dword_7cbad0: d0,
                dword_7cbacc: dacc,
            };
            let ret = sub_4d1910_upgrade(
                &mut state,
                0x1234_5678,
                |_| panic!("gated teardown must not run"),
                |_, _| panic!("gated zero fill must not run"),
            );
            assert_eq!(ret, 0x1234_5678);
            assert_eq!(state.dword_7cbad0, d0);
            assert_eq!(state.dword_7cbacc, dacc);
        }
    }

    #[test]
    fn upgrade17_sub_4f16d0_pins_helper_args_and_writes_edx_result_0x70() {
        let mut state = Sub4f16d0State::default();
        let args = RefCell::new(Vec::<u32>::new());
        let ret = sub_4f16d0_upgrade(
            0x9999,
            0x2222,
            &mut state,
            |eax, edx, ecx| {
                assert_eq!((eax, edx, ecx), (1, SUB_4F16D0_MASK_ARG, 0x2222));
                args.borrow_mut().push(eax);
            },
            || 7,
        );
        assert_eq!(ret, 1);
        assert_eq!(*args.borrow(), vec![1]);
        assert_eq!(state.dword_8244d8, 0x70);
        assert_eq!(state.dword_8244d8, SUB_4FB790_RETURN_EDX);
        assert_eq!(state.word_82650c, 1);
        assert_eq!(state.hiword_826566, 1);
        assert_eq!(state.loword_82656a, 0);

        let mut state = Sub4f16d0State::default();
        let ret = sub_4f16d0_upgrade(0, 0, &mut state, |_, _, _| {}, || 0);
        assert_eq!(ret, 0);
        assert_eq!(state.dword_8244d8, 0x70);
        // A negative reset result is still non-zero and collapses to 1.
        let ret = sub_4f16d0_upgrade(0, 0, &mut state, |_, _, _| {}, || 0xFFFF_FFFF);
        assert_eq!(ret, 1);
    }

    #[test]
    fn upgrade17_sub_4f3640_dots_three_vectors_against_the_axis_at_b0() {
        let mut bytes = vec![0u8; 0x100];
        let write_vec = |bytes: &mut [u8], off: usize, v: [f32; 3]| {
            for i in 0..3 {
                write_f32_le(bytes, off + 4 * i, v[i]);
            }
        };
        write_vec(&mut bytes, 0x34, [1.0, 2.0, 3.0]);
        write_vec(&mut bytes, 0x40, [2.0, 0.0, 0.0]);
        write_vec(&mut bytes, 0x4C, [0.0, 0.0, 1.0]);
        write_vec(&mut bytes, 0xB0, [4.0, 5.0, 6.0]);
        let ret = sub_4f3640_upgrade(0x1000, &mut bytes);
        assert_eq!(ret, 0x1000);
        assert_eq!(read_f32_le(&bytes, 0x7C), 32.0);
        assert_eq!(read_f32_le(&bytes, 0x80), 8.0);
        assert_eq!(read_f32_le(&bytes, 0x84), 6.0);
        assert_eq!(read_f32_le(&bytes, 0x30), 0.0);
        assert_eq!(read_f32_le(&bytes, 0xB0), 4.0);
        assert_eq!(read_vec3_le(&bytes, 0x34), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn upgrade17_sub_4ec690_halves_signed_length_and_returns_callback_value() {
        for &(len, half) in &[
            (10i32, 5u32),
            (-5, (-2i32) as u32),
            (1, 0),
            (i32::MIN, (-1_073_741_824i32) as u32),
        ] {
            let mut length = len;
            let mut sync_args = (0u32, 0u32);
            let mut callback_args = (0u32, 0u32, 0u32);
            let ret = sub_4ec690_upgrade(
                0x1000,
                &mut length,
                |a, b| sync_args = (a, b),
                |h, p, q| {
                    callback_args = (h, p, q);
                    0x1234_0000u32.wrapping_add(h)
                },
            );
            assert_eq!(sync_args, (1, 0));
            assert_eq!(callback_args, (half, 0x1004, 0x9004));
            assert_eq!(ret, 0x1234_0000u32.wrapping_add(half));
            assert_eq!(length, 0);
        }
        let mut length = 0i32;
        let ret = sub_4ec690_upgrade(
            0x1000,
            &mut length,
            |_, _| panic!("no sync on zero length"),
            |_, _, _| panic!("no callback on zero length"),
        );
        assert_eq!(ret, 0x1000);
        assert_eq!(length, 0);
    }

    #[test]
    fn upgrade17_sub_4ef280_magic_template_size_and_three_stage_calls() {
        let template: Vec<u32> = {
            let mut t = vec![0u32; SUB_4EF280_TEMPLATE_WORDS];
            t[0] = SUB_4EF280_MAGIC;
            t[1] = 0x55;
            t[2] = 3;
            t[3] = 5;
            t
        };
        let mut header = vec![0u32; SUB_4EF280_TEMPLATE_WORDS];
        header[0] = 0;
        header[1] = 0xAAAA;
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_4ef280_upgrade(
            0x1000,
            &mut header,
            &template,
            || log.borrow_mut().push("040"),
            |a| {
                assert_eq!(a, 0x1000);
                log.borrow_mut().push("080");
            },
            |name, size, flags| {
                assert_eq!(name, SUB_4EF280_NAME_PTR);
                assert_eq!(size, 416);
                assert_eq!(flags, 0);
                log.borrow_mut().push("alloc");
                0x7777
            },
            |a| {
                assert_eq!(a, 0x1000);
                log.borrow_mut().push("ee40");
            },
        );
        assert_eq!(ret, 0x1000);
        assert_eq!(*log.borrow(), vec!["040", "080", "alloc", "ee40"]);
        assert_eq!(header[0], SUB_4EF280_MAGIC);
        assert_eq!(header[1], 0x7777);
        assert_eq!(header[2], 3);
        assert_eq!(header[3], 5);
        assert_eq!(header[4], template[4]);
        assert_eq!(
            header[SUB_4EF280_TEMPLATE_WORDS - 1],
            template[SUB_4EF280_TEMPLATE_WORDS - 1]
        );

        let mut header = vec![0u32; SUB_4EF280_TEMPLATE_WORDS];
        header[0] = SUB_4EF280_MAGIC;
        header[2] = 1;
        header[3] = 2;
        let ret = sub_4ef280_upgrade(
            0x2000,
            &mut header,
            &[],
            || panic!("template copy must be skipped on magic match"),
            |a| assert_eq!(a, 0x2000),
            |name, size, flags| {
                assert_eq!((name, size, flags), (SUB_4EF280_NAME_PTR, 140, 0));
                0x88
            },
            |a| assert_eq!(a, 0x2000),
        );
        assert_eq!(ret, 0x2000);
        assert_eq!(header[1], 0x88);
        assert_eq!(header[2], 1);
        assert_eq!(header[3], 2);
    }

    #[test]
    fn upgrade17_sub_4efea0_branch_arguments_and_qword_replacement() {
        let mut a2 = [0x1111_1111u32, 0x2222_2222u32];
        let ret = sub_4efea0_upgrade(
            0x9000,
            &mut a2,
            -2.5,
            true,
            0x1122_3344_5566_7788,
            |eax, first, second| {
                assert_eq!((eax, first, second), (0x9000, 0x1111_1111, 0x2222_2222));
                70
            },
            |_, _, _| panic!("scaled branch must not run"),
        );
        assert_eq!(ret, 70);
        assert_eq!(a2, [0x5566_7788, 0x1122_3344]);

        let mut a2 = [0x1111_1111u32, 0x2222_2222u32];
        let ret = sub_4efea0_upgrade(
            0x9000,
            &mut a2,
            -2.5,
            false,
            0x0011_2233_4455_6677,
            |_, _, _| panic!("direct branch must not run"),
            |first, second, scale| {
                assert_eq!((first, second), (0x1111_1111, 0x2222_2222));
                assert_eq!(scale.to_bits(), (-2.5f32).to_bits());
                71
            },
        );
        assert_eq!(ret, 71);
        assert_eq!(a2, [0x4455_6677, 0x0011_2233]);
    }

    #[test]
    fn upgrade17_sub_4f1ef0_backend_register_contract_and_20_byte_copy() {
        let record: [u8; 20] = core::array::from_fn(|i| i as u8);
        let mut dst = [0u8; 20];
        let mut regs_seen = None;
        let ret = sub_4f1ef0_upgrade(
            2,
            0x1234,
            0x5678,
            true,
            &record,
            &mut dst,
            |regs| {
                regs_seen = Some(regs);
                1
            },
            |_| panic!("no failure report on success"),
        );
        assert!(ret);
        assert_eq!(dst, record);
        assert_eq!(
            regs_seen,
            Some(Upgrade17Regs {
                eax: 0x5678,
                edx: 0x1234,
                ecx: SUB_4F1EF0_RECORD_ADDR,
                ebx: 0x406,
            })
        );
        assert_eq!(SUB_4F1EF0_BACKEND_DATA_SLOT, SUB_4F1EF0_STATE_ADDR + 0x10);
        assert_eq!(SUB_4F1EF0_STATE_ADDR + 0x0C, 0x0082_3D54);

        for &(state, key) in &[(1u32, 1u32), (2, 0)] {
            let mut dst = [0u8; 20];
            let ret = sub_4f1ef0_upgrade(
                state,
                key,
                0,
                true,
                &record,
                &mut dst,
                |_| panic!("guarded backend must not run"),
                |_| panic!("guarded failure must not run"),
            );
            assert!(!ret);
            assert_eq!(dst, [0u8; 20]);
        }

        let mut dst = [9u8; 20];
        let reports = RefCell::new(Vec::<u32>::new());
        let ret = sub_4f1ef0_upgrade(
            2,
            0x1234,
            0x5678,
            true,
            &record,
            &mut dst,
            |_| 0,
            |code| reports.borrow_mut().push(code),
        );
        assert!(!ret);
        assert_eq!(*reports.borrow(), vec![SUB_4F1EF0_FAIL_CODE]);
        assert_eq!(dst, [9u8; 20]);

        let ret = sub_4f1ef0_upgrade(
            2,
            0x1234,
            0x5678,
            false,
            &record,
            &mut dst,
            |_| panic!("absent backend callback must not run"),
            |code| reports.borrow_mut().push(code),
        );
        assert!(!ret);
        assert_eq!(*reports.borrow(), vec![0x2F9, 0x2F9]);
    }

    #[test]
    fn upgrade17_sub_529f00_three_stage_update_and_early_state_2() {
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_529f00_upgrade(
            0x1000,
            0,
            0x4321,
            1.5,
            |child| {
                assert_eq!(child, 0x4321);
                log.borrow_mut().push("e60");
            },
            |a, b, out| {
                assert_eq!(a, 0x1000);
                assert_eq!(b, 0x1044);
                *out = 99;
                log.borrow_mut().push("580");
            },
            |value, scale| {
                assert_eq!(value, 99);
                assert_eq!(scale, 1.5);
                log.borrow_mut().push("340");
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(*log.borrow(), vec!["e60", "580", "340"]);

        let ret = sub_529f00_upgrade(
            0x1000,
            2,
            0,
            0.0,
            |_| panic!("state 2 skips 529E60"),
            |_, _, _| panic!("state 2 skips 529580"),
            |_, _| panic!("state 2 skips 523340"),
        );
        assert_eq!(ret, 0x1000);
    }

    #[test]
    fn upgrade17_sub_5194f0_callback_loop_pins_eax_arg_and_edx_entry() {
        let mut words = vec![0u32; 13];
        words[1] = 3;
        words[3] = 0xAAAA;
        words[4] = 0x1111;
        words[7] = 0;
        words[11] = 0xBBBB;
        words[12] = 0x2222;
        let seen = RefCell::new(Vec::<Upgrade17Regs>::new());
        let ret = sub_5194f0_upgrade(0x2000, &words, 0xCC, 0xDD, |regs| {
            seen.borrow_mut().push(regs)
        });
        assert_eq!(ret, 3);
        assert_eq!(
            *seen.borrow(),
            vec![
                Upgrade17Regs {
                    eax: 0x1111,
                    edx: 0x2000,
                    ecx: 0xCC,
                    ebx: 0xDD,
                },
                Upgrade17Regs {
                    eax: 0x2222,
                    edx: 0x2020,
                    ecx: 0xCC,
                    ebx: 0xDD,
                },
            ]
        );

        let mut words = vec![0u32; 5];
        words[1] = u32::MAX;
        words[3] = 1;
        let ret = sub_5194f0_upgrade(0x2000, &words, 0, 0, |_| {
            panic!("negative count skips the loop")
        });
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade17_sub_54909c_installs_hook_reads_hwnd_and_sets_high_bit() {
        let mut installed = 0u32;
        let probe_calls = Cell::new(0u32);
        let ret = sub_54909c_upgrade(
            &mut installed,
            || {
                probe_calls.set(probe_calls.get() + 1);
                0
            },
            0xABCD,
            |hwnd| {
                assert_eq!(hwnd, 0xABCD);
                5
            },
        );
        assert_eq!(installed, SUB_54909C_DEFAULT_HOOK);
        assert_eq!(ret, 0x0001_0005);
        assert_eq!(probe_calls.get(), 1);

        let mut installed = 0x42u32;
        let ret = sub_54909c_upgrade(&mut installed, || 0, 0, |_| -3);
        assert_eq!(installed, 0x42);
        assert_eq!(ret, -3);

        let ret = sub_54909c_upgrade(&mut installed, || 0, 0, |_| 0);
        assert_eq!(ret, 0);

        let ret = sub_54909c_upgrade(
            &mut installed,
            || -1,
            0,
            |_| panic!("negative probe must skip the lookup"),
        );
        assert_eq!(ret, -1);
        assert_eq!(installed, 0x42);
    }

    #[test]
    fn upgrade17_sub_57e970_recursive_symbol_expansion_and_cursor_advance() {
        let mut mark = [0u8; 256];
        let mut first = [0u8; 256];
        let mut second = [0u8; 256];
        mark[0x42] = 1;
        mark[0x43] = 1;
        first[0x42] = 0x41;
        second[0x42] = 0x41;
        first[0x43] = 0x42;
        second[0x43] = 0x41;
        let first_table = first;
        let second_table = second;

        let mut out = Vec::new();
        assert_eq!(
            sub_57e970_upgrade(0x41, &mark, &first_table, &second_table, &mut out),
            0x41
        );
        assert_eq!(out, vec![0x41]);

        out.clear();
        assert_eq!(
            sub_57e970_upgrade(0x42, &mark, &first_table, &second_table, &mut out),
            0x41
        );
        assert_eq!(out, vec![0x41, 0x41]);

        out.clear();
        assert_eq!(
            sub_57e970_upgrade(0x43, &mark, &first_table, &second_table, &mut out),
            0x41
        );
        assert_eq!(out, vec![0x41, 0x41, 0x41]);

        out.clear();
        assert_eq!(
            sub_57e970_upgrade(0x5A, &mark, &first_table, &second_table, &mut out),
            0x5A
        );
        assert_eq!(out, vec![0x5A]);

        out.clear();
        assert_eq!(
            sub_57e970_upgrade(0x1_0041, &mark, &first_table, &second_table, &mut out),
            0x1_0041
        );
        assert_eq!(out, vec![0x41]);
    }

    #[test]
    fn upgrade17_sub_518750_timer_release_and_object_callback_registers() {
        let mut state = Sub518750State {
            dword_8535ec: 5,
            dword_853694: 1,
            dword_853638: 1,
        };
        let ret = sub_518750_upgrade(
            0x1000,
            &mut state,
            |timer| {
                assert_eq!(timer, 5);
                0x77
            },
            Some(|eax, edx, ecx| {
                assert_eq!((eax, edx, ecx), (0x77, 0, 0x1000));
                0x99
            }),
        );
        assert_eq!(ret, 0x99);
        assert_eq!(state.dword_8535ec, -20);
        assert_eq!(state.dword_853694, 0);
        assert_eq!(state.dword_853638, 0);

        let mut state = Sub518750State {
            dword_8535ec: 0,
            dword_853694: 1,
            dword_853638: 1,
        };
        let ret = sub_518750_upgrade(
            0x1000,
            &mut state,
            |_| panic!("non-positive timer skips the release callback"),
            None::<fn(u32, u32, u32) -> u32>,
        );
        assert_eq!(ret, 0);
        assert_eq!(state.dword_8535ec, 0);
        assert_eq!(state.dword_853694, 0);
        assert_eq!(state.dword_853638, 0);

        let mut state = Sub518750State {
            dword_8535ec: -1,
            dword_853694: 1,
            dword_853638: 1,
        };
        let ret = sub_518750_upgrade(
            0x2000,
            &mut state,
            |_| panic!("negative timer skips the release callback"),
            Some(|eax, edx, ecx| {
                assert_eq!((eax, edx, ecx), (0, 0, 0x2000));
                5
            }),
        );
        assert_eq!(ret, 5);
        assert_eq!(state.dword_8535ec, -1);
    }

    #[test]
    fn upgrade17_sub_4f15a0_initializes_globals_words_and_call_order() {
        let mut state = Sub4f15a0State {
            words_82656a: [123, 7, 7, 7, 7, 7, 7, 7, 7],
            dword_8244d4: 9,
            ..Default::default()
        };
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_4f15a0_upgrade(
            &mut state,
            || log.borrow_mut().push("4f2e40"),
            || log.borrow_mut().push("4fb9c0"),
            || {
                log.borrow_mut().push("516ad0");
                0x321
            },
        );
        assert_eq!(ret, 0x321);
        assert_eq!(state.dword_826518, 3);
        assert_eq!(state.dword_82651c, 2);
        assert_eq!(state.dword_7c4d40, 1);
        assert_eq!(state.dword_7c4bec, 4);
        assert_eq!(state.dword_823e00, 0);
        assert_eq!(state.byte_826544, 1);
        assert_eq!(
            state.words_82656a,
            [123, 0, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF]
        );
        assert_eq!(state.dword_8244d4, 1);
        assert_eq!(*log.borrow(), vec!["4f2e40", "4fb9c0", "516ad0"]);
    }

    #[test]
    fn upgrade17_sub_573d80_early_hook_critical_section_and_show_window() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_573d80_upgrade(
            7,
            0xAA,
            0xBB,
            |probe| {
                assert_eq!(probe, 7);
                log.borrow_mut().push("573d50".to_string());
            },
            |_| panic!("early hook returns before EnterCriticalSection"),
            |_, _| panic!("early hook returns before ShowWindow"),
        );
        assert_eq!(ret, 0);
        assert_eq!(*log.borrow(), vec!["573d50"]);

        let ret = sub_573d80_upgrade(
            0,
            0,
            0,
            |_| panic!("no early hook"),
            |_| panic!("null critical section skips EnterCriticalSection"),
            |_, _| panic!("null critical section skips ShowWindow"),
        );
        assert_eq!(ret, 0);

        let ret = sub_573d80_upgrade(
            0,
            0xAA,
            0,
            |_| panic!("no early hook"),
            |crit| assert_eq!(crit, 0xAA),
            |_, _| panic!("null hWnd skips ShowWindow"),
        );
        assert_eq!(ret, 0xAA);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_573d80_upgrade(
            0,
            0xAA,
            0xBB,
            |_| panic!("no early hook"),
            |crit| {
                assert_eq!(crit, 0xAA);
                log.borrow_mut().push("enter".to_string());
            },
            |hwnd, cmd| {
                assert_eq!((hwnd, cmd), (0xBB, 6));
                log.borrow_mut().push("show".to_string());
            },
        );
        assert_eq!(ret, 0xAA);
        assert_eq!(*log.borrow(), vec!["enter", "show"]);
    }

    #[test]
    fn upgrade17_sub_4ec8e0_builds_path_loads_then_releases_and_clears() {
        let mut handle = 0u32;
        let mut path = String::new();
        let mut tail4 = 9u32;
        let mut tail8 = 9u32;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4ec8e0_upgrade(
            &mut handle,
            &mut path,
            |index| {
                assert_eq!(index, SUB_4EC8E0_PREFIX_INDEX);
                log.borrow_mut().push("prefix".to_string());
                "DATA\\".to_string()
            },
            |text, flags| {
                assert_eq!(text, "DATA\\mouse.fsh");
                assert_eq!(flags, SUB_4EC8E0_LOAD_EDX);
                log.borrow_mut().push("load".to_string());
                0x1234
            },
            |h| {
                assert_eq!(h, 0x1234);
                log.borrow_mut().push("5382e0".to_string());
            },
            |h, ecx| {
                assert_eq!((h, ecx), (0x1234, 0));
                log.borrow_mut().push("545b30".to_string());
                0x55
            },
            &mut tail4,
            &mut tail8,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(path, "DATA\\mouse.fsh");
        assert_eq!(handle, 0);
        assert_eq!(tail4, 0);
        assert_eq!(tail8, 0);
        assert_eq!(*log.borrow(), vec!["prefix", "load", "5382e0", "545b30"]);

        let mut handle = 0x77u32;
        let mut path = String::from("kept");
        let mut tail4 = 3u32;
        let mut tail8 = 4u32;
        let ret = sub_4ec8e0_upgrade(
            &mut handle,
            &mut path,
            |_| panic!("existing handle skips prefix lookup"),
            |_, _| panic!("existing handle skips load"),
            |h| assert_eq!(h, 0x77),
            |h, ecx| {
                assert_eq!((h, ecx), (0x77, 0));
                0x66
            },
            &mut tail4,
            &mut tail8,
        );
        assert_eq!(ret, 0x66);
        assert_eq!(handle, 0);
        assert_eq!(path, "kept");
        assert_eq!(tail4, 0);
        assert_eq!(tail8, 0);
    }

    #[test]
    fn upgrade17_sub_4f3000_winsock_probe_branch_order() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4f3000_upgrade(
            |n| {
                assert_eq!(n, 63);
                log.borrow_mut().push("metric".to_string());
                1
            },
            |_| panic!("metric hit returns before WSAStartup"),
            |_, _, _| panic!("metric hit returns before socket"),
            |_| panic!("metric hit returns before closesocket"),
            || panic!("metric hit returns before WSACleanup"),
        );
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec!["metric"]);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4f3000_upgrade(
            |n| {
                assert_eq!(n, 63);
                log.borrow_mut().push("metric".to_string());
                2
            },
            |version| {
                assert_eq!(version, 0x101);
                log.borrow_mut().push("startup".to_string());
                1
            },
            |_, _, _| panic!("failed WSAStartup skips socket"),
            |_| panic!("failed WSAStartup skips closesocket"),
            || panic!("failed WSAStartup skips WSACleanup"),
        );
        assert_eq!(ret, 0);
        assert_eq!(*log.borrow(), vec!["metric", "startup"]);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4f3000_upgrade(
            |n| {
                assert_eq!(n, 63);
                0
            },
            |v| {
                assert_eq!(v, 0x101);
                0
            },
            |af, kind, protocol| {
                assert_eq!((af, kind, protocol), (2, 1, 0));
                log.borrow_mut().push("socket".to_string());
                0x44
            },
            |s| {
                assert_eq!(s, 0x44);
                log.borrow_mut().push("close".to_string());
            },
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec!["socket", "close", "cleanup"]);

        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4f3000_upgrade(
            |_| 0,
            |_| 0,
            |_, _, _| {
                log.borrow_mut().push("socket".to_string());
                -1
            },
            |_| panic!("a -1 socket is not closed"),
            || log.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(ret, 0);
        assert_eq!(*log.borrow(), vec!["socket", "cleanup"]);
    }

    #[test]
    fn upgrade17_sub_5388d0_resets_150_records_and_returns_final_call() {
        let mut state = Sub5388d0State {
            hiwords: [7; 150],
            bytes: [9; 150],
            dword_8ada80: 9,
            dword_8acec4: 9,
        };
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_5388d0_upgrade(
            &mut state,
            || log.borrow_mut().push("4694d0"),
            || log.borrow_mut().push("534470"),
            |edx| {
                assert_eq!(edx, 0);
                log.borrow_mut().push("49d9f0");
            },
            |eax, edx| {
                assert_eq!((eax, edx), (2, 0));
                0x33
            },
        );
        assert_eq!(ret, 0x33);
        assert!(state.hiwords.iter().all(|&w| w == 0xFFFF));
        assert!(state.bytes.iter().all(|&b| b == 0));
        assert_eq!(state.dword_8ada80, 1);
        assert_eq!(state.dword_8acec4, 0);
        assert_eq!(*log.borrow(), vec!["4694d0", "534470", "49d9f0"]);
        assert_eq!(
            SUB_5388D0_TABLE_ADDR + SUB_5388D0_STRIDE * 149 + SUB_5388D0_HIWORD_OFFSET,
            0x008A_CED2 + 2980 + 2
        );
        assert_eq!(SUB_5388D0_BYTE_TABLE_ADDR - SUB_5388D0_TABLE_ADDR, 6);
    }

    #[test]
    fn upgrade17_sub_55a9a0_bang_prefix_env_name_and_register_fallback() {
        let mut flag1 = 0u32;
        let mut flag2 = 1u32;
        let env_called = Cell::new(false);
        let reset_calls = Cell::new(0u32);
        let ret = sub_55a9a0_upgrade(
            "!abc",
            Some("fb"),
            |_| {
                env_called.set(true);
                panic!("bang prefix skips getenv");
            },
            &mut flag1,
            &mut flag2,
            || reset_calls.set(reset_calls.get() + 1),
            |value| {
                assert_eq!(value, Some("abc"));
                7
            },
        );
        assert_eq!(ret, 7);
        assert!(env_called.get() == false);
        assert_eq!(flag1, 1);
        assert_eq!(reset_calls.get(), 1);

        let mut flag1 = 4u32;
        let mut flag2 = 0u32;
        let env_name = RefCell::new(String::new());
        let ret = sub_55a9a0_upgrade(
            "plain",
            Some("fb"),
            |name| {
                *env_name.borrow_mut() = name.to_string();
                Some("xyz".to_string())
            },
            &mut flag1,
            &mut flag2,
            || panic!("dword_5C3D18 is zero"),
            |value| {
                assert_eq!(value, Some("xyz"));
                3
            },
        );
        assert_eq!(ret, 3);
        assert_eq!(*env_name.borrow(), SUB_55A9A0_ENV_NAME);
        assert_eq!(flag1, 4);

        let ret = sub_55a9a0_upgrade(
            "plain",
            Some("fb"),
            |name| {
                assert_eq!(name, "THRASH_DRIVERNAME");
                None
            },
            &mut flag1,
            &mut flag2,
            || panic!("dword_5C3D18 is zero"),
            |value| {
                assert_eq!(value, Some("fb"));
                5
            },
        );
        assert_eq!(ret, 5);

        let ret = sub_55a9a0_upgrade(
            "plain",
            None,
            |_| None,
            &mut flag1,
            &mut flag2,
            || panic!("dword_5C3D18 is zero"),
            |value| {
                assert_eq!(value, None);
                6
            },
        );
        assert_eq!(ret, 6);
        assert_eq!(flag1, 4);
    }

    #[test]
    fn upgrade17_sub_564590_callback_and_signal_branches() {
        let log = RefCell::new(Vec::<String>::new());
        let mut state = Sub564590State {
            dword_5c6210: 0,
            dword_5c6208: 7,
            has_callback_9f0348: true,
            crit_5c3a24: 0xAA,
        };
        sub_564590_upgrade(
            0x1234,
            &mut state,
            |arg| {
                assert_eq!(arg, 0);
                log.borrow_mut().push("probe".to_string());
                0
            },
            || {
                log.borrow_mut().push("create".to_string());
                0x777
            },
            |crit| {
                assert_eq!(crit, 0xAA);
                log.borrow_mut().push("enter".to_string());
            },
            |crit| {
                assert_eq!(crit, 0xAA);
                log.borrow_mut().push("leave".to_string());
            },
            |arg| {
                assert_eq!(arg, 0x1234);
                log.borrow_mut().push("callback".to_string());
                0x55
            },
            |_| panic!("callback branch does not signal"),
        );
        assert_eq!(state.dword_5c6210, 0x777);
        assert_eq!(state.dword_5c6208, 0);
        assert_eq!(
            *log.borrow(),
            vec!["probe", "create", "enter", "callback", "leave"]
        );

        let log = RefCell::new(Vec::<String>::new());
        let mut state = Sub564590State {
            dword_5c6210: 0x999,
            dword_5c6208: 7,
            has_callback_9f0348: true,
            crit_5c3a24: 0xAA,
        };
        sub_564590_upgrade(
            0x1111,
            &mut state,
            |_| {
                log.borrow_mut().push("probe".to_string());
                1
            },
            || panic!("existing event handle skips create"),
            |_| panic!("main thread must not enter the critical section"),
            |_| panic!("main thread must not leave the critical section"),
            |arg| {
                assert_eq!(arg, 0x1111);
                log.borrow_mut().push("callback".to_string());
                0
            },
            |_| panic!("callback branch does not signal"),
        );
        assert_eq!(state.dword_5c6210, 0x999);
        assert_eq!(state.dword_5c6208, 0);
        assert_eq!(*log.borrow(), vec!["probe", "callback"]);

        let log = RefCell::new(Vec::<String>::new());
        let mut state = Sub564590State {
            dword_5c6210: 0x888,
            dword_5c6208: 7,
            has_callback_9f0348: false,
            crit_5c3a24: 0xAA,
        };
        sub_564590_upgrade(
            0x2222,
            &mut state,
            |_| {
                log.borrow_mut().push("probe".to_string());
                0
            },
            || panic!("existing event handle skips create"),
            |_| panic!("signal branch does not enter the critical section"),
            |_| panic!("signal branch does not leave the critical section"),
            |_| panic!("signal branch does not run the callback"),
            |handle| {
                assert_eq!(handle, 0x888);
                log.borrow_mut().push("set_event".to_string());
                0
            },
        );
        assert_eq!(state.dword_5c6208, 1);
        assert_eq!(*log.borrow(), vec!["probe", "set_event"]);

        let mut state = Sub564590State {
            dword_5c6210: 0,
            dword_5c6208: 3,
            has_callback_9f0348: false,
            crit_5c3a24: 0,
        };
        sub_564590_upgrade(
            0,
            &mut state,
            |_| 1,
            || 0x86,
            |_| panic!("signal branch does not enter the critical section"),
            |_| panic!("signal branch does not leave the critical section"),
            |_| panic!("signal branch does not run the callback"),
            |handle| {
                assert_eq!(handle, 0x86);
                0
            },
        );
        assert_eq!(state.dword_5c6210, 0x86);
        assert_eq!(state.dword_5c6208, 1);
    }

    #[test]
    fn upgrade17_sub_538170_catch_up_loop_and_pending_mask_clear() {
        let log = RefCell::new(Vec::<&'static str>::new());
        let values = [100u32, 102u32];
        let index = Cell::new(0usize);
        let mut state = Sub538170State {
            dword_8aa5bc: 100,
            dword_7274f4: 0,
        };
        let ret = sub_538170_upgrade(
            &mut state,
            || log.borrow_mut().push("e7ff0"),
            || log.borrow_mut().push("e7fe0"),
            || {
                let v = values[index.get()];
                index.set(index.get() + 1);
                log.borrow_mut().push("now");
                v
            },
            || log.borrow_mut().push("catch"),
            |_, _| panic!("no pending message"),
        );
        assert_eq!(ret, 102);
        assert_eq!(state.dword_8aa5bc, 102);
        assert_eq!(*log.borrow(), vec!["e7ff0", "e7fe0", "now", "now", "catch"]);

        let mut state = Sub538170State {
            dword_8aa5bc: 0,
            dword_7274f4: 0x8000_0001,
        };
        let send_args = Cell::new((0u32, 0u32));
        let ret = sub_538170_upgrade(
            &mut state,
            || {},
            || {},
            || 2,
            || panic!("no catch-up when now already exceeds last+2"),
            |a, b| {
                send_args.set((a, b));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(send_args.get(), (0x2E, 0x8000_0001));
        assert_eq!(state.dword_7274f4, 0);
        assert_eq!(state.dword_8aa5bc, 2);

        let mut state = Sub538170State {
            dword_8aa5bc: 0,
            dword_7274f4: 0x8000_0000,
        };
        let ret = sub_538170_upgrade(
            &mut state,
            || {},
            || {},
            || 2,
            || panic!("no catch-up"),
            |_, _| panic!("sign bit alone is masked out"),
        );
        assert_eq!(ret, 2);
        assert_eq!(state.dword_7274f4, 0x8000_0000);
    }

    #[test]
    fn upgrade17_sub_54a5f0_scan_uses_signed_field_and_high_byte_shift() {
        let mut state = Sub54a5f0State {
            enabled: false,
            byte_9ef371: 0x55,
        };
        let records = [Sub54a5f0Record::default(); 32];
        let ret = sub_54a5f0_upgrade(
            0x1234,
            &mut state,
            &records,
            || panic!("disabled gate skips lock"),
            || panic!("disabled gate skips unlock"),
            |_| panic!("disabled gate skips scan"),
            |_, _| panic!("disabled gate skips emit"),
        );
        assert_eq!(ret, -10);
        assert_eq!(state.byte_9ef371, 0x55);

        let mut state = Sub54a5f0State {
            enabled: true,
            byte_9ef371: 0x55,
        };
        let mut records = [Sub54a5f0Record::default(); 32];
        records[0] = Sub54a5f0Record {
            value: 0,
            kind: 1,
            high_byte: 0x7F,
        };
        records[1] = Sub54a5f0Record {
            value: -1,
            kind: 1,
            high_byte: 0x10,
        };
        records[2] = Sub54a5f0Record {
            value: 5,
            kind: 2,
            high_byte: 0x10,
        };
        records[3] = Sub54a5f0Record {
            value: 5,
            kind: 1,
            high_byte: 0x80,
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_54a5f0_upgrade(
            0x1234,
            &mut state,
            &records,
            || log.borrow_mut().push("lock".to_string()),
            || log.borrow_mut().push("unlock".to_string()),
            |i| log.borrow_mut().push(format!("begin:{i}")),
            |i, value| log.borrow_mut().push(format!("emit:{i}:{value}")),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.byte_9ef371, 0x34);
        assert_eq!(
            *log.borrow(),
            vec![
                "lock".to_string(),
                "begin:0".to_string(),
                "emit:0:127".to_string(),
                "begin:3".to_string(),
                "emit:3:4294967168".to_string(),
                "unlock".to_string(),
            ]
        );
    }

    #[test]
    fn upgrade17_sub_4f2790_restores_saved_dword_and_builds_transport_state() {
        let mut state = Sub4f2790State {
            dword_5c3998: 55,
            dword_824440: 0,
            dword_823dfc: 0,
            dword_82651c: 0,
            dword_823e04: 0,
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4f2790_upgrade(
            &mut state,
            || {
                log.borrow_mut().push("crit".to_string());
                0x2222
            },
            |name| {
                assert_eq!(name, "IPX");
                log.borrow_mut().push("557d80".to_string());
            },
            |name| {
                assert_eq!(name, "TCP gather");
                log.borrow_mut().push("559750".to_string());
                1
            },
            |a, b, c| {
                assert_eq!((a, b, c), (0x2580, 100, 8));
                log.borrow_mut().push("4f25a0".to_string());
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(state.dword_5c3998, 55);
        assert_eq!(state.dword_824440, 0x2222);
        assert_eq!(state.dword_82651c, 1);
        assert_eq!(state.dword_823e04, 1);
        assert_eq!(*log.borrow(), vec!["crit", "557d80", "559750", "4f25a0"]);

        let mut state = Sub4f2790State {
            dword_5c3998: 77,
            dword_824440: 0x3333,
            dword_823dfc: 1,
            dword_82651c: 0,
            dword_823e04: 9,
        };
        let ret = sub_4f2790_upgrade(
            &mut state,
            || panic!("existing critical section skips create"),
            |_| panic!("initialised transport skips 557D80"),
            |_| panic!("initialised transport skips 559750"),
            |_, _, _| panic!("initialised transport skips 4F25A0"),
        );
        assert_eq!(ret, 77);
        assert_eq!(state.dword_5c3998, 77);
        assert_eq!(state.dword_824440, 0x3333);
        assert_eq!(state.dword_82651c, 0);
        assert_eq!(state.dword_823e04, 9);

        let mut state = Sub4f2790State {
            dword_5c3998: 1,
            dword_824440: 1,
            dword_823dfc: 0,
            dword_82651c: 0,
            dword_823e04: 9,
        };
        let ret = sub_4f2790_upgrade(
            &mut state,
            || panic!("existing critical section skips create"),
            |_| {},
            |_| 0,
            |_, _, _| {},
        );
        assert_eq!(ret, 1);
        assert_eq!(state.dword_82651c, 1);
        assert_eq!(state.dword_823e04, 9);
        assert_eq!(state.dword_5c3998, 1);
    }

    #[test]
    fn upgrade17_sub_5646c0_poll_loop_and_release_path() {
        let mut state = Sub5646c0State {
            dword_5c6210: 0x77,
            dword_5c6208: 1,
        };
        let ret = sub_5646c0_upgrade(
            &mut state,
            |arg| {
                assert_eq!(arg, 0);
                0
            },
            |_| panic!("probe zero goes to the release path"),
            |_, _| panic!("probe zero does not poll"),
            |handle| {
                assert_eq!(handle, 0x77);
                5
            },
        );
        assert_eq!(ret, 5);

        let mut state = Sub5646c0State::default();
        let ret = sub_5646c0_upgrade(
            &mut state,
            |_| 0,
            |_| panic!("probe zero with no handle returns 0"),
            |_, _| panic!("probe zero does not poll"),
            |_| panic!("probe zero with no handle skips release"),
        );
        assert_eq!(ret, 0);

        let mut state = Sub5646c0State {
            dword_5c6210: 0,
            dword_5c6208: 0,
        };
        let ret = sub_5646c0_upgrade(
            &mut state,
            |_| 0xABCD,
            |_| panic!("handle zero exits before the loop body"),
            |_, _| panic!("handle zero exits before the loop body"),
            |_| panic!("probe non-zero does not release"),
        );
        assert_eq!(ret, 0xABCD);

        let mut state = Sub5646c0State {
            dword_5c6210: 9,
            dword_5c6208: 0,
        };
        let sleeps = Cell::new(0u32);
        let polls = Cell::new(0u32);
        let ret = sub_5646c0_upgrade(
            &mut state,
            |_| 1,
            |ms| {
                assert_eq!(ms, 1);
                sleeps.set(sleeps.get() + 1);
            },
            |arg, st| {
                assert_eq!(arg, 0);
                polls.set(polls.get() + 1);
                st.dword_5c6208 = 1;
                11
            },
            |_| panic!("poll path does not release"),
        );
        assert_eq!(ret, 11);
        assert_eq!(sleeps.get(), 1);
        assert_eq!(polls.get(), 1);

        let mut state = Sub5646c0State {
            dword_5c6210: 9,
            dword_5c6208: 0,
        };
        let ret = sub_5646c0_upgrade(
            &mut state,
            |_| 1,
            |_| {},
            |arg, st| {
                assert_eq!(arg, 0);
                st.dword_5c6210 = 0;
                12
            },
            |_| panic!("poll path does not release"),
        );
        assert_eq!(ret, 12);

        let mut state = Sub5646c0State {
            dword_5c6210: 9,
            dword_5c6208: 3,
        };
        let ret = sub_5646c0_upgrade(
            &mut state,
            |_| 1,
            |_| panic!("non-zero flag exits before sleeping"),
            |_, _| panic!("non-zero flag exits before polling"),
            |_| panic!("probe non-zero does not release"),
        );
        assert_eq!(ret, 1);
    }
}
