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
//! * Round 316: the marking row offset is NOT a chord scalar.  Back-projecting
//!   the clean journal vertices with the proper gstate inverse and fitting
//!   against the proper-gstate `row_center` gives (320 slot-7 vertices:
//!   mean 0.036 mm, max 0.081 mm):
//!   `far  = row_center(q)   + 0.25 * VRoad[q].forward + (0, 0.025, 0)`,
//!   `near = row_center(q-1) - 0.25 * VRoad[q].forward + (0, 0.025, 0)`
//!   where `forward` is the raw, un-normalised VRoad field.  That is why the
//!   per-row chord parameter varies (0.5527..0.5538; rows 1084/1085 have the
//!   long 4.976 m chords) and it is reproduced by the formula to 4e-6 mean /
//!   1.35e-5 max.  The lateral unit is `normalize_xz(VRoad[q+1].right)` far /
//!   `VRoad[q].right` near, strip width `0.5*|right|` of the same node; the
//!   slot-1 `+/-4.615198` half offset runs along the chord-perpendicular
//!   `row_right`, while the 0.5|right| width runs along the raw-right unit.
//!   The old chord-tangent jog (.24655) left ~2.15 mm mean / 4.25 mm max.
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

use crate::retail_road::{measured_row_center, row_center, row_right, ZR01_HALF_WIDTH};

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
/// Round 316: step along the raw (un-normalised) VRoad `forward` for the
/// HILLS marking rows (far `+`, near `-`, both using `forward[q]`).
pub const MARK_FORWARD_STEP: f32 = 0.25;
/// Round 316: world +Y lift of the HILLS marking rows (measured 0.02500
/// +/- 0.000016 m over the 82 clean slot-7 rows).
pub const MARK_ROW_LIFT: f32 = 0.025;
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

/// Horizontal unit vector of the raw VRoad `right` field (x,z only).
fn right_unit(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let r = vroad[row % vroad.len()].right;
    let l = (r[0] * r[0] + r[2] * r[2]).sqrt();
    if l <= 1e-12 {
        return [0.0; 3];
    }
    [r[0] / l, 0.0, r[2] / l]
}

/// Build the slot-1 (edge) and slot-7 (centre) lane layers for every road
/// quad `q = 0..vroad.len()` (1087 for HILLS; the loop-closing quad included).
///
/// Round 316 HILLS rows (proper-gstate journal clean vertices, mean 0.036 mm /
/// max 0.081 mm on slot-7): the row offset is a raw-VRoad-forward 3-vector,
/// not a chord scalar:
///   `far  = row_center(q)   + 0.25 * VRoad[q].forward + (0, 0.025, 0)`
///   `near = row_center(q-1) - 0.25 * VRoad[q].forward + (0, 0.025, 0)`
/// Lateral unit: `normalize_xz(VRoad[q+1].right)` far / `VRoad[q].right` near,
/// width `0.5*|right|` of the same node.  The slot-1 half offset `+-4.615198`
/// runs along the chord-perpendicular `row_right`, while the strip width runs
/// along the raw-right unit.  Non-HILLS synthetic roads keep the old chord
/// lerp fallback (`MARK_ROW_BASE` / `MARK_ROW_DELTA` / `MARK_Y_LIFT`).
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
        let (fc, nc, lat_f, lat_n, w_f, w_n) = if hills {
            let fw = vroad[q].forward;
            let fb = crate::retail_road::row_center_for_markings(vroad, q);
            let nb = crate::retail_road::row_center_for_markings(vroad, near);
            (
                [
                    fb[0] + fw[0] * MARK_FORWARD_STEP,
                    fb[1] + fw[1] * MARK_FORWARD_STEP + MARK_ROW_LIFT,
                    fb[2] + fw[2] * MARK_FORWARD_STEP,
                ],
                [
                    nb[0] - fw[0] * MARK_FORWARD_STEP,
                    nb[1] - fw[1] * MARK_FORWARD_STEP + MARK_ROW_LIFT,
                    nb[2] - fw[2] * MARK_FORWARD_STEP,
                ],
                right_unit(vroad, (q + 1) % n),
                right_unit(vroad, q),
                MARK_WIDTH_UNIT * right_len(vroad, (q + 1) % n),
                MARK_WIDTH_UNIT * right_len(vroad, q),
            )
        } else {
            let fc = row_at(vroad, q, MARK_ROW_BASE + MARK_ROW_DELTA);
            let nc = row_at(vroad, near, MARK_ROW_BASE - MARK_ROW_DELTA);
            (
                [fc[0], fc[1] + MARK_Y_LIFT, fc[2]],
                [nc[0], nc[1] + MARK_Y_LIFT, nc[2]],
                row_right(vroad, q),
                row_right(vroad, near),
                MARK_WIDTH_UNIT * right_len(vroad, q),
                MARK_WIDTH_UNIT * right_len(vroad, near),
            )
        };
        // Slot-1 half-width offset direction: horizontal chord perpendicular.
        let hp_f = row_right(vroad, q);
        let hp_n = row_right(vroad, near);
        let half = ZR01_HALF_WIDTH;
        // slot 7: [0, +w] from the centreline.
        center.push_quad(
            fc,
            [fc[0] + lat_f[0] * w_f, fc[1], fc[2] + lat_f[2] * w_f],
            nc,
            [nc[0] + lat_n[0] * w_n, nc[1], nc[2] + lat_n[2] * w_n],
            white,
        );
        // slot 1 left: [-half, -half+w] (u=0 at the outer road edge).
        let fl = [fc[0] - hp_f[0] * half, fc[1], fc[2] - hp_f[2] * half];
        let nl = [nc[0] - hp_n[0] * half, nc[1], nc[2] - hp_n[2] * half];
        edges.push_quad(
            fl,
            [fl[0] + lat_f[0] * w_f, fl[1], fl[2] + lat_f[2] * w_f],
            nl,
            [nl[0] + lat_n[0] * w_n, nl[1], nl[2] + lat_n[2] * w_n],
            white,
        );
        // slot 1 right: [+half, +half+w].
        let fr = [fc[0] + hp_f[0] * half, fc[1], fc[2] + hp_f[2] * half];
        let nr = [nc[0] + hp_n[0] * half, nc[1], nc[2] + hp_n[2] * half];
        edges.push_quad(
            fr,
            [fr[0] + lat_f[0] * w_f, fr[1], fr[2] + lat_f[2] * w_f],
            nr,
            [nr[0] + lat_n[0] * w_n, nr[1], nr[2] + lat_n[2] * w_n],
            white,
        );
    }
    (edges, center)
}

/// Round 669: FRD chunk-6 marking layers plus the source index / layer-local
/// vertex base of every emitted quad.
///
/// `edge_sources` and `center_sources` are `(polygon_index, vertex_base)`
/// pairs in emission order.  The engine uses them to register each quad in
/// `static_frd_quads` so the ordinary sub_434690 exact selector (the same
/// block/chunk gate, 1/w<=500, vertex-20 flags and winding test that the
/// static FRD polygons use) decides whether retail would emit it.
#[derive(Clone, Debug, Default)]
pub struct FrdMarkingLayers {
    /// Slot 1: yellow edge strips (FRD texture 2048).
    pub edges: MarkingLayer,
    /// Slot 7: white centre strips (FRD texture 2054).
    pub center: MarkingLayer,
    pub edge_sources: Vec<(usize, u32)>,
    pub center_sources: Vec<(usize, u32)>,
}

/// Round 669: HILLS TR.FRD chunk-6 tex2048/2054 marking polygons -> the
/// slot-1 edge and slot-7 centre layers, using the original FRD vertices.
///
/// Retail's `sub_434690` (0x434690) reads the 13-byte chunk-6 polygon
/// directly and stores the four block vertex pointers in descriptor order
/// `(v22[1], v22[0], v22[3], v22[2])` (decompiled offsets +8/+12/+16/+20);
/// `sub_46AFA0` then draws them with triangles `(d0,d1,d2),(d0,d2,d3)`.
/// The quad is therefore emitted in raw FRD order n0..n3 with index pattern
/// `[n1,n0,n3, n1,n3,n2]`; this is exactly the vertex/triangle order the
/// Round-663 procedural `push_quad` used, but with the FRD f32 positions and
/// `block.shading[vi]` colours.  `texflags` (0 for all 2296 HILLS markings)
/// selects the same `off_5B036C` UV table as the static path
/// (`frd_static_local_uv`: n0=(1,0), n1=(0,0), n2=(0,1), n3=(1,1)).
///
/// The read is the whole point: the old formula (row centre + 0.25*forward
/// + 0.025 lift, ...) matches only part of the data and leaves 35-80 um world
/// error -> rhw/z ULP misses.  HILLS texture 2048 = lin0 (handle 0x1002 =
/// state1 4098), 2054 = lin6 (0x1008 = 4104).
pub fn build_frd_lines(polys: &[nfs4_assets::track::FrdMarkingPolygon]) -> FrdMarkingLayers {
    let mut out = FrdMarkingLayers::default();
    for (i, p) in polys.iter().enumerate() {
        let is_edge = match p.texture {
            2048 => true,
            2054 => false,
            _ => continue,
        };
        // Only proper, four-distinct-corner quads: the static selector's
        // winding test and the index pattern below assume the full quad.
        if p.v.iter().enumerate().any(|(k, v)| p.v[..k].contains(v)) {
            continue;
        }
        let layer = if is_edge {
            &mut out.edges
        } else {
            &mut out.center
        };
        let base = layer.vertices.len() as u32;
        for n in 0..4usize {
            layer.vertices.push(MarkingVertex {
                position: p.vertices[n],
                uv: nfs4_assets::track::frd_static_local_uv(p.texflags, n).unwrap_or([0.0, 0.0]),
                color: p.shading[n],
            });
        }
        // Retail descriptor order (n1,n0,n3,n2): (d0,d1,d2),(d0,d2,d3).
        layer
            .indices
            .extend_from_slice(&[base + 1, base, base + 3, base + 1, base + 3, base + 2]);
        if is_edge {
            out.edge_sources.push((i, base));
        } else {
            out.center_sources.push((i, base));
        }
    }
    out
}

/// v coordinate of the right-half shadow strip at row `node-2 .. node+1`
/// (journal draws 6280..6282) and of the left-half strip (5636..5638).
const SHADOW_RIGHT_V: [f32; 4] = [-0.927, 0.01556, 0.9593, 1.90334];
const SHADOW_LEFT_V: [f32; 4] = [-0.96727, 0.00447, 0.97622, 1.94746];
/// Tiled u range of the slot-11 strips across one half-road.
const SHADOW_RIGHT_U: [f32; 2] = [-0.6905, 1.5074];
const SHADOW_LEFT_U: [f32; 2] = [-0.4607, 1.6355];

/// Round 670/672: HILLS tick451 slot-11 strip UV tile lengths are derived
/// from the racer's own FCE shadow box (+0x4c half width, +0x54 half length):
/// `tile_u = 2*shadow_half_width*|right_xz| + 0.2`,
/// `tile_v = 2*shadow_half_length*|forward_xz| + 0.2`.
///
/// The round670 constants were fitted per strip index on the R505 run and
/// happen to match R505's racer model order (racer1 = BMW5, racer2 = FF50):
/// `[1.999_799, 2.099_847_3]` / `[4.947_674_5, 4.855_919_8]` are the BMW5
/// and FF50 values.  The run8 tick451 racers are ordered differently
/// (racer1 = FM50, racer2 = BMW5), so the tile has to be derived from the
/// racer's own shadow box and basis: run8's FM50 tile is
/// (2.201_658, 4.717_362) and BMW5's is (1.999_855, 4.947_761), each
/// matching the run8 v4 strip UVs to <= 2.1e-7.  The formula reproduces the
/// round670 R505 fits to <= 4.1e-7.
pub fn shadow_strip_tile_u(half_width: f32, right: [f32; 3]) -> f32 {
    let nx = (right[0] * right[0] + right[2] * right[2]).sqrt();
    2.0 * half_width * nx + 0.2
}

/// V-axis tile length of a HILLS half-road shadow strip; see
/// [`shadow_strip_tile_u`].
pub fn shadow_strip_tile_v(half_length: f32, forward: [f32; 3]) -> f32 {
    let fx = (forward[0] * forward[0] + forward[2] * forward[2]).sqrt();
    2.0 * half_length * fx + 0.2
}

/// Racer-anchored UV of a HILLS half-road shadow strip vertex.
/// `right` is the racer basis right vector (its xz components define the u
/// axis); the v axis is that unit vector rotated 90 degrees in xz.
pub fn shadow_strip_uv(
    p: [f32; 3],
    origin: [f32; 3],
    right: [f32; 3],
    tile_u: f32,
    tile_v: f32,
) -> [f32; 2] {
    let dx = p[0] - origin[0];
    let dz = p[2] - origin[2];
    let rx = right[0];
    let rz = right[2];
    let len = (rx * rx + rz * rz).sqrt();
    if len <= 1e-12 || tile_u == 0.0 || tile_v == 0.0 {
        return [0.5, 0.5];
    }
    let ux = rx / len;
    let uz = rz / len;
    [
        0.5 + (dx * ux + dz * uz) / tile_u,
        0.5 + (-dx * uz + dz * ux) / tile_v,
    ]
}

/// Round 709: `sub_547030` cross product. The x87 code forms each component
/// as `a[1]*b[2] - a[2]*b[1]` and stores f32 once.
fn shadow_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        ((f64::from(a[1]) * f64::from(b[2])) - (f64::from(a[2]) * f64::from(b[1]))) as f32,
        ((f64::from(a[2]) * f64::from(b[0])) - (f64::from(a[0]) * f64::from(b[2]))) as f32,
        ((f64::from(a[0]) * f64::from(b[1])) - (f64::from(a[1]) * f64::from(b[0]))) as f32,
    ]
}

/// Round 709: `sub_4E9C80` normalization as executed by x87: the squared
/// length is formed in the order `(y^2 + x^2) + z^2`, stored f32, then
/// `fsqrt`, `1/len` and the per-coordinate products each round to f32 at
/// their `fstp` (the inverse is stored f32 before the products).
fn shadow_normalize(v: [f32; 3]) -> [f32; 3] {
    let sum = ((f64::from(v[1]) * f64::from(v[1]))
        + (f64::from(v[0]) * f64::from(v[0]))
        + (f64::from(v[2]) * f64::from(v[2]))) as f32;
    let len = f64::from(sum).sqrt() as f32;
    if len == 0.0 {
        return v;
    }
    let inv = (1.0 / f64::from(len)) as f32;
    [
        (f64::from(v[0]) * f64::from(inv)) as f32,
        (f64::from(v[1]) * f64::from(inv)) as f32,
        (f64::from(v[2]) * f64::from(inv)) as f32,
    ]
}

/// Round 709: `sub_5470C0`-style dot in x87 (three products, one f32 store).
fn shadow_dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let lo = f64::from(a[0]) * f64::from(b[0]) + f64::from(a[1]) * f64::from(b[1]);
    (lo + f64::from(a[2]) * f64::from(b[2])) as f32
}

/// Round 709: the `sub_509AB0` orthonormal frame used by the slot-11 strip
/// (`(right, up, forward)` are the racer basis rows R/U/F; the original
/// copies them into a 3x3, forces row 1 to `(0,1,0)` and then completes an
/// orthonormal frame from the xz plane).  Returns the rows used for U and V.
pub fn shadow_strip_frame(
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> ([f32; 3], [f32; 3]) {
    let row1 = [0.0f32, 1.0, 0.0];
    if up[1] >= 0.5 {
        // sub_509AB0 0x509b8e branch: row2=cross(R,row1), row0=cross(row1,row2)
        let row2 = shadow_normalize(shadow_cross(right, row1));
        let row0 = shadow_normalize(shadow_cross(row1, row2));
        (row0, row2)
    } else if right[1] <= 0.5 {
        // 0x509b47 branch: row0=cross(F,row1), row2=cross(row0,row1)
        let row0 = shadow_normalize(shadow_cross(forward, row1));
        let row2 = shadow_normalize(shadow_cross(row0, row1));
        (row0, row2)
    } else {
        // 0x509b0a branch: row0=cross(row1,F), row2=cross(row0,row1)
        let row0 = shadow_normalize(shadow_cross(row1, forward));
        let row2 = shadow_normalize(shadow_cross(row0, row1));
        (row0, row2)
    }
}

/// Round 709: the `sub_509BE0` tile length:
/// `max(|row·v1|, |row·v2|) * shadow_box_size + 0.1` (f32 stores at each
/// x87 step).  Note the 0.1 is the f32 constant at 0x59e227; the final UV is
/// `(row·d / tile + 1) * 0.5`, not `0.5 + row·d / (2*tile)` — those differ by
/// 1–4 ULP.
fn shadow_strip_tile(row: [f32; 3], v1: [f32; 3], v2: [f32; 3], size: f32) -> f32 {
    let s1 = (f64::from(shadow_dot3(row, v1).abs()) * f64::from(size)) as f32;
    let s2 = (f64::from(shadow_dot3(row, v2).abs()) * f64::from(size)) as f32;
    let m = if s1 > s2 { s1 } else { s2 };
    (f64::from(m) + f64::from(0.1f32)) as f32
}

/// Round 709: retail slot-11 half-road strip UV (`sub_509BE0` else branch ->
/// `sub_509AB0` frame -> `sub_5092F0`: scale rows by `1/tile`, transpose, dot
/// with `p - racer_pos`, then `(value + 1) * 0.5`).
///
/// The earlier fitted expression `0.5 + dot/tile` (with `tile = 2*box*...`
/// and `+0.2`) was algebraically equivalent but its f32 rounding order was
/// not retail's; it left all 36 tick451 strip vertices 1–2 ULP off the
/// oracle.  This reproduces the `sub_5092F0` x87 order bit-for-bit:
/// 24/24 unique strip UVs exact (36/36 with repeated indices).
pub fn shadow_strip_uv_retail(
    p: [f32; 3],
    origin: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    half_width: f32,
    half_length: f32,
) -> [f32; 2] {
    let (row0, row2) = shadow_strip_frame(right, up, forward);
    let tile_u = shadow_strip_tile(row0, right, up, half_width);
    let tile_v = shadow_strip_tile(row2, forward, up, half_length);
    if tile_u == 0.0 || tile_v == 0.0 {
        return [0.5, 0.5];
    }
    let dx = p[0] - origin[0];
    let dy = p[1] - origin[1];
    let dz = p[2] - origin[2];
    let inv_u = 1.0 / f64::from(tile_u);
    let inv_v = 1.0 / f64::from(tile_v);
    let u_row = [
        (f64::from(row0[0]) * inv_u) as f32,
        (f64::from(row0[1]) * inv_u) as f32,
        (f64::from(row0[2]) * inv_u) as f32,
    ];
    let v_row = [
        (f64::from(row2[0]) * inv_v) as f32,
        (f64::from(row2[1]) * inv_v) as f32,
        (f64::from(row2[2]) * inv_v) as f32,
    ];
    let du = (((f64::from(u_row[0]) * f64::from(dx)) + (f64::from(u_row[1]) * f64::from(dy)))
        + (f64::from(u_row[2]) * f64::from(dz))) as f32;
    let dv = (((f64::from(v_row[0]) * f64::from(dx)) + (f64::from(v_row[1]) * f64::from(dy)))
        + (f64::from(v_row[2]) * f64::from(dz))) as f32;
    [
        ((f64::from(du) + 1.0) * 0.5) as f32,
        ((f64::from(dv) + 1.0) * 0.5) as f32,
    ]
}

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
/// shows exactly those two; the remaining opponents' shadows are the car
/// shadow quads of [`build_shadow_car_quads`].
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
    for k in 0..racer_nodes.len().min(2) {
        let node = racer_nodes[k] % n;
        let lift = if crate::retail_road::is_hills_pairfinal_vroad(vroad)
            || measured_row_center(vroad, node).is_some()
        {
            SHADOW_Y_LIFT_MEASURED_ROWS
        } else {
            SHADOW_Y_LIFT
        };
        let _lane = racer_lanes.get(k).copied().unwrap_or(0.0);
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

/// One racer frame for a slot-11 "single quad" car shadow.
#[derive(Clone, Copy, Debug)]
pub struct ShadowCarQuad {
    /// Racer origin (`racer+8`, the captured `tick451_racers[].pos`).
    pub centre: [f32; 3],
    /// Racer basis rows `racer+0x34` / `+0x40` / `+0x4c`.
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
    /// FCE header +0x4c / +0x50 / +0x54.
    pub half_width: f32,
    pub height: f32,
    pub half_length: f32,
    /// Round 671: racer `+0xA4` 3x3 basis (row-major) read by `sub_4E9A50`.
    /// The tick451 capture is bit-identical to the `right`/`up`/`forward` rows
    /// above, but the retail routine takes its own pointer.
    pub ground_matrix: [f32; 9],
    /// Round 671: racer `+0xC8` origin P read by `sub_4E9A50`.
    pub ground_origin: [f32; 3],
}

/// Round 663: local y of the slot-11 car shadow relative to the racer origin.
/// Round 671: this is a **world** +Y add after `sub_5099C0` (not a local y).
pub const SHADOW_CAR_Y_LIFT: f32 = 0.075;

/// `sub_54BB90` / `sub_4E9A50` x87 multiply: the original computes the three
/// products of one output component in x87 80-bit registers in the order
/// `((m[i][0]*v.x + m[i][1]*v.y) + m[i][2]*v.z)` and stores the result once
/// as f32.  Products of f32 inputs are exact in f64 and this association
/// reproduces the x87 f32 store for the tick451 shadow vertices.
fn shadow_mat_vec(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = ((f64::from(m[i * 3]) * f64::from(v[0])
            + f64::from(m[i * 3 + 1]) * f64::from(v[1]))
            + f64::from(m[i * 3 + 2]) * f64::from(v[2])) as f32;
    }
    out
}

/// The same x87 pattern as [`shadow_mat_vec`], used for the column products
/// of `sub_54BB90` (`M^T * local`) and the second `sub_4E9A50` multiply.
fn shadow_mat_t_vec(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for j in 0..3 {
        out[j] = ((f64::from(v[0]) * f64::from(m[j]) + f64::from(v[1]) * f64::from(m[3 + j]))
            + f64::from(v[2]) * f64::from(m[6 + j])) as f32;
    }
    out
}

/// Build the five slot-11 single-quad car shadows (opponents 3..=7, i.e. all
/// but the two nearest whose half-road strips are [`build_shadow_strips`]).
///
/// Round 671 (replaces the Round 663 rectangle): these are the four corners of
/// `sub_5099C0`'s FCE shadow box.  The local corners are
///   `(-w,-h,+L), (+w,-h,+L), (+w,-h,-L), (-w,-h,-L)` (UV `(0,0),(1,0),(1,1),(0,1)`).
/// `sub_54BB90` rotates them by the racer basis and adds `racer+8`; then
/// `sub_4E9A50` rewrites **y only** as
///   `d = corner - P; out = M1^T * Z_up * (M1 * d); y = out.y + P.y`
/// (`Z_up` zeroes the middle component of `M1*d`, exactly `var_24 = 0` in the
/// original), and `sub_509BE0` adds `+0.075` to **world** Y.  All intermediates
/// are f32 stores, as in the original x87 sequence.
///
/// The three FCE header floats are the per-model shadow box: LDIA
/// 1.0/0.6291/2.235, P911 0.95/0.65/2.2859, FM50 1.0009/0.635/2.2741.
/// Vertex order and UVs match the v4 draw; colour 0x6fffffff.
pub fn build_shadow_car_quads(cars: &[ShadowCarQuad]) -> MarkingLayer {
    let mut layer = MarkingLayer::default();
    for car in cars {
        let w = car.half_width;
        let l = car.half_length;
        let basis = [
            car.right[0],
            car.right[1],
            car.right[2],
            car.up[0],
            car.up[1],
            car.up[2],
            car.forward[0],
            car.forward[1],
            car.forward[2],
        ];
        let corners = [
            (-w, l, [0.0f32, 0.0f32]),
            (w, l, [1.0, 0.0]),
            (w, -l, [1.0, 1.0]),
            (-w, -l, [0.0, 1.0]),
        ];
        let base = layer.vertices.len() as u32;
        for (x, z, uv) in corners {
            // sub_54BB90: local -> world (f32 local corners, f32 adds).
            let local = [x, -car.height, z];
            let rot = shadow_mat_t_vec(&basis, local);
            let mut world = [0.0f32; 3];
            for k in 0..3 {
                world[k] = rot[k] + car.centre[k];
            }
            // sub_4E9A50: d = corner - P, tmp = M1*d (middle component zeroed,
            // `mov [ebp+var_24], edx`), out = M1^T*tmp; only y is taken.
            let mut d = [0.0f32; 3];
            for k in 0..3 {
                d[k] = world[k] - car.ground_origin[k];
            }
            let tmp = shadow_mat_vec(&car.ground_matrix, d);
            let tmp = [tmp[0], 0.0, tmp[2]];
            let out = shadow_mat_t_vec(&car.ground_matrix, tmp);
            // sub_509BE0: world Y + flt_5BEE58 (0x3d99999a).
            world[1] = (out[1] + car.ground_origin[1]) + SHADOW_CAR_Y_LIFT;
            layer.vertices.push(MarkingVertex {
                position: world,
                uv,
                color: SHADOW_COLOR,
            });
        }
        layer
            .indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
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

/// Round 318: recover the retail vertex colour of lane-line vertices.
///
/// Journal clean vertices of slot1 (MARK1) and slot7 (MARK7) equal the
/// `block.shading[vi]` colour of the FRD vertex at the same world position:
/// slot1 646/646 and slot7 324/324 engine-screen-matched vertices, distance
/// <= 1.5 mm.  The nearest FRD vertices are the lane polygons' own vertices
/// (FRD `texture & 0x800` bit, chunk 6, raw index 2048): the retail
/// "procedural" marking quads are those lane polygons, whose colours the
/// engine's VRoad re-synthesis must copy instead of writing white.
/// Slot11 uses its separate 0x6fffffff colour and must not be passed here.
pub fn apply_frd_shading(layer: &mut MarkingLayer, shading: &[([f32; 3], u32)]) -> usize {
    if shading.is_empty() {
        return 0;
    }
    let lookup = crate::retail_road::FrdShadingLookup::new(shading);
    let mut n = 0;
    for v in &mut layer.vertices {
        if let Some(c) = lookup.lookup(v.position) {
            v.color = c;
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round 709: tick451 racer 1 (BMW5, node 1068) slot-11 strip vertices.
    /// R/U/F and the shadow box come from tick451_racers[1].raw_ad4; the
    /// expected U/V bit patterns are the retail RDC VB106 oracle values.
    /// The old `0.5 + dot/tile` expression with `tile=2*box+0.2` produced
    /// 0xbf4005b9 / 0x3cc6babc for vertex 0 (1–2 ULP off); this reproduces
    /// the sub_5092F0 scaled-row dot + (x+1)*0.5 order exactly.
    #[test]
    fn hills_shadow_strip_uv_retail_matches_tick451_oracle_bits() {
        let right = [
            -0.5897693037986755f32,
            -4.2244791984558105e-06,
            -0.807433545589447,
        ];
        let up = [0.093414306640625f32, 0.99322509765625, -0.0682373046875];
        let forward = [0.80206298828125f32, -0.11566162109375, -0.585845947265625];
        let origin = [-72.70643615722656f32, 6.6925435066223145, 52.90006637573242];
        let hw = 0.8999999761581421f32;
        let hl = 2.390000104904175f32;
        let pts = [
            [-73.13265228271484f32, 6.33024263381958, 56.30717468261719],
            [-75.85250091552734, 6.33024263381958, 52.57856750488281],
            [-79.54814147949219f32, 6.8783745765686035, 55.27067565917969],
        ];
        let want = [
            [0xbf4005bau32, 0x3cc6bac0],
            [0x3fc76430, 0x3ccb9100],
            [0x3fc7c47f, 0xbf66363c],
        ];
        for i in 0..3 {
            let uv = shadow_strip_uv_retail(pts[i], origin, right, up, forward, hw, hl);
            assert_eq!(uv[0].to_bits(), want[i][0], "u[{i}]");
            assert_eq!(uv[1].to_bits(), want[i][1], "v[{i}]");
        }
    }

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

    fn frd_quad(
        texture: u16,
        pts: [[f32; 3]; 4],
        shading: [u32; 4],
    ) -> nfs4_assets::track::FrdMarkingPolygon {
        nfs4_assets::track::FrdMarkingPolygon {
            block: 0,
            polygon: 0,
            texture,
            texflags: 0,
            animflags: 0,
            v: [10, 11, 12, 13],
            vertices: pts,
            shading,
        }
    }

    #[test]
    fn frd_chunk6_markings_use_raw_vertices_descriptor_order_and_table_uvs() {
        let pts = [
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
            [10.0, 11.0, 12.0],
        ];
        let sh = [0xff00_0001, 0xff00_0002, 0xff00_0003, 0xff00_0004];
        let l = build_frd_lines(&[
            frd_quad(2054, pts, sh),
            frd_quad(2048, pts, sh),
            frd_quad(2053, pts, sh),
        ]);
        // 2054 -> centre layer, 2048 -> edge layer, 2053 ignored.
        assert_eq!(l.center.vertices.len(), 4);
        assert_eq!(l.edges.vertices.len(), 4);
        let pos: Vec<[f32; 3]> = l.center.vertices.iter().map(|v| v.position).collect();
        assert_eq!(pos, pts.to_vec());
        // Raw FRD order n0..n3 uses the off_5B036C table 0x00 directly.
        assert_eq!(l.center.vertices[0].uv, [1.0, 0.0]);
        assert_eq!(l.center.vertices[1].uv, [0.0, 0.0]);
        assert_eq!(l.center.vertices[2].uv, [0.0, 1.0]);
        assert_eq!(l.center.vertices[3].uv, [1.0, 1.0]);
        assert_eq!(l.center.vertices[2].color, sh[2]);
        // Descriptor order (n1,n0,n3,n2): triangles (1,0,3),(1,3,2).
        assert_eq!(l.center.indices, vec![1, 0, 3, 1, 3, 2]);
        assert_eq!(l.center_sources, vec![(0, 0)]);
        assert_eq!(l.edge_sources, vec![(1, 0)]);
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
    fn car_shadow_quads_are_fce_box_rectangles_in_the_racer_basis() {
        // Round 663: the five far-opponent slot11 draws are per-model
        // rectangles centred on the racer origin, not road-row quads.
        let cars = [ShadowCarQuad {
            centre: [10.0, 2.0, -3.0],
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            forward: [0.0, 0.0, 1.0],
            half_width: 1.0,
            height: 0.62,
            half_length: 2.24,
            ground_matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            ground_origin: [10.0, 2.0 - 0.62, -3.0],
        }];
        let s = build_shadow_car_quads(&cars);
        assert_eq!(s.vertices.len(), 4);
        assert_eq!(&s.indices[..6], &[0, 1, 2, 0, 2, 3]);
        let y = -0.62 + SHADOW_CAR_Y_LIFT;
        // (-w,+L),(+w,+L),(+w,-L),(-w,-L) with UV (0,0),(1,0),(1,1),(0,1).
        let expect = [
            ([9.0, 2.0 + y, -0.76], [0.0, 0.0]),
            ([11.0, 2.0 + y, -0.76], [1.0, 0.0]),
            ([11.0, 2.0 + y, -5.24], [1.0, 1.0]),
            ([9.0, 2.0 + y, -5.24], [0.0, 1.0]),
        ];
        for (v, (p, uv)) in s.vertices.iter().zip(expect) {
            for k in 0..3 {
                assert!(
                    (v.position[k] - p[k]).abs() < 1e-5,
                    "{:?} vs {:?}",
                    v.position,
                    p
                );
            }
            assert_eq!(v.uv, uv);
            assert_eq!(v.color, SHADOW_COLOR);
        }
    }

    #[test]
    fn hills_shadow_strip_uv_is_racer_anchored_planar() {
        // Round 670: u/v are 0.5 at the racer origin; u runs along the racer
        // basis right xz projection, v along its 90-degree rotation.
        let origin = [10.0f32, 2.0, 30.0];
        let right = [0.0f32, 0.0, -1.0];
        let uv = shadow_strip_uv(origin, origin, right, 2.0, 4.0);
        assert_eq!(uv, [0.5, 0.5]);
        let along_u = [origin[0], origin[1], origin[2] - 1.0];
        let uv = shadow_strip_uv(along_u, origin, right, 2.0, 4.0);
        assert!((uv[0] - 1.0).abs() < 1e-7);
        assert!((uv[1] - 0.5).abs() < 1e-7);
        let along_v = [origin[0] + 1.0, origin[1], origin[2]];
        let uv = shadow_strip_uv(along_v, origin, right, 2.0, 4.0);
        assert!((uv[0] - 0.5).abs() < 1e-7);
        assert!((uv[1] - 0.75).abs() < 1e-7);
    }

    #[test]
    fn shadow_strip_tile_comes_from_the_fce_shadow_box_and_basis() {
        // Round 672: tile_u = 2*shadow_half_width*|right_xz| + 0.2,
        // tile_v = 2*shadow_half_length*|forward_xz| + 0.2.
        // raw_ad4 +0x34 (right) / +0x4c (forward) of the run8 tick451 racers.
        let bmw_right = [-0.589_806_3f32, 1.182_034_6e-05, -0.807_445_3];
        let bmw_forward = [0.802_063f32, -0.115_600_59, -0.585_876_46];
        let fm_right = [-0.589_769_3f32, -4.224_479e-06, -0.807_433_55];
        let fm_forward = [0.802_063f32, -0.115_661_62, -0.585_845_95];
        // FCE header +0x4c/+0x54 of BMW5, FM50 and FF50.
        let bmw = (0.899_999_98f32, 2.390_000_1f32);
        let fm = (1.000_940_8f32, 2.274_059_8f32);
        let ff = (0.949_999_93f32, 2.343_767_9f32);

        // run8 racer1 (FM50, node 1068) / racer2 (BMW5, node 1071): the
        // effective v4 oracle tiles (fitted from the 8 strip vertices each).
        let fm_u = shadow_strip_tile_u(fm.0, fm_right);
        let fm_v = shadow_strip_tile_v(fm.1, fm_forward);
        assert!((fm_u - 2.201_657_4).abs() < 1e-6, "{fm_u}");
        assert!((fm_v - 4.717_362_3).abs() < 1e-6, "{fm_v}");
        let bmw_u = shadow_strip_tile_u(bmw.0, bmw_right);
        let bmw_v = shadow_strip_tile_v(bmw.1, bmw_forward);
        assert!((bmw_u - 1.999_855).abs() < 1e-6, "{bmw_u}");
        assert!((bmw_v - 4.947_759_8).abs() < 1e-6, "{bmw_v}");

        // R505 racer1 = BMW5, racer2 = FF50: the round670 fitted constants
        // are these two models' values (per-index fit, not per-model).
        let r505_bmw_u = shadow_strip_tile_u(bmw.0, fm_right);
        let r505_bmw_v = shadow_strip_tile_v(bmw.1, fm_forward);
        assert!((r505_bmw_u - 1.999_799).abs() < 1e-6, "{r505_bmw_u}");
        assert!((r505_bmw_v - 4.947_674_5).abs() < 1e-6, "{r505_bmw_v}");
        let r505_ff_u = shadow_strip_tile_u(ff.0, bmw_right);
        let r505_ff_v = shadow_strip_tile_v(ff.1, bmw_forward);
        assert!((r505_ff_u - 2.099_847_3).abs() < 1e-6, "{r505_ff_u}");
        assert!((r505_ff_v - 4.855_919_8).abs() < 1e-6, "{r505_ff_v}");

        // The per-index R505 constant is wrong for run8's racer1 by ~0.2.
        assert!((fm_u - 1.999_799).abs() > 0.1);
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

    #[test]
    fn marking_frd_shading_replaces_white_with_nearest_shading() {
        let shading = [([0.0f32, 1.0, 0.0], 0xff8d95d9u32)];
        let mut layer = MarkingLayer::default();
        layer.vertices.push(MarkingVertex {
            position: [0.0001, 1.0, 0.0],
            uv: [0.0; 2],
            color: 0xffffffff,
        });
        layer.vertices.push(MarkingVertex {
            position: [3.0, 3.0, 3.0],
            uv: [0.0; 2],
            color: 0xffffffff,
        });
        assert_eq!(apply_frd_shading(&mut layer, &shading), 1);
        assert_eq!(layer.vertices[0].color, 0xff8d95d9);
        assert_eq!(layer.vertices[1].color, 0xffffffff);
    }

    /// Round 671: the full sub_5099C0 -> sub_54BB90 -> sub_4E9A50 -> world
    /// +0.075 chain on tick451 racer[3] (LDIA, draw 451, image 4120).  The
    /// inputs are raw_ad4 +0xA4 (M1) / +0xC8 (P) and the pinned output bits
    /// are the ones that make all four v4 z and rhw values exact once the
    /// shadow view's staged f32 multiply+translation is used.
    #[test]
    fn tick451_ldia_shadow_box_uses_sub_4e9a50_ground_rewrite() {
        let f = |u: u32| f32::from_bits(u);
        let car = ShadowCarQuad {
            centre: [f(0xc249f54a), f(0x4060734e), f(0x4212bf9b)],
            right: [f(0xbf166e44), f(0xb8d36600), f(0xbf4f1d1f)],
            up: [f(0x3d994000), f(0x3f7ee400), f(0xbd5f2000)],
            forward: [f(0x3f4e3c00), f(0xbdbd9000), f(0xbf15ca00)],
            half_width: f(0x3f7fffff),
            height: f(0x3f210c51),
            half_length: f(0x400f0a3d),
            ground_matrix: [
                f(0xbf166e44),
                f(0xb8d36600),
                f(0xbf4f1d1f),
                f(0x3d994000),
                f(0x3f7ee400),
                f(0xbd5f2000),
                f(0x3f4e3c00),
                f(0xbdbd9000),
                f(0xbf15ca00),
            ],
            ground_origin: [f(0xc247a894), f(0x402aa9cb), f(0x42069cd9)],
        };
        let s = build_shadow_car_quads(&[car]);
        let expect = [
            [0xc2409809u32, 0x402ff70f, 0x4210e40a],
            [0xc2454b7b, 0x402ff3c1, 0x420a6b21],
            [0xc253b2f4, 0x404a6dfa, 0x4214e15b],
            [0xc24eff81, 0x404a7147, 0x421b5a44],
        ];
        for (i, (v, e)) in s.vertices.iter().zip(expect).enumerate() {
            assert_eq!(
                [
                    v.position[0].to_bits(),
                    v.position[1].to_bits(),
                    v.position[2].to_bits()
                ],
                e,
                "corner {i}: {:?}",
                v.position
            );
        }
        assert_eq!(s.indices, vec![0, 1, 2, 0, 2, 3]);
    }
}
