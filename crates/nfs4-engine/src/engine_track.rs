use super::*;

impl Engine {
    /// Release every texture that a track (re)load replaces.
    ///
    /// `Texture` is a copy handle, not RAII: overwriting `self.textures` or
    /// clearing the sky / retail-HUD / journal blocks without `free_texture`
    /// leaks the Vulkan image + slot. Front-end textures (`menu_atlas`,
    /// `menu_background`, `frontend_art`) intentionally survive a track load;
    /// `load_hud` frees the previous `hud` itself.
    fn release_track_textures(&mut self) {
        let map: Vec<Texture> = self.textures.values().copied().collect();
        for tex in map {
            self.thrash.free_texture(tex);
        }
        self.textures.clear();
        let mut freed: Vec<Texture> = Vec::new();
        freed.extend(
            [
                self.sky.take(),
                self.start_light_atlas.take(),
                self.start_light_glow.take(),
                self.retail_hud_font.take(),
                self.retail_hud_atlas.take(),
                self.retail_hud_markers.take(),
                self.glow_texture.take(),
                self.cloud_texture.take(),
                self.sky_cloud_texture.take(),
                self.panorama_texture.take(),
                self.journal_ovr_tex.take(),
                self.journal_ovr125_tex.take(),
            ]
            .into_iter()
            .flatten(),
        );
        freed.extend(self.retail_hud_mirror_tex.drain(..).flatten());
        freed.extend(self.retail_owncar_tex_451.drain(..).flatten());
        freed.extend(self.retail_owncar_tex_640.drain(..).flatten());
        freed.extend(self.retail_rival_tex_640.drain(..).flatten());
        freed.extend(self.sky_pano_textures.drain(..));
        freed.extend(self.journal_pano.drain(..));
        freed.extend(self.journal_trf_tex.drain(..));
        freed.extend(self.dial_art.values().copied());
        self.dial_art.clear();
        // Standard gold_state replay textures (only set when NFS4_GOLD_STATE_DIR
        // is active) are replaced at the end of load_track as well.
        if let Some(gold) = self.gold_state.take() {
            freed.extend(gold.owncar_texs.into_iter().flatten());
            freed.extend(gold.rivals_texs.into_iter().flatten());
            freed.extend(gold.mirror_texs.into_iter().flatten());
        }
        for tex in freed {
            self.thrash.free_texture(tex);
        }
    }

    /// Replace the demo scene with a real track loaded from the retail data.
    pub fn load_track(&mut self, data: &GameData, name: &str) -> Result<()> {
        self.track_data = Some(data.clone());
        let mut assets = nfs4_assets::track::load(data, name)?;
        // Only after the new assets decoded: a failed load keeps the previous
        // track and its images intact. The new set is uploaded below.
        self.release_track_textures();
        // Round564: debug-only sector allowed-set also removes procedural
        // object-billboard batches whose source block is not in the captured
        // retail 437770 traversal union. Only batches carrying block
        // provenance are affected; unset env does nothing.
        if let Ok(v) = std::env::var("NFS4_FRD_SECTOR_VISIBLE_SET") {
            let low = v.trim().to_ascii_lowercase();
            let allowed: Option<std::collections::HashSet<u16>> = match low.as_str() {
                "union" | "1" | "true" | "all" => Some((0u16..=7).chain(130..=135).collect()),
                "view0" | "main" => Some((0u16..=7).chain([133, 134, 135]).collect()),
                "view1" | "mirror" => Some([130u16, 131, 132, 133].into_iter().collect()),
                "none" | "0" | "false" | "" => None,
                _ => Some(
                    low.split(',')
                        .filter_map(|x| x.trim().parse::<u16>().ok())
                        .collect(),
                ),
            };
            if let Some(a) = allowed {
                let before = assets.mesh.batches.len();
                assets.mesh.batches.retain(|b| match b.object_block_idx {
                    Some(bl) => a.contains(&bl),
                    None => true,
                });
                let dropped = before - assets.mesh.batches.len();
                if dropped > 0 {
                    log::info!("FRD sector visible-set object billboards: dropped {} denied-block batches ({} remain)", dropped, assets.mesh.batches.len());
                }
            }
        }
        let mut textures = HashMap::new();
        let key_foliage = std::env::var("NFS4_FOLIAGE_KEY").is_ok();
        let contrast_prefixes: Vec<String> = std::env::var("NFS4_TEX_CONTRAST_PREFIXES")
            .unwrap_or_else(|_| "GR".to_string())
            .split(',')
            .map(|s| s.trim().to_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        for (i, image) in assets.fsh.images.iter().enumerate() {
            if let Some(img) = image {
                // Retail tree/foliage sheets carry a black background that the
                // game colour-keys away; replicate that so cards cut out.
                let keyed;
                let pixels = if key_foliage && is_foliage_name(&img.name) {
                    let mut px = img.rgba.clone();
                    for p in px.as_chunks_mut::<4>().0 {
                        if p[0] < 12 && p[1] < 12 && p[2] < 12 {
                            p[3] = 0;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if let Some(kg) = self
                    .tex_gain_map
                    .clone()
                    .or_else(|| std::env::var("NFS4_TEX_GAIN_MAP").ok())
                    .and_then(|spec| {
                        // "PREFIX=r,g,b;PREFIX2=1.2" - one slot per material family,
                        // so several families can be corrected at once (the single
                        // NFS4_TEX_GAIN slot can only serve one).
                        spec.split(';').find_map(|item| {
                            let (prefix, value) = item.split_once('=')?;
                            if !img.name.starts_with(prefix.trim()) {
                                return None;
                            }
                            let p: Vec<f32> = value
                                .split(',')
                                .filter_map(|x| x.trim().parse().ok())
                                .collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                    })
                {
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    // Contrast used to live in its own `else if` below, where a
                    // configured tex_gain_map always shadowed it - so texture_contrast
                    // silently did nothing. Apply it in the same pass instead.
                    if let Some(k) = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                    {
                        if contrast_prefixes
                            .iter()
                            .any(|p| img.name.starts_with(p.as_str()))
                        {
                            for c in px.chunks_mut(4).flat_map(|chunk| chunk[..3].iter_mut()) {
                                *c = ((*c as f32 - 128.0) * k + 128.0).clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_GAIN").is_ok()
                    && std::env::var("NFS4_TEX_GAIN_PREFIXES")
                        .unwrap_or_else(|_| "WEL".to_string())
                        .split(',')
                        .any(|p| img.name.starts_with(p.trim()))
                {
                    // Accept a scalar or "r,g,b" so a material family can be
                    // tinted, not just brightened.
                    let kg: [f32; 3] = std::env::var("NFS4_TEX_GAIN")
                        .ok()
                        .and_then(|v| {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                        .unwrap_or([1.15, 1.15, 1.15]);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_CONTRAST").is_ok()
                    && contrast_prefixes
                        .iter()
                        .any(|p| img.name.starts_with(p.as_str()))
                {
                    // The legacy 0.68 output gamma compresses mid-tone contrast, so
                    // the grass reads flatter than the reference; restore it at
                    // upload time for the ground textures only.
                    let k: f32 = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.2);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for c in chunk.iter_mut().take(3) {
                            let v = (*c as f32 - 128.0) * k + 128.0;
                            *c = v.clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else {
                    &img.rgba
                };
                match self.thrash.alloc_texture(img.width, img.height, pixels) {
                    Ok(tex) => {
                        textures.insert(format!("tr:{i}"), tex);
                    }
                    Err(e) => log::warn!("texture {i} upload failed: {e}"),
                }
            }
        }
        log::info!(
            "uploaded {} of {} track textures",
            textures.len(),
            assets.fsh.len()
        );

        // Round 309: journal slots 1/7/11 are runtime-generated marking
        // textures (no FSH match); rebuild them from the journal pixel RLE.
        for t in retail_markings::textures() {
            match self.thrash.alloc_texture(t.width, t.height, &t.rgba) {
                Ok(tex) => {
                    textures.insert(t.key.to_string(), tex);
                }
                Err(e) => log::warn!("retail marking texture {} upload failed: {e}", t.key),
            }
        }

        if self.glow_texture.is_none() {
            if let Ok(bytes) = data.read("DATA/FEART/MMNU.QFS") {
                if let Ok(raw) = nfs4_vfs::decompress_qfs(&bytes) {
                    if let Ok(fsh) = nfs4_assets::fsh::parse(&raw) {
                        if let Some(img) = fsh
                            .images
                            .iter()
                            .flatten()
                            .find(|i| i.name.eq_ignore_ascii_case("plag"))
                        {
                            if let Ok(tex) =
                                self.thrash.alloc_texture(img.width, img.height, &img.rgba)
                            {
                                self.glow_texture = Some(tex);
                            }
                        }
                    }
                }
            }
        }
        let mut mesh = Mesh::default();
        mesh.vertices = assets
            .mesh
            .vertices
            .iter()
            .map(|v| SceneVertex {
                position: glam::Vec3::from_array(v.position),
                normal: glam::Vec3::from_array(v.normal),
                uv: v.uv,
                color: v.color,
                billboard: v.billboard.map(|b| crate::scene::Billboard {
                    center: glam::Vec3::from_array(b.center),
                    half_w: b.half_w,
                    half_h: b.half_h,
                    corner: b.corner,
                    yaw: b.yaw,
                    retail_local: b.retail_local,
                    retail_origin: b.retail_origin,
                }),
                unlit: v.unlit,
                retail_object_local: v.retail_object_local,
                retail_object_origin: v.retail_object_origin,
                retail_shadow_view: false,
            })
            .collect();
        // Round 655: carry the per-vertex block/chunk provenance of ordinary
        // FRD block polygons into the runtime scene Mesh.
        mesh.static_poly_sources = assets.mesh.static_poly_sources.clone();
        if std::env::var("NFS4_BILLBOARD_NEAR").is_ok() {
            let cam = self.camera.position;
            let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, self.camera.yaw.cos());
            let (mut within, mut ahead, mut near) = (0, 0, f32::MAX);
            for v in mesh.vertices.iter().filter(|v| v.billboard.is_some()) {
                let d = (v.position - cam).length();
                if d < 300.0 {
                    within += 1;
                    if (v.position - cam).normalize_or_zero().dot(fwd) > 0.3 {
                        ahead += 1;
                    }
                    if d < near {
                        near = d;
                    }
                }
            }
            log::info!("billboards: {within} within 300 m, {ahead} in front, nearest {near:.1} m");
        }
        if std::env::var("NFS4_BILLBOARD_COUNT").is_ok() {
            let n = mesh
                .vertices
                .iter()
                .filter(|v| v.billboard.is_some())
                .count();
            log::info!("billboard vertices: {} of {}", n, mesh.vertices.len());
        }
        mesh.batches = assets
            .mesh
            .batches
            .iter()
            .map(|b| Batch {
                texture: format!("tr:{}", b.texture),
                indices: b.indices.clone(),
                decal: b.decal,
                alpha_test: b.alpha_test,
                center: glam::Vec3::from_array(b.center),
                lod: b.lod,
                overlay: b.overlay,
                no_cull: false,
                object_billboard: b.object_billboard,
                object_block_idx: b.object_block_idx,
                anim: b.anim,
            })
            .collect();
        // Round 308: the pairfinal journal has ZERO draws with texture slot
        // 188, whose 32x32 content matches HILLS FSH147 WEL4 (mean abs diff
        // 2.93 vs 32x32 journal slots; next best > 18).  The retail frame
        // therefore submits no WEL4 at all: the procedural ZR01 road replaces
        // the FRD WEL4 road polygons.  Keep the FRD mesh but drop WEL4 so it
        // cannot sit a few 1e-5 in screen z in front of the ZR01 ribbon.
        mesh.batches.retain(|b| {
            let name = b
                .texture
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| assets.texture_names.get(i))
                .map(String::as_str)
                .unwrap_or("");
            // Round 308b: the engine-internal "white" batch is the old
            // add_road_markings placeholder (single white texture + coloured
            // quads).  The journal has no such layer; its procedural markings
            // are separate textures (slot 7 centre 0..0.5 m; slot 1 both edge
            // strips 4.12..4.62 / 4.61..5.11 m).  Without that layer the old
            // white quads covered journal ZR01 at 3 worst points (z 0.052).
            name != "WEL4" && b.texture != "white"
        });

        let roof_points = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        self.spline = Some(Arc::new(Spline::from_vroad(&assets.vroad)));
        if std::env::var("NFS4_SPLINE_BOUNDS").is_ok() {
            let sp = self.spline.as_ref().unwrap();
            let (mut mn, mut mx) = (glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));
            for (p, _, _) in &sp.pts {
                mn = mn.min(*p);
                mx = mx.max(*p);
            }
            log::info!(
                "spline bounds min {:?} max {:?} total {:.1}",
                mn,
                mx,
                sp.total()
            );
            let mut text = String::from("[");
            for (i, (p, _, _)) in sp.pts.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                text.push_str(&format!("[{:.3},{:.3},{:.3}]", p.x, p.y, p.z));
            }
            text.push(']');
            let _ = std::fs::write("build/spline_world.json", text);
            log::info!("wrote build/spline_world.json ({} points)", sp.pts.len());
        }
        self.vroad_pts = assets
            .vroad
            .iter()
            .map(|v| glam::Vec3::new(v.ref_pt[0], v.ref_pt[1], v.ref_pt[2]))
            .collect();
        if let Some(start) = assets.vroad.first() {
            self.track_start = Some((
                glam::Vec3::from_array(start.ref_pt),
                glam::Vec3::from_array(start.forward),
            ));
            let f = glam::Vec3::from_array(start.forward);
            let pos =
                glam::Vec3::from_array(start.ref_pt) + glam::Vec3::from_array(start.normal) * 1.2;
            self.camera.position = pos;
            self.camera.yaw = f.x.atan2(-f.z);
            self.camera.pitch = f.y.clamp(-1.0, 1.0).asin();
        }
        let layout = self.hud_layout.clone();
        self.load_hud(data, &layout);
        let mut marks = Mesh::default();
        let min_arc = std::env::var("NFS4_MARK_START")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0f32);
        let max_arc = std::env::var("NFS4_MARK_END")
            .ok()
            .and_then(|v| v.parse().ok())
            // HILLS (and several long tracks) have the start grid beyond
            // 4000 m of cumulative VROAD arc: state_bridge_grid start_s is
            // 4908.15 while total HILLS arc is ~5018. The old 4000 default
            // silently excluded the start grid from generated ribbons/markings.
            .unwrap_or(f32::MAX);
        // Round 669: (quad provenance for the FRD chunk-6 marking path; the
        // vertex bases are made absolute when `marks` is merged into `mesh`).
        let mut frd_marking_quads: Vec<nfs4_assets::track::StaticFrdQuadDebug> = Vec::new();
        let mut frd_markings_active = false;
        if std::env::var("NFS4_NO_MARKINGS").is_err() {
            let mut road_pts: Vec<[f32; 3]> = Vec::new();
            for b in &mesh.batches {
                let name = assets
                    .texture_names
                    .get(
                        b.texture
                            .strip_prefix("tr:")
                            .and_then(|n| n.parse::<usize>().ok())
                            .unwrap_or(usize::MAX),
                    )
                    .map(String::as_str)
                    .unwrap_or("");
                if name.starts_with("WEL") || name.starts_with("ZR") {
                    for &i in b.indices.iter().step_by(3) {
                        if let Some(v) = mesh.vertices.get(i as usize) {
                            road_pts.push(v.position.to_array());
                        }
                    }
                }
            }
            // Round 669: HILLS reads the chunk-6 tex2048/2054 marking polygons
            // straight from TR.FRD exactly like retail sub_434690(layer=6).
            // Other tracks / `NFS4_FRD_MARKINGS=0` keep the fitted build_lines.
            let frd_layers =
                if hills_frd_markings_enabled(&assets.vroad) && !assets.marking_polys.is_empty() {
                    frd_markings_active = true;
                    Some(retail_markings::build_frd_lines(&assets.marking_polys))
                } else {
                    None
                };
            let (mut edge_layer, mut center_layer) = match &frd_layers {
                Some(l) => (l.edges.clone(), l.center.clone()),
                None => retail_markings::build_lines(&assets.vroad),
            };
            if let Some(l) = &frd_layers {
                // Round 700: retail submits each VRoad row of a block as
                // [centre quad, edge quads] (slot7 then slot1) instead of one
                // merged layer per texture.  Build one batch per (block, row,
                // layer) so the per-frame block order can interleave them.
                let rows = build_frd_marking_rows(l, &assets.marking_polys);
                let (mut n_edge, mut n_center) = (0usize, 0usize);
                for (is_center, layer, srcs) in &rows {
                    let base = marks.vertices.len() as u32;
                    for (q, &pi) in srcs.iter().enumerate() {
                        frd_marking_quads.push(nfs4_assets::track::StaticFrdQuadDebug::marking(
                            &assets.marking_polys[pi],
                            base + (q as u32) * 4,
                        ));
                    }
                    if *is_center {
                        add_marking_layer(&mut marks, layer, retail_markings::CENTER_TEXTURE);
                        n_center += srcs.len();
                    } else {
                        add_marking_layer(&mut marks, layer, retail_markings::EDGE_TEXTURE);
                        n_edge += srcs.len();
                    }
                }
                log::info!(
                    "marking FRD chunk6: {} edge + {} centre quads (raw tex2048/2054, {} retained; {} block rows)",
                    n_edge, n_center, assets.marking_polys.len(), rows.len()
                );
            } else {
                // Round 318: retail lane-line colours are the FRD block.shading
                // values of the lane-polygon vertices (journal clean slot1 646/646
                // and slot7 324/324 exact, <=1.5 mm).  Recover them by position;
                // unmatched vertices keep the opaque-white fallback.
                let marking_shaded =
                    retail_markings::apply_frd_shading(&mut edge_layer, &assets.mesh.frd_shading)
                        + retail_markings::apply_frd_shading(
                            &mut center_layer,
                            &assets.mesh.frd_shading,
                        );
                log::info!(
                    "marking FRD shading: {marking_shaded}/{} verts matched",
                    edge_layer.vertices.len() + center_layer.vertices.len()
                );
                add_marking_layer(&mut marks, &edge_layer, retail_markings::EDGE_TEXTURE);
                add_marking_layer(&mut marks, &center_layer, retail_markings::CENTER_TEXTURE);
            }
            if let Some(idx) = assets
                .fsh
                .images
                .iter()
                .enumerate()
                .find(|(_, img)| img.is_some())
                .map(|(i, _)| i)
                .filter(|_| {
                    self.track_texture_names
                        .iter()
                        .any(|n| n == "WEL4" || n == "WEL2")
                })
            {
                let _ = idx;
            }
            // Only fill spline spans that have no WEL road polygons of their own.
            let mut covered = vec![false; assets.vroad.len()];
            {
                let mut buckets: std::collections::HashMap<(i32, i32), Vec<[f32; 3]>> =
                    std::collections::HashMap::new();
                for b in &assets.mesh.batches {
                    let name = assets
                        .texture_names
                        .get(b.texture as usize)
                        .map(String::as_str)
                        .unwrap_or("");
                    if !name.starts_with("WEL") {
                        continue;
                    }
                    for &i in &b.indices {
                        if let Some(v) = assets.mesh.vertices.get(i as usize) {
                            let key = (
                                (v.position[0] / 8.0).floor() as i32,
                                (v.position[2] / 8.0).floor() as i32,
                            );
                            buckets.entry(key).or_default().push(v.position);
                        }
                    }
                }
                for (i, vr) in assets.vroad.iter().enumerate() {
                    let key = (
                        (vr.ref_pt[0] / 8.0).floor() as i32,
                        (vr.ref_pt[2] / 8.0).floor() as i32,
                    );
                    'outer: for dx in -1..=1 {
                        for dz in -1..=1 {
                            if let Some(list) = buckets.get(&(key.0 + dx, key.1 + dz)) {
                                for p in list {
                                    let d = (p[0] - vr.ref_pt[0]).powi(2)
                                        + (p[2] - vr.ref_pt[2]).powi(2);
                                    if d < 81.0 {
                                        covered[i] = true;
                                        break 'outer;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let wel_index = assets
                .texture_names
                .iter()
                .position(|n| n == "WEL4" || n == "WEL2");
            let before = marks.vertices.len();
            let _ = wel_index;
            {
                let mut ranges = Vec::new();
                let mut start: Option<usize> = None;
                for (i, c) in covered.iter().enumerate() {
                    if !*c && start.is_none() {
                        start = Some(i);
                    } else if *c {
                        if let Some(s) = start.take() {
                            if i - s >= 5 {
                                ranges.push((s, i));
                            }
                        }
                    }
                }
                if let Some(s) = start {
                    ranges.push((s, covered.len()));
                }
                log::info!("uncovered road ranges: {ranges:?}");
            }
            let total = covered.len().saturating_sub(1).max(1);
            let gaps = covered.iter().skip(1).filter(|c| !**c).count();
            log::info!(
                "road surface coverage: {:.1}% covered, {:.1}% filled by ribbon",
                100.0 * (total - gaps) as f32 / total as f32,
                100.0 * gaps as f32 / total as f32
            );
            add_road_surface(
                &mut marks,
                &assets.vroad,
                &road_pts,
                min_arc,
                max_arc,
                &covered,
                // pairfinal journal texture192 matches FSH151 ZR01 (uniform
                // +2/+3 brightness); FRD texture151 has only four polygons
                // while the journal has 171 procedural ZR01 draws. The old
                // missing "white" placeholder left this ribbon invisible.
                "tr:151",
                &roof_points,
                &assets.mesh.frd_shading,
            );
            log::info!(
                "road surface ribbon: +{} verts",
                marks.vertices.len() - before
            );
        }
        if !marks.vertices.is_empty() {
            let shift = mesh.vertices.len() as u32;
            // Round 669: register the FRD chunk-6 marking quads in the same
            // static FRD quad list as ordinary block polygons.  Their block
            // index drives the 437770 sector/chunk gate and the sub_434690
            // exact selector (1/w <= 500, byte-20 flags, winding).
            for q in &mut frd_marking_quads {
                q.vertex_base += shift;
            }
            assets
                .mesh
                .static_frd_quads
                .extend(frd_marking_quads.drain(..));
            log::info!(
                "road markings: {} verts {} batches (arc {min_arc}..{max_arc})",
                marks.vertices.len(),
                marks.batches.len()
            );
            for b in &mut marks.batches {
                for i in &mut b.indices {
                    *i += shift;
                }
            }
            // Round322: the journal draws the ZR01 road ribbon BEFORE the
            // slot1/slot7 markings (e.g. draws 1176..1189 ZR01, then
            // 1190..1211 slot7/slot1).  `marks` is built as [slot1, slot7,
            // ZR01, ...], and the markings have Z_WRITE=0 (key106=0), so a
            // later ZR01 batch overwrote their blended colour on the road.
            // Moving the road surface ahead restores the retail painter's
            // order; slots 1/7 then blend on top of ZR01 exactly as journal.
            if let Some(pos) = marks.batches.iter().position(|b| b.texture == "tr:151") {
                let road = marks.batches.remove(pos);
                marks.batches.insert(0, road);
            }
            mesh.vertices.extend(marks.vertices);
            mesh.batches.extend(marks.batches);
            // The old add_road_markings batch is the engine-internal "white"
            // placeholder: no journal layer uses it (retail markings are the
            // slot-7 centre / slot-1 edge procedural quads, see retail_road).
            mesh.batches.retain(|b| b.texture != "white");
        }
        self.track_texture_names = assets.texture_names.clone();
        self.tunnel_roof = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        if std::env::var("NFS4_TUNNEL_ROOFS").is_ok() {
            log::info!("tunnel roofs: {} points", self.tunnel_roof.len());
            for p in self.tunnel_roof.iter().take(12) {
                log::info!("  roof at {:?}", p);
            }
        }
        self.tunnel_lights = tunnel_light_positions(&assets.vroad, &self.tunnel_roof);
        log::info!("tunnel lights: {}", self.tunnel_lights.len());
        {
            // Log contiguous tunnel arc ranges (same test as inside_tunnel).
            let mut arc = 0.0f32;
            let mut start: Option<f32> = None;
            let mut prev = glam::Vec3::ZERO;
            for (i, v) in assets.vroad.iter().enumerate() {
                let p = glam::Vec3::from_array(v.ref_pt);
                if i > 0 {
                    arc += (p - prev).length();
                }
                prev = p;
                let roofed = self.tunnel_roof.iter().any(|r| {
                    (r.x - p.x).abs() < 18.0 && (r.z - p.z).abs() < 18.0 && r.y > p.y + 1.5
                });
                match (roofed, start) {
                    (true, None) => start = Some(arc),
                    (false, Some(s0)) => {
                        log::info!("tunnel range {s0:.0}..{arc:.0} m");
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(s0) = start {
                log::info!("tunnel range {s0:.0}..{arc:.0} m");
            }
        }
        {
            let mut missing: Vec<&str> = Vec::new();
            for b in &mesh.batches {
                if !textures.contains_key(&b.texture) {
                    missing.push(&b.texture);
                }
            }
            if !missing.is_empty() {
                missing.sort();
                missing.dedup();
                log::warn!(
                    "track {}: {} batches with missing textures: {:?}",
                    name,
                    missing.len(),
                    &missing[..missing.len().min(12)]
                );
            }
        }
        if std::env::var("NFS4_OVERLAY_STATS").is_ok() {
            let mut ov: std::collections::HashMap<String, (usize, usize)> =
                std::collections::HashMap::new();
            for b in mesh.batches.iter().filter(|b| b.overlay) {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                let e = ov.entry(name).or_insert((0, 0));
                e.0 += 1;
                e.1 += b.indices.len() / 3;
            }
            let mut v: Vec<_> = ov.into_iter().collect();
            v.sort_by_key(|(_, (_, t))| std::cmp::Reverse(*t));
            for (name, (n, t)) in v.iter().take(10) {
                log::info!("overlay {name}: {n} batches {t} tris");
            }
        }
        if let Ok(prefix) = std::env::var("NFS4_DUMP_BATCHES") {
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_default();
                if name.starts_with(&prefix) {
                    log::info!(
                        "batch {name} center {:.1},{:.1},{:.1} tris {} overlay {} lod {}",
                        b.center.x,
                        b.center.y,
                        b.center.z,
                        b.indices.len() / 3,
                        b.overlay,
                        b.lod
                    );
                }
            }
        }
        if std::env::var("NFS4_TEX_SUMMARY").is_ok() {
            let mut counts: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                *counts.entry(name).or_default() += b.indices.len() / 3;
            }
            let mut v: Vec<(String, usize)> = counts.into_iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            for (name, tris) in v.iter().take(24) {
                log::info!("tex summary {name}: {tris} tris");
            }
        }
        self.dial_art.clear();
        if let Ok(art) = nfs4_assets::hud::load_dial_art(data) {
            for (name, img) in art {
                if img.width == 0 || img.height == 0 {
                    continue;
                }
                // A contrast curve about mid-grey was tried to lift the sheets'
                // dim ticks towards the reference's white ring; even at 1.6 the
                // region gains no pixel above 200, so the sheet's maximum is simply
                // too low and the effect only costs (+0.15 on the frame).
                if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                    self.dial_art.insert(name, tex);
                }
            }
            log::info!("dial art: {} sheets from HUD98.QFS", self.dial_art.len());
        }
        // Memory-journal start-light atlas probe: the retail frame's last nine
        // draws use slot 219 (256x256) with explicit UVs/geometry from NFS4JSTR.
        // The atlas is the stage-1 `journal_extract` RGBA PNG; without it the
        // countdown keeps the old numeric fallback.
        self.start_light_atlas = None;
        if let Ok(path) = std::env::var("NFS4_START_LIGHT_ATLAS") {
            match load_rgba_png(std::path::Path::new(&path)) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_atlas = Some(tex);
                        log::info!("start-light atlas: {w}x{h} from {path}");
                    }
                    Err(err) => log::warn!("start-light atlas upload failed: {err:#}"),
                },
                Err(err) => log::warn!("start-light atlas {path}: {err:#}"),
            }
        }
        // Journal draw 7403: red glow quad (x=1386..1710, y=612..936 in the
        // 2880-wide HUD-fit area), vertex colour 0xa0ff0000, uv 0..1, texture
        // slot 21 (32x32 radial star, stage-1 extract).
        self.start_light_glow = None;
        if let Ok(path) = std::env::var("NFS4_START_LIGHT_GLOW") {
            match load_rgba_png(std::path::Path::new(&path)) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_glow = Some(tex);
                        log::info!("start-light glow: {w}x{h} from {path}");
                    }
                    Err(err) => log::warn!("start-light glow upload failed: {err:#}"),
                },
                Err(err) => log::warn!("start-light glow {path}: {err:#}"),
            }
        }
        // Default (no journal-shadow path): compose the atlas/glow from the
        // game's own HUD98.QFS + SFX.FSH data (sub_4CEB30 / sub_4CEAC0).  The
        // start-light UV region and glow are exact against journal slot 219/21.
        if self.start_light_atlas.is_none() {
            if let Some((w, h, rgba)) = retail_hud_atlas_base(data) {
                match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_atlas = Some(tex);
                        log::info!("start-light atlas: {w}x{h} from HUD98.QFS 4444 (sub_4CEB30)");
                    }
                    Err(err) => log::warn!("HUD98 start-light atlas upload failed: {err:#}"),
                }
            }
        }
        if self.start_light_glow.is_none() {
            if let Some((w, h, rgba)) = retail_hud_glow(data) {
                match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_glow = Some(tex);
                        log::info!("start-light glow: {w}x{h} from SFX.FSH glw3");
                    }
                    Err(err) => log::warn!("SFX glw3 glow upload failed: {err:#}"),
                }
            }
        }
        // Round319: real retail main-HUD textures from the stage-1 memory
        // shadows.  slot0 = 256x256 glyph atlas, slot219 = 256x256 HUD atlas
        // (also reused for the start lights/bezel), slot217 = 32x32 marker.
        // With these loaded the engine selects the compiled retail-HUD-main
        // draw table (`draw_retail_hud_main`, draws 6989..7209) instead of the
        // old HUD.QFS/FFN640 approximate HUD while the countdown is active.
        self.retail_hud_font = None;
        self.retail_hud_atlas = None;
        self.retail_hud_markers = None;
        if let Some(dir) = retail_hud_texture_dir() {
            self.retail_hud_atlas =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0219_256x256.png"));
            self.retail_hud_font =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0000_256x256.png"));
            self.retail_hud_markers =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0217_32x32.png"));
            if let Some(atlas) = self.retail_hud_atlas {
                // The shadow slot219 is byte-exact the retail HUD atlas: use it
                // for the start lights / mirror bezel too (same FNV as journal).
                self.start_light_atlas = Some(atlas);
                log::info!(
                    "retail HUD main textures: atlas=yes font={} marker={} ({})",
                    self.retail_hud_font.is_some(),
                    self.retail_hud_markers.is_some(),
                    dir.display()
                );
            }
        }
        // Round320: compiled mirror snapshot textures (draws 7210..7393:
        // sky 42 + scene 136 + tail 4 + bezel 2).  Load the stage-1 shadow
        // PNGs for every referenced slot; index 0 is None.
        self.retail_hud_mirror_tex.clear();
        if let Some(dir) = retail_hud_texture_dir() {
            let mut texs: Vec<Option<Texture>> =
                Vec::with_capacity(retail_hud_mirror_data::TEXTURE_COUNT + 1);
            texs.push(None);
            let mut ok = true;
            for f in retail_hud_mirror_data::TEXTURE_FILES {
                if let Some(t) = alloc_png_texture(&mut self.thrash, &dir.join(f)) {
                    texs.push(Some(t));
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && texs.len() == retail_hud_mirror_data::TEXTURE_COUNT + 1 {
                self.retail_hud_mirror_tex = texs;
                log::info!(
                    "retail HUD mirror snapshot: {} textures",
                    retail_hud_mirror_data::TEXTURE_COUNT
                );
            } else {
                self.retail_hud_mirror_tex.clear();
            }
        }
        // Round728: R725 same-run own-car pass textures (RDC-dumped PNGs in
        // build/recon/round728/analysis, same lookup as the mirror snapshot).
        self.retail_owncar_tex_451.clear();
        self.retail_owncar_tex_640.clear();
        if let Some(dir) = retail_owncar_texture_dir() {
            for (tick, files) in [
                ("451", &retail_owncar_r725_data::TEX_FILES_451[..]),
                ("640", &retail_owncar_r725_data::TEX_FILES_640[..]),
            ] {
                let mut texs: Vec<Option<Texture>> = vec![None];
                let mut ok = true;
                for f in files {
                    match alloc_png_texture_raw(&mut self.thrash, &dir.join(f)) {
                        Some(t) => texs.push(Some(t)),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    if tick == "451" {
                        self.retail_owncar_tex_451 = texs;
                    } else {
                        self.retail_owncar_tex_640 = texs;
                    }
                    log::info!(
                        "retail own-car R725 replay textures {}: {} loaded",
                        tick,
                        files.len()
                    );
                } else {
                    log::warn!(
                        "retail own-car R725 replay textures {}: missing from {}",
                        tick,
                        dir.display()
                    );
                }
            }
        }
        // Round729: R725 same-run tick640 rival cluster textures (7 body pages
        // + shared reflection map / plate atlas / shadow blob, RDC-dumped).
        self.retail_rival_tex_640.clear();
        if let Some(dir) = retail_rival_texture_dir() {
            let mut texs: Vec<Option<Texture>> = vec![None];
            let mut ok = true;
            for f in retail_rival_r725_data::RIVAL_TEX_FILES_640 {
                match alloc_png_texture_raw(&mut self.thrash, &dir.join(f)) {
                    Some(t) => texs.push(Some(t)),
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                self.retail_rival_tex_640 = texs;
                log::info!(
                    "retail rival R725 replay textures 640: {} loaded",
                    retail_rival_r725_data::RIVAL_TEX_FILES_640.len()
                );
            } else {
                log::warn!(
                    "retail rival R725 replay textures 640: missing from {}",
                    dir.display()
                );
            }
        }
        // Round736: prefer the standard gold_state directory (geometry JSON +
        // textures/*.fsh) over the baked R725 arrays and RDC PNG shadows.
        // `NFS4_GOLD_STATE_DIR` is set by nfs4-state-render for a standard
        // state tree; unset/invalid leaves `gold_state = None` (fallback).
        self.gold_state = self.load_gold_state_replay();
        // ------------------------------------------------------------------
        // Procedural roadside trees.
        //
        // HILLS ships full tree sheets (TRE1/TRE2/TRF1/TRF2) but its FRD never
        // references them, so the reference's treeline has no geometry to draw.
        // NFS4_TREES re-creates it from the game's own art along the spline; the
        // placement is generated, not parsed, and is off by default.
        // ------------------------------------------------------------------
        // Explicitly placed billboards ("TEXTURE:x,z,height;...") used to rebuild
        // silhouettes the reference has but the FRD does not: trees and the wooden
        // fence. The y comes from the nearest road sample so the base sits on the
        // ground.
        // 4 m grid of the tallest ground vertex, so placed billboards can sit on
        // the banks instead of on the road plane.
        let terrain_y: std::collections::HashMap<(i32, i32), f32> = {
            let mut terrain: std::collections::HashMap<(i32, i32), f32> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .map(String::as_str)
                    .unwrap_or("");
                if !(name.starts_with("GR")
                    || name.starts_with("WEL")
                    || name.starts_with("STR")
                    || name.starts_with("RCS"))
                {
                    continue;
                }
                for &vi in b.indices.iter().step_by(7) {
                    if let Some(v) = mesh.vertices.get(vi as usize) {
                        let k = (
                            (v.position.x / 4.0).floor() as i32,
                            (v.position.z / 4.0).floor() as i32,
                        );
                        let e = terrain.entry(k).or_insert(f32::MIN);
                        if v.position.y > *e {
                            *e = v.position.y;
                        }
                    }
                }
            }
            terrain
        };
        if let Ok(spec) = std::env::var("NFS4_TREES_AT") {
            let mut by_tex: std::collections::HashMap<
                String,
                (Vec<crate::scene::SceneVertex>, Vec<u32>),
            > = std::collections::HashMap::new();
            for item in spec.split(';').filter(|s| !s.trim().is_empty()) {
                let (tex_name, rest) = match item.split_once(':') {
                    Some((n, r)) => (n.trim().to_string(), r),
                    None => ("TRE1".to_string(), item),
                };
                let parts: Vec<f32> = rest
                    .split(',')
                    .filter_map(|x| x.trim().parse().ok())
                    .collect();
                if parts.len() < 3 {
                    continue;
                }
                let (tx, tz, h) = (parts[0], parts[1], parts[2]);
                // Optional fourth value: the card's width relative to its default
                // aspect. The reference's trees are not all the same shape, and a
                // separate width is cheaper to search than another height.
                let aspect = parts.get(3).copied().unwrap_or(1.0).clamp(0.3, 3.0);
                // Optional fifth value: metres to lift or sink the card without
                // changing its size, for trees whose base sits on a bank the
                // terrain grid does not resolve.
                let dy = parts.get(4).copied().unwrap_or(0.0).clamp(-30.0, 30.0);
                // Ground height: the terrain grid if it covers this spot (that side
                // of the road is a raised bank), otherwise the nearest road sample.
                let ground = terrain_y
                    .get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32))
                    .copied()
                    .unwrap_or_else(|| {
                        assets
                            .vroad
                            .iter()
                            .map(|v| {
                                let p = glam::Vec3::from_array(v.ref_pt);
                                ((p.x - tx).powi(2) + (p.z - tz).powi(2), p.y)
                            })
                            .fold((f32::MAX, 0.0f32), |a, b| if b.0 < a.0 { b } else { a })
                            .1
                    });
                if std::env::var("NFS4_TREES_DEBUG").is_ok() {
                    let grid =
                        terrain_y.get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32));
                    log::info!(
                        "tree at ({tx:.1},{tz:.1}) h{h} ground {ground:.2} grid {}",
                        grid.map(|v| format!("{v:.2}"))
                            .unwrap_or_else(|| "miss".into())
                    );
                }
                let p = glam::Vec3::new(tx, ground, tz);
                let entry = by_tex.entry(tex_name).or_default();
                let base = entry.0.len() as u32;
                for corner in 0..4u8 {
                    entry.0.push(crate::scene::SceneVertex {
                        position: p,
                        normal: glam::Vec3::Y,
                        uv: match corner {
                            0 => [0.0, 1.0],
                            1 => [1.0, 1.0],
                            2 => [1.0, 0.0],
                            _ => [0.0, 0.0],
                        },
                        color: 0xFFFF_FFFF,
                        billboard: Some(crate::scene::Billboard {
                            center: p + glam::Vec3::Y * (h * 0.5 + dy),
                            half_w: h * 0.42 * aspect,
                            half_h: h * 0.5,
                            corner,
                            yaw: 0.0,
                            retail_local: None,
                            retail_origin: None,
                        }),
                        unlit: false,
                        retail_object_local: None,
                        retail_object_origin: None,
                        retail_shadow_view: false,
                    });
                }
                entry
                    .1
                    .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            for (tex_name, (verts, idxs)) in by_tex {
                let Some(idx) = assets.texture_names.iter().position(|n| *n == tex_name) else {
                    continue;
                };
                if idxs.is_empty() {
                    continue;
                }
                let base = mesh.vertices.len() as u32;
                mesh.vertices.extend(verts);
                let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                mesh.batches.push(Batch {
                    texture: format!("tr:{idx}"),
                    indices: tri,
                    decal: false,
                    alpha_test: true,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: true,
                    object_billboard: false,
                    object_block_idx: None,
                    anim: None,
                });
            }
        }
        if let Ok(n_trees) = std::env::var("NFS4_TREES") {
            if let Some(idx) = assets
                .texture_names
                .iter()
                .position(|n| n == "TRE1" || n == "TRE2")
            {
                let step: usize = n_trees.parse().unwrap_or(6).max(1);
                let mut verts = Vec::new();
                let mut idxs = Vec::new();
                for (i, v) in assets.vroad.iter().enumerate().step_by(step) {
                    let c = glam::Vec3::from_array(v.ref_pt);
                    let r = glam::Vec3::from_array(v.right).normalize_or_zero();
                    // Alternate sides and alternate the two sheets so the line
                    // does not repeat identically.
                    for (side, off) in [(-1.0f32, 11.0f32), (1.0f32, 15.0f32)] {
                        let jitter = ((i * 37) % 9) as f32 - 4.0;
                        let p = c + r * (side * (off + jitter));
                        let h = 5.0 + ((i * 13) % 5) as f32 * 0.7;
                        let half_w = h * 0.42;
                        let base = verts.len() as u32;
                        for corner in 0..4u8 {
                            verts.push(crate::scene::SceneVertex {
                                position: p,
                                normal: glam::Vec3::Y,
                                // 0=BL, 1=BR, 2=TR, 3=TL: the texture's top row
                                // must land on the upper corners.
                                uv: match corner {
                                    0 => [0.0, 1.0],
                                    1 => [1.0, 1.0],
                                    2 => [1.0, 0.0],
                                    _ => [0.0, 0.0],
                                },
                                color: 0xFFFF_FFFF,
                                billboard: Some(crate::scene::Billboard {
                                    center: p + glam::Vec3::Y * (h * 0.5),
                                    half_w,
                                    half_h: h * 0.5,
                                    corner,
                                    yaw: 0.0,
                                    retail_local: None,
                                    retail_origin: None,
                                }),
                                unlit: false,
                                retail_object_local: None,
                                retail_object_origin: None,
                                retail_shadow_view: false,
                            });
                        }
                        idxs.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                }
                if !idxs.is_empty() {
                    let base = mesh.vertices.len() as u32;
                    let center = verts.iter().fold(glam::Vec3::ZERO, |a, v| a + v.position)
                        / verts.len().max(1) as f32;
                    mesh.vertices.extend(verts);
                    let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                    mesh.batches.push(Batch {
                        texture: format!("tr:{idx}"),
                        indices: tri,
                        decal: false,
                        alpha_test: true,
                        center,
                        lod: 0,
                        overlay: false,
                        // The batch spans the whole track, so a single centre would
                        // fall outside the cull distance and drop every tree.
                        no_cull: true,
                        object_billboard: false,
                        object_block_idx: None,
                        anim: None,
                    });
                }
            }
        }
        // Geometry-path lift (`render.geom_gain`): with the retail-correct gamma
        // and ambient the opaque surfaces come out about 1.6x darker than the
        // reference while the sky matches, so the lift belongs on the track
        // vertices rather than on a global gamma. Off by default; see
        // docs/VISUAL_GAPS.md R429 for the measurements.
        let k_geom = self.geom_gain;
        if (k_geom - 1.0).abs() > f32::EPSILON {
            let k = k_geom;
            for vert in mesh.vertices.iter_mut() {
                let ch = |sh: u32| -> u32 {
                    let c = ((vert.color >> sh) & 0xFF) as f32 * k;
                    (c.clamp(0.0, 255.0) as u32) << sh
                };
                vert.color = (vert.color & 0xFF00_0000) | ch(16) | ch(8) | ch(0);
            }
        }
        self.scene = mesh;
        self.frd_markings_active = frd_markings_active;
        // Round 654: keep the block-header inputs of the static-sector rule.
        self.sector_rule_blocks = assets
            .block_sector
            .iter()
            .map(|b| {
                let mut bbox = [0.0f32; 12];
                for (i, corner) in b.pt_bounding.iter().enumerate() {
                    bbox[i * 3..i * 3 + 3].copy_from_slice(corner);
                }
                Some(crate::sector::SectorBlockGeom {
                    centre: b.centre,
                    bbox,
                })
            })
            .collect();
        self.sector_rule_neighbours = assets
            .block_sector
            .iter()
            .map(|b| b.neighbours.clone())
            .collect();
        self.sector_rule_outcome = None;
        self.sector_rule_hidden_billboards.clear();
        self.sector_rule_logged = false;
        // Round653: the window is default-on for the HILLS VRoad array, the
        // only scope with journal + per-source numeric evidence (80 quads,
        // 360 m, lossless -361 tris in the stage-4 gate). Other tracks keep
        // the old full-loop default; `=1/true` still opts in, `=0/false`
        // restores the full loop everywhere.
        let road_window_value = std::env::var("NFS4_ROAD_VISIBLE_WINDOW").ok();
        let road_window_enabled = road_visible_window_enabled(
            road_window_value.as_deref(),
            crate::retail_road::is_hills_pairfinal_vroad(&assets.vroad),
        ) && !hills_frd_road_geom_enabled(&assets.vroad);
        if road_window_enabled {
            if let Some((batch_no, vertex_base, full_tris)) = self
                .scene
                .batches
                .iter()
                .enumerate()
                .filter(|(_, b)| b.texture == "tr:151")
                .max_by_key(|(_, b)| b.indices.len())
                .and_then(|(i, b)| {
                    b.indices
                        .first()
                        .map(|&base| (i, base, b.indices.len() / 3))
                })
            {
                log::info!(
                    "road visible window enabled: ZR01 batch{bi} base={base} full_tris={tris} vr",
                    bi = batch_no,
                    base = vertex_base,
                    tris = full_tris
                );
                self.road_visible_window_debug = Some(RoadVisibleWindowDebug {
                    vroad: assets.vroad.clone(),
                    batch_no,
                    vertex_base,
                    last_window: None,
                });
            } else {
                log::warn!("road visible window enabled but no tr:151 batch found");
            }
        }
        // Round 663: HILLS procedural road-marking visible window (see
        // debug_apply_marking_visible_window).  Default on for the verified
        // HILLS pairfinal VRoad array only.
        let marking_window_enabled =
            match std::env::var("NFS4_MARKING_VISIBLE_WINDOW").ok().as_deref() {
                Some("0") => false,
                Some(v) if v.eq_ignore_ascii_case("false") => false,
                _ => crate::retail_road::is_hills_pairfinal_vroad(&assets.vroad),
            };
        // Round 669: the FRD chunk-6 marking layers have 4 vertices per quad
        // and are selected by the sub_434690 static quad rule; the
        // procedural per-quad window (8/4 verts per q) does not apply.
        if self.frd_markings_active {
            self.marking_visible_window_debug = None;
        } else if marking_window_enabled && std::env::var("NFS4_NO_MARKINGS").is_err() {
            let mut batches = Vec::new();
            for (bi, b) in self.scene.batches.iter().enumerate() {
                let per_quad = if b.texture == retail_markings::EDGE_TEXTURE {
                    8usize
                } else if b.texture == retail_markings::CENTER_TEXTURE {
                    4usize
                } else {
                    continue;
                };
                if let Some(&vb) = b.indices.first() {
                    batches.push(MarkingWindowBatch {
                        batch_no: bi,
                        vertex_base: vb,
                        per_quad,
                        full_indices: b.indices.clone(),
                    });
                }
            }
            if !batches.is_empty() {
                self.marking_visible_window_debug = Some(MarkingVisibleWindowDebug {
                    vroad: assets.vroad.clone(),
                    batches,
                    last_window: None,
                });
            }
        }
        // Round546: guarded horizon front-face filter is default-on.  Explicit
        // =0/false disables it; the named rollback switches also disable it.
        // =1/true remains accepted for old debug invocations.
        let horizon_front_env = std::env::var("NFS4_GLOBAL_HORIZON_FRONT_FILTER").ok();
        let horizon_front_legacy = [
            "NFS4_HORIZON_FRONT_LEGACY",
            "NFS4_HORIZON_FRONT_CULL_DISABLE",
        ]
        .iter()
        .any(|k| {
            std::env::var(k)
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
        });
        let horizon_front_debug = if horizon_front_legacy {
            false
        } else {
            horizon_front_env
                .as_deref()
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(true)
        };
        self.global_horizon_polys_debug = assets.mesh.global_horizon_polys.clone();
        self.global_horizon_front_filter_debug = horizon_front_debug;
        if horizon_front_debug && !self.global_horizon_polys_debug.is_empty() {
            let mut owners = std::collections::HashSet::new();
            for p in &self.global_horizon_polys_debug {
                for v in p.vertex_base..p.vertex_base + 4 {
                    owners.insert(v);
                }
            }
            for (bi, b) in self.scene.batches.iter().enumerate() {
                if b.indices
                    .chunks_exact(3)
                    .any(|tri| tri.iter().any(|v| owners.contains(v)))
                {
                    self.global_horizon_original_indices_debug
                        .insert(bi, b.indices.clone());
                }
            }
            log::info!(
                "global horizon front filter enabled: {} kind1 polys, {} affected batches {:?}",
                self.global_horizon_polys_debug.len(),
                self.global_horizon_original_indices_debug.len(),
                self.global_horizon_original_indices_debug
                    .keys()
                    .collect::<Vec<_>>()
            );
        }
        // Round550 debug-only raw static FRD quad CPU backface diagnostic.
        let static_quad_filter = std::env::var("NFS4_FRD_QUAD_BACKFACE_CULL")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        // Round558 default-on: exact main-view sub_434690 diagnostic is active
        // unless explicitly disabled. NFS4_FRD_QUAD_CULL_LEGACY=1 rolls back
        // to no culling; the old NFS4_FRD_QUAD_BACKFACE_CULL=1 env alone keeps
        // its approximate semantics. Explicit EXACT=1 still selects exact.
        let static_quad_exact_explicit = std::env::var("NFS4_FRD_QUAD_CULL_EXACT")
            .ok()
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let static_quad_legacy = std::env::var("NFS4_FRD_QUAD_CULL_LEGACY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let static_quad_exact =
            !static_quad_legacy && static_quad_exact_explicit.unwrap_or(!static_quad_filter);
        self.static_frd_quad_debug = assets.mesh.static_frd_quads.clone();
        self.static_frd_quad_filter_debug = static_quad_filter || static_quad_exact;
        self.static_frd_quad_exact_debug = static_quad_exact;
        self.static_frd_sector_layer_mask_debug = std::env::var("NFS4_FRD_SECTOR_LAYER_MASK")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        if self.static_frd_sector_layer_mask_debug {
            log::info!("FRD sector-layer chunk mask diagnostic enabled (requires captured visible-set table)");
        }
        // Round562 offline diagnostic: retail captured 434690 entered-sector
        // union (p1 R561). Default unset => no sector filtering at all.
        //   union/1/true : {0..=7,130..=135} both retail views
        //   view0/main   : {0..=7,133,134,135} primary view only
        //   view1        : {130,131,132,133} mirror view only
        //   none/0/false : disabled; numeric comma list accepted for experiments.
        if let Ok(v) = std::env::var("NFS4_FRD_SECTOR_VISIBLE_SET") {
            let low = v.trim().to_ascii_lowercase();
            let allowed: Option<std::collections::HashSet<u16>> = match low.as_str() {
                "union" | "1" | "true" | "all" => Some((0u16..=7).chain(130..=135).collect()),
                "view0" | "main" => Some((0u16..=7).chain([133, 134, 135]).collect()),
                "view1" | "mirror" => Some([130u16, 131, 132, 133].into_iter().collect()),
                "none" | "0" | "false" | "" => None,
                _ => Some(
                    low.split(',')
                        .filter_map(|x| x.trim().parse::<u16>().ok())
                        .collect(),
                ),
            };
            if let Some(a) = allowed {
                let mut sorted: Vec<u16> = a.iter().copied().collect();
                sorted.sort_unstable();
                log::info!(
                    "FRD sector visible-set diagnostic: {} blocks allowed {:?}",
                    a.len(),
                    sorted
                );
                self.static_frd_sector_allowed_debug = Some(a);
            }
        }
        if (static_quad_filter || static_quad_exact) && !self.static_frd_quad_debug.is_empty() {
            let mut owners = std::collections::HashSet::new();
            for q in &self.static_frd_quad_debug {
                for v in q.vertex_base..q.vertex_base + 4 {
                    owners.insert(v);
                }
            }
            for (bi, b) in self.scene.batches.iter().enumerate() {
                if b.indices
                    .chunks_exact(3)
                    .any(|tri| tri.iter().any(|v| owners.contains(v)))
                {
                    self.static_frd_quad_original_indices_debug
                        .insert(bi, b.indices.clone());
                }
            }
            log::info!(
                "static FRD quad backface diagnostic enabled: {} raw quads, {} affected batches",
                self.static_frd_quad_debug.len(),
                self.static_frd_quad_original_indices_debug.len()
            );
        }
        self.textures = textures;
        self.env = Some(assets.env.clone());
        let sky = assets.env.clone();
        self.clear_color = 0xFF00_0000;
        // Bake gradient + sun + SKY.QFS cloud sprites into one full-screen
        // texture. CPU compositing sidesteps the unknown additive blend mode
        // of the sky sprites.

        if let Some(cloud) = assets.sky.as_ref().and_then(|s| {
            s.images
                .iter()
                .flatten()
                .find(|i| i.name.starts_with("CLD") && !i.rgba.is_empty())
                .or_else(|| {
                    s.images
                        .iter()
                        .flatten()
                        .find(|i| i.name.starts_with("CH") && !i.rgba.is_empty())
                })
        }) {
            let mut rgba = Vec::with_capacity(cloud.rgba.len());
            for px in cloud.rgba.chunks(4) {
                let a = px[3];
                let lum = (px[0] as f32 + px[1] as f32 + px[2] as f32) / 765.0;
                let g = (110.0 + 120.0 * lum).clamp(0.0, 255.0) as u8;
                let ka: f32 = std::env::var("NFS4_CLOUD_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // Retail's cloud cover is subtle; a heavy overlay washes the
                    // sky gradient out (A/B: 0.40 -> 0.05 improves all three refs).
                    .unwrap_or(0.05);
                let a = (a as f32 * ka) as u8;
                rgba.extend_from_slice(&[g, g + 4, g + 14, a]);
            }
            // Procedural soft clouds: the shipped SKY.QFS cards are hard-edged
            // rectangles, and a flat gradient cannot reproduce the reference's
            // overcast structure. Value noise with a radial falloff gives soft
            // blobs that fade at the quad edges.
            if std::env::var("NFS4_CLOUD_PROC").is_ok() {
                let n = 256usize;
                let mut rgba = vec![0u8; n * n * 4];
                let seed = 0x9E37_79B9u32;
                let hash = |x: i32, y: i32| -> f32 {
                    let mut h = (x as u32).wrapping_mul(374_761_393)
                        ^ (y as u32).wrapping_mul(668_265_263)
                        ^ seed;
                    h ^= h >> 13;
                    h = h.wrapping_mul(1_274_126_177);
                    (((h ^ (h >> 16)) & 0xFF) as f32) / 255.0
                };
                let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
                let noise = |x: f32, y: f32| -> f32 {
                    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
                    let (xf, yf) = (x - xi as f32, y - yi as f32);
                    let (u, v) = (smooth(xf), smooth(yf));
                    let a = hash(xi, yi);
                    let b = hash(xi + 1, yi);
                    let c = hash(xi, yi + 1);
                    let d = hash(xi + 1, yi + 1);
                    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
                };
                for y in 0..n {
                    for x in 0..n {
                        let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
                        // three octaves, then a radial fade so the quad edges vanish
                        let mut v = 0.0;
                        let (mut amp, mut freq) = (0.55f32, 3.0f32);
                        for _ in 0..3 {
                            v += amp * noise(fx * freq, fy * freq);
                            amp *= 0.5;
                            freq *= 2.0;
                        }
                        let dx = fx * 2.0 - 1.0;
                        let dy = fy * 2.0 - 1.0;
                        let r = (dx * dx + dy * dy).sqrt().min(1.0);
                        let fade = (1.0 - r) * (1.0 - r);
                        let a = ((v * fade * 2.2).clamp(0.0, 1.0) * 255.0) as u8;
                        let i = (y * n + x) * 4;
                        rgba[i] = 196;
                        rgba[i + 1] = 200;
                        rgba[i + 2] = 214;
                        rgba[i + 3] = a;
                    }
                }
                if let Ok(tex) = self.thrash.alloc_texture(n as u32, n as u32, &rgba) {
                    log::info!("procedural cloud texture uploaded");
                    self.cloud_texture = Some(tex);
                }
            }
            match self.thrash.alloc_texture(cloud.width, cloud.height, &rgba) {
                Ok(tex) => {
                    log::info!("cloud texture: {}x{}", cloud.width, cloud.height);
                    self.cloud_texture = Some(tex)
                }
                Err(e) => log::warn!("cloud texture upload failed: {e}"),
            }
        }
        // Retail sky slot205 (`sub_4CE1A0` clouds): the runtime slot205 shadow
        // in the journal is SKY.QFS `CLDD` after the driver's 4-bit channel
        // expansion.  For every channel (v >> 4) * 17 matches the journal
        // shadow 64x64 RGBA byte-exactly (RGB 100%, A=255).
        self.sky_cloud_texture = None;
        if let Some(img) = assets.sky.as_ref().and_then(|s| {
            s.images
                .iter()
                .flatten()
                .find(|i| i.name == "CLDD" && !i.rgba.is_empty())
        }) {
            let mut rgba = img.rgba.clone();
            for px in rgba.chunks_exact_mut(4) {
                px[0] = (px[0] >> 4) * 17;
                px[1] = (px[1] >> 4) * 17;
                px[2] = (px[2] >> 4) * 17;
            }
            match self.thrash.alloc_texture(img.width, img.height, &rgba) {
                Ok(t) => {
                    log::info!(
                        "sky slot205 CLDD (4-bit expanded): {}x{}",
                        img.width,
                        img.height
                    );
                    self.sky_cloud_texture = Some(t);
                }
                Err(e) => log::warn!("sky slot205 CLDD upload failed: {e}"),
            }
        } else {
            log::warn!("sky slot205 CLDD not found in SKY.QFS");
        }
        // Journal sky panorama slots 197..204 are SKY.QFS HDC0..HDC7 exactly
        // (Round319: per-channel RGBA MAE 0.0 vs the journal shadows).  These
        // eight textures are needed by the independent panorama strip
        // generator (sky::panorama_layer_draws); the old env-gated
        // `journal_pano` path below stays unchanged for compatibility.
        self.sky_pano_textures.clear();
        for name in [
            "HDC0", "HDC1", "HDC2", "HDC3", "HDC4", "HDC5", "HDC6", "HDC7",
        ] {
            let img = assets.sky.as_ref().and_then(|s| {
                s.images
                    .iter()
                    .flatten()
                    .find(|i| i.name == name && !i.rgba.is_empty())
            });
            match img {
                Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                    Ok(t) => {
                        log::info!("sky panorama {}: {}x{}", i.name, i.width, i.height);
                        self.sky_pano_textures.push(t);
                    }
                    Err(e) => log::warn!("sky panorama {} upload failed: {e}", i.name),
                },
                None => log::warn!("sky panorama {name} not found in SKY.QFS"),
            }
        }
        // SKY.QFS's HD* entries are distant hill panoramas. Upload one so the sky
        // pass can lay it across the horizon behind the terrain.
        if let Ok(name) = std::env::var("NFS4_PANORAMA") {
            let img = assets.sky.as_ref().and_then(|s| {
                s.images
                    .iter()
                    .flatten()
                    .find(|i| i.name.starts_with(&name) && !i.rgba.is_empty())
            });
            match img {
                Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                    Ok(t) => {
                        log::info!("panorama {}: {}x{}", i.name, i.width, i.height);
                        self.panorama_texture = Some(t);
                    }
                    Err(e) => log::warn!("panorama upload failed: {e}"),
                },
                None => log::warn!("panorama {name} not found in SKY.QFS"),
            }
        }
        // Memory-derived main sky layer: NFS4MEMJ draws 94/95 (textures 197/198
        // = SKY.QFS HDC0/HDC1 exactly, RGB MAE 0.0) at fixed 4K quads.
        self.journal_pano.clear();
        let sky_tex_dir = std::env::var("NFS4_JOURNAL_SKY_TEX").ok();
        if std::env::var("NFS4_JOURNAL_SKY").is_ok() || sky_tex_dir.is_some() {
            for (name, slot) in [
                ("HDC0", 197u32),
                ("HDC1", 198u32),
                ("HDC2", 199u32),
                ("HDC3", 200u32),
                ("HDC4", 201u32),
                ("HDC5", 202u32),
                ("HDC6", 203u32),
                ("HDC7", 204u32),
            ] {
                if let Some(dir) = sky_tex_dir.as_ref() {
                    // Driver CPU-shadow pixels (journal_extract). Their alpha
                    // differs from the FSH decode (alpha means 183/216 vs
                    // 233/234), so the memory shadow is the faithful source.
                    let path = std::path::Path::new(dir).join(format!("slot_{slot:04}_64x64.png"));
                    match load_rgba_png(&path) {
                        Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                            Ok(t) => {
                                log::info!("journal sky pano {name} ({path:?}): {w}x{h}");
                                self.journal_pano.push(t);
                            }
                            Err(e) => log::warn!("journal sky pano {name} upload failed: {e:#}"),
                        },
                        Err(e) => log::warn!("journal sky pano {name} {path:?}: {e:#}"),
                    }
                    continue;
                }
                let img = assets.sky.as_ref().and_then(|s| {
                    s.images
                        .iter()
                        .flatten()
                        .find(|i| i.name == name && !i.rgba.is_empty())
                });
                match img {
                    Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                        Ok(t) => {
                            log::info!("journal sky pano {}: {}x{}", i.name, i.width, i.height);
                            self.journal_pano.push(t);
                        }
                        Err(e) => log::warn!("journal sky pano {} upload failed: {e}", i.name),
                    },
                    None => log::warn!("journal sky pano {name} not found in SKY.QFS"),
                }
            }
        }
        self.journal_sky_plan.clear();
        if let Ok(plan_path) = std::env::var("NFS4_JOURNAL_SKY_PLAN") {
            match self.parse_sky_plan(std::path::Path::new(&plan_path)) {
                Ok(v) => {
                    log::info!("journal sky plan: {} draws", v.len());
                    self.journal_sky_plan = v;
                }
                Err(e) => log::warn!("journal sky plan: {e:#}"),
            }
        }
        self.journal_scene_overlay.clear();
        if let Ok(path) = std::env::var("NFS4_JOURNAL_SCENE_OVERLAY") {
            match self.parse_sky_plan(std::path::Path::new(&path)) {
                Ok(v) => {
                    log::info!("journal scene overlay: {} draws", v.len());
                    self.journal_scene_overlay = v;
                }
                Err(e) => log::warn!("journal scene overlay: {e:#}"),
            }
        }
        self.journal_hud_plan.clear();
        if let Ok(hud_path) = std::env::var("NFS4_JOURNAL_HUD_PLAN") {
            let hp = std::path::PathBuf::from(&hud_path);
            let texdir = std::env::var("NFS4_JOURNAL_HUD_TEX")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| {
                    hp.parent()
                        .unwrap_or_else(|| std::path::Path::new("."))
                        .join("textures")
                });
            match self.load_journal_hud_plan(&hp, &texdir) {
                Ok(n) => log::info!("journal HUD plan: {n} ops"),
                Err(e) => log::warn!("journal HUD plan: {e:#}"),
            }
        }
        self.journal_trf_tex.clear();
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            for (slot, file) in [
                (185u32, "slot_0185_128x128.png"),
                (186u32, "slot_0186_128x128.png"),
            ] {
                let path = std::path::Path::new(&tdir).join(file);
                match load_rgba_png(&path) {
                    Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                        Ok(t) => {
                            self.journal_trf_tex.push(t);
                            log::info!("journal TRF slot {slot}: {w}x{h} from {file}");
                        }
                        Err(e) => log::warn!("journal TRF slot {slot} upload failed: {e:#}"),
                    },
                    Err(e) => log::warn!("journal TRF slot {slot}: {e:#}"),
                }
            }
        }
        self.journal_ovr_tex = None;
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            let path = std::path::Path::new(&tdir).join("slot_0122_32x32.png");
            match load_rgba_png(&path) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(t) => {
                        self.journal_ovr_tex = Some(t);
                        log::info!("journal OVR slot122: {w}x{h}");
                    }
                    Err(e) => log::warn!("journal OVR slot122 upload failed: {e:#}"),
                },
                Err(e) => log::warn!("journal OVR slot122: {e:#}"),
            }
        }
        self.journal_ovr125_tex = None;
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            let path = std::path::Path::new(&tdir).join("slot_0125_64x64.png");
            match load_rgba_png(&path) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(t) => {
                        self.journal_ovr125_tex = Some(t);
                        log::info!("journal OVR slot125: {w}x{h}");
                    }
                    Err(e) => log::warn!("journal OVR slot125 upload failed: {e:#}"),
                },
                Err(e) => log::warn!("journal OVR slot125: {e:#}"),
            }
        }
        let sky_img = build_sky_image(1280, 720, &sky, assets.sky.as_ref(), self.gamma);
        match self.thrash.alloc_texture(1280, 720, &sky_img) {
            Ok(tex) => self.sky = Some(tex),
            Err(e) => log::warn!("sky texture upload failed: {e}"),
        }
        log::info!(
            "track scene: {} vertices, {} triangles, {} batches",
            self.scene.vertices.len(),
            self.scene.triangle_count(),
            self.scene.batches.len()
        );
        Ok(())
    }
}
