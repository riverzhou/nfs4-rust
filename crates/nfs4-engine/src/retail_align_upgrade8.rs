//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade8.md`.
//!
//! Every item replaces an existing `partial` row of
//! `docs/FUNCTION_ALIGNMENT.md`.  The bodies were re-read from
//! `re/decompiled/all/*.c` and from the instruction stream of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The new tests pin the
//! register-only arguments, callback/state-machine edges and real EAX return
//! values that the earlier pure helpers had left unresolved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x0047A840 - four colour quads and three text lines driven by a 32-bit state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub47a840ColorCall {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub colors: [i32; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub47a840LineCall {
    pub eax: i32,
    pub edx: i32,
    pub ebx: i32,
}

/// Complete `sub_47A840` (`0x0047A840`).
///
/// `x_a`, `x_c`, `x_5a`, `x_ae`, `x_b0` and `x_b2` are the dwords at the
/// input pointer offsets `+0x0A`, `+0x0C`, `+0x5A`, `+0xAE`, `+0xB0`, `+0xB2`.
/// `table_value` is the signed word loaded from the `0x5B9256` table by the
/// index at `+0x5A >> 16`.  The first four callbacks receive the colour
/// arguments plus the live `EAX/EDX/ECX/EBX` register set; the final three
/// receive the recovered register set of the `sub_536A10` calls.  The last
/// line callback's return value is the function's EAX.
pub fn sub_47a840_upgrade(
    x_a: i32,
    x_c: i32,
    x_5a: i32,
    x_ae: i32,
    x_b0: i32,
    x_b2: i32,
    table_value: i32,
    mut color_call: impl FnMut(Sub47a840ColorCall) -> i32,
    mut line_call: impl FnMut(Sub47a840LineCall) -> i32,
) -> i32 {
    let var_c = x_a >> 16;
    let var_8 = x_c >> 16;
    let var_4 = 0xB4i32;

    const A: i32 = 0xC012_0B37u32 as i32;
    const B: i32 = 0xC015_113Cu32 as i32;
    const C: i32 = 0xC00F_0532u32 as i32;
    const D: i32 = 0xFF0A_1A5Au32 as i32;
    const E: i32 = 0xFF08_51C5u32 as i32;

    let _ = color_call(Sub47a840ColorCall {
        eax: var_c,
        edx: var_8,
        ecx: 0xBB,
        ebx: 0xA3,
        colors: [A, B, C, A],
    });
    let half = var_4 / 2;
    let _ = color_call(Sub47a840ColorCall {
        eax: 0xC6,
        edx: var_8 - 8,
        ecx: half,
        ebx: 0x10,
        colors: [E, E, D, D],
    });
    let _ = color_call(Sub47a840ColorCall {
        eax: 0xC6,
        edx: var_8 - 8 + half,
        ecx: half,
        ebx: 0x10,
        colors: [D, D, E, E],
    });
    let _ = color_call(Sub47a840ColorCall {
        eax: table_value + 0x8C,
        edx: var_8 - 0x10,
        ecx: 0x10,
        ebx: 0xC6 - (table_value + 0x80),
        colors: [E, E, E, E],
    });

    let _ = line_call(Sub47a840LineCall {
        eax: x_ae >> 16,
        edx: 0xC6,
        ebx: var_8 - 0x10,
    });
    let _ = line_call(Sub47a840LineCall {
        eax: x_b0 >> 16,
        edx: 0xC0,
        ebx: var_8 - 0x16,
    });
    line_call(Sub47a840LineCall {
        eax: x_b2 >> 16,
        edx: 0xC6,
        ebx: var_8 + 0xAC,
    })
}

// ---------------------------------------------------------------------------
// 0x004F2E40 - 28-byte event descriptor, queue push, flush and delay
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4f2e40Call {
    Post {
        eax: u32,
        edx: u32,
        ecx: u32,
        descriptor: [u32; 7],
    },
    Flush {
        eax: u32,
        edx: u32,
    },
    Delay {
        eax: u32,
        edx: u32,
        ecx: u32,
    },
}

/// Complete `sub_4F2E40` (`0x004F2E40`).  The descriptor is 28 zeroed bytes
/// with dword 1 = `0x4F2EC0`, dword 4 = 31, dword 5 = 0, dword 6 = 1.  It is
/// posted to `0x824444` with `EDX = &descriptor, ECX = 0`, then `4E4F10` is
/// called with `(EAX=0x824444, EDX=0x8C)`, and finally `547C8C` receives
/// `(EAX=0x824448, EDX=0x8C, ECX=0)`.  The last call's EAX is returned.
pub fn sub_4f2e40_upgrade(mut call: impl FnMut(Sub4f2e40Call) -> i32) -> i32 {
    let mut descriptor = [0u32; 7];
    descriptor[1] = 0x004F_2EC0;
    descriptor[4] = 31;
    descriptor[5] = 0;
    descriptor[6] = 1;
    let _ = call(Sub4f2e40Call::Post {
        eax: 0x0082_4444,
        edx: 0x0012_FF00,
        ecx: 0,
        descriptor,
    });
    let _ = call(Sub4f2e40Call::Flush {
        eax: 0x0082_4444,
        edx: 0x8C,
    });
    call(Sub4f2e40Call::Delay {
        eax: 0x0082_4448,
        edx: 0x8C,
        ecx: 0,
    })
}

// ---------------------------------------------------------------------------
// 0x00518BD0 - lobby path registration and final event pump
// ---------------------------------------------------------------------------

pub const SUB_518BD0_NAME_BUFFER: u32 = 0x0085_28D8;
pub const SUB_518BD0_DWORD_8528CC: u32 = 0x0085_28CC;
pub const SUB_518BD0_DWORD_8528D0: u32 = 0x0085_28D0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub518bd0State {
    pub field_8528cc: u32,
    pub field_8528d0: u32,
    pub name: [u8; 0x50],
    pub byte_852927: u8,
}

impl Default for Sub518bd0State {
    fn default() -> Self {
        Self {
            field_8528cc: 0,
            field_8528d0: 0,
            name: [0; 0x50],
            byte_852927: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub518bd0RegisterCall {
    pub eax: u32,
    pub ebx: u32,
    pub edx_global: u32,
    pub ecx_global: u32,
    pub field_8528cc: u32,
    pub field_8528d0: u32,
    pub stack: [u32; 4],
}

/// Complete `sub_518BD0` (`0x00518BD0`).
///
/// A non-zero string argument is copied with the custom 79-byte `strncpy_`
/// and makes `dword_8528CC` point at the destination buffer itself
/// (`0x8528D8`), not at a mapped identifier.  Otherwise `530080(0x216)`
/// supplies that dword.  `dword_8528D0` always receives `530080(0x2FD)`.
/// `481A00` is then called with `EAX=1, EBX=1, EDX=&8528CC, ECX=&8528D0`
/// and stack `[0, 0, 0, sub_518C70]`.  The return value is
/// `4EC710(EAX=0, EDX=dword_821B30, EBX=dword_821B34 >> 1)`.
pub fn sub_518bd0_upgrade(
    a1: Option<&str>,
    state: &mut Sub518bd0State,
    mut map_530080: impl FnMut(u32) -> u32,
    mut register_481a00: impl FnMut(Sub518bd0RegisterCall),
    dword_821b30: u32,
    dword_821b34: u32,
    mut finish_4ec710: impl FnMut(u32, u32) -> u32,
) -> u32 {
    if let Some(text) = a1 {
        state.name = [0; 0x50];
        let bytes = text.as_bytes();
        let count = bytes.len().min(0x4F);
        state.name[..count].copy_from_slice(&bytes[..count]);
        state.field_8528cc = SUB_518BD0_NAME_BUFFER;
        state.byte_852927 = 0;
    } else {
        state.field_8528cc = map_530080(0x216);
    }
    state.field_8528d0 = map_530080(0x2FD);
    register_481a00(Sub518bd0RegisterCall {
        eax: 1,
        ebx: 1,
        edx_global: SUB_518BD0_DWORD_8528CC,
        ecx_global: SUB_518BD0_DWORD_8528D0,
        field_8528cc: state.field_8528cc,
        field_8528d0: state.field_8528d0,
        stack: [0, 0, 0, 0x0051_8C70],
    });
    finish_4ec710(dword_821b30, dword_821b34 >> 1)
}

// ---------------------------------------------------------------------------
// 0x005226D0 - cached art lookup and ".art" fallback load
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5226d0Entry {
    pub present: bool,
    pub key: u32,
    pub value: u32,
}

/// Complete `sub_5226D0` (`0x005226D0`).
///
/// Entries with dword `+0x300 != 0` and dword `+0x1E0 == key` return dword
/// `+0x1E8` immediately.  On a miss the function calls `4FC9D0(3)`, builds
/// `"%s%s.art"` with the 28-byte `aHaybale` entry selected by `key`, and
/// loads it through `548540(path, 0x10)`.
pub fn sub_5226d0_upgrade(
    key: u32,
    entries: &[Sub5226d0Entry],
    haybale_name: &str,
    mut prefix_4fc9d0: impl FnMut(i32) -> String,
    mut load_548540: impl FnMut(&str, u32) -> u32,
) -> u32 {
    for entry in entries {
        if entry.present && entry.key == key {
            return entry.value;
        }
    }
    let prefix = prefix_4fc9d0(3);
    let path = format!("{prefix}{haybale_name}.art");
    load_548540(&path, 0x10)
}

// ---------------------------------------------------------------------------
// 0x00522F70 - delayed 64-bit measurement with two float out parameters
// ---------------------------------------------------------------------------

/// Complete `sub_522F70` (`0x00522F70`).
///
/// `547C8C` receives `(EAX=0x87B1B4, EDX=0x3200, ECX=a1)`.  `522C80(EAX=a2)`
/// writes two floats through `EDX=&v7` and `EBX=&v6`; `522DC0` then receives
/// `(EAX=a2, arg1=v7, arg2=v6)` and `522EF0` writes a qword at `&v10`.  The
/// qword is copied to the caller's `out` pointer and that pointer is returned
/// in EAX (two `movsd` + `mov eax, ecx`), not the qword value.
pub fn sub_522f70_upgrade(
    a1: i32,
    a2: i32,
    mut delay_547c8c: impl FnMut(u32, i32, i32),
    mut extract_522c80: impl FnMut(i32, &mut f32, &mut f32),
    mut consume_522dc0: impl FnMut(i32, f32, f32),
    mut query_522ef0: impl FnMut(&mut [u32; 2]),
    out: &mut [u32; 2],
) -> usize {
    delay_547c8c(0x0087_B1B4, 0x3200, a1);
    let mut v7 = 0.0f32;
    let mut v6 = 0.0f32;
    extract_522c80(a2, &mut v7, &mut v6);
    consume_522dc0(a2, v7, v6);
    let mut qword = [0u32; 2];
    query_522ef0(&mut qword);
    *out = qword;
    out.as_mut_ptr() as usize
}

// ---------------------------------------------------------------------------
// 0x005251C0 - clear two words and two chained table calls with EDX forward
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5251c0Globals {
    pub dword_87ee44: i32,
    pub dword_87ee64: i32,
    pub dword_87ee68: i32,
    pub dword_87ee74: i32,
    pub dword_87ee5c: i32,
    pub dword_87ee80: i32,
}

/// Complete `sub_5251C0` (`0x005251C0`).
///
/// The first `sub_54B010` receives `EAX=dword_87EE44, EDX=0`; the second
/// receives `EAX=dword_87EE64` and the EDX returned by the first call.  Its
/// EDX return is stored back into `dword_87EE68`; `a1 != 0` sets
/// `dword_87EE80 = 1`.  The final EAX is returned.
pub fn sub_5251c0_upgrade(
    a1: i32,
    globals: &mut Sub5251c0Globals,
    mut call_54b010: impl FnMut(i32, i32) -> (i32, i32),
) -> i32 {
    globals.dword_87ee74 = 0;
    globals.dword_87ee5c = 0;
    let first = call_54b010(globals.dword_87ee44, 0);
    let mut eax = first.0;
    let mut edx = first.1;
    if globals.dword_87ee68 != 0 {
        let second = call_54b010(globals.dword_87ee64, edx);
        eax = second.0;
        edx = second.1;
        globals.dword_87ee68 = edx;
    }
    if a1 != 0 {
        globals.dword_87ee80 = 1;
    }
    eax
}

// ---------------------------------------------------------------------------
// 0x0052FB30 - precision-16 sample pair and f32 result
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub52fb30PairCall {
    pub eax: i32,
    pub ecx: i32,
    pub edx: i32,
    pub ebx: i32,
}

pub const SUB_52FB30_STACK_TAGS: [u8; 4] = [0x10, 0x0C, 0x14, 0x18];

/// Complete `sub_52FB30` (`0x0052FB30`).
///
/// Saves `dword_5C3998`, installs 16, computes
/// `round(flt_898B28 * flt_59F8E2)` where `flt_59F8E2` is `0x47800000`
/// (65536.0), and calls `552550` twice with `EAX=ECX=dword_89A33C`,
/// `EDX=2` then `3`, and `EBX` equal to that rounded product.  `552840`
/// receives `EAX=dword_89A33C, EDX=a1` plus the four stack-local addresses
/// tagged `[var10, varC, var14, var18]`; the f32 result written to `varC`
/// is returned after `469130` and restoring `dword_5C3998`.
pub fn sub_52fb30_upgrade(
    a1: i32,
    flt_898b28: f32,
    dword_89a33c: i32,
    precision_5c3998: &mut u32,
    mut pair_552550: impl FnMut(Sub52fb30PairCall),
    mut sample_552840: impl FnMut(i32, i32, [u8; 4]) -> f32,
    mut finish_469130: impl FnMut(),
) -> f32 {
    let saved = *precision_5c3998;
    *precision_5c3998 = 16;
    let scaled = ((flt_898b28 as f64) * 65536.0).round_ties_even() as i32;
    pair_552550(Sub52fb30PairCall {
        eax: dword_89a33c,
        ecx: dword_89a33c,
        edx: 2,
        ebx: scaled,
    });
    pair_552550(Sub52fb30PairCall {
        eax: dword_89a33c,
        ecx: dword_89a33c,
        edx: 3,
        ebx: scaled,
    });
    let result = sample_552840(dword_89a33c, a1, SUB_52FB30_STACK_TAGS);
    finish_469130();
    *precision_5c3998 = saved;
    result
}

// ---------------------------------------------------------------------------
// 0x0053C910 - conditional second unregister and pointer-plus-40 return
// ---------------------------------------------------------------------------

/// Complete `sub_53C910` (`0x0053C910`).
///
/// A null record returns `0x28` (the `a1 + 40` computed before the null
/// test).  Otherwise the first dword is cleared and `4E4FC0(EAX=0x8AF2D0,
/// EDX=record, ECX=a2)` runs.  When bit 0 of byte `record[75]` is set the
/// second call receives `EAX=0x8AF090, EDX=record` and the ECX left by the
/// first call.  That second EAX is returned; otherwise `record + 40` is.
pub fn sub_53c910_upgrade(
    record: Option<&mut [u8; 76]>,
    a2: i32,
    mut unregister_4e4fc0: impl FnMut(i32, i32, i32) -> (i32, i32),
) -> i32 {
    let Some(record) = record else {
        return 0x28;
    };
    let pointer = record.as_mut_ptr() as usize as i32;
    record[..4].fill(0);
    let (_, ecx_after_first) = unregister_4e4fc0(0x008A_F2D0, pointer, a2);
    if record[75] & 1 != 0 {
        let (eax, _) = unregister_4e4fc0(0x008A_F090, pointer, ecx_after_first);
        eax
    } else {
        pointer.wrapping_add(0x28)
    }
}

// ---------------------------------------------------------------------------
// 0x00548230 - slot allocator, two dword writes, callback install and tail
// ---------------------------------------------------------------------------

/// Complete `sub_548230` (`0x00548230`).
///
/// With `byte_9EF370 == 0` returns -10.  Otherwise `563A90` returns the slot
/// index in EAX and the live EDX/ECX registers still hold `a2` (its prologue
/// saves/restores both).  `*a1 = index`; the dword pair at `table[3*index]`
/// and `table[3*index + 1]` both receive `a2`; `dword_9EF3A0` receives
/// `sub_54A8AC`; `563AD0` is called with `EAX=EDX=ECX=a2` and `EBX=index`.
pub fn sub_548230_upgrade(
    enabled: bool,
    a2: i32,
    mut allocate_563a90: impl FnMut() -> i32,
    a1: &mut i32,
    table: &mut [i32],
    dword_9ef3a0: &mut u32,
    mut tail_563ad0: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    if !enabled {
        return -10;
    }
    let index = allocate_563a90();
    *a1 = index;
    if index >= 0 {
        let base = 3usize.wrapping_mul(index as usize);
        if base + 1 < table.len() {
            table[base] = a2;
            table[base + 1] = a2;
        }
    }
    *dword_9ef3a0 = 0x0054_A8AC;
    tail_563ad0(a2, a2, index)
}

// ---------------------------------------------------------------------------
// 0x00549EE8 - 44-byte record update with left-hand a2 read-modify-write
// ---------------------------------------------------------------------------

/// `sub_549EE8`: signed byte at `a1 + 0x17` selects a 44-byte record.
pub fn sub_549ee8_record_offset(index_byte: i8) -> i32 {
    44 * i32::from(index_byte)
}

/// Complete `sub_549EE8` (`0x00549EE8`).
///
/// `record` is the resolved `base + 44 * (i8)*(a1 + 23)`.  The function
/// stores `record[1]` into `a2[0]`, adds `a2[2]` to `record[7]`,
/// increments `record[8]`, calls `5660D8(EAX=a1+12, EDX=ESP)` and writes
/// the result to `record[3]`; a negative `record[2]` is replaced by that
/// result.  It always returns 1.
pub fn sub_549ee8_upgrade(
    a1_field_12: u32,
    a2: &mut [u32; 4],
    record: &mut [u32; 11],
    mut transform_5660d8: impl FnMut(u32, u32) -> i32,
    stack_edx_tag: u32,
) -> i32 {
    let addend = a2[2];
    a2[0] = record[1];
    record[7] = record[7].wrapping_add(addend);
    record[8] = record[8].wrapping_add(1);
    let value = transform_5660d8(a1_field_12, stack_edx_tag);
    record[3] = value as u32;
    if (record[2] as i32) < 0 {
        record[2] = value as u32;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0054DAC0 - lazy critical section, 8-byte bsearch flags and record +4
// ---------------------------------------------------------------------------

/// Complete `sub_54DAC0` (`0x0054DAC0`).
///
/// The lazy lock is `dword_5C4350` (initialized by `555490`).  `bsearch_`
/// receives `EAX=&key, EDX=0x9E90B0, EBX=dword_5C431C, ECX=8` and the
/// comparator `0x54DAB0`; a hit returns the dword at record `+4`, otherwise
/// 0.  The lock wraps the lookup.
pub fn sub_54dac0_upgrade(
    key: i32,
    critical_5c4350: &mut u32,
    dword_5c431c: u32,
    mut init_555490: impl FnMut() -> u32,
    mut enter: impl FnMut(u32),
    mut bsearch: impl FnMut(i32, u32, u32, u32, u32) -> Option<i32>,
    mut leave: impl FnMut(u32),
) -> i32 {
    if *critical_5c4350 == 0 {
        *critical_5c4350 = init_555490();
    }
    let lock = *critical_5c4350;
    enter(lock);
    let found = bsearch(key, 0x009E_90B0, dword_5c431c, 8, 0x0054_DAB0);
    leave(lock);
    found.unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x00557510 - alternating two-object drain loops with entry-EAX fallback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub557510Poll {
    /// `EAX=0x9EC374, EDX=0`.
    First,
    /// `EAX=0x9EC358, EDX=0`.
    Second,
}

/// Complete `sub_557510` (`0x00557510`).
///
/// With `dword_5C5794 == 0` the bare `retn` returns the untouched entry EAX.
/// Otherwise it drains two distinct objects: poll `0x9EC374` until it returns
/// 0, draining through `5575B0` on every non-zero result, then poll
/// `0x9EC358` until it returns 0 in the same way.  The final zero result is
/// returned.
pub fn sub_557510_upgrade(
    enabled: bool,
    entry_eax: i32,
    mut poll_56e2e0: impl FnMut(Sub557510Poll, u32) -> i32,
    mut drain_5575b0: impl FnMut(),
) -> i32 {
    if !enabled {
        return entry_eax;
    }
    while poll_56e2e0(Sub557510Poll::First, 0) != 0 {
        drain_5575b0();
    }
    while poll_56e2e0(Sub557510Poll::Second, 0) != 0 {
        drain_5575b0();
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0055B700 - 20-byte audio object; 55B180 maps the provider result
// ---------------------------------------------------------------------------

/// Complete `sub_55B700` (`0x0055B700`).
///
/// `55B820(EAX=0x14)` allocates through `545990` with `EBX=dword_5C3998`
/// and returns the 20-byte object whose dwords 0/1 are `(a1, a2)`.
/// `55B130(EAX=a1, EDX=a2)` writes dword 3.  `55B1E0()` writes dword 2, and
/// `55B180` receives that provider result in EAX (not `a3`); its result
/// becomes the fourth factory argument.  The
/// factory `dword_9E8008` receives `(field12, field12, field8, mapped, 0)`
/// and writes dword 4.  The allocated object pointer is returned.
pub fn sub_55b700_upgrade(
    a1: u32,
    a2: u32,
    context_5c3998: u32,
    mut allocate_55b820: impl FnMut(u32, u32) -> usize,
    mut field12_55b130: impl FnMut(u32, u32) -> u32,
    mut provider_55b1e0: impl FnMut() -> u32,
    mut map_provider_55b180: impl FnMut(u32) -> u32,
    mut factory_9e8008: impl FnMut(u32, u32, u32, u32, u32) -> u32,
    out: &mut [u32; 5],
) -> usize {
    let object = allocate_55b820(0x14, context_5c3998);
    out[0] = a1;
    out[1] = a2;
    let field12 = field12_55b130(a1, a2);
    out[3] = field12;
    let field8 = provider_55b1e0();
    out[2] = field8;
    let mapped = map_provider_55b180(field8);
    out[4] = factory_9e8008(field12, field12, field8, mapped, 0);
    object
}

// ---------------------------------------------------------------------------
// 0x0055CE20 - name gate, lookup callback and +12 result store
// ---------------------------------------------------------------------------

/// Complete `sub_55CE20` (`0x0055CE20`).
///
/// An empty incoming name skips the `strcmp(a1+20, incoming)` gate.  The
/// lookup `54BE60` receives `(a1+16, *(a2+4), &v6, 0, v7)`.  A miss returns
/// 1 only for an empty incoming name; a hit stores
/// `567A60(*(a2+8))` at `*(a2+12)` and returns 0.
pub fn sub_55ce20_upgrade(
    a1_name: &str,
    context_16: u32,
    incoming: &str,
    lookup_key: u32,
    payload_8: u32,
    mut lookup_54be60: impl FnMut(u32, u32, &mut u32, u32, &mut [u32; 6]) -> bool,
    mut transform_567a60: impl FnMut(u32) -> i32,
    out_12: &mut i32,
) -> i32 {
    let incoming_empty = incoming.is_empty();
    if !incoming_empty && a1_name != incoming {
        return 1;
    }
    let mut v6 = 0u32;
    let mut v7 = [0u32; 6];
    let found = lookup_54be60(context_16, lookup_key, &mut v6, 0, &mut v7);
    if !found {
        return i32::from(incoming_empty);
    }
    *out_12 = transform_567a60(payload_8);
    0
}

// ---------------------------------------------------------------------------
// 0x0055DE60 - 104-byte slot search, byte +17 write and 55D0D0 notify
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub55de60Slot {
    pub byte_17: u8,
    pub payload: u32,
}

/// Complete `sub_55DE60` (`0x0055DE60`).
///
/// The slot address is `dword_9EDAF0 + 104 * (a1 & 0x1F)` (the shift/add
/// chain in the binary).  A null table returns 0.  `56E3A0` receives
/// `(EAX=slot+0x1C, EDX=0x55CEB0, ECX=a2)`; on a hit the low byte of `a2`
/// is written to byte `+17` and `55D0D0(EAX=node)` returns the result.
pub fn sub_55de60_upgrade(
    a1: u8,
    base_9edaf0: u64,
    a2: u32,
    slots: &mut [Sub55de60Slot; 32],
    mut find_56e3a0: impl FnMut(u64, u64, u32) -> Option<usize>,
    mut notify_55d0d0: impl FnMut(usize, &mut Sub55de60Slot) -> u32,
) -> u32 {
    if base_9edaf0 == 0 {
        return 0;
    }
    let slot = base_9edaf0 + 104 * u64::from(a1 & 0x1f);
    let Some(index) = find_56e3a0(slot + 0x1C, 0x0055_CEB0, a2) else {
        return 0;
    };
    if index >= slots.len() {
        return 0;
    }
    slots[index].byte_17 = (a2 & 0xFF) as u8;
    notify_55d0d0(index, &mut slots[index])
}

// ---------------------------------------------------------------------------
// 0x005662AC - select context by index, schedule, flagged callback, clear head
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5662acContext {
    pub head: i32,
    pub word_0c: i16,
    pub callback_1c: Option<u32>,
    pub slots: [i32; 8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub5662acCall {
    Sub54b904 {
        ecx: usize,
    },
    Sub54b010 {
        eax: i32,
    },
    Sub5661f0 {
        eax: usize,
        ecx: usize,
        edx: i32,
        ebx: i32,
    },
    Callback {
        target: u32,
        eax: i32,
        ecx: usize,
    },
    Sub54b91c,
}

/// Complete `sub_5662AC` (`0x005662AC`).
///
/// `index` selects `ECX = dword_A11230[index]`; after the two state calls,
/// `5661F0` receives `(EAX=index, ECX=context, EDX=0, EBX=0x7FFFFFFF)`.  If the context
/// callback at `+0x1C` exists and the signed word at `+0x0C` is non-negative,
/// it is called with `EAX = ctx[+0x30 + 12*word]` and `ECX=ctx`.  The head
/// dword is then set to -1 and the closing call runs.  The function returns 0.
pub fn sub_5662ac_upgrade(
    enabled: bool,
    index: usize,
    table_a11230: &[usize],
    contexts: &mut [Sub5662acContext],
    mut call: impl FnMut(Sub5662acCall),
) -> i32 {
    if !enabled {
        return -10;
    }
    let Some(&context_id) = table_a11230.get(index) else {
        return -10;
    };
    let context = &mut contexts[context_id];
    call(Sub5662acCall::Sub54b904 { ecx: context_id });
    call(Sub5662acCall::Sub54b010 { eax: context.head });
    call(Sub5662acCall::Sub5661f0 {
        eax: index,
        ecx: context_id,
        edx: 0,
        ebx: 0x7FFF_FFFF,
    });
    if let Some(target) = context.callback_1c {
        if context.word_0c >= 0 {
            let slot = context.word_0c as usize;
            let eax = context.slots.get(slot).copied().unwrap_or(0);
            call(Sub5662acCall::Callback {
                target,
                eax,
                ecx: context_id,
            });
        }
    }
    context.head = -1;
    call(Sub5662acCall::Sub54b91c);
    0
}

// ---------------------------------------------------------------------------
// 0x00568500 - sequential first callback plus conditional three-callback install
// ---------------------------------------------------------------------------

/// Complete `sub_568500` (`0x00568500`).
///
/// `dword_9E6D94(a1, dword_9F0340, dword_9F0344)` always runs.  A non-zero
/// `a1` then calls `57CA4C(EAX=word_9E6D70, EBX=sub_54B488,
/// ESI=sub_54B4AC, EDI=sub_54B4F4)` and installs those three callbacks;
/// its EAX overrides the first result.  Zero `a1` returns the first EAX.
pub fn sub_568500_upgrade(
    a1: i32,
    dword_9f0340: u32,
    dword_9f0344: u32,
    word_9e6d70: u16,
    mut first_9e6d94: impl FnMut(i32, u32, u32) -> i32,
    mut install_57ca4c: impl FnMut(u32, u32, u32, u32) -> i32,
    installed_9f0358: &mut [u32; 3],
) -> i32 {
    let first = first_9e6d94(a1, dword_9f0340, dword_9f0344);
    if a1 == 0 {
        return first;
    }
    let installed = [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4];
    *installed_9f0358 = installed;
    install_57ca4c(
        u32::from(word_9e6d70),
        installed[0],
        installed[1],
        installed[2],
    )
}

// ---------------------------------------------------------------------------
// 0x00568BA0 - two shift-16 divisions, first stored through a3
// ---------------------------------------------------------------------------

/// Complete `sub_568BA0` (`0x00568BA0`).
///
/// `568B40(EAX=a1, EDX=16, ESI=&pair)` runs twice.  The first pair goes
/// through `5688A0(low, high, a2)` and is stored at `*a3`; the second pair
/// goes through `5687E0(low, high, a2)` and becomes the EAX return value.
pub fn sub_568ba0_upgrade(
    a1: i32,
    a2: i32,
    mut shift_568b40: impl FnMut(i32, u32) -> (u32, u32),
    mut quotient_5688a0: impl FnMut(u32, u32, i32) -> i32,
    mut quotient_5687e0: impl FnMut(u32, u32, i32) -> i32,
    a3: &mut i32,
) -> i32 {
    let first_pair = shift_568b40(a1, 16);
    *a3 = quotient_5688a0(first_pair.0, first_pair.1, a2);
    let second_pair = shift_568b40(a1, 16);
    quotient_5687e0(second_pair.0, second_pair.1, a2)
}

// ---------------------------------------------------------------------------
// 0x0056DA50 - copy/reload branches with exact register arguments and return
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56da50State {
    pub dword_5c7150: u32,
    pub dword_5c70b8: u32,
    pub dword_5c70b4: u32,
    pub byte_5c448c: u8,
    pub dword_5c70cc: u32,
    pub dword_5c712c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56da50CopyArgs {
    pub eax: u32,
    pub edx: u32,
    pub ebx: u32,
    pub ecx: i32,
}

/// Complete `sub_56DA50` (`0x0056DA50`).
///
/// With `dword_5C7150 != 0`: `548660(EAX=0x5C70D4, EDX=dword_5C712C,
/// EBX=64, ECX=this)` runs; when `byte_5C448C <= 8` its EAX is replaced by
/// `56D6E0(EAX=dword_5C712C, EDX=dword_5C712C+64)`.  Otherwise a reload
/// branch requires both `dword_5C70B8 != 0` and `dword_5C70B4 == 4` and
/// returns `56D8C0(EAX=dword_5C70CC)`.  All other cases return the untouched
/// entry EAX.
pub fn sub_56da50_upgrade(
    this_ecx: i32,
    entry_eax: i32,
    state: &Sub56da50State,
    mut copy_548660: impl FnMut(Sub56da50CopyArgs) -> i32,
    mut small_56d6e0: impl FnMut(u32, u32) -> i32,
    mut reload_56d8c0: impl FnMut(u32) -> i32,
) -> i32 {
    if state.dword_5c7150 != 0 {
        let result = copy_548660(Sub56da50CopyArgs {
            eax: 0x005C_70D4,
            edx: state.dword_5c712c,
            ebx: 64,
            ecx: this_ecx,
        });
        if state.byte_5c448c > 8 {
            return result;
        }
        return small_56d6e0(state.dword_5c712c, state.dword_5c712c + 64);
    }
    if state.dword_5c70b8 != 0 && state.dword_5c70b4 == 4 {
        return reload_56d8c0(state.dword_5c70cc);
    }
    entry_eax
}

// ---------------------------------------------------------------------------
// 0x0056F970 - LAYER list head, 16-byte node fields and exact EAX return
// ---------------------------------------------------------------------------

/// Complete `sub_56F970` (`0x0056F970`).
///
/// A zero head calls `56F8C0` (EAX still the owner) and returns 0 when that
/// result is zero.  Otherwise `545990("LAYER", 16, dword_5C3998)` allocates the node and
/// the dwords at `+4/+8/+12` receive `(a2, a4, a3)` in that order;
/// `56DF30` gets `(EAX=head, EDX=node)`.  The return is EAX=1 when the head
/// already existed, or the non-zero `56F8C0` result — not a fresh boolean.
pub fn sub_56f970_upgrade(
    owner: &mut u32,
    a2: u32,
    a3: u32,
    a4: u32,
    context_5c3998: u32,
    mut ensure_56f8c0: impl FnMut(&mut u32) -> i32,
    mut alloc_545990: impl FnMut(&str, u32, u32) -> usize,
    mut push_56df30: impl FnMut(u32, usize, [u32; 3]),
) -> i32 {
    let mut result = 1i32;
    if *owner == 0 {
        result = ensure_56f8c0(owner);
        if result == 0 {
            return 0;
        }
    }
    let node = alloc_545990("LAYER", 16, context_5c3998);
    push_56df30(*owner, node, [a2, a4, a3]);
    result
}

// ---------------------------------------------------------------------------
// 0x00574090 - cleanup hooks and register-complete 574000/550A80 calls
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub574090Call {
    Sub574040,
    Sub550c30 { eax: u32 },
    Sub574000 { eax: u32, edx: u8, ecx: u32 },
    Sub550a80 { eax: u32, edx: u32, ebx: u32 },
}

/// Complete `sub_574090` (`0x00574090`).
///
/// The two global cleanup hooks run first.  A null `a1` returns 1.  Byte
/// `a1+30` other than 0/0xFF calls `574000(EAX=a1, EDX=byte, ECX=a2)`.
/// Otherwise a non-zero dword at `a1+52` calls
/// `550A80(EAX=0x9ED650, EDX=field52, EBX=a1)`; zero returns 1.
pub fn sub_574090_upgrade(
    cleanup_a1e350: bool,
    cleanup_9eda8c: bool,
    a1: u32,
    byte_30: u8,
    field_52: u32,
    a2_ecx: u32,
    mut call: impl FnMut(Sub574090Call) -> i32,
) -> i32 {
    if cleanup_a1e350 {
        let _ = call(Sub574090Call::Sub574040);
    }
    if cleanup_9eda8c {
        let _ = call(Sub574090Call::Sub550c30 { eax: 0x009E_D650 });
    }
    if a1 == 0 {
        return 1;
    }
    if byte_30 != 0 && byte_30 != 0xFF {
        return call(Sub574090Call::Sub574000 {
            eax: a1,
            edx: byte_30,
            ecx: a2_ecx,
        });
    }
    if field_52 == 0 {
        return 1;
    }
    call(Sub574090Call::Sub550a80 {
        eax: 0x009E_D650,
        edx: field_52,
        ebx: a1,
    })
}

// ---------------------------------------------------------------------------
// 0x00574C70 - retry probe with literal "ATE1Q0X4" and work(EAX, 2*tick)
// ---------------------------------------------------------------------------

/// Complete `sub_574C70` (`0x00574C70`).
///
/// `5751A0(EAX=a1, EDX=a2)` gates the first `574EE0(EAX=a1,
/// EDX=2*dword_5C397C)`.  A zero work result re-probes with the literal
/// `"ATE1Q0X4"`; a failed second probe returns -2, otherwise the same work
/// call runs again.  Non-zero work results return immediately.
pub fn sub_574c70_upgrade(
    a1: u32,
    a2: &str,
    dword_5c397c: u32,
    mut probe_5751a0: impl FnMut(u32, &str) -> bool,
    mut work_574ee0: impl FnMut(u32, u32) -> i32,
) -> i32 {
    if !probe_5751a0(a1, a2) {
        return -2;
    }
    let result = work_574ee0(a1, dword_5c397c.wrapping_mul(2));
    if result != 0 {
        return result;
    }
    if !probe_5751a0(a1, "ATE1Q0X4") {
        return -2;
    }
    work_574ee0(a1, dword_5c397c.wrapping_mul(2))
}

// ---------------------------------------------------------------------------
// 0x00575DD0 - SetLastError(0), CreateFileA full argument block and attach
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub575dd0CreateArgs {
    pub path: String,
    pub desired_access: u32,
    pub share_mode: u32,
    pub security_attributes: u32,
    pub disposition: u32,
    pub flags_and_attributes: u32,
    pub template: u32,
}

/// Complete `sub_575DD0` (`0x00575DD0`).
///
/// `SetLastError(0)` runs unconditionally.  Only an empty table slot
/// formats `\\.\COM{index+1}` and calls `CreateFileA` with
/// `0xC0000000, edx, edx, 3, 0x40000080, edx` where the three `edx` values
/// are the live EDX after the `sprintf_` call.  A handle other than
/// `u32::MAX` is attached through `575C60(EAX=index, EDX=handle)`.
pub fn sub_575dd0_upgrade(
    occupied: &mut [bool; 16],
    index: u32,
    printf_edx: u32,
    mut set_last_error: impl FnMut(u32),
    mut create_file: impl FnMut(&Sub575dd0CreateArgs) -> u32,
    mut attach_575c60: impl FnMut(u32, u32),
) {
    set_last_error(0);
    let slot = index as usize;
    if slot >= occupied.len() || occupied[slot] {
        return;
    }
    let args = Sub575dd0CreateArgs {
        path: format!("\\\\.\\COM{}", index + 1),
        desired_access: 0xC000_0000,
        share_mode: printf_edx,
        security_attributes: printf_edx,
        disposition: 3,
        flags_and_attributes: 0x4000_0080,
        template: printf_edx,
    };
    let handle = create_file(&args);
    if handle != u32::MAX {
        attach_575c60(index, handle);
        occupied[slot] = true;
    }
}

// ---------------------------------------------------------------------------
// 0x00576180 - lazy lock bracketing an inline 0..16 slot lookup
// ---------------------------------------------------------------------------

/// Complete `sub_576180` (`0x00576180`).
///
/// The lazy lock `dword_5C79B0` is created by `555490` with no prepared
/// arguments.  After entering it, the inline `5759B0` test accepts only
/// `0 <= index < 16` with a non-zero `dword_A11EB0[index]`; a hit returns the
/// dword at slot `+16` and a miss returns 0.  The lock is left on both paths.
pub fn sub_576180_upgrade(
    index: i32,
    lock_5c79b0: &mut u32,
    table_a11eb0: &[u32; 16],
    fields_16: &[i32; 16],
    mut init_555490: impl FnMut() -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
) -> i32 {
    if *lock_5c79b0 == 0 {
        *lock_5c79b0 = init_555490();
    }
    let lock = *lock_5c79b0;
    enter(lock);
    let result = if index >= 0 && (index as usize) < 16 && table_a11eb0[index as usize] != 0 {
        fields_16[index as usize]
    } else {
        0
    };
    leave(lock);
    result
}

// ---------------------------------------------------------------------------
// 0x00556230 - atexit registration, lock creation, spawn and cleanup paths
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub556230State {
    pub lock_9ea9e4: u32,
    pub dword_5c487c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub556230SpawnArgs {
    pub eax: u32,
    pub edx: u32,
    pub ecx: i32,
    pub ebx: u32,
    pub arg_tag: u32,
}

/// Complete `sub_556230` (`0x00556230`).
///
/// Registers the exit hook `(EAX=0x5561E0, EBX=1)`, creates the lock via
/// `555490`, clears `dword_5C487C`, enters the lock and calls
/// `5465A0(EAX=0x556160, EDX=0, ECX=-1, EBX=1, stack=&dword_9EA9D0)`.
/// Success leaves the lock alive; failure destroys it through `555510` and
/// clears `dword_9EA9E4`.
pub fn sub_556230_upgrade(
    state: &mut Sub556230State,
    mut atexit_5561e0: impl FnMut(u32, u32),
    mut make_lock_555490: impl FnMut() -> u32,
    mut enter: impl FnMut(u32),
    mut spawn_5465a0: impl FnMut(Sub556230SpawnArgs) -> i32,
    mut leave: impl FnMut(u32),
    mut destroy_555510: impl FnMut(u32) -> i32,
) -> i32 {
    atexit_5561e0(0x0055_61E0, 1);
    let lock = make_lock_555490();
    state.lock_9ea9e4 = lock;
    state.dword_5c487c = 0;
    enter(lock);
    let result = spawn_5465a0(Sub556230SpawnArgs {
        eax: 0x0055_6160,
        edx: 0,
        ecx: -1,
        ebx: 1,
        arg_tag: 0x009E_A9D0,
    });
    if result != 0 {
        leave(lock);
        result
    } else {
        let result = destroy_555510(lock);
        state.lock_9ea9e4 = 0;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade8_sub_47a840_recovers_four_color_registers_and_three_line_registers() {
        let mut colors = Vec::new();
        let mut lines = Vec::new();
        let ret = sub_47a840_upgrade(
            0x0004_0055,
            0x0008_0066,
            0x000C_0077,
            0x0010_0088,
            0x0014_00AA,
            0x0018_00BB,
            -12,
            |call| {
                colors.push(call);
                0
            },
            |call| {
                lines.push(call);
                if lines.len() == 3 {
                    0x55AA
                } else {
                    0
                }
            },
        );
        assert_eq!(ret, 0x55AA);
        assert_eq!(colors.len(), 4);
        assert_eq!(lines.len(), 3);
        let c0 = &colors[0];
        assert_eq!((c0.eax, c0.edx, c0.ecx, c0.ebx), (4, 8, 0xBB, 0xA3));
        assert_eq!(
            c0.colors,
            [
                0xC012_0B37u32 as i32,
                0xC015_113Cu32 as i32,
                0xC00F_0532u32 as i32,
                0xC012_0B37u32 as i32,
            ]
        );
        let c1 = &colors[1];
        assert_eq!((c1.eax, c1.edx, c1.ecx, c1.ebx), (0xC6, 0, 90, 0x10));
        assert_eq!(
            c1.colors,
            [-16_231_995, -16_231_995, -16_115_110, -16_115_110]
        );
        let c2 = &colors[2];
        assert_eq!((c2.eax, c2.edx, c2.ecx, c2.ebx), (0xC6, 90, 90, 0x10));
        assert_eq!(
            c2.colors,
            [-16_115_110, -16_115_110, -16_231_995, -16_231_995]
        );
        let c3 = &colors[3];
        assert_eq!((c3.eax, c3.edx, c3.ecx, c3.ebx), (0x80, -8, 0x10, 0x52));
        assert_eq!(c3.colors, [-16_231_995; 4]);
        assert_eq!(lines[0].eax, 0x10);
        assert_eq!(lines[0].edx, 0xC6);
        assert_eq!(lines[0].ebx, -8);
        assert_eq!(lines[1].eax, 0x14);
        assert_eq!(lines[1].edx, 0xC0);
        assert_eq!(lines[1].ebx, -14);
        assert_eq!(lines[2].eax, 0x18);
        assert_eq!(lines[2].edx, 0xC6);
        assert_eq!(lines[2].ebx, 0xB4);
    }

    #[test]
    fn upgrade8_sub_4f2e40_posts_descriptor_flushes_and_delays() {
        let mut calls = Vec::new();
        let ret = sub_4f2e40_upgrade(|call| {
            calls.push(call);
            0x99
        });
        assert_eq!(ret, 0x99);
        assert_eq!(calls.len(), 3);
        match &calls[0] {
            Sub4f2e40Call::Post {
                eax,
                edx,
                ecx,
                descriptor,
            } => {
                assert_eq!((*eax, *edx, *ecx), (0x824444, 0x0012_FF00, 0));
                assert_eq!(descriptor[0], 0);
                assert_eq!(descriptor[1], 0x004F_2EC0);
                assert_eq!(descriptor[4], 31);
                assert_eq!(descriptor[5], 0);
                assert_eq!(descriptor[6], 1);
            }
            other => panic!("unexpected first call {other:?}"),
        }
        assert_eq!(
            calls[1],
            Sub4f2e40Call::Flush {
                eax: 0x824444,
                edx: 0x8C
            }
        );
        assert_eq!(
            calls[2],
            Sub4f2e40Call::Delay {
                eax: 0x824448,
                edx: 0x8C,
                ecx: 0
            }
        );
    }

    #[test]
    fn upgrade8_sub_518bd0_name_pointer_branch_and_event_pump_tail() {
        let mut mapped = Vec::new();
        let mut state = Sub518bd0State::default();
        let mut register = None;
        let mut ret = sub_518bd0_upgrade(
            Some("lobby"),
            &mut state,
            |id| {
                mapped.push(id);
                0x2222
            },
            |call| register = Some(call),
            0xAAAA_BBBB,
            9,
            |edx, ebx| {
                assert_eq!(edx, 0xAAAA_BBBB);
                assert_eq!(ebx, 4);
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(mapped, vec![0x2FD]);
        assert_eq!(state.field_8528cc, SUB_518BD0_NAME_BUFFER);
        assert_eq!(state.field_8528d0, 0x2222);
        assert_eq!(&state.name[..5], b"lobby");
        assert_eq!(state.byte_852927, 0);
        let call = register.unwrap();
        assert_eq!((call.eax, call.ebx), (1, 1));
        assert_eq!(call.edx_global, 0x8528CC);
        assert_eq!(call.ecx_global, 0x8528D0);
        assert_eq!(call.field_8528cc, SUB_518BD0_NAME_BUFFER);
        assert_eq!(call.field_8528d0, 0x2222);
        assert_eq!(call.stack, [0, 0, 0, 0x0051_8C70]);

        let mut mapped = Vec::new();
        let mut state = Sub518bd0State::default();
        let ret = sub_518bd0_upgrade(
            None,
            &mut state,
            |id| {
                mapped.push(id);
                if id == 0x216 {
                    0x1111
                } else {
                    0x2222
                }
            },
            |_| {},
            1,
            3,
            |_, _| 0,
        );
        assert_eq!(ret, 0);
        assert_eq!(mapped, vec![0x216, 0x2FD]);
        assert_eq!(state.field_8528cc, 0x1111);
        assert_eq!(state.field_8528d0, 0x2222);
    }

    #[test]
    fn upgrade8_sub_5226d0_cache_hit_ignores_absent_entries_and_builds_art_path() {
        let entries = [
            Sub5226d0Entry {
                present: false,
                key: 7,
                value: 70,
            },
            Sub5226d0Entry {
                present: true,
                key: 8,
                value: 80,
            },
            Sub5226d0Entry {
                present: true,
                key: 7,
                value: 77,
            },
        ];
        let mut prefix_calls = Vec::new();
        let mut loaded = None;
        let value = sub_5226d0_upgrade(
            7,
            &entries,
            "HayBaleX",
            |kind| {
                prefix_calls.push(kind);
                "data\\".to_string()
            },
            |path, edx| {
                loaded = Some((path.to_string(), edx));
                0x1234
            },
        );
        assert_eq!(value, 77);
        assert!(prefix_calls.is_empty());
        assert!(loaded.is_none());

        let absent = [Sub5226d0Entry {
            present: true,
            key: 8,
            value: 80,
        }];
        let value = sub_5226d0_upgrade(
            7,
            &absent,
            "HayBaleX",
            |kind| {
                prefix_calls.push(kind);
                "data\\".to_string()
            },
            |path, edx| {
                loaded = Some((path.to_string(), edx));
                0x5678
            },
        );
        assert_eq!(value, 0x5678);
        assert_eq!(prefix_calls, vec![3]);
        assert_eq!(loaded, Some(("data\\HayBaleX.art".to_string(), 0x10)));
    }

    #[test]
    fn upgrade8_sub_522f70_float_arguments_qword_copy_and_pointer_return() {
        let mut delay = None;
        let mut consume = None;
        let mut out = [0u32; 2];
        let ret = sub_522f70_upgrade(
            0x1111,
            0x2222,
            |eax, edx, ecx| delay = Some((eax, edx, ecx)),
            |eax, out1, out2| {
                assert_eq!(eax, 0x2222);
                *out1 = 1.25;
                *out2 = -2.5;
            },
            |eax, v7, v6| consume = Some((eax, v7, v6)),
            |qword| {
                qword[0] = 0xDEAD_BEEF;
                qword[1] = 0xCAFE_F00D;
            },
            &mut out,
        );
        assert_eq!(delay, Some((0x0087_B1B4, 0x3200, 0x1111)));
        assert_eq!(consume, Some((0x2222, 1.25, -2.5)));
        assert_eq!(out, [0xDEAD_BEEF, 0xCAFE_F00D]);
        assert_eq!(ret, out.as_ptr() as usize);
    }

    #[test]
    fn upgrade8_sub_5251c0_uses_globals_edx_forward_and_returns_last_eax() {
        let mut globals = Sub5251c0Globals {
            dword_87ee44: 0x44,
            dword_87ee64: 0x64,
            dword_87ee68: 1,
            dword_87ee74: 0x77,
            dword_87ee5c: 0x88,
            dword_87ee80: 0,
        };
        let mut calls = Vec::new();
        let ret = sub_5251c0_upgrade(1, &mut globals, |eax, edx| {
            calls.push((eax, edx));
            if calls.len() == 1 {
                (0x11, 0x22)
            } else {
                (0x33, 0x44)
            }
        });
        assert_eq!(ret, 0x33);
        assert_eq!(calls, vec![(0x44, 0), (0x64, 0x22)]);
        assert_eq!(globals.dword_87ee74, 0);
        assert_eq!(globals.dword_87ee5c, 0);
        assert_eq!(globals.dword_87ee68, 0x44);
        assert_eq!(globals.dword_87ee80, 1);

        let mut globals = Sub5251c0Globals {
            dword_87ee44: 0x44,
            dword_87ee64: 0x64,
            dword_87ee68: 0,
            ..Default::default()
        };
        let mut calls = Vec::new();
        let ret = sub_5251c0_upgrade(0, &mut globals, |eax, edx| {
            calls.push((eax, edx));
            (0x55, 0x66)
        });
        assert_eq!(ret, 0x55);
        assert_eq!(calls, vec![(0x44, 0)]);
        assert_eq!(globals.dword_87ee68, 0);
        assert_eq!(globals.dword_87ee80, 0);
    }

    #[test]
    fn upgrade8_sub_52fb30_saves_precision_calls_pair_twice_and_restores() {
        let mut precision = 0x1234;
        let mut pairs = Vec::new();
        let mut sample = None;
        let mut finished = 0;
        let ret = sub_52fb30_upgrade(
            0xABCD,
            2.0,
            0x0099_8877,
            &mut precision,
            |call| pairs.push(call),
            |eax, edx, tags| {
                sample = Some((eax, edx, tags));
                1.5
            },
            || finished += 1,
        );
        assert_eq!(ret, 1.5);
        assert_eq!(precision, 0x1234);
        assert_eq!(finished, 1);
        assert_eq!(
            pairs,
            vec![
                Sub52fb30PairCall {
                    eax: 0x0099_8877,
                    ecx: 0x0099_8877,
                    edx: 2,
                    ebx: 131072,
                },
                Sub52fb30PairCall {
                    eax: 0x0099_8877,
                    ecx: 0x0099_8877,
                    edx: 3,
                    ebx: 131072,
                },
            ]
        );
        assert_eq!(sample, Some((0x0099_8877, 0xABCD, SUB_52FB30_STACK_TAGS)));
        assert_eq!(SUB_52FB30_STACK_TAGS, [0x10, 0x0C, 0x14, 0x18]);
    }

    #[test]
    fn upgrade8_sub_53c910_null_returns_pointer_plus_40_and_forwards_ecx() {
        assert_eq!(sub_53c910_upgrade(None, 5, |_, _, _| (0, 0)), 0x28);

        let mut record = [0u8; 76];
        record[0..4].copy_from_slice(&0xAABB_CCDDu32.to_le_bytes());
        record[75] = 1;
        let mut calls = Vec::new();
        let ret = sub_53c910_upgrade(Some(&mut record), 0x2222, |eax, edx, ecx| {
            calls.push((eax, edx, ecx));
            if calls.len() == 1 {
                (0x11, 0x3333)
            } else {
                (0x44, 0x55)
            }
        });
        assert_eq!(ret, 0x44);
        assert_eq!(record[0..4], [0, 0, 0, 0]);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, 0x008A_F2D0);
        assert_eq!(calls[0].1, record.as_ptr() as usize as i32);
        assert_eq!(calls[0].2, 0x2222);
        assert_eq!(calls[1].0, 0x008A_F090);
        assert_eq!(calls[1].1, calls[0].1);
        assert_eq!(calls[1].2, 0x3333);

        let mut record = [0u8; 76];
        let mut calls = 0;
        let ptr = record.as_ptr() as usize as i32;
        let ret = sub_53c910_upgrade(Some(&mut record), 0, |_, _, _| {
            calls += 1;
            (0x11, 0x22)
        });
        assert_eq!(calls, 1);
        assert_eq!(ret, ptr.wrapping_add(0x28));
    }

    #[test]
    fn upgrade8_sub_548230_zeroes_tail_args_and_stores_index_and_callback() {
        let mut a1 = 0;
        let mut table = [0i32; 24];
        let mut callback = 0;
        let mut tail = None;
        let ret = sub_548230_upgrade(
            true,
            0x2222,
            || 5,
            &mut a1,
            &mut table,
            &mut callback,
            |eax, edx, ebx| {
                tail = Some((eax, edx, ebx));
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(a1, 5);
        assert_eq!(&table[15..17], &[0x2222, 0x2222]);
        assert_eq!(callback, 0x0054_A8AC);
        assert_eq!(tail, Some((0x2222, 0x2222, 5)));

        let mut a1 = 0;
        let mut table = [0i32; 24];
        let mut callback = 0;
        let mut called = false;
        let ret = sub_548230_upgrade(
            false,
            1,
            || {
                called = true;
                0
            },
            &mut a1,
            &mut table,
            &mut callback,
            |_, _, _| 0,
        );
        assert_eq!(ret, -10);
        assert!(!called);
        assert_eq!(callback, 0);
    }

    #[test]
    fn upgrade8_sub_549ee8_writes_a2_reads_record_and_replaces_negative_tail() {
        assert_eq!(sub_549ee8_record_offset(-2), -88);
        assert_eq!(sub_549ee8_record_offset(3), 132);

        let mut record = [0u32; 11];
        record[1] = 0x1234;
        record[2] = 0xFFFF_FFFF;
        record[7] = 10;
        record[8] = 3;
        let mut a2 = [0u32; 4];
        a2[2] = 7;
        let mut transform = None;
        let ret = sub_549ee8_upgrade(
            0x7777,
            &mut a2,
            &mut record,
            |eax, edx| {
                transform = Some((eax, edx));
                0x55
            },
            0x0099,
        );
        assert_eq!(ret, 1);
        assert_eq!(a2[0], 0x1234);
        assert_eq!(record[7], 17);
        assert_eq!(record[8], 4);
        assert_eq!(record[3], 0x55);
        assert_eq!(record[2], 0x55);
        assert_eq!(transform, Some((0x7777, 0x0099)));

        let mut record = [0u32; 11];
        record[1] = 9;
        record[2] = 5;
        let mut a2 = [0u32; 4];
        a2[2] = 3;
        let _ = sub_549ee8_upgrade(1, &mut a2, &mut record, |_, _| 0x77, 0);
        assert_eq!(a2[0], 9);
        assert_eq!(record[2], 5);
        assert_eq!(record[3], 0x77);
    }

    #[test]
    fn upgrade8_sub_54dac0_passes_bsearch_key_base_count_width_and_comparator() {
        let calls = std::cell::RefCell::new(Vec::new());
        let mut critical = 0;
        let ret = sub_54dac0_upgrade(
            0x1234,
            &mut critical,
            9,
            || {
                calls.borrow_mut().push("init");
                0x7777
            },
            |cs| {
                calls
                    .borrow_mut()
                    .push(if cs == 0x7777 { "enter" } else { "bad" })
            },
            |key, base, count, width, comparator| {
                assert_eq!(
                    (key, base, count, width, comparator),
                    (0x1234, 0x009E_90B0, 9, 8, 0x0054_DAB0)
                );
                calls.borrow_mut().push("bsearch");
                Some(0x8888)
            },
            |cs| {
                calls
                    .borrow_mut()
                    .push(if cs == 0x7777 { "leave" } else { "bad" })
            },
        );
        assert_eq!(ret, 0x8888);
        assert_eq!(*calls.borrow(), vec!["init", "enter", "bsearch", "leave"]);
        assert_eq!(critical, 0x7777);

        let mut critical = 0x7777;
        let mut init = false;
        let ret = sub_54dac0_upgrade(
            1,
            &mut critical,
            9,
            || {
                init = true;
                0
            },
            |_| {},
            |_, _, _, _, _| None,
            |_| {},
        );
        assert_eq!(ret, 0);
        assert!(!init);
    }

    #[test]
    fn upgrade8_sub_557510_disabled_returns_entry_eax_and_alternates_objects() {
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_557510_upgrade(
            false,
            0x1234,
            |poll, edx| {
                events.borrow_mut().push((poll, edx));
                1
            },
            || {},
        );
        assert_eq!(ret, 0x1234);
        assert!(events.borrow().is_empty());

        let mut responses = vec![
            (Sub557510Poll::First, 2),
            (Sub557510Poll::First, 0),
            (Sub557510Poll::Second, 5),
            (Sub557510Poll::Second, 0),
        ]
        .into_iter();
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_557510_upgrade(
            true,
            0x1234,
            |poll, edx| {
                events.borrow_mut().push((poll, edx));
                responses.next().unwrap_or((poll, 0)).1
            },
            || events.borrow_mut().push((Sub557510Poll::First, 0xDEAD)),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                (Sub557510Poll::First, 0),
                (Sub557510Poll::First, 0xDEAD),
                (Sub557510Poll::First, 0),
                (Sub557510Poll::Second, 0),
                (Sub557510Poll::First, 0xDEAD),
                (Sub557510Poll::Second, 0),
            ]
        );
    }

    #[test]
    fn upgrade8_sub_55b700_maps_provider_result_and_returns_allocated_object() {
        let calls = std::cell::RefCell::new(Vec::new());
        let mut out = [0u32; 5];
        let ptr = sub_55b700_upgrade(
            0xA1,
            0xA2,
            0x5555,
            |size, context| {
                calls
                    .borrow_mut()
                    .push(format!("alloc({size},{context:#x})"));
                0x2000
            },
            |a1, a2_arg| {
                calls
                    .borrow_mut()
                    .push(format!("field12({a1:#x},{a2_arg:#x})"));
                0x111
            },
            || {
                calls.borrow_mut().push("provider".to_string());
                0x222
            },
            |value| {
                calls.borrow_mut().push(format!("map({value:#x})"));
                0x333
            },
            |a, b, c, d, e| {
                calls
                    .borrow_mut()
                    .push(format!("factory({a:#x},{b:#x},{c:#x},{d:#x},{e})"));
                0x444
            },
            &mut out,
        );
        assert_eq!(ptr, 0x2000);
        assert_eq!(out, [0xA1, 0xA2, 0x222, 0x111, 0x444]);
        assert_eq!(
            *calls.borrow(),
            vec![
                "alloc(20,0x5555)",
                "field12(0xa1,0xa2)",
                "provider",
                "map(0x222)",
                "factory(0x111,0x111,0x222,0x333,0)",
            ]
        );
    }

    #[test]
    fn upgrade8_sub_55ce20_name_gate_lookup_out_params_and_result_store() {
        let mut out = 0;
        let mut lookups = Vec::new();
        let ret = sub_55ce20_upgrade(
            "name",
            0xCAFE,
            "other",
            0x77,
            0x88,
            |_, _, _, _, _| {
                lookups.push("unexpected");
                true
            },
            |_| 9,
            &mut out,
        );
        assert_eq!(ret, 1);
        assert!(lookups.is_empty());

        let mut calls = Vec::new();
        let ret = sub_55ce20_upgrade(
            "name",
            0xCAFE,
            "name",
            0x77,
            0x88,
            |context, key, v6, zero, v7| {
                calls.push((context, key, *v6, zero, v7.len()));
                *v6 = 0x1234;
                v7[0] = 0x9999;
                false
            },
            |_| 5,
            &mut out,
        );
        assert_eq!(ret, 0);
        assert_eq!(out, 0);
        assert_eq!(calls, vec![(0xCAFE, 0x77, 0, 0, 6)]);

        let mut calls = Vec::new();
        let ret = sub_55ce20_upgrade(
            "name",
            0xCAFE,
            "name",
            0x77,
            0x88,
            |context, key, _, _, _| {
                calls.push((context, key));
                true
            },
            |payload| {
                assert_eq!(payload, 0x88);
                0x55
            },
            &mut out,
        );
        assert_eq!(ret, 0);
        assert_eq!(out, 0x55);
        assert_eq!(calls, vec![(0xCAFE, 0x77)]);

        let mut out = 99;
        let ret = sub_55ce20_upgrade("name", 1, "", 2, 3, |_, _, _, _, _| false, |_| 0, &mut out);
        assert_eq!(ret, 1);
        assert_eq!(out, 99);
    }

    #[test]
    fn upgrade8_sub_55de60_slot_math_writes_byte17_and_returns_notify_value() {
        let mut slots = [Sub55de60Slot::default(); 32];
        let mut lookup = None;
        let mut notified = None;
        let ret = sub_55de60_upgrade(
            0x23,
            0x1000,
            0x1234,
            &mut slots,
            |eax, edx, ecx| {
                lookup = Some((eax, edx, ecx));
                Some(4)
            },
            |index, slot| {
                notified = Some((index, slot.byte_17));
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(lookup, Some((0x1154, 0x0055_CEB0, 0x1234)));
        assert_eq!(slots[4].byte_17, 0x34);
        assert_eq!(notified, Some((4, 0x34)));

        let mut slots = [Sub55de60Slot::default(); 32];
        let mut called = false;
        assert_eq!(
            sub_55de60_upgrade(
                1,
                0,
                9,
                &mut slots,
                |_, _, _| {
                    called = true;
                    None
                },
                |_, _| 0
            ),
            0
        );
        assert!(!called);
        assert_eq!(
            sub_55de60_upgrade(1, 0x1000, 9, &mut slots, |_, _, _| None, |_, _| 0),
            0
        );
    }

    #[test]
    fn upgrade8_sub_5662ac_context_selection_callback_and_head_clear() {
        let mut contexts = vec![
            Sub5662acContext {
                head: 0xAA,
                word_0c: -1,
                callback_1c: None,
                slots: [0; 8],
            },
            Sub5662acContext {
                head: 0xBB,
                word_0c: 2,
                callback_1c: Some(0x0040_1010),
                slots: [10, 11, 12, 13, 14, 15, 16, 17],
            },
        ];
        let mut calls = Vec::new();
        let ret = sub_5662ac_upgrade(true, 0, &[1], &mut contexts, |call| calls.push(call));
        assert_eq!(ret, 0);
        assert_eq!(contexts[0].head, 0xAA);
        assert_eq!(contexts[1].head, -1);
        assert_eq!(
            calls,
            vec![
                Sub5662acCall::Sub54b904 { ecx: 1 },
                Sub5662acCall::Sub54b010 { eax: 0xBB },
                Sub5662acCall::Sub5661f0 {
                    eax: 0,
                    ecx: 1,
                    edx: 0,
                    ebx: 0x7FFF_FFFF,
                },
                Sub5662acCall::Callback {
                    target: 0x0040_1010,
                    eax: 12,
                    ecx: 1,
                },
                Sub5662acCall::Sub54b91c,
            ]
        );

        let mut contexts = vec![Sub5662acContext {
            head: 0xAA,
            word_0c: 1,
            callback_1c: None,
            slots: [0; 8],
        }];
        let mut calls = Vec::new();
        let _ = sub_5662ac_upgrade(true, 0, &[0], &mut contexts, |call| calls.push(call));
        assert!(calls
            .iter()
            .all(|c| !matches!(c, Sub5662acCall::Callback { .. })));
        assert_eq!(contexts[0].head, -1);
        assert_eq!(
            sub_5662ac_upgrade(false, 0, &[0], &mut contexts, |_| {}),
            -10
        );
    }

    #[test]
    fn upgrade8_sub_568500_runs_first_callback_and_overrides_install_result() {
        let mut first = Vec::new();
        let mut install = Vec::new();
        let mut installed = [0u32; 3];
        let ret = sub_568500_upgrade(
            0x9999,
            0x10,
            0x20,
            0x7B,
            |a1, a, b| {
                first.push((a1, a, b));
                0x11
            },
            |word, a, b, c| {
                install.push((word, a, b, c));
                0x22
            },
            &mut installed,
        );
        assert_eq!(ret, 0x22);
        assert_eq!(first, vec![(0x9999, 0x10, 0x20)]);
        assert_eq!(install, vec![(0x7B, 0x54B488, 0x54B4AC, 0x54B4F4)]);
        assert_eq!(installed, [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4]);

        let mut first = Vec::new();
        let mut install_called = false;
        let mut installed = [0u32; 3];
        let ret = sub_568500_upgrade(
            0,
            0x10,
            0x20,
            0x7B,
            |a1, a, b| {
                first.push((a1, a, b));
                0x11
            },
            |_, _, _, _| {
                install_called = true;
                0x22
            },
            &mut installed,
        );
        assert_eq!(ret, 0x11);
        assert_eq!(first, vec![(0, 0x10, 0x20)]);
        assert!(!install_called);
        assert_eq!(installed, [0; 3]);
    }

    #[test]
    fn upgrade8_sub_568ba0_runs_two_shift_divisions_and_stores_first_in_a3() {
        let mut shift_calls = Vec::new();
        let mut a3 = 0;
        let mut first_q = Vec::new();
        let mut second_q = Vec::new();
        let ret = sub_568ba0_upgrade(
            -0x1234,
            7,
            |value, amount| {
                shift_calls.push((value, amount));
                (0x0001_0000, 0xFFFF_FFFF)
            },
            |lo, hi, div| {
                first_q.push((lo, hi, div));
                0x99
            },
            |lo, hi, div| {
                second_q.push((lo, hi, div));
                0x77
            },
            &mut a3,
        );
        assert_eq!(ret, 0x77);
        assert_eq!(a3, 0x99);
        assert_eq!(shift_calls, vec![(-0x1234, 16), (-0x1234, 16)]);
        assert_eq!(first_q, vec![(0x0001_0000, 0xFFFF_FFFF, 7)]);
        assert_eq!(second_q, vec![(0x0001_0000, 0xFFFF_FFFF, 7)]);
    }

    #[test]
    fn upgrade8_sub_56da50_copy_args_small_gate_reload_and_entry_eax() {
        let base = Sub56da50State {
            dword_5c7150: 1,
            dword_5c70b8: 0,
            dword_5c70b4: 0,
            byte_5c448c: 9,
            dword_5c70cc: 0xCC,
            dword_5c712c: 0x5000,
        };
        let mut copy = None;
        let mut ret = sub_56da50_upgrade(
            0xEC,
            0x1111,
            &base,
            |args| {
                copy = Some(args);
                0x33
            },
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0x33);
        assert_eq!(
            copy,
            Some(Sub56da50CopyArgs {
                eax: 0x005C_70D4,
                edx: 0x5000,
                ebx: 64,
                ecx: 0xEC,
            })
        );

        let small = Sub56da50State {
            byte_5c448c: 8,
            ..base
        };
        let mut small_args = None;
        let ret = sub_56da50_upgrade(
            0xEC,
            0x1111,
            &small,
            |_| 0x33,
            |eax, edx| {
                small_args = Some((eax, edx));
                0x44
            },
            |_| unreachable!(),
        );
        assert_eq!(ret, 0x44);
        assert_eq!(small_args, Some((0x5000, 0x5040)));

        let reload = Sub56da50State {
            dword_5c7150: 0,
            dword_5c70b8: 1,
            dword_5c70b4: 4,
            dword_5c70cc: 0xCC,
            ..base
        };
        let mut reload_arg = None;
        let ret = sub_56da50_upgrade(
            0,
            0,
            &reload,
            |_| unreachable!(),
            |_, _| unreachable!(),
            |eax| {
                reload_arg = Some(eax);
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(reload_arg, Some(0xCC));

        let none = Sub56da50State {
            dword_5c7150: 0,
            dword_5c70b8: 0,
            dword_5c70b4: 4,
            ..base
        };
        let ret = sub_56da50_upgrade(
            0,
            0xCAFE,
            &none,
            |_| unreachable!(),
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0xCAFE);
    }

    #[test]
    fn upgrade8_sub_56f970_preserves_ensure_result_field_order_and_alloc_args() {
        let mut owner = 0;
        let mut ensure_calls = Vec::new();
        let mut alloc = None;
        let mut push = None;
        let ret = sub_56f970_upgrade(
            &mut owner,
            0xAA,
            0xBB,
            0xCC,
            0x1234,
            |owner| {
                ensure_calls.push(*owner);
                *owner = 0x1111;
                7
            },
            |name, size, context| {
                alloc = Some((name.to_string(), size, context));
                0x2222
            },
            |head, node, fields| push = Some((head, node, fields)),
        );
        assert_eq!(ret, 7);
        assert_eq!(ensure_calls, vec![0]);
        assert_eq!(owner, 0x1111);
        assert_eq!(alloc, Some(("LAYER".to_string(), 16, 0x1234)));
        assert_eq!(push, Some((0x1111, 0x2222, [0xAA, 0xCC, 0xBB])));

        let mut owner = 0x3333;
        let mut ensure_called = false;
        let ret = sub_56f970_upgrade(
            &mut owner,
            1,
            2,
            3,
            0x1234,
            |_| {
                ensure_called = true;
                0
            },
            |_, _, _| 0x4444,
            |_, _, _| {},
        );
        assert_eq!(ret, 1);
        assert!(!ensure_called);

        let mut owner = 0;
        let mut alloc_called = false;
        let ret = sub_56f970_upgrade(
            &mut owner,
            1,
            2,
            3,
            0x1234,
            |_| 0,
            |_, _, _| {
                alloc_called = true;
                0
            },
            |_, _, _| {},
        );
        assert_eq!(ret, 0);
        assert!(!alloc_called);
    }

    #[test]
    fn upgrade8_sub_574090_cleanup_hooks_byte_branch_and_tail_registers() {
        let mut calls = Vec::new();
        let ret = sub_574090_upgrade(true, true, 0x1000, 0x7F, 0x2000, 0x99, |call| {
            calls.push(call);
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(
            calls,
            vec![
                Sub574090Call::Sub574040,
                Sub574090Call::Sub550c30 { eax: 0x009E_D650 },
                Sub574090Call::Sub574000 {
                    eax: 0x1000,
                    edx: 0x7F,
                    ecx: 0x99,
                },
            ]
        );

        let mut calls = Vec::new();
        let ret = sub_574090_upgrade(false, false, 0x1000, 0xFF, 0x2000, 0x99, |call| {
            calls.push(call);
            0x77
        });
        assert_eq!(ret, 0x77);
        assert_eq!(
            calls,
            vec![Sub574090Call::Sub550a80 {
                eax: 0x009E_D650,
                edx: 0x2000,
                ebx: 0x1000,
            }]
        );

        assert_eq!(sub_574090_upgrade(false, false, 0, 0, 0, 0, |_| 0x11), 1);
        assert_eq!(sub_574090_upgrade(false, false, 0x10, 0, 0, 0, |_| 0x11), 1);
    }

    #[test]
    fn upgrade8_sub_574c70_retry_uses_literal_and_double_tick() {
        let mut probes = Vec::new();
        let mut works = Vec::new();
        let ret = sub_574c70_upgrade(
            0xABCD,
            "serial1",
            0x1000,
            |a1, text| {
                probes.push((a1, text.to_string()));
                probes.len() < 3
            },
            |a1, edx| {
                works.push((a1, edx));
                if works.len() == 1 {
                    0
                } else {
                    0x77
                }
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            probes,
            vec![
                (0xABCD, "serial1".to_string()),
                (0xABCD, "ATE1Q0X4".to_string())
            ]
        );
        assert_eq!(works, vec![(0xABCD, 0x2000), (0xABCD, 0x2000)]);

        let mut probes = 0;
        let ret = sub_574c70_upgrade(
            1,
            "x",
            4,
            |_, _| {
                probes += 1;
                true
            },
            |_, _| 0x55,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(probes, 1);

        let ret = sub_574c70_upgrade(1, "x", 4, |_, _| false, |_, _| 0);
        assert_eq!(ret, -2);

        let mut probe_texts = Vec::new();
        let ret = sub_574c70_upgrade(
            1,
            "x",
            4,
            |_, text| {
                probe_texts.push(text.to_string());
                probe_texts.len() == 1
            },
            |_, _| 0,
        );
        assert_eq!(ret, -2);
        assert_eq!(probe_texts, vec!["x".to_string(), "ATE1Q0X4".to_string()]);
    }

    #[test]
    fn upgrade8_sub_575dd0_last_error_createfile_block_and_attach_condition() {
        let mut occupied = [false; 16];
        let events = std::cell::RefCell::new(Vec::new());
        let mut args = None;
        sub_575dd0_upgrade(
            &mut occupied,
            3,
            0x1234,
            |code| events.borrow_mut().push(format!("last_error({code})")),
            |a| {
                args = Some(a.clone());
                0xAAAA
            },
            |index, handle| {
                events
                    .borrow_mut()
                    .push(format!("attach({index},{handle:#x})"))
            },
        );
        assert_eq!(*events.borrow(), vec!["last_error(0)", "attach(3,0xaaaa)"]);
        assert!(occupied[3]);
        let args = args.unwrap();
        assert_eq!(args.path, "\\\\.\\COM4");
        assert_eq!(args.desired_access, 0xC000_0000);
        assert_eq!(args.share_mode, 0x1234);
        assert_eq!(args.security_attributes, 0x1234);
        assert_eq!(args.disposition, 3);
        assert_eq!(args.flags_and_attributes, 0x4000_0080);
        assert_eq!(args.template, 0x1234);

        let events = std::cell::RefCell::new(Vec::new());
        let mut create_called = false;
        sub_575dd0_upgrade(
            &mut occupied,
            3,
            0,
            |code| events.borrow_mut().push(format!("last_error({code})")),
            |_| {
                create_called = true;
                1
            },
            |_, _| events.borrow_mut().push("attach".to_string()),
        );
        assert_eq!(*events.borrow(), vec!["last_error(0)"]);
        assert!(!create_called);

        let mut occupied = [false; 16];
        let mut attached = false;
        sub_575dd0_upgrade(
            &mut occupied,
            0,
            0,
            |_| {},
            |_| u32::MAX,
            |_, _| attached = true,
        );
        assert!(!attached);
        assert!(!occupied[0]);
    }

    #[test]
    fn upgrade8_sub_576180_lazy_lock_wraps_valid_lookup_and_miss_paths() {
        let mut lock = 0;
        let mut table = [0u32; 16];
        table[2] = 0x9000;
        let mut fields = [0i32; 16];
        fields[2] = 0x55;
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_576180_upgrade(
            2,
            &mut lock,
            &table,
            &fields,
            || {
                events.borrow_mut().push("init");
                0x777
            },
            |cs| {
                events
                    .borrow_mut()
                    .push(if cs == 0x777 { "enter" } else { "bad" })
            },
            |cs| {
                events
                    .borrow_mut()
                    .push(if cs == 0x777 { "leave" } else { "bad" })
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(*events.borrow(), vec!["init", "enter", "leave"]);

        let ret = sub_576180_upgrade(
            2,
            &mut lock,
            &table,
            &fields,
            || {
                events.borrow_mut().push("unexpected_init");
                0
            },
            |_| {},
            |_| {},
        );
        assert_eq!(ret, 0x55);

        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_576180_upgrade(
            2,
            &mut lock,
            &table,
            &fields,
            || 0,
            |_| events.borrow_mut().push("enter"),
            |_| events.borrow_mut().push("leave"),
        );
        assert_eq!(ret, 0x55);
        assert_eq!(*events.borrow(), vec!["enter", "leave"]);

        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_576180_upgrade(
            -1,
            &mut lock,
            &table,
            &fields,
            || 0,
            |_| events.borrow_mut().push("enter"),
            |_| events.borrow_mut().push("leave"),
        );
        assert_eq!(ret, 0);
        assert_eq!(*events.borrow(), vec!["enter", "leave"]);

        let ret = sub_576180_upgrade(0, &mut lock, &table, &fields, || 0, |_| {}, |_| {});
        assert_eq!(ret, 0);
    }

    #[test]
    fn upgrade8_sub_556230_atexit_lock_spawn_and_destroy_paths() {
        let mut state = Sub556230State {
            lock_9ea9e4: 0,
            dword_5c487c: 9,
        };
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_556230_upgrade(
            &mut state,
            |eax, ebx| events.borrow_mut().push(format!("atexit({eax:#x},{ebx})")),
            || {
                events.borrow_mut().push("make_lock".to_string());
                0x777
            },
            |lock| events.borrow_mut().push(format!("enter({lock:#x})")),
            |args| {
                events.borrow_mut().push(format!(
                    "spawn({:#x},{},{},{},{:#x})",
                    args.eax, args.edx, args.ecx, args.ebx, args.arg_tag
                ));
                0x55
            },
            |lock| events.borrow_mut().push(format!("leave({lock:#x})")),
            |lock| {
                events.borrow_mut().push(format!("destroy({lock:#x})"));
                0
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(state.lock_9ea9e4, 0x777);
        assert_eq!(state.dword_5c487c, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "atexit(0x5561e0,1)",
                "make_lock",
                "enter(0x777)",
                "spawn(0x556160,0,-1,1,0x9ea9d0)",
                "leave(0x777)",
            ]
        );

        let mut state = Sub556230State {
            lock_9ea9e4: 0,
            dword_5c487c: 9,
        };
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_556230_upgrade(
            &mut state,
            |_, _| events.borrow_mut().push("atexit"),
            || {
                events.borrow_mut().push("make_lock");
                0x888
            },
            |_| events.borrow_mut().push("enter"),
            |_| {
                events.borrow_mut().push("spawn");
                0
            },
            |_| events.borrow_mut().push("leave"),
            |lock| {
                events
                    .borrow_mut()
                    .push(if lock == 0x888 { "destroy" } else { "bad" });
                0x66
            },
        );
        assert_eq!(ret, 0x66);
        assert_eq!(state.lock_9ea9e4, 0);
        assert_eq!(
            *events.borrow(),
            vec!["atexit", "make_lock", "enter", "spawn", "destroy"]
        );
    }
}
