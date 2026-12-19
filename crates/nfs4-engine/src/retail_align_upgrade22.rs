//! Complete retail models for the partial ledger rows below `0x004D0000`
//! upgraded in `build/recon/ledger_upgrades/p2-upgrade22.md`.
//!
//! Each model was re-derived from the Hex-Rays body in
//! `re/decompiled/all/*.c` and the actual x86 instruction stream in the
//! retail database.  The decompiler lost register-only arguments in several
//! rows; the helpers below take those values explicitly and record every
//! observable call, result and global side effect.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00413F20 - mode selector for sub_413550
// ---------------------------------------------------------------------------

/// `sub_413F20` @ `0x00413F20`.
///
/// `dword_5CCE24 == 0` selects mode 3 and `== 1` selects mode 4.  Both call
/// `sub_413550(EAX=0, EDX=0, ECX=a1, EBX=mode)`.  For any other value the
/// original falls through with `EBX` loaded from the still-uninitialised
/// `[ebp-4]` slot; `other_mode` models that stack residue explicitly.
pub fn sub_413f20_upgrade(
    mode: u32,
    a1: u32,
    other_mode: u32,
    mut call_413550: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let chosen = match mode {
        0 => 3,
        1 => 4,
        _ => other_mode,
    };
    call_413550(0, 0, a1, chosen)
}

// ---------------------------------------------------------------------------
// 0x00419530 - racer reset
// ---------------------------------------------------------------------------

/// Fields and byte blocks touched by `sub_419530`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub419530State {
    pub field_5b8: u32,
    pub block_5bc: [u8; 0xC8],
    pub field_684: u32,
    pub block_688: [u8; 0x34],
    pub block_6bc: [u8; 0xBC],
    pub block_778: [u8; 0x8C],
    pub field_2b0: u32,
    pub field_808: u32,
    pub field_804: u32,
    pub field_80c: u32,
    pub field_810: u32,
    pub field_814: u32,
    pub field_820: u32,
    pub field_824: u32,
    pub field_81c: u32,
    pub field_818: u32,
    pub field_214: u32,
    pub field_828: u32,
    pub field_5b0: u32,
    pub field_5b4: u32,
    pub field_834: u32,
    pub field_830: u32,
    pub f_5a8: u8,
    pub f_5a9: u8,
    pub field_5ac: u32,
    pub flags_1f8: u8,
    pub owner_474: u32,
    /// Cached `*(float *)(*(u32 *)(a1+0x474) + 0x180)`.
    pub owner_float_180: f32,
    pub field_6e4: f32,
    pub field_5f4: u32,
    pub field_66c: u32,
    pub field_6ec: u32,
    pub field_764: u32,
}

impl Default for Sub419530State {
    fn default() -> Self {
        Self {
            field_5b8: 0,
            block_5bc: [0; 0xC8],
            field_684: 0,
            block_688: [0; 0x34],
            block_6bc: [0; 0xBC],
            block_778: [0; 0x8C],
            field_2b0: 0,
            field_808: 0,
            field_804: 0,
            field_80c: 0,
            field_810: 0,
            field_814: 0,
            field_820: 0,
            field_824: 0,
            field_81c: 0,
            field_818: 0,
            field_214: 0,
            field_828: 0,
            field_5b0: 0,
            field_5b4: 0,
            field_834: 0,
            field_830: 0,
            f_5a8: 0,
            f_5a9: 0,
            field_5ac: 0,
            flags_1f8: 0,
            owner_474: 0,
            owner_float_180: 0.0,
            field_6e4: 0.0,
            field_5f4: 0,
            field_66c: 0,
            field_6ec: 0,
            field_764: 0,
        }
    }
}

/// `sub_419530` @ `0x00419530`.
///
/// Clears `+0x5b8`, four blocks (`+0x5bc` 0xC8, `+0x688` 0x34, `+0x6bc`
/// 0xBC, `+0x778` 0x8C), the named scalar dwords, writes `0x3F800000` to
/// `+0x81c`, applies the `+0x1f8` bit rules to `+0x5a8`/`+0x1f8`/`+0x6e4`,
/// then applies the `dword_7C4CFC`/`dword_7C4CF8` race-mode rules to `+0x5f4`
/// and returns `a1` unless the second global is set, in which case it returns
/// 1 or 2.
pub fn sub_419530_upgrade(
    a1: u32,
    state: &mut Sub419530State,
    flag_7c4cfc: bool,
    flag_7c4cf8: bool,
) -> u32 {
    state.field_5b8 = 0;
    state.block_5bc = [0; 0xC8];
    state.field_684 = 0;
    state.block_688 = [0; 0x34];
    state.block_6bc = [0; 0xBC];
    state.block_778 = [0; 0x8C];
    state.field_2b0 = 0;
    state.field_808 = 0;
    state.field_804 = 0;
    state.field_80c = 0;
    state.field_810 = 0;
    state.field_814 = 0;
    state.field_820 = 0;
    state.field_824 = 0;
    state.field_81c = 0x3F80_0000;
    state.field_818 = 0;
    state.field_214 = 0;
    state.field_828 = 0;
    state.field_5b0 = 0;
    state.field_5b4 = 0;
    state.field_834 = 0;
    state.field_830 = 0;
    state.f_5a8 = 0;
    state.f_5a9 = 0;
    state.field_5ac = 0;

    let flags = state.flags_1f8;
    if flags & 0x10 != 0 {
        state.f_5a8 |= 2;
    }
    if flags & 0x20 != 0 && flags & 0x04 == 0 {
        state.f_5a8 |= 2;
    }
    if flags & 0x04 != 0 {
        state.flags_1f8 &= !2;
    }
    if flags & 0x20 != 0 {
        state.field_6e4 = state.owner_float_180;
    }

    state.field_5f4 = 0;
    state.field_66c = 0;
    state.field_6ec = 0;
    state.field_764 = 0;
    if flag_7c4cfc {
        state.field_5f4 = 1;
    }
    if flag_7c4cf8 {
        state.field_5f4 = if state.flags_1f8 & 0x04 != 0 { 2 } else { 1 };
        return state.field_5f4;
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x00403CD0 - absent-slot trigger
// ---------------------------------------------------------------------------

/// Object fields read/written by `sub_403CD0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub403cd0Object {
    pub pointer: u32,
    pub index_6c8: u32,
    pub field_f8: u32,
    pub flags_6c5: u8,
}

/// `sub_403CD0` @ `0x00403CD0`.
///
/// Looks up `dword_87F364[20 * index_6c8]`.  A zero entry triggers
/// `sub_526B10(EAX=index, EDX=field_f8, ECX=global_853b5c, EBX=mode)`, where
/// mode is `6`/`7` without `dword_7C4CF0` and `8`/`7` with it depending on
/// the low bit of `index_6c8`; then optionally `sub_42F150(EAX=16)` when the
/// object is `dword_661D08`, and `sub_409600(EAX=a1, EDX=16, EBX=a1)` with
/// the residual ECX supplied as `ecx_after_526b10`.  In every case bit 3 of
/// `flags_6c5` is set and the pointer is returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_403cd0_upgrade(
    object: &mut Sub403cd0Object,
    table_entry_zero: bool,
    global_853b5c: u32,
    flag_7c4cf0: bool,
    is_661d08: bool,
    ecx_after_526b10: u32,
    mut call_526b10: impl FnMut(u32, u32, u32, u32),
    mut call_42f150: impl FnMut(u32) -> u32,
    mut call_409600: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    if table_entry_zero {
        let odd = object.index_6c8 & 1 != 0;
        let mode = match (flag_7c4cf0, odd) {
            (false, false) => 7,
            (false, true) => 6,
            (true, false) => 7,
            (true, true) => 8,
        };
        call_526b10(object.index_6c8, object.field_f8, global_853b5c, mode);
        if is_661d08 {
            call_42f150(16);
        }
        call_409600(object.pointer, 16, ecx_after_526b10, object.pointer);
    }
    object.flags_6c5 |= 8;
    object.pointer
}

// ---------------------------------------------------------------------------
// 0x004A11D0 - connection mode/name classification
// ---------------------------------------------------------------------------

/// `sub_4A11D0` @ `0x004A11D0`.
///
/// `a1 == 3` sets the out flag and returns 2.  Any value other than 1 also
/// clears the out flag and returns 2.  For `a1 == 1` the out flag is set; a
/// peer-state query returning 1 short-circuits to 2.  Otherwise the current
/// entry name is compared case-insensitively with `Setup` and `rnetlog`,
/// writing `dword_825820` = 1, 3 or 2 respectively and returning 10 in all
/// three cases.
pub fn sub_4a11d0_upgrade(
    a1: u32,
    mut query_4819f0: impl FnMut() -> i32,
    mut get_entry_name: impl FnMut() -> String,
    global_825820: &mut u32,
) -> (u32, bool) {
    if a1 == 3 {
        return (2, true);
    }
    if a1 != 1 {
        return (2, false);
    }
    let peer = query_4819f0();
    if peer == 1 {
        return (2, true);
    }
    let name = get_entry_name();
    if name.eq_ignore_ascii_case("Setup") {
        *global_825820 = 1;
    } else if name.eq_ignore_ascii_case("rnetlog") {
        *global_825820 = 3;
    } else {
        *global_825820 = 2;
    }
    (10, true)
}

// ---------------------------------------------------------------------------
// 0x0044F370 - preference packet with System string
// ---------------------------------------------------------------------------

/// Builds the exact 140-byte packet observed at the `sub_4E4FC0` call:
/// dword 4 at offset 4, `"System\0"` at offset 8, then `second` copied into
/// offsets 19..138 with `strncpy` zero padding and the fixed NUL at 138.
/// Bytes outside those ranges (0..4, 15..19, 139) are left untouched.
pub fn sub_44f370_upgrade(
    second: &[u8],
    buffer: &mut [u8; 140],
    word_8264da: &mut u16,
    mut emit: impl FnMut(&[u8; 140]) -> u32,
) -> u32 {
    buffer[4..8].copy_from_slice(&4u32.to_le_bytes());
    buffer[8..15].copy_from_slice(b"System\0");
    let n = second.len().min(119);
    buffer[19..19 + n].copy_from_slice(&second[..n]);
    for byte in &mut buffer[19 + n..138] {
        *byte = 0;
    }
    buffer[138] = 0;
    let result = emit(buffer);
    *word_8264da = 1;
    result
}

// ---------------------------------------------------------------------------
// 0x0044F2D0 - preference packet with mode and two strings
// ---------------------------------------------------------------------------

/// `a6` -> packet mode: 0 -> 3, 1 -> 0, 2 -> 1, 3 -> 2, else 3.
pub fn sub_44f2d0_mode(a6: u32) -> u32 {
    match a6 {
        0 => 3,
        1 => 0,
        2 => 1,
        3 => 2,
        _ => 3,
    }
}

/// `sub_44F2D0` @ `0x0044F2D0`.
///
/// The 140-byte packet has mode at offset 4, `first` copied with `strncpy`
/// length 10 into offset 8 followed by a forced NUL at 18, and `second`
/// copied with length 119 into offset 19 followed by a forced NUL at 138.
/// It then calls `sub_4E4FC0(EAX=&unk_676158, EDX=&packet)`, sets
/// `word_8264DA=1`, and returns the callee EAX.
pub fn sub_44f2d0_upgrade(
    a6: u32,
    first: &[u8],
    second: &[u8],
    buffer: &mut [u8; 140],
    word_8264da: &mut u16,
    mut emit: impl FnMut(&[u8; 140]) -> u32,
) -> u32 {
    let mode = sub_44f2d0_mode(a6);
    buffer[4..8].copy_from_slice(&mode.to_le_bytes());
    let n1 = first.len().min(10);
    buffer[8..8 + n1].copy_from_slice(&first[..n1]);
    for byte in &mut buffer[8 + n1..18] {
        *byte = 0;
    }
    buffer[18] = 0;
    let n2 = second.len().min(119);
    buffer[19..19 + n2].copy_from_slice(&second[..n2]);
    for byte in &mut buffer[19 + n2..138] {
        *byte = 0;
    }
    buffer[138] = 0;
    let result = emit(buffer);
    *word_8264da = 1;
    result
}

// ---------------------------------------------------------------------------
// 0x0044FB80 - row window colour dispatch
// ---------------------------------------------------------------------------

/// A `sub_49F4F0` invocation as `(eax, edx, ecx, ebx, a4, a5, a6)`.
pub type Sub49f4f0Args = (u32, u32, u32, u32, u32, u32, u32);
/// A `sub_49F990` invocation as `(eax, edx, ecx, ebx, a5, a6)`.
pub type Sub49f990Args = (u32, u32, u32, u32, u32, u32);

/// `sub_44FB80` @ `0x0044FB80`.
///
/// Returns 1 below `dword_676168`, 0 at/above `dword_676168 + 9`.  In the
/// nine-row window the style at `a1+4` selects `(raised_colour, normal_colour)`.
/// When `raised` (`byte [a1+8]`) is non-zero, `sub_49F4F0` is called with
/// EAX=`a1+8`, EDX=base+2, ECX=0, EBX=cursor, a4=3, a5=raised_colour, a6=0x5A.
/// `sub_49F990` is always called with EAX=`a1+0x13`, EDX=base+0x5C, ECX=0x12,
/// EBX=cursor, a5=0, a6=normal_colour.  The cursor then advances by 13.
#[allow(clippy::too_many_arguments)]
pub fn sub_44fb80_upgrade(
    a1: u32,
    style: u32,
    raised: bool,
    a2: i32,
    range_start: i32,
    base_676160: u32,
    cursor_676164: &mut u32,
    mut call_49f4f0: impl FnMut(Sub49f4f0Args) -> u32,
    mut call_49f990: impl FnMut(Sub49f990Args) -> u32,
) -> u32 {
    if a2 < range_start {
        return 1;
    }
    if range_start + 9 <= a2 {
        return 0;
    }
    let (raised_colour, normal_colour) = match style {
        1 | 2 => (0xFF73_C8FF, 0xFF00_FADA),
        3 => (0xFF90_8080, 0xFF90_8080),
        4 => (0xFFC0_0000, 0xFFC0_0000),
        _ => (0xFF73_C8FF, 0xFF3C_9BF0),
    };
    let cursor = *cursor_676164;
    if raised {
        call_49f4f0((
            a1.wrapping_add(8),
            base_676160.wrapping_add(2),
            0,
            cursor,
            3,
            raised_colour,
            0x5A,
        ));
    }
    call_49f990((
        a1.wrapping_add(0x13),
        base_676160.wrapping_add(0x5C),
        0x12,
        cursor,
        0,
        normal_colour,
    ));
    *cursor_676164 = cursor.wrapping_add(13);
    1
}

// ---------------------------------------------------------------------------
// 0x0045CCF0 - edge vector and normalisation tail
// ---------------------------------------------------------------------------

/// `sub_45CCF0` @ `0x0045CCF0` with the full `sub_4E9C80` tail.
///
/// For tags 1/2/4/8, takes the (hi - lo) differences of x and z from the
/// pointer array entries 5..8, writes `(-dz, 0, dx)` to `out`, normalises it
/// with `sub_4E9C80` (f32 sqrt and reciprocal multiply) and returns the raw
/// bits of the normalised vector's length (the real EAX left by `sub_4E9C80`;
/// its ST0 value is discarded by `fstp st`).  Other tags leave `out` zero
/// and return zero, matching the zero-length path.
pub fn sub_45ccf0_upgrade(mask: u32, points: &[[f32; 3]; 9]) -> (u32, [f32; 3]) {
    let (dx, dz) = match mask {
        1 => (points[6][0] - points[5][0], points[6][2] - points[5][2]),
        2 => (points[7][0] - points[6][0], points[7][2] - points[6][2]),
        4 => (points[8][0] - points[7][0], points[8][2] - points[7][2]),
        8 => (points[5][0] - points[8][0], points[5][2] - points[8][2]),
        _ => (0.0, 0.0),
    };
    let mut out = [-dz, 0.0, dx];
    let len_sq = out[1] * out[1] + out[0] * out[0] + out[2] * out[2];
    let len = len_sq.sqrt();
    if len.to_bits() & 0x7FFF_FFFF != 0 {
        let inv = 1.0_f32 / len;
        out[0] *= inv;
        out[1] *= inv;
        out[2] *= inv;
    }
    (len.to_bits(), out)
}

// ---------------------------------------------------------------------------
// 0x004A7470 - drop-down slide step
// ---------------------------------------------------------------------------

/// Table at `0x005B9258` (the minimum/target column).
pub const SUB_4A7470_MIN: [i16; 16] = [
    12, 5, 2, 1, 4, 9, 16, 27, 30, 33, 35, 138, 173, 208, 243, 278,
];
/// Table at `0x005B926E` (the y/anchor column).
pub const SUB_4A7470_ANCHOR: [i16; 16] = [
    138, 173, 208, 243, 278, 313, 348, 383, 400, 420, 440, 0, 0, 0, 0, 0,
];

/// `sub_4A7470` state fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a7470State {
    pub object_pointer: u32,
    pub raw_5c: i32,
    pub word_0e: i16,
    pub word_60: i16,
    pub word_0c: i16,
    pub word_2a: i16,
    pub word_28: i16,
    pub word_7a: i16,
}

impl Default for Sub4a7470State {
    fn default() -> Self {
        Self {
            object_pointer: 0,
            raw_5c: 0,
            word_0e: 0,
            word_60: 0,
            word_0c: 0,
            word_2a: 0,
            word_28: 0,
            word_7a: 0,
        }
    }
}

/// `sub_4A7470` @ `0x004A7470`.
///
/// index = `raw_5c >> 16`; writes the anchor table word to `+0x0e`, and only
/// when `+0x60` changed updates `+0x60` and `+0x0c = min_table[index]+140`.
/// With `+0x7a != 0`, extends `+0x28` by 12 up to `max(214-+0x2a, min_table)`
/// and writes `+0x0c = +0x2a + +0x28`.  Otherwise, when `+0x0c` exceeds
/// `min_table+140`, decrements it by 12 and clamps.  Then calls
/// `sub_4A7A60(EAX=object)` and returns 0.
pub fn sub_4a7470_upgrade(
    state: &mut Sub4a7470State,
    mut call_4a7a60: impl FnMut(u32) -> u32,
) -> u32 {
    let index = (state.raw_5c >> 16) as usize;
    let (Some(&anchor), Some(&minimum)) = (SUB_4A7470_ANCHOR.get(index), SUB_4A7470_MIN.get(index))
    else {
        return 0;
    };
    state.word_0e = anchor;
    if state.word_60 != state.word_0e {
        state.word_60 = state.word_0e;
        state.word_0c = minimum.wrapping_add(140);
    }
    if state.word_7a != 0 {
        let mut limit = 214i16.wrapping_sub(state.word_2a);
        if limit < minimum {
            limit = minimum;
        }
        if state.word_28 < limit {
            state.word_28 = state.word_28.wrapping_add(12);
            if state.word_28 > limit {
                state.word_28 = limit;
            }
            state.word_0c = state.word_2a.wrapping_add(state.word_28);
        }
    } else {
        let limit = minimum.wrapping_add(140);
        if state.word_0c > limit {
            state.word_0c = state.word_0c.wrapping_sub(12);
            if state.word_0c < limit {
                state.word_0c = limit;
            }
        }
    }
    call_4a7a60(state.object_pointer);
    0
}

// ---------------------------------------------------------------------------
// 0x004B8FC0 - per-index record label resolution
// ---------------------------------------------------------------------------

/// One record reached through the `0x005B9920` pointer table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4b8fc0Record {
    pub field0: u32,
    pub field_c: u32,
    pub field_18: u32,
    pub out_4: i16,
    pub out_10: i16,
    pub out_1c: i16,
}

/// `sub_4B8FC0` @ `0x004B8FC0`.
///
/// With `dword_729284 != 0` the incoming object pointer is returned untouched.
/// Otherwise `index = object_5c >> 16` selects a signed count from the
/// table expression `(*(int *)((char *)&off_5B945C + 2*index + 2) >> 16)`,
/// `count` here.  The non-null records in that row each receive three
/// `sub_5347D0` results written to words `+4`, `+0x10`, `+0x1c` from the
/// fields at record `+0`, `+0xc`, `+0x18`.  The final EAX is the count word
/// (or the object pointer when the gate is set).
pub fn sub_4b8fc0_upgrade(
    object_id: u32,
    gate_729284: u32,
    count: i32,
    records: &mut [Option<Sub4b8fc0Record>],
    mut resolve_5347d0: impl FnMut(u32) -> i16,
) -> u32 {
    if gate_729284 != 0 {
        return object_id;
    }
    let mut i = 0i32;
    while count > i {
        let Some(slot) = records.get_mut(i as usize) else {
            break;
        };
        if let Some(record) = slot {
            record.out_4 = resolve_5347d0(record.field0);
            record.out_10 = resolve_5347d0(record.field_c);
            record.out_1c = resolve_5347d0(record.field_18);
        }
        i += 1;
    }
    count as u32
}

// ---------------------------------------------------------------------------
// 0x00469840 - RGB byte-product row selectors
// ---------------------------------------------------------------------------

/// Result of `sub_469840`: written global pointers (or None when gated off).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub469840Offsets {
    pub result: u32,
    pub ptr_687b8c_words: Option<u32>,
    pub ptr_687b94_words: Option<u32>,
    pub ptr_687b90_bytes: Option<u32>,
}

/// `sub_469840` @ `0x00469840`.
///
/// Active only when `dword_5B2B94 == 1`.  Let b0..b3 be the bytes of `value`.
/// Links are `word_68638C + 32 words * ((b3*b0)>>11)` (stored at 687B8C),
/// `word_68638C + 32 words * ((b3*b2)>>11)` (687B94), and for `b3*b1>>11`:
/// `word_68638C + 64 bytes * index` when `dword_5C3930 == 15`, otherwise
/// `word_686B8C + 128 bytes * index` (687B90).  It then calls
/// `dword_9E800C(701, sub_4696D0)` and returns that EAX.
pub fn sub_469840_upgrade(
    value: u32,
    mode_5b2b94: u32,
    mode_5c3930: u32,
    mut call_9e800c: impl FnMut(u32, u32) -> u32,
) -> Sub469840Offsets {
    if mode_5b2b94 != 1 {
        return Sub469840Offsets {
            result: value,
            ptr_687b8c_words: None,
            ptr_687b94_words: None,
            ptr_687b90_bytes: None,
        };
    }
    let b3 = value >> 24;
    let b2 = (value >> 16) & 0xFF;
    let b1 = (value >> 8) & 0xFF;
    let b0 = value & 0xFF;
    let first = (b3 * b0) >> 11;
    let second = (b3 * b2) >> 11;
    let third = (b3 * b1) >> 11;
    let p1 = 0x0068_638C + first * 64;
    let p2 = 0x0068_638C + second * 64;
    let p3 = if mode_5c3930 == 15 {
        0x0068_638C + third * 64
    } else {
        0x0068_6B8C + third * 128
    };
    let result = call_9e800c(701, 0x0046_96D0);
    Sub469840Offsets {
        result,
        ptr_687b8c_words: Some(p1),
        ptr_687b94_words: Some(p2),
        ptr_687b90_bytes: Some(p3),
    }
}

// ---------------------------------------------------------------------------
// 0x004BF420 - layout rows and boxes
// ---------------------------------------------------------------------------

/// One 8-byte layout row at `+0x7a + 8*i`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4bf420Row {
    pub x_7a: u16,
    pub y_7c: u16,
    pub w_7e: u16,
    pub h_80: u16,
}

/// One 4-word rectangle at `+0xca`/`+0xcc`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4bf420Box {
    pub top: u16,
    pub left: u16,
    pub width: u16,
    pub height: u16,
}

/// Layout object fields used by `sub_4BF420`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4bf420Object {
    pub word_0e: u16,
    pub word_ee: u16,
    pub word_58: u16,
    pub word_6e: u16,
    pub word_70: u16,
    pub plan: [u16; 10],
    pub rows: [Sub4bf420Row; 10],
    pub word_78: u16,
    pub word_26: u16,
    pub word_28: u16,
    pub word_2a: u16,
    pub word_2c: u16,
    pub box_cc: Sub4bf420Box,
    pub box_d4: Sub4bf420Box,
}

/// `sub_4BF420` @ `0x004BF420`.
///
/// Calls the object vtable slot `[obj+0x74]` with EAX=query code, EDX=index,
/// ECX=obj, EBX=0 in order: (4,0), (3,0), (1,i) for the clamped row count,
/// (2,0), (8,0).  Row count is the signed word at `+0x58`, clamped 1..=10.
/// The geometry uses `min(sign_extend(word_70), query8)`, a 16-bit multiply
/// of `word_6e` by that value plus one, the sign-extended sum of all
/// per-row query(1) results, and writes both 16x16 boxes at +0xca and +0xd4.
pub fn sub_4bf420_upgrade(
    object_id: u32,
    state: &mut Sub4bf420Object,
    mut query_vtable_74: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    state.word_6e = query_vtable_74(4, 0, object_id, 0) as u16;
    let raw_count = query_vtable_74(3, 0, object_id, 0) as u16;
    let clamped = (raw_count as i16).clamp(1, 10);
    state.word_58 = clamped as u16;
    for i in 0..clamped as usize {
        state.plan[i] = query_vtable_74(1, i as u32, object_id, 0) as u16;
    }
    state.word_70 = query_vtable_74(2, 0, object_id, 0) as u16;
    let query8 = query_vtable_74(8, 0, object_id, 0) as i32;
    let chosen = ((state.word_70 as i16) as i32).min(query8);
    let height_product = ((chosen.wrapping_add(1)) as i16).wrapping_mul(state.word_6e as i16);

    let mut sum = 0i32;
    for i in 0..clamped as usize {
        state.rows[i].x_7a = state.word_0e;
        state.rows[i].y_7c = (sum as u16).wrapping_add(state.word_ee);
        state.rows[i].w_7e = state.plan[i];
        state.rows[i].h_80 = state.word_6e;
        sum = sum.wrapping_add(state.plan[i] as i16 as i32);
    }
    state.word_78 = sum as u16;
    let v9 = state.word_78 as i16 as i32;
    state.word_28 = state.word_ee;
    state.word_26 = state.word_0e;
    state.word_2c = height_product as u16;
    state.word_2a = v9.wrapping_add(18) as u16;
    let left = (state.word_ee as i32).wrapping_add(v9).wrapping_add(2) as u16;
    state.box_cc = Sub4bf420Box {
        top: state.word_0e,
        left,
        width: 16,
        height: 16,
    };
    state.box_d4 = Sub4bf420Box {
        top: (state.word_0e as i32)
            .wrapping_add(height_product as i32)
            .wrapping_sub(11) as u16,
        left,
        width: 16,
        height: 16,
    };
    0
}

// ---------------------------------------------------------------------------
// 0x0040B6A0 - sorted snapshot next-entry selection
// ---------------------------------------------------------------------------

/// One racer-list entry: object pointer and its key at object `+248`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub40b6a0Entry {
    pub object: u32,
    pub key: u32,
}

/// `sub_40B6A0` @ `0x0040B6A0`.
///
/// Copies all `count` entries to a local snapshot, sorts that snapshot with
/// `sub_40B640` (ascending when `dword_7C4CF0 == 0`, descending otherwise;
/// only keys at object `+248` are compared), then finds `target` in the
/// sorted snapshot and returns the following entry, wrapping to index 0.
/// A missing target also wraps to index 0; count <= 1 returns 0 without
/// sorting.  The live list is not reordered.
pub fn sub_40b6a0_upgrade(
    target: u32,
    entries: &mut [Sub40b6a0Entry],
    count: usize,
    flag_7c4cf0: bool,
) -> u32 {
    if count <= 1 || count > entries.len() {
        return 0;
    }
    let mut snapshot = entries[..count].to_vec();
    snapshot.sort_by(|a, b| {
        if flag_7c4cf0 {
            b.key.cmp(&a.key)
        } else {
            a.key.cmp(&b.key)
        }
    });
    let mut i = 0usize;
    while i < count && target != snapshot[i].object {
        i += 1;
    }
    i += 1;
    if count <= i {
        i = 0;
    }
    snapshot[i].object
}

// ---------------------------------------------------------------------------
// 0x00469170 - cached state dispatch
// ---------------------------------------------------------------------------

/// The eight cache slots used by `sub_469170`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub469170Cache {
    pub id1: u32,
    pub id4: u32,
    pub id13: u32,
    pub id14: u32,
    pub id15: u32,
    pub id21: u32,
    pub id104: u32,
    pub id106: u32,
}

/// `sub_469170` @ `0x00469170`.
///
/// Returns 1 when the cached value matches, otherwise records the new value
/// and returns `dword_9E800C(id, value)`.  Cached ids are 1, 4, 13, 14, 15,
/// 21, 104 and 106; all other ids call through every time.  Id 1 also calls
/// when the new value is zero.  Id 106 only calls when its value changed and
/// the cached id-4 value is positive; otherwise it returns 1 without updating
/// the id-106 slot.
pub fn sub_469170_upgrade(
    id: u32,
    value: u32,
    cache: &mut Sub469170Cache,
    mut call_9e800c: impl FnMut(u32, u32) -> u32,
) -> u32 {
    if id == 106 {
        if cache.id106 == value {
            return 1;
        }
        if (cache.id4 as i32) <= 0 {
            return 1;
        }
        cache.id106 = value;
        return call_9e800c(106, value);
    }
    let cached: Option<&mut u32> = match id {
        1 => Some(&mut cache.id1),
        4 => Some(&mut cache.id4),
        13 => Some(&mut cache.id13),
        14 => Some(&mut cache.id14),
        15 => Some(&mut cache.id15),
        21 => Some(&mut cache.id21),
        104 => Some(&mut cache.id104),
        _ => None,
    };
    let Some(slot) = cached else {
        return call_9e800c(id, value);
    };
    if *slot == value && !(id == 1 && value == 0) {
        return 1;
    }
    *slot = value;
    call_9e800c(id, value)
}

// ---------------------------------------------------------------------------
// 0x00407BA0 - timer block maintenance
// ---------------------------------------------------------------------------

/// The 26-dword block reached from object `+1460`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub407ba0Block {
    pub words: [u32; 26],
}

impl Default for Sub407ba0Block {
    fn default() -> Self {
        Self { words: [0; 26] }
    }
}

/// `sub_407BA0` @ `0x00407BA0`.
///
/// On a fresh block (`words[0] == 0`) installs 1, the tick global, `0xFFFFFF`,
/// zeroes words 15/24/25 and stores the entity pointer in word 4.  Always
/// increments word 9, clears words 10 and 5, then calls `sub_414710` with
/// EAX=`words[4]`.  When both report gates are open it calls
/// `sub_4153D0(words[4])` and returns `sub_407AA0(EAX=0, EDX=4, ECX=0,
/// EBX=block_pointer, stack=[0,0])`; otherwise it returns the
/// `sub_414710` result.
#[allow(clippy::too_many_arguments)]
pub fn sub_407ba0_upgrade(
    entity_id: u32,
    block_pointer: u32,
    block: &mut Sub407ba0Block,
    tick_853b5c: u32,
    report_gate: bool,
    mut call_414710: impl FnMut(u32) -> u32,
    mut call_4153d0: impl FnMut(u32) -> u32,
    mut call_407aa0: impl FnMut(u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    if block.words[0] == 0 {
        block.words[0] = 1;
        block.words[1] = tick_853b5c;
        block.words[2] = 0x00FF_FFFF;
        block.words[15] = 0;
        block.words[25] = 0;
        block.words[24] = 0;
        block.words[4] = entity_id;
    }
    block.words[9] = block.words[9].wrapping_add(1);
    block.words[10] = 0;
    block.words[5] = 0;
    let result = call_414710(block.words[4]);
    if report_gate {
        call_4153d0(block.words[4]);
        return call_407aa0(0, 4, 0, block_pointer, 0, 0);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004081D0 - first-entity mode dispatch
// ---------------------------------------------------------------------------

/// Fields of the first entity used by `sub_4081D0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4081d0Entity {
    pub pointer: u32,
    pub field_298: Option<u32>,
    pub first_byte_298: u8,
    pub field_330: u32,
}

/// `sub_4081D0` @ `0x004081D0`.
///
/// If `entity_count > 0` and `field_298` exists, EAX result becomes the
/// field-298 pointer (otherwise the first entity pointer) and the dispatch
/// flag is set when its first byte is not 5.  On dispatch, a non-zero field
/// 330 first calls `sub_4153D0(param_field_10)`, then returns
/// `sub_407AA0(EAX=0, EDX=5, ECX=0, EBX=param, stack=[100,0])`.
pub fn sub_4081d0_upgrade(
    entity: &Sub4081d0Entity,
    entity_count: i32,
    param: u32,
    param_field_10: u32,
    mut call_4153d0: impl FnMut(u32) -> u32,
    mut call_407aa0: impl FnMut(u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    let mut result = entity.pointer;
    let mut dispatch = false;
    if entity_count > 0 {
        if let Some(pointer_298) = entity.field_298 {
            result = pointer_298;
            dispatch = entity.first_byte_298 != 5;
        }
    }
    if dispatch {
        if entity.field_330 != 0 {
            call_4153d0(param_field_10);
        }
        return call_407aa0(0, 5, 0, param, 100, 0);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004714C0 - selector lookup and hook installation
// ---------------------------------------------------------------------------

/// Output globals written by `sub_4714C0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4714c0Globals {
    pub dword_689e74: u32,
    pub dword_689e6c: u32,
    pub dword_689e70: u32,
}

/// `sub_4714C0` @ `0x004714C0`.
///
/// The four selector globals `[7C3C98,7C3C9C,7C3CA0,7C3CA4]` return 3 with
/// no side effects when every non-zero value is pairwise distinct.  Otherwise
/// it looks up 0x3FD, 0x32E and 0x2FD into 689E74, 689E6C and 689E70, then
/// calls `sub_481A00` with EAX=1, EDX=&689E74, ECX=&689E6C, EBX=2 and stack
/// `[0,1,0,0x4713D0]`, and returns 2.
pub fn sub_4714c0_upgrade(
    selectors: [u32; 4],
    globals: &mut Sub4714c0Globals,
    mut lookup_530080: impl FnMut(u32) -> u32,
    mut register_481a00: impl FnMut(u32, u32, u32, u32, [u32; 4]) -> u32,
) -> u32 {
    let [g98, g9c, ga0, ga4] = selectors;
    let different_or_zero = |a: u32, b: u32| a == 0 || a != b;
    if different_or_zero(g98, g9c)
        && different_or_zero(g98, ga0)
        && different_or_zero(g98, ga4)
        && different_or_zero(g9c, ga0)
        && different_or_zero(g9c, ga4)
        && different_or_zero(ga0, ga4)
    {
        return 3;
    }
    globals.dword_689e74 = lookup_530080(0x3FD);
    globals.dword_689e6c = lookup_530080(0x32E);
    globals.dword_689e70 = lookup_530080(0x2FD);
    register_481a00(1, 0x0068_9E74, 0x0068_9E6C, 2, [0, 1, 0, 0x0047_13D0]);
    2
}

// ---------------------------------------------------------------------------
// 0x0048AF50 - defaults and state transition calls
// ---------------------------------------------------------------------------

/// Fields of the state object used by `sub_48AF50`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub48af50Object {
    pub pointer: u32,
    pub word_64: u16,
    pub word_62: u16,
    pub word_60: u16,
    pub word_58: u16,
    pub dword_a0: u32,
    pub dword_a4: u32,
    pub dword_ac: u32,
    pub field_136: u32,
    pub flags_0b: u8,
}

/// `sub_48AF50` @ `0x0048AF50`.
///
/// Clears `+0x64`/`+0x62`, fills only zero defaults (`+0x60=3`, `+0x58=280`,
/// `+0xa0=18`, `+0xa4=0xFFFFFFFF`, `+0xac=1`), then calls in order:
/// `sub_489460(a1)` if field 136 (`sub_487C70`) is zero,
/// `sub_489690(a1,1)` if bit 1 of byte `+0x0b` is clear,
/// `sub_489620(a1,1)`, `sub_489620(a1,0)` if bit 7 is set,
/// `sub_4887E0(a1)`, and finally returns `sub_488190(a1,0)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_48af50_upgrade(
    state: &mut Sub48af50Object,
    mut call_489460: impl FnMut(u32),
    mut call_489690: impl FnMut(u32, u32),
    mut call_489620: impl FnMut(u32, u32),
    mut call_4887e0: impl FnMut(u32),
    mut call_488190: impl FnMut(u32, u32) -> u32,
) -> u32 {
    state.word_64 = 0;
    state.word_62 = 0;
    if state.word_60 == 0 {
        state.word_60 = 3;
    }
    if state.word_58 == 0 {
        state.word_58 = 280;
    }
    if state.dword_a0 == 0 {
        state.dword_a0 = 18;
    }
    if state.dword_a4 == 0 {
        state.dword_a4 = 0xFFFF_FFFF;
    }
    if state.dword_ac == 0 {
        state.dword_ac = 1;
    }
    if state.field_136 == 0 {
        call_489460(state.pointer);
    }
    if state.flags_0b & 2 == 0 {
        call_489690(state.pointer, 1);
    }
    call_489620(state.pointer, 1);
    if state.flags_0b & 0x80 != 0 {
        call_489620(state.pointer, 0);
    }
    call_4887e0(state.pointer);
    call_488190(state.pointer, 0)
}

// ---------------------------------------------------------------------------
// 0x00488550 - dense index array rebuild
// ---------------------------------------------------------------------------

/// Object fields used by `sub_488550`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub488550State {
    pub pointer: u32,
    pub count_84: u32,
    pub table_e0: u32,
}

/// `sub_488550` @ `0x00488550`.
///
/// If count is zero, frees the old table and sets it null, returning the
/// object pointer.  Otherwise allocates `4*count` with
/// `sub_545990(EAX=0x596641, EDX=4*count, EBX=0x10)`; allocation failure
/// returns 0 without touching the old table.  On success the old table is
/// freed if present, each slot receives its own index, `+0xe0` is updated and
/// the new pointer returned.
pub fn sub_488550_upgrade(
    state: &mut Sub488550State,
    mut allocate_545990: impl FnMut(u32, u32, u32) -> u32,
    mut free_545b30: impl FnMut(u32),
    mut write_index: impl FnMut(u32, u32, u32),
) -> u32 {
    if state.count_84 == 0 {
        if state.table_e0 != 0 {
            free_545b30(state.table_e0);
        }
        state.table_e0 = 0;
        return state.pointer;
    }
    let old = state.table_e0;
    let new_table = allocate_545990(0x0059_6641, state.count_84.wrapping_mul(4), 0x10);
    if new_table == 0 {
        return 0;
    }
    if old != 0 {
        free_545b30(old);
    }
    for index in 0..state.count_84 {
        write_index(new_table, index, index);
    }
    state.table_e0 = new_table;
    new_table
}

// ---------------------------------------------------------------------------
// 0x00440770 - clip bounds with duplicated final store
// ---------------------------------------------------------------------------

/// State clipped by `sub_440770`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub440770State {
    pub object_pointer: u32,
    pub lanes: [f32; 3],
    pub parent: [f32; 3],
}

/// `sub_440770` @ `0x00440770`.
///
/// Initialises `a1[59..61]` to `[-2.5, 1.324, -2.5]`, clips lane 0 below by
/// `0.5 - parent[0]`, lane 1 above by `parent[1] + 0.5`, and lane 2 below by
/// `0.5 - parent[2]`; the assembly's final `fstp [eax+0xEC]` writes the
/// third comparison's result to lane 0 (not lane 2), so lane 0 becomes
/// `max(-2.5, 0.5-parent[2])` and lane 2 stays -2.5.  It then calls
/// `sub_4406C0(EAX=a1)` and returns its EAX.
pub fn sub_440770_upgrade(
    state: &mut Sub440770State,
    mut call_4406c0: impl FnMut(&mut Sub440770State) -> u32,
) -> u32 {
    state.lanes = [-2.5, 1.324, -2.5];
    let low0 = 0.5f64 - state.parent[0] as f64;
    if (state.lanes[0] as f64) < low0 {
        state.lanes[0] = low0 as f32;
    }
    let high1 = state.parent[1] as f64 + 0.5f64;
    if (state.lanes[1] as f64) > high1 {
        state.lanes[1] = high1 as f32;
    }
    let low2 = 0.5f64 - state.parent[2] as f64;
    if (state.lanes[2] as f64) < low2 {
        state.lanes[0] = low2 as f32;
    } else {
        state.lanes[0] = state.lanes[2];
    }
    call_4406c0(state)
}

// ---------------------------------------------------------------------------
// 0x00402ED0 - speed/clip adjustment branch
// ---------------------------------------------------------------------------

/// Object fields read/written by `sub_402ED0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub402ed0State {
    pub pointer: u32,
    pub field_5b0: u32,
    pub field_804: u32,
    pub byte_807: u8,
    pub byte_5a9: u8,
}

/// `sub_402ED0` @ `0x00402ED0`.
///
/// With `+0x5b0 == 0` returns `sub_401670(a1, 1.19, 0.0)`.  Otherwise uses
/// `abs(dword_5CB41C)`: <=13 returns `sub_4026B0(a1,0)`; >13 calls
/// `sub_40CF60(a1,1)`, returns `sub_401670(a1,0.8,0.0)` when `dword_5CB424`
/// is non-zero, else stores `sub_401630(a1)` into `+0x804`, calls
/// `sub_40CF60(a1,1)` again, optionally flips bit 7 at `+0x807` for
/// `dword_7C4CF0`, and flips it again when `byte [+0x5a9] & 2` is set.
#[allow(clippy::too_many_arguments)]
pub fn sub_402ed0_upgrade(
    state: &mut Sub402ed0State,
    dword_5cb41c: i32,
    dword_5cb424: u32,
    dword_7c4cf0: u32,
    mut call_401670: impl FnMut(u32, f32, f32) -> u32,
    mut call_4026b0: impl FnMut(u32, u32) -> u32,
    mut call_40cf60: impl FnMut(u32, u32) -> u32,
    mut call_401630: impl FnMut(u32) -> f32,
) -> u32 {
    if state.field_5b0 == 0 {
        return call_401670(state.pointer, f32::from_bits(0x3F98_51EC), 0.0);
    }
    let magnitude = if dword_5cb41c <= 0 {
        dword_5cb41c.wrapping_neg()
    } else {
        dword_5cb41c
    };
    if magnitude <= 13 {
        return call_4026b0(state.pointer, 0);
    }
    call_40cf60(state.pointer, 1);
    if dword_5cb424 != 0 {
        return call_401670(state.pointer, f32::from_bits(0x3F4C_CCCD), 0.0);
    }
    state.field_804 = call_401630(state.pointer).to_bits();
    call_40cf60(state.pointer, 1);
    if dword_7c4cf0 != 0 {
        state.byte_807 ^= 0x80;
    }
    if state.byte_5a9 & 2 != 0 {
        state.byte_807 ^= 0x80;
    }
    state.pointer
}

// ---------------------------------------------------------------------------
// 0x00415CD0 - race-start sound sequence
// ---------------------------------------------------------------------------

/// `sub_415CD0` @ `0x00415CD0`.
///
/// `mode` (`dword_5CCE24`) 0 selects code 79, 1 selects 78; other modes use
/// the uninitialised stack slot modelled by `other_mode`.  When
/// `dword_87EE74 < 14`, plays that code via `sub_413420(EAX=code, EDX=a1)`,
/// calls `sub_4132E0(EAX=0)`, if zero plays `sub_413550(0,0,0,14)`, then
/// plays 80 and calls `sub_413330(0,2,0,0)`.  Always returns `a1`.
#[allow(clippy::too_many_arguments)]
pub fn sub_415cd0_upgrade(
    a1: u32,
    mode: u32,
    other_mode: u32,
    dword_87ee74: i32,
    mut call_413420: impl FnMut(u32, u32) -> u32,
    mut call_4132e0: impl FnMut(u32) -> u32,
    mut call_413550: impl FnMut(u32, u32, u32, u32) -> u32,
    mut call_413330: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let code = match mode {
        0 => 79,
        1 => 78,
        _ => other_mode,
    };
    if dword_87ee74 < 14 {
        call_413420(code, a1);
        if call_4132e0(0) == 0 {
            call_413550(0, 0, 0, 14);
        }
        call_413420(80, a1);
        call_413330(0, 2, 0, 0);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x0049CD70 - selector packet copy and finalize
// ---------------------------------------------------------------------------

/// The zeroed 328-byte global block at `0x0072B448` as 82 dwords.
pub type Sub49cd70Region = [u32; 82];

/// Callback arguments for the `sub_450B50` stage: (eax, edx, ecx, ebx, stack).
pub type Sub450b50Args = (u32, u32, u32, u32, u32);
/// Callback arguments for the `sub_49C670` stage: (eax, edx, ecx, ebx, a5, a6).
pub type Sub49c670Args = (u32, u32, u32, u32, u32, u32);

/// `sub_49CD70` @ `0x0049CD70`.
///
/// Selects the `0x7C4B30` table when `a1 == 0`, else `0x7C4B84`.  Clears the
/// 328-byte block at `0x72B448`, calls `sub_472920(table[4])`,
/// `sub_450B50(table[20], dword_7C4CDC, 0x72B448, 0x72B450, 0x72B44C)`,
/// copies 20 dwords from `+0x1c` to `+0xb0` and 10 dwords from `+0x6c` to
/// `+0x100` inside that block, then returns
/// `sub_49C670(dword_7C4B40, 0x72B4B4, 0x72B574, 0x72B570, 0x72B578,
/// 0x72B57C)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_49cd70_upgrade(
    a1: u32,
    zero_table_slot16: u32,
    zero_table_slot80: u32,
    nonzero_table_slot16: u32,
    nonzero_table_slot80: u32,
    dword_7c4cdc: u32,
    dword_7c4b40: u32,
    region: &mut Sub49cd70Region,
    mut call_472920: impl FnMut(u32) -> u32,
    mut call_450b50: impl FnMut(Sub450b50Args, &mut Sub49cd70Region) -> u32,
    mut call_49c670: impl FnMut(Sub49c670Args, &Sub49cd70Region) -> u32,
) -> u32 {
    let (slot16, slot80) = if a1 != 0 {
        (nonzero_table_slot16, nonzero_table_slot80)
    } else {
        (zero_table_slot16, zero_table_slot80)
    };
    region.fill(0);
    call_472920(slot16);
    call_450b50(
        (slot80, dword_7c4cdc, 0x0072_B448, 0x0072_B450, 0x0072_B44C),
        region,
    );
    let copy20: [u32; 20] = core::array::from_fn(|i| region[7 + i]);
    region[44..64].copy_from_slice(&copy20);
    let copy10: [u32; 10] = core::array::from_fn(|i| region[27 + i]);
    region[64..74].copy_from_slice(&copy10);
    call_49c670(
        (
            dword_7c4b40,
            0x0072_B4B4,
            0x0072_B574,
            0x0072_B570,
            0x0072_B578,
            0x0072_B57C,
        ),
        region,
    )
}

// ---------------------------------------------------------------------------
// 0x004A5A30 - row buffer snapshot, callbacks and restore
// ---------------------------------------------------------------------------

/// `sub_4A5A30` @ `0x004A5A30`.
///
/// Copies the 32-byte row `rows[a1]` into a local snapshot, calls
/// `sub_4A5700(EAX=a1, EDX=a4, EBX=a3)`, calls
/// `sub_4A5850(EAX=a1, EDX=a2, ECX=a6, EBX=a5)`, restores the snapshot over
/// `rows[a1]` (so any callback edit of the table row is overwritten), and
/// returns the `sub_4A5850` EAX.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a5a30_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    rows: &mut [[u8; 32]],
    mut call_4a5700: impl FnMut(u32, u32, u32, &mut [[u8; 32]]),
    mut call_4a5850: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let Some(snapshot) = rows.get(a1 as usize).copied() else {
        return 0;
    };
    call_4a5700(a1, a4, a3, rows);
    let result = call_4a5850(a1, a2, a6, a5);
    if let Some(row) = rows.get_mut(a1 as usize) {
        *row = snapshot;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004CE480 - audio/mixer block restoration
// ---------------------------------------------------------------------------

/// Globals written by `sub_4CE480`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4ce480Globals {
    pub dword_7c3ca8: u32,
    pub dword_7c3cac: u32,
    pub dword_7c3d6c: u32,
    pub dword_7c3dc0: u32,
    pub dword_7c3db8: u32,
    pub dword_7c3d78: u32,
    pub dword_7c3d7c: u32,
    pub dword_7c3d70: u32,
    pub dword_7c3d74: u32,
}

/// `sub_4CE480` @ `0x004CE480`.
///
/// Sets `7C3CA8=1` and `7C3CAC=1`, then calls `sub_4CE520` with the actual
/// register tuples `(EAX,EDX,ECX,EBX)` `(0,1,1,incoming_ebx)`, `(1,1,1,1)`
/// and `(2,1,0,0)` (the callee preserves EDX/ECX and returns the block
/// pointer, so the caller's `mov eax,edx`/`xor ecx,edx` sequence yields
/// those operands).  Writes the seven globals, then returns
/// `sub_4CE870(EAX, EDX)` with EAX = `dword_7C4BEC == 1` and EDX = 0 when
/// `dword_853A98 >= 512`, otherwise EDX = 1.
pub fn sub_4ce480_upgrade(
    incoming_ebx: u32,
    dword_853a98: i32,
    dword_7c4bec: u32,
    globals: &mut Sub4ce480Globals,
    mut call_4ce520: impl FnMut(u32, u32, u32, u32) -> u32,
    mut call_4ce870: impl FnMut(u32, u32) -> u32,
) -> u32 {
    globals.dword_7c3ca8 = 1;
    globals.dword_7c3cac = 1;
    call_4ce520(0, 1, 1, incoming_ebx);
    call_4ce520(1, 1, 1, 1);
    call_4ce520(2, 1, 0, 0);
    globals.dword_7c3d6c = 1;
    globals.dword_7c3dc0 = 4;
    globals.dword_7c3db8 = 2;
    globals.dword_7c3d78 = 1;
    globals.dword_7c3d7c = 1;
    globals.dword_7c3d70 = 0;
    globals.dword_7c3d74 = 0;
    let second = if dword_853a98 >= 512 { 0 } else { 1 };
    let first = if dword_7c4bec == 1 { 1 } else { 0 };
    call_4ce870(first, second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn upgrade22_sub_413f20_mode_and_other_stack_slot() {
        let seen = RefCell::new(Vec::new());
        let mut call = |a: u32, b: u32, c: u32, d: u32| {
            seen.borrow_mut().push((a, b, c, d));
            d + 100
        };
        assert_eq!(sub_413f20_upgrade(0, 0x1111, 99, &mut call), 103);
        assert_eq!(sub_413f20_upgrade(1, 0x2222, 99, &mut call), 104);
        assert_eq!(sub_413f20_upgrade(2, 0x3333, 9, &mut call), 109);
        assert_eq!(
            *seen.borrow(),
            vec![(0, 0, 0x1111, 3), (0, 0, 0x2222, 4), (0, 0, 0x3333, 9),]
        );
    }

    #[test]
    fn upgrade22_sub_419530_reset_flags_and_return_paths() {
        let mut state = Sub419530State {
            field_5b8: 0xAAAA_AAAA,
            block_5bc: [0xEE; 0xC8],
            field_684: 7,
            block_688: [0xEE; 0x34],
            block_6bc: [0xEE; 0xBC],
            block_778: [0xEE; 0x8C],
            field_81c: 5,
            field_6e4: 0.0,
            owner_float_180: 2.75,
            flags_1f8: 0x3F, // bits 0..5
            f_5a8: 0,
            f_5a9: 0,
            field_5f4: 99,
            field_66c: 99,
            field_6ec: 99,
            field_764: 99,
            ..Sub419530State::default()
        };
        let ret = sub_419530_upgrade(0x5000, &mut state, false, false);
        assert_eq!(ret, 0x5000);
        assert_eq!(state.field_5b8, 0);
        assert_eq!(state.block_5bc, [0; 0xC8]);
        assert_eq!(state.field_684, 0);
        assert_eq!(state.block_688, [0; 0x34]);
        assert_eq!(state.block_6bc, [0; 0xBC]);
        assert_eq!(state.block_778, [0; 0x8C]);
        assert_eq!(state.field_81c, 0x3F80_0000);
        assert_eq!(state.field_6e4, 2.75);
        assert_eq!(state.f_5a8, 2);
        assert_eq!(state.flags_1f8, 0x3D); // bit 1 cleared
        assert_eq!(state.field_5f4, 0);
        assert_eq!(state.field_66c, 0);
        assert_eq!(state.field_6ec, 0);
        assert_eq!(state.field_764, 0);

        let mut state2 = Sub419530State {
            flags_1f8: 0x08,
            ..Sub419530State::default()
        };
        let ret = sub_419530_upgrade(0x6000, &mut state2, true, true);
        assert_eq!(ret, 1);
        assert_eq!(state2.field_5f4, 1);
        state2.flags_1f8 = 4;
        let ret = sub_419530_upgrade(0x6000, &mut state2, false, true);
        assert_eq!(ret, 2);
        assert_eq!(state2.field_5f4, 2);
    }

    #[test]
    fn upgrade22_sub_403cd0_modes_callbacks_and_latch() {
        let mut object = Sub403cd0Object {
            pointer: 0x5000,
            index_6c8: 3,
            field_f8: 0x2222,
            flags_6c5: 0,
        };
        let log = RefCell::new(Vec::new());
        let mut c526 =
            |a: u32, d: u32, c: u32, b: u32| log.borrow_mut().push(format!("526 {a} {d} {c} {b}"));
        let mut c42 = |a: u32| {
            log.borrow_mut().push(format!("42 {a}"));
            7
        };
        let mut c96 = |a: u32, d: u32, c: u32, b: u32| {
            log.borrow_mut().push(format!("96 {a} {d} {c} {b}"));
            9
        };
        let ret = sub_403cd0_upgrade(
            &mut object,
            true,
            0x3333,
            false,
            true,
            0x4444,
            &mut c526,
            &mut c42,
            &mut c96,
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(object.flags_6c5, 8);
        assert_eq!(
            *log.borrow(),
            vec![
                "526 3 8738 13107 6".to_string(),
                "42 16".to_string(),
                "96 20480 16 17476 20480".to_string(),
            ]
        );

        object.flags_6c5 = 0;
        let mut c526 = |a: u32, d: u32, c: u32, b: u32| {
            assert_eq!((a, d, c, b), (3, 0x2222, 0x3333, 8));
        };
        let ret = sub_403cd0_upgrade(
            &mut object,
            true,
            0x3333,
            true,
            false,
            0,
            &mut c526,
            |_| panic!("not special"),
            |a, d, c, b| {
                assert_eq!((a, d, c, b), (0x5000, 16, 0, 0x5000));
                9
            },
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(object.flags_6c5, 8);

        object.flags_6c5 = 0;
        let mut c526 = |_, _, _, _| panic!("table hit must not call 526B10");
        let ret = sub_403cd0_upgrade(
            &mut object,
            false,
            0,
            true,
            true,
            0,
            &mut c526,
            |_| panic!("table hit"),
            |_, _, _, _| panic!("table hit"),
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(object.flags_6c5, 8);
    }

    #[test]
    fn upgrade22_sub_4a11d0_peer_and_name_classification() {
        let mut global = 0;
        let calls = std::cell::Cell::new(0);
        let mut query = || {
            calls.set(calls.get() + 1);
            0
        };
        assert_eq!(
            sub_4a11d0_upgrade(3, &mut query, || "other".to_string(), &mut global),
            (2, true)
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(
            sub_4a11d0_upgrade(0, &mut query, || "other".to_string(), &mut global),
            (2, false)
        );
        assert_eq!(calls.get(), 0);
        let mut query = || 1;
        assert_eq!(
            sub_4a11d0_upgrade(1, &mut query, || "Setup".to_string(), &mut global),
            (2, true)
        );
        assert_eq!(global, 0);
        let mut query = || -7;
        assert_eq!(
            sub_4a11d0_upgrade(1, &mut query, || "sEtUp".to_string(), &mut global),
            (10, true)
        );
        assert_eq!(global, 1);
        let mut query = || 10;
        assert_eq!(
            sub_4a11d0_upgrade(1, &mut query, || "RNETLOG".to_string(), &mut global),
            (10, true)
        );
        assert_eq!(global, 3);
        let mut query = || 5;
        assert_eq!(
            sub_4a11d0_upgrade(1, &mut query, || "other".to_string(), &mut global),
            (10, true)
        );
        assert_eq!(global, 2);
    }

    #[test]
    fn upgrade22_sub_44f370_packet_offsets_and_truncation() {
        let mut buffer = [0xEEu8; 140];
        let second = b"hello";
        let mut word = 0u16;
        let result = sub_44f370_upgrade(second, &mut buffer, &mut word, |packet| {
            assert_eq!(&packet[4..8], &4u32.to_le_bytes());
            assert_eq!(&packet[8..15], b"System\0");
            assert_eq!(&packet[19..24], b"hello");
            assert!(packet[24..138].iter().all(|b| *b == 0));
            assert_eq!(packet[0..4], [0xEE; 4]);
            assert_eq!(packet[15..19], [0xEE; 4]);
            assert_eq!(packet[138], 0);
            assert_eq!(packet[139], 0xEE);
            0x1234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(word, 1);
        let long = [b'Z'; 140];
        let mut b2 = [0u8; 140];
        let mut word2 = 0u16;
        sub_44f370_upgrade(&long, &mut b2, &mut word2, |packet| {
            assert!(packet[19..138].iter().all(|b| *b == b'Z'));
            assert_eq!(packet[138], 0);
            0
        });
        assert_eq!(word2, 1);
    }

    #[test]
    fn upgrade22_sub_44f2d0_mode_and_packet() {
        assert_eq!(sub_44f2d0_mode(0), 3);
        assert_eq!(sub_44f2d0_mode(1), 0);
        assert_eq!(sub_44f2d0_mode(2), 1);
        assert_eq!(sub_44f2d0_mode(3), 2);
        assert_eq!(sub_44f2d0_mode(4), 3);
        let modes: [(u32, u32); 5] = [(0, 3), (1, 0), (2, 1), (3, 2), (9, 3)];
        for (a6, expected) in modes {
            let mut buffer = [0xCCu8; 140];
            let mut word = 0u16;
            let result = sub_44f2d0_upgrade(
                a6,
                b"abcdefghijZZ",
                b"second",
                &mut buffer,
                &mut word,
                |p| {
                    assert_eq!(&p[4..8], &expected.to_le_bytes());
                    assert_eq!(&p[8..18], b"abcdefghij");
                    assert_eq!(p[18], 0);
                    assert_eq!(&p[19..25], b"second");
                    assert!(p[25..138].iter().all(|b| *b == 0));
                    assert_eq!(p[138], 0);
                    assert_eq!(p[0..4], [0xCC; 4]);
                    assert_eq!(p[139], 0xCC);
                    77
                },
            );
            assert_eq!(result, 77);
            assert_eq!(word, 1);
        }
        let mut buffer = [0u8; 140];
        let mut word = 0u16;
        sub_44f2d0_upgrade(1, b"short", b"x", &mut buffer, &mut word, |p| {
            assert_eq!(p[13], 0);
            assert!(p[14..18].iter().all(|b| *b == 0));
            assert_eq!(p[20], 0);
            0
        });
        assert_eq!(word, 1);
    }

    #[test]
    fn upgrade22_sub_44fb80_colors_cursor_and_call_args() {
        let log = RefCell::new(Vec::new());
        let mut cursor = 0x100;
        let mut c4 = |args: Sub49f4f0Args| {
            log.borrow_mut().push(format!("4 {:?}", args));
            0
        };
        let mut c99 = |args: Sub49f990Args| {
            log.borrow_mut().push(format!("99 {:?}", args));
            0
        };
        let result = sub_44fb80_upgrade(
            0x2000,
            1,
            true,
            8,
            0,
            0x3000,
            &mut cursor,
            &mut c4,
            &mut c99,
        );
        assert_eq!(result, 1);
        assert_eq!(cursor, 0x10D);
        assert_eq!(
            *log.borrow(),
            vec![
                "4 (8200, 12290, 0, 256, 3, 4285778175, 90)".to_string(),
                "99 (8211, 12380, 18, 256, 0, 4278254298)".to_string(),
            ]
        );

        let colors = RefCell::new(Vec::new());
        for style in [0u32, 1, 2, 3, 4, 9] {
            let mut cursor = 5;
            let mut c4 = |args: Sub49f4f0Args| {
                colors.borrow_mut().push((style, "4", args.5));
                0
            };
            let mut c99 = |args: Sub49f990Args| {
                colors.borrow_mut().push((style, "99", args.5));
                0
            };
            assert_eq!(
                sub_44fb80_upgrade(
                    0x1000,
                    style,
                    true,
                    3,
                    0,
                    0x3000,
                    &mut cursor,
                    &mut c4,
                    &mut c99,
                ),
                1
            );
        }
        assert_eq!(
            *colors.borrow(),
            vec![
                (0, "4", 0xFF73_C8FF),
                (0, "99", 0xFF3C_9BF0),
                (1, "4", 0xFF73_C8FF),
                (1, "99", 0xFF00_FADA),
                (2, "4", 0xFF73_C8FF),
                (2, "99", 0xFF00_FADA),
                (3, "4", 0xFF90_8080),
                (3, "99", 0xFF90_8080),
                (4, "4", 0xFFC0_0000),
                (4, "99", 0xFFC0_0000),
                (9, "4", 0xFF73_C8FF),
                (9, "99", 0xFF3C_9BF0),
            ]
        );

        let mut cursor = 5;
        let mut untouched = |args: Sub49f4f0Args| {
            assert_eq!(args.4, 3);
            0
        };
        let mut c99 = |_: Sub49f990Args| 0;
        assert_eq!(
            sub_44fb80_upgrade(
                0x1000,
                0,
                false,
                -1,
                0,
                0,
                &mut cursor,
                &mut untouched,
                &mut c99
            ),
            1
        );
        assert_eq!(cursor, 5);
        assert_eq!(
            sub_44fb80_upgrade(
                0x1000,
                0,
                false,
                9,
                0,
                0,
                &mut cursor,
                &mut untouched,
                &mut c99
            ),
            0
        );
        assert_eq!(
            sub_44fb80_upgrade(
                0x1000,
                0,
                false,
                10,
                0,
                0,
                &mut cursor,
                &mut untouched,
                &mut c99
            ),
            0
        );
        assert_eq!(cursor, 5);
    }

    #[test]
    fn upgrade22_sub_45ccf0_edge_differences_and_normalization() {
        let mut points = [[0.0f32; 3]; 9];
        points[5] = [10.0, 0.0, 10.0];
        points[6] = [13.0, 0.0, 6.0];
        points[7] = [13.0, 0.0, 2.0];
        points[8] = [10.0, 0.0, 2.0];
        let (ret, out) = sub_45ccf0_upgrade(1, &points);
        assert_eq!(ret, 5.0f32.to_bits());
        assert!((out[0] - 0.8).abs() < 1e-6);
        assert_eq!(out[1], 0.0);
        assert!((out[2] - 0.6).abs() < 1e-6);
        let (ret2, out2) = sub_45ccf0_upgrade(2, &points);
        assert_eq!(ret2, 4.0f32.to_bits());
        assert_eq!(out2, [1.0, 0.0, 0.0]);
        let (ret4, out4) = sub_45ccf0_upgrade(4, &points);
        assert_eq!(ret4, 3.0f32.to_bits());
        assert_eq!(out4, [0.0, 0.0, -1.0]);
        let (ret8, out8) = sub_45ccf0_upgrade(8, &points);
        assert_eq!(ret8, 8.0f32.to_bits());
        assert_eq!(out8, [-1.0, 0.0, 0.0]);
        let (retx, outx) = sub_45ccf0_upgrade(16, &points);
        assert_eq!(retx, 0);
        assert_eq!(outx, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn upgrade22_sub_4a7470_open_close_and_tables() {
        let mut state = Sub4a7470State {
            object_pointer: 0x777,
            raw_5c: 0 << 16,
            word_0e: 0,
            word_60: 3,
            word_0c: 50,
            word_2a: 10,
            word_28: 200,
            word_7a: 0,
        };
        let mut calls = Vec::new();
        assert_eq!(
            sub_4a7470_upgrade(&mut state, |id| {
                calls.push(id);
                9
            }),
            0
        );
        assert_eq!(calls, vec![0x777]);
        assert_eq!(state.word_0e, 138);
        assert_eq!(state.word_60, 138);
        assert_eq!(state.word_0c, 152); // 12 + 140

        state.raw_5c = 0 << 16;
        state.word_7a = 1;
        state.word_2a = 10;
        state.word_28 = 200;
        sub_4a7470_upgrade(&mut state, |_| 0);
        assert_eq!(state.word_0e, 138);
        assert_eq!(state.word_28, 204);
        assert_eq!(state.word_0c, 214);

        state.raw_5c = 1 << 16;
        state.word_60 = 0;
        state.word_0c = 300;
        state.word_7a = 0;
        sub_4a7470_upgrade(&mut state, |_| 0);
        assert_eq!(state.word_0e, 173);
        assert_eq!(state.word_60, 173);
        assert_eq!(state.word_0c, 145); // 5 + 140 overrides pre-close clamp

        state.raw_5c = 1 << 16;
        state.word_0c = 200;
        state.word_7a = 0;
        state.word_60 = 173;
        sub_4a7470_upgrade(&mut state, |_| 0);
        assert_eq!(state.word_0c, 188); // 300-like value decreases once by 12

        state.raw_5c = 11 << 16;
        state.word_60 = 0;
        state.word_0c = 300;
        state.word_7a = 0;
        sub_4a7470_upgrade(&mut state, |_| 0);
        assert_eq!(state.word_0e, 0);
        assert_eq!(state.word_0c, 288);
    }

    #[test]
    fn upgrade22_sub_4b8fc0_gate_records_and_count_return() {
        let mut records = vec![
            Some(Sub4b8fc0Record {
                field0: 0x10,
                field_c: 0x20,
                field_18: 0x30,
                out_4: 0,
                out_10: 0,
                out_1c: 0,
            }),
            None,
            Some(Sub4b8fc0Record {
                field0: 0x40,
                field_c: 0x50,
                field_18: 0x60,
                out_4: 0,
                out_10: 0,
                out_1c: 0,
            }),
        ];
        let mut queries = Vec::new();
        let mut resolve = |field: u32| {
            queries.push(field);
            (field + 1) as i16
        };
        let ret = sub_4b8fc0_upgrade(0x9000, 0, 3, &mut records, &mut resolve);
        assert_eq!(ret, 3);
        assert_eq!(queries, vec![0x10, 0x20, 0x30, 0x40, 0x50, 0x60]);
        assert_eq!(
            (
                records[0].as_ref().unwrap().out_4,
                records[0].as_ref().unwrap().out_10,
                records[0].as_ref().unwrap().out_1c
            ),
            (0x11, 0x21, 0x31)
        );
        assert_eq!(
            (
                records[2].as_ref().unwrap().out_4,
                records[2].as_ref().unwrap().out_10,
                records[2].as_ref().unwrap().out_1c
            ),
            (0x41, 0x51, 0x61)
        );
        assert_eq!(
            sub_4b8fc0_upgrade(0x9000, 1, 2, &mut records, |_| panic!("gate")),
            0x9000
        );
        assert_eq!(
            sub_4b8fc0_upgrade(0x9000, 0, -4, &mut records, |_| panic!("negative")),
            (-4i32) as u32
        );
    }

    #[test]
    fn upgrade22_sub_469840_byte_products_and_callback() {
        let mut calls = Vec::new();
        let mut cb = |id: u32, func: u32| {
            calls.push((id, func));
            0x1234_5678
        };
        let off = sub_469840_upgrade(0xE122_3344, 1, 15, &mut cb);
        assert_eq!(off.result, 0x1234_5678);
        assert_eq!(off.ptr_687b8c_words, Some(0x0068_638C + 224 * 2));
        assert_eq!(off.ptr_687b94_words, Some(0x0068_638C + 96 * 2));
        assert_eq!(off.ptr_687b90_bytes, Some(0x0068_638C + 320));
        let wide = sub_469840_upgrade(0xE122_3344, 1, 14, &mut cb);
        assert_eq!(wide.ptr_687b90_bytes, Some(0x0068_6B8C + 640));
        let off0 = sub_469840_upgrade(0xFF_FFFF_00, 1, 15, &mut cb);
        assert_eq!(
            off0.ptr_687b90_bytes,
            Some(0x0068_638C + ((255u32 * 255) >> 11) * 64)
        );
        let gated = sub_469840_upgrade(0xAABB_CCDD, 0, 15, |_, _| panic!("gated"));
        assert_eq!(gated.result, 0xAABB_CCDD);
        assert_eq!(gated.ptr_687b8c_words, None);
        drop(cb);
        assert_eq!(
            calls,
            vec![(701, 0x0046_96D0), (701, 0x0046_96D0), (701, 0x0046_96D0)]
        );
    }

    #[test]
    fn upgrade22_sub_4bf420_queries_rows_and_boxes() {
        let mut state = Sub4bf420Object {
            word_0e: 50,
            word_ee: 100,
            ..Sub4bf420Object::default()
        };
        let mut queries = RefCell::new(Vec::new());
        let result = sub_4bf420_upgrade(0x8800, &mut state, |code, index, obj, ebx| {
            queries.borrow_mut().push((code, index, obj, ebx));
            match (code, index) {
                (4, _) => 10,
                (3, _) => 3,
                (1, i) => [20i32, -5, 7][i as usize] as u32,
                (2, _) => 4,
                (8, _) => 3,
                _ => 999,
            }
        });
        assert_eq!(result, 0);
        assert_eq!(
            *queries.borrow(),
            vec![
                (4, 0, 0x8800, 0),
                (3, 0, 0x8800, 0),
                (1, 0, 0x8800, 0),
                (1, 1, 0x8800, 0),
                (1, 2, 0x8800, 0),
                (2, 0, 0x8800, 0),
                (8, 0, 0x8800, 0),
            ]
        );
        assert_eq!(state.word_58, 3);
        assert_eq!(state.word_6e, 10);
        assert_eq!(state.word_70, 4);
        assert_eq!(state.plan, [20, 0xFFFB, 7, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(state.word_78, 22); // 20 + -5 + 7
        assert_eq!(state.word_28, 100);
        assert_eq!(state.word_26, 50);
        assert_eq!(state.word_2a, 40); // 22 + 18
        assert_eq!(state.word_2c, 40); // 10 * (min(4,3)+1)
        assert_eq!(
            state.rows[0],
            Sub4bf420Row {
                x_7a: 50,
                y_7c: 100,
                w_7e: 20,
                h_80: 10
            }
        );
        assert_eq!(
            state.rows[1],
            Sub4bf420Row {
                x_7a: 50,
                y_7c: 120,
                w_7e: 0xFFFB,
                h_80: 10
            }
        );
        assert_eq!(
            state.rows[2],
            Sub4bf420Row {
                x_7a: 50,
                y_7c: 115,
                w_7e: 7,
                h_80: 10
            }
        );
        assert_eq!(
            state.box_cc,
            Sub4bf420Box {
                top: 50,
                left: 124,
                width: 16,
                height: 16
            }
        );
        assert_eq!(
            state.box_d4,
            Sub4bf420Box {
                top: 79,
                left: 124,
                width: 16,
                height: 16
            }
        );
        let mut st2 = Sub4bf420Object::default();
        let r = sub_4bf420_upgrade(0x8800, &mut st2, |code, _, _, _| match code {
            4 => 2,
            3 => 0,
            1 => 4,
            2 => 0,
            8 => 0,
            _ => 0,
        });
        assert_eq!(r, 0);
        assert_eq!(st2.word_58, 1);
        assert_eq!(st2.word_70, 0);
        assert_eq!(st2.word_2c, 2);
    }

    #[test]
    fn upgrade22_sub_40b6a0_sorts_snapshot_without_touching_live() {
        let mut entries = vec![
            Sub40b6a0Entry {
                object: 0x10,
                key: 5,
            },
            Sub40b6a0Entry {
                object: 0x20,
                key: 1,
            },
            Sub40b6a0Entry {
                object: 0x30,
                key: 4,
            },
            Sub40b6a0Entry {
                object: 0x40,
                key: 2,
            },
        ];
        let before = entries.clone();
        assert_eq!(sub_40b6a0_upgrade(0x30, &mut entries, 4, false), 0x10);
        assert_eq!(entries, before);
        assert_eq!(sub_40b6a0_upgrade(0x10, &mut entries, 4, false), 0x20);
        assert_eq!(sub_40b6a0_upgrade(0x99, &mut entries, 4, false), 0x20);
        assert_eq!(sub_40b6a0_upgrade(0x30, &mut entries, 4, true), 0x40);
        assert_eq!(sub_40b6a0_upgrade(0x10, &mut entries, 4, true), 0x30);
        assert_eq!(sub_40b6a0_upgrade(0x30, &mut entries, 1, false), 0);
        assert_eq!(sub_40b6a0_upgrade(0x30, &mut entries, 0, false), 0);
    }

    #[test]
    fn upgrade22_sub_469170_all_cache_branches() {
        let mut cache = Sub469170Cache::default();
        let mut calls = Vec::new();
        let mut call = |id: u32, value: u32| {
            calls.push((id, value));
            id * 1000 + value
        };
        assert_eq!(sub_469170_upgrade(2, 9, &mut cache, &mut call), 2009);
        assert_eq!(sub_469170_upgrade(1, 5, &mut cache, &mut call), 1005);
        assert_eq!(sub_469170_upgrade(1, 5, &mut cache, &mut call), 1);
        assert_eq!(sub_469170_upgrade(1, 0, &mut cache, &mut call), 1000);
        assert_eq!(sub_469170_upgrade(1, 0, &mut cache, &mut call), 1000);
        for id in [4u32, 13, 14, 15, 21, 104, 106] {
            assert_eq!(
                sub_469170_upgrade(id, 7, &mut cache, &mut call),
                id * 1000 + 7
            );
            assert_eq!(sub_469170_upgrade(id, 7, &mut cache, &mut call), 1);
            assert_eq!(
                sub_469170_upgrade(id, 8, &mut cache, &mut call),
                id * 1000 + 8
            );
        }
        assert_eq!(sub_469170_upgrade(106, 9, &mut cache, &mut call), 106_009);
        cache.id4 = 0;
        assert_eq!(sub_469170_upgrade(106, 10, &mut cache, &mut call), 1);
        assert_eq!(cache.id106, 9);
        assert_eq!(sub_469170_upgrade(106, 9, &mut cache, &mut call), 1);
        assert_eq!(calls.len(), 19);
    }

    #[test]
    fn upgrade22_sub_407ba0_init_increment_and_report_gate() {
        let mut block = Sub407ba0Block::default();
        block.words[9] = 4;
        let init_calls = RefCell::new(Vec::new());
        let report_calls = RefCell::new(Vec::new());
        let extra_calls = RefCell::new(Vec::new());
        let mut c414 = |entity: u32| {
            init_calls.borrow_mut().push(entity);
            0x55
        };
        let mut c415 = |entity: u32| {
            extra_calls.borrow_mut().push(entity);
            0x66
        };
        let mut c407 = |a: u32, b: u32, c: u32, d: u32, e: u32, f: u32| {
            report_calls.borrow_mut().push((a, b, c, d, e, f));
            0x77
        };
        let ret = sub_407ba0_upgrade(
            0x9000, 0x7000, &mut block, 0x1234, false, &mut c414, &mut c415, &mut c407,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(*init_calls.borrow(), vec![0x9000]);
        assert_eq!(*report_calls.borrow(), vec![]);
        assert_eq!(block.words[0], 1);
        assert_eq!(block.words[1], 0x1234);
        assert_eq!(block.words[2], 0x00FF_FFFF);
        assert_eq!(block.words[4], 0x9000);
        assert_eq!(block.words[9], 5);
        assert_eq!(block.words[10], 0);
        assert_eq!(block.words[5], 0);

        block.words[4] = 0x9001;
        block.words[9] = 9;
        let ret = sub_407ba0_upgrade(
            0x9002, 0x7000, &mut block, 0x1234, true, &mut c414, &mut c415, &mut c407,
        );
        assert_eq!(ret, 0x77);
        assert_eq!(*init_calls.borrow(), vec![0x9000, 0x9001]);
        assert_eq!(*extra_calls.borrow(), vec![0x9001]);
        assert_eq!(*report_calls.borrow(), vec![(0, 4, 0, 0x7000, 0, 0)]);
        assert_eq!(block.words[4], 0x9001);
        assert_eq!(block.words[9], 10);
    }

    #[test]
    fn upgrade22_sub_4081d0_entity_gates_and_callbacks() {
        let entity = Sub4081d0Entity {
            pointer: 0x1000,
            field_298: Some(0x2000),
            first_byte_298: 5,
            field_330: 0,
        };
        let mut pre = Vec::new();
        let mut post = Vec::new();
        assert_eq!(
            sub_4081d0_upgrade(
                &entity,
                1,
                0x3000,
                0x4000,
                |x| {
                    pre.push(x);
                    0
                },
                |a, b, c, d, e, f| {
                    post.push((a, b, c, d, e, f));
                    0
                }
            ),
            0x2000
        );
        assert!(pre.is_empty());
        assert!(post.is_empty());
        assert_eq!(
            sub_4081d0_upgrade(
                &entity,
                0,
                0x3000,
                0x4000,
                |_| panic!(),
                |_, _, _, _, _, _| panic!()
            ),
            0x1000
        );
        let entity2 = Sub4081d0Entity {
            field_298: Some(0x2000),
            first_byte_298: 6,
            field_330: 1,
            ..entity
        };
        let ret = sub_4081d0_upgrade(
            &entity2,
            1,
            0x3000,
            0x4000,
            |x| {
                pre.push(x);
                0
            },
            |a, b, c, d, e, f| {
                post.push((a, b, c, d, e, f));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(pre, vec![0x4000]);
        assert_eq!(post, vec![(0, 5, 0, 0x3000, 100, 0)]);
    }

    #[test]
    fn upgrade22_sub_4714c0_distinct_and_registration_tuple() {
        let mut globals = Sub4714c0Globals::default();
        let mut lookups = Vec::new();
        let mut hooks = Vec::new();
        let ret = sub_4714c0_upgrade(
            [0, 0, 0, 0],
            &mut globals,
            |id| {
                lookups.push(id);
                0
            },
            |_, _, _, _, _| panic!("distinct should return 3"),
        );
        assert_eq!(ret, 3);
        assert!(lookups.is_empty());
        assert_eq!(
            sub_4714c0_upgrade(
                [1, 2, 3, 0],
                &mut globals,
                |_| panic!(),
                |_, _, _, _, _| panic!()
            ),
            3
        );
        let ret = sub_4714c0_upgrade(
            [1, 1, 2, 3],
            &mut globals,
            |id| {
                lookups.push(id);
                id + 10
            },
            |eax, edx, ecx, ebx, stack| {
                hooks.push((eax, edx, ecx, ebx, stack));
                0xABC
            },
        );
        assert_eq!(ret, 2);
        assert_eq!(lookups, vec![0x3FD, 0x32E, 0x2FD]);
        assert_eq!(globals.dword_689e74, 0x3FD + 10);
        assert_eq!(globals.dword_689e6c, 0x32E + 10);
        assert_eq!(globals.dword_689e70, 0x2FD + 10);
        assert_eq!(
            hooks,
            vec![(1, 0x0068_9E74, 0x0068_9E6C, 2, [0, 1, 0, 0x0047_13D0])]
        );
        assert_eq!(
            sub_4714c0_upgrade([0, 5, 5, 9], &mut globals, |_| 0, |_, _, _, _, _| 0),
            2
        );
        assert_eq!(
            sub_4714c0_upgrade([0, 0, 5, 9], &mut globals, |id| id, |_, _, _, _, _| 0),
            3
        );
    }

    #[test]
    fn upgrade22_sub_48af50_defaults_and_event_order() {
        let mut state = Sub48af50Object {
            pointer: 0x6000,
            word_64: 77,
            word_62: 66,
            word_60: 0,
            word_58: 0,
            dword_a0: 0,
            dword_a4: 0,
            dword_ac: 0,
            field_136: 0,
            flags_0b: 0x80,
        };
        let log = RefCell::new(Vec::new());
        let mut c460 = |p: u32| log.borrow_mut().push(format!("460 {p}"));
        let mut c690 = |p: u32, v: u32| log.borrow_mut().push(format!("690 {p} {v}"));
        let mut c620 = |p: u32, v: u32| log.borrow_mut().push(format!("620 {p} {v}"));
        let mut c7e0 = |p: u32| log.borrow_mut().push(format!("7e0 {p}"));
        let mut c8190 = |p: u32, v: u32| {
            log.borrow_mut().push(format!("8190 {p} {v}"));
            0x55
        };
        let ret = sub_48af50_upgrade(
            &mut state, &mut c460, &mut c690, &mut c620, &mut c7e0, &mut c8190,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(state.word_64, 0);
        assert_eq!(state.word_62, 0);
        assert_eq!(state.word_60, 3);
        assert_eq!(state.word_58, 280);
        assert_eq!(state.dword_a0, 18);
        assert_eq!(state.dword_a4, 0xFFFF_FFFF);
        assert_eq!(state.dword_ac, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                "460 24576".to_string(),
                "690 24576 1".to_string(),
                "620 24576 1".to_string(),
                "620 24576 0".to_string(),
                "7e0 24576".to_string(),
                "8190 24576 0".to_string(),
            ]
        );

        let mut state2 = Sub48af50Object {
            pointer: 0x7000,
            word_64: 1,
            word_62: 1,
            word_60: 9,
            word_58: 9,
            dword_a0: 9,
            dword_a4: 9,
            dword_ac: 9,
            field_136: 5,
            flags_0b: 0x02,
        };
        let mut nothing = |_: u32| panic!("489460 must be skipped");
        let mut c690 = |_: u32, _: u32| panic!("489690 must be skipped");
        let log2 = RefCell::new(Vec::new());
        let mut c620 = |p: u32, v: u32| log2.borrow_mut().push((p, v));
        let mut c7e0 = |_: u32| {};
        let mut c8190 = |_: u32, _: u32| 0;
        assert_eq!(
            sub_48af50_upgrade(
                &mut state2,
                &mut nothing,
                &mut c690,
                &mut c620,
                &mut c7e0,
                &mut c8190
            ),
            0
        );
        assert_eq!(*log2.borrow(), vec![(0x7000, 1)]);
        assert_eq!(state2.word_60, 9);
    }

    #[test]
    fn upgrade22_sub_488550_alloc_free_and_failure_paths() {
        let mut state = Sub488550State {
            pointer: 0x4000,
            count_84: 3,
            table_e0: 0x100,
        };
        let log = RefCell::new(Vec::new());
        let mut alloc = |tag: u32, size: u32, flags: u32| {
            log.borrow_mut().push(format!("alloc {tag} {size} {flags}"));
            0x200
        };
        let mut free = |ptr: u32| log.borrow_mut().push(format!("free {ptr}"));
        let mut write = |base: u32, idx: u32, val: u32| {
            log.borrow_mut().push(format!("write {base} {idx} {val}"));
        };
        let ret = sub_488550_upgrade(&mut state, &mut alloc, &mut free, &mut write);
        assert_eq!(ret, 0x200);
        assert_eq!(state.table_e0, 0x200);
        assert_eq!(
            *log.borrow(),
            vec![
                "alloc 5858881 12 16".to_string(),
                "free 256".to_string(),
                "write 512 0 0".to_string(),
                "write 512 1 1".to_string(),
                "write 512 2 2".to_string(),
            ]
        );

        let mut state2 = Sub488550State {
            pointer: 0x4000,
            count_84: 0,
            table_e0: 0x100,
        };
        let mut frees = Vec::new();
        let ret = sub_488550_upgrade(
            &mut state2,
            |_, _, _| panic!("no alloc"),
            |p| frees.push(p),
            |_, _, _| panic!("no write"),
        );
        assert_eq!(ret, 0x4000);
        assert_eq!(state2.table_e0, 0);
        assert_eq!(frees, vec![0x100]);

        let mut state3 = Sub488550State {
            pointer: 0x4000,
            count_84: 2,
            table_e0: 0x100,
        };
        let ret = sub_488550_upgrade(
            &mut state3,
            |_, _, _| 0,
            |_| panic!("no free on failure"),
            |_, _, _| panic!("no write on failure"),
        );
        assert_eq!(ret, 0);
        assert_eq!(state3.table_e0, 0x100);
    }

    #[test]
    fn upgrade22_sub_440770_clip_and_duplicate_first_store() {
        let mut state = Sub440770State {
            object_pointer: 0x1234,
            lanes: [0.0; 3],
            parent: [10.0, 10.0, 10.0],
        };
        let mut seen = None;
        let ret = sub_440770_upgrade(&mut state, |s| {
            seen = Some(s.lanes);
            0x99
        });
        assert_eq!(ret, 0x99);
        assert_eq!(seen, Some([-2.5, 1.324, -2.5]));
        assert_eq!(state.lanes, [-2.5, 1.324, -2.5]);

        let mut state2 = Sub440770State {
            object_pointer: 0,
            lanes: [0.0; 3],
            parent: [0.0, 0.0, 0.0],
        };
        sub_440770_upgrade(&mut state2, |_| 0);
        assert_eq!(state2.lanes, [0.5, 0.5, -2.5]);

        let mut state3 = Sub440770State {
            object_pointer: 0,
            lanes: [0.0; 3],
            parent: [0.0, -10.0, 0.0],
        };
        sub_440770_upgrade(&mut state3, |_| 0);
        assert_eq!(state3.lanes, [0.5, -9.5, -2.5]);
    }

    #[test]
    fn upgrade22_sub_402ed0_speed_branch_call_order() {
        let mut state = Sub402ed0State {
            pointer: 0x5000,
            field_5b0: 0,
            field_804: 0,
            byte_807: 0,
            byte_5a9: 0,
        };
        let log = RefCell::new(Vec::new());
        let mut c1670 = |p: u32, a: f32, b: f32| {
            log.borrow_mut()
                .push(format!("1670 {p} {:08x} {:08x}", a.to_bits(), b.to_bits()));
            0x11
        };
        let mut c26b0 = |p: u32, a: u32| {
            log.borrow_mut().push(format!("26b0 {p} {a}"));
            0x22
        };
        let mut c0cf = |p: u32, a: u32| {
            log.borrow_mut().push(format!("0cf {p} {a}"));
            0
        };
        let mut c1630 = |p: u32| {
            log.borrow_mut().push(format!("1630 {p}"));
            2.5
        };
        let ret = sub_402ed0_upgrade(
            &mut state, 100, 0, 0, &mut c1670, &mut c26b0, &mut c0cf, &mut c1630,
        );
        assert_eq!(ret, 0x11);
        assert_eq!(
            *log.borrow(),
            vec!["1670 20480 3f9851ec 00000000".to_string()]
        );
        log.borrow_mut().clear();

        state.field_5b0 = 1;
        let ret = sub_402ed0_upgrade(
            &mut state, 13, 0, 0, &mut c1670, &mut c26b0, &mut c0cf, &mut c1630,
        );
        assert_eq!(ret, 0x22);
        let ret = sub_402ed0_upgrade(
            &mut state, -13, 0, 0, &mut c1670, &mut c26b0, &mut c0cf, &mut c1630,
        );
        assert_eq!(ret, 0x22);

        log.borrow_mut().clear();
        let ret = sub_402ed0_upgrade(
            &mut state, 14, 1, 0, &mut c1670, &mut c26b0, &mut c0cf, &mut c1630,
        );
        assert_eq!(ret, 0x11);
        assert_eq!(
            *log.borrow(),
            vec![
                "0cf 20480 1".to_string(),
                "1670 20480 3f4ccccd 00000000".to_string()
            ]
        );

        log.borrow_mut().clear();
        state.field_804 = 0;
        state.byte_807 = 0x01;
        state.byte_5a9 = 2;
        let ret = sub_402ed0_upgrade(
            &mut state, -14, 0, 1, &mut c1670, &mut c26b0, &mut c0cf, &mut c1630,
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(state.field_804, 2.5f32.to_bits());
        assert_eq!(state.byte_807, 0x01);
        assert_eq!(
            *log.borrow(),
            vec![
                "0cf 20480 1".to_string(),
                "1630 20480".to_string(),
                "0cf 20480 1".to_string(),
            ]
        );
    }

    #[test]
    fn upgrade22_sub_415cd0_play_sequence_and_level_gate() {
        let log = RefCell::new(Vec::new());
        let mut c3420 = |a: u32, b: u32| {
            log.borrow_mut().push(format!("3420 {a} {b}"));
            0
        };
        let mut c32e0 = |a: u32| {
            log.borrow_mut().push(format!("32e0 {a}"));
            0
        };
        let mut c3550 = |a: u32, b: u32, c: u32, d: u32| {
            log.borrow_mut().push(format!("3550 {a} {b} {c} {d}"));
            0
        };
        let mut c3330 = |a: u32, b: u32, c: u32, d: u32| {
            log.borrow_mut().push(format!("3330 {a} {b} {c} {d}"));
            0
        };
        let ret = sub_415cd0_upgrade(
            0x9000, 0, 0, 13, &mut c3420, &mut c32e0, &mut c3550, &mut c3330,
        );
        assert_eq!(ret, 0x9000);
        assert_eq!(
            *log.borrow(),
            vec![
                "3420 79 36864".to_string(),
                "32e0 0".to_string(),
                "3550 0 0 0 14".to_string(),
                "3420 80 36864".to_string(),
                "3330 0 2 0 0".to_string(),
            ]
        );
        log.borrow_mut().clear();
        let mut c32e0_ok = |a: u32| {
            log.borrow_mut().push(format!("32e0 {a}"));
            1
        };
        sub_415cd0_upgrade(
            0x9001,
            1,
            0,
            13,
            &mut c3420,
            &mut c32e0_ok,
            &mut c3550,
            &mut c3330,
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "3420 78 36865".to_string(),
                "32e0 0".to_string(),
                "3420 80 36865".to_string(),
                "3330 0 2 0 0".to_string(),
            ]
        );
        log.borrow_mut().clear();
        let ret = sub_415cd0_upgrade(
            0x9002, 2, 0x55, 14, &mut c3420, &mut c32e0, &mut c3550, &mut c3330,
        );
        assert_eq!(ret, 0x9002);
        assert!(log.borrow().is_empty());
        log.borrow_mut().clear();
        sub_415cd0_upgrade(
            0x9003, 2, 0x55, 0, &mut c3420, &mut c32e0, &mut c3550, &mut c3330,
        );
        assert_eq!(log.borrow()[0], "3420 85 36867");
    }

    #[test]
    fn upgrade22_sub_49cd70_region_zero_copies_and_finalize() {
        let mut region = [0xEEu32; 82];
        let log = RefCell::new(Vec::new());
        let mut lookup = |slot: u32| {
            log.borrow_mut().push(format!("lookup {slot}"));
            0x1111
        };
        let mut load = |args: Sub450b50Args, r: &mut Sub49cd70Region| {
            log.borrow_mut().push(format!("load {:?}", args));
            for i in 7..37 {
                r[i] = 0x1000 + i as u32;
            }
            r[27] = 0x7777;
            0x2222
        };
        let mut finalize = |args: Sub49c670Args, r: &Sub49cd70Region| {
            log.borrow_mut().push(format!("finalize {:?}", args));
            assert_eq!(r[44], 0x1007);
            assert_eq!(r[63], 0x101A);
            assert_eq!(r[64], 0x7777);
            assert_eq!(r[73], 0x1024);
            0x3333
        };
        let ret = sub_49cd70_upgrade(
            1,
            0x10,
            0x20,
            0x30,
            0x40,
            0x5555,
            0x6666,
            &mut region,
            &mut lookup,
            &mut load,
            &mut finalize,
        );
        assert_eq!(ret, 0x3333);
        assert_eq!(region[0], 0);
        assert_eq!(region[6], 0);
        assert_eq!(region[44], 0x1007);
        assert_eq!(region[64], 0x7777);
        assert_eq!(region[74], 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "lookup 48".to_string(),
                "load (64, 21845, 7517256, 7517264, 7517260)".to_string(),
                "finalize (26214, 7517364, 7517556, 7517552, 7517560, 7517564)".to_string(),
            ]
        );
        let mut region2 = [0xEEu32; 82];
        let mut lookup0 = |slot: u32| {
            assert_eq!(slot, 0x10);
            0
        };
        let mut load0 = |args: Sub450b50Args, _: &mut Sub49cd70Region| {
            assert_eq!(args.0, 0x20);
            0
        };
        let mut finalize0 = |_: Sub49c670Args, _: &Sub49cd70Region| 0;
        assert_eq!(
            sub_49cd70_upgrade(
                0,
                0x10,
                0x20,
                0x30,
                0x40,
                0,
                0,
                &mut region2,
                &mut lookup0,
                &mut load0,
                &mut finalize0
            ),
            0
        );
    }

    #[test]
    fn upgrade22_sub_4a5a30_snapshot_restore_and_register_args() {
        let mut rows = vec![[0xEEu8; 32]; 4];
        let original = rows[2];
        let calls = RefCell::new(Vec::new());
        let mut c5700 = |a1: u32, a4: u32, a3: u32, table: &mut [[u8; 32]]| {
            calls.borrow_mut().push(format!("5700 {a1} {a4} {a3}"));
            table[2] = [0xAA; 32];
        };
        let mut c5850 = |a1: u32, a2: u32, ecx: u32, ebx: u32| {
            calls
                .borrow_mut()
                .push(format!("5850 {a1} {a2} {ecx} {ebx}"));
            0x1234_5678
        };
        let ret = sub_4a5a30_upgrade(
            2, 0x11, 0x22, 0x33, 0x44, 0x55, &mut rows, &mut c5700, &mut c5850,
        );
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(rows[2], original);
        assert_eq!(
            *calls.borrow(),
            vec!["5700 2 51 34".to_string(), "5850 2 17 85 68".to_string()]
        );
        assert_eq!(
            sub_4a5a30_upgrade(
                9,
                0,
                0,
                0,
                0,
                0,
                &mut rows,
                |_, _, _, _| panic!(),
                |_, _, _, _| panic!()
            ),
            0
        );
    }

    #[test]
    fn upgrade22_sub_4ce480_register_tuples_and_mixer_globals() {
        let mut globals = Sub4ce480Globals::default();
        let calls = RefCell::new(Vec::new());
        let ret = sub_4ce480_upgrade(
            0xABCD,
            511,
            1,
            &mut globals,
            |a, b, c, d| {
                calls.borrow_mut().push((a, b, c, d));
                a
            },
            |a, b| {
                calls.borrow_mut().push((a, b, 0xEE, 0xEE));
                a * 10 + b
            },
        );
        assert_eq!(ret, 11);
        assert_eq!(
            *calls.borrow(),
            vec![
                (0, 1, 1, 0xABCD),
                (1, 1, 1, 1),
                (2, 1, 0, 0),
                (1, 1, 0xEE, 0xEE),
            ]
        );
        assert_eq!(
            globals,
            Sub4ce480Globals {
                dword_7c3ca8: 1,
                dword_7c3cac: 1,
                dword_7c3d6c: 1,
                dword_7c3dc0: 4,
                dword_7c3db8: 2,
                dword_7c3d78: 1,
                dword_7c3d7c: 1,
                dword_7c3d70: 0,
                dword_7c3d74: 0,
            }
        );
        let mut last = (0u32, 0u32);
        let mut g2 = Sub4ce480Globals::default();
        let ret = sub_4ce480_upgrade(
            0,
            512,
            0,
            &mut g2,
            |_, _, _, _| 0,
            |a, b| {
                last = (a, b);
                99
            },
        );
        assert_eq!(ret, 99);
        assert_eq!(last, (0, 0));
        let mut last = (0u32, 0u32);
        sub_4ce480_upgrade(
            0,
            0,
            0,
            &mut g2,
            |_, _, _, _| 0,
            |a, b| {
                last = (a, b);
                0
            },
        );
        assert_eq!(last, (0, 1));
    }
}
