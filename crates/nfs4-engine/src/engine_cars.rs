use super::*;

impl Engine {
    /// Texture handles are plain ids into the THRASH texture-slot table, not
    /// RAII values. Replacing or clearing a map/field entry without releasing
    /// the old handle leaks its GPU image, so re-spawn / re-load paths go
    /// through this helper.
    fn free_textures_with_prefix(&mut self, prefix: &str) {
        let keys: Vec<String> = self
            .textures
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        for key in keys {
            if let Some(tex) = self.textures.remove(&key) {
                self.thrash.free_texture(tex);
            }
        }
    }

    /// Place a car mesh at `position`, facing `yaw` radians around +Y.
    pub fn spawn_car(
        &mut self,
        data: &GameData,
        name: &str,
        position: glam::Vec3,
        yaw: f32,
    ) -> Result<()> {
        let car = nfs4_assets::car::load(data, name)?;
        // A re-spawn (Race Again / car change) replaces the "car:{page}"
        // entries below; release the previous race's player pages first.
        self.free_textures_with_prefix("car:");
        // Round 727: retail tints the player's own livery sheet exactly like the
        // rivals (sub_4EF920 / sub_508610). The R725 tick451 RDC texture 1005
        // bound to the own-car draws equals tint_rival_texture_hsv(car00.tga,
        // FCE tables, River paint 139/14/210) on 99.5% of texels (MAE 0.2) — so
        // apply the same retail conversion when the captured overlay supplies
        // the player's paint HSV (hud_opponents grid slot 0 "River").
        let own_paint_hsv: Option<[u8; 3]> = std::env::var("NFS4_CAPTURED_OWN_PAINT_HSV")
            .ok()
            .and_then(|spec| {
                let mut it = spec.split(':');
                Some([
                    it.next()?.trim().parse().ok()?,
                    it.next()?.trim().parse().ok()?,
                    it.next()?.trim().parse().ok()?,
                ])
            });
        let own_tint_tables = if own_paint_hsv.is_some() {
            data.read_archive_member(&format!("DATA/CARS/{name}/CAR.VIV"), "car.fce")
                .ok()
                .and_then(|bytes| crate::retail_car_tint::FceTintTables::parse(&bytes))
        } else {
            None
        };
        // RacerInfo+0x6C is 0 for the player (River is not in the rival driver
        // table), so the livery C12/mask row uses driver index 0.
        let own_driver_idx: usize = std::env::var("NFS4_CAPTURED_OWN_PALETTE_IDX")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        // The paint colour lives in the texture, not the vertex colours: the
        // vertex path already clips (a 2.2x blue multiplier saturates at the
        // same 186 the 1.4x one produces). NFS4_CAR_TEX_TINT scales the sheet
        // itself, which is what the reference's lavender-white paint needs.
        let tex_tint: [f32; 3] = std::env::var("NFS4_CAR_TEX_TINT")
            .ok()
            .and_then(|v| {
                let q: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (q.len() == 3).then(|| [q[0], q[1], q[2]])
            })
            .unwrap_or([1.0, 1.0, 1.0]);
        for (page, image) in &car.textures {
            let retail_tinted = if *page == 0 {
                own_paint_hsv.zip(own_tint_tables.as_ref()).map(|(hsv, t)| {
                    crate::retail_car_tint::tint_rival_texture_hsv(
                        &image.rgba,
                        image.width,
                        image.height,
                        t,
                        hsv,
                        Some(own_driver_idx),
                    )
                })
            } else {
                None
            };
            let base = retail_tinted.as_deref().unwrap_or(&image.rgba);
            let tinted;
            let rgba = if tex_tint != [1.0, 1.0, 1.0] {
                let mut px = base.to_vec();
                for c in px.chunks_mut(4) {
                    // Leave the saturated lenses alone: the tint exists to move
                    // the grey paint towards the reference's lavender-white, and
                    // applying it to the tail-light art turned them pink.
                    let (r, g, b) = (c[0] as i32, c[1] as i32, c[2] as i32);
                    let saturated = (r - g).max(r - b) > 30;
                    if saturated {
                        continue;
                    }
                    for (i, k) in tex_tint.iter().enumerate() {
                        c[i] = ((c[i] as f32) * k).clamp(0.0, 255.0) as u8;
                    }
                }
                tinted = px;
                &tinted[..]
            } else {
                base
            };
            match self.thrash.alloc_texture(image.width, image.height, rgba) {
                Ok(tex) => {
                    self.textures.insert(format!("car:{page}"), tex);
                }
                Err(e) => log::warn!("car texture page {page} upload failed: {e}"),
            }
        }

        let lift = -car
            .fce
            .vertices
            .iter()
            .map(|v| v[1])
            .fold(f32::INFINITY, f32::min);
        let position = position + glam::Vec3::Y * lift;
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
        let mut added = 0usize;
        let mut car_two_sided: Vec<bool> = Vec::new();
        let mut car_shade_flags: Vec<u32> = Vec::new();
        // Round 727: retail models every part relative to the body part's
        // mount point. Fitted from R725 tick451 RDC (exact to 6e-7): a part's
        // world translation is part.position - :HB.position.
        let body_origin = car
            .fce
            .parts
            .iter()
            .find(|p| p.name == ":HB")
            .map(|p| glam::Vec3::from_array(p.position))
            .unwrap_or(glam::Vec3::ZERO);
        let page_filter = std::env::var("NFS4_CAR_PAGE")
            .ok()
            .and_then(|v| v.parse::<u32>().ok());
        // FCE ships overlapping damage variants in the same triangle table;
        // drawing them all produces seams. The pristine set is bit 0.
        if std::env::var("NFS4_CAR_FLAG_DUMP").is_ok() {
            let mut counts = std::collections::BTreeMap::new();
            for t in &car.fce.triangles {
                *counts.entry(t.flags).or_insert(0usize) += 1;
            }
            log::info!("car flags: {counts:?}");
            let pages: std::collections::BTreeMap<u32, usize> =
                car.fce
                    .triangles
                    .iter()
                    .fold(Default::default(), |mut m, t| {
                        *m.entry(t.texture_page).or_insert(0) += 1;
                        m
                    });
            log::info!("car pages: {pages:?}");
        }
        let skip_parts: Vec<usize> = std::env::var("NFS4_CAR_SKIP_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        let only_parts: Vec<usize> = std::env::var("NFS4_CAR_ONLY_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        if std::env::var("NFS4_CAR_PARTS_DUMP").is_ok() {
            for (pi, part) in car.fce.parts.iter().enumerate() {
                let first = part.first_triangle as usize;
                let count = part.triangle_count as usize;
                let mut mn = glam::Vec3::splat(f32::MAX);
                let mut mx = glam::Vec3::splat(f32::MIN);
                let mut flags = std::collections::BTreeMap::new();
                for t in car.fce.triangles.iter().skip(first).take(count) {
                    *flags.entry(t.flags & 3).or_insert(0usize) += 1;
                    for vi in t.v {
                        let p = glam::Vec3::from_array(car.fce.vertices[vi as usize]);
                        mn = mn.min(p);
                        mx = mx.max(p);
                    }
                }
                log::info!(
                    "car part {pi:2}: {count:4} tris  name {:9} pos {:?}  bbox x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}  flags&3 {flags:?}",
                    part.name,
                    part.position,
                    mn.x, mx.x, mn.y, mx.y, mn.z, mx.z
                );
            }
        }
        let part_filter = std::env::var("NFS4_CAR_PART")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        let flag_filter = std::env::var("NFS4_CAR_FLAGS")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok());
        for (tri_index, tri) in car.fce.triangles.iter().enumerate() {
            if !only_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part.is_none_or(|pi| !only_parts.contains(&pi)) {
                    continue;
                }
            }
            if !skip_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if let Some(pi) = part {
                    if skip_parts.contains(&pi) {
                        continue;
                    }
                }
            }
            if let Some(pf) = part_filter {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part != Some(pf) {
                    continue;
                }
            }
            if page_filter.is_some_and(|p| p != tri.texture_page) {
                continue;
            }
            if let Some(f) = flag_filter {
                if tri.flags & f == 0 {
                    continue;
                }
            }
            // Parts come in LOD sets named by their first letter: :HB/:MB/:LB are
            // the high/medium/low bodies and :HLFW/…/:MLFW/… the matching wheels.
            // Drawing them together stacked three LODs and hid the wheels, so pick
            // one set (default high).
            let part_idx = car.fce.parts.iter().position(|p| {
                let first = p.first_triangle as usize;
                tri_index >= first && tri_index < first + p.triangle_count as usize
            });
            let lod = std::env::var("NFS4_CAR_LOD").unwrap_or_else(|_| "h".into());
            let lod_ok = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| {
                    let n = p.name.as_str();
                    // Round 727 (R725 tick451 RDC, own car): the exterior chase
                    // view draws :HB, the high-LOD wheels, the two mirrors and
                    // the close-detail :OC/:OD/:OH parts (retail sub_50DD60);
                    // :OL and :TB are NOT drawn for this car.
                    match lod.as_str() {
                        "l" => n.starts_with(":L") && n.as_bytes().get(2) == Some(&b'B'),
                        "m" => {
                            n.starts_with(":M") && n.as_bytes().get(2) == Some(&b'B')
                                || n.starts_with(":ML")
                        }
                        _ => {
                            n.starts_with(":H")
                                || matches!(n, ":OC" | ":OD" | ":OH" | ":ORM" | ":OLM")
                        }
                    }
                })
                .unwrap_or(true);
            if !lod_ok {
                continue;
            }
            // Round 727: retail never filters the own car by the "damage
            // class" low bits. sub_4F0A70 submits a triangle when runtime flag
            // bit0 (source FCE flags & 4 -> two-sided) is set, otherwise only
            // when the projected winding faces the camera (sub_454100). Record
            // the two-sided bit per vertex; the draw loop applies the facing
            // test to the per-frame Rvx. NFS4_CAR_FLAGS_MODE stays as an
            // explicit debug override of the legacy damage-class selection.
            let wheels = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| p.name.ends_with('W'))
                .unwrap_or(false);
            if flag_filter.is_none() && !wheels {
                if let Ok(mode) = std::env::var("NFS4_CAR_FLAGS_MODE") {
                    let keep = match mode.as_str() {
                        "even" => tri.flags & 3 == 0,
                        "odd" => tri.flags & 3 != 0,
                        "low0" => tri.flags & 0x0F == 0,
                        "b16" => tri.flags & 0x10 != 0,
                        "f01" => tri.flags & 3 != 2,
                        "f0" => tri.flags & 3 == 0,
                        "f1" => tri.flags & 3 == 1,
                        "f2" => tri.flags & 3 == 2,
                        "nob16" => tri.flags & 0x10 == 0,
                        _ => true,
                    };
                    if !keep {
                        continue;
                    }
                }
            }
            let two_sided = tri.flags & 4 != 0;
            let key = format!("car:{}", tri.texture_page);
            if !self.textures.contains_key(&key) {
                continue;
            }
            // Per-face normal from the FCE triangle: the car used to be lit with
            // an all-up normal, which flattened every body panel.
            let p0 = glam::Vec3::from_array(car.fce.vertices[tri.v[0] as usize]);
            let p1 = glam::Vec3::from_array(car.fce.vertices[tri.v[1] as usize]);
            let p2 = glam::Vec3::from_array(car.fce.vertices[tri.v[2] as usize]);
            let mut normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
            if normal.length_squared() < 0.5 {
                normal = glam::Vec3::Y;
            }

            // Keep the authored vertex order: swapping the winding also needs the
            // UVs swapped, otherwise the texture scramble shows as a patchwork.
            let oriented = tri.v;
            let base = mesh.vertices.len() as u32;
            // Wheel parts are modelled at the origin and carry their mount point in
            // the part header; without this offset all four wheels pile up at the
            // car's centre.
            let part_offset = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| glam::Vec3::from_array(p.position) - body_origin)
                .unwrap_or(glam::Vec3::ZERO);
            for (i, &vi) in oriented.iter().enumerate() {
                mesh.vertices.push(SceneVertex {
                    position: glam::Vec3::from_array(car.fce.vertices[vi as usize]) + part_offset,
                    normal: if std::env::var("NFS4_FLAT_NORMALS").is_ok() {
                        normal
                    } else {
                        // Per-vertex normal from the mesh; using one normal for the
                        // whole triangle made the body look like a mosaic.
                        let flip = std::env::var("NFS4_NORMAL_MODE").unwrap_or_default();
                        car.fce
                            .normals
                            .get(vi as usize)
                            .map(|n| glam::Vec3::from_array(*n))
                            .map(|n| match flip.as_str() {
                                "neg" => -n,
                                "flipy" => glam::Vec3::new(n.x, -n.y, n.z),
                                "swapyz" => glam::Vec3::new(n.x, n.z, n.y),
                                _ => n,
                            })
                            .filter(|n| n.length_squared() > 0.5)
                            .unwrap_or(normal)
                    },
                    uv: if std::env::var("NFS4_CAR_FLIP_V").is_ok() {
                        [tri.uv[i][0], 1.0 - tri.uv[i][1]]
                    } else if std::env::var("NFS4_CAR_UV_SWAP").is_ok() {
                        [tri.uv[i][1], tri.uv[i][0]]
                    } else if std::env::var("NFS4_CAR_UV_INTER").is_ok() {
                        tri.uv_interleaved[i]
                    } else {
                        tri.uv[i]
                    },
                    color: 0xFFFF_FFFF,
                    billboard: None,
                    unlit: false,
                    retail_object_local: None,
                    retail_object_origin: None,
                    retail_shadow_view: false,
                });
            }
            car_two_sided.extend_from_slice(&[two_sided, two_sided, two_sided]);
            car_shade_flags.extend_from_slice(&[tri.flags, tri.flags, tri.flags]);
            if let Some(batch) = mesh.batches.iter_mut().find(|b| b.texture == key) {
                batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
            } else {
                mesh.batches.push(Batch {
                    texture: key,
                    indices: vec![base, base + 1, base + 2],
                    decal: false,
                    alpha_test: false,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: false,
                    object_billboard: false,
                    object_block_idx: None,
                    anim: None,
                });
            }
            added += 1;
        }
        log::debug!(
            "car mesh: {added} of {} triangles drawn, {} verts",
            car.fce.triangles.len(),
            mesh.vertices.len()
        );
        self.last_car = Some((position, yaw));
        let spec = car
            .carp
            .as_deref()
            .map(nfs4_assets::car::CarSpec::from_carp);
        if let Some(spec) = &spec {
            log::info!(
                "car spec: mass {} kg, {} gears, final {} max {} m/s",
                spec.mass,
                spec.gears,
                spec.final_gear,
                spec.max_velocity
            );
        }
        let verts = mesh.vertices.len();
        self.rivals.clear();
        let arc0 = self
            .spline
            .as_ref()
            .map(|sp| sp.arc[self_car_index(sp, position)])
            .unwrap_or(0.0);
        // Round 312: journal runtime textures for the opponents' shared second
        // pass (slot 206) and the number-plate atlas (slot 216).  The pixels are
        // the journal GPU-shadow content (embedded PNG bytes); no game file
        // contains these runtime-tinted/generated images (see runtime_slots_report).
        for slot in [206u32, 216] {
            let key = format!("runtime:{slot}");
            if !self.textures.contains_key(&key) {
                if let Some((w, h, mut rgba)) =
                    crate::retail_runtime_layers::runtime_texture_png(slot)
                {
                    // Round 698: the embedded slot-216 plate atlas is the
                    // pairfinal roster (RacerInfo slot order).  When the
                    // captured overlay gives this run's roster names (the
                    // same per-grid-slot `hud_opponents` names Round 697 uses
                    // for the livery driver id) reorder the cells; no roster,
                    // unknown name, or a non-plate slot keeps the old pixels.
                    if slot == 216 {
                        if let Ok(spec) = std::env::var("NFS4_CAPTURED_RIVAL_ROSTER_NAMES") {
                            let names: Vec<&str> = spec.split(',').map(str::trim).collect();
                            if names.len() == 7 {
                                if let Some(reordered) =
                                    crate::retail_runtime_layers::runtime_plate_atlas_for_roster(
                                        &rgba, &names,
                                    )
                                {
                                    rgba = reordered;
                                    log::warn!("DEBUG runtime:216 plate atlas cells reordered to roster {:?}", names);
                                }
                            }
                        }
                        // Round 704: the embedded snapshot is a rounded 16-bit
                        // decode; re-expand with GPU bit replication (R/B 5-bit,
                        // G 6-bit) == same-run RDC image 7259 mip0 texel-exact.
                        journal_snapshot_replication_fix(&mut rgba);
                    }
                    if let Ok(tex) = self.thrash.alloc_texture(w, h, &rgba) {
                        self.textures.insert(key, tex);
                    }
                }
            }
        }
        for i in 0..7 {
            // Round 311: the seven grid opponents use their own retail car
            // models (FF50/FM50/LDIA/P911/BMW5/LDIA/FM50 in grid order), not
            // clones of the player's LDIA mesh.  Evidence: journal slots
            // 209..215 match those FCE bodies and their car00.tga livery sheets
            // (build/recon/agent_round311/runtime_slots_report.md).
            let captured_rivals: Option<Vec<String>> = std::env::var("NFS4_CAPTURED_RIVAL_MODELS")
                .ok()
                .map(|s| s.split(',').map(|x| x.to_string()).collect());
            let rival_car_name = captured_rivals
                .as_ref()
                .and_then(|v| v.get(i))
                .map(|s| s.as_str())
                .unwrap_or(crate::retail_runtime_layers::RIVAL_CARS[i]);
            let rival_s = self
                .rival_arcs
                .get(i)
                .copied()
                .unwrap_or(arc0 + self.rival_spacing * (i as f32 + 1.0));
            // Round 688: `sub_50DD60` v63=0 part selection is the state
            // predicate `depth = camera_forward·(racer.pos − camera.pos)`:
            // depth <= 80 → :OC, depth <= 30 → :OH/:OD, and `RacerInfo+0x10`
            // car_catalog_id == 1 (FF50) → :ODL inside the <=80 block.
            // The mesh is built once with every optional part; the draw
            // filters per frame by `rival_extra_part_mask_from_state` using the
            // live camera and the rival's racer centre.  The old
            // `NFS4_CAPTURED_RIVAL_EXTRA_PARTS` env / overlay `rival_extra_parts`
            // list was removed in this round.
            let rival_extra_parts: Vec<&str> =
                crate::retail_runtime_layers::RIVAL_OPTIONAL_PARTS.to_vec();
            let mut rival_two_sided = Vec::new();
            let mut rival_tinted_texture = false;
            let rival_tint_tables = data
                .read_archive_member(&format!("DATA/CARS/{rival_car_name}/CAR.VIV"), "car.fce")
                .ok()
                .and_then(|bytes| crate::retail_car_tint::FceTintTables::parse(&bytes));
            // Round 696: per-run racer paint HSV from the captured-state overlay
            // (racer+0xA20/+0xA24/+0xA28).  When present the livery tint selects
            // its palette entry from this paint instead of RIVAL_PAINTS[slot].
            let captured_paint_hsv: Option<Vec<[u8; 3]>> =
                std::env::var("NFS4_CAPTURED_RIVAL_PAINT_HSV")
                    .ok()
                    .map(|spec| {
                        spec.split(',')
                            .filter_map(|t| {
                                let mut it = t.split(':');
                                Some([
                                    it.next()?.parse().ok()?,
                                    it.next()?.parse().ok()?,
                                    it.next()?.parse().ok()?,
                                ])
                            })
                            .collect()
                    });
            // Round 697: per-rival driver-table row id (RacerInfo+0x6C) taken
            // from the overlay hud_opponents name in main.rs.  It selects the
            // C12 row / livery mask; the nearest-paint palette index used for
            // C10/C11 is still chosen inside tint_rival_texture_hsv.
            let captured_driver_idx: Option<Vec<usize>> =
                std::env::var("NFS4_CAPTURED_RIVAL_PALETTE_IDX")
                    .ok()
                    .map(|spec| {
                        spec.split(',')
                            .filter_map(|t| t.trim().parse::<usize>().ok())
                            .collect()
                    });
            let (
                rival_mesh,
                rival_mesh206,
                rival_keep206,
                rival_part_origins,
                rival_fce_positions,
                rival_oh_flags,
                rival_shade_flags,
                rival_odl_flags,
                rival_part_bits,
                rival_license_dummy,
                rival_license_euro,
                rival_shadow_box,
            ) = match nfs4_assets::car::load(data, rival_car_name) {
                Ok(rcar) => {
                    // Release this grid slot's previous rival pages before
                    // uploading the new ones (rival{i}:{page}).
                    self.free_textures_with_prefix(&format!("rival{i}:"));
                    for (page, image) in &rcar.textures {
                        // Round320: page 0 is the FCE livery sheet.  Regenerate
                        // it with the retail tint conversion (sub_4EDF60 ->
                        // sub_508610 mask/C12 -> sub_4EE620 -> sub_4EE550 ->
                        // sub_4EE210 + ARGB1555 expand) when the FCE tables parse.
                        let tinted = if *page == 0 {
                            rival_tint_tables.as_ref().map(|t| {
                                match captured_paint_hsv.as_ref().and_then(|v| v.get(i)) {
                                    Some(hsv) => crate::retail_car_tint::tint_rival_texture_hsv(
                                        &image.rgba,
                                        image.width,
                                        image.height,
                                        t,
                                        *hsv,
                                        captured_driver_idx
                                            .as_ref()
                                            .and_then(|v| v.get(i))
                                            .copied(),
                                    ),
                                    None => crate::retail_car_tint::tint_rival_texture(
                                        &image.rgba,
                                        image.width,
                                        image.height,
                                        t,
                                        i,
                                    ),
                                }
                            })
                        } else {
                            None
                        };
                        let rgba = tinted.as_deref().unwrap_or(&image.rgba);
                        if tinted.is_some() {
                            rival_tinted_texture = true;
                        }
                        if let Ok(tex) = self.thrash.alloc_texture(image.width, image.height, rgba)
                        {
                            self.textures.insert(format!("rival{i}:{page}"), tex);
                        }
                    }
                    let license = crate::retail_runtime_layers::license_dummy(&rcar);
                    let (m, m206, keep, origins, fce_pos, oh, shade, odl, part_bits) =
                        crate::retail_runtime_layers::build_rival_mesh(
                            &rcar,
                            i,
                            &format!("rival{i}"),
                            &rival_extra_parts,
                            &mut rival_two_sided,
                        );
                    let shadow_box = [
                        rcar.fce.shadow_half_width,
                        rcar.fce.shadow_height,
                        rcar.fce.shadow_half_length,
                    ];
                    (
                        m,
                        m206,
                        keep,
                        origins,
                        fce_pos,
                        oh,
                        shade,
                        odl,
                        part_bits,
                        license.map(|l| l.0),
                        license.map(|l| l.1).unwrap_or(false),
                        shadow_box,
                    )
                }
                Err(err) => {
                    log::warn!("rival {i} car {rival_car_name}: {err}");
                    let m = mesh_clone(&mesh);
                    (
                        m.clone(),
                        m,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        None,
                        false,
                        [0.0f32; 3],
                    )
                }
            };
            // Round 321: two-sided flags filtered in the same triangle order as
            // `rival_mesh206` batches (for the slot-206 dump rows).
            let mut rival_two_sided206 = Vec::new();
            for (k, &ts) in rival_two_sided.iter().enumerate() {
                if rival_keep206.get(k).copied().unwrap_or(false) {
                    rival_two_sided206.push(ts);
                }
            }
            self.rivals.push(Rival {
                debug_model: None,
                part_origins: rival_part_origins,
                fce_positions: rival_fce_positions,
                oh_flags: rival_oh_flags,
                shade_flags: rival_shade_flags,
                odl_flags: rival_odl_flags,
                part_bits: rival_part_bits,
                car_catalog_id: crate::retail_runtime_layers::rival_car_catalog_id(rival_car_name),
                license_dummy: rival_license_dummy,
                license_euro: rival_license_euro,
                shadow_box: rival_shadow_box,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh: rival_mesh,
                two_sided: rival_two_sided,
                mesh206: rival_mesh206,
                two_sided206: rival_two_sided206,
                tinted_texture: rival_tinted_texture,
                name: RIVAL_NAMES[i % RIVAL_NAMES.len()].to_string(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                // The capture's opponents sit behind the player on the minimap, so
                // they are placed back along the arc rather than ahead of it.
                // Retail start grid (pairfinal Racer at 0x661D98: road_node
                // 1065 for the player, then 1068, 1071, ..., 1086 for the
                // opponents = 7 slots ahead, 13.85 m each on HILLS). The player
                // starts last (HUD POSITION 8/8); `rival_arcs` overrides the
                // default when a reference view needs absolute placements.
                s: rival_s,
                speed: 52.0 + (i % 3) as f32 * 4.0,
                // NFS4GST1 frame 1435 (race grid) + spline: the 7 opponents
                // alternate lateral +2.5 / -2.5 m around the centreline
                // (racer[1..=7]: +2.5,-2.5,+2.5,-2.5,+2.5,-2.5,+2.75). The
                // prior [-1.75,1.75,0] cycle was an unvalidated guess.
                lane: crate::retail_runtime_layers::RIVAL_LANES
                    [i % crate::retail_runtime_layers::RIVAL_COUNT],
                yaw: 0.0,
                // Neutral greys, matching the cars the references actually show:
                // bright primaries were chosen early and no reference has them.
                // Bright primaries were tried against the tunnel reference, which
                // does show a yellow and a red car: at 49 m the change is 0.003 on
                // the frame and needs the cars moved from their default 247 m, so
                // the neutral greys stay.
                tint: RIVAL_TINTS[i % RIVAL_TINTS.len()],
                finished: false,
            });
        }
        self.traffic.clear();
        for i in 0..5 {
            let mesh = mesh_clone(&mesh);
            self.traffic.push(Rival {
                debug_model: None,
                part_origins: Vec::new(),
                fce_positions: Vec::new(),
                oh_flags: Vec::new(),
                shade_flags: Vec::new(),
                odl_flags: Vec::new(),
                part_bits: Vec::new(),
                car_catalog_id: 0,
                license_dummy: None,
                license_euro: false,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh,
                shadow_box: [0.0; 3],
                two_sided: Vec::new(),
                mesh206: Mesh::default(),
                two_sided206: Vec::new(),
                tinted_texture: false,
                name: format!("Traffic {}", i + 1),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: arc0 + 60.0 * (i as f32 + 1.0),
                speed: 18.0 + (i % 3) as f32 * 3.0,
                lane: [-1.75, 1.75][i % 2],
                yaw: 0.0,
                tint: [0xFFC0_C0C0, 0xFFA0_8060][i % 2],
                finished: false,
            });
        }
        if self.police_enabled {
            if let Some(state) = self.audio.clone() {
                if self.siren_voice.is_none() {
                    let sample = siren_clip(self.audio_rate);
                    if let Ok(mut guard) = state.lock() {
                        guard.add_clip("siren", std::sync::Arc::new(sample));
                        self.siren_voice = guard.play_looping("siren", 0.0, 0.0);
                        log::info!("siren voice {:?}", self.siren_voice);
                    }
                }
            }
        }
        if self.police_enabled {
            let police_mesh = mesh_clone(&mesh);
            self.police = Some(Rival {
                debug_model: None,
                part_origins: Vec::new(),
                fce_positions: Vec::new(),
                oh_flags: Vec::new(),
                shade_flags: Vec::new(),
                odl_flags: Vec::new(),
                part_bits: Vec::new(),
                car_catalog_id: 0,
                license_dummy: None,
                license_euro: false,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh: police_mesh,
                shadow_box: [0.0; 3],
                two_sided: Vec::new(),
                mesh206: Mesh::default(),
                two_sided206: Vec::new(),
                tinted_texture: false,
                name: "Police".into(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: (arc0 - 25.0).rem_euclid(1.0e6),
                speed: 60.0,
                lane: -1.75,
                yaw: 0.0,
                tint: 0xFFE0_E8FF,
                finished: false,
            });
        } else {
            self.police = None;
        }
        log::info!("police enabled: {}", self.police_enabled);
        self.car = Some(CarInstance {
            mesh,
            two_sided: car_two_sided,
            shade_flags: car_shade_flags,
            pos: position,
            yaw,
            speed: 0.0,
            vx: 0.0,
            vz: 0.0,
            s: 0.0,
            spec,
            gear: 2,
            rpm: 900.0,
            slip: 0.0,
            roll: 0.0,
            pitch: 0.0,
            prev_speed: 0.0,
            y_off: 0.0,
            y_vel: 0.0,
            slip_ratio: 0.0,
        });
        log::info!(
            "spawned car {name}: {added} triangles, {verts} verts at {position:?} yaw {yaw:.3}"
        );
        self.install_retail_shadows();
        Ok(())
    }

    /// Debug view: place the camera beside the last spawned car.
    pub fn view_car_side(&mut self) {
        let Some((pos, yaw)) = self.last_car else {
            return;
        };
        let right = glam::Vec3::new(yaw.cos(), 0.0, yaw.sin());
        self.camera.position = pos + right * 5.0 + glam::Vec3::Y * 1.6;
        self.camera.yaw = yaw - std::f32::consts::FRAC_PI_2;
        self.camera.pitch = -0.15;
    }

    /// Spawn `car` on the start line of the loaded track.
    pub(crate) fn car_bbox(mesh: &crate::scene::Mesh) -> (glam::Vec3, glam::Vec3) {
        let mut min = glam::Vec3::splat(f32::MAX);
        let mut max = glam::Vec3::splat(f32::MIN);
        for v in &mesh.vertices {
            min = min.min(v.position);
            max = max.max(v.position);
        }
        (min, max)
    }

    /// Seed the race best-lap display (seconds) for reference screenshots.
    /// Seed the running lap clock so a still frame matches a reference timestamp.
    /// Freeze the race clock (static reference shots).
    pub fn set_clock_frozen(&mut self, frozen: bool) {
        self.clock_frozen = frozen;
    }

    pub fn set_race_time(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.time = seconds;
        }
    }

    /// Opacity of the time panel's fill (0-255).
    pub fn set_time_alpha(&mut self, alpha: u8) {
        self.time_alpha = alpha;
    }

    pub fn set_best_lap(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.best = Some(seconds);
        }
    }

    /// Point the freshly spawned car the opposite way along the spline.
    pub fn flip_car_heading(&mut self) {
        if let Some(car) = self.car.as_mut() {
            car.yaw += std::f32::consts::PI;
        }
    }

    pub fn spawn_car_at_start(&mut self, data: &GameData, car: &str) -> Result<()> {
        self.car_name = Some(car.to_string());
        let (ref_pt, forward) = match self.spline.as_ref() {
            Some(spline) => {
                let (p, _, f) = spline.sample(self.start_s);
                (p, f)
            }
            None => self
                .track_start
                .ok_or_else(|| anyhow::anyhow!("no track loaded"))?,
        };
        let yaw = forward.x.atan2(forward.z);
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        // Default to the right-hand lane like the original start positions;
        // debug.lateral_offset still overrides it.
        let lane = if self.lateral_offset == 0.0 {
            // gstate racer0 sits 2.5 m left of the spline centreline
            // (lateral offset derived from its world position); the old
            // -1.75 guess was not taken from the dump.
            -2.5
        } else {
            self.lateral_offset
        };
        let position = ref_pt + forward * 7.5 + right * lane + glam::Vec3::Y * 0.05;
        self.spawn_car(data, car, position, yaw)?;
        if let Some(car) = self.car.as_mut() {
            car.s = self.start_s;
            let bb = Self::car_bbox(&car.mesh);
            log::debug!("car bbox {:?} .. {:?}", bb.0, bb.1);
            self.car_bounds = Some(bb);
        }
        if let Err(err) = self.start_engine_sound(data, car) {
            log::warn!("engine sound unavailable: {err}");
        }
        // Countdown/grid camera from NFS4GST1 frame 1435 (camera_pose vs racer0):
        // camera - racer = forward * 1.2325 + up * 0.4999 (in the racer's
        // orthonormal basis; the 3x3 rows are right(+0x34)=fwd×up, up(+0x40),
        // forward(+0x4C) after the basis-name correction). The old generic chase
        // (-forward*6 + Y*1.9, pitch -0.05) was not taken from the dump.
        // After GO, update_drive() replaces this with the driving chase camera.
        let fwd = forward.normalize_or_zero();
        let up = fwd.cross(right).normalize_or_zero();
        self.camera.position = position + fwd * 1.2325 + up * 0.4999;
        // gstate frame1435 camera basis == racer0 basis:
        // forward=(0.803589,-0.126160,-0.581573) -> pitch -7.2477 deg.
        // The previous pitch=0 looked along the flat yaw direction and put
        // every screen-space sample ~7 deg too high (the dump camera looks
        // slightly down along the start-grid slope).
        let (cam_yaw, cam_pitch) = crate::camera::yaw_pitch_from_forward(fwd);
        self.camera.yaw = cam_yaw;
        self.camera.pitch = cam_pitch;
        // NFS4GST1 frame1435 / pairfinal: projection.v = -1446.8259 at 2160p
        // -> fov_y = 2*atan(1080/1446.8259) = 73.47985 deg (tested in camera.rs).
        self.camera.fov_y = DUMP_COUNTDOWN_FOV_Y_DEG.to_radians();
        log::info!(
            "countdown camera pos {:?} yaw {:.6} pitch {:.6} fov_y {:.6} near {} far {}",
            self.camera.position,
            self.camera.yaw,
            self.camera.pitch,
            self.camera.fov_y,
            self.camera.near,
            self.camera.far
        );
        Ok(())
    }
}
