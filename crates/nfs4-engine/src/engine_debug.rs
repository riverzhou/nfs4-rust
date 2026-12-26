use super::*;

impl Engine {
    /// Default-on for the verified HILLS track (opt-in on other tracks,
    /// rollback with `NFS4_ROAD_VISIBLE_WINDOW=0`): rebuild the ZR01
    /// procedural ribbon as the journal-verified 80-quad / 360 m visible
    /// window at render time.
    /// `retail_road::build` emits the whole 1086-quad loop at load time because
    /// the captured camera pose is applied afterwards.  Here the final camera
    /// position selects the nearest VRoad node; `visible_window` walks forward
    /// from it and `build_window` emits the window's indices.  The original
    /// full-loop vertices (already FRD-shaded) are retained and remapped by
    /// quad, so this only changes which existing vertices the ZR01 batch
    /// indexes.  When the window is not active this method is a no-op.
    pub(crate) fn debug_apply_road_visible_window(&mut self) {
        let Some(dbg) = self.road_visible_window_debug.as_mut() else {
            return;
        };
        let camera = self.camera.position.to_array();
        let Some((start_node, camera_d2)) = dbg
            .vroad
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let d = glam::Vec3::from_array(v.ref_pt) - self.camera.position;
                (i, d.length_squared())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        let car_nearest = self.car.as_ref().and_then(|car| {
            dbg.vroad
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let d = glam::Vec3::from_array(v.ref_pt) - car.pos;
                    (i, d.length_squared())
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
        // The captured car is the best fallback when a debug camera is not on
        // the road; the retail definition is the camera's road node.
        let start_node = car_nearest
            .filter(|&(_, d2)| d2 < camera_d2)
            .map(|(i, _)| i)
            .unwrap_or(start_node);
        let quads = crate::retail_road::visible_window(
            &dbg.vroad,
            start_node,
            camera,
            crate::retail_road::ZR01_DRAW_DISTANCE,
        );
        let window = crate::retail_road::build_window(&dbg.vroad, &quads);
        // build_window emits eight vertices per accepted quad in the same
        // order as add_road_surface's full-loop build.  Reuse the original
        // vertices (and their FRD shading), remapping each window-local
        // vertex back to its quad's slot in the full-loop vertex block.
        let mut indices = Vec::with_capacity(window.indices.len());
        for &local in &window.indices {
            let lv = local as usize;
            let pos = lv / 8;
            let within = (lv % 8) as u32;
            if let Some(&q) = quads.get(pos) {
                indices.push(dbg.vertex_base + q as u32 * 8 + within);
            }
        }
        if let Some(batch) = self.scene.batches.get_mut(dbg.batch_no) {
            batch.indices = indices;
        }
        let sig = (start_node, quads.len());
        if dbg.last_window != Some(sig) {
            let first = quads.first().copied().unwrap_or(0);
            let last = quads.last().copied().unwrap_or(0);
            log::info!(
                "road visible window: camera_nearest={start_node} (d2 {camera_d2:.3}) car_nearest={car_nearest:?} quads={} range {first}..{last} dist_limit={} -> {} indices",
                quads.len(),
                crate::retail_road::ZR01_DRAW_DISTANCE,
                window.indices.len()
            );
            dbg.last_window = Some(sig);
        }
    }

    /// Round 663: procedural road marking visible window (slot1/slot7).
    ///
    /// Retail's lane strips cover the road node window W (the same 360 m
    /// forward walk from the camera's road node that `visible_window` returns)
    /// plus one further quad at its end: tick451's v4 marking geometry is
    /// exactly `1065..=1086, 0..=59` (82 quads; quad 1065 is fully clipped).
    /// At render time rebuild each marking batch from its full index list by
    /// keeping only quads in that window.  Rollback:
    /// `NFS4_MARKING_VISIBLE_WINDOW=0/false`.
    pub(crate) fn debug_apply_marking_visible_window(&mut self) {
        if self.frd_markings_active {
            return;
        }
        let camera = self.camera.position.to_array();
        let updates: Vec<(usize, Vec<u32>)> = {
            let Some(dbg) = self.marking_visible_window_debug.as_mut() else {
                return;
            };
            let Some((start_node, _)) = dbg
                .vroad
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let d = glam::Vec3::from_array(v.ref_pt) - self.camera.position;
                    (i, d.length_squared())
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                return;
            };
            let road_window = crate::retail_road::visible_window(
                &dbg.vroad,
                start_node,
                camera,
                crate::retail_road::ZR01_DRAW_DISTANCE,
            );
            let n = dbg.vroad.len();
            let mut selected = vec![false; n];
            for &q in &road_window {
                if q < n {
                    selected[q] = true;
                }
                if q + 1 < n {
                    selected[q + 1] = true;
                }
            }
            let sig = (start_node, road_window.len());
            if dbg.last_window != Some(sig) {
                let first = road_window.first().copied().unwrap_or(0);
                let last = road_window.last().copied().unwrap_or(0);
                log::info!(
                    "marking visible window: camera_nearest={start_node} road_quads={} range {first}..{last} -> {} quads",
                    road_window.len(),
                    selected.iter().filter(|x| **x).count()
                );
                dbg.last_window = Some(sig);
            }
            dbg.batches
                .iter()
                .map(|b| {
                    let per = b.per_quad as u32;
                    let vb = b.vertex_base;
                    let indices = b
                        .full_indices
                        .iter()
                        .copied()
                        .filter(|&i| {
                            let q = ((i - vb) / per) as usize;
                            selected.get(q).copied().unwrap_or(false)
                        })
                        .collect();
                    (b.batch_no, indices)
                })
                .collect()
        };
        for (batch_no, indices) in updates {
            if let Some(batch) = self.scene.batches.get_mut(batch_no) {
                batch.indices = indices;
            }
        }
    }

    /// Default-on FRD global kind-1 horizon front-face filter (disable with
    /// `NFS4_GLOBAL_HORIZON_FRONT_FILTER=0/false` or `NFS4_HORIZON_FRONT_LEGACY=1`):
    /// cull a whole horizon polygon only when every retail-oriented effective
    /// child triangle has signed screen area <= 0 AND every vertex passed the
    /// finite/front-of-near-plane guard in `scene::horizon_front_decision`.
    /// A guarded polygon is kept and handed to the normal CPU clipper.
    /// Runs after the final camera projection (self.rvx screen vertices) and
    /// before CPU clipping; the original batch indices are kept separately so
    /// each frame is re-evaluated from the unfiltered polygon set.
    pub(crate) fn debug_apply_global_horizon_front_filter(&mut self) {
        if !self.global_horizon_front_filter_debug || self.global_horizon_polys_debug.is_empty() {
            self.global_horizon_cull_vertices_debug.clear();
            return;
        }
        let mut cull_vertices = std::collections::HashSet::new();
        let log_once = !self.global_horizon_front_logged_debug;
        for p in &self.global_horizon_polys_debug {
            let decision =
                crate::scene::horizon_front_decision(&self.rvx, p.vertex_base, &p.triangles);
            let mut areas = Vec::with_capacity(p.triangles.len());
            for tri in &p.triangles {
                let a = self.rvx[tri[0] as usize];
                let b = self.rvx[tri[1] as usize];
                let c = self.rvx[tri[2] as usize];
                let area2 = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                areas.push(area2);
            }
            let keep = decision != crate::scene::HorizonFrontDecision::BackCull;
            if !keep {
                for v in p.vertex_base..p.vertex_base + 4 {
                    cull_vertices.insert(v);
                }
            }
            if log_once {
                log::info!(
                    "global horizon front: obj={} poly={} areas2={:?} keep={} decision={:?}",
                    p.object_idx,
                    p.polygon_idx,
                    areas,
                    keep,
                    decision
                );
            }
        }
        // R582: persist this frame's horizon cull vertices so the static-quad
        // filter rebuilding from its own load-time original indices never
        // restores a polygon already culled here.
        self.global_horizon_cull_vertices_debug = cull_vertices.clone();
        let mut total_before = 0usize;
        let mut total_after = 0usize;
        for (&bi, original) in &self.global_horizon_original_indices_debug {
            let before = original.len() / 3;
            let filtered: Vec<u32> = original
                .chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| cull_vertices.contains(v)))
                .flatten()
                .copied()
                .collect();
            total_before += before;
            total_after += filtered.len() / 3;
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                batch.indices = filtered;
            }
        }
        if log_once {
            log::info!(
                "global horizon front filter: kept {}/{} polygons, {} batches triangles {} -> {} (culled {})",
                self.global_horizon_polys_debug
                    .iter()
                    .filter(|p| {
                        !p.triangles.iter().any(|tri| {
                            tri.iter().all(|v| cull_vertices.contains(v))
                        })
                    })
                    .count(),
                self.global_horizon_polys_debug.len(),
                self.global_horizon_original_indices_debug.len(),
                total_before,
                total_after,
                total_before.saturating_sub(total_after)
            );
            self.global_horizon_front_logged_debug = true;
        }
    }

    /// Round554 debug-only `NFS4_FRD_QUAD_CULL_EXACT=1`: R553 p1-validated
    /// sub_434690 formula for main view (view_idx0,mode0). Rvx rhw gives
    /// retail transformed z=w=1/rhw; byte20 flags are reconstructed from
    /// transformed screen/rhw against the main-view guard bands inferred from
    /// R553 captured vertex data (x[0,w], y[h/18,17h/18], rhw<1). Runtime
    /// threshold-pointer values in retail are 500 main /150 mirror; engine
    /// render here is the main view and uses 500.
    /// Round 654/656: the retail 437770/435280 rule is evaluated by
    /// `sector.rs` from the current camera pose/basis and the current logical
    /// viewport + fov (global view settings: max detail, the tick451 values),
    /// for every camera state; both views (main + mirror) are built from the
    /// same pose.  The old `NFS4_FRD_SECTOR_*` env variables /
    /// `NFS4_FRD_SECTOR_LEGACY=1` keep the old behavior (unfiltered or
    /// explicit diagnostic sets).
    pub(crate) fn compute_default_sector_rule(&self) -> Option<crate::sector::SectorRuleOutcome> {
        // The rule is part of the default exact-quad filter; if that filter
        // was rolled back (NFS4_FRD_QUAD_CULL_LEGACY=1), keep the old path.
        if !self.static_frd_quad_exact_debug {
            return None;
        }
        if std::env::var_os("NFS4_FRD_SECTOR_VISIBLE_SET").is_some() {
            return None;
        }
        if std::env::var("NFS4_FRD_SECTOR_LEGACY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
        {
            return None;
        }
        if self.vroad_pts.is_empty() {
            return None;
        }
        let [right, up, forward] = self.camera.retail_basis();
        let [right, up, forward] = [right.to_array(), up.to_array(), forward.to_array()];
        let (node, _) = self
            .vroad_pts
            .iter()
            .enumerate()
            .map(|(i, v)| (i, (*v - self.camera.position).length_squared()))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let sector = (node >> 3) as u16;
        let candidates = self.sector_rule_neighbours.get(sector as usize)?;
        // No parsed sector table -> no rule (never hide every billboard by
        // accident on a track whose block headers did not load).
        if candidates.is_empty() || self.sector_rule_blocks.is_empty() {
            return None;
        }
        let (lw, lh) = if self.logical_rect.2 > 0.0 && self.logical_rect.3 > 0.0 {
            (self.logical_rect.2, self.logical_rect.3)
        } else {
            let (w, h) = self.thrash.extent();
            (w as f32, h as f32)
        };
        let fov_y = self.camera.fov_y;
        if lw <= 0.0
            || lh <= 0.0
            || !fov_y.is_finite()
            || fov_y <= 0.0
            || fov_y >= std::f32::consts::PI
        {
            return None;
        }
        // Round 656: view descriptor = current camera pose/basis + the current
        // logical viewport/fov (`SectorViewport`) + the retail global view
        // settings (`sub_438250`: detail level 0 = the tick451 capture).
        // Only the pose/basis are camera state; guard/fov/thresholds are the
        // global render settings (see sector.rs).
        let settings = crate::sector::RetailViewSettings::default();
        let pos = self.camera.position.to_array();
        let v0 = crate::sector::main_view_with_viewport(
            pos,
            right,
            up,
            forward,
            crate::sector::SectorViewport::main_for_frame(lw, lh, fov_y),
            settings,
        );
        let v1 = crate::sector::mirror_view_with_viewport(
            pos,
            right,
            up,
            forward,
            crate::sector::SectorViewport::mirror_for_frame(lw, lh, fov_y),
            settings,
        );
        let out = crate::sector::evaluate_sector_rule(
            &v0,
            &v1,
            candidates,
            &self.sector_rule_blocks,
            settings.chunk10_enabled,
        );
        Some(out)
    }

    /// Round 654/656: per-frame default sector rule.  Evaluates the rule from
    /// the current camera state, then hides object-billboard batches whose
    /// source block the rule denies (restoring them when the state changes).
    pub(crate) fn update_default_sector_rule(&mut self) {
        let outcome = self.compute_default_sector_rule();
        if let Some(out) = &outcome {
            if !self.sector_rule_logged {
                log::info!(
                    "static sector default rule: evaluated from current camera state/viewport; view0 {} blocks, view1 {} blocks, {} visited blocks, chunk mask from 437770 (env unset)",
                    out.view0_pass.len(),
                    out.view1_pass.len(),
                    out.chunk_masks.len()
                );
                self.sector_rule_logged = true;
            }
        }
        self.sector_rule_outcome = outcome;
        for (bi, orig) in self.sector_rule_hidden_billboards.drain(..) {
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                if batch.indices.is_empty() {
                    batch.indices = orig;
                }
            }
        }
        if let Some(out) = &self.sector_rule_outcome {
            let mut hidden = Vec::new();
            for (bi, batch) in self.scene.batches.iter_mut().enumerate() {
                let Some(block) = batch.object_block_idx else {
                    continue;
                };
                if out.allowed(block) || batch.indices.is_empty() {
                    continue;
                }
                hidden.push((bi, std::mem::take(&mut batch.indices)));
            }
            self.sector_rule_hidden_billboards = hidden;
        }
    }

    pub(crate) fn debug_apply_static_frd_quad_exact_main(&mut self, width: f32, height: f32) {
        let mut cull_vertices = std::collections::HashSet::new();
        let (mut n_front, mut n_tex, mut n_or10, mut n_zskip, mut n_common, mut n_back) =
            (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        let mut n_sector_skip = 0usize;
        let mut n_layer_skip = 0usize;
        let flag_of = |p: Rvx| -> u8 {
            if !p.rhw.is_finite() || p.rhw < 0.0 || p.rhw >= 1.0 {
                return 16;
            }
            let mut f = 0u8;
            let ylo = height / 18.0;
            let yhi = height * 17.0 / 18.0;
            if p.y < 0.0 || p.y < ylo {
                f |= 8;
            } else if p.y > yhi {
                f |= 4;
            }
            if p.x < 0.0 {
                f |= 1;
            } else if p.x > width {
                f |= 2;
            }
            f
        };
        let trace_path = std::env::var("NFS4_FRD_QUAD_TRACE").ok();
        let mut trace_lines: Vec<String> = Vec::new();
        let mut owners: HashMap<u32, usize> = HashMap::new();
        if trace_path.is_some() {
            let mut v_to_base: HashMap<u32, u32> = HashMap::new();
            for q in &self.static_frd_quad_debug {
                for v in q.vertex_base..q.vertex_base + 4 {
                    v_to_base.insert(v, q.vertex_base);
                }
            }
            for (&bi, orig) in &self.static_frd_quad_original_indices_debug {
                for tri in orig.chunks_exact(3) {
                    for v in tri {
                        if let Some(&base) = v_to_base.get(v) {
                            owners.entry(base).or_insert(bi);
                        }
                    }
                }
            }
        }
        if trace_path.is_some() {
            log::info!(
                "frd quad trace owners={} vbase? {} affected={} rvxlen={}",
                owners.len(),
                self.static_frd_quad_debug.len(),
                self.static_frd_quad_original_indices_debug.len(),
                self.rvx.len()
            );
        }
        let object4_exact = std::env::var("NFS4_FRD_OBJECT4_EXACT")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        // Round 654: default rule only when neither diagnostic env is set.
        let default_sector_rule = if self.static_frd_sector_allowed_debug.is_none()
            && !self.static_frd_sector_layer_mask_debug
        {
            self.sector_rule_outcome.as_ref()
        } else {
            None
        };
        for (qi, q) in self.static_frd_quad_debug.iter().enumerate() {
            if q.object_origin && !object4_exact {
                // Round 654: kind4 object quads now reach this list by default
                // (the old env path removed them in track.rs).  They have no
                // static LOD chunk set: only the block gate applies (436A20
                // runs inside 437770's block gate, object chunks are LOD
                // independent).
                if let Some(rule) = default_sector_rule {
                    if !rule.allowed(q.block_idx) {
                        for v in q.vertex_base..q.vertex_base + 4 {
                            cull_vertices.insert(v);
                        }
                    }
                }
                continue;
            }
            let b = q.vertex_base as usize;
            let v0 = self.rvx[b];
            let v1 = self.rvx[b + 1];
            let v2 = self.rvx[b + 2];
            let v3 = self.rvx[b + 3];
            let w1 = 1.0 / v1.rhw;
            let f0 = flag_of(v0);
            let f1 = flag_of(v1);
            let f2 = flag_of(v2);
            let f3 = flag_of(v3);
            let _z_ok = w1 <= 500.0;
            let _common = f0 & f1 & f2 & f3;
            let tex_bypass = q.texflags & 0x8000 != 0;
            let _or10 = ((f0 | f1 | f2 | f3) & 0x10) != 0;
            let b1 = (v1.y - v0.y) * (v3.x - v0.x) < (v3.y - v0.y) * (v1.x - v0.x);
            let b2 = (v1.y - v3.y) * (v2.x - v3.x) < (v2.y - v3.y) * (v1.x - v3.x);
            let (sector_skip, layer_skip) = if let Some(rule) = default_sector_rule {
                if !rule.allowed(q.block_idx) {
                    (true, false)
                } else {
                    let chunk_ok =
                        q.chunk <= 10 && (rule.chunk_mask(q.block_idx) >> q.chunk) & 1 != 0;
                    (false, !chunk_ok)
                }
            } else {
                let sector_skip = self
                    .static_frd_sector_allowed_debug
                    .as_ref()
                    .map(|a| !a.contains(&q.block_idx))
                    .unwrap_or(false);
                let layer_skip = self.static_frd_sector_layer_mask_debug
                    && !sector_skip
                    && match q.block_idx {
                        0 | 1 | 135 => ![4u8, 5, 6, 7, 9].contains(&q.chunk),
                        2..=6 => ![4u8, 6, 7, 9].contains(&q.chunk),
                        7 => ![4u8, 6].contains(&q.chunk),
                        130 | 132 => q.chunk != 0,
                        131 => ![0u8, 7, 9].contains(&q.chunk),
                        133 => ![0u8, 4, 6, 7, 9].contains(&q.chunk),
                        134 => ![4u8, 6, 7].contains(&q.chunk),
                        _ => false,
                    };
                (sector_skip, layer_skip)
            };
            let exact_reason = if sector_skip {
                "skip_sector"
            } else if layer_skip {
                "skip_layer"
            } else {
                crate::scene::frd_quad_exact_decision(
                    [v0, v1, v2, v3],
                    q.texflags,
                    width,
                    height,
                    500.0,
                    0,
                )
                .as_str()
            };
            let approx_safe = [v0, v1, v2, v3].iter().all(|p| {
                p.x.is_finite()
                    && p.y.is_finite()
                    && p.rhw.is_finite()
                    && p.rhw > 0.0
                    && p.x >= 0.0
                    && p.x <= width
                    && p.y >= 0.0
                    && p.y <= height
            });
            let area = |t: [usize; 3]| {
                let a = self.rvx[b + t[0]];
                let bb = self.rvx[b + t[1]];
                let c = self.rvx[b + t[2]];
                (bb.x - a.x) * (c.y - a.y) - (c.x - a.x) * (bb.y - a.y)
            };
            let a1 = area([1, 0, 3]);
            let a2 = area([1, 3, 2]);
            let approx_reason = if tex_bypass {
                "bypass_tex8000"
            } else if !approx_safe {
                "keep_guard"
            } else if a1 < 0.0 && a2 < 0.0 {
                "cull"
            } else {
                "keep_front"
            };
            if trace_path.is_some() {
                let bi = owners.get(&q.vertex_base).copied();
                let (batch, tex) = bi
                    .map(|i| {
                        let b = &self.scene.batches[i];
                        (i, b.texture.clone())
                    })
                    .unwrap_or((usize::MAX, String::new()));
                let texname = tex
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(String::as_str)
                    .unwrap_or("")
                    .to_string();
                let ww = if w1.is_finite() { w1 } else { -1.0 };
                trace_lines.push(format!("{{\"qi\":{qi},\"base\":{},\"block\":{},\"poly\":{},\"chunk\":{},\"raw_texflags\":{},\"anim\":{},\"batch_no\":{},\"batch_texture\":\"{tex}\",\"texture_name\":\"{texname}\",\"f0\":{f0},\"f1\":{f1},\"f2\":{f2},\"f3\":{f3},\"w1\":{ww},\"rhw1\":{},\"engine_z1\":{},\"x0\":{},\"y0\":{},\"x1\":{},\"y1\":{},\"x2\":{},\"y2\":{},\"x3\":{},\"y3\":{},\"b1\":{},\"b2\":{},\"mode\":0,\"exact\":\"{exact_reason}\",\"approx_safe\":{},\"a1\":{},\"a2\":{},\"approx\":\"{approx_reason}\"}}", q.vertex_base, q.block_idx, q.polygon_idx, q.chunk, q.texflags, q.animflags, if bi == Some(usize::MAX) { usize::MAX } else { batch }, v1.rhw, v1.z, v0.x, v0.y, v1.x, v1.y, v2.x, v2.y, v3.x, v3.y, b1, b2, approx_safe, a1, a2));
            }
            match exact_reason {
                "skip_sector" => {
                    n_sector_skip += 1;
                    for v in q.vertex_base..q.vertex_base + 4 {
                        cull_vertices.insert(v);
                    }
                }
                "skip_layer" => {
                    n_layer_skip += 1;
                    for v in q.vertex_base..q.vertex_base + 4 {
                        cull_vertices.insert(v);
                    }
                }
                "skip_z" => {
                    n_zskip += 1;
                    for v in q.vertex_base..q.vertex_base + 4 {
                        cull_vertices.insert(v);
                    }
                }
                "skip_common" => {
                    n_common += 1;
                    for v in q.vertex_base..q.vertex_base + 4 {
                        cull_vertices.insert(v);
                    }
                }
                "emit_tex8000" => {
                    n_tex += 1;
                }
                "emit_or10" => {
                    n_or10 += 1;
                }
                "emit_front" => {
                    n_front += 1;
                }
                _ => {
                    n_back += 1;
                    for v in q.vertex_base..q.vertex_base + 4 {
                        cull_vertices.insert(v);
                    }
                }
            }
        }
        if let Some(path) = trace_path {
            let _ = std::fs::write(path, trace_lines.join("\n"));
        }
        let mut union_cull = cull_vertices.clone();
        union_cull.extend(self.global_horizon_cull_vertices_debug.iter().copied());
        for (&bi, original) in &self.static_frd_quad_original_indices_debug {
            let filtered: Vec<u32> = original
                .chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| union_cull.contains(v)))
                .flatten()
                .copied()
                .collect();
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                batch.indices = filtered;
            }
        }
        // Round 655: `437770` applies the block gate + `434690` chunk call set
        // to every chunk of a visited block (`v50`, `v50+1`, 7, 8, 9, 10 and
        // 6 when v50==4), not only to unique-vertex quads.  Non-quad triangles
        // and repeated-corner quads of denied blocks were leaking through the
        // quad-only filter (8 extra triangles at tick451).  Use the ordinary
        // block-polygon `(block_idx, chunk)` provenance carried per emitted
        // vertex in `Mesh::static_poly_sources`.
        let mut n_poly_gate_skip = 0usize;
        let mut poly_gate_skip_by_src: std::collections::BTreeMap<(u16, u8), usize> =
            std::collections::BTreeMap::new();
        let poly_gate_legacy = std::env::var("NFS4_SECTOR_POLY_GATE_LEGACY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        if let Some(rule) = default_sector_rule.filter(|_| !poly_gate_legacy) {
            let sources = &self.scene.static_poly_sources;
            // Debug-only sidecar (default off): one TSV row per polygon-gate
            // denial: batch, batch.lod, block, chunk, vertex indices.
            let mut poly_src_dump = std::env::var("NFS4_STATIC_POLY_SOURCE_DUMP")
                .ok()
                .and_then(|p| std::fs::File::create(p).ok());
            for (bi, batch) in self.scene.batches.iter_mut().enumerate() {
                if batch.indices.len() < 3 {
                    continue;
                }
                let mut filtered: Vec<u32> = Vec::with_capacity(batch.indices.len());
                let mut changed = false;
                for tri in batch.indices.chunks_exact(3) {
                    // All three vertices of one triangle are emitted by the
                    // same source polygon, so the first sourced vertex is the
                    // triangle's block/chunk.  u16::MAX = no block provenance
                    // (objects, global props, procedural geometry): leave as-is.
                    let src = tri.iter().find_map(|&v| {
                        sources.get(v as usize).copied().filter(|s| s.0 != u16::MAX)
                    });
                    let deny = match src {
                        Some((block, chunk)) => !rule.chunk_allowed(block, chunk),
                        None => false,
                    };
                    if deny {
                        n_poly_gate_skip += 1;
                        if let Some((block, chunk)) = src {
                            *poly_gate_skip_by_src.entry((block, chunk)).or_insert(0) += 1;
                            if let Some(out) = poly_src_dump.as_mut() {
                                use std::io::Write;
                                let _ = writeln!(
                                    out,
                                    "D\t{bi}\t{}\t{block}\t{chunk}\t{}\t{}\t{}",
                                    batch.lod, tri[0], tri[1], tri[2]
                                );
                            }
                        }
                        changed = true;
                    } else {
                        filtered.extend_from_slice(tri);
                    }
                }
                if changed {
                    batch.indices = filtered;
                }
            }
        }
        if !self.static_frd_quad_logged_debug {
            log::info!("static FRD quad EXACT main: {} quads emit_front={} emit_tex8000={} emit_or10={} skip_common={} skip_back={} zskip={} sector_skip={} layer_skip={} culled_polys={} poly_gate_skip={} poly_gate_by_src={:?}",
                self.static_frd_quad_debug.len(), n_front, n_tex, n_or10, n_common, n_back, n_zskip, n_sector_skip, n_layer_skip, cull_vertices.len()/4, n_poly_gate_skip, poly_gate_skip_by_src);
            self.static_frd_quad_logged_debug = true;
        }
    }

    /// Round550 debug-only `NFS4_FRD_QUAD_BACKFACE_CULL=1`: conservative
    /// main-view (view_idx=0, mode=0) version of retail sub_434690 for raw
    /// static FRD quads. raw texflags 0x8000 bypasses winding; any vertex that
    /// is non-finite/outside the viewport or has rhw<=0 is treated like the
    /// retail vertex+20 validity-flag bypass and kept for CPU clip. Only
    /// fully-inside unflagged quads with both retail-oriented child areas <=0
    /// are culled. Exact runtime byte+20 guard-band thresholds remain a p1
    /// validation target, so this is diagnostic-only (default off).
    pub(crate) fn debug_apply_static_frd_quad_backface_filter(&mut self, width: f32, height: f32) {
        if !self.static_frd_quad_filter_debug || self.static_frd_quad_debug.is_empty() {
            return;
        }
        if self.static_frd_quad_exact_debug {
            self.debug_apply_static_frd_quad_exact_main(width, height);
            return;
        }
        let mut cull_vertices = std::collections::HashSet::new();
        let mut tested = 0usize;
        let mut bypass_flags = 0usize;
        let mut bypass_guard = 0usize;
        let mut culled = 0usize;
        for q in &self.static_frd_quad_debug {
            if q.object_origin {
                continue;
            }
            if q.texflags & 0x8000 != 0 {
                bypass_flags += 1;
                continue;
            }
            let base = q.vertex_base;
            let mut safe = true;
            for v in base..base + 4 {
                let p = self.rvx[v as usize];
                if !p.x.is_finite()
                    || !p.y.is_finite()
                    || !p.rhw.is_finite()
                    || p.rhw <= 0.0
                    || p.x < 0.0
                    || p.x > width
                    || p.y < 0.0
                    || p.y > height
                {
                    safe = false;
                    break;
                }
            }
            if !safe {
                bypass_guard += 1;
                continue;
            }
            tested += 1;
            let tri = [[base + 1, base, base + 3], [base + 1, base + 3, base + 2]];
            let area = |t: [u32; 3]| {
                let a = self.rvx[t[0] as usize];
                let b = self.rvx[t[1] as usize];
                let c = self.rvx[t[2] as usize];
                (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)
            };
            let a1 = area(tri[0]);
            let a2 = area(tri[1]);
            // Main view mode is 0; retail cross boolean is false for a
            // positive or zero-area child, and false == mode accepts it.
            if a1 >= 0.0 || a2 >= 0.0 {
                continue;
            }
            culled += 1;
            for v in base..base + 4 {
                cull_vertices.insert(v);
            }
        }
        let mut union_cull = cull_vertices.clone();
        union_cull.extend(self.global_horizon_cull_vertices_debug.iter().copied());
        for (&bi, original) in &self.static_frd_quad_original_indices_debug {
            let filtered: Vec<u32> = original
                .chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| union_cull.contains(v)))
                .flatten()
                .copied()
                .collect();
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                batch.indices = filtered;
            }
        }
        if !self.static_frd_quad_logged_debug {
            log::info!(
                "static FRD quad backface diagnostic: {} quads, tested={} culled_polys={} culled_orig_tris={} bypass_texflags8000={} bypass_vertex_guard={}",
                self.static_frd_quad_debug.len(), tested, culled, cull_vertices.len() / 4 * 2, bypass_flags, bypass_guard
            );
            self.static_frd_quad_logged_debug = true;
        }
    }
}
