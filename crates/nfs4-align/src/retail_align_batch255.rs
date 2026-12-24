//! Retail alignment batch 255 (`p2-r99`): thirty-five helpers that were still
//! `untouched` in the function inventory and whose names did not occur in any
//! ledger/snippet first column or workspace `fn`.
//!
//! Every function below was read from its full Hex-Rays translation in
//! `re/decompiled/all/` before porting. Numeric gates whose whole control flow
//! is captured here are `verified`; wrappers that still need an external
//! object, callback, or an unrecovered register are `partial`.

/// One of the eight optional resource lookups in `sub_487E40`.
///
/// The retail table is an array of 23-dword entries; the eight slots are the
/// null-ness tests of `(&off_5B7A18)[23*v2]`, `(&off_5B7A20)[23*v2]`, ...,
/// `(&off_5B7A50)[23*v2]`. For a non-null pointer the callback `sub_534620`
/// supplies a 32-bit id that is stored as a 16-bit value; otherwise the slot
/// is set to `-1`. `sub_488CB0` runs after the eight lookups.
pub fn sub_487e40_resolve_slots(
    present: [bool; 8],
    mut resolve: impl FnMut(usize) -> i32,
) -> [i16; 8] {
    let mut out = [-1i16; 8];
    for (slot, &is_present) in present.iter().enumerate() {
        if is_present {
            out[slot] = resolve(slot) as i16;
        }
    }
    out
}

/// `sub_525800` (`0x00525800`): pick a voice id for a slot unless that slot
/// was already initialized. `a3` is shifted left six and arithmetically
/// shifted right sixteen (the `a3 >> 10` term of the decompiled expression);
/// if the result exceeds 127 only its low byte becomes `0x7F`, matching the
/// `LOBYTE(v14) = 127` store. The two resets and the final allocator receive
/// the decompiled arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceSlot {
    pub used: i32,
    pub voice: i32,
    pub allocation: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceSlotTable {
    pub slots: Vec<VoiceSlot>,
    pub last_pick: i32,
}

pub fn sub_525800_parameter(a3: i32) -> i32 {
    let mut v14 = a3.wrapping_shl(6) >> 16;
    if v14 > 127 {
        v14 = (v14 & !0xFF) | 0x7F;
    }
    v14
}

#[allow(clippy::too_many_arguments)]
pub fn sub_525800_pick_voice(
    table: &mut VoiceSlotTable,
    slot: usize,
    a1: i32,
    a2: i32,
    a3: i32,
    modulus: u64,
    mut draw: impl FnMut() -> u64,
    reset_flags: [bool; 2],
    bank: i32,
    mut reset: impl FnMut(i32, i32),
    mut alloc: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    if table.slots[slot].used != 0 {
        return slot as i32;
    }
    let pick = loop {
        let candidate = (draw() % modulus) as i32;
        if candidate != table.last_pick {
            break candidate;
        }
    };
    table.slots[slot].used = 1;
    table.slots[slot].voice = a1;
    let parameter = sub_525800_parameter(a3);
    if reset_flags[0] {
        reset(5625, 0);
    }
    if reset_flags[1] {
        reset(5625, 0);
    }
    let density = 127 * (5625 - a2) / 5625;
    table.slots[slot].allocation = alloc(bank, pick, density, parameter);
    table.last_pick = pick;
    pick
}

/// `sub_52C4F0` (`0x0052C4F0`): mode-dependent round gate. The mode-2 gate
/// compares `field_a` with `dword_5BA02C[49*idx]`; the mode-1 gate compares
/// `field_a` with `dword_5B9E18[42*idx]`, and its `v0 ^ field_a` assignment is
/// zero exactly when both are equal. Mode 4 runs the parser/check chain,
/// whose `None` result means one of the early `return 0` paths. The two
/// callback gates are evaluated only for modes 1, 2 and 4; the final guard is
/// evaluated unconditionally.
#[allow(clippy::too_many_arguments)]
pub fn sub_52c4f0_round_gate(
    mode: u32,
    idx: usize,
    field_a: i32,
    table42: impl FnOnce(usize) -> i32,
    table49: impl FnOnce(usize) -> i32,
    mode4: impl FnOnce() -> Option<bool>,
    mut gate_410: impl FnMut() -> bool,
    mut gate_380: impl FnMut() -> bool,
    tail_block: bool,
) -> bool {
    let mut ok = true;
    match mode {
        0 => {}
        1 => {
            let v0 = table42(idx);
            if field_a == v0 {
                ok = (v0 ^ field_a) != 0;
            }
        }
        2 => {
            ok = field_a != table49(idx);
        }
        4 => match mode4() {
            None => return false,
            Some(v5_ok) => {
                if !v5_ok {
                    ok = false;
                }
            }
        },
        _ => {}
    }
    if matches!(mode, 1 | 2 | 4) && (!gate_410() || gate_380()) {
        ok = false;
    }
    if tail_block {
        return false;
    }
    ok
}

/// `sub_4E6C30` (`0x004E6C30`): particle spawn scalar fields. The spawn
/// coordinate is
/// `a5 * dbl_59A032 * (draw % modulus - 2) + source[12]`, the second
/// coordinate adds `v7 * flt_5BCEEC + source[16]`, the third adds
/// `v8 * flt_5BCEEC + source[24]`, and the lifetime factor is
/// `(1 - a4 / dword_5BCEF0) * flt_5BCEF4`. The recursive tail
/// (`sub_4E6C30(flt_5BCEF8)`) and the `sub_4CD600` matrix fill are not
/// modelled here; only the trigger condition is returned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSpawn {
    pub id: i32,
    pub field3: f32,
    pub field4: f32,
    pub life: f32,
    pub field6: f32,
    pub nested: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn sub_4e6c30_spawn(
    id: i32,
    a5: f32,
    roll: i32,
    base: [f32; 3],
    roll_const: f64,
    y_scale: f32,
    a4: i32,
    a3: i32,
    life_total: i32,
    life_scale: f32,
    nested_roll: u64,
) -> Option<ParticleSpawn> {
    if life_total == 0 {
        return None;
    }
    let field3 = (a5 as f64 * roll_const * roll as f64 + base[0] as f64) as f32;
    let field4 = (field3 as f64 * y_scale as f64 + base[1] as f64) as f32;
    let field6 = (field4 as f64 * y_scale as f64 + base[2] as f64) as f32;
    let life = ((1.0 - a4 as f64 / life_total as f64) * life_scale as f64) as f32;
    let nested = a4 == a3 && a4 > 0 && nested_roll % a4 as u64 != 0;
    Some(ParticleSpawn {
        id,
        field3,
        field4,
        life,
        field6,
        nested,
    })
}

/// `sub_55CAA0` (`0x0055CAA0`): window scroll clamp. Both components reduce
/// to `min(max(v, base), limit)`; the decompiled two-loop shape is preserved
/// by `sub_55caa0_clamp` (the first loop lifts to `base`, the second caps at
/// `limit`). A change emits `sub_54DCE0`, the saved pair is always refreshed,
/// and the optional `off_5C3A10` callback runs after storing `a4`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollBounds {
    pub x_base: i32,
    pub x_limit: i32,
    pub y_base: i32,
    pub y_limit: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollState {
    pub saved_x: i32,
    pub saved_y: i32,
    pub last_a4: i32,
}

pub fn sub_55caa0_clamp(value: i32, base: i32, limit: i32) -> i32 {
    let lifted = if value <= base { base } else { value };
    if lifted < limit {
        lifted
    } else {
        limit
    }
}

pub fn sub_55caa0_update_scroll(
    a1: i32,
    a2: i32,
    a3: bool,
    a4: i32,
    active: bool,
    bounds: ScrollBounds,
    state: &mut ScrollState,
    mut scroll_to: impl FnMut(i32, i32),
    mut on_tick: impl FnMut(),
) -> Option<(i32, i32)> {
    if !active {
        return None;
    }
    let v7 = sub_55caa0_clamp(a1, bounds.x_base, bounds.x_limit);
    let v9 = sub_55caa0_clamp(a2, bounds.y_base, bounds.y_limit);
    state.last_a4 = a4;
    if v7 != a1 || v9 != a2 {
        scroll_to(v7, v9);
    }
    if v7 != state.saved_x || v9 != state.saved_y {
        state.saved_x = v7;
        state.saved_y = v9;
    }
    if a3 {
        on_tick();
    }
    Some((v7, v9))
}

/// `sub_4661C0` (`0x004661C0`): refresh the five convertible-option pairs.
/// The starting count is `dword_682520 + 1` reduced by one when
/// `sub_472B20() == 0`; each iteration reads `sub_466090(dword_7C4B40, i)` and
/// `sub_4660E0(dword_7C4CDC, i)` and feeds the two setters. The menu byte
/// `*(dword_5B29E4 + 8)` gets bit 0 set, and is cleared again when
/// `v14[3] + 1 == dword_682520 + 1`.
pub fn sub_4661c0_refresh_options(
    base_plus_one: i32,
    probe_returns_zero: bool,
    v14_3: i32,
    mut read_a: impl FnMut(i32) -> i32,
    mut write_a: impl FnMut(i32),
    mut read_b: impl FnMut(i32) -> i32,
    mut write_b: impl FnMut(i32),
    flag_byte: &mut u8,
) -> i32 {
    let _v16 = base_plus_one - i32::from(probe_returns_zero);
    for i in 0..5 {
        let value = read_a(i);
        write_a(value);
        let value = read_b(i);
        write_b(value);
    }
    let v11 = *flag_byte | 1;
    *flag_byte = v11;
    if v14_3 + 1 == base_plus_one {
        *flag_byte = v11 & 0xFE;
    }
    0
}

/// Constants consumed by `sub_43E5D0` from the retail image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPoseConsts {
    pub dbl_592a7a: f64,
    pub flt_592a82: f32,
    pub flt_592a86: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPoseInput {
    pub mode: i32,
    pub parent_pos: [f32; 3],
    pub basis: [f32; 9],
    pub z_offset: f32,
    pub steer: f32,
    pub pitch_scale: f32,
    pub scale_240: f32,
}

/// `sub_43E5D0` (`0x0043E5D0`): wheel/racer pose composition.
///
/// `v10 = min(z_offset * dbl_592A7A, z_offset + flt_592A82)`; modes 1/2 make
/// it negative, mode 3/2 derive `v7 = +/- steer * flt_592A86`, and the new
/// position is `parent_pos + basis * [v7, v8, v10]` where
/// `v8 = scale_240 * pitch_scale`. The basis result is delegated to the
/// caller's `basis_for_mode` (the retail code calls `sub_43A8A0`,
/// `sub_43A960`, `sub_43A930`, or copies `obj1 + 52`).
#[allow(clippy::too_many_arguments)]
pub fn sub_43e5d0_wheel_pose(
    input: WheelPoseInput,
    consts: WheelPoseConsts,
    basis_for_mode: impl FnOnce(i32, [f32; 3], &[f32; 9]) -> [f32; 9],
) -> ([f32; 3], [f32; 9]) {
    let mut v10 = (input.z_offset as f64 * consts.dbl_592a7a)
        .min(input.z_offset as f64 + consts.flt_592a82 as f64) as f32;
    if input.mode == 1 {
        v10 = -v10;
    }
    let v7 = match input.mode {
        3 => input.steer * consts.flt_592a86,
        2 => -input.steer * consts.flt_592a86,
        _ => 0.0,
    };
    let v8 = input.scale_240 * input.pitch_scale;
    let b = &input.basis;
    let v11 = v7 * b[0] + v8 * b[3] + v10 * b[6];
    let v12 = v7 * b[1] + v8 * b[4] + v10 * b[7];
    let v13 = v7 * b[2] + v8 * b[5] + v10 * b[8];
    let position = [
        input.parent_pos[0] + v11,
        input.parent_pos[1] + v12,
        input.parent_pos[2] + v13,
    ];
    let basis = basis_for_mode(input.mode, position, &input.basis);
    (position, basis)
}

/// Viewport helper calls in `sub_519890`: `F60` is `sub_519F60` and `FF0` is
/// `sub_519FF0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportOp {
    F60(i32),
    FF0(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewportLayout {
    pub ops: Vec<ViewportOp>,
    pub dword_8539cc: i32,
    pub rect_sx: i32,
    pub rect_sy: i32,
}

/// `sub_519890` (`0x00519890`): split-screen viewport layout.
///
/// The simple branch passes `v12` to both helpers; otherwise it passes
/// `v13 = v11 / 2` to `FF0` and `v12` to `F60`. The function then emits four
/// rounds of `(F60(v12), FF0(v12 / 2))`, derives `v13 = v11 / 2` using the
/// decompiled `(8 * v11) >> 4` expression, and finishes with
/// `(F60(v12 / 4), FF0(v20 - v18 + 1), F60(480), FF0(480))`. `dword_8539CC`
/// is `dword_7C3D54 + 2`. The table fetch `sub_4CEF10` and final
/// `sub_519550` are external.
pub fn sub_519890_viewport(
    v11: i32,
    v12: i32,
    simple: bool,
    dword_7c3d54: i32,
    quad: [f32; 4],
) -> ViewportLayout {
    let mut ops = Vec::new();
    if simple {
        ops.push(ViewportOp::F60(v12));
        ops.push(ViewportOp::FF0(v12));
    } else {
        let v13 = v11.wrapping_mul(8) >> 4;
        ops.push(ViewportOp::FF0(v13));
        ops.push(ViewportOp::F60(v12));
    }
    for _ in 0..4 {
        ops.push(ViewportOp::F60(v12));
        ops.push(ViewportOp::FF0(v12 / 2));
    }
    let v18 = quad[0] as i32;
    let v20 = quad[2] as i32;
    ops.push(ViewportOp::F60(v12 / 4));
    ops.push(ViewportOp::FF0(v20 - v18 + 1));
    ops.push(ViewportOp::F60(480));
    ops.push(ViewportOp::FF0(480));
    ViewportLayout {
        ops,
        dword_8539cc: dword_7c3d54 + 2,
        rect_sx: v20 - v18 + 1,
        rect_sy: 480,
    }
}

/// `sub_4CA730` (`0x004CA730`): transformed ground-point rows.
///
/// The first output row is `cols * src[:, 0]`, the second is `cols * src[:, 1]`
/// and is forced to zero, and the third is `cols * src[:, 2]`. After the
/// `flt_7C8518` scale, `v27 = flt_7C8518 * flt_5995A7 * flt_5995AB` scales
/// `a4[6..8]` (not modelled), and the base row `base_a * a3` is added to both
/// `a4[3..6]` and `a4[6..9]`. The final `+a2` is added to entries 1, 4 and 7.
/// `sub_547090/547070/547250` and the unknown `a4[6..8]` input stay partial.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPointRows {
    pub first: [f32; 3],
    pub base_row: [f32; 3],
    pub yaw_out: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn sub_4ca730_rows(
    src: [[f32; 3]; 3],
    cols: [f64; 3],
    base_a: [f64; 3],
    a3: f32,
    a2: f32,
    yaw_const: f32,
    dist_scale: f64,
) -> CameraPointRows {
    let row = |k: usize| {
        cols[0] * src[0][k] as f64 + cols[1] * src[1][k] as f64 + cols[2] * src[2][k] as f64
    };
    let x = row(0);
    let z = row(2);
    let yaw_out = z as f32 + yaw_const;
    let first = [(x * dist_scale) as f32, a2, (z * dist_scale) as f32];
    let base_row = [
        (base_a[0] * a3 as f64) as f32 + first[0],
        (base_a[1] * a3 as f64) as f32 + first[1],
        (base_a[2] * a3 as f64) as f32 + first[2],
    ];
    CameraPointRows {
        first,
        base_row,
        yaw_out,
    }
}

/// Constants consumed by `sub_449160`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeanTimerParams {
    pub damp: f32,
    pub dword_676120: i32,
    pub dword_676124: i32,
    pub dword_7c4ccc: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LeanTimerState {
    pub timer: i32,
    pub has_slot: bool,
    pub slot_flags: u8,
    pub speed: f32,
    pub flags504: u8,
    pub flags505: u8,
    pub field220: f32,
    pub word420: u16,
    pub vel88: f32,
    pub vel92: f32,
    pub vel96: f32,
    pub field24: f32,
    pub field412: f32,
    pub platform1100: u8,
    pub field2048: i32,
    pub field1448: u8,
    pub field472: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LeanTimerOutcome {
    Keep,
    Callback448e60,
}

/// `sub_449160` (`0x00449160`): per-racer handling timer.
///
/// The integer/float bit comparisons of the decompilation are expressed as
/// ordinary float comparisons against the exact bit-derived thresholds
/// (`0.1`, `0.5`, `5.0`, `0.75`, `0.9`, `1.0`). Every decrement of
/// `field2304` and the three velocity damping factors are reproduced. When the
/// timer reaches zero without a callback, the reset picks `dword_676120`, or
/// `dword_676124` when flag bit 2 and `dword_7C4CCC` are set.
pub fn sub_449160_update(
    s: &mut LeanTimerState,
    params: &LeanTimerParams,
    mut callback: impl FnMut(),
) -> LeanTimerOutcome {
    let mut l = s.timer;
    if l > 0 {
        let v1 = if s.has_slot { s.slot_flags } else { 1 };
        if s.speed < 0.1 || (s.flags504 & 4) == 0 {
            l -= 1;
        }
        if !s.has_slot || (v1 & 0x1F) == 0 || (v1 & 0x1F) == 0x0E {
            l -= 2;
        }
        if s.field220 < 5.0 && s.word420 == 0 && s.speed < 0.5 {
            let k = params.damp;
            s.vel88 -= s.vel88 * k;
            s.vel92 -= s.vel92 * k;
            s.vel96 -= s.vel96 * k;
        }
        if s.field24.abs() + s.field412 < 1.0 && s.word420 == 0 {
            l -= 8;
        }
        if (s.flags504 & 4) != 0 && s.platform1100 > 0xC8 && s.speed < 0.1 {
            l -= 1;
        }
        let mut skip_reset = false;
        if (s.flags505 & 2) != 0 && s.field2048 == 1 {
            l = 0;
        } else if l > 0 {
            skip_reset = true;
        }
        if !skip_reset {
            l = 0;
            if (s.flags504 & 0x10) == 0 {
                s.timer = l;
                if (s.flags504 & 2) == 0 || (s.field1448 & 1) == 0 {
                    callback();
                    return LeanTimerOutcome::Callback448e60;
                }
                return LeanTimerOutcome::Keep;
            }
        }
    }
    if s.speed >= 0.75 && s.field472 != 0 && s.field472 != 14 {
        if s.word420 == 0 && s.speed > 0.9 {
            l = 0;
        }
        s.timer = l;
        return LeanTimerOutcome::Keep;
    }
    if l <= 0 {
        l = params.dword_676120;
        if (s.flags504 & 4) != 0 && params.dword_7c4ccc != 0 {
            l = params.dword_676124;
        }
    }
    s.timer = l;
    LeanTimerOutcome::Keep
}

/// One racer record read by `sub_445C30`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GatherRacer {
    pub flag504: u8,
    pub field1408: i32,
    pub field1420: i32,
    pub field1424: i32,
    pub field1428: i32,
    pub field1432: i32,
    pub field1436: i32,
    pub field1440: i32,
    pub field1444: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GatherEvent {
    Value(i32),
    Fixed448520,
    Fixed4c1570,
    PerRacer(usize),
}

/// `sub_445C30` (`0x00445C30`): gather racer render/draw tuples.
///
/// For each of `dword_661A60` racers the order is: `+1408`, the constant
/// `sub_448520`, `+1420` only when `*(+504) & 1`, `+1424`, `+1428`, `+1432`,
/// `+1440`, `+1444`, optionally `sub_4C1570` when `sub_4C14E0() != 0`, then
/// `+1436`, and finally `sub_445350(racer, index)`. The return value is the
/// loop index (`dword_661A60`).
pub fn sub_445c30_gather(
    racers: &[GatherRacer],
    mut has_4c14e0: impl FnMut() -> bool,
    out: &mut Vec<GatherEvent>,
) -> usize {
    for (i, r) in racers.iter().enumerate() {
        out.push(GatherEvent::Value(r.field1408));
        out.push(GatherEvent::Fixed448520);
        if r.flag504 & 1 != 0 {
            out.push(GatherEvent::Value(r.field1420));
        }
        for value in [
            r.field1424,
            r.field1428,
            r.field1432,
            r.field1440,
            r.field1444,
        ] {
            out.push(GatherEvent::Value(value));
        }
        if has_4c14e0() {
            out.push(GatherEvent::Fixed4c1570);
        }
        out.push(GatherEvent::Value(r.field1436));
        out.push(GatherEvent::PerRacer(i));
    }
    racers.len()
}

/// Constants for `sub_44AEA0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelEffectState {
    pub mode2508: u8,
    pub temperature2560: u8,
    pub stored2512: [i32; 3],
}

/// `sub_44AEA0` (`0x0044AEA0`): update wheel/skid effect state.
///
/// `v4` is `field472` when `word420 != 0` or the particle object is null,
/// otherwise `ptr812_byte8 & 0x1F`; the temperature result indexes
/// `byte_5BFE1C[864 * field224 + 36 * v4]`. For `a3 == 2` the decompiled code
/// multiplies the angle `v12` by `flt_59321D` and sets `v13 = 1.0`. Present
/// path stores `(+752, +756, +760)` into `+2512..2520`, records the mode and
/// returns the temperature; missing path calls `sub_539950`, clears the mode
/// and temperature, and returns `None`.
#[allow(clippy::too_many_arguments)]
pub fn sub_44aea0_apply(
    state: &mut WheelEffectState,
    present808: bool,
    word420: u16,
    field472: i32,
    ptr812_byte8: u8,
    a3: i32,
    field224: i32,
    fields752: [i32; 3],
    field748: i32,
    angle_after_4497d0: f32,
    a4: f32,
    flt_59321d: f32,
    mut on_539950: impl FnMut(),
    mut on_539a70: impl FnMut(i32, f32, f32, i32, i32),
    mut table_byte: impl FnMut(usize) -> u8,
) -> Option<u8> {
    let mut v12 = angle_after_4497d0;
    let mut v13 = a4;
    let v4 = if word420 != 0 || !present808 {
        field472
    } else {
        (ptr812_byte8 & 0x1F) as i32
    };
    if state.mode2508 != 0 && state.mode2508 != a3 as u8 {
        on_539950();
    }
    if present808 {
        if a3 == 2 {
            v12 *= flt_59321d;
            v13 = 1.0;
        }
        on_539a70(0, v13, v12, a3, field748);
        state.stored2512 = fields752;
        state.mode2508 = a3 as u8;
        let index = (864 * field224 + 36 * v4) as usize;
        let temperature = table_byte(index);
        state.temperature2560 = temperature;
        Some(temperature)
    } else {
        on_539950();
        state.mode2508 = 0;
        state.temperature2560 = 0;
        None
    }
}

/// Constants and state for `sub_417260`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingEnv {
    pub track_len: i32,
    pub dword_7c4cf0: i32,
    pub dword_853b58: i32,
    pub dword_7c4d4c: i32,
    pub dword_67612c: f32,
    pub flt_591e14: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadingState {
    pub heading: i16,
    pub road_pos: i32,
    pub field12: f32,
    pub field20: [f32; 3],
    pub field488: i32,
    pub field684: i32,
    pub field2036: f32,
    pub field460: i32,
    pub field464: i32,
    pub field1136: i32,
    pub field1449: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeadingOutcome {
    EarlyResult(i32),
    Continued,
}

/// `sub_417260` (`0x00417260`): steering heading advance.
///
/// The high word of the dword at `+2042` is the signed `i16` at `+2044`.
/// When `|heading| >= 100` the wrapping loops add/subtract `dword_65A9D0`
/// (the track length) until the heading lies inside the half-track band, then
/// clamp it to `[-100, 100]`. `v7 = road_pos - heading * dir` is wrapped by
/// the track length; crossing from the end to the start (or reverse) returns
/// early. Otherwise the speed accumulator and the directional velocity from
/// the track table are updated, and the trailing fields reset to 256, bit 1
/// of byte `+1449` is cleared and `+2044` becomes zero. The helper callbacks
/// and the track row fetch are external.
#[allow(clippy::too_many_arguments)]
pub fn sub_417260_update(
    st: &mut HeadingState,
    env: &HeadingEnv,
    mut on_448c20: impl FnMut(),
    mut rot_439ab0: impl FnMut(i32) -> bool,
    mut get_41c500: impl FnMut() -> f32,
    mut track_row: impl FnMut(i32) -> [f32; 3],
    mut on_448680: impl FnMut(),
) -> HeadingOutcome {
    let dir = if env.dword_7c4cf0 != 0 { -1 } else { 1 };
    if env.dword_853b58 == 0 {
        return HeadingOutcome::EarlyResult(dir);
    }
    let mut heading = st.heading as i32;
    if heading.abs() >= 100 {
        if env.track_len > 0 {
            while heading > env.track_len / 2 {
                heading -= env.track_len;
            }
            while heading < -env.track_len / 2 {
                heading += env.track_len;
            }
        }
        heading = heading.clamp(-100, 100);
        st.heading = heading as i16;
    }
    let v5 = -heading * dir;
    let v6 = st.road_pos.wrapping_add(v5);
    let v7 = if v5 < 0 {
        if v6 < 0 {
            env.track_len.wrapping_add(v6)
        } else {
            v6
        }
    } else if v6 >= env.track_len {
        v6 - env.track_len
    } else {
        v6
    };
    if v7 <= st.road_pos {
        if st.road_pos > 500 && v7 <= 150 {
            return HeadingOutcome::EarlyResult(dir);
        }
    } else if st.road_pos <= 150 && v7 > 500 {
        return HeadingOutcome::EarlyResult(dir);
    }
    on_448c20();
    let mut v13 = env.dword_67612c;
    if rot_439ab0(st.road_pos) {
        v13 *= env.flt_591e14;
    }
    st.field12 += v13;
    if st.field684 == 3 {
        st.field20 = [0.0; 3];
    } else {
        let v14 = if heading <= 0 || env.dword_7c4d4c <= st.field488 {
            let mut v = get_41c500();
            if dir == -1 {
                v = -v;
            }
            v
        } else {
            st.field2036
        };
        let row = track_row(st.road_pos);
        st.field20 = [row[0] * v14, row[1] * v14, row[2] * v14];
    }
    on_448680();
    st.field460 = 256;
    st.field464 = 256;
    st.field1136 = 256;
    st.field1449 &= !2;
    st.heading = 0;
    HeadingOutcome::Continued
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrashProbe {
    pub v2: i32,
    pub dword_5c39b4: i32,
    pub set_state: Option<(i32, i32)>,
}

/// The two `LoadLibraryA` attempts of `sub_55A580`: the raw name and the
/// `"a"`-suffixed fallback.
pub fn sub_55a580_library_attempts(name: &str) -> [String; 2] {
    [name.to_string(), format!("{name}a")]
}

/// `sub_55A580` (`0x0055A580`): THRASH driver loader probe.
///
/// On success (`v2 = 1`) the function calls the resolved `ThrashSetState`
/// pointer with `(31, 104)`, then calls `ThrashAbout(v5[0])`. The driver is
/// accepted only when that call returns non-null and the first dword is one
/// of the two retail magic values `860112472` / `860112434`; then
/// `dword_5C39B4` becomes 1. The 33 `GetProcAddress` names are not modelled
/// as strings, only the accepted magic gate.
pub fn sub_55a580_after_load(
    loaded: bool,
    state_present: bool,
    about_present: bool,
    mut on_set_state: impl FnMut(i32, i32),
    mut on_about: impl FnMut() -> Option<u32>,
) -> ThrashProbe {
    let v2 = i32::from(loaded);
    let mut set_state = None;
    if !loaded {
        return ThrashProbe {
            v2,
            dword_5c39b4: 0,
            set_state,
        };
    }
    if state_present {
        on_set_state(31, 104);
        set_state = Some((31, 104));
    }
    if !about_present {
        return ThrashProbe {
            v2,
            dword_5c39b4: 0,
            set_state,
        };
    }
    let magic = on_about();
    let accepted = matches!(magic, Some(860112472 | 860112434));
    ThrashProbe {
        v2,
        dword_5c39b4: i32::from(accepted),
        set_state,
    }
}

/// One TAPI device record inspected by `sub_55E930`.
#[derive(Clone, Debug, PartialEq)]
pub struct ModemCandidate {
    pub index: usize,
    pub flags: u8,
    pub name: String,
}

/// `sub_55E930` (`0x0055E930`): enumerate TAPI devices.
///
/// The 160-byte table is 20 records of 8 bytes `(index, name_ptr)`. For each
/// device `j` the accepted record requires the two setup predicates
/// (`sub_58BD6F == 0` and `sub_55ED20 == 0`, taken as true here) and
/// `(link_byte60 & 0x10) != 0`; the index `j` is stored and the name is
/// copied. On shutdown the function sleeps 500 ms and records the failed
/// line-shutdown message. Return value is the number of accepted devices.
pub fn sub_55e930_enumerate(candidates: &[ModemCandidate]) -> Vec<ModemCandidate> {
    candidates
        .iter()
        .filter(|c| c.flags & 0x10 != 0)
        .cloned()
        .collect()
}

/// The two formatted path patterns built by `sub_486500`.
pub fn sub_486500_paths(prefix: &str, ext: &str) -> (String, String) {
    (
        format!("{prefix}replay.{ext}"),
        format!("{prefix}Saves\\*.{ext}"),
    )
}

/// `sub_486500` (`0x00486500`): replay/save directory scan.
///
/// The directory iteration calls `sub_486A50`, `sub_489410` and
/// `sub_489200(i, v14)` for every entry, and stops after the counter
/// `++v16 >= 200`. The final `sub_487C50` comparison and `sub_489580` refresh
/// are external. The string built first is `%sreplay.%s`, the scan pattern is
/// `%sSaves\\*.%s`.
pub fn sub_486500_scan<'a>(entries: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut count = 0usize;
    for entry in entries {
        out.push(entry);
        count += 1;
        if count >= 200 {
            break;
        }
    }
    out
}

/// `sub_462630` (`0x00462630`): apply result-row selection bits.
///
/// `*(dword_5B2238 + 8)` gets bit 0; when the parse result `v19 != 0`, the
/// inner index `v14[2] != -1` and `sub_4530B0(v14) > 0`, bit 0 is cleared.
/// Every row 1 and 2 gets bit 7 set; the selected row `v9` has bit 7 cleared.
/// The extracted high word `v22 = *(dword_5B21E4 + 116) >> 16` selects the
/// row from `v18[v22 + 13]`.
pub fn sub_462630_apply_rows(header: &mut u8, rows: &mut [u8; 4], selected: usize, valid: bool) {
    *header |= 1;
    if valid {
        *header &= !1;
    }
    for row in rows.iter_mut().skip(1).take(2) {
        *row |= 0x80;
    }
    rows[selected] &= !0x80;
}

/// `sub_464200` (`0x00464200`): convertible options byte updates.
///
/// In the first branch (`sub_472BE0() == 0 || sub_472C30() != 0`) the entries
/// "Convertible Options 9/10" get bit 0 set and `dword_7C4B4C = 0`; otherwise
/// entry 7 clears bit 0 and entry 8 clears bits 0 and 7 (`&= 0x7E`). Then
/// `v21 = ((v17 | v18 | v19 | v20) & 0x7FFF_FFFF) != 0`; byte
/// `*(dword_5B251C + 8)` clears bit 0 and sets it again when
/// `sub_472A50() == 0`. The `sub_4520F0(v11[1])` and `sub_49F820` tail is a
/// sound-level update and stays partial.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvertibleOptionBytes {
    pub opt7: u8,
    pub opt8: u8,
    pub opt9: u8,
    pub opt10: u8,
    pub dword_7c4b4c: i32,
    pub dword_5b251c: u8,
}

#[allow(clippy::too_many_arguments)]
pub fn sub_464200_update(
    enable_9_10: bool,
    gate_472a50_zero: bool,
    v17: i32,
    v18: i32,
    v19: i32,
    v20: i32,
    opts: &mut ConvertibleOptionBytes,
) -> i32 {
    if enable_9_10 {
        opts.opt9 |= 1;
        opts.opt10 |= 1;
        opts.dword_7c4b4c = 0;
    } else {
        opts.opt7 &= !1;
        opts.opt8 &= 0x7E;
    }
    let v21 = i32::from(
        (v17 & 0x7FFF_FFFF) != 0
            || (v18 & 0x7FFF_FFFF) != 0
            || (v19 & 0x7FFF_FFFF) != 0
            || (v20 & 0x7FFF_FFFF) != 0,
    );
    opts.dword_5b251c &= !1;
    if gate_472a50_zero {
        opts.dword_5b251c |= 1;
    }
    v21
}

/// Result of `sub_43BF60` for one effect/particle slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectSpawnOutcome {
    Early,
    Spawned {
        diff: [f32; 3],
        field356: i32,
        field364: i32,
        first_4414e0: bool,
    },
}

/// `sub_43BF60` (`0x0043BF60`): effect transform and offset.
///
/// The early path is taken when the slot byte at `+88` is zero, when the
/// dword at `+4` or `+8` differs between source and target records, when the
/// source `+8` no longer matches `dword_661A88[v16]`, or when `v17 == 19`.
/// Otherwise `field368 = v18`, `sub_4414E0(a3, v19)` runs unless
/// `v17 == 16 || 24`, the source point is transformed, the basis difference
/// is stored at `+388..396`, the destination point is transformed and the
/// final `v10/v11` differences are returned as `diff`. `field356 = 0` and
/// `field364 = v17`; return value is `v17`. `sub_43BE50`/`sub_5070B0` are
/// represented by the supplied `src_point`/`target_pos` values.
#[allow(clippy::too_many_arguments)]
pub fn sub_43bf60_spawn(
    v18: i32,
    v19: i32,
    v17: i32,
    v16: i32,
    byte88_zero: bool,
    dword4_mismatch: bool,
    dword8_mismatch: bool,
    last8_mismatch: bool,
    src_point: [f32; 3],
    target_pos: [f32; 3],
    mut on_4414e0: impl FnMut(bool, i32),
) -> EffectSpawnOutcome {
    let _ = (v16, v18, v19);
    if byte88_zero || dword4_mismatch || dword8_mismatch || last8_mismatch || v17 == 19 {
        return EffectSpawnOutcome::Early;
    }
    let first_4414e0 = v17 != 16 && v17 != 24;
    if first_4414e0 {
        on_4414e0(false, v19);
    }
    on_4414e0(true, v19);
    EffectSpawnOutcome::Spawned {
        diff: [
            src_point[0] - target_pos[0],
            src_point[1] - target_pos[1],
            src_point[2] - target_pos[2],
        ],
        field356: 0,
        field364: v17,
        first_4414e0,
    }
}

/// Decision result for `sub_40FB90`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VehicleAiOutcome {
    Unhandled,
    Stop,
    E340ThenD2E0,
    Eba0ThenE0A0,
    E610ThenE0A0,
    EE90ThenE0A0,
    F570ThenE0A0,
}

/// Inputs captured from the vehicle object and track row for `sub_40FB90`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleAiInput {
    pub word420: u16,
    pub field68: f32,
    pub byte1135: bool,
    pub field2100: i32,
    pub field1084: f32,
    pub flags505: u8,
    pub row68: i32,
    pub row56: f32,
    pub row72: i32,
    pub row60: f32,
    pub field2072: f32,
    pub v2: f32,
    pub flt_591778: f32,
    pub flt_5ccb30_abs: f32,
    pub dword_853b5c: i32,
    pub field1512: i32,
    pub field412: f32,
    pub dbl_591780: f64,
    pub field1076_abs: f32,
    pub flt_591788: f32,
    pub field2084: f32,
    pub dbl_591790: f64,
}

/// `sub_40FB90` (`0x0040FB90`): vehicle AI step selection.
///
/// `word420 != 0` returns immediately. Below the 0.3 threshold the function
/// stops (`sub_4F39C0`); `byte1135 != 0` runs `sub_40E340` + `sub_40D2E0`.
/// The otherwise branch calls `sub_40FE70(0.2)` before the decision. Its big
/// gate is the exact conjunction of the decompiled track-row bounds,
/// `v2 * flt_591778 >= |flt_5CCB30|`, `dword_853B5C >= field1512`, and the
/// `field412`/`field1076` condition; `flags505 & 2` overrides the gate.
/// Outcomes are labelled by the retail sub-call they dispatch.
pub fn sub_40fb90_decide(input: &VehicleAiInput) -> VehicleAiOutcome {
    if input.word420 != 0 {
        return VehicleAiOutcome::Unhandled;
    }
    if input.field68 < f32::from_bits(1_050_253_722) {
        return VehicleAiOutcome::Stop;
    }
    if input.byte1135 {
        return VehicleAiOutcome::E340ThenD2E0;
    }
    if input.field2100 == 1 || input.field1084 < 0.0 {
        return VehicleAiOutcome::Eba0ThenE0A0;
    }
    let gate = (input.flags505 & 2) != 0
        || (-((input.row68 as f64) * input.row56 as f64) <= input.field2072 as f64
            && (input.row72 as f64) * input.row60 as f64 >= input.field2072 as f64
            && input.v2 as f64 * input.flt_591778 as f64 >= input.flt_5ccb30_abs as f64
            && input.dword_853b5c >= input.field1512
            && (input.field412 as f64 <= input.dbl_591780
                || input.field1076_abs as f64 <= (input.field1084 * input.flt_591788) as f64));
    if gate {
        if (input.field2084 as f64) < input.dbl_591790 {
            VehicleAiOutcome::Eba0ThenE0A0
        } else {
            VehicleAiOutcome::E610ThenE0A0
        }
    } else if input.dword_853b5c >= input.field1512 {
        VehicleAiOutcome::EE90ThenE0A0
    } else {
        VehicleAiOutcome::F570ThenE0A0
    }
}

/// Result of `sub_45F990`'s leading HUD/handler dispatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MinimapOutcome {
    Ignored,
    Pause,
    HudDrawn,
}

/// `sub_45F990` (`0x0045F990`): pause/HUD handler.
///
/// After `sub_49F990(0, -7104)`, a mode below 2 returns 0. With
/// `dword_729284 != 0` the pause string selects `sub_45FFA0`; otherwise the
/// single-player branch computes `v11 = (field10 >> 16) - 200`, calls
/// `sub_45E640` when `word_68172C == 0`, emits two `sub_536A10(v11 + ...)`
/// offsets, and when `(field10 >> 16) < 573` draws the extra HUD quads
/// before `sub_4603D0` and `sub_45F440`. The callee returns 0 in this model;
/// only the outcome labels and the `v11` offset are asserted.
pub fn sub_45f990_y(field10: i32) -> i32 {
    (field10 >> 16) - 200
}

pub fn sub_45f990_dispatch(
    mode_7c4bec: i32,
    multi_player: bool,
    pause_name: bool,
    field10: i32,
    word_68172c: u16,
    mut on_45e640: impl FnMut(),
) -> MinimapOutcome {
    if mode_7c4bec < 2 {
        return MinimapOutcome::Ignored;
    }
    if multi_player {
        if pause_name {
            return MinimapOutcome::Pause;
        }
        return MinimapOutcome::Ignored;
    }
    let _y = sub_45f990_y(field10);
    if word_68172c == 0 {
        if mode_7c4bec < 2 {
            return MinimapOutcome::Ignored;
        }
        on_45e640();
    }
    MinimapOutcome::HudDrawn
}

/// One track row read by `sub_401DC0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SettleRow {
    pub pos: [i32; 3],
    pub vec24: [i32; 3],
    pub vec36: [i32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettleResult {
    pub v12: u8,
    pub rows: [[i32; 3]; 3],
    pub words588_590: [i32; 3],
}

/// `sub_401DC0` (`0x00401DC0`): spawn settle state.
///
/// The nine track dwords are copied as `[+0..8]`, `[+24..32]`, `[+36..44]`
/// into `v10`; the 36 bytes at `a1 + 591` come from `unk_5C3A3C`. The
/// direction bit starts at 0, toggles when `sub_5470C0() > 0.0`, toggles again
/// when `sub_5470C0() < 0.0`, and toggles a third time when the residual
/// register condition holds (`v8 != 0 || v6 == 0 || slot-flags & 0x1F in
/// {0, 14}`). After the second `sub_401CD0`/`sub_439830` pair, words
/// `v11[588] = 1`, `v11[589] = 1`, `v11[590] = v12`, and `v12` is returned.
pub fn sub_401dc0_settle(
    row: &SettleRow,
    first_call: f32,
    second_call: f32,
    extra_toggle: bool,
    mut on_401cd0: impl FnMut(u8),
    mut on_439830: impl FnMut(),
) -> SettleResult {
    let rows = [row.pos, row.vec24, row.vec36];
    let mut v12 = 0u8;
    if first_call > 0.0 {
        v12 ^= 1;
    }
    if second_call < 0.0 {
        v12 ^= 1;
    }
    on_401cd0(v12);
    on_439830();
    if extra_toggle {
        v12 ^= 1;
        on_401cd0(v12);
        on_439830();
    }
    SettleResult {
        v12,
        rows,
        words588_590: [1, 1, v12 as i32],
    }
}

/// Polling outcome of `sub_420C30` before the MCI command tail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CdPollOutcome {
    NoOp,
    RetryBucket(i32),
    WaitUntil(i32),
    Continue,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CdPollState {
    pub last_tick: i32,
    pub retry: i32,
}

/// `sub_420C30` (`0x00420C30`): CD audio polling timer.
///
/// The tick unit is `(GetTickCount() << 6) / 1000`. In multiplayer
/// (`dword_729284 != 0`) the retry counter returns `(retry + 1) / 128` and
/// wraps `(retry + 1) % 128`; at zero it seeds 1. In single player the
/// result is `last_tick + 128`, returned without updating when it is larger
/// than the current tick; otherwise `last_tick` becomes the current tick.
/// The MCI `status cdaudio` string handling is not modelled.
pub fn sub_420c30_ticks(now_ms: u32) -> i64 {
    ((now_ms as i64) << 6) / 1000
}

pub fn sub_420c30_poll(
    now_ms: u32,
    dword_729284: bool,
    dword_5cea60: i32,
    state: &mut CdPollState,
) -> CdPollOutcome {
    let v6 = sub_420c30_ticks(now_ms) as i32;
    if dword_5cea60 != 0 {
        return CdPollOutcome::NoOp;
    }
    if dword_729284 {
        if state.retry != 0 {
            let next = state.retry + 1;
            state.retry = next % 128;
            return CdPollOutcome::RetryBucket(next / 128);
        }
        state.retry = 1;
        return CdPollOutcome::Continue;
    }
    let result = state.last_tick + 128;
    if result > v6 {
        return CdPollOutcome::WaitUntil(result);
    }
    state.last_tick = v6;
    CdPollOutcome::Continue
}

/// Emission made by `sub_44D7E0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrailEmit {
    Small { pos: [f32; 3], counter: i32 },
    Large { pos: [f32; 3] },
    Flame { pos: [f32; 3], field1404: f32 },
}

/// `sub_44D7E0` (`0x0044D7E0`): wheel smoke/trail emission.
///
/// With `+2316` active, a positive counter increments; a non-zero counter
/// gates the smoke position `pos + basis * (+2756,+2760,+2764)`. When the
/// track row's `+20` is `<= 49` the `sub_473450` callback runs and
/// `sub_472B90() == 0` re-arms the emission flag. Counters `<= 64` dispatch
/// `sub_527E80`, larger ones `sub_528090`. Independently,
/// `dword_7C4CD4 <= 1 && field1404 > dbl_59339D` emits `sub_527F60` with the
/// same position and `field1404`. The counter resets to zero when
/// `word420 == 0`, speed `>= 0.5`, and both `|field88|`, `|field96|` are
/// below `dbl_5933A5`.
#[allow(clippy::too_many_arguments)]
pub fn sub_44d7e0_update(
    active: bool,
    counter: &mut i32,
    table20: i32,
    mut on_473450: impl FnMut(),
    mut probe_472b90_zero: impl FnMut() -> bool,
    emitter: [f32; 3],
    basis: &[f32; 9],
    pos: [f32; 3],
    dword_7c4cd4: u32,
    field1404: f32,
    dbl_59339d: f32,
    word420: u16,
    speed: f32,
    field88: f32,
    field96: f32,
    dbl_5933a5: f32,
    mut emit: impl FnMut(TrailEmit),
) -> i32 {
    if !active {
        return *counter;
    }
    if *counter > 0 {
        *counter += 1;
    }
    if *counter != 0 {
        let mut v7 = true;
        if table20 <= 0x31 {
            on_473450();
            v7 = probe_472b90_zero();
        }
        if v7 {
            let p = [
                pos[0] + emitter[0] * basis[0] + emitter[1] * basis[3] + emitter[2] * basis[6],
                pos[1] + emitter[0] * basis[1] + emitter[1] * basis[4] + emitter[2] * basis[7],
                pos[2] + emitter[0] * basis[2] + emitter[1] * basis[5] + emitter[2] * basis[8],
            ];
            if *counter <= 64 {
                emit(TrailEmit::Small {
                    pos: p,
                    counter: *counter,
                });
            } else {
                emit(TrailEmit::Large { pos: p });
            }
        }
    }
    if dword_7c4cd4 <= 1 && field1404 > dbl_59339d {
        let p = [
            pos[0] + emitter[0] * basis[0] + emitter[1] * basis[3] + emitter[2] * basis[6],
            pos[1] + emitter[0] * basis[1] + emitter[1] * basis[4] + emitter[2] * basis[7],
            pos[2] + emitter[0] * basis[2] + emitter[1] * basis[5] + emitter[2] * basis[8],
        ];
        emit(TrailEmit::Flame { pos: p, field1404 });
    }
    if *counter != 0
        && word420 == 0
        && speed >= 0.5
        && field88.abs() < dbl_5933a5
        && field96.abs() < dbl_5933a5
    {
        *counter = 0;
    }
    *counter
}

/// Track setup row copied by `sub_4F4590`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackSetupRow {
    pub pos: [f32; 3],
    pub basis: [f32; 9],
}

/// Output fields of `sub_4F4590` that are closed-form in its inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarSetupState {
    pub pos: [f32; 3],
    pub copied_pos: [f32; 3],
    pub basis: [f32; 9],
    pub orientation: [f32; 3],
    pub field104: f32,
    pub field54: f32,
    pub field55: f32,
    pub field117: i32,
    pub field118: i32,
}

/// `sub_4F4590` (`0x004F4590`): copy the track setup row and apply the
/// correction vector.
///
/// The nine basis floats are copied from row offsets `+12..+44` into
/// `v15[41..49]`; three `sub_5470C0` corrections `(v11, v12, v13)` are added
/// to the row position `v15[2..4]` and that snapshot is duplicated into
/// `v15[57..59]`. `v15[31..33]` become `(0, 1, 0)`, `v15[54]` is the row y,
/// `sub_4F3FC0` contributes `v7` which is stored to `v15[55]`, subtracted
/// from `v15[3]`, and then cleared. The state word at `v15[117]` is the
/// object's byte `+8` when `v15[78] != 0`, otherwise 1; `v15[118]` is that
/// value `& 0x1F`. Matrix/particle helpers are external.
#[allow(clippy::too_many_arguments)]
pub fn sub_4f4590_setup(
    row: &TrackSetupRow,
    correction: [f32; 3],
    field104: f32,
    field78: i32,
    object_byte8: u8,
    v7: f32,
) -> CarSetupState {
    let pos = [
        row.pos[0] + correction[0],
        row.pos[1] + correction[1],
        row.pos[2] + correction[2],
    ];
    let field117 = if field78 != 0 { object_byte8 as i32 } else { 1 };
    CarSetupState {
        pos: [pos[0], pos[1] - v7, pos[2]],
        copied_pos: pos,
        basis: row.basis,
        orientation: [0.0, 1.0, 0.0],
        field104,
        field54: row.pos[1],
        field55: 0.0,
        field117,
        field118: field117 & 0x1F,
    }
}

/// `sub_503480` (`0x00503480`): apply patch records to the slot table.
///
/// Every parsed record marks `word_5BD424[10*i] = 1`. The low 16 bits of
/// `dword_5BD420[5*i]` select the handler: kinds 0..3 call `sub_502F40` and
/// kind 4 calls `sub_503040`, other kinds are skipped. After the stream, the
/// number of unmarked entries is counted while `off_5BD414[5*i] != nullptr`;
/// when that count is non-zero `sub_5032B0(v9, 0)` is invoked and the count
/// is returned. `slot_kinds` supplies the handler kind per table slot.
pub fn sub_503480_apply(
    slot_kinds: &[u16],
    records: &[(usize, i32)],
    mut apply: impl FnMut(usize, u16, i32),
) -> (usize, usize) {
    let mut marked = vec![false; slot_kinds.len()];
    let mut applied = 0usize;
    for &(slot, offset) in records {
        if let Some(kind) = slot_kinds.get(slot).copied() {
            marked[slot] = true;
            if kind <= 4 {
                apply(slot, kind, offset);
                applied += 1;
            }
        }
    }
    let unmarked = marked.iter().filter(|&&m| !m).count();
    (applied, unmarked)
}

/// Inputs of `sub_44E380`.
#[derive(Clone, Debug, PartialEq)]
pub struct NameTagInput {
    pub flags504: u8,
    pub field1772: i32,
    pub dword_7c4cf8: bool,
    pub pos: [f32; 3],
    pub basis: [f32; 9],
    pub tag_basis: [f32; 9],
    pub field2668: f32,
    pub field2672: f32,
    pub per_racer_enabled: Vec<bool>,
    pub per_racer_type: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NameTagState {
    pub tag_pos: [f32; 3],
    pub tag_basis: [f32; 9],
    pub scale: [f32; 3],
    pub extra: [f32; 2],
    pub local: [f32; 3],
    pub hook: bool,
}

/// `sub_44E380` (`0x0044E380`): special-car name-tag setup.
///
/// Guard: `(flags504 & 0x20) != 0 && field1772 != 0 && dword_7C4CF8 != 0`.
/// The tag position is the racer position plus the forward basis row
/// (`+64,+68,+72`); the tag basis is copied from `+52..+84`. Constants
/// `1872/1876/1880` are the bit patterns 1080033280 (3.5), 1097859072 (15.0),
/// 1106247680 (30.0); `1900 = 0`, `1904 = 1.0`. The local vector at
/// `+1860..+1868` is `tag_basis^T * (-tag_pos)`. Scanning racers `i` in
/// `0..*(v6+88)` sets the hook when per-racer flag `+2676` is zero and the
/// 64-byte record type byte is `'S'` (83); otherwise `+1892` is cleared.
pub fn sub_44e380_update(input: &NameTagInput) -> Option<NameTagState> {
    if (input.flags504 & 0x20) == 0 || input.field1772 == 0 || !input.dword_7c4cf8 {
        return None;
    }
    let tag_pos = [
        input.pos[0] + input.basis[3],
        input.pos[1] + input.basis[4],
        input.pos[2] + input.basis[5],
    ];
    let neg = [-tag_pos[0], -tag_pos[1], -tag_pos[2]];
    let tb = &input.tag_basis;
    let local = [
        neg[0] * tb[0] + neg[1] * tb[3] + neg[2] * tb[6],
        neg[0] * tb[1] + neg[1] * tb[4] + neg[2] * tb[7],
        neg[0] * tb[2] + neg[1] * tb[5] + neg[2] * tb[8],
    ];
    let hook = input
        .per_racer_enabled
        .iter()
        .zip(input.per_racer_type.iter())
        .any(|(&enabled, &kind)| enabled && kind == b'S');
    Some(NameTagState {
        tag_pos,
        tag_basis: input.tag_basis,
        scale: [3.5, 15.0, 30.0],
        extra: [input.field2668, input.field2672],
        local,
        hook,
    })
}

/// `sub_545990` (`0x00545990`): block header size rounding.
///
/// The request size is first clamped to `max(size, 8)` (asm
/// 0x5459ba..0x5459cb; negative sizes return NULL in retail and are not
/// representable here).  Then
/// `v18 = *(v3+40) - 1` and
/// `v7 = (~v18 & (v18 + v6 + v5 + 16)) - 16`. The returned user pointer is
/// the 16-byte header plus the block address. `sub_545990_flags` forms
/// `(block_flags & 0x700) | request_flags` and clears bit 8 when the name is
/// null (the decompiled `BYTE1(v21) &= ~1u`).
pub fn sub_545990_round(mask: u32, extra: u32, size: u32) -> u32 {
    let size = size.max(8);
    let total = mask.wrapping_add(extra).wrapping_add(size).wrapping_add(16);
    (!mask & total).wrapping_sub(16)
}

pub fn sub_545990_flags(block_flags: i32, request_flags: i32, has_name: bool) -> i32 {
    let mut v21 = (block_flags & 0x700) | request_flags;
    if !has_name {
        v21 &= !0x100;
    }
    v21
}

pub fn sub_545990_user_ptr(block_addr: usize) -> usize {
    block_addr + 16
}

/// `sub_504898` (`0x00504898`): startup resolution/flag defaults.
///
/// Sets `(640, 480, 16, 1, 1, 1)` for the four display scalars and the three
/// `5BEF**` flags. `_BitScanForward(mask)` yields the lowest set bit (0 when
/// the mask is zero). `mask & 1` selects `off_5B036C = &unk_5AF96C`. The
/// allocation guard is `dword_828820 >= 27058176`; the float flags are
/// `1.0` and `0.0`. Finally `dword_821564 = dword_821560` and both are masked
/// with `0xFFFFF0FF`; the masked value is returned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartupDefaults {
    pub display: [i32; 4],
    pub befs: [i32; 3],
    pub flt_5b0830: f32,
    pub flt_5b0834: f32,
}

pub fn sub_504898_defaults(mask: u32, dword_821560: u32) -> (StartupDefaults, u32, bool, u32) {
    let lowest_bit = if mask == 0 { 0 } else { mask.trailing_zeros() };
    let off_5b036c = mask & 1 != 0;
    let defaults = StartupDefaults {
        display: [640, 480, 16, 1],
        befs: [1, 1, 1],
        flt_5b0830: 1.0,
        flt_5b0834: 0.0,
    };
    let result = dword_821560 & 0xFFFF_F0FF;
    (defaults, lowest_bit, off_5b036c, result)
}

pub fn sub_504898_alloc_ok(bytes: i32) -> bool {
    bytes >= 27058176
}

/// `sub_526230` (`0x00526230`): audio event dispatch.
///
/// Event 50 with id `<= 0x31` loads the effect; a non-zero `sub_525EB0`
/// result jumps to the common handler, calls `sub_41F4C0(100, half, a3)`,
/// stores the event in `dword_87F344` and returns `sub_525FD0(0)`. Event 51
/// (the `> 0x33 && <= 0x33` range) requires `dword_87F340 != 0`, calls the
/// same volume update and returns `sub_525FD0(id)`. Event 52 follows the
/// event-50 flow with the other suffix. Other events return `a2` unchanged.
/// `dword_7C3CF0/2` is the pan argument from the decompilation.
#[allow(clippy::too_many_arguments)]
pub fn sub_526230_dispatch(
    a1: u32,
    a2: u32,
    gate_87f340: bool,
    dword_7c3cf0: i32,
    mut load: impl FnMut(u32) -> i32,
    mut set_volume: impl FnMut(i32, i32),
    mut play: impl FnMut(u32) -> i32,
    event_state: &mut i32,
) -> i32 {
    if a2 < 0x33 {
        if a2 == 50 && a1 <= 0x31 {
            let r = load(a1);
            if r != 0 {
                set_volume(100, dword_7c3cf0 / 2);
                *event_state = a2 as i32;
                return play(0);
            }
            return r;
        }
        return a2 as i32;
    }
    if a2 <= 0x33 {
        if gate_87f340 {
            set_volume(100, dword_7c3cf0 / 2);
            *event_state = a2 as i32;
            return play(a1);
        }
        return a2 as i32;
    }
    if a2 == 52 && a1 <= 0x31 {
        let r = load(a1);
        if r != 0 {
            set_volume(100, dword_7c3cf0 / 2);
            *event_state = a2 as i32;
            return play(0);
        }
        return r;
    }
    a2 as i32
}

/// Blend result of `sub_43BCA0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectBlend {
    pub weight: f32,
    pub remainder: f32,
    pub blended: [f32; 3],
}

/// `sub_43BCA0` (`0x0043BCA0`): blend an effect point towards the target.
///
/// The decompilation computes
/// `v7 = 1.442695040888963407 * ((field356 + flt_592A45) * flt_592A49)`,
/// then `v33 = 1 / (2^v7 + 1)` and `v32 = 1 - v33`. The transformed point
/// is `field388..396 + target_pos`; the final vector is
/// `point * v32 + a2 * v33`. Only that closed-form blend is modelled; the
/// preceding `sub_5072D0`/`sub_506FB0`/`sub_506E50` helpers stay partial.
pub fn sub_43bca0_blend(
    field356: f32,
    flt_592a45: f32,
    flt_592a49: f32,
    point: [f32; 3],
    target: [f32; 3],
) -> EffectBlend {
    let exponent = (field356 + flt_592a45) as f64 * flt_592a49 as f64;
    let v7 = std::f64::consts::LOG2_E * exponent;
    let weight = 1.0 / (v7.exp2() + 1.0);
    let remainder = 1.0 - weight;
    EffectBlend {
        weight: weight as f32,
        remainder: remainder as f32,
        blended: [
            (point[0] as f64 * remainder + target[0] as f64 * weight) as f32,
            (point[1] as f64 * remainder + target[1] as f64 * weight) as f32,
            (point[2] as f64 * remainder + target[2] as f64 * weight) as f32,
        ],
    }
}

/// `sub_5277D0` (`0x005277D0`): particle spawn gate.
///
/// `v10 = ((dword_853B5C >> 1) % (2 * field12 + 2)) == 0`. Mode 2 rejects;
/// mode 1 rejects when `v10` is true. A third gate requires
/// `((dword_853B5C >> 1) % (field12 + 1)) == 0`. The returned boolean is
/// `v10`. `sub_5277D0_recip` is `1.0 / a1[8]`, and a velocity vector of
/// all-zero low-31-bit dwords clears `v11[0]`.
pub fn sub_5277d0_gate(mode_7c3d44: u32, tick: u32, field12: i32) -> Option<bool> {
    if field12 < 0 {
        return None;
    }
    let v9 = field12 as u32;
    let half = tick >> 1;
    let v10 = half % (2 * v9 + 2) == 0;
    if mode_7c3d44 == 2 || (mode_7c3d44 == 1 && v10) {
        return None;
    }
    if half % (v9 + 1) != 0 {
        return None;
    }
    Some(v10)
}

pub fn sub_5277d0_recip(field8: i32) -> f32 {
    1.0 / field8 as f32
}

pub fn sub_5277d0_velocity_is_zero(v: [f32; 3]) -> bool {
    v.iter().all(|x| (x.to_bits() & 0x7FFF_FFFF) == 0)
}

/// Table selection of `sub_4481B0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTable {
    Off5b0528,
    Off5b0538,
    Off5b0590,
}

/// One of the 192 grid circles built by `sub_4481B0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridCircle {
    pub sin_x: f32,
    pub cos_z: f32,
    pub plane: i32,
    pub sin_x_hi: f32,
    pub cos_z_hi: f32,
    pub ext_x: f32,
    pub ext_y: f32,
    pub ext_z: f32,
    pub w: f32,
}

/// `sub_4481B0` (`0x004481B0`): init grid circle tables.
///
/// `a2 == 0` selects `off_5B0528`, `a2 <= 1` selects `off_5B0538`, `a2 == 2`
/// selects `off_5B0590`, and every other value falls back to `off_5B0528`.
/// The random-call tail is five weight-7 draws plus a sixth weight 3 when
/// `dword_8287C0 & 1`, else 7. The 24-entry table is cleared to
/// `(-13684865, 0)`. For the 192 circles, `v10` starts at 0 and advances by
/// `flt_593105`: low table gets `(-sin(v10)*flt_593109, cos(v10)*flt_593109)`,
/// high table `(-sin(v10)*flt_59310D, cos(v10)*flt_59310D)`, both planes 0;
/// extents are `(i % 8) * flt_593111` in x and y, 0 in z; w is 1.0.
pub fn sub_4481b0_table(a2: u32) -> GridTable {
    if a2 == 0 {
        GridTable::Off5b0528
    } else if a2 <= 1 {
        GridTable::Off5b0538
    } else if a2 == 2 {
        GridTable::Off5b0590
    } else {
        GridTable::Off5b0528
    }
}

pub fn sub_4481b0_weight_scheme(mask_8287c0: u32) -> [i32; 6] {
    let last = if mask_8287c0 & 1 != 0 { 3 } else { 7 };
    [7, 7, 7, 7, 7, last]
}

pub fn sub_4481b0_clear_table(table: &mut [[i32; 2]; 24]) {
    for entry in table.iter_mut() {
        *entry = [-13684865, 0];
    }
}

pub fn sub_4481b0_circles(
    start_angle: f32,
    step: f32,
    scale_lo: f32,
    scale_hi: f32,
    extent_scale: f32,
) -> Vec<GridCircle> {
    let mut out = Vec::with_capacity(192);
    let mut angle = start_angle;
    for i in 0..192usize {
        let s = angle.sin();
        let c = angle.cos();
        let ext = (i % 8) as f32 * extent_scale;
        out.push(GridCircle {
            sin_x: -s * scale_lo,
            cos_z: c * scale_lo,
            plane: 0,
            sin_x_hi: -s * scale_hi,
            cos_z_hi: c * scale_hi,
            ext_x: ext,
            ext_y: ext,
            ext_z: 0.0,
            w: 1.0,
        });
        angle += step;
    }
    out
}

/// Car-slot header read by `sub_431550`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RacerSlot {
    pub pos: [f32; 3],
    pub heading: f32,
    pub basis: [f32; 9],
    pub extra: [f32; 3],
    pub word68: u16,
    pub word70: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RacerResetResult {
    pub v20: i32,
    pub v21: i32,
    pub v22: i32,
    pub pos: [f32; 3],
    pub heading: f32,
    pub basis: [f32; 9],
    pub diff: [f32; 3],
    pub field44_after: f32,
    pub flags4_6_zero: bool,
}

/// `sub_431550` (`0x00431550`): reset racer from a car slot.
///
/// `v20 = 2` when the slot word at `+68` is 2, else 0. The slot word at `+70`
/// selects `(v21, v22)` as `(1063172178, 0)` for 0, `(1059816735, 2)` for 1,
/// `(1061158912, 1)` for 2, `(1061997773, 3)` for 3, and the default falls
/// back to `(1063172178, 0)`. Position, heading, basis and the three-float
/// extra block are copied; `field44` is multiplied by `flt_592844`; the
/// difference between the slot position and the track row position is stored
/// in the 80-byte scratch record; flags bytes 4 and 6 are cleared. The
/// physics and render helpers are outside this model.
pub fn sub_431550_reset(
    slot: &RacerSlot,
    track_pos: [f32; 3],
    field44_before: f32,
    flt_592844: f32,
) -> RacerResetResult {
    let v20 = if slot.word68 == 2 { 2 } else { 0 };
    let (v21, v22) = match slot.word70 {
        0 => (1063172178, 0),
        1 => (1059816735, 2),
        2 => (1061158912, 1),
        3 => (1061997773, 3),
        _ => (1063172178, 0),
    };
    RacerResetResult {
        v20,
        v21,
        v22,
        pos: slot.pos,
        heading: slot.heading,
        basis: slot.basis,
        diff: [
            slot.pos[0] - track_pos[0],
            slot.pos[1] - track_pos[1],
            slot.pos[2] - track_pos[2],
        ],
        field44_after: field44_before * flt_592844,
        flags4_6_zero: true,
    }
}

/// `sub_523520` (`0x00523520`): score bucket selection.
///
/// Node type 0 averages four heights with `dbl_59EDA2`; node type 1 averages
/// three heights with `dbl_59EDB2`. Both compute
/// `(v - a2 + flt_86FAB0) * flt_59EDAA` as a double, truncate to int and
/// clamp to `0..3999`. Other node types skip the bucket. The linked-list
/// writes `dword_8702B4/dword_8702B8[2*v4]` are external.
pub fn sub_523520_bucket(
    node_type: u16,
    heights: &[f32],
    a2: f32,
    scale3: f64,
    scale4: f64,
    offset: f32,
    slope: f32,
) -> Option<usize> {
    let (sum, scale) = match node_type {
        0 => {
            let s: f32 = heights.get(0..4)?.iter().sum();
            (s as f64, scale4)
        }
        1 => {
            let s: f32 = heights.get(0..3)?.iter().sum();
            (s as f64, scale3)
        }
        _ => return None,
    };
    let v = sum * scale;
    let raw = ((v - a2 as f64 + offset as f64) * slope as f64) as i32;
    Some(raw.clamp(0, 3999) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1.0e-5, "{a} != {b}");
    }

    #[test]
    fn sub_487e40_slots_match_decompiled_truncation() {
        let values = [0x1234, -3, 70000, 255, -1, 32767, 0, 99];
        let present = [true, false, true, true, false, false, true, true];
        let out = sub_487e40_resolve_slots(present, |slot| values[slot]);
        assert_eq!(out, [0x1234, -1, 70000u32 as i16, 255, -1, -1, 0, 99]);
        assert_eq!(out[2], 4464);
    }

    #[test]
    fn sub_525800_voice_pick_matches_decompiled_formula() {
        assert_eq!(sub_525800_parameter(51200), 50);
        assert_eq!(sub_525800_parameter(131072), 127);
        assert_eq!(sub_525800_parameter(0x7fff_ffff), -1);

        let mut table = VoiceSlotTable {
            slots: vec![VoiceSlot::default(); 2],
            last_pick: 7,
        };
        let mut draws = [7u64, 7, 5].into_iter();
        let mut resets = Vec::new();
        let mut alloc_args = None;
        let picked = sub_525800_pick_voice(
            &mut table,
            0,
            11,
            625,
            51200,
            10,
            || draws.next().unwrap(),
            [true, true],
            0x5cf0f8,
            |a, b| resets.push((a, b)),
            |bank, id, density, parameter| {
                alloc_args = Some((bank, id, density, parameter));
                424
            },
        );
        assert_eq!(picked, 5);
        assert_eq!(resets, vec![(5625, 0), (5625, 0)]);
        assert_eq!(alloc_args, Some((0x5cf0f8, 5, 112, 50)));
        assert_eq!(
            table.slots[0],
            VoiceSlot {
                used: 1,
                voice: 11,
                allocation: 424
            }
        );
        assert_eq!(table.last_pick, 5);
        let mut extra_draws = 0;
        let again = sub_525800_pick_voice(
            &mut table,
            0,
            99,
            0,
            0,
            10,
            || {
                extra_draws += 1;
                0
            },
            [false, false],
            0,
            |_, _| panic!("no reset on used slot"),
            |_, _, _, _| panic!("no alloc on used slot"),
        );
        assert_eq!(again, 0);
        assert_eq!(extra_draws, 0);
    }

    #[test]
    fn sub_52c4f0_round_gate_branches() {
        let mut gate_calls = 0;
        let ok = sub_52c4f0_round_gate(
            0,
            1,
            5,
            |_| 77,
            |_| 55,
            || Some(true),
            || {
                gate_calls += 1;
                true
            },
            || false,
            false,
        );
        assert!(ok);
        assert_eq!(gate_calls, 0);

        assert!(!sub_52c4f0_round_gate(
            1,
            2,
            77,
            |i| {
                assert_eq!(i, 2);
                77
            },
            |_| 55,
            || Some(true),
            || true,
            || false,
            false
        ));
        let calls = Rc::new(RefCell::new(Vec::new()));
        let calls_in = Rc::clone(&calls);
        assert!(sub_52c4f0_round_gate(
            1,
            2,
            78,
            |_| 77,
            |_| 55,
            || Some(true),
            || {
                calls_in.borrow_mut().push("410");
                true
            },
            || {
                calls_in.borrow_mut().push("380");
                false
            },
            false
        ));
        assert_eq!(*calls.borrow(), vec!["410", "380"]);
        assert!(!sub_52c4f0_round_gate(
            2,
            0,
            55,
            |_| 0,
            |i| {
                assert_eq!(49 * i, 0);
                55
            },
            || Some(true),
            || true,
            || false,
            false
        ));
        assert!(sub_52c4f0_round_gate(
            2,
            3,
            56,
            |_| 0,
            |_| 55,
            || Some(true),
            || true,
            || false,
            false
        ));
        let gate_after_early = Cell::new(0);
        assert!(!sub_52c4f0_round_gate(
            4,
            0,
            0,
            |_| 0,
            |_| 0,
            || None,
            || {
                gate_after_early.set(gate_after_early.get() + 1);
                true
            },
            || {
                gate_after_early.set(gate_after_early.get() + 1);
                false
            },
            false
        ));
        assert_eq!(gate_after_early.get(), 0);
        assert!(!sub_52c4f0_round_gate(
            4,
            0,
            0,
            |_| 0,
            |_| 0,
            || Some(false),
            || true,
            || false,
            false
        ));
        assert!(sub_52c4f0_round_gate(
            4,
            0,
            0,
            |_| 0,
            |_| 0,
            || Some(true),
            || true,
            || false,
            false
        ));
        assert!(!sub_52c4f0_round_gate(
            0,
            0,
            0,
            |_| 0,
            |_| 0,
            || Some(true),
            || true,
            || false,
            true
        ));
    }

    #[test]
    fn sub_4e6c30_spawn_scalar_formula() {
        let p = sub_4e6c30_spawn(
            41,
            2.0,
            -2,
            [10.0, 20.0, 30.0],
            0.5,
            0.25,
            10,
            10,
            100,
            5.0,
            15,
        )
        .unwrap();
        assert_eq!(p.id, 41);
        close(p.field3, 8.0);
        close(p.field4, 22.0);
        close(p.field6, 35.5);
        close(p.life, 4.5);
        assert!(p.nested);
        let p = sub_4e6c30_spawn(
            41,
            2.0,
            -2,
            [10.0, 20.0, 30.0],
            0.5,
            0.25,
            10,
            10,
            100,
            5.0,
            20,
        )
        .unwrap();
        assert!(!p.nested);
        assert!(sub_4e6c30_spawn(1, 0.0, 0, [0.0; 3], 0.0, 0.0, 0, 0, 0, 0.0, 0).is_none());
    }

    #[test]
    fn sub_55caa0_clamps_and_records_scroll() {
        let bounds = ScrollBounds {
            x_base: 0,
            x_limit: 100,
            y_base: 0,
            y_limit: 50,
        };
        let mut state = ScrollState::default();
        let mut scrolls = Vec::new();
        let mut ticks = 0;
        let out = sub_55caa0_update_scroll(
            -5,
            20,
            true,
            7,
            true,
            bounds,
            &mut state,
            |x, y| scrolls.push((x, y)),
            || ticks += 1,
        );
        assert_eq!(out, Some((0, 20)));
        assert_eq!(scrolls, vec![(0, 20)]);
        assert_eq!(
            state,
            ScrollState {
                saved_x: 0,
                saved_y: 20,
                last_a4: 7
            }
        );
        assert_eq!(ticks, 1);
        let out = sub_55caa0_update_scroll(
            10,
            20,
            false,
            9,
            true,
            bounds,
            &mut state,
            |_, _| panic!("inside bounds"),
            || panic!("a3 false"),
        );
        assert_eq!(out, Some((10, 20)));
        assert_eq!(state.saved_x, 10);
        assert_eq!(state.last_a4, 9);
        assert_eq!(ticks, 1);
        assert_eq!(
            sub_55caa0_update_scroll(
                10,
                20,
                true,
                0,
                false,
                bounds,
                &mut state,
                |_, _| panic!("inactive"),
                || panic!("inactive")
            ),
            None
        );
        assert_eq!(sub_55caa0_clamp(150, 0, 100), 100);
        assert_eq!(sub_55caa0_clamp(-1, 0, 100), 0);
    }

    #[test]
    fn sub_4661c0_option_refresh_order_and_flag() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let log_a = Rc::clone(&log);
        let log_b = Rc::clone(&log);
        let mut flag = 0u8;
        let ret = sub_4661c0_refresh_options(
            9,
            true,
            7,
            |i| i + 1,
            |v| log_a.borrow_mut().push(("a", v)),
            |i| i + 6,
            |v| log_b.borrow_mut().push(("b", v)),
            &mut flag,
        );
        assert_eq!(ret, 0);
        assert_eq!(flag, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                ("a", 1),
                ("b", 6),
                ("a", 2),
                ("b", 7),
                ("a", 3),
                ("b", 8),
                ("a", 4),
                ("b", 9),
                ("a", 5),
                ("b", 10)
            ]
        );
        let mut flag2 = 0x80u8;
        sub_4661c0_refresh_options(9, false, 8, |_| 0, |_| {}, |_| 0, |_| {}, &mut flag2);
        assert_eq!(flag2, 0x80);
    }

    #[test]
    fn sub_43e5d0_wheel_pose_modes_and_vectors() {
        let input = WheelPoseInput {
            mode: 0,
            parent_pos: [1.0, 2.0, 3.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            z_offset: 4.0,
            steer: 10.0,
            pitch_scale: 2.0,
            scale_240: 0.5,
        };
        let consts = WheelPoseConsts {
            dbl_592a7a: 0.5,
            flt_592a82: 1.0,
            flt_592a86: 2.0,
        };
        let mut got_mode = -1;
        let (pos, basis) = sub_43e5d0_wheel_pose(input, consts, |mode, _, b| {
            got_mode = mode;
            *b
        });
        assert_eq!(got_mode, 0);
        for (a, b) in pos.iter().zip([1.0, 3.0, 5.0]) {
            close(*a, b);
        }
        assert_eq!(basis, input.basis);

        let (pos, _) =
            sub_43e5d0_wheel_pose(WheelPoseInput { mode: 1, ..input }, consts, |_, _, b| *b);
        for (a, b) in pos.iter().zip([1.0, 3.0, 1.0]) {
            close(*a, b);
        }
        let (pos, _) =
            sub_43e5d0_wheel_pose(WheelPoseInput { mode: 3, ..input }, consts, |_, _, b| *b);
        for (a, b) in pos.iter().zip([21.0, 3.0, 5.0]) {
            close(*a, b);
        }
        let (pos, _) =
            sub_43e5d0_wheel_pose(WheelPoseInput { mode: 2, ..input }, consts, |_, _, b| *b);
        for (a, b) in pos.iter().zip([-19.0, 3.0, 5.0]) {
            close(*a, b);
        }
    }

    #[test]
    fn sub_519890_viewport_op_sequence() {
        let layout = sub_519890_viewport(640, 480, true, 100, [10.9, 20.2, 110.7, 40.5]);
        assert_eq!(layout.dword_8539cc, 102);
        assert_eq!((layout.rect_sx, layout.rect_sy), (101, 480));
        assert_eq!(layout.ops.len(), 2 + 8 + 4);
        assert_eq!(
            &layout.ops[..2],
            &[ViewportOp::F60(480), ViewportOp::FF0(480)]
        );
        for pair in layout.ops[2..10].chunks(2) {
            assert_eq!(pair, &[ViewportOp::F60(480), ViewportOp::FF0(240)]);
        }
        assert_eq!(
            &layout.ops[10..],
            &[
                ViewportOp::F60(120),
                ViewportOp::FF0(101),
                ViewportOp::F60(480),
                ViewportOp::FF0(480)
            ]
        );
        let split = sub_519890_viewport(640, 480, false, 7, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(split.ops[0], ViewportOp::FF0(320));
        assert_eq!(split.ops[1], ViewportOp::F60(480));
        assert_eq!(split.rect_sx, 1);
        assert_eq!(
            sub_519890_viewport(641, 480, false, 0, [0.0; 4]).ops[0],
            ViewportOp::FF0(320)
        );
    }

    #[test]
    fn sub_4ca730_rows_match_decompiled_coefficients() {
        let rows = sub_4ca730_rows(
            [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]],
            [0.5, 1.0, 0.25],
            [10.0, 20.0, 30.0],
            0.5,
            0.25,
            1.5,
            2.0,
        );
        for (a, b) in rows.first.iter().zip([2.0, 0.25, 1.0]) {
            close(*a, b);
        }
        for (a, b) in rows.base_row.iter().zip([7.0, 10.25, 16.0]) {
            close(*a, b);
        }
        close(rows.yaw_out, 2.0);
    }

    #[test]
    fn sub_449160_timer_paths_and_damping() {
        let params = LeanTimerParams {
            damp: 0.1,
            dword_676120: 50,
            dword_676124: 77,
            dword_7c4ccc: 1,
        };
        let mut s = LeanTimerState {
            timer: 5,
            has_slot: false,
            speed: 0.2,
            flags504: 0x04,
            field220: 1.0,
            vel88: 0.2,
            vel92: 0.3,
            vel96: 0.4,
            field24: 0.1,
            field412: 0.2,
            ..LeanTimerState::default()
        };
        let mut callbacks = 0;
        let out = sub_449160_update(&mut s, &params, || callbacks += 1);
        assert_eq!(out, LeanTimerOutcome::Callback448e60);
        assert_eq!(s.timer, 0);
        close(s.vel88, 0.18);
        close(s.vel92, 0.27);
        close(s.vel96, 0.36);
        assert_eq!(callbacks, 1);

        let mut t = LeanTimerState {
            timer: 5,
            has_slot: true,
            slot_flags: 0x0e,
            speed: 0.8,
            flags504: 0x10,
            field472: 2,
            field220: 100.0,
            field24: 1.0,
            field412: 1.0,
            ..LeanTimerState::default()
        };
        assert_eq!(
            sub_449160_update(&mut t, &params, || panic!("no callback")),
            LeanTimerOutcome::Keep
        );
        assert_eq!(t.timer, 2);

        s.timer = 0;
        s.speed = 0.8;
        s.flags504 = 0x04;
        s.field472 = 0;
        s.field220 = 100.0;
        s.field24 = 1.0;
        s.field412 = 1.0;
        let _ = sub_449160_update(&mut s, &params, || panic!("no callback"));
        assert_eq!(s.timer, 77);
        s.timer = 0;
        s.flags504 = 0;
        let _ = sub_449160_update(&mut s, &params, || panic!("no callback"));
        assert_eq!(s.timer, 50);

        let mut u = LeanTimerState {
            timer: 2,
            has_slot: true,
            slot_flags: 3,
            speed: 0.95,
            field472: 3,
            flags504: 0x10,
            field24: 1.0,
            field412: 1.0,
            ..LeanTimerState::default()
        };
        let _ = sub_449160_update(&mut u, &params, || panic!("no callback"));
        assert_eq!(u.timer, 0);
    }

    #[test]
    fn sub_445c30_gather_event_order() {
        let racers = [
            GatherRacer {
                flag504: 1,
                field1408: 1,
                field1420: 20,
                field1424: 24,
                field1428: 28,
                field1432: 32,
                field1436: 36,
                field1440: 40,
                field1444: 44,
            },
            GatherRacer {
                flag504: 0,
                field1408: 101,
                field1420: 120,
                field1424: 124,
                field1428: 128,
                field1432: 132,
                field1436: 136,
                field1440: 140,
                field1444: 144,
            },
        ];
        let mut out = Vec::new();
        let mut gate = [true, false].into_iter();
        let ret = sub_445c30_gather(&racers, || gate.next().unwrap(), &mut out);
        assert_eq!(ret, 2);
        assert_eq!(
            out,
            vec![
                GatherEvent::Value(1),
                GatherEvent::Fixed448520,
                GatherEvent::Value(20),
                GatherEvent::Value(24),
                GatherEvent::Value(28),
                GatherEvent::Value(32),
                GatherEvent::Value(40),
                GatherEvent::Value(44),
                GatherEvent::Fixed4c1570,
                GatherEvent::Value(36),
                GatherEvent::PerRacer(0),
                GatherEvent::Value(101),
                GatherEvent::Fixed448520,
                GatherEvent::Value(124),
                GatherEvent::Value(128),
                GatherEvent::Value(132),
                GatherEvent::Value(140),
                GatherEvent::Value(144),
                GatherEvent::Value(136),
                GatherEvent::PerRacer(1),
            ]
        );
    }

    #[test]
    fn sub_44aea0_wheel_effect_paths() {
        let mut state = WheelEffectState {
            mode2508: 1,
            temperature2560: 9,
            stored2512: [0; 3],
        };
        let mut stopped = 0;
        let mut applied = Vec::new();
        let mut seen_index = None;
        let ret = sub_44aea0_apply(
            &mut state,
            true,
            0,
            0,
            0xab,
            2,
            2,
            [10, 20, 30],
            55,
            0.18,
            0.4,
            2.0,
            || stopped += 1,
            |a, b, c, d, e| applied.push((a, b, c, d, e)),
            |index| {
                seen_index = Some(index);
                77
            },
        );
        assert_eq!(ret, Some(77));
        assert_eq!(stopped, 1);
        assert_eq!(seen_index, Some(2124));
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].0, 0);
        assert_eq!(applied[0].1, 1.0);
        close(applied[0].2, 0.36);
        assert_eq!(applied[0].3, 2);
        assert_eq!(applied[0].4, 55);
        assert_eq!(
            state,
            WheelEffectState {
                mode2508: 2,
                temperature2560: 77,
                stored2512: [10, 20, 30]
            }
        );
        let mut missing = WheelEffectState {
            mode2508: 0,
            temperature2560: 5,
            stored2512: [1, 2, 3],
        };
        let ret = sub_44aea0_apply(
            &mut missing,
            false,
            0,
            0,
            0,
            1,
            0,
            [4, 5, 6],
            0,
            0.18,
            0.4,
            2.0,
            || {},
            |_, _, _, _, _| panic!("missing path has no apply"),
            |_| panic!("missing path has no table"),
        );
        assert_eq!(ret, None);
        assert_eq!(missing.mode2508, 0);
        assert_eq!(missing.temperature2560, 0);
        assert_eq!(missing.stored2512, [1, 2, 3]);
    }

    #[test]
    fn sub_417260_heading_wrap_and_early_exit() {
        let env = HeadingEnv {
            track_len: 1000,
            dword_7c4cf0: 0,
            dword_853b58: 1,
            dword_7c4d4c: 100,
            dword_67612c: 10.0,
            flt_591e14: 2.0,
        };
        let mut st = HeadingState {
            heading: 600,
            road_pos: 200,
            field12: 1.0,
            field20: [0.0; 3],
            field488: 50,
            field684: 0,
            field2036: 9.0,
            field460: 0,
            field464: 0,
            field1136: 0,
            field1449: 3,
        };
        let calls = Rc::new(RefCell::new(Vec::new()));
        let c20 = Rc::clone(&calls);
        let c500 = Rc::clone(&calls);
        let c680 = Rc::clone(&calls);
        let out = sub_417260_update(
            &mut st,
            &env,
            || c20.borrow_mut().push("c20"),
            |pos| {
                assert_eq!(pos, 200);
                true
            },
            || {
                c500.borrow_mut().push("500");
                3.5
            },
            |_| [0.5, 0.25, 0.125],
            || c680.borrow_mut().push("680"),
        );
        assert_eq!(out, HeadingOutcome::Continued);
        assert_eq!(*calls.borrow(), vec!["c20", "500", "680"]);
        assert_eq!(st.heading, 0);
        close(st.field12, 21.0);
        close(st.field20[0], 1.75);
        close(st.field20[1], 0.875);
        close(st.field20[2], 0.4375);
        assert_eq!((st.field460, st.field464, st.field1136), (256, 256, 256));
        assert_eq!(st.field1449, 1);

        let mut early = HeadingState {
            heading: -100,
            road_pos: 900,
            field12: 2.0,
            field20: [0.0; 3],
            field488: 0,
            field684: 0,
            field2036: 0.0,
            field460: 1,
            field464: 1,
            field1136: 1,
            field1449: 3,
        };
        let out = sub_417260_update(
            &mut early,
            &env,
            || panic!("no c20"),
            |_| panic!("no rot"),
            || panic!("no get"),
            |_| panic!("no row"),
            || panic!("no 680"),
        );
        assert_eq!(out, HeadingOutcome::EarlyResult(1));
        assert_eq!(early.field12, 2.0);

        let mut disabled = early;
        let env_off = HeadingEnv {
            dword_853b58: 0,
            dword_7c4cf0: 1,
            ..env
        };
        assert_eq!(
            sub_417260_update(
                &mut disabled,
                &env_off,
                || panic!(),
                |_| panic!(),
                || panic!(),
                |_| panic!(),
                || panic!()
            ),
            HeadingOutcome::EarlyResult(-1)
        );

        let mut zero_timer = HeadingState { field684: 3, ..st };
        zero_timer.heading = 250;
        zero_timer.road_pos = 200;
        zero_timer.field12 = 1.0;
        zero_timer.field20 = [1.0, 1.0, 1.0];
        let out = sub_417260_update(
            &mut zero_timer,
            &env,
            || {},
            |_| false,
            || panic!("field684==3 short-circuits"),
            |_| panic!("field684==3 short-circuits"),
            || {},
        );
        assert_eq!(out, HeadingOutcome::Continued);
        assert_eq!(zero_timer.field20, [0.0; 3]);
    }

    #[test]
    fn sub_55a580_loader_magic_gate() {
        assert_eq!(
            sub_55a580_library_attempts("thrash"),
            ["thrash".to_string(), "thrasha".to_string()]
        );
        let mut set_calls = Vec::new();
        let never_about = || panic!("about must not be called when LoadLibrary failed");
        let p = sub_55a580_after_load(
            false,
            true,
            true,
            |a, b| set_calls.push((a, b)),
            never_about,
        );
        assert_eq!(
            p,
            ThrashProbe {
                v2: 0,
                dword_5c39b4: 0,
                set_state: None
            }
        );
        assert!(set_calls.is_empty());

        let p = sub_55a580_after_load(
            true,
            true,
            true,
            |a, b| set_calls.push((a, b)),
            || Some(860112472),
        );
        assert_eq!(p.v2, 1);
        assert_eq!(p.dword_5c39b4, 1);
        assert_eq!(p.set_state, Some((31, 104)));
        assert_eq!(set_calls, vec![(31, 104)]);

        for magic in [Some(860112434), Some(860112472)] {
            let p = sub_55a580_after_load(true, false, true, |_, _| {}, || magic);
            assert_eq!(p.dword_5c39b4, 1);
            assert_eq!(p.set_state, None);
        }
        assert_eq!(
            sub_55a580_after_load(true, false, true, |_, _| {}, || Some(1)).dword_5c39b4,
            0
        );
        assert_eq!(
            sub_55a580_after_load(true, true, false, |_, _| {}, || { panic!("about missing") })
                .dword_5c39b4,
            0
        );
    }

    #[test]
    fn sub_55e930_modem_filter() {
        let candidates = vec![
            ModemCandidate {
                index: 0,
                flags: 0x10,
                name: "COM1".into(),
            },
            ModemCandidate {
                index: 1,
                flags: 0x00,
                name: "Port2".into(),
            },
            ModemCandidate {
                index: 2,
                flags: 0x11,
                name: "COM3".into(),
            },
            ModemCandidate {
                index: 3,
                flags: 0x10,
                name: "COM4".into(),
            },
        ];
        let got = sub_55e930_enumerate(&candidates);
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].index, 0);
        assert_eq!(got[1].index, 2);
        assert_eq!(got[2].index, 3);
        assert_eq!(got[2].name, "COM4");
    }

    #[test]
    fn sub_486500_paths_and_scan_cap() {
        assert_eq!(
            sub_486500_paths("C:\\nfs4\\", "rp4"),
            (
                "C:\\nfs4\\replay.rp4".to_string(),
                "C:\\nfs4\\Saves\\*.rp4".to_string()
            )
        );
        let names: Vec<String> = (0..250).map(|i| format!("r{i}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let got = sub_486500_scan(refs);
        assert_eq!(got.len(), 200);
        assert_eq!(got[0], "r0");
        assert_eq!(got[199], "r199");
        assert_eq!(sub_486500_scan(["a", "b"]), vec!["a", "b"]);
    }

    #[test]
    fn sub_462630_row_bits() {
        let mut header = 0x10u8;
        let mut rows = [0u8; 4];
        sub_462630_apply_rows(&mut header, &mut rows, 2, true);
        assert_eq!(header, 0x10);
        assert_eq!(rows, [0, 0x80, 0, 0]);
        let mut header = 0x10u8;
        let mut rows = [0u8; 4];
        sub_462630_apply_rows(&mut header, &mut rows, 0, false);
        assert_eq!(header, 0x11);
        assert_eq!(rows, [0, 0x80, 0x80, 0]);
        let mut header = 0u8;
        let mut rows = [0x80u8; 4];
        sub_462630_apply_rows(&mut header, &mut rows, 1, true);
        assert_eq!(header, 0);
        assert_eq!(rows, [0x80, 0, 0x80, 0x80]);
    }

    #[test]
    fn sub_464200_convertible_option_bits() {
        let mut opts = ConvertibleOptionBytes {
            opt7: 3,
            opt8: 0xFF,
            opt9: 0,
            opt10: 0,
            dword_7c4b4c: 7,
            dword_5b251c: 2,
        };
        let v21 = sub_464200_update(true, true, 0, 0, 0, 0, &mut opts);
        assert_eq!(v21, 0);
        assert_eq!(opts.opt9, 1);
        assert_eq!(opts.opt10, 1);
        assert_eq!(opts.opt7, 3);
        assert_eq!(opts.opt8, 0xFF);
        assert_eq!(opts.dword_7c4b4c, 0);
        assert_eq!(opts.dword_5b251c, 3);

        let v21 = sub_464200_update(false, false, i32::MIN, 1, 0, 0, &mut opts);
        assert_eq!(v21, 1);
        assert_eq!(opts.opt7, 2);
        assert_eq!(opts.opt8, 0x7E);
        assert_eq!(opts.dword_5b251c, 2);
        assert_eq!(
            sub_464200_update(false, true, 0, i32::MIN, 0, 0, &mut opts),
            0
        );
    }

    #[test]
    fn sub_43bf60_spawn_guard_and_offset() {
        let mut calls = Vec::new();
        let out = sub_43bf60_spawn(
            1,
            2,
            5,
            9,
            false,
            false,
            false,
            false,
            [10.0, 20.0, 30.0],
            [1.0, 2.0, 3.0],
            |second, v| calls.push((second, v)),
        );
        assert_eq!(
            out,
            EffectSpawnOutcome::Spawned {
                diff: [9.0, 18.0, 27.0],
                field356: 0,
                field364: 5,
                first_4414e0: true
            }
        );
        assert_eq!(calls, vec![(false, 2), (true, 2)]);

        calls.clear();
        let out = sub_43bf60_spawn(
            1,
            2,
            16,
            9,
            false,
            false,
            false,
            false,
            [0.0; 3],
            [0.0; 3],
            |second, v| calls.push((second, v)),
        );
        assert_eq!(
            out,
            EffectSpawnOutcome::Spawned {
                diff: [0.0; 3],
                field356: 0,
                field364: 16,
                first_4414e0: false
            }
        );
        assert_eq!(calls, vec![(true, 2)]);

        calls.clear();
        for early_case in 0..5 {
            let out = sub_43bf60_spawn(
                1,
                2,
                if early_case == 4 { 19 } else { 5 },
                9,
                early_case == 0,
                early_case == 1,
                early_case == 2,
                early_case == 3,
                [0.0; 3],
                [0.0; 3],
                |second, v| calls.push((second, v)),
            );
            assert_eq!(out, EffectSpawnOutcome::Early);
        }
        assert!(calls.is_empty());
    }

    #[test]
    fn sub_40fb90_vehicle_ai_branching() {
        let base = VehicleAiInput {
            word420: 0,
            field68: 0.5,
            byte1135: false,
            field2100: 0,
            field1084: 1.0,
            flags505: 0,
            row68: 100,
            row56: 1.0,
            row72: 100,
            row60: 1.0,
            field2072: 5.0,
            v2: 1.0,
            flt_591778: 2.0,
            flt_5ccb30_abs: 1.0,
            dword_853b5c: 10,
            field1512: 5,
            field412: 10.0,
            dbl_591780: 1.0,
            field1076_abs: 2.0,
            flt_591788: 1.0,
            field2084: 0.0,
            dbl_591790: 1.0,
        };
        assert_eq!(sub_40fb90_decide(&base), VehicleAiOutcome::EE90ThenE0A0);
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput { word420: 1, ..base }),
            VehicleAiOutcome::Unhandled
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                field68: 0.2,
                ..base
            }),
            VehicleAiOutcome::Stop
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                byte1135: true,
                ..base
            }),
            VehicleAiOutcome::E340ThenD2E0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                field2100: 1,
                ..base
            }),
            VehicleAiOutcome::Eba0ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                field1084: -1.0,
                ..base
            }),
            VehicleAiOutcome::Eba0ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                flags505: 2,
                field2084: 0.0,
                ..base
            }),
            VehicleAiOutcome::Eba0ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                flags505: 2,
                field2084: 2.0,
                ..base
            }),
            VehicleAiOutcome::E610ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                row68: -4,
                field412: 0.5,
                field2084: 2.0,
                ..base
            }),
            VehicleAiOutcome::E610ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                dword_853b5c: 1,
                ..base
            }),
            VehicleAiOutcome::F570ThenE0A0
        );
        assert_eq!(
            sub_40fb90_decide(&VehicleAiInput {
                row68: -4,
                field412: 0.5,
                ..base
            }),
            VehicleAiOutcome::Eba0ThenE0A0
        );
    }

    #[test]
    fn sub_45f990_minimap_dispatch() {
        assert_eq!(sub_45f990_y((500 << 16) | 1234), 300);
        assert_eq!(sub_45f990_y(800 << 16), 600);
        let mut calls = 0;
        assert_eq!(
            sub_45f990_dispatch(1, false, false, 0, 0, || calls += 1),
            MinimapOutcome::Ignored
        );
        assert_eq!(
            sub_45f990_dispatch(2, true, true, 0, 0, || calls += 1),
            MinimapOutcome::Pause
        );
        assert_eq!(
            sub_45f990_dispatch(2, true, false, 0, 0, || calls += 1),
            MinimapOutcome::Ignored
        );
        assert_eq!(calls, 0);
        assert_eq!(
            sub_45f990_dispatch(2, false, false, 500 << 16, 0, || calls += 1),
            MinimapOutcome::HudDrawn
        );
        assert_eq!(calls, 1);
        assert_eq!(
            sub_45f990_dispatch(2, false, false, 800 << 16, 1, || calls += 1),
            MinimapOutcome::HudDrawn
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn sub_401dc0_settle_toggle_and_rows() {
        let row = SettleRow {
            pos: [1, 2, 3],
            vec24: [4, 5, 6],
            vec36: [7, 8, 9],
        };
        let mut calls = Vec::new();
        let mut post = 0;
        let r = sub_401dc0_settle(&row, 1.0, -1.0, true, |v| calls.push(v), || post += 1);
        assert_eq!(r.v12, 1);
        assert_eq!(r.rows, [[1, 2, 3], [4, 5, 6], [7, 8, 9]]);
        assert_eq!(r.words588_590, [1, 1, 1]);
        assert_eq!(calls, vec![0, 1]);
        assert_eq!(post, 2);

        let r = sub_401dc0_settle(&row, 1.0, 1.0, false, |_| {}, || {});
        assert_eq!(r.v12, 1);
        assert_eq!(r.words588_590, [1, 1, 1]);
        let r = sub_401dc0_settle(&row, -1.0, 1.0, true, |_| {}, || {});
        assert_eq!(r.v12, 1);
        let r = sub_401dc0_settle(&row, 0.0, 0.0, false, |_| {}, || {});
        assert_eq!(r.v12, 0);
    }

    #[test]
    fn sub_420c30_cd_poll_timer() {
        assert_eq!(sub_420c30_ticks(0), 0);
        assert_eq!(sub_420c30_ticks(500), 32);
        assert_eq!(sub_420c30_ticks(1000), 64);
        assert_eq!(sub_420c30_ticks(15625), 1000);

        let mut st = CdPollState::default();
        assert_eq!(
            sub_420c30_poll(1000, true, 0, &mut st),
            CdPollOutcome::Continue
        );
        assert_eq!(st.retry, 1);
        st.retry = 127;
        assert_eq!(
            sub_420c30_poll(1000, true, 0, &mut st),
            CdPollOutcome::RetryBucket(1)
        );
        assert_eq!(st.retry, 0);
        st.retry = 5;
        assert_eq!(
            sub_420c30_poll(1000, true, 0, &mut st),
            CdPollOutcome::RetryBucket(0)
        );
        assert_eq!(st.retry, 6);

        let mut sp = CdPollState::default();
        assert_eq!(
            sub_420c30_poll(1000, false, 0, &mut sp),
            CdPollOutcome::WaitUntil(128)
        );
        assert_eq!(sp.last_tick, 0);
        assert_eq!(
            sub_420c30_poll(2000, false, 0, &mut sp),
            CdPollOutcome::Continue
        );
        assert_eq!(sp.last_tick, 128);
        assert_eq!(
            sub_420c30_poll(2000, false, 1, &mut sp),
            CdPollOutcome::NoOp
        );
        assert_eq!(sp.last_tick, 128);
    }

    #[test]
    fn sub_44d7e0_trail_emission_and_reset() {
        let basis = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut counter = 10;
        let mut emits = Vec::new();
        let mut touched = 0;
        let mut probed = 0;
        let ret = sub_44d7e0_update(
            true,
            &mut counter,
            60,
            || touched += 1,
            || {
                probed += 1;
                true
            },
            [1.0, 2.0, 3.0],
            &basis,
            [4.0, 5.0, 6.0],
            1,
            7.5,
            5.0,
            0,
            0.8,
            0.1,
            0.2,
            0.5,
            |e| emits.push(e),
        );
        assert_eq!(ret, 0);
        assert_eq!(counter, 0);
        assert_eq!((touched, probed), (0, 0));
        assert_eq!(
            emits,
            vec![
                TrailEmit::Small {
                    pos: [5.0, 7.0, 9.0],
                    counter: 11
                },
                TrailEmit::Flame {
                    pos: [5.0, 7.0, 9.0],
                    field1404: 7.5
                }
            ]
        );

        let mut counter = 64;
        let mut emits = Vec::new();
        let ret = sub_44d7e0_update(
            true,
            &mut counter,
            60,
            || {},
            || panic!("no probe"),
            [1.0, 2.0, 3.0],
            &basis,
            [4.0, 5.0, 6.0],
            2,
            1.0,
            5.0,
            0,
            0.4,
            0.1,
            0.2,
            0.5,
            |e| emits.push(e),
        );
        assert_eq!(ret, 65);
        assert_eq!(
            emits,
            vec![TrailEmit::Large {
                pos: [5.0, 7.0, 9.0]
            }]
        );

        let mut counter = 1;
        let mut emits = Vec::new();
        let mut touched = 0;
        let mut probed = 0;
        let _ = sub_44d7e0_update(
            true,
            &mut counter,
            49,
            || touched += 1,
            || {
                probed += 1;
                false
            },
            [1.0, 2.0, 3.0],
            &basis,
            [4.0, 5.0, 6.0],
            2,
            1.0,
            5.0,
            0,
            0.8,
            0.1,
            0.2,
            0.5,
            |e| emits.push(e),
        );
        assert_eq!((touched, probed), (1, 1));
        assert!(emits.is_empty());
        let mut inactive = 5;
        assert_eq!(
            sub_44d7e0_update(
                false,
                &mut inactive,
                0,
                || panic!(),
                || panic!(),
                [0.0; 3],
                &basis,
                [0.0; 3],
                0,
                0.0,
                0.0,
                0,
                0.0,
                0.0,
                0.0,
                0.0,
                |_| panic!()
            ),
            5
        );
    }

    #[test]
    fn sub_4f4590_setup_copies_and_corrects() {
        let row = TrackSetupRow {
            pos: [10.0, 20.0, 30.0],
            basis: [9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0],
        };
        let state = sub_4f4590_setup(&row, [1.0, 2.0, 3.0], 7.0, 1, 0xAB, 2.5);
        close(state.pos[0], 11.0);
        close(state.pos[1], 19.5);
        close(state.pos[2], 33.0);
        close(state.copied_pos[0], 11.0);
        close(state.copied_pos[1], 22.0);
        close(state.copied_pos[2], 33.0);
        assert_eq!(state.basis, row.basis);
        assert_eq!(state.orientation, [0.0, 1.0, 0.0]);
        assert_eq!(state.field104, 7.0);
        assert_eq!(state.field54, 20.0);
        assert_eq!(state.field55, 0.0);
        assert_eq!(state.field117, 0xAB);
        assert_eq!(state.field118, 0xAB & 0x1F);
        let state = sub_4f4590_setup(&row, [0.0; 3], 0.0, 0, 0, 0.0);
        assert_eq!(state.field117, 1);
        assert_eq!(state.field118, 1);
    }

    #[test]
    fn sub_503480_patch_apply_counts() {
        let kinds = [0u16, 4, 9, 2];
        let mut log = Vec::new();
        let (applied, unmarked) = sub_503480_apply(
            &kinds,
            &[(0, 10), (1, 20), (3, 30), (2, 40)],
            |slot, kind, offset| log.push((slot, kind, offset)),
        );
        assert_eq!(applied, 3);
        assert_eq!(unmarked, 0);
        assert_eq!(log, vec![(0, 0, 10), (1, 4, 20), (3, 2, 30)]);
        let mut none = Vec::new();
        let (applied, unmarked) = sub_503480_apply(&kinds, &[(0, 1)], |slot, kind, offset| {
            none.push((slot, kind, offset))
        });
        assert_eq!((applied, unmarked), (1, 3));
        assert_eq!(none, vec![(0, 0, 1)]);
    }

    #[test]
    fn sub_44e380_name_tag_state() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut input = NameTagInput {
            flags504: 0x20,
            field1772: 1,
            dword_7c4cf8: true,
            pos: [1.0, 2.0, 3.0],
            basis: identity,
            tag_basis: identity,
            field2668: 0.25,
            field2672: 0.5,
            per_racer_enabled: vec![true, false],
            per_racer_type: vec![b'S', b'X'],
        };
        let state = sub_44e380_update(&input).unwrap();
        assert_eq!(state.tag_pos, [1.0, 3.0, 3.0]);
        assert_eq!(state.tag_basis, identity);
        assert_eq!(state.scale, [3.5, 15.0, 30.0]);
        assert_eq!(state.extra, [0.25, 0.5]);
        assert_eq!(state.local, [-1.0, -3.0, -3.0]);
        assert!(state.hook);
        input.per_racer_type = vec![b'X', b'X'];
        assert!(!sub_44e380_update(&input).unwrap().hook);
        input.flags504 = 0;
        assert!(sub_44e380_update(&input).is_none());
    }

    #[test]
    fn sub_545990_rounding_and_flags() {
        assert_eq!(sub_545990_round(0xF, 0, 10), 16);
        assert_eq!(sub_545990_round(0x7, 1, 22), 24);
        // asm 0x5459ba..0x5459cb: a2 is clamped to max(a2, 8) before adding
        // the 16-byte header and rounding to the descriptor's alignment.
        assert_eq!(sub_545990_round(0x7, 0, 0), 8);
        assert_eq!(sub_545990_round(0x7, 0, 7), 8);
        assert_eq!(sub_545990_round(0x7, 0, 8), 8);
        assert_eq!(sub_545990_round(0x7, 0, 956), 960);
        assert_eq!(sub_545990_flags(0x300, 0x13, true), 0x313);
        assert_eq!(sub_545990_flags(0x300, 0x13, false), 0x213);
        assert_eq!(sub_545990_user_ptr(0x1000), 0x1010);
    }

    #[test]
    fn sub_504898_startup_defaults() {
        let (defaults, lowest, off, result) = sub_504898_defaults(0x10, 0x1234_5678);
        assert_eq!(defaults.display, [640, 480, 16, 1]);
        assert_eq!(defaults.befs, [1, 1, 1]);
        assert_eq!(defaults.flt_5b0830, 1.0);
        assert_eq!(defaults.flt_5b0834, 0.0);
        assert_eq!(lowest, 4);
        assert!(!off);
        assert_eq!(result, 0x1234_5078);
        let (_, lowest, off, _) = sub_504898_defaults(0x1, 0);
        assert_eq!(lowest, 0);
        assert!(off);
        let (_, lowest, off, _) = sub_504898_defaults(0, 0);
        assert_eq!(lowest, 0);
        assert!(!off);
        assert!(sub_504898_alloc_ok(27058176));
        assert!(!sub_504898_alloc_ok(27058175));
    }

    #[test]
    fn sub_526230_audio_dispatch() {
        let mut event = 0;
        let mut volumes = Vec::new();
        let mut loads = Vec::new();
        let mut plays = Vec::new();
        let ret = sub_526230_dispatch(
            5,
            50,
            false,
            1000,
            |id| {
                loads.push(id);
                1
            },
            |a, b| volumes.push((a, b)),
            |id| {
                plays.push(id);
                77
            },
            &mut event,
        );
        assert_eq!(ret, 77);
        assert_eq!(event, 50);
        assert_eq!(loads, vec![5]);
        assert_eq!(volumes, vec![(100, 500)]);
        assert_eq!(plays, vec![0]);

        let ret = sub_526230_dispatch(
            5,
            50,
            false,
            1000,
            |_| 0,
            |_, _| panic!("no volume on failed load"),
            |_| panic!("no play on failed load"),
            &mut event,
        );
        assert_eq!(ret, 0);
        assert_eq!(event, 50);

        let mut event = 0;
        let ret = sub_526230_dispatch(
            7,
            51,
            true,
            1000,
            |_| panic!("no load for 51"),
            |a, b| volumes.push((a, b)),
            |id| {
                plays.push(id);
                9
            },
            &mut event,
        );
        assert_eq!(ret, 9);
        assert_eq!(event, 51);
        assert_eq!(volumes.last(), Some(&(100, 500)));
        assert_eq!(plays.last(), Some(&7));
        assert_eq!(
            sub_526230_dispatch(
                7,
                51,
                false,
                1000,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &mut event
            ),
            51
        );
        let mut event = 0;
        let ret = sub_526230_dispatch(49, 52, false, 0, |_| 2, |_, _| {}, |_| 42, &mut event);
        assert_eq!(ret, 42);
        assert_eq!(event, 52);
        assert_eq!(
            sub_526230_dispatch(
                50,
                50,
                false,
                0,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &mut event
            ),
            50
        );
        assert_eq!(
            sub_526230_dispatch(
                0,
                49,
                false,
                0,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &mut event
            ),
            49
        );
        assert_eq!(
            sub_526230_dispatch(
                0,
                53,
                false,
                0,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                &mut event
            ),
            53
        );
    }

    #[test]
    fn sub_43bca0_blend_formula() {
        let b = sub_43bca0_blend(
            1.0,
            0.0,
            std::f32::consts::LN_2,
            [5.0, 9.0, 13.0],
            [20.0; 3],
        );
        close(b.weight, 1.0 / 3.0);
        close(b.remainder, 2.0 / 3.0);
        close(b.blended[0], 10.0);
        close(b.blended[1], 12.666_667);
        close(b.blended[2], 15.333_333);
        let half = sub_43bca0_blend(
            0.0,
            0.0,
            std::f32::consts::LN_2,
            [2.0, 4.0, 6.0],
            [10.0, 20.0, 30.0],
        );
        assert_eq!(half.weight, 0.5);
        assert_eq!(half.remainder, 0.5);
        assert_eq!(half.blended, [6.0, 12.0, 18.0]);
        assert!(
            sub_43bca0_blend(100.0, 0.0, std::f32::consts::LN_2, [1.0; 3], [2.0; 3]).weight
                < 1.0e-6
        );
        assert!(
            sub_43bca0_blend(-100.0, 0.0, std::f32::consts::LN_2, [1.0; 3], [2.0; 3]).weight
                > 0.999_999
        );
    }

    #[test]
    fn sub_5277d0_spawn_gates() {
        assert_eq!(sub_5277d0_gate(0, 32, 3), Some(true));
        assert_eq!(sub_5277d0_gate(0, 24, 3), Some(false));
        assert_eq!(sub_5277d0_gate(1, 16, 3), None);
        assert_eq!(sub_5277d0_gate(0, 16, 3), Some(true));
        assert_eq!(sub_5277d0_gate(0, 4, 3), None);
        assert_eq!(sub_5277d0_gate(2, 32, 3), None);
        assert_eq!(sub_5277d0_gate(0, 0, 0), Some(true));
        assert_eq!(sub_5277d0_gate(0, 2, 0), Some(false));
        assert_eq!(sub_5277d0_recip(4), 0.25);
        assert!(sub_5277d0_velocity_is_zero([0.0, -0.0, 0.0]));
        assert!(!sub_5277d0_velocity_is_zero([1.0e-6, 0.0, 0.0]));
    }

    #[test]
    fn sub_4481b0_grid_tables() {
        assert_eq!(sub_4481b0_table(0), GridTable::Off5b0528);
        assert_eq!(sub_4481b0_table(1), GridTable::Off5b0538);
        assert_eq!(sub_4481b0_table(2), GridTable::Off5b0590);
        assert_eq!(sub_4481b0_table(3), GridTable::Off5b0528);
        assert_eq!(sub_4481b0_weight_scheme(0), [7, 7, 7, 7, 7, 7]);
        assert_eq!(sub_4481b0_weight_scheme(1), [7, 7, 7, 7, 7, 3]);
        let mut table = [[1, 2]; 24];
        sub_4481b0_clear_table(&mut table);
        assert!(table.iter().all(|e| *e == [-13684865, 0]));
        let circles = sub_4481b0_circles(0.25, 0.5, 2.0, 3.0, 0.5);
        assert_eq!(circles.len(), 192);
        let first = circles[0];
        let s = 0.25f32.sin();
        let c = 0.25f32.cos();
        close(first.sin_x, -s * 2.0);
        close(first.cos_z, c * 2.0);
        close(first.sin_x_hi, -s * 3.0);
        close(first.cos_z_hi, c * 3.0);
        assert_eq!(
            (first.plane, first.ext_x, first.ext_y, first.ext_z),
            (0, 0.0, 0.0, 0.0)
        );
        assert_eq!(first.w, 1.0);
        assert_eq!(circles[1].ext_x, 0.5);
        assert_eq!(circles[191].ext_x, 3.5);
    }

    #[test]
    fn sub_431550_reset_mapping() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut slot = RacerSlot {
            pos: [10.0, 20.0, 30.0],
            heading: 1.25,
            basis: identity,
            extra: [7.0, 8.0, 9.0],
            word68: 2,
            word70: 2,
        };
        let r = sub_431550_reset(&slot, [1.0, 2.0, 3.0], 2.0, 0.5);
        assert_eq!(r.v20, 2);
        assert_eq!(r.v21, 1061158912);
        assert_eq!(r.v22, 1);
        assert_eq!(r.pos, slot.pos);
        assert_eq!(r.heading, 1.25);
        assert_eq!(r.basis, identity);
        assert_eq!(r.diff, [9.0, 18.0, 27.0]);
        assert_eq!(r.field44_after, 1.0);
        assert!(r.flags4_6_zero);
        for (word70, expect) in [
            (0, (1063172178, 0)),
            (1, (1059816735, 2)),
            (2, (1061158912, 1)),
            (3, (1061997773, 3)),
            (9, (1063172178, 0)),
        ] {
            slot.word70 = word70;
            let r = sub_431550_reset(&slot, [0.0; 3], 1.0, 1.0);
            assert_eq!((r.v21, r.v22), expect);
        }
        slot.word68 = 3;
        assert_eq!(sub_431550_reset(&slot, [0.0; 3], 1.0, 1.0).v20, 0);
    }

    #[test]
    fn sub_523520_score_buckets() {
        assert_eq!(
            sub_523520_bucket(
                1,
                &[10.0, 20.0, 30.0, 1000.0],
                5.0,
                1.0 / 3.0,
                0.0,
                2.0,
                10.0
            ),
            Some(170)
        );
        assert_eq!(
            sub_523520_bucket(0, &[1.0, 2.0, 3.0, 4.0], 10.0, 0.0, 2.5, 1.0, 10.0),
            Some(160)
        );
        assert_eq!(
            sub_523520_bucket(1, &[0.0; 3], 100.0, 1.0, 0.0, 0.0, 40.0),
            Some(0)
        );
        assert_eq!(
            sub_523520_bucket(0, &[100.0; 4], 0.0, 0.0, 1.0, 0.0, 40.0),
            Some(3999)
        );
        assert_eq!(
            sub_523520_bucket(2, &[1.0; 4], 0.0, 1.0, 1.0, 0.0, 1.0),
            None
        );
        assert_eq!(
            sub_523520_bucket(1, &[1.0, 2.0], 0.0, 1.0, 0.0, 0.0, 1.0),
            None
        );
    }
}
