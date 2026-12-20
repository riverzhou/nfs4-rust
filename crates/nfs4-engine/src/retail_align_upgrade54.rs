//! Round 54: complete retail models for the remaining partial rows in the
//! `0x00404CC0..=0x0040E610` group, plus the legacy `__InitAccessH__0` row.
//! Re-derived from `re/decompiled/all/` and the 4.50 machine code.

#![allow(dead_code, clippy::too_many_arguments)]

fn wrap_shift(pos: i32, delta: i32, limit: i32) -> i32 {
    if delta < 0 {
        if pos + delta >= 0 {
            pos + delta
        } else {
            limit + pos + delta
        }
    } else if pos + delta < limit {
        pos + delta
    } else {
        pos + delta - limit
    }
}

fn clamp_sym(value: f32, limit: f32) -> f32 {
    value.clamp(-limit.abs(), limit.abs())
}

fn transpose3(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut t = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            t[r][c] = m[c][r];
        }
    }
    t
}

fn row_times_matrix(v: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}

// ---------------------------------------------------------------------------
// sub_407180 - route-node placement for kinds 3/4/5
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub407180Trace {
    pub state: i32,
    pub word1: u16,
    pub word2: u16,
    pub node8: i32,
    pub calls: Vec<&'static str>,
}

/// `sub_407180`: full switch on `node[0]` (cases 3, 4, 5).
///
/// Case 3 writes state 3 and clears `node+8`.  Case 4 uses the xz distance
/// `d = sqrt(dx^2 + dz^2)*0.01 (+3.0 when a1[204]==0)`, span
/// `(int)(d*26.8218*(1/6))`, direction chosen by
/// `dword_7C4CF0 != ((racer[1449]&2)==0)`, wraps over 1087 and stores both
/// words; `4059A0` selects state 3 or 4.  Case 5 multiplies the distance by
/// 1.2 (+3.0 when a1[204]==0) and the racer health, gives
/// `word2 = v25/2 + v25` in mode `7C4CA0==1`, optionally halves v25 when
/// racer speed 2080 is positive, wraps the offset position, otherwise copies
/// the old position and writes word2; it then calls `409300` and demotes an
/// accepted state 3 to 4 when `4059A0` is false.
pub fn sub_407180_upgrade(
    actor_state: &mut i32,
    a1_204: i32,
    actor_xz: [f32; 2],
    node_kind: u8,
    word1: &mut u16,
    word2: &mut u16,
    node8: &mut i32,
    racer_pos: i32,
    racer_flags1449: u8,
    racer_health: f32,
    racer_speed: f32,
    dword_7c4cf0: i32,
    dword_7c4ca0: i32,
    limit: i32,
    mut sub_4059a0: impl FnMut() -> bool,
) -> Sub407180Trace {
    let mut t = Sub407180Trace {
        state: *actor_state,
        word1: *word1,
        word2: *word2,
        node8: *node8,
        calls: Vec::new(),
    };
    let dx = actor_xz[0];
    let dz = actor_xz[1];
    let base = ((dx * dx + dz * dz).sqrt() * 0.01) as f32;
    let reverse = dword_7c4cf0 != i32::from((racer_flags1449 & 2) == 0);
    match node_kind {
        3 => {
            *actor_state = 3;
            *node8 = 0;
            t.state = 3;
            t.node8 = 0;
        }
        4 => {
            let mut d = base;
            if a1_204 == 0 {
                d += 3.0;
            }
            let span = (d * 26.8218 * (1.0 / 6.0)) as i32;
            let delta = if reverse { -(span / 2) } else { span / 2 };
            let p = wrap_shift(racer_pos, delta, limit) as u16;
            *word1 = p;
            *word2 = span as u16;
            let accepted = sub_4059a0();
            t.calls.push("4059A0");
            *actor_state = if accepted { 3 } else { 4 };
            t.state = *actor_state;
            t.word1 = *word1;
            t.word2 = *word2;
        }
        5 => {
            let mut scaled = base * 1.2;
            if a1_204 == 0 {
                scaled += 3.0;
            }
            let mut v25 = (racer_health * scaled * (1.0 / 6.0)) as i32;
            if dword_7c4ca0 == 1 {
                *word2 = (v25 / 2 + v25) as u16;
                if racer_speed > 0.0 {
                    v25 /= 2;
                }
                let delta = if reverse { -v25 } else { v25 };
                *word1 = wrap_shift(racer_pos, delta, limit) as u16;
            } else {
                *word1 = racer_pos as u16;
                *word2 = v25 as u16;
            }
            t.calls.push("409300");
            if *actor_state == 3 && !sub_4059a0() {
                *actor_state = 4;
            }
            t.calls.push("4059A0");
            t.state = *actor_state;
            t.word1 = *word1;
            t.word2 = *word2;
        }
        _ => {}
    }
    t
}

// ---------------------------------------------------------------------------
// sub_405A00 - voice-event priority chain
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00TableEntry {
    pub distance: f32,
    pub pointer_nonzero: bool,
    pub flags1732: u8,
    pub health2084: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00Ring {
    pub kind: i32,
    pub pos: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00Input {
    pub actor_present: bool,
    pub timer_5cbc3c: i32,
    pub context_flags496: u8,
    pub actor_speed128: f32,
    pub actor_word420: u16,
    pub has_41df60: bool,
    pub identity_old: u32,
    pub identity_out: u32,
    pub actor_health2084: f32,
    pub actor_field1524: i32,
    pub table_count: i32,
    pub table_field40: i32,
    pub table: Vec<Sub405a00TableEntry>,
    pub others: Vec<(f32, f32, bool)>,
    pub dword_7c4cf8: i32,
    pub dword_7c4cf0: i32,
    pub actor_pos248: i32,
    pub ring: Vec<Sub405a00Ring>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub405a00Trace {
    pub events: Vec<i32>,
    pub cleared: Vec<&'static str>,
    pub identity_written: Option<u32>,
    pub nearest: Option<usize>,
    pub ring_checks: Vec<(i32, bool)>,
}

/// `sub_405A00`: only when the actor pointer exists and `5CBC3C < 190.0`.
/// Emits the 7/5/3/1/14 priority chain, with the mask clears on the opposite
/// branches, rotates the identity bytes and writes them back, scans the
/// nearest table entry for 6/8/10/11, otherwise the other-actor list for 13,
/// then all four 132-dword rings for 16.  `emit` mirrors `sub_4094D0` and
/// returns its nonzero stop value; `accept` mirrors `sub_41D960`.
pub fn sub_405a00_upgrade(
    a: &Sub405a00Input,
    mut emit: impl FnMut(i32) -> i32,
    mut accept: impl FnMut(i32) -> bool,
) -> Sub405a00Trace {
    let mut t = Sub405a00Trace::default();
    if !a.actor_present || a.timer_5cbc3c >= 0x433e_0000 {
        return t;
    }
    let mut v19 = 0i32;
    if a.context_flags496 & 1 != 0 {
        t.events.push(7);
        v19 = emit(7);
    }
    if a.actor_speed128 >= 0.0 || a.actor_word420 != 0 {
        t.cleared.push("5CBD14");
    } else {
        t.events.push(5);
        v19 = emit(5);
    }
    if a.has_41df60 {
        t.events.push(3);
        v19 = emit(3);
    } else {
        t.cleared.push("5CBD0C");
    }
    let v17 = a.identity_out;
    let old0 = a.identity_old & 0xff;
    let old1 = (a.identity_old >> 8) & 0xff;
    let b0 = v17 & 0xff;
    let b2 = (v17 >> 16) & 0xff;
    let b3 = (v17 >> 24) & 0xff;
    let changed = old0 != b3 || (old1 != b2 && b2 + old1 > 1);
    if changed {
        t.events.push(1);
        v19 = emit(1);
        t.identity_written = Some(b3 | (b2 << 8) | (b0 << 16));
    } else if a.actor_health2084 > 44.703 {
        t.events.push(14);
        v19 = emit(14);
    }
    if v19 != 0 {
        return t;
    }
    let mut nearest_idx = None;
    let mut best = 60.0f32;
    for (i, e) in a
        .table
        .iter()
        .enumerate()
        .take(a.table_count.max(0) as usize)
    {
        if e.distance < best {
            best = e.distance;
            nearest_idx = Some(i);
        }
    }
    if let Some(idx) = nearest_idx {
        t.nearest = Some(idx);
        let e = &a.table[idx];
        if e.pointer_nonzero {
            if a.dword_7c4cf8 != 0 && a.actor_field1524 == 0 {
                t.events.push(6);
                v19 = emit(6);
            }
            if v19 == 0 && (e.flags1732 & 0x40) != 0 && a.actor_health2084 > 26.8218 {
                let code = if a.table_field40 <= 2 { 8 } else { 10 };
                t.events.push(code);
                v19 = emit(code);
            }
            if v19 == 0
                && a.actor_health2084 > 37.99755
                && e.health2084 + 13.4109 < a.actor_health2084
            {
                t.events.push(11);
                let v5 = emit(11);
                if v5 != 0 {
                    return t;
                }
            }
        }
    } else {
        for &(distance, health, is_self) in &a.others {
            if !is_self && distance < 60.0 && a.actor_health2084 > 37.99755 && health > 37.99755 {
                t.events.push(13);
                v19 = emit(13);
                break;
            }
        }
    }
    if v19 != 0 {
        return t;
    }
    for entry in &a.ring {
        if entry.kind == 1 {
            let dir = if a.dword_7c4cf0 != 0 { -1 } else { 1 };
            let wrapped = wrap_shift(entry.pos, 5 * dir, 1087);
            let ok = accept(wrapped);
            t.ring_checks.push((wrapped, ok));
            if ok {
                t.events.push(16);
                emit(16);
            }
        }
    }
    t
}

// ---------------------------------------------------------------------------
// sub_40AE70 - forced-mode placement and score-selected target
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40ae70Candidate {
    pub pos: [f32; 3],
    pub alive: u8,
    pub flags504: u8,
    pub field128: f32,
    pub field1732: i8,
    pub field2348: i32,
    pub is_team_target: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40ae70Actor {
    pub pos: [f32; 3],
    pub vec52: [f32; 3],
    pub vec76: [f32; 3],
    pub flags504: u8,
    pub field2352: i32,
    pub field2356: i32,
    pub field2360: i32,
    pub field2084: f32,
    pub has_1460: bool,
    pub mode_parity: i32,
    pub team_kind: i32,
    pub timer_853b5c: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40ae70Trace {
    pub score: i32,
    pub target: [f32; 3],
    pub has_target: bool,
    pub forced: bool,
}

/// `sub_40AE70`: when `flags504&1`, fields 2352/2356 are nonzero, the forced
/// branch writes `pos + vec76*3.0` and then overwrites with
/// `pos + vec52*vertical`, where vertical is +-2.0 from `853B5C&0x20` in odd
/// mode or +2.0/-2.0 from `field2360` in even mode.  Otherwise it starts at
/// `pos + field20` when `field2084 > 3.0`, then iterates all candidates:
/// skips self/dead and distance > 100, requires dot(field76, delta) < 0.5*dist,
/// base `(int)(100-dist)` plus all the 30/10/10/40/40/40/-20/-30 score terms
/// from the decompiled branches, and keeps the first strict maximum.
pub fn sub_40ae70_upgrade(
    actor: &Sub40ae70Actor,
    field20: [f32; 3],
    candidates: &[Sub40ae70Candidate],
) -> Sub40ae70Trace {
    let forced = actor.flags504 & 1 != 0 && actor.field2352 != 0 && actor.field2356 != 0;
    if forced {
        let mut a2 = [0.0f32; 3];
        for i in 0..3 {
            a2[i] = actor.pos[i] + actor.vec76[i] * 3.0;
        }
        let vertical: f32 = if actor.mode_parity % 2 != 0 {
            if actor.timer_853b5c & 0x20 != 0 {
                -2.0
            } else {
                2.0
            }
        } else if actor.field2360 != 0 {
            2.0
        } else {
            -2.0
        };
        for i in 0..3 {
            a2[i] = actor.pos[i] + actor.vec52[i] * vertical;
        }
        return Sub40ae70Trace {
            score: 0,
            target: a2,
            has_target: true,
            forced: true,
        };
    }
    let mut base = actor.pos;
    if actor.field2084 > 3.0 {
        for i in 0..3 {
            base[i] = actor.pos[i] + field20[i];
        }
    }
    let mut best = 0i32;
    let mut best_pos = base;
    let mut found = false;
    for c in candidates {
        if c.alive == 0 {
            continue;
        }
        let delta = [
            c.pos[0] - actor.pos[0],
            c.pos[1] - actor.pos[1],
            c.pos[2] - actor.pos[2],
        ];
        let dist = (delta[1] * delta[1] + delta[0] * delta[0] + delta[2] * delta[2]).sqrt();
        if dist > 100.0 {
            continue;
        }
        let dot = actor.vec76[0] * delta[0] + actor.vec76[1] * delta[1] + actor.vec76[2] * delta[2];
        if dot >= 0.5 * dist {
            continue;
        }
        let mut score = (100.0 - dist) as i32;
        if actor.flags504 & 1 != 0 && c.flags504 & 0x20 != 0 {
            score += 30;
            if actor.has_1460 && actor.team_kind == 2 && c.field1732 < 0 {
                score += 10;
                if c.is_team_target {
                    score += 10;
                }
            }
        }
        if actor.flags504 & 0x20 != 0 && c.flags504 & 1 != 0 {
            score += 40;
        }
        if c.field128 < 0.5 {
            score += 40;
        }
        if c.field2348 != 0 {
            score += 40;
        }
        if c.flags504 & 0x10 != 0 {
            score -= 20;
        }
        let dot2 =
            actor.vec76[0] * delta[0] + actor.vec76[1] * delta[1] + actor.vec76[2] * delta[2];
        if dot2 >= -3.0 {
            score -= 30;
        }
        if score > best {
            best = score;
            best_pos = c.pos;
            found = true;
        }
    }
    Sub40ae70Trace {
        score: best,
        target: best_pos,
        has_target: found,
        forced: false,
    }
}

// ---------------------------------------------------------------------------
// sub_40D6B0 - body-frame transform, damping and second product
// ---------------------------------------------------------------------------

/// `sub_40D6B0`: gate is the signed compare `result[271] <= 1091505331`.
/// It transposes the matrix at `result+52`, multiplies the row vector at
/// `result+88` by it, optionally damps the third component (when
/// `|f43c| > |f434|`, or `|f43c| < |f434|` and the 3-vector length is below
/// 2.0; factor = `|out[2]|*2pi*scale210*0.5`, ratio clamped to 0.98), and
/// multiplies the result by the original matrix, writing it back to
/// `result[22..24]`.  Returns the new row vector, or None when gated.
pub fn sub_40d6b0_upgrade(
    gate_value: i32,
    v: [f32; 3],
    m: [[f32; 3]; 3],
    f434: f32,
    f438: f32,
    f43c: f32,
    scale210: f32,
) -> Option<[f32; 3]> {
    if gate_value > 1091505331 {
        return None;
    }
    let t = transpose3(m);
    let mut out = row_times_matrix(v, t);
    let a434 = f434.abs();
    let a43c = f43c.abs();
    let len = (f434 * f434 + f438 * f438 + f43c * f43c).sqrt();
    let active = a43c > a434 || (a43c < a434 && len < 2.0);
    if active {
        let factor = out[2].abs() * 6.2831855 * scale210 * 0.5;
        if a43c < factor && a434 < factor {
            let ratio = (f43c / factor).abs().min(0.98);
            out[2] *= ratio;
        }
    }
    Some(row_times_matrix(out, m))
}

// ---------------------------------------------------------------------------
// sub_40D910 - traction/grip gain
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub40d910Input {
    pub flags504: u8,
    pub flags505: u8,
    pub a2048: i32,
    pub a1764: f32,
    pub table180: f32,
    pub table384: f32,
    pub table184: f32,
    pub table1fc: f32,
    pub table20c: i32,
    pub dword_7c4cd4: i32,
    pub field1400: i32,
    pub a578: f32,
    pub a81c: f32,
    pub a824: f32,
    pub speed_table: [f32; 112],
    pub a244: i32,
    pub dword_7c4d10: i32,
    pub dword_82651c: i32,
    pub sub40d650: f32,
    pub a1680: i32,
    pub a248: i32,
    pub leader248: i32,
    pub a2042: i32,
    pub a560: f32,
    pub a564: f32,
    pub a57c: f32,
    pub a50: f32,
    pub sub40a140: i32,
}

impl Default for Sub40d910Input {
    fn default() -> Self {
        Self {
            flags504: 0,
            flags505: 0,
            a2048: 0,
            a1764: 0.0,
            table180: 0.0,
            table384: 0.0,
            table184: 0.0,
            table1fc: 0.0,
            table20c: 0,
            dword_7c4cd4: 0,
            field1400: 0,
            a578: 0.0,
            a81c: 0.0,
            a824: 0.0,
            speed_table: [0.0; 112],
            a244: 0,
            dword_7c4d10: 0,
            dword_82651c: 0,
            sub40d650: 0.0,
            a1680: 0,
            a248: 0,
            leader248: 0,
            a2042: 0,
            a560: 0.0,
            a564: 0.0,
            a57c: 0.0,
            a50: 0.0,
            sub40a140: 0,
        }
    }
}

/// `sub_40D910`: full gain chain, including the `1105` clear, the three limit
/// sources, the two early-zero returns, the `-0.01*grip` branch for
/// `grip > limit`, the truncated/clamped 112-entry speed table, the 0.9/0.95
/// and 1.05 modifiers, `sub_40D650` multiply, 1.3 acceleration scale, the
/// player lane/position multipliers, the 12.0 cap, the 0.98/0.99 assist
/// scales, the (1-0.25*avg)(1-0.25*a57c)(1-0.1*a578) chain and the final
/// `1 - |x|*clamp(|x-table184-(-0.5)|,0,0.1)*table20c` correction.
pub fn sub_40d910_upgrade(a: &Sub40d910Input) -> (f32, u8) {
    if a.flags504 & 0x20 != 0 {
        let _ = a.table384;
        let mut limit = a.a1764;
        if a.flags505 & 2 != 0 {
            if a.flags504 & 1 != 0 && a.a824 > limit {
                return (0.0, 0);
            }
        } else {
            if (a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2) && (a.field1400 & 0x7fff_ffff) != 0 {
                limit *= 1.0 - a.a578 * 0.46;
            }
            if a.flags504 & 1 != 0 && limit * a.a81c < a.a824 {
                return (0.0, 0);
            }
        }
        return finish_40d910(a, limit);
    }
    let mut limit = if a.flags505 & 2 != 0 && a.a2048 == 1 {
        a.table180 * 1.05
    } else {
        a.table180
    };
    if a.flags505 & 2 != 0 {
        if a.flags504 & 1 != 0 && a.a824 > limit {
            return (0.0, 0);
        }
    } else {
        if (a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2) && (a.field1400 & 0x7fff_ffff) != 0 {
            limit *= 1.0 - a.a578 * 0.46;
        }
        if a.flags504 & 1 != 0 && limit * a.a81c < a.a824 {
            return (0.0, 0);
        }
    }
    finish_40d910(a, limit)
}

fn finish_40d910(a: &Sub40d910Input, limit: f32) -> (f32, u8) {
    if a.a824 > limit {
        return (a.a824 * -0.01, 0);
    }
    let raw = (a.a824 - 0.5) as i32;
    let idx = raw.clamp(0, 111) as usize;
    let mut v = a.speed_table[idx];
    if a.a244 > 100 {
        if a.dword_7c4d10 == 0 {
            v *= 0.9;
        } else if a.dword_7c4d10 == 1 {
            v *= 0.95;
        }
        if a.dword_82651c == 2 {
            v *= 1.05;
        }
    }
    v *= a.sub40d650;
    if a.a1680 > 0 {
        v *= 1.3;
    }
    if a.flags505 & 2 != 0 && a.a2048 == 1 {
        let diff = a.a248 - a.leader248;
        if (a.flags504 as i8) >= 0 {
            if diff > -8 && diff < 20 {
                let lane_abs = (a.a2042 >> 16).abs();
                v *= if lane_abs <= 10 {
                    if lane_abs <= 5 {
                        1.2
                    } else {
                        1.3
                    }
                } else {
                    1.4
                };
            } else {
                v *= 1.5;
            }
        } else {
            v *= 1.15;
        }
    }
    if a.flags504 & 0x10 != 0 && idx < 2 {
        v = v.min(12.0);
    }
    if a.flags504 & 8 != 0 && a.flags505 & 2 == 0 {
        if a.sub40a140 == 0 {
            v *= 0.98;
        } else if a.sub40a140 == 1 {
            v *= 0.99;
        }
    }
    if (a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2) && a.flags505 & 2 == 0 {
        let avg = (a.a560 + a.a564) * 0.5;
        v *= 1.0 - avg * 0.25;
        v *= 1.0 - a.a57c * 0.25;
        v *= 1.0 - a.a578 * 0.1;
    }
    if a.flags504 & 1 != 0 {
        let center = a.table184 - 0.5;
        let var18 = -a.a50 * 2.0;
        let clamped = (var18 - center).abs().clamp(0.0, 0.1);
        let var14 = var18.abs() * clamped;
        v *= 1.0 - var14 * a.table20c as f32;
    }
    let _ = a.table1fc;
    (v, 0)
}

// ---------------------------------------------------------------------------
// sub_40E610 - steering slip / lateral state update
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub40e610Input {
    pub flags1449: u8,
    pub flags505: u8,
    pub a2048: i32,
    pub dword_7c4cf0: i32,
    pub dword_7c4cd4: i32,
    pub a43c: f32,
    pub a81c: f32,
    pub a818: f32,
    pub a828: f32,
    pub a19c: f32,
    pub a444: f32,
    pub a824: f32,
    pub a804: f32,
    pub a820: f32,
    pub a2084: f32,
    pub a558: f32,
    pub a55c: f32,
    pub a568: f32,
    pub a56c: f32,
    pub a50: f32,
    pub table1fc: f32,
    pub table200: f32,
    pub g_5ccb30: f32,
    pub d_5cca4c: f32,
    pub d_5cca50: f32,
    pub d_5cca54: f32,
    pub d_5cca58: f32,
    pub d_5cca5c: f32,
    pub d_5cca60: f32,
    pub d_5cca64: f32,
    pub d_5cca68: f32,
    pub d_5cca6c: f32,
    pub d_5cca70: f32,
    pub d_5cca74: f32,
    pub sub40dd90: f32,
    pub sub40d650: f32,
    pub sub40d550: fn(f32) -> f32,
    pub sub40d910: fn() -> f32,
}

impl Default for Sub40e610Input {
    fn default() -> Self {
        Self {
            flags1449: 0,
            flags505: 0,
            a2048: 0,
            dword_7c4cf0: 0,
            dword_7c4cd4: 0,
            a43c: 0.0,
            a81c: 0.0,
            a818: 0.0,
            a828: 0.0,
            a19c: 0.0,
            a444: 0.0,
            a824: 0.0,
            a804: 0.0,
            a820: 0.0,
            a2084: 0.0,
            a558: 0.0,
            a55c: 0.0,
            a568: 0.0,
            a56c: 0.0,
            a50: 0.0,
            table1fc: 0.0,
            table200: 0.0,
            g_5ccb30: 0.0,
            d_5cca4c: 0.0,
            d_5cca50: 0.0,
            d_5cca54: 0.0,
            d_5cca58: 0.0,
            d_5cca5c: 0.0,
            d_5cca60: 0.0,
            d_5cca64: 0.0,
            d_5cca68: 0.0,
            d_5cca6c: 0.0,
            d_5cca70: 0.0,
            d_5cca74: 0.0,
            sub40dd90: 0.0,
            sub40d650: 0.0,
            sub40d550: |_| 0.0,
            sub40d910: || 0.0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub40e610Trace {
    pub a1296: u32,
    pub a1300: u32,
    pub a732: u32,
    pub a736: u32,
    pub a740: u32,
    pub g5ccb3c: f32,
    pub g5ccb40: u32,
    pub g5ccb44: f32,
    pub v45: i32,
    pub var_5c: f32,
    pub var_1c: f32,
}

fn sin_turns(x: f32) -> f32 {
    (x * 6.2831855f32).sin()
}

/// `sub_40E610`: orientation sign `v45`, the `40DD90` query, the clamps
/// around `5CCA5C/60`, the `818-828` and `19C` clamps, the `824` threshold
/// widening of `2C/24`, the `444` clamp `20`, the gain `1+pitch*0.0015`
/// (10.0 in the special mode), `81C<1` scaling, signed `1C`, `4C`, the
/// `40D910`/`40D550` decision and its `5C` sign handling, the
/// `2084>1091505331 && 5C>0` slip term with sin/scale chain, the `43C<0`
/// sign flip, the 0.15/0.5 output fields, the zero clears and the five
/// globals at the end.
pub fn sub_40e610_upgrade(a: &Sub40e610Input) -> Sub40e610Trace {
    let v45: i32 = if a.dword_7c4cf0 != i32::from((a.flags1449 & 2) != 0) {
        -1
    } else {
        1
    };
    let var_14 = a.sub40dd90;
    let mut var_24 = clamp_sym(-a.g_5ccb30 * a.d_5cca5c, a.d_5cca60);
    let var_50 = a.a818 - a.a828;
    let mut var_2c = clamp_sym(-var_50 * a.d_5cca4c, a.d_5cca50);
    var_2c = clamp_sym(var_2c, (a.a19c * 0.5).abs());
    if a.a824 < a.d_5cca6c {
        var_2c = clamp_sym(var_2c, (a.a824 * a.d_5cca70).abs());
        var_24 = clamp_sym(var_24, (a.a824 * a.d_5cca74).abs());
    }
    let var_20 = clamp_sym(-(a.a444 - var_24) * a.d_5cca68, a.d_5cca64);
    let var_18 = if a.flags505 & 2 != 0 && a.a2048 == 1 {
        10.0
    } else {
        a.a43c * 0.0015 + 1.0
    };
    let mut var_10 = a.d_5cca54 * var_18;
    let mut var_40 = a.d_5cca58 * var_18;
    if a.a81c < 1.0 {
        var_10 *= a.a81c;
        var_40 *= a.a81c;
    }
    let var_28 = var_14 - var_2c;
    let mut var_1c = (-v45 as f32) * var_28 * var_40;
    var_1c = clamp_sym(var_1c, var_10);
    var_1c *= 1.0;
    let var_4c = (v45 as f32) * a.a804 - (v45 as f32) * a.a820;
    let mut var_5c = if var_4c > 0.0 {
        (a.sub40d910)()
    } else {
        -(a.sub40d550)(var_4c)
    };
    let v80_is_set = var_5c < 0.0;
    let special = a.flags505 & 2 != 0 && a.a2048 == 1;
    let mut logged_slip = None;
    if !special && a.a2084 > 1091505331.0 && var_5c > 0.0 {
        let var_38 = a.sub40d650;
        let v4 = -a.table1fc;
        let arg = (0.5 * a.g_5ccb30).abs();
        let mut var_34 = sin_turns(arg) * var_38 * v4 * 4.0 * 0.8 * a.table200;
        if a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2 {
            let mut var_30 = (a.a558 + a.a55c + a.a568 + a.a56c) * 0.25;
            var_30 *= 0.25;
            var_34 *= 1.0 + var_30;
        }
        if var_34 < 0.0 {
            logged_slip = Some(var_34);
            var_5c += var_34;
        }
    }
    if !special {
        if a.a43c < 0.0 {
            var_5c = -var_5c;
        }
        var_5c *= 1.0;
    }
    let var_3c = var_14.abs() + (-7.0);
    let (a1296, a1300) = if var_3c > 0.0 {
        (
            (var_3c * 0.15f32).to_bits(),
            if v80_is_set {
                (var_3c * 0.5f32).to_bits()
            } else {
                0
            },
        )
    } else {
        (0, 0)
    };
    let _ = logged_slip;
    Sub40e610Trace {
        a1296,
        a1300,
        a732: 0,
        a736: var_20.to_bits(),
        a740: 0,
        g5ccb3c: (v45 as f32) * var_1c,
        g5ccb40: 0,
        g5ccb44: (v45 as f32) * var_5c,
        v45,
        var_5c,
        var_1c,
    }
}

// ---------------------------------------------------------------------------
// sub_404CC0 - main driving state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub404cc0State {
    pub preflight: bool,
    pub state: i32,
    pub stored: i32,
    pub flags1449: u8,
    pub flags1732: u8,
    pub flags1733: u8,
    pub further_409550: bool,
    pub e403e80: bool,
    pub e404360: bool,
    pub e4041e0: bool,
    pub e402400: bool,
    pub e402a70: bool,
    pub e404740: bool,
    pub e41e6b0: bool,
    pub e4043a0: bool,
    pub e404120: bool,
    pub e4040a0: bool,
    pub f2084: f32,
    pub f128: f32,
    pub word420: u16,
    pub byte5: u8,
    pub racer1456_present: bool,
    pub racer1456_pos: i32,
    pub racer1456_flags1449: u8,
    pub racer1460_present: bool,
    pub racer1460_timeout: i32,
    pub node_kind: u8,
    pub node_word2: u16,
    pub node_word4: u16,
    pub dword_7c4cf0: i32,
    pub limit: i32,
    pub timer_853b5c: i32,
    pub f1760: i32,
    pub f2052: i32,
    pub f2104: i32,
    pub f1772: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub404cc0Trace {
    pub state: i32,
    pub stored: i32,
    pub flags1732: u8,
    pub flags1733: u8,
    pub f2052: i32,
    pub f2104: i32,
    pub f1772: i32,
    pub node_word2: u16,
    pub node_word4: u16,
    pub byte5: u8,
    pub calls: Vec<&'static str>,
}

/// `sub_404CC0`: the full switch on `a1[1724]` (cases 1..11 plus the default
/// reset), after the `41BC40` preflight and the common prelude calls.  Every
/// branch predicate is supplied by the input state so the test can exercise
/// each decompiled transition, early return and the shared `LABEL_6` /
/// `LABEL_93` tails.
pub fn sub_404cc0_upgrade(s: &mut Sub404cc0State, c: &mut Vec<&'static str>) -> Sub404cc0Trace {
    let mut call = |name: &'static str| c.push(name);
    if !s.preflight {
        return Sub404cc0Trace {
            state: s.state,
            stored: s.stored,
            flags1732: s.flags1732,
            flags1733: s.flags1733,
            f2052: s.f2052,
            f2104: s.f2104,
            f1772: s.f1772,
            node_word2: s.node_word2,
            node_word4: s.node_word4,
            byte5: s.byte5,
            calls: c.clone(),
        };
    }
    call("41BC40");
    call("memset");
    s.flags1449 &= 0xF3;
    call("41AC70");
    call("403A30");
    s.flags1733 &= !4;
    call("403D90");
    if s.further_409550 {
        call("4047A0");
    }
    let mut goto93 = false;
    match s.state {
        1 => {
            label_6(s, &mut call);
        }
        2 => {
            call("401670(1.19,0)");
            call("41AFD0");
            call("418130");
            call("41B020");
            call("41BB10");
            if s.e403e80 {
                s.state = 6;
            }
            if s.e404360 {
                s.flags1732 &= !0x20;
            } else if s.flags1732 & 0x20 == 0 {
                call("403290");
                s.flags1732 |= 0x20;
            }
        }
        3 => {
            call("41AFD0");
            call("401670(0,17.881201)");
            call("41A6B0");
            call("41A5C0");
            call("41A950");
            call("41AB40");
            call("41BB10");
            if s.e403e80 {
                s.state = 6;
            } else if s.f2084 <= 17.8812 && s.e41e6b0 {
                call("4031B0");
                s.state = s.stored;
            }
            goto93 = true;
        }
        4 => {
            call("41AFD0");
            call("401670(0,6.5)");
            call("403C50");
            call("41A6B0");
            call("41A5C0");
            call("41A950");
            call("41AB40");
            call("41BB10");
            if s.e4041e0 {
                s.state = 5;
            } else if s.e403e80 {
                s.state = 6;
            }
            goto93 = true;
        }
        5 => {
            call("41AFD0");
            s.f2052 = 0;
            call("419880");
            if s.node_kind == 5 {
                call("403CD0");
            }
            if s.e403e80 {
                s.state = 6;
            } else if !s.e4041e0 {
                s.state = 4;
            }
        }
        6 => {
            call("41AFD0");
            call("401810");
            if s.e402400 {
                s.state = 8;
                call("402050");
                goto93 = true;
            } else if s.e402a70 {
                call("401C90");
                s.state = 1;
                call("4038F0");
            } else {
                call("4032F0");
                call("402C40");
                call("401710");
                call("41B020");
                call("402FB0");
                call("41BB10");
                call("404680");
                goto93 = true;
            }
        }
        7 => {
            call("41AFD0");
            call("401810");
            call("4032F0");
            call("402ED0");
            call("41B020");
            call("41BB10");
            call("402D90(0)");
            call("4038F0");
        }
        8 => {
            s.f2052 = 0;
            call("419880");
            if s.word420 == 0 && s.f128 > 1063675494.0 {
                s.byte5 = 1;
            }
            if s.racer1460_present && s.timer_853b5c > s.racer1460_timeout {
                call("402210");
            }
            if !s.racer1456_present {
                call("409600(13)");
                s.state = 1;
                s.byte5 = 0;
            }
        }
        9 => {
            call("401670(2,0)");
            call("41AFD0");
            call("418130");
            call("41B020");
            call("41BB10");
            if s.node_kind == 7 && s.racer1456_present {
                let cond = s.dword_7c4cf0 != i32::from((s.racer1456_flags1449 & 2) == 0);
                let delta = if cond { -48 } else { 48 };
                let p = wrap_shift(s.racer1456_pos, delta, s.limit);
                s.node_word2 = p as u16;
                s.node_word4 = 65;
                call("402D90(1)");
            } else if s.e403e80 {
                s.state = 6;
                return snapshot(s, c);
            }
            if s.e404360 {
                s.flags1732 &= !0x10;
                s.f1772 = 1;
                s.state = match s.node_kind {
                    4 => 10,
                    5 => 4,
                    7 => 7,
                    _ => 1,
                };
                call("409600(8)");
            } else {
                call("403290");
                if s.node_kind == 3 {
                    if s.e404120 {
                        call("409600(28)");
                    } else if s.e4040a0 {
                        call("409600(27)");
                    }
                }
            }
            goto93 = true;
        }
        10 => {
            s.flags1733 |= 4;
            if s.e4043a0 {
                s.f2052 = 0;
                call("419880");
                call("419880");
                call("409600(19)");
            } else {
                call("401670(0,6.5)");
                call("403290");
                call("404650");
            }
            call("41AFD0");
            call("41BB10");
            if s.e403e80 {
                s.state = 6;
            }
            goto93 = true;
        }
        11 => {
            if s.racer1460_present {
                call("401C90");
            }
            s.f2052 = 0;
            call("419880");
            s.f2104 = 0;
            if s.f1760 != 0 && s.timer_853b5c > s.f1760 {
                call("448FC0");
                s.state = 5;
            }
        }
        _ => {
            s.state = 1;
            s.stored = 1;
            label_6(s, &mut call);
        }
    }
    if goto93 {
        call("4038F0");
    }
    snapshot(s, c)
}

fn snapshot(s: &Sub404cc0State, c: &[&'static str]) -> Sub404cc0Trace {
    Sub404cc0Trace {
        state: s.state,
        stored: s.stored,
        flags1732: s.flags1732,
        flags1733: s.flags1733,
        f2052: s.f2052,
        f2104: s.f2104,
        f1772: s.f1772,
        node_word2: s.node_word2,
        node_word4: s.node_word4,
        byte5: s.byte5,
        calls: c.to_vec(),
    }
}

fn label_6(s: &mut Sub404cc0State, call: &mut impl FnMut(&'static str)) {
    call("401670(1.19,0)");
    call("41AFD0");
    call("418130");
    call("41B020");
    call("41BB10");
    if s.e403e80 {
        s.state = 6;
    }
    call("404740");
    if s.e404740 {
        s.state = 4;
    }
}

// ---------------------------------------------------------------------------
// __InitAccessH__0 (legacy non-sub row)
// ---------------------------------------------------------------------------

/// Result of the legacy handle allocator plus the lock/unlock breadcrumbs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitAccessHTrace {
    pub index: usize,
    pub grew: bool,
    pub lock_calls: usize,
    pub unlock_calls: usize,
}

/// `__InitAccessH__0` at 0x00569624 (called through the `j___InitAccessH__0`
/// thunk at 0x00560B08 and `_InitAccessH_` at 0x00577D58): calls the lock
/// trampoline `*0x5C5F80`, scans the existing slots for the first null entry,
/// fills it and returns that slot index after `*0x5C5F84`; when no slot is
/// free it reallocates `(count+1)*4` bytes via `sub_574810`, appends the
/// handle at index count, increments the count, unlocks and returns count-1.
pub fn init_access_h0_upgrade(slots: &mut Vec<u32>, handle: u32) -> InitAccessHTrace {
    let mut lock_calls = 1;
    let mut unlock_calls = 0;
    let mut grew = false;
    let index = if let Some(index) = slots.iter().position(|&v| v == 0) {
        slots[index] = handle;
        index
    } else {
        grew = true;
        let index = slots.len();
        slots.push(handle);
        index
    };
    unlock_calls += 1;
    let _ = &mut lock_calls;
    InitAccessHTrace {
        index,
        grew,
        lock_calls,
        unlock_calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps * (1.0 + a.abs().max(b.abs()))
    }

    #[test]
    fn retail_align_upgrade54_sub_407180_cases() {
        let mut st = 0i32;
        let mut w1 = 7u16;
        let mut w2 = 8u16;
        let mut n8 = 9i32;
        let t = sub_407180_upgrade(
            &mut st,
            0,
            [3.0, 4.0],
            3,
            &mut w1,
            &mut w2,
            &mut n8,
            100,
            0,
            0.0,
            0.0,
            0,
            0,
            1087,
            || false,
        );
        assert_eq!((t.state, w1, w2, n8), (3, 7, 8, 0));

        // normal direction: (flags&2)==0 => 1, dword_7c4cf0=0 differs => reverse.
        st = 0;
        w1 = 0;
        w2 = 0;
        let t = sub_407180_upgrade(
            &mut st,
            1,
            [300.0, 400.0],
            4,
            &mut w1,
            &mut w2,
            &mut n8,
            100,
            0,
            0.0,
            0.0,
            0,
            0,
            1087,
            || false,
        );
        assert_eq!((t.state, w1, w2), (4, 89, 22));
        // same without reverse, and a1[204]==0 adds 3.0 before the span.
        st = 0;
        let t = sub_407180_upgrade(
            &mut st,
            0,
            [300.0, 400.0],
            4,
            &mut w1,
            &mut w2,
            &mut n8,
            100,
            2,
            0.0,
            0.0,
            0,
            0,
            1087,
            || true,
        );
        assert_eq!((t.state, w1, w2), (3, 117, 35));
        let t = sub_407180_upgrade(
            &mut st,
            0,
            [300.0, 400.0],
            4,
            &mut w1,
            &mut w2,
            &mut n8,
            0,
            0,
            0.0,
            0.0,
            0,
            0,
            1087,
            || false,
        );
        assert_eq!(w1, 1070);
        assert_eq!(w2, 35);
        assert_eq!(t.calls, vec!["4059A0"]);

        // kind 5: mode 1 writes 1.5*v25, halves v25 when speed>0 and wraps.
        st = 3;
        let t = sub_407180_upgrade(
            &mut st,
            0,
            [300.0, 400.0],
            5,
            &mut w1,
            &mut w2,
            &mut n8,
            100,
            2,
            10.0,
            1.0,
            0,
            1,
            1087,
            || false,
        );
        assert_eq!((t.state, w1, w2), (4, 107, 22));
        assert_eq!(t.calls, vec!["409300", "4059A0"]);
        // mode 0 copies the position and stores v25 in word2.
        st = 3;
        let t = sub_407180_upgrade(
            &mut st,
            0,
            [300.0, 400.0],
            5,
            &mut w1,
            &mut w2,
            &mut n8,
            900,
            0,
            10.0,
            0.0,
            0,
            0,
            1087,
            || true,
        );
        assert_eq!((t.state, w1, w2), (3, 900, 15));
    }

    fn voice_base() -> Sub405a00Input {
        Sub405a00Input {
            actor_present: true,
            timer_5cbc3c: 0,
            context_flags496: 1,
            actor_speed128: 0.0,
            actor_word420: 0,
            has_41df60: true,
            identity_old: 0x0000_2211,
            identity_out: 0x1122_3344,
            actor_health2084: 50.0,
            actor_field1524: 0,
            table_count: 0,
            table_field40: 0,
            table: vec![],
            others: vec![],
            dword_7c4cf8: 0,
            dword_7c4cf0: 0,
            actor_pos248: 0,
            ring: vec![],
        }
    }

    #[test]
    fn retail_align_upgrade54_sub_405a00_event_chain() {
        let base = voice_base();
        let mut events = Vec::new();
        let t = sub_405a00_upgrade(
            &base,
            |code| {
                events.push(code);
                0
            },
            |_| false,
        );
        assert_eq!(t.events, vec![7, 3, 14]);
        assert_eq!(t.cleared, vec!["5CBD14"]);
        let mut two_clears = voice_base();
        two_clears.has_41df60 = false;
        assert_eq!(
            sub_405a00_upgrade(&two_clears, |_| 0, |_| false).cleared,
            vec!["5CBD14", "5CBD0C"]
        );
        assert_eq!(t.identity_written, None);

        // identity rotation and write-back
        let mut ident = voice_base();
        ident.identity_old = 0;
        let t = sub_405a00_upgrade(&ident, |_| 0, |_| false);
        assert!(t.events.contains(&1));
        assert_eq!(t.identity_written, Some(0x442211));

        // a nonzero sub_4094D0 result is overwritten by later chain calls;
        // when every emit is nonzero the chain stops before the nearest scan.
        let t = sub_405a00_upgrade(&base, |_| 1, |_| false);
        assert_eq!(t.events, vec![7, 3, 14]);
        assert_eq!(t.nearest, None);

        // nearest table: 6, 10 (table_field40>2), 11; then ring wrap 16
        let mut near = voice_base();
        near.table_count = 1;
        near.table = vec![Sub405a00TableEntry {
            distance: 50.0,
            pointer_nonzero: true,
            flags1732: 0x40,
            health2084: 5.0,
        }];
        near.table_field40 = 3;
        near.dword_7c4cf8 = 1;
        near.ring = vec![Sub405a00Ring { kind: 1, pos: 2 }];
        let t = sub_405a00_upgrade(&near, |_| 0, |pos| pos == 7);
        assert_eq!(t.events, vec![7, 3, 14, 6, 10, 11, 16]);
        assert_eq!(t.nearest, Some(0));
        assert_eq!(t.ring_checks, vec![(7, true)]);

        // no table entry: other cars at distance<60 emit 13
        let mut far = voice_base();
        far.others = vec![(10.0, 50.0, false), (0.0, 50.0, true)];
        let t = sub_405a00_upgrade(&far, |_| 0, |_| false);
        assert_eq!(t.events, vec![7, 3, 14, 13]);

        // 190.0 gate and missing actor produce no side effects
        let mut gated = voice_base();
        gated.timer_5cbc3c = 0x433e_0000;
        assert!(sub_405a00_upgrade(&gated, |_| 0, |_| false)
            .events
            .is_empty());
        let mut absent = voice_base();
        absent.actor_present = false;
        assert!(sub_405a00_upgrade(&absent, |_| 0, |_| false)
            .events
            .is_empty());
    }

    #[test]
    fn retail_align_upgrade54_sub_40ae70_scores_and_forced() {
        let actor = Sub40ae70Actor {
            pos: [1.0, 2.0, 3.0],
            vec52: [4.0, 5.0, 6.0],
            vec76: [10.0, 10.0, 10.0],
            flags504: 1,
            field2352: 1,
            field2356: 1,
            field2360: 1,
            ..Default::default()
        };
        let t = sub_40ae70_upgrade(&actor, [0.0; 3], &[]);
        assert!(t.forced);
        assert_eq!(t.target, [9.0, 12.0, 15.0]);
        // odd parity uses 853B5C bit 5 for the sign of the vertical term
        let odd = Sub40ae70Actor {
            mode_parity: 1,
            timer_853b5c: 0x20,
            ..actor.clone()
        };
        assert_eq!(
            sub_40ae70_upgrade(&odd, [0.0; 3], &[]).target,
            [-7.0, -8.0, -9.0]
        );
        let even = Sub40ae70Actor {
            mode_parity: 0,
            field2360: 0,
            ..actor.clone()
        };
        assert_eq!(
            sub_40ae70_upgrade(&even, [0.0; 3], &[]).target,
            [-7.0, -8.0, -9.0]
        );

        let mut a = Sub40ae70Actor {
            pos: [0.0; 3],
            vec76: [1.0, 0.0, 0.0],
            ..Default::default()
        };
        a.flags504 = 0;
        let cands = vec![
            Sub40ae70Candidate {
                pos: [0.0, 10.0, 0.0],
                alive: 1,
                field128: 1.0,
                ..Default::default()
            },
            Sub40ae70Candidate {
                pos: [-20.0, 0.0, 0.0],
                alive: 1,
                flags504: 0x10,
                field128: 0.25,
                field2348: 1,
                field1732: -1,
                ..Default::default()
            },
            Sub40ae70Candidate {
                pos: [50.0, 0.0, 0.0],
                alive: 1,
                ..Default::default()
            },
        ];
        let t = sub_40ae70_upgrade(&a, [0.0; 3], &cands);
        assert!(t.has_target && !t.forced);
        assert_eq!(t.target, [-20.0, 0.0, 0.0]);
        assert_eq!(t.score, 140);

        // actor field2084 > 3.0 adds field20 to the base position
        a.field2084 = 4.0;
        let none = sub_40ae70_upgrade(&a, [7.0, 8.0, 9.0], &[]);
        assert_eq!(none.target, [7.0, 8.0, 9.0]);
        assert!(!none.has_target);
        assert_eq!(none.score, 0);
    }

    #[test]
    fn retail_align_upgrade54_sub_40d6b0_matrix_and_damping() {
        let m = [[0.0f32, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let ident = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(sub_40d6b0_upgrade(1091505332, [1.0, 2.0, 3.0], m, 0.0, 0.0, 0.0, 1.0).is_none());
        let unchanged = sub_40d6b0_upgrade(0, [1.0, 2.0, 3.0], ident, 0.0, 0.0, 0.0, 1.0).unwrap();
        assert_eq!(unchanged, [1.0, 2.0, 3.0]);
        let rotated = sub_40d6b0_upgrade(0, [1.0, 0.0, 0.0], m, 0.0, 0.0, 0.0, 1.0).unwrap();
        assert_eq!(rotated, [1.0, 0.0, 0.0]);
        let damped = sub_40d6b0_upgrade(0, [0.0, 0.0, 1.0], ident, 0.1, 0.1, 0.2, 1.0).unwrap();
        let ratio = 0.2 / (6.2831855 * 0.5);
        assert!(near(damped[2], ratio, 1e-5));
        // |43c| = 0.1 < |434| = 0.2 and the 3-vector length is below 2.0
        let ratio2 = 0.1 / (6.2831855 * 0.5);
        let damped2 = sub_40d6b0_upgrade(0, [0.0, 0.0, 1.0], ident, 0.2, 0.0, 0.1, 1.0).unwrap();
        assert!(near(damped2[2], ratio2, 1e-5));
        // length 3.0 > 2.0 disables the second branch
        let nodamp = sub_40d6b0_upgrade(0, [0.0, 0.0, 1.0], ident, 0.2, 3.0, 0.1, 1.0).unwrap();
        assert_eq!(nodamp, [0.0, 0.0, 1.0]);
        // factor smaller than |43c| disables damping
        let small = sub_40d6b0_upgrade(0, [0.0, 0.0, 1.0], ident, 0.1, 0.1, 0.2, 0.01).unwrap();
        assert_eq!(small, [0.0, 0.0, 1.0]);
    }

    fn d910_input() -> Sub40d910Input {
        Sub40d910Input {
            table180: 10.0,
            a824: 5.0,
            speed_table: [1.0; 112],
            sub40d650: 2.0,
            table184: 0.5,
            a81c: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn retail_align_upgrade54_sub_40d910_gain_chain() {
        let base = d910_input();
        let (v, b) = sub_40d910_upgrade(&base);
        assert_eq!((v, b), (2.0, 0));

        let mut over = base.clone();
        over.a824 = 20.0;
        assert!(near(sub_40d910_upgrade(&over).0, -0.2, 1e-6));

        let mut boosted = base.clone();
        boosted.a244 = 101;
        boosted.dword_7c4d10 = 0;
        boosted.dword_82651c = 2;
        boosted.a1680 = 1;
        let (v, _) = sub_40d910_upgrade(&boosted);
        assert!(near(v, 2.0 * 0.9 * 1.05 * 1.3, 1e-6));

        let mut player = base.clone();
        player.flags505 = 2;
        player.flags504 = 1;
        player.a2048 = 1;
        player.a248 = 100;
        player.leader248 = 95;
        player.a2042 = 3 << 16;
        let (v, _) = sub_40d910_upgrade(&player);
        assert!(near(v, 2.0 * 1.2, 1e-6));
        player.a2042 = 11 << 16;
        let (v, _) = sub_40d910_upgrade(&player);
        assert!(near(v, 2.0 * 1.4, 1e-6));
        player.leader248 = 100;
        player.a248 = 200;
        let (v, _) = sub_40d910_upgrade(&player);
        assert!(near(v, 2.0 * 1.5, 1e-6));

        // early-zero returns: grip over the player limit and limit*81C < grip
        let mut early = d910_input();
        early.flags505 = 2;
        early.flags504 = 1;
        early.a824 = 11.0;
        assert_eq!(sub_40d910_upgrade(&early).0, 0.0);
        let mut early2 = d910_input();
        early2.flags504 = 1;
        early2.a81c = 0.5;
        early2.a824 = 6.0;
        assert_eq!(sub_40d910_upgrade(&early2).0, 0.0);

        // 0.98/0.99 assist and the three noise factors
        let mut noise = d910_input();
        noise.sub40d650 = 1.0;
        noise.flags504 = 8;
        noise.dword_7c4cd4 = 0;
        noise.sub40a140 = 1;
        noise.flags505 = 0;
        noise.a560 = 4.0;
        noise.a57c = 0.4;
        noise.a578 = 2.0;
        let (v, _) = sub_40d910_upgrade(&noise);
        let expected = 0.99 * (1.0 - 0.5) * (1.0 - 0.1) * (1.0 - 0.2);
        assert!(near(v, expected, 1e-6));
        // 0x10 cap at 12.0 for the first two speed-table entries
        let mut cap = d910_input();
        cap.a824 = 1.5;
        cap.speed_table[1] = 100.0;
        cap.flags504 = 0x10;
        let (v, _) = sub_40d910_upgrade(&cap);
        assert_eq!(v, 12.0);
    }

    fn e610_base() -> Sub40e610Input {
        let mut a = Sub40e610Input::default();
        a.flags1449 = 0;
        a.dword_7c4cf0 = 0;
        a.dword_7c4cd4 = 1;
        a.a43c = 200.0;
        a.a81c = 1.0;
        a.a818 = 10.0;
        a.a828 = 4.0;
        a.a19c = 20.0;
        a.a444 = 0.0;
        a.a824 = 50.0;
        a.a804 = 3.0;
        a.a820 = 1.0;
        a.a2084 = 0.0;
        a.table1fc = 1.0;
        a.table200 = 1.0;
        a.g_5ccb30 = 2.0;
        a.d_5cca4c = 2.0;
        a.d_5cca50 = 100.0;
        a.d_5cca54 = 2.0;
        a.d_5cca58 = 4.0;
        a.d_5cca5c = 1.5;
        a.d_5cca60 = 100.0;
        a.d_5cca64 = 100.0;
        a.d_5cca68 = 1.0;
        a.d_5cca6c = 100.0;
        a.d_5cca70 = 2.0;
        a.d_5cca74 = 0.05;
        a.sub40dd90 = 5.0;
        a.sub40d650 = 1.0;
        a.sub40d550 = |_| 0.0;
        a.sub40d910 = || 3.0;
        a
    }

    #[test]
    fn retail_align_upgrade54_sub_40e610_clamps_and_outputs() {
        let a = e610_base();
        let t = sub_40e610_upgrade(&a);
        assert_eq!(t.v45, 1);
        assert!(near(t.var_1c, -2.6, 1e-6));
        assert!(near(t.var_5c, 3.0, 1e-6));
        assert!(near(t.g5ccb3c, -2.6, 1e-6));
        assert!(near(t.g5ccb44, 3.0, 1e-6));
        assert_eq!(t.a736, (-2.5f32).to_bits());
        assert_eq!(
            (t.a1296, t.a1300, t.a732, t.a740, t.g5ccb40),
            (0, 0, 0, 0, 0)
        );

        // negative 5C sets v80, positive var3c writes 0.15/0.5 fields
        let mut neg = e610_base();
        neg.sub40dd90 = 10.0;
        neg.sub40d910 = || -50.0;
        let t = sub_40e610_upgrade(&neg);
        assert!(t.var_5c < 0.0);
        assert!(near(f32::from_bits(t.a1296), 3.0 * 0.15, 1e-6));
        assert!(near(f32::from_bits(t.a1300), 3.0 * 0.5, 1e-6));

        // slip block: 2084>1091505331, 5C>0, sin/table chain yields negative
        // var34 that is added; a43c<0 then flips the final 5C sign.
        let mut slip = e610_base();
        slip.a2084 = 2.0e9;
        slip.a43c = -100.0;
        slip.sub40dd90 = 5.0;
        slip.sub40d910 = || 50.0;
        slip.sub40d650 = 1.0;
        slip.table1fc = 1.0;
        slip.table200 = 1.0;
        slip.d_5cca5c = 1.0;
        let t = sub_40e610_upgrade(&slip);
        let var_34 = (0.5f32 * 2.0 * 6.2831855).sin() * -1.0 * 4.0 * 0.8;
        let expected = -(50.0 + var_34);
        assert!(
            near(t.var_5c, expected, 1e-5),
            "{} vs {}",
            t.var_5c,
            expected
        );

        // special player mode uses gain 10.0 and skips the sign flip
        let mut special = e610_base();
        special.flags505 = 2;
        special.a2048 = 1;
        special.sub40d910 = || -7.0;
        let t = sub_40e610_upgrade(&special);
        assert!(near(t.var_5c, -7.0, 1e-6));
    }

    fn c0_base() -> Sub404cc0State {
        Sub404cc0State {
            preflight: true,
            ..Default::default()
        }
    }

    #[test]
    fn retail_align_upgrade54_sub_404cc0_state_machine() {
        let mut no = c0_base();
        no.preflight = false;
        no.state = 5;
        let mut calls = Vec::new();
        assert_eq!(sub_404cc0_upgrade(&mut no, &mut calls).state, 5);
        assert!(calls.is_empty());

        let mut s = c0_base();
        s.state = 2;
        s.e403e80 = true;
        s.e404360 = true;
        s.flags1732 = 0xff;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!((t.state, t.flags1732), (6, 0xdf));
        assert_eq!(calls[0], "41BC40");
        let mut s2 = c0_base();
        s2.state = 2;
        let mut calls2 = Vec::new();
        let t2 = sub_404cc0_upgrade(&mut s2, &mut calls2);
        assert_eq!((t2.state, t2.flags1732), (2, 0x20));
        assert!(calls2.contains(&"403290"));
        assert!(calls.contains(&"418130"));

        let mut s = c0_base();
        s.state = 3;
        s.f2084 = 10.0;
        s.e41e6b0 = true;
        s.stored = 7;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 7);
        assert!(calls.contains(&"4031B0"));
        assert_eq!(calls.last(), Some(&"4038F0"));

        let mut s = c0_base();
        s.state = 4;
        s.e4041e0 = true;
        let mut calls = Vec::new();
        assert_eq!(sub_404cc0_upgrade(&mut s, &mut calls).state, 5);
        let mut s = c0_base();
        s.state = 4;
        s.e403e80 = true;
        let mut calls = Vec::new();
        assert_eq!(sub_404cc0_upgrade(&mut s, &mut calls).state, 6);

        let mut s = c0_base();
        s.state = 5;
        s.node_kind = 5;
        s.e403e80 = true;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 6);
        assert!(calls.contains(&"403CD0"));
        assert!(!calls.contains(&"4038F0"));
        let mut s = c0_base();
        s.state = 5;
        let mut calls = Vec::new();
        assert_eq!(sub_404cc0_upgrade(&mut s, &mut calls).state, 4);

        let mut s = c0_base();
        s.state = 6;
        s.e402400 = true;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 8);
        assert!(calls.contains(&"402050") && calls.contains(&"4038F0"));
        let mut s = c0_base();
        s.state = 6;
        s.e402a70 = true;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 1);
        assert!(calls.contains(&"401C90"));
        assert_eq!(calls.last(), Some(&"4038F0"));
        let mut s = c0_base();
        s.state = 6;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 6);
        assert!(calls.contains(&"404680") && calls.contains(&"4038F0"));

        let mut s = c0_base();
        s.state = 7;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 7);
        assert_eq!(&calls[calls.len() - 2..], &["402D90(0)", "4038F0"]);

        let mut s = c0_base();
        s.state = 8;
        s.f128 = 2.0;
        s.racer1460_present = true;
        s.racer1460_timeout = 5;
        s.timer_853b5c = 10;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!((t.state, t.byte5), (1, 0));
        assert!(calls.contains(&"402210") && calls.contains(&"409600(13)"));

        for (kind, next) in [(4u8, 10i32), (5u8, 4), (7u8, 7), (3u8, 1)] {
            let mut s = c0_base();
            s.state = 9;
            s.node_kind = kind;
            s.racer1456_present = true;
            s.racer1456_pos = 100;
            s.racer1456_flags1449 = 2;
            s.dword_7c4cf0 = 0;
            s.limit = 1087;
            s.e404360 = true;
            let mut calls = Vec::new();
            let t = sub_404cc0_upgrade(&mut s, &mut calls);
            assert_eq!(t.state, next);
            assert!(calls.contains(&"409600(8)"));
            assert_eq!(calls.last(), Some(&"4038F0"));
            if kind == 7 {
                assert_eq!((t.node_word2, t.node_word4), (148, 65));
                assert_eq!(t.f1772, 1);
            }
        }
        let mut s = c0_base();
        s.state = 9;
        s.racer1456_present = true;
        s.racer1456_pos = 0;
        s.racer1456_flags1449 = 0;
        s.dword_7c4cf0 = 0;
        s.limit = 1087;
        s.node_kind = 7;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!((t.node_word2, t.node_word4), (1039, 65));
        assert!(!calls.contains(&"409600(8)"));
        for (flag120, flag0a0, wanted) in [
            (true, false, Some("409600(28)")),
            (false, true, Some("409600(27)")),
            (false, false, None),
        ] {
            let mut s = c0_base();
            s.state = 9;
            s.node_kind = 3;
            s.e404120 = flag120;
            s.e4040a0 = flag0a0;
            let mut calls = Vec::new();
            let t = sub_404cc0_upgrade(&mut s, &mut calls);
            assert_eq!(t.state, 9);
            assert_eq!(calls.iter().any(|c| Some(*c) == wanted), wanted.is_some());
            assert_eq!(calls.last(), Some(&"4038F0"));
        }

        let mut s = c0_base();
        s.state = 10;
        s.e4043a0 = true;
        s.e403e80 = true;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!(t.state, 6);
        assert_eq!(t.flags1733, 4);
        assert_eq!(calls.iter().filter(|c| **c == "419880").count(), 2);
        assert!(calls.contains(&"409600(19)") && calls.contains(&"4038F0"));
        let mut s = c0_base();
        s.state = 10;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert!(calls.contains(&"401670(0,6.5)") && calls.contains(&"404650"));
        assert_eq!(t.state, 10);

        let mut s = c0_base();
        s.state = 11;
        s.racer1460_present = true;
        s.f1760 = 5;
        s.timer_853b5c = 10;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!((t.state, t.f2052, t.f2104), (5, 0, 0));
        assert!(calls.contains(&"401C90") && calls.contains(&"448FC0"));
        assert!(!calls.contains(&"4038F0"));

        let mut s = c0_base();
        s.state = 99;
        s.e404740 = true;
        let mut calls = Vec::new();
        let t = sub_404cc0_upgrade(&mut s, &mut calls);
        assert_eq!((t.state, t.stored), (4, 1));
        assert!(calls.contains(&"401670(1.19,0)") && calls.contains(&"404740"));
        let mut s = c0_base();
        s.state = 1;
        let mut calls = Vec::new();
        assert_eq!(sub_404cc0_upgrade(&mut s, &mut calls).state, 1);
    }

    #[test]
    fn retail_align_upgrade54_init_access_h_legacy_row() {
        let mut slots = vec![7, 0, 5];
        let t = init_access_h0_upgrade(&mut slots, 9);
        assert_eq!(slots, vec![7, 9, 5]);
        assert_eq!(
            (t.index, t.grew, t.lock_calls, t.unlock_calls),
            (1, false, 1, 1)
        );
        let t = init_access_h0_upgrade(&mut slots, 11);
        assert_eq!(slots, vec![7, 9, 5, 11]);
        assert_eq!((t.index, t.grew), (3, true));
        let mut empty = Vec::new();
        let t = init_access_h0_upgrade(&mut empty, 2);
        assert_eq!((empty, t.index, t.grew), (vec![2], 0, true));
    }
}
