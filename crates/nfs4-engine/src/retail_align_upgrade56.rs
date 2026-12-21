//! Round 56: complete retail models for residual partial ledger rows in
//! `0x0042CE90..=0x00449B30`, re-derived from the full disassembly in
//! `re/ida/bin/nfs4.exe` (4.50).  External helpers are represented as
//! recorded call events or explicit host-provided results; all arithmetic,
//! branch conditions and field mutations of the retail bodies are modelled.

#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop)]

const SPEED_GATE_BITS: i32 = 0x3F34_FDF4;

/// Tables used by the particle step routines `sub_43E7D0` / `sub_43EE70`.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleTables {
    /// `dword_661968[kind]` - behaviour class of a particle kind.
    pub kind_type: Vec<i32>,
    /// `dword_65A9D4[2*kind]` - nonzero keeps the interpolated target.
    pub keep_target: Vec<i32>,
    /// `dword_65A9D8[2*kind]` - used only by `sub_43EE70` (> 32 override).
    pub override_flag: Vec<i32>,
}

impl ParticleTables {
    fn kind(&self, k: usize) -> i32 {
        self.kind_type.get(k).copied().unwrap_or(0)
    }
    fn keep(&self, k: usize) -> i32 {
        self.keep_target.get(k).copied().unwrap_or(0)
    }
    fn over(&self, k: usize) -> i32 {
        self.override_flag.get(k).copied().unwrap_or(0)
    }
}

/// The particle object fields read or written by the two step routines.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleFrame {
    /// `+0x0E8` state machine word.
    pub state: i32,
    /// `+0x0D8` stored boolean (written when the speed gate fires at state 0).
    pub stored: i32,
    /// `+0x0EC` velocity copy processed on the stack.
    pub velocity: [f32; 3],
    /// `+0x020` integrated position.
    pub position: [f32; 3],
    /// `+0x014` final output position.
    pub out: [f32; 3],
    /// `+0x00C` index into `kind_type`.
    pub kind: usize,
    /// `+0x0FC` float argument to `sub_43E270`.
    pub arg_fc: f32,
    /// `+0x100` integer argument to `sub_43E310`.
    pub arg_100: i32,
}

/// Fields of the racer structure referenced through `frame+4`.
#[derive(Clone, Debug, PartialEq)]
pub struct RacerFrame {
    /// `+0x080` signed speed bits compared with `0x3F34FDF4`.
    pub speed_bits: i32,
    /// `+0x008` position copied into the final output.
    pub pos: [f32; 3],
    /// `+0x034` 3x3 row-major rotation matrix.
    pub matrix: [f32; 9],
    /// `+0x094` side velocity scale.
    pub side: f32,
    /// `+0x098` forward velocity scale.
    pub forward: f32,
    /// `+0x434` first drag radius component.
    pub drag_a: f32,
    /// `+0x43C` second drag radius component.
    pub drag_b: f32,
    /// `[[racer+0x474]+0x278]` vertical speed floor (`sub_43E7D0` only).
    pub bonus_speed: f32,
    /// `+0xA08` signed word compared with zero when the gate writes `stored`.
    pub stop_threshold: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParticleCall {
    /// `sub_43E270(frame, frame.arg_fc) -> result`.
    Step(f32),
    /// `sub_43E310(racer, frame.arg_100, &velocity)`.
    Apply(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleOutcome {
    pub frame: ParticleFrame,
    pub calls: Vec<ParticleCall>,
}

fn mat_mul(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

/// Shared switch/tail of `sub_43E7D0` and `sub_43EE70`.
fn particle_tail(
    f: &mut ParticleFrame,
    racer: &RacerFrame,
    tables: &ParticleTables,
    mut v: [f32; 3],
    k: f32,
) {
    let ty = tables.kind(f.kind);
    let transformed = match ty {
        1 => mat_mul(&racer.matrix, [v[0], v[1], -v[2]]),
        3 => mat_mul(&racer.matrix, [v[2], v[1], 0.0]),
        2 => {
            v = [-v[2], v[1], 0.0];
            mat_mul(&racer.matrix, v)
        }
        _ => mat_mul(&racer.matrix, v),
    };
    if matches!(ty, 1 | 2 | 3) {
        f.out = [
            racer.pos[0] + transformed[0],
            racer.pos[1] + transformed[1],
            racer.pos[2] + transformed[2],
        ];
        return;
    }
    let base = if f.state == 1 {
        f.state = 0;
        transformed
    } else if tables.keep(f.kind) != 0 {
        transformed
    } else {
        f.position
    };
    f.position = [
        base[0] + (transformed[0] - base[0]) * k,
        base[1] + (transformed[1] - base[1]) * k,
        base[2] + (transformed[2] - base[2]) * k,
    ];
    f.out = [
        racer.pos[0] + f.position[0],
        racer.pos[1] + f.position[1],
        racer.pos[2] + f.position[2],
    ];
}

/// `sub_43E7D0`: particle velocity integration with the `9.0` / `0.5`
/// acceleration terms, type switch and state machine.
///
/// `step_result` is the value returned by `sub_43E270` (the `var_4` factor).
/// `apply_result` is the velocity written by `sub_43E310` when it is invoked.
pub fn sub_43e7d0_upgrade(
    input: &ParticleFrame,
    racer: &RacerFrame,
    tables: &ParticleTables,
    step_result: f32,
    apply_result: [f32; 3],
) -> ParticleOutcome {
    let mut f = input.clone();
    let mut calls = Vec::new();
    let mut v = f.velocity;
    let k;
    if racer.speed_bits < SPEED_GATE_BITS {
        if f.state == 0 {
            f.stored = i32::from(racer.stop_threshold > 0);
        }
        f.state = 3;
        f.state -= 1;
        k = 0.0;
    } else if f.state == 0 {
        calls.push(ParticleCall::Step(step_result));
        let ty = tables.kind(f.kind);
        if !matches!(ty, 1 | 2 | 3) {
            calls.push(ParticleCall::Apply(f.arg_100));
            v = apply_result;
        }
        k = step_result;
    } else {
        f.state -= 1;
        k = 0.0;
    }
    // `fld 9.0; fld [eax+278h]; fcom st(1)` selects max(9.0, bonus).
    let bonus = if racer.bonus_speed > 9.0 {
        9.0
    } else {
        racer.bonus_speed
    };
    v[1] += bonus;
    v[1] += 0.5 * racer.side;
    v[2] -= 0.5 * racer.forward;
    particle_tail(&mut f, racer, tables, v, k);
    ParticleOutcome { frame: f, calls }
}

/// `sub_43EE70`: the vehicle variant of the particle step.  It first applies
/// the `override_flag > 32` velocity `[0, 1, -3.25]`, uses the `0.5` side
/// terms and subtracts `min(6.0, 0.05 * hypot(drag_a, drag_b))` from z.
pub fn sub_43ee70_upgrade(
    input: &ParticleFrame,
    racer: &RacerFrame,
    tables: &ParticleTables,
    step_result: f32,
    apply_result: [f32; 3],
) -> ParticleOutcome {
    let mut f = input.clone();
    let mut calls = Vec::new();
    let mut v = f.velocity;
    if tables.over(f.kind) > 32 {
        v = [0.0, 1.0, -3.25];
    }
    let k;
    if racer.speed_bits < SPEED_GATE_BITS {
        if f.state == 0 {
            f.stored = i32::from(racer.stop_threshold > 0);
        }
        f.state = 3;
        f.state -= 1;
        k = 0.0;
    } else if f.state == 0 {
        calls.push(ParticleCall::Step(step_result));
        let ty = tables.kind(f.kind);
        if !matches!(ty, 1 | 2 | 3) {
            calls.push(ParticleCall::Apply(f.arg_100));
            v = apply_result;
        }
        k = step_result;
    } else {
        f.state -= 1;
        k = 0.0;
    }
    v[1] += 0.5 * racer.side;
    v[2] -= 0.5 * racer.forward;
    let mut drag = (racer.drag_a * racer.drag_a + racer.drag_b * racer.drag_b).sqrt() * 0.05;
    if drag > 6.0 {
        drag = 6.0;
    }
    v[2] -= drag;
    particle_tail(&mut f, racer, tables, v, k);
    ParticleOutcome { frame: f, calls }
}

// ---------------------------------------------------------------------------
// sub_42CE90 @ 0x0042CE90 - audio channel volume classification.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub42ce90Slot {
    /// `dword_5CF1F4[2*channel]`; `u32::MAX` means "no voice".
    pub id: u32,
    /// `dword_5CF1F8[2*channel]`; the mode word the slot was built for.
    pub mode: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub42ce90State {
    /// `dword_7C4D30`: bits 0x40 and 0x80 form the special channel exception.
    pub flags_7c4d30: u32,
    /// `dword_7C4CE4`: 3 widens channels 20/34 by 1.5x.
    pub mode_7c4ce4: i32,
    pub gain_7c3d00: i32,
    pub gain_7c3d04: i32,
    /// `dword_5CEFE0`, `dword_5CEFE4`, `dword_5CEFE8`, `dword_5CEFEC`.
    pub coef: [i32; 4],
    /// `dword_5CF0B0`, `dword_5CF0BC`, `dword_5CF0A4`, `dword_5CF0D4`.
    pub class_b0: u32,
    pub class_bc: u32,
    pub class_a4: u32,
    pub class_d4: u32,
    /// `dword_5CF098[3*k]` flattened: class_of(k) = classes[3*k].
    pub classes: Vec<u32>,
    /// `dword_5CF1A0`.
    pub class_1a0: u32,
    /// `dword_5AEB54[channel]` default class index.
    pub class_map: Vec<i32>,
    /// `dword_5CF090`, number of active voices.
    pub pending: i32,
    /// `dword_5CF1F4` / `dword_5CF1F8` interleaved slot arrays.
    pub slots: Vec<Sub42ce90Slot>,
    /// `dword_5AEC04`, selects the `a5` mix argument.
    pub flag_5aec04: i32,
}

impl Sub42ce90State {
    fn class_of(&self, channel: usize) -> u32 {
        let k = self.class_map.get(channel).copied().unwrap_or(0);
        let idx = 3 * k as usize;
        self.classes.get(idx).copied().unwrap_or(u32::MAX)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub42ce90Call {
    /// `sub_42E1F0(eax=class, edx=mode, ecx=volume, ebx=a5, stack=arg)`.
    Alloc {
        class: u32,
        mode: i32,
        volume: i32,
        ebx: i32,
        stack_arg: i32,
        ret: u32,
    },
    /// `sub_54B010(slot_id)`.
    Stop(u32),
    /// `sub_54ADF0(slot_id, volume)`.
    SetVolume { slot: u32, volume: i32 },
    /// `sub_54B19C(slot_id, pan)`.
    SetPan { slot: u32, pan: i32 },
    /// `sub_54B1D0(slot_id, edx, ebx=0)`.
    Mix {
        slot: u32,
        edx: i32,
        ebx: i32,
        ret: i32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub42ce90Outcome {
    pub ret: i32,
    pub calls: Vec<Sub42ce90Call>,
}

fn clamp_0_127(v: i32) -> i32 {
    v.clamp(0, 127)
}

/// `sub_42CE90` full body: volume classification, gain selection, cache
/// update and the three call sequences (allocation, stop+allocation, reuse).
pub fn sub_42ce90_upgrade(
    st: &mut Sub42ce90State,
    channel: usize,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    alloc_ret: u32,
    mix_ret: i32,
) -> Sub42ce90Outcome {
    let mut calls = Vec::new();
    let v14 = clamp_0_127(a4);
    let mut v15 = clamp_0_127(a3);
    let mut v12 = a2;
    let v17: u32;
    if ((st.flags_7c4d30 & 0x40) != 0 || (st.flags_7c4d30 & 0x80) != 0)
        && (channel == 16 || channel == 17)
        && a2 == 127
    {
        v17 = st.class_b0;
    } else if matches!(channel, 18 | 19 | 20 | 21 | 26 | 32 | 33 | 34 | 35 | 36) {
        v17 = st.class_bc;
        if st.mode_7c4ce4 == 3 && (channel == 20 || channel == 34) {
            v15 = (v15 >> 1) + v15;
            if v15 > 127 {
                v15 = 127;
            }
        }
    } else {
        v17 = match a2 {
            0 => st.class_a4,
            2 => st.classes.first().copied().unwrap_or(u32::MAX),
            10 | 11 => st.class_b0,
            12 => {
                v12 = 1;
                st.class_d4
            }
            _ => st.class_of(channel),
        };
    }
    let mut v16;
    let first = st.classes.first().copied().unwrap_or(u32::MAX);
    if v17 == first && v12 == 2 {
        v16 = (v15 * (st.gain_7c3d04 * st.coef[0])) >> 14;
    } else if v17 == st.class_1a0 && v12 == 2 {
        v16 = (v15 * (st.gain_7c3d04 * st.coef[1])) >> 14;
    } else if matches!(channel, 8 | 9 | 10 | 11) {
        v16 = (v15 * (65 * st.gain_7c3d04)) >> 14;
    } else if channel == 16 || channel == 17 {
        v16 = (v15 * (80 * st.gain_7c3d00)) >> 14;
    } else if v17 == st.class_bc {
        v16 = v15;
    } else if !matches!(channel, 4..=7 | 22..=25 | 27..=30) {
        let v7 = if channel == 37 || channel == 38 {
            st.gain_7c3d00 * (st.coef[2] + 10)
        } else {
            50 * st.gain_7c3d00
        };
        v16 = (v15 * v7) >> 14;
    } else if v17 == st.class_a4 {
        v16 = (v15 * (st.gain_7c3d00 * (st.coef[2] + 10))) >> 14;
    } else {
        v16 = (v15 * (95 * st.gain_7c3d00)) >> 14;
    }

    if matches!(channel, 19 | 31 | 33) {
        let ret = alloc_ret;
        calls.push(Sub42ce90Call::Alloc {
            class: v17,
            mode: v12,
            volume: v16,
            ebx: a5,
            stack_arg: 64,
            ret,
        });
        st.pending -= 1;
        st.slots[channel].id = ret;
        st.slots[channel].mode = v12;
        return Sub42ce90Outcome { ret: v12, calls };
    }
    if st.slots[channel].mode == v12 {
        if v17 == st.class_bc {
            v16 = (v15 * st.gain_7c3d00 * st.coef[3]) >> 14;
        }
        let slot = st.slots[channel].id;
        calls.push(Sub42ce90Call::SetVolume { slot, volume: v16 });
        calls.push(Sub42ce90Call::SetPan { slot, pan: v14 });
        let edx = if st.flag_5aec04 != 0 { a5 } else { 0 };
        calls.push(Sub42ce90Call::Mix {
            slot,
            edx,
            ebx: 0,
            ret: mix_ret,
        });
        return Sub42ce90Outcome {
            ret: mix_ret,
            calls,
        };
    }
    if st.slots[channel].id != u32::MAX && channel > 3 {
        calls.push(Sub42ce90Call::Stop(st.slots[channel].id));
        st.pending -= 1;
    }
    let ecx = if matches!(channel, 8 | 9 | 10 | 11) {
        0
    } else {
        v16
    };
    calls.push(Sub42ce90Call::Alloc {
        class: v17,
        mode: v12,
        volume: ecx,
        ebx: a5,
        stack_arg: v14,
        ret: alloc_ret,
    });
    st.slots[channel].id = alloc_ret;
    st.slots[channel].mode = v12;
    Sub42ce90Outcome { ret: v12, calls }
}

// ---------------------------------------------------------------------------
// sub_435280 @ 0x00435280 - projected triangle edge test and 3D clip code.
// ---------------------------------------------------------------------------

/// `flt_5B0950` @ 0x005B0950: horizontal projection scale (bits `0x44B4DA6E`,
/// 1446.825927734375), multiplied into every corner x at lines 168/198/228/242
/// of the decompiled `sub_435280`.
const SUB435280_PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` @ 0x005B0954: vertical projection scale (bits `0xC4B4DA6E`,
/// -1446.825927734375), multiplied into every corner y at lines 159/189/219/243.
const SUB435280_PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);

#[derive(Clone, Debug, PartialEq)]
pub struct Sub435280Viewport {
    /// `dword_680F78`.
    pub min_x: f32,
    /// `dword_680F7C`.
    pub max_x: f32,
    /// `dword_680F80`.
    pub min_y: f32,
    /// `dword_680F84`.
    pub max_y: f32,
    /// `dword_680F94`, the `>=` rejection on `1/z`.
    pub inv_z_limit: f32,
    /// `flt_680F98` x offset; screen x is `flt_5B0950 * (1/z) * x + offset`.
    pub offset_x: f32,
    /// `flt_680F9C` y offset; screen y is `flt_5B0954 * (1/z) * y + offset`.
    pub offset_y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub435280Result {
    /// One of the four `a2` half-plane tests fired.
    EarlyCull,
    /// After transform+translation, `max(|x|,|y|)*scale < z`.
    DepthCull,
    /// All four points passed; bitwise AND of the four clip codes.
    Clip(u8),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub435280Outcome {
    pub result: Sub435280Result,
    /// The four transformed+translated points (`stack[0x26..]`).
    pub points: [[f32; 3]; 4],
}

fn clip_code(p: [f32; 3], vp: &Sub435280Viewport) -> u8 {
    // `fld dword; fcom 0; if zero use 0.000015259022` (1/65536).
    let z = if p[2] == 0.0 { 1.0 / 65536.0 } else { p[2] };
    let inv = 1.0 / z;
    if inv < 0.0 || inv >= vp.inv_z_limit {
        return 16;
    }
    let mut code = 0u8;
    let yscreen = SUB435280_PROJ_V * inv * p[1] + vp.offset_y;
    if yscreen < 0.0 || yscreen < vp.min_y {
        code = 8;
    } else if yscreen > vp.max_y {
        code = 4;
    }
    let xscreen = SUB435280_PROJ_H * inv * p[0] + vp.offset_x;
    if xscreen < 0.0 || xscreen < vp.min_x {
        code |= 1;
    } else if xscreen > vp.max_x {
        code |= 2;
    }
    code
}

/// `sub_435280`: the complete body.  `a2` is a 12-float buffer interpreted as
/// four points; the `a1` screen position is `(x=a1+8, z=a1+16)`.
pub fn sub_435280_upgrade(
    sensor_x: f32,
    sensor_z: f32,
    a2: &[f32; 12],
    translation: [f32; 3],
    matrix: &[f32; 9],
    scale_in: f32,
    vp: &Sub435280Viewport,
) -> Sub435280Outcome {
    let p = |i: usize| -> [f32; 3] { [a2[3 * i], a2[3 * i + 1], a2[3 * i + 2]] };
    let (p0, p1, p2, p3) = (p(0), p(1), p(2), p(3));
    let c1 = (sensor_x - p2[0]) * (p1[2] - p2[2]) >= (p1[0] - p2[0]) * (sensor_z - p2[2]);
    let c2 = (sensor_z - p1[2]) * (p0[0] - p1[0]) <= (sensor_x - p1[0]) * (p0[2] - p1[2]);
    let c3 = (sensor_x - p3[0]) * (p2[2] - p3[2]) >= (p2[0] - p3[0]) * (sensor_z - p3[2]);
    let c4 = (p3[2] - p0[2]) * (sensor_x - p0[0]) >= (sensor_z - p0[2]) * (p3[0] - p0[0]);
    if c1 && c2 && c3 && c4 {
        return Sub435280Outcome {
            result: Sub435280Result::EarlyCull,
            points: [[0.0; 3]; 4],
        };
    }
    let scale = if scale_in > 1.0 { 1.0 } else { scale_in };
    let mut points = [[0.0f32; 3]; 4];
    for (i, dst) in points.iter_mut().enumerate() {
        let q = p(i);
        // `out = M_column * q + T` as in the disassembly: x uses m[0],m[3],m[6].
        let mut t = [
            q[0] * matrix[0] + q[1] * matrix[3] + q[2] * matrix[6],
            q[0] * matrix[1] + q[1] * matrix[4] + q[2] * matrix[7],
            q[0] * matrix[2] + q[1] * matrix[5] + q[2] * matrix[8],
        ];
        t[0] += translation[0];
        t[1] += translation[1];
        t[2] += translation[2];
        *dst = t;
        if t[0].abs() * scale < t[2] {
            return Sub435280Outcome {
                result: Sub435280Result::DepthCull,
                points,
            };
        }
        if t[1].abs() * scale < t[2] {
            return Sub435280Outcome {
                result: Sub435280Result::DepthCull,
                points,
            };
        }
    }
    let mut all = 0xFFu8;
    for t in points.iter() {
        all &= clip_code(*t, vp);
    }
    Sub435280Outcome {
        result: Sub435280Result::Clip(all),
        points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> ParticleTables {
        ParticleTables {
            kind_type: vec![0, 1, 2, 3, 9],
            keep_target: vec![0, 0, 0, 0, 1],
            override_flag: vec![0, 0, 0, 0, 33],
        }
    }

    fn frame() -> ParticleFrame {
        ParticleFrame {
            state: 0,
            stored: 0,
            velocity: [3.0, 4.0, 5.0],
            position: [1.0, 2.0, 3.0],
            out: [0.0; 3],
            kind: 0,
            arg_fc: 0.25,
            arg_100: 7,
        }
    }

    fn racer() -> RacerFrame {
        RacerFrame {
            speed_bits: 0x3F80_0000,
            pos: [10.0, 20.0, 30.0],
            matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            side: 2.0,
            forward: 4.0,
            drag_a: 6.0,
            drag_b: 8.0,
            bonus_speed: 12.0,
            stop_threshold: 0,
        }
    }

    #[test]
    fn sub_43e7d0_upgrade_full_flow() {
        let t = tables();
        let r = racer();
        // State 0, slow speed: state -> 2, stored follows threshold, k = 0.
        let mut slow = frame();
        slow.velocity = [0.0, 0.0, 0.0];
        let mut rs = r.clone();
        rs.speed_bits = 0x3F00_0000;
        rs.stop_threshold = 1;
        let o = sub_43e7d0_upgrade(&slow, &rs, &t, 0.5, [0.0; 3]);
        assert_eq!((o.frame.state, o.frame.stored), (2, 1));
        // v = [0, max(9,12)+1, 0-2] -> transformed identity; state 0 -> position
        // = base + k*(transformed - base) with k = 0, base = position.
        assert_eq!(o.frame.position, [1.0, 2.0, 3.0]);
        assert_eq!(o.frame.out, [11.0, 22.0, 33.0]);

        // State 0, fast, default kind: calls Step then Apply and blends.
        let o2 = sub_43e7d0_upgrade(&frame(), &r, &t, 0.5, [3.0, 4.0, 5.0]);
        assert_eq!(
            o2.calls,
            vec![ParticleCall::Step(0.5), ParticleCall::Apply(7)]
        );
        // v = [3, 4+min(9,12)+1=14, 5-2=3]; transformed = [3,14,3]
        // base = position [1,2,3]; pos = base + .5*(2,12,0) = [2,8,3]
        assert_eq!(o2.frame.position, [2.0, 8.0, 3.0]);
        assert_eq!(o2.frame.out, [12.0, 28.0, 33.0]);
        assert_eq!(o2.frame.state, 0);

        // State 1 decrements to 0 and forces k = 0; Step is not called.
        let mut f1 = frame();
        f1.state = 1;
        let o3 = sub_43e7d0_upgrade(&f1, &r, &t, 0.25, [0.0; 3]);
        assert_eq!((o3.frame.state, o3.calls.len()), (0, 0));
        assert_eq!(o3.frame.position, f1.position);

        // State 2 decrements to 1, then the default branch snaps the
        // interpolation base to the transformed target and clears state.
        let mut f2 = frame();
        f2.state = 2;
        let o4 = sub_43e7d0_upgrade(&f2, &r, &t, 0.75, [0.0; 3]);
        assert_eq!((o4.frame.state, o4.calls.len()), (0, 0));
        assert_eq!(o4.frame.position, [3.0, 14.0, 3.0]);

        // keep_target != 0 selects the transformed target as base even
        // without the state handshake.
        let mut f1b = frame();
        f1b.kind = 4;
        f1b.position = [0.0; 3];
        let o4b = sub_43e7d0_upgrade(&f1b, &r, &t, 0.5, [0.0; 3]);
        // apply_result zeroes the velocity, then label adds [0, 10, -2].
        assert_eq!(o4b.frame.position, [0.0, 10.0, -2.0]);

        // Case 1: negate z, transform, bypass position blend; kind 1.
        let mut f3 = frame();
        f3.kind = 1;
        let o5 = sub_43e7d0_upgrade(&f3, &r, &t, 0.5, [0.0; 3]);
        assert_eq!(o5.frame.out, [13.0, 34.0, 27.0]);
        assert_eq!(o5.frame.position, f3.position);
        // Case 2: [-z, y, 0]; kind 2.
        let mut f4 = frame();
        f4.kind = 2;
        let o6 = sub_43e7d0_upgrade(&f4, &r, &t, 0.5, [0.0; 3]);
        assert_eq!(o6.frame.out, [7.0, 34.0, 30.0]);
        // Case 3: [z, y, 0]; kind 3.
        let mut f5 = frame();
        f5.kind = 3;
        let o7 = sub_43e7d0_upgrade(&f5, &r, &t, 0.5, [0.0; 3]);
        assert_eq!(o7.frame.out, [13.0, 34.0, 30.0]);

        // Unknown kind calls Apply and uses its returned velocity.
        let mut f6 = frame();
        f6.kind = 4; // kind_type = 9, keep_target = 1
        let o8 = sub_43e7d0_upgrade(&f6, &r, &t, 0.5, [0.0, 0.0, 0.0]);
        assert_eq!(
            o8.calls,
            vec![ParticleCall::Step(0.5), ParticleCall::Apply(7)]
        );
        // v = [0, 0 + 12 + 1, 0 - 2] = [0, 13, -2]
        assert_eq!(o8.frame.out, [10.0, 30.0, 28.0]);
    }

    #[test]
    fn sub_43ee70_upgrade_override_drag_and_states() {
        let mut t = tables();
        t.kind_type[4] = 9;
        t.keep_target[4] = 0;
        t.override_flag[4] = 33;
        let mut r = racer();
        r.side = 2.0;
        r.forward = 4.0;
        let mut f = frame();
        f.kind = 4;
        // Override flag 33 > 32 -> v = [0,1,-3.25].
        // drag = hypot(6,8)*0.05 = 0.5.
        // v = [0, 1+1=2, -3.25-2-0.5=-5.75].
        let o = sub_43ee70_upgrade(&f, &r, &t, 0.5, [0.0, 1.0, -3.25]);
        assert_eq!(
            o.calls,
            vec![ParticleCall::Step(0.5), ParticleCall::Apply(7)]
        );
        let target = [0.0, 2.0, -5.75];
        assert_eq!(
            o.frame.position,
            [
                1.0 + (target[0] - 1.0) * 0.5,
                2.0 + (target[1] - 2.0) * 0.5,
                3.0 + (target[2] - 3.0) * 0.5
            ]
        );
        assert_eq!(o.frame.out[0], 10.0 + o.frame.position[0]);

        // Drag clamp to 6.0: hypot(100, 100)*0.05 ~ 7.07 -> 6.0.
        let mut r2 = r.clone();
        r2.drag_a = 100.0;
        r2.drag_b = 100.0;
        let mut f2 = frame();
        f2.kind = 0;
        f2.position = [0.0; 3];
        let o2 = sub_43ee70_upgrade(&f2, &r2, &t, 0.5, [3.0, 4.0, 5.0]);
        // v=[3, 4+1=5, 5-2-6=-3]; position = half of target (base 0)
        assert_eq!(o2.frame.position, [1.5, 2.5, -1.5]);

        // Slow speed gate sets stored and state=2; state decrements first.
        let mut rs = r.clone();
        rs.speed_bits = 0x3F00_0000;
        rs.stop_threshold = -1;
        let mut f3 = frame();
        f3.kind = 0;
        f3.state = 0;
        let o3 = sub_43ee70_upgrade(&f3, &rs, &t, 0.5, [0.0; 3]);
        assert_eq!((o3.frame.state, o3.frame.stored), (2, 0));
        assert!(o3.calls.is_empty());
    }
    fn sub42ce90_state() -> Sub42ce90State {
        Sub42ce90State {
            flags_7c4d30: 0,
            mode_7c4ce4: 0,
            gain_7c3d00: 100,
            gain_7c3d04: 200,
            coef: [16384, 8192, 20, 8192],
            class_b0: 400,
            class_bc: 200,
            class_a4: 300,
            class_d4: 500,
            classes: vec![100, 0, 0, 250, 0, 0, 350],
            class_1a0: 600,
            class_map: vec![0; 64],
            pending: 5,
            slots: vec![
                Sub42ce90Slot {
                    id: u32::MAX,
                    mode: 0,
                };
                64
            ],
            flag_5aec04: 0,
        }
    }

    #[test]
    fn sub_42ce90_upgrade_reuse_and_alloc_branches() {
        // Reuse path: channel 18 -> class_bc, mode matches, class_bc final scale.
        let mut st = sub42ce90_state();
        st.slots[18] = Sub42ce90Slot { id: 77, mode: 2 };
        let o = sub_42ce90_upgrade(&mut st, 18, 2, 64, 0, 9, 999, 5);
        assert_eq!(o.ret, 5);
        assert_eq!(
            o.calls,
            vec![
                Sub42ce90Call::SetVolume {
                    slot: 77,
                    volume: 3200
                },
                Sub42ce90Call::SetPan { slot: 77, pan: 0 },
                Sub42ce90Call::Mix {
                    slot: 77,
                    edx: 0,
                    ebx: 0,
                    ret: 5
                }
            ]
        );
        assert_eq!(st.pending, 5);

        // Allocation path for channel 31/19/33 (special stack arg 64).
        let mut st = sub42ce90_state();
        let o = sub_42ce90_upgrade(&mut st, 33, 5, 10, 200, 9, 777, 5);
        assert_eq!(o.ret, 5);
        assert_eq!(
            o.calls,
            vec![Sub42ce90Call::Alloc {
                class: 200,
                mode: 5,
                volume: 10,
                ebx: 9,
                stack_arg: 64,
                ret: 777
            }]
        );
        assert_eq!(
            (st.pending, st.slots[33].id, st.slots[33].mode),
            (4, 777, 5)
        );

        // Mode 3 widens 20/34 by 1.5x and caps at 127; mismatch frees old id.
        let mut st = sub42ce90_state();
        st.mode_7c4ce4 = 3;
        st.slots[20] = Sub42ce90Slot { id: 5, mode: 1 };
        let o = sub_42ce90_upgrade(&mut st, 20, 2, 64, 300, 8, 321, 5);
        assert_eq!(o.ret, 2);
        assert_eq!(
            o.calls,
            vec![
                Sub42ce90Call::Stop(5),
                Sub42ce90Call::Alloc {
                    class: 200,
                    mode: 2,
                    volume: 96,
                    ebx: 8,
                    stack_arg: 127,
                    ret: 321
                }
            ]
        );
        assert_eq!((st.pending, st.slots[20].id), (4, 321));

        // Channels 8..11 allocate with ecx = 0 on the mismatch path.
        let mut st = sub42ce90_state();
        st.slots[9] = Sub42ce90Slot { id: 3, mode: 0 };
        let o = sub_42ce90_upgrade(&mut st, 9, 2, 64, 0, 0, 42, 5);
        assert_eq!(
            o.calls,
            vec![
                Sub42ce90Call::Stop(3),
                Sub42ce90Call::Alloc {
                    class: 100,
                    mode: 2,
                    volume: 0,
                    ebx: 0,
                    stack_arg: 0,
                    ret: 42
                }
            ]
        );

        // Flag channel 16/17 with a2=127 takes class_b0 and the 80*gain path.
        let mut st = sub42ce90_state();
        st.flags_7c4d30 = 0x40;
        st.slots[16] = Sub42ce90Slot { id: 9, mode: 1 };
        let o = sub_42ce90_upgrade(&mut st, 16, 127, 127, -5, 3, 11, 5);
        assert_eq!(
            o.calls,
            vec![
                Sub42ce90Call::Stop(9),
                Sub42ce90Call::Alloc {
                    class: 400,
                    mode: 127,
                    volume: 62,
                    ebx: 3,
                    stack_arg: 0,
                    ret: 11
                }
            ]
        );

        // a2=12 rewrites the cached mode to 1 and uses class_d4.
        let mut st = sub42ce90_state();
        st.slots[6] = Sub42ce90Slot { id: 1, mode: 0 };
        let o = sub_42ce90_upgrade(&mut st, 6, 12, 64, 0, 0, 12, 5);
        assert_eq!(o.ret, 1);
        assert_eq!(st.slots[6].mode, 1);
        // channel 6 is in 4..7, class_d4 != class_a4 -> 95*100.
        assert_eq!(
            o.calls,
            vec![
                Sub42ce90Call::Stop(1),
                Sub42ce90Call::Alloc {
                    class: 500,
                    mode: 1,
                    volume: 37,
                    ebx: 0,
                    stack_arg: 0,
                    ret: 12
                }
            ]
        );
    }

    fn vp() -> Sub435280Viewport {
        // Wide guard band centred on the dump projection centre so the
        // synthetic clip-code cases below can isolate each x/y clip bit after
        // the flt_5B0950/flt_5B0954 projection.  The real pairfinal guard
        // band is exercised by sub_435280_upgrade_projection_uses_pairfinal_dump.
        Sub435280Viewport {
            min_x: 0.0,
            max_x: 5000.0,
            min_y: 0.0,
            max_y: 5000.0,
            inv_z_limit: 1000.0,
            offset_x: 1920.0,
            offset_y: 1020.0,
        }
    }

    fn flat(points: &[[f32; 3]; 4]) -> [f32; 12] {
        let mut a = [0.0f32; 12];
        for (i, p) in points.iter().enumerate() {
            a[3 * i..3 * i + 3].copy_from_slice(p);
        }
        a
    }

    const ID: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

    #[test]
    fn sub_435280_upgrade_cull_depth_and_clip_codes() {
        // Square in the x/z plane around the sensor: all four half-planes hold.
        let square = flat(&[
            [-10.0, 0.0, -10.0],
            [10.0, 0.0, -10.0],
            [10.0, 0.0, 10.0],
            [-10.0, 0.0, 10.0],
        ]);
        let o = sub_435280_upgrade(0.0, 0.0, &square, [0.0; 3], &ID, 1.0, &vp());
        assert_eq!(o.result, Sub435280Result::EarlyCull);

        // Sensor outside the square passes the early test; small points are
        // rejected by |x|*scale < z.
        let small = flat(&[
            [-0.1, 0.1, 1.0],
            [0.1, 0.1, 1.0],
            [0.1, -0.1, 1.0],
            [-0.1, -0.1, 1.0],
        ]);
        let o = sub_435280_upgrade(50.0, 0.0, &small, [0.0; 3], &ID, 1.0, &vp());
        assert_eq!(o.result, Sub435280Result::DepthCull);

        // All clip cases use z=0.1 -> 1/z=10 and the decompiled projection
        // x = flt_5B0950*(1/z)*x + 1920, y = flt_5B0954*(1/z)*y + 1020.
        // (0.1, -0.1, 0.1) -> (3366.8, 2466.8): inside the wide band -> 0.
        let r = flat(&[
            [0.1, -0.1, 0.1],
            [0.2, -0.1, 0.1],
            [0.2, -0.2, 0.1],
            [0.1, -0.2, 0.1],
        ]);
        assert_eq!(
            sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp()).result,
            Sub435280Result::Clip(0)
        );
        // x=0.3 -> 6260.5 > max_x 5000 -> code 2; without flt_5B0950 the
        // projected x would be 1923 and the result would be Clip(0).
        let r = flat(&[
            [0.3, -0.1, 0.1],
            [0.4, -0.1, 0.1],
            [0.4, -0.2, 0.1],
            [0.3, -0.2, 0.1],
        ]);
        let o = sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp());
        assert_eq!(o.result, Sub435280Result::Clip(2));

        // x=-0.3 -> -2420.5 < 0 -> code 1.
        let r = flat(&[
            [-0.3, -0.1, 0.1],
            [-0.4, -0.1, 0.1],
            [-0.4, -0.2, 0.1],
            [-0.3, -0.2, 0.1],
        ]);
        assert_eq!(
            sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp()).result,
            Sub435280Result::Clip(1)
        );
        // y=-0.3 -> 5360.5 > max_y 5000 -> code 4; without flt_5B0954 the
        // projected y would be 1023 and the result would be Clip(0).
        let r = flat(&[
            [0.1, -0.3, 0.1],
            [0.2, -0.3, 0.1],
            [0.2, -0.4, 0.1],
            [0.1, -0.4, 0.1],
        ]);
        assert_eq!(
            sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp()).result,
            Sub435280Result::Clip(4)
        );
        // y=0.1 -> -426.8 < 0 -> code 8.
        let r = flat(&[
            [0.1, 0.1, 0.1],
            [0.2, 0.1, 0.1],
            [0.2, 0.12, 0.1],
            [0.1, 0.12, 0.1],
        ]);
        assert_eq!(
            sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp()).result,
            Sub435280Result::Clip(8)
        );
        // Tiny z -> 1/z >= limit -> 16.
        let r = flat(&[
            [0.2, 0.2, 0.0001],
            [0.4, 0.4, 0.0002],
            [0.6, 0.2, 0.0003],
            [0.8, 0.4, 0.0004],
        ]);
        assert_eq!(
            sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp()).result,
            Sub435280Result::Clip(16)
        );

        // Translation and the column-major matrix order: out.x = x*m0+y*m3+z*m6.
        let one = flat(&[
            [1.0, 2.0, 4.0],
            [2.0, 2.0, 4.0],
            [2.0, 3.0, 4.0],
            [1.0, 3.0, 4.0],
        ]);
        let m = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let o = sub_435280_upgrade(100.0, 100.0, &one, [10.0, 20.0, 30.0], &m, 1.0, &vp());
        // out = [-2+10, 1+20, 4+30] = [8, 21, 34]
        assert_eq!(o.points[0], [8.0, 21.0, 34.0]);
    }

    #[test]
    fn sub_435280_upgrade_projection_uses_pairfinal_dump() {
        use crate::retail_dump_align592_a::{
            R592_PAIRFINAL_VIEW_MATRIX, R592_PAIRFINAL_VIEW_TRANSLATION, R592_PROJ_H, R592_PROJ_V,
        };
        // pairfinal scalar projection.h / projection.v, flt_5B0950/flt_5B0954.
        assert_eq!(SUB435280_PROJ_H.to_bits(), 0x44B4_DA6E);
        assert_eq!(SUB435280_PROJ_V.to_bits(), 0xC4B4_DA6E);
        assert_eq!(SUB435280_PROJ_H.to_bits(), R592_PROJ_H.to_bits());
        assert_eq!(SUB435280_PROJ_V.to_bits(), R592_PROJ_V.to_bits());

        // The real pairfinal guard band and projection centre
        // (0x680F78..0x680F9C, 0x680F94).
        let vp = Sub435280Viewport {
            min_x: 0.0,
            max_x: 3840.0,
            min_y: 120.0,
            max_y: 2040.0,
            inv_z_limit: 1.0,
            offset_x: 1920.0,
            offset_y: 1020.0,
        };
        // z=1.2 -> 1/z=0.8333; the four corners are inside the x band
        // (3427..3728) but project to y=2587..2828 > 2040 -> code 4.
        // With the old flt=1.0 assumption they would be (1921..1922,
        // 1021..1022) -> Clip(0).
        let r = flat(&[
            [1.25, -1.3, 1.2],
            [1.5, -1.3, 1.2],
            [1.5, -1.5, 1.2],
            [1.25, -1.5, 1.2],
        ]);
        let o = sub_435280_upgrade(0.0, 0.0, &r, [0.0; 3], &ID, 1.0, &vp);
        assert_eq!(o.result, Sub435280Result::Clip(4));

        // Sanity: the same function still reproduces the pairfinal view0
        // block-133 early half-plane accept (the tick 559 gate capture has
        // block 133 in the PASS list; new module test
        // r592_sub_435280_gate_paths_are_dump_derived pins the variant).
        let bbox = [
            -32.252288818359375,
            6.0,
            174.83041381835938,
            -157.12921142578125,
            6.0,
            1.7822723388671875,
            -102.3028564453125,
            6.0,
            -37.7821044921875,
            22.57403564453125,
            6.0,
            135.26602172851562,
        ];
        let o = sub_435280_upgrade(
            -79.74755096435547, // pairfinal view position x
            64.19690704345703,  // pairfinal view position z
            &bbox,
            R592_PAIRFINAL_VIEW_TRANSLATION,
            &R592_PAIRFINAL_VIEW_MATRIX,
            1.0,
            &vp,
        );
        assert_eq!(o.result, Sub435280Result::EarlyCull);
    }
}
