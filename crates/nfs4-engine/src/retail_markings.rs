//! Retail procedural markings (HILLS journal texture slots 1, 7 and 11),
//! Round 309.
//!
//! Numeric evidence from the pairfinal NFS4JSTR journal + state.json camera +
//! HILLS TR.FRD VRoad (no screenshot / image metric):
//!
//! * slot 1 (16x16, yellow/alpha): two edge strips per road quad.  Far row
//!   `v=0` and near row `v=1`, local `u` 0 at the strip start and 1 at its end.
//!   left: `lat = -4.61438 + u * 0.5*|right|`; right:
//!   `lat = +4.61438 + u * 0.5*|right|`.  `|right|` is the *unnormalised*
//!   VRoad right-vector horizontal length (~0.986), so the 0.5-unit strip is
//!   ~0.493 m wide (not 0.5 m).  Lateral direction is the chord-perpendicular
//!   (same as ZR01).
//! * slot 7 (16x16, white dashed/alpha): one centre strip per road quad,
//!   `lat = 0 + u * 0.5*|right|`, same UV/vertex order.
//! * The rows are not the ZR01 rows but shifted by `+/- 0.0533` of a VRoad
//!   chord around `t=0.522`: far row at `t = 0.522 + delta`, near row at
//!   `t = 0.522 - delta` on the previous segment (measured t far 0.5724,
//!   near 0.4660 over 82 clean quads; delta_t mean 0.0533, stdev 0.0007).
//!   This makes each marking quad 5.11 m long (vs 4.61 m for ZR01) and they
//!   overlap their neighbours.  A vertical lift of 0.0038 m relative to the
//!   engine's `retail_road::row_center` approximation matches the journal
//!   marking vertex y (relative to the actual ZR01 row centre the measured
//!   lift is 0.0250 m; the row approximation itself is +0.0206 m high).
//! * quad set: 82 quads from camera road_node 1065 (1065..=1086, 0..=59);
//!   the marking generator includes the loop-closing quad 1086 and one extra
//!   quad past the ZR01 80-quad window.  `build_lines` emits all 1087 quads
//!   because the engine camera is overridden after load (same simplification
//!   as `retail_road::build`).
//! * slot 11 (64x64, dark/alpha): not a lane line.  It is an alpha-blended
//!   dark decal.  Six journal draws are full half-road quads at the ZR01 row
//!   grid (t=0.522, lat 0..+/-4.614) for the two nearest opponents' road
//!   nodes: right half quads 1067..=1069 for racer[1] (node 1068) and left
//!   half 1070..=1072 for racer[2] (node 1071).  They are lifted 0.0707 m
//!   above the engine's `row_center` approximation (=0.075 m above the
//!   journal ZR01 row) and use tiled UVs (see `SHADOW_RIGHT_V` etc.), vertex
//!   colour 0x6fffffff.  The other five slot-11 draws are 2 m wide car
//!   shadows around racers 3..=7; their formula is not recovered here.
//!
//! None of slots 1/7/11 matches any of the 327 16x16 entries of all 331
//! QFS + 5 FSH game files (max RGB MAD<20 scan: 0 hits); they are runtime
//! generated textures, so `textures()` rebuilds the exact 16x16/64x64 RGBA
//! bytes from a small RLE of the journal texture memory.

use nfs4_assets::frd::VRoad;

use crate::retail_road::{measured_row_center, row_center, row_right, ZR01_HALF_WIDTH, ZR01_ROW_T};

/// Journal texture slot / engine texture key for the yellow edge lines.
pub const EDGE_TEXTURE: &str = "slot1";
/// Journal texture slot / engine texture key for the centre dashed line.
pub const CENTER_TEXTURE: &str = "slot7";
/// Journal texture slot / engine texture key for the dark car shadows.
pub const SHADOW_TEXTURE: &str = "slot11";

/// Least-squares chord parameter at the centre of the marking rows: journal
/// 78-row fit gives far t=0.5725, near t=0.4660 -> mean 0.51925.
pub const MARK_ROW_BASE: f32 = 0.51925;
/// Half the row parameter shift that makes marking quads overlap.
pub const MARK_ROW_DELTA: f32 = 0.0532;
/// Vertical lift of the lane-line quads relative to `retail_road::row_center`.
pub const MARK_Y_LIFT: f32 = 0.0038;
/// Width unit of the lane strips multiplied by the raw VRoad right length.
pub const MARK_WIDTH_UNIT: f32 = 0.5;
/// Vertical lift of the shadow strips relative to the reconstructed
/// `retail_road::row_center` (Round-309 baseline).
pub const SHADOW_Y_LIFT: f32 = 0.0707;
/// Shadow lift used only with the env-gated HILLS measured-row calibration.
const SHADOW_Y_LIFT_MEASURED_ROWS: f32 = 0.0750;
/// Explicit tangent displacement of the marking rows relative to the measured
/// ZR01 row centre (journal clean vertices: far +0.24649, near -0.24662).
pub const MARK_TANGENT_JOG: f32 = 0.24655;
/// Vertical lift of the marking rows relative to the measured ZR01 row centre
/// (journal residual after tangent decomposition: .02478 mean, std .00126).
pub const MARK_Y_LIFT_MEASURED: f32 = 0.02440;
/// Vertex colour of the slot-11 shadow strips (ARGB; alpha=111).
pub const SHADOW_COLOR: u32 = 0x6fff_ffff;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkingVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
}

#[derive(Clone, Debug, Default)]
pub struct MarkingLayer {
    pub vertices: Vec<MarkingVertex>,
    pub indices: Vec<u32>,
}

impl MarkingLayer {
    fn push_quad(
        &mut self,
        far_inner: [f32; 3],
        far_outer: [f32; 3],
        near_inner: [f32; 3],
        near_outer: [f32; 3],
        color: u32,
    ) {
        let base = self.vertices.len() as u32;
        // vertex order copied from the journal: k0 inner-far (u0, v0),
        // k1 outer-far (u1, v0), k2 outer-near (u1, v1), k3 inner-near (u0, v1)
        self.vertices.push(MarkingVertex {
            position: far_inner,
            uv: [0.0, 0.0],
            color,
        });
        self.vertices.push(MarkingVertex {
            position: far_outer,
            uv: [1.0, 0.0],
            color,
        });
        self.vertices.push(MarkingVertex {
            position: near_outer,
            uv: [1.0, 1.0],
            color,
        });
        self.vertices.push(MarkingVertex {
            position: near_inner,
            uv: [0.0, 1.0],
            color,
        });
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

#[derive(Clone, Debug, Default)]
pub struct RetailMarkings {
    /// Slot 1: yellow edge lines (2 strips per road quad).
    pub edges: MarkingLayer,
    /// Slot 7: white centre dashes (1 strip per road quad).
    pub center: MarkingLayer,
    /// Slot 11: full-half dark shadow strips of the two nearest opponents.
    pub shadows: MarkingLayer,
}

/// `lerp(ref[row], ref[row+1], t)` with the loop-closing row `row == n-1`
/// interpolating from the last sample back to sample 0.
pub fn row_at(vroad: &[VRoad], row: usize, t: f32) -> [f32; 3] {
    let n = vroad.len();
    if n == 0 {
        return [0.0; 3];
    }
    let i = row % n;
    let j = (i + 1) % n;
    let a = vroad[i].ref_pt;
    let b = vroad[j].ref_pt;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn right_len(vroad: &[VRoad], row: usize) -> f32 {
    let r = vroad[row % vroad.len()].right;
    (r[0] * r[0] + r[2] * r[2]).sqrt()
}

/// Unit 3D direction of the VRoad chord of segment `row` (wrap at n-1).
fn chord_unit(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    let a = vroad[row % n].ref_pt;
    let b = vroad[(row + 1) % n].ref_pt;
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if l <= 1e-12 {
        return [0.0; 3];
    }
    [d[0] / l, d[1] / l, d[2] / l]
}

/// Build the slot-1 (edge) and slot-7 (centre) lane layers for every road
/// quad `q = 0..vroad.len()` (1087 for HILLS; the loop-closing quad included).
#[derive(Clone, Copy)]
struct MarkChannel {
    jog_far: f32,
    jog_near: f32,
    lift_far: f32,
    lift_near: f32,
    width: f32,
    half: f32,
}

// Round 315b: per-channel LSQ on the 952 clean journal slot1/slot7 vertices in
// the proper-gstate row frame (channels: slot7 centre, slot1 left edge,
// slot1 right edge; parameters: far/near tangent jog, far/near vertical lift,
// width unit and half-width).  Residual mean 2.42/2.41/2.54 mm per channel
// (global model 2.65 mm); these are memory-derived constants, not per-row tables.
const MARK_CH_CENTER: MarkChannel = MarkChannel {
    jog_far: 0.24655,
    jog_near: 0.24655,
    lift_far: 0.02440,
    lift_near: 0.02440,
    width: 0.5,
    half: 0.0,
};
const MARK_CH_LEFT: MarkChannel = MarkChannel {
    jog_far: 0.24655,
    jog_near: 0.24655,
    lift_far: 0.02440,
    lift_near: 0.02440,
    width: 0.5,
    half: 4.615198,
};
const MARK_CH_RIGHT: MarkChannel = MarkChannel {
    jog_far: 0.24655,
    jog_near: 0.24655,
    lift_far: 0.02440,
    lift_near: 0.02440,
    width: 0.5,
    half: 4.615198,
};

/// Build the slot-1 (edge) and slot-7 (centre) lane layers for every road
/// quad `q = 0..vroad.len()` (1087 for HILLS; the loop-closing quad included).
pub fn build_lines(vroad: &[VRoad]) -> (MarkingLayer, MarkingLayer) {
    let mut edges = MarkingLayer::default();
    let mut center = MarkingLayer::default();
    let n = vroad.len();
    if n < 2 {
        return (edges, center);
    }
    let white = 0xffff_ffffu32;
    let hills = crate::retail_road::is_hills_pairfinal_vroad(vroad);
    for q in 0..n {
        let near = (q + n - 1) % n;
        let (fb, nb) = if hills {
            (
                crate::retail_road::row_center_for_markings(vroad, q),
                crate::retail_road::row_center_for_markings(vroad, near),
            )
        } else {
            let fc = row_at(vroad, q, MARK_ROW_BASE + MARK_ROW_DELTA);
            let nc = row_at(vroad, near, MARK_ROW_BASE - MARK_ROW_DELTA);
            (
                [fc[0], fc[1] + MARK_Y_LIFT, fc[2]],
                [nc[0], nc[1] + MARK_Y_LIFT, nc[2]],
            )
        };
        let (tf, tn) = if hills {
            (chord_unit(vroad, q), chord_unit(vroad, near))
        } else {
            ([0.0; 3], [0.0; 3])
        };
        let apply = |ch: &MarkChannel| -> ([f32; 3], [f32; 3]) {
            if !hills {
                return (fb, nb);
            }
            let fc = [
                fb[0] + tf[0] * ch.jog_far,
                fb[1] + tf[1] * ch.jog_far + ch.lift_far,
                fb[2] + tf[2] * ch.jog_far,
            ];
            let nc = [
                nb[0] - tn[0] * ch.jog_near,
                nb[1] - tn[1] * ch.jog_near + ch.lift_near,
                nb[2] - tn[2] * ch.jog_near,
            ];
            (fc, nc)
        };
        let (c_far, c_near) = apply(&MARK_CH_CENTER);
        let (l_far, l_near) = apply(&MARK_CH_LEFT);
        let (r_far, r_near) = apply(&MARK_CH_RIGHT);
        let rf = row_right(vroad, q);
        let rn = row_right(vroad, near);
        let rlf = right_len(vroad, q);
        let rln = right_len(vroad, near);
        // slot 7: [0, +w] from the centreline.
        let wf7 = MARK_CH_CENTER.width * rlf;
        let wn7 = MARK_CH_CENTER.width * rln;
        center.push_quad(
            c_far,
            [c_far[0] + rf[0] * wf7, c_far[1], c_far[2] + rf[2] * wf7],
            c_near,
            [c_near[0] + rn[0] * wn7, c_near[1], c_near[2] + rn[2] * wn7],
            white,
        );
        // slot 1 left: [-half, -half+w] (u=0 at the outer road edge).
        let half_l = if hills {
            MARK_CH_LEFT.half
        } else {
            ZR01_HALF_WIDTH
        };
        let fl = [
            l_far[0] - rf[0] * half_l,
            l_far[1],
            l_far[2] - rf[2] * half_l,
        ];
        let nl = [
            l_near[0] - rn[0] * half_l,
            l_near[1],
            l_near[2] - rn[2] * half_l,
        ];
        let wfl = MARK_CH_LEFT.width * rlf;
        let wnl = MARK_CH_LEFT.width * rln;
        edges.push_quad(
            fl,
            [fl[0] + rf[0] * wfl, fl[1], fl[2] + rf[2] * wfl],
            nl,
            [nl[0] + rn[0] * wnl, nl[1], nl[2] + rn[2] * wnl],
            white,
        );
        // slot 1 right: [+half, +half+w].
        let half_r = if hills {
            MARK_CH_RIGHT.half
        } else {
            ZR01_HALF_WIDTH
        };
        let fr = [
            r_far[0] + rf[0] * half_r,
            r_far[1],
            r_far[2] + rf[2] * half_r,
        ];
        let nr = [
            r_near[0] + rn[0] * half_r,
            r_near[1],
            r_near[2] + rn[2] * half_r,
        ];
        let wfr = MARK_CH_RIGHT.width * rlf;
        let wnr = MARK_CH_RIGHT.width * rln;
        edges.push_quad(
            fr,
            [fr[0] + rf[0] * wfr, fr[1], fr[2] + rf[2] * wfr],
            nr,
            [nr[0] + rn[0] * wnr, nr[1], nr[2] + rn[2] * wnr],
            white,
        );
    }
    (edges, center)
}

/// v coordinate of the right-half shadow strip at row `node-2 .. node+1`
/// (journal draws 6280..6282) and of the left-half strip (5636..5638).
const SHADOW_RIGHT_V: [f32; 4] = [-0.927, 0.01556, 0.9593, 1.90334];
const SHADOW_LEFT_V: [f32; 4] = [-0.96727, 0.00447, 0.97622, 1.94746];
/// Tiled u range of the slot-11 strips across one half-road.
const SHADOW_RIGHT_U: [f32; 2] = [-0.6905, 1.5074];
const SHADOW_LEFT_U: [f32; 2] = [-0.4607, 1.6355];

fn shadow_vertex(p: [f32; 3], u: f32, v: f32, lift: f32) -> MarkingVertex {
    MarkingVertex {
        position: [p[0], p[1] + lift, p[2]],
        uv: [u, v],
        color: SHADOW_COLOR,
    }
}

/// Build the slot-11 full-half shadow strips for the two nearest opponents.
/// `racer_nodes` are the opponents' VRoad road nodes (journal: 1068 and 1071
/// for the first two), `racer_lanes` their lateral offsets (sign selects the
/// road half).  Only the first two entries get the 3-quad strip — the journal
/// shows exactly those two; the 2 m-wide shadows of the remaining opponents
/// are not reconstructed by this function.
pub fn build_shadow_strips(
    vroad: &[VRoad],
    racer_nodes: &[usize],
    racer_lanes: &[f32],
) -> MarkingLayer {
    let mut layer = MarkingLayer::default();
    let n = vroad.len();
    if n < 2 {
        return layer;
    }
    for k in 0..racer_nodes.len().min(7) {
        let node = racer_nodes[k] % n;
        let lift = if crate::retail_road::is_hills_pairfinal_vroad(vroad)
            || measured_row_center(vroad, node).is_some()
        {
            SHADOW_Y_LIFT_MEASURED_ROWS
        } else {
            SHADOW_Y_LIFT
        };
        let lane = racer_lanes.get(k).copied().unwrap_or(0.0);
        if k >= 2 {
            // Round 314: the journal's remaining 5 slot-11 draws are 2 m-wide
            // single-quad shadows behind the other opponents: rows node-1 -> node,
            // lateral range lane-1 .. lane+1, UV 0..1 both ways (journal clean
            // vertices: d4804/d3976/d3042/d2274/d1706, lanes +2.5,-2.5,+2.5,-2.5,+2.75).
            let near_row = (node + n - 1) % n;
            let cf = row_center(vroad, node);
            let cn = row_center(vroad, near_row);
            let rf = row_right(vroad, node);
            let rn = row_right(vroad, near_row);
            let lo = lane - 1.0;
            let hi = lane + 1.0;
            let f_lo = [cf[0] + rf[0] * lo, cf[1], cf[2] + rf[2] * lo];
            let f_hi = [cf[0] + rf[0] * hi, cf[1], cf[2] + rf[2] * hi];
            let n_lo = [cn[0] + rn[0] * lo, cn[1], cn[2] + rn[2] * lo];
            let n_hi = [cn[0] + rn[0] * hi, cn[1], cn[2] + rn[2] * hi];
            let base = layer.vertices.len() as u32;
            layer.vertices.push(shadow_vertex(f_lo, 0.0, 0.0, lift));
            layer.vertices.push(shadow_vertex(f_hi, 1.0, 0.0, lift));
            layer.vertices.push(shadow_vertex(n_hi, 1.0, 1.0, lift));
            layer.vertices.push(shadow_vertex(n_lo, 0.0, 1.0, lift));
            layer
                .indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            continue;
        }
        let right = racer_lanes.get(k).copied().unwrap_or(0.0) >= 0.0;
        let (ulo, uhi) = if right {
            (SHADOW_RIGHT_U[0], SHADOW_RIGHT_U[1])
        } else {
            (SHADOW_LEFT_U[0], SHADOW_LEFT_U[1])
        };
        let vv = if right {
            &SHADOW_RIGHT_V
        } else {
            &SHADOW_LEFT_V
        };
        for d in 0..3usize {
            // quads node-1 ..= node+1 -> far row node+d-1, near row node+d-2
            let far_row = (node + d + n - 1) % n;
            let near_row = (node + d + n - 2) % n;
            let cf = row_center(vroad, far_row);
            let cn = row_center(vroad, near_row);
            let rf = row_right(vroad, far_row);
            let rn = row_right(vroad, near_row);
            let vf = vv[d + 1];
            let vn = vv[d];
            let h = ZR01_HALF_WIDTH;
            // ordering copies the journal half-quads:
            //   left  : outer far (u at lo), centre far (u at hi), centre near, outer near
            //   right : centre far (u at lo), outer far (u at hi), outer near, centre near
            let f_lo = [cf[0] - rf[0] * h, cf[1], cf[2] - rf[2] * h];
            let f_hi = [cf[0] + rf[0] * h, cf[1], cf[2] + rf[2] * h];
            let n_lo = [cn[0] - rn[0] * h, cn[1], cn[2] - rn[2] * h];
            let n_hi = [cn[0] + rn[0] * h, cn[1], cn[2] + rn[2] * h];
            let base = layer.vertices.len() as u32;
            if right {
                layer.vertices.push(shadow_vertex(cf, ulo, vf, lift));
                layer.vertices.push(shadow_vertex(f_hi, uhi, vf, lift));
                layer.vertices.push(shadow_vertex(n_hi, uhi, vn, lift));
                layer.vertices.push(shadow_vertex(cn, ulo, vn, lift));
            } else {
                layer.vertices.push(shadow_vertex(f_lo, ulo, vf, lift));
                layer.vertices.push(shadow_vertex(cf, uhi, vf, lift));
                layer.vertices.push(shadow_vertex(cn, uhi, vn, lift));
                layer.vertices.push(shadow_vertex(n_lo, ulo, vn, lift));
            }
            layer
                .indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    layer
}

#[derive(Clone, Debug)]
pub struct MarkingTexture {
    pub key: &'static str,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn decode_rle(palette: &[[u8; 4]], runs: &[(u8, u16)]) -> Vec<u8> {
    let mut out = Vec::new();
    for &(idx, count) in runs {
        let px = palette[idx as usize];
        for _ in 0..count {
            out.extend_from_slice(&px);
        }
    }
    out
}

/// Rebuild the three runtime-generated journal textures (16x16, 16x16, 64x64)
/// from an RLE of the journal texture memory.  No FSH file matches them.
pub fn textures() -> Vec<MarkingTexture> {
    vec![
        MarkingTexture {
            key: EDGE_TEXTURE,
            width: 16,
            height: 16,
            rgba: decode_rle(EDGE_PALETTE, EDGE_RUNS),
        },
        MarkingTexture {
            key: CENTER_TEXTURE,
            width: 16,
            height: 16,
            rgba: decode_rle(CENTER_PALETTE, CENTER_RUNS),
        },
        MarkingTexture {
            key: SHADOW_TEXTURE,
            width: 64,
            height: 64,
            rgba: decode_rle(SHADOW_PALETTE, SHADOW_RUNS),
        },
    ]
}

const EDGE_PALETTE: &[[u8; 4]] = &[
    [0, 0, 0, 0],
    [197, 170, 58, 128],
    [215, 202, 49, 128],
    [215, 202, 49, 255],
    [230, 202, 49, 255],
    [230, 210, 49, 255],
];
const EDGE_RUNS: &[(u8, u16)] = &[
    (0, 5),
    (1, 1),
    (4, 2),
    (3, 2),
    (2, 1),
    (0, 10),
    (1, 1),
    (4, 2),
    (3, 2),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 4),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 1),
    (5, 2),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 2),
    (5, 1),
    (4, 1),
    (2, 1),
    (0, 10),
    (2, 1),
    (4, 4),
    (2, 1),
    (0, 5),
];

const CENTER_PALETTE: &[[u8; 4]] = &[
    [0, 0, 0, 0],
    [202, 198, 216, 128],
    [221, 218, 216, 164],
    [221, 218, 216, 255],
    [226, 226, 228, 164],
    [226, 226, 228, 255],
];
const CENTER_RUNS: &[(u8, u16)] = &[
    (0, 5),
    (1, 1),
    (2, 1),
    (4, 2),
    (2, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (3, 1),
    (5, 2),
    (3, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (3, 1),
    (5, 2),
    (3, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (3, 1),
    (5, 2),
    (3, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (3, 1),
    (5, 2),
    (3, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (3, 1),
    (5, 2),
    (3, 1),
    (1, 1),
    (0, 10),
    (1, 1),
    (2, 2),
    (4, 1),
    (2, 1),
    (1, 1),
    (0, 149),
];

const SHADOW_PALETTE: &[[u8; 4]] = &[
    [0, 0, 0, 0],
    [0, 0, 17, 17],
    [0, 0, 17, 34],
    [0, 0, 17, 51],
    [0, 0, 17, 68],
    [0, 0, 17, 85],
    [0, 0, 17, 102],
    [0, 0, 17, 119],
    [0, 0, 17, 136],
    [0, 0, 17, 153],
    [0, 0, 17, 170],
    [0, 0, 17, 187],
    [0, 0, 17, 204],
    [0, 0, 17, 221],
    [0, 0, 17, 238],
    [0, 0, 17, 255],
];
const SHADOW_RUNS: &[(u8, u16)] = &[
    (0, 133),
    (3, 1),
    (4, 1),
    (6, 1),
    (8, 2),
    (9, 4),
    (10, 36),
    (9, 4),
    (8, 2),
    (6, 1),
    (4, 1),
    (3, 1),
    (1, 1),
    (0, 8),
    (3, 1),
    (4, 1),
    (6, 1),
    (8, 1),
    (10, 1),
    (11, 2),
    (12, 6),
    (13, 1),
    (12, 2),
    (13, 8),
    (12, 1),
    (13, 1),
    (12, 1),
    (13, 3),
    (12, 2),
    (13, 4),
    (12, 2),
    (13, 5),
    (12, 6),
    (11, 2),
    (10, 1),
    (8, 1),
    (6, 1),
    (4, 1),
    (3, 1),
    (1, 1),
    (0, 6),
    (3, 1),
    (5, 1),
    (7, 1),
    (9, 1),
    (10, 1),
    (11, 1),
    (12, 1),
    (13, 4),
    (14, 36),
    (13, 4),
    (12, 1),
    (11, 1),
    (10, 1),
    (9, 1),
    (6, 1),
    (4, 1),
    (3, 1),
    (2, 1),
    (0, 4),
    (3, 1),
    (5, 1),
    (7, 1),
    (9, 1),
    (10, 1),
    (12, 1),
    (13, 2),
    (14, 44),
    (13, 2),
    (12, 1),
    (10, 1),
    (9, 1),
    (7, 1),
    (5, 1),
    (3, 1),
    (0, 4),
    (4, 1),
    (7, 1),
    (10, 1),
    (11, 1),
    (12, 1),
    (13, 2),
    (14, 1),
    (15, 44),
    (14, 1),
    (13, 2),
    (12, 1),
    (11, 1),
    (9, 1),
    (7, 1),
    (4, 1),
    (0, 4),
    (6, 1),
    (9, 1),
    (11, 1),
    (12, 1),
    (13, 1),
    (14, 2),
    (15, 46),
    (14, 1),
    (13, 2),
    (12, 1),
    (11, 1),
    (9, 1),
    (6, 1),
    (0, 4),
    (8, 1),
    (11, 1),
    (13, 2),
    (14, 2),
    (15, 48),
    (14, 2),
    (13, 1),
    (12, 1),
    (11, 1),
    (8, 1),
    (0, 4),
    (9, 1),
    (11, 1),
    (13, 1),
    (14, 2),
    (15, 50),
    (14, 2),
    (13, 1),
    (11, 1),
    (8, 1),
    (0, 4),
    (9, 1),
    (12, 1),
    (13, 1),
    (14, 1),
    (15, 52),
    (14, 1),
    (13, 1),
    (12, 1),
    (9, 1),
    (0, 4),
    (9, 1),
    (12, 1),
    (13, 1),
    (14, 1),
    (15, 52),
    (14, 1),
    (13, 1),
    (12, 1),
    (9, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (13, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (10, 1),
    (12, 1),
    (14, 2),
    (15, 52),
    (14, 2),
    (12, 1),
    (10, 1),
    (0, 4),
    (9, 1),
    (12, 1),
    (13, 1),
    (14, 1),
    (15, 52),
    (14, 1),
    (13, 1),
    (12, 1),
    (9, 1),
    (0, 4),
    (9, 1),
    (12, 1),
    (13, 1),
    (14, 1),
    (15, 52),
    (14, 1),
    (13, 1),
    (12, 1),
    (9, 1),
    (0, 4),
    (9, 1),
    (11, 1),
    (13, 1),
    (14, 2),
    (15, 50),
    (14, 2),
    (13, 1),
    (11, 1),
    (8, 1),
    (0, 4),
    (8, 1),
    (11, 1),
    (13, 2),
    (14, 2),
    (15, 48),
    (14, 2),
    (13, 1),
    (12, 1),
    (11, 1),
    (8, 1),
    (0, 4),
    (6, 1),
    (9, 1),
    (11, 1),
    (12, 1),
    (13, 2),
    (14, 1),
    (15, 46),
    (14, 1),
    (13, 2),
    (12, 1),
    (11, 1),
    (9, 1),
    (6, 1),
    (0, 4),
    (4, 1),
    (7, 1),
    (9, 1),
    (11, 1),
    (12, 1),
    (13, 2),
    (14, 1),
    (15, 44),
    (14, 1),
    (13, 2),
    (12, 1),
    (11, 1),
    (9, 1),
    (7, 1),
    (4, 1),
    (0, 4),
    (3, 1),
    (5, 1),
    (7, 1),
    (9, 1),
    (10, 1),
    (12, 1),
    (13, 2),
    (14, 44),
    (13, 1),
    (12, 1),
    (11, 1),
    (10, 1),
    (9, 1),
    (7, 1),
    (5, 1),
    (3, 1),
    (0, 4),
    (2, 1),
    (3, 1),
    (4, 1),
    (6, 1),
    (8, 1),
    (10, 1),
    (11, 1),
    (12, 1),
    (13, 4),
    (14, 36),
    (13, 4),
    (12, 1),
    (11, 1),
    (10, 1),
    (8, 1),
    (6, 1),
    (4, 1),
    (3, 1),
    (1, 1),
    (0, 5),
    (1, 1),
    (3, 1),
    (4, 1),
    (6, 1),
    (8, 1),
    (10, 1),
    (11, 3),
    (12, 40),
    (11, 3),
    (10, 1),
    (8, 1),
    (6, 1),
    (4, 1),
    (3, 1),
    (1, 1),
    (0, 7),
    (1, 1),
    (3, 1),
    (4, 1),
    (6, 1),
    (7, 1),
    (8, 1),
    (9, 4),
    (10, 36),
    (9, 4),
    (8, 1),
    (7, 1),
    (6, 1),
    (4, 1),
    (3, 1),
    (1, 1),
    (0, 132),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn straight(n: usize, step: f32) -> Vec<VRoad> {
        (0..n)
            .map(|i| VRoad {
                ref_pt: [i as f32 * step, 0.0, 0.0],
                normal: [0.0, 1.0, 0.0],
                forward: [1.0, 0.0, 0.0],
                right: [0.0, 0.0, -1.0],
                left_wall: 19.0,
                right_wall: 19.0,
                ..Default::default()
            })
            .collect()
    }

    #[test]
    fn marking_rows_use_plus_minus_delta_and_vertical_lift() {
        let v = straight(4, 10.0);
        // quad 1: far row 1 at t=.5753, near row 0 at t=.4687
        let edges = build_lines(&v).0;
        assert_eq!(edges.vertices.len(), 4 * 2 * 4); // 4 quads x 2 strips x 4 verts
                                                     // first quad (q=0) left strip: far = row0+.57245, near = row3 (wrap) - .46605
        let far = edges.vertices[0].position[0];
        assert!(
            (far - 10.0 * (MARK_ROW_BASE + MARK_ROW_DELTA)).abs() < 1e-3,
            "{far}"
        );
        // quad 1 left strip begins at vertex index 8 (build_lines pushes centre
        // strip then left/right edge strips per quad)
        let left_q1_far = edges.vertices[8].position[0];
        assert!((left_q1_far - 10.0 * (1.0 + MARK_ROW_BASE + MARK_ROW_DELTA)).abs() < 1e-3);
        let left_q1_near = edges.vertices[11].position[0];
        assert!((left_q1_near - 10.0 * (MARK_ROW_BASE - MARK_ROW_DELTA)).abs() < 1e-3);
        assert!((edges.vertices[0].position[1] - MARK_Y_LIFT).abs() < 1e-6);
    }

    #[test]
    fn edge_strips_have_only_local_uv_and_measured_width() {
        let v = straight(4, 10.0);
        let (edges, center) = build_lines(&v);
        // left strip of quad0: lat -4.61438 .. -4.61438 + 0.5
        let y = edges.vertices[1].position[2] - edges.vertices[0].position[2];
        assert!((y.abs() - 0.5).abs() < 1e-5, "{y}");
        assert_eq!(edges.vertices[0].uv, [0.0, 0.0]);
        assert_eq!(edges.vertices[1].uv, [1.0, 0.0]);
        assert_eq!(edges.vertices[2].uv, [1.0, 1.0]);
        assert_eq!(edges.vertices[3].uv, [0.0, 1.0]);
        // right strip of quad0 = vertices 4..8: +right is -z for this straight
        // synthetic road (chord +x => normalize(dz,0,-dx) = -z).
        assert!((edges.vertices[4].position[2] + ZR01_HALF_WIDTH).abs() < 1e-4);
        // centre strip: lat 0 .. 0.5
        let wy = center.vertices[1].position[2] - center.vertices[0].position[2];
        assert!((wy.abs() - 0.5).abs() < 1e-6);
        assert_eq!(&center.indices[..6], &[0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn shadow_strips_cover_three_quads_with_tiled_uv() {
        let v = straight(12, 4.615);
        let s = build_shadow_strips(&v, &[6, 9], &[2.5, -2.5]);
        assert_eq!(s.vertices.len(), 2 * 3 * 4);
        assert_eq!(s.indices.len(), 2 * 3 * 6);
        // right strip first vertex: centre far row at node-1? d=0 far row=node-1
        assert_eq!(s.vertices[0].uv, [SHADOW_RIGHT_U[0], SHADOW_RIGHT_V[1]]);
        assert_eq!(s.vertices[3].uv, [SHADOW_RIGHT_U[0], SHADOW_RIGHT_V[0]]);
        assert_eq!(s.vertices[0].color, SHADOW_COLOR);
        assert!((s.vertices[0].position[1] - SHADOW_Y_LIFT).abs() < 1e-5);
    }

    #[test]
    fn textures_decode_to_expected_sizes_and_hashes() {
        let ts = textures();
        assert_eq!(ts.len(), 3);
        assert_eq!(
            (ts[0].key, ts[0].width, ts[0].height, ts[0].rgba.len()),
            (EDGE_TEXTURE, 16, 16, 16 * 16 * 4)
        );
        assert_eq!(
            (ts[1].key, ts[1].width, ts[1].height, ts[1].rgba.len()),
            (CENTER_TEXTURE, 16, 16, 16 * 16 * 4)
        );
        assert_eq!(
            (ts[2].key, ts[2].width, ts[2].height, ts[2].rgba.len()),
            (SHADOW_TEXTURE, 64, 64, 64 * 64 * 4)
        );
        // FNV-1a 64 of the journal slot PNG rgba arrays (from journal manifest).
        fn fnv(bytes: &[u8]) -> u64 {
            let mut h = 0xcbf29ce484222325u64;
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            h
        }
        assert_eq!(fnv(&ts[0].rgba), 0xb1a810a0fd315a4d, "slot1");
        assert_eq!(fnv(&ts[1].rgba), 0x7253d214dafa5dfe, "slot7");
        assert_eq!(fnv(&ts[2].rgba), 0x44e0033b233da109, "slot11");
    }
}
