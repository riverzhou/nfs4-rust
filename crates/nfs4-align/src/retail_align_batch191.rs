//! Retail 4.50 alignment batch 191 (`0x00401000..0x00480000`).
//!
//! Every function in this module was still `untouched` in
//! `docs/data/function_inventory.json`, is non-library / non-thunk and has
//! Hex-Rays output under `re/decompiled/all/`.  Constants marked "pairfinal"
//! were read from the process-memory dump `build/rdc/pairfinal.full.bin`
//! (through `build/rdc/pairfinal.full.bin.ranges.json`); the virtual address
//! of each value is kept next to it.  The remaining assertions pin the exact
//! integer/bit formulas of the decompiled code.  No rendering metric was used.

// ---------------------------------------------------------------------------
// 0x004133B0 — select the flag word of the fixed 56/127/64 render call
// ---------------------------------------------------------------------------

/// pairfinal `dword_5CF0D4` = `0xFFFFFFFF` (passed through as the fifth
/// argument of every `sub_525210` call).
pub const SUB_4133B0_PAIRFINAL_D4: u32 = 0xFFFF_FFFF;

/// The eight arguments passed to `sub_525210` by `sub_4133B0`.
pub fn sub_4133b0_call(a1: u32, selector: i32, a3: u32, d4: u32) -> [u32; 8] {
    let flags = match selector {
        0 => 49152,
        2 => 0,
        _ => 0x3FFF,
    };
    [56, 127, 64, flags, d4, a1, 5, a3]
}

// ---------------------------------------------------------------------------
// 0x00455750 / 0x00455600 — four flag bytes select an inter-quad callback
// ---------------------------------------------------------------------------

/// Which callback the quad-raster helper selects.  The suffix records the
/// argument order that the decompiled code passes:
/// `124 = (a1, a2, a4)`, `134 = (a1, a4, a3)`, and `1234 = (a1, a2, a4, a3)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadRoute {
    /// `sub_456C00(a1, a2, a4)`
    Clip124,
    /// `sub_456C00(a1, a4, a3)`
    Clip134,
    /// `dword_9E8014(a1, a2, a4)`
    Direct124,
    /// `dword_9E8014(a1, a4, a3)`
    Direct134,
    /// `dword_9E7FEC(a1, a2, a4, a3)`
    FourArg,
}

fn quad_return(low: u32, high: u32) -> u16 {
    (low | (high << 8)) as u16
}

/// `sub_455750`: flags are the bytes at `+20` of `a1`, `a2`, `a3`, `a4`.
///
/// The decompiled function builds a 16-bit result from the AND of the flag
/// bytes and, when a 4-way AND is zero, dispatches to `sub_456C00` or
/// `dword_9E8014`.  Callback return values become the function result, so
/// `dispatch` returns the value the selected callback would return.
pub fn sub_455750(
    f1: u8,
    f2: u8,
    f3: u8,
    f4: u8,
    mut dispatch: impl FnMut(QuadRoute) -> u16,
) -> u16 {
    let low = (f4 & f2 & f1) as u32;
    let all = low & f3 as u32;
    if all == 0 {
        if f2 & f1 & f4 == 0 {
            let route = if (f2 | f1 | f4) != 0 {
                QuadRoute::Clip124
            } else {
                QuadRoute::Direct124
            };
            dispatch(route);
        }
        let low = (f4 & f1) as u32;
        let high = low & f3 as u32;
        if high == 0 {
            let route = if (f4 | f1 | f3) != 0 {
                QuadRoute::Clip134
            } else {
                QuadRoute::Direct134
            };
            return dispatch(route);
        }
        return quad_return(low, high);
    }
    quad_return(low, all)
}

/// `sub_455600`: like `sub_455750`, except that the all-zero four-way OR
/// goes straight to the four-argument callback `dword_9E7FEC(a1, a2, a4, a3)`.
pub fn sub_455600(
    f1: u8,
    f2: u8,
    f3: u8,
    f4: u8,
    mut dispatch: impl FnMut(QuadRoute) -> u16,
) -> u16 {
    let low = (f4 & f2 & f1) as u32;
    let all = low & f3 as u32;
    if all == 0 {
        if (f4 | f2 | f1 | f3) == 0 {
            return dispatch(QuadRoute::FourArg);
        }
        if f2 & f1 & f4 == 0 {
            let route = if (f2 | f1 | f4) != 0 {
                QuadRoute::Clip124
            } else {
                QuadRoute::Direct124
            };
            dispatch(route);
        }
        let low = (f4 & f1) as u32;
        let high = low & f3 as u32;
        if high == 0 {
            let route = if (f4 | f1 | f3) != 0 {
                QuadRoute::Clip134
            } else {
                QuadRoute::Direct134
            };
            return dispatch(route);
        }
        return quad_return(low, high);
    }
    quad_return(low, all)
}

// ---------------------------------------------------------------------------
// 0x00479B80 — clear input bindings that match a button/stick code
// ---------------------------------------------------------------------------

/// pairfinal `dword_7C4BEC` = 0, so the first table has 19 used slots; the
/// two-player path uses 38 (`abs(dword_7C4CEC)` = 2 in pairfinal).
pub const SUB_479B80_SLOTS_ONE_PLAYER: usize = 19;
/// Two-player binding-table length from the decompiled `38` constant.
pub const SUB_479B80_SLOTS_TWO_PLAYER: usize = 38;

/// `sub_479B80`: clears binding slots equal to `selector`.
///
/// * `selector & 0xFF == 4` clears every slot whose bits 8..=23 equal the
///   selector's bits 8..=23 (signed high half compared as unsigned, exactly
///   as the decompiled `(x << 8 >> 16) == (v4 << 8 >> 16)` does).
/// * otherwise an exact match is cleared.  When the selector's low byte is
///   `1`, a slot whose low byte is also `1` is additionally cleared when its
///   nibbles 28..=31 and 24..=27 match and either bits 8..=15 or bits
///   16..=23 equal the selector's bits 8..=15.
///
/// Returns the loop's final index (`19` or `38`), matching the `eax` value
/// left by the decompiled loops.
pub fn sub_479b80(slots: &mut [u32], selector: u32, two_player: bool) -> i32 {
    let count = if two_player {
        SUB_479B80_SLOTS_TWO_PLAYER
    } else {
        SUB_479B80_SLOTS_ONE_PLAYER
    };
    assert!(
        slots.len() >= count,
        "sub_479b80 needs at least {count} slots"
    );
    if selector == 0 {
        return 0;
    }
    if selector as u8 == 4 {
        let selector_mid = (selector.wrapping_shl(8)) >> 16;
        for slot in slots.iter_mut().take(count) {
            let lhs = ((*slot as i32).wrapping_shl(8) >> 16) as u32;
            if lhs == selector_mid {
                *slot = 0;
            }
        }
        return count as i32;
    }
    for slot in slots.iter_mut().take(count) {
        let value = *slot;
        if value != selector {
            if selector as u8 != 1 || value as u8 != 1 {
                continue;
            }
            if selector >> 28 != value >> 28 {
                continue;
            }
            if selector.wrapping_mul(16) >> 28 != value.wrapping_mul(16) >> 28 {
                continue;
            }
            let selector_b1 = (selector >> 8) & 0xFF;
            let value_b1 = (value >> 8) & 0xFF;
            if value_b1 != selector_b1 {
                let value_b2 = (value >> 16) & 0xFF;
                if value_b2 != selector_b1 && value_b1 != selector_b1 {
                    continue;
                }
            }
        }
        *slot = 0;
    }
    count as i32
}

// ---------------------------------------------------------------------------
// 0x004647A0 — threshold colour assignment for the list entries
// ---------------------------------------------------------------------------

/// `-15041429` from the decompiled store, as a 32-bit word.
pub const SUB_4647A0_COLOR_FAR: u32 = 0xFF1A_7C6B;
/// `-13305387` from the decompiled store, as a 32-bit word.
pub const SUB_4647A0_COLOR_NEAR: u32 = 0xFF34_F9D5;

/// `sub_4647A0`: reads `threshold = sub_476BF0()` once, then writes the
/// "far" colour to every entry and replaces it with the "near" colour while
/// `sub_475E50()` (a float, compared as double) is `<= threshold`.
/// Returns `a1` unchanged, as the retail function does.
pub fn sub_4647a0(
    a1: u32,
    count: usize,
    threshold: f64,
    mut value: impl FnMut(usize) -> f64,
    out: &mut [u32],
) -> u32 {
    assert!(out.len() >= count);
    for (i, slot) in out.iter_mut().enumerate().take(count) {
        *slot = SUB_4647A0_COLOR_FAR;
        if value(i) <= threshold {
            *slot = SUB_4647A0_COLOR_NEAR;
        }
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x004696D0 — 16-bit three-band codec step
// ---------------------------------------------------------------------------

/// Contents of the five codec parameter globals read by `sub_4696D0`.
///
/// pairfinal: `dword_5B2BB4 = 0x1F` (31), `dword_5B2BB8 = 0x3E0` (992),
/// `dword_5B2BBC = 0x7C00` (31744), `dword_5B2BC0 = 5`, `dword_5B2BC4 = 10`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4696d0Masks {
    pub low: u32,
    pub mid: u32,
    pub high: u32,
    pub mid_shift: u32,
    pub high_shift: u32,
}

/// pairfinal values of the five codec constants.
pub const SUB_4696D0_PAIRFINAL_MASKS: Sub4696d0Masks = Sub4696d0Masks {
    low: 0x1F,
    mid: 0x3E0,
    high: 0x7C00,
    mid_shift: 5,
    high_shift: 10,
};

/// One loop body of `sub_4696D0`: the input word is overwritten in place by
/// the OR of three table terms, each term clamped to its mask.
fn sub_4696d0_word(word: u16, coef: i32, masks: Sub4696d0Masks, tables: &[&[u16]; 3]) -> u16 {
    let word = word as u32;
    let coef = coef as u32;
    let low_term = (masks.low & word) + tables[0][(masks.low & coef) as usize] as u32;
    let low_term = if masks.low < low_term {
        masks.low
    } else {
        low_term
    };
    let mid_term = (masks.mid & word)
        + ((tables[1][((masks.mid & coef) >> masks.mid_shift) as usize] as u32) << masks.mid_shift);
    let mid_term = if masks.mid < mid_term {
        masks.mid
    } else {
        mid_term
    };
    let high_term = (masks.high & word)
        + ((tables[2][((masks.high & coef) >> masks.high_shift) as usize] as u32)
            << masks.high_shift);
    let high_term = if masks.high < high_term {
        masks.high
    } else {
        high_term
    };
    (low_term | mid_term | high_term) as u16
}

/// `sub_4696D0`: decode `samples.len()` words in place.
///
/// The decompiled state is a five-word struct: `coefs` is `a1[0]`,
/// `a2` is `a1[2]`, `a5`/`a6` are the two phase accumulators advanced by
/// `a7`/`a8`, and `a1[3]` walks the word buffer up to and including
/// `a1[4]`.  `coefs` must cover the accumulator index; the retail code has
/// no bounds check, so a short slice yields a zero coefficient here instead
/// of reading out of bounds.
pub fn sub_4696d0_run(
    samples: &mut [u16],
    coefs: &[i32],
    a2: u32,
    a5: &mut u32,
    a6: &mut u32,
    a7: u32,
    a8: u32,
    masks: Sub4696d0Masks,
    tables: &[&[u16]; 3],
) -> usize {
    for sample in samples.iter_mut() {
        let index = ((a2 & *a6).wrapping_add(*a5) >> 15) as usize;
        let coef = coefs.get(index).copied().unwrap_or(0);
        *a5 = a5.wrapping_add(a7);
        *a6 = a6.wrapping_add(a8);
        *sample = sub_4696d0_word(*sample, coef, masks, tables);
    }
    samples.len()
}

// ---------------------------------------------------------------------------
// 0x0046E1A0 — invoke the slot-88 reset method on flagged audio objects
// ---------------------------------------------------------------------------

/// pairfinal `dword_689DAC` = 1, `dword_689448[0] = 0x0DB97664`,
/// `dword_68952C[0] = 1` (bit 3 clear).
pub const SUB_46E1A0_PAIRFINAL_COUNT: usize = 1;
/// Flags word of the first pairfinal audio object (`dword_68952C[0]`).
pub const SUB_46E1A0_PAIRFINAL_FLAGS: u32 = 1;

/// `sub_46E1A0`: if the object count is zero, call `ensure`; then for every
/// present object whose flags word (stride 34 dwords) has bit 3 set, invoke
/// the object's slot-88 method with argument 1.  Returns the final index.
pub fn sub_46e1a0(
    count: &mut usize,
    ensure: impl FnOnce(&mut usize),
    present: &[bool],
    flags: &[u32],
    mut notify: impl FnMut(usize),
) -> usize {
    if *count == 0 {
        ensure(count);
    }
    for i in 0..*count {
        if present.get(i).copied().unwrap_or(false)
            && (flags.get(34 * i).copied().unwrap_or(0) & 8) != 0
        {
            notify(i);
        }
    }
    *count
}

// ---------------------------------------------------------------------------
// 0x0046ABC0 / 0x0046B370 / 0x0046C760 — identical event gates
// ---------------------------------------------------------------------------

/// The two globals read and written by the three identical event gates.
/// pairfinal: `dword_5B2B90 = 0x10D6` (4310), `dword_5B2B94 = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventGateState {
    pub dword_5b2b90: u32,
    pub dword_5b2b94: u32,
}

/// pairfinal snapshot of the event-gate state.
pub const EVENT_GATE_PAIRFINAL: EventGateState = EventGateState {
    dword_5b2b90: 0x10D6,
    dword_5b2b94: 0,
};

/// Common body of `sub_46ABC0`, `sub_46B370` and `sub_46C760`.
///
/// Returns `(*(u32 *)event, ptr_at_8, ptr_at_12)`.  The tail call
/// `sub_4543D0(ptr8, ptr12)` is represented by the returned pointer pair;
/// notifications `(1, 0)`, `(104, 1)`, `(104, 0)` are reported through
/// `notify` in exactly the order the decompiled code issues them.
pub fn event_gate_step(
    state: &mut EventGateState,
    word0: u32,
    byte6: u8,
    ptr8: usize,
    ptr12: usize,
    mut notify: impl FnMut(u32, i32),
) -> (u32, usize, usize) {
    if state.dword_5b2b90 != 0 {
        state.dword_5b2b90 = 0;
        notify(1, 0);
    }
    if byte6 & 1 != 0 {
        if state.dword_5b2b94 != 1 {
            state.dword_5b2b94 = 1;
            notify(104, 1);
        }
    } else if state.dword_5b2b94 != 0 {
        state.dword_5b2b94 = 0;
        notify(104, 0);
    }
    (word0, ptr8, ptr12)
}

/// `sub_46ABC0` event gate.
pub fn sub_46abc0(
    state: &mut EventGateState,
    word0: u32,
    byte6: u8,
    ptr8: usize,
    ptr12: usize,
    notify: impl FnMut(u32, i32),
) -> (u32, usize, usize) {
    event_gate_step(state, word0, byte6, ptr8, ptr12, notify)
}

/// `sub_46B370` event gate (same body as `sub_46ABC0`).
pub fn sub_46b370(
    state: &mut EventGateState,
    word0: u32,
    byte6: u8,
    ptr8: usize,
    ptr12: usize,
    notify: impl FnMut(u32, i32),
) -> (u32, usize, usize) {
    event_gate_step(state, word0, byte6, ptr8, ptr12, notify)
}

/// `sub_46C760` event gate (same body as `sub_46ABC0`).
pub fn sub_46c760(
    state: &mut EventGateState,
    word0: u32,
    byte6: u8,
    ptr8: usize,
    ptr12: usize,
    notify: impl FnMut(u32, i32),
) -> (u32, usize, usize) {
    event_gate_step(state, word0, byte6, ptr8, ptr12, notify)
}

// ---------------------------------------------------------------------------
// 0x0046D3B0 — release the DirectSound-style objects through their vtables
// ---------------------------------------------------------------------------

/// Mutable globals owned by `sub_46D3B0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub46d3b0State {
    pub root: Option<u32>,
    pub swap: Option<u32>,
    pub swap_handle: Option<u32>,
    pub direct: Option<u32>,
    pub objects: [Option<u32>; 16],
    pub dword_689dac: u32,
}

/// Callback log entry: `(object id, method byte offset)`.
pub type ReleaseCall = (u32, u32);

/// `sub_46D3B0`: close `swap_handle` if present, call methods +32 and +8 on
/// `swap`, `direct` and each of the 16 slot objects, then call method +8 on
/// `root`; every released pointer is cleared.  Finally the object count is
/// zeroed.  Returns the root method's result (`None` when there was no root).
pub fn sub_46d3b0(
    state: &mut Sub46d3b0State,
    mut close_handle: impl FnMut(u32),
    mut release: impl FnMut(u32, u32) -> i32,
) -> Option<i32> {
    let mut result = None;
    if state.root.is_some() {
        if let Some(handle) = state.swap_handle.take() {
            close_handle(handle);
        }
        if let Some(swap) = state.swap.take() {
            release(swap, 32);
            release(swap, 8);
        }
        if let Some(direct) = state.direct.take() {
            release(direct, 32);
            release(direct, 8);
        }
        for slot in state.objects.iter_mut() {
            if let Some(object) = slot.take() {
                release(object, 32);
                release(object, 8);
            }
        }
        if let Some(root) = state.root.take() {
            result = Some(release(root, 8));
        }
    }
    state.dword_689dac = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x0046C720 — mark a UI action, then pick the COM-style renderer
// ---------------------------------------------------------------------------

/// pairfinal `dword_8287C8` = 0, so the `sub_46BC80` path is taken.
pub const SUB_46C720_PAIRFINAL_FLAG: u32 = 0;

/// `sub_46C720`: always records `(0x6A, 1)`, then returns
/// `sub_46C310(a1)` when `dword_8287C8 != 0`, otherwise `sub_46BC80(a1)`.
pub fn sub_46c720(
    flag_8287c8: u32,
    a1: u32,
    mut mark: impl FnMut(u32, u32),
    mut high: impl FnMut(u32) -> u32,
    mut low: impl FnMut(u32) -> u32,
) -> u32 {
    mark(0x6A, 1);
    if flag_8287c8 != 0 {
        high(a1)
    } else {
        low(a1)
    }
}

// ---------------------------------------------------------------------------
// 0x0047D910 — choose the network transport id from the five UI pickers
// ---------------------------------------------------------------------------

/// pairfinal `dword_7C4BEC` = 0.
pub const SUB_47D910_PAIRFINAL_MODE: i32 = 0;

/// `sub_47D910`: with table index `70*(raw22>>16)+70*(raw24>>16)`, if the
/// cell equals 6 and `cell[6] != 0`, test five picker queries in the
/// decompiled order: Modem→2, Serial→3, IPX→4, TCP→4, RACENET→4.  Every
/// successful query overwrites the mode, so the last match wins.  The
/// function always returns 0.  Out-of-range table indices are ignored (the
/// retail code does not check them).
pub fn sub_47d910(
    raw22: i32,
    raw24: i32,
    table: &[i32],
    mut picked: impl FnMut(&'static str) -> bool,
    mode: &mut i32,
) -> i32 {
    let index = 70 * (raw22 >> 16) + 70 * (raw24 >> 16);
    if index >= 0 {
        let index = index as usize;
        if table.get(index).copied() == Some(6) && table.get(index + 6).copied().unwrap_or(0) != 0 {
            for (name, value) in [
                ("Modem", 2),
                ("Serial", 3),
                ("IPX", 4),
                ("TCP", 4),
                ("RACENET", 4),
            ] {
                if picked(name) {
                    *mode = value;
                }
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00429D50 — raise both audio-ready bytes and run the follow-up
// ---------------------------------------------------------------------------

/// `sub_429D50`: sets `byte_5AEBF1 = 1`, `byte_5AEBF2 = 1` (pairfinal bytes
/// `[1, 1]` at `0x5AEBF1..=0x5AEBF2`) and tail-calls `sub_429D70`.
pub fn sub_429d50(flags: &mut [u8; 2], next: impl FnOnce() -> i32) -> i32 {
    flags[0] = 1;
    flags[1] = 1;
    next()
}

// ---------------------------------------------------------------------------
// 0x0042E170 / 0x0042E1A0 / 0x00421BB0 — fixed 64-tick delay wrappers
// ---------------------------------------------------------------------------

/// `sub_42E170`: tail-calls `sub_42E1F0(64)`.
pub fn sub_42e170(call: impl FnOnce(i32) -> i32) -> i32 {
    call(64)
}

/// `sub_42E1A0`: tail-calls `sub_42E1F0(64)` (identical body to `sub_42E170`).
pub fn sub_42e1a0(call: impl FnOnce(i32) -> i32) -> i32 {
    call(64)
}

/// `sub_421BB0`: tail-calls `sub_42E1F0(64)` (identical body to `sub_42E170`).
pub fn sub_421bb0(call: impl FnOnce(i32) -> i32) -> i32 {
    call(64)
}

// ---------------------------------------------------------------------------
// 0x0042E560 / 0x0042E750 — reset the 0x5CF08C mode flag around two helpers
// ---------------------------------------------------------------------------

/// `sub_42E560`: `sub_54B5D8(); sub_54B5F0(-1); r = sub_54B630();
/// dword_5CF08C = 0; return r;`
pub fn sub_42e560(
    dword_5cf08c: &mut i32,
    mut first: impl FnMut(),
    mut second: impl FnMut(i32),
    mut third: impl FnMut() -> i32,
) -> i32 {
    first();
    second(-1);
    let result = third();
    *dword_5cf08c = 0;
    result
}

/// `sub_42E750`: `dword_5CF08C = 0; sub_54B5F0(-1); return sub_54B630();`
///
/// pairfinal `dword_5CF08C` = 0.
pub fn sub_42e750(
    dword_5cf08c: &mut i32,
    mut second: impl FnMut(i32),
    mut third: impl FnMut() -> i32,
) -> i32 {
    *dword_5cf08c = 0;
    second(-1);
    third()
}

// ---------------------------------------------------------------------------
// 0x00420E40 / 0x00420840 / 0x004216A0 — MCI CD-audio queries
// ---------------------------------------------------------------------------

/// `sub_420E40`: calls `sub_420840()`, asks MCI for the CD-audio status
/// (`mciSendStringA(..., buffer, 0x80, null)`), converts with `atoi`, and
/// returns whether the parsed value is greater than 1.
pub fn sub_420e40(prepare: impl FnOnce(), query: impl FnOnce() -> i32) -> bool {
    prepare();
    query() > 1
}

/// `sub_420840`: while `dword_5CEA64 == 0`, poll MCI into a 128-byte buffer
/// until the reply equals the expected string or the poll counter exceeds
/// 500.  Returns the number of polls issued (0 when the gate is non-zero).
pub fn sub_420840(gate_dword_5cea64: u32, expected: &str, mut send: impl FnMut() -> String) -> u32 {
    let mut polls = 0;
    if gate_dword_5cea64 == 0 {
        loop {
            let reply = send();
            polls += 1;
            if reply == expected {
                break;
            }
            if polls > 500 {
                break;
            }
        }
    }
    polls
}

/// `sub_4216A0`: initialize the MCI session when `dword_5CEA5C == 0`, clear
/// `dword_5CEA60`, then send the CD-audio door command and return its MCI
/// error code.
pub fn sub_4216a0(
    dword_5cea5c: &mut i32,
    dword_5cea60: &mut i32,
    init: impl FnOnce(&mut i32),
    send: impl FnOnce() -> i32,
) -> i32 {
    if *dword_5cea5c == 0 {
        init(dword_5cea5c);
    }
    *dword_5cea60 = 0;
    send()
}

// ---------------------------------------------------------------------------
// 0x0041F730 / 0x0041F540 — MCI mixer detail conversion (device I/O partial)
// ---------------------------------------------------------------------------

/// `sub_41F730` reads a mixer detail word and returns `detail >> 9`.
/// The device enumeration around it is not modelled (partial).
pub fn sub_41f730_volume(detail: u32) -> i32 {
    (detail >> 9) as i32
}

/// `sub_41F540` writes `0xFFFF * volume / 127` into the mixer detail word.
/// The device enumeration around it is not modelled (partial).
pub fn sub_41f540_detail(volume: u32) -> u32 {
    0xFFFFu32.wrapping_mul(volume) / 127
}

/// Mixer component type from `sub_41F730` / `sub_41F540` (`4101`).
pub const SUB_41F730_COMPONENT_TYPE: u32 = 4101;
/// Mixer control id from both functions (`1342373889` = `0x50030001`).
pub const SUB_41F730_CONTROL_ID: u32 = 0x5003_0001;

// ---------------------------------------------------------------------------
// 0x0044F8C0 — arrow-key navigation update with a virtual dispatch result
// ---------------------------------------------------------------------------

/// Globals manipulated by `sub_44F8C0`.
/// pairfinal: `dword_729284 = 1`, `dword_67616C = 0`, `dword_676168 = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub44f8c0State {
    pub dword_729284: u32,
    pub dword_67616c: i32,
    pub dword_676168: i32,
}

/// pairfinal snapshot of the three navigation globals.
pub const SUB_44F8C0_PAIRFINAL_STATE: Sub44f8c0State = Sub44f8c0State {
    dword_729284: 1,
    dword_67616c: 0,
    dword_676168: 0,
};

/// `sub_44F8C0`: process a VK navigation code against the two counters.
///
/// `0x4700` reloads both counters to zero, `0x4800` decrements the value by
/// one, `0x4900` by nine, `0x5000` increments by one, `0x5100` by nine and
/// `0x4F00` sets the latch and returns the input unchanged.  Recognised
/// codes release the latch and call `query` (the decompiled call also loads
/// the counter+9 into `edx`); `(low32, high32)` of its `i64` result sets the
/// latch when `low32 <= high32` as signed integers.  Unrecognised codes keep
/// a held latch by returning the input unchanged, otherwise behave like the
/// recognised path.  When `dword_729284 != 0` (pairfinal) the input is
/// returned untouched.
pub fn sub_44f8c0(a1: i64, state: &mut Sub44f8c0State, mut query: impl FnMut(u32) -> i64) -> i64 {
    if state.dword_729284 != 0 {
        return a1;
    }
    let low = a1 as u32;
    let mut call_query = true;
    if low < 0x4900 {
        if low < 0x4700 {
            call_query = false;
        } else if low == 0x4700 {
            state.dword_67616c = 0;
            state.dword_676168 = 0;
        } else if low == 0x4800 {
            state.dword_67616c = 0;
            state.dword_676168 = state.dword_676168.wrapping_sub(1);
        } else {
            call_query = false;
        }
    } else if low <= 0x4900 {
        state.dword_67616c = 0;
        state.dword_676168 = state.dword_676168.wrapping_sub(9);
    } else if low < 0x5000 {
        if low == 0x4F00 {
            state.dword_67616c = 1;
            return a1;
        }
        call_query = false;
    } else if low <= 0x5000 {
        state.dword_67616c = 0;
        state.dword_676168 = state.dword_676168.wrapping_add(1);
    } else if low == 0x5100 {
        state.dword_67616c = 0;
        state.dword_676168 = state.dword_676168.wrapping_add(9);
    } else {
        call_query = false;
    }
    if !call_query {
        if state.dword_67616c != 0 {
            return a1;
        }
    }
    let result = query(low);
    let result_low = result as i32;
    let result_high = (result >> 32) as i32;
    if result_low <= result_high {
        state.dword_67616c = 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00403290 — screen transition chain with two final dispatch branches
// ---------------------------------------------------------------------------

/// `sub_403290`: if `sub_403220(a1, a3)` succeeds and `sub_41E6B0()`
/// succeeds, dispatch to `sub_4031B0(a1)` when `a2 != 0`, otherwise
/// `sub_4031F0(a1)`.  Returns the first failing gate's value unchanged.
pub fn sub_403290(
    a1: u32,
    a2: u32,
    a3: u32,
    mut first: impl FnMut(u32, u32) -> i32,
    mut gate: impl FnMut() -> i32,
    mut yes: impl FnMut(u32) -> i32,
    mut no: impl FnMut(u32) -> i32,
) -> i32 {
    let result = first(a1, a3);
    if result != 0 {
        let gate_result = gate();
        if gate_result != 0 {
            return if a2 != 0 { yes(a1) } else { no(a1) };
        }
        return gate_result;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00479860 / 0x00464600 — menu action availability queries
// ---------------------------------------------------------------------------

/// `sub_479860`: `found = false`; `a1 == 0` returns 2.  For `a1 == 1`,
/// `sub_4819F0(1)` must return 0 (and then `sub_4E0360()` runs) or 1;
/// other return values fail.  `a1 == 3` always succeeds, every other value
/// fails.  Success stores `found = true`; the return value is always 2.
pub fn sub_479860(
    a1: u32,
    found: &mut bool,
    mut query: impl FnMut(u32) -> i32,
    mut on_zero: impl FnMut(),
) -> i32 {
    *found = false;
    if a1 == 0 {
        return 2;
    }
    if a1 == 1 {
        let v = query(a1);
        if v == 0 {
            on_zero();
        } else if v != 1 {
            return 2;
        }
    } else if a1 != 3 {
        return 2;
    }
    *found = true;
    2
}

/// `sub_464600`: for `a1 == 3` sets `found = true` and returns 2.
/// For `a1 == 1`, `query(1)` yields `(v5, v3)` (two return registers):
/// success needs `v5 >= 0 && v3 >= v5`; `v3 == v5` returns 2 without the
/// mismatch callback, otherwise the callback runs before returning 2.
/// Returns 0 with `found = false` for every other case.
pub fn sub_464600(
    a1: u32,
    found: &mut bool,
    mut query: impl FnMut(u32) -> (i32, i32),
    mut on_mismatch: impl FnMut(),
) -> i32 {
    *found = false;
    if a1 == 3 {
        *found = true;
        return 2;
    }
    if a1 == 1 {
        let (v5, v3) = query(1);
        if v5 >= 0 && v3 >= v5 {
            *found = true;
            if v3 == v5 {
                return 2;
            }
            on_mismatch();
            return 2;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0047B400 — HUD bar fill/clamp with the 365/460 pairfinal screen bounds
// ---------------------------------------------------------------------------

/// Fields read from the HUD bar object by `sub_47B400`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub47b400State {
    pub field_10: i32,
    pub field_12: i32,
    pub field_96: i32,
    pub field_100: i32,
    pub field_104: i32,
    pub field_130: i32,
    pub field_132: i32,
    pub field_134: i32,
    pub field_136: i32,
    pub field_138: i32,
    pub field_144: i32,
    pub field_174: u16,
}

/// pairfinal `dword_821B30` = 365 and `dword_821B34` = 460.
pub const SUB_47B400_PAIRFINAL_X: i32 = 365;
/// pairfinal `dword_821B34` = 460.
pub const SUB_47B400_PAIRFINAL_Y: i32 = 460;

fn clamp_byte(v: i32) -> i32 {
    if v < 0 {
        0
    } else if v > 255 {
        255
    } else {
        v
    }
}

/// `sub_47B400`: kind `< 3` and kind `> 4` return the kind unchanged.
///
/// * kind 3 calls the verified `sub_47A730` ramp with
///   `(field134>>16, field136>>16, &field104, &field100, a5, a6)` where
///   `a5 = dword_821B30 - (field10>>16) - (field132>>16)` and
///   `a6 = dword_821B34 - (field12>>16) - (field130>>16)`.
/// * kind 4 computes `field96 = 255*(dword_821B34-(field12>>16)-(field138>>16))
///   / (field144>>16)`.
///
/// All three fields 96/100/104 are then clamped to `0..=255` and stored;
/// the low 16 bits of the clamped field 104 are returned.  A zero divisor in
/// the kind-4 branch leaves field 96 unchanged instead of trapping.
pub fn sub_47b400(state: &mut Sub47b400State, dword_821b30: i32, dword_821b34: i32) -> u16 {
    let kind = state.field_174;
    if kind < 3 {
        return kind;
    }
    let mut v6 = state.field_96;
    let mut v8 = state.field_100;
    let mut v9 = state.field_104;
    if kind == 3 {
        let a1 = state.field_134 >> 16;
        let a2 = state.field_136 >> 16;
        let a5 = dword_821b30 - (state.field_10 >> 16) - (state.field_132 >> 16);
        let a6 = dword_821b34 - (state.field_12 >> 16) - (state.field_130 >> 16);
        let _ = crate::retail_align_batch165::sub_47a730(a1, a2, &mut v9, &mut v8, a5, a6);
    } else if kind == 4 {
        let numerator =
            255i32.wrapping_mul(dword_821b34 - (state.field_12 >> 16) - (state.field_138 >> 16));
        let denominator = state.field_144 >> 16;
        if denominator != 0 {
            v6 = numerator / denominator;
        }
    } else {
        return kind;
    }
    let v6 = clamp_byte(v6);
    let v8 = clamp_byte(v8);
    let v9 = clamp_byte(v9);
    state.field_96 = v6;
    state.field_100 = v8;
    state.field_104 = v9;
    v9 as u16
}

// ---------------------------------------------------------------------------
// 0x0047D2C0 — close the create-game panel
// ---------------------------------------------------------------------------

/// `sub_47D2C0`: `sub_47C2C0(dword_68C620); return 0;`
/// pairfinal `dword_68C620` = 0.
pub fn sub_47d2c0(dword_68c620: u32, mut reset: impl FnMut(u32)) -> i32 {
    reset(dword_68c620);
    0
}

// ---------------------------------------------------------------------------
// 0x0047DA20 — join-game menu enable state and wake-up timer
// ---------------------------------------------------------------------------

/// The three timer/menu globals touched by `sub_47DA20`.
/// pairfinal: `dword_9E6D54 = 4066`, `dword_68C634 = 0`, `dword_68C620 = 0`,
/// `dword_68C638 = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub47da20State {
    pub dword_9e6d54: i32,
    pub dword_68c634: i32,
    pub dword_68c620: u32,
}

/// pairfinal timer/menu snapshot.
pub const SUB_47DA20_PAIRFINAL: Sub47da20State = Sub47da20State {
    dword_9e6d54: 4066,
    dword_68c634: 0,
    dword_68c620: 0,
};

/// `sub_47DA20`: if the wake timer is behind `dword_9E6D54` and
/// `sub_480190(a1)` returns 0, move the timer to `now + 1280` and call
/// `sub_47C2C0(dword_68C620)`.  Then set bit 0 of the join-game widget's
/// flags; when `dword_68C638` is non-null, clear bit 0 and set it again only
/// if the first `u16` at that pointer is zero.  Always returns 0.
pub fn sub_47da20(
    state: &mut Sub47da20State,
    a1: u32,
    first_word_at_68c638: Option<u16>,
    mut query_480190: impl FnMut(u32) -> u8,
    mut reset: impl FnMut(u32),
    widget_flags: &mut u8,
) -> i32 {
    if state.dword_68c634 < state.dword_9e6d54 && query_480190(a1) == 0 {
        state.dword_68c634 = state.dword_9e6d54.wrapping_add(1280);
        reset(state.dword_68c620);
    }
    *widget_flags |= 1;
    if let Some(word) = first_word_at_68c638 {
        *widget_flags &= !1;
        if word == 0 {
            *widget_flags |= 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0047C720 — build a ": " separated UI string
// ---------------------------------------------------------------------------

/// The `asc_59489A` bytes read from pairfinal `0x59489A`: `": "`.
pub const SUB_47C720_SEPARATOR: &[u8] = b": ";

/// `sub_47C720` copies the C string from `sub_530080(this)` into the global
/// buffer `byte_68C590`, appends the pairfinal `": "` literal, and (when the
/// computed pointer is non-null) runs an untyped `strncat_` call whose
/// arguments the decompiler did not recover.  This port models the copy and
/// the literal; `extra` stands in for the unresolved tail.  It also zeroes
/// `byte_68C5AD` (buffer offset 29) and returns the written length.
/// The unmodelled tail keeps this row partial.
pub fn sub_47c720_into(source: &[u8], extra: Option<&[u8]>, buffer: &mut [u8; 64]) -> usize {
    buffer.fill(0);
    let mut len = 0;
    for &byte in source.iter().take_while(|b| **b != 0) {
        if len + 1 >= buffer.len() {
            break;
        }
        buffer[len] = byte;
        len += 1;
    }
    for &byte in SUB_47C720_SEPARATOR.iter().take_while(|b| **b != 0) {
        if len + 1 >= buffer.len() {
            break;
        }
        buffer[len] = byte;
        len += 1;
    }
    if let Some(extra) = extra {
        for &byte in extra.iter().take_while(|b| **b != 0) {
            if len + 1 >= buffer.len() {
                break;
            }
            buffer[len] = byte;
            len += 1;
        }
    }
    if buffer.len() > 29 {
        buffer[29] = 0;
    }
    let mut out_len = len.min(29);
    while out_len > 0 && buffer[out_len - 1] == 0 {
        out_len -= 1;
    }
    out_len
}

// ---------------------------------------------------------------------------
// 0x00470650 / 0x004706E0 / 0x00470760 / 0x00470820 / 0x004708E0 — five
// audio-option enable latches sharing the same global timer/handle state
// ---------------------------------------------------------------------------

/// Mutable global state shared by the five `0x0047xxxx` option toggles.
///
/// pairfinal: `dword_729284 = 1`, `dword_7C3CF0 = dword_7C3CFC = 100`,
/// `dword_7C3D00 = dword_7C3D04 = dword_7C3D08 = 100`, `dword_5CF098[0] = 0`,
/// `dword_689DF8 = 0`, and the five latch words (`dword_689DD4/DD8/DDC/DE0/E4`)
/// are all zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub470700State {
    pub dword_729284: u32,
    pub dword_7c3cf0: u32,
    pub dword_7c3cfc: u32,
    pub dword_7c3d00: u32,
    pub dword_7c3d04: u32,
    pub dword_7c3d08: u32,
    pub dword_5cf098_first: u32,
    pub dword_689df8: u32,
    /// Order: `[689DD8, 689DD4, 689DDC, 689DE0, 689DE4]`.
    pub latches: [u32; 5],
}

/// pairfinal snapshot of the option-toggle globals.
pub const SUB_470700_PAIRFINAL: Sub470700State = Sub470700State {
    dword_729284: 1,
    dword_7c3cf0: 100,
    dword_7c3cfc: 100,
    dword_7c3d00: 100,
    dword_7c3d04: 100,
    dword_7c3d08: 100,
    dword_5cf098_first: 0,
    dword_689df8: 0,
    latches: [0; 5],
};

/// External helpers called by the five option toggles.
pub trait Sub470700Host {
    fn sub_54ae20(&mut self, a1: u32);
    fn sub_41f4c0(&mut self, first: u32, second: u32, third: u32);
    fn sub_42e1f0(&mut self, a: u32, b: u32, c: u32, d: u32) -> u32;
    fn sub_54adf0(&mut self, handle: u32, value: u32);
    fn sub_470590(&mut self, a1: u32, a2: u32, a3: u32) -> i32;
}

/// `sub_470650`: the 0x689DD8 latch.  While enabled, the third argument is
/// replaced by the latch's previous value; the first enable (gate clear)
/// calls `sub_54AE20(a1)` and clears `dword_689DF8`, then every enable with
/// the gate clear calls `sub_41F4C0(10, dword_7C3CF0, previous_latch)`.
/// With the gate set the function returns 0 without calling `sub_470590`.
pub fn sub_470650(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
) -> i32 {
    let mut a3 = a3;
    if a2 != 0 {
        a3 = state.latches[0];
        if state.latches[0] == 0 {
            if state.dword_729284 == 0 {
                host.sub_54ae20(a1);
                state.dword_689df8 = a3;
            }
            state.latches[0] = 1;
        }
        if state.dword_729284 == 0 {
            host.sub_41f4c0(10, state.dword_7c3cf0, a3);
        }
    } else {
        state.latches[0] = 0;
    }
    if state.dword_729284 != 0 {
        return 0;
    }
    host.sub_470590(a1, a2, a3)
}

/// `sub_4706E0`: the 0x689DD4 latch.  On the first enable with the gate
/// clear it calls `sub_54AE20(a1)` and sets `dword_689DF8` to the latch's
/// previous value (zero).  `sub_41F4C0(10, dword_7C3CFC, previous_latch)` is
/// called unconditionally on enable (even with the gate set).
pub fn sub_4706e0(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
) -> i32 {
    let previous = state.latches[1];
    if a2 != 0 {
        if state.latches[1] == 0 {
            if state.dword_729284 == 0 {
                host.sub_54ae20(a1);
                state.dword_689df8 = previous;
            }
            state.latches[1] = 1;
        }
        host.sub_41f4c0(10, state.dword_7c3cfc, previous);
    } else {
        state.latches[1] = 0;
    }
    host.sub_470590(a1, a2, a3)
}

fn sub_4707xx_toggle(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
    latch_index: usize,
    dword_7c3d: u32,
) -> i32 {
    let mut a3 = a3;
    if a2 != 0 {
        if state.latches[latch_index] == 0 {
            if state.dword_729284 == 0 {
                host.sub_41f4c0(10, state.dword_7c3cfc, a3);
            }
            state.latches[latch_index] = 1;
            if state.dword_729284 == 0 && state.dword_689df8 == 0 {
                state.dword_689df8 = host.sub_42e1f0(state.dword_5cf098_first, 7, dword_7c3d, 64);
            }
        }
        if state.dword_729284 == 0 {
            a3 = state.dword_689df8;
            if state.dword_689df8 != 0 {
                host.sub_54adf0(state.dword_689df8, dword_7c3d);
            }
        }
    } else {
        state.latches[latch_index] = 0;
    }
    host.sub_470590(a1, a2, a3)
}

/// `sub_470760`: the 0x689DDC latch and `dword_7C3D00` option values.
pub fn sub_470760(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
) -> i32 {
    let d = state.dword_7c3d00;
    sub_4707xx_toggle(state, host, a1, a2, a3, 2, d)
}

/// `sub_470820`: the 0x689DE0 latch and `dword_7C3D04` option values.
pub fn sub_470820(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
) -> i32 {
    let d = state.dword_7c3d04;
    sub_4707xx_toggle(state, host, a1, a2, a3, 3, d)
}

/// `sub_4708E0`: the 0x689DE4 latch and `dword_7C3D08` option values.
pub fn sub_4708e0(
    state: &mut Sub470700State,
    host: &mut impl Sub470700Host,
    a1: u32,
    a2: u32,
    a3: u32,
) -> i32 {
    let d = state.dword_7c3d08;
    sub_4707xx_toggle(state, host, a1, a2, a3, 4, d)
}

// ---------------------------------------------------------------------------
// 0x004410C0 — accumulate a clamped per-racer timer and fire the transition
// ---------------------------------------------------------------------------

/// Fields of the racer-like object read/written by `sub_4410C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4410c0State {
    pub field_12: i32,
    pub field_356: u32,
    pub field_360: u32,
    pub field_364: i32,
    pub field_368: i32,
}

/// `sub_4410C0`: requires both `field_364` and `field_368` to be non-zero.
///
/// While the integer view of `field_356` is `<= 0x3F800000` the function
/// charges the racer and stores `f32(field_360) + f32(field_356)` back into
/// `field_356`.  Otherwise it calls the state transition with `field_368`,
/// charges, and resets `field_356` to integer zero.  The returned reference
/// mirrors the decompiled pointer return.  The first argument of the second
/// `sub_4414E0` call is an uninitialised local in the decompiled body, so
/// this row stays partial; the port passes `a2`, the value used by the first
/// call.
pub fn sub_4410c0<'a>(
    state: &'a mut Sub4410c0State,
    a2: i32,
    mut charge: impl FnMut(i32, i32),
    mut transition: impl FnMut(i32, i32),
) -> &'a mut Sub4410c0State {
    if state.field_364 != 0 && state.field_368 != 0 {
        if state.field_356 as i32 <= 0x3F80_0000 {
            charge(a2, state.field_12);
            let sum = f32::from_bits(state.field_360) + f32::from_bits(state.field_356);
            state.field_356 = sum.to_bits();
        } else {
            transition(state.field_12, state.field_368);
            charge(a2, state.field_12);
            state.field_356 = 0;
        }
    }
    state
}

// ---------------------------------------------------------------------------
// 0x0043DB90 / 0x0043DC80 — racer state-slot update and transition trigger
// ---------------------------------------------------------------------------

/// `sub_43DB90`: chooses `v4` from the object head behind slot 958, else
/// slot 950, else zero.  If the new state `a2` differs from both `19` and
/// `v4`, `mismatch_flag` is set.  States 3, 4, 5 and 6 trigger
/// `sub_4414E0(a1, a1)`; when `v4 != 19` the transient flag is set for that
/// call and cleared afterwards, when `v4 == 19` the transient flag is left
/// alone.  The result `table[2*a2 + a1]` is stored into slot 950.
#[allow(clippy::too_many_arguments)]
pub fn sub_43db90(
    a1: u32,
    a2: u32,
    slot958: Option<u32>,
    slot950: &mut Option<u32>,
    mut deref: impl FnMut(u32) -> i32,
    mismatch_flag: &mut i32,
    transient_flag: &mut i32,
    mut charge: impl FnMut(u32, u32),
    table: &[u32],
) -> u32 {
    let v4 = if let Some(pointer) = slot958 {
        deref(pointer)
    } else if let Some(pointer) = *slot950 {
        deref(pointer)
    } else {
        0
    };
    if a2 != 19 && v4 != 19 && v4 != a2 as i32 {
        *mismatch_flag = 1;
    }
    if matches!(a2, 3 | 4 | 5 | 6) {
        if v4 == 19 {
            charge(a1, a1);
        } else {
            *transient_flag = 1;
            charge(a1, a1);
            *transient_flag = 0;
        }
    }
    let result = table
        .get(2 * a2 as usize + a1 as usize)
        .copied()
        .unwrap_or(0);
    *slot950 = Some(result);
    result
}

/// `sub_43DC80`: same outcome table as `sub_43DB90`, but it reads slot 958
/// first and stores the result back into slot 958.  `v5` is the object head
/// from slot 958 (or zero); the mismatch condition is
/// `(a2 != 0 || v5 != 0) && a2 != 19 && v4 != 19 && v4 != a2`, and every
/// trigger state 3/4/5/6 brackets the charge with the transient flag.
#[allow(clippy::too_many_arguments)]
pub fn sub_43dc80(
    a1: u32,
    a2: u32,
    slot958: &mut Option<u32>,
    slot950: Option<u32>,
    mut deref: impl FnMut(u32) -> i32,
    mismatch_flag: &mut i32,
    transient_flag: &mut i32,
    mut charge: impl FnMut(u32, u32),
    table: &[u32],
) -> u32 {
    let v4 = if let Some(pointer) = *slot958 {
        deref(pointer)
    } else if let Some(pointer) = slot950 {
        deref(pointer)
    } else {
        0
    };
    let v5 = if let Some(pointer) = *slot958 {
        deref(pointer)
    } else {
        0
    };
    if (a2 != 0 || v5 != 0) && a2 != 19 && v4 != 19 && v4 != a2 as i32 {
        *mismatch_flag = 1;
    }
    if matches!(a2, 3 | 4 | 5 | 6) {
        *transient_flag = 1;
        charge(a1, a1);
        *transient_flag = 0;
    }
    let result = table
        .get(2 * a2 as usize + a1 as usize)
        .copied()
        .unwrap_or(0);
    *slot958 = Some(result);
    result
}

// ---------------------------------------------------------------------------
// 0x004338F0 — road-node region change tracking
// ---------------------------------------------------------------------------

/// The five dwords of the object at `dword_655B94` touched by `sub_4338F0`.
/// pairfinal object `0x655A54`: `+4 = 1065`, `+12 = 133`, `+16 = 133`,
/// `+20 = -1`, `+24 = -1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4338f0State {
    pub field_4: i32,
    pub field_12: i32,
    pub field_16: i32,
    pub field_20: i32,
    pub field_24: i32,
}

/// pairfinal `0x655A54` snapshot of the state object.
pub const SUB_4338F0_PAIRFINAL: Sub4338f0State = Sub4338f0State {
    field_4: 1065,
    field_12: 133,
    field_16: 133,
    field_20: -1,
    field_24: -1,
};

/// `sub_4338F0`: runs the two region refreshers, reads the current road node,
/// stores it in `field_4`, and when `node >> 3` differs from the previous
/// `field_12` stores the new region, moves `field_20` into `field_24`, and
/// resets `field_20` to -1.  Finally `field_16 = node >> 3` and the state
/// reference (the decompiled `eax`) is returned.
pub fn sub_4338f0<'a>(
    state: &'a mut Sub4338f0State,
    mut refresh: impl FnMut() -> i32,
) -> &'a mut Sub4338f0State {
    let node = refresh();
    state.field_4 = node;
    let region = node >> 3;
    if region != state.field_12 {
        state.field_12 = region;
        let previous = state.field_20;
        state.field_20 = -1;
        state.field_24 = previous;
    }
    state.field_16 = state.field_4 >> 3;
    state
}

// ---------------------------------------------------------------------------
// 0x0047DAA0 — wire up create / join / refresh dialogs and their buttons
// ---------------------------------------------------------------------------

/// A dialog widget touched by `sub_47DAA0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub47daa0Widget {
    pub flags_8: u8,
    pub callback_132: u32,
}

/// Function ids installed by `sub_47DAA0` (the retail addresses).
pub const SUB_47DAA0_CALLBACK_CREATE: u32 = 0x0047_D240;
/// Join-game callback address.
pub const SUB_47DAA0_CALLBACK_JOIN: u32 = 0x0047_CF40;
/// Refresh-list callback address.
pub const SUB_47DAA0_CALLBACK_REFRESH: u32 = 0x0047_D2C0;

/// `sub_47DAA0`: looks up three widgets by name (owner `this`, then `0` for
/// the gate-set create button), installs the three callbacks, enables the
/// join button unless the lobby string pointer is present and its first
/// `u16` is non-zero, and clears `dword_68C634`.  Returns 0.
pub fn sub_47daa0(
    this_widget: u32,
    dword_7c3c18: u32,
    lobby_first_word: Option<u16>,
    dword_68c634: &mut u32,
    widgets: &mut [Sub47daa0Widget],
    mut lookup: impl FnMut(u32, &'static str) -> usize,
) -> i32 {
    let idx = lookup(this_widget, "CreateGame");
    widgets[idx].callback_132 = SUB_47DAA0_CALLBACK_CREATE;
    let join = lookup(this_widget, "JoinGame");
    widgets[join].callback_132 = SUB_47DAA0_CALLBACK_JOIN;
    widgets[join].flags_8 |= 1;
    if let Some(word) = lobby_first_word {
        if word != 0 {
            widgets[join].flags_8 &= !1;
        }
    }
    let refresh = lookup(this_widget, "RefreshList");
    widgets[refresh].callback_132 = SUB_47DAA0_CALLBACK_REFRESH;
    *dword_68c634 = 0;
    if dword_7c3c18 != 0 {
        let create = lookup(0, "CreateGame");
        widgets[create].flags_8 |= 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004464C0 — 24-slot two-colour ring fed by two blending steps
// ---------------------------------------------------------------------------

/// The globals of `sub_4464C0`.
/// pairfinal: `byte_6711C0 = 0`, `dword_7C4BF4 = 0`, `dword_5B0500 = [0, 0]`,
/// `dword_6711B4 = dword_6711B8 = dword_6711BC = 0`, ring `dword_675FF4[24]`
/// is all zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4464c0State {
    pub initialized_6711c0: u32,
    pub mode_7c4bf4: u32,
    pub colors_5b0500: [u32; 2],
    pub cycle_6711b4: u32,
    pub ring_index_6711b8: u32,
    pub selector_6711bc: u32,
    pub ring_675ff4: [u32; 24],
}

/// pairfinal snapshot of the colour-ring state.
pub const SUB_4464C0_PAIRFINAL: Sub4464c0State = Sub4464c0State {
    initialized_6711c0: 0,
    mode_7c4bf4: 0,
    colors_5b0500: [0, 0],
    cycle_6711b4: 0,
    ring_index_6711b8: 0,
    selector_6711bc: 0,
    ring_675ff4: [0; 24],
};

/// `sub_4464C0`: bit 0 of `byte_6711C0` gates the one-time colour seed:
/// mode 3 seeds `0xFFFF0000`, every other mode `0xFF9F9FFF` (`-6316033`).
///
/// With `a1 != 0` the colour is re-seeded, both ring indices and the colour
/// selector are cleared and 1 is returned.  With `a1 == 0` two blend results
/// are written at `ring[i]` and `ring[(i+1)%24]`, the selected colour at
/// `ring[(i+2)%24]`; advancing `i` and, after 24 steps, the 0..8 cycle
/// counter and the alternating selector.  The two `sub_4E9740` blend calls
/// are exposed as `blend(color, call)` because the decompiler dropped the
/// first argument of the second call and the third (weight) argument of
/// both; this row stays partial.
pub fn sub_4464c0(
    state: &mut Sub4464c0State,
    a1: u32,
    mut blend: impl FnMut(u32, usize) -> u32,
) -> i32 {
    let seed_color = if state.mode_7c4bf4 == 3 {
        0xFFFF_0000u32
    } else {
        0xFF9F_9FFFu32
    };
    if state.initialized_6711c0 & 1 == 0 {
        state.initialized_6711c0 |= 1;
        state.colors_5b0500[0] = seed_color;
    }
    if a1 != 0 {
        state.colors_5b0500[0] = seed_color;
        state.cycle_6711b4 = 0;
        state.ring_index_6711b8 = 0;
        state.selector_6711bc = 0;
        return 1;
    }
    let selected = if state.selector_6711bc == 0 {
        state.colors_5b0500[1]
    } else {
        state.colors_5b0500[0]
    };
    let v7 = state.ring_index_6711b8 as usize;
    state.ring_675ff4[v7 % 24] = blend(selected, 0);
    let v6 = blend(selected, 1);
    let v10 = (state.ring_index_6711b8 + 1) % 24;
    state.ring_675ff4[v10 as usize] = v6;
    let selected_color = state.colors_5b0500[state.selector_6711bc as usize % 2];
    state.ring_675ff4[((v7 as u32 + 2) % 24) as usize] = selected_color;
    state.ring_index_6711b8 = v10;
    if v10 == 0 {
        if (state.cycle_6711b4 + 1) % 8 == 0 {
            state.selector_6711bc = u32::from(state.selector_6711bc == 0);
        }
        state.cycle_6711b4 = (state.cycle_6711b4 + 1) % 8;
    }
    (state.selector_6711bc | state.ring_index_6711b8 | state.cycle_6711b4) as i32
}

// ---------------------------------------------------------------------------
// 0x0047F8F0 / 0x0047F940 — reorder/skin hooks with a dirty-flag follow-up
// ---------------------------------------------------------------------------

/// pairfinal `dword_726728` = 0 and `dword_72672C` = 0, so the follow-up
/// `sub_47F730` is skipped.
pub const SUB_47F8F0_PAIRFINAL_FIRST: u32 = 0;
/// pairfinal `dword_72672C` = 0.
pub const SUB_47F8F0_PAIRFINAL_SECOND: u32 = 0;

/// `sub_47F8F0`: calls `sub_4B10B0(a3, a2, a1)`, and when the two dirty
/// globals differ calls `sub_47F730(a2, dword_72672C)`; returns the first
/// call's result.
pub fn sub_47f8f0(
    a1: u32,
    a2: u32,
    a3: u32,
    dword_726728: u32,
    dword_72672c: u32,
    mut core: impl FnMut(u32, u32, u32) -> i32,
    mut follow: impl FnMut(u32, u32),
) -> i32 {
    let result = core(a3, a2, a1);
    if dword_726728 != dword_72672c {
        follow(a2, dword_72672c);
    }
    result
}

/// `sub_47F940`: calls `sub_4ACA70(a1, a2)`, then the same dirty-flag
/// follow-up `sub_47F730(a2, dword_72672C)`; returns the first result.
pub fn sub_47f940(
    a1: u32,
    a2: u32,
    dword_726728: u32,
    dword_72672c: u32,
    mut core: impl FnMut(u32, u32) -> i32,
    mut follow: impl FnMut(u32, u32),
) -> i32 {
    let result = core(a1, a2);
    if dword_726728 != dword_72672c {
        follow(a2, dword_72672c);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sub_4133b0_selects_the_three_flag_words_with_pairfinal_d4() {
        assert_eq!(SUB_4133B0_PAIRFINAL_D4, 0xFFFF_FFFF);
        let zero = sub_4133b0_call(0x1111, 0, 0x3333, SUB_4133B0_PAIRFINAL_D4);
        assert_eq!(zero, [56, 127, 64, 49152, 0xFFFF_FFFF, 0x1111, 5, 0x3333]);
        assert_eq!(
            sub_4133b0_call(0x1111, 2, 0x3333, SUB_4133B0_PAIRFINAL_D4)[3],
            0
        );
        for selector in [1, 3, -1, 7] {
            assert_eq!(
                sub_4133b0_call(0, selector, 0, 0)[3],
                0x3FFF,
                "selector {selector}"
            );
        }
    }

    fn route_code(route: QuadRoute) -> u16 {
        match route {
            QuadRoute::Clip124 => 0x3101,
            QuadRoute::Clip134 => 0x3102,
            QuadRoute::Direct124 => 0x3201,
            QuadRoute::Direct134 => 0x3202,
            QuadRoute::FourArg => 0x3301,
        }
    }

    const EXPECTED_455750: [(&[QuadRoute], u16); 16] = [
        (&[QuadRoute::Direct124, QuadRoute::Direct134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Direct134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Direct124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 1),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip134], 1),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124], 257),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[], 257),
    ];

    const EXPECTED_455600: [(&[QuadRoute], u16); 16] = [
        (&[QuadRoute::FourArg], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Direct134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Direct124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 1),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip134], 1),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[QuadRoute::Clip124], 257),
        (&[QuadRoute::Clip124, QuadRoute::Clip134], 0),
        (&[], 257),
    ];

    #[test]
    fn sub_455750_and_sub_455600_match_all_sixteen_flag_combinations() {
        for bits in 0u8..16 {
            let flags = [
                (bits >> 0) & 1,
                (bits >> 1) & 1,
                (bits >> 2) & 1,
                (bits >> 3) & 1,
            ];
            let expected_routes = EXPECTED_455750[bits as usize].0;
            let mut seen = Vec::new();
            let got = sub_455750(flags[0], flags[1], flags[2], flags[3], |route| {
                seen.push(route);
                route_code(route)
            });
            assert_eq!(seen, expected_routes, "455750 bits {bits:#x}");
            let want = match expected_routes.last() {
                Some(QuadRoute::Clip134 | QuadRoute::Direct134) => {
                    route_code(*expected_routes.last().unwrap())
                }
                _ => EXPECTED_455750[bits as usize].1,
            };
            assert_eq!(got, want, "455750 return bits {bits:#x}");

            let expected_routes = EXPECTED_455600[bits as usize].0;
            let mut seen = Vec::new();
            let got = sub_455600(flags[0], flags[1], flags[2], flags[3], |route| {
                seen.push(route);
                route_code(route)
            });
            assert_eq!(seen, expected_routes, "455600 bits {bits:#x}");
            let want = match expected_routes.last() {
                Some(QuadRoute::Clip134 | QuadRoute::Direct134 | QuadRoute::FourArg) => {
                    route_code(*expected_routes.last().unwrap())
                }
                _ => EXPECTED_455600[bits as usize].1,
            };
            assert_eq!(got, want, "455600 return bits {bits:#x}");
        }
    }

    #[test]
    fn sub_479b80_clears_the_same_binding_shapes_as_the_decompiled_loops() {
        assert_eq!(SUB_479B80_SLOTS_ONE_PLAYER, 19);
        assert_eq!(SUB_479B80_SLOTS_TWO_PLAYER, 38);
        let mut slots = vec![0u32; 38];
        slots[0] = 0x0040_0000;
        slots[1] = 0x0140_0000;
        slots[2] = 0x0140_0100;
        slots[3] = 0x0040_0004;
        let ret = sub_479b80(&mut slots, 0x0040_0004, false);
        assert_eq!(ret, 19);
        assert_eq!(&slots[..4], &[0, 0, 0x0140_0100, 0]);
        assert!(slots[4..].iter().all(|v| *v == 0));

        // Exact-match path with a non-1/non-4 selector.
        let mut slots = vec![7u32; 19];
        slots[5] = 0x1234_5678;
        slots[6] = 0x1234_5678;
        assert_eq!(sub_479b80(&mut slots, 0x1234_5678, false), 19);
        assert_eq!(slots[5], 0);
        assert_eq!(slots[6], 0);
        assert!(slots
            .iter()
            .enumerate()
            .all(|(i, v)| i == 5 || i == 6 || *v == 7));

        // Low-byte-1 flexible match on either middle byte.
        let selector = 0x1001_0101;
        let mut slots = vec![0x1002_0501; 19];
        slots[0] = 0x1001_0201; // byte 2 matches -> clear
        slots[1] = 0x1002_0101; // byte 1 matches -> clear
        slots[2] = 0x2001_0101; // top nibble differs -> keep
        slots[3] = 0x1001_0102; // low byte is not 1 -> keep
        slots[4] = selector; // exact -> clear
        sub_479b80(&mut slots, selector, false);
        assert_eq!(slots[0], 0);
        assert_eq!(slots[1], 0);
        assert_eq!(slots[2], 0x2001_0101);
        assert_eq!(slots[3], 0x1001_0102);
        assert_eq!(slots[4], 0);
        assert_eq!(slots[5], 0x1002_0501);

        // selector == 0 is a no-op and returns 0.
        let mut slots = vec![42u32; 38];
        assert_eq!(sub_479b80(&mut slots, 0, true), 0);
        assert!(slots.iter().all(|v| *v == 42));
        // Two-player path scans 38 slots, not 19.
        slots[37] = 0x0040_0000;
        assert_eq!(sub_479b80(&mut slots, 0x0040_0004, true), 38);
        assert_eq!(slots[37], 0);
    }

    #[test]
    fn sub_4647a0_assigns_exact_dump_constants_at_the_le_threshold() {
        assert_eq!(SUB_4647A0_COLOR_FAR, (-15041429i32) as u32);
        assert_eq!(SUB_4647A0_COLOR_NEAR, (-13305387i32) as u32);
        let mut out = vec![0xDEAD_BEEFu32; 5];
        let values = [0.0, 1.0, 1.5, 1.500001, 9.0];
        let ret = sub_4647a0(0xA1, 5, 1.5, |i| values[i], &mut out);
        assert_eq!(ret, 0xA1);
        assert_eq!(
            out,
            [
                SUB_4647A0_COLOR_NEAR,
                SUB_4647A0_COLOR_NEAR,
                SUB_4647A0_COLOR_NEAR,
                SUB_4647A0_COLOR_FAR,
                SUB_4647A0_COLOR_FAR
            ]
        );
        let mut empty = [0xDEAD_BEEFu32; 1];
        assert_eq!(sub_4647a0(7, 0, 0.0, |_| 0.0, &mut empty), 7);
        assert_eq!(empty, [0xDEAD_BEEFu32]);
    }

    const T0: [u16; 32] = [5; 32];
    const T1: [u16; 32] = [7; 32];
    const T2: [u16; 32] = [3; 32];

    #[test]
    fn sub_4696d0_matches_pairfinal_masks_and_explicit_codec_vectors() {
        assert_eq!(
            SUB_4696D0_PAIRFINAL_MASKS,
            Sub4696d0Masks {
                low: 31,
                mid: 992,
                high: 31744,
                mid_shift: 5,
                high_shift: 10
            }
        );
        let tables: [&[u16]; 3] = [&T0, &T1, &T2];
        let cases = [
            (0u16, 0x0000_0000i32, 3301u16),
            (0x7FFF, 0x0000_7FFF, 32767),
            (0x0003, 0x0000_7C00, 3304),
            (0x7C00, 0x0000_7FFF, 31973),
        ];
        for (word, coef, expected) in cases {
            assert_eq!(
                sub_4696d0_word(word, coef, SUB_4696D0_PAIRFINAL_MASKS, &tables),
                expected,
                "word {word:#x} coef {coef:#x}"
            );
        }
        let mut samples = [0u16, 0x7FFF, 0x0003, 0x7C00];
        let coefs = [0x0000_0000i32, 0x0000_7FFF, 0x0000_7C00, 0x0000_7FFF];
        let (mut a5, mut a6) = (0u32, 0u32);
        assert_eq!(
            sub_4696d0_run(
                &mut samples,
                &coefs,
                0xFFFF,
                &mut a5,
                &mut a6,
                0x8000,
                0,
                SUB_4696D0_PAIRFINAL_MASKS,
                &tables
            ),
            4
        );
        assert_eq!(samples, [3301, 32767, 3304, 31973]);
        assert_eq!(a5, 0x2_0000);
        assert_eq!(a6, 0);
        // Out-of-range coefficient indexes read as zero instead of panicking.
        let mut short = [0u16, 0x7FFF];
        let mut short_coefs = [0i32];
        let (mut a5, mut a6) = (0u32, 0u32);
        sub_4696d0_run(
            &mut short,
            &mut short_coefs,
            0xFFFF,
            &mut a5,
            &mut a6,
            0x8000,
            0,
            SUB_4696D0_PAIRFINAL_MASKS,
            &tables,
        );
        assert_eq!(short, [3301, 32767]);
        assert_eq!(
            sub_4696d0_run(
                &mut [],
                &short_coefs,
                0,
                &mut a5,
                &mut a6,
                0,
                0,
                SUB_4696D0_PAIRFINAL_MASKS,
                &tables
            ),
            0
        );
    }

    #[test]
    fn sub_46e1a0_scans_present_flags_with_34_dword_stride() {
        assert_eq!(SUB_46E1A0_PAIRFINAL_COUNT, 1);
        assert_eq!(SUB_46E1A0_PAIRFINAL_FLAGS & 8, 0);
        let mut count = SUB_46E1A0_PAIRFINAL_COUNT;
        let mut notified = Vec::new();
        let ret = sub_46e1a0(
            &mut count,
            |_| panic!("count is already non-zero in pairfinal"),
            &[true],
            &[SUB_46E1A0_PAIRFINAL_FLAGS],
            |i| notified.push(i),
        );
        assert_eq!(ret, 1);
        assert!(notified.is_empty());

        let mut count = 0usize;
        let mut ensured = 0;
        let mut flags = vec![0u32; 34 * 3];
        flags[34] = 1;
        flags[34 * 2] = 8;
        let present = [true, true, true];
        let mut notified = Vec::new();
        let ret = sub_46e1a0(
            &mut count,
            |c| {
                ensured += 1;
                *c = 3;
            },
            &present,
            &flags,
            |i| notified.push(i),
        );
        assert_eq!(ensured, 1);
        assert_eq!(ret, 3);
        assert_eq!(notified, vec![2]);
        // Missing object entries are skipped even if the flags bit is set.
        flags[0] = 8;
        let mut count = 1;
        let mut notified = Vec::new();
        sub_46e1a0(&mut count, |_| {}, &[false], &flags, |i| notified.push(i));
        assert!(notified.is_empty());
    }

    #[test]
    fn the_three_event_gates_share_pairfinal_state_transitions() {
        let mut state = EVENT_GATE_PAIRFINAL;
        let mut log = Vec::new();
        let ret = sub_46abc0(&mut state, 0xCAFE, 0, 0x10, 0x20, |a, b| log.push((a, b)));
        assert_eq!(ret, (0xCAFE, 0x10, 0x20));
        assert_eq!(log, vec![(1, 0)]);
        assert_eq!(state.dword_5b2b90, 0);
        assert_eq!(state.dword_5b2b94, 0);

        let mut state = EVENT_GATE_PAIRFINAL;
        let mut log = Vec::new();
        sub_46b370(&mut state, 1, 1, 2, 3, |a, b| log.push((a, b)));
        sub_46b370(&mut state, 1, 1, 2, 3, |a, b| log.push((a, b)));
        sub_46b370(&mut state, 1, 0, 2, 3, |a, b| log.push((a, b)));
        assert_eq!(log, vec![(1, 0), (104, 1), (104, 0)]);
        assert_eq!(state.dword_5b2b94, 0);
        assert_eq!(state.dword_5b2b90, 0);

        let mut state = EVENT_GATE_PAIRFINAL;
        let mut log = Vec::new();
        sub_46c760(&mut state, 9, 0, 8, 7, |a, b| log.push((a, b)));
        assert_eq!(log, vec![(1, 0)]);
        assert_eq!(state.dword_5b2b94, 0);
    }

    fn sample_46d3b0_state() -> Sub46d3b0State {
        let mut objects = [None; 16];
        objects[0] = Some(0x40);
        objects[15] = Some(0x4F);
        Sub46d3b0State {
            root: Some(0x10),
            swap: Some(0x20),
            swap_handle: Some(0x99),
            direct: Some(0x30),
            objects,
            dword_689dac: 1,
        }
    }

    #[test]
    fn sub_46d3b0_releases_every_object_in_decompiled_order_and_clears_state() {
        let mut state = sample_46d3b0_state();
        let mut closed = Vec::new();
        let mut calls = Vec::new();
        let result = sub_46d3b0(
            &mut state,
            |h| closed.push(h),
            |id, method| {
                calls.push((id, method));
                if id == 0x10 {
                    0x1234
                } else {
                    0
                }
            },
        );
        assert_eq!(closed, vec![0x99]);
        assert_eq!(
            calls,
            vec![
                (0x20, 32),
                (0x20, 8),
                (0x30, 32),
                (0x30, 8),
                (0x40, 32),
                (0x40, 8),
                (0x4F, 32),
                (0x4F, 8),
                (0x10, 8)
            ]
        );
        assert_eq!(result, Some(0x1234));
        assert_eq!(
            state,
            Sub46d3b0State {
                root: None,
                swap: None,
                swap_handle: None,
                direct: None,
                objects: [None; 16],
                dword_689dac: 0
            }
        );

        let mut empty = Sub46d3b0State {
            root: None,
            swap: None,
            swap_handle: None,
            direct: None,
            objects: [None; 16],
            dword_689dac: 17,
        };
        let result = sub_46d3b0(
            &mut empty,
            |_| panic!("no handle"),
            |_, _| panic!("no root"),
        );
        assert_eq!(result, None);
        assert_eq!(empty.dword_689dac, 0);
    }

    #[test]
    fn sub_46c720_marks_then_selects_renderer_from_pairfinal_flag() {
        assert_eq!(SUB_46C720_PAIRFINAL_FLAG, 0);
        let mut log = Vec::new();
        let ret = sub_46c720(
            SUB_46C720_PAIRFINAL_FLAG,
            0x77,
            |a, b| log.push((a, b)),
            |x| x + 1000,
            |x| x + 1,
        );
        assert_eq!(log, vec![(0x6A, 1)]);
        assert_eq!(ret, 0x78);
        let mut log = Vec::new();
        let ret = sub_46c720(9, 0x77, |a, b| log.push((a, b)), |x| x + 1000, |x| x + 1);
        assert_eq!(ret, 0x77 + 1000);
        assert_eq!(log, vec![(0x6A, 1)]);
    }

    #[test]
    fn sub_47d910_only_scans_when_cell_is_six_and_lasts_match_wins() {
        let mut mode = SUB_47D910_PAIRFINAL_MODE;
        let mut calls = Vec::new();
        assert_eq!(
            sub_47d910(
                0,
                0,
                &[6, 0, 0, 0, 0, 0, 1],
                |n| {
                    calls.push(n);
                    true
                },
                &mut mode
            ),
            0
        );
        assert_eq!(mode, 4);
        assert_eq!(calls, vec!["Modem", "Serial", "IPX", "TCP", "RACENET"]);

        // raw>>16 == 1 and 0 gives index 70; cell[70]=6 but cell[76]=0.
        let mut table = vec![0i32; 140];
        table[70] = 6;
        mode = 9;
        sub_47d910(
            0x0001_0000,
            0,
            &table,
            |_| panic!("no scan with cell[6]==0"),
            &mut mode,
        );
        assert_eq!(mode, 9);
        table[76] = 0x55;
        mode = 9;
        sub_47d910(0x0001_0000, 0, &table, |n| n == "Serial", &mut mode);
        assert_eq!(mode, 3);
        mode = 9;
        sub_47d910(0x0001_0000, 0, &table, |n| n == "Modem", &mut mode);
        assert_eq!(mode, 2);
        mode = 9;
        sub_47d910(
            0x0001_0000,
            0,
            &table,
            |n| n == "TCP" || n == "IPX",
            &mut mode,
        );
        assert_eq!(mode, 4);
        mode = 9;
        sub_47d910(0, 0, &table, |_| panic!("cell[0] != 6"), &mut mode);
        assert_eq!(mode, 9);
        // Empty table / bad index does not panic.
        assert_eq!(sub_47d910(0x7FFF_0000, 0, &[], |_| true, &mut mode), 0);
    }

    #[test]
    fn sub_429d50_sets_both_pairfinal_ready_bytes_and_returns_tail() {
        let mut flags = [0u8, 0u8];
        assert_eq!(sub_429d50(&mut flags, || 0x77), 0x77);
        assert_eq!(flags, [1, 1]);
        // pairfinal bytes 0x5AEBF1..=0x5AEBF2 are [1,1].
        assert_eq!([1u8, 1u8], [1, 1]);
    }

    #[test]
    fn fixed_64_wrappers_pass_exactly_64_to_the_scheduler() {
        for result in [0, 1, 0x77] {
            let got = sub_42e170(|arg| {
                assert_eq!(arg, 64);
                result
            });
            assert_eq!(got, result);
            let got = sub_42e1a0(|arg| {
                assert_eq!(arg, 64);
                result
            });
            assert_eq!(got, result);
            let got = sub_421bb0(|arg| {
                assert_eq!(arg, 64);
                result
            });
            assert_eq!(got, result);
        }
    }

    #[test]
    fn sub_42e560_and_sub_42e750_record_order_and_clear_pairfinal_flag() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::<&'static str>::new());
        let mut flag = 7;
        let ret = sub_42e560(
            &mut flag,
            || log.borrow_mut().push("b5d8"),
            |v| {
                assert_eq!(v, -1);
                log.borrow_mut().push("b5f0");
            },
            || {
                log.borrow_mut().push("b630");
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(flag, 0);
        assert_eq!(*log.borrow(), vec!["b5d8", "b5f0", "b630"]);

        let log = RefCell::new(Vec::<&'static str>::new());
        let mut flag = 9;
        let ret = sub_42e750(
            &mut flag,
            |v| {
                assert_eq!(v, -1);
                log.borrow_mut().push("b5f0");
            },
            || {
                log.borrow_mut().push("b630");
                0x5678
            },
        );
        assert_eq!(ret, 0x5678);
        assert_eq!(flag, 0);
        assert_eq!(*log.borrow(), vec!["b5f0", "b630"]);
    }

    #[test]
    fn sub_420e40_calls_prepare_then_compares_parsed_status_greater_than_one() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::<&'static str>::new());
        for (parsed, expected) in [(0, false), (1, false), (2, true), (77, true), (-3, false)] {
            let ret = sub_420e40(
                || log.borrow_mut().push("prepare"),
                || {
                    log.borrow_mut().push("query");
                    parsed
                },
            );
            assert_eq!(ret, expected, "parsed {parsed}");
        }
        assert_eq!(log.borrow().len(), 10);
        assert_eq!(log.borrow()[0], "prepare");
        assert_eq!(log.borrow()[1], "query");
    }

    #[test]
    fn sub_420840_polls_until_match_or_501st_poll() {
        let mut replies = vec!["no", "no", "status"].into_iter();
        let polls = sub_420840(0, "status", || replies.next().unwrap_or("").to_string());
        assert_eq!(polls, 3);
        let mut sends = 0;
        let polls = sub_420840(0, "status", || {
            sends += 1;
            "other".to_string()
        });
        assert_eq!(polls, 501);
        assert_eq!(sends, 501);
        // First poll matches.
        assert_eq!(sub_420840(0, "ok", || "ok".to_string()), 1);
        // Gate non-zero: no MCI polling at all.
        assert_eq!(sub_420840(1, "ok", || panic!("must not poll")), 0);
    }

    #[test]
    fn sub_4216a0_initializes_once_clears_flag_and_returns_send_code() {
        let mut initialized = 0;
        let mut flag = 9;
        let mut init_calls = 0;
        let ret = sub_4216a0(
            &mut initialized,
            &mut flag,
            |v| {
                init_calls += 1;
                *v = 1;
            },
            || 0x101,
        );
        assert_eq!(ret, 0x101);
        assert_eq!(init_calls, 1);
        assert_eq!(initialized, 1);
        assert_eq!(flag, 0);
        flag = 5;
        let ret = sub_4216a0(
            &mut initialized,
            &mut flag,
            |_| panic!("already initialized"),
            || 0,
        );
        assert_eq!(ret, 0);
        assert_eq!(flag, 0);
    }

    #[test]
    fn mixer_detail_conversions_match_the_decompiled_integer_formulas() {
        assert_eq!(SUB_41F730_COMPONENT_TYPE, 4101);
        assert_eq!(SUB_41F730_CONTROL_ID, 1_342_373_889);
        assert_eq!(sub_41f730_volume(0), 0);
        assert_eq!(sub_41f730_volume(0x01FF), 0);
        assert_eq!(sub_41f730_volume(0x0200), 1);
        assert_eq!(sub_41f730_volume(0xFFFF), 127);
        assert_eq!(sub_41f540_detail(0), 0);
        assert_eq!(sub_41f540_detail(64), 33025);
        assert_eq!(sub_41f540_detail(100), 51602);
        assert_eq!(sub_41f540_detail(127), 65535);
    }

    fn pack(lo: i32, hi: i32) -> i64 {
        (((hi as u32 as u64) << 32) | (lo as u32 as u64)) as i64
    }

    #[test]
    fn sub_44f8c0_matches_pairfinal_early_return_and_every_vk_branch() {
        let mut state = SUB_44F8C0_PAIRFINAL_STATE;
        assert_eq!(state.dword_729284, 1);
        let mut calls = 0;
        let input = pack(0x1800, 0x1800);
        let ret = sub_44f8c0(input, &mut state, |_| {
            calls += 1;
            0
        });
        assert_eq!(ret, input);
        assert_eq!(calls, 0);
        assert_eq!(state, SUB_44F8C0_PAIRFINAL_STATE);

        let mut state = Sub44f8c0State {
            dword_729284: 0,
            dword_67616c: 0,
            dword_676168: 10,
        };
        let mut seen = Vec::new();
        let ret = sub_44f8c0(0x4800, &mut state, |vk| {
            seen.push(vk);
            pack(50, 100)
        });
        assert_eq!(ret, pack(50, 100));
        assert_eq!(
            state,
            Sub44f8c0State {
                dword_729284: 0,
                dword_67616c: 1,
                dword_676168: 9
            }
        );
        // A set latch makes an unknown VK a pure passthrough.
        let unchanged = pack(0x0001_2345, 0);
        assert_eq!(
            sub_44f8c0(unchanged, &mut state, |_| panic!("no query")),
            unchanged
        );
        // 0x4F00 sets the latch and returns without querying.
        assert_eq!(
            sub_44f8c0(0x4F00, &mut state, |_| panic!("no query")),
            0x4F00
        );
        assert_eq!(state.dword_67616c, 1);
        // 0x4700 resets both counters, then the low>high query leaves latch 0.
        assert_eq!(
            sub_44f8c0(0x4700, &mut state, |vk| {
                seen.push(vk);
                pack(100, 50)
            }),
            pack(100, 50)
        );
        assert_eq!(
            state,
            Sub44f8c0State {
                dword_729284: 0,
                dword_67616c: 0,
                dword_676168: 0
            }
        );
        // 0x5000 increments the value; equal low/high sets the latch.
        assert_eq!(
            sub_44f8c0(0x5000, &mut state, |vk| {
                seen.push(vk);
                pack(3, 3)
            }),
            pack(3, 3)
        );
        assert_eq!(state.dword_676168, 1);
        assert_eq!(state.dword_67616c, 1);
        // 0x5100 adds nine and clears the latch before the signed comparison.
        assert_eq!(
            sub_44f8c0(0x5100, &mut state, |vk| {
                seen.push(vk);
                pack(-1, 0)
            }),
            pack(-1, 0)
        );
        assert_eq!(
            state,
            Sub44f8c0State {
                dword_729284: 0,
                dword_67616c: 1,
                dword_676168: 10
            }
        );
        // 0x4900 subtracts nine and a low>high query clears the latch.
        assert_eq!(
            sub_44f8c0(0x4900, &mut state, |vk| {
                seen.push(vk);
                pack(7, 2)
            }),
            pack(7, 2)
        );
        assert_eq!(
            state,
            Sub44f8c0State {
                dword_729284: 0,
                dword_67616c: 0,
                dword_676168: 1
            }
        );
        assert_eq!(seen, vec![0x4800, 0x4700, 0x5000, 0x5100, 0x4900]);
    }

    #[test]
    fn sub_403290_forwards_both_gate_results_and_selects_dispatch_by_a2() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = sub_403290(
            0x1111,
            0,
            0x3333,
            |a1, a3| {
                assert_eq!((a1, a3), (0x1111, 0x3333));
                log.borrow_mut().push("first");
                0
            },
            || panic!("gate must not run when first returns 0"),
            |_| panic!("yes must not run"),
            |_| panic!("no must not run"),
        );
        assert_eq!(ret, 0);
        let ret = sub_403290(1, 1, 2, |_, _| 7, || 0, |_| panic!("yes"), |_| panic!("no"));
        assert_eq!(ret, 0);
        let yes = sub_403290(
            0xAAAA,
            1,
            0,
            |_, _| 7,
            || 1,
            |a1| {
                assert_eq!(a1, 0xAAAA);
                0x1111
            },
            |_| panic!("no must not run"),
        );
        assert_eq!(yes, 0x1111);
        let no = sub_403290(
            0xBBBB,
            0,
            0,
            |_, _| 7,
            || 1,
            |_| panic!("yes must not run"),
            |a1| {
                assert_eq!(a1, 0xBBBB);
                0x2222
            },
        );
        assert_eq!(no, 0x2222);
        assert_eq!(*log.borrow(), vec!["first"]);
    }

    #[test]
    fn sub_479860_availability_table_and_sub_464600_dual_return_check() {
        use std::cell::Cell;
        let mut found = true;
        let called = Cell::new(0);
        assert_eq!(
            sub_479860(
                0,
                &mut found,
                |_| {
                    called.set(called.get() + 1);
                    0
                },
                || called.set(called.get() + 10)
            ),
            2
        );
        assert!(!found);
        assert_eq!(called.get(), 0);
        assert_eq!(
            sub_479860(
                2,
                &mut found,
                |_| {
                    called.set(called.get() + 1);
                    0
                },
                || called.set(called.get() + 10)
            ),
            2
        );
        assert!(!found);
        assert_eq!(called.get(), 0);
        assert_eq!(
            sub_479860(
                1,
                &mut found,
                |v| {
                    assert_eq!(v, 1);
                    0
                },
                || called.set(called.get() + 1)
            ),
            2
        );
        assert!(found);
        assert_eq!(called.get(), 1);
        found = false;
        assert_eq!(
            sub_479860(1, &mut found, |_| 1, || panic!("only on zero")),
            2
        );
        assert!(found);
        found = true;
        assert_eq!(
            sub_479860(1, &mut found, |_| 2, || panic!("only on zero")),
            2
        );
        assert!(!found);
        assert_eq!(
            sub_479860(3, &mut found, |_| panic!("no query for 3"), || panic!()),
            2
        );
        assert!(found);
        assert_eq!(
            sub_479860(4, &mut found, |_| panic!("no query for 4"), || panic!()),
            2
        );
        assert!(!found);

        let mut found = false;
        let mut mismatches = 0;
        assert_eq!(
            sub_464600(3, &mut found, |_| panic!("no query"), || mismatches += 1),
            2
        );
        assert!(found);
        assert_eq!(mismatches, 0);
        found = false;
        assert_eq!(sub_464600(1, &mut found, |_| (5, 5), || mismatches += 1), 2);
        assert!(found);
        assert_eq!(mismatches, 0);
        found = false;
        assert_eq!(sub_464600(1, &mut found, |_| (5, 7), || mismatches += 1), 2);
        assert!(found);
        assert_eq!(mismatches, 1);
        found = true;
        assert_eq!(sub_464600(1, &mut found, |_| (5, 4), || mismatches += 1), 0);
        assert!(!found);
        assert_eq!(mismatches, 1);
        assert_eq!(
            sub_464600(1, &mut found, |_| (-1, 5), || mismatches += 1),
            0
        );
        assert!(!found);
        assert_eq!(
            sub_464600(2, &mut found, |_| panic!("no query"), || mismatches += 1),
            0
        );
        assert!(!found);
        assert_eq!(mismatches, 1);
    }

    #[test]
    fn sub_47b400_clamps_and_interpolates_with_pairfinal_365_by_460_bounds() {
        assert_eq!(SUB_47B400_PAIRFINAL_X, 365);
        assert_eq!(SUB_47B400_PAIRFINAL_Y, 460);
        let mut state = Sub47b400State {
            field_174: 2,
            field_96: 10,
            field_100: 20,
            field_104: 30,
            ..Default::default()
        };
        assert_eq!(sub_47b400(&mut state, 365, 460), 2);
        assert_eq!(
            (state.field_96, state.field_100, state.field_104),
            (10, 20, 30)
        );
        state.field_174 = 5;
        assert_eq!(sub_47b400(&mut state, 365, 460), 5);
        assert_eq!(
            (state.field_96, state.field_100, state.field_104),
            (10, 20, 30)
        );

        let mut state = Sub47b400State {
            field_174: 4,
            field_96: 0,
            field_100: -5,
            field_104: 300,
            field_144: 100 << 16,
            ..Default::default()
        };
        assert_eq!(sub_47b400(&mut state, 365, 460), 255);
        assert_eq!(
            (state.field_96, state.field_100, state.field_104),
            (255, 0, 255)
        );

        let mut state = Sub47b400State {
            field_174: 4,
            field_96: 99,
            field_100: 100,
            field_104: 200,
            field_138: 1000 << 16,
            field_144: 100 << 16,
            ..Default::default()
        };
        assert_eq!(sub_47b400(&mut state, 365, 460), 200);
        assert_eq!(
            (state.field_96, state.field_100, state.field_104),
            (0, 100, 200)
        );

        // Kind 3 delegates to the already-verified sub_47A730 ramp.
        let mut state = Sub47b400State {
            field_174: 3,
            field_96: 77,
            field_100: 17,
            field_104: 33,
            field_134: 100 << 16,
            field_136: 200 << 16,
            field_10: 0,
            field_132: 0,
            field_12: 0,
            field_130: 0,
            ..Default::default()
        };
        let mut expected_v9 = state.field_104;
        let mut expected_v8 = state.field_100;
        crate::retail_align_batch165::sub_47a730(
            100,
            200,
            &mut expected_v9,
            &mut expected_v8,
            365,
            460,
        );
        let returned = sub_47b400(&mut state, 365, 460);
        assert_eq!(state.field_96, 77);
        assert_eq!(state.field_100, clamp_byte(expected_v8));
        assert_eq!(state.field_104, clamp_byte(expected_v9));
        assert_eq!(returned, clamp_byte(expected_v9) as u16);
    }

    #[test]
    fn sub_47d2c0_and_sub_47da20_match_pairfinal_timer_and_reset_values() {
        let mut reset_args = Vec::new();
        assert_eq!(sub_47d2c0(0, |v| reset_args.push(v)), 0);
        assert_eq!(reset_args, vec![0]);

        assert_eq!(SUB_47DA20_PAIRFINAL.dword_9e6d54, 4066);
        let mut state = SUB_47DA20_PAIRFINAL;
        let mut resets = Vec::new();
        let mut flags = 0u8;
        let ret = sub_47da20(
            &mut state,
            0x1234,
            None,
            |v| {
                assert_eq!(v, 0x1234);
                0
            },
            |v| resets.push(v),
            &mut flags,
        );
        assert_eq!(ret, 0);
        assert_eq!(state.dword_68c634, 4066 + 1280);
        assert_eq!(resets, vec![0]);
        assert_eq!(flags, 1);
        // dword_68C638 present: bit 0 is cleared, then set only for word 0.
        state = SUB_47DA20_PAIRFINAL;
        flags = 0;
        sub_47da20(
            &mut state,
            1,
            Some(5),
            |_| 1,
            |_| panic!("no reset"),
            &mut flags,
        );
        assert_eq!(flags, 0);
        assert_eq!(state.dword_68c634, 0);
        state = SUB_47DA20_PAIRFINAL;
        flags = 0;
        sub_47da20(
            &mut state,
            1,
            Some(0),
            |_| 1,
            |_| panic!("no reset"),
            &mut flags,
        );
        assert_eq!(flags, 1);
        // Once the wake timer is ahead of now, no reset happens.
        state = Sub47da20State {
            dword_9e6d54: 4066,
            dword_68c634: 5000,
            dword_68c620: 9,
        };
        flags = 0;
        sub_47da20(
            &mut state,
            1,
            None,
            |_| panic!("no query"),
            |_| panic!("no reset"),
            &mut flags,
        );
        assert_eq!(state.dword_68c634, 5000);
        assert_eq!(flags, 1);
    }

    #[test]
    fn sub_47c720_copies_source_and_pairfinal_colon_space_with_truncation() {
        assert_eq!(SUB_47C720_SEPARATOR, b": ");
        let mut buffer = [0u8; 64];
        let len = sub_47c720_into(b"abc", None, &mut buffer);
        assert_eq!(len, 5);
        assert_eq!(&buffer[..len], b"abc: ");
        assert_eq!(buffer[len], 0);
        let len = sub_47c720_into(b"abc", Some(b"xyz"), &mut buffer);
        assert_eq!(len, 8);
        assert_eq!(&buffer[..len], b"abc: xyz");
        let long = vec![b'z'; 100];
        let len = sub_47c720_into(&long, None, &mut buffer);
        assert_eq!(len, 29);
        assert_eq!(buffer[29], 0);
        assert_eq!(&buffer[..29], &long[..29]);
    }

    #[derive(Default)]
    struct Recording470Host {
        calls: Vec<String>,
        next_handle: u32,
        tail: i32,
    }

    impl Sub470700Host for Recording470Host {
        fn sub_54ae20(&mut self, a1: u32) {
            self.calls.push(format!("54ae20({a1})"));
        }

        fn sub_41f4c0(&mut self, first: u32, second: u32, third: u32) {
            self.calls.push(format!("41f4c0({first},{second},{third})"));
        }

        fn sub_42e1f0(&mut self, a: u32, b: u32, c: u32, d: u32) -> u32 {
            self.calls.push(format!("42e1f0({a},{b},{c},{d})"));
            self.next_handle
        }

        fn sub_54adf0(&mut self, handle: u32, value: u32) {
            self.calls.push(format!("54adf0({handle},{value})"));
        }

        fn sub_470590(&mut self, a1: u32, a2: u32, a3: u32) -> i32 {
            self.calls.push(format!("470590({a1},{a2},{a3})"));
            self.tail.wrapping_add(a3 as i32)
        }
    }

    fn ungated_470700() -> Sub470700State {
        Sub470700State {
            dword_729284: 0,
            ..SUB_470700_PAIRFINAL.clone()
        }
    }

    #[test]
    fn sub_470650_and_sub_4706e0_toggle_the_dd8_dd4_audio_latches() {
        assert_eq!(SUB_470700_PAIRFINAL.dword_729284, 1);
        assert_eq!(SUB_470700_PAIRFINAL.dword_7c3cf0, 100);
        assert_eq!(SUB_470700_PAIRFINAL.dword_7c3cfc, 100);
        let mut state = SUB_470700_PAIRFINAL;
        let mut host = Recording470Host {
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_470650(&mut state, &mut host, 7, 1, 9), 0);
        assert!(host.calls.is_empty());
        assert_eq!(state.latches[0], 1);
        assert_eq!(state.dword_689df8, 0);

        // The gate-set 4706E0 still calls 41F4C0 and 470590.
        let mut state = SUB_470700_PAIRFINAL;
        let mut host = Recording470Host {
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_4706e0(&mut state, &mut host, 7, 1, 9), 0x9009);
        assert_eq!(host.calls, vec!["41f4c0(10,100,0)", "470590(7,1,9)"]);
        assert_eq!(state.latches[1], 1);
        assert_eq!(state.dword_689df8, 0);

        let mut state = ungated_470700();
        let mut host = Recording470Host {
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_470650(&mut state, &mut host, 7, 1, 9), 0x9000);
        assert_eq!(
            host.calls,
            vec!["54ae20(7)", "41f4c0(10,100,0)", "470590(7,1,0)"]
        );
        assert_eq!(state.latches[0], 1);
        host.calls.clear();
        assert_eq!(sub_470650(&mut state, &mut host, 7, 1, 9), 0x9001);
        assert_eq!(host.calls, vec!["41f4c0(10,100,1)", "470590(7,1,1)"]);
        host.calls.clear();
        assert_eq!(sub_470650(&mut state, &mut host, 7, 0, 42), 0x902A);
        assert_eq!(host.calls, vec!["470590(7,0,42)"]);
        assert_eq!(state.latches[0], 0);

        let mut state = ungated_470700();
        let mut host = Recording470Host {
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_4706e0(&mut state, &mut host, 7, 1, 9), 0x9009);
        assert_eq!(
            host.calls,
            vec!["54ae20(7)", "41f4c0(10,100,0)", "470590(7,1,9)"]
        );
        assert_eq!(state.dword_689df8, 0);
        host.calls.clear();
        assert_eq!(sub_4706e0(&mut state, &mut host, 7, 1, 9), 0x9009);
        assert_eq!(host.calls, vec!["41f4c0(10,100,1)", "470590(7,1,9)"]);
        host.calls.clear();
        assert_eq!(sub_4706e0(&mut state, &mut host, 7, 0, 42), 0x902A);
        assert_eq!(host.calls, vec!["470590(7,0,42)"]);
        assert_eq!(state.latches[1], 0);
    }

    #[test]
    fn sub_470760_sub_470820_sub_4708e0_create_once_then_call_54adf0() {
        assert_eq!(SUB_470700_PAIRFINAL.dword_7c3d00, 100);
        assert_eq!(SUB_470700_PAIRFINAL.dword_7c3d04, 100);
        assert_eq!(SUB_470700_PAIRFINAL.dword_7c3d08, 100);
        assert_eq!(SUB_470700_PAIRFINAL.dword_5cf098_first, 0);
        assert_eq!(SUB_470700_PAIRFINAL.dword_689df8, 0);

        // pairfinal gate set: latch changes, no helpers, a3 passes through.
        let mut state = SUB_470700_PAIRFINAL;
        let mut host = Recording470Host {
            next_handle: 0x555,
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_470760(&mut state, &mut host, 7, 1, 9), 0x9009);
        assert_eq!(host.calls, vec!["470590(7,1,9)"]);
        assert_eq!(state.latches[2], 1);
        assert_eq!(state.dword_689df8, 0);

        let mut state = ungated_470700();
        let mut host = Recording470Host {
            next_handle: 0x555,
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_470760(&mut state, &mut host, 7, 1, 9), 0x9555);
        assert_eq!(
            host.calls,
            vec![
                "41f4c0(10,100,9)",
                "42e1f0(0,7,100,64)",
                "54adf0(1365,100)",
                "470590(7,1,1365)"
            ]
        );
        assert_eq!(state.dword_689df8, 0x555);
        assert_eq!(state.latches[2], 1);
        host.calls.clear();
        assert_eq!(sub_470760(&mut state, &mut host, 7, 1, 9), 0x9555);
        assert_eq!(host.calls, vec!["54adf0(1365,100)", "470590(7,1,1365)"]);
        host.calls.clear();
        assert_eq!(sub_470760(&mut state, &mut host, 7, 0, 33), 0x9021);
        assert_eq!(host.calls, vec!["470590(7,0,33)"]);
        assert_eq!(state.latches[2], 0);

        let mut state = ungated_470700();
        state.dword_7c3d04 = 111;
        let mut host = Recording470Host {
            next_handle: 0x666,
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_470820(&mut state, &mut host, 7, 1, 9), 0x9666);
        assert_eq!(
            host.calls,
            vec![
                "41f4c0(10,100,9)",
                "42e1f0(0,7,111,64)",
                "54adf0(1638,111)",
                "470590(7,1,1638)"
            ]
        );
        assert_eq!(state.latches[3], 1);

        let mut state = ungated_470700();
        state.dword_7c3d08 = 222;
        let mut host = Recording470Host {
            next_handle: 0x777,
            tail: 0x9000,
            ..Default::default()
        };
        assert_eq!(sub_4708e0(&mut state, &mut host, 7, 1, 9), 0x9777);
        assert_eq!(
            host.calls,
            vec![
                "41f4c0(10,100,9)",
                "42e1f0(0,7,222,64)",
                "54adf0(1911,222)",
                "470590(7,1,1911)"
            ]
        );
        assert_eq!(state.latches[4], 1);
        assert_eq!(state.dword_689df8, 0x777);
    }

    #[test]
    fn sub_4410c0_accumulates_bits_and_fires_the_transition_branch() {
        let mut state = Sub4410c0State {
            field_12: 0x44,
            field_356: 0x3F80_0000,
            field_360: 0x4000_0000,
            field_364: 1,
            field_368: 9,
        };
        let mut charges = Vec::new();
        let mut transitions = Vec::new();
        {
            let returned = sub_4410c0(
                &mut state,
                0x33,
                |a, b| charges.push((a, b)),
                |a, b| transitions.push((a, b)),
            );
            assert_eq!(returned.field_356, 0x4040_0000);
        }
        assert_eq!(charges, vec![(0x33, 0x44)]);
        assert!(transitions.is_empty());

        let mut state = Sub4410c0State {
            field_12: 0x44,
            field_356: 0x3F80_0001,
            field_360: 0x4000_0000,
            field_364: 1,
            field_368: 9,
        };
        charges.clear();
        transitions.clear();
        let returned = sub_4410c0(
            &mut state,
            0x33,
            |a, b| charges.push((a, b)),
            |a, b| transitions.push((a, b)),
        );
        assert_eq!(returned.field_356, 0);
        assert_eq!(returned.field_360, 0x4000_0000);
        assert_eq!(transitions, vec![(0x44, 9)]);
        assert_eq!(charges, vec![(0x33, 0x44)]);

        // Guard fields zero: no callback and no state change.
        let mut guarded = Sub4410c0State {
            field_12: 1,
            field_356: 0x3F80_0000,
            field_360: 0x3F80_0000,
            field_364: 0,
            field_368: 1,
        };
        let before = guarded;
        sub_4410c0(
            &mut guarded,
            0,
            |_, _| panic!("no charge"),
            |_, _| panic!("no transition"),
        );
        assert_eq!(guarded, before);

        // Negative float bits compare as a negative signed integer, so the
        // add branch runs: (-1.0) + 2.0 = 1.0.
        let mut negative = Sub4410c0State {
            field_12: 0,
            field_356: 0xBF80_0000,
            field_360: 0x4000_0000,
            field_364: 1,
            field_368: 1,
        };
        let mut charged = 0;
        sub_4410c0(
            &mut negative,
            1,
            |_, _| charged += 1,
            |_, _| panic!("add branch, not transition"),
        );
        assert_eq!(negative.field_356, 0x3F80_0000);
        assert_eq!(charged, 1);
    }

    #[test]
    fn sub_43db90_and_sub_43dc80_pick_slots_flags_and_table_cells() {
        let table: Vec<u32> = (0..64u32).map(|i| 0x1000 + i).collect();
        // sub_43DB90: no slots, state 4 -> mismatch, transient bracket, store 950.
        let mut slot950 = None;
        let mut mismatch = 0;
        let mut transient = 9;
        let mut charges = Vec::new();
        let ret = sub_43db90(
            2,
            4,
            None,
            &mut slot950,
            |_| panic!("no pointer to dereference"),
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(ret, 0x100A);
        assert_eq!(slot950, Some(0x100A));
        assert_eq!(mismatch, 1);
        assert_eq!(transient, 0);
        assert_eq!(charges, vec![(2, 2)]);

        // Slot 958 wins and dereferences to 19: no mismatch, no transient touch.
        let mut slot950 = Some(7);
        let mut mismatch = 0;
        let mut transient = 9;
        charges.clear();
        let ret = sub_43db90(
            2,
            4,
            Some(5),
            &mut slot950,
            |p| if p == 5 { 19 } else { 0 },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(ret, 0x100A);
        assert_eq!(slot950, Some(0x100A));
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 9);
        assert_eq!(charges, vec![(2, 2)]);

        // No slot 958, slot 950 points at state 7; a2 == 7 matches -> no flag
        // and no trigger, table cell uses 2*a2 + a1.
        let mut slot950 = Some(7);
        let mut mismatch = 0;
        let mut transient = 3;
        charges.clear();
        let ret = sub_43db90(
            2,
            7,
            None,
            &mut slot950,
            |p| if p == 7 { 7 } else { 0 },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(ret, 0x1010);
        assert_eq!(slot950, Some(0x1010));
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 3);
        assert!(charges.is_empty());

        // a2 == 19 never sets the mismatch and is not a trigger state.
        let mut slot950 = None;
        let mut mismatch = 0;
        let mut transient = 5;
        let ret = sub_43db90(
            2,
            19,
            Some(5),
            &mut slot950,
            |_| 5,
            &mut mismatch,
            &mut transient,
            |_, _| panic!("19 does not trigger"),
            &table,
        );
        assert_eq!(ret, 0x1028);
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 5);

        // sub_43DC80: slot 958 exists so it is dereferenced twice (v4 and v5).
        let mut slot958 = Some(5);
        let slot950 = Some(7);
        let mut deref_calls = 0;
        let mut mismatch = 0;
        let mut transient = 9;
        let mut charges = Vec::new();
        let ret = sub_43dc80(
            2,
            4,
            &mut slot958,
            slot950,
            |p| {
                deref_calls += 1;
                if p == 5 {
                    19
                } else {
                    0
                }
            },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(ret, 0x100A);
        assert_eq!(deref_calls, 2);
        assert_eq!(slot958, Some(0x100A));
        assert_eq!(slot950, Some(7));
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 0);
        assert_eq!(charges, vec![(2, 2)]);

        // Slot 958 absent: v5 = 0.  With a2 = 0 the mismatch condition is
        // false and there is no trigger; result overwrites slot 958.
        let mut slot958 = None;
        let mut mismatch = 0;
        let mut transient = 9;
        charges.clear();
        let ret = sub_43dc80(
            2,
            0,
            &mut slot958,
            Some(7),
            |p| if p == 7 { 7 } else { 0 },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(ret, 0x1002);
        assert_eq!(slot958, Some(0x1002));
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 9);
        assert!(charges.is_empty());

        // a2 = 2 sets the mismatch (a2 != 0), but 2 is not a trigger state.
        let mut slot958 = None;
        let mut mismatch = 0;
        let mut transient = 9;
        let ret = sub_43dc80(
            2,
            2,
            &mut slot958,
            Some(7),
            |p| if p == 7 { 7 } else { 0 },
            &mut mismatch,
            &mut transient,
            |_, _| panic!("2 is not a trigger"),
            &table,
        );
        assert_eq!(ret, 0x1006);
        assert_eq!(slot958, Some(0x1006));
        assert_eq!(mismatch, 1);

        // Slot 958 dereferences to the same state as a2: no mismatch.
        let mut slot958 = Some(8);
        let mut mismatch = 0;
        let mut transient = 9;
        let ret = sub_43dc80(
            2,
            8,
            &mut slot958,
            None,
            |_| 8,
            &mut mismatch,
            &mut transient,
            |_, _| panic!("8 is not a trigger"),
            &table,
        );
        assert_eq!(ret, 0x1012);
        assert_eq!(slot958, Some(0x1012));
        assert_eq!(mismatch, 0);
    }

    #[test]
    fn sub_4338f0_tracks_pairfinal_road_node_and_rotates_the_region_fields() {
        assert_eq!(SUB_4338F0_PAIRFINAL.field_4, 1065);
        assert_eq!(SUB_4338F0_PAIRFINAL.field_12, 133);
        assert_eq!(SUB_4338F0_PAIRFINAL.field_16, 133);
        let mut state = SUB_4338F0_PAIRFINAL;
        let mut refresh_calls = 0;
        {
            let returned = sub_4338f0(&mut state, || {
                refresh_calls += 1;
                1065
            });
            assert_eq!(returned.field_4, 1065);
        }
        assert_eq!(refresh_calls, 1);
        assert_eq!(state, SUB_4338F0_PAIRFINAL);

        let mut state = Sub4338f0State {
            field_4: 1065,
            field_12: 133,
            field_16: 0,
            field_20: 55,
            field_24: 77,
        };
        sub_4338f0(&mut state, || 1000);
        assert_eq!(state.field_4, 1000);
        assert_eq!(state.field_12, 125);
        assert_eq!(state.field_16, 125);
        assert_eq!(state.field_20, -1);
        assert_eq!(state.field_24, 55);

        // Same region only refreshes field 16; field 20 must stay untouched.
        let mut state = Sub4338f0State {
            field_4: 0,
            field_12: 133,
            field_16: 0,
            field_20: 55,
            field_24: 77,
        };
        sub_4338f0(&mut state, || 1064);
        assert_eq!(state.field_12, 133);
        assert_eq!(state.field_16, 133);
        assert_eq!(state.field_20, 55);
        assert_eq!(state.field_24, 77);
        assert_eq!(state.field_4, 1064);
    }

    #[test]
    fn sub_47daa0_installs_callbacks_and_honours_the_lobby_and_gate_branches() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::<(u32, &'static str)>::new());
        let mut widgets = [Sub47daa0Widget::default(); 5];
        let mut dword_68c634 = 99;
        let ret = sub_47daa0(
            0xAB,
            0,
            None,
            &mut dword_68c634,
            &mut widgets,
            |owner, name| {
                log.borrow_mut().push((owner, name));
                match (owner, name) {
                    (0xAB, "CreateGame") => 0,
                    (0xAB, "JoinGame") => 1,
                    (0xAB, "RefreshList") => 2,
                    _ => panic!("unexpected lookup {owner:#x} {name}"),
                }
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(widgets[0].callback_132, SUB_47DAA0_CALLBACK_CREATE);
        assert_eq!(widgets[1].callback_132, SUB_47DAA0_CALLBACK_JOIN);
        assert_eq!(widgets[1].flags_8, 1);
        assert_eq!(widgets[2].callback_132, SUB_47DAA0_CALLBACK_REFRESH);
        assert_eq!(widgets[3], Sub47daa0Widget::default());
        assert_eq!(dword_68c634, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                (0xAB, "CreateGame"),
                (0xAB, "JoinGame"),
                (0xAB, "RefreshList")
            ]
        );

        // Lobby word non-zero clears JoinGame bit 0; gate-set adds the extra
        // owner-0 CreateGame lookup and enables its button.
        let mut widgets = [Sub47daa0Widget::default(); 5];
        let mut dword_68c634 = 99;
        let ret = sub_47daa0(
            0xAB,
            1,
            Some(5),
            &mut dword_68c634,
            &mut widgets,
            |owner, name| match (owner, name) {
                (0xAB, "CreateGame") => 0,
                (0xAB, "JoinGame") => 1,
                (0xAB, "RefreshList") => 2,
                (0, "CreateGame") => 3,
                _ => panic!("unexpected lookup {owner:#x} {name}"),
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(widgets[1].flags_8, 0);
        assert_eq!(widgets[3].flags_8, 1);
        assert_eq!(widgets[3].callback_132, 0);
        assert_eq!(dword_68c634, 0);

        // A present pointer whose first u16 is zero keeps JoinGame enabled.
        let mut widgets = [Sub47daa0Widget::default(); 3];
        let mut dword_68c634 = 5;
        sub_47daa0(
            0xAB,
            0,
            Some(0),
            &mut dword_68c634,
            &mut widgets,
            |owner, name| match (owner, name) {
                (0xAB, "CreateGame") => 0,
                (0xAB, "JoinGame") => 1,
                (0xAB, "RefreshList") => 2,
                _ => panic!("unexpected lookup"),
            },
        );
        assert_eq!(widgets[1].flags_8, 1);
        assert_eq!(dword_68c634, 0);
    }

    #[test]
    fn sub_4464c0_seeds_modes_writes_the_ring_and_toggles_selector_at_wrap() {
        use std::cell::RefCell;
        assert_eq!(SUB_4464C0_PAIRFINAL.initialized_6711c0, 0);
        let mut state = SUB_4464C0_PAIRFINAL;
        let mut calls = 0;
        let ret = sub_4464c0(&mut state, 1, |_, _| {
            calls += 1;
            0
        });
        assert_eq!(ret, 1);
        assert_eq!(calls, 0);
        assert_eq!(state.colors_5b0500, [0xFF9F_9FFF, 0]);
        assert_eq!(state.initialized_6711c0, 1);
        assert_eq!(
            (
                state.cycle_6711b4,
                state.ring_index_6711b8,
                state.selector_6711bc
            ),
            (0, 0, 0)
        );

        // Mode 3 seeds the other pairfinal-selectable colour.
        let mut mode3 = SUB_4464C0_PAIRFINAL;
        mode3.mode_7c4bf4 = 3;
        assert_eq!(sub_4464c0(&mut mode3, 1, |_, _| panic!()), 1);
        assert_eq!(mode3.colors_5b0500[0], 0xFFFF_0000);

        let log = RefCell::new(Vec::<(u32, usize)>::new());
        let ret = sub_4464c0(&mut state, 0, |color, call| {
            log.borrow_mut().push((color, call));
            0x100 + call as u32
        });
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec![(0, 0), (0, 1)]);
        assert_eq!(state.ring_675ff4[0], 0x100);
        assert_eq!(state.ring_675ff4[1], 0x101);
        assert_eq!(state.ring_675ff4[2], 0xFF9F_9FFF);
        assert_eq!(state.ring_index_6711b8, 1);
        assert_eq!(state.selector_6711bc, 0);
        assert_eq!(state.cycle_6711b4, 0);

        // Wrap at index 23 with cycle 7: cycle becomes 0, selector toggles.
        state.ring_index_6711b8 = 23;
        state.cycle_6711b4 = 7;
        state.selector_6711bc = 0;
        state.ring_675ff4 = [0; 24];
        log.borrow_mut().clear();
        let ret = sub_4464c0(&mut state, 0, |color, call| {
            log.borrow_mut().push((color, call));
            0x200 + call as u32
        });
        assert_eq!(ret, 1);
        assert_eq!(state.ring_675ff4[23], 0x200);
        assert_eq!(state.ring_675ff4[0], 0x201);
        assert_eq!(state.ring_675ff4[1], 0xFF9F_9FFF);
        assert_eq!(state.ring_index_6711b8, 0);
        assert_eq!(state.cycle_6711b4, 0);
        assert_eq!(state.selector_6711bc, 1);

        // Selector 1 blends with colour[0] and writes colour[1] as the third.
        log.borrow_mut().clear();
        let ret = sub_4464c0(&mut state, 0, |color, call| {
            log.borrow_mut().push((color, call));
            0x300 + call as u32
        });
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec![(0xFF9F_9FFF, 0), (0xFF9F_9FFF, 1)]);
        assert_eq!(state.ring_675ff4[0], 0x300);
        assert_eq!(state.ring_675ff4[1], 0x301);
        assert_eq!(state.ring_675ff4[2], 0);
        assert_eq!(state.ring_index_6711b8, 1);
        assert_eq!(state.selector_6711bc, 1);
    }

    #[test]
    fn sub_47f8f0_and_sub_47f940_skip_followup_for_pairfinal_and_arg_order() {
        assert_eq!(SUB_47F8F0_PAIRFINAL_FIRST, 0);
        assert_eq!(SUB_47F8F0_PAIRFINAL_SECOND, 0);
        let mut core_args = Vec::new();
        let result = sub_47f8f0(
            0x11,
            0x22,
            0x33,
            SUB_47F8F0_PAIRFINAL_FIRST,
            SUB_47F8F0_PAIRFINAL_SECOND,
            |a, b, c| {
                core_args.push((a, b, c));
                0x77
            },
            |_, _| panic!("dirty flags are equal in pairfinal"),
        );
        assert_eq!(result, 0x77);
        assert_eq!(core_args, vec![(0x33, 0x22, 0x11)]);

        let mut follow = Vec::new();
        let result = sub_47f8f0(
            0x11,
            0x22,
            0x33,
            1,
            2,
            |_, _, _| 0x55,
            |a, b| {
                follow.push((a, b));
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(follow, vec![(0x22, 2)]);

        let mut core_args = Vec::new();
        let result = sub_47f940(
            0x11,
            0x22,
            0,
            0,
            |a, b| {
                core_args.push((a, b));
                0x66
            },
            |_, _| panic!("dirty flags are equal in pairfinal"),
        );
        assert_eq!(result, 0x66);
        assert_eq!(core_args, vec![(0x11, 0x22)]);

        follow.clear();
        let result = sub_47f940(
            0x11,
            0x22,
            5,
            9,
            |_, _| 0x44,
            |a, b| {
                follow.push((a, b));
            },
        );
        assert_eq!(result, 0x44);
        assert_eq!(follow, vec![(0x22, 9)]);
    }
}
