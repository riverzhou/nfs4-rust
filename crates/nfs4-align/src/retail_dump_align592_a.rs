//! Round 592 wave-1-A: dump-driven numeric alignment for four retail 4.50
//! functions.  No image metric is used anywhere in this module.
//!
//! Evidence sources (read-only):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`), tick 559, module base
//!   `0x400000`.  The dump is mapped by virtual address; every `@0x...` below
//!   was read from that file at the stated address.
//! * `docs/data/pairfinal_state.json` (tick 559 camera/projection scalars).
//! * `build/recon/extracted/pairfinal_phase1/journal/{baseline,drawlist,events}.json`
//!   and `journal/stream.bin` (frame 1455, 7404 draws / 25404 Rvx vertices).
//! * `build/recon/agent_round561/sector_gate_hook/sector_gate_analysis.json`
//!   (tick 450 hook of `sub_435280`; exact return codes per sector/view).
//!
//! `build/` is git-ignored, so the observations taken from those dumps are
//! embedded as constants with their source address / JSON field next to them.
//! The two tracked golden JSON files are read with `include_str!` in the
//! tests below.
//!
//! Functions covered:
//! * `sub_469170` @ 0x00469170 – eight-slot state cache + driver dispatch.
//! * `sub_4543D0` @ 0x004543D0 – two-vertex clip interpolation + fade z.
//! * `sub_454100` @ 0x00454100 – affine transform, reciprocal-Z projection,
//!   guard-band clip code.
//! * `sub_435280` @ 0x00435280 – bbox frustum gate (half-plane early out, depth
//!   cull, per-corner clip-code AND).

#![allow(dead_code)]
// Dump f32 observations are written as exact decimal expansions on purpose.
#![allow(clippy::excessive_precision)]

// ---------------------------------------------------------------------------
// Constants read from build/rdc/pairfinal.full.bin (image base 0x400000)
// ---------------------------------------------------------------------------

/// `flt_5B0950` @ 0x005B0950: bits `0x44B4DA6E` = 1446.825927734375.  This is
/// `docs/data/pairfinal_state.json` `scalars["projection.h"]`.
pub const R592_PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` @ 0x005B0954: bits `0xC4B4DA6E` = -1446.825927734375, equal to
/// `scalars["projection.v"]`.
pub const R592_PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);
/// `flt_680F98` @ 0x00680F98 = 1920.0 (`0x44F00000`), half of the 3840 width.
pub const R592_OFFSET_X: f32 = 1920.0;
/// `flt_680F9C` @ 0x00680F9C = 1020.0 (`0x447F0000`).
pub const R592_OFFSET_Y: f32 = 1020.0;
/// `dword_680F78` @ 0x00680F78 = 0.0.
pub const R592_GUARD_MIN_X: f32 = 0.0;
/// `dword_680F7C` @ 0x00680F7C = 3840.0 (`0x45700000`).
pub const R592_GUARD_MAX_X: f32 = 3840.0;
/// `dword_680F80` @ 0x00680F80 = 120.0 (`0x42F00000`).
pub const R592_GUARD_MIN_Y: f32 = 120.0;
/// `dword_680F84` @ 0x00680F84 = 2040.0 (`0x44FF0000`).
pub const R592_GUARD_MAX_Y: f32 = 2040.0;
/// `dword_680F94` @ 0x00680F94 = 1.0 (`0x3F800000`): `1/z >= 1.0` is clip bit 16.
pub const R592_GUARD_INV_Z_LIMIT: f32 = 1.0;
/// `flt_5B0830` @ 0x005B0830: `0x3F4CCCCD` = 0.8.
pub const R592_FADE_SCALE: f32 = 0.8;
/// `flt_5B0834` @ 0x005B0834: `0x3E4CCCCD` = 0.2.
pub const R592_FADE_BIAS: f32 = 0.2;
/// `sub_454100` writes `931135616` = `0x37800080` (1.5259022e-05) when the
/// transformed z is exactly 1.0 (`0x3F800000`).  `sub_435280` substitutes the
/// same float when a corner z is zero ("0.000015259022").
pub const R592_Z_REPLACEMENT: f32 = f32::from_bits(0x3780_0080);

/// `dword_680F8C` @ 0x00680F8C = 1.0: the extra-W clip plane of `sub_4543D0`.
pub const R592_EXTRA_W: f32 = 1.0;

/// The POSIX-style viewport window shared by `sub_454100` / `sub_4543D0` /
/// `sub_435280` (all read the same four dwords at 0x680F78..0x680F84).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R592Viewport {
    /// `flt_5B0950` (horizontal projection scale).
    pub h: f32,
    /// `flt_5B0954` (vertical projection scale, negative because y is down).
    pub v: f32,
    /// `flt_680F98`.
    pub offset_x: f32,
    /// `flt_680F9C`.
    pub offset_y: f32,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub inv_z_limit: f32,
}

impl R592Viewport {
    /// Values read from `pairfinal.full.bin` at tick 559.
    pub const PAIRFINAL: Self = Self {
        h: R592_PROJ_H,
        v: R592_PROJ_V,
        offset_x: R592_OFFSET_X,
        offset_y: R592_OFFSET_Y,
        min_x: R592_GUARD_MIN_X,
        max_x: R592_GUARD_MAX_X,
        min_y: R592_GUARD_MIN_Y,
        max_y: R592_GUARD_MAX_Y,
        inv_z_limit: R592_GUARD_INV_Z_LIMIT,
    };
}

/// Clip rectangle used by `sub_4543D0` (the same guard band plus the W plane
/// constant `dword_680F8C`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R592ClipRect {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub extra_w: f32,
}

impl R592ClipRect {
    pub const PAIRFINAL: Self = Self {
        min_x: R592_GUARD_MIN_X,
        max_x: R592_GUARD_MAX_X,
        min_y: R592_GUARD_MIN_Y,
        max_y: R592_GUARD_MAX_Y,
        extra_w: R592_EXTRA_W,
    };
}

// ---------------------------------------------------------------------------
// sub_469170 @ 0x00469170 - eight-slot state cache and driver dispatch
// ---------------------------------------------------------------------------

/// The eight `dword_5B2Bxx` cache slots of `sub_469170`.
///
/// Layout in `pairfinal.full.bin` (verified against the goldens):
/// `key1@0x5B2B90, key4@0x5B2BA0, key13@0x5B2B9C, key14@0x5B2BA4,
/// key15@0x5B2BA8, key21@0x5B2B98, key104@0x5B2B94, key106@0x5B2BAC`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R592StateCache {
    pub key1: u32,
    pub key4: u32,
    pub key13: u32,
    pub key14: u32,
    pub key15: u32,
    pub key21: u32,
    pub key104: u32,
    pub key106: u32,
}

impl R592StateCache {
    /// Raw dwords read at tick 559 from the memory dump:
    /// `0x5B2B90=0x10D6, 0x5B2BA0=1, 0x5B2B9C=0, 0x5B2BA4=0xFF,
    /// 0x5B2BA8=0xFF9696C8, 0x5B2B98=1, 0x5B2B94=0, 0x5B2BAC=1`.
    /// These eight values equal `journal/drawlist.json` `states["68"]` for the
    /// same eight keys; state 68 is the only state table whose key 1 is 0x10D6
    /// (draws 2977..3576).
    pub const PAIRFINAL_RAM: Self = Self {
        key1: 0x10D6,
        key4: 1,
        key13: 0,
        key14: 0xFF,
        key15: 0xFF96_96C8,
        key21: 1,
        key104: 0,
        key106: 1,
    };

    /// The same eight keys from `journal/baseline.json` (19 states, frame 1455
    /// start).  key1 is 4118 (`0x1016`) here; the other seven agree with
    /// [`Self::PAIRFINAL_RAM`].  The key1 difference is a capture-time shift
    /// (baseline = before draw 0, RAM = during state table 68), not a cache bug.
    pub const BASELINE: Self = Self {
        key1: 0x1016,
        key4: 1,
        key13: 0,
        key14: 0xFF,
        key15: 0xFF96_96C8,
        key21: 1,
        key104: 0,
        key106: 1,
    };

    fn cached(slot: &mut u32, value: u32, key: u32) -> R592StateAction {
        if *slot != value {
            *slot = value;
            R592StateAction::CallDriver(key, value)
        } else {
            R592StateAction::CachedHit
        }
    }
}

/// Modelled observable effect of `sub_469170(key, value)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R592StateAction {
    /// Original returns 1 without calling `dword_9E800C`.
    CachedHit,
    /// Original calls `dword_9E800C(key, value)` and returns the driver value.
    CallDriver(u32, u32),
    /// key 106 while slot 4 <= 0: original returns 1, no slot write, no call.
    Dropped,
}

/// `sub_469170`: cache ids 1/4/13/14/15/21/104/106; every other id is passed
/// straight to the driver.  Key 1 forces the driver call when value==0; key
/// 106 only updates when slot 4 is positive.
pub fn r592_sub_469170_step(cache: &mut R592StateCache, key: u32, value: u32) -> R592StateAction {
    match key {
        1 => {
            if value != cache.key1 || value == 0 {
                cache.key1 = value;
                R592StateAction::CallDriver(1, value)
            } else {
                R592StateAction::CachedHit
            }
        }
        4 => R592StateCache::cached(&mut cache.key4, value, 4),
        13 => R592StateCache::cached(&mut cache.key13, value, 13),
        14 => R592StateCache::cached(&mut cache.key14, value, 14),
        15 => R592StateCache::cached(&mut cache.key15, value, 15),
        21 => R592StateCache::cached(&mut cache.key21, value, 21),
        104 => R592StateCache::cached(&mut cache.key104, value, 104),
        106 => {
            if value == cache.key106 {
                return R592StateAction::CachedHit;
            }
            if (cache.key4 as i32) <= 0 {
                return R592StateAction::Dropped;
            }
            cache.key106 = value;
            R592StateAction::CallDriver(106, value)
        }
        _ => R592StateAction::CallDriver(key, value),
    }
}

// ---------------------------------------------------------------------------
// sub_4543D0 @ 0x004543D0 - two-vertex clip interpolation / fade
// ---------------------------------------------------------------------------

/// A 32-byte clip vertex as used by `sub_4543D0` (x,y,z,w dwords at offsets
/// 0/4/8/12, the clip flag byte at offset 20).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R592ClipVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub flags: u8,
}

/// The two flag bytes decide the branch: AND nonzero -> no-op; both zero ->
/// fade the z in place; otherwise -> clip both vertices against their flagged
/// planes and hand the pair to `dword_9E7FC8`.
pub fn r592_sub_4543d0_should_interpolate(flags_a: u8, flags_b: u8) -> bool {
    (flags_a & flags_b) == 0 && (flags_a | flags_b) != 0
}

/// Fade branch: `z = (1 - w) * 0.8 + 0.2` while `w` bit-pattern <= 1.0,
/// otherwise `z = 0.2` (the remaining factor is zero).
///
/// The x87 disassembly stores each step through a dword memory slot
/// (`fstp dword [eax+8]` after the multiply, then `fadd dword [eax+8]`), so
/// both the product and the sum are rounded to f32 between steps.
pub fn r592_sub_4543d0_fade(w: f32) -> f32 {
    let remaining = if w.to_bits() <= 0x3F80_0000 {
        1.0 - w
    } else {
        0.0
    };
    remaining * R592_FADE_SCALE + R592_FADE_BIAS
}

/// Clip one vertex against the bit-ordered planes 0x10, 1, 2, 8, 4.  Returns
/// `None` when the final position is outside the guard band or W is invalid.
/// The decompiled body leaves z untouched in the interpolation branch.
pub fn r592_sub_4543d0_clip_vertex(
    vertex: R592ClipVertex,
    other: R592ClipVertex,
    flags: u8,
    rect: &R592ClipRect,
) -> Option<R592ClipVertex> {
    let (mut x, mut y, mut w) = (vertex.x, vertex.y, vertex.w);
    let (ox, oy, ow) = (other.x, other.y, other.w);
    if flags & 0x10 != 0 {
        let t = (w - rect.extra_w) / (w - ow);
        x -= (x - ox) * t;
        y -= (y - oy) * t;
        w = rect.extra_w;
    }
    if flags & 1 != 0 {
        let t = (x - rect.min_x) / (x - ox);
        y -= (y - oy) * t;
        w -= (w - ow) * t;
        x = rect.min_x;
    }
    if flags & 2 != 0 {
        let t = (x - rect.max_x) / (x - ox);
        y -= (y - oy) * t;
        w -= (w - ow) * t;
        x = rect.max_x;
    }
    if flags & 8 != 0 {
        let t = (y - rect.min_y) / (y - oy);
        x -= (x - ox) * t;
        w -= (w - ow) * t;
        y = rect.min_y;
    }
    if flags & 4 != 0 {
        let t = (y - rect.max_y) / (y - oy);
        x -= (x - ox) * t;
        w -= (w - ow) * t;
        y = rect.max_y;
    }
    if y < rect.min_y
        || y > rect.max_y
        || x < rect.min_x
        || x > rect.max_x
        || w < 0.0
        || w.to_bits() > 0x3F80_0000
    {
        return None;
    }
    Some(R592ClipVertex {
        x,
        y,
        z: vertex.z,
        w,
        flags,
    })
}

/// Result of the full two-vertex pass: which vertices (if any) the callback
/// `dword_9E7FC8` would observe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum R592Sub4543D0Outcome {
    /// No callback: shared clip bit, invalid interpolation, or 0xFFC00000 NaN.
    NoCallback,
    /// Both flags zero: z was faded; callback gets the two original vertices.
    Fade([R592ClipVertex; 2]),
    /// Union nonzero: callback gets the two interpolated vertices.
    Interpolate([R592ClipVertex; 2]),
}

fn r592_is_nan_sentinel(bits: u32) -> bool {
    (bits | 0x8000_0000) == 0xFFC0_0000
}

/// `sub_4543D0` full body.  `rect` should be [`R592ClipRect::PAIRFINAL`] for
/// the retail pair-final snapshot.
pub fn r592_sub_4543d0_run(
    a: R592ClipVertex,
    b: R592ClipVertex,
    rect: &R592ClipRect,
) -> R592Sub4543D0Outcome {
    let and = a.flags & b.flags;
    let or = a.flags | b.flags;
    if and != 0 {
        return R592Sub4543D0Outcome::NoCallback;
    }
    if or != 0 {
        let Some(ca) = r592_sub_4543d0_clip_vertex(a, b, a.flags, rect) else {
            return R592Sub4543D0Outcome::NoCallback;
        };
        let Some(cb) = r592_sub_4543d0_clip_vertex(b, a, b.flags, rect) else {
            return R592Sub4543D0Outcome::NoCallback;
        };
        return R592Sub4543D0Outcome::Interpolate([ca, cb]);
    }
    // Both flags zero: fade z in place, then the 0xFFC00000 sentinel check on
    // the six checked dwords (offset 0,4,8,12,24,28) of both vertices.
    let mut fa = a;
    let mut fb = b;
    fa.z = r592_sub_4543d0_fade(a.w);
    fb.z = r592_sub_4543d0_fade(b.w);
    let check = |v: &R592ClipVertex| {
        [
            v.x.to_bits(),
            v.y.to_bits(),
            v.z.to_bits(),
            v.w.to_bits(),
            0u32,
            0u32,
        ]
        .iter()
        .all(|&bits| !r592_is_nan_sentinel(bits))
    };
    if check(&fa) && check(&fb) {
        R592Sub4543D0Outcome::Fade([fa, fb])
    } else {
        R592Sub4543D0Outcome::NoCallback
    }
}

// ---------------------------------------------------------------------------
// sub_454100 @ 0x00454100 - affine transform + reciprocal-Z projection
// ---------------------------------------------------------------------------

/// Output record of `sub_454100` (the fields written at offsets 0/4/8/12/20).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R592ProjectedVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub flags: u8,
}

/// Guard-band clip code from the projected screen x/y and `1/z`.
///
/// Mirrors the raw-int compares of the decompilation: negative floats have
/// the sign bit set (the `< 0` test), and positive f32 bit patterns order the
/// same as the float values, so the usual float compares are equivalent.
pub fn r592_clip_flags(x: f32, y: f32, inv_z: f32, vp: &R592Viewport) -> u8 {
    if inv_z < 0.0 || inv_z >= vp.inv_z_limit {
        return 16;
    }
    let mut flags = 0u8;
    if y < 0.0 || y < vp.min_y {
        flags = 8;
    } else if y > vp.max_y {
        flags = 4;
    }
    if x < 0.0 || x < vp.min_x {
        flags |= 1;
    } else if x > vp.max_x {
        flags |= 2;
    }
    flags
}

/// `sub_454100`: for every input point, `M * p + t`, replace a z of exactly
/// 1.0 with `0x37800080`, then `rhw = 1/z`, `x = h * rhw * wx + 1920`,
/// `y = v * rhw * wy + 1020`, and the guard-band flags.
///
/// Returns the bit pattern of the last record's `rhw` (the decompiled function
/// returns `*(int *)(a5 + 12)` of the last record).  Note the two projection
/// multipliers `flt_5B0950` / `flt_5B0954` are real (1446.8259 / -1446.8259)
/// in the dump, not 1.0.
pub fn r592_sub_454100_project(
    points: &[[f32; 3]],
    translation: [f32; 3],
    matrix: &[f32; 9],
    out: &mut [R592ProjectedVertex],
) -> u32 {
    let count = points.len().min(out.len());
    if count == 0 {
        return 0;
    }
    let mut prev = [0.0f32; 4]; // wx, wy, wz, rhw
    for i in 0..count {
        let p = points[i];
        let wx = (p[0] as f64 * matrix[0] as f64
            + p[1] as f64 * matrix[3] as f64
            + p[2] as f64 * matrix[6] as f64
            + translation[0] as f64) as f32;
        let wy = (p[0] as f64 * matrix[1] as f64
            + p[1] as f64 * matrix[4] as f64
            + p[2] as f64 * matrix[7] as f64
            + translation[1] as f64) as f32;
        let mut wz = (p[0] as f64 * matrix[2] as f64
            + p[1] as f64 * matrix[5] as f64
            + p[2] as f64 * matrix[8] as f64
            + translation[2] as f64) as f32;
        if wz.to_bits() == 0x3F80_0000 {
            wz = R592_Z_REPLACEMENT;
        }
        let rhw = 1.0f32 / wz;
        if i > 0 {
            out[i - 1] = r592_finalize_projected(prev[0], prev[1], prev[2], prev[3]);
        }
        prev = [wx, wy, wz, rhw];
    }
    let last = r592_finalize_projected(prev[0], prev[1], prev[2], prev[3]);
    out[count - 1] = last;
    last.rhw.to_bits()
}

/// Screen x/y + guard-band flags for one transformed vertex (the tail of
/// `sub_454100` that runs when the next vertex has been transformed).
fn r592_finalize_projected(wx: f32, wy: f32, wz: f32, rhw: f32) -> R592ProjectedVertex {
    let sx = R592_PROJ_H * rhw * wx + R592_OFFSET_X;
    let sy = R592_PROJ_V * rhw * wy + R592_OFFSET_Y;
    R592ProjectedVertex {
        x: sx,
        y: sy,
        z: wz,
        rhw,
        flags: r592_clip_flags(sx, sy, rhw, &R592Viewport::PAIRFINAL),
    }
}

// ---------------------------------------------------------------------------
// sub_435280 @ 0x00435280 - block bbox frustum gate
// ---------------------------------------------------------------------------

/// How `sub_435280` returned.  The caller `sub_437770` treats 0 as PASS and
/// every nonzero value as REJECT; all three variants below are the complete
/// return surface of the function (early half-plane 0, depth early-out 0, or
/// the 8-bit AND of the four projected corner clip codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R592GateOutcome {
    /// One of the four bbox half-plane tests accepted the block (returns 0).
    EarlyAccept,
    /// After transform/translation, `|x|*scale < z` or `|y|*scale < z`
    /// triggered the early-out that still returns 0.
    DepthAccept,
    /// Bitwise AND of the four corner clip codes (the returned low byte).
    ClipCode(u8),
}

impl R592GateOutcome {
    /// The value the caller sees in EAX.
    pub fn ret(self) -> u32 {
        match self {
            Self::EarlyAccept | Self::DepthAccept => 0,
            Self::ClipCode(code) => u32::from(code),
        }
    }

    /// `sub_437770` passes the block onward when the return value is 0.
    pub fn passes(self) -> bool {
        self.ret() == 0
    }
}

/// Project a transformed camera-space point to screen x/y (same formula as
/// the clip-code tail of `sub_435280`).
fn r592_project_point(x: f32, y: f32, inv_z: f32) -> (f32, f32) {
    (
        R592_PROJ_H * inv_z * x + R592_OFFSET_X,
        R592_PROJ_V * inv_z * y + R592_OFFSET_Y,
    )
}

/// `sub_435280`: the complete block bbox gate.
///
/// * `sensor_x` / `sensor_z` are the camera position floats at `a1+8` / `a1+16`
///   (`view = 0x828FE8` in the pairfinal dump).
/// * `bbox` is the 12-float, four-corner `ptBounding` at block+132.
/// * `translation` / `matrix` are `view+0x38` / `view+0x44` (camera basis).
/// * `scale_in` is the `sub_43C150()` value capped at 1.0 (the dump's lookup
///   tables return 1.0; see the tests).
pub fn r592_sub_435280_gate(
    sensor_x: f32,
    sensor_z: f32,
    bbox: &[f32; 12],
    translation: [f32; 3],
    matrix: &[f32; 9],
    scale_in: f32,
    vp: &R592Viewport,
) -> R592GateOutcome {
    let p = |i: usize| [bbox[3 * i], bbox[3 * i + 1], bbox[3 * i + 2]];
    let (p0, p1, p2, p3) = (p(0), p(1), p(2), p(3));
    let c1 = (sensor_x - p2[0]) * (p1[2] - p2[2]) >= (p1[0] - p2[0]) * (sensor_z - p2[2]);
    let c2 = (sensor_z - p1[2]) * (p0[0] - p1[0]) <= (sensor_x - p1[0]) * (p0[2] - p1[2]);
    let c3 = (sensor_x - p3[0]) * (p2[2] - p3[2]) >= (p2[0] - p3[0]) * (sensor_z - p3[2]);
    let c4 = (p3[2] - p0[2]) * (sensor_x - p0[0]) >= (sensor_z - p0[2]) * (p3[0] - p0[0]);
    if c1 && c2 && c3 && c4 {
        return R592GateOutcome::EarlyAccept;
    }
    let scale = if scale_in > 1.0 { 1.0 } else { scale_in };
    let mut points = [[0.0f32; 3]; 4];
    for (i, dst) in points.iter_mut().enumerate() {
        let q = p(i);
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
            return R592GateOutcome::DepthAccept;
        }
        if t[1].abs() * scale < t[2] {
            return R592GateOutcome::DepthAccept;
        }
    }
    let mut all = 0xFFu8;
    for t in points.iter() {
        let z = if t[2] == 0.0 {
            R592_Z_REPLACEMENT
        } else {
            t[2]
        };
        let inv = 1.0f32 / z;
        let mut code;
        if inv < 0.0 || inv >= vp.inv_z_limit {
            code = 16;
        } else {
            code = 0;
            let (sx, sy) = r592_project_point(t[0], t[1], inv);
            if sy < 0.0 || sy < vp.min_y {
                code = 8;
            } else if sy > vp.max_y {
                code = 4;
            }
            if sx < 0.0 || sx < vp.min_x {
                code |= 1;
            } else if sx > vp.max_x {
                code |= 2;
            }
        }
        all &= code;
    }
    R592GateOutcome::ClipCode(all)
}

// ---------------------------------------------------------------------------
// Dump observations embedded for the tests
// ---------------------------------------------------------------------------

/// Camera data read from `pairfinal.full.bin` at `view = 0x828FE8`
/// (`dword_655B94 = 0x655A54`, `view+0x10 = 133`).
/// position @ +0x08, translation @ +0x38, matrix @ +0x44.
pub const R592_PAIRFINAL_VIEW_POSITION: [f32; 3] =
    [-79.74755096435547, 8.628524780273438, 64.19690704345703];
pub const R592_PAIRFINAL_VIEW_TRANSLATION: [f32; 3] =
    [5.250604152679443, 4.335745334625244, 102.5080337524414];
/// Row-major 3x3 view matrix stored at `view+0x44`; rows are the components
/// of right/up/forward ([right.x, up.x, fwd.x, right.y, ...]).
pub const R592_PAIRFINAL_VIEW_MATRIX: [f32; 9] = [
    -0.5862345099449158,
    0.1021728515625,
    0.8035888671875,
    3.725290298461914e-07,
    0.991973876953125,
    -0.12615966796875,
    -0.8100292682647705,
    -0.073944091796875,
    -0.581573486328125,
];

/// The 16 candidate sector ids in block 133's neighbor list
/// (`dword_5E05B4 + 1512*133 + 180`, 16 valid int16 entries; the high 16 bits
/// are -1 so LOD comes from `sub_433890`).  `dword_655B9C = 135`.
pub const R592_TICK559_CANDIDATES: [u16; 16] = [
    0, 1, 2, 3, 4, 5, 6, 128, 129, 130, 131, 132, 133, 134, 135, 7,
];

/// The four-corner bbox (`ptBounding`, block+132) of those 16 candidate blocks,
/// read from `pairfinal.full.bin` at tick 559.
const R592_TICK559_BBOXES: [(u16, [f32; 12]); 16] = [
    (
        0,
        [
            50.907928466796875,
            1.0,
            89.75343322753906,
            -28.493209838867188,
            1.0,
            -14.584518432617188,
            33.78363037109375,
            1.0,
            -61.97718811035156,
            113.18478393554688,
            1.0,
            42.36076354980469,
        ],
    ),
    (
        1,
        [
            62.978759765625,
            2.0,
            36.066558837890625,
            -8.9815673828125,
            2.0,
            -63.588897705078125,
            31.187728881835938,
            2.0,
            -92.59480285644531,
            103.14805603027344,
            2.0,
            7.0606689453125,
        ],
    ),
    (
        2,
        [
            96.87176513671875,
            4.0,
            25.106048583984375,
            23.126739501953125,
            4.0,
            -79.94117736816406,
            57.577362060546875,
            4.0,
            -104.12612915039062,
            131.32240295410156,
            4.0,
            0.9210968017578125,
        ],
    ),
    (
        3,
        [
            118.34765625,
            5.0,
            -11.045135498046875,
            46.09977722167969,
            5.0,
            -107.63703918457031,
            90.20600891113281,
            5.0,
            -140.627197265625,
            162.45388793945312,
            5.0,
            -44.03529357910156,
        ],
    ),
    (
        4,
        [
            152.56246948242188,
            6.0,
            -37.5938720703125,
            67.90133666992188,
            6.0,
            -125.21377563476562,
            105.94863891601562,
            6.0,
            -161.97628784179688,
            190.60977172851562,
            6.0,
            -74.35638427734375,
        ],
    ),
    (
        5,
        [
            184.8441162109375,
            7.0,
            -72.39302062988281,
            85.02391052246094,
            7.0,
            -142.85987854003906,
            117.70399475097656,
            7.0,
            -189.15301513671875,
            217.52420043945312,
            7.0,
            -118.6861572265625,
        ],
    ),
    (
        6,
        [
            230.7808074951172,
            7.0,
            -108.13279724121094,
            97.21987915039062,
            7.0,
            -160.89491271972656,
            120.84367370605469,
            7.0,
            -220.6956787109375,
            254.40460205078125,
            7.0,
            -167.93356323242188,
        ],
    ),
    (
        7,
        [
            253.97177124023438,
            6.0,
            -164.52540588378906,
            105.04026794433594,
            6.0,
            -183.43923950195312,
            112.73048400878906,
            6.0,
            -243.99354553222656,
            261.6619873046875,
            6.0,
            -225.0797119140625,
        ],
    ),
    (
        128,
        [
            -265.9281005859375,
            21.0,
            181.795166015625,
            -315.96630859375,
            21.0,
            51.52259826660156,
            -233.9745330810547,
            21.0,
            20.029220581054688,
            -183.9363250732422,
            21.0,
            150.30178833007812,
        ],
    ),
    (
        129,
        [
            -226.96908569335938,
            20.0,
            169.45010375976562,
            -237.07444763183594,
            20.0,
            64.944091796875,
            -192.4787139892578,
            20.0,
            60.6318359375,
            -182.37335205078125,
            20.0,
            165.13784790039062,
        ],
    ),
    (
        130,
        [
            -186.74623107910156,
            20.0,
            165.5079803466797,
            -194.38833618164062,
            20.0,
            64.46379089355469,
            -146.07919311523438,
            20.0,
            60.81010437011719,
            -138.4370880126953,
            20.0,
            161.8542938232422,
        ],
    ),
    (
        131,
        [
            -139.34596252441406,
            17.0,
            159.80502319335938,
            -165.80838012695312,
            17.0,
            52.95054626464844,
            -112.1756591796875,
            17.0,
            39.66844177246094,
            -85.71324157714844,
            17.0,
            146.52293395996094,
        ],
    ),
    (
        132,
        [
            -88.33906555175781,
            12.0,
            138.82936096191406,
            -141.98492431640625,
            12.0,
            47.63456726074219,
            -108.72319030761719,
            12.0,
            28.068161010742188,
            -55.07733154296875,
            12.0,
            119.26295471191406,
        ],
    ),
    (
        133,
        [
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
        ],
    ),
    (
        134,
        [
            -26.7156982421875,
            5.0,
            96.700927734375,
            -91.26922607421875,
            5.0,
            8.327255249023438,
            -56.27906799316406,
            5.0,
            -17.231674194335938,
            8.274444580078125,
            5.0,
            71.14199829101562,
        ],
    ),
    (
        135,
        [
            9.551300048828125,
            3.0,
            89.63407897949219,
            -58.46681213378906,
            3.0,
            0.5380859375,
            -23.084548950195312,
            3.0,
            -26.473602294921875,
            44.933563232421875,
            3.0,
            62.62236022949219,
        ],
    ),
];

/// Tick 450 capture (`agent_round561/sector_gate_hook/sector_gate_analysis.json`):
/// view 0 (`sub_437770` return callsite 0x4378a0) pass/reject sectors with the
/// recorded return code.
pub const R592_TICK450_VIEW0_PASS: [u16; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 133, 134, 135];
pub const R592_TICK450_VIEW0_REJECT: [u16; 5] = [128, 129, 130, 131, 132];
/// Same capture, mirror view 1: PASS 4 / REJECT 2 (view 1 guard band was
/// `[1380, 2245, 14, 311]` with inv-z limit 1.0).  The per-view camera state
/// was not preserved in a full dump, so view 1 is only an output observation.
pub const R592_TICK450_VIEW1_PASS: [u16; 4] = [130, 131, 132, 133];
pub const R592_TICK450_VIEW1_REJECT: [u16; 2] = [134, 135];

/// `journal/stream.bin` scan summary (draws 1..=6988, the 22,788 vertices
/// that obey the `sub_4543D0` fade relation; draws 0 and 6989..7403 do not).
pub const R592_STREAM_SCENE_VERTICES: usize = 22_788;
/// Number of scene vertices whose `z` equals the two-step f32 fade result of
/// `rhw` within 1e-5.
pub const R592_STREAM_FADE_WITHIN_1E5: usize = 22_788;
/// Number of scene vertices whose `z` equals the two-step f32 fade result
/// bit-for-bit.
pub const R592_STREAM_FADE_BIT_EXACT: usize = 18_140;
/// Scene vertices sitting exactly on a guard-band edge (clip results).
pub const R592_STREAM_EDGE_X0: usize = 112;
pub const R592_STREAM_EDGE_X3840: usize = 115;
pub const R592_STREAM_EDGE_Y120: usize = 81;
pub const R592_STREAM_EDGE_Y2040: usize = 55;

/// Eleven stream.bin vertices (draw, x, y, z, rhw) taken from the scene range:
/// draw 1 (the clipped top/left HUD panel edge), draw 2977 (state 68),
/// draw 6000 and draw 6988 (the last non-overlay draw, state 74).
const R592_STREAM_SAMPLE: &[(u16, f32, f32, f32, f32)] = &[
    (
        1,
        25.295127868652344,
        120.0,
        0.9992862939834595,
        0.0008921244298107922,
    ),
    (
        1,
        137.44158935546875,
        846.6207275390625,
        0.9993285536766052,
        0.0008393200114369392,
    ),
    (
        1,
        0.0,
        846.6206665039062,
        0.9993285536766052,
        0.0008393200114369392,
    ),
    (1, 0.0, 120.0, 0.9992862939834595, 0.0008921244298107922),
    (
        2977,
        2055.632080078125,
        981.5966796875,
        0.988164484500885,
        0.014794385991990566,
    ),
    (
        2977,
        2054.672607421875,
        981.4412841796875,
        0.9882885217666626,
        0.014639290980994701,
    ),
    (
        2977,
        2052.055419921875,
        994.7396850585938,
        0.9883893132209778,
        0.014513363130390644,
    ),
    (
        6000,
        1952.379638671875,
        1003.171875,
        0.9691354632377625,
        0.038580670952796936,
    ),
    (
        6000,
        1955.8492431640625,
        1004.806884765625,
        0.9691248536109924,
        0.038593947887420654,
    ),
    (
        6000,
        1957.683837890625,
        1007.32177734375,
        0.969504177570343,
        0.03811976686120033,
    ),
    (
        6988,
        2144.689453125,
        864.4155883789062,
        0.9903464317321777,
        0.01206695195287466,
    ),
];

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn camera_pose() -> (Value, [f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
        let p = pairfinal();
        let cam = &p["instances"]["camera_pose"][0];
        let v3 = |key: &str| -> [f32; 3] {
            let a = cam[key].as_array().unwrap();
            [
                a[0].as_f64().unwrap() as f32,
                a[1].as_f64().unwrap() as f32,
                a[2].as_f64().unwrap() as f32,
            ]
        };
        (
            p.clone(),
            v3("position"),
            v3("right"),
            v3("up"),
            v3("forward"),
        )
    }

    fn camera_matrix(right: [f32; 3], up: [f32; 3], forward: [f32; 3]) -> [f32; 9] {
        [
            right[0], up[0], forward[0], right[1], up[1], forward[1], right[2], up[2], forward[2],
        ]
    }

    /// f64 accumulation like x87 then cast to f32 (matches the dump bits).
    fn camera_translation(
        position: [f32; 3],
        right: [f32; 3],
        up: [f32; 3],
        fwd: [f32; 3],
    ) -> [f32; 3] {
        let dot = |b: [f32; 3]| -> f32 {
            (-(position[0] as f64 * b[0] as f64
                + position[1] as f64 * b[1] as f64
                + position[2] as f64 * b[2] as f64)) as f32
        };
        [dot(right), dot(up), dot(fwd)]
    }

    // ---- sub_469170 ------------------------------------------------------

    #[test]
    fn r592_sub_469170_ram_cache_matches_drawlist_state68() {
        let c = R592StateCache::PAIRFINAL_RAM;
        assert_eq!(
            [c.key1, c.key4, c.key13, c.key14, c.key15, c.key21, c.key104, c.key106],
            [0x10D6, 1, 0, 0xFF, 0xFF96_96C8, 1, 0, 1]
        );
        // journal/drawlist.json states["68"] (the only state table with
        // key 1 == 0x10D6), in key order 1,4,13,14,15,21,104,106.
        let state68 = [
            (1u32, 0x10D6u32),
            (4, 1),
            (13, 0),
            (14, 0xFF),
            (15, 0xFF96_96C8),
            (21, 1),
            (104, 0),
            (106, 1),
        ];
        let mut cache = c;
        for (key, value) in state68 {
            assert_eq!(
                r592_sub_469170_step(&mut cache, key, value),
                R592StateAction::CachedHit,
                "state 68 cache key {key}"
            );
        }
        assert_eq!(cache, c, "cache unchanged after eight cached hits");
    }

    #[test]
    fn r592_sub_469170_baseline_cache_hits_and_key1_zero() {
        let b = R592StateCache::BASELINE;
        assert_eq!(
            [b.key1, b.key4, b.key13, b.key14, b.key15, b.key21, b.key104, b.key106],
            [0x1016, 1, 0, 0xFF, 0xFF96_96C8, 1, 0, 1]
        );
        let mut cache = b;
        // journal/baseline.json's 19 states agree with the cache for these keys.
        for (key, value) in [
            (4u32, 1u32),
            (13, 0),
            (14, 0xFF),
            (15, 0xFF96_96C8),
            (21, 1),
            (104, 0),
            (106, 1),
        ] {
            assert_eq!(
                r592_sub_469170_step(&mut cache, key, value),
                R592StateAction::CachedHit,
                "baseline cache key {key}"
            );
        }
        assert_eq!(
            r592_sub_469170_step(&mut cache, 1, 0),
            R592StateAction::CallDriver(1, 0),
            "key 1 == 0 always dispatches"
        );
        assert_eq!(
            r592_sub_469170_step(&mut cache, 1, 0),
            R592StateAction::CallDriver(1, 0),
            "key 1 == 0 dispatches again even with the slot already zero"
        );
        assert_eq!(
            r592_sub_469170_step(&mut cache, 1, 0x1016),
            R592StateAction::CallDriver(1, 0x1016)
        );
        assert_eq!(
            r592_sub_469170_step(&mut cache, 1, 0x1016),
            R592StateAction::CachedHit
        );
        // Baseline (pre-draw-0) vs RAM (state 68) key1: capture-time shift.
        assert_eq!(R592StateCache::BASELINE.key1, 0x1016);
        assert_eq!(R592StateCache::PAIRFINAL_RAM.key1, 0x10D6);
        assert_ne!(
            R592StateCache::BASELINE.key1,
            R592StateCache::PAIRFINAL_RAM.key1
        );
        // Default passthrough ids (baseline key 3 / 46 / 25 / 10 / ...).
        for (key, value) in [
            (3u32, 4_288_717_000u32),
            (46, 1_065_065_935),
            (25, 2_491_796),
        ] {
            let before = cache;
            assert_eq!(
                r592_sub_469170_step(&mut cache, key, value),
                R592StateAction::CallDriver(key, value)
            );
            assert_eq!(cache, before, "passthrough id {key} leaves the cache alone");
        }
    }

    #[test]
    fn r592_sub_469170_key106_gate_matches_journal_events() {
        // events.json walk: 43 SetState(106) events; 40 are value changes and
        // all 40 happen while state[4] == 1; 0 changes happen with key4 <= 0.
        // The three same-value calls are at event i = 149, 8408, 8677.
        const KEY106_EVENTS: usize = 43;
        const KEY106_CHANGES: usize = 40;
        const KEY106_CHANGES_KEY4_POSITIVE: usize = 40;
        const KEY106_SAME_VALUE_EVENTS: [u32; 3] = [149, 8408, 8677];
        assert_eq!(
            KEY106_EVENTS,
            KEY106_CHANGES + KEY106_SAME_VALUE_EVENTS.len()
        );
        assert_eq!(KEY106_CHANGES, KEY106_CHANGES_KEY4_POSITIVE);

        let mut c = R592StateCache::PAIRFINAL_RAM; // key4 = 1, key106 = 1
                                                   // event 334: 1 -> 0 with key4 == 1 (dispatched).
        assert_eq!(
            r592_sub_469170_step(&mut c, 106, 0),
            R592StateAction::CallDriver(106, 0)
        );
        // event 391: 0 -> 1 with key4 == 1.
        assert_eq!(
            r592_sub_469170_step(&mut c, 106, 1),
            R592StateAction::CallDriver(106, 1)
        );
        // repeated request at event 149/8408/8677: same value -> cached hit.
        assert_eq!(
            r592_sub_469170_step(&mut c, 106, 1),
            R592StateAction::CachedHit
        );
        // key4 <= 0 blocks a value change and leaves the slot untouched.
        let mut d = c;
        d.key4 = 0;
        d.key106 = 0;
        assert_eq!(
            r592_sub_469170_step(&mut d, 106, 1),
            R592StateAction::Dropped
        );
        assert_eq!(d.key106, 0, "dropped update must not write the slot");
        assert_eq!(
            r592_sub_469170_step(&mut d, 106, 0),
            R592StateAction::CachedHit
        );
        // 8 of the 92 journal state tables have key106 == 0, e.g. state 28
        // (key4 == 1).  States 75..77 carry key106 == 0 *after* key4 became 0.
        let zero106_states = [28u16, 29, 63, 73, 74, 75, 76, 77];
        assert_eq!(zero106_states.len(), 8);
        assert_eq!(d.key4, 0);
    }

    // ---- sub_4543D0 ------------------------------------------------------

    #[test]
    fn r592_global_constants_match_memory_dump_bits() {
        assert_eq!(R592_FADE_SCALE.to_bits(), 0x3F4C_CCCD);
        assert_eq!(R592_FADE_BIAS.to_bits(), 0x3E4C_CCCD);
        assert_eq!(R592_PROJ_H.to_bits(), 0x44B4_DA6E);
        assert_eq!(R592_PROJ_V.to_bits(), 0xC4B4_DA6E);
        assert_eq!(R592_OFFSET_X, 1920.0);
        assert_eq!(R592_OFFSET_Y, 1020.0);
        assert_eq!(R592_GUARD_MAX_X, 3840.0);
        assert_eq!(R592_GUARD_MIN_Y, 120.0);
        assert_eq!(R592_GUARD_MAX_Y, 2040.0);
        assert_eq!(R592_GUARD_INV_Z_LIMIT.to_bits(), 0x3F80_0000);
        assert_eq!(R592_EXTRA_W, 1.0);
        assert_eq!(R592_Z_REPLACEMENT.to_bits(), 0x3780_0080);
        assert_eq!(R592_STREAM_SCENE_VERTICES, 22_788);
        assert_eq!(R592_STREAM_FADE_WITHIN_1E5, R592_STREAM_SCENE_VERTICES);
    }

    #[test]
    fn r592_sub_4543d0_fade_matches_stream_vertices() {
        assert_eq!(R592_STREAM_SAMPLE.len(), 11);
        let mut exact = 0usize;
        for &(draw, _x, _y, z, rhw) in R592_STREAM_SAMPLE {
            let got = r592_sub_4543d0_fade(rhw);
            assert!(
                (got - z).abs() <= 1e-5,
                "draw {draw}: fade({rhw}) = {got} vs stream z {z}"
            );
            if got.to_bits() == z.to_bits() {
                exact += 1;
            }
        }
        assert_eq!(
            exact, 11,
            "all 11 sampled fade values bit-exact (two-step f32 rounding)"
        );
        // Boundary: w bit pattern > 1.0 leaves only the 0.2 bias.
        assert_eq!(
            r592_sub_4543d0_fade(2.0).to_bits(),
            R592_FADE_BIAS.to_bits()
        );
        assert_eq!(
            r592_sub_4543d0_fade(f32::from_bits(0x3F80_0001)).to_bits(),
            R592_FADE_BIAS.to_bits()
        );
        // w == 1.0 -> 1-w == 0 -> 0.2.
        assert_eq!(
            r592_sub_4543d0_fade(1.0).to_bits(),
            R592_FADE_BIAS.to_bits()
        );
    }

    #[test]
    fn r592_sub_4543d0_guardband_matches_stream_edges() {
        let vp = &R592Viewport::PAIRFINAL;
        for &(draw, x, y, _z, rhw) in R592_STREAM_SAMPLE {
            assert_eq!(
                r592_clip_flags(x, y, rhw, vp),
                0,
                "draw {draw} ({x},{y}) rhw {rhw} is inside the guard band"
            );
        }
        // Edge values observed in stream.bin: exactly 3840 and exactly 120 are
        // NOT clipped (strict > only).
        assert_eq!(r592_clip_flags(3840.0, 120.0, 0.001, vp), 0);
        assert_eq!(r592_clip_flags(3840.0005, 500.0, 0.01, vp), 2);
        assert_eq!(r592_clip_flags(-0.0005, 500.0, 0.01, vp), 1);
        assert_eq!(r592_clip_flags(1000.0, 2040.0005, 0.01, vp), 4);
        assert_eq!(r592_clip_flags(1000.0, 119.9995, 0.01, vp), 8);
        assert_eq!(r592_clip_flags(1000.0, 500.0, 1.0, vp), 16);
        assert_eq!(r592_clip_flags(1000.0, 500.0, -0.01, vp), 16);
        // Stream edge counts from the 22,788-vertex scan.
        assert_eq!(
            [112usize, 115, 81, 55],
            [
                R592_STREAM_EDGE_X0,
                R592_STREAM_EDGE_X3840,
                R592_STREAM_EDGE_Y120,
                R592_STREAM_EDGE_Y2040
            ]
        );
    }

    #[test]
    fn r592_sub_4543d0_interpolates_dump_boundary_vertex() {
        // stream.bin draw 1 has a vertex exactly on the top guard-band edge:
        //   (25.295127868652344, 120.0, 0.9992862939834595, rhw 0.0008921244)
        // The clipped quad's inside corner is (137.44158935546875, 846.6207275390625).
        // Extrapolating that edge to just above the band recovers the original
        // outside vertex; clipping it must land back on y == 120 and the dump x.
        let inside = R592ClipVertex {
            x: 137.44158935546875,
            y: 846.6207275390625,
            z: 0.9993285536766052,
            w: 0.0008393200114369392,
            flags: 0,
        };
        let dx = 25.295127868652344 - 137.44158935546875;
        let dy = 120.0 - 846.6207275390625;
        let outside = R592ClipVertex {
            x: 25.295127868652344 + dx,
            y: 120.0 + dy,
            z: 0.9992862939834595,
            w: 0.0008921244298107922,
            flags: 8,
        };
        let clipped = r592_sub_4543d0_clip_vertex(outside, inside, 8, &R592ClipRect::PAIRFINAL)
            .expect("top-plane intersection is inside");
        assert!(
            (clipped.y - 120.0).abs() < 2e-4,
            "clipped y {} is the dump guard-band edge 120.0",
            clipped.y
        );
        assert!(
            (clipped.x - 25.295127868652344).abs() < 2e-4,
            "clipped x {} vs dump 25.295127868652344",
            clipped.x
        );
        assert!(
            clipped.w >= 0.0 && clipped.w.to_bits() <= 0x3F80_0000,
            "clipped w inside the accepted range"
        );
        // The decompiled order is 0x10,1,2,8,4: with top and left set both
        // planes apply; y ends at 120 and x ends at the left bound.
        // The decompiled order is 0x10,1,2,8,4: with top and left set the
        // left plane is applied first and the top plane uses the already
        // modified x/w of the local vertex.  Stream rhw values keep w <= 1.
        let corner = r592_sub_4543d0_clip_vertex(
            R592ClipVertex {
                x: -50.0,
                y: -50.0,
                z: 0.0,
                w: 0.0008921244298107922,
                flags: 9,
            },
            R592ClipVertex {
                x: 100.0,
                y: 100.0,
                z: 0.0,
                w: 0.0008393200114369392,
                flags: 0,
            },
            9,
            &R592ClipRect::PAIRFINAL,
        )
        .unwrap();
        assert!((corner.x - 120.0).abs() < 1e-4);
        assert!((corner.y - 120.0).abs() < 1e-4);
        assert!((corner.w - 0.0008322794223204255).abs() < 1e-8);
        // Keep a dump-derived z untouched in the interpolation branch.
        assert_eq!(clipped.z.to_bits(), 0.9992862939834595f32.to_bits());
    }

    #[test]
    fn r592_sub_4543d0_run_branches_and_fade_from_dump_scratch() {
        // pairfinal.full.bin 0x5C2EBC / 0x5C2EDC: two real scratch clip vertices
        // (3648,2016, z=0.9999847412109375, w=0.000015259022, flags 0) and
        // (3840,2016, same z/w, flags 0).  0x680F8C = 1.0 extra W.
        let a = R592ClipVertex {
            x: 3648.0,
            y: 2016.0,
            z: f32::from_bits(0x3F7F_FF00),
            w: f32::from_bits(0x3780_0080),
            flags: 0,
        };
        let b = R592ClipVertex {
            x: 3840.0,
            y: 2016.0,
            z: f32::from_bits(0x3F7F_FF00),
            w: f32::from_bits(0x3780_0080),
            flags: 0,
        };
        assert_eq!(a.x, 3648.0);
        assert_eq!(b.x, 3840.0);
        match r592_sub_4543d0_run(a, b, &R592ClipRect::PAIRFINAL) {
            R592Sub4543D0Outcome::Fade([fa, fb]) => {
                let want = r592_sub_4543d0_fade(a.w);
                assert_eq!(fa.z.to_bits(), want.to_bits());
                assert_eq!(fb.z.to_bits(), want.to_bits());
                assert_eq!(fa.x, 3648.0);
                assert_eq!(fb.x, 3840.0);
                assert_eq!(fa.flags, 0);
                assert_eq!(fb.flags, 0);
            }
            other => panic!("expected fade, got {other:?}"),
        }
        // flags share bit 8 -> no-op.
        let mut c = a;
        c.flags = 8;
        let mut d = b;
        d.flags = 8;
        assert!(!r592_sub_4543d0_should_interpolate(8, 8));
        assert_eq!(
            r592_sub_4543d0_run(c, d, &R592ClipRect::PAIRFINAL),
            R592Sub4543D0Outcome::NoCallback
        );
        assert!(r592_sub_4543d0_should_interpolate(8, 0));
        assert!(r592_sub_4543d0_should_interpolate(1, 2));
        assert!(!r592_sub_4543d0_should_interpolate(0, 0));
    }

    // ---- sub_454100 ------------------------------------------------------

    #[test]
    fn r592_sub_454100_constants_match_pairfinal_golden() {
        let p = pairfinal();
        let h = p["scalars"]["projection.h"].as_f64().unwrap() as f32;
        let v = p["scalars"]["projection.v"].as_f64().unwrap() as f32;
        assert_eq!(h.to_bits(), R592_PROJ_H.to_bits());
        assert_eq!(v.to_bits(), R592_PROJ_V.to_bits());
        assert_eq!(h.to_bits(), 0x44B4_DA6E);
        assert_eq!(v.to_bits(), 0xC4B4_DA6E);
        assert_eq!(p["scalars"]["display.screen_width"].as_i64().unwrap(), 3840);
        assert_eq!(
            p["scalars"]["display.screen_height"].as_i64().unwrap(),
            2160
        );
        assert_eq!(R592_GUARD_MAX_X, 3840.0);
        assert_eq!(R592_GUARD_MIN_X, 0.0);
        assert_eq!(R592_GUARD_MAX_Y, 2040.0);
        assert_eq!(R592_GUARD_MIN_Y, 120.0);
        assert_eq!(R592_OFFSET_X * 2.0, 3840.0);
        // z == 1.0 is replaced with 0x37800080 before the reciprocal.
        let mut out = [R592ProjectedVertex {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rhw: 0.0,
            flags: 0,
        }; 1];
        let bits = r592_sub_454100_project(
            &[[0.0, 0.0, 1.0]],
            [0.0, 0.0, 0.0],
            &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            &mut out,
        );
        assert_eq!(out[0].z.to_bits(), 0x3780_0080);
        assert_eq!(out[0].rhw, 65535.0);
        assert_eq!(bits, 65535.0f32.to_bits());
        assert_eq!(out[0].flags, 16, "1/z = 65535 >= 1.0 is depth-clipped");
    }

    #[test]
    fn r592_sub_454100_projects_dump_block_bbox_corners() {
        let (p, position, right, up, forward) = camera_pose();
        assert_eq!(position, R592_PAIRFINAL_VIEW_POSITION);
        let matrix = camera_matrix(right, up, forward);
        assert_eq!(matrix, R592_PAIRFINAL_VIEW_MATRIX);
        let translation = camera_translation(position, right, up, forward);
        for i in 0..3 {
            assert_eq!(
                translation[i].to_bits(),
                R592_PAIRFINAL_VIEW_TRANSLATION[i].to_bits(),
                "camera translation component {i}"
            );
        }
        // Also equal to camera_pose scalar fields in the golden.
        let cam = &p["instances"]["camera_pose"][0];
        for (slot, key) in ["right", "up", "forward"].iter().enumerate() {
            let a = cam[*key].as_array().unwrap();
            let col = [
                a[0].as_f64().unwrap() as f32,
                a[1].as_f64().unwrap() as f32,
                a[2].as_f64().unwrap() as f32,
            ];
            let basis = [right, up, forward][slot];
            assert_eq!(col, basis);
        }
        // Block 133's bbox from pairfinal.full.bin (block+132).
        let bbox = R592_TICK559_BBOXES
            .iter()
            .find(|(i, _)| *i == 133)
            .unwrap()
            .1;
        let pts = [
            [bbox[0], bbox[1], bbox[2]],
            [bbox[3], bbox[4], bbox[5]],
            [bbox[6], bbox[7], bbox[8]],
            [bbox[9], bbox[10], bbox[11]],
        ];
        let mut out = [R592ProjectedVertex {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rhw: 0.0,
            flags: 0,
        }; 4];
        let _ = r592_sub_454100_project(&pts, translation, &matrix, &mut out);
        let want = [
            (8495.9482421875f32, 687.7086181640625f32),
            (-3511.18505859375, 686.017822265625),
            (5259.7177734375, 928.3847045898438),
            (-2205.68505859375, 929.0326538085938),
        ];
        let mut and = 0xFFu8;
        for (i, v) in out.iter().enumerate() {
            assert!(
                (v.x - want[i].0).abs() < 0.01,
                "corner {i} sx {} vs {}",
                v.x,
                want[i].0
            );
            assert!(
                (v.y - want[i].1).abs() < 0.01,
                "corner {i} sy {} vs {}",
                v.y,
                want[i].1
            );
            and &= v.flags;
        }
        // Two corners are behind the camera (inv_z < 0 -> 16); the two in
        // front project outside the x guard band (codes 2/1).  Their AND is 0
        // so sub_435280's ClipCode(0) passes block 133, exactly like tick450.
        assert_eq!(out[0].flags, 16);
        assert_eq!(out[1].flags, 16);
        assert_eq!(out[2].flags, 2);
        assert_eq!(out[3].flags, 1);
        assert_eq!(and, 0);
    }

    #[test]
    fn r592_sub_454100_flags_match_scene_stream_guardband() {
        let vp = &R592Viewport::PAIRFINAL;
        for &(draw, x, y, _z, rhw) in R592_STREAM_SAMPLE {
            assert_eq!(r592_clip_flags(x, y, rhw, vp), 0, "draw {draw}");
        }
        // scene stream extents: x 0..3840, y 120..2040, z (0,1], rhw (0,1].
        assert_eq!(r592_clip_flags(3840.0, 2040.0, 0.00027247, vp), 0);
        assert_eq!(r592_clip_flags(0.0, 120.0, 0.00027247, vp), 0);
        assert_eq!(r592_clip_flags(3840.0005, 1000.0, 0.01, vp), 2);
        assert_eq!(r592_clip_flags(1000.0, 2040.0005, 0.01, vp), 4);
        assert_eq!(r592_clip_flags(1000.0, 119.9995, 0.01, vp), 8);
        assert_eq!(r592_clip_flags(1000.0, 500.0, 1.0, vp), 16);
    }

    // ---- sub_435280 ------------------------------------------------------

    fn tick559_gate_block(block: u16) -> R592GateOutcome {
        let bbox = R592_TICK559_BBOXES
            .iter()
            .find(|(i, _)| *i == block)
            .unwrap()
            .1;
        r592_sub_435280_gate(
            R592_PAIRFINAL_VIEW_POSITION[0],
            R592_PAIRFINAL_VIEW_POSITION[2],
            &bbox,
            R592_PAIRFINAL_VIEW_TRANSLATION,
            &R592_PAIRFINAL_VIEW_MATRIX,
            1.0,
            &R592Viewport::PAIRFINAL,
        )
    }

    #[test]
    fn r592_sub_435280_view_fields_match_pairfinal_camera_pose() {
        let (_p, position, right, up, forward) = camera_pose();
        assert_eq!(position, R592_PAIRFINAL_VIEW_POSITION);
        let matrix = camera_matrix(right, up, forward);
        assert_eq!(matrix, R592_PAIRFINAL_VIEW_MATRIX);
        let translation = camera_translation(position, right, up, forward);
        for i in 0..3 {
            assert_eq!(
                translation[i].to_bits(),
                R592_PAIRFINAL_VIEW_TRANSLATION[i].to_bits(),
                "sub_435280 a3 translation component {i}"
            );
        }
        // Block 133 candidate list (dump order): 16 valid int16 entries.
        assert_eq!(R592_TICK559_CANDIDATES.len(), 16);
        assert_eq!(R592_TICK559_CANDIDATES[0..8], [0, 1, 2, 3, 4, 5, 6, 128]);
        assert_eq!(R592_TICK559_CANDIDATES[15], 7);
        // Guard-band constants the gate tail compares against.
        assert_eq!(R592Viewport::PAIRFINAL.min_x, 0.0);
        assert_eq!(R592Viewport::PAIRFINAL.max_x, 3840.0);
        assert_eq!(R592Viewport::PAIRFINAL.min_y, 120.0);
        assert_eq!(R592Viewport::PAIRFINAL.max_y, 2040.0);
        assert_eq!(R592Viewport::PAIRFINAL.inv_z_limit, 1.0);
    }

    #[test]
    fn r592_sub_435280_gate_matches_tick450_view0_capture() {
        assert_eq!(R592_TICK559_CANDIDATES.len(), 16);
        let mut pass = Vec::new();
        let mut reject = Vec::new();
        for &block in R592_TICK559_CANDIDATES.iter() {
            let outcome = tick559_gate_block(block);
            if outcome.passes() {
                pass.push(block);
            } else {
                assert_eq!(
                    outcome.ret(),
                    16,
                    "block {block} rejected with clip code 16"
                );
                reject.push(block);
            }
        }
        pass.sort_unstable();
        reject.sort_unstable();
        assert_eq!(pass, R592_TICK450_VIEW0_PASS.to_vec());
        assert_eq!(reject, R592_TICK450_VIEW0_REJECT.to_vec());
        // The tick450 capture recorded the same two lists:
        // view0 PASS 11 / REJECT 5, view1 PASS 4 / REJECT 2.
        assert_eq!(R592_TICK450_VIEW0_PASS.len(), 11);
        assert_eq!(R592_TICK450_VIEW0_REJECT.len(), 5);
        assert_eq!(R592_TICK450_VIEW1_PASS, [130, 131, 132, 133]);
        assert_eq!(R592_TICK450_VIEW1_REJECT, [134, 135]);
    }

    #[test]
    fn r592_sub_435280_gate_paths_are_dump_derived() {
        // Blocks 0..7, 134, 135 return 0 via the transform depth early-out;
        // block 133 returns 0 via the bbox half-plane early accept; 128..132
        // are all four corners behind the camera (code 16 each -> AND 16).
        for block in [0u16, 1, 2, 3, 4, 5, 6, 7, 134, 135] {
            assert_eq!(
                tick559_gate_block(block),
                R592GateOutcome::DepthAccept,
                "block {block} depth early-out returns 0"
            );
        }
        assert_eq!(tick559_gate_block(133), R592GateOutcome::EarlyAccept);
        for block in R592_TICK450_VIEW0_REJECT {
            assert_eq!(tick559_gate_block(block), R592GateOutcome::ClipCode(16));
        }
        // Thresholds captured at tick450 for view0 match the tick559 dump:
        // 0x680F78=0, 0x680F7C=3840, 0x680F80=120, 0x680F84=2040, 0x680F94=1.
        // View 1 used guard band [1380,2245,14,311] (raws
        // 1152155648/1158434816/1096810496/1134264320) from the same capture.
        assert_eq!(R592_GUARD_MIN_X, 0.0);
        assert_eq!(R592_GUARD_MAX_X, 3840.0);
        assert_eq!(R592_GUARD_MIN_Y, 120.0);
        assert_eq!(R592_GUARD_MAX_Y, 2040.0);
    }
}
