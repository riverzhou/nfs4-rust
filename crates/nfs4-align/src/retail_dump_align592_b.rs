//! Round 592 Wave 1-B: dump-numeric alignment of five clipping / road-query
//! helpers of the retail 4.50 binary.
//!
//! Evidence baseline: `build/rdc/pairfinal.full.bin` (sparse 877,256,704-byte
//! memory image; image base 0x0040_0000), tick 559 (`dword_853B5C = 559`),
//! together with its already-extracted golden `docs/data/pairfinal_state.json`
//! and `build/recon/extracted/pairfinal_phase1/journal/stream.bin` (frame
//! 1455, 7404 draws, 25,404 vertices).  No image metric is used anywhere.
//!
//! Function map (retail 4.50):
//! * `sub_4E41B0` — sun / lens-glow quad emitter (centre gate + 4 corners + 20
//!   radial quads).  Gate observed closed at tick 559: `dword_687BBC == 0`,
//!   and the descriptor pool contains no `&unk_8AA3F4` descriptor.  → partial
//! * `sub_4D8050` — screen-space quad rotator + clip code writer into the
//!   globals at 0x5BBFFC..0x5BC074.  Caller gate `dword_7C4BF4 == 3` is 0 at
//!   tick 559 and those globals are all zero at capture time.  → partial
//! * `sub_439FE0` — QueryRoad hit path: block index, block ptr, cell record,
//!   polygon-index chain, 4-vertex XZ containment, six fixed-point normal/
//!   forward components.  All verified from the tick-559 dump. → verified
//! * `sub_4E1F10` — light-source glow sprite: matrix transform, depth guard,
//!   alpha scale `256−z`, two descriptors (scaled + raw).  The five light
//!   descriptors live in the tick-559 pool and their final draws in stream.bin
//!   (6979..6988); depth/rhw/color/x/y verified against the dump. → verified
//! * `sub_432FE0` — billboard projection with depth-bit clamp
//!   `max(bits, 0x37800080)` → reciprocal.  Both callers are behind
//!   `glow_a_mode` / `glow_b_mode` (0 for all 16 racer snapshots), the racer
//!   output array at 0x655BA0 is zero and `dword_681DD8 == 0` at tick 559.
//!   → verified (Round 649 a7: 7-dump dump-code observed-state oracle, 26
//!   scenarios, all live glow gates still closed)
//!
//! Raw dump constants are embedded with their VA in the doc comment so that
//! the tests work in a clean checkout without the (untracked) 800 MB dump;
//! `build/recon/agent_round592/wave1_b/verify_dump.py` re-reads the same
//! offsets from the sparse dump and asserts the embedded numbers.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared pairfinal / tick-559 constants (all read from the full dump).
// ---------------------------------------------------------------------------

/// `dword_680F78` = 0.0; `dword_680F7C` = 3840.0; `dword_680F80` = 120.0;
/// `dword_680F84` = 2040.0; `dword_680F94` = 1.0; `dword_680F98` = 1920.0;
/// `dword_680F9C` = 1020.0.
pub const R592_CLIP_MIN_X: f32 = 0.0;
pub const R592_CLIP_MAX_X: f32 = 3840.0;
pub const R592_CLIP_MIN_Y: f32 = 120.0;
pub const R592_CLIP_MAX_Y: f32 = 2040.0;
pub const R592_DEPTH_LIMIT: f32 = 1.0;
pub const R592_CENTER_X: f32 = 1920.0;
pub const R592_CENTER_Y: f32 = 1020.0;
/// `flt_5B0950` / `flt_5B0954`: projection scale, bits 0x44b4da6e / 0xc4b4da6e.
pub const R592_PROJ_H: f32 = 1446.825_927_734_375;
pub const R592_PROJ_V: f32 = -1446.825_927_734_375;
/// `flt_599FB3` = 0x37800000 = 2^-16 (16.16 fixed point light coordinates).
pub const R592_LIGHT_FIXED_TO_F32: f64 = 1.525_878_906_25e-5;
/// `dbl_599FB7` = 1.05 (rhw=1.05/z).
pub const R592_RHW_SCALE: f64 = 1.05;
/// `dbl_599FBF` = 0.025 (first glow corner scale).
pub const R592_FIRST_GLOW_SCALE: f64 = 0.025;
/// `flt_599FC7` = 0.5, `flt_599FCB` = 0.25 (first glow rotation factors).
pub const R592_FIRST_ROT_A: f32 = 0.5;
pub const R592_FIRST_ROT_B: f32 = 0.25;
/// `dbl_599FCF` = 0.25 (second glow quad corner size / rotation).
pub const R592_SECOND_GLOW_SCALE: f32 = 0.25;
/// `dword_680F94` signed-bit guard inside sub_4E41B0: `<= 0x3F7FFF00`.
pub const R592_E41B0_DEPTH_GUARD_BITS: i32 = 1_065_352_960;
/// `flt_5929F9` = 0x37800000 = 2^-16 (439FE0 fixed-point decode factor).
pub const R592_ROAD_FIXED_TO_F32: f32 = 1.525_878_906_25e-5;
/// `sub_432FE0` depth-bit floor: 931135616 = 0x37800080 (~1/65536).
pub const R592_DEPTH_FLOOR_BITS: i32 = 931_135_616;

/// 20 alpha weights at `0x005BCE98` (`flt_5BCE98[i]`) used by the 4E41B0
/// radial loop, raw pairfinal bits.
pub const R592_E41B0_ALPHA_WEIGHTS_BITS: [u32; 20] = [
    0x3f800000, 0x3f000000, 0x3ecccccd, 0x3f000000, 0x3f800000, 0x3f333333, 0x3f19999a, 0x3ecccccd,
    0x3f19999a, 0x3f333333, 0x3f333333, 0x3f333333, 0x3ecccccd, 0x3f000000, 0x3f19999a, 0x3f800000,
    0x3f666666, 0x3f4ccccd, 0x3f333333, 0x00000000,
];
/// 20 radial offsets at `0x005BCDF8` (`flt_5BCDF8[i]`): fraction of the
/// centre->edge vector.
pub const R592_E41B0_RADIAL_OFFSETS_BITS: [u32; 20] = [
    0x3da3d70a, 0x3dcccccd, 0x3e051eb8, 0x3e19999a, 0x3e3851ec, 0x3e6b851f, 0x3e800000, 0x3e8f5c29,
    0x3e99999a, 0x3ea8f5c3, 0x3ecccccd, 0x3ee66666, 0x3f000000, 0x3f0ccccd, 0x3f19999a, 0x3f4ccccd,
    0x3f59999a, 0x3f666666, 0x3f733333, 0x3f800000,
];
/// 20 radial corner scales at `0x005BCE48` (`flt_5BCE48[i]`).
pub const R592_E41B0_RADIAL_SCALE_BITS: [u32; 20] = [
    0x3d4ccccd, 0x3dcccccd, 0x3e051eb8, 0x3da3d70a, 0x3d8f5c29, 0x3dcccccd, 0x3e4ccccd, 0x3e800000,
    0x3e051eb8, 0x3d8f5c29, 0x3e051eb8, 0x3e800000, 0x3f000000, 0x3e800000, 0x3e051eb8, 0x3d8f5c29,
    0x3e051eb8, 0x3e800000, 0x3f000000, 0x3f800000,
];

// ---------------------------------------------------------------------------
// Shared clip predicate (sub_4D8050 per-vertex and sub_4E41B0 per-vertex).
// ---------------------------------------------------------------------------

/// The clip code the two functions write into byte 20 of each projected
/// vertex: bit 16 = w/rhw out of `[0, dword_680F94)`; 8/4 = y below min /
/// above max; 1/2 = x below min / above max.  Defaults are 0/3840/120/2040/1.
pub fn r592_clip_flags(x: f32, y: f32, w: f32) -> u8 {
    if w < 0.0 || w >= R592_DEPTH_LIMIT {
        return 16;
    }
    let mut flags = 0u8;
    if y < 0.0 || (y.to_bits() as i32) < (R592_CLIP_MIN_Y.to_bits() as i32) {
        flags |= 8;
    } else if (y.to_bits() as i32) > (R592_CLIP_MAX_Y.to_bits() as i32) {
        flags |= 4;
    }
    if x < 0.0 || (x.to_bits() as i32) < (R592_CLIP_MIN_X.to_bits() as i32) {
        flags |= 1;
    } else if (x.to_bits() as i32) > (R592_CLIP_MAX_X.to_bits() as i32) {
        flags |= 2;
    }
    flags
}

/// `sub_4E41B0`'s centre guard compares the *global* depth limit's signed bit
/// pattern with 0x3F7FFF00 without ever looking at the point.  Observed at
/// tick 559: `dword_680F94 == 0x3F800000` → the guard is open.
pub fn r592_e41b0_center_depth_guard(depth_limit_bits: i32) -> bool {
    depth_limit_bits > R592_E41B0_DEPTH_GUARD_BITS
}

/// `sub_4E41B0` centre clip (a2 = x, a3 = y as integers): returns true when
/// the centre passes the 0..3840 / 120..2040 box check.  It shares the box
/// with [`r592_clip_flags`] but neither checks nor writes a depth value.
pub fn r592_e41b0_center_visible(x: i32, y: i32, depth_limit_bits: i32) -> bool {
    if !r592_e41b0_center_depth_guard(depth_limit_bits) {
        return false;
    }
    if y < 0 {
        return false;
    }
    if x < 0 {
        return false;
    }
    let mut seen = 0u8;
    if y < R592_CLIP_MIN_Y as i32 {
        seen |= 8;
    } else if y > R592_CLIP_MAX_Y as i32 {
        seen |= 4;
    }
    if x < R592_CLIP_MIN_X as i32 {
        seen |= 1;
    } else if x > R592_CLIP_MAX_X as i32 {
        seen |= 2;
    }
    seen == 0
}

// ---------------------------------------------------------------------------
// sub_4E1F10 — light-source glow sprite (state &unk_8AA3A0 / &unk_8AA3C4).
// ---------------------------------------------------------------------------

/// Camera/view object at `0x0082_8FE8` (`&dword_828FE8`).  `result[14..17]`
/// is the translation row and `result[17..26]` the column-major view matrix
/// (layout as read from the dump: right.x, up.x, forward.x, right.y, ...).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592View {
    pub translation: [f32; 3],
    pub matrix: [f32; 9],
}

impl R592View {
    /// Rebuild the dump view object from the golden `camera_pose[0]` basis and
    /// position.  The f64 products are rounded to f32 and reproduce the dump
    /// `0x828FE8+56..104` words bit-exactly (test
    /// `e1f10_view_from_golden_camera_matches_dump_bits`).
    pub fn from_camera(
        position: [f32; 3],
        right: [f32; 3],
        up: [f32; 3],
        forward: [f32; 3],
    ) -> Self {
        let rows = [right, up, forward];
        let mut matrix = [0f32; 9];
        let mut translation = [0f32; 3];
        for (axis, row) in rows.iter().enumerate() {
            for (world, value) in row.iter().enumerate() {
                // dump order is row = world axis, column = camera axis.
                matrix[world * 3 + axis] = *value;
            }
        }
        for (axis, row) in rows.iter().enumerate() {
            let d = row[0] as f64 * position[0] as f64
                + row[1] as f64 * position[1] as f64
                + row[2] as f64 * position[2] as f64;
            translation[axis] = (-d) as f32;
        }
        Self {
            translation,
            matrix,
        }
    }

    /// Camera-space position of a world point (x87-style f64 sum, rounded to
    /// f32 at the store), matching the `v43/v45/v47` triple in sub_4E1F10.
    pub fn to_camera_space(&self, world: [f32; 3]) -> [f32; 3] {
        let m = &self.matrix;
        let dot = |base: usize| -> f32 {
            ((world[0] as f64 * m[base] as f64
                + world[1] as f64 * m[base + 3] as f64
                + world[2] as f64 * m[base + 6] as f64) as f32)
        };
        [
            dot(0) + self.translation[0],
            dot(1) + self.translation[1],
            dot(2) + self.translation[2],
        ]
    }
}

/// One record of the 24-byte light table at `0x0081_ACF4` (`dword_81ACF4`,
/// stride 24): colour at +0, 16-bit flags at +4, shift/phase at +6/+7,
/// `scale` at +8 (the `flt_81ACFC[6*a5]` read in sub_4E1F10), +12/+16/+20
/// on/period/variant.  Record 13 is the one used by all five tick-559 lights:
/// colour 0xffe0e027, scale 0.0, on/period/variant 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592LightTable {
    pub color: u32,
    pub scale: f32,
}

/// The alpha/scale path of sub_4E1F10 for all five observed lights (table
/// index 13 at `0x0081_AE2C`: colour 0xffe0e027, scale 0.0).
pub const R592_LIGHT_TABLE_13: R592LightTable = R592LightTable {
    color: 0xffe0_e027,
    scale: 0.0,
};

/// `256 − (int)depth`, saturated to 0xFF when the shifted value reaches
/// 0x10000.  This is the byte that multiplies every colour channel of the
/// first (state &unk_8AA3A0) descriptor.
///
/// The retail code is `fld [depth]; fistp [esp]` at 0x4E21A2 with the default
/// x87 control word (no `fnstcw/fldcw` around it), i.e. the cast rounds to
/// nearest-even rather than truncating.  All five tick-559 lights confirm
/// this: 86.894 -> 87 -> 169 (the truncating reading would give 170 and the
/// wrong colour 0xa9949419 instead of the observed 0xa8939319).
pub fn r592_e1f10_alpha_factor(depth: f32) -> u8 {
    let v54 = 256 - depth.round_ties_even() as i32;
    let shifted = v54.wrapping_shl(8);
    if shifted >= 0x10000 {
        0xff
    } else {
        (shifted >> 8) as u8
    }
}

/// The integer colour multiply used for the alpha-scaled vertex:
/// `((a*(c&0xFF00FF))>>8)&0xFF00FF | (a*((c&0xFF00FF00)>>8))&0xFF00FF00`.
pub fn r592_scale_color(color: u32, factor: u8) -> u32 {
    let a = u32::from(factor);
    let lo = (a.wrapping_mul(color & 0x00ff_00ff) >> 8) & 0x00ff_00ff;
    let hi = a.wrapping_mul((color & 0xff00_ff00) >> 8) & 0xff00_ff00;
    lo | hi
}

/// `SLODWORD(depth)` guard: bit patterns in `[0x3F800000, 0x43800000]`
/// (1.0 ..= 256.0) pass; everything else is silently dropped.
pub fn r592_e1f10_depth_ok(depth: f32) -> bool {
    let bits = depth.to_bits() as i32;
    (0x3F80_0000..=0x4380_0000).contains(&bits)
}

/// `rhw = f32(f32(1.0/depth) * dbl_599FB7)` with `dbl_599FB7 = 1.05`.
/// Keeping both roundings is required: for depth 0x436E2E2D the two-step f32
/// result is 0x3B907489 (the dump value) while the unrounded `1.05/depth`
/// gives 0x3B90748A.  Tested bit-exactly for all five observed depths.
pub fn r592_e1f10_rhw(depth: f32) -> f32 {
    let inv = 1.0f32 / depth;
    (f64::from(inv) * R592_RHW_SCALE) as f32
}

/// Projected glow sprite as written into the 224-byte descriptor: base
/// screen-space centre (x, y), world depth, `rhw = f32(f32(1/depth) * 1.05)`,
/// the two colours and the two four-corner quads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592LightSprite {
    pub depth: f32,
    pub x: f32,
    pub y: f32,
    pub rhw: f32,
    pub color_scaled: u32,
    pub color_raw: u32,
    /// Clip code of the base vertex (always 0 when a descriptor is emitted).
    pub clip: u8,
    /// First descriptor's corners: (x∓sin, y±cos) — state &unk_8AA3A0.
    pub corners: [[f32; 2]; 4],
    /// Second descriptor's corners with the negated angle and 0.25 scale —
    /// state &unk_8AA3C4.
    pub second_corners: [[f32; 2]; 4],
}

/// Pure port of the exercised `sub_4E1F10` path.  Returns `None` when the
/// depth guard or the base-vertex clip code rejects the light, which is the
/// only other way out of the function at tick 559.
pub fn r592_e1f10_light(
    view: &R592View,
    raw: [i32; 3],
    table: &R592LightTable,
) -> Option<R592LightSprite> {
    // v40..v42 = (float)((double)raw * flt_599FB3)
    let fixed = R592_LIGHT_FIXED_TO_F32;
    let v40 = (raw[0] as f64 * fixed) as f32;
    let v41 = (raw[1] as f64 * fixed) as f32;
    let v42 = (raw[2] as f64 * fixed) as f32;
    let cam = view.to_camera_space([v40, v41, v42]);
    let (v44, v46, v48) = (cam[0], cam[1], cam[2]);
    if !r592_e1f10_depth_ok(v48) {
        return None;
    }
    let v51 = 1.0f32 / v48;
    let x = (R592_PROJ_H * v51) * v44 + R592_CENTER_X;
    let y = (R592_PROJ_V * v51) * v46 + R592_CENTER_Y;
    let rhw = r592_e1f10_rhw(v48);
    let clip = r592_clip_flags(x, y, rhw);
    if clip != 0 {
        return None;
    }
    let factor = r592_e1f10_alpha_factor(v48);
    let color_scaled = r592_scale_color(table.color, factor);
    let color_raw = table.color;

    // First descriptor (v49): angle = -(y*inv + x*inv) * 0.5 * 0.25,
    // corner half-extent = (H, V) * 0.025 * scale.
    let inv = v51;
    let angle = -((v46 * inv + v44 * inv) * R592_FIRST_ROT_A) * R592_FIRST_ROT_B;
    let v53 = (f64::from(R592_PROJ_H) * R592_FIRST_GLOW_SCALE * f64::from(table.scale)) as f32;
    let v73 = (R592_FIRST_GLOW_SCALE * f64::from(R592_PROJ_V) * f64::from(table.scale)) as f32;
    let v59 = angle.sin() * v53;
    let v60 = angle.cos() * v73;
    let corners = [
        [x - v59, y + v60],
        [x + v60, y + v59],
        [x + v59, y - v60],
        [x - v60, y - v59],
    ];

    // Second descriptor (v50): positive angle, 0.25 corner scale, raw colour.
    let angle2 = (v46 * inv + v44 * inv) * R592_FIRST_ROT_A * R592_SECOND_GLOW_SCALE;
    let v63 = (R592_PROJ_H * rhw) * table.scale * R592_SECOND_GLOW_SCALE;
    let v64 = R592_SECOND_GLOW_SCALE * (R592_PROJ_V * rhw * table.scale);
    let v70 = angle2.sin() * v63;
    let v71 = angle2.cos() * v64;
    let second_corners = [
        [x - v70, y + v71],
        [x + v71, y + v70],
        [x + v70, y - v71],
        [x - v71, y - v70],
    ];

    Some(R592LightSprite {
        depth: v48,
        x,
        y,
        rhw,
        color_scaled,
        color_raw,
        clip,
        corners,
        second_corners,
    })
}

// ---------------------------------------------------------------------------
// sub_439FE0 — QueryRoad hit path (road block / polygon / quad containment).
// ---------------------------------------------------------------------------

/// `dword_5E05B4`: base of the 1512-byte road-block records.
pub const R592_ROAD_BLOCK_BASE: u32 = 0x005E_05B4;
pub const R592_ROAD_BLOCK_STRIDE: u32 = 1512;

/// `sub_439FE0`: `a2+4 = road_node >> 3`.
pub fn r592_road_block_index(road_node: u32) -> u32 {
    road_node >> 3
}

/// `sub_439FE0`: `a2+60 = dword_5E05B4 + 1512 * block_index`.
pub fn r592_road_block_ptr(block_index: u32) -> u32 {
    R592_ROAD_BLOCK_BASE + R592_ROAD_BLOCK_STRIDE * block_index
}

/// The four-edge XZ containment test from sub_439FE0 lines 104-107 / 46-49.
/// `quad` points at the four 12-byte vertex records in polygon-index order
/// (v24..v27); only x (offset 0) and z (offset 8) participate.  Boundary
/// points count as inside (`<=`).
pub fn r592_439fe0_quad_contains(px: f32, pz: f32, quad: &[[f32; 3]; 4]) -> bool {
    let mut ok = true;
    for side in 0..4 {
        let a = quad[side];
        let b = quad[(side + 1) & 3];
        ok &= (pz - b[2]) * (a[0] - b[0]) <= (a[2] - b[2]) * (px - b[0]);
    }
    ok
}

/// Six fixed-point words decoded from the cell record:
/// `2 * (word >> 16) * flt_5929F9`.  The first three values are written to
/// `a2+36..44` (road_hit_normal), the last three to `a2+48..56`
/// (road_hit_forward).  The words are read as unaligned little-endian i32 at
/// cell+10, +12, +14, +16, +18, +20.
pub fn r592_439fe0_fixed(v: i32) -> f32 {
    (2 * (v >> 16)) as f32 * R592_ROAD_FIXED_TO_F32
}

/// Split the six decoded values into (normal, forward).
pub fn r592_439fe0_decode_w6(fixed: [i32; 6]) -> ([f32; 3], [f32; 3]) {
    let v = fixed.map(r592_439fe0_fixed);
    ([v[0], v[1], v[2]], [v[3], v[4], v[5]])
}

/// The block bounding-box test from sub_439FE0 lines 79-82:
/// z in [.. +1424, .. +1436], x in [.. +1416, .. +1428].
pub fn r592_439fe0_block_bbox_contains(
    px: f32,
    pz: f32,
    xmin: f32,
    xmax: f32,
    zmin: f32,
    zmax: f32,
) -> bool {
    pz >= zmin && pz <= zmax && px >= xmin && px <= xmax
}

// ---------------------------------------------------------------------------
// Gates and small helpers used to document the un-exercised functions.
// ---------------------------------------------------------------------------

/// `sub_4E41B0` outer gate:
/// `dword_7C4BEC != 1 && dword_660F70[0] == 0 && dword_687BBC != 0 &&
///  BYTE2 >= 0xE0 && BYTE1 >= 0xE0 && BYTE0 >= 0xC8`.
/// Tick 559 dump: `dword_7C4BEC = 0`, `dword_660F70 = 0`, `dword_687BBC = 0`
/// → closed, so the function returns at line 91 without touching the pool.
pub fn r592_e41b0_gate_open(dword_7c4bec: i32, dword_660f70: i32, dword_687bbc: u32) -> bool {
    dword_7c4bec != 1
        && dword_660f70 == 0
        && dword_687bbc != 0
        && ((dword_687bbc >> 16) & 0xff) >= 0xe0
        && ((dword_687bbc >> 8) & 0xff) >= 0xe0
        && (dword_687bbc & 0xff) >= 0xc8
}

/// `sub_432FE0` lines 43-54: `v110 = max((int)v93[33], 0x37800080)` and
/// `1.0 / (float)v110`.  The dump view object at `0x0082_8FE8` has
/// `result[32] = 460 != 0` and `result[33] = 0`, hence this clamp would yield
/// (931135616, 65535.0) if the view object were passed to the function.
///
/// Round 647 correction: `0x0082_8FE8` is the camera view object, not an
/// argument of either 432FE0 caller (435BD0 / 436430 pass racer+0x6EC,
/// racer+0x5F4 or secondary+500).  All 16 racer glow structs in the six
/// racer-bearing dumps have `result[32] == result[33] == 0`, so a real call
/// takes the non-perspective branch.  The 460/0 clamp example is a layout
/// demonstration on the unrelated view object, not an observed call state.
pub fn r592_432fe0_depth_clamp(value_bits: i32) -> (i32, f32) {
    let limited = if value_bits <= R592_DEPTH_FLOOR_BITS {
        R592_DEPTH_FLOOR_BITS
    } else {
        value_bits
    };
    (limited, 1.0 / f32::from_bits(limited as u32))
}

/// Observed pairfinal tick-559 dwords (see verify_dump.py for the VA list).
pub const R592_DUMP_687BBC: u32 = 0x0;
pub const R592_DUMP_7C4BF4: i32 = 0;
pub const R592_DUMP_7C4CA0: i32 = 0;
pub const R592_DUMP_681DD8: u32 = 0;
pub const R592_DUMP_VIEW_32: u32 = 460;
pub const R592_DUMP_VIEW_33: i32 = 0;
/// Round 647 scan of the two real glow-struct call arguments per racer
/// (`racer + 0x6EC` and `racer + 0x5F4`): word 32 (`+0x80`) and signed word
/// 33 (`+0x84`) for 8 racers x 6 racer-bearing dumps.  The dialog dump has
/// `dword_661A60 == 0` racers, so its rows are empty in the raw scan.
pub const R647_432FE0_GLOW_WORD32: [[u32; 16]; 6] = [[0; 16]; 6];
pub const R647_432FE0_GLOW_WORD33: [[i32; 16]; 6] = [[0; 16]; 6];
/// `dword_661A60` racer count per dump (pairfinal .. pause; dialog = 0).
pub const R647_432FE0_RACER_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
/// Round 648 z6: the *complete* caller gate in `sub_435BD0` / `sub_436430`.
/// For `racer + 0x6EC` the callee is only reached when
/// `byte[racer+0x1F8] & 0x20`, `*(u32*)(racer+0x6EC)` and
/// `*(u32*)(racer+0x764)` are all non-zero; for `racer + 0x5F4` the same with
/// `+0x66C` as the tail.  Per dump (pairfinal..pause) this is
/// `[racers, bit20_set, a_first!=0, a_tail!=0, b_first!=0, b_tail!=0]`.
/// Every one of the six conditions counts is 0 in 7/7 dumps: the two real
/// inline glow arguments are never passed to sub_432FE0 at all (in addition
/// to their result[32]==0).
pub const R648_432FE0_GATE_COUNTS: [[u32; 6]; 7] = [
    [8, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0],
];
/// Round 648 z6: the third caller path (`dword_681DD4[i] + 500`) is empty in
/// all seven dumps (count=0, list pointer=0), and the 500x28 B output buffer
/// at 0x655BA0 / 200x4 f32 input buffer at 0x659250 have 0 non-zero dwords.
pub const R648_432FE0_681DD8: [u32; 7] = [0; 7];
pub const R648_432FE0_681DD4: [u32; 7] = [0; 7];
pub const R648_432FE0_OUT_655BA0_NONZERO: [u32; 7] = [0; 7];
pub const R648_432FE0_IN_659250_NONZERO: [u32; 7] = [0; 7];
pub const R592_DUMP_687BB4_BITS: u32 = 0x457d_4991;
pub const R592_DUMP_687BB8_BITS: u32 = 0x4407_17ac;
pub const R592_DUMP_687BC0: u32 = 0;
pub const R592_DUMP_VIEW_TRANSLATION_BITS: [u32; 3] = [0x40a8_04f3, 0x408a_be6d, 0x42cd_041d];
pub const R592_DUMP_VIEW_MATRIX_BITS: [u32; 9] = [
    0xbf16_1377,
    0x3dd1_4000,
    0x3f4d_b800,
    0x34c8_0000,
    0x3f7d_f200,
    0xbe01_3000,
    0xbf4f_5e14,
    0xbd97_7000,
    0xbf14_e200,
];
/// Descriptor-pool state-pointer census at tick 559 (pool 0x53A1A10..0x53DDCA0):
/// 5 × &unk_8AA3A0, 5 × &unk_8AA3C4, 0 × &unk_8AA3F4 (4E41B0's radial state),
/// 0 × &unk_8AA3A4 (4E41B0's initial state).
pub const R592_DUMP_POOL_8AA3A0: u32 = 5;
pub const R592_DUMP_POOL_8AA3C4: u32 = 5;
pub const R592_DUMP_POOL_8AA3F4: u32 = 0;
pub const R592_DUMP_POOL_8AA3A4: u32 = 0;
/// One road-hit observation from pairfinal tick 559: golden fields plus the
/// vertex/fixed-point words that the golden only stores as pointers.
#[derive(Clone, Copy, Debug)]
struct R592RoadHit {
    road_node: i32,
    block: u32,
    block_ptr: u32,
    query_bits: [u32; 3],
    quad_bits: [[u32; 3]; 4],
    vertex_ptr: [u32; 4],
    indices: [u16; 4],
    vertex_base: u32,
    polygon_index_base: u32,
    polygon_index_count: u32,
    cell_va: u32,
    indices_va: u32,
    six_words: [i32; 6],
    bbox_bits: [u32; 4],
    normal_bits: [u32; 3],
    forward_bits: [u32; 3],
}

const R592_ROAD_HITS: [R592RoadHit; 8] = [
    R592RoadHit {
        road_node: 1065,
        block: 133,
        block_ptr: 0x0061173c,
        query_bits: [0xc2a1c493, 0x4102c579, 0x428209e8],
        quad_bits: [
            [0xc2a1172e, 0x40ec572e, 0x4276c1ff],
            [0xc29badc3, 0x40ec572e, 0x4282db3d],
            [0xc2a319fd, 0x40fef91e, 0x42883a83],
            [0xc2a88213, 0x40fef91e, 0x4280bf50],
        ],
        vertex_ptr: [0x05da7a85, 0x05da7acd, 0x05da7b2d, 0x05da7b39],
        indices: [326, 332, 340, 341],
        vertex_base: 0x05da6b3d,
        polygon_index_base: 0x05da9096,
        polygon_index_count: 10,
        cell_va: 0x05da8885,
        indices_va: 0x05da9118,
        six_words: [
            219414538,
            2130251028,
            -158761223,
            1725757065,
            -270899492,
            -1248858150,
        ],
        bbox_bits: [0xc2baa04d, 0xc23dbf52, 0x4214e45e, 0x42a43df0],
        normal_bits: [0x3dd14000, 0x3f7df200, 0xbd977000],
        forward_bits: [0x3f4db800, 0xbe013000, 0xbf14e200],
    },
    R592RoadHit {
        road_node: 1068,
        block: 133,
        block_ptr: 0x0061173c,
        query_bits: [0xc29169b2, 0x40cf89b7, 0x425399ab],
        quad_bits: [
            [0xc2904e71, 0x40b717e9, 0x4247816a],
            [0xc28adca0, 0x40b717e9, 0x425669ae],
            [0xc29243eb, 0x40c82af3, 0x42613a8c],
            [0xc297b47b, 0x40c82af3, 0x42525074],
        ],
        vertex_ptr: [0x05da7c05, 0x05da7bf9, 0x05da78b1, 0x05da78bd],
        indices: [358, 357, 287, 288],
        vertex_base: 0x05da6b3d,
        polygon_index_base: 0x05da9096,
        polygon_index_count: 32,
        cell_va: 0x05da8a05,
        indices_va: 0x05da9236,
        six_words: [
            200605728,
            2132937717,
            -146505950,
            1722480452,
            -248355158,
            -1258032846,
        ],
        bbox_bits: [0xc2baa04d, 0xc23dbf52, 0x4214e45e, 0x42a43df0],
        normal_bits: [0x3dbf5000, 0x3f7e4400, 0xbd8bc000],
        forward_bits: [0x3f4d5400, 0xbdece000, 0xbf15fa00],
    },
    R592RoadHit {
        road_node: 1071,
        block: 133,
        block_ptr: 0x0061173c,
        query_bits: [0xc26aa90e, 0x409c5097, 0x4243574d],
        quad_bits: [
            [0xc2694d85, 0x4083dec8, 0x4235f712],
            [0xc25e69e4, 0x4083dec8, 0x4244df55],
            [0xc26d3876, 0x4094f1d2, 0x424fb034],
            [0xc2781c18, 0x4094f1d2, 0x4240c7f1],
        ],
        vertex_ptr: [0x05da77f1, 0x05da7851, 0x05da79e9, 0x05da7c29],
        indices: [271, 279, 313, 361],
        vertex_base: 0x05da6b3d,
        polygon_index_base: 0x05da9096,
        polygon_index_count: 55,
        cell_va: 0x05da8b55,
        indices_va: 0x05da9361,
        six_words: [
            200474679,
            2133003251,
            -146374877,
            1722480454,
            -248224086,
            -1258098380,
        ],
        bbox_bits: [0xc2baa04d, 0xc23dbf52, 0x4214e45e, 0x42a43df0],
        normal_bits: [0x3dbf3000, 0x3f7e4600, 0xbd8ba000],
        forward_bits: [0x3f4d5400, 0xbdecc000, 0xbf15fc00],
    },
    R592RoadHit {
        road_node: 1074,
        block: 134,
        block_ptr: 0x00611d24,
        query_bits: [0xc249f54a, 0x405836fb, 0x4212bf9b],
        quad_bits: [
            [0xc247a894, 0x402aa9cb, 0x42069cd9],
            [0xc23ccac8, 0x402aa9cb, 0x4215895e],
            [0xc24baa12, 0x40460091, 0x422056ab],
            [0xc2568696, 0x40460091, 0x42116938],
        ],
        vertex_ptr: [0x05daa7b4, 0x05daa7a8, 0x05daa58c, 0x05daa598],
        indices: [127, 126, 81, 82],
        vertex_base: 0x05daa1c0,
        polygon_index_base: 0x05daba92,
        polygon_index_count: 35,
        cell_va: 0x05dab2c8,
        indices_va: 0x05dabc59,
        six_words: [
            160694307,
            2138179988,
            -116949134,
            1730083079,
            -198744290,
            -1256459225,
        ],
        bbox_bits: [0xc27f158d, 0xc18c95b8, 0x4181f8d8, 0x42719862],
        normal_bits: [0x3d994000, 0x3f7ee400, 0xbd5f2000],
        forward_bits: [0x3f4e3c00, 0xbdbd9000, 0xbf15ca00],
    },
    R592RoadHit {
        road_node: 1077,
        block: 134,
        block_ptr: 0x00611d24,
        query_bits: [0xc211b75c, 0x400ffdf9, 0x42022788],
        quad_bits: [
            [0xc21067ce, 0x3fca9642, 0x41e96a10],
            [0xc2054a9b, 0x3fca9642, 0x42037292],
            [0xc21425e4, 0x3ff5ae73, 0x420e82bb],
            [0xc21f2c1d, 0x3ff5ae73, 0x41ff67f4],
        ],
        vertex_ptr: [0x05daa5ec, 0x05daa64c, 0x05daa850, 0x05daa85c],
        indices: [89, 97, 140, 141],
        vertex_base: 0x05daa1c0,
        polygon_index_base: 0x05daba92,
        polygon_index_count: 76,
        cell_va: 0x05dab418,
        indices_va: 0x05dabe6e,
        six_words: [
            125042764,
            2141652852,
            -94273625,
            1717828193,
            -156604829,
            -1279002966,
        ],
        bbox_bits: [0xc27f158d, 0xc18c95b8, 0x4181f8d8, 0x42719862],
        normal_bits: [0x3d6e8000, 0x3f7f4e00, 0xbd33e000],
        forward_bits: [0x3f4cc600, 0xbd956000, 0xbf187a00],
    },
    R592RoadHit {
        road_node: 1080,
        block: 135,
        block_ptr: 0x0061230c,
        query_bits: [0xc1e39781, 0x3fbc1862, 0x41a182af],
        quad_bits: [
            [0xc1df4cdf, 0x3f58fe7a, 0x4188f365],
            [0xc1c8e55f, 0x3f58fe7a, 0x41a64c40],
            [0xc1e63372, 0x3f8bdc3d, 0x41bcab86],
            [0xc1fc9af2, 0x3f8bdc3d, 0x419f52aa],
        ],
        vertex_ptr: [0x05daca6f, 0x05daca63, 0x05dac65b, 0x05dac67f],
        indices: [162, 161, 75, 78],
        vertex_base: 0x05dac2d7,
        polygon_index_base: 0x05dadd9d,
        polygon_index_count: 7,
        cell_va: 0x05dad46f,
        indices_va: 0x05daddf8,
        six_words: [
            90570759,
            2144339302,
            -69107760,
            1704524769,
            -113941096,
            -1301153483,
        ],
        bbox_bits: [0xc20981d3, 0x4109104f, 0xc186b72c, 0x4219079d],
        normal_bits: [0x3d2cc000, 0x3f7fa000, 0xbd03e000],
        forward_bits: [0x3f4b3000, 0xbd596000, 0xbf1b1e00],
    },
    R592RoadHit {
        road_node: 1083,
        block: 135,
        block_ptr: 0x0061230c,
        query_bits: [0xc1671d62, 0x3f621d98, 0x417ad6b1],
        quad_bits: [
            [0xc163063c, 0x3e9f624b, 0x4144c549],
            [0xc135733f, 0x3e9f624b, 0x417edf54],
            [0xc16f8825, 0x3ee94bfe, 0x41963724],
            [0xc18e8c50, 0x3ee94bfe, 0x41725246],
        ],
        vertex_ptr: [0x05dac667, 0x05dac80b, 0x05dacb0b, 0x05dacb17],
        indices: [76, 111, 175, 176],
        vertex_base: 0x05dac2d7,
        polygon_index_base: 0x05dadd9d,
        polygon_index_count: 48,
        cell_va: 0x05dad5bf,
        indices_va: 0x05dae00d,
        six_words: [
            52822064,
            2146304806,
            -41386002,
            1688862088,
            -67083095,
            -1324614656,
        ],
        bbox_bits: [0xc20981d3, 0x4109104f, 0xc186b72c, 0x4219079d],
        normal_bits: [0x3cc98000, 0x3f7fdc00, 0xbc9e0000],
        forward_bits: [0x3f495200, 0xbd000000, 0xbf1dea00],
    },
    R592RoadHit {
        road_node: 1086,
        block: 135,
        block_ptr: 0x0061230c,
        query_bits: [0xc0c7ebb2, 0x3ef677ef, 0x402478e3],
        quad_bits: [
            [0xc0b20f8a, 0xbd374ab5, 0xbeb17d1e],
            [0xc02f3f04, 0xbd374ab5, 0x40535433],
            [0xc0cb8d18, 0x3bf694fa, 0x40c50dfd],
            [0xc11365a0, 0x3bf694fa, 0x4021d9c5],
        ],
        vertex_ptr: [0x05dac5b3, 0x05dac5a7, 0x05dac9af, 0x05dac71b],
        indices: [61, 60, 146, 91],
        vertex_base: 0x05dac2d7,
        polygon_index_base: 0x05dadd9d,
        polygon_index_count: 89,
        cell_va: 0x05dad79f,
        indices_va: 0x05dae222,
        six_words: [
            19071065,
            2147221795,
            -14712836,
            1686372127,
            -24091517,
            -1329201520,
        ],
        bbox_bits: [0xc20981d3, 0x4109104f, 0xc186b72c, 0x4219079d],
        normal_bits: [0x3c118000, 0x3f7ff800, 0xbbe10000],
        forward_bits: [0x3f490600, 0xbc380000, 0xbf1e7600],
    },
];

/// One of the five light sprites found in the tick-559 descriptor pool.
#[derive(Clone, Copy, Debug)]
struct R592LightObserved {
    block: u32,
    light: u32,
    record_va: u32,
    raw: [i32; 3],
    a5: u16,
    descriptor_va: u32,
    descriptor2_va: u32,
    depth_bits: u32,
    x_bits: u32,
    y_bits: u32,
    rhw_bits: u32,
    color_scaled: u32,
    color_raw: u32,
    draw_scaled: u32,
    draw_raw: u32,
}

const R592_LIGHT_OBSERVED: [R592LightObserved; 5] = [
    R592LightObserved {
        block: 1,
        light: 0,
        record_va: 0x05c83fd8,
        raw: [4175314, 495700, -1419048],
        a5: 13,
        descriptor_va: 0x053afa20,
        descriptor2_va: 0x053afae0,
        depth_bits: 0x43255607,
        x_bits: 0x44e01319,
        y_bits: 0x4453592c,
        rhw_bits: 0x3bd0198d,
        color_scaled: 0x5a4f4f0d,
        color_raw: 0xffe0e027,
        draw_scaled: 6984,
        draw_raw: 6983,
    },
    R592LightObserved {
        block: 3,
        light: 0,
        record_va: 0x05c890be,
        raw: [6927631, 639540, -5855876],
        a5: 13,
        descriptor_va: 0x053b98c0,
        descriptor2_va: 0x053b9980,
        depth_bits: 0x436e2e2d,
        x_bits: 0x44fbe420,
        y_bits: 0x444f4609,
        rhw_bits: 0x3b907489,
        color_scaled: 0x110f0f02,
        color_raw: 0xffe0e027,
        draw_scaled: 6982,
        draw_raw: 6981,
    },
    R592LightObserved {
        block: 3,
        light: 1,
        record_va: 0x05c890ce,
        raw: [7791202, 644252, -4917742],
        a5: 13,
        descriptor_va: 0x053b9a40,
        descriptor2_va: 0x053b9b00,
        depth_bits: 0x43706f65,
        x_bits: 0x44ed3f41,
        y_bits: 0x444f2e4a,
        rhw_bits: 0x3b8f19be,
        color_scaled: 0x0f0e0e02,
        color_raw: 0xffe0e027,
        draw_scaled: 6980,
        draw_raw: 6979,
    },
    R592LightObserved {
        block: 135,
        light: 0,
        record_va: 0x05dad84f,
        raw: [-1105989, 455428, 131937],
        a5: 13,
        descriptor_va: 0x053d7420,
        descriptor2_va: 0x053d74e0,
        depth_bits: 0x42adc9d1,
        x_bits: 0x45061002,
        y_bits: 0x44580dde,
        rhw_bits: 0x3c45fa90,
        color_scaled: 0xa8939319,
        color_raw: 0xffe0e027,
        draw_scaled: 6988,
        draw_raw: 6987,
    },
    R592LightObserved {
        block: 135,
        light: 1,
        record_va: 0x05dad85f,
        raw: [334238, 475520, 1394759],
        a5: 13,
        descriptor_va: 0x053d75a0,
        descriptor2_va: 0x053d7660,
        depth_bits: 0x42ba9e20,
        x_bits: 0x44d2f7e1,
        y_bits: 0x44565f37,
        rhw_bits: 0x3c385e4f,
        color_scaled: 0xa28e8e18,
        color_raw: 0xffe0e027,
        draw_scaled: 6986,
        draw_raw: 6985,
    },
];

// ===========================================================================
// Round 649 a7: dump-code observed-state oracle for sub_432FE0
// ===========================================================================

// ---- 432FE0 oracle (generated) ----
pub const R649_432FE0_ORACLE_SCENARIOS: usize = 26;
pub const R649_432FE0_ORACLE_DIFFS: u32 = 0;

/// One dump-code observed-state oracle case for sub_432FE0. `rec0`/`rec1`
/// are the 28 B output records (7 dwords) written at ECX; `rec1` is zero
/// when the scenario ran with a2==1 or a2==0.
#[derive(Clone, Copy, Debug)]
pub struct R649432Fe0Case {
    pub scenario: &'static str,
    pub eax: u32,
    pub rec0: [u32; 7],
    pub rec1: [u32; 7],
}

pub const R649_432FE0_ORACLE: [R649432Fe0Case; 26] = [
    R649432Fe0Case {
        scenario: "n_real_zero_glow",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F000000, 0x3F000000, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_front_1",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100000, 0x10013000, 0x3F200000, 0x3F400000, 0x0A151F2A, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_front_fade",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F400000, 0x3EC00000, 0x04080C11, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_zero_z",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x0010001A, 0x10013000, 0x3F0CCCCD, 0x3F19999A, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_back",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F19999A, 0x3F0CCCCD, 0x00000000, 0x3B47535F,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_back_nocolorb",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F19999A, 0x3F0CCCCD, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_clip_xpos",
        eax: 0x10013000,
        rec0: [
            0x40000000, 0x00100002, 0x10013000, 0x41CC0000, 0x3F000000, 0x08111922, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_clip_xyneg",
        eax: 0x10013000,
        rec0: [
            0x40000000, 0x00100009, 0x10013000, 0xC1C40000, 0x41CC0000, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_inside",
        eax: 0x10013000,
        rec0: [
            0x40A00000, 0x00100000, 0x10013000, 0x3F000000, 0x3F000000, 0x10213243, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_z25",
        eax: 0x10013000,
        rec0: [
            0x41C80000, 0x00100020, 0x10013000, 0x3F008312, 0x3F010625, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_z15",
        eax: 0x10013000,
        rec0: [
            0x41700000, 0x00100000, 0x10013000, 0x3F00DA74, 0x3F01B4E8, 0x08101921, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_two",
        eax: 0x10013020,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F400000, 0x3EC00000, 0x04080C11, 0x00000000,
        ],
        rec1: [
            0x40800000, 0x00100000, 0x10013020, 0x3EC00000, 0x3F100000, 0x0D1B2937, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_count0",
        eax: 0x10010000,
        rec0: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_matrix_row",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x0010001A, 0x10013000, 0x3F800000, 0x3F800000, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_translate",
        eax: 0x10013000,
        rec0: [
            0x41F40000, 0x00100020, 0x10013000, 0x3F2E29F8, 0x3E51D60A, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_clamp_floor",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F000000, 0x3F000000, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_invw_1",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00190010, 0x10013000, 0x3F400000, 0x3EC00000, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_two",
        eax: 0x10013020,
        rec0: [
            0x3F800000, 0x00190010, 0x10013000, 0x3F400000, 0x3EC00000, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x40000000, 0x00100010, 0x10013020, 0x3F800000, 0x3F400000, 0x11223344, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_invw_2",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00160010, 0x10013000, 0x3E800000, 0x3F200000, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_clip",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00150010, 0x10013000, 0x41CC0000, 0x41CC0000, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_floor_exact",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00150010, 0x10013000, 0x46800080, 0x46000180, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_floor_plus1",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00150010, 0x10013000, 0x4680007F, 0x4600017F, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_count0",
        eax: 0x40000000,
        rec0: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_back",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100010, 0x10013000, 0x3F19999A, 0x3F0CCCCD, 0x00000000, 0x55667788,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "p_z25",
        eax: 0x10013000,
        rec0: [
            0x3F800000, 0x00100020, 0x10013000, 0x3F0CCCCD, 0x3F19999A, 0x00000000, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R649432Fe0Case {
        scenario: "n_global_gate_off",
        eax: 0x10013000,
        rec0: [
            0x3F000000, 0x00100010, 0x10013000, 0x3F800000, 0x3E800000, 0x04080C11, 0x00000000,
        ],
        rec1: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
];
/// FNV-1a64 over all 7 dumps x 26 scenarios (eax, count, records).
pub const R649_432FE0_ORACLE_FNV64: u64 = 0x725F82FA6D8F0421;

/// Round 649 a7 live scan: 6 race dumps x 8 racers x 2 inline glow structs
/// (racer+0x6EC and racer+0x5F4), 36 dwords each.  Row = [racers, structs,
/// nonzero dwords]; the dialog dump has no racers.  All 96 real structs are
/// entirely zero except for the injected scratch used by the oracle.
pub const R649_432FE0_REAL_GLOW_CENSUS: [[u32; 3]; 7] = [
    [8, 16, 0],
    [8, 16, 0],
    [8, 16, 0],
    [8, 16, 0],
    [8, 16, 0],
    [0, 0, 0],
    [8, 16, 0],
];
/// Round 649 a7: the outer caller guard of sub_435BD0 / sub_436430 that does
/// not depend on call arguments.  Row = [racers, *(u32*)(r+0x90C)!=0,
/// byte[r+4]!=0, (byte[r+0x1F8]&0x40)==0, (byte[r+0x1F8]&0x20)!=0].  The first
/// four conditions pass for all 48 racers; only the glow_a enable bit (0x20)
/// is 0 for all 48, matching the zero +0x6EC/+0x764/+0x5F4/+0x66C pointers.
pub const R649_432FE0_OUTER_GATE: [[u32; 5]; 7] = [
    [8, 8, 8, 8, 0],
    [8, 8, 8, 8, 0],
    [8, 8, 8, 8, 0],
    [8, 8, 8, 8, 0],
    [8, 8, 8, 8, 0],
    [0, 0, 0, 0, 0],
    [8, 8, 8, 8, 0],
];
/// Six direct E8 call sites of 0x432FE0 in the retail .code: 0x435D83
/// (435BD0: racer+0x6EC), 0x436089 (435BD0: racer+0x5F4), 0x4362C5 (435BD0:
/// secondary+0x1F4), and the same three in 436430 at 0x436611, 0x4366D4,
/// 0x436880.  No indirect pointer hit exists in the dumps (Round 648).
pub const R649_432FE0_CALLSITES: [u32; 6] = [
    0x0043_5D83,
    0x0043_6089,
    0x0043_62C5,
    0x0043_6611,
    0x0043_66D4,
    0x0043_6880,
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn gstate() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }

    fn fb(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    fn golden_v3(value: &Value, key: &str) -> [f32; 3] {
        let a = value[key].as_array().unwrap();
        [
            a[0].as_f64().unwrap() as f32,
            a[1].as_f64().unwrap() as f32,
            a[2].as_f64().unwrap() as f32,
        ]
    }

    fn view_from_golden(state: &Value) -> R592View {
        let c = &state["instances"]["camera_pose"][0];
        R592View::from_camera(
            golden_v3(c, "position"),
            golden_v3(c, "right"),
            golden_v3(c, "up"),
            golden_v3(c, "forward"),
        )
    }

    #[test]
    fn e1f10_view_from_golden_camera_matches_dump_bits() {
        let p = pairfinal();
        let view = view_from_golden(&p);
        assert_eq!(
            view.translation.map(f32::to_bits),
            R592_DUMP_VIEW_TRANSLATION_BITS,
            "0x828FE8+56..64 translation (pairfinal tick 559)"
        );
        assert_eq!(
            view.matrix.map(f32::to_bits),
            R592_DUMP_VIEW_MATRIX_BITS,
            "0x828FE8+68..104 view matrix (pairfinal tick 559)"
        );
        let s = &p["scalars"];
        assert_eq!(s["projection.h"].as_f64().unwrap() as f32, R592_PROJ_H);
        assert_eq!(s["projection.v"].as_f64().unwrap() as f32, R592_PROJ_V);
        assert_eq!(s["display.screen_width"].as_u64().unwrap(), 3840);
        assert_eq!(s["display.screen_height"].as_u64().unwrap(), 2160);
        // The five clip-limit globals, decoded from their raw dump words.
        assert_eq!(R592_CLIP_MIN_X.to_bits(), 0x0000_0000);
        assert_eq!(R592_CLIP_MAX_X.to_bits(), 0x4570_0000);
        assert_eq!(R592_CLIP_MIN_Y.to_bits(), 0x42f0_0000);
        assert_eq!(R592_CLIP_MAX_Y.to_bits(), 0x44ff_0000);
        assert_eq!(R592_DEPTH_LIMIT.to_bits(), 0x3f80_0000);
        assert_eq!(R592_CENTER_X.to_bits(), 0x44f0_0000);
        assert_eq!(R592_CENTER_Y.to_bits(), 0x447f_0000);
    }

    #[test]
    fn e1f10_five_light_sprites_match_pairfinal_dump() {
        let p = pairfinal();
        let view = view_from_golden(&p);
        let mut checked = 0usize;
        for o in &R592_LIGHT_OBSERVED {
            let name = format!("block {} light {}", o.block, o.light);
            let sprite = r592_e1f10_light(&view, o.raw, &R592_LIGHT_TABLE_13)
                .unwrap_or_else(|| panic!("{name}: depth guard/clip rejected"));
            assert_eq!(o.a5, 13, "{name}: table index");
            assert_eq!(R592_LIGHT_TABLE_13.scale, 0.0);
            assert_eq!(sprite.clip, 0, "{name}: base clip code");
            assert_eq!(sprite.color_raw, o.color_raw, "{name}: raw colour");
            assert_eq!(sprite.color_scaled, o.color_scaled, "{name}: scaled colour");
            let od = fb(o.depth_bits);
            // The dump's own depth word reproduces its rhw word bit-exactly;
            // the view matrix at capture time is a hair newer than the one
            // the light was projected with, so `sprite.rhw` is only close.
            assert_eq!(
                r592_e1f10_rhw(od).to_bits(),
                o.rhw_bits,
                "{name}: rhw from dump depth"
            );
            assert!(
                (sprite.rhw - fb(o.rhw_bits)).abs() <= 2e-6,
                "{name}: rhw {} vs dump {}",
                sprite.rhw,
                fb(o.rhw_bits)
            );
            assert!(
                (sprite.depth - od).abs() <= 0.008,
                "{name}: depth {} vs dump {}",
                sprite.depth,
                od
            );
            let ox = fb(o.x_bits);
            let oy = fb(o.y_bits);
            assert!(
                (sprite.x - ox).abs() <= 0.02,
                "{name}: x {} vs dump {}",
                sprite.x,
                ox
            );
            assert!(
                (sprite.y - oy).abs() <= 0.05,
                "{name}: y {} vs dump {}",
                sprite.y,
                oy
            );
            // scale 0 -> sin/cos products are zero -> all four corners collapse
            // onto the base screen-space point, exactly as in the dump.
            for corner in &sprite.corners {
                assert_eq!(corner[0].to_bits(), sprite.x.to_bits(), "{name}: corner x");
                assert_eq!(corner[1].to_bits(), sprite.y.to_bits(), "{name}: corner y");
            }
            for corner in &sprite.second_corners {
                assert_eq!(corner[0].to_bits(), sprite.x.to_bits(), "{name}: 2nd x");
                assert_eq!(corner[1].to_bits(), sprite.y.to_bits(), "{name}: 2nd y");
            }
            checked += 1;
        }
        assert_eq!(checked, 5);
        assert_eq!(R592_DUMP_POOL_8AA3A4, 0, "4E41B0 initial state absent");
        assert_eq!(R592_DUMP_POOL_8AA3F4, 0, "4E41B0 radial state absent");
    }

    #[test]
    fn e1f10_alpha_colour_and_depth_guard_use_dump_values() {
        for o in &R592_LIGHT_OBSERVED {
            let d = fb(o.depth_bits);
            let factor = r592_e1f10_alpha_factor(d);
            assert_eq!(
                r592_scale_color(0xffe0_e027, factor),
                o.color_scaled,
                "block {} light {}: alpha factor {factor}",
                o.block,
                o.light
            );
            assert!(r592_e1f10_depth_ok(d));
        }
        assert_eq!(r592_e1f10_alpha_factor(fb(0x4325_5607)), 91);
        assert_eq!(r592_scale_color(0xffe0_e027, 91), 0x5a4f_4f0d);
        assert_eq!(r592_e1f10_alpha_factor(fb(0x436e_2e2d)), 18);
        assert_eq!(r592_scale_color(0xffe0_e027, 18), 0x110f_0f02);
        assert_eq!(r592_e1f10_alpha_factor(fb(0x42ad_c9d1)), 169);
        assert_eq!(r592_scale_color(0xffe0_e027, 169), 0xa893_9319);
        assert_eq!(r592_e1f10_alpha_factor(fb(0x4370_6f65)), 16);
        assert_eq!(r592_scale_color(0xffe0_e027, 16), 0x0f0e_0e02);
        assert_eq!(r592_e1f10_alpha_factor(fb(0x42ba_9e20)), 163);
        assert_eq!(r592_scale_color(0xffe0_e027, 163), 0xa28e_8e18);
        // The 1.0 and 256.0 endpoints of the SLODWORD guard.
        assert!(r592_e1f10_depth_ok(1.0));
        assert!(r592_e1f10_depth_ok(256.0));
        assert!(!r592_e1f10_depth_ok(fb(0x3f7f_ffff)));
        assert!(!r592_e1f10_depth_ok(fb(0x4380_0001)));
    }

    #[test]
    fn road_hit_quads_normals_and_pointer_chains_match_pairfinal_dump() {
        let p = pairfinal();
        let racers = p["instances"]["racers"].as_array().unwrap();
        assert_eq!(racers.len(), R592_ROAD_HITS.len());
        for (idx, h) in R592_ROAD_HITS.iter().enumerate() {
            let r = &racers[idx];
            assert_eq!(r["road_node"].as_i64().unwrap() as i32, h.road_node);
            assert_eq!(
                r["road_query_block_index"].as_u64().unwrap() as u32,
                h.block
            );
            assert_eq!(h.block, r592_road_block_index(h.road_node as u32));
            assert_eq!(h.block_ptr, r592_road_block_ptr(h.block));
            assert_eq!(r["road_block_ptr"].as_u64().unwrap() as u32, h.block_ptr);
            assert_eq!(r["road_polygon_ptr"].as_u64().unwrap() as u32, h.cell_va);
            assert_eq!(
                r["road_polygon_indices_ptr"].as_u64().unwrap() as u32,
                h.indices_va
            );

            let quad = h.quad_bits.map(|v| v.map(fb));
            let qx = fb(h.query_bits[0]);
            let qz = fb(h.query_bits[2]);
            assert!(
                r592_439fe0_quad_contains(qx, qz, &quad),
                "racer {idx}: road_query_point is inside the hit quad"
            );
            assert!(r592_439fe0_block_bbox_contains(
                qx,
                qz,
                fb(h.bbox_bits[0]),
                fb(h.bbox_bits[1]),
                fb(h.bbox_bits[2]),
                fb(h.bbox_bits[3])
            ));

            let (normal, forward) = r592_439fe0_decode_w6(h.six_words);
            assert_eq!(
                normal.map(f32::to_bits),
                h.normal_bits,
                "racer {idx}: sub_439FE0 decoded normal"
            );
            assert_eq!(
                forward.map(f32::to_bits),
                h.forward_bits,
                "racer {idx}: sub_439FE0 decoded forward"
            );
            assert_eq!(
                golden_v3(r, "road_hit_normal").map(f32::to_bits),
                h.normal_bits
            );
            assert_eq!(
                golden_v3(r, "road_hit_forward").map(f32::to_bits),
                h.forward_bits
            );

            // v23 = v36[15] + 13 * *(u16*)(v22+10)
            assert_eq!(
                h.polygon_index_base + 13 * h.polygon_index_count,
                h.indices_va,
                "racer {idx}: 13-byte polygon index record"
            );
            for k in 0..4 {
                assert_eq!(
                    h.vertex_ptr[k],
                    h.vertex_base + 12 * u32::from(h.indices[k]),
                    "racer {idx}: vertex {k} pointer = vertex_base + 12*index"
                );
                let key = format!("road_hit_vertex_{k}_ptr");
                assert_eq!(
                    r.get(key.as_str()).unwrap().as_u64().unwrap() as u32,
                    h.vertex_ptr[k]
                );
            }
        }
    }

    #[test]
    fn clip_flags_and_partial_gates_match_pairfinal_dump() {
        // Shared box of 0x680F78..0x680F94: x 0..3840, y 120..2040, w 0..1.
        assert_eq!(r592_clip_flags(1920.0, 1020.0, 0.5), 0);
        assert_eq!(r592_clip_flags(-1.0, 1020.0, 0.5), 1);
        assert_eq!(r592_clip_flags(4000.0, 1020.0, 0.5), 2);
        assert_eq!(r592_clip_flags(1920.0, -1.0, 0.5), 8);
        assert_eq!(r592_clip_flags(1920.0, 3000.0, 0.5), 4);
        assert_eq!(r592_clip_flags(1920.0, 1020.0, 1.0), 16);
        assert_eq!(r592_clip_flags(1920.0, 1020.0, -0.1), 16);
        assert_eq!(r592_clip_flags(-1.0, -1.0, 0.5), 9);
        assert_eq!(r592_clip_flags(0.0, 120.0, 0.0), 0);
        assert_eq!(r592_clip_flags(3840.0, 2040.0, 0.5), 0);

        // 4E41B0's centre guard only looks at the global depth limit.
        assert!(r592_e41b0_center_depth_guard(0x3f80_0000));
        assert!(!r592_e41b0_center_depth_guard(0x3f7f_ff00));
        assert!(r592_e41b0_center_visible(1920, 1020, 0x3f80_0000));
        assert!(!r592_e41b0_center_visible(1920, 1020, 0x3f7f_ff00));
        assert!(!r592_e41b0_center_visible(-1, 1020, 0x3f80_0000));
        assert!(!r592_e41b0_center_visible(1920, 2041, 0x3f80_0000));

        // 4E41B0 gate observed at tick 559 (dword_687BBC = 0): closed.
        assert_eq!(R592_DUMP_687BBC, 0);
        assert!(!r592_e41b0_gate_open(0, 0, R592_DUMP_687BBC));
        assert!(r592_e41b0_gate_open(0, 0, 0x00e0_e0c8));
        assert!(!r592_e41b0_gate_open(1, 0, 0x00e0_e0c8));
        assert_eq!(R592_DUMP_687BB4_BITS, 0x457d_4991);
        assert_eq!(R592_DUMP_687BB8_BITS, 0x4407_17ac);
        assert_eq!(R592_DUMP_687BC0, 0);
        // 4E41B0's three 20-entry radial tables (dump 0x5BCE98 / 0x5BCDF8 /
        // 0x5BCE48) have the expected endpoints.
        assert_eq!(fb(R592_E41B0_ALPHA_WEIGHTS_BITS[0]), 1.0);
        assert_eq!(fb(R592_E41B0_ALPHA_WEIGHTS_BITS[19]), 0.0);
        assert_eq!(fb(R592_E41B0_RADIAL_OFFSETS_BITS[0]), 0.08);
        assert_eq!(fb(R592_E41B0_RADIAL_OFFSETS_BITS[19]), 1.0);
        assert_eq!(fb(R592_E41B0_RADIAL_SCALE_BITS[19]), 1.0);

        // 4D8050 caller gate: dword_7C4BF4 == 3 is false at tick 559; its
        // 0x5BBFFC..0x5BC074 globals are zero (checked by verify_dump.py).
        assert_eq!(R592_DUMP_7C4BF4, 0);
        assert_ne!(R592_DUMP_7C4BF4, 3);
        assert_eq!(R592_DUMP_7C4CA0, 0);

        // 432FE0: the view object field 33 is 0; clamping it gives
        // 0x37800080 and 1.0/f32 == 65535.0 (0x477fff00).
        assert_eq!(R592_DUMP_VIEW_32, 460);
        assert_eq!(R592_DUMP_VIEW_33, 0);
        let (limited, inv) = r592_432fe0_depth_clamp(R592_DUMP_VIEW_33);
        assert_eq!(limited, 931_135_616);
        assert_eq!(limited as u32, 0x3780_0080);
        assert_eq!(inv, 65535.0);
        assert_eq!(inv.to_bits(), 0x477f_ff00);
        assert_eq!(f32::from_bits(limited as u32), 1.525_902_189_314_365_4e-5);
        assert_eq!(r592_432fe0_depth_clamp(0x3f80_0000), (0x3f80_0000, 1.0));
        assert_eq!(
            r592_432fe0_depth_clamp(R592_DEPTH_FLOOR_BITS + 1).0,
            R592_DEPTH_FLOOR_BITS + 1
        );
        // Both tick snapshots: all 8 racers have glow_a_mode == glow_b_mode == 0,
        // so the two call sites (435BD0 / 436430) never reach sub_432FE0.
        let mut racers_checked = 0usize;
        for state in [pairfinal(), gstate()] {
            for r in state["instances"]["racers"].as_array().unwrap() {
                assert_eq!(r["glow_a_mode"].as_u64().unwrap(), 0);
                assert_eq!(r["glow_b_mode"].as_u64().unwrap(), 0);
                racers_checked += 1;
            }
        }
        assert_eq!(racers_checked, 16);
        assert_eq!(R592_DUMP_681DD8, 0);
    }

    #[test]
    fn r647_432fe0_real_glow_structs_are_not_the_view_object() {
        assert_eq!(R647_432FE0_RACER_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        for row in R647_432FE0_GLOW_WORD32.iter() {
            assert!(row.iter().all(|&x| x == 0));
        }
        for row in R647_432FE0_GLOW_WORD33.iter() {
            assert!(row.iter().all(|&x| x == 0));
        }
        // The 0x828FE8 camera view object (result[32] = 460) is a different
        // layout; the real callers' 16 glow structs per racer-bearing dump all take
        // the non-perspective branch because result[32] is zero.
        assert_eq!(R592_DUMP_VIEW_32, 460);
        assert_eq!(R592_DUMP_VIEW_33, 0);
    }

    #[test]
    fn r648_z6_432fe0_complete_caller_gate_and_buffers_are_dormant() {
        // Round 648 z6 rescan (docs/data/round648_z6_rescan.json): the two
        // callers guard on three things at once.  For every racer in the six
        // race dumps (48 racers) byte+0x1F8 has bit 5 clear, the first dword
        // of both inline glow structs is zero, and neither tail (+0x764 /
        // +0x66C) is non-zero, so the callee is not reached at all.
        for di in 0..7 {
            let c = R648_432FE0_GATE_COUNTS[di];
            assert_eq!(c[0], R647_432FE0_RACER_COUNT[di]);
            assert_eq!(&c[1..], &[0, 0, 0, 0, 0]);
            assert_eq!(R648_432FE0_681DD8[di], 0);
            assert_eq!(R648_432FE0_681DD4[di], 0);
            assert_eq!(R648_432FE0_OUT_655BA0_NONZERO[di], 0);
            assert_eq!(R648_432FE0_IN_659250_NONZERO[di], 0);
        }
        // 48 + 0 + 48 racers over the seven dumps.
        assert_eq!(
            R648_432FE0_GATE_COUNTS.iter().map(|c| c[0]).sum::<u32>(),
            48
        );
        // The (single) data-dword hit of 0x432FE0 in each dump is inside a
        // 512-dword constant blob (only that one dword is in code range), not
        // a function-pointer table: no indirect caller dispatch exists.
        assert_eq!(R647_432FE0_GLOW_WORD32.len(), 6);
        assert_eq!(R647_432FE0_GLOW_WORD33.len(), 6);
    }

    #[test]
    fn r649_a7_432fe0_seven_dump_oracle_and_outer_gate() {
        assert_eq!(R649_432FE0_ORACLE.len(), 26);
        assert_eq!(R649_432FE0_ORACLE_SCENARIOS, 26);
        assert_eq!(R649_432FE0_ORACLE_DIFFS, 0);
        let case = |name: &str| {
            R649_432FE0_ORACLE
                .iter()
                .find(|c| c.scenario == name)
                .unwrap_or_else(|| panic!("missing oracle scenario {name}"))
        };
        // Live gate, re-scanned: all 48 racers pass the argument-independent
        // outer guard, but glow_a's enable bit is clear and both inline glow
        // structs are entirely zero (36 dwords x 96 structs).
        let mut racers = 0u32;
        for di in 0..7 {
            let g = R649_432FE0_OUTER_GATE[di];
            racers += g[0];
            assert_eq!(g[1..4], [g[0], g[0], g[0]]);
            assert_eq!(g[4], 0);
            assert_eq!(R649_432FE0_REAL_GLOW_CENSUS[di][0], g[0]);
            assert_eq!(R649_432FE0_REAL_GLOW_CENSUS[di][1], g[0] * 2);
            assert_eq!(R649_432FE0_REAL_GLOW_CENSUS[di][2], 0);
        }
        assert_eq!(racers, 48);
        assert_eq!(
            R649_432FE0_CALLSITES,
            [0x435d83, 0x436089, 0x4362c5, 0x436611, 0x4366d4, 0x436880]
        );

        // Non-perspective (result[32] == 0): the observed live glow structs
        // are all zero; the 26 scenarios inject identity/rotation, translation,
        // colours, vertices and the 32 B a5 scale fields into scratch.
        assert_eq!(case("n_real_zero_glow").rec0[1], 0x0010_0010);
        assert_eq!(case("n_front_1").rec0[3], 0x3f20_0000);
        assert_eq!(case("n_front_1").rec0[4], 0x3f40_0000);
        assert_eq!(case("n_front_fade").rec0[5], 0x0408_0c11);
        assert_eq!(case("n_zero_z").rec0[1], 0x0010_001a);
        assert_eq!(case("n_back").rec0[6], 0x3b47_535f);
        assert_eq!(case("n_back_nocolorb").rec0[6], 0);
        assert_eq!(case("n_clip_xpos").rec0[1], 0x0010_0002);
        assert_eq!(case("n_clip_xyneg").rec0[1], 0x0010_0009);
        assert_eq!(case("n_z25").rec0[1], 0x0010_0020);
        assert_eq!(case("n_z15").rec0[5], 0x0810_1921);
        assert_eq!(case("n_matrix_row").rec0[3], 0x3f80_0000);
        assert_eq!(case("n_translate").rec0[3], 0x3f2e_29f8);

        // The z<1 clamp to 1.0 depends on (dword_8287C0 & 6) == 0; the same
        // vertex gives a5_scale*z when that gate is patched off.
        assert_eq!(case("n_front_fade").rec0[0], 0x3f80_0000);
        assert_eq!(case("n_global_gate_off").rec0[0], 0x3f00_0000);
        assert_eq!(case("n_front_1").rec0[0], 0x3f80_0000);
        assert_eq!(case("n_inside").rec0[0], 0x40a0_0000);

        // Perspective branch: floor clamp 0x37800080 -> 1/f32 = 65535.0; the
        // 0x37800080 / 0x37800081 pair shows the x87 reciprocal bit result.
        assert_eq!(case("p_clamp_floor").rec0[3], 0x3f00_0000);
        assert_eq!(case("p_floor_exact").rec0[3], 0x4680_0080);
        assert_eq!(case("p_floor_exact").rec0[4], 0x4600_0180);
        assert_eq!(case("p_floor_plus1").rec0[3], 0x4680_007f);
        assert_eq!(case("p_floor_plus1").rec0[4], 0x4600_017f);
        assert_eq!(case("p_invw_2").rec0[3], 0x3e80_0000);
        assert_eq!(case("p_invw_2").rec0[4], 0x3f20_0000);
        assert_eq!(case("p_invw_1").rec0[6], 0x5566_7788);
        assert_eq!(case("p_two").rec1[5], 0x1122_3344);
        assert_eq!(case("p_back").rec0[6], 0x5566_7788);
        assert_eq!(case("p_z25").rec0[1], 0x0010_0020);

        // a2 == 2: second record at +28, a5 advanced by 32; EAX = last a5.
        assert_eq!(case("n_two").eax, 0x1001_3020);
        assert_eq!(case("n_two").rec1[2], 0x1001_3020);
        assert_eq!(case("n_two").rec1[0], 0x4080_0000);
        assert_eq!(case("p_two").eax, 0x1001_3020);
        assert_eq!(case("p_two").rec1[2], 0x1001_3020);
        // a2 == 0: no records written; EAX is the glow pointer (non-persp) or
        // the clamped/loaded result[33] (perspective) left in EAX.
        assert_eq!(case("n_count0").eax, 0x1001_0000);
        assert_eq!(case("p_count0").eax, 0x4000_0000);
    }
}
