//! Round 311: retail runtime texture slots 205..216 — the seven grid opponents.
//!
//! Numeric evidence (journal stream / world reconstruction / retail FCE and
//! TGA data) is in `build/recon/agent_round311/runtime_slots_report.md`.
//!
//! Summary of what the journal actually contains:
//!   * slots 209..215 (256x256) are the livery sheets of the seven rivals in
//!     grid order (Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1). Their
//!     geometry matches the FCE body meshes of FF50, FM50, LDIA, P911, BMW5,
//!     LDIA, FM50 (edge lengths agree to ~1e-4 m; UVs equal the FCE UVs).
//!   * slot 206 (128x128) is a second, alpha-blended pass over the same body
//!     triangles (sub-set of `:HB` + mirror; UVs are runtime-generated).
//!   * slot 216 (128x128, 2x4 atlas) is the rear number-plate quad of each
//!     car: local x in [-0.3, 0.3], local y in [cy-0.05, cy+0.05] at local
//!     z = cz.  The plate atlas is uploaded from runtime memory and is not
//!     present in any CAR.VIV.
//!
//! Before this module the engine drew all seven rivals by cloning the player's
//! LDIA mesh and tinting it, and the numeric RVX dump did not include any
//! opponent at all (`draw_opponents` used a local vertex buffer).  This module
//! supplies the real per-rival car meshes and a dump hook for the clipped
//! opponent triangles so the dense journal audit sees what the engine renders.

use crate::scene::{Batch, Mesh, SceneVertex};
use glam::Vec3;
use nfs4_gfx::thrash::Rvx;

/// Number of grid rivals (the retail HUD lists 8 racers: 7 rivals + player).
pub const RIVAL_COUNT: usize = 7;

/// Rival car model per grid index (0 = Ace .. 6 = Wild 1), matched from the
/// journal triangle edge lengths / FCE UVs to `DATA/CARS/<name>/CAR.VIV`.
pub const RIVAL_CARS: [&str; RIVAL_COUNT] = [
    "FF50", // Ace       (journal slot 209)
    "FM50", // Bogey     (journal slot 210)
    "LDIA", // Scream    (journal slot 211)
    "P911", // Bully     (journal slot 212)
    "BMW5", // Gotcha    (journal slot 213)
    "LDIA", // Sleepy    (journal slot 214)
    "FM50", // Wild 1    (journal slot 215)
];

/// Journal runtime texture slot of each rival's livery sheet.
pub const RIVAL_MAIN_SLOTS: [u32; RIVAL_COUNT] = [209, 210, 211, 212, 213, 214, 215];

/// Retail grid lateral offsets (`gstate_racer[1..=7]`): +2.5 / -2.5, with the
/// last row at +2.75.  The previous code used +2.5 for all even indices.
pub const RIVAL_LANES: [f32; RIVAL_COUNT] = [2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.75];

/// Rear number-plate quad in car-local coordinates: `(center_y, z)`; the quad
/// spans x in [-0.3, 0.3] and y in [center_y - 0.05, center_y + 0.05].
/// These values come from the journal's screen-space plate quads back-projected
/// with each rival's rigid transform (slot 216); all cars sharing a model share
/// the same plate placement.
pub const RIVAL_PLATE_LOCAL: [(f32, f32); 5] = [
    (-0.097, -2.254), // FM50
    (0.086, -2.110),  // LDIA
    (0.152, -1.996),  // BMW5
    (-0.216, -2.248), // P911
    (-0.149, -2.135), // FF50
];

/// Plate placement `(center_y, z)` for rival `i`.
pub fn rival_plate_local(i: usize) -> (f32, f32) {
    let car = RIVAL_CARS[i % RIVAL_COUNT];
    let k = match car {
        "FM50" => 0,
        "LDIA" => 1,
        "BMW5" => 2,
        "P911" => 3,
        _ => 4, // FF50
    };
    RIVAL_PLATE_LOCAL[k]
}

/// Build the drawable high-LOD body mesh of a rival from its original `car.fce`
/// (same part / flag selection as `spawn_car`'s default path).  `texture_prefix`
/// is the key prefix under which the caller uploaded the car's TGA pages, e.g.
/// `rival0` → batches reference `rival0:0`.
pub fn build_rival_mesh(car: &nfs4_assets::car::Car, texture_prefix: &str) -> Mesh {
    let mut mesh = Mesh::default();
    for (tri_index, tri) in car.fce.triangles.iter().enumerate() {
        let part_idx = car.fce.parts.iter().position(|p| {
            let first = p.first_triangle as usize;
            tri_index >= first && tri_index < first + p.triangle_count as usize
        });
        // Default spawn_car LOD selection: high-LOD body/wheels + mirrors/trim.
        let lod_ok = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| {
                let n = p.name.as_str();
                n.starts_with(":H")
                    || n.starts_with(":OR")
                    || n.starts_with(":OL")
                    || n.starts_with(":T")
            })
            .unwrap_or(true);
        if !lod_ok {
            continue;
        }
        let wheels = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| p.name.ends_with('W'))
            .unwrap_or(false);
        // Undamaged body + damage class 1 (same "f01" default as spawn_car).
        if !wheels && (tri.flags & 3) == 2 {
            continue;
        }
        let key = format!("{texture_prefix}:{}", tri.texture_page);
        if !car.textures.contains_key(&tri.texture_page) {
            continue;
        }
        let p0 = Vec3::from_array(car.fce.vertices[tri.v[0] as usize]);
        let p1 = Vec3::from_array(car.fce.vertices[tri.v[1] as usize]);
        let p2 = Vec3::from_array(car.fce.vertices[tri.v[2] as usize]);
        let mut normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        if normal.length_squared() < 0.5 {
            normal = Vec3::Y;
        }
        let part_offset = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .filter(|p| p.name.ends_with('W'))
            .map(|p| Vec3::from_array(p.position))
            .unwrap_or(Vec3::ZERO);
        let base = mesh.vertices.len() as u32;
        for (k, &vi) in tri.v.iter().enumerate() {
            let vn = car
                .fce
                .normals
                .get(vi as usize)
                .map(|n| Vec3::from_array(*n))
                .filter(|n| n.length_squared() > 0.5)
                .unwrap_or(normal);
            mesh.vertices.push(SceneVertex {
                position: Vec3::from_array(car.fce.vertices[vi as usize]) + part_offset,
                normal: vn,
                uv: tri.uv[k],
                color: 0xFFFF_FFFF,
                billboard: None,
                unlit: false,
            });
        }
        if let Some(batch) = mesh.batches.iter_mut().find(|b| b.texture == key) {
            batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
        } else {
            mesh.batches.push(Batch {
                texture: key,
                indices: vec![base, base + 1, base + 2],
                decal: false,
                alpha_test: false,
                center: Vec3::ZERO,
                lod: 0,
                overlay: false,
                no_cull: true,
                object_billboard: false,
            });
        }
    }
    mesh
}

/// Append the clipped screen-space triangles of one rival batch to the engine's
/// `NFS4_CLIPPED_RVX_DUMP` TSV.  The row shape is identical to the track rows:
/// `batch texture name lod alpha_test overlay decal` followed by three 6-float
/// vertices (x,y,z + zero world), optional source triangle index and rhw.
///
/// `name` is the journal runtime slot identity (`slot209` .. `slot216`) so the
/// dense audit's material-pair check compares like with like.  Nothing here is
/// read from the journal frame: positions come from the engine's own transform
/// of the original FCE vertices.
#[allow(clippy::too_many_arguments)]
pub fn append_clipped_rows(
    file: &mut impl std::io::Write,
    batch_id: usize,
    slot: u32,
    rvx: &[Rvx],
    batch: &Batch,
    lw: f32,
    lh: f32,
) {
    let name = format!("slot{slot}");
    let texture = format!("slot{slot}");
    for (tri_index, tri) in batch.indices.as_chunks::<3>().0.iter().enumerate() {
        let (a, b, c) = (
            rvx[tri[0] as usize],
            rvx[tri[1] as usize],
            rvx[tri[2] as usize],
        );
        let poly = crate::scene::clip_rvx_triangle(&a, &b, &c, lw, lh);
        if poly.len() < 3 {
            continue;
        }
        for k in 1..poly.len() - 1 {
            let verts = [poly[0], poly[k], poly[k + 1]];
            let _ = write!(file, "{batch_id}\t{texture}\t{name}\t0\t0\t0\t0");
            for v in &verts {
                let _ = write!(file, "\t{:.6}\t{:.6}\t{:.6}\t0\t0\t0", v.x, v.y, v.z);
            }
            let _ = write!(file, "\t{tri_index}");
            for v in &verts {
                let _ = write!(file, "\t{:.7}", v.rhw);
            }
            let _ = writeln!(file);
        }
    }
}

/// Append the rear number-plate quad (journal runtime slot 216) of rival `i`
/// to the clipped RVX dump.  `model` is the same `translation*rotY` matrix the
/// opponent draw uses; UVs are the atlas cell of the rival's HUD rank.
#[allow(clippy::too_many_arguments)]
pub fn append_plate_rows(
    file: &mut impl std::io::Write,
    batch_id: usize,
    rival: usize,
    model: glam::Mat4,
    vp: glam::Mat4,
    lw: f32,
    lh: f32,
) {
    let (cy, cz) = rival_plate_local(rival);
    let corners = [
        Vec3::new(-0.3, cy - 0.05, cz),
        Vec3::new(0.3, cy - 0.05, cz),
        Vec3::new(0.3, cy + 0.05, cz),
        Vec3::new(-0.3, cy + 0.05, cz),
    ];
    let rvx: Vec<Rvx> = corners
        .iter()
        .map(|c| {
            let clip = vp * model * c.extend(1.0);
            Rvx::from_clip(clip, lw, lh, 0xFFFF_FFFF, 0.5, 0.5)
        })
        .collect();
    let batch = Batch {
        texture: "slot216".into(),
        indices: vec![0, 1, 2, 0, 2, 3],
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: true,
        object_billboard: false,
    };
    append_clipped_rows(file, batch_id, 216, &rvx, &batch, lw, lh);
}
