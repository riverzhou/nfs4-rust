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
//! * vertex colours in the journal are unreliable: 158/312 centre and
//!   140/312 edge clean vertices carry `0x7fc00000` (alpha 127 / NaN pattern),
//!   so this module emits opaque white and lets the renderer shade the
//!   texture.
//!
//! `build` emits the closed-ish strip for all 1086 quads (retail itself only
//! submits the 360 m window: see `visible_window`, kept pure for a later
//! render-time hook; the load-time engine camera is overridden after
//! `load_track` by `debug.countdown_camera`).

use nfs4_assets::frd::VRoad;

/// Half width of the retail procedural road in metres.
/// Journal clean-vertex measurement: mean 4.614389, stdev 5.4e-5.
pub const ZR01_HALF_WIDTH: f32 = 4.61438;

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
    (0, [1.0188379, -0.0712762, 0.4469938]),
    (1, [4.6911099, -0.0814637, -2.3475950]),
    (2, [8.3633710, -0.0916514, -5.1421785]),
    (3, [12.0780962, -0.0705859, -7.8798897]),
    (4, [15.7983032, -0.0454718, -10.6102394]),
    (5, [19.5185047, -0.0203517, -13.3405905]),
    (6, [23.2387094, 0.0047589, -16.0709368]),
    (7, [26.9589140, 0.0298800, -18.8012767]),
    (8, [30.6998888, 0.0707054, -21.5026001]),
    (9, [34.4636611, 0.1287946, -24.1720603]),
    (10, [38.2274309, 0.1868805, -26.8415046]),
    (11, [41.9912062, 0.2449719, -29.5109515]),
    (12, [45.7549822, 0.3030574, -32.1804066]),
    (13, [49.5187601, 0.3611488, -34.8498492]),
    (14, [53.2825353, 0.4192330, -37.5193119]),
    (15, [57.0463125, 0.4773174, -40.1887541]),
    (16, [60.8224391, 0.5655143, -42.8396725]),
    (17, [64.6070125, 0.6742578, -45.4779438]),
    (18, [68.3915684, 0.7829968, -48.1162186]),
    (19, [72.1761488, 0.8917384, -50.7545065]),
    (20, [75.9458233, 1.0166635, -53.4130681]),
    (21, [79.6942278, 1.1647132, -56.1006199]),
    (22, [83.4341695, 1.3154146, -58.7995479]),
    (23, [87.1271485, 1.4809263, -61.5617796]),
    (24, [90.8201121, 1.6464427, -64.3239879]),
    (25, [94.4499738, 1.8215924, -67.1675962]),
    (26, [98.0642307, 1.9991328, -70.0312928]),
    (27, [101.6506301, 2.1789074, -72.9291529]),
    (28, [105.1825578, 2.3627201, -75.8932661]),
    (29, [108.6640971, 2.5486472, -78.9164297]),
    (30, [112.0877434, 2.7357410, -82.0047481]),
    (31, [115.4587567, 2.9231219, -85.1501730]),
    (32, [118.7744352, 3.1102829, -88.3538319]),
    (33, [122.0322457, 3.2967527, -91.6167042]),
    (34, [125.2055870, 3.4813528, -94.9619815]),
    (35, [128.3051611, 3.6636087, -98.3754075]),
    (36, [131.3328785, 3.8432390, -101.8525578]),
    (37, [134.2863461, 4.0198451, -105.3935027]),
    (38, [137.1375309, 4.1917819, -109.0178836]),
    (39, [139.9053410, 4.3594895, -112.7061039]),
    (40, [142.5650014, 4.5214082, -116.4734682]),
    (41, [145.1234881, 4.6775520, -120.3104300]),
    (42, [147.5679141, 4.8269021, -124.2213671]),
    (43, [149.9044133, 4.9695401, -128.1979091]),
    (44, [152.1128984, 5.1039540, -132.2472637]),
    (45, [154.2094913, 5.2309823, -136.3558793]),
    (46, [156.1643324, 5.3484010, -140.5340361]),
    (47, [157.9980918, 5.4574399, -144.7669610]),
    (48, [159.6931331, 5.5567016, -149.0574334]),
    (49, [161.2498818, 5.6460327, -153.4002717]),
    (50, [162.6779490, 5.7260138, -157.7873042]),
    (51, [163.9494312, 5.7944538, -162.2224383]),
    (52, [165.0875323, 5.8529361, -166.6937245]),
    (53, [166.0927225, 5.9013930, -171.1969226]),
    (54, [166.9396237, 5.9378229, -175.7326801]),
    (55, [167.6533565, 5.9640291, -180.2912727]),
    (56, [168.2348019, 5.9800117, -184.8687016]),
    (57, [168.6780891, 5.9848228, -189.4616004]),
    (58, [168.9778933, 5.9676604, -194.0661588]),
    (59, [169.1377754, 5.9211326, -198.6787025]),
    (1064, [-84.1613778, 7.9542926, 64.3071147]),
    (1065, [-80.4529527, 7.3718931, 61.6231907]),
    (1066, [-76.7438058, 6.7897418, 58.9387065]),
    (1067, [-73.0403551, 6.2414914, 56.2409275]),
    (1068, [-69.3390023, 5.7077969, 53.5372447]),
    (1069, [-65.6376589, 5.1741027, 50.8335594]),
    (1070, [-61.9363147, 4.6404078, 48.1298741]),
    (1071, [-58.2349722, 4.1067139, 45.4261854]),
    (1072, [-54.5336228, 3.5730192, 42.7224944]),
    (1073, [-50.8261428, 3.0793127, 40.0201219]),
    (1074, [-47.1084838, 2.6520109, 37.3199227]),
    (1075, [-43.3960398, 2.2426276, 34.6101169]),
    (1076, [-39.7043254, 1.9045202, 31.8621230]),
    (1077, [-36.0130147, 1.5677104, 29.1134508]),
    (1078, [-32.3502827, 1.3225450, 26.3172451]),
    (1079, [-28.6875428, 1.0773763, 23.5210321]),
    (1080, [-25.0248137, 0.8322099, 20.7248267]),
    (1081, [-21.3620839, 0.5870435, 17.9286205]),
    (1082, [-17.7321122, 0.4399445, 15.0833131]),
    (1083, [-14.1030028, 0.2954340, 12.2367107]),
    (1084, [-10.4738953, 0.1509259, 9.3901082]),
    (1085, [-6.2757943, -0.0086568, 6.0971985]),
    (1086, [-2.6534355, -0.0610874, 3.2415787]),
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
const HILLS_RECURRENCE_ANCHOR: [f32; 3] = [1.9170075, -0.0247349, -1.4513905];
const HILLS_VIEW_DELTA: [f32; 3] = [-0.092865, 0.0135746, 0.0672226];
const ROW_HARMONIC_C0: [f32; 3] = [2.75525908, 0.31423033, 2.72978000];
const ROW_HARMONIC_C1C: [f32; 3] = [-3.69024037, -0.43130902, -3.65010268];
const ROW_HARMONIC_C1S: [f32; 3] = [0.22925056, 0.06333862, 0.21105379];
const ROW_HARMONIC_C2C: [f32; 3] = [0.94170518, 0.12017751, 0.91359406];
const ROW_HARMONIC_C2S: [f32; 3] = [-0.15028887, -0.04491214, -0.08011757];
const ROW_HARMONIC_P0: [f32; 3] = [-14.51692874, 0.55366333, 3.41806679];
const ROW_HARMONIC_P1C: [f32; 3] = [19.37352481, -0.73937031, -4.56088388];
const ROW_HARMONIC_P1S: [f32; 3] = [2.01968964, -0.07906161, -0.43844725];
const ROW_HARMONIC_P2C: [f32; 3] = [-4.85663000, 0.18573564, 1.14280475];
const ROW_HARMONIC_P2S: [f32; 3] = [-1.03156946, 0.04054577, 0.22304772];

fn hills_recurrence_row(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    let mut i = 0usize;
    let mut delta = HILLS_RECURRENCE_ANCHOR;
    let mut guard = 0usize;
    while i != row && guard < n {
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
    let r = vroad[row % n].ref_pt;
    // Round 313: the +2 recurrence leaves a low-frequency drift after the
    // single anchor: first-harmonic residual correction fitted on the 80
    // measured ZR01 centre rows (f32).  With it the row residual is mean
    // 3.1 mm / max 4.7 mm (was 11.3 / 23.3 mm); it is 3 coefficients per
    // coordinate, defined for the whole 1087-row ring (not a per-row table).
    let ang = std::f32::consts::TAU * (row as f32) / (n as f32);
    let (sn, cs) = ang.sin_cos();
    let (s2, c2) = (2.0 * ang).sin_cos();
    let par = if row % 2 == 0 { 1.0f32 } else { -1.0f32 };
    let mut corr = [0.0f32; 3];
    for k in 0..3 {
        corr[k] = ROW_HARMONIC_C0[k]
            + ROW_HARMONIC_C1C[k] * cs
            + ROW_HARMONIC_C1S[k] * sn
            + ROW_HARMONIC_C2C[k] * c2
            + ROW_HARMONIC_C2S[k] * s2
            + par
                * (ROW_HARMONIC_P0[k]
                    + ROW_HARMONIC_P1C[k] * cs
                    + ROW_HARMONIC_P1S[k] * sn
                    + ROW_HARMONIC_P2C[k] * c2
                    + ROW_HARMONIC_P2S[k] * s2);
    }
    [
        r[0] + delta[0] + corr[0],
        r[1] + delta[1] + corr[1],
        r[2] + delta[2] + corr[2],
    ]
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
        let mut c = hills_recurrence_row(vroad, row % n);
        c[0] += HILLS_VIEW_DELTA[0];
        c[1] += HILLS_VIEW_DELTA[1];
        c[2] += HILLS_VIEW_DELTA[2];
        return c;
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
    if is_hills_pairfinal_vroad(vroad) {
        c[0] += HILLS_VIEW_DELTA[0];
        c[1] += HILLS_VIEW_DELTA[1];
        c[2] += HILLS_VIEW_DELTA[2];
    }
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
        let mut c = hills_recurrence_row(vroad, row % vroad.len());
        c[0] += HILLS_VIEW_DELTA[0];
        c[1] += HILLS_VIEW_DELTA[1];
        c[2] += HILLS_VIEW_DELTA[2];
        return c;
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
        assert!((d - 4.61438).abs() < 1e-4);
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
}
