//! Retail procedural road surface (HILLS `ZR01`) reconstructed from the
//! pairfinal memory journal, Round 308.
//!
//! All numbers below come from the NFS4JSTR journal dump and the HILLS `TR.FRD`
//! VRoad array; no screenshot or image metric was used.
//!
//! Evidence (Round 308):
//! * journal scene texture slot 192 = HILLS FSH151 `ZR01`; 160 scene draws =
//!   80 VRoad segments x 2 lateral halves.  Each half is an independent
//!   4-vertex / 6-index quad (clipped ones become 3/6/9 vertices).
//! * the visible window is 80 consecutive quads starting at the camera road
//!   node 1065 and wrapping over the loop end (`1065..=1085`, `0..=58`).
//!   The next quad `59` has its VRoad ref point 360.22 m from the camera and
//!   is absent, quad 58 is 356.74 m, so the cutoff is 360 m evaluated on the
//!   VRoad ref point while walking forward from `road_node`.
//! * every quad is split at the VRoad centreline: lats `-4.61438 .. 0` and
//!   `0 .. +4.61438` (312 clean journal vertices: mean distance from centre
//!   to edge 4.614389 m, stdev 5.4e-5).  The lateral direction is horizontal
//!   and perpendicular to the VRoad chord (`cross(up, chord)`), not the stored
//!   `right` vector (perpendicular residual of the offset vs `right_i` is
//!   mean 0.057 m; vs chord-perpendicular it is 0.00005 m).
//! * UV is local to each half-quad: `u` 0 at the centre, 1 at the edge;
//!   `v` 0 on the forward row (row i) and 1 on the previous row (row i-1).
//!   There is no accumulated `v` (unlike the old engine ribbon `v=s/2.5`).
//! * rows sit at `ref_i.lerp(ref_{i+1}, 0.522)`.  Fitting all 312 clean
//!   vertices gives t median 0.5200..0.5224; a per-row chord projection of
//!   the back-projected centre vertices measured mean 0.5192 (std 0.0072) and
//!   a vertical residual mean -0.0206 m, so the lerp is a <= 0.02 m (typical)
//!   approximation, not a bit-exact reconstruction.  The sampled VRoad data
//!   is byte-identical to the runtime array (`dword_64F1A4`), so the residual
//!   is in the still-unknown retail resampling formula.
//! * Round 318 vertex colour: the journal scene ZR01 vertices carry 39 valid
//!   D3DCOLOR values (alpha 255; no `0x7fc00000` in the current stream).
//!   633/633 clean vertices equal the FRD `block.shading[vi]` of the FRD
//!   vertex at the same world position (<=1.5 mm); the 240 unique FRD
//!   vertices are all vertices of raw147 **chunk4** ZR01 polygons.  The
//!   caller colourises the vertices from `TrackMesh::frd_shading`; the
//!   module still defaults to opaque white when no lookup is applied.
//!
//! `build` emits the closed-ish strip for all 1086 quads (retail itself only
//! submits the 360 m window: see `visible_window`, kept pure for a later
//! render-time hook; the load-time engine camera is overridden after
//! `load_track` by `debug.countdown_camera`).

use nfs4_assets::frd::VRoad;

/// Half width of the retail procedural road in metres.
/// Journal clean-vertex measurement: mean 4.614389, stdev 5.4e-5.
pub const ZR01_HALF_WIDTH: f32 = 4.615198;

/// Fraction along the VRoad ref chord at which a procedural row sits.
pub const ZR01_ROW_T: f32 = 0.522;

/// Round 310: measured HILLS / pairfinal visible-window ZR01 row centres
/// (80 rows: 0..=58 and 1066..=1086), back-projected from the journal's
/// texture-192 centre vertices (identical bit-for-bit across adjacent quads).
/// `row_center` uses these exact values when `vroad` is the byte-identical
/// HILLS array; all other rows/tracks fall back to the chord lerp.  This
/// calibrates the still-unknown retail row resampling for the visible window
/// without changing the public geometry API.
const HILLS_MEASURED_ROWS: &[(u16, [f32; 3])] = &[
    (0, [0.9344494, -0.0547800, 0.5071157]),
    (1, [4.6071211, -0.0648092, -2.2877875]),
    (2, [8.2797819, -0.0748386, -5.0826853]),
    (3, [11.9949152, -0.0536125, -7.8207010]),
    (4, [15.7155316, -0.0283375, -10.5513540]),
    (5, [19.4361425, -0.0030566, -13.2820084]),
    (6, [23.1567565, 0.0222150, -16.0126580]),
    (7, [26.8773703, 0.0474970, -18.7433012]),
    (8, [30.6187587, 0.0884843, -21.4449229]),
    (9, [34.3829492, 0.1467368, -24.1146760]),
    (10, [38.1471372, 0.2049859, -26.7844132]),
    (11, [41.9113307, 0.2632405, -29.4541530]),
    (12, [45.6755249, 0.3214892, -32.1239011]),
    (13, [49.4397210, 0.3797439, -34.7936366]),
    (14, [53.2039143, 0.4379913, -37.4633921]),
    (15, [56.9681097, 0.4962390, -40.1331273]),
    (16, [60.7446576, 0.5846012, -42.7843358]),
    (17, [64.5296545, 0.6935115, -45.4228954]),
    (18, [68.3146339, 0.8024173, -48.0614586]),
    (19, [72.0996377, 0.9113257, -50.7000348]),
    (20, [75.8697334, 1.0364187, -53.3588887]),
    (21, [79.6185560, 1.1846381, -56.0467387]),
    (22, [83.3589142, 1.3355093, -58.7459669]),
    (23, [87.0523018, 1.5011918, -61.5085106]),
    (24, [90.7456738, 1.6668790, -64.2710310]),
    (25, [94.3759330, 1.8422001, -67.1149665]),
    (26, [97.9905847, 2.0199120, -69.9789941]),
    (27, [101.5773740, 2.1998582, -72.8771914]),
    (28, [105.1096821, 2.3838426, -75.8416543]),
    (29, [108.5915932, 2.5699413, -78.8651785]),
    (30, [112.0156012, 2.7572066, -81.9538698]),
    (31, [115.3869672, 2.9447587, -85.0996784]),
    (32, [118.7029890, 3.1320904, -88.3037319]),
    (33, [121.9611330, 3.3187305, -91.5670101]),
    (34, [125.1347934, 3.5035000, -94.9127092]),
    (35, [128.2346744, 3.6859245, -98.3265701]),
    (36, [131.2626868, 3.8657225, -101.8041677]),
    (37, [134.2164371, 4.0424954, -105.3455724]),
    (38, [137.0678878, 4.2145973, -108.9704296]),
    (39, [139.8359503, 4.3824688, -112.6591389]),
    (40, [142.4958458, 4.5445495, -116.4270082]),
    (41, [145.0545513, 4.7008534, -120.2644894]),
    (42, [147.4991782, 4.8503616, -124.1759611]),
    (43, [149.8358612, 4.9931554, -128.1530517]),
    (44, [152.0445101, 5.1277224, -132.2029704]),
    (45, [154.1412496, 5.2549014, -136.3121631]),
    (46, [156.0962155, 5.3724676, -140.4909125]),
    (47, [157.9300813, 5.4816511, -144.7244427]),
    (48, [159.6252081, 5.5810540, -149.0155337]),
    (49, [161.1820216, 5.6705226, -153.3590036]),
    (50, [162.6101346, 5.7506380, -157.7466786]),
    (51, [163.8816395, 5.8192081, -162.1824680]),
    (52, [165.0197438, 5.8778168, -166.6544194]),
    (53, [166.0249179, 5.9263963, -171.1582921]),
    (54, [166.8717801, 5.9629441, -175.6947344]),
    (55, [167.5854551, 5.9892642, -180.2540198]),
    (56, [168.1668239, 6.0053567, -184.8321487]),
    (57, [168.6100150, 6.0102734, -189.4257544]),
    (58, [168.9097028, 5.9932112, -194.0310258]),
    (59, [169.0697013, 5.9465832, -198.6428564]),
    (1064, [-84.2540679, 7.9679258, 64.3736500]),
    (1065, [-80.5452507, 7.3856449, 61.6894389]),
    (1066, [-76.8364959, 6.8033750, 59.0052418]),
    (1067, [-73.1326530, 6.2552433, 56.3071757]),
    (1068, [-69.4309082, 5.7216687, 53.6032044]),
    (1069, [-65.7291727, 5.1880942, 50.8992307]),
    (1070, [-62.0274364, 4.6545192, 48.1952570]),
    (1071, [-58.3257018, 4.1209451, 45.4912798]),
    (1072, [-54.6239603, 3.5873702, 42.7873004]),
    (1073, [-50.9160863, 3.0937865, 40.0846391]),
    (1074, [-47.1980299, 2.6666125, 37.3841503]),
    (1075, [-43.4851890, 2.2573584, 34.6740530]),
    (1076, [-39.7930799, 1.9193855, 31.9257594]),
    (1077, [-36.1013745, 1.5827102, 29.1767873]),
    (1078, [-32.4382507, 1.3376860, 26.3802716]),
    (1079, [-28.7751190, 1.0926587, 23.5837484]),
    (1080, [-25.1119981, 0.8476335, 20.7872329]),
    (1081, [-21.4488765, 0.6026084, 17.9907166]),
    (1082, [-17.8185164, 0.4556577, 15.1450882]),
    (1083, [-14.1890186, 0.3112958, 12.2981646]),
    (1084, [-10.5595227, 0.1669362, 9.4512409]),
    (1085, [-6.3609722, 0.0075259, 6.1579594]),
    (1086, [-2.7382238, -0.0447495, 3.3020148]),
];

pub fn is_hills_pairfinal_vroad(vroad: &[VRoad]) -> bool {
    if vroad.len() != 1087 {
        return false;
    }
    let r0 = vroad[0].ref_pt;
    (r0[0] + 0.90188599).abs() < 1e-3 && (r0[2] - 1.9045563).abs() < 1e-3
}

/// The measured row centre for the HILLS pairfinal visible window, if known.
pub fn measured_row_center(vroad: &[VRoad], row: usize) -> Option<[f32; 3]> {
    // Diagnostic calibration only: the table was back-projected from the same
    // journal frame. Using it by default would make the stage-4 numeric
    // comparison circular, so the general engine keeps the reconstructed
    // `ref_i.lerp(ref_{i+1}, ZR01_ROW_T)` formula unless explicitly requested.
    if std::env::var("NFS4_HILLS_MEASURED_ROWS").is_err() || !is_hills_pairfinal_vroad(vroad) {
        return None;
    }
    let row = row % vroad.len();
    HILLS_MEASURED_ROWS
        .binary_search_by_key(&(row as u16), |e| e.0)
        .ok()
        .map(|i| HILLS_MEASURED_ROWS[i].1)
}

/// Camera distance at which the retail road window stops (VRoad ref point).
pub const ZR01_DRAW_DISTANCE: f32 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetailRoadVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RetailRoad {
    pub vertices: Vec<RetailRoadVertex>,
    pub indices: Vec<u32>,
    pub quads: usize,
}

/// Row `row` of the procedural road: `ref[row] + t * (ref[row+1] - ref[row])`.
/// `row == vroad.len()-1` is the loop-closing row between the last sample and
/// sample 0 (the journal's `quad 0` near row is exactly this point).
/// Round 312: global anchor of the second-difference recurrence
/// delta_i = row_i - ref_i = delta_anchor + sum_{j in same +2 chain} c2_j,
/// c2_j = ref_j - 2 ref_{j-1} + ref_{j-2}.  The 3-vector is one global
/// constant (LSQ over the 80 journal ZR01 row centres), valid for the whole
/// 1087-row ring (step +2 visits every row because 1087 is odd), not a
/// per-row table.  Recurrence residual is ~1 mm; with this anchor the 80
/// known rows match to mean 11 mm (vs 49 mm for the t=.522 chord lerp).
/// Round 315: the row centres are the journal-slot192 centre vertices
/// back-projected through the *exact gstate* camera (raw non-orthonormal basis
/// solved as a linear system, not a naive basis combination + camera delta).
/// With that frame, `delta_i = row_i - ref_i` satisfies the Round312
/// second-difference recurrence delta_i = delta_{i-2} + c2_i to 0.023 mm.
/// The +2 chain from row 0 visits all 1087 rows; the residual anchor is
/// piecewise constant on the four measured chain segments (even/odd rows of
/// 0..59 and 1064..1086).  Four 3-vectors, no per-row table.
const HILLS_CHAIN_ANCHORS: [[f32; 3]; 4] = [
    [1.83626644, -0.00499412, -1.39746798],
    [1.83641272, -0.00501801, -1.39743494],
    [1.85615921, -0.29148815, -1.33948616],
    [1.85439928, -0.29114060, -1.34209389],
];

fn hills_recurrence_row(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    let r = row % n;
    let (start, ai) = if r < 60 {
        (r % 2, r % 2)
    } else if r >= 1064 {
        (1064 + (r % 2), 2 + (r % 2))
    } else {
        (0, 0)
    };
    let mut i = start;
    let mut delta = HILLS_CHAIN_ANCHORS[ai];
    let mut guard = 0usize;
    while i != r && guard < n {
        let next = (i + 2) % n;
        let a = vroad[next].ref_pt;
        let b = vroad[(next + n - 1) % n].ref_pt;
        let c = vroad[(next + n - 2) % n].ref_pt;
        for k in 0..3 {
            delta[k] += a[k] - 2.0 * b[k] + c[k];
        }
        i = next;
        guard += 1;
    }
    let rr = vroad[r].ref_pt;
    [rr[0] + delta[0], rr[1] + delta[1], rr[2] + delta[2]]
}

pub fn row_center(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    if n == 0 {
        return [0.0; 3];
    }
    if let Some(c) = measured_row_center(vroad, row) {
        return c;
    }
    if is_hills_pairfinal_vroad(vroad) {
        return hills_recurrence_row(vroad, row % n);
    }
    let i = row % n;
    let j = (i + 1) % n;
    let a = vroad[i].ref_pt;
    let b = vroad[j].ref_pt;
    let t = ZR01_ROW_T;
    let mut c = [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ];
    c
}

/// Row centre used by the marking layers only (Round 312): measured table if
/// the env diagnostic is on, else the HILLS second-difference recurrence,
/// else the same chord lerp as `row_center`.  Keeping ZR01 on its t=.522 path
/// preserved the sparse z gate while marking boundaries improved.
pub fn row_center_for_markings(vroad: &[VRoad], row: usize) -> [f32; 3] {
    if vroad.is_empty() {
        return [0.0; 3];
    }
    if let Some(c) = measured_row_center(vroad, row) {
        return c;
    }
    if is_hills_pairfinal_vroad(vroad) {
        return hills_recurrence_row(vroad, row % vroad.len());
    }
    row_center(vroad, row)
}

/// Horizontal unit vector perpendicular to the VRoad chord, pointing to the
/// `+lat` (journal draw 237 / right half) side: `normalize(chord.z, 0, -chord.x)`.
pub fn row_right(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    if n == 0 {
        return [0.0; 3];
    }
    let i = row % n;
    let j = (i + 1) % n;
    let a = vroad[i].ref_pt;
    let b = vroad[j].ref_pt;
    let dx = b[0] - a[0];
    let dz = b[2] - a[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len <= 1e-12 {
        return [0.0; 3];
    }
    [dz / len, 0.0, -dx / len]
}

/// Quads that the journal shows for a camera at `camera_pos` walking forward
/// from `start_node` (the camera's VRoad road node): consecutive quad indices
/// modulo `vroad.len()-1`, stopping at the first VRoad ref point whose
/// distance from the camera is >= `max_distance`.
///
/// For the pairfinal frame (`start_node=1065`, camera pose from state.json,
/// `max_distance=360`) this returns exactly
/// `1065..=1085` followed by `0..=58` (80 quads) — the 80 quads x 2 halves
/// = 160 texture-192 draws in the journal.
pub fn visible_window(
    vroad: &[VRoad],
    start_node: usize,
    camera_pos: [f32; 3],
    max_distance: f32,
) -> Vec<usize> {
    let n = vroad.len();
    if n < 2 {
        return Vec::new();
    }
    let quads = n - 1;
    let mut out = Vec::new();
    for k in 0..quads {
        let i = (start_node % quads + k) % quads;
        let r = vroad[i].ref_pt;
        let dx = r[0] - camera_pos[0];
        let dy = r[1] - camera_pos[1];
        let dz = r[2] - camera_pos[2];
        if (dx * dx + dy * dy + dz * dz).sqrt() >= max_distance {
            break;
        }
        out.push(i);
    }
    out
}

/// Emit the retail ZR01 procedural road for the given quad indices.
///
/// Vertex order and index pattern copy the journal (draw 236 left half:
/// `edge(u=1,v=0), centre(u=0,v=0), centre(u=0,v=1), edge(u=1,v=1)` with
/// indices `0,1,2,0,2,3`; draw 237 right half:
/// `centre(u=0,v=0), edge(u=1,v=0), edge(u=1,v=1), centre(u=0,v=1)`).
pub fn build_window(vroad: &[VRoad], quads: &[usize]) -> RetailRoad {
    let n = vroad.len();
    let mut road = RetailRoad::default();
    if n < 2 {
        return road;
    }
    let segs = n - 1;
    let half = ZR01_HALF_WIDTH;
    let white = 0xffff_ffffu32;
    for &q in quads {
        let q = q % segs;
        // near row = previous row (v=1), far row = row q (v=0)
        let rc_near = row_center(vroad, (q + n - 1) % n);
        let rc_far = row_center(vroad, q);
        let rn = row_right(vroad, (q + n - 1) % n);
        let rf = row_right(vroad, q);
        let base = |c: [f32; 3], r: [f32; 3]| -> [f32; 3] {
            [c[0] + r[0] * half, c[1] + r[1] * half, c[2] + r[2] * half]
        };
        let l_near = base(rc_near, [-rn[0], 0.0, -rn[2]]);
        let r_near = base(rc_near, rn);
        let l_far = base(rc_far, [-rf[0], 0.0, -rf[2]]);
        let r_far = base(rc_far, rf);
        let start = road.vertices.len() as u32;
        // left half (negative lat)
        road.vertices.push(RetailRoadVertex {
            position: l_far,
            uv: [1.0, 0.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: rc_far,
            uv: [0.0, 0.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: rc_near,
            uv: [0.0, 1.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: l_near,
            uv: [1.0, 1.0],
            color: white,
        });
        road.indices
            .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
        // right half (positive lat)
        road.vertices.push(RetailRoadVertex {
            position: rc_far,
            uv: [0.0, 0.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: r_far,
            uv: [1.0, 0.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: r_near,
            uv: [1.0, 1.0],
            color: white,
        });
        road.vertices.push(RetailRoadVertex {
            position: rc_near,
            uv: [0.0, 1.0],
            color: white,
        });
        let rs = start + 4;
        road.indices
            .extend_from_slice(&[rs, rs + 1, rs + 2, rs, rs + 2, rs + 3]);
        road.quads += 1;
    }
    road
}

/// The full loop strip: quads `0..vroad.len()-1` (1086 for HILLS).
///
/// This is what the engine loads today because the camera pose is overridden
/// after load; `visible_window` carries the retail window rule for the next
/// minimal experiment.
pub fn build(vroad: &[VRoad]) -> RetailRoad {
    let n = vroad.len();
    if n < 2 {
        return RetailRoad::default();
    }
    let quads: Vec<usize> = (0..n - 1).collect();
    build_window(vroad, &quads)
}

/// Round 318: recover the retail vertex colour of procedural road vertices.
///
/// The journal clean ZR01 vertices (633/633, screen-matched to the engine
/// ribbon) have exactly the `block.shading[vi]` colour of the FRD vertex at
/// the same world position (distance <= 1.5 mm, while the nearest FRD shading
/// differs for no other reason).  Those 240 unique FRD vertices are all
/// vertices of the raw147 **chunk4** ZR01 polygons (the chunk-4 LOD that the
/// journal actually submits).  The procedural ribbon is a VRoad re-synthesis
/// of these same vertices; its colour has to be copied from `block.shading`,
/// not white.
///
/// `FrdShadingLookup` is a small spatial hash over
/// `TrackMesh::frd_shading`.  Unmatched positions (other tracks where the
/// chord approximation drifts more than 1 cm from the FRD vertices) keep the
/// previous opaque-white fallback.
const FRD_SHADING_CELL: f32 = 0.05;
const FRD_SHADING_TOLERANCE: f32 = 0.01;

pub struct FrdShadingLookup {
    grid: std::collections::HashMap<(i32, i32, i32), Vec<([f32; 3], u32)>>,
}

impl FrdShadingLookup {
    pub fn new(shading: &[([f32; 3], u32)]) -> Self {
        let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<([f32; 3], u32)>> =
            std::collections::HashMap::new();
        for &(p, c) in shading {
            let k = (
                (p[0] / FRD_SHADING_CELL).floor() as i32,
                (p[1] / FRD_SHADING_CELL).floor() as i32,
                (p[2] / FRD_SHADING_CELL).floor() as i32,
            );
            grid.entry(k).or_default().push((p, c));
        }
        Self { grid }
    }

    pub fn lookup(&self, pos: [f32; 3]) -> Option<u32> {
        let cx = (pos[0] / FRD_SHADING_CELL).floor() as i32;
        let cy = (pos[1] / FRD_SHADING_CELL).floor() as i32;
        let cz = (pos[2] / FRD_SHADING_CELL).floor() as i32;
        let tol2 = FRD_SHADING_TOLERANCE * FRD_SHADING_TOLERANCE;
        let mut best = tol2;
        let mut color = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = self.grid.get(&(cx + dx, cy + dy, cz + dz)) {
                        for &(p, c) in list {
                            let d2 = (p[0] - pos[0]).powi(2)
                                + (p[1] - pos[1]).powi(2)
                                + (p[2] - pos[2]).powi(2);
                            if d2 <= best {
                                best = d2;
                                color = Some(c);
                            }
                        }
                    }
                }
            }
        }
        color
    }
}

/// Copy the matched FRD block-shading colour into every procedural road
/// vertex; returns how many vertices were matched.
pub fn apply_frd_shading(road: &mut RetailRoad, shading: &[([f32; 3], u32)]) -> usize {
    if shading.is_empty() {
        return 0;
    }
    let lookup = FrdShadingLookup::new(shading);
    let mut n = 0;
    for v in &mut road.vertices {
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
    fn row_and_right_are_chord_interpolated() {
        let v = straight(4, 10.0);
        let c = row_center(&v, 1);
        assert!((c[0] - 15.22).abs() < 1e-4);
        let r = row_right(&v, 1);
        assert!((r[2] + 1.0).abs() < 1e-6);
        // wrap row: sample 3 -> sample 0 at t=0.522: 30 + (0-30)*0.522
        let w = row_center(&v, 3);
        assert!((w[0] - 14.34).abs() < 1e-3);
    }

    #[test]
    fn half_quads_copy_journal_uv_and_index_order() {
        let v = straight(8, 10.0);
        let road = build_window(&v, &[1]);
        assert_eq!(road.quads, 1);
        assert_eq!(road.vertices.len(), 8);
        assert_eq!(road.indices.len(), 12);
        // far row = lerp(ref1,ref2,.522) = x 15.22; near row = x 5.22
        let far_x = 15.22f32;
        let near_x = 5.22f32;
        let h = ZR01_HALF_WIDTH;
        // left half vertices: edge(-lat -> z=+h), centre, centre, edge
        assert!((road.vertices[0].position[0] - far_x).abs() < 1e-4);
        assert!((road.vertices[0].position[2] - h).abs() < 1e-4);
        assert_eq!(road.vertices[0].uv, [1.0, 0.0]);
        assert_eq!(road.vertices[1].uv, [0.0, 0.0]);
        assert!((road.vertices[1].position[2]).abs() < 1e-6);
        assert!((road.vertices[2].position[0] - near_x).abs() < 1e-4);
        assert_eq!(road.vertices[2].uv, [0.0, 1.0]);
        assert_eq!(road.vertices[3].uv, [1.0, 1.0]);
        assert_eq!(&road.indices[..6], &[0, 1, 2, 0, 2, 3]);
        // right half: centre, edge, edge, centre (z=-h for +lat)
        assert_eq!(road.vertices[4].uv, [0.0, 0.0]);
        assert_eq!(road.vertices[5].uv, [1.0, 0.0]);
        assert!((road.vertices[5].position[2] + h).abs() < 1e-4);
        assert_eq!(road.vertices[6].uv, [1.0, 1.0]);
        assert_eq!(road.vertices[7].uv, [0.0, 1.0]);
        assert_eq!(&road.indices[6..12], &[4, 5, 6, 4, 6, 7]);
        // centre-to-edge distance is the measured half width
        let d = (road.vertices[1].position[2] - road.vertices[0].position[2]).abs();
        assert!((d - ZR01_HALF_WIDTH).abs() < 1e-4);
        // v runs 0..1 locally on every quad (no accumulated v)
        for q in &[0usize, 1, 2] {
            let r = build_window(&v, &[*q]);
            let mut vs: Vec<f32> = r.vertices.iter().map(|p| p.uv[1]).collect();
            vs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(&vs[..4], &[0.0, 0.0, 0.0, 0.0]);
            assert_eq!(&vs[4..], &[1.0, 1.0, 1.0, 1.0]);
        }
    }

    #[test]
    fn window_wraps_and_stops_at_distance() {
        let v = straight(8, 5.0); // 7 quads; ref[i]=5i
        let cam = [30.0, 0.0, 0.0]; // ref[6]
                                    // camera at ref[1] = x 5: walk 6 (25 m), wrap 0 (5 m), 1..5 (all < 26 m)
        assert_eq!(
            visible_window(&v, 6, [5.0, 0.0, 0.0], 26.0),
            vec![6, 0, 1, 2, 3, 4, 5]
        );
        // from ref[6] the next node in loop order (ref[0]) is 30 m away -> stop
        assert_eq!(visible_window(&v, 6, cam, 26.0), vec![6]);
        // no wrap: ref[0..3] within 16 m, ref[4] at 20 m stops
        assert_eq!(visible_window(&v, 0, [0.0; 3], 16.0), vec![0, 1, 2, 3]);
    }

    #[test]
    fn hills_first_row_matches_journal_backprojection_residual() {
        // First three HILLS VRoad ref points (TR.FRD, byte-identical to the
        // pairfinal dump at 0x05C3702C) and the journal draw-236/237 row
        // back-projected from screen x,y,z,rhw through the memory camera.
        let mk = |r: [f32; 3]| VRoad {
            ref_pt: r,
            normal: [0.0, 0.9844, 0.0],
            forward: [0.7891, 0.0, -0.5938],
            right: [-0.6016, 0.0, -0.7812],
            left_wall: 19.7203,
            right_wall: 19.7203,
            ..Default::default()
        };
        let v = vec![
            mk([-0.90188599, -0.04975891, 1.9045563]),
            mk([2.7707825, -0.05978394, -0.8903351]),
            mk([6.44345, -0.06982422, -3.6852264]),
        ];
        let want = [1.0188379, -0.0712762, 0.4469938];
        let got = row_center(&v, 0);
        let d =
            ((got[0] - want[0]).powi(2) + (got[1] - want[1]).powi(2) + (got[2] - want[2]).powi(2))
                .sqrt();
        // The measured residual is 0.0168 m (mostly the still-unknown
        // retail vertical offset).
        assert!(d < 0.02, "row residual {d}");
    }

    #[test]
    fn frd_shading_lookup_assigns_nearest_colour_and_leaves_unmatched_white() {
        // Round 318 numeric rule: a procedural vertex gets the FRD
        // block.shading colour of the FRD vertex at the same position.
        let shading = [
            ([1.0f32, 2.0, 3.0], 0xff414683u32),
            ([4.0f32, 5.0, 6.0], 0xffb1bbffu32),
        ];
        let mut road = RetailRoad::default();
        for (p, c) in [
            ([1.0001f32, 2.0001, 3.0001], 0xffffffffu32),
            ([4.0002f32, 5.0, 6.0], 0xffffffffu32),
            ([50.0f32, 50.0, 50.0], 0xffffffffu32),
        ] {
            road.vertices.push(RetailRoadVertex {
                position: p,
                uv: [0.0; 2],
                color: c,
            });
        }
        assert_eq!(apply_frd_shading(&mut road, &shading), 2);
        assert_eq!(road.vertices[0].color, 0xff414683);
        assert_eq!(road.vertices[1].color, 0xffb1bbff);
        assert_eq!(road.vertices[2].color, 0xffffffff);
    }
}
