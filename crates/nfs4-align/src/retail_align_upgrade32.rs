//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Every model below was re-derived from the full x86 instruction stream of
//! the retail function (the generated C listing sometimes drops live register
//! values or folds an x87 branch into an uninitialised local).  The models
//! keep field offsets, constants, call order, callback arguments and both
//! return paths, and each function has a fresh test in this file.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00435080 - racer attitude transform and weighted vector submission
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub435080Racer {
    pub a1: u32,
    /// `*(u32*)a1`: state 0/1 requests the reset callback.
    pub state: u32,
    /// `*(u32*)(a1 + 4)`: second reset argument when `state == 0`.
    pub field4: u32,
    /// `*(u32*)(dword_655B94 + 0x10)`: selects one of 378 1512-byte records.
    pub table_index: u32,
}

/// `*(u32*)a1 <= 1` resets the racer; `state == 0` forwards `[a1 + 4]` and
/// `state == 1` forwards the constant `1`.
pub fn sub_435080_upgrade(
    racer: &Sub435080Racer,
    scales: [f32; 5],
    mut reset: impl FnMut(u32, u32),
    mut transform: impl FnMut(u32, u32) -> [f32; 13],
    mut add_weighted: impl FnMut(f32, f32),
    mut pair_weighted: impl FnMut(f32, f32, f32),
    mut finish: impl FnMut(u32) -> i32,
) -> i32 {
    if racer.state <= 1 {
        let value = if racer.state == 0 { racer.field4 } else { 1 };
        reset(racer.a1, value);
    }
    let record = 0x005e_05b4_u32.wrapping_add(1512_u32.wrapping_mul(racer.table_index));
    // The edx argument is `&dword_5E05B4[378 * index + 45]`, i.e. + 45 * 4.
    let out = transform(racer.a1, record + 0xb4);
    // 0x523520(eax = out[0], out[2], out[6], out[4]; stack = the four globals).
    add_weighted(out[0], scales[0]);
    add_weighted(out[2], scales[1]);
    add_weighted(out[6], scales[2]);
    add_weighted(out[4], scales[3]);
    // 0x5237A0(eax = out[10], edx = out[11], stack = global); then (8, 9).
    pair_weighted(out[10], out[11], scales[4]);
    pair_weighted(out[8], out[9], scales[4]);
    finish(racer.a1)
}

// ---------------------------------------------------------------------------
// 0x00491AA0 - screen-state probe loop and final event sink
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub491aa0Row {
    pub present: bool,
    pub probe_present: bool,
    pub exit_present: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub491aa0Sink {
    pub g_8adbf4: i32,
    pub g_8adbf8: i32,
}

impl Sub491aa0Sink {
    /// `sub_4EC880`: `-1` copies the second slot into both, `-3` leaves both
    /// untouched, and every other value (including `-2`) stores the signed
    /// remainder modulo 9 in the first slot and shifts the old first to the
    /// second slot.
    pub fn feed(&mut self, value: i32) {
        let old_f4 = self.g_8adbf4;
        let old_f8 = self.g_8adbf8;
        if value == -1 {
            self.g_8adbf4 = old_f8;
            self.g_8adbf8 = old_f8;
            return;
        }
        if value == -3 {
            return;
        }
        self.g_8adbf4 = value % 9;
        self.g_8adbf8 = old_f4;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub491aa0Outcome {
    pub result: i32,
    pub sink: Sub491aa0Sink,
}

/// `sub_491AA0`: walks rows with outer index `start = (i32(a1+0x16) >> 16)`
/// while the row's first dword is present.  A present probe returning 1 or 2
/// stops the walk.  Otherwise (when word `a1+0x1A != 100`) row
/// `(start + exit_index) mod` the same table gets its `[20]` exit probe, then
/// `sub_4903A0(a1, 0)` may force result `8`, and a true `sub_480190` takes
/// the `sub_484BD0` result.  The value finally feeds the two-slot sink.
pub fn sub_491aa0_upgrade(
    a1: u32,
    start_index: i32,
    exit_index: i32,
    word_1a: u16,
    rows: &[Sub491aa0Row],
    mut probe: impl FnMut(i32) -> i32,
    mut exit: impl FnMut(i32) -> i32,
    mut gate_4903a0: impl FnMut(u32, i32) -> i32,
    mut home_flag: impl FnMut() -> bool,
    mut home: impl FnMut() -> i32,
    mut sink: Sub491aa0Sink,
) -> Sub491aa0Outcome {
    let mut i = start_index;
    let mut result = 0_i32;
    loop {
        let row = rows.get(i.max(0) as usize);
        if i < 0 || row.is_none() || !row.unwrap().present {
            break;
        }
        let row = row.unwrap();
        if row.probe_present {
            result = probe(i);
            if result == 1 || result == 2 {
                sink.feed(result);
                return Sub491aa0Outcome { result, sink };
            }
        }
        result = 0;
        i += 1;
    }
    if word_1a != 100 {
        let idx = exit_index.wrapping_add(start_index);
        if let Some(row) = rows.get(idx.max(0) as usize) {
            if idx >= 0 && row.exit_present {
                result = exit(idx);
            }
        }
    }
    if gate_4903a0(a1, 0) == 0 {
        result = 8;
    }
    if home_flag() {
        result = home();
    }
    sink.feed(result);
    Sub491aa0Outcome { result, sink }
}

// ---------------------------------------------------------------------------
// 0x00461950 - racer projection, colour refresh and render callbacks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub461950Racer {
    pub id: u32,
    /// `a1 + 0x44c`: projection context passed to `sub_4EDAE0`.
    pub field_44c: u32,
    /// `a1 + 0x330`: second projection context.
    pub field_330: u32,
    /// `a1 + 0x3c0`: written to the sentinel colour `0xFF7F7F7F`.
    pub field_3c0: u32,
    /// `a1 + 0x33c`: receives the first `sub_4F0E00` result.
    pub field_33c: f32,
    /// `a1 + 0xdc`: tested against the double at `0x593B85` (25.0).
    pub field_220: f32,
    /// `a1 + 0x34` and `a1 + 0x8`: first two stack arguments to `sub_4F0E00`.
    pub field_34: u32,
    pub field_8: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub461950Draw {
    pub id: u32,
    pub value_38: u32,
    pub value_44: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub461950Project {
    pub index: i32,
    /// `field_44c + 0x120 + 28 * index`.
    pub ecx: u32,
    /// 0 = first (stored) call, 1 = `[ebp-0x3c]`, 2 = `[ebp-0x60]`.
    pub out_slot: u8,
    pub stack: [u32; 5],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub461950Globals {
    pub mask_f8: bool,
    pub mask_fc: bool,
}

/// `sub_461950`: the first `sub_4EDAE0(a1+0x44c, a4)` controls whether the
/// rest of the function runs.  It writes colour `0xFF7F7F7F`, calls
/// `sub_50D6B0(colour)`, projects index `v` through `sub_4F0E00` (stack
/// arguments `[a1+0x34, a1+8, a2+0x44, a2+0x38, 0]`) and stores the float at
/// `a1+0x33C`, builds the two matrices with `sub_4618D0(a1[0x330])`, then
/// re-projects `a3` and `a5` only when their lookups succeed.  Finally it
/// renders the handle and chooses `sub_461430(a1, a2, result)` when
/// `a1[0x330] != 0` and either flag is set, otherwise calls `sub_461320` when
/// `a1[0xDC] < 25.0`.
pub fn sub_461950_upgrade(
    racer: &mut Sub461950Racer,
    draw: &Sub461950Draw,
    a3: i32,
    a4: i32,
    a5: i32,
    globals: &Sub461950Globals,
    mut lookup: impl FnMut(u32, i32) -> i32,
    mut paint_color: impl FnMut(u32),
    mut project: impl FnMut(Sub461950Project) -> f32,
    mut build_pair: impl FnMut(u32),
    mut render_handle: impl FnMut(u32),
    mut emit_430: impl FnMut(u32, u32, f32),
    mut emit_320: impl FnMut(u32, u32),
) {
    let first = lookup(racer.field_44c, a4);
    if first < 0 {
        return;
    }
    racer.field_3c0 = 0xff7f_7f7f;
    paint_color(racer.field_3c0);
    let stack = [
        racer.field_34,
        racer.field_8,
        draw.value_44,
        draw.value_38,
        0,
    ];
    let ecx = racer
        .field_44c
        .wrapping_add(0x120)
        .wrapping_add(28_u32.wrapping_mul(first as u32));
    let out = project(Sub461950Project {
        index: first,
        ecx,
        out_slot: 0,
        stack,
    });
    racer.field_33c = out;
    build_pair(racer.field_330);
    let second = lookup(racer.field_44c, a3);
    if second >= 0 {
        project(Sub461950Project {
            index: second,
            ecx: racer
                .field_44c
                .wrapping_add(0x120)
                .wrapping_add(28_u32.wrapping_mul(second as u32)),
            out_slot: 1,
            stack,
        });
    }
    let third = lookup(racer.field_44c, a5);
    if third >= 0 {
        project(Sub461950Project {
            index: third,
            ecx: racer
                .field_44c
                .wrapping_add(0x120)
                .wrapping_add(28_u32.wrapping_mul(third as u32)),
            out_slot: 2,
            stack,
        });
    }
    render_handle(racer.id);
    if racer.field_330 != 0 && (globals.mask_f8 || globals.mask_fc) {
        emit_430(racer.id, draw.id, racer.field_33c);
    } else if (racer.field_220 as f64) < 25.0 {
        emit_320(racer.id, draw.id);
    }
}

// ---------------------------------------------------------------------------
// 0x00414C70 - script-stage random voice selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub414c70Event {
    Check413e80(i32),
    Reset413da0(i32, i32),
    Check4132e0(i32),
    Voice413550 {
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
    },
    Voice413a80 {
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
        stack: i32,
    },
    Mode413330 {
        eax: i32,
        edx: i32,
        ebx: i32,
    },
}

/// `sub_414C70`: returns `dword_87EE74 + 3` untouched when it is at least 14.
/// Otherwise an easy-state probe (`413E80`) may issue a zero reset, then
/// either the forced branch or `random % 100 > 50` raises event 41; otherwise
/// it raises 122 and randomly picks 121/120.  The tail always calls
/// `413330(0,1,a1)`, `413DA0(a1,10)` and `413330(0,0,a1)`; the latter's EAX
/// is the function result.
pub fn sub_414c70_upgrade(
    a1: i32,
    dword_87ee74: i32,
    field_5b0_1e8: i32,
    mut probe_3e80: impl FnMut(i32) -> i32,
    mut reset_3da0: impl FnMut(i32, i32),
    mut probe_32e0: impl FnMut(i32) -> i32,
    mut random: impl FnMut() -> u64,
    mut voice_3550: impl FnMut(i32, i32, i32, i32),
    mut voice_3a80: impl FnMut(i32, i32, i32, i32, i32),
    mut mode_3330: impl FnMut(i32, i32, i32) -> i32,
) -> i32 {
    let early = dword_87ee74.wrapping_add(3);
    if early >= 14 {
        return early;
    }
    if probe_3e80(a1) != 0 {
        reset_3da0(a1, 0);
    }
    if probe_32e0(1) != 0 || random() % 100 > 50 {
        voice_3550(0, 1, a1, 41);
    } else {
        voice_3550(0, 1, a1, 122);
        let choice = if random() % 100 <= 50 { 121 } else { 120 };
        voice_3a80(0, 1, a1, choice, field_5b0_1e8);
    }
    let _ = mode_3330(0, 1, a1);
    reset_3da0(a1, 10);
    mode_3330(0, 0, a1)
}

// ---------------------------------------------------------------------------
// 0x0041FB30 - keyboard combo dispatch into the voice/input queue
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub41fb30Globals {
    pub dword_7c3d0c: i32,
    pub dword_7c3cdc: i32,
    pub dword_5aebf4: i32,
    pub dword_5aebf8: i32,
    pub dword_5cea74: i32,
    pub dword_5aec04: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub41fb30Outcome {
    pub returned: i32,
    pub dword_5cea74: i32,
    pub dword_5aec04: i32,
    pub dword_5aebf4: i32,
    pub dword_5aebf8: i32,
    pub emitted: Option<(i32, i32)>,
    pub followed_up: bool,
    pub key_polls: u32,
}

/// `sub_41FB30`: mirrors mode `7C3D0C` into `5AEC04` (1 -> 0, 0 -> 1, other
/// unchanged); `a1 == 2` forces local `a1` to 0 and `5CEA74 = 1`, otherwise
/// `5CEA74 = 0`.  With both `5AEBF4`/`5AEBF8` clear it returns the raw
/// `7C3CDC` value.  Otherwise it polls the keyboard through `sub_54909C`
/// (only the low 16 bits are used), matches the pair `(7C3CDC, a1)` against
/// the four combos `(0,0)&0x808`, `(0,1)&0x804`, `(1,0)&0x802`,
/// `(1,1)&0x801`, calling `sub_549A40(mask ? 0x20800 | bit : -1, -1)`.
/// A negative result clears both enable dwords and is returned; a
/// non-negative result calls `sub_42E560`, polls the keyboard again and
/// returns that second poll.
pub fn sub_41fb30_upgrade(
    a1: i32,
    globals: &mut Sub41fb30Globals,
    mut poll_key: impl FnMut() -> i32,
    mut emit_549a40: impl FnMut(i32, i32) -> i32,
    mut follow_up: impl FnMut(),
    stale_result: i32,
) -> Sub41fb30Outcome {
    if globals.dword_7c3d0c == 1 {
        globals.dword_5aec04 = 0;
    } else if globals.dword_7c3d0c == 0 {
        globals.dword_5aec04 = 1;
    }
    let b = globals.dword_7c3cdc;
    let mut a1_local = a1;
    if a1 == 2 {
        globals.dword_5cea74 = 1;
        a1_local = 0;
    } else {
        globals.dword_5cea74 = 0;
    }
    let mut key_polls = 0_u32;
    let mut followed_up = false;
    let mut emitted = None;
    if globals.dword_5aebf4 == 0 && globals.dword_5aebf8 == 0 {
        return Sub41fb30Outcome {
            returned: b,
            dword_5cea74: globals.dword_5cea74,
            dword_5aec04: globals.dword_5aec04,
            dword_5aebf4: globals.dword_5aebf4,
            dword_5aebf8: globals.dword_5aebf8,
            emitted,
            followed_up,
            key_polls,
        };
    }
    key_polls += 1;
    let key = poll_key();
    let mut result = key;
    let (mask, emit_value) = match (b, a1_local) {
        (0, 0) => (0x808, 0x20808),
        (0, 1) => (0x804, 0x20804),
        (1, 0) => (0x802, 0x20802),
        (1, 1) => (0x801, 0x20801),
        _ => {
            let check = stale_result;
            if check >= 0 {
                follow_up();
                followed_up = true;
                key_polls += 1;
                result = poll_key();
            } else {
                globals.dword_5aebf8 = 0;
                globals.dword_5aebf4 = 0;
            }
            return Sub41fb30Outcome {
                returned: result,
                dword_5cea74: globals.dword_5cea74,
                dword_5aec04: globals.dword_5aec04,
                dword_5aebf4: globals.dword_5aebf4,
                dword_5aebf8: globals.dword_5aebf8,
                emitted,
                followed_up,
                key_polls,
            };
        }
    };
    let eax = if key & mask == mask { emit_value } else { -1 };
    let out = emit_549a40(eax, -1);
    emitted = Some((eax, -1));
    result = out;
    if result >= 0 {
        follow_up();
        followed_up = true;
        key_polls += 1;
        result = poll_key();
    } else {
        globals.dword_5aebf8 = 0;
        globals.dword_5aebf4 = 0;
    }
    Sub41fb30Outcome {
        returned: result,
        dword_5cea74: globals.dword_5cea74,
        dword_5aec04: globals.dword_5aec04,
        dword_5aebf4: globals.dword_5aebf4,
        dword_5aebf8: globals.dword_5aebf8,
        emitted,
        followed_up,
        key_polls,
    }
}

// ---------------------------------------------------------------------------
// 0x004408D0 - AI follow state and vector comparison
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4408d0State {
    pub id: u32,
    pub field_4: u32,
    pub field_4_f8_value: i32,
    pub field_4_5c4: i32,
    pub field_78: i32,
    pub field_c: i32,
    pub field_144: i32,
    pub field_c8: i32,
    pub field_158: i32,
    pub field_15c: i32,
    pub field_14: f32,
    pub field_18: f32,
    pub field_1c: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4408d0Outcome {
    pub result: i32,
    pub field_144: i32,
    pub field_c8: i32,
    pub field_14: f32,
    pub field_18: f32,
    pub field_1c: f32,
}

/// `sub_4408D0`: when `sub_511D90(a1[3])` is true and either table word
/// (`0x64F1A4 + 84*i + 0x4C` for `a1[0x78]` or `*(a1[4]+0xF8)`) passes
/// `sub_43E2A0`, `a1[0x144]` becomes `*(a1[4]+0x5C4) >= 7`.  Then
/// `sub_43F860(*(a1[4]+0xF8), out[3], a1[0x144])` supplies the vector and
/// scalar; a differing old vector triggers `sub_512880(a1[3])`,
/// `sub_440840(a1, &vec, a1[0x158], a1[0x15C])` copies and renders it,
/// `a1[0xC8]` takes the scalar, and `sub_43BB50(a1, &a1[0x14])` +
/// `sub_43F790(a1)` finish (last return is the function result).
pub fn sub_4408d0_upgrade(
    state: &mut Sub4408d0State,
    mut gate_511d90: impl FnMut(i32) -> i32,
    mut table_word_64f1a4: impl FnMut(i32) -> u16,
    mut gate_43e2a0: impl FnMut(u16) -> i32,
    mut make_vector_43f860: impl FnMut(i32, i32) -> ([f32; 3], i32),
    mut redraw_512880: impl FnMut(i32),
    mut copy_440840: impl FnMut(u32, [f32; 3], i32, i32),
    mut verify_43bb50: impl FnMut(u32),
    mut finish_43f790: impl FnMut(u32) -> i32,
) -> Sub4408d0Outcome {
    let mut w = gate_511d90(state.field_c);
    w = if w != 0 { w } else { 0 };
    if w != 0 {
        let first = gate_43e2a0(table_word_64f1a4(state.field_78));
        if first == 0 {
            let second = gate_43e2a0(table_word_64f1a4(state.field_4_f8_value));
            if second != 0 {
                state.field_144 = i32::from(state.field_4_5c4 >= 7);
            }
        } else {
            state.field_144 = i32::from(state.field_4_5c4 >= 7);
        }
    }
    let (vec, scalar) = make_vector_43f860(state.field_4_f8_value, state.field_144);
    if state.field_14 != vec[0] || state.field_18 != vec[1] || state.field_1c != vec[2] {
        redraw_512880(state.field_c);
    }
    copy_440840(state.id, vec, state.field_158, state.field_15c);
    state.field_14 = vec[0];
    state.field_18 = vec[1];
    state.field_1c = vec[2];
    state.field_c8 = scalar;
    verify_43bb50(state.id);
    let result = finish_43f790(state.id);
    Sub4408d0Outcome {
        result,
        field_144: state.field_144,
        field_c8: state.field_c8,
        field_14: state.field_14,
        field_18: state.field_18,
        field_1c: state.field_1c,
    }
}

// ---------------------------------------------------------------------------
// 0x0042CB70 - engine voice volume selection and clamping
// ---------------------------------------------------------------------------

/// `sub_42CB70`: with the voice system disabled (`5AEBF4 == 0`) the original
/// EAX is returned unchanged.  Otherwise the stack argument `a5` is doubled
/// and `v9 = clamp-before-div (limit - a5) * 127 / limit`, where
/// `limit = 0x2710` when mode `7C4BE4 != 0` else `0x15F9`.  Negative results
/// take the engine/voice paths (`sub_42C6F0`, optional `sub_43DED0`, then
/// event 99 -> `sub_42E1F0(0x5CF0BC, 1, v9, a6, 64)`, event 31 with the
/// doubled volume, or generic `sub_42CE90`); non-negative values take the
/// ambient/slider paths (`sub_42CDF0`, `sub_42CA90`, `sub_42C5E0`, clamp and
/// the 46/47/44 special cases) and finally `sub_42CE90`.
pub fn sub_42cb70_upgrade(
    a_result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    dword_5aebf4: i32,
    dword_7c4be4: i32,
    dword_7c4bec: i32,
    dword_5cf0bc: i32,
    mut call_42c6f0: impl FnMut(i32, i32, i32, i32) -> i32,
    mut call_42c5e0: impl FnMut(i32, i32, i32) -> i32,
    mut call_42ca90: impl FnMut(i32, i32) -> i32,
    mut call_42ce90: impl FnMut(i32, i32, i32, i32, i32) -> i32,
    mut call_42cdf0: impl FnMut(i32) -> i32,
    mut call_42e1f0: impl FnMut(i32, i32, i32, i32, i32) -> i32,
    mut call_43ded0: impl FnMut() -> i32,
) -> i32 {
    if dword_5aebf4 == 0 {
        return a_result;
    }
    let a5 = a5.wrapping_mul(2);
    let limit = if dword_7c4be4 == 0 { 0x15f9 } else { 0x2710 };
    let mut v9 = if limit <= a5 {
        0
    } else {
        ((limit - a5).wrapping_mul(127)) / limit
    };
    if a_result < 0 {
        let scaled = (a3.wrapping_mul(127)) / 0x000a_0000;
        let mut clamped = if scaled > 127 { 127 } else { scaled };
        let v10 = call_42c6f0(clamped, a2, 0x000a_0000, a4);
        if v10 == 2 {
            if dword_7c4bec == 1 {
                return 2;
            }
            let r = call_43ded0();
            if r != 1 {
                return r;
            }
        }
        if v10 == 99 {
            return call_42e1f0(dword_5cf0bc, 1, v9, a6, 64);
        }
        if v10 == 31 {
            let mut doubled = ((v9.wrapping_mul(clamped)) / 127).wrapping_mul(2);
            if doubled > 127 {
                doubled = 127;
            }
            let _ = call_42ce90(31, 31, v9, 64, a6);
            return call_42ce90(31, 35, doubled, 64, a6);
        }
        return call_42ce90(31, v10, v9, 64, a6);
    }
    if a3 <= 0 {
        return call_42cdf0(a_result);
    }
    let v10 = call_42ca90(a2, a4);
    let mut v8 = call_42c5e0(a_result, v10, a3);
    if a_result == 8 || a_result == 9 || v10 == 47 || v10 == 46 {
        let scaled = (a3.wrapping_mul(127)) / 0x000a_0000;
        let clamped = if scaled > 127 { 127 } else { scaled };
        v9 = (v9.wrapping_mul(clamped)) / 127;
        if v10 == 46 {
            v8 = v9;
            if v8 > 64 {
                v8 = 64;
            }
        }
    }
    if v10 == 44 {
        v8 -= 60;
        if v8 < 0 {
            v8 = 0;
        }
    }
    call_42ce90(a_result, v10, v9, v8, a6)
}

// ---------------------------------------------------------------------------
// 0x00450590 - replay header probe and strict record validation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub450590State {
    pub dword_679664: u32,
    pub dword_679668: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub450590Probe {
    pub status: i32,
    pub kind: i32,
    pub value: i32,
}

/// `sub_450590` opens two files through `sub_546118` (`"rb"`-like mode 6
/// then 5 after `sub_450120`), validates each through `sub_4535A0` and the
/// five follow-up records (`0,1,2,3,4`).  A mismatch resets that record
/// through `sub_453800(k)` and continues; a failed open closes the other
/// handle.  The fixed acceptance pairs are `(0x80001,0x28)`, `(8,0xA8)`,
/// `(1,0xC)`, `(7,0x22B0)`, `(5,0xAC)`.  `450800` runs on any fatal
/// validation failure; success returns 1.
pub fn sub_450590_upgrade(
    state: &mut Sub450590State,
    mut init: impl FnMut(),
    mut probe_451d70: impl FnMut() -> i32,
    mut probe_451f20: impl FnMut() -> i32,
    mut set_name: impl FnMut(i32, u32),
    mut open: impl FnMut(u32, u32) -> u32,
    mut close: impl FnMut(u32),
    mut parse: impl FnMut(i32) -> Sub450590Probe,
    mut reset: impl FnMut(i32),
    mut alloc_name: impl FnMut(u32, i32) -> i32,
    mut fill_record: impl FnMut(u32) -> (i32, i32),
    mut fail: impl FnMut(),
) -> i32 {
    init();
    if probe_451d70() == 0 {
        return 0;
    }
    if probe_451f20() == 0 {
        return 0;
    }
    set_name(6, 0x67bc70);
    state.dword_679668 = open(0x67bc70, 0x5934c1);
    if state.dword_679668 == 0 {
        close(state.dword_679664);
        state.dword_679664 = 0;
        return 0;
    }
    let p = parse(6);
    if p.status == 0 {
        fail();
        return 0;
    }
    if p.kind != 4 {
        close(state.dword_679664);
        state.dword_679664 = 0;
        close(state.dword_679668);
        state.dword_679668 = 0;
        return 0;
    }
    set_name(5, 0x67bc70);
    state.dword_679664 = open(0x67bc70, 0x5934c4);
    if state.dword_679664 == 0 {
        return 0;
    }
    let p = parse(5);
    if p.status == 0 {
        fail();
        return 0;
    }
    if p.kind != 2 {
        fail();
        return 0;
    }
    set_name(0, 0x67bc70);
    let _ = alloc_name(0x67bc70, 0x5c);
    let _ = fill_record(0x67bc70);
    let p = parse(0);
    if p.status == 0 {
        fail();
        return 0;
    }
    if !(p.kind == 0x80001 && p.value == 0x28) {
        for k in [0, 1, 4, 3, 2] {
            reset(k);
        }
    }
    let p = parse(1);
    if p.status == 0 {
        fail();
        return 0;
    }
    if !(p.kind == 8 && p.value == 0xa8) {
        reset(1);
    }
    let p = parse(2);
    if p.status == 0 {
        fail();
        return 0;
    }
    if !(p.kind == 1 && p.value == 0xc) {
        reset(2);
    }
    let p = parse(3);
    if p.status == 0 {
        fail();
        return 0;
    }
    if !(p.kind == 7 && p.value == 0x22b0) {
        reset(3);
    }
    let p = parse(4);
    if p.status == 0 {
        fail();
        return 0;
    }
    if !(p.kind == 5 && p.value == 0xac) {
        reset(4);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0043C490 - race start eligibility gate
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub43c490Target {
    pub field6: u8,
    pub flags_1f8: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub43c490Input {
    pub dword_853b64: i32,
    pub dword_853b5c: i32,
    pub dword_7c4bec: i32,
    pub dword_7c4be4: i32,
    pub dword_828fcc: i32,
    pub table_661968: [i32; 2],
}

/// `sub_43C490`: the clock (`853B64 - 0xC0 <= 853B5C`), the selected slot
/// (`a1 & 1` only in mode `7C4BEC == 1`, else 0), the located target
/// (`field6 != 0`, bit 1 of `flags_1F8` clear), mode `7C4BE4 != 2`,
/// `661968[slot]` not in 1..=3 and `828FCC == 0` all gate the result.
/// `sub_43DED0(slot)` supplies a kind in 1..=6 (which returns 1), unless the
/// slot's `661950` object is non-null and starts with 19, in which case the
/// kind is replaced by `*(660E88[slot] + 0x170)`.
pub fn sub_43c490_upgrade(
    a1: u8,
    input: &Sub43c490Input,
    mut locate_43c610: impl FnMut(i32) -> Option<Sub43c490Target>,
    mut kind_43ded0: impl FnMut(i32) -> i32,
    mut slot_override: impl FnMut(i32) -> (Option<i32>, Option<i32>),
) -> i32 {
    if input.dword_853b64.wrapping_sub(0xc0) > input.dword_853b5c {
        return 0;
    }
    let v2 = if input.dword_7c4bec == 1 {
        i32::from(a1 & 1)
    } else {
        0
    };
    let Some(target) = locate_43c610(v2) else {
        return 0;
    };
    if target.field6 == 0 || target.flags_1f8 & 2 != 0 {
        return 0;
    }
    if input.dword_7c4be4 == 2 {
        return 0;
    }
    if matches!(input.table_661968[v2 as usize], 1 | 2 | 3) {
        return 0;
    }
    if input.dword_828fcc != 0 {
        return 0;
    }
    let mut v3 = kind_43ded0(v2);
    let (slot, replacement) = slot_override(v2);
    if slot == Some(19) {
        if let Some(r) = replacement {
            v3 = r;
        }
    }
    i32::from((1..=6).contains(&v3))
}

// ---------------------------------------------------------------------------
// 0x0042EDE0 - per-racer voice loop, reload timers and gain staging
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub42ede0State {
    pub active: Vec<u32>,
    pub voice_present: Vec<u32>,
    pub counter: Vec<u32>,
    pub reload_low: Vec<i32>,
    pub reload_high: Vec<i32>,
    pub handles: Vec<u32>,
    pub dword_7c3d00: i32,
    pub voice_global_5aec04: bool,
}

/// `sub_42EDE0` returns its index unchanged when `active[idx] == 0`.
/// Otherwise it advances `counter[idx]`; a missing voice reloads
/// `reload_high = random % 60 + 120` on equality with `reload_low` (calling
/// `42E940` and `42E9C0`), and a present voice reloads
/// `reload_low = random % 120 + 240` on equality with `reload_high`
/// (calling `42EBA0` and `42E8C0`).  It then clamps
/// `((a2 * 64) / 65536)` to 0..=127, computes the gain
/// `(a2 * (reload_high == -1 ? 63 : 85) * 7C3D00) >> 14`, calls
/// `54B19C(handle)`, `54ADF0(handle, gain)` and finally
/// `54B1D0(handle, flag ? ecx_arg : 0, 0)`, returning its result.
pub fn sub_42ede0_upgrade(
    idx: i32,
    a2: i32,
    ecx_arg: i32,
    state: &mut Sub42ede0State,
    mut on_low: impl FnMut(i32),
    mut after_low: impl FnMut(i32),
    mut on_high: impl FnMut(i32),
    mut after_high: impl FnMut(i32),
    mut random: impl FnMut() -> u64,
    mut call_54b19c: impl FnMut(u32),
    mut call_54adf0: impl FnMut(u32, i32),
    mut call_54b1d0: impl FnMut(u32, i32, i32) -> i32,
) -> i32 {
    let i = idx as usize;
    if state.active[i] == 0 {
        return idx;
    }
    if state.voice_present[i] == 0 {
        state.counter[i] = state.counter[i].wrapping_add(1);
        if state.counter[i] as i32 == state.reload_low[i] {
            on_low(idx);
            let r = random();
            state.reload_high[i] = (r % 60) as i32 + 120;
            after_low(idx);
        }
    } else {
        state.counter[i] = state.counter[i].wrapping_add(1);
        if state.counter[i] as i32 == state.reload_high[i] {
            on_high(idx);
            let r = random();
            state.reload_low[i] = (r % 120) as i32 + 240;
            after_high(idx);
        }
    }
    let mut v8 = ((i64::from(a2) * 64) / 65536) as i32;
    if v8 < 0 {
        v8 = 0;
    }
    if v8 > 127 {
        v8 = 127;
    }
    let v4 = if idx == 4 {
        0x10
    } else if idx == 5 {
        0x11
    } else {
        idx + 0x1b
    };
    let handle = state.handles[v4 as usize];
    call_54b19c(handle);
    let gain = if state.reload_high[i] == -1 {
        a2.wrapping_mul(63).wrapping_mul(state.dword_7c3d00) >> 14
    } else {
        a2.wrapping_mul(85).wrapping_mul(state.dword_7c3d00) >> 14
    };
    call_54adf0(handle, gain);
    let arg = if state.voice_global_5aec04 {
        ecx_arg
    } else {
        0
    };
    call_54b1d0(handle, arg, 0)
}

// ---------------------------------------------------------------------------
// 0x00414B30 - failing-state voice handoff
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub414b30Input {
    pub dword_87ee74: i32,
    pub slot_6c8: u32,
    pub voice_1e8: i32,
}

/// `sub_414B30`: returns `dword_87EE74 + 4` when at least 14.  Otherwise it
/// marks `word_5CCE00[2 * a1[0x6C8]] = 0xFFFF`, calls `413E80(a1)`,
/// `413A80(0, 1, a1, 36, a1[0x5B0][0x1E8])`, `41D060(a1)`,
/// `413F90(1, &value, a1)`, `413330(0, 1, a1)`.  If `87EE74 + 3 >= 14` it
/// only calls `413DA0(a1, 1)`; otherwise it calls `413EF0(1)`, `413F20(a1)`,
/// then `413A80(0, 0, a1, 38 or 123, voice)` depending on `4132E0(1)`, and
/// when `random % 100 > 50` calls `413F90(0, &value, a1)`.  Both paths finish
/// with `413330(0, 0, a1)` whose EAX is returned.
pub fn sub_414b30_upgrade(
    a1: u32,
    input: &Sub414b30Input,
    word_5cce00: &mut [u16],
    mut probe_413e80: impl FnMut(u32) -> i32,
    mut voice_413a80: impl FnMut(i32, i32, u32, i32, i32),
    mut get_41d060: impl FnMut(u32) -> i32,
    mut flag_413f90: impl FnMut(i32, i32, u32),
    mut mode_413330: impl FnMut(i32, i32, u32) -> i32,
    mut reset_413da0: impl FnMut(u32, i32),
    mut set_413ef0: impl FnMut(i32),
    mut set_413f20: impl FnMut(u32),
    mut probe_4132e0: impl FnMut(i32) -> i32,
    mut random: impl FnMut() -> u64,
) -> i32 {
    let early = input.dword_87ee74.wrapping_add(4);
    if early >= 14 {
        return early;
    }
    word_5cce00[2 * input.slot_6c8 as usize] = 0xffff;
    let _ = probe_413e80(a1);
    voice_413a80(0, 1, a1, 0x24, input.voice_1e8);
    let value = get_41d060(a1);
    flag_413f90(1, value, a1);
    let _ = mode_413330(0, 1, a1);
    if input.dword_87ee74.wrapping_add(3) >= 14 {
        reset_413da0(a1, 1);
    } else {
        set_413ef0(1);
        set_413f20(a1);
        let choice = if probe_4132e0(1) != 0 { 0x26 } else { 0x7b };
        voice_413a80(0, 0, a1, choice, input.voice_1e8);
        if random() % 100 > 50 {
            flag_413f90(0, value, a1);
        }
    }
    mode_413330(0, 0, a1)
}

// ---------------------------------------------------------------------------
// 0x00464480 - save-slot load orchestration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub464480Outcome {
    pub returned: i32,
    pub buffer_12: [i32; 11],
    pub value_15: i32,
    pub value_16: i32,
    pub bytes_26_29: [u8; 4],
    pub value_8: i32,
    pub completed: bool,
}

/// `sub_464480` loads save-slot `a2` for `a1`: `4734F0(a2)` (unused result),
/// `475E50(a2)` -> converted to `-(double)`, `476B80(a1, -value)`; `-1`
/// aborts with 0.  It fills the 11-dword buffer through `451890(a1)`, reads
/// `*472920(a2)` into `v15`, runs `452170(buffer, v15, &value)` (EBX points
/// at the value) and `473180(a2, 0)` -> `v16`, `473250(a2, v16, ...)` writes
/// the four-byte record, `451320(&value)`, `4509D0()`, `477220()`,
/// `5057A0()`, and returns 1.
pub fn sub_464480_upgrade(
    a1: u32,
    a2: u32,
    mut f_4734f0: impl FnMut(u32) -> i32,
    mut f_475e50: impl FnMut(u32) -> i32,
    mut f_476b80: impl FnMut(u32, f32) -> i32,
    mut f_451890: impl FnMut(u32, &mut [i32; 11]) -> i32,
    mut f_472920: impl FnMut(u32) -> i32,
    mut f_452170: impl FnMut(&mut [i32; 11], i32, &mut i32) -> i32,
    mut f_473180: impl FnMut(u32, i32) -> i32,
    mut f_49f820: impl FnMut(f32),
    mut f_530080: impl FnMut(i32) -> u32,
    mut f_545e80: impl FnMut(u32, i32, f32),
    mut f_481a00: impl FnMut(),
    mut f_473250: impl FnMut(u32, i32, &mut [u8; 4]),
    mut f_451320: impl FnMut(i32),
    mut f_4509d0: impl FnMut(),
    mut f_477220: impl FnMut(),
    mut f_5057a0: impl FnMut(),
) -> Sub464480Outcome {
    let _ = f_4734f0(a2);
    let loaded = f_475e50(a2);
    let v13 = f_476b80(a1, -(loaded as f32));
    if v13 == -1 {
        return Sub464480Outcome {
            returned: 0,
            buffer_12: [0; 11],
            value_15: 0,
            value_16: 0,
            bytes_26_29: [0; 4],
            value_8: 0,
            completed: false,
        };
    }
    let mut buffer = [0_i32; 11];
    let _ = f_451890(a1, &mut buffer);
    let value_15 = f_472920(a2);
    let mut value_8 = 0_i32;
    let _ = f_452170(&mut buffer, value_15, &mut value_8);
    let value_16 = f_473180(a2, 0);
    let progress = f_475e50(a2);
    f_49f820(progress as f32);
    let s16e = f_530080(0x16e);
    f_545e80(s16e, 0x593de3, progress as f32);
    let _ = f_530080(0x32e);
    let _ = f_530080(0x2fd);
    f_481a00();
    let mut bytes = [0_u8; 4];
    f_473250(a2, value_16, &mut bytes);
    f_451320(value_8);
    f_4509d0();
    f_477220();
    f_5057a0();
    Sub464480Outcome {
        returned: 1,
        buffer_12: buffer,
        value_15,
        value_16,
        bytes_26_29: bytes,
        value_8,
        completed: true,
    }
}

// ---------------------------------------------------------------------------
// 0x00415970 - starting grid voice pairs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub415970Racer {
    pub slot: i32,
    pub racer_6c8: i32,
}

/// `sub_415970` selects the race start offset from `dword_5CCE24`
/// (`0 -> 5CCDFC + 25`, `1 -> 5CCDFC + 17`, other modes reuse the stale
/// local), calls `5251C0(0)` and then emits two grids of `413550` events.
/// With `4132E0(1)` true it uses the `a1` context only, carries 34/33 and a
/// single `413F90(1, value, a1)`; otherwise it uses the `a1`/`a2` crossed
/// slots with 34/33/116 and also calls `413EF0`/`413F20`? (not in this
/// function: only the probe changes the grid).  Every branch returns the
/// EAX of the final `413550`.
pub fn sub_415970_upgrade(
    a1: Sub415970Racer,
    a2: Sub415970Racer,
    dword_5cce24: i32,
    dword_5ccdfc: i32,
    stale_v7: i32,
    mut call_5251c0: impl FnMut(i32),
    mut probe_4132e0: impl FnMut(i32) -> i32,
    mut emit_413550: impl FnMut(i32, i32, u32, i32) -> i32,
    mut get_41d060: impl FnMut(u32) -> i32,
    mut flag_413f90: impl FnMut(i32, i32, i32),
    mut mode_413330: impl FnMut(i32, i32, i32),
) -> i32 {
    let v7 = if dword_5cce24 == 0 {
        dword_5ccdfc + 25
    } else if dword_5cce24 == 1 {
        dword_5ccdfc + 17
    } else {
        stale_v7
    };
    call_5251c0(0);
    let a1_id = 1_i32; // opaque context marker; only used to distinguish records
    let a2_id = 2_i32;
    if probe_4132e0(1) != 0 {
        let _ = emit_413550(0, 1, a1_id as u32, a2.racer_6c8 + v7);
        let _ = emit_413550(0, 1, a1_id as u32, 34);
        let value = get_41d060(a1_id as u32);
        flag_413f90(1, value, a1_id);
        mode_413330(0, 1, a1_id);
        let _ = emit_413550(0, 1, a2_id as u32, a1.racer_6c8 + v7);
        emit_413550(0, 1, a2_id as u32, 33)
    } else {
        let _ = emit_413550(0, 1, a1_id as u32, a1.racer_6c8 + v7);
        let _ = emit_413550(0, 1, a1_id as u32, a2.racer_6c8 + 0x6c + dword_5ccdfc);
        let _ = emit_413550(0, 1, a1_id as u32, 34);
        let value = get_41d060(a1_id as u32);
        flag_413f90(1, value, a1_id);
        mode_413330(0, 1, a1_id);
        let _ = emit_413550(0, 1, a2_id as u32, a1.racer_6c8 + v7);
        let _ = emit_413550(0, 1, a2_id as u32, 33);
        emit_413550(0, 1, a2_id as u32, 116)
    }
}

// ---------------------------------------------------------------------------
// 0x00464670 - loading progress string and message box
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub464670Dialog {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub stack: [u32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub464670Outcome {
    pub returned: i32,
    pub dword_6822a0: u32,
    pub dword_6822a4: i32,
    pub dword_6822a8: i32,
    pub dword_6822ac: u32,
    pub dword_6822b0: u32,
}

/// `sub_464670` compares `475E50(*(68BFD4))` with `476BF0(*(7C4B80))`.
/// If the first is smaller it builds string `0x1AE` into `dword_6822A0`,
/// calls `481E40(1, 0)` and returns 0.  Otherwise it uses string `0x16D`,
/// `473580(*(68BFD4), 0x6822B8)` -> `(6822A4, 6822A8)`, reloads the
/// progress, formats it via `49F820` into a 32-byte buffer, fetches string
/// `0x16E` with that buffer, formats through `545E80` with format `0x593DE3`,
/// fetches `0x32E`/`0x2FD` into `6822AC`/`6822B0`, then calls
/// `481A00(3, 0x6822A0, 0x6822AC, 2, 0, 0, 0, 0x464600)` and returns 0.
pub fn sub_464670_upgrade(
    a1: i32,
    mut f_475e50: impl FnMut(u32) -> i32,
    mut f_476bf0: impl FnMut(u32) -> f32,
    mut text_530080: impl FnMut(i32, Option<u32>) -> u32,
    mut f_473580: impl FnMut(u32, u32) -> (i32, i32),
    mut f_49f820: impl FnMut(f32, &mut [u8; 32]),
    mut f_545e80: impl FnMut(u32, u32, u32),
    mut f_481e40: impl FnMut(i32, i32),
    mut f_481a00: impl FnMut(Sub464670Dialog),
) -> Sub464670Outcome {
    let mut out = Sub464670Outcome {
        returned: 0,
        ..Sub464670Outcome::default()
    };
    let loaded = f_475e50(0x68bfd4);
    let compare = f_476bf0(0x7c4b80);
    if compare < loaded as f32 {
        out.dword_6822a0 = text_530080(0x1ae, None);
        f_481e40(1, 0);
        return out;
    }
    out.dword_6822a0 = text_530080(0x16d, None);
    let (a, b) = f_473580(0x68bfd4, 0x6822b8);
    out.dword_6822a4 = a;
    out.dword_6822a8 = b;
    let progress = f_475e50(0x68bfd4) as f32;
    let mut buffer = [0_u8; 32];
    f_49f820(progress, &mut buffer);
    let text = text_530080(0x16e, Some(1));
    f_545e80(out.dword_6822a0, 0x593de3, text);
    out.dword_6822ac = text_530080(0x32e, None);
    out.dword_6822b0 = text_530080(0x2fd, None);
    f_481a00(Sub464670Dialog {
        eax: 3,
        edx: 0x6822a0,
        ecx: 0x6822ac,
        ebx: 2,
        stack: [0, 0, 0, 0x464600],
    });
    out
}

// ---------------------------------------------------------------------------
// 0x0048A910 - list scroll cursor with wrapped word counters
// ---------------------------------------------------------------------------

/// The retail object keeps 16-bit counters at `0x5E`, `0x60`, `0x62`, `0x64`;
/// the signed high half of each pair is `(i32 at offset) >> 16`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub48a910State {
    pub words_5c: [u16; 8],
}

impl Default for Sub48a910State {
    fn default() -> Self {
        Self { words_5c: [0; 8] }
    }
}

impl Sub48a910State {
    fn word(&self, off: usize) -> u16 {
        self.words_5c[(off - 0x5c) / 2]
    }
    fn set_word(&mut self, off: usize, value: u16) {
        self.words_5c[(off - 0x5c) / 2] = value;
    }
    fn hi16(&self, off: usize) -> i32 {
        let lo = u32::from(self.word(off));
        let hi = u32::from(self.word(off + 2));
        (((hi << 16) | lo) as i32) >> 16
    }
}

/// `sub_48A910` updates the two scroll counters:
/// when `488370(a1) == 0` it increments the word at `0x62` and, if the
/// signed high half of the `0x60` pair is greater than `487C50(a1) - hi(0x5E)`,
/// clamps `0x62` to `487C50(a1) - word(0x60)` (and zeroes it if hi(0x60) is
/// negative), then calls `48A8A0(a1)`.  The non-zero branch instead increments
/// `0x64`, clamps it against `487C50 - 1`, and enters the `0x62` update only
/// when `hi(0x62) > hi(0x60) + hi(0x5E) - 1`.  `a3 == 0` triggers
/// `48A740(a1)`, and the return value is always `a2`.
pub fn sub_48a910_upgrade(
    a1: u32,
    a2: i32,
    a3: i32,
    state: &mut Sub48a910State,
    mut probe_488370: impl FnMut(u32) -> i32,
    mut size_487c50: impl FnMut(u32) -> i32,
    mut call_48a8a0: impl FnMut(u32),
    mut call_48a740: impl FnMut(u32),
) -> i32 {
    if probe_488370(a1) != 0 {
        let w = state.word(0x64).wrapping_add(1);
        state.set_word(0x64, w);
        if state.hi16(0x62) > size_487c50(a1) - 1 {
            let v = (size_487c50(a1) - 1) as u16;
            state.set_word(0x64, v);
        }
        if state.hi16(0x62) > state.hi16(0x60) + state.hi16(0x5e) - 1 {
            let w = state.word(0x62).wrapping_add(1);
            state.set_word(0x62, w);
            let e = size_487c50(a1) - state.hi16(0x5e);
            if state.hi16(0x60) > e {
                let v = (size_487c50(a1) - i32::from(state.word(0x60))) as u16;
                state.set_word(0x62, v);
            }
            if state.hi16(0x60) < 0 {
                state.set_word(0x62, 0);
            }
        }
    } else {
        let w = state.word(0x62).wrapping_add(1);
        state.set_word(0x62, w);
        if state.hi16(0x60) > size_487c50(a1) - state.hi16(0x5e) {
            let v = (size_487c50(a1) - i32::from(state.word(0x60))) as u16;
            state.set_word(0x62, v);
        }
        if state.hi16(0x60) < 0 {
            state.set_word(0x62, 0);
        }
        call_48a8a0(a1);
    }
    if a3 == 0 {
        call_48a740(a1);
    }
    a2
}

// ---------------------------------------------------------------------------
// 0x00402C40 - near-track gate and speed multiplier
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub402c40Racer {
    pub id: u32,
    pub field_1456: u32,
    pub field_1460: u32,
    pub field_1460_first: i32,
    pub field_1456_flags_1f8: u8,
    pub field_1456_5f4: i32,
    pub field_1449: u8,
    pub field_804: f32,
    pub field_807: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub402c40Globals {
    pub dword_5cb41c: i32,
    pub dword_5cb424: i32,
    pub dword_7c4cf0: i32,
    pub dword_7c4cf8: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub402c40Outcome {
    pub returned: u32,
    pub field_804: f32,
    pub field_807: u8,
}

/// `sub_402C40`: missing `1456`/`1460` objects fall through to
/// `401670(a1, 1.19f, 0.0)`; first-dword `2` and `|5CB41C| <= 13` go to
/// `4026B0(a1, 1)`.  Otherwise it calls `40CF60(a2, 1)`, returns
/// `401670(a1, 0.8f, 0.0)` when `5CB424 != 0`, or computes
/// `a1[0x804] = 401630(a1)`, calls `40CF60` again, XORs bit 0x80 of
/// `a1[0x807]` for each of `7C4CF0` and `field_1449 & 2`, and when
/// `7C4CF8` is set, `1456[0x1F8] & 4 != 0` and `1456[0x5F4] == 0`, multiplies
/// `a1[0x804]` by double `0.8` and returns `a1`.  Otherwise it returns the
/// `1456` pointer (with `7C4CF8` set) or `a1`.
pub fn sub_402c40_upgrade(
    racer: &mut Sub402c40Racer,
    a2: i32,
    globals: &Sub402c40Globals,
    mut call_401670: impl FnMut(u32, f32, f32) -> u32,
    mut call_4026b0: impl FnMut(u32, i32) -> u32,
    mut call_40cf60: impl FnMut(i32, i32),
    mut call_401630: impl FnMut(u32) -> f32,
) -> Sub402c40Outcome {
    if racer.field_1456 == 0 || racer.field_1460 == 0 {
        return Sub402c40Outcome {
            returned: call_401670(racer.id, f32::from_bits(0x3f98_51ec), 0.0),
            field_804: racer.field_804,
            field_807: racer.field_807,
        };
    }
    if racer.field_1460_first == 2 {
        return Sub402c40Outcome {
            returned: call_4026b0(racer.id, 1),
            field_804: racer.field_804,
            field_807: racer.field_807,
        };
    }
    let d = globals.dword_5cb41c;
    let v2 = if d <= 0 { -d } else { d };
    if v2 <= 13 {
        return Sub402c40Outcome {
            returned: call_4026b0(racer.id, 1),
            field_804: racer.field_804,
            field_807: racer.field_807,
        };
    }
    call_40cf60(a2, 1);
    if globals.dword_5cb424 != 0 {
        return Sub402c40Outcome {
            returned: call_401670(racer.id, f32::from_bits(0x3f4c_cccd), 0.0),
            field_804: racer.field_804,
            field_807: racer.field_807,
        };
    }
    let value = call_401630(racer.id);
    racer.field_804 = value;
    call_40cf60(a2, 1);
    if globals.dword_7c4cf0 != 0 {
        racer.field_807 ^= 0x80;
    }
    if racer.field_1449 & 2 != 0 {
        racer.field_807 ^= 0x80;
    }
    let mut returned = racer.id;
    if globals.dword_7c4cf8 != 0 {
        returned = racer.field_1456;
        if racer.field_1456_flags_1f8 & 4 != 0 && racer.field_1456_5f4 == 0 {
            racer.field_804 = (f64::from(value) * 0.8) as f32;
            returned = racer.id;
        }
    }
    Sub402c40Outcome {
        returned,
        field_804: racer.field_804,
        field_807: racer.field_807,
    }
}

// ---------------------------------------------------------------------------
// 0x0048B720 - main-menu effects table and wide/narrow variant
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub48b720State {
    pub dword_728cd0: u32,
    pub dword_728b3c: [u32; 24],
    pub dword_728b9c: [u32; 24],
    pub dword_728cc4: i32,
    pub dword_728cc8: i32,
    pub dword_728ccc: i32,
    pub dword_728b10: i32,
    pub dword_728bfc: [u32; 10],
}

/// `sub_48B720`: in wide mode (`7C4BEC == 1`) copies 0x60 bytes from
/// `7C3DC8` into `728B3C` and from `7C3E28` into `728B9C`; otherwise it
/// copies `7C3D68` only.  `487880` fills a 69-dword probe whose second dword
/// gives `728CC4 = (value < 512)`.  `472EA0` maps both `7C4B40` and `7C4B94`
/// into `728CC8`/`728CCC`.  In wide mode `728B10 = 1`, `48B890(1,a1)` runs
/// and 0x28 bytes of its `728B14` record are copied to `728BFC`; then
/// `728B10 = 0` and `48B890(0,a1)` runs.  Finally `47EE80(a1, 0x5966F0)`
/// returns a record whose `[0x58]` string receives `sprintf` with format
/// `0x5966FC` (wide) or `0x596701` (narrow), followed by `4AB490(record)`.
pub fn sub_48b720_upgrade(
    a1: u32,
    wide: bool,
    src_first: &[u32; 24],
    src_second: Option<&[u32; 24]>,
    dword_7c4b40: u32,
    dword_7c4b94: u32,
    state: &mut Sub48b720State,
    mut probe_487880: impl FnMut() -> i32,
    mut map_472ea0: impl FnMut(u32) -> i32,
    mut call_48b890: impl FnMut(i32, u32) -> [u32; 10],
    mut find_47ee80: impl FnMut(u32, u32) -> u32,
    mut sprintf_545e80: impl FnMut(u32, u32),
    mut call_4ab490: impl FnMut(u32),
) -> i32 {
    state.dword_728cd0 = a1;
    state.dword_728b3c = *src_first;
    if wide {
        if let Some(s) = src_second {
            state.dword_728b9c = *s;
        }
    }
    state.dword_728cc4 = i32::from(probe_487880() < 512);
    state.dword_728cc8 = map_472ea0(dword_7c4b40);
    state.dword_728ccc = map_472ea0(dword_7c4b94);
    if wide {
        state.dword_728b10 = 1;
        state.dword_728bfc = call_48b890(1, a1);
    }
    state.dword_728b10 = 0;
    let _ = call_48b890(0, a1);
    let v5 = find_47ee80(a1, 0x5966f0);
    let fmt = if wide { 0x5966fc } else { 0x596701 };
    sprintf_545e80(v5, fmt);
    call_4ab490(v5);
    0
}

// ---------------------------------------------------------------------------
// 0x004648B0 - car menu callback installation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4648b0State {
    pub g1_flags: u8,
    pub g2_flags: u8,
    pub g3_flags: u8,
    pub dword_682308: u32,
    pub dword_682310_nonzero: bool,
}

/// `sub_4648B0`: clears bit 0x80 of `*(5B25E0+8)`, sets it on
/// `*(5B25FC+8)`, and swaps those bits when `8287C0 & 1` is set.  It installs
/// `0x464670` at `[47EE80(a1, "CarBuyButton")+0x84]`, calls
/// `4481B0(obj,1)` and installs `0x541270` at `+0x10C` on the
/// `"CarSelectObj3D_5"` object, and `0x464550` at `+0x84` on
/// `"CarColorChange_3"`.  `450FC0(1, 0x7C4B80, &v11, 0)` yields `v11`;
/// `*(5B266C+8)` gets 0x80 unless `682310 != 0`.  On `v11 == 0` it fetches
/// string 0xFB into `682308`, calls `481E40(1,0)`, `464850()`, then
/// `5057C0()`; always `4647A0(a1)` and `476B20()`; returns 0.
pub fn sub_4648b0_upgrade(
    a1: u32,
    dword_8287c0: u8,
    state: &mut Sub4648b0State,
    mut find_47ee80: impl FnMut(u32, u32) -> u32,
    mut store_u32: impl FnMut(u32, u32, u32),
    mut call_4481b0: impl FnMut(u32, i32),
    mut call_450fc0: impl FnMut(i32, u32, &mut i32),
    mut text_530080: impl FnMut(i32, u32, i32) -> u32,
    mut call_481e40: impl FnMut(i32, i32),
    mut call_464850: impl FnMut(),
    mut call_5057c0: impl FnMut(),
    mut call_4647a0: impl FnMut(u32),
    mut call_476b20: impl FnMut(),
) -> i32 {
    state.g1_flags &= !0x80;
    state.g2_flags |= 0x80;
    if dword_8287c0 & 1 != 0 {
        state.g1_flags |= 0x80;
        state.g2_flags &= !0x80;
    }
    let obj = find_47ee80(a1, 0x593dea);
    store_u32(obj, 0x84, 0x464670);
    let obj = find_47ee80(a1, 0x593df9);
    call_4481b0(obj, 1);
    store_u32(obj, 0x10c, 0x541270);
    let obj = find_47ee80(a1, 0x593e0c);
    store_u32(obj, 0x84, 0x464550);
    let mut v11 = 1_i32;
    call_450fc0(1, 0x7c4b80, &mut v11);
    state.g3_flags |= 0x80;
    if state.dword_682310_nonzero {
        state.g3_flags &= !0x80;
    }
    if v11 == 0 {
        state.dword_682308 = text_530080(0xfb, 0x682308, 0x400);
        call_481e40(1, 0);
        call_464850();
        call_5057c0();
    }
    call_4647a0(a1);
    call_476b20();
    0
}

// ---------------------------------------------------------------------------
// 0x00406D70 - steering angle to grid-node heading error
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub406d70Racer {
    pub id: u32,
    pub field_19c: f32,
    pub field_144: u32,
    pub field_f8: i32,
    pub field_8: f32,
    pub field_10: f32,
    pub field_2a4: f32,
}

/// `sub_406D70`: `v3 = |a1[0x19C]|`.  When `a1[0x144] == 0` and
/// `v3 < 17.8812` it calls `406D20(a1)` and returns.  Otherwise
/// `v4 = (int)(v3 * 3.0 * (1/6))` (the two doubles at `0x5911AF`/`0x5911B7`),
/// the index `a1[0xF8] + v4` wraps once by `dword_65A9D0` in the sign
/// direction, the two table floats at `0x64F1A4 + 84*index` (offsets 0 and 8)
/// are subtracted from `a1[8]`/`a1[0x10]`, `547250(dx, dz)` supplies the
/// heading stored at `a1[0x2A4]`, and a negative result gets +1.0.
pub fn sub_406d70_upgrade(
    racer: &mut Sub406d70Racer,
    dword_65a9d0: i32,
    mut table_entry: impl FnMut(i32) -> (f32, f32),
    mut angle_547250: impl FnMut(f32, f32) -> f32,
    mut fallback_406d20: impl FnMut(u32),
) {
    let v3 = racer.field_19c.abs();
    if racer.field_144 == 0 && f64::from(v3) < 17.8812_f64 {
        fallback_406d20(racer.id);
        return;
    }
    let v4 = (f64::from(v3) * 3.0 * (1.0 / 6.0)) as i32;
    let mut i = racer.field_f8.wrapping_add(v4);
    if v4 >= 0 {
        if i >= dword_65a9d0 {
            i = i.wrapping_sub(dword_65a9d0);
        }
    } else if i < 0 {
        i = i.wrapping_add(dword_65a9d0);
    }
    let (tx, tz) = table_entry(i);
    let dx = tx - racer.field_8;
    let dz = tz - racer.field_10;
    let angle = angle_547250(dx, dz);
    racer.field_2a4 = angle;
    if racer.field_2a4 < 0.0 {
        racer.field_2a4 += 1.0;
    }
}

// ---------------------------------------------------------------------------
// 0x00484FB0 - car-select row formatting from the 7x table
// ---------------------------------------------------------------------------

/// `sub_484FB0` returns 0 unless `547DE0` and `548640(a1, 0x10)` succeed.
/// The table index is `49 * [ptr+0x1098] + 7 * ([ptr+0xFF2] >> 16)` into
/// `dword_5B9F84`; values outside `0..=0x12` skip formatting, as do
/// `4C6D80(ptr) == 0` and `4C6E30(ptr) == 0`.  The displayed name is
/// `530080(0x30E)`, the row string `530080(v11 + 0x12D)` (format 0x5961CB)
/// and the secondary label `472590(*(ptr + 112*[ptr+0x1120] + 0x1174))`
/// (format 0x5961CE); the first line uses format 0x5961C4 and two
/// `530080(v8)`/`530080(0x30E)` pieces where `v8 = dword_5B7630[field1098]`.
/// Every path with a fetched pointer frees it through `545B30`, and that
/// last return is the result (0 otherwise).
pub fn sub_484fb0_upgrade(
    a1: u32,
    field_1098: i32,
    field_ff2_hi: i32,
    field_1120: i32,
    array_1174: &[i32],
    mut gate_547de0: impl FnMut(u32) -> i32,
    mut fetch_548640: impl FnMut(u32, i32) -> Option<u32>,
    mut table_5b9f84: impl FnMut(i32) -> i32,
    mut gate_4c6d80: impl FnMut(u32) -> i32,
    mut gate_4c6e30: impl FnMut(u32) -> i32,
    mut table_5b7630: impl FnMut(i32) -> i32,
    mut text_530080: impl FnMut(i32) -> u32,
    mut sprintf: impl FnMut(u32, u32, Vec<u32>),
    mut value_472590: impl FnMut(i32) -> u32,
    mut free_545b30: impl FnMut(u32) -> i32,
) -> i32 {
    if gate_547de0(a1) == 0 {
        return 0;
    }
    let Some(ptr) = fetch_548640(a1, 0x10) else {
        return 0;
    };
    let index = 49_i32.wrapping_mul(field_1098) + 7_i32.wrapping_mul(field_ff2_hi);
    let v11 = table_5b9f84(index);
    if v11 < 0 || v11 >= 0x13 {
        return free_545b30(ptr);
    }
    if gate_4c6d80(ptr) == 0 || gate_4c6e30(ptr) == 0 {
        return free_545b30(ptr);
    }
    let v8 = table_5b7630(field_1098);
    let v4 = *array_1174.get(field_1120 as usize).unwrap_or(&0);
    let first_a = text_530080(0x30e);
    let first_b = text_530080(v8);
    sprintf(0x726ef0, 0x5961c4, vec![first_b, first_a]);
    let second = text_530080(v11 + 0x12d);
    sprintf(0x726f68, 0x5961cb, vec![second]);
    let third = value_472590(v4);
    sprintf(0x726fe0, 0x5961ce, vec![third]);
    free_545b30(ptr)
}

// ---------------------------------------------------------------------------
// 0x0041B2D0 - direction sign and wrapped track-node search
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub41b2d0Racer {
    pub id: u32,
    pub field_5a9: u8,
    pub field_f8: i32,
}

/// `sub_41B2D0`: `v12 = +1` when `(a1[0x5A9] & 2) != 0` equals
/// `dword_7C4CF0 != 0`, otherwise `-1`.  `v9 = 41CA10(a1, 1.7, 4, 20)`;
/// mode 10 with `a1[0xF8]` in `549..566` returns `v9`.  Otherwise
/// `4*v12 + field` wraps once by `dword_65A9D0`, and while
/// `41C9C0(index, v9) != 0` and `|i| > 0.6` (starting at 1.0) the index
/// steps by `v12` (wrapping once) and `i = 41D8D0(field, index)`.  Returns
/// the final index.
pub fn sub_41b2d0_upgrade(
    racer: &Sub41b2d0Racer,
    dword_7c4cf0: i32,
    dword_7c4ce4: i32,
    dword_65a9d0: i32,
    mut call_41ca10: impl FnMut(u32, f32, i32, i32) -> i32,
    mut probe_41c9c0: impl FnMut(i32, i32) -> i32,
    mut step_41d8d0: impl FnMut(i32, i32) -> f32,
) -> i32 {
    let bit = racer.field_5a9 & 2 != 0;
    let v12 = if bit == (dword_7c4cf0 != 0) { 1 } else { -1 };
    let v8 = racer.field_f8;
    let v9 = call_41ca10(racer.id, 1.7, 4, 0x14);
    if dword_7c4ce4 == 10 && v8 > 548 && v8 < 566 {
        return v9;
    }
    let scaled = 4_i32.wrapping_mul(v12);
    let v4 = scaled.wrapping_add(v8);
    let mut v13 = if scaled < 0 {
        if v4 < 0 {
            v4.wrapping_add(dword_65a9d0)
        } else {
            v4
        }
    } else if v4 >= dword_65a9d0 {
        v4.wrapping_sub(dword_65a9d0)
    } else {
        v4
    };
    let mut i = 1.0_f32;
    while probe_41c9c0(v13, v9) != 0 && i.abs() > 0.6_f32 {
        let v6 = v12.wrapping_add(v13);
        let v7 = if v12 < 0 {
            if v6 < 0 {
                v6.wrapping_add(dword_65a9d0)
            } else {
                v6
            }
        } else if v6 >= dword_65a9d0 {
            v6.wrapping_sub(dword_65a9d0)
        } else {
            v6
        };
        v13 = v7;
        i = step_41d8d0(v8, v13);
    }
    v13
}

// ---------------------------------------------------------------------------
// 0x004A89E0 - periodic label/value drawing for a byte field
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a89e0Menu {
    pub id: u32,
    pub field_58: u32,
    pub field_5c: u32,
    pub field_60: u32,
    pub field_64: u32,
    pub word_c: i16,
    pub word_e: i16,
}

/// `sub_4A89E0`: colour is `0xFF34F9D5` (or `0xFFFFE440` when `a2 != 0`).
/// `v10 = (i16)word[a1+0xE]`, `v11 = (i16)word[a1+0xC]`; `49F4B0(0)` runs
/// first.  A non-null `[a1+0x58]` is measured with `49F240(text, 0)` and
/// drawn at `x = v11` through `49F990(text, v11, 0, v10, 0, colour)`, then
/// `x = v11 + measured + 10`.  A non-null `[a1+0x60]`: if the high word of
/// `[a1+0x5C]` is non-zero it draws `[a1+0x64]` at `x`, replaces that high
/// word with `(old + 1) % 30`, and when the new high word is below 15 draws
/// string `0x598082` at `x + measured(word 0x64)`; otherwise it draws
/// `[a1+0x60]` directly at `x`.  Returns 0.
pub fn sub_4a89e0_upgrade(
    menu: &mut Sub4a89e0Menu,
    a2: i32,
    stale_measure: i32,
    mut begin_49f4b0: impl FnMut(i32),
    mut measure_49f240: impl FnMut(u32, i32) -> i32,
    mut draw_49f990: impl FnMut(u32, i32, i32, i32, i32, u32),
) -> i32 {
    let mut color = if a2 != 0 {
        0xffff_e440_u32
    } else {
        0xff34_f9d5_u32
    };
    color |= 0xff00_0000;
    let v10 = i32::from(menu.word_e);
    let mut x = i32::from(menu.word_c);
    begin_49f4b0(0);
    let mut measured = stale_measure;
    if menu.field_58 != 0 {
        measured = measure_49f240(menu.field_58, 0);
        draw_49f990(menu.field_58, x, v10, 0, 0, color);
    }
    x = x.wrapping_add(measured).wrapping_add(10);
    if menu.field_60 != 0 {
        if (menu.field_5c as i32) >> 16 != 0 {
            draw_49f990(menu.field_64, x, v10, 0, 0, color);
            let next = (((menu.field_5c as i32) >> 16).wrapping_add(1)) % 30;
            menu.field_5c = (menu.field_5c & 0xffff) | ((next as u32 & 0xffff) << 16);
            if (menu.field_5c as i32) >> 16 < 15 {
                let w = measure_49f240(menu.field_64, 0);
                draw_49f990(0x598082, x.wrapping_add(w), v10, 0, 0, color);
            }
        } else {
            draw_49f990(menu.field_60, x, v10, 0, 0, color);
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004A0B10 - reconnect menu page name propagation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a0b10Outcome {
    pub returned: i32,
    pub out_flag: u8,
    pub copied_72b700: String,
    pub copied_7c4b30: String,
    pub post_callback_called: bool,
    pub post_arg: i32,
}

/// `sub_4A0B10(a1, *a2)`: always clears `*a2`.  `a1 == 3` sets it and
/// returns 2.  Only `a1 == 1` continues: `4819F0() == 1` sets it and returns
/// 2; a non-zero result with `72B5B8 != 0` returns 0.  The string from
/// `4820E0()` is copied to `72B700`; if `4C1920() == 0`, `484B80()` runs,
/// `4A06D0(0x4A0B10, 0x300 or 0)` is called and 2 is returned.  Otherwise
/// the name is copied to `7C4B30`, `484B80()` runs again, and
/// `72B800 == 0` returns 2, else `4A0E30(&a2)` is returned.
pub fn sub_4a0b10_upgrade(
    a1: i32,
    a2: &mut u8,
    dword_72b5b8: i32,
    dword_7c4bec: i32,
    dword_72b800: i32,
    mut probe_4819f0: impl FnMut() -> i32,
    mut gate_4c1920: impl FnMut() -> i32,
    mut fetch_4820e0: impl FnMut() -> String,
    mut call_484b80: impl FnMut(),
    mut call_4a06d0: impl FnMut(i32, i32),
    mut call_4a0e30: impl FnMut(&mut u8) -> i32,
) -> Sub4a0b10Outcome {
    *a2 = 0;
    let mut out = Sub4a0b10Outcome::default();
    if a1 == 3 {
        *a2 = 1;
        out.returned = 2;
        out.out_flag = *a2;
        return out;
    }
    if a1 != 1 {
        out.out_flag = *a2;
        return out;
    }
    let v13 = probe_4819f0();
    if v13 == 1 {
        *a2 = 1;
        out.returned = 2;
        out.out_flag = *a2;
        return out;
    }
    if v13 != 0 && dword_72b5b8 != 0 {
        out.out_flag = *a2;
        return out;
    }
    let name = fetch_4820e0();
    out.copied_72b700 = name.clone();
    if gate_4c1920() == 0 {
        call_484b80();
        let arg = if dword_7c4bec == 1 { 0x300 } else { 0 };
        out.post_callback_called = true;
        out.post_arg = arg;
        call_4a06d0(0x4a0b10, arg);
        out.returned = 2;
        out.out_flag = *a2;
        return out;
    }
    out.copied_7c4b30 = name;
    call_484b80();
    if dword_72b800 == 0 {
        out.returned = 2;
        out.out_flag = *a2;
        return out;
    }
    out.returned = call_4a0e30(a2);
    out.out_flag = *a2;
    out
}

// ---------------------------------------------------------------------------
// 0x00460A90 - input packet mapping to racer throttle/brake/steer flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub460a90Racer {
    pub id: u32,
    pub field_1e8: u32,
    pub field_453: u8,
    pub field_474_c: u32,
    pub field_1f8: u8,
    pub f_44c: u8,
    pub f_44d: u8,
    pub f_44e: u8,
    pub f_460: i32,
    pub f_455: u8,
    pub f_456: u8,
    pub f_45a: u8,
    pub f_45b: u8,
    pub f_46c: u8,
    pub f_46d: u8,
    pub f_46e: u8,
    pub f_5f4: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub460a90Input {
    pub byte_81a894: u8,
    pub byte_81a895: u8,
    pub byte_81a896: u8,
    pub byte_81a897: u8,
    pub dword_7c4cd8: i32,
    pub dword_7c4bec: i32,
    pub dword_661a68: i32,
    pub dword_661a7c: i32,
}

/// `sub_460A90`: `512D00(a1)` runs first, then `[a1+0x44C]` is
/// `byte_81A9C0[byte_81A895]`, `[a1+0x44D] = byte_81A896`, and the signed top
/// byte of the dword at `0x81A891` becomes `[a1+0x460]`.  The steering byte
/// `[a1+0x44E]` is `4DF4B0([a1+0x453])` when the per-racer mode equals 1,
/// otherwise `4DF460([a1+0x453], *(a1[0x474]+0xC))`.  The low nibble of
/// `byte_81A897` sets flags at 0x45A/45B/46C/46D/46E for 6/1/7/8/9 and the
/// 0x10/0x20 bits set 0x455/0x456.  Nibble 5 increments and reduces modulo 3
/// `[a1+0x5F4]`; nibble 2 calls `40C0A0(a1)` only with bit 0x20 of
/// `[a1+0x1F8]`, `7C4CD8 != 0` and mode 0, else `448FC0(a1, 1)`; a positive
/// `661A68` or `661A7C` finishes with `40C5F0(a1)`.
pub fn sub_460a90_upgrade(
    racer: &mut Sub460a90Racer,
    input: &Sub460a90Input,
    mut call_512d00: impl FnMut(u32),
    mut throttle_map: impl FnMut(u8) -> u8,
    mut vehicle_mode: impl FnMut(u32) -> i32,
    mut steer_4df4b0: impl FnMut(u8) -> u8,
    mut steer_4df460: impl FnMut(u8, u32) -> u8,
    mut call_40c0a0: impl FnMut(u32),
    mut call_448fc0: impl FnMut(u32, i32),
    mut call_40c5f0: impl FnMut(u32),
) {
    call_512d00(racer.id);
    racer.f_44c = throttle_map(input.byte_81a895);
    racer.f_44d = input.byte_81a896;
    racer.f_460 = i32::from(input.byte_81a894 as i8);
    if vehicle_mode(racer.field_1e8) == 1 {
        racer.f_44e = steer_4df4b0(racer.field_453);
    } else {
        racer.f_44e = steer_4df460(racer.field_453, racer.field_474_c);
    }
    racer.f_455 = u8::from(input.byte_81a897 & 0x10 != 0);
    racer.f_456 = u8::from(input.byte_81a897 & 0x20 != 0);
    let nibble = input.byte_81a897 & 0x0f;
    racer.f_45a = u8::from(nibble == 6);
    racer.f_45b = u8::from(nibble == 1);
    racer.f_46c = u8::from(nibble == 7);
    racer.f_46d = u8::from(nibble == 8);
    racer.f_46e = u8::from(nibble == 9);
    if nibble == 5 {
        racer.f_5f4 = racer.f_5f4.wrapping_add(1);
        racer.f_5f4 %= 3;
    }
    if nibble == 2 {
        if racer.field_1f8 & 0x20 != 0 && input.dword_7c4cd8 != 0 && input.dword_7c4bec == 0 {
            call_40c0a0(racer.id);
        } else {
            call_448fc0(racer.id, 1);
        }
    }
    if input.dword_661a68 > 0 || input.dword_661a7c > 0 {
        call_40c5f0(racer.id);
    }
}

// ---------------------------------------------------------------------------
// 0x00429D70 - per-round voice and player state reset
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub429d70Bucket {
    pub flags_5cecc0: u8,
    pub flags_5cecc8: u8,
    pub flags_5cecd0: u8,
    pub flags_5ceff8: u8,
    pub dword_5cf000: u32,
    pub dword_5cf040: u32,
    pub dword_5cf020: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub429d70State {
    pub byte_5aebf0: u8,
    pub buckets: [Sub429d70Bucket; 8],
    pub byte_5cf087: u8,
    pub byte_5cf094: u8,
    pub dword_5cf088: i32,
    pub dword_5cf08c: i32,
    pub dword_5aebfc: i32,
    pub dword_5aec00: i32,
    pub dword_5cefdc: i32,
    pub byte_7c4d30: u8,
}

impl Default for Sub429d70State {
    fn default() -> Self {
        Self {
            byte_5aebf0: 0,
            buckets: [Sub429d70Bucket::default(); 8],
            byte_5cf087: 0,
            byte_5cf094: 0,
            dword_5cf088: 0,
            dword_5cf08c: 0,
            dword_5aebfc: 0,
            dword_5aec00: 0,
            dword_5cefdc: 0,
            byte_7c4d30: 0,
        }
    }
}

/// `sub_429D70`: with `5AEBF4 != 0` sets `5AEBF0 = 4` and calls
/// `42C510`/`42C550`; then `525100(0)`.  For eight buckets it calls
/// `4F7340()`, clears the four byte arrays and two dword arrays and writes
/// `dword_853B64` into `5CF020[i]`; sets `5CF087 = 64`, `5CF094 = 0`,
/// `5CF088 = 429D20()`, calls `42E880()`/`4217C0()`, sets `5CF08C = -1`;
/// when `5AEBF2 != 0` copies `7C3D00`/`7C3D04` into `5AEBFC`/`5AEC00`;
/// `5CEFDC = 0`; `54A5F0(0x78, 0)`.  Finally probes `4DF6E0` for
/// `0x13,0x26,0x24` (setting bit 0x40 on all non-zero) and then
/// `0x24,0x2E,0x11` (setting bit 0x80 on all non-zero); the last probe's
/// EAX is returned.
pub fn sub_429d70_upgrade(
    dword_5aebf4: i32,
    byte_5aebf2: u8,
    dword_853b64: i32,
    dword_7c3d00: i32,
    dword_7c3d04: i32,
    state: &mut Sub429d70State,
    mut call_42c510: impl FnMut(),
    mut call_42c550: impl FnMut(),
    mut call_525100: impl FnMut(i32),
    mut call_4f7340: impl FnMut(),
    mut call_429d20: impl FnMut() -> i32,
    mut call_42e880: impl FnMut(),
    mut call_4217c0: impl FnMut(),
    mut call_54a5f0: impl FnMut(i32, i32),
    mut probe_4df6e0: impl FnMut(i32) -> i32,
) -> i32 {
    if dword_5aebf4 != 0 {
        state.byte_5aebf0 = 4;
        call_42c510();
        call_42c550();
    }
    call_525100(0);
    for i in 0..8 {
        call_4f7340();
        state.buckets[i] = Sub429d70Bucket {
            flags_5cecc0: 0,
            flags_5cecc8: 0,
            flags_5cecd0: 0,
            flags_5ceff8: 0,
            dword_5cf000: 0,
            dword_5cf040: 0,
            dword_5cf020: dword_853b64,
        };
    }
    state.byte_5cf087 = 64;
    state.byte_5cf094 = 0;
    state.dword_5cf088 = call_429d20();
    call_42e880();
    call_4217c0();
    state.dword_5cf08c = -1;
    if byte_5aebf2 != 0 {
        state.dword_5aebfc = dword_7c3d00;
        state.dword_5aec00 = dword_7c3d04;
    }
    state.dword_5cefdc = 0;
    call_54a5f0(0x78, 0);
    let mut result = probe_4df6e0(0x13);
    if result != 0 {
        result = probe_4df6e0(0x26);
        if result != 0 {
            result = probe_4df6e0(0x24);
            if result != 0 {
                state.byte_7c4d30 |= 0x40;
            }
        }
    }
    result = probe_4df6e0(0x24);
    if result != 0 {
        result = probe_4df6e0(0x2e);
        if result != 0 {
            result = probe_4df6e0(0x11);
            if result != 0 {
                state.byte_7c4d30 |= 0x80;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn retail_align_upgrade32_sub_435080_transform_weights_and_reset() {
        let racer = Sub435080Racer {
            a1: 0x1000,
            state: 2,
            field4: 0x77,
            table_index: 3,
        };
        let mut resets = Vec::new();
        let mut transform_seen = None;
        let mut weighted = Vec::new();
        let mut pairs = Vec::new();
        let out = sub_435080_upgrade(
            &racer,
            [10.0, 11.0, 12.0, 13.0, 14.0],
            |a, b| resets.push((a, b)),
            |a, record| {
                transform_seen = Some((a, record));
                let mut v = [0.0_f32; 13];
                for (i, x) in v.iter_mut().enumerate() {
                    *x = (i + 1) as f32;
                }
                v
            },
            |v, s| weighted.push((v, s)),
            |a, b, s| pairs.push((a, b, s)),
            |a| {
                assert_eq!(a, 0x1000);
                777
            },
        );
        assert_eq!(out, 777);
        assert!(resets.is_empty());
        assert_eq!(
            transform_seen,
            Some((0x1000, 0x005e_05b4 + 1512 * 3 + 0xb4))
        );
        assert_eq!(
            weighted,
            vec![(1.0, 10.0), (3.0, 11.0), (7.0, 12.0), (5.0, 13.0)]
        );
        assert_eq!(pairs, vec![(11.0, 12.0, 14.0), (9.0, 10.0, 14.0)]);

        let mut r0 = Vec::new();
        let racer0 = Sub435080Racer { state: 0, ..racer };
        let _ = sub_435080_upgrade(
            &racer0,
            [0.0; 5],
            |a, b| r0.push((a, b)),
            |_, _| [0.0; 13],
            |_, _| {},
            |_, _, _| {},
            |_| 0,
        );
        assert_eq!(r0, vec![(0x1000, 0x77)]);
        let racer1 = Sub435080Racer { state: 1, ..racer };
        r0.clear();
        let _ = sub_435080_upgrade(
            &racer1,
            [0.0; 5],
            |a, b| r0.push((a, b)),
            |_, _| [0.0; 13],
            |_, _| {},
            |_, _, _| {},
            |_| 0,
        );
        assert_eq!(r0, vec![(0x1000, 1)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_491aa0_probe_stop_exit_and_sink() {
        let rows = [
            Sub491aa0Row {
                present: true,
                probe_present: true,
                exit_present: false,
            },
            Sub491aa0Row {
                present: true,
                probe_present: true,
                exit_present: false,
            },
            Sub491aa0Row {
                present: true,
                probe_present: false,
                exit_present: true,
            },
        ];
        let mut probe_calls = Vec::new();
        let mut gate_calls = Vec::new();
        let outcome = sub_491aa0_upgrade(
            0x10,
            0,
            0,
            55,
            &rows,
            |i| {
                probe_calls.push(i);
                if i == 0 {
                    3
                } else {
                    2
                }
            },
            |_| panic!("exit probe must not run on a 1/2 stop"),
            |a, b| {
                gate_calls.push((a, b));
                1
            },
            || panic!("home flag must not be checked on a stop"),
            || panic!("home must not run on a stop"),
            Sub491aa0Sink {
                g_8adbf4: 10,
                g_8adbf8: 20,
            },
        );
        assert_eq!(probe_calls, vec![0, 1]);
        assert!(gate_calls.is_empty());
        assert_eq!(outcome.result, 2);
        assert_eq!(outcome.sink.g_8adbf4, 2);
        assert_eq!(outcome.sink.g_8adbf8, 10);

        let rows2 = [
            Sub491aa0Row {
                present: true,
                probe_present: true,
                exit_present: false,
            },
            Sub491aa0Row {
                present: false,
                probe_present: false,
                exit_present: false,
            },
            Sub491aa0Row {
                present: true,
                probe_present: false,
                exit_present: true,
            },
        ];
        let mut exits = Vec::new();
        let mut gates = Vec::new();
        let outcome = sub_491aa0_upgrade(
            0x11,
            0,
            2,
            55,
            &rows2,
            |_| 0,
            |i| {
                exits.push(i);
                6
            },
            |a, b| {
                gates.push((a, b));
                0
            },
            || false,
            || panic!(),
            Sub491aa0Sink {
                g_8adbf4: 10,
                g_8adbf8: 20,
            },
        );
        assert_eq!(exits, vec![2]);
        assert_eq!(gates, vec![(0x11, 0)]);
        assert_eq!(outcome.result, 8);
        assert_eq!(
            outcome.sink,
            Sub491aa0Sink {
                g_8adbf4: 8,
                g_8adbf8: 10
            }
        );

        let outcome = sub_491aa0_upgrade(
            0x12,
            0,
            2,
            100,
            &rows2,
            |_| 0,
            |_| panic!("word 100 skips the exit probe"),
            |_, _| 1,
            || true,
            || 50,
            Sub491aa0Sink {
                g_8adbf4: 10,
                g_8adbf8: 20,
            },
        );
        assert_eq!(outcome.result, 50);
        assert_eq!(
            outcome.sink,
            Sub491aa0Sink {
                g_8adbf4: 5,
                g_8adbf8: 10
            }
        );
        let mut sink = Sub491aa0Sink {
            g_8adbf4: 4,
            g_8adbf8: 9,
        };
        sink.feed(-1);
        assert_eq!(
            sink,
            Sub491aa0Sink {
                g_8adbf4: 9,
                g_8adbf8: 9
            }
        );
        sink.feed(-3);
        assert_eq!((sink.g_8adbf4, sink.g_8adbf8), (9, 9));
    }

    #[test]
    fn retail_align_upgrade32_sub_461950_color_projection_and_branch() {
        let mut racer = Sub461950Racer {
            id: 0x100,
            field_44c: 0x1000,
            field_330: 1,
            field_3c0: 0,
            field_33c: 0.0,
            field_220: 1.0,
            field_34: 11,
            field_8: 22,
        };
        let draw = Sub461950Draw {
            id: 0x200,
            value_38: 33,
            value_44: 44,
        };
        let globals = Sub461950Globals {
            mask_f8: true,
            mask_fc: false,
        };
        let mut lookups = Vec::new();
        let mut paints = Vec::new();
        let mut projects = Vec::new();
        let mut builds = Vec::new();
        let mut renders = Vec::new();
        let mut emit_430 = Vec::new();
        let mut emit_320 = Vec::new();
        sub_461950_upgrade(
            &mut racer,
            &draw,
            7,
            9,
            8,
            &globals,
            |ctx, i| {
                lookups.push((ctx, i));
                match i {
                    9 => 2,
                    7 => 3,
                    _ => -1,
                }
            },
            |c| paints.push(c),
            |p| {
                projects.push(p);
                if p.out_slot == 0 {
                    1.25
                } else {
                    0.0
                }
            },
            |x| builds.push(x),
            |id| renders.push(id),
            |a, b, c| emit_430.push((a, b, c)),
            |a, b| emit_320.push((a, b)),
        );
        assert_eq!(lookups, vec![(0x1000, 9), (0x1000, 7), (0x1000, 8)]);
        assert_eq!(paints, vec![0xff7f_7f7f]);
        assert_eq!(racer.field_3c0, 0xff7f_7f7f);
        assert_eq!(racer.field_33c, 1.25);
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].index, 2);
        assert_eq!(projects[0].ecx, 0x1000 + 0x120 + 28 * 2);
        assert_eq!(projects[0].out_slot, 0);
        assert_eq!(projects[0].stack, [11, 22, 44, 33, 0]);
        assert_eq!(projects[1].index, 3);
        assert_eq!(projects[1].ecx, 0x1000 + 0x120 + 28 * 3);
        assert_eq!(projects[1].out_slot, 1);
        assert_eq!(projects[1].stack, [11, 22, 44, 33, 0]);
        assert_eq!(builds, vec![1]);
        assert_eq!(renders, vec![0x100]);
        assert_eq!(emit_430, vec![(0x100, 0x200, 1.25)]);
        assert!(emit_320.is_empty());

        let mut racer2 = Sub461950Racer {
            field_330: 0,
            field_220: 24.0,
            ..Sub461950Racer::default()
        };
        let mut builds2 = Vec::new();
        let mut renders2 = Vec::new();
        let mut emit_430b = Vec::new();
        let mut emit_320b = Vec::new();
        sub_461950_upgrade(
            &mut racer2,
            &draw,
            0,
            0,
            0,
            &globals,
            |_, i| if i == 0 { 4 } else { -1 },
            |_| {},
            |p| {
                assert_eq!(p.index, 4);
                0.5
            },
            |x| builds2.push(x),
            |id| renders2.push(id),
            |a, b, c| emit_430b.push((a, b, c)),
            |a, b| emit_320b.push((a, b)),
        );
        assert_eq!(builds2, vec![0]);
        assert_eq!(renders2, vec![0]);
        assert!(emit_430b.is_empty());
        assert_eq!(emit_320b, vec![(0, 0x200)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_414c70_random_branch_events() {
        let events = std::cell::RefCell::new(Vec::new());
        let mut modes = VecDeque::from([3_i32, 7_i32]);
        let ret = sub_414c70_upgrade(
            0x55,
            0,
            555,
            |a| {
                events.borrow_mut().push(Sub414c70Event::Check413e80(a));
                0
            },
            |a, b| events.borrow_mut().push(Sub414c70Event::Reset413da0(a, b)),
            |a| {
                events.borrow_mut().push(Sub414c70Event::Check4132e0(a));
                0
            },
            || 51,
            |eax, edx, ecx, ebx| {
                events
                    .borrow_mut()
                    .push(Sub414c70Event::Voice413550 { eax, edx, ecx, ebx })
            },
            |eax, edx, ecx, ebx, stack| {
                events.borrow_mut().push(Sub414c70Event::Voice413a80 {
                    eax,
                    edx,
                    ecx,
                    ebx,
                    stack,
                })
            },
            |eax, edx, ebx| {
                events
                    .borrow_mut()
                    .push(Sub414c70Event::Mode413330 { eax, edx, ebx });
                modes.pop_front().unwrap()
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(
            *events.borrow(),
            vec![
                Sub414c70Event::Check413e80(0x55),
                Sub414c70Event::Check4132e0(1),
                Sub414c70Event::Voice413550 {
                    eax: 0,
                    edx: 1,
                    ecx: 0x55,
                    ebx: 41
                },
                Sub414c70Event::Mode413330 {
                    eax: 0,
                    edx: 1,
                    ebx: 0x55
                },
                Sub414c70Event::Reset413da0(0x55, 10),
                Sub414c70Event::Mode413330 {
                    eax: 0,
                    edx: 0,
                    ebx: 0x55
                },
            ]
        );

        let events2 = std::cell::RefCell::new(Vec::new());
        let mut randoms = VecDeque::from([10_u64, 20_u64]);
        let ret = sub_414c70_upgrade(
            0x66,
            0,
            0x2ab,
            |_| 0,
            |a, b| events2.borrow_mut().push(Sub414c70Event::Reset413da0(a, b)),
            |_| 0,
            || randoms.pop_front().unwrap(),
            |eax, edx, ecx, ebx| {
                events2
                    .borrow_mut()
                    .push(Sub414c70Event::Voice413550 { eax, edx, ecx, ebx })
            },
            |eax, edx, ecx, ebx, stack| {
                events2.borrow_mut().push(Sub414c70Event::Voice413a80 {
                    eax,
                    edx,
                    ecx,
                    ebx,
                    stack,
                })
            },
            |eax, edx, ebx| {
                events2
                    .borrow_mut()
                    .push(Sub414c70Event::Mode413330 { eax, edx, ebx });
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *events2.borrow(),
            vec![
                Sub414c70Event::Voice413550 {
                    eax: 0,
                    edx: 1,
                    ecx: 0x66,
                    ebx: 122
                },
                Sub414c70Event::Voice413a80 {
                    eax: 0,
                    edx: 1,
                    ecx: 0x66,
                    ebx: 121,
                    stack: 0x2ab
                },
                Sub414c70Event::Mode413330 {
                    eax: 0,
                    edx: 1,
                    ebx: 0x66
                },
                Sub414c70Event::Reset413da0(0x66, 10),
                Sub414c70Event::Mode413330 {
                    eax: 0,
                    edx: 0,
                    ebx: 0x66
                },
            ]
        );
        let calls = std::cell::Cell::new(0);
        let ret = sub_414c70_upgrade(
            1,
            11,
            0,
            |_| {
                calls.set(calls.get() + 1);
                0
            },
            |_, _| calls.set(calls.get() + 1),
            |_| {
                calls.set(calls.get() + 1);
                0
            },
            || {
                calls.set(calls.get() + 1);
                0
            },
            |_, _, _, _| calls.set(calls.get() + 1),
            |_, _, _, _, _| calls.set(calls.get() + 1),
            |_, _, _| {
                calls.set(calls.get() + 1);
                0
            },
        );
        assert_eq!(ret, 14);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn retail_align_upgrade32_sub_41fb30_combos_and_enable_clearing() {
        let mut g = Sub41fb30Globals {
            dword_7c3d0c: 1,
            dword_7c3cdc: 0,
            dword_5aebf4: 1,
            dword_5aebf8: 0,
            dword_5cea74: 0,
            dword_5aec04: 7,
        };
        let mut keys = VecDeque::from([0x808_i32, 0x1234]);
        let mut emitted = Vec::new();
        let mut followed = 0;
        let outcome = sub_41fb30_upgrade(
            0,
            &mut g,
            || keys.pop_front().unwrap(),
            |a, b| {
                emitted.push((a, b));
                4
            },
            || followed += 1,
            -99,
        );
        assert_eq!(outcome.returned, 0x1234);
        assert_eq!(outcome.emitted, Some((0x20808, -1)));
        assert_eq!(emitted, vec![(0x20808, -1)]);
        assert!(outcome.followed_up);
        assert_eq!(outcome.key_polls, 2);
        assert_eq!(followed, 1);
        assert_eq!(g.dword_5aec04, 0);
        assert_eq!(g.dword_5cea74, 0);
        assert_eq!(g.dword_5aebf4, 1);

        let mut g2 = Sub41fb30Globals {
            dword_7c3d0c: 0,
            dword_7c3cdc: 0,
            dword_5aebf4: 1,
            dword_5aebf8: 3,
            dword_5cea74: 0,
            dword_5aec04: 99,
        };
        let outcome = sub_41fb30_upgrade(
            2,
            &mut g2,
            || 0,
            |a, b| {
                assert_eq!((a, b), (-1, -1));
                -1
            },
            || panic!("a negative emit must not follow up"),
            -99,
        );
        assert_eq!(outcome.returned, -1);
        assert_eq!(outcome.key_polls, 1);
        assert!(!outcome.followed_up);
        assert_eq!(outcome.dword_5cea74, 1);
        assert_eq!(outcome.dword_5aec04, 1);
        assert_eq!(outcome.dword_5aebf4, 0);
        assert_eq!(outcome.dword_5aebf8, 0);

        for (b, a1, mask, value) in [
            (0_i32, 1_i32, 0x804_i32, 0x20804_i32),
            (1, 0, 0x802, 0x20802),
            (1, 1, 0x801, 0x20801),
        ] {
            let mut g3 = Sub41fb30Globals {
                dword_7c3d0c: 2,
                dword_7c3cdc: b,
                dword_5aebf4: 1,
                dword_5aebf8: 0,
                dword_5cea74: 0,
                dword_5aec04: 5,
            };
            let mut keys = VecDeque::from([mask, 9]);
            let outcome = sub_41fb30_upgrade(
                a1,
                &mut g3,
                || keys.pop_front().unwrap(),
                |ea, ed| {
                    assert_eq!((ea, ed), (value, -1));
                    5
                },
                || {},
                -99,
            );
            assert_eq!(outcome.returned, 9);
            assert_eq!(outcome.emitted, Some((value, -1)));
            assert!(outcome.followed_up);
            assert_eq!(outcome.key_polls, 2);
            assert_eq!(g3.dword_5aec04, 5);
            assert_eq!(g3.dword_5cea74, 0);
        }

        let mut g4 = Sub41fb30Globals {
            dword_7c3d0c: 1,
            dword_7c3cdc: 42,
            dword_5aebf4: 0,
            dword_5aebf8: 0,
            dword_5cea74: 0,
            dword_5aec04: 0,
        };
        let outcome = sub_41fb30_upgrade(0, &mut g4, || panic!(), |_, _| panic!(), || panic!(), 0);
        assert_eq!(outcome.returned, 42);
        assert_eq!(outcome.key_polls, 0);
        assert_eq!(outcome.emitted, None);
        assert!(!outcome.followed_up);
    }

    #[test]
    fn retail_align_upgrade32_sub_4408d0_gate_vector_copy_and_redraw() {
        let base = Sub4408d0State {
            id: 0x10,
            field_4: 0x2000,
            field_4_f8_value: 7,
            field_4_5c4: 9,
            field_78: 5,
            field_c: 3,
            field_144: 0,
            field_c8: 0,
            field_158: 0x158,
            field_15c: 0x15c,
            field_14: 0.0,
            field_18: 0.0,
            field_1c: 0.0,
        };
        let mut st = base;
        let mut words = Vec::new();
        let mut gates = Vec::new();
        let mut make_args = Vec::new();
        let mut redraws = Vec::new();
        let mut copies = Vec::new();
        let mut verifies = Vec::new();
        let outcome = sub_4408d0_upgrade(
            &mut st,
            |c| {
                assert_eq!(c, 3);
                1
            },
            |field| {
                words.push(field);
                if field == 5 {
                    0xaa
                } else {
                    0xbb
                }
            },
            |w| {
                gates.push(w);
                i32::from(w == 0xaa)
            },
            |field, field144| {
                make_args.push((field, field144));
                ([1.0, 2.0, 3.0], 42)
            },
            |c| redraws.push(c),
            |id, v, a, b| copies.push((id, v, a, b)),
            |id| verifies.push(id),
            |id| {
                assert_eq!(id, 0x10);
                55
            },
        );
        assert_eq!(words, vec![5]);
        assert_eq!(gates, vec![0xaa]);
        assert_eq!(make_args, vec![(7, 1)]);
        assert_eq!(redraws, vec![3]);
        assert_eq!(copies, vec![(0x10, [1.0, 2.0, 3.0], 0x158, 0x15c)]);
        assert_eq!(verifies, vec![0x10]);
        assert_eq!(outcome.result, 55);
        assert_eq!(outcome.field_144, 1);
        assert_eq!(outcome.field_c8, 42);
        assert_eq!((st.field_14, st.field_18, st.field_1c), (1.0, 2.0, 3.0));

        let mut st2 = Sub4408d0State {
            field_4_5c4: 6,
            field_14: 1.0,
            field_18: 2.0,
            field_1c: 3.0,
            ..base
        };
        let mut words2 = Vec::new();
        let mut gates2 = Vec::new();
        let mut make2 = Vec::new();
        let mut redraws2 = Vec::new();
        let outcome = sub_4408d0_upgrade(
            &mut st2,
            |_| 1,
            |field| {
                words2.push(field);
                if field == 5 {
                    0xaa
                } else {
                    0xbb
                }
            },
            |w| {
                gates2.push(w);
                i32::from(w == 0xbb)
            },
            |field, field144| {
                make2.push((field, field144));
                ([1.0, 2.0, 3.0], 43)
            },
            |c| redraws2.push(c),
            |_, _, _, _| {},
            |_| {},
            |_| 0,
        );
        assert_eq!(words2, vec![5, 7]);
        assert_eq!(gates2, vec![0xaa, 0xbb]);
        assert_eq!(make2, vec![(7, 0)]);
        assert!(redraws2.is_empty());
        assert_eq!(outcome.field_144, 0);
        assert_eq!(outcome.field_c8, 43);
    }

    #[test]
    fn retail_align_upgrade32_sub_42cb70_volume_paths_and_clamps() {
        let disabled = sub_42cb70_upgrade(
            5,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            |_, _, _, _| panic!(),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(disabled, 5);

        let mut c6 = Vec::new();
        let mut ce = Vec::new();
        let ret = sub_42cb70_upgrade(
            -1,
            2,
            0x100000,
            7,
            10,
            9,
            1,
            0,
            1,
            0x123,
            |c, a2, ecx, a4| {
                c6.push((c, a2, ecx, a4));
                31
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            |a, b, c, d, e| {
                ce.push((a, b, c, d, e));
                77
            },
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 77);
        assert_eq!(c6, vec![(127, 2, 0x000a_0000, 7)]);
        assert_eq!(ce, vec![(31, 31, 126, 64, 9), (31, 35, 127, 64, 9)]);

        let ret = sub_42cb70_upgrade(
            -1,
            2,
            0,
            7,
            10,
            9,
            1,
            0,
            1,
            0x123,
            |_, _, _, _| 2,
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 2);
        let ret = sub_42cb70_upgrade(
            -1,
            2,
            0,
            7,
            10,
            9,
            1,
            0,
            0,
            0x123,
            |_, _, _, _| 2,
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || 3,
        );
        assert_eq!(ret, 3);

        let mut e1 = Vec::new();
        let ret = sub_42cb70_upgrade(
            -5,
            0,
            0,
            0,
            0,
            4,
            1,
            0,
            0,
            0x123,
            |_, _, _, _| 99,
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |a, b, c, d, e| {
                e1.push((a, b, c, d, e));
                88
            },
            || panic!(),
        );
        assert_eq!(ret, 88);
        assert_eq!(e1, vec![(0x123, 1, 127, 4, 64)]);

        let mut c5 = Vec::new();
        let mut ce2 = Vec::new();
        let ret = sub_42cb70_upgrade(
            1,
            2,
            0x20000,
            11,
            0,
            4,
            1,
            0,
            0,
            0,
            |_, _, _, _| panic!(),
            |a, b, c| {
                c5.push((a, b, c));
                70
            },
            |a, b| {
                assert_eq!((a, b), (2, 11));
                46
            },
            |a, b, c, d, e| {
                ce2.push((a, b, c, d, e));
                66
            },
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 66);
        assert_eq!(c5, vec![(1, 46, 0x20000)]);
        assert_eq!(ce2, vec![(1, 46, 25, 25, 4)]);

        let ret = sub_42cb70_upgrade(
            1,
            0,
            0,
            0,
            0,
            3,
            1,
            0,
            0,
            0,
            |_, _, _, _| panic!(),
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _, _, _, _| panic!(),
            |_| 11,
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 11);

        let mut ce3 = Vec::new();
        let ret = sub_42cb70_upgrade(
            1,
            0,
            0x20000,
            0,
            0,
            5,
            1,
            0,
            0,
            0,
            |_, _, _, _| panic!(),
            |_, _, _| 30,
            |_, _| 44,
            |a, b, c, d, e| {
                ce3.push((a, b, c, d, e));
                22
            },
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(ret, 22);
        assert_eq!(ce3, vec![(1, 44, 127, 0, 5)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_450590_open_validate_and_reset_paths() {
        let good = |id: i32| Sub450590Probe {
            status: 1,
            kind: match id {
                6 => 4,
                5 => 2,
                0 => 0x80001,
                1 => 8,
                2 => 1,
                3 => 7,
                _ => 5,
            },
            value: match id {
                0 => 0x28,
                1 => 0xa8,
                2 => 0xc,
                3 => 0x22b0,
                _ => 0xac,
            },
        };
        let mut state = Sub450590State::default();
        let events = std::cell::RefCell::new(Vec::new());
        let ret = sub_450590_upgrade(
            &mut state,
            || events.borrow_mut().push("init".to_string()),
            || 1,
            || 1,
            |a, b| events.borrow_mut().push(format!("name {a} {b:x}")),
            |a, b| {
                events.borrow_mut().push(format!("open {a:x} {b:x}"));
                if b == 0x5934c1 {
                    0x11
                } else {
                    0x22
                }
            },
            |h| events.borrow_mut().push(format!("close {h:x}")),
            |id| {
                events.borrow_mut().push(format!("parse {id}"));
                good(id)
            },
            |k| events.borrow_mut().push(format!("reset {k}")),
            |a, b| {
                events.borrow_mut().push(format!("alloc {a:x} {b:x}"));
                0
            },
            |a| {
                events.borrow_mut().push(format!("fill {a:x}"));
                (0, 0)
            },
            || panic!("fatal path must not run"),
        );
        assert_eq!(ret, 1);
        assert_eq!(state.dword_679668, 0x11);
        assert_eq!(state.dword_679664, 0x22);
        assert_eq!(
            *events.borrow(),
            vec![
                "init".to_string(),
                "name 6 67bc70".to_string(),
                "open 67bc70 5934c1".to_string(),
                "parse 6".to_string(),
                "name 5 67bc70".to_string(),
                "open 67bc70 5934c4".to_string(),
                "parse 5".to_string(),
                "name 0 67bc70".to_string(),
                "alloc 67bc70 5c".to_string(),
                "fill 67bc70".to_string(),
                "parse 0".to_string(),
                "parse 1".to_string(),
                "parse 2".to_string(),
                "parse 3".to_string(),
                "parse 4".to_string(),
            ]
        );

        let mut state2 = Sub450590State::default();
        let mut fails = 0;
        let ret = sub_450590_upgrade(
            &mut state2,
            || {},
            || 1,
            || 1,
            |_, _| {},
            |_, _| 0x11,
            |_| panic!("close must not run when the path stops before kind check"),
            |id| {
                assert_eq!(id, 6);
                Sub450590Probe {
                    status: 0,
                    kind: 0,
                    value: 0,
                }
            },
            |_| panic!(),
            |_, _| 0,
            |_| (0, 0),
            || fails += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(fails, 1);

        let mut state3 = Sub450590State {
            dword_679664: 0x99,
            dword_679668: 0,
        };
        let mut closes = Vec::new();
        let ret = sub_450590_upgrade(
            &mut state3,
            || {},
            || 1,
            || 1,
            |_, _| {},
            |_, _| 0x11,
            |h| closes.push(h),
            |id| {
                assert_eq!(id, 6);
                Sub450590Probe {
                    status: 1,
                    kind: 3,
                    value: 0,
                }
            },
            |_| panic!(),
            |_, _| 0,
            |_| (0, 0),
            || panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(closes, vec![0x99, 0x11]);
        assert_eq!(state3.dword_679664, 0);
        assert_eq!(state3.dword_679668, 0);

        let mut state4 = Sub450590State::default();
        let mut resets = Vec::new();
        let ret = sub_450590_upgrade(
            &mut state4,
            || {},
            || 1,
            || 1,
            |_, _| {},
            |_, b| if b == 0x5934c1 { 0x11 } else { 0x22 },
            |_| {},
            |id| {
                if id == 0 {
                    Sub450590Probe {
                        status: 1,
                        kind: 0,
                        value: 0,
                    }
                } else {
                    good(id)
                }
            },
            |k| resets.push(k),
            |_, _| 0,
            |_| (0, 0),
            || panic!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(resets, vec![0, 1, 4, 3, 2]);
    }

    #[test]
    fn retail_align_upgrade32_sub_43c490_eligibility_gates_and_override() {
        let base = Sub43c490Input {
            dword_853b64: 0x100,
            dword_853b5c: 0x40,
            dword_7c4bec: 1,
            dword_7c4be4: 0,
            dword_828fcc: 0,
            table_661968: [0, 0],
        };
        let target = Some(Sub43c490Target {
            field6: 1,
            flags_1f8: 0,
        });
        let mut slots = Vec::new();
        let mut kinds = Vec::new();
        let ret = sub_43c490_upgrade(
            1,
            &base,
            |s| {
                slots.push(s);
                target
            },
            |s| {
                kinds.push(s);
                3
            },
            |_| (None, None),
        );
        assert_eq!(ret, 1);
        assert_eq!(slots, vec![1]);
        assert_eq!(kinds, vec![1]);

        let mut slots2 = Vec::new();
        let ret = sub_43c490_upgrade(
            0,
            &Sub43c490Input {
                dword_7c4bec: 0,
                ..base
            },
            |s| {
                slots2.push(s);
                target
            },
            |_| 2,
            |_| (None, None),
        );
        assert_eq!(ret, 1);
        assert_eq!(slots2, vec![0]);

        let mut calls = 0;
        let ret = sub_43c490_upgrade(
            0,
            &Sub43c490Input {
                dword_853b64: 0x101,
                ..base
            },
            |_| {
                calls += 1;
                target
            },
            |_| 3,
            |_| (None, None),
        );
        assert_eq!(ret, 0);
        assert_eq!(calls, 0);

        for (input, tgt) in [
            (base, None),
            (
                base,
                Some(Sub43c490Target {
                    field6: 0,
                    flags_1f8: 0,
                }),
            ),
            (
                base,
                Some(Sub43c490Target {
                    field6: 1,
                    flags_1f8: 2,
                }),
            ),
            (
                Sub43c490Input {
                    dword_7c4be4: 2,
                    ..base
                },
                target,
            ),
            (
                Sub43c490Input {
                    table_661968: [2, 0],
                    ..base
                },
                target,
            ),
            (
                Sub43c490Input {
                    dword_828fcc: 9,
                    ..base
                },
                target,
            ),
        ] {
            let ret = sub_43c490_upgrade(0, &input, |_| tgt, |_| 3, |_| (None, None));
            assert_eq!(ret, 0, "input {input:?} target {tgt:?}");
        }
        for k in [0, 7, 4] {
            let ret = sub_43c490_upgrade(0, &base, |_| target, |_| k, |_| (None, None));
            assert_eq!(ret, i32::from(k == 4));
        }
        let ret = sub_43c490_upgrade(0, &base, |_| target, |_| 0, |_| (Some(19), Some(4)));
        assert_eq!(ret, 1);
        let ret = sub_43c490_upgrade(0, &base, |_| target, |_| 0, |_| (Some(19), None));
        assert_eq!(ret, 0);
        let ret = sub_43c490_upgrade(0, &base, |_| target, |_| 3, |_| (Some(18), Some(7)));
        assert_eq!(ret, 1);
    }

    #[test]
    fn retail_align_upgrade32_sub_42ede0_timers_handles_and_gain() {
        let make = || Sub42ede0State {
            active: vec![1; 32],
            voice_present: vec![0; 32],
            counter: vec![0; 32],
            reload_low: vec![0; 32],
            reload_high: vec![0; 32],
            handles: (0..32_u32).map(|i| 0x9000 + i).collect(),
            dword_7c3d00: 1000,
            voice_global_5aec04: true,
        };
        let mut st = make();
        st.reload_low[2] = 1;
        st.reload_high[2] = -1;
        st.handles[29] = 0x99;
        let mut low = Vec::new();
        let mut after_low = Vec::new();
        let mut high = Vec::new();
        let mut after_high = Vec::new();
        let mut a = Vec::new();
        let mut b = Vec::new();
        let mut c = Vec::new();
        let ret = sub_42ede0_upgrade(
            2,
            1024,
            0x1234,
            &mut st,
            |i| low.push(i),
            |i| after_low.push(i),
            |i| high.push(i),
            |i| after_high.push(i),
            || 125,
            |h| a.push(h),
            |h, g| b.push((h, g)),
            |h, arg, x| {
                c.push((h, arg, x));
                777
            },
        );
        assert_eq!(ret, 777);
        assert_eq!(st.reload_high[2], 125);
        assert_eq!(st.reload_low[2], 1);
        assert_eq!(st.counter[2], 1);
        assert_eq!(low, vec![2]);
        assert_eq!(after_low, vec![2]);
        assert!(high.is_empty() && after_high.is_empty());
        assert_eq!(a, vec![0x99]);
        assert_eq!(b, vec![(0x99, 5312)]);
        assert_eq!(c, vec![(0x99, 0x1234, 0)]);

        let mut st = make();
        st.voice_present[3] = 1;
        st.reload_low[3] = -1;
        st.reload_high[3] = 1;
        st.handles[30] = 0x77;
        st.voice_global_5aec04 = false;
        let mut low = Vec::new();
        let mut high = Vec::new();
        let mut after_high = Vec::new();
        let mut b = Vec::new();
        let mut c = Vec::new();
        let ret = sub_42ede0_upgrade(
            3,
            1000,
            0x2222,
            &mut st,
            |i| low.push(i),
            |_| {},
            |i| high.push(i),
            |i| after_high.push(i),
            || 250,
            |_| {},
            |h, g| b.push((h, g)),
            |h, arg, x| {
                c.push((h, arg, x));
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(st.reload_low[3], 250);
        assert_eq!(st.counter[3], 1);
        assert!(low.is_empty());
        assert_eq!(high, vec![3]);
        assert_eq!(after_high, vec![3]);
        assert_eq!(b, vec![(0x77, 5187)]);
        assert_eq!(c, vec![(0x77, 0, 0)]);

        let mut st = make();
        st.active[4] = 0;
        st.voice_present[16] = 1;
        st.reload_high[4] = -1;
        st.handles[16] = 0x44;
        let any = std::cell::Cell::new(0);
        let ret = sub_42ede0_upgrade(
            4,
            0,
            0,
            &mut st,
            |_| any.set(any.get() + 1),
            |_| any.set(any.get() + 1),
            |_| any.set(any.get() + 1),
            |_| any.set(any.get() + 1),
            || {
                any.set(any.get() + 1);
                0
            },
            |_| any.set(any.get() + 1),
            |_, _| any.set(any.get() + 1),
            |_, _, _| {
                any.set(any.get() + 1);
                0
            },
        );
        assert_eq!(ret, 4);
        assert_eq!(any.get(), 0);

        let mut st = make();
        st.voice_present[4] = 1;
        st.reload_low[4] = -1;
        st.reload_high[4] = -1;
        st.counter[4] = 0;
        st.handles[16] = 0x44;
        st.voice_global_5aec04 = false;
        let mut b = Vec::new();
        let ret = sub_42ede0_upgrade(
            4,
            2048,
            0,
            &mut st,
            |_| {},
            |_| {},
            |_| {},
            |_| {},
            || panic!("no reload expected"),
            |_| {},
            |h, g| b.push((h, g)),
            |h, arg, x| {
                assert_eq!((h, arg, x), (0x44, 0, 0));
                12
            },
        );
        assert_eq!(ret, 12);
        assert_eq!(b, vec![(0x44, 7875)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_414b30_voice_choices_and_tail() {
        let input = Sub414b30Input {
            dword_87ee74: 0,
            slot_6c8: 3,
            voice_1e8: 99,
        };
        let mut words = vec![0_u16; 16];
        let mut probe = Vec::new();
        let mut voice = Vec::new();
        let mut flag = Vec::new();
        let mut modes = VecDeque::from([5_i32, 6_i32]);
        let mut mode_calls = Vec::new();
        let mut resets = Vec::new();
        let mut setef0 = Vec::new();
        let mut setf20 = Vec::new();
        let ret = sub_414b30_upgrade(
            0x1234,
            &input,
            &mut words,
            |a| {
                probe.push(a);
                1
            },
            |eax, edx, ecx, ebx, stack| voice.push((eax, edx, ecx, ebx, stack)),
            |a| {
                assert_eq!(a, 0x1234);
                777
            },
            |e, v, b| flag.push((e, v, b)),
            |eax, edx, ebx| {
                mode_calls.push((eax, edx, ebx));
                modes.pop_front().unwrap()
            },
            |a, d| resets.push((a, d)),
            |v| setef0.push(v),
            |a| setf20.push(a),
            |_| 0,
            || 51,
        );
        assert_eq!(ret, 6);
        assert_eq!(words[6], 0xffff);
        assert_eq!(probe, vec![0x1234]);
        assert_eq!(
            voice,
            vec![(0, 1, 0x1234, 0x24, 99), (0, 0, 0x1234, 0x7b, 99)]
        );
        assert_eq!(flag, vec![(1, 777, 0x1234), (0, 777, 0x1234)]);
        assert_eq!(mode_calls, vec![(0, 1, 0x1234), (0, 0, 0x1234)]);
        assert!(resets.is_empty());
        assert_eq!(setef0, vec![1]);
        assert_eq!(setf20, vec![0x1234]);

        let mut words = vec![0_u16; 16];
        let mut voice = Vec::new();
        let ret = sub_414b30_upgrade(
            0x1234,
            &input,
            &mut words,
            |_| 0,
            |eax, edx, ecx, ebx, stack| voice.push((eax, edx, ecx, ebx, stack)),
            |_| 0,
            |_, _, _| {},
            |_, _, _| 1,
            |_, _| {},
            |_| {},
            |_| {},
            |_| 1,
            || 0,
        );
        assert_eq!(ret, 1);
        assert_eq!(voice[1], (0, 0, 0x1234, 0x26, 99));

        let mut words = vec![0_u16; 16];
        let calls = std::cell::Cell::new(0);
        let ret = sub_414b30_upgrade(
            1,
            &Sub414b30Input {
                dword_87ee74: 10,
                ..input
            },
            &mut words,
            |_| {
                calls.set(calls.get() + 1);
                0
            },
            |_, _, _, _, _| calls.set(calls.get() + 1),
            |_| {
                calls.set(calls.get() + 1);
                0
            },
            |_, _, _| calls.set(calls.get() + 1),
            |_, _, _| {
                calls.set(calls.get() + 1);
                0
            },
            |_, _| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
            |_| {
                calls.set(calls.get() + 1);
                0
            },
            || {
                calls.set(calls.get() + 1);
                0
            },
        );
        assert_eq!(ret, 14);
        assert_eq!(calls.get(), 0);
        assert_eq!(words[0], 0);
    }

    #[test]
    fn retail_align_upgrade32_sub_464480_load_chain_and_abort() {
        let mut f475 = VecDeque::from([10_i32, 35_i32]);
        let mut seen = Vec::new();
        let mut f475calls = Vec::new();
        let mut scale_seen = None;
        let mut f452 = Vec::new();
        let mut f473 = Vec::new();
        let mut f451320 = Vec::new();
        let tail = std::cell::RefCell::new(Vec::new());
        let outcome = sub_464480_upgrade(
            0x10,
            0x20,
            |a| {
                seen.push(("4734f0", a));
                0
            },
            |a| {
                f475calls.push(a);
                f475.pop_front().unwrap()
            },
            |a, s| {
                scale_seen = Some((a, s));
                5
            },
            |a, buf| {
                assert_eq!(a, 0x10);
                for (i, x) in buf.iter_mut().enumerate() {
                    *x = i as i32 + 1;
                }
                0
            },
            |a| {
                assert_eq!(a, 0x20);
                123
            },
            |buf, v15, v8| {
                f452.push((buf[0], v15));
                *v8 = 0x55;
                0
            },
            |a, z| {
                assert_eq!((a, z), (0x20, 0));
                77
            },
            |v| assert_eq!(v, 35.0),
            |id| {
                assert!(matches!(id, 0x16e | 0x32e | 0x2fd));
                0
            },
            |s, fmt, prog| {
                assert_eq!((s, fmt), (0, 0x593de3));
                assert_eq!(prog, 35.0);
            },
            || {},
            |a, v16, out| {
                f473.push((a, v16));
                *out = [1, 2, 3, 4];
            },
            |v| f451320.push(v),
            || tail.borrow_mut().push("4509d0"),
            || tail.borrow_mut().push("477220"),
            || tail.borrow_mut().push("5057a0"),
        );
        assert_eq!(outcome.returned, 1);
        assert!(outcome.completed);
        assert_eq!(outcome.buffer_12, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(outcome.value_15, 123);
        assert_eq!(outcome.value_16, 77);
        assert_eq!(outcome.bytes_26_29, [1, 2, 3, 4]);
        assert_eq!(outcome.value_8, 0x55);
        assert_eq!(seen, vec![("4734f0", 0x20)]);
        assert_eq!(f475calls, vec![0x20, 0x20]);
        assert_eq!(scale_seen, Some((0x10, -10.0)));
        assert_eq!(f452, vec![(1, 123)]);
        assert_eq!(f473, vec![(0x20, 77)]);
        assert_eq!(f451320, vec![0x55]);
        assert_eq!(*tail.borrow(), vec!["4509d0", "477220", "5057a0"]);

        let none = std::cell::Cell::new(0);
        let outcome = sub_464480_upgrade(
            1,
            2,
            |_| {
                none.set(none.get() + 1);
                0
            },
            |_| {
                none.set(none.get() + 1);
                10
            },
            |_, _| -1,
            |_, _| {
                none.set(none.get() + 1);
                0
            },
            |_| 0,
            |_, _, _| {
                none.set(none.get() + 1);
                0
            },
            |_, _| {
                none.set(none.get() + 1);
                0
            },
            |_| {},
            |_| 0,
            |_, _, _| {},
            || {},
            |_, _, _| none.set(none.get() + 1),
            |_| none.set(none.get() + 1),
            || none.set(none.get() + 1),
            || none.set(none.get() + 1),
            || none.set(none.get() + 1),
        );
        assert_eq!(outcome.returned, 0);
        assert!(!outcome.completed);
        assert_eq!(none.get(), 2);
    }

    #[test]
    fn retail_align_upgrade32_sub_415970_grid_offsets_and_mode() {
        let a1 = Sub415970Racer {
            slot: 0,
            racer_6c8: 1000,
        };
        let a2 = Sub415970Racer {
            slot: 1,
            racer_6c8: 2000,
        };
        let mut c525 = Vec::new();
        let mut emits = Vec::new();
        let mut gets = Vec::new();
        let mut flags = Vec::new();
        let mut modes = Vec::new();
        let ret = sub_415970_upgrade(
            a1,
            a2,
            0,
            5,
            0,
            |v| c525.push(v),
            |v| i32::from(v == 1),
            |eax, edx, ecx, ebx| {
                emits.push((eax, edx, ecx, ebx));
                31
            },
            |a| {
                gets.push(a);
                777
            },
            |e, v, b| flags.push((e, v, b)),
            |a, b, c| modes.push((a, b, c)),
        );
        assert_eq!(ret, 31);
        assert_eq!(c525, vec![0]);
        assert_eq!(
            emits,
            vec![
                (0, 1, 1, 2030),
                (0, 1, 1, 34),
                (0, 1, 2, 1030),
                (0, 1, 2, 33)
            ]
        );
        assert_eq!(gets, vec![1]);
        assert_eq!(flags, vec![(1, 777, 1)]);
        assert_eq!(modes, vec![(0, 1, 1)]);

        let mut emits2 = Vec::new();
        let mut gets2 = Vec::new();
        let ret = sub_415970_upgrade(
            a1,
            a2,
            0,
            5,
            0,
            |_| {},
            |_| 0,
            |eax, edx, ecx, ebx| {
                emits2.push((eax, edx, ecx, ebx));
                31
            },
            |a| {
                gets2.push(a);
                777
            },
            |_, _, _| {},
            |_, _, _| {},
        );
        assert_eq!(ret, 31);
        assert_eq!(
            emits2,
            vec![
                (0, 1, 1, 1030),
                (0, 1, 1, 2113),
                (0, 1, 1, 34),
                (0, 1, 2, 1030),
                (0, 1, 2, 33),
                (0, 1, 2, 116)
            ]
        );
        assert_eq!(gets2, vec![1]);

        let mut first = None;
        let _ = sub_415970_upgrade(
            a1,
            a2,
            3,
            5,
            77,
            |_| {},
            |_| 0,
            |eax, edx, ecx, ebx| {
                if first.is_none() {
                    first = Some((eax, edx, ecx, ebx));
                }
                0
            },
            |_| 0,
            |_, _, _| {},
            |_, _, _| {},
        );
        assert_eq!(first, Some((0, 1, 1, 1077)));
    }

    #[test]
    fn retail_align_upgrade32_sub_464670_progress_strings_and_dialog() {
        let mut ev = Vec::new();
        let mut text = Vec::new();
        let ret = sub_464670_upgrade(
            9,
            |_| 10,
            |_| 9.0,
            |id, stack| {
                text.push((id, stack));
                0x100
            },
            |_, _| panic!(),
            |_, _| panic!(),
            |_, _, _| panic!(),
            |a, b| ev.push((a, b)),
            |_| panic!(),
        );
        assert_eq!(ret.returned, 0);
        assert_eq!(ret.dword_6822a0, 0x100);
        assert_eq!(text, vec![(0x1ae, None)]);
        assert_eq!(ev, vec![(1, 0)]);

        let mut progress = VecDeque::from([20_i32, 35_i32]);
        let mut text = Vec::new();
        let mut fmt = Vec::new();
        let mut float_seen = None;
        let mut dialog = None;
        let ret = sub_464670_upgrade(
            9,
            |_| progress.pop_front().unwrap(),
            |_| 20.5,
            |id, stack| {
                text.push((id, stack));
                match id {
                    0x16d => 0xaa,
                    0x16e => 0xbb,
                    0x32e => 0xcc,
                    0x2fd => 0xdd,
                    _ => 0,
                }
            },
            |a, b| {
                assert_eq!((a, b), (0x68bfd4, 0x6822b8));
                (100, 200)
            },
            |v, buf| {
                float_seen = Some(v);
                buf[0] = 1;
            },
            |a, b, c| fmt.push((a, b, c)),
            |_, _| panic!("low branch must not call 481E40"),
            |d| dialog = Some(d),
        );
        assert_eq!(ret.dword_6822a0, 0xaa);
        assert_eq!(ret.dword_6822a4, 100);
        assert_eq!(ret.dword_6822a8, 200);
        assert_eq!(ret.dword_6822ac, 0xcc);
        assert_eq!(ret.dword_6822b0, 0xdd);
        assert_eq!(float_seen, Some(35.0));
        assert_eq!(fmt, vec![(0xaa, 0x593de3, 0xbb)]);
        assert_eq!(
            dialog,
            Some(Sub464670Dialog {
                eax: 3,
                edx: 0x6822a0,
                ecx: 0x6822ac,
                ebx: 2,
                stack: [0, 0, 0, 0x464600]
            })
        );
        assert_eq!(
            text,
            vec![
                (0x16d, None),
                (0x16e, Some(1)),
                (0x32e, None),
                (0x2fd, None)
            ]
        );
    }

    #[test]
    fn retail_align_upgrade32_sub_48a910_word_counter_branches() {
        let mut st = Sub48a910State::default();
        st.set_word(0x5e, 2);
        st.set_word(0x60, 10);
        st.set_word(0x62, 0);
        st.set_word(0x64, 0);
        let mut sizes = Vec::new();
        let mut a8a0 = 0;
        let mut a740 = 0;
        let ret = sub_48a910_upgrade(
            0x10,
            42,
            0,
            &mut st,
            |_| 0,
            |a| {
                assert_eq!(a, 0x10);
                sizes.push(1);
                0
            },
            |a| {
                assert_eq!(a, 0x10);
                a8a0 += 1;
            },
            |a| {
                assert_eq!(a, 0x10);
                a740 += 1;
            },
        );
        assert_eq!(ret, 42);
        assert_eq!(sizes.len(), 2);
        assert_eq!(st.word(0x62), 0);
        assert_eq!(a8a0, 1);
        assert_eq!(a740, 1);

        let mut st = Sub48a910State::default();
        st.set_word(0x60, 10);
        st.set_word(0x64, 0);
        let mut sizes = Vec::new();
        let mut a8a0 = 0;
        let mut a740 = 0;
        let ret = sub_48a910_upgrade(
            0x20,
            7,
            1,
            &mut st,
            |_| 1,
            |_| {
                sizes.push(1);
                100
            },
            |_| a8a0 += 1,
            |_| a740 += 1,
        );
        assert_eq!(ret, 7);
        assert_eq!(sizes.len(), 1);
        assert_eq!(st.word(0x64), 1);
        assert_eq!(st.word(0x62), 0);
        assert_eq!(a8a0, 0);
        assert_eq!(a740, 0);

        let mut st = Sub48a910State::default();
        st.set_word(0x60, 10);
        st.set_word(0x64, 200);
        let mut sizes = Vec::new();
        let mut a8a0 = 0;
        let ret = sub_48a910_upgrade(
            0x30,
            7,
            1,
            &mut st,
            |_| 1,
            |_| {
                sizes.push(1);
                100
            },
            |_| a8a0 += 1,
            |_| {},
        );
        assert_eq!(ret, 7);
        assert_eq!(sizes.len(), 3);
        assert_eq!(st.word(0x64), 99);
        assert_eq!(st.word(0x62), 1);
        assert_eq!(a8a0, 0);
    }

    #[test]
    fn retail_align_upgrade32_sub_402c40_track_gate_and_speed_scale() {
        let base = Sub402c40Racer {
            id: 0x10,
            field_1456: 0x3000,
            field_1460: 0x4000,
            field_1460_first: 5,
            field_1456_flags_1f8: 4,
            field_1456_5f4: 0,
            field_1449: 0,
            field_804: 0.0,
            field_807: 0,
        };
        let zero = Sub402c40Globals {
            dword_5cb41c: 50,
            dword_5cb424: 0,
            dword_7c4cf0: 0,
            dword_7c4cf8: 0,
        };
        let mut r = base;
        let mut cf = Vec::new();
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &zero,
            |_, _, _| panic!(),
            |_, _| panic!(),
            |a, b| cf.push((a, b)),
            |id| {
                assert_eq!(id, 0x10);
                2.0
            },
        );
        assert_eq!(outcome.returned, 0x10);
        assert_eq!(outcome.field_804, 2.0);
        assert_eq!(outcome.field_807, 0);
        assert_eq!(cf, vec![(7, 1), (7, 1)]);

        let mut r = base;
        let scaled = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_7c4cf8: 1,
                ..zero
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _| {},
            |_| 2.0,
        );
        assert_eq!(scaled.returned, 0x10);
        assert!(approx(scaled.field_804, 1.6));

        let mut r = Sub402c40Racer {
            field_1456_5f4: 1,
            ..base
        };
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_7c4cf8: 1,
                ..zero
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _| {},
            |_| 2.0,
        );
        assert_eq!(outcome.returned, 0x3000);
        assert_eq!(outcome.field_804, 2.0);

        let mut r = Sub402c40Racer {
            field_1456_flags_1f8: 0,
            ..base
        };
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_7c4cf8: 1,
                ..zero
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _| {},
            |_| 2.0,
        );
        assert_eq!(outcome.returned, 0x3000);

        let mut r = Sub402c40Racer {
            field_1449: 2,
            ..base
        };
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_7c4cf0: 1,
                ..zero
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            |_, _| {},
            |_| 2.0,
        );
        assert_eq!(outcome.field_807, 0);

        let mut r = base;
        let mut got = Vec::new();
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_5cb424: 1,
                ..zero
            },
            |id, a, b| {
                got.push((id, a.to_bits(), b.to_bits()));
                111
            },
            |_, _| panic!(),
            |_, _| {},
            |_| panic!(),
        );
        assert_eq!(outcome.returned, 111);
        assert_eq!(got, vec![(0x10, 0x3f4c_cccd, 0)]);

        let mut r = Sub402c40Racer {
            field_1456: 0,
            ..base
        };
        let mut got = Vec::new();
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &zero,
            |id, a, b| {
                got.push((id, a.to_bits(), b.to_bits()));
                222
            },
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(outcome.returned, 222);
        assert_eq!(got, vec![(0x10, 0x3f98_51ec, 0)]);

        let mut r = base;
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &Sub402c40Globals {
                dword_5cb41c: -13,
                ..zero
            },
            |_, _, _| panic!(),
            |id, one| {
                assert_eq!((id, one), (0x10, 1));
                333
            },
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(outcome.returned, 333);
        let mut r = Sub402c40Racer {
            field_1460_first: 2,
            ..base
        };
        let outcome = sub_402c40_upgrade(
            &mut r,
            7,
            &zero,
            |_, _, _| panic!(),
            |_, _| 444,
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(outcome.returned, 444);
    }

    #[test]
    fn retail_align_upgrade32_sub_48b720_wide_and_narrow_tables() {
        let src1: [u32; 24] = std::array::from_fn(|i| i as u32 + 1);
        let src2: [u32; 24] = std::array::from_fn(|i| i as u32 + 101);
        let mut st = Sub48b720State {
            dword_728cd0: 0,
            dword_728b3c: [0; 24],
            dword_728b9c: [0; 24],
            dword_728cc4: -1,
            dword_728cc8: 0,
            dword_728ccc: 0,
            dword_728b10: 9,
            dword_728bfc: [0; 10],
        };
        let mut maps = Vec::new();
        let mut eight = Vec::new();
        let mut fmts = Vec::new();
        let mut finals = Vec::new();
        let ret = sub_48b720_upgrade(
            0x55,
            true,
            &src1,
            Some(&src2),
            7,
            8,
            &mut st,
            || 511,
            |x| {
                maps.push(x);
                if x == 7 {
                    100
                } else {
                    200
                }
            },
            |flag, a1| {
                eight.push((flag, a1));
                if flag == 1 {
                    [7; 10]
                } else {
                    [9; 10]
                }
            },
            |a1, name| {
                assert_eq!((a1, name), (0x55, 0x5966f0));
                0x777
            },
            |record, fmt| fmts.push((record, fmt)),
            |record| finals.push(record),
        );
        assert_eq!(ret, 0);
        assert_eq!(st.dword_728cd0, 0x55);
        assert_eq!(st.dword_728b3c, src1);
        assert_eq!(st.dword_728b9c, src2);
        assert_eq!(st.dword_728cc4, 1);
        assert_eq!(st.dword_728cc8, 100);
        assert_eq!(st.dword_728ccc, 200);
        assert_eq!(eight, vec![(1, 0x55), (0, 0x55)]);
        assert_eq!(st.dword_728b10, 0);
        assert_eq!(st.dword_728bfc, [7; 10]);
        assert_eq!(maps, vec![7, 8]);
        assert_eq!(fmts, vec![(0x777, 0x5966fc)]);
        assert_eq!(finals, vec![0x777]);

        let mut st2 = Sub48b720State {
            dword_728cd0: 0,
            dword_728b3c: [0; 24],
            dword_728b9c: [55; 24],
            dword_728cc4: -1,
            dword_728cc8: 0,
            dword_728ccc: 0,
            dword_728b10: 9,
            dword_728bfc: [0; 10],
        };
        let mut eight2 = Vec::new();
        let mut fmts2 = Vec::new();
        let ret = sub_48b720_upgrade(
            0x66,
            false,
            &src1,
            None,
            3,
            4,
            &mut st2,
            || 512,
            |_| 0,
            |flag, a1| {
                eight2.push((flag, a1));
                [3; 10]
            },
            |_, _| 0x888,
            |record, fmt| fmts2.push((record, fmt)),
            |_| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(st2.dword_728b3c, src1);
        assert_eq!(st2.dword_728b9c, [55; 24]);
        assert_eq!(st2.dword_728cc4, 0);
        assert_eq!(eight2, vec![(0, 0x66)]);
        assert_eq!(st2.dword_728b10, 0);
        assert_eq!(fmts2, vec![(0x888, 0x596701)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_4648b0_flags_callbacks_and_string() {
        let mut st = Sub4648b0State::default();
        let mut finds = Vec::new();
        let mut stores = Vec::new();
        let mut base1b = Vec::new();
        let mut names = Vec::new();
        let tails = std::cell::RefCell::new(Vec::new());
        let ret = sub_4648b0_upgrade(
            0x55,
            0,
            &mut st,
            |a1, name| {
                finds.push((a1, name));
                match name {
                    0x593dea => 0x101,
                    0x593df9 => 0x102,
                    _ => 0x103,
                }
            },
            |obj, off, value| stores.push((obj, off, value)),
            |obj, one| base1b.push((obj, one)),
            |a, b, v| {
                assert_eq!((a, b), (1, 0x7c4b80));
                *v = 0;
            },
            |id, a, b| {
                names.push((id, a, b));
                0x999
            },
            |a, b| tails.borrow_mut().push(format!("481e40 {a} {b}")),
            || tails.borrow_mut().push("464850".to_string()),
            || tails.borrow_mut().push("5057c0".to_string()),
            |a| tails.borrow_mut().push(format!("4647a0 {a}")),
            || tails.borrow_mut().push("476b20".to_string()),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            finds,
            vec![(0x55, 0x593dea), (0x55, 0x593df9), (0x55, 0x593e0c)]
        );
        assert_eq!(
            stores,
            vec![
                (0x101, 0x84, 0x464670),
                (0x102, 0x10c, 0x541270),
                (0x103, 0x84, 0x464550)
            ]
        );
        assert_eq!(base1b, vec![(0x102, 1)]);
        assert_eq!(names, vec![(0xfb, 0x682308, 0x400)]);
        assert_eq!(st.dword_682308, 0x999);
        assert_eq!((st.g1_flags, st.g2_flags, st.g3_flags), (0, 0x80, 0x80));
        assert_eq!(
            *tails.borrow(),
            vec!["481e40 1 0", "464850", "5057c0", "4647a0 85", "476b20"]
        );

        let mut st = Sub4648b0State {
            g1_flags: 0x80,
            g2_flags: 0x80,
            g3_flags: 0x80,
            dword_682308: 0,
            dword_682310_nonzero: true,
        };
        let tails = std::cell::RefCell::new(Vec::new());
        let ret = sub_4648b0_upgrade(
            0x55,
            1,
            &mut st,
            |_, _| 0x200,
            |_, _, _| {},
            |_, _| {},
            |a, b, v| {
                assert_eq!((a, b), (1, 0x7c4b80));
                *v = 1;
            },
            |_, _, _| panic!(),
            |_, _| panic!(),
            || panic!(),
            || panic!(),
            |_| tails.borrow_mut().push("4647a0"),
            || tails.borrow_mut().push("476b20"),
        );
        assert_eq!(ret, 0);
        assert_eq!((st.g1_flags, st.g2_flags, st.g3_flags), (0x80, 0, 0));
        assert_eq!(st.dword_682308, 0);
        assert_eq!(*tails.borrow(), vec!["4647a0", "476b20"]);
    }

    #[test]
    fn retail_align_upgrade32_sub_406d70_heading_and_fallback() {
        let mut r = Sub406d70Racer {
            id: 0x10,
            field_19c: 20.0,
            field_144: 0,
            field_f8: 1080,
            field_8: 0.0,
            field_10: 0.0,
            field_2a4: 0.0,
        };
        let mut indices = Vec::new();
        let mut angles = Vec::new();
        sub_406d70_upgrade(
            &mut r,
            1087,
            |i| {
                indices.push(i);
                (1.0, 2.0)
            },
            |dx, dz| {
                angles.push((dx, dz));
                -0.25
            },
            |_| panic!(),
        );
        assert_eq!(indices, vec![3]);
        assert_eq!(angles, vec![(1.0, 2.0)]);
        assert_eq!(r.field_2a4, 0.75);

        let mut r = Sub406d70Racer {
            field_19c: 10.0,
            field_2a4: 0.25,
            ..r
        };
        let mut fell = Vec::new();
        sub_406d70_upgrade(
            &mut r,
            1087,
            |_| panic!(),
            |_, _| panic!(),
            |id| fell.push(id),
        );
        assert_eq!(fell, vec![0x10]);
        assert_eq!(r.field_2a4, 0.25);

        let mut r = Sub406d70Racer {
            field_144: 1,
            field_2a4: 0.0,
            ..r
        };
        let mut indices = Vec::new();
        let mut angles = Vec::new();
        sub_406d70_upgrade(
            &mut r,
            1087,
            |i| {
                indices.push(i);
                (2.0, 3.0)
            },
            |dx, dz| {
                angles.push((dx, dz));
                0.5
            },
            |_| panic!(),
        );
        assert_eq!(indices, vec![1085]);
        assert_eq!(angles, vec![(2.0, 3.0)]);
        assert_eq!(r.field_2a4, 0.5);
    }

    #[test]
    fn retail_align_upgrade32_sub_484fb0_table_index_and_strings() {
        let mut texts = Vec::new();
        let mut fmts = Vec::new();
        let mut frees = Vec::new();
        let ret = sub_484fb0_upgrade(
            0x10,
            2,
            3,
            1,
            &[10, 20, 30, 40],
            |_| 1,
            |a, n| {
                assert_eq!((a, n), (0x10, 0x10));
                Some(0x5000)
            },
            |index| {
                assert_eq!(index, 49 * 2 + 7 * 3);
                5
            },
            |p| {
                assert_eq!(p, 0x5000);
                1
            },
            |p| {
                assert_eq!(p, 0x5000);
                1
            },
            |i| {
                assert_eq!(i, 2);
                77
            },
            |id| {
                texts.push(id);
                (id + 1000) as u32
            },
            |dest, fmt, args| fmts.push((dest, fmt, args)),
            |v| {
                assert_eq!(v, 20);
                v as u32 + 2000
            },
            |p| {
                frees.push(p);
                1234
            },
        );
        assert_eq!(ret, 1234);
        assert_eq!(texts, vec![0x30e, 77, 5 + 0x12d]);
        assert_eq!(
            fmts,
            vec![
                (0x726ef0, 0x5961c4, vec![1077, 1000 + 0x30e]),
                (0x726f68, 0x5961cb, vec![1306]),
                (0x726fe0, 0x5961ce, vec![2020]),
            ]
        );
        assert_eq!(frees, vec![0x5000]);

        let mut texts = Vec::new();
        let ret = sub_484fb0_upgrade(
            0x10,
            2,
            3,
            1,
            &[10, 20],
            |_| 1,
            |_, _| Some(0x5000),
            |_| 19,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |id| {
                texts.push(id);
                0
            },
            |_, _, _| panic!(),
            |_| panic!(),
            |_| 55,
        );
        assert_eq!(ret, 55);
        assert!(texts.is_empty());

        let ret = sub_484fb0_upgrade(
            0x10,
            0,
            0,
            0,
            &[],
            |_| 0,
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
        let ret = sub_484fb0_upgrade(
            0x10,
            2,
            3,
            1,
            &[10],
            |_| 1,
            |_, _| None,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
        let ret = sub_484fb0_upgrade(
            0x10,
            2,
            3,
            1,
            &[10],
            |_| 1,
            |_, _| Some(0x6000),
            |_| 5,
            |_| 0,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |p| {
                assert_eq!(p, 0x6000);
                88
            },
        );
        assert_eq!(ret, 88);
    }

    #[test]
    fn retail_align_upgrade32_sub_41b2d0_direction_and_loop() {
        let racer = Sub41b2d0Racer {
            id: 0x10,
            field_5a9: 0,
            field_f8: 100,
        };
        let mut get_args = Vec::new();
        let mut probes = Vec::new();
        let mut steps = Vec::new();
        let ret = sub_41b2d0_upgrade(
            &racer,
            0,
            0,
            1087,
            |id, v, a, b| {
                get_args.push((id, v.to_bits(), a, b));
                50
            },
            |index, v9| {
                probes.push((index, v9));
                1
            },
            |v8, index| {
                steps.push((v8, index));
                if steps.len() == 1 {
                    0.7
                } else {
                    0.5
                }
            },
        );
        assert_eq!(ret, 106);
        assert_eq!(get_args, vec![(0x10, 1.7_f32.to_bits(), 4, 0x14)]);
        assert_eq!(probes, vec![(104, 50), (105, 50), (106, 50)]);
        assert_eq!(steps, vec![(100, 105), (100, 106)]);

        let mut probes = Vec::new();
        let ret = sub_41b2d0_upgrade(
            &Sub41b2d0Racer {
                field_f8: 550,
                ..racer
            },
            0,
            10,
            1087,
            |_, _, _, _| 50,
            |index, v9| {
                probes.push((index, v9));
                0
            },
            |_, _| panic!(),
        );
        assert_eq!(ret, 50);
        assert!(probes.is_empty());

        let mut probes = Vec::new();
        let ret = sub_41b2d0_upgrade(
            &Sub41b2d0Racer {
                field_5a9: 2,
                field_f8: 0,
                ..racer
            },
            0,
            0,
            1087,
            |_, _, _, _| 50,
            |index, v9| {
                probes.push((index, v9));
                0
            },
            |_, _| panic!(),
        );
        assert_eq!(ret, 1083);
        assert_eq!(probes, vec![(1083, 50)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_4a89e0_field_text_and_period_wrap() {
        let menu = Sub4a89e0Menu {
            id: 1,
            field_58: 0x9000,
            field_5c: 1 << 16,
            field_60: 0x9100,
            field_64: 0x9200,
            word_c: 20,
            word_e: 8,
        };
        let mut m = menu;
        let mut begin = Vec::new();
        let mut measures = Vec::new();
        let mut draws = Vec::new();
        let ret = sub_4a89e0_upgrade(
            &mut m,
            0,
            0,
            |v| begin.push(v),
            |text, edx| {
                measures.push((text, edx));
                if text == 0x9000 {
                    30
                } else {
                    7
                }
            },
            |text, x, h, flags, y, color| draws.push((text, x, h, flags, y, color)),
        );
        assert_eq!(ret, 0);
        assert_eq!(begin, vec![0]);
        assert_eq!(
            draws,
            vec![
                (0x9000, 20, 8, 0, 0, 0xff34_f9d5),
                (0x9200, 60, 8, 0, 0, 0xff34_f9d5),
                (0x598082, 67, 8, 0, 0, 0xff34_f9d5),
            ]
        );
        assert_eq!(measures, vec![(0x9000, 0), (0x9200, 0)]);
        assert_eq!(m.field_5c >> 16, 2);
        assert_eq!(m.field_5c & 0xffff, 0);

        let mut m = Sub4a89e0Menu {
            field_5c: (15 << 16) | 0x55,
            ..menu
        };
        let mut measures = Vec::new();
        let mut draws = Vec::new();
        let ret = sub_4a89e0_upgrade(
            &mut m,
            1,
            0,
            |_| {},
            |text, _| {
                measures.push(text);
                30
            },
            |text, x, _, _, _, color| draws.push((text, x, color)),
        );
        assert_eq!(ret, 0);
        assert_eq!(measures, vec![0x9000]);
        assert_eq!(draws.len(), 2);
        assert_eq!(draws[1].0, 0x9200);
        assert_eq!(draws[0].2, 0xffff_e440);
        assert_eq!(m.field_5c >> 16, 16);
        assert_eq!(m.field_5c & 0xffff, 0x55);

        let mut m = Sub4a89e0Menu {
            field_58: 0,
            field_5c: 0,
            ..menu
        };
        let mut draws = Vec::new();
        let ret = sub_4a89e0_upgrade(
            &mut m,
            0,
            5,
            |_| {},
            |_, _| panic!(),
            |text, x, _, _, _, _| draws.push((text, x)),
        );
        assert_eq!(ret, 0);
        assert_eq!(draws, vec![(0x9100, 35)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_4a0b10_reconnect_paths_and_copies() {
        let mut flag = 9_u8;
        let out = sub_4a0b10_upgrade(
            3,
            &mut flag,
            0,
            0,
            0,
            || panic!(),
            || panic!(),
            || panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(out.returned, 2);
        assert_eq!(out.out_flag, 1);
        assert_eq!(flag, 1);

        let mut flag = 9_u8;
        let out = sub_4a0b10_upgrade(
            2,
            &mut flag,
            0,
            0,
            0,
            || panic!(),
            || panic!(),
            || panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(out.returned, 0);
        assert_eq!(out.out_flag, 0);
        assert_eq!(flag, 0);

        let mut flag = 0_u8;
        let out = sub_4a0b10_upgrade(
            1,
            &mut flag,
            0,
            0,
            0,
            || 1,
            || panic!(),
            || panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(out.returned, 2);
        assert_eq!(out.out_flag, 1);

        let mut flag = 0_u8;
        let out = sub_4a0b10_upgrade(
            1,
            &mut flag,
            1,
            0,
            0,
            || 2,
            || panic!(),
            || panic!(),
            || panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(out.returned, 0);
        assert_eq!(out.copied_72b700, "");

        let mut flag = 0_u8;
        let mut b80 = 0;
        let mut post = Vec::new();
        let out = sub_4a0b10_upgrade(
            1,
            &mut flag,
            0,
            1,
            0,
            || 0,
            || 0,
            || "hello".to_string(),
            || b80 += 1,
            |fnptr, arg| post.push((fnptr, arg)),
            |_| panic!(),
        );
        assert_eq!(out.returned, 2);
        assert_eq!(out.copied_72b700, "hello");
        assert_eq!(out.copied_7c4b30, "");
        assert!(out.post_callback_called);
        assert_eq!(out.post_arg, 0x300);
        assert_eq!(post, vec![(0x4a0b10, 0x300)]);
        assert_eq!(b80, 1);

        let mut flag = 0_u8;
        let mut b80 = 0;
        let out = sub_4a0b10_upgrade(
            1,
            &mut flag,
            0,
            0,
            1,
            || 0,
            || 1,
            || "abc".to_string(),
            || b80 += 1,
            |_, _| panic!(),
            |f| {
                *f = 7;
                42
            },
        );
        assert_eq!(out.returned, 42);
        assert_eq!(out.copied_72b700, "abc");
        assert_eq!(out.copied_7c4b30, "abc");
        assert!(!out.post_callback_called);
        assert_eq!(b80, 1);
        assert_eq!(flag, 7);

        let mut flag = 0_u8;
        let out = sub_4a0b10_upgrade(
            1,
            &mut flag,
            0,
            0,
            0,
            || 0,
            || 1,
            || "abc".to_string(),
            || {},
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(out.returned, 2);
        assert_eq!(out.copied_7c4b30, "abc");
    }

    #[test]
    fn retail_align_upgrade32_sub_460a90_input_mapping_and_nibble_flags() {
        let input = Sub460a90Input {
            byte_81a894: 0x80,
            byte_81a895: 5,
            byte_81a896: 9,
            byte_81a897: 0x36,
            dword_7c4cd8: 0,
            dword_7c4bec: 0,
            dword_661a68: 0,
            dword_661a7c: 0,
        };
        let mut r = Sub460a90Racer {
            id: 0x77,
            field_1e8: 1,
            field_453: 33,
            field_474_c: 0xaa,
            field_1f8: 0,
            f_5f4: 2,
            ..Sub460a90Racer::default()
        };
        let mut init = Vec::new();
        let mut throttle = Vec::new();
        let mut modes = Vec::new();
        let mut steer = Vec::new();
        sub_460a90_upgrade(
            &mut r,
            &input,
            |id| init.push(id),
            |b| {
                throttle.push(b);
                111
            },
            |f| {
                modes.push(f);
                1
            },
            |b| {
                steer.push(b);
                222
            },
            |_, _| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(init, vec![0x77]);
        assert_eq!(throttle, vec![5]);
        assert_eq!(modes, vec![1]);
        assert_eq!(steer, vec![33]);
        assert_eq!(r.f_44c, 111);
        assert_eq!(r.f_44d, 9);
        assert_eq!(r.f_460, -128);
        assert_eq!(r.f_44e, 222);
        assert_eq!(
            (r.f_455, r.f_456, r.f_45a, r.f_45b, r.f_46c, r.f_46d, r.f_46e),
            (1, 1, 1, 0, 0, 0, 0)
        );
        assert_eq!(r.f_5f4, 2);

        let input2 = Sub460a90Input {
            byte_81a894: 0x7f,
            byte_81a897: 0x25,
            dword_661a68: 1,
            ..input
        };
        let mut r2 = Sub460a90Racer {
            id: 0x78,
            field_1e8: 1,
            field_453: 44,
            field_474_c: 0xbb,
            f_5f4: 2,
            ..Sub460a90Racer::default()
        };
        let mut steer460 = Vec::new();
        let mut follow = Vec::new();
        sub_460a90_upgrade(
            &mut r2,
            &input2,
            |_| {},
            |_| 0,
            |_| 0,
            |_| panic!(),
            |v, u| {
                steer460.push((v, u));
                222
            },
            |_| panic!(),
            |_, _| panic!(),
            |id| follow.push(id),
        );
        assert_eq!(steer460, vec![(44, 0xbb)]);
        assert_eq!(r2.f_44e, 222);
        assert_eq!(r2.f_5f4, 0);
        assert_eq!((r2.f_455, r2.f_456, r2.f_45a), (0, 1, 0));
        assert_eq!(follow, vec![0x78]);
        assert_eq!(r2.f_460, 127);

        let input3 = Sub460a90Input {
            byte_81a897: 2,
            dword_7c4cd8: 1,
            dword_7c4bec: 1,
            dword_661a68: 0,
            dword_661a7c: 0,
            ..input
        };
        let mut r3 = Sub460a90Racer {
            id: 0x79,
            field_1e8: 1,
            field_453: 1,
            field_1f8: 0x20,
            ..Sub460a90Racer::default()
        };
        let calls = std::cell::RefCell::new(Vec::new());
        sub_460a90_upgrade(
            &mut r3,
            &input3,
            |_| {},
            |_| 0,
            |_| 0,
            |_| 0,
            |_, _| 0,
            |id| calls.borrow_mut().push(("c0a0", id)),
            |id, one| calls.borrow_mut().push(("8fc0", id)),
            |_| panic!(),
        );
        assert_eq!(*calls.borrow(), vec![("8fc0", 0x79)]);
        let input4 = Sub460a90Input {
            dword_7c4bec: 0,
            ..input3
        };
        calls.borrow_mut().clear();
        sub_460a90_upgrade(
            &mut r3,
            &input4,
            |_| {},
            |_| 0,
            |_| 0,
            |_| 0,
            |_, _| 0,
            |id| calls.borrow_mut().push(("c0a0", id)),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(*calls.borrow(), vec![("c0a0", 0x79)]);
    }

    #[test]
    fn retail_align_upgrade32_sub_429d70_round_reset_and_probe_masks() {
        let mut st = Sub429d70State::default();
        st.buckets[0] = Sub429d70Bucket {
            flags_5cecc0: 9,
            flags_5cecc8: 8,
            flags_5cecd0: 7,
            flags_5ceff8: 6,
            dword_5cf000: 5,
            dword_5cf040: 4,
            dword_5cf020: 3,
        };
        st.byte_7c4d30 = 0x10;
        let reset = std::cell::RefCell::new(Vec::new());
        let calls = std::cell::RefCell::new(Vec::new());
        let mut probes = Vec::new();
        let ret = sub_429d70_upgrade(
            1,
            1,
            1000,
            7,
            8,
            &mut st,
            || reset.borrow_mut().push("c510"),
            || reset.borrow_mut().push("c550"),
            |v| calls.borrow_mut().push(format!("525100 {v}")),
            || calls.borrow_mut().push("4f7340".to_string()),
            || {
                calls.borrow_mut().push("429d20".to_string());
                0x555
            },
            || calls.borrow_mut().push("42e880".to_string()),
            || calls.borrow_mut().push("4217c0".to_string()),
            |a, b| calls.borrow_mut().push(format!("54a5f0 {a} {b}")),
            |id| {
                probes.push(id);
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(probes, vec![0x13, 0x26, 0x24, 0x24, 0x2e, 0x11]);
        assert_eq!(st.byte_7c4d30, 0xd0);
        assert_eq!(st.byte_5aebf0, 4);
        assert_eq!(*reset.borrow(), vec!["c510", "c550"]);
        assert_eq!(calls.borrow().iter().filter(|c| *c == "4f7340").count(), 8);
        assert_eq!(
            calls.borrow().iter().filter(|c| *c == "525100 0").count(),
            1
        );
        assert!(calls.borrow().contains(&"54a5f0 120 0".to_string()));
        assert_eq!(st.byte_5cf087, 64);
        assert_eq!(st.byte_5cf094, 0);
        assert_eq!(st.dword_5cf088, 0x555);
        assert_eq!(st.dword_5cf08c, -1);
        assert_eq!(st.dword_5aebfc, 7);
        assert_eq!(st.dword_5aec00, 8);
        assert_eq!(st.dword_5cefdc, 0);
        for b in &st.buckets {
            assert_eq!(b.flags_5cecc0, 0);
            assert_eq!(b.flags_5cecc8, 0);
            assert_eq!(b.flags_5cecd0, 0);
            assert_eq!(b.flags_5ceff8, 0);
            assert_eq!(b.dword_5cf000, 0);
            assert_eq!(b.dword_5cf040, 0);
            assert_eq!(b.dword_5cf020, 1000);
        }

        let mut st = Sub429d70State::default();
        let mut probes = Vec::new();
        let ret = sub_429d70_upgrade(
            0,
            0,
            5,
            7,
            8,
            &mut st,
            || panic!(),
            || panic!(),
            |_| {},
            || {},
            || 0,
            || {},
            || {},
            |_, _| {},
            |id| {
                probes.push(id);
                i32::from(id != 0x2e)
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(probes, vec![0x13, 0x26, 0x24, 0x24, 0x2e]);
        assert_eq!(st.byte_7c4d30, 0x40);
        assert_eq!(st.dword_5aebfc, 0);
        assert_eq!(st.dword_5aec00, 0);
        assert_eq!(st.byte_5aebf0, 0);
    }

    #[test]
    fn round641_s7_460a90_live_racer_oracle() {
        // Round 641 observed-state oracle on the 48 live racer objects in the
        // seven dumps (dialog has 661A60=0).  Before calling dump 0x460A90 the
        // +0x44E byte was 2 for 24 racers, 1 for 3, 0 for 21; after the call
        // it equals the racer's gear (2 for 24, 1 for 24) and +0x44C/+0x44D/
        // +0x460/+0x5F4 stay 0.  all input globals are 0 and 7C4D84[0]=1.
        // Tuple: (gear, +44E before, count).  Every slot's 488 field is its
        // slot index 0..7, so only slot 0 takes the 4DF4B0 branch.
        const TRANSITIONS: [(u8, u8, usize); 3] = [(2, 2, 24), (1, 1, 3), (1, 0, 21)];
        let input = Sub460a90Input {
            dword_661a68: 7,
            ..Sub460a90Input::default()
        };
        let mut total = 0usize;
        for &(gear, before_44e, count) in &TRANSITIONS {
            for k in 0..count {
                let slot = if gear == 2 {
                    k % 8
                } else if before_44e == 1 {
                    0
                } else {
                    1 + k % 7
                };
                let mut r = Sub460a90Racer {
                    field_1e8: slot as u32,
                    f_44e: before_44e,
                    ..Sub460a90Racer::default()
                };
                let mut seen_tail = 0usize;
                sub_460a90_upgrade(
                    &mut r,
                    &input,
                    |_| {},
                    |_| 0,
                    |slot| i32::from(slot == 0),
                    |_| gear,
                    |_, _| gear,
                    |_| panic!(),
                    |_, _| panic!(),
                    |_| seen_tail += 1,
                );
                assert_eq!(r.f_44e, gear);
                assert_eq!((r.f_44c, r.f_44d, r.f_460, r.f_5f4), (0, 0, 0, 0));
                assert_eq!((r.f_455, r.f_456, r.f_45a, r.f_45b), (0, 0, 0, 0));
                assert_eq!((r.f_46c, r.f_46d, r.f_46e), (0, 0, 0));
                assert_eq!(seen_tail, 1);
                total += 1;
            }
        }
        assert_eq!(total, 48);
        assert_eq!(TRANSITIONS.iter().map(|t| t.2).sum::<usize>(), 48);
        let gear_sum: usize = TRANSITIONS.iter().map(|t| t.0 as usize * t.2).sum();
        assert_eq!(gear_sum, 24 * 2 + 24);
        assert_eq!(
            TRANSITIONS
                .iter()
                .map(|t| t.0 as usize * t.2)
                .sum::<usize>(),
            72
        );
    }
}
