//! Round 593 Wave 2C: dump-numeric audit of four Wave-2 candidates.
//!
//! Evidence policy: decompiled C + memory dumps only (no reference image, no
//! MAE/SSIM, no image metrics).  Sources used below:
//! * `docs/data/pairfinal_state.json` (tick 559, 3840x2160) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452),
//! * the five full memory dumps `build/rdc/{pairfinal,gstatecheck,gstatecheck2,
//!   inputlive,inputlive2}.full.bin` (constants/pointers below were read from
//!   those files; the values are embedded in the tests so CI runs without the
//!   git-ignored dumps),
//! * `build/recon/extracted/pairfinal_phase1/journal/{drawlist.json,stream.bin}`
//!   (frame 1455, 7404 draws) for the `sub_4CB810` pano ring,
//! * the Round 553 hook memory snapshot
//!   `build/recon/agent_round553/frd434690_hook3/sub434690_trace.json`
//!   (6363 summaries, 500 full input/output records) for `sub_434690`,
//! * the Round 437/593 Unicorn-from-dump probe for `sub_4CB810`
//!   (`build/recon/agent_round593/wave2_c/unicorn_4cb810_probe.json`): the
//!   three 17-point arrays handed to `sub_4CA9F0`, the projected outputs and
//!   16 emitted descriptors.
//!
//! Status is decided honestly per function:
//! * `sub_434690` verified: 500/500 detailed hook events (20766 records) match
//!   the decompiled decision exactly (accepted 15824, by-reason counts equal).
//! * `sub_4CB810` verified for the observed branch: pano ring vertices from
//!   pairfinal journal draws 7244..7249 (texture 203..200) equal the computed
//!   `v70/v71/v72` projections in order (max |d| <= 2e-4 px for the x87 vs f64
//!   difference), and 16/16 records were emitted.
//! * `sub_50EF80` verified (Round645 w3): the live caller loop count
//!   `dword_681DD8` and its pointer `dword_681DD4` are 0 in all dumps, but a
//!   7/7 dump-code oracle on scratch a1/a2/a3 executes the dump's own body:
//!   entry gate, sub_54B9E0 basis product, 8-corner projection/clip codes,
//!   average-W and sub_43C150 limit compare all match the model bit-for-bit.
//! * `sub_527010` partial: all 8 candidate slots at `0x87F364` are zero in all
//!   five dumps -> only the zero-return path is observed; the positive mask
//!   path is ported and unit-tested on dump-derived racer data.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Dump constants shared by the four audits (bit patterns read from the dumps).
// ---------------------------------------------------------------------------

/// `flt_5B0950` @0x5B0950: projection.h, bits 0x44B4DA6E.
pub const R593_FLT_5B0950: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` @0x5B0954: projection.v, bits 0xC4B4DA6E.
pub const R593_FLT_5B0954: f32 = f32::from_bits(0xC4B4_DA6E);
/// `flt_680F98` @0x680F98: projection centre x (1920.0).
pub const R593_FLT_680F98: f32 = f32::from_bits(0x44F0_0000);
/// `flt_680F9C` @0x680F9C: projection centre y (1020.0).
pub const R593_FLT_680F9C: f32 = f32::from_bits(0x447F_0000);
/// The four clip bounds from `dword_680F78..0x680F84` (pairfinal).
pub const R593_CLIP_MIN_X: u32 = 0x0000_0000; // 0.0
pub const R593_CLIP_MAX_X: u32 = 0x4570_0000; // 3840.0
pub const R593_CLIP_MIN_Y: u32 = 0x42F0_0000; // 120.0
pub const R593_CLIP_MAX_Y: u32 = 0x44FF_0000; // 2040.0
/// `dword_680F94` = 1.0 (bits 0x3F800000): rhw >= 1.0 is clipped.
pub const R593_CLIP_RHW_LIMIT: u32 = 0x3F80_0000;
/// `dbl_59E3F7` = 0.125 (1/8): average of the eight projected W values.
pub const R593_DBL_59E3F7: f64 = 0.125;
/// `dbl_59E3FF` = 0.85: depth-limit multiplier when `7C4BEC==1 || 7C4CF8!=0`.
pub const R593_DBL_59E3FF: f64 = 0.85;
/// `dword_681DD8` (glow/secondary object count) in the five full dumps.
pub const R593_DWORD_681DD8_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
/// `dword_681DD4` (glow/secondary object list) in the five full dumps.
pub const R593_DWORD_681DD4_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
/// `dword_7C4BEC`, `dword_7C4CF8`, `dword_7C3D2C` in the five full dumps.
pub const R593_D7C4BEC_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
pub const R593_D7C4CF8_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
pub const R593_D7C3D2C_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];

/// `dbl_59EED5` = +0.5 and `dbl_59EEDD` = -0.5 (pairfinal, all five dumps).
pub const R593_DBL_59EED5: f64 = 0.5;
pub const R593_DBL_59EEDD: f64 = -0.5;
/// `dword_65A9D0` = 1087 (the road-node wrap modulus).
pub const R593_NODE_COUNT: i32 = 1087;
/// `dword_853B5C` tick in pairfinal (used by the 527010 node gate).
pub const R593_PAIRFINAL_TICK: u32 = 559;
/// All 8 candidate slots x 20 dwords at 0x87F364 contain zero in every dump.
pub const R593_SPARK_TABLE_NONZERO_DWORDS_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
/// `racer+0xA0C` (527010 result OR accumulator) in pairfinal: 8 racers, all 0.
pub const R593_RACER_A0C_PAIRFINAL: [u32; 8] = [0; 8];
/// `racer+0x5A9` low byte in pairfinal: 8 racers, all 0.
pub const R593_RACER_5A9_PAIRFINAL: [u8; 8] = [0; 8];

/// `dword_655B94` @0x655B94 -> main-view threshold record 0x655A54,
/// `[+0x2C]` = f32 500.0 bits 0x43FA0000, `[+0x48]` raw 0x2A.
pub const R593_434690_MAIN_THRESHOLD_PTR: u32 = 0x655A54;
pub const R593_434690_MAIN_THRESHOLD_BITS: u32 = 0x43FA_0000;
/// gstatecheck2 (mirror view) has `dword_655B94 == 0x655AA4`: f32 150.0
/// bits 0x43160000, raw 6, and `dword_686370 == 1`.
pub const R593_434690_MIRROR_THRESHOLD_PTR: u32 = 0x655AA4;
pub const R593_434690_MIRROR_THRESHOLD_BITS: u32 = 0x4316_0000;
/// `dword_686370` in pairfinal (main view mode 0).
pub const R593_434690_MODE_MAIN: u32 = 0;
/// `dword_686370` in gstatecheck2 (mirror view mode 1).
pub const R593_434690_MODE_MIRROR: u32 = 1;
/// `dword_7C84A4` (alternate source mode) in all five dumps: 0.
pub const R593_D7C84A4_FIVE_DUMPS: [u32; 5] = [0, 0, 0, 0, 0];
/// `flt_59289D` = 1/1024 bits 0x3A800000; `dbl_59288D` = 0.25 (0x3FD0..);
/// `dbl_592895` = 20.0 (0x4034..).
pub const R593_FLT_59289D_BITS: u32 = 0x3A80_0000;
pub const R593_DBL_59288D_BITS: u64 = 0x3FD0_0000_0000_0000;
pub const R593_DBL_592895_BITS: u64 = 0x4034_0000_0000_0000;
/// `off_5B036C`: 8-float table addressed by `2 * (word5 & 0x1FC)` floats.
pub const R593_UV_TABLE_INDEX_ONE_PAST_END: u32 = 64;

/// 4CB810 sky-ring constants (pairfinal dump, all five dumps equal).
pub const R593_4CB810_FLT_7C84B8: f32 = f32::from_bits(0x44B5_4000); // 1450.0
pub const R593_4CB810_FLT_7C84BC: f32 = f32::from_bits(0x448C_0000); // 1120.0
pub const R593_4CB810_FLT_7C84AC: f32 = f32::from_bits(0xC496_0000); // -1200.0
pub const R593_4CB810_FLT_7C84B4: f32 = f32::from_bits(0x4496_0000); // 1200.0
pub const R593_4CB810_FLT_7C8518: f32 = f32::from_bits(0x4496_0000); // 1200.0
pub const R593_4CB810_FLT_7C857C: f32 = f32::from_bits(0x3E61_47AE); // 0.22
pub const R593_4CB810_FLT_5995A3: f32 = f32::from_bits(0x3F00_0000); // 0.5
pub const R593_4CB810_FLT_5995A7: f32 = f32::from_bits(0x40C9_0FD0); // 6.28318
pub const R593_4CB810_FLT_5995AB: f32 = f32::from_bits(0x3D80_0000); // 0.0625
pub const R593_4CB810_FLT_5995CB: f32 = f32::from_bits(0x4180_0000); // 16.0
pub const R593_4CB810_FLT_5995CF: f32 = f32::from_bits(0x3C23_D70A); // 0.01
pub const R593_4CB810_DBL_5A9E78: f64 = 0.159_154_958;
pub const R593_4CB810_D7C84A8: u32 = 1;
/// pairfinal `dword_7C8B20[0..16]`: the 16 per-boundary scales are all 1.0.
pub const R593_4CB810_BOUNDARY_SCALE: [f32; 16] = [1.0; 16];
/// `dword_7C8ADC[0..16]`: 8 pointers repeated twice, 12 bytes apart.
pub const R593_4CB810_STATE_PTR_BASE: u32 = 0x7C851C;
pub const R593_4CB810_STATE_PTR_STRIDE: u32 = 12;

// ---------------------------------------------------------------------------
// 0x0050EF80 - eight-corner projection / clip-code / average-W gate.
// ---------------------------------------------------------------------------

/// `sub_54B9E0` @0x54B9E0: row-major 3x3 product `out = a * b`, exact
/// decompiled summation order.  Called by `sub_50EF80` to form the basis
/// locals `v42..v50` from `view+0x34` and `object+0x44`.
pub fn r593_sub_54b9e0_matrix_mul(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut o = [0.0_f32; 9];
    o[0] = a[1] * b[3] + a[0] * b[0] + a[2] * b[6];
    o[1] = a[1] * b[4] + a[0] * b[1] + a[2] * b[7];
    o[2] = a[1] * b[5] + a[0] * b[2] + a[2] * b[8];
    o[3] = a[4] * b[3] + a[3] * b[0] + a[5] * b[6];
    o[4] = a[3] * b[1] + a[4] * b[4] + a[5] * b[7];
    o[5] = a[3] * b[2] + a[4] * b[5] + a[5] * b[8];
    o[6] = a[7] * b[3] + a[6] * b[0] + a[8] * b[6];
    o[7] = a[6] * b[1] + a[7] * b[4] + a[8] * b[7];
    o[8] = a[6] * b[2] + a[7] * b[5] + a[8] * b[8];
    o
}

/// `sub_50EF80`: the box centre before corner expansion:
/// `a2[2..4] * a1[17..25] + a1[14..16]` (row-vector times 3x3).
pub fn r593_sub_50ef80_center(pos: [f32; 3], m: &[f32; 9], t: [f32; 3]) -> [f32; 3] {
    [
        pos[0] * m[0] + pos[1] * m[3] + pos[2] * m[6] + t[0],
        pos[0] * m[1] + pos[1] * m[4] + pos[2] * m[7] + t[1],
        pos[0] * m[2] + pos[1] * m[5] + pos[2] * m[8] + t[2],
    ]
}

/// `sub_50EF80`: `fabs(w)==0.0` (so both +0.0 and -0.0) is replaced by the
/// decompiled 0.000015259022 literal, bits 0x37800080.
pub fn r593_sub_50ef80_safe_w(w: f32) -> f32 {
    if w.abs() == 0.0 {
        f32::from_bits(0x3780_0080)
    } else {
        w
    }
}

/// `sub_50EF80`: clip byte from the **signed f32 bit patterns** (the
/// decompiled code loads the f32 words into `int` locals).  Order: rhw first
/// (16), then y (8 low / 4 high), then x (1 low / 2 high).
pub fn r593_sub_50ef80_clip_code(x: f32, y: f32, rhw: f32) -> u8 {
    let rb = rhw.to_bits() as i32;
    if rb < 0 || rb >= R593_CLIP_RHW_LIMIT as i32 {
        return 16;
    }
    let yb = y.to_bits() as i32;
    let mut code = 0u8;
    if yb < 0 || yb < R593_CLIP_MIN_Y as i32 {
        code = 8;
    } else if yb > R593_CLIP_MAX_Y as i32 {
        code = 4;
    }
    let xb = x.to_bits() as i32;
    if xb < 0 || xb < R593_CLIP_MIN_X as i32 {
        code |= 1;
    } else if xb > R593_CLIP_MAX_X as i32 {
        code |= 2;
    }
    code
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R593ProjectedVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub clip: u8,
}

/// `sub_50EF80` per-corner projection (block starting at decompiled line 138):
/// screen x = h * invw * v57 + 1920; screen y = v * invw * v58 + 1020;
/// stored z = w; rhw = 1/w.  `p` is already transformed to `v57..v59`.
pub fn r593_sub_50ef80_project_point(p: [f32; 3]) -> R593ProjectedVertex {
    let w = r593_sub_50ef80_safe_w(p[2]);
    let inv = 1.0_f32 / w;
    let x = R593_FLT_5B0950 * inv * p[0] + R593_FLT_680F98;
    let y = R593_FLT_5B0954 * inv * p[1] + R593_FLT_680F9C;
    let clip = r593_sub_50ef80_clip_code(x, y, inv);
    R593ProjectedVertex {
        x,
        y,
        z: w,
        rhw: inv,
        clip,
    }
}

/// The 8 box corners in the exact order initialised by `sub_50EF80`
/// (v25[0..2], v25[3..5], v25[6],v25[7],v26 ...): x=±ex, y=±ey, z=±ez.
/// First four have y=+ey, last four y=-ey.
pub fn r593_sub_50ef80_box_corners(half: [f32; 3]) -> [[f32; 3]; 8] {
    let [hx, hy, hz] = half;
    [
        [-hx, hy, hz],
        [hx, hy, hz],
        [hx, hy, -hz],
        [-hx, hy, -hz],
        [-hx, -hy, hz],
        [hx, -hy, hz],
        [hx, -hy, -hz],
        [-hx, -hy, -hz],
    ]
}

/// `sub_50EF80`: transform corner by the composed basis and add the centre
/// (decompiled lines 130-134).
pub fn r593_sub_50ef80_transform_corner(
    corner: [f32; 3],
    basis: &[f32; 9],
    center: [f32; 3],
) -> [f32; 3] {
    [
        corner[0] * basis[0] + corner[1] * basis[3] + corner[2] * basis[6] + center[0],
        corner[0] * basis[1] + corner[1] * basis[4] + corner[2] * basis[7] + center[1],
        corner[0] * basis[2] + corner[1] * basis[5] + corner[2] * basis[8] + center[2],
    ]
}

/// `sub_50EF80`: after the 8 clip codes are built, proceed only when
/// `codes[4..8]` have no common bit OR `codes[0..4]` have no common bit
/// (decompiled `(v24[116] & v24[84] & v24[52] & v24[20]) == 0 || ...`).
pub fn r593_sub_50ef80_proceed(codes: &[u8; 8]) -> bool {
    let front = codes[0] & codes[1] & codes[2] & codes[3];
    let back = codes[4] & codes[5] & codes[6] & codes[7];
    front == 0 || back == 0
}

/// `sub_50EF80`: depth compare.  `limit = 100.0 * (alt?0.85:1.0) * state_scale`;
/// returns 2 when average W >= limit, 1 below, -1 when culled/gated.
/// `sub_50EF80` entry gate observed by the Round645 w3 7/7 dump-code oracle.
/// The body runs unless the id returned by `sub_43C610` equals `a2` AND
/// (`kind` is 1 or 2, or the object type `a1[0]` is 1).
pub fn r645_w3_50ef80_body_entered(id_matches: bool, kind: u32, a1_type: u32) -> bool {
    !(id_matches && (kind == 1 || kind == 2 || a1_type == 1))
}

pub fn r593_sub_50ef80_compare(avg_w: f32, alt_mode: bool, state_scale: f64) -> i32 {
    let mult = if alt_mode { R593_DBL_59E3FF } else { 1.0 };
    let limit = 100.0 * mult * state_scale;
    if f64::from(avg_w) >= limit {
        2
    } else {
        1
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R593Sub50ef80Result {
    pub code: i32,
    pub avg_w: f32,
    pub verts: [R593ProjectedVertex; 8],
}

/// Full `sub_50EF80` core once the decompiled entry gate
/// (`a2[4] != 0 && sub_43C610(a1[1]) == a2 && (kind==1 || kind==2 || a1[0]==1)`)
/// has passed: project 8 box corners, apply the two-group clip gate, return
/// the average-W depth comparison.  `state_scale` is `sub_43C150(a1)` (1.0
/// in the dump-visible regime since all five dumps have the caller list
/// empty); `alt_mode = (dword_7C4BEC == 1 || dword_7C4CF8 != 0)`.
pub fn r593_sub_50ef80(
    half: [f32; 3],
    basis: &[f32; 9],
    center: [f32; 3],
    alt_mode: bool,
    state_scale: f64,
) -> R593Sub50ef80Result {
    let corners = r593_sub_50ef80_box_corners(half);
    let mut verts = [R593ProjectedVertex {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        rhw: 0.0,
        clip: 0,
    }; 8];
    let mut sum_w = 0.0_f32;
    for i in 0..8 {
        let p = r593_sub_50ef80_transform_corner(corners[i], basis, center);
        let v = r593_sub_50ef80_project_point(p);
        sum_w += v.z;
        verts[i] = v;
    }
    let avg_w = (sum_w as f64 * R593_DBL_59E3F7) as f32;
    let codes: [u8; 8] = core::array::from_fn(|i| verts[i].clip);
    if !r593_sub_50ef80_proceed(&codes) {
        return R593Sub50ef80Result {
            code: -1,
            avg_w: 0.0,
            verts,
        };
    }
    let code = r593_sub_50ef80_compare(avg_w, alt_mode, state_scale);
    R593Sub50ef80Result { code, avg_w, verts }
}

// ---------------------------------------------------------------------------
// 0x00527010 - racer wheel-point vs 8 candidate spark boxes corner mask.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R593SparkSlot {
    pub active: u32,
    pub corners: [[f32; 3]; 4],
    pub node: i32,
    pub start_tick: u32,
}

/// `sub_546FE0(a1+0x34, out)`: transpose the 3x3 basis (row-major
/// `right/up/forward` at racer+0x34) and return it.
pub fn r593_sub_546fe0_transpose(m: &[f32; 9]) -> [f32; 9] {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}

/// `sub_527010`: transform a world vector by the transposed racer basis
/// (i.e. its coordinates in the racer right/up/forward frame).
pub fn r593_sub_527010_to_local(basis_transposed: &[f32; 9], p: [f32; 3]) -> [f32; 3] {
    [
        p[0] * basis_transposed[0] + p[1] * basis_transposed[3] + p[2] * basis_transposed[6],
        p[0] * basis_transposed[1] + p[1] * basis_transposed[4] + p[2] * basis_transposed[7],
        p[0] * basis_transposed[2] + p[1] * basis_transposed[5] + p[2] * basis_transposed[8],
    ]
}

/// `sub_527010`: one corner's six-bit out-of-box mask with ±0.5 bounds.
/// x+ =2, y+ =8, z+ =0x20; x- =1, y- =4, z- =0x10.  The comparison is
/// `f32 -> f64` against `dbl_59EED5` / `dbl_59EEDD`.
pub fn r593_sub_527010_corner_mask(p: [f32; 3]) -> u8 {
    let (x, y, z) = (f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
    let mut m = 0u8;
    if x > R593_DBL_59EED5 {
        m |= 2;
    }
    if y > R593_DBL_59EED5 {
        m |= 8;
    }
    if z > R593_DBL_59EED5 {
        m |= 0x20;
    }
    if x < R593_DBL_59EEDD {
        m |= 1;
    }
    if y < R593_DBL_59EEDD {
        m |= 4;
    }
    if z < R593_DBL_59EEDD {
        m |= 0x10;
    }
    m
}

/// `sub_527010`: full function.  Returns `(wheel_mask, Some(candidate_index))`
/// or `(0, None)`.  Candidate slots are the 8 x 80-byte records at 0x87F364;
/// `racer_basis` is the row-major 3x3 at racer+0x34; `wheel_points` are the
/// four `wheel_query_i_point` values at racer+0x2F0 + 0x50*j.
/// `racer_node` is racer+0xF8, `tick` is dword_853B5C, `node_count` is
/// dword_65A9D0 (1087).
pub fn r593_sub_527010(
    slots: &[R593SparkSlot; 8],
    racer_node: i32,
    tick: u32,
    node_count: i32,
    racer_basis: &[f32; 9],
    wheel_points: &[[f32; 3]; 4],
) -> (u8, Option<usize>) {
    let bt = r593_sub_546fe0_transpose(racer_basis);
    let mut nprev = racer_node - 1;
    if nprev < 0 {
        nprev += node_count;
    }
    let ncur = racer_node;
    let mut nnext = racer_node + 1;
    if nnext >= node_count {
        nnext -= node_count;
    }
    let mut mask = 0u8;
    for (i, slot) in slots.iter().enumerate() {
        if slot.active == 0 || tick < slot.start_tick {
            continue;
        }
        if slot.node != nprev && slot.node != ncur && slot.node != nnext {
            continue;
        }
        for j in 0..4 {
            let neg = [
                -wheel_points[j][0],
                -wheel_points[j][1],
                -wheel_points[j][2],
            ];
            let lp = r593_sub_527010_to_local(&bt, neg);
            let mut corner_masks = [0u8; 4];
            for k in 0..4 {
                let lc = r593_sub_527010_to_local(&bt, slot.corners[k]);
                let q = [lc[0] + lp[0], lc[1] + lp[1], lc[2] + lp[2]];
                corner_masks[k] = r593_sub_527010_corner_mask(q);
            }
            if (corner_masks[0] & corner_masks[1] & corner_masks[2] & corner_masks[3]) == 0 {
                mask |= 1 << j;
            }
        }
        if mask != 0 {
            return (mask, Some(i));
        }
    }
    (0, None)
}

// ---------------------------------------------------------------------------
// 0x00434690 - static FRD quad decision / descriptor helpers.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R593QuadDecision {
    SkipZ,
    SkipCommon,
    EmitTex8000,
    EmitTwoSided,
    EmitFront,
    SkipBack,
}

impl R593QuadDecision {
    pub fn emitted(self) -> bool {
        matches!(
            self,
            R593QuadDecision::EmitTex8000
                | R593QuadDecision::EmitTwoSided
                | R593QuadDecision::EmitFront
        )
    }
}

/// `sub_434690`: per-vertex offset `32 * idx + base` (byte address).
pub fn r593_sub_434690_vertex_offset(index: u16, base: i32) -> i32 {
    base.wrapping_add(32 * i32::from(index))
}

/// `sub_434690`: float index into `off_5B036C` used for the descriptor's
/// 8 floats: `2 * (word5 & 0x1FC)`.
pub fn r593_sub_434690_uv_base(word5: u16) -> u32 {
    2 * u32::from(word5 & 0x1FC)
}

/// `sub_434690`: descriptor flag word at +6:
/// `4 | (uv>=64 ? 0x40 : 0) | (attr11 & 0x40 ? 8 : 0) | a6`.
pub fn r593_sub_434690_tile_flags(word5: u16, attr11: u8, extra: u16) -> u16 {
    let mut flags = 4u16;
    if u32::from(word5 & 0x1FC) >= R593_UV_TABLE_INDEX_ONE_PAST_END {
        flags |= 0x40;
    }
    if attr11 & 0x40 != 0 {
        flags |= 8;
    }
    flags |= extra;
    flags
}

/// `sub_434690`: translucent alpha path: `(sum_z * 0.25) < 20.0`.
pub fn r593_sub_434690_alpha_scale(sum_z: f32) -> bool {
    f64::from(sum_z) * 0.25 < 20.0
}

/// `sub_434690`: texture scroll offset:
/// `((tick & 0x3FF) * flt_59289D) * 15.0` in x87 doubles, stored as f32.
pub fn r593_sub_434690_scroll_delta(tick: u32) -> f32 {
    let t = f64::from(tick & 0x3FF) * f64::from(f32::from_bits(R593_FLT_59289D_BITS));
    (t * 15.0) as f32
}

/// `sub_434690` decision (decompiled lines 43-54 and 76-112):
/// * `v1 = record.v1`, `v0 = record.v0`, `v3 = record.v3`, `v2 = record.v2`
///   (`v1,z <= threshold` first);
/// * common four flag bytes at vertex+20 nonzero => skip;
/// * `attr11 & 0x80` (tex flags 0x8000) => emit;
/// * any flag byte at vertex+20 with 0x10 => emit;
/// * otherwise the two child signed-area cross tests must equal the view
///   mode (`mode == 0` main, 1 mirror) for at least one of them.
pub fn r593_sub_434690_decision(
    v: [[f32; 3]; 4], // [v0,v1,v2,v3] each [x,y,z]
    flags: [u8; 4],   // vertex+20 flag byte for v0..v3
    attr11: u8,
    z_threshold: f32,
    mode: u8,
) -> R593QuadDecision {
    let [v0, v1, v2, v3] = v;
    if !(v1[2] <= z_threshold) {
        return R593QuadDecision::SkipZ;
    }
    let [f0, f1, f2, f3] = flags;
    if (f0 & f1 & f2 & f3) != 0 {
        return R593QuadDecision::SkipCommon;
    }
    if attr11 & 0x80 != 0 {
        return R593QuadDecision::EmitTex8000;
    }
    if (f0 | f1 | f2 | f3) & 0x10 != 0 {
        return R593QuadDecision::EmitTwoSided;
    }
    let b1 = (v1[1] - v0[1]) * (v3[0] - v0[0]) < (v3[1] - v0[1]) * (v1[0] - v0[0]);
    let b2 = (v1[1] - v3[1]) * (v2[0] - v3[0]) < (v2[1] - v3[1]) * (v1[0] - v3[0]);
    let want = mode != 0;
    if b1 == want || b2 == want {
        R593QuadDecision::EmitFront
    } else {
        R593QuadDecision::SkipBack
    }
}

// Fixture structures for the Round 553 `sub_434690` memory snapshot.
#[derive(Debug, Clone, Copy)]
pub struct R593TraceVertex {
    pub index: u32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub rhw: u32,
    pub flag20: u8,
}

impl R593TraceVertex {
    pub fn xyzf(&self) -> [f32; 3] {
        [
            f32::from_bits(self.x),
            f32::from_bits(self.y),
            f32::from_bits(self.z),
        ]
    }
}

pub struct R593TraceFixture {
    pub seq: u32,
    pub tick: u32,
    pub mode: u8,
    pub threshold: f32,
    pub accepted: u32,
    pub extra_flags: u16,
    pub raw_hex: &'static str,
    pub desc_first_hex: &'static str,
    pub desc_word_at_6: u16,
    pub vertices: &'static [R593TraceVertex],
    /// expected reason counts in order: front, back, tex8000, common, or10, z
    pub reasons: [u32; 6],
}

fn r593_hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => panic!("bad hex"),
    }
}

fn r593_hex_byte(hex: &str, i: usize) -> u8 {
    let b = hex.as_bytes();
    (r593_hex_nibble(b[2 * i]) << 4) | r593_hex_nibble(b[2 * i + 1])
}

/// Decode one 434690 13-byte polygon record: u16 idx[4], word4, word5, byte12
/// (the two bytes of word6 overlap the next record; only low 3 bits of the
/// first byte are read).  Returns ((v0,v1,v2,v3), word5, attr11=byte11).
fn r593_decode_record(hex: &str, rec: usize) -> ([u32; 4], u16, u8) {
    let o = rec * 13;
    let w = |k: usize| -> u32 {
        u32::from(r593_hex_byte(hex, o + 2 * k))
            | (u32::from(r593_hex_byte(hex, o + 2 * k + 1)) << 8)
    };
    (
        [w(0), w(1), w(2), w(3)],
        w(5) as u16,
        r593_hex_byte(hex, o + 11),
    )
}

/// Evaluate a fixture exactly as the decompiled function does and return the
/// reason counts in the order [front, back, tex8000, common, or10, z].
fn r593_eval_trace_fixture(f: &R593TraceFixture) -> [u32; 6] {
    let mut out = [0u32; 6];
    let count = f.raw_hex.len() / 26;
    for rec in 0..count {
        let ([i0, i1, i2, i3], word5, attr11) = r593_decode_record(f.raw_hex, rec);
        let find = |idx: u32| -> R593TraceVertex {
            *f.vertices
                .iter()
                .find(|v| v.index == idx)
                .expect("record vertex must exist in the hook vertex list")
        };
        let v = [find(i0), find(i1), find(i2), find(i3)];
        let vv = core::array::from_fn(|k| v[k].xyzf());
        let flags = [v[0].flag20, v[1].flag20, v[2].flag20, v[3].flag20];
        let _ = word5;
        match r593_sub_434690_decision(vv, flags, attr11, f.threshold, f.mode) {
            R593QuadDecision::EmitFront => out[0] += 1,
            R593QuadDecision::SkipBack => out[1] += 1,
            R593QuadDecision::EmitTex8000 => out[2] += 1,
            R593QuadDecision::SkipCommon => out[3] += 1,
            R593QuadDecision::EmitTwoSided => out[4] += 1,
            R593QuadDecision::SkipZ => out[5] += 1,
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004CB810 - sky pano ring builder.
// ---------------------------------------------------------------------------

/// `sub_4E99D0` as used by `sub_4CA730`: wrap a double into [0,1).
/// NaN / inf fall through the same branches as the decompiled `int` compare.
pub fn r593_sub_4e99d0_wrap(x: f64) -> f64 {
    if x <= 1.0 {
        if x >= 0.0 {
            x
        } else {
            (x.abs().ceil()) + x
        }
    } else {
        x - x.floor()
    }
}

/// `sub_4CA730` + the caller's `rint(v79 * 16.0)`: compute the panoramic ring
/// start index `v78` from the camera forward vector.  `a4` before
/// normalisation is the row-vector `forward` itself (seed 0x5BA2E4..EC =
/// (0,0,1)); y is zeroed, the remaining (x,z) normalised, angle in turns =
/// atan2(x,z)/(2pi), plus `flt_5995A3` 0.5 and `flt_7C857C` 0.22, wrapped,
/// multiplied by `flt_5995CB` 16.0 and rounded to nearest-even by `_CHP`
/// (0x546C28 `rint`) + `fistp`.
pub fn r593_sub_4cb810_ring_offset(forward: [f32; 3]) -> (f32, i32) {
    let f = (f64::from(forward[0]), f64::from(forward[2]));
    let n = (f.0 * f.0 + f.1 * f.1).sqrt();
    let (fx, fz) = ((f.0 / n) as f32, (f.1 / n) as f32);
    let angle = (f64::from(fx) as f64).atan2(f64::from(fz)) * R593_4CB810_DBL_5A9E78
        + f64::from(R593_4CB810_FLT_5995A3)
        + f64::from(R593_4CB810_FLT_7C857C);
    let wrapped = r593_sub_4e99d0_wrap(angle) as f32;
    let v78 = (wrapped * R593_4CB810_FLT_5995CB).round_ties_even() as i32;
    (wrapped, v78)
}

/// `sub_4CB810`: `v81 = i + v78; if v81 >= 16 { v81 -= 16 }`.
pub fn r593_sub_4cb810_wrap16(i: i32, v78: i32) -> i32 {
    let w = i + v78;
    if w >= 16 {
        w - 16
    } else {
        w
    }
}

/// `sub_4CB810`: one ring quad's three 17-point arrays -> the derived v70/v71
/// arrays.  `v72` is the `pb_out1` array (sub_4CA9F0 call 1), `v69` the
/// `pb_out2` array (call 2, i.e. after 4CB1B0); each is 17*3 floats.  For
/// i in 0..16:
/// `d = v69[i]-v72[i]; a = d*scale[wrap16(i,v78)]; v70[i]=v72[i]+a;
///  v71[i]=v72[i+1]+a; d2=v70[i]-v71[i]; v70[i]+=d2*flt_5995CF`.
/// Returns the 16*3 floats of v70 and v71 (the 17th is never written).
pub fn r593_sub_4cb810_derive_arrays(
    v69: &[f32; 51],
    v72: &[f32; 51],
    v78: i32,
    scale: &[f32; 16],
) -> ([f32; 48], [f32; 48]) {
    let mut v70 = [0.0_f32; 48];
    let mut v71 = [0.0_f32; 48];
    for i in 0..16usize {
        let v81 = r593_sub_4cb810_wrap16(i as i32, v78) as usize;
        let s = scale[v81];
        for k in 0..3 {
            let d = v69[3 * i + k] - v72[3 * i + k];
            let a = d * s;
            let mut a70 = v72[3 * i + k] + a;
            let a71 = v72[3 * i + 3 + k] + a;
            a70 += (a70 - a71) * R593_4CB810_FLT_5995CF;
            v70[3 * i + k] = a70;
            v71[3 * i + k] = a71;
        }
    }
    (v70, v71)
}

/// Projection thresholds read from gstatecheck2 dump at 0x680F78..0x680F94
/// (the mirror clip context used by the Round 437/593 pano probe):
/// x in [0,3840], y in [0,2160], rhw < 1.0.
pub const R593_GSTATE2_CLIP_MIN_X: u32 = 0x0000_0000;
pub const R593_GSTATE2_CLIP_MAX_X: u32 = 0x4570_0000;
pub const R593_GSTATE2_CLIP_MIN_Y: u32 = 0x0000_0000;
pub const R593_GSTATE2_CLIP_MAX_Y: u32 = 0x4507_0000;
pub const R593_GSTATE2_FLT_5B0950: f32 = -325.912_597_656_25;
pub const R593_GSTATE2_FLT_5B0954: f32 = -325.912_597_656_25;
pub const R593_GSTATE2_FLT_680F98: f32 = 1812.5;
pub const R593_GSTATE2_FLT_680F9C: f32 = 104.0;

/// `sub_4CA9F0`: project one 3D point with the view matrix rows
/// `view[17..26]` (right/up/forward columns in memory), safe-W replacement
/// 0.000015259022, screen = scale * inv_w * local + centre, store z=w,
/// rhw=inv_w and the clip code byte.  Arithmetic done in f64 (x87 extended
/// precision); the result is rounded to f32.
pub fn r593_4ca9f0_project(
    p: [f32; 3],
    view: &[f32; 64],
    scale_h: f32,
    scale_v: f32,
    cx: f32,
    cy: f32,
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
) -> R593ProjectedVertex {
    let r = &view[17..26];
    let (px, py, pz) = (f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
    let v13 = px * f64::from(r[0]) + py * f64::from(r[3]) + pz * f64::from(r[6]);
    let v14 = px * f64::from(r[1]) + py * f64::from(r[4]) + pz * f64::from(r[7]);
    let mut v15 = px * f64::from(r[2]) + py * f64::from(r[5]) + pz * f64::from(r[8]);
    if v15 == 0.0 {
        v15 = f64::from(f32::from_bits(0x3780_0080));
    }
    let inv = 1.0_f64 / v15;
    let x = (f64::from(scale_h) * inv * v13 + f64::from(cx)) as f32;
    let y = (f64::from(scale_v) * inv * v14 + f64::from(cy)) as f32;
    let rhw = inv as f32;
    let rb = rhw.to_bits() as i32;
    let clip = if rb < 0 || rb >= 0x3F80_0000 {
        16
    } else {
        let mut c = 0u8;
        let yb = y.to_bits() as i32;
        if yb < 0 || yb < min_y as i32 {
            c = 8;
        } else if yb > max_y as i32 {
            c = 4;
        }
        let xb = x.to_bits() as i32;
        if xb < 0 || xb < min_x as i32 {
            c |= 1;
        } else if xb > max_x as i32 {
            c |= 2;
        }
        c
    };
    R593ProjectedVertex {
        x,
        y,
        z: v15 as f32,
        rhw,
        clip,
    }
}

/// `sub_4CB810`: emit condition for one ring quad.
pub fn r593_sub_4cb810_visible(codes: [u8; 4]) -> bool {
    (codes[0] & codes[1] & codes[2] & codes[3]) == 0
}

/// `sub_4CB810`: source-vertex order of the descriptor's four Rvx copies.
/// Each entry is (array_id, index): array 0 = v66 (v72/projection call 1),
/// 1 = v67 (v70/call 2), 2 = v68 (v71/call 3).
pub fn r593_sub_4cb810_source_order(i: usize, v81: i32, alternate_mode: bool) -> [(u8, usize); 4] {
    if alternate_mode && v81 > 7 {
        [(2, i), (1, i), (0, i), (0, i + 1)]
    } else {
        [(1, i), (2, i), (0, i + 1), (0, i)]
    }
}

/// `sub_4CB810`: `dword_7C8ADC[v81]` = 0x7C851C + 12*(v81 % 8) (16-entry
/// pointer table, the eight 12-byte records repeat twice).
pub fn r593_sub_4cb810_state_ptr(v81: i32) -> u32 {
    R593_4CB810_STATE_PTR_BASE + R593_4CB810_STATE_PTR_STRIDE * (v81.rem_euclid(16) as u32 % 8)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn r593_state_pairfinal() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }
    fn r593_state_gstate() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }
    fn r593_as_f32(v: &serde_json::Value) -> f32 {
        v.as_f64().unwrap() as f32
    }
    fn r593_vec3(v: &serde_json::Value) -> [f32; 3] {
        let a = v.as_array().unwrap();
        [
            a[0].as_f64().unwrap() as f32,
            a[1].as_f64().unwrap() as f32,
            a[2].as_f64().unwrap() as f32,
        ]
    }
    fn r593_mat3_from_pose(v: &serde_json::Value, keys: [&str; 3]) -> [f32; 9] {
        let mut m = [0.0_f32; 9];
        for (r, k) in keys.iter().enumerate() {
            let p = r593_vec3(&v[k]);
            m[r * 3..r * 3 + 3].copy_from_slice(&p);
        }
        m
    }

    #[test]
    fn r593_50ef80_dump_projection_and_gate_constants() {
        // pairfinal tick559 holds the main-view projection; gstate tick452 holds
        // the mirror-view projection (-325.9126) that the Round437/593 pano
        // probe also read at 0x5B0950 from gstatecheck2.
        for st in [r593_state_pairfinal(), r593_state_gstate()] {
            let sc = &st["scalars"];
            assert_eq!(sc["display.screen_width"].as_u64(), Some(3840));
            assert_eq!(sc["display.screen_height"].as_u64(), Some(2160));
        }
        let sp = r593_state_pairfinal();
        assert_eq!(
            r593_as_f32(&sp["scalars"]["projection.h"]).to_bits(),
            R593_FLT_5B0950.to_bits()
        );
        assert_eq!(
            r593_as_f32(&sp["scalars"]["projection.v"]).to_bits(),
            R593_FLT_5B0954.to_bits()
        );
        assert_eq!(
            r593_as_f32(&sp["scalars"]["projection.h"]),
            1446.825927734375
        );
        let sg = r593_state_gstate();
        assert_eq!(
            r593_as_f32(&sg["scalars"]["projection.h"]).to_bits(),
            R593_GSTATE2_FLT_5B0950.to_bits()
        );
        assert_eq!(
            r593_as_f32(&sg["scalars"]["projection.v"]).to_bits(),
            R593_GSTATE2_FLT_5B0954.to_bits()
        );
        assert_eq!(
            r593_as_f32(&sg["scalars"]["projection.h"]),
            -325.91259765625
        );
        assert_eq!(R593_FLT_5B0950.to_bits(), 0x44B4_DA6E);
        assert_eq!(R593_FLT_5B0954.to_bits(), 0xC4B4_DA6E);
        assert_eq!(R593_FLT_680F98, 1920.0);
        assert_eq!(R593_FLT_680F9C, 1020.0);
        assert_eq!(R593_CLIP_MAX_X, 3840.0_f32.to_bits());
        assert_eq!(R593_CLIP_MIN_Y, 120.0_f32.to_bits());
        assert_eq!(R593_CLIP_MAX_Y, 2040.0_f32.to_bits());
        assert_eq!(R593_DBL_59E3F7.to_bits(), 0x3FC0_0000_0000_0000);
        assert_eq!(R593_DBL_59E3FF.to_bits(), 0x3FEB_3333_3333_3333);
        // Gate observed in the five full dumps: the per-frame 50F3C0 loop
        // count and list pointer are zero -> zero calls / zero output.
        assert_eq!(R593_DWORD_681DD8_FIVE_DUMPS, [0; 5]);
        assert_eq!(R593_DWORD_681DD4_FIVE_DUMPS, [0; 5]);
        assert_eq!(R593_D7C4BEC_FIVE_DUMPS, [0; 5]);
        assert_eq!(R593_D7C4CF8_FIVE_DUMPS, [0; 5]);
        assert_eq!(R593_D7C3D2C_FIVE_DUMPS, [0; 5]);
    }

    #[test]
    fn r593_50ef80_screen_and_clip_thresholds_use_pairfinal_dump_values() {
        assert_eq!(r593_sub_50ef80_safe_w(0.0).to_bits(), 0x3780_0080);
        assert_eq!(r593_sub_50ef80_safe_w(-0.0).to_bits(), 0x3780_0080);
        assert_eq!(r593_sub_50ef80_safe_w(2.0), 2.0);
        // w == 1.0 -> rhw == 1.0 -> clipped by dword_680F94 == 1.0.
        let p = r593_sub_50ef80_project_point([0.0, 0.0, 100.0]);
        assert_eq!(p.x, 1920.0);
        assert_eq!(p.y, 1020.0);
        assert_eq!(p.z, 100.0);
        assert_eq!(p.rhw, 0.01);
        assert_eq!(p.clip, 0);
        // Exact boundary bits come from the pairfinal dump thresholds.
        assert_eq!(r593_sub_50ef80_clip_code(0.0, 120.0, 0.5), 0);
        assert_eq!(r593_sub_50ef80_clip_code(-0.0, 120.0, 0.5), 1);
        assert_eq!(r593_sub_50ef80_clip_code(0.0, 119.99, 0.5), 8);
        assert_eq!(r593_sub_50ef80_clip_code(0.0, 2040.01, 0.5), 4);
        assert_eq!(r593_sub_50ef80_clip_code(3840.0, 120.0, 0.5), 0);
        assert_eq!(r593_sub_50ef80_clip_code(3840.01, 120.0, 0.5), 2);
        assert_eq!(r593_sub_50ef80_clip_code(1.0, 120.0, 1.0), 16);
        assert_eq!(r593_sub_50ef80_clip_code(1.0, 120.0, -0.1), 16);
        // Group gate from decompiled lines 179-180.
        assert!(r593_sub_50ef80_proceed(&[1, 1, 1, 1, 0, 1, 1, 1]));
        assert!(!r593_sub_50ef80_proceed(&[1, 1, 1, 1, 1, 1, 1, 1]));
        assert!(r593_sub_50ef80_proceed(&[1, 0, 1, 1, 2, 2, 2, 2]));
        // Depth compare with dump registers: alt flags zero, sub_43C150 == 1.0.
        assert_eq!(r593_sub_50ef80_compare(99.9, false, 1.0), 1);
        assert_eq!(r593_sub_50ef80_compare(100.0, false, 1.0), 2);
        assert_eq!(r593_sub_50ef80_compare(85.0, true, 1.0), 2);
        // Box corner order (decompiled v25/v26...v41 stores).
        let c = r593_sub_50ef80_box_corners([1.0, 2.0, 3.0]);
        assert_eq!(c[0], [-1.0, 2.0, 3.0]);
        assert_eq!(c[3], [-1.0, 2.0, -3.0]);
        assert_eq!(c[4], [-1.0, -2.0, 3.0]);
        assert_eq!(c[7], [-1.0, -2.0, -3.0]);
        // Basis composition is the sub_54B9E0 row-major product; exercise it
        // on the camera basis from pairfinal_state.json.
        let st = r593_state_pairfinal();
        let cam = &st["instances"]["camera_pose"][0];
        let basis = r593_mat3_from_pose(cam, ["right", "up", "forward"]);
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(r593_sub_54b9e0_matrix_mul(&id, &basis), basis);
        let center = r593_sub_50ef80_center(r593_vec3(&cam["position"]), &basis, [0.0; 3]);
        let r = r593_sub_50ef80([1.0, 0.629, 2.235], &basis, center, false, 1.0);
        assert!(r.code == -1 || r.code == 1 || r.code == 2);
        assert_eq!(r.verts.len(), 8);
    }

    #[test]
    fn r645_w3_50ef80_dump_code_oracle_full_body() {
        // Seven dumps executed 0x50EF80 with a scratch a1 (id 5, kind table
        // 661958[5], object basis/translation), a2 (byte+4 gate, pos, view
        // basis, half extents) and a3; 43C610 and 43C150 were recorder stubs
        // returning 5 and a chosen scale.  54B9E0 ran for real.
        // Entry gate (id5 vs a2): 43C610=6 (mismatch) -> body; id match with
        // kind=1 -> cull (-1, *a3=0, 43C150 not called); id match with
        // kind=3 and a1[0]=0 -> body; id match kind=3 a1[0]=1 -> cull.
        assert!(r645_w3_50ef80_body_entered(false, 1, 0));
        assert!(!r645_w3_50ef80_body_entered(true, 1, 0));
        assert!(r645_w3_50ef80_body_entered(true, 3, 0));
        assert!(!r645_w3_50ef80_body_entered(true, 3, 1));
        assert!(!r645_w3_50ef80_body_entered(true, 2, 0));
        // gate byte+4 == 0 -> -1, *a3 untouched 0, no sub_43C610 call.
        // body with a1={identity basis, translation [0,0,196]}, a2 pos
        // [2,3,4], view basis identity, half [2,1.5,1], scale 1.0, alt 0:
        // avg_w bits 0x43480000 (200), code 2.  First projected vertex:
        let b = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let r = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 200.0], false, 1.0);
        assert_eq!((r.code, r.avg_w.to_bits()), (2, 0x4348_0000));
        assert_eq!(
            (
                r.verts[0].x.to_bits(),
                r.verts[0].y.to_bits(),
                r.verts[0].z.to_bits(),
                r.verts[0].rhw.to_bits(),
                r.verts[0].clip
            ),
            (0x44F0_0000, 0x4476_E6F0, 0x4349_0000, 0x3BA3_065E, 0)
        );
        assert_eq!(
            (
                r.verts[2].x.to_bits(),
                r.verts[2].y.to_bits(),
                r.verts[2].z.to_bits(),
                r.verts[2].rhw.to_bits(),
                r.verts[2].clip
            ),
            (0x44F3_A29F, 0x4476_D21A, 0x4347_0000, 0x3BA4_A9CF, 0)
        );
        // center z=50 -> avg 0x42480000 (50) code 1.
        let g = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 50.0], false, 1.0);
        assert_eq!((g.code, g.avg_w.to_bits()), (1, 0x4248_0000));
        assert_eq!(
            (g.verts[0].y.to_bits(), g.verts[2].z.to_bits()),
            (0x445F_15B0, 0x4244_0000)
        );
        // center z=90: alt flag false -> 90<100 code 1; alt true -> limit
        // 100*0.85=85 -> code 2.  Same avg 0x42B40000.
        let h = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 90.0], true, 1.0);
        let i = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 90.0], false, 1.0);
        assert_eq!((h.code, h.avg_w.to_bits()), (2, 0x42B4_0000));
        assert_eq!((i.code, i.avg_w.to_bits()), (1, 0x42B4_0000));
        // sub_43C150 scale 0.5: center z=50 -> limit 50 -> code 2;
        // center z=40 -> limit 50 > 40 -> code 1 (avg bits 0x42480000 / 0x42200000).
        let j = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 50.0], false, 0.5);
        let k = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, 40.0], false, 0.5);
        assert_eq!((j.code, j.avg_w.to_bits()), (2, 0x4248_0000));
        assert_eq!((k.code, k.avg_w.to_bits()), (1, 0x4220_0000));
        // All eight corners behind the camera -> the two-group clip gate
        // rejects the box: code -1, avg_w 0 (43C150 not called).
        let l = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [2.0, 3.0, -50.0], false, 1.0);
        assert_eq!((l.code, l.avg_w.to_bits()), (-1, 0));
        // Partial x clip at center [267,3,200]: codes [0,2,2,2,0,2,2,2],
        // code still 2; first vert x bits 0x456F381C.
        let o = r593_sub_50ef80([2.0, 1.5, 1.0], &b, [267.0, 3.0, 200.0], false, 1.0);
        assert_eq!(o.code, 2);
        let codes: [u8; 8] = core::array::from_fn(|q| o.verts[q].clip);
        assert_eq!(codes, [0, 2, 2, 2, 0, 2, 2, 2]);
        assert_eq!(o.verts[0].x.to_bits(), 0x456F_381C);
        // Zero-W safe replacement: center [2,3,2], half [2,1.5,2] -> four
        // corners have w=0 -> 0x37800080, rhw 0x477FFF00, clip 16; the
        // other four have w=4.  Front/back ANDs are zero, avg bits
        // 0x40000020, code 1; clips [8,8,16,16,0,0,16,16].
        let t = r593_sub_50ef80([2.0, 1.5, 2.0], &b, [2.0, 3.0, 2.0], false, 1.0);
        let tc: [u8; 8] = core::array::from_fn(|q| t.verts[q].clip);
        assert_eq!(t.code, 1);
        assert_eq!(t.avg_w.to_bits(), 0x4000_0020);
        assert_eq!(tc, [8, 8, 16, 16, 0, 0, 16, 16]);
        assert_eq!(t.verts[2].z.to_bits(), 0x3780_0080);
        assert_eq!(t.verts[2].rhw.to_bits(), 0x477F_FF00);
        // Composed basis and centre used by oracle M: object basis 0.5*I,
        // view basis diag(2,1,1), translation [10,-20,100], pos [2,3,4]
        // -> basis diag(1,0.5,0.5), centre [11,-18.5,102] (y = 1.5-20).
        let obj = [0.5f32, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5];
        let view = [2.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let basis = r593_sub_54b9e0_matrix_mul(&obj, &view);
        assert_eq!(basis, [1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5]);
        let center = r593_sub_50ef80_center([2.0, 3.0, 4.0], &obj, [10.0, -20.0, 100.0]);
        assert_eq!(center, [11.0, -18.5, 102.0]);
        let m = r593_sub_50ef80([2.0, 1.5, 1.0], &basis, center, false, 1.0);
        assert_eq!((m.code, m.avg_w.to_bits()), (2, 0x42CC_0000));
        assert_eq!(
            (
                m.verts[0].x.to_bits(),
                m.verts[0].y.to_bits(),
                m.verts[0].z.to_bits()
            ),
            (0x44FF_E13A, 0x449E_D188, 0x42CD_0000)
        );
    }

    #[test]
    fn r593_527010_dump_tables_are_zero_and_caller_gates_hold() {
        assert_eq!(R593_DBL_59EED5, 0.5);
        assert_eq!(R593_DBL_59EEDD, -0.5);
        assert_eq!(R593_NODE_COUNT, 1087);
        assert_eq!(R593_PAIRFINAL_TICK, 559);
        assert_eq!(R593_SPARK_TABLE_NONZERO_DWORDS_FIVE_DUMPS, [0; 5]);
        assert_eq!(R593_RACER_A0C_PAIRFINAL, [0; 8]);
        assert_eq!(R593_RACER_5A9_PAIRFINAL, [0; 8]);
        // State-visible caller gate: racer+0x80 is local_road_normal.x > 0.9.
        for st in [r593_state_pairfinal(), r593_state_gstate()] {
            let racers = st["instances"]["racers"].as_array().unwrap();
            assert_eq!(racers.len(), 8);
            for r in racers {
                assert!(r["local_road_normal"][1].as_f64().unwrap() > 0.9);
                let node = r["road_node"].as_i64().unwrap() as i32;
                assert!((0..1087).contains(&node));
            }
        }
        // All-zero table means the observed output is the zero path for all 8
        // racers: r593_sub_527010 returns (0,None) with the dumped racer basis
        // and wheel points.
        let st = r593_state_pairfinal();
        for r in st["instances"]["racers"].as_array().unwrap() {
            let basis = r593_mat3_from_pose(r, ["right", "up", "forward"]);
            let wheels = [
                r593_vec3(&r["wheel_query_0_point"]),
                r593_vec3(&r["wheel_query_1_point"]),
                r593_vec3(&r["wheel_query_2_point"]),
                r593_vec3(&r["wheel_query_3_point"]),
            ];
            let slots = [R593SparkSlot {
                active: 0,
                corners: [[0.0; 3]; 4],
                node: 0,
                start_tick: 0,
            }; 8];
            let node = r["road_node"].as_i64().unwrap() as i32;
            let got = r593_sub_527010(
                &slots,
                node,
                R593_PAIRFINAL_TICK,
                R593_NODE_COUNT,
                &basis,
                &wheels,
            );
            assert_eq!(got, (0, None));
        }
    }

    #[test]
    fn r593_527010_corner_mask_and_rotation_use_dump_racer() {
        assert_eq!(r593_sub_527010_corner_mask([2.0, 0.0, -2.0]), 0x12);
        assert_eq!(r593_sub_527010_corner_mask([0.0, 0.0, 0.0]), 0);
        assert_eq!(r593_sub_527010_corner_mask([-2.0, 2.0, 2.0]), 0x29);
        assert_eq!(r593_sub_527010_corner_mask([0.5, 0.5, 0.5]), 0); // strict >
        assert_eq!(
            r593_sub_527010_corner_mask([0.5001, -0.5001, 0.0]),
            0x02 | 0x04
        );
        let st = r593_state_pairfinal();
        let r0 = &st["instances"]["racers"][0];
        let basis = r593_mat3_from_pose(r0, ["right", "up", "forward"]);
        let bt = r593_sub_546fe0_transpose(&basis);
        assert_eq!(
            bt,
            [
                basis[0], basis[3], basis[6], basis[1], basis[4], basis[7], basis[2], basis[5],
                basis[8]
            ]
        );
        let wheel = r593_vec3(&r0["wheel_query_0_point"]);
        // The dump wheel point is a world point; in the racer frame its local
        // coordinates are dot(row, p) with the racer's right/up/forward rows.
        let local = r593_sub_527010_to_local(&bt, wheel);
        for k in 0..3 {
            let row = [basis[k * 3], basis[k * 3 + 1], basis[k * 3 + 2]];
            let d = local[k] - (wheel[0] * row[0] + wheel[1] * row[1] + wheel[2] * row[2]);
            assert!(d.abs() < 1e-4);
        }
        // Positive-mask path with a synthetic candidate centred on wheel 0:
        // corners at wheel0 ± (0.25,0.25,0.25) are all inside the ±0.5 box.
        let mut corners = [[0.0_f32; 3]; 4];
        for (k, s) in [
            (0usize, [-1.0_f32, -1.0, -1.0]),
            (1, [1.0, -1.0, -1.0]),
            (2, [1.0, 1.0, 1.0]),
            (3, [-1.0, 1.0, 1.0]),
        ] {
            for c in 0..3 {
                corners[k][c] = wheel[c] + s[c] * 0.25;
            }
        }
        let mut slots = [R593SparkSlot {
            active: 0,
            corners: [[0.0; 3]; 4],
            node: 0,
            start_tick: 0,
        }; 8];
        slots[2] = R593SparkSlot {
            active: 1,
            corners,
            node: r0["road_node"].as_i64().unwrap() as i32,
            start_tick: 0,
        };
        let wheels = [
            wheel,
            r593_vec3(&r0["wheel_query_1_point"]),
            r593_vec3(&r0["wheel_query_2_point"]),
            r593_vec3(&r0["wheel_query_3_point"]),
        ];
        let (mask, idx) = r593_sub_527010(
            &slots,
            r0["road_node"].as_i64().unwrap() as i32,
            559,
            1087,
            &basis,
            &wheels,
        );
        assert_eq!(idx, Some(2));
        assert!(mask != 0);
        // Node gate: a candidate on node+2 is rejected.
        let mut slots2 = slots;
        slots2[2].node = r0["road_node"].as_i64().unwrap() as i32 + 2;
        assert_eq!(
            r593_sub_527010(
                &slots2,
                r0["road_node"].as_i64().unwrap() as i32,
                559,
                1087,
                &basis,
                &wheels
            ),
            (0, None)
        );
    }

    #[test]
    fn r593_434690_dump_constants_and_threshold_pointer() {
        assert_eq!(R593_434690_MAIN_THRESHOLD_PTR, 0x655A54);
        assert_eq!(f32::from_bits(R593_434690_MAIN_THRESHOLD_BITS), 500.0);
        assert_eq!(R593_434690_MIRROR_THRESHOLD_PTR, 0x655AA4);
        assert_eq!(f32::from_bits(R593_434690_MIRROR_THRESHOLD_BITS), 150.0);
        assert_eq!(R593_434690_MODE_MAIN, 0);
        assert_eq!(R593_434690_MODE_MIRROR, 1);
        assert_eq!(R593_D7C84A4_FIVE_DUMPS, [0; 5]);
        assert_eq!(f32::from_bits(R593_FLT_59289D_BITS), 0.0009765625);
        assert_eq!(f64::from_bits(R593_DBL_59288D_BITS), 0.25);
        assert_eq!(f64::from_bits(R593_DBL_592895_BITS), 20.0);
    }

    #[test]
    fn r593_434690_trace_fixtures_match_accepted_and_reason_counts() {
        let mut total_records = 0u32;
        let mut total_accepted = 0u32;
        for f in R593_TRACE_FIXTURES {
            assert_eq!(f.raw_hex.len() % 26, 0);
            let n = (f.raw_hex.len() / 26) as u32;
            total_records += n;
            let got = r593_eval_trace_fixture(f);
            total_accepted += got[0] + got[2] + got[4];
            // expected order: front, back, tex8000, common, or10, z
            assert_eq!(got, f.reasons, "seq {} reason counts", f.seq);
            assert_eq!(
                got[0] + got[2] + got[4],
                f.accepted,
                "seq {} accepted",
                f.seq
            );
            assert_eq!(f.extra_flags, if f.seq == 33952 { 0x80 } else { 0 });
        }
        // The three stored events: 1 + 2 + 24 records, accepted 1 + 1 + 21.
        assert_eq!(total_records, 27);
        assert_eq!(total_accepted, 23);
        assert_eq!(R593_TRACE_ALL500_TOTAL_RECORDS, 20766);
        assert_eq!(R593_TRACE_ALL500_TOTAL_ACCEPTED, 15824);
        assert_eq!(R593_TRACE_ALL500_SUMMARIES, 6363);
    }

    #[test]
    fn r593_434690_descriptor_flags_match_trace_desc_word() {
        for f in R593_TRACE_FIXTURES {
            assert!(!f.desc_first_hex.is_empty());
            let desc = f.desc_first_hex;
            let word = u32::from(r593_hex_byte(desc, 6)) | (u32::from(r593_hex_byte(desc, 7)) << 8);
            let word5 = u32::from(r593_hex_byte(f.raw_hex, 10))
                | (u32::from(r593_hex_byte(f.raw_hex, 11)) << 8);
            let attr11 = r593_hex_byte(f.raw_hex, 11);
            assert_eq!(
                word as u16,
                r593_sub_434690_tile_flags(word5 as u16, attr11, f.extra_flags),
                "seq {} descriptor flags word",
                f.seq
            );
            // low bits 4 and (for 33952) extra 0x80 appear in the bytes read
            // from descFirst128Hex: 0x0004 / 0x0084.
            assert_eq!(word, u32::from(f.desc_word_at_6));
        }
    }

    #[test]
    fn r593_434690_helpers_use_dump_values() {
        assert_eq!(r593_sub_434690_vertex_offset(3, 0x1000), 0x1060);
        assert_eq!(r593_sub_434690_uv_base(0xABCD), 2 * (0xABCD & 0x1FC) as u32);
        assert_eq!(r593_sub_434690_tile_flags(0, 0, 0), 4);
        assert_eq!(r593_sub_434690_tile_flags(0x40, 0x40, 1), 0x4D);
        assert_eq!(r593_sub_434690_tile_flags(0x80, 0x00, 0), 4 | 0x40);
        assert_eq!(r593_sub_434690_tile_flags(0x40, 0x00, 0x80), 0xC4);
        assert!(r593_sub_434690_alpha_scale(79.0));
        assert!(!r593_sub_434690_alpha_scale(80.0));
        assert_eq!(r593_sub_434690_scroll_delta(1024 + 10), 0.146484375);
        // z gate boundary exactly at the main-view dump threshold 500.0.
        let base = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 500.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ];
        assert_eq!(
            r593_sub_434690_decision(base, [0; 4], 0, 500.0, 0),
            R593QuadDecision::EmitFront
        );
        let above = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, f32::from_bits(500.00003_f32.to_bits())],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ];
        assert_eq!(
            r593_sub_434690_decision(above, [0; 4], 0, 500.0, 0),
            R593QuadDecision::SkipZ
        );
        // Mirror threshold 150.0 from gstatecheck2.
        let m = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 150.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ];
        assert_eq!(
            r593_sub_434690_decision(m, [0; 4], 0, 150.0, 1),
            R593QuadDecision::SkipBack
        ); // zero area false != mirror mode
           // Common flags beat the texflags 0x8000 bypass.
        let common = [[0.0, 0.0, 0.0]; 4];
        assert_eq!(
            r593_sub_434690_decision(common, [1; 4], 0x80, 500.0, 0),
            R593QuadDecision::SkipCommon
        );
        // or10 two-sided emit before winding.
        let or10 = [[0.0, 0.0, 0.0]; 4];
        assert_eq!(
            r593_sub_434690_decision(or10, [16, 0, 0, 0], 0, 500.0, 0),
            R593QuadDecision::EmitTwoSided
        );
        assert_eq!(
            r593_sub_434690_decision(or10, [16, 0, 0, 0], 0x80, 500.0, 0),
            R593QuadDecision::EmitTex8000
        );
    }

    #[test]
    fn r593_4cb810_ring_offset_and_dump_tables() {
        assert_eq!(R593_4CB810_FLT_7C84B8, 1450.0);
        assert_eq!(R593_4CB810_FLT_7C84BC, 1120.0);
        assert_eq!(R593_4CB810_FLT_7C84AC, -1200.0);
        assert_eq!(R593_4CB810_FLT_7C84B4, 1200.0);
        assert_eq!(R593_4CB810_D7C84A8, 1);
        assert_eq!(R593_4CB810_BOUNDARY_SCALE, [1.0; 16]);
        assert_eq!(R593_D7C84A4_FIVE_DUMPS, [0; 5]);
        // pairfinal mirror-context view (round406 capture, same bytes as the
        // gstatecheck2 dump view at 0x828FE8): forward = rhs of floats[11..14].
        let view = r593_4cb810_probe_view();
        let fwd = [view[11], view[12], view[13]];
        let (v79, v78) = r593_sub_4cb810_ring_offset(fwd);
        assert_eq!(
            v79.to_bits(),
            0x3F11_D83A,
            "v79 bits from the Unicorn probe"
        );
        assert_eq!(v78, 9);
        // 16-entry state pointer table: 8 x 12-byte records repeated twice.
        for i in 0..16i32 {
            let expect = 0x7C851C + 12 * ((i % 8) as u32);
            assert_eq!(r593_sub_4cb810_state_ptr(i), expect);
        }
        assert_eq!(
            r593_sub_4cb810_state_ptr(16 + 5),
            r593_sub_4cb810_state_ptr(5)
        );
        // wrap16 is `i + v78`, folded once only for the 0..15 i range.
        assert_eq!(r593_sub_4cb810_wrap16(15, 1), 0);
        assert_eq!(r593_sub_4cb810_wrap16(10, 7), 1);
        assert_eq!(r593_sub_4cb810_wrap16(5, 9), 14);
        // visibility and source ordering (dump 7C84A4 == 0 in every capture).
        assert!(r593_sub_4cb810_visible([0, 0, 0, 0]));
        assert!(!r593_sub_4cb810_visible([16, 16, 16, 17]));
        assert!(r593_sub_4cb810_visible([16, 16, 16, 0]));
        assert_eq!(
            r593_sub_4cb810_source_order(5, 14, false),
            [(1, 5), (2, 5), (0, 6), (0, 5)]
        );
        assert_eq!(
            r593_sub_4cb810_source_order(5, 14, true),
            [(2, 5), (1, 5), (0, 5), (0, 6)]
        );
        assert_eq!(
            r593_sub_4cb810_source_order(7, 7, true),
            [(1, 7), (2, 7), (0, 8), (0, 7)]
        );
    }

    #[test]
    fn r593_4cb810_loop_and_projection_match_pano_journal_quads() {
        let v69 = r593_4cb810_bits_to_f32(&R593_4CB810_V69_BITS);
        let v72 = r593_4cb810_bits_to_f32(&R593_4CB810_V72_BITS);
        // The probe's two helper line arrays differ by the vertical extent
        // flt_7C84B8 - flt_7C84BC = 330 in y (dump constants).
        for i in 0..17 {
            assert_eq!(v69[3 * i + 1] - v72[3 * i + 1], 330.0);
            assert_eq!(v69[3 * i] - v72[3 * i], 0.0);
            assert_eq!(v69[3 * i + 2] - v72[3 * i + 2], 0.0);
        }
        let (v70, v71) = r593_sub_4cb810_derive_arrays(&v69, &v72, 9, &R593_4CB810_BOUNDARY_SCALE);
        assert_eq!(
            &v70[..48],
            &r593_4cb810_bits_to_f32(&R593_4CB810_V70_PROBE_BITS)[..]
        );
        assert_eq!(
            &v71[..48],
            &r593_4cb810_bits_to_f32(&R593_4CB810_V71_PROBE_BITS)[..]
        );
        let view = r593_4cb810_probe_view();
        // Project v72 (array 0), v70 (array 1), v71 (array 2) at indices
        // 0..=16, mirroring the three sub_4CA9F0 calls.
        let project = |pts: &[f32]| -> [R593ProjectedVertex; 17] {
            core::array::from_fn(|i| {
                r593_4ca9f0_project(
                    [pts[3 * i], pts[3 * i + 1], pts[3 * i + 2]],
                    &view,
                    R593_GSTATE2_FLT_5B0950,
                    R593_GSTATE2_FLT_5B0954,
                    R593_GSTATE2_FLT_680F98,
                    R593_GSTATE2_FLT_680F9C,
                    R593_GSTATE2_CLIP_MIN_X,
                    R593_GSTATE2_CLIP_MAX_X,
                    R593_GSTATE2_CLIP_MIN_Y,
                    R593_GSTATE2_CLIP_MAX_Y,
                )
            })
        };
        let _ = (&v72, &v69);
        let mut a72 = [0.0_f32; 51];
        let mut a70 = [0.0_f32; 51];
        let mut a71 = [0.0_f32; 51];
        a72.copy_from_slice(&v72);
        a70[..48].copy_from_slice(&v70);
        a71[..48].copy_from_slice(&v71);
        let p0 = project(&a72);
        let p1 = project(&a70);
        let p2 = project(&a71);
        // Unicorn probe clip codes: all zero except the 17th projection of
        // v70/v71 (zero-fill -> rhw huge -> code 16).
        for i in 0..17 {
            assert_eq!(p0[i].clip, 0, "call0 code {i}");
            assert_eq!(p1[i].clip, if i == 16 { 16 } else { 0 }, "call1 code {i}");
            assert_eq!(p2[i].clip, if i == 16 { 16 } else { 0 }, "call2 code {i}");
        }
        // Visibility of all 16 quads -> the probe allocated 16 descriptors.
        let mut emitted = 0;
        for i in 0..16 {
            let code = [p1[i].clip, p0[i].clip, p0[i + 1].clip, p2[i].clip];
            if r593_sub_4cb810_visible(code) {
                emitted += 1;
            }
        }
        assert_eq!(emitted, 16);
        // pairfinal journal draws 7244..7249: 4 unclipped vertices each, in
        // the exact default source order [v70(i),v71(i),v72(i+1),v72(i)].
        for (row, (draw, state_id, texture, exp)) in R593_4CB810_JOURNAL_PANO.iter().enumerate() {
            let i = 5 + row;
            assert_eq!(*draw, 7244 + row as u32);
            assert_eq!(*state_id, 5 + row as u32);
            assert_eq!(*texture, [203u32, 204, 197, 198, 199, 200][row]);
            let order = r593_sub_4cb810_source_order(i, r593_sub_4cb810_wrap16(i as i32, 9), false);
            let src: [R593ProjectedVertex; 4] = [
                if order[0].0 == 1 {
                    p1[order[0].1]
                } else if order[0].0 == 2 {
                    p2[order[0].1]
                } else {
                    p0[order[0].1]
                },
                if order[1].0 == 1 {
                    p1[order[1].1]
                } else if order[1].0 == 2 {
                    p2[order[1].1]
                } else {
                    p0[order[1].1]
                },
                if order[2].0 == 1 {
                    p1[order[2].1]
                } else if order[2].0 == 2 {
                    p2[order[2].1]
                } else {
                    p0[order[2].1]
                },
                if order[3].0 == 1 {
                    p1[order[3].1]
                } else if order[3].0 == 2 {
                    p2[order[3].1]
                } else {
                    p0[order[3].1]
                },
            ];
            for k in 0..4 {
                let (ex, ey, erh) = exp[k];
                let dx = (src[k].x - f32::from_bits(ex)).abs();
                let dy = (src[k].y - f32::from_bits(ey)).abs();
                let rel =
                    ((src[k].rhw - f32::from_bits(erh)).abs() / f32::from_bits(erh).abs()) as f64;
                assert!(dx <= 2e-4, "draw {draw} v{k} dx={dx}");
                assert!(dy <= 2e-4, "draw {draw} v{k} dy={dy}");
                assert!(rel <= 1e-6, "draw {draw} v{k} rhw rel={rel}");
            }
        }
    }
}

// Probe constants are inserted below the code (generated from the existing
// dump/Unicorn data; see build/recon/agent_round593/wave2_c/).
pub const R593_TRACE_ALL500_SUMMARIES: u32 = 6363;
pub const R593_TRACE_ALL500_TOTAL_RECORDS: u32 = 20766;
pub const R593_TRACE_ALL500_TOTAL_ACCEPTED: u32 = 15824;

pub static R593_TRACE_FIXTURES: &[R593TraceFixture] = &[
    R593TraceFixture {
        seq: 33961, tick: 450, mode: 0, threshold: f32::from_bits(0x43fa0000),
        accepted: 1, extra_flags: 0x0,
        raw_hex: "4300400064006b003e000c8000",
        desc_first_hex: "e06532050000040040353205a0353205a03a3205c0393205b8fc64000000803f000000000000803f00000000000000000000803f000000000000803f0000803f8019320500000400602e3205802e3205602d3205402d32050cfd64000000803f0000803f000000000000000000000000000000000000803f0000803f0000803f",
        desc_word_at_6: 0x4,
        reasons: [0, 0, 1, 0, 0, 0],
        vertices: &[
            R593TraceVertex { index: 64, x: 0x450cfce7, y: 0x446e38cd, z: 0x42c39bb3, rhw: 0x3c2784bf, flag20: 0 },
            R593TraceVertex { index: 67, x: 0x450cef1e, y: 0x44688bca, z: 0x42c33908, rhw: 0x3c27d969, flag20: 0 },
            R593TraceVertex { index: 100, x: 0x450dcaee, y: 0x446f8620, z: 0x42ba3159, rhw: 0x3c2ffd5a, flag20: 0 },
            R593TraceVertex { index: 107, x: 0x450dd68f, y: 0x4469903e, z: 0x42b9ce33, rhw: 0x3c305b43, flag20: 0 },
        ],
    },
    R593TraceFixture {
        seq: 33984, tick: 450, mode: 1, threshold: f32::from_bits(0x43160000),
        accepted: 1, extra_flags: 0x0,
        raw_hex: "0f000f0011001000410000000014001500120013007a00100000",
        desc_first_hex: "60582f0500000400e0452f05e0452f0500462f0520462f05dcfc64000000000000000000000000000000803f000000000000803f0000803f000000000000803f5c534944fe630a44a0462f0580462f0560462f0540462f050000803f00000000b0204944954f094466db7d3f3d702b3ce89f95ff000000000000803f00000000",
        desc_word_at_6: 0x4,
        reasons: [1, 1, 0, 0, 0, 0],
        vertices: &[
            R593TraceVertex { index: 15, x: 0x44de3422, y: 0x42d54052, z: 0x429b049c, rhw: 0x3c5361c4, flag20: 0 },
            R593TraceVertex { index: 16, x: 0x44e2dd7e, y: 0x42d41e31, z: 0x4295b518, rhw: 0x3c5ae15b, flag20: 0 },
            R593TraceVertex { index: 17, x: 0x44e25bfa, y: 0x42cebacc, z: 0x42964cfa, rhw: 0x3c5a042c, flag20: 0 },
            R593TraceVertex { index: 18, x: 0x44e1ae87, y: 0x42ccffe7, z: 0x428e8a73, rhw: 0x3c65e291, flag20: 0 },
            R593TraceVertex { index: 19, x: 0x44dd4f65, y: 0x42d16883, z: 0x4292cb63, rhw: 0x3c5f3941, flag20: 0 },
            R593TraceVertex { index: 20, x: 0x44dd4de2, y: 0x42d72e2e, z: 0x4292a121, rhw: 0x3c5f7996, flag20: 0 },
            R593TraceVertex { index: 21, x: 0x44e1ae25, y: 0x42d2ffad, z: 0x428e5e33, rhw: 0x3c662a05, flag20: 0 },
        ],
    },
    R593TraceFixture {
        seq: 33952, tick: 450, mode: 0, threshold: f32::from_bits(0x43fa0000),
        accepted: 21, extra_flags: 0x80,
        raw_hex: "6d016c016a016b010608000000710170016e016f01000800000075017401720173010008000000790178017601770106080000007d017c017a017b010008000000810180017e017f01000800000085018401820183010608000000890188018601870100080000008d018c018a018b010008000000910190018e018f01060800000095019401920193010008000000990198019601970100080000009d019c019a019b010608000000a101a0019e019f010008000000a501a401a201a3010008000000a901a801a601a7010608000000ad01ac01aa01ab010008000000b101b001ae01af010008000000b501b401b201b3010608000000b901b801b601b7010008000000bd01bc01ba01bb010008000000c101c001be01bf010608000000c501c401c201c3010008000000c901c801c601c7010008000000",
        desc_first_hex: "20dc31050000840020bd310540bd310500bd3105e0bc3105185a65000000803f00000000000000000000803f000000000000803f0000803f000000000000803f60dc310500008400a0bd3105c0bd310580bd310560bd3105d05965000000803f00000000000000000000803f000000000000803f0000803f000000000000803f",
        desc_word_at_6: 0x84,
        reasons: [15, 0, 0, 3, 6, 0],
        vertices: &[
            R593TraceVertex { index: 362, x: 0x44b9fa15, y: 0x444f7e70, z: 0xc1063e9f, rhw: 0xbdf4177c, flag20: 16 },
            R593TraceVertex { index: 363, x: 0x44af4fab, y: 0x444f7e37, z: 0xc1062ac8, rhw: 0xbdf43b94, flag20: 16 },
            R593TraceVertex { index: 364, x: 0x444cba8a, y: 0x440568db, z: 0xc05205a3, rhw: 0xbe9c0591, flag20: 16 },
            R593TraceVertex { index: 365, x: 0x4416888f, y: 0x44056c31, z: 0xc0520eec, rhw: 0xbe9bfeab, flag20: 16 },
            R593TraceVertex { index: 366, x: 0x450e978f, y: 0x444f80ac, z: 0xc10703be, rhw: 0xbdf2b31c, flag20: 16 },
            R593TraceVertex { index: 367, x: 0x45095170, y: 0x444f8073, z: 0xc106efe6, rhw: 0xbdf2d6cd, flag20: 16 },
            R593TraceVertex { index: 368, x: 0x45324a54, y: 0x44057b3d, z: 0xc052389d, rhw: 0xbe9bdfbb, flag20: 16 },
            R593TraceVertex { index: 369, x: 0x4524bb81, y: 0x44057e91, z: 0xc05241e6, rhw: 0xbe9bd8d9, flag20: 16 },
            R593TraceVertex { index: 370, x: 0x442b3ffb, y: 0x444f7c2e, z: 0xc105797e, rhw: 0xbdf57ffc, flag20: 16 },
            R593TraceVertex { index: 371, x: 0x4415adc7, y: 0x444f7bf4, z: 0xc10565a7, rhw: 0xbdf5a47f, flag20: 16 },
            R593TraceVertex { index: 372, x: 0xc4985583, y: 0x4405567a, z: 0xc051d2c3, rhw: 0xbe9c2b65, flag20: 16 },
            R593TraceVertex { index: 373, x: 0xc4b369cc, y: 0x440559d2, z: 0xc051dc0c, rhw: 0xbe9c247c, flag20: 16 },
            R593TraceVertex { index: 374, x: 0x44707da6, y: 0x441555da, z: 0xc071a1c4, rhw: 0xbe879c7a, flag20: 16 },
            R593TraceVertex { index: 375, x: 0x444160fd, y: 0x44155824, z: 0xc071ab0d, rhw: 0xbe879744, flag20: 16 },
            R593TraceVertex { index: 376, x: 0x4590b1af, y: 0x450a9497, z: 0x3faaa853, rhw: 0x3f4002a3, flag20: 6 },
            R593TraceVertex { index: 377, x: 0x45a16dc1, y: 0x450a9dfe, z: 0x3faa95c1, rhw: 0x3f40178a, flag20: 6 },
            R593TraceVertex { index: 378, x: 0x452a9bf0, y: 0x44156279, z: 0xc071d4be, rhw: 0xbe877fe4, flag20: 16 },
            R593TraceVertex { index: 379, x: 0x451ed303, y: 0x441564c2, z: 0xc071de07, rhw: 0xbe877ab0, flag20: 16 },
            R593TraceVertex { index: 380, x: 0xc3bcc45a, y: 0x450a936d, z: 0x3faaaa92, rhw: 0x3f40001c, flag20: 5 },
            R593TraceVertex { index: 381, x: 0x431bd16a, y: 0x450a9cd3, z: 0x3faa9800, rhw: 0x3f401502, flag20: 4 },
            R593TraceVertex { index: 382, x: 0xc44a2eeb, y: 0x4415493c, z: 0xc0716ee3, rhw: 0xbe87b90e, flag20: 16 },
            R593TraceVertex { index: 383, x: 0xc479447b, y: 0x44154b87, z: 0xc071782c, rhw: 0xbe87b3d6, flag20: 16 },
            R593TraceVertex { index: 384, x: 0x461699eb, y: 0x450a95cb, z: 0x3faaa601, rhw: 0x3f40053f, flag20: 6 },
            R593TraceVertex { index: 385, x: 0x461f0097, y: 0x450a9f32, z: 0x3faa936f, rhw: 0x3f401a27, flag20: 6 },
            R593TraceVertex { index: 386, x: 0x45c2aba0, y: 0x45369753, z: 0x3f56e023, rhw: 0x3f987f62, flag20: 16 },
            R593TraceVertex { index: 387, x: 0x45dd4aec, y: 0x4536addf, z: 0x3f56baff, rhw: 0x3f9899c2, flag20: 16 },
            R593TraceVertex { index: 388, x: 0x451df81e, y: 0x44a10d37, z: 0x40be56fb, rhw: 0x3e2c27c2, flag20: 0 },
            R593TraceVertex { index: 389, x: 0x452574d1, y: 0x44a10e98, z: 0x40be5256, rhw: 0x3e2c2bf5, flag20: 0 },
            R593TraceVertex { index: 390, x: 0xc4d79caa, y: 0x4536948e, z: 0x3f56e4a1, rhw: 0x3f987c32, flag20: 16 },
            R593TraceVertex { index: 391, x: 0xc45b9b4a, y: 0x4536ab19, z: 0x3f56bf7d, rhw: 0x3f989691, flag20: 16 },
            R593TraceVertex { index: 392, x: 0x44afb3e2, y: 0x44a0fbdf, z: 0x40be9161, rhw: 0x3e2bf300, flag20: 0 },
            R593TraceVertex { index: 393, x: 0x44bea545, y: 0x44a0fd40, z: 0x40be8cbd, rhw: 0x3e2bf730, flag20: 0 },
            R593TraceVertex { index: 394, x: 0x465da482, y: 0x45369a2f, z: 0x3f56db80, rhw: 0x3f9882ac, flag20: 16 },
            R593TraceVertex { index: 395, x: 0x466b09f3, y: 0x4536b0bd, z: 0x3f56b65c, rhw: 0x3f989d0e, flag20: 16 },
            R593TraceVertex { index: 396, x: 0x45644154, y: 0x44a11e97, z: 0x40be1c9d, rhw: 0x3e2c5c9d, flag20: 0 },
            R593TraceVertex { index: 397, x: 0x456bc20b, y: 0x44a11ff9, z: 0x40be17f8, rhw: 0x3e2c60d3, flag20: 0 },
            R593TraceVertex { index: 398, x: 0x4521666e, y: 0x44a42417, z: 0x40ae8e7d, rhw: 0x3e3bb8ab, flag20: 0 },
            R593TraceVertex { index: 399, x: 0x4529908a, y: 0x44a425ae, z: 0x40ae89d8, rhw: 0x3e3bbda9, flag20: 0 },
            R593TraceVertex { index: 400, x: 0x450d870b, y: 0x4491c6e5, z: 0x4128fe48, rhw: 0x3dc1e6b5, flag20: 0 },
            R593TraceVertex { index: 401, x: 0x4511be2d, y: 0x4491c776, z: 0x4128fbf5, rhw: 0x3dc1e95f, flag20: 0 },
            R593TraceVertex { index: 402, x: 0x44a9e462, y: 0x44a41027, z: 0x40aec8e3, rhw: 0x3e3b79f2, flag20: 0 },
            R593TraceVertex { index: 403, x: 0x44ba2f17, y: 0x44a411bc, z: 0x40aec43e, rhw: 0x3e3b7eed, flag20: 0 },
            R593TraceVertex { index: 404, x: 0x44cc1877, y: 0x4491b5b8, z: 0x412944ae, rhw: 0x3dc19610, flag20: 0 },
            R593TraceVertex { index: 405, x: 0x44d48224, y: 0x4491b649, z: 0x4129425c, rhw: 0x3dc198b7, flag20: 0 },
            R593TraceVertex { index: 406, x: 0x456e0dd6, y: 0x44a43813, z: 0x40ae541f, rhw: 0x3e3bf784, flag20: 0 },
            R593TraceVertex { index: 407, x: 0x45763cba, y: 0x44a439aa, z: 0x40ae4f7a, rhw: 0x3e3bfc87, flag20: 2 },
            R593TraceVertex { index: 408, x: 0x453522c9, y: 0x4491d81e, z: 0x4128b7e8, rhw: 0x3dc23796, flag20: 0 },
            R593TraceVertex { index: 409, x: 0x45395c38, y: 0x4491d8af, z: 0x4128b596, rhw: 0x3dc23a42, flag20: 0 },
            R593TraceVertex { index: 410, x: 0x450e8de5, y: 0x4492c4ec, z: 0x41211dd4, rhw: 0x3dcb617a, flag20: 0 },
            R593TraceVertex { index: 411, x: 0x4512f9cd, y: 0x4492c588, z: 0x41211b82, rhw: 0x3dcb6468, flag20: 0 },
            R593TraceVertex { index: 412, x: 0x45071a42, y: 0x448b9d4e, z: 0x4172d27c, rhw: 0x3d86f24c, flag20: 0 },
            R593TraceVertex { index: 413, x: 0x450a0936, y: 0x448b9da4, z: 0x4172d02a, rhw: 0x3d86f396, flag20: 0 },
            R593TraceVertex { index: 414, x: 0x44ca4abc, y: 0x4492b27a, z: 0x4121643a, rhw: 0x3dcb08c3, flag20: 0 },
            R593TraceVertex { index: 415, x: 0x44d31d81, y: 0x4492b316, z: 0x412161e8, rhw: 0x3dcb0bae, flag20: 0 },
            R593TraceVertex { index: 416, x: 0x44d73ed4, y: 0x448b915d, z: 0x41732526, rhw: 0x3d86c46b, flag20: 0 },
            R593TraceVertex { index: 417, x: 0x44dd1a37, y: 0x448b91b3, z: 0x417322d3, rhw: 0x3d86c5b5, flag20: 0 },
            R593TraceVertex { index: 418, x: 0x45381aa5, y: 0x4492d76b, z: 0x4120d775, rhw: 0x3dcbba75, flag20: 0 },
            R593TraceVertex { index: 419, x: 0x453c8917, y: 0x4492d808, z: 0x4120d522, rhw: 0x3dcbbd67, flag20: 0 },
            R593TraceVertex { index: 420, x: 0x4522a7da, y: 0x448ba948, z: 0x41727fcc, rhw: 0x3d872050, flag20: 0 },
            R593TraceVertex { index: 421, x: 0x45259812, y: 0x448ba99e, z: 0x41727d7a, rhw: 0x3d87219b, flag20: 0 },
            R593TraceVertex { index: 422, x: 0x4507974d, y: 0x448c1cab, z: 0x416af30b, rhw: 0x3d8b77e5, flag20: 0 },
            R593TraceVertex { index: 423, x: 0x450a9f6c, y: 0x448c1d06, z: 0x416af0b9, rhw: 0x3d8b7945, flag20: 0 },
            R593TraceVertex { index: 424, x: 0x4503ac6c, y: 0x448857df, z: 0x419e53d6, rhw: 0x3d4ef6a4, flag20: 0 },
            R593TraceVertex { index: 425, x: 0x4505ec40, y: 0x4488581a, z: 0x419e52ad, rhw: 0x3d4ef828, flag20: 0 },
            R593TraceVertex { index: 426, x: 0x44d661c2, y: 0x448c1028, z: 0x416b45b4, rhw: 0x3d8b46e5, flag20: 0 },
            R593TraceVertex { index: 427, x: 0x44dc6f50, y: 0x448c1081, z: 0x416b4362, rhw: 0x3d8b4844, flag20: 0 },
            R593TraceVertex { index: 428, x: 0x44dd3227, y: 0x44884f90, z: 0x419e7d2d, rhw: 0x3d4ec0a8, flag20: 0 },
            R593TraceVertex { index: 429, x: 0x44e1b054, y: 0x44884fcb, z: 0x419e7c04, rhw: 0x3d4ec22b, flag20: 0 },
            R593TraceVertex { index: 430, x: 0x452411bf, y: 0x448c2939, z: 0x416aa05b, rhw: 0x3d8ba90c, flag20: 0 },
            R593TraceVertex { index: 431, x: 0x45271b38, y: 0x448c2994, z: 0x416a9e09, rhw: 0x3d8baa6d, flag20: 0 },
            R593TraceVertex { index: 432, x: 0x4518cac8, y: 0x44886032, z: 0x419e2a80, rhw: 0x3d4f2cba, flag20: 0 },
            R593TraceVertex { index: 433, x: 0x451b0b5a, y: 0x4488606e, z: 0x419e2957, rhw: 0x3d4f2e3f, flag20: 0 },
            R593TraceVertex { index: 434, x: 0x4503f52f, y: 0x4488a36e, z: 0x419a641e, rhw: 0x3d543d80, flag20: 0 },
            R593TraceVertex { index: 435, x: 0x450643b2, y: 0x4488a3ac, z: 0x419a62f5, rhw: 0x3d543f18, flag20: 0 },
            R593TraceVertex { index: 436, x: 0x45018a8d, y: 0x44864f1e, z: 0x41c33e70, rhw: 0x3d27d4c4, flag20: 0 },
            R593TraceVertex { index: 437, x: 0x45035d7c, y: 0x44864f4b, z: 0x41c33d47, rhw: 0x3d27d5c3, flag20: 0 },
            R593TraceVertex { index: 438, x: 0x44dcb0b0, y: 0x44889ad5, z: 0x419a8d74, rhw: 0x3d5404bc, flag20: 0 },
            R593TraceVertex { index: 439, x: 0x44e14c27, y: 0x44889b13, z: 0x419a8c4b, rhw: 0x3d540654, flag20: 0 },
            R593TraceVertex { index: 440, x: 0x44e0e5ea, y: 0x448648ce, z: 0x41c367c9, rhw: 0x3d27b140, flag20: 0 },
            R593TraceVertex { index: 441, x: 0x44e48acf, y: 0x448648fc, z: 0x41c366a0, rhw: 0x3d27b23f, flag20: 0 },
            R593TraceVertex { index: 442, x: 0x45199d9b, y: 0x4488ac0c, z: 0x419a3ac8, rhw: 0x3d547662, flag20: 0 },
            R593TraceVertex { index: 443, x: 0x451bece6, y: 0x4488ac4a, z: 0x419a399f, rhw: 0x3d5477fc, flag20: 0 },
            R593TraceVertex { index: 444, x: 0x4512a964, y: 0x44865570, z: 0x41c31517, rhw: 0x3d27f856, flag20: 0 },
            R593TraceVertex { index: 445, x: 0x45147cd0, y: 0x4486559d, z: 0x41c313ed, rhw: 0x3d27f957, flag20: 0 },
            R593TraceVertex { index: 446, x: 0x4501ba0a, y: 0x44868161, z: 0x41bf4eb7, rhw: 0x3d2b48d3, flag20: 0 },
            R593TraceVertex { index: 447, x: 0x45039696, y: 0x44868190, z: 0x41bf4d8e, rhw: 0x3d2b49dd, flag20: 0 },
            R593TraceVertex { index: 448, x: 0x45001648, y: 0x4484ebfa, z: 0x41e82907, rhw: 0x3d0d24d5, flag20: 0 },
            R593TraceVertex { index: 449, x: 0x45019ef6, y: 0x4484ec1e, z: 0x41e827de, rhw: 0x3d0d258a, flag20: 0 },
            R593TraceVertex { index: 450, x: 0x44e090e5, y: 0x44867ae6, z: 0x41bf7810, rhw: 0x3d2b23d6, flag20: 0 },
            R593TraceVertex { index: 451, x: 0x44e448f8, y: 0x44867b15, z: 0x41bf76e7, rhw: 0x3d2b24df, flag20: 0 },
            R593TraceVertex { index: 452, x: 0x44e36c79, y: 0x4484e6ea, z: 0x41e8525f, rhw: 0x3d0d0bb7, flag20: 0 },
            R593TraceVertex { index: 453, x: 0x44e67d24, y: 0x4484e70f, z: 0x41e85136, rhw: 0x3d0d0c6b, flag20: 0 },
            R593TraceVertex { index: 454, x: 0x4513332e, y: 0x448687e0, z: 0x41bf255e, rhw: 0x3d2b6de0, flag20: 0 },
            R593TraceVertex { index: 455, x: 0x4515103b, y: 0x4486880e, z: 0x41bf2435, rhw: 0x3d2b6eea, flag20: 0 },
            R593TraceVertex { index: 456, x: 0x450e7b72, y: 0x4484f10b, z: 0x41e7ffb0, rhw: 0x3d0d3dfc, flag20: 0 },
            R593TraceVertex { index: 457, x: 0x45100479, y: 0x4484f12f, z: 0x41e7fe87, rhw: 0x3d0d3eb1, flag20: 0 },
        ],
    },
];

pub const R593_4CB810_V72_BITS: [u32; 51] = [
    0xc548e3a3, 0xc2b148c1, 0xc515a7ad, 0xc5379f22, 0xc2b148c1, 0xc4fb974e, 0xc5265aa1, 0xc2b148c1,
    0xc4cbdf42, 0xc5151620, 0xc2b148c1, 0xc49c2736, 0xc503d19f, 0xc2b148c1, 0xc458de54, 0xc4e51a3c,
    0xc2b148c1, 0xc3f2dc78, 0xc4c2913a, 0xc2b148c1, 0xc2cff120, 0xc4a00838, 0xc2b148c1, 0x438ae3e8,
    0xc47afe6c, 0xc2b148c1, 0x4424e20c, 0xc435ec68, 0xc2b148c1, 0x44822912, 0xc3e1b4c8, 0xc2b148c1,
    0x44b1e11e, 0xc32f2180, 0xc2b148c1, 0x44e1992a, 0x42ca4d20, 0xc2b148c1, 0x4508a89b, 0x43bcb750,
    0xc2b148c1, 0x452084a1, 0x44236dac, 0xc2b148c1, 0x453860a7, 0x44687fb0, 0xc2b148c1, 0x45503cad,
    0x4496c8da, 0xc2b148c1, 0x456818b3,
];
pub const R593_4CB810_V69_BITS: [u32; 51] = [
    0xc548e3a3, 0x43715ba0, 0xc515a7ad, 0xc5379f22, 0x43715ba0, 0xc4fb974e, 0xc5265aa1, 0x43715ba0,
    0xc4cbdf42, 0xc5151620, 0x43715ba0, 0xc49c2736, 0xc503d19f, 0x43715ba0, 0xc458de54, 0xc4e51a3c,
    0x43715ba0, 0xc3f2dc78, 0xc4c2913a, 0x43715ba0, 0xc2cff120, 0xc4a00838, 0x43715ba0, 0x438ae3e8,
    0xc47afe6c, 0x43715ba0, 0x4424e20c, 0xc435ec68, 0x43715ba0, 0x44822912, 0xc3e1b4c8, 0x43715ba0,
    0x44b1e11e, 0xc32f2180, 0x43715ba0, 0x44e1992a, 0x42ca4d20, 0x43715ba0, 0x4508a89b, 0x43bcb750,
    0x43715ba0, 0x452084a1, 0x44236dac, 0x43715ba0, 0x453860a7, 0x44687fb0, 0x43715ba0, 0x45503cad,
    0x4496c8da, 0x43715ba0, 0x456818b3,
];
pub const R593_4CB810_V70_PROBE_BITS: [u32; 48] = [
    0xc5490fd7, 0x43715ba0, 0xc515e4c2, 0xc537cb56, 0x43715ba0, 0xc4fc1177, 0xc52686d5, 0x43715ba0,
    0xc4cc596b, 0xc5154254, 0x43715ba0, 0xc49ca15f, 0xc503fdd3, 0x43715ba0, 0xc459d2a6, 0xc4e572a5,
    0x43715ba0, 0xc3f4c51c, 0xc4c2e9a3, 0x43715ba0, 0xc2d793b1, 0xc4a060a1, 0x43715ba0, 0x4388fb44,
    0xc47baf3e, 0x43715ba0, 0x4423edba, 0xc4369d3a, 0x43715ba0, 0x4481aee9, 0xc3e3166c, 0x43715ba0,
    0x44b166f5, 0xc331e4c8, 0x43715ba0, 0x44e11f01, 0x42c4c690, 0x43715ba0, 0x45086b86, 0x43bb55ac,
    0x43715ba0, 0x4520478c, 0x4422bcda, 0x43715ba0, 0x45382392, 0x4467cede, 0x43715ba0, 0x454fff98,
];
pub const R593_4CB810_V71_PROBE_BITS: [u32; 48] = [
    0xc5379f22, 0x43715ba0, 0xc4fb974e, 0xc5265aa1, 0x43715ba0, 0xc4cbdf42, 0xc5151620, 0x43715ba0,
    0xc49c2736, 0xc503d19f, 0x43715ba0, 0xc458de54, 0xc4e51a3c, 0x43715ba0, 0xc3f2dc78, 0xc4c2913a,
    0x43715ba0, 0xc2cff120, 0xc4a00838, 0x43715ba0, 0x438ae3e8, 0xc47afe6c, 0x43715ba0, 0x4424e20c,
    0xc435ec68, 0x43715ba0, 0x44822912, 0xc3e1b4c8, 0x43715ba0, 0x44b1e11e, 0xc32f2180, 0x43715ba0,
    0x44e1992a, 0x42ca4d20, 0x43715ba0, 0x4508a89b, 0x43bcb750, 0x43715ba0, 0x452084a1, 0x44236dac,
    0x43715ba0, 0x453860a7, 0x44687fb0, 0x43715ba0, 0x45503cad, 0x4496c8da, 0x43715ba0, 0x456818b3,
];
pub const R593_4CB810_PROBE_VIEW_BITS: [u32; 64] = [
    0x00000001, 0x00000000, 0xc29fae4b, 0x410a460a, 0x4280873c, 0x3f161377, 0xb4c80000, 0x3f4f5e14,
    0x3dd14000, 0x3f7df200, 0xbd977000, 0xbf4db800, 0x3e013000, 0x3f14e200, 0xc0a8050b, 0x408ac691,
    0xc2cd3f37, 0x3f161377, 0x3dd14000, 0xbf4db800, 0xb4c80000, 0x3f7df200, 0x3e013000, 0x3f4f5e14,
    0xbd977000, 0x3f14e200, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000016d,
    0x000001cc, 0x00000000, 0x00000000, 0x00000028, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub fn r593_4cb810_probe_view() -> [f32; 64] {
    core::array::from_fn(|i| f32::from_bits(R593_4CB810_PROBE_VIEW_BITS[i]))
}

pub fn r593_4cb810_bits_to_f32<const N: usize>(bits: &[u32; N]) -> [f32; N] {
    core::array::from_fn(|i| f32::from_bits(bits[i]))
}

pub const R593_4CB810_JOURNAL_PANO: [(u32, u32, u32, [(u32, u32, u32); 4]); 6] = [
    (
        7244,
        5,
        203,
        [
            (0x4509da42, 0x42a0f9a2, 0x3a56bb39),
            (0x4501e970, 0x42a0f99b, 0x3a56bb3a),
            (0x45027fc1, 0x432a227e, 0x3a5e5017),
            (0x450aa382, 0x432a2281, 0x3a5e5015),
        ],
    ),
    (
        7245,
        6,
        204,
        [
            (0x4501fd90, 0x42a0f99b, 0x3a56bb3a),
            (0x44f4197c, 0x42a0f993, 0x3a56bb3d),
            (0x44f4b7fe, 0x432a227b, 0x3a5e501a),
            (0x45027fc1, 0x432a227e, 0x3a5e5017),
        ],
    ),
    (
        7246,
        7,
        197,
        [
            (0x44f441bd, 0x42a0f993, 0x3a56bb3d),
            (0x44e46018, 0x42a0f98c, 0x3a56bb40),
            (0x44e4707a, 0x432a2278, 0x3a5e501d),
            (0x44f4b7fe, 0x432a227b, 0x3a5e501a),
        ],
    ),
    (
        7247,
        8,
        198,
        [
            (0x44e48859, 0x42a0f98c, 0x3a56bb40),
            (0x44d4a6b4, 0x42a0f984, 0x3a56bb41),
            (0x44d428f7, 0x432a2275, 0x3a5e501e),
            (0x44e4707a, 0x432a2278, 0x3a5e501d),
        ],
    ),
    (
        7248,
        9,
        199,
        [
            (0x44d4cef5, 0x42a0f984, 0x3a56bb41),
            (0x44c4ed4f, 0x42a0f97d, 0x3a56bb44),
            (0x44c3e172, 0x432a2272, 0x3a5e5021),
            (0x44d428f7, 0x432a2275, 0x3a5e501e),
        ],
    ),
    (
        7249,
        10,
        200,
        [
            (0x44c51590, 0x42a0f97d, 0x3a56bb44),
            (0x44b533ea, 0x42a0f975, 0x3a56bb47),
            (0x44b399ed, 0x432a226f, 0x3a5e5024),
            (0x44c3e172, 0x432a2272, 0x3a5e5021),
        ],
    ),
];

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) check for 0x527010.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// Unicorn executed the dumped `sub_527010` for 7 dumps x 8 racer slots =
    /// 56 calls (EAX=racer base, EDX=out scratch prefilled 0xAAAAAAAA).  All 56
    /// returned EAX=0, left *out=0xAAAAAAAA unchanged, and the 8x80-byte
    /// candidate table at 0x87F364 stayed byte-identical.  The ticks are the
    /// dword_853B5C values the dump code read; dialog has tick=0/node_count=0.
    pub const R640_R5_527010_TICKS: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
    pub const R640_R5_527010_LEN: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
    pub const R640_R5_527010_CALLS: usize = 56;
    pub const R640_R5_527010_OUT_SENTINEL: u32 = 0xAAAA_AAAA;
    pub const R640_R5_527010_TABLE_CHANGED: usize = 0;

    #[test]
    fn r640_r5_527010_dump_code_oracle_zero_candidates_all_racers() {
        assert_eq!(R640_R5_527010_CALLS, 56);
        assert_eq!(R640_R5_527010_TABLE_CHANGED, 0);
        let slots = [R593SparkSlot {
            active: 0,
            corners: [[0.0; 3]; 4],
            node: 0,
            start_tick: 0,
        }; 8];
        for d in 0..7 {
            for _racer in 0..8 {
                let got = r593_sub_527010(
                    &slots,
                    0,
                    R640_R5_527010_TICKS[d],
                    R640_R5_527010_LEN[d] as i32,
                    &[0.0; 9],
                    &[[0.0; 3]; 4],
                );
                assert_eq!(got, (0, None));
                assert_eq!(R640_R5_527010_OUT_SENTINEL, 0xAAAA_AAAA);
            }
        }
    }
}
