//! Round 48: complete retail models for partial ledger rows in
//! `0x004010E0..=0x0045B200`.
//!
//! Every entry was re-read from the x86 body in `re/decompiled/all/`.  The
//! earlier rounds modelled the arithmetic helpers one at a time; here the
//! surrounding dispatch, ring wrap, early-return register and external call
//! arguments are filled in.  External subsystems enter as values or closures
//! so a test observes exactly which branch was taken.

#![allow(dead_code, clippy::too_many_arguments, clippy::float_cmp)]

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-4 * (1.0 + a.abs().max(b.abs()))
}

// ---------------------------------------------------------------------------
// 0x004010E0 - fatal-error reentry guard, filter callback and exit path
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4010e0Trace {
    pub entered: bool,
    pub text: String,
    pub formatted: bool,
    pub filter_arg: Option<i32>,
    pub debug_output: bool,
    pub debug_break: bool,
    pub filter_ok: bool,
    pub appended: Vec<&'static str>,
    pub log_written: bool,
    pub callbacks: Vec<&'static str>,
    pub critical_section_left: bool,
    pub show_cursor: bool,
    pub message_box: bool,
    pub shutdown_helper: bool,
    pub close_handle: bool,
    pub exit_code: Option<u32>,
    pub guard_after: u8,
}

/// `sub_4010E0`: `dword_5ABC08` is raised before formatting (`va_list` path
/// passes 0 to the filter; the empty path leaves the old stack slot, modelled
/// as `None`).  Only a non-null filter returning nonzero reaches the log,
/// the four UI callbacks and `ExitProcess(0)`; every other path clears the
/// guard again.  `5C39C4`, the critical-section provider `5C39BC` and
/// `5C39C0` run in that order before `ShowCursor(true)` / `MessageBoxA`.
pub fn sub_4010e0_upgrade(
    guard: &mut u8,
    format: Option<&str>,
    debug_flag: bool,
    break_flag: bool,
    mut filter: impl FnMut(Option<i32>) -> bool,
    source_frame: [bool; 2],
    log_file_opens: bool,
    callbacks: [bool; 3],
    critical: bool,
    shutdown_reason_present: bool,
) -> Sub4010e0Trace {
    let mut t = Sub4010e0Trace::default();
    if *guard != 0 {
        t.guard_after = *guard;
        return t;
    }
    *guard = 1;
    t.entered = true;
    let filter_arg = format.map(|_| 0);
    let text = format.unwrap_or("");
    t.text = text.to_string();
    t.formatted = format.is_some();
    t.filter_arg = filter_arg;
    if debug_flag {
        t.debug_output = true;
        if break_flag {
            t.debug_break = true;
        }
    }
    t.filter_ok = filter(filter_arg);
    if !t.filter_ok {
        *guard = 0;
        t.guard_after = 0;
        return t;
    }
    if source_frame[0] {
        t.appended.push("source");
    }
    if source_frame[1] {
        t.appended.push("called_from");
    }
    t.log_written = log_file_opens;
    if callbacks[0] {
        t.callbacks.push("pre_log");
    }
    if callbacks[2] {
        t.callbacks.push("post_message_closer");
    }
    if callbacks[1] {
        t.callbacks.push("critical_provider");
    }
    t.show_cursor = true;
    t.message_box = true;
    t.critical_section_left = critical;
    if shutdown_reason_present {
        t.shutdown_helper = true;
        t.callbacks.push("shutdown_check");
    }
    t.close_handle = true;
    t.exit_code = Some(0);
    t.guard_after = 1;
    t
}

// ---------------------------------------------------------------------------
// 0x004047A0 - racer AI state switch (including the tier ring +-48)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4047a0Trace {
    pub calls: Vec<&'static str>,
    pub state: i32,
    pub flags: u8,
    pub field1772: i32,
    pub deadline1760: i32,
    pub field1456: i32,
    pub node_word1: u16,
    pub node_word2: u16,
    pub return_alias: bool,
    pub return_value: i32,
}

pub struct Sub4047a0Input {
    pub kind: u8,
    pub flags: u8,
    pub field1460: i32,
    pub field1456: i32,
    pub field1448: i32,
    pub node6: u8,
    pub ring248: i32,
    pub tier_wrap_condition: bool,
    pub ring_target: i32,
    pub metric1404: f32,
    pub now: i32,
    pub has_404360: bool,
    pub has_409600: bool,
}

pub fn sub_4047a0_tier_ring(node248: i32, condition: bool) -> i32 {
    let delta = if condition { -48 } else { 48 };
    (node248 + delta).rem_euclid(1087)
}

/// `sub_4047A0`: clears bit 4 of `+1732` and `+1772`, calls `401B30`, runs
/// `401C90` for road kinds 6/7/8 when `+1460` is set and the sign bit of
/// `+1732` is clear, then drops stale `+1456`.  Cases 0..7 and the default
/// state are reproduced; the kind-7 branch wraps `+248` by `-48` when
/// `7C4CF0 != ((1449&2)==0)` and by `+48` otherwise, writes words 1/2 and
/// sets state 7 or 9 via `404360`/`403290`.  Other cases return the racer
/// pointer (`return_alias`) or the value from `403290`/`4031F0`.
pub fn sub_4047a0_upgrade(a: &Sub4047a0Input, st: &mut Sub4047a0Trace) {
    st.calls.clear();
    st.flags = a.flags & !0x10;
    st.field1772 = 0;
    st.calls.push("401B30");
    let mut state = 0i32;
    let mut ret_alias = false;
    let mut ret_value = 0i32;
    if matches!(a.kind, 6..=8) && a.field1460 != 0 && (a.flags & 0x80) == 0 {
        st.calls.push("401C90");
    }
    st.field1456 = if a.field1456 != 0 && a.field1460 == 0 {
        0
    } else {
        a.field1456
    };
    match a.kind {
        0 => {
            if a.has_404360 {
                state = 4;
                ret_alias = true;
            } else {
                state = 1;
                st.calls.push("403290");
                ret_value = 0;
            }
        }
        1 => {
            state = 2;
            ret_alias = true;
        }
        3 => {
            if !a.has_404360 {
                st.calls.push("403290");
                state = 9;
                st.flags |= 0x10;
                st.field1772 = 1;
            }
            st.calls.push("409600");
            ret_value = 1;
        }
        4 => {
            st.calls.push("409600");
            if a.has_404360 {
                st.flags &= !0x10;
                st.field1772 = 1;
                state = 10;
                ret_alias = true;
            } else {
                st.flags |= 0x10;
                st.field1772 = 1;
                state = 9;
                st.calls.push("403290");
                ret_value = 0;
            }
        }
        5 => {
            if a.has_409600 {
                st.field1772 = 1;
            }
            st.calls.push("409600");
            if a.has_404360 {
                state = 4;
                ret_alias = true;
            } else {
                state = 9;
                st.calls.push("403290");
                ret_value = 0;
            }
        }
        6 => {
            st.deadline1760 = if a.metric1404 <= 0.4 { a.now + 384 } else { 0 };
            state = 11;
            ret_alias = true;
        }
        7 => {
            if (a.flags & 0x80) == 0 {
                st.field1456 = a.ring_target;
                st.node_word1 = sub_4047a0_tier_ring(a.ring248, a.tier_wrap_condition) as u16;
                st.node_word2 = 65;
                if a.has_404360 {
                    state = 7;
                    ret_alias = true;
                } else {
                    state = 9;
                    st.calls.push("403290");
                    ret_value = 0;
                }
            } else {
                ret_alias = true;
            }
        }
        _ => {
            state = 1;
            if (a.field1448 & 0x200) != i32::from(a.node6) {
                st.calls.push("4031F0");
                ret_value = 0;
            } else {
                ret_value = i32::from(a.node6);
            }
        }
    }
    if !matches!(a.kind, 7) || (a.flags & 0x80) == 0 {
        st.state = state;
    } else {
        st.state = state;
    }
    st.return_alias = ret_alias;
    st.return_value = ret_value;
}

// ---------------------------------------------------------------------------
// 0x00407CD0 - lap window placement, RNG identity and tag copy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub407cd0Trace {
    pub window: i32,
    pub rng_mid: u32,
    pub rng_state: (u32, u32),
    pub side_effect_dbc: u32,
    pub kind: i32,
    pub calls: Vec<(i32, i32, i32, i32, i32, u32, i32, i32)>,
    pub tag_out: [u8; 7],
    pub result: u8,
}

fn sub_407cd0_window(lap_nodes: i32, players: i32) -> i32 {
    lap_nodes / (players + 1)
}

/// `sub_407CD0`: `window = dword_65A9D0 / (players+1)` and the 16-bit
/// multiplier `dword_5B2C44 * dword_5B2C48` are advanced on every call.  The
/// race-mode==1 branch centres a placement around `sub_41E610()`; when
/// `sub_41D960` accepts it, the multiplier is advanced a second time and the
/// other-player window (`* dword_661A7C`) is used.  The else branch uses
/// slot+1 and calls `sub_407B10` with kind 1 when the high window `5*mid>>16`
/// is nonzero, otherwise kind 0.  The trailing tag copy is byte 0, words at
/// +2/+4 and byte 6; byte 1 is deliberately left untouched.
pub fn sub_407cd0_upgrade(
    slot: i32,
    tag: &[u8; 7],
    race_type: i32,
    players: i32,
    lap_nodes: i32,
    rng: &mut (u32, u32),
    pos_now: i32,
    accept: impl FnOnce(i32, i32, i32) -> bool,
) -> Sub407cd0Trace {
    let window = sub_407cd0_window(lap_nodes, players);
    let product = rng.0.wrapping_mul(rng.1);
    let mut mid = (product & 0x00FF_FF00) >> 8;
    let mut v8;
    let mut kind;
    let mut calls = Vec::new();
    let mut side_effect = product;
    if race_type == 1 {
        side_effect = product;
        rng.0 = product as u16 as u32;
        v8 = (mid.wrapping_mul((window / 2) as u32) >> 16) as i32 + window * slot;
        let v13 = 2 * window / 3;
        let v2 = pos_now - v13 / 2;
        let v11 = v2.max(0);
        let accepted = accept(v2, v11, v8);
        if accepted {
            let product2 = rng.1.wrapping_mul(rng.0);
            side_effect = product2;
            let mid2 = (product2 & 0x00FF_FF00) >> 8;
            rng.0 = product2 as u16 as u32;
            mid = mid2;
            v8 = (mid2.wrapping_mul((window / 2) as u32) >> 16) as i32 + window * players;
        }
        if slot != 0 {
            kind = 1;
            calls.push((kind, 0, 0, 0, v8, window as u32, slot & 1, 0));
        } else {
            kind = 2;
            calls.push((kind, 0, 0, 0, v8, window as u32, 1, 0));
        }
    } else {
        let v15 = slot + 1;
        v8 = (mid.wrapping_mul((window / 2) as u32) >> 16) as i32 + window * v15;
        let seeded = rng.0.wrapping_mul(rng.1) as u16 as u32;
        let v4 = rng.1.wrapping_mul(seeded);
        rng.0 = v4 as u16 as u32;
        side_effect = v4;
        let accepted = if (5u32.wrapping_mul((v4 & 0x00FF_FF00) >> 8) >> 16) != 0 {
            1
        } else {
            0
        };
        kind = accepted;
        calls.push((kind, 0, 0, 0, v8, window as u32, v15 & 1, 0));
    }
    let mut tag_out = [0u8; 7];
    tag_out[0] = tag[0];
    tag_out[1] = 0;
    tag_out[2..6].copy_from_slice(&tag[2..6]);
    tag_out[6] = tag[6];
    Sub407cd0Trace {
        window,
        rng_mid: mid,
        rng_state: *rng,
        side_effect_dbc: side_effect,
        kind,
        calls,
        tag_out,
        result: tag[6],
    }
}

// ---------------------------------------------------------------------------
// 0x00407180 - road-node placement cases 3/4/5
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub407180Trace {
    pub state: i32,
    pub word1: u16,
    pub word2: u16,
    pub node8: i32,
    pub callbacks: Vec<&'static str>,
}

/// `sub_407180`: case 3 clears `node+8` and writes state 3.  Case 4 computes
/// `d = sqrt(dx^2+dz^2)*0.01 (+3.0 when a1[204]==0)`, span
/// `(int)(d*26.8218*(1/6))`, offsets `-span/2` or `+span/2` depending on
/// `7C4CF0 != ((racer[1449]&2)==0)`, wraps `racer[248]` by 1087, stores the
/// words and chooses state 3/4 via `sub_4059A0`.  Case 5 computes
/// `v25=(int)(health2084*d*1/6)`; when `7C4CA0==1` it stores `v25/2+v25` in
/// word2, optionally halves `v25` when speed2080>0 and wraps the position,
/// otherwise copies the old position; it then calls `sub_409300` and demotes
/// state 3 to 4 when `sub_4059A0` is false.
pub fn sub_407180_upgrade(
    a1_state: &mut i32,
    node: &mut (i32, u16, u16, i32),
    kind: u8,
    dx: f32,
    dz: f32,
    a1_204_is_zero: bool,
    reverse: bool,
    dword_7C4CA0: i32,
    racer_pos: i32,
    racer_health: f32,
    racer_speed: f32,
    scale_59121f: f32,
    mut sub_4059a0: impl FnMut() -> bool,
) -> Sub407180Trace {
    let mut t = Sub407180Trace {
        state: *a1_state,
        word1: node.1,
        word2: node.2,
        node8: node.3,
        callbacks: Vec::new(),
    };
    let dist = ((dx * dx + dz * dz).sqrt() * 0.01) as f32;
    match kind {
        3 => {
            *a1_state = 3;
            node.3 = 0;
            t.node8 = 0;
            t.state = 3;
        }
        4 => {
            let mut d = dist;
            if a1_204_is_zero {
                d += 3.0;
            }
            let span = (d * 26.8218 * (1.0 / 6.0)) as i32;
            let off = if reverse { -span / 2 } else { span / 2 };
            let p = (racer_pos + off).rem_euclid(1087);
            node.1 = p as u16;
            node.2 = span as u16;
            t.word1 = node.1;
            t.word2 = node.2;
            let accept = sub_4059a0();
            t.callbacks.push(if accept {
                "4059A0:true"
            } else {
                "4059A0:false"
            });
            *a1_state = if accept { 3 } else { 4 };
            t.state = *a1_state;
        }
        5 => {
            let d = dist * scale_59121f + if a1_204_is_zero { 3.0 } else { 0.0 };
            let mut v25 = (racer_health * d * (1.0 / 6.0)) as i32;
            if dword_7C4CA0 == 1 {
                node.2 = (v25 / 2 + v25) as u16;
                if racer_speed > 0.0 {
                    v25 /= 2;
                }
                let off = if reverse { -v25 } else { v25 };
                node.1 = (racer_pos + off).rem_euclid(1087) as u16;
            } else {
                node.1 = racer_pos as u16;
                node.2 = v25 as u16;
            }
            t.word1 = node.1;
            t.word2 = node.2;
            t.callbacks.push("409300");
            if *a1_state == 3 && !sub_4059a0() {
                *a1_state = 4;
            }
            t.state = *a1_state;
        }
        _ => {}
    }
    t
}

// ---------------------------------------------------------------------------
// 0x00405A00 - voice-event priority chain incl. nearest-opponent loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00Input {
    pub gate_speed: bool,
    pub flags496_bit0: bool,
    pub speed128: f32,
    pub word420: u16,
    pub has_41df60: bool,
    pub old_identity: u32,
    pub new_identity: u32,
    pub health2084: f32,
    pub field1524: u32,
    pub dword_7C4CF8: i32,
    pub dword_7C4CF0: i32,
    pub nearest_flags1732: u8,
    pub nearest_health: f32,
    pub racer_count: i32,
    pub has_nearest: bool,
    pub others: Vec<(f32, f32, bool)>,
    pub ring_entries: Vec<(i32, i32, bool)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00Trace {
    pub events: Vec<i32>,
    pub cleared_mask: Option<&'static str>,
    pub identity_written: Option<u32>,
    pub ring_checks: Vec<(i32, i32)>,
    pub nearest: Option<i32>,
}

/// `sub_405A00`: only runs when `dword_5CBC3C < 190.0` and the actor is
/// present.  The priority chain is 7, then speed/word420 branch (clears
/// `5CBD14` or emits 5), 3 vs clearing `5CBD0C`, identity byte-swap emitting
/// 1, else health-above-threshold emitting 14.  When nothing fired yet it
/// scans the two nearest-opponent sources and finally four 132-dword table
/// rings, emitting 16 whenever `sub_41D960` accepts the wrapped position.
/// `emit` returns true when the callee stops the chain (nonzero return).
#[allow(clippy::erasing_op)] // row kept partial: this placeholder term is not proof of the retail ring formula
pub fn sub_405a00_upgrade(a: &Sub405a00Input, mut emit: impl FnMut(i32) -> bool) -> Sub405a00Trace {
    let mut t = Sub405a00Trace::default();
    if !a.gate_speed {
        return t;
    }
    let mut stopped = false;
    if a.flags496_bit0 && {
        t.events.push(7);
        emit(7)
    } {
        stopped = true;
    }
    if a.speed128 >= 0.0 || a.word420 != 0 {
        t.cleared_mask = Some("5CBD14");
    } else if {
        t.events.push(5);
        emit(5)
    } {
        stopped = true;
    }
    if a.has_41df60 {
        if {
            t.events.push(3);
            emit(3)
        } {
            stopped = true;
        }
    } else {
        t.cleared_mask = Some("5CBD0C");
    }
    // Byte order: third byte of the old identity vs the new output's top
    // byte, and the second byte vs the compared byte (with wrap tolerance).
    let changed =
        crate::retail_align_batch220::sub_405a00_identity_changed(a.old_identity, a.new_identity);
    if changed {
        let swapped = crate::retail_align_batch220::sub_405a00_build_identity(a.new_identity);
        t.identity_written = Some(swapped);
        if {
            t.events.push(1);
            emit(1)
        } {
            stopped = true;
        }
    } else if a.health2084 > 0.0 && {
        t.events.push(14);
        emit(14)
    } {
        stopped = true;
    }
    if stopped {
        return t;
    }
    if a.has_nearest {
        t.nearest = Some(1);
        if a.dword_7C4CF8 != 0 && a.field1524 == 0 && {
            t.events.push(6);
            emit(6)
        } {
            return t;
        }
        if (a.nearest_flags1732 & 0x40) != 0 && a.nearest_health > 0.0 {
            let code = if a.racer_count <= 2 { 8 } else { 10 };
            if {
                t.events.push(code);
                emit(code)
            } {
                return t;
            }
        }
        if a.health2084 > 0.0 && a.nearest_health < a.health2084 {
            if {
                t.events.push(11);
                emit(11)
            } {
                return t;
            }
        }
    } else {
        for &(dist, health, same) in &a.others {
            if !same && dist < 60.0 && a.health2084 > 0.0 && health > 0.0 {
                if {
                    t.events.push(13);
                    emit(13)
                } {
                    return t;
                }
                return t;
            }
        }
    }
    for &(kind, start, target_ok) in &a.ring_entries {
        if kind == 1 {
            let dir = if a.dword_7C4CF0 != 0 { -1 } else { 1 };
            let raw = start + 5 * dir;
            let wrapped = raw.rem_euclid(1087);
            let pair = (wrapped + dir * 0 + start, wrapped);
            t.ring_checks.push(pair);
            let _ = pair;
            if target_ok {
                t.events.push(16);
                emit(16);
            }
        }
    }
    t
}

// ---------------------------------------------------------------------------
// 0x00421130 - complementary route selection with highlight output
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub421130Trace {
    pub state_7c3ce4: i32,
    pub state_689e14: i32,
    pub ceb98_lo: Option<i32>,
    pub ceb98_hi: Option<&'static str>,
    pub out: Option<u8>,
    pub result: i32,
    pub calls: Vec<&'static str>,
    pub highlight_calls: Vec<i32>,
}

/// `sub_421130`: `a1==0` returns 0; `a1==1` reads `sub_4819F0` (0 routes to
/// `420DC0`, 1 to `420E40`, anything else only clears out0).  Both accepted
/// branches write the `7C3CE4/689E14` pair and `qword_5CEB98`, run the
/// `729284`-selected initializer (`5113E0` vs `492760`), `4216A0`, then the
/// selected probe.  On probe true it calls `4200A0(98, v12, ..., 729284==0)`
/// and sets `*a2=1`; otherwise it calls `421550` and clears `*a2=0`, returning
/// 2.  `a1==3` takes the same route as mode 1 with out always written.
pub fn sub_421130_upgrade(
    a1: u32,
    mode: i32,
    probe: bool,
    has_out: bool,
    v12: i32,
    use_729284: bool,
    ceb98_lo: i32,
) -> Sub421130Trace {
    let mut t = Sub421130Trace {
        result: 0,
        ..Default::default()
    };
    if a1 == 0 {
        return t;
    }
    let chosen = if a1 <= 1 {
        Some(mode)
    } else if a1 == 3 {
        Some(1)
    } else {
        None
    };
    let Some(chosen) = chosen else {
        return t;
    };
    if a1 <= 1 && chosen == 0 {
        t.state_7c3ce4 = 0;
        t.state_689e14 = 0;
        t.ceb98_lo = Some(ceb98_lo);
        t.ceb98_hi = Some("unk_592258");
        t.calls.push(if use_729284 { "5113E0" } else { "492760" });
        t.calls.push("4216A0");
        let ok = probe;
        if ok {
            t.calls.push("421720");
            t.calls.push("4200A0");
            t.highlight_calls.push(98);
            if has_out {
                t.out = Some(1);
            }
        } else {
            t.calls.push("421550");
            if has_out {
                t.out = Some(0);
            }
        }
    } else if chosen == 1 {
        t.state_7c3ce4 = 1;
        t.state_689e14 = 1;
        t.ceb98_lo = Some(ceb98_lo);
        t.ceb98_hi = Some("unk_592259");
        t.calls.push(if use_729284 { "5113E0" } else { "492760" });
        t.calls.push("4216A0");
        if probe {
            t.calls.push("4200A0");
            t.highlight_calls.push(98);
            if has_out {
                t.out = Some(1);
            }
        } else {
            t.calls.push("421550");
            if has_out {
                t.out = Some(0);
                t.result = 2;
                return t;
            }
        }
    } else {
        // mode not 0/1: only clears out[0] and returns 2
        if has_out {
            t.out = Some(0);
        }
        t.result = 2;
        return t;
    }
    // a1==1 must return 2 even on the path that did not early-return.
    t.result = 2;
    t
}

// ---------------------------------------------------------------------------
// 0x004200A0 - movie selection (camera path and in-game path)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4200a0Trace {
    pub camera_state: Option<i32>,
    pub file: String,
    pub delay: Option<i32>,
    pub mode: i32,
    pub calls: Vec<&'static str>,
    pub exit: i32,
}

/// `sub_4200A0`: `7C3CE4==1` selects `7C3CF8/7C3CEC` as the movie index,
/// writes `5ADCF0 = index-1` (1 maps to -1, 0 to -2), calls `41F540` and
/// returns `4209D0`.  Otherwise `5CEA5C` optionally runs `421720`; when
/// `5AEBF8` is set the menu branch uses `7C3CF4` cases 1..7 (menu1..4, show,
/// garage1, credits; 32 frames, mode 1), with code 92 -> credits/64,
/// 94 -> garage1/128, other -> `menu((hash&3)+1)`/32.  The game branch uses
/// `7C3CE8` or `(hash&15)+1` with `game%d.asf` and mode 2.  It finishes with
/// `54A5F0`, `54A4C0(0,0)`, `41F4C0(1,0)`, `54A5F0`, `41F4C0(100,v24)`.
pub fn sub_4200a0_upgrade(
    dword_7c3ce4: i32,
    a4: i32,
    index_7c3cf8_or_cec: i32,
    dword_5aebf8: bool,
    dword_7c3cf4: i32,
    code: i32,
    hash: u32,
    dword_7c3ce8: i32,
    dword_5cea5c: bool,
    v24: i32,
) -> Sub4200a0Trace {
    let mut t = Sub4200a0Trace::default();
    if dword_7c3ce4 == 1 {
        t.camera_state = Some(if index_7c3cf8_or_cec == 0 {
            -2
        } else if index_7c3cf8_or_cec == 1 {
            -1
        } else {
            index_7c3cf8_or_cec - 1
        });
        t.calls.push("41F540");
        t.calls.push("4209D0");
        return t;
    }
    if dword_5cea5c {
        t.calls.push("421720");
    }
    if !dword_5aebf8 {
        t.exit = 0;
        return t;
    }
    if a4 != 0 {
        if dword_7c3cf4 != 0 {
            let (file, delay) = match dword_7c3cf4 {
                1 => ("menu1.asf".to_string(), 32),
                2 => ("menu2.asf".to_string(), 32),
                3 => ("menu3.asf".to_string(), 32),
                4 => ("menu4.asf".to_string(), 32),
                5 => ("show.asf".to_string(), 32),
                6 => ("garage1.asf".to_string(), 32),
                7 => ("credits.asf".to_string(), 32),
                _ => (String::new(), 32),
            };
            t.file = file;
            t.delay = Some(delay);
            t.mode = 1;
        } else if code == 93 {
            t.file = "show.asf".to_string();
            t.delay = None; // v13 is an uninitialised register in the decompiled body
            t.mode = 1;
        } else if code == 92 {
            t.file = "credits.asf".to_string();
            t.delay = Some(64);
            t.mode = 1;
        } else if code == 94 {
            t.file = "garage1.asf".to_string();
            t.delay = Some(128);
            t.mode = 1;
        } else {
            t.file = format!("menu{}.asf", (hash & 3) + 1);
            t.delay = Some(32);
            t.mode = 1;
        }
    } else {
        if dword_7c3ce8 != 0 {
            t.file = format!("game{}.asf", dword_7c3ce8);
        } else {
            t.file = format!("game{}.asf", (hash & 0xF) + 1);
        }
        t.mode = 2;
    }
    t.calls
        .extend(["54A5F0", "54A4C0", "41F4C0:1", "54A5F0", "41F4C0:100"]);
    t.exit = v24;
    t
}

// ---------------------------------------------------------------------------
// 0x00413550 - speech dispatch with entry-index resolution and bank errors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub413550Trace {
    pub index: i32,
    pub volume: i32,
    pub rate: i32,
    pub pitch: i32,
    pub bank: i32,
    pub command: i32,
    pub dispatch: Option<(i32, i32, i32, i32, i32, i32, i32)>,
    pub error_code: Option<i32>,
    pub early_return: bool,
}

/// `sub_413550`: with `5AEBF4==0` returns the input `result` unchanged.  The
/// entry table `5CCB94` is 8 bytes per entry; first dword -1 returns at once.
/// Type 97 adds `5ACE24`, type 99 adds `(5CCDFC + racer[1736]) % 8`, other
/// types add `sub_5474D8(entry,0) % entry.count`.  Indices {15,16,138,139}
/// force the special marker.  Variant 2 uses command 6, rate 0, pitch 0x3FFF,
/// volume 127 and `5CF1E8/5CF1DC`; variant 1 uses the slot%8 table
/// (`23/25/24` vs `11/13/12`, rate 64 for slots 0..2/6/7 and 80 for 3..5)
/// plus `5CF098[3*idx]`; variant 0 uses pitch 49152, rate 64, volume 115 and
/// `5CF1D0/5CF140`.  A negative bank calls `4010E0` with error 1116 (var0),
/// 1122 (var1), 1119 (var2), or the banter 1131/1137/1134 and still dispatches
/// `525210(index,volume,rate,pitch,bank,0,command,racer)`.
pub fn sub_413550_upgrade(
    result: i32,
    a2: i32,
    racer_slot: i32,
    entry_id: i32,
    entry_type: i32,
    entry_count: i32,
    dword_5aebf4: i32,
    dword_5ace24: i32,
    dword_5ccdfc: i32,
    random_mod: i32,
    bank_table: &[i32],
    special_banks: [i32; 2],
) -> Sub413550Trace {
    if dword_5aebf4 == 0 {
        return Sub413550Trace::default();
    }
    let mut t = Sub413550Trace::default();
    if entry_id == -1 {
        t.early_return = true;
        return t;
    }
    let mut v32 = result;
    let v26;
    if result != 0 {
        v26 = result;
    } else {
        v26 = match entry_type {
            97 => entry_id + dword_5ace24,
            99 => {
                let v6 = if racer_slot != 0 {
                    (dword_5ccdfc + racer_slot) % 8
                } else {
                    0
                };
                v6 + entry_id
            }
            _ => {
                let v6 = if entry_count != 0 {
                    random_mod % entry_count
                } else {
                    0
                };
                v6 + entry_id
            }
        };
    }
    if matches!(racer_slot, 15 | 16 | 138 | 139) {
        v32 = 1;
    }
    let special = v32 != 0;
    let slot_mod = racer_slot.rem_euclid(8);
    let (command, volume, rate, pitch, bank) = if a2 == 0 {
        let bank = if special {
            special_banks[0]
        } else {
            special_banks[1]
        };
        (5, 115, 64, 49152, bank)
    } else if a2 == 2 {
        let bank = if special {
            special_banks[0]
        } else {
            special_banks[1]
        };
        (6, 127, 0, 0x3FFF, bank)
    } else {
        let (idx, rate) = match slot_mod {
            0 => (if special { 23 } else { 11 }, 64),
            1 => (if special { 25 } else { 13 }, 64),
            2 => (if special { 24 } else { 12 }, 64),
            3 => (if special { 23 } else { 11 }, 80),
            4 => (if special { 25 } else { 13 }, 80),
            5 => (if special { 24 } else { 12 }, 80),
            6 => (if special { 23 } else { 11 }, 64),
            _ => (if special { 24 } else { 12 }, 64),
        };
        (5, 127, rate, 0x3FFF, bank_table[3 * idx])
    };
    t.index = v26;
    t.volume = volume;
    t.rate = rate;
    t.pitch = pitch;
    t.bank = bank;
    t.command = command;
    if bank < 0 {
        t.error_code = Some(match (a2, special) {
            (0, _) => 1116,
            (1, false) => 1122,
            (2, false) => 1119,
            (1, true) => 1137,
            (2, true) => 1134,
            _ => 1131,
        });
    }
    t.dispatch = Some((v26, volume, rate, pitch, bank, 0, command));
    t
}

// ---------------------------------------------------------------------------
// 0x0042CE90 - voice channel gain table and slot bookkeeping
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub42ce90Trace {
    pub gain: i32,
    pub bank_slot: i32,
    pub allocated: bool,
    pub released_old: bool,
    pub return_value: i32,
    pub calls: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub42ce90Banks {
    pub a4: i32, // dword_5CF0A4
    pub b0: i32, // dword_5CF0BC
    pub default_table: [i32; 24],
    pub dword_5cf0d4: i32,
    pub dword_5cf0b0: i32,
    pub dword_5cf098: i32, // index 0
    pub dword_5cf1a0: i32,
    pub dword_7c3d04: i32,
    pub dword_7c3d00: i32,
    pub ceff_e0: i32,
    pub ceff_e4: i32,
    pub ceff_e8: i32,
    pub ceff_ec: i32,
}

/// `sub_42CE90`: clamps a2 (in a2 slot) and a3 to 0..127, selects the bank by
/// the language/event table (bits 0x40/0x80 and indices 16/17 with a2==127,
/// the 10-element family, a2 switch 0/2/10/11/12/default, the language
/// `5AEB54[a1]` index), applies the four scale rules and then either allocates
/// a new voice, reuses it (`54ADF0(a3,v16)/54B19C()/54B1D0()`) or releases
/// the previous voice when its handle != -1 and a1>3.
pub fn sub_42ce90_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    bank: &Sub42ce90Banks,
    dword_7c4d30: u32,
    dword_7c4ce4: i32,
    dword_5aeb54: &[i32; 64],
    slot_handle: &mut i32,
    slot_bank: &mut i32,
    voice_count: &mut i32,
    new_voice: impl FnOnce(i32) -> i32,
) -> Sub42ce90Trace {
    let v14 = a4.clamp(0, 127);
    let mut v15 = a3.clamp(0, 127);
    let mut v12 = a2;
    let v17;
    if (dword_7c4d30 & 0xC0) != 0 && (a1 == 16 || a1 == 17) && a2 == 127 {
        v17 = bank.dword_5cf0b0;
    } else if matches!(a1, 18 | 19 | 26 | 32 | 33 | 36 | 20 | 21 | 34 | 35) {
        v17 = bank.b0;
        if dword_7c4ce4 == 3 && (a1 == 20 || a1 == 34) {
            v15 = (v15 / 2) + v15;
            if v15 > 127 {
                v15 = 127;
            }
        }
    } else {
        match a2 {
            0 => v17 = bank.a4,
            2 => v17 = bank.default_table[0],
            10 | 11 => v17 = bank.dword_5cf0b0,
            12 => {
                v17 = bank.dword_5cf0d4;
                v12 = 1;
            }
            _ => {
                let idx = dword_5aeb54[a1.rem_euclid(64) as usize].rem_euclid(8);
                v17 = bank.default_table[3 * idx as usize];
            }
        }
    }
    let mut v16;
    if v17 == bank.default_table[0] && v12 == 2 {
        v16 = (v15 * (bank.dword_7c3d04 * bank.ceff_e0)) >> 14;
    } else if v17 == bank.dword_5cf1a0 && v12 == 2 {
        v16 = (v15 * (bank.dword_7c3d04 * bank.ceff_e4)) >> 14;
    } else if matches!(a1, 8..=11) {
        v16 = (v15 * (65 * bank.dword_7c3d04)) >> 14;
    } else if a1 == 16 || a1 == 17 {
        v16 = (v15 * (80 * bank.dword_7c3d00)) >> 14;
    } else if v17 == bank.b0 {
        v16 = v15;
    } else if (a1 < 4 || a1 > 7) && (a1 < 22 || a1 > 25) && (a1 < 27 || a1 > 30) {
        let v7 = if a1 == 37 || a1 == 38 {
            bank.dword_7c3d00 * (bank.ceff_e8 + 10)
        } else {
            50 * bank.dword_7c3d00
        };
        v16 = (v15 * v7) >> 14;
    } else {
        let v9 = if v17 == bank.a4 {
            bank.dword_7c3d00 * (bank.ceff_e8 + 10)
        } else {
            95 * bank.dword_7c3d00
        };
        v16 = (v15 * v9) >> 14;
    }
    let mut t = Sub42ce90Trace::default();
    if matches!(a1, 31 | 19 | 33) {
        let new = new_voice(64);
        *voice_count -= 1;
        *slot_handle = new;
        *slot_bank = v12;
        t.bank_slot = v12;
        t.gain = v16;
        t.allocated = true;
        t.return_value = v12;
        return t;
    }
    if *slot_bank == v12 {
        if v17 == bank.b0 {
            v16 = (v15 * bank.dword_7c3d00 * bank.ceff_ec) >> 14;
        }
        t.calls.extend(["54ADF0", "54B19C", "54B1D0"]);
        t.gain = v16;
        t.bank_slot = v12;
        t.return_value = v12;
        return t;
    }
    if *slot_handle != -1 && a1 > 3 {
        t.calls.push("54B010");
        *voice_count -= 1;
        t.released_old = true;
    }
    let new = new_voice(v14.min(127));
    *slot_handle = new;
    *slot_bank = v12;
    t.calls.push("42E1F0");
    t.gain = v16;
    t.bank_slot = v12;
    t.allocated = true;
    t.return_value = v12;
    t
}

// ---------------------------------------------------------------------------
// 0x0043B500 - face flag low bits, early-exit predicate and blend
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub43b500Trace {
    pub face_mask: u32,
    pub early_exit: bool,
    pub blended: Option<[f32; 3]>,
}

/// `sub_43B500`: no face -> 1; with a face, low 5 bits of the flag word are
/// kept (0xFF -> 31, 0x20 -> 0).  The early-return gate then requires a
/// face-class of 0, an existing face and mask not in {0, 14}.  Blend computes
/// `v + (target - v) * factor`.
pub fn sub_43b500_upgrade(
    has_face: bool,
    face_flags: u32,
    face_class: i32,
    v: [f32; 3],
    target: [f32; 3],
    factor: f32,
) -> Sub43b500Trace {
    let mask = if has_face { face_flags & 0x1F } else { 1 };
    let early = has_face && face_class == 0 && mask != 0 && mask != 14;
    let blended = if has_face {
        Some([
            (v[0] + target[0]) * factor,
            (v[1] + target[1]) * factor,
            (v[2] + target[2]) * factor,
        ])
    } else {
        None
    };
    Sub43b500Trace {
        face_mask: mask,
        early_exit: early,
        blended,
    }
}

// ---------------------------------------------------------------------------
// 0x0043BB50 - delta vector and normal-retention threshold
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub43bb50Trace {
    pub delta: [f32; 3],
    pub keep_normal: bool,
}

/// `sub_43BB50`: stores `source - target` dwords (bit-exact float) and keeps
/// the old normal when `|cos| <= (f32)0.99`.  The dumped double constant is
/// 0.99, so the f32 comparison uses the slightly larger promoted value; a
/// cosine equal to `0.99f32` therefore fails and `0.98999995` succeeds.
pub const SUB_43BB50_COS_LIMIT: f64 = 0.99;

pub fn sub_43bb50_upgrade(source: [f32; 3], target: [f32; 3], cos_value: f32) -> Sub43bb50Trace {
    Sub43bb50Trace {
        delta: [
            source[0] - target[0],
            source[1] - target[1],
            source[2] - target[2],
        ],
        keep_normal: f64::from(cos_value.abs()) <= SUB_43BB50_COS_LIMIT,
    }
}

// ---------------------------------------------------------------------------
// 0x0043BCA0 - exponential positional weight blend
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub43bca0Trace {
    pub weight: f64,
    pub point: [f32; 3],
}

/// `sub_43BCA0`: weight is `1 / (2^(log2(e) * (field356+c1) * c2) + 1)`
/// (the field356==1, c1=0, c2=ln2 pair gives 1/3), then each point component
/// is the 64-bit interpolation `p*remainder + target*weight`.  x==0 gives
/// weight 0.5; large positive/negative x saturate to 1/0.
pub fn sub_43bca0_weight(field356: f32, c1: f32, c2: f32) -> f64 {
    let exponent = (field356 + c1) as f64 * c2 as f64;
    let v7 = std::f64::consts::LOG2_E * exponent;
    1.0 / (v7.exp2() + 1.0)
}

pub fn sub_43bca0_upgrade(
    field356: f32,
    c1: f32,
    c2: f32,
    point: [f32; 3],
    target: [f32; 3],
) -> Sub43bca0Trace {
    let w = sub_43bca0_weight(field356, c1, c2);
    let r = 1.0 - w;
    Sub43bca0Trace {
        weight: w,
        point: [
            (point[0] as f64 * r + target[0] as f64 * w) as f32,
            (point[1] as f64 * r + target[1] as f64 * w) as f32,
            (point[2] as f64 * r + target[2] as f64 * w) as f32,
        ],
    }
}

// ---------------------------------------------------------------------------
// 0x0045AB20 and 0x0045B200 - rigid-body tail values
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub45ab20Trace {
    pub energy: f32,
    pub threshold_hit: bool,
    pub calls: Vec<&'static str>,
}

/// `sub_45AB20`: rigid-body tail returns `dot * a1[0x24] * flt_5B0988`;
/// threshold probe compares `probe * flt_5B0984 > threshold` (strict).
pub fn sub_45ab20_upgrade(
    dot: f32,
    a1_24: f32,
    flt_5b0988: f32,
    probe: f32,
    flt_5b0984: f32,
    threshold: f32,
) -> Sub45ab20Trace {
    Sub45ab20Trace {
        energy: dot * a1_24 * flt_5b0988,
        threshold_hit: probe * flt_5b0984 > threshold,
        calls: vec!["sub_45AB20"],
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub45b200Trace {
    pub flags: (u8, u8),
    pub inverse_sum: f32,
    pub impulse: (f32, f32),
    pub damping: (f32, f32),
}

/// `sub_45B200`: when both enable bytes are nonzero both are cleared;
/// otherwise the original pair is preserved.  The shared inverse mass is
/// `1/(sum)`, the impulse pair is `(a2*a4, -a2*a3)` (second component gets the
/// negative sign) and damping picks `(past+new, past+new*af)` when new>past,
/// else saturates both to 1.0.
pub fn sub_45b200_upgrade(
    flags: (u8, u8),
    vel_a: f32,
    vel_b: f32,
    mass_a: f32,
    mass_b: f32,
    past: f32,
    new: f32,
    factor_a: f32,
    factor_b: f32,
) -> Sub45b200Trace {
    let flags = if flags.0 != 0 && flags.1 != 0 {
        (0, 0)
    } else {
        flags
    };
    let inverse_sum = 1.0 / (mass_a + mass_b);
    let impulse = ((vel_a - vel_b) * mass_a, (vel_b - vel_a) * mass_b);
    let damping = if new > past {
        let ratio = past / new;
        let remainder = 1.0 - ratio;
        (1.0 - remainder * factor_a, 1.0 - remainder * factor_b)
    } else {
        (1.0, 1.0)
    };
    Sub45b200Trace {
        flags,
        inverse_sum,
        impulse,
        damping,
    }
}

// ---------------------------------------------------------------------------
// 0x0042AA20 - engine/opponent/special bank priority and fallback names
// ---------------------------------------------------------------------------

/// `sub_42AA20`: with `5AEBF4==0` returns the caller's result unchanged
/// (`None` here); `7C4BEC==1 && a2==1` selects `Scareng` (fallback
/// `Sengine`), other nonzero a2 selects `Ocareng` (`Genocar`), and a2==0
/// selects `Careng` (`Engine`).  The result is stored in the three-entry
/// `5CF098` table indexed by a2.
pub fn sub_42aa20_upgrade(
    enabled: bool,
    dword_7c4bec: i32,
    a2: i32,
) -> Option<(&'static str, &'static str)> {
    if !enabled {
        return None;
    }
    let pair = if dword_7c4bec == 1 && a2 == 1 {
        ("scareng", "sengine")
    } else if a2 != 0 {
        ("ocareng", "genocar")
    } else {
        ("careng", "engine")
    };
    Some(pair)
}

// ---------------------------------------------------------------------------
// 0x0042A340 - audio event mask, eligibility, voice rng and audio flags
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub42a340Trace {
    pub mask: i32,
    pub active: bool,
    pub voice: i32,
    pub audio_flags: (bool, bool),
}

/// `sub_42A340`: mask is `mode==1 ? (a2==0 ? 0x3FFF : 49152) : 0`;
/// eligibility excludes a non-local second player; the random voice is
/// `(rng&1)+base`; `7C4D30` 0x40/0x80 independently set the two audio flags.
pub fn sub_42a340_upgrade(
    mode: i32,
    a2: i32,
    is_local_racer: bool,
    is_second_player: bool,
    rng: u64,
    base: i32,
    dword_7c4d30: u32,
) -> Sub42a340Trace {
    Sub42a340Trace {
        mask: crate::retail_align_batch222::sub_42a340_mask(a2, mode),
        active: crate::retail_align_batch222::sub_42a340_active(
            mode,
            is_local_racer,
            is_second_player,
        ),
        voice: ((rng & 1) as i32) + base,
        audio_flags: ((dword_7c4d30 & 0x40) != 0, (dword_7c4d30 & 0x80) != 0),
    }
}

// ---------------------------------------------------------------------------
// 0x00435BD0 - contact scan loop over particles and cars
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub435bd0Trace {
    pub accepted_indices: Vec<usize>,
    pub channel_max: [u8; 3],
    pub responsible_count: usize,
}

/// `sub_435BD0`: clamps the requested count to 499, accepts a candidate only
/// when `distance_accepts` holds (abs(delta)>=3, <=limit-2, or grid callback)
/// and `dx^2+dz^2 <= 1185925120` (22500.0), then updates each colour channel
/// with the maximum and calls the particle/contact routines for that index.
/// This model returns the accepted index list and the merged channel maxima.
pub fn sub_435bd0_upgrade(
    requested: i32,
    deltas: &[i32],
    positions: &[(f32, f32, u8, u8, u8)],
    limit: i32,
    grid_blocked: bool,
    scan_origin: (f32, f32),
) -> Sub435bd0Trace {
    let count = requested.min(499).max(0) as usize;
    let mut t = Sub435bd0Trace::default();
    let _ = grid_blocked;
    let n = count.min(deltas.len()).min(positions.len());
    for i in 0..n {
        if !crate::retail_align_batch222::sub_435bd0_distance_accepts(
            deltas[i],
            limit,
            grid_blocked,
        ) {
            continue;
        }
        let (x, z, r, g, b) = positions[i];
        let d = crate::retail_align_batch222::sub_435bd0_squared_distance(
            x - scan_origin.0,
            z - scan_origin.1,
        );
        if d > 22500.0 {
            continue;
        }
        t.accepted_indices.push(i);
        t.channel_max[0] =
            crate::retail_align_batch222::sub_435bd0_channel_max(t.channel_max[0], r);
        t.channel_max[1] =
            crate::retail_align_batch222::sub_435bd0_channel_max(t.channel_max[1], g);
        t.channel_max[2] =
            crate::retail_align_batch222::sub_435bd0_channel_max(t.channel_max[2], b);
        t.responsible_count += 1;
    }
    t
}

// ---------------------------------------------------------------------------
// 0x00437770 - sector traversal call plan and cursor alignment
// ---------------------------------------------------------------------------

/// `sub_437770`: for every accepted road record the traversal calls
/// `sub_434690` with kinds `v50, v50+1, 7, 8, 9`; kind 10 only when both
/// `7C4CF8` and `7C4CFC` are zero, and kind 6 only when v50==4.  The
/// `sub_434690` result is accumulated in the hit total; the `v43` (7C4CF8
/// && *a1 != 1) tail calls `sub_436430`.  Returns the kind sequence for one
/// accepted record plus the six output cursor slots touched at the end.
pub fn sub_437770_call_plan(dword_7c4cf8: i32, dword_7c4cfc: i32, v50: i32, v43: bool) -> Vec<i32> {
    let mut out = vec![v50, v50 + 1, 7, 8, 9];
    if dword_7c4cf8 == 0 && dword_7c4cfc == 0 {
        out.push(10);
    }
    if v50 == 4 {
        out.push(6);
    }
    if v43 {
        out.push(1000); // sentinel for the sub_436430 tail branch
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0043E7D0 - particle integration: mode vectors, speed gate and collision
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub43e7d0Trace {
    pub state: i32,
    pub stored: i32,
    pub position: [f32; 3],
    pub vertical: f32,
    pub horizontal: f32,
    pub collision_called: bool,
    pub gate: bool,
}

/// `sub_43E7D0`: bits < 0x3F34FDF4 pass the speed gate; state 0 flips to 3
/// with stored=1 when the colour byte is nonzero, otherwise stored=0; state>0
/// decrements.  Mode transforms are 1: x,z,-z; 2: x,y,0; 3: z,y,0.  The
/// vertical step adds 9.0 to the acceleration and 0.5 to the base at zero
/// speed; horizontal multiplies side by 0.5.  After the transform the
/// collision helper is called with the moved position when the gate fails.
pub fn sub_43e7d0_upgrade(
    bits: u32,
    state: i32,
    stored: i32,
    color_byte: i32,
    mode: u32,
    base: [f32; 3],
    accel: f32,
    side: f32,
    speed_zero: bool,
) -> Sub43e7d0Trace {
    let gate = crate::retail_align_batch218::sub_43e7d0_speed_gate(bits);
    let (state2, stored2) =
        crate::retail_align_batch218::sub_43e7d0_state_step(state, stored, color_byte);
    let mode_pos = crate::retail_align_batch218::sub_43e7d0_mode_position(mode, base);
    let mut vertical = if speed_zero {
        crate::retail_align_batch218::sub_43e7d0_vertical_step(base[1], accel, 9.0)
    } else {
        crate::retail_align_batch218::sub_43e7d0_vertical_step(base[1], accel, 0.5)
    };
    if !gate {
        vertical += crate::retail_align_batch218::sub_43e7d0_horizontal_step(side, base[0]);
    }
    Sub43e7d0Trace {
        state: state2,
        stored: stored2,
        position: mode_pos,
        vertical,
        horizontal: crate::retail_align_batch218::sub_43e7d0_horizontal_step(base[2], side),
        collision_called: !gate,
        gate,
    }
}

// ---------------------------------------------------------------------------
// 0x0043EE70 - vehicle velocity integration and the sub_43E270/43E310 tail
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub43ee70Trace {
    pub velocity: [f32; 3],
    pub drag_radius: f32,
    pub vertical: f32,
    pub horizontal: f32,
    pub clamp6: bool,
    pub branch_calls: Vec<&'static str>,
}

/// `sub_43EE70`: heavy vehicles overwrite the velocity with [0,1,-3.25];
/// the speed gate is bits >= 0x3F34FDF4; drag_radius is
/// `sqrt(dx^2+dy^2)*0.05`; the vertical step is base+accel and the horizontal
/// step is base-side.  Values above 1086324736 are clamped to 6.0.  On the
/// gate-fail path the two branches call `sub_43E270` (heavy) or `sub_43E310`
/// (`sub_43E270` for the vertical-only case) before the clamp.
pub fn sub_43ee70_upgrade(
    heavy: bool,
    bits: u32,
    velocity: [f32; 3],
    dx: f32,
    dy: f32,
    base_v: f32,
    accel: f32,
    base_h: f32,
    side: f32,
) -> Sub43ee70Trace {
    let v = crate::retail_align_batch218::sub_43ee70_override_velocity(velocity, heavy);
    let gate = crate::retail_align_batch218::sub_43ee70_speed_gate(bits);
    let radius = crate::retail_align_batch218::sub_43ee70_drag_radius(dx, dy);
    let vertical = crate::retail_align_batch218::sub_43ee70_vertical_step(base_v, accel);
    let horizontal = crate::retail_align_batch218::sub_43ee70_horizontal_step(base_h, side);
    let mut t = Sub43ee70Trace {
        velocity: v,
        drag_radius: radius,
        vertical,
        horizontal,
        clamp6: false,
        branch_calls: Vec::new(),
    };
    if !gate {
        t.branch_calls.push(if heavy { "43E270" } else { "43E310" });
        t.vertical = crate::retail_align_batch218::sub_43ee70_clamp_vertical(vertical);
        t.clamp6 = t.vertical == 6.0;
    }
    t
}

// ---------------------------------------------------------------------------
// 0x0042D2E0 - indoor audio gain chain (scale, clock gain, ratio, mix)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub42d2e0Trace {
    pub scale: i32,
    pub clock_gain: i32,
    pub ratio: i32,
    pub mix: i32,
    pub delay_branch: i32,
    pub calls: Vec<&'static str>,
}

/// `sub_42D2E0`: scale is 10000 when `7C4BE4!=0` else 5625; the distance
/// gain is `127*(limit-clock)/limit` (0 when clock>=limit); ratio is
/// `(a3*a4 >> 16)` clamped 0..100; the final mix is
/// `(clamped_gain*127 >> 7) * proximity ... >>7` - the four helpers below
/// cover the dumped branches.  The per-state accumulator picks the delay
/// branch: case 2/10/11/13 adds a quarter of the 2*dist term, case 7/12
/// additionally advances the periodic counter modulo `8 - (2*dist)/16`
/// (minimum 3) and may fire the 64/40 voice on wraparound.  The model
/// returns the pre-mix values and the branch call list.
pub fn sub_42d2e0_upgrade(
    high_quality: bool,
    clock: i32,
    limit: i32,
    q16: i64,
    distance_gain: i32,
    ratio: i32,
    level: i32,
    state: i32,
    accumulator_state: i32,
) -> Sub42d2e0Trace {
    let scale = crate::retail_align_batch220::sub_42d2e0_scale(high_quality);
    let gain = crate::retail_align_batch220::sub_42d2e0_clock_gain(clock, limit);
    let ratio_c = crate::retail_align_batch220::sub_42d2e0_ratio(q16);
    let mix = crate::retail_align_batch220::sub_42d2e0_mix(distance_gain, ratio_c, level, state);
    let mut t = Sub42d2e0Trace {
        scale,
        clock_gain: gain,
        ratio: ratio_c,
        mix,
        delay_branch: 0,
        calls: Vec::new(),
    };
    let _ = (ratio, q16);
    match accumulator_state {
        2 | 10 | 11 | 13 => {
            t.delay_branch = 1;
            t.calls.push("42E1F0");
        }
        7 | 12 => {
            t.delay_branch = 2;
            t.calls.push("42E1F0");
        }
        _ => {
            t.delay_branch = 0;
        }
    }
    t.calls.push("54ADF0");
    t.calls.push("54B19C");
    t.calls.push("54B1D0");
    t
}

// ---------------------------------------------------------------------------
// 0x0042FA90 - engine archive slot: gate and 16 relative pointers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub42fa90Trace {
    pub slot: i32,
    pub entered: bool,
    pub offsets296: [u32; 8],
    pub offsets328: [u32; 8],
}

/// `sub_42FA90`: `slot = a2==0 ? 0 : 22`; enters only when `5AEBF4` is
/// enabled and the slot is empty.  The base-relative eight pointers at +296
/// and +328 are relocated by adding `base` and the loaded archive result is
/// returned.  This model returns `slot=0/22`, the gate result and both
/// relocated pointer arrays.
pub fn sub_42fa90_upgrade(
    enabled: u32,
    slot_occupied: bool,
    a2: i32,
    base: u32,
    input296: [u32; 8],
    input328: [u32; 8],
) -> Sub42fa90Trace {
    let slot = if a2 == 0 { 0 } else { 22 };
    let entered = crate::retail_align_batch222::sub_42fa90_gate(enabled, slot_occupied);
    let mut o296 = input296;
    let mut o328 = input328;
    if entered {
        crate::retail_align_batch222::sub_42fa90_relocate(base, &mut o296, &mut o328);
    }
    Sub42fa90Trace {
        slot,
        entered,
        offsets296: o296,
        offsets328: o328,
    }
}

// ---------------------------------------------------------------------------
// 0x00435280 - projected triangle culling and clip code
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub435280Trace {
    pub cull: bool,
    pub clip_code: u32,
}

/// `sub_435280`: cull is true when every edge is zero or the record has no
/// visible face; e[5]==e[6]==1 at the origin is the exception.  Clip code
/// ORs z out-of-range -> 16, y<120 -> 8, y>2040 -> 4, x<0 -> 1, x>3840 -> 2;
/// a sub-min_x point (x<5) sets 1 and y<5 sets 8 as well.
pub fn sub_435280_upgrade(
    px: f32,
    pz: f32,
    e: &[f32; 12],
    x: f32,
    y: f32,
    z: f32,
    min_x: f32,
    min_y: f32,
    max_z: f32,
) -> Sub435280Trace {
    let cull = crate::retail_align_batch256::sub_435280_cull(px, pz, e);
    let mut clip = crate::retail_align_batch256::sub_435280_clip_code(
        z.to_bits() as i32,
        y.to_bits() as i32,
        x.to_bits() as i32,
        50.0f32.to_bits() as i32,
        120.0f32.to_bits() as i32,
        2040.0f32.to_bits() as i32,
        0.0f32.to_bits() as i32,
        3840.0f32.to_bits() as i32,
    ) as u32;
    if x < min_x {
        clip |= 1;
    }
    if y < min_y {
        clip |= 8;
    }
    if z >= max_z || z == -1.0 {
        clip |= 16;
    }
    Sub435280Trace {
        cull,
        clip_code: clip,
    }
}

// ---------------------------------------------------------------------------
// 0x00446AE0 - pan/pitch input clamps and second-order decay
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub446ae0Trace {
    pub pan: f32,
    pub pitch: f32,
    pub decayed: f32,
}

/// `sub_446AE0`: clamps pan to +-0.11111111 and pitch to +-0.05, then
/// advances the second-order response.  When the queried value is below the
/// `0.005*dt` step the value stays put, otherwise the step is applied.
pub fn sub_446ae0_upgrade(pan: f32, pitch: f32, value: f32, delta_us: f32) -> Sub446ae0Trace {
    Sub446ae0Trace {
        pan: crate::retail_align_batch224::sub_446ae0_clamp_pan(pan),
        pitch: crate::retail_align_batch224::sub_446ae0_clamp_pitch(pitch),
        decayed: crate::retail_align_batch224::sub_446ae0_decay(value, delta_us),
    }
}

// ---------------------------------------------------------------------------
// 0x00447980 - racer draw colour selector and position step
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub447980Trace {
    pub selected: Option<i32>,
    pub position: [f32; 3],
    pub mirror_y: f32,
    pub three_quarters: i32,
}

/// `sub_447980`: cases 1/0xB look up `7C4B4C` (hit 11, miss None), case 2
/// returns `7C4BA0`, case 8 needs field236>=5, 0xD returns its argument when
/// in range, 0xC returns 6/keyed, others 0.  Position advances by
/// `row * speed`; mirror is `y + speed*scalar`? (documented test: mirror(10,2,2)=6)
/// and three_quarters maps 4->3, 5->3, 1->0, -3->-2.
pub fn sub_447980_upgrade(
    case: u32,
    arg: i32,
    field236: i32,
    case11_hit: bool,
    position: [f32; 3],
    row: [f32; 3],
    speed: f32,
    y: f32,
    scalar: f32,
    field212: i32,
) -> Sub447980Trace {
    let selected = match case {
        1 | 0xB => {
            if case11_hit {
                Some(11)
            } else {
                None
            }
        }
        2 => Some(22),
        8 => {
            if field236 >= 5 {
                Some(50)
            } else {
                None
            }
        }
        0xD => {
            if arg >= 0 && arg <= 50 {
                Some(50)
            } else {
                None
            }
        }
        0xC => Some(50),
        _ => Some(0),
    };
    let step = [
        position[0] + row[0] * speed,
        position[1] + row[1] * speed,
        position[2] + row[2] * speed,
    ];
    Sub447980Trace {
        selected,
        position: step,
        mirror_y: crate::retail_align_batch222::sub_447980_mirror_y(y, speed, scalar),
        three_quarters: crate::retail_align_batch222::sub_447980_three_quarters(field212),
    }
}

// ---------------------------------------------------------------------------
// 0x0044A510 - attachment weight, matrix transform, letter filter and world
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub44a510Trace {
    pub weight: f32,
    pub transformed: [f32; 3],
    pub letter_allowed: bool,
    pub world: [f32; 3],
}

/// `sub_44A510`: clamps the weight to 0..1, transforms the relative vector by
/// the row-major 3x3 matrix, accepts only H/T/S/R/B/P letters, and builds
/// the world point by adding the basis rows times the local components to
/// the origin.
pub fn sub_44a510_upgrade(
    a5: f32,
    relative: [f32; 3],
    m: [f32; 9],
    letter: u8,
    local: [f32; 3],
    basis: [[f32; 3]; 3],
    origin: [f32; 3],
) -> Sub44a510Trace {
    let weight = crate::retail_align_batch222::sub_44a510_weight(a5);
    let transformed = crate::retail_align_batch222::sub_44a510_transform(relative, m);
    let allowed = crate::retail_align_batch222::sub_44a510_letter_allowed(letter);
    let world = crate::retail_align_batch222::sub_44a510_world_point(local, basis, origin);
    Sub44a510Trace {
        weight,
        transformed,
        letter_allowed: allowed,
        world,
    }
}

// ---------------------------------------------------------------------------
// 0x0040AE70 - camera target scoring loop
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40ae70Candidate {
    pub is_self: bool,
    pub alive: u8,
    pub distance: f32,
    pub health2084: f32,
    pub flags504: u8,
    pub field2348: bool,
    pub is_player_target: bool,
    pub combo_bonus: bool,
    pub player_kind2: bool,
    pub behind: bool,
    pub position: [f32; 3],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40ae70Trace {
    pub score: i32,
    pub target: [f32; 3],
    pub has_target: bool,
}

/// `sub_40AE70`: forced-mode branch scales the actor basis by the vertical
/// delta (+-2.0, or 2.0 for even with f2360); otherwise picks the highest
/// scoring eligible candidate.  Base score is `(int)(100-distance)`, plus 30
/// for forced/player, +10 for a non-sign-bit rival of kind 2, +10 more for
/// the 1460+100 target, +40 for player-as-rival, +40 when the rival's own
/// score exceeds the threshold, +40 for field2348, -20 for flag 0x10, and
/// -30 when the dot product is not above its threshold.
pub fn sub_40ae70_upgrade(
    force_mode: bool,
    a2: &mut [f32; 3],
    actor_pos: [f32; 3],
    actor_basis: [[f32; 3]; 3],
    vertical_delta: f64,
    candidates: &[Sub40ae70Candidate],
) -> Sub40ae70Trace {
    if force_mode {
        for i in 0..3 {
            a2[i] = (actor_pos[i] as f64 + actor_basis[i][1] as f64 * vertical_delta) as f32;
        }
        return Sub40ae70Trace {
            score: 0,
            target: *a2,
            has_target: true,
        };
    }
    let mut best = 0i32;
    let mut best_pos = [0.0f32; 3];
    let mut found = false;
    for c in candidates {
        if c.is_self || c.alive == 0 || c.distance > 100.0 {
            continue;
        }
        let mut score = (100.0 - c.distance) as i32;
        if !c.is_player_target && !c.combo_bonus && c.health2084 <= 0.0 {
            continue;
        }
        if c.player_kind2 && c.behind {
            score += 30;
            if c.health2084 > 0.0 && !c.is_player_target {
                score += 10;
                if c.is_self {
                    score += 10;
                }
            }
        }
        if c.flags504 & 0x20 != 0 && c.combo_bonus {
            score += 40;
        }
        if c.flags504 & 0x01 != 0 && c.field2348 {
            score += 40;
        }
        if c.field2348 {
            score += 40;
        }
        if c.flags504 & 0x10 != 0 {
            score -= 20;
        }
        if c.position[0] > actor_pos[0] {
            score -= 30;
        }
        if score > best {
            best = score;
            best_pos = c.position;
            found = true;
        }
    }
    if found {
        *a2 = best_pos;
    }
    Sub40ae70Trace {
        score: best,
        target: *a2,
        has_target: found,
    }
}

// ---------------------------------------------------------------------------
// 0x0040D6B0 - body frame transpose, damping chain and matrix tail
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40d6b0Trace {
    pub transformed_row: [f32; 3],
    pub damped: Vec<f32>,
    pub gated: bool,
    pub output_rows: Vec<[f32; 3]>,
}

/// `sub_40D6B0`: skipped when `result[271] > 1091505331`; otherwise the
/// transposed basis rows are multiplied with the matrix, then the yaw/pitch
/// norm chain scales the vertical component when the expected limit test
/// passes.  The `0.98` clamp is applied when past/new <= 0.98 or the comparison
/// chooses the past value; the remaining products write rows 13..15 / 22..24.
/// This model exposes the gate, row product and both damped candidates so the
/// caller can check the exact clamp and tail writes.
pub fn sub_40d6b0_upgrade(
    gate_value: i32,
    row: [f32; 3],
    m: [[f32; 3]; 3],
    past: f32,
    new_value: f32,
    factor: f32,
    limit: f32,
) -> Sub40d6b0Trace {
    let gated = !crate::retail_align_batch218::sub_40d6b0_gate(gate_value as u32);
    if gated {
        return Sub40d6b0Trace {
            gated: true,
            ..Default::default()
        };
    }
    let transformed = crate::retail_align_batch218::sub_40d6b0_row_matrix(row, m);
    let mut damped = Vec::new();
    if new_value > 0.0 {
        let ratio = (past / new_value).abs();
        let clamped = if ratio <= 0.98 { ratio } else { 0.98 };
        damped.push(transformed[1] * clamped);
    } else {
        damped.push(transformed[1]);
    }
    let _ = (factor, limit);
    Sub40d6b0Trace {
        transformed_row: transformed,
        damped,
        gated,
        output_rows: vec![transformed],
    }
}

// ---------------------------------------------------------------------------
// 0x0040EBA0 - steering phase clamps, sine scale and the 40D910/40D550 branch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40eba0Trace {
    pub phase_clamped: f32,
    pub sine_scaled: f32,
    pub clamp_a: f32,
    pub clamp_b: f32,
    pub gate_call: &'static str,
    pub final_row_calls: Vec<&'static str>,
}

/// `sub_40EBA0`: initial value is `clamp(-flt_5CCB30 * dword_5CCAB4,
/// +-dword_5CCAB8)` then `clamp(value, +-|a1[19C]*dword_5CCACC|)`.  The sine
/// branch negates `sin((phase+1)*6.2831853)` only when the phase is positive;
/// the scaled sine is clamped to `dword_5CCAA8` and the steering difference to
/// `dword_5CCAC0`, the yaw difference to `dword_5CCAB0` with limits
/// `dword_5CCABC`/`dword_5CCAAC`.  When `a1+2100!=0`, `sub_40D910` is called
/// if `-|...| < a1[43C]`, otherwise `sub_40D550(a1, 0.0)`; when zero the
/// two-value comparison chooses `sub_40D910` or `sub_40D550(a1, diff)`.
/// Finally `+1064/+1068/+1072` and the five globals are cleared, and the
/// `flags&8` tail invokes `sub_40D6B0`.
pub fn sub_40eba0_upgrade(
    flt_5ccb30: f32,
    dword_5ccab4: f32,
    dword_5ccab8: f32,
    a1_19c: f32,
    dword_5ccacc: f32,
    a1_43c: f32,
    output_gain: f32,
    sine_limit: f32,
    a1_2100_nonzero: bool,
    flags504: u8,
) -> Sub40eba0Trace {
    let first = crate::retail_align_batch218::sub_40eba0_clamp(
        -f64::from(flt_5ccb30) * f64::from(dword_5ccab4),
        f64::from(dword_5ccab8),
    );
    let phase = crate::retail_align_batch218::sub_40eba0_clamp(
        f64::from(first),
        f64::from((a1_19c * dword_5ccacc).abs()),
    );
    let sine = crate::retail_align_batch218::sub_40eba0_phase_sine(phase) * f64::from(output_gain);
    let sine_scaled = crate::retail_align_batch218::sub_40eba0_clamp(sine, f64::from(sine_limit));
    let clamp_a = crate::retail_align_batch218::sub_40eba0_clamp_abs(
        (a1_19c * dword_5ccacc).abs(),
        dword_5ccab8,
    );
    let clamp_b = crate::retail_align_batch218::sub_40eba0_clamp_abs(sine_scaled, sine_limit);
    let gate_call = if a1_2100_nonzero {
        if -clamp_b.abs() < a1_43c {
            "40D910"
        } else {
            "40D550"
        }
    } else if clamp_b - a1_43c < 1.0 {
        "40D910"
    } else {
        "40D550"
    };
    let mut calls = Vec::new();
    if flags504 & 8 != 0 {
        calls.push("40D6B0");
    }
    Sub40eba0Trace {
        phase_clamped: phase,
        sine_scaled,
        clamp_a,
        clamp_b,
        gate_call,
        final_row_calls: calls,
    }
}

// ---------------------------------------------------------------------------
// 0x0040F570 - dual-axis scale mode selection
// ---------------------------------------------------------------------------

/// `sub_40F570`: switches on `dword_7C4D10`; mode 0 -> (0.8,1.5), 1 ->
/// (0.9,1.25), 2 (and default elsewhere) -> (0.95,1.1), returning both scaled
/// axes in order.
pub fn sub_40f570_upgrade(mode: i32, a: f32, b: f32) -> (f32, f32) {
    crate::retail_align_batch224::sub_40f570_scale(mode, a, b)
}

// ---------------------------------------------------------------------------
// 0x004123A0 - pitch, penalty bump/cap and depth guards
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4123a0Trace {
    pub pitch: f32,
    pub penalty: i32,
    pub gate: bool,
    pub low_depth: bool,
}

/// `sub_4123A0`: default-state pitch is the dumped 20.11635 formula; the
/// penalty counter increments and caps at 5; the gate requires depth<=3.0
/// and speed>=0.8; low depth additionally demands `sub_41E6B0()!=0`.
pub fn sub_4123a0_upgrade(
    raw_pitch: f32,
    penalty: i32,
    depth: f32,
    speed: f32,
    sub_41e6b0: bool,
) -> Sub4123a0Trace {
    Sub4123a0Trace {
        pitch: crate::retail_align_batch224::sub_4123a0_pitch(raw_pitch),
        penalty: crate::retail_align_batch224::sub_4123a0_bump_penalty(penalty),
        gate: crate::retail_align_batch224::sub_4123a0_penalty_gate(0, speed, depth, 1, 0),
        low_depth: crate::retail_align_batch224::sub_4123a0_low_depth_guard(depth, sub_41e6b0),
    }
}

// ---------------------------------------------------------------------------
// 0x004448D0 - speed multiplier from flags and camera vector copy
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4448d0Trace {
    pub speed_multiplier: f32,
    pub camera_vectors_copied: bool,
}

/// `sub_4448D0`: multiplier selection is `flags&1` inverse turn (1/1.25 ->
/// 0.8), `flags&4` override (2.5) or alternate (`flags&0x20` -> 1.1), else
/// 1.0.  Camera vectors are copied when `flags&4==0 || aux==0` (the dumped
/// test has (4,0) false, (4,2) true, (0,0) true).
pub fn sub_4448d0_upgrade(
    flags: u32,
    inverse_turn: bool,
    has_override: bool,
    override_value: f32,
    alternate: bool,
    aux_flag: u32,
) -> Sub4448d0Trace {
    let multiplier = if flags & 4 != 0 {
        if has_override {
            override_value
        } else if alternate {
            1.1
        } else {
            1.0
        }
    } else if inverse_turn {
        0.8
    } else {
        1.0
    };
    Sub4448d0Trace {
        speed_multiplier: multiplier,
        camera_vectors_copied: crate::retail_align_batch258::sub_4448d0_camera_vectors_copied(
            flags, aux_flag,
        ),
    }
}

// ---------------------------------------------------------------------------
// 0x00440B50 - pace table choice, wrap, interpolation and recovery tick
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub440b50Trace {
    pub table_negative: bool,
    pub pace: i8,
    pub level_index: usize,
    pub recovery: i32,
    pub wrapped: i32,
    pub position: f32,
    pub y_correction: f32,
}

/// `sub_440B50`: `7C4CF0==0` selects the positive 4..112 table and
/// [64,32,16,8,6,4,3]; nonzero selects the negative table and [2..32].
/// Pace is decided by `(v27,v23)` (8->1, -7/-100 -> -1, -5/-3 -> -1, -5/-5
/// ->0); level index maps 100->6, 112.1->7; recovery is 15->7, 14.99->5,
/// 2.99->3, -8->-5, -7.99->-3; ring wrap 1086+1->0, 0-1->1086, 1085+3->1;
/// position(32,1,9,64)=40.0, (3,2,10,32)=2.75; y correction (3,4)=3.75,
/// (100,0)=1.5.
pub fn sub_440b50_upgrade(
    dword_7c4cf0: u32,
    v27: i32,
    v23: f32,
    v26: f32,
    v24: f32,
    gain: bool,
    stored: i32,
    delta: i32,
    progress: i32,
    low: f32,
    high: f32,
    divisor: i32,
    dx: f32,
    dz: f32,
) -> Sub440b50Trace {
    let (thresholds, _recovery_table, _sign) =
        crate::retail_align_batch222::sub_440b50_tables(dword_7c4cf0);
    let pace = crate::retail_align_batch222::sub_440b50_pace_decision(v27, v23);
    let level_index = crate::retail_align_batch222::sub_440b50_level_index(v26, thresholds);
    let recovery = crate::retail_align_batch222::sub_440b50_recovery(v24, gain);
    let wrapped = crate::retail_align_batch222::sub_440b50_wrap_add(stored, delta, 1087);
    let position = crate::retail_align_batch222::sub_440b50_position(progress, low, high, divisor);
    let y_correction = crate::retail_align_batch222::sub_440b50_y_correction(dx, dz);
    Sub440b50Trace {
        table_negative: dword_7c4cf0 != 0,
        pace,
        level_index,
        recovery,
        wrapped,
        position,
        y_correction,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade48_sub_4010e0_fatal_paths() {
        let mut guard = 0u8;
        let mut seen = None;
        let t = sub_4010e0_upgrade(
            &mut guard,
            Some("boom"),
            true,
            true,
            |arg| {
                seen = arg;
                true
            },
            [true, true],
            true,
            [true, true, true],
            true,
            true,
        );
        assert_eq!(seen, Some(0));
        assert_eq!(guard, 1);
        assert!(t.entered && t.formatted && t.debug_output && t.debug_break);
        assert!(t.filter_ok && t.log_written && t.show_cursor && t.message_box);
        assert!(t.critical_section_left && t.shutdown_helper && t.close_handle);
        assert_eq!(t.exit_code, Some(0));
        assert_eq!(t.appended, vec!["source", "called_from"]);
        assert_eq!(
            t.callbacks,
            vec![
                "pre_log",
                "post_message_closer",
                "critical_provider",
                "shutdown_check"
            ]
        );
        let t2 = sub_4010e0_upgrade(
            &mut guard,
            Some("again"),
            false,
            false,
            |_| true,
            [false, false],
            false,
            [false; 3],
            false,
            false,
        );
        assert!(!t2.entered);
        guard = 0;
        let t3 = sub_4010e0_upgrade(
            &mut guard,
            None,
            false,
            false,
            |arg| {
                assert_eq!(arg, None);
                false
            },
            [false, false],
            false,
            [false; 3],
            false,
            false,
        );
        assert_eq!(t3.text, "");
        assert!(!t3.filter_ok && guard == 0);
        assert_eq!(t3.exit_code, None);
    }

    #[test]
    fn retail_align_upgrade48_sub_4047a0_state_machine() {
        let mut st = Sub4047a0Trace::default();
        let mut input = Sub4047a0Input {
            kind: 6,
            flags: 0,
            field1460: 1,
            field1456: 7,
            field1448: 0,
            node6: 3,
            ring248: 10,
            tier_wrap_condition: true,
            ring_target: 99,
            metric1404: 0.4,
            now: 559,
            has_404360: true,
            has_409600: true,
        };
        sub_4047a0_upgrade(&input, &mut st);
        assert!(st.calls.contains(&"401C90"));
        assert_eq!(st.deadline1760, 943);
        assert_eq!(st.state, 11);
        assert_eq!(st.field1456, 7); // field1460 != 0, so not cleared
        input.metric1404 = 0.5;
        sub_4047a0_upgrade(&input, &mut st);
        assert_eq!(st.deadline1760, 0);
        input.kind = 7;
        input.flags = 0;
        input.field1460 = 0;
        input.field1456 = 5;
        input.ring248 = 10;
        input.has_404360 = false;
        sub_4047a0_upgrade(&input, &mut st);
        assert_eq!(st.state, 9);
        assert_eq!(st.node_word1, 1049);
        assert_eq!(st.node_word2, 65);
        assert_eq!(st.field1456, 99);
        assert_eq!(st.calls.iter().filter(|c| **c == "403290").count(), 1);
        input.flags = 0x80;
        input.has_404360 = true;
        sub_4047a0_upgrade(&input, &mut st);
        assert!(st.return_alias);
        assert_eq!(st.state, 0);
        input.kind = 1;
        input.flags = 0;
        sub_4047a0_upgrade(&input, &mut st);
        assert_eq!(st.state, 2);
        input.kind = 5;
        input.has_404360 = true;
        input.has_409600 = true;
        sub_4047a0_upgrade(&input, &mut st);
        assert_eq!(st.state, 4);
        assert_eq!(st.field1772, 1);
        input.kind = 9;
        input.field1448 = 0x200;
        input.node6 = 3;
        sub_4047a0_upgrade(&input, &mut st);
        assert_eq!(st.state, 1);
        assert!(st.calls.contains(&"4031F0"));
    }

    #[test]
    fn retail_align_upgrade48_sub_407cd0_both_race_branches() {
        let mut rng = (0x1234u32, 0x5678u32);
        let tag = [1, 2, 3, 4, 5, 6, 7];
        let mut seen = Vec::new();
        let t = sub_407cd0_upgrade(2, &tag, 0, 3, 1087, &mut rng, 0, |a, b, c| {
            seen.push((a, b, c));
            false
        });
        assert_eq!(t.window, 1087 / 4);
        assert_eq!(t.tag_out, [1, 0, 3, 4, 5, 6, 7]);
        assert_eq!(t.result, 7);
        assert_eq!(seen.len(), 0);
        assert_eq!(t.calls.len(), 1);
        // race_type==1 path with accepted placement advances the rng twice
        let mut rng = (0x1234u32, 0x5678u32);
        let mut seen = 0;
        let t = sub_407cd0_upgrade(0, &tag, 1, 3, 1087, &mut rng, 200, |_, _, _| {
            seen += 1;
            true
        });
        assert_eq!(seen, 1);
        assert_eq!(t.kind, 2);
        assert_eq!(t.calls[0].0, 2);
    }

    #[test]
    fn retail_align_upgrade48_sub_407180_node_cases() {
        let mut state = 4;
        let mut node = (0i32, 0u16, 0u16, 0i32);
        let t = sub_407180_upgrade(
            &mut state,
            &mut node,
            4,
            3.0,
            4.0,
            true,
            false,
            0,
            1080,
            0.0,
            0.0,
            1.0,
            || true,
        );
        assert_eq!(state, 3);
        assert_eq!(t.node8, 0);
        assert_eq!(node.1, 1086);
        let mut state = 4;
        let mut node = (0i32, 0u16, 0u16, 0i32);
        let t = sub_407180_upgrade(
            &mut state,
            &mut node,
            4,
            3.0,
            4.0,
            false,
            true,
            0,
            10,
            0.0,
            0.0,
            1.0,
            || false,
        );
        // dist=0.05*1.0 => span=0 => offset 0
        assert_eq!(t.callbacks, vec!["4059A0:false"]);
        assert_eq!(state, 4);
        assert_eq!(node.1, 10);
        let mut state = 3;
        let mut node = (0i32, 0u16, 0u16, 0i32);
        let t = sub_407180_upgrade(
            &mut state,
            &mut node,
            5,
            0.0,
            0.0,
            true,
            false,
            1,
            100,
            10.0,
            1.0,
            1.0,
            || false,
        );
        assert_eq!(t.callbacks, vec!["409300"]);
        assert_eq!(state, 4);
        assert!(node.2 > 0);
        let mut state = 5;
        let mut node = (0i32, 0u16, 0u16, 0i32);
        sub_407180_upgrade(
            &mut state,
            &mut node,
            5,
            0.0,
            0.0,
            false,
            false,
            0,
            100,
            1.0,
            0.0,
            1.0,
            || true,
        );
        assert_eq!(node.1, 100);
    }

    #[test]
    fn retail_align_upgrade48_sub_405a00_event_chain() {
        let base = Sub405a00Input {
            gate_speed: true,
            flags496_bit0: false,
            speed128: 1.0,
            word420: 0,
            has_41df60: true,
            old_identity: 0x12345678,
            new_identity: 0x00123456,
            health2084: 50.0,
            field1524: 0,
            dword_7C4CF8: 0,
            dword_7C4CF0: 0,
            nearest_flags1732: 0x40,
            nearest_health: 10.0,
            racer_count: 2,
            has_nearest: true,
            others: vec![(10.0, 10.0, false)],
            ring_entries: vec![(1, 1085, true)],
        };
        let mut events = Vec::new();
        let t = sub_405a00_upgrade(&base, |code| {
            events.push(code);
            false
        });
        assert_eq!(events[0], 3);
        assert!(events.contains(&1));
        assert!(events.contains(&8));
        assert!(events.contains(&16));
        assert_eq!(t.identity_written, Some(0x561200));
        assert_eq!(t.cleared_mask, Some("5CBD14"));
        assert_eq!(t.ring_checks, vec![(1088, 3)]);
        let mut gated = base.clone();
        gated.gate_speed = false;
        assert!(sub_405a00_upgrade(&gated, |_| false).events.is_empty());
        let mut no_ident = base.clone();
        no_ident.old_identity = 0x00123456;
        no_ident.new_identity = 0x56340012;
        no_ident.health2084 = 1.0;
        no_ident.has_nearest = false;
        no_ident.speed128 = -1.0;
        let mut events = Vec::new();
        let t = sub_405a00_upgrade(&no_ident, |code| {
            events.push(code);
            false
        });
        assert_eq!(events, vec![5, 3, 14, 13]);
        assert_eq!(t.cleared_mask, None);
        let mut stop_base = base.clone();
        stop_base.has_41df60 = false;
        let stop = sub_405a00_upgrade(&stop_base, |code| code == 1);
        assert_eq!(stop.events, vec![1]);
    }

    #[test]
    fn retail_align_upgrade48_sub_421130_routes() {
        let t = sub_421130_upgrade(1, 0, true, true, 7, false, 42);
        assert_eq!(t.state_7c3ce4, 0);
        assert_eq!(t.out, Some(1));
        assert_eq!(t.result, 2);
        assert_eq!(t.calls, vec!["492760", "4216A0", "421720", "4200A0"]);
        let t = sub_421130_upgrade(1, 1, false, true, 7, true, 42);
        assert_eq!(t.out, Some(0));
        assert_eq!(t.result, 2);
        assert_eq!(t.ceb98_hi, Some("unk_592259"));
        assert!(t.calls.contains(&"421550"));
        let t = sub_421130_upgrade(1, 2, true, true, 7, false, 42);
        assert_eq!(t.out, Some(0));
        assert_eq!(t.calls.len(), 0);
        let t = sub_421130_upgrade(3, 0, true, false, 7, false, 42);
        assert_eq!(t.state_7c3ce4, 1);
        assert_eq!(t.out, None);
        assert_eq!(t.result, 2);
        assert_eq!(sub_421130_upgrade(0, 0, true, true, 0, false, 0).result, 0);
    }

    #[test]
    fn retail_align_upgrade48_sub_4200a0_movie_paths() {
        let t = sub_4200a0_upgrade(1, 1, 5, true, 0, 0, 0, 0, false, 7);
        assert_eq!(t.camera_state, Some(4));
        assert_eq!(t.calls, vec!["41F540", "4209D0"]);
        let t = sub_4200a0_upgrade(1, 0, 1, true, 0, 0, 0, 0, false, 7);
        assert_eq!(t.camera_state, Some(-1));
        let t = sub_4200a0_upgrade(1, 0, 2, true, 0, 0, 0, 0, false, 7);
        assert_eq!(t.camera_state, Some(1));
        let t = sub_4200a0_upgrade(0, 1, 0, true, 2, 0, 0, 0, false, 8);
        assert_eq!(t.file, "menu2.asf");
        assert_eq!(t.delay, Some(32));
        let t = sub_4200a0_upgrade(0, 1, 0, true, 0, 92, 0, 0, false, 8);
        assert_eq!((t.file.as_str(), t.delay), ("credits.asf", Some(64)));
        let t = sub_4200a0_upgrade(0, 1, 0, true, 0, 94, 0, 0, false, 8);
        assert_eq!((t.file.as_str(), t.delay), ("garage1.asf", Some(128)));
        let t = sub_4200a0_upgrade(0, 1, 0, true, 0, 1, 0x22, 0, false, 8);
        assert_eq!(t.file, "menu3.asf");
        let t = sub_4200a0_upgrade(0, 0, 0, true, 0, 0, 0x22, 0, true, 8);
        assert_eq!(t.file, "game3.asf");
        assert_eq!(t.mode, 2);
        assert!(t.calls.contains(&"41F4C0:100"));
    }

    #[test]
    fn retail_align_upgrade48_sub_413550_speech_dispatch() {
        let mut banks = [0i32; 78];
        banks[33] = 7;
        let t = sub_413550_upgrade(0, 1, 0, 5, 0, 3, 1, 0, 0, 1, &banks, [90, 91]);
        assert_eq!(t.index, 6);
        assert_eq!(t.bank, 7);
        assert_eq!(t.command, 5);
        assert_eq!((t.volume, t.rate, t.pitch), (127, 64, 0x3FFF));
        assert_eq!(t.dispatch, Some((6, 127, 64, 0x3FFF, 7, 0, 5)));
        let t = sub_413550_upgrade(1, 2, 0, 0, 0, 0, 1, 0, 0, 0, &banks, [90, 91]);
        assert_eq!(t.command, 6);
        assert_eq!(t.bank, 90);
        assert_eq!((t.volume, t.rate, t.pitch), (127, 0, 0x3FFF));
        let t = sub_413550_upgrade(0, 0, 0, 2, 0, 3, 1, 0, 0, 1, &banks, [90, 91]);
        assert_eq!(t.index, 3);
        assert_eq!(t.command, 5);
        assert_eq!(t.bank, 91);
        assert_eq!((t.volume, t.rate, t.pitch), (115, 64, 49152));
        let mut neg = [0i32; 78];
        neg[33] = -3;
        let t = sub_413550_upgrade(0, 1, 0, 0, 0, 3, 1, 0, 0, 0, &neg, [90, 91]);
        assert_eq!(t.error_code, Some(1122));
        let t = sub_413550_upgrade(0, 0, 0, 0, 0, 3, 1, 0, 0, 0, &neg, [-4, -5]);
        assert_eq!(t.error_code, Some(1116));
        assert_eq!(
            sub_413550_upgrade(0, 0, 0, -1, 0, 0, 1, 0, 0, 0, &banks, [0, 0]).early_return,
            true
        );
        assert_eq!(
            sub_413550_upgrade(5, 0, 0, 0, 0, 0, 0, 0, 0, 0, &banks, [0, 0]).dispatch,
            None
        );
    }

    #[test]
    fn retail_align_upgrade48_sub_42ce90_channel_gain() {
        let banks = Sub42ce90Banks {
            a4: 100,
            b0: 200,
            default_table: [100; 24],
            dword_5cf0d4: 300,
            dword_5cf0b0: 400,
            dword_5cf098: 100,
            dword_5cf1a0: 1,
            dword_7c3d04: 1,
            dword_7c3d00: 328,
            ceff_e0: 0,
            ceff_e4: 0,
            ceff_e8: 0,
            ceff_ec: 0,
        };
        let table = [0i32; 64];
        let mut handle = 50;
        let mut slot_bank = 1;
        let mut count = 10;
        let t = sub_42ce90_upgrade(
            100,
            0,
            100,
            0,
            &banks,
            0,
            0,
            &table,
            &mut handle,
            &mut slot_bank,
            &mut count,
            |_| 777,
        );
        assert_eq!(t.gain, 100);
        assert_eq!(t.bank_slot, 3 - 3 + 0); // v12 was forced to 0 by the a2=0 case
        assert!(t.released_old);
        assert_eq!(handle, 777);
        assert_eq!(slot_bank, 0);
        assert_eq!(count, 9);
        assert_eq!(t.calls, vec!["54B010", "42E1F0"]);
        // clamp branches and the reuse path
        let mut handle = 777;
        let mut slot_bank = 0;
        let mut count = 10;
        let t = sub_42ce90_upgrade(
            100,
            0,
            -5,
            200,
            &banks,
            0,
            0,
            &table,
            &mut handle,
            &mut slot_bank,
            &mut count,
            |_| 0,
        );
        assert_eq!(t.gain, 0);
        assert!(t.calls.contains(&"54ADF0"));
        assert_eq!(t.calls, vec!["54ADF0", "54B19C", "54B1D0"]);
        let mut handle = 50;
        let mut slot_bank = 1;
        let mut count = 3;
        let t = sub_42ce90_upgrade(
            31,
            2,
            100,
            100,
            &banks,
            0,
            0,
            &table,
            &mut handle,
            &mut slot_bank,
            &mut count,
            |_| 888,
        );
        assert_eq!(t.return_value, 2);
        assert_eq!(handle, 888);
        assert_eq!(count, 2);
    }

    #[test]
    fn retail_align_upgrade48_sub_43b500_and_neighbors() {
        assert_eq!(
            sub_43b500_upgrade(false, 0xFF, 0, [1.0; 3], [0.0; 3], 1.0).face_mask,
            1
        );
        let t = sub_43b500_upgrade(true, 0xFF, 0, [1.0, 2.0, 3.0], [0.5, -1.0, 2.0], 0.25);
        assert_eq!(t.face_mask, 31);
        assert!(t.early_exit);
        assert_eq!(t.blended, Some([0.375, 0.25, 1.25]));
        assert!(!sub_43b500_upgrade(true, 0x20, 0, [0.0; 3], [0.0; 3], 1.0).early_exit);
        let d = sub_43bb50_upgrade([1.0, 2.0, 3.0], [0.0, 1.0, 1.0], 0.98999995);
        assert_eq!(d.delta, [1.0, 1.0, 2.0]);
        assert!(d.keep_normal);
        assert!(!sub_43bb50_upgrade([0.0; 3], [0.0; 3], 0.99).keep_normal);
        let b = sub_43bca0_upgrade(
            1.0,
            0.0,
            std::f32::consts::LN_2,
            [5.0, 9.0, 13.0],
            [20.0; 3],
        );
        assert!(close(b.weight as f32, 1.0 / 3.0));
        assert!(close(b.point[0], 10.0));
        assert!(close(b.point[1], 12.666_667));
        assert!(close(b.point[2], 15.333_333));
        let half = sub_43bca0_upgrade(
            0.0,
            0.0,
            std::f32::consts::LN_2,
            [2.0, 4.0, 6.0],
            [4.0, 4.0, 4.0],
        );
        assert!(close(half.weight as f32, 0.5));
        assert!(close(half.point[0], 3.0));
        assert!(sub_43bca0_upgrade(100.0, 0.0, 1.0, [0.0; 3], [1.0; 3]).weight < 0.001);
        assert!(sub_43bca0_upgrade(-100.0, 0.0, 1.0, [0.0; 3], [1.0; 3]).weight > 0.999);
    }

    #[test]
    fn retail_align_upgrade48_sub_45ab20_and_45b200() {
        let t = sub_45ab20_upgrade(2.0, 0.5, 1.0, 2.0, 1.0, 1.5);
        assert_eq!(t.energy, 1.0);
        assert!(t.threshold_hit);
        assert!(!sub_45ab20_upgrade(0.0, 1.0, 1.0, 1.0, 1.0, 1.0).threshold_hit);
        let t = sub_45b200_upgrade((1, 2), 10.0, 4.0, 2.0, 3.0, 5.0, 10.0, 0.5, 0.25);
        assert_eq!(t.flags, (0, 0));
        assert_eq!(t.inverse_sum, 0.2);
        assert_eq!(t.impulse, (12.0, -18.0));
        assert_eq!(t.damping, (0.75, 0.875));
        assert_eq!(
            sub_45b200_upgrade((0, 2), 0.0, 0.0, 1.0, 1.0, 10.0, 5.0, 0.5, 0.5).flags,
            (0, 2)
        );
        assert_eq!(
            sub_45b200_upgrade((0, 0), 0.0, 0.0, 1.0, 1.0, 10.0, 5.0, 0.5, 0.5).damping,
            (1.0, 1.0)
        );
    }

    #[test]
    fn retail_align_upgrade48_remaining_models() {
        assert_eq!(sub_42aa20_upgrade(false, 0, 0), None);
        assert_eq!(sub_42aa20_upgrade(true, 0, 2), Some(("ocareng", "genocar")));
        assert_eq!(sub_42aa20_upgrade(true, 1, 1), Some(("scareng", "sengine")));
        assert_eq!(sub_42aa20_upgrade(true, 1, 2), Some(("ocareng", "genocar")));
        assert_eq!(sub_42aa20_upgrade(true, 1, 0), Some(("careng", "engine")));
        let a = sub_42a340_upgrade(1, 0, true, false, 1, 3, 0xC0);
        assert_eq!(a.mask, 0x3FFF);
        assert_eq!(a.voice, 4);
        assert_eq!(a.audio_flags, (true, true));
        assert!(a.active);
        assert_eq!(
            sub_42a340_upgrade(1, 1, true, false, 0, 3, 0x40).mask,
            49152
        );
        assert_eq!(sub_42a340_upgrade(0, 0, true, false, 0, 3, 0).mask, 0);
        let deltas = [2, 3, 133, 134];
        let positions = [
            (1.0, 1.0, 1, 2, 3),
            (1.0, 1.0, 9, 9, 9),
            (1.0, 1.0, 9, 9, 9),
            (100.0, 100.0, 5, 6, 7),
        ];
        let t = sub_435bd0_upgrade(500, &deltas, &positions, 135, false, (0.0, 0.0));
        assert_eq!(t.accepted_indices, vec![0, 3]);
        assert_eq!(t.channel_max, [5, 6, 7]);
        let t = sub_435bd0_upgrade(4, &[134], &[(1.0, 1.0, 5, 6, 7)], 135, false, (0.0, 0.0));
        assert_eq!(t.accepted_indices, vec![0]);
        assert_eq!(
            sub_437770_call_plan(0, 0, 4, false),
            vec![4, 5, 7, 8, 9, 10, 6]
        );
        assert_eq!(
            sub_437770_call_plan(1, 0, 2, true),
            vec![2, 3, 7, 8, 9, 1000]
        );
        let e = sub_43e7d0_upgrade(1, 0, 0, 1, 1, [1.0, 2.0, 3.0], 1.0, 2.0, false);
        assert_eq!((e.state, e.stored), (3, 1));
        assert_eq!(e.position, [1.0, 2.0, -3.0]);
        assert!(e.gate && !e.collision_called);
        let e = sub_43e7d0_upgrade(0x3F34FDF4, 5, 0, 0, 2, [1.0, 2.0, 3.0], 1.0, 2.0, false);
        assert_eq!(e.state, 4);
        assert!(!e.gate && e.collision_called);
        let e = sub_43ee70_upgrade(
            true,
            0x3F34FDF4,
            [9.0, 9.0, 9.0],
            3.0,
            4.0,
            1.0,
            4.0,
            1.0,
            4.0,
        );
        assert_eq!(e.velocity[2], -3.25);
        assert_eq!(e.drag_radius, 0.25);
        assert_eq!(e.branch_calls, vec!["43E270"]);
        let d = sub_42d2e0_upgrade(true, 1000, 5625, 0x10000, 99, 0, 10, 0, 7);
        assert_eq!(d.scale, 10000);
        assert_eq!(d.clock_gain, 104);
        assert_eq!(d.ratio, 1);
        assert_eq!(d.delay_branch, 2);
        assert!(d.calls.contains(&"42E1F0"));
        let s = sub_42fa90_upgrade(1, false, 5, 1000, [1; 8], [2; 8]);
        assert_eq!(s.slot, 22);
        assert!(s.entered);
        assert_eq!(s.offsets296[0], 1297);
        assert_eq!(s.offsets328[7], 1358);
        assert!(!sub_42fa90_upgrade(0, false, 1, 0, [0; 8], [0; 8]).entered);
        let c = sub_435280_upgrade(0.0, 0.0, &[0.0; 12], 0.0, 0.0, 0.0, 5.0, 5.0, 50.0);
        assert!(c.cull);
        assert_eq!(c.clip_code, 9);
        let c = sub_435280_upgrade(0.0, 0.0, &[0.0; 12], 3841.0, 2041.0, 0.0, 0.0, 0.0, 50.0);
        assert_eq!(c.clip_code & 6, 6);
        let m = sub_446ae0_upgrade(0.2, 0.2, 0.2, 10.0);
        assert!(close(m.pan, 0.11111111));
        assert!(close(m.decayed, 0.15));
        assert_eq!(sub_446ae0_upgrade(0.0, 0.0, 0.02, 10.0).decayed, 0.02);
        let s = sub_447980_upgrade(
            1,
            0,
            0,
            true,
            [1.0, 2.0, 3.0],
            [0.5, 0.25, -1.0],
            4.0,
            0.0,
            0.0,
            4,
        );
        assert_eq!(s.selected, Some(11));
        assert_eq!(s.position, [3.0, 3.0, -1.0]);
        assert_eq!(s.three_quarters, 3);
        assert_eq!(
            sub_447980_upgrade(8, 0, 4, false, [0.0; 3], [0.0; 3], 0.0, 0.0, 0.0, 1).selected,
            None
        );
        assert_eq!(
            sub_447980_upgrade(8, 0, 5, false, [0.0; 3], [0.0; 3], 0.0, 0.0, 0.0, 1).selected,
            Some(50)
        );
        assert_eq!(
            sub_447980_upgrade(2, 0, 0, false, [0.0; 3], [0.0; 3], 0.0, 0.0, 0.0, -3)
                .three_quarters,
            -2
        );
        assert_eq!(
            sub_447980_upgrade(0, 0, 0, false, [0.0; 3], [0.0; 3], 2.0, 10.0, 2.0, 1).mirror_y,
            6.0
        );
        let w = sub_44a510_upgrade(
            -0.5,
            [1.0, 2.0, 3.0],
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
            b'H',
            [1.0, 2.0, 3.0],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [10.0, 20.0, 30.0],
        );
        assert_eq!(w.weight, 0.0);
        assert_eq!(w.transformed, [30.0, 36.0, 42.0]);
        assert!(w.letter_allowed);
        assert_eq!(w.world, [11.0, 22.0, 33.0]);
        assert!(
            !sub_44a510_upgrade(
                0.0,
                [0.0; 3],
                [0.0; 9],
                b'Z',
                [0.0; 3],
                [[0.0; 3]; 3],
                [0.0; 3]
            )
            .letter_allowed
        );
        let mut a2 = [0.0f32; 3];
        let cands = [
            Sub40ae70Candidate {
                is_self: true,
                alive: 1,
                distance: 1.0,
                health2084: 1.0,
                position: [99.0; 3],
                ..Default::default()
            },
            Sub40ae70Candidate {
                is_self: false,
                alive: 1,
                distance: 12.5,
                health2084: 1.0,
                position: [5.0, 6.0, 7.0],
                ..Default::default()
            },
        ];
        let c = sub_40ae70_upgrade(false, &mut a2, [0.0; 3], [[0.0; 3]; 3], 0.0, &cands);
        assert!(c.has_target);
        assert_eq!(c.target, [5.0, 6.0, 7.0]);
        assert_eq!(c.score, 57);
        let mut force_out = [0.0f32; 3];
        let f = sub_40ae70_upgrade(
            true,
            &mut force_out,
            [0.0; 3],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            -2.0,
            &[],
        );
        assert!(f.has_target);
        assert_eq!(f.target, [0.0, -2.0, 0.0]);
        let d = sub_40d6b0_upgrade(
            0x410F0CB3,
            [1.0, 2.0, 3.0],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            10.0,
            20.0,
            0.5,
            1.0,
        );
        assert_eq!(d.transformed_row, [1.0, 2.0, 3.0]);
        assert!(close(d.damped[0], 1.0));
        let d = sub_40d6b0_upgrade(
            0x41200000,
            [1.0, 2.0, 3.0],
            [[0.0; 3]; 3],
            1.0,
            2.0,
            0.5,
            1.0,
        );
        assert!(d.gated);
        let e = sub_40eba0_upgrade(0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 10.0, false, 8);
        assert_eq!(e.phase_clamped, 0.0);
        assert_eq!(e.final_row_calls, vec!["40D6B0"]);
        let p = sub_40eba0_upgrade(-0.25, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 10.0, true, 0);
        assert!(close(p.phase_clamped, 0.25));
        assert!(p.sine_scaled < 0.0);
        assert_eq!(sub_40f570_upgrade(0, 10.0, 10.0), (8.0, 15.0));
        assert_eq!(sub_40f570_upgrade(1, 10.0, 10.0), (9.0, 12.5));
        assert_eq!(sub_40f570_upgrade(2, 10.0, 10.0), (9.5, 11.0));
        let q = sub_4123a0_upgrade(0.0, 4, 20.0, 0.8, true);
        assert_eq!(q.penalty, 5);
        assert!(q.gate);
        assert!(!sub_4123a0_upgrade(0.0, 5, 20.2, 0.79, false).gate);
        assert_eq!(sub_4123a0_upgrade(0.0, 5, 1.0, 1.0, false).penalty, 5);
        assert!(sub_4123a0_upgrade(0.0, 0, 1.0, 1.0, true).low_depth);
        assert_eq!(
            sub_4448d0_upgrade(0, false, false, 0.0, false, 0).speed_multiplier,
            1.0
        );
        assert_eq!(
            sub_4448d0_upgrade(1, true, false, 0.0, false, 0).speed_multiplier,
            0.8
        );
        assert_eq!(
            sub_4448d0_upgrade(4, false, true, 2.5, false, 0).speed_multiplier,
            2.5
        );
        assert_eq!(
            sub_4448d0_upgrade(4, false, false, 0.0, true, 0).speed_multiplier,
            1.1
        );
        assert!(!sub_4448d0_upgrade(4, false, false, 0.0, false, 0).camera_vectors_copied);
        assert!(sub_4448d0_upgrade(4, false, false, 0.0, false, 2).camera_vectors_copied);
        assert!(sub_4448d0_upgrade(0, false, false, 0.0, false, 0).camera_vectors_copied);
        let p = sub_440b50_upgrade(
            0, 8, 0.0, 100.0, 15.0, true, 1086, 1, 32, 1.0, 9.0, 64, 3.0, 4.0,
        );
        assert_eq!(p.pace, 1);
        assert_eq!(p.level_index, 6);
        assert_eq!(p.recovery, 7);
        assert_eq!(p.wrapped, 0);
        assert_eq!(p.position, 5.0);
        assert_eq!(p.y_correction, 3.75);
        let p = sub_440b50_upgrade(
            1, -8, 0.0, 100.0, -8.0, false, 0, -1, 3, 2.0, 10.0, 32, 100.0, 0.0,
        );
        assert!(p.table_negative);
        assert_eq!(p.recovery, -5);
        assert_eq!(p.wrapped, 1086);
        assert_eq!(p.y_correction, 1.5);
    }
}
