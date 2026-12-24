//! Round 62 group C: full models for `sub_435BD0` and `sub_437770`.
//!
//! Both routines are re-derived from the complete disassembly and the
//! Hex-Rays listing in `re/decompiled/all/`.  Only fields touched by the
//! original code are modelled; external helpers are represented as explicit
//! call events so the register/stack arguments and their results stay visible
//! to tests.

#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// Shared x87-shaped floating point helpers
// ---------------------------------------------------------------------------

/// The original squares each difference in x87 extended precision and only
/// stores the two-term sum as f32.  f64 intermediates make the subtraction
/// and the two products of f32 inputs exact, so the single final cast matches
/// the x87 store for normal test coordinates.
fn sq_dist_xz(x: f32, z: f32, ox: f32, oz: f32) -> f32 {
    let dz = z as f64 - oz as f64;
    let dx = x as f64 - ox as f64;
    (dz * dz + dx * dx) as f32
}

/// The comparison in `sub_437770` is `fld radius; fmul st,st; fcomp dist`.
/// The squared radius stays in x87 precision for the compare, unlike the
/// f32-rounded distance value stored on the stack.
fn radius_covers(radius: f32, sq_distance: f32) -> bool {
    let r = radius as f64;
    r * r >= sq_distance as f64
}

// ---------------------------------------------------------------------------
// sub_435BD0 (0x00435BD0)
// ---------------------------------------------------------------------------

/// Float bit pattern compared (as a signed dword) at `0x435D00`.
pub const SUB435BD0_SQUARED_LIMIT_BITS: u32 = 0x46AF_C800; // 22500.0f32
/// `unk_65A9C0` lives in BSS and is the all-zero default origin vector.
pub const SUB435BD0_DEFAULT_ORIGIN: [f32; 3] = [0.0, 0.0, 0.0];
/// `unk_5B0370`: 36-byte identity matrix used when the a4 argument is null.
pub const SUB435BD0_DEFAULT_FILTER_BITS: [u32; 9] =
    [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];
/// Addresses of the two globals passed to every contact call.
pub const SUB435BD0_TABLE_ADDR: u32 = 0x0065_5BA0;
pub const SUB435BD0_SCRATCH_ADDR: u32 = 0x0065_9250;

/// One actor in the `dword_661A88` list read by the first loop.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub435bd0Actor {
    /// `*(u32 *)(actor + 2316) != 0`.
    pub system_present: bool,
    /// `*(u8 *)(actor + 504)`; bits 0x40 and 0x20 are tested.
    pub flags_504: u8,
    /// `*(u8 *)(actor + 4) != 0`.
    pub alive: bool,
    /// Signed `*(i32 *)(actor + 252)` used by the `sub_4392D0` gate.
    pub slot_252: i32,
    pub x: f32,
    pub z: f32,
    /// Nonzero dwords at +1772 and +1892 gate the first contact system.
    pub system_6ec_present: bool,
    pub system_764_present: bool,
    /// Nonzero dwords at +1524 and +1644 gate the second contact system.
    pub system_5f4_present: bool,
    pub system_66c_present: bool,
}

/// One actor in the `dword_681DD4` list read by the second loop.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub435bd0ContactActor {
    /// `*(u8 *)(actor + 4)`.
    pub alive: bool,
    /// `*(u8 *)(actor + 496)`; only bit 0 is tested.
    pub flags_496: u8,
    /// `*(u32 *)(actor + 668)` points at a sub-object whose +252 dword is
    /// read.  `None` models the zero pointer.
    pub target_slot_252: Option<i32>,
}

/// One row of the 28-byte `unk_655BA0` particle table.  `word_655ba4` and
/// `word_655ba6` are the primary flags; the two RGB triplets are the maxima
/// merged into the target effect's bytes +0x10/+0x11/+0x12.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub435bd0ParticleSlot {
    pub word_655ba4: u16,
    pub word_655ba6: u16,
    /// Bytes at 0x655BB4/5/6 (target offsets +0x10/+0x11/+0x12).
    pub first_rgb: [u8; 3],
    /// Bytes at 0x655BB8/9/A.
    pub second_rgb: [u8; 3],
    /// Index into the effect list addressed by `dword_655BA8[7*i]`.
    pub target: usize,
}

/// Loop bounds taken directly from the three globals.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub435bd0Globals {
    /// `dword_661A60`.
    pub actor_count: i32,
    /// `dword_681DD8`.
    pub contact_count: i32,
    /// `dword_655B9C`; the fast distance window upper bound is this value - 2.
    pub max_sector: i32,
}

/// Selected origin vector and whether the local all-zero default was used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub435bd0OriginChoice {
    pub values: [f32; 3],
    pub used_default: bool,
}

/// Selected 9-dword filter table and whether the identity default was used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub435bd0FilterChoice {
    pub values: [u32; 9],
    pub used_default: bool,
}

/// One external call emitted by the two contact loops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub435bd0Call {
    /// `sub_4337D0(eax=system, [esp+4]=1.0f, [esp+8]=a7)`.
    Sub4337D0 {
        system_addr: u32,
        factor_bits: u32,
        arg7: i32,
    },
    /// `sub_54BB90(eax=count, edx=a5, ecx=a3, ebx=a4, [esp+4]=unk_659250)`.
    Sub54BB90 {
        count: i32,
        a5: i32,
        origin: Sub435bd0OriginChoice,
        filter: Sub435bd0FilterChoice,
        scratch_addr: u32,
    },
    /// `sub_432FE0(eax=system, edx=count, ecx=unk_655BA0, ebx=unk_659250,
    /// [esp+4]=a6)`.
    Sub432FE0 {
        system_addr: u32,
        count: i32,
        table_addr: u32,
        scratch_addr: u32,
        a6: i32,
    },
}

/// Complete result of one `sub_435BD0` invocation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub435bd0Output {
    /// `a2` after the signed 499 clamp (negative values are not clamped).
    pub clamped_count: i32,
    /// Indices of first-list actors that passed both distance gates.
    pub accepted_actors: Vec<usize>,
    /// Indices of second-list actors that passed all gates.
    pub accepted_contacts: Vec<usize>,
    /// `sub_4392D0(eax=slot, edx=scan_index)` calls in order; only emitted for
    /// candidates whose absolute delta lies in `[3, max_sector-2]`.
    pub grid_probe_calls: Vec<(i32, i32)>,
    /// External call trace in exact execution order.
    pub calls: Vec<Sub435bd0Call>,
    /// `eax` at the common epilogue: the terminal `dword_681DD8` loop value.
    pub return_eax: i32,
}

fn choose_origin(origin: Option<[f32; 3]>) -> Sub435bd0OriginChoice {
    match origin {
        Some(values) => Sub435bd0OriginChoice {
            values,
            used_default: false,
        },
        None => Sub435bd0OriginChoice {
            values: SUB435BD0_DEFAULT_ORIGIN,
            used_default: true,
        },
    }
}

fn choose_filter(filter: Option<[u32; 9]>) -> Sub435bd0FilterChoice {
    match filter {
        Some(values) => Sub435bd0FilterChoice {
            values,
            used_default: false,
        },
        None => Sub435bd0FilterChoice {
            values: SUB435BD0_DEFAULT_FILTER_BITS,
            used_default: true,
        },
    }
}

fn apply_max(effect: &mut [u8; 3], rgb: [u8; 3]) {
    for (channel, value) in rgb.into_iter().enumerate() {
        if value > effect[channel] {
            effect[channel] = value;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sub435bd0_burst(
    system_addr: u32,
    both_triplets: bool,
    count: i32,
    origin: Sub435bd0OriginChoice,
    filter: Sub435bd0FilterChoice,
    a5: i32,
    a6: i32,
    a7: i32,
    slots: &[Sub435bd0ParticleSlot],
    effects: &mut [[u8; 3]],
    out: &mut Sub435bd0Output,
) {
    out.calls.push(Sub435bd0Call::Sub4337D0 {
        system_addr,
        factor_bits: 0x3F80_0000,
        arg7: a7,
    });
    out.calls.push(Sub435bd0Call::Sub54BB90 {
        count,
        a5,
        origin,
        filter,
        scratch_addr: SUB435BD0_SCRATCH_ADDR,
    });
    out.calls.push(Sub435bd0Call::Sub432FE0 {
        system_addr,
        count,
        table_addr: SUB435BD0_TABLE_ADDR,
        scratch_addr: SUB435BD0_SCRATCH_ADDR,
        a6,
    });
    if count <= 0 {
        return;
    }
    for i in 0..count as usize {
        let Some(slot) = slots.get(i) else {
            break;
        };
        let Some(effect) = effects.get_mut(slot.target) else {
            continue;
        };
        if slot.word_655ba4 == 0 {
            apply_max(effect, slot.first_rgb);
        }
        if both_triplets && slot.word_655ba6 == 0 {
            apply_max(effect, slot.second_rgb);
        }
    }
}

/// Full model of `sub_435BD0`.  `probe` is the `sub_4392D0` grid lookup and
/// is only called for candidates inside the fast distance window.
#[allow(clippy::too_many_arguments)]
pub fn sub_435bd0_run(
    scan_index: i32,
    requested_count: i32,
    origin: Option<[f32; 3]>,
    filter: Option<[u32; 9]>,
    a5: i32,
    a6: i32,
    a7: i32,
    globals: &Sub435bd0Globals,
    actors: &[Sub435bd0Actor],
    contacts: &[Sub435bd0ContactActor],
    slots: &[Sub435bd0ParticleSlot],
    effects: &mut [[u8; 3]],
    probe: &mut dyn FnMut(i32, i32) -> i32,
) -> Sub435bd0Output {
    let count = requested_count.min(499);
    let origin = choose_origin(origin);
    let filter = choose_filter(filter);
    let limit = globals.max_sector.wrapping_sub(2);
    let mut out = Sub435bd0Output {
        clamped_count: count,
        ..Sub435bd0Output::default()
    };

    for j in 0..globals.actor_count.max(0) as usize {
        let Some(actor) = actors.get(j) else { break };
        if !actor.system_present || actor.flags_504 & 0x40 != 0 || !actor.alive {
            continue;
        }
        let mut delta = actor.slot_252.wrapping_sub(scan_index);
        if delta <= 0 {
            delta = delta.wrapping_neg();
        }
        let accepted = if delta < 3 || delta > limit {
            true
        } else {
            out.grid_probe_calls.push((actor.slot_252, scan_index));
            probe(actor.slot_252, scan_index) != 0
        };
        if !accepted {
            continue;
        }
        let d2 = sq_dist_xz(actor.x, actor.z, origin.values[0], origin.values[2]);
        if (d2.to_bits() as i32) > SUB435BD0_SQUARED_LIMIT_BITS as i32 {
            continue;
        }
        out.accepted_actors.push(j);
        if actor.flags_504 & 0x20 != 0 && actor.system_6ec_present && actor.system_764_present {
            sub435bd0_burst(
                0x6EC, true, count, origin, filter, a5, a6, a7, slots, effects, &mut out,
            );
        }
        if actor.system_5f4_present && actor.system_66c_present {
            sub435bd0_burst(
                0x5F4, false, count, origin, filter, a5, a6, a7, slots, effects, &mut out,
            );
        }
    }

    for j in 0..globals.contact_count.max(0) as usize {
        let Some(contact) = contacts.get(j) else {
            break;
        };
        let Some(target_slot) = contact.target_slot_252 else {
            continue;
        };
        if !contact.alive || contact.flags_496 & 1 == 0 {
            continue;
        }
        let mut delta = target_slot.wrapping_sub(scan_index);
        if delta <= 0 {
            delta = delta.wrapping_neg();
        }
        let accepted = if delta < 3 || delta > limit {
            true
        } else {
            out.grid_probe_calls.push((target_slot, scan_index));
            probe(target_slot, scan_index) != 0
        };
        if !accepted {
            continue;
        }
        out.accepted_contacts.push(j);
        sub435bd0_burst(
            0x1F4, false, count, origin, filter, a5, a6, a7, slots, effects, &mut out,
        );
    }

    out.return_eax = globals.contact_count.max(0);
    out
}

// ---------------------------------------------------------------------------
// sub_437770 (0x00437770)
// ---------------------------------------------------------------------------

/// `unk_5AEF48` entry: 12 bytes, `[0]` indexes the record dword array and
/// `[1]` is the `sub_434690` base kind.  `[2]` is not read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub437770Entry {
    pub record_dword_index: i32,
    pub base_kind: i32,
    pub unused: i32,
}

/// One 1512-byte record in `dword_5E05B4`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub437770Record {
    /// `float` at +0x78.
    pub x: f32,
    /// `float` at +0x80.
    pub z: f32,
    /// 378 dwords.  `record_dword_index` is added to 23 for the copied count.
    pub dwords: Vec<u32>,
    /// Source pointer value stored at +0x74.
    pub copy_source_ptr: u32,
    /// Words read through +0x74 and copied into the 32-byte render blocks.
    pub copy_source: Vec<u32>,
}

/// Globals controlling the traversal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub437770Globals {
    pub dword_7c4cf8: i32,
    pub dword_7c4cfc: i32,
    /// `dword_655B9C`: the last valid record index.
    pub max_record: i32,
    /// `*(float *)(dword_655B94 + 0x30)`.
    pub radius: f32,
    /// `dword_828FD0` arena origin, `dword_828FD4` signed cap.
    pub arena_base: u32,
    pub arena_cap: i32,
    /// Initial `dword_828FD8` arena cursor.
    pub arena_used: u32,
    pub dword_8287c8: u32,
    pub dword_64f194: i32,
    pub dword_64f3c0: i32,
    pub dword_5e05b0: i32,
    pub dword_64f19c: i32,
}

/// Destination of a `sub_436A20` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub437770Destination {
    /// Record field at `0x564`, `0x56C`, `0x574` or `0x57C`.
    RecordField {
        record: i32,
        offset: u32,
    },
    Global64F194,
    Global64F19C,
}

/// Every external call emitted by `sub_437770`, including the fatal arena
/// path.  Cursor indices refer to the six pairs initialised to zero at entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub437770Call {
    Sub433890 {
        squared_bits: u32,
        successor_distance: bool,
    },
    Sub435280 {
        actor_addr: u32,
        sector: i32,
        record_geometry_addr: u32,
        ecx_addr: u32,
        ebx_addr: u32,
    },
    Sub454100 {
        count: i32,
        ecx_addr: u32,
        ebx_addr: u32,
        block: u32,
    },
    Sub434690 {
        sector: i32,
        kind: i32,
        cursor: usize,
        block: u32,
        flags: i32,
    },
    Sub436430 {
        sector: i32,
        count: i32,
        block: u32,
        cursor: usize,
        record_base: u32,
        kind: i32,
    },
    Sub436980 {
        sector: i32,
    },
    Sub436A20 {
        sector: Option<i32>,
        cursor: usize,
        destination: Sub437770Destination,
        selector: i32,
    },
    Sub435A30 {
        output_ptr: u32,
        cursor: usize,
    },
    ArenaOverflow {
        used_after: u32,
        base: u32,
        cap: i32,
    },
    Sub4010E0,
}

/// Mutable local state that callbacks can update the same way the callees do
/// through their `int **` and `int *` arguments.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub437770HostState {
    pub counts: [i32; 6],
    pub ptrs: [u32; 6],
}

/// Output of one `sub_437770` run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub437770Output {
    pub calls: Vec<Sub437770Call>,
    pub counts: [i32; 6],
    pub ptrs: [u32; 6],
    /// Six pairs written to `a3` (counts and pointer words).
    pub slots_out: [u32; 12],
    /// Pointers whose target dword is cleared to zero at the end.
    pub zeroed_ptrs: Vec<u32>,
    /// (address, value) writes of the copied source dwords at block +0x10.
    pub copied_words: Vec<(u32, u32)>,
    pub arena_used_after: u32,
    pub fatal_arena: bool,
    /// Returned eax: always 5 when the final six-slot loop completes.
    pub return_eax: i32,
}

const SUB437770_RECORD_BASE: u32 = 0x005E_05B4;
const SUB437770_RECORD_STRIDE: u32 = 1512;

fn record_address(sector: i32) -> u32 {
    SUB437770_RECORD_BASE.wrapping_add(SUB437770_RECORD_STRIDE.wrapping_mul(sector as u32))
}

#[allow(clippy::too_many_arguments)]
fn emit_437770<F>(
    call: Sub437770Call,
    out: &mut Sub437770Output,
    state: &mut Sub437770HostState,
    host: &mut F,
) -> i32
where
    F: FnMut(&Sub437770Call, &mut Sub437770HostState) -> i32,
{
    out.calls.push(call.clone());
    host(&call, state)
}

/// Full model of `sub_437770`.  `a2_dwords` are the 4-byte entries read in
/// the outer loop: low 16 bits (signed) are the sector, high 16 bits
/// (arithmetic shift) are the optional entry index.
pub fn sub_437770_run<F>(
    actor_addr: u32,
    actor_mode: i32,
    actor_x: f32,
    actor_z: f32,
    a2_dwords: &[u32],
    records: &[Sub437770Record],
    entries: &[Sub437770Entry],
    output_addr: u32,
    globals: &Sub437770Globals,
    mut host: F,
) -> Sub437770Output
where
    F: FnMut(&Sub437770Call, &mut Sub437770HostState) -> i32,
{
    let mut out = Sub437770Output::default();
    let mut state = Sub437770HostState::default();
    let mut arena_used = globals.arena_used;
    let v43 = globals.dword_7c4cf8 != 0 && actor_mode != 1;
    let mut total_hits = 0i32;

    for j in 0..=globals.max_record {
        let raw = a2_dwords.get(j as usize).copied().unwrap_or(0xFFFF_FFFF);
        let sector = (raw as u16 as i16) as i32;
        if sector == -1 {
            continue;
        }
        let Some(record) = records.get(sector as usize) else {
            continue;
        };
        let d2 = sq_dist_xz(actor_x, actor_z, record.x, record.z);
        if !radius_covers(globals.radius, d2) {
            continue;
        }
        let cull = emit_437770(
            Sub437770Call::Sub435280 {
                actor_addr,
                sector,
                record_geometry_addr: record_address(sector).wrapping_add(0x84),
                ecx_addr: actor_addr.wrapping_add(0x38),
                ebx_addr: actor_addr.wrapping_add(0x44),
            },
            &mut out,
            &mut state,
            &mut host,
        );
        if cull != 0 {
            continue;
        }

        let mut v51 = (raw as i32) >> 16;
        if v51 == -1 {
            v51 = emit_437770(
                Sub437770Call::Sub433890 {
                    squared_bits: d2.to_bits(),
                    successor_distance: false,
                },
                &mut out,
                &mut state,
                &mut host,
            );
        }
        if actor_mode == 1 {
            v51 = 0;
        }
        let entry = entries.get(v51 as usize).copied().unwrap_or_default();
        let v50 = entry.base_kind;

        // v9 = (sector + 1 <= max_record) ? sector+1 : nullptr, then v10 =
        // 24 * v9.  The latter treats nullptr as index 0, so the successor
        // distance uses record 0 when the current record is the last one.
        let next_sector = if sector + 1 <= globals.max_record {
            sector + 1
        } else {
            0
        };
        let next_d2 = match records.get(next_sector as usize) {
            Some(next) => sq_dist_xz(actor_x, actor_z, next.x, next.z),
            None => 0.0,
        };
        emit_437770(
            Sub437770Call::Sub433890 {
                squared_bits: next_d2.to_bits(),
                successor_distance: true,
            },
            &mut out,
            &mut state,
            &mut host,
        );

        let dword_index = 23i64 + entry.record_dword_index as i64;
        let v60 = if dword_index >= 0 {
            record
                .dwords
                .get(dword_index as usize)
                .copied()
                .unwrap_or(0) as i32
        } else {
            0
        };
        let old_block = arena_used;
        let advanced = old_block
            .wrapping_add((v60 as u32).wrapping_mul(32))
            .wrapping_add(31);
        arena_used = advanced & 0xFFFF_FFE0;
        let capacity_delta = arena_used.wrapping_sub(globals.arena_base) as i32;
        if capacity_delta > globals.arena_cap {
            out.calls.push(Sub437770Call::ArenaOverflow {
                used_after: arena_used,
                base: globals.arena_base,
                cap: globals.arena_cap,
            });
            out.calls.push(Sub437770Call::Sub4010E0);
            out.fatal_arena = true;
            out.arena_used_after = arena_used;
            out.counts = state.counts;
            out.ptrs = state.ptrs;
            return out;
        }
        if old_block == 0 {
            continue;
        }

        emit_437770(
            Sub437770Call::Sub454100 {
                count: v60,
                ecx_addr: actor_addr.wrapping_add(0x38),
                ebx_addr: actor_addr.wrapping_add(0x44),
                block: old_block,
            },
            &mut out,
            &mut state,
            &mut host,
        );
        for k in 0..v60.max(0) as usize {
            let value = record.copy_source.get(k).copied().unwrap_or(0);
            out.copied_words.push((
                old_block
                    .wrapping_add(32u32.wrapping_mul(k as u32))
                    .wrapping_add(0x10),
                value,
            ));
        }

        let record_base = record_address(sector);
        for (kind, cursor, flags) in [
            (v50, 0usize, 0i32),
            (v50 + 1, 1, 0),
            (7, 1, 0),
            (8, 3, 0),
            (9, 2, 0),
        ] {
            let r = emit_437770(
                Sub437770Call::Sub434690 {
                    sector,
                    kind,
                    cursor,
                    block: old_block,
                    flags,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if globals.dword_7c4cf8 == 0 && globals.dword_7c4cfc == 0 {
            let r = emit_437770(
                Sub437770Call::Sub434690 {
                    sector,
                    kind: 10,
                    cursor: 0,
                    block: old_block,
                    flags: globals.dword_7c4cf8,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if v50 == 4 {
            let r = emit_437770(
                Sub437770Call::Sub434690 {
                    sector,
                    kind: 6,
                    cursor: 4,
                    block: old_block,
                    flags: 128,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if v43 {
            let r = emit_437770(
                Sub437770Call::Sub436430 {
                    sector,
                    count: v60,
                    block: old_block,
                    cursor: 0,
                    record_base,
                    kind: v50,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if record.dwords.get(368).copied().unwrap_or(0) != 0 {
            emit_437770(
                Sub437770Call::Sub436980 { sector },
                &mut out,
                &mut state,
                &mut host,
            );
        }
        for (cursor, offset) in [(1usize, 0x564u32), (3, 0x56C), (2, 0x574)] {
            let r = emit_437770(
                Sub437770Call::Sub436A20 {
                    sector: Some(sector),
                    cursor,
                    destination: Sub437770Destination::RecordField {
                        record: sector,
                        offset,
                    },
                    selector: 2,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if globals.dword_7c4cf8 == 0 && globals.dword_7c4cfc == 0 {
            let r = emit_437770(
                Sub437770Call::Sub436A20 {
                    sector: Some(sector),
                    cursor: 0,
                    destination: Sub437770Destination::RecordField {
                        record: sector,
                        offset: 0x57C,
                    },
                    selector: 2,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = total_hits.wrapping_add(r);
        }
        if (v51 == 2 || total_hits > 400) && globals.dword_8287c8 != 0 {
            emit_437770(
                Sub437770Call::Sub435A30 {
                    output_ptr: output_addr,
                    cursor: 0,
                },
                &mut out,
                &mut state,
                &mut host,
            );
            total_hits = 0;
        }
    }

    if globals.dword_64f194 != 0 {
        emit_437770(
            Sub437770Call::Sub436A20 {
                sector: None,
                cursor: 2,
                destination: Sub437770Destination::Global64F194,
                selector: globals.dword_64f3c0,
            },
            &mut out,
            &mut state,
            &mut host,
        );
    }
    if globals.dword_5e05b0 != 0 {
        emit_437770(
            Sub437770Call::Sub436A20 {
                sector: None,
                cursor: 2,
                destination: Sub437770Destination::Global64F19C,
                selector: 2,
            },
            &mut out,
            &mut state,
            &mut host,
        );
    }

    for i in 0..6 {
        if state.counts[i] != 0 {
            out.slots_out[2 * i] = state.counts[i] as u32;
            let ptr = state.ptrs[i];
            out.zeroed_ptrs.push(ptr);
            out.slots_out[2 * i + 1] = ptr;
        } else {
            // qword_829058 is in BSS and is the zero pair.
            out.slots_out[2 * i] = 0;
            out.slots_out[2 * i + 1] = 0;
        }
    }
    out.counts = state.counts;
    out.ptrs = state.ptrs;
    out.arena_used_after = arena_used;
    out.return_eax = 5;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor_435bd0() -> Sub435bd0Actor {
        Sub435bd0Actor {
            system_present: true,
            flags_504: 0x20,
            alive: true,
            slot_252: 10,
            x: 3.0,
            z: 4.0,
            system_6ec_present: true,
            system_764_present: true,
            system_5f4_present: false,
            system_66c_present: false,
        }
    }

    fn slot_435bd0(target: usize) -> Sub435bd0ParticleSlot {
        Sub435bd0ParticleSlot {
            word_655ba4: 0,
            word_655ba6: 0,
            first_rgb: [10, 20, 30],
            second_rgb: [1, 2, 3],
            target,
        }
    }

    #[test]
    fn sub_435bd0_gates_and_count_are_signed() {
        let globals = Sub435bd0Globals {
            actor_count: 1,
            contact_count: 0,
            max_sector: 135,
        };
        let slots = [slot_435bd0(0)];
        let mut effects = [[0u8; 3]; 1];
        let mut probes = 0;
        let out = sub_435bd0_run(
            10,
            500,
            None,
            None,
            7,
            8,
            9,
            &globals,
            &[actor_435bd0()],
            &[],
            &slots,
            &mut effects,
            &mut |_, _| {
                probes += 1;
                0
            },
        );
        assert_eq!(out.clamped_count, 499);
        assert_eq!(probes, 0);
        assert_eq!(out.accepted_actors, vec![0]);
        assert_eq!(out.calls.len(), 3);
        assert!(matches!(
            out.calls[0],
            Sub435bd0Call::Sub4337D0 {
                system_addr: 0x6EC,
                factor_bits: 0x3F80_0000,
                arg7: 9
            }
        ));
        assert!(matches!(
            out.calls[1],
            Sub435bd0Call::Sub54BB90 {
                count: 499,
                a5: 7,
                origin: Sub435bd0OriginChoice {
                    used_default: true,
                    ..
                },
                filter: Sub435bd0FilterChoice {
                    used_default: true,
                    ..
                },
                scratch_addr: SUB435BD0_SCRATCH_ADDR,
            }
        ));
        assert!(matches!(
            out.calls[2],
            Sub435bd0Call::Sub432FE0 {
                system_addr: 0x6EC,
                count: 499,
                table_addr: SUB435BD0_TABLE_ADDR,
                scratch_addr: SUB435BD0_SCRATCH_ADDR,
                a6: 8,
            }
        ));
        assert_eq!(effects[0], [10, 20, 30]);

        let mut neg_effects = [[0u8; 3]; 1];
        let out = sub_435bd0_run(
            10,
            -1,
            Some([1.0, 2.0, 3.0]),
            Some([7; 9]),
            1,
            2,
            3,
            &globals,
            &[actor_435bd0()],
            &[],
            &slots,
            &mut neg_effects,
            &mut |_, _| 0,
        );
        assert_eq!(out.clamped_count, -1);
        assert_eq!(out.accepted_actors, vec![0]);
        assert_eq!(neg_effects, [[0u8; 3]]);
        assert!(matches!(
            out.calls[1],
            Sub435bd0Call::Sub54BB90 {
                origin: Sub435bd0OriginChoice {
                    used_default: false,
                    ..
                },
                filter: Sub435bd0FilterChoice {
                    used_default: false,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn sub_435bd0_distance_window_and_probe() {
        let globals = Sub435bd0Globals {
            actor_count: 4,
            contact_count: 0,
            max_sector: 12,
        };
        let mut actors = vec![actor_435bd0(); 4];
        actors[0].slot_252 = 12;
        actors[1].slot_252 = 14;
        actors[2].slot_252 = 40;
        actors[3].slot_252 = 15;
        let slots = [slot_435bd0(0)];
        let mut effects = [[0u8; 3]; 1];
        let mut seen = Vec::new();
        let out = sub_435bd0_run(
            10,
            1,
            None,
            None,
            0,
            0,
            0,
            &globals,
            &actors,
            &[],
            &slots,
            &mut effects,
            &mut |slot, scan| {
                seen.push((slot, scan));
                if slot == 15 {
                    0
                } else {
                    1
                }
            },
        );
        assert_eq!(out.grid_probe_calls, vec![(14, 10), (15, 10)]);
        assert_eq!(seen, vec![(14, 10), (15, 10)]);
        assert_eq!(out.accepted_actors, vec![0, 1, 2]);

        let mut edge = actor_435bd0();
        edge.flags_504 = 0;
        edge.x = 150.0;
        edge.z = 0.0;
        let edge_globals = Sub435bd0Globals {
            actor_count: 1,
            contact_count: 0,
            max_sector: 135,
        };
        let out = sub_435bd0_run(
            10,
            1,
            None,
            None,
            0,
            0,
            0,
            &edge_globals,
            &[edge],
            &[],
            &slots,
            &mut effects,
            &mut |_, _| 1,
        );
        assert_eq!(out.accepted_actors, vec![0]);
        assert!(out.calls.is_empty());
        edge.x = 151.0;
        let out = sub_435bd0_run(
            10,
            1,
            None,
            None,
            0,
            0,
            0,
            &edge_globals,
            &[edge],
            &[],
            &slots,
            &mut effects,
            &mut |_, _| 1,
        );
        assert!(out.accepted_actors.is_empty());
    }

    #[test]
    fn sub_435bd0_two_systems_merge_triplets_and_contacts() {
        let mut a = actor_435bd0();
        a.system_5f4_present = true;
        a.system_66c_present = true;
        let mut slots = vec![slot_435bd0(0), slot_435bd0(1)];
        slots[0].first_rgb = [5, 200, 7];
        slots[0].word_655ba6 = 1;
        slots[1].word_655ba4 = 1;
        slots[1].first_rgb = [99, 99, 99];
        slots[1].second_rgb = [255, 0, 128];
        let mut effects = [[1u8, 2, 3], [0, 0, 0]];
        let globals = Sub435bd0Globals {
            actor_count: 1,
            contact_count: 1,
            max_sector: 135,
        };
        let contacts = [Sub435bd0ContactActor {
            alive: true,
            flags_496: 1,
            target_slot_252: Some(11),
        }];
        let out = sub_435bd0_run(
            10,
            2,
            None,
            None,
            0,
            0,
            0,
            &globals,
            &[a],
            &contacts,
            &slots,
            &mut effects,
            &mut |_, _| 0,
        );
        assert_eq!(out.accepted_contacts, vec![0]);
        let systems: Vec<u32> = out
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub435bd0Call::Sub4337D0 {
                    system_addr,
                    factor_bits,
                    arg7,
                } => {
                    assert_eq!(*factor_bits, 0x3F80_0000);
                    assert_eq!(*arg7, 0);
                    Some(*system_addr)
                }
                _ => None,
            })
            .collect();
        assert_eq!(systems, vec![0x6EC, 0x5F4, 0x1F4]);
        assert_eq!(
            out.calls
                .iter()
                .filter(|c| matches!(c, Sub435bd0Call::Sub432FE0 { .. }))
                .count(),
            3
        );
        assert_eq!(effects[0], [5, 200, 7]);
        assert_eq!(effects[1], [255, 0, 128]);
        assert_eq!(out.return_eax, 1);
    }

    fn flat_record() -> Sub437770Record {
        let mut dwords = vec![0u32; 378];
        dwords[23] = 2;
        dwords[368] = 1;
        Sub437770Record {
            x: 1.0,
            z: 2.0,
            dwords,
            copy_source_ptr: 0x1111_0000,
            copy_source: vec![0xAAAA_0001, 0xBBBB_0002],
        }
    }

    fn globals_437770() -> Sub437770Globals {
        Sub437770Globals {
            dword_7c4cf8: 1,
            dword_7c4cfc: 0,
            max_record: 0,
            radius: 32.0,
            arena_base: 0x1000,
            arena_cap: 0x1000,
            arena_used: 0x1000,
            dword_8287c8: 0,
            dword_64f194: 0,
            dword_64f3c0: 0,
            dword_5e05b0: 0,
            dword_64f19c: 0,
        }
    }

    fn run_437770<F>(
        entries: &[u32],
        records: &[Sub437770Record],
        globals: &Sub437770Globals,
        host: F,
    ) -> Sub437770Output
    where
        F: FnMut(&Sub437770Call, &mut Sub437770HostState) -> i32,
    {
        let table = [Sub437770Entry {
            record_dword_index: 0,
            base_kind: 4,
            unused: 0,
        }];
        sub_437770_run(
            0x2000, 0, 0.0, 0.0, entries, records, &table, 0x3000, globals, host,
        )
    }

    #[test]
    fn sub_437770_call_plan_cursors_and_successor_distance() {
        let records = vec![flat_record(), {
            let mut r = flat_record();
            r.x = 3.0;
            r.z = 4.0;
            r
        }];
        let mut globals = globals_437770();
        globals.max_record = 1;
        let entries = [0xFFFF_0000u32, 0xFFFF_FFFF]; // sector 0, high16 == -1
        let out = run_437770(&entries, &records, &globals, |call, state| match call {
            Sub437770Call::Sub435280 { .. } | Sub437770Call::Sub433890 { .. } => 0,
            Sub437770Call::Sub434690 {
                cursor,
                kind,
                sector,
                ..
            } => {
                state.counts[*cursor] = *kind + *sector + 1;
                state.ptrs[*cursor] = 0x5000 + *kind as u32;
                5
            }
            Sub437770Call::Sub436430 { .. } => 7,
            Sub437770Call::Sub436A20 { .. } => 3,
            _ => 0,
        });
        assert!(!out.fatal_arena);
        assert!(matches!(
            out.calls[0],
            Sub437770Call::Sub435280 {
                actor_addr: 0x2000,
                sector: 0,
                record_geometry_addr: 0x005E_0638,
                ecx_addr: 0x2038,
                ebx_addr: 0x2044,
            }
        ));
        assert_eq!(
            out.calls[1],
            Sub437770Call::Sub433890 {
                squared_bits: 5.0f32.to_bits(),
                successor_distance: false
            }
        );
        assert_eq!(
            out.calls[2],
            Sub437770Call::Sub433890 {
                squared_bits: 25.0f32.to_bits(),
                successor_distance: true
            }
        );
        assert_eq!(
            out.calls[3],
            Sub437770Call::Sub454100 {
                count: 2,
                ecx_addr: 0x2038,
                ebx_addr: 0x2044,
                block: 0x1000
            }
        );
        let kinds: Vec<(i32, usize, i32)> = out
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub437770Call::Sub434690 {
                    kind,
                    cursor,
                    flags,
                    ..
                } => Some((*kind, *cursor, *flags)),
                _ => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                (4, 0, 0),
                (5, 1, 0),
                (7, 1, 0),
                (8, 3, 0),
                (9, 2, 0),
                (6, 4, 128)
            ]
        );
        assert!(out
            .calls
            .iter()
            .any(|c| matches!(c, Sub437770Call::Sub436430 { cursor: 0, .. })));
        assert!(out
            .calls
            .iter()
            .any(|c| matches!(c, Sub437770Call::Sub436980 { sector: 0 })));
        assert!(out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub436A20 {
                destination: Sub437770Destination::RecordField { offset: 0x564, .. },
                ..
            }
        )));
        assert!(!out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub436A20 {
                destination: Sub437770Destination::RecordField { offset: 0x57C, .. },
                ..
            }
        )));
        assert_eq!(
            out.copied_words,
            vec![(0x1010, 0xAAAA_0001), (0x1030, 0xBBBB_0002)]
        );
        assert_eq!(out.arena_used_after, 0x1000 + 64);
        assert_eq!(out.slots_out[0], 5);
        assert_eq!(out.slots_out[1], 0x5004);
        assert_eq!(out.slots_out[2 * 5], 0);
        assert_eq!(out.return_eax, 5);
        assert_eq!(out.zeroed_ptrs.len(), 5);
    }

    #[test]
    fn sub_437770_tail_calls_gate_and_thresholds() {
        let mut globals = globals_437770();
        globals.dword_7c4cf8 = 0;
        globals.dword_64f194 = 1;
        globals.dword_64f3c0 = 9;
        globals.dword_5e05b0 = 1;
        let records = vec![flat_record()];
        let entries = [0u32];
        let out = run_437770(&entries, &records, &globals, |call, state| match call {
            Sub437770Call::Sub434690 { cursor, kind, .. } => {
                state.counts[*cursor] += 1;
                state.ptrs[*cursor] = 0x6000 + *kind as u32;
                if *kind == 8 {
                    399
                } else {
                    0
                }
            }
            _ => 0,
        });
        let kinds: Vec<i32> = out
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub437770Call::Sub434690 {
                    kind,
                    flags,
                    cursor,
                    ..
                } => {
                    assert_eq!(
                        *flags,
                        if *kind == 10 {
                            0
                        } else if *kind == 6 {
                            128
                        } else {
                            0
                        }
                    );
                    assert!(*cursor < 5 || *kind == 6);
                    Some(*kind)
                }
                _ => None,
            })
            .collect();
        assert_eq!(kinds, vec![4, 5, 7, 8, 9, 10, 6]);
        assert!(out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub436A20 {
                sector: None,
                destination: Sub437770Destination::Global64F194,
                selector: 9,
                ..
            }
        )));
        assert!(out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub436A20 {
                sector: None,
                destination: Sub437770Destination::Global64F19C,
                selector: 2,
                ..
            }
        )));
        assert!(out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub436A20 {
                destination: Sub437770Destination::RecordField { offset: 0x57C, .. },
                ..
            }
        )));
        assert!(!out
            .calls
            .iter()
            .any(|c| matches!(c, Sub437770Call::Sub436430 { .. })));

        let mut threshold = globals;
        threshold.dword_8287c8 = 1;
        threshold.dword_64f194 = 0;
        threshold.dword_5e05b0 = 0;
        let out = run_437770(&entries, &records, &threshold, |call, state| match call {
            Sub437770Call::Sub434690 { cursor, .. } => {
                state.counts[*cursor] = 1;
                state.ptrs[*cursor] = 0x7000;
                401
            }
            _ => 0,
        });
        assert!(out.calls.iter().any(|c| matches!(
            c,
            Sub437770Call::Sub435A30 {
                cursor: 0,
                output_ptr: 0x3000
            }
        )));

        let mut overflow = globals_437770();
        overflow.arena_cap = 0x10;
        let out = run_437770(&entries, &records, &overflow, |_, _| 0);
        assert!(out.fatal_arena);
        assert!(matches!(out.calls.last(), Some(Sub437770Call::Sub4010E0)));
        assert!(!out
            .calls
            .iter()
            .any(|c| matches!(c, Sub437770Call::Sub434690 { .. })));
    }

    #[test]
    fn sub_437770_null_arena_and_last_sector_successor_zero() {
        let mut globals = globals_437770();
        globals.max_record = 1;
        globals.arena_used = 0;
        let records = vec![flat_record()];
        let out = run_437770(&[0u32, 0xFFFF_FFFF], &records, &globals, |_, _| 0);
        assert!(!out
            .calls
            .iter()
            .any(|c| matches!(c, Sub437770Call::Sub454100 { .. })));

        let mut globals = globals_437770();
        globals.max_record = 0;
        let records = vec![flat_record(), {
            let mut r = flat_record();
            r.x = 9.0;
            r.z = 9.0;
            r
        }];
        let out = run_437770(&[0u32], &records, &globals, |_, _| 0);
        let successor = out.calls.iter().find_map(|c| match c {
            Sub437770Call::Sub433890 {
                squared_bits,
                successor_distance: true,
            } => Some(*squared_bits),
            _ => None,
        });
        assert_eq!(successor, Some(5.0f32.to_bits()));
        assert_eq!(
            out.calls
                .iter()
                .filter(|c| matches!(c, Sub437770Call::Sub433890 { .. }))
                .count(),
            1
        );
    }
}
