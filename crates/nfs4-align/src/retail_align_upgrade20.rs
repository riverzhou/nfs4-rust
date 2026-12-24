//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade20.md`.
//!
//! Every entry here is below retail address `0x004D0000`.  The models were
//! re-derived from the Hex-Rays bodies in `re/decompiled/all/*.c` and the x86
//! instruction stream in the retail image (image base `0x00400000`).  The
//! additions relative to the earlier partial rows are the register-only
//! arguments, the real `EAX` results (including fan-out results), the closure
//! contracts of the called helpers, and branches that had only been sketched.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

use nfs4_engine::input::{eval_axis_value, eval_button_value};

// ---------------------------------------------------------------------------
// sub_4B2230: selector-change guard, path/render callbacks, processor tail
// ---------------------------------------------------------------------------

/// `sub_4B2230` @ `0x004B2230`.
///
/// `sub_4AA050` is the gate.  A false gate returns 0.  With a true gate and
/// `current == applied` the original returns `current` without touching the
/// globals.  Otherwise it stores `current` into both `dword_72B82C` and
/// `dword_741A00`, calls `sub_472720(current)`, fills the 260-byte buffer with
/// `sub_4A1950(current, buffer)`, and returns the result of
/// `sub_4B1AA0(buffer)`.
pub fn sub_4b2230_upgrade(
    mut gate: impl FnMut() -> i32,
    current: u32,
    applied: &mut u32,
    mut resolve_path: impl FnMut(u32) -> u32,
    mut render_path: impl FnMut(u32, &mut String) -> i32,
    mut process_path: impl FnMut(&str) -> i32,
) -> i32 {
    if gate() == 0 {
        return 0;
    }
    if current == *applied {
        return current as i32;
    }
    *applied = current;
    let _resolved = resolve_path(current);
    let mut buffer = String::new();
    let _rendered = render_path(current, &mut buffer);
    process_path(&buffer)
}

// ---------------------------------------------------------------------------
// sub_4B7170: optional decimal suffix on the current track name
// ---------------------------------------------------------------------------

/// `sub_4B7170` @ `0x004B7170`.
///
/// `sub_4510F0(EAX=0, EDX=&dword_7C4CDC, ECX=&scratch, EBX=0)` fills a 16-byte
/// scratch record; `scratch[3]` at `+12` is the suffix.  The base name comes
/// from `sub_472780(dword_7C4B40)`.  A non-zero suffix selects `"%s%d"`,
/// otherwise the code selects `"%s"`.  The formatted static buffer is returned.
pub fn sub_4b7170_upgrade(
    track_id: u32,
    mut scratch_suffix: impl FnMut() -> i32,
    mut resolve_track_name: impl FnMut(u32) -> String,
) -> String {
    let suffix = scratch_suffix();
    let base = resolve_track_name(track_id);
    if suffix != 0 {
        format!("{base}{suffix}")
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// sub_4CEF70: packed colour level transform with an 80 minimum
// ---------------------------------------------------------------------------

/// `sub_4CEF70` @ `0x004CEF70`.
///
/// The input in `EAX` is unpacked as `[r=(a1>>16)&0xFF, g=(a1>>8)&0xFF,
/// b=a1&0xFF, 128]`.  `sub_4EDF60(EAX=&rgb, EDX=&level)` computes a level with
/// the `ECX=a2` context.  A level `>= 80` returns the original input
/// unchanged.  Otherwise the level is clamped to 80,
/// `sub_4EE210(EAX=&level, EDX=&rgb_out)` rebuilds the RGB triple, and the
/// result is `r<<16 | g<<8 | b | 0xFF000000`.
pub fn sub_4cef70_upgrade(
    a1: u32,
    a2: u32,
    mut unpack_level: impl FnMut(u32, [i32; 4]) -> i32,
    mut rebuild_rgb: impl FnMut(u32, i32, [i32; 3]) -> [i32; 3],
) -> u32 {
    let rgb = [
        ((a1 >> 16) & 0xFF) as i32,
        ((a1 >> 8) & 0xFF) as i32,
        (a1 & 0xFF) as i32,
        128,
    ];
    let level = unpack_level(a2, rgb);
    if level >= 80 {
        return a1;
    }
    let out = rebuild_rgb(a2, 80, [rgb[0], rgb[1], rgb[2]]);
    (((out[0] as u32) << 16) | ((out[1] as u32) << 8) | out[2] as u32) | 0xFF00_0000
}

// ---------------------------------------------------------------------------
// sub_49F4F0 / sub_49F400: label copy, width truncation, terminal draw
// ---------------------------------------------------------------------------

/// `sub_49F400` @ `0x0049F400` truncation loop.
///
/// It measures the whole string with `sub_49F240`.  When that width is at
/// least `limit`, it repeatedly removes the final byte while the string length
/// is non-zero and `width(ellipsis) + width(string) > limit`, then appends the
/// ellipsis literal at `asc_5979AA`.
pub fn sub_49f400_truncate(buf: &mut String, limit: i32, mut measure: impl FnMut(&str) -> i32) {
    if measure(buf) >= limit {
        let ellipsis_width = measure("...");
        while !buf.is_empty() && ellipsis_width + measure(buf) > limit {
            buf.pop();
        }
        buf.push_str("...");
    }
}

/// `sub_49F4F0` @ `0x0049F4F0`.
///
/// Register and stack inputs are `EAX=input`, `EDX=a2`, `EBX=a3`, `ECX=a4`,
/// `[esp+4]=a5`, `[esp+8]=a6`, `[esp+12]=width_limit` (checked at `0x49F533`).
/// A null input returns null.  Otherwise the source is copied to the 256-byte
/// stack buffer, `sub_49F400(buf, width_limit)` truncates it, and
/// `sub_49F990(buf, a2, a3, a4, a5, a6)` is tail-called with the original
/// register values restored.  The function returns that draw result.
pub fn sub_49f4f0_upgrade(
    input: Option<&str>,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: u32,
    width_limit: i32,
    mut measure: impl FnMut(&str) -> i32,
    mut draw: impl FnMut(&str, i32, i32, i32, i32, u32) -> i32,
) -> Option<i32> {
    let input = input?;
    let mut buf = input.to_string();
    sub_49f400_truncate(&mut buf, width_limit, &mut measure);
    Some(draw(&buf, a2, a3, a4, a5, a6))
}

// ---------------------------------------------------------------------------
// sub_4AF240: list-row quad and label draw
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LabelRow {
    pub field_12: i16,
    pub field_14: i16,
    pub text: String,
}

/// `sub_4AF240` @ `0x004AF240`.
///
/// The row coordinates are signed 16-bit fields at `+12` (x) and `+14` (y).
/// The text pointer is at `+0x58`.  The label colour is `0xFFFFFFFF` when the
/// `EDX` mode is non-zero, otherwise `0xFF34F9D5` (`-13305387`).  Call order is
/// `sub_49F4B0(EAX=0)`, `sub_49F240(text,0)`, `sub_537B20(x, y, 200, 200,
/// 0xA0000060, 0xA0000050, 0xD0000020, 0xD0000010)`, then
/// `sub_49F990(text, x+100, 0, y+2, 5, colour)`.  The function returns 0.
pub fn sub_4af240_upgrade(
    row: &LabelRow,
    inverted: i32,
    mut select_width_mode: impl FnMut(i32),
    mut measure: impl FnMut(&str, i32) -> i32,
    mut setup_quad: impl FnMut([i32; 8]),
    mut draw_text: impl FnMut(&str, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let colour: i32 = if inverted != 0 { -1 } else { -13_305_387 };
    let y = row.field_14 as i32;
    let x = row.field_12 as i32;
    select_width_mode(0);
    let _width = measure(&row.text, 0) as i16 as i32;
    setup_quad([
        x,
        y,
        200,
        200,
        0xA000_0060u32 as i32,
        0xA000_0050u32 as i32,
        0xD000_0020u32 as i32,
        0xD000_0010u32 as i32,
    ]);
    let _ = draw_text(&row.text, x + 100, 0, y + 2, 5, colour);
    0
}

// ---------------------------------------------------------------------------
// sub_4B9390 / sub_4B9450: fraction update for a slider-like widget
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct FractionWidget {
    pub base: f32,
    pub value: f32,
    /// Full 32-bit word at `+0x9E`; only the low 16 bits are stored back.
    pub field_9e_dword: u32,
    pub has_callback: bool,
}

fn finish_fraction_update(
    w: &mut FractionWidget,
    fraction: f32,
    quantize: impl FnOnce(f32, f32) -> f32,
    start_line: impl FnOnce(&FractionWidget) -> i32,
    height: impl FnOnce(&FractionWidget) -> i32,
    mut callback: impl FnMut(&mut FractionWidget),
    a3: i32,
) -> i32 {
    let value = quantize(w.base, fraction);
    w.value = value;
    let sum = start_line(w) + height(w);
    let old_high = ((w.field_9e_dword as i32) >> 16) / 2;
    let new_word = (sum - old_high) as u16;
    w.field_9e_dword = (w.field_9e_dword & 0xFFFF_0000) | new_word as u32;
    if w.has_callback {
        callback(w);
    }
    a3
}

/// `sub_4B9390` @ `0x004B9390`.
///
/// The incoming fraction is clamped to `[0,1]`, passed with the `+0x60` base
/// through `sub_4B92C0(base, fraction)`, and stored at `+0x70`.  Then
/// `sub_4B9170(widget)` plus `sub_4B9290(widget)` minus
/// `((*(i32*)(widget+0x9E)) >> 16) / 2` is written as the low word of the
/// dword at `+0x9E`.  If the callback pointer at `+0x88` is non-zero it is
/// called with `EAX=EDX=widget`; the `EBX` argument is returned unchanged.
pub fn sub_4b9390_upgrade(
    w: &mut FractionWidget,
    fraction: f32,
    a3: i32,
    quantize: impl FnOnce(f32, f32) -> f32,
    start_line: impl FnOnce(&FractionWidget) -> i32,
    height: impl FnOnce(&FractionWidget) -> i32,
    callback: impl FnMut(&mut FractionWidget),
) -> i32 {
    let clamped = if fraction > 1.0 {
        1.0
    } else if fraction < 0.0 {
        0.0
    } else {
        fraction
    };
    finish_fraction_update(w, clamped, quantize, start_line, height, callback, a3)
}

/// `sub_4B9450` @ `0x004B9450`.
///
/// `sub_4B9260(widget)` gives the maximum (`EDX` before the call).  A signed
/// 16-bit position below zero yields fraction 0.0 (the assembly initialises
/// `EDX=0` and stores it in the negative branch), a position above the max
/// yields 1.0, otherwise the fraction is `position as f32 / max as f32`.  The
/// rest of the update is identical to `sub_4B9390`, and the `EBX` argument is
/// returned.
pub fn sub_4b9450_upgrade(
    w: &mut FractionWidget,
    position: i16,
    a3: i32,
    maximum: i32,
    quantize: impl FnOnce(f32, f32) -> f32,
    start_line: impl FnOnce(&FractionWidget) -> i32,
    height: impl FnOnce(&FractionWidget) -> i32,
    callback: impl FnMut(&mut FractionWidget),
) -> i32 {
    let fraction = if position < 0 {
        0.0
    } else if i32::from(position) > maximum {
        1.0
    } else {
        i32::from(position) as f32 / maximum as f32
    };
    finish_fraction_update(w, fraction, quantize, start_line, height, callback, a3)
}

// ---------------------------------------------------------------------------
// sub_47F400: scale a float pair by 100 and notify changed fields
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledPairSlot {
    pub field_0: i32,
    pub field_4: i32,
}

/// `sub_47F400` @ `0x0047F400`.
///
/// `v10 = trunc(a2 * 100.0)` and `v11 = trunc(100.0 * a3)`.  The slot is
/// `0x7C3E88 + 136*a4 + 72 + 8*a5`, i.e. `slot.field_4` is checked first.
/// On a change it is written and `sub_46E160` is called with
/// `EAX=a4, EDX=a5, ECX=new, EBX=1`.  Then `slot.field_0` is compared with
/// `v11`; a change writes it and calls `sub_46E160(..., ECX=v11, EBX=0)`.
/// The return is the second notify result if `field_0` changed, otherwise the
/// loaded `field_0`.
pub fn sub_47f400_upgrade(
    slot: &mut ScaledPairSlot,
    a2: f32,
    a3: f32,
    a4: u32,
    a5: u32,
    mut notify: impl FnMut(u32, u32, i32, i32) -> i32,
) -> i32 {
    let v10 = (a2 * 100.0) as i32;
    let v11 = (100.0 * a3) as i32;
    if slot.field_4 != v10 {
        slot.field_4 = v10;
        let _ = notify(a4, a5, v10, 1);
    }
    let old = slot.field_0;
    if old != v11 {
        slot.field_0 = v11;
        return notify(a4, a5, v11, 0);
    }
    old
}

// ---------------------------------------------------------------------------
// sub_401BF0: spawn-agent counter / max update with real EAX returns
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct SpawnAgent {
    pub field_0: i32,
    pub field_18_max: i32,
    pub field_28_counter: i32,
    pub field_3c: i32,
    pub field_64: i32,
}

/// `sub_401BF0` @ `0x00401BF0`.
///
/// The guard requires `*(a1+0x5B0) != 0` and the agent pointer at
/// `*(a1+0x5B4)`.  Both failing paths return `a1` in `EAX`.  On success
/// `sub_401AA0(a1)` runs first.  If `agent.field_3c == 0`, the agent counter at
/// `+0x28` increments, the float at `*(*(a1+0x5B0)+0x5B4)+0x2C` is rounded via
/// `rint` (`_CHP`) and clamped into `agent.field_18_max`, then `field_0` and
/// `field_64` are zeroed.  `sub_401B90(a1)` is always called afterwards and
/// its `EAX` result is returned.
pub fn sub_401bf0_upgrade(
    a1: u32,
    has_field_5b0: bool,
    agent: Option<&mut SpawnAgent>,
    mut source_value: impl FnMut() -> f32,
    mut before: impl FnMut(),
    mut after: impl FnMut() -> i32,
) -> i32 {
    let Some(agent) = agent.filter(|_| has_field_5b0) else {
        return a1 as i32;
    };
    before();
    if agent.field_3c == 0 {
        agent.field_28_counter = agent.field_28_counter.wrapping_add(1);
        let rounded = source_value().round_ties_even() as i32;
        if rounded >= agent.field_18_max {
            agent.field_18_max = rounded;
        }
        agent.field_0 = 0;
        agent.field_64 = 0;
    }
    after()
}

// ---------------------------------------------------------------------------
// sub_40B750: detach children, emit event 29, clear blocked target, finish
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct DetachEntity {
    pub id: u32,
    pub field_364_parent: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DetachTarget {
    pub field_6ec_target: u32,
    pub flags_6c4: u8,
}

/// `sub_40B750` @ `0x0040B750`.
///
/// Every entity in the global table whose `+0x5B0` parent equals `a1` and which
/// is not `a1` itself gets `sub_409600(entity, 21, entity)` and its parent is
/// cleared.  Afterwards `sub_409600(a1, 29, a1)` runs.  If the target's
/// `+0x6EC` field is non-zero and bit 4 of `+0x6C4` is clear, `+0x6EC` is
/// cleared.  The function returns `sub_40BDF0()`.
pub fn sub_40b750_upgrade(
    entities: &mut [DetachEntity],
    a1: u32,
    target: &mut DetachTarget,
    mut emit_event: impl FnMut(u32, u32, u32),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    for entity in entities.iter_mut() {
        if entity.id != a1 && entity.field_364_parent == a1 {
            emit_event(entity.id, 21, entity.id);
            entity.field_364_parent = 0;
        }
    }
    emit_event(a1, 29, a1);
    if target.field_6ec_target != 0 && (target.flags_6c4 & 0x10) == 0 {
        target.field_6ec_target = 0;
    }
    finish()
}

// ---------------------------------------------------------------------------
// sub_408260: switch-entity teardown selection and environment pass
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct SwitchEntity {
    pub id: u32,
    pub agent_id: u32,
    pub kind: u8,
    pub extra: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct EnvironmentEntity {
    pub id: u32,
    pub resource_ref: u32,
    pub kind: u8,
}

/// `sub_408260` @ `0x00408260`.
///
/// The target is `*(a1+0x5B4)`; zero returns 0 immediately.  The first pass
/// examines entities at `0x661C48`; entities with `+0x774` resource whose
/// `resource.field_0c == target` dispatch on `resource.kind`:
/// 3 and 5 call `sub_407C60(entity)`, 4 calls `sub_407F30(resource.field_08)`
/// when that pointer is non-zero and then `sub_407C60(entity)`, and 7 calls
/// `sub_407B80(entity)`.  The second pass over `0x681DD4` calls
/// `sub_407FD0(environment)` when the environment at `+0x298` has
/// `field_08 == target` and `kind == 5`.  The return is the final second-pass
/// loop index (the environment count), or 0 for a null target.
pub fn sub_408260_upgrade(
    target_agent: u32,
    entities: &[SwitchEntity],
    envs: &[EnvironmentEntity],
    mut release_extra: impl FnMut(u32),
    mut reset_entity: impl FnMut(u32),
    mut notify_kind7: impl FnMut(u32),
    mut handle_env: impl FnMut(u32),
) -> i32 {
    if target_agent == 0 {
        return 0;
    }
    for entity in entities {
        if entity.agent_id != target_agent {
            continue;
        }
        match entity.kind {
            3 | 5 => reset_entity(entity.id),
            4 => {
                if let Some(extra) = entity.extra {
                    release_extra(extra);
                }
                reset_entity(entity.id);
            }
            7 => notify_kind7(entity.id),
            _ => {}
        }
    }
    for env in envs {
        if env.resource_ref == target_agent && env.kind == 5 {
            handle_env(env.id);
        }
    }
    envs.len() as i32
}

// ---------------------------------------------------------------------------
// sub_4A7F60: dialog key filter and Enter dispatch
// ---------------------------------------------------------------------------

/// `sub_4A7F60` @ `0x004A7F60`.
///
/// With `dword_7414CC == 0` every key returns 0 without callbacks.  With the
/// filter enabled keys 19200, 19712 and 32 return 2.  Key 13 calls
/// `sub_4A7B20(a1)`; a result other than -1 calls `sub_4A7D50(result)`;
/// otherwise `sub_4A7C40(a1)` is tested and a non-zero result calls
/// `sub_4B2700(0,0)`.  All other keys return 0.
pub fn sub_4a7f60_upgrade(
    enabled: bool,
    a1: u32,
    key: i16,
    mut select_entry: impl FnMut(u32) -> i32,
    mut activate_entry: impl FnMut(i32),
    mut can_confirm: impl FnMut(u32) -> i32,
    mut confirm: impl FnMut(),
) -> i32 {
    if !enabled {
        return 0;
    }
    if key == 19200 || key == 19712 || key == 32 {
        return 2;
    }
    if key == 13 {
        let selected = select_entry(a1);
        if selected != -1 {
            activate_entry(selected);
        } else if can_confirm(a1) != 0 {
            confirm();
        }
    }
    0
}

// ---------------------------------------------------------------------------
// sub_46D630: viewport clamp plus GetCursorPos vtable call
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportRect {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
    pub out_x: i32,
    pub out_y: i32,
}

/// `sub_46D630` @ `0x0046D630`.
///
/// `fSwap` is the object at `0x689440`.  When it is null the input `a1` is
/// returned untouched.  Otherwise it calls `(*fSwap->vtable + 0x28)(fSwap, 16,
/// 0, &cursor, 0)` with the local cursor initialized to -1, clamps `a1` into
/// `[0x689500,0x689508]` for the x result and `a2` into
/// `[0x689504,0x68950C]` for the y result.  The returned `EAX` is always the
/// original `a2`; a null fSwap returns `a1`.
pub fn sub_46d630_upgrade(
    a1: i32,
    a2: i32,
    bounds: &mut ViewportRect,
    swap_this: Option<u32>,
    mut get_cursor: impl FnMut(u32, i32, &mut i32, i32) -> i32,
) -> i32 {
    let Some(this) = swap_this else {
        return a1;
    };
    let mut cursor = -1i32;
    let _ = get_cursor(this, 16, &mut cursor, 0);
    bounds.out_x = if a1 < bounds.min_x {
        bounds.min_x
    } else if a1 > bounds.max_x {
        bounds.max_x
    } else {
        a1
    };
    bounds.out_y = if a2 < bounds.min_y {
        bounds.min_y
    } else if a2 > bounds.max_y {
        bounds.max_y
    } else {
        a2
    };
    a2
}

// ---------------------------------------------------------------------------
// sub_49AB30: 3 x 19 cleanup sweep with 10 row lookups per pass
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct CleanupItem {
    pub word_800: u16,
}

/// `sub_49AB30` @ `0x0049AB30`.
///
/// Outer `v3` runs 0..3 and inner `i` runs 0..19.  For every pair it calls
/// `sub_49A680(EAX=i, EDX=outer)`, clears `*(dword_72B3EC+4)`, calls
/// `sub_49A940(EAX=4, ECX=0)`, and iterates `j=0..10` calling
/// `sub_49AA50(j)`; every non-null result clears the word at `+800`.  When the
/// outer loop finishes the function returns 2 (the last `EAX` before the
/// `outer >= 3` exit).
pub fn sub_49ab30_upgrade(
    items: &mut [CleanupItem],
    mut begin_row: impl FnMut(i32, i32),
    mut clear_row_counter: impl FnMut(),
    mut reset_sort: impl FnMut(),
    mut lookup: impl FnMut(i32) -> Option<usize>,
) -> i32 {
    for outer in 0..3 {
        for i in 0..19 {
            begin_row(i, outer);
            clear_row_counter();
            reset_sort();
            for j in 0..10 {
                if let Some(index) = lookup(j) {
                    items[index].word_800 = 0;
                }
            }
        }
    }
    2
}

// ---------------------------------------------------------------------------
// sub_45E4C0: eleven-byte header probe with resource handoff
// ---------------------------------------------------------------------------

/// `sub_45E4C0` @ `0x0045E4C0`.
///
/// `a1` arrives in `EAX`.  If the global pointer `0x6816E8` is non-zero it is
/// released through `sub_45E560`.  `sub_54D640(a1, &global, &out1, &out2)`
/// prepares a new resource in the global slot.  `sub_54D950(global,
/// &0x6816EC, 16)` validates a 16-byte header buffer; only when it is true
/// does the code compare the first four bytes (`sub_54D990(buf,0x593969,4)`)
/// and check that `dword_6816F0 == 11`.  Success returns the global pointer.
/// Every failure calls `sub_54D940(global)`, clears the global, and returns 0.
pub fn sub_45e4c0_upgrade(
    a1: u32,
    slot: &mut u32,
    length_field: &mut u32,
    mut pre_release: impl FnMut(u32),
    mut prepare: impl FnMut(u32, &mut u32, &mut u32, &mut u32),
    mut validate: impl FnMut(u32, &mut [u8; 16]) -> bool,
    mut header_matches: impl FnMut(&[u8; 16]) -> bool,
    mut release: impl FnMut(u32),
) -> u32 {
    if *slot != 0 {
        pre_release(*slot);
    }
    let mut out1 = 0u32;
    let mut out2 = 0u32;
    prepare(a1, slot, &mut out1, &mut out2);
    let mut header = [0u8; 16];
    let valid = validate(*slot, &mut header);
    if valid && header_matches(&header) && *length_field == 11 {
        return *slot;
    }
    release(*slot);
    *slot = 0;
    0
}

// ---------------------------------------------------------------------------
// sub_4676C0: UI timer delta pair and post-update callbacks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimerPair {
    pub base_x: i32,
    pub base_y: i32,
    pub delta_x: i32,
    pub delta_y: i32,
}

/// `sub_4676C0` @ `0x004676C0`.
///
/// `elapsed = (f32)(now - last)` is compared by its signed bit pattern with
/// `0x43000000` (128.0).  At or above that threshold both deltas become 0.
/// Below it, `scale = elapsed * 0.0078125` and for both coordinates
/// `delta = rint(base * scale) - base`.  Afterwards `sub_467770()` and
/// `sub_467B40()` run; when `delta_x == 0`, `sub_467C40()` is called and its
/// result returned, otherwise the `sub_467B40()` result is returned.
pub fn sub_4676c0_upgrade(
    now: i32,
    last: i32,
    pair: &mut TimerPair,
    mut after_scale: impl FnMut(),
    mut update: impl FnMut() -> i32,
    mut when_zero: impl FnMut() -> i32,
) -> i32 {
    let elapsed = now.wrapping_sub(last) as f32;
    if (elapsed.to_bits() as i32) >= 0x4300_0000 {
        pair.delta_x = 0;
        pair.delta_y = 0;
    } else {
        let scaled = elapsed * 0.007_812_5f32;
        let vx = (pair.base_x as f32 * scaled).round_ties_even() as i32;
        pair.delta_x = vx - pair.base_x;
        let vy = (pair.base_y as f32 * scaled).round_ties_even() as i32;
        pair.delta_y = vy - pair.base_y;
    }
    after_scale();
    let result = update();
    if pair.delta_x == 0 {
        return when_zero();
    }
    result
}

// ---------------------------------------------------------------------------
// sub_4A66C0: mode-dependent km label placement and string formatting
// ---------------------------------------------------------------------------

/// `sub_4A66C0` @ `0x004A66C0`.
///
/// Mode 4 selects (x,y)=(200,430); modes 0,7,8 select (250,410); all other
/// modes select (465,390).  Screen mode `dword_7C3C10 == 0` formats `"%s %s"`
/// from `table_a[mode]` and `sub_530080(0x20F)`.  Screen modes 1,2,5 use
/// `"%s km"` with `table_b[mode]`; other screen modes use `"%s km"` with
/// `table_c[mode]`.  The final `sub_49F990(text, x, 0, y, 0, 0x488CFD)` result
/// is returned.
pub fn sub_4a66c0_upgrade(
    mode: i32,
    screen_mode: i32,
    table_a: &[&str],
    table_b: &[&str],
    table_c: &[&str],
    mut current_name: impl FnMut(u32) -> String,
    mut draw: impl FnMut(&str, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let (x, y) = if mode == 4 {
        (200, 430)
    } else if mode == 0 || mode == 7 || mode == 8 {
        (250, 410)
    } else {
        (465, 390)
    };
    let idx = mode as usize;
    let text = if screen_mode == 0 {
        format!("{} {}", table_a[idx], current_name(0x20F))
    } else if screen_mode == 1 || screen_mode == 2 || screen_mode == 5 {
        format!("{} km", table_b[idx])
    } else {
        format!("{} km", table_c[idx])
    };
    draw(&text, x, 0, y, 0, 0x0048_8CFD)
}

// ---------------------------------------------------------------------------
// sub_442130 / sub_4421E0 / sub_464550: list slot rotation and item flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct ListItem {
    pub field_106: u8,
}

fn menu_slot_step(
    key: u32,
    selector: u32,
    label_first: u32,
    label_second: u32,
    require_first: bool,
    items: &mut [ListItem],
    mut index_of: impl FnMut(u32, u32) -> i32,
    mut count_of: impl FnMut(u32) -> i32,
    mut set_index: impl FnMut(u32, u32, i32),
    mut global_base: impl FnMut() -> u32,
    mut find_item: impl FnMut(u32, u32) -> Option<usize>,
    mut trigger: impl FnMut(Option<usize>),
) -> i32 {
    let index = index_of(key, selector);
    let count = count_of(key);
    if index >= 0 && count > 0 {
        let wrapped = (index + 1) % count;
        set_index(key, selector, wrapped);
        let base = global_base();
        let first = find_item(base, label_first);
        if let Some(item) = first {
            items[item].field_106 = 1;
        } else if !require_first {
            // The retail instruction stores through the returned pointer
            // without a null check.  The model leaves the invalid write out;
            // callers under test always pass a found item.
        }
        let base = global_base();
        let second = find_item(base, label_second);
        trigger(second);
    }
    2
}

/// `sub_442130` @ `0x00442130`.
///
/// The key is the global `dword_7C4B40` (loaded into `EAX`; the incoming `ECX`
/// is unused).  `sub_473180(key,0)` and `sub_473090(key)` gate the update.
/// The slot index becomes `(index+1) % count`, `sub_4731F0(key,0,slot)` is
/// called, then two `sub_492550`/`sub_47EE80` lookups for labels `0x592B56`
/// and `0x592B69`.  The first found item gets `+0x106 = 1`; the second lookup
/// result is passed to `sub_4A6BC0` (a null result is not guarded).  Returns 2.
pub fn sub_442130_upgrade(
    key: u32,
    items: &mut [ListItem],
    index_of: impl FnMut(u32, u32) -> i32,
    count_of: impl FnMut(u32) -> i32,
    set_index: impl FnMut(u32, u32, i32),
    global_base: impl FnMut() -> u32,
    find_item: impl FnMut(u32, u32) -> Option<usize>,
    trigger: impl FnMut(Option<usize>),
) -> i32 {
    menu_slot_step(
        key,
        0,
        0x0059_2B56,
        0x0059_2B69,
        true,
        items,
        index_of,
        count_of,
        set_index,
        global_base,
        find_item,
        trigger,
    )
}

/// `sub_4421E0` @ `0x004421E0`.
///
/// Same shape as `sub_442130` but keyed by global `dword_7C4B94` with
/// selector 1 and labels `0x592B7D`/`0x592B90`.  The `+0x106 = 1` store after
/// the first lookup has no null check in the retail code.  Returns 2.
pub fn sub_4421e0_upgrade(
    key: u32,
    items: &mut [ListItem],
    index_of: impl FnMut(u32, u32) -> i32,
    count_of: impl FnMut(u32) -> i32,
    set_index: impl FnMut(u32, u32, i32),
    global_base: impl FnMut() -> u32,
    find_item: impl FnMut(u32, u32) -> Option<usize>,
    trigger: impl FnMut(Option<usize>),
) -> i32 {
    menu_slot_step(
        key,
        1,
        0x0059_2B7D,
        0x0059_2B90,
        false,
        items,
        index_of,
        count_of,
        set_index,
        global_base,
        find_item,
        trigger,
    )
}

/// `sub_464550` @ `0x00464550`.
///
/// Uses global `dword_68BFD4` as the key, selector 0, labels
/// `0x593DBC`/`0x593DCF`, and the same unchecked `+0x106 = 1` store and
/// `sub_4A6BC0` trigger.  Returns 2.
pub fn sub_464550_upgrade(
    key: u32,
    items: &mut [ListItem],
    index_of: impl FnMut(u32, u32) -> i32,
    count_of: impl FnMut(u32) -> i32,
    set_index: impl FnMut(u32, u32, i32),
    global_base: impl FnMut() -> u32,
    find_item: impl FnMut(u32, u32) -> Option<usize>,
    trigger: impl FnMut(Option<usize>),
) -> i32 {
    menu_slot_step(
        key,
        0,
        0x0059_3DBC,
        0x0059_3DCF,
        false,
        items,
        index_of,
        count_of,
        set_index,
        global_base,
        find_item,
        trigger,
    )
}

// ---------------------------------------------------------------------------
// sub_466C40: menu binding evaluator including POV and table dispatch
// ---------------------------------------------------------------------------

/// `sub_466C40` @ `0x00466C40`.
///
/// A signed low byte is the binding kind.  Kind 4 (keyboard) extracts the scan
/// code as `(binding << 8) >> 16`, checks `keyboard_scan[scan]`, and also maps
/// stick bits for scan codes 75,77,72,80,28 to bits 4,8,1,2,0x10 of
/// `dword_682B80`.  Kind 1 calls `sub_466B00(binding)` and returns 255 only
/// when it is `> 128`.  Other kinds tail-call the table at `0x5B2B78`:
/// 0 -> `sub_466D30` (returns 0), 2 -> `sub_466A70` (button), 3 ->
/// `sub_466AB0` (POV), 5 -> this same function again with the same binding
/// (a non-returning self-loop), 6..127 -> `0xFFFFFFFF` (invalid target).
/// The POV evaluator compares `(binding>>8)&0xFFF` with
/// `dword_682BF8[33*(binding>>28) + ((binding>>20)&0xFF)]`.  Valid returns are
/// 0 or 255.
pub fn sub_466c40_upgrade(
    binding: u32,
    axis_states: &[i32],
    button_states: &[u8],
    keyboard_scan: &[u8; 128],
    stick_bits: u32,
    pov_states: &[i32],
) -> i32 {
    let kind = binding as u8 as i8 as i32;
    if kind == 4 {
        let scan = (binding.wrapping_shl(8) >> 16) as usize;
        let key_hit = keyboard_scan.get(scan).copied().unwrap_or(0) != 0;
        let stick_hit = stick_bits != 0
            && ((scan == 75 && stick_bits & 0x04 != 0)
                || (scan == 77 && stick_bits & 0x08 != 0)
                || (scan == 72 && stick_bits & 0x01 != 0)
                || (scan == 80 && stick_bits & 0x02 != 0)
                || (scan == 28 && stick_bits & 0x10 != 0));
        return if key_hit || stick_hit { 255 } else { 0 };
    }
    if kind == 1 {
        return if i32::from(eval_axis_value(binding, axis_states)) > 128 {
            255
        } else {
            0
        };
    }
    match kind {
        0 => 0,
        2 => i32::from(eval_button_value(binding, button_states)),
        3 => {
            let device = (binding >> 28) as usize;
            let axis = ((binding >> 20) & 0xFF) as usize;
            let value = ((binding >> 8) & 0xFFF) as i32;
            let expected = pov_states.get(device * 33 + axis).copied().unwrap_or(0);
            if value == expected {
                255
            } else {
                0
            }
        }
        5 => loop {
            // The retail table entry for kind 5 is 0x466C40 itself, so this
            // tail call repeats with the unchanged binding forever.
            std::hint::spin_loop();
        },
        _ => panic!("sub_466C40 table entry is not a callable function"),
    }
}

// ---------------------------------------------------------------------------
// sub_46E2D0 / sub_46E350 / sub_46E450 / sub_46E3D0: device opcode dispatch
// ---------------------------------------------------------------------------

const OPCODE_4: i32 = 4;
const OPCODE_8: i32 = 8;
const OPCODE_16: i32 = 16;
const OPCODE_32: i32 = 32;

fn device_command(
    slot: i32,
    opcode: i32,
    present: &[bool; 16],
    flags: &[u32; 16],
    prepare: bool,
    submit: &mut impl FnMut(usize, i32) -> i32,
    before_submit: &mut impl FnMut(),
) -> i32 {
    if slot == 16 || slot == 19 {
        let mut result = 0;
        for child in 0..16 {
            result = device_command(
                child as i32,
                opcode,
                present,
                flags,
                prepare,
                submit,
                before_submit,
            );
        }
        return result;
    }
    if (0..16).contains(&slot) && present[slot as usize] {
        let scaled = slot * 17;
        if flags[slot as usize] & 8 != 0 {
            if prepare {
                before_submit();
            }
            return submit(slot as usize, opcode);
        }
        return scaled;
    }
    slot
}

/// `sub_46E2D0` @ `0x0046E2D0`: opcode 4 device dispatch.
///
/// Slots 16 and 19 fan out to 16 recursive calls for slots 0..16; the return
/// value is the result of the final recursive call (slot 15), not 16.  A slot
/// in 0..16 with a non-null entry multiplies the slot index by 17 and, when
/// bit 3 of the 34-byte record at `0x68952C + 34*slot` is set, calls the
/// object's vtable `+0x58` with `(object, opcode)`.  Otherwise the slot index
/// itself is returned.
pub fn sub_46e2d0_upgrade(
    slot: i32,
    present: &[bool; 16],
    flags: &[u32; 16],
    mut submit: impl FnMut(usize, i32) -> i32,
) -> i32 {
    let mut before = || {};
    device_command(
        slot,
        OPCODE_4,
        present,
        flags,
        false,
        &mut submit,
        &mut before,
    )
}

/// `sub_46E350` @ `0x0046E350`: opcode 8 device dispatch (same fan-out).
pub fn sub_46e350_upgrade(
    slot: i32,
    present: &[bool; 16],
    flags: &[u32; 16],
    mut submit: impl FnMut(usize, i32) -> i32,
) -> i32 {
    let mut before = || {};
    device_command(
        slot,
        OPCODE_8,
        present,
        flags,
        false,
        &mut submit,
        &mut before,
    )
}

/// `sub_46E450` @ `0x0046E450`: opcode 32 device dispatch (same fan-out).
pub fn sub_46e450_upgrade(
    slot: i32,
    present: &[bool; 16],
    flags: &[u32; 16],
    mut submit: impl FnMut(usize, i32) -> i32,
) -> i32 {
    let mut before = || {};
    device_command(
        slot,
        OPCODE_32,
        present,
        flags,
        false,
        &mut submit,
        &mut before,
    )
}

/// `sub_46E3D0` @ `0x0046E3D0`: opcode 16, calling `sub_46EA10()` before the
/// vtable submit on a ready slot.
pub fn sub_46e3d0_upgrade(
    slot: i32,
    present: &[bool; 16],
    flags: &[u32; 16],
    mut prepare: impl FnMut(),
    mut submit: impl FnMut(usize, i32) -> i32,
) -> i32 {
    device_command(
        slot,
        OPCODE_16,
        present,
        flags,
        true,
        &mut submit,
        &mut prepare,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn log_buffer() -> Rc<RefCell<Vec<String>>> {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[test]
    fn sub_4b2230_upgrade_gate_current_and_callbacks() {
        let mut applied = 7u32;
        assert_eq!(
            sub_4b2230_upgrade(
                || 0,
                5,
                &mut applied,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
            ),
            0
        );
        assert_eq!(applied, 7);

        assert_eq!(
            sub_4b2230_upgrade(
                || 1,
                7,
                &mut applied,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
            ),
            7
        );
        assert_eq!(applied, 7);

        let log = log_buffer();
        let result = sub_4b2230_upgrade(
            || 1,
            9,
            &mut applied,
            |current| {
                log.borrow_mut().push(format!("resolve:{current}"));
                11
            },
            |current, buffer| {
                log.borrow_mut().push(format!("render:{current}"));
                buffer.push_str("T9");
                22
            },
            |path| {
                log.borrow_mut().push(format!("process:{path}"));
                0x1234
            },
        );
        assert_eq!(result, 0x1234);
        assert_eq!(applied, 9);
        assert_eq!(
            log.borrow().as_slice(),
            ["resolve:9", "render:9", "process:T9"]
        );
    }

    #[test]
    fn sub_4b7170_upgrade_zero_positive_and_negative_suffix() {
        let log = log_buffer();
        let name = sub_4b7170_upgrade(
            12,
            || {
                log.borrow_mut().push("suffix".into());
                0
            },
            |track| {
                log.borrow_mut().push(format!("name:{track}"));
                "UK".to_string()
            },
        );
        assert_eq!(name, "UK");
        assert_eq!(log.borrow().as_slice(), ["suffix", "name:12"]);

        assert_eq!(sub_4b7170_upgrade(4, || 12, |_| "UK".into()), "UK12");
        assert_eq!(sub_4b7170_upgrade(4, || -3, |_| "UK".into()), "UK-3");
    }

    #[test]
    fn sub_4cef70_upgrade_threshold_and_rgb_repack() {
        let log = log_buffer();
        let result = sub_4cef70_upgrade(
            0x1234_5678,
            0xA2,
            |context, rgb| {
                log.borrow_mut()
                    .push(format!("unpack:{context:#x}:{rgb:?}"));
                assert_eq!(rgb, [0x34, 0x56, 0x78, 128]);
                79
            },
            |context, level, rgb| {
                log.borrow_mut()
                    .push(format!("rebuild:{context:#x}:{level}:{rgb:?}"));
                assert_eq!(level, 80);
                assert_eq!(rgb, [0x34, 0x56, 0x78]);
                [10, 11, 12]
            },
        );
        assert_eq!(result, 0xFF0A_0B0C);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "unpack:0xa2:[52, 86, 120, 128]",
                "rebuild:0xa2:80:[52, 86, 120]"
            ]
        );

        let unchanged = sub_4cef70_upgrade(
            0x0012_3456,
            0,
            |_, rgb| {
                assert_eq!(rgb, [0x12, 0x34, 0x56, 128]);
                80
            },
            |_, _, _| panic!("level 80 must take the early return"),
        );
        assert_eq!(unchanged, 0x0012_3456);
    }

    #[test]
    fn sub_49f4f0_upgrade_truncates_and_forwards_draw_arguments() {
        let log = log_buffer();
        let result = sub_49f4f0_upgrade(
            Some("abcdefghij"),
            11,
            22,
            33,
            44,
            0x55,
            8,
            |text| {
                log.borrow_mut().push(format!("measure:{text}"));
                text.len() as i32
            },
            |text, a2, a3, a4, a5, a6| {
                log.borrow_mut()
                    .push(format!("draw:{text}:{a2}:{a3}:{a4}:{a5}:{a6:#x}"));
                0x99
            },
        );
        assert_eq!(result, Some(0x99));
        let entries = log.borrow();
        assert_eq!(entries[0], "measure:abcdefghij");
        assert_eq!(entries.last().unwrap(), "draw:abcde...:11:22:33:44:0x55");

        let long = sub_49f4f0_upgrade(
            Some("abc"),
            1,
            2,
            3,
            4,
            5,
            10,
            |text| text.len() as i32,
            |text, a2, a3, a4, a5, a6| {
                assert_eq!((text, a2, a3, a4, a5, a6), ("abc", 1, 2, 3, 4, 5));
                7
            },
        );
        assert_eq!(long, Some(7));

        let none = sub_49f4f0_upgrade(
            None,
            0,
            0,
            0,
            0,
            0,
            0,
            |_| panic!(),
            |_, _, _, _, _, _| panic!(),
        );
        assert_eq!(none, None);
    }

    #[test]
    fn sub_4af240_upgrade_label_layout_and_callback_arguments() {
        let row = LabelRow {
            field_12: -5,
            field_14: 7,
            text: "row".to_string(),
        };
        let log = log_buffer();
        let result = sub_4af240_upgrade(
            &row,
            0,
            |mode| log.borrow_mut().push(format!("mode:{mode}")),
            |text, arg| {
                log.borrow_mut().push(format!("measure:{text}:{arg}"));
                0x1234_5678
            },
            |args| {
                log.borrow_mut().push(format!("quad:{args:?}"));
                assert_eq!(
                    args,
                    [
                        -5,
                        7,
                        200,
                        200,
                        0xA000_0060u32 as i32,
                        0xA000_0050u32 as i32,
                        0xD000_0020u32 as i32,
                        0xD000_0010u32 as i32,
                    ]
                );
            },
            |text, a2, a3, a4, a5, a6| {
                log.borrow_mut()
                    .push(format!("draw:{text}:{a2}:{a3}:{a4}:{a5}:{a6}"));
                55
            },
        );
        assert_eq!(result, 0);
        let expected = vec![
            "mode:0".to_string(),
            "measure:row:0".to_string(),
            format!(
                "quad:{:?}",
                [
                    -5,
                    7,
                    200,
                    200,
                    0xA000_0060u32 as i32,
                    0xA000_0050u32 as i32,
                    0xD000_0020u32 as i32,
                    0xD000_0010u32 as i32,
                ]
            ),
            "draw:row:95:0:9:5:-13305387".to_string(),
        ];
        assert_eq!(log.borrow().as_slice(), expected.as_slice());

        let _ = sub_4af240_upgrade(
            &row,
            1,
            |_| {},
            |_, _| 0,
            |_| {},
            |_, _, _, _, _, a6| {
                assert_eq!(a6, -1);
                0
            },
        );
    }

    #[test]
    fn sub_4b9390_upgrade_clamps_quantizes_and_updates_word() {
        let mut widget = FractionWidget {
            base: 2.0,
            value: 0.0,
            field_9e_dword: (7u32 << 16) | 0x1234,
            has_callback: true,
        };
        let log = log_buffer();
        let result = sub_4b9390_upgrade(
            &mut widget,
            0.25,
            0x77,
            |base, fraction| {
                assert_eq!(base, 2.0);
                assert_eq!(fraction, 0.25);
                base * fraction
            },
            |w| {
                assert_eq!(w.value, 0.5);
                20
            },
            |_| 10,
            |w| log.borrow_mut().push(format!("cb:{:x}", w.field_9e_dword)),
        );
        assert_eq!(result, 0x77);
        assert_eq!(widget.value, 0.5);
        assert_eq!(widget.field_9e_dword, (7u32 << 16) | 27);
        assert_eq!(log.borrow().as_slice(), ["cb:7001b"]);

        let mut clamped = FractionWidget {
            base: 1.0,
            value: 0.0,
            field_9e_dword: 0,
            has_callback: false,
        };
        let _ = sub_4b9390_upgrade(
            &mut clamped,
            2.0,
            1,
            |_, fraction| {
                assert_eq!(fraction, 1.0);
                1.0
            },
            |_| 0,
            |_| 0,
            |_| panic!(),
        );
        let _ = sub_4b9390_upgrade(
            &mut clamped,
            -2.0,
            2,
            |_, fraction| {
                assert_eq!(fraction, 0.0);
                0.0
            },
            |_| 0,
            |_| 0,
            |_| panic!(),
        );
    }

    #[test]
    fn sub_4b9450_upgrade_position_fraction_and_negative_zero() {
        let mut seen = Vec::new();
        for (position, max, expected) in [
            (25, 100, 0.25f32),
            (0, 100, 0.0),
            (100, 100, 1.0),
            (150, 100, 1.0),
            (-5, 100, 0.0),
        ] {
            let mut widget = FractionWidget {
                base: 1.0,
                value: 0.0,
                field_9e_dword: 0,
                has_callback: false,
            };
            let result = sub_4b9450_upgrade(
                &mut widget,
                position,
                9,
                max,
                |base, fraction| {
                    seen.push(fraction);
                    assert_eq!(base, 1.0);
                    fraction
                },
                |_| 20,
                |_| 10,
                |_| panic!(),
            );
            assert_eq!(result, 9);
            assert_eq!(seen.last().copied(), Some(expected));
            assert_eq!(widget.value, expected);
            assert_eq!(widget.field_9e_dword & 0xFFFF, 30);
        }
        assert_eq!(seen, vec![0.25, 0.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn sub_47f400_upgrade_scaled_pair_and_notify_arguments() {
        let mut slot = ScaledPairSlot::default();
        let log = log_buffer();
        let result = sub_47f400_upgrade(&mut slot, 0.1234, 0.8765, 3, 4, |a4, a5, value, kind| {
            log.borrow_mut().push(format!("{a4}:{a5}:{value}:{kind}"));
            1000 + kind
        });
        assert_eq!(result, 1000);
        assert_eq!(
            slot,
            ScaledPairSlot {
                field_0: 87,
                field_4: 12
            }
        );
        assert_eq!(log.borrow().as_slice(), ["3:4:12:1", "3:4:87:0"]);

        let mut same_log = log_buffer();
        let same = sub_47f400_upgrade(&mut slot, 0.1234, 0.8765, 3, 4, |a4, a5, value, kind| {
            same_log
                .borrow_mut()
                .push(format!("{a4}:{a5}:{value}:{kind}"));
            99
        });
        assert_eq!(same, 87);
        assert!(same_log.borrow().is_empty());

        let mut first_only_log = log_buffer();
        let first_only = sub_47f400_upgrade(&mut slot, 0.199, 0.8765, 5, 6, |_, _, value, kind| {
            first_only_log.borrow_mut().push(format!("{value}:{kind}"));
            if kind == 1 {
                31
            } else {
                32
            }
        });
        assert_eq!(first_only, 87);
        assert_eq!(slot.field_4, 19);
        assert_eq!(first_only_log.borrow().as_slice(), ["19:1"]);

        let mut second_only_log = log_buffer();
        let second_only = sub_47f400_upgrade(&mut slot, 0.199, 0.25, 5, 6, |_, _, value, kind| {
            second_only_log.borrow_mut().push(format!("{value}:{kind}"));
            if kind == 0 {
                41
            } else {
                42
            }
        });
        assert_eq!(second_only, 41);
        assert_eq!(slot.field_0, 25);
        assert_eq!(second_only_log.borrow().as_slice(), ["25:0"]);

        let mut negative = ScaledPairSlot::default();
        let _ = sub_47f400_upgrade(&mut negative, -0.5, -0.019, 0, 0, |_, _, _, _| 0);
        assert_eq!(
            negative,
            ScaledPairSlot {
                field_0: -1,
                field_4: -50
            }
        );
    }

    #[test]
    fn sub_401bf0_upgrade_guard_counter_round_and_return() {
        let mut agent = SpawnAgent {
            field_0: 9,
            field_18_max: 10,
            field_28_counter: 2,
            field_3c: 0,
            field_64: 8,
        };
        let called = Rc::new(RefCell::new(0usize));
        let called_ref = Rc::clone(&called);
        assert_eq!(
            sub_401bf0_upgrade(
                0x1234,
                false,
                Some(&mut agent),
                || panic!(),
                || called_ref.borrow_mut().clone_from(&0),
                || panic!(),
            ),
            0x1234
        );
        assert_eq!(*called.borrow(), 0);
        assert_eq!(
            sub_401bf0_upgrade(0x5678, true, None, || panic!(), || panic!(), || panic!()),
            0x5678
        );

        let mut skipped = SpawnAgent {
            field_0: 3,
            field_18_max: 4,
            field_28_counter: 5,
            field_3c: 1,
            field_64: 6,
        };
        assert_eq!(
            sub_401bf0_upgrade(
                0x9999,
                true,
                Some(&mut skipped),
                || panic!(),
                || called.borrow_mut().clone_from(&1),
                || 77,
            ),
            77
        );
        assert_eq!(
            (
                skipped.field_0,
                skipped.field_18_max,
                skipped.field_28_counter
            ),
            (3, 4, 5)
        );
        assert_eq!(skipped.field_64, 6);

        let result = sub_401bf0_upgrade(
            0xAAAA,
            true,
            Some(&mut agent),
            || 12.5,
            || called.borrow_mut().clone_from(&2),
            || 88,
        );
        assert_eq!(result, 88);
        assert_eq!(agent.field_28_counter, 3);
        assert_eq!(agent.field_18_max, 12);
        assert_eq!(agent.field_0, 0);
        assert_eq!(agent.field_64, 0);

        let shrink = sub_401bf0_upgrade(0, true, Some(&mut agent), || 9.9, || {}, || 1);
        assert_eq!(shrink, 1);
        assert_eq!(agent.field_28_counter, 4);
        assert_eq!(agent.field_18_max, 12);
        assert_eq!(agent.field_0, 0);
        assert_eq!(agent.field_64, 0);

        let raised = sub_401bf0_upgrade(0, true, Some(&mut agent), || 13.5, || {}, || 2);
        assert_eq!(raised, 2);
        assert_eq!(agent.field_18_max, 14);
    }

    #[test]
    fn sub_40b750_upgrade_detach_events_and_target_clear() {
        let mut entities = vec![
            DetachEntity {
                id: 0,
                field_364_parent: 0,
            },
            DetachEntity {
                id: 1,
                field_364_parent: 0,
            },
            DetachEntity {
                id: 2,
                field_364_parent: 1,
            },
            DetachEntity {
                id: 3,
                field_364_parent: 0,
            },
        ];
        let mut target = DetachTarget {
            field_6ec_target: 99,
            flags_6c4: 0,
        };
        let log = log_buffer();
        let result = sub_40b750_upgrade(
            &mut entities,
            1,
            &mut target,
            |entity, code, third| {
                log.borrow_mut().push(format!("{entity}:{code}:{third}"));
            },
            || 42,
        );
        assert_eq!(result, 42);
        assert_eq!(entities[2].field_364_parent, 0);
        assert_eq!(
            entities
                .iter()
                .map(|e| e.field_364_parent)
                .collect::<Vec<_>>(),
            vec![0, 0, 0, 0]
        );
        assert_eq!(log.borrow().as_slice(), ["2:21:2", "1:29:1"]);
        assert_eq!(target.field_6ec_target, 0);

        let mut guarded_target = DetachTarget {
            field_6ec_target: 99,
            flags_6c4: 0x10,
        };
        let _ = sub_40b750_upgrade(&mut entities, 1, &mut guarded_target, |_, _, _| {}, || 0);
        assert_eq!(guarded_target.field_6ec_target, 99);
    }

    #[test]
    fn sub_408260_upgrade_kind_dispatch_and_environment_return() {
        let entities = vec![
            SwitchEntity {
                id: 10,
                agent_id: 7,
                kind: 3,
                extra: None,
            },
            SwitchEntity {
                id: 11,
                agent_id: 7,
                kind: 4,
                extra: Some(555),
            },
            SwitchEntity {
                id: 12,
                agent_id: 7,
                kind: 4,
                extra: None,
            },
            SwitchEntity {
                id: 13,
                agent_id: 7,
                kind: 7,
                extra: None,
            },
            SwitchEntity {
                id: 14,
                agent_id: 7,
                kind: 4,
                extra: Some(556),
            },
            SwitchEntity {
                id: 15,
                agent_id: 8,
                kind: 3,
                extra: None,
            },
            SwitchEntity {
                id: 16,
                agent_id: 7,
                kind: 2,
                extra: None,
            },
        ];
        let envs = vec![
            EnvironmentEntity {
                id: 20,
                resource_ref: 7,
                kind: 5,
            },
            EnvironmentEntity {
                id: 21,
                resource_ref: 7,
                kind: 4,
            },
            EnvironmentEntity {
                id: 22,
                resource_ref: 8,
                kind: 5,
            },
        ];
        let log = log_buffer();
        let result = sub_408260_upgrade(
            7,
            &entities,
            &envs,
            |extra| log.borrow_mut().push(format!("extra:{extra}")),
            |entity| log.borrow_mut().push(format!("reset:{entity}")),
            |entity| log.borrow_mut().push(format!("kind7:{entity}")),
            |env| log.borrow_mut().push(format!("env:{env}")),
        );
        assert_eq!(result, 3);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "reset:10",
                "extra:555",
                "reset:11",
                "reset:12",
                "kind7:13",
                "extra:556",
                "reset:14",
                "env:20"
            ]
        );
        assert_eq!(
            sub_408260_upgrade(
                0,
                &entities,
                &envs,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
            ),
            0
        );
    }

    #[test]
    fn sub_4a7f60_upgrade_filter_keys_and_enter_dispatch() {
        assert_eq!(
            sub_4a7f60_upgrade(
                false,
                0xAA,
                13,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                || panic!(),
            ),
            0
        );
        for key in [19200i16, 19712, 32] {
            assert_eq!(
                sub_4a7f60_upgrade(
                    true,
                    0xAA,
                    key,
                    |_| panic!(),
                    |_| panic!(),
                    |_| panic!(),
                    || panic!(),
                ),
                2
            );
        }
        assert_eq!(
            sub_4a7f60_upgrade(
                true,
                0xAA,
                65,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                || panic!(),
            ),
            0
        );
        let log = log_buffer();
        assert_eq!(
            sub_4a7f60_upgrade(
                true,
                0xAA,
                13,
                |a1| {
                    log.borrow_mut().push(format!("select:{a1}"));
                    4
                },
                |selected| log.borrow_mut().push(format!("activate:{selected}")),
                |_| panic!(),
                || panic!(),
            ),
            0
        );
        assert_eq!(log.borrow().as_slice(), ["select:170", "activate:4"]);

        log.borrow_mut().clear();
        assert_eq!(
            sub_4a7f60_upgrade(
                true,
                0xAA,
                13,
                |a1| {
                    log.borrow_mut().push(format!("select:{a1}"));
                    -1
                },
                |_| panic!(),
                |a1| {
                    log.borrow_mut().push(format!("confirmable:{a1}"));
                    1
                },
                || log.borrow_mut().push("confirm".into()),
            ),
            0
        );
        assert_eq!(
            log.borrow().as_slice(),
            ["select:170", "confirmable:170", "confirm"]
        );

        log.borrow_mut().clear();
        assert_eq!(
            sub_4a7f60_upgrade(
                true,
                0xAA,
                13,
                |_| {
                    log.borrow_mut().push("select".into());
                    -1
                },
                |_| panic!(),
                |_| {
                    log.borrow_mut().push("confirmable".into());
                    0
                },
                || panic!(),
            ),
            0
        );
        assert_eq!(log.borrow().as_slice(), ["select", "confirmable"]);
    }

    #[test]
    fn sub_46d630_upgrade_viewport_clamp_and_cursor_contract() {
        let mut bounds = ViewportRect {
            min_x: 0,
            min_y: 0,
            max_x: 3840,
            max_y: 2160,
            out_x: 5,
            out_y: 6,
        };
        assert_eq!(
            sub_46d630_upgrade(365, 460, &mut bounds, None, |_, _, _, _| panic!()),
            365
        );
        assert_eq!((bounds.out_x, bounds.out_y), (5, 6));

        let log = log_buffer();
        let mut get_cursor = |this: u32, selector: i32, cursor: &mut i32, arg3: i32| {
            log.borrow_mut()
                .push(format!("cursor:{this:#x}:{selector}:{cursor}:{arg3}"));
            *cursor = 777;
            1
        };
        assert_eq!(
            sub_46d630_upgrade(365, 460, &mut bounds, Some(0x9000), &mut get_cursor),
            460
        );
        assert_eq!((bounds.out_x, bounds.out_y), (365, 460));
        assert_eq!(
            sub_46d630_upgrade(-5, 5000, &mut bounds, Some(0x9000), &mut get_cursor),
            5000
        );
        assert_eq!((bounds.out_x, bounds.out_y), (0, 2160));
        assert_eq!(
            sub_46d630_upgrade(5000, -5, &mut bounds, Some(0x9000), &mut get_cursor),
            -5
        );
        assert_eq!((bounds.out_x, bounds.out_y), (3840, 0));
        assert_eq!(
            log.borrow().as_slice(),
            [
                "cursor:0x9000:16:-1:0",
                "cursor:0x9000:16:-1:0",
                "cursor:0x9000:16:-1:0"
            ]
        );
    }

    #[test]
    fn sub_49ab30_upgrade_outer_inner_sweep_and_return() {
        let mut items = [
            CleanupItem { word_800: 0xFFFF },
            CleanupItem { word_800: 0xFFFF },
            CleanupItem { word_800: 0xFFFF },
        ];
        let log = log_buffer();
        let result = sub_49ab30_upgrade(
            &mut items,
            |i, outer| {
                if i == 0 || i == 18 {
                    log.borrow_mut().push(format!("row:{i}:{outer}"));
                }
            },
            || log.borrow_mut().push("clear".into()),
            || log.borrow_mut().push("reset".into()),
            |j| match j {
                0 => Some(2),
                1 => Some(0),
                _ => None,
            },
        );
        assert_eq!(result, 2);
        assert_eq!(items[0].word_800, 0);
        assert_eq!(items[1].word_800, 0xFFFF);
        assert_eq!(items[2].word_800, 0);
        let entries = log.borrow();
        assert_eq!(entries.iter().filter(|s| *s == "clear").count(), 57);
        assert_eq!(entries.iter().filter(|s| *s == "reset").count(), 57);
        assert_eq!(entries[0], "row:0:0");
        assert_eq!(entries[1], "clear");
        assert_eq!(entries[2], "reset");
        let rows: Vec<_> = entries.iter().filter(|s| s.starts_with("row:")).collect();
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0], "row:0:0");
        assert_eq!(rows[1], "row:18:0");
        assert_eq!(rows[2], "row:0:1");
        assert_eq!(rows.last().unwrap(), &"row:18:2");
    }

    #[test]
    fn sub_45e4c0_upgrade_header_validation_and_release_contract() {
        let log = log_buffer();
        let mut slot = 77u32;
        let mut length = 11u32;
        let result = sub_45e4c0_upgrade(
            0x1234,
            &mut slot,
            &mut length,
            |old| log.borrow_mut().push(format!("pre:{old}")),
            |a1, slot, out1, out2| {
                log.borrow_mut().push(format!("prepare:{a1:#x}"));
                assert_eq!(*slot, 77);
                *slot = 88;
                *out1 = 5;
                *out2 = 6;
            },
            |slot_value, header| {
                log.borrow_mut().push(format!("validate:{slot_value}"));
                assert_eq!(header.len(), 16);
                header[0] = 0xAB;
                true
            },
            |header| {
                log.borrow_mut().push(format!("header:{:x}", header[0]));
                header[0] == 0xAB
            },
            |slot_value| log.borrow_mut().push(format!("release:{slot_value}")),
        );
        assert_eq!(result, 88);
        assert_eq!(slot, 88);
        assert_eq!(
            log.borrow().as_slice(),
            ["pre:77", "prepare:0x1234", "validate:88", "header:ab"]
        );

        for (valid, header_ok, length_value) in [
            (false, true, 11u32),
            (true, false, 11u32),
            (true, true, 10u32),
        ] {
            let log = log_buffer();
            let mut slot = 5u32;
            let mut length = length_value;
            let result = sub_45e4c0_upgrade(
                1,
                &mut slot,
                &mut length,
                |_| {},
                |_, slot, _, _| *slot = 6,
                |_, header| {
                    header[0] = 1;
                    valid
                },
                |_| header_ok,
                |slot_value| log.borrow_mut().push(format!("release:{slot_value}")),
            );
            assert_eq!(result, 0);
            assert_eq!(slot, 0);
            assert_eq!(log.borrow().as_slice(), ["release:6"]);
        }

        let log = log_buffer();
        let mut slot = 0u32;
        let mut length = 11u32;
        assert_eq!(
            sub_45e4c0_upgrade(
                0,
                &mut slot,
                &mut length,
                |_| panic!(),
                |_, _, _, _| {},
                |_, _| false,
                |_| panic!(),
                |slot_value| log.borrow_mut().push(format!("release:{slot_value}")),
            ),
            0
        );
        assert_eq!(log.borrow().as_slice(), ["release:0"]);
    }

    #[test]
    fn sub_4676c0_upgrade_timer_threshold_and_callbacks() {
        let log = log_buffer();
        let mut pair = TimerPair {
            base_x: 100,
            base_y: -50,
            delta_x: 9,
            delta_y: 9,
        };
        let result = sub_4676c0_upgrade(
            1000,
            0,
            &mut pair,
            || log.borrow_mut().push("scale".into()),
            || {
                log.borrow_mut().push("update".into());
                77
            },
            || {
                log.borrow_mut().push("zero".into());
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!((pair.delta_x, pair.delta_y), (0, 0));
        assert_eq!(log.borrow().as_slice(), ["scale", "update", "zero"]);

        log.borrow_mut().clear();
        let mut pair = TimerPair {
            base_x: 100,
            base_y: -50,
            delta_x: 0,
            delta_y: 0,
        };
        let result = sub_4676c0_upgrade(
            64,
            0,
            &mut pair,
            || log.borrow_mut().push("scale".into()),
            || {
                log.borrow_mut().push("update".into());
                77
            },
            || panic!(),
        );
        assert_eq!(result, 77);
        assert_eq!((pair.delta_x, pair.delta_y), (-50, 25));
        assert_eq!(log.borrow().as_slice(), ["scale", "update"]);

        let mut pair = TimerPair {
            base_x: 100,
            base_y: -100,
            delta_x: 0,
            delta_y: 0,
        };
        assert_eq!(sub_4676c0_upgrade(127, 0, &mut pair, || {}, || 1, || 2), 1);
        assert_eq!((pair.delta_x, pair.delta_y), (-1, 1));
    }

    #[test]
    fn sub_4a66c0_upgrade_mode_placement_and_screen_text_sources() {
        let table_a: Vec<String> = (0..10).map(|i| format!("A{i}")).collect();
        let table_b: Vec<String> = (0..10).map(|i| format!("B{i}")).collect();
        let table_c: Vec<String> = (0..10).map(|i| format!("C{i}")).collect();
        let a: Vec<&str> = table_a.iter().map(String::as_str).collect();
        let b: Vec<&str> = table_b.iter().map(String::as_str).collect();
        let c: Vec<&str> = table_c.iter().map(String::as_str).collect();
        let names = Rc::new(RefCell::new(Vec::new()));
        let draws = Rc::new(RefCell::new(Vec::new()));
        let names_ref = Rc::clone(&names);
        let draws_ref = Rc::clone(&draws);
        let result = sub_4a66c0_upgrade(
            4,
            0,
            &a,
            &b,
            &c,
            move |arg| {
                names_ref.borrow_mut().push(arg);
                "curr".to_string()
            },
            move |text, x, a3, y, a5, a6| {
                draws_ref
                    .borrow_mut()
                    .push((text.to_string(), x, a3, y, a5, a6));
                321
            },
        );
        assert_eq!(result, 321);
        assert_eq!(names.borrow().as_slice(), [0x20F]);
        assert_eq!(
            draws.borrow().as_slice(),
            [("A4 curr".to_string(), 200, 0, 430, 0, 0x48_8CFD)]
        );

        for (mode, screen_mode, expected_text, x, y) in [
            (0, 1, "B0 km", 250, 410),
            (7, 2, "B7 km", 250, 410),
            (8, 5, "B8 km", 250, 410),
            (3, 3, "C3 km", 465, 390),
            (1, 4, "C1 km", 465, 390),
        ] {
            let mut drawn = None;
            let result = sub_4a66c0_upgrade(
                mode,
                screen_mode,
                &a,
                &b,
                &c,
                |_| panic!(),
                |text, x, a3, y, a5, a6| {
                    drawn = Some((text.to_string(), x, a3, y, a5, a6));
                    7
                },
            );
            assert_eq!(result, 7);
            assert_eq!(
                drawn,
                Some((expected_text.to_string(), x, 0, y, 0, 0x48_8CFD))
            );
        }
    }

    fn run_menu_step(
        which: u32,
        index: i32,
        count: i32,
        items: &mut [ListItem],
    ) -> (i32, Vec<String>) {
        let log = log_buffer();
        let log_ref = Rc::clone(&log);
        let log_ref2 = Rc::clone(&log);
        let log_ref3 = Rc::clone(&log);
        let log_ref4 = Rc::clone(&log);
        let log_ref5 = Rc::clone(&log);
        let log_ref6 = Rc::clone(&log);
        let mut index_of = move |key: u32, selector: u32| {
            log_ref
                .borrow_mut()
                .push(format!("index:{key:x}:{selector}"));
            index
        };
        let mut count_of = move |key: u32| {
            log_ref2.borrow_mut().push(format!("count:{key:x}"));
            count
        };
        let mut set_index = move |key: u32, selector: u32, slot: i32| {
            log_ref3
                .borrow_mut()
                .push(format!("set:{key:x}:{selector}:{slot}"));
        };
        let mut global_base = move || {
            log_ref4.borrow_mut().push("global".into());
            0x777
        };
        let mut find_item = move |base: u32, label: u32| {
            log_ref5.borrow_mut().push(format!("find:{base}:{label:x}"));
            match (which, label) {
                (0, 0x592B56) => Some(2),
                (0, 0x592B69) => Some(1),
                (1, 0x592B7D) => Some(0),
                (1, 0x592B90) => Some(3),
                (2, 0x593DBC) => Some(1),
                (2, 0x593DCF) => Some(2),
                _ => None,
            }
        };
        let mut trigger = move |item: Option<usize>| {
            log_ref6.borrow_mut().push(format!("trigger:{item:?}"));
        };
        let key = 0x1234;
        let result = match which {
            0 => sub_442130_upgrade(
                key,
                items,
                &mut index_of,
                &mut count_of,
                &mut set_index,
                &mut global_base,
                &mut find_item,
                &mut trigger,
            ),
            1 => sub_4421e0_upgrade(
                key,
                items,
                &mut index_of,
                &mut count_of,
                &mut set_index,
                &mut global_base,
                &mut find_item,
                &mut trigger,
            ),
            _ => sub_464550_upgrade(
                key,
                items,
                &mut index_of,
                &mut count_of,
                &mut set_index,
                &mut global_base,
                &mut find_item,
                &mut trigger,
            ),
        };
        drop(index_of);
        drop(count_of);
        drop(set_index);
        drop(global_base);
        drop(find_item);
        drop(trigger);
        let entries = log.borrow().clone();
        (result, entries)
    }

    #[test]
    fn sub_442130_4421e0_464550_upgrade_list_slot_rotation_and_labels() {
        let mut items = [ListItem::default(); 4];
        let (result, entries) = run_menu_step(0, 3, 5, &mut items);
        assert_eq!(result, 2);
        assert_eq!(items[2].field_106, 1);
        assert_eq!(
            entries,
            [
                "index:1234:0",
                "count:1234",
                "set:1234:0:4",
                "global",
                "find:1911:592b56",
                "global",
                "find:1911:592b69",
                "trigger:Some(1)"
            ]
        );

        let mut items = [ListItem::default(); 4];
        let (result, entries) = run_menu_step(1, 4, 5, &mut items);
        assert_eq!(result, 2);
        assert_eq!(items[0].field_106, 1);
        assert_eq!(
            entries,
            [
                "index:1234:1",
                "count:1234",
                "set:1234:1:0",
                "global",
                "find:1911:592b7d",
                "global",
                "find:1911:592b90",
                "trigger:Some(3)"
            ]
        );

        let mut items = [ListItem::default(); 4];
        let (result, entries) = run_menu_step(2, 2, 5, &mut items);
        assert_eq!(result, 2);
        assert_eq!(items[1].field_106, 1);
        assert_eq!(
            entries,
            [
                "index:1234:0",
                "count:1234",
                "set:1234:0:3",
                "global",
                "find:1911:593dbc",
                "global",
                "find:1911:593dcf",
                "trigger:Some(2)"
            ]
        );

        let mut items = [ListItem::default(); 4];
        let (result, entries) = run_menu_step(0, -1, 5, &mut items);
        assert_eq!(result, 2);
        assert_eq!(entries, ["index:1234:0", "count:1234"]);
        assert!(items.iter().all(|item| item.field_106 == 0));

        let mut items = [ListItem::default(); 4];
        let (result, entries) = run_menu_step(0, 1, 0, &mut items);
        assert_eq!(result, 2);
        assert_eq!(entries, ["index:1234:0", "count:1234"]);
    }

    #[test]
    fn sub_466c40_upgrade_all_kinds_and_pov() {
        let axis_states = vec![0i32; 33];
        let button_states = vec![0u8; 132];
        let mut keyboard_scan = [0u8; 128];
        let pov_states = vec![0i32; 66];

        // Kind 4 keyboard scan plus the five stick-arrow mappings.
        let keyboard_binding = 0x0000_4B04u32;
        assert_eq!(
            sub_466c40_upgrade(
                keyboard_binding,
                &axis_states,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            0
        );
        keyboard_scan[0x4B] = 1;
        assert_eq!(
            sub_466c40_upgrade(
                keyboard_binding,
                &axis_states,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            255
        );
        keyboard_scan[0x4B] = 0;
        assert_eq!(
            sub_466c40_upgrade(
                keyboard_binding,
                &axis_states,
                &button_states,
                &keyboard_scan,
                0x04,
                &pov_states,
            ),
            255
        );
        for (scan, bit) in [
            (75u32, 0x04u32),
            (77, 0x08),
            (72, 0x01),
            (80, 0x02),
            (28, 0x10),
        ] {
            let binding = 0x0000_0004u32 | (scan << 8);
            assert_eq!(
                sub_466c40_upgrade(
                    binding,
                    &axis_states,
                    &button_states,
                    &keyboard_scan,
                    bit,
                    &pov_states,
                ),
                255
            );
            assert_eq!(
                sub_466c40_upgrade(
                    binding,
                    &axis_states,
                    &button_states,
                    &keyboard_scan,
                    bit << 1,
                    &pov_states,
                ),
                0
            );
        }
        let high_scan = 0x4200_3004u32;
        assert_eq!(((high_scan.wrapping_shl(8)) >> 16) as usize, 0x30);
        keyboard_scan[0x30] = 1;
        assert_eq!(
            sub_466c40_upgrade(
                high_scan,
                &axis_states,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            255
        );
        keyboard_scan[0x30] = 0;

        // Kind 1 axis: exactly 129 maps to 255, 128 does not.
        let mut axes = vec![0i32; 33];
        let axis_binding = 0x00FF_0001u32;
        axes[0] = 126 << 8;
        let _ = &axes;
        assert_eq!(
            sub_466c40_upgrade(
                axis_binding,
                &axes,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            255
        );
        axes[0] = 127 << 8;
        assert_eq!(
            sub_466c40_upgrade(
                axis_binding,
                &axes,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            0
        );
        axes[0] = 200 << 8;
        assert_eq!(
            sub_466c40_upgrade(
                axis_binding,
                &axes,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            0
        );

        // Kind 0 and kind 2.
        assert_eq!(
            sub_466c40_upgrade(
                0x1234_5600,
                &axes,
                &button_states,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            0
        );
        let mut buttons = vec![0u8; 132];
        let button_binding = 0x0000_0502u32;
        assert_eq!(
            sub_466c40_upgrade(
                button_binding,
                &axes,
                &buttons,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            0
        );
        buttons[5] = 1;
        assert_eq!(
            sub_466c40_upgrade(
                button_binding,
                &axes,
                &buttons,
                &keyboard_scan,
                0,
                &pov_states,
            ),
            255
        );

        // Kind 3 POV: value bits 8..19 compared with table[33*device+axis].
        let mut pov = vec![0i32; 66];
        let pov_binding = 0x1021_2303u32;
        assert_eq!((pov_binding >> 20) & 0xFF, 2);
        assert_eq!((pov_binding >> 8) & 0xFFF, 0x123);
        assert_eq!(
            sub_466c40_upgrade(pov_binding, &axes, &buttons, &keyboard_scan, 0, &pov,),
            0
        );
        pov[35] = 0x123;
        assert_eq!(
            sub_466c40_upgrade(pov_binding, &axes, &buttons, &keyboard_scan, 0, &pov,),
            255
        );
        pov[35] = 0x124;
        assert_eq!(
            sub_466c40_upgrade(pov_binding, &axes, &buttons, &keyboard_scan, 0, &pov,),
            0
        );
        assert_eq!(
            sub_466c40_upgrade(0x0000_0003, &axes, &buttons, &keyboard_scan, 0, &pov,),
            255
        );
        pov[0] = 1;
        assert_eq!(
            sub_466c40_upgrade(0x0000_0003, &axes, &buttons, &keyboard_scan, 0, &pov,),
            0
        );
    }

    #[test]
    #[should_panic(expected = "not a callable")]
    fn sub_466c40_upgrade_invalid_kind_faults() {
        let axis_states = vec![0i32; 33];
        let button_states = vec![0u8; 132];
        let keyboard_scan = [0u8; 128];
        let _ = sub_466c40_upgrade(
            0x0000_0006,
            &axis_states,
            &button_states,
            &keyboard_scan,
            0,
            &[],
        );
    }

    #[test]
    fn sub_46e2d0_family_upgrade_opcode_fanout_and_results() {
        let mut present = [true; 16];
        let mut flags = [0u32; 16];
        let mut submitted = Vec::new();
        let mut submit = |slot: usize, opcode: i32| {
            submitted.push((slot, opcode));
            1000 + opcode
        };
        flags[3] = 8;
        assert_eq!(sub_46e2d0_upgrade(3, &present, &flags, &mut submit), 1004);
        assert_eq!(sub_46e350_upgrade(3, &present, &flags, &mut submit), 1008);
        assert_eq!(sub_46e450_upgrade(3, &present, &flags, &mut submit), 1032);
        assert_eq!(submitted, [(3, 4), (3, 8), (3, 32)]);

        let mut prepared = Vec::new();
        let order = Rc::new(RefCell::new(Vec::new()));
        let order_prepare = Rc::clone(&order);
        let order_submit = Rc::clone(&order);
        let result = sub_46e3d0_upgrade(
            3,
            &present,
            &flags,
            || {
                prepared.push(3);
                order_prepare.borrow_mut().push("prepare");
            },
            |slot, opcode| {
                order_submit.borrow_mut().push("submit");
                assert_eq!((slot, opcode), (3, 16));
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(prepared, [3]);
        assert_eq!(order.borrow().as_slice(), ["prepare", "submit"]);

        flags[3] = 0;
        assert_eq!(sub_46e2d0_upgrade(3, &present, &flags, |_, _| panic!()), 51);
        present[3] = false;
        assert_eq!(sub_46e2d0_upgrade(3, &present, &flags, |_, _| panic!()), 3);
        assert_eq!(
            sub_46e2d0_upgrade(20, &present, &flags, |_, _| panic!()),
            20
        );
        assert_eq!(
            sub_46e2d0_upgrade(-1, &present, &flags, |_, _| panic!()),
            -1
        );

        // Slot 16 and 19 fan out to all 16 child slots; the return is the
        // final child result, not the slot value 16.
        let all_present = [true; 16];
        let zero_flags = [0u32; 16];
        assert_eq!(
            sub_46e2d0_upgrade(16, &all_present, &zero_flags, |_, _| panic!()),
            255
        );
        assert_eq!(
            sub_46e2d0_upgrade(19, &all_present, &zero_flags, |_, _| panic!()),
            255
        );
        let mut fanout_flags = [0u32; 16];
        fanout_flags[15] = 8;
        let mut calls = 0;
        let fanout_result = sub_46e2d0_upgrade(16, &all_present, &fanout_flags, |slot, opcode| {
            calls += 1;
            assert_eq!((slot, opcode), (15, 4));
            777
        });
        assert_eq!(fanout_result, 777);
        assert_eq!(calls, 1);

        let mut fanout_prepare = 0;
        let fanout_prepare_result = sub_46e3d0_upgrade(
            19,
            &all_present,
            &fanout_flags,
            || fanout_prepare += 1,
            |_, _| 888,
        );
        assert_eq!(fanout_prepare_result, 888);
        assert_eq!(fanout_prepare, 1);
    }
}
