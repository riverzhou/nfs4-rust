//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade18.md`.
//!
//! Every row covered here has a retail address lower than `0x004D0000`.
//! Each model was re-derived from `re/decompiled/all/*.c` together with the
//! instruction stream in `re/ida/bin/nfs4.exe.i64` (image base `0x400000`).
//! The old partial entries stopped at the C-visible arithmetic; these models
//! also pin the register-only arguments, hidden register inputs, call order,
//! post-call register use, callback arguments and the real return values.

#![allow(dead_code)]

use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 0x00465380 -- parse the BT index, publish both counters and return 18
// ---------------------------------------------------------------------------

pub const SUB_465380_PREPARE: u32 = 0x0049_2520;
pub const SUB_465380_MARKER_ADDR: u32 = 0x0059_3EBF;
pub const SUB_465380_MARKER: &str = "mainCr";
pub const SUB_465380_FORMAT_ADDR: u32 = 0x0059_3EC6;
pub const SUB_465380_FORMAT: &str = "BT%d";
pub const DWORD_68AB08: u32 = 0x0068_AB08;
pub const DWORD_7C4CE0: u32 = 0x007C_4CE0;

/// `sub_465380`: `EAX` at entry is the object pointer.  The function first
/// calls `sub_492520(EAX = "mainCr")`, then invokes the cdecl
/// `sscanf_(*(a1+24), "BT%d", &v3)`.  The `v3` stack slot is **not**
/// initialised and the return value of `sscanf_` is ignored, so a failed scan
/// keeps whatever was already in that slot.  Both globals are written from
/// that slot and the function always returns 18.  `scan_bt` receives the
/// source string, the format string and the pre-existing slot value; `None`
/// means the scan did not overwrite the slot.
pub fn sub_465380_upgrade(
    field_24: &str,
    stack_v3_initial: i32,
    mut prepare: impl FnMut(u32),
    mut scan_bt: impl FnMut(&str, &str, i32) -> Option<i32>,
    dword_68ab08: &mut i32,
    dword_7c4ce0: &mut i32,
) -> u32 {
    prepare(SUB_465380_MARKER_ADDR);
    let v3 = scan_bt(field_24, SUB_465380_FORMAT, stack_v3_initial).unwrap_or(stack_v3_initial);
    *dword_68ab08 = v3;
    *dword_7c4ce0 = v3.wrapping_add(1);
    18
}

// ---------------------------------------------------------------------------
// 0x0042E0B0 -- pick entry id 16 or 17 and forward it to sub_42CDF0
// ---------------------------------------------------------------------------

pub const SUB_42CDF0: u32 = 0x0042_CDF0;
pub const DWORD_5AEBF4: u32 = 0x005A_EBF4;

/// `sub_42E0B0`: when `dword_5AEBF4 == 0` the incoming `EAX` is returned
/// untouched and no call is made.  Otherwise `EAX` becomes 17 only when the
/// incoming value is non-zero **and** `dword_7C4BEC == 1`; every other path
/// passes 16 to `sub_42CDF0` and returns that callee's `EAX`.
pub fn sub_42e0b0_upgrade(
    enabled: u32,
    dword_7c4bec: u32,
    result: u32,
    call_sub_42cdf0: impl FnOnce(u32) -> u32,
) -> u32 {
    if enabled == 0 {
        return result;
    }
    let id = if result != 0 && dword_7c4bec == 1 {
        17
    } else {
        16
    };
    call_sub_42cdf0(id)
}

// ---------------------------------------------------------------------------
// 0x00488B40 -- 92-byte table row and signed offset lookup
// ---------------------------------------------------------------------------

pub const SUB_488B40_TABLE: u32 = 0x005B_7A18;
pub const SUB_488B40_STRIDE: u32 = 92;
pub const SUB_488B40_INDEX_OFFSET: u32 = 0xB0;
pub const SUB_488B40_SECOND_OFFSET: u32 = 4;
pub const SUB_488B40_PAYLOAD_OFFSET: u32 = 0x4C;
pub const SUB_488B40_INVALID_SECOND: i32 = -1;
pub const SUB_488B40_ERROR: u32 = 15;
pub const SUB_535480: u32 = 0x0053_5480;

/// One 92-byte row of the `off_5B7A18` table.  `second` is the dword at
/// row+4 (also passed as `EAX` to `sub_535480`, which turns it into the i16
/// stored at `EDX`); `payload_ptr` is the dword at row+0x4C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub488b40Row {
    pub second: i32,
    pub payload_ptr: u32,
}

/// `sub_488B40`: index row `a1+0xB0` with stride 92 (`23` pointers).
/// `row+4 == -1` returns literal 15 and never calls the resolver.  Otherwise
/// `resolve(row+4)` models `sub_535480(EAX=row+4, EDX=&i16, EBX=&i16)` and
/// the result is `payload_ptr + sign_extended(i16)` with 32-bit wrapping.
pub fn sub_488b40_upgrade(
    table_index: u32,
    rows: &[Sub488b40Row],
    mut resolve: impl FnMut(i32) -> i16,
) -> u32 {
    let Some(row) = rows.get(table_index as usize) else {
        return SUB_488B40_ERROR;
    };
    if row.second == SUB_488B40_INVALID_SECOND {
        return SUB_488B40_ERROR;
    }
    let offset = resolve(row.second) as i32;
    (row.payload_ptr as i32).wrapping_add(offset) as u32
}

// ---------------------------------------------------------------------------
// 0x0046CE10 -- ordered optional callbacks with the second return as result
// ---------------------------------------------------------------------------

pub const SUB_46CA20: u32 = 0x0046_CA20;
pub const DWORD_9E7FDC: u32 = 0x009E_7FDC;
pub const DWORD_9E7FF0: u32 = 0x009E_7FF0;
pub const DWORD_9E7FE0: u32 = 0x009E_7FE0;
pub const DWORD_9E8010: u32 = 0x009E_8010;
pub const DWORD_8287C0: u32 = 0x0082_87C0;

/// `sub_46CE10`: the assembly pushes literal 2 for both `dword_9E7FDC` calls
/// (cdecl argument).  `dword_9E7FF0` runs only for `a2 != 0`,
/// `sub_46CA20` always runs, `dword_9E7FE0` only for `a1 != 0`.  The second
/// `dword_9E7FDC(2)` return is saved in `EAX`; if bit 0 of `dword_8287C0`
/// is clear `dword_9E8010` replaces it as the result, otherwise the saved
/// value is returned unchanged.
pub fn sub_46ce10_upgrade<A, B, C, D, E>(
    a1: u32,
    a2: u32,
    dword_8287c0: u32,
    mut call_9e7fdc: A,
    mut call_9e7ff0: B,
    mut call_46ca20: C,
    mut call_9e7fe0: D,
    mut call_9e8010: E,
) -> u32
where
    A: FnMut(u32) -> u32,
    B: FnMut(),
    C: FnMut(),
    D: FnMut(),
    E: FnMut() -> u32,
{
    let _ = call_9e7fdc(2);
    if a2 != 0 {
        call_9e7ff0();
    }
    call_46ca20();
    if a1 != 0 {
        call_9e7fe0();
    }
    let result = call_9e7fdc(2);
    if dword_8287c0 & 1 == 0 {
        call_9e8010()
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x00497A60 -- code mapping with a real ECX comparison and a2 as callback
// ---------------------------------------------------------------------------

pub const SUB_4819F0: u32 = 0x0048_19F0;
pub const SUB_4979C0: u32 = 0x0049_79C0;
pub const DWORD_5B7614: u32 = 0x005B_7614;

/// `sub_497A60`: `*out = 0` first.  `code == 3` sets `*out = 1` and returns
/// 0.  Only `code == 1` probes `sub_4819F0()`; the C's uninitialised `v3`
/// is actually `ECX`, which still holds `code` (1), so the comparison is
/// `probe() == code`.  That path sets `*out = 1`; a mismatch calls
/// `sub_4979C0(EAX = out_ptr, ECX = 1)` and returns 11, a match returns 0.
pub fn sub_497a60_upgrade(
    code: u32,
    out_flag: &mut u8,
    probe: impl FnOnce() -> u32,
    report: impl FnOnce(u32),
) -> u32 {
    *out_flag = 0;
    if code == 3 {
        *out_flag = 1;
        return 0;
    }
    if code != 1 {
        return 0;
    }
    let current = probe();
    *out_flag = 1;
    if current == code {
        return 0;
    }
    report(code);
    11
}

// ---------------------------------------------------------------------------
// 0x004C2FF0 -- have a table-sized picker, take its remainder and commit it
// ---------------------------------------------------------------------------

pub const DWORD_7C4D04: u32 = 0x007C_4D04;
pub const DWORD_68A9A8: u32 = 0x0068_A9A8;
pub const SUB_4C2CC0: u32 = 0x004C_2CC0;
pub const SUB_474790: u32 = 0x0047_4790;
pub const SUB_4C2D50: u32 = 0x004C_2D50;

/// `sub_4C2FF0`: selector `dword_7C4D04 >= 5` returns `selector - 5` without
/// any call.  Otherwise the count is `dword_68A9A8[selector]`.  The hidden
/// entry `EAX` is forwarded as `EDX` while `EAX=1`, `EBX=count` into
/// `sub_4C2CC0`.  Its result is reduced modulo count (signed `idiv`, so the
/// remainder follows the dividend), passed as `EAX` to `sub_474790` with
/// `EDX=selector`, and the same remainder is committed through
/// `sub_4C2D50(EAX=1, EDX=remainder)`.  The lookup result is returned.
pub fn sub_4c2ff0_upgrade(
    entry_eax: u32,
    selector: u32,
    counts: &[u32; 5],
    mut pick: impl FnMut(u32, u32, u32) -> i32,
    mut resolve: impl FnMut(i32, u32) -> u32,
    mut commit: impl FnMut(u32, i32),
) -> u32 {
    if selector >= 5 {
        return selector - 5;
    }
    let count = counts[selector as usize] as i32;
    let picked = pick(1, entry_eax, count as u32);
    let remainder = picked % count;
    let result = resolve(remainder, selector);
    commit(1, remainder);
    result
}

// ---------------------------------------------------------------------------
// 0x004B32C0 -- build the 3dobj path once through 4FC9D0(0x0B)
// ---------------------------------------------------------------------------

pub const DWORD_741BCC: u32 = 0x0074_1BCC;
pub const SUB_4FC9D0: u32 = 0x004F_C9D0;
pub const SUB_548540: u32 = 0x0054_8540;
pub const SUB_4B32C0_PREFIX_INDEX: u32 = 0x0B;
pub const SUB_4B32C0_LOAD_FLAGS: u32 = 0x10;
pub const SUB_4B32C0_SUFFIX: &str = "3dobj.fsh";
pub const SUB_4B32C0_FORMAT_ADDR: u32 = 0x0059_8732;

/// `sub_4B32C0`: if the cache `dword_741BCC` is non-zero, return `a1`
/// untouched.  Otherwise build `prefix + "3dobj.fsh"` where the prefix is
/// `sub_4FC9D0(EAX=0x0B)`, load it through `sub_548540(EAX=path, EDX=0x10)`,
/// store that handle in `dword_741BCC`, and still return the incoming `a1`.
pub fn sub_4b32c0_upgrade(
    a1: u32,
    cache: &mut u32,
    prefix: impl FnOnce(u32) -> String,
    load: impl FnOnce(&str, u32) -> u32,
) -> u32 {
    if *cache != 0 {
        return a1;
    }
    let prefix = prefix(SUB_4B32C0_PREFIX_INDEX);
    let path = format!("{prefix}{SUB_4B32C0_SUFFIX}");
    *cache = load(&path, SUB_4B32C0_LOAD_FLAGS);
    a1
}

// ---------------------------------------------------------------------------
// 0x0047DBD0 -- "%d" formatting and the two real sub_49F990 draw calls
// ---------------------------------------------------------------------------

pub const SUB_47DB80: u32 = 0x0047_DB80;
pub const SUB_49F990: u32 = 0x0049_F990;
pub const SUB_49F990_OPAQUE_BLACK: u32 = 0xFF00_0000;

/// One of the two `sub_49F990` calls made by `sub_47DB80` on behalf of
/// `sub_47DBD0`.  `arg0` is its first stack argument, `arg4` its second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub47dbd0Draw {
    pub text: String,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub arg0: u32,
    pub arg4: u32,
}

/// `sub_47DBD0`: `sprintf(buf, "%d", a1)`; calls
/// `sub_47DB80(EAX=buf, EDX=a2, ECX=a3, EBX=incoming EBX, stack a5)`.
/// `sub_47DB80` makes two `sub_49F990` calls: `(EDX=a2, ECX=0,
/// EBX=incoming EBX, arg0=a3, arg4=0xFF000000)` and `(EDX=a2+1, ECX=0,
/// EBX=incoming EBX+1, arg0=a3, arg4=a5)`.  `sub_47DB80` returns through
/// `EAX=ESI` and never touches ESI, so the true `sub_47DBD0` result is the
/// incoming ESI (`a4`), not the decimal string.
pub fn sub_47dbd0_upgrade(
    value: i32,
    in_edx: u32,
    in_ecx: u32,
    in_ebx: u32,
    in_esi: u32,
    stack_a5: u32,
    mut draw: impl FnMut(Sub47dbd0Draw),
) -> u32 {
    let text = value.to_string();
    draw(Sub47dbd0Draw {
        text: text.clone(),
        edx: in_edx,
        ecx: 0,
        ebx: in_ebx,
        arg0: in_ecx,
        arg4: SUB_49F990_OPAQUE_BLACK,
    });
    draw(Sub47dbd0Draw {
        text,
        edx: in_edx.wrapping_add(1),
        ecx: 0,
        ebx: in_ebx.wrapping_add(1),
        arg0: in_ecx,
        arg4: stack_a5,
    });
    in_esi
}

// ---------------------------------------------------------------------------
// 0x0048F100 -- bit-1 gate, callback(EAX=EDX=a1), flag set, optional helper
// ---------------------------------------------------------------------------

pub const SUB_4EBDD0: u32 = 0x004E_BDD0;
pub const SUB_48F100_WORD_OFFSET: u32 = 30;
pub const SUB_48F100_EXTRA_OFFSET: u32 = 44;

/// `sub_48F100`: the `(word[+30] << 14) >> 15` sequence is a signed bit-1
/// test.  When bit 1 is already set, `-1` is returned in `AX` and nothing
/// else happens.  Otherwise `dword[a1]` (if non-zero) is called with
/// `EAX=EDX=a1`; then `byte[a1+30] |= 2`.  If `dword[a1+44] != 0`,
/// `sub_4EBDD0(EAX=a1)` supplies the low word of the result; otherwise the
/// result's low word is the low word of `a1` itself.
pub fn sub_48f100_upgrade(
    a1: u32,
    word30: &mut u16,
    has_callback0: bool,
    mut callback0: impl FnMut(u32, u32),
    has_extra44: bool,
    mut extra: impl FnMut(u32) -> i16,
) -> i16 {
    if *word30 & 2 != 0 {
        return -1;
    }
    if has_callback0 {
        callback0(a1, a1);
    }
    *word30 |= 2;
    if has_extra44 {
        extra(a1)
    } else {
        a1 as u16 as i16
    }
}

// ---------------------------------------------------------------------------
// 0x0049A490 -- guarded records.dat close path and its real register args
// ---------------------------------------------------------------------------

pub const SUB_49A5D0: u32 = 0x0049_A5D0;
pub const SUB_547DE0: u32 = 0x0054_7DE0;
pub const SUB_551720: u32 = 0x0055_1720;
pub const DWORD_72B3E4: u32 = 0x0072_B3E4;
pub const SUB_49A490_CHMOD_MODE: u32 = 0x180;
pub const SUB_49A490_LOAD_EBX: u32 = 0x0007_268C;
pub const SUB_49A490_SUFFIX: &str = "records.dat";
pub const SUB_49A490_FORMAT_ADDR: u32 = 0x0059_77B4;

/// `sub_49A490`: the probe result is returned in every early-exit case,
/// including the non-zero probe when `dword_72B3E4 == 0`.  Otherwise
/// `sub_4FC9D0(EAX=1)` supplies the prefix, the path is `%srecords.dat`,
/// `sub_547DE0(EAX=path)` gates `chmod_(EAX=path, EDX=0x180)`, and finally
/// `sub_551720(EAX=path, EDX=dword_72B3E4, EBX=0x7268C)` is returned.
pub fn sub_49a490_upgrade(
    probe: impl FnOnce() -> u32,
    dword_72b3e4: u32,
    prefix: impl FnOnce(u32) -> String,
    file_probe: impl FnOnce(&str) -> bool,
    mut chmod: impl FnMut(&str, u32),
    mut load: impl FnMut(&str, u32, u32) -> u32,
) -> u32 {
    let result = probe();
    if result == 0 || dword_72b3e4 == 0 {
        return result;
    }
    let path = format!("{}{}", prefix(1), SUB_49A490_SUFFIX);
    if file_probe(&path) {
        chmod(&path, SUB_49A490_CHMOD_MODE);
    }
    load(&path, dword_72b3e4, SUB_49A490_LOAD_EBX)
}

// ---------------------------------------------------------------------------
// 0x004BCC10 -- three 537820 fade strips with hidden register/stack args
// ---------------------------------------------------------------------------

pub const SUB_537820: u32 = 0x0053_7820;
pub const SUB_536A10: u32 = 0x0053_6A10;
pub const SUB_4BCC10_COLOR_C5: u32 = 0xFF08_51C5;
pub const SUB_4BCC10_COLOR_5A: u32 = 0xFF0A_1A5A;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4bcc10Fade {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub colors: [u32; 4],
}

/// `sub_4BCC10`: C signature `(a1@eax, a2@ecx, a3@ebx, a4 stack)`, with an
/// extra hidden EDX.  `h = (a2 - 30) / 2` (signed, truncating); `h <= 0`
/// returns `a3` unchanged.  Otherwise three `sub_537820` calls use
/// `(a1, EDX, 0x0F, 0x10)` then `(a1, EDX+0x0F, h, 0x10)` then
/// `(a1, EDX+0x0F+h, h, 0x10)` with the stacked colour order below.  Finally
/// `sub_536A10(EAX=a4, EDX=a1, EBX=EDX+a2-0x10)` runs and the result is `a3`.
pub fn sub_4bcc10_upgrade(
    a1_eax: u32,
    h_edx: u32,
    a2_ecx: u32,
    a3_ebx: u32,
    a4_stack: u32,
    mut fade: impl FnMut(Sub4bcc10Fade),
    mut blit: impl FnMut(u32, u32, u32),
) -> u32 {
    let h = (a2_ecx as i32 - 30) / 2;
    if h <= 0 {
        return a3_ebx;
    }
    fade(Sub4bcc10Fade {
        eax: a1_eax,
        edx: h_edx,
        ecx: 0x0F,
        ebx: 0x10,
        colors: [SUB_4BCC10_COLOR_C5; 4],
    });
    fade(Sub4bcc10Fade {
        eax: a1_eax,
        edx: h_edx.wrapping_add(0x0F),
        ecx: h as u32,
        ebx: 0x10,
        colors: [
            SUB_4BCC10_COLOR_C5,
            SUB_4BCC10_COLOR_C5,
            SUB_4BCC10_COLOR_5A,
            SUB_4BCC10_COLOR_5A,
        ],
    });
    fade(Sub4bcc10Fade {
        eax: a1_eax,
        edx: h_edx.wrapping_add(0x0F).wrapping_add(h as u32),
        ecx: h as u32,
        ebx: 0x10,
        colors: [
            SUB_4BCC10_COLOR_5A,
            SUB_4BCC10_COLOR_5A,
            SUB_4BCC10_COLOR_C5,
            SUB_4BCC10_COLOR_C5,
        ],
    });
    blit(
        a4_stack,
        a1_eax,
        h_edx.wrapping_add(a2_ecx).wrapping_sub(0x10),
    );
    a3_ebx
}

// ---------------------------------------------------------------------------
// 0x004A3360 -- zoom/glam widget sequence with exact handlers and ECX=0
// ---------------------------------------------------------------------------

pub const SUB_47EE80: u32 = 0x0047_EE80;
pub const SUB_4BC840: u32 = 0x004B_C840;
pub const SUB_4BC770: u32 = 0x004B_C770;
pub const SUB_4A3200: u32 = 0x004A_3200;
pub const SUB_4A3150: u32 = 0x004A_3150;
pub const SUB_4A32F0: u32 = 0x004A_32F0;
pub const SUB_4A3360_ZOOM_NAME_ADDR: u32 = 0x0059_7D53;
pub const SUB_4A3360_GLAM_NAME_ADDR: u32 = 0x0059_7D5E;
pub const SUB_4A3360_ZOOM_NAME: &str = "ZoomSlider";
pub const SUB_4A3360_GLAM_NAME: &str = "GlamNext";
pub const DWORD_72B980: u32 = 0x0072_B980;
pub const DWORD_72B830: u32 = 0x0072_B830;
pub const DWORD_72B82C: u32 = 0x0072_B82C;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4a3360State {
    pub dword_72b830: u32,
    pub dword_72b82c: u32,
    pub dword_72b980: u32,
}

/// `sub_4A3360`: save `dword_72B830` to `dword_72B980` and clear
/// `dword_72B830`/`dword_72B82C`.  The ECX register is zeroed before the
/// widget work and both `sub_47EE80` and `sub_4BC840` preserve it, so the
/// `push ecx` before `sub_4BC770` really is zero:
/// `sub_47EE80(a1, "ZoomSlider")`, `sub_4BC840(widget, 0x4A3150)`,
/// `sub_4BC770(EAX=widget, a2=0.0f, a3=0)`, `sub_47EE80(a1, "GlamNext")`,
/// `*(glam+0x84)=0x4A32F0`, `sub_4A3200(EAX=glam)`.  Returns literal 0.
pub fn sub_4a3360_upgrade(
    a1: u32,
    state: &mut Sub4a3360State,
    mut find_widget: impl FnMut(u32, &str) -> u32,
    mut set_handler: impl FnMut(u32, u32),
    mut set_slider: impl FnMut(u32, u32, u32),
    mut run_widget: impl FnMut(u32),
) -> u32 {
    state.dword_72b980 = state.dword_72b830;
    state.dword_72b830 = 0;
    state.dword_72b82c = 0;
    let zoom = find_widget(a1, SUB_4A3360_ZOOM_NAME);
    set_handler(zoom, SUB_4A3150);
    set_slider(zoom, 0.0f32.to_bits(), 0);
    let glam = find_widget(a1, SUB_4A3360_GLAM_NAME);
    set_handler(glam, SUB_4A32F0);
    run_widget(glam);
    0
}

// ---------------------------------------------------------------------------
// 0x00401710 -- f32 speed cap with the actual x87 return stack state
// ---------------------------------------------------------------------------

pub const SUB_41D600: u32 = 0x0041_D600;
pub const SUB_401710_FIELD_2084: u32 = 0x824;
pub const SUB_401710_AGENT_OFFSET: u32 = 0x5B4;
pub const SUB_401710_AGENT_CAP_OFFSET: u32 = 0x2C;
pub const SUB_401710_FIELD_248: u32 = 0xF8;

/// `sub_401710`: the incoming reference is in `ST(0)`.  With `a1 == 0` the
/// function does nothing and leaves `ST(0)` as the incoming reference.
/// Otherwise it calls `sub_41D600(EAX=*(a1+0xF8))`, forms
/// `candidate = *(f32*)(a1+0x824) - reference`, and stores
/// `max(agent+0x2C, candidate)` back into `agent+0x2C` (agent=*(a1+0x5B4)).
/// The x87 epilogue matters: on `cap >= candidate`, `fstp` pops cap and
/// leaves `candidate` in `ST(0)` (`Some(candidate)`); on `cap < candidate`,
/// `fxch; ffree st(1); fstp` stores candidate and leaves the vacated stack
/// slot as `ST(0)` (`None`).  The returned `Option<f64>` models that ST(0)
/// state instead of the old partial's "returns reference" assumption.
pub fn sub_401710_upgrade(
    a1: u32,
    field_248: u32,
    reference: f64,
    field_2084: f32,
    agent_cap: &mut f32,
    call_41d600: impl FnOnce(u32),
) -> Option<f64> {
    if a1 == 0 {
        return Some(reference);
    }
    call_41d600(field_248);
    let candidate = (field_2084 as f64 - reference) as f32;
    if *agent_cap >= candidate {
        Some(candidate as f64)
    } else {
        *agent_cap = candidate;
        None
    }
}

// ---------------------------------------------------------------------------
// 0x0040C2B0 -- gated probe and sub_401940(2, a1, field1768, 0.0)
// ---------------------------------------------------------------------------

pub const SUB_401530: u32 = 0x0040_1530;
pub const SUB_401940: u32 = 0x0040_1940;
pub const SUB_40C2B0_FLAG_OFFSET: u32 = 1732;
pub const SUB_40C2B0_ZERO_OFFSET: u32 = 1456;
pub const SUB_40C2B0_PTR_OFFSET: u32 = 1768;
pub const SUB_40C2B0_FLAG_BIT: u8 = 0x10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub401940Args {
    pub eax: u32,
    pub edx: u32,
    pub ebx: u32,
    pub stack_f32_bits: u32,
}

/// `sub_40C2B0`: gate requires flag bit 0x10 at `a1+1732`, zero at
/// `a1+1456`, and a non-zero pointer at `a1+1768`.  Every failed gate
/// returns the incoming `a1` (EAX was just reloaded).  The probe is
/// `sub_401530(EAX=field1768)`; a zero probe returns 0.  Otherwise
/// `sub_401940` is called with `EAX=2, EDX=a1, EBX=field1768` and a pushed
/// 0.0f (bits 0), and its EAX is returned.
pub fn sub_40c2b0_upgrade(
    a1: u32,
    flags_1732: u8,
    field_1456: u32,
    field_1768: u32,
    mut probe: impl FnMut(u32) -> u32,
    mut submit: impl FnMut(Sub401940Args) -> u32,
) -> u32 {
    if flags_1732 & SUB_40C2B0_FLAG_BIT == 0 || field_1456 != 0 || field_1768 == 0 {
        return a1;
    }
    if probe(field_1768) == 0 {
        return 0;
    }
    submit(Sub401940Args {
        eax: 2,
        edx: a1,
        ebx: field_1768,
        stack_f32_bits: 0,
    })
}

// ---------------------------------------------------------------------------
// 0x004888E0 -- allocate a 12-byte zeroed node and append it to a linked list
// ---------------------------------------------------------------------------

pub const SUB_545990: u32 = 0x0054_5990;
pub const SUB_4888E0_ALLOC_SITE: u32 = 0x0059_6645;
pub const SUB_4888E0_NODE_BYTES: u32 = 12;
pub const SUB_4888E0_ALLOC_KIND: u32 = 0x10;

/// `sub_4888E0`: allocate 12 bytes with
/// `sub_545990(EAX=0x596645, EDX=12, EBX=0x10)`; null returns 0.
/// Otherwise `memset_(EAX=node, EDX=0, EBX=12)`.  An empty head
/// (`a1+4 == 0`) becomes the node; otherwise the list is walked through
/// node dwords until a zero link is found and that link is replaced by the
/// new node.  Returns 1 on success.  `next` is the modelled node memory.
pub fn sub_4888e0_upgrade(
    head: &mut u32,
    next: &mut BTreeMap<u32, u32>,
    mut allocate: impl FnMut(u32, u32, u32) -> u32,
    mut zero: impl FnMut(u32, u32, u32),
) -> u32 {
    let node = allocate(
        SUB_4888E0_ALLOC_SITE,
        SUB_4888E0_NODE_BYTES,
        SUB_4888E0_ALLOC_KIND,
    );
    if node == 0 {
        return 0;
    }
    zero(node, 0, SUB_4888E0_NODE_BYTES);
    next.insert(node, 0);
    if *head == 0 {
        *head = node;
    } else {
        let mut cursor = *head;
        loop {
            let link = next.get(&cursor).copied().unwrap_or(0);
            if link == 0 {
                next.insert(cursor, node);
                break;
            }
            cursor = link;
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00429A00 -- linked-mode match, clamped squared distance and two callbacks
// ---------------------------------------------------------------------------

pub const DWORD_7C4D24: u32 = 0x007C_4D24;
pub const DWORD_7C4BEC: u32 = 0x007C_4BEC;
pub const DWORD_7C4BE4: u32 = 0x007C_4BE4;
pub const FLT_5CEF24: u32 = 0x005C_EF24;
pub const SUB_43C380: u32 = 0x0043_C380;
pub const SUB_4293F0: u32 = 0x0042_93F0;
pub const SUB_5259B0: u32 = 0x0052_59B0;
pub const SUB_429A00_LINK_OFFSET: u32 = 0x5B0;
pub const SUB_429A00_LINK_ID_OFFSET: u32 = 0x1E8;
pub const SUB_429A00_LIMIT_NORMAL: i32 = 5625;
pub const SUB_429A00_LIMIT_DUAL: i32 = 10000;

/// `sub_429A00`: with `dword_7C4D24 != *(* (a1+0x5B0)+0x1E8)` the function
/// returns the pointer stored at `a1+0x5B0` and touches nothing else.
/// On a match: optional `sub_43C380(EAX=0, EDX=&flt_5CEF24)` when
/// `dword_7C4BEC == 1`; `sub_4293F0(EAX=&flt_5CEF24, EDX=link+8,
/// ECX=dword_7C4D24)` returns an integer that is squared (32-bit signed).
/// The square is clamped to 5625 when `dword_7C4BE4 == 0`, else 10000
/// (signed minimum).  Then `sub_5259B0` receives `EAX=0`, `EDX=incoming
/// EBX` (a register the C output lost) and `EBX=clamped`, and the function
/// returns the incoming `EDX` argument.
pub fn sub_429a00_upgrade(
    link_ptr: u32,
    link_id: u32,
    global_mode: u32,
    dword_7c4bec: u32,
    dword_7c4be4: u32,
    a2_return: u32,
    incoming_ebx: u32,
    mut call_43c380: impl FnMut(u32, u32),
    mut call_4293f0: impl FnMut(u32, u32, u32) -> i32,
    mut call_5259b0: impl FnMut(u32, u32, u32),
) -> u32 {
    if global_mode != link_id {
        return link_ptr;
    }
    if dword_7c4bec == 1 {
        call_43c380(0, FLT_5CEF24);
    }
    let raw = call_4293f0(FLT_5CEF24, link_ptr.wrapping_add(8), global_mode);
    let squared = raw.wrapping_mul(raw);
    let limit = if dword_7c4be4 == 0 {
        SUB_429A00_LIMIT_NORMAL
    } else {
        SUB_429A00_LIMIT_DUAL
    };
    let clamped = if limit >= squared { squared } else { limit };
    call_5259b0(0, incoming_ebx, clamped as u32);
    a2_return
}

// ---------------------------------------------------------------------------
// 0x0044FEE0 -- 60-row 0xAC-stride key lookup and 0xA8-byte payload copy
// ---------------------------------------------------------------------------

pub const DWORD_7C4B80: u32 = 0x007C_4B80;
pub const DWORD_67BE74: u32 = 0x0067_BE74;
pub const DWORD_67BE70: u32 = 0x0067_BE70;
pub const SUB_4500D0: u32 = 0x0045_00D0;
pub const SUB_44FEE0_ROWS: usize = 60;
pub const SUB_44FEE0_ROW_WORDS: usize = 43;
pub const SUB_44FEE0_PAYLOAD_WORDS: usize = 42;

/// `sub_44FEE0`: `a1 != 1` returns 0.  If the two globals differ,
/// `sub_4500D0(EAX=1)` is called and 0 returned.  Otherwise the first 60
/// rows of `dword_67BE70` (43 dwords, 0xAC bytes each) are scanned; the
/// first row whose dword+0 equals the key copies its 42-dword (0xA8 byte)
/// payload (`row+4`) to `a3` and returns 1.
pub fn sub_44fee0_upgrade(
    a1: u32,
    key: u32,
    globals_equal: bool,
    table: &[(u32, [u32; SUB_44FEE0_PAYLOAD_WORDS])],
    out: &mut [u32; SUB_44FEE0_PAYLOAD_WORDS],
    mut resync: impl FnMut(u32),
) -> u32 {
    if a1 != 1 {
        return 0;
    }
    if !globals_equal {
        resync(1);
        return 0;
    }
    for (row_key, payload) in table.iter().take(SUB_44FEE0_ROWS) {
        if *row_key == key {
            *out = *payload;
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004040A0 -- node/field guard and 0 < distance < 104 check
// ---------------------------------------------------------------------------

pub const SUB_41CA10: u32 = 0x0041_CA10;
pub const SUB_41C9C0: u32 = 0x0041_C9C0;
pub const SUB_4040A0_LIMIT_BOUND: i32 = 104;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4040a0Fields {
    pub node: u32,
    pub node_field16: u32,
    pub field_248: u32,
}

/// `sub_4040A0`: `v5 = *(*(a1+1908)+12)`; zero `v5` or zero `v5+16` returns
/// false.  Otherwise `sub_41CA10` is invoked with `EAX=v5+16` and the cdecl
/// arguments `(10.0f, 0, 400)`; then `sub_41C9C0` gets
/// `EAX=*(a1+0xF8)`, `EDX=v3`.  Returns true iff the result is signed
/// `0 < result < 104` (0x68).
pub fn sub_4040a0_upgrade(
    fields: Sub4040a0Fields,
    mut query_interval: impl FnMut(u32, f32, u32, u32) -> u32,
    mut distance: impl FnMut(u32, u32) -> i32,
) -> bool {
    if fields.node == 0 || fields.node_field16 == 0 {
        return false;
    }
    let v3 = query_interval(fields.node_field16, 10.0, 0, 400);
    let v4 = distance(fields.field_248, v3);
    v4 > 0 && v4 < SUB_4040A0_LIMIT_BOUND
}

// ---------------------------------------------------------------------------
// 0x004C69F0 -- time / 8 slice, two lookups (second index is +1) and blend
// ---------------------------------------------------------------------------

pub const DWORD_853B5C: u32 = 0x0085_3B5C;
pub const DWORD_7C3C00: u32 = 0x007C_3C00;
pub const SUB_4C65E0: u32 = 0x004C_65E0;
pub const SUB_4C6540: u32 = 0x004C_6540;

/// `sub_4C69F0`: signed `time / 8` (truncating) is the slice index; only
/// `dword_7C3C00 == 1` proceeds.  `sub_4C65E0` starts with `push edx` and
/// returns after `pop edx`, so EDX is still 1 at the second call: the
/// lookups are `slot(index)` and `slot(index+1)`, not an uninitialised `v3`.
/// `sub_4C6540` receives `EAX=slot0, EDX=slot1, ECX=a1, EBX=(time & 7)<<13`
/// and stack argument `a2`; the wrapper then returns 1.
pub fn sub_4c69f0_upgrade(
    time: i32,
    enabled: u32,
    a1: u32,
    a2: u32,
    mut lookup: impl FnMut(i32) -> u32,
    mut blend: impl FnMut(u32, u32, u32, u32, u32),
) -> u32 {
    if enabled != 1 {
        return 0;
    }
    let index = time / 8;
    let slot0 = lookup(index);
    let slot1 = lookup(index + 1);
    let offset = ((time & 7) as u32) << 13;
    blend(slot0, slot1, a1, offset, a2);
    1
}

// ---------------------------------------------------------------------------
// 0x0049F240 -- selector normalisation and the two real text-measure paths
// ---------------------------------------------------------------------------

pub const SUB_49F4B0: u32 = 0x0049_F4B0;
pub const DWORD_729284: u32 = 0x0072_9284;
pub const FLT_59799D: u32 = 0x0059_799D;
pub const DWORD_853A98: u32 = 0x0085_3A98;
pub const DWORD_5C3998: u32 = 0x005C_3998;
pub const DWORD_72B5BC: u32 = 0x0072_B5BC;
pub const DWORD_5B8490: u32 = 0x005B_8490;
pub const SUB_552840: u32 = 0x0055_2840;
pub const SUB_52F9D0: u32 = 0x0052_F9D0;
pub const SUB_49F240_SCALE_NUM: f64 = 640.0;
pub const SUB_49F240_SCALE_DEN: f64 = 3840.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub49f240FontOut {
    pub ecx_out: i32,
    pub ebx_out: i32,
    pub width: f32,
    pub height: f32,
}

/// `sub_49F240`: a null text pointer returns literal 5 before any
/// normalisation.  Otherwise `sub_49F4B0(EAX=selector)` writes the
/// normalised selector (18/36 -> 0) to `dword_72B5BC`.
/// `dword_729284 != 0`: `sub_52F9D0(EAX=text)` gives the raw width; the
/// x87 chain multiplies by 640.0 and divides by 3840, then truncates.
/// Else `dword_5C3998` is set to 16, `sub_552840` gets
/// `EAX = dword_5B8490[4*normalised]`, `EDX=text`, `ECX/EBX` output pointers
/// (two int32 outputs) plus two stacked float outputs; the first float is
/// truncated into the result and `dword_5C3998` is restored.
///
/// The font lookup index comes from the asm at `0x49F28F..0x49F2A3`:
/// `shl eax,4; mov eax,[eax+0x5B8490]`.  `selector << 4` is a **byte**
/// offset into the `dword_5B8490` table, so the dword index is
/// `4 * selector`, not `16 * selector`.  `font_lookup` receives that dword
/// index (`normalised << 2`).
pub fn sub_49f240_upgrade(
    text: Option<&str>,
    selector: u32,
    dword_729284: u32,
    dword_5c3998: &mut u32,
    dword_72b5bc: &mut u32,
    font_lookup: impl FnOnce(u32) -> u32,
    width_measure: impl FnOnce(&str) -> f64,
    font_measure: impl FnOnce(&str, u32, u32, u32) -> Sub49f240FontOut,
) -> i32 {
    let Some(text) = text else {
        return 5;
    };
    let normalised = if selector == 18 || selector == 36 {
        0
    } else {
        selector
    };
    *dword_72b5bc = normalised;
    if dword_729284 != 0 {
        let raw = width_measure(text);
        return ((raw * SUB_49F240_SCALE_NUM) / SUB_49F240_SCALE_DEN).trunc() as i32;
    }
    let previous = *dword_5c3998;
    *dword_5c3998 = 16;
    let font = font_lookup(normalised.wrapping_shl(2));
    let out = font_measure(text, font, *dword_5c3998, normalised);
    *dword_5c3998 = previous;
    out.width as i32
}

// ---------------------------------------------------------------------------
// 0x00442E50 -- widget/default 28-byte copy with kind-specific resolver
// ---------------------------------------------------------------------------

pub const SUB_4734F0: u32 = 0x0047_34F0;
pub const SUB_472920: u32 = 0x0047_2920;
pub const DWORD_661A0C: u32 = 0x0066_1A0C;
pub const DWORD_7C4B40: u32 = 0x007C_4B40;
pub const DWORD_7C4B94: u32 = 0x007C_4B94;
pub const SUB_53D630: u32 = 0x0053_D630;
pub const FLT_5BA268: u32 = 0x005B_A268;
pub const DWORD_661A14: u32 = 0x0066_1A14;
pub const SUB_442E50_BYTES: usize = 28;

/// `sub_442E50`: `sub_4734F0(a1)` gates `sub_472920(a1)`.  A non-null
/// candidate is resolved only when `dword_661A0C` is exactly `&dword_7C4B40`
/// (`sub_53D630(EAX=0, EDX=candidate)`) or `&dword_7C4B94`
/// (`EAX=1, EDX=candidate`).  The chosen source is the resolver result, or
/// `&flt_5BA268` when there is none.  `rep movsd` copies 7 dwords (28 bytes)
/// to `&dword_661A14`.  EAX is loaded with 0x1C before `shr ecx, 2`, so the
/// return value is literal 28.
pub fn sub_442e50_upgrade(
    a1: u32,
    dword_661a0c: u32,
    mut gate: impl FnMut(u32) -> u32,
    mut lookup: impl FnMut(u32) -> u32,
    mut resolve: impl FnMut(u32, u32) -> u32,
    mut read_source: impl FnMut(u32) -> [u32; 7],
    out: &mut [u32; 7],
) -> u32 {
    let mut candidate = 0u32;
    let mut resolved = 0u32;
    if gate(a1) != 0 {
        candidate = lookup(a1);
    }
    if candidate != 0 {
        if dword_661a0c == DWORD_7C4B40 {
            resolved = resolve(0, candidate);
        } else if dword_661a0c == DWORD_7C4B94 {
            resolved = resolve(1, candidate);
        }
    }
    let source = if resolved != 0 { resolved } else { FLT_5BA268 };
    *out = read_source(source);
    SUB_442E50_BYTES as u32
}

// ---------------------------------------------------------------------------
// 0x004C6F40 -- magic 6308, signed 49 bound, 28-dword entries and 4-byte fill
// ---------------------------------------------------------------------------

pub const SUB_4C6F40_MAGIC: u32 = 0x18A4;
pub const SUB_4C6F40_COUNT_DWORD: usize = 1104;
pub const SUB_4C6F40_TARGET_DWORD: usize = 1116;
pub const SUB_4C6F40_SOURCE_DWORD: usize = 1117;
pub const SUB_4C6F40_ENTRY_STRIDE_DWORDS: usize = 28;
pub const SUB_4C6F40_MAX_INDEX: i32 = 49;
pub const SUB_4C6F40_FILL_BYTES: u32 = 4;
pub const SUB_4C6F40_FILL_BYTE: u32 = 0xFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4c6f40Entry {
    pub source_index: i32,
    pub target: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4c6f40Header {
    pub magic: u32,
    pub count: u32,
    pub entries: Vec<Sub4c6f40Entry>,
}

/// `sub_4C6F40`: magic must equal 6308.  For every `i < count` the signed
/// dword at `a1 + 0x1174 + 112*i` is inspected: `< 0` or `> 49` runs
/// `memset_(EAX=&entry[1116], EDX=0xFF, EBX=4)` and writes 0xFFFFFFFF at
/// `entry[1116]`.  Values 0..=49 call `sub_472920(EAX=index)`; null returns
/// 0 immediately (leaving later entries untouched), otherwise the pointed
/// dword is stored at `entry[1116]`.  Complete scan returns 1.
pub fn sub_4c6f40_upgrade(
    header: &mut Sub4c6f40Header,
    mut lookup: impl FnMut(u32) -> Option<u32>,
    mut fill: impl FnMut(usize, u32, u32),
) -> u32 {
    if header.magic != SUB_4C6F40_MAGIC {
        return 0;
    }
    for i in 0..header.count as usize {
        let Some(entry) = header.entries.get_mut(i) else {
            return 0;
        };
        let source = entry.source_index;
        if source < 0 || source > SUB_4C6F40_MAX_INDEX {
            entry.target = u32::MAX;
            fill(i, SUB_4C6F40_FILL_BYTE, SUB_4C6F40_FILL_BYTES);
        } else {
            match lookup(source as u32) {
                Some(value) => entry.target = value,
                None => return 0,
            }
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00468580 -- packed half-word offsets and sub_4EC710(0, x, y)
// ---------------------------------------------------------------------------

pub const DWORD_684A44: u32 = 0x0068_4A44;
pub const DWORD_684A54: u32 = 0x0068_4A54;
pub const SUB_468580_ENTRY_OFFSET: u32 = 0x1A;
pub const SUB_468580_STRIDE: u32 = 280;
pub const DWORD_821B30: u32 = 0x0082_1B30;
pub const DWORD_821B34: u32 = 0x0082_1B34;
pub const SUB_4EC710: u32 = 0x004E_C710;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub468580Row {
    pub w_1a: i16,
    pub w_1c: i16,
    pub w_1e: i16,
    pub w_20: i16,
}

/// `sub_468580`: signed index outside `0..count` returns the index itself
/// in EAX (the old partial treated this as `None`).  Otherwise the 280-byte
/// row at `dword_684A54+0x1A+280*i` yields the four overlapping half-words:
/// `x = w_1c + trunc(w_1e / 2)` and `y = w_1a + trunc(w_20 / 2)` (both
/// signed, truncating towards zero).  Those are written to
/// `dword_821B30/34`, then `sub_4EC710(EAX=0, EDX=x, EBX=y)` is called and
/// its EAX is returned.
pub fn sub_468580_upgrade(
    index: i32,
    count: u32,
    rows: &[Sub468580Row],
    out_x: &mut u32,
    out_y: &mut u32,
    mut submit: impl FnMut(u32, u32, u32) -> u32,
) -> u32 {
    if index < 0 || index as u32 >= count {
        return index as u32;
    }
    let row = rows[index as usize];
    let x = row.w_1c as i32 + (row.w_1e as i32 / 2);
    let y = row.w_1a as i32 + (row.w_20 as i32 / 2);
    *out_x = x as u32;
    *out_y = y as u32;
    submit(0, *out_x, *out_y)
}

// ---------------------------------------------------------------------------
// 0x004A1020 -- menu event probe, 5-score branch and fallback return
// ---------------------------------------------------------------------------

pub const DWORD_5B8620: u32 = 0x005B_8620;
pub const DWORD_5B861C: u32 = 0x005B_861C;
pub const DWORD_7C4BF4: u32 = 0x007C_4BF4;
pub const SUB_484B80: u32 = 0x0048_4B80;
pub const SUB_4A0E30: u32 = 0x004A_0E30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub4a1020Row {
    pub mode: u32,
    pub score: u32,
}

/// `sub_4A1020`: always probes `sub_4819F0()` first.  `code == 3` sets
/// `*out = 1` and returns 2.  Otherwise `*out = 0`; negative probe returns 2,
/// any `code != 1` returns 0.  For `code == 1` it sets `*out = 1`, reads
/// `score = *(u32*)(0x5B8620+16*idx)`; score 5 writes
/// `*(u32*)(0x5B861C+16*idx)` to `dword_7C4BF4`, calls `sub_484B80()` and
/// returns `sub_4A0E30(EAX=out_ptr)`; any other score is returned directly.
pub fn sub_4a1020_upgrade(
    code: u32,
    out: &mut u8,
    probe: impl FnOnce() -> i32,
    rows: &[Sub4a1020Row],
    dword_7c4bf4: &mut u32,
    clear: impl FnOnce(),
    fallback: impl FnOnce(&mut u8) -> u32,
) -> u32 {
    let current = probe();
    if code == 3 {
        *out = 1;
        return 2;
    }
    *out = 0;
    if current < 0 {
        return 2;
    }
    if code != 1 {
        return 0;
    }
    *out = 1;
    let Some(row) = rows.get(current as usize) else {
        return 0;
    };
    if row.score == 5 {
        *dword_7c4bf4 = row.mode;
        clear();
        fallback(out)
    } else {
        row.score
    }
}

// ---------------------------------------------------------------------------
// 0x0047BEB0 -- probe gate and the 0xAE-before-0xAC status lookup
// ---------------------------------------------------------------------------

pub const SUB_47A2D0: u32 = 0x0047_A2D0;
pub const SUB_47BEB0_FIELD_AE: u32 = 0xAE;
pub const SUB_47BEB0_FIELD_AC: u32 = 0xAC;

/// `sub_47BEB0`: `sub_47A2D0(EAX=a1)` is the gate (zero returns 0).  Then
/// the word at `a1+0xAE` is checked first: 4 -> 6, 3 -> 7.  Only if it is
/// neither is the word at `a1+0xAC` checked: 4 -> 5, 3 -> 7.  Anything else
/// returns 0.
pub fn sub_47beb0_upgrade(
    a1: u32,
    word_ac: u16,
    word_ae: u16,
    mut probe: impl FnMut(u32) -> bool,
) -> u32 {
    if !probe(a1) {
        return 0;
    }
    if word_ae == 4 {
        return 6;
    }
    if word_ae == 3 {
        return 7;
    }
    if word_ac == 4 {
        return 5;
    }
    if word_ac == 3 {
        return 7;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn upgrade18_465380_parse_writes_both_globals_and_returns_18() {
        let mut prepared = Vec::new();
        let mut seen = Vec::new();
        let mut idx = 0i32;
        let mut count = 0i32;
        let ret = sub_465380_upgrade(
            "BT17 rest",
            0x1234,
            |marker| prepared.push(marker),
            |input, fmt, initial| {
                seen.push((input.to_string(), fmt.to_string(), initial));
                input
                    .strip_prefix("BT")
                    .and_then(|rest| rest.split_whitespace().next())
                    .and_then(|s| s.parse::<i32>().ok())
            },
            &mut idx,
            &mut count,
        );
        assert_eq!(ret, 18);
        assert_eq!(prepared, vec![SUB_465380_MARKER_ADDR]);
        assert_eq!(
            seen,
            vec![("BT17 rest".to_string(), "BT%d".to_string(), 0x1234)]
        );
        assert_eq!((idx, count), (17, 18));

        // A failed sscanf keeps the pre-existing stack slot; it is not zeroed.
        let mut prepared = Vec::new();
        let mut idx = 0i32;
        let mut count = 0i32;
        let ret = sub_465380_upgrade(
            "BTx",
            -5,
            |marker| prepared.push(marker),
            |_, fmt, initial| {
                assert_eq!(fmt, "BT%d");
                Some(initial)
            },
            &mut idx,
            &mut count,
        );
        assert_eq!(ret, 18);
        assert_eq!((idx, count), (-5, -4));
    }

    #[test]
    fn upgrade18_42e0b0_selects_17_only_for_nonzero_two_player_mode() {
        let mut calls = Vec::new();
        let got = sub_42e0b0_upgrade(1, 1, 5, |id| {
            calls.push(id);
            id + 100
        });
        assert_eq!(got, 117);
        assert_eq!(calls, vec![17]);

        let mut calls = Vec::new();
        let got = sub_42e0b0_upgrade(1, 1, 0, |id| {
            calls.push(id);
            0x55
        });
        assert_eq!(got, 0x55);
        assert_eq!(calls, vec![16]);

        let got = sub_42e0b0_upgrade(0, 1, 9, |_| panic!("disabled must not call"));
        assert_eq!(got, 9);

        let mut calls = Vec::new();
        let got = sub_42e0b0_upgrade(1, 2, 7, |id| {
            calls.push(id);
            3
        });
        assert_eq!(got, 3);
        assert_eq!(calls, vec![16]);
    }

    #[test]
    fn upgrade18_488b40_row_helpers_and_signed_offset() {
        let rows = vec![
            Sub488b40Row {
                second: 7,
                payload_ptr: 0x10000,
            },
            Sub488b40Row {
                second: -1,
                payload_ptr: 0x20000,
            },
        ];
        let mut seen = Vec::new();
        let got = sub_488b40_upgrade(0, &rows, |second| {
            seen.push(second);
            42
        });
        assert_eq!(got, 0x1002A);
        assert_eq!(seen, vec![7]);

        let got = sub_488b40_upgrade(0, &rows, |second| {
            seen.push(second);
            -1
        });
        assert_eq!(got, 0xFFFF);
        assert_eq!(seen, vec![7, 7]);

        let got = sub_488b40_upgrade(1, &rows, |_| panic!("-1 must short-circuit"));
        assert_eq!(got, 15);
    }

    #[test]
    fn upgrade18_46ce10_optional_call_order_and_return_priority() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let fdc_count = Rc::new(RefCell::new(0u32));
        let (l1, l2, l3, l4, l5) = (
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
        );
        let fc = fdc_count.clone();
        let got = sub_46ce10_upgrade(
            1,
            1,
            0,
            |arg| {
                l1.borrow_mut().push(format!("fdc:{arg}"));
                let mut n = fc.borrow_mut();
                *n += 1;
                if *n == 1 {
                    0x1111
                } else {
                    0x2222
                }
            },
            || l2.borrow_mut().push("ff0".to_string()),
            || l3.borrow_mut().push("ca20".to_string()),
            || l4.borrow_mut().push("fe0".to_string()),
            || {
                l5.borrow_mut().push("8010".to_string());
                0x3333
            },
        );
        assert_eq!(got, 0x3333);
        assert_eq!(
            *log.borrow(),
            vec!["fdc:2", "ff0", "ca20", "fe0", "fdc:2", "8010"]
        );

        let log = Rc::new(RefCell::new(Vec::new()));
        let (l1, l2, l3, l4, l5) = (
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
        );
        let fc = Rc::new(RefCell::new(0u32));
        let fc2 = fc.clone();
        let got = sub_46ce10_upgrade(
            0,
            0,
            1,
            |arg| {
                l1.borrow_mut().push(format!("fdc:{arg}"));
                let mut n = fc2.borrow_mut();
                *n += 1;
                if *n == 1 {
                    1
                } else {
                    0x2222
                }
            },
            || l2.borrow_mut().push("ff0".to_string()),
            || l3.borrow_mut().push("ca20".to_string()),
            || l4.borrow_mut().push("fe0".to_string()),
            || {
                l5.borrow_mut().push("8010".to_string());
                0x3333
            },
        );
        assert_eq!(got, 0x2222);
        assert_eq!(*log.borrow(), vec!["fdc:2", "ca20", "fdc:2"]);
        assert_eq!(*fc.borrow(), 2);
    }

    #[test]
    fn upgrade18_497a60_compares_probe_with_code_and_reports_out_pointer() {
        let mut out = 0xFFu8;
        let got = sub_497a60_upgrade(
            3,
            &mut out,
            || panic!("no probe for 3"),
            |_| panic!("no report"),
        );
        assert_eq!(got, 0);
        assert_eq!(out, 1);

        let mut out = 0xFFu8;
        let got = sub_497a60_upgrade(0, &mut out, || panic!("no probe"), |_| panic!("no report"));
        assert_eq!(got, 0);
        assert_eq!(out, 0);

        let mut out = 0xFFu8;
        let got = sub_497a60_upgrade(1, &mut out, || 1, |_| panic!("match must not report"));
        assert_eq!(got, 0);
        assert_eq!(out, 1);

        let mut out = 0xFFu8;
        let mut reported = Vec::new();
        let got = sub_497a60_upgrade(1, &mut out, || 0, |ecx| reported.push(ecx));
        assert_eq!(got, 11);
        assert_eq!(out, 1);
        assert_eq!(reported, vec![1]);
    }

    #[test]
    fn upgrade18_4c2ff0_forwards_hidden_eax_and_commits_remainder() {
        let counts = [13u32, 2, 5, 4, 2];
        let mut picked = Vec::new();
        let mut resolved = Vec::new();
        let mut committed = Vec::new();
        let got = sub_4c2ff0_upgrade(
            0x77,
            2,
            &counts,
            |eax, edx, ebx| {
                picked.push((eax, edx, ebx));
                13
            },
            |rem, sel| {
                resolved.push((rem, sel));
                11
            },
            |a, b| committed.push((a, b)),
        );
        assert_eq!(got, 11);
        assert_eq!(picked, vec![(1, 0x77, 5)]);
        assert_eq!(resolved, vec![(3, 2)]);
        assert_eq!(committed, vec![(1, 3)]);

        let got = sub_4c2ff0_upgrade(
            0x77,
            9,
            &counts,
            |_, _, _| panic!("no picker for high selector"),
            |_, _| panic!("no resolve for high selector"),
            |_, _| panic!("no commit for high selector"),
        );
        assert_eq!(got, 4);
    }

    #[test]
    fn upgrade18_4b32c0_builds_path_caches_handle_and_returns_a1() {
        let mut cache = 0u32;
        let mut prefix_args = Vec::new();
        let mut load_calls = Vec::new();
        let ret = sub_4b32c0_upgrade(
            1234,
            &mut cache,
            |index| {
                prefix_args.push(index);
                "DATA\\".to_string()
            },
            |path, flags| {
                load_calls.push((path.to_string(), flags));
                77
            },
        );
        assert_eq!(ret, 1234);
        assert_eq!(prefix_args, vec![0x0B]);
        assert_eq!(load_calls, vec![("DATA\\3dobj.fsh".to_string(), 0x10)]);
        assert_eq!(cache, 77);

        let ret = sub_4b32c0_upgrade(
            55,
            &mut cache,
            |_| panic!("cached path must not call prefix"),
            |_, _| panic!("cached path must not load"),
        );
        assert_eq!(ret, 55);
        assert_eq!(cache, 77);
    }

    #[test]
    fn upgrade18_47dbd0_formats_decimal_and_emits_two_draw_calls() {
        let mut draws = Vec::new();
        let ret = sub_47dbd0_upgrade(-7, 0x10, 0x20, 0x30, 0x9999, 0xFF00_FF00, |d| draws.push(d));
        assert_eq!(ret, 0x9999);
        assert_eq!(draws.len(), 2);
        assert_eq!(draws[0].text, "-7");
        assert_eq!(draws[1].text, "-7");
        assert_eq!(
            (
                draws[0].edx,
                draws[0].ecx,
                draws[0].ebx,
                draws[0].arg0,
                draws[0].arg4
            ),
            (0x10, 0, 0x30, 0x20, 0xFF00_0000)
        );
        assert_eq!(
            (
                draws[1].edx,
                draws[1].ecx,
                draws[1].ebx,
                draws[1].arg0,
                draws[1].arg4
            ),
            (0x11, 0, 0x31, 0x20, 0xFF00_FF00)
        );

        let mut first = None;
        sub_47dbd0_upgrade(0, 0, 0, 0, 0, 0, |d| {
            if first.is_none() {
                first = Some(d.text);
            }
        });
        assert_eq!(first.as_deref(), Some("0"));
    }

    #[test]
    fn upgrade18_48f100_bit_one_gate_callback_and_extra_result() {
        let mut word = 0u16;
        let mut cb = Vec::new();
        let mut extra = Vec::new();
        let got = sub_48f100_upgrade(
            0x1234,
            &mut word,
            true,
            |eax, edx| cb.push((eax, edx)),
            true,
            |eax| {
                extra.push(eax);
                0x4321
            },
        );
        assert_eq!(got, 0x4321);
        assert_eq!(word, 2);
        assert_eq!(cb, vec![(0x1234, 0x1234)]);
        assert_eq!(extra, vec![0x1234]);

        let mut word = 0x8000u16;
        let got = sub_48f100_upgrade(0xABCD, &mut word, false, |_, _| {}, false, |_| 0);
        assert_eq!(got, 0xABCDu16 as i16);
        assert_eq!(word, 0x8002);

        let mut word = 0x0002u16;
        let got = sub_48f100_upgrade(
            0x1234,
            &mut word,
            true,
            |_, _| panic!("bit-1 gate must skip callback"),
            true,
            |_| panic!("bit-1 gate must skip helper"),
        );
        assert_eq!(got, -1);
        assert_eq!(word, 0x0002);
    }

    #[test]
    fn upgrade18_49a490_records_path_guard_and_register_arguments() {
        let ret = sub_49a490_upgrade(
            || 0,
            0,
            |_| panic!("no prefix on failed probe"),
            |_| panic!("no file probe"),
            |_, _| panic!("no chmod"),
            |_, _, _| panic!("no load"),
        );
        assert_eq!(ret, 0);

        let ret = sub_49a490_upgrade(
            || 5,
            0,
            |_| panic!("no prefix when dword_72B3E4 is zero"),
            |_| panic!("no file probe"),
            |_, _| panic!("no chmod"),
            |_, _, _| panic!("no load"),
        );
        assert_eq!(ret, 5);

        let mut prefixes = Vec::new();
        let mut file_probes = Vec::new();
        let mut chmods = Vec::new();
        let mut loads = Vec::new();
        let ret = sub_49a490_upgrade(
            || 1,
            7,
            |index| {
                prefixes.push(index);
                "DATA\\".to_string()
            },
            |path| {
                file_probes.push(path.to_string());
                true
            },
            |path, mode| chmods.push((path.to_string(), mode)),
            |path, edx, ebx| {
                loads.push((path.to_string(), edx, ebx));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(prefixes, vec![1]);
        assert_eq!(file_probes, vec!["DATA\\records.dat".to_string()]);
        assert_eq!(chmods, vec![("DATA\\records.dat".to_string(), 0x180)]);
        assert_eq!(loads, vec![("DATA\\records.dat".to_string(), 7, 0x7268C)]);

        let mut chmod_called = false;
        let ret = sub_49a490_upgrade(
            || 1,
            7,
            |_| String::new(),
            |_| false,
            |_, _| chmod_called = true,
            |_, _, _| 3,
        );
        assert_eq!(ret, 3);
        assert!(!chmod_called);
    }

    #[test]
    fn upgrade18_4bcc10_three_fades_hidden_registers_and_return_ebx() {
        let mut fades = Vec::new();
        let mut blits = Vec::new();
        let ret = sub_4bcc10_upgrade(
            0x10,
            0x20,
            32,
            0xCAFE,
            0x44,
            |f| fades.push(f),
            |eax, edx, ebx| blits.push((eax, edx, ebx)),
        );
        assert_eq!(ret, 0xCAFE);
        assert_eq!(fades.len(), 3);
        assert_eq!(
            (fades[0].eax, fades[0].edx, fades[0].ecx, fades[0].ebx),
            (0x10, 0x20, 0x0F, 0x10)
        );
        assert_eq!(fades[0].colors, [0xFF08_51C5; 4]);
        assert_eq!((fades[1].edx, fades[1].ecx, fades[1].ebx), (0x2F, 1, 0x10));
        assert_eq!(
            fades[1].colors,
            [0xFF08_51C5, 0xFF08_51C5, 0xFF0A_1A5A, 0xFF0A_1A5A]
        );
        assert_eq!((fades[2].edx, fades[2].ecx, fades[2].ebx), (0x30, 1, 0x10));
        assert_eq!(
            fades[2].colors,
            [0xFF0A_1A5A, 0xFF0A_1A5A, 0xFF08_51C5, 0xFF08_51C5]
        );
        assert_eq!(blits, vec![(0x44, 0x10, 0x20 + 32 - 0x10)]);

        for height in [0u32, 29, 30, 31] {
            let got = sub_4bcc10_upgrade(
                1,
                2,
                height,
                0xBEEF,
                4,
                |_| panic!("no fade for height {height}"),
                |_, _, _| panic!("no blit for height {height}"),
            );
            assert_eq!(got, 0xBEEF);
        }
    }

    #[test]
    fn upgrade18_4a3360_widget_sequence_sets_exact_handlers_and_zero_ecx() {
        let mut state = Sub4a3360State {
            dword_72b830: 0x1111,
            dword_72b82c: 0x2222,
            dword_72b980: 0,
        };
        let mut finds = Vec::new();
        let mut handlers = Vec::new();
        let mut sliders = Vec::new();
        let mut runs = Vec::new();
        let ret = sub_4a3360_upgrade(
            0x5000,
            &mut state,
            |a1, name| {
                finds.push((a1, name.to_string()));
                if name == "ZoomSlider" {
                    0x77
                } else {
                    0x88
                }
            },
            |widget, handler| handlers.push((widget, handler)),
            |widget, a2_bits, a3| sliders.push((widget, a2_bits, a3)),
            |widget| runs.push(widget),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.dword_72b980, 0x1111);
        assert_eq!((state.dword_72b830, state.dword_72b82c), (0, 0));
        assert_eq!(
            finds,
            vec![
                (0x5000, "ZoomSlider".to_string()),
                (0x5000, "GlamNext".to_string())
            ]
        );
        assert_eq!(handlers, vec![(0x77, 0x4A3150), (0x88, 0x4A32F0)]);
        assert_eq!(sliders, vec![(0x77, 0, 0)]);
        assert_eq!(runs, vec![0x88]);
    }

    #[test]
    fn upgrade18_401710_x87_max_and_st0_result_state() {
        let mut cap = 5.0f32;
        let mut calls = Vec::new();
        let ret = sub_401710_upgrade(1, 0x55, 20.0, 100.0, &mut cap, |eax| calls.push(eax));
        assert_eq!(calls, vec![0x55]);
        assert_eq!(cap, 80.0);
        assert_eq!(ret, None);

        let mut cap = 90.0f32;
        let ret = sub_401710_upgrade(1, 0x55, 20.0, 100.0, &mut cap, |_| {});
        assert_eq!(cap, 90.0);
        assert_eq!(ret, Some(80.0));

        let mut cap = 80.0f32;
        let ret = sub_401710_upgrade(1, 0, 20.0, 100.0, &mut cap, |_| {});
        assert_eq!(cap, 80.0);
        assert_eq!(ret, Some(80.0));

        let mut cap = 5.0f32;
        let ret = sub_401710_upgrade(1, 0, 20.0, 10.0, &mut cap, |_| {});
        assert_eq!(cap, 5.0);
        assert_eq!(ret, Some(-10.0));

        let mut cap = 5.0f32;
        let ret = sub_401710_upgrade(0, 0, 7.25, 100.0, &mut cap, |_| {
            panic!("a1 == 0 must not call 41D600")
        });
        assert_eq!(ret, Some(7.25));
        assert_eq!(cap, 5.0);
    }

    #[test]
    fn upgrade18_40c2b0_gates_probe_and_sub_401940_arguments() {
        let mut probes = Vec::new();
        let mut submits = Vec::new();
        let got = sub_40c2b0_upgrade(
            0x1000,
            0x10,
            0,
            0x90,
            |x| {
                probes.push(x);
                1
            },
            |args| {
                submits.push(args);
                0x99
            },
        );
        assert_eq!(got, 0x99);
        assert_eq!(probes, vec![0x90]);
        assert_eq!(
            submits,
            vec![Sub401940Args {
                eax: 2,
                edx: 0x1000,
                ebx: 0x90,
                stack_f32_bits: 0
            }]
        );

        let got = sub_40c2b0_upgrade(0x1000, 0x10, 0, 0x90, |_| 0, |_| panic!("no submit"));
        assert_eq!(got, 0);

        for (flags, zero, ptr) in [(0u8, 0u32, 0x90u32), (0x10, 1, 0x90), (0x10, 0, 0)] {
            let got = sub_40c2b0_upgrade(
                0x1234,
                flags,
                zero,
                ptr,
                |_| panic!("gate must skip probe"),
                |_| panic!("gate must skip submit"),
            );
            assert_eq!(got, 0x1234);
        }
    }

    #[test]
    fn upgrade18_4888e0_allocates_zeroes_and_appends_to_tail() {
        let mut head = 0u32;
        let mut next = BTreeMap::new();
        let mut allocs = Vec::new();
        let mut zeros = Vec::new();
        let mut nodes = [0x100u32, 0x200, 0x300].into_iter();
        for _ in 0..3 {
            let ret = sub_4888e0_upgrade(
                &mut head,
                &mut next,
                |site, size, kind| {
                    allocs.push((site, size, kind));
                    nodes.next().unwrap()
                },
                |node, value, len| zeros.push((node, value, len)),
            );
            assert_eq!(ret, 1);
        }
        assert_eq!(head, 0x100);
        assert_eq!(next.get(&0x100), Some(&0x200));
        assert_eq!(next.get(&0x200), Some(&0x300));
        assert_eq!(next.get(&0x300), Some(&0));
        assert_eq!(
            allocs,
            vec![
                (0x596645, 12, 0x10),
                (0x596645, 12, 0x10),
                (0x596645, 12, 0x10)
            ]
        );
        assert_eq!(zeros, vec![(0x100, 0, 12), (0x200, 0, 12), (0x300, 0, 12)]);

        let mut head = 0x55u32;
        let mut next = BTreeMap::new();
        let ret = sub_4888e0_upgrade(
            &mut head,
            &mut next,
            |_, _, _| 0,
            |_, _, _| panic!("allocation failure must not zero"),
        );
        assert_eq!(ret, 0);
        assert_eq!(head, 0x55);
    }

    #[test]
    fn upgrade18_429a00_link_match_clamps_square_and_returns_edx() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let c1 = calls.clone();
        let c2 = calls.clone();
        let c3 = calls.clone();
        let got = sub_429a00_upgrade(
            0x7000,
            4,
            4,
            1,
            0,
            0xA2,
            0xB3,
            move |eax, edx| c1.borrow_mut().push(format!("380:{eax:x}:{edx:x}")),
            move |eax, edx, ecx| {
                c2.borrow_mut().push(format!("3f0:{eax:x}:{edx:x}:{ecx}"));
                60
            },
            move |eax, edx, ebx| c3.borrow_mut().push(format!("9b0:{eax}:{edx}:{ebx}")),
        );
        assert_eq!(got, 0xA2);
        assert_eq!(
            *calls.borrow(),
            vec![
                format!("380:0:{:x}", FLT_5CEF24),
                format!("3f0:{:x}:{:x}:4", FLT_5CEF24, 0x7008),
                "9b0:0:179:3600".to_string()
            ]
        );

        let mut clamps = Vec::new();
        let got = sub_429a00_upgrade(
            0x7000,
            4,
            4,
            0,
            0,
            0x11,
            0,
            |_, _| panic!("no 43C380 when dword_7C4BEC != 1"),
            |_, _, _| 80,
            |_, _, ebx| clamps.push(ebx),
        );
        assert_eq!(got, 0x11);
        assert_eq!(clamps, vec![5625]);

        let mut clamps = Vec::new();
        let got = sub_429a00_upgrade(
            0x7000,
            4,
            4,
            0,
            1,
            0x11,
            0,
            |_, _| {},
            |_, _, _| 120,
            |_, _, ebx| clamps.push(ebx),
        );
        assert_eq!(got, 0x11);
        assert_eq!(clamps, vec![10000]);

        let got = sub_429a00_upgrade(
            0x7000,
            3,
            4,
            1,
            0,
            0x11,
            0,
            |_, _| panic!("mismatch must not call 43C380"),
            |_, _, _| panic!("mismatch must not call 4293F0"),
            |_, _, _| panic!("mismatch must not call 5259B0"),
        );
        assert_eq!(got, 0x7000);
    }

    #[test]
    fn upgrade18_44fee0_sixty_row_lookup_copies_payload_and_reports_desync() {
        let mut table = vec![(0u32, [0u32; 42]); 60];
        for (i, row) in table.iter_mut().enumerate() {
            row.0 = 1000 + i as u32;
            row.1[0] = i as u32;
            row.1[41] = 5000 + i as u32;
        }
        let mut out = [0u32; 42];
        let mut resync = Vec::new();
        let got = sub_44fee0_upgrade(1, 1059, true, &table, &mut out, |x| resync.push(x));
        assert_eq!(got, 1);
        assert_eq!((out[0], out[41]), (59, 5059));
        assert!(resync.is_empty());

        let mut out = [7u32; 42];
        let got = sub_44fee0_upgrade(1, 60, true, &table, &mut out, |_| {});
        assert_eq!(got, 0);
        assert_eq!(out, [7u32; 42]);

        let got = sub_44fee0_upgrade(0, 1059, true, &table, &mut out, |_| panic!("no resync"));
        assert_eq!(got, 0);

        let mut resync = Vec::new();
        let got = sub_44fee0_upgrade(1, 1059, false, &table, &mut out, |x| resync.push(x));
        assert_eq!(got, 0);
        assert_eq!(resync, vec![1]);
    }

    #[test]
    fn upgrade18_4040a0_guards_and_range_of_41c9c0_result() {
        let fields = Sub4040a0Fields {
            node: 0x1000,
            node_field16: 0x2000,
            field_248: 0x3000,
        };
        let mut q = Vec::new();
        let mut d = Vec::new();
        let ok = sub_4040a0_upgrade(
            fields,
            |eax, f, a, b| {
                q.push((eax, f.to_bits(), a, b));
                44
            },
            |eax, edx| {
                d.push((eax, edx));
                50
            },
        );
        assert!(ok);
        assert_eq!(q, vec![(0x2000, 10.0f32.to_bits(), 0, 400)]);
        assert_eq!(d, vec![(0x3000, 44)]);

        let mut calls = 0;
        let ok = sub_4040a0_upgrade(fields, |_, _, _, _| 1, |_, _| 0);
        assert!(!ok);
        let ok = sub_4040a0_upgrade(
            fields,
            |_, _, _, _| {
                calls += 1;
                0
            },
            |_, _| 104,
        );
        assert!(!ok);
        assert_eq!(calls, 1);

        for (node, field16) in [(0u32, 0x2000u32), (0x1000, 0)] {
            let ok = sub_4040a0_upgrade(
                Sub4040a0Fields {
                    node,
                    node_field16: field16,
                    field_248: 0x3000,
                },
                |_, _, _, _| panic!("missing node must skip 41CA10"),
                |_, _| panic!("missing node must skip 41C9C0"),
            );
            assert!(!ok);
        }
    }

    #[test]
    fn upgrade18_4c69f0_time_slices_second_index_and_blend_arguments() {
        let mut lookups = Vec::new();
        let mut blends = Vec::new();
        let got = sub_4c69f0_upgrade(
            13,
            1,
            0x10,
            0x20,
            |i| {
                lookups.push(i);
                if i == 1 {
                    0x100
                } else {
                    0x200
                }
            },
            |a, b, c, d, e| blends.push((a, b, c, d, e)),
        );
        assert_eq!(got, 1);
        assert_eq!(lookups, vec![1, 2]);
        assert_eq!(blends, vec![(0x100, 0x200, 0x10, 40960, 0x20)]);

        let mut lookups = Vec::new();
        let mut blend = None;
        let got = sub_4c69f0_upgrade(
            -9,
            1,
            1,
            2,
            |i| {
                lookups.push(i);
                0
            },
            |a, b, c, d, e| blend = Some((a, b, c, d, e)),
        );
        assert_eq!(got, 1);
        assert_eq!(lookups, vec![-1, 0]);
        assert_eq!(blend, Some((0, 0, 1, 57344, 2)));

        let got = sub_4c69f0_upgrade(
            13,
            0,
            0,
            0,
            |_| panic!("disabled must not lookup"),
            |_, _, _, _, _| panic!("disabled must not blend"),
        );
        assert_eq!(got, 0);
    }

    #[test]
    fn upgrade18_49f240_normalises_selector_and_uses_both_measure_paths() {
        let mut probe = 0x99u32;
        let mut selector = 0xEEu32;
        let got = sub_49f240_upgrade(
            None,
            18,
            0,
            &mut probe,
            &mut selector,
            |_| panic!("null text must not lookup font"),
            |_| panic!("null text must not measure"),
            |_, _, _, _| panic!("null text must not call 552840"),
        );
        assert_eq!(got, 5);
        assert_eq!((probe, selector), (0x99, 0xEE));

        let mut probe = 0x99u32;
        let mut selector = 0xEEu32;
        let got = sub_49f240_upgrade(
            Some("abcdef"),
            36,
            1,
            &mut probe,
            &mut selector,
            |_| panic!("dword_729284 path must not lookup font"),
            |text| {
                assert_eq!(text, "abcdef");
                21.0
            },
            |_, _, _, _| panic!("dword_729284 path must not call 552840"),
        );
        assert_eq!(got, 3);
        assert_eq!(probe, 0x99);
        assert_eq!(selector, 0);

        let mut probe = 0x99u32;
        let mut selector = 0xEEu32;
        let mut lookup_arg = Vec::new();
        let mut measure = None;
        let got = sub_49f240_upgrade(
            Some("text"),
            2,
            0,
            &mut probe,
            &mut selector,
            |norm| {
                lookup_arg.push(norm);
                0x5555
            },
            |_| panic!("flag 0 must not call 52F9D0"),
            |text, font, probe_mid, norm| {
                measure = Some((text.to_string(), font, probe_mid, norm));
                Sub49f240FontOut {
                    ecx_out: 1,
                    ebx_out: 2,
                    width: 12.9,
                    height: 3.5,
                }
            },
        );
        assert_eq!(got, 12);
        assert_eq!(probe, 0x99);
        assert_eq!(selector, 2);
        // selector 2 -> asm byte offset 2<<4 = 32 -> dword index 8; the old
        // code passed 2 (which would mean dword_5B8490[2], and a documented
        // 16*selector dword indexing would mean 32 dwords/128 bytes).
        assert_eq!(lookup_arg, vec![8]);
        assert_eq!(measure, Some(("text".to_string(), 0x5555, 16, 2)));

        // Pin the dword index for selector 1: byte offset 16 -> dword 4.
        let mut probe = 0u32;
        let mut selector = 0u32;
        let mut lookup_arg = 0u32;
        let got = sub_49f240_upgrade(
            Some("x"),
            1,
            0,
            &mut probe,
            &mut selector,
            |index| {
                lookup_arg = index;
                0
            },
            |_| panic!("flag 0 must not call 52F9D0"),
            |_, _, _, _| Sub49f240FontOut {
                ecx_out: 0,
                ebx_out: 0,
                width: 5.5,
                height: 0.0,
            },
        );
        assert_eq!(lookup_arg, 4);
        assert_eq!(got, 5);
        assert_eq!(probe, 0);
        assert_eq!(selector, 1);

        let mut probe = 0u32;
        let mut selector = 0u32;
        let got = sub_49f240_upgrade(
            Some("x"),
            18,
            0,
            &mut probe,
            &mut selector,
            |norm| {
                assert_eq!(norm, 0);
                0
            },
            |_| panic!("flag 0 must not call 52F9D0"),
            |_, _, _, _| Sub49f240FontOut {
                ecx_out: 0,
                ebx_out: 0,
                width: -7.5,
                height: 0.0,
            },
        );
        assert_eq!(got, -7);
        assert_eq!(selector, 0);
    }

    #[test]
    fn upgrade18_442e50_widget_choice_default_and_28_byte_copy() {
        let mut out = [0u32; 7];
        let events = Rc::new(RefCell::new(Vec::new()));
        let e1 = events.clone();
        let e2 = events.clone();
        let e3 = events.clone();
        let e4 = events.clone();
        let got = sub_442e50_upgrade(
            0x111,
            0x7C4B40,
            move |a1| {
                e1.borrow_mut().push(format!("gate:{a1}"));
                1
            },
            move |a1| {
                e2.borrow_mut().push(format!("lookup:{a1}"));
                0x222
            },
            move |kind, ptr| {
                e3.borrow_mut().push(format!("resolve:{kind}:{ptr:x}"));
                0x333
            },
            move |src| {
                e4.borrow_mut().push(format!("read:{src:x}"));
                [1, 2, 3, 4, 5, 6, 7]
            },
            &mut out,
        );
        assert_eq!(got, 28);
        assert_eq!(out, [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(
            *events.borrow(),
            vec![
                "gate:273".to_string(),
                "lookup:273".to_string(),
                "resolve:0:222".to_string(),
                "read:333".to_string()
            ]
        );

        let mut out = [0u32; 7];
        let events = Rc::new(RefCell::new(Vec::new()));
        let e1 = events.clone();
        let e2 = events.clone();
        let got = sub_442e50_upgrade(
            1,
            0x7C4B94,
            |_| 1,
            |_| 0x222,
            move |kind, ptr| {
                e1.borrow_mut().push(format!("resolve:{kind}:{ptr:x}"));
                0x444
            },
            move |src| {
                e2.borrow_mut().push(format!("read:{src:x}"));
                [9; 7]
            },
            &mut out,
        );
        assert_eq!(got, 28);
        assert_eq!(out, [9; 7]);
        assert_eq!(
            *events.borrow(),
            vec!["resolve:1:222".to_string(), "read:444".to_string()]
        );

        let mut out = [0u32; 7];
        let events = Rc::new(RefCell::new(Vec::new()));
        let e1 = events.clone();
        let got = sub_442e50_upgrade(
            1,
            0x1234,
            |_| 1,
            |_| 0x222,
            |_, _| panic!("other selector must not resolve"),
            move |src| {
                e1.borrow_mut().push(src);
                [5; 7]
            },
            &mut out,
        );
        assert_eq!(got, 28);
        assert_eq!(*events.borrow(), vec![FLT_5BA268]);
        assert_eq!(out, [5; 7]);

        let mut out = [0u32; 7];
        let events = Rc::new(RefCell::new(Vec::new()));
        let e1 = events.clone();
        let got = sub_442e50_upgrade(
            1,
            0x7C4B40,
            |_| 0,
            |_| panic!("gate 0 must not lookup"),
            |_, _| panic!("gate 0 must not resolve"),
            move |src| {
                e1.borrow_mut().push(src);
                [8; 7]
            },
            &mut out,
        );
        assert_eq!(got, 28);
        assert_eq!(*events.borrow(), vec![FLT_5BA268]);
    }

    #[test]
    fn upgrade18_4c6f40_magic_bound_lookup_and_four_byte_fill() {
        let mut header = Sub4c6f40Header {
            magic: 0x18A4,
            count: 4,
            entries: vec![
                Sub4c6f40Entry {
                    source_index: -1,
                    target: 0xAAAA,
                },
                Sub4c6f40Entry {
                    source_index: 0,
                    target: 0,
                },
                Sub4c6f40Entry {
                    source_index: 49,
                    target: 0,
                },
                Sub4c6f40Entry {
                    source_index: 50,
                    target: 0xBBBB,
                },
            ],
        };
        let mut lookup = Vec::new();
        let mut fills = Vec::new();
        let got = sub_4c6f40_upgrade(
            &mut header,
            |idx| {
                lookup.push(idx);
                Some(if idx == 0 { 0x1111 } else { 0x2222 })
            },
            |i, value, len| fills.push((i, value, len)),
        );
        assert_eq!(got, 1);
        assert_eq!(lookup, vec![0, 49]);
        assert_eq!(fills, vec![(0, 0xFF, 4), (3, 0xFF, 4)]);
        assert_eq!(header.entries[0].target, u32::MAX);
        assert_eq!(header.entries[1].target, 0x1111);
        assert_eq!(header.entries[2].target, 0x2222);
        assert_eq!(header.entries[3].target, u32::MAX);

        let mut bad = Sub4c6f40Header {
            magic: 6307,
            count: 1,
            entries: vec![Sub4c6f40Entry::default()],
        };
        let got = sub_4c6f40_upgrade(
            &mut bad,
            |_| panic!("bad magic must not lookup"),
            |_, _, _| panic!("bad magic must not fill"),
        );
        assert_eq!(got, 0);

        let mut header = Sub4c6f40Header {
            magic: 0x18A4,
            count: 3,
            entries: vec![
                Sub4c6f40Entry {
                    source_index: 0,
                    target: 0,
                },
                Sub4c6f40Entry {
                    source_index: 5,
                    target: 0x55,
                },
                Sub4c6f40Entry {
                    source_index: 7,
                    target: 0x77,
                },
            ],
        };
        let got = sub_4c6f40_upgrade(
            &mut header,
            |idx| {
                if idx == 0 {
                    Some(0x12)
                } else {
                    None
                }
            },
            |_, _, _| panic!("no fill in this test"),
        );
        assert_eq!(got, 0);
        assert_eq!(header.entries[0].target, 0x12);
        assert_eq!(header.entries[1].target, 0x55);
        assert_eq!(header.entries[2].target, 0x77);
    }

    #[test]
    fn upgrade18_468580_packed_offsets_submit_and_out_of_range_return() {
        let rows = [Sub468580Row {
            w_1a: 10,
            w_1c: 2,
            w_1e: -3,
            w_20: 5,
        }];
        let mut x = 0xAAAAu32;
        let mut y = 0xBBBBu32;
        let mut submits = Vec::new();
        let got = sub_468580_upgrade(0, 1, &rows, &mut x, &mut y, |eax, edx, ebx| {
            submits.push((eax, edx, ebx));
            0xABCD
        });
        assert_eq!(got, 0xABCD);
        assert_eq!((x, y), (1, 12));
        assert_eq!(submits, vec![(0, 1, 12)]);

        let mut x = 0xAAAAu32;
        let mut y = 0xBBBBu32;
        let got = sub_468580_upgrade(5, 0, &rows, &mut x, &mut y, |_, _, _| {
            panic!("out of range must not submit")
        });
        assert_eq!(got, 5);
        assert_eq!((x, y), (0xAAAA, 0xBBBB));

        let got = sub_468580_upgrade(-1, 1, &rows, &mut x, &mut y, |_, _, _| {
            panic!("negative index must not submit")
        });
        assert_eq!(got, 0xFFFF_FFFF);
        assert_eq!((x, y), (0xAAAA, 0xBBBB));
    }

    #[test]
    fn upgrade18_4a1020_event_probe_score_branch_and_fallback() {
        let rows = [
            Sub4a1020Row {
                mode: 100,
                score: 3,
            },
            Sub4a1020Row { mode: 9, score: 5 },
        ];
        let mut out = 0xFFu8;
        let mut global = 0u32;
        let mut cleared = false;
        let got = sub_4a1020_upgrade(
            1,
            &mut out,
            || 1,
            &rows,
            &mut global,
            || cleared = true,
            |o| {
                *o |= 0x80;
                13
            },
        );
        assert_eq!(got, 13);
        assert_eq!(out, 0x81);
        assert_eq!(global, 9);
        assert!(cleared);

        let mut out = 0xFFu8;
        let mut global = 0u32;
        let got = sub_4a1020_upgrade(
            1,
            &mut out,
            || 0,
            &rows,
            &mut global,
            || panic!("score 3 must not clear"),
            |_| panic!("score 3 must not use fallback"),
        );
        assert_eq!(got, 3);
        assert_eq!(out, 1);
        assert_eq!(global, 0);

        let mut out = 0u8;
        let mut global = 0u32;
        let got = sub_4a1020_upgrade(
            3,
            &mut out,
            || 1,
            &rows,
            &mut global,
            || panic!("event 3 must not clear"),
            |_| panic!("event 3 must not use fallback"),
        );
        assert_eq!(got, 2);
        assert_eq!(out, 1);

        let mut out = 0xFFu8;
        let got = sub_4a1020_upgrade(
            1,
            &mut out,
            || -1,
            &rows,
            &mut global,
            || panic!("negative probe must not clear"),
            |_| panic!("negative probe must not use fallback"),
        );
        assert_eq!(got, 2);
        assert_eq!(out, 0);

        let mut out = 0xFFu8;
        let got = sub_4a1020_upgrade(
            0,
            &mut out,
            || 1,
            &rows,
            &mut global,
            || panic!("other event must not clear"),
            |_| panic!("other event must not use fallback"),
        );
        assert_eq!(got, 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn upgrade18_47beb0_probe_gate_and_field_precedence() {
        let mut probes = Vec::new();
        let mut probe = |a1: u32| {
            probes.push(a1);
            true
        };
        assert_eq!(sub_47beb0_upgrade(0x1234, 4, 4, &mut probe), 6);
        assert_eq!(sub_47beb0_upgrade(0x1234, 4, 3, &mut probe), 7);
        assert_eq!(sub_47beb0_upgrade(0x1234, 4, 2, &mut probe), 5);
        assert_eq!(sub_47beb0_upgrade(0x1234, 3, 2, &mut probe), 7);
        assert_eq!(sub_47beb0_upgrade(0x1234, 2, 2, &mut probe), 0);
        assert_eq!(probes, vec![0x1234; 5]);

        let got = sub_47beb0_upgrade(0x1234, 4, 4, |_| false);
        assert_eq!(got, 0);
    }
}
