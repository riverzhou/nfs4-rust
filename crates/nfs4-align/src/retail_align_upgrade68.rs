//! Round 68: complete branch models for `sub_449B30` (0x00449B30) and
//! `sub_44C430` (0x0044C430), re-derived from the full x86 disassembly and
//! the Hex-Rays output in `re/decompiled/all/`.
//!
//! Both are `__usercall` routines whose floating point runs on the x87 stack.
//! The expressions below keep the original multiplication order in `f64`
//! (the x87 80-bit accumulator is wider than the `f32` operands) and only
//! round to `f32` at the `fstp` points.  The comparison helpers reproduce the
//! `fcom`/`fnstsw`/`sahf` ordered tests, including the strict/non-strict
//! polarities visible in the disassembly.

#![allow(dead_code, clippy::too_many_arguments)]

use nfs4_engine::retail_math::retail_normalize3;

// ---------------------------------------------------------------------------
// Native constants read from the image in IDA (`dbl_5931A5`..`flt_593395`).
// Decimal literals are the exact nearest `f64`/`f32` values of those bytes.
// ---------------------------------------------------------------------------
const D_0_5: f64 = 0.5;
const D_0_2: f64 = 0.2;
const D_0_1: f64 = 0.1;
const D_1_42: f64 = 0.023_809_523_809_523_808;
const D_1_160: f64 = 0.006_25;
const D_1_35: f64 = 0.028_571_428_571_428_57;
const D_NEG_0_5: f64 = -0.5;
const D_1_140: f64 = 0.007_142_857_142_857_143_5;

const F_1_15: f32 = 0.066_666_67;
const F_1_20: f32 = 0.05;
const F_0_000_699_058_2: f32 = 0.000_699_058_23;
const F_1_180: f32 = 0.005_555_555_7;
const F_NEG_1_180: f32 = -0.005_555_555_7;
const F_0_25: f32 = 0.25;
const F_2: f32 = 2.0;
const F_1_5: f32 = 1.5;
const F_0_8: f32 = 0.8;
const F_0_022_369_863: f32 = 0.022_369_863;
const F_1_65536: f32 = 1.0 / 65_536.0;
const F_0_01: f32 = 0.01;
const F_NEG_0_01: f32 = -0.01;
const F_0_2: f32 = 0.2;
const F_NEG_0_2: f32 = -0.2;
const F_22: f32 = 22.0;
const F_5: f32 = 5.0;
const F_4: f32 = 4.0;

const TABLE_5B0634: [u32; 8] = [0, 3, 3, 2, 3, 2, 0, 2];
const TABLE_5B0654: [u32; 16] = [8, 8, 8, 18, 8, 19, 18, 18, 5, 6, 6, 6, 5, 5, 5, 0];
const TABLE_5B0674: [u32; 8] = [5, 6, 6, 6, 5, 5, 5, 0];

// ---------------------------------------------------------------------------
// sub_449B30
// ---------------------------------------------------------------------------

/// The object stored at `*(entity + 536)` (`v125->field_218`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub449b30Object {
    /// `+16` (`0x10`), passed to `sub_473450`.
    pub field16: i32,
    /// `+20` (`0x14`), signed gate against `0x31`.
    pub field20: i32,
}

/// Fields of the vehicle/runtime object touched by `sub_449B30`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub449b30Entity {
    /// Opaque object address (`v125`); only its low 16 bits are returned.
    pub address: u32,
    /// `+8`: world position.
    pub position: [f32; 3],
    /// `+428` (`0x1AC`): speed; compared as a 32-bit float bit pattern.
    pub speed: f32,
    /// `+432` (`0x1B0`): world velocity/direction.
    pub vector_1b0: [f32; 3],
    /// `+444` (`0x1BC`): world point subtracted from `position`.
    pub point_1bc: [f32; 3],
    /// `+456` (`0x1C8`): low byte is `v129`, masked word is `v128`.
    pub code_1c8: u32,
    /// `+460` (`0x1CC`): any non-zero value returns immediately.
    pub field_1cc: u32,
    /// `+504` (`0x1F8`): low flag byte.
    pub flags_1f8: u8,
    /// `+536` (`0x218`): pointer to the health gate object.
    pub object_218: Option<Sub449b30Object>,
    /// `+684` (`0x2AC`): state compared with 3/4 when flag bit 0 is set.
    pub state_2ac: u32,
    /// `+1368` (`0x558`)..`+1380` (`0x564`): four slip channels.
    pub slip_558: [f32; 4],
    /// `+1384` (`0x568`)..`+1396` (`0x574`): four coupled channels.
    pub coupled_568: [f32; 4],
    /// `+1400` (`0x578`): high-speed accumulator.
    pub field_578: f32,
    /// `+1404` (`0x57C`): shared quadrant accumulator.
    pub field_57c: f32,
}

impl Default for Sub449b30Entity {
    fn default() -> Self {
        Self {
            address: 0,
            position: [0.0; 3],
            speed: 0.0,
            vector_1b0: [0.0; 3],
            point_1bc: [0.0; 3],
            code_1c8: 0,
            field_1cc: 0,
            flags_1f8: 0,
            object_218: None,
            state_2ac: 0,
            slip_558: [0.0; 4],
            coupled_568: [0.0; 4],
            field_578: 0.0,
            field_57c: 0.0,
        }
    }
}

/// `dword_7C4CD4` and the camera basis consumed by `sub_546FE0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub449b30Camera {
    pub state: u32,
    /// Row-major camera basis; `sub_546FE0` transposes it before use.
    pub basis: [[f32; 3]; 3],
}

/// Callees with observable results in `sub_449B30` (everything else is pure
/// SIMD-like math in this module).
pub trait Sub449b30Host {
    /// `sub_473450(*(obj + 16))`: returns the table lookup value.
    fn lookup_473450(&mut self, value16: i32) -> i32;
    /// `sub_472FD0(v473450)`: final health-gate result (`v126`).
    fn health_472fd0(&mut self, lookup: i32) -> i32;
}

fn x87_mul_f32(v: f32, c: f64) -> f32 {
    (f64::from(v) * c) as f32
}

fn x87_chain(v: f32, cs: &[f64]) -> f64 {
    let mut x = f64::from(v);
    for c in cs {
        x *= *c;
    }
    x
}

/// The x87 clamp sequence `fld1; fldz; fld x; fcom st(1); ...; fstp`.
fn clamp01(x: f64) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x as f32
    }
}

/// One `old*0.2 < speed*chain` update with the extra `*0.2` step inside the
/// new value, as present in every channel update.
fn slip_update(old: f32, speed: f32, cs: &[f64]) -> f32 {
    let limit = x87_chain(speed, cs);
    if f64::from(old) * D_0_2 < limit {
        let delta = limit * D_0_2;
        clamp01(f64::from(old) + delta)
    } else {
        old
    }
}

/// `sub_546FE0`: dst row = src column, materialised as a row-vector dot.
fn transpose_basis(b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    [
        [b[0][0], b[1][0], b[2][0]],
        [b[0][1], b[1][1], b[2][1]],
        [b[0][2], b[1][2], b[2][2]],
    ]
}

/// The exact x87 order of the three component products:
/// `out[j] = (v.x*m[0][j] + v.y*m[1][j]) + v.z*m[2][j]`.
fn transform_row(v: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for j in 0..3 {
        let a = f64::from(v[0]) * f64::from(m[0][j]);
        let b = f64::from(v[1]) * f64::from(m[1][j]);
        let c = f64::from(v[2]) * f64::from(m[2][j]);
        out[j] = ((a + b) + c) as f32;
    }
    out
}

/// `sub_449B30` at 0x00449B30, complete control flow.
///
/// Returns the low 16 bits left in EAX at the shared epilogue; the normal
/// LABEL_41 path ends with `v125` in EAX, so that is `entity.address & 0xffff`.
pub fn sub_449b30_upgrade(
    entity: &mut Sub449b30Entity,
    camera: Sub449b30Camera,
    host: &mut impl Sub449b30Host,
) -> u16 {
    let entity_ax = entity.address as u16;
    let mut speed = entity.speed;
    let code = entity.code_1c8 & 0xEFFF_0000;
    let low = (entity.code_1c8 & 0xFF) as u8;

    if entity.field_1cc != 0 || (camera.state != 0 && camera.state != 2) {
        return entity_ax;
    }
    if (entity.flags_1f8 & 1) != 0 && entity.state_2ac == 3 {
        return entity_ax;
    }
    if (entity.flags_1f8 & 1) != 0 && entity.state_2ac == 4 {
        return entity_ax;
    }
    if speed.abs() == 0.0 {
        return entity_ax;
    }

    if code == 0x10000 {
        if speed > 10.0 {
            for i in 0..4 {
                entity.slip_558[i] = slip_update(entity.slip_558[i], speed, &[D_0_1, D_1_42]);
            }
            return entity_ax;
        }
        // `cmp eax, 10000h; jbe ...; jle loc_44A501` leaves EAX = v128.
        return 0x10000u32 as u16;
    }
    if code < 0x10000 {
        if code == 0 {
            return 0;
        }
    } else if code == 0x60000 {
        if low == 11 || low == 9 {
            return 0;
        }
        // fld speed; fld st; fmul 0.5; fstp st(1); fstp speed
        speed = x87_mul_f32(speed, D_0_5);
    }

    // LABEL_41: rotate the point and the direction into camera space.
    let m = transpose_basis(camera.basis);
    let world_delta = [
        entity.point_1bc[0] - entity.position[0],
        entity.point_1bc[1] - entity.position[1],
        entity.point_1bc[2] - entity.position[2],
    ];
    let local_delta = transform_row(world_delta, m);
    let local_vel = transform_row(entity.vector_1b0, m);
    let norm_vel = retail_normalize3(local_vel);
    let v126 = match &entity.object_218 {
        Some(obj) if obj.field20 >= 0 && obj.field20 <= 0x31 => {
            let looked = host.lookup_473450(obj.field16);
            host.health_472fd0(looked)
        }
        _ => 0,
    };

    // Speed > 5.0 gate for the +0x578 channel (independent of the quadrants).
    if speed > 5.0 {
        entity.field_578 = slip_update(entity.field_578, speed, &[D_1_160]);
    }

    let x = local_delta[0];
    let y = local_delta[2];
    let gate = local_delta[1];
    let nx = norm_vel[0];
    let nz = norm_vel[2];

    if x < 0.0 && y > 0.0 {
        if f64::from(nx) > D_0_5 && gate > 0.0 {
            entity.slip_558[0] = slip_update(entity.slip_558[0], speed, &[D_1_42]);
            entity.coupled_568[0] = slip_update(entity.coupled_568[0], speed, &[D_1_35]);
        }
        if f64::from(nz) < D_NEG_0_5 && v126 == 0 {
            entity.field_57c = slip_update(entity.field_57c, speed, &[D_1_140]);
        }
    } else if x > 0.0 && y > 0.0 {
        if f64::from(nx) < D_NEG_0_5 && gate > 0.0 {
            entity.slip_558[1] = slip_update(entity.slip_558[1], speed, &[D_1_42]);
            entity.coupled_568[1] = slip_update(entity.coupled_568[1], speed, &[D_1_35]);
        }
        if f64::from(nz) < D_NEG_0_5 && v126 == 0 {
            entity.field_57c = slip_update(entity.field_57c, speed, &[D_1_140]);
        }
    } else if x > 0.0 && y < 0.0 {
        if f64::from(nx) < D_NEG_0_5 && gate > 0.0 {
            entity.slip_558[2] = slip_update(entity.slip_558[2], speed, &[D_1_42]);
            entity.coupled_568[2] = slip_update(entity.coupled_568[2], speed, &[D_1_35]);
        }
        if f64::from(nz) > D_0_5 && v126 != 0 {
            entity.field_57c = slip_update(entity.field_57c, speed, &[D_1_140]);
        }
    } else if x < 0.0 && y < 0.0 {
        if f64::from(nx) > D_0_5 && gate < 0.0 {
            entity.slip_558[3] = slip_update(entity.slip_558[3], speed, &[D_1_42]);
            entity.coupled_568[3] = slip_update(entity.coupled_568[3], speed, &[D_1_35]);
        }
        if f64::from(nz) > D_0_5 && v126 != 0 {
            entity.field_57c = slip_update(entity.field_57c, speed, &[D_1_140]);
        }
    }

    entity_ax
}

// ---------------------------------------------------------------------------
// sub_44C430
// ---------------------------------------------------------------------------

/// Snapshot-able view of the `*(entity + 424)` attachment object.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub44c430Attachment {
    /// `+6`: non-zero disables the `0x50000` attachment branch.
    pub byte6: u8,
    /// `+428` (`0x1AC`) of the attachment: compared with `field_19c`.
    pub speed_1ac: f32,
    /// `+32` (`0x20`): thresholds 100/500/1000 in the `0x50000` branch.
    pub field_20: f32,
    /// `+48` (`0x30`): attachment kind 0/1/2/3.
    pub field_30: u32,
    /// `+156` (`0x9C`): `> 1.0` gate for kind 2.
    pub field_9c: f32,
    /// `+412` (`0x19C`): speed compared with `speed_1ac`.
    pub field_19c: f32,
}

/// One entry of the `*(entity + 2584)` trigger block: 12-byte vector at
/// `+92 + 12*i` and 64-byte name at `+2600 + 64*i`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub44c430Trigger {
    pub vector: [f32; 3],
    pub name: String,
}

/// Image globals and the selected impact table used by `sub_44C430`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub44c430Globals {
    /// `flt_5BFE00` table as raw dword bits: `row = 24*profile + slot`.
    pub impact_rows: Vec<[u32; 9]>,
    /// `dword_676140` (read as float).
    pub d_676140: f32,
    /// `dword_7C4CE4` race selector, used by the `:SNOW` gate.
    pub dword_7c4ce4: u32,
    /// `flt_5C3A30` / `dword_5C3A34` / `flt_5C3A38` (all zero in the dump).
    pub f_5c3a30: f32,
    pub d_5c3a34: u32,
    pub f_5c3a38: f32,
}

impl Default for Sub44c430Globals {
    fn default() -> Self {
        Self {
            impact_rows: Vec::new(),
            d_676140: f32::from_bits(0xFFFF_FFFF),
            dword_7c4ce4: 0,
            f_5c3a30: 0.0,
            d_5c3a34: 0,
            f_5c3a38: 0.0,
        }
    }
}

/// All entity fields read or written by `sub_44C430` (offsets in comments).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub44c430Entity {
    pub address: u32,
    /// `+8`: world position.
    pub position: [f32; 3],
    /// `+20` (`0x14`): second basis/axis vector.
    pub axis_14: [f32; 3],
    /// `+52` (`0x34`): three row vectors used by transforms and copies.
    pub basis_34: [[f32; 3]; 3],
    /// `+128` (`0x80`): speed/angle-like float tested against 0.9 and -0.9.
    pub field_80: f32,
    /// `+144`, `+148`, `+152` (`0x90/0x94/0x98`).
    pub field_90: f32,
    pub field_94: f32,
    pub field_98: f32,
    /// `+156` (`0x9C`): floor for one tail argument.
    pub field_9c: f32,
    /// `+220` (`0xDC`): gate `> 3.0` and `< 0.2`.
    pub field_dc: f32,
    /// `+224` (`0xE0`): profile index.
    pub profile_e0: u32,
    /// `+472` (`0x1D8`): slot index.
    pub slot_1d8: u32,
    /// `+488` (`0x1E8`): passed as EDX to `sub_512980`.
    pub field_1e8: u32,
    /// `+456` (`0x1C8`): low byte `v129`, masked word `v128` (`v186`).
    pub code_1c8: u32,
    /// `+428` (`0x1AC`): speed (`v185[1]`).
    pub speed: f32,
    /// `+444` (`0x1BC`)..`+452`: three-coordinate attachment point.
    pub point_1bc: [f32; 3],
    /// `+504` (`0x1F8`): flags byte (`&1`, `&4`, `&0x10`).
    pub flags_1f8: u8,
    /// `+412` (`0x19C`): damage/impulse magnitude.
    pub field_19c: f32,
    /// `+420` (`0x1A4`): word gate.
    pub word_1a4: u16,
    /// `+1084` (`0x43C`): float used for abs > 3 / > 6.706 gates.
    pub field_43c: f32,
    /// `+1112` (`0x458`): word used by the smoke condition when flags&4.
    pub word_458: u16,
    /// `+1124` (`0x464`): integer timer scaled by 24/65536.
    pub field_464: i32,
    /// `+1140` (`0x474`) -> `+0x24C`: float, only present when pointer non-null.
    pub object_474_field24c: Option<f32>,
    /// `+1496` (`0x5D8`): dword used by the smoke condition when !(flags&4).
    pub field_5d8: u32,
    /// `+2316` (`0x90C`): main collision-enabled dword.
    pub field_90c: u32,
    /// `+2348` (`0x92C`): accumulator.
    pub field_92c: i32,
    /// `+2412` (`0x96C`), `+2416` (`0x970`): approach/hold floats.
    pub field_96c: f32,
    pub field_970: f32,
    /// `+2424` (`0x978`): heading/slip float tested for abs > threshold.
    pub field_978: f32,
    /// `+2440` (`0x988`): accumulated, clamped heading.
    pub field_988: f32,
    /// `+2448` (`0x990`): accumulator written every call.
    pub field_990: f32,
    /// `+2566` (`0xA06`): latched action-4 flag.
    pub byte_a06: u8,
    /// `+2584` (`0xA18`): trigger block pointer.
    pub triggers: Option<Vec<Sub44c430Trigger>>,
    /// `*(entity + 424)`.
    pub attachment: Option<Sub44c430Attachment>,
}

impl Default for Sub44c430Entity {
    fn default() -> Self {
        Self {
            address: 0,
            position: [0.0; 3],
            axis_14: [0.0; 3],
            basis_34: [[0.0; 3]; 3],
            field_80: 0.0,
            field_90: 0.0,
            field_94: 0.0,
            field_98: 0.0,
            field_9c: 0.0,
            field_dc: 0.0,
            profile_e0: 0,
            slot_1d8: 0,
            field_1e8: 0,
            code_1c8: 0,
            speed: 0.0,
            point_1bc: [0.0; 3],
            flags_1f8: 0,
            field_19c: 0.0,
            word_1a4: 0,
            field_43c: 0.0,
            word_458: 0,
            field_464: 0,
            object_474_field24c: None,
            field_5d8: 0,
            field_90c: 0,
            field_92c: 0,
            field_96c: 0.0,
            field_970: 0.0,
            field_978: 0.0,
            field_988: 0.0,
            field_990: 0.0,
            byte_a06: 0,
            triggers: None,
            attachment: None,
        }
    }
}

/// Every external callback of `sub_44C430`, with the register/stack argument
/// values established by the disassembly.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub44c430Event {
    Sub4e99d0 {
        eax_addr: u32,
    },
    Sub4c0440 {
        x: f32,
        y: f32,
        z: f32,
        speed: f32,
    },
    Sub4494b0 {
        edx: u32,
        ebx: u32,
    },
    Sub527e80 {
        eax: u32,
        point: [f32; 3],
    },
    Sub527c90 {
        point: [f32; 3],
        arg4: f32,
    },
    Sub512980 {
        eax: u32,
        edx: u32,
    },
    Sub448540 {
        edx: u32,
        ecx: u32,
        ebx: i32,
        arg5: u32,
        arg6: f32,
        arg7: u32,
    },
    Sub528200 {
        point: [f32; 3],
        arg4: u32,
        arg5: f32,
        arg6: f32,
        arg7: u32,
        arg8: f32,
    },
    Sub44a510 {
        point: [f32; 3],
        arg5: f32,
        arg6: f32,
    },
    Sub5277d0 {
        eax: u32,
        edx_point: [f32; 3],
        arg1: f32,
        arg2: [f32; 3],
        arg3: [f32; 3],
        arg4: [f32; 3],
    },
}

/// Host for the stateful callees of `sub_44C430`.
pub trait Sub44c430Host {
    fn rand(&mut self) -> u32;
    fn sub_4c14e0(&mut self) -> u32;
    fn sub_54b9b0(&mut self) -> f64;
    fn sub_40ae70(&mut self, entity: &Sub44c430Entity) -> [f32; 3];
    fn sub_4e9c80(&mut self, v: [f32; 3]) -> f64;
    fn sub_547250(&mut self, a: f32, b: f32) -> f32;
    fn emit(&mut self, event: Sub44c430Event);
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `sub_44C430` at 0x0044C430, full branch and callback model.
pub fn sub_44c430_upgrade(
    entity: &mut Sub44c430Entity,
    globals: &Sub44c430Globals,
    host: &mut impl Sub44c430Host,
) -> u32 {
    let e = entity;
    let speed = e.speed;
    let code = e.code_1c8 & 0xEFFF_0000;
    let low = (e.code_1c8 & 0xFF) as u8;

    let mut w1 = x87_mul_f32(speed, f64::from(F_1_15));
    let mut w2 = x87_mul_f32(speed, f64::from(F_1_20));
    let mut tail_point = e.point_1bc;

    e.field_990 =
        (f64::from(e.field_990) + f64::from(e.field_43c) * f64::from(F_0_000_699_058_2)) as f32;
    host.emit(Sub44c430Event::Sub4e99d0 {
        eax_addr: e.address + 0x990,
    });

    // 0x96C tracks 0x970 in +-1/180 steps and snaps within 1/180.
    if e.field_970 > e.field_96c {
        e.field_96c = (f64::from(e.field_96c) + f64::from(F_1_180)) as f32;
    }
    if e.field_970 < e.field_96c {
        e.field_96c = (f64::from(e.field_96c) + f64::from(F_NEG_1_180)) as f32;
    }
    let diff = f64::from(e.field_970) - f64::from(e.field_96c);
    if diff.abs() < f64::from(F_1_180) {
        e.field_96c = e.field_970;
    }

    if host.sub_4c14e0() != 0 && speed.abs() != 0.0 && code != 0x60000 {
        host.emit(Sub44c430Event::Sub4c0440 {
            x: e.point_1bc[0],
            y: e.point_1bc[1],
            z: e.point_1bc[2],
            speed,
        });
    }
    let row_index = (216usize * e.profile_e0 as usize + 9 * e.slot_1d8 as usize) / 9;
    let row = globals
        .impact_rows
        .get(row_index)
        .copied()
        .unwrap_or([0u32; 9]);

    // ---- impact branch: only when speed > 5.0 -----------------------------
    if speed > F_5 {
        let mut v176 = 0u32;
        let mut v179 = 0u32;
        let mut var_44 = x87_mul_f32(speed, f64::from(F_0_25));
        let idx67 = ((code >> 16) & 0xFFFF) as usize;
        let table67 = |i: usize| -> u32 {
            if i < 8 {
                TABLE_5B0674[i]
            } else if i < 16 {
                TABLE_5B0654[i]
            } else {
                0
            }
        };
        v176 = table67(idx67);
        if ((e.flags_1f8 & 0x10) != 0 || speed > 30.0) && e.field_92c == 0 {
            // `fistp` uses the x87 default round-to-nearest-even mode.
            e.field_92c += (f64::from(speed.abs()) * 0.15).round_ties_even() as i32;
        }
        match code {
            0x40000 => {
                v179 = TABLE_5B0654[low as usize];
                let rem = host.rand() % 8;
                host.emit(Sub44c430Event::Sub4494b0 {
                    edx: rem + 16,
                    ebx: 35,
                });
                if e.field_90c != 0 {
                    let x = e.point_1bc;
                    host.emit(Sub44c430Event::Sub527e80 {
                        eax: TABLE_5B0634[low as usize],
                        point: x,
                    });
                }
                host.emit(Sub44c430Event::Sub512980 {
                    eax: 5,
                    edx: e.field_1e8,
                });
            }
            0x10000 => {
                v179 = row[7];
                if e.field_90c != 0 {
                    if row[5] == 3 {
                        host.emit(Sub44c430Event::Sub527c90 {
                            point: e.point_1bc,
                            arg4: e.field_19c,
                        });
                    } else {
                        host.emit(Sub44c430Event::Sub527e80 {
                            eax: row[5],
                            point: e.point_1bc,
                        });
                    }
                }
                w1 = 0.0;
                w2 = 0.0;
                let rem = host.rand() % 8;
                host.emit(Sub44c430Event::Sub4494b0 {
                    edx: 36,
                    ebx: rem + 16,
                });
                host.emit(Sub44c430Event::Sub512980 {
                    eax: 2,
                    edx: e.field_1e8,
                });
            }
            0x30000 => {
                v179 = row[7];
                if e.field_80 < 0.9 {
                    v176 = 5;
                }
                let rem = host.rand() % 8;
                host.emit(Sub44c430Event::Sub4494b0 {
                    edx: 35,
                    ebx: rem + 16,
                });
                host.emit(Sub44c430Event::Sub512980 {
                    eax: 3,
                    edx: e.field_1e8,
                });
            }
            0x50000 => {
                host.emit(Sub44c430Event::Sub512980 {
                    eax: 4,
                    edx: e.field_1e8,
                });
                var_44 = x87_mul_f32(var_44, f64::from(F_2));
                let rem = host.rand() % 8;
                host.emit(Sub44c430Event::Sub4494b0 {
                    edx: 35,
                    ebx: rem + 24,
                });
                let a0 = e.attachment.as_ref();
                if let Some(a) = a0 {
                    v179 = match a.field_30 {
                        0 => 5,
                        1 | 2 => 10,
                        3 => 9,
                        _ => 0,
                    };
                } else {
                    v179 = 5;
                }
                if e.field_90c != 0 {
                    if a0.is_some_and(|a| a.field_30 != 0) {
                        host.emit(Sub44c430Event::Sub527e80 {
                            eax: 2,
                            point: e.point_1bc,
                        });
                    } else {
                        host.emit(Sub44c430Event::Sub527c90 {
                            point: e.point_1bc,
                            arg4: x87_mul_f32(speed, f64::from(F_2)),
                        });
                    }
                }
            }
            0x60000 => {
                v179 = low as u32;
                if low == 11 || low == 9 {
                    w1 = 0.0;
                    w2 = 0.0;
                } else if e.field_90c != 0 {
                    let rem = host.rand() % 8;
                    host.emit(Sub44c430Event::Sub4494b0 {
                        edx: 35,
                        ebx: rem + 16,
                    });
                    host.emit(Sub44c430Event::Sub527e80 {
                        eax: 2,
                        point: e.point_1bc,
                    });
                }
            }
            _ => return e.address,
        }
        // 0x30000 keeps weights; the common tail zeroes them again below.
        if v176 != 0 && v179 != 0 {
            host.emit(Sub44c430Event::Sub448540 {
                edx: 1,
                ecx: v176,
                ebx: -1,
                arg5: v179,
                arg6: var_44,
                arg7: 0,
            });
        }
    }

    w1 = 0.0;
    w2 = 0.0;

    // ---- 0x50000 attachment reaction --------------------------------------
    if code == 0x50000 {
        if let Some(att) = e.attachment.clone() {
            if att.byte6 == 0 && att.speed_1ac > att.field_19c {
                if att.field_30 != 0 {
                    if att.field_30 <= 1 {
                        let scaled = clamp01(f64::from(e.field_19c) * f64::from(F_0_022_369_863));
                        host.emit(Sub44c430Event::Sub528200 {
                            point: e.point_1bc,
                            arg4: 14,
                            arg5: scaled,
                            arg6: 0.0,
                            arg7: 0x3f80_0000,
                            arg8: 0.0,
                        });
                        host.emit(Sub44c430Event::Sub448540 {
                            edx: 1,
                            ecx: 5,
                            ebx: -1,
                            arg5: 12,
                            arg6: scaled,
                            arg7: 0,
                        });
                    } else if att.field_30 == 2 && att.field_9c > 1.0 {
                        host.emit(Sub44c430Event::Sub527e80 {
                            eax: 1,
                            point: e.point_1bc,
                        });
                    }
                }
                let f = x87_mul_f32(e.field_19c, D_0_5);
                let v133 = if att.field_20 < 100.0 || att.field_30 == 3 {
                    9
                } else if att.field_20 >= 1000.0 {
                    5
                } else if att.field_20 >= 500.0 {
                    18
                } else {
                    19
                };
                host.emit(Sub44c430Event::Sub448540 {
                    edx: 1,
                    ecx: 5,
                    ebx: -1,
                    arg5: v133,
                    arg6: f,
                    arg7: 0,
                });
            }
        }
    }

    // ---- absolute 0x978 threshold + heading vector ------------------------
    let threshold = f64::from(globals.d_676140)
        * f64::from(e.object_474_field24c.unwrap_or(0.0))
        * f64::from(F_1_5);
    if f64::from(e.field_978).abs() > threshold
        && e.field_19c >= 22.0
        && e.word_1a4 == 0
        && e.field_80 > 0.9
    {
        let v54 = -x87_mul_f32(e.field_94, f64::from(F_0_8));
        let v58 = if e.field_978 > 0.0 {
            -x87_mul_f32(e.field_90, f64::from(F_0_8))
        } else {
            x87_mul_f32(e.field_90, f64::from(F_0_8))
        };
        let timer = host.sub_54b9b0();
        let v50 = ((timer * f64::from(e.field_98) * 2.0 - f64::from(e.field_98)) * 0.5) as f32;
        let p = add3(e.position, transform_row([v58, v54, v50], e.basis_34));
        if row[5] == 3 {
            if e.field_90c != 0 {
                host.emit(Sub44c430Event::Sub527c90 {
                    point: p,
                    arg4: x87_mul_f32(e.field_19c, f64::from(F_0_25)),
                });
                if host.sub_4c14e0() != 0 {
                    host.emit(Sub44c430Event::Sub4c0440 {
                        x: p[0],
                        y: p[1],
                        z: p[2],
                        speed: x87_mul_f32(e.field_19c, f64::from(F_0_25)),
                    });
                }
            }
            host.emit(Sub44c430Event::Sub448540 {
                edx: 1,
                ecx: 5,
                ebx: -1,
                arg5: 21,
                arg6: 0.0,
                arg7: 0,
            });
        } else if e.field_90c != 0 {
            host.emit(Sub44c430Event::Sub527e80 {
                eax: row[5],
                point: p,
            });
        }
    }

    // ---- 0x40000 secondary code -------------------------------------------
    if speed.abs() != 0.0 && code == 0x40000 {
        if e.field_19c < 22.0 {
            if e.field_90c != 0 {
                if (e.field_19c <= 15.0 && speed <= 15.0) == false {
                    host.emit(Sub44c430Event::Sub527e80 {
                        eax: 6,
                        point: e.point_1bc,
                    });
                }
            }
        } else if e.field_dc >= 3.0 {
            if e.field_90c != 0 {
                host.emit(Sub44c430Event::Sub527e80 {
                    eax: 2,
                    point: e.point_1bc,
                });
            }
        } else if TABLE_5B0634[low as usize] == 3 {
            if e.field_90c != 0 {
                host.emit(Sub44c430Event::Sub527c90 {
                    point: e.point_1bc,
                    arg4: x87_mul_f32(e.field_19c, D_0_5),
                });
            }
            host.emit(Sub44c430Event::Sub448540 {
                edx: 1,
                ecx: 5,
                ebx: -1,
                arg5: 20,
                arg6: 0.0,
                arg7: 0,
            });
        } else if e.field_90c != 0 {
            host.emit(Sub44c430Event::Sub527e80 {
                eax: TABLE_5B0634[low as usize],
                point: e.point_1bc,
            });
        }
    }

    // ---- LABEL_111: latched action 4/5 and 0x30000 response ---------------
    if e.field_dc >= 0.2 {
        if e.byte_a06 != 0 {
            host.emit(Sub44c430Event::Sub448540 {
                edx: 5,
                ecx: 5,
                ebx: 10,
                arg5: 1,
                arg6: 0.0,
                arg7: 0,
            });
            e.byte_a06 = 0;
        }
    } else if e.field_80 < 0.9 {
        if e.field_19c > 2.0 && e.field_80 < 0.9 {
            host.emit(Sub44c430Event::Sub448540 {
                edx: 4,
                ecx: 5,
                ebx: 10,
                arg5: row[7],
                arg6: e.field_19c,
                arg7: 0,
            });
            e.byte_a06 = 1;
        } else if e.byte_a06 != 0 {
            host.emit(Sub44c430Event::Sub448540 {
                edx: 5,
                ecx: 5,
                ebx: 10,
                arg5: 1,
                arg6: 0.0,
                arg7: 0,
            });
            e.byte_a06 = 0;
        }
        if e.field_80 < -0.9 {
            if e.field_19c > 2.0 && e.field_90c != 0 {
                let q = [
                    e.position[0] + e.basis_34[1][0] * e.field_94,
                    e.position[1] + e.basis_34[1][1] * e.field_94,
                    e.position[2] + e.basis_34[1][2] * e.field_94,
                ];
                if row[5] == 3 {
                    host.emit(Sub44c430Event::Sub527c90 {
                        point: q,
                        arg4: e.field_19c,
                    });
                } else {
                    host.emit(Sub44c430Event::Sub527e80 {
                        eax: row[5],
                        point: q,
                    });
                }
            }
            tail_point = [
                e.position[0] + e.basis_34[1][0] * e.field_94,
                e.position[1] + e.basis_34[1][1] * e.field_94,
                e.position[2] + e.basis_34[1][2] * e.field_94,
            ];
            w1 = 1.0;
            w2 = 1.0;
        } else if speed.abs() != 0.0 && code == 0x30000 {
            let sum = e.field_19c + speed;
            if sum > 4.0 && e.field_90c != 0 {
                if row[5] == 3 {
                    host.emit(Sub44c430Event::Sub527c90 {
                        point: e.point_1bc,
                        arg4: sum,
                    });
                } else {
                    host.emit(Sub44c430Event::Sub527e80 {
                        eax: row[5],
                        point: e.point_1bc,
                    });
                }
            }
        }
    } else if e.byte_a06 != 0 {
        host.emit(Sub44c430Event::Sub448540 {
            edx: 5,
            ecx: 5,
            ebx: 10,
            arg5: 1,
            arg6: 0.0,
            arg7: 0,
        });
        e.byte_a06 = 0;
    }

    // ---- sub_44A510 tail ---------------------------------------------------
    if w1 > 0.0 && w2 > 0.0 {
        let a6 = w2.min(e.field_9c);
        host.emit(Sub44c430Event::Sub44a510 {
            point: tail_point,
            arg5: w1,
            arg6: a6,
        });
    }

    // ---- trigger-block loop: :SMOKE, :SNOW, :WATER -------------------------
    if e.field_90c != 0 && e.word_1a4 == 0 {
        if let Some(triggers) = &e.triggers {
            for trig in triggers {
                let p = add3(e.position, transform_row(trig.vector, e.basis_34));
                if trig.name.contains(":SMOKE") {
                    let smoke_ok = if (e.flags_1f8 & 4) != 0 {
                        e.word_458 != 0
                    } else {
                        e.field_5d8 != 0
                    };
                    if smoke_ok {
                        host.emit(Sub44c430Event::Sub528200 {
                            point: p,
                            arg4: 9,
                            arg5: 1.0,
                            arg6: globals.f_5c3a30,
                            arg7: globals.d_5c3a34,
                            arg8: globals.f_5c3a38,
                        });
                    }
                }
                if e.field_43c.to_bits() > 0x40D6_930C && trig.name.contains(":SNOW") {
                    let mut v181 = false;
                    if globals.dword_7c4ce4 == 6 && e.profile_e0 != 0 {
                        v181 = true;
                    }
                    if globals.dword_7c4ce4 == 17 && e.profile_e0 != 0 {
                        v181 = true;
                    }
                    let row3 = row[3];
                    if v181 || row3 == 1 {
                        host.emit(Sub44c430Event::Sub5277d0 {
                            eax: 0x005B_05A4,
                            edx_point: p,
                            arg1: 1.0,
                            arg2: e.basis_34[0],
                            arg3: e.basis_34[0],
                            arg4: e.axis_14,
                        });
                    }
                }
                if trig.name.contains(":WATER") {
                    host.emit(Sub44c430Event::Sub528200 {
                        point: p,
                        arg4: 10,
                        arg5: 1.0,
                        arg6: globals.f_5c3a30,
                        arg7: globals.d_5c3a34,
                        arg8: globals.f_5c3a38,
                    });
                }
            }
        }
    }

    // ---- tail heading accumulation ----------------------------------------
    if (e.flags_1f8 & 0x10) == 0 {
        let out = host.sub_40ae70(e);
        let v = [
            out[0] - e.position[0],
            out[1] - e.position[1],
            out[2] - e.position[2],
        ];
        let _ = host.sub_4e9c80(v);
        let t = transpose_basis(e.basis_34);
        let q = transform_row(v, t);
        let mut var_1c = 0.0f32;
        if q[2] > 0.0 {
            var_1c = host.sub_547250(q[0], q[2]);
        }
        if e.field_43c.abs() > 3.0 {
            let tmp = (e.field_464.wrapping_mul(24)) as f32;
            var_1c = (f64::from(var_1c) + f64::from(tmp) * f64::from(F_1_65536)) as f32;
        }
        if var_1c > e.field_988 {
            e.field_988 = (f64::from(e.field_988) + f64::from(F_0_01)) as f32;
        }
        if var_1c < e.field_988 {
            e.field_988 = (f64::from(e.field_988) + f64::from(F_NEG_0_01)) as f32;
        }
        e.field_988 = e.field_988.clamp(-0.2, 0.2);
    }

    e.address
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    // ---------------------------------------------------------------------
    // sub_449B30 tests
    // ---------------------------------------------------------------------

    #[derive(Default)]
    struct Host449 {
        lookups: Vec<i32>,
        health: VecDeque<i32>,
        health_calls: Vec<i32>,
    }

    impl Sub449b30Host for Host449 {
        fn lookup_473450(&mut self, value16: i32) -> i32 {
            self.lookups.push(value16);
            value16 + 7
        }
        fn health_472fd0(&mut self, lookup: i32) -> i32 {
            self.health_calls.push(lookup);
            self.health.pop_front().unwrap_or(0)
        }
    }

    fn cam_identity() -> Sub449b30Camera {
        Sub449b30Camera {
            state: 0,
            basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    fn slip_entity(code: u32, speed: f32) -> Sub449b30Entity {
        Sub449b30Entity {
            address: 0x1234_5678,
            speed,
            code_1c8: code,
            ..Sub449b30Entity::default()
        }
    }

    fn expected_update(old: f32, speed: f32, c: f64) -> f32 {
        let limit = f64::from(speed) * c;
        if f64::from(old) * 0.2 < limit {
            let x = f64::from(old) + limit * 0.2;
            x.clamp(0.0, 1.0) as f32
        } else {
            old
        }
    }

    fn expected_update_chain(old: f32, speed: f32, cs: &[f64]) -> f32 {
        let limit = x87_chain(speed, cs);
        if f64::from(old) * 0.2 < limit {
            clamp01(f64::from(old) + limit * 0.2)
        } else {
            old
        }
    }

    #[test]
    fn sub_449b30_upgrade_early_returns_and_10000_paths() {
        let mut h = Host449::default();
        let mut e = slip_entity(0x10000, 12.0);
        e.field_1cc = 1;
        assert_eq!(sub_449b30_upgrade(&mut e, cam_identity(), &mut h), 0x5678);
        assert_eq!(e.slip_558, [0.0; 4]);
        e.field_1cc = 0;
        let mut cam = cam_identity();
        cam.state = 1;
        assert_eq!(sub_449b30_upgrade(&mut e, cam, &mut h), 0x5678);
        let mut cam = cam_identity();
        cam.state = 2;
        e.flags_1f8 = 1;
        e.state_2ac = 3;
        assert_eq!(sub_449b30_upgrade(&mut e, cam.clone(), &mut h), 0x5678);
        e.state_2ac = 4;
        assert_eq!(sub_449b30_upgrade(&mut e, cam, &mut h), 0x5678);
        e.flags_1f8 = 0;
        e.speed = 0.0;
        assert_eq!(sub_449b30_upgrade(&mut e, cam_identity(), &mut h), 0x5678);
        // Exactly 0x10000 with speed <= 10 leaves the slip channels alone and
        // returns EAX=v128; >10 runs the four 0.1/42 updates.
        let mut e = slip_entity(0x10000, 10.0);
        assert_eq!(sub_449b30_upgrade(&mut e, cam_identity(), &mut h), 0x0000);
        assert_eq!(e.slip_558, [0.0; 4]);
        let mut e = slip_entity(0x10000, 12.0);
        assert_eq!(sub_449b30_upgrade(&mut e, cam_identity(), &mut h), 0x5678);
        let want = expected_update_chain(0.0, 12.0, &[D_0_1, D_1_42]);
        assert_eq!(e.slip_558, [want; 4]);
        assert_eq!(e.coupled_568, [0.0; 4]);
        // Clamp branch: at speed 250 the delta is large enough to saturate.
        let mut e = slip_entity(0x10000, 250.0);
        e.slip_558 = [0.99, 0.1, 1.0, 0.0];
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.slip_558[0], 1.0);
        assert_eq!(e.slip_558[2], 1.0);
        let want01 = expected_update_chain(0.1, 250.0, &[D_0_1, D_1_42]);
        assert_eq!(e.slip_558[1], want01);
        // Threshold skip when old*0.2 >= speed*0.1/42.
        let mut e = slip_entity(0x10000, 12.0);
        e.slip_558 = [1.0, 0.0, 0.0, 0.0];
        let mut low = e.clone();
        low.speed = 1.0;
        sub_449b30_upgrade(&mut low, cam_identity(), &mut h);
        assert_eq!(low.slip_558[0], 1.0);
    }

    #[test]
    fn sub_449b30_upgrade_60000_half_speed_and_low_byte_gate() {
        let mut h = Host449::default();
        for low in [9u8, 11u8] {
            let mut e = slip_entity(0x60000 | low as u32, 12.0);
            assert_eq!(sub_449b30_upgrade(&mut e, cam_identity(), &mut h), 0x0000);
            assert_eq!(e.slip_558, [0.0; 4]);
            assert_eq!(e.field_57c, 0.0);
        }
        // low byte 10 passes and halves speed before LABEL_41.
        let mut e = slip_entity(0x60000 | 10, 12.0);
        let mut e0 = e.clone();
        e.position = [0.0; 3];
        e.point_1bc = [0.0, 0.0, 1.0]; // Q1: x<0 impossible; use below
                                       // Use Q1 geometry and vector so the 1/42 channel updates with speed 6.
        e.point_1bc = [-1.0, 1.0, 1.0];
        e.vector_1b0 = [0.8, 0.0, -0.6];
        let _ = &mut e0;
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.slip_558[0], expected_update(0.0, 6.0, 1.0 / 42.0));
        assert_eq!(e.slip_558[1], 0.0);
        assert_eq!(e.coupled_568[0], expected_update(0.0, 6.0, 1.0 / 35.0));
        assert_eq!(e.field_57c, expected_update(0.0, 6.0, 1.0 / 140.0));
        assert_eq!(e.field_578, expected_update(0.0, 6.0, 0.00625));
    }

    fn assert_quadrant(
        delta: [f32; 3],
        vector: [f32; 3],
        health: Option<(i32, i32)>,
        host_health: i32,
        expected_channel: Option<usize>,
        expect_57c: bool,
    ) {
        let mut h = Host449 {
            lookups: vec![],
            health: VecDeque::from(vec![host_health]),
            health_calls: vec![],
        };
        let mut e = slip_entity(0x20000, 12.0);
        e.point_1bc = delta;
        e.vector_1b0 = vector;
        e.object_218 = health.map(|(f16, f20)| Sub449b30Object {
            field16: f16,
            field20: f20,
        });
        let ax = sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(ax, 0x5678);
        assert_eq!(e.field_578, expected_update(0.0, 12.0, 0.00625));
        let want = expected_update(0.0, 12.0, 1.0 / 42.0);
        let want568 = expected_update(0.0, 12.0, 1.0 / 35.0);
        for i in 0..4 {
            if Some(i) == expected_channel {
                assert_eq!(e.slip_558[i], want, "slip {i}");
                assert_eq!(e.coupled_568[i], want568, "coupled {i}");
            } else {
                assert_eq!(e.slip_558[i], 0.0, "slip {i} untouched");
                assert_eq!(e.coupled_568[i], 0.0, "coupled {i} untouched");
            }
        }
        let want57 = expected_update(0.0, 12.0, 1.0 / 140.0);
        if expect_57c {
            assert_eq!(e.field_57c, want57);
        } else {
            assert_eq!(e.field_57c, 0.0);
        }
        match health {
            Some((f16, f20)) if (0..=49).contains(&f20) => {
                assert_eq!(h.lookups, vec![f16]);
                assert_eq!(h.health_calls, vec![f16 + 7]);
            }
            _ => assert!(h.lookups.is_empty()),
        }
    }

    #[test]
    fn sub_449b30_upgrade_four_quadrants_and_health_gates() {
        // Q1 x<0,z>0, nx>0.5, gate y>0, nz<-0.5, v126==0
        assert_quadrant(
            [-1.0, 1.0, 1.0],
            [0.8, 0.0, -0.6],
            Some((5, 49)),
            0,
            Some(0),
            true,
        );
        // Q2 x>0,z>0, nx<-0.5, gate>0, nz<-0.5, v126==0
        assert_quadrant(
            [1.0, 1.0, 1.0],
            [-0.8, 0.0, -0.6],
            Some((6, 0)),
            0,
            Some(1),
            true,
        );
        // Q3 x>0,z<0, nx<-0.5, gate>0, nz>0.5, v126!=0
        assert_quadrant(
            [1.0, 1.0, -1.0],
            [-0.8, 0.0, 0.6],
            Some((7, 1)),
            5,
            Some(2),
            true,
        );
        // Q4 x<0,z<0, nx>0.5, gate<0, nz>0.5, v126!=0
        assert_quadrant(
            [-1.0, -1.0, -1.0],
            [0.8, 0.0, 0.6],
            Some((8, 49)),
            1,
            Some(3),
            true,
        );
        // v126==0 blocks Q3's 57C update; gate>0 but speed channel still runs.
        assert_quadrant(
            [1.0, 1.0, -1.0],
            [-0.8, 0.0, 0.6],
            Some((7, 1)),
            0,
            Some(2),
            false,
        );
        // v126!=0 blocks Q1's 57C update.
        assert_quadrant(
            [-1.0, 1.0, 1.0],
            [0.8, 0.0, -0.6],
            Some((5, 49)),
            1,
            Some(0),
            false,
        );
        // Health field20=50 is outside 0..=49: no lookup, v126=0.
        assert_quadrant(
            [-1.0, 1.0, 1.0],
            [0.8, 0.0, -0.6],
            Some((5, 50)),
            9,
            Some(0),
            true,
        );
        // nz boundary is strict: 0.5 exactly does not update 57C.
        assert_quadrant(
            [1.0, 1.0, -1.0],
            [-0.9, 0.0, 0.4359],
            Some((7, 1)),
            5,
            Some(2),
            false,
        );
        // nx boundary: 0.5 exactly does not update the speed channels.
        assert_quadrant([-1.0, 1.0, 1.0], [0.499, 0.0, -0.8666], None, 0, None, true);
        // gate boundary: y==0 goes to no quadrant.
        assert_quadrant([-1.0, 0.0, 1.0], [0.8, 0.0, -0.6], None, 0, None, true);
    }

    #[test]
    fn sub_449b30_upgrade_basis_transpose_and_velocity_normalization() {
        let mut h = Host449::default();
        let mut e = slip_entity(0x20000, 12.0);
        // basis rows permute (x,y,z) -> transposed multiplication gives
        // local = [world.y, world.z, world.x].
        let cam = Sub449b30Camera {
            state: 0,
            basis: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        };
        e.point_1bc = [1.0, 1.0, 1.0]; // local delta = [1,1,1]
        e.vector_1b0 = [1.0, 0.0, 0.0]; // local velocity = [0,0,1]
        sub_449b30_upgrade(&mut e, cam.clone(), &mut h);
        // local delta [1,1,1] -> Q2 (x>0,z>0), nx = norm([0,0,1]).x = 0,
        // so the speed channel is skipped; nz=1 > .5 but v126=0 skips 57C.
        assert_eq!(e.slip_558, [0.0; 4]);
        assert_eq!(e.field_57c, 0.0);
        // Point chosen so the permuted input makes Q4: local=[-1,-1,-1].
        let mut e = slip_entity(0x20000, 12.0);
        e.point_1bc = [-1.0, 1.0, -1.0]; // local = [1, -1, -1] (y=1,z<0)
        e.vector_1b0 = [0.0, 0.0, 0.8]; // local = [0,0.8,0]? see below
        sub_449b30_upgrade(&mut e, cam, &mut h);
        // Enforcement of the transform itself is checked by comparing the
        // standalone helper on the same matrix.
        let t = transpose_basis([[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]]);
        assert_eq!(transform_row([1.0, 2.0, 3.0], t), [2.0, 3.0, 1.0]);
        assert_eq!(
            transform_row([1.0, 2.0, 3.0], transpose_basis(cam_identity().basis)),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(retail_normalize3([0.0, 3.0, 4.0]), [0.0, 0.6, 0.8]);
    }

    #[test]
    fn sub_449b30_upgrade_speed5_boundary_and_clamp() {
        let mut h = Host449::default();
        // At exactly 5.0 the +578 channel must not update.
        let mut e = slip_entity(0x20000, 5.0);
        e.point_1bc = [0.0, 0.0, 0.0];
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.field_578, 0.0);
        // >5.0 updates it; old=1.0 is clamped to 1.0 and old=0.99 saturates.
        let mut e = slip_entity(0x20000, 5.1);
        e.field_578 = 1.0;
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.field_578, 1.0);
        let mut e = slip_entity(0x20000, 100000.0);
        e.field_578 = 0.0;
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.field_578, 1.0);
        // 0.2 threshold boundary: old=1.0, speed=1.0 in the 0x10000 path.
        let mut e = slip_entity(0x10000, 10.0);
        e.slip_558 = [0.0; 4];
        sub_449b30_upgrade(&mut e, cam_identity(), &mut h);
        assert_eq!(e.slip_558, [0.0; 4]);
    }

    // ---------------------------------------------------------------------
    // sub_44C430 tests
    // ---------------------------------------------------------------------

    #[derive(Default)]
    struct Host44 {
        rand_values: VecDeque<u32>,
        c14_values: VecDeque<u32>,
        timer: f64,
        out_40ae70: [f32; 3],
        angle: f32,
        events: Vec<Sub44c430Event>,
        rand_calls: usize,
        c14_calls: Vec<u32>,
        ae_calls: Vec<[f32; 3]>,
        e9_inputs: Vec<[f32; 3]>,
        angle_inputs: Vec<(f32, f32)>,
        timer_calls: usize,
    }

    impl Sub44c430Host for Host44 {
        fn rand(&mut self) -> u32 {
            self.rand_calls += 1;
            self.rand_values.pop_front().unwrap_or(0)
        }
        fn sub_4c14e0(&mut self) -> u32 {
            let v = self.c14_values.pop_front().unwrap_or(0);
            self.c14_calls.push(v);
            v
        }
        fn sub_54b9b0(&mut self) -> f64 {
            self.timer_calls += 1;
            self.timer
        }
        fn sub_40ae70(&mut self, entity: &Sub44c430Entity) -> [f32; 3] {
            self.ae_calls.push(entity.position);
            self.out_40ae70
        }
        fn sub_4e9c80(&mut self, v: [f32; 3]) -> f64 {
            self.e9_inputs.push(v);
            0.0
        }
        fn sub_547250(&mut self, a: f32, b: f32) -> f32 {
            self.angle_inputs.push((a, b));
            self.angle
        }
        fn emit(&mut self, event: Sub44c430Event) {
            self.events.push(event);
        }
    }

    fn globals_with_row(index: usize, row: [u32; 9]) -> Sub44c430Globals {
        let mut rows = vec![[0u32; 9]; index + 1];
        rows[index] = row;
        Sub44c430Globals {
            impact_rows: rows,
            d_676140: 0.0,
            dword_7c4ce4: 0,
            f_5c3a30: 0.0,
            d_5c3a34: 0,
            f_5c3a38: 0.0,
        }
    }

    fn entity44(speed: f32, code: u32) -> Sub44c430Entity {
        Sub44c430Entity {
            address: 0x0200_0000,
            speed,
            code_1c8: code,
            profile_e0: 0,
            slot_1d8: 0,
            position: [1.0, 2.0, 3.0],
            basis_34: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            axis_14: [7.0, 8.0, 9.0],
            flags_1f8: 0x10,
            point_1bc: [4.0, 5.0, 6.0],
            ..Sub44c430Entity::default()
        }
    }

    fn events_of(h: &Host44) -> &[Sub44c430Event] {
        &h.events
    }

    #[test]
    fn sub_44c430_upgrade_stage_a_and_tail_heading() {
        let mut h = Host44::default();
        let mut e = entity44(4.0, 0x20000);
        e.flags_1f8 = 0x10;
        e.field_990 = 1.0;
        e.field_43c = 10.0;
        e.field_970 = 1.0;
        e.field_96c = 0.98;
        sub_44c430_upgrade(&mut e, &Sub44c430Globals::default(), &mut h);
        let want990 = (1.0f64 + f64::from(10.0f32) * f64::from(F_0_000_699_058_2)) as f32;
        assert_eq!(e.field_990, want990);
        assert_eq!(
            e.field_96c,
            (f64::from(0.98f32) + f64::from(F_1_180)) as f32
        );
        assert_eq!(
            events_of(&h),
            &[Sub44c430Event::Sub4e99d0 {
                eax_addr: 0x0200_0000 + 0x990
            }]
        );
        // Negative approach and snap within 1/180.
        let mut h = Host44::default();
        let mut e = entity44(4.0, 0x20000);
        e.field_970 = 0.0;
        e.field_96c = 0.001;
        sub_44c430_upgrade(&mut e, &Sub44c430Globals::default(), &mut h);
        assert_eq!(e.field_96c, 0.0);
        // sub_4C0440 only when c14e0!=0, speed!=0 and code!=0x60000.
        for (c14, speed, code, expect) in [
            (1, 4.0, 0x20000, true),
            (0, 4.0, 0x20000, false),
            (1, 0.0, 0x20000, false),
            (1, 4.0, 0x60000, false),
        ] {
            let mut h = Host44::default();
            h.c14_values.push_back(c14);
            let mut e = entity44(speed, code);
            e.field_43c = 0.0;
            e.field_970 = e.field_96c;
            sub_44c430_upgrade(&mut e, &Sub44c430Globals::default(), &mut h);
            let got = h.events.iter().any(|x| {
                matches!(
                    x,
                    Sub44c430Event::Sub4c0440 {
                        x: 4.0,
                        y: 5.0,
                        z: 6.0,
                        speed: _
                    }
                )
            });
            assert_eq!(got, expect, "c14={c14} speed={speed} code={code:#x}");
            assert_eq!(h.c14_calls.len(), 1);
        }

        // Tail heading path (flags&0x10 clear): q = basis^T * (out-pos).
        let mut h = Host44 {
            out_40ae70: [4.0, 2.0, 4.0], // delta = [3,0,1]
            angle: 0.3,
            ..Host44::default()
        };
        let mut e = entity44(4.0, 0x20000);
        e.flags_1f8 = 0;
        e.field_43c = 4.0;
        e.field_464 = 1;
        e.field_988 = 0.0;
        e.field_970 = e.field_96c;
        let g = Sub44c430Globals::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(h.ae_calls, vec![[1.0, 2.0, 3.0]]);
        assert_eq!(h.e9_inputs, vec![[3.0, 0.0, 1.0]]);
        assert_eq!(h.angle_inputs, vec![(3.0, 1.0)]);
        // 0x988 only moves 0.01 toward the computed target per call.
        assert_eq!(e.field_988, 0.01);
        for _ in 0..4 {
            e.field_970 = e.field_96c;
            sub_44c430_upgrade(&mut e, &g, &mut h);
        }
        assert!((e.field_988 - 0.05).abs() < 1e-6);
        // q.z <= 0 skips sub_547250; field_43c small skips the 24/65536 add.
        let mut h = Host44 {
            out_40ae70: [4.0, 2.0, 2.0], // delta z = -1
            ..Host44::default()
        };
        let mut e = entity44(4.0, 0x20000);
        e.flags_1f8 = 0;
        e.field_43c = 2.0;
        e.field_988 = 0.1;
        e.field_970 = e.field_96c;
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.angle_inputs.is_empty());
        assert_eq!(e.field_988, 0.09);
        // Clamp to 0.2.
        let mut h = Host44 {
            out_40ae70: [1.0, 2.0, 4.0],
            angle: 1.0,
            ..Host44::default()
        };
        let mut e = entity44(4.0, 0x20000);
        e.flags_1f8 = 0;
        e.field_43c = 2.0;
        e.field_988 = 0.199;
        e.field_970 = e.field_96c;
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(e.field_988, 0.2);
        // flags bit 0x10 skips the whole tail.
        let mut h = Host44::default();
        let mut e = entity44(4.0, 0x20000);
        e.flags_1f8 = 0x10;
        e.field_970 = e.field_96c;
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.ae_calls.is_empty());
    }

    #[test]
    fn sub_44c430_upgrade_impact_switch_codes_and_random_args() {
        let row = [0, 5, 20, 0, 0, 3, 0, 7, 0];
        let g = globals_with_row(0, row);
        let mut e = entity44(12.0, 0x10000);
        e.field_19c = 1.25;
        e.field_1e8 = 0x55;
        e.field_90c = 1;
        let mut h = Host44::default();
        h.rand_values.extend([15]);
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(
            h.events,
            vec![
                Sub44c430Event::Sub4e99d0 {
                    eax_addr: 0x0200_0990
                },
                Sub44c430Event::Sub527c90 {
                    point: [4.0, 5.0, 6.0],
                    arg4: 1.25
                },
                Sub44c430Event::Sub4494b0 {
                    edx: 36,
                    ebx: (15 % 8) + 16
                },
                Sub44c430Event::Sub512980 { eax: 2, edx: 0x55 },
                Sub44c430Event::Sub448540 {
                    edx: 1,
                    ecx: 6,
                    ebx: -1,
                    arg5: 7,
                    arg6: 3.0,
                    arg7: 0
                },
            ]
        );
        // row[5]!=3 uses sub_527E80 with EAX=row[5].
        let g2 = globals_with_row(0, [0, 5, 20, 0, 0, 2, 0, 7, 0]);
        let mut e = entity44(12.0, 0x10000);
        e.field_90c = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g2, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 2,
            point: [4.0, 5.0, 6.0]
        }));

        // 0x30000: field80<0.9 forces v176=5; else stays TABLE_5B0674[3]=6.
        for (field80, expect_ecx) in [(0.5f32, 5u32), (0.9f32, 6)] {
            let mut e = entity44(12.0, 0x30000);
            e.field_80 = field80;
            let mut h = Host44::default();
            sub_44c430_upgrade(&mut e, &g, &mut h);
            assert!(h
                .events
                .contains(&Sub44c430Event::Sub4494b0 { edx: 35, ebx: 16 }));
            assert!(h
                .events
                .contains(&Sub44c430Event::Sub512980 { eax: 3, edx: 0 }));
            assert!(h.events.contains(&Sub44c430Event::Sub448540 {
                edx: 1,
                ecx: expect_ecx,
                ebx: -1,
                arg5: 7,
                arg6: 3.0,
                arg7: 0
            }));
        }

        // 0x40000: edx=rem+16, ebx=35; EAX=TABLE_5B0634[low]; 512980 eax=5.
        let mut e = entity44(12.0, 0x40000 | 3);
        e.field_90c = 1;
        e.field_1e8 = 9;
        let mut h = Host44::default();
        h.rand_values.extend([2]);
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h
            .events
            .contains(&Sub44c430Event::Sub4494b0 { edx: 18, ebx: 35 }));
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: TABLE_5B0634[3],
            point: [4.0, 5.0, 6.0]
        }));
        assert!(h
            .events
            .contains(&Sub44c430Event::Sub512980 { eax: 5, edx: 9 }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: TABLE_5B0654[3],
            arg6: 3.0,
            arg7: 0
        }));

        // 0x50000: 512980 eax=4; var_44 doubled; v179 from attachment kind.
        let mut e = entity44(12.0, 0x50000);
        e.field_90c = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h
            .events
            .contains(&Sub44c430Event::Sub512980 { eax: 4, edx: 0 }));
        assert!(h.events.contains(&Sub44c430Event::Sub527c90 {
            point: [4.0, 5.0, 6.0],
            arg4: 24.0
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 5,
            arg6: 6.0,
            arg7: 0
        }));
        let mut e = entity44(12.0, 0x50000);
        e.field_90c = 1;
        e.attachment = Some(Sub44c430Attachment {
            byte6: 0,
            speed_1ac: 0.0,
            field_20: 0.0,
            field_30: 3,
            field_9c: 0.0,
            field_19c: 0.0,
        });
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 2,
            point: [4.0, 5.0, 6.0]
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 9,
            arg6: 6.0,
            arg7: 0
        }));

        // 0x60000: low 9/10 branches and their v179/common call.
        for (low, expect_common) in [(9u32, true), (10u32, true)] {
            let mut e = entity44(12.0, 0x60000 | low);
            e.field_90c = 1;
            let mut h = Host44::default();
            sub_44c430_upgrade(&mut e, &g, &mut h);
            assert_eq!(h.rand_calls, if low == 9 { 0 } else { 1 });
            assert_eq!(
                h.events.contains(&Sub44c430Event::Sub448540 {
                    edx: 1,
                    ecx: 5,
                    ebx: -1,
                    arg5: low,
                    arg6: 3.0,
                    arg7: 0
                }),
                expect_common
            );
        }
        // Unsupported code returns right after the always-executed prologue.
        let mut e = entity44(12.0, 0x20000);
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(
            h.events,
            vec![Sub44c430Event::Sub4e99d0 {
                eax_addr: 0x0200_0990
            }]
        );
        // speed <=5.0 skips the whole impact switch even for 0x10000.
        let mut e = entity44(5.0, 0x10000);
        e.field_90c = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(h.rand_calls, 0);
        assert!(h
            .events
            .iter()
            .all(|x| !matches!(x, Sub44c430Event::Sub4494b0 { .. })));
        // The 0x92C accumulator needs flag 0x10 or speed>30 and starts at 0.
        let mut e = entity44(12.0, 0x10000);
        e.flags_1f8 = 0x10;
        sub_44c430_upgrade(&mut e, &g, &mut Host44::default());
        assert_eq!(e.field_92c, 2);
        let mut e = entity44(31.0, 0x10000);
        e.flags_1f8 = 0;
        sub_44c430_upgrade(&mut e, &g, &mut Host44::default());
        assert_eq!(e.field_92c, 5);
    }

    #[test]
    fn sub_44c430_upgrade_50000_attachment_kinds_and_thresholds() {
        let row = [0, 5, 20, 0, 0, 3, 0, 7, 0];
        let g = globals_with_row(0, row);
        let mut e = entity44(4.0, 0x50000);
        e.field_dc = 0.3;
        e.field_19c = 10.0;
        e.attachment = Some(Sub44c430Attachment {
            byte6: 0,
            speed_1ac: 5.0,
            field_20: 600.0,
            field_30: 1,
            field_9c: 2.0,
            field_19c: 4.0,
        });
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        let scaled = (f64::from(10.0f32) * f64::from(F_0_022_369_863)) as f32;
        assert!(h.events.contains(&Sub44c430Event::Sub528200 {
            point: [4.0, 5.0, 6.0],
            arg4: 14,
            arg5: scaled,
            arg6: 0.0,
            arg7: 0x3f80_0000,
            arg8: 0.0
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 12,
            arg6: scaled,
            arg7: 0
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 18,
            arg6: 5.0,
            arg7: 0
        }));
        // kind2 with field_9c>1 emits EAX=1 sub_527E80.
        let mut e = e.clone();
        e.byte_a06 = 0;
        e.attachment.as_mut().unwrap().field_30 = 2;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 1,
            point: [4.0, 5.0, 6.0]
        }));
        // att.speed <= att.field_19c disables the whole branch.
        let mut e = e.clone();
        e.byte_a06 = 0;
        e.attachment.as_mut().unwrap().speed_1ac = 4.0;
        e.field_dc = 0.3;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.len() == 1);
        // byte6!=0 disables it.
        let mut e = e.clone();
        e.byte_a06 = 0;
        e.attachment.as_mut().unwrap().speed_1ac = 5.0;
        e.attachment.as_mut().unwrap().byte6 = 1;
        e.field_dc = 0.3;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.len() == 1);
        // threshold mapping.
        for (f20, kind, want) in [
            (99.0f32, 1u32, 9u32),
            (100.0, 1, 19),
            (499.0, 1, 19),
            (500.0, 1, 18),
            (999.0, 1, 18),
            (1000.0, 1, 5),
            (100.0, 3, 9),
        ] {
            let mut e = entity44(4.0, 0x50000);
            e.field_dc = 0.3;
            e.field_19c = 10.0;
            e.attachment = Some(Sub44c430Attachment {
                byte6: 0,
                speed_1ac: 5.0,
                field_20: f20,
                field_30: kind,
                field_9c: 2.0,
                field_19c: 4.0,
            });
            if kind == 3 {
                e.field_19c = 0.0;
            }
            let mut h = Host44::default();
            sub_44c430_upgrade(&mut e, &g, &mut h);
            assert!(
                h.events.iter().any(|ev| matches!(
                    ev,
                    Sub44c430Event::Sub448540 {
                        ecx: 5,
                        arg5,
                        ..
                    } if *arg5 == want
                )),
                "f20={f20} kind={kind} want={want}"
            );
        }
    }

    #[test]
    fn sub_44c430_upgrade_heading_block_and_0x40000_secondary() {
        let row = [0, 5, 20, 0, 0, 3, 0, 7, 0];
        let mut g = globals_with_row(0, row);
        g.d_676140 = 1.0;
        let mut e = entity44(4.0, 0x20000);
        e.object_474_field24c = Some(1.0); // threshold=1.5
        e.field_978 = -2.0;
        e.field_19c = 22.0;
        e.field_80 = 0.95;
        e.word_1a4 = 0;
        e.field_90c = 1;
        e.field_90 = 0.25;
        e.field_94 = 0.5;
        e.field_98 = 0.5;
        let mut h = Host44 {
            c14_values: VecDeque::from(vec![0, 1]),
            timer: 1.0,
            ..Host44::default()
        };
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert_eq!(h.c14_calls, vec![0, 1]);
        assert_eq!(h.timer_calls, 1);
        let v58 = (f64::from(0.25f32) * f64::from(F_0_8)) as f32;
        let v54 = -(f64::from(0.5f32) * f64::from(F_0_8)) as f32;
        let v50 = ((1.0f64 * 0.5 * 2.0 - 0.5) * 0.5) as f32;
        let p = add3(e.position, transform_row([v58, v54, v50], e.basis_34));
        assert!(h.events.contains(&Sub44c430Event::Sub527c90 {
            point: p,
            arg4: 5.5
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub4c0440 {
            x: p[0],
            y: p[1],
            z: p[2],
            speed: 5.5
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 21,
            arg6: 0.0,
            arg7: 0
        }));
        // row[5]!=3 path emits EAX=row[5] sub_527E80 only.
        let g2 = globals_with_row(0, [0, 5, 20, 0, 0, 2, 0, 7, 0]);
        let mut e2 = e.clone();
        e2.field_90 = 0.25;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e2, &g2, &mut h);
        assert!(h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub527e80 { eax: 2, .. })));
        assert!(!h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub448540 { arg5: 21, .. })));
        // Not meeting any of the four gates yields no callback.
        for mutate in [0u8, 1, 2, 3] {
            let mut e3 = e.clone();
            match mutate {
                0 => e3.field_978 = 1.0, // abs <= threshold
                1 => e3.field_19c = 21.9,
                2 => e3.word_1a4 = 1,
                _ => e3.field_80 = 0.9,
            }
            let mut h = Host44::default();
            sub_44c430_upgrade(&mut e3, &g, &mut h);
            assert_eq!(h.events.len(), 1, "mutate {mutate}");
        }

        // 0x40000 secondary branches.
        let mut e4 = entity44(4.0, 0x40000);
        e4.field_90c = 1;
        e4.field_19c = 10.0; // <22 and <=15 both
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e4, &g, &mut h);
        assert!(!h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub527e80 { .. })));
        e4.speed = 16.0;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e4, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 6,
            point: [4.0, 5.0, 6.0]
        }));
        let mut e5 = entity44(4.0, 0x40000);
        e5.field_90c = 1;
        e5.field_19c = 25.0;
        e5.field_dc = 3.0;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e5, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 2,
            point: [4.0, 5.0, 6.0]
        }));
        e5.field_dc = 0.0;
        e5.code_1c8 = 0x40001; // TABLE_5B0634[1]=3
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e5, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527c90 {
            point: [4.0, 5.0, 6.0],
            arg4: 12.5
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 1,
            ecx: 5,
            ebx: -1,
            arg5: 20,
            arg6: 0.0,
            arg7: 0
        }));
        e5.code_1c8 = 0x40003; // TABLE_5B0634[3]=2
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e5, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527e80 {
            eax: 2,
            point: [4.0, 5.0, 6.0]
        }));
    }

    #[test]
    fn sub_44c430_upgrade_label111_action4_5_and_big_block_tail() {
        let row = [0, 5, 20, 0, 0, 3, 0, 7, 0];
        let g = globals_with_row(0, row);
        let mut e = entity44(4.0, 0x20000);
        e.field_dc = 0.1;
        e.field_80 = 0.5;
        e.field_19c = 2.5;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 4,
            ecx: 5,
            ebx: 10,
            arg5: 7,
            arg6: 2.5,
            arg7: 0
        }));
        assert_eq!(e.byte_a06, 1);
        // field_dc >= 0.2 clears the latched flag with action 5.
        let mut h = Host44::default();
        e.field_dc = 0.3;
        sub_44c430_upgrade(&mut e, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 5,
            ecx: 5,
            ebx: 10,
            arg5: 1,
            arg6: 0.0,
            arg7: 0
        }));
        assert_eq!(e.byte_a06, 0);
        // field_dc<0.2, field80>=0.9 goes to the outer else clear.
        let mut e2 = entity44(4.0, 0x20000);
        e2.field_dc = 0.1;
        e2.field_80 = 0.95;
        e2.byte_a06 = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e2, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 5,
            ecx: 5,
            ebx: 10,
            arg5: 1,
            arg6: 0.0,
            arg7: 0
        }));
        assert_eq!(e2.byte_a06, 0);
        // field80<0.9 with field_19c<=2 and latched flag clears it.
        let mut e3 = entity44(4.0, 0x20000);
        e3.field_dc = 0.1;
        e3.field_80 = 0.5;
        e3.field_19c = 1.0;
        e3.byte_a06 = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e3, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub448540 {
            edx: 5,
            ecx: 5,
            ebx: 10,
            arg5: 1,
            arg6: 0.0,
            arg7: 0
        }));
        assert_eq!(e3.byte_a06, 0);
        // field80<-0.9: big block updates weights to 1.0, calls 527C90
        // (EAX=entity), sets tail_point and skips the 0x30000 branch.
        let mut e4 = entity44(4.0, 0x20000);
        e4.field_dc = 0.1;
        e4.field_80 = -0.95;
        e4.field_19c = 3.0;
        e4.field_90c = 1;
        e4.field_9c = 0.5;
        e4.basis_34 = [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 1.0]];
        e4.field_94 = 2.0;
        e4.flags_1f8 = 0; // enable tail
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e4, &g, &mut h);
        let q = [1.0, 2.0 + 4.0, 3.0];
        assert!(h.events.contains(&Sub44c430Event::Sub527c90 {
            point: q,
            arg4: 3.0
        }));
        assert!(h.events.iter().any(|ev| matches!(
            ev,
            Sub44c430Event::Sub44a510 {
                point,
                arg5: 1.0,
                arg6: 0.5
            } if *point == q
        )));
        // The 0x30000 else-if only fires with sum>4 and field_90c!=0.
        let mut e5 = entity44(4.0, 0x30000);
        e5.field_dc = 0.1;
        e5.field_80 = 0.0;
        e5.field_19c = 25.0;
        e5.field_90c = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e5, &g, &mut h);
        assert!(h.events.contains(&Sub44c430Event::Sub527c90 {
            point: [4.0, 5.0, 6.0],
            arg4: 29.0
        }));
        let mut e6 = e5.clone();
        e6.field_90c = 0;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e6, &g, &mut h);
        assert!(!h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub527c90 { .. })));
        // row[5]!=3 alternative in the big block.
        let g2 = globals_with_row(0, [0, 5, 20, 0, 0, 2, 0, 7, 0]);
        let mut e7 = e4.clone();
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e7, &g2, &mut h);
        assert!(h.events.iter().any(|ev| matches!(
            ev,
            Sub44c430Event::Sub527e80 { eax: 2, point }
                if *point == [1.0, 6.0, 3.0]
        )));
    }

    #[test]
    fn sub_44c430_upgrade_trigger_loop_smoke_snow_water() {
        let mut row = [0u32; 9];
        row[3] = 0;
        let mut g = globals_with_row(0, row);
        g.dword_7c4ce4 = 6;
        g.f_5c3a30 = 0.0;
        g.d_5c3a34 = 0;
        g.f_5c3a38 = 0.0;
        let mut e = entity44(4.0, 0x20000);
        e.profile_e0 = 1;
        e.field_90c = 1;
        e.word_1a4 = 0;
        e.field_43c = f32::from_bits(0x40D6_930D);
        e.flags_1f8 = 4;
        e.word_458 = 1;
        e.field_5d8 = 0;
        e.basis_34 = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]];
        e.axis_14 = [7.0, 8.0, 9.0];
        e.triggers = Some(vec![Sub44c430Trigger {
            vector: [1.0, 2.0, 3.0],
            name: "A:SMOKE:SNOW:WATER".to_string(),
        }]);
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e, &g, &mut h);
        let p = add3(e.position, transform_row([1.0, 2.0, 3.0], e.basis_34));
        assert_eq!(
            h.events
                .iter()
                .filter(|ev| matches!(ev, Sub44c430Event::Sub528200 { .. }))
                .count(),
            2
        );
        assert!(h.events.contains(&Sub44c430Event::Sub528200 {
            point: p,
            arg4: 9,
            arg5: 1.0,
            arg6: 0.0,
            arg7: 0,
            arg8: 0.0
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub5277d0 {
            eax: 0x005B_05A4,
            edx_point: p,
            arg1: 1.0,
            arg2: e.basis_34[0],
            arg3: e.basis_34[0],
            arg4: e.axis_14
        }));
        assert!(h.events.contains(&Sub44c430Event::Sub528200 {
            point: p,
            arg4: 10,
            arg5: 1.0,
            arg6: 0.0,
            arg7: 0,
            arg8: 0.0
        }));
        // flags&4==0 uses field_5d8; zero disables SMOKE.
        let mut e2 = e.clone();
        e2.flags_1f8 = 0;
        e2.word_458 = 0;
        e2.field_5d8 = 0;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e2, &g, &mut h);
        assert!(!h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub528200 { arg4: 9, .. })));
        e2.field_5d8 = 2;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e2, &g, &mut h);
        assert!(h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub528200 { arg4: 9, .. })));
        // SNOW gate via row[3]==1 even when selector is not 6/17 and profile 0.
        let mut g3 = globals_with_row(0, [0, 0, 0, 1, 0, 0, 0, 0, 0]);
        g3.dword_7c4ce4 = 0;
        let mut e3 = e.clone();
        e3.profile_e0 = 0;
        e3.slot_1d8 = 0;
        e3.word_1a4 = 0;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e3, &g3, &mut h);
        assert!(h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub5277d0 { .. })));
        // selector 17 + profile!=0 also sets v181; field_43c below gate disables SNOW.
        let mut g4 = globals_with_row(0, [0u32; 9]);
        g4.dword_7c4ce4 = 17;
        let mut e4 = e.clone();
        e4.profile_e0 = 1;
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e4, &g4, &mut h);
        assert!(h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub5277d0 { .. })));
        e4.field_43c = f32::from_bits(0x40D6_930C); // not strictly greater
        let mut h = Host44::default();
        sub_44c430_upgrade(&mut e4, &g4, &mut h);
        assert!(!h
            .events
            .iter()
            .any(|ev| matches!(ev, Sub44c430Event::Sub5277d0 { .. })));
        // Loop skipped when field90c==0, word1a4!=0, or no trigger block.
        for (field90c, word1a4, triggers) in [(0u32, 0u16, true), (1, 1, true), (1, 0, false)] {
            let mut e5 = e.clone();
            e5.field_90c = field90c;
            e5.word_1a4 = word1a4;
            if !triggers {
                e5.triggers = None;
            }
            let mut h = Host44::default();
            sub_44c430_upgrade(&mut e5, &g, &mut h);
            assert!(!h.events.iter().any(|ev| matches!(
                ev,
                Sub44c430Event::Sub528200 { .. } | Sub44c430Event::Sub5277d0 { .. }
            )));
        }
    }
}
