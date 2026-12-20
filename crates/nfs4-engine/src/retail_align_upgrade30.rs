//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Every model below was re-derived from the full x86 instruction stream of
//! the retail function (the generated C listing sometimes drops live register
//! values or folds an x87 branch into an uninitialised local).  The models
//! keep the exact field offsets, constants, call order and return paths, and
//! every function has a fresh test in this file.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00453988 - unhandled exception tail, log write and handler restore
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub453988State {
    pub dword_5c39a0: u32,
}

/// `sub_453988` computes `ebx = (ExceptionCode == 0x80000003)` but that
/// temporary is overwritten by `xor ebx, ebx` before the log call.
pub fn sub_453988_is_breakpoint(code: u32) -> bool {
    code == 0x8000_0003
}

/// `sub_453988`: call the unhandled-exception filter with the record, pass
/// its result on to `sub_453C90`, call `sub_54D4BD`, open `except.txt` with
/// mode `wt`, write the fixed message buffer `0x67EC20` when the handle is
/// non-zero (write, flush, close), clear `dword_5C39A0`, print
/// `"Exception caught!\n%s"` with that buffer, and return the previous
/// handler word (`[ebp-0x20]`).
pub fn sub_453988_upgrade(
    exception_code: u32,
    restored_handler: i32,
    state: &mut Sub453988State,
    mut unhandled_filter: impl FnMut(u32) -> i32,
    mut resume_453c90: impl FnMut(i32) -> i32,
    mut call_54d4bd: impl FnMut(),
    mut open_log: impl FnMut(u32, u32) -> u32,
    mut write_log: impl FnMut(u32, u32),
    mut flush_log: impl FnMut(u32),
    mut close_log: impl FnMut(u32),
    mut print_exception: impl FnMut(u32, u32),
) -> i32 {
    let _breakpoint = sub_453988_is_breakpoint(exception_code);
    let filter_ret = unhandled_filter(exception_code);
    let _resumed = resume_453c90(filter_ret);
    call_54d4bd();
    let handle = open_log(0x59357c, 0x593578);
    if handle != 0 {
        write_log(handle, 0x67ec20);
        flush_log(handle);
        close_log(handle);
    }
    state.dword_5c39a0 = 0;
    print_exception(0x593588, 0x67ec20);
    restored_handler
}

// ---------------------------------------------------------------------------
// 0x00485DF0 - save-slot path assembly from the slot name and suffix table
// ---------------------------------------------------------------------------

/// `sub_485DF0`: `v9 = sub_489520()`; return it when negative; require
/// `sub_487C50() != 0`; require `sub_488FF0(&name, v9) == 1`.  Build
/// `sprintf("%sSaves\%s.", sub_4FC9D0(1), name)`, append
/// `off_5B7620[dword_7273A0]`, then call `sub_551790(path)`,
/// `sub_486500(extension)` and return `sub_4860C0()`.
pub fn sub_485df0_upgrade(
    ext_table: &[&str],
    ext_index: usize,
    mut call_489520: impl FnMut() -> i32,
    mut call_487c50: impl FnMut() -> i32,
    mut call_488ff0: impl FnMut(i32, &mut String) -> i32,
    mut call_4fc9d0: impl FnMut(i32) -> String,
    mut call_551790: impl FnMut(&str),
    mut call_486500: impl FnMut(&str),
    mut call_4860c0: impl FnMut() -> i32,
) -> i32 {
    let v9 = call_489520();
    if v9 < 0 {
        return v9;
    }
    if call_487c50() == 0 {
        return 0;
    }
    let mut name = String::new();
    let r = call_488ff0(v9, &mut name);
    if r != 1 {
        return r;
    }
    let prefix = call_4fc9d0(1);
    let mut path = format!("{prefix}Saves\\{name}.");
    let ext = ext_table[ext_index];
    path.push_str(ext);
    call_551790(&path);
    call_486500(ext);
    call_4860c0()
}

// ---------------------------------------------------------------------------
// 0x0044EFE0 - active racer selection, dual list snapshot and update loop
// ---------------------------------------------------------------------------

/// `sub_44EFE0`: active racer is `racer_table[0]` when `mode == 1`, otherwise
/// `racer_table[selected_slot]`; store it at `0x661D08`.  When the first
/// racer's `+0x1EC` is non-zero call `sub_40BDF0([0x661D10[0]], active)` and
/// then `sub_445DF0`.  Copy the table into both `0x661D18` and `0x661D58`,
/// call `sub_4448D0(racer, i)`, `sub_4194F0(racer)`, `sub_4442A0(racer)` for
/// each racer, plus `sub_444880(racer)` when `dword_7C4BF4 != 4`.  Finally a
/// two-player field session returns `sub_512E40()`; other paths return the
/// racer count.
pub fn sub_44efe0_upgrade(
    mode_7c4bec: i32,
    selected_slot_7c4d24: usize,
    racer_table: &[i32],
    dword_661d10_0: i32,
    first_racer_extra_1ec: i32,
    mode_7c4bf4: i32,
    two_player_7c4be4: i32,
    out_selected: &mut i32,
    out_list_a: &mut Vec<i32>,
    out_list_b: &mut Vec<i32>,
    mut call_40bdf0: impl FnMut(i32, i32),
    mut call_445df0: impl FnMut(i32),
    mut call_4448d0: impl FnMut(i32, i32),
    mut call_4194f0: impl FnMut(i32),
    mut call_4442a0: impl FnMut(i32),
    mut call_444880: impl FnMut(i32),
    mut call_512e40: impl FnMut() -> i32,
) -> i32 {
    let active = if mode_7c4bec == 1 {
        racer_table[0]
    } else {
        racer_table[selected_slot_7c4d24]
    };
    *out_selected = active;
    if first_racer_extra_1ec != 0 {
        call_40bdf0(dword_661d10_0, active);
        call_445df0(dword_661d10_0);
    }
    out_list_a.clear();
    out_list_b.clear();
    for (i, &racer) in racer_table.iter().enumerate() {
        out_list_a.push(racer);
        out_list_b.push(racer);
        call_4448d0(racer, i as i32);
        call_4194f0(racer);
        call_4442a0(racer);
        if mode_7c4bf4 != 4 {
            call_444880(racer);
        }
    }
    if mode_7c4bf4 == 4 && two_player_7c4be4 >= 2 {
        return call_512e40();
    }
    racer_table.len() as i32
}

// ---------------------------------------------------------------------------
// 0x004469D0 - four quad vertices, four 32-byte records, combine call
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4469d0Record {
    pub matrix: [u32; 4],
    pub tail: [u32; 4],
}

/// The four vertex corners built by `sub_4469D0`, kept as raw f32 bit
/// patterns because the unmodified Y slot is copied from `a9` as an integer.
pub fn sub_4469d0_vertices(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a8: f32,
    a9: i32,
    a10: f32,
) -> [[u32; 3]; 4] {
    let y = a9 as u32;
    [
        [(a8 - a1).to_bits(), y, (a3 + a10).to_bits()],
        [(a2 + a8).to_bits(), y, (a3 + a10).to_bits()],
        [(a2 + a8).to_bits(), y, (a10 - a4).to_bits()],
        [(a8 - a1).to_bits(), y, (a10 - a4).to_bits()],
    ]
}

/// `sub_4469D0`: build the four corners, call
/// `sub_454100(eax=4, edx=&vertices, ecx=&a5, ebx=a12, stack=&records)`, then
/// write `a11` into each record's first tail dword and the 0/1 corner flags
/// into tail[2]/tail[3] (tail[1] is preserved from the `454100` record).
/// Finally call `sub_454E60(eax=&rec0, edx=&rec1, ecx=&rec3, ebx=&rec2)`.
pub fn sub_4469d0_upgrade(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: f32,
    a9: i32,
    a10: f32,
    a11: i32,
    a12: i32,
    mut build_records: impl FnMut(i32, &[[u32; 3]; 4], &[i32; 3], i32, &mut [Sub4469d0Record; 4]),
    mut combine: impl FnMut(&mut [Sub4469d0Record; 4], [usize; 4]) -> i32,
) -> i32 {
    let vertices = sub_4469d0_vertices(a1, a2, a3, a4, a8, a9, a10);
    let params = [a5, a6, a7];
    let mut records = [Sub4469d0Record::default(); 4];
    build_records(4, &vertices, &params, a12, &mut records);
    let rows: [(u32, u32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];
    for (i, (p, q)) in rows.iter().enumerate() {
        records[i].tail[0] = a11 as u32;
        records[i].tail[2] = (*p as f32).to_bits();
        records[i].tail[3] = (*q as f32).to_bits();
    }
    combine(&mut records, [0, 1, 3, 2])
}

// ---------------------------------------------------------------------------
// 0x00418630 - reciprocal-style field update with two mode caps and signs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub418630Racer {
    pub field_f8: i32,
    pub field_804: f32,
    pub flags_1f8: u8,
    pub field_218_14: i32,
    pub byte_5a9: u8,
}

/// `sub_418630`: `v = sub_41D600([a1+0xF8]) + 1.0`; when flag `+0x1F8 & 0x10`
/// is set and `[[a1+0x218]+0x14]` is 63/64, take `min(v, 15.6460505)` or
/// `min(v, 11.1757498)`.  Then take `min(v, sub_4180F0(a1))`.  Flip the sign
/// (XOR bit 7 of byte `+0x807`) when `dword_7C4CF0 != 0`, and again when
/// `byte[a1+0x5A9] & 2 != 0`.
pub fn sub_418630_upgrade(
    racer: &mut Sub418630Racer,
    global_7c4cf0: bool,
    mut call_41d600: impl FnMut(i32) -> f32,
    mut call_4180f0: impl FnMut(&Sub418630Racer) -> f32,
) -> f32 {
    const CAP_63: u32 = 0x417a_5639;
    const CAP_64: u32 = 0x4132_cfdf;
    let mut v = call_41d600(racer.field_f8) + 1.0;
    if racer.flags_1f8 & 0x10 != 0 {
        if racer.field_218_14 == 63 {
            let cap = f32::from_bits(CAP_63);
            if v > cap {
                v = cap;
            }
        } else if racer.field_218_14 == 64 {
            let cap = f32::from_bits(CAP_64);
            if v > cap {
                v = cap;
            }
        }
    }
    let limit = call_4180f0(racer);
    if v > limit {
        v = limit;
    }
    let mut bits = v.to_bits();
    if global_7c4cf0 {
        bits ^= 0x8000_0000;
    }
    if racer.byte_5a9 & 2 != 0 {
        bits ^= 0x8000_0000;
    }
    racer.field_804 = f32::from_bits(bits);
    racer.field_804
}

// ---------------------------------------------------------------------------
// 0x00461DC0 - sqrt(power) and the 0.6 drag / clamp / zero state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub461dc0Racer {
    pub flag4: u8,
    pub field_14: f32,
    pub field_18: f32,
    pub field_1c: f32,
    pub field_d8: f32,
    pub field_dc: f32,
    pub field_19c: f32,
    pub field_330: i32,
    pub field_138: i32,
    pub field_144: i32,
}

/// `sub_461DC0` only runs when `dword_853B5C >= dword_853B64` and `a1+4 != 0`.
/// It calls `sub_4E9A50(a1+0xA4, a1+0xC8, a1+8)` and stores `+0xD8`, calls
/// `sub_4F3FC0(a1)` and stores `+0xDC`, computes
/// `sqrt(field_14^2 + field_1C^2)` into `+0x19C`, then branches on the bits of
/// `+0xDC >= 0x3F19999A` (drag: `+0x18 += -0.30656251`, call `sub_4F5F20`),
/// else `+0x330 != 0` (`+0x18 = max(+0x18, 0)`), else `+0x18 = 0`.  Lastly
/// when `+0x138 != 0 && +0x144 == 0` it calls `sub_4F63D0(a1)`.
pub fn sub_461dc0_upgrade(
    racer: &mut Sub461dc0Racer,
    dword_853b5c: i32,
    dword_853b64: i32,
    mut call_4e9a50: impl FnMut(&Sub461dc0Racer) -> f32,
    mut call_4f3fc0: impl FnMut(&mut Sub461dc0Racer) -> f32,
    mut call_4f5f20: impl FnMut(&mut Sub461dc0Racer),
    mut call_4f63d0: impl FnMut(&mut Sub461dc0Racer),
) {
    if dword_853b5c < dword_853b64 || racer.flag4 == 0 {
        return;
    }
    racer.field_d8 = call_4e9a50(racer);
    racer.field_dc = call_4f3fc0(racer);
    racer.field_19c = (racer.field_14 * racer.field_14 + racer.field_1c * racer.field_1c).sqrt();
    if (racer.field_dc.to_bits() as i32) >= 0x3f19_999a {
        racer.field_18 += f32::from_bits(0xbe9c_f5c3);
        call_4f5f20(racer);
    } else if racer.field_330 != 0 {
        if racer.field_18 < 0.0 {
            racer.field_18 = 0.0;
        }
    } else {
        racer.field_18 = 0.0;
    }
    if racer.field_138 != 0 && racer.field_144 == 0 {
        call_4f63d0(racer);
    }
}

// ---------------------------------------------------------------------------
// 0x0043C260 - camera slot selection, kind-19 redirect and 96-byte cache copy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub43c260State {
    pub mode_7c4bec: i32,
    pub slot_ptr_661950: [i32; 2],
    pub slot_kind_661950: [i32; 2],
    pub alt_ptr_661958: [i32; 2],
    pub redirect_index_660e88_170: [i32; 2],
    pub redirect_table_660df0: Vec<i32>,
    pub cache_66183c: [[u32; 24]; 2],
}

/// `sub_43C260`: slot is `a1 & 1` when `dword_7C4BEC == 1`, else 0.  When the
/// selected slot pointer is non-zero and its first dword is 19, remember the
/// old pointer and replace the slot with
/// `dword_660DF0[2 * [[dword_660E88[slot] + 368]] + slot]`.  Call
/// `sub_43BE50(eax=obj, edx=a2+3, ecx=a3, ebx=a2)`; on redirect call
/// `sub_43BCA0(eax=a2+3, edx=a2, ebx=a3, ecx=slot, st1=a4, st0=a5)` and
/// restore the slot pointer.  Call `sub_43C1C0(eax=a2, ecx=residual)`.
/// When `a3 == 0`, copy all 24 dwords of `a2` into `0x66183C + 96*slot` and
/// return `96*slot`; otherwise return the `43C1C0` result.
pub fn sub_43c260_upgrade(
    al: u8,
    a3: i32,
    a4: f64,
    a5: f64,
    view: &mut [u32; 24],
    state: &mut Sub43c260State,
    mut call_43be50: impl FnMut(i32, &mut [u32; 24], i32) -> i32,
    mut call_43bca0: impl FnMut(&mut [u32; 24], i32, i32, f64, f64) -> i32,
    mut call_43c1c0: impl FnMut(&mut [u32; 24], i32) -> i32,
) -> i32 {
    let slot = if state.mode_7c4bec == 1 {
        (al & 1) as usize
    } else {
        0
    };
    let mut redirected = false;
    let mut saved = 0;
    if state.slot_ptr_661950[slot] != 0 && state.slot_kind_661950[slot] == 19 {
        redirected = true;
        saved = state.slot_ptr_661950[slot];
        let idx = state.redirect_index_660e88_170[slot] as usize;
        let new_ptr = state.redirect_table_660df0[2 * idx + slot];
        state.slot_ptr_661950[slot] = new_ptr;
    }
    let obj = if state.alt_ptr_661958[slot] != 0 {
        state.alt_ptr_661958[slot]
    } else {
        state.slot_ptr_661950[slot]
    };
    let mut residual_ecx = call_43be50(obj, view, a3);
    if redirected {
        residual_ecx = call_43bca0(view, a3, slot as i32, a4, a5);
        state.slot_ptr_661950[slot] = saved;
    }
    let result = call_43c1c0(view, residual_ecx);
    if a3 == 0 {
        state.cache_66183c[slot] = *view;
        return 96 * slot as i32;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0048E800 - comma token lookup, kEnum parsing and 2363-name table
// ---------------------------------------------------------------------------

fn sub_48e800_parse_enum(token: &str) -> Option<i32> {
    let rest = token.strip_prefix("kEnum")?.trim_start();
    let bytes = rest.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    rest[..i].parse::<i32>().ok()
}

/// `sub_48E800`: copy `a1`, tokenize on the comma delimiter, and inspect only
/// token number `a2`.  `sscanf(token, "kEnum%d")` wins first; otherwise a
/// token that starts with `kText` or `kMenu` is compared with all 2363
/// strings of `off_5C09A8`.  Returns the parsed value / table index, or -1.
pub fn sub_48e800_upgrade(
    input: &str,
    token_index: usize,
    mut table_equal: impl FnMut(&str, usize) -> bool,
) -> i32 {
    let tokens: Vec<&str> = input.split(',').filter(|s| !s.is_empty()).collect();
    for (i, token) in tokens.iter().enumerate() {
        if i == token_index {
            if let Some(v) = sub_48e800_parse_enum(token) {
                return v;
            }
            if token.starts_with("kText") || token.starts_with("kMenu") {
                for k in 0..2363 {
                    if table_equal(token, k) {
                        return k as i32;
                    }
                }
            }
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x00486910 - menu binding switch and 4820F0 registration argument block
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub486910RegisterArgs {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub stack: [i32; 6],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub486910State {
    pub dword_7274c0: i32,
    pub dword_726eec: i32,
    pub dword_7274b8: i32,
    pub dword_7274bc: i32,
    pub dword_726ee4: i32,
    pub dword_726ee8: i32,
    pub name_5b7640: String,
}

/// `sub_486910`: store `a1` in `dword_7274C0`; for `a1` 0..3 set the three
/// handler fields from the jump table at `0x4868F4` (lookup calls with eax =
/// 0x248/0x249/0x24B/0x24A and ecx = 0x485390/incoming a2/incoming a2/
/// 0x4855F0).  Then look up 0x32E and 0x2FD (530080 preserves ecx/edx), copy
/// `0x7C4B30` to `0x5B7640`, and call
/// `sub_4820F0(eax=1, edx=0x726EEC, ecx=0x726EE4, ebx=2, stack=[0, 0x5B7640,
/// 0x0A, 0, 0x486780, -1])`.
pub fn sub_486910_upgrade(
    state: &mut Sub486910State,
    a1: i32,
    a2_ecx: i32,
    name_source_7c4b30: &str,
    mut lookup_530080: impl FnMut(i32, i32) -> i32,
    mut call_4820f0: impl FnMut(Sub486910RegisterArgs) -> i32,
) -> i32 {
    state.dword_7274c0 = a1;
    let mut residual_ecx = a2_ecx;
    match a1 {
        0 => {
            let r = lookup_530080(0x248, 0x485390);
            state.dword_726eec = r;
            state.dword_7274b8 = 0x4853e0;
            state.dword_7274bc = 0x485390;
            residual_ecx = 0x485390;
        }
        1 => {
            let r = lookup_530080(0x249, a2_ecx);
            state.dword_726eec = r;
            state.dword_7274b8 = 0x4857c0;
            state.dword_7274bc = 0x485860;
        }
        2 => {
            let r = lookup_530080(0x24b, a2_ecx);
            state.dword_726eec = r;
            state.dword_7274b8 = 0x4858b0;
            state.dword_7274bc = 0x485a20;
        }
        3 => {
            let r = lookup_530080(0x24a, 0x4855f0);
            state.dword_726eec = r;
            state.dword_7274b8 = 0x485640;
            state.dword_7274bc = 0x4855f0;
            residual_ecx = 0x4855f0;
        }
        _ => {}
    }
    state.dword_726ee4 = lookup_530080(0x32e, residual_ecx);
    state.dword_726ee8 = lookup_530080(0x2fd, residual_ecx);
    state.name_5b7640 = name_source_7c4b30.to_string();
    call_4820f0(Sub486910RegisterArgs {
        eax: 1,
        edx: 0x726eec,
        ecx: 0x726ee4,
        ebx: 2,
        stack: [0, 0x5b7640, 0x0a, 0, 0x486780, -1],
    })
}

// ---------------------------------------------------------------------------
// 0x004AB490 - logo/screen probe and resource name construction
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4ab490State {
    pub word_60: u16,
    pub word_62: u16,
    pub global_729290: i32,
}

/// `sub_4AB490`: clear word `+0x60`; probe `nfslogo` and call `sub_487110`
/// when found.  Probe `screen`: if found build `prefix+s`; else clear
/// `+0x62`, return `a1` when `+0x58 == 0`, return `sub_534620(+0x58)` (storing
/// its low word at `+0x60`) when `+0x5C == 0`, otherwise use either
/// `".\fedata\%s"` (when the first byte is 1, skipping that byte) or
/// `prefix+s`.  The final path goes through `sub_4922C0`, calls
/// `sub_534620(+0x58)`, stores its low word, restores `dword_729290` and
/// returns the saved old value.
pub fn sub_4ab490_upgrade(
    a1_id: i32,
    field_18: i32,
    field_58: i32,
    name_5c: Option<&str>,
    state: &mut Sub4ab490State,
    mut probe_47ed80: impl FnMut(i32, &str) -> i32,
    mut call_487110: impl FnMut(),
    mut prefix_4fc9d0: impl FnMut(i32) -> String,
    mut call_4922c0: impl FnMut(&str) -> i32,
    mut call_534620: impl FnMut(i32) -> i32,
) -> i32 {
    state.word_60 = 0;
    if probe_47ed80(field_18, "nfslogo") != 0 {
        call_487110();
    }
    let path;
    if probe_47ed80(field_18, "screen") != 0 {
        path = format!("{}{}", prefix_4fc9d0(0xb), name_5c.unwrap_or(""));
    } else {
        state.word_62 = 0;
        if field_58 == 0 {
            return a1_id;
        }
        let Some(name) = name_5c else {
            let ret = call_534620(field_58);
            state.word_60 = ret as u16;
            return ret;
        };
        if name.as_bytes().first() == Some(&1) {
            path = format!(".\\fedata\\{}", &name[1..]);
        } else {
            path = format!("{}{}", prefix_4fc9d0(0xb), name);
        }
    }
    let saved = state.global_729290;
    state.global_729290 = call_4922c0(&path);
    let ret = call_534620(field_58);
    state.word_60 = ret as u16;
    state.global_729290 = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x0040B510 - racer linked-list dispatch for byte 1132/1134
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub40b510Racer {
    pub ptr: i32,
    pub link_5b0: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub40b510State {
    pub racers_661c48: Vec<Sub40b510Racer>,
    pub slot_5cca20: Vec<i32>,
    pub slot_5cca28: Vec<i32>,
    pub slot_flags_6c5: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub40b510Actor {
    pub ptr: i32,
    pub byte_1132: u8,
    pub byte_1134: u8,
    pub flags_1f8: u8,
    pub index_1ec: usize,
}

/// `sub_40B510`: only when `dword_7C4BEC == 0`; when byte `1132` is set, call
/// `sub_40A040(actor, 1, racer)` for each racer whose `+0x5B0 == actor`.  With
/// zero matches and flag `0x1F8 & 4`, resolve `other = dword_5CCA20[+0x1EC]`
/// (non-zero and different), require `byte[other+0x6C5] & 4 == 0`, call
/// `sub_409600(actor, 25, other)` and clear `dword_5CCA28[index]`.  When byte
/// `1134` is set, call `sub_40A040(actor, 2, racer)` for every matching racer.
/// The return is `actor` on early exits and the racer count after the
/// byte-1134 loop has run.
pub fn sub_40b510_upgrade(
    actor: &Sub40b510Actor,
    state: &mut Sub40b510State,
    mode_7c4bec: i32,
    mut call_40a040: impl FnMut(i32, i32, i32),
    mut call_409600: impl FnMut(i32, i32, i32),
) -> i32 {
    if mode_7c4bec != 0 {
        return actor.ptr;
    }
    if actor.byte_1132 != 0 {
        let mut matched = 0;
        for racer in &state.racers_661c48 {
            if racer.link_5b0 == actor.ptr {
                call_40a040(actor.ptr, 1, racer.ptr);
                matched += 1;
            }
        }
        if matched == 0 && actor.flags_1f8 & 4 != 0 {
            let idx = actor.index_1ec;
            let other = state.slot_5cca20[idx];
            if other != 0 && other != actor.ptr && state.slot_flags_6c5[idx] & 4 == 0 {
                call_409600(actor.ptr, 25, other);
                state.slot_5cca28[idx] = 0;
            }
        }
    }
    if actor.byte_1134 == 0 {
        return actor.ptr;
    }
    for racer in &state.racers_661c48 {
        if racer.link_5b0 == actor.ptr {
            call_40a040(actor.ptr, 2, racer.ptr);
        }
    }
    state.racers_661c48.len() as i32
}

// ---------------------------------------------------------------------------
// 0x0046F7A0 - zero-padded car list label and clamped screen text
// ---------------------------------------------------------------------------

/// Reproduces the label part of `sub_46F7A0`:
/// `sprintf("%s%0*d", prefix, 4 - prefix.len(), number)`.
pub fn sub_46f7a0_label(prefix: &str, number: i32) -> String {
    let width = 4 - prefix.len() as i32;
    if width > 0 {
        format!("{prefix}{number:0width$}", width = width as usize)
    } else {
        format!("{prefix}{number}")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub46f7a0Entry {
    pub field_58: i32,
    pub byte_0b: u8,
    pub prefix_5c: String,
    pub name_64: Option<String>,
    pub number_74: i32,
    pub dword_0a: i32,
    pub dword_0c: i32,
}

/// `sub_46F7A0`: disabled when `+0x58 == 0`; color base is 255 or 64 when
/// `byte[+0xB] & 8`; format the `%s%0*d` label.  If `name_64` is non-empty,
/// set `dword_729290 = sub_4922C0("%s%s", sub_4FC9D0(0xB), name)`.  Call
/// `sub_534620(label)`, sign-extend its low 16 bits and, when positive, call
/// `sub_536110(eax=value, edx=[+0xA]>>16, ebx=[+0xC]>>16, ecx=(color<<24)|
/// 0xFFFFFF)`.  Restore `dword_729290` and return 0.
pub fn sub_46f7a0_upgrade(
    entry: &Sub46f7a0Entry,
    global_729290: &mut i32,
    mut call_4fc9d0: impl FnMut(i32) -> String,
    mut call_4922c0: impl FnMut(&str) -> i32,
    mut call_534620: impl FnMut(&str) -> i32,
    mut call_536110: impl FnMut(i32, i32, i32, i32),
) -> i32 {
    if entry.field_58 == 0 {
        return 0;
    }
    let mut color = 0xFFu32;
    if entry.byte_0b & 8 != 0 {
        color = 0x40;
    }
    let saved = *global_729290;
    let label = sub_46f7a0_label(&entry.prefix_5c, entry.number_74);
    if let Some(name) = entry.name_64.as_deref() {
        if !name.is_empty() {
            let prefix = call_4fc9d0(0xb);
            *global_729290 = call_4922c0(&format!("{prefix}{name}"));
        }
    }
    let raw = call_534620(&label);
    let v11 = (raw as i16) as i32;
    if v11 > 0 {
        let packed = ((color << 24) | 0x00ff_ffff) as i32;
        call_536110(v11, entry.dword_0a >> 16, entry.dword_0c >> 16, packed);
    }
    *global_729290 = saved;
    0
}

// ---------------------------------------------------------------------------
// 0x0047CD70 - menu mode 1 roll state machine and 4820F0 panel registration
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub47cd70Register {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub stack: [i32; 6],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub47cd70State {
    pub modulus_68c63c: i32,
    pub value_7c3c4c: i32,
    pub result_68c624: i32,
    pub strings_68c5c4: [i32; 4],
}

/// `sub_47CD70`: outputs 0; for mode 1 uses `sub_4819F0()`.  When
/// `dword_68C63C <= 1`, state 0 takes the 4820F0 path, state 1 calls
/// `47C4F0(2)`, state 2 sets the out byte; when the modulus is > 1 a jump table
/// at `0x47CD5C` adds the roll case (state 0: `value=(value+1)%modulus` and
/// `sub_47C720`), the same state-1 registration and state-3 flag.  Mode 3
/// sets the out byte and calls `sub_49EA00`; returns 0.
pub fn sub_47cd70_upgrade(
    mode: i32,
    out: &mut u8,
    state: &mut Sub47cd70State,
    mut current_state: impl FnMut() -> i32,
    mut lookup_530080: impl FnMut(i32) -> i32,
    mut call_47c4f0: impl FnMut(i32, i32),
    mut call_47c720: impl FnMut(i32, i32) -> i32,
    mut call_4820f0: impl FnMut(Sub47cd70Register) -> i32,
    mut call_49ea00: impl FnMut(),
) -> i32 {
    *out = 0;
    if mode == 1 {
        let v4 = current_state();
        let mut do_register = false;
        let mut do_reset = false;
        if state.modulus_68c63c <= 1 {
            if v4 < 1 {
                if v4 == 0 {
                    do_register = true;
                }
            } else if v4 <= 1 {
                do_reset = true;
            } else if v4 == 2 {
                *out = 1;
            }
        } else {
            match v4 {
                0 => {
                    let next = state.value_7c3c4c.wrapping_add(1);
                    let quotient = next / state.modulus_68c63c;
                    let remainder = next % state.modulus_68c63c;
                    state.value_7c3c4c = remainder;
                    state.result_68c624 = call_47c720(1, quotient);
                }
                1 => do_register = true,
                2 => do_reset = true,
                3 => *out = 1,
                _ => {}
            }
        }
        if do_reset {
            call_47c4f0(2, 1);
            *out = 0;
        }
        if do_register {
            *out = 0;
            state.strings_68c5c4 = [
                lookup_530080(0x21c),
                lookup_530080(0x219),
                lookup_530080(0x32e),
                lookup_530080(0x2fd),
            ];
            call_4820f0(Sub47cd70Register {
                eax: 2,
                edx: 0x68c5c4,
                ecx: 0x68c5cc,
                ebx: 2,
                stack: [0, 0x7c3c50, 0x1d, 4, 0x47cc50, -1],
            });
        }
    }
    if mode == 3 {
        *out = 1;
        call_49ea00();
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0047C870 - confirmation state machine with 15 waits and result 5
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub47c870State {
    pub copied_7c3c6e: String,
}

/// `sub_47C870`: read the name (`4820E0`) and state (`4819F0`); output starts
/// 0.  For mode 1 with state 1 set out=1; with state 0 copy the name when
/// `47C200(name)` passes, call `4F1EF0(name, &ctx)`, and on success set out=1,
/// call `481FF0(0x216)`, `492760` 15 times, then `4F1C50(&ctx)`; if that is
/// non-zero set result=5 and call `481E20(result)` plus one more `492760`.
/// Every mode-1 path calls `49EA00`; mode 3 sets out=1 and calls `49EA00`.
pub fn sub_47c870_upgrade(
    mode: i32,
    out: &mut u8,
    state: &mut Sub47c870State,
    mut get_name_4820e0: impl FnMut() -> String,
    mut get_state_4819f0: impl FnMut() -> i32,
    mut confirm_47c200: impl FnMut(&str) -> i32,
    mut begin_4f1ef0: impl FnMut(&str, &mut i32) -> i32,
    mut call_481ff0: impl FnMut(i32),
    mut wait_492760: impl FnMut(),
    mut end_4f1c50: impl FnMut(&i32) -> i32,
    mut call_481e20: impl FnMut(i32),
    mut call_49ea00: impl FnMut(),
) -> i32 {
    let mut result = 0;
    let name = get_name_4820e0();
    *out = 0;
    let st = get_state_4819f0();
    if mode == 1 {
        if st != 0 {
            if st == 1 {
                *out = 1;
            }
        } else if confirm_47c200(&name) != 0 {
            state.copied_7c3c6e = name.clone();
            let mut ctx = 0i32;
            if begin_4f1ef0(&name, &mut ctx) != 0 {
                *out = 1;
                call_481ff0(0x216);
                for _ in 0..15 {
                    wait_492760();
                }
                let r = end_4f1c50(&ctx);
                if r != 0 {
                    result = 5;
                    call_481e20(r);
                    wait_492760();
                }
            }
        }
        call_49ea00();
    }
    if mode == 3 {
        *out = 1;
        call_49ea00();
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00403AF0 - slipstream attachment gate and agent counter updates
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub403af0Agent {
    pub ptr: i32,
    pub field_30: i32,
    pub field_64: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub403af0Actor {
    pub ptr: i32,
    pub flags_1f8: u8,
    pub f_824: f32,
    pub attached_5b0: i32,
    pub attached_flags_1f8: u8,
    pub agent_5b4: i32,
    pub byte_6c4: u8,
}

/// `sub_403AF0`: gate is `(a2+0x1F8)&1`, `(a1+0x6C4)&0x80 == 0`,
/// `(a1+0x1F8)&4 == 0`, and `a1.f824 < 1.0 || a2.f824/a1.f824 > 1.2`.
/// Counts `agent+0x30` in the attached branch (only if linked actor differs
/// and a2 has flag 4) or when a1 has no link and `agent+0x64 == 0`.  When
/// `sub_401530(a2)` is true and all latch conditions pass, calls
/// `401C90(a1)` when attached, `401600(a1)` and
/// `401940(1, a1, a2, 0)`; otherwise zeroes `agent+0x30` and returns the
/// agent pointer loaded at `0x403C34`.
pub fn sub_403af0_upgrade(
    a1: &Sub403af0Actor,
    a2: &Sub403af0Actor,
    agents: &mut [Sub403af0Agent],
    mut call_401530: impl FnMut(i32) -> i32,
    mut call_401c90: impl FnMut(i32),
    mut call_401600: impl FnMut(i32),
    mut call_401940: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    if a2.flags_1f8 & 1 == 0 {
        return a2.ptr;
    }
    if a1.byte_6c4 & 0x80 != 0 {
        return a1.ptr;
    }
    if a1.flags_1f8 & 4 != 0 {
        return a1.ptr;
    }
    if !(a1.f_824 < 1.0 || a2.f_824 / a1.f_824 > 1.2) {
        return a1.ptr;
    }
    if a1.attached_5b0 != 0 {
        if a1.attached_5b0 != a2.ptr && a2.flags_1f8 & 4 != 0 {
            if let Some(agent) = agents.iter_mut().find(|x| x.ptr == a2.agent_5b4) {
                agent.field_30 += 1;
            }
        }
    } else if a2.agent_5b4 != 0 {
        if let Some(agent) = agents.iter_mut().find(|x| x.ptr == a2.agent_5b4) {
            if agent.field_64 == 0 {
                agent.field_30 += 1;
            }
        }
    }
    if call_401530(a2.ptr) != 0 {
        if a1.attached_5b0 == 0
            || a1.attached_5b0 == a2.ptr
            || a2.flags_1f8 & 4 == 0
            || a1.attached_flags_1f8 & 4 != 0
        {
            return a1.ptr;
        }
        if a1.agent_5b4 != 0 {
            call_401c90(a1.ptr);
        }
        call_401600(a1.ptr);
        return call_401940(1, a1.ptr, a2.ptr, 0);
    }
    if let Some(agent) = agents.iter_mut().find(|x| x.ptr == a2.agent_5b4) {
        agent.field_30 = 0;
        return agent.ptr;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0046E4D0 - device volume payload, before/after hooks, recursive 16/19
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46e4d0Payload {
    pub first: i32,
    pub second: i32,
    pub third: i32,
    pub fourth: i32,
    pub percent_scaled: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub46e4d0State {
    pub handles_689448: [i32; 16],
    pub flags_68952c_bit3: [bool; 16],
    pub repeat_count_689db0: i32,
}

fn sub_46e4d0_run(
    device: i32,
    percent: i32,
    state: &mut Sub46e4d0State,
    before: &mut impl FnMut(i32),
    send_virtual: &mut impl FnMut(i32, i32, &Sub46e4d0Payload) -> i32,
    after: &mut impl FnMut(i32),
) -> i32 {
    if device == 16 || device == 19 {
        let mut result = device;
        for i in 0..16 {
            result = sub_46e4d0_run(i, percent, state, before, send_virtual, after);
        }
        return result;
    }
    if !(0..16).contains(&device) {
        return device;
    }
    let idx = device as usize;
    if state.handles_689448[idx] == 0 || !state.flags_68952c_bit3[idx] {
        return device;
    }
    let scaled = if percent > 100 {
        10000
    } else if percent < 0 {
        0
    } else {
        percent * 100
    };
    let payload = Sub46e4d0Payload {
        first: 20,
        second: 16,
        third: 0,
        fourth: 0,
        percent_scaled: scaled,
    };
    for j in 0..state.repeat_count_689db0 {
        before(j as i16 as i32);
    }
    send_virtual(state.handles_689448[idx], 7, &payload);
    for j in 0..state.repeat_count_689db0 {
        after(j as i16 as i32);
    }
    state.repeat_count_689db0
}

/// `sub_46E4D0`: devices 16 and 19 recurse over 0..16 and return the last
/// child's result.  Other devices require a handle in `dword_689448` and
/// bit 3 of the byte at `0x68952C + 136*device`, then send a five-dword
/// payload `[20, 16, 0, 0, clamp(percent*100, 0, 10000)]` to virtual method
/// 7 with `dword_689DB0` before-hook and after-hook calls, and return that
/// count.
pub fn sub_46e4d0_upgrade(
    device: i32,
    percent: i32,
    state: &mut Sub46e4d0State,
    mut before: impl FnMut(i32),
    mut send_virtual: impl FnMut(i32, i32, &Sub46e4d0Payload) -> i32,
    mut after: impl FnMut(i32),
) -> i32 {
    sub_46e4d0_run(
        device,
        percent,
        state,
        &mut before,
        &mut send_virtual,
        &mut after,
    )
}

// ---------------------------------------------------------------------------
// 0x004B1AA0 - replace file extension with qfs/fsh and load five archive slots
// ---------------------------------------------------------------------------

/// `sub_4B1AA0`: after `strrchr(path, '.')` write `qfs`; if `sub_547DE0(path)`
/// is true call `sub_553B30(path, 0x10)`, otherwise write `fsh` and call
/// `sub_548540(path, 0x10)`.  For i=0..4 format `%04d`, call
/// `sub_54CF60(handle, name)` and `sub_5348B0(table_741A08[3*i], result, 3,
/// 0x100)`.  Finally return `sub_545B30(handle)`.
pub fn sub_4b1aa0_upgrade(
    path: &str,
    mut call_547de0: impl FnMut(&str) -> i32,
    mut call_553b30: impl FnMut(&str, i32) -> i32,
    mut call_548540: impl FnMut(&str, i32) -> i32,
    mut call_54cf60: impl FnMut(i32, &str) -> i32,
    table_741a08: &[i32],
    mut call_5348b0: impl FnMut(i32, i32, i32, i32),
    mut call_545b30: impl FnMut(i32) -> i32,
) -> i32 {
    let dot = path.rfind('.').expect("retail path has an extension") as usize;
    let qfs_path = format!("{}{}", &path[..=dot], "qfs");
    let handle;
    if call_547de0(&qfs_path) != 0 {
        handle = call_553b30(&qfs_path, 0x10);
    } else {
        let fsh_path = format!("{}{}", &path[..=dot], "fsh");
        handle = call_548540(&fsh_path, 0x10);
    }
    for i in 0..5 {
        let name = format!("{i:04}");
        let v14 = call_54cf60(handle, &name);
        call_5348b0(table_741a08[3 * i], v14, 3, 0x100);
    }
    call_545b30(handle)
}

// ---------------------------------------------------------------------------
// 0x004C3440 - profile table selection and full camera-slot record initialise
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4c3440Profile {
    pub first_11_bytes: [u8; 11],
    pub dwords: [i32; 13],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4c3440State {
    pub head_00: [u8; 11],
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub bytes_28: [u8; 4],
    pub field_2c: i32,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub field_3c: [i32; 7],
    pub field_58: [i32; 3],
    pub field_64: i32,
    pub field_68: i32,
}

/// `sub_4C3440`: selects `byte_7C4B30` for a3=0 or `byte_7C4B84` for a3=1
/// (other a3 leaves the selector uninitialised, modelled as None).  Copies
/// table dwords 4,6,7,9,10,11,12 to offsets 0x14,0x20,0x24,0x2C,0x30,0x34,
/// 0x38, reads `sub_4510F0(0, 0x7C4CDC, &cfg, 0)` into dword +0x18 = cfg[3],
/// sets +0x1C=1 and four bytes from cfg+0x90..0x93, uses `strncpy_(a1, table,
/// 0xB)` for the first 11 bytes, writes +0x64=0, +0x68=a2, copies the 7
/// dwords at `0x5BA268` into +0x3C, looks up `sub_4728B0(field_14)` and
/// copies three dwords into +0x58..+0x60, returning that lookup pointer.
pub fn sub_4c3440_upgrade(
    a2: i32,
    a3: i32,
    profiles: &[Sub4c3440Profile; 2],
    state: &mut Sub4c3440State,
    mut read_cfg_4510f0: impl FnMut(&mut i32, &mut [u8; 4]),
    lookup_dwords: [i32; 3],
    mut call_4728b0: impl FnMut(i32) -> i32,
) -> Option<i32> {
    if a3 != 0 && a3 != 1 {
        return None;
    }
    let profile = &profiles[a3 as usize];
    let mut cfg_dword = 0i32;
    let mut cfg_bytes = [0u8; 4];
    read_cfg_4510f0(&mut cfg_dword, &mut cfg_bytes);
    state.field_14 = profile.dwords[4];
    state.field_64 = 0;
    state.field_20 = profile.dwords[6];
    state.field_24 = profile.dwords[7];
    state.head_00 = profile.first_11_bytes;
    state.field_18 = cfg_dword;
    state.field_1c = 1;
    state.bytes_28 = cfg_bytes;
    state.field_2c = profile.dwords[9];
    state.field_30 = profile.dwords[10];
    state.field_34 = profile.dwords[11];
    state.field_38 = profile.dwords[12];
    state.field_68 = a2;
    state.field_3c = [
        0x3f80_0000,
        0,
        0x3f80_0000,
        0x3f80_0000,
        0x3f80_0000,
        0x3f80_0000,
        0x3f80_0000,
    ];
    let ptr = call_4728b0(state.field_14);
    state.field_58 = lookup_dwords;
    Some(ptr)
}

// ---------------------------------------------------------------------------
// 0x00465DD0 - three-row menu titles, active bits and selected mode index
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub465dd0State {
    pub titles: [String; 3],
    pub active_5b296c: [u16; 3],
    pub labels_5b2964: [u16; 3],
    pub selected_682520: i32,
}

/// `sub_465DD0`: `4510F0(0x7C4B80, 0x7C4CDC, &cfg, 0)` returns a config whose
/// dword at +0x0C is read from `[ebp-0x2A]`; clears 8 bytes at `0x5B296C`
/// and fills three rows.  For i=0..2: equality `i+1 == v8+1` gives string id
/// 352 and active 1; `i+1 <= v8` gives 350 and active 0; the rest gives 351
/// and active 1.  Formats `"%s %d (%s)"` with string 0x157, i+1, and
/// `sub_530080(v12)` into `0x682528 + 128*i`, stores label `i+0xA49`, then
/// picks `dword_682520` as the first active index (0, 1 or 2).  Returns 3.
pub fn sub_465dd0_upgrade(
    load_cfg_4510f0: impl FnOnce() -> i32,
    mut call_530080: impl FnMut(i32) -> String,
    state: &mut Sub465dd0State,
) -> i32 {
    let v8 = load_cfg_4510f0();
    state.active_5b296c = [0; 3];
    for i in 0..3 {
        let (v12, active) = if i as i32 + 1 == v8 + 1 {
            (352, 1)
        } else if (i as i32 + 1) <= v8 {
            (350, 0)
        } else {
            (351, 1)
        };
        state.active_5b296c[i] = active;
        let head = call_530080(0x157);
        let tail = call_530080(v12);
        state.titles[i] = format!("{} {} ({})", head, i + 1, tail);
        state.labels_5b2964[i] = (i + 0xa49) as u16;
    }
    state.selected_682520 = if state.active_5b296c[0] != 0 {
        0
    } else if state.active_5b296c[1] != 0 {
        1
    } else {
        2
    };
    3
}

// ---------------------------------------------------------------------------
// 0x00477380 - progress/record gating return-path selection
// ---------------------------------------------------------------------------

/// `sub_477380`: below `dword_7C4CE0 == 1` returns the literal pointer
/// `0x5946B6`.  Otherwise calls `451120(0x7C4CE0,0,&v6)`,
/// `451060(0x7C4B80,0x7C4CE0,&v4)`; if non-zero and `v4[2] != -1` returns
/// `530080(0x1B8)`.  Else reads `v9=476460()`, `451150(&v6[v9+13],0,&v5)`,
/// `476BF0(0x7C4B80)` and compares with `v5[2]` as float bits (less than ->
/// `530080(0x1B0)`).  Then `v10=450FC0(1,0x7C4B80)`; when `v5[1]==2 &&
/// v5[1] > v10` returns `530080(0x1A6)`, else `476DD0(0x7C4B40,&v5)` chooses
/// `530080(0x1AB)` when zero and `530080(0x17A)` when non-zero.
pub fn sub_477380_upgrade(
    dword_7c4ce0: i32,
    mut call_451120: impl FnMut(i32, i32, &mut [i32; 84]) -> i32,
    mut call_451060: impl FnMut(i32, i32, &mut [i32; 3]) -> i32,
    mut call_476460: impl FnMut() -> i32,
    mut call_451150: impl FnMut(&[i32], &mut [i32; 3]) -> i32,
    mut call_476bf0: impl FnMut(i32) -> f32,
    mut call_450fc0: impl FnMut(i32, i32) -> i32,
    mut call_476dd0: impl FnMut(i32, &[i32; 3]) -> i32,
    mut call_530080: impl FnMut(i32) -> i32,
) -> i32 {
    if dword_7c4ce0 < 1 {
        return 0x5946b6;
    }
    let mut v6 = [0i32; 84];
    let _ = call_451120(0x7c4ce0, 0, &mut v6);
    let mut v4 = [0i32; 3];
    let v8 = call_451060(0x7c4b80, 0x7c4ce0, &mut v4);
    if v8 != 0 && v4[2] != -1 {
        return call_530080(0x1b8);
    }
    let v9 = call_476460() as usize;
    let mut v5 = [0i32; 3];
    let _ = call_451150(&v6[v9 + 13..], &mut v5);
    let t = call_476bf0(0x7c4b80);
    if !(t >= f32::from_bits(v5[2] as u32)) {
        return call_530080(0x1b0);
    }
    let v10 = call_450fc0(1, 0x7c4b80);
    if v5[1] == 2 && v5[1] > v10 {
        return call_530080(0x1a6);
    }
    if call_476dd0(0x7c4b40, &v5) == 0 {
        call_530080(0x1ab)
    } else {
        call_530080(0x17a)
    }
}

// ---------------------------------------------------------------------------
// 0x004AF000 - list-row labels, colours, indent and frame branch
// ---------------------------------------------------------------------------

/// `sub_4AF000`: inverted selects colour pair (-1,-1), otherwise
/// (-7104,-176).  Reads int16 word `+0x0C`/`+0x0E`; when byte `+0x5E` is
/// non-zero calls `49F990(+0x58, w0c, 0, w0e, 0, colour)` then
/// `49F240(+0x58,0)` and `v12=(int16)result+10`, uses x=`w0c+v12`,
/// y=`w0e`, ecx=18, ebx=19; otherwise x=`w0c+22` (no `49F240`, v12=0).
/// Both call `537A20(eax=x, edx=y, ebx=19, ecx=18)`.  When word `+0x5C` is
/// non-zero calls `5378D0(eax=w0c+7+v12, edx=w0e+7, ebx=v12+w0c+14,
/// ecx=w0e+14, stack=(v6,v6,v6,v6))`.  Returns 0.
pub fn sub_4af000_upgrade(
    inverted: bool,
    word_0c: i16,
    word_0e: i16,
    byte_5e: bool,
    word_5c: bool,
    field_58: i32,
    mut call_49f990: impl FnMut(i32, i32, i32, i32, i32, i32),
    mut call_49f240: impl FnMut(i32, i32) -> i32,
    mut call_537a20: impl FnMut(i32, i32, i32, i32),
    mut call_5378d0: impl FnMut(i32, i32, i32, i32, i32, i32, i32, i32),
) -> i32 {
    let v5 = if inverted { -1 } else { -7104 };
    let v6 = if inverted { -1 } else { -176 };
    let w0c = word_0c as i32;
    let w0e = word_0e as i32;
    let mut v12 = 0i32;
    if byte_5e {
        call_49f990(field_58, w0c, 0, w0e, 0, v5);
        let r = call_49f240(field_58, 0);
        v12 = (r as i16 as i32) + 10;
        call_537a20(w0c + v12, w0e, 0x13, 0x12);
    } else {
        call_49f990(field_58, w0c + 0x16, 0, w0e, 0, v5);
        call_537a20(w0c + 2, w0e, 0x13, 0x12);
    }
    if word_5c {
        call_5378d0(
            w0c + 7 + v12,
            w0e + 7,
            v12 + w0c + 0xe,
            w0e + 0xe,
            v6,
            v6,
            v6,
            v6,
        );
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00466410 - trailing racer distance sum and menu refresh
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub466410Config {
    pub field_08: i32,
    pub field_0c: i32,
}

/// `sub_466410`: out=0; mode 3 -> out=1, return 2; mode != 1 -> return 2;
/// state `4819F0()`: if `1 < state` out=0 return 2; out=1; if state == 1
/// return 2.  Otherwise `cfg=4510F0(0,0x7C4CDC,&buf,0)`, sum
/// `(f32)475E20(&cfg+8, i)` for `i=1..=682520+1` while `cfg.field_0c < i`,
/// then `476B80(0x7C4B80, -sum)`; -1 returns 2.  Otherwise set
/// `cfg.field_0c=682520+1` and call `451320(&cfg)`, `465FC0(0)`, `465DD0()`,
/// `4661C0(0)`, `5057A0()`, returning 2.
pub fn sub_466410_upgrade(
    mode: i32,
    out: &mut u8,
    state_4819f0: i32,
    max_682520: i32,
    mut load_cfg_4510f0: impl FnMut() -> Sub466410Config,
    mut sum_475e20: impl FnMut(&Sub466410Config, i32) -> i32,
    mut seek_476b80: impl FnMut(i32, f32) -> i32,
    mut call_451320: impl FnMut(&Sub466410Config),
    mut call_465fc0: impl FnMut(i32),
    mut call_465dd0: impl FnMut(),
    mut call_4661c0: impl FnMut(i32),
    mut call_5057a0: impl FnMut(),
) -> i32 {
    *out = 0;
    if mode == 3 {
        *out = 1;
        return 2;
    }
    if mode != 1 {
        return 2;
    }
    if 1 < state_4819f0 {
        *out = 0;
        return 2;
    }
    *out = 1;
    if state_4819f0 == 1 {
        return 2;
    }
    let mut cfg = load_cfg_4510f0();
    let mut sum = 0.0f32;
    let mut i = 1i32;
    loop {
        if max_682520.wrapping_add(1) < i {
            break;
        }
        if cfg.field_0c >= i {
            i += 1;
            continue;
        }
        sum += sum_475e20(&cfg, i) as f32;
        i += 1;
    }
    if seek_476b80(0x7c4b80, -sum) == -1 {
        return 2;
    }
    cfg.field_0c = max_682520 + 1;
    call_451320(&cfg);
    call_465fc0(0);
    call_465dd0();
    call_4661c0(0);
    call_5057a0();
    2
}

// ---------------------------------------------------------------------------
// 0x004715D0 - escape/assist/camera handler binding table
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4715d0Node {
    pub field_84: i32,
    pub field_58: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4715d0State {
    pub copy_689e78: [i32; 4],
    pub nodes: Vec<Sub4715d0Node>,
}

/// `sub_4715D0`: copies dwords `0x7C3C98..0x7C3CA4` to
/// `0x689E78..0x689E84`.  Lookup `escape` -> node/+0x84=0x4714C0; lookup
/// `assists` -> node/+0x58=`530080(0x3BE)`.  When `dword_729284 == 0` the
/// eight bindings `cam1,cam2,cam3,cam4,cam1c,cam2c,cam3c,cam4c` map to
/// 0x541800,0x541840,0x541880,0x5418C0, 0x541800,0x541840,0x541880,0x5418C0.
/// Returns 0.
pub fn sub_4715d0_upgrade(
    src_7c3c98: [i32; 4],
    dword_729284: i32,
    state: &mut Sub4715d0State,
    mut lookup: impl FnMut(&str) -> Option<usize>,
    mut lookup_530080: impl FnMut(i32) -> i32,
) -> i32 {
    state.copy_689e78 = src_7c3c98;
    if let Some(i) = lookup("escape") {
        state.nodes[i].field_84 = 0x4714c0;
    }
    if let Some(i) = lookup("assists") {
        let v = lookup_530080(0x3be);
        state.nodes[i].field_58 = v;
    }
    if dword_729284 == 0 {
        const BINDINGS: [(&str, i32); 8] = [
            ("cam1", 0x541800),
            ("cam2", 0x541840),
            ("cam3", 0x541880),
            ("cam4", 0x5418c0),
            ("cam1c", 0x541800),
            ("cam2c", 0x541840),
            ("cam3c", 0x541880),
            ("cam4c", 0x5418c0),
        ];
        for (name, handler) in BINDINGS {
            if let Some(i) = lookup(name) {
                state.nodes[i].field_58 = handler;
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0047CC50 - confirm/commit path with resume mode 2 and result 5
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub47cc50State {
    pub word_82650c: u16,
    pub dword_7c4bec: i32,
    pub value_7c3c4c: i32,
    pub string_7c3c50: String,
}

/// `sub_47CC50`: out=0.  Mode 1: `4819F0()` result; non-zero sets out=1 only
/// when it is 1 and still calls `49EA00`; zero calls `4820E0()` and
/// `47C200(name)`, copies the name to `0x7C3C50`, returns 0 on an empty copy
/// (without `49EA00`), otherwise out=1, `word_82650C=0`, `dword_7C4BEC=2`,
/// `51B210([0x7C3C4C])`; non-zero calls `481E20(result)`, `492760` and
/// returns 5, zero returns 0.  Mode 3 sets out=1 and calls `49EA00`.
pub fn sub_47cc50_upgrade(
    mode: i32,
    out: &mut u8,
    state: &mut Sub47cc50State,
    mut call_4819f0: impl FnMut() -> i32,
    mut call_4820e0: impl FnMut() -> String,
    mut call_47c200: impl FnMut(&str) -> i32,
    mut call_51b210: impl FnMut(i32) -> i32,
    mut call_481e20: impl FnMut(i32),
    mut call_492760: impl FnMut(),
    mut call_49ea00: impl FnMut(),
) -> i32 {
    *out = 0;
    let mut result = 0;
    if mode == 1 {
        let v4 = call_4819f0();
        if v4 != 0 {
            if v4 == 1 {
                *out = 1;
            }
        } else {
            let name = call_4820e0();
            if call_47c200(&name) != 0 {
                state.string_7c3c50 = name;
                if state.string_7c3c50.is_empty() {
                    *out = 0;
                    return 0;
                }
                *out = 1;
                state.word_82650c = 0;
                state.dword_7c4bec = 2;
                let r = call_51b210(state.value_7c3c4c);
                if r != 0 {
                    call_481e20(r);
                    call_492760();
                    result = 5;
                }
            }
        }
        call_49ea00();
    }
    if mode == 3 {
        *out = 1;
        call_49ea00();
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004A0C30 - select/confirm path with timer 0x301 and name buffers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a0c30State {
    pub name_72b700: String,
    pub name_7c4b84: String,
}

/// `sub_4A0C30`: out=0; mode 3 sets out=1 and returns 2; only mode 1
/// proceeds.  `4819F0()`==1 sets out=1 and returns 2.  If the state is
/// non-zero with `dword_72B5B8 != 0` returns 0.  Copies `4820E0()` to
/// `0x72B700`; `4C1920()`==0 calls `484B80()` and `4A06D0(0x4A0C30, 0x301)`
/// and returns 2.  Otherwise copies the name to `0x7C4B84`, calls
/// `484B80()` and returns 2 when `dword_72B800 == 0`, else returns
/// `4A0E30(&out)`.
pub fn sub_4a0c30_upgrade(
    mode: i32,
    out: &mut u8,
    dword_72b5b8: i32,
    dword_72b800: i32,
    state: &mut Sub4a0c30State,
    mut call_4819f0: impl FnMut() -> i32,
    mut call_4820e0: impl FnMut() -> String,
    mut call_4c1920: impl FnMut(&str) -> i32,
    mut call_484b80: impl FnMut(),
    mut call_4a06d0: impl FnMut(i32, i32),
    mut call_4a0e30: impl FnMut(&mut u8) -> i32,
) -> i32 {
    *out = 0;
    if mode == 3 {
        *out = 1;
        return 2;
    }
    if mode != 1 {
        return 0;
    }
    let v8 = call_4819f0();
    if v8 == 1 {
        *out = 1;
        return 2;
    }
    if v8 != 0 && dword_72b5b8 != 0 {
        return 0;
    }
    let name = call_4820e0();
    state.name_72b700 = name;
    if call_4c1920(&state.name_72b700) == 0 {
        call_484b80();
        call_4a06d0(0x4a0c30, 0x301);
        return 2;
    }
    state.name_7c4b84 = state.name_72b700.clone();
    call_484b80();
    if dword_72b800 == 0 {
        return 2;
    }
    call_4a0e30(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn fb(x: f32) -> u32 {
        x.to_bits()
    }

    #[test]
    fn retail_align_upgrade30_sub_453988_exception_and_log() {
        let log = RefCell::new(Vec::<String>::new());
        let mut st = Sub453988State { dword_5c39a0: 7 };
        let ret = sub_453988_upgrade(
            0x8000_0003,
            0x1234_5678,
            &mut st,
            |code| {
                log.borrow_mut().push(format!("filter:{code:x}"));
                77
            },
            |x| {
                log.borrow_mut().push(format!("resume:{x}"));
                88
            },
            || log.borrow_mut().push("54d4bd".into()),
            |file, mode| {
                log.borrow_mut().push(format!("open:{file:x}:{mode:x}"));
                9
            },
            |h, buf| log.borrow_mut().push(format!("write:{h}:{buf:x}")),
            |h| log.borrow_mut().push(format!("flush:{h}")),
            |h| log.borrow_mut().push(format!("close:{h}")),
            |fmt, buf| log.borrow_mut().push(format!("print:{fmt:x}:{buf:x}")),
        );
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(st.dword_5c39a0, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                format!("filter:{:x}", 0x8000_0003u32),
                "resume:77".to_string(),
                "54d4bd".to_string(),
                format!("open:{:x}:{:x}", 0x59357cu32, 0x593578u32),
                "write:9:67ec20".to_string(),
                "flush:9".to_string(),
                "close:9".to_string(),
                format!("print:{:x}:{:x}", 0x593588u32, 0x67ec20u32),
            ]
        );
        assert!(sub_453988_is_breakpoint(0x8000_0003));
        assert!(!sub_453988_is_breakpoint(0xc000_0005));

        let n = Cell::new(0);
        let mut st2 = Sub453988State { dword_5c39a0: 5 };
        let ret2 = sub_453988_upgrade(
            0xc000_0005,
            -3,
            &mut st2,
            |_| 0,
            |x| x + 1,
            || n.set(n.get() + 1),
            |_, _| 0,
            |_, _| panic!("no write on zero handle"),
            |_| panic!("no flush on zero handle"),
            |_| panic!("no close on zero handle"),
            |_, _| n.set(n.get() + 100),
        );
        assert_eq!((ret2, st2.dword_5c39a0, n.get()), (-3, 0, 101));
    }

    #[test]
    fn retail_align_upgrade30_sub_485df0_save_path() {
        let log = RefCell::new(Vec::<String>::new());
        let mut name_calls = Vec::new();
        let ret = {
            let log = &log;
            let mut name_calls_ref = &mut name_calls;
            sub_485df0_upgrade(
                &["rp4", "txt", "sav"],
                2,
                || 3,
                || 1,
                |slot, name| {
                    log.borrow_mut().push(format!("slot:{slot}"));
                    *name = "SLOT1".to_string();
                    1
                },
                |which| {
                    log.borrow_mut().push(format!("prefix:{which}"));
                    name_calls_ref.push(which);
                    "C:\\NFS4\\".to_string()
                },
                |p| log.borrow_mut().push(format!("notify:{p}")),
                |e| log.borrow_mut().push(format!("ext:{e}")),
                || 0x55,
            )
        };
        assert_eq!(ret, 0x55);
        assert_eq!(name_calls, vec![1]);
        assert_eq!(
            *log.borrow(),
            vec![
                "slot:3".to_string(),
                "prefix:1".to_string(),
                "notify:C:\\NFS4\\Saves\\SLOT1.sav".to_string(),
                "ext:sav".to_string(),
            ]
        );

        let touched = Cell::new(false);
        let r = sub_485df0_upgrade(
            &["x"],
            0,
            || -4,
            || {
                touched.set(true);
                1
            },
            |_, _| {
                touched.set(true);
                0
            },
            |_| {
                touched.set(true);
                String::new()
            },
            |_| touched.set(true),
            |_| touched.set(true),
            || {
                touched.set(true);
                0
            },
        );
        assert_eq!(r, -4);
        assert!(!touched.get());
    }

    #[test]
    fn retail_align_upgrade30_sub_44efe0_racer_loops() {
        let log = RefCell::new(Vec::<i32>::new());
        let racers = [10, 20, 30];
        let mut selected = -1;
        let mut a = Vec::new();
        let mut b = Vec::new();
        let ret = sub_44efe0_upgrade(
            1,
            2,
            &racers,
            0x700,
            5,
            0,
            0,
            &mut selected,
            &mut a,
            &mut b,
            |x, y| {
                log.borrow_mut().push(100 + x);
                log.borrow_mut().push(y);
            },
            |x| log.borrow_mut().push(200 + x),
            |r, i| {
                log.borrow_mut().push(r);
                log.borrow_mut().push(300 + i);
            },
            |r| log.borrow_mut().push(400 + r),
            |r| log.borrow_mut().push(500 + r),
            |r| log.borrow_mut().push(600 + r),
            || 999,
        );
        assert_eq!((ret, selected), (3, 10));
        assert_eq!(a, racers);
        assert_eq!(b, racers);
        assert_eq!(
            *log.borrow(),
            vec![
                100 + 0x700,
                10,
                200 + 0x700,
                10,
                300,
                400 + 10,
                500 + 10,
                600 + 10,
                20,
                301,
                400 + 20,
                500 + 20,
                600 + 20,
                30,
                302,
                400 + 30,
                500 + 30,
                600 + 30
            ]
        );

        let log2 = RefCell::new(Vec::<i32>::new());
        let mut selected2 = 0;
        let (mut a2, mut b2) = (Vec::new(), Vec::new());
        let ret2 = sub_44efe0_upgrade(
            0,
            1,
            &racers,
            0x700,
            0,
            4,
            2,
            &mut selected2,
            &mut a2,
            &mut b2,
            |_, _| panic!(),
            |_| panic!(),
            |r, i| log2.borrow_mut().push(r + i),
            |r| log2.borrow_mut().push(r),
            |r| log2.borrow_mut().push(r + 1000),
            |r| log2.borrow_mut().push(r + 2000),
            || 777,
        );
        assert_eq!((ret2, selected2), (777, 20));
        assert_eq!(
            *log2.borrow(),
            vec![10, 10, 1010, 21, 20, 1020, 32, 30, 1030]
        );

        let mut sel3 = 0;
        let (mut a3, mut b3) = (Vec::new(), Vec::new());
        let ret3 = sub_44efe0_upgrade(
            0,
            1,
            &racers,
            0,
            0,
            4,
            1,
            &mut sel3,
            &mut a3,
            &mut b3,
            |_, _| panic!(),
            |_| panic!(),
            |_, _| {},
            |_| {},
            |_| {},
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(ret3, 3);
    }

    #[test]
    fn retail_align_upgrade30_sub_4469d0_quad_and_records() {
        let seen = RefCell::new(([[0u32; 3]; 4], [0i32; 3], 0i32));
        let combined = RefCell::new(Vec::<usize>::new());
        let tail_seen = RefCell::new([[0u32; 4]; 4]);
        let ret = sub_4469d0_upgrade(
            1.0,
            2.0,
            3.0,
            4.0,
            9,
            10,
            11,
            10.0,
            0x3f80_0000,
            20.0,
            0x55aa_55aa,
            0x1234,
            |count, verts, params, a12, recs| {
                *seen.borrow_mut() = (*verts, *params, a12);
                assert_eq!(count, 4);
                for i in 0..4 {
                    recs[i].matrix = [0x100 + i as u32, 0x200, 0x300, 0x400];
                    recs[i].tail = [0xdead, 0xbeef, 0xcccc, 0xdddd];
                }
            },
            |recs, order| {
                *combined.borrow_mut() = order.to_vec();
                let mut tails = [[0u32; 4]; 4];
                for i in 0..4 {
                    tails[i] = recs[i].tail;
                }
                *tail_seen.borrow_mut() = tails;
                assert_eq!(recs[0].matrix[0], 0x100);
                777
            },
        );
        assert_eq!(ret, 777);
        let s = seen.borrow();
        let y = 0x3f80_0000u32;
        assert_eq!(
            s.0,
            [
                [fb(9.0), y, fb(23.0)],
                [fb(12.0), y, fb(23.0)],
                [fb(12.0), y, fb(16.0)],
                [fb(9.0), y, fb(16.0)],
            ]
        );
        assert_eq!(s.1, [9, 10, 11]);
        assert_eq!(s.2, 0x1234);
        assert_eq!(*combined.borrow(), vec![0, 1, 3, 2]);
        let t = tail_seen.borrow();
        assert_eq!(t[0], [0x55aa_55aa, 0xbeef, fb(0.0), fb(0.0)]);
        assert_eq!(t[1], [0x55aa_55aa, 0xbeef, fb(1.0), fb(0.0)]);
        assert_eq!(t[2], [0x55aa_55aa, 0xbeef, fb(1.0), fb(1.0)]);
        assert_eq!(t[3], [0x55aa_55aa, 0xbeef, fb(0.0), fb(1.0)]);
    }
    #[test]
    fn retail_align_upgrade30_sub_418630_caps_and_signs() {
        let mut r = Sub418630Racer {
            field_f8: 5,
            field_804: 0.0,
            flags_1f8: 0x10,
            field_218_14: 63,
            byte_5a9: 0,
        };
        let mut seen_f8 = 0;
        let v = sub_418630_upgrade(
            &mut r,
            false,
            |f8| {
                seen_f8 = f8;
                14.0
            },
            |_| 100.0,
        );
        assert_eq!((seen_f8, v), (5, 15.0));

        let mut r = Sub418630Racer {
            field_f8: 5,
            flags_1f8: 0x10,
            field_218_14: 63,
            ..r
        };
        let v = sub_418630_upgrade(&mut r, false, |_| 100.0, |_| 100.0);
        assert_eq!(fb(v), 0x417a_5639);
        let mut r = Sub418630Racer {
            flags_1f8: 0x10,
            field_218_14: 64,
            ..r
        };
        let v = sub_418630_upgrade(&mut r, false, |_| 100.0, |_| 100.0);
        assert_eq!(fb(v), 0x4132_cfdf);
        let mut r = Sub418630Racer {
            flags_1f8: 0,
            field_218_14: 63,
            ..r
        };
        let v = sub_418630_upgrade(&mut r, false, |_| 100.0, |_| 100.0);
        assert_eq!(v, 100.0);
        let mut r = Sub418630Racer {
            flags_1f8: 0,
            field_218_14: 0,
            byte_5a9: 2,
            ..r
        };
        let v = sub_418630_upgrade(&mut r, true, |_| 100.0, |_| 1000.0);
        assert_eq!(v, 101.0);
        let v = sub_418630_upgrade(&mut r, true, |_| -200.0, |_| -199.0);
        assert_eq!(v, -199.0);
        let mut r = Sub418630Racer {
            flags_1f8: 0,
            field_218_14: 0,
            byte_5a9: 0,
            ..r
        };
        let v = sub_418630_upgrade(&mut r, true, |_| 10.0, |_| 100.0);
        assert_eq!(v, -11.0);
        let v = sub_418630_upgrade(&mut r, false, |_| 10.0, |_| 3.0);
        assert_eq!(v, 3.0);
    }

    #[test]
    fn retail_align_upgrade30_sub_461dc0_branch_machine() {
        let calls = RefCell::new(Vec::<&'static str>::new());
        let mut r = Sub461dc0Racer {
            flag4: 1,
            field_14: 3.0,
            field_18: 2.0,
            field_1c: 4.0,
            field_330: 0,
            field_138: 1,
            field_144: 0,
            ..Default::default()
        };
        sub_461dc0_upgrade(
            &mut r,
            10,
            10,
            |_| 7.5,
            |_| {
                calls.borrow_mut().push("4f3fc0");
                0.6
            },
            |_| calls.borrow_mut().push("4f5f20"),
            |_| calls.borrow_mut().push("4f63d0"),
        );
        assert_eq!(r.field_d8, 7.5);
        assert_eq!(fb(r.field_dc), 0x3f19_999a);
        assert_eq!(r.field_19c, 5.0);
        assert!((r.field_18 - 1.6934375).abs() < 1e-6);
        assert_eq!(*calls.borrow(), vec!["4f3fc0", "4f5f20", "4f63d0"]);

        let calls2 = RefCell::new(Vec::new());
        let mut r = Sub461dc0Racer {
            flag4: 1,
            field_18: -2.0,
            field_330: 1,
            field_138: 0,
            ..Default::default()
        };
        sub_461dc0_upgrade(
            &mut r,
            10,
            10,
            |_| 0.0,
            |_| 0.3,
            |_| calls2.borrow_mut().push("4f5f20"),
            |_| calls2.borrow_mut().push("4f63d0"),
        );
        assert_eq!(r.field_18, 0.0);
        assert!(calls2.borrow().is_empty());
        let mut r = Sub461dc0Racer {
            flag4: 1,
            field_18: -2.0,
            field_330: 0,
            ..Default::default()
        };
        sub_461dc0_upgrade(&mut r, 10, 10, |_| 0.0, |_| 0.3, |_| {}, |_| {});
        assert_eq!(r.field_18, 0.0);
        let mut r = Sub461dc0Racer {
            flag4: 1,
            field_18: 9.0,
            ..Default::default()
        };
        sub_461dc0_upgrade(
            &mut r,
            9,
            10,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!((r.field_18, r.field_19c), (9.0, 0.0));
        let mut r = Sub461dc0Racer {
            flag4: 1,
            field_18: 9.0,
            ..Default::default()
        };
        sub_461dc0_upgrade(&mut r, 10, 10, |_| 0.0, |_| 0.61, |_| {}, |_| {});
        assert!((r.field_18 - (9.0f32 + f32::from_bits(0xbe9c_f5c3))).abs() < 1e-5);
    }
    #[test]
    fn retail_align_upgrade30_sub_43c260_slot_redirect_and_cache() {
        let mut st = Sub43c260State {
            mode_7c4bec: 1,
            slot_ptr_661950: [50, 60],
            slot_kind_661950: [19, 2],
            alt_ptr_661958: [0, 0],
            redirect_index_660e88_170: [3, 0],
            redirect_table_660df0: vec![0, 0, 0, 0, 0, 0, 77, 0],
            cache_66183c: [[0; 24]; 2],
        };
        let log = RefCell::new(Vec::<i32>::new());
        let mut view = [0u32; 24];
        view[5] = 0x1234;
        let ret = sub_43c260_upgrade(
            0,
            0,
            1.5,
            2.5,
            &mut view,
            &mut st,
            |obj, v, a3| {
                log.borrow_mut().push(obj);
                log.borrow_mut().push(a3);
                v[1] = obj as u32;
                111
            },
            |v, a3, slot, a4, a5| {
                log.borrow_mut().push(slot);
                log.borrow_mut().push(a3);
                log.borrow_mut().push((a4 * 10.0) as i32);
                log.borrow_mut().push((a5 * 10.0) as i32);
                v[2] = 0xCAFE;
                222
            },
            |v, residual| {
                log.borrow_mut().push(residual);
                v[3] = 0xBEEF;
                333
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(st.slot_ptr_661950[0], 50);
        assert_eq!(st.cache_66183c[0][1], 77);
        assert_eq!(st.cache_66183c[0][2], 0xCAFE);
        assert_eq!(st.cache_66183c[0][3], 0xBEEF);
        assert_eq!(*log.borrow(), vec![77, 0, 0, 0, 15, 25, 222]);

        let mut st2 = Sub43c260State {
            mode_7c4bec: 1,
            slot_ptr_661950: [50, 60],
            slot_kind_661950: [19, 2],
            alt_ptr_661958: [0, 61],
            redirect_index_660e88_170: [0, 0],
            redirect_table_660df0: vec![0, 0, 0, 0],
            cache_66183c: [[0; 24]; 2],
        };
        let mut view = [0u32; 24];
        let calls = Cell::new(0);
        let ret = sub_43c260_upgrade(
            1,
            1,
            0.0,
            0.0,
            &mut view,
            &mut st2,
            |obj, _, _| {
                assert_eq!(obj, 61);
                calls.set(calls.get() + 1);
                111
            },
            |_, _, _, _, _| panic!("no redirect"),
            |_, residual| {
                assert_eq!(residual, 111);
                444
            },
        );
        assert_eq!((ret, calls.get()), (444, 1));
        assert_eq!(st2.slot_ptr_661950[1], 60);
        assert_eq!(st2.cache_66183c[1], [0; 24]);
        assert_eq!(st2.cache_66183c[0], [0; 24]);
    }
    #[test]
    fn retail_align_upgrade30_sub_48e800_tokens_and_enum() {
        assert_eq!(sub_48e800_parse_enum("kEnum42"), Some(42));
        assert_eq!(sub_48e800_parse_enum("kEnum-7"), Some(-7));
        assert_eq!(sub_48e800_parse_enum("kEnum 12xyz"), Some(12));
        assert_eq!(sub_48e800_parse_enum("kEnumx"), None);
        let r = sub_48e800_upgrade("bad,kTextFoo,x,kEnum42", 1, |t, k| {
            t == "kTextFoo" && k == 5
        });
        assert_eq!(r, 5);
        let r = sub_48e800_upgrade("a,kEnum42", 1, |_, _| false);
        assert_eq!(r, 42);
        let r = sub_48e800_upgrade("a,kEnum-7", 1, |_, _| false);
        assert_eq!(r, -7);
        let r = sub_48e800_upgrade("a,kEnum12xyz", 1, |_, _| false);
        assert_eq!(r, 12);
        let r = sub_48e800_upgrade("kTextFoo", 1, |_, _| true);
        assert_eq!(r, -1);
        let calls = Cell::new(0);
        let r = sub_48e800_upgrade("kMenuZ", 0, |t, k| {
            calls.set(calls.get() + 1);
            t == "kMenuZ" && k == 2362
        });
        assert_eq!((r, calls.get()), (2362, 2363));
        assert_eq!(sub_48e800_upgrade("x,y", 7, |_, _| true), -1);
    }

    #[test]
    fn retail_align_upgrade30_sub_486910_switch_and_registration() {
        for (a1, a2, expect_calls, f1, f2, f3) in [
            (
                0,
                0x999,
                vec![(0x248, 0x485390), (0x32e, 0x485390), (0x2fd, 0x485390)],
                0x4853e0,
                0x485390,
                0x485390,
            ),
            (
                1,
                0x999,
                vec![(0x249, 0x999), (0x32e, 0x999), (0x2fd, 0x999)],
                0x4857c0,
                0x485860,
                0x999,
            ),
            (
                2,
                0x999,
                vec![(0x24b, 0x999), (0x32e, 0x999), (0x2fd, 0x999)],
                0x4858b0,
                0x485a20,
                0x999,
            ),
            (
                3,
                0x999,
                vec![(0x24a, 0x4855f0), (0x32e, 0x4855f0), (0x2fd, 0x4855f0)],
                0x485640,
                0x4855f0,
                0x4855f0,
            ),
            (4, 0x999, vec![(0x32e, 0x999), (0x2fd, 0x999)], 0, 0, 0x999),
        ] {
            let calls = RefCell::new(Vec::new());
            let reg = RefCell::new(None);
            let mut st = Sub486910State::default();
            let ret = sub_486910_upgrade(
                &mut st,
                a1,
                a2,
                "NAME",
                |code, ecx| {
                    calls.borrow_mut().push((code, ecx));
                    code * 100 + (ecx & 0xff)
                },
                |args| {
                    *reg.borrow_mut() = Some(args);
                    0x77
                },
            );
            assert_eq!(ret, 0x77);
            assert_eq!(*calls.borrow(), expect_calls, "a1={a1}");
            assert_eq!(st.dword_7274c0, a1);
            if a1 <= 3 {
                assert_eq!(st.dword_7274b8, f1);
                assert_eq!(st.dword_7274bc, f2);
            }
            assert_eq!(st.dword_726ee4, 0x32e * 100 + (f3 & 0xff));
            assert_eq!(st.dword_726ee8, 0x2fd * 100 + (f3 & 0xff));
            assert_eq!(st.name_5b7640, "NAME");
            let g = reg.borrow().unwrap();
            assert_eq!((g.eax, g.edx, g.ecx, g.ebx), (1, 0x726eec, 0x726ee4, 2));
            assert_eq!(g.stack, [0, 0x5b7640, 0x0a, 0, 0x486780, -1]);
        }
    }
    #[test]
    fn retail_align_upgrade30_sub_4ab490_names_and_globals() {
        let log = RefCell::new(Vec::<String>::new());
        let mut st = Sub4ab490State {
            word_60: 9,
            word_62: 0xAAAA,
            global_729290: 999,
        };
        let ret = sub_4ab490_upgrade(
            0x1234,
            7,
            0,
            Some("car.sav"),
            &mut st,
            |src, name| {
                log.borrow_mut().push(format!("probe:{src}:{name}"));
                if name == "nfslogo" {
                    1
                } else {
                    0
                }
            },
            || log.borrow_mut().push("487110".into()),
            |_| "P:".into(),
            |_| panic!("not reached"),
            |_| panic!("not reached"),
        );
        assert_eq!(ret, 0x1234);
        assert_eq!((st.word_60, st.word_62), (0, 0));
        assert_eq!(
            *log.borrow(),
            vec![
                "probe:7:nfslogo".to_string(),
                "487110".to_string(),
                "probe:7:screen".to_string()
            ]
        );

        let mut st = Sub4ab490State {
            word_60: 9,
            word_62: 0xAAAA,
            global_729290: 999,
        };
        let ret = sub_4ab490_upgrade(
            0x1234,
            7,
            8,
            None,
            &mut st,
            |_, _| 0,
            || panic!(),
            |_| "P:".into(),
            |_| panic!(),
            |x| {
                assert_eq!(x, 8);
                0x10007
            },
        );
        assert_eq!((ret, st.word_60, st.word_62), (0x10007, 7, 0));

        let mut st = Sub4ab490State {
            word_60: 0,
            word_62: 0,
            global_729290: 999,
        };
        let seen_path = RefCell::new(String::new());
        let ret = sub_4ab490_upgrade(
            0,
            7,
            8,
            Some("car.sav"),
            &mut st,
            |_, _| 0,
            || panic!(),
            |_| "PFX".into(),
            |p| {
                *seen_path.borrow_mut() = p.to_string();
                5000
            },
            |_| 0x2222,
        );
        assert_eq!(ret, 999);
        assert_eq!(st.word_60, 0x2222);
        assert_eq!(st.global_729290, 999);
        assert_eq!(*seen_path.borrow(), "PFXcar.sav");

        let mut st = Sub4ab490State {
            word_60: 0,
            word_62: 0,
            global_729290: 999,
        };
        let seen_path = RefCell::new(String::new());
        sub_4ab490_upgrade(
            0,
            7,
            8,
            Some("\u{1}car.sav"),
            &mut st,
            |_, _| 0,
            || panic!(),
            |_| "PFX".into(),
            |p| {
                *seen_path.borrow_mut() = p.to_string();
                5000
            },
            |_| 0x2222,
        );
        assert_eq!(*seen_path.borrow(), ".\\fedata\\car.sav");

        let mut st = Sub4ab490State {
            word_60: 0,
            word_62: 0x1234,
            global_729290: 999,
        };
        let seen_path = RefCell::new(String::new());
        sub_4ab490_upgrade(
            0,
            7,
            8,
            Some("car.sav"),
            &mut st,
            |_, name| (name == "screen") as i32,
            || panic!(),
            |_| "PFX".into(),
            |p| {
                *seen_path.borrow_mut() = p.to_string();
                5000
            },
            |_| 0x2222,
        );
        assert_eq!(*seen_path.borrow(), "PFXcar.sav");
        assert_eq!(st.word_62, 0x1234);
    }

    #[test]
    fn retail_align_upgrade30_sub_40b510_dispatch_loops() {
        let mut st = Sub40b510State {
            racers_661c48: vec![
                Sub40b510Racer {
                    ptr: 100,
                    link_5b0: 1,
                },
                Sub40b510Racer {
                    ptr: 101,
                    link_5b0: 2,
                },
                Sub40b510Racer {
                    ptr: 102,
                    link_5b0: 1,
                },
            ],
            slot_5cca20: vec![55],
            slot_5cca28: vec![9],
            slot_flags_6c5: vec![0],
        };
        let log = RefCell::new(Vec::new());
        let a = Sub40b510Actor {
            ptr: 1,
            byte_1132: 1,
            flags_1f8: 0,
            index_1ec: 0,
            ..Default::default()
        };
        let ret = sub_40b510_upgrade(
            &a,
            &mut st,
            0,
            |a, kind, b| log.borrow_mut().push((a, kind, b)),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec![(1, 1, 100), (1, 1, 102)]);

        let log = RefCell::new(Vec::new());
        let a = Sub40b510Actor {
            ptr: 1,
            byte_1132: 1,
            byte_1134: 1,
            ..a
        };
        let ret = sub_40b510_upgrade(
            &a,
            &mut st,
            0,
            |a, kind, b| log.borrow_mut().push((a, kind, b)),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, 3);
        assert_eq!(
            *log.borrow(),
            vec![(1, 1, 100), (1, 1, 102), (1, 2, 100), (1, 2, 102)]
        );

        let log = RefCell::new(Vec::new());
        let a = Sub40b510Actor {
            ptr: 9,
            byte_1132: 1,
            byte_1134: 0,
            flags_1f8: 4,
            index_1ec: 0,
        };
        let ret = sub_40b510_upgrade(
            &a,
            &mut st,
            0,
            |_, _, _| panic!(),
            |a, ev, other| {
                log.borrow_mut().push((a, ev, other));
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(*log.borrow(), vec![(9, 25, 55)]);
        assert_eq!(st.slot_5cca28[0], 0);

        st.slot_5cca28[0] = 9;
        st.slot_flags_6c5[0] = 4;
        let ret = sub_40b510_upgrade(&a, &mut st, 0, |_, _, _| panic!(), |_, _, _| panic!());
        assert_eq!(ret, 9);
        assert_eq!(st.slot_5cca28[0], 9);

        let ret = sub_40b510_upgrade(&a, &mut st, 1, |_, _, _| panic!(), |_, _, _| panic!());
        assert_eq!(ret, 9);
    }
    #[test]
    fn retail_align_upgrade30_sub_46f7a0_label_and_callbacks() {
        assert_eq!(sub_46f7a0_label("AB", 3), "AB03");
        assert_eq!(sub_46f7a0_label("A", 7), "A007");
        assert_eq!(sub_46f7a0_label("", 12), "0012");
        let mut global = 999i32;
        let log = RefCell::new(Vec::<String>::new());
        let e = Sub46f7a0Entry {
            field_58: 1,
            byte_0b: 0,
            prefix_5c: "AB".into(),
            name_64: None,
            number_74: 3,
            dword_0a: 5 << 16,
            dword_0c: 7 << 16,
        };
        let ret = sub_46f7a0_upgrade(
            &e,
            &mut global,
            |_| panic!("name absent"),
            |_| panic!("name absent"),
            |label| {
                log.borrow_mut().push(format!("label:{label}"));
                5
            },
            |a, b, c, d| log.borrow_mut().push(format!("text:{a}:{b}:{c}:{d:x}")),
        );
        assert_eq!((ret, global), (0, 999));
        assert_eq!(*log.borrow(), vec!["label:AB03", "text:5:5:7:ffffffff"]);

        let e = Sub46f7a0Entry {
            name_64: Some("NAME".into()),
            byte_0b: 8,
            ..e.clone()
        };
        let log = RefCell::new(Vec::new());
        let mut global = 999i32;
        let ret = sub_46f7a0_upgrade(
            &e,
            &mut global,
            |which| {
                assert_eq!(which, 0xb);
                "P:".into()
            },
            |s| {
                log.borrow_mut().push(format!("4922c0:{s}"));
                444
            },
            |label| {
                log.borrow_mut().push(format!("label:{label}"));
                7
            },
            |a, b, c, d| log.borrow_mut().push(format!("text:{a}:{b}:{c}:{d:x}")),
        );
        assert_eq!((ret, global), (0, 999));
        assert_eq!(
            *log.borrow(),
            vec!["4922c0:P:NAME", "label:AB03", "text:7:5:7:40ffffff"]
        );

        let log = RefCell::new(Vec::<String>::new());
        let mut global = 999i32;
        let e = Sub46f7a0Entry {
            name_64: None,
            byte_0b: 0,
            ..e.clone()
        };
        let ret = sub_46f7a0_upgrade(
            &e,
            &mut global,
            |_| panic!(),
            |_| panic!(),
            |_| 0xffff,
            |_, _, _, _| log.borrow_mut().push("unexpected".into()),
        );
        assert_eq!((ret, global), (0, 999));
        assert!(log.borrow().is_empty());

        let e = Sub46f7a0Entry { field_58: 0, ..e };
        assert_eq!(
            sub_46f7a0_upgrade(
                &e,
                &mut global,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _, _, _| panic!(),
            ),
            0
        );
    }
    #[test]
    fn retail_align_upgrade30_sub_47cd70_roll_and_register() {
        let mut st = Sub47cd70State {
            modulus_68c63c: 8,
            value_7c3c4c: 10,
            ..Default::default()
        };
        let mut out = 9u8;
        let q = RefCell::new(Vec::new());
        let ret = sub_47cd70_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            |_| panic!(),
            |_, _| panic!(),
            |ecx, quotient| {
                q.borrow_mut().push((ecx, quotient));
                777
            },
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(
            (ret, out, st.value_7c3c4c, st.result_68c624),
            (0, 0, 3, 777)
        );
        assert_eq!(*q.borrow(), vec![(1, 1)]);

        let mut st = Sub47cd70State {
            modulus_68c63c: 8,
            ..Default::default()
        };
        let mut out = 9u8;
        let calls = RefCell::new(Vec::new());
        let reg = RefCell::new(None);
        let ret = sub_47cd70_upgrade(
            1,
            &mut out,
            &mut st,
            || 1,
            |code| {
                calls.borrow_mut().push(code);
                code + 10
            },
            |_, _| panic!(),
            |_, _| panic!(),
            |r| {
                *reg.borrow_mut() = Some(r);
                0
            },
            || panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(out, 0);
        assert_eq!(*calls.borrow(), vec![0x21c, 0x219, 0x32e, 0x2fd]);
        assert_eq!(
            st.strings_68c5c4,
            [0x21c + 10, 0x219 + 10, 0x32e + 10, 0x2fd + 10]
        );
        let r = reg.borrow().unwrap();
        assert_eq!((r.eax, r.edx, r.ecx, r.ebx), (2, 0x68c5c4, 0x68c5cc, 2));
        assert_eq!(r.stack, [0, 0x7c3c50, 0x1d, 4, 0x47cc50, -1]);

        let mut st = Sub47cd70State {
            modulus_68c63c: 1,
            ..Default::default()
        };
        let mut out = 9u8;
        let r4 = RefCell::new(Vec::new());
        sub_47cd70_upgrade(
            1,
            &mut out,
            &mut st,
            || 1,
            |_| panic!(),
            |a, b| r4.borrow_mut().push((a, b)),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(out, 0);
        assert_eq!(*r4.borrow(), vec![(2, 1)]);

        let mut st = Sub47cd70State {
            modulus_68c63c: 8,
            ..Default::default()
        };
        let mut out = 0u8;
        let ret = sub_47cd70_upgrade(
            1,
            &mut out,
            &mut st,
            || 3,
            |_| panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (0, 1));

        let mut st = Sub47cd70State::default();
        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47cd70_upgrade(
            3,
            &mut out,
            &mut st,
            || panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 1, 1));

        let mut st = Sub47cd70State {
            modulus_68c63c: 1,
            ..Default::default()
        };
        let mut out = 9u8;
        let reg = RefCell::new(None);
        sub_47cd70_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            |code| code,
            |_, _| panic!(),
            |_, _| panic!(),
            |r| {
                *reg.borrow_mut() = Some(r);
                0
            },
            || panic!(),
        );
        assert!(reg.borrow().is_some());
    }
    #[test]
    fn retail_align_upgrade30_sub_47c870_confirm_and_waits() {
        let mut st = Sub47c870State::default();
        let mut out = 0u8;
        let wait = Cell::new(0);
        let ea = Cell::new(0);
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |name| {
                assert_eq!(name, "ABC");
                1
            },
            |name, ctx| {
                assert_eq!(name, "ABC");
                *ctx = 42;
                1
            },
            |x| log.borrow_mut().push(format!("481ff0:{x:x}")),
            || wait.set(wait.get() + 1),
            |ctx| {
                assert_eq!(*ctx, 42);
                log.borrow_mut().push("end".into());
                1
            },
            |r| log.borrow_mut().push(format!("481e20:{r}")),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, wait.get(), ea.get()), (5, 1, 16, 1));
        assert_eq!(st.copied_7c3c6e, "ABC");
        assert_eq!(
            *log.borrow(),
            vec![
                "481ff0:216".to_string(),
                "end".to_string(),
                "481e20:1".to_string()
            ]
        );

        let mut st = Sub47c870State::default();
        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 1,
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 1, 1));

        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 2,
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 0, 1));

        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |_| 0,
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 0, 1));

        let mut out = 0u8;
        let ea = Cell::new(0);
        let wait = Cell::new(0);
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |_| 1,
            |_, _| 0,
            |_| panic!(),
            || wait.set(wait.get() + 1),
            |_| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, wait.get(), ea.get()), (0, 0, 0, 1));

        let mut out = 0u8;
        let wait = Cell::new(0);
        let ea = Cell::new(0);
        let ret = sub_47c870_upgrade(
            1,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |_| 1,
            |_, _| 1,
            |_| {},
            || wait.set(wait.get() + 1),
            |_| 0,
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, wait.get(), ea.get()), (0, 1, 15, 1));

        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47c870_upgrade(
            3,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 1, 1));

        let mut out = 9u8;
        let ret = sub_47c870_upgrade(
            0,
            &mut out,
            &mut st,
            || "ABC".into(),
            || 0,
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (0, 0));
    }
    #[test]
    fn retail_align_upgrade30_sub_403af0_gates_and_agents() {
        let mut agents = vec![Sub403af0Agent {
            ptr: 500,
            field_30: 0,
            field_64: 0,
        }];
        let a1 = Sub403af0Actor {
            ptr: 10,
            flags_1f8: 0,
            f_824: 0.5,
            attached_5b0: 0,
            attached_flags_1f8: 0,
            agent_5b4: 0,
            byte_6c4: 0,
        };
        let a2 = Sub403af0Actor {
            ptr: 20,
            flags_1f8: 1,
            f_824: 0.1,
            attached_5b0: 0,
            attached_flags_1f8: 0,
            agent_5b4: 500,
            byte_6c4: 0,
        };
        let calls = Cell::new(0);
        let ret = sub_403af0_upgrade(
            &a1,
            &a2,
            &mut agents,
            |_| {
                calls.set(calls.get() + 1);
                1
            },
            |_| panic!(),
            |_| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(ret, 10);
        assert_eq!(agents[0].field_30, 1);

        agents[0].field_30 = 0;
        let a1 = Sub403af0Actor {
            attached_5b0: 30,
            agent_5b4: 500,
            ..a1
        };
        let a2 = Sub403af0Actor {
            flags_1f8: 5,
            agent_5b4: 500,
            ..a2
        };
        let log = RefCell::new(Vec::new());
        let ret = sub_403af0_upgrade(
            &a1,
            &a2,
            &mut agents,
            |p| {
                log.borrow_mut().push(format!("1530:{p}"));
                1
            },
            |p| log.borrow_mut().push(format!("1c90:{p}")),
            |p| log.borrow_mut().push(format!("1600:{p}")),
            |a, b, c, d| {
                log.borrow_mut().push(format!("1940:{a}:{b}:{c}:{d}"));
                777
            },
        );
        assert_eq!(ret, 777);
        assert_eq!(agents[0].field_30, 1);
        assert_eq!(
            *log.borrow(),
            vec!["1530:20", "1c90:10", "1600:10", "1940:1:10:20:0"]
        );

        let a2 = Sub403af0Actor {
            flags_1f8: 1,
            agent_5b4: 500,
            ..a2
        };
        agents[0].field_30 = 5;
        let ret = sub_403af0_upgrade(
            &a1,
            &a2,
            &mut agents,
            |_| 0,
            |_| panic!(),
            |_| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(ret, 500);
        assert_eq!(agents[0].field_30, 0);

        let a1 = Sub403af0Actor {
            attached_5b0: 0,
            agent_5b4: 0,
            ..a1
        };
        let a2 = Sub403af0Actor { flags_1f8: 0, ..a2 };
        let ret = sub_403af0_upgrade(
            &a1,
            &a2,
            &mut agents,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(ret, 20);
        let a2 = Sub403af0Actor { flags_1f8: 1, ..a2 };
        let a1 = Sub403af0Actor {
            byte_6c4: 0x80,
            ..a1
        };
        assert_eq!(
            sub_403af0_upgrade(
                &a1,
                &a2,
                &mut agents,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _, _, _| panic!()
            ),
            10
        );
        let a1 = Sub403af0Actor {
            byte_6c4: 0,
            flags_1f8: 4,
            ..a1
        };
        assert_eq!(
            sub_403af0_upgrade(
                &a1,
                &a2,
                &mut agents,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _, _, _| panic!()
            ),
            10
        );
        let a1 = Sub403af0Actor {
            flags_1f8: 0,
            f_824: 2.0,
            ..a1
        };
        let a2 = Sub403af0Actor { f_824: 1.0, ..a2 };
        assert_eq!(
            sub_403af0_upgrade(
                &a1,
                &a2,
                &mut agents,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _, _, _| panic!()
            ),
            10
        );
        let a2 = Sub403af0Actor { f_824: 2.5, ..a2 };
        assert!(
            sub_403af0_upgrade(
                &a1,
                &a2,
                &mut agents,
                |_| 0,
                |_| panic!(),
                |_| panic!(),
                |_, _, _, _| panic!()
            ) != 0
        );
    }

    #[test]
    fn retail_align_upgrade30_sub_46e4d0_payload_hooks_and_recursion() {
        let mut st = Sub46e4d0State::default();
        st.handles_689448[3] = 0x333;
        st.flags_68952c_bit3[3] = true;
        st.repeat_count_689db0 = 2;
        let before = RefCell::new(Vec::new());
        let after = RefCell::new(Vec::new());
        let sent = RefCell::new(None);
        let ret = sub_46e4d0_upgrade(
            3,
            50,
            &mut st,
            |i| before.borrow_mut().push(i),
            |handle, method, payload| {
                *sent.borrow_mut() = Some((handle, method, *payload));
                0
            },
            |i| after.borrow_mut().push(i),
        );
        assert_eq!(ret, 2);
        assert_eq!(*before.borrow(), vec![0, 1]);
        assert_eq!(*after.borrow(), vec![0, 1]);
        let s = sent.borrow().unwrap();
        assert_eq!((s.0, s.1), (0x333, 7));
        assert_eq!(
            s.2,
            Sub46e4d0Payload {
                first: 20,
                second: 16,
                third: 0,
                fourth: 0,
                percent_scaled: 5000
            }
        );

        let mut st = Sub46e4d0State::default();
        st.handles_689448[3] = 0x333;
        st.flags_68952c_bit3[3] = true;
        st.repeat_count_689db0 = 0;
        for (pct, expect) in [(150, 10000), (-5, 0)] {
            let sent = RefCell::new(None);
            sub_46e4d0_upgrade(
                3,
                pct,
                &mut st,
                |_| panic!(),
                |h, m, p| {
                    *sent.borrow_mut() = Some((h, m, *p));
                    0
                },
                |_| panic!(),
            );
            let s = sent.borrow().unwrap();
            assert_eq!((s.0, s.1, s.2.percent_scaled), (0x333, 7, expect));
        }

        let mut st = Sub46e4d0State::default();
        let ret = sub_46e4d0_upgrade(
            5,
            50,
            &mut st,
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 5);
        let ret = sub_46e4d0_upgrade(
            20,
            50,
            &mut st,
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 20);
        let ret = sub_46e4d0_upgrade(
            16,
            50,
            &mut st,
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 15);

        let mut st = Sub46e4d0State::default();
        st.handles_689448[3] = 0x333;
        st.flags_68952c_bit3[3] = true;
        st.repeat_count_689db0 = 2;
        let seen_before = RefCell::new(Vec::new());
        let ret = sub_46e4d0_upgrade(
            16,
            50,
            &mut st,
            |i| seen_before.borrow_mut().push(i),
            |_, _, _| 0,
            |_| {},
        );
        assert_eq!(ret, 15);
        assert_eq!(*seen_before.borrow(), vec![0, 1]);
    }
    #[test]
    fn retail_align_upgrade30_sub_4b1aa0_extensions_and_archive_load() {
        let log = RefCell::new(Vec::<String>::new());
        let table = [10, 0, 0, 20, 0, 0, 30, 0, 0, 40, 0, 0, 50, 0, 0];
        let ret = sub_4b1aa0_upgrade(
            "TRACK.QFS",
            |p| {
                log.borrow_mut().push(format!("547de0:{p}"));
                1
            },
            |p, size| {
                log.borrow_mut().push(format!("553b30:{p}:{size}"));
                0x111
            },
            |_, _| panic!(),
            |h, name| {
                log.borrow_mut().push(format!("54cf60:{h}:{name}"));
                200 + name.parse::<i32>().unwrap()
            },
            &table,
            |a, b, c, d| log.borrow_mut().push(format!("5348b0:{a}:{b}:{c}:{d}")),
            |h| {
                log.borrow_mut().push(format!("545b30:{h}"));
                0x999
            },
        );
        assert_eq!(ret, 0x999);
        let l = log.borrow();
        assert_eq!(l[0], "547de0:TRACK.qfs");
        assert_eq!(l[1], "553b30:TRACK.qfs:16");
        assert_eq!(l[2], "54cf60:273:0000");
        assert_eq!(l[3], "5348b0:10:200:3:256");
        assert_eq!(l[5], "5348b0:20:201:3:256");
        assert_eq!(l[7], "5348b0:30:202:3:256");
        assert_eq!(l[9], "5348b0:40:203:3:256");
        assert_eq!(l[11], "5348b0:50:204:3:256");
        assert_eq!(l[12], "545b30:273");

        let log = RefCell::new(Vec::new());
        let ret = sub_4b1aa0_upgrade(
            "TRACK.BIN",
            |p| {
                log.borrow_mut().push(format!("547de0:{p}"));
                0
            },
            |_, _| panic!(),
            |p, size| {
                log.borrow_mut().push(format!("548540:{p}:{size}"));
                7
            },
            |_, _| 0,
            &table,
            |_, _, _, _| {},
            |_| 0x22,
        );
        assert_eq!(ret, 0x22);
        assert_eq!(log.borrow()[0], "547de0:TRACK.qfs");
        assert_eq!(log.borrow()[1], "548540:TRACK.fsh:16");
    }

    #[test]
    fn retail_align_upgrade30_sub_4c3440_profile_and_config() {
        let mut p0 = Sub4c3440Profile::default();
        p0.first_11_bytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        for (i, d) in p0.dwords.iter_mut().enumerate() {
            *d = i as i32 * 10;
        }
        let mut p1 = p0.clone();
        for (i, d) in p1.dwords.iter_mut().enumerate() {
            *d = 100 + i as i32;
        }
        let mut st = Sub4c3440State::default();
        let mut seen_field_14 = 0;
        let ret = sub_4c3440_upgrade(
            0x77,
            0,
            &[p0.clone(), p1.clone()],
            &mut st,
            |dword, bytes| {
                *dword = 0x55;
                *bytes = [9, 8, 7, 6];
            },
            [111, 222, 333],
            |field_14| {
                seen_field_14 = field_14;
                0x7777
            },
        );
        assert_eq!(ret, Some(0x7777));
        assert_eq!(seen_field_14, 40);
        assert_eq!(st.head_00, p0.first_11_bytes);
        assert_eq!((st.field_14, st.field_20, st.field_24), (40, 60, 70));
        assert_eq!(
            (st.field_18, st.field_1c, st.bytes_28),
            (0x55, 1, [9, 8, 7, 6])
        );
        assert_eq!(
            (st.field_2c, st.field_30, st.field_34, st.field_38),
            (90, 100, 110, 120)
        );
        assert_eq!((st.field_64, st.field_68), (0, 0x77));
        assert_eq!(
            st.field_3c,
            [
                0x3f80_0000,
                0,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000
            ]
        );
        assert_eq!(st.field_58, [111, 222, 333]);

        let mut st = Sub4c3440State::default();
        let ret = sub_4c3440_upgrade(
            1,
            1,
            &[p0, p1],
            &mut st,
            |_, _| {},
            [0; 3],
            |x| {
                assert_eq!(x, 104);
                5
            },
        );
        assert_eq!(ret, Some(5));
        assert_eq!(st.field_14, 104);
        assert_eq!(st.field_20, 106);
        let old = st.clone();
        let ret = sub_4c3440_upgrade(
            1,
            2,
            &[Sub4c3440Profile::default(), Sub4c3440Profile::default()],
            &mut st,
            |_, _| panic!(),
            [0; 3],
            |_| panic!(),
        );
        assert_eq!(ret, None);
        assert_eq!(st, old);
    }

    #[test]
    fn retail_align_upgrade30_sub_465dd0_menu_titles() {
        let mut st = Sub465dd0State::default();
        let ret = sub_465dd0_upgrade(
            || 1,
            |id| match id {
                0x157 => "TAG".to_string(),
                350 => "A".to_string(),
                351 => "B".to_string(),
                352 => "C".to_string(),
                _ => panic!("unexpected id {id}"),
            },
            &mut st,
        );
        assert_eq!(ret, 3);
        assert_eq!(st.active_5b296c, [0, 1, 1]);
        assert_eq!(st.selected_682520, 1);
        assert_eq!(st.labels_5b2964, [0xa49, 0xa4a, 0xa4b]);
        assert_eq!(
            st.titles,
            [
                "TAG 1 (A)".to_string(),
                "TAG 2 (C)".to_string(),
                "TAG 3 (B)".to_string()
            ]
        );

        let mut st = Sub465dd0State::default();
        sub_465dd0_upgrade(
            || 0,
            |id| match id {
                0x157 => "T".into(),
                351 => "B".into(),
                352 => "C".into(),
                _ => panic!(),
            },
            &mut st,
        );
        assert_eq!(st.active_5b296c, [1, 1, 1]);
        assert_eq!(st.selected_682520, 0);
        assert_eq!(st.titles[0], "T 1 (C)");
        assert_eq!(st.titles[1], "T 2 (B)");
        assert_eq!(st.titles[2], "T 3 (B)");

        let mut st = Sub465dd0State::default();
        sub_465dd0_upgrade(
            || 2,
            |id| match id {
                0x157 => "T".into(),
                350 => "A".into(),
                352 => "C".into(),
                _ => panic!(),
            },
            &mut st,
        );
        assert_eq!(st.active_5b296c, [0, 0, 1]);
        assert_eq!(st.selected_682520, 2);
        assert_eq!(
            st.titles,
            [
                "T 1 (A)".to_string(),
                "T 2 (A)".to_string(),
                "T 3 (C)".to_string()
            ]
        );
    }
    #[test]
    fn retail_align_upgrade30_sub_477380_branches() {
        fn run(
            v8: i32,
            v4_2: i32,
            v5: [i32; 3],
            t: f32,
            f450: i32,
            dd: i32,
        ) -> (i32, Vec<String>, i32) {
            let log = RefCell::new(Vec::new());
            let first = Cell::new(-1);
            let ret = sub_477380_upgrade(
                5,
                |a, b, arr| {
                    log.borrow_mut().push(format!("1120:{a}:{b}"));
                    arr[13] = 0xABCD;
                    1
                },
                |a, b, arr| {
                    log.borrow_mut().push(format!("1060:{a}:{b}"));
                    arr[2] = v4_2;
                    v8
                },
                || 0,
                |slice, out| {
                    first.set(slice[0]);
                    *out = v5;
                    1
                },
                |_| t,
                |a, b| {
                    log.borrow_mut().push(format!("0fc0:{a}:{b}"));
                    f450
                },
                |a, b| {
                    log.borrow_mut().push(format!("6dd0:{a}:{:?}", b));
                    dd
                },
                |id| {
                    log.borrow_mut().push(format!("530080:{id:x}"));
                    1000 + id
                },
            );
            (ret, log.into_inner(), first.get())
        }
        let (r, l, first) = run(1, -1, [0, 2, fb(10.0) as i32], 10.0, 1, 0);
        assert_eq!(r, 1000 + 0x1a6);
        assert_eq!(first, 0xABCD);
        assert_eq!(
            l,
            vec![
                "1120:8146144:0".to_string(),
                "1060:8145792:8146144".to_string(),
                "0fc0:1:8145792".to_string(),
                "530080:1a6".to_string()
            ]
        );

        let (r, _, _) = run(1, 0, [0, 2, fb(10.0) as i32], 10.0, 1, 0);
        assert_eq!(r, 1000 + 0x1b8);
        let (r, l, _) = run(1, -1, [0, 2, fb(10.0) as i32], 9.0, 1, 0);
        assert_eq!(r, 1000 + 0x1b0);
        assert_eq!(l.len(), 3);
        let (r, l, _) = run(1, -1, [0, 3, fb(10.0) as i32], 10.0, 1, 0);
        assert_eq!(r, 1000 + 0x1ab);
        assert!(l.iter().any(|s| s.starts_with("6dd0:8145728")));
        let (r, _, _) = run(1, -1, [0, 3, fb(10.0) as i32], 10.0, 1, 1);
        assert_eq!(r, 1000 + 0x17a);

        let early = sub_477380_upgrade(
            0,
            |_, _, _| panic!(),
            |_, _, _| panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(early, 0x5946b6);
    }
    #[test]
    fn retail_align_upgrade30_sub_4af000_label_branches() {
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4af000_upgrade(
            true,
            10,
            20,
            true,
            true,
            0x1234,
            |a, b, c, d, e, f| {
                log.borrow_mut()
                    .push(format!("9990:{a}:{b}:{c}:{d}:{e}:{f}"))
            },
            |a, b| {
                log.borrow_mut().push(format!("f240:{a}:{b}"));
                0x10005
            },
            |a, b, c, d| log.borrow_mut().push(format!("7a20:{a}:{b}:{c}:{d}")),
            |a, b, c, d, e, f, g, h| {
                log.borrow_mut()
                    .push(format!("78d0:{a}:{b}:{c}:{d}:{e}:{f}:{g}:{h}"))
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "9990:4660:10:0:20:0:-1".to_string(),
                "f240:4660:0".to_string(),
                "7a20:25:20:19:18".to_string(),
                "78d0:32:27:39:34:-1:-1:-1:-1".to_string(),
            ]
        );

        let log = RefCell::new(Vec::new());
        let ret = sub_4af000_upgrade(
            false,
            10,
            20,
            false,
            false,
            7,
            |a, b, c, d, e, f| {
                log.borrow_mut()
                    .push(format!("9990:{a}:{b}:{c}:{d}:{e}:{f}"))
            },
            |_, _| panic!("not called"),
            |a, b, c, d| log.borrow_mut().push(format!("7a20:{a}:{b}:{c}:{d}")),
            |_, _, _, _, _, _, _, _| panic!("no frame"),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "9990:7:32:0:20:0:-7104".to_string(),
                "7a20:12:20:19:18".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        sub_4af000_upgrade(
            false,
            10,
            20,
            false,
            true,
            7,
            |_, _, _, _, _, _| {},
            |_, _| panic!("not called"),
            |_, _, _, _| {},
            |a, b, c, d, e, f, g, h| {
                log.borrow_mut()
                    .push(format!("{a}:{b}:{c}:{d}:{e}:{f}:{g}:{h}"))
            },
        );
        assert_eq!(log.borrow()[0], "17:27:24:34:-176:-176:-176:-176");
    }

    #[test]
    fn retail_align_upgrade30_sub_466410_trailing_sum() {
        let mut out = 9u8;
        let ret = sub_466410_upgrade(
            3,
            &mut out,
            0,
            0,
            || panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (2, 1));
        let mut out = 9u8;
        let ret = sub_466410_upgrade(
            0,
            &mut out,
            0,
            0,
            || panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (2, 0));
        let mut out = 9u8;
        let ret = sub_466410_upgrade(
            1,
            &mut out,
            2,
            0,
            || panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (2, 0));
        let mut out = 0u8;
        let ret = sub_466410_upgrade(
            1,
            &mut out,
            1,
            0,
            || panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!((ret, out), (2, 1));

        let log = RefCell::new(Vec::<String>::new());
        let mut out = 0u8;
        let seek_arg = Cell::new(0.0f32);
        let ret = sub_466410_upgrade(
            1,
            &mut out,
            0,
            3,
            || Sub466410Config {
                field_08: 0,
                field_0c: 1,
            },
            |cfg, i| {
                assert_eq!(cfg.field_08, 0);
                log.borrow_mut().push(format!("75e20:{i}"));
                i * 10
            },
            |ptr, val| {
                assert_eq!(ptr, 0x7c4b80);
                seek_arg.set(val);
                5
            },
            |cfg| {
                assert_eq!(cfg.field_0c, 4);
                log.borrow_mut().push("51320".into());
            },
            |x| log.borrow_mut().push(format!("65fc0:{x}")),
            || log.borrow_mut().push("65dd0".into()),
            |x| log.borrow_mut().push(format!("661c0:{x}")),
            || log.borrow_mut().push("557a0".into()),
        );
        assert_eq!((ret, out, seek_arg.get()), (2, 1, -90.0));
        assert_eq!(
            *log.borrow(),
            vec!["75e20:2", "75e20:3", "75e20:4", "51320", "65fc0:0", "65dd0", "661c0:0", "557a0"]
        );

        let log = RefCell::new(Vec::new());
        let mut out = 0u8;
        let ret = sub_466410_upgrade(
            1,
            &mut out,
            0,
            0,
            || Sub466410Config {
                field_08: 0,
                field_0c: 0,
            },
            |_, _| 1,
            |_, val| {
                log.borrow_mut().push(format!("seek:{val}"));
                -1
            },
            |_| log.borrow_mut().push("unexpected".into()),
            |_| log.borrow_mut().push("unexpected".into()),
            || log.borrow_mut().push("unexpected".into()),
            |_| log.borrow_mut().push("unexpected".into()),
            || log.borrow_mut().push("unexpected".into()),
        );
        assert_eq!((ret, out), (2, 1));
        assert_eq!(*log.borrow(), vec!["seek:-1".to_string()]);
    }
    #[test]
    fn retail_align_upgrade30_sub_4715d0_bindings() {
        let names = [
            "escape", "assists", "cam1", "cam2", "cam3", "cam4", "cam1c", "cam2c", "cam3c", "cam4c",
        ];
        let mut st = Sub4715d0State {
            copy_689e78: [0; 4],
            nodes: vec![Sub4715d0Node::default(); 10],
        };
        let seen = RefCell::new(Vec::<String>::new());
        let ret = sub_4715d0_upgrade(
            [1, 2, 3, 4],
            0,
            &mut st,
            |name| {
                seen.borrow_mut().push(name.to_string());
                names.iter().position(|n| *n == name)
            },
            |which| {
                assert_eq!(which, 0x3be);
                0x55aa
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(st.copy_689e78, [1, 2, 3, 4]);
        assert_eq!(st.nodes[0].field_84, 0x4714c0);
        assert_eq!(st.nodes[1].field_58, 0x55aa);
        let expected = [
            0x541800, 0x541840, 0x541880, 0x5418c0, 0x541800, 0x541840, 0x541880, 0x5418c0,
        ];
        for i in 0..8 {
            assert_eq!(st.nodes[2 + i].field_58, expected[i]);
        }
        assert_eq!(seen.borrow().len(), 10);
        assert_eq!(
            *seen.borrow(),
            names.iter().map(|s| s.to_string()).collect::<Vec<_>>()
        );

        let mut st = Sub4715d0State {
            copy_689e78: [0; 4],
            nodes: vec![Sub4715d0Node::default(); 10],
        };
        let seen = RefCell::new(Vec::<String>::new());
        sub_4715d0_upgrade(
            [9, 8, 7, 6],
            1,
            &mut st,
            |name| {
                seen.borrow_mut().push(name.to_string());
                names.iter().position(|n| *n == name)
            },
            |_| 0x77,
        );
        assert_eq!(st.copy_689e78, [9, 8, 7, 6]);
        assert_eq!(st.nodes[0].field_84, 0x4714c0);
        assert_eq!(st.nodes[1].field_58, 0x77);
        for i in 2..10 {
            assert_eq!(st.nodes[i].field_58, 0);
        }
        assert_eq!(
            *seen.borrow(),
            vec!["escape".to_string(), "assists".to_string()]
        );

        let mut st = Sub4715d0State::default();
        assert_eq!(sub_4715d0_upgrade([0; 4], 0, &mut st, |_| None, |_| 0), 0);
    }

    #[test]
    fn retail_align_upgrade30_sub_47cc50_confirm_and_resume() {
        let mut st = Sub47cc50State {
            word_82650c: 7,
            dword_7c4bec: 0,
            value_7c3c4c: 0x77,
            string_7c3c50: String::new(),
        };
        let mut out = 0u8;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            || "CAR".into(),
            |n| {
                assert_eq!(n, "CAR");
                1
            },
            |v| {
                assert_eq!(v, 0x77);
                1
            },
            |x| log.borrow_mut().push(format!("481e20:{x}")),
            || log.borrow_mut().push("329760".into()),
            || log.borrow_mut().push("49ea00".into()),
        );
        assert_eq!((ret, out), (5, 1));
        assert_eq!(st.string_7c3c50, "CAR");
        assert_eq!((st.word_82650c, st.dword_7c4bec), (0, 2));
        assert_eq!(
            *log.borrow(),
            vec![
                "481e20:1".to_string(),
                "329760".to_string(),
                "49ea00".to_string()
            ]
        );

        let mut st = Sub47cc50State {
            word_82650c: 7,
            dword_7c4bec: 0,
            value_7c3c4c: 0x77,
            string_7c3c50: String::new(),
        };
        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            || "CAR".into(),
            |_| 1,
            |_| 0,
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!(
            (
                ret,
                out,
                st.word_82650c,
                st.dword_7c4bec,
                st.string_7c3c50.as_str(),
                ea.get()
            ),
            (0, 1, 0, 2, "CAR", 1)
        );

        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 1,
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 1, 1));

        let mut out = 9u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 2,
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 0, 1));

        let mut out = 9u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            || "".into(),
            |_| 1,
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 0, 0));

        let mut out = 9u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            1,
            &mut out,
            &mut st,
            || 0,
            || "X".into(),
            |_| 0,
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 0, 1));

        let mut out = 0u8;
        let ea = Cell::new(0);
        let ret = sub_47cc50_upgrade(
            3,
            &mut out,
            &mut st,
            || panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || ea.set(ea.get() + 1),
        );
        assert_eq!((ret, out, ea.get()), (0, 1, 1));
    }

    #[test]
    fn retail_align_upgrade30_sub_4a0c30_select_flow() {
        let mut st = Sub4a0c30State::default();
        let mut out = 9u8;
        let ret = sub_4a0c30_upgrade(
            3,
            &mut out,
            0,
            0,
            &mut st,
            || panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!((ret, out), (2, 1));
        let mut out = 9u8;
        let ret = sub_4a0c30_upgrade(
            0,
            &mut out,
            0,
            0,
            &mut st,
            || panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!((ret, out), (0, 0));
        let mut out = 0u8;
        let ret = sub_4a0c30_upgrade(
            1,
            &mut out,
            0,
            0,
            &mut st,
            || 1,
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!((ret, out), (2, 1));
        let mut out = 9u8;
        let ret = sub_4a0c30_upgrade(
            1,
            &mut out,
            1,
            0,
            &mut st,
            || 2,
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!((ret, out), (0, 0));

        let mut st = Sub4a0c30State::default();
        let mut out = 0u8;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4a0c30_upgrade(
            1,
            &mut out,
            0,
            0,
            &mut st,
            || 0,
            || "X".into(),
            |n| {
                log.borrow_mut().push(format!("4c1920:{n}"));
                0
            },
            || log.borrow_mut().push("484b80".into()),
            |f, t| log.borrow_mut().push(format!("4a06d0:{f:x}:{t:x}")),
            |_| panic!(),
        );
        assert_eq!((ret, out), (2, 0));
        assert_eq!(st.name_72b700, "X");
        assert_eq!(
            *log.borrow(),
            vec![
                "4c1920:X".to_string(),
                "484b80".to_string(),
                "4a06d0:4a0c30:301".to_string()
            ]
        );

        let mut st = Sub4a0c30State::default();
        let mut out = 0u8;
        let log = RefCell::new(Vec::<String>::new());
        let ret = sub_4a0c30_upgrade(
            1,
            &mut out,
            0,
            0,
            &mut st,
            || 0,
            || "X".into(),
            |_| 1,
            || log.borrow_mut().push("484b80".into()),
            |_, _| log.borrow_mut().push("4a06d0".into()),
            |_| panic!(),
        );
        assert_eq!((ret, out, st.name_7c4b84.as_str()), (2, 0, "X"));
        assert_eq!(*log.borrow(), vec!["484b80".to_string()]);

        let mut st = Sub4a0c30State::default();
        let mut out = 0u8;
        let ret = sub_4a0c30_upgrade(
            1,
            &mut out,
            0,
            1,
            &mut st,
            || 0,
            || "Y".into(),
            |_| 1,
            || {},
            |_, _| panic!(),
            |o| {
                *o = 7;
                55
            },
        );
        assert_eq!((ret, out, st.name_7c4b84.as_str()), (55, 7, "Y"));
    }
}
