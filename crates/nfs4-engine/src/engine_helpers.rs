use super::*;

/// Tree/foliage texture families that ship with a colour-keyed background.
pub(crate) fn is_foliage_name(name: &str) -> bool {
    [
        "FTS", "FTR", "FTY", "TRE", "TRB", "TRF", "CAC", "CAA", "CAB", "BRD", "TUA",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

pub(crate) fn build_sky_image(
    w: usize,
    h: usize,
    env: &nfs4_assets::track::TrackEnv,
    _sky: Option<&nfs4_assets::fsh::FshArchive>,
    gamma: f32,
) -> Vec<u8> {
    let mut img = vec![255u8; w * h * 4];
    // Reference overcast: a dark storm band over the top ~15% with a fairly
    // sharp edge, then a bright blue-grey sky down to the hazy horizon.
    let _ = env;
    for y in 0..h {
        let v = y as f32 / (h - 1).max(1) as f32;
        // uk_road's column profile puts the storm band's lower edge at about 15%
        // of the frame where this ramps over a tenth of the height, but the active
        // sky is the retail one (`sky_mode: retail`), so this generator is not what
        // those views draw; making the edge tunable changes nothing on screen.
        let t = ((v - 0.11) / 0.10).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let haze = ((v - 0.55) / 0.45).clamp(0.0, 1.0) * 0.5;
        for x in 0..w {
            let n = (x as f32 * 0.006 + 0.7).sin() * 3.0 + (x as f32 * 0.013 + 2.1).cos() * 2.0;
            let lift = (v * 120.0).min(16.0);
            let dark = [54.0 + lift, 57.0 + lift, 66.0 + lift];
            let bright = [197.0 + n, 199.0 + n, 229.0 + n];
            let horizon = [166.0, 168.0, 188.0];
            let mut c = [0.0f32; 3];
            for i in 0..3 {
                let base = dark[i] + (bright[i] - dark[i]) * t;
                c[i] = base + (horizon[i] - base) * haze;
            }
            let i = (y * w + x) * 4;
            for k in 0..3 {
                // The shader applies gamma at draw time; pre-compensate so the
                // displayed sky matches the authored colours.
                let t = (c[k] / 255.0).clamp(0.0, 1.0).powf(1.0 / gamma.max(0.1));
                img[i + k] = (t * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    img
}

/// Retail procedural asphalt ribbon (ZR01) from the VRoad path.
///
/// Round 308: the pairfinal journal has 160 scene texture-192 draws = 80
/// VRoad quads x 2 half-width strips.  See `retail_road` for the measured
/// row / UV / half-width / window numbers.  The old gap-only, single-strip,
/// `u=0..2, v=s/2.5` ribbon is replaced by the retail half-quad layout.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_road_surface(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    _road_pts: &[[f32; 3]],
    _min_arc: f32,
    _max_arc: f32,
    _covered: &[bool],
    texture: &str,
    _roof: &[glam::Vec3],
    shading: &[([f32; 3], u32)],
) {
    if hills_frd_road_geom_enabled(vroad) {
        return;
    }
    let mut road = retail_road::build(vroad);
    // Round 318: ZR01 vertex colours are the FRD chunk-4 raw147 polygon
    // block.shading values (journal clean 633/633 exact, <=1.5 mm).
    let road_shaded = retail_road::apply_frd_shading(&mut road, shading);
    if !road.vertices.is_empty() {
        log::info!(
            "road FRD shading: {road_shaded}/{} verts matched",
            road.vertices.len()
        );
    }
    if road.indices.is_empty() {
        return;
    }
    let start = mesh.vertices.len() as u32;
    for v in &road.vertices {
        mesh.vertices.push(SceneVertex {
            position: glam::Vec3::from_array(v.position),
            normal: glam::Vec3::Y,
            uv: v.uv,
            color: v.color,
            billboard: None,
            unlit: false,
            retail_object_local: None,
            retail_object_origin: None,
            retail_shadow_view: false,
        });
    }
    let indices: Vec<u32> = road.indices.iter().map(|i| i + start).collect();
    // The batch centre drives distance sorting and culling.
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    mesh.batches.push(Batch {
        texture: texture.to_string(),
        indices,
        decal: false,
        alpha_test: false,
        center,
        lod: 0,
        overlay: false,
        no_cull: false,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });
}

/// Round 700: split the FRD chunk-6 marking layers into retail's per-row
/// quads.  Retail's per-block loop submits each VRoad row as one centre quad
/// (slot7, 2054) followed by its edge quads (slot1, 2048): the FRD chunk-6
/// polygon order is `C E E C E E ...` inside a block.  Returns rows in
/// (block, polygon) order as `(is_center, layer, source_poly_indices)`.
pub(crate) fn build_frd_marking_rows(
    l: &retail_markings::FrdMarkingLayers,
    polys: &[nfs4_assets::track::FrdMarkingPolygon],
) -> Vec<(bool, retail_markings::MarkingLayer, Vec<usize>)> {
    use std::collections::HashMap;
    let center_src: HashMap<usize, u32> = l.center_sources.iter().copied().collect();
    let edge_src: HashMap<usize, u32> = l.edge_sources.iter().copied().collect();
    // Group source polygons into rows: a centre polygon starts a new row.
    let mut rows: Vec<(u16, Vec<usize>)> = Vec::new();
    let mut cur_block: Option<u16> = None;
    let mut cur: Vec<usize> = Vec::new();
    let flush_row =
        |cur: &mut Vec<usize>, block: Option<u16>, rows: &mut Vec<(u16, Vec<usize>)>| {
            if let Some(b) = block {
                if !cur.is_empty() {
                    rows.push((b, std::mem::take(cur)));
                }
            }
        };
    for (pi, p) in polys.iter().enumerate() {
        if cur_block != Some(p.block) {
            flush_row(&mut cur, cur_block, &mut rows);
            cur_block = Some(p.block);
        }
        if p.texture == 2054 && cur.iter().any(|&q| polys[q].texture == 2054) {
            flush_row(&mut cur, cur_block, &mut rows);
        }
        cur.push(pi);
    }
    flush_row(&mut cur, cur_block, &mut rows);

    let copy_quads = |src: &retail_markings::MarkingLayer,
                      bases: &[u32],
                      out: &mut retail_markings::MarkingLayer| {
        for &vb in bases {
            let vb = vb as usize;
            if vb + 4 > src.vertices.len() {
                continue;
            }
            let b = out.vertices.len() as u32;
            out.vertices.extend_from_slice(&src.vertices[vb..vb + 4]);
            out.indices
                .extend_from_slice(&[b + 1, b, b + 3, b + 1, b + 3, b + 2]);
        }
    };

    let mut out: Vec<(bool, retail_markings::MarkingLayer, Vec<usize>)> = Vec::new();
    for (_block, ps) in rows {
        for (is_center, map) in [(true, &center_src), (false, &edge_src)] {
            let src = if is_center { &l.center } else { &l.edges };
            let mut layer = retail_markings::MarkingLayer::default();
            let mut used: Vec<usize> = Vec::new();
            for &pi in &ps {
                if polys[pi].texture == if is_center { 2054 } else { 2048 } {
                    if let Some(&vb) = map.get(&pi) {
                        copy_quads(src, &[vb], &mut layer);
                        used.push(pi);
                    }
                }
            }
            if !used.is_empty() {
                out.push((is_center, layer, used));
            }
        }
    }
    out
}

/// Convert one pure `retail_markings` layer into engine vertices / a batch.
/// No depth bias (journal marking states have no state 24); alpha blend comes
/// from the shared THRASH state (state 10 = 2 for slots 1/7/11).
pub(crate) fn add_marking_layer(
    mesh: &mut Mesh,
    layer: &retail_markings::MarkingLayer,
    texture: &str,
) {
    if layer.indices.is_empty() {
        return;
    }
    let base = mesh.vertices.len() as u32;
    for v in &layer.vertices {
        mesh.vertices.push(SceneVertex {
            position: glam::Vec3::from_array(v.position),
            normal: glam::Vec3::Y,
            uv: v.uv,
            color: v.color,
            billboard: None,
            unlit: false,
            retail_object_local: None,
            retail_object_origin: None,
            retail_shadow_view: false,
        });
    }
    let indices: Vec<u32> = layer.indices.iter().map(|i| i + base).collect();
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    mesh.batches.push(Batch {
        texture: texture.to_string(),
        indices,
        decal: false,
        alpha_test: false,
        center,
        lod: 0,
        overlay: false,
        no_cull: true,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });
}

#[allow(dead_code)] // retained retail-alignment helper
pub(crate) fn add_road_markings(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    road_pts: &[[f32; 3]],
    min_arc: f32,
    max_arc: f32,
) {
    if vroad.len() < 2 {
        return;
    }
    // Snap a marking vertex to the nearest road-surface vertex height so the
    // paint sits on the FRD road mesh instead of the VRoad reference plane.
    let snap_y = |p: glam::Vec3| -> f32 {
        let mut best = f32::MAX;
        let mut y = p.y;
        for q in road_pts {
            let d = (q[0] - p.x).powi(2) + (q[2] - p.z).powi(2);
            if d < best {
                best = d;
                y = q[1];
            }
        }
        if best.sqrt() < 6.0 {
            y + 0.06
        } else {
            p.y + 0.12
        }
    };
    let mut arc = vec![0.0f32; vroad.len()];
    for i in 1..vroad.len() {
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        arc[i] = arc[i - 1] + (b - a).length();
    }
    let mut indices: Vec<u32> = Vec::new();
    let mut quad = |mesh: &mut Mesh,
                    a: glam::Vec3,
                    b: glam::Vec3,
                    right: glam::Vec3,
                    color: u32,
                    half: f32| {
        for mut pos in [
            a - right * half,
            a + right * half,
            b + right * half,
            b - right * half,
        ] {
            pos.y = snap_y(pos);
            mesh.vertices.push(SceneVertex {
                position: pos,
                normal: glam::Vec3::Y,
                uv: [0.5, 0.5],
                color,
                billboard: None,
                unlit: false,
                retail_object_local: None,
                retail_object_origin: None,
                retail_shadow_view: false,
            });
        }
        let start = mesh.vertices.len() as u32 - 4;
        indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    };
    for i in 1..vroad.len() {
        if arc[i] < min_arc || arc[i] > max_arc {
            continue;
        }
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        let r0 = glam::Vec3::from_array(vroad[i - 1].right);
        let r = glam::Vec3::from_array(vroad[i].right);
        let rn = (r0 + r).normalize_or_zero();
        let w = vroad[i].right_wall.max(2.0);
        // Reference: white solid on the left edge, yellow solid on the right.
        let _ = w;
        // UK edge lines: solid yellow on the right kerb, white solid on the left,
        // white dashes down the centre (matches uk_road's right-hand yellow).
        let mode = std::env::var("NFS4_EDGE_MODE").unwrap_or_default();
        let left_yellow = mode == "both" || mode == "left";
        let right_yellow = mode != "left";
        let left_color = if left_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        let right_color = if right_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        // The reference's yellow line sits 2.0 m off the centreline and measures
        // 28 px wide at 2048, which is a 0.04 m half-width; the old 3.5 m / 0.11 m
        // pair put ours 1.3 m too far out and 2.7x too thick.
        let right_off: f32 = std::env::var("NFS4_MARK_RIGHT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2.0);
        // The reference's yellow line measures ~50 px wide at 2048 where ours
        // reached 76, so the paint half-width is a knob (NFS4_MARK_W).
        let half: f32 = std::env::var("NFS4_MARK_W")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.04);
        quad(
            mesh,
            a + r0 * right_off,
            b + r * right_off,
            rn,
            right_color,
            half,
        );
        let yoff: f32 = std::env::var("NFS4_MARK_LEFT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(-3.5);
        quad(mesh, a + r0 * yoff, b + r * yoff, rn, left_color, half);
        // 3 m painted / 6 m gap: uk_road's centre dashes are shorter than the
        // 4 m we used before (28.87 -> 27.87 on the frame).
        let dash = (arc[i] % 9.0) < 3.0;
        if dash {
            let limit = w - 1.2;
            for off in [0.0f32] {
                if off.abs() > limit {
                    continue;
                }
                // The reference's centre dash measures 16 px wide at row 700 where
                // ours reached 26, so its half-width follows the same knob.
                quad(
                    mesh,
                    a + r0 * off,
                    b + r * off,
                    rn,
                    0xFFFF_FFFF,
                    half * 1.35,
                );
            }
        }
    }
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    if !indices.is_empty() {
        mesh.batches.push(Batch {
            texture: "white".into(),
            indices,
            decal: false,
            alpha_test: false,
            center,
            lod: 0,
            overlay: false,
            no_cull: true,
            object_billboard: false,
            object_block_idx: None,
            anim: None,
        });
    }
}

/// Map a menu codelink to a sibling `.MNU` page when one matches.
pub(crate) fn menu_target_pages(link: &str) -> Vec<String> {
    let base: String = link
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_uppercase();
    if base.len() < 3 {
        return Vec::new();
    }
    let mut names = vec![base.clone()];
    let trimmed = base.trim_end_matches(['B', 'C', 'T', '1', '2', '3']);
    if trimmed.len() >= 3 && trimmed != base {
        names.push(trimmed.to_string());
    }
    names
        .into_iter()
        .map(|name| format!("DATA/MENUS/{name}.MNU"))
        .collect()
}

/// Turn `GAMMA_INTENSITY`/`kEnum1704` into a readable label.
pub(crate) fn prettify_symbol(symbol: &str) -> String {
    if let Some(rest) = symbol.strip_prefix("kEnum") {
        return format!("#{rest}");
    }
    let mut out = String::new();
    for (i, ch) in symbol.chars().enumerate() {
        if ch == '_' {
            out.push(' ');
        } else if i == 0 || symbol.as_bytes().get(i.wrapping_sub(1)) == Some(&b' ') {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

/// 2D oriented-box overlap test for car vs car (SAT). Returns true when the
/// boxes (half_len along heading, half_wid across) intersect.
pub(crate) fn obb_overlap(
    a_pos: glam::Vec3,
    a_yaw: f32,
    b_pos: glam::Vec3,
    b_yaw: f32,
    half_len: f32,
    half_wid: f32,
) -> bool {
    let d = glam::Vec2::new(b_pos.x - a_pos.x, b_pos.z - a_pos.z);
    let axes = [
        glam::Vec2::new(a_yaw.sin(), a_yaw.cos()),
        glam::Vec2::new(a_yaw.cos(), -a_yaw.sin()),
        glam::Vec2::new(b_yaw.sin(), b_yaw.cos()),
        glam::Vec2::new(b_yaw.cos(), -b_yaw.sin()),
    ];
    for axis in axes {
        let ra = half_len * (a_yaw.sin() * axis.x + a_yaw.cos() * axis.y).abs()
            + half_wid * (a_yaw.cos() * axis.x - a_yaw.sin() * axis.y).abs();
        let rb = half_len * (b_yaw.sin() * axis.x + b_yaw.cos() * axis.y).abs()
            + half_wid * (b_yaw.cos() * axis.x - b_yaw.sin() * axis.y).abs();
        if d.dot(axis).abs() > ra + rb {
            return false;
        }
    }
    true
}

/// Two-tone siren loop (700/950 Hz alternating every 0.35 s).
pub(crate) fn siren_clip(rate: u32) -> nfs4_audio::Sample {
    let frames = rate as usize;
    let mut data = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = i as f32 / rate as f32;
        let freq = if ((t / 0.35) as u32).is_multiple_of(2) {
            700.0
        } else {
            950.0
        };
        let s = (t * freq * std::f32::consts::TAU).sin() * 0.22;
        data.push(s);
        data.push(s);
    }
    nfs4_audio::Sample::new(data).expect("siren sample")
}

/// Longitudinal slip ratio: how much the driven wheels spin faster than the
/// road speed under full throttle at low speed (0 = grip, 1 = full wheelspin).
pub(crate) fn longitudinal_slip(speed: f32, throttle: f32, max_speed: f32) -> f32 {
    let low = (1.0 - speed / 18.0).clamp(0.0, 1.0);
    (throttle.clamp(0.0, 1.0) * low * (max_speed / 60.0).min(1.0)).clamp(0.0, 1.0)
}

/// Critically-damped spring step used for the visual suspension.
pub(crate) fn spring_step(value: &mut f32, velocity: &mut f32, target: f32, dt: f32) {
    let dt = dt.clamp(0.0, 0.1);
    *velocity += (target - *value) * 60.0 * dt - *velocity * 10.0 * dt;
    *value += *velocity * dt;
}

/// True when the arc position wrapped past the start line.
pub(crate) fn lap_wrapped(prev: f32, now: f32, total: f32) -> bool {
    prev > total * 0.85 && now < total * 0.15
}

pub(crate) fn self_car_index(sp: &Spline, p: glam::Vec3) -> usize {
    sp.nearest_index(p)
}

pub(crate) fn mesh_clone(m: &Mesh) -> Mesh {
    m.clone()
}

/// Vertices belonging to tunnel (`TUB*`) surfaces, used as roof probes.
/// Place ceiling lights along spline samples that have a tunnel roof above.
pub(crate) fn tunnel_light_positions(
    vroad: &[nfs4_assets::frd::VRoad],
    roof: &[glam::Vec3],
) -> Vec<(glam::Vec3, u32)> {
    let mut covered = vec![false; vroad.len()];
    for r in roof {
        for (i, v) in vroad.iter().enumerate() {
            let b = glam::Vec3::from_array(v.ref_pt);
            if (r.x - b.x).abs() < 18.0 && (r.z - b.z).abs() < 18.0 && r.y > b.y + 1.5 {
                covered[i] = true;
            }
        }
    }
    let mut out = Vec::new();
    let mut arc = 0.0f32;
    let mut next_light = 0.0f32;
    for (i, v) in vroad.iter().enumerate() {
        if i > 0 {
            let p = vroad[i - 1].ref_pt;
            arc += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        if !covered[i] || arc < next_light {
            continue;
        }
        next_light = arc + 8.0;
        let base = glam::Vec3::from_array(v.ref_pt);
        let right = glam::Vec3::from_array(v.right).normalize_or_zero();
        let warm = if (out.len() / 2) % 2 == 0 {
            0xFFFF_F0C0
        } else {
            0xFFFF_4020
        };
        for side in [-3.2, 3.2] {
            out.push((base + right * side + glam::Vec3::Y * 5.0, warm));
        }
    }
    out
}

pub(crate) fn tunnel_roof_points(
    mesh: &Mesh,
    names: &[String],
    vroad: &[nfs4_assets::frd::VRoad],
) -> Vec<glam::Vec3> {
    // Only keep roofs that actually hang over the racing line: bucket the
    // spline samples on an 8 m grid and require the polygon to sit above one.
    let mut grid: std::collections::HashMap<(i32, i32), Vec<glam::Vec3>> =
        std::collections::HashMap::new();
    for v in vroad {
        let p = glam::Vec3::from_array(v.ref_pt);
        grid.entry(((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32))
            .or_default()
            .push(p);
    }
    let over_road = |c: glam::Vec3| -> bool {
        let key = ((c.x / 8.0).floor() as i32, (c.z / 8.0).floor() as i32);
        for dx in -2..=2 {
            for dz in -2..=2 {
                if let Some(list) = grid.get(&(key.0 + dx, key.1 + dz)) {
                    for p in list {
                        let d = (p.x - c.x).powi(2) + (p.z - c.z).powi(2);
                        // A roof must sit well above the road: the 2 m test let low
                        // verges and rails count, which then defeated inside_tunnel()
                        // (the nearest "roof" to the uk_tunnel camera was a ledge
                        // 1.3 m above it). 4 m measures 18.73 against 18.78.
                        if d < 144.0 && c.y > p.y + 4.0 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    };
    // HILLS' tunnels/overpasses are built from BRD/MU/OVR geometry, not a "TUB"
    // texture, so detect roofs geometrically: downward-facing polygons that are
    // not vegetation (tree canopies would otherwise count as tunnels).
    let mut out = Vec::new();
    for batch in &mesh.batches {
        let name = batch
            .texture
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        // Rock textures (CAB/CAC/CAA) are the roof of a rock tunnel, so they must
        // not be skipped here; only vegetation, paint and shadows are excluded.
        let skip = [
            "TRE", "TRB", "TRF", "GRS", "LFT", "TUA", "white", "FNC", "STR", "SHD", "ZR", "WEL",
        ];
        if skip.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let mut i = 0usize;
        while i + 2 < batch.indices.len() {
            let a = mesh.vertices.get(batch.indices[i] as usize);
            let b = mesh.vertices.get(batch.indices[i + 1] as usize);
            let c = mesh.vertices.get(batch.indices[i + 2] as usize);
            if let (Some(a), Some(b), Some(c)) = (a, b, c) {
                let n = (b.position - a.position).cross(c.position - a.position);
                if n.length_squared() > 1e-6 {
                    let ny = n.normalize().y;
                    if ny < -0.35 {
                        for v in [a.position, b.position, c.position] {
                            if over_road(v) {
                                out.push(v);
                            }
                        }
                    }
                }
            }
            i += 3;
        }
    }
    out
}

/// Fog colour and density resolved from a TR.INI `[fog region N]`.
#[derive(Clone, Copy)]
pub(crate) struct SliceFog {
    pub(crate) color: [f32; 3],
    pub(crate) density: f32,
}

pub(crate) struct HudTextures {
    pub(crate) sprites: std::collections::HashMap<String, (Texture, u32, u32)>,
    pub(crate) layout: nfs4_assets::pos::PosLayout,
    pub(crate) font: Option<HudFont>,
}

pub(crate) struct HudFont {
    pub(crate) ffn: nfs4_assets::ffn::Ffn,
    pub(crate) texture: Texture,
}

pub(crate) const HUD_MAP: &[(&str, &str)] = &[
    ("Speedometer", "aspd"),
    ("Tachometer", "atac"),
    ("BigSpeedometer", "bspd"),
    ("BigTachometer", "btac"),
    ("DamageMeter", "damb"),
    ("Map", "mpfs"),
    ("Laps", "laps"),
    ("Position", "posi"),
    ("RearView", "rear"),
    ("CopRadar", "radr"),
    ("OpponentList", "oppl"),
    ("RacerTickets", "tikr"),
    ("CopTickets", "tikc"),
    ("Times", "time"),
];

pub(crate) fn make_checker_texture(w: u32, h: u32) -> Vec<u8> {
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let cell = ((x / 8) + (y / 8)) % 2 == 0;
            let line = x % 8 == 0 || y % 8 == 0;
            let (r, g, b) = if line {
                (40, 90, 160)
            } else if cell {
                (200, 200, 200)
            } else {
                (80, 80, 80)
            };
            let i = ((y * w + x) * 4) as usize;
            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = 255;
        }
    }
    data
}

/// Tyre skid gain from slip angle (rad) and speed (m/s); 0 below threshold.
pub fn skid_gain(slip: f32, speed: f32) -> f32 {
    if speed < 4.0 {
        return 0.0;
    }
    let s = (slip.abs() - 0.12).max(0.0) / 0.5;
    (s * 0.9).clamp(0.0, 0.9) * (speed / 40.0).clamp(0.2, 1.0)
}

/// Impact gain from closing speed (m/s).
pub fn impact_gain(speed: f32) -> f32 {
    (speed / 40.0).clamp(0.15, 1.0) * 0.9
}

/// Map rpm to an engine-slot crossfade: returns (slot, gain_a, gain_b).
///
/// The retail bank exposes 15 rpm/load variants; we crossfade adjacent ones
/// instead of hard-switching, so pitch rises smoothly with engine speed.
pub fn engine_slot_mix(rpm: f32, slots: usize) -> (usize, f32, f32) {
    if slots == 0 {
        return (0, 0.0, 0.0);
    }
    if slots == 1 {
        return (0, 1.0, 0.0);
    }
    let t = ((rpm - 800.0) / (9000.0 - 800.0)).clamp(0.0, 1.0) * (slots - 1) as f32;
    let i = t.floor() as usize;
    let frac = t - i as f32;
    if i + 1 >= slots {
        (slots - 1, 1.0, 0.0)
    } else {
        (i, 1.0 - frac, frac)
    }
}

/// Triangle-list indices for `quads` independent four-vertex quads.
///
/// The contact-shadow draw used to hard-code six quads of indices while only
/// four quads (16 vertices) were uploaded; the last indices were out of range
/// and THRASH dropped the draw every frame after GO. Keeping the index
/// generator tied to the uploaded quad count prevents that class of bug.
pub(crate) fn quad_list_indices(quads: u32) -> Vec<u32> {
    (0..quads)
        .flat_map(|q| [q * 4, q * 4 + 1, q * 4 + 2, q * 4, q * 4 + 2, q * 4 + 3])
        .collect()
}
