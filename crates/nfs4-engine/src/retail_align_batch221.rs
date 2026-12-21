//! Retail 4.50 alignment batch 221 (`0x00480000..0x00500000`).
//!
//! Each entry below restates one Hex-Rays function from `re/decompiled/all/`
//! that was still `untouched` in `docs/data/function_inventory.json` and had no
//! ledger row or implementation in `crates/` when this batch was written.
//! External callees are represented by closures so the tests can pin down
//! argument order, state writes, branch selection and return values with
//! integer, bit-pattern or decompiled-literal assertions.  Where Hex-Rays lost
//! a register at a call boundary the helper takes that register as an explicit
//! input and the ledger row is `partial`; no screenshot or image signal is
//! involved anywhere.
//!
//! Numeric constants marked `pairfinal` were read from
//! `build/rdc/pairfinal.full.bin` at the cited virtual addresses.

#![allow(dead_code)]

#[inline]
fn f32_bits(bits: u32) -> f32 {
    f32::from_bits(bits)
}

#[inline]
fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

#[inline]
fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

// ---------------------------------------------------------------------------
// Wrappers and forwarding functions
// ---------------------------------------------------------------------------

/// `sub_493420` (`0x00493420`): `sub_484B80();` with no arguments.
pub fn sub_493420(dispatch: impl FnOnce()) {
    dispatch();
}

/// `sub_4C6C10` (`0x004C6C10`): `return sub_530080(this);` (64-bit handle
/// conversion result is returned unchanged in `eax:edx`).
pub fn sub_4c6c10(this: u64, convert: impl FnOnce(u64) -> u64) -> u64 {
    convert(this)
}

/// `sub_489280` (`0x00489280`): `vsprintf_` formats the variadic arguments into
/// a 257-dword stack buffer and `sub_489200(a1, a2, buffer, a3)` is called
/// with the formatted text.  The variadic formatter is injected as a closure
/// returning the formatted bytes.
pub fn sub_489280(
    a1: i32,
    a2: i32,
    a3: i32,
    format: impl FnOnce() -> Vec<u8>,
    dispatch: impl FnOnce(i32, i32, &[u8], i32) -> i32,
) -> i32 {
    let text = format();
    dispatch(a1, a2, &text, a3)
}

/// `sub_4892C0` (`0x004892C0`): registers are saved to the stack, then
/// `sub_49F820(a4)` formats `v5` and `sub_489200(a1, a2, v5, a3)` is called.
/// Note that the fourth argument of the dispatch is `a3`, not the float.
pub fn sub_4892c0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: f32,
    format: impl FnOnce(f32) -> Vec<u8>,
    dispatch: impl FnOnce(i32, i32, &[u8], i32) -> i32,
) -> i32 {
    let text = format(a4);
    dispatch(a1, a2, &text, a3)
}

/// `sub_488AF0` (`0x00488AF0`): if bit 2 of the byte at `a1 + 11` is clear the
/// result is `true` without calling `sub_487C50`.  Otherwise the function
/// returns `sub_487C50(a1) > v3`; Hex-Rays leaves `v3` (edx at the call site)
/// undefined, so the caller supplies it explicitly.
pub fn sub_488af0(
    flags_byte_at_11: u8,
    edx_at_callsite: i32,
    call_487c50: impl FnOnce() -> i32,
) -> bool {
    if flags_byte_at_11 & 4 == 0 {
        return true;
    }
    call_487c50() > edx_at_callsite
}

/// `sub_49DEE0` (`0x0049DEE0`): calls `sub_46D730(a1, a2, a3, a4)` and, when
/// `dword_729284 != 0`, maps `*a2` through `sub_49DE40` and `*a4` through
/// `sub_49DE90`, returning the second mapped value.
pub fn sub_49dee0(
    a1: i32,
    a2: &mut i32,
    a3: i32,
    a4: &mut i32,
    flag_729284: i32,
    call_46d730: impl FnOnce(i32, &mut i32, i32, &mut i32) -> i32,
    map_a2: impl FnOnce(i32) -> i32,
    map_a4: impl FnOnce(i32) -> i32,
) -> i32 {
    let mut result = call_46d730(a1, a2, a3, a4);
    if flag_729284 != 0 {
        *a2 = map_a2(*a2);
        result = map_a4(*a4);
        *a4 = result;
    }
    result
}

// ---------------------------------------------------------------------------
// Entry / state helpers
// ---------------------------------------------------------------------------

/// `sub_489130` (`0x00489130`): resolves an item through `sub_488450` and
/// `sub_488490`, then an entry through `sub_488A90`.  On success the old bit 0
/// of `entry[2]` (the byte at `+8`) triggers `sub_545B30`, `entry[1] = a3`,
/// bit 0 is cleared and re-set from `a5 & 1`, and the function returns 1.
/// Missing item or entry returns 0 without observable writes.
pub fn sub_489130_update(
    find_item: impl FnOnce() -> Option<usize>,
    find_entry: impl FnOnce(usize) -> Option<usize>,
    entries: &mut [[i32; 3]],
    a3: i32,
    a5: i32,
    notify_old_bit: impl FnOnce(),
) -> i32 {
    let Some(item) = find_item() else {
        return 0;
    };
    let Some(index) = find_entry(item) else {
        return 0;
    };
    let entry = &mut entries[index];
    if entry[2] & 1 != 0 {
        notify_old_bit();
    }
    entry[1] = a3;
    entry[2] &= !1;
    entry[2] |= a5 & 1;
    1
}

/// `sub_49DEE0` companion state helper: the second word is `v10[1]` of
/// `sub_489130`, the third packs the flag byte at entry `+8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub489130Entry {
    pub first: i32,
    pub second: i32,
    pub flags: i32,
}

impl Sub489130Entry {
    pub fn into_words(self) -> [i32; 3] {
        [self.first, self.second, self.flags]
    }
}

/// State written by `sub_481E40` (`0x00481E40`).  Field names follow the
/// decompiled globals; `byte_*` are the low bytes written by the function.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sub481e40State {
    pub dword_726cf8: i32,
    pub dword_726bf4: i32,
    pub dword_726c20: i32,
    pub dword_726c24: i32,
    pub dword_726c14: i32,
    pub byte_726c10: u8,
    pub dword_726d00: i32,
    pub dword_726d04: i32,
    pub byte_726d08: u8,
    pub dword_726c18: i32,
}

/// `sub_481E40` (`0x00481E40`): resets two globals, runs `sub_4800E0(a3)` and
/// `sub_4902F0()`, stores `a1`, `a2`, sets mode 1 and flag byte 1, records
/// `tick`, stores `abs(a4)` and selects `a3 & 0xff` as the byte at `+8` only
/// when that absolute value is positive (otherwise 1).  `sub_480550` is called
/// with the stored `dword_726C20` and `(0, 0)`; a nonzero `a5` wins the return
/// and is stored in `dword_726C18`, which is zeroed otherwise.
pub fn sub_481e40_init(
    state: &mut Sub481e40State,
    a1: i32,
    a2: i32,
    a3_pointer: u32,
    a4: i32,
    a5: i32,
    tick: i32,
    call_4800e0: impl FnOnce(u32),
    call_4902f0: impl FnOnce(),
    call_480550: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    state.dword_726cf8 = 0;
    state.dword_726bf4 = 0;
    call_4800e0(a3_pointer);
    call_4902f0();
    state.dword_726c20 = a1;
    state.dword_726c24 = a2;
    state.dword_726c14 = 2;
    state.byte_726c10 = 1;
    state.dword_726d00 = tick;
    let abs = if a4 <= 0 { a4.wrapping_neg() } else { a4 };
    state.dword_726d04 = abs;
    state.byte_726d08 = if abs > 0 { a3_pointer as u8 } else { 1 };
    let result = call_480550(state.dword_726c20, 0, 0);
    state.dword_726c18 = 0;
    if a5 != 0 {
        state.dword_726c18 = a5;
        return a5;
    }
    result
}

/// Linked-list head state released by `sub_487D70` (`0x00487D70`).  The three
/// vectors stand for the lists rooted at `this[53]`, `this[54]` and `this[55]`;
/// `field56` is the handle at `this[56]`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sub487d70Lists {
    pub list53: Vec<u32>,
    pub list54: Vec<u32>,
    pub list55: Vec<u32>,
    pub field56: u32,
}

/// `sub_487D70` (`0x00487D70`): walks list 53 calling `sub_487D30(node, a2)`,
/// then lists 54 and 55 calling `sub_487CB0(node, node)`, clearing all three
/// heads.  If `this[56] != 0` it calls `sub_545B30` on that handle and clears
/// it as well.
pub fn sub_487d70_release(
    lists: &mut Sub487d70Lists,
    a2: i32,
    mut drop53: impl FnMut(u32, i32),
    mut drop_shared: impl FnMut(u32),
    close56: impl FnOnce(u32),
) {
    for node in lists.list53.drain(..) {
        drop53(node, a2);
    }
    for node in lists.list54.drain(..) {
        drop_shared(node);
    }
    for node in lists.list55.drain(..) {
        drop_shared(node);
    }
    if lists.field56 != 0 {
        close56(lists.field56);
    }
    lists.field56 = 0;
}

/// Result of `sub_4A0E30` (`0x004A0E30`): the return code and the byte written
/// through the optional output pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4a0e30Result {
    pub code: i32,
    pub wrote: Option<u8>,
    pub start_mode: Option<i32>,
    pub start_callback: Option<u32>,
}

/// Numeric setup passed to `sub_4820F0` by `sub_4A0E30`.  `callback` is the
/// literal 0x4A0C30 or 0x4A0B10 chosen by the branch; `mode` is the first
/// argument (2 or the high half of `sub_530080(dword_7C4BEC)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4a0e30Start {
    pub mode: i32,
    pub callback: u32,
}

/// `sub_4A0E30` (`0x004A0E30`): sets `dword_72B800 = 1`, then selects:
/// * `byte_7C4B30 != 0` and (`dword_7C4BEC != 1` or `byte_7C4B84 != 0`):
///   writes 1 to `*a1` and returns 5;
/// * `byte_7C4B30 != 0`, `dword_7C4BEC == 1`, `byte_7C4B84 == 0`: writes 0,
///   starts `sub_4820F0` with mode 2 and callback `sub_4A0C30`, returns 2;
/// * `byte_7C4B30 == 0`: writes 0, starts with mode 2 when `dword_7C4BEC == 1`
///   (else the high half supplied through `handle_hi`) and callback
///   `sub_4A0B10`, returns 2.
pub fn sub_4a0e30_select(
    byte_7c4b30: u8,
    dword_7c4bec: i32,
    byte_7c4b84: u8,
    handle_hi: i32,
    mut start: impl FnMut(Sub4a0e30Start),
) -> Sub4a0e30Result {
    if byte_7c4b30 != 0 {
        if dword_7c4bec != 1 || byte_7c4b84 != 0 {
            return Sub4a0e30Result {
                code: 5,
                wrote: Some(1),
                start_mode: None,
                start_callback: None,
            };
        }
        start(Sub4a0e30Start {
            mode: 2,
            callback: 0x004a_0c30,
        });
        Sub4a0e30Result {
            code: 2,
            wrote: Some(0),
            start_mode: Some(2),
            start_callback: Some(0x004a_0c30),
        }
    } else {
        let mode = if dword_7c4bec == 1 { 2 } else { handle_hi };
        start(Sub4a0e30Start {
            mode,
            callback: 0x004a_0b10,
        });
        Sub4a0e30Result {
            code: 2,
            wrote: Some(0),
            start_mode: Some(mode),
            start_callback: Some(0x004a_0b10),
        }
    }
}

// ---------------------------------------------------------------------------
// Subsystem table stepping / metric lookups
// ---------------------------------------------------------------------------

/// `sub_4E0360` (`0x004E0360`): walks `dword_7C3E88[34 * v6]` rows, calls
/// `sub_4E0550(a2, v6)` for nonzero rows and dispatches table value 2 to
/// `sub_4E1510`, 4 to `sub_4E13D0` and everything else to `sub_4E16D0`.
/// A zero row calls `sub_4E1340(a2, v6 == 0 ? 2 : 1)`; when `a1 == 1` its
/// return value becomes the function result immediately.  For `a1 == 1` at
/// most two rows (`v7` 0 and 1) are visited and 2 is returned; for any other
/// `a1` exactly one row is visited and 1 is returned.
pub fn sub_4e0360(
    a1: i32,
    a2: i32,
    table: &[i32],
    mut call_4e0550: impl FnMut(i32, i32) -> i32,
    mut act_4e1510: impl FnMut(),
    mut act_4e13d0: impl FnMut(),
    mut act_4e16d0: impl FnMut(),
    mut act_4e1340: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let dispatch = |value: i32,
                    act_4e1510: &mut dyn FnMut(),
                    act_4e13d0: &mut dyn FnMut(),
                    act_4e16d0: &mut dyn FnMut()| {
        if value == 2 {
            act_4e1510();
        } else if value == 4 {
            act_4e13d0();
        } else {
            act_4e16d0();
        }
    };
    if a1 != 1 {
        let value = table[0];
        if value != 0 {
            if call_4e0550(a2, 0) == 0 {
                dispatch(value, &mut act_4e1510, &mut act_4e13d0, &mut act_4e16d0);
            }
        } else {
            let _ = act_4e1340(a2, 2);
        }
        return 1;
    }
    let mut v7 = 0i32;
    let mut index = 0usize;
    while 2 > v7 {
        let value = table[index];
        if value != 0 {
            if call_4e0550(a2, index as i32) == 0 {
                dispatch(value, &mut act_4e1510, &mut act_4e13d0, &mut act_4e16d0);
            }
        } else {
            let argument = if index != 0 { 1 } else { 2 };
            return act_4e1340(a2, argument);
        }
        v7 += 1;
        index += 1;
    }
    2
}

/// Pairfinal selector tables used by `sub_4C3160` (`0x004C3160`).  Each table
/// entry is `byte_5B9Dxx[sub_4C2CC0(0, base)]`; the base byte is 0x06 for
/// every table and the six entries following it were read from
/// `build/rdc/pairfinal.full.bin`.
const SUB_4C3160_TABLE_0: &[u8] = &[0x3b, 0x3c, 0x34, 0x36, 0x37, 0x3d];
const SUB_4C3160_TABLE_1: &[u8] = &[0x3b, 0x3c, 0x3d, 0x34, 0x36, 0x37];
const SUB_4C3160_TABLE_2: &[u8] = &[0x34, 0x36, 0x38, 0x35, 0x3e, 0x40];
const SUB_4C3160_TABLE_3: &[u8] = &[0x33, 0x34, 0x3e, 0x39, 0x37, 0x35];
const SUB_4C3160_TABLE_4: &[u8] = &[0x3b, 0x3c, 0x34, 0x36, 0x37, 0x32];
const SUB_4C3160_TABLE_5: &[u8] = &[0x3b, 0x3c, 0x3d, 0x34, 0x36, 0x37];
const SUB_4C3160_TABLE_6: &[u8] = &[0x33, 0x3a, 0x3e, 0x3f, 0x37, 0x35];
const SUB_4C3160_TABLE_10: &[u8] = &[0x39, 0x33, 0x35, 0x3a, 0x3e, 0x36];
const SUB_4C3160_TABLE_11_15: &[u8] = &[0x33, 0x3a, 0x38, 0x36, 0x37, 0x35];
const SUB_4C3160_TABLE_12_16: &[u8] = &[0x32, 0x34, 0x36, 0x37, 0x3c, 0x35];
const SUB_4C3160_TABLE_13: &[u8] = &[0x33, 0x3a, 0x3e, 0x39, 0x37, 0x35];
const SUB_4C3160_TABLE_14: &[u8] = &[0x39, 0x33, 0x35, 0x3a, 0x3f, 0x36];
const SUB_4C3160_TABLE_17: &[u8] = &[0x38, 0x3a, 0x3e, 0x3f, 0x37, 0x35];
const SUB_4C3160_TABLE_18: &[u8] = &[0x32, 0x34, 0x36, 0x37, 0x38, 0x40];

/// `sub_4C3160` (`0x004C3160`): switches on `dword_7C4CE4`, looks up a table
/// index with `sub_4C2CC0(0, byte_5B9Dxx)` and returns the byte selected from
/// the matching table.  Cases 7, 8, 9 and every other unlisted value fall
/// through to the initial 50.  `pick(base)` models `sub_4C2CC0` (base is
/// always 0x06 in the pairfinal image).
pub fn sub_4c3160_lookup(case: i32, pick: impl FnOnce(u8) -> usize) -> i32 {
    let table: &[u8] = match case {
        0 => SUB_4C3160_TABLE_0,
        1 => SUB_4C3160_TABLE_1,
        2 => SUB_4C3160_TABLE_2,
        3 => SUB_4C3160_TABLE_3,
        4 => SUB_4C3160_TABLE_4,
        5 => SUB_4C3160_TABLE_5,
        6 => SUB_4C3160_TABLE_6,
        10 => SUB_4C3160_TABLE_10,
        11 | 15 => SUB_4C3160_TABLE_11_15,
        12 | 16 => SUB_4C3160_TABLE_12_16,
        13 => SUB_4C3160_TABLE_13,
        14 => SUB_4C3160_TABLE_14,
        17 => SUB_4C3160_TABLE_17,
        18 => SUB_4C3160_TABLE_18,
        _ => return 50,
    };
    i32::from(table[pick(0x06)])
}

/// `sub_49AFA0` (`0x0049AFA0`): constant layout metrics.  Cases 1..4 and 8
/// return decompiler literals: case 1 maps `a2` 0..3 to 45, 70, 100, 72 and
/// returns 0 otherwise; cases 2/3/4/8 return 5/4/30/2; every other value
/// returns 0.  Cases 5 and 6 draw through `sub_49F990` and return `None` here
/// (not modelled, hence the ledger row is partial).
pub fn sub_49afa0_metric(a1: i32, a2: i32) -> Option<i32> {
    match a1 {
        1 => Some(match a2 {
            0 => 45,
            1 => 70,
            2 => 100,
            3 => 72,
            _ => 0,
        }),
        2 => Some(5),
        3 => Some(4),
        4 => Some(30),
        8 => Some(2),
        5 | 6 => None,
        _ => Some(0),
    }
}

/// RGB result of `sub_4EE210` (`0x004EE210`), an HSV-like colour conversion.
/// `hsv = [h, s, v, alpha]`; `out[3]` copies the alpha slot verbatim.
/// For `v <= 0` all three channels are zero; for `s <= 0` all three are
/// clamped `v`.  Otherwise sector = `(6*h) >> 8`, the 16-bit fraction
/// `v11 = (6*h - sector*256) << 8`, and
/// `p = v*(256-s) >> 8`,
/// `q = v*(256 - round_half_up(v11*s / 65536)) >> 8`,
/// `t = v*(256 - round_half_up((65536-v11)*s / 65536)) >> 8`.  The 64-bit
/// products use the `imul; shl edx,16; shr eax,16; adc` sequence at
/// 0x4EE315..0x4EE319 (`(p >> 16) + ((p >> 15) & 1)`), i.e. round-half-up,
/// not a plain floor shift.  Sectors 0..5 assign
/// `(v,t,p)`, `(q,v,p)`, `(p,v,t)`, `(p,q,v)`, `(t,p,v)`, `(v,p,q)`, and
/// every channel is finally clamped to 0..=255.  The returned value is the
/// final blue channel (`out[2]`).
///
/// Round596 dump check: all 18 unique `(rgb, dword_81A590)` rows (96/96
/// across the six non-dialog dumps) match only with the half-up term; the
/// old floor-shift version matched 69/96 (e.g. rgb (198,207,210) gave
/// 0xFFF1FCFF instead of the dumped 0xFFF1FBFF).
pub fn sub_4ee210_hsv(hsv: [i32; 4], out: &mut [i32; 4]) -> i32 {
    out[3] = hsv[3];
    let (h, s, v) = (hsv[0], hsv[1], hsv[2]);
    if v > 0 {
        if s > 0 {
            let sector = (6i64 * i64::from(h)) >> 8;
            let v3 = (f64::from(h) * 6.0 - f64::from((sector << 8) as i32)) as i32;
            let v11 = (v3 * 256) as i64;
            let v15 = (v * (256 - s)) >> 8;
            let v16 = (v * (256 - hsv_round_mul16(v11, i64::from(s)) as i32)) >> 8;
            let v13 = (v * (256 - hsv_round_mul16(0x10000 - v11, i64::from(s)) as i32)) >> 8;
            match sector {
                0 => {
                    out[0] = v;
                    out[1] = v13;
                    out[2] = v15;
                }
                1 => {
                    out[0] = v16;
                    out[1] = v;
                    out[2] = v15;
                }
                2 => {
                    out[0] = v15;
                    out[1] = v;
                    out[2] = v13;
                }
                3 => {
                    out[0] = v15;
                    out[1] = v16;
                    out[2] = v;
                }
                4 => {
                    out[0] = v13;
                    out[1] = v15;
                    out[2] = v;
                }
                5 => {
                    out[0] = v;
                    out[1] = v15;
                    out[2] = v16;
                }
                _ => {}
            }
        } else {
            out[0] = v;
            out[1] = v;
            out[2] = v;
        }
    } else {
        out[0] = 0;
        out[1] = 0;
        out[2] = 0;
    }
    out[0] = out[0].clamp(0, 255);
    out[1] = out[1].clamp(0, 255);
    out[2] = out[2].clamp(0, 255);
    out[2]
}

/// The `imul; shl edx,16; shr eax,16; adc` sequence at 0x4EE315..0x4EE319:
/// round the 64-bit product to nearest with half-up (`adc` adds bit 15).
/// All inputs reaching the two calls above are non-negative.
fn hsv_round_mul16(a: i64, b: i64) -> i64 {
    let p = a * b;
    (p >> 16) + ((p >> 15) & 1)
}

/// `sub_4EE620` (`0x004EE620`): converts a strided RGBA8 source to 15-bit
/// `(B5 << 10) | (G5 << 5) | R5 | (alpha != 0 ? 0x8000 : 0)` words.
/// Scaling is `xstep = (f64)a4 / f64::from(a5)`, `ystep = (f64)a3 / f64::from(a6)`
/// stored as f32; index = `a2 + a4 * trunc(i * ystep) + trunc(x)` where x
/// starts at 0 (or a5, stepping by -xstep) when `flip_x` is set and rows
/// start at a6-1 (stepping by -1) when `flip_y` is set.  Palette selection by
/// alpha: `< 0x40` -> palette12, `< 0x80` -> palette11, `< 0xc4` -> palette10,
/// then `alpha == 255` or palette9 absent -> direct, else palette9.  `a2` is a
/// pixel offset in `src` (byte address / 4).
#[allow(clippy::too_many_arguments)]
pub fn sub_4ee620_convert(
    a2: usize,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    flip_x: bool,
    flip_y: bool,
    src: &[u32],
    mut palette12: Option<&mut dyn FnMut(u16) -> u16>,
    mut palette11: Option<&mut dyn FnMut(u16) -> u16>,
    mut palette10: Option<&mut dyn FnMut(u16) -> u16>,
    mut palette9: Option<&mut dyn FnMut(u16) -> u16>,
) -> Vec<u16> {
    let mut xstep = (f64::from(a4) / f64::from(a5)) as f32;
    let ystep = (f64::from(a3) / f64::from(a6)) as f32;
    let (x_start, x_end, x_delta) = if flip_x {
        xstep = -xstep;
        (a5 - 1, -1, -1)
    } else {
        (0, a5, 1)
    };
    let (y_start, y_end, y_delta) = if flip_y { (a6 - 1, -1, -1) } else { (0, a6, 1) };
    let mut out = Vec::new();
    let mut i = y_start;
    while i != y_end {
        let mut xf = if flip_x { a5 as f32 } else { 0.0 };
        let mut x = x_start;
        let row = (i as f64 * f64::from(ystep)) as i32;
        let base = a2 + a4 as usize * row as usize;
        while x != x_end {
            let pixel = src[base + xf as i32 as usize];
            let alpha = (pixel >> 24) as u8;
            let r5 = (pixel & 0xff) >> 3;
            let g5 = ((pixel >> 8) & 0xff) >> 3;
            let b5 = ((pixel >> 16) & 0xff) >> 3;
            let packed = ((b5 << 10) | (g5 << 5) | r5 | if alpha != 0 { 0x8000 } else { 0 }) as u16;
            let value = if alpha < 0x40 && palette12.is_some() {
                palette12.as_deref_mut().unwrap()(packed)
            } else if alpha < 0x80 && palette11.is_some() {
                palette11.as_deref_mut().unwrap()(packed)
            } else if alpha < 0xc4 && palette10.is_some() {
                palette10.as_deref_mut().unwrap()(packed)
            } else if palette9.is_none() || alpha == 255 {
                packed
            } else {
                palette9.as_deref_mut().unwrap()(packed)
            };
            out.push(value);
            xf += xstep;
            x += x_delta;
        }
        i += y_delta;
    }
    out
}

// ---------------------------------------------------------------------------
// File-name, sort and object lifecycle helpers
// ---------------------------------------------------------------------------

/// `sub_485DF0` (`0x00485DF0`): the decompiled `sprintf_` builds
/// `"%sSaves\\%s."` from the base path and the save-slot name, then the
/// two-byte-at-a-time copy loop appends `off_5B7620[dword_7273A0]` into the
/// same buffer.  The I/O calls are not modelled; this helper reproduces the
/// exact formatting and the double-byte copy loop.
pub fn sub_485df0_build_path(base: &[u8], slot: &[u8], extension: &[u8]) -> Vec<u8> {
    let mut path = Vec::with_capacity(base.len() + 6 + slot.len() + 1 + extension.len());
    path.extend_from_slice(base);
    path.extend_from_slice(b"Saves\\");
    path.extend_from_slice(slot);
    path.push(b'.');
    append_double_byte_string(&mut path, extension);
    path
}

/// The two-byte copy loop shared by `sub_485DF0`, `sub_486910`, `sub_489280`
/// callers and `sub_48E800`: bytes are copied in pairs; a zero first byte ends
/// immediately without copying the second byte, a zero second byte is copied
/// and ends the loop.
pub fn append_double_byte_string(dst: &mut Vec<u8>, src: &[u8]) {
    let mut i = 0usize;
    while i < src.len() {
        dst.push(src[i]);
        if src[i] == 0 {
            break;
        }
        let hi = if i + 1 < src.len() { src[i + 1] } else { 0 };
        dst.push(hi);
        if hi == 0 {
            break;
        }
        i += 2;
    }
}

/// `sub_489B80` (`0x00489B80`): fills the `count` dwords at `this + 224`
/// with `0, 1, ..., count - 1`, then unless `this[140] == -2` performs the
/// qsort/mapping sequence (`sub_489980`, `sub_488390`, `sub_4883E0`,
/// `sub_489550`, `sub_489580`) and returns 1.  The external lookup inputs are
/// opaque here, so the closure arguments carry them.
#[allow(clippy::too_many_arguments)]
pub fn sub_489b80_rebuild(
    count: i32,
    field140: i32,
    index_table: &mut Vec<i32>,
    opaque_v12: i32,
    opaque_v2: i32,
    mut qsort: impl FnMut(i32),
    mut map10: impl FnMut(i32) -> i32,
    mut map8: impl FnMut(i32) -> i32,
    mut tail: impl FnMut(i32, i32),
) -> i32 {
    index_table.clear();
    for i in 0..count {
        index_table.push(i);
    }
    if field140 != -2 {
        qsort(count);
        let v10 = map10(opaque_v12);
        let v8 = map8(v10);
        tail(v8, opaque_v2);
    }
    1
}

/// State written by `sub_4C3A20` (`0x004C3A20`).  The fields are the compiled
/// dword offsets relative to `a1`; offsets 60..100 hold the 4-float block.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Sub4c3a20State {
    pub dword_20: i32,
    pub dword_24: i32,
    pub dword_28: i32,
    pub dword_32: i32,
    pub dword_36: i32,
    pub dword_56: i32,
    pub block_60: Vec<f32>,
    pub float_88: f32,
    pub dword_92: i32,
    pub float_96: f32,
    pub dword_100: i32,
    pub dword_104: i32,
    pub dword_108: i32,
    pub name: Vec<u8>,
}

/// `sub_4C3A20` (`0x004C3A20`): object initialiser.  Writes
/// `+20 = sub_4C2FF0()`, `+32 = 1`, `+100 = 0`, `+28 = 2`, `+24 = 0`,
/// `+108 = sub_4C3080()`, `+104 = a2`; copies the `sub_40A4C0` name; stores
/// `+36 = sub_4C61F0() & 1` unless `sub_472BE0(+20) == 0` or
/// `dword_7C4CFC != 0`, in which case `+36 = 0`.  After `sub_4C2D70(a1,
/// sub_40A4E0())` it copies the 4-float template from `flt_5BA268`, sets
/// `+88 = flt_5C3A30` (pairfinal 0.0), `+92 = dword_5C3A34` (0),
/// `+96 = flt_5C3A38` (pairfinal 0.0078125) and `+56 = 0`.  `copy_block`
/// models the `qmemcpy` whose length `v4` is lost in the decompilation.
#[allow(clippy::too_many_arguments)]
pub fn sub_4c3a20_init(
    state: &mut Sub4c3a20State,
    a2: i32,
    mut c_4c2ff0: impl FnMut() -> i32,
    mut c_4c3080: impl FnMut() -> i32,
    mut c_40a4c0: impl FnMut() -> Vec<u8>,
    mut c_4c61f0: impl FnMut() -> i32,
    mut c_472be0: impl FnMut(i32) -> i32,
    flag_7c4cfc: i32,
    mut c_40a4e0: impl FnMut() -> i32,
    mut c_4c2d70: impl FnMut(i32),
    copy_block: impl FnOnce(&mut Vec<f32>),
) {
    state.dword_20 = c_4c2ff0();
    state.dword_32 = 1;
    state.dword_100 = 0;
    state.dword_28 = 2;
    state.dword_24 = 0;
    state.dword_108 = c_4c3080();
    state.dword_104 = a2;
    state.name = c_40a4c0();
    state.dword_36 = c_4c61f0() & 1;
    if c_472be0(state.dword_20) == 0 || flag_7c4cfc != 0 {
        state.dword_36 = 0;
    }
    let v3 = c_40a4e0();
    c_4c2d70(v3);
    copy_block(&mut state.block_60);
    state.float_88 = f32::from_bits(0x0000_0000);
    state.dword_92 = 0;
    state.float_96 = f32::from_bits(0x3c00_0000);
    state.dword_56 = 0;
}

/// `sub_4E5420` (`0x004E5420`) object-insert plan.  `acquire` is
/// `sub_4E5530(a3, a2)`, `find` is `sub_4E5880(v5, a2)`, `copy` is
/// `sub_548660`, `finalize` is `sub_4E58F0`, `wake` is `sub_545B30`.
/// A null object/null pointer returns 0 immediately, `acquire == 0` returns its
/// own (zero) value, and a missing `v10` unlocks and returns 0.  A present
/// `v10` copies `a4` when nonzero, finalises, unlocks and wakes, returning 1.
#[allow(clippy::too_many_arguments)]
pub fn sub_4e5420_insert(
    has_object: bool,
    a2: i32,
    a4: i32,
    default_head: u32,
    lock_present: bool,
    mut acquire: impl FnMut() -> i32,
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut find: impl FnMut(i32) -> u32,
    mut copy: impl FnMut(i32),
    mut finalize: impl FnMut(),
    mut wake: impl FnMut(),
) -> i32 {
    if !has_object {
        return 0;
    }
    let result = acquire();
    if result == 0 {
        return result;
    }
    if lock_present {
        lock();
    }
    let v10 = if a2 != 0 {
        let found = find(a2);
        if found == 0 {
            if lock_present {
                unlock();
            }
            return 0;
        }
        found
    } else {
        default_head
    };
    if v10 != 0 {
        if a4 != 0 {
            copy(a4);
        }
        finalize();
        if lock_present {
            unlock();
        }
        wake();
        1
    } else {
        if lock_present {
            unlock();
        }
        0
    }
}

/// One row of the callback tables consulted by `sub_491AA0` (`0x00491AA0`).
/// `alive` is `dword_68DB34[70*i] != 0`, `probe` is
/// `dword_68DB84[70*i] != 0`, and `callback20` is `v7[20] != 0` for the
/// fallback row `dword_68DB34[70*(hi24+hi22)]`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sub491aa0Row {
    pub alive: bool,
    pub probe: bool,
    pub callback20: bool,
}

/// `sub_491AA0` (`0x00491AA0`): starts at `i = (*(int*)(a1+22)) >> 16`, walks
/// rows while alive, and when the row's probe callback returns 1 or 2 returns
/// `sub_4EC880(a2, v2)` immediately.  If `word[a1+26] != 100`, it inspects
/// row `hi(a1+24) + hi(a1+22)` and, when its callback slot 20 exists, replaces
/// `a2` with that slot and calls it.  Then `sub_4903A0(a1, 0, a2)` runs, an
/// `sub_480190() != 0` result triggers `sub_484BD0()`, and the return value is
/// `sub_4EC880(a2, v2)`.  `v2` is lost and supplied through `final_4ec880`.
#[allow(clippy::too_many_arguments)]
pub fn sub_491aa0_dispatch(
    field22_hi: i32,
    field24_hi: i32,
    word26: i32,
    a1_token: i32,
    a2_initial: i32,
    rows: &[Sub491aa0Row],
    mut probe: impl FnMut(i32) -> i32,
    mut row_callback20: impl FnMut(i32) -> i32,
    mut call_4903a0: impl FnMut(i32, i32, i32),
    mut query_480190: impl FnMut() -> i32,
    mut call_484bd0: impl FnMut(),
    mut final_4ec880: impl FnMut(i32) -> i32,
) -> i32 {
    let start = field22_hi.max(0) as usize;
    let mut a2 = a2_initial;
    let mut i = start;
    while let Some(row) = rows.get(i) {
        if !row.alive {
            break;
        }
        if row.probe {
            let v5 = probe(i as i32);
            if v5 == 2 || v5 == 1 {
                return final_4ec880(a2);
            }
        }
        i += 1;
    }
    if word26 != 100 {
        let index = (field24_hi + field22_hi).max(0) as usize;
        if let Some(row) = rows.get(index) {
            if row.callback20 {
                a2 = row_callback20(index as i32);
            } else {
                a2 = 0;
            }
        } else {
            a2 = 0;
        }
    }
    call_4903a0(a1_token, 0, a2);
    if query_480190() != 0 {
        call_484bd0();
    }
    final_4ec880(a2)
}

/// Registers and copied name of `sub_486910` (`0x00486910`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sub486910State {
    pub dword_7274c0: i32,
    pub dword_7274b8: i64,
    pub dword_726eec: i64,
    pub dword_7274bc: i64,
    pub dword_726ee4: i64,
    pub dword_726ee8: i64,
    pub a_name: Vec<u8>,
}

/// Literal argument pack passed to `sub_4820F0` by `sub_486910`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4820f0Args486910 {
    pub a1: i32,
    pub a2: &'static str,
    pub a3: &'static str,
    pub a4: i32,
    pub a5: i32,
    pub a6: &'static str,
    pub a7: i32,
    pub a8: i32,
    pub a9: u32,
    pub a10: i32,
}

pub const SUB_4820F0_ARGS_486910: Sub4820f0Args486910 = Sub4820f0Args486910 {
    a1: 1,
    a2: "dword_726EEC",
    a3: "dword_726EE4",
    a4: 2,
    a5: 0,
    a6: "aName",
    a7: 0x0a,
    a8: 0,
    a9: 0x0048_6780,
    a10: -1,
};

/// `sub_486910` (`0x00486910`): stores `a1` in `dword_7274C0` and selects the
/// callback handles per mode.  `convert` stands for `sub_530080`, returning
/// the 64-bit register pair.  Modes 0 and 3 use fixed function pointers
/// (`0x485390` / `0x4855F0`) and keep `a2` in `dword_7274BC`; modes 1 and 2
/// convert `a2` and store fixed pairs `(0x4857C0, 0x485860)` and
/// `(0x4858B0, 0x485A20)`.  `v6` is undefined at the second later
/// `sub_530080(v6)` call and is supplied by the caller.  Finally the
/// double-byte string `name_src` is copied into `a_name` and `sub_4820F0` is
/// called with [`SUB_4820F0_ARGS_486910`].
#[allow(clippy::too_many_arguments)]
pub fn sub_486910(
    state: &mut Sub486910State,
    a1: i32,
    a2: i64,
    v6: i32,
    name_src: &[u8],
    mut convert: impl FnMut(i64) -> i64,
) -> Sub4820f0Args486910 {
    state.dword_7274c0 = a1;
    match a1 {
        0 => {
            let pair = convert(0x0048_5390);
            state.dword_726eec = pair;
            state.dword_7274b8 = pair >> 32;
            state.dword_7274bc = a2;
        }
        1 => {
            state.dword_726eec = convert(a2);
            state.dword_7274b8 = 0x0048_57c0;
            state.dword_7274bc = 0x0048_5860;
        }
        2 => {
            state.dword_726eec = convert(a2);
            state.dword_7274b8 = 0x0048_58b0;
            state.dword_7274bc = 0x0048_5a20;
        }
        3 => {
            let pair = convert(0x0048_55f0);
            state.dword_726eec = pair;
            state.dword_7274b8 = pair >> 32;
            state.dword_7274bc = a2;
        }
        _ => {}
    }
    state.dword_726ee4 = convert(a2);
    state.dword_726ee8 = convert(i64::from(v6));
    state.a_name.clear();
    append_double_byte_string(&mut state.a_name, name_src);
    SUB_4820F0_ARGS_486910
}

// ---------------------------------------------------------------------------
// Timers, windows, slider state and selector logic
// ---------------------------------------------------------------------------

/// State of `sub_484CB0` (`0x00484CB0`).  `dword_726c9c` is the 0..255 frame
/// counter advanced by 20 (clamped to 255); mode is `dword_726C14`; the two
/// floats are the timer globals `dword_5C2EB4/5C2EB8`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub484cb0State {
    pub dword_726c9c: i32,
    pub dword_726c14: i32,
    pub dword_5c2eb4: f32,
    pub dword_5c2eb8: f32,
}

impl Default for Sub484cb0State {
    fn default() -> Self {
        Self {
            dword_726c9c: 0,
            dword_726c14: 0,
            dword_5c2eb4: 0.0,
            dword_5c2eb8: 0.0,
        }
    }
}

/// `sub_484CB0` (`0x00484CB0`): advances `dword_726C9C` by 20 (max 255),
/// preloads `dword_5C2EB4 = 0.0` and `dword_5C2EB8 = 0x3f7fff00` (pairfinal
/// constant 1065352960), then switches on `dword_726C14`: modes 1..5 call
/// `sub_481D80`, `sub_481F60`, `sub_482630`, `sub_482CF0`, `sub_4844E0`
/// respectively (closure `on_mode`), mode 6 calls the callback at
/// `dword_726BFC((int)delta)` and returns 0, mode 7 calls `dword_726C04((int)delta)`
/// and returns its own result.  For v6 != 0 the frame callback
/// `dword_726C18((int)delta)` supplies v5 and `sub_484B80()` runs; v5 == 2
/// becomes 0.  Finally the two timer words are set to `0`, then
/// `0x3f7fff00`, then after `sub_484610()` to `0x3f7fff00` and `0x37800080`
/// (pairfinal constants 1065352960 and 931135616), and v5 is returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_484cb0_step(
    state: &mut Sub484cb0State,
    delta: f32,
    mut on_mode: impl FnMut(i32, i32) -> i32,
    mut on_frame: impl FnMut(i32) -> i32,
    mut on_render: impl FnOnce(),
    mut late6: impl FnMut(i32),
    mut late7: impl FnMut(i32) -> i32,
    mut post: impl FnOnce(),
) -> i32 {
    let v4 = delta as i32;
    let old = state.dword_726c9c;
    if old < 255 {
        let next = old + 20;
        state.dword_726c9c = if next > 255 { 255 } else { next };
    }
    state.dword_5c2eb4 = f32_bits(0);
    state.dword_5c2eb8 = f32_bits(1_065_352_960);
    let v6 = match state.dword_726c14 {
        6 => {
            late6(v4);
            return 0;
        }
        7 => return late7(v4),
        1..=5 => on_mode(state.dword_726c14, v4),
        _ => 0,
    };
    let mut v5 = 0;
    if v6 != 0 {
        v5 = on_frame(v4);
        on_render();
    }
    if v5 == 2 {
        v5 = 0;
    }
    state.dword_5c2eb4 = f32_bits(0);
    state.dword_5c2eb8 = f32_bits(1_065_352_960);
    post();
    state.dword_5c2eb4 = f32_bits(1_065_352_960);
    state.dword_5c2eb8 = f32_bits(931_135_616);
    v5
}

/// Visible window of `sub_48A910` (`0x0048A910`).  The overlapping dwords in
/// the original resolve to three 16-bit fields: window height at `+96`,
/// top row at `+98` and cursor at `+100`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sub48a910Window {
    pub cursor_w100: i16,
    pub top_w98: i16,
    pub height_w96: i16,
}

/// `sub_48A910` (`0x0048A910`): when `sub_488370(a1) != 0` it increments the
/// cursor (`word[a1+100]`), clamps it to `count - 1`, and when the cursor is
/// above `height + top - 1` increments `top` and clamps it to
/// `[0, count - height]`.  Otherwise it increments `top` directly, applies
/// the same clamp, and calls `sub_48A8A0`.  Finally `a3 == 0` triggers
/// `sub_48A740`; `a2` is returned unchanged.  Hex-Rays loses the registers
/// that supplied the clamp width (`v4/v8/v6`); this port supplies the
/// decompiled `+96` word as that width (matching the overlapping dwords).
#[allow(clippy::too_many_arguments)]
pub fn sub_48a910_step(
    state: &mut Sub48a910Window,
    a2: i32,
    a3: i32,
    mut query_flag: impl FnMut() -> i32,
    mut count: impl FnMut() -> i32,
    mut on_scroll_branch: impl FnMut(),
    mut on_after_scroll: impl FnMut(),
) -> i32 {
    if query_flag() != 0 {
        state.cursor_w100 = state.cursor_w100.wrapping_add(1);
        let n = count();
        if i32::from(state.cursor_w100) > n - 1 {
            state.cursor_w100 = (n - 1) as i16;
        }
        if i32::from(state.cursor_w100) > i32::from(state.height_w96) + i32::from(state.top_w98) - 1
        {
            state.top_w98 = state.top_w98.wrapping_add(1);
            let n2 = count();
            let limit = n2 - i32::from(state.height_w96);
            if i32::from(state.top_w98) > limit {
                state.top_w98 = limit as i16;
            }
            if state.top_w98 < 0 {
                state.top_w98 = 0;
            }
        }
    } else {
        state.top_w98 = state.top_w98.wrapping_add(1);
        let n = count();
        let limit = n - i32::from(state.height_w96);
        if i32::from(state.top_w98) > limit {
            state.top_w98 = limit as i16;
        }
        if state.top_w98 < 0 {
            state.top_w98 = 0;
        }
        on_scroll_branch();
    }
    if a3 == 0 {
        on_after_scroll();
    }
    a2
}

/// `sub_4E5110` (`0x004E5110`) node-lookup / insertion plan.  The decompiled
/// flow is: null object returns 0; otherwise take the lock, resolve the node
/// via `sub_4E5880(a3, a2)`, and if found return 0 without writes.  When
/// `v10 == 0` two calls to the callback at `this + 12` are compared; only
/// `first > second` reallocates a node of `first + 16` bytes and relinks it at
/// the head/tail.  The copy (`a3()`) or `sub_548660` always runs, the byte at
/// `this + 36` is set to 1, the lock is released and 1 is returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4e5110Plan {
    pub outcome: i32,
    pub lock_taken: bool,
    pub lock_released: bool,
    pub realloc_bytes: Option<i32>,
    pub head_updated: bool,
    pub tail_updated: bool,
    pub callback_called: bool,
    pub copied: bool,
    pub flag36_set: bool,
}

/// `sub_4E5110` (`0x004E5110`): see [`Sub4e5110Plan`].  `valid` signals that
/// `a1 != null && *a1 != 0`; `v10` is `*(this + 16)`; the two callback
/// closures stand for the consecutive `(*(fn **)(this + 12))()` calls.
#[allow(clippy::too_many_arguments)]
pub fn sub_4e5110_plan(
    valid: bool,
    v10: i32,
    first_callback: impl FnOnce() -> i32,
    second_callback: impl FnOnce() -> i32,
    lock_present: bool,
    has_find: bool,
    has_a3_callback: bool,
) -> Sub4e5110Plan {
    let mut plan = Sub4e5110Plan {
        outcome: 0,
        lock_taken: false,
        lock_released: false,
        realloc_bytes: None,
        head_updated: false,
        tail_updated: false,
        callback_called: false,
        copied: false,
        flag36_set: false,
    };
    if !valid {
        return plan;
    }
    plan.lock_taken = lock_present;
    if !has_find {
        plan.lock_released = lock_present;
        return plan;
    }
    if v10 == 0 {
        let first = first_callback();
        let second = second_callback();
        if first > second {
            plan.realloc_bytes = Some(first + 16);
            plan.head_updated = true;
            plan.tail_updated = true;
        }
    }
    plan.callback_called = has_a3_callback;
    plan.copied = !has_a3_callback;
    plan.flag36_set = true;
    plan.lock_released = lock_present;
    plan.outcome = 1;
    plan
}

/// State of `sub_4BA7A0` (`0x004BA7A0`).  `word200 != 0` disables the key
/// handler; `slider` is the float at `+112`, `speed` at `+96`, `fallback` at
/// `+100`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4ba7a0State {
    pub word200: i32,
    pub slider: f32,
    pub speed: f32,
    pub fallback: f32,
}

/// `sub_4BA7A0` (`0x004BA7A0`): key handler for a 0..1 slider.  The step is
/// `speed` unless `speed <= 0.0` or its bit pattern is above `1065353216`
/// (1.0), in which case `fallback` is used.  When `word[a1+200] == 0`:
/// Left (0x4B00) subtracts (floor 0.0), Right (0x4D00) adds (ceiling 1.0);
/// Enter (13) subtracts when `sub_4B9110` reports 3 and adds when it reports
/// 4.  Each changing path calls `sub_4B9390(a1, slider, 0)` and returns 2,
/// except the Enter/4 path whose return register `v3` is lost by Hex-Rays
/// (supplied as `edx_at_enter4`).  Other keys and `word200 != 0` return 0.
pub fn sub_4ba7a0_key(
    state: &mut Sub4ba7a0State,
    key: u16,
    mode_4b9110: i32,
    edx_at_enter4: i32,
    mut set_slider: impl FnMut(f32),
) -> i32 {
    let speed = if state.speed <= 0.0 || (state.speed.to_bits() as i32) > 1_065_353_216 {
        state.fallback
    } else {
        state.speed
    };
    if state.word200 != 0 {
        return 0;
    }
    if key >= 0x4B00 {
        if key <= 0x4B00 {
            state.slider -= speed;
            if state.slider < 0.0 {
                state.slider = 0.0;
            }
            set_slider(state.slider);
            return 2;
        }
        if key != 19_712 {
            return 0;
        }
        state.slider += speed;
        if state.slider > 1.0 {
            state.slider = f32_bits(0x3f80_0000);
        }
        set_slider(state.slider);
        return 2;
    }
    if key != 13 {
        return 0;
    }
    if mode_4b9110 == 3 {
        state.slider -= speed;
        if state.slider < 0.0 {
            state.slider = 0.0;
        }
        set_slider(state.slider);
        return 2;
    }
    if mode_4b9110 == 4 {
        state.slider += speed;
        if state.slider > 1.0 {
            state.slider = f32_bits(0x3f80_0000);
        }
        set_slider(state.slider);
        return edx_at_enter4;
    }
    0
}

/// Inputs for `sub_4BC240` (`0x004BC240`).  `v12..v15` are the four outputs of
/// `sub_4BAAA0(a1, v11, &v12, hi(a1+198), &v13, &v14, &v15)`; `limit_table`
/// is `word_5B9460[hi(a1+92)]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4bc240Inputs {
    pub alive_4ec810: bool,
    pub word200: i32,
    pub mode_4b9110: i32,
    pub flags8: u8,
    pub hi198: i32,
    pub hi92: i32,
    pub limit_table: i16,
    pub threshold_821b30: i32,
    pub v12: i32,
    pub v13: i32,
    pub v14: i32,
    pub v15: i32,
}

/// Result of `sub_4BC240`: updated word 200, flags byte, and the
/// `sub_4BB080(a1, amount, v11)` call when `v9 != v15`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4bc240Outcome {
    pub word200: i32,
    pub flags8: u8,
    pub adjusted: Option<(i32, i32)>,
}

/// `sub_4BC240` (`0x004BC240`): if `sub_4EC810() == 0` clears bit 0x20 and
/// sets word 200 to 0xffff.  Otherwise, when word 200 is 0xffff and
/// `sub_4B9110` returns 3..6, sets bit 0x20 and stores that mode.  With a
/// valid word 200, `hi(a1+198) >= 3` and `(int16)word200 < limit_table`:
/// selects v11 = 0 for modes 3/4 and 1 for modes 5/6, computes
/// `v9 = threshold <= v13 ? (threshold < v12 ? 0 : threshold - v12) : v14`,
/// and when `v9 != v15` calls with amount `v14 - v9` for modes 4/5 and `v9`
/// otherwise.
pub fn sub_4bc240_step(input: &mut Sub4bc240Inputs) -> Sub4bc240Outcome {
    if !input.alive_4ec810 {
        if input.word200 != -1 {
            input.flags8 &= !0x20;
            input.word200 = -1;
        }
        return Sub4bc240Outcome {
            word200: input.word200,
            flags8: input.flags8,
            adjusted: None,
        };
    }
    if input.word200 == -1 && (3..=6).contains(&input.mode_4b9110) {
        input.flags8 |= 0x20;
        input.word200 = input.mode_4b9110;
    }
    let mut adjusted = None;
    if input.word200 != -1 && input.hi198 >= 3 {
        if (input.word200 as i16 as i32) < i32::from(input.limit_table) {
            let v11 = match input.word200 {
                3 | 4 => 0,
                5 | 6 => 1,
                _ => -1,
            };
            let v9 = if input.threshold_821b30 <= input.v13 {
                if input.threshold_821b30 < input.v12 {
                    0
                } else {
                    input.threshold_821b30 - input.v12
                }
            } else {
                input.v14
            };
            if v9 != input.v15 {
                let amount = if input.word200 == 4 || input.word200 == 5 {
                    input.v14 - v9
                } else {
                    v9
                };
                adjusted = Some((amount, v11));
            }
        }
    }
    Sub4bc240Outcome {
        word200: input.word200,
        flags8: input.flags8,
        adjusted,
    }
}

/// Menu item flag bytes updated by `sub_4920F0` (`0x004920F0`).  `racenow`
/// is located three times: once to clear bit 0x80 and once to set bits
/// 0x81 when `dword_7C4BF4 == 4`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sub4920f0Items {
    pub racenow: Option<u8>,
    pub credits: Option<u8>,
    pub commpan: Option<u8>,
}

/// `sub_4920F0` (`0x004920F0`): stores 100 into both `word[a1+26]` and
/// `word[a1+28]`, clears bit 0x80 on the first "Racenow" item and returns the
/// optional `a1+8` callback's result (`v8`).  It then updates item flags:
/// "Credits" gets bit 0x01 when `dword_7C4BEC > 1`; "Commpan" gets bits
/// 0x81 when `dword_7C4BEC < 2`; "Racenow" gets bits 0x81 when
/// `dword_7C4BF4 == 4`.  The file/menu loading and `sub_491A00`/`sub_552150`
/// calls are not modelled.
#[allow(clippy::too_many_arguments)]
pub fn sub_4920f0_prepare(
    w26: &mut i32,
    w28: &mut i32,
    items: &mut Sub4920f0Items,
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    menu_callback: Option<i32>,
) -> i32 {
    *w26 = 100;
    *w28 = 100;
    if let Some(flag) = items.racenow.as_mut() {
        *flag &= !0x80;
    }
    if let Some(flag) = items.credits.as_mut() {
        if dword_7c4bec > 1 {
            *flag |= 1;
        }
    }
    if let Some(flag) = items.commpan.as_mut() {
        if dword_7c4bec < 2 {
            *flag |= 0x81;
        }
    }
    if let Some(flag) = items.racenow.as_mut() {
        if dword_7c4bf4 == 4 {
            *flag |= 0x81;
        }
    }
    menu_callback.unwrap_or(0)
}

/// Source descriptor chosen by `sub_4A6BC0` (`0x004A6BC0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4a6bc0Source {
    pub global: &'static str,
    pub flag: i32,
}

/// `sub_4A6BC0` (`0x004A6BC0`) branch selection: a nonzero word at `a1 + 92`
/// uses `dword_7C4B94` with flag 1; otherwise the string comparison chooses
/// `dword_68BFD4` when equal and `dword_7C4B40` when different, both with
/// flag 0.  A null `result` returns `None` (the function returns 0).
pub fn sub_4a6bc0_select(
    result_nonzero: bool,
    word92_nonzero: bool,
    strings_equal: bool,
) -> Option<Sub4a6bc0Source> {
    if !result_nonzero {
        return None;
    }
    Some(if word92_nonzero {
        Sub4a6bc0Source {
            global: "dword_7C4B94",
            flag: 1,
        }
    } else if strings_equal {
        Sub4a6bc0Source {
            global: "dword_68BFD4",
            flag: 0,
        }
    } else {
        Sub4a6bc0Source {
            global: "dword_7C4B40",
            flag: 0,
        }
    })
}

/// `sub_4A6BC0` (`0x004A6BC0`): the ARGB word stored at `result + 112` is
/// `v7[0] | (v6[0] << 8) | (v5[0] << 16) | 0xFF000000`.
pub fn sub_4a6bc0_pack_color(v5: u8, v6: u8, v7: u8) -> u32 {
    u32::from(v7) | (u32::from(v6) << 8) | (u32::from(v5) << 16) | 0xff00_0000
}

/// Layout words touched by `sub_4BAE50` (`0x004BAE50`).  Each 16-bit field is
/// named by its byte offset; the original writes the low word at `+182` and
/// reads the high word at `+184` as the previous value.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Sub4bae50Fields {
    pub w158: i16,
    pub w160: i16,
    pub w166: i16,
    pub w168: i16,
    pub w174: i16,
    pub w176: i16,
    pub w182: i16,
    pub w184: i16,
    pub w190: i16,
    pub w192: i16,
    pub slots: [f32; 3],
}

/// `sub_4BAE50` (`0x004BAE50`): clamps `a2` to 0..1 (raw bits above
/// 1065353216 become 1.0, negative becomes 0.0), stores
/// `sub_4B92C0(speed, a2)` at float offset `112 + 4*a3`, and updates layout
/// words from `sub_4BAAA0` metrics `(v5, v7, v8)`:
/// `new_word = (v7 - v8) + v5 - high_word / 2` (the subtraction `v7 - v8` is
/// applied before adding `v5`).  a3==0 updates +166/+174 using metrics 3/4;
/// a3==1 updates +182/+190 using metrics 5/6; a3==2 updates +158 using
/// metric 2.  A callback at `a1 + 136` supplies the return value when
/// present, otherwise `this_token` is returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_4bae50_set(
    fields: &mut Sub4bae50Fields,
    speed: f32,
    a2: f32,
    a3: i32,
    this_token: i32,
    callback_present: bool,
    mut scale: impl FnMut(f32, f32) -> f32,
    mut metrics: impl FnMut(i32, i32) -> (i32, i32, i32),
    on_callback: impl FnOnce() -> i32,
) -> i32 {
    let mut value = a2;
    if (value.to_bits() as i32) > 1_065_353_216 {
        value = f32_bits(0x3f80_0000);
    }
    if value < 0.0 {
        value = 0.0;
    }
    let v9 = scale(speed, value);
    if let Some(slot) = fields.slots.get_mut(a3 as usize) {
        *slot = v9;
    }
    match a3 {
        0 => {
            let (v5, v7, v8) = metrics(0, 3);
            fields.w166 = (v7 - v8 + v5 - i32::from(fields.w168) / 2) as i16;
            let (v5, v7, v8) = metrics(0, 4);
            fields.w174 = (v7 - v8 + v5 - i32::from(fields.w176) / 2) as i16;
        }
        1 => {
            let (v5, v7, v8) = metrics(1, 5);
            fields.w182 = (v7 - v8 + v5 - i32::from(fields.w184) / 2) as i16;
            let (v5, v7, v8) = metrics(1, 6);
            fields.w190 = (v7 - v8 + v5 - i32::from(fields.w192) / 2) as i16;
        }
        2 => {
            let (v5, v7, v8) = metrics(2, 2);
            fields.w158 = (v7 - v8 + v5 - i32::from(fields.w160) / 2) as i16;
        }
        _ => {}
    }
    if callback_present {
        on_callback()
    } else {
        this_token
    }
}

/// `sub_4C2440` (`0x004C2440`) index selection: clamp `dword_5C3AAC` as an
/// unsigned value to at most 4, then halve it when bit 0 of `dword_8287C0`
/// is set.  Pairfinal values: `dword_5C3AAC = 5` (clamped to 4),
/// `dword_8287C0 = 8` (bit 0 clear) -> index 4.
pub fn sub_4c2440_index(dword_5c3aac: i32, dword_8287c0: i32) -> i32 {
    let mut v0 = if dword_5c3aac as u32 > 4 {
        4
    } else {
        dword_5c3aac
    };
    if dword_8287c0 & 1 != 0 {
        v0 >>= 1;
    }
    v0
}

/// Final selector globals written by `sub_4C2440` (`0x004C2440`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4c2440Flags {
    pub dword_7c3d48: i32,
    pub dword_7c3d4c: i32,
    pub dword_7c3d64: i32,
    pub dword_7c3d34: i32,
}

/// `sub_4C2440` (`0x004C2440`): with bit 0 of `dword_8287C0` clear the
/// function stores 1 into `dword_7C3D64` and copies the table values into
/// `7C3D4C` / `7C3D34`; with bit 0 set all four become 0.  Afterwards a
/// nonzero `v4[4]` sets `dword_7C3D48 = 1`, otherwise `7C3D48` and
/// `7C3D4C` become 0.
pub fn sub_4c2440_apply_flags(
    dword_8287c0: i32,
    has_v4_4: bool,
    table_3d4c: i32,
    table_3d34: i32,
) -> Sub4c2440Flags {
    let mut flags = if dword_8287c0 & 1 != 0 {
        Sub4c2440Flags {
            dword_7c3d48: 0,
            dword_7c3d4c: 0,
            dword_7c3d64: 0,
            dword_7c3d34: 0,
        }
    } else {
        Sub4c2440Flags {
            dword_7c3d48: 0,
            dword_7c3d4c: table_3d4c,
            dword_7c3d64: 1,
            dword_7c3d34: table_3d34,
        }
    };
    if has_v4_4 {
        flags.dword_7c3d48 = 1;
    } else {
        flags.dword_7c3d4c = 0;
        flags.dword_7c3d48 = 0;
    }
    flags
}

// ---------------------------------------------------------------------------
// Layout geometry helpers
// ---------------------------------------------------------------------------

/// Geometry result of `sub_481A00` (`0x00481A00`).  `bounds` are the four
/// floats written to `flt_726C50/54/5C/58` in that order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub481a00Geometry {
    pub bounds: [f32; 4],
    pub center_i: i32,
    pub v27: f32,
    pub v30: f32,
}

/// `sub_481A00` (`0x00481A00`) numeric core.  `first` is the `[v18,v19,v20,v21]`
/// result of `sub_480550` (or `sub_480700`); `second` is `v17[0..4]`.
/// Differences: v23 = first[3]-first[1], v24 = first[2]-first[0],
/// v25 = second[3]-second[1], v26 = second[2]-second[0],
/// v22 = first[1] + v23*0.5, v28 = v24*0.5 + first[0].
/// If `a7 != 0`: v30 = v24+v26-15.0, v27 = max(v25,v23), center = (int)v22.
/// Else: v29 = v25-30.0, center = (int)(v22 - v29*0.5), v27 =
/// max(v23,v25), v30 = v24.  Bounds are
/// `[v28-v30*0.5, v22-v27*0.5, v27*0.5+v22, 0.5*v30+v28]`.
pub fn sub_481a00_geometry(
    first: [f32; 4],
    second: [f32; 4],
    a7_nonzero: bool,
) -> Sub481a00Geometry {
    let v23 = first[3] - first[1];
    let v24 = first[2] - first[0];
    let v25 = second[3] - second[1];
    let v26 = second[2] - second[0];
    let v22 = first[1] + v23 * 0.5;
    let v28 = 0.5 * v24 + first[0];
    let v27 = if v25 <= v23 { v23 } else { v25 };
    let (v30, center_i) = if a7_nonzero {
        (v24 + v26 + (-15.0_f32), v22 as i32)
    } else {
        let v29 = v25 + (-30.0_f32);
        (v24, (v22 - v29 * 0.5) as i32)
    };
    Sub481a00Geometry {
        bounds: [
            v28 - v30 * 0.5,
            v22 - v27 * 0.5,
            v27 * 0.5 + v22,
            0.5 * v30 + v28,
        ],
        center_i,
        v27,
        v30,
    }
}

/// `sub_481A00` (`0x00481A00`) clamp of the sixth argument:
/// `if (a6 >= 0) { if (a4 - 1 < a6) return a4 - 1; } else return 0; return a6`.
pub fn sub_481a00_clamp_index(a6: i32, a4: i32) -> i32 {
    if a6 < 0 {
        0
    } else if a4 - 1 < a6 {
        a4 - 1
    } else {
        a6
    }
}

/// Globals written by `sub_481A00` (`0x00481A00`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Sub481a00State {
    pub dword_726cf8: i32,
    pub dword_726e5c: i32,
    pub dword_726bf4: i32,
    pub dword_726c20: i32,
    pub dword_726c24: i32,
    pub dword_726c14: i32,
    pub byte_726c10: u8,
    pub dword_726cf0: i32,
    pub dword_726cf4: i32,
    pub dword_5b7614: i32,
    pub dword_726cfc: i32,
    pub flt_726c50: f32,
    pub flt_726c54: f32,
    pub flt_726c5c: f32,
    pub flt_726c58: f32,
    pub dword_726c18: i32,
}

/// `sub_481A00` (`0x00481A00`): stores `a1/a2`, sets mode 1 and flag byte 1,
/// `dword_726CF8 = a5`, `dword_5B7614 = clamp(a6, 0, a4-1)`, writes
/// `dword_726CF0 = a4` and `dword_726CF4 = a3` (truncated pointer), obtains
/// the two rectangles (`sub_480550`, or `sub_480700` for the second when
/// `a7 == 0`), applies [`sub_481a00_geometry`], calls `sub_480890` and
/// `sub_4817A0`, and returns `a8` when nonzero (stored in `dword_726C18`) or
/// the `sub_4817A0` result with its second output stored instead.  `v8` at
/// `dword_726BF4` is lost by Hex-Rays and modelled as 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_481a00_setup(
    state: &mut Sub481a00State,
    a1: i32,
    a2: i32,
    a3: u32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    mut call_4800e0: impl FnMut(u32),
    mut call_4902f0: impl FnMut(),
    mut query_480550: impl FnMut(i32, i32, i32) -> [f32; 4],
    mut query_480700: impl FnMut(i32, i32) -> [f32; 4],
    mut call_480890: impl FnMut(i32, i32, [f32; 4], i32),
    mut call_4817a0: impl FnMut(i32) -> (i32, i32),
) -> i32 {
    state.dword_726cf8 = 0;
    state.dword_726e5c = 0;
    call_4800e0(a3);
    call_4902f0();
    state.dword_726bf4 = 0;
    state.dword_726c20 = a1;
    state.dword_726c24 = a2;
    state.dword_726c14 = 1;
    state.byte_726c10 = 1;
    state.dword_726cf0 = a4;
    state.dword_726cf4 = a3 as i32;
    state.dword_5b7614 = sub_481a00_clamp_index(a6, a4);
    state.dword_726cf8 = a5;
    let first = if a7 != 0 {
        query_480550(state.dword_726c20, 0, 0)
    } else {
        query_480550(state.dword_726c20, 0, 1)
    };
    let second = if a7 != 0 {
        query_480550(state.dword_726cf0, 0, 0)
    } else {
        query_480700(state.dword_726cf0, state.dword_726cf4)
    };
    let geometry = sub_481a00_geometry(first, second, a7 != 0);
    state.dword_726cfc = geometry.center_i;
    state.flt_726c50 = geometry.bounds[0];
    state.flt_726c54 = geometry.bounds[1];
    state.flt_726c5c = geometry.bounds[2];
    state.flt_726c58 = geometry.bounds[3];
    call_480890(state.dword_726cf0, state.dword_726cf4, geometry.bounds, a7);
    let (result, v16) = call_4817a0(state.dword_5b7614);
    state.dword_726c18 = v16;
    if a8 != 0 {
        state.dword_726c18 = a8;
        return a8;
    }
    result
}

/// Layout metrics of `sub_481530` (`0x00481530`).  `center_y` is
/// `(int)(rect[2] + -30.0 + -60.0)` (pairfinal `flt_59605F = -30.0`,
/// `flt_596063 = -60.0`); `center_x` is
/// `(int)(rect[1] + rect[3]) / 2 - width / 2`, `x_minus_3 = center_x - 3`.
/// When `second_width > line_threshold` the path sets
/// `v30 = (int)(rect[1]+rect[3]) / 2 - line_threshold/2` and
/// `overflow_x_minus = center_x + (int)(rect[1]+rect[3]) / 2 - second_width - 7`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub481530Layout {
    pub center_y: i32,
    pub v31: i32,
    pub center_x: i32,
    pub x_minus_3: i32,
    pub overflow: bool,
    pub v30: i32,
    pub overflow_x_minus: i32,
}

/// `sub_481530` (`0x00481530`) vertical/horizontal text placement core.
pub fn sub_481530_layout(
    rect: [f32; 4],
    width: i32,
    second_width: i32,
    line_threshold: i32,
) -> Sub481530Layout {
    let center_y = (rect[2] + (-30.0_f32) + (-60.0_f32)) as i32;
    let v31 = (rect[1] + rect[3]) as i32;
    let center_x = v31 / 2 - width / 2;
    let x_minus_3 = center_x - 3;
    let overflow = second_width > line_threshold;
    let (v30, overflow_x_minus) = if overflow {
        (
            v31 / 2 - line_threshold / 2,
            center_x + v31 / 2 - second_width - 7,
        )
    } else {
        (0, x_minus_3)
    };
    Sub481530Layout {
        center_y,
        v31,
        center_x,
        x_minus_3,
        overflow,
        v30,
        overflow_x_minus,
    }
}

/// `sub_481530` (`0x00481530`): when `dword_5B7618 == 2`, each character of
/// the saved `byte_726D18` string is temporarily replaced by `'*'` (42) and
/// restored at the end.  This helper applies that mask in place and returns
/// the original bytes.
pub fn sub_481530_mask_stars(text: &mut [u8], enabled: bool) -> Vec<u8> {
    let original = text.to_vec();
    if enabled {
        let len = text.iter().position(|&b| b == 0).unwrap_or(text.len());
        for byte in &mut text[..len] {
            *byte = b'*';
        }
    }
    original
}

/// `sub_481530` (`0x00481530`): `(dword_726BC0 + 1) / 25` is computed before
/// `dword_726BC0 = (dword_726BC0 + 1) % 25`; the function takes the alternate
/// colour branch when the new counter is greater than 12.
pub fn sub_481530_blink(counter: &mut i32) -> (bool, i32) {
    let next = *counter + 1;
    let v18 = next / 25;
    *counter = next % 25;
    (*counter > 12, v18)
}

/// Slider repeat state of `sub_4BA4B0` (`0x004BA4B0`).  `alive` is
/// `sub_4EC810() != 0`; `word200` is the word at `+200`; `byte202` is the
/// signed byte at `+202`; `saved_tick` is the dword at `+196`; `flags8` is the
/// byte at `+8`; `speed`/`fallback` are the floats at `+96`/`+100`;
/// `value` is the slider at `+112`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4ba4b0State {
    pub alive: bool,
    pub word200: i32,
    pub byte202: i8,
    pub saved_tick: i32,
    pub flags8: u8,
    pub speed: f32,
    pub fallback: f32,
    pub value: f32,
}

/// Environment values read by `sub_4BA4B0` (`0x004BA4B0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4ba4b0Env {
    pub mode_4b9110: i32,
    pub tick: i32,
    pub threshold_821b30: i32,
    pub ge_91d0: i32,
    pub le_9170: i32,
    pub r_9260: i32,
    pub r_9290: i32,
}

fn sub_4ba4b0_elapsed(tick: i32, saved_tick: i32) -> i32 {
    if tick == saved_tick {
        saved_tick - tick
    } else {
        tick - saved_tick
    }
}

/// `sub_4BA4B0` (`0x004BA4B0`): when `sub_4EC810() == 0` clears bit 0x20 of
/// the byte at `+8`, zeroes word 200, sets byte 202 to 0xff and returns the
/// object pointer.  With `v7 = word200 != 0 ? 2 : sub_4B9110(a1)`:
/// v7 == 2 sets bit 0x20 and word 200 = 1; v7 == 3/4 entering from a
/// different byte 202 records `dword_9E6D54` and the mode; a nonzero word 200
/// runs `sub_4B9450(a1, v6, 0)` where `v6` is `threshold - le_9170` when
/// `ge_91d0 >= threshold` (or 0 when `le_9170 > threshold`), else `r_9260`,
/// only when `r_9290 != v6`.  The step `v4` is `speed` unless `speed <= 0.0`
/// or its raw bits exceed 1.0, else `fallback`.  Auto-repeat (byte202 == 3
/// with v7 == 3, or byte202 == 4 with v7 == 4) uses the tick distance,
/// adjusts `value` by `-v4`/`+v4` with 0.0/1.0 clamps when the distance is at
/// least 0x20, calls `sub_4B9390(a1, value, 0)`, records the tick and returns
/// it; a shorter distance returns the distance.  Other combinations set byte
/// 202 to 0xff and return the object pointer.
pub fn sub_4ba4b0_step(
    state: &mut Sub4ba4b0State,
    env: &Sub4ba4b0Env,
    this_token: i32,
    mut set_9450: impl FnMut(i32),
    mut set_9390: impl FnMut(f32),
) -> i32 {
    if !state.alive {
        state.flags8 &= !0x20;
        state.word200 = 0;
        state.byte202 = -1;
        return this_token;
    }
    let v7 = if state.word200 != 0 {
        2
    } else {
        env.mode_4b9110
    };
    let mut label14 = false;
    if v7 == 2 {
        state.flags8 |= 0x20;
        state.word200 = 1;
        label14 = true;
    } else if v7 == 3 && state.byte202 != 3 {
        state.saved_tick = env.tick;
        state.flags8 |= 0x20;
        state.byte202 = 3;
    } else if v7 == 4 && state.byte202 != 4 {
        state.saved_tick = env.tick;
        state.flags8 |= 0x20;
        state.byte202 = 4;
    }
    if !label14 && state.word200 != 0 {
        label14 = true;
    }
    if label14 {
        if v7 == 2 {
            let v6 = if env.ge_91d0 >= env.threshold_821b30 {
                if env.le_9170 <= env.threshold_821b30 {
                    env.threshold_821b30 - env.le_9170
                } else {
                    0
                }
            } else {
                env.r_9260
            };
            if env.r_9290 != v6 {
                set_9450(v6);
            }
        } else {
            state.word200 = 0;
        }
    }
    let v4 = if state.speed <= 0.0 || (state.speed.to_bits() as i32) > 1_065_353_216 {
        state.fallback
    } else {
        state.speed
    };
    if state.byte202 == 3 && v7 == 3 {
        let result = sub_4ba4b0_elapsed(env.tick, state.saved_tick);
        if result >= 0x20 {
            state.value -= v4;
            if state.value < 0.0 {
                state.value = 0.0;
            }
            set_9390(state.value);
            state.saved_tick = env.tick;
            return env.tick;
        }
        return result;
    }
    if state.byte202 == 4 && v7 == 4 {
        let result = sub_4ba4b0_elapsed(env.tick, state.saved_tick);
        if result >= 0x20 {
            state.value += v4;
            if state.value > 1.0 {
                state.value = f32_bits(0x3f80_0000);
            }
            set_9390(state.value);
            state.saved_tick = env.tick;
            return env.tick;
        }
        return result;
    }
    state.byte202 = -1;
    this_token
}

fn sub_4a8160_delete_at(buf: &mut [u8], cursor: i32) {
    let len = buf.len();
    let mut i = cursor as usize;
    while i + 1 < len {
        buf[i] = buf[i + 1];
        i += 1;
    }
    buf[len - 2] = b' ';
}

fn sub_4a8160_insert(buf: &mut [u8], cursor: &mut i32, ch: u8) {
    let len = buf.len() as i32;
    let index = *cursor as usize;
    if index < buf.len() {
        buf[index] = ch;
    }
    *cursor += 1;
    if *cursor > len - 2 {
        *cursor = len - 2;
    }
}

/// `sub_4A8160` (`0x004A8160`): fixed-width in-place text field editor.
/// First `*a4` is clamped to `0..=a2-2`, every NUL before the last byte is
/// replaced by a space, and the last byte becomes NUL.  A '.' is rejected
/// when `a5 != 0` or the field already contains a dot.  Digits `'0'..'9'` and
/// '.' insert at the cursor and increment it (clamped to `a2-2`); '-' inserts
/// only when the cursor is 0.  Left (0x4B00) decrements, Right (0x4D00)
/// increments (up to `a2-2`), Backspace (8) decrements then deletes at the
/// cursor, Delete (0x5300) deletes at the cursor: shift left from the cursor
/// and put a space at `a2-2`.  Valid edits return 2, others 0.  Finally the
/// copy-out skips leading spaces, stops at NUL and strips trailing spaces;
/// the second tuple element is that string (the `strncpy_` destination in the
/// decompilation is an undefined register, so it is returned here).
pub fn sub_4a8160_edit(
    buf: &mut [u8],
    cursor: &mut i32,
    key: u16,
    dot_forbidden: bool,
) -> (i32, Vec<u8>) {
    let len = buf.len() as i32;
    if len < 2 {
        return (0, Vec::new());
    }
    if *cursor < 0 {
        *cursor = 0;
    }
    if *cursor >= len {
        *cursor = len - 2;
    }
    for i in 0..(len as usize - 1) {
        if buf[i] == 0 {
            buf[i] = b' ';
        }
    }
    buf[len as usize - 1] = 0;
    let mut has_dot = false;
    for i in 0..len as usize {
        if buf[i] == b'.' {
            has_dot = true;
        }
    }
    let mut v16 = 0;
    let skip_dot = key == u16::from(b'.') && (dot_forbidden || has_dot);
    if !skip_dot {
        if key >= 0x34 {
            if key > 0x38 {
                if key >= 0x4b00 {
                    if key <= 0x4b00 {
                        if *cursor > 0 {
                            *cursor -= 1;
                        }
                        v16 = 2;
                    } else if key < 0x4d00 {
                        // no-op
                    } else if key <= 0x4d00 {
                        if len - 2 > *cursor {
                            *cursor += 1;
                        }
                        v16 = 2;
                    } else if key == 21_248 {
                        sub_4a8160_delete_at(buf, *cursor);
                        v16 = 2;
                    }
                } else if key == 0x39 {
                    sub_4a8160_insert(buf, cursor, key as u8);
                    v16 = 2;
                }
            } else {
                sub_4a8160_insert(buf, cursor, key as u8);
                v16 = 2;
            }
        } else if key >= 0x30 {
            sub_4a8160_insert(buf, cursor, key as u8);
            v16 = 2;
        } else if key < 0x2d {
            if key == 8 && *cursor >= 1 {
                *cursor -= 1;
                sub_4a8160_delete_at(buf, *cursor);
                v16 = 2;
            }
        } else if key > 0x2d {
            if key == u16::from(b'.') {
                sub_4a8160_insert(buf, cursor, b'.');
                v16 = 2;
            }
        } else {
            if *cursor == 0 {
                buf[0] = b'-';
                *cursor += 1;
            }
            v16 = 2;
        }
    }
    let mut i = 0usize;
    while i < buf.len() && buf[i] == b' ' {
        i += 1;
    }
    let mut out = Vec::new();
    while i < buf.len() && buf[i] != 0 {
        out.push(buf[i]);
        i += 1;
    }
    while out.last() == Some(&b' ') {
        out.pop();
    }
    (v16, out)
}

/// Row positions produced by `sub_4A1BB0` (`0x004A1BB0`).  Every position
/// starts at `y0` and advances by 15 pixels per displayed line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub4a1bb0Rows {
    pub header_y: i32,
    pub main_rows: Vec<i32>,
    pub footer_y: Option<i32>,
    pub extra_rows: Vec<i32>,
    pub header_color: i32,
    pub row_color: i32,
}

/// `sub_4A1BB0` (`0x004A1BB0`): row layout.  `mode = dword_72B834`:
/// 0 -> header at y0 and 7 rows at y0+15..y0+105; 2 -> the same 7 rows and,
/// when `extra_condition` is true, one extra row at y0+120; 1 -> header at y0,
/// 3 rows at y0+15/+30/+45, a footer at y0+75 and 2 extra rows at
/// y0+90/+105.  Colours are `-16758122` for both when `variant_colors` is
/// true; otherwise header colour is `-13305387` and row colour is `-1`.
pub fn sub_4a1bb0_layout(
    mode: i32,
    y0: i32,
    extra_condition: bool,
    variant_colors: bool,
) -> Sub4a1bb0Rows {
    let header_color = if variant_colors {
        -16_758_122
    } else {
        -13_305_387
    };
    let row_color = if variant_colors { -16_758_122 } else { -1 };
    let mut rows = Sub4a1bb0Rows {
        header_y: y0,
        main_rows: Vec::new(),
        footer_y: None,
        extra_rows: Vec::new(),
        header_color,
        row_color,
    };
    match mode {
        0 => {
            for i in 1..=7 {
                rows.main_rows.push(y0 + 15 * i);
            }
        }
        1 => {
            for i in 1..=3 {
                rows.main_rows.push(y0 + 15 * i);
            }
            rows.footer_y = Some(y0 + 75);
            rows.extra_rows.push(y0 + 90);
            rows.extra_rows.push(y0 + 105);
        }
        2 => {
            for i in 1..=7 {
                rows.main_rows.push(y0 + 15 * i);
            }
            if extra_condition {
                rows.extra_rows.push(y0 + 120);
            }
        }
        _ => {}
    }
    rows
}

/// Array state cleared by `sub_4980C0` (`0x004980C0`).  Each field is the
/// two-entry global array named after its address offset from `0x72B370`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sub4980c0State {
    pub d370: [i32; 2],
    pub d378: [i32; 2],
    pub d380: [i32; 2],
    pub d388: [i32; 2],
    pub d390: [i32; 2],
    pub d398: [i32; 2],
    pub d3a0: [i32; 2],
    pub d3a8: [i32; 2],
    pub d3b0: [i32; 2],
    pub d3b8: [i32; 2],
    pub d3c0: [i32; 2],
    pub d3c8: [i32; 2],
    pub d3d0: [i32; 2],
}

/// `sub_4980C0` (`0x004980C0`): scans indices `0..n` where
/// `n = dword_7C4BEC == 1 ? 2 : 1`, releasing one resource per index through
/// `sub_526550(first_arg, index)` and clearing the selected globals.  Case 0
/// tries pairs (378,370), (380,370), then singles 380, 378, 370; case 1 uses
/// 3C0; case 2 uses 3A8, 3B0, 3B8; case 3 uses 388 (the remaining case-3
/// branches have lost call arguments in Hex-Rays and are not modelled);
/// case 4 uses 3C8, 3D0.  The returned value is the first matched index, or
/// `n` when nothing matched.
pub fn sub_4980c0_clear(
    state: &mut Sub4980c0State,
    case: i32,
    dword_7c4bec: i32,
    mut release: impl FnMut(usize, i32),
) -> i32 {
    let n = if dword_7c4bec == 1 { 2 } else { 1 };
    for index in 0..n as usize {
        let matched = match case {
            0 => {
                if state.d378[index] != 0 && state.d370[index] != 0 {
                    release(index, 0);
                    state.d378[index] = 0;
                    state.d370[index] = 0;
                    true
                } else if state.d380[index] != 0 && state.d370[index] != 0 {
                    release(index, 0);
                    state.d380[index] = 0;
                    state.d370[index] = 0;
                    true
                } else if state.d380[index] != 0 {
                    release(index, 0);
                    state.d380[index] = 0;
                    true
                } else if state.d378[index] != 0 {
                    release(index, 0);
                    state.d378[index] = 0;
                    true
                } else if state.d370[index] != 0 {
                    release(index, 0);
                    state.d370[index] = 0;
                    true
                } else {
                    false
                }
            }
            1 => {
                if state.d3c0[index] != 0 {
                    release(index, 0);
                    state.d3c0[index] = 0;
                    true
                } else {
                    false
                }
            }
            2 => {
                if state.d3a8[index] != 0 {
                    release(index, 0);
                    state.d3a8[index] = 0;
                    true
                } else if state.d3b0[index] != 0 {
                    release(index, 0);
                    state.d3b0[index] = 0;
                    true
                } else if state.d3b8[index] != 0 {
                    release(index, 0);
                    state.d3b8[index] = 0;
                    true
                } else {
                    false
                }
            }
            3 => {
                if state.d388[index] != 0 {
                    let value = state.d388[index];
                    release(index, value);
                    state.d388[index] = 0;
                    true
                } else {
                    false
                }
            }
            4 => {
                if state.d3c8[index] != 0 {
                    release(index, 0);
                    state.d3c8[index] = 0;
                    true
                } else if state.d3d0[index] != 0 {
                    release(index, 0);
                    state.d3d0[index] = 0;
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        if matched {
            return index as i32;
        }
    }
    n
}

/// `sub_4E6F80` (`0x004E6F80`) colour word for one 240-entry list item.
/// `v1 = 510 * count / dword_5BCEE8` (pairfinal denominator 24), clamped to
/// 255, then `(v1 << 24) | 0x00E2E2FF`; a nonzero `suppress` word yields 0.
/// A zero count skips the whole item (`None`).
pub fn sub_4e6f80_color(count: i32, denom: i32, suppress: bool) -> Option<u32> {
    if count == 0 {
        return None;
    }
    let mut v1 = 510 * count / denom;
    if v1 >= 255 {
        v1 = 255;
    }
    Some(if suppress {
        0
    } else {
        ((v1 as u32) << 24) | 0x00e2_e2ff
    })
}

/// Clip flags computed by `sub_4E6F80` (`0x004E6F80`): 16 when the reciprocal
/// depth `z` is negative or >= 1.0; otherwise bit 3 (8) when
/// `y < 120` or bit 2 (4) when `y > 2040`, and bit 0 (1) when `x < 0` or
/// bit 1 (2) when `x > 3840`.  Bounds read from pairfinal:
/// `dword_680F78 = 0`, `dword_680F7C = 3840`, `dword_680F80 = 120`,
/// `dword_680F84 = 2040`, `dword_680F94 = 0x3f800000` (1.0).
pub fn sub_4e6f80_clip_flags(z: f32, x: i32, y: i32) -> u8 {
    if z < 0.0 || z >= f32_bits(0x3f80_0000) {
        return 16;
    }
    let mut flags = 0u8;
    if y < 120 {
        flags = 8;
    } else if y > 2040 {
        flags = 4;
    }
    if x < 0 {
        flags |= 1;
    } else if x > 3840 {
        flags |= 2;
    }
    flags
}

// ---------------------------------------------------------------------------
// Registration / teardown call fragments
// ---------------------------------------------------------------------------

/// Literal argument pack passed to `sub_481A00` by `sub_4950D0` (`0x004950D0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub481a00Args4950d0 {
    pub a1: i32,
    pub a2: &'static str,
    pub a3: &'static str,
    pub a4: i32,
    pub a5: i32,
    pub a6: i32,
    pub a7: i32,
    pub callback: u32,
}

pub const SUB_481A00_ARGS_4950D0: Sub481a00Args4950d0 = Sub481a00Args4950d0 {
    a1: 1,
    a2: "dword_729CE0",
    a3: "dword_729CE4",
    a4: 2,
    a5: 0,
    a6: 1,
    a7: 0,
    callback: 0x0049_5040,
};

/// `sub_4950D0` (`0x004950D0`): stores `a2` in `dword_5B81B4`, converts `a1`
/// and two lost register values (`v2`, `v3`) through `sub_530080` into
/// `dword_729CE0/CE4/CE8`, then calls `sub_481A00` with
/// [`SUB_481A00_ARGS_4950D0`].  The two lost values are explicit inputs here,
/// and `globals = [5B81B4, 729CE0, 729CE4, 729CE8]`.
pub fn sub_4950d0(
    a1: i32,
    a2: i32,
    ce4_input: i32,
    ce8_input: i32,
    globals: &mut [i32; 4],
    mut convert: impl FnMut(i32) -> i32,
    start: impl FnOnce(&Sub481a00Args4950d0) -> i32,
) -> i32 {
    globals[0] = a2;
    globals[1] = convert(a1);
    globals[2] = convert(ce4_input);
    globals[3] = convert(ce8_input);
    start(&SUB_481A00_ARGS_4950D0)
}

/// `sub_4A5A30` (`0x004A5A30`): copies `a3` into a local buffer
/// (`sub_548660`), calls `sub_4A5700(a1, a4, a3)`, obtains the return value
/// from `sub_4A5850(a1, a2, a6, a5)`, then copies into the table at
/// `word_5B87B8[16 * a1]` (word index 16*a1, byte stride 32).  The first
/// argument of the last copy is lost (`v6`), represented as 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a5a30(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    mut copy_local: impl FnMut(i32),
    mut call_4a5700: impl FnMut(i32, i32, i32),
    mut call_4a5850: impl FnMut(i32, i32, i32, i32) -> i32,
    mut copy_table: impl FnMut(i32, i32),
) -> i32 {
    copy_local(a3);
    call_4a5700(a1, a4, a3);
    let result = call_4a5850(a1, a2, a6, a5);
    copy_table(0, 16 * a1);
    result
}

/// `sub_4E04D0` (`0x004E04D0`): calls `sub_4E1340(a3, a4)`, then always calls
/// `sub_548660(v4, a2)` (both arms select the same `a2`) and returns its
/// value.  `v4` (the lost ecx) is not part of the modelled copy closure.
pub fn sub_4e04d0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut call_4e1340: impl FnMut(i32, i32),
    mut copy: impl FnMut(i32) -> i32,
) -> i32 {
    call_4e1340(a3, a4);
    if a1 == 1 && a4 == 0 {
        return copy(a2);
    }
    copy(a2)
}

/// `sub_489460` (`0x00489460`): loops `i = 0,1,...` while
/// `sub_488490(a1, i)` is non-null, calling `sub_4888E0(node, v1)` for each.
/// Then calls `sub_488850(a1, v1)`, increments the dword at `a1 + 136`,
/// calls `sub_487C70(a1)`, `sub_4897B0()`, `sub_487C70(a1)`, `sub_4898D0()`
/// and `sub_488CB0(a1)`, and returns 1.  `event(opcode, value)` records the
/// fixed sequence: 1=487C70, 2=4897B0, 3=4898D0, 4=488CB0.  `aux` supplies
/// the undefined `v1` register argument.
pub fn sub_489460(
    a1: i32,
    aux: i32,
    field136: &mut i32,
    mut next_item: impl FnMut(i32) -> Option<i32>,
    mut release: impl FnMut(i32, i32),
    mut finish: impl FnMut(i32, i32),
    mut event: impl FnMut(i32, i32),
) -> i32 {
    let mut i = 0;
    while let Some(node) = next_item(i) {
        release(node, aux);
        i += 1;
    }
    finish(a1, aux);
    *field136 = field136.wrapping_add(1);
    event(1, a1);
    event(2, 0);
    event(1, a1);
    event(3, 0);
    event(4, a1);
    1
}

/// `sub_49CD70` (`0x0049CD70`): selects the dword table `byte_7C4B84` when
/// `a1 != 0`, else `byte_7C4B30`; calls `sub_547C8C(a2, 328)`, then
/// `sub_472920(table[4])` and
/// `sub_450B50(table[20], dword_7C4CDC, &dword_72B448, dword_72B450,
/// &dword_72B44C)`, then two 40/unknown-size copies (`copy1`, `copy2`) and
/// returns the `sub_49C670(...)` tail value.  The globals copied by the two
/// qmemcpy calls are not modelled.
pub fn sub_49cd70_select_table<'a>(
    a1: i32,
    table_7c4b30: &'a [i32; 24],
    table_7c4b84: &'a [i32; 24],
) -> &'a [i32; 24] {
    if a1 != 0 {
        table_7c4b84
    } else {
        table_7c4b30
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sub_49cd70_begin(
    a1: i32,
    a2: i32,
    table_7c4b30: &[i32; 24],
    table_7c4b84: &[i32; 24],
    dword_7c4cdc: i32,
    mut call_547c8c: impl FnMut(i32, i32),
    mut call_472920: impl FnMut(i32),
    mut call_450b50: impl FnMut(i32, i32, i32, i32, i32),
    mut copy1: impl FnMut(),
    mut copy2: impl FnMut(),
    tail: impl FnOnce() -> i32,
) -> i32 {
    let table = sub_49cd70_select_table(a1, table_7c4b30, table_7c4b84);
    call_547c8c(a2, 328);
    call_472920(table[4]);
    call_450b50(
        table[20],
        dword_7c4cdc,
        0x0072_b448,
        0x0072_b450,
        0x0072_b44c,
    );
    copy1();
    copy2();
    tail()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn bits(value: f32) -> u32 {
        value.to_bits()
    }

    #[test]
    fn wrappers_forward_arguments_and_constants() {
        let called = Cell::new(0);
        sub_493420(|| called.set(called.get() + 1));
        assert_eq!(called.get(), 1);

        let this = 0x1122_3344_5566_7788u64;
        let converted = sub_4c6c10(this, |value| {
            assert_eq!(value, this);
            value ^ 0x0101_0101_0101_0101
        });
        assert_eq!(converted, this ^ 0x0101_0101_0101_0101);

        let seen = RefCell::new(Vec::<String>::new());
        let result = sub_489280(
            11,
            22,
            33,
            || b"x=42".to_vec(),
            |a1, a2, text, a3| {
                assert_eq!((a1, a2, a3), (11, 22, 33));
                assert_eq!(text, b"x=42");
                seen.borrow_mut().push("489200".into());
                7
            },
        );
        assert_eq!(result, 7);
        assert_eq!(seen.borrow().len(), 1);

        let formatted = Cell::new(0.0f32);
        let result = sub_4892c0(
            5,
            6,
            7,
            0.25,
            |value| {
                formatted.set(value);
                b"0.25".to_vec()
            },
            |a1, a2, text, a3| {
                assert_eq!((a1, a2, a3), (5, 6, 7));
                assert_eq!(text, b"0.25");
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(formatted.get(), 0.25);

        let probe_called = Cell::new(false);
        assert!(sub_488af0(0xfb, 100, || {
            probe_called.set(true);
            0
        }));
        assert!(!probe_called.get());
        assert!(sub_488af0(0x04, 4, || 5));
        assert!(!sub_488af0(0x04, 5, || 5));
        assert!(!sub_488af0(0x04, -1, || -2));

        let mut a2 = 10;
        let mut a4 = 20;
        let result = sub_49dee0(
            1,
            &mut a2,
            3,
            &mut a4,
            0,
            |_a1, a2, _a3, a4| {
                *a2 += 1;
                *a4 += 2;
                99
            },
            |value| value * 10,
            |value| value * 100,
        );
        assert_eq!(result, 99);
        assert_eq!((a2, a4), (11, 22));

        let mut a2 = 10;
        let mut a4 = 20;
        let result = sub_49dee0(
            1,
            &mut a2,
            3,
            &mut a4,
            1,
            |_a1, a2, _a3, a4| {
                *a2 += 1;
                *a4 += 2;
                99
            },
            |value| value * 10,
            |value| value * 100,
        );
        assert_eq!(result, 2200);
        assert_eq!((a2, a4), (110, 2200));
    }

    #[test]
    fn sub_489130_updates_entry_bits_and_reports_old_bit() {
        let mut entries = [[1, 7, 3], [1, 2, 0], [1, 2, 2]];
        let notified = Cell::new(0);
        assert_eq!(
            sub_489130_update(
                || Some(1),
                |index| {
                    assert_eq!(index, 1);
                    Some(index)
                },
                &mut entries,
                9,
                1,
                || notified.set(notified.get() + 1),
            ),
            1
        );
        assert_eq!(entries[1], [1, 9, 1]);
        assert_eq!(notified.get(), 0);

        assert_eq!(
            sub_489130_update(
                || Some(0),
                |_| Some(0),
                &mut entries,
                8,
                0,
                || notified.set(notified.get() + 1),
            ),
            1
        );
        assert_eq!(entries[0], [1, 8, 2]);
        assert_eq!(notified.get(), 1);

        assert_eq!(
            sub_489130_update(
                || Some(2),
                |_| Some(2),
                &mut entries,
                9,
                1,
                || notified.set(notified.get() + 1),
            ),
            1
        );
        assert_eq!(entries[2], [1, 9, 3]);
        assert_eq!(notified.get(), 1);

        assert_eq!(
            sub_489130_update(
                || None::<usize>,
                |_| Some(0),
                &mut entries,
                5,
                1,
                || notified.set(notified.get() + 1),
            ),
            0
        );
        assert_eq!(
            sub_489130_update(
                || Some(0),
                |_| None::<usize>,
                &mut entries,
                5,
                1,
                || notified.set(notified.get() + 1),
            ),
            0
        );
        assert_eq!(notified.get(), 1);
        assert_eq!(entries[0], [1, 8, 2]);
        let entry = Sub489130Entry {
            first: 1,
            second: 8,
            flags: 2,
        };
        assert_eq!(entry.into_words(), [1, 8, 2]);
    }

    #[test]
    fn sub_481e40_initialises_state_with_decompiled_constants() {
        let mut state = Sub481e40State::default();
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_481e40_init(
            &mut state,
            0x1111,
            0x2222,
            0x4142_4344,
            -7,
            0,
            0x0fe2,
            |pointer| log.borrow_mut().push(format!("4800e0:{pointer:x}")),
            || log.borrow_mut().push("4902f0".into()),
            |a1, a2, a3| {
                assert_eq!((a1, a2, a3), (0x1111, 0, 0));
                log.borrow_mut().push("480550".into());
                37
            },
        );
        assert_eq!(result, 37);
        assert_eq!(*log.borrow(), ["4800e0:41424344", "4902f0", "480550"]);
        assert_eq!(state.dword_726cf8, 0);
        assert_eq!(state.dword_726bf4, 0);
        assert_eq!(state.dword_726c20, 0x1111);
        assert_eq!(state.dword_726c24, 0x2222);
        assert_eq!(state.dword_726c14, 2);
        assert_eq!(state.byte_726c10, 1);
        assert_eq!(state.dword_726d00, 0x0fe2);
        assert_eq!(state.dword_726d04, 7);
        assert_eq!(state.byte_726d08, 0x44);
        assert_eq!(state.dword_726c18, 0);

        let mut zero_abs = Sub481e40State::default();
        let result = sub_481e40_init(
            &mut zero_abs,
            1,
            2,
            0,
            0,
            99,
            4066,
            |_| {},
            || {},
            |_, _, _| 5,
        );
        assert_eq!(result, 99);
        assert_eq!(zero_abs.dword_726d04, 0);
        assert_eq!(zero_abs.byte_726d08, 1);
        assert_eq!(zero_abs.dword_726c18, 99);

        let mut nonzero_abs_zero_byte = Sub481e40State::default();
        let result = sub_481e40_init(
            &mut nonzero_abs_zero_byte,
            1,
            2,
            0x100,
            5,
            0,
            4066,
            |_| {},
            || {},
            |_, _, _| 5,
        );
        assert_eq!(result, 5);
        assert_eq!(nonzero_abs_zero_byte.dword_726d04, 5);
        assert_eq!(nonzero_abs_zero_byte.byte_726d08, 0);
        assert_eq!(nonzero_abs_zero_byte.dword_726c18, 0);
    }

    #[test]
    fn sub_487d70_releases_three_lists_and_handle() {
        let mut lists = Sub487d70Lists {
            list53: vec![1, 2, 3],
            list54: vec![4],
            list55: vec![5, 6],
            field56: 77,
        };
        let log = RefCell::new(Vec::<String>::new());
        sub_487d70_release(
            &mut lists,
            -9,
            |node, extra| log.borrow_mut().push(format!("d53:{node}:{extra}")),
            |node| log.borrow_mut().push(format!("ds:{node}")),
            |handle| log.borrow_mut().push(format!("c:{handle}")),
        );
        assert_eq!(
            *log.borrow(),
            ["d53:1:-9", "d53:2:-9", "d53:3:-9", "ds:4", "ds:5", "ds:6", "c:77"]
        );
        assert!(lists.list53.is_empty());
        assert!(lists.list54.is_empty());
        assert!(lists.list55.is_empty());
        assert_eq!(lists.field56, 0);

        let log2 = RefCell::new(Vec::<String>::new());
        sub_487d70_release(
            &mut lists,
            0,
            |node, _| log2.borrow_mut().push(format!("d53:{node}")),
            |node| log2.borrow_mut().push(format!("ds:{node}")),
            |_| log2.borrow_mut().push("close".into()),
        );
        assert!(log2.borrow().is_empty());
    }

    #[test]
    fn sub_4e0360_table_dispatch_matches_decompiled_branches() {
        let log = RefCell::new(Vec::<String>::new());
        let mut c0550 = |_a2: i32, index: i32| {
            log.borrow_mut().push(format!("check:{index}"));
            0
        };
        let mut a1510 = || log.borrow_mut().push("1510".into());
        let mut a13d0 = || log.borrow_mut().push("13d0".into());
        let mut a16d0 = || log.borrow_mut().push("16d0".into());
        let mut a1340 = |_a2: i32, arg: i32| {
            log.borrow_mut().push(format!("1340:{arg}"));
            41
        };
        let result = sub_4e0360(
            1,
            7,
            &[2, 4, 1],
            &mut c0550,
            &mut a1510,
            &mut a13d0,
            &mut a16d0,
            &mut a1340,
        );
        assert_eq!(result, 2);
        assert_eq!(*log.borrow(), ["check:0", "1510", "check:1", "13d0"]);

        let log = RefCell::new(Vec::<String>::new());
        let mut c0550 = |_a2: i32, index: i32| {
            log.borrow_mut().push(format!("check:{index}"));
            0
        };
        let mut a1510 = || log.borrow_mut().push("1510".into());
        let mut a13d0 = || log.borrow_mut().push("13d0".into());
        let mut a16d0 = || log.borrow_mut().push("16d0".into());
        let mut a1340 = |_a2: i32, arg: i32| {
            log.borrow_mut().push(format!("1340:{arg}"));
            41
        };
        let result = sub_4e0360(
            1,
            7,
            &[3, 0, 4],
            &mut c0550,
            &mut a1510,
            &mut a13d0,
            &mut a16d0,
            &mut a1340,
        );
        assert_eq!(result, 41);
        assert_eq!(*log.borrow(), ["check:0", "16d0", "1340:1"]);

        let log = RefCell::new(Vec::<String>::new());
        let mut c0550 = |_a2: i32, index: i32| {
            log.borrow_mut().push(format!("check:{index}"));
            1
        };
        let mut a1510 = || log.borrow_mut().push("1510".into());
        let mut a13d0 = || log.borrow_mut().push("13d0".into());
        let mut a16d0 = || log.borrow_mut().push("16d0".into());
        let mut a1340 = |_a2: i32, arg: i32| {
            log.borrow_mut().push(format!("1340:{arg}"));
            88
        };
        let result = sub_4e0360(
            1,
            7,
            &[2, 4],
            &mut c0550,
            &mut a1510,
            &mut a13d0,
            &mut a16d0,
            &mut a1340,
        );
        assert_eq!(result, 2);
        assert_eq!(*log.borrow(), ["check:0", "check:1"]);

        let log = RefCell::new(Vec::<String>::new());
        let mut c0550 = |_a2: i32, index: i32| {
            log.borrow_mut().push(format!("check:{index}"));
            0
        };
        let mut a1510 = || log.borrow_mut().push("1510".into());
        let mut a13d0 = || log.borrow_mut().push("13d0".into());
        let mut a16d0 = || log.borrow_mut().push("16d0".into());
        let mut a1340 = |_a2: i32, arg: i32| {
            log.borrow_mut().push(format!("1340:{arg}"));
            88
        };
        let result = sub_4e0360(
            0,
            7,
            &[4, 2],
            &mut c0550,
            &mut a1510,
            &mut a13d0,
            &mut a16d0,
            &mut a1340,
        );
        assert_eq!(result, 1);
        assert_eq!(*log.borrow(), ["check:0", "13d0"]);
    }

    #[test]
    fn sub_4a0e30_selects_start_mode_and_return_code() {
        let mut starts = Vec::new();
        let result = sub_4a0e30_select(1, 0, 0, 0, |start| starts.push(start));
        assert_eq!(result.code, 5);
        assert_eq!(result.wrote, Some(1));
        assert!(starts.is_empty());
        assert_eq!(result.start_mode, None);

        let mut starts = Vec::new();
        let result = sub_4a0e30_select(1, 1, 0, 0, |start| starts.push(start));
        assert_eq!(result.code, 2);
        assert_eq!(result.wrote, Some(0));
        assert_eq!(
            starts,
            [Sub4a0e30Start {
                mode: 2,
                callback: 0x004a_0c30
            }]
        );
        assert_eq!(result.start_mode, Some(2));
        assert_eq!(result.start_callback, Some(0x004a_0c30));

        let mut starts = Vec::new();
        let result = sub_4a0e30_select(1, 1, 1, 0, |start| starts.push(start));
        assert_eq!((result.code, result.wrote), (5, Some(1)));
        assert!(starts.is_empty());

        let mut starts = Vec::new();
        let result = sub_4a0e30_select(0, 1, 0, 0, |start| starts.push(start));
        assert_eq!((result.code, result.wrote), (2, Some(0)));
        assert_eq!(
            starts,
            [Sub4a0e30Start {
                mode: 2,
                callback: 0x004a_0b10
            }]
        );

        let mut starts = Vec::new();
        let result = sub_4a0e30_select(0, 3, 0, 7, |start| starts.push(start));
        assert_eq!((result.code, result.wrote), (2, Some(0)));
        assert_eq!(
            starts,
            [Sub4a0e30Start {
                mode: 7,
                callback: 0x004a_0b10
            }]
        );
    }

    #[test]
    fn sub_4c3160_lookup_uses_pairfinal_tables() {
        let first = |index: usize| {
            move |base: u8| {
                assert_eq!(base, 0x06);
                index
            }
        };
        assert_eq!(sub_4c3160_lookup(0, first(0)), 0x3b);
        assert_eq!(sub_4c3160_lookup(0, first(5)), 0x3d);
        assert_eq!(sub_4c3160_lookup(1, first(2)), 0x3d);
        assert_eq!(sub_4c3160_lookup(2, first(3)), 0x35);
        assert_eq!(sub_4c3160_lookup(3, first(0)), 0x33);
        assert_eq!(sub_4c3160_lookup(4, first(5)), 0x32);
        assert_eq!(sub_4c3160_lookup(5, first(2)), 0x3d);
        assert_eq!(sub_4c3160_lookup(6, first(3)), 0x3f);
        assert_eq!(sub_4c3160_lookup(10, first(1)), 0x33);
        assert_eq!(sub_4c3160_lookup(11, first(5)), 0x35);
        assert_eq!(sub_4c3160_lookup(15, first(5)), 0x35);
        assert_eq!(sub_4c3160_lookup(12, first(4)), 0x3c);
        assert_eq!(sub_4c3160_lookup(16, first(4)), 0x3c);
        assert_eq!(sub_4c3160_lookup(13, first(2)), 0x3e);
        assert_eq!(sub_4c3160_lookup(14, first(4)), 0x3f);
        assert_eq!(sub_4c3160_lookup(17, first(0)), 0x38);
        assert_eq!(sub_4c3160_lookup(18, first(5)), 0x40);
        let untouched = |_base: u8| -> usize { panic!("default case must not call pick") };
        for case in [7, 8, 9, 19, 20, -1, 100] {
            assert_eq!(sub_4c3160_lookup(case, untouched), 50);
        }
    }

    #[test]
    fn sub_49afa0_metrics_match_decompiled_literals() {
        for (a2, expected) in [(0, 45), (1, 70), (2, 100), (3, 72), (4, 0), (-1, 0)] {
            assert_eq!(sub_49afa0_metric(1, a2), Some(expected));
        }
        assert_eq!(sub_49afa0_metric(2, 0), Some(5));
        assert_eq!(sub_49afa0_metric(3, 0), Some(4));
        assert_eq!(sub_49afa0_metric(4, 0), Some(30));
        assert_eq!(sub_49afa0_metric(8, 0), Some(2));
        for a1 in [0, 7, 9, -1, 100] {
            assert_eq!(sub_49afa0_metric(a1, 0), Some(0));
        }
        assert_eq!(sub_49afa0_metric(5, 0), None);
        assert_eq!(sub_49afa0_metric(6, 0), None);
    }

    #[test]
    fn sub_4ee210_hsv_matches_decompiled_formula() {
        let mut out = [0i32; 4];
        assert_eq!(sub_4ee210_hsv([0, 255, 255, 42], &mut out), 0);
        assert_eq!(out, [255, 0, 0, 42]);
        assert_eq!(sub_4ee210_hsv([85, 255, 255, 7], &mut out), 0);
        assert_eq!(out, [2, 255, 0, 7]);
        assert_eq!(sub_4ee210_hsv([128, 255, 255, 0], &mut out), 255);
        assert_eq!(out, [0, 255, 255, 0]);
        assert_eq!(sub_4ee210_hsv([170, 255, 255, 0], &mut out), 255);
        assert_eq!(out, [0, 4, 255, 0]);
        assert_eq!(sub_4ee210_hsv([213, 255, 255, 0], &mut out), 255);
        // Round-half-up (not floor): 0x4EE315..0x4EE319 carry the adc bit.
        assert_eq!(out, [253, 0, 255, 0]);
        assert_eq!(sub_4ee210_hsv([255, 255, 255, 0], &mut out), 6);
        assert_eq!(out, [255, 0, 6, 0]);
        assert_eq!(sub_4ee210_hsv([100, 0, 200, 3], &mut out), 200);
        assert_eq!(out, [200, 200, 200, 3]);
        assert_eq!(sub_4ee210_hsv([100, 255, 0, 9], &mut out), 0);
        assert_eq!(out, [0, 0, 0, 9]);
        assert_eq!(sub_4ee210_hsv([0, 255, 300, 0], &mut out), 1);
        assert_eq!(out, [255, 1, 1, 0]);
        assert_eq!(sub_4ee210_hsv([0, 0, 10, 5], &mut out), 10);
        assert_eq!(out, [10, 10, 10, 5]);
        assert_eq!(sub_4ee210_hsv([50, 100, -5, 11], &mut out), 0);
        assert_eq!(out, [0, 0, 0, 11]);
    }

    #[test]
    fn sub_4ee210_hsv_matches_round596_dump_rows() {
        use crate::retail_dump_align596_m::{r596_rgb_to_hsv, R596_4DC260_ROWS};

        let mut out = [0i32; 4];
        let mut matched = 0;
        for (rgb, want) in R596_4DC260_ROWS {
            let hsv = r596_rgb_to_hsv(i32::from(rgb[0]), i32::from(rgb[1]), i32::from(rgb[2]), 0);
            // sub_4DC260: V *= 4, clamp to [24, 255].
            let v = (hsv[2] * 4).clamp(24, 255);
            sub_4ee210_hsv([hsv[0], hsv[1], v, hsv[3]], &mut out);
            let got =
                0xFF00_0000u32 | ((out[0] as u32) << 16) | ((out[1] as u32) << 8) | out[2] as u32;
            assert_eq!(got, want, "rgb {rgb:?} hsv {hsv:?}");
            matched += 1;
        }
        assert_eq!(
            matched, 18,
            "18 unique rows across six dumps / 96 observations"
        );

        // The rounding-sensitive example from Round596 batch M: the old
        // floor-shift formula returned 0xFFF1FCFF for this row.
        let hsv = r596_rgb_to_hsv(198, 207, 210, 0);
        assert_eq!(hsv[..3], [139, 14, 210]);
        assert_eq!(sub_4ee210_hsv([139, 14, 255, 0], &mut out), 255);
        assert_eq!(out[..3], [241, 251, 255]);
        assert_eq!(
            0xFF00_0000u32 | ((out[0] as u32) << 16) | ((out[1] as u32) << 8) | out[2] as u32,
            0xFFF1_FBFF
        );
    }

    fn pixels_for_4ee620() -> Vec<u32> {
        vec![
            0xffff_ffff,
            0xff00_00ff,
            0x7f00_ff00,
            0x3000_1100,
            0x9000_2200,
            0xff00_3300,
        ]
    }

    #[test]
    fn sub_4ee620_packs_15bit_words_and_selects_palettes() {
        let src = pixels_for_4ee620();
        let out = sub_4ee620_convert(0, 3, 3, 3, 2, false, false, &src, None, None, None, None);
        assert_eq!(out, [0xffff, 0x801f, 0x83e0, 0x8040, 0x8080, 0x80c0]);

        let mut p12 = |v: u16| v.wrapping_add(0x100);
        let mut p11 = |v: u16| v.wrapping_add(0x200);
        let mut p10 = |v: u16| v.wrapping_add(0x300);
        let mut p9 = |v: u16| v.wrapping_add(0x400);
        let out = sub_4ee620_convert(
            0,
            3,
            3,
            3,
            2,
            false,
            false,
            &src,
            Some(&mut p12 as &mut dyn FnMut(u16) -> u16),
            Some(&mut p11 as &mut dyn FnMut(u16) -> u16),
            Some(&mut p10 as &mut dyn FnMut(u16) -> u16),
            Some(&mut p9 as &mut dyn FnMut(u16) -> u16),
        );
        assert_eq!(out, [0xffff, 0x801f, 0x85e0, 0x8140, 0x8380, 0x80c0]);

        let mut p9 = |v: u16| v.wrapping_add(0x400);
        let out = sub_4ee620_convert(
            0,
            3,
            3,
            3,
            2,
            false,
            false,
            &src,
            None,
            None,
            None,
            Some(&mut p9 as &mut dyn FnMut(u16) -> u16),
        );
        assert_eq!(out, [0xffff, 0x801f, 0x87e0, 0x8440, 0x8480, 0x80c0]);
    }

    #[test]
    fn sub_4ee620_flip_and_stride_order_follow_loop_bounds() {
        let src: Vec<u32> = (0..8)
            .map(|value| 0xff00_0000 | ((value as u32) << 3))
            .collect();
        let normal = sub_4ee620_convert(0, 2, 4, 3, 2, false, false, &src, None, None, None, None);
        assert_eq!(normal, [0x8000, 0x8001, 0x8002, 0x8004, 0x8005, 0x8006]);
        let flip_x = sub_4ee620_convert(0, 2, 4, 3, 2, true, false, &src, None, None, None, None);
        assert_eq!(flip_x, [0x8003, 0x8001, 0x8000, 0x8007, 0x8005, 0x8004]);
        let flip_y = sub_4ee620_convert(0, 2, 4, 3, 2, false, true, &src, None, None, None, None);
        assert_eq!(flip_y, [0x8004, 0x8005, 0x8006, 0x8000, 0x8001, 0x8002]);
    }

    #[test]
    fn sub_485df0_builds_path_and_double_byte_suffix() {
        let path = sub_485df0_build_path(b"C:\\NFS4\\", b"slot1", b"rp4\0");
        assert_eq!(path, b"C:\\NFS4\\Saves\\slot1.rp4\0".to_vec());
        let mut dst = Vec::new();
        append_double_byte_string(&mut dst, b"AB\0");
        assert_eq!(dst, b"AB\0");
        let mut dst = Vec::new();
        append_double_byte_string(&mut dst, b"A\0BC\0");
        assert_eq!(dst, b"A\0");
        let mut dst = Vec::new();
        append_double_byte_string(&mut dst, b"ABC\0");
        assert_eq!(dst, b"ABC\0");
    }

    #[test]
    fn sub_489b80_fills_index_table_and_runs_optional_pipeline() {
        let mut table = vec![99];
        let log = RefCell::new(Vec::<i32>::new());
        let result = sub_489b80_rebuild(
            3,
            -2,
            &mut table,
            0x42,
            11,
            |count| log.borrow_mut().push(count),
            |value| {
                log.borrow_mut().push(value);
                value + 1
            },
            |value| {
                log.borrow_mut().push(value);
                value + 2
            },
            |a, b| {
                log.borrow_mut().push(a);
                log.borrow_mut().push(b);
            },
        );
        assert_eq!(result, 1);
        assert_eq!(table, [0, 1, 2]);
        assert!(log.borrow().is_empty());

        let mut table = Vec::new();
        let log = RefCell::new(Vec::<i32>::new());
        let result = sub_489b80_rebuild(
            3,
            0,
            &mut table,
            0x42,
            11,
            |count| log.borrow_mut().push(count),
            |value| {
                log.borrow_mut().push(value);
                value + 1
            },
            |value| {
                log.borrow_mut().push(value);
                value + 2
            },
            |a, b| {
                log.borrow_mut().push(a);
                log.borrow_mut().push(b);
            },
        );
        assert_eq!(result, 1);
        assert_eq!(table, [0, 1, 2]);
        assert_eq!(*log.borrow(), [3, 0x42, 0x43, 0x45, 11]);
    }

    #[test]
    fn sub_4c3a20_init_writes_decompiled_fields_and_constants() {
        let mut state = Sub4c3a20State::default();
        let log = RefCell::new(Vec::<String>::new());
        sub_4c3a20_init(
            &mut state,
            8,
            || 36,
            || 108,
            || b"car04".to_vec(),
            || 3,
            |value| {
                assert_eq!(value, 36);
                log.borrow_mut().push("472be0:36".into());
                1
            },
            0,
            || 44,
            |value| {
                assert_eq!(value, 44);
                log.borrow_mut().push("2d70:44".into());
            },
            |block| block.extend([1.0, 2.0, 0.0078125, 0.5]),
        );
        assert_eq!(state.dword_20, 36);
        assert_eq!(state.dword_32, 1);
        assert_eq!(state.dword_100, 0);
        assert_eq!(state.dword_28, 2);
        assert_eq!(state.dword_24, 0);
        assert_eq!(state.dword_108, 108);
        assert_eq!(state.dword_104, 8);
        assert_eq!(state.name, b"car04");
        assert_eq!(state.dword_36, 1);
        assert_eq!(state.block_60, [1.0, 2.0, 0.0078125, 0.5]);
        assert_eq!(bits(state.float_88), 0);
        assert_eq!(state.dword_92, 0);
        assert_eq!(bits(state.float_96), 0x3c00_0000);
        assert_eq!(state.dword_56, 0);
        assert_eq!(*log.borrow(), ["472be0:36", "2d70:44"]);

        let mut reset_by_zero = Sub4c3a20State::default();
        sub_4c3a20_init(
            &mut reset_by_zero,
            8,
            || 36,
            || 108,
            || Vec::new(),
            || 3,
            |_| 0,
            0,
            || 44,
            |_| {},
            |_| {},
        );
        assert_eq!(reset_by_zero.dword_36, 0);

        let mut reset_by_flag = Sub4c3a20State::default();
        sub_4c3a20_init(
            &mut reset_by_flag,
            8,
            || 36,
            || 108,
            || Vec::new(),
            || 3,
            |_| 1,
            1,
            || 44,
            |_| {},
            |_| {},
        );
        assert_eq!(reset_by_flag.dword_36, 0);

        let mut even_count = Sub4c3a20State::default();
        sub_4c3a20_init(
            &mut even_count,
            8,
            || 36,
            || 108,
            || Vec::new(),
            || 4,
            |_| 1,
            0,
            || 44,
            |_| {},
            |_| {},
        );
        assert_eq!(even_count.dword_36, 0);
    }

    #[test]
    fn sub_4e5420_insert_lock_and_return_paths() {
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            false,
            5,
            3,
            0,
            true,
            || {
                log.borrow_mut().push("acquire".into());
                1
            },
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |_| {
                log.borrow_mut().push("find".into());
                7
            },
            |_| log.borrow_mut().push("copy".into()),
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 0);
        assert!(log.borrow().is_empty());

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            true,
            5,
            0,
            0,
            true,
            || {
                log.borrow_mut().push("acquire".into());
                1
            },
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |arg| {
                assert_eq!(arg, 5);
                log.borrow_mut().push(format!("find:{arg}"));
                7
            },
            |_| log.borrow_mut().push("copy".into()),
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 1);
        assert_eq!(
            *log.borrow(),
            ["acquire", "lock", "find:5", "finalize", "unlock", "wake"]
        );

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            true,
            5,
            3,
            0,
            true,
            || 1,
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |_| 7,
            |arg| {
                assert_eq!(arg, 3);
                log.borrow_mut().push("copy".into());
            },
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 1);
        assert_eq!(
            *log.borrow(),
            ["lock", "copy", "finalize", "unlock", "wake"]
        );

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            true,
            5,
            0,
            0,
            true,
            || 1,
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |_| 0,
            |_| log.borrow_mut().push("copy".into()),
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), ["lock", "unlock"]);

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            true,
            0,
            0,
            0,
            true,
            || 1,
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |_| 7,
            |_| log.borrow_mut().push("copy".into()),
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), ["lock", "unlock"]);

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e5420_insert(
            true,
            0,
            0,
            4,
            false,
            || {
                log.borrow_mut().push("acquire".into());
                2
            },
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("unlock".into()),
            |_| 7,
            |_| log.borrow_mut().push("copy".into()),
            || log.borrow_mut().push("finalize".into()),
            || log.borrow_mut().push("wake".into()),
        );
        assert_eq!(result, 1);
        assert_eq!(*log.borrow(), ["acquire", "finalize", "wake"]);
    }

    #[test]
    fn sub_491aa0_dispatch_follows_probe_and_fallback_row() {
        let rows = [
            Sub491aa0Row {
                alive: true,
                probe: true,
                callback20: false,
            },
            Sub491aa0Row {
                alive: true,
                probe: true,
                callback20: false,
            },
            Sub491aa0Row {
                alive: true,
                probe: false,
                callback20: false,
            },
            Sub491aa0Row {
                alive: false,
                probe: true,
                callback20: false,
            },
        ];
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_491aa0_dispatch(
            0,
            0,
            100,
            0xa,
            5,
            &rows,
            |index| {
                log.borrow_mut().push(format!("probe:{index}"));
                0
            },
            |_| {
                log.borrow_mut().push("rowcb".into());
                0
            },
            |a1, a2, a3| {
                log.borrow_mut().push(format!("4903a0:{a1}:{a2}:{a3}"));
            },
            || {
                log.borrow_mut().push("480190".into());
                1
            },
            || log.borrow_mut().push("484bd0".into()),
            |a2| {
                log.borrow_mut().push(format!("4ec880:{a2}"));
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!(
            *log.borrow(),
            [
                "probe:0",
                "probe:1",
                "4903a0:10:0:5",
                "480190",
                "484bd0",
                "4ec880:5"
            ]
        );

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_491aa0_dispatch(
            0,
            0,
            100,
            0xa,
            5,
            &rows,
            |index| {
                log.borrow_mut().push(format!("probe:{index}"));
                if index == 1 {
                    2
                } else {
                    0
                }
            },
            |_| 0,
            |a1, a2, a3| log.borrow_mut().push(format!("4903a0:{a1}:{a2}:{a3}")),
            || {
                log.borrow_mut().push("480190".into());
                0
            },
            || log.borrow_mut().push("484bd0".into()),
            |a2| {
                log.borrow_mut().push(format!("4ec880:{a2}"));
                66
            },
        );
        assert_eq!(result, 66);
        assert_eq!(*log.borrow(), ["probe:0", "probe:1", "4ec880:5"]);

        let mut rows_with_cb = rows;
        rows_with_cb[0].callback20 = true;
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_491aa0_dispatch(
            0,
            0,
            99,
            0xa,
            5,
            &rows_with_cb,
            |_| 0,
            |index| {
                log.borrow_mut().push(format!("rowcb:{index}"));
                77
            },
            |_a1, _a2, a3| log.borrow_mut().push(format!("4903a0:{a3}")),
            || 0,
            || log.borrow_mut().push("484bd0".into()),
            |a2| {
                log.borrow_mut().push(format!("4ec880:{a2}"));
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(*log.borrow(), ["rowcb:0", "4903a0:77", "4ec880:77"]);
    }

    #[test]
    fn sub_486910_register_switch_and_final_args() {
        let convert = |value: i64| value.wrapping_mul(3);
        let a2_value = 0x1122_3344_5566_7788i64;
        let mut state = Sub486910State::default();
        let args = sub_486910(&mut state, 0, a2_value, 3, b"Racer\0", convert);
        let pair = 0x0048_5390i64.wrapping_mul(3);
        assert_eq!(state.dword_7274c0, 0);
        assert_eq!(state.dword_726eec, pair);
        assert_eq!(state.dword_7274b8, pair >> 32);
        assert_eq!(state.dword_7274bc, a2_value);
        assert_eq!(state.dword_726ee4, a2_value.wrapping_mul(3));
        assert_eq!(state.dword_726ee8, 9);
        assert_eq!(state.a_name, b"Racer\0");
        assert_eq!(args, SUB_4820F0_ARGS_486910);
        assert_eq!(args.a1, 1);
        assert_eq!((args.a4, args.a5, args.a7, args.a8), (2, 0, 10, 0));
        assert_eq!(args.a9, 0x0048_6780);
        assert_eq!(args.a10, -1);

        let mut state = Sub486910State::default();
        let _ = sub_486910(&mut state, 1, 0x55, 4, b"A\0", convert);
        assert_eq!(state.dword_726eec, 0x55i64.wrapping_mul(3));
        assert_eq!(state.dword_7274b8, 0x0048_57c0);
        assert_eq!(state.dword_7274bc, 0x0048_5860);

        let mut state = Sub486910State::default();
        let _ = sub_486910(&mut state, 2, 0x66, 5, b"", convert);
        assert_eq!(state.dword_726eec, 0x66i64.wrapping_mul(3));
        assert_eq!(state.dword_7274b8, 0x0048_58b0);
        assert_eq!(state.dword_7274bc, 0x0048_5a20);

        let mut state = Sub486910State::default();
        let _ = sub_486910(&mut state, 3, a2_value, 6, b"", convert);
        let pair = 0x0048_55f0i64.wrapping_mul(3);
        assert_eq!(state.dword_726eec, pair);
        assert_eq!(state.dword_7274b8, pair >> 32);
        assert_eq!(state.dword_7274bc, a2_value);

        let mut state = Sub486910State::default();
        let _ = sub_486910(&mut state, 9, 0x77, 8, b"", convert);
        assert_eq!(state.dword_7274c0, 9);
        assert_eq!(state.dword_726eec, 0);
        assert_eq!(state.dword_726ee4, 0x77i64.wrapping_mul(3));
        assert_eq!(state.dword_726ee8, 24);
    }

    #[test]
    fn sub_484cb0_step_alpha_timer_and_mode_switch() {
        let mut state = Sub484cb0State {
            dword_726c9c: 240,
            dword_726c14: 6,
            dword_5c2eb4: 1.0,
            dword_5c2eb8: 1.0,
        };
        let late6_arg = Cell::new(0);
        let result = sub_484cb0_step(
            &mut state,
            1.9,
            |_, _| panic!("mode callback"),
            |_| panic!("frame callback"),
            || panic!("render"),
            |v| late6_arg.set(v),
            |_| panic!("late7"),
            || panic!("post"),
        );
        assert_eq!(result, 0);
        assert_eq!(late6_arg.get(), 1);
        assert_eq!(state.dword_726c9c, 255);
        assert_eq!(bits(state.dword_5c2eb4), 0);
        assert_eq!(bits(state.dword_5c2eb8), 1_065_352_960);

        let mut state = Sub484cb0State {
            dword_726c9c: 0,
            dword_726c14: 7,
            dword_5c2eb4: 1.0,
            dword_5c2eb8: 1.0,
        };
        let seen = Cell::new(0);
        let result = sub_484cb0_step(
            &mut state,
            2.9,
            |_, _| panic!("mode callback"),
            |_| panic!("frame callback"),
            || panic!("render"),
            |_| panic!("late6"),
            |v| {
                seen.set(v);
                33
            },
            || panic!("post"),
        );
        assert_eq!(result, 33);
        assert_eq!(seen.get(), 2);
        assert_eq!(state.dword_726c9c, 20);
        assert_eq!(bits(state.dword_5c2eb4), 0);
        assert_eq!(bits(state.dword_5c2eb8), 1_065_352_960);

        let mut state = Sub484cb0State {
            dword_726c9c: 250,
            dword_726c14: 2,
            dword_5c2eb4: 1.0,
            dword_5c2eb8: 1.0,
        };
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_484cb0_step(
            &mut state,
            3.9,
            |mode, delta| {
                log.borrow_mut().push(format!("mode:{mode}:{delta}"));
                0
            },
            |_| {
                log.borrow_mut().push("frame".into());
                2
            },
            || log.borrow_mut().push("render".into()),
            |_| {},
            |_| 0,
            || log.borrow_mut().push("post".into()),
        );
        assert_eq!(result, 0);
        assert_eq!(state.dword_726c9c, 255);
        assert_eq!(bits(state.dword_5c2eb4), 1_065_352_960);
        assert_eq!(bits(state.dword_5c2eb8), 931_135_616);
        assert_eq!(*log.borrow(), ["mode:2:3", "post"]);

        let mut state = Sub484cb0State {
            dword_726c9c: 0,
            dword_726c14: 1,
            dword_5c2eb4: 0.0,
            dword_5c2eb8: 0.0,
        };
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_484cb0_step(
            &mut state,
            4.0,
            |mode, delta| {
                log.borrow_mut().push(format!("mode:{mode}:{delta}"));
                9
            },
            |delta| {
                log.borrow_mut().push(format!("frame:{delta}"));
                2
            },
            || log.borrow_mut().push("render".into()),
            |_| {},
            |_| 0,
            || log.borrow_mut().push("post".into()),
        );
        assert_eq!(result, 0);
        assert_eq!(state.dword_726c9c, 20);
        assert_eq!(*log.borrow(), ["mode:1:4", "frame:4", "render", "post"]);

        let mut state = Sub484cb0State {
            dword_726c9c: 0,
            dword_726c14: 3,
            dword_5c2eb4: 0.0,
            dword_5c2eb8: 0.0,
        };
        let result = sub_484cb0_step(
            &mut state,
            1.0,
            |_, _| 5,
            |_| 7,
            || {},
            |_| {},
            |_| 0,
            || {},
        );
        assert_eq!(result, 7);
        assert_eq!(bits(state.dword_5c2eb8), 931_135_616);
    }

    #[test]
    fn sub_48a910_step_clamps_cursor_and_top_using_window_height() {
        let mut state = Sub48a910Window {
            cursor_w100: 2,
            top_w98: 0,
            height_w96: 5,
        };
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_48a910_step(
            &mut state,
            99,
            1,
            || 1,
            || 10,
            || log.borrow_mut().push("scroll".into()),
            || log.borrow_mut().push("after".into()),
        );
        assert_eq!(result, 99);
        assert_eq!(state.cursor_w100, 3);
        assert_eq!(state.top_w98, 0);
        assert!(log.borrow().is_empty());

        let mut state = Sub48a910Window {
            cursor_w100: 4,
            top_w98: 0,
            height_w96: 5,
        };
        let result = sub_48a910_step(&mut state, 99, 1, || 1, || 10, || {}, || {});
        assert_eq!(result, 99);
        assert_eq!(state.cursor_w100, 5);
        assert_eq!(state.top_w98, 1);

        let mut state = Sub48a910Window {
            cursor_w100: 9,
            top_w98: 0,
            height_w96: 5,
        };
        sub_48a910_step(&mut state, 99, 1, || 1, || 10, || {}, || {});
        assert_eq!(state.cursor_w100, 9);
        assert_eq!(state.top_w98, 1);

        let mut state = Sub48a910Window {
            cursor_w100: 0,
            top_w98: 8,
            height_w96: 5,
        };
        sub_48a910_step(&mut state, 99, 1, || 1, || 10, || {}, || {});
        assert_eq!(state.cursor_w100, 1);
        assert_eq!(state.top_w98, 8);

        let mut state = Sub48a910Window {
            cursor_w100: 3,
            top_w98: 9,
            height_w96: 5,
        };
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_48a910_step(
            &mut state,
            -7,
            0,
            || 0,
            || 10,
            || log.borrow_mut().push("scroll".into()),
            || log.borrow_mut().push("after".into()),
        );
        assert_eq!(result, -7);
        assert_eq!(state.cursor_w100, 3);
        assert_eq!(state.top_w98, 5);
        assert_eq!(*log.borrow(), ["scroll", "after"]);

        let mut state = Sub48a910Window {
            cursor_w100: 0,
            top_w98: -3,
            height_w96: 5,
        };
        sub_48a910_step(&mut state, 0, 1, || 0, || 2, || {}, || {});
        assert_eq!(state.top_w98, 0);
    }

    #[test]
    fn sub_4e5110_plan_covers_lock_lookup_and_reallocation() {
        let plan = sub_4e5110_plan(false, 0, || 1, || 2, true, true, true);
        assert_eq!(plan.outcome, 0);
        assert!(!plan.lock_taken);
        assert!(!plan.lock_released);
        assert_eq!(plan.realloc_bytes, None);

        let plan = sub_4e5110_plan(true, 3, || panic!(), || panic!(), true, false, false);
        assert_eq!(plan.outcome, 0);
        assert!(plan.lock_taken);
        assert!(plan.lock_released);
        assert_eq!(plan.realloc_bytes, None);

        let plan = sub_4e5110_plan(true, 0, || 30, || 20, true, true, false);
        assert_eq!(plan.outcome, 1);
        assert_eq!(plan.realloc_bytes, Some(46));
        assert!(plan.head_updated);
        assert!(plan.tail_updated);
        assert!(plan.copied);
        assert!(!plan.callback_called);
        assert!(plan.flag36_set);
        assert!(plan.lock_released);

        let plan = sub_4e5110_plan(true, 0, || 10, || 20, true, true, true);
        assert_eq!(plan.outcome, 1);
        assert_eq!(plan.realloc_bytes, None);
        assert!(!plan.head_updated);
        assert!(!plan.tail_updated);
        assert!(plan.callback_called);
        assert!(!plan.copied);
        assert!(plan.flag36_set);
    }

    #[test]
    fn sub_4ba7a0_slider_keys_clamp_and_use_speed_fallback() {
        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.5,
            speed: 0.25,
            fallback: 0.5,
        };
        let seen = Cell::new(0.0f32);
        let result = sub_4ba7a0_key(&mut state, 0x4b00, 0, 0, |v| seen.set(v));
        assert_eq!(result, 2);
        assert_eq!(state.slider, 0.25);
        assert_eq!(seen.get(), 0.25);

        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.1,
            speed: 0.25,
            fallback: 0.5,
        };
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4b00, 0, 0, |_| {}), 2);
        assert_eq!(state.slider, 0.0);

        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.9,
            speed: 0.25,
            fallback: 0.5,
        };
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4d00, 0, 0, |_| {}), 2);
        assert_eq!(state.slider, 1.0);

        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.4,
            speed: -1.0,
            fallback: 0.5,
        };
        let seen = Cell::new(0.0f32);
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4d00, 0, 0, |v| seen.set(v)), 2);
        assert_eq!(state.slider, 0.9);
        assert_eq!(seen.get(), 0.9);

        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.0,
            speed: 2.0,
            fallback: 0.5,
        };
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4d00, 0, 0, |_| {}), 2);
        assert_eq!(state.slider, 0.5);

        let mut state = Sub4ba7a0State {
            word200: 0,
            slider: 0.5,
            speed: 0.25,
            fallback: 0.5,
        };
        assert_eq!(sub_4ba7a0_key(&mut state, 13, 3, 0, |_| {}), 2);
        assert_eq!(state.slider, 0.25);
        assert_eq!(sub_4ba7a0_key(&mut state, 13, 4, 77, |_| {}), 77);
        assert_eq!(state.slider, 0.5);
        assert_eq!(sub_4ba7a0_key(&mut state, 13, 5, 0, |_| {}), 0);
        assert_eq!(state.slider, 0.5);
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4b01, 0, 0, |_| {}), 0);

        let mut state = Sub4ba7a0State {
            word200: 1,
            slider: 0.5,
            speed: 0.25,
            fallback: 0.5,
        };
        assert_eq!(sub_4ba7a0_key(&mut state, 0x4b00, 0, 0, |_| {}), 0);
        assert_eq!(state.slider, 0.5);
    }

    #[test]
    fn sub_4bc240_step_follows_mode_table_and_threshold_selection() {
        let mut input = Sub4bc240Inputs {
            alive_4ec810: false,
            word200: 4,
            mode_4b9110: 0,
            flags8: 0x30,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 25,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        let outcome = sub_4bc240_step(&mut input);
        assert_eq!(outcome.word200, -1);
        assert_eq!(outcome.flags8, 0x10);
        assert_eq!(outcome.adjusted, None);

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: -1,
            mode_4b9110: 5,
            flags8: 0,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 25,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        let outcome = sub_4bc240_step(&mut input);
        assert_eq!(outcome.word200, 5);
        assert_eq!(outcome.flags8, 0x20);
        assert_eq!(outcome.adjusted, Some((35, 1)));

        for (word200, expected) in [(3, (5, 0)), (4, (35, 0)), (6, (5, 1)), (7, (5, -1))] {
            let mut input = Sub4bc240Inputs {
                alive_4ec810: true,
                word200,
                mode_4b9110: 0,
                flags8: 0,
                hi198: 4,
                hi92: 0,
                limit_table: 10,
                threshold_821b30: 25,
                v12: 20,
                v13: 30,
                v14: 40,
                v15: 50,
            };
            assert_eq!(sub_4bc240_step(&mut input).adjusted, Some(expected));
        }

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: 3,
            mode_4b9110: 0,
            flags8: 0,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 15,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        assert_eq!(sub_4bc240_step(&mut input).adjusted, Some((0, 0)));

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: 3,
            mode_4b9110: 0,
            flags8: 0,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 35,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 40,
        };
        assert_eq!(sub_4bc240_step(&mut input).adjusted, None);

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: 4,
            mode_4b9110: 0,
            flags8: 0,
            hi198: 2,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 25,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        assert_eq!(sub_4bc240_step(&mut input).adjusted, None);

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: 10,
            mode_4b9110: 0,
            flags8: 0,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 25,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        assert_eq!(sub_4bc240_step(&mut input).adjusted, None);

        let mut input = Sub4bc240Inputs {
            alive_4ec810: true,
            word200: -1,
            mode_4b9110: 2,
            flags8: 0,
            hi198: 4,
            hi92: 0,
            limit_table: 10,
            threshold_821b30: 25,
            v12: 20,
            v13: 30,
            v14: 40,
            v15: 50,
        };
        let outcome = sub_4bc240_step(&mut input);
        assert_eq!(outcome.word200, -1);
        assert_eq!(outcome.adjusted, None);
    }

    #[test]
    fn sub_4920f0_prepare_updates_menu_flags_using_pairfinal_paths() {
        let mut w26 = 0;
        let mut w28 = 0;
        let mut items = Sub4920f0Items {
            racenow: Some(0x80),
            credits: Some(0x10),
            commpan: Some(0x02),
        };
        let result = sub_4920f0_prepare(&mut w26, &mut w28, &mut items, 0, 0, Some(77));
        assert_eq!((w26, w28, result), (100, 100, 77));
        assert_eq!(items.racenow, Some(0));
        assert_eq!(items.credits, Some(0x10));
        assert_eq!(items.commpan, Some(0x83));

        let mut w26 = 0;
        let mut w28 = 0;
        let mut items = Sub4920f0Items {
            racenow: Some(0x80),
            credits: Some(0x10),
            commpan: Some(0x02),
        };
        let result = sub_4920f0_prepare(&mut w26, &mut w28, &mut items, 2, 4, None);
        assert_eq!((w26, w28, result), (100, 100, 0));
        assert_eq!(items.racenow, Some(0x81));
        assert_eq!(items.credits, Some(0x11));
        assert_eq!(items.commpan, Some(0x02));

        let mut w26 = 0;
        let mut w28 = 0;
        let mut items = Sub4920f0Items {
            racenow: None,
            credits: None,
            commpan: Some(0x02),
        };
        let _ = sub_4920f0_prepare(&mut w26, &mut w28, &mut items, 1, 4, None);
        assert_eq!(items.racenow, None);
        assert_eq!(items.credits, None);
        assert_eq!(items.commpan, Some(0x83));
    }

    #[test]
    fn sub_4a6bc0_selects_source_and_packs_argb_word() {
        assert_eq!(sub_4a6bc0_select(false, false, false), None);
        assert_eq!(
            sub_4a6bc0_select(true, true, false),
            Some(Sub4a6bc0Source {
                global: "dword_7C4B94",
                flag: 1
            })
        );
        assert_eq!(
            sub_4a6bc0_select(true, false, true),
            Some(Sub4a6bc0Source {
                global: "dword_68BFD4",
                flag: 0
            })
        );
        assert_eq!(
            sub_4a6bc0_select(true, false, false),
            Some(Sub4a6bc0Source {
                global: "dword_7C4B40",
                flag: 0
            })
        );
        assert_eq!(sub_4a6bc0_pack_color(0x12, 0x34, 0x56), 0xff12_3456);
        assert_eq!(sub_4a6bc0_pack_color(0, 0, 0), 0xff00_0000);
        assert_eq!(sub_4a6bc0_pack_color(0xab, 0xcd, 0xef), 0xffab_cdef);
    }

    #[test]
    fn sub_4bae50_sets_slot_and_layout_words_from_metrics() {
        let metrics = |a3: i32, which: i32| match (a3, which) {
            (0, 3) => (100, 30, 20),
            (0, 4) => (200, 200, 60),
            (1, 5) => (50, 70, 10),
            (1, 6) => (60, 0, 20),
            (2, 2) => (10, 40, 30),
            other => panic!("unexpected metric request {other:?}"),
        };

        let mut fields = Sub4bae50Fields {
            w168: 10,
            w176: 20,
            w184: 30,
            w192: 40,
            w160: 50,
            ..Sub4bae50Fields::default()
        };
        let scaled = Cell::new(0.0f32);
        let result = sub_4bae50_set(
            &mut fields,
            0.3,
            1.5,
            0,
            123,
            false,
            |speed, value| {
                assert_eq!(speed, 0.3);
                scaled.set(value);
                value * 2.0
            },
            metrics,
            || panic!("no callback"),
        );
        assert_eq!(result, 123);
        assert_eq!(scaled.get(), 1.0);
        assert_eq!(fields.slots[0], 2.0);
        assert_eq!(fields.w166, 105);
        assert_eq!(fields.w174, 330);
        assert_eq!(fields.w158, 0);
        assert_eq!(fields.w182, 0);

        let mut fields = Sub4bae50Fields {
            w184: 30,
            w192: 40,
            ..Sub4bae50Fields::default()
        };
        let result = sub_4bae50_set(
            &mut fields,
            0.3,
            1.0,
            1,
            123,
            false,
            |_, value| value * 2.0,
            metrics,
            || panic!("no callback"),
        );
        assert_eq!(result, 123);
        assert_eq!(fields.slots[1], 2.0);
        assert_eq!(fields.w182, 95);
        assert_eq!(fields.w190, 20);

        let mut fields = Sub4bae50Fields {
            w160: 50,
            ..Sub4bae50Fields::default()
        };
        let result = sub_4bae50_set(
            &mut fields,
            0.3,
            1.0,
            2,
            123,
            true,
            |_, value| value * 2.0,
            metrics,
            || 99,
        );
        assert_eq!(result, 99);
        assert_eq!(fields.slots[2], 2.0);
        assert_eq!(fields.w158, -5);

        let mut fields = Sub4bae50Fields::default();
        let scaled = Cell::new(1.0f32);
        let result = sub_4bae50_set(
            &mut fields,
            0.3,
            -0.5,
            0,
            5,
            false,
            |_, value| {
                scaled.set(value);
                value
            },
            |_, _| (0, 0, 0),
            || 0,
        );
        assert_eq!(result, 5);
        assert_eq!(scaled.get(), 0.0);
        assert_eq!(fields.slots[0], 0.0);
    }

    #[test]
    fn sub_4c2440_index_and_flag_post_processing() {
        assert_eq!(sub_4c2440_index(5, 8), 4);
        assert_eq!(sub_4c2440_index(5, 9), 2);
        assert_eq!(sub_4c2440_index(3, 0), 3);
        assert_eq!(sub_4c2440_index(3, 1), 1);
        assert_eq!(sub_4c2440_index(-1, 0), 4);
        assert_eq!(sub_4c2440_index(-1, 1), 2);
        assert_eq!(sub_4c2440_index(4, 0), 4);
        assert_eq!(sub_4c2440_index(0, 1), 0);

        assert_eq!(
            sub_4c2440_apply_flags(8, false, 100, 200),
            Sub4c2440Flags {
                dword_7c3d48: 0,
                dword_7c3d4c: 0,
                dword_7c3d64: 1,
                dword_7c3d34: 200
            }
        );
        assert_eq!(
            sub_4c2440_apply_flags(8, true, 100, 200),
            Sub4c2440Flags {
                dword_7c3d48: 1,
                dword_7c3d4c: 100,
                dword_7c3d64: 1,
                dword_7c3d34: 200
            }
        );
        assert_eq!(
            sub_4c2440_apply_flags(9, true, 100, 200),
            Sub4c2440Flags {
                dword_7c3d48: 1,
                dword_7c3d4c: 0,
                dword_7c3d64: 0,
                dword_7c3d34: 0
            }
        );
        assert_eq!(
            sub_4c2440_apply_flags(9, false, 100, 200),
            Sub4c2440Flags {
                dword_7c3d48: 0,
                dword_7c3d4c: 0,
                dword_7c3d64: 0,
                dword_7c3d34: 0
            }
        );
    }

    #[test]
    fn sub_481a00_geometry_and_setup_match_decompiled_bounds() {
        let first = [10.0, 20.0, 30.0, 40.0];
        let second = [5.0, 2.0, 25.0, 12.0];
        let geo = sub_481a00_geometry(first, second, true);
        assert_eq!(geo.v27, 20.0);
        assert_eq!(geo.v30, 25.0);
        assert_eq!(geo.center_i, 30);
        assert_eq!(geo.bounds, [7.5, 20.0, 40.0, 32.5]);

        let geo = sub_481a00_geometry(first, second, false);
        assert_eq!(geo.v27, 20.0);
        assert_eq!(geo.v30, 20.0);
        assert_eq!(geo.center_i, 40);
        assert_eq!(geo.bounds, [10.0, 20.0, 40.0, 30.0]);

        assert_eq!(sub_481a00_clamp_index(-3, 8), 0);
        assert_eq!(sub_481a00_clamp_index(12, 8), 7);
        assert_eq!(sub_481a00_clamp_index(7, 8), 7);
        assert_eq!(sub_481a00_clamp_index(0, 8), 0);
        assert_eq!(sub_481a00_clamp_index(5, 8), 5);

        let mut state = Sub481a00State::default();
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_481a00_setup(
            &mut state,
            11,
            22,
            0x100,
            8,
            33,
            12,
            1,
            0,
            |pointer| {
                assert_eq!(pointer, 0x100);
                log.borrow_mut().push("4800e0".into());
            },
            || log.borrow_mut().push("4902f0".into()),
            |base, arg2, arg3| {
                if base == 11 {
                    assert_eq!((arg2, arg3), (0, 0));
                    log.borrow_mut().push("480550:first".into());
                    [10.0, 20.0, 30.0, 40.0]
                } else {
                    assert_eq!((base, arg2, arg3), (8, 0, 0));
                    log.borrow_mut().push("480550:second".into());
                    [5.0, 2.0, 25.0, 12.0]
                }
            },
            |_, _| panic!("480700 must not run when a7 != 0"),
            |base, flag, bounds, a7| {
                assert_eq!((base, flag, a7), (8, 0x100, 1));
                assert_eq!(bounds, [7.5, 20.0, 40.0, 32.5]);
                log.borrow_mut().push("480890".into());
            },
            |index| {
                assert_eq!(index, 7);
                (1234, 55)
            },
        );
        assert_eq!(result, 1234);
        assert_eq!(
            *log.borrow(),
            [
                "4800e0",
                "4902f0",
                "480550:first",
                "480550:second",
                "480890"
            ]
        );
        assert_eq!(state.dword_726cf8, 33);
        assert_eq!(state.dword_726e5c, 0);
        assert_eq!(state.dword_726bf4, 0);
        assert_eq!(state.dword_726c20, 11);
        assert_eq!(state.dword_726c24, 22);
        assert_eq!(state.dword_726c14, 1);
        assert_eq!(state.byte_726c10, 1);
        assert_eq!(state.dword_726cf0, 8);
        assert_eq!(state.dword_726cf4, 0x100);
        assert_eq!(state.dword_5b7614, 7);
        assert_eq!(state.dword_726cfc, 30);
        assert_eq!(state.flt_726c50, 7.5);
        assert_eq!(state.flt_726c54, 20.0);
        assert_eq!(state.flt_726c5c, 40.0);
        assert_eq!(state.flt_726c58, 32.5);
        assert_eq!(state.dword_726c18, 55);

        let mut state = Sub481a00State::default();
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_481a00_setup(
            &mut state,
            11,
            22,
            0x100,
            8,
            33,
            -2,
            0,
            77,
            |_| {},
            || {},
            |base, arg2, arg3| {
                assert_eq!((base, arg2, arg3), (11, 0, 1));
                log.borrow_mut().push("480550".into());
                [10.0, 20.0, 30.0, 40.0]
            },
            |base, flag| {
                assert_eq!((base, flag), (8, 0x100));
                log.borrow_mut().push("480700".into());
                [5.0, 2.0, 25.0, 12.0]
            },
            |base, flag, bounds, a7| {
                assert_eq!((base, flag, a7), (8, 0x100, 0));
                assert_eq!(bounds, [10.0, 20.0, 40.0, 30.0]);
                log.borrow_mut().push("480890".into());
            },
            |index| {
                assert_eq!(index, 0);
                (999, 88)
            },
        );
        assert_eq!(result, 77);
        assert_eq!(state.dword_726c18, 77);
        assert_eq!(state.dword_5b7614, 0);
        assert_eq!(state.dword_726cfc, 40);
        assert_eq!(*log.borrow(), ["480550", "480700", "480890"]);
        assert_eq!(state.flt_726c50, 10.0);
        assert_eq!(state.flt_726c54, 20.0);
        assert_eq!(state.flt_726c5c, 40.0);
        assert_eq!(state.flt_726c58, 30.0);
    }

    #[test]
    fn sub_481530_layout_stars_and_blink_use_decompiled_constants() {
        let layout = sub_481530_layout([10.0, 20.0, 30.0, 40.0], 100, 20, 10);
        assert_eq!(layout.center_y, -60);
        assert_eq!(layout.v31, 60);
        assert_eq!(layout.center_x, -20);
        assert_eq!(layout.x_minus_3, -23);
        assert!(layout.overflow);
        assert_eq!(layout.v30, 25);
        assert_eq!(layout.overflow_x_minus, -17);

        let layout = sub_481530_layout([10.0, 20.0, 30.0, 40.0], 100, 5, 10);
        assert!(!layout.overflow);
        assert_eq!(layout.v30, 0);
        assert_eq!(layout.overflow_x_minus, -23);

        let mut text = b"Save01\0".to_vec();
        let original = sub_481530_mask_stars(&mut text, true);
        assert_eq!(original, b"Save01\0");
        assert_eq!(text, b"******\0");
        let original = sub_481530_mask_stars(&mut text, false);
        assert_eq!(original, b"******\0");
        assert_eq!(text, b"******\0");

        let mut counter = 0;
        assert_eq!(sub_481530_blink(&mut counter), (false, 0));
        assert_eq!(counter, 1);
        counter = 11;
        assert_eq!(sub_481530_blink(&mut counter), (false, 0));
        assert_eq!(counter, 12);
        assert_eq!(sub_481530_blink(&mut counter), (true, 0));
        assert_eq!(counter, 13);
        counter = 24;
        assert_eq!(sub_481530_blink(&mut counter), (false, 1));
        assert_eq!(counter, 0);
    }

    fn env_4ba4b0(mode: i32, tick: i32) -> Sub4ba4b0Env {
        Sub4ba4b0Env {
            mode_4b9110: mode,
            tick,
            threshold_821b30: 100,
            ge_91d0: 150,
            le_9170: 50,
            r_9260: 88,
            r_9290: 0,
        }
    }

    fn state_4ba4b0() -> Sub4ba4b0State {
        Sub4ba4b0State {
            alive: true,
            word200: 0,
            byte202: 3,
            saved_tick: 100,
            flags8: 0x10,
            speed: 0.25,
            fallback: 0.5,
            value: 0.5,
        }
    }

    #[test]
    fn sub_4ba4b0_step_handles_dead_timer_and_auto_repeat() {
        let mut state = state_4ba4b0();
        state.alive = false;
        state.word200 = 4;
        state.flags8 = 0x30;
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |_| panic!("set_9450"),
            |_| panic!("set_9390"),
        );
        assert_eq!(result, 0xabc);
        assert_eq!(state.flags8, 0x10);
        assert_eq!(state.word200, 0);
        assert_eq!(state.byte202, -1);

        let mut state = state_4ba4b0();
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |value| log.borrow_mut().push(format!("9450:{value}")),
            |value| log.borrow_mut().push(format!("9390:{value}")),
        );
        assert_eq!(result, 132);
        assert_eq!(state.value, 0.25);
        assert_eq!(state.saved_tick, 132);
        assert_eq!(state.word200, 0);
        assert_eq!(state.flags8, 0x10);
        assert_eq!(*log.borrow(), ["9390:0.25"]);

        let mut state = state_4ba4b0();
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 131),
            0xabc,
            |value| log.borrow_mut().push(format!("9450:{value}")),
            |value| log.borrow_mut().push(format!("9390:{value}")),
        );
        assert_eq!(result, 31);
        assert_eq!(state.value, 0.5);
        assert_eq!(state.saved_tick, 100);
        assert!(log.borrow().is_empty());

        let mut state = state_4ba4b0();
        state.byte202 = 4;
        state.value = 0.9;
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(4, 132),
            0xabc,
            |_| {},
            |value| log.borrow_mut().push(format!("9390:{value}")),
        );
        assert_eq!(result, 132);
        assert_eq!(state.value, 1.0);
        assert_eq!(state.saved_tick, 132);
        assert_eq!(*log.borrow(), ["9390:1"]);

        let mut state = state_4ba4b0();
        state.byte202 = 3;
        state.saved_tick = 100;
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(5, 132),
            0xabc,
            |_| panic!("set_9450"),
            |_| panic!("set_9390"),
        );
        assert_eq!(result, 0xabc);
        assert_eq!(state.byte202, -1);
        assert_eq!(state.value, 0.5);
        assert_eq!(state.saved_tick, 100);

        let mut state = state_4ba4b0();
        state.byte202 = 0;
        state.saved_tick = 50;
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |_| panic!("set_9450"),
            |_| panic!("set_9390"),
        );
        assert_eq!(result, 0);
        assert_eq!(state.byte202, 3);
        assert_eq!(state.saved_tick, 132);
        assert_eq!(state.flags8, 0x30);
        assert_eq!(state.value, 0.5);
    }

    #[test]
    fn sub_4ba4b0_step_handles_mode_two_override_and_clamps() {
        let mut state = state_4ba4b0();
        state.byte202 = -1;
        state.flags8 = 0;
        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(2, 132),
            0xabc,
            |value| log.borrow_mut().push(format!("9450:{value}")),
            |_| panic!("set_9390"),
        );
        assert_eq!(result, 0xabc);
        assert_eq!(state.word200, 1);
        assert_eq!(state.flags8, 0x20);
        assert_eq!(state.byte202, -1);
        assert_eq!(*log.borrow(), ["9450:50"]);

        let mut state = state_4ba4b0();
        state.byte202 = -1;
        state.flags8 = 0;
        let mut env = env_4ba4b0(2, 132);
        env.r_9290 = 50;
        let log = RefCell::new(Vec::<String>::new());
        sub_4ba4b0_step(
            &mut state,
            &env,
            0xabc,
            |value| log.borrow_mut().push(format!("9450:{value}")),
            |_| panic!("set_9390"),
        );
        assert_eq!(state.word200, 1);
        assert!(log.borrow().is_empty());

        let mut state = state_4ba4b0();
        state.byte202 = -1;
        let mut env = env_4ba4b0(2, 132);
        env.ge_91d0 = 50;
        let seen = Cell::new(0);
        sub_4ba4b0_step(
            &mut state,
            &env,
            0xabc,
            |value| seen.set(value),
            |_| panic!("set_9390"),
        );
        assert_eq!(seen.get(), 88);

        let mut state = state_4ba4b0();
        state.byte202 = -1;
        let mut env = env_4ba4b0(2, 132);
        env.le_9170 = 150;
        let log = RefCell::new(Vec::<String>::new());
        sub_4ba4b0_step(
            &mut state,
            &env,
            0xabc,
            |value| log.borrow_mut().push(format!("9450:{value}")),
            |_| panic!("set_9390"),
        );
        assert_eq!(state.word200, 1);
        assert!(log.borrow().is_empty());

        let mut state = state_4ba4b0();
        state.speed = 0.0;
        state.value = 0.75;
        let result = sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |_| panic!("set_9450"),
            |_| {},
        );
        assert_eq!(result, 132);
        assert_eq!(state.value, 0.25);

        let mut state = state_4ba4b0();
        state.speed = 2.0;
        state.value = 0.75;
        sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |_| panic!("set_9450"),
            |_| {},
        );
        assert_eq!(state.value, 0.25);

        let mut state = state_4ba4b0();
        state.value = 0.1;
        let seen = Cell::new(-1.0f32);
        sub_4ba4b0_step(
            &mut state,
            &env_4ba4b0(3, 132),
            0xabc,
            |_| panic!("set_9450"),
            |value| seen.set(value),
        );
        assert_eq!(state.value, 0.0);
        assert_eq!(seen.get(), 0.0);
    }

    fn field_for_4a8160(text: &str, len: usize) -> Vec<u8> {
        let mut buf = vec![0u8; len];
        buf[..text.len()].copy_from_slice(text.as_bytes());
        buf
    }

    #[test]
    fn sub_4a8160_editor_handles_digits_dot_minus_and_cursor_keys() {
        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = -5;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0xffff, false),
            (0, b"12".to_vec())
        );
        assert_eq!(cursor, 0);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 99;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0xffff, false),
            (0, b"12".to_vec())
        );
        assert_eq!(cursor, 4);

        let mut buf = field_for_4a8160("  12", 6);
        let mut cursor = 0;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0xffff, false),
            (0, b"12".to_vec())
        );

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'3'), false),
            (2, b"123".to_vec())
        );
        assert_eq!(cursor, 3);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 4;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'3'), false),
            (2, b"12  3".to_vec())
        );
        assert_eq!(cursor, 4);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'.'), false),
            (2, b"12.".to_vec())
        );
        assert_eq!(cursor, 3);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'.'), true),
            (0, b"12".to_vec())
        );

        let mut buf = field_for_4a8160("1.2", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'.'), false),
            (0, b"1.2".to_vec())
        );

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 0;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'-'), false),
            (2, b"-2".to_vec())
        );
        assert_eq!(cursor, 1);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, u16::from(b'-'), false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 2);

        let mut buf = field_for_4a8160("123", 6);
        let mut cursor = 3;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 8, false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 2);

        let mut buf = field_for_4a8160("123", 6);
        let mut cursor = 0;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 8, false),
            (0, b"123".to_vec())
        );
        assert_eq!(cursor, 0);

        let mut buf = field_for_4a8160("123", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x5300, false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 2);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 2;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x4b00, false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 1);
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x4d00, false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 2);
        cursor = 4;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x4d00, false),
            (2, b"12".to_vec())
        );
        assert_eq!(cursor, 4);

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 1;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x41, false),
            (0, b"12".to_vec())
        );
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x3a, false),
            (0, b"12".to_vec())
        );

        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 0;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x39, false),
            (2, b"92".to_vec())
        );
        let mut buf = field_for_4a8160("12", 6);
        let mut cursor = 0;
        assert_eq!(
            sub_4a8160_edit(&mut buf, &mut cursor, 0x30, false),
            (2, b"02".to_vec())
        );
    }

    #[test]
    fn sub_4a1bb0_layout_positions_and_colours_match_decompiled_constants() {
        let rows = sub_4a1bb0_layout(0, 10, false, false);
        assert_eq!(rows.header_y, 10);
        assert_eq!(rows.main_rows, [25, 40, 55, 70, 85, 100, 115]);
        assert_eq!(rows.footer_y, None);
        assert!(rows.extra_rows.is_empty());
        assert_eq!(rows.header_color, -13_305_387);
        assert_eq!(rows.row_color, -1);

        let rows = sub_4a1bb0_layout(1, 20, false, true);
        assert_eq!(rows.header_y, 20);
        assert_eq!(rows.main_rows, [35, 50, 65]);
        assert_eq!(rows.footer_y, Some(95));
        assert_eq!(rows.extra_rows, [110, 125]);
        assert_eq!(rows.header_color, -16_758_122);
        assert_eq!(rows.row_color, -16_758_122);

        let rows = sub_4a1bb0_layout(2, 0, false, false);
        assert_eq!(rows.main_rows, [15, 30, 45, 60, 75, 90, 105]);
        assert!(rows.extra_rows.is_empty());
        assert_eq!(rows.footer_y, None);
        assert_eq!(rows.header_color, -13_305_387);
        assert_eq!(rows.row_color, -1);

        let rows = sub_4a1bb0_layout(2, 0, true, false);
        assert_eq!(rows.main_rows, [15, 30, 45, 60, 75, 90, 105]);
        assert_eq!(rows.extra_rows, [120]);

        let rows = sub_4a1bb0_layout(3, 100, true, false);
        assert_eq!(rows.header_y, 100);
        assert!(rows.main_rows.is_empty());
        assert!(rows.extra_rows.is_empty());
    }

    #[test]
    fn sub_4980c0_clears_resource_arrays_in_priority_order() {
        let mut state = Sub4980c0State::default();
        state.d378[0] = 5;
        state.d370[0] = 6;
        state.d378[1] = 7;
        state.d370[1] = 8;
        let log = RefCell::new(Vec::<(usize, i32)>::new());
        let result = sub_4980c0_clear(&mut state, 0, 1, |index, value| {
            log.borrow_mut().push((index, value));
        });
        assert_eq!(result, 0);
        assert_eq!((state.d378[0], state.d370[0]), (0, 0));
        assert_eq!((state.d378[1], state.d370[1]), (7, 8));
        assert_eq!(*log.borrow(), [(0, 0)]);

        let result = sub_4980c0_clear(&mut state, 0, 1, |index, value| {
            log.borrow_mut().push((index, value));
        });
        assert_eq!(result, 1);
        assert_eq!((state.d378[1], state.d370[1]), (0, 0));
        assert_eq!(*log.borrow(), [(0, 0), (1, 0)]);

        let result = sub_4980c0_clear(&mut state, 0, 0, |_, _| panic!("empty state"));
        assert_eq!(result, 1);

        let mut state = Sub4980c0State::default();
        state.d3c0[0] = 9;
        let log = RefCell::new(Vec::<(usize, i32)>::new());
        assert_eq!(
            sub_4980c0_clear(&mut state, 1, 0, |index, value| log
                .borrow_mut()
                .push((index, value))),
            0
        );
        assert_eq!(state.d3c0[0], 0);
        assert_eq!(*log.borrow(), [(0, 0)]);

        let mut state = Sub4980c0State::default();
        state.d3a8[0] = 1;
        state.d3b0[0] = 2;
        assert_eq!(sub_4980c0_clear(&mut state, 2, 0, |_, _| {}), 0);
        assert_eq!((state.d3a8[0], state.d3b0[0]), (0, 2));
        assert_eq!(sub_4980c0_clear(&mut state, 2, 0, |_, _| {}), 0);
        assert_eq!((state.d3a8[0], state.d3b0[0]), (0, 0));

        let mut state = Sub4980c0State::default();
        state.d3b8[0] = 3;
        assert_eq!(sub_4980c0_clear(&mut state, 2, 0, |_, _| {}), 0);
        assert_eq!(state.d3b8[0], 0);

        let mut state = Sub4980c0State::default();
        state.d388[0] = 77;
        let log = RefCell::new(Vec::<(usize, i32)>::new());
        assert_eq!(
            sub_4980c0_clear(&mut state, 3, 0, |index, value| log
                .borrow_mut()
                .push((index, value))),
            0
        );
        assert_eq!(state.d388[0], 0);
        assert_eq!(*log.borrow(), [(0, 77)]);

        let mut state = Sub4980c0State::default();
        state.d3c8[0] = 1;
        state.d3d0[0] = 2;
        assert_eq!(sub_4980c0_clear(&mut state, 4, 0, |_, _| {}), 0);
        assert_eq!((state.d3c8[0], state.d3d0[0]), (0, 2));
        assert_eq!(sub_4980c0_clear(&mut state, 4, 0, |_, _| {}), 0);
        assert_eq!((state.d3c8[0], state.d3d0[0]), (0, 0));

        let mut state = Sub4980c0State::default();
        assert_eq!(sub_4980c0_clear(&mut state, 9, 0, |_, _| {}), 1);
    }

    #[test]
    fn sub_4e6f80_colour_and_clip_flags_match_pairfinal_bounds() {
        assert_eq!(sub_4e6f80_color(12, 24, false), Some(0xffe2_e2ff));
        assert_eq!(sub_4e6f80_color(1, 24, false), Some(0x15e2_e2ff));
        assert_eq!(sub_4e6f80_color(13, 24, false), Some(0xffe2_e2ff));
        assert_eq!(sub_4e6f80_color(0, 24, false), None);
        assert_eq!(sub_4e6f80_color(12, 24, true), Some(0));

        assert_eq!(sub_4e6f80_clip_flags(0.5, 0, 120), 0);
        assert_eq!(sub_4e6f80_clip_flags(0.5, -1, 120), 1);
        assert_eq!(sub_4e6f80_clip_flags(0.5, 3841, 120), 2);
        assert_eq!(sub_4e6f80_clip_flags(0.5, 0, 119), 8);
        assert_eq!(sub_4e6f80_clip_flags(0.5, 0, 2041), 4);
        assert_eq!(sub_4e6f80_clip_flags(0.5, 3841, 2041), 6);
        assert_eq!(sub_4e6f80_clip_flags(0.5, -1, 119), 9);
        assert_eq!(sub_4e6f80_clip_flags(0.5, 3841, 119), 10);
        assert_eq!(sub_4e6f80_clip_flags(1.0, 0, 120), 16);
        assert_eq!(sub_4e6f80_clip_flags(-0.1, 0, 120), 16);
        assert_eq!(sub_4e6f80_clip_flags(0.0, 0, 120), 0);
        assert_eq!(sub_4e6f80_clip_flags(0.999, 3840, 2040), 0);
    }

    #[test]
    fn sub_4950d0_sub_4a5a30_and_sub_4e04d0_call_order() {
        let mut globals = [0i32; 4];
        let seen = Cell::new(0i32);
        let result = sub_4950d0(
            0x11,
            0x22,
            0x33,
            0x44,
            &mut globals,
            |value| value * 2,
            |args| {
                assert_eq!(args, &SUB_481A00_ARGS_4950D0);
                assert_eq!(args.a1, 1);
                assert_eq!((args.a4, args.a5, args.a6, args.a7), (2, 0, 1, 0));
                assert_eq!(args.callback, 0x0049_5040);
                seen.set(7);
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(seen.get(), 7);
        assert_eq!(globals, [0x22, 0x22, 0x66, 0x88]);

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4a5a30(
            2,
            5,
            7,
            11,
            13,
            17,
            |a3| {
                assert_eq!(a3, 7);
                log.borrow_mut().push("copy_local".into());
            },
            |a1, a4, a3| {
                assert_eq!((a1, a4, a3), (2, 11, 7));
                log.borrow_mut().push("4a5700".into());
            },
            |a1, a2, a6, a5| {
                assert_eq!((a1, a2, a6, a5), (2, 5, 17, 13));
                log.borrow_mut().push("4a5850".into());
                0x66
            },
            |unknown, word_index| {
                assert_eq!(unknown, 0);
                assert_eq!(word_index, 32);
                log.borrow_mut().push("copy_table".into());
            },
        );
        assert_eq!(result, 0x66);
        assert_eq!(
            *log.borrow(),
            ["copy_local", "4a5700", "4a5850", "copy_table"]
        );

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e04d0(
            1,
            0x1234,
            3,
            0,
            |a3, a4| {
                assert_eq!((a3, a4), (3, 0));
                log.borrow_mut().push("4e1340".into());
            },
            |a2| {
                assert_eq!(a2, 0x1234);
                log.borrow_mut().push("copy".into());
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(*log.borrow(), ["4e1340", "copy"]);

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_4e04d0(
            0,
            0x1234,
            3,
            9,
            |_, _| log.borrow_mut().push("4e1340".into()),
            |a2| {
                assert_eq!(a2, 0x1234);
                log.borrow_mut().push("copy".into());
                0x88
            },
        );
        assert_eq!(result, 0x88);
        assert_eq!(*log.borrow(), ["4e1340", "copy"]);
    }

    #[test]
    fn sub_489460_teardown_loop_and_spawn_and_sub_49cd70_table_choice() {
        let mut items = [10, 20];
        let mut next = 0usize;
        let log = RefCell::new(Vec::<String>::new());
        let mut field136 = 41;
        let result = sub_489460(
            0x99,
            -7,
            &mut field136,
            |i| {
                assert_eq!(i as usize, next);
                if (i as usize) < items.len() {
                    next += 1;
                    Some(items[i as usize])
                } else {
                    None
                }
            },
            |node, aux| log.borrow_mut().push(format!("release:{node}:{aux}")),
            |a1, aux| log.borrow_mut().push(format!("finish:{a1}:{aux}")),
            |opcode, value| log.borrow_mut().push(format!("event:{opcode}:{value}")),
        );
        assert_eq!(result, 1);
        assert_eq!(field136, 42);
        assert_eq!(
            *log.borrow(),
            [
                "release:10:-7",
                "release:20:-7",
                "finish:153:-7",
                "event:1:153",
                "event:2:0",
                "event:1:153",
                "event:3:0",
                "event:4:153"
            ]
        );

        let mut table_7c4b30 = [0i32; 24];
        let mut table_7c4b84 = [0i32; 24];
        table_7c4b30[4] = 111;
        table_7c4b30[20] = 222;
        table_7c4b84[4] = 333;
        table_7c4b84[20] = 444;
        assert_eq!(
            sub_49cd70_select_table(0, &table_7c4b30, &table_7c4b84),
            &table_7c4b30
        );
        assert_eq!(
            sub_49cd70_select_table(5, &table_7c4b30, &table_7c4b84),
            &table_7c4b84
        );

        let log = RefCell::new(Vec::<String>::new());
        let result = sub_49cd70_begin(
            1,
            55,
            &table_7c4b30,
            &table_7c4b84,
            0x1234,
            |a2, size| {
                assert_eq!((a2, size), (55, 328));
                log.borrow_mut().push("547c8c".into());
            },
            |value| {
                assert_eq!(value, 333);
                log.borrow_mut().push("472920".into());
            },
            |a, b, c, d, e| {
                assert_eq!((a, b, c, d, e), (444, 0x1234, 0x72b448, 0x72b450, 0x72b44c));
                log.borrow_mut().push("450b50".into());
            },
            || log.borrow_mut().push("copy1".into()),
            || log.borrow_mut().push("copy2".into()),
            || {
                log.borrow_mut().push("tail".into());
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(
            *log.borrow(),
            ["547c8c", "472920", "450b50", "copy1", "copy2", "tail"]
        );
    }
}
