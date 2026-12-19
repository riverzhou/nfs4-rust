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
pub fn row_center(vroad: &[VRoad], row: usize) -> [f32; 3] {
    let n = vroad.len();
    if n == 0 {
        return [0.0; 3];
    }
    let i = row % n;
    let j = (i + 1) % n;
    let a = vroad[i].ref_pt;
    let b = vroad[j].ref_pt;
    let t = ZR01_ROW_T;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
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
